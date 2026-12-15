//! Security, Rendering Stability, and Performance Tests for `kora-diagnostics`.

use kora_diagnostics::{Diagnostic, DiagnosticBag};
use kora_span::{SourceMap, Span};
use std::time::Instant;

#[test]
fn security_renders_malicious_control_chars_and_invalid_spans_safely() {
    let mut sm = SourceMap::new();
    let fid = sm.add_file("attack.kora", "let x = undefined\x00\x1b[31m\n");
    let mut bag = DiagnosticBag::new();
    bag.emit(
        Diagnostic::error("E2005", "`undefined` is forbidden in Kora; use `null`")
            .with_primary_label(Span::new(fid, 8, 9999), "forbidden token")
            .with_help("Replace `undefined` with `null`"),
    );

    let rendered = bag.render_all(&sm, false);
    assert!(rendered.contains("E2005"));
    assert!(rendered.contains("null"));
    assert_eq!(bag.error_count(), 1);
    assert_eq!(bag.warning_count(), 0);
}

#[test]
fn perf_emits_and_renders_thousands_of_diagnostics_quickly() {
    let mut sm = SourceMap::new();
    let fid = sm.add_file("stress.kora", "let a = 1\nlet b = 2\nlet c = 3\n");
    let mut bag = DiagnosticBag::new();

    let t0 = Instant::now();
    for i in 0..2_000 {
        bag.emit(
            Diagnostic::warning("W0001", format!("unused variable v{i}"))
                .with_primary_label(Span::new(fid, 0, 5), "here"),
        );
    }
    let output = bag.render_all(&sm, false);
    assert_eq!(bag.warning_count(), 2_000);
    assert!(!output.is_empty());
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Diagnostic rendering regression: {:?}",
        t0.elapsed()
    );
}
