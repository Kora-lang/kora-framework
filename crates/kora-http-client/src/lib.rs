//! Real Async Outbound HTTP/1.1 Client for Kora Backend Services.
//!
//! Built directly on `hyper` + `tokio::net::TcpStream` with zero unsafe code,
//! per-request timeouts, exponential backoff retries on `429`/`5xx`, and JSON helpers.

use http::{HeaderMap, HeaderName, HeaderValue, Method, Request, Uri};
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::time::Duration;
use tokio::net::TcpStream;

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_retries: usize,
    pub base_backoff_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 2,
            base_backoff_ms: 50,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn text(&self) -> Result<String, String> {
        String::from_utf8(self.body.clone()).map_err(|e| format!("non-UTF8 response body: {e}"))
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|e| format!("invalid JSON response body: {e}"))
    }
}

#[derive(Debug, Clone)]
pub struct HttpClient {
    timeout: Duration,
    retry_policy: RetryPolicy,
    default_headers: HashMap<String, String>,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    pub fn new() -> Self {
        let mut default_headers = HashMap::new();
        default_headers.insert("user-agent".to_string(), "kora-http-client/0.4".to_string());
        Self {
            timeout: Duration::from_secs(10),
            retry_policy: RetryPolicy::default(),
            default_headers,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    pub fn with_default_header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.default_headers
            .insert(name.into().to_ascii_lowercase(), value.into());
        self
    }

    pub fn request(&self, method: Method, url: impl Into<String>) -> RequestBuilder<'_> {
        RequestBuilder {
            client: self,
            method,
            url: url.into(),
            headers: self.default_headers.clone(),
            body: Vec::new(),
        }
    }

    pub fn get(&self, url: impl Into<String>) -> RequestBuilder<'_> {
        self.request(Method::GET, url)
    }

    pub fn post(&self, url: impl Into<String>) -> RequestBuilder<'_> {
        self.request(Method::POST, url)
    }

    pub fn put(&self, url: impl Into<String>) -> RequestBuilder<'_> {
        self.request(Method::PUT, url)
    }

    pub fn delete(&self, url: impl Into<String>) -> RequestBuilder<'_> {
        self.request(Method::DELETE, url)
    }

    async fn execute_once(
        &self,
        method: &Method,
        url: &str,
        headers: &HashMap<String, String>,
        body: &[u8],
    ) -> Result<HttpResponse, String> {
        let uri: Uri = url
            .parse()
            .map_err(|e| format!("invalid URL '{url}': {e}"))?;
        let scheme = uri.scheme_str().unwrap_or("http");
        if scheme != "http" {
            return Err(format!(
                "unsupported scheme '{scheme}': kora-http-client currently handles http:// endpoints directly"
            ));
        }
        let host = uri
            .host()
            .ok_or_else(|| format!("URL missing host: '{url}'"))?;
        let port = uri.port_u16().unwrap_or(80);
        let addr = format!("{host}:{port}");
        let path_and_query = uri
            .path_and_query()
            .map(|pq| pq.as_str())
            .unwrap_or("/");

        let fut = async move {
            let stream = TcpStream::connect(&addr)
                .await
                .map_err(|e| format!("TCP connect to {addr} failed: {e}"))?;
            let io = TokioIo::new(stream);
            let (mut sender, conn) = http1::handshake(io)
                .await
                .map_err(|e| format!("HTTP/1.1 handshake failed: {e}"))?;
            tokio::spawn(async move {
                let _ = conn.await;
            });

            let mut req_builder = Request::builder()
                .method(method.clone())
                .uri(path_and_query)
                .header(http::header::HOST, format!("{host}:{port}"));

            let mut hdr_map = HeaderMap::new();
            for (k, v) in headers {
                let name = HeaderName::from_bytes(k.as_bytes())
                    .map_err(|e| format!("invalid header name '{k}': {e}"))?;
                let val = HeaderValue::from_str(v)
                    .map_err(|e| format!("invalid header value for '{k}': {e}"))?;
                hdr_map.insert(name, val);
            }
            if let Some(map_mut) = req_builder.headers_mut() {
                map_mut.extend(hdr_map);
            }

            let req = req_builder
                .body(Full::new(Bytes::copy_from_slice(body)))
                .map_err(|e| format!("failed building HTTP request: {e}"))?;

            let resp = sender
                .send_request(req)
                .await
                .map_err(|e| format!("HTTP request failed: {e}"))?;

            let status = resp.status().as_u16();
            let mut resp_headers = HashMap::new();
            for (k, v) in resp.headers() {
                if let Ok(vs) = v.to_str() {
                    resp_headers.insert(k.as_str().to_ascii_lowercase(), vs.to_string());
                }
            }
            let collected = resp
                .into_body()
                .collect()
                .await
                .map_err(|e| format!("failed reading HTTP response body: {e}"))?;

            Ok(HttpResponse {
                status,
                headers: resp_headers,
                body: collected.to_bytes().to_vec(),
            })
        };

        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| format!("HTTP request to '{url}' timed out after {:?}", self.timeout))?
    }
}

