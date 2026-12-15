//! Kora Native Reactive Web UI Compiler (`*.view.kora`, `*.page.kora`, `*.component.kora`, `*.layout.kora`).
//!
//! Compiles ultra-simple declarative Kora UI files into:
//! 1. XSS-safe Server-Side Rendered (SSR) HTML5 documents (strict CSP `script-src 'self'`).
//! 2. Scoped CSS stylesheets isolated per view.
//! 3. Fine-grained reactive DOM bindings (`{{var}}`, `@bind`, `@click`, `@input`, `@if`, `@for`)
//!    driven by `/kora-ui/runtime.js` plus optional Server-Sent Events (`/kora-ui/live/:view`).
//! 4. Clean Architecture & Clean Code validation (`E5005` — forbids direct SQL/DB logic inside UI files).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;
use std::path::Path;

/// Kind of Kora Web UI declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewKind {
    View,
    Page,
    Component,
    Layout,
}

impl ViewKind {
    pub fn keyword(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Page => "page",
            Self::Component => "component",
            Self::Layout => "layout",
        }
    }
}

/// A reactive `state` variable declared inside a Kora UI block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateField {
    pub name: String,
    pub ty: String,
    pub initial_raw: String,
    pub initial_value: Value,
    pub is_live: bool,
}

/// A single reactive statement inside a `fn` action block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionOp {
    pub target: String,
    pub expr: String,
}

/// A reactive UI action (`fn increment() { count = count + 1 }`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewAction {
    pub name: String,
    pub params: Vec<String>,
    pub raw_body: Vec<String>,
    pub ops: Vec<ActionOp>,
}

/// Structured SEO, GEO (Geographic / i18n), and LLM Discovery metadata for a Kora web page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSeoGeoMeta {
    pub canonical_url: Option<String>,
    pub og_image: Option<String>,
    pub og_type: Option<String>,
    pub robots: Option<String>,
    pub keywords: Option<String>,
    pub geo_region: Option<String>,
    pub geo_placename: Option<String>,
    pub geo_position: Option<String>,
    pub hreflang: Option<String>,
    pub llm_summary: Option<String>,
    pub schema_type: Option<String>,
    pub changefreq: Option<String>,
    pub priority: Option<String>,
}

/// Live request-time Geographic & Locale context extracted from Edge/CDN headers
/// (`CF-IPCountry`, `X-Geo-Region`, `Accept-Language`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestGeoContext {
    pub country: String,
    pub region: String,
    pub lang: String,
    pub host_origin: String,
}

/// A parsed Kora Web UI declaration (`*.view.kora`, `*.page.kora`, `*.component.kora`, `*.layout.kora`,
/// OR standalone pure `.html` templates paired by convention with optional `.kora` + `.css`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedWebView {
    pub kind: ViewKind,
    pub name: String,
    pub route: Option<String>,
    pub route_params: Vec<String>,
    pub title: Option<String>,
    pub layout: Option<String>,
    pub description: Option<String>,
    pub template_path: Option<String>,
    pub style_path: Option<String>,
    pub seo: PageSeoGeoMeta,
    pub states: Vec<StateField>,
    pub actions: Vec<ViewAction>,
    pub style: String,
    pub render_template: String,
    pub header_comments: Vec<String>,
}

/// Diagnostic produced when validating a Kora Web UI file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewDiagnostic {
    pub code: String,
    pub message: String,
    pub line: usize,
}

/// Compiled output ready to be served by `kora-http` or written for static SSG deployment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledWebView {
    pub slug: String,
    pub name: String,
    pub route: String,
    pub title: String,
    pub html: String,
    pub initial_state: Value,
}

/// Returns `true` if the path uses one of Kora's official Web UI suffixes (`.kora`/`.kr` or `.html`).
pub fn is_web_view_path(path: &Path) -> bool {
    let lower = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    [
        ".view.kora",
        ".view.kr",
        ".page.kora",
        ".page.kr",
        ".component.kora",
        ".component.kr",
        ".layout.kora",
        ".layout.kr",
        ".ui.kora",
        ".ui.kr",
    ]
    .iter()
    .any(|suffix| lower.ends_with(suffix))
}

/// Returns `true` if the path is a pure HTML template file for Kora Web UI
/// (`.html`, `.page.html`, `.view.html`, `.component.html`, `.layout.html`).
pub fn is_web_html_template(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("html"))
}

/// Parses a standalone pure HTML file (zero `.kora` boilerplate required!) into a `ParsedWebView`.
/// Automatically extracts `<title>`, `<meta name="description">`, `<meta name="kora-layout">`,
/// `<meta name="geo.region">`, `<meta name="llm-summary">`, and `<body>` content if full HTML.
pub fn parse_standalone_html_view(
    file_path: &Path,
    html_source: &str,
    default_kind: ViewKind,
    default_layout: Option<String>,
) -> ParsedWebView {
    let stem = file_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("page")
        .to_string();
    let clean_stem = strip_ui_suffix(&stem);
    let pascal_name = stem_to_pascal(&clean_stem);

    let title = extract_html_tag_inner(html_source, "title");
    let description = extract_html_meta_content(html_source, "description");
    let layout = extract_html_meta_content(html_source, "kora-layout").or(default_layout);
    let explicit_route = extract_html_meta_content(html_source, "kora-route");

    let seo = PageSeoGeoMeta {
        canonical_url: extract_html_link_href(html_source, "canonical"),
        og_image: extract_html_meta_content(html_source, "og:image"),
        og_type: extract_html_meta_content(html_source, "og:type"),
        robots: extract_html_meta_content(html_source, "robots"),
        keywords: extract_html_meta_content(html_source, "keywords"),
        geo_region: extract_html_meta_content(html_source, "geo.region"),
        geo_placename: extract_html_meta_content(html_source, "geo.placename"),
        geo_position: extract_html_meta_content(html_source, "geo.position"),
        hreflang: extract_html_meta_content(html_source, "kora-hreflang"),
        llm_summary: extract_html_meta_content(html_source, "llm-summary"),
        schema_type: extract_html_meta_content(html_source, "schema-type"),
        changefreq: extract_html_meta_content(html_source, "sitemap-changefreq"),
        priority: extract_html_meta_content(html_source, "sitemap-priority"),
    };

    // If a full HTML doc was provided, extract <body>...</body> cleanly; otherwise use fragment directly
    let body = extract_html_tag_inner(html_source, "body")
        .unwrap_or_else(|| html_source.trim().to_string());
    let route_params = explicit_route
        .as_deref()
        .map(extract_route_params)
        .unwrap_or_default();

    ParsedWebView {
        kind: default_kind,
        name: pascal_name,
        route: explicit_route,
        route_params,
        title,
        layout,
        description,
        template_path: None,
        style_path: None,
        seo,
        states: Vec::new(),
        actions: Vec::new(),
        style: String::new(),
        render_template: body,
        header_comments: Vec::new(),
    }
}

