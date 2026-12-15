# Kora

<p align="center">
  <img src="integrations/vscode/icon.svg" width="100" height="100" alt="Kora Logo" />
</p>

<p align="center">
  <strong>Write Less. Build Faster. Run Smarter.</strong><br>
  <em>A modern compiled backend language and framework powered by Rust.</em>
</p>

<p align="center">
  <a href="https://www.kora-lang.org/"><img src="https://img.shields.io/badge/Official%20Portal-kora--lang.org-0047FF?style=for-the-badge" alt="Official Portal" /></a>
  <a href="https://github.com/Kora-lang/kora-framework"><img src="https://img.shields.io/github/v/release/Kora-lang/kora-framework?color=2563EB&label=Language%20Kora&style=for-the-badge&logo=code" alt="Language: Kora" /></a>
  <a href="https://github.com/Kora-lang/kora-framework/releases"><img src="https://img.shields.io/github/v/release/Kora-lang/kora-framework?color=orange&label=release&style=for-the-badge" alt="Release" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-AGPL--3.0-0047FF?style=for-the-badge" alt="License" /></a>
</p>

<p align="center">
  <a href="#vision"><img src="https://img.shields.io/badge/vision-TS%20%2B%20Rust%20%2B%20Go-00D2FF" alt="Vision" /></a>
  <a href="https://github.com/Kora-lang/kora-framework/stargazers"><img src="https://img.shields.io/github/stars/Kora-lang/kora-framework?style=social" alt="GitHub Stars" /></a>
  <img src="https://komarev.com/ghpvc/?username=Hwai-technology-kora-framework&label=Repository%20Views&color=0047ff&style=flat-square" alt="Repository Views" />
</p>

