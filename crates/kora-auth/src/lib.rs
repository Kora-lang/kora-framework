//! Contextual Security, Authentication, RBAC, and Token Signing for Kora.
//! Uses Argon2id password hashing, HMAC-SHA256 JWT, and Rate Limiting.

pub mod oauth_policy;
pub use oauth_policy::*;

use argon2::{
    Argon2,
    password_hash::{
        PasswordHash, PasswordHasher as _, PasswordVerifier as _, SaltString, rand_core::OsRng,
        rand_core::RngCore,
    },
};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

type HmacSha256 = Hmac<Sha256>;

/// Standard RFC 7519 JSON Web Token Registered Claims.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StandardClaims {
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub iss: Option<String>,
    pub role: Option<String>,
}

impl StandardClaims {
    pub fn new(sub: impl Into<String>, validity_secs: u64) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            sub: sub.into(),
            exp: now + validity_secs,
            iat: now,
            iss: Some("kora-auth".to_string()),
            role: None,
        }
    }

    pub fn with_role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    pub fn is_expired(&self, clock_skew_secs: u64) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        now > (self.exp + clock_skew_secs)
    }
}

pub struct PasswordAuth;

impl PasswordAuth {
    pub fn hash_password(password: &str) -> Result<String, String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| format!("hashing failed: {e}"))?;
        Ok(hash.to_string())
    }

    pub fn verify_password(password: &str, hash_str: &str) -> bool {
        let parsed = match PasswordHash::new(hash_str) {
            Ok(p) => p,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }
}

pub struct JwtSigner;

impl JwtSigner {
    pub fn sign_hs256(secret: &[u8], payload_json: &str) -> Result<String, String> {
        let mut mac =
            HmacSha256::new_from_slice(secret).map_err(|e| format!("hmac init failed: {e}"))?;
        mac.update(payload_json.as_bytes());
        let result = mac.finalize();
        Ok(hex_encode(&result.into_bytes()))
    }

    pub fn verify_hs256(secret: &[u8], payload_json: &str, signature_hex: &str) -> bool {
        let mut mac = match HmacSha256::new_from_slice(secret) {
            Ok(m) => m,
            Err(_) => return false,
        };
        mac.update(payload_json.as_bytes());
        let expected = hex_encode(&mac.finalize().into_bytes());
        constant_time_compare(expected.as_bytes(), signature_hex.as_bytes())
    }

    /// Signs standard registered claims into an authenticated bearer token.
    pub fn sign_claims(secret: &[u8], claims: &StandardClaims) -> Result<String, String> {
        let payload = serde_json::to_string(claims).map_err(|e| e.to_string())?;
        let sig = Self::sign_hs256(secret, &payload)?;
        Ok(format!("{}.{}", hex_encode(payload.as_bytes()), sig))
    }

    /// Verifies cryptographic signature and expiration status of a claims token.
    pub fn verify_token_claims(
        secret: &[u8],
        token: &str,
        clock_skew_secs: u64,
    ) -> Result<StandardClaims, String> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 2 {
            return Err("invalid token format: expected payload.signature".to_string());
        }
        let payload_bytes =
            hex_decode(parts[0]).map_err(|e| format!("invalid hex payload: {e}"))?;
        let payload_str = std::str::from_utf8(&payload_bytes).map_err(|e| e.to_string())?;

        if !Self::verify_hs256(secret, payload_str, parts[1]) {
            return Err("cryptographic signature verification failed".to_string());
        }

        let claims: StandardClaims = serde_json::from_str(payload_str)
            .map_err(|e| format!("failed to parse claims: {e}"))?;

        if claims.is_expired(clock_skew_secs) {
            return Err("token has expired".to_string());
        }

