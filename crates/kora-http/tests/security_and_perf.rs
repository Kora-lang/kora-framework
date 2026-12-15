//! Security (CSRF, Webhook Replay, Cookie Tampering, Multipart Traversal/Bomb, Protobuf Truncation) & Perf Tests for `kora-http`.

use kora_http::{
    BodyLimitPolicy, ContentNegotiator, CsrfProtector, GraphQlSchema, LoadBalanceStrategy,
    MediaFormat, ProtoWriter, ServiceInstance, ServiceRegistry, SignedCookieJar, WebhookVerifier,
    decode_proto_fields, parse_multipart,
};
use std::collections::BTreeMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[test]
fn security_blocks_csrf_webhook_replay_cookie_tamper_multipart_bomb_and_truncated_proto() {
    // 1. CSRF forgery blocked
    let csrf = CsrfProtector::new(b"csrf-secret-key-32b");
    let tok = csrf.issue_token("sess-A", "n1");
    assert!(csrf.validate("DELETE", "sess-A", Some(&tok), None).is_err());
    assert!(
        csrf.validate("POST", "sess-B", Some(&tok), Some(&tok))
            .is_err()
    );

    // 2. Webhook replay outside tolerance window blocked
    let wh = WebhookVerifier::new(b"whsec_123", 300);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let old_ts = now.saturating_sub(600);
    let old_sig = wh.sign(old_ts, b"{}").unwrap();
    assert!(wh.verify(old_ts, b"{}", &old_sig).is_err());

    // 3. Signed cookie tampering rejected
    let jar = SignedCookieJar::new(b"cookie-key");
    let header = jar.build_set_cookie("session", "role=user", 3600).unwrap();
    let raw_val = header
        .split(';')
        .next()
        .unwrap()
        .strip_prefix("session=")
        .unwrap();
    assert_eq!(
        jar.verify_cookie_value("session", raw_val).unwrap(),
        "role=user"
    );
    let forged = raw_val.replace("user", "admin");
    assert!(jar.verify_cookie_value("session", &forged).is_err());

    // 4. Multipart payload size bomb & CWE-22 filename blocked
    let body = b"--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"../../../etc/passwd\"\r\n\r\nhello\r\n--b--\r\n";
    assert!(parse_multipart("multipart/form-data; boundary=b", body, 10).is_err());
    let parts = parse_multipart("multipart/form-data; boundary=b", body, 1024).unwrap();
    assert_eq!(parts[0].filename.as_deref(), Some("passwd"));

    // 5. Body size limit enforced
    assert!(BodyLimitPolicy::new(1024).check(2048).is_err());

    // 6. Truncated protobuf wire bytes must return Err without panic
    assert!(decode_proto_fields(&[0x12, 0x7f, 0x01]).is_err());

    // 7. Unhealthy service instances excluded from load balancing
    let reg = ServiceRegistry::new();
    reg.register(ServiceInstance {
        id: "bad".into(),
        service_name: "auth".into(),
        endpoint: "http://10.0.0.9:8080".into(),
        weight: 1,
        healthy: false,
        active_connections: 0,
    });
    assert!(
        reg.select("auth", LoadBalanceStrategy::RoundRobin)
            .is_none()
    );
}

#[test]
fn perf_protobuf_graphql_and_content_negotiation_throughput() {
    let schema =
        GraphQlSchema::new().query("ping", |_| Ok(serde_json::json!({"ok": true, "v": 1})));
    let empty_vars = BTreeMap::new();

    let t0 = Instant::now();
    for i in 0..5_000u64 {
        let mut w = ProtoWriter::new();
        w.write_uint64(1, i);
        w.write_string(2, "kora-perf");
        let bytes = w.into_bytes();
        let fields = decode_proto_fields(&bytes).unwrap();
        assert_eq!(fields.len(), 2);
    }
    for _ in 0..1_000 {
        let res = schema.execute("query { ping { ok } }", &empty_vars);
        assert_eq!(res["data"]["ping"]["ok"], true);
    }
    let fmt = ContentNegotiator::negotiate(Some("application/yaml;q=0.9, application/json;q=0.5"));
    assert_eq!(fmt, MediaFormat::Yaml);

    assert!(
        t0.elapsed().as_millis() < 2500,
        "HTTP networking codec/GraphQL regression: {:?}",
        t0.elapsed()
    );
}
