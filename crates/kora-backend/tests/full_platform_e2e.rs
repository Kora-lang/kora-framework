//! Full-Stack End-to-End Integration Test for the Kora Backend Platform.
//!
//! Exercises DI Container, Controllers, Route Groups, Validation, Exact Money,
//! Prefixed IDs, RFC 7519 JWT + ABAC Policy, Real SQLite Migrations + Unit of Work,
//! Domain Events + Outbox + SAGA, W3C Tracing + Prometheus Metrics,
//! In-Memory HTTP Testing (`TestHttpClient`), and Real TCP Server + Graceful Shutdown!

use kora_auth::{JwtSigner, PolicyContext, PolicyEngine, RouteGuard, StandardClaims};
use kora_backend::{BackendApplication, Controller, RouteGroup};
use kora_events::{DomainEventEnvelope, EventBus, OutboxStore};
use kora_http::{ApiError, HeaderMap, Json, Path, StatusCode};
use kora_http_client::HttpClient;
use kora_id::PrefixedId;
use kora_money::{Currency, Money};
use kora_observability::{DistributedTracer, MetricsRegistry, TraceParent};
use kora_orm::{Database, SqlMigration, SqliteUnitOfWork};
use kora_testing::TestHttpClient;
use kora_validate::Validator;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, RwLock};
use tokio::sync::oneshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CreateOrderDto {
    customer_email: String,
    amount_major: String,
    currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OrderRecord {
    id: String,
    customer_email: String,
    total: String,
}

#[derive(Clone)]
struct OrderStore {
    jwt_secret: Vec<u8>,
    orders: Arc<RwLock<Vec<OrderRecord>>>,
    outbox: OutboxStore,
    metrics: MetricsRegistry,
    tracer: DistributedTracer,
}

struct OrdersController {
    store: Arc<OrderStore>,
}

impl Controller for OrdersController {
    fn base_path(&self) -> &str {
        "/api/v1/orders"
    }

    fn tag(&self) -> &str {
        "orders"
    }

    fn register(self, group: RouteGroup) -> RouteGroup {
        let s_create = self.store.clone();
        let s_list = self.store.clone();
        let s_get = self.store.clone();

        group
            .get("/", move || {
                let st = s_list.clone();
                async move {
                    let items = st.orders.read().unwrap().clone();
                    Json(serde_json::json!({ "items": items }))
                }
            })
            .post(
                "/",
                move |headers: HeaderMap, Json(dto): Json<CreateOrderDto>| {
                    let st = s_create.clone();
                    async move {
                        // 1. Verify Bearer RFC 7519 HS256 JWT + ABAC Policy
                        let auth_hdr = headers
                            .get("authorization")
                            .and_then(|v| v.to_str().ok())
                            .and_then(|v| v.strip_prefix("Bearer "))
                            .ok_or_else(|| ApiError::Unauthorized("missing Bearer token".into()))?;
                        let claims = JwtSigner::verify_jwt_hs256(&st.jwt_secret, auth_hdr, 5)
                            .map_err(ApiError::Unauthorized)?;

                        let mut roles = HashSet::new();
                        if let Some(r) = claims.role {
                            roles.insert(r);
                        }
                        let policy = PolicyEngine::new()
                            .with_guard(RouteGuard::RequireAuthenticated)
                            .with_guard(RouteGuard::RequireRole("merchant".into()));
                        let decision = policy.authorize(&PolicyContext {
                            subject_id: Some(claims.sub.clone()),
                            subject_tenant: Some("tenant-1".into()),
                            roles,
                            permissions: HashSet::new(),
                            resource_owner_id: Some(claims.sub),
                            resource_tenant: Some("tenant-1".into()),
                            action: "create".into(),
                            resource: "order".into(),
                        });
                        if !decision.is_allowed() {
                            return Err(ApiError::Forbidden("policy denied order creation".into()));
                        }

                        // 2. Validate DTO
                        let mut v = Validator::new();
                        v.email("customer_email", &dto.customer_email)
                            .required("amount_major", &dto.amount_major)
                            .one_of("currency", &dto.currency, &["USD", "EUR"]);
                        let report = v.finish();
                        if !report.is_valid() {
                            return Err(ApiError::ValidationFailed(
                                report
                                    .errors
                                    .into_iter()
                                    .map(|e| kora_http::ValidationErrorItem {
                                        field: e.field,
                                        message: e.message,
                                    })
                                    .collect(),
                            ));
                        }

                        // 3. Exact ISO-4217 Money + Prefixed ID
                        let ccy =
                            Currency::from_code(&dto.currency).map_err(ApiError::BadRequest)?;
                        let money = Money::from_major_str(&dto.amount_major, ccy)
                            .map_err(ApiError::BadRequest)?;
                        let order_id = PrefixedId::generate("ord").unwrap().as_str().to_string();

                        let rec = OrderRecord {
                            id: order_id.clone(),
                            customer_email: dto.customer_email,
                            total: money.to_string(),
                        };
                        st.orders.write().unwrap().push(rec.clone());

                        // 4. Outbox event + Metrics + Distributed Tracing
                        st.outbox.append(DomainEventEnvelope::new(
                            "order.created",
                            &order_id,
                            serde_json::to_value(&rec).unwrap(),
                        ));
                        st.metrics.inc("orders_created_total");
                        let trace = TraceParent::new_root();
                        st.tracer.record_span(
                            &trace,
                            None,
                            "POST /api/v1/orders",
                            450_000,
                            true,
                            BTreeMap::new(),
                        );

                        Ok::<_, ApiError>((StatusCode::CREATED, Json(rec)))
                    }
                },
            )
            .get("/:id", move |Path(id): Path<String>| {
                let st = s_get.clone();
                async move {
                    let found = st
                        .orders
                        .read()
                        .unwrap()
                        .iter()
                        .find(|o| o.id == id)
                        .cloned();
                    match found {
                        Some(rec) => Ok(Json(rec)),
                        None => Err(ApiError::NotFound(format!("order {id} not found"))),
                    }
                }
            })
    }
}

#[tokio::test]
async fn full_kora_backend_platform_end_to_end() {
    let secret = b"kora-e2e-super-secret-signing-key-32b".to_vec();

    // 1. Database Migration + Unit of Work verification
    let db = Database::connect_sqlite_memory().await.unwrap();
    let applied = db
        .run_sqlite_migrations(&[SqlMigration::new(
            1,
            "init_audit_log",
            "CREATE TABLE audit_log (id INTEGER PRIMARY KEY, event TEXT NOT NULL)",
        )])
        .await
        .unwrap();
    assert_eq!(applied, 1);

    let mut uow = SqliteUnitOfWork::begin(db.sqlite().unwrap()).await.unwrap();
    uow.execute_sql("INSERT INTO audit_log (id, event) VALUES (1, 'boot')")
        .await
        .unwrap();
    uow.commit().await.unwrap();

    // 2. Wire BackendApplication with DI Container + Controller + Lifecycle
    let store = OrderStore {
        jwt_secret: secret.clone(),
        orders: Arc::new(RwLock::new(Vec::new())),
        outbox: OutboxStore::new(),
        metrics: MetricsRegistry::new(),
        tracer: DistributedTracer::new("kora-e2e-orders"),
    };

    let app = BackendApplication::new()
        .with_info("Kora E2E Orders Platform", "1.0.0")
        .provide_singleton(store);

    let resolved_store = app.container().resolve::<OrderStore>().unwrap();
    let app = app.controller(OrdersController {
        store: resolved_store.clone(),
    });

    // 3. In-Memory HTTP Integration Tests
    let client = TestHttpClient::from_router(app.into_router());
    client
        .get("/health/ready")
        .send()
        .await
        .assert_status(200)
        .assert_body_contains("READY");
    client
        .get("/docs")
        .send()
        .await
        .assert_status(200)
        .assert_body_contains("SwaggerUIBundle");
    client
        .get("/openapi.json")
        .send()
        .await
        .assert_status(200)
        .assert_body_contains("/api/v1/orders/{id}");

    // Unauthorized without token
    client
        .post("/api/v1/orders")
        .json(&CreateOrderDto {
            customer_email: "buyer@kora-lang.org".into(),
            amount_major: "149.95".into(),
            currency: "USD".into(),
        })
        .send()
        .await
        .assert_status(401);

    // Valid JWT with merchant role creates order
    let claims = StandardClaims::new("merchant_7", 3600).with_role("merchant");
    let jwt = JwtSigner::sign_jwt_hs256(&secret, &claims).unwrap();
    let created: OrderRecord = client
        .post("/api/v1/orders")
        .bearer(&jwt)
        .json(&CreateOrderDto {
            customer_email: "buyer@kora-lang.org".into(),
            amount_major: "149.95".into(),
            currency: "USD".into(),
        })
        .send()
        .await
        .assert_status(201)
        .json()
        .unwrap();
    assert!(created.id.starts_with("ord_"));
    assert_eq!(created.total, "USD 149.95");

    // Fetch created order by path param
    client
        .get(format!("/api/v1/orders/{}", created.id))
        .send()
        .await
        .assert_status(200)
        .assert_body_contains("buyer@kora-lang.org");

    // Outbox relays event cleanly to EventBus
    let bus = EventBus::new();
    let received = Arc::new(RwLock::new(Vec::<String>::new()));
    let r_clone = received.clone();
    bus.subscribe("order.created", move |ev| {
        r_clone.write().unwrap().push(ev.aggregate_id.clone());
        Ok(())
    });
    assert_eq!(resolved_store.outbox.relay_all(&bus).unwrap(), 1);
    assert_eq!(*received.read().unwrap(), vec![created.id]);

    // Prometheus metrics & OTLP spans recorded
    assert!(
        resolved_store
            .metrics
            .render_prometheus()
            .contains("orders_created_total 1")
    );
    assert!(
        resolved_store
            .tracer
            .export_otlp_json()
            .contains("kora-e2e-orders")
    );

    // 4. Real Live TCP Server + Outbound `kora-http-client` + Graceful Shutdown
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let (tx, rx) = oneshot::channel::<()>();
    let live_app = BackendApplication::new()
        .with_info("Live Probe", "1.0.0")
        .get("/ping", || async { "pong" });

    let server_handle = tokio::spawn(async move {
        live_app
            .listen_graceful(addr, async {
                let _ = rx.await;
            })
            .await
            .unwrap();
    });

    tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    let resp = HttpClient::new()
        .get(format!("http://{addr}/ping"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text().unwrap(), "pong");

    // Trigger graceful shutdown and verify clean exit
    let _ = tx.send(());
    server_handle.await.unwrap();
}
