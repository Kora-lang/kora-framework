//! Layered Configuration Management & Deterministic Feature Flags for Kora.
//!
//! Supports precedence layering (defaults < TOML < .env < OS environment),
//! typed schema validation, automatic secret redaction, and SHA-256 rollout flags.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const SENSITIVE_FRAGMENTS: &[&str] = &[
    "secret",
    "password",
    "passwd",
    "token",
    "api_key",
    "apikey",
    "private_key",
    "credential",
    "dsn",
    "auth",
];

/// Layered key-value configuration store with typed readers and secret redaction.
#[derive(Debug, Clone, Default)]
pub struct ConfigStore {
    values: BTreeMap<String, String>,
}

impl ConfigStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_default(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.values.insert(key.into(), value.into());
        self
    }

    /// Loads flattened keys from a TOML string (nested tables become `TABLE_KEY` uppercase).
    pub fn merge_toml_str(&mut self, toml_src: &str) -> Result<(), String> {
        let parsed: toml::Value =
            toml::from_str(toml_src).map_err(|e| format!("failed parsing TOML config: {e}"))?;
        self.flatten_toml("", &parsed);
        Ok(())
    }

    fn flatten_toml(&mut self, prefix: &str, value: &toml::Value) {
        match value {
            toml::Value::Table(map) => {
                for (k, v) in map {
                    let next = if prefix.is_empty() {
                        k.to_ascii_uppercase()
                    } else {
                        format!("{prefix}_{}", k.to_ascii_uppercase())
                    };
                    self.flatten_toml(&next, v);
                }
            }
            toml::Value::String(s) => {
                self.values.insert(prefix.to_string(), s.clone());
            }
            toml::Value::Integer(i) => {
                self.values.insert(prefix.to_string(), i.to_string());
            }
            toml::Value::Float(f) => {
                self.values.insert(prefix.to_string(), f.to_string());
            }
            toml::Value::Boolean(b) => {
                self.values.insert(prefix.to_string(), b.to_string());
            }
            toml::Value::Datetime(dt) => {
                self.values.insert(prefix.to_string(), dt.to_string());
            }
            toml::Value::Array(arr) => {
                let joined: Vec<String> = arr
                    .iter()
                    .map(|item| match item {
                        toml::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .collect();
                self.values.insert(prefix.to_string(), joined.join(","));
            }
        }
    }

    /// Parses `.env` syntax (`KEY=VALUE`, `export KEY="VALUE"`, `# comments`).
    pub fn merge_dotenv_str(&mut self, content: &str) -> Result<(), String> {
        for (idx, raw_line) in content.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let stripped = line.strip_prefix("export ").unwrap_or(line).trim();
            let Some((k, v)) = stripped.split_once('=') else {
                return Err(format!("invalid .env syntax on line {}", idx + 1));
            };
            let key = k.trim().to_string();
            if key.is_empty() {
                return Err(format!("empty key in .env on line {}", idx + 1));
            }
            let val = unquote_env_value(v.trim());
            self.values.insert(key, val);
        }
        Ok(())
    }

    /// Merges OS environment variables matching an optional prefix (e.g. `KORA_`).
    pub fn merge_os_env(&mut self, prefix: Option<&str>) {
        for (k, v) in std::env::vars() {
            if let Some(p) = prefix {
                if let Some(rest) = k.strip_prefix(p) {
                    self.values.insert(rest.to_string(), v);
                }
            } else {
                self.values.insert(k, v);
            }
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }

    pub fn require_string(&self, key: &str) -> Result<String, String> {
        self.get(key)
            .filter(|v| !v.trim().is_empty())
            .map(|v| v.to_string())
            .ok_or_else(|| format!("missing required configuration key: '{key}'"))
    }

    pub fn require_u16(&self, key: &str) -> Result<u16, String> {
        let raw = self.require_string(key)?;
        raw.parse::<u16>()
            .map_err(|_| format!("configuration key '{key}' must be a valid u16, got '{raw}'"))
    }

    pub fn get_bool(&self, key: &str, default: bool) -> Result<bool, String> {
        match self.get(key) {
            None => Ok(default),
            Some(v) => match v.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Ok(true),
                "false" | "0" | "no" | "off" => Ok(false),
                other => Err(format!(
                    "configuration key '{key}' must be boolean, got '{other}'"
                )),
            },
        }
    }

    /// Validates that every key in `required_keys` is present and non-empty.
    pub fn validate_required(&self, required_keys: &[&str]) -> Result<(), Vec<String>> {
        let missing: Vec<String> = required_keys
            .iter()
            .filter(|&&k| self.get(k).map(|v| v.trim().is_empty()).unwrap_or(true))
            .map(|&k| format!("missing required key: {k}"))
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(missing)
        }
    }

    /// Returns a safe map with secret-looking keys redacted for startup logs & diagnostics.
    pub fn redacted_snapshot(&self) -> BTreeMap<String, String> {
        self.values
            .iter()
            .map(|(k, v)| {
                let lower = k.to_ascii_lowercase();
                let is_secret = SENSITIVE_FRAGMENTS.iter().any(|frag| lower.contains(frag));
                let safe_val = if is_secret {
                    "[REDACTED]".to_string()
                } else {
                    v.clone()
                };
                (k.clone(), safe_val)
            })
            .collect()
    }
}

