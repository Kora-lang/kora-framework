//! Security (Scheme Restriction, Timeout Protection Against Slowloris) & Reliability Tests for `kora-http-client`.

use kora_http_client::{HttpClient, RetryPolicy};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;

#[tokio::test]
async fn security_rejects_unsupported_schemes_and_enforces_strict_timeout_on_stalled_peer() {
    let client = HttpClient::new()
        .with_timeout(Duration::from_millis(80))
        .with_retry_policy(RetryPolicy {
            max_retries: 0,
            base_backoff_ms: 5,
        });

    // Reject file:// or ftp:// SSRF schemes
    assert!(client.get("file:///etc/passwd").send().await.is_err());
    assert!(client.get("ftp://127.0.0.1/secret").send().await.is_err());

    // Slowloris / stalled socket must time out promptly
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((_sock, _)) = listener.accept().await {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });

    let t0 = Instant::now();
    let err = client
        .get(format!("http://{addr}/hang"))
        .send()
        .await
        .unwrap_err();
    assert!(err.contains("timed out"));
    assert!(t0.elapsed() < Duration::from_secs(1));
}
