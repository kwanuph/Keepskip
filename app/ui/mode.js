/* ---------- Chosen in Settings ---------- */
const ZOOMS = ['90', '100', '110', '125'], REST = matchMedia('(prefers-reduced-motion: reduce)'), OPT = { begin: 'home', find: '1', zoom: '100', motion: 'auto', clear: '1', way: 'one', order: 'new', tips: '1', alike: '1', film: '1', roll: 'right', news: '1', wait: 'stack', buzz: '1', tour: '' }, FIRST = { ...OPT }; let still = false;
const heed = set => { for (const k in OPT) if (set[k] != null) OPT[k] = String(set[k]); }, calmer = () => { still = OPT.motion === 'less' || OPT.motion !== 'on' && REST.matches; document.documentElement.classList.toggle('calm', still); }; // still: reduce motion
const look2 = () => { const c = document.documentElement.classList; c.toggle('solid', OPT.clear === '0'); DROPS.tint(); dirty = 3; }, zoomed = () => call('zoom', { by: OPT.zoom / 100 }).then(() => cover1(OPT.zoom / 100)).catch(console.error);
heed(PRE); calmer(); document.documentElement.classList.toggle('solid', OPT.clear === '0'); REST.addEventListener('change', calmer);

/* ---------- Theme ---------- */
// app.css sets the colors of buttons and text. Everything drawn on the canvas gets its color here.
const MODES = live(() => ({ light: tr('Light'), dark: tr('Dark'), auto: tr('System') })), night = matchMedia('(prefers-color-scheme: dark)'), LK = {};
const HUE = {
  light: { fog: [.945, .949, .957], sky: [.855, .878, .91], night: 0, pool: .3, pale: [.86, .87, .89], none: [.9, .905, .915], shade: [.1, .14, .24], deep: 1, cast: [.12, .14, .21], glow: .62, room: 1, back: .85, edge: [.5, .57, .68] },
  dark: { fog: [.078, .086, .106], sky: [.125, .145, .184], night: 1, pool: .26, pale: [.17, .185, .22], none: [.2, .215, .25], shade: [0, 0, 0], deep: 1.7, cast: [0, 0, 0], glow: .95, room: .34, back: .92, edge: [0, 0, 0] },
}; // sky and fog: background top and bottom, night: whether it's dark, pool: strength of the color under the boxes, pale: images not loaded yet, none: slabs without an image, shade and deep: shadow color and strength, cast and glow: slab shadow and reflected color, room: brightness of the room reflected in slabs, back: folder backs, edge: the thin shade under photo slabs
let mode = MODES[PRE.mode] ? PRE.mode : 'auto', dark = false;
function tint() { dark = mode === 'dark' || mode === 'auto' && night.matches; Object.assign(LK, HUE[dark ? 'dark' : 'light']); document.documentElement.dataset.theme = dark ? 'dark' : 'light'; }
tint();
function wear(fn, x = innerWidth / 2, y = innerHeight / 2) { // The new theme spreads out from where it was pressed
  if (still || !document.startViewTransition) return fn(); const R = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  document.startViewTransition(fn).ready.then(() => document.documentElement.animate({ clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${R}px at ${x}px ${y}px)`] }, { duration: 560, easing: 'cubic-bezier(.45, 0, .15, 1)', pseudoElement: '::view-transition-new(root)' })).catch(() => {});
}
const told1 = () => call('mode', { name: mode, dark }).catch(console.error); // Match the window's background too. It shows while resizing.
function setMode(m, x, y) { if (m === mode) return; const was = dark; mode = m; keepSet('mode', m); const go = () => { tint(); DROPS.tint(); beadUp(); told1(); dirty = 3; }; (m === 'dark' || m === 'auto' && night.matches) === was ? go() : wear(go, x, y); }
night.addEventListener('change', () => { if (mode === 'auto') wear(() => { tint(); DROPS.tint(); beadUp(); told1(); dirty = 3; }); });

/* ---------- Tooltips with shortcuts ---------- */
const CMD = k => (WIN ? `Ctrl ${k}` : `⌘${k}`), DEL = WIN ? 'Delete' : '⌫', kbd = k => k.split(' ').map(x => `<kbd>${x}</kbd>`).join('');
const tip = Object.assign(document.createElement('div'), { className: 'tip', hidden: true }); let tipB = null, tipT = 0;
const untip = () => { clearTimeout(tipT); tip.hidden = true; tipB = null; };
addEventListener('pointerover', e => {
  const b = e.pointerType === 'mouse' && e.target.closest?.('[data-tip], [data-key]'); if (b === tipB) return; const fast = !tip.hidden; untip(); if (!b || b.disabled || S.tour) return; tipB = b;
  tipT = setTimeout(() => {
    if (!b.isConnected) return; const t = b.dataset.tip, k = b.dataset.key, say = b.dataset.say, r = b.getBoundingClientRect(); tip.innerHTML = `${t || say ? `<span${say ? ' class="long"' : ''}>${esc(say || t)}</span>` : ''}${k ? `<small>${tr('Shortcut: {0}', esc(k))}</small>` : ''}`; stage.append(tip); tip.hidden = false;
    const w = tip.offsetWidth, h = tip.offsetHeight, low = r.bottom + h + 16 > innerHeight; tip.style.left = clamp(r.left + r.width / 2 - w / 2, 10, innerWidth - w - 10) + 'px'; tip.style.top = (low ? r.top - h - 9 : r.bottom + 9) + 'px';
  }, fast ? 60 : 480);
});
addEventListener('pointerdown', untip, true); addEventListener('keydown', untip, true); addEventListener('blur', untip);
