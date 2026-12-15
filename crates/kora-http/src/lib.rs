//! High-Performance HTTP Engine for Kora built atop Axum, Tower, and Hyper.
//! Supports Zero-Config routing, route groups, validation, automatic OpenAPI 3.1 generation,
//! and RFC 7807 Centralized Global Error Handling with Panic Recovery.

pub mod api;
pub mod middleware;
pub mod networking;
pub mod web_ui;
pub use api::*;
pub use middleware::*;
pub use networking::*;
pub use web_ui::{KoraLiveBroadcaster, KoraViewRegistry};

use std::any::Any;
use std::collections::HashSet;
use std::future::Future;
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};

pub use axum::body::Body;
pub use axum::extract::{Path, Query, State};
pub use axum::handler::Handler;
pub use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
pub use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, head, options, patch, post, put};
pub use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tower_http::catch_panic::CatchPanicLayer;

/// RFC 7807 Detailed Validation Error Item
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationErrorItem {
    pub field: String,
    pub message: String,
}

/// Standardized API Error Payload
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub details: Vec<ValidationErrorItem>,
}

/// Standardized Universal API Response Envelope
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiErrorDetail>,
    pub request_id: String,
    pub timestamp: i64,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T, request_id: impl Into<String>) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            request_id: request_id.into(),
            timestamp: current_timestamp(),
        }
    }
}

/// Centralized Typed Domain & HTTP Errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    ValidationFailed(Vec<ValidationErrorItem>),
    InternalServerError(String),
}