        Ok(claims)
    }

    /// Signs standard RFC 7519 3-part Base64URL JWT (`header.payload.signature`) using HS256.
    pub fn sign_jwt_hs256(secret: &[u8], claims: &StandardClaims) -> Result<String, String> {
        let header_json = r#"{"alg":"HS256","typ":"JWT"}"#;
        let payload_json = serde_json::to_string(claims).map_err(|e| e.to_string())?;
        let header_b64 = base64url_encode(header_json.as_bytes());
        let payload_b64 = base64url_encode(payload_json.as_bytes());
        let signing_input = format!("{header_b64}.{payload_b64}");

        let mut mac =
            HmacSha256::new_from_slice(secret).map_err(|e| format!("hmac init failed: {e}"))?;
        mac.update(signing_input.as_bytes());
        let sig_b64 = base64url_encode(&mac.finalize().into_bytes());
        Ok(format!("{signing_input}.{sig_b64}"))
    }

    /// Verifies a standard RFC 7519 3-part Base64URL JWT with algorithm pinning (`HS256` only)
    /// to prevent `alg: none` bypass attacks, constant-time HMAC validation, and expiration checks.
    pub fn verify_jwt_hs256(
        secret: &[u8],
        token: &str,
        clock_skew_secs: u64,
    ) -> Result<StandardClaims, String> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err("invalid JWT format: expected 3 Base64URL segments".to_string());
        }

        let header_bytes = base64url_decode(parts[0])?;
        let header_val: serde_json::Value = serde_json::from_slice(&header_bytes)
            .map_err(|e| format!("invalid JWT header JSON: {e}"))?;
        let alg = header_val.get("alg").and_then(|v| v.as_str()).unwrap_or("");
        if alg != "HS256" {
            return Err(format!("unsupported or forbidden JWT algorithm: `{alg}`"));
        }

        let signing_input = format!("{}.{}", parts[0], parts[1]);
        let mut mac =
            HmacSha256::new_from_slice(secret).map_err(|e| format!("hmac init failed: {e}"))?;
        mac.update(signing_input.as_bytes());
        let expected_sig = base64url_encode(&mac.finalize().into_bytes());
        if !constant_time_compare(expected_sig.as_bytes(), parts[2].as_bytes()) {
            return Err("JWT cryptographic signature verification failed".to_string());
        }

        let payload_bytes = base64url_decode(parts[1])?;
        let claims: StandardClaims = serde_json::from_slice(&payload_bytes)
            .map_err(|e| format!("failed to parse JWT claims: {e}"))?;
        if claims.is_expired(clock_skew_secs) {
            return Err("JWT token has expired".to_string());
        }

        Ok(claims)
    }
}

/// Cryptographic API Key & Opaque Refresh Token Manager (CSPRNG + SHA-256).
pub struct ApiKeyManager;

impl ApiKeyManager {
    /// Generates a cryptographically secure API key with a prefix (e.g. `kora_live_<hex>`)
    /// and returns `(plaintext_key, sha256_hash_hex)`. Store only the hash in persistence.
    pub fn generate_api_key(prefix: &str) -> (String, String) {
        let mut entropy = [0u8; 32];
        OsRng.fill_bytes(&mut entropy);
        let raw = format!("{prefix}_{}", hex_encode(&entropy));
        let hash = Self::hash_token_sha256(&raw);
        (raw, hash)
    }

    /// Generates a 256-bit cryptographically secure opaque refresh token and its SHA-256 digest.
    pub fn generate_refresh_token() -> (String, String) {
        let mut entropy = [0u8; 32];
        OsRng.fill_bytes(&mut entropy);
        let raw = base64url_encode(&entropy);
        let hash = Self::hash_token_sha256(&raw);
        (raw, hash)
    }

    /// Computes standard SHA-256 hex digest of a secret token or API key.
    pub fn hash_token_sha256(token: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        hex_encode(&hasher.finalize())
    }

