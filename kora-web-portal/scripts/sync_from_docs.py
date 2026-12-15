#!/usr/bin/env python3
"""
Converts the entire Kora Official Documentation Portal (`documentation/`) into
Angular-style Kora Web UI files inside `kora-web-portal/pages/`:
  - Static documentation chapters -> pure native `*.page.html` (zero `.kora` boilerplate,
    full VS Code HTML syntax highlighting, Emmet, and automatic SEO/GEO/LLM/sitemap.xml!)
  - Interactive pages (`examples_catalog`) -> paired `examples_catalog.page.kora` + `examples_catalog.page.html`
"""

from __future__ import annotations

import html
import re
import shutil
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
DOCS_DIR = REPO_ROOT / "documentation"
PORTAL_DIR = REPO_ROOT / "kora-web-portal"
PAGES_OUT = PORTAL_DIR / "pages"


def rewrite_links(body: str) -> str:
    body = re.sub(r'href="(?:\.\./)?index\.html(#[^"]*)?"', r'href="/\1"', body)
    body = re.sub(
        r'href="(?:\.\./)?pages/([a-z0-9-]+)\.html(#[^"]*)?"',
        r'href="/\1\2"',
        body,
    )
    body = re.sub(
        r'href="([a-z0-9-]+)\.html(#[^"]*)?"',
        r'href="/\1\2"',
        body,
    )
    body = body.replace('src="../assets/', 'src="/assets/').replace('src="assets/', 'src="/assets/')
    return body


def extract_main_content(raw_html: str) -> str:
    cleaned = re.sub(r"<script\b[^>]*>.*?</script>", "", raw_html, flags=re.DOTALL | re.IGNORECASE)
    cleaned = re.sub(r"<style\b[^>]*>.*?</style>", "", cleaned, flags=re.DOTALL | re.IGNORECASE)
    m = re.search(r"<main\b[^>]*>(.*)</main>", cleaned, flags=re.DOTALL | re.IGNORECASE)
    inner = m.group(1) if m else cleaned
    inner = rewrite_links(inner)
    # Escape example directives inside <pre><code> so code examples stay literal text
    inner = re.sub(
        r"(<pre\b[^>]*>.*?</pre>)",
        lambda mm: mm.group(1)
        .replace("@click=", "&#64;click=")
        .replace("@bind=", "&#64;bind=")
        .replace("@input=", "&#64;input="),
        inner,
        flags=re.DOTALL | re.IGNORECASE,
    )
    return inner.strip()


def extract_meta(raw_html: str, fallback_title: str) -> tuple[str, str]:
    tm = re.search(r"<title>(.*?)</title>", raw_html, flags=re.DOTALL | re.IGNORECASE)
    title = html.unescape(tm.group(1).strip()) if tm else fallback_title
    dm = re.search(r'<meta\s+name="description"\s+content="([^"]*)"', raw_html, flags=re.IGNORECASE)
    desc = html.unescape(dm.group(1).strip()) if dm else f"Kora documentation chapter: {title}"
    return title, desc


def main() -> int:
    PAGES_OUT.mkdir(parents=True, exist_ok=True)
    assets_out = PORTAL_DIR / "assets"
    assets_out.mkdir(parents=True, exist_ok=True)
    logo_src = DOCS_DIR / "assets/logo.svg"
    if logo_src.is_file():
        shutil.copy2(logo_src, assets_out / "logo.svg")

    sources = [("index", "/", DOCS_DIR / "index.html")]
    for p in sorted((DOCS_DIR / "pages").glob("*.html")):
        if p.name == "language-tour.html":
            continue
        sources.append((p.stem, f"/{p.stem}", p))

    written = 0
    for slug, route, html_path in sources:
        raw = html_path.read_text(encoding="utf-8", errors="ignore")
        title, desc = extract_meta(raw, slug)
        body = extract_main_content(raw)
        base_name = slug.replace("-", "_")

        if slug == "examples-catalog":
            # Interactive Angular-style pair: .page.kora (state + actions + SEO/LLM) + pure .page.html
            body = body.replace(
                'class="example-card"',
                'class="example-card" data-kora-filter-item="1"',
            )
            body = re.sub(
                r'<input[^>]*id="example-filter-input"[^>]*>',
                '<input type="search" class="kp-input" @bind="searchQuery" placeholder="Live Kora filter across all production projects (e.g. showcase, web, raft, fintech, rag)..." />',
                body,
            )
            body = re.sub(
                r'<div class="filter-bar" id="example-domain-pills">.*?</div>',
                '<div class="kp-filter-bar"><button class="kp-btn" @click="resetFilter">Show All</button><span class="badge">Query: {{searchQuery}}</span><span class="badge">Visible: <span id="kora-visible-count">all</span></span></div>',
                body,
                flags=re.DOTALL,
            )
            kora_src = (
                "// Interactive Examples Catalog Logic (paired automatically with examples_catalog.page.html)\n"
                '@route("/examples-catalog")\n'
                f'@title("{title.replace(chr(34), chr(92) + chr(34))}")\n'
                '@layout("PortalLayout")\n'
                f'@description("{desc.replace(chr(34), chr(92) + chr(34))}")\n'
                '@keywords("kora, examples, clean architecture, rust, backend, reactive web ui")\n'
                '@geo("GLOBAL")\n'
                '@llm("Searchable catalog of all official Kora production examples across 10 industry domains.")\n'
                '@schema("CollectionPage")\n'
                '@sitemap("daily, 0.9")\n'
                "page ExamplesCatalogPage {\n"
                '    state searchQuery: String = ""\n'
                '    state activeDomain: String = "all"\n\n'
                "    fn resetFilter() {\n"
                '        searchQuery = ""\n'
                '        activeDomain = "all"\n'
                "    }\n"
                "}\n"
            )
            (PAGES_OUT / f"{base_name}.page.kora").write_text(kora_src, encoding="utf-8")
            (PAGES_OUT / f"{base_name}.page.html").write_text(body + "\n", encoding="utf-8")
        else:
            # Pure standalone HTML page — zero .kora boilerplate required!
            # Full native VS Code HTML syntax highlighting, Emmet, and automatic SEO/GEO/LLM/sitemap.xml!
            pure_html = (
                "<!doctype html>\n"
                '<html lang="en">\n'
                "<head>\n"
                f"  <title>{html.escape(title)}</title>\n"
                f'  <meta name="description" content="{html.escape(desc, quote=True)}">\n'
                f'  <meta name="kora-route" content="{html.escape(route, quote=True)}">\n'
                '  <meta name="kora-layout" content="PortalLayout">\n'
                f'  <meta name="llm-summary" content="{html.escape(desc, quote=True)}">\n'
                '  <meta name="schema-type" content="TechArticle">\n'
                '  <meta name="sitemap-changefreq" content="weekly">\n'
                f'  <meta name="sitemap-priority" content="{"1.0" if route == "/" else "0.8"}">\n'
                "</head>\n"
                "<body>\n"
                f"{body}\n"
                "</body>\n"
                "</html>\n"
            )
            (PAGES_OUT / f"{base_name}.page.html").write_text(pure_html, encoding="utf-8")
        written += 1

    print(f"[kora-web-portal] Synced {written} pure HTML / Angular-style chapters into {PAGES_OUT.relative_to(REPO_ROOT)}/")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
