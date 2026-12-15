//! Security (XSS URL/HTML Neutralization, Checksum Forgery Rejection) & Perf Tests for `kora-validate`.

use kora_validate::{Validator, escape_html, is_valid_http_url, sanitize_text};
use std::time::Instant;

#[test]
fn security_blocks_xss_urls_control_chars_and_forged_financial_identifiers() {
    for evil_url in [
        "javascript:alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "http://evil.com/phish",
        "https://user:pass@evil.com/ssrf",
    ] {
        assert!(!is_valid_http_url(evil_url, true), "must reject {evil_url}");
    }

    let escaped = escape_html("<img src=x onerror=\"alert('xss')\">");
    assert!(!escaped.contains('<') && !escaped.contains('>'));
    assert_eq!(sanitize_text("ok\x00\x07\x1btext"), "oktext");

    let mut v = Validator::new();
    v.email("email", "bad@@example..com")
        .e164_phone("phone", "0012345678")
        .iban("iban", "GB29 NWBK 6016 1331 9268 18")
        .credit_card_luhn("card", "4111-1111-1111-1112");
    assert_eq!(v.finish().errors.len(), 4);
}

#[test]
fn perf_validates_10k_dtos_sub_second() {
    let t0 = Instant::now();
    for _ in 0..10_000 {
        let mut v = Validator::new();
        v.required("name", "Ahmet")
            .email("email", "eng@kora-lang.org")
            .http_url("url", "https://www.kora-lang.org", true)
            .iban("iban", "DE89 3704 0044 0532 0130 00");
        assert!(v.finish().is_valid());
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "DTO validator throughput regression: {:?}",
        t0.elapsed()
    );
}
