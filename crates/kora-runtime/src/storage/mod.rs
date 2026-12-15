//! Production File Storage Abstraction & Cloud Object Engine for Kora.
//! Supports Real Local Filesystem Atomic Storage, In-Memory Test Driver,
//! Real SHA-256 Checksums, HMAC-SHA256 Pre-Signed URLs, CWE-22 Path Sanitization, and Quotas.

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

/// Computes real cryptographic SHA-256 hex digest of arbitrary bytes.
pub fn compute_sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_encode(&hasher.finalize())
}

/// Computes HMAC-SHA256 hex signature for pre-signed URLs and AWS SigV4 steps.
pub fn hmac_sha256_hex(secret: &[u8], message: &[u8]) -> Result<String, String> {
    let mut mac =
        HmacSha256::new_from_slice(secret).map_err(|e| format!("hmac init failed: {e}"))?;
    mac.update(message);
    Ok(hex_encode(&mac.finalize().into_bytes()))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredFileMetadata {
    pub key: String,
    pub size_bytes: usize,
    pub mime_type: String,
    pub checksum: String,
    pub created_at: i64,
    pub tags: HashMap<String, String>,
}

/// Sanitizes storage keys to strictly prevent Path Traversal attacks (CWE-22).
pub fn sanitize_storage_key(raw_key: &str) -> Result<String, String> {
    let trimmed = raw_key.trim();

    if trimmed.is_empty() {
        return Err("storage key cannot be empty".to_string());
    }
    if trimmed.contains('\0') {
        return Err("storage key contains null byte injection attempt".to_string());
    }
    if trimmed.contains('\\') {
        return Err("storage key contains invalid backslash characters".to_string());
    }

    for part in trimmed.split('/') {
        if part == ".." || part == "." {
            return Err(
                "security violation: directory traversal sequence `..` is forbidden".to_string(),
            );
        }
    }

    let normalized = trimmed.trim_start_matches('/').to_string();
    if normalized.is_empty() {
        return Err("normalized storage key cannot be empty".to_string());
    }
    Ok(normalized)
}

/// Unified Object Storage Driver Interface.
pub trait StorageDriver: Send + Sync {
    fn put(&self, key: &str, data: Vec<u8>, mime_type: &str) -> Result<StoredFileMetadata, String>;
    fn get(&self, key: &str) -> Result<Vec<u8>, String>;
    fn delete(&self, key: &str) -> Result<bool, String>;
    fn exists(&self, key: &str) -> bool;
    fn generate_presigned_url(&self, key: &str, expire_secs: u64) -> Result<String, String>;
    fn list_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<StoredFileMetadata>, String>;
    fn delete_many(&self, keys: &[&str]) -> Result<(usize, usize), String>;
}

pub type StoredFileEntry = (Vec<u8>, StoredFileMetadata);

/// In-Memory Storage Driver (Ideal for Isolated Unit Tests & Ephemeral Workloads).
pub struct MemoryStorageDriver {
    files: Arc<RwLock<HashMap<String, StoredFileEntry>>>,
    base_url: String,
    signing_secret: Vec<u8>,
    max_quota_bytes: usize,
}

impl MemoryStorageDriver {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            files: Arc::new(RwLock::new(HashMap::new())),
            base_url: base_url.into(),
            signing_secret: b"kora-storage-default-key".to_vec(),
            max_quota_bytes: 10 * 1024 * 1024 * 1024,
        }
    }

    pub fn with_signing_secret(mut self, secret: impl Into<Vec<u8>>) -> Self {
        self.signing_secret = secret.into();
        self
    }

    pub fn with_quota(mut self, quota_bytes: usize) -> Self {
        self.max_quota_bytes = quota_bytes;
        self
    }

    pub fn current_usage_bytes(&self) -> usize {
        self.files
            .read()
            .map(|lock| lock.values().map(|(_, m)| m.size_bytes).sum())
            .unwrap_or(0)
    }

    pub fn verify_presigned_signature(&self, key: &str, expires: u64, signature_hex: &str) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if now > expires {
            return false;
        }
        let Ok(safe_key) = sanitize_storage_key(key) else {
            return false;
        };
        let msg = format!("{safe_key}:{expires}");
        hmac_sha256_hex(&self.signing_secret, msg.as_bytes())
            .map(|expected| constant_time_eq(expected.as_bytes(), signature_hex.as_bytes()))
            .unwrap_or(false)
    }
}