/// Parses a Kora Web UI file (`view`, `page`, `component`, or `layout`) into a structured AST.
pub fn parse_web_view(source: &str) -> Result<ParsedWebView, ViewDiagnostic> {
    let lines: Vec<&str> = source.lines().collect();
    let mut header_comments = Vec::new();
    let mut route: Option<String> = None;
    let mut title: Option<String> = None;
    let mut layout: Option<String> = None;
    let mut description: Option<String> = None;
    let mut template_path: Option<String> = None;
    let mut style_path: Option<String> = None;
    let mut seo = PageSeoGeoMeta::default();

    let mut idx = 0usize;
    let mut decl_kind: Option<ViewKind> = None;
    let mut decl_name = String::new();

    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        if trimmed.is_empty() {
            idx += 1;
            continue;
        }
        if trimmed.starts_with("//") {
            if decl_kind.is_none() && route.is_none() && title.is_none() && layout.is_none() {
                header_comments.push(trimmed.to_string());
            }
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@route") {
            route = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@title") {
            title = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@layout") {
            layout = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@description") {
            description = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@template") {
            template_path = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@style") {
            style_path = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@canonical") {
            seo.canonical_url = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@image") {
            seo.og_image = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@robots") {
            seo.robots = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@keywords") {
            seo.keywords = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@geo") {
            seo.geo_region = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@geoPlace") {
            seo.geo_placename = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@hreflang") {
            seo.hreflang = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@llm") {
            seo.llm_summary = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@schema") {
            seo.schema_type = Some(val);
            idx += 1;
            continue;
        }
        if let Some(val) = parse_annotation(trimmed, "@sitemap") {
            let parts: Vec<&str> = val.split(',').map(str::trim).collect();
            if let Some(freq) = parts.first()
                && !freq.is_empty()
            {
                seo.changefreq = Some((*freq).to_string());
            }
            if let Some(prio) = parts.get(1)
                && !prio.is_empty()
            {
                seo.priority = Some((*prio).to_string());
            }
            idx += 1;
            continue;
        }

        if let Some((kind, name)) = parse_view_header(trimmed) {
            decl_kind = Some(kind);
            decl_name = name;
            idx += 1;
            break;
        }

        return Err(ViewDiagnostic {
            code: "E6001".to_string(),
            message: format!(
                "Expected `@route(...)`, `@title(...)`, `@layout(...)`, or `view/page/component/layout <Name> {{`, found `{trimmed}`"
            ),
            line: idx + 1,
        });
    }

    let kind = decl_kind.ok_or_else(|| ViewDiagnostic {
        code: "E6001".to_string(),
        message: "Missing `view`, `page`, `component`, or `layout` declaration block.".to_string(),
        line: 1,
    })?;

    // Collect body lines until the matching closing `}` of the top-level view block
    let mut states = Vec::new();
    let mut actions = Vec::new();
    let mut style = String::new();
    let mut render_template = String::new();
    let mut closed = false;

    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            idx += 1;
            continue;
        }
        if trimmed == "}" {
            closed = true;
            break;
        }

        if trimmed.starts_with("live state ") || trimmed.starts_with("state ") {
            let field = parse_state_line(trimmed, idx + 1)?;
            states.push(field);
            idx += 1;
            continue;
        }

        if trimmed.starts_with("fn ") {
            let (action, next_idx) = parse_fn_block(&lines, idx)?;
            actions.push(action);
            idx = next_idx;
            continue;
        }

        if trimmed.starts_with("style") && trimmed.ends_with('{') {
            let (block, next_idx) = extract_brace_block(&lines, idx, false)?;
            if !style.is_empty() {
                style.push('\n');
            }
            style.push_str(block.trim());
            idx = next_idx;
            continue;
        }

        if trimmed.starts_with("render") && trimmed.ends_with('{') {
            let (block, next_idx) = extract_brace_block(&lines, idx, true)?;
            render_template = block;
            idx = next_idx;
            continue;
        }

        return Err(ViewDiagnostic {
            code: "E6002".to_string(),
            message: format!(
                "Unexpected item inside `{} {}`: `{trimmed}`. Allowed sections: `state`, `live state`, `fn`, `style`, `render`.",
                kind.keyword(),
                decl_name
            ),
            line: idx + 1,
        });
    }

    if !closed {
        return Err(ViewDiagnostic {
            code: "E6003".to_string(),
            message: format!(
                "Unclosed `{}` block for `{decl_name}` (missing closing `}}`).",
                kind.keyword()
            ),
            line: lines.len().max(1),
        });
    }

    let route_params = route
        .as_deref()
        .map(extract_route_params)
        .unwrap_or_default();

    Ok(ParsedWebView {
        kind,
        name: decl_name,
        route,
        route_params,
        title,
        layout,
        description,
        template_path,
        style_path,
        seo,
        states,
        actions,
        style,
        render_template,
        header_comments,
    })
}

/// Extracts dynamic parameter names (`:id`, `*slug`, `[id]`, `[...slug]`) from a route string.
pub fn extract_route_params(route: &str) -> Vec<String> {
    let mut params = Vec::new();
    for seg in route.split('/') {
        let s = seg.trim();
        if let Some(p) = s.strip_prefix(':') {
            if !p.is_empty() {
                params.push(p.to_string());
            }
        } else if let Some(p) = s.strip_prefix('*') {
            if !p.is_empty() {
                params.push(p.to_string());
            }
        } else if let Some(inner) = s.strip_prefix("[...").and_then(|x| x.strip_suffix(']')) {
            if !inner.is_empty() {
                params.push(inner.to_string());
            }
        } else if let Some(inner) = s.strip_prefix('[').and_then(|x| x.strip_suffix(']'))
            && !inner.is_empty()
        {
            params.push(inner.to_string());
        }
    }
    params
}

/// Normalizes Next.js / SvelteKit bracket route notation (`/users/[id]`, `/docs/[...path]`)
/// into Axum route syntax (`/users/:id`, `/docs/*path`).
pub fn normalize_route_pattern(route: &str) -> String {
    let mut out_segs = Vec::new();
    for seg in route.split('/') {
        let s = seg.trim();
        if s.is_empty() {
            continue;
        }
        if let Some(inner) = s.strip_prefix("[...").and_then(|x| x.strip_suffix(']')) {
            out_segs.push(format!("*{inner}"));
        } else if let Some(inner) = s.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            out_segs.push(format!(":{inner}"));
        } else {
            out_segs.push(s.to_string());
        }
    }
    if out_segs.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", out_segs.join("/"))
    }
}

/// Infers an automatic file-system route and dynamic parameter list from a file path:
/// - `pages/index.page.kora` -> `("/", [])`
/// - `pages/users/index.page.kora` -> `("/users", [])`
/// - `pages/users/[id].page.kora` -> `("/users/:id", ["id"])`
/// - `pages/blog/[category]/[slug].page.kora` -> `("/blog/:category/:slug", ["category", "slug"])`
/// - `pages/docs/[...path].page.kora` -> `("/docs/*path", ["path"])`
pub fn infer_route_from_file_path(root: &Path, file: &Path) -> (String, Vec<String>) {
    let rel = file.strip_prefix(root).unwrap_or(file);
    let mut parts: Vec<String> = rel
        .components()
        .filter_map(|c| c.as_os_str().to_str().map(String::from))
        .collect();

    if let Some(first) = parts.first()
        && (first == "pages" || first == "views")
    {
        parts.remove(0);
    }

    if let Some(last) = parts.last_mut() {
        *last = strip_ui_suffix(last);
    }

    if parts.last().map(String::as_str) == Some("index") {
        parts.pop();
    }

    let mut route_segs = Vec::new();
    let mut params = Vec::new();
    for seg in parts {
        if let Some(inner) = seg.strip_prefix("[...").and_then(|x| x.strip_suffix(']')) {
            if !inner.is_empty() {
                params.push(inner.to_string());
                route_segs.push(format!("*{inner}"));
            }
        } else if let Some(inner) = seg.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            if !inner.is_empty() {
                params.push(inner.to_string());
                route_segs.push(format!(":{inner}"));
            }
        } else if !seg.is_empty() {
            route_segs.push(seg.replace('_', "-"));
        }
    }

    let route = if route_segs.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", route_segs.join("/"))
    };
    (route, params)
}

/// Validates Clean Architecture & Clean Code invariants on a parsed Kora Web UI file.
///
/// Rules enforced:
/// - `E5005`: UI files (`view`, `page`, `component`, `layout`) must NOT contain direct SQL queries
///   or direct `Database` / ORM instantiation (separation of concerns: call services/API actions).
/// - `E6004`: Duplicate `state` or `fn` names are rejected.
/// - `E6005`: `@bind="var"` and `@click="action"` must reference declared `state` / `fn` symbols.
/// - `E6006`: Raw `<script>` tags inside `render { ... }` are forbidden (strict CSP & XSS safety).
pub fn validate_web_view(view: &ParsedWebView, raw_source: &str) -> Vec<ViewDiagnostic> {
    let mut diags = Vec::new();

    // E5005: Clean Architecture UI boundary guard (no direct DB/SQL inside state/fn code)
    let forbidden_db_markers = [
        "SELECT ",
        "INSERT INTO ",
        "UPDATE ",
        "DELETE FROM ",
        "DROP TABLE ",
        "Database(",
        "Database::",
        "SqlitePool",
        "PgPool",
        "MySqlPool",
    ];
    for st in &view.states {
        if forbidden_db_markers
            .iter()
            .any(|m| st.initial_raw.contains(m) || st.ty.contains(m))
        {
            diags.push(ViewDiagnostic {
                code: "E5005".to_string(),
                message: format!(
                    "Clean Architecture violation in `{} {}` (state `{}`): UI files must not access databases or raw SQL directly. Move persistence to `repositories/` and call via `services/`.",
                    view.kind.keyword(),
                    view.name,
                    st.name
                ),
                line: 1,
            });
        }
    }
    for act in &view.actions {
        for stmt in &act.raw_body {
            if forbidden_db_markers.iter().any(|m| stmt.contains(m)) {
                diags.push(ViewDiagnostic {
                    code: "E5005".to_string(),
                    message: format!(
                        "Clean Architecture violation in `{} {}` (action `fn {}`): UI files must not access databases or raw SQL directly. Move persistence to `repositories/` and call via `services/`.",
                        view.kind.keyword(),
                        view.name,
                        act.name
                    ),
                    line: 1,
                });
            }
        }
    }
    let _ = raw_source;

    // E6004: Duplicate state / action names
    let mut state_names = HashSet::new();
    for st in &view.states {
        if !state_names.insert(st.name.as_str()) {
            diags.push(ViewDiagnostic {
                code: "E6004".to_string(),
                message: format!("Duplicate reactive state variable `{}`.", st.name),
                line: 1,
            });
        }
    }

    let mut action_names = HashSet::new();
    for act in &view.actions {
        if !action_names.insert(act.name.as_str()) {
            diags.push(ViewDiagnostic {
                code: "E6004".to_string(),
                message: format!("Duplicate action function `{}`.", act.name),
                line: 1,
            });
        }
    }

    // E6006: Forbid inline <script> inside render { ... } (strict CSP script-src 'self')
    let lower_render = view.render_template.to_ascii_lowercase();
    if lower_render.contains("<script") {
        diags.push(ViewDiagnostic {
            code: "E6006".to_string(),
            message: "Inline `<script>` tags are forbidden inside `render { ... }`. Use Kora `state` variables and `fn` actions for strict CSP & XSS safety.".to_string(),
            line: 1,
        });
    }

    // E6005: Check @bind="var" and @click="action" targets exist
    for target in extract_attr_values(&view.render_template, "@bind") {
        if !state_names.contains(target.as_str()) {
            diags.push(ViewDiagnostic {
                code: "E6005".to_string(),
                message: format!(
                    "`@bind=\"{target}\"` references undeclared state variable `{target}`. Declare `state {target}: String = \"\"`."
                ),
                line: 1,
            });
        }
    }

    for target in extract_attr_values(&view.render_template, "@click") {
        let fn_name = target.split('(').next().unwrap_or(&target).trim();
        if !action_names.contains(fn_name) {
            diags.push(ViewDiagnostic {
                code: "E6005".to_string(),
                message: format!(
                    "`@click=\"{target}\"` references undeclared action `fn {fn_name}()`."
                ),
                line: 1,
            });
        }
    }

    diags
}

