/**
 * Auto-generated Kora Documentation Search Index
 * Total indexed technical sections: 162
 */
window.KORA_SEARCH_INDEX = [
  {
    "sec": "01",
    "title": "Live Telemetry - github.com/Kora-lang/kora-framework",
    "category": "Overview",
    "url": "index.html#live-telemetry",
    "snippet": "Open Repository &rarr; Repository Views Live visitor counter GitHub Stars -- Live API count Forks -- Community clones Latest Release v0.18.0 Active main Rust Cr"
  },
  {
    "sec": "02",
    "title": "Six Non-Negotiable Compiler Guarantees",
    "category": "Overview",
    "url": "index.html#core-philosophy",
    "snippet": "Read Clean Architecture Spec &rarr; 01 / ARCHITECTURE Compiler-Enforced Clean Architecture Rules E5001 - E5004 verify layer boundaries statically. Enums, models"
  },
  {
    "sec": "03",
    "title": "Live Language Blueprint",
    "category": "Overview",
    "url": "index.html#interactive-showcase",
    "snippet": "5 interactive modules HTTP API Clean Arch DI Collections Multi-Engine ORM Actors kora server.kora Copy model Greeting { message: String timestamp: Int } class H"
  },
  {
    "sec": "04",
    "title": "Cross-Platform Installation",
    "category": "Overview",
    "url": "index.html#quick-install",
    "snippet": "Install the native Kora compiler, CLI driver, Bash/Zsh/Fish shell completions, Linux MIME associations, and VS Code / Antigravity IDE extension in a single comm"
  },
  {
    "sec": "05",
    "title": "The 8-Stage Compiler Pipeline",
    "category": "Overview",
    "url": "index.html#compiler-pipeline-overview",
    "snippet": "Compiler Internals & Diagnostics &rarr; STAGE 01 kora-lexer & kora-span Zero-copy UTF-8 tokenization with exact byte spans. STAGE 02 kora-parser Recursive desce"
  },
  {
    "sec": "06",
    "title": "20 Deep Documentation Chapters (162 Sections)",
    "category": "Overview",
    "url": "index.html#documentation-map",
    "snippet": "Press Ctrl+K anywhere to search all 162 sections Installation & Setup Linux, macOS, Windows, AppImage, Docker, Cargo, npm, completions, doctor. SEC 09-20 12 sec"
  },
  {
    "sec": "07",
    "title": "Platform Implementation Matrix",
    "category": "Overview",
    "url": "index.html#implementation-matrix",
    "snippet": "Subsystem Workspace Crates Status Compiler Frontend kora-lexer , kora-parser , kora-ast , kora-hir Ready Types & Ownership kora-ty , kora-ownership , kora-codeg"
  },
  {
    "sec": "08",
    "title": "Official Endpoints",
    "category": "Overview",
    "url": "index.html#community-ecosystem",
    "snippet": "Official Website kora-lang.org GitHub Repository Kora-lang/kora-framework Releases & Binaries v0.18.0 Discussions & RFCs Community Open-Source License AGPL-3.0"
  },
  {
    "sec": "09",
    "title": "System Prerequisites & Supported Platforms",
    "category": "Installation",
    "url": "pages/installation.html#system-prerequisites",
    "snippet": "Because Kora compiles source code into native #![forbid(unsafe_code)] Rust binaries optimized by LLVM, the Rust stable toolchain ( rustc and cargo ) is required"
  },
  {
    "sec": "10",
    "title": "Automated Installer for Linux & macOS",
    "category": "Installation",
    "url": "pages/installation.html#install-linux-macos",
    "snippet": "The official shell installer downloads or builds the release binary, configures your shell PATH , installs Bash/Zsh/Fish completions, registers Linux MIME types"
  },
  {
    "sec": "11",
    "title": "Automated Installer for Windows (PowerShell)",
    "category": "Installation",
    "url": "pages/installation.html#install-windows",
    "snippet": "On Windows 10 and 11, run the official PowerShell installer. It creates %USERPROFILE%\\.kora\\bin , updates the User PATH environment variable, registers .kora an"
  },
  {
    "sec": "12",
    "title": "Portable Linux AppImage (Zero-Install)",
    "category": "Installation",
    "url": "pages/installation.html#install-appimage",
    "snippet": "For air-gapped environments, CI runners, or Linux distributions where you prefer a single self-contained binary with zero global installation steps, download th"
  },
  {
    "sec": "13",
    "title": "Containerized Execution via Docker (GHCR)",
    "category": "Installation",
    "url": "pages/installation.html#install-docker",
    "snippet": "Run Kora inside a deterministic, reproducible container image published to GitHub Container Registry. Ideal for CI/CD pipelines, Kubernetes build agents, and sa"
  },
  {
    "sec": "14",
    "title": "Building & Installing from Source with Cargo",
    "category": "Installation",
    "url": "pages/installation.html#install-cargo-source",
    "snippet": "Contributor and systems engineers can compile all 33 workspace crates and install the kora CLI directly from the canonical Git repository on GitHub . bash Build"
  },
  {
    "sec": "15",
    "title": "Node.js & npm Wrapper Package",
    "category": "Installation",
    "url": "pages/installation.html#install-npm",
    "snippet": "Teams running polyglot TypeScript/JavaScript monorepos can also invoke Kora through the wrapper package located in packages/npm/ . bash Copy # Link locally from"
  },
  {
    "sec": "16",
    "title": "Shell Auto-Completions (Bash, Zsh & Fish)",
    "category": "Installation",
    "url": "pages/installation.html#shell-completions",
    "snippet": "Kora ships official completion definitions inside integrations/completions/ for Bash, Zsh, and Fish so subcommands, flags, and file paths autocomplete natively "
  },
  {
    "sec": "17",
    "title": "Linux MIME Associations & IDE Extension Sync",
    "category": "Installation",
    "url": "pages/installation.html#mime-and-ide",
    "snippet": "On Linux desktops, Kora registers the text/x-kora MIME type from integrations/linux/kora.xml so file managers and editors automatically recognize .kora and .kr "
  },
  {
    "sec": "18",
    "title": "Verifying Your Installation with kora doctor",
    "category": "Installation",
    "url": "pages/installation.html#verify-doctor",
    "snippet": "Run kora doctor immediately after installation to inspect your compiler version, Rust toolchain availability, supported database engines, security runtime, and "
  },
  {
    "sec": "19",
    "title": "Updating & Cleanly Uninstalling Kora",
    "category": "Installation",
    "url": "pages/installation.html#updating-kora",
    "snippet": "Keep your local compiler, shell completions, and IDE extension synchronized in a single command, or cleanly remove all installed artifacts whenever needed. bash"
  },
  {
    "sec": "20",
    "title": "Installation Troubleshooting & First Project",
    "category": "Installation",
    "url": "pages/installation.html#install-troubleshooting",
    "snippet": "Symptom / Error Root Cause Verified Remedy kora: command not found ~/.local/bin is not exported in your shell PATH Add export PATH=\"$HOME/.local/bin:$PATH\" to ~"
  },
  {
    "sec": "21",
    "title": "Lexical Structure, File Extensions & Comments",
    "category": "Language",
    "url": "pages/language-fundamentals.html#lexical-structure",
    "snippet": "Kora source files use the .kora (standard) or .kr (short) extension and must be UTF-8 encoded. Semicolons are optional across line boundaries; the parser uses n"
  },
  {
    "sec": "22",
    "title": "Variables, Immutability ( let vs var ) & Scoping",
    "category": "Language",
    "url": "pages/language-fundamentals.html#variables-mutability",
    "snippet": "Kora encourages immutable bindings by default via let . Reassigning a let binding is rejected at compile time. Mutable state must be declared explicitly with va"
  },
  {
    "sec": "23",
    "title": "Primitive Types & Exact Numeric Widths",
    "category": "Language",
    "url": "pages/language-fundamentals.html#primitive-types",
    "snippet": "Kora exposes both ergonomic default primitives and exact machine-width numeric types for financial, cryptographic, protocol, and systems workloads. Kora Type Ru"
  },
  {
    "sec": "24",
    "title": "Bidirectional Hindley-Milner Type Inference",
    "category": "Language",
    "url": "pages/language-fundamentals.html#type-inference",
    "snippet": "The kora-ty crate implements a bidirectional Hindley-Milner-inspired inference engine. Local variable types, collection element types, closure parameters, and r"
  },
  {
    "sec": "25",
    "title": "First-Class null & Strict Exclusion of undefined",
    "category": "Language",
    "url": "pages/language-fundamentals.html#single-null",
    "snippet": "JavaScript and TypeScript developers suffer from the ambiguity of two absence values ( null and undefined ). Kora enforces a strict Single-Null Standard : absen"
  },
  {
    "sec": "26",
    "title": "Strings, Character Literals & Formatting",
    "category": "Language",
    "url": "pages/language-fundamentals.html#string-literals",
    "snippet": "Kora distinguishes between UTF-8 strings (double quotes \"...\" ) and single Unicode scalar characters (single quotes 'c' ). Standard string concatenation and for"
  },
  {
    "sec": "27",
    "title": "Operators, Null Coalescing & Pratt Precedence",
    "category": "Language",
    "url": "pages/language-fundamentals.html#operators-precedence",
    "snippet": "Kora's parser implements a Pratt operator-precedence parser supporting arithmetic, comparison, logical, compound assignment, and null-coalescing operators ( ?? "
  },
  {
    "sec": "28",
    "title": "Zero Implicit Coercion & Strict Compilation Rules",
    "category": "Language",
    "url": "pages/language-fundamentals.html#type-safety-rules",
    "snippet": "Kora never performs silent JavaScript-style type coercion (such as \"5\" + 3 == \"53\" or truthy integer coercions in if conditions). Conditions inside if and while"
  },
  {
    "sec": "29",
    "title": "Conditionals & Iteration ( if , for..in , while )",
    "category": "Language",
    "url": "pages/control-flow-functions.html#conditionals-loops",
    "snippet": "Kora uses clean parenthesis-free condition syntax with mandatory braces for readability and deterministic formatting via kora fmt . Loops support for..in over c"
  },
  {
    "sec": "30",
    "title": "Functions, Async Signatures & Return Types",
    "category": "Language",
    "url": "pages/control-flow-functions.html#functions-signatures",
    "snippet": "Functions are declared with fn (or async fn for non-blocking asynchronous operations). Explicit parameter and return types establish strict module boundaries wh"
  },
  {
    "sec": "31",
    "title": "Closures, Arrow Functions & Higher-Order Functions",
    "category": "Language",
    "url": "pages/control-flow-functions.html#closures-lambdas",
    "snippet": "Kora supports concise TypeScript-style arrow closures (params) => expr and block closures (params) => { ... } . Closures power HTTP route handlers, stream trans"
  },
  {
    "sec": "32",
    "title": "Algebraic Enums (Tagged Unions with Payloads)",
    "category": "Language",
    "url": "pages/control-flow-functions.html#algebraic-enums",
    "snippet": "Enums in Kora are full algebraic data types capable of carrying typed payloads per variant. In Clean Architecture projects, enums live exclusively inside dedica"
  },
  {
    "sec": "33",
    "title": "Exhaustive Pattern Matching ( match )",
    "category": "Language",
    "url": "pages/control-flow-functions.html#pattern-matching",
    "snippet": "The match expression destructures enum payloads, literals, Option , and Result values. The type checker verifies exhaustiveness so adding a new enum variant imm"
  },
  {
    "sec": "34",
    "title": "Resilient Error Handling: Result , Option & try/catch/finally",
    "category": "Language",
    "url": "pages/control-flow-functions.html#error-handling",
    "snippet": "Kora treats domain errors as explicit, typed return values via Result<T, E> and Option<T> , while also offering structured try / catch / finally blocks for boun"
  },
  {
    "sec": "35",
    "title": "Parametric Generics & Type Parameters",
    "category": "Language",
    "url": "pages/control-flow-functions.html#generics",
    "snippet": "Models, classes, interfaces, enums, and functions accept angle-bracket type parameters ( <T, E> ) monomorphized at compile time by Rust/LLVM for zero runtime bo"
  },
  {
    "sec": "36",
    "title": "Module Resolution, Named Imports & Virtual Stdlib Modules",
    "category": "Language",
    "url": "pages/control-flow-functions.html#modules-imports",
    "snippet": "The compiler resolves both relative file imports ( import { User } from \"../models/user.model\" ) and built-in framework virtual modules (prefixed with kora/ or "
  },
  {
    "sec": "37",
    "title": "Struct-Free Hybrid Object Model ( model vs class vs interface )",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#struct-free-model",
    "snippet": "Kora separates pure data from stateful behavior using three distinct, non-overlapping constructs: Construct Purpose Directory Location Behavior Allowed model Im"
  },
  {
    "sec": "38",
    "title": "Declarative Schema & Validation Attributes",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#schema-decorators",
    "snippet": "Fields on a model carry compile-time attributes consumed simultaneously by the ORM schema generator, the DTO request validator, and the OpenAPI 3.1 Swagger synt"
  },
  {
    "sec": "39",
    "title": "Constructors ( init ) & Field Visibility Modifiers",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#constructors-visibility",
    "snippet": "Classes support public , private , protected , and readonly field modifiers along with constructor parameter promotion inside init(...) . kora Copy pub class Pr"
  },
  {
    "sec": "40",
    "title": "Interface Contracts & Static Conformance",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#interfaces-conformance",
    "snippet": "When a class declares implements SomeInterface , kora-ty verifies every method signature, parameter type, and return type. Omitting a required method emits erro"
  },
  {
    "sec": "41",
    "title": "Compile-Time Dependency Injection & Cycle Detection",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#compile-time-di",
    "snippet": "Services receive dependencies exclusively through constructor injection via interfaces. During compilation, kora-ownership traverses the dependency graph and de"
  },
  {
    "sec": "42",
    "title": "Architectural Purity Guards ( E5001 - E5004 )",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#architectural-purity-guards",
    "snippet": "kora-hir::verify_architectural_purity inspects file paths relative to project layers and blocks architectural drift automatically during kora check , kora run ,"
  },
  {
    "sec": "43",
    "title": "Enforced kebab-case API Serialization",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#kebab-case-serialization",
    "snippet": "API responses and transport DTOs serialize field names deterministically using kebab-case JSON keys (for example, userId serializes to user-id , statusCode to s"
  },
  {
    "sec": "44",
    "title": "Lean Entrypoint Composition ( Application.bootstrap )",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#application-bootstrap",
    "snippet": "In structured projects, main.kora stays completely clean by encapsulating composition inside an Application class that instantiates repositories, services, and "
  },
  {
    "sec": "45",
    "title": "Sequential Collections ( Vector , VecDeque , LinkedList , CircularBuffer )",
    "category": "Data Structures",
    "url": "pages/data-structures.html#sequential-structures",
    "snippet": "Sequential containers cover contiguous growable arrays, double-ended ring buffers, stacks, FIFO queues, fixed-size compile-time arrays, and multi-dimensional nu"
  },
  {
    "sec": "46",
    "title": "Fixed Arrays, Matrices & Tensors",
    "category": "Data Structures",
    "url": "pages/data-structures.html#matrix-tensor",
    "snippet": "For quantitative finance, telemetry grids, and AI inference gateways, Kora provides FixedArray<T, N> , Matrix<T> , and Tensor<T> with safe bounds verification a"
  },
  {
    "sec": "47",
    "title": "Associative Maps ( HashMap , BTreeMap , OrderedMap , MultiMap , BiMap )",
    "category": "Data Structures",
    "url": "pages/data-structures.html#associative-maps",
    "snippet": "Key-value containers support map literals with inferred types as well as ordered, sorted, one-to-many, and bidirectional inverse-lookup maps (see examples/16_da"
  },
  {
    "sec": "48",
    "title": "Set Collections & Set Algebra",
    "category": "Data Structures",
    "url": "pages/data-structures.html#sets-algebra",
    "snippet": "Set<T> / HashSet<T> , BTreeSet<T> , OrderedSet<T> , BitSet , and MultiSet<T> ship built-in mathematical set operations: union , intersection , difference , symm"
  },
  {
    "sec": "49",
    "title": "Tries, Radix Trees, Graphs & Union-Find",
    "category": "Data Structures",
    "url": "pages/data-structures.html#trees-tries-graphs",
    "snippet": "Prefix matching, HTTP routing tables, dependency resolution, and network topology analysis are native runtime primitives (see examples/18_data_structures_specia"
  },
  {
    "sec": "50",
    "title": "Priority Queues & Binary Heaps",
    "category": "Data Structures",
    "url": "pages/data-structures.html#priority-queues-heaps",
    "snippet": "Task schedulers, HFT order books, and Dijkstra shortest-path engines rely on PriorityQueue<T> and BinaryHeap<T> with deterministic O(log n) insertion and extrac"
  },
  {
    "sec": "51",
    "title": "Bounded Caches ( LRUCache , LFUCache ) & BloomFilter",
    "category": "Data Structures",
    "url": "pages/data-structures.html#caches-probabilistic",
    "snippet": "Protect databases from cache stampedes and hot-key storms using bounded O(1) eviction caches and probabilistic membership filters (see examples/103_bloom_cuckoo"
  },
  {
    "sec": "52",
    "title": "Time & Space Complexity Matrix",
    "category": "Data Structures",
    "url": "pages/data-structures.html#complexity-matrix",
    "snippet": "Structure Lookup Insert Delete Ordering / Special Property Vector<T> O(1) by index O(1) amortized O(1) back / O(n) mid Contiguous cache-local slice VecDeque<T> "
  },
  {
    "sec": "53",
    "title": "The kora-http Async Server Engine",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#http-engine-arch",
    "snippet": "kora-http compiles Kora route registrations directly into an asynchronous Tokio + Hyper/Axum HTTP server capable of handling over 100,000 requests per second wi"
  },
  {
    "sec": "54",
    "title": "Application Bootstrapping & Dedicated Port 7582",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#app-bootstrap-port",
    "snippet": "Every Kora HTTP service initializes an application container via run() , attaches modular router classes via app.use(RouterClass) , and binds to the default por"
  },
  {
    "sec": "55",
    "title": "REST HTTP Verbs ( GET , POST , PUT , PATCH , DELETE )",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#rest-verbs",
    "snippet": "Route handlers live inside dedicated router or controller classes (never inside models/ or enums/ ). See examples/03_crud_products_api for a complete CRUD imple"
  },
  {
    "sec": "56",
    "title": "Request Extractors: Path, Query, Headers & JSON Body",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#request-extractors",
    "snippet": "Incoming requests expose typed accessors for route parameters, query strings, HTTP headers (returning Option<String> checked against null ), and validated JSON "
  },
  {
    "sec": "57",
    "title": "DTO Validation Defense & Schema Enforcement",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#dto-validation-defense",
    "snippet": "Incoming payloads are deserialized strictly into declarative model DTOs decorated with @required , @email , @min , and @max (see examples/10_dto_validation_and_"
  },
  {
    "sec": "58",
    "title": "Structured Responses, Status Codes & Error Envelopes",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#response-status-codes",
    "snippet": "All JSON responses automatically apply Kora's canonical kebab-case serialization and carry consistent HTTP status semantics distinguishing validation errors ( 4"
  },
  {
    "sec": "59",
    "title": "Zero-Config OpenAPI 3.1 & Swagger UI ( kora swagger )",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#openapi-swagger",
    "snippet": "crates/kora-cli/src/openapi.rs analyzes your AST directly to discover routes, HTTP verbs, request DTOs, response models, and algebraic enums - generating a stan"
  },
  {
    "sec": "60",
    "title": "Dynamic SEO Meta Tags & Client Geo-Header Routing",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#seo-geo-headers",
    "snippet": "For public web backends and storefronts (see examples/03_crud_products_api ), kora-http supports dynamic OpenGraph/Twitter meta synthesis and edge geolocation h"
  },
  {
    "sec": "61",
    "title": "Onion-Model Middleware Execution Order",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#middleware-pipeline",
    "snippet": "Middleware in crates/kora-http/src/middleware wraps route handlers in deterministic order: incoming requests pass through Correlation IDs &rarr; Security Header"
  },
  {
    "sec": "62",
    "title": "HTTP Security Headers (HSTS, CSP, Frame Guard)",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#security-headers",
    "snippet": "The built-in security middleware hardens every HTTP response against clickjacking, MIME sniffing, and protocol downgrade attacks: Header Default Policy Threat M"
  },
  {
    "sec": "63",
    "title": "Strict CORS Policy Engine",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#cors-engine",
    "snippet": "Configure explicit origin allowlists, allowed HTTP methods, exposed headers, and credential policies. Wildcard origins combined with credentials are rejected by"
  },
  {
    "sec": "64",
    "title": "Sliding-Window & Token-Bucket Rate Limiting",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#rate-limiting",
    "snippet": "Backed by lock-free atomic counters or the Redis-compatible KeyValueStore , Kora rate limiters emit X-RateLimit-Limit , X-RateLimit-Remaining , and HTTP 429 Too"
  },
  {
    "sec": "65",
    "title": "Circuit Breaker State Machine",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#circuit-breaker",
    "snippet": "Downstream HTTP and database calls are guarded by a three-state resilience breaker: Closed (Normal) All requests flow through normally while sliding-window erro"
  },
  {
    "sec": "66",
    "title": "Request Correlation IDs & Structured JSON Access Logs",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#correlation-logging",
    "snippet": "Every request receives or propagates a X-Request-Id / W3C traceparent header across async tasks, database queries, and structured JSON log lines emitted by kora"
  },
  {
    "sec": "67",
    "title": "Payload Size Bounds & Response Compression",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#body-limits-compression",
    "snippet": "Enforce explicit per-route request body caps (preventing memory exhaustion DoS) alongside automatic Gzip/Brotli response compression for JSON and static payload"
  },
  {
    "sec": "68",
    "title": "Unified Three-Tier Persistence Architecture",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#orm-three-tiers",
    "snippet": "Tier 1: Relational SQL PostgreSQL, MySQL 8.x, SQLite, and Spanner with dialect-aware parameterized query generation and ACID transactions. Tier 2: NoSQL Documen"
  },
  {
    "sec": "69",
    "title": "Dialect Adaptation & Identifier Escaping",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#sql-dialects",
    "snippet": "crates/kora-orm/src/dialect.rs automatically adapts parameter bind placeholders and identifier quoting to eliminate dialect lock-in and SQL injection vectors: D"
  },
  {
    "sec": "70",
    "title": "Declaring Relational Entities ( @table & @id )",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#entity-models",
    "snippet": "Database table entities are isolated inside entities/ and never mixed with HTTP transport DTOs in models/ . kora entities/order.entity.kora Copy @table ( \"order"
  },
  {
    "sec": "71",
    "title": "100% Parameterized Query Builder, Real SQLx Pools & Cursor Pagination",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#parameterized-query-builder",
    "snippet": "crates/kora-orm/src/query.rs enforces parameterized value binding for every WHERE , JOIN , GROUP BY , HAVING , ORDER BY , and LIMIT/OFFSET clause. Database prov"
  },
  {
    "sec": "72",
    "title": "ACID Transactions, Savepoints & Rollback Safety",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#acid-transactions",
    "snippet": "Financial transfers, inventory reservations, and invoice creations execute inside atomic transactions managed by crates/kora-orm/src/transaction.rs . Any error "
  },
  {
    "sec": "73",
    "title": "Schema Auto-Sync, Migrations & Seeders ( kora db )",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#migrations-cli",
    "snippet": "Manage relational schema evolution directly from the CLI using crates/kora-orm/src/migration.rs : bash Copy kora db migrate # Execute pending SQL migrations in "
  },
  {
    "sec": "74",
    "title": "NoSQL Document Store (MongoDB-Compatible @collection )",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#nosql-document-store",
    "snippet": "crates/kora-orm/src/nosql.rs provides a native document engine supporting schema-free JSON/BSON documents, dot-path nested field queries ( user.profile.country "
  },
  {
    "sec": "75",
    "title": "In-Memory Key-Value & Caching Tier (Redis-Compatible)",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#redis-kv-store",
    "snippet": "crates/kora-orm/src/kv.rs delivers thread-safe key-value storage with millisecond TTL expiration, atomic rate-limit counters ( incr , decr ), structured hash ma"
  },
  {
    "sec": "76",
    "title": "Cryptography, Distributed IDs & Exact Financial Money ( kora-crypto , kora-id , kora-money )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#email-engine",
    "snippet": "Financial and security-sensitive backends must never rely on floating-point math or ad-hoc hashing. Kora provides dedicated, RFC-tested crates: Crate Implemente"
  },
  {
    "sec": "77",
    "title": "Timezones, Layered Config, Feature Flags & Validation ( kora-time , kora-config , kora-validate )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#media-image-pipeline",
    "snippet": "Standardized operational primitives keep business rules deterministic across environments and test suites: kora-time : RFC 3339 / ISO-8601 KoraDateTime , fixed-"
  },
  {
    "sec": "78",
    "title": "Caching, Singleflight, Fencing Locks & Outbound HTTP Client ( kora-cache , kora-http-client )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#pdf-generation",
    "snippet": "High-throughput services rely on stampede protection and resilient upstream communication: kora-cache : Bounded LRU+TTL TtlCache with tag-based bulk invalidatio"
  },
  {
    "sec": "79",
    "title": "PDF Invoice Builder, Streaming Excel/CSV, Media & Email ( kora-runtime )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#excel-csv-export",
    "snippet": "kora-runtime bundles native document generation (deterministic PDF invoices and multi-sheet Excel/RFC-4180 CSV with formula-injection escaping), magic-byte medi"
  },
  {
    "sec": "80",
    "title": "Hardened Local Disk & Object Storage ( kora-runtime/src/storage )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#s3-object-storage",
    "snippet": "LocalDiskStorageDriver performs atomic temp-file + rename disk writes strictly jailed inside the configured root directory (blocking CWE-22 path traversal), com"
  },
  {
    "sec": "81",
    "title": "Observability: Redacted JSON Logs, Prometheus Metrics & Health Probes ( kora-observability )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#observability-telemetry",
    "snippet": "crates/kora-observability emits structured JSON logs with LogLevel filtering and automatic PII/secret redaction, renders standard Prometheus /metrics text expos"
  },
  {
    "sec": "82",
    "title": "Span Profiler & Real Quantitative Benchmarks ( kora-profiler , kora-bench )",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#profiler-benchmarks",
    "snippet": "SpanProfiler computes exact p50 , p95 , p99 , min/avg/max latencies with JSON export, while BenchmarkHarness::run_sync powers kora bench with real warmup + meas"
  },
  {
    "sec": "83",
    "title": "Work-Stealing Async Runtime & Structured Tasks",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#async-runtime-model",
    "snippet": "async fn functions compile into zero-cost Rust state-machine futures scheduled across Tokio worker threads. Lightweight green tasks handle tens of thousands of "
  },
  {
    "sec": "84",
    "title": "Actor Model & Isolated Mailboxes ( tell & ask )",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#actor-model",
    "snippet": "Actors encapsulate mutable state completely inside a single sequential message processor. External callers never mutate actor state directly; they send typed en"
  },
  {
    "sec": "85",
    "title": "Bounded MPSC Typed Channels & Backpressure",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#mpsc-channels",
    "snippet": "Multi-Producer Single-Consumer channels enforce explicit buffer capacities so fast producers automatically yield when downstream workers saturate, preventing un"
  },
  {
    "sec": "86",
    "title": "Broadcast Fan-Out Event Channels",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#broadcast-channels",
    "snippet": "Fan-out channels deliver immutable domain events concurrently to multiple independent subscribers (metrics collectors, audit writers, WebSocket rooms) without c"
  },
  {
    "sec": "87",
    "title": "Lazy Stream Processing Pipelines ( kora-runtime/src/stream )",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#stream-pipelines",
    "snippet": "Process continuous data feeds with composable backpressure-aware operators ( map , filter , batch , fold , window ) for IoT telemetry, SIEM log ingestion, and E"
  },
  {
    "sec": "88",
    "title": "Synchronization Primitives ( Mutex , RwLock , AtomicInt )",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#sync-primitives",
    "snippet": "crates/kora-runtime/src/sync provides deadlock-aware async locks, read-heavy RwLock<T> guards, and lock-free AtomicInt counters backed by Rust's compile-time Se"
  },
  {
    "sec": "89",
    "title": "Memory Arenas & Lock-Free Collections",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#memory-arenas-lockfree",
    "snippet": "High-frequency workloads (see examples/25_hft_order_book and examples/97_lock_free_collections ) leverage bump-allocated request arenas in crates/kora-runtime/s"
  },
  {
    "sec": "90",
    "title": "Bounded Asynchronous Task Queues ( kora-queue )",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#background-queues",
    "snippet": "crates/kora-queue executes out-of-band jobs (emails, PDF generation, webhook retries, embedding ingestion) with priority lanes, exponential backoff retries, dea"
  },
  {
    "sec": "91",
    "title": "kora-realtime Bidirectional Socket Architecture",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#realtime-engine",
    "snippet": "crates/kora-realtime integrates directly with kora-http to upgrade HTTP/1.1 and HTTP/2 connections into multiplexed WebSocket sessions with heartbeat ping/pong "
  },
  {
    "sec": "92",
    "title": "Topic & Room Pub/Sub Broadcasting",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#topic-pubsub",
    "snippet": "Group active connections into isolated tenant or feature rooms (e.g., orders:tenant-42 , chat:room-general ). Domain mutation events are emitted strictly after "
  },
  {
    "sec": "93",
    "title": "Channel Presence, Heartbeat Eviction & SSE Replay",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#presence-tracking",
    "snippet": "RealtimeHub tracks room membership via join_room , heartbeat , leave_room , room_members , and evict_stale_members , enforces topic ACLs through ChannelAuthoriz"
  },
  {
    "sec": "94",
    "title": "Authenticated Subscriptions & Tenant Isolation",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#ws-authorization",
    "snippet": "Every WebSocket handshake and channel subscription validates JWT bearer tokens and tenant ownership rules through kora-auth , preventing cross-tenant channel ea"
  },
  {
    "sec": "95",
    "title": "High-Throughput IoT Telemetry & MQTT Bridging",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#iot-telemetry",
    "snippet": "Ingest thousands of sensor frames per second using bounded ingestion queues, ring buffers, and windowed anomaly detection (see examples/14_realtime_iot_telemetr"
  },
  {
    "sec": "96",
    "title": "Collaborative CRDTs, Gaming Sync & WebRTC Signaling",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#crdt-webrtc",
    "snippet": "Reference implementations in the catalog demonstrate conflict-free replicated data types ( examples/91_collaborative_crdt_doc ), WebRTC SFU signaling ( examples"
  },
  {
    "sec": "97",
    "title": "Modular Monolith & Bounded Contexts",
    "category": "Distributed",
    "url": "pages/microservices-events.html#modular-monolith",
    "snippet": "Start with a single compiled binary organized by isolated feature contexts ( catalog , billing , fulfillment ) communicating solely via typed interfaces and dom"
  },
  {
    "sec": "98",
    "title": "Edge API Gateway, Service Mesh & WAF",
    "category": "Distributed",
    "url": "pages/microservices-events.html#api-gateway-waf",
    "snippet": "Terminate TLS, enforce JWT verification, inspect request signatures, apply per-tenant rate limits, and route traffic across upstream clusters using native Kora "
  },
  {
    "sec": "99",
    "title": "Priority Job Queues, Cron Schedules & Cloud Event Bus ( kora-queue )",
    "category": "Distributed",
    "url": "pages/microservices-events.html#domain-event-bus",
    "snippet": "kora-queue provides priority queues ( JobPriority ), delayed run_at_ms scheduling, exponential backoff retries, deduplication keys, visibility-timeout reclamati"
  },
  {
    "sec": "100",
    "title": "Transactional Outbox Pattern",
    "category": "Distributed",
    "url": "pages/microservices-events.html#transactional-outbox",
    "snippet": "Eliminate dual-write failures between your database and message broker by persisting both the domain mutation and the outbox event row inside the same ACID tran"
  },
  {
    "sec": "101",
    "title": "Distributed SAGA & Compensating Transactions",
    "category": "Distributed",
    "url": "pages/microservices-events.html#distributed-saga",
    "snippet": "Coordinate multi-service workflows (Reserve Inventory &rarr; Charge Payment &rarr; Dispatch Shipment) via deterministic state machines where any downstream fail"
  },
  {
    "sec": "102",
    "title": "Raft Consensus, Distributed KV & Lock Managers",
    "category": "Distributed",
    "url": "pages/microservices-events.html#raft-consensus-locks",
    "snippet": "Kora's zero-GC predictable timing enables infrastructure-grade consensus protocols, replicated key-value clusters, and fencing-token distributed locks (see exam"
  },
  {
    "sec": "103",
    "title": "Containerization, Health Probes & Kubernetes Rollouts",
    "category": "Distributed",
    "url": "pages/microservices-events.html#kubernetes-deployment",
    "snippet": "Because Kora compiles to small, self-contained native binaries with sub-10ms cold start times and minimal RSS memory footprints, Kora containers run cleanly on "
  },
  {
    "sec": "104",
    "title": "OWASP Argon2id Password Hashing ( kora-auth )",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#argon2id-hashing",
    "snippet": "crates/kora-auth hashes credentials using memory-hard Argon2id with cryptographically secure random per-user salts, resisting GPU and ASIC brute-force cracking "
  },
  {
    "sec": "105",
    "title": "RFC 7519 HS256 JWT, API Keys, Webhooks & Signed Cookies",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#jwt-constant-time",
    "snippet": "kora-auth issues and verifies standards-compliant 3-part Base64URL HS256 JWTs ( sign_jwt_hs256 / verify_jwt_hs256 ) in constant time with explicit algorithm pin"
  },
  {
    "sec": "106",
    "title": "RBAC, Tenant Isolation & Zero-Trust Policy Enforcement",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#rbac-zero-trust",
    "snippet": "Backend services remain the sole authoritative enforcement point for roles, ownership boundaries, and prices. Frontend-supplied roles or totals are never truste"
  },
  {
    "sec": "107",
    "title": "Compile-Time Memory Safety ( #![forbid(unsafe_code)] )",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#memory-safety-no-unsafe",
    "snippet": "Both the Kora workspace ( Cargo.toml lints) and every Rust crate emitted by kora-codegen enforce unsafe_code = \"forbid\" . Buffer overflows, use-after-free, doub"
  },
  {
    "sec": "108",
    "title": "Parser DoS Limits & SQL Injection Immunity",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#parser-dos-sqli",
    "snippet": "kora-parser bounds nesting recursion depth to defeat stack-overflow DoS inputs, while kora-orm requires parameterized queries and strict dialect identifier quot"
  },
  {
    "sec": "109",
    "title": "Defenses Against CWE-22, SVG XSS, Decompression Bombs & CRLF",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#cwe-defenses",
    "snippet": "Vulnerability Class Hardened Defense in Kora CWE-22 Path Traversal Canonical path containment checks against workspace/storage root boundaries Decompression Bom"
  },
  {
    "sec": "110",
    "title": "Continuous CodeQL Scanning & Compliance Ledgers",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#codeql-ci-audits",
    "snippet": "The repository enforces automated GitHub CodeQL static analysis, Rust clippy verification, and cryptographic audit trails (see examples/85_secret_management_vau"
  },
  {
    "sec": "111",
    "title": "Canonical Clean Architecture Directory Layout",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#standard-directory-tree",
    "snippet": "Every production Kora project follows a predictable, compiler-verified tree that enables instant onboarding across large engineering teams: text Copy my-service"
  },
  {
    "sec": "112",
    "title": "Strict Segregation: entities/ vs models/",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#entities-vs-models",
    "snippet": "Database table structures ( entities/ ) frequently contain sensitive columns such as passwordHash , internal audit fields, or tenant partition keys. Separating "
  },
  {
    "sec": "113",
    "title": "Feature-Sliced Domain Architecture",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#feature-sliced-modules",
    "snippet": "For large enterprise services (see examples/09_enterprise_clean_architecture with 40+ files), co-locate each domain slice under src/features/<feature-name>/ wit"
  },
  {
    "sec": "114",
    "title": "Official Project Templates",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#official-project-templates",
    "snippet": "REST API Service Clean Architecture HTTP server on port 7582 , DTO validation, OpenAPI 3.1 Swagger, and /health . Event-Driven Microservice Outbox table, domain"
  },
  {
    "sec": "115",
    "title": "Scaffolding with kora create , kora init & kora g feature",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#cli-generators",
    "snippet": "bash Copy # Create a new standalone project kora create billing-service # Or initialize inside an existing directory safely kora init # Generate a full Clean Ar"
  },
  {
    "sec": "116",
    "title": "Production Multi-Stage Docker Builds",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#docker-production-builds",
    "snippet": "Compile your Kora service into a stripped native release binary inside a builder stage and copy only the final executable into a minimal runtime stage for tiny "
  },
  {
    "sec": "117",
    "title": "Stage 1: Lexical Analysis ( kora-lexer & kora-span )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-lexer-span",
    "snippet": "kora-span maintains an immutable SourceMap mapping byte offsets ( BytePos ) to file IDs, line numbers, and columns. kora-lexer scans UTF-8 character streams int"
  },
  {
    "sec": "118",
    "title": "Stage 2: Recursive Descent & Pratt Parsing ( kora-parser & kora-ast )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-parser-ast",
    "snippet": "kora-parser parses top-level items ( model , class , interface , enum , fn , import ) with recursive descent and expressions using Pratt operator-precedence cli"
  },
  {
    "sec": "119",
    "title": "Stage 3: HIR Lowering, Imports & Purity Guard ( kora-hir )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-hir",
    "snippet": "kora-hir lowers AST modules into a High-Level Intermediate Representation ( HirModule ), resolves lexical scopes and cross-file relative imports, registers buil"
  },
  {
    "sec": "120",
    "title": "Stage 4: Hindley-Milner Type Inference & Conformance ( kora-ty )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-type-checker",
    "snippet": "kora-ty runs bidirectional type inference ( TypeInferenceEngine ), resolves generic collection method signatures, verifies exhaustive match coverage on algebrai"
  },
  {
    "sec": "121",
    "title": "Stage 5: Affine Ownership & Escape Analysis ( kora-ownership )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-ownership",
    "snippet": "Instead of forcing backend developers to hand-annotate Rust lifetime parameters ( 'a ), kora-ownership performs automatic escape analysis and builds an Ownershi"
  },
  {
    "sec": "122",
    "title": "Stage 6: Verified Safe Rust Emission ( kora-codegen )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-codegen",
    "snippet": "kora-codegen::generate_rust emits idiomatic, strictly safe Rust code stamped with #![forbid(unsafe_code)] . It lowers models into serde structs with kebab-case "
  },
  {
    "sec": "123",
    "title": "Stages 7 & 8: Cargo/LLVM Compilation & Native Execution",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-llvm-binary",
    "snippet": "The generated crate is compiled inside .kora-build/ using Cargo and LLVM optimizations, linking directly against kora-runtime , kora-http , kora-orm , and kora-"
  },
  {
    "sec": "124",
    "title": "Complete Compiler Diagnostics Catalog ( E1001 - E5004 )",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#diagnostics-catalog",
    "snippet": "Code Category Description & Remedy E1001 Filesystem Source file not found; CLI detects repo examples and prints exact copy-paste path. E1002 Filesystem Provided"
  },
  {
    "sec": "125",
    "title": "Compiler Frontend Crates (5 Crates)",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-compiler-frontend",
    "snippet": "Crate Path Core Responsibilities & Public Types kora-span crates/kora-span Span , BytePos , SourceMap for byte-exact source locations and line/column mapping. k"
  },
  {
    "sec": "126",
    "title": "Semantic Analysis, Ownership & Codegen Crates (4 Crates)",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-semantic-backend",
    "snippet": "Crate Path Core Responsibilities & Public Types kora-hir crates/kora-hir lower_and_resolve() , lexical scopes, prelude symbols, verify_architectural_purity() . "
  },
  {
    "sec": "127",
    "title": "Backend Platform, Runtime, Web, ORM, Security, Events & Realtime Crates (7 Crates)",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-runtime-data",
    "snippet": "Crate Path Core Responsibilities & Modules kora-backend crates/kora-backend Unified Backend Platform: type-safe ServiceContainer (Singleton/Transient/Scoped), m"
  },
  {
    "sec": "128",
    "title": "Essential Backend Standard Library Crates (8 Crates)",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-backend-stdlib",
    "snippet": "Crate Path Core Production Capabilities kora-crypto crates/kora-crypto SHA-256/512, HMAC-SHA256/512, RFC 5869 HKDF-SHA256, RFC 2898 PBKDF2-HMAC-SHA256, OS CSPRN"
  },
  {
    "sec": "129",
    "title": "Async Ops, Quality, Benchmarking & CLI Crates (9 Crates)",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-developer-tooling",
    "snippet": "Crate Path Core Responsibilities kora-queue crates/kora-queue JobPriority queues, delayed scheduling, exponential backoff, dedup keys, visibility timeouts, job "
  },
  {
    "sec": "130",
    "title": "Unidirectional Dependency Discipline & Workspace Lints",
    "category": "33 Crates",
    "url": "pages/crates-reference.html#crates-dependency-graph",
    "snippet": "Workspace boundaries prevent circular crate coupling: lower-level crates ( kora-span , kora-ast ) have zero dependencies on upper layers, while root Cargo.toml "
  },
  {
    "sec": "131",
    "title": "Native Unit & Peak Load Testing ( kora-testing )",
    "category": "Roadmap & Testing",
    "url": "pages/language-gap-analysis.html#testing-unit-load",
    "snippet": "Every reference example and production feature ships dual test suites under tests/ : deterministic unit tests ( *_unit.test.kora ) and concurrency load tests ( "
  },
  {
    "sec": "132",
    "title": "Quantitative Benchmarks & Memory Footprint",
    "category": "Roadmap & Testing",
    "url": "pages/language-gap-analysis.html#benchmarks-profile",
    "snippet": "Run kora bench to execute real warmup + measured throughput and p50 / p95 / p99 latency microbenchmarks powered by BenchmarkHarness::run_sync and compare_baseli"
  },
  {
    "sec": "133",
    "title": "Honest Engineering Gap Analysis",
    "category": "Roadmap & Testing",
    "url": "pages/language-gap-analysis.html#gap-analysis-types-memory",
    "snippet": "Kora is in active public beta. The following technical matrix distinguishes battle-tested capabilities from active R&D areas: Domain Current Capability Active N"
  },
  {
    "sec": "134",
    "title": "Four-Phase P0-P3 Evolution Roadmap",
    "category": "Roadmap & Testing",
    "url": "pages/language-gap-analysis.html#evolution-roadmap",
    "snippet": "Phase P0: Core Language & Purity Complete compiler pipeline, Hindley-Milner inference, E5001-E5004 Clean Architecture guards, and 103 verified examples. Phase P"
  },
  {
    "sec": "135",
    "title": "Contributing, PR Conventions & RFC Process",
    "category": "Roadmap & Testing",
    "url": "pages/language-gap-analysis.html#contributing-rfcs",
    "snippet": "Contributions are welcomed at github.com/Kora-lang/kora-framework . Pull requests follow Conventional Commits ( feat: , fix: , refactor: , docs: ) and are autom"
  },
  {
    "sec": "136",
    "title": "Direct Script Execution & kora run",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-direct-run",
    "snippet": "Execute any standalone .kora or .kr file directly without project boilerplate, or run kora run in a workspace directory to auto-discover src/main.kora or kora.t"
  },
  {
    "sec": "137",
    "title": "Instant Live Watch Mode ( kora watch / kora w )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-watch",
    "snippet": "Monitors project source files and triggers sub-second incremental checks and restarts whenever files are saved: kora watch or kora watch src/main.kora ."
  },
  {
    "sec": "138",
    "title": "Static Verification ( kora check ) & Native Release Builds ( kora build )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-check-build",
    "snippet": "bash Copy kora check src/main.kora # Syntax, types, single-null, and E5001-E5004 checks (zero codegen) kora build src/main.kora # Produces standalone optimized "
  },
  {
    "sec": "139",
    "title": "Canonical Code Formatter ( kora fmt )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-fmt",
    "snippet": "Powered by kora-fmt , enforces uniform 4-space indentation, brace placement, and spacing across the entire team: bash Copy kora fmt . # Format all .kora and .kr"
  },
  {
    "sec": "140",
    "title": "Native Test Runner ( kora test )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-test",
    "snippet": "Compiles and executes unit tests and peak load suites with structured pass/fail reporting and automatic teardown execution: kora test tests/user_unit.test.kora "
  },
  {
    "sec": "141",
    "title": "Project & Feature Generators ( create , init , g feature )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-scaffolding",
    "snippet": "bash Copy kora create orders-api # Create new Clean Architecture project kora init # Initialize inside current directory safely kora g feature invoices # Genera"
  },
  {
    "sec": "142",
    "title": "Database CLI ( kora db ) & OpenAPI Generator ( kora swagger )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-db-swagger",
    "snippet": "bash Copy kora db migrate # Run SQL migrations kora db sync # Sync database schema with @table entities kora db seed # Populate initial seed data kora db refres"
  },
  {
    "sec": "143",
    "title": "Package Manager & Lockfile ( kora pkg )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-pkg",
    "snippet": "Backed by crates/kora-pkg , resolves SemVer dependency trees declared in kora.toml and pins cryptographic SHA-256 checksums inside kora.lock : bash Copy kora pk"
  },
  {
    "sec": "144",
    "title": "Catalog Example Runner ( kora example )",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-examples-catalog",
    "snippet": "Browse and bootstrap any of the official catalog projects directly from the terminal via crates/kora-cli/src/examples.rs : bash Copy kora example list kora exam"
  },
  {
    "sec": "145",
    "title": "Compiler Inspection, Diagnostics & Maintenance Commands",
    "category": "CLI & pkg",
    "url": "pages/cli-tooling.html#cli-compiler-inspection",
    "snippet": "bash Copy kora tokens file.kora # Dump lexical token stream kora ast file.kora # Dump parsed Abstract Syntax Tree kora codegen file.kora # Print generated #![fo"
  },
  {
    "sec": "146",
    "title": "Extension Installation, Secondary Side Bar & Kora File Icons",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#vscode-secondary-sidebar",
    "snippet": "Install the official Kora extension locally into VS Code, Antigravity IDE, VS Code Insiders, and Cursor in one command: bash Copy cd integrations/vscode node ./"
  },
  {
    "sec": "147",
    "title": "Semantic Intent Engine & Proposal-First Refactoring",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#ai-agent-intent",
    "snippet": "Powered by intent-understanding-engine.js and kora-copilot-engine.js , the assistant distinguishes read-only explanations and code audits from authorized code m"
  },
  {
    "sec": "148",
    "title": "Workspace Context Engine ( @file: , @folder: & Active File Attach)",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#context-mentions-attachments",
    "snippet": "workspace-context-engine.js indexes project files ( .kora , .kr , .md , .json , .toml , .rs , .js , .ts , .py ) and directories to supply four fast context-atta"
  },
  {
    "sec": "149",
    "title": "Multi-Provider AI (Local Ollama, GitHub Models, Gemini & Anthropic)",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#multi-provider-ai",
    "snippet": "Run completely offline via ollama-discovery-service.js (auto-discovering local Ollama endpoints and ranking coding models like qwen2.5-coder:7b ), or connect cl"
  },
  {
    "sec": "150",
    "title": "Active File Inspector, CodeLens & Live Diagnostics",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#active-inspector-codelens",
    "snippet": "Real-time debounced validation runs kora check as you edit, rendering inline squiggles, architecture classification pills (Runnable Entrypoint, Test Suite, Cont"
  },
  {
    "sec": "151",
    "title": "JSON-RPC 2.0 Language Server ( kora-lsp ), Rename Refactoring & DAP Debugger",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#lsp-neovim-vim",
    "snippet": "crates/kora-lsp exposes standards-compliant completion, hover documentation, go-to-definition ( F12 ), document outline symbols, whole-identifier symbol rename "
  },
  {
    "sec": "152",
    "title": "DevContainer, GitHub Action, Pre-Commit & Systemd Units",
    "category": "IDE & LSP",
    "url": "pages/vscode-extension.html#ci-systemd-precommit",
    "snippet": "Explore integrations/ for turnkey production automation: github-action/action.yml for CI pipelines, pre-commit/.pre-commit-hooks.yaml for kora fmt --check , dev"
  },
  {
    "sec": "153",
    "title": "Core Language, Clean Architecture & Master Showcase (01-14, 104)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "Foundational REST APIs, Clean Architecture DI, CRUD with SEO/Geo, MySQL ORM, Argon2id JWT Auth, WebSockets, Actors, OpenAPI 3.1, Enterprise Showcase, DTO defens"
  },
  {
    "sec": "154",
    "title": "Data Structures, Type Inference & Persistence (15-23)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "Sequential collections, associative maps, set algebra, specialized algorithmic trees/graphs/caches, Hindley-Milner type inference, async streams/arenas, Redis K"
  },
  {
    "sec": "155",
    "title": "FinTech, Core Banking & Quantitative Trading (24-33)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "Double-entry core banking ledgers, HFT limit order books, payment gateway orchestration, real-time fraud scoring, crypto derivatives exchanges, market makers, c"
  },
  {
    "sec": "156",
    "title": "Healthcare, Clinical Systems & Genomics (34-42)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "HIPAA-compliant EHR platforms, HL7 FHIR interoperability hubs, telemedicine consultations, ICU real-time vitals telemetry, PACS radiology metadata, pharmacy int"
  },
  {
    "sec": "157",
    "title": "Distributed Cloud Infrastructure & Consensus (43-52)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "Raft consensus protocols, distributed KV stores, service mesh proxies, distributed job schedulers, cloud event buses, cache clusters, API Gateway/WAF, blob stor"
  },
  {
    "sec": "158",
    "title": "E-Commerce, Supply Chain & Logistics (53-62)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "Multi-warehouse inventory matrices, dynamic promotions pricing, order fulfillment SAGAs, last-mile dispatch routing, marketplace vendor settlements, actor-based"
  },
  {
    "sec": "159",
    "title": "Industrial IoT, Robotics & SCADA Control (63-71)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "MQTT industrial brokers, smart grid energy monitors, fleet geofencing telematics, predictive maintenance sensors, autonomous rover command loops, cold-chain gua"
  },
  {
    "sec": "160",
    "title": "AI Engineering, LLM Orchestration & Vector Search (72-81)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "HNSW vector indexing, multi-step LLM agent orchestrators, RAG knowledge pipelines, ML feature stores, model inference gateways, prompt evaluation benches, embed"
  },
  {
    "sec": "161",
    "title": "Cybersecurity, Identity & Zero-Trust (82-89)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "OAuth2/OIDC identity servers, zero-trust policy enforcers, threat intelligence aggregators, secret vaults, SIEM log pipelines, FIDO2 hardware token verification"
  },
  {
    "sec": "162",
    "title": "Realtime Media, Collaborative Sync & Storage Engines (90-103)",
    "category": "103 Examples",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "WebRTC SFU signaling, CRDT collaborative documents, multi-room chat clusters, live audio transcoders, whiteboard meshes, gaming state sync, VOD transmuxers, loc"
  }
];
