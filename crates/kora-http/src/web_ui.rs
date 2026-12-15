//! Kora Full-Stack Reactive Web UI HTTP Server, Angular-Style Co-Located HTML/CSS Loader,
//! Edge GEO Header Injector, SEO/LLM Discovery (`/sitemap.xml`, `/robots.txt`, `/llms.txt`,
//! `/llms-full.txt`), and Live SSE State Broadcaster.

use axum::Router;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use kora_codegen::{
    KORA_UI_RUNTIME_JS, ParsedWebView, RequestGeoContext, ViewKind, compile_web_view,
    compile_web_view_with_context, extract_route_params, generate_llms_full_txt, generate_llms_txt,
    generate_robots_txt, generate_sitemap_xml, infer_route_from_file_path, is_web_html_template,
    is_web_view_path, normalize_route_pattern, parse_standalone_html_view, parse_web_view,
    strip_ui_suffix, validate_web_view,
};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::convert::Infallible;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

const STRICT_UI_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data:; font-src 'self' data:; connect-src 'self' https://api.github.com https://raw.githubusercontent.com; object-src 'none'; base-uri 'self'; frame-ancestors 'self';";

#[derive(Clone)]
struct WebUiAppState {
    views_by_route: Arc<BTreeMap<String, ParsedWebView>>,
    dynamic_views_by_route: Arc<BTreeMap<String, ParsedWebView>>,
    all_views: Arc<Vec<ParsedWebView>>,
    components: Arc<BTreeMap<String, ParsedWebView>>,
    layouts: Arc<BTreeMap<String, ParsedWebView>>,
    live_channels: Arc<BTreeMap<String, broadcast::Sender<String>>>,
    assets_dir: Option<PathBuf>,
    site_name: String,
    site_summary: String,
    default_origin: String,
}

/// Registry that discovers, validates, compiles, and serves Kora Web UI apps.
///
/// Supports BOTH:
/// 1. Angular-style separated files: `foo.page.kora` + `foo.page.html` + `foo.page.css`
/// 2. Zero-boilerplate pure HTML files: `pages/about.html`, `pages/items/[id].html`, `components/footer.html`
#[derive(Default)]
pub struct KoraViewRegistry {
    views: Vec<ParsedWebView>,
    components: BTreeMap<String, ParsedWebView>,
    layouts: BTreeMap<String, ParsedWebView>,
    assets_dir: Option<PathBuf>,
    site_name: Option<String>,
    site_summary: Option<String>,
    default_origin: Option<String>,
}

