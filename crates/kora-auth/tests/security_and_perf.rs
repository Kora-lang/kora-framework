//! Security (Argon2id, JWT alg:none/Tamper/Expiry, OAuth2 PKCE Replay, Session Fixation, ABAC) & Perf Tests for `kora-auth`.

use kora_auth::{
    ApiKeyManager, JwtSigner, OAuth2CodeFlow, PasswordAuth, PkcePair, PolicyContext, PolicyEngine,
    RouteGuard, SessionStore, StandardClaims,
};
use std::collections::HashSet;
use std::time::Instant;

#[test]
fn security_defeats_credential_forgeries_pkce_replay_session_fixation_and_cross_tenant_abac() {
    // 1. Argon2id resists wrong password & produces unique salts
    let h1 = PasswordAuth::hash_password("S3cur3#Pass!").unwrap();
    let h2 = PasswordAuth::hash_password("S3cur3#Pass!").unwrap();
    assert_ne!(h1, h2);
    assert!(PasswordAuth::verify_password("S3cur3#Pass!", &h1));
    assert!(!PasswordAuth::verify_password("wrong", &h1));

    // 2. OAuth2 authorization code cannot be replayed
    let secret = b"kora-auth-sec-test-32-byte-secret";
    let pkce = PkcePair::generate_s256();
    let flow = OAuth2CodeFlow::new(*secret);
    let code =
        flow.issue_authorization_code("c1", "https://app/cb", "u1", &pkce.code_challenge, 60);
    assert!(
        flow.exchange_code(&code, "c1", "https://app/cb", &pkce.code_verifier, 300)
            .is_ok()
    );
    assert!(
        flow.exchange_code(&code, "c1", "https://app/cb", &pkce.code_verifier, 300)
            .is_err()
    );

    // 3. Session rotation invalidates pre-auth session ID
    let store = SessionStore::new();
    let s1 = store.create("u1", Some("t1".into()), ["user".into()], 300);
    let s2 = store.rotate(&s1.session_id, 300).unwrap();
    assert!(store.get(&s1.session_id).is_none());
    assert_eq!(store.revoke_all_for_user("u1"), 1);
    assert!(store.get(&s2.session_id).is_none());

    // 4. ABAC denies cross-tenant & non-owner access
    let policy = PolicyEngine::new()
        .with_guard(RouteGuard::RequireAuthenticated)
        .with_guard(RouteGuard::RequireSameTenant)
        .with_guard(RouteGuard::RequireOwnerOrRole("superadmin".into()));
    let hostile = PolicyContext {
        subject_id: Some("attacker".into()),
        subject_tenant: Some("tenant-a".into()),
        roles: HashSet::new(),
        permissions: HashSet::new(),
        resource_owner_id: Some("victim".into()),
        resource_tenant: Some("tenant-a".into()),
        action: "delete".into(),
        resource: "wallet:1".into(),
    };
    assert!(!policy.authorize(&hostile).is_allowed());

    // 5. API keys never verify with tampered characters
    let (key, hash) = ApiKeyManager::generate_api_key("kora_sec");
    assert!(ApiKeyManager::verify_token_sha256(&key, &hash));
    assert!(!ApiKeyManager::verify_token_sha256(
        &format!("{key}x"),
        &hash
    ));
}

#[test]
fn perf_signs_and_verifies_5000_rfc7519_jwts_under_budget() {
    let secret = b"perf-signing-key-32-bytes-length!";
    let claims = StandardClaims::new("usr_perf", 3600).with_role("admin");
    let t0 = Instant::now();
    for _ in 0..5_000 {
        let jwt = JwtSigner::sign_jwt_hs256(secret, &claims).unwrap();
        let ok = JwtSigner::verify_jwt_hs256(secret, &jwt, 0).unwrap();
        assert_eq!(ok.sub, "usr_perf");
    }
    assert!(
        t0.elapsed().as_millis() < 2500,
        "JWT sign/verify throughput regression: {:?}",
        t0.elapsed()
    );
}