> [!IMPORTANT]
> **Public Beta Release ([Latest Release](https://github.com/Kora-lang/kora-framework/releases)) • Official Documentation: [https://www.kora-lang.org/](https://www.kora-lang.org/)**
> Kora is currently in active public beta and rapid development, powered by **33 safe Rust crates** (`#![forbid(unsafe_code)]`), **233 passing security & performance tests**, the official **VS Code / Antigravity IDE Extension** (with 25 custom Kora File Icons), and **104 reference example projects**.
>
> ⭐️ **Support Kora with a GitHub Star**: If you believe in unifying the approachable developer experience of TypeScript with the raw speed of Rust and the concurrency of Go, please give this repository a star! Every star helps spread the word, attracts contributors, and accelerates Kora's evolution.
>
> 🌍 **Calling Developers Worldwide**: We warmly invite software engineers, compiler enthusiasts, and backend architects from all over the world to join the Kora community! Whether testing examples, proposing RFCs, reporting bugs, or submitting pull requests—your contributions are deeply valued.

---

## 🌟 The Kora Vision

Kora is engineered around one central philosophy:

> **The approachable developer experience and clean syntax of TypeScript, the raw performance and memory safety of Rust, and the simple concurrency model of Go — unified in a single backend language and framework.**

Backend developers shouldn't have to choose between developer speed and system performance. Kora compiles directly to native Rust binaries with zero garbage collection pauses and zero manual borrow-checker friction.

### ⚡ A Taste of Kora (10-Line REST API)
```kora
model Greeting {
    message: String,
    timestamp: Int
}

let app = run()

get("/api/v1/hello", () => {
    return Greeting {
        message: "Hello from Kora!",
        timestamp: 1773000000
    }
})
```

```bash
# 1. Compile and launch native binary on dedicated port 7582
kora run server.kora

# 2. Query the endpoint
curl -i http://localhost:7582/api/v1/hello
# HTTP/1.1 200 OK
# Content-Type: application/json
# {"message":"Hello from Kora!","timestamp":1773000000}
```

---

## ⚡ Quick Start & Cross-Platform Installation

Kora is engineered to be portable and accessible across all major operating systems and architectures.

| Platform / Environment | Method | Command |
|---|---|---|
| **Linux & macOS** (Bash/Zsh) | Automated One-Line Installer | `curl -fsSL https://raw.githubusercontent.com/Kora-lang/kora-framework/main/install.sh \| bash` |
| **Windows** (PowerShell) | PowerShell One-Line Installer | `irm https://raw.githubusercontent.com/Kora-lang/kora-framework/main/install.ps1 \| iex` |
| **Linux Standalone** | Portable Self-Contained AppImage | Download `kora-latest-linux-x86_64.AppImage`, `chmod +x`, and run directly |
| **Docker / Container** | GitHub Container Registry (GHCR) | `docker run --rm -it ghcr.io/kora-lang/kora:latest doctor` |
| **Rust / Cargo** | Build from Source | `cargo install --path crates/kora-cli` |

Detailed setup instructions, editor tooling configuration, and uninstall guides are available in [Installation & Toolchain Setup](docs/getting-started/installation.md).

---

## 🚀 Key Language Features

### 1. Hybrid Object & Data Model (Struct-Free)
Kora eliminates `struct` confusion in favor of two distinct, purposeful constructs:
- **`model`**: Declarative data entities and API DTOs with schema attributes (`@unique`, `@index`, `@required`, `@email`, `@min`, `@max`, `@default`).
- **`class`**: Stateful business logic, controllers, and services with constructor parameter promotion in `init(...)`.
- **`interface`**: Polymorphic contracts verified strictly at compile time.

```kora
model User {
    @unique
    @required
    id: Int

    @unique
    @index
    @required
    @email
    email: String

    @default("customer")
    role: String

    @min(0)
    balance: Int
}

interface UserRepository {
    fn findByEmail(email: String) -> Option<User>
    fn save(user: User) -> Result<User, String>
}

class UserService implements UserRepository {
    repo: UserRepository

    init(repo: UserRepository) {
        this.repo = repo
    }

    fn findByEmail(email: String) -> Option<User> {
        if email == "" {
            return null
        }
        return this.repo.findByEmail(email)
    }

    fn save(user: User) -> Result<User, String> {
        return this.repo.save(user)
    }
}
```

### 2. Rich Native Data Structures Ecosystem
Kora includes an extensive suite of native, memory-safe data structures compiled to optimal native Rust implementations with safe bounds checking:

- **Sequential**: `Vector<T>` / `Array<T>`, `VecDeque<T>`, `LinkedList<T>`, `Stack<T>`, `Queue<T>`, `CircularBuffer<T>`, `FixedArray<T, N>`, `Matrix<T>`, `Tensor<T>`.
- **Associative**: `Map<K, V>` / `HashMap<K, V>`, `BTreeMap<K, V>`, `OrderedMap<K, V>`, `MultiMap<K, V>`, `BiMap<K, V>`.
- **Sets & Set Algebra**: `Set<T>` / `HashSet<T>`, `BTreeSet<T>`, `OrderedSet<T>`, `BitSet`, `MultiSet<T>`. Supports `union`, `intersection`, `difference`, `symmetric_difference`, `is_subset`.
- **Specialized Algorithmic**: `PriorityQueue<T>`, `BinaryHeap<T>`, `Trie<T>`, `RadixTree<T>`, `Graph<T>` (`DirectedGraph`, `WeightedGraph`), `DisjointSet<T>` (Union-Find), `BloomFilter<T>`, `LRUCache<K, V>`, `LFUCache<K, V>`.

```kora
// Generic Collection Literals
let numbers = Vector<Int>[10, 20, 30, 40]
let set_a = Set<Int>[1, 2, 3]
let set_b = Set<Int>[3, 4, 5]
let common = set_a.intersection(set_b)

// Map Literals with Inferred Types
let scores = {
    "team_alpha": 95,
    "team_beta": 88
}

// Algorithmic Routing Trie & Priority Queue
let routes = Trie<String>()
routes.insert("/api/v1/orders", "OrderHandler")
let has_prefix = routes.starts_with("/api/v1")

let cache = LRUCache<String, User>()
cache.put("user_101", User { id: 101, email: "user@kora.dev", role: "admin", balance: 500 })
```

### 3. Automatic & Safe Type Inference
Kora features an expressive Hindley-Milner-inspired static type inference engine without sacrificing static type guarantees:
- **Primitives**: `let name = "Ahmet"` infers `String`, `let age = 25` infers `Int`, `let active = true` infers `Bool`, `let grade = 'A'` infers `Char`.
- **Exact Numeric Widths**: Support for `Int8`..`Int64`, `UInt`..`UInt64`, `Float32`, `Float64`, `Decimal`, `Byte`, `Unit`, `Never`.
- **Type Safety**: Incompatible assignments (e.g. assigning a `String` to an inferred `Int`) are rejected strictly at compile time.
- **Algebraic Enums & Pattern Matching**: Exhaustive compile-time `match` over enum variants and payloads.

```kora
enum PaymentStatus {
    Pending
    Completed
    Failed(String)
    Refunded(Float)
}

fn handle_payment(status: PaymentStatus) -> String {
    return match status {
        PaymentStatus.Pending => "Awaiting payment processing",
        PaymentStatus.Completed => "Payment confirmed",
        PaymentStatus.Failed(reason) => "Payment failed: " + reason,
        PaymentStatus.Refunded(amount) => "Refund issued",
    }
}
```

### 4. First-Class `null` & Strict Exclusion of `undefined`
Kora introduces **`null`** as the universal representation of value absence (`Option<T>`).
- Writing `undefined` generates a compile error (`E2005`), eliminating dual-null ambiguity.
- Works seamlessly with direct comparisons and pattern matching:

```kora
let authHeader = req.header("authorization")

if authHeader == null {
    return Err("Missing required authorization header")
}

return match authHeader {
    Some(token) => Ok(token),
    null => Err("Header was empty"),
}
```

### 5. Automatic Constructor & Visibility Modifiers
Classes support `public`, `private`, `protected`, and `readonly` field modifiers, as well as automatic parameter promotion inside `init(...)`.

### 6. Enforced `kebab-case` API Serialization
All API payloads, route responses, and DTOs automatically serialize with `kebab-case` keys (`user-id`, `status-code`, `total-amount`), guaranteeing API consistency across client integrations.

### 7. Architectural Purity Enforcement (Compiler Diagnostics)
The Kora compiler (`kora check`) guards directory boundaries at build time:
- **`E5001`**: Files in `enums/` cannot contain functions or routes.
- **`E5002`**: Files in `models/` or `interfaces/` cannot contain executable server logic or routes.
- **`E5003`**: Controllers and services cannot define inline enums or models; they must be imported.
- **`E5004`**: `main.kora` cannot define inline models or enums in structured projects.

### 8. Python-Style Direct Execution & Smart Entrypoint Discovery
Execute any single script with zero ceremony:
```bash
# Run standalone files directly
kora script.kora
kora app.kr

# Auto-discover entrypoint or scaffold starter main.kora in current folder
kora run
```

### 9. Instant Live Watch Mode & Hot Reloading
Rapid feedback loop during development:
```bash
kora watch
# or target a specific file:
kora watch src/main.kora
```

### 10. Canonical Code Formatter & Linter
Unified code layout across teams:
```bash
kora fmt                # Format all project files
kora fmt --check        # CI verify mode
```

---

## 🏛️ Compiler Pipeline & Architecture

```mermaid
flowchart TD
    subgraph Frontend["1. Frontend & Syntax Processing"]
        SRC["Kora Source (.kora)"] --> LEX["kora-lexer\nTokenizer & Attributes"]
        LEX --> PARSE["kora-parser\nAbstract Syntax Tree (AST)"]
    end

    subgraph Semantic["2. Semantic Analysis & Architecture Guard"]
        PARSE --> HIR["kora-hir\nLexical Scopes & Module Imports"]
        HIR --> TY["kora-ty\nType Inference & Conformance"]
        TY --> ARCH["Architectural Purity Guard\n(E5001-E5004 Rules)"]
        ARCH --> OWN["kora-ownership\nArc Promotion & Cycle Detection"]
    end

    subgraph Native["3. Native Rust Compilation"]
        OWN --> CG["kora-codegen\nVerified Safe Rust Emitter"]
        CG --> RUSTC["rustc & cargo\nLLVM Optimization Backend"]
        RUSTC --> BIN["Production Standalone Binary\n(Zero GC • 100K+ Req/s • Microsecond Latency)"]
    end

    subgraph Runtime["4. Embedded Production Engine"]
        BIN -.-> HTTP["kora-http (Axum & Tokio)"]
        BIN -.-> ORM["kora-orm (SQLx Prepared Builder)"]
        BIN -.-> RT["kora-realtime (WebSocket Channels)"]
        BIN -.-> OBS["kora-observability (Structured JSON Logs)"]
    end
```

---

## 📊 Implementation Status (What's Working vs. In Progress)

| Pillar | Feature | Status | Notes |
|:---|:---|:---:|:---|
| **Language Frontend** | Lexer, Parser, AST, Diagnostics | ✅ **Ready** | Full tokenization, character literals `'c'`, and source spans. |
| **Type System & Inference** | Hindley-Milner Inference, Bit-Widths, `null` | ✅ **Ready** | Safe automatic inference, `Int8`..`Int64`, `UInt`..`UInt64`, `Float32`/`64`, `Decimal`. |
| **Data Structures** | Sequential, Associative, Sets, Algorithmic | ✅ **Ready** | `Vector`, `Stack`, `Queue`, `HashMap`, `Set`, `Trie`, `Graph`, `LRUCache`, `BloomFilter`. |
| **Object Model** | `model` (Entities & DTOs) & `class` (DI) | ✅ **Ready** | Auto-constructors, visibility modifiers, zero `struct` confusion. |
| **Clean Architecture** | Boundary enforcement (`E5001`–`E5004`) | ✅ **Ready** | Enforced purity for `enums/`, `models/`, services, and `main.kora`. |
| **Database Engine** | Schema Auto-Sync, Migrations, Seeders | ✅ **Ready** | CLI commands (`kora db <migrate\|sync\|seed\|truncate\|drop\|refresh>`). |
| **Code Generation** | Verified Native Rust Generation | ✅ **Ready** | Compiles to zero-GC native binary via `.kora-build/`. |
| **Async Concurrency** | Channels, Streams & Thread Sync | ✅ **Ready** | MPSC typed channels, `Mutex`, `RwLock`, `AtomicInt`, `Stream`, `Arena`. |
| **Tooling & Ecosystem**| VS Code / Antigravity IDE Extension | ✅ **Ready** | CodeLens (`▶ Run`), formatOnSave, Go-To-Definition (`F12`), Outline view. |
| **Language Server (LSP)**| JSON-RPC 2.0 Language Server Daemon | ✅ **Ready** | Powers Neovim, Helix, Emacs, and VS Code with completion and hover. |
| **Code Formatter** | Canonical Source Formatter (`kora-fmt`)| ✅ **Ready** | Automatic 4-space indentation, spacing, and CI `--check` verification. |
| **Live Hot-Reload** | Instant Watch Mode (`kora watch`) | ✅ **Ready** | Instant sub-second re-compilation and execution on file change. |
| **OpenAPI 3.1 & Swagger** | Zero-Config Swagger Documentation | ✅ **Ready** | Auto-discovers schemas from `model` & routes into `openapi.json` & `swagger-ui.html`. |
| **Error Diagnostics** | Compiler-Grade Diagnostics (`E1001`–`E1005`) | ✅ **Ready** | Smart CWD detection, copy-paste hints, missing import/cargo guides. |
| **Package Registry** | Distributed Package Manager (`kora-pkg`) | ✅ **Ready** | SemVer solver, SHA-256 lockfile (`kora.lock`) & CLI commands (`kora pkg`). |
| **Scaffolding Suite** | Production Generator (`kora init`/`create`)| ✅ **Ready** | Clean Architecture, Docker Compose, Dockerfile, `.editorconfig`, `.env`, `/health`. |

---

## Workspace Architecture (33 Safe Rust Crates)

All components live in a modular Cargo workspace under [`crates/`](crates/) (`#![forbid(unsafe_code)]`, verified by 233 passing tests and 33/33 security & performance test suites):

| Crate | Role |
|:---|:---|
| `kora-span` & `kora-diagnostics` | Byte spans, source maps, and rich compiler error rendering (`E1001`–`E5004`). |
| `kora-lexer` | High-speed tokenizer with keyword, character literal, and attribute scanning. |
| `kora-ast` | Abstract Syntax Tree node definitions for models, enums, literals, and collections. |
| `kora-parser` | Recursive-descent parser with lookahead generic disambiguation and recursion depth guards. |
| `kora-hir` | High-level Intermediate Representation, prelude symbols, and Clean Architecture guard. |
| `kora-ty` | Hindley-Milner static type inference, collection method resolution, and single-null check. |
| `kora-ownership` | Lifetime & concurrency planner: Arc promotion and circular DI detection. |
| `kora-codegen` | Transpilation from Kora AST to safe `#![forbid(unsafe_code)]` native Rust. |
| `kora-runtime` | Native collections (`Vector`, `HashMap`, `Set`, `Trie`, `Graph`, `LRU`), actors, streams, PDF/Excel/CSV, email/media, and atomic `LocalDiskStorageDriver` with real SHA-256 & HMAC pre-signed URLs. |
| `kora-backend` | Unified Backend Platform: Type-safe DI Container (`Singleton`/`Transient`/`Scoped`), Multi-Tenant `RequestContext`, Startup/Shutdown Lifecycle Hooks, Controller mounting, and Graceful Shutdown. |
| `kora-http` | Async HTTP engine powered by Axum & Tokio with Route Groups, Controllers, Content Negotiation (JSON/XML/YAML/Text), Multipart, Pagination/Filter/Sort, CSRF, Multi-Method OpenAPI 3.1 + `/docs` Swagger UI, and Graceful Shutdown. |
| `kora-events` | Enterprise Messaging: Typed `DomainEventEnvelope`, `EventBus`, Transactional `OutboxStore`, CQRS `CommandBus`/`QueryBus`, and `SagaOrchestrator` with reverse-order compensating rollbacks. |
| `kora-http-client` | Async outbound HTTP/1.1 client (`hyper` + `tokio`) with per-request timeouts, exponential-backoff retries on `429`/`5xx`, Bearer/API-key auth, and JSON codecs. |
| `kora-orm` | Parameterized multi-dialect query builder, real `PgPool`/`MySqlPool`/file-SQLite WAL connections, `_kora_migrations` with SHA-256 drift detection, and `CursorPage<T>`. |
| `kora-auth` | Argon2id password hashing, RFC 7519 3-part Base64URL HS256 JWT (`alg` pinning), `ApiKeyManager` (SHA-256 hashed keys & refresh tokens), and RBAC. |
| `kora-crypto` | SHA-256/512, HMAC-SHA256/512, RFC 5869 HKDF-SHA256, RFC 2898 PBKDF2-HMAC-SHA256, OS CSPRNG, constant-time compare, and Base64/Base64URL/Hex codecs. |
| `kora-time` | RFC 3339 / ISO-8601 `KoraDateTime`, fixed-offset timezone formatting, duration & business-day arithmetic, `Deadline`, and injectable `Clock`/`FixedClock`. |
| `kora-money` | Exact 128-bit fixed-point `Decimal` (Banker's Rounding), ISO-4217 `Money` (penny-exact `allocate`), and double-entry `JournalTransaction` balance validator. |
| `kora-id` | UUID v4, RFC 9562 time-ordered UUID v7, Crockford Base32 ULID, unbiased NanoID, 64-bit `SnowflakeGenerator`, and Stripe-style `PrefixedId`. |
| `kora-config` | Layered `ConfigStore` (defaults < TOML < `.env` < OS env), required-key validation, secret redaction, and deterministic SHA-256 `FeatureFlags`. |
| `kora-validate` | Declarative DTO `Validator` (RFC 5322 email, URL scheme pinning, IP, UUID, E.164 phone, IBAN Mod-97, Luhn check, HTML escape). |
| `kora-cache` | Bounded LRU+TTL `TtlCache` with tag-based bulk invalidation, async `Singleflight` stampede coalescer, and `LeaseLockManager` with monotonic fencing tokens. |
| `kora-realtime` | Topic pub/sub hub, `ChannelAuthorizer`, room/presence heartbeat & stale eviction, and SSE `SseReplayBuffer` (`Last-Event-ID`). |
| `kora-queue` | Priority async job queue (`JobPriority`), delayed scheduling, exponential backoff, dedup keys, visibility timeout, cancellation, DLQ replay, and 5-field `CronSchedule`. |
| `kora-observability` | Structured JSON logging (`LogLevel` + PII/secret redaction), Prometheus text exposition (Counters/Gauges/Histograms), and `HealthRegistry`. |
| `kora-fmt` & `kora-lsp` | Canonical code formatter and JSON-RPC 2.0 Language Server Protocol daemon. |
| `kora-bench`, `kora-profiler`, `kora-testing` | Real `BenchmarkHarness::run_sync` + regression diffing, `SpanProfiler` (`p50`/`p95`/`p99`), and `TestSuite` with 10 assertions & teardown. |
| `kora-pkg` & `kora-cli` | Package manager (`kora.toml`/`kora.lock`), unified CLI (`run`, `watch`, `fmt`, `check`, `bench`, `swagger`, `create`, `g`). |

See [`crates/README.md`](crates/README.md) and [`crates/BACKEND_MISSING_FEATURES_README.md`](crates/BACKEND_MISSING_FEATURES_README.md) for the complete crate maturity matrix and roadmap.

---

## 🛠️ Quickstart Guide

### Prerequisites
- [Rust](https://rustup.rs/) (stable toolchain)
- Cargo

### Building the Toolchain
```bash
# Clone the repository
git clone https://github.com/Kora-lang/kora-framework.git
cd kora-framework

# Build Kora CLI
cargo build --bin kora

# Verify installation
./target/debug/kora --version
./target/debug/kora --help
```

### Automated System Setup & Updates
```bash
# Run one-step setup (with interactive options: Update, Clean Reinstall, or Uninstall)
./install.sh

# Update globally installed toolchain in one step
kora update

# Verify globally installed toolchain
kora --version
kora help
```

### Creating a Clean Architecture Project
```bash
# Scaffold an ultra-clean, production-ready project (or initialize in current dir via `kora init`)
kora create my-service
cd my-service

# Generate an entire CRUD domain feature in seconds
kora g feature products

# Auto-generate OpenAPI 3.1 & Swagger UI documentation
kora swagger

# Verify architecture & compile
kora check src/main.kora

# Run directly on dedicated port 7582
kora run

# Or launch instant live hot-reloading
kora watch

# Canonicalize code style
kora fmt
```

### 📚 Official Examples & Paradigms Catalog

Kora provides an organized catalog of numbered, self-contained examples in [`examples/`](examples/):

| # | Example Directory | Topic / Paradigm | Description | Command |
|:---:|:---|:---|:---|:---|
| **01** | [`01_hello_world`](examples/01_hello_world/) | **Language Fundamentals** | Models, enums, match expressions, static typing | `kora run examples/01_hello_world/main.kora` |
| **02** | [`02_clean_architecture_users`](examples/02_clean_architecture_users/) | **Clean Architecture REST** | Model/service segregation, DI, validation | `kora run examples/02_clean_architecture_users/main.kora` |
| **03** | [`03_crud_products_api`](examples/03_crud_products_api/) | **CRUD & Dynamic SEO/Geo** | Full HTTP methods, OpenGraph meta, Geo headers | `kora run examples/03_crud_products_api/main.kora` |
| **04** | [`04_mysql_database_orm`](examples/04_mysql_database_orm/) | **Relational MySQL ORM** | Connection pool, prepared queries, Docker Compose | `kora run examples/04_mysql_database_orm/main.kora` |
| **05** | [`05_jwt_auth_argon2`](examples/05_jwt_auth_argon2/) | **Enterprise Security** | Argon2id password hashing, HMAC-SHA256 JWT tokens | `kora run examples/05_jwt_auth_argon2/main.kora` |
| **06** | [`06_realtime_websockets`](examples/06_realtime_websockets/) | **Realtime & WebSockets** | Pub/sub topic broadcasting, channel presence | `kora run examples/06_realtime_websockets/main.kora` |
| **07** | [`07_async_actors_concurrency`](examples/07_async_actors_concurrency/) | **Actor Model Concurrency** | Isolated actor state, MPSC channels, job queues | `kora run examples/07_async_actors_concurrency/main.kora` |
| **08** | [`08_openapi_swagger`](examples/08_openapi_swagger/) | **OpenAPI 3.1 & Swagger** | Zero-config spec discovery, interactive `/docs` UI | `kora run examples/08_openapi_swagger/main.kora` |
| **09** | [`09_enterprise_clean_architecture`](examples/09_enterprise_clean_architecture/) | **Enterprise Showcase** | 40+ files, domain modules, middleware, database | `cd examples/09_enterprise_clean_architecture && kora run` |
| **10** | [`10_dto_validation_and_types`](examples/10_dto_validation_and_types/) | **DTO Defense & Type Safety** | Robust validation, files/images, JSON, arrays, enums | `kora run examples/10_dto_validation_and_types/main.kora` |
| **11** | [`11_operators_control_flow_and_resilience`](examples/11_operators_control_flow_and_resilience/) | **Operators & Try/Catch** | `??`, `+=`, `for..in`, `break`, `continue`, `try/catch/finally` | `kora run examples/11_operators_control_flow_and_resilience/main.kora` |
| **12** | [`12_microservice_event_driven`](examples/12_microservice_event_driven/) | **Event-Driven Microservices** | Outbox pattern, domain event publisher, event sourcing | `kora run examples/12_microservice_event_driven/main.kora` |
| **13** | [`13_modular_monolith_ecommerce`](examples/13_modular_monolith_ecommerce/) | **Modular Monolith** | Bounded contexts, catalog and billing domain modules | `kora run examples/13_modular_monolith_ecommerce/src/main.kora` |
| **14** | [`14_realtime_iot_telemetry`](examples/14_realtime_iot_telemetry/) | **IoT Telemetry Ingestion** | High-throughput metric ingestion, device presence | `kora run examples/14_realtime_iot_telemetry/main.kora` |
| **15** | [`15_data_structures_sequential`](examples/15_data_structures_sequential/) | **Sequential Collections** | `Vector`, `Array`, `VecDeque`, `LinkedList`, `Stack`, `Queue`, `CircularBuffer` | `kora run examples/15_data_structures_sequential/main.kora` |
| **16** | [`16_data_structures_associative`](examples/16_data_structures_associative/) | **Associative Collections** | `Map`, `HashMap`, `BTreeMap`, `OrderedMap`, `MultiMap`, `BiMap`, Map Literals | `kora run examples/16_data_structures_associative/main.kora` |
| **17** | [`17_data_structures_sets`](examples/17_data_structures_sets/) | **Set Collections & Set Algebra** | `Set`, `HashSet`, `BTreeSet`, `OrderedSet`, `BitSet`, `MultiSet`, union/intersection | `kora run examples/17_data_structures_sets/main.kora` |
| **18** | [`18_data_structures_specialized`](examples/18_data_structures_specialized/) | **Specialized Algorithmic Structures** | `PriorityQueue`, `BinaryHeap`, `Trie`, `Graph`, `DisjointSet`, `BloomFilter`, `LRUCache` | `kora run examples/18_data_structures_specialized/main.kora` |
| **19** | [`19_type_inference_and_types`](examples/19_type_inference_and_types/) | **Automatic & Safe Type Inference** | Hindley-Milner inference, algebraic enums, pattern matching, typed models | `kora run examples/19_type_inference_and_types/main.kora` |
| **20** | [`20_concurrency_and_streams`](examples/20_concurrency_and_streams/) | **Concurrency, Channels & Streams** | Async channels, task actors, stream data pipelines, memory arenas | `kora run examples/20_concurrency_and_streams/main.kora` |
| **21** | [`21_caching_and_kv_store`](examples/21_caching_and_kv_store/) | **Redis In-Memory Key-Value Caching** | Fast TTL key expiration, atomic rate-limiting counters, session cache | `kora run examples/21_caching_and_kv_store/main.kora` |
| **22** | [`22_nosql_document_store`](examples/22_nosql_document_store/) | **MongoDB NoSQL Document Store** | Schema-free audit trails, dynamic collections, compound indexing, bulk pruning | `kora run examples/22_nosql_document_store/main.kora` |
| **104** | [`104_complete_kora_master_showcase`](examples/104_complete_kora_master_showcase/) | **Complete All-in-One Master Showcase** | Every Clean Architecture file type (`.kora` & `.kr`, enum, model, entity, dto, interface, repository, validator, middleware, event, service, controller, routes, seeder, unit & load tests), every variable type, collections, control flow, and DI | `kora check examples/104_complete_kora_master_showcase/main.kora` |
| **105** | [`105_reactive_web_ui_views`](examples/105_reactive_web_ui_views/) | **Native Reactive Web UI & Dynamic `[id]` Routes** | Reactive `*.view.kora`, `*.page.kora`, `*.component.kora`, `*.layout.kora`, file-system dynamic routes (`pages/items/[id].page.kora` -> `/items/:id`), `@bind`, `@click`, `@if`, `@for`, SSE live push, strict CSP `script-src 'self'`, and Clean Code `E5005` | `KORA_PORT=8085 kora run examples/105_reactive_web_ui_views` |

Read the full **105-example** catalog documentation in [`examples/README.md`](examples/README.md) or browse interactively on **[https://www.kora-lang.org/pages/examples-catalog.html](https://www.kora-lang.org/pages/examples-catalog.html)**.

---

## Native Reactive Web UI (Angular-Style `.kora` + `.html` + `.css`), Dynamic `[id]` Routes & Automatic SEO / GEO / LLM

Kora includes a zero-JavaScript-boilerplate **Reactive Web UI** engine (`crates/kora-codegen/src/web_view.rs` + `crates/kora-http/src/web_ui.rs`) built on **Clean Separation of Concerns** (just like Angular):
- **Pure `.html` templates** (`*.page.html`, `*.component.html`, `*.layout.html`, or standalone `pages/about.html`) — 100% native HTML highlighting, Emmet, and formatting; drop any ordinary `.html` file in `pages/` with ZERO `.kora` boilerplate required!
- **Pure `.css` stylesheets** (`*.page.css`, `*.component.css`, `*.layout.css`) — automatically paired by filename convention or `@style(...)`.
- **Clean `.kora` logic & state** (`*.page.kora`, `*.view.kora`, `*.component.kora`) — ONLY `state`, `fn` actions, and declarative `@title`, `@description`, `@geo`, `@llm`, `@schema`, `@sitemap` metadata, enforced by `kora fmt` & Clean Architecture rule `E5005`.
- **Automatic Enterprise SEO + GEO + LLM Discovery** on every Kora Web UI app:
  - Full `<title>`, `<meta name="description">`, `<link rel="canonical">`, `hreflang`, OpenGraph (`og:*`), Twitter/X Cards, and Schema.org JSON-LD (`<script type="application/ld+json">`).
  - Live **Edge GEO Headers** (`CF-IPCountry`, `X-Geo-Region`, `Accept-Language`) injected into `{{geoCountry}}` / `{{geoRegion}}` / `{{geoLang}}` + `<meta name="geo.region">`.
  - Auto-generated **`/sitemap.xml`**, **`/robots.txt`**, **`/llms.txt`**, **`/llms-full.txt`**, and **`/manifest.webmanifest`**.

| File Pattern | Inferred Route | Injected Reactive Params | Role |
|:---|:---|:---|:---|
| `pages/about.html` | `/about` | `{{geoCountry}}` | Standalone pure HTML page (zero `.kora` needed!) |
| `pages/index.page.html` | `/` | `{{geoCountry}}` | Root index page |
| `pages/users/[id].page.kora` + `.html` | `/users/:id` | `{{id}}` (`state.id`) | Dynamic parameter route |
| `pages/blog/[category]/[slug].page.html` | `/blog/:category/:slug` | `{{category}}`, `{{slug}}` | Multi-parameter dynamic route |
| `pages/docs/[...path].page.html` | `/docs/*path` | `{{path}}` | Catch-all wildcard route |
| `components/*.component.html` (+ optional `.kora`) | reusable `<Name />` | local/shared `state` | Scoped UI component |
| `layouts/*.layout.html` (+ `.kora` + `.css`) | `@layout("Name")` + `<slot />` | shared layout `state` | Master page layout |

The entire Kora Documentation Portal is also converted and runnable natively in Kora inside **[`kora-web-portal/`](kora-web-portal/README.md)**:

```bash
kora check kora-web-portal
kora fmt kora-web-portal --check
KORA_PORT=18421 kora run kora-web-portal
# Serves all 21 chapters + dynamic /examples/:slug route at http://127.0.0.1:18421/
```

---

## Official IDE Extension (VS Code, Antigravity, Cursor & Neovim LSP)

The official Kora IDE extension lives in [`integrations/vscode/`](integrations/vscode/) and provides:
- **Zero-Conflict File Icons (29 Custom SVG Icons)**: Dedicated icons for `.kora`, `.kr`, `.view.kora`, `.page.kora`, `.component.kora`, `.layout.kora`, `.controller.kora`, `.service.kora`, `.model.kora`, `.entity.kora`, `.enum.kora`, `.interface.kora`, `.repository.kora`, `.routes.kora`, `.dto.kora`, `.middleware.kora`, `.validator.kora`, `.event.kora`, `.test.kora`, `kora.toml`, and all Clean Architecture + UI folders (`views/`, `pages/`, `components/`, `layouts/`). Syncs automatically with **Material Icon Theme** with zero conflict (`Kora: Sync File Icons with Material Icon Theme`), or can be used standalone (`Kora: Activate Standalone Kora File Icons Theme`).
- **Reactive Web UI & Dynamic Route Intelligence**: Dedicated HTML/CSS highlighting inside `render { ... }` and `style { ... }`, automatic detection of dynamic `[id].page.kora` / `[...path].page.kora` routes, `kview` / `kpage` / `kdynpage` / `kcomp` snippets, and live `kora check` / `kora fmt` integration.
- **Secondary Side Bar AI Engineering Agent**: Five-tab panel (`AI Agent`, `Inspector`, `Architecture`, `Learning`, `Settings`) with live GitHub-synced **105 Examples Explorer**, context-aware `@file:`/`@folder:` mentions, native Explorer drag-and-drop, proposal-first diff review, and offline Ollama + cloud LLM providers.
- **Real-Time Diagnostics, CodeLens, LSP Rename & DAP**: Live `kora check` squiggles, `formatOnSave`, `textDocument/rename`, Test Explorer, and `kora deploy docker|k8s`.

```bash
# Install the Kora IDE Extension locally into VS Code, Antigravity, Insiders & Cursor
cd integrations/vscode
node ./scripts/install-local.js
```

### Verifying All Examples
```bash
# Type check all numbered examples
for dir in examples/[0-9]*; do
  file="$dir/main.kora"
  [ ! -f "$file" ] && file="$dir/src/main.kora"
  echo "Checking $file..."
  kora check "$file" || exit 1
done

# Verify all 40 architectural files in the enterprise showcase
for f in $(find examples/09_enterprise_clean_architecture/src -name "*.kora"); do
  kora check "$f"
done
```

---

## 📖 Comprehensive Documentation & Engineering Architecture

For deep-dive guides, architectural specifications, and contributor workflows:
- **Official Documentation Portal**: Visit **[https://www.kora-lang.org/](https://www.kora-lang.org/)** or open [`documentation/index.html`](documentation/index.html) for 162+ numbered technical sections across 21 chapters covering all 33 crates, the IDE extension, and 104 reference projects.
- **Compiler Architecture Specification**: Read [`ARCHITECTURE.md`](ARCHITECTURE.md) for the 8-stage pipeline from Lexer and Parser to Hindley-Milner Type Inference, Affine Ownership, and Rust Codegen across all 33 crates.
- **Backend Capabilities & Missing Features Audit**: Read [`crates/BACKEND_MISSING_FEATURES_README.md`](crates/BACKEND_MISSING_FEATURES_README.md) for the source-verified status of all backend crates and external-connector roadmap.
- **Contributor Guide**: Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for local setup, pre-commit standards, and branch conventions.
- **AI Agent Governance & Standards**: Explore [`.agent/`](.agent/) for rules, subagent definitions, workflows, and quality standards.

---

## 🤖 Continuous Quality & Automation

Kora includes an enterprise GitHub Actions workflow suite:
- **CI Pipeline (`ci.yml`)**: Automated formatting (`rustfmt`), linting (`clippy`), unit tests, and compiler verification on every pull request.
- **PR Conventions (`pr-validation.yml`)**: Conventional Commits validation for titles and branches.
- **Native Auto-Merge (`auto-merge.yml`)**: Automated merge queue for approved pull requests passing all checks.
- **Automated Contributor Recognition (`contributors.yml`)**: Automatically updates the contributors gallery upon pull request merge.
- **AI Code Review Agent (`ai-code-review.yml`)**: Automated senior technical reviewer evaluating diffs for Rust correctness, compiler safety, performance, and security.

---

## 🤝 Open Architecture & RFCs: Shaping Kora Together

Kora is an evolving open-source research exploration into language design, ownership inference, and backend developer experience. We invite developers, language designers, compiler engineers, Rust specialists, and backend architects from all over the world to join forces and shape the future of high-performance backend development:

- **Star the Project**: If Kora inspires you, please star our [GitHub repository](https://github.com/Kora-lang/kora-framework). Stars help Kora reach more developers worldwide and motivate our team.
- **Global Community**: Developers from all backgrounds and countries are welcome. Share your thoughts, use cases, and feedback in [GitHub Discussions](https://github.com/Kora-lang/kora-framework/discussions).
- **Propose an RFC**: Have ideas for language syntax, ownership rules, or standard library APIs? [Open an RFC Issue](https://github.com/Kora-lang/kora-framework/issues/new?template=feature_request.yml).
- **🛠️ Submit Contributions**: From documentation improvements and tutorial examples to compiler passes and runtime optimizations, pull requests of all sizes are warmly welcomed!

---

## 👥 Contributors

A huge thank you to everyone helping build Kora into the next-generation backend language and framework!

### Automated contributors

The following automated tools have dedicated working branches. They are tooling identities, not human contributors, and their changes must be submitted through the normal pull request workflow:

- **Claude (Anthropic)** — works from the [`claude`](https://github.com/Kora-lang/kora-framework/tree/claude) branch.
- **Gemini (Google)** — works from the [`gemini`](https://github.com/Kora-lang/kora-framework/tree/gemini) branch.
- **Renovate (Renovate Bot)** — uses the [`renovate`](https://github.com/Kora-lang/kora-framework/tree/renovate) branch for its dedicated configuration; dependency updates are proposed as `renovate/*` pull requests targeting `main`.

<!-- CONTRIBUTORS:START -->
<!-- Automatically maintained by GitHub Actions -->
<a href="https://github.com/Eng-Ahmet/Eng-Ahmet"><img src="https://avatars.githubusercontent.com/Eng-Ahmet?v=4&s=64" width="48" height="48" alt="Eng-Ahmet" title="Eng-Ahmet" style="border-radius: 50%; margin: 4px;" /></a>
<p><a href="https://github.com/Eng-Ahmet/Eng-Ahmet"><strong>Eng-Ahmet</strong></a></p>
<!-- CONTRIBUTORS:END -->

---

## 📄 License

Kora is open-source software licensed under the [GNU Affero General Public License v3 (AGPL-3.0)](LICENSE).
