#!/usr/bin/env python3
"""
Kora Automated Ecosystem Synchronizer.

Scans `examples/` and `crates/` as the single source of truth and deterministically
synchronizes:
  1. `integrations/vscode/knowledge/examples/catalog.json` (VS Code / Antigravity extension catalog)
  2. `documentation/data/examples.json` (public JSON feed for www.kora-lang.org)
  3. `documentation/pages/examples-catalog.html` (full interactive portal catalog page)
  4. `documentation/js/shell.js` & `documentation/index.html` (exact example & crate counts)
  5. `documentation/js/search-index.js` (complete portal search index across all pages & examples)
  6. `examples/README.md` (official repository examples index table)

Designed to be 100% deterministic and idempotent so it can run automatically in
GitHub Actions CI/CD before packaging and publishing.
"""

from __future__ import annotations

import html
import json
import os
import re
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

REPO_ROOT = Path(__file__).resolve().parent.parent
OFFICIAL_REPO_URL = "https://github.com/Kora-lang/kora-framework"
OFFICIAL_REPO_GIT = f"{OFFICIAL_REPO_URL}.git"

DOMAINS = [
    {
        "id": "domain-core-web",
        "sec": "153",
        "pill": "Core Language",
        "title": "Core Language, Clean Architecture & Master Showcase",
        "category": "Language Fundamentals & Web APIs",
        "desc": (
            "Foundational REST APIs, Clean Architecture DI, CRUD with SEO/Geo, MySQL ORM, "
            "Argon2id JWT Auth, WebSockets, Actors, OpenAPI 3.1, Enterprise Showcase, DTO defense, "
            "Try/Catch resilience, Event-Driven Microservices, Modular Monolith, IoT Telemetry, and "
            "Master Showcase projects covering every Kora language feature and file type."
        ),
    },
    {
        "id": "domain-ds-runtime",
        "sec": "154",
        "pill": "Data Structures",
        "title": "Data Structures, Type Inference & Persistence",
        "category": "Data Structures & Persistence",
        "desc": (
            "Sequential collections, associative maps, set algebra, specialized algorithmic "
            "trees/graphs/caches, Hindley-Milner type inference, async streams/arenas, Redis KV "
            "caching, MongoDB NoSQL documents, and enterprise PDF/Excel/Media/Email."
        ),
    },
    {
        "id": "domain-fintech",
        "sec": "155",
        "pill": "FinTech",
        "title": "FinTech, Core Banking & Quantitative Trading",
        "category": "FinTech & High-Frequency Trading",
        "desc": (
            "Double-entry ledgers, limit order books, ISO 20022 payment gateways, real-time "
            "fraud detection, options pricing, market-making engines, credit scoring, SWIFT "
            "reconciliation, AML compliance, and multi-currency treasury."
        ),
    },
    {
        "id": "domain-healthcare",
        "sec": "156",
        "pill": "Healthcare",
        "title": "Healthcare, Clinical Systems & Genomics",
        "category": "Healthcare & Clinical Systems",
        "desc": (
            "HIPAA-compliant EHR vaults, FHIR clinical interop, HL7 lab telemetry, telemedicine "
            "scheduling, pharmacy inventory, ICU alert monitors, clinical trial analytics, DICOM "
            "imaging pipelines, and genomic sequence indexing."
        ),
    },
    {
        "id": "domain-cloud-infra",
        "sec": "157",
        "pill": "Cloud & Consensus",
        "title": "Distributed Cloud Infrastructure & Consensus",
        "category": "Distributed Cloud Infrastructure",
        "desc": (
            "Raft consensus state machines, distributed locks, API gateways, L7 load balancers, "
            "service mesh control planes, container schedulers, distributed cron, log aggregators, "
            "OpenTelemetry metric collectors, and feature-flag rollouts."
        ),
    },
    {
        "id": "domain-ecommerce",
        "sec": "158",
        "pill": "E-Commerce",
        "title": "E-Commerce, Supply Chain & Logistics",
        "category": "E-Commerce & Supply Chain",
        "desc": (
            "Distributed inventory reservations, flash-sale queues, pricing engines, cart "
            "orchestration, order fulfillment sagas, shipping route optimization, warehouse WMS, "
            "marketplace settlement, subscription billing, and loyalty ledgers."
        ),
    },
    {
        "id": "domain-iot-robotics",
        "sec": "159",
        "pill": "Industrial IoT",
        "title": "Industrial IoT, Robotics & SCADA Control",
        "category": "Industrial IoT & Robotics",
        "desc": (
            "Smart-grid telemetry, fleet GPS trackers, drone telemetry relays, predictive "
            "maintenance pipelines, MQTT message brokers, autonomous robotics planners, SCADA "
            "industrial controllers, smart agriculture sensors, and edge gateways."
        ),
    },
    {
        "id": "domain-ai-ml",
        "sec": "160",
        "pill": "AI Engineering",
        "title": "AI Engineering, LLM Orchestration & Vector Search",
        "category": "AI Engineering & Vector Search",
        "desc": (
            "Vector HNSW databases, RAG retrieval pipelines, LLM streaming gateways, multi-agent "
            "workflow orchestrators, semantic caches, prompt guards, feature stores, model "
            "serving routers, evaluation harnesses, and embedding indexers."
        ),
    },
    {
        "id": "domain-cybersecurity",
        "sec": "161",
        "pill": "Cybersecurity",
        "title": "Cybersecurity, Identity & Zero-Trust",
        "category": "Security & Cryptography",
        "desc": (
            "Zero-trust policy engines, OAuth2/OIDC identity providers, hardware secret vaults, "
            "SIEM threat correlators, WAF request inspectors, DDoS rate limiters, audit log "
            "tamper-proof chains, and vulnerability scanners."
        ),
    },
    {
        "id": "domain-media-systems",
        "sec": "162",
        "pill": "Realtime Media",
        "title": "Realtime Media, Collaborative Sync & Storage Engines",
        "category": "Realtime Media & Storage Engines",
        "desc": (
            "WebRTC SFU signaling, CRDT collaborative docs, multi-room chat clusters, live audio "
            "transcoders, interactive whiteboards, game state sync, VOD transmuxers, lock-free "
            "collections, LSM-trees, B+Trees, Pratt parsers, graph algorithms, and Bloom/Cuckoo filters."
        ),
    },
]