/// Official Clean Code formatter for Kora Web UI files.
///
/// Enforces canonical Clean Code layout:
/// 1. Leading file comments
/// 2. Annotations in deterministic order: `@route`, `@title`, `@layout`, `@description`
/// 3. `view|page|component|layout <Name> {`
/// 4. Reactive `state` declarations (4-space indent)
/// 5. Action `fn` blocks (4-space indent, single blank line between blocks)
/// 6. Scoped `style { ... }` block
/// 7. `render { ... }` block with clean normalized indentation
/// 8. Exactly one trailing newline at EOF
pub fn format_web_view(source: &str) -> Result<String, ViewDiagnostic> {
    let view = parse_web_view(source)?;
    let mut out = String::new();

    for c in &view.header_comments {
        let _ = writeln!(out, "{c}");
    }
    if let Some(ref r) = view.route {
        let _ = writeln!(out, "@route(\"{}\")", escape_string_lit(r));
    }
    if let Some(ref t) = view.title {
        let _ = writeln!(out, "@title(\"{}\")", escape_string_lit(t));
    }
    if let Some(ref l) = view.layout {
        let _ = writeln!(out, "@layout(\"{}\")", escape_string_lit(l));
    }
    if let Some(ref d) = view.description {
        let _ = writeln!(out, "@description(\"{}\")", escape_string_lit(d));
    }
    if let Some(ref tp) = view.template_path {
        let _ = writeln!(out, "@template(\"{}\")", escape_string_lit(tp));
    }
    if let Some(ref sp) = view.style_path {
        let _ = writeln!(out, "@style(\"{}\")", escape_string_lit(sp));
    }
    if let Some(ref c) = view.seo.canonical_url {
        let _ = writeln!(out, "@canonical(\"{}\")", escape_string_lit(c));
    }
    if let Some(ref img) = view.seo.og_image {
        let _ = writeln!(out, "@image(\"{}\")", escape_string_lit(img));
    }
    if let Some(ref r) = view.seo.robots {
        let _ = writeln!(out, "@robots(\"{}\")", escape_string_lit(r));
    }
    if let Some(ref kw) = view.seo.keywords {
        let _ = writeln!(out, "@keywords(\"{}\")", escape_string_lit(kw));
    }
    if let Some(ref g) = view.seo.geo_region {
        let _ = writeln!(out, "@geo(\"{}\")", escape_string_lit(g));
    }
    if let Some(ref gp) = view.seo.geo_placename {
        let _ = writeln!(out, "@geoPlace(\"{}\")", escape_string_lit(gp));
    }
    if let Some(ref hl) = view.seo.hreflang {
        let _ = writeln!(out, "@hreflang(\"{}\")", escape_string_lit(hl));
    }
    if let Some(ref l) = view.seo.llm_summary {
        let _ = writeln!(out, "@llm(\"{}\")", escape_string_lit(l));
    }
    if let Some(ref sc) = view.seo.schema_type {
        let _ = writeln!(out, "@schema(\"{}\")", escape_string_lit(sc));
    }
    if view.seo.changefreq.is_some() || view.seo.priority.is_some() {
        let cf = view.seo.changefreq.as_deref().unwrap_or("weekly");
        let pr = view.seo.priority.as_deref().unwrap_or("0.8");
        let _ = writeln!(out, "@sitemap(\"{cf}, {pr}\")");
    }

    let _ = writeln!(out, "{} {} {{", view.kind.keyword(), view.name);

    let mut need_section_gap = false;

    if !view.states.is_empty() {
        for st in &view.states {
            let prefix = if st.is_live { "live state" } else { "state" };
            let _ = writeln!(
                out,
                "    {prefix} {}: {} = {}",
                st.name, st.ty, st.initial_raw
            );
        }
        need_section_gap = true;
    }

    if !view.actions.is_empty() {
        if need_section_gap {
            out.push('\n');
        }
        for (i, act) in view.actions.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let _ = writeln!(out, "    fn {}({}) {{", act.name, act.params.join(", "));
            for stmt in &act.raw_body {
                let _ = writeln!(out, "        {}", stmt.trim());
            }
            out.push_str("    }\n");
        }
        need_section_gap = true;
    }

    if !view.style.trim().is_empty() {
        if need_section_gap {
            out.push('\n');
        }
        out.push_str("    style {\n");
        for line in view.style.lines() {
            let t = line.trim();
            if !t.is_empty() {
                let _ = writeln!(out, "        {t}");
            }
        }
        out.push_str("    }\n");
        need_section_gap = true;
    }

    if !view.render_template.trim().is_empty() {
        if need_section_gap {
            out.push('\n');
        }
        out.push_str("    render {\n");
        let min_indent = view
            .render_template
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        for line in view.render_template.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let stripped = if line.len() >= min_indent {
                &line[min_indent..]
            } else {
                line.trim_start()
            };
            let _ = writeln!(out, "        {}", stripped.trim_end());
        }
        out.push_str("    }\n");
    }

    out.push_str("}\n");
    Ok(out)
}

/// Compiles a parsed Kora Web UI view into an XSS-safe, strict-CSP-compliant HTML5 page
/// with reactive bindings and scoped CSS.
pub fn compile_web_view(
    view: &ParsedWebView,
    components: &BTreeMap<String, ParsedWebView>,
    layouts: &BTreeMap<String, ParsedWebView>,
) -> CompiledWebView {
    compile_web_view_with_params(view, components, layouts, &BTreeMap::new())
}

/// Compiles a parsed Kora Web UI view while injecting live URL route parameters
/// (e.g. `id = "42"` from `/users/[id].page.kora` or `/examples/[slug].page.kora`)
/// into both SSR `{{id}}` output and reactive client `__KORA_VIEW_STATE__`.
pub fn compile_web_view_with_params(
    view: &ParsedWebView,
    components: &BTreeMap<String, ParsedWebView>,
    layouts: &BTreeMap<String, ParsedWebView>,
    route_param_values: &BTreeMap<String, String>,
) -> CompiledWebView {
    compile_web_view_with_context(
        view,
        components,
        layouts,
        route_param_values,
        &RequestGeoContext::default(),
    )
}

