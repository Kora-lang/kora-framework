# Kora Compiler & Runtime Workspace (`crates/`)

This directory houses the **33 modular**, `#![forbid(unsafe_code)]` Rust crates powering the **Kora Programming Language & Backend Platform** (`https://www.kora-lang.org/` | `https://github.com/Kora-lang/kora-framework`).

> For the complete, source-verified engineering gap audit and remaining external-infrastructure roadmap, read **[BACKEND_MISSING_FEATURES_README.md](./BACKEND_MISSING_FEATURES_README.md)**.

---

## Compilation Pipeline & Workspace Map

```text
Source (.kora / .kr)
       |
       v
 [kora-lexer] + [kora-span]  --> Token Stream
       |
       v
 [kora-parser]               --> Abstract Syntax Tree [kora-ast]
       |
       v
 [kora-hir]                  --> Lowering, Imports & Clean Architecture Guard (E5001-E5004)
       |
       v
 [kora-ty]                   --> Bidirectional Type Inference & Single-Null Verification
       |
       v
 [kora-ownership]            --> Ownership Analysis & DI Cycle Detection (E3001)
       |
       v
 [kora-codegen]              --> Verified Safe Rust Source (.kora-build/)
       |
       v
 Native Executable           --> [kora-runtime] + [kora-http] + [kora-orm] + [kora-auth]
                                 + [kora-crypto] + [kora-time] + [kora-money] + [kora-id]
                                 + [kora-config] + [kora-validate] + [kora-cache] + [kora-http-client]
```

---

## Workspace Crates Directory & Real Verified Status (33 Crates)

### Compiler & Tooling Crates (13)

| Crate | Purpose | Layer | Status |
| :--- | :--- | :--- | :--- |
| [`kora-span`](./kora-span/) | Source maps, byte spans, line/column indexing | Compiler Core | Implemented |
| [`kora-diagnostics`](./kora-diagnostics/) | Rich terminal diagnostic rendering (`E1001`-`E5004`) | Compiler Core | Implemented |
| [`kora-ast`](./kora-ast/) | Strongly-typed AST nodes (`model`, `class`, `enum`, `interface`) | Compiler Frontend | Implemented |
| [`kora-lexer`](./kora-lexer/) | UTF-8 tokenizer for `.kora` and `.kr` | Compiler Frontend | Implemented |
| [`kora-parser`](./kora-parser/) | Recursive-descent & Pratt expression parser with depth guard | Compiler Frontend | Implemented |
| [`kora-hir`](./kora-hir/) | High-Level IR, lexical scoping, architectural purity checker | Semantic Analysis | Implemented |
| [`kora-ty`](./kora-ty/) | Hindley-Milner static type inference & interface conformance | Semantic Analysis | Implemented |
| [`kora-ownership`](./kora-ownership/) | Escape analysis & circular DI detection | Semantic Analysis | Early / Evolving |
| [`kora-codegen`](./kora-codegen/) | Emits verified `#![forbid(unsafe_code)]` native Rust | Backend Codegen | Implemented |
| [`kora-pkg`](./kora-pkg/) | Package manifest (`kora.toml`) & SHA-256 lockfile solver | Tooling | Local Implemented |
| [`kora-fmt`](./kora-fmt/) | Canonical code formatter for `.kora` and `.kr` | Tooling | Implemented |
| [`kora-lsp`](./kora-lsp/) | JSON-RPC 2.0 Language Server Protocol daemon | Tooling | Implemented |
| [`kora-cli`](./kora-cli/) | Unified CLI driver (`kora`), real benchmarks & OpenAPI 3.1 synthesizer | Entrypoint | Implemented |

### Core Backend Platform, Runtime & Enterprise Crates (12)

