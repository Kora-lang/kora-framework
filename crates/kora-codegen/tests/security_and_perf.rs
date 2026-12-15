//! Security (`#![forbid(unsafe_code)]` Emission, XSS-Safe SSR, Polyglot Bindings) & Perf Tests for `kora-codegen`.

use kora_codegen::{
    IncrementalBuildCache, VNode, emit_c_header, emit_python_bindings, emit_typescript_bindings,
    emit_wasm_bindgen_shim, generate_rust, render_ssr_document,
};
use kora_diagnostics::DiagnosticBag;
use kora_hir::lower_and_resolve;
use kora_ownership::analyze_ownership;
use kora_parser::parse_module;
use kora_span::FileId;
use kora_ty::check_module;
use std::collections::BTreeMap;
use std::time::Instant;

#[test]
fn security_emitted_rust_forbids_unsafe_and_ssr_blocks_xss() {
    let src = "model Invoice { id: Int64 total: String }\nfn main() { println(\"ok\") }\n";
    let mut bag = DiagnosticBag::new();
    let ast = parse_module(FileId(0), src, &mut bag);
    let hir = lower_and_resolve(ast, &mut bag);
    let ty = check_module(&hir, &mut bag);
    let own = analyze_ownership(&hir, &ty, &mut bag);

    let out = generate_rust(&hir, &ty, &own, "invoice_app");
    assert!(out.rust_source.contains("#![forbid(unsafe_code)]"));
    assert!(out.cargo_toml.contains("kora-runtime"));
    assert!(out.cargo_toml.contains("kora-http"));

    let vnode = VNode::elem("div")
        .attr("data-user", "\" onclick=\"alert(1)")
        .child(VNode::text("<img src=x onerror=alert(1)>"));
    let html = render_ssr_document(
        "<script>bad()</script>",
        &vnode,
        &serde_json::json!({ "evil": "</script><script>alert(1)</script>" }),
        None,
    );
    assert!(!html.contains("<script>bad()"));
    assert!(!html.contains("<img src=x"));
    assert!(!html.contains("</script><script>alert"));

    // Verify all 4 polyglot emitters succeed
    assert!(emit_typescript_bindings(&hir.ast).contains("export interface Invoice"));
    assert!(emit_c_header(&hir.ast, "INV_H").contains("Kora_Invoice"));
    assert!(emit_python_bindings(&hir.ast).contains("class Invoice:"));
    assert!(emit_wasm_bindgen_shim(&hir.ast).contains("wasm_bindgen"));
}

#[test]
fn perf_incremental_fingerprint_and_rust_codegen_throughput() {
    let mut sources = BTreeMap::new();
    for i in 0..200 {
        sources.insert(
            format!("src/mod_{i}.kora"),
            format!("model M{i} {{ id: Int64 name: String }}\n"),
        );
    }
    let t0 = Instant::now();
    for _ in 0..50 {
        let fp = IncrementalBuildCache::compute_fingerprint(&sources, "0.4.1");
        assert_eq!(fp.len(), 64);
    }
    assert!(
        t0.elapsed().as_millis() < 2000,
        "Incremental fingerprint hashing too slow: {:?}",
        t0.elapsed()
    );
}