/// Full compiler entry with live route parameters AND Edge GEO / Origin context
/// (`CF-IPCountry`, `X-Geo-Region`, `Accept-Language`, canonical origin) for complete
/// SEO + OpenGraph + Twitter + JSON-LD + GEO + LLM meta generation.
pub fn compile_web_view_with_context(
    view: &ParsedWebView,
    components: &BTreeMap<String, ParsedWebView>,
    layouts: &BTreeMap<String, ParsedWebView>,
    route_param_values: &BTreeMap<String, String>,
    geo_ctx: &RequestGeoContext,
) -> CompiledWebView {
    let slug = to_slug(&view.name);
    let route = view
        .route
        .as_deref()
        .map(normalize_route_pattern)
        .unwrap_or_else(|| format!("/{slug}"));
    let raw_title = view.title.clone().unwrap_or_else(|| view.name.clone());
    let title = interpolate_plain_params(&raw_title, route_param_values);

    // Build initial state map (merging layout & component states if any)
    let mut state_map = Map::new();
    let mut all_actions: Vec<ViewAction> = Vec::new();
    let mut combined_style = String::new();

    if let Some(ref layout_name) = view.layout
        && let Some(layout_view) = layouts.get(layout_name)
    {
        for st in &layout_view.states {
            state_map
                .entry(st.name.clone())
                .or_insert_with(|| st.initial_value.clone());
        }
        all_actions.extend(layout_view.actions.clone());
        if !layout_view.style.trim().is_empty() {
            combined_style.push_str(layout_view.style.trim());
            combined_style.push('\n');
        }
    }

    for comp in components.values() {
        let marker = format!("<{} />", comp.name);
        let marker_alt = format!("<{}/>", comp.name);
        if view.render_template.contains(&marker) || view.render_template.contains(&marker_alt) {
            for st in &comp.states {
                state_map
                    .entry(st.name.clone())
                    .or_insert_with(|| st.initial_value.clone());
            }
            all_actions.extend(comp.actions.clone());
            if !comp.style.trim().is_empty() {
                combined_style.push_str(comp.style.trim());
                combined_style.push('\n');
            }
        }
    }

    for st in &view.states {
        state_map.insert(st.name.clone(), st.initial_value.clone());
    }
    // Inject dynamic route parameters (e.g. `[id].page.kora`, `[...path].page.kora`)
    for param_name in &view.route_params {
        state_map
            .entry(param_name.clone())
            .or_insert_with(|| Value::String(String::new()));
    }
    for (k, v) in route_param_values {
        state_map.insert(k.clone(), Value::String(v.clone()));
    }
    // Inject live Edge GEO & Locale variables (`geoCountry`, `geoRegion`, `geoLang`)
    if !geo_ctx.country.is_empty() {
        state_map
            .entry("geoCountry".to_string())
            .or_insert_with(|| Value::String(geo_ctx.country.clone()));
    }
    if !geo_ctx.region.is_empty() {
        state_map
            .entry("geoRegion".to_string())
            .or_insert_with(|| Value::String(geo_ctx.region.clone()));
    }
    if !geo_ctx.lang.is_empty() {
        state_map
            .entry("geoLang".to_string())
            .or_insert_with(|| Value::String(geo_ctx.lang.clone()));
    }
    all_actions.extend(view.actions.clone());

    if !view.style.trim().is_empty() {
        combined_style.push_str(view.style.trim());
        combined_style.push('\n');
    }

    // 1. Expand reusable `<ComponentName />` tags
    let mut expanded = expand_components(&view.render_template, components);

    // 2. Wrap with `@layout("...")` if configured
    if let Some(ref layout_name) = view.layout
        && let Some(layout_view) = layouts.get(layout_name)
    {
        let layout_expanded = expand_components(&layout_view.render_template, components);
        if layout_expanded.contains("<slot />") {
            expanded = layout_expanded.replace("<slot />", &expanded);
        } else if layout_expanded.contains("<slot/>") {
            expanded = layout_expanded.replace("<slot/>", &expanded);
        }
    }

    // 3. Transform reactive directives (`@if`, `@for`, `@bind`, `@click`, `@input`, `{{var}}`)
    let rendered_body = compile_template_directives(&expanded, &state_map);

    let has_live_state = view.states.iter().any(|s| s.is_live);
    let payload = serde_json::json!({
        "view": slug,
        "route": route,
        "live": has_live_state,
        "state": Value::Object(state_map.clone()),
        "actions": all_actions.iter().map(|a| {
            (a.name.clone(), serde_json::json!({
                "params": a.params,
                "ops": a.ops,
            }))
        }).collect::<Map<String, Value>>(),
    });

    let safe_json = serde_json::to_string(&payload)
        .unwrap_or_else(|_| "{}".to_string())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");

    let safe_css = combined_style.replace("</style", "<\\/style");
    let origin = if geo_ctx.host_origin.is_empty() {
        "https://www.kora-lang.org"
    } else {
        geo_ctx.host_origin.trim_end_matches('/')
    };
    let resolved_path = resolve_concrete_route(&route, route_param_values);
    let canonical = view
        .seo
        .canonical_url
        .as_deref()
        .map(|c| interpolate_plain_params(c, route_param_values))
        .unwrap_or_else(|| format!("{origin}{resolved_path}"));
    let desc_text = view
        .description
        .as_deref()
        .map(|d| interpolate_plain_params(d, route_param_values))
        .unwrap_or_else(|| format!("{title} — Powered by Kora Language & Backend Platform"));
    let llm_summary = view
        .seo
        .llm_summary
        .as_deref()
        .map(|l| interpolate_plain_params(l, route_param_values))
        .unwrap_or_else(|| desc_text.clone());
    let robots_val = view.seo.robots.as_deref().unwrap_or("index, follow");
    let og_type = view.seo.og_type.as_deref().unwrap_or("website");
    let og_image = view
        .seo
        .og_image
        .as_deref()
        .map(|i| {
            if i.starts_with("http") {
                i.to_string()
            } else {
                format!("{origin}{i}")
            }
        })
        .unwrap_or_else(|| format!("{origin}/assets/logo.svg"));
    let geo_region = view
        .seo
        .geo_region
        .as_deref()
        .filter(|s| !s.is_empty())
        .or_else(|| (!geo_ctx.country.is_empty()).then_some(geo_ctx.country.as_str()))
        .unwrap_or("GLOBAL");
    let html_lang = view
        .seo
        .hreflang
        .as_deref()
        .filter(|s| !s.is_empty())
        .or_else(|| (!geo_ctx.lang.is_empty()).then_some(geo_ctx.lang.as_str()))
        .unwrap_or("en");
    let schema_type = view.seo.schema_type.as_deref().unwrap_or("WebPage");

    let json_ld = serde_json::json!({
        "@context": "https://schema.org",
        "@type": schema_type,
        "name": title,
        "description": desc_text,
        "url": canonical,
        "inLanguage": html_lang,
        "publisher": {
            "@type": "Organization",
            "name": "Kora Language Framework",
            "url": origin
        }
    });
    let safe_json_ld = serde_json::to_string(&json_ld)
        .unwrap_or_else(|_| "{}".to_string())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");

    let mut head_meta = String::new();
    let _ = writeln!(
        head_meta,
        "  <meta name=\"description\" content=\"{}\">",
        escape_html(&desc_text)
    );
    let _ = writeln!(
        head_meta,
        "  <meta name=\"robots\" content=\"{}\">",
        escape_html(robots_val)
    );
    if let Some(ref kw) = view.seo.keywords {
        let _ = writeln!(
            head_meta,
            "  <meta name=\"keywords\" content=\"{}\">",
            escape_html(kw)
        );
    }
    let _ = writeln!(
        head_meta,
        "  <link rel=\"canonical\" href=\"{}\">",
        escape_html(&canonical)
    );
    let _ = writeln!(
        head_meta,
        "  <link rel=\"alternate\" hreflang=\"{}\" href=\"{}\">",
        escape_html(html_lang),
        escape_html(&canonical)
    );
    let _ = writeln!(
        head_meta,
        "  <link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\">",
        escape_html(&canonical)
    );
    // OpenGraph & Twitter/X Cards
    let _ = writeln!(
        head_meta,
        "  <meta property=\"og:type\" content=\"{}\">",
        escape_html(og_type)
    );
    let _ = writeln!(
        head_meta,
        "  <meta property=\"og:title\" content=\"{}\">",
        escape_html(&title)
    );
    let _ = writeln!(
        head_meta,
        "  <meta property=\"og:description\" content=\"{}\">",
        escape_html(&desc_text)
    );
    let _ = writeln!(
        head_meta,
        "  <meta property=\"og:url\" content=\"{}\">",
        escape_html(&canonical)
    );
    let _ = writeln!(
        head_meta,
        "  <meta property=\"og:image\" content=\"{}\">",
        escape_html(&og_image)
    );
    let _ = writeln!(
        head_meta,
        "  <meta name=\"twitter:card\" content=\"summary_large_image\">"
    );
    let _ = writeln!(
        head_meta,
        "  <meta name=\"twitter:title\" content=\"{}\">",
        escape_html(&title)
    );
    let _ = writeln!(
        head_meta,
        "  <meta name=\"twitter:description\" content=\"{}\">",
        escape_html(&desc_text)
    );
    let _ = writeln!(
        head_meta,
        "  <meta name=\"twitter:image\" content=\"{}\">",
        escape_html(&og_image)
    );
    // GEO (Geographic) metadata
    let _ = writeln!(
        head_meta,
        "  <meta name=\"geo.region\" content=\"{}\">",
        escape_html(geo_region)
    );
    if let Some(ref place) = view.seo.geo_placename {
        let _ = writeln!(
            head_meta,
            "  <meta name=\"geo.placename\" content=\"{}\">",
            escape_html(place)
        );
    }
    if let Some(ref pos) = view.seo.geo_position {
        let _ = writeln!(
            head_meta,
            "  <meta name=\"geo.position\" content=\"{}\">",
            escape_html(pos)
        );
    }
    // LLM / AI Discovery metadata (llms.txt + summary + JSON-LD)
    let _ = writeln!(
        head_meta,
        "  <meta name=\"ai-content-summary\" content=\"{}\">",
        escape_html(&llm_summary)
    );
    let _ = writeln!(
        head_meta,
        "  <link rel=\"alternate\" type=\"text/markdown\" title=\"LLM Context\" href=\"/llms.txt\">"
    );
    let _ = writeln!(
        head_meta,
        "  <link rel=\"manifest\" href=\"/manifest.webmanifest\">"
    );
    let _ = writeln!(
        head_meta,
        "  <script type=\"application/ld+json\">{safe_json_ld}</script>"
    );

    let html = format!(
        "<!doctype html>\n\
         <html lang=\"{lang_esc}\" data-kora-view=\"{slug}\" data-geo=\"{geo_esc}\">\n\
         <head>\n\
           <meta charset=\"utf-8\">\n\
           <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n\
           <meta name=\"color-scheme\" content=\"light dark\">\n\
           <title>{title_esc}</title>\n\
           {head_meta}\
           <style>\n\
             :root {{ color-scheme: light dark; font-family: Inter, system-ui, -apple-system, sans-serif; }}\n\
             [data-kora-hidden=\"true\"] {{ display: none !important; }}\n\
             {safe_css}\n\
           </style>\n\
         </head>\n\
         <body>\n\
           <div id=\"kora-app\" data-kora-root=\"{slug}\">\n\
             {rendered_body}\n\
           </div>\n\
           <script id=\"__KORA_VIEW_STATE__\" type=\"application/json\">{safe_json}</script>\n\
           <script defer src=\"/kora-ui/runtime.js\"></script>\n\
         </body>\n\
         </html>\n",
        lang_esc = escape_html(html_lang),
        geo_esc = escape_html(geo_region),
        slug = escape_html(&slug),
        title_esc = escape_html(&title),
    );

    CompiledWebView {
        slug,
        name: view.name.clone(),
        route,
        title,
        html,
        initial_state: Value::Object(state_map),
    }
}

