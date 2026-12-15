/**
 * Kora Official Portal — Tailwind CSS v4 Unified Shell, Native <dialog> Search & Footer
 * Official Website: https://www.kora-lang.org/
 * Official Repository: https://github.com/Kora-lang/kora-framework
 */

(function () {
  const OFFICIAL_SITE = 'https://www.kora-lang.org/';
  const GITHUB_REPO = 'https://github.com/Kora-lang/kora-framework';

  const NAV_GROUPS = [
    {
      title: 'Getting Started',
      items: [
        { file: 'index.html', title: 'Home Portal', sections: '01-08' },
        { file: 'pages/installation.html', title: 'Installation & Setup', sections: '09-20' }
      ]
    },
    {
      title: 'Language Specification',
      items: [
        { file: 'pages/language-fundamentals.html', title: 'Fundamentals & Type System', sections: '21-28' },
        { file: 'pages/control-flow-functions.html', title: 'Control Flow, Enums & Match', sections: '29-36' },
        { file: 'pages/oop-clean-arch.html', title: 'Clean Architecture & OOP', sections: '37-44' },
        { file: 'pages/data-structures.html', title: 'Native Data Structures', sections: '45-52' }
      ]
    },
    {
      title: 'Web, APIs & Data Layer',
      items: [
        { file: 'pages/http-routing-openapi.html', title: 'HTTP Routing & OpenAPI 3.1', sections: '53-60' },
        { file: 'pages/middleware-ecosystem.html', title: 'Middleware Pipeline', sections: '61-67' },
        { file: 'pages/database-orm.html', title: 'Multi-Engine DB & ORM', sections: '68-75' },
        { file: 'pages/libraries-integrations.html', title: 'Enterprise Runtime Libraries', sections: '76-82' }
      ]
    },
    {
      title: 'Concurrency & Distributed',
      items: [
        { file: 'pages/concurrency-streams.html', title: 'Actors, Channels & Streams', sections: '83-90' },
        { file: 'pages/realtime-websockets.html', title: 'Realtime & WebSockets', sections: '91-96' },
        { file: 'pages/microservices-events.html', title: 'Microservices & Event Bus', sections: '97-103' }
      ]
    },
    {
      title: 'Security & Architecture',
      items: [
        { file: 'pages/security-hardened-architecture.html', title: 'Security & Hardening', sections: '104-110' },
        { file: 'pages/project-feature-templates.html', title: 'Project & Feature Templates', sections: '111-116' }
      ]
    },
    {
      title: 'Compiler & 33 Crates',
      items: [
        { file: 'pages/compiler-internals.html', title: 'Compiler Pipeline & Errors', sections: '117-124' },
        { file: 'pages/crates-reference.html', title: '33 Workspace Crates', sections: '125-130' },
        { file: 'pages/language-gap-analysis.html', title: 'Testing, Gaps & Roadmap', sections: '131-135' }
      ]
    },
    {
      title: 'Tooling & 104 Examples',
      items: [
        { file: 'pages/cli-tooling.html', title: 'CLI & Package Manager', sections: '136-145' },
        { file: 'pages/vscode-extension.html', title: 'IDE Extension, LSP & AI Agent', sections: '146-152' },
        { file: 'pages/examples-catalog.html', title: '104 Production Examples', sections: '153-162' }
      ]
    }
  ];

  const FLAT_PAGES = NAV_GROUPS.flatMap(g => g.items.map(item => ({ ...item, group: g.title })));

  function isSubPage() {
    return window.location.pathname.includes('/pages/');
  }

  function resolveHref(file) {
    if (isSubPage()) {
      if (file === 'index.html') return '../index.html';
      return file.replace(/^pages\//, '');
    }
    return file;
  }

  function assetPrefix() {
    return isSubPage() ? '../' : '';
  }

  function getCurrentPageFile() {
    const path = window.location.pathname;
    if (path.includes('/pages/')) {
      const name = path.substring(path.lastIndexOf('/') + 1);
      return 'pages/' + (name || 'index.html');
    }
    return 'index.html';
  }

  function renderHeader() {
    const header = document.getElementById('kora-header');
    if (!header) return;

    const prefix = assetPrefix();
    const showSidebarBtn = Boolean(document.getElementById('kora-sidebar'));

    header.className = 'top-header';
    header.innerHTML = `
      <div class="flex h-full w-full items-center justify-between gap-4 px-5 lg:px-8">
        <div class="flex items-center gap-3 min-w-0">
          ${showSidebarBtn ? `
          <button id="sidebar-toggle" type="button" aria-label="Toggle Navigation Sidebar"
            class="inline-flex md:hidden h-8 w-8 items-center justify-center border border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--ink)] rounded-[2px] cursor-pointer">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <line x1="3" y1="6" x2="21" y2="6"></line>
              <line x1="3" y1="12" x2="21" y2="12"></line>
              <line x1="3" y1="18" x2="21" y2="18"></line>
            </svg>
          </button>` : ''}

          <a href="${resolveHref('index.html')}" class="flex items-center gap-2.5 text-[var(--ink)] hover:no-underline shrink-0">
            <img src="${prefix}assets/logo.svg" alt="Kora" class="h-6 w-6 rounded-[2px]">
            <span class="font-bold tracking-tight text-[15px]">KORA</span>
            <span class="hidden sm:inline-flex font-mono text-[11px] font-semibold px-1.5 py-0.5 border border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent-bright)] rounded-[2px]" data-gh="release">v0.18.0</span>
          </a>

          <nav class="hidden lg:flex items-center gap-1 ml-4 border-l border-[var(--border)] pl-4" aria-label="Primary Navigation">
            <a href="${resolveHref('pages/installation.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">Install</a>
            <a href="${resolveHref('pages/language-fundamentals.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">Docs</a>
            <a href="${resolveHref('pages/crates-reference.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">33 Crates</a>
            <a href="${resolveHref('pages/vscode-extension.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">Extension</a>
            <a href="${resolveHref('pages/cli-tooling.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">CLI</a>
            <a href="${resolveHref('pages/examples-catalog.html')}" class="px-2.5 py-1.5 text-[13px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] hover:bg-[var(--bg-surface)] hover:no-underline rounded-[2px]">104 Examples</a>
          </nav>
        </div>

        <div class="flex items-center gap-2">
          <button id="search-trigger" type="button"
            class="flex items-center justify-between gap-3 h-8 px-2.5 sm:w-64 lg:w-72 border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--ink-muted)] hover:border-[var(--ink-secondary)] hover:text-[var(--ink)] text-[12px] font-mono rounded-[2px] cursor-pointer transition-colors">
            <span class="flex items-center gap-2 truncate">
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="11" cy="11" r="8"></circle>
                <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
              </svg>
              <span class="hidden sm:inline">Search 162 sections...</span>
            </span>
            <kbd class="hidden sm:inline px-1.5 py-0.5 text-[10px] border border-[var(--border)] bg-[var(--bg)] text-[var(--ink-secondary)] rounded-[2px]">Ctrl K</kbd>
          </button>

          <a href="${GITHUB_REPO}" target="_blank" rel="noopener"
            class="inline-flex items-center gap-2 h-8 px-2.5 border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--ink)] hover:border-[var(--accent)] hover:no-underline text-[12px] font-mono font-semibold rounded-[2px] transition-colors shrink-0">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
              <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
            </svg>
            <span class="hidden sm:inline">GitHub</span>
            <span class="px-1.5 py-0.5 text-[11px] bg-[var(--accent-soft)] text-[var(--accent-bright)] rounded-[2px]" data-gh="stars">--</span>
          </a>

          <button id="theme-toggle" type="button" title="Toggle Color Scheme" aria-label="Toggle Color Scheme"
            class="inline-flex h-8 w-8 items-center justify-center border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--ink)] hover:border-[var(--accent)] rounded-[2px] cursor-pointer transition-colors shrink-0">
          </button>
        </div>
      </div>
    `;
  }

  function renderSidebar() {
    const sidebar = document.getElementById('kora-sidebar');
    if (!sidebar) return;

    const currentFile = getCurrentPageFile();
    sidebar.className = 'sidebar';

    let html = '';
    for (const group of NAV_GROUPS) {
      html += `<div class="nav-group">`;
      html += `<div class="nav-title"><span>${group.title}</span><span>${group.items.length}</span></div>`;
      html += `<ul class="nav-list">`;
      for (const item of group.items) {
        const activeClass = item.file === currentFile ? ' active' : '';
        html += `<li><a href="${resolveHref(item.file)}" class="nav-link${activeClass}"><span>${item.title}</span><span class="nav-section-badge">${item.sections}</span></a></li>`;
      }
      html += `</ul></div>`;
    }

    sidebar.innerHTML = html;
  }

  function renderTOC() {
    const toc = document.getElementById('kora-toc');
    if (!toc) return;

    toc.className = 'toc-sidebar';
    const main = document.querySelector('.main-content, .content-area');
    if (!main) return;

    const headings = main.querySelectorAll('h2[id]');
    let html = '<div class="toc-title">On This Page</div><ul class="toc-list">';
    headings.forEach(h => {
      const id = h.getAttribute('id');
      const clone = h.cloneNode(true);
      clone.querySelectorAll('.section-num').forEach(el => el.remove());
      const label = clone.textContent.trim();
      html += `<li><a href="#${id}" class="toc-link">${label}</a></li>`;
    });
    html += '</ul>';
    toc.innerHTML = html;
  }

  function buildFooterMarkup() {
    return `
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-10 pb-10">
        <div>
          <div class="font-mono text-[11px] font-bold uppercase tracking-widest text-[var(--ink)] mb-4">Kora Language</div>
          <p class="text-[13.5px] leading-relaxed text-[var(--ink-secondary)] mb-4">
            Compiled, statically typed backend language and Clean Architecture platform powered by safe Rust and LLVM. Zero GC pauses, single-null discipline, 33 workspace crates.
          </p>
          <a href="${GITHUB_REPO}" target="_blank" rel="noopener" class="inline-block">
            <img src="https://komarev.com/ghpvc/?username=Hwai-technology-kora-framework&label=Repository+Views&color=0047ff&style=flat-square" alt="Repository Views" class="h-5">
          </a>
        </div>
        <div>
          <div class="font-mono text-[11px] font-bold uppercase tracking-widest text-[var(--ink)] mb-4">Documentation</div>
          <ul class="space-y-2.5 list-none p-0 m-0 text-[13.5px]">
            <li><a href="${resolveHref('pages/installation.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Installation Guide</a></li>
            <li><a href="${resolveHref('pages/language-fundamentals.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Language Fundamentals</a></li>
            <li><a href="${resolveHref('pages/data-structures.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Native Data Structures</a></li>
            <li><a href="${resolveHref('pages/database-orm.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Multi-Engine ORM</a></li>
          </ul>
        </div>
        <div>
          <div class="font-mono text-[11px] font-bold uppercase tracking-widest text-[var(--ink)] mb-4">Engineering</div>
          <ul class="space-y-2.5 list-none p-0 m-0 text-[13.5px]">
            <li><a href="${resolveHref('pages/compiler-internals.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">8-Stage Compiler Pipeline</a></li>
            <li><a href="${resolveHref('pages/crates-reference.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">33 Workspace Crates</a></li>
            <li><a href="${resolveHref('pages/cli-tooling.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">CLI &amp; Package Manager</a></li>
            <li><a href="${resolveHref('pages/vscode-extension.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">VS Code &amp; IDE Extension</a></li>
            <li><a href="${resolveHref('pages/examples-catalog.html')}" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">104 Production Examples</a></li>
          </ul>
        </div>
        <div>
          <div class="font-mono text-[11px] font-bold uppercase tracking-widest text-[var(--ink)] mb-4">Official Endpoints</div>
          <ul class="space-y-2.5 list-none p-0 m-0 text-[13.5px]">
            <li><a href="${OFFICIAL_SITE}" target="_blank" rel="noopener" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">www.kora-lang.org</a></li>
            <li><a href="${GITHUB_REPO}" target="_blank" rel="noopener" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Kora-lang/kora-framework</a></li>
            <li><a href="${GITHUB_REPO}/releases" target="_blank" rel="noopener" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Releases &amp; AppImage</a></li>
            <li><a href="${GITHUB_REPO}/issues" target="_blank" rel="noopener" class="text-[var(--ink-secondary)] hover:text-[var(--ink)]">Issues &amp; RFCs</a></li>
          </ul>
        </div>
      </div>
      <div class="flex flex-wrap items-center justify-between gap-4 pt-6 border-t border-[var(--border)] font-mono text-[12px] text-[var(--ink-muted)]">
        <span>Kora-lang Organization &mdash; AGPL-3.0 License</span>
        <span>Portal: <a href="${OFFICIAL_SITE}" target="_blank" rel="noopener">kora-lang.org</a> &middot; Source: <a href="${GITHUB_REPO}" target="_blank" rel="noopener">Kora-lang/kora-framework</a></span>
      </div>
    `;
  }

  function renderDocChrome() {
    const landingFooter = document.getElementById('kora-landing-footer');
    if (landingFooter) {
      landingFooter.innerHTML = `<div class="w-full px-6 sm:px-10 lg:px-14 py-14">${buildFooterMarkup()}</div>`;
      return;
    }

    const main = document.querySelector('.main-content, .content-area');
    if (!main) return;
    main.classList.add('doc-prose');

    const currentFile = getCurrentPageFile();
    const idx = FLAT_PAGES.findIndex(p => p.file === currentFile);
    const current = idx >= 0 ? FLAT_PAGES[idx] : FLAT_PAGES[0];
    const targetParent = main.querySelector('.content-inner') || main;

    if (currentFile !== 'index.html' && !targetParent.querySelector('.breadcrumbs')) {
      const crumbs = document.createElement('nav');
      crumbs.className = 'breadcrumbs';
      crumbs.setAttribute('aria-label', 'Breadcrumb');
      crumbs.innerHTML = `
        <a href="${resolveHref('index.html')}">KORA</a>
        <span>/</span>
        <span>${current.group.toUpperCase()}</span>
        <span>/</span>
        <span class="text-[var(--ink)] font-semibold">${current.title}</span>
      `;
      targetParent.insertBefore(crumbs, targetParent.firstChild);
    }

    if (!targetParent.querySelector('.page-pagination')) {
      const prev = idx > 0 ? FLAT_PAGES[idx - 1] : null;
      const next = idx >= 0 && idx < FLAT_PAGES.length - 1 ? FLAT_PAGES[idx + 1] : null;
      const pag = document.createElement('nav');
      pag.className = 'page-pagination';
      pag.setAttribute('aria-label', 'Chapter Navigation');

      const prevHtml = prev
        ? `<a href="${resolveHref(prev.file)}" class="pagination-card prev"><span class="pagination-label">Previous</span><span class="pagination-title">${prev.title}</span></a>`
        : `<div class="bg-[var(--bg)]"></div>`;
      const nextHtml = next
        ? `<a href="${resolveHref(next.file)}" class="pagination-card next"><span class="pagination-label">Next</span><span class="pagination-title">${next.title}</span></a>`
        : `<div class="bg-[var(--bg)]"></div>`;

      pag.innerHTML = prevHtml + nextHtml;
      targetParent.appendChild(pag);
    }

    if (!targetParent.querySelector('.site-footer')) {
      const footer = document.createElement('footer');
      footer.className = 'site-footer';
      footer.innerHTML = buildFooterMarkup();
      targetParent.appendChild(footer);
    }
  }

  function renderSearchDialog() {
    if (document.getElementById('search-modal')) return;
    const dialog = document.createElement('dialog');
    dialog.id = 'search-modal';
    dialog.className = 'search-dialog';
    dialog.setAttribute('closedby', 'any');
    dialog.setAttribute('aria-labelledby', 'search-dialog-title');
    dialog.innerHTML = `
      <h1 id="search-dialog-title" class="sr-only">Search Kora Documentation</h1>
      <div class="flex items-center gap-3 px-4 py-3 border-b border-[var(--border)] bg-[var(--bg-subtle)]">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="text-[var(--ink-muted)] shrink-0">
          <circle cx="11" cy="11" r="8"></circle>
          <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
        </svg>
        <input type="search" id="search-input" autofocus autocomplete="off"
          placeholder="Search 162 sections, crates, extension, CLI, E5001, LRUCache, or 104 examples..."
          class="flex-1 bg-transparent border-0 text-[14px] font-mono text-[var(--ink)] outline-none placeholder:text-[var(--ink-muted)]">
        <form method="dialog">
          <button type="submit" class="px-2 py-0.5 text-[11px] font-mono border border-[var(--border-strong)] bg-[var(--bg)] text-[var(--ink-secondary)] hover:text-[var(--ink)] rounded-[2px] cursor-pointer">ESC</button>
        </form>
      </div>
      <div id="search-results" class="search-results"></div>
      <div class="flex items-center justify-between px-4 py-2 border-t border-[var(--border)] bg-[var(--bg-subtle)] font-mono text-[11px] text-[var(--ink-muted)]">
        <span>21 Chapters &middot; 162 Indexed Sections</span>
        <span>Kora-lang/kora-framework</span>
      </div>
    `;
    document.body.appendChild(dialog);
  }

  function renderProgressBar() {
    if (document.querySelector('.reading-progress')) return;
    const bar = document.createElement('div');
    bar.className = 'reading-progress';
    bar.id = 'reading-progress';
    bar.setAttribute('aria-hidden', 'true');
    document.body.insertBefore(bar, document.body.firstChild);
  }

  function initShell() {
    renderProgressBar();
    renderHeader();
    renderSidebar();
    renderTOC();
    renderDocChrome();
    renderSearchDialog();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initShell);
  } else {
    initShell();
  }
})();
