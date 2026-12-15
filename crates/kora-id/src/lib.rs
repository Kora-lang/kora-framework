//! Distributed, sortable, and cryptographically random ID generators for Kora.
//!
//! Includes UUID v4, RFC 9562 time-ordered UUID v7, Crockford Base32 ULID,
//! URL-safe NanoID, 64-bit Snowflake IDs, and Stripe-style typed prefixed IDs.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const NANOID_ALPHABET: &[u8; 64] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz-";

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn fill_random(buf: &mut [u8]) {
    getrandom::getrandom(buf).expect("OS CSPRNG unavailable");
}

/// Generates a random RFC 4122 UUID v4 string.
pub fn uuid_v4() -> String {
    Uuid::new_v4().to_string()
}

/// Generates a time-ordered RFC 9562 UUID v7 string (48-bit Unix ms + 74-bit CSPRNG).
pub fn uuid_v7() -> String {
    uuid_v7_from_millis(now_millis())
}

/// Generates an RFC 9562 UUID v7 for an explicit Unix millisecond timestamp.
pub fn uuid_v7_from_millis(ts_ms: u64) -> String {
    let mut bytes = [0u8; 16];
    fill_random(&mut bytes);
    let ts_bytes = ts_ms.to_be_bytes();
    bytes[0..6].copy_from_slice(&ts_bytes[2..8]);
    // Set version 7 (0111xxxx)
    bytes[6] = (bytes[6] & 0x0f) | 0x70;
    // Set RFC 4122 variant (10xxxxxx)
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

/// Generates a 26-character lexicographically sortable Crockford Base32 ULID.
pub fn ulid() -> String {
    ulid_from_millis(now_millis())
}

/// Generates a ULID for a specific Unix millisecond timestamp (48-bit time + 80-bit random).
pub fn ulid_from_millis(ts_ms: u64) -> String {
    let mut rand_bytes = [0u8; 10];
    fill_random(&mut rand_bytes);

    let mut out = [0u8; 26];
    // Encode 48-bit timestamp into first 10 Crockford Base32 chars (most significant first)
    let mut ts = ts_ms;
    for i in (0..10).rev() {
        out[i] = CROCKFORD[(ts & 0x1f) as usize];
        ts >>= 5;
    }

    // Encode 80-bit randomness into last 16 Crockford Base32 chars
    let mut bits: u128 = 0;
    for &b in &rand_bytes {
        bits = (bits << 8) | (b as u128);
    }
    for i in (10..26).rev() {
        out[i] = CROCKFORD[(bits & 0x1f) as usize];
        bits >>= 5;
    }

    String::from_utf8(out.to_vec()).expect("ASCII Crockford output")
}

/// Extracts the 48-bit Unix millisecond timestamp from a valid 26-character ULID.
pub fn ulid_timestamp_ms(id: &str) -> Result<u64, String> {
    if id.len() != 26 {
        return Err("ULID must be exactly 26 characters".to_string());
    }
    let mut ts = 0u64;
    for b in id.as_bytes()[..10].iter() {
        let ch = b.to_ascii_uppercase();
        let val = CROCKFORD
            .iter()
            .position(|&c| c == ch)
            .ok_or_else(|| format!("invalid Crockford Base32 char: {}", ch as char))?
            as u64;
        ts = (ts << 5) | val;
    }
    Ok(ts)
}

/// Generates a URL-safe NanoID of `len` characters with zero modulo bias (power-of-2 alphabet).
pub fn nanoid(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    fill_random(&mut bytes);
    let chars: Vec<u8> = bytes
        .into_iter()
        .map(|b| NANOID_ALPHABET[(b & 63) as usize])
        .collect();
    String::from_utf8(chars).expect("ASCII nanoid alphabet")
}

/// Stripe-style typed prefixed identifier (e.g. `usr_01J...`, `inv_01J...`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PrefixedId(String);

impl PrefixedId {
    pub fn generate(prefix: &str) -> Result<Self, String> {
        if prefix.is_empty()
            || !prefix
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err("prefix must be non-empty lowercase alphanumeric".to_string());
        }
        Ok(Self(format!("{prefix}_{}", ulid())))
    }

    pub fn parse(expected_prefix: &str, value: &str) -> Result<Self, String> {
        let expected = format!("{expected_prefix}_");
        let suffix = value
            .strip_prefix(&expected)
            .ok_or_else(|| format!("expected prefix '{expected_prefix}_' in '{value}'"))?;
        ulid_timestamp_ms(suffix)?;
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Thread-safe 64-bit Snowflake ID generator:
/// 1 unused sign bit | 41-bit ms timestamp since custom epoch | 10-bit worker ID | 12-bit sequence.
pub struct SnowflakeGenerator {
    epoch_ms: u64,
    worker_id: u64,
    state: Mutex<(u64, u64)>, // (last_ts, sequence)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnowflakeParts {
    pub timestamp_ms: u64,
    pub worker_id: u16,
    pub sequence: u16,
}

impl SnowflakeGenerator {
    /// Default Kora epoch: 2024-01-01T00:00:00Z.
    pub const DEFAULT_EPOCH_MS: u64 = 1_704_067_200_000;

    pub fn new(worker_id: u16) -> Result<Self, String> {
        Self::with_epoch(worker_id, Self::DEFAULT_EPOCH_MS)
    }

    pub fn with_epoch(worker_id: u16, epoch_ms: u64) -> Result<Self, String> {
        if worker_id >= 1024 {
            return Err("worker_id must be in 0..1024".to_string());
        }
        Ok(Self {
            epoch_ms,
            worker_id: worker_id as u64,
            state: Mutex::new((0, 0)),
        })
    }

    pub fn next_id(&self) -> u64 {
        let mut guard = self.state.lock().unwrap();
        let mut ts = now_millis().saturating_sub(self.epoch_ms);
        if ts < guard.0 {
            // Clock moved backward: hold monotonic timestamp
            ts = guard.0;
        }
        if ts == guard.0 {
            guard.1 = (guard.1 + 1) & 0xfff;
            if guard.1 == 0 {
                // Sequence exhausted in this millisecond: advance logical ms
                ts += 1;
            }
        } else {
            guard.1 = 0;
        }
        guard.0 = ts;
        ((ts & 0x1ff_ffff_ffff) << 22) | (self.worker_id << 12) | guard.1
    }

    pub fn decode(&self, id: u64) -> SnowflakeParts {
        SnowflakeParts {
            timestamp_ms: (id >> 22) + self.epoch_ms,
            worker_id: ((id >> 12) & 0x3ff) as u16,
            sequence: (id & 0xfff) as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_v7_and_ulid_are_time_ordered() {
        let u1 = uuid_v7_from_millis(1_700_000_000_000);
        let u2 = uuid_v7_from_millis(1_700_000_001_000);
        assert!(u2 > u1);
        assert_eq!(&u1[14..15], "7");

        let l1 = ulid_from_millis(1_700_000_000_123);
        let l2 = ulid_from_millis(1_700_000_005_000);
        assert_eq!(l1.len(), 26);
        assert!(l2 > l1);
        assert_eq!(ulid_timestamp_ms(&l1).unwrap(), 1_700_000_000_123);
    }

    #[test]
    fn nanoid_prefixed_and_snowflake_work() {
        assert_eq!(nanoid(21).len(), 21);
        assert_eq!(uuid_v4().len(), 36);

        let usr = PrefixedId::generate("usr").unwrap();
        assert!(PrefixedId::parse("usr", usr.as_str()).is_ok());
        assert!(PrefixedId::parse("inv", usr.as_str()).is_err());

        let snowflake = SnowflakeGenerator::new(42).unwrap();
        let a = snowflake.next_id();
        let b = snowflake.next_id();
        assert!(b > a);
        let parts = snowflake.decode(b);
        assert_eq!(parts.worker_id, 42);
    }
}
