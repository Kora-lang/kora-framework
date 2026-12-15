//! Security (Malformed/Fuzzed Inputs, Unterminated Strings/Comments) & Performance Tests for `kora-lexer`.

use kora_diagnostics::DiagnosticBag;
use kora_lexer::tokenize;
use kora_span::FileId;
use std::time::Instant;

#[test]
fn security_handles_unterminated_strings_nested_comments_and_null_bytes_safely() {
    let hostile_inputs = [
        "\"unterminated string without closing quote",
        "/* unterminated block comment without end",
        "let x = 'unterminated char",
        "\0\0\0\x01\x02\x7f let a = 1",
        &"(".repeat(10_000),
        &"\"hello\\".repeat(500),
    ];

    for input in hostile_inputs {
        let mut bag = DiagnosticBag::new();
        let tokens = tokenize(FileId(0), input, &mut bag);
        assert!(!tokens.is_empty(), "lexer must always produce at least EOF");
    }
}

#[test]
fn perf_tokenizes_large_module_at_high_throughput() {
    let mut src = String::with_capacity(200_000);
    for i in 0..3_000 {
        src.push_str(&format!(
            "model Record{i} {{ id: Int64 name: String amount: Float active: Bool }}\n"
        ));
    }
    let mut bag = DiagnosticBag::new();
    let t0 = Instant::now();
    let tokens = tokenize(FileId(0), &src, &mut bag);
    let elapsed_ms = t0.elapsed().as_millis();
    assert!(!bag.has_errors());
    assert!(tokens.len() > 30_000);
    assert!(
        elapsed_ms < 2000,
        "Lexer throughput regression: {elapsed_ms}ms for {} tokens",
        tokens.len()
    );
}