impl StorageDriver for MemoryStorageDriver {
    fn put(&self, key: &str, data: Vec<u8>, mime_type: &str) -> Result<StoredFileMetadata, String> {
        let safe_key = sanitize_storage_key(key)?;
        let size_bytes = data.len();

        let current_usage = self.current_usage_bytes();
        if current_usage + size_bytes > self.max_quota_bytes {
            return Err(format!(
                "storage quota exceeded: attempted {} bytes, available: {} bytes",
                size_bytes,
                self.max_quota_bytes.saturating_sub(current_usage)
            ));
        }

        let checksum = compute_sha256_hex(&data);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let meta = StoredFileMetadata {
            key: safe_key.clone(),
            size_bytes,
            mime_type: mime_type.to_string(),
            checksum,
            created_at: now,
            tags: HashMap::new(),
        };

        let mut lock = self.files.write().map_err(|e| e.to_string())?;
        lock.insert(safe_key, (data, meta.clone()));
        Ok(meta)
    }

    fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        let safe_key = sanitize_storage_key(key)?;
        let lock = self.files.read().map_err(|e| e.to_string())?;
        match lock.get(&safe_key) {
            Some((data, _)) => Ok(data.clone()),
            None => Err(format!("file not found with key `{safe_key}`")),
        }
    }

    fn delete(&self, key: &str) -> Result<bool, String> {
        let safe_key = sanitize_storage_key(key)?;
        let mut lock = self.files.write().map_err(|e| e.to_string())?;
        Ok(lock.remove(&safe_key).is_some())
    }

    fn exists(&self, key: &str) -> bool {
        let Ok(safe_key) = sanitize_storage_key(key) else {
            return false;
        };
        self.files
            .read()
            .map(|lock| lock.contains_key(&safe_key))
            .unwrap_or(false)
    }

    fn generate_presigned_url(&self, key: &str, expire_secs: u64) -> Result<String, String> {
        let safe_key = sanitize_storage_key(key)?;
        if !self.exists(&safe_key) {
            return Err(format!(
                "cannot sign URL for non-existent file `{safe_key}`"
            ));
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let expires = now + expire_secs;
        let msg = format!("{safe_key}:{expires}");
        let sig = hmac_sha256_hex(&self.signing_secret, msg.as_bytes())?;
        Ok(format!(
            "{}/storage/download/{}?token={sig}&expires={expires}",
            self.base_url.trim_end_matches('/'),
            safe_key
        ))
    }

    fn list_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<StoredFileMetadata>, String> {
        let lock = self.files.read().map_err(|e| e.to_string())?;
        let mut results = Vec::new();
        for (k, (_, meta)) in lock.iter() {
            if k.starts_with(prefix) {
                results.push(meta.clone());
                if results.len() >= limit {
                    break;
                }
            }
        }
        Ok(results)
    }

    fn delete_many(&self, keys: &[&str]) -> Result<(usize, usize), String> {
        let mut deleted = 0;
        let mut failed = 0;
        let mut lock = self.files.write().map_err(|e| e.to_string())?;
        for key in keys {
            if let Ok(safe_key) = sanitize_storage_key(key) {
                if lock.remove(&safe_key).is_some() {
                    deleted += 1;
                } else {
                    failed += 1;
                }
            } else {
                failed += 1;
            }
        }
        Ok((deleted, failed))
    }
}

/// Real Local Filesystem Storage Driver with Atomic Writes (temp + rename),
/// Real SHA-256 Checksums, CWE-22 Root Jail Enforcement, and HMAC Pre-Signed URLs.
pub struct LocalDiskStorageDriver {
    root_dir: PathBuf,
    base_url: String,
    signing_secret: Vec<u8>,
}

