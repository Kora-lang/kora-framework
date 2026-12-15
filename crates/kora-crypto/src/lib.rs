//! Safe Rust cryptographic primitives for Kora backend services.
//!
//! Provides SHA-256/512 hashing, HMAC-SHA256/512 MACs, RFC 5869 HKDF-SHA256 key derivation,
//! RFC 2898 PBKDF2-HMAC-SHA256 key stretching, OS CSPRNG random generation,
//! constant-time equality checks, and Base64/Base64URL/Hex codecs.

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256, Sha512};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

/// Computes SHA-256 digest bytes.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Computes lowercase hex-encoded SHA-256 digest.
pub fn sha256_hex(data: &[u8]) -> String {
    hex::encode(sha256_bytes(data))
}

/// Computes SHA-512 digest bytes.
pub fn sha512_bytes(data: &[u8]) -> [u8; 64] {
    let mut hasher = Sha512::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Computes lowercase hex-encoded SHA-512 digest.
pub fn sha512_hex(data: &[u8]) -> String {
    hex::encode(sha512_bytes(data))
}

/// Computes HMAC-SHA256 authentication tag bytes.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts keys of any size");
    mac.update(message);
    mac.finalize().into_bytes().into()
}

/// Computes lowercase hex-encoded HMAC-SHA256 tag.
pub fn hmac_sha256_hex(key: &[u8], message: &[u8]) -> String {
    hex::encode(hmac_sha256(key, message))
}

/// Verifies a hex-encoded HMAC-SHA256 tag in constant time.
pub fn verify_hmac_sha256_hex(key: &[u8], message: &[u8], expected_hex: &str) -> bool {
    let Ok(expected) = hex::decode(expected_hex) else {
        return false;
    };
    let actual = hmac_sha256(key, message);
    constant_time_eq(&actual, &expected)
}

/// Computes HMAC-SHA512 authentication tag bytes.
pub fn hmac_sha512(key: &[u8], message: &[u8]) -> [u8; 64] {
    let mut mac = HmacSha512::new_from_slice(key).expect("HMAC accepts keys of any size");
    mac.update(message);
    mac.finalize().into_bytes().into()
}

/// Verifies a hex-encoded HMAC-SHA512 tag in constant time.
pub fn verify_hmac_sha512_hex(key: &[u8], message: &[u8], expected_hex: &str) -> bool {
    let Ok(expected) = hex::decode(expected_hex) else {
        return false;
    };
    let actual = hmac_sha512(key, message);
    constant_time_eq(&actual, &expected)
}

/// Derives keying material using RFC 5869 HKDF-SHA256.
pub fn hkdf_sha256(
    salt: Option<&[u8]>,
    ikm: &[u8],
    info: &[u8],
    output_len: usize,
) -> Result<Vec<u8>, String> {
    if output_len == 0 || output_len > 255 * 32 {
        return Err("invalid HKDF output length (must be 1..=8160)".to_string());
    }
    let hk = Hkdf::<Sha256>::new(salt, ikm);
    let mut okm = vec![0u8; output_len];
    hk.expand(info, &mut okm)
        .map_err(|e| format!("hkdf expand failed: {e}"))?;
    Ok(okm)
}

/// Derives a key using RFC 2898 PBKDF2-HMAC-SHA256.
pub fn pbkdf2_hmac_sha256(
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_len: usize,
) -> Result<Vec<u8>, String> {
    if iterations == 0 {
        return Err("iterations must be >= 1".to_string());
    }
    if output_len == 0 {
        return Err("output_len must be >= 1".to_string());
    }

    let blocks = output_len.div_ceil(32);
    let mut derived = Vec::with_capacity(blocks * 32);

    for block_idx in 1..=(blocks as u32) {
        let mut mac = HmacSha256::new_from_slice(password).expect("HMAC accepts any key");
        mac.update(salt);
        mac.update(&block_idx.to_be_bytes());
        let mut u: [u8; 32] = mac.finalize().into_bytes().into();
        let mut t = u;

        for _ in 1..iterations {
            let mut inner = HmacSha256::new_from_slice(password).expect("HMAC accepts any key");
            inner.update(&u);
            u = inner.finalize().into_bytes().into();
            for (tb, ub) in t.iter_mut().zip(u.iter()) {
                *tb ^= *ub;
            }
        }
        derived.extend_from_slice(&t);
    }

    derived.truncate(output_len);
    Ok(derived)
}