/// Generates a standards-compliant XML `/sitemap.xml` for all static Kora web pages.
pub fn generate_sitemap_xml(views: &[ParsedWebView], origin: &str) -> String {
    let base = origin.trim_end_matches('/');
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let mut routes: Vec<(&str, &str, &str)> = Vec::new();
    for v in views {
        if !matches!(v.kind, ViewKind::Page | ViewKind::View) {
            continue;
        }
        let r = v.route.as_deref().unwrap_or("/");
        // Skip dynamic wildcard templates in sitemap (concrete URLs belong in sitemap)
        if r.contains(':') || r.contains('*') || r.contains('[') {
            continue;
        }
        let freq = v.seo.changefreq.as_deref().unwrap_or("weekly");
        let prio = v
            .seo
            .priority
            .as_deref()
            .unwrap_or(if r == "/" { "1.0" } else { "0.8" });
        routes.push((r, freq, prio));
    }
    routes.sort_by_key(|(r, _, _)| *r);
    routes.dedup_by_key(|(r, _, _)| *r);

    for (r, freq, prio) in routes {
        let _ = writeln!(
            out,
            "  <url>\n    <loc>{base}{loc}</loc>\n    <changefreq>{freq}</changefreq>\n    <priority>{prio}</priority>\n  </url>",
            loc = escape_html(r),
        );
    }
    out.push_str("</urlset>\n");
    out
}

/// Generates `/robots.txt` with explicit Sitemap & LLM discovery references.
pub fn generate_robots_txt(origin: &str) -> String {
    let base = origin.trim_end_matches('/');
    format!(
        "User-agent: *\n\
         Allow: /\n\
         \n\
         # Search Engine Sitemap\n\
         Sitemap: {base}/sitemap.xml\n\
         \n\
         # AI / LLM Context Index (llms.txt standard)\n\
         # {base}/llms.txt\n\
         # {base}/llms-full.txt\n"
    )
}

/// Generates `/llms.txt` (structured AI/LLM navigation index following the llms.txt standard).
pub fn generate_llms_txt(
    site_name: &str,
    site_summary: &str,
    views: &[ParsedWebView],
    origin: &str,
) -> String {
    let base = origin.trim_end_matches('/');
    let mut out = format!("# {site_name}\n\n> {site_summary}\n\n## Pages & Routes\n\n");
    let mut items: Vec<(String, String, String)> = Vec::new();
    for v in views {
        if !matches!(v.kind, ViewKind::Page | ViewKind::View) {
            continue;
        }
        let route = v
            .route
            .as_deref()
            .map(normalize_route_pattern)
            .unwrap_or_else(|| format!("/{}", to_slug(&v.name)));
        let title = v.title.clone().unwrap_or_else(|| v.name.clone());
        let summary = v
            .seo
            .llm_summary
            .clone()
            .or_else(|| v.description.clone())
            .unwrap_or_else(|| format!("Kora page at {route}"));
        items.push((route, title, summary));
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    for (route, title, summary) in items {
        let _ = writeln!(out, "- [{title}]({base}{route}): {summary}");
    }
    let _ = writeln!(
        out,
        "\n## Full Markdown Export\n\n- [Complete Site Text]({base}/llms-full.txt)"
    );
    let _ = writeln!(out, "- [XML Sitemap]({base}/sitemap.xml)");
    out
}

/// Generates `/llms-full.txt` (clean plain-text/Markdown concatenation of every page for LLM RAG ingestion).
pub fn generate_llms_full_txt(site_name: &str, views: &[ParsedWebView], origin: &str) -> String {
    let base = origin.trim_end_matches('/');
    let mut out = format!("# {site_name} — Complete LLM Reference\n\n");
    for v in views {
        if !matches!(v.kind, ViewKind::Page | ViewKind::View) {
            continue;
        }
        let route = v
            .route
            .as_deref()
            .map(normalize_route_pattern)
            .unwrap_or_else(|| format!("/{}", to_slug(&v.name)));
        let title = v.title.clone().unwrap_or_else(|| v.name.clone());
        let plain = strip_html_tags(&v.render_template);
        let _ = writeln!(out, "---\n## {title}\nURL: {base}{route}\n\n{plain}\n");
    }
    out
}

/// Official ultra-lightweight (< 4 KB), strict-CSP-compliant (`script-src 'self'`), XSS-safe
/// reactive frontend runtime served at `/kora-ui/runtime.js`.
///
/// Supports:
/// - Instant reactive text updates (`data-kora-text="var"`) via `textContent` (zero XSS!)
/// - Two-way input bindings (`data-kora-bind="var"`)
/// - Reactive conditional blocks (`data-kora-if="expr"`)
/// - Reactive list rendering (`data-kora-for="item in list"`)
/// - Reactive action dispatch (`data-kora-click="fnName"` / `data-kora-click="fnName(arg)"`)
/// - Reactive attribute sync (`data-kora-theme-sync`) & instant localStorage theme persistence
/// - Live server push via Server-Sent Events (`/kora-ui/live/:view`) when `live state` is used
pub const KORA_UI_RUNTIME_JS: &str = r#"(function () {
  'use strict';

  var payloadEl = document.getElementById('__KORA_VIEW_STATE__');
  if (!payloadEl) return;

  var meta;
  try {
    meta = JSON.parse(payloadEl.textContent || '{}');
  } catch (e) {
    return;
  }

  var state = Object.assign({}, meta.state || {});
  var actions = meta.actions || {};

  // Restore persisted theme if view declares a `theme` state variable
  try {
    if (Object.prototype.hasOwnProperty.call(state, 'theme')) {
      var saved = localStorage.getItem('kora-ui-theme');
      if (saved === 'light' || saved === 'dark') {
        state.theme = saved;
      }
    }
  } catch (_) {}

  function parseLiteral(tok) {
    var t = String(tok || '').trim();
    if (t === 'true') return true;
    if (t === 'false') return false;
    if (t === 'null') return null;
    if ((t.startsWith('"') && t.endsWith('"')) || (t.startsWith("'") && t.endsWith("'"))) {
      return t.slice(1, -1);
    }
    if (/^-?\d+(\.\d+)?$/.test(t)) return Number(t);
    if (Object.prototype.hasOwnProperty.call(state, t)) return state[t];
    return t;
  }

  function evalExpr(expr, argValue) {
    var e = String(expr || '').trim();
    if (!e) return '';
    if (e === '$arg' && argValue !== undefined) return argValue;

    // Ternary: cond ? a : b
    var qIdx = e.indexOf('?');
    var cIdx = qIdx !== -1 ? e.indexOf(':', qIdx + 1) : -1;
    if (qIdx !== -1 && cIdx !== -1) {
      var cond = evalCondition(e.slice(0, qIdx));
      return cond ? evalExpr(e.slice(qIdx + 1, cIdx), argValue) : evalExpr(e.slice(cIdx + 1), argValue);
    }

    // Negation: !var
    if (e.startsWith('!')) {
      return !Boolean(evalExpr(e.slice(1), argValue));
    }

    // Binary arithmetic / string concat: a + b, a - b, a * b, a / b
    var ops = [' + ', ' - ', ' * ', ' / '];
    for (var i = 0; i < ops.length; i++) {
      var op = ops[i];
      var pos = e.indexOf(op);
      if (pos !== -1) {
        var left = evalExpr(e.slice(0, pos), argValue);
        var right = evalExpr(e.slice(pos + op.length), argValue);
        if (op === ' + ') return (typeof left === 'number' && typeof right === 'number') ? left + right : String(left) + String(right);
        if (op === ' - ') return Number(left) - Number(right);
        if (op === ' * ') return Number(left) * Number(right);
        if (op === ' / ') return Number(right) === 0 ? 0 : Number(left) / Number(right);
      }
    }

    return parseLiteral(e);
  }

  function evalCondition(condStr) {
    var c = String(condStr || '').trim();
    if (!c) return false;
    var cmpOps = ['==', '!=', '>=', '<=', '>', '<'];
    for (var i = 0; i < cmpOps.length; i++) {
      var op = cmpOps[i];
      var idx = c.indexOf(op);
      if (idx !== -1) {
        var l = evalExpr(c.slice(0, idx));
        var r = evalExpr(c.slice(idx + op.length));
        if (op === '==') return l == r;
        if (op === '!=') return l != r;
        if (op === '>=') return Number(l) >= Number(r);
        if (op === '<=') return Number(l) <= Number(r);
        if (op === '>') return Number(l) > Number(r);
        if (op === '<') return Number(l) < Number(r);
      }
    }
    if (c.startsWith('!')) return !Boolean(evalExpr(c.slice(1)));
    var v = evalExpr(c);
    if (Array.isArray(v)) return v.length > 0;
    return Boolean(v);
  }

  function updateDom() {
    // Sync document theme attribute when `theme` state exists
    if (typeof state.theme === 'string' && (state.theme === 'light' || state.theme === 'dark')) {
      document.documentElement.setAttribute('data-theme', state.theme);
      document.documentElement.style.colorScheme = state.theme;
      try { localStorage.setItem('kora-ui-theme', state.theme); } catch (_) {}
    }

    // 1. Reactive text interpolations ({{var}})
    document.querySelectorAll('[data-kora-text]').forEach(function (el) {
      var key = el.getAttribute('data-kora-text');
      if (key && Object.prototype.hasOwnProperty.call(state, key)) {
        var val = state[key];
        el.textContent = Array.isArray(val) ? val.join(', ') : String(val == null ? '' : val);
      }
    });

    // 2. Two-way bindings (@bind="var")
    document.querySelectorAll('[data-kora-bind]').forEach(function (el) {
      var key = el.getAttribute('data-kora-bind');
      if (!key || !Object.prototype.hasOwnProperty.call(state, key)) return;
      var val = state[key];
      if (el.type === 'checkbox') {
        el.checked = Boolean(val);
      } else if (document.activeElement !== el || el.value !== String(val)) {
        el.value = String(val == null ? '' : val);
      }
    });

    // 3. Reactive @if conditional blocks
    document.querySelectorAll('[data-kora-if]').forEach(function (el) {
      var cond = el.getAttribute('data-kora-if');
      var show = evalCondition(cond);
      el.setAttribute('data-kora-hidden', show ? 'false' : 'true');
    });

    // 4. Reactive @for list containers
    document.querySelectorAll('[data-kora-for-list]').forEach(function (container) {
      var listKey = container.getAttribute('data-kora-for-list');
      var itemVar = container.getAttribute('data-kora-for-item') || 'item';
      var tpl = container.querySelector('template[data-kora-for-tpl]');
      if (!tpl || !listKey) return;
      var items = Array.isArray(state[listKey]) ? state[listKey] : [];

      // Remove previously rendered children (keep the <template>)
      Array.from(container.children).forEach(function (child) {
        if (child !== tpl) child.remove();
      });

      items.forEach(function (itemVal) {
        var frag = tpl.content.cloneNode(true);
        frag.querySelectorAll('[data-kora-loop-var]').forEach(function (node) {
          if (node.getAttribute('data-kora-loop-var') === itemVar) {
            node.textContent = String(itemVal == null ? '' : itemVal);
          }
        });
        container.appendChild(frag);
      });
    });

    // 5. Reactive filterable cards (if a view defines `searchQuery` or `activeDomain`)
    var filterCards = document.querySelectorAll('[data-kora-filter-item]');
    if (filterCards.length > 0) {
      var q = String(state.searchQuery || '').trim().toLowerCase();
      var dom = String(state.activeDomain || 'all');
      var visible = 0;
      filterCards.forEach(function (card) {
        var hay = (card.getAttribute('data-search') || card.textContent || '').toLowerCase();
        var cardDom = card.getAttribute('data-domain') || 'all';
        var ok = (!q || hay.indexOf(q) !== -1) && (dom === 'all' || cardDom === dom);
        card.setAttribute('data-kora-hidden', ok ? 'false' : 'true');
        if (ok) visible++;
      });
      var countNode = document.getElementById('kora-visible-count');
      if (countNode) countNode.textContent = String(visible);
    }
  }

  function invokeAction(callSpec) {
    var raw = String(callSpec || '').trim();
    if (!raw) return;
    var name = raw;
    var argVal;
    var open = raw.indexOf('(');
    if (open !== -1 && raw.endsWith(')')) {
      name = raw.slice(0, open).trim();
      var argRaw = raw.slice(open + 1, -1).trim();
      if (argRaw) argVal = parseLiteral(argRaw);
    }
    var def = actions[name];
    if (!def || !Array.isArray(def.ops)) return;

    def.ops.forEach(function (op) {
      var target = op.target;
      var expr = op.expr;
      if (target.endsWith('.push')) {
        var listName = target.slice(0, -5);
        if (Array.isArray(state[listName])) {
          var v = evalExpr(expr, argVal);
          if (String(v).trim() !== '') {
            state[listName] = state[listName].concat([v]);
          }
        }
        return;
      }
      if (target.endsWith('.clear')) {
        var clearName = target.slice(0, -6);
        if (Array.isArray(state[clearName])) {
          state[clearName] = [];
        }
        return;
      }
      state[target] = evalExpr(expr, argVal);
    });
    updateDom();
  }

  // Event delegation: @bind inputs
  document.addEventListener('input', function (e) {
    var el = e.target;
    if (!el || !el.getAttribute) return;
    var key = el.getAttribute('data-kora-bind');
    if (key) {
      if (el.type === 'checkbox') {
        state[key] = Boolean(el.checked);
      } else if (el.type === 'number' || el.type === 'range') {
        state[key] = Number(el.value);
      } else {
        state[key] = el.value;
      }
      updateDom();
    }
  });

  document.addEventListener('change', function (e) {
    var el = e.target;
    if (!el || !el.getAttribute) return;
    var key = el.getAttribute('data-kora-bind');
    if (key && (el.type === 'checkbox' || el.tagName === 'SELECT')) {
      state[key] = el.type === 'checkbox' ? Boolean(el.checked) : el.value;
      updateDom();
    }
  });

  // Event delegation: @click actions
  document.addEventListener('click', function (e) {
    var el = e.target && e.target.closest ? e.target.closest('[data-kora-click]') : null;
    if (el) {
      e.preventDefault();
      invokeAction(el.getAttribute('data-kora-click'));
    }
  });

  // Optional live server-sent state push for `live state` declarations
  if (meta.live && typeof EventSource !== 'undefined' && meta.view) {
    try {
      var es = new EventSource('/kora-ui/live/' + encodeURIComponent(meta.view));
      es.onmessage = function (ev) {
        try {
          var patch = JSON.parse(ev.data || '{}');
          if (patch && typeof patch === 'object') {
            Object.keys(patch).forEach(function (k) { state[k] = patch[k]; });
            updateDom();
          }
        } catch (_) {}
      };
    } catch (_) {}
  }

  window.KoraUI = {
    getState: function () { return Object.assign({}, state); },
    setState: function (key, value) { state[key] = value; updateDom(); },
    invoke: invokeAction
  };

  updateDom();
})();
"#;

