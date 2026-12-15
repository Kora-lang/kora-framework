//! Production Caching, Stampede Coalescing (Singleflight), and Fencing-Token Lease Locks for Kora.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
    last_accessed: Instant,
    tags: HashSet<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub entries: usize,
}

/// Thread-safe bounded TTL + LRU L1 cache with tag-based bulk invalidation.
#[derive(Debug, Clone)]
pub struct TtlCache<V: Clone + Send + Sync + 'static> {
    max_entries: usize,
    inner: Arc<RwLock<HashMap<String, CacheEntry<V>>>>,
    hits: Arc<AtomicU64>,
    misses: Arc<AtomicU64>,
    evictions: Arc<AtomicU64>,
}

impl<V: Clone + Send + Sync + 'static> TtlCache<V> {
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            inner: Arc::new(RwLock::new(HashMap::new())),
            hits: Arc::new(AtomicU64::new(0)),
            misses: Arc::new(AtomicU64::new(0)),
            evictions: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn set(&self, key: impl Into<String>, value: V, ttl: Duration) {
        self.set_with_tags(key, value, ttl, &[]);
    }

    pub fn set_with_tags(&self, key: impl Into<String>, value: V, ttl: Duration, tags: &[&str]) {
        let now = Instant::now();
        let mut map = self.inner.write().unwrap();
        let key_str = key.into();

        if !map.contains_key(&key_str) && map.len() >= self.max_entries {
            // First purge expired entries
            let before = map.len();
            map.retain(|_, e| e.expires_at > now);
            let purged = before - map.len();
            if purged > 0 {
                self.evictions.fetch_add(purged as u64, Ordering::Relaxed);
            }
            // If still at capacity, evict least-recently-accessed entry
            if map.len() >= self.max_entries
                && let Some(oldest_key) = map
                    .iter()
                    .min_by_key(|(_, e)| e.last_accessed)
                    .map(|(k, _)| k.clone())
            {
                map.remove(&oldest_key);
                self.evictions.fetch_add(1, Ordering::Relaxed);
            }
        }

        map.insert(
            key_str,
            CacheEntry {
                value,
                expires_at: now + ttl,
                last_accessed: now,
                tags: tags.iter().map(|t| (*t).to_string()).collect(),
            },
        );
    }

    pub fn get(&self, key: &str) -> Option<V> {
        let now = Instant::now();
        let mut map = self.inner.write().unwrap();
        if let Some(entry) = map.get_mut(key) {
            if entry.expires_at > now {
                entry.last_accessed = now;
                self.hits.fetch_add(1, Ordering::Relaxed);
                return Some(entry.value.clone());
            }
            map.remove(key);
            self.evictions.fetch_add(1, Ordering::Relaxed);
        }
        self.misses.fetch_add(1, Ordering::Relaxed);
        None
    }

    pub fn remove(&self, key: &str) -> bool {
        self.inner.write().unwrap().remove(key).is_some()
    }

    /// Invalidates all entries associated with `tag` (e.g. `tenant:acme` or `product:42`).
    pub fn invalidate_tag(&self, tag: &str) -> usize {
        let mut map = self.inner.write().unwrap();
        let before = map.len();
        map.retain(|_, entry| !entry.tags.contains(tag));
        before - map.len()
    }

    pub fn stats(&self) -> CacheStats {
        let len = self.inner.read().unwrap().len();
        CacheStats {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
            evictions: self.evictions.load(Ordering::Relaxed),
            entries: len,
        }
    }
}

type InflightMap<V> = HashMap<String, broadcast::Sender<Result<V, String>>>;

/// Async Singleflight request coalescer preventing cache stampede / thundering herds.
#[derive(Debug, Clone)]
pub struct Singleflight<V: Clone + Send + Sync + 'static> {
    inflight: Arc<Mutex<InflightMap<V>>>,
}

