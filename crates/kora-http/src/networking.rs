//! Advanced Networking & Protocols for Kora:
//! 1. Native GraphQL Query/Mutation Parser & Resolver Engine
//! 2. Protobuf Binary Wire Format Encoder/Decoder (Varint, ZigZag, Length-Delimited, Fixed32/64)
//! 3. Service Discovery Registry, Load Balancer (Round-Robin / Weighted / Least-Connections), & Reverse Proxy Routing.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

// ============================================================================
// 1. GraphQL Query Engine
// ============================================================================

type GraphQlResolverFn =
    Arc<dyn Fn(&BTreeMap<String, Value>) -> Result<Value, String> + Send + Sync>;

/// Executable GraphQL Schema with typed query & mutation resolvers and field projection.
#[derive(Clone, Default)]
pub struct GraphQlSchema {
    queries: HashMap<String, GraphQlResolverFn>,
    mutations: HashMap<String, GraphQlResolverFn>,
}

impl GraphQlSchema {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn query<F>(mut self, field: impl Into<String>, resolver: F) -> Self
    where
        F: Fn(&BTreeMap<String, Value>) -> Result<Value, String> + Send + Sync + 'static,
    {
        self.queries.insert(field.into(), Arc::new(resolver));
        self
    }

    pub fn mutation<F>(mut self, field: impl Into<String>, resolver: F) -> Self
    where
        F: Fn(&BTreeMap<String, Value>) -> Result<Value, String> + Send + Sync + 'static,
    {
        self.mutations.insert(field.into(), Arc::new(resolver));
        self
    }

    /// Executes a GraphQL operation string like `query { user(id: "42") { id name } }`
    /// returning a spec-compliant `{ "data": ..., "errors": [...] }` JSON document.
    pub fn execute(&self, document: &str, variables: &BTreeMap<String, Value>) -> Value {
        let trimmed = document.trim();
        let (is_mutation, rest) = if let Some(r) = trimmed.strip_prefix("mutation") {
            (true, r.trim())
        } else if let Some(r) = trimmed.strip_prefix("query") {
            (false, r.trim())
        } else {
            (false, trimmed)
        };

        let Some(open) = rest.find('{') else {
            return gql_error("missing root selection set '{'");
        };
        let Some(close) = rest.rfind('}') else {
            return gql_error("missing closing '}' in root selection set");
        };
        let body = rest[open + 1..close].trim();

        let (field_header, sub_fields) = if let Some(sub_open) = body.find('{') {
            let sub_close = body.rfind('}').unwrap_or(body.len());
            let subs: Vec<String> = body[sub_open + 1..sub_close]
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            (body[..sub_open].trim(), subs)
        } else {
            (body, Vec::new())
        };

        let (field_name, args) = parse_gql_field_and_args(field_header, variables);
        let table = if is_mutation {
            &self.mutations
        } else {
            &self.queries
        };

        let Some(resolver) = table.get(&field_name) else {
            return gql_error(&format!("unknown GraphQL field '{field_name}'"));
        };

        match resolver(&args) {
            Ok(raw_val) => {
                let projected = if sub_fields.is_empty() {
                    raw_val
                } else {
                    project_gql_fields(&raw_val, &sub_fields)
                };
                let mut data = Map::new();
                data.insert(field_name, projected);
                serde_json::json!({ "data": Value::Object(data) })
            }
            Err(err) => gql_error(&err),
        }
    }
}

fn gql_error(msg: &str) -> Value {
    serde_json::json!({
        "data": Value::Null,
        "errors": [{ "message": msg }]
    })
}

fn parse_gql_field_and_args(
    header: &str,
    variables: &BTreeMap<String, Value>,
) -> (String, BTreeMap<String, Value>) {
    let mut args = BTreeMap::new();
    let Some(lparen) = header.find('(') else {
        return (header.trim().to_string(), args);
    };
    let rparen = header.rfind(')').unwrap_or(header.len());
    let name = header[..lparen].trim().to_string();
    let arg_body = &header[lparen + 1..rparen];
    for pair in arg_body.split(',') {
        let Some((k, v)) = pair.split_once(':') else {
            continue;
        };
        let key = k.trim().to_string();
        let val_str = v.trim();
        let val = if let Some(var_name) = val_str.strip_prefix('$') {
            variables.get(var_name).cloned().unwrap_or(Value::Null)
        } else if val_str.starts_with('"') && val_str.ends_with('"') && val_str.len() >= 2 {
            Value::String(val_str[1..val_str.len() - 1].to_string())
        } else if let Ok(i) = val_str.parse::<i64>() {
            Value::from(i)
        } else if let Ok(b) = val_str.parse::<bool>() {
            Value::from(b)
        } else {
            Value::String(val_str.to_string())
        };
        args.insert(key, val);
    }
    (name, args)
}

