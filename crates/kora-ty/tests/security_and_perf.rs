//! Security (Single-Null Enforcement, Type Confusion Prevention) & Performance Tests for `kora-ty`.

use kora_diagnostics::DiagnosticBag;
use kora_hir::lower_and_resolve;
use kora_parser::parse_module;
use kora_span::FileId;
use kora_ty::check_module;
use std::time::Instant;

#[test]
fn security_rejects_type_mismatch_and_undefined_ambiguity() {
    let bad_src = r#"
        fn main() {
            let amount: Int = "not_a_number"
            let x = undefined
        }
    "#;
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), bad_src, &mut bag);
    let hir = lower_and_resolve(ast, &mut bag);
    let _out = check_module(&hir, &mut bag);
    assert!(
        bag.has_errors(),
        "type checker must reject string assigned to Int and forbidden `undefined`"
    );
}

#[test]
fn perf_typechecks_hundreds_of_typed_functions_quickly() {
    let mut src = String::new();
    for i in 0..250 {
        src.push_str(&format!(
            "fn compute_{i}(a: Int, b: Int) -> Int {{ let sum = a + b\n return sum * 2 }}\n"
        ));
    }
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), &src, &mut bag);
    let hir = lower_and_resolve(ast, &mut bag);

    let t0 = Instant::now();
    let out = check_module(&hir, &mut bag);
    assert!(!bag.has_errors(), "unexpected type errors: {bag:?}");
    assert_eq!(out.functions.len(), 250);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Type checker performance regression: {:?}",
        t0.elapsed()
    );
}