impl KoraViewRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_site_meta(
        mut self,
        name: impl Into<String>,
        summary: impl Into<String>,
        origin: impl Into<String>,
    ) -> Self {
        self.site_name = Some(name.into());
        self.site_summary = Some(summary.into());
        self.default_origin = Some(origin.into());
        self
    }

    /// Registers a single `.view.kora` / `.page.kora` / `.component.kora` / `.layout.kora` source.
    pub fn register_source(&mut self, source: &str) -> Result<(), String> {
        self.register_source_with_context(source, None, None, Vec::new())
    }

    fn register_source_with_context(
        &mut self,
        source: &str,
        file_path: Option<&Path>,
        inferred_route: Option<String>,
        inferred_params: Vec<String>,
    ) -> Result<(), String> {
        let mut parsed = parse_web_view(source)
            .map_err(|d| format!("[{}] line {}: {}", d.code, d.line, d.message))?;

        // Angular-style external HTML template & CSS stylesheet loading (explicit or by convention)
        if let Some(fp) = file_path {
            attach_external_template_and_style(fp, &mut parsed)?;
        }

        let diags = validate_web_view(&parsed, source);
        if !diags.is_empty() {
            let msg = diags
                .into_iter()
                .map(|d| format!("[{}] line {}: {}", d.code, d.line, d.message))
                .collect::<Vec<_>>()
                .join("\n");
            return Err(msg);
        }

        if matches!(parsed.kind, ViewKind::View | ViewKind::Page) {
            if let Some(ref explicit) = parsed.route {
                let normalized = normalize_route_pattern(explicit);
                parsed.route_params = extract_route_params(&normalized);
                parsed.route = Some(normalized);
            } else if let Some(route) = inferred_route {
                parsed.route = Some(route);
                parsed.route_params = inferred_params;
            }
        }

        match parsed.kind {
            ViewKind::Component => {
                self.components.insert(parsed.name.clone(), parsed);
            }
            ViewKind::Layout => {
                self.layouts.insert(parsed.name.clone(), parsed);
            }
            ViewKind::View | ViewKind::Page => {
                self.views.push(parsed);
            }
        }
        Ok(())
    }

    /// Recursively loads all Kora Web UI files inside `root`:
    /// - Co-located Angular-style `.kora` + `.html` + `.css` bundles
    /// - Standalone pure `.html` files in `layouts/`, `components/`, `pages/`, `views/` (zero `.kora` boilerplate!)
    /// - Automatic file-system dynamic routes (`[id].page.html`, `[slug].page.kora`, `[...path].html`)
    pub fn register_directory(&mut self, root: &Path) -> Result<usize, String> {
        if root.join("assets").is_dir() {
            self.assets_dir = Some(root.join("assets"));
        }

        // Read optional site metadata from kora.toml
        if let Ok(toml_src) = fs::read_to_string(root.join("kora.toml")) {
            for line in toml_src.lines() {
                let t = line.trim();
                if let Some(v) = t.strip_prefix("name =") {
                    self.site_name
                        .get_or_insert_with(|| v.trim().trim_matches('"').to_string());
                } else if let Some(v) = t.strip_prefix("description =") {
                    self.site_summary
                        .get_or_insert_with(|| v.trim().trim_matches('"').to_string());
                } else if let Some(v) = t.strip_prefix("homepage =") {
                    self.default_origin
                        .get_or_insert_with(|| v.trim().trim_matches('"').to_string());
                }
            }
        }

        let mut kora_files = Vec::new();
        let mut html_files = Vec::new();
        collect_web_ui_files(root, &mut kora_files, &mut html_files);
        kora_files.sort();
        html_files.sort();

        // Track which HTML templates are already paired with a `.kora` companion file
        let mut claimed_html: HashSet<PathBuf> = HashSet::new();
        let mut count = 0usize;

        for file in &kora_files {
            let src = fs::read_to_string(file)
                .map_err(|e| format!("failed to read `{}`: {e}", file.display()))?;
            let (inferred_route, inferred_params) = infer_route_from_file_path(root, file);

            // Mark sibling or explicitly referenced HTML template as claimed
            if let Ok(preview) = parse_web_view(&src)
                && let Some(ref tp) = preview.template_path
                && let Some(parent) = file.parent()
            {
                claimed_html.insert(parent.join(tp));
            }
            for cand in sibling_html_candidates(file) {
                if cand.is_file() {
                    claimed_html.insert(cand);
                }
            }

            self.register_source_with_context(
                &src,
                Some(file),
                Some(inferred_route),
                inferred_params,
            )
            .map_err(|e| format!("{}: {e}", file.display()))?;
            count += 1;
        }

        // Default layout if the project defines exactly one layout (e.g., PortalLayout / AppLayout)
        let default_layout = if self.layouts.len() == 1 {
            self.layouts.keys().next().cloned()
        } else {
            None
        };

        // Pass 1 for standalone HTML: layouts & components first
        for html_file in &html_files {
            if claimed_html.contains(html_file) {
                continue;
            }
            let kind = infer_html_kind(root, html_file);
            if !matches!(kind, ViewKind::Layout | ViewKind::Component) {
                continue;
            }
            let raw = fs::read_to_string(html_file)
                .map_err(|e| format!("failed to read `{}`: {e}", html_file.display()))?;
            let mut parsed = parse_standalone_html_view(html_file, &raw, kind, None);
            attach_sibling_css(html_file, &mut parsed);
            match kind {
                ViewKind::Layout => {
                    self.layouts.insert(parsed.name.clone(), parsed);
                }
                ViewKind::Component => {
                    self.components.insert(parsed.name.clone(), parsed);
                }
                _ => {}
            }
            count += 1;
        }

        let resolved_default_layout = default_layout.or_else(|| {
            if self.layouts.len() == 1 {
                self.layouts.keys().next().cloned()
            } else {
                None
            }
        });

        // Pass 2 for standalone HTML: pages & views (zero `.kora` wrapper required!)
        for html_file in &html_files {
            if claimed_html.contains(html_file) {
                continue;
            }
            let kind = infer_html_kind(root, html_file);
            if matches!(kind, ViewKind::Layout | ViewKind::Component) {
                continue;
            }
            let raw = fs::read_to_string(html_file)
                .map_err(|e| format!("failed to read `{}`: {e}", html_file.display()))?;
            let mut parsed =
                parse_standalone_html_view(html_file, &raw, kind, resolved_default_layout.clone());
            attach_sibling_css(html_file, &mut parsed);

            let (inferred_route, inferred_params) = infer_route_from_file_path(root, html_file);
            if parsed.route.is_none() {
                parsed.route = Some(inferred_route);
                parsed.route_params = inferred_params;
            } else if let Some(ref r) = parsed.route {
                let norm = normalize_route_pattern(r);
                parsed.route_params = extract_route_params(&norm);
                parsed.route = Some(norm);
            }
            self.views.push(parsed);
            count += 1;
        }

        Ok(count)
    }

    /// Compiles and mounts all routes + SEO/GEO/LLM endpoints (`/sitemap.xml`, `/robots.txt`,
    /// `/llms.txt`, `/llms-full.txt`, `/manifest.webmanifest`, `/kora-ui/runtime.js`, `/kora-ui/live/:view`).
    pub fn build(self) -> (Router, KoraLiveBroadcaster) {
        let mut static_by_route = BTreeMap::new();
        let mut dynamic_by_route = BTreeMap::new();
        let mut channels = BTreeMap::new();

        for v in &self.views {
            let compiled = compile_web_view(v, &self.components, &self.layouts);
            let (tx, _) = broadcast::channel::<String>(128);
            channels.insert(compiled.slug.clone(), tx);
            if !v.route_params.is_empty()
                || compiled.route.contains(':')
                || compiled.route.contains('*')
            {
                dynamic_by_route.insert(compiled.route.clone(), v.clone());
            } else {
                static_by_route.insert(compiled.route.clone(), v.clone());
            }
        }

        let live_channels = Arc::new(channels);
        let broadcaster = KoraLiveBroadcaster {
            channels: Arc::clone(&live_channels),
        };

        let state = WebUiAppState {
            views_by_route: Arc::new(static_by_route),
            dynamic_views_by_route: Arc::new(dynamic_by_route),
            all_views: Arc::new(self.views),
            components: Arc::new(self.components),
            layouts: Arc::new(self.layouts),
            live_channels,
            assets_dir: self.assets_dir,
            site_name: self
                .site_name
                .unwrap_or_else(|| "Kora Web Application".to_string()),
            site_summary: self.site_summary.unwrap_or_else(|| {
                "Built with Kora Language & Clean Architecture Reactive Web UI.".to_string()
            }),
            default_origin: self
                .default_origin
                .unwrap_or_else(|| "https://www.kora-lang.org".to_string()),
        };

        let mut router = Router::new()
            .route("/kora-ui/runtime.js", get(serve_runtime_js))
            .route("/kora-ui/live/:view", get(serve_live_sse))
            .route("/sitemap.xml", get(serve_sitemap_xml))
            .route("/robots.txt", get(serve_robots_txt))
            .route("/llms.txt", get(serve_llms_txt))
            .route("/llms-full.txt", get(serve_llms_full_txt))
            .route("/manifest.webmanifest", get(serve_manifest))
            .route("/assets/*path", get(serve_static_asset));

        let static_routes: Vec<String> = state.views_by_route.keys().cloned().collect();
        for route in static_routes {
            let route_key = route.clone();
            router = router.route(
                &route,
                get(
                    move |State(st): State<WebUiAppState>, headers: HeaderMap| async move {
                        serve_static_view(&st, &route_key, &headers)
                    },
                ),
            );
        }

        let dynamic_routes: Vec<String> = state.dynamic_views_by_route.keys().cloned().collect();
        for route in dynamic_routes {
            let route_key = route.clone();
            router = router.route(
                &route,
                get(
                    move |State(st): State<WebUiAppState>,
                          headers: HeaderMap,
                          AxumPath(params): AxumPath<HashMap<String, String>>| async move {
                        serve_dynamic_view(&st, &route_key, params, &headers)
                    },
                ),
            );
        }

        if !state.views_by_route.contains_key("/")
            && let Some(first_route) = state.views_by_route.keys().next().cloned()
        {
            router = router.route(
                "/",
                get(
                    move |State(st): State<WebUiAppState>, headers: HeaderMap| async move {
                        serve_static_view(&st, &first_route, &headers)
                    },
                ),
            );
        }

        (router.with_state(state), broadcaster)
    }

    /// Returns the list of `(route, title)` pairs registered so far.
    pub fn registered_routes(&self) -> Vec<(String, String)> {
        self.views
            .iter()
            .map(|v| {
                let compiled = compile_web_view(v, &self.components, &self.layouts);
                (compiled.route, compiled.title)
            })
            .collect()
    }

    /// Binds a TCP listener on `addr` (e.g. `"127.0.0.1:8080"`) and serves all compiled views.
    pub async fn serve_on(self, addr: &str) -> Result<(), String> {
        let (router, _broadcaster) = self.build();
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| format!("failed to bind `{addr}`: {e}"))?;
        axum::serve(listener, router)
            .await
            .map_err(|e| format!("web server error: {e}"))
    }
}

