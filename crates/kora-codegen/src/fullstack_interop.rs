//! Full-Stack SSR/SSG Component Renderer & Polyglot Interop Bindings Generator
//! (TypeScript `.d.ts`, C Header `.h`, Python `@dataclass`, and WebAssembly `wasm_bindgen` shim).

use kora_ast::{Item, Module, TypeExpr};
use std::collections::BTreeMap;
use std::fmt::Write;

// ============================================================================
// 1. Full-Stack SSR, SSG & Hydration Engine
// ============================================================================

/// Virtual DOM node rendered deterministically to XSS-escaped HTML5 on the server or at build time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VNode {
    Element {
        tag: String,
        attrs: BTreeMap<String, String>,
        children: Vec<VNode>,
    },
    Text(String),
}

impl VNode {
    pub fn elem(tag: impl Into<String>) -> Self {
        Self::Element {
            tag: tag.into(),
            attrs: BTreeMap::new(),
            children: Vec::new(),
        }
    }

    pub fn text(content: impl Into<String>) -> Self {
        Self::Text(content.into())
    }

    pub fn attr(mut self, k: impl Into<String>, v: impl Into<String>) -> Self {
        if let Self::Element { ref mut attrs, .. } = self {
            attrs.insert(k.into(), v.into());
        }
        self
    }

    pub fn child(mut self, node: VNode) -> Self {
        if let Self::Element {
            ref mut children, ..
        } = self
        {
            children.push(node);
        }
        self
    }

    pub fn render_html(&self) -> String {
        match self {
            Self::Text(t) => escape_html(t),
            Self::Element {
                tag,
                attrs,
                children,
            } => {
                let mut out = format!("<{tag}");
                for (k, v) in attrs {
                    let _ = write!(&mut out, " {k}=\"{}\"", escape_html(v));
                }
                if is_void_tag(tag) && children.is_empty() {
                    out.push('>');
                    return out;
                }
                out.push('>');
                for c in children {
                    out.push_str(&c.render_html());
                }
                let _ = write!(&mut out, "</{tag}>");
                out
            }
        }
    }
}

/// Renders a full HTML5 document with serialized JSON hydration payload (safe against `</script>` breakout).
pub fn render_ssr_document(
    title: &str,
    root: &VNode,
    hydration_state: &serde_json::Value,
    client_bundle_url: Option<&str>,
) -> String {
    let safe_state = serde_json::to_string(hydration_state)
        .unwrap_or_else(|_| "{}".to_string())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");
    let script_tag = client_bundle_url
        .map(|u| {
            format!(
                "<script type=\"module\" src=\"{}\"></script>",
                escape_html(u)
            )
        })
        .unwrap_or_default();
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"/><title>{}</title></head>\
         <body><div id=\"kora-root\">{}</div>\
         <script id=\"__KORA_STATE__\" type=\"application/json\">{safe_state}</script>{script_tag}</body></html>",
        escape_html(title),
        root.render_html()
    )
}

fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

// ============================================================================
// 2. Polyglot FFI & Shared-Type Bindings Generators (TS / C / Python / WASM)
// ============================================================================

/// Generates shared TypeScript `.d.ts` interfaces & union types directly from Kora models/enums.
pub fn emit_typescript_bindings(module: &Module) -> String {
    let mut out = String::from("// Auto-generated Kora TypeScript Bindings\n\n");
    for item in &module.items {
        match item {
            Item::Model(m) => {
                let _ = writeln!(out, "export interface {} {{", m.name.name);
                for f in &m.fields {
                    let _ = writeln!(out, "  {}: {};", f.name.name, map_ts_type(&f.ty));
                }
                out.push_str("}\n\n");
            }
            Item::Enum(e) => {
                let variants: Vec<String> = e
                    .variants
                    .iter()
                    .map(|v| format!("\"{}\"", v.name.name))
                    .collect();
                let _ = writeln!(
                    out,
                    "export type {} = {};\n",
                    e.name.name,
                    variants.join(" | ")
                );
            }
            _ => {}
        }
    }
    out
}

/// Generates a C99 `extern "C"` FFI header (`.h`) for C/C++ interoperability.
pub fn emit_c_header(module: &Module, include_guard: &str) -> String {
    let mut out = format!(
        "#ifndef {include_guard}\n#define {include_guard}\n#include <stdint.h>\n#include <stdbool.h>\n\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\n\n"
    );
    for item in &module.items {
        if let Item::Model(m) = item {
            let _ = writeln!(out, "typedef struct {{");
            for f in &m.fields {
                let _ = writeln!(out, "    {} {};", map_c_type(&f.ty), f.name.name);
            }
            let _ = writeln!(out, "}} Kora_{};\n", m.name.name);
        }
    }
    out.push_str("#ifdef __cplusplus\n}\n#endif\n#endif\n");
    out
}

/// Generates typed Python 3.11+ `@dataclass` & `Enum` bindings for ML/data interoperability.
pub fn emit_python_bindings(module: &Module) -> String {
    let mut out = String::from(
        "# Auto-generated Kora Python Bindings\nfrom dataclasses import dataclass\nfrom enum import Enum\nfrom typing import Optional, List\n\n",
    );
    for item in &module.items {
        match item {
            Item::Model(m) => {
                let _ = writeln!(out, "@dataclass\nclass {}:", m.name.name);
                if m.fields.is_empty() {
                    out.push_str("    pass\n\n");
                } else {
                    for f in &m.fields {
                        let _ = writeln!(out, "    {}: {}", f.name.name, map_py_type(&f.ty));
                    }
                    out.push('\n');
                }
            }
            Item::Enum(e) => {
                let _ = writeln!(out, "class {}(str, Enum):", e.name.name);
                for v in &e.variants {
                    let _ = writeln!(out, "    {} = \"{}\"", v.name.name, v.name.name);
                }
                out.push('\n');
            }
            _ => {}
        }
    }
    out
}

