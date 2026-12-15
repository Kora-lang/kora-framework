//! Compile-Time Constant Evaluation (`ConstEvaluator`) and Reflection Metadata Extraction (`ModuleReflection`).

use kora_ast::{BinaryOp, Expr, Item, Module, Stmt, TypeExpr, UnaryOp};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Value produced by compile-time constant folding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConstValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Null,
}

/// Compile-time constant evaluator for Kora `const` declarations and expressions.
#[derive(Debug, Default)]
pub struct ConstEvaluator {
    env: BTreeMap<String, ConstValue>,
}

impl ConstEvaluator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn define(&mut self, name: impl Into<String>, value: ConstValue) {
        self.env.insert(name.into(), value);
    }

    pub fn get(&self, name: &str) -> Option<&ConstValue> {
        self.env.get(name)
    }

    /// Evaluates all top-level `const` declarations in `module` in declaration order.
    pub fn evaluate_module_consts(
        &mut self,
        module: &Module,
    ) -> Result<BTreeMap<String, ConstValue>, String> {
        for item in &module.items {
            if let Item::Stmt(Stmt::Const { name, value, .. }) = item {
                let val = self.eval_expr(value)?;
                self.env.insert(name.name.clone(), val);
            }
        }
        Ok(self.env.clone())
    }

    pub fn eval_expr(&self, expr: &Expr) -> Result<ConstValue, String> {
        match expr {
            Expr::IntLit { value, .. } => Ok(ConstValue::Int(*value)),
            Expr::FloatLit { value, .. } => Ok(ConstValue::Float(*value)),
            Expr::BoolLit { value, .. } => Ok(ConstValue::Bool(*value)),
            Expr::StringLit { value, .. } => Ok(ConstValue::String(value.clone())),
            Expr::Null { .. } => Ok(ConstValue::Null),
            Expr::Ident(id) => self
                .env
                .get(&id.name)
                .cloned()
                .ok_or_else(|| format!("non-constant identifier '{}' in const expression", id.name)),
            Expr::Unary { op, expr, .. } => {
                let v = self.eval_expr(expr)?;
                match (op, v) {
                    (UnaryOp::Neg, ConstValue::Int(i)) => i
                        .checked_neg()
                        .map(ConstValue::Int)
                        .ok_or_else(|| "const integer negation overflow".to_string()),
                    (UnaryOp::Neg, ConstValue::Float(f)) => Ok(ConstValue::Float(-f)),
                    (UnaryOp::Not, ConstValue::Bool(b)) => Ok(ConstValue::Bool(!b)),
                    _ => Err("invalid unary operand in const expression".to_string()),
                }
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                let l = self.eval_expr(lhs)?;
                let r = self.eval_expr(rhs)?;
                eval_binary(*op, l, r)
            }
            _ => Err("expression is not evaluable at compile time".to_string()),
        }
    }
}

