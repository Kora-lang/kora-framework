//! Statistical Integrity, Regression Detection, and Safety Tests for `kora-bench`.

use kora_bench::{BenchmarkHarness, BenchmarkReport};

#[test]
fn verifies_zero_iter_safety_and_regression_detection_accuracy() {
    // 0 measured iterations must clamp safely to 1 without dividing by zero
    let report = BenchmarkHarness::run_sync("safe-zero-iter", 0, 0, || {
        std::hint::black_box(1 + 1);
    });
    assert!(report.requests_per_sec.is_finite() && report.requests_per_sec > 0.0);

    let baseline = BenchmarkReport {
        framework: "kora".into(),
        requests_per_sec: 100_000.0,
        p50_ms: 0.01,
        p95_ms: 0.02,
        p99_ms: 0.05,
        memory_rss_mb: 12.0,
        binary_size_mb: 4.0,
    };
    let slower = BenchmarkReport {
        requests_per_sec: 80_000.0,
        ..baseline.clone()
    };
    let cmp = BenchmarkHarness::compare_baseline(&baseline, &slower, 10.0);
    assert!(
        cmp.regressed,
        "20% drop must trigger regression alert for 10% threshold"
    );
    assert!((cmp.delta_percent - (-20.0)).abs() < 1e-6);
}
