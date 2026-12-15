//! Content-Addressable Incremental Compilation Cache for Reproducible Kora Builds.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedBuildUnit {
    pub unit_name: String,
    pub fingerprint_sha256: String,
    pub artifact_path: String,
    pub compiler_version: String,
}

/// Deterministic SHA-256 build cache avoiding redundant Rust codegen & Cargo recompilation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IncrementalBuildCache {
    pub units: BTreeMap<String, CachedBuildUnit>,
}

impl IncrementalBuildCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Computes a deterministic SHA-256 fingerprint across sorted `(path, content)` inputs and compiler version.
    pub fn compute_fingerprint(
        sources: &BTreeMap<String, String>,
        compiler_version: &str,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"kora-incremental-v1:");
        hasher.update(compiler_version.as_bytes());
        hasher.update(b"\n");
        for (path, content) in sources {
            hasher.update(path.as_bytes());
            hasher.update(b"\0");
            hasher.update((content.len() as u64).to_be_bytes());
            hasher.update(content.as_bytes());
            hasher.update(b"\n");
        }
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    pub fn is_up_to_date(&self, unit_name: &str, current_fingerprint: &str) -> bool {
        self.units
            .get(unit_name)
            .map(|u| u.fingerprint_sha256 == current_fingerprint)
            .unwrap_or(false)
    }

    pub fn record(
        &mut self,
        unit_name: impl Into<String>,
        fingerprint_sha256: impl Into<String>,
        artifact_path: impl Into<String>,
        compiler_version: impl Into<String>,
    ) {
        let name = unit_name.into();
        self.units.insert(
            name.clone(),
            CachedBuildUnit {
                unit_name: name,
                fingerprint_sha256: fingerprint_sha256.into(),
                artifact_path: artifact_path.into(),
                compiler_version: compiler_version.into(),
            },
        );
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| format!("failed saving build cache: {e}"))
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let raw =
            fs::read_to_string(path).map_err(|e| format!("failed reading build cache: {e}"))?;
        serde_json::from_str(&raw).map_err(|e| format!("corrupt build cache JSON: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_build_cache_detects_source_changes() {
        let mut sources = BTreeMap::new();
        sources.insert(
            "src/main.kora".into(),
            "fn main() { println(\"v1\") }".into(),
        );
        let fp1 = IncrementalBuildCache::compute_fingerprint(&sources, "0.4.1");
        let fp1_again = IncrementalBuildCache::compute_fingerprint(&sources, "0.4.1");
        assert_eq!(fp1, fp1_again);

        let mut cache = IncrementalBuildCache::new();
        assert!(!cache.is_up_to_date("app", &fp1));
        cache.record("app", &fp1, "target/release/app", "0.4.1");
        assert!(cache.is_up_to_date("app", &fp1));

        sources.insert(
            "src/main.kora".into(),
            "fn main() { println(\"v2\") }".into(),
        );
        let fp2 = IncrementalBuildCache::compute_fingerprint(&sources, "0.4.1");
        assert_ne!(fp1, fp2);
        assert!(!cache.is_up_to_date("app", &fp2));
    }
}