/// Thread-safe handle to push real-time reactive variable updates from backend code to browsers via SSE.
#[derive(Clone)]
pub struct KoraLiveBroadcaster {
    channels: Arc<BTreeMap<String, broadcast::Sender<String>>>,
}

impl KoraLiveBroadcaster {
    /// Pushes a live reactive state update `{ key: value }` to all browsers viewing `view_slug`.
    pub fn push_state(&self, view_slug: &str, key: &str, value: Value) -> usize {
        if let Some(tx) = self.channels.get(view_slug) {
            let mut map = serde_json::Map::new();
            map.insert(key.to_string(), value);
            let payload = Value::Object(map).to_string();
            return tx.send(payload).unwrap_or(0);
        }
        0
    }
}

fn extract_geo_context(headers: &HeaderMap, default_origin: &str) -> RequestGeoContext {
    let get_hdr = |name: &str| -> String {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .unwrap_or("")
            .to_string()
    };

    let country = [
        "cf-ipcountry",
        "x-vercel-ip-country",
        "cloudfront-viewer-country",
        "x-geo-country",
    ]
    .iter()
    .map(|h| get_hdr(h))
    .find(|v| !v.is_empty())
    .unwrap_or_else(|| "GLOBAL".to_string());

    let region = ["x-geo-region", "cf-region", "x-vercel-ip-country-region"]
        .iter()
        .map(|h| get_hdr(h))
        .find(|v| !v.is_empty())
        .unwrap_or_default();

    let lang = get_hdr("accept-language")
        .split(',')
        .next()
        .unwrap_or("en")
        .split(';')
        .next()
        .unwrap_or("en")
        .trim()
        .to_string();

    let host_origin = {
        let host = get_hdr("x-forwarded-host");
        let host = if host.is_empty() {
            get_hdr("host")
        } else {
            host
        };
        let proto = get_hdr("x-forwarded-proto");
        if !host.is_empty() {
            let scheme = if !proto.is_empty() {
                proto
            } else if host.starts_with("127.0.0.1") || host.starts_with("localhost") {
                "http".to_string()
            } else {
                "https".to_string()
            };
            format!("{scheme}://{host}")
        } else {
            default_origin.to_string()
        }
    };

    RequestGeoContext {
        country,
        region,
        lang: if lang.is_empty() {
            "en".to_string()
        } else {
            lang
        },
        host_origin,
    }
}

