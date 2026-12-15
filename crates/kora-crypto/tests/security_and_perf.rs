//! Cryptographic Security (Tamper Rejection, Bound Validation, CSPRNG Uniqueness) & Perf Tests for `kora-crypto`.

use kora_crypto::{
    base64url_decode, constant_time_eq, hkdf_sha256, hmac_sha256_hex, pbkdf2_hmac_sha256,
    random_base64url, sha256_hex, verify_hmac_sha256_hex,
};
use std::collections::HashSet;
use std::time::Instant;

#[test]
fn security_validates_bounds_rejects_tampered_macs_and_produces_unique_csprng_tokens() {
    // Reject invalid HKDF & PBKDF2 parameters
    assert!(hkdf_sha256(None, b"ikm", b"info", 0).is_err());
    assert!(hkdf_sha256(None, b"ikm", b"info", 10_000).is_err());
    assert!(pbkdf2_hmac_sha256(b"pw", b"salt", 0, 32).is_err());
    assert!(pbkdf2_hmac_sha256(b"pw", b"salt", 1, 0).is_err());
    assert!(base64url_decode("%%%not-base64%%%").is_err());

    // Tampered HMAC tag & mismatched lengths must fail
    let tag = hmac_sha256_hex(b"k", b"payload");
    assert!(!verify_hmac_sha256_hex(b"k", b"payload2", &tag));
    assert!(!verify_hmac_sha256_hex(b"k", b"payload", "zz"));
    assert!(!constant_time_eq(b"short", b"longer"));

    // 500 CSPRNG tokens must all be unique
    let mut seen = HashSet::with_capacity(500);
    for _ in 0..500 {
        assert!(seen.insert(random_base64url(24).unwrap()));
    }
}

#[test]
fn perf_computes_20k_sha256_and_hmac_operations_fast() {
    let t0 = Instant::now();
    for i in 0..10_000u64 {
        let b = i.to_be_bytes();
        let h = sha256_hex(&b);
        let m = hmac_sha256_hex(b"key", h.as_bytes());
        assert_eq!(m.len(), 64);
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Crypto SHA-256/HMAC throughput regression: {:?}",
        t0.elapsed()
    );
}