pub struct RequestBuilder<'a> {
    client: &'a HttpClient,
    method: Method,
    url: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl<'a> RequestBuilder<'a> {
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers
            .insert(name.into().to_ascii_lowercase(), value.into());
        self
    }

    pub fn bearer_auth(self, token: &str) -> Self {
        self.header("authorization", format!("Bearer {token}"))
    }

    pub fn api_key(self, header_name: &str, key: &str) -> Self {
        self.header(header_name, key)
    }

    pub fn json<T: Serialize>(mut self, payload: &T) -> Result<Self, String> {
        let bytes =
            serde_json::to_vec(payload).map_err(|e| format!("JSON serialize failed: {e}"))?;
        self.headers
            .insert("content-type".to_string(), "application/json".to_string());
        self.body = bytes;
        Ok(self)
    }

    pub fn body_bytes(mut self, bytes: Vec<u8>) -> Self {
        self.body = bytes;
        self
    }

    /// Sends the request with exponential backoff retry on `429`/`502`/`503`/`504` and transport failures.
    pub async fn send(self) -> Result<HttpResponse, String> {
        let mut attempt = 0usize;
        loop {
            let outcome = self
                .client
                .execute_once(&self.method, &self.url, &self.headers, &self.body)
                .await;

            let retryable = match &outcome {
                Ok(resp) => matches!(resp.status, 429 | 502 | 503 | 504),
                Err(_) => true,
            };

            if !retryable || attempt >= self.client.retry_policy.max_retries {
                return outcome;
            }
            let delay_ms = self.client.retry_policy.base_backoff_ms * (1u64 << attempt);
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            attempt += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn performs_real_http_get_post_and_retries_on_503() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_srv = attempts.clone();

        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let counter = attempts_srv.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let resp = if req.starts_with("GET /flaky") {
                        let c = counter.fetch_add(1, Ordering::SeqCst);
                        if c == 0 {
                            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbusy".to_string()
                        } else {
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 13\r\nConnection: close\r\n\r\n{\"ok\":true}  ".to_string()
                        }
                    } else if req.starts_with("POST /echo") {
                        let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                        format!(
                            "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        )
                    } else {
                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                    };
                    let _ = socket.write_all(resp.as_bytes()).await;
                });
            }
        });

        let client = HttpClient::new()
            .with_timeout(Duration::from_secs(3))
            .with_retry_policy(RetryPolicy {
                max_retries: 2,
                base_backoff_ms: 10,
            });

        let resp = client
            .get(format!("http://{addr}/flaky"))
            .bearer_auth("tok_123")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status, 200);
        let parsed: serde_json::Value = resp.json().unwrap();
        assert_eq!(parsed["ok"], serde_json::json!(true));
        assert_eq!(attempts.load(Ordering::SeqCst), 2);

        let post = client
            .post(format!("http://{addr}/echo"))
            .json(&serde_json::json!({"service": "billing"}))
            .unwrap()
            .send()
            .await
            .unwrap();
        assert_eq!(post.status, 201);
        let echoed: serde_json::Value = post.json().unwrap();
        assert_eq!(echoed["service"], serde_json::json!("billing"));
    }
}
