//! Security (Circular DI Cycle Detection E5003, Async Escape Arc Promotion) & Perf Tests for `kora-ownership`.

use kora_diagnostics::DiagnosticBag;
use kora_hir::lower_and_resolve;
use kora_ownership::{PassMode, analyze_ownership};
use kora_parser::parse_module;
use kora_span::FileId;
use kora_ty::check_module;
use std::time::Instant;

#[test]
fn security_detects_circular_class_dependency_cycles_and_promotes_escaping_closures() {
    let cyclic = r#"
class ServiceA {
    b: ServiceB
    init(b: ServiceB) { this.b = b }
}
class ServiceB {
    a: ServiceA
    init(a: ServiceA) { this.a = a }
}
let handler = () => { return 1 }
"#;
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), cyclic, &mut bag);
    let hir = lower_and_resolve(ast, &mut bag);
    let ty = check_module(&hir, &mut bag);
    let plan = analyze_ownership(&hir, &ty, &mut bag);

    assert!(
        bag.items().iter().any(|d| d.code == "E5003"),
        "ownership analyzer must flag circular class DI graph with E5003"
    );
    assert_eq!(
        plan.bindings.get("handler").map(|b| b.mode),
        Some(PassMode::ArcPromoted)
    );
}

#[test]
fn perf_analyzes_ownership_of_acyclic_service_graph() {
    let mut src = String::from("class BaseRepo {}\n");
    for i in 0..100 {
        src.push_str(&format!(
            "class Svc{i} {{\n    repo: BaseRepo\n    init(repo: BaseRepo) {{ this.repo = repo }}\n}}\n"
        ));
    }
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), &src, &mut bag);
    let hir = lower_and_resolve(ast, &mut bag);
    let ty = check_module(&hir, &mut bag);

    let t0 = Instant::now();
    let _plan = analyze_ownership(&hir, &ty, &mut bag);
    assert!(!bag.has_errors(), "unexpected errors: {bag:?}");
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Ownership analysis latency regression: {:?}",
        t0.elapsed()
    );
}