// ============================================================================
// Internal Parser & Template Compiler Helpers
// ============================================================================

fn parse_annotation(line: &str, name: &str) -> Option<String> {
    let rest = line.strip_prefix(name)?.trim();
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?.trim();
    let unquoted = inner
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| inner.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(inner);
    Some(unquoted.replace("\\\"", "\""))
}

fn parse_view_header(line: &str) -> Option<(ViewKind, String)> {
    let candidates = [
        ("view ", ViewKind::View),
        ("page ", ViewKind::Page),
        ("component ", ViewKind::Component),
        ("layout ", ViewKind::Layout),
    ];
    for (prefix, kind) in candidates {
        if let Some(rest) = line.strip_prefix(prefix) {
            let clean = rest.trim().strip_suffix('{')?.trim();
            if !clean.is_empty() && clean.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Some((kind, clean.to_string()));
            }
        }
    }
    None
}

fn parse_state_line(line: &str, line_no: usize) -> Result<StateField, ViewDiagnostic> {
    let (is_live, rest) = if let Some(r) = line.strip_prefix("live state ") {
        (true, r.trim())
    } else if let Some(r) = line.strip_prefix("state ") {
        (false, r.trim())
    } else {
        return Err(ViewDiagnostic {
            code: "E6002".to_string(),
            message: format!("Invalid state declaration: `{line}`"),
            line: line_no,
        });
    };

    let (lhs, rhs) = rest.split_once('=').ok_or_else(|| ViewDiagnostic {
        code: "E6002".to_string(),
        message: format!("State declaration must have an initial value: `{line}`"),
        line: line_no,
    })?;

    let (name, ty) = if let Some((n, t)) = lhs.split_once(':') {
        (n.trim().to_string(), t.trim().to_string())
    } else {
        let inferred = infer_state_type(rhs.trim());
        (lhs.trim().to_string(), inferred.to_string())
    };

    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(ViewDiagnostic {
            code: "E6002".to_string(),
            message: format!("Invalid state variable identifier `{name}`."),
            line: line_no,
        });
    }

    let initial_raw = rhs.trim().trim_end_matches(';').trim().to_string();
    let initial_value = parse_literal_value(&initial_raw);

    Ok(StateField {
        name,
        ty,
        initial_raw,
        initial_value,
        is_live,
    })
}

fn infer_state_type(raw: &str) -> &'static str {
    let t = raw.trim();
    if t.starts_with('[') && t.ends_with(']') {
        "List<String>"
    } else if t == "true" || t == "false" {
        "Bool"
    } else if t.starts_with('"') || t.starts_with('\'') {
        "String"
    } else if t.contains('.') && t.parse::<f64>().is_ok() {
        "Float"
    } else if t.parse::<i64>().is_ok() {
        "Int"
    } else {
        "String"
    }
}