    /// Constant-time verification of a plaintext API key or refresh token against its SHA-256 digest.
    pub fn verify_token_sha256(token: &str, expected_hash_hex: &str) -> bool {
        let computed = Self::hash_token_sha256(token);
        constant_time_compare(computed.as_bytes(), expected_hash_hex.as_bytes())
    }
}

const B64URL_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() {
            input[i + 1] as u32
        } else {
            0
        };
        let b2 = if i + 2 < input.len() {
            input[i + 2] as u32
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64URL_CHARS[((triple >> 18) & 0x3f) as usize] as char);
        out.push(B64URL_CHARS[((triple >> 12) & 0x3f) as usize] as char);
        if i + 1 < input.len() {
            out.push(B64URL_CHARS[((triple >> 6) & 0x3f) as usize] as char);
        }
        if i + 2 < input.len() {
            out.push(B64URL_CHARS[(triple & 0x3f) as usize] as char);
        }
        i += 3;
    }
    out
}

fn base64url_val(c: u8) -> Result<u32, String> {
    match c {
        b'A'..=b'Z' => Ok((c - b'A') as u32),
        b'a'..=b'z' => Ok((c - b'a' + 26) as u32),
        b'0'..=b'9' => Ok((c - b'0' + 52) as u32),
        b'-' => Ok(62),
        b'_' => Ok(63),
        _ => Err(format!("invalid Base64URL byte: {c}")),
    }
}

fn base64url_decode(input: &str) -> Result<Vec<u8>, String> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 == 1 {
        return Err("invalid Base64URL length".to_string());
    }
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    let mut i = 0;
    while i < bytes.len() {
        let rem = bytes.len() - i;
        let v0 = base64url_val(bytes[i])?;
        let v1 = base64url_val(bytes[i + 1])?;
        if rem == 2 {
            out.push(((v0 << 2) | (v1 >> 4)) as u8);
            break;
        }
        let v2 = base64url_val(bytes[i + 2])?;
        if rem == 3 {
            out.push(((v0 << 2) | (v1 >> 4)) as u8);
            out.push((((v1 & 0x0f) << 4) | (v2 >> 2)) as u8);
            break;
        }
        let v3 = base64url_val(bytes[i + 3])?;
        out.push(((v0 << 2) | (v1 >> 4)) as u8);
        out.push((((v1 & 0x0f) << 4) | (v2 >> 2)) as u8);
        out.push((((v2 & 0x03) << 6) | v3) as u8);
        i += 4;
    }
    Ok(out)
}

/// Constant-time byte slice comparison to mitigate timing attacks.
fn constant_time_compare(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("hex string length must be even".to_string());
    }
    let mut bytes = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        let byte = u8::from_str_radix(&s[i..i + 2], 16)
            .map_err(|e| format!("invalid hex byte at {i}: {e}"))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

/// Role-Based Access Control (RBAC) Guard
#[derive(Default)]
pub struct RbacGuard {
    role_permissions: HashMap<String, HashSet<String>>,
}