impl ApiError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::ValidationFailed(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::InternalServerError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn error_code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::ValidationFailed(_) => "VALIDATION_FAILED",
            Self::InternalServerError(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::BadRequest(msg)
            | Self::Unauthorized(msg)
            | Self::Forbidden(msg)
            | Self::NotFound(msg)
            | Self::Conflict(msg)
            | Self::InternalServerError(msg) => msg.clone(),
            Self::ValidationFailed(items) => {
                format!("Validation failed with {} field error(s)", items.len())
            }
        }
    }

    pub fn to_envelope(&self, request_id: impl Into<String>) -> ApiResponse<()> {
        let details = match self {
            Self::ValidationFailed(items) => items.clone(),
            _ => Vec::new(),
        };

        ApiResponse {
            success: false,
            data: None,
            error: Some(ApiErrorDetail {
                code: self.error_code().to_string(),
                message: self.message(),
                details,
            }),
            request_id: request_id.into(),
            timestamp: current_timestamp(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let envelope = self.to_envelope("req_err");
        (status, Json(envelope)).into_response()
    }
}

/// Returns current Unix epoch in seconds.
fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

/// Fallback panic handler producing safe RFC 7807 500 response without leaking internal traces.
fn handle_panic(_err: Box<dyn Any + Send + 'static>) -> Response {
    let envelope = ApiResponse::<()> {
        success: false,
        data: None,
        error: Some(ApiErrorDetail {
            code: "INTERNAL_SERVER_ERROR".to_string(),
            message: "An unexpected internal server error occurred".to_string(),
            details: Vec::new(),
        }),
        request_id: "req_panic".to_string(),
        timestamp: current_timestamp(),
    };
    (StatusCode::INTERNAL_SERVER_ERROR, Json(envelope)).into_response()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteInfo {
    pub method: String,
    pub path: String,
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

pub struct KoraApp {
    title: String,
    version: String,
    router: Router,
    routes: Vec<RouteInfo>,
    seen: HashSet<(String, String)>,
}

impl Default for KoraApp {
    fn default() -> Self {
        Self {
            title: "Kora Application API".to_string(),
            version: "1.0.0".to_string(),
            router: Router::new(),
            routes: Vec::new(),
            seen: HashSet::new(),
        }
    }
}

impl KoraApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_info(mut self, title: impl Into<String>, version: impl Into<String>) -> Self {
        self.title = title.into();
        self.version = version.into();
        self
    }

    fn record_route(&mut self, method: &str, path: &str, tag: Option<String>) {
        let key = (method.to_string(), path.to_string());
        assert!(
            self.seen.insert(key),
            "route conflict detected: {method} {path} is already registered"
        );
        self.routes.push(RouteInfo {
            method: method.to_string(),
            path: path.to_string(),
            summary: None,
            tag,
        });
    }

    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("GET", path, None);
        self.router = self.router.route(path, get(handler));
        self
    }

    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("POST", path, None);
        self.router = self.router.route(path, post(handler));
        self
    }

    pub fn put<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("PUT", path, None);
        self.router = self.router.route(path, put(handler));
        self
    }

    pub fn patch<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("PATCH", path, None);
        self.router = self.router.route(path, patch(handler));
        self
    }

    pub fn delete<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("DELETE", path, None);
        self.router = self.router.route(path, delete(handler));
        self
    }

    pub fn head<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("HEAD", path, None);
        self.router = self.router.route(path, head(handler));
        self
    }

    pub fn options<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.record_route("OPTIONS", path, None);
        self.router = self.router.route(path, options(handler));
        self
    }

    /// Registers a prefixed group of routes (supports nested groups & conflict checking).
    pub fn group<F>(mut self, prefix: &str, configure: F) -> Self
    where
        F: FnOnce(RouteGroup) -> RouteGroup,
    {
        let grp = configure(RouteGroup::new(prefix));
        for r in grp.routes {
            let key = (r.method.clone(), r.path.clone());
            assert!(
                self.seen.insert(key),
                "route conflict detected: {} {} is already registered",
                r.method,
                r.path
            );
            self.routes.push(r);
        }
        self.router = self.router.merge(grp.router);
        self
    }

    /// Mounts a cohesive `Controller` implementation under its declared base path and OpenAPI tag.
    pub fn controller<C: Controller>(mut self, ctrl: C) -> Self {
        let base = ctrl.base_path().to_string();
        let tag = ctrl.tag().to_string();
        let grp = ctrl.register(RouteGroup::new(base).with_tag(tag));
        for r in grp.routes {
            let key = (r.method.clone(), r.path.clone());
            assert!(
                self.seen.insert(key),
                "route conflict detected: {} {} is already registered",
                r.method,
                r.path
            );
            self.routes.push(r);
        }
        self.router = self.router.merge(grp.router);
        self
    }

    /// Registers a custom 404 fallback handler.
    pub fn fallback<H, T>(mut self, handler: H) -> Self
    where
        H: axum::handler::Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.fallback(handler);
        self
    }

    pub fn routes(&self) -> &[RouteInfo] {
        &self.routes
    }

    pub fn into_router(self) -> Router {
        let openapi_json = self.generate_openapi_spec();
        let docs_title = self.title.clone();
        let swagger_html = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"/><title>{docs_title} — Swagger UI</title>\
             <link rel=\"stylesheet\" href=\"https://unpkg.com/swagger-ui-dist@5/swagger-ui.css\"/></head>\
             <body><div id=\"swagger-ui\"></div>\
             <script src=\"https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js\"></script>\
             <script>SwaggerUIBundle({{url:'/openapi.json',dom_id:'#swagger-ui'}});</script></body></html>"
        );
        self.router
            .route(
                "/openapi.json",
                get(|| async move {
                    Json(serde_json::from_str::<serde_json::Value>(&openapi_json).unwrap())
                }),
            )
            .route("/docs", get(move || async move { Html(swagger_html) }))
            .route(
                "/health",
                get(|| async {
                    Json(serde_json::json!({
                        "status": "UP",
                        "framework": "Kora",
                        "version": env!("CARGO_PKG_VERSION")
                    }))
                }),
            )
            .route(
                "/health/live",
                get(|| async { Json(serde_json::json!({ "status": "ALIVE" })) }),
            )
            .route(
                "/health/ready",
                get(|| async { Json(serde_json::json!({ "status": "READY" })) }),
            )
            .layer(CatchPanicLayer::custom(handle_panic))
    }

    pub async fn listen(self, addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
        let app = self.into_router();
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
        Ok(())
    }

    /// Starts the HTTP server and drains in-flight requests cleanly when `shutdown` completes.
    pub async fn listen_with_shutdown<F>(
        self,
        addr: SocketAddr,
        shutdown: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let app = self.into_router();
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown)
            .await?;
        Ok(())
    }

    pub fn generate_openapi_spec(&self) -> String {
        let mut paths_obj = serde_json::Map::new();

        for r in &self.routes {
            // Convert Axum `:param` segments into OpenAPI `{param}` syntax and extract path params
            let mut params = Vec::new();
            let openapi_path: String = r
                .path
                .split('/')
                .map(|seg| {
                    if let Some(name) = seg.strip_prefix(':') {
                        params.push(serde_json::json!({
                            "name": name,
                            "in": "path",
                            "required": true,
                            "schema": { "type": "string" }
                        }));
                        format!("{{{name}}}")
                    } else {
                        seg.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("/");

            let mut method_obj = serde_json::Map::new();
            method_obj.insert(
                "summary".into(),
                serde_json::Value::String(
                    r.summary
                        .clone()
                        .unwrap_or_else(|| format!("{} {}", r.method, openapi_path)),
                ),
            );
            if let Some(tag) = &r.tag {
                method_obj.insert("tags".into(), serde_json::json!([tag]));
            }
            if !params.is_empty() {
                method_obj.insert("parameters".into(), serde_json::Value::Array(params));
            }
            method_obj.insert(
                "responses".into(),
                serde_json::json!({
                    "200": { "description": "Successful operation" },
                    "400": { "description": "Invalid input / Bad Request" },
                    "404": { "description": "Resource not found" },
                    "422": { "description": "Validation failed" },
                    "500": { "description": "Internal server error" }
                }),
            );

            let entry = paths_obj
                .entry(openapi_path)
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if let Some(map) = entry.as_object_mut() {
                map.insert(
                    r.method.to_lowercase(),
                    serde_json::Value::Object(method_obj),
                );
            }
        }

        let doc = serde_json::json!({
            "openapi": "3.1.0",
            "info": {
                "title": self.title,
                "version": self.version,
                "description": "Compiled High-Performance API generated by Kora Backend Platform"
            },
            "paths": paths_obj
        });

        serde_json::to_string_pretty(&doc).unwrap()
    }
}

/// Request Field Validation
pub struct Validator;

impl Validator {
    pub fn validate_email(email: &str) -> Result<(), &'static str> {
        if email.contains('@') && email.contains('.') && email.len() >= 5 {
            Ok(())
        } else {
            Err("must be a valid email address")
        }
    }

    pub fn validate_min_len(val: &str, min: usize) -> Result<(), &'static str> {
        if val.chars().count() >= min {
            Ok(())
        } else {
            Err("value does not meet minimum length requirement")
        }
    }

    pub fn validate_range(val: i64, min: i64, max: i64) -> Result<(), &'static str> {
        if val >= min && val <= max {
            Ok(())
        } else {
            Err("numeric value out of allowable range")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_api_error_response_envelope() {
        let err = ApiError::NotFound("User #99 was not found".into());
        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(err.error_code(), "NOT_FOUND");

        let envelope = err.to_envelope("req_test_123");
        assert!(!envelope.success);
        assert_eq!(envelope.request_id, "req_test_123");
        assert_eq!(
            envelope.error.as_ref().unwrap().message,
            "User #99 was not found"
        );
    }

    #[test]
    fn validates_validation_failed_envelope() {
        let items = vec![
            ValidationErrorItem {
                field: "email".into(),
                message: "must be a valid email".into(),
            },
            ValidationErrorItem {
                field: "password".into(),
                message: "must be at least 8 chars".into(),
            },
        ];
        let err = ApiError::ValidationFailed(items);
        assert_eq!(err.status_code(), StatusCode::UNPROCESSABLE_ENTITY);

        let envelope = err.to_envelope("req_test_456");
        assert_eq!(envelope.error.as_ref().unwrap().details.len(), 2);
    }

    #[test]
    fn validates_email_validator() {
        assert!(Validator::validate_email("user@example.com").is_ok());
        assert!(Validator::validate_email("invalid-email").is_err());
    }

    #[test]
    fn groups_controllers_openapi_multimethod_and_content_negotiation() {
        struct UsersController;
        impl Controller for UsersController {
            fn base_path(&self) -> &str {
                "/api/v1/users"
            }
            fn tag(&self) -> &str {
                "users"
            }
            fn register(self, group: RouteGroup) -> RouteGroup {
                group
                    .get("/", || async { "list" })
                    .post("/", || async { "create" })
                    .get("/:id", || async { "one" })
            }
        }

        let app = KoraApp::new()
            .with_info("Billing API", "2.0.0")
            .controller(UsersController);
        let spec: serde_json::Value = serde_json::from_str(&app.generate_openapi_spec()).unwrap();
        let users_path = &spec["paths"]["/api/v1/users"];
        assert!(users_path.get("get").is_some());
        assert!(users_path.get("post").is_some());
        assert!(spec["paths"]["/api/v1/users/{id}"]["get"]["parameters"].is_array());

        let fmt = ContentNegotiator::negotiate(Some("text/plain;q=0.5, application/xml;q=0.9"));
        assert_eq!(fmt, MediaFormat::Xml);
        let xml = ContentNegotiator::serialize(&serde_json::json!({"ok": true}), fmt);
        assert!(xml.contains("<ok>true</ok>"));
        let yaml = ContentNegotiator::serialize(
            &serde_json::json!({"name": "kora", "version": 2}),
            MediaFormat::Yaml,
        );
        assert!(yaml.contains("name: \"kora\""));
    }

    #[test]
    fn multipart_csrf_pagination_and_http_cache_work() {
        let body = b"--b123\r\nContent-Disposition: form-data; name=\"file\"; filename=\"../../evil.txt\"\r\nContent-Type: text/plain\r\n\r\nhello world\r\n--b123--\r\n";
        let parts = parse_multipart("multipart/form-data; boundary=b123", body, 1024).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].filename.as_deref(), Some("evil.txt"));
        assert_eq!(parts[0].data, b"hello world");

        let csrf = CsrfProtector::new(b"secret-key");
        let tok = csrf.issue_token("sess-1", "nonce-1");
        assert!(csrf.validate("GET", "sess-1", None, None).is_ok());
        assert!(
            csrf.validate("POST", "sess-1", Some(&tok), Some(&tok))
                .is_ok()
        );
        assert!(
            csrf.validate("POST", "sess-1", Some(&tok), Some("wrong"))
                .is_err()
        );

        let sorts = SortSpec::parse_list("-created_at,name", &["created_at", "name"]).unwrap();
        assert_eq!(sorts[0].direction, SortDirection::Desc);
        let filter = FilterSpec::parse("status:eq:paid", &["status"]).unwrap();
        assert_eq!(filter.op, FilterOp::Eq);
        let page = PageResponse::new(vec![1, 2], PageRequest::new(1, 2), 5);
        assert_eq!(page.total_pages, 3);
        assert!(page.has_next);

        let cache = HttpResponseCache::new();
        let etag = cache.put(
            "GET:/items",
            200,
            "application/json",
            b"[]".to_vec(),
            std::time::Duration::from_secs(30),
        );
        assert!(cache.matches_etag("GET:/items", &etag));
    }
}
