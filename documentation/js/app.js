/**
 * Kora Official Portal — Core Interactive Behaviors
 * Follows Modern Web Guidance: <meta name="color-scheme"> sync, accessible tabs,
 * native scroll-timeline with transform fallback, and TOC scrollspy.
 */

document.addEventListener('DOMContentLoaded', () => {
  // 1. Two-State Color Scheme Toggle synced with data-theme, style.colorScheme & <meta name="color-scheme">
  const metaColorScheme = document.querySelector('meta[name="color-scheme"]') || (() => {
    const m = document.createElement('meta');
    m.name = 'color-scheme';
    m.content = 'light dark';
    document.head.appendChild(m);
    return m;
  })();

  const mqlDark = window.matchMedia('(prefers-color-scheme: dark)');
  let memoryScheme = null;

  function getStoredScheme() {
    try {
      const val = localStorage.getItem('color-scheme');
      if (val === 'dark' || val === 'light') return val;
    } catch {}
    return memoryScheme;
  }

  function getRenderedScheme() {
    const stored = getStoredScheme();
    if (stored === 'dark' || stored === 'light') return stored;
    return mqlDark.matches ? 'dark' : 'light';
  }

  function syncThemeUI() {
    const stored = getStoredScheme();
    const rendered = getRenderedScheme();
    metaColorScheme.content = (stored === 'dark' || stored === 'light') ? stored : 'light dark';
    document.documentElement.setAttribute('data-theme', rendered);
    document.documentElement.style.colorScheme = rendered;

    const btn = document.getElementById('theme-toggle');
    if (!btn) return;
    btn.setAttribute('aria-pressed', rendered === 'dark' ? 'true' : 'false');
    btn.setAttribute('aria-label', rendered === 'dark' ? 'Switch to light theme' : 'Switch to dark theme');
    btn.setAttribute('title', rendered === 'dark' ? 'Switch to Light Mode' : 'Switch to Dark Mode');
    btn.innerHTML = rendered === 'dark'
      ? '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="5"></circle><line x1="12" y1="1" x2="12" y2="3"></line><line x1="12" y1="21" x2="12" y2="23"></line><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line><line x1="1" y1="12" x2="3" y2="12"></line><line x1="21" y1="12" x2="23" y2="12"></line><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line></svg>'
      : '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path></svg>';
  }

  function toggleTheme() {
    const rendered = getRenderedScheme();
    const target = rendered === 'dark' ? 'light' : 'dark';
    memoryScheme = target;
    try {
      localStorage.setItem('color-scheme', target);
    } catch {}
    syncThemeUI();
  }

  syncThemeUI();

  // Event delegation guarantees clicks work even if header re-renders
  document.addEventListener('click', (e) => {
    const btn = e.target && e.target.closest ? e.target.closest('#theme-toggle') : null;
    if (btn) {
      e.preventDefault();
      toggleTheme();
    }
  });

  window.addEventListener('storage', (e) => {
    if (e.key === 'color-scheme') {
      memoryScheme = (e.newValue === 'dark' || e.newValue === 'light') ? e.newValue : null;
      syncThemeUI();
    }
  });

  mqlDark.addEventListener('change', () => {
    if (!getStoredScheme()) syncThemeUI();
  });

  // 2. Mobile Sidebar Drawer
  const sidebarToggle = document.getElementById('sidebar-toggle');
  const sidebar = document.querySelector('.sidebar');
  let overlay = document.querySelector('.sidebar-overlay');

  if (!overlay && sidebar) {
    overlay = document.createElement('div');
    overlay.className = 'sidebar-overlay';
    document.body.appendChild(overlay);
  }

  function closeSidebar() {
    if (sidebar) sidebar.classList.remove('open');
    if (overlay) overlay.classList.remove('active');
  }

  if (sidebarToggle) {
    sidebarToggle.addEventListener('click', (e) => {
      e.stopPropagation();
      if (sidebar && sidebar.classList.contains('open')) {
        closeSidebar();
      } else {
        if (sidebar) sidebar.classList.add('open');
        if (overlay) overlay.classList.add('active');
      }
    });
  }

  if (overlay) overlay.addEventListener('click', closeSidebar);
  document.querySelectorAll('.nav-link').forEach(link => {
    link.addEventListener('click', () => {
      if (window.innerWidth <= 768) closeSidebar();
    });
  });

  // 3. Accessible Tabs (role="tablist", aria-selected, Arrow key support)
  document.querySelectorAll('.tabs-container').forEach(container => {
    const header = container.querySelector('.tabs-header');
    if (header) header.setAttribute('role', 'tablist');

    const buttons = Array.from(container.querySelectorAll('.tab-btn'));
    const panels = Array.from(container.querySelectorAll('.tab-panel'));

    function activateTab(btn) {
      const target = btn.getAttribute('data-tab');
      buttons.forEach(b => {
        const selected = b === btn;
        b.setAttribute('role', 'tab');
        b.setAttribute('aria-selected', selected ? 'true' : 'false');
        b.setAttribute('tabindex', selected ? '0' : '-1');
        b.classList.toggle('active', selected);
      });
      panels.forEach(p => {
        const show = p.getAttribute('data-panel') === target;
        p.setAttribute('role', 'tabpanel');
        p.classList.toggle('active', show);
      });
    }

    const initial = buttons.find(b => b.classList.contains('active')) || buttons[0];
    if (initial) activateTab(initial);

    buttons.forEach((btn, i) => {
      btn.addEventListener('click', () => activateTab(btn));
      btn.addEventListener('keydown', (e) => {
        let nextIdx = null;
        if (e.key === 'ArrowRight') nextIdx = (i + 1) % buttons.length;
        else if (e.key === 'ArrowLeft') nextIdx = (i - 1 + buttons.length) % buttons.length;
        else if (e.key === 'Home') nextIdx = 0;
        else if (e.key === 'End') nextIdx = buttons.length - 1;
        if (nextIdx !== null) {
          e.preventDefault();
          buttons[nextIdx].focus();
          activateTab(buttons[nextIdx]);
        }
      });
    });
  });

  // 4. TOC Scroll Spy
  const headings = document.querySelectorAll('.main-content h2[id], .content-area h2[id]');
  const tocLinks = document.querySelectorAll('.toc-link');
  if (headings.length > 0 && tocLinks.length > 0) {
    const observer = new IntersectionObserver((entries) => {
      entries.forEach(entry => {
        if (entry.isIntersecting) {
          const id = entry.target.getAttribute('id');
          if (id) {
            tocLinks.forEach(link => {
              link.classList.toggle('active', link.getAttribute('href') === `#${id}`);
            });
          }
        }
      });
    }, { rootMargin: '-76px 0px -75% 0px' });

    headings.forEach(h => observer.observe(h));
  }

  // 5. Scroll Progress Bar JS Fallback (only when CSS scroll-driven animations unsupported)
  const progressBar = document.getElementById('reading-progress');
  if (progressBar && !CSS.supports('animation-timeline', 'scroll()')) {
    window.addEventListener('scroll', () => {
      const scrollable = document.documentElement.scrollHeight - window.innerHeight;
      const ratio = scrollable > 0 ? Math.min(1, Math.max(0, window.scrollY / scrollable)) : 0;
      progressBar.style.transform = `scaleX(${ratio})`;
    }, { passive: true });
  }

  // 6. Automatic OS & Platform Detection + Direct Release Downloads (Strict CSP)
  const RELEASES_BASE = 'https://github.com/Kora-lang/kora-framework/releases/latest/download';
  const RAW_BASE = 'https://raw.githubusercontent.com/Kora-lang/kora-framework/main';

  const PLATFORM_CATALOG = {
    linux: {
      id: 'linux',
      label: 'Linux',
      archLabel: 'x86_64',
      shellLang: 'bash',
      tabKey: 'os-unix',
      installCmd: `curl -fsSL ${RAW_BASE}/install.sh | bash\nkora doctor`,
      primary: {
        label: 'Download Linux .tar.gz (x86_64)',
        href: `${RELEASES_BASE}/kora-latest-linux-x86_64.tar.gz`
      },
      secondary: [
        { label: 'Portable AppImage', href: `${RELEASES_BASE}/kora-latest-linux-x86_64.AppImage` },
        { label: 'IDE Extension (.vsix)', href: `${RELEASES_BASE}/kora-vscode-latest.vsix` }
      ],
      note: 'Installs ~/.local/bin/kora, Bash/Zsh/Fish completions, FreeDesktop MIME rules, and VS Code / Antigravity extension.'
    },
    macos: {
      id: 'macos',
      label: 'macOS',
      archLabel: 'Apple Silicon & Intel',
      shellLang: 'bash',
      tabKey: 'os-unix',
      installCmd: `curl -fsSL ${RAW_BASE}/install.sh | bash\nkora doctor`,
      primary: {
        label: 'Download macOS Apple Silicon (arm64)',
        href: `${RELEASES_BASE}/kora-latest-darwin-arm64.tar.gz`
      },
      secondary: [
        { label: 'macOS Intel (x86_64)', href: `${RELEASES_BASE}/kora-latest-darwin-x86_64.tar.gz` },
        { label: 'IDE Extension (.vsix)', href: `${RELEASES_BASE}/kora-vscode-latest.vsix` }
      ],
      note: 'Detects arm64 / x86_64 automatically, removes quarantine flag, configures Zsh/Bash PATH, and installs IDE extension.'
    },
    windows: {
      id: 'windows',
      label: 'Windows',
      archLabel: 'x86_64 / ARM64',
      shellLang: 'powershell',
      tabKey: 'os-win',
      installCmd: `irm ${RAW_BASE}/install.ps1 | iex\nkora doctor`,
      primary: {
        label: 'Download Windows .zip (x64)',
        href: `${RELEASES_BASE}/kora-latest-windows-x86_64.zip`
      },
      secondary: [
        { label: 'Standalone kora.exe', href: `${RELEASES_BASE}/kora.exe` },
        { label: 'IDE Extension (.vsix)', href: `${RELEASES_BASE}/kora-vscode-latest.vsix` }
      ],
      note: 'Installs %USERPROFILE%\\.kora\\bin\\kora.exe, updates User PATH, registers .kora/.kr, and syncs IDE extension.'
    }
  };

  function detectVisitorPlatform() {
    const uaDataPlatform = (navigator.userAgentData && navigator.userAgentData.platform) ? navigator.userAgentData.platform : '';
    const rawPlatform = `${uaDataPlatform} ${navigator.platform || ''} ${navigator.userAgent || ''}`.toLowerCase();
    if (rawPlatform.includes('win')) return 'windows';
    if (rawPlatform.includes('mac') || rawPlatform.includes('darwin')) return 'macos';
    return 'linux';
  }

  const detectedOs = detectVisitorPlatform();

  // Auto-select matching OS tab in any marked tab container
  document.querySelectorAll('[data-auto-os-tabs]').forEach((container) => {
    const targetTab = PLATFORM_CATALOG[detectedOs].tabKey;
    const matchBtn = container.querySelector(`.tab-btn[data-tab="${targetTab}"]`);
    if (matchBtn) matchBtn.click();
  });

  function renderOsInstaller(root, selectedId) {
    const mode = root.getAttribute('data-kora-os-installer') || 'full';
    const info = PLATFORM_CATALOG[selectedId] || PLATFORM_CATALOG.linux;
    const isDetected = selectedId === detectedOs;

    root.textContent = '';

    const card = document.createElement('div');
    card.className = 'border border-[var(--border-strong)] bg-[var(--bg)] p-5 rounded-[2px]';

    // Top row: Detected badge + OS switcher buttons
    const topRow = document.createElement('div');
    topRow.className = 'flex flex-wrap items-center justify-between gap-3 mb-4';

    const statusWrap = document.createElement('div');
    statusWrap.className = 'flex flex-wrap items-center gap-2';

    const dot = document.createElement('span');
    dot.className = 'inline-block w-2 h-2 bg-[var(--accent)]';
    statusWrap.appendChild(dot);

    const statusLabel = document.createElement('span');
    statusLabel.className = 'font-mono text-[11px] font-bold uppercase tracking-wider text-[var(--ink)]';
    statusLabel.textContent = isDetected
      ? `Detected System: ${info.label} (${info.archLabel})`
      : `Selected System: ${info.label} (${info.archLabel})`;
    statusWrap.appendChild(statusLabel);

    const switcher = document.createElement('div');
    switcher.className = 'inline-flex border border-[var(--border)] bg-[var(--bg-subtle)] rounded-[2px]';
    switcher.setAttribute('role', 'group');
    switcher.setAttribute('aria-label', 'Choose operating system');

    ['linux', 'macos', 'windows'].forEach((osKey) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      const active = osKey === selectedId;
      btn.className = active
        ? 'px-3 py-1 font-mono text-[11px] font-semibold bg-[var(--accent)] text-white cursor-pointer border-0'
        : 'px-3 py-1 font-mono text-[11px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink)] bg-transparent cursor-pointer border-0';
      btn.textContent = PLATFORM_CATALOG[osKey].label;
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
      btn.addEventListener('click', () => renderOsInstaller(root, osKey));
      switcher.appendChild(btn);
    });

    topRow.appendChild(statusWrap);
    topRow.appendChild(switcher);
    card.appendChild(topRow);

    // Optional command block (shown in full mode)
    if (mode === 'full') {
      const codeBlock = document.createElement('div');
      codeBlock.className = 'code-block';
      codeBlock.style.margin = '0 0 1rem 0';

      const codeHeader = document.createElement('div');
      codeHeader.className = 'code-header';

      const headerLeft = document.createElement('div');
      headerLeft.className = 'code-header-left';
      const langSpan = document.createElement('span');
      langSpan.className = 'code-lang';
      langSpan.textContent = info.shellLang;
      const fnSpan = document.createElement('span');
      fnSpan.className = 'code-filename';
      fnSpan.textContent = `Recommended for ${info.label}`;
      headerLeft.appendChild(langSpan);
      headerLeft.appendChild(fnSpan);

      const copyBtn = document.createElement('button');
      copyBtn.type = 'button';
      copyBtn.className = 'copy-btn';
      copyBtn.textContent = 'Copy';

      codeHeader.appendChild(headerLeft);
      codeHeader.appendChild(copyBtn);

      const pre = document.createElement('pre');
      const code = document.createElement('code');
      code.textContent = info.installCmd;
      pre.appendChild(code);

      codeBlock.appendChild(codeHeader);
      codeBlock.appendChild(pre);
      card.appendChild(codeBlock);
    }

    // Direct Download Links Row
    const actionsRow = document.createElement('div');
    actionsRow.className = 'flex flex-wrap items-center gap-2.5';

    const primaryLink = document.createElement('a');
    primaryLink.href = info.primary.href;
    primaryLink.className = 'inline-flex items-center gap-2 h-9 px-4 bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white hover:no-underline font-mono text-[12px] font-semibold rounded-[2px]';
    primaryLink.textContent = info.primary.label;
    actionsRow.appendChild(primaryLink);

    info.secondary.forEach((item) => {
      const secLink = document.createElement('a');
      secLink.href = item.href;
      secLink.className = 'inline-flex items-center gap-2 h-9 px-3.5 border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--ink)] hover:border-[var(--accent)] hover:no-underline font-mono text-[12px] font-medium rounded-[2px]';
      secLink.textContent = item.label;
      actionsRow.appendChild(secLink);
    });

    card.appendChild(actionsRow);

    const noteEl = document.createElement('p');
    noteEl.className = 'font-mono text-[11.5px] text-[var(--ink-muted)] mt-3 mb-0';
    noteEl.textContent = info.note;
    card.appendChild(noteEl);

    root.appendChild(card);
  }

  document.querySelectorAll('[data-kora-os-installer]').forEach((root) => {
    renderOsInstaller(root, detectedOs);
  });
});
