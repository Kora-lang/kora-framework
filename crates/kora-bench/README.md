# kora-bench

> **Kora Real Statistical Quantitative Benchmark Engine**

Executes real warmup + measured benchmark iterations, computes throughput (`ops/sec`) and latency percentiles (`p50`, `p95`, `p99`), and detects performance regressions against saved baselines.

---

## Architectural Role & Pipeline

- **Pipeline Placement:** Performance Verification — powers the `kora bench` CLI command.
- **License:** GNU Affero General Public License v3 (AGPL-3.0)
- **File Support:** Fully supports `.kora` and `.kr` projects.

---

## Key Types & Public API

- `BenchmarkHarness::run_sync(name, warmup_iters, measured_iters, f)`
- `BenchmarkHarness::compare_baseline(baseline, current, max_drop_percent)`
- `BenchmarkReport`
- `RegressionResult`

---

## Security & Invariants

- **Memory Safety:** 100% safe Rust. Compiles under `#![forbid(unsafe_code)]`.
- **Anti-Stub Guarantee:** Zero simulated or hardcoded benchmark numbers; every reported throughput and percentile value comes from real `Instant` execution timing.

---

### Testing this Crate

```bash
cargo test -p kora-bench
cargo clippy -p kora-bench --all-targets -- -D warnings
```