fn parse_literal_value(raw: &str) -> Value {
    let t = raw.trim();
    if t == "true" {
        return Value::Bool(true);
    }
    if t == "false" {
        return Value::Bool(false);
    }
    if t == "null" {
        return Value::Null;
    }
    if let Ok(i) = t.parse::<i64>() {
        return Value::Number(i.into());
    }
    if let Ok(f) = t.parse::<f64>()
        && let Some(num) = serde_json::Number::from_f64(f)
    {
        return Value::Number(num);
    }
    if (t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')) {
        return Value::String(t[1..t.len() - 1].replace("\\\"", "\""));
    }
    if t.starts_with('[') && t.ends_with(']') {
        if let Ok(v) = serde_json::from_str::<Value>(t) {
            return v;
        }
        let inner = t[1..t.len() - 1].trim();
        if inner.is_empty() {
            return Value::Array(Vec::new());
        }
        let elems = inner
            .split(',')
            .map(|item| parse_literal_value(item.trim()))
            .collect();
        return Value::Array(elems);
    }
    Value::String(t.to_string())
}

fn parse_fn_block(lines: &[&str], start_idx: usize) -> Result<(ViewAction, usize), ViewDiagnostic> {
    let header = lines[start_idx].trim();
    let after_fn = header.strip_prefix("fn ").ok_or_else(|| ViewDiagnostic {
        code: "E6002".to_string(),
        message: format!("Expected `fn <name>() {{`, found `{header}`"),
        line: start_idx + 1,
    })?;
    let paren_open = after_fn.find('(').ok_or_else(|| ViewDiagnostic {
        code: "E6002".to_string(),
        message: format!("Missing `(` in action `{header}`"),
        line: start_idx + 1,
    })?;
    let paren_close = after_fn.find(')').ok_or_else(|| ViewDiagnostic {
        code: "E6002".to_string(),
        message: format!("Missing `)` in action `{header}`"),
        line: start_idx + 1,
    })?;
    let name = after_fn[..paren_open].trim().to_string();
    let params_raw = after_fn[paren_open + 1..paren_close].trim();
    let params: Vec<String> = if params_raw.is_empty() {
        Vec::new()
    } else {
        params_raw
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect()
    };

    let (body_str, next_idx) = extract_brace_block(lines, start_idx, false)?;
    let mut raw_body = Vec::new();
    let mut ops = Vec::new();

    for raw_line in body_str.lines() {
        let stmt = raw_line.trim().trim_end_matches(';').trim();
        if stmt.is_empty() || stmt.starts_with("//") {
            continue;
        }
        raw_body.push(stmt.to_string());

        // Support `items.push(expr)` and `items.clear()`
        if let Some(pos) = stmt.find(".push(")
            && stmt.ends_with(')')
        {
            let list_name = stmt[..pos].trim();
            let arg = stmt[pos + 6..stmt.len() - 1].trim();
            ops.push(ActionOp {
                target: format!("{list_name}.push"),
                expr: arg.to_string(),
            });
            continue;
        }
        if let Some(pos) = stmt.find(".clear()") {
            let list_name = stmt[..pos].trim();
            ops.push(ActionOp {
                target: format!("{list_name}.clear"),
                expr: String::new(),
            });
            continue;
        }

        // Support `var = expr`, `var += expr`, `var -= expr`
        if let Some((lhs, rhs)) = stmt.split_once("+=") {
            let var = lhs.trim();
            ops.push(ActionOp {
                target: var.to_string(),
                expr: format!("{var} + {}", rhs.trim()),
            });
        } else if let Some((lhs, rhs)) = stmt.split_once("-=") {
            let var = lhs.trim();
            ops.push(ActionOp {
                target: var.to_string(),
                expr: format!("{var} - {}", rhs.trim()),
            });
        } else if let Some((lhs, rhs)) = stmt.split_once('=') {
            let var = lhs.trim();
            let mut expr = rhs.trim().to_string();
            // Map single action parameter name to `$arg`
            if let Some(first_param) = params.first() {
                let param_ident = first_param.split(':').next().unwrap_or(first_param).trim();
                if expr == param_ident {
                    expr = "$arg".to_string();
                }
            }
            ops.push(ActionOp {
                target: var.to_string(),
                expr,
            });
        }
    }

    Ok((
        ViewAction {
            name,
            params,
            raw_body,
            ops,
        },
        next_idx,
    ))
}

fn extract_brace_block(
    lines: &[&str],
    start_idx: usize,
    ignore_double_mustache: bool,
) -> Result<(String, usize), ViewDiagnostic> {
    let mut depth = 0i32;
    let mut body_lines = Vec::new();
    let mut started = false;

    for (i, line) in lines.iter().enumerate().skip(start_idx) {
        let trimmed = line.trim();
        let scan = if ignore_double_mustache {
            trimmed.replace("{{", "").replace("}}", "")
        } else {
            trimmed.to_string()
        };

        let opens = scan.chars().filter(|&c| c == '{').count() as i32;
        let closes = scan.chars().filter(|&c| c == '}').count() as i32;

        if !started {
            depth += opens - closes;
            started = true;
            if depth <= 0 {
                return Ok((String::new(), i + 1));
            }
            continue;
        }

        depth += opens - closes;
        if depth <= 0 {
            return Ok((body_lines.join("\n"), i + 1));
        }
        body_lines.push(*line);
    }

    Err(ViewDiagnostic {
        code: "E6003".to_string(),
        message: "Unclosed `{ ... }` block inside view.".to_string(),
        line: start_idx + 1,
    })
}

fn expand_components(template: &str, components: &BTreeMap<String, ParsedWebView>) -> String {
    let mut out = template.to_string();
    for _ in 0..4 {
        let mut changed = false;
        for (name, comp) in components {
            let tag1 = format!("<{name} />");
            let tag2 = format!("<{name}/>");
            if out.contains(&tag1) {
                out = out.replace(&tag1, &comp.render_template);
                changed = true;
            }
            if out.contains(&tag2) {
                out = out.replace(&tag2, &comp.render_template);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    out
}

fn compile_template_directives(template: &str, state: &Map<String, Value>) -> String {
    let lines: Vec<&str> = template.lines().collect();
    let mut out = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        let trimmed = lines[i].trim();

        // @if <cond> { ... }
        if let Some(rest) = trimmed.strip_prefix("@if ")
            && let Some(cond) = rest.strip_suffix('{')
        {
            let cond_str = cond.trim();
            if let Ok((inner, next_i)) = extract_brace_block(&lines, i, true) {
                let compiled_inner = compile_template_directives(&inner, state);
                let visible = eval_ssr_condition(cond_str, state);
                out.push(format!(
                    "<div data-kora-if=\"{}\" data-kora-hidden=\"{}\">{}</div>",
                    escape_html(cond_str),
                    if visible { "false" } else { "true" },
                    compiled_inner
                ));
                i = next_i;
                continue;
            }
        }

        // @for <item> in <list> { ... }
        if let Some(rest) = trimmed.strip_prefix("@for ")
            && let Some(spec) = rest.strip_suffix('{')
            && let Some((item_var, list_var)) = spec.split_once(" in ")
        {
            let item_var = item_var.trim();
            let list_var = list_var.trim();
            if let Ok((inner, next_i)) = extract_brace_block(&lines, i, true) {
                let tpl_inner = replace_loop_var(&inner, item_var);
                let mut ssr_items = String::new();
                if let Some(Value::Array(arr)) = state.get(list_var) {
                    for val in arr {
                        let rendered_val = match val {
                            Value::String(s) => escape_html(s),
                            other => escape_html(&other.to_string()),
                        };
                        let item_html = inner.replace(
                            &format!("{{{{{item_var}}}}}"),
                            &format!(
                                "<span data-kora-loop-var=\"{}\">{rendered_val}</span>",
                                escape_html(item_var)
                            ),
                        );
                        ssr_items.push_str(&item_html);
                        ssr_items.push('\n');
                    }
                }
                out.push(format!(
                    "<div data-kora-for-list=\"{}\" data-kora-for-item=\"{}\">\
                     <template data-kora-for-tpl=\"1\">{tpl_inner}</template>\
                     {ssr_items}\
                     </div>",
                    escape_html(list_var),
                    escape_html(item_var),
                ));
                i = next_i;
                continue;
            }
        }

        // Transform @bind, @click, @input attributes and {{var}} interpolations
        let mut line_out = lines[i]
            .replace("@bind=", "data-kora-bind=")
            .replace("@click=", "data-kora-click=")
            .replace("@input=", "data-kora-input=");
        line_out = replace_mustaches(&line_out, state);
        out.push(line_out);
        i += 1;
    }

    out.join("\n")
}

fn replace_loop_var(inner: &str, item_var: &str) -> String {
    let needle = format!("{{{{{item_var}}}}}");
    let replacement = format!(
        "<span data-kora-loop-var=\"{}\"></span>",
        escape_html(item_var)
    );
    inner.replace(&needle, &replacement)
}

fn replace_mustaches(line: &str, state: &Map<String, Value>) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];
        if let Some(end) = after_start.find("}}") {
            let key = after_start[..end].trim();
            let initial_text = state
                .get(key)
                .map(|v| match v {
                    Value::String(s) => escape_html(s),
                    Value::Array(arr) => escape_html(
                        &arr.iter()
                            .map(|x| {
                                x.as_str()
                                    .map(String::from)
                                    .unwrap_or_else(|| x.to_string())
                            })
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    other => escape_html(&other.to_string()),
                })
                .unwrap_or_default();
            let _ = write!(
                out,
                "<span data-kora-text=\"{}\">{initial_text}</span>",
                escape_html(key)
            );
            rest = &after_start[end + 2..];
        } else {
            out.push_str("{{");
            rest = after_start;
        }
    }
    out.push_str(rest);
    out
}