/// Compares two byte slices in constant time (returns false if lengths differ).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    bool::from(a.ct_eq(b))
}

/// Generates `len` cryptographically secure random bytes from the OS CSPRNG.
pub fn random_bytes(len: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; len];
    getrandom::getrandom(&mut buf).map_err(|e| format!("csprng failed: {e}"))?;
    Ok(buf)
}

/// Generates `num_bytes` of OS CSPRNG entropy formatted as lowercase hex (`2 * num_bytes` chars).
pub fn random_hex(num_bytes: usize) -> Result<String, String> {
    Ok(hex::encode(random_bytes(num_bytes)?))
}

/// Generates `num_bytes` of OS CSPRNG entropy formatted as URL-safe Base64 without padding.
pub fn random_base64url(num_bytes: usize) -> Result<String, String> {
    Ok(URL_SAFE_NO_PAD.encode(random_bytes(num_bytes)?))
}

/// Standard Base64 encoding.
pub fn base64_encode(data: &[u8]) -> String {
    STANDARD.encode(data)
}

/// Standard Base64 decoding.
pub fn base64_decode(encoded: &str) -> Result<Vec<u8>, String> {
    STANDARD
        .decode(encoded)
        .map_err(|e| format!("invalid base64: {e}"))
}

/// URL-safe Base64 (no padding) encoding.
pub fn base64url_encode(data: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

/// URL-safe Base64 (no padding) decoding.
pub fn base64url_decode(encoded: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|e| format!("invalid base64url: {e}"))
}

/// Hex encoding (lowercase).
pub fn hex_encode(data: &[u8]) -> String {
    hex::encode(data)
}

/// Hex decoding.
pub fn hex_decode(encoded: &str) -> Result<Vec<u8>, String> {
    hex::decode(encoded).map_err(|e| format!("invalid hex: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hmac_sha256_sign_and_verify() {
        let sig = hmac_sha256_hex(b"super-secret-key", b"kora-payload");
        assert!(verify_hmac_sha256_hex(
            b"super-secret-key",
            b"kora-payload",
            &sig
        ));
        assert!(!verify_hmac_sha256_hex(
            b"wrong-key",
            b"kora-payload",
            &sig
        ));
    }

    #[test]
    fn hkdf_matches_rfc5869_test_case_1() {
        let ikm = hex_decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap();
        let salt = hex_decode("000102030405060708090a0b0c").unwrap();
        let info = hex_decode("f0f1f2f3f4f5f6f7f8f9").unwrap();
        let okm = hkdf_sha256(Some(&salt), &ikm, &info, 42).unwrap();
        assert_eq!(
            hex_encode(&okm),
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        );
    }

    #[test]
    fn pbkdf2_matches_rfc6070_vector() {
        let dk = pbkdf2_hmac_sha256(b"password", b"salt", 1, 32).unwrap();
        assert_eq!(
            hex_encode(&dk),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"
        );
        let dk2 = pbkdf2_hmac_sha256(b"password", b"salt", 2, 32).unwrap();
        assert_eq!(
            hex_encode(&dk2),
            "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43"
        );
    }

    #[test]
    fn csprng_and_codecs_work() {
        let a = random_base64url(32).unwrap();
        let b = random_base64url(32).unwrap();
        assert_ne!(a, b);
        let decoded = base64url_decode(&a).unwrap();
        assert_eq!(decoded.len(), 32);
        assert!(constant_time_eq(&decoded, &decoded));
        assert!(!constant_time_eq(b"abc", b"abd"));
    }
}