DOMAIN_BY_ID = {d["id"]: d for d in DOMAINS}

ACRONYMS = {
    "api": "API",
    "apis": "APIs",
    "orm": "ORM",
    "jwt": "JWT",
    "crud": "CRUD",
    "dto": "DTO",
    "iot": "IoT",
    "kv": "KV",
    "nosql": "NoSQL",
    "sql": "SQL",
    "mysql": "MySQL",
    "pdf": "PDF",
    "csv": "CSV",
    "hft": "HFT",
    "iso": "ISO",
    "swift": "SWIFT",
    "aml": "AML",
    "ehr": "EHR",
    "fhir": "FHIR",
    "hl7": "HL7",
    "icu": "ICU",
    "dicom": "DICOM",
    "hipaa": "HIPAA",
    "l7": "L7",
    "wms": "WMS",
    "gps": "GPS",
    "mqtt": "MQTT",
    "scada": "SCADA",
    "ai": "AI",
    "ml": "ML",
    "llm": "LLM",
    "rag": "RAG",
    "hnsw": "HNSW",
    "oauth2": "OAuth2",
    "oidc": "OIDC",
    "siem": "SIEM",
    "waf": "WAF",
    "ddos": "DDoS",
    "webrtc": "WebRTC",
    "sfu": "SFU",
    "crdt": "CRDT",
    "vod": "VOD",
    "lsm": "LSM",
    "ast": "AST",
    "vm": "VM",
    "scc": "SCC",
    "openapi": "OpenAPI",
    "grpc": "gRPC",
    "graphql": "GraphQL",
    "tls": "TLS",
    "sse": "SSE",
}

EMOJI_RE = re.compile(
    "["
    "\U0001F300-\U0001FAFF"
    "\U00002600-\U000027BF"
    "\U0001F1E6-\U0001F1FF"
    "\u200d\ufe0f"
    "]+",
    flags=re.UNICODE,
)


def strip_emojis(text: str) -> str:
    return re.sub(r"\s{2,}", " ", EMOJI_RE.sub("", text)).strip()