fn serve_static_view(state: &WebUiAppState, route: &str, req_headers: &HeaderMap) -> Response {
    let Some(view) = state.views_by_route.get(route) else {
        return (StatusCode::NOT_FOUND, "Kora Web View Not Found").into_response();
    };
    let geo = extract_geo_context(req_headers, &state.default_origin);
    let compiled = compile_web_view_with_context(
        view,
        &state.components,
        &state.layouts,
        &BTreeMap::new(),
        &geo,
    );
    html_response_with_csp(compiled.html, &geo)
}

fn serve_dynamic_view(
    state: &WebUiAppState,
    route: &str,
    params: HashMap<String, String>,
    req_headers: &HeaderMap,
) -> Response {
    let Some(view) = state.dynamic_views_by_route.get(route) else {
        return (StatusCode::NOT_FOUND, "Kora Dynamic Route Not Found").into_response();
    };
    let geo = extract_geo_context(req_headers, &state.default_origin);
    let param_map: BTreeMap<String, String> = params.into_iter().collect();
    let compiled =
        compile_web_view_with_context(view, &state.components, &state.layouts, &param_map, &geo);
    html_response_with_csp(compiled.html, &geo)
}

fn html_response_with_csp(html: String, geo: &RequestGeoContext) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(STRICT_UI_CSP),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=0, must-revalidate"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::VARY,
        HeaderValue::from_static("Accept-Language, CF-IPCountry, X-Geo-Region"),
    );
    if let Ok(v) = HeaderValue::from_str(&geo.country) {
        headers.insert("x-kora-geo-country", v);
    }
    (StatusCode::OK, headers, Html(html)).into_response()
}

