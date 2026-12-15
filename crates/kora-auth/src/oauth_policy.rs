//! OAuth 2.0 + OIDC + PKCE (S256), Session Authentication, and ABAC Policy / Route Guards.

use crate::{JwtSigner, StandardClaims};
use argon2::password_hash::rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn b64url_no_pad(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        }
    }
    out
}

fn random_b64url(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    OsRng.fill_bytes(&mut buf);
    b64url_no_pad(&buf)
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

/// RFC 7636 PKCE (`S256`) code verifier and challenge pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkcePair {
    pub code_verifier: String,
    pub code_challenge: String,
    pub method: &'static str,
}

impl PkcePair {
    pub fn generate_s256() -> Self {
        let verifier = random_b64url(32);
        let challenge = Self::compute_s256_challenge(&verifier);
        Self {
            code_verifier: verifier,
            code_challenge: challenge,
            method: "S256",
        }
    }

    pub fn compute_s256_challenge(verifier: &str) -> String {
        let mut h = Sha256::new();
        h.update(verifier.as_bytes());
        b64url_no_pad(&h.finalize())
    }

    pub fn verify_s256(verifier: &str, expected_challenge: &str) -> bool {
        let computed = Self::compute_s256_challenge(verifier);
        ct_eq(computed.as_bytes(), expected_challenge.as_bytes())
    }
}

/// OAuth 2.0 / OIDC Client Configuration.
#[derive(Debug, Clone)]
pub struct OAuth2Config {
    pub client_id: String,
    pub authorize_endpoint: String,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
}

impl OAuth2Config {
    pub fn build_authorize_url(&self, state: &str, pkce: &PkcePair, nonce: Option<&str>) -> String {
        let scope = self.scopes.join("%20");
        let mut url = format!(
            "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method={}",
            self.authorize_endpoint,
            self.client_id,
            self.redirect_uri,
            scope,
            state,
            pkce.code_challenge,
            pkce.method
        );
        if let Some(n) = nonce {
            url.push_str(&format!("&nonce={n}"));
        }
        url
    }
}

#[derive(Debug, Clone)]
struct StoredAuthCode {
    client_id: String,
    redirect_uri: String,
    subject: String,
    code_challenge: String,
    expires_at: u64,
    used: bool,
}

/// OAuth 2.0 / OIDC Token Pair returned after Authorization Code + PKCE exchange.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub subject: String,
}

/// OAuth 2.0 Authorization Code + PKCE (`S256`) Provider for first-party or federated flows.
#[derive(Clone)]
pub struct OAuth2CodeFlow {
    jwt_secret: Vec<u8>,
    codes: Arc<RwLock<HashMap<String, StoredAuthCode>>>,
}

impl OAuth2CodeFlow {
    pub fn new(jwt_secret: impl Into<Vec<u8>>) -> Self {
        Self {
            jwt_secret: jwt_secret.into(),
            codes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn issue_authorization_code(
        &self,
        client_id: &str,
        redirect_uri: &str,
        subject: &str,
        code_challenge: &str,
        ttl_secs: u64,
    ) -> String {
        let code = random_b64url(24);
        self.codes.write().unwrap().insert(
            code.clone(),
            StoredAuthCode {
                client_id: client_id.to_string(),
                redirect_uri: redirect_uri.to_string(),
                subject: subject.to_string(),
                code_challenge: code_challenge.to_string(),
                expires_at: now_secs() + ttl_secs,
                used: false,
            },
        );
        code
    }

    /// Exchanges a single-use authorization code after validating client, redirect URI, expiry, and PKCE S256.
    pub fn exchange_code(
        &self,
        code: &str,
        client_id: &str,
        redirect_uri: &str,
        code_verifier: &str,
        access_ttl_secs: u64,
    ) -> Result<OAuth2TokenResponse, String> {
        let mut map = self.codes.write().unwrap();
        let entry = map
            .get_mut(code)
            .ok_or_else(|| "invalid authorization code".to_string())?;
        if entry.used {
            return Err("authorization code already consumed (replay detected)".to_string());
        }
        entry.used = true;
        if now_secs() > entry.expires_at {
            return Err("authorization code expired".to_string());
        }
        if entry.client_id != client_id || entry.redirect_uri != redirect_uri {
            return Err("OAuth2 client_id or redirect_uri mismatch".to_string());
        }
        if !PkcePair::verify_s256(code_verifier, &entry.code_challenge) {
            return Err("PKCE S256 verification failed".to_string());
        }
        let claims = StandardClaims::new(entry.subject.clone(), access_ttl_secs);
        let jwt = JwtSigner::sign_jwt_hs256(&self.jwt_secret, &claims)?;
        Ok(OAuth2TokenResponse {
            access_token: jwt,
            token_type: "Bearer".to_string(),
            expires_in: access_ttl_secs,
            subject: entry.subject.clone(),
        })
    }
}

/// Authenticated user session stored server-side with TTL and session-fixation rotation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub session_id: String,
    pub user_id: String,
    pub tenant_id: Option<String>,
    pub roles: HashSet<String>,
    pub created_at: u64,
    pub expires_at: u64,
}

#[derive(Clone, Default)]
pub struct SessionStore {
    sessions: Arc<RwLock<HashMap<String, SessionRecord>>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(
        &self,
        user_id: impl Into<String>,
        tenant_id: Option<String>,
        roles: impl IntoIterator<Item = String>,
        ttl_secs: u64,
    ) -> SessionRecord {
        let now = now_secs();
        let rec = SessionRecord {
            session_id: random_b64url(32),
            user_id: user_id.into(),
            tenant_id,
            roles: roles.into_iter().collect(),
            created_at: now,
            expires_at: now + ttl_secs,
        };
        self.sessions
            .write()
            .unwrap()
            .insert(rec.session_id.clone(), rec.clone());
        rec
    }

