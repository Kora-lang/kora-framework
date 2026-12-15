//! Advanced Quality Assurance for Kora:
//! Property-Based Testing (seeded PRNG), Snapshot Testing, Fuzz Testing, and Async Stress Testing.

use serde::Serialize;
use std::collections::BTreeMap;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// Deterministic Xorshift64 PRNG for reproducible property-based testing & fuzzing.
#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn next_i64_range(&mut self, min: i64, max: i64) -> i64 {
        let span = (max as i128 - min as i128 + 1).max(1) as u64;
        min + ((self.next_u64() % span) as i64)
    }

    pub fn next_ascii_string(&mut self, max_len: usize) -> String {
        let len = (self.next_u64() as usize) % (max_len + 1);
        let mut out = String::with_capacity(len);
        for _ in 0..len {
            let ch = (32 + (self.next_u64() % 95) as u8) as char;
            out.push(ch);
        }
        out
    }
}

/// Property-Based Test Runner verifying universal invariants across generated cases.
pub struct PropertyTester {
    seed: u64,
    iterations: usize,
}

impl PropertyTester {
    pub fn new(seed: u64, iterations: usize) -> Self {
        Self {
            seed,
            iterations: iterations.max(1),
        }
    }

    pub fn check<F>(&self, property_name: &str, mut predicate: F) -> Result<usize, String>
    where
        F: FnMut(&mut SeededRng) -> bool,
    {
        let mut rng = SeededRng::new(self.seed);
        for iter in 0..self.iterations {
            if !predicate(&mut rng) {
                return Err(format!(
                    "property '{property_name}' falsified on iteration {iter} (seed={})",
                    self.seed
                ));
            }
        }
        Ok(self.iterations)
    }
}

/// Snapshot store verifying golden outputs with clear mismatch diagnostics.
#[derive(Debug, Default, Clone)]
pub struct SnapshotStore {
    snapshots: BTreeMap<String, String>,
}

impl SnapshotStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, name: impl Into<String>, content: impl Into<String>) {
        self.snapshots.insert(name.into(), content.into());
    }

    pub fn assert_match(&self, name: &str, actual: &str) -> Result<(), String> {
        let expected = self
            .snapshots
            .get(name)
            .ok_or_else(|| format!("snapshot '{name}' not found"))?;
        if expected == actual {
            Ok(())
        } else {
            Err(format!(
                "snapshot '{name}' mismatch:\n--- expected ---\n{expected}\n--- actual ---\n{actual}"
            ))
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FuzzReport {
    pub executions: usize,
    pub crashes: usize,
    pub first_crash_hex: Option<String>,
}

/// Mutation-based in-process fuzzing harness catching panics across mutated byte inputs.
pub struct FuzzRunner;

impl FuzzRunner {
    pub fn run<F>(seed: u64, iterations: usize, corpus: &[&[u8]], mut target: F) -> FuzzReport
    where
        F: FnMut(&[u8]),
    {
        let mut rng = SeededRng::new(seed);
        let mut crashes = 0usize;
        let mut first_crash_hex = None;

        for i in 0..iterations {
            let mut input = if !corpus.is_empty() {
                corpus[i % corpus.len()].to_vec()
            } else {
                Vec::new()
            };
            // Mutate 1..4 random bytes
            let flips = 1 + (rng.next_u64() as usize % 4);
            for _ in 0..flips {
                if input.is_empty() || rng.next_u64().is_multiple_of(3) {
                    input.push((rng.next_u64() & 0xff) as u8);
                } else {
                    let idx = (rng.next_u64() as usize) % input.len();
                    input[idx] ^= (rng.next_u64() & 0xff) as u8;
                }
            }

            let res = catch_unwind(AssertUnwindSafe(|| target(&input)));
            if res.is_err() {
                crashes += 1;
                if first_crash_hex.is_none() {
                    let hex: String = input.iter().map(|b| format!("{b:02x}")).collect();
                    first_crash_hex = Some(hex);
                }
            }
        }

        FuzzReport {
            executions: iterations,
            crashes,
            first_crash_hex,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StressReport {
    pub total_ops: usize,
    pub errors: usize,
    pub ops_per_sec: f64,
    pub p50_ms: f64,
    pub p99_ms: f64,
}

/// Concurrent async stress test runner measuring real throughput & tail latency under load.
pub struct StressRunner;

impl StressRunner {
    pub async fn run_concurrent<F, Fut>(
        concurrency: usize,
        ops_per_worker: usize,
        work: F,
    ) -> StressReport
    where
        F: Fn(usize) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
    {
        let workers = concurrency.max(1);
        let work = Arc::new(work);
        let errors = Arc::new(AtomicUsize::new(0));
        let start = Instant::now();
        let mut handles = Vec::with_capacity(workers);

        for w in 0..workers {
            let f = Arc::clone(&work);
            let errs = Arc::clone(&errors);
            handles.push(tokio::spawn(async move {
                let mut latencies_ns = Vec::with_capacity(ops_per_worker);
                for op in 0..ops_per_worker {
                    let t0 = Instant::now();
                    if f(w * ops_per_worker + op).await.is_err() {
                        errs.fetch_add(1, Ordering::Relaxed);
                    }
                    latencies_ns.push(t0.elapsed().as_nanos());
                }
                latencies_ns
            }));
        }

        let mut all_ns = Vec::with_capacity(workers * ops_per_worker);
        for h in handles {
            if let Ok(mut v) = h.await {
                all_ns.append(&mut v);
            }
        }
        let elapsed_secs = start.elapsed().as_secs_f64().max(1e-9);
        all_ns.sort_unstable();
        let pct = |p: f64| -> f64 {
            if all_ns.is_empty() {
                return 0.0;
            }
            let idx = (((p / 100.0) * (all_ns.len() as f64)).ceil() as usize)
                .saturating_sub(1)
                .min(all_ns.len() - 1);
            (all_ns[idx] as f64) / 1_000_000.0
        };

        StressReport {
            total_ops: all_ns.len(),
            errors: errors.load(Ordering::Relaxed),
            ops_per_sec: (all_ns.len() as f64) / elapsed_secs,
            p50_ms: pct(50.0),
            p99_ms: pct(99.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn property_snapshot_fuzz_and_stress_runners_work() {
        let tester = PropertyTester::new(1337, 200);
        let ran = tester
            .check("addition_commutativity", |rng| {
                let a = rng.next_i64_range(-10_000, 10_000);
                let b = rng.next_i64_range(-10_000, 10_000);
                a + b == b + a
            })
            .unwrap();
        assert_eq!(ran, 200);

        let mut snaps = SnapshotStore::new();
        snaps.record("openapi_v1", "{\"openapi\":\"3.1.0\"}");
        assert!(
            snaps
                .assert_match("openapi_v1", "{\"openapi\":\"3.1.0\"}")
                .is_ok()
        );
        assert!(snaps.assert_match("openapi_v1", "{}").is_err());

        let fuzz = FuzzRunner::run(42, 100, &[b"hello", b"{}"], |bytes| {
            let _ = std::str::from_utf8(bytes);
        });
        assert_eq!(fuzz.crashes, 0);

        let stress = StressRunner::run_concurrent(4, 25, |_i| async { Ok(()) }).await;
        assert_eq!(stress.total_ops, 100);
        assert_eq!(stress.errors, 0);
        assert!(stress.ops_per_sec > 0.0);
    }
}
