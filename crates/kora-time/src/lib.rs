//! Production Date, Time, Timezone, Duration, and Deterministic Clock utilities for Kora.

use chrono::{DateTime, Datelike, Duration, FixedOffset, SecondsFormat, TimeZone, Utc, Weekday};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};

/// Canonical UTC timestamp with RFC 3339 serialization and calendar arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct KoraDateTime(DateTime<Utc>);

impl KoraDateTime {
    pub fn now() -> Self {
        Self(Utc::now())
    }

    pub fn from_unix_secs(secs: i64) -> Result<Self, String> {
        DateTime::<Utc>::from_timestamp(secs, 0)
            .map(Self)
            .ok_or_else(|| format!("invalid unix timestamp seconds: {secs}"))
    }

    pub fn from_unix_millis(ms: i64) -> Result<Self, String> {
        DateTime::<Utc>::from_timestamp_millis(ms)
            .map(Self)
            .ok_or_else(|| format!("invalid unix timestamp millis: {ms}"))
    }

    pub fn parse_rfc3339(input: &str) -> Result<Self, String> {
        DateTime::parse_from_rfc3339(input)
            .map(|dt| Self(dt.with_timezone(&Utc)))
            .map_err(|e| format!("invalid RFC 3339 timestamp '{input}': {e}"))
    }

    pub fn to_rfc3339(&self) -> String {
        self.0.to_rfc3339_opts(SecondsFormat::Millis, true)
    }

    /// Formats this UTC instant at a fixed UTC offset in minutes (e.g. `+180` for `+03:00`).
    pub fn format_with_offset_minutes(&self, offset_minutes: i32) -> Result<String, String> {
        let offset = FixedOffset::east_opt(offset_minutes * 60)
            .ok_or_else(|| format!("invalid timezone offset minutes: {offset_minutes}"))?;
        Ok(self
            .0
            .with_timezone(&offset)
            .to_rfc3339_opts(SecondsFormat::Secs, false))
    }

    pub fn unix_secs(&self) -> i64 {
        self.0.timestamp()
    }

    pub fn unix_millis(&self) -> i64 {
        self.0.timestamp_millis()
    }

    pub fn add_seconds(&self, secs: i64) -> Self {
        Self(self.0 + Duration::seconds(secs))
    }

    pub fn add_minutes(&self, mins: i64) -> Self {
        Self(self.0 + Duration::minutes(mins))
    }

    pub fn add_hours(&self, hours: i64) -> Self {
        Self(self.0 + Duration::hours(hours))
    }

    pub fn add_days(&self, days: i64) -> Self {
        Self(self.0 + Duration::days(days))
    }

    pub fn diff_millis(&self, other: Self) -> i64 {
        (self.0 - other.0).num_milliseconds()
    }

    pub fn start_of_day_utc(&self) -> Self {
        let d = self.0.date_naive().and_hms_opt(0, 0, 0).unwrap();
        Self(Utc.from_utc_datetime(&d))
    }

    pub fn end_of_day_utc(&self) -> Self {
        let d = self
            .0
            .date_naive()
            .and_hms_milli_opt(23, 59, 59, 999)
            .unwrap();
        Self(Utc.from_utc_datetime(&d))
    }

    pub fn is_weekend(&self) -> bool {
        matches!(self.0.weekday(), Weekday::Sat | Weekday::Sun)
    }

    /// Adds (or subtracts when negative) `business_days` skipping Saturday and Sunday.
    pub fn add_business_days(&self, business_days: i64) -> Self {
        let step = if business_days >= 0 { 1 } else { -1 };
        let mut remaining = business_days.abs();
        let mut cursor = *self;
        while remaining > 0 {
            cursor = cursor.add_days(step);
            if !cursor.is_weekend() {
                remaining -= 1;
            }
        }
        cursor
    }

    pub fn inner(&self) -> DateTime<Utc> {
        self.0
    }
}

/// Deadline helper for SLA tracking, request timeouts, and token expiry checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deadline {
    pub expires_at: KoraDateTime,
}

impl Deadline {
    pub fn after_seconds(now: KoraDateTime, secs: i64) -> Self {
        Self {
            expires_at: now.add_seconds(secs),
        }
    }

    pub fn is_expired_at(&self, now: KoraDateTime) -> bool {
        now >= self.expires_at
    }

    pub fn remaining_millis_at(&self, now: KoraDateTime) -> i64 {
        self.expires_at.diff_millis(now).max(0)
    }
}

/// Injectable clock trait enabling deterministic time in unit and integration tests.
pub trait Clock: Send + Sync {
    fn now(&self) -> KoraDateTime;
}

#[derive(Debug, Default, Clone)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> KoraDateTime {
        KoraDateTime::now()
    }
}

#[derive(Debug, Clone)]
pub struct FixedClock {
    current: Arc<RwLock<KoraDateTime>>,
}

impl FixedClock {
    pub fn new(initial: KoraDateTime) -> Self {
        Self {
            current: Arc::new(RwLock::new(initial)),
        }
    }

    pub fn advance_seconds(&self, secs: i64) {
        let mut guard = self.current.write().unwrap();
        *guard = guard.add_seconds(secs);
    }
}

impl Clock for FixedClock {
    fn now(&self) -> KoraDateTime {
        *self.current.read().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_formats_and_converts_offsets() {
        let dt = KoraDateTime::parse_rfc3339("2026-05-15T12:30:00+02:00").unwrap();
        assert_eq!(dt.to_rfc3339(), "2026-05-15T10:30:00.000Z");
        assert_eq!(
            dt.format_with_offset_minutes(180).unwrap(),
            "2026-05-15T13:30:00+03:00"
        );
    }

    #[test]
    fn calculates_business_days_skipping_weekends() {
        // 2026-05-15 is a Friday
        let friday = KoraDateTime::parse_rfc3339("2026-05-15T09:00:00Z").unwrap();
        assert!(!friday.is_weekend());
        let next_tuesday = friday.add_business_days(2);
        assert_eq!(next_tuesday.to_rfc3339(), "2026-05-19T09:00:00.000Z");
        assert_eq!(
            friday.start_of_day_utc().to_rfc3339(),
            "2026-05-15T00:00:00.000Z"
        );
    }

    #[test]
    fn deterministic_clock_and_deadline_work() {
        let t0 = KoraDateTime::from_unix_secs(1_700_000_000).unwrap();
        let clock = FixedClock::new(t0);
        let deadline = Deadline::after_seconds(clock.now(), 60);
        assert!(!deadline.is_expired_at(clock.now()));
        assert_eq!(deadline.remaining_millis_at(clock.now()), 60_000);
        clock.advance_seconds(61);
        assert!(deadline.is_expired_at(clock.now()));
        assert_eq!(deadline.remaining_millis_at(clock.now()), 0);
    }
}