| Crate | Purpose | Layer | Status |
| :--- | :--- | :--- | :--- |
| [`kora-backend`](./kora-backend/) | Unified Backend Platform: Type-safe `ServiceContainer` (Singleton/Transient/Scoped), Multi-Tenant `RequestContext`, Startup/LIFO Shutdown Lifecycle Hooks, `BackendApplication`, Graceful Shutdown | Backend Platform | Implemented |
| [`kora-events`](./kora-events/) | Typed `DomainEventEnvelope`, `EventBus`, Transactional `OutboxStore`, CQRS `CommandBus`/`QueryBus`, and `SagaOrchestrator` with automatic reverse-order compensating rollbacks | Enterprise Messaging | Implemented |
| [`kora-runtime`](./kora-runtime/) | Native collections, actors, streams, PDF/CSV/Excel, email/media, real `LocalDiskStorageDriver` with atomic writes, SHA-256 checksums & HMAC pre-signed URLs | Runtime | Implemented |
| [`kora-http`](./kora-http/) | Axum/Tokio HTTP engine, Route Groups, Controllers, Content Negotiation (JSON/XML/YAML/Text), RFC 7578 Multipart, Pagination/Filter/Sort, CSRF, Body Limits, HTTP ETag Cache, Multi-Method OpenAPI 3.1 + `/docs` Swagger UI, Graceful Shutdown | Web Subsystem | Implemented |
| [`kora-orm`](./kora-orm/) | Dialect SQL query builder, real `PgPool`/`MySqlPool`/file-SQLite WAL connections, `_kora_migrations` with SHA-256 drift check, `CursorPage<T>`, `DatabaseError` mapping, `Repository` trait, async `SqliteUnitOfWork` with nested savepoints | Data Subsystem | Implemented |
| [`kora-auth`](./kora-auth/) | Argon2id password hashing, RFC 7519 3-part Base64URL HS256 JWT (`alg` pinning), `ApiKeyManager`, OAuth 2.0 + OIDC + PKCE (`S256`), `SessionStore` (fixation rotation), RBAC & ABAC `PolicyEngine`/`RouteGuard` | Security Subsystem | Implemented |
| [`kora-queue`](./kora-queue/) | Async background job queue with `JobPriority`, delayed scheduling, exponential backoff, dedup keys, visibility timeout, cancellation, DLQ replay & 5-field `CronSchedule` | Async Subsystem | Implemented |
| [`kora-realtime`](./kora-realtime/) | Topic pub/sub hub, `ChannelAuthorizer`, room/presence state with heartbeat eviction, SSE framing & `SseReplayBuffer` (`Last-Event-ID`) | Realtime Subsystem | Implemented |
| [`kora-observability`](./kora-observability/) | Structured JSON logging (`LogLevel` + PII/secret redaction), Prometheus text exposition (Counters/Gauges/Histograms), `HealthRegistry`, W3C `TraceParent` & OTLP JSON `DistributedTracer` | Ops Subsystem | Implemented |
| [`kora-testing`](./kora-testing/) | 10 assertions, `TestSuite` with `catch_unwind` & teardown, in-memory HTTP `TestHttpClient` (`oneshot`), and `MockSpy` call verifier | Quality | Implemented |
| [`kora-profiler`](./kora-profiler/) | Execution `SpanProfiler` computing p50/p95/p99 latency percentiles, min/avg/max & JSON export | Performance | Implemented |
| [`kora-bench`](./kora-bench/) | Real statistical `BenchmarkHarness::run_sync` warmup + ops/sec/percentiles + `compare_baseline` regression detector | Performance | Implemented |

### Essential Backend Standard Library Crates (8 New)

| Crate | Purpose | Layer | Status |
| :--- | :--- | :--- | :--- |
| [`kora-crypto`](./kora-crypto/) | SHA-256/512, HMAC-SHA256/512, RFC 5869 HKDF-SHA256, RFC 2898 PBKDF2-HMAC-SHA256, OS CSPRNG, constant-time compare (`subtle`), Base64/Base64URL/Hex | Cryptography | Implemented |
| [`kora-time`](./kora-time/) | RFC 3339 / ISO-8601 `KoraDateTime`, fixed-offset timezone formatting, duration & business-day arithmetic, `Deadline`, injectable `Clock`/`FixedClock` | Date & Time | Implemented |
| [`kora-money`](./kora-money/) | Exact 128-bit fixed-point `Decimal` (Banker's Rounding), ISO-4217 `Money` (currency-safe ops, penny-exact `allocate`), double-entry `JournalTransaction` validator | Finance | Implemented |
| [`kora-id`](./kora-id/) | UUID v4, RFC 9562 time-ordered UUID v7, Crockford Base32 ULID, unbiased NanoID, 64-bit `SnowflakeGenerator`, Stripe-style `PrefixedId` | Identifiers | Implemented |
| [`kora-config`](./kora-config/) | Layered `ConfigStore` (defaults < TOML < `.env` < OS env), required-key validation, secret redaction, deterministic SHA-256 `FeatureFlags` rollouts | Configuration | Implemented |
| [`kora-validate`](./kora-validate/) | Declarative `Validator` & `ValidationReport` (RFC 5322 email, URL scheme pinning, IP, UUID, E.164 phone, IBAN Mod-97, Luhn card check, HTML escape) | Validation | Implemented |
| [`kora-cache`](./kora-cache/) | Bounded LRU+TTL `TtlCache` with tag-based bulk invalidation, async `Singleflight` stampede coalescer, `LeaseLockManager` with monotonic fencing tokens | Caching & Locks | Implemented |
| [`kora-http-client`](./kora-http-client/) | Async outbound HTTP/1.1 client over `hyper` + `tokio::net::TcpStream` with timeouts, exponential-backoff retries on `429`/`5xx`, Bearer/API-key auth & JSON codecs | Outbound HTTP | Implemented |

---

## Workspace-Wide Engineering Standards

- **Zero Unsafe Code**: Enforced workspace-wide via `[workspace.lints.rust] unsafe_code = "forbid"`.
- **Single-Null Principle**: `undefined` is rejected at compile time (`E2003` / `E2005`); only `null` and `Option<T>` exist.
- **Struct-Free Clean Architecture**: Pure `model` data records and stateful `class` services verified by `E5001`–`E5004`.
- **Anti-Stub Governance**: Governed strictly by [Rule 13 (`13-backend-libraries-and-completeness.md`)](../.agent/rules/13-backend-libraries-and-completeness.md) and tracked in [BACKEND_MISSING_FEATURES_README.md](./BACKEND_MISSING_FEATURES_README.md).
- **Verified Test Suite**: Run `cargo test --workspace` (**233 passing tests**, 0 failures across all **33/33** crates with dedicated `tests/security_and_perf.rs` suites; **0 Clippy warnings** under `cargo clippy --workspace --tests -- -D warnings`).
