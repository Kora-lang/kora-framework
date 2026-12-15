//! Production HTTP Security & Resilience Primitives:
//! Idempotency-Key deduplication, HMAC-SHA256 Webhook verification (with replay guard),
//! and Signed Cookie serialization/verification.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn hmac_hex(secret: &[u8], payload: &[u8]) -> Result<String, String> {
    let mut mac =
        HmacSha256::new_from_slice(secret).map_err(|e| format!("hmac init failed: {e}"))?;
    mac.update(payload);
    Ok(mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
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

#[derive(Debug, Clone)]
pub struct CachedIdempotentResponse {
    pub status_code: u16,
    pub body: String,
    pub expires_at: u64,
}

/// Idempotency-Key store preventing duplicate financial or mutating API executions.
#[derive(Clone, Default)]
pub struct IdempotencyStore {
    entries: Arc<Mutex<HashMap<String, CachedIdempotentResponse>>>,
}

impl IdempotencyStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lookup(&self, key: &str) -> Option<CachedIdempotentResponse> {
        let now = now_secs();
        let mut guard = self.entries.lock().ok()?;
        guard.retain(|_, v| v.expires_at > now);
        guard.get(key).cloned()
    }

    pub fn record(
        &self,
        key: impl Into<String>,
        status_code: u16,
        body: impl Into<String>,
        ttl_secs: u64,
    ) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.insert(
                key.into(),
                CachedIdempotentResponse {
                    status_code,
                    body: body.into(),
                    expires_at: now_secs() + ttl_secs,
                },
            );
        }
    }
}

/// Constant-time HMAC-SHA256 Webhook signature verifier with timestamp replay protection.
pub struct WebhookVerifier {
    secret: Vec<u8>,
    tolerance_secs: u64,
}

impl WebhookVerifier {
    pub fn new(secret: impl Into<Vec<u8>>, tolerance_secs: u64) -> Self {
        Self {
            secret: secret.into(),
            tolerance_secs,
        }
    }

    pub fn sign(&self, timestamp: u64, body: &[u8]) -> Result<String, String> {
        let mut signed = format!("{timestamp}.").into_bytes();
        signed.extend_from_slice(body);
        hmac_hex(&self.secret, &signed)
    }

    pub fn verify(&self, timestamp: u64, body: &[u8], signature_hex: &str) -> Result<(), String> {
        let now = now_secs();
        if now.abs_diff(timestamp) > self.tolerance_secs {
            return Err("webhook timestamp outside replay tolerance window".to_string());
        }
        let expected = self.sign(timestamp, body)?;
        if !ct_eq(expected.as_bytes(), signature_hex.as_bytes()) {
            return Err("webhook HMAC signature mismatch".to_string());
        }
        Ok(())
    }
}

/// Hardened HMAC-SHA256 Signed Cookie Builder (`HttpOnly; Secure; SameSite=Lax`).
pub struct SignedCookieJar {
    secret: Vec<u8>,
}

impl SignedCookieJar {
    pub fn new(secret: impl Into<Vec<u8>>) -> Self {
        Self {
            secret: secret.into(),
        }
    }

    pub fn build_set_cookie(
        &self,
        name: &str,
        value: &str,
        max_age_secs: u64,
    ) -> Result<String, String> {
        if name.contains(';') || value.contains(';') || value.contains('\r') || value.contains('\n')
        {
            return Err("cookie contains forbidden control or delimiter characters".to_string());
        }
        let sig = hmac_hex(&self.secret, format!("{name}={value}").as_bytes())?;
        Ok(format!(
            "{name}={value}.{sig}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={max_age_secs}"
        ))
    }

    pub fn verify_cookie_value(&self, name: &str, signed_value: &str) -> Result<String, String> {
        let Some((value, sig)) = signed_value.rsplit_once('.') else {
            return Err("malformed signed cookie".to_string());
        };
        let expected = hmac_hex(&self.secret, format!("{name}={value}").as_bytes())?;
        if !ct_eq(expected.as_bytes(), sig.as_bytes()) {
            return Err("signed cookie signature invalid".to_string());
        }
        Ok(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotency_webhook_and_signed_cookie_work() {
        let store = IdempotencyStore::new();
        store.record("idem-123", 201, r#"{"id":1}"#, 300);
        let hit = store.lookup("idem-123").expect("cached");
        assert_eq!(hit.status_code, 201);

        let wh = WebhookVerifier::new(b"whsec_test".to_vec(), 300);
        let ts = now_secs();
        let sig = wh.sign(ts, b"{\"event\":\"paid\"}").unwrap();
        assert!(wh.verify(ts, b"{\"event\":\"paid\"}", &sig).is_ok());
        assert!(
            wh.verify(ts.saturating_sub(999), b"{\"event\":\"paid\"}", &sig)
                .is_err()
        );

        let jar = SignedCookieJar::new(b"cookie_key".to_vec());
        let header = jar.build_set_cookie("sid", "user_42", 3600).unwrap();
        assert!(header.contains("HttpOnly; Secure; SameSite=Lax"));
        let raw_val = header.split(';').next().unwrap().trim_start_matches("sid=");
        assert_eq!(jar.verify_cookie_value("sid", raw_val).unwrap(), "user_42");
    }
}