async fn serve_sitemap_xml(State(state): State<WebUiAppState>, headers: HeaderMap) -> Response {
    let geo = extract_geo_context(&headers, &state.default_origin);
    let xml = generate_sitemap_xml(&state.all_views, &geo.host_origin);
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    (StatusCode::OK, resp_headers, xml).into_response()
}

async fn serve_robots_txt(State(state): State<WebUiAppState>, headers: HeaderMap) -> Response {
    let geo = extract_geo_context(&headers, &state.default_origin);
    let txt = generate_robots_txt(&geo.host_origin);
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    (StatusCode::OK, resp_headers, txt).into_response()
}

async fn serve_llms_txt(State(state): State<WebUiAppState>, headers: HeaderMap) -> Response {
    let geo = extract_geo_context(&headers, &state.default_origin);
    let md = generate_llms_txt(
        &state.site_name,
        &state.site_summary,
        &state.all_views,
        &geo.host_origin,
    );
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/markdown; charset=utf-8"),
    );
    (StatusCode::OK, resp_headers, md).into_response()
}

async fn serve_llms_full_txt(State(state): State<WebUiAppState>, headers: HeaderMap) -> Response {
    let geo = extract_geo_context(&headers, &state.default_origin);
    let md = generate_llms_full_txt(&state.site_name, &state.all_views, &geo.host_origin);
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/markdown; charset=utf-8"),
    );
    (StatusCode::OK, resp_headers, md).into_response()
}

async fn serve_manifest(State(state): State<WebUiAppState>) -> Response {
    let manifest = serde_json::json!({
        "name": state.site_name,
        "short_name": state.site_name,
        "description": state.site_summary,
        "start_url": "/",
        "display": "standalone",
        "background_color": "#09090b",
        "theme_color": "#0047ff",
        "icons": [
            { "src": "/assets/logo.svg", "sizes": "any", "type": "image/svg+xml" }
        ]
    });
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/manifest+json; charset=utf-8"),
    );
    (StatusCode::OK, resp_headers, manifest.to_string()).into_response()
}

async fn serve_runtime_js() -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/javascript; charset=utf-8"),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=0, must-revalidate"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    (StatusCode::OK, headers, KORA_UI_RUNTIME_JS).into_response()
}

