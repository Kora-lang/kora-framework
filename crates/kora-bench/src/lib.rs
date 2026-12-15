//! Real Statistical Quantitative Benchmark Engine for Kora.
//! Executes warmup + measured iterations, computes ops/sec & p50/p95/p99 latency percentiles,
//! and detects performance regressions against saved baselines.

use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkReport {
    pub framework: String,
    pub requests_per_sec: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub memory_rss_mb: f64,
    pub binary_size_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionResult {
    pub name: String,
    pub baseline_ops_per_sec: f64,
    pub current_ops_per_sec: f64,
    pub delta_percent: f64,
    pub regressed: bool,
}

pub struct BenchmarkHarness;

impl BenchmarkHarness {
    /// Executes real warmup + measured iterations and computes throughput and latency percentiles.
    pub fn run_sync<F: FnMut()>(
        name: &str,
        warmup_iters: usize,
        measured_iters: usize,
        mut f: F,
    ) -> BenchmarkReport {
        for _ in 0..warmup_iters {
            f();
        }
        let iters = measured_iters.max(1);
        let mut samples_ns = Vec::with_capacity(iters);
        let total_start = Instant::now();
        for _ in 0..iters {
            let t0 = Instant::now();
            f();
            samples_ns.push(t0.elapsed().as_nanos());
        }
        let total_secs = total_start.elapsed().as_secs_f64().max(1e-9);
        samples_ns.sort_unstable();

        let pct = |p: f64| -> f64 {
            let idx = (((p / 100.0) * (samples_ns.len() as f64)).ceil() as usize)
                .saturating_sub(1)
                .min(samples_ns.len() - 1);
            (samples_ns[idx] as f64) / 1_000_000.0
        };

        BenchmarkReport {
            framework: name.to_string(),
            requests_per_sec: (iters as f64) / total_secs,
            p50_ms: pct(50.0),
            p95_ms: pct(95.0),
            p99_ms: pct(99.0),
            memory_rss_mb: 0.0,
            binary_size_mb: 0.0,
        }
    }

    /// Compares a measured report against a baseline with a max allowed regression percentage.
    pub fn compare_baseline(
        baseline: &BenchmarkReport,
        current: &BenchmarkReport,
        max_drop_percent: f64,
    ) -> RegressionResult {
        let base = baseline.requests_per_sec.max(1e-9);
        let delta = ((current.requests_per_sec - base) / base) * 100.0;
        RegressionResult {
            name: current.framework.clone(),
            baseline_ops_per_sec: base,
            current_ops_per_sec: current.requests_per_sec,
            delta_percent: delta,
            regressed: delta < -max_drop_percent.abs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_real_sync_throughput_and_regression() {
        let report = BenchmarkHarness::run_sync("kora-hash-loop", 10, 200, || {
            let mut acc = 0u64;
            for i in 0..50u64 {
                acc = acc.wrapping_add(i * 31);
            }
            std::hint::black_box(acc);
        });
        assert!(report.requests_per_sec > 0.0);
        assert!(report.p99_ms >= report.p50_ms);

        let cmp = BenchmarkHarness::compare_baseline(&report, &report, 5.0);
        assert!(!cmp.regressed);
    }
}
