/* Synchronous pre-paint theme initializer (strict CSP script-src 'self' compliant) */
(function () {
  try {
    var s = localStorage.getItem('color-scheme') || localStorage.getItem('kora-docs-theme');
    if (s === 'dark' || s === 'light') {
      document.documentElement.setAttribute('data-theme', s);
      document.documentElement.style.colorScheme = s;
      var m = document.querySelector('meta[name="color-scheme"]');
      if (m) m.content = s;
    }
  } catch (e) {}
})();
