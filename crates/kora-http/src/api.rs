//! REST API Ecosystem: Pagination, Filtering, Sorting, API Versioning,
//! Content Negotiation (JSON/XML/YAML/Text), RFC 7578 Multipart Parsing,
//! Route Groups, and Controller Abstractions.

use axum::Router;
use axum::routing::{delete, get, head, options, patch, post, put};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::RouteInfo;

/// Sort direction for REST collection queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Validated sort instruction (field must be allowlisted by caller).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortSpec {
    pub field: String,
    pub direction: SortDirection,
}

impl SortSpec {
    /// Parses query strings like `"-created_at,name"` against an allowlist of sortable fields.
    pub fn parse_list(input: &str, allowed_fields: &[&str]) -> Result<Vec<Self>, String> {
        let mut specs = Vec::new();
        for raw in input.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (dir, field) = if let Some(f) = raw.strip_prefix('-') {
                (SortDirection::Desc, f)
            } else if let Some(f) = raw.strip_prefix('+') {
                (SortDirection::Asc, f)
            } else {
                (SortDirection::Asc, raw)
            };
            if !allowed_fields.contains(&field) {
                return Err(format!("invalid sort field '{field}'"));
            }
            specs.push(Self {
                field: field.to_string(),
                direction: dir,
            });
        }
        Ok(specs)
    }
}

/// Filter operator for declarative REST query filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterOp {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Contains,
}

/// Typed filter predicate validated against an allowlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterSpec {
    pub field: String,
    pub op: FilterOp,
    pub value: String,
}

impl FilterSpec {
    pub fn parse(expr: &str, allowed_fields: &[&str]) -> Result<Self, String> {
        let parts: Vec<&str> = expr.splitn(3, ':').collect();
        if parts.len() != 3 {
            return Err("filter must match 'field:op:value'".to_string());
        }
        let field = parts[0].trim();
        if !allowed_fields.contains(&field) {
            return Err(format!("invalid filter field '{field}'"));
        }
        let op = match parts[1].trim() {
            "eq" => FilterOp::Eq,
            "ne" => FilterOp::Ne,
            "gt" => FilterOp::Gt,
            "gte" => FilterOp::Gte,
            "lt" => FilterOp::Lt,
            "lte" => FilterOp::Lte,
            "contains" => FilterOp::Contains,
            other => return Err(format!("unsupported filter operator '{other}'")),
        };
        Ok(Self {
            field: field.to_string(),
            op,
            value: parts[2].to_string(),
        })
    }
}

/// Bounded offset pagination request with hard ceiling against memory exhaustion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    pub page: u64,
    pub per_page: u64,
}

impl PageRequest {
    pub const MAX_PER_PAGE: u64 = 100;

    pub fn new(page: u64, per_page: u64) -> Self {
        Self {
            page: page.max(1),
            per_page: per_page.clamp(1, Self::MAX_PER_PAGE),
        }
    }

    pub fn offset(&self) -> u64 {
        (self.page - 1) * self.per_page
    }
}

/// Standardized paginated REST response envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    pub page: u64,
    pub per_page: u64,
    pub total_items: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_prev: bool,
}

impl<T> PageResponse<T> {
    pub fn new(items: Vec<T>, req: PageRequest, total_items: u64) -> Self {
        let total_pages = total_items.div_ceil(req.per_page).max(1);
        Self {
            items,
            page: req.page,
            per_page: req.per_page,
            total_items,
            total_pages,
            has_next: req.page < total_pages,
            has_prev: req.page > 1,
        }
    }
}

/// API Version representation supporting URL prefixes (`/api/v1`) and headers (`Accept-Version`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiVersion(String);

impl ApiVersion {
    pub fn v1() -> Self {
        Self("v1".to_string())
    }

    pub fn v2() -> Self {
        Self("v2".to_string())
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let clean = input.trim().to_ascii_lowercase();
        if clean.starts_with('v')
            && clean.len() >= 2
            && clean[1..].chars().all(|c| c.is_ascii_digit() || c == '.')
        {
            Ok(Self(clean))
        } else {
            Err(format!(
                "invalid API version '{input}' (expected e.g. v1, v2)"
            ))
        }
    }