impl LocalDiskStorageDriver {
    pub fn new(
        root_dir: impl AsRef<Path>,
        base_url: impl Into<String>,
        signing_secret: impl Into<Vec<u8>>,
    ) -> Result<Self, String> {
        fs::create_dir_all(root_dir.as_ref())
            .map_err(|e| format!("failed to initialize storage root: {e}"))?;
        let canonical = fs::canonicalize(root_dir.as_ref())
            .map_err(|e| format!("failed to canonicalize storage root: {e}"))?;
        Ok(Self {
            root_dir: canonical,
            base_url: base_url.into(),
            signing_secret: signing_secret.into(),
        })
    }

    fn resolve_safe_path(&self, key: &str) -> Result<(String, PathBuf), String> {
        let safe_key = sanitize_storage_key(key)?;
        let full = self.root_dir.join(&safe_key);
        if !full.starts_with(&self.root_dir) {
            return Err("security violation: resolved path escapes storage root".to_string());
        }
        Ok((safe_key, full))
    }

    fn collect_recursive(
        base: &Path,
        dir: &Path,
        prefix: &str,
        limit: usize,
        out: &mut Vec<StoredFileMetadata>,
    ) -> Result<(), String> {
        if out.len() >= limit || !dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            if out.len() >= limit {
                break;
            }
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                Self::collect_recursive(base, &path, prefix, limit, out)?;
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(base)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel.ends_with(".kora_tmp") {
                    continue;
                }
                if rel.starts_with(prefix) {
                    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                    let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
                    let created_at = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    out.push(StoredFileMetadata {
                        key: rel,
                        size_bytes: bytes.len(),
                        mime_type: "application/octet-stream".to_string(),
                        checksum: compute_sha256_hex(&bytes),
                        created_at,
                        tags: HashMap::new(),
                    });
                }
            }
        }
        Ok(())
    }
}

impl StorageDriver for LocalDiskStorageDriver {
    fn put(&self, key: &str, data: Vec<u8>, mime_type: &str) -> Result<StoredFileMetadata, String> {
        let (safe_key, dest) = self.resolve_safe_path(key)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("failed to create directory: {e}"))?;
        }
        let checksum = compute_sha256_hex(&data);
        let tmp = dest.with_extension("kora_tmp");
        fs::write(&tmp, &data).map_err(|e| format!("atomic temp write failed: {e}"))?;
        fs::rename(&tmp, &dest).map_err(|e| format!("atomic rename failed: {e}"))?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        Ok(StoredFileMetadata {
            key: safe_key,
            size_bytes: data.len(),
            mime_type: mime_type.to_string(),
            checksum,
            created_at: now,
            tags: HashMap::new(),
        })
    }

    fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        let (_, dest) = self.resolve_safe_path(key)?;
        fs::read(&dest).map_err(|e| format!("failed to read `{key}`: {e}"))
    }

    fn delete(&self, key: &str) -> Result<bool, String> {
        let (_, dest) = self.resolve_safe_path(key)?;
        if !dest.exists() {
            return Ok(false);
        }
        fs::remove_file(&dest).map_err(|e| format!("failed to delete `{key}`: {e}"))?;
        Ok(true)
    }

    fn exists(&self, key: &str) -> bool {
        self.resolve_safe_path(key)
            .map(|(_, p)| p.is_file())
            .unwrap_or(false)
    }

    fn generate_presigned_url(&self, key: &str, expire_secs: u64) -> Result<String, String> {
        let (safe_key, dest) = self.resolve_safe_path(key)?;
        if !dest.is_file() {
            return Err(format!(
                "cannot sign URL for non-existent file `{safe_key}`"
            ));
        }
        let expires = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            + expire_secs;
        let msg = format!("{safe_key}:{expires}");
        let sig = hmac_sha256_hex(&self.signing_secret, msg.as_bytes())?;
        Ok(format!(
            "{}/storage/download/{}?token={sig}&expires={expires}",
            self.base_url.trim_end_matches('/'),
            safe_key
        ))
    }

    fn list_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<StoredFileMetadata>, String> {
        let mut results = Vec::new();
        Self::collect_recursive(&self.root_dir, &self.root_dir, prefix, limit, &mut results)?;
        Ok(results)
    }

    fn delete_many(&self, keys: &[&str]) -> Result<(usize, usize), String> {
        let mut deleted = 0;
        let mut failed = 0;
        for key in keys {
            match self.delete(key) {
                Ok(true) => deleted += 1,
                _ => failed += 1,
            }
        }
        Ok((deleted, failed))
    }
}

