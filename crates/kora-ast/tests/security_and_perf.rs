//! Structural Invariants, Span Integrity, and Performance Tests for `kora-ast`.

use kora_ast::{BinaryOp, Expr, FieldDecl, Ident, Item, ModelDecl, Module, TypeExpr, Visibility};
use kora_span::{FileId, Span};
use std::time::Instant;

#[test]
fn verifies_ast_node_invariants_and_binary_op_symbols() {
    let span = Span::new(FileId(0), 0, 10);
    let expr = Expr::Binary {
        op: BinaryOp::Coalesce,
        lhs: Box::new(Expr::Null { span }),
        rhs: Box::new(Expr::IntLit { value: 42, span }),
        span,
    };
    assert_eq!(expr.span(), span);
    assert_eq!(BinaryOp::Coalesce.symbol(), "??");
    assert_eq!(BinaryOp::Pipe.symbol(), "|>");
}

#[test]
fn perf_constructs_and_clones_large_ast_module() {
    let span = Span::new(FileId(0), 0, 1);
    let t0 = Instant::now();
    let mut items = Vec::with_capacity(5_000);
    for i in 0..5_000 {
        items.push(Item::Model(ModelDecl {
            is_pub: true,
            attributes: Vec::new(),
            name: Ident::new(format!("Model{i}"), span),
            type_params: Vec::new(),
            fields: vec![FieldDecl {
                visibility: Visibility::Public,
                is_readonly: true,
                attributes: Vec::new(),
                name: Ident::new("id", span),
                ty: TypeExpr::Named {
                    name: Ident::new("Int64", span),
                    args: Vec::new(),
                    span,
                },
                span,
            }],
            span,
        }));
    }
    let module = Module {
        file_id: FileId(0),
        items,
        span,
    };
    let cloned = module.clone();
    assert_eq!(cloned.items.len(), 5_000);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "AST allocation/clone regression: {:?}",
        t0.elapsed()
    );
}
