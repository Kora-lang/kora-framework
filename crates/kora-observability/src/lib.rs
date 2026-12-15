//! Structured JSON Logging with PII Redaction, Prometheus Metrics Exposition
//! (Counters, Gauges, Histograms), and Dependency Health Probes for Kora.

pub mod tracing;
pub use tracing::{DistributedTracer, TraceParent, TraceSpan};

use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Structured log severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "authorization",
    "api_key",
    "apikey",
    "access_token",
    "refresh_token",
    "credit_card",
    "cvv",
    "ssn",
];

/// Automatically redacts sensitive keys (passwords, JWTs, API keys, PII) before log serialization.
pub fn redact_fields(fields: BTreeMap<String, String>) -> BTreeMap<String, String> {
    fields
        .into_iter()
        .map(|(k, v)| {
            let lower = k.to_ascii_lowercase();
            let is_sensitive = SENSITIVE_KEYS.iter().any(|s| lower.contains(s));
            if is_sensitive {
                (k, "[REDACTED]".to_string())
            } else {
                (k, v)
            }
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct LogRecord<'a> {
    pub level: &'static str,
    pub message: &'a str,
    pub target: &'a str,
    pub timestamp_ms: u128,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

pub struct Logger;

impl Logger {
    fn now_ms() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    }

    pub fn format(
        level: LogLevel,
        target: &str,
        message: &str,
        fields: BTreeMap<String, String>,
    ) -> String {
        let rec = LogRecord {
            level: level.as_str(),
            message,
            target,
            timestamp_ms: Self::now_ms(),
            fields: redact_fields(fields),
        };
        serde_json::to_string(&rec).unwrap_or_else(|_| {
            format!(
                "{{\"level\":\"{}\",\"target\":\"{}\",\"message\":\"serialization_error\"}}",
                level.as_str(),
                target
            )
        })
    }

    pub fn info(target: &str, message: &str) -> String {
        Self::format(LogLevel::Info, target, message, BTreeMap::new())
    }

    pub fn warn(target: &str, message: &str) -> String {
        Self::format(LogLevel::Warn, target, message, BTreeMap::new())
    }

    pub fn error(target: &str, message: &str) -> String {
        Self::format(LogLevel::Error, target, message, BTreeMap::new())
    }

    pub fn with_fields(
        level: LogLevel,
        target: &str,
        message: &str,
        fields: BTreeMap<String, String>,
    ) -> String {
        Self::format(level, target, message, fields)
    }
}

#[derive(Debug, Clone)]
struct HistogramState {
    buckets: Vec<f64>,
    bucket_counts: Vec<u64>,
    count: u64,
    sum: f64,
}

impl HistogramState {
    fn new(mut buckets: Vec<f64>) -> Self {
        buckets.sort_by(|a, b| a.total_cmp(b));
        let len = buckets.len();
        Self {
            buckets,
            bucket_counts: vec![0; len],
            count: 0,
            sum: 0.0,
        }
    }

    fn observe(&mut self, value: f64) {
        self.count += 1;
        self.sum += value;
        for (idx, bound) in self.buckets.iter().enumerate() {
            if value <= *bound {
                self.bucket_counts[idx] += 1;
            }
        }
    }
}

#[derive(Default)]
struct MetricsInner {
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, f64>,
    histograms: BTreeMap<String, HistogramState>,
}

/// Thread-safe Prometheus-compatible Metrics Registry (Counters, Gauges, Histograms).
#[derive(Clone, Default)]
pub struct MetricsRegistry {
    inner: Arc<Mutex<MetricsInner>>,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inc(&self, name: &str) {
        self.inc_by(name, 1);
    }

    pub fn inc_by(&self, name: &str, delta: u64) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard.counters.entry(name.to_string()).or_insert(0) += delta;
        }
    }

    pub fn get(&self, name: &str) -> u64 {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.counters.get(name).copied())
            .unwrap_or(0)
    }

    pub fn set_gauge(&self, name: &str, value: f64) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.gauges.insert(name.to_string(), value);
        }
    }

    pub fn get_gauge(&self, name: &str) -> f64 {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.gauges.get(name).copied())
            .unwrap_or(0.0)
    }

    pub fn observe_histogram(&self, name: &str, value: f64, buckets: &[f64]) {
        if let Ok(mut guard) = self.inner.lock() {
            let hist = guard
                .histograms
                .entry(name.to_string())
                .or_insert_with(|| HistogramState::new(buckets.to_vec()));
            hist.observe(value);
        }
    }

    /// Exports all registered Counters, Gauges, and Histograms in Prometheus text format.
    pub fn render_prometheus(&self) -> String {
        let Ok(guard) = self.inner.lock() else {
            return String::new();
        };
        let mut out = String::new();

        for (name, val) in &guard.counters {
            out.push_str(&format!("# TYPE {name} counter\n{name} {val}\n"));
        }
        for (name, val) in &guard.gauges {
            out.push_str(&format!("# TYPE {name} gauge\n{name} {val}\n"));
        }
        for (name, hist) in &guard.histograms {
            out.push_str(&format!("# TYPE {name} histogram\n"));
            for (bound, count) in hist.buckets.iter().zip(hist.bucket_counts.iter()) {
                out.push_str(&format!("{name}_bucket{{le=\"{bound}\"}} {count}\n"));
            }
            out.push_str(&format!("{name}_bucket{{le=\"+Inf\"}} {}\n", hist.count));
            out.push_str(&format!("{name}_sum {}\n", hist.sum));
            out.push_str(&format!("{name}_count {}\n", hist.count));
        }

        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Clone, Serialize)]
