//! Security (CWE-22 LocalDiskStorageDriver & KoraFs, Email CRLF, SVG XSS) & Concurrency/Perf Tests for `kora-runtime`.

use kora_runtime::{
    CancellationToken, CpuThreadPool, KoraAlgo, KoraFs, LocalDiskStorageDriver, StorageDriver,
    SvgSanitizer, validate_email_address,
};
use std::time::Instant;

#[tokio::test]
async fn security_enforces_disk_storage_jail_svg_xss_sanitization_and_crlf_protection() {
    let root = std::env::temp_dir().join("kora_runtime_sec_test");
    let _ = std::fs::remove_dir_all(&root);
    let drv = LocalDiskStorageDriver::new(&root, "default", "https://cdn.kora-lang.org").unwrap();

    // CWE-22 path traversal must fail
    assert!(
        drv.put("../../etc/shadow", b"bad".to_vec(), "text/plain")
            .is_err()
    );
    let obj = drv
        .put("reports/q1.txt", b"safe-data".to_vec(), "text/plain")
        .unwrap();
    assert_eq!(obj.checksum.len(), 64);

    // KoraFs also blocks traversal
    let kfs = KoraFs::jailed(&root).unwrap();
    assert!(kfs.read_to_string("../outside.txt").is_err());

    // Email CRLF header injection blocked
    assert!(validate_email_address("victim@kora-lang.org\r\nBcc: attacker@evil.com").is_err());

    // SVG XSS script blocked
    let evil_svg = b"<svg><script>alert(1)</script><rect width=\"10\"/></svg>";
    assert!(SvgSanitizer::sanitize_or_verify(evil_svg).is_err());

    // Hierarchical cancellation propagates instantly
    let parent = CancellationToken::new();
    let child = parent.child_token();
    parent.cancel();
    assert!(child.is_cancelled());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn perf_cpu_thread_pool_parallel_map_and_algorithms() {
    let pool = CpuThreadPool::new(4);
    let t0 = Instant::now();
    let nums: Vec<u64> = (1..=2_000).collect();
    let out = pool.parallel_map(nums, |n| n * n + 1);
    assert_eq!(out.len(), 2_000);
    assert_eq!(out[0], 2);
    assert_eq!(out[1999], 4_000_001);
    assert_eq!(
        KoraAlgo::levenshtein_distance("performance", "performant"),
        2
    );
    assert!(
        t0.elapsed().as_millis() < 2000,
        "CpuThreadPool parallel_map regression: {:?}",
        t0.elapsed()
    );
}
