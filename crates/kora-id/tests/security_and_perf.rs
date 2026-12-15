//! Security (Prefix Validation, Worker Bounds, Zero Collisions) & High-Throughput Perf Tests for `kora-id`.

use kora_id::{PrefixedId, SnowflakeGenerator, nanoid, ulid, uuid_v4, uuid_v7};
use std::collections::HashSet;
use std::time::Instant;

#[test]
fn security_validates_prefixes_worker_bounds_and_rejects_mismatched_types() {
    assert!(PrefixedId::generate("UPPER").is_err());
    assert!(PrefixedId::generate("").is_err());
    assert!(PrefixedId::generate("bad_prefix").is_err());
    assert!(SnowflakeGenerator::new(1024).is_err());

    let ord = PrefixedId::generate("ord").unwrap();
    assert!(PrefixedId::parse("usr", ord.as_str()).is_err());
    assert!(PrefixedId::parse("ord", ord.as_str()).is_ok());
}

#[test]
fn perf_generates_10k_unique_monotonic_snowflakes_ulids_and_uuids() {
    let t0 = Instant::now();
    let sf = SnowflakeGenerator::new(7).unwrap();
    let mut prev = 0u64;
    let mut sf_set = HashSet::with_capacity(10_000);
    for _ in 0..10_000 {
        let id = sf.next_id();
        assert!(id > prev, "snowflake must be strictly monotonic");
        assert!(sf_set.insert(id));
        prev = id;
    }

    let mut ulid_set = HashSet::with_capacity(2_000);
    for _ in 0..2_000 {
        assert!(ulid_set.insert(ulid()));
    }
    assert_eq!(uuid_v4().len(), 36);
    assert_eq!(uuid_v7().len(), 36);
    assert_eq!(nanoid(21).len(), 21);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "ID generation throughput regression: {:?}",
        t0.elapsed()
    );
}
