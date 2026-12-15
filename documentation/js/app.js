/**
 * Kora Official Portal — Core Interactive Behaviors
 * Follows Modern Web Guidance: <meta name="color-scheme"> sync, accessible tabs,
 * native scroll-timeline with transform fallback, and TOC scrollspy.
 */

document.addEventListener('DOMContentLoaded', () => {
  // 1. Two-State Color Scheme Toggle synced with <meta name="color-scheme">
  const metaColorScheme = document.querySelector('meta[name="color-scheme"]') || (() => {
    const m = document.createElement('meta');
    m.name = 'color-scheme';
    m.content = 'light dark';
    document.head.appendChild(m);
    return m;
  })();

  const mqlDark = window.matchMedia('(prefers-color-scheme: dark)');

  function getStoredScheme() {
    try {
      return localStorage.getItem('color-scheme');
    } catch {
      return null;
    }
  }

  function getRenderedScheme() {
    const stored = getStoredScheme();
    if (stored === 'dark' || stored === 'light') return stored;
    return mqlDark.matches ? 'dark' : 'light';
  }

  function syncThemeUI() {
    const stored = getStoredScheme();
    metaColorScheme.content = (stored === 'dark' || stored === 'light') ? stored : 'light dark';
    const rendered = getRenderedScheme();
    const btn = document.getElementById('theme-toggle');
    if (!btn) return;
    btn.setAttribute('aria-label', rendered === 'dark' ? 'Switch to light theme' : 'Switch to dark theme');
    btn.innerHTML = rendered === 'dark'
      ? '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="5"></circle><line x1="12" y1="1" x2="12" y2="3"></line><line x1="12" y1="21" x2="12" y2="23"></line><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line><line x1="1" y1="12" x2="3" y2="12"></line><line x1="21" y1="12" x2="23" y2="12"></line><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line></svg>'
      : '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path></svg>';
  }

  syncThemeUI();

  const themeToggle = document.getElementById('theme-toggle');
  if (themeToggle) {
    themeToggle.addEventListener('click', () => {
      const rendered = getRenderedScheme();
      const target = rendered === 'dark' ? 'light' : 'dark';
      const systemPref = mqlDark.matches ? 'dark' : 'light';
      try {
        if (target === systemPref) {
          localStorage.removeItem('color-scheme');
        } else {
          localStorage.setItem('color-scheme', target);
        }
      } catch {
        // Apply in-memory even if storage is blocked
        metaColorScheme.content = target;
      }
      syncThemeUI();
    });
  }

  window.addEventListener('storage', (e) => {
    if (e.key === 'color-scheme') syncThemeUI();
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
});