    pub fn prefix(&self) -> String {
        format!("/api/{}", self.0)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Negotiated wire representation format for HTTP responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaFormat {
    Json,
    Xml,
    Yaml,
    PlainText,
}

impl MediaFormat {
    pub fn content_type(&self) -> &'static str {
        match self {
            Self::Json => "application/json; charset=utf-8",
            Self::Xml => "application/xml; charset=utf-8",
            Self::Yaml => "application/yaml; charset=utf-8",
            Self::PlainText => "text/plain; charset=utf-8",
        }
    }
}

/// RFC 9110 `Accept` header content negotiator supporting `q=` weights.
pub struct ContentNegotiator;

impl ContentNegotiator {
    pub fn negotiate(accept_header: Option<&str>) -> MediaFormat {
        let Some(raw) = accept_header else {
            return MediaFormat::Json;
        };
        let mut best: Option<(f32, MediaFormat)> = None;
        for part in raw.split(',') {
            let mut segments = part.split(';').map(str::trim);
            let mime = segments.next().unwrap_or("").to_ascii_lowercase();
            let mut q = 1.0f32;
            for param in segments {
                if let Some(qval) = param.strip_prefix("q=")
                    && let Ok(parsed) = qval.parse::<f32>()
                {
                    q = parsed.clamp(0.0, 1.0);
                }
            }
            if q <= 0.0 {
                continue;
            }
            let fmt = match mime.as_str() {
                "application/json" | "*/*" => Some(MediaFormat::Json),
                "application/xml" | "text/xml" => Some(MediaFormat::Xml),
                "application/yaml" | "text/yaml" | "application/x-yaml" => Some(MediaFormat::Yaml),
                "text/plain" => Some(MediaFormat::PlainText),
                _ => None,
            };
            if let Some(f) = fmt
                && best.map(|(bq, _)| q > bq).unwrap_or(true)
            {
                best = Some((q, f));
            }
        }
        best.map(|(_, f)| f).unwrap_or(MediaFormat::Json)
    }

    /// Serializes any `serde_json::Value` into the negotiated wire format.
    pub fn serialize(value: &serde_json::Value, format: MediaFormat) -> String {
        match format {
            MediaFormat::Json => serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string()),
            MediaFormat::Xml => format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
                value_to_xml("response", value)
            ),
            MediaFormat::Yaml => value_to_yaml(value, 0),
            MediaFormat::PlainText => match value {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            },
        }
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn value_to_xml(tag: &str, value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => format!("<{tag}/>"),
        serde_json::Value::Bool(b) => format!("<{tag}>{b}</{tag}>"),
        serde_json::Value::Number(n) => format!("<{tag}>{n}</{tag}>"),
        serde_json::Value::String(s) => format!("<{tag}>{}</{tag}>", escape_xml(s)),
        serde_json::Value::Array(arr) => {
            let inner: String = arr.iter().map(|item| value_to_xml("item", item)).collect();
            format!("<{tag}>{inner}</{tag}>")
        }
        serde_json::Value::Object(map) => {
            let inner: String = map.iter().map(|(k, v)| value_to_xml(k, v)).collect();
            format!("<{tag}>{inner}</{tag}>")
        }
    }
}

fn value_to_yaml(value: &serde_json::Value, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => format!("\"{}\"", s.replace('"', "\\\"")),
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                return "[]".to_string();
            }
            arr.iter()
                .map(|item| format!("{pad}- {}", value_to_yaml(item, indent + 2).trim_start()))
                .collect::<Vec<_>>()
                .join("\n")
        }
        serde_json::Value::Object(map) => {
            if map.is_empty() {
                return "{}".to_string();
            }
            map.iter()
                .map(|(k, v)| match v {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => {
                        format!("{pad}{k}:\n{}", value_to_yaml(v, indent + 2))
                    }
                    _ => format!("{pad}{k}: {}", value_to_yaml(v, indent + 2)),
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    }
}

/// Parsed part from an RFC 7578 `multipart/form-data` upload payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartPart {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Vec<u8>,
}

