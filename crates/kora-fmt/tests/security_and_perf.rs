//! Idempotency, Malformed Input Safety, and Performance Tests for `kora-fmt`.

use kora_fmt::Formatter;
use std::time::Instant;

#[test]
fn verifies_formatter_idempotency_and_malformed_input_resilience() {
    let ugly = "model User{\nid:Int64\nemail:String\n}\nfn main(){\nlet x=1\n}\n";
    let first = Formatter::format_source(ugly);
    let second = Formatter::format_source(&first);
    assert_eq!(first, second, "formatter must be strictly idempotent");

    // Hostile/unbalanced braces must never panic
    let hostile = "}}}} {{{{ \"unterminated\n\t\r\n";
    let _ = Formatter::format_source(hostile);
}

#[test]
fn perf_formats_large_source_file_under_budget() {
    let mut big = String::new();
    for i in 0..500 {
        big.push_str(&format!(
            "fn work_{i}(x: Int) -> Int {{\nlet y = x + {i}\nreturn y\n}}\n"
        ));
    }
    let t0 = Instant::now();
    let formatted = Formatter::format_source(&big);
    assert!(!formatted.is_empty());
    assert!(
        t0.elapsed().as_millis() < 1500,
        "Formatter performance regression: {:?}",
        t0.elapsed()
    );
}
