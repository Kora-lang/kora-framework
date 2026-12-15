/**
 * Kora Documentation Portal — Live GitHub Repository Telemetry
 * Connects live to https://github.com/Kora-lang/kora-framework
 */

(function () {
  const REPO_OWNER = 'Kora-lang';
  const REPO_NAME = 'kora-framework';
  const REPO_API = `https://api.github.com/repos/${REPO_OWNER}/${REPO_NAME}`;
  const RELEASES_API = `https://api.github.com/repos/${REPO_OWNER}/${REPO_NAME}/releases/latest`;
  const CACHE_KEY = 'kora_gh_telemetry_v1';
  const CACHE_TTL_MS = 10 * 60 * 1000; // 10 minutes

  function formatNumber(n) {
    if (typeof n !== 'number' || Number.isNaN(n)) return '--';
    if (n >= 1000000) return (n / 1000000).toFixed(1) + 'M';
    if (n >= 1000) return (n / 1000).toFixed(1) + 'k';
    return String(n);
  }

  function formatDate(iso) {
    if (!iso) return 'Active';
    try {
      const d = new Date(iso);
      return d.toLocaleDateString('en-US', { year: 'numeric', month: 'short', day: 'numeric' });
    } catch {
      return 'Active';
    }
  }

  function applyStats(data) {
    const set = (selector, value) => {
      document.querySelectorAll(selector).forEach(el => {
        el.textContent = value;
      });
    };

    if (data.stars !== undefined) {
      set('[data-gh="stars"]', formatNumber(data.stars));
    }
    if (data.forks !== undefined) {
      set('[data-gh="forks"]', formatNumber(data.forks));
    }
    if (data.watchers !== undefined) {
      set('[data-gh="watchers"]', formatNumber(data.watchers));
    }
    if (data.openIssues !== undefined) {
      set('[data-gh="issues"]', formatNumber(data.openIssues));
    }
    if (data.latestRelease) {
      set('[data-gh="release"]', data.latestRelease);
    }
    if (data.pushedAt) {
      set('[data-gh="updated"]', formatDate(data.pushedAt));
    }
    if (data.license) {
      set('[data-gh="license"]', data.license);
    }
  }

  async function loadGitHubStats() {
    // Check sessionStorage cache first
    try {
      const raw = sessionStorage.getItem(CACHE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (parsed && parsed.ts && (Date.now() - parsed.ts) < CACHE_TTL_MS) {
          applyStats(parsed.data);
          return;
        }
      }
    } catch {
      // Ignore storage errors
    }

    try {
      const [repoRes, relRes] = await Promise.all([
        fetch(REPO_API, { headers: { Accept: 'application/vnd.github+json' } }),
        fetch(RELEASES_API, { headers: { Accept: 'application/vnd.github+json' } }).catch(() => null)
      ]);

      const stats = {
        stars: 0,
        forks: 0,
        watchers: 0,
        openIssues: 0,
        latestRelease: 'v0.15.0',
        pushedAt: '',
        license: 'AGPL-3.0'
      };

      if (repoRes && repoRes.ok) {
        const repoJson = await repoRes.json();
        stats.stars = repoJson.stargazers_count ?? 0;
        stats.forks = repoJson.forks_count ?? 0;
        stats.watchers = repoJson.subscribers_count ?? repoJson.watchers_count ?? 0;
        stats.openIssues = repoJson.open_issues_count ?? 0;
        stats.pushedAt = repoJson.pushed_at || '';
        if (repoJson.license && repoJson.license.spdx_id) {
          stats.license = repoJson.license.spdx_id;
        }
      }

      if (relRes && relRes.ok) {
        const relJson = await relRes.json();
        if (relJson && relJson.tag_name) {
          stats.latestRelease = relJson.tag_name;
        }
      }

      try {
        sessionStorage.setItem(CACHE_KEY, JSON.stringify({ ts: Date.now(), data: stats }));
      } catch {
        // Ignore storage quota errors
      }

      applyStats(stats);
    } catch {
      // Graceful fallback when offline or rate limited
      applyStats({
        latestRelease: 'v0.15.0',
        license: 'AGPL-3.0'
      });
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', loadGitHubStats);
  } else {
    loadGitHubStats();
  }
})();
