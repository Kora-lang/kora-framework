//! Built-in Testing Framework, Rich Assertions, and Structured Suite Runner for Kora.

pub mod http_test;
pub mod qa;
pub use http_test::{MockSpy, TestHttpClient, TestHttpResponse, TestRequestBuilder};
pub use qa::{
    FuzzReport, FuzzRunner, PropertyTester, SeededRng, SnapshotStore, StressReport, StressRunner,
};

use serde::Serialize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct TestCaseResult {
    pub name: String,
    pub passed: bool,
    pub duration_ms: u128,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TestSuiteReport {
    pub suite: String,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<TestCaseResult>,
}

/// Core assertion primitives for Kora unit and integration tests.
pub struct TestRunner;

impl TestRunner {
    pub fn assert_eq<T: PartialEq + std::fmt::Debug>(left: T, right: T, msg: &str) {
        if left != right {
            panic!("Assertion failed ({msg}): left={left:?}, right={right:?}");
        }
    }

    pub fn assert_ne<T: PartialEq + std::fmt::Debug>(left: T, right: T, msg: &str) {
        if left == right {
            panic!("Assertion failed ({msg}): values were unexpectedly equal ({left:?})");
        }
    }

    pub fn assert_true(cond: bool, msg: &str) {
        if !cond {
            panic!("Assertion failed ({msg}): expected true, got false");
        }
    }

    pub fn assert_false(cond: bool, msg: &str) {
        if cond {
            panic!("Assertion failed ({msg}): expected false, got true");
        }
    }

    pub fn assert_ok<T, E: std::fmt::Debug>(res: Result<T, E>, msg: &str) -> T {
        match res {
            Ok(v) => v,
            Err(e) => panic!("Assertion failed ({msg}): expected Ok, got Err({e:?})"),
        }
    }

    pub fn assert_err<T: std::fmt::Debug, E>(res: Result<T, E>, msg: &str) -> E {
        match res {
            Err(e) => e,
            Ok(v) => panic!("Assertion failed ({msg}): expected Err, got Ok({v:?})"),
        }
    }

    pub fn assert_some<T>(opt: Option<T>, msg: &str) -> T {
        match opt {
            Some(v) => v,
            None => panic!("Assertion failed ({msg}): expected Some, got None"),
        }
    }

    pub fn assert_none<T: std::fmt::Debug>(opt: Option<T>, msg: &str) {
        if let Some(v) = opt {
            panic!("Assertion failed ({msg}): expected None, got Some({v:?})");
        }
    }

    pub fn assert_contains(haystack: &str, needle: &str, msg: &str) {
        if !haystack.contains(needle) {
            panic!("Assertion failed ({msg}): `{haystack}` does not contain `{needle}`");
        }
    }

    pub fn assert_approx_eq(left: f64, right: f64, epsilon: f64, msg: &str) {
        if (left - right).abs() > epsilon {
            panic!("Assertion failed ({msg}): |{left} - {right}| exceeds epsilon {epsilon}");
        }
    }
}

/// Isolated test suite runner with guaranteed teardown execution and panic capture.
pub struct TestSuite {
    name: String,
    results: Vec<TestCaseResult>,
}

impl TestSuite {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            results: Vec::new(),
        }
    }

    pub fn run_case<F, T>(&mut self, case_name: impl Into<String>, test_fn: F, teardown: T)
    where
        F: FnOnce(),
        T: FnOnce(),
    {
        let start = Instant::now();
        let outcome = catch_unwind(AssertUnwindSafe(test_fn));
        // Teardown always runs even when a test assertion panics
        let _ = catch_unwind(AssertUnwindSafe(teardown));
        let duration_ms = start.elapsed().as_millis();

        match outcome {
            Ok(()) => self.results.push(TestCaseResult {
                name: case_name.into(),
                passed: true,
                duration_ms,
                error: None,
            }),
            Err(payload) => {
                let err_msg = if let Some(s) = payload.downcast_ref::<&str>() {
                    (*s).to_string()
                } else if let Some(s) = payload.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "test panicked with unknown payload".to_string()
                };
                self.results.push(TestCaseResult {
                    name: case_name.into(),
                    passed: false,
                    duration_ms,
                    error: Some(err_msg),
                });
            }
        }
    }

    pub fn report(&self) -> TestSuiteReport {
        let passed = self.results.iter().filter(|r| r.passed).count();
        let total = self.results.len();
        TestSuiteReport {
            suite: self.name.clone(),
            total,
            passed,
            failed: total - passed,
            results: self.results.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn assertions_and_suite_teardown_work_reliably() {
        TestRunner::assert_eq(2 + 2, 4, "math");
        TestRunner::assert_ne("a", "b", "distinct");
        TestRunner::assert_contains("kora-framework", "kora", "contains");
        TestRunner::assert_approx_eq(0.1 + 0.2, 0.3, 1e-9, "float epsilon");
        let val = TestRunner::assert_ok::<i32, &str>(Ok(42), "ok result");
        assert_eq!(val, 42);

        let cleaned = Arc::new(AtomicBool::new(false));
        let cleaned_clone = Arc::clone(&cleaned);

        let mut suite = TestSuite::new("orders");
        suite.run_case(
            "passing_case",
            || TestRunner::assert_true(true, "ok"),
            || {},
        );
        suite.run_case(
            "failing_case_still_runs_teardown",
            || TestRunner::assert_eq(1, 2, "intentional failure"),
            move || cleaned_clone.store(true, Ordering::SeqCst),
        );

        assert!(cleaned.load(Ordering::SeqCst));
        let report = suite.report();
        assert_eq!(report.total, 2);
        assert_eq!(report.passed, 1);
        assert_eq!(report.failed, 1);
    }

    #[tokio::test]
    async fn in_memory_http_test_client_and_mock_spy_work() {
        let spy = MockSpy::new();
        let spy_handler = spy.clone();
        let app = kora_http::KoraApp::new()
            .with_info("Test Service", "1.0.0")
            .post(
                "/api/v1/items",
                move |kora_http::Json(payload): kora_http::Json<serde_json::Value>| {
                    let s = spy_handler.clone();
                    async move {
                        s.record("create_item", payload["name"].as_str().unwrap_or(""));
                        kora_http::Json(serde_json::json!({ "created": payload["name"] }))
                    }
                },
            );

        let client = TestHttpClient::from_app(app);

        client
            .get("/health/live")
            .send()
            .await
            .assert_status(200)
            .assert_body_contains("ALIVE");

        client
            .get("/openapi.json")
            .send()
            .await
            .assert_status(200)
            .assert_body_contains("/api/v1/items");

        client
            .post("/api/v1/items")
            .bearer("tok_test")
            .json(&serde_json::json!({ "name": "widget" }))
            .send()
            .await
            .assert_status(200)
            .assert_body_contains("widget");

        spy.assert_called_times("create_item", 1);
        spy.assert_called_with("create_item", "widget");
    }
}
