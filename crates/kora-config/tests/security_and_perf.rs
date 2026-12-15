//! Security (Secret Redaction, Malformed TOML/.env Rejection) & Perf Tests for `kora-config`.

use kora_config::{ConfigStore, FeatureFlags};
use std::time::Instant;

#[test]
fn security_redacts_secrets_and_rejects_malformed_configs() {
    let mut cfg = ConfigStore::new();
    assert!(cfg.merge_toml_str("[[invalid toml").is_err());
    assert!(cfg.merge_dotenv_str("NO_EQUALS_SIGN").is_err());
    assert!(cfg.merge_dotenv_str("=empty_key").is_err());

    cfg.set("DATABASE_DSN", "postgres://user:pass@db/prod");
    cfg.set("STRIPE_API_KEY", "sk_live_secret");
    cfg.set("AUTH_TOKEN", "tok_secret");
    cfg.set("APP_NAME", "kora-billing");

    let safe = cfg.redacted_snapshot();
    assert_eq!(safe.get("DATABASE_DSN").unwrap(), "[REDACTED]");
    assert_eq!(safe.get("STRIPE_API_KEY").unwrap(), "[REDACTED]");
    assert_eq!(safe.get("AUTH_TOKEN").unwrap(), "[REDACTED]");
    assert_eq!(safe.get("APP_NAME").unwrap(), "kora-billing");
    assert!(cfg.validate_required(&["APP_NAME", "MISSING_KEY"]).is_err());
}

#[test]
fn perf_evaluates_20k_deterministic_feature_flag_checks_fast() {
    let mut flags = FeatureFlags::new();
    flags.set_flag("edge_routing", true, 50);
    let t0 = Instant::now();
    let mut hits = 0usize;
    for i in 0..20_000 {
        if flags.is_enabled_for("edge_routing", &format!("tenant-{i}")) {
            hits += 1;
        }
    }
    assert!((9_000..=11_000).contains(&hits));
    assert!(
        t0.elapsed().as_millis() < 2000,
        "FeatureFlags rollout evaluation regression: {:?}",
        t0.elapsed()
    );
}