/// Parses an RFC 7578 `multipart/form-data` request body with strict byte-cap & filename sanitization.
pub fn parse_multipart(
    content_type_header: &str,
    body: &[u8],
    max_total_bytes: usize,
) -> Result<Vec<MultipartPart>, String> {
    if body.len() > max_total_bytes {
        return Err(format!(
            "multipart payload size {} exceeds limit {}",
            body.len(),
            max_total_bytes
        ));
    }
    let boundary = content_type_header
        .split(';')
        .map(str::trim)
        .find_map(|seg| seg.strip_prefix("boundary="))
        .map(|b| b.trim_matches('"'))
        .filter(|b| !b.is_empty())
        .ok_or_else(|| "missing multipart boundary in Content-Type".to_string())?;

    let delimiter = format!("--{boundary}").into_bytes();
    let mut parts = Vec::new();
    let mut pos = 0usize;

    while let Some(rel) = find_subslice(&body[pos..], &delimiter) {
        let start = pos + rel + delimiter.len();
        if start + 2 <= body.len() && &body[start..start + 2] == b"--" {
            break;
        }
        let part_start = if start + 2 <= body.len() && &body[start..start + 2] == b"\r\n" {
            start + 2
        } else if start < body.len() && body[start] == b'\n' {
            start + 1
        } else {
            start
        };
        let Some(next_rel) = find_subslice(&body[part_start..], &delimiter) else {
            break;
        };
        let mut raw_part = &body[part_start..part_start + next_rel];
        if raw_part.ends_with(b"\r\n") {
            raw_part = &raw_part[..raw_part.len() - 2];
        } else if raw_part.ends_with(b"\n") {
            raw_part = &raw_part[..raw_part.len() - 1];
        }

        let (hdr_bytes, data_bytes) = if let Some(sep) = find_subslice(raw_part, b"\r\n\r\n") {
            (&raw_part[..sep], &raw_part[sep + 4..])
        } else if let Some(sep) = find_subslice(raw_part, b"\n\n") {
            (&raw_part[..sep], &raw_part[sep + 2..])
        } else {
            return Err("malformed multipart section: missing header separator".to_string());
        };

        let hdr_str = std::str::from_utf8(hdr_bytes)
            .map_err(|_| "invalid UTF-8 in multipart headers".to_string())?;
        let mut name = None;
        let mut filename = None;
        let mut content_type = None;
        for line in hdr_str.lines() {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("content-disposition:") {
                for seg in line.split(';').map(str::trim) {
                    if let Some(n) = seg.strip_prefix("name=") {
                        name = Some(n.trim_matches('"').to_string());
                    } else if let Some(f) = seg.strip_prefix("filename=") {
                        let raw_name = f.trim_matches('"');
                        let safe = raw_name
                            .rsplit(['/', '\\'])
                            .next()
                            .unwrap_or("")
                            .replace("..", "");
                        if !safe.is_empty() {
                            filename = Some(safe);
                        }
                    }
                }
            } else if lower.starts_with("content-type:") {
                content_type = line.split_once(':').map(|(_, v)| v.trim().to_string());
            }
        }

        let field_name =
            name.ok_or_else(|| "multipart part missing Content-Disposition name".to_string())?;
        parts.push(MultipartPart {
            name: field_name,
            filename,
            content_type,
            data: data_bytes.to_vec(),
        });
        pos = part_start + next_rel;
    }

    Ok(parts)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Normalizes route prefixes + paths cleanly (e.g. `"/api/v1"` + `"/users"` -> `"/api/v1/users"`).
pub fn join_route_path(prefix: &str, path: &str) -> String {
    let p = prefix.trim().trim_end_matches('/');
    let s = path.trim();
    if p.is_empty() {
        if s.starts_with('/') {
            s.to_string()
        } else {
            format!("/{s}")
        }
    } else if s.is_empty() || s == "/" {
        if p.starts_with('/') {
            p.to_string()
        } else {
            format!("/{p}")
        }
    } else if s.starts_with('/') {
        format!(
            "{}{s}",
            if p.starts_with('/') {
                p.to_string()
            } else {
                format!("/{p}")
            }
        )
    } else {
        format!(
            "{}/{s}",
            if p.starts_with('/') {
                p.to_string()
            } else {
                format!("/{p}")
            }
        )
    }
}

/// Scoped route group supporting nested prefixes, tags, and duplicate-route detection.
pub struct RouteGroup {
    prefix: String,
    tag: Option<String>,
    pub(crate) router: Router,
    pub(crate) routes: Vec<RouteInfo>,
    pub(crate) seen: HashSet<(String, String)>,
}

impl RouteGroup {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            tag: None,
            router: Router::new(),
            routes: Vec::new(),
            seen: HashSet::new(),
        }
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    fn record_route(&mut self, method: &str, full_path: &str, summary: Option<String>) {
        let key = (method.to_string(), full_path.to_string());
        assert!(
            self.seen.insert(key),
            "route conflict detected: {method} {full_path} is already registered"
        );
        self.routes.push(RouteInfo {
            method: method.to_string(),
            path: full_path.to_string(),
            summary,
            tag: self.tag.clone(),
        });
    }

    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("GET", &full, None);
        self.router = self.router.route(&full, get(handler));
        self
    }

    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("POST", &full, None);
        self.router = self.router.route(&full, post(handler));
        self
    }

    pub fn put<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("PUT", &full, None);
        self.router = self.router.route(&full, put(handler));
        self
    }

    pub fn patch<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("PATCH", &full, None);
        self.router = self.router.route(&full, patch(handler));
        self
    }

    pub fn delete<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("DELETE", &full, None);
        self.router = self.router.route(&full, delete(handler));
        self
    }

    pub fn head<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("HEAD", &full, None);
        self.router = self.router.route(&full, head(handler));
        self
    }

    pub fn options<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        let full = join_route_path(&self.prefix, path);
        self.record_route("OPTIONS", &full, None);
        self.router = self.router.route(&full, options(handler));
        self
    }

    /// Nests a child `RouteGroup` under `sub_prefix`.
    pub fn group<F>(mut self, sub_prefix: &str, configure: F) -> Self
    where
        F: FnOnce(RouteGroup) -> RouteGroup,
    {
        let combined = join_route_path(&self.prefix, sub_prefix);
        let child = configure(RouteGroup::new(combined));
        for r in child.routes {
            let key = (r.method.clone(), r.path.clone());
            assert!(
                self.seen.insert(key),
                "route conflict detected: {} {} is already registered",
                r.method,
                r.path
            );
            self.routes.push(r);
        }
        self.router = self.router.merge(child.router);
        self
    }
}

/// Controller abstraction for grouping cohesive REST endpoints under a base prefix & OpenAPI tag.
pub trait Controller: Sized {
    fn base_path(&self) -> &str;
    fn tag(&self) -> &str {
        "default"
    }
    fn register(self, group: RouteGroup) -> RouteGroup;
}
