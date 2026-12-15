//! Edge-Case Safety and High-Volume Percentile Performance Tests for `kora-profiler`.

use kora_profiler::SpanProfiler;
use std::time::Instant;

#[test]
fn handles_empty_profiler_and_computes_20k_span_percentiles_fast() {
    let empty = SpanProfiler::new();
    assert!(empty.summarize("missing").is_none());

    let mut profiler = SpanProfiler::new();
    let t0 = Instant::now();
    for i in 1..=20_000u128 {
        profiler.record_us("db.query", i % 500 + 1);
    }
    let summary = profiler.summarize("db.query").unwrap();
    assert_eq!(summary.samples, 20_000);
    assert!(summary.p99_us >= summary.p95_us);
    assert!(summary.p95_us >= summary.p50_us);
    let json = profiler.export_json().unwrap();
    assert!(json.contains("db.query"));
    assert!(
        t0.elapsed().as_millis() < 1500,
        "Profiler percentile calculation regression: {:?}",
        t0.elapsed()
    );
}