    pub fn get(&self, session_id: &str) -> Option<SessionRecord> {
        let now = now_secs();
        let map = self.sessions.read().unwrap();
        map.get(session_id)
            .filter(|s| s.expires_at > now)
            .cloned()
    }

    /// Rotates the session ID on login/privilege escalation to prevent session fixation attacks.
    pub fn rotate(&self, old_session_id: &str, new_ttl_secs: u64) -> Option<SessionRecord> {
        let mut map = self.sessions.write().unwrap();
        let mut rec = map.remove(old_session_id)?;
        let now = now_secs();
        if rec.expires_at <= now {
            return None;
        }
        rec.session_id = random_b64url(32);
        rec.expires_at = now + new_ttl_secs;
        map.insert(rec.session_id.clone(), rec.clone());
        Some(rec)
    }

    pub fn revoke(&self, session_id: &str) -> bool {
        self.sessions.write().unwrap().remove(session_id).is_some()
    }

    pub fn revoke_all_for_user(&self, user_id: &str) -> usize {
        let mut map = self.sessions.write().unwrap();
        let before = map.len();
        map.retain(|_, s| s.user_id != user_id);
        before - map.len()
    }
}

/// Subject & resource context evaluated by Policy-Based Authorization (ABAC) and Route Guards.
#[derive(Debug, Clone)]
pub struct PolicyContext {
    pub subject_id: Option<String>,
    pub subject_tenant: Option<String>,
    pub roles: HashSet<String>,
    pub permissions: HashSet<String>,
    pub resource_owner_id: Option<String>,
    pub resource_tenant: Option<String>,
    pub action: String,
    pub resource: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyDecision {
    Allow,
    Deny(String),
}

impl PolicyDecision {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow)
    }
}

/// Declarative Route Guard rules composable across HTTP routes and controllers.
#[derive(Debug, Clone)]
pub enum RouteGuard {
    RequireAuthenticated,
    RequireRole(String),
    RequirePermission(String),
    RequireSameTenant,
    RequireOwnerOrRole(String),
}

impl RouteGuard {
    pub fn evaluate(&self, ctx: &PolicyContext) -> PolicyDecision {
        match self {
            Self::RequireAuthenticated => {
                if ctx.subject_id.is_some() {
                    PolicyDecision::Allow
                } else {
                    PolicyDecision::Deny("authentication required".to_string())
                }
            }
            Self::RequireRole(role) => {
                if ctx.roles.contains(role) {
                    PolicyDecision::Allow
                } else {
                    PolicyDecision::Deny(format!("missing required role '{role}'"))
                }
            }
            Self::RequirePermission(perm) => {
                if ctx.permissions.contains(perm) {
                    PolicyDecision::Allow
                } else {
                    PolicyDecision::Deny(format!("missing required permission '{perm}'"))
                }
            }
            Self::RequireSameTenant => match (&ctx.subject_tenant, &ctx.resource_tenant) {
                (Some(st), Some(rt)) if st == rt => PolicyDecision::Allow,
                _ => PolicyDecision::Deny("cross-tenant resource access denied".to_string()),
            },
            Self::RequireOwnerOrRole(role) => {
                if ctx.roles.contains(role) {
                    return PolicyDecision::Allow;
                }
                match (&ctx.subject_id, &ctx.resource_owner_id) {
                    (Some(sub), Some(owner)) if sub == owner => PolicyDecision::Allow,
                    _ => PolicyDecision::Deny(
                        "only the resource owner or privileged role may access this resource"
                            .to_string(),
                    ),
                }
            }
        }
    }
}

type PolicyRuleFn = Arc<dyn Fn(&PolicyContext) -> PolicyDecision + Send + Sync>;

/// Extensible ABAC Policy Engine evaluating composable guards and custom policy rules.
#[derive(Default, Clone)]
pub struct PolicyEngine {
    guards: Vec<RouteGuard>,
    custom_rules: Vec<PolicyRuleFn>,
}

impl PolicyEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_guard(mut self, guard: RouteGuard) -> Self {
        self.guards.push(guard);
        self
    }

    pub fn with_rule<F>(mut self, rule: F) -> Self
    where
        F: Fn(&PolicyContext) -> PolicyDecision + Send + Sync + 'static,
    {
        self.custom_rules.push(Arc::new(rule));
        self
    }

    pub fn authorize(&self, ctx: &PolicyContext) -> PolicyDecision {
        for g in &self.guards {
            if let PolicyDecision::Deny(reason) = g.evaluate(ctx) {
                return PolicyDecision::Deny(reason);
            }
        }
        for rule in &self.custom_rules {
            if let PolicyDecision::Deny(reason) = rule(ctx) {
                return PolicyDecision::Deny(reason);
            }
        }
        PolicyDecision::Allow
    }
}
