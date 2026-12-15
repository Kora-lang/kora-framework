//! CSRF Double-Submit Protection, Request Body Size Limiting, Correlation IDs, and HTTP Response Caching.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

type HmacSha256 = Hmac<Sha256>;

/// Double-submit HMAC-bound CSRF protection for cookie-authenticated endpoints.
#[derive(Debug, Clone)]
pub struct CsrfProtector {
    secret: Vec<u8>,
}

impl CsrfProtector {
    pub fn new(secret: impl Into<Vec<u8>>) -> Self {
        Self {
            secret: secret.into(),
        }
    }

    pub fn issue_token(&self, session_id: &str, nonce: &str) -> String {
        let mut mac =
            HmacSha256::new_from_slice(&self.secret).expect("HMAC accepts keys of any size");
        mac.update(session_id.as_bytes());
        mac.update(b":");
        mac.update(nonce.as_bytes());
        let tag = hex_encode(&mac.finalize().into_bytes());
        format!("{nonce}.{tag}")
    }

    /// Validates that mutating requests carry matching cookie & header CSRF tokens bound to `session_id`.
    pub fn validate(
        &self,
        method: &str,
        session_id: &str,
        cookie_token: Option<&str>,
        header_token: Option<&str>,
    ) -> Result<(), String> {
        if matches!(
            method.to_ascii_uppercase().as_str(),
            "GET" | "HEAD" | "OPTIONS"
        ) {
            return Ok(());
        }
        let c = cookie_token.ok_or_else(|| "missing CSRF cookie token".to_string())?;
        let h = header_token.ok_or_else(|| "missing X-CSRF-Token header".to_string())?;
        if !ct_eq(c.as_bytes(), h.as_bytes()) {
            return Err("CSRF cookie and header tokens do not match".to_string());
        }
        let (nonce, sig) = c
            .split_once('.')
            .ok_or_else(|| "malformed CSRF token".to_string())?;
        let expected = self.issue_token(session_id, nonce);
        if ct_eq(expected.as_bytes(), format!("{nonce}.{sig}").as_bytes()) {
            Ok(())
        } else {
            Err("invalid CSRF token signature".to_string())
        }
    }
}

/// Request body size policy guarding against memory-exhaustion uploads.
#[derive(Debug, Clone, Copy)]
pub struct BodyLimitPolicy {
    pub max_bytes: usize,
}

impl BodyLimitPolicy {
    pub fn new(max_bytes: usize) -> Self {
        Self { max_bytes }
    }

    pub fn check(&self, content_length: usize) -> Result<(), String> {
        if content_length > self.max_bytes {
            Err(format!(
                "request body of {content_length} bytes exceeds limit of {} bytes",
                self.max_bytes
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone)]
pub struct CachedHttpResponse {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
    pub etag: String,
    pub expires_at: Instant,
}

/// In-memory HTTP GET response cache supporting ETag `If-None-Match` (`304 Not Modified`).
#[derive(Debug, Clone, Default)]
pub struct HttpResponseCache {
    entries: Arc<RwLock<HashMap<String, CachedHttpResponse>>>,
}

impl HttpResponseCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(
        &self,
        cache_key: impl Into<String>,
        status: u16,
        content_type: impl Into<String>,
        body: Vec<u8>,
        ttl: Duration,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher.update(&body);
        let etag = format!("\"{}\"", &hex_encode(&hasher.finalize())[..16]);
        let entry = CachedHttpResponse {
            status,
            content_type: content_type.into(),
            body,
            etag: etag.clone(),
            expires_at: Instant::now() + ttl,
        };
        self.entries
            .write()
            .unwrap()
            .insert(cache_key.into(), entry);
        etag
    }

    pub fn get(&self, cache_key: &str) -> Option<CachedHttpResponse> {
        let now = Instant::now();
        let map = self.entries.read().unwrap();
        map.get(cache_key).filter(|e| e.expires_at > now).cloned()
    }

    pub fn matches_etag(&self, cache_key: &str, if_none_match: &str) -> bool {
        self.get(cache_key)
            .map(|e| e.etag == if_none_match.trim())
            .unwrap_or(false)
    }

    pub fn invalidate(&self, cache_key: &str) {
        self.entries.write().unwrap().remove(cache_key);
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