impl<V: Clone + Send + Sync + 'static> Default for Singleflight<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V: Clone + Send + Sync + 'static> Singleflight<V> {
    pub fn new() -> Self {
        Self {
            inflight: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Executes `work` once per concurrent key; simultaneous callers await the shared result.
    pub async fn execute<F, Fut>(&self, key: &str, work: F) -> Result<V, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<V, String>>,
    {
        let existing_rx = {
            let mut map = self.inflight.lock().unwrap();
            if let Some(tx) = map.get(key) {
                Some(tx.subscribe())
            } else {
                let (tx, _rx) = broadcast::channel(1);
                map.insert(key.to_string(), tx);
                None
            }
        };

        if let Some(mut rx) = existing_rx {
            return rx
                .recv()
                .await
                .map_err(|e| format!("singleflight leader dropped: {e}"))?;
        }

        let result = work().await;
        let tx = {
            let mut map = self.inflight.lock().unwrap();
            map.remove(key)
        };
        if let Some(sender) = tx {
            let _ = sender.send(result.clone());
        }
        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseLock {
    pub resource: String,
    pub owner: String,
    pub fencing_token: u64,
    pub expires_at: Instant,
}

/// In-process / pluggable lease lock manager issuing monotonic fencing tokens.
#[derive(Debug, Default, Clone)]
pub struct LeaseLockManager {
    locks: Arc<Mutex<HashMap<String, LeaseLock>>>,
    fencing_seq: Arc<AtomicU64>,
}

impl LeaseLockManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn try_acquire(&self, resource: &str, owner: &str, ttl: Duration) -> Option<LeaseLock> {
        let now = Instant::now();
        let mut map = self.locks.lock().unwrap();
        if let Some(existing) = map.get(resource)
            && existing.expires_at > now
            && existing.owner != owner
        {
            return None;
        }
        let token = self.fencing_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let lease = LeaseLock {
            resource: resource.to_string(),
            owner: owner.to_string(),
            fencing_token: token,
            expires_at: now + ttl,
        };
        map.insert(resource.to_string(), lease.clone());
        Some(lease)
    }

    pub fn release(&self, resource: &str, owner: &str, fencing_token: u64) -> bool {
        let mut map = self.locks.lock().unwrap();
        if let Some(existing) = map.get(resource)
            && existing.owner == owner
            && existing.fencing_token == fencing_token
        {
            map.remove(resource);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn ttl_cache_bounds_eviction_and_tag_invalidation() {
        let cache = TtlCache::new(2);
        cache.set_with_tags("u1", "alice", Duration::from_secs(60), &["tenant:a"]);
        cache.set_with_tags("u2", "bob", Duration::from_secs(60), &["tenant:a"]);
        assert_eq!(cache.get("u1"), Some("alice"));
        cache.set_with_tags("u3", "carol", Duration::from_secs(60), &["tenant:b"]);
        assert_eq!(cache.stats().entries, 2);

        let removed = cache.invalidate_tag("tenant:a");
        assert!(removed >= 1);
        assert_eq!(cache.get("u3"), Some("carol"));
    }

    #[tokio::test]
    async fn singleflight_coalesces_concurrent_misses() {
        let sf: Singleflight<String> = Singleflight::new();
        let calls = Arc::new(AtomicUsize::new(0));

        let mut handles = Vec::new();
        for _ in 0..8 {
            let sf_c = sf.clone();
            let calls_c = calls.clone();
            handles.push(tokio::spawn(async move {
                sf_c.execute("hot-key", || async move {
                    calls_c.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    Ok("computed-once".to_string())
                })
                .await
            }));
        }

        for h in handles {
            assert_eq!(h.await.unwrap().unwrap(), "computed-once");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn lease_lock_enforces_exclusivity_and_monotonic_fencing_tokens() {
        let mgr = LeaseLockManager::new();
        let l1 = mgr
            .try_acquire("payout:99", "worker-1", Duration::from_secs(30))
            .unwrap();
        assert!(
            mgr.try_acquire("payout:99", "worker-2", Duration::from_secs(30))
                .is_none()
        );
        assert!(mgr.release("payout:99", "worker-1", l1.fencing_token));
        let l2 = mgr
            .try_acquire("payout:99", "worker-2", Duration::from_secs(30))
            .unwrap();
        assert!(l2.fencing_token > l1.fencing_token);
    }
}