fn unquote_env_value(raw: &str) -> String {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        raw[1..raw.len() - 1].to_string()
    } else {
        raw.to_string()
    }
}

/// Feature flag definition supporting global switches, allowlists, and percentage rollouts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureRule {
    pub enabled: bool,
    pub rollout_percent: u8,
    pub allowlist: BTreeSet<String>,
}

/// Deterministic feature-flag evaluator.
#[derive(Debug, Default, Clone)]
pub struct FeatureFlags {
    rules: BTreeMap<String, FeatureRule>,
}

impl FeatureFlags {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_flag(&mut self, name: impl Into<String>, enabled: bool, rollout_percent: u8) {
        self.rules.insert(
            name.into(),
            FeatureRule {
                enabled,
                rollout_percent: rollout_percent.min(100),
                allowlist: BTreeSet::new(),
            },
        );
    }

    pub fn allow_subject(&mut self, flag_name: &str, subject_id: impl Into<String>) {
        if let Some(rule) = self.rules.get_mut(flag_name) {
            rule.allowlist.insert(subject_id.into());
        }
    }

    /// Evaluates whether `flag_name` is active for `subject_id` using deterministic SHA-256 bucketing.
    pub fn is_enabled_for(&self, flag_name: &str, subject_id: &str) -> bool {
        let Some(rule) = self.rules.get(flag_name) else {
            return false;
        };
        if !rule.enabled {
            return false;
        }
        if rule.allowlist.contains(subject_id) {
            return true;
        }
        if rule.rollout_percent >= 100 {
            return true;
        }
        if rule.rollout_percent == 0 {
            return false;
        }
        let mut hasher = Sha256::new();
        hasher.update(flag_name.as_bytes());
        hasher.update(b":");
        hasher.update(subject_id.as_bytes());
        let digest = hasher.finalize();
        let bucket = u16::from_be_bytes([digest[0], digest[1]]) % 100;
        bucket < (rule.rollout_percent as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_toml_dotenv_and_redacts_secrets() {
        let mut cfg = ConfigStore::new().with_default("SERVER_PORT", "8080");
        cfg.merge_toml_str(
            r#"
            [server]
            port = 9090
            host = "0.0.0.0"
            "#,
        )
        .unwrap();
        cfg.merge_dotenv_str(
            r#"
            # Override port
            export SERVER_PORT="3000"
            JWT_SECRET="ultra-secret-value"
            ENABLE_TLS=true
            "#,
        )
        .unwrap();

        assert_eq!(cfg.require_u16("SERVER_PORT").unwrap(), 3000);
        assert_eq!(cfg.require_string("SERVER_HOST").unwrap(), "0.0.0.0");
        assert!(cfg.get_bool("ENABLE_TLS", false).unwrap());
        assert!(
            cfg.validate_required(&["SERVER_PORT", "JWT_SECRET"])
                .is_ok()
        );

        let safe = cfg.redacted_snapshot();
        assert_eq!(safe.get("JWT_SECRET").unwrap(), "[REDACTED]");
        assert_eq!(safe.get("SERVER_HOST").unwrap(), "0.0.0.0");
    }

    #[test]
    fn feature_flags_rollout_is_deterministic() {
        let mut flags = FeatureFlags::new();
        flags.set_flag("new_checkout", true, 25);
        flags.allow_subject("new_checkout", "vip-tenant");

        assert!(flags.is_enabled_for("new_checkout", "vip-tenant"));
        let first = flags.is_enabled_for("new_checkout", "user-42");
        let second = flags.is_enabled_for("new_checkout", "user-42");
        assert_eq!(first, second);

        let mut enabled_count = 0;
        for i in 0..1000 {
            if flags.is_enabled_for("new_checkout", &format!("user-{i}")) {
                enabled_count += 1;
            }
        }
        assert!((180..=320).contains(&enabled_count));
    }
}
