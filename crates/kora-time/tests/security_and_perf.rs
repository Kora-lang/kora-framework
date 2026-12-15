//! Edge-Case Validation (Malformed RFC3339, Invalid Offsets, Weekend Math) & Perf Tests for `kora-time`.

use kora_time::{Clock, Deadline, FixedClock, KoraDateTime};
use std::time::Instant;

#[test]
fn rejects_malformed_timestamps_and_invalid_timezone_offsets() {
    assert!(KoraDateTime::parse_rfc3339("not-a-date").is_err());
    assert!(KoraDateTime::parse_rfc3339("2026-13-45T99:99:99Z").is_err());

    let dt = KoraDateTime::parse_rfc3339("2026-06-01T00:00:00Z").unwrap();
    // Offset > +24h must fail safely
    assert!(dt.format_with_offset_minutes(2000).is_err());

    // Negative business day subtraction skips weekends
    let monday = KoraDateTime::parse_rfc3339("2026-05-18T10:00:00Z").unwrap();
    let prev_friday = monday.add_business_days(-1);
    assert_eq!(prev_friday.to_rfc3339(), "2026-05-15T10:00:00.000Z");

    let clock = FixedClock::new(dt);
    let dl = Deadline::after_seconds(clock.now(), 10);
    clock.advance_seconds(10);
    assert!(dl.is_expired_at(clock.now()));
}

#[test]
fn perf_parses_and_formats_20k_rfc3339_timestamps_fast() {
    let t0 = Instant::now();
    for i in 0..20_000i64 {
        let dt = KoraDateTime::from_unix_secs(1_700_000_000 + i).unwrap();
        let s = dt.to_rfc3339();
        let parsed = KoraDateTime::parse_rfc3339(&s).unwrap();
        assert_eq!(parsed, dt);
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Time parse/format regression: {:?}",
        t0.elapsed()
    );
}
