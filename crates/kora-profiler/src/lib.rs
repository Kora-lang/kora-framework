//! Execution Span Profiler & Latency Percentile Analyzer (p50/p95/p99) for Kora.

use serde::Serialize;
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct SpanSummary {
    pub label: String,
    pub samples: usize,
    pub min_us: u128,
    pub avg_us: f64,
    pub p50_us: u128,
    pub p95_us: u128,
    pub p99_us: u128,
    pub max_us: u128,
}

/// Stateless quick timing helpers (backward-compatible API).
pub struct Profiler;

impl Profiler {
    pub fn measure_ms<F: FnOnce() -> R, R>(label: &str, f: F) -> (R, u128) {
        let start = Instant::now();
        let result = f();
        let elapsed = start.elapsed().as_millis();
        println!("[Profiler] {label}: {elapsed} ms");
        (result, elapsed)
    }

    pub fn measure_us<F: FnOnce() -> R, R>(f: F) -> (R, u128) {
        let start = Instant::now();
        let result = f();
        (result, start.elapsed().as_micros())
    }
}

/// Multi-span statistical profiler computing min/avg/p50/p95/p99/max latencies.
#[derive(Default)]
pub struct SpanProfiler {
    samples: BTreeMap<String, Vec<u128>>,
}

impl SpanProfiler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_us(&mut self, label: impl Into<String>, duration_us: u128) {
        self.samples
            .entry(label.into())
            .or_default()
            .push(duration_us);
    }

    pub fn trace<F: FnOnce() -> R, R>(&mut self, label: impl Into<String>, f: F) -> R {
        let start = Instant::now();
        let res = f();
        self.record_us(label, start.elapsed().as_micros());
        res
    }

    pub fn summarize(&self, label: &str) -> Option<SpanSummary> {
        let raw = self.samples.get(label)?;
        if raw.is_empty() {
            return None;
        }
        let mut sorted = raw.clone();
        sorted.sort_unstable();
        let sum: u128 = sorted.iter().sum();
        let len = sorted.len();

        Some(SpanSummary {
            label: label.to_string(),
            samples: len,
            min_us: sorted[0],
            avg_us: (sum as f64) / (len as f64),
            p50_us: percentile_at(&sorted, 50.0),
            p95_us: percentile_at(&sorted, 95.0),
            p99_us: percentile_at(&sorted, 99.0),
            max_us: sorted[len - 1],
        })
    }

    pub fn export_json(&self) -> Result<String, String> {
        let summaries: Vec<SpanSummary> = self
            .samples
            .keys()
            .filter_map(|k| self.summarize(k))
            .collect();
        serde_json::to_string_pretty(&summaries).map_err(|e| e.to_string())
    }
}

fn percentile_at(sorted: &[u128], p: f64) -> u128 {
    let idx = (((p / 100.0) * (sorted.len() as f64)).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_latency_percentiles_accurately() {
        let mut prof = SpanProfiler::new();
        for v in 1..=100u128 {
            prof.record_us("db.query", v * 10);
        }
        let summary = prof.summarize("db.query").expect("summary exists");
        assert_eq!(summary.samples, 100);
        assert_eq!(summary.min_us, 10);
        assert_eq!(summary.p50_us, 500);
        assert_eq!(summary.p95_us, 950);
        assert_eq!(summary.p99_us, 990);
        assert_eq!(summary.max_us, 1000);
        assert!(prof.export_json().unwrap().contains("\"p99_us\": 990"));
    }
}
