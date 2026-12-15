//! Security (Clean Architecture Purity Guards E5001-E5004, Const Div-by-Zero) & Perf Tests for `kora-hir`.

use kora_diagnostics::DiagnosticBag;
use kora_hir::{
    ConstEvaluator, extract_reflection_metadata, lower_and_resolve, verify_architectural_purity,
};
use kora_parser::parse_module;
use kora_span::FileId;
use std::time::Instant;

#[test]
fn security_enforces_clean_architecture_purity_and_const_div_zero_safety() {
    // E5001: enum file must not define executable functions
    let illegal_enum = "enum Status { Active }\nfn rogue() -> Int { return 1 }\n";
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), illegal_enum, &mut bag);
    verify_architectural_purity("src/enums/status.enum.kora", &ast, &mut bag);
    assert!(
        bag.items().iter().any(|d| d.code == "E5001"),
        "expected E5001 purity error for function inside enums/"
    );

    // Const evaluation division by zero must return Err, never panic
    let div_zero = "const BAD = 100 / 0\n";
    let mut bag2 = DiagnosticBag::new();
    let ast2 = parse_module(FileId(1), div_zero, &mut bag2);
    let mut eval = ConstEvaluator::new();
    let err = eval.evaluate_module_consts(&ast2).unwrap_err();
    assert!(err.contains("division by zero"));
}

#[test]
fn perf_lowers_and_extracts_reflection_across_large_module() {
    let mut src = String::new();
    for i in 0..300 {
        src.push_str(&format!(
            "model Dto{i} {{ id: Int64 name: String }}\nfn handle{i}(x: Int) -> Int {{ return x + 1 }}\n"
        ));
    }
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), &src, &mut bag);
    let t0 = Instant::now();
    let hir = lower_and_resolve(ast, &mut bag);
    let refl = extract_reflection_metadata(&hir.ast);
    assert!(!bag.has_errors());
    assert_eq!(refl.models.len(), 300);
    assert_eq!(refl.functions.len(), 300);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "HIR lowering/reflection regression: {:?}",
        t0.elapsed()
    );
}