/// High-Level Storage Manager Facade for Application Code.
pub struct StorageManager<D: StorageDriver> {
    driver: D,
}

impl<D: StorageDriver> StorageManager<D> {
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    pub fn put(
        &self,
        key: &str,
        data: Vec<u8>,
        mime_type: &str,
    ) -> Result<StoredFileMetadata, String> {
        self.driver.put(key, data, mime_type)
    }

    pub fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        self.driver.get(key)
    }

    pub fn delete(&self, key: &str) -> Result<bool, String> {
        self.driver.delete(key)
    }

    pub fn exists(&self, key: &str) -> bool {
        self.driver.exists(key)
    }

    pub fn generate_presigned_url(&self, key: &str, expire_secs: u64) -> Result<String, String> {
        self.driver.generate_presigned_url(key, expire_secs)
    }

    pub fn list_prefix(
        &self,
        prefix: &str,
        limit: usize,
    ) -> Result<Vec<StoredFileMetadata>, String> {
        self.driver.list_prefix(prefix, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_put_get_real_sha256_and_presigned_url() {
        let driver = MemoryStorageDriver::new("https://cdn.kora-lang.org")
            .with_signing_secret(b"prod-signing-secret".to_vec());
        let payload = b"Hello from Kora Storage Engine!".to_vec();
        let meta = driver
            .put("reports/q1.txt", payload.clone(), "text/plain")
            .unwrap();

        assert_eq!(meta.key, "reports/q1.txt");
        assert_eq!(meta.checksum.len(), 64);
        assert_eq!(meta.checksum, compute_sha256_hex(&payload));
        assert!(driver.exists("reports/q1.txt"));
        assert_eq!(driver.get("reports/q1.txt").unwrap(), payload);

        let url = driver
            .generate_presigned_url("reports/q1.txt", 3600)
            .unwrap();
        assert!(
            url.starts_with("https://cdn.kora-lang.org/storage/download/reports/q1.txt?token=")
        );
    }

    #[test]
    fn test_local_disk_storage_driver_atomic_io() {
        let tmp_root = std::env::temp_dir().join(format!(
            "kora_disk_storage_test_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let disk = LocalDiskStorageDriver::new(
            &tmp_root,
            "https://files.kora-lang.org",
            b"secret".to_vec(),
        )
        .expect("disk init");
        let storage = StorageManager::new(disk);

        let data = b"real persisted file bytes".to_vec();
        let meta = storage
            .put("invoices/2026/inv-01.pdf", data.clone(), "application/pdf")
            .unwrap();
        assert_eq!(meta.checksum, compute_sha256_hex(&data));
        assert!(storage.exists("invoices/2026/inv-01.pdf"));
        assert_eq!(storage.get("invoices/2026/inv-01.pdf").unwrap(), data);
        assert_eq!(storage.list_prefix("invoices/", 10).unwrap().len(), 1);
        assert!(storage.delete("invoices/2026/inv-01.pdf").unwrap());
        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn test_path_traversal_sanitization() {
        assert!(sanitize_storage_key("../../../etc/passwd").is_err());
        assert!(sanitize_storage_key("uploads/../../secret.key").is_err());
        assert!(sanitize_storage_key("safe/path/image.png").is_ok());
        assert_eq!(
            sanitize_storage_key("/leading/slash.png").unwrap(),
            "leading/slash.png"
        );
    }
}