pub struct DependencyHealth {
    pub name: String,
    pub status: HealthStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthReport {
    pub status: HealthStatus,
    pub checks: Vec<DependencyHealth>,
}

/// Aggregates dependency liveness/readiness checks for `/health/ready`.
#[derive(Default)]
pub struct HealthRegistry {
    checks: Vec<DependencyHealth>,
}

impl HealthRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(
        &mut self,
        name: impl Into<String>,
        status: HealthStatus,
        detail: impl Into<String>,
    ) {
        self.checks.push(DependencyHealth {
            name: name.into(),
            status,
            detail: detail.into(),
        });
    }

    pub fn report(&self) -> HealthReport {
        let overall = if self
            .checks
            .iter()
            .any(|c| c.status == HealthStatus::Unhealthy)
        {
            HealthStatus::Unhealthy
        } else if self
            .checks
            .iter()
            .any(|c| c.status == HealthStatus::Degraded)
        {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };
        HealthReport {
            status: overall,
            checks: self.checks.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_structured_json_record_and_redacts_secrets() {
        let log = Logger::info("http", "request received");
        assert!(log.contains("\"level\":\"INFO\""));
        assert!(log.contains("\"message\":\"request received\""));

        let mut fields = BTreeMap::new();
        fields.insert("user_id".to_string(), "42".to_string());
        fields.insert(
            "authorization".to_string(),
            "Bearer super_secret".to_string(),
        );
        fields.insert("password".to_string(), "hunter2".to_string());
        let redacted = Logger::with_fields(LogLevel::Warn, "auth", "login retry", fields);
        assert!(redacted.contains("\"user_id\":\"42\""));
        assert!(redacted.contains("\"authorization\":\"[REDACTED]\""));
        assert!(redacted.contains("\"password\":\"[REDACTED]\""));
        assert!(!redacted.contains("super_secret"));
        assert!(!redacted.contains("hunter2"));
    }

    #[test]
    fn tracks_counters_gauges_histograms_and_exports_prometheus() {
        let metrics = MetricsRegistry::new();
        metrics.inc("http_requests_total");
        metrics.inc("http_requests_total");
        assert_eq!(metrics.get("http_requests_total"), 2);

        metrics.set_gauge("active_connections", 18.0);
        assert_eq!(metrics.get_gauge("active_connections"), 18.0);

        metrics.observe_histogram("http_latency_ms", 4.5, &[1.0, 5.0, 25.0]);
        metrics.observe_histogram("http_latency_ms", 12.0, &[1.0, 5.0, 25.0]);

        let prom = metrics.render_prometheus();
        assert!(prom.contains("# TYPE http_requests_total counter\nhttp_requests_total 2"));
        assert!(prom.contains("# TYPE active_connections gauge\nactive_connections 18"));
        assert!(prom.contains("http_latency_ms_bucket{le=\"5\"} 1"));
        assert!(prom.contains("http_latency_ms_count 2"));
    }

    #[test]
    fn aggregates_dependency_health_probes() {
        let mut health = HealthRegistry::new();
        health.record("postgres", HealthStatus::Healthy, "pool ready");
        health.record("redis", HealthStatus::Degraded, "high latency");
        let report = health.report();
        assert_eq!(report.status, HealthStatus::Degraded);
        assert_eq!(report.checks.len(), 2);
    }

    #[test]
    fn w3c_traceparent_and_otlp_export_work() {
        let root = TraceParent::new_root();
        let header = root.to_header_value();
        let parsed = TraceParent::parse(&header).unwrap();
        assert_eq!(parsed, root);

        let child = parsed.next_child();
        assert_eq!(child.trace_id, root.trace_id);
        assert_ne!(child.parent_span_id, root.parent_span_id);

        let tracer = DistributedTracer::new("orders-api");
        let mut attrs = std::collections::BTreeMap::new();
        attrs.insert("http.method".into(), "POST".into());
        tracer.record_span(
            &child,
            Some(root.parent_span_id.clone()),
            "POST /api/v1/orders",
            1_250_000,
            true,
            attrs,
        );
        let otlp = tracer.export_otlp_json();
        assert!(otlp.contains("resourceSpans"));
        assert!(otlp.contains("orders-api"));
    }
}