async fn serve_live_sse(
    State(state): State<WebUiAppState>,
    AxumPath(view): AxumPath<String>,
) -> Response {
    let Some(tx) = state.live_channels.get(&view) else {
        return (StatusCode::NOT_FOUND, "Unknown live view").into_response();
    };
    let rx = tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(data) => Some(Ok::<Event, Infallible>(Event::default().data(data))),
        Err(_) => None,
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

async fn serve_static_asset(
    State(state): State<WebUiAppState>,
    AxumPath(rel): AxumPath<String>,
) -> Response {
    let Some(ref assets_dir) = state.assets_dir else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if rel.contains("..") || rel.starts_with('/') {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let candidate = assets_dir.join(&rel);
    let Ok(bytes) = fs::read(&candidate) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let content_type = match candidate.extension().and_then(|e| e.to_str()) {
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    (StatusCode::OK, headers, bytes).into_response()
}

fn sibling_html_candidates(kora_file: &Path) -> Vec<PathBuf> {
    let Some(parent) = kora_file.parent() else {
        return Vec::new();
    };
    let fname = kora_file.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let stem = strip_ui_suffix(fname);
    let mut cands = Vec::new();
    if let Some(base) = fname.strip_suffix(".kora") {
        cands.push(parent.join(format!("{base}.html")));
    } else if let Some(base) = fname.strip_suffix(".kr") {
        cands.push(parent.join(format!("{base}.html")));
    }
    cands.push(parent.join(format!("{stem}.html")));
    cands
}

fn sibling_css_candidates(file: &Path) -> Vec<PathBuf> {
    let Some(parent) = file.parent() else {
        return Vec::new();
    };
    let fname = file.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let stem = strip_ui_suffix(fname);
    let mut cands = Vec::new();
    for ext in [".kora", ".kr", ".html"] {
        if let Some(base) = fname.strip_suffix(ext) {
            cands.push(parent.join(format!("{base}.css")));
        }
    }
    cands.push(parent.join(format!("{stem}.css")));
    cands
}

fn attach_external_template_and_style(
    kora_file: &Path,
    parsed: &mut ParsedWebView,
) -> Result<(), String> {
    let parent = kora_file.parent().unwrap_or_else(|| Path::new("."));

    // 1. HTML template: explicit `@template(...)` or automatic Angular-style sibling `.html`
    if let Some(ref tp) = parsed.template_path {
        let p = parent.join(tp);
        let html =
            fs::read_to_string(&p).map_err(|e| format!("failed to load @template(`{tp}`): {e}"))?;
        parsed.render_template = html;
    } else if parsed.render_template.trim().is_empty() {
        for cand in sibling_html_candidates(kora_file) {
            if cand.is_file() {
                let html = fs::read_to_string(&cand).map_err(|e| {
                    format!("failed to load sibling HTML `{}`: {e}", cand.display())
                })?;
                parsed.render_template = html;
                break;
            }
        }
    }

    // 2. CSS stylesheet: explicit `@style(...)` or automatic Angular-style sibling `.css`
    if let Some(ref sp) = parsed.style_path {
        let p = parent.join(sp);
        let css =
            fs::read_to_string(&p).map_err(|e| format!("failed to load @style(`{sp}`): {e}"))?;
        if !parsed.style.is_empty() {
            parsed.style.push('\n');
        }
        parsed.style.push_str(&css);
    } else {
        attach_sibling_css(kora_file, parsed);
    }

    Ok(())
}

fn attach_sibling_css(file: &Path, parsed: &mut ParsedWebView) {
    for cand in sibling_css_candidates(file) {
        if cand.is_file()
            && let Ok(css) = fs::read_to_string(&cand)
        {
            if !parsed.style.is_empty() {
                parsed.style.push('\n');
            }
            parsed.style.push_str(&css);
            break;
        }
    }
}

fn infer_html_kind(root: &Path, html_file: &Path) -> ViewKind {
    let fname = html_file
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if fname.ends_with(".layout.html") {
        return ViewKind::Layout;
    }
    if fname.ends_with(".component.html") {
        return ViewKind::Component;
    }
    if fname.ends_with(".view.html") {
        return ViewKind::View;
    }
    if fname.ends_with(".page.html") {
        return ViewKind::Page;
    }
    let rel = html_file.strip_prefix(root).unwrap_or(html_file);
    let first = rel
        .components()
        .next()
        .and_then(|c| c.as_os_str().to_str())
        .unwrap_or("");
    match first {
        "layouts" => ViewKind::Layout,
        "components" => ViewKind::Component,
        "views" => ViewKind::View,
        _ => ViewKind::Page,
    }
}

fn collect_web_ui_files(dir: &Path, kora_out: &mut Vec<PathBuf>, html_out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if s.starts_with('.')
            || s == "target"
            || s == "node_modules"
            || s == "assets"
            || s == "scripts"
        {
            continue;
        }
        if p.is_dir() {
            collect_web_ui_files(&p, kora_out, html_out);
        } else if is_web_view_path(&p) {
            kora_out.push(p);
        } else if is_web_html_template(&p) {
            html_out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn serves_angular_style_co_located_html_css_seo_geo_llm_sitemap_and_robots() {
        let tmp = std::env::temp_dir().join("kora_angular_style_seo_geo_llm_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("pages/items")).unwrap();

        // 1. Standalone pure HTML page (ZERO .kora file needed!)
        fs::write(
            tmp.join("pages/about.html"),
            "<title>About Kora</title><meta name=\"description\" content=\"Pure HTML page rendered by Kora\"><h1>About Kora</h1><p>Country: {{geoCountry}}</p>",
        )
        .unwrap();

        // 2. Angular-style co-located dynamic route: [id].page.kora + [id].page.html + [id].page.css
        fs::write(
            tmp.join("pages/items/[id].page.kora"),
            r#"
@title("Item {{id}} — Kora Store")
@description("Inspect item {{id}} live")
@geo("ES")
@llm("Dynamic product page for item {{id}}")
@schema("Product")
page ItemPage {
    state qty: Int = 1

    fn addOne() {
        qty = qty + 1
    }
}
"#,
        )
        .unwrap();
        fs::write(
            tmp.join("pages/items/[id].page.html"),
            "<article class=\"item-box\"><h1>Item #{{id}}</h1><p>Qty: {{qty}}</p><button @click=\"addOne\">+</button></article>",
        )
        .unwrap();
        fs::write(
            tmp.join("pages/items/[id].page.css"),
            ".item-box { border: 1px solid #0047ff; padding: 16px; }",
        )
        .unwrap();

        let mut reg = KoraViewRegistry::new().with_site_meta(
            "Kora Demo",
            "Kora Full-Stack Reactive Web Portal",
            "https://www.kora-lang.org",
        );
        reg.register_directory(&tmp).unwrap();
        let (app, _) = reg.build();

        // Standalone HTML page with Edge CF-IPCountry header
        let r_about = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/about")
                    .header("cf-ipcountry", "ES")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r_about.status(), StatusCode::OK);
        let about_html = String::from_utf8(
            axum::body::to_bytes(r_about.into_body(), 1024 * 64)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(about_html.contains("data-kora-text=\"geoCountry\">ES</span>"));
        assert!(about_html.contains("application/ld+json"));

        // Co-located [id].page.kora + .html + .css
        let r_item = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/items/sku-777")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r_item.status(), StatusCode::OK);
        let item_html = String::from_utf8(
            axum::body::to_bytes(r_item.into_body(), 1024 * 64)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(item_html.contains("<title>Item sku-777 — Kora Store</title>"));
        assert!(item_html.contains("data-kora-text=\"id\">sku-777</span>"));
        assert!(item_html.contains(".item-box { border: 1px solid #0047ff;"));
        assert!(item_html.contains("meta name=\"geo.region\" content=\"ES\""));
        assert!(item_html.contains(
            "meta name=\"ai-content-summary\" content=\"Dynamic product page for item sku-777\""
        ));

        // Automatic /sitemap.xml, /robots.txt, /llms.txt, /llms-full.txt
        for (uri, needle) in [
            ("/sitemap.xml", "<loc>https://www.kora-lang.org/about</loc>"),
            (
                "/robots.txt",
                "Sitemap: https://www.kora-lang.org/sitemap.xml",
            ),
            ("/llms.txt", "# Kora Demo"),
            ("/llms-full.txt", "About Kora"),
        ] {
            let resp = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK, "failed route {uri}");
            let txt = String::from_utf8(
                axum::body::to_bytes(resp.into_body(), 1024 * 64)
                    .await
                    .unwrap()
                    .to_vec(),
            )
            .unwrap();
            assert!(txt.contains(needle), "{uri} missing `{needle}`:\n{txt}");
        }

        let _ = fs::remove_dir_all(&tmp);
    }
}