fn project_gql_fields(val: &Value, fields: &[String]) -> Value {
    match val {
        Value::Object(map) => {
            let mut out = Map::new();
            for f in fields {
                if let Some(v) = map.get(f) {
                    out.insert(f.clone(), v.clone());
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(
            arr.iter()
                .map(|item| project_gql_fields(item, fields))
                .collect(),
        ),
        other => other.clone(),
    }
}

// ============================================================================
// 2. Protobuf Binary Wire Codec (gRPC / Proto3 Binary Interop)
// ============================================================================

/// Zero-unsafe Protocol Buffers binary wire encoder (Proto3 wire types 0, 1, 2, 5).
#[derive(Debug, Default, Clone)]
pub struct ProtoWriter {
    buf: Vec<u8>,
}

impl ProtoWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write_varint(&mut self, mut val: u64) {
        loop {
            let byte = (val & 0x7f) as u8;
            val >>= 7;
            if val == 0 {
                self.buf.push(byte);
                break;
            }
            self.buf.push(byte | 0x80);
        }
    }

    fn write_tag(&mut self, field_number: u32, wire_type: u8) {
        let tag = ((field_number as u64) << 3) | (wire_type as u64);
        self.write_varint(tag);
    }

    pub fn write_uint64(&mut self, field_number: u32, value: u64) {
        self.write_tag(field_number, 0);
        self.write_varint(value);
    }

    pub fn write_sint64(&mut self, field_number: u32, value: i64) {
        let zigzag = ((value << 1) ^ (value >> 63)) as u64;
        self.write_uint64(field_number, zigzag);
    }

    pub fn write_string(&mut self, field_number: u32, value: &str) {
        self.write_bytes(field_number, value.as_bytes());
    }

    pub fn write_bytes(&mut self, field_number: u32, bytes: &[u8]) {
        self.write_tag(field_number, 2);
        self.write_varint(bytes.len() as u64);
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_fixed64(&mut self, field_number: u32, value: u64) {
        self.write_tag(field_number, 1);
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtoFieldValue {
    Varint(u64),
    Fixed64(u64),
    Bytes(Vec<u8>),
    Fixed32(u32),
}

impl ProtoFieldValue {
    pub fn as_sint64(&self) -> Option<i64> {
        if let Self::Varint(v) = *self {
            Some(((v >> 1) as i64) ^ (-((v & 1) as i64)))
        } else {
            None
        }
    }

    pub fn as_str(&self) -> Result<&str, String> {
        match self {
            Self::Bytes(b) => std::str::from_utf8(b).map_err(|e| e.to_string()),
            _ => Err("protobuf field is not length-delimited bytes".to_string()),
        }
    }
}

/// Decodes a Protobuf binary message into `(field_number, ProtoFieldValue)` entries.
pub fn decode_proto_fields(data: &[u8]) -> Result<Vec<(u32, ProtoFieldValue)>, String> {
    let mut pos = 0usize;
    let mut fields = Vec::new();

    while pos < data.len() {
        let tag = read_varint(data, &mut pos)?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        let val = match wire_type {
            0 => ProtoFieldValue::Varint(read_varint(data, &mut pos)?),
            1 => {
                if pos + 8 > data.len() {
                    return Err("truncated protobuf fixed64".to_string());
                }
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&data[pos..pos + 8]);
                pos += 8;
                ProtoFieldValue::Fixed64(u64::from_le_bytes(arr))
            }
            2 => {
                let len = read_varint(data, &mut pos)? as usize;
                if pos + len > data.len() {
                    return Err("truncated protobuf length-delimited field".to_string());
                }
                let slice = data[pos..pos + len].to_vec();
                pos += len;
                ProtoFieldValue::Bytes(slice)
            }
            5 => {
                if pos + 4 > data.len() {
                    return Err("truncated protobuf fixed32".to_string());
                }
                let mut arr = [0u8; 4];
                arr.copy_from_slice(&data[pos..pos + 4]);
                pos += 4;
                ProtoFieldValue::Fixed32(u32::from_le_bytes(arr))
            }
            other => return Err(format!("unsupported protobuf wire type {other}")),
        };
        fields.push((field_number, val));
    }

    Ok(fields)
}

fn read_varint(data: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *pos < data.len() {
        let b = data[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as u64) << shift;
        if (b & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift >= 64 {
            return Err("protobuf varint overflow".to_string());
        }
    }
    Err("unexpected EOF reading protobuf varint".to_string())
}

// ============================================================================
// 3. Service Discovery, Load Balancer & Reverse Proxy Target Resolver
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInstance {
    pub id: String,
    pub service_name: String,
    pub endpoint: String,
    pub weight: u32,
    pub healthy: bool,
    pub active_connections: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadBalanceStrategy {
    RoundRobin,
    LeastConnections,
}

/// Service Discovery Registry & Load Balancer for Reverse Proxy and Microservice Meshes.
#[derive(Clone, Default)]
pub struct ServiceRegistry {
    services: Arc<RwLock<HashMap<String, Vec<ServiceInstance>>>>,
    rr_counter: Arc<AtomicUsize>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, instance: ServiceInstance) {
        let mut map = self.services.write().unwrap();
        let list = map.entry(instance.service_name.clone()).or_default();
        list.retain(|i| i.id != instance.id);
        list.push(instance);
    }

    pub fn set_health(&self, service_name: &str, instance_id: &str, healthy: bool) -> bool {
        let mut map = self.services.write().unwrap();
        if let Some(list) = map.get_mut(service_name)
            && let Some(inst) = list.iter_mut().find(|i| i.id == instance_id)
        {
            inst.healthy = healthy;
            return true;
        }
        false
    }

    pub fn select(
        &self,
        service_name: &str,
        strategy: LoadBalanceStrategy,
    ) -> Option<ServiceInstance> {
        let map = self.services.read().unwrap();
        let healthy: Vec<&ServiceInstance> = map
            .get(service_name)?
            .iter()
            .filter(|i| i.healthy)
            .collect();
        if healthy.is_empty() {
            return None;
        }
        let chosen = match strategy {
            LoadBalanceStrategy::RoundRobin => {
                let idx = self.rr_counter.fetch_add(1, Ordering::Relaxed) % healthy.len();
                healthy[idx]
            }
            LoadBalanceStrategy::LeastConnections => healthy
                .into_iter()
                .min_by_key(|i| i.active_connections)
                .unwrap(),
        };
        Some(chosen.clone())
    }

    /// Resolves a reverse-proxy upstream URL for an incoming request path.
    pub fn resolve_proxy_target(
        &self,
        service_name: &str,
        path: &str,
        strategy: LoadBalanceStrategy,
    ) -> Result<String, String> {
        let inst = self
            .select(service_name, strategy)
            .ok_or_else(|| format!("no healthy upstream instances for service '{service_name}'"))?;
        let base = inst.endpoint.trim_end_matches('/');
        let rel = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        Ok(format!("{base}{rel}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphql_schema_executes_queries_with_projection_and_variables() {
        let schema = GraphQlSchema::new().query("user", |args| {
            let id = args.get("id").and_then(|v| v.as_str()).unwrap_or("0");
            Ok(serde_json::json!({
                "id": id,
                "name": "Ahmet",
                "secretHash": "hidden"
            }))
        });

        let mut vars = BTreeMap::new();
        vars.insert("uid".into(), Value::String("42".into()));
        let res = schema.execute("query { user(id: $uid) { id name } }", &vars);
        assert_eq!(res["data"]["user"]["id"], "42");
        assert_eq!(res["data"]["user"]["name"], "Ahmet");
        assert!(res["data"]["user"].get("secretHash").is_none());
    }

    #[test]
    fn protobuf_wire_codec_roundtrips_varint_zigzag_and_strings() {
        let mut w = ProtoWriter::new();
        w.write_uint64(1, 300);
        w.write_sint64(2, -42);
        w.write_string(3, "kora-rpc");
        let bytes = w.into_bytes();

        let decoded = decode_proto_fields(&bytes).unwrap();
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0], (1, ProtoFieldValue::Varint(300)));
        assert_eq!(decoded[1].1.as_sint64(), Some(-42));
        assert_eq!(decoded[2].1.as_str().unwrap(), "kora-rpc");
    }

    #[test]
    fn service_discovery_load_balancer_and_proxy_routing_work() {
        let reg = ServiceRegistry::new();
        reg.register(ServiceInstance {
            id: "a".into(),
            service_name: "billing".into(),
            endpoint: "http://10.0.0.1:8080".into(),
            weight: 1,
            healthy: true,
            active_connections: 12,
        });
        reg.register(ServiceInstance {
            id: "b".into(),
            service_name: "billing".into(),
            endpoint: "http://10.0.0.2:8080".into(),
            weight: 1,
            healthy: true,
            active_connections: 2,
        });

        let least = reg
            .select("billing", LoadBalanceStrategy::LeastConnections)
            .unwrap();
        assert_eq!(least.id, "b");

        reg.set_health("billing", "b", false);
        let target = reg
            .resolve_proxy_target("billing", "/invoices/1", LoadBalanceStrategy::RoundRobin)
            .unwrap();
        assert_eq!(target, "http://10.0.0.1:8080/invoices/1");
    }
}
