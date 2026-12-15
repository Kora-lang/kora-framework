# Rule 13: Backend Libraries, Runtime Completeness & Anti-Stub Standards

---

## 1. Purpose & Authority
This rule governs all development, refactoring, and auditing of runtime crates under `crates/` (`kora-runtime`, `kora-http`, `kora-orm`, `kora-auth`, `kora-queue`, `kora-realtime`, `kora-observability`, `kora-testing`, `kora-profiler`, `kora-bench`, `kora-pkg`, and any newly introduced standard library crates).

Refer to `crates/BACKEND_MISSING_FEATURES_README.md` as the canonical inventory of missing backend capabilities and phased implementation priorities.

---

## 2. Strict Anti-Simulation & Zero-Fake-Implementation Laws
1. **No Fake Cryptography or Checksums**: Never ship arithmetic or placeholder hash simulations (such as `size * 7919` or custom ad-hoc hex token formats) where standard cryptographic primitives are expected. Use audited crates (`sha2`, `hmac`, `argon2`, `aes-gcm`, `ed25519-dalek`, `rand_core::OsRng`).
2. **Standards Compliance First**:
   - Authentication tokens MUST follow **RFC 7519** (3-part Base64URL `header.payload.signature` JWT) with constant-time signature verification and explicit `exp`/`nbf`/`iss` checks.
   - HTTP error envelopes MUST follow **RFC 7807** / consistent structured JSON with request correlation IDs.
   - Metrics exposition MUST support **Prometheus text format** (`Counter`, `Gauge`, `Histogram`, labels) and W3C `traceparent` propagation.
   - Dates and timestamps MUST use **RFC 3339 / ISO-8601** and IANA timezones.
   - Financial arithmetic MUST use fixed-point `Decimal` or integer minor units (`Int64` cents) — never IEEE-754 `f32`/`f64` for money.
3. **Explicit Distinction Between In-Memory Test Doubles and Production Drivers**:
   - In-memory implementations (`MemoryStorageDriver`, in-memory `QueueEngine`, `sqlite::memory:`) MUST be clearly named and documented as in-memory / test drivers — never presented as durable production PostgreSQL, MySQL, Redis, S3, or SMTP engines unless backed by real async network/disk I/O.
4. **Zero `unsafe` Code Across All Crates**:
   - Every crate MUST inherit `[lints] workspace = true` enforcing `unsafe_code = "forbid"`.
5. **No Silent Error Masking or `.unwrap()` on Runtime Paths**:
   - Production library methods MUST return `Result<T, E>` with typed, descriptive error enums. Never panic on invalid external input, network failures, malformed headers, poisoned locks, or missing environment variables.

---

## 3. Mandatory Quality Bar for Every Backend Crate
Before marking any crate or library feature as **Production Ready**, it MUST satisfy all seven gates:
1. **Real Implementation**: Backed by actual protocol/I/O logic (not a stub returning static strings or dropping data in RAM).
2. **Security Hardening**: Explicit input bounds, constant-time secret comparisons, CWE-22 path containment, SQL parameterization, CRLF stripping, and PII/secret redaction in logs.
3. **Concurrency & Cancellation Safety**: Non-blocking async I/O on Tokio, bounded queues/channels with backpressure, explicit timeouts, and graceful shutdown support.
4. **Deterministic Resource Limits**: Configurable max body sizes, pool limits, cache capacities, and retry backoff + jitter caps.
5. **Comprehensive Unit & Integration Tests**: Tests covering happy paths, malformed inputs, boundary limits, concurrency, and failure/rollback paths (`cargo test -p <crate>` passing with 0 warnings).
6. **Zero Compiler & Clippy Warnings**: Must pass `cargo clippy -p <crate> --all-targets` cleanly.
7. **Accurate Documentation**: `crates/README.md`, `crates/BACKEND_MISSING_FEATURES_README.md`, and `documentation/` MUST reflect only actually implemented and verified behavior — never advertise unbuilt drivers as ready.

---

## 4. Mandatory Workflow When Adding a New Backend Library or Feature
1. Check `crates/BACKEND_MISSING_FEATURES_README.md` to align with the established domain architecture and crate naming.
2. Inspect existing `crates/*/Cargo.toml` dependencies before adding new third-party crates; prefer workspace-shared, pure-Rust, `#![forbid(unsafe_code)]`-compatible dependencies.
3. Implement typed error enums, public traits (for clean Dependency Injection & mocking), and both a production driver and an isolated test double where applicable.
4. Add unit tests verifying edge cases, security invariants, and error contracts.
5. Run `cargo test -p <crate>` and `cargo clippy -p <crate>` and report actual execution results before marking the feature complete.
