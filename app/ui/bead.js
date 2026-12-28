/* ---------- Window buttons on Windows ---------- */
// Minimize, maximize and close are always visible, in the same droplet style and size as the buttons beside them
let beadUp = () => {}; // Refresh when the theme or language changes
if (WIN) {
  const row = $('.wins'), max = $('[data-win=max]', row), root = document.documentElement; let zoom1 = (PRE.zoom || 100) / 100, big = false;
  // An invisible window covers the maximize button so Windows can offer snap layouts. That window tells us about hovers and clicks.
  const at = () => [82 * zoom1, 48 * zoom1, 72 * zoom1], name = () => max.setAttribute('aria-label', big ? tr('Restore##window') : tr('Maximize'));
  const grown = on => { if (on === big && max.querySelector('svg')) return; big = on; name(); root.classList.toggle('big', on); $('use', max).setAttribute('href', on ? '#rs' : '#mx'); DROPS.redo(max); };
  const told = m => { if (m === 'big' || m === 'small') return grown(m === 'big'); if (m === 'down' || m === 'up') return DROPS.push(max, m === 'down'); const on = m !== 'out'; DROPS.dye(max, on); max.classList.toggle('on', on); };
  call('cover', { at: at(), tell: heard(told) }).then(grown).catch(console.error); cover1 = by => { zoom1 = by; call('spot', { at: at() }).catch(console.error); };
  row.addEventListener('mousedown', e => e.preventDefault()); // Leave the focus where it was
  row.addEventListener('click', e => { const t = e.target.closest('[data-win]'); if (t) call('chrome', { act: t.dataset.win }).catch(console.error); });
  const look = () => row.classList.toggle('away', !document.hasFocus()); addEventListener('focus', look); addEventListener('blur', () => setTimeout(look)); look(); beadUp = name;
}
