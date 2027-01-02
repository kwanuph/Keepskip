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
  // Now and then a simulator starts a touch, never says that it moved, and takes it back. The test reads this and swipes again.
  let down = null, lost = 0; addEventListener('touchstart', e => { const t = e.touches[0]; down = e.touches.length > 1 ? null : [t.clientX, t.clientY]; }, { capture: true, passive: true }); addEventListener('touchmove', () => { down = null; }, { capture: true, passive: true });
  addEventListener('touchcancel', e => { const t = e.changedTouches[0]; if (!down || Math.hypot(t.clientX - down[0], t.clientY - down[1]) > 2) return; down = null; const p = document.querySelector('#lost1') || document.body.appendChild(Object.assign(document.createElement('p'), { id: 'lost1', style: 'position: fixed; left: 0; top: 0; margin: 0; font-size: 2px; color: transparent; pointer-events: none' })); p.textContent = `Lost touches: ${++lost}`; }, { capture: true, passive: true });
  const frame = t => { if (t - was > 120) note('no frame for', Math.round(t - was)); was = t; requestAnimationFrame(frame); }; requestAnimationFrame(frame);
  const begin = () => {
    const ui = document.getElementById('ui'), stage = document.querySelector('.stage'); if (!ui || !stage) return setTimeout(begin, 20); let cls = '';
    new MutationObserver(M => { if (M.some(m => m.target === ui)) note('drawn', stage.dataset.view); if (stage.className !== cls) note('stage:', cls = stage.className); }).observe(stage, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
  }; begin();
})();