fn eval_binary(op: BinaryOp, l: ConstValue, r: ConstValue) -> Result<ConstValue, String> {
    if matches!(op, BinaryOp::Coalesce) {
        return Ok(match l {
            ConstValue::Null => r,
            other => other,
        });
    }
    match (op, l, r) {
        (BinaryOp::Add, ConstValue::Int(a), ConstValue::Int(b)) => a
            .checked_add(b)
            .map(ConstValue::Int)
            .ok_or_else(|| "const integer addition overflow".to_string()),
        (BinaryOp::Sub, ConstValue::Int(a), ConstValue::Int(b)) => a
            .checked_sub(b)
            .map(ConstValue::Int)
            .ok_or_else(|| "const integer subtraction overflow".to_string()),
        (BinaryOp::Mul, ConstValue::Int(a), ConstValue::Int(b)) => a
            .checked_mul(b)
            .map(ConstValue::Int)
            .ok_or_else(|| "const integer multiplication overflow".to_string()),
        (BinaryOp::Div, ConstValue::Int(a), ConstValue::Int(b)) => {
            if b == 0 {
                Err("const division by zero".to_string())
            } else {
                a.checked_div(b)
                    .map(ConstValue::Int)
                    .ok_or_else(|| "const integer division overflow".to_string())
            }
        }
        (BinaryOp::Mod, ConstValue::Int(a), ConstValue::Int(b)) => {
            if b == 0 {
                Err("const modulo by zero".to_string())
            } else {
                Ok(ConstValue::Int(a % b))
            }
        }
        (BinaryOp::Add, ConstValue::String(a), ConstValue::String(b)) => {
            Ok(ConstValue::String(format!("{a}{b}")))
        }
        (BinaryOp::Add, ConstValue::Float(a), ConstValue::Float(b)) => Ok(ConstValue::Float(a + b)),
        (BinaryOp::Sub, ConstValue::Float(a), ConstValue::Float(b)) => Ok(ConstValue::Float(a - b)),
        (BinaryOp::Mul, ConstValue::Float(a), ConstValue::Float(b)) => Ok(ConstValue::Float(a * b)),
        (BinaryOp::Div, ConstValue::Float(a), ConstValue::Float(b)) => {
            if b == 0.0 {
                Err("const float division by zero".to_string())
            } else {
                Ok(ConstValue::Float(a / b))
            }
        }
        (BinaryOp::Eq, a, b) => Ok(ConstValue::Bool(a == b)),
        (BinaryOp::Neq, a, b) => Ok(ConstValue::Bool(a != b)),
        (BinaryOp::Lt, ConstValue::Int(a), ConstValue::Int(b)) => Ok(ConstValue::Bool(a < b)),
        (BinaryOp::Lte, ConstValue::Int(a), ConstValue::Int(b)) => Ok(ConstValue::Bool(a <= b)),
        (BinaryOp::Gt, ConstValue::Int(a), ConstValue::Int(b)) => Ok(ConstValue::Bool(a > b)),
        (BinaryOp::Gte, ConstValue::Int(a), ConstValue::Int(b)) => Ok(ConstValue::Bool(a >= b)),
        (BinaryOp::And, ConstValue::Bool(a), ConstValue::Bool(b)) => Ok(ConstValue::Bool(a && b)),
        (BinaryOp::Or, ConstValue::Bool(a), ConstValue::Bool(b)) => Ok(ConstValue::Bool(a || b)),
        _ => Err(format!("unsupported const binary op `{}` for operand types", op.symbol())),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldReflection {
    pub name: String,
    pub ty: String,
    pub readonly: bool,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelReflection {
    pub name: String,
    pub type_params: Vec<String>,
    pub attributes: Vec<String>,
    pub fields: Vec<FieldReflection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassReflection {
    pub name: String,
    pub type_params: Vec<String>,
    pub implements: Vec<String>,
    pub attributes: Vec<String>,
    pub methods: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumReflection {
    pub name: String,
    pub type_params: Vec<String>,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceReflection {
    pub name: String,
    pub type_params: Vec<String>,
    pub methods: Vec<String>,
}

/// Complete compile-time reflection metadata extracted from a Kora AST `Module`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModuleReflection {
    pub models: Vec<ModelReflection>,
    pub classes: Vec<ClassReflection>,
    pub enums: Vec<EnumReflection>,
    pub interfaces: Vec<InterfaceReflection>,
    pub functions: Vec<String>,
}

fn format_type(t: &TypeExpr) -> String {
    match t {
        TypeExpr::Named { name, args, .. } => {
            if args.is_empty() {
                name.name.clone()
            } else {
                let inner: Vec<String> = args.iter().map(format_type).collect();
                format!("{}<{}>", name.name, inner.join(", "))
            }
        }
        TypeExpr::Function { params, ret, .. } => {
            let ps: Vec<String> = params.iter().map(format_type).collect();
            format!("({}) -> {}", ps.join(", "), format_type(ret))
        }
    }
}

/// Extracts compile-time reflection metadata for ORM, OpenAPI, DI, and Polyglot FFI generation.
pub fn extract_reflection_metadata(module: &Module) -> ModuleReflection {
    let mut meta = ModuleReflection::default();
    for item in &module.items {
        match item {
            Item::Model(m) => meta.models.push(ModelReflection {
                name: m.name.name.clone(),
                type_params: m.type_params.iter().map(|t| t.name.clone()).collect(),
                attributes: m.attributes.iter().map(|a| a.name.name.clone()).collect(),
                fields: m
                    .fields
                    .iter()
                    .map(|f| FieldReflection {
                        name: f.name.name.clone(),
                        ty: format_type(&f.ty),
                        readonly: f.is_readonly,
                        attributes: f.attributes.iter().map(|a| a.name.name.clone()).collect(),
                    })
                    .collect(),
            }),
            Item::Class(c) => meta.classes.push(ClassReflection {
                name: c.name.name.clone(),
                type_params: c.type_params.iter().map(|t| t.name.clone()).collect(),
                implements: c.implements.iter().map(|i| i.name.clone()).collect(),
                attributes: c.attributes.iter().map(|a| a.name.name.clone()).collect(),
                methods: c.methods.iter().map(|m| m.sig.name.name.clone()).collect(),
            }),
            Item::Enum(e) => meta.enums.push(EnumReflection {
                name: e.name.name.clone(),
                type_params: e.type_params.iter().map(|t| t.name.clone()).collect(),
                variants: e.variants.iter().map(|v| v.name.name.clone()).collect(),
            }),
            Item::Interface(i) => meta.interfaces.push(InterfaceReflection {
                name: i.name.name.clone(),
                type_params: i.type_params.iter().map(|t| t.name.clone()).collect(),
                methods: i.methods.iter().map(|m| m.name.name.clone()).collect(),
            }),
            Item::Fn(f) => meta.functions.push(f.sig.name.name.clone()),
            _ => {}
        }
    }
    meta
}

#[cfg(test)]
mod tests {
    use super::*;
    use kora_diagnostics::DiagnosticBag;
    use kora_parser::parse_module;
    use kora_span::FileId;

    #[test]
    fn evaluates_consts_and_extracts_reflection_metadata() {
        let src = r#"
            const BASE = 100
            const TOTAL = BASE * 2 + 50
            const GREETING = "Hello, " + "Kora"

            @table("users")
            model User {
                @id
                id: Int64
                @email
                email: String
            }

            enum Role { Admin Member }
        "#;
        let mut bag = DiagnosticBag::new();
        let module = parse_module(FileId(0), src, &mut bag);
        assert!(bag.is_empty(), "parse errors: {bag:?}");

        let mut eval = ConstEvaluator::new();
        let consts = eval.evaluate_module_consts(&module).unwrap();
        assert_eq!(consts.get("TOTAL"), Some(&ConstValue::Int(250)));
        assert_eq!(
            consts.get("GREETING"),
            Some(&ConstValue::String("Hello, Kora".to_string()))
        );

        let refl = extract_reflection_metadata(&module);
        assert_eq!(refl.models.len(), 1);
        assert_eq!(refl.models[0].name, "User");
        assert_eq!(refl.models[0].attributes, vec!["table"]);
        assert_eq!(refl.models[0].fields.len(), 2);
        assert_eq!(refl.enums[0].variants, vec!["Admin", "Member"]);
    }
}
