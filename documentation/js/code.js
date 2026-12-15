/**
 * Kora Documentation Portal — Code Copy Interactivity (Zero Emojis)
 */

document.addEventListener('DOMContentLoaded', () => {
  const copyIcon = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg>';
  const checkIcon = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polyline points="20 6 9 17 4 12"></polyline></svg>';

  document.querySelectorAll('.code-block').forEach(block => {
    const copyBtn = block.querySelector('.copy-btn');
    const codeEl = block.querySelector('pre code');
    if (!copyBtn || !codeEl) return;

    copyBtn.innerHTML = `${copyIcon}<span>Copy</span>`;
    copyBtn.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(codeEl.innerText);
        copyBtn.innerHTML = `${checkIcon}<span>Copied</span>`;
        copyBtn.style.color = 'var(--accent-bright)';
        copyBtn.style.borderColor = 'var(--accent)';
        setTimeout(() => {
          copyBtn.innerHTML = `${copyIcon}<span>Copy</span>`;
          copyBtn.style.color = '';
          copyBtn.style.borderColor = '';
        }, 1800);
      } catch {
        // Clipboard fallback
        const ta = document.createElement('textarea');
        ta.value = codeEl.innerText;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        document.body.removeChild(ta);
      }
    });
  });
});
