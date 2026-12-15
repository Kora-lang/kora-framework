/**
 * Auto-generated Kora Documentation Search Index (scripts/sync_ecosystem.py)
 * Total indexed technical sections & examples: 268
 */
window.KORA_SEARCH_INDEX = [
  {
    "sec": "03",
    "title": "Live Language Blueprint",
    "category": "Overview",
    "url": "index.html#interactive-showcase",
    "snippet": "5 interactive modules HTTP API Clean Arch DI Collections Multi-Engine ORM Actors kora server.kora Copy model Greeting { message: String timestamp: Int } class HealthRouter { i"
  },
  {
    "sec": "01",
    "title": "Live Telemetry — github.com/Kora-lang/kora-framework",
    "category": "Overview",
    "url": "index.html#live-telemetry",
    "snippet": "Open Repository → Repository Views Live visitor counter GitHub Stars -- Live API count Forks -- Community clones Latest Release v0.18.0 Active main Rust Crates 33 0% unsafe co"
  },
  {
    "sec": "02",
    "title": "Six Non-Negotiable Compiler Guarantees",
    "category": "Overview",
    "url": "index.html#core-philosophy",
    "snippet": "Read Clean Architecture Spec → 01 / ARCHITECTURE Compiler-Enforced Clean Architecture Rules E5001 – E5004 verify layer boundaries statically. Enums, models, interfaces, servic"
  },
  {
    "sec": "04",
    "title": "Cross-Platform Installation",
    "category": "Overview",
    "url": "index.html#quick-install",
    "snippet": "Install the native Kora compiler, CLI driver, Bash/Zsh/Fish shell completions, Linux MIME associations, and VS Code / Antigravity IDE extension in a single command. Your opera"
  },
  {
    "sec": "05",
    "title": "The 8-Stage Compiler Pipeline",
    "category": "Overview",
    "url": "index.html#compiler-pipeline-overview",
    "snippet": "Compiler Internals & Diagnostics → STAGE 01 kora-lexer & kora-span Zero-copy UTF-8 tokenization with exact byte spans. STAGE 02 kora-parser Recursive descent items + Pratt exp"
  },
  {
    "sec": "06",
    "title": "20 Deep Documentation Chapters (162 Sections)",
    "category": "Overview",
    "url": "index.html#documentation-map",
    "snippet": "Press Ctrl+K anywhere to search all 162 sections Installation & Setup Linux, macOS, Windows, AppImage, Docker, Cargo, npm, completions, doctor. SEC 09-20 12 sections Fundament"
  },
  {
    "sec": "07",
    "title": "Platform Implementation Matrix",
    "category": "Overview",
    "url": "index.html#implementation-matrix",
    "snippet": "Subsystem Workspace Crates Status Compiler Frontend kora-lexer , kora-parser , kora-ast , kora-hir Ready Types & Ownership kora-ty , kora-ownership , kora-codegen Ready Runtim"
  },
  {
    "sec": "08",
    "title": "Official Endpoints",
    "category": "Overview",
    "url": "index.html#community-ecosystem",
    "snippet": "Official Website kora-lang.org GitHub Repository Kora-lang/kora-framework Releases & Binaries v0.18.0 Discussions & RFCs"
  },
  {
    "sec": "09",
    "title": "System Prerequisites & Supported Platforms",
    "category": "Installation",
    "url": "pages/installation.html#system-prerequisites",
    "snippet": "Because Kora compiles source code into native #![forbid(unsafe_code)] Rust binaries optimized by LLVM, the Rust stable toolchain ( rustc and cargo ) is required for building n"
  },
  {
    "sec": "10",
    "title": "Automated Installer for Linux & macOS",
    "category": "Installation",
    "url": "pages/installation.html#install-linux-macos",
    "snippet": "The official shell installer downloads or builds the release binary, configures your shell PATH , installs Bash/Zsh/Fish completions, registers Linux MIME types for .kora and "
  },
  {
    "sec": "11",
    "title": "Automated Installer for Windows (PowerShell)",
    "category": "Installation",
    "url": "pages/installation.html#install-windows",
    "snippet": "On Windows 10 and 11, run the official PowerShell installer. It creates %USERPROFILE%\\.kora\\bin , updates the User PATH environment variable, registers .kora and .kr file asso"
  },
  {
    "sec": "12",
    "title": "Portable Linux AppImage (Zero-Install)",
    "category": "Installation",
    "url": "pages/installation.html#install-appimage",
    "snippet": "For air-gapped environments, CI runners, or Linux distributions where you prefer a single self-contained binary with zero global installation steps, download the latest AppIma"
  },
  {
    "sec": "13",
    "title": "Containerized Execution via Docker (GHCR)",
    "category": "Installation",
    "url": "pages/installation.html#install-docker",
    "snippet": "Run Kora inside a deterministic, reproducible container image published to GitHub Container Registry. Ideal for CI/CD pipelines, Kubernetes build agents, and sandboxed evaluat"
  },
  {
    "sec": "14",
    "title": "Building & Installing from Source with Cargo",
    "category": "Installation",
    "url": "pages/installation.html#install-cargo-source",
    "snippet": "Contributor and systems engineers can compile all 33 workspace crates and install the kora CLI directly from the canonical Git repository on GitHub . bash Build from Source Co"
  },
  {
    "sec": "15",
    "title": "Node.js & npm Wrapper Package",
    "category": "Installation",
    "url": "pages/installation.html#install-npm",
    "snippet": "Teams running polyglot TypeScript/JavaScript monorepos can also invoke Kora through the wrapper package located in packages/npm/ . bash Copy # Link locally from a cloned repos"
  },
  {
    "sec": "16",
    "title": "Shell Auto-Completions (Bash, Zsh & Fish)",
    "category": "Installation",
    "url": "pages/installation.html#shell-completions",
    "snippet": "Kora ships official completion definitions inside integrations/completions/ for Bash, Zsh, and Fish so subcommands, flags, and file paths autocomplete natively in your termina"
  },
  {
    "sec": "17",
    "title": "Linux MIME Associations & IDE Extension Sync",
    "category": "Installation",
    "url": "pages/installation.html#mime-and-ide",
    "snippet": "On Linux desktops, Kora registers the text/x-kora MIME type from integrations/linux/kora.xml so file managers and editors automatically recognize .kora and .kr source files. b"
  },
  {
    "sec": "18",
    "title": "Verifying Your Installation with kora doctor",
    "category": "Installation",
    "url": "pages/installation.html#verify-doctor",
    "snippet": "Run kora doctor immediately after installation to inspect your compiler version, Rust toolchain availability, supported database engines, security runtime, and workspace valid"
  },
  {
    "sec": "19",
    "title": "Updating & Cleanly Uninstalling Kora",
    "category": "Installation",
    "url": "pages/installation.html#updating-kora",
    "snippet": "Keep your local compiler, shell completions, and IDE extension synchronized in a single command, or cleanly remove all installed artifacts whenever needed. bash Copy # Update "
  },
  {
    "sec": "20",
    "title": "Installation Troubleshooting & First Project",
    "category": "Installation",
    "url": "pages/installation.html#install-troubleshooting",
    "snippet": "Symptom / Error Root Cause Verified Remedy kora: command not found ~/.local/bin is not exported in your shell PATH Add export PATH=\"$HOME/.local/bin:$PATH\" to ~/.bashrc or ~/."
  },
  {
    "sec": "21",
    "title": "Lexical Structure, File Extensions & Comments",
    "category": "Language",
    "url": "pages/language-fundamentals.html#lexical-structure",
    "snippet": "Kora source files use the .kora (standard) or .kr (short) extension and must be UTF-8 encoded. Semicolons are optional across line boundaries; the parser uses newline-aware st"
  },
  {
    "sec": "22",
    "title": "Variables, Immutability (let vs var) & Scoping",
    "category": "Language",
    "url": "pages/language-fundamentals.html#variables-mutability",
    "snippet": "Kora encourages immutable bindings by default via let . Reassigning a let binding is rejected at compile time. Mutable state must be declared explicitly with var so ownership "
  },
  {
    "sec": "23",
    "title": "Primitive Types & Exact Numeric Widths",
    "category": "Language",
    "url": "pages/language-fundamentals.html#primitive-types",
    "snippet": "Kora exposes both ergonomic default primitives and exact machine-width numeric types for financial, cryptographic, protocol, and systems workloads. Kora Type Rust Lowered Type"
  },
  {
    "sec": "24",
    "title": "Bidirectional Hindley-Milner Type Inference",
    "category": "Language",
    "url": "pages/language-fundamentals.html#type-inference",
    "snippet": "The kora-ty crate implements a bidirectional Hindley-Milner-inspired inference engine. Local variable types, collection element types, closure parameters, and return types are"
  },
  {
    "sec": "25",
    "title": "First-Class null & Strict Exclusion of undefined",
    "category": "Language",
    "url": "pages/language-fundamentals.html#single-null",
    "snippet": "JavaScript and TypeScript developers suffer from the ambiguity of two absence values ( null and undefined ). Kora enforces a strict Single-Null Standard : absence is represent"
  },
  {
    "sec": "26",
    "title": "Strings, Character Literals & Formatting",
    "category": "Language",
    "url": "pages/language-fundamentals.html#string-literals",
    "snippet": "Kora distinguishes between UTF-8 strings (double quotes \"...\" ) and single Unicode scalar characters (single quotes 'c' ). Standard string concatenation and formatting compile"
  },
  {
    "sec": "27",
    "title": "Operators, Null Coalescing & Pratt Precedence",
    "category": "Language",
    "url": "pages/language-fundamentals.html#operators-precedence",
    "snippet": "Kora's parser implements a Pratt operator-precedence parser supporting arithmetic, comparison, logical, compound assignment, and null-coalescing operators ( ?? ). Precedence C"
  },
  {
    "sec": "28",
    "title": "Zero Implicit Coercion & Strict Compilation Rules",
    "category": "Language",
    "url": "pages/language-fundamentals.html#type-safety-rules",
    "snippet": "Kora never performs silent JavaScript-style type coercion (such as \"5\" + 3 == \"53\" or truthy integer coercions in if conditions). Conditions inside if and while must evaluate "
  },
  {
    "sec": "29",
    "title": "Conditionals & Iteration (if, for..in, while)",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#conditionals-loops",
    "snippet": "Kora uses clean parenthesis-free condition syntax with mandatory braces for readability and deterministic formatting via kora fmt . Loops support for..in over collections and "
  },
  {
    "sec": "30",
    "title": "Functions, Async Signatures & Return Types",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#functions-signatures",
    "snippet": "Functions are declared with fn (or async fn for non-blocking asynchronous operations). Explicit parameter and return types establish strict module boundaries while local bodie"
  },
  {
    "sec": "31",
    "title": "Closures, Arrow Functions & Higher-Order Functions",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#closures-lambdas",
    "snippet": "Kora supports concise TypeScript-style arrow closures (params) => expr and block closures (params) => { ... } . Closures power HTTP route handlers, stream transforms, and cust"
  },
  {
    "sec": "32",
    "title": "Algebraic Enums (Tagged Unions with Payloads)",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#algebraic-enums",
    "snippet": "Enums in Kora are full algebraic data types capable of carrying typed payloads per variant. In Clean Architecture projects, enums live exclusively inside dedicated enums/ modu"
  },
  {
    "sec": "33",
    "title": "Exhaustive Pattern Matching (match)",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#pattern-matching",
    "snippet": "The match expression destructures enum payloads, literals, Option , and Result values. The type checker verifies exhaustiveness so adding a new enum variant immediately flags "
  },
  {
    "sec": "34",
    "title": "Resilient Error Handling: Result, Option & try/catch/finally",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#error-handling",
    "snippet": "Kora treats domain errors as explicit, typed return values via Result<T, E> and Option<T> , while also offering structured try / catch / finally blocks for boundary resilience"
  },
  {
    "sec": "35",
    "title": "Parametric Generics & Type Parameters",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#generics",
    "snippet": "Models, classes, interfaces, enums, and functions accept angle-bracket type parameters ( <T, E> ) monomorphized at compile time by Rust/LLVM for zero runtime boxing overhead. "
  },
  {
    "sec": "36",
    "title": "Module Resolution, Named Imports & Virtual Stdlib Modules",
    "category": "Control Flow",
    "url": "pages/control-flow-functions.html#modules-imports",
    "snippet": "The compiler resolves both relative file imports ( import { User } from \"../models/user.model\" ) and built-in framework virtual modules (prefixed with kora/ or std/ ). Missing"
  },
  {
    "sec": "37",
    "title": "Struct-Free Hybrid Object Model (model vs class vs interface)",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#struct-free-model",
    "snippet": "Kora separates pure data from stateful behavior using three distinct, non-overlapping constructs: Construct Purpose Directory Location Behavior Allowed model Immutable data re"
  },
  {
    "sec": "38",
    "title": "Declarative Schema & Validation Attributes",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#schema-decorators",
    "snippet": "Fields on a model carry compile-time attributes consumed simultaneously by the ORM schema generator, the DTO request validator, and the OpenAPI 3.1 Swagger synthesizer. kora e"
  },
  {
    "sec": "39",
    "title": "Constructors (init) & Field Visibility Modifiers",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#constructors-visibility",
    "snippet": "Classes support public , private , protected , and readonly field modifiers along with constructor parameter promotion inside init(...) . kora Copy pub class PricingService { "
  },
  {
    "sec": "40",
    "title": "Interface Contracts & Static Conformance",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#interfaces-conformance",
    "snippet": "When a class declares implements SomeInterface , kora-ty verifies every method signature, parameter type, and return type. Omitting a required method emits error[E2002]: missi"
  },
  {
    "sec": "41",
    "title": "Compile-Time Dependency Injection & Cycle Detection",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#compile-time-di",
    "snippet": "Services receive dependencies exclusively through constructor injection via interfaces. During compilation, kora-ownership traverses the dependency graph and detects circular "
  },
  {
    "sec": "42",
    "title": "Architectural Purity Guards (E5001–E5004)",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#architectural-purity-guards",
    "snippet": "kora-hir::verify_architectural_purity inspects file paths relative to project layers and blocks architectural drift automatically during kora check , kora run , and IDE live e"
  },
  {
    "sec": "43",
    "title": "Enforced kebab-case API Serialization",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#kebab-case-serialization",
    "snippet": "API responses and transport DTOs serialize field names deterministically using kebab-case JSON keys (for example, userId serializes to user-id , statusCode to status-code , an"
  },
  {
    "sec": "44",
    "title": "Lean Entrypoint Composition (Application.bootstrap)",
    "category": "Clean Architecture",
    "url": "pages/oop-clean-arch.html#application-bootstrap",
    "snippet": "In structured projects, main.kora stays completely clean by encapsulating composition inside an Application class that instantiates repositories, services, and routers, mounts"
  },
  {
    "sec": "45",
    "title": "Sequential Collections (Vector, VecDeque, LinkedList, CircularBuffer)",
    "category": "Data Structures",
    "url": "pages/data-structures.html#sequential-structures",
    "snippet": "Sequential containers cover contiguous growable arrays, double-ended ring buffers, stacks, FIFO queues, fixed-size compile-time arrays, and multi-dimensional numeric grids (se"
  },
  {
    "sec": "46",
    "title": "Fixed Arrays, Matrices & Tensors",
    "category": "Data Structures",
    "url": "pages/data-structures.html#matrix-tensor",
    "snippet": "For quantitative finance, telemetry grids, and AI inference gateways, Kora provides FixedArray<T, N> , Matrix<T> , and Tensor<T> with safe bounds verification and cache-friend"
  },
  {
    "sec": "47",
    "title": "Associative Maps (HashMap, BTreeMap, OrderedMap, MultiMap, BiMap)",
    "category": "Data Structures",
    "url": "pages/data-structures.html#associative-maps",
    "snippet": "Key-value containers support map literals with inferred types as well as ordered, sorted, one-to-many, and bidirectional inverse-lookup maps (see examples/16_data_structures_a"
  },
  {
    "sec": "48",
    "title": "Set Collections & Set Algebra",
    "category": "Data Structures",
    "url": "pages/data-structures.html#sets-algebra",
    "snippet": "Set<T> / HashSet<T> , BTreeSet<T> , OrderedSet<T> , BitSet , and MultiSet<T> ship built-in mathematical set operations: union , intersection , difference , symmetric_differenc"
  },
  {
    "sec": "49",
    "title": "Tries, Radix Trees, Graphs & Union-Find",
    "category": "Data Structures",
    "url": "pages/data-structures.html#trees-tries-graphs",
    "snippet": "Prefix matching, HTTP routing tables, dependency resolution, and network topology analysis are native runtime primitives (see examples/18_data_structures_specialized and examp"
  },
  {
    "sec": "50",
    "title": "Priority Queues & Binary Heaps",
    "category": "Data Structures",
    "url": "pages/data-structures.html#priority-queues-heaps",
    "snippet": "Task schedulers, HFT order books, and Dijkstra shortest-path engines rely on PriorityQueue<T> and BinaryHeap<T> with deterministic O(log n) insertion and extraction. kora Copy"
  },
  {
    "sec": "51",
    "title": "Bounded Caches (LRUCache, LFUCache) & BloomFilter",
    "category": "Data Structures",
    "url": "pages/data-structures.html#caches-probabilistic",
    "snippet": "Protect databases from cache stampedes and hot-key storms using bounded O(1) eviction caches and probabilistic membership filters (see examples/103_bloom_cuckoo_filter_suite )"
  },
  {
    "sec": "52",
    "title": "Time & Space Complexity Matrix",
    "category": "Data Structures",
    "url": "pages/data-structures.html#complexity-matrix",
    "snippet": "Structure Lookup Insert Delete Ordering / Special Property Vector<T> O(1) by index O(1) amortized O(1) back / O(n) mid Contiguous cache-local slice VecDeque<T> O(1) by index O"
  },
  {
    "sec": "53",
    "title": "The kora-http Async Server Engine",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#http-engine-arch",
    "snippet": "kora-http compiles Kora route registrations directly into an asynchronous Tokio + Hyper/Axum HTTP server capable of handling over 100,000 requests per second with microsecond "
  },
  {
    "sec": "54",
    "title": "Application Bootstrapping & Dedicated Port 7582",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#app-bootstrap-port",
    "snippet": "Every Kora HTTP service initializes an application container via run() , attaches modular router classes via app.use(RouterClass) , and binds to the default port 7582 (or any "
  },
  {
    "sec": "55",
    "title": "REST HTTP Verbs (GET, POST, PUT, PATCH, DELETE)",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#rest-verbs",
    "snippet": "Route handlers live inside dedicated router or controller classes (never inside models/ or enums/ ). See examples/03_crud_products_api for a complete CRUD implementation. kora"
  },
  {
    "sec": "56",
    "title": "Request Extractors: Path, Query, Headers & JSON Body",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#request-extractors",
    "snippet": "Incoming requests expose typed accessors for route parameters, query strings, HTTP headers (returning Option<String> checked against null ), and validated JSON payloads. kora "
  },
  {
    "sec": "57",
    "title": "DTO Validation Defense & Schema Enforcement",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#dto-validation-defense",
    "snippet": "Incoming payloads are deserialized strictly into declarative model DTOs decorated with @required , @email , @min , and @max (see examples/10_dto_validation_and_types ). Invali"
  },
  {
    "sec": "58",
    "title": "Structured Responses, Status Codes & Error Envelopes",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#response-status-codes",
    "snippet": "All JSON responses automatically apply Kora's canonical kebab-case serialization and carry consistent HTTP status semantics distinguishing validation errors ( 400 / 422 ), aut"
  },
  {
    "sec": "59",
    "title": "Zero-Config OpenAPI 3.1 & Swagger UI (kora swagger)",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#openapi-swagger",
    "snippet": "crates/kora-cli/src/openapi.rs analyzes your AST directly to discover routes, HTTP verbs, request DTOs, response models, and algebraic enums — generating a standards-compliant"
  },
  {
    "sec": "60",
    "title": "Dynamic SEO Meta Tags & Client Geo-Header Routing",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#seo-geo-headers",
    "snippet": "For public web backends and storefronts (see examples/03_crud_products_api ), kora-http supports dynamic OpenGraph/Twitter meta synthesis and edge geolocation header inspectio"
  },
  {
    "sec": "60b",
    "title": "Angular-Style Kora Web UI (.html + .css + .kora), Dynamic [id] Routes & Auto SEO / GEO / LLM",
    "category": "HTTP & OpenAPI",
    "url": "pages/http-routing-openapi.html#reactive-web-ui-dynamic-routes",
    "snippet": "Kora's native Reactive Web UI engine ( crates/kora-codegen/src/web_view.rs + crates/kora-http/src/web_ui.rs ) keeps HTML pure ( *.page.html , *.component.html , or plain pages"
  },
  {
    "sec": "61",
    "title": "Onion-Model Middleware Execution Order",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#middleware-pipeline",
    "snippet": "Middleware in crates/kora-http/src/middleware wraps route handlers in deterministic order: incoming requests pass through Correlation IDs → Security Headers → CORS → Rate Limi"
  },
  {
    "sec": "62",
    "title": "HTTP Security Headers (HSTS, CSP, Frame Guard)",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#security-headers",
    "snippet": "The built-in security middleware hardens every HTTP response against clickjacking, MIME sniffing, and protocol downgrade attacks: Header Default Policy Threat Mitigated Strict"
  },
  {
    "sec": "63",
    "title": "Strict CORS Policy Engine",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#cors-engine",
    "snippet": "Configure explicit origin allowlists, allowed HTTP methods, exposed headers, and credential policies. Wildcard origins combined with credentials are rejected by policy validat"
  },
  {
    "sec": "64",
    "title": "Sliding-Window & Token-Bucket Rate Limiting",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#rate-limiting",
    "snippet": "Backed by lock-free atomic counters or the Redis-compatible KeyValueStore , Kora rate limiters emit X-RateLimit-Limit , X-RateLimit-Remaining , and HTTP 429 Too Many Requests "
  },
  {
    "sec": "65",
    "title": "Circuit Breaker State Machine",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#circuit-breaker",
    "snippet": "Downstream HTTP and database calls are guarded by a three-state resilience breaker: Closed (Normal) All requests flow through normally while sliding-window error rates and lat"
  },
  {
    "sec": "66",
    "title": "Request Correlation IDs & Structured JSON Access Logs",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#correlation-logging",
    "snippet": "Every request receives or propagates a X-Request-Id / W3C traceparent header across async tasks, database queries, and structured JSON log lines emitted by kora-observability "
  },
  {
    "sec": "67",
    "title": "Payload Size Bounds & Response Compression",
    "category": "Middleware",
    "url": "pages/middleware-ecosystem.html#body-limits-compression",
    "snippet": "Enforce explicit per-route request body caps (preventing memory exhaustion DoS) alongside automatic Gzip/Brotli response compression for JSON and static payloads above configu"
  },
  {
    "sec": "68",
    "title": "Unified Three-Tier Persistence Architecture",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#orm-three-tiers",
    "snippet": "Tier 1: Relational SQL PostgreSQL, MySQL 8.x, SQLite, and Spanner with dialect-aware parameterized query generation and ACID transactions. Tier 2: NoSQL DocumentStore MongoDB-"
  },
  {
    "sec": "69",
    "title": "Dialect Adaptation & Identifier Escaping",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#sql-dialects",
    "snippet": "crates/kora-orm/src/dialect.rs automatically adapts parameter bind placeholders and identifier quoting to eliminate dialect lock-in and SQL injection vectors: Database Engine "
  },
  {
    "sec": "70",
    "title": "Declaring Relational Entities (@table & @id)",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#entity-models",
    "snippet": "Database table entities are isolated inside entities/ and never mixed with HTTP transport DTOs in models/ . kora entities/order.entity.kora Copy @table ( \"orders\" ) pub model "
  },
  {
    "sec": "71",
    "title": "100% Parameterized Query Builder, Real SQLx Pools & Cursor Pagination",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#parameterized-query-builder",
    "snippet": "crates/kora-orm/src/query.rs enforces parameterized value binding for every WHERE , JOIN , GROUP BY , HAVING , ORDER BY , and LIMIT/OFFSET clause. Database provides real SQLx "
  },
  {
    "sec": "72",
    "title": "ACID Transactions, Savepoints & Rollback Safety",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#acid-transactions",
    "snippet": "Financial transfers, inventory reservations, and invoice creations execute inside atomic transactions managed by crates/kora-orm/src/transaction.rs . Any error or early return"
  },
  {
    "sec": "73",
    "title": "Schema Auto-Sync, Migrations & Seeders (kora db)",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#migrations-cli",
    "snippet": "Manage relational schema evolution directly from the CLI using crates/kora-orm/src/migration.rs : bash Copy kora db migrate # Execute pending SQL migrations in order kora db s"
  },
  {
    "sec": "74",
    "title": "NoSQL Document Store (MongoDB-Compatible @collection)",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#nosql-document-store",
    "snippet": "crates/kora-orm/src/nosql.rs provides a native document engine supporting schema-free JSON/BSON documents, dot-path nested field queries ( user.profile.country ), atomic updat"
  },
  {
    "sec": "75",
    "title": "In-Memory Key-Value & Caching Tier (Redis-Compatible)",
    "category": "Database & ORM",
    "url": "pages/database-orm.html#redis-kv-store",
    "snippet": "crates/kora-orm/src/kv.rs delivers thread-safe key-value storage with millisecond TTL expiration, atomic rate-limit counters ( incr , decr ), structured hash maps ( hset , hge"
  },
  {
    "sec": "76",
    "title": "Cryptography, Distributed IDs & Exact Financial Money (kora-crypto, kora-id, kora-money)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#email-engine",
    "snippet": "Financial and security-sensitive backends must never rely on floating-point math or ad-hoc hashing. Kora provides dedicated, RFC-tested crates: Crate Implemented Primitives & "
  },
  {
    "sec": "77",
    "title": "Timezones, Layered Config, Feature Flags & Validation (kora-time, kora-config, kora-validate)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#media-image-pipeline",
    "snippet": "Standardized operational primitives keep business rules deterministic across environments and test suites: kora-time : RFC 3339 / ISO-8601 KoraDateTime , fixed-offset timezone"
  },
  {
    "sec": "78",
    "title": "Caching, Singleflight, Fencing Locks & Outbound HTTP Client (kora-cache, kora-http-client)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#pdf-generation",
    "snippet": "High-throughput services rely on stampede protection and resilient upstream communication: kora-cache : Bounded LRU+TTL TtlCache with tag-based bulk invalidation ( invalidate_"
  },
  {
    "sec": "79",
    "title": "PDF Invoice Builder, Streaming Excel/CSV, Media & Email (kora-runtime)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#excel-csv-export",
    "snippet": "kora-runtime bundles native document generation (deterministic PDF invoices and multi-sheet Excel/RFC-4180 CSV with formula-injection escaping), magic-byte media inspection & "
  },
  {
    "sec": "80",
    "title": "Hardened Local Disk & Object Storage (kora-runtime/src/storage)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#s3-object-storage",
    "snippet": "LocalDiskStorageDriver performs atomic temp-file + rename disk writes strictly jailed inside the configured root directory (blocking CWE-22 path traversal), computes real cryp"
  },
  {
    "sec": "81",
    "title": "Observability: Redacted JSON Logs, Prometheus Metrics & Health Probes (kora-observability)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#observability-telemetry",
    "snippet": "crates/kora-observability emits structured JSON logs with LogLevel filtering and automatic PII/secret redaction, renders standard Prometheus /metrics text exposition (Counters"
  },
  {
    "sec": "82",
    "title": "Span Profiler & Real Quantitative Benchmarks (kora-profiler, kora-bench)",
    "category": "Runtime Libraries",
    "url": "pages/libraries-integrations.html#profiler-benchmarks",
    "snippet": "SpanProfiler computes exact p50 , p95 , p99 , min/avg/max latencies with JSON export, while BenchmarkHarness::run_sync powers kora bench with real warmup + measured throughput"
  },
  {
    "sec": "83",
    "title": "Work-Stealing Async Runtime & Structured Tasks",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#async-runtime-model",
    "snippet": "async fn functions compile into zero-cost Rust state-machine futures scheduled across Tokio worker threads. Lightweight green tasks handle tens of thousands of simultaneous so"
  },
  {
    "sec": "84",
    "title": "Actor Model & Isolated Mailboxes (tell & ask)",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#actor-model",
    "snippet": "Actors encapsulate mutable state completely inside a single sequential message processor. External callers never mutate actor state directly; they send typed enum messages asy"
  },
  {
    "sec": "85",
    "title": "Bounded MPSC Typed Channels & Backpressure",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#mpsc-channels",
    "snippet": "Multi-Producer Single-Consumer channels enforce explicit buffer capacities so fast producers automatically yield when downstream workers saturate, preventing unbounded heap gr"
  },
  {
    "sec": "86",
    "title": "Broadcast Fan-Out Event Channels",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#broadcast-channels",
    "snippet": "Fan-out channels deliver immutable domain events concurrently to multiple independent subscribers (metrics collectors, audit writers, WebSocket rooms) without cloning entire p"
  },
  {
    "sec": "87",
    "title": "Lazy Stream Processing Pipelines (kora-runtime/src/stream)",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#stream-pipelines",
    "snippet": "Process continuous data feeds with composable backpressure-aware operators ( map , filter , batch , fold , window ) for IoT telemetry, SIEM log ingestion, and ETL pipelines."
  },
  {
    "sec": "88",
    "title": "Synchronization Primitives (Mutex, RwLock, AtomicInt)",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#sync-primitives",
    "snippet": "crates/kora-runtime/src/sync provides deadlock-aware async locks, read-heavy RwLock<T> guards, and lock-free AtomicInt counters backed by Rust's compile-time Send + Sync threa"
  },
  {
    "sec": "89",
    "title": "Memory Arenas & Lock-Free Collections",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#memory-arenas-lockfree",
    "snippet": "High-frequency workloads (see examples/25_hft_order_book and examples/97_lock_free_collections ) leverage bump-allocated request arenas in crates/kora-runtime/src/memory to al"
  },
  {
    "sec": "90",
    "title": "Bounded Asynchronous Task Queues (kora-queue)",
    "category": "Concurrency",
    "url": "pages/concurrency-streams.html#background-queues",
    "snippet": "crates/kora-queue executes out-of-band jobs (emails, PDF generation, webhook retries, embedding ingestion) with priority lanes, exponential backoff retries, dead-letter routin"
  },
  {
    "sec": "91",
    "title": "kora-realtime Bidirectional Socket Architecture",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#realtime-engine",
    "snippet": "crates/kora-realtime integrates directly with kora-http to upgrade HTTP/1.1 and HTTP/2 connections into multiplexed WebSocket sessions with heartbeat ping/pong timeouts, frame"
  },
  {
    "sec": "92",
    "title": "Topic & Room Pub/Sub Broadcasting",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#topic-pubsub",
    "snippet": "Group active connections into isolated tenant or feature rooms (e.g., orders:tenant-42 , chat:room-general ). Domain mutation events are emitted strictly after database transa"
  },
  {
    "sec": "93",
    "title": "Channel Presence, Heartbeat Eviction & SSE Replay",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#presence-tracking",
    "snippet": "RealtimeHub tracks room membership via join_room , heartbeat , leave_room , room_members , and evict_stale_members , enforces topic ACLs through ChannelAuthorizer , and suppor"
  },
  {
    "sec": "94",
    "title": "Authenticated Subscriptions & Tenant Isolation",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#ws-authorization",
    "snippet": "Every WebSocket handshake and channel subscription validates JWT bearer tokens and tenant ownership rules through kora-auth , preventing cross-tenant channel eavesdropping."
  },
  {
    "sec": "95",
    "title": "High-Throughput IoT Telemetry & MQTT Bridging",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#iot-telemetry",
    "snippet": "Ingest thousands of sensor frames per second using bounded ingestion queues, ring buffers, and windowed anomaly detection (see examples/14_realtime_iot_telemetry , examples/63"
  },
  {
    "sec": "96",
    "title": "Collaborative CRDTs, Gaming Sync & WebRTC Signaling",
    "category": "Realtime",
    "url": "pages/realtime-websockets.html#crdt-webrtc",
    "snippet": "Reference implementations in the catalog demonstrate conflict-free replicated data types ( examples/91_collaborative_crdt_doc ), WebRTC SFU signaling ( examples/90_webrtc_sign"
  },
  {
    "sec": "97",
    "title": "Modular Monolith & Bounded Contexts",
    "category": "Microservices",
    "url": "pages/microservices-events.html#modular-monolith",
    "snippet": "Start with a single compiled binary organized by isolated feature contexts ( catalog , billing , fulfillment ) communicating solely via typed interfaces and domain events (see"
  },
  {
    "sec": "98",
    "title": "Edge API Gateway, Service Mesh & WAF",
    "category": "Microservices",
    "url": "pages/microservices-events.html#api-gateway-waf",
    "snippet": "Terminate TLS, enforce JWT verification, inspect request signatures, apply per-tenant rate limits, and route traffic across upstream clusters using native Kora gateways (see e"
  },
  {
    "sec": "99",
    "title": "Priority Job Queues, Cron Schedules & Cloud Event Bus (kora-queue)",
    "category": "Microservices",
    "url": "pages/microservices-events.html#domain-event-bus",
    "snippet": "kora-queue provides priority queues ( JobPriority ), delayed run_at_ms scheduling, exponential backoff retries, deduplication keys, visibility-timeout reclamation, cancellatio"
  },
  {
    "sec": "100",
    "title": "Transactional Outbox Pattern",
    "category": "Microservices",
    "url": "pages/microservices-events.html#transactional-outbox",
    "snippet": "Eliminate dual-write failures between your database and message broker by persisting both the domain mutation and the outbox event row inside the same ACID transaction. A back"
  },
  {
    "sec": "101",
    "title": "Distributed SAGA & Compensating Transactions",
    "category": "Microservices",
    "url": "pages/microservices-events.html#distributed-saga",
    "snippet": "Coordinate multi-service workflows (Reserve Inventory → Charge Payment → Dispatch Shipment) via deterministic state machines where any downstream failure automatically execute"
  },
  {
    "sec": "102",
    "title": "Raft Consensus, Distributed KV & Lock Managers",
    "category": "Microservices",
    "url": "pages/microservices-events.html#raft-consensus-locks",
    "snippet": "Kora's zero-GC predictable timing enables infrastructure-grade consensus protocols, replicated key-value clusters, and fencing-token distributed locks (see examples/43_raft_di"
  },
  {
    "sec": "103",
    "title": "Containerization, Health Probes & Kubernetes Rollouts",
    "category": "Microservices",
    "url": "pages/microservices-events.html#kubernetes-deployment",
    "snippet": "Because Kora compiles to small, self-contained native binaries with sub-10ms cold start times and minimal RSS memory footprints, Kora containers run cleanly on distroless or A"
  },
  {
    "sec": "104",
    "title": "OWASP Argon2id Password Hashing (kora-auth)",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#argon2id-hashing",
    "snippet": "crates/kora-auth hashes credentials using memory-hard Argon2id with cryptographically secure random per-user salts, resisting GPU and ASIC brute-force cracking (see examples/0"
  },
  {
    "sec": "105",
    "title": "RFC 7519 HS256 JWT, API Keys, Webhooks & Signed Cookies",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#jwt-constant-time",
    "snippet": "kora-auth issues and verifies standards-compliant 3-part Base64URL HS256 JWTs ( sign_jwt_hs256 / verify_jwt_hs256 ) in constant time with explicit algorithm pinning (blocking "
  },
  {
    "sec": "106",
    "title": "RBAC, Tenant Isolation & Zero-Trust Policy Enforcement",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#rbac-zero-trust",
    "snippet": "Backend services remain the sole authoritative enforcement point for roles, ownership boundaries, and prices. Frontend-supplied roles or totals are never trusted. See examples"
  },
  {
    "sec": "107",
    "title": "Compile-Time Memory Safety (#![forbid(unsafe_code)])",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#memory-safety-no-unsafe",
    "snippet": "Both the Kora workspace ( Cargo.toml lints) and every Rust crate emitted by kora-codegen enforce unsafe_code = \"forbid\" . Buffer overflows, use-after-free, double-free, and da"
  },
  {
    "sec": "108",
    "title": "Parser DoS Limits & SQL Injection Immunity",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#parser-dos-sqli",
    "snippet": "kora-parser bounds nesting recursion depth to defeat stack-overflow DoS inputs, while kora-orm requires parameterized queries and strict dialect identifier quoting across Post"
  },
  {
    "sec": "109",
    "title": "Defenses Against CWE-22, SVG XSS, Decompression Bombs & CRLF",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#cwe-defenses",
    "snippet": "Vulnerability Class Hardened Defense in Kora CWE-22 Path Traversal Canonical path containment checks against workspace/storage root boundaries Decompression Bombs Strict byte-"
  },
  {
    "sec": "110",
    "title": "Continuous CodeQL Scanning & Compliance Ledgers",
    "category": "Security",
    "url": "pages/security-hardened-architecture.html#codeql-ci-audits",
    "snippet": "The repository enforces automated GitHub CodeQL static analysis, Rust clippy verification, and cryptographic audit trails (see examples/85_secret_management_vault , examples/8"
  },
  {
    "sec": "111",
    "title": "Canonical Clean Architecture Directory Layout",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#standard-directory-tree",
    "snippet": "Every production Kora project follows a predictable, compiler-verified tree that enables instant onboarding across large engineering teams: text Copy my-service/ ├── kora.toml"
  },
  {
    "sec": "112",
    "title": "Strict Segregation: entities/ vs models/",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#entities-vs-models",
    "snippet": "Database table structures ( entities/ ) frequently contain sensitive columns such as passwordHash , internal audit fields, or tenant partition keys. Separating API transport e"
  },
  {
    "sec": "113",
    "title": "Feature-Sliced Domain Architecture",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#feature-sliced-modules",
    "snippet": "For large enterprise services (see examples/09_enterprise_clean_architecture with 40+ files), co-locate each domain slice under src/features/<feature-name>/ with its own model"
  },
  {
    "sec": "114",
    "title": "Official Project Templates",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#official-project-templates",
    "snippet": "REST API Service Clean Architecture HTTP server on port 7582 , DTO validation, OpenAPI 3.1 Swagger, and /health . Event-Driven Microservice Outbox table, domain event publishe"
  },
  {
    "sec": "115",
    "title": "Scaffolding with kora create, kora init & kora g feature",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#cli-generators",
    "snippet": "bash Copy # Create a new standalone project kora create billing-service # Or initialize inside an existing directory safely kora init # Generate a full Clean Architecture feat"
  },
  {
    "sec": "116",
    "title": "Production Multi-Stage Docker Builds",
    "category": "Templates",
    "url": "pages/project-feature-templates.html#docker-production-builds",
    "snippet": "Compile your Kora service into a stripped native release binary inside a builder stage and copy only the final executable into a minimal runtime stage for tiny attack surface "
  },
  {
    "sec": "117",
    "title": "Stage 1: Lexical Analysis (kora-lexer & kora-span)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-lexer-span",
    "snippet": "kora-span maintains an immutable SourceMap mapping byte offsets ( BytePos ) to file IDs, line numbers, and columns. kora-lexer scans UTF-8 character streams into typed Token r"
  },
  {
    "sec": "118",
    "title": "Stage 2: Recursive Descent & Pratt Parsing (kora-parser & kora-ast)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-parser-ast",
    "snippet": "kora-parser parses top-level items ( model , class , interface , enum , fn , import ) with recursive descent and expressions using Pratt operator-precedence climbing. Generic "
  },
  {
    "sec": "119",
    "title": "Stage 3: HIR Lowering, Imports & Purity Guard (kora-hir)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-hir",
    "snippet": "kora-hir lowers AST modules into a High-Level Intermediate Representation ( HirModule ), resolves lexical scopes and cross-file relative imports, registers built-in virtual mo"
  },
  {
    "sec": "120",
    "title": "Stage 4: Hindley-Milner Type Inference & Conformance (kora-ty)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-type-checker",
    "snippet": "kora-ty runs bidirectional type inference ( TypeInferenceEngine ), resolves generic collection method signatures, verifies exhaustive match coverage on algebraic enums, checks"
  },
  {
    "sec": "121",
    "title": "Stage 5: Affine Ownership & Escape Analysis (kora-ownership)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-ownership",
    "snippet": "Instead of forcing backend developers to hand-annotate Rust lifetime parameters ( 'a ), kora-ownership performs automatic escape analysis and builds an OwnershipPlan : determi"
  },
  {
    "sec": "122",
    "title": "Stage 6: Verified Safe Rust Emission (kora-codegen)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-codegen",
    "snippet": "kora-codegen::generate_rust emits idiomatic, strictly safe Rust code stamped with #![forbid(unsafe_code)] . It lowers models into serde structs with kebab-case serialization, "
  },
  {
    "sec": "123",
    "title": "Stages 7 & 8: Cargo/LLVM Compilation & Native Execution",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#stage-llvm-binary",
    "snippet": "The generated crate is compiled inside .kora-build/ using Cargo and LLVM optimizations, linking directly against kora-runtime , kora-http , kora-orm , and kora-auth to emit a "
  },
  {
    "sec": "124",
    "title": "Complete Compiler Diagnostics Catalog (E1001–E5004)",
    "category": "Compiler",
    "url": "pages/compiler-internals.html#diagnostics-catalog",
    "snippet": "Code Category Description & Remedy E1001 Filesystem Source file not found; CLI detects repo examples and prints exact copy-paste path. E1002 Filesystem Provided path is a dire"
  },
  {
    "sec": "125",
    "title": "Compiler Frontend Crates (5 Crates)",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-compiler-frontend",
    "snippet": "Crate Path Core Responsibilities & Public Types kora-span crates/kora-span Span , BytePos , SourceMap for byte-exact source locations and line/column mapping. kora-diagnostics"
  },
  {
    "sec": "126",
    "title": "Semantic Analysis, Ownership & Codegen Crates (4 Crates)",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-semantic-backend",
    "snippet": "Crate Path Core Responsibilities & Public Types kora-hir crates/kora-hir lower_and_resolve() , lexical scopes, prelude symbols, verify_architectural_purity() . kora-ty crates/"
  },
  {
    "sec": "127",
    "title": "Backend Platform, Runtime, Web, ORM, Security, Events & Realtime Crates (7 Crates)",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-runtime-data",
    "snippet": "Crate Path Core Responsibilities & Modules kora-backend crates/kora-backend Unified Backend Platform: type-safe ServiceContainer (Singleton/Transient/Scoped), multi-tenant Req"
  },
  {
    "sec": "128",
    "title": "Essential Backend Standard Library Crates (8 Crates)",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-backend-stdlib",
    "snippet": "Crate Path Core Production Capabilities kora-crypto crates/kora-crypto SHA-256/512, HMAC-SHA256/512, RFC 5869 HKDF-SHA256, RFC 2898 PBKDF2-HMAC-SHA256, OS CSPRNG, constant-tim"
  },
  {
    "sec": "129",
    "title": "Async Ops, Quality, Benchmarking & CLI Crates (9 Crates)",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-developer-tooling",
    "snippet": "Crate Path Core Responsibilities kora-queue crates/kora-queue JobPriority queues, delayed scheduling, exponential backoff, dedup keys, visibility timeouts, job cancellation, r"
  },
  {
    "sec": "130",
    "title": "Unidirectional Dependency Discipline & Workspace Lints",
    "category": "Crates",
    "url": "pages/crates-reference.html#crates-dependency-graph",
    "snippet": "Workspace boundaries prevent circular crate coupling: lower-level crates ( kora-span , kora-ast ) have zero dependencies on upper layers, while root Cargo.toml enforces unsafe"
  },
  {
    "sec": "131",
    "title": "Native Unit & Peak Load Testing (kora-testing)",
    "category": "Roadmap",
    "url": "pages/language-gap-analysis.html#testing-unit-load",
    "snippet": "Every reference example and production feature ships dual test suites under tests/ : deterministic unit tests ( *_unit.test.kora ) and concurrency load tests ( *_load.test.kor"
  },
  {
    "sec": "132",
    "title": "Quantitative Benchmarks & Memory Footprint",
    "category": "Roadmap",
    "url": "pages/language-gap-analysis.html#benchmarks-profile",
    "snippet": "Run kora bench to execute real warmup + measured throughput and p50 / p95 / p99 latency microbenchmarks powered by BenchmarkHarness::run_sync and compare_baseline regression d"
  },
  {
    "sec": "133",
    "title": "Honest Engineering Gap Analysis",
    "category": "Roadmap",
    "url": "pages/language-gap-analysis.html#gap-analysis-types-memory",
    "snippet": "Kora is in active public beta. The following technical matrix distinguishes battle-tested capabilities from active R&D areas: Domain Current Capability Active Next Evolution T"
  },
  {
    "sec": "134",
    "title": "Four-Phase P0–P3 Evolution Roadmap",
    "category": "Roadmap",
    "url": "pages/language-gap-analysis.html#evolution-roadmap",
    "snippet": "Phase P0: Core Language & Purity Complete compiler pipeline, Hindley-Milner inference, E5001–E5004 Clean Architecture guards, and 103 verified examples. Phase P1: Native Runti"
  },
  {
    "sec": "135",
    "title": "Contributing, PR Conventions & RFC Process",
    "category": "Roadmap",
    "url": "pages/language-gap-analysis.html#contributing-rfcs",
    "snippet": "Contributions are welcomed at github.com/Kora-lang/kora-framework . Pull requests follow Conventional Commits ( feat: , fix: , refactor: , docs: ) and are automatically valida"
  },
  {
    "sec": "136",
    "title": "Direct Script Execution & kora run",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-direct-run",
    "snippet": "Execute any standalone .kora or .kr file directly without project boilerplate, or run kora run in a workspace directory to auto-discover src/main.kora or kora.toml . bash Copy"
  },
  {
    "sec": "137",
    "title": "Instant Live Watch Mode (kora watch / kora w)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-watch",
    "snippet": "Monitors project source files and triggers sub-second incremental checks and restarts whenever files are saved: kora watch or kora watch src/main.kora ."
  },
  {
    "sec": "138",
    "title": "Static Verification (kora check) & Native Release Builds (kora build)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-check-build",
    "snippet": "bash Copy kora check src/main.kora # Syntax, types, single-null, and E5001-E5004 checks (zero codegen) kora build src/main.kora # Produces standalone optimized binary in .kora"
  },
  {
    "sec": "139",
    "title": "Canonical Code Formatter (kora fmt)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-fmt",
    "snippet": "Powered by kora-fmt , enforces uniform 4-space indentation, brace placement, and spacing across the entire team: bash Copy kora fmt . # Format all .kora and .kr files in place"
  },
  {
    "sec": "140",
    "title": "Native Test Runner (kora test)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-test",
    "snippet": "Compiles and executes unit tests and peak load suites with structured pass/fail reporting and automatic teardown execution: kora test tests/user_unit.test.kora ."
  },
  {
    "sec": "141",
    "title": "Project & Feature Generators (create, init, g feature)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-scaffolding",
    "snippet": "bash Copy kora create orders-api # Create new Clean Architecture project kora init # Initialize inside current directory safely kora g feature invoices # Generate models, inte"
  },
  {
    "sec": "142",
    "title": "Database CLI (kora db) & OpenAPI Generator (kora swagger)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-db-swagger",
    "snippet": "bash Copy kora db migrate # Run SQL migrations kora db sync # Sync database schema with @table entities kora db seed # Populate initial seed data kora db refresh # Reset and r"
  },
  {
    "sec": "143",
    "title": "Package Manager & Lockfile (kora pkg)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-pkg",
    "snippet": "Backed by crates/kora-pkg , resolves SemVer dependency trees declared in kora.toml and pins cryptographic SHA-256 checksums inside kora.lock : bash Copy kora pkg install # Ins"
  },
  {
    "sec": "144",
    "title": "Catalog Example Runner (kora example)",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-examples-catalog",
    "snippet": "Browse and bootstrap any of the official catalog projects directly from the terminal via crates/kora-cli/src/examples.rs : bash Copy kora example list kora example init 04_mys"
  },
  {
    "sec": "145",
    "title": "Compiler Inspection, Diagnostics & Maintenance Commands",
    "category": "CLI Tooling",
    "url": "pages/cli-tooling.html#cli-compiler-inspection",
    "snippet": "bash Copy kora tokens file.kora # Dump lexical token stream kora ast file.kora # Dump parsed Abstract Syntax Tree kora codegen file.kora # Print generated #![forbid(unsafe_cod"
  },
  {
    "sec": "146",
    "title": "Extension Installation, Secondary Side Bar & Kora File Icons",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#vscode-secondary-sidebar",
    "snippet": "Install the official Kora extension locally into VS Code, Antigravity IDE, VS Code Insiders, and Cursor in one command: bash Copy cd integrations/vscode node ./scripts/install"
  },
  {
    "sec": "147",
    "title": "Semantic Intent Engine & Proposal-First Refactoring",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#ai-agent-intent",
    "snippet": "Powered by intent-understanding-engine.js and kora-copilot-engine.js , the assistant distinguishes read-only explanations and code audits from authorized code modifications: Z"
  },
  {
    "sec": "148",
    "title": "Workspace Context Engine (@file:, @folder: & Active File Attach)",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#context-mentions-attachments",
    "snippet": "workspace-context-engine.js indexes project files ( .kora , .kr , .md , .json , .toml , .rs , .js , .ts , .py ) and directories to supply four fast context-attachment flows: S"
  },
  {
    "sec": "149",
    "title": "Multi-Provider AI (Local Ollama, GitHub Models, Gemini & Anthropic)",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#multi-provider-ai",
    "snippet": "Run completely offline via ollama-discovery-service.js (auto-discovering local Ollama endpoints and ranking coding models like qwen2.5-coder:7b ), or connect cloud providers ("
  },
  {
    "sec": "150",
    "title": "Active File Inspector, 29 Zero-Conflict Icons & Dynamic UI Routes",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#active-inspector-codelens",
    "snippet": "Real-time debounced validation runs kora check as you edit (automatically preferring workspace builds in target/release/kora or target/debug/kora ), rendering inline squiggles"
  },
  {
    "sec": "151",
    "title": "JSON-RPC 2.0 Language Server (kora-lsp), Rename Refactoring & DAP Debugger",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#lsp-neovim-vim",
    "snippet": "crates/kora-lsp exposes standards-compliant completion, hover documentation, go-to-definition ( F12 ), document outline symbols, whole-identifier symbol rename refactoring ( t"
  },
  {
    "sec": "152",
    "title": "DevContainer, GitHub Action, Pre-Commit & Systemd Units",
    "category": "IDE Extension",
    "url": "pages/vscode-extension.html#ci-systemd-precommit",
    "snippet": "Explore integrations/ for turnkey production automation: github-action/action.yml for CI pipelines, pre-commit/.pre-commit-hooks.yaml for kora fmt --check , devcontainer/ for "
  },
  {
    "sec": "153",
    "title": "Core Language, Clean Architecture & Master Showcase (01-14, 104-105)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "Foundational REST APIs, Clean Architecture DI, CRUD with SEO/Geo, MySQL ORM, Argon2id JWT Auth, WebSockets, Actors, OpenAPI 3.1, Enterprise Showcase, DTO defense, Try/Catch re"
  },
  {
    "sec": "154",
    "title": "Data Structures, Type Inference & Persistence (15-23)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "Sequential collections, associative maps, set algebra, specialized algorithmic trees/graphs/caches, Hindley-Milner type inference, async streams/arenas, Redis KV caching, Mong"
  },
  {
    "sec": "155",
    "title": "FinTech, Core Banking & Quantitative Trading (24-33)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "Double-entry ledgers, limit order books, ISO 20022 payment gateways, real-time fraud detection, options pricing, market-making engines, credit scoring, SWIFT reconciliation, A"
  },
  {
    "sec": "156",
    "title": "Healthcare, Clinical Systems & Genomics (34-42)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "HIPAA-compliant EHR vaults, FHIR clinical interop, HL7 lab telemetry, telemedicine scheduling, pharmacy inventory, ICU alert monitors, clinical trial analytics, DICOM imaging "
  },
  {
    "sec": "157",
    "title": "Distributed Cloud Infrastructure & Consensus (43-52)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "Raft consensus state machines, distributed locks, API gateways, L7 load balancers, service mesh control planes, container schedulers, distributed cron, log aggregators, OpenTe"
  },
  {
    "sec": "158",
    "title": "E-Commerce, Supply Chain & Logistics (53-62)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "Distributed inventory reservations, flash-sale queues, pricing engines, cart orchestration, order fulfillment sagas, shipping route optimization, warehouse WMS, marketplace se"
  },
  {
    "sec": "159",
    "title": "Industrial IoT, Robotics & SCADA Control (63-71)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "Smart-grid telemetry, fleet GPS trackers, drone telemetry relays, predictive maintenance pipelines, MQTT message brokers, autonomous robotics planners, SCADA industrial contro"
  },
  {
    "sec": "160",
    "title": "AI Engineering, LLM Orchestration & Vector Search (72-81)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "Vector HNSW databases, RAG retrieval pipelines, LLM streaming gateways, multi-agent workflow orchestrators, semantic caches, prompt guards, feature stores, model serving route"
  },
  {
    "sec": "161",
    "title": "Cybersecurity, Identity & Zero-Trust (82-89)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "Zero-trust policy engines, OAuth2/OIDC identity providers, hardware secret vaults, SIEM threat correlators, WAF request inspectors, DDoS rate limiters, audit log tamper-proof "
  },
  {
    "sec": "162",
    "title": "Realtime Media, Collaborative Sync & Storage Engines (90-103)",
    "category": "Examples",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "WebRTC SFU signaling, CRDT collaborative docs, multi-room chat clusters, live audio transcoders, interactive whiteboards, game state sync, VOD transmuxers, lock-free collectio"
  },
  {
    "sec": "EX-01",
    "title": "Example #01: Hello World & Language Fundamentals",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "01_hello_world — This example demonstrates the core syntax, Clean Architecture principles, and class structures of Kora: (kora run examples/01_hello_world/main.kora)"
  },
  {
    "sec": "EX-02",
    "title": "Example #02: Clean Architecture Users API",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "02_clean_architecture_users — This example demonstrates Kora's Clean Architecture patterns for REST services: (kora run examples/02_clean_architecture_users/main.kora)"
  },
  {
    "sec": "EX-03",
    "title": "Example #03: RESTful CRUD Products API with Dynamic SEO & Geo Meta",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "03_crud_products_api — This example demonstrates a complete, production-grade CRUD REST API: (kora run examples/03_crud_products_api/main.kora)"
  },
  {
    "sec": "EX-04",
    "title": "Example #04: Multi-Engine Database Suite (MySQL, PostgreSQL, SQLite, NoSQL & Redis Cache)",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "04_mysql_database_orm — This enterprise reference example demonstrates Kora's unified Multi-Engine Database Suite and ORM layer: (kora run examples/04_mysql_database_orm/main."
  },
  {
    "sec": "EX-05",
    "title": "Example #05: JWT Authentication & Argon2id Password Hashing",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "05_jwt_auth_argon2 — This example demonstrates secure enterprise authentication and session management in Kora: (kora run examples/05_jwt_auth_argon2/main.kora)"
  },
  {
    "sec": "EX-06",
    "title": "Example #06: Realtime WebSockets & Event Streaming Gateway",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "06_realtime_websockets — Production-grade WebSocket Gateway and federated Pub/Sub hub implementing RFC 6455 Framing, Token Upgrade Authentication, Ping/Pong Heartbeats, Channe"
  },
  {
    "sec": "EX-07",
    "title": "Example #07: Async Actors & Channel Concurrency",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "07_async_actors_concurrency — This example demonstrates Kora's Go-style concurrency and actor-based message passing: (kora run examples/07_async_actors_concurrency/main.kora)"
  },
  {
    "sec": "EX-08",
    "title": "Example #08: OpenAPI 3.1 & Interactive Swagger UI",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "08_openapi_swagger — This example demonstrates Kora's zero-configuration OpenAPI specification and interactive Swagger UI: (kora run examples/08_openapi_swagger/main.kora)"
  },
  {
    "sec": "EX-09",
    "title": "Example #09: Kora Strict Modular Clean Architecture Enterprise Showcase",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "09_enterprise_clean_architecture — 1. Strict Modular Directory Structure (kora run examples/09_enterprise_clean_architecture/src/main.kora)"
  },
  {
    "sec": "EX-10",
    "title": "Example #10: DTO Validation, Defense-in-Depth & Comprehensive API Types",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "10_dto_validation_and_types — 1. Immunity to Mass Assignment & Over-Posting: (kora run examples/10_dto_validation_and_types/main.kora)"
  },
  {
    "sec": "EX-11",
    "title": "Example #11: Operators, Control Flow & Resilient Error Handling",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "11_operators_control_flow_and_resilience — Iterate effortlessly over arrays, collections, and ranges without manual index tracking: (kora run examples/11_operators_control_flo"
  },
  {
    "sec": "EX-12",
    "title": "Example #12: Distributed Event-Driven Microservice & Transactional Outbox",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "12_microservice_event_driven — Production-grade event-driven architecture implementing the Transactional Outbox Pattern, At-Least-Once Delivery, Idempotency Deduplication, Exp"
  },
  {
    "sec": "EX-13",
    "title": "Example #13: Modular Monolith E-Commerce Platform",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "13_modular_monolith_ecommerce — A production-ready modular monolith featuring isolated domain boundaries: (kora run examples/13_modular_monolith_ecommerce/src/main.kora)"
  },
  {
    "sec": "EX-14",
    "title": "Example #14: Realtime IoT Telemetry & Metrics Processing Engine",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "14_realtime_iot_telemetry — A high-performance IoT time-series and sensor telemetry ingestion backend: (kora run examples/14_realtime_iot_telemetry/main.kora)"
  },
  {
    "sec": "EX-15",
    "title": "Example #15: Sequential Data Structures in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "15_data_structures_sequential — This example demonstrates Kora's native sequential collections: (kora run examples/15_data_structures_sequential/main.kora)"
  },
  {
    "sec": "EX-16",
    "title": "Example #16: Associative Data Structures in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "16_data_structures_associative — This example demonstrates Kora's native key-value associative collections and map literal expressions. (kora run examples/16_data_structures_a"
  },
  {
    "sec": "EX-17",
    "title": "Example #17: Set Data Structures in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "17_data_structures_sets — This example demonstrates Kora's native mathematical set collections and set algebra operations. (kora run examples/17_data_structures_sets/main.kora"
  },
  {
    "sec": "EX-18",
    "title": "Example #18: Specialized Data Structures in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "18_data_structures_specialized — This example demonstrates Kora's native algorithmic data structures designed for high-performance backend systems. (kora run examples/18_data_"
  },
  {
    "sec": "EX-19",
    "title": "Example #19: Automatic & Safe Type Inference in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "19_type_inference_and_types — This example demonstrates Kora's Hindley-Milner-inspired static type inference, algebraic data types (enum), data schemas (model), and exhaustive"
  },
  {
    "sec": "EX-20",
    "title": "Example #20: Concurrency & Stream Processing in Kora",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "20_concurrency_and_streams — This example demonstrates asynchronous message passing channels, stream processing pipelines, and thread synchronization primitives in Kora. (kora"
  },
  {
    "sec": "EX-21",
    "title": "Example #21: Redis & Key-Value Caching Architecture",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "21_caching_and_kv_store — This example demonstrates how Kora natively interfaces with In-Memory Key-Value Stores (Redis-compatible) using Clean Architecture and compile-time d"
  },
  {
    "sec": "EX-22",
    "title": "Example #22: NoSQL Document Store (MongoDB-compatible) Clean Architecture",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "22_nosql_document_store — This example demonstrates how Kora natively interfaces with Schema-Free Document Stores (MongoDB-compatible) using Clean Architecture and compile-tim"
  },
  {
    "sec": "EX-23",
    "title": "Example #23: Enterprise Reporting, PDF/Excel Generation & Transactional Email",
    "category": "Example / Data Structures",
    "url": "pages/examples-catalog.html#domain-ds-runtime",
    "snippet": "23_enterprise_reporting_media_email — This example demonstrates Kora's enterprise document generation, reporting, and transactional email capabilities built according to stric"
  },
  {
    "sec": "EX-24",
    "title": "Example #24: Core Banking Ledger & Distributed Sagas",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "24_fintech_core_banking — Enterprise-grade core banking engine implementing Distributed Sagas, Optimistic Concurrency Control (OCC), Event Sourcing, Idempotent Processing, and"
  },
  {
    "sec": "EX-25",
    "title": "Example #25: High-Frequency Trading Order Book Matching Engine",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "25_hft_order_book — High-performance Continuous Double Auction Matching Engine implementing Price-Time Priority (FIFO), Partial Fills, Order Cancellation, Volatility Circuit B"
  },
  {
    "sec": "EX-26",
    "title": "Example #26: Payment Gateway & Webhook Orchestrator",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "26_payment_gateway_orchestrator — Production-grade Payment Orchestrator implementing Multi-Acquirer Smart Routing (Stripe, Adyen, PayPal), PSD2 3D Secure 2.0 Challenge Authent"
  },
  {
    "sec": "EX-27",
    "title": "Example #27: Real-time Multi-Factor Fraud & Anomaly Evaluator",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "27_fraud_detection_engine — Production-grade Fraud Risk Scoring Engine implementing Sliding-Window Velocity Bursts, Geolocation Impossible Travel Detection, Global Sanctions E"
  },
  {
    "sec": "EX-28",
    "title": "Example #28: Crypto Derivatives & Margin Engine",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "28_crypto_derivatives_exchange — Perpetual futures settlement, funding rate calculations, and automated margin call liquidation. (kora run examples/28_crypto_derivatives_excha"
  },
  {
    "sec": "EX-29",
    "title": "Example #29: Algorithmic Market Maker & Quoting Engine",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "29_algorithmic_market_maker — Avellaneda-Stoikov inventory skewing, automated bid/ask spread adjustment, and cancel-replace logic. (kora run examples/29_algorithmic_market_mak"
  },
  {
    "sec": "EX-30",
    "title": "Example #30: Credit Underwriting & Risk Assessment",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "30_credit_scoring_underwriting — Debt-to-income ratio calculations, credit bureau payload normalization, and risk tier assignments. (kora run examples/30_credit_scoring_underw"
  },
  {
    "sec": "EX-31",
    "title": "Example #31: Inter-Bank Reconciliation & Settlement",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "31_reconciliation_settlement — End-of-day transaction matching, dispute resolution state machines, and clearing house reporting. (kora run examples/31_reconciliation_settlemen"
  },
  {
    "sec": "EX-32",
    "title": "Example #32: Anti-Money Laundering (AML) SIEM Pipeline",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "32_anti_money_laundering_siem — Sanctions screening fuzzy lookup, structuring detection, and regulatory compliance reporting. (kora run examples/32_anti_money_laundering_siem/"
  },
  {
    "sec": "EX-33",
    "title": "Example #33: Treasury Liquidity & Capital Allocation",
    "category": "Example / FinTech",
    "url": "pages/examples-catalog.html#domain-fintech",
    "snippet": "33_treasury_liquidity_pool — Dynamic reserve ratio enforcement, yield curve projections, and automated liquidity sweeps. (kora run examples/33_treasury_liquidity_pool/main.kor"
  },
  {
    "sec": "EX-34",
    "title": "Example #34: HIPAA Compliant Electronic Health Records",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "34_hipaa_compliant_ehr — PHI field-level encryption metadata, role-based patient access controls, break-glass emergency auditing, and patient consent ledger. (kora run example"
  },
  {
    "sec": "EX-35",
    "title": "Example #35: FHIR R4 & HL7 Interoperability Hub",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "35_fhir_interoperability_hub — HL7 v2 message parsing, FHIR R4 JSON bundle validation, Observation, Patient, and DiagnosticReport resource transformations. (kora run examples/"
  },
  {
    "sec": "EX-36",
    "title": "Example #36: Telemedicine Virtual Clinic & E-Prescriptions",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "36_telemedicine_consultation — Secure WebRTC consultation sessions, electronic prescription digital signatures, clinical encounter notes, and billing integration. (kora run ex"
  },
  {
    "sec": "EX-37",
    "title": "Example #37: ICU Real-Time High-Frequency Vitals Monitor",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "37_icu_vitals_telemetry — High-frequency patient vital signs stream (ECG, SpO2, blood pressure, respiration), anomaly detection actor, and emergency code alerts. (kora run exa"
  },
  {
    "sec": "EX-38",
    "title": "Example #38: Radiology PACS DICOM Metadata Indexer",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "38_radiology_pacs_metadata — DICOM header parsing, imaging study series grouping (MRI, CT, X-Ray), radiologist priority worklist, and PACS archive retrieval. (kora run example"
  },
  {
    "sec": "EX-39",
    "title": "Example #39: Pharmacy Dispensing & Drug Interaction Checker",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "39_pharmacy_inventory_interaction — Automated drug-to-drug interaction matrix, contraindication checker, controlled substance batch tracking, and inventory replenishment. (kor"
  },
  {
    "sec": "EX-40",
    "title": "Example #40: Clinical Trial Electronic Data Capture (EDC)",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "40_clinical_trial_edc — CRF electronic data capture, double-entry verification, adverse event reporting (GCP compliance), protocol deviation tracker. (kora run examples/40_cli"
  },
  {
    "sec": "EX-41",
    "title": "Example #41: Genomic Variant Annotation & Pathogenicity",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "41_genomic_variant_annotator — VCF variant parsing, ClinVar pathogenic classification, chromosome position hashing, and ACMG clinical significance scoring. (kora run examples/"
  },
  {
    "sec": "EX-42",
    "title": "Example #42: Mental Health Longitudinal Assessment Engine",
    "category": "Example / Healthcare",
    "url": "pages/examples-catalog.html#domain-healthcare",
    "snippet": "42_mental_health_assessment — Standardized PHQ-9 (depression) and GAD-7 (anxiety) questionnaire scoring, crisis intervention trigger, and longitudinal trend analytics. (kora r"
  },
  {
    "sec": "EX-43",
    "title": "Example #43: Raft Distributed Consensus Engine",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "43_raft_distributed_consensus — Leader election, term increments, log replication state machine, quorum heartbeats, and cluster snapshotting. (kora run examples/43_raft_distri"
  },
  {
    "sec": "EX-44",
    "title": "Example #44: Distributed Dynamo-Style Key-Value Store",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "44_distributed_kv_store — Consistent hashing ring with virtual nodes, vector clocks conflict resolution, hinted handoff, and read-repair quorum (R+W>N). (kora run examples/44_"
  },
  {
    "sec": "EX-45",
    "title": "Example #45: Service Mesh Sidecar Proxy & Traffic Director",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "45_service_mesh_proxy — mTLS identity verification, Envoy-style dynamic routing, exponential backoff retries, and token-bucket rate limiting. (kora run examples/45_service_mes"
  },
  {
    "sec": "EX-46",
    "title": "Example #46: Distributed Task Scheduler & Leader Lease",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "46_distributed_job_scheduler — Distributed cron scheduling, leader lease heartbeat locks, worker failure detection, and dead-letter retry queues. (kora run examples/46_distrib"
  },
  {
    "sec": "EX-47",
    "title": "Example #47: Cloud Event Bus & Partitioned Streaming",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "47_cloud_event_bus — Partition-ordered event streaming, consumer group offset management, dead-letter DLQ, and schema registry enforcement. (kora run examples/47_cloud_event_b"
  },
  {
    "sec": "EX-48",
    "title": "Example #48: Distributed Cache Cluster & Write-Behind",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "48_distributed_cache_cluster — LRU/LFU cache evictions, cache-aside data retrieval, write-behind batch coalescing, and hot-key thundering herd protection. (kora run examples/4"
  },
  {
    "sec": "EX-49",
    "title": "Example #49: API Gateway & Web Application Firewall",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "49_api_gateway_waf — JWT cryptographic validation, IP threat reputation scoring, SQL injection sanitizer, and distributed token quota limiting. (kora run examples/49_api_gatew"
  },
  {
    "sec": "EX-50",
    "title": "Example #50: Distributed Blob Storage Metadata Engine",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "50_blob_storage_metadata_engine — Multipart upload chunk assembler, content deduplication hashing (SHA-256), multi-region replication, and lifecycle tiering. (kora run example"
  },
  {
    "sec": "EX-51",
    "title": "Example #51: Distributed Lock Manager & Fencing Tokens",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "51_distributed_lock_manager — Redlock distributed quorum algorithm, monotonic fencing tokens preventing race conditions, and automatic heartbeat lease extensions. (kora run ex"
  },
  {
    "sec": "EX-52",
    "title": "Example #52: Distributed Tracing & OpenTelemetry Collector",
    "category": "Example / Cloud & Consensus",
    "url": "pages/examples-catalog.html#domain-cloud-infra",
    "snippet": "52_distributed_tracing_collector — W3C trace context propagation, OpenTelemetry span ingestion, trace tree dependency reconstruction, and adaptive sampling controller. (kora r"
  },
  {
    "sec": "EX-53",
    "title": "Example #53: Inventory Allocation Matrix & Multi-Warehouse Stock",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "53_inventory_allocation_matrix — Multi-tier warehouse inventory reservation, safety stock replenishment triggers, and backorder queuing. (kora run examples/53_inventory_alloca"
  },
  {
    "sec": "EX-54",
    "title": "Example #54: Dynamic Pricing Engine & Flash Sale Rate-Limiter",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "54_dynamic_pricing_promotions — Real-time elasticity pricing, bundle discount evaluator, and flash sale checkout concurrency controls. (kora run examples/54_dynamic_pricing_pr"
  },
  {
    "sec": "EX-55",
    "title": "Example #55: Order Fulfillment & Pick-Pack-Ship Workflow",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "55_order_fulfillment_pipeline — WMS state machine, barcode scanner verification, shipping label broker, and tracking webhooks. (kora run examples/55_order_fulfillment_pipeline"
  },
  {
    "sec": "EX-56",
    "title": "Example #56: Last-Mile Delivery Dispatch & Fleet Geo-Routing",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "56_last_mile_delivery_dispatch — Vehicle Routing Problem (VRP) heuristics, courier real-time GPS tracking, and dynamic ETA estimation. (kora run examples/56_last_mile_delivery"
  },
  {
    "sec": "EX-57",
    "title": "Example #57: Marketplace Vendor Settlement & Escrow Payouts",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "57_marketplace_vendor_settlement — Multi-vendor order splitting, commission deduction, withholding tax calculations, and dispute escrow hold. (kora run examples/57_marketplace"
  },
  {
    "sec": "EX-58",
    "title": "Example #58: Distributed Shopping Cart Session Actor",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "58_shopping_cart_session_actor — Stateful session actors, persistent shopping cart synchronization across devices, and soft inventory reservation. (kora run examples/58_shoppi"
  },
  {
    "sec": "EX-59",
    "title": "Example #59: Reverse Logistics & RMA Inspection Engine",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "59_returns_rma_management — Return Merchandise Authorization (RMA) tracking, return shipping label generation, inspection disposition, and restocking. (kora run examples/59_re"
  },
  {
    "sec": "EX-60",
    "title": "Example #60: Faceted Product Catalog Search & Inverted Index",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "60_product_catalog_search — Attribute inheritance, multi-language localization, price-range filtering, and inverted index token matching. (kora run examples/60_product_catalog"
  },
  {
    "sec": "EX-61",
    "title": "Example #61: Supplier Purchase Order & 3-Way Invoice Matcher",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "61_supplier_purchase_order_flow — Automated PO generation, supplier SLA monitoring, 3-way matching (PO vs Goods Receipt vs Invoice), and payment authorization. (kora run examp"
  },
  {
    "sec": "EX-62",
    "title": "Example #62: Customer Loyalty Rewards Ledger & Tier Upgrades",
    "category": "Example / E-Commerce",
    "url": "pages/examples-catalog.html#domain-ecommerce",
    "snippet": "62_customer_loyalty_rewards — Reward points ledger, automated tier upgrade/downgrade calculations, promotional voucher redemption, and fraud abuse limits. (kora run examples/6"
  },
  {
    "sec": "EX-63",
    "title": "Example #63: MQTT Industrial Telemetry Broker & Topic Tree",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "63_mqtt_industrial_broker — QoS 0/1/2 message delivery guarantees, hierarchical topic tree wildcards (+ and #), and client keepalive heartbeats. (kora run examples/63_mqtt_ind"
  },
  {
    "sec": "EX-64",
    "title": "Example #64: Smart Electrical Grid Substation Telemetry",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "64_smart_grid_energy_monitor — High-voltage substation power factor telemetry, dynamic load shedding coordinator, and solar feed-in grid stabilization. (kora run examples/64_s"
  },
  {
    "sec": "EX-65",
    "title": "Example #65: Fleet Telematics & Polygonal Geofence Monitor",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "65_fleet_telematics_geofencing — Streaming GPS ingestion, ray-casting point-in-polygon geofence breach detection, and harsh braking accelerometer analytics. (kora run examples"
  },
  {
    "sec": "EX-66",
    "title": "Example #66: Predictive Industrial Equipment Maintenance",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "66_predictive_maintenance_sensor — Rotational vibration FFT frequency analysis, bearing fatigue degradation curves, and automated maintenance ticket scheduling. (kora run exam"
  },
  {
    "sec": "EX-67",
    "title": "Example #67: Autonomous Rover Navigation & Obstacle Avoidance",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "67_autonomous_rover_command — Waypoint path tracking, 2D LiDAR ray distance map, dynamic window approach (DWA) obstacle avoidance, and battery reserve safety. (kora run exampl"
  },
  {
    "sec": "EX-68",
    "title": "Example #68: Cold Chain Vaccine Temperature Monitoring",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "68_cold_chain_environmental_guard — Ultra-low temperature refrigeration telemetry, temperature excursion threshold alerts, and FDA 21 CFR Part 11 compliance audit. (kora run e"
  },
  {
    "sec": "EX-69",
    "title": "Example #69: Smart Building HVAC & Air Quality Coordinator",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "69_smart_building_hvac_control — Occupancy PIR sensor aggregation, CO2 parts-per-million monitoring, PID thermal loop controller, and peak energy shaving. (kora run examples/6"
  },
  {
    "sec": "EX-70",
    "title": "Example #70: Industrial SCADA Modbus Gateway & Water Treatment",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "70_water_treatment_scada_bridge — Modbus TCP register mapper, automated chlorination chemical dosing, tank overflow float protection, and safety override interlocks. (kora run"
  },
  {
    "sec": "EX-71",
    "title": "Example #71: Autonomous Drone Swarm Formation Coordinator",
    "category": "Example / Industrial IoT",
    "url": "pages/examples-catalog.html#domain-iot-robotics",
    "snippet": "71_drone_swarm_mission_planner — Multi-agent flocking algorithms (Reynolds separation, alignment, cohesion), airspace geo-corridor reservation, and battery relay handover. (ko"
  },
  {
    "sec": "EX-72",
    "title": "Example #72: HNSW Vector Index & Approximate Nearest Neighbor",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "72_vector_index_hnsw — Hierarchical Navigable Small World (HNSW) multi-layer graph index, cosine distance metric kernel, and vector scalar quantization. (kora run examples/72_"
  },
  {
    "sec": "EX-73",
    "title": "Example #73: Autonomous LLM Agent Orchestrator & Tool Calling",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "73_llm_agent_orchestrator — ReAct prompt reasoning loops, structured JSON tool invocation dispatcher, short-term conversational context buffers, and guardrails. (kora run exam"
  },
  {
    "sec": "EX-74",
    "title": "Example #74: Retrieval-Augmented Generation (RAG) Document Chunker",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "74_rag_knowledge_pipeline — Recursive token-boundary document chunking, hybrid dense vector + sparse BM25 retrieval ranker, and cross-encoder re-ranking. (kora run examples/74"
  },
  {
    "sec": "EX-75",
    "title": "Example #75: Real-Time Machine Learning Feature Store",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "75_feature_store_registry — Low-latency key-value online feature retrieval, offline Parquet training data export, and statistical feature drift monitors. (kora run examples/75"
  },
  {
    "sec": "EX-76",
    "title": "Example #76: Model Serving Inference Gateway & Dynamic Batcher",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "76_model_inference_gateway — Microsecond dynamic request batching, GPU/NPU multi-worker round-robin distributor, and Server-Sent Events (SSE) token streaming. (kora run exampl"
  },
  {
    "sec": "EX-77",
    "title": "Example #77: Prompt Engineering Evaluation & Hallucination Scorer",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "77_prompt_evaluation_bench — Automated red-teaming adversarial prompt suite, G-Eval semantic consistency scoring, and prompt regression diff analytics. (kora run examples/77_p"
  },
  {
    "sec": "EX-78",
    "title": "Example #78: High-Throughput Vector Embedding Ingestion Pipeline",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "78_embedding_ingestion_worker — Async sliding-window text chunker actor, token-bucket rate-limited embedding API client, and vector upsert batcher. (kora run examples/78_embed"
  },
  {
    "sec": "EX-79",
    "title": "Example #79: Multimodal CLIP Cross-Search Engine",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "79_multimodal_clip_search — Joint text-image 512D embedding projection, zero-shot visual classification, thumbnail cache, and cross-modal retrieval. (kora run examples/79_mult"
  },
  {
    "sec": "EX-80",
    "title": "Example #80: AI Workflow Directed Acyclic Graph (DAG) Engine",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "80_ai_workflow_dag_engine — Topological sort dependency executor, state checkpoint persistence, failure retry branch policies, and human-in-the-loop review steps. (kora run ex"
  },
  {
    "sec": "EX-81",
    "title": "Example #81: Synthetic Tabular Data & Differential Privacy Generator",
    "category": "Example / AI Engineering",
    "url": "pages/examples-catalog.html#domain-ai-ml",
    "snippet": "81_synthetic_data_generator — Markovian correlation matrix estimation, differential privacy Laplacian noise injection, and synthetic test database populator. (kora run example"
  },
  {
    "sec": "EX-82",
    "title": "Example #82: OAuth 2.1 & OpenID Connect Authorization Server",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "82_oauth2_oidc_identity_server — Authorization Code flow with mandatory PKCE (RFC 7636), RS256 JWT minting, JWKS key rotation, and refresh token rotation. (kora run examples/8"
  },
  {
    "sec": "EX-83",
    "title": "Example #83: Zero-Trust Context-Aware Policy Decision Point (PDP)",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "83_zero_trust_policy_enforcer — Attribute-Based Access Control (ABAC), device health posture assessment, risk-adaptive step-up MFA, and microsegmentation. (kora run examples/8"
  },
  {
    "sec": "EX-84",
    "title": "Example #84: Threat Intelligence STIX/TAXII Indicator Parser",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "84_threat_intel_feed_aggregator — STIX 2.1 JSON indicator ingestion, TAXII server pollers, malicious IP/domain Bloom filter lookup, and SIEM alert dispatch. (kora run examples"
  },
  {
    "sec": "EX-85",
    "title": "Example #85: Secret Management Vault & Dynamic Credentials",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "85_secret_management_vault — AES-256-GCM envelope encryption, dynamic ephemeral database credential generation with TTL, and automated credential rotation. (kora run examples/"
  },
  {
    "sec": "EX-86",
    "title": "Example #86: SIEM High-Throughput Log Ingestion & CEF Normalizer",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "86_siem_log_ingestion_pipeline — Syslog RFC 5424 parser, Common Event Format (CEF) normalizer, high-throughput ingest actor, and correlation alert engine. (kora run examples/8"
  },
  {
    "sec": "EX-87",
    "title": "Example #87: FIDO2 / WebAuthn Passkey Registration & Attestation",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "87_hardware_security_token_fido2 — WebAuthn challenge-response cryptographic verification, authenticator attestation parsing, public key credential storage. (kora run examples"
  },
  {
    "sec": "EX-88",
    "title": "Example #88: Container & Network Vulnerability Scanner",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "88_vulnerability_scanner_coordinator — CVE vulnerability database matcher, CVSS v3.1 base score calculator, port scan worker coordinator, and Jira ticket generator. (kora run "
  },
  {
    "sec": "EX-89",
    "title": "Example #89: Immutable Cryptographic Audit Trail (SOC 2 / ISO 27001)",
    "category": "Example / Cybersecurity",
    "url": "pages/examples-catalog.html#domain-cybersecurity",
    "snippet": "89_compliance_audit_ledger — Merkle hash chain linking audit logs, WORM (Write Once Read Many) storage simulator, tamper alarms, and compliance export. (kora run examples/89_c"
  },
  {
    "sec": "EX-90",
    "title": "Example #90: WebRTC SFU Media Router & SDP Signaling",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "90_webrtc_signaling_sfu — SDP offer/answer exchange broker, ICE candidate gathering coordinator, Selective Forwarding Unit (SFU) track subscription. (kora run examples/90_webr"
  },
  {
    "sec": "EX-91",
    "title": "Example #91: CRDT Collaborative Real-Time Document Editor",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "91_collaborative_crdt_doc — Conflict-free Replicated Data Type (YATA / Logoot sequence CRDT), multi-cursor position broadcast, and delta synchronization. (kora run examples/91"
  },
  {
    "sec": "EX-92",
    "title": "Example #92: Multi-Room WebSocket Chat & Presence Cluster",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "92_chat_multi_room_cluster — Distributed channel subscriptions, typing indicator ephemeral broadcasts, message delivery ACK tracking, and presence heartbeats. (kora run exampl"
  },
  {
    "sec": "EX-93",
    "title": "Example #93: Live Audio Transcoding & Packet Chunking Pipeline",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "93_live_audio_transcoder_pipeline — PCM to Opus audio frame chunking, adaptive jitter buffer manager, packet loss concealment (PLC), and audio level metering. (kora run exampl"
  },
  {
    "sec": "EX-94",
    "title": "Example #94: Interactive Vector Whiteboard & Delta Sync",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "94_interactive_whiteboard_mesh — Bézier curve vector stroke serialization, undo/redo delta stack history, binary WebSocket packing, and laser pointer sharing. (kora run exampl"
  },
  {
    "sec": "EX-95",
    "title": "Example #95: Multiplayer Game 60Hz Tick State Synchronizer",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "95_gaming_state_synchronizer — Server authoritative tick loop (60 FPS), client-side prediction reconciler, snapshot interpolation, and lag compensation rollback. (kora run exa"
  },
  {
    "sec": "EX-96",
    "title": "Example #96: Video on Demand (VOD) HLS/DASH Transmuxer",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "96_video_on_demand_transmuxer — MPEG-TS to fMP4 chunker, HLS m3u8 master playlist generation, multi-bitrate ladder (1080p, 720p, 480p), and DRM token verification. (kora run e"
  },
  {
    "sec": "EX-97",
    "title": "Example #97: Lock-Free Michael-Scott Queue & Treiber Stack",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "97_lock_free_collections — Lock-free queue using Compare-And-Swap (CAS), Treiber concurrent stack, and ABA hazard pointer memory reclamation simulation. (kora run examples/97_"
  },
  {
    "sec": "EX-98",
    "title": "Example #98: Log-Structured Merge-Tree (LSM-Tree) Engine",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "98_lsm_tree_storage_engine — In-memory skip list MemTable, immutable on-disk SSTable block writer with Bloom filters, and multi-tier compaction merger. (kora run examples/98_l"
  },
  {
    "sec": "EX-99",
    "title": "Example #99: B+ Tree Disk Pager & Index Node Balancer",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "99_b_plus_tree_indexer — Disk-page backed B+ Tree index, node split and merge balancing heuristics, and cursor range query iterators. (kora run examples/99_b_plus_tree_indexer"
  },
  {
    "sec": "EX-100",
    "title": "Example #100: Spatial 2D R-Tree & k-Nearest Neighbors (k-NN)",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "100_spatial_r_tree_indexer — Hierarchical minimum bounding box (MBR) spatial indexing, quadratic node split algorithm, and k-NN nearest point search. (kora run examples/100_sp"
  },
  {
    "sec": "EX-101",
    "title": "Example #101: Pratt Parsing & Bytecode Virtual Machine",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "101_ast_parser_compiler_toy — Top-Down Operator Precedence (Pratt Parser), Abstract Syntax Tree (AST) node generation, and register-based stack VM bytecode emulator. (kora run"
  },
  {
    "sec": "EX-102",
    "title": "Example #102: Graph Algorithms & Tarjan SCC / PageRank",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "102_graph_network_algorithms — Adjacency-list directed graph, Tarjan's Strongly Connected Components (SCC) algorithm, and PageRank power iteration convergence. (kora run examp"
  },
  {
    "sec": "EX-103",
    "title": "Example #103: Probabilistic Bloom & Cuckoo Filter Suite",
    "category": "Example / Realtime Media",
    "url": "pages/examples-catalog.html#domain-media-systems",
    "snippet": "103_bloom_cuckoo_filter_suite — Standard bitset Bloom filter with Murmur3 hashing, Counting Bloom filter with decrement, and Cuckoo filter with victim kick-out evictions. (kor"
  },
  {
    "sec": "EX-104",
    "title": "Example #104: Complete Kora Master Showcase (All-in-One Reference Project)",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "104_complete_kora_master_showcase — This reference project demonstrates every Clean Architecture file type, every scalar/collection variable type, every language construct, an"
  },
  {
    "sec": "EX-105",
    "title": "Example #105: Reactive Web UI Views (`*.view.kora`, `*.page.kora`, `*.component.kora`, `*.layout.kora`)",
    "category": "Example / Core Language",
    "url": "pages/examples-catalog.html#domain-core-web",
    "snippet": "105_reactive_web_ui_views — Demonstrates Kora's native, zero-JS-boilerplate reactive frontend files with instant DOM updates driven by state variables, two-way @bind inputs, @"
  }
];