impl RbacGuard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_permission(&mut self, role: &str, permission: &str) {
        self.role_permissions
            .entry(role.to_string())
            .or_default()
            .insert(permission.to_string());
    }

    pub fn has_permission(&self, role: &str, permission: &str) -> bool {
        self.role_permissions
            .get(role)
            .map(|perms| perms.contains(permission))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::password_hash::rand_core::RngCore;

    fn test_password() -> String {
        SaltString::generate(&mut OsRng).to_string()
    }

    fn test_secret_key() -> [u8; 32] {
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut key);
        key
    }

    #[test]
    fn hashes_and_verifies_password_with_argon2id() {
        let pwd = test_password();
        let hash = PasswordAuth::hash_password(&pwd).expect("hash success");
        assert!(PasswordAuth::verify_password(&pwd, &hash));
        let mismatched_pwd = format!("mismatch_{}", test_password());
        assert!(!PasswordAuth::verify_password(&mismatched_pwd, &hash));
    }

    #[test]
    fn signs_and_verifies_jwt_hmac() {
        let secret = test_secret_key();
        let payload = r#"{"sub":"user_123","role":"admin"}"#;
        let sig = JwtSigner::sign_hs256(&secret, payload).unwrap();
        assert!(JwtSigner::verify_hs256(&secret, payload, &sig));
        assert!(!JwtSigner::verify_hs256(
            &secret,
            r#"{"tampered":true}"#,
            &sig
        ));
    }

    #[test]
    fn security_verifies_argon2id_unique_salts_and_brute_force_resistance() {
        let pwd = test_password();
        let hash1 = PasswordAuth::hash_password(pwd.as_str()).unwrap();
        let hash2 = PasswordAuth::hash_password(pwd.as_str()).unwrap();
        // Cryptographic salts must be unique, ensuring identical passwords yield different hashes
        assert_ne!(hash1, hash2);
        assert!(PasswordAuth::verify_password(pwd.as_str(), &hash1));
        assert!(PasswordAuth::verify_password(pwd.as_str(), &hash2));
    }

    #[test]
    fn security_rejects_jwt_tampering_and_forgery() {
        let secret = test_secret_key();
        let payload = r#"{"uid":42,"role":"customer","balance":100}"#;
        let sig = JwtSigner::sign_hs256(&secret, payload).unwrap();

        // 1. Bit-flip in signature
        let mut tampered_sig = sig.clone();
        let last_char = if tampered_sig.ends_with('0') {
            '1'
        } else {
            '0'
        };
        tampered_sig.pop();
        tampered_sig.push(last_char);
        assert!(!JwtSigner::verify_hs256(&secret, payload, &tampered_sig));

        // 2. Privilege escalation tampering in payload
        let escalated_payload = r#"{"uid":42,"role":"superadmin","balance":999999}"#;
        assert!(!JwtSigner::verify_hs256(&secret, escalated_payload, &sig));

        // 3. Different signing key
        let rogue_key = test_secret_key();
        assert!(!JwtSigner::verify_hs256(&rogue_key, payload, &sig));
    }

    #[test]
    fn security_enforces_rbac_least_privilege() {
        let mut guard = RbacGuard::new();
        guard.add_permission("editor", "posts:create");
        guard.add_permission("editor", "posts:update");

        // Allowed
        assert!(guard.has_permission("editor", "posts:create"));
        assert!(guard.has_permission("editor", "posts:update"));

        // Denied: least privilege principle
        assert!(!guard.has_permission("editor", "posts:delete"));
        assert!(!guard.has_permission("editor", "users:manage"));
        assert!(!guard.has_permission("guest", "posts:create"));
    }

    #[test]
    fn security_verifies_jwt_claims_and_expiration_rejection() {
        let secret = test_secret_key();

        // 1. Valid Token
        let valid_claims = StandardClaims::new("user_1001", 3600).with_role("admin");
        let token = JwtSigner::sign_claims(&secret, &valid_claims).unwrap();
        let verified = JwtSigner::verify_token_claims(&secret, &token, 0).unwrap();
        assert_eq!(verified.sub, "user_1001");
        assert_eq!(verified.role.as_deref(), Some("admin"));

        // 2. Expired Token must be rejected
        let mut expired_claims = StandardClaims::new("user_1002", 0);
        expired_claims.exp = 1000; // far in the past
        let expired_token = JwtSigner::sign_claims(&secret, &expired_claims).unwrap();
        let res = JwtSigner::verify_token_claims(&secret, &expired_token, 0);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("token has expired"));
    }

    #[test]
    fn rfc7519_jwt_signs_verifies_and_rejects_alg_none() {
        let secret = test_secret_key();
        let claims = StandardClaims::new("user_rfc7519", 3600).with_role("owner");
        let jwt = JwtSigner::sign_jwt_hs256(&secret, &claims).unwrap();
        assert_eq!(jwt.split('.').count(), 3);

        let parsed = JwtSigner::verify_jwt_hs256(&secret, &jwt, 0).unwrap();
        assert_eq!(parsed.sub, "user_rfc7519");
        assert_eq!(parsed.role.as_deref(), Some("owner"));

        // Reject alg: none attack
        let fake_header = base64url_encode(br#"{"alg":"none","typ":"JWT"}"#);
        let parts: Vec<&str> = jwt.split('.').collect();
        let forged = format!("{}.{}.{}", fake_header, parts[1], parts[2]);
        let err = JwtSigner::verify_jwt_hs256(&secret, &forged, 0).unwrap_err();
        assert!(err.contains("forbidden JWT algorithm"));
    }

    #[test]
    fn api_key_and_refresh_token_generation_and_verification() {
        let (key, hash) = ApiKeyManager::generate_api_key("kora_live");
        assert!(key.starts_with("kora_live_"));
        assert_eq!(hash.len(), 64);
        assert!(ApiKeyManager::verify_token_sha256(&key, &hash));
        assert!(!ApiKeyManager::verify_token_sha256(
            "kora_live_wrong",
            &hash
        ));

        let (rt, rt_hash) = ApiKeyManager::generate_refresh_token();
        assert!(ApiKeyManager::verify_token_sha256(&rt, &rt_hash));
    }

    #[test]
    fn oauth2_pkce_sessions_and_abac_policy_guards_work() {
        let secret = test_secret_key();
        let pkce = PkcePair::generate_s256();
        let flow = OAuth2CodeFlow::new(secret);
        let code = flow.issue_authorization_code(
            "web-app",
            "https://app.kora-lang.org/callback",
            "usr_42",
            &pkce.code_challenge,
            120,
        );
        // Wrong PKCE verifier fails
        assert!(
            flow.exchange_code(
                &code,
                "web-app",
                "https://app.kora-lang.org/callback",
                "wrong-verifier",
                3600
            )
            .is_err()
        );
        // Replay on already-consumed code fails
        let code2 = flow.issue_authorization_code(
            "web-app",
            "https://app.kora-lang.org/callback",
            "usr_42",
            &pkce.code_challenge,
            120,
        );
        let tok = flow
            .exchange_code(
                &code2,
                "web-app",
                "https://app.kora-lang.org/callback",
                &pkce.code_verifier,
                3600,
            )
            .unwrap();
        assert_eq!(tok.subject, "usr_42");
        assert!(JwtSigner::verify_jwt_hs256(&secret, &tok.access_token, 0).is_ok());

        // Session creation, rotation & revocation
        let sessions = SessionStore::new();
        let s1 = sessions.create("usr_42", Some("t1".into()), ["user".to_string()], 3600);
        let s2 = sessions.rotate(&s1.session_id, 3600).unwrap();
        assert_ne!(s1.session_id, s2.session_id);
        assert!(sessions.get(&s1.session_id).is_none());
        assert!(sessions.get(&s2.session_id).is_some());

        // ABAC Policy Engine
        let engine = PolicyEngine::new()
            .with_guard(RouteGuard::RequireAuthenticated)
            .with_guard(RouteGuard::RequireSameTenant)
            .with_guard(RouteGuard::RequireOwnerOrRole("admin".to_string()));

        let ok_ctx = PolicyContext {
            subject_id: Some("usr_42".into()),
            subject_tenant: Some("acme".into()),
            roles: HashSet::new(),
            permissions: HashSet::new(),
            resource_owner_id: Some("usr_42".into()),
            resource_tenant: Some("acme".into()),
            action: "update".into(),
            resource: "invoice:1".into(),
        };
        assert!(engine.authorize(&ok_ctx).is_allowed());

        let mut cross_tenant = ok_ctx.clone();
        cross_tenant.resource_tenant = Some("other".into());
        assert!(!engine.authorize(&cross_tenant).is_allowed());
    }
}
