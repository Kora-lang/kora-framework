//! Security (PII/Secret Log Redaction, Malformed W3C Traceparent Rejection) & Perf Tests for `kora-observability`.

use kora_observability::{DistributedTracer, LogLevel, Logger, MetricsRegistry, TraceParent};
use std::collections::BTreeMap;
use std::time::Instant;

#[test]
fn security_redacts_all_sensitive_fields_and_rejects_malformed_traceparents() {
    let mut fields = BTreeMap::new();
    fields.insert("authorization".into(), "Bearer top_secret_jwt".into());
    fields.insert("password".into(), "hunter2".into());
    fields.insert("api_key".into(), "sk_live_999".into());
    fields.insert("credit_card".into(), "4242-4242".into());
    fields.insert("order_id".into(), "ord_123".into());
    let out = Logger::format(LogLevel::Info, "billing", "payment attempt", fields);
    assert!(!out.contains("top_secret_jwt"));
    assert!(!out.contains("hunter2"));
    assert!(!out.contains("sk_live_999"));
    assert!(out.contains("ord_123"));

    // All-zero trace_id / span_id forbidden by W3C Trace Context spec
    assert!(TraceParent::parse("00-00000000000000000000000000000000-0000000000000001-01").is_err());
    assert!(TraceParent::parse("00-4bf92f3577b34da6a3ce929d0e0e4736-0000000000000000-01").is_err());
    assert!(TraceParent::parse("malformed").is_err());
}

#[test]
fn perf_records_50k_metrics_and_exports_prometheus_and_otlp_fast() {
    let reg = MetricsRegistry::new();
    let tracer = DistributedTracer::new("perf-svc");
    let root = TraceParent::new_root();

    let t0 = Instant::now();
    for i in 0..50_000 {
        reg.inc("requests_total");
        if i % 100 == 0 {
            reg.observe_histogram("latency_ms", (i % 50) as f64, &[5.0, 20.0, 100.0]);
        }
    }
    let prom = reg.render_prometheus();
    assert!(prom.contains("requests_total 50000"));

    for _ in 0..200 {
        let child = root.next_child();
        tracer.record_span(
            &child,
            Some(root.parent_span_id.clone()),
            "op",
            10_000,
            true,
            BTreeMap::new(),
        );
    }
    let otlp = tracer.export_otlp_json();
    assert!(otlp.contains("perf-svc"));
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Observability metrics/tracing regression: {:?}",
        t0.elapsed()
    );
}
