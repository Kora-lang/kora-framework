//! Security (DoS Nesting Depth Bomb, Malformed Syntax Recovery) & Performance Tests for `kora-parser`.

use kora_diagnostics::DiagnosticBag;
use kora_parser::parse_module;
use kora_span::FileId;
use std::time::Instant;

#[test]
fn security_survives_deep_nesting_dos_bomb_without_stack_overflow() {
    let depth = 500;
    let mut bomb = String::from("fn f() { let x = ");
    for _ in 0..depth {
        bomb.push('(');
    }
    bomb.push('1');
    for _ in 0..depth {
        bomb.push(')');
    }
    bomb.push_str(" }\n");

    let mut bag = DiagnosticBag::new();
    let _module = parse_module(FileId(0), &bomb, &mut bag);
    assert!(
        bag.has_errors(),
        "Parser recursion depth guard must emit a diagnostic on deeply nested expressions"
    );
}

#[test]
fn security_recovers_cleanly_from_malformed_fuzz_inputs() {
    let malformed = [
        "model {{{ class enum fn === ;;;",
        "fn broken(a: , b: Int -> { return match { } }",
        "import { from \"\" model 12345",
        "@decorator((((",
    ];
    for src in malformed {
        let mut bag = DiagnosticBag::new();
        let _ = parse_module(FileId(0), src, &mut bag);
        assert!(bag.has_errors());
    }
}

#[test]
fn perf_parses_hundreds_of_models_and_functions_quickly() {
    let mut src = String::new();
    for i in 0..400 {
        src.push_str(&format!(
            "model Entity{i} {{ id: Int64 label: String }}\nfn calc{i}(a: Int, b: Int) -> Int {{ return a + b }}\n"
        ));
    }
    let mut bag = DiagnosticBag::new();
    let t0 = Instant::now();
    let module = parse_module(FileId(0), &src, &mut bag);
    assert!(!bag.has_errors(), "unexpected parse errors: {bag:?}");
    assert_eq!(module.items.len(), 800);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Parser latency regression: {:?}",
        t0.elapsed()
    );
}
