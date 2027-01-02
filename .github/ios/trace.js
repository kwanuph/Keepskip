// Only in the app for the simulators: ios.yml adds this to the page. It writes down what reaches the page around each tap, so a tap that gets lost can be explained. The notes are kept with the settings, one for each start of the app.
(() => {
  const L = [], key = 'trace.' + Date.now(), t0 = performance.now(); let T = 0, was = t0;
  const name = e => (e === document ? 'page' : e?.closest?.('button')?.dataset.do || e?.id || e?.className || e?.nodeName || 'none') + '';
  const save = () => window.__TAURI_INTERNALS__.invoke('save', { change: { add: [], drop: [], items: [], set: { [key]: L.join('\n') } } }).catch(e => console.error(e));
  const note = (...x) => { L.push(Math.round(performance.now() - t0) + ' ' + x.join(' ')); if (L.length > 60) L.shift(); }, soon = ms => { clearTimeout(T); T = setTimeout(save, ms); };
  for (const k of ['pointerdown', 'pointerup', 'pointercancel', 'touchstart', 'touchend', 'touchcancel', 'mousedown', 'click', 'scroll']) addEventListener(k, e => {
    const p = e.changedTouches?.[0] || e, at = p.clientX == null ? '' : `at ${Math.round(p.clientX)},${Math.round(p.clientY)}`, b = k === 'touchstart' && e.target.closest?.('button')?.getBoundingClientRect();
    note(k, name(e.target), at, k.startsWith('touch') ? (e.cancelable ? 'can be canceled' : 'CANNOT be canceled') : k === 'click' ? (e.isTrusted ? 'by the browser' : 'by the app') : '', b ? `button from ${Math.round(b.top)} to ${Math.round(b.bottom)}` : '', e.target.isConnected === false ? 'GONE' : '', `${Math.round(performance.now() - e.timeStamp)} ms late`); if (k !== 'scroll') soon(150);
  }, { capture: true, passive: true });
  const frame = t => { if (t - was > 120) note('no frame for', Math.round(t - was)); was = t; requestAnimationFrame(frame); }; requestAnimationFrame(frame);
  const begin = () => {
    const ui = document.getElementById('ui'), stage = document.querySelector('.stage'); if (!ui || !stage) return setTimeout(begin, 20); let cls = '';
    new MutationObserver(M => { if (M.some(m => m.target === ui)) note('drawn', stage.dataset.view); if (stage.className !== cls) note('stage:', cls = stage.className); }).observe(stage, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
  }; begin();
})();
