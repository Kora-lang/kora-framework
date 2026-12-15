//! Reliability (Guaranteed Teardown, Fuzz Crash Isolation, Deterministic Property Seeds) & Stress Tests for `kora-testing`.

use kora_testing::{FuzzRunner, PropertyTester, SnapshotStore, StressRunner, TestSuite};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[tokio::test]
async fn verifies_fuzz_crash_containment_deterministic_properties_and_stress_throughput() {
    // 1. Fuzz runner isolates panics without crashing the process
    let fuzz = FuzzRunner::run(7, 50, &[b"A"], |bytes| {
        if bytes.len() > 2 && bytes[0] % 2 == 0 {
            panic!("simulated parser crash");
        }
    });
    assert_eq!(fuzz.executions, 50);
    assert!(fuzz.crashes > 0);
    assert!(fuzz.first_crash_hex.is_some());

    // 2. Property tester catches failing invariant deterministically
    let prop = PropertyTester::new(99, 100);
    let err = prop
        .check("false_invariant", |rng| rng.next_i64_range(0, 10) < 5)
        .unwrap_err();
    assert!(err.contains("seed=99"));

    // 3. Snapshot mismatch produces clear diff
    let mut snaps = SnapshotStore::new();
    snaps.record("v1", "expected");
    assert!(
        snaps
            .assert_match("v1", "changed")
            .unwrap_err()
            .contains("mismatch")
    );

    // 4. Teardown runs even when test panics
    let cleaned = Arc::new(AtomicBool::new(false));
    let cleaned_c = cleaned.clone();
    let mut suite = TestSuite::new("teardown-safety");
    suite.run_case(
        "boom",
        || panic!("boom"),
        move || {
            cleaned_c.store(true, Ordering::SeqCst);
        },
    );
    assert!(cleaned.load(Ordering::SeqCst));

    // 5. Concurrent stress test measures real ops/sec
    let stress = StressRunner::run_concurrent(8, 100, |_i| async { Ok(()) }).await;
    assert_eq!(stress.total_ops, 800);
    assert_eq!(stress.errors, 0);
    assert!(stress.ops_per_sec > 1_000.0);
}
