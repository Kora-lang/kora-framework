# Kora Native Web Portal (`kora-web-portal/`)

This project is the **complete Kora Official Documentation Portal** (`documentation/` — all 21 chapters, 162 technical sections, and 105 production examples) converted faithfully into **native Kora Reactive Web UI files** (`*.layout.kora`, `*.component.kora`, `*.page.kora`).

## Architecture (Angular-Style Clean Separation: `.html` + `.css` + `.kora`)

```
kora-web-portal/
├── kora.toml                           # Site metadata for automatic SEO / sitemap.xml / llms.txt
├── assets/logo.svg                     # Official Kora SVG emblem
├── layouts/
│   ├── portal.layout.kora              # Layout reactive theme state
│   ├── portal.layout.html              # Pure native HTML layout (<Navbar />, <Sidebar />, <slot />, <Footer />)
│   └── portal.layout.css               # Pure native CSS design tokens
├── components/
│   ├── navbar.component.kora           # Reactive theme toggle logic
│   ├── navbar.component.html           # Pure native HTML navbar
│   ├── sidebar.component.html          # Pure native HTML sidebar (zero .kora boilerplate!)
│   └── footer.component.html           # Pure native HTML footer (zero .kora boilerplate!)
├── pages/
│   ├── *.page.html                     # 20 pure native HTML chapters (100% VS Code HTML highlighting!)
│   ├── examples_catalog.page.kora/.html # Interactive live-filtered 105-example catalog
│   └── examples/[slug].page.kora/.html  # Dynamic /examples/:slug route with dynamic SEO/GEO/LLM
└── scripts/
    └── sync_from_docs.py               # Syncs documentation/ -> pure HTML & Angular-style pages
```

## Automatic SEO, GEO, LLM & Discovery Endpoints

Every `kora run kora-web-portal` server automatically serves:
- **`/sitemap.xml`** — Standards-compliant XML Sitemap covering all static routes
- **`/robots.txt`** — Search & AI crawler directives pointing to `/sitemap.xml` and `/llms.txt`
- **`/llms.txt`** & **`/llms-full.txt`** — Structured Markdown index & full-text export for AI/LLM agents
- **`/manifest.webmanifest`** — Web App Manifest
- **Full per-page SEO + GEO + JSON-LD**: OpenGraph, Twitter/X Cards, canonical URLs, `hreflang`, `<script type="application/ld+json">`, and live Edge GEO headers (`CF-IPCountry`, `X-Geo-Region`, `Accept-Language` -> `{{geoCountry}}`)!

## Dynamic File-System Routing

Kora automatically maps bracket-named UI files to dynamic HTTP routes and injects the live URL parameters directly into both SSR `{{param}}` output and reactive client state:

| File Path | Auto-Inferred Route | Injected Reactive Variable |
|:---|:---|:---|
| `pages/index.page.kora` | `/` | — |
| `pages/examples/[slug].page.kora` | `/examples/:slug` | `{{slug}}` |
| `pages/users/[id].page.kora` | `/users/:id` | `{{id}}` |
| `pages/docs/[...path].page.kora` | `/docs/*path` | `{{path}}` |

## Run & Verify with Kora CLI

```bash
# 1. Verify all 25 Kora Web UI files (syntax, reactive bindings, CSP E6006, Clean Architecture E5005)
kora check kora-web-portal

# 2. Enforce official Clean Code formatting
kora fmt kora-web-portal --check

# 3. Serve the entire documentation portal natively via Kora Reactive Web UI Server
KORA_PORT=18421 kora run kora-web-portal
# Open http://127.0.0.1:18421/
```

## Re-Synchronize From `documentation/`

Whenever `documentation/` is updated, regenerate all `.page.kora` chapters cleanly:

```bash
python3 kora-web-portal/scripts/sync_from_docs.py
kora fmt kora-web-portal
kora check kora-web-portal
```
