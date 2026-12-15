//! W3C Trace Context (`traceparent`) & OpenTelemetry-Compatible Distributed Tracing for Kora.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

static SPAN_SEQ: AtomicU64 = AtomicU64::new(1);

fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

/// W3C Trace Context `traceparent` header representation (`00-<trace_id>-<span_id>-<flags>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceParent {
    pub version: String,
    pub trace_id: String,
    pub parent_span_id: String,
    pub trace_flags: u8,
}

impl TraceParent {
    pub fn new_root() -> Self {
        let hi = now_nanos();
        let lo = SPAN_SEQ.fetch_add(1, Ordering::SeqCst);
        let trace_id = format!("{hi:016x}{lo:016x}");
        let span_id = format!("{:016x}", (hi ^ (lo.wrapping_mul(0x9e37_79b9_7f4a_7c15))));
        Self {
            version: "00".to_string(),
            trace_id,
            parent_span_id: span_id,
            trace_flags: 0x01,
        }
    }

    pub fn parse(header: &str) -> Result<Self, String> {
        let parts: Vec<&str> = header.trim().split('-').collect();
        if parts.len() != 4 {
            return Err("invalid W3C traceparent: expected 4 hyphen-separated fields".to_string());
        }
        let (ver, tid, sid, flags_hex) = (parts[0], parts[1], parts[2], parts[3]);
        if ver.len() != 2 || tid.len() != 32 || sid.len() != 16 || flags_hex.len() != 2 {
            return Err("invalid W3C traceparent field lengths".to_string());
        }
        if !tid.chars().all(|c| c.is_ascii_hexdigit())
            || !sid.chars().all(|c| c.is_ascii_hexdigit())
            || tid.chars().all(|c| c == '0')
            || sid.chars().all(|c| c == '0')
        {
            return Err("invalid W3C traceparent hex identifiers".to_string());
        }
        let flags = u8::from_str_radix(flags_hex, 16)
            .map_err(|_| "invalid W3C traceparent flags".to_string())?;
        Ok(Self {
            version: ver.to_ascii_lowercase(),
            trace_id: tid.to_ascii_lowercase(),
            parent_span_id: sid.to_ascii_lowercase(),
            trace_flags: flags,
        })
    }

    pub fn to_header_value(&self) -> String {
        format!(
            "{}-{}-{}-{:02x}",
            self.version, self.trace_id, self.parent_span_id, self.trace_flags
        )
    }

    pub fn next_child(&self) -> Self {
        let seq = SPAN_SEQ.fetch_add(1, Ordering::SeqCst);
        let child_span = format!(
            "{:016x}",
            now_nanos() ^ seq.wrapping_mul(0xbf58_476d_1ce4_e5b9)
        );
        Self {
            version: self.version.clone(),
            trace_id: self.trace_id.clone(),
            parent_span_id: child_span,
            trace_flags: self.trace_flags,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceSpan {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub name: String,
    pub service: String,
    pub start_time_unix_nano: u64,
    pub end_time_unix_nano: u64,
    pub ok: bool,
    pub attributes: BTreeMap<String, String>,
}

/// In-memory OpenTelemetry-compatible distributed tracer exporting OTLP JSON payloads.
#[derive(Clone)]
pub struct DistributedTracer {
    service: String,
    spans: Arc<Mutex<Vec<TraceSpan>>>,
}

impl DistributedTracer {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            spans: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn record_span(
        &self,
        ctx: &TraceParent,
        parent_span_id: Option<String>,
        name: impl Into<String>,
        duration_ns: u64,
        ok: bool,
        attributes: BTreeMap<String, String>,
    ) {
        let end = now_nanos();
        let start = end.saturating_sub(duration_ns);
        self.spans.lock().unwrap().push(TraceSpan {
            trace_id: ctx.trace_id.clone(),
            span_id: ctx.parent_span_id.clone(),
            parent_span_id,
            name: name.into(),
            service: self.service.clone(),
            start_time_unix_nano: start,
            end_time_unix_nano: end,
            ok,
            attributes,
        });
    }

    pub fn spans(&self) -> Vec<TraceSpan> {
        self.spans.lock().unwrap().clone()
    }

    /// Exports recorded spans as an OTLP-compatible JSON resourceSpans document.
    pub fn export_otlp_json(&self) -> String {
        let spans = self.spans();
        serde_json::json!({
            "resourceSpans": [{
                "resource": {
                    "attributes": [
                        { "key": "service.name", "value": { "stringValue": self.service } }
                    ]
                },
                "scopeSpans": [{
                    "scope": { "name": "kora-observability" },
                    "spans": spans
                }]
            }]
        })
        .to_string()
    }
}