fn eval_ssr_condition(cond: &str, state: &Map<String, Value>) -> bool {
    let c = cond.trim();
    for op in ["==", "!=", ">=", "<=", ">", "<"] {
        if let Some((l, r)) = c.split_once(op) {
            let lv = resolve_ssr_val(l.trim(), state);
            let rv = resolve_ssr_val(r.trim(), state);
            return match op {
                "==" => lv == rv,
                "!=" => lv != rv,
                ">=" => as_f64(&lv) >= as_f64(&rv),
                "<=" => as_f64(&lv) <= as_f64(&rv),
                ">" => as_f64(&lv) > as_f64(&rv),
                "<" => as_f64(&lv) < as_f64(&rv),
                _ => false,
            };
        }
    }
    if let Some(inner) = c.strip_prefix('!') {
        return !eval_ssr_condition(inner, state);
    }
    match resolve_ssr_val(c, state) {
        Value::Bool(b) => b,
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Null => false,
        Value::Object(m) => !m.is_empty(),
    }
}

fn resolve_ssr_val(tok: &str, state: &Map<String, Value>) -> Value {
    if let Some(v) = state.get(tok) {
        return v.clone();
    }
    parse_literal_value(tok)
}

fn as_f64(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse::<f64>().unwrap_or(0.0),
        Value::Bool(true) => 1.0,
        Value::Bool(false) => 0.0,
        _ => 0.0,
    }
}

fn extract_attr_values(template: &str, attr_name: &str) -> Vec<String> {
    let mut vals = Vec::new();
    let needle = format!("{attr_name}=\"");
    let mut rest = template;
    while let Some(pos) = rest.find(&needle) {
        let after = &rest[pos + needle.len()..];
        if let Some(end) = after.find('"') {
            vals.push(after[..end].trim().to_string());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    vals
}

fn to_slug(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else {
            out.push('-');
        }
    }
    out
}

fn escape_string_lit(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Strips any official Kora Web UI / HTML suffix from a filename.
pub fn strip_ui_suffix(file_name: &str) -> String {
    let lower = file_name.to_ascii_lowercase();
    for suffix in [
        ".page.kora",
        ".page.kr",
        ".page.html",
        ".page.css",
        ".view.kora",
        ".view.kr",
        ".view.html",
        ".view.css",
        ".component.kora",
        ".component.kr",
        ".component.html",
        ".component.css",
        ".layout.kora",
        ".layout.kr",
        ".layout.html",
        ".layout.css",
        ".ui.kora",
        ".ui.kr",
        ".ui.html",
        ".html",
        ".css",
    ] {
        if lower.ends_with(suffix) {
            return file_name[..file_name.len() - suffix.len()].to_string();
        }
    }
    file_name.to_string()
}

fn stem_to_pascal(stem: &str) -> String {
    let clean = stem.replace(['[', ']', '.'], "_");
    let mut out = String::new();
    for part in clean.split(['_', '-']).filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        "Index".to_string()
    } else {
        out
    }
}

fn extract_html_tag_inner(src: &str, tag: &str) -> Option<String> {
    let lower = src.to_ascii_lowercase();
    let open_needle = format!("<{tag}");
    let start_tag = lower.find(&open_needle)?;
    let gt = lower[start_tag..].find('>')? + start_tag + 1;
    let close_needle = format!("</{tag}>");
    let end_tag = lower[gt..].find(&close_needle)? + gt;
    Some(src[gt..end_tag].trim().to_string())
}

fn extract_html_meta_content(src: &str, name_or_prop: &str) -> Option<String> {
    let lower = src.to_ascii_lowercase();
    let target = name_or_prop.to_ascii_lowercase();
    let mut pos = 0usize;
    while let Some(rel) = lower[pos..].find("<meta") {
        let m_start = pos + rel;
        let Some(rel_end) = lower[m_start..].find('>') else {
            break;
        };
        let m_end = m_start + rel_end + 1;
        let tag_lower = &lower[m_start..m_end];
        let tag_orig = &src[m_start..m_end];
        let name_pat = format!("name=\"{target}\"");
        let prop_pat = format!("property=\"{target}\"");
        if (tag_lower.contains(&name_pat) || tag_lower.contains(&prop_pat))
            && let Some(c_idx) = tag_lower.find("content=\"")
        {
            let val_start = c_idx + 9;
            if let Some(v_end) = tag_orig[val_start..].find('"') {
                return Some(tag_orig[val_start..val_start + v_end].to_string());
            }
        }
        pos = m_end;
    }
    None
}

fn extract_html_link_href(src: &str, rel_name: &str) -> Option<String> {
    let lower = src.to_ascii_lowercase();
    let target = format!("rel=\"{}\"", rel_name.to_ascii_lowercase());
    let mut pos = 0usize;
    while let Some(rel) = lower[pos..].find("<link") {
        let l_start = pos + rel;
        let Some(rel_end) = lower[l_start..].find('>') else {
            break;
        };
        let l_end = l_start + rel_end + 1;
        let tag_lower = &lower[l_start..l_end];
        let tag_orig = &src[l_start..l_end];
        if tag_lower.contains(&target)
            && let Some(h_idx) = tag_lower.find("href=\"")
        {
            let val_start = h_idx + 6;
            if let Some(v_end) = tag_orig[val_start..].find('"') {
                return Some(tag_orig[val_start..val_start + v_end].to_string());
            }
        }
        pos = l_end;
    }
    None
}

fn interpolate_plain_params(input: &str, params: &BTreeMap<String, String>) -> String {
    let mut out = input.to_string();
    for (k, v) in params {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}

fn resolve_concrete_route(route: &str, params: &BTreeMap<String, String>) -> String {
    let mut segs = Vec::new();
    for seg in route.split('/').filter(|s| !s.is_empty()) {
        if let Some(k) = seg.strip_prefix(':').or_else(|| seg.strip_prefix('*')) {
            if let Some(val) = params.get(k) {
                segs.push(val.clone());
            } else {
                segs.push(seg.to_string());
            }
        } else {
            segs.push(seg.to_string());
        }
    }
    if segs.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segs.join("/"))
    }
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_VIEW: &str = r#"
// Sample reactive counter view
@route("/counter")
@title("Kora Counter")
view CounterPage {
    state username: String = "Ahmet"
    state count: Int = 2
    state items: List<String> = ["Rust", "Kora"]

    fn increment() {
        count = count + 1
    }

    style {
        .card { padding: 24px; }
    }

    render {
        <main class="card">
            <h1>Hello {{username}}</h1>
            <p>Count: {{count}}</p>
            <input type="text" @bind="username" />
            <button @click="increment">+1</button>
            @if count > 5 {
                <p>High count!</p>
            }
            @for item in items {
                <li>{{item}}</li>
            }
        </main>
    }
}
"#;

    #[test]
    fn parses_validates_formats_and_compiles_reactive_view() {
        let parsed = parse_web_view(SAMPLE_VIEW).expect("valid view");
        assert_eq!(parsed.kind, ViewKind::View);
        assert_eq!(parsed.name, "CounterPage");
        assert_eq!(parsed.route.as_deref(), Some("/counter"));
        assert_eq!(parsed.states.len(), 3);
        assert_eq!(parsed.actions.len(), 1);

        let diags = validate_web_view(&parsed, SAMPLE_VIEW);
        assert!(diags.is_empty(), "expected no diagnostics, got {diags:?}");

        let formatted_1 = format_web_view(SAMPLE_VIEW).unwrap();
        let formatted_2 = format_web_view(&formatted_1).unwrap();
        assert_eq!(
            formatted_1, formatted_2,
            "formatter must be strictly idempotent"
        );

        let compiled = compile_web_view(&parsed, &BTreeMap::new(), &BTreeMap::new());
        assert!(compiled.html.contains("data-kora-text=\"username\""));
        assert!(compiled.html.contains("data-kora-bind=\"username\""));
        assert!(compiled.html.contains("data-kora-click=\"increment\""));
        assert!(compiled.html.contains("data-kora-if=\"count &gt; 5\""));
        assert!(compiled.html.contains("data-kora-for-list=\"items\""));
        assert!(compiled.html.contains("src=\"/kora-ui/runtime.js\""));
    }

    #[test]
    fn enforces_clean_architecture_e5005_and_xss_protection() {
        let bad_view = r#"
@route("/bad")
view BadView {
    state name: String = "<script>alert(1)</script>"
    fn hack() {
        db = Database("postgres://...")
    }
    render {
        <div>{{name}}</div>
        <script>evil()</script>
    }
}
"#;
        let parsed = parse_web_view(bad_view).unwrap();
        let diags = validate_web_view(&parsed, bad_view);
        assert!(diags.iter().any(|d| d.code == "E5005"));
        assert!(diags.iter().any(|d| d.code == "E6006"));

        let compiled = compile_web_view(&parsed, &BTreeMap::new(), &BTreeMap::new());
        assert!(
            compiled
                .html
                .contains("&lt;script&gt;alert(1)&lt;/script&gt;")
        );
        assert!(!compiled.html.contains("<script>alert(1)</script>"));
    }
}
