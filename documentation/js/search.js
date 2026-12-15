/**
 * Kora Official Portal — Native <dialog> Full-Portal Instant Search (162 Sections)
 * Implements Modern Web Guidance modal <dialog> + closedby="any" light-dismiss fallback.
 */

document.addEventListener('DOMContentLoaded', () => {
  const trigger = document.getElementById('search-trigger');
  const dialog = document.getElementById('search-modal');
  const input = document.getElementById('search-input');
  const resultsContainer = document.getElementById('search-results');

  if (!dialog || !input || !resultsContainer) return;

  function getIndex() {
    return Array.isArray(window.KORA_SEARCH_INDEX) ? window.KORA_SEARCH_INDEX : [];
  }

  function escapeHtml(str) {
    return String(str || '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function resolveUrl(url) {
    const inPages = window.location.pathname.includes('/pages/');
    if (inPages) {
      if (url.startsWith('index.html')) return '../' + url;
      if (url.startsWith('pages/')) return url.replace(/^pages\//, '');
    }
    return url;
  }

  function openSearch() {
    if (!dialog.open) {
      dialog.showModal();
    }
    input.value = '';
    renderResults('');
    input.focus();
  }

  if (trigger) trigger.addEventListener('click', openSearch);

  window.addEventListener('keydown', (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (dialog.open) {
        dialog.close();
      } else {
        openSearch();
      }
    }
  });

  // Fallback for browsers without native <dialog closedby="any">
  if (!('closedBy' in HTMLDialogElement.prototype)) {
    const outside = (e) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    let pressedOutside = false;
    dialog.addEventListener('pointerdown', (e) => { pressedOutside = outside(e); });
    dialog.addEventListener('pointerup', (e) => { if (pressedOutside && outside(e)) dialog.close(); });
  }

  input.addEventListener('input', (e) => {
    renderResults(e.target.value.trim().toLowerCase());
  });

  function renderResults(query) {
    const index = getIndex();
    const terms = query ? query.split(/\s+/).filter(Boolean) : [];
    const filtered = terms.length === 0
      ? index.slice(0, 20)
      : index.filter(item => {
          const hay = `${item.sec || ''} ${item.title} ${item.category} ${item.snippet}`.toLowerCase();
          return terms.every(t => hay.includes(t));
        }).slice(0, 32);

    if (filtered.length === 0) {
      resultsContainer.innerHTML = '<div class="p-6 text-center font-mono text-[12px] text-[var(--ink-muted)]">No matching section found. Try <code>install</code>, <code>model</code>, <code>E5001</code>, <code>LRUCache</code>, or <code>kora-orm</code>.</div>';
      return;
    }

    resultsContainer.innerHTML = filtered.map(item => `
      <a href="${escapeHtml(resolveUrl(item.url))}" class="search-result-item">
        <div class="flex items-center justify-between gap-2">
          <span class="text-[13px] font-semibold text-[var(--ink)]">
            ${item.sec ? `<span class="font-mono text-[11px] text-[var(--accent-bright)] mr-2">${escapeHtml(item.sec)}</span>` : ''}${escapeHtml(item.title)}
          </span>
          <span class="badge">${escapeHtml(item.category)}</span>
        </div>
        <div class="text-[12px] text-[var(--ink-muted)] mt-1 line-clamp-1">${escapeHtml(item.snippet)}</div>
      </a>
    `).join('');

    resultsContainer.querySelectorAll('a').forEach(a => {
      a.addEventListener('click', () => dialog.close());
    });
  }
});
