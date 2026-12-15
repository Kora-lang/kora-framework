/**
 * Kora Official Portal — Examples Catalog Interactive Filter (strict CSP compliant)
 */
document.addEventListener('DOMContentLoaded', () => {
  const input = document.getElementById('example-filter-input');
  const pills = document.querySelectorAll('#example-domain-pills .filter-pill');
  const sections = document.querySelectorAll('.domain-block');
  const status = document.getElementById('example-count-status');

  if (!sections.length) return;

  const totalCards = document.querySelectorAll('.example-card').length;
  let activeDomain = 'all';

  function applyFilters() {
    const q = (input ? input.value.trim().toLowerCase() : '');
    let visibleTotal = 0;
    sections.forEach(sec => {
      const dom = sec.getAttribute('data-domain-section');
      let secVisible = 0;
      sec.querySelectorAll('.example-card').forEach(card => {
        const matchDomain = (activeDomain === 'all' || dom === activeDomain);
        const hay = card.getAttribute('data-search') || '';
        const matchText = !q || hay.includes(q);
        const show = matchDomain && matchText;
        card.style.display = show ? 'flex' : 'none';
        if (show) {
          secVisible++;
          visibleTotal++;
        }
      });
      sec.style.display = secVisible > 0 ? 'block' : 'none';
    });
    if (status) {
      status.textContent = 'Showing ' + visibleTotal + ' of ' + totalCards + ' reference projects.';
    }
  }

  if (input) input.addEventListener('input', applyFilters);
  pills.forEach(pill => {
    pill.addEventListener('click', () => {
      activeDomain = pill.getAttribute('data-domain') || 'all';
      pills.forEach(p => p.classList.toggle('active', p === pill));
      applyFilters();
    });
  });
});