/// Generates a `wasm_bindgen` Rust bridge module for WebAssembly browser & edge execution.
pub fn emit_wasm_bindgen_shim(module: &Module) -> String {
    let mut out = String::from(
        "// Auto-generated Kora WebAssembly Bridge (`wasm-bindgen`)\nuse wasm_bindgen::prelude::*;\nuse serde::{Serialize, Deserialize};\n\n",
    );
    for item in &module.items {
        if let Item::Model(m) = item {
            let _ = writeln!(
                out,
                "#[wasm_bindgen(getter_with_clone)]\n#[derive(Debug, Clone, Serialize, Deserialize)]\npub struct {} {{",
                m.name.name
            );
            for f in &m.fields {
                let _ = writeln!(out, "    pub {}: {},", f.name.name, map_wasm_type(&f.ty));
            }
            out.push_str("}\n\n");
        }
    }
    out
}

fn map_ts_type(t: &TypeExpr) -> String {
    match t {
        TypeExpr::Named { name, args, .. } => match name.name.as_str() {
            "Int" | "Int8" | "Int16" | "Int32" | "Int64" | "UInt" | "UInt64" | "Float"
            | "Float32" | "Float64" => "number".into(),
            "String" | "Char" | "Decimal" => "string".into(),
            "Bool" => "boolean".into(),
            "Option" => format!(
                "{} | null",
                args.first()
                    .map(map_ts_type)
                    .unwrap_or_else(|| "unknown".into())
            ),
            "Vector" | "Array" | "List" => format!(
                "{}[]",
                args.first()
                    .map(map_ts_type)
                    .unwrap_or_else(|| "unknown".into())
            ),
            other => other.to_string(),
        },
        TypeExpr::Function { .. } => "Function".into(),
    }
}

fn map_c_type(t: &TypeExpr) -> &'static str {
    match t {
        TypeExpr::Named { name, .. } => match name.name.as_str() {
            "Int" | "Int64" => "int64_t",
            "Int32" => "int32_t",
            "UInt64" | "UInt" => "uint64_t",
            "Float" | "Float64" => "double",
            "Float32" => "float",
            "Bool" => "bool",
            "String" => "const char*",
            _ => "void*",
        },
        TypeExpr::Function { .. } => "void*",
    }
}

fn map_py_type(t: &TypeExpr) -> String {
    match t {
        TypeExpr::Named { name, args, .. } => match name.name.as_str() {
            "Int" | "Int8" | "Int16" | "Int32" | "Int64" | "UInt" | "UInt64" => "int".into(),
            "Float" | "Float32" | "Float64" => "float".into(),
            "String" | "Char" | "Decimal" => "str".into(),
            "Bool" => "bool".into(),
            "Option" => format!(
                "Optional[{}]",
                args.first()
                    .map(map_py_type)
                    .unwrap_or_else(|| "object".into())
            ),
            "Vector" | "Array" | "List" => format!(
                "List[{}]",
                args.first()
                    .map(map_py_type)
                    .unwrap_or_else(|| "object".into())
            ),
            other => other.to_string(),
        },
        TypeExpr::Function { .. } => "object".into(),
    }
}

fn map_wasm_type(t: &TypeExpr) -> String {
    match t {
        TypeExpr::Named { name, .. } => match name.name.as_str() {
            "Int" | "Int64" => "i64".into(),
            "Int32" => "i32".into(),
            "Float" | "Float64" => "f64".into(),
            "Bool" => "bool".into(),
            "String" => "String".into(),
            other => other.to_string(),
        },
        TypeExpr::Function { .. } => "String".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kora_diagnostics::DiagnosticBag;
    use kora_parser::parse_module;
    use kora_span::FileId;

    #[test]
    fn renders_xss_safe_ssr_document_and_polyglot_bindings() {
        let root = VNode::elem("main")
            .attr("class", "app")
            .child(VNode::elem("h1").child(VNode::text("Hello <script>")));
        let html = render_ssr_document(
            "Kora App",
            &root,
            &serde_json::json!({ "user": "</script><img src=x>" }),
            Some("/app.js"),
        );
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("</script><img"));
        assert!(html.contains("__KORA_STATE__"));

        let src = "model User { id: Int64 email: String active: Bool }\nenum Tier { Free Pro }\n";
        let mut bag = DiagnosticBag::new();
        let module = parse_module(FileId(0), src, &mut bag);

        let ts = emit_typescript_bindings(&module);
        assert!(ts.contains("export interface User"));
        assert!(ts.contains("email: string;"));
        assert!(ts.contains("export type Tier = \"Free\" | \"Pro\";"));

        let c_hdr = emit_c_header(&module, "KORA_USERS_H");
        assert!(c_hdr.contains("int64_t id;"));
        assert!(c_hdr.contains("const char* email;"));

        let py = emit_python_bindings(&module);
        assert!(py.contains("@dataclass\nclass User:"));
        assert!(py.contains("active: bool"));

        let wasm = emit_wasm_bindgen_shim(&module);
        assert!(wasm.contains("#[wasm_bindgen(getter_with_clone)]"));
    }
}
