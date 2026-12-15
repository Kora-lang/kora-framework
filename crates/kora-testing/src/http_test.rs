//! In-Memory HTTP Integration Testing Client (`TestHttpClient`) and Mock Call Spy (`MockSpy`).
//!
//! Executes full HTTP requests against any `kora_http::KoraApp` or `Router` via `tower::ServiceExt::oneshot`
//! without binding TCP sockets, enabling fast, deterministic integration tests in CI.

use http::{Method, Request};
use http_body_util::BodyExt;
use kora_http::{KoraApp, Router};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

/// Captured HTTP response returned by `TestHttpClient`.
#[derive(Debug, Clone)]
pub struct TestHttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl TestHttpResponse {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|e| format!("response JSON parse failed: {e}"))
    }

    pub fn assert_status(&self, expected: u16) -> &Self {
        assert_eq!(
            self.status,
            expected,
            "expected HTTP status {expected}, got {} (body: {})",
            self.status,
            self.text()
        );
        self
    }

    pub fn assert_header_contains(&self, name: &str, expected_substr: &str) -> &Self {
        let key = name.to_ascii_lowercase();
        let actual = self
            .headers
            .get(&key)
            .unwrap_or_else(|| panic!("expected response header '{name}' to be present"));
        assert!(
            actual.contains(expected_substr),
            "header '{name}' = '{actual}' did not contain '{expected_substr}'"
        );
        self
    }

    pub fn assert_body_contains(&self, needle: &str) -> &Self {
        let txt = self.text();
        assert!(
            txt.contains(needle),
            "response body `{txt}` did not contain `{needle}`"
        );
        self
    }
}

/// Fluent in-memory HTTP test client exercising real Axum routes, extractors, and middleware.
#[derive(Clone)]
pub struct TestHttpClient {
    router: Router,
}

impl TestHttpClient {
    pub fn from_app(app: KoraApp) -> Self {
        Self {
            router: app.into_router(),
        }
    }

    pub fn from_router(router: Router) -> Self {
        Self { router }
    }

    pub fn request(&self, method: Method, uri: impl Into<String>) -> TestRequestBuilder<'_> {
        TestRequestBuilder {
            router: &self.router,
            method,
            uri: uri.into(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn get(&self, uri: impl Into<String>) -> TestRequestBuilder<'_> {
        self.request(Method::GET, uri)
    }

    pub fn post(&self, uri: impl Into<String>) -> TestRequestBuilder<'_> {
        self.request(Method::POST, uri)
    }

    pub fn put(&self, uri: impl Into<String>) -> TestRequestBuilder<'_> {
        self.request(Method::PUT, uri)
    }

    pub fn delete(&self, uri: impl Into<String>) -> TestRequestBuilder<'_> {
        self.request(Method::DELETE, uri)
    }
}

pub struct TestRequestBuilder<'a> {
    router: &'a Router,
    method: Method,
    uri: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl<'a> TestRequestBuilder<'a> {
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn bearer(self, token: &str) -> Self {
        self.header("authorization", format!("Bearer {token}"))
    }

    pub fn json<T: Serialize>(mut self, payload: &T) -> Self {
        self.headers
            .push(("content-type".to_string(), "application/json".to_string()));
        self.body = serde_json::to_vec(payload).expect("test JSON payload serialization failed");
        self
    }

    pub fn body(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        self.body = bytes.into();
        self
    }

    pub async fn send(self) -> TestHttpResponse {
        let mut req_builder = Request::builder().method(self.method).uri(&self.uri);
        for (k, v) in self.headers {
            req_builder = req_builder.header(k, v);
        }
        let req = req_builder
            .body(kora_http::Body::from(self.body))
            .expect("failed constructing test HTTP request");

        let resp = self
            .router
            .clone()
            .oneshot(req)
            .await
            .expect("in-memory router oneshot failed");

        let status = resp.status().as_u16();
        let mut headers = HashMap::new();
        for (k, v) in resp.headers() {
            if let Ok(s) = v.to_str() {
                headers.insert(k.as_str().to_ascii_lowercase(), s.to_string());
            }
        }
        let body_bytes = resp
            .into_body()
            .collect()
            .await
            .expect("failed collecting response body")
            .to_bytes()
            .to_vec();

        TestHttpResponse {
            status,
            headers,
            body: body_bytes,
        }
    }
}

/// Thread-safe call spy for verifying mock service invocations in unit & integration tests.
#[derive(Clone, Default)]
pub struct MockSpy {
    calls: Arc<Mutex<Vec<(String, String)>>>,
}

impl MockSpy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, method: impl Into<String>, arg_summary: impl Into<String>) {
        self.calls
            .lock()
            .unwrap()
            .push((method.into(), arg_summary.into()));
    }

    pub fn call_count(&self, method: &str) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|(m, _)| m == method)
            .count()
    }

    pub fn assert_called_times(&self, method: &str, expected: usize) {
        let actual = self.call_count(method);
        assert_eq!(
            actual, expected,
            "MockSpy expected '{method}' to be called {expected} time(s), got {actual}"
        );
    }

    pub fn assert_called_with(&self, method: &str, expected_arg: &str) {
        let found = self
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|(m, a)| m == method && a == expected_arg);
        assert!(
            found,
            "MockSpy expected call '{method}({expected_arg})' was never recorded"
        );
    }
}