def clean_markdown_inline(text: str) -> str:
    text = strip_emojis(text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    text = re.sub(r"[*_`]+", "", text)
    text = re.sub(r"\s+", " ", text).strip()
    return text


def title_from_slug(slug: str) -> str:
    body = re.sub(r"^\d+_", "", slug)
    words = []
    for part in body.split("_"):
        low = part.lower()
        if low in ACRONYMS:
            words.append(ACRONYMS[low])
        else:
            words.append(part.capitalize())
    return " ".join(words)


def classify_domain(num: int, slug: str, text_blob: str) -> str:
    if 1 <= num <= 14:
        return "domain-core-web"
    if 15 <= num <= 23:
        return "domain-ds-runtime"
    if 24 <= num <= 33:
        return "domain-fintech"
    if 34 <= num <= 42:
        return "domain-healthcare"
    if 43 <= num <= 52:
        return "domain-cloud-infra"
    if 53 <= num <= 62:
        return "domain-ecommerce"
    if 63 <= num <= 71:
        return "domain-iot-robotics"
    if 72 <= num <= 81:
        return "domain-ai-ml"
    if 82 <= num <= 89:
        return "domain-cybersecurity"
    if 90 <= num <= 103:
        return "domain-media-systems"

    # Dynamic classification for 104+ examples
    s = slug.lower()
    blob = f"{s} {text_blob.lower()}"
    if "master_showcase" in s or "showcase" in s or "clean_architecture" in s:
        return "domain-core-web"
    if any(k in blob for k in ("fintech", "banking", "ledger", "payment", "trading", "order_book", "treasury")):
        return "domain-fintech"
    if any(k in blob for k in ("health", "clinical", "fhir", "hl7", "hipaa", "genomic", "dicom")):
        return "domain-healthcare"
    if any(k in blob for k in ("raft", "consensus", "kubernetes", "k8s", "gateway", "mesh", "scheduler", "grpc")):
        return "domain-cloud-infra"
    if any(k in blob for k in ("ecommerce", "cart", "inventory", "logistics", "warehouse", "checkout", "billing")):
        return "domain-ecommerce"
    if any(k in blob for k in ("iot", "scada", "robotics", "mqtt", "telemetry", "sensor", "drone")):
        return "domain-iot-robotics"
    if any(k in blob for k in ("llm", "rag", "vector", "embedding", "neural", "inference", "agent")):
        return "domain-ai-ml"
    if any(k in blob for k in ("zero_trust", "oauth", "oidc", "siem", "vault", "waf", "ddos", "security")):
        return "domain-cybersecurity"
    if any(k in blob for k in ("webrtc", "crdt", "transcod", "video", "audio", "lsm", "btree", "bloom", "cuckoo")):
        return "domain-media-systems"
    if any(k in blob for k in ("data_structure", "cache", "redis", "mongo", "nosql", "heap", "trie", "graph")):
        return "domain-ds-runtime"
    return "domain-core-web"


def detect_entrypoint(ex_dir: Path) -> str:
    candidates = [
        "src/main.kora",
        "main.kora",
        "src/main.kr",
        "main.kr",
        "src/app.kora",
        "app.kora",
    ]
    for rel in candidates:
        if (ex_dir / rel).is_file():
            return rel
    kora_files = sorted(
        p.relative_to(ex_dir).as_posix()
        for p in ex_dir.rglob("*")
        if p.is_file() and p.suffix in (".kora", ".kr")
    )
    return kora_files[0] if kora_files else "main.kora"


def parse_example(ex_dir: Path) -> Optional[Dict]:
    slug = ex_dir.name
    m = re.match(r"^(\d+)_", slug)
    if not m:
        return None
    num = int(m.group(1))

    kora_files = [
        p
        for p in ex_dir.rglob("*")
        if p.is_file()
        and p.suffix in (".kora", ".kr")
        and not any(part.startswith(".") or part in ("target", "node_modules") for part in p.relative_to(ex_dir).parts)
    ]
    if not kora_files:
        return None

    has_tests = any(
        "test" in p.name.lower() or "spec" in p.name.lower() or "tests" in p.relative_to(ex_dir).parts
        for p in kora_files
    )
    has_docker = (ex_dir / "Dockerfile").is_file() or (ex_dir / "docker-compose.yml").is_file()
    entrypoint = detect_entrypoint(ex_dir)

    name = title_from_slug(slug)
    description = ""
    difficulty = "Beginner" if num <= 2 else ("Intermediate" if num <= 22 else "Advanced")
    explicit_category = ""
    readme_text = ""

    readme_path = ex_dir / "README.md"
    if readme_path.is_file():
        readme_text = readme_path.read_text(encoding="utf-8", errors="ignore")
        in_code_block = False
        for raw_line in readme_text.splitlines():
            line = raw_line.strip()
            if line.startswith("```"):
                in_code_block = not in_code_block
                continue
            if in_code_block:
                continue
            if line.startswith("# ") and name == title_from_slug(slug):
                heading = strip_emojis(line[2:].strip())
                heading = re.sub(r"^Example\s+\d+\s*[:—-]\s*", "", heading, flags=re.IGNORECASE)
                heading = re.sub(r"^\d+\s*[:—-]\s*", "", heading)
                if heading:
                    name = heading
            elif re.match(r"^(\*\*)?Category(\*\*)?\s*:", line, flags=re.IGNORECASE):
                explicit_category = clean_markdown_inline(line.split(":", 1)[1])
            elif re.match(r"^(\*\*)?Difficulty(\*\*)?\s*:", line, flags=re.IGNORECASE):
                diff_val = clean_markdown_inline(line.split(":", 1)[1])
                if diff_val:
                    difficulty = diff_val
            elif (
                not description
                and line
                and not line.startswith(("#", "---", "|", ">", "-", "*", "!", "<"))
                and not re.match(r"^(\*\*)?(Category|Difficulty|Entrypoint|Command)(\*\*)?\s*:", line, flags=re.IGNORECASE)
            ):
                cleaned = clean_markdown_inline(line)
                if len(cleaned) >= 20:
                    description = cleaned

    if not description:
        description = (
            f"Clean Architecture reference project in examples/{slug}/ with modular layers, "
            f"type-checked Kora modules ({len(kora_files)} files), and runnable entrypoint."
        )
    if len(description) > 220:
        description = description[:217].rstrip() + "..."

    domain_id = classify_domain(num, slug, readme_text)
    domain_meta = DOMAIN_BY_ID[domain_id]
    category = explicit_category or domain_meta["category"]

    return {
        "number": num,
        "slug": slug,
        "name": name,
        "category": category,
        "domain": domain_id,
        "difficulty": difficulty,
        "description": description,
        "path": f"examples/{slug}",
        "file_count": len(kora_files),
        "has_tests": has_tests,
        "has_docker": has_docker,
        "entrypoint": entrypoint,
        "github_url": f"{OFFICIAL_REPO_URL}/tree/main/examples/{slug}",
        "run_command": f"kora run examples/{slug}/{entrypoint}",
    }


def discover_examples() -> List[Dict]:
    examples_root = REPO_ROOT / "examples"
    items: List[Dict] = []
    for entry in sorted(examples_root.iterdir()):
        if entry.is_dir() and not entry.name.startswith("."):
            info = parse_example(entry)
            if info:
                items.append(info)
    items.sort(key=lambda x: (x["number"], x["slug"]))
    return items


def count_workspace_crates() -> int:
    crates_dir = REPO_ROOT / "crates"
    if not crates_dir.is_dir():
        return 0
    return sum(
        1
        for d in crates_dir.iterdir()
        if d.is_dir() and (d / "Cargo.toml").is_file()
    )


def write_if_changed(path: Path, content: str) -> bool:
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        old = path.read_text(encoding="utf-8")
        if old == content:
            return False
    path.write_text(content, encoding="utf-8")
    return True


def sync_vscode_and_portal_json(examples: List[Dict]) -> List[str]:
    changed: List[str] = []

    vscode_payload = {
        "total": len(examples),
        "repository": OFFICIAL_REPO_GIT,
        "examples": [
            {
                "slug": ex["slug"],
                "name": ex["name"],
                "category": ex["category"],
                "domain": ex["domain"],
                "difficulty": ex["difficulty"],
                "description": ex["description"],
                "path": ex["path"],
                "file_count": ex["file_count"],
                "has_tests": ex["has_tests"],
                "has_docker": ex["has_docker"],
                "entrypoint": ex["entrypoint"],
                "github_url": ex["github_url"],
            }
            for ex in examples
        ],
    }
    vscode_json = json.dumps(vscode_payload, indent=2, ensure_ascii=False) + "\n"
    vscode_target = REPO_ROOT / "integrations/vscode/knowledge/examples/catalog.json"
    if write_if_changed(vscode_target, vscode_json):
        changed.append(vscode_target.relative_to(REPO_ROOT).as_posix())

    portal_target = REPO_ROOT / "documentation/data/examples.json"
    if write_if_changed(portal_target, vscode_json):
        changed.append(portal_target.relative_to(REPO_ROOT).as_posix())

    return changed


def format_range_label(nums: List[int]) -> str:
    if not nums:
        return ""
    nums = sorted(nums)
    ranges: List[Tuple[int, int]] = []
    start = prev = nums[0]
    for n in nums[1:]:
        if n == prev + 1:
            prev = n
        else:
            ranges.append((start, prev))
            start = prev = n
    ranges.append((start, prev))
    parts = [f"{a:02d}-{b:02d}" if a != b else f"{a:02d}" for a, b in ranges]
    return ", ".join(parts)


def sync_examples_catalog_html(examples: List[Dict]) -> bool:
    total = len(examples)
    grouped: Dict[str, List[Dict]] = {d["id"]: [] for d in DOMAINS}
    for ex in examples:
        grouped[ex["domain"]].append(ex)

    pills_html = [f'<button class="filter-pill active" type="button" data-domain="all">All {total} Projects</button>']
    sections_html: List[str] = []

    for d in DOMAINS:
        dom_id = d["id"]
        dom_items = grouped[dom_id]
        pills_html.append(
            f'<button class="filter-pill" type="button" data-domain="{dom_id}">'
            f'{html.escape(d["pill"])} ({len(dom_items)})</button>'
        )

        range_str = format_range_label([ex["number"] for ex in dom_items])
        heading_suffix = f" ({range_str})" if range_str else ""

        cards_html: List[str] = []
        for ex in dom_items:
            search_tokens = " ".join(
                [
                    f"{ex['number']:02d}",
                    str(ex["number"]),
                    ex["slug"],
                    ex["name"].lower(),
                    ex["category"].lower(),
                    ex["description"].lower(),
                ]
            )
            cards_html.append(
                f'          <div class="example-card" data-domain="{dom_id}" data-search="{html.escape(search_tokens, quote=True)}">\n'
                f'            <div class="example-card-top">\n'
                f'              <span class="example-num">#{ex["number"]:02d}</span>\n'
                f'              <a href="{html.escape(ex["github_url"], quote=True)}" target="_blank" rel="noopener" style="font-size:0.78rem;font-weight:600;">GitHub Source</a>\n'
                f'            </div>\n'
                f'            <div class="example-title">{html.escape(ex["name"])}</div>\n'
                f'            <div class="example-desc">{html.escape(ex["description"])} (<code>{html.escape(ex["path"])}/</code> &middot; {ex["file_count"]} files)</div>\n'
                f'            <div class="example-cmd">{html.escape(ex["run_command"])}</div>\n'
                f'          </div>'
            )

        sections_html.append(
            f'        <section class="domain-block" data-domain-section="{dom_id}">\n'
            f'          <h2 id="{dom_id}"><span class="section-num">{d["sec"]}</span> {html.escape(d["title"])}{html.escape(heading_suffix)}</h2>\n'
            f'          <p>{html.escape(d["desc"])}</p>\n'
            f'          <div class="cards-grid grid-3">\n'
            + "\n".join(cards_html)
            + "\n          </div>\n"
            f"        </section>"
        )

    page_html = f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <meta name="color-scheme" content="light dark">
  <script>
    try {{
      const s = localStorage.getItem('color-scheme');
      if (s === 'dark' || s === 'light') {{
        document.documentElement.setAttribute('data-theme', s);
        document.documentElement.style.colorScheme = s;
        const m = document.querySelector('meta[name="color-scheme"]');
        if (m) m.content = s;
      }}
    }} catch {{}}
  </script>
  <title>{total} Production Examples Catalog — Kora Documentation</title>
  <meta name="description" content="Interactive searchable catalog of all {total} official Kora production examples across 10 industry domains with CLI commands and direct links to Kora-lang/kora-framework.">
  <link rel="canonical" href="https://www.kora-lang.org/pages/examples-catalog.html">
  <link rel="icon" type="image/svg+xml" href="../assets/logo.svg">
  <link rel="stylesheet" href="../css/tailwind.css">
  <script defer src="../js/shell.js"></script>
  <script defer src="../js/github-stats.js"></script>
  <script defer src="../js/app.js"></script>
  <script defer src="../js/search-index.js"></script>
  <script defer src="../js/search.js"></script>
  <script defer src="../js/code.js"></script>
</head>
<body>
  <header id="kora-header"></header>
  <div class="docs-container">
    <aside id="kora-sidebar"></aside>
    <main class="main-content">
      <div class="content-inner">
        <div class="content-header">
          <div style="display:flex;gap:0.5rem;flex-wrap:wrap;margin-bottom:0.75rem;">
            <span class="badge badge-blue">Official Reference Matrix</span>
            <span class="badge badge-emerald">{total} Production Projects</span>
            <span class="badge badge-purple">Sections 153&ndash;162</span>
          </div>
          <h1>{total} Production Examples Catalog</h1>
          <p class="lead">
            Every example in <a href="{OFFICIAL_REPO_URL}/tree/main/examples" target="_blank" rel="noopener"><code>examples/</code></a> is a self-contained, compiler-verified Clean Architecture project covering real-world backends across 10 engineering domains. Synchronized automatically from GitHub &mdash; filter interactively below or run any project directly with <code>kora run</code>.
          </p>
        </div>

        <div class="filter-bar">
          <input type="text" id="example-filter-input" class="filter-input" placeholder="Filter {total} projects by name, domain, or technology (e.g. master showcase, raft, fintech, rag, oauth2, webrtc, redis)...">
        </div>
        <div class="filter-bar" id="example-domain-pills">
          {"".join(pills_html)}
        </div>
        <p id="example-count-status" style="font-size:0.84rem;color:var(--text-muted);margin-bottom:1rem;">Showing all {total} reference projects across 10 industry domains.</p>

{chr(10).join(sections_html)}
      </div>
    </main>
    <aside id="kora-toc"></aside>
  </div>

  <script>
    document.addEventListener('DOMContentLoaded', () => {{
      const input = document.getElementById('example-filter-input');
      const pills = document.querySelectorAll('#example-domain-pills .filter-pill');
      const sections = document.querySelectorAll('.domain-block');
      const status = document.getElementById('example-count-status');
      let activeDomain = 'all';

      function applyFilters() {{
        const q = (input ? input.value.trim().toLowerCase() : '');
        let visibleTotal = 0;
        sections.forEach(sec => {{
          const dom = sec.getAttribute('data-domain-section');
          let secVisible = 0;
          sec.querySelectorAll('.example-card').forEach(card => {{
            const matchDomain = (activeDomain === 'all' || dom === activeDomain);
            const hay = card.getAttribute('data-search') || '';
            const matchText = !q || hay.includes(q);
            const show = matchDomain && matchText;
            card.style.display = show ? 'flex' : 'none';
            if (show) {{
              secVisible++;
              visibleTotal++;
            }}
          }});
          sec.style.display = secVisible > 0 ? 'block' : 'none';
        }});
        if (status) {{
          status.textContent = 'Showing ' + visibleTotal + ' of {total} reference projects.';
        }}
      }}

      if (input) input.addEventListener('input', applyFilters);
      pills.forEach(pill => {{
        pill.addEventListener('click', () => {{
          activeDomain = pill.getAttribute('data-domain') || 'all';
          pills.forEach(p => p.classList.toggle('active', p === pill));
          applyFilters();
        }});
      }});
    }});
  </script>
</body>
</html>
"""
    target = REPO_ROOT / "documentation/pages/examples-catalog.html"
    return write_if_changed(target, page_html)


def sync_portal_counts(total_examples: int, total_crates: int) -> List[str]:
    changed: List[str] = []

    shell_path = REPO_ROOT / "documentation/js/shell.js"
    if shell_path.is_file():
        s = shell_path.read_text(encoding="utf-8")
        new_s = re.sub(r"Tooling & \d+ Examples", f"Tooling & {total_examples} Examples", s)
        new_s = re.sub(r"\b\d+ Production Examples\b", f"{total_examples} Production Examples", new_s)
        new_s = re.sub(r">\d+ Examples<", f">{total_examples} Examples<", new_s)
        new_s = re.sub(r"Compiler & \d+ Crates", f"Compiler & {total_crates} Crates", new_s)
        new_s = re.sub(r"\b\d+ Workspace Crates\b", f"{total_crates} Workspace Crates", new_s)
        new_s = re.sub(r">\d+ Crates<", f">{total_crates} Crates<", new_s)
        if write_if_changed(shell_path, new_s):
            changed.append(shell_path.relative_to(REPO_ROOT).as_posix())

    index_path = REPO_ROOT / "documentation/index.html"
    if index_path.is_file():
        s = index_path.read_text(encoding="utf-8")
        new_s = re.sub(r"\b\d+ Production Examples\b", f"{total_examples} Production Examples", s)
        new_s = re.sub(r"\b\d+ Examples\b", f"{total_examples} Examples", new_s)
        new_s = re.sub(r"\b\d+ Reference Projects\b", f"{total_examples} Reference Projects", new_s)
        new_s = re.sub(r"\b\d+ Workspace Crates\b", f"{total_crates} Workspace Crates", new_s)
        new_s = re.sub(
            r'(<div class="text-xs font-mono text-\[var\(--ink-muted\)\]">EXAMPLES</div>\s*<div[^>]*>)\d+(</div>)',
            rf"\g<1>{total_examples}\g<2>",
            new_s,
        )
        if write_if_changed(index_path, new_s):
            changed.append(index_path.relative_to(REPO_ROOT).as_posix())

    return changed


def rebuild_search_index(examples: List[Dict]) -> bool:
    docs_dir = REPO_ROOT / "documentation"
    pages = [
        ("index.html", "Overview"),
        ("pages/installation.html", "Installation"),
        ("pages/language-fundamentals.html", "Language"),
        ("pages/control-flow-functions.html", "Control Flow"),
        ("pages/oop-clean-arch.html", "Clean Architecture"),
        ("pages/data-structures.html", "Data Structures"),
        ("pages/http-routing-openapi.html", "HTTP & OpenAPI"),
        ("pages/middleware-ecosystem.html", "Middleware"),
        ("pages/database-orm.html", "Database & ORM"),
        ("pages/libraries-integrations.html", "Runtime Libraries"),
        ("pages/concurrency-streams.html", "Concurrency"),
        ("pages/realtime-websockets.html", "Realtime"),
        ("pages/microservices-events.html", "Microservices"),
        ("pages/security-hardened-architecture.html", "Security"),
        ("pages/project-feature-templates.html", "Templates"),
        ("pages/compiler-internals.html", "Compiler"),
        ("pages/crates-reference.html", "Crates"),
        ("pages/language-gap-analysis.html", "Roadmap"),
        ("pages/cli-tooling.html", "CLI Tooling"),
        ("pages/vscode-extension.html", "IDE Extension"),
        ("pages/examples-catalog.html", "Examples"),
    ]

    entries: List[Dict[str, str]] = []
    h2_pattern = re.compile(
        r'<h2\s+id="([^"]+)"[^>]*>\s*<span\s+class="section-num">([^<]+)</span>\s*(.*?)</h2>',
        flags=re.DOTALL,
    )

    for rel_file, category in pages:
        fpath = docs_dir / rel_file
        if not fpath.is_file():
            continue
        raw = fpath.read_text(encoding="utf-8", errors="ignore")
        matches = list(h2_pattern.finditer(raw))
        for idx, m in enumerate(matches):
            sec_id = m.group(1).strip()
            sec_num = m.group(2).strip()
            title_clean = re.sub(r"<[^>]+>", "", m.group(3)).strip()
            title_clean = html.unescape(re.sub(r"\s+", " ", title_clean))

            start = m.end()
            end = matches[idx + 1].start() if idx + 1 < len(matches) else min(len(raw), start + 1800)
            chunk = raw[start:end]
            chunk = re.sub(r"<script.*?</script>", " ", chunk, flags=re.DOTALL)
            chunk = re.sub(r"<style.*?</style>", " ", chunk, flags=re.DOTALL)
            snippet = re.sub(r"<[^>]+>", " ", chunk)
            snippet = html.unescape(re.sub(r"\s+", " ", snippet)).strip()[:175]

            entries.append(
                {
                    "sec": sec_num,
                    "title": title_clean,
                    "category": category,
                    "url": f"{rel_file}#{sec_id}",
                    "snippet": snippet,
                }
            )

    # Also index every individual example for instant Ctrl+K search!
    for ex in examples:
        entries.append(
            {
                "sec": f"EX-{ex['number']:02d}",
                "title": f"Example #{ex['number']:02d}: {ex['name']}",
                "category": f"Example / {DOMAIN_BY_ID[ex['domain']]['pill']}",
                "url": f"pages/examples-catalog.html#{ex['domain']}",
                "snippet": f"{ex['slug']} — {ex['description']} ({ex['run_command']})"[:175],
            }
        )

    js_content = (
        "/**\n"
        " * Auto-generated Kora Documentation Search Index (scripts/sync_ecosystem.py)\n"
        f" * Total indexed technical sections & examples: {len(entries)}\n"
        " */\n"
        "window.KORA_SEARCH_INDEX = "
        + json.dumps(entries, indent=2, ensure_ascii=False)
        + ";\n"
    )
    target = docs_dir / "js/search-index.js"
    return write_if_changed(target, js_content)


def sync_examples_readme(examples: List[Dict]) -> bool:
    rows = [
        f"| **{ex['number']:02d}** | [`{ex['slug']}`](./{ex['slug']}/) | **{ex['name']}** | {ex['description']} | `{ex['run_command']}` |"
        for ex in examples
    ]
    readme = f"""# Kora Official Examples & Architecture Catalog ({len(examples)} Projects)

Welcome to the official collection of **{len(examples)}** compiler-verified Kora examples. Each example is housed in its own isolated directory to prevent collisions, demonstrate Clean Architecture patterns, and illustrate real-world capabilities of the Kora language and framework.

> This index, the VS Code extension catalog (`integrations/vscode/knowledge/examples/catalog.json`), and the official documentation portal (`documentation/pages/examples-catalog.html`) are automatically synchronized via `python3 scripts/sync_ecosystem.py` on every GitHub push.

---

## Examples Directory Index ({len(examples)} Projects)

| # | Example Directory | Title | Description | Command |
|:---:|:---|:---|:---|:---|
{chr(10).join(rows)}

---

## Strict Clean Architecture Standards

All examples in this repository strictly satisfy Kora's compiler-enforced architectural guard rules:
1. **Model-Class Segregation (`E5003`)**: Data entities defined via `model` and business classes defined via `class` are never co-located in the same file.
2. **Interface Purity (`E5002`)**: Files inside `interfaces/` and `models/` contain zero executable server logic or route handlers.
3. **Enum Purity (`E5001`)**: Files inside `enums/` contain pure variant definitions without methods or routes.
4. **Lean Orchestration (`E5004`)**: `main.kora` is reserved for dependency wiring and mounting routes via `app.use(Router)`.

---

## Verifying All Examples

You can verify the entire catalog in one command:
```bash
# Type check all example entrypoints
for dir in examples/[0-9]*; do
  file="$dir/main.kora"
  [ ! -f "$file" ] && file="$dir/src/main.kora"
  echo "Checking $file..."
  kora check "$file" || exit 1
done
```
"""
    target = REPO_ROOT / "examples/README.md"
    return write_if_changed(target, readme)


def main() -> int:
    examples = discover_examples()
    crates = count_workspace_crates()
    if not examples:
        print("[ERROR] No examples discovered in examples/", file=sys.stderr)
        return 1

    changed: List[str] = []
    changed.extend(sync_vscode_and_portal_json(examples))
    if sync_examples_catalog_html(examples):
        changed.append("documentation/pages/examples-catalog.html")
    changed.extend(sync_portal_counts(len(examples), crates))
    if rebuild_search_index(examples):
        changed.append("documentation/js/search-index.js")
    if sync_examples_readme(examples):
        changed.append("examples/README.md")

    print(f"[Kora Sync] Discovered {len(examples)} examples and {crates} workspace crates.")
    if changed:
        print(f"[Kora Sync] Updated {len(changed)} file(s):")
        for f in changed:
            print(f"  - {f}")
    else:
        print("[Kora Sync] All extension catalogs, documentation pages, search index, and READMEs are already up to date.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
