//! Security (Cache-Flooding Memory Bound, Lock Ownership/Fencing) & Concurrency/Perf Tests for `kora-cache`.

use kora_cache::{LeaseLockManager, Singleflight, TtlCache};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[tokio::test]
async fn security_caps_memory_under_flooding_protects_locks_and_coalesces_stampedes() {
    // 1. Cache flooding DoS cannot exceed max_entries
    let cache = TtlCache::new(64);
    for i in 0..500 {
        cache.set(format!("flood:{i}"), i, Duration::from_secs(60));
    }
    assert!(cache.stats().entries <= 64);
    assert!(cache.stats().evictions >= 436);

    // 2. Unauthorized worker cannot release another owner's lease lock
    let locks = LeaseLockManager::new();
    let lease = locks
        .try_acquire("invoice:1", "worker-a", Duration::from_secs(30))
        .unwrap();
    assert!(!locks.release("invoice:1", "attacker", lease.fencing_token));
    assert!(!locks.release("invoice:1", "worker-a", lease.fencing_token + 1));
    assert!(locks.release("invoice:1", "worker-a", lease.fencing_token));

    // 3. 20 concurrent cache misses coalesce into 1 upstream execution
    let sf: Singleflight<usize> = Singleflight::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..20 {
        let sf_c = sf.clone();
        let calls_c = calls.clone();
        handles.push(tokio::spawn(async move {
            sf_c.execute("shared-key", || async move {
                calls_c.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(25)).await;
                Ok(42)
            })
            .await
        }));
    }
    for h in handles {
        assert_eq!(h.await.unwrap().unwrap(), 42);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn perf_executes_50k_ttl_cache_reads_and_writes_fast() {
    let cache = TtlCache::new(1024);
    let t0 = Instant::now();
    for i in 0..25_000usize {
        let k = format!("k:{}", i % 512);
        cache.set(k.clone(), i, Duration::from_secs(60));
        assert_eq!(cache.get(&k), Some(i));
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "TtlCache throughput regression: {:?}",
        t0.elapsed()
    );
}
