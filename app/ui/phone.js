/* ---------- Phone layout ---------- */
// Used when the page is narrower than any computer window can be. PH and SAFE are set in size().
let PH = false; const SAFE = { t: 0, b: 0 }; // SAFE: room taken by the clock and the home bar
const LOW = 56, lowTop = () => H - SAFE.b - 6 - LOW, FW = 74, rowEnd = () => lowTop() - 56; // LOW: the buttons at the bottom. FW: width of a folder above them. rowEnd: where folders stand, with room for their names
function phoned() {
  PH = W < 600; stage.classList.toggle('mob', PH); document.documentElement.classList.toggle('phone', PH); if (!PH) return; const s = getComputedStyle(stage), px = k => parseFloat(s.getPropertyValue(k)) || 0; SAFE.t = Math.max(px('--st'), 16); SAFE.b = Math.max(px('--sb'), 8);
  stage.style.setProperty('--t', SAFE.t + 'px'); stage.style.setProperty('--b', SAFE.b + 'px'); stage.style.setProperty('--ry', H - rowEnd() + 'px');
}
function seatsPh() { // Home: files on the desk, then one row of folders that scrolls sideways, then the count and the start button
  const y0 = SAFE.t + 62, y1 = H - SAFE.b - (S.n ? 140 : 96) - ((S.n ? S.nb && S.nl : S.nb || S.nl) ? 44 : 0); S.hmax = {}; S.nms = {}; S.big = null; S.pit = { read: [W, y0, H - SAFE.b - 24] };
  for (const v of ['all', 'src', 'find']) {
    const L = v === 'src' ? srcs.filter(s => s.n) : groups, n = L.length, w = 98, cell = n === 1 ? 260 : n === 2 ? 160 : 118, /* One or two have room for their whole name */ h = w * .925 + 50, wide = n * cell + 24, from = y1 - h; S.hmax[v] = Math.max(0, wide - W); S.nms[v] = true;
    L.forEach((g, i) => { const x = S.hmax[v] ? 12 + (i + .5) * cell : W / 2 + (i - (n - 1) / 2) * cell; (g.at ??= {})[v] = { x, y: from + w * .87, w, h: w * .8, f: w * .535, pw: w * 1.5, m: 1, sx: x, sy: from + w * .315, sk: w / SLAB.w * .76, ly: from + w * .925, lw: cell - 6 }; }); S.pit[v] = [W, v === 'find' ? y0 + 60 : y0, n ? from - 10 : y1];
  }
}
function standPh() { // First run: the three slabs share the room above the bar, and loaded files stay above the card
  const e = $('.flow', ui), y0 = SAFE.t + 58; if (e) S.pit.read[2] = H - SAFE.b - e.offsetHeight - 10; const L = flags.filter(seen), n = L.length, h = H - y0 - SAFE.b - 24 - ($('.tub', ui)?.offsetHeight || 88); if (!n) return;
  let b = { k: 0 }; for (let c = n > 3 ? 2 : 1; c <= n; c++) { const r = Math.ceil(n / c), k = Math.min(.42, (W - 40) / c / 800, h / r / 660); if (k > b.k) b = { k, c, r }; }
  const { k, c, r } = b, dy = Math.min(h / r, k * 1020); L.forEach((m, i) => { const a = Math.floor(i / c), q = Math.min(c, n - a * c); m.to = [(i % c - (q - 1) / 2) * (W - 24) / c + W / 2, y0 + h / 2 + (a - (r - 1) / 2) * dy - 88 * k, k]; });
}
const huntPh = () => { const y0 = SAFE.t + 62, y1 = H - SAFE.b - 236; return [W / 2, (y0 + y1) / 2 - 62, Math.min(.6, (y1 - y0) / 560)]; }; // Loading: the middle and size of the scene above the card
function shelfPh(dt) { // One row of folders while sorting, the same ones as on the home screen: the suggested one first, then the rest in order. Centered while they fit, and scrolls sideways when they don't.
  const k = S.snap || still || S.dk == null ? 1 : 1 - Math.exp(-dt / 90), best = lead1(), L = [...(best ? [best] : []), ...groups.filter(g => g !== best)], to = new Map(), y = rowEnd(), x0 = 86, n = L.length; sl = false; S.near = (S.near || 0) + ((S.drop && typeof S.drop !== 'string' ? 1 : 0) - (S.near || 0)) * k;
  const cell = Math.min(96, (W - 10 - x0) / 3), fw = Math.min(FW, cell - 12), wd = g => (n === 1 ? 190 : g === spare ? 130 : cell), all = L.reduce((a, g) => a + wd(g), 0), fits = all <= W - 10 - x0 + .5, from = !fits ? x0 : (W - all) / 2 >= x0 ? (W - all) / 2 : (x0 + W - 10 - all) / 2, ids = L.map(g => g.id).join(); S.rmax = fits ? 0 : x0 + all + 10 - W;
  if (S.rfor !== S.p) { S.rfor = S.p; S.rto = 0; } if (S.rids !== ids) { S.rids = ids; S.rmv = now; } // The next file starts from the suggested folder again
  if (S.rto != null) { S.rx = mix(S.rx || 0, S.rto, k); if (Math.abs(S.rx - S.rto) < .5) { S.rx = S.rto; S.rto = null; } else dirty = 3; } S.rx = clamp(S.rx || 0, 0, S.rmax); let x = from - S.rx; stage.style.setProperty('--rx', -S.rx.toFixed(1) + 'px'); stage.style.setProperty('--ry', H - y + 'px');
  for (const g of L) { const w = wd(g); to.set(g, { bw: fw, bh: fw * .8, bf: fw * .535, by: y, dx: x + w / 2, lw: n === 1 ? 200 : w - 6 }); x += w; } const slow = now - S.rmv < 600; if (slow) dirty = 3; // Folders glide when their order changes, and follow the finger while scrolling
  cases().forEach((g, i) => { g.i = i; const v = to.get(g); if (!v) { g.bw = null; return; } const e = g.bw == null || !slow ? 1 : k; for (const f in v) g[f] = mix(g[f] ?? v[f], v[f], e); }); S.dk = H - y + FW * .87 + 2; S.snap = false;
}
function aimPh() { // What letting go right now would do: hold, later, trash or put
  const q = S.pull; if (!q || S.view !== 'sort') return ''; if (S.drop) return typeof S.drop === 'string' ? S.drop : 'put'; const g = S.g || S.tour, x = Math.abs(q.dx), y = Math.abs(q.dy);
  return y > x ? (q.dy < -84 ? 'trash' : q.dy > 84 && g ? 'put' : '') : x > W * .22 ? (q.dx < 0 ? 'hold' : 'later') : '';
}
const holdPh = q => PH && S.view === 'sort' && S.mode === 'one' && !S.burst && !!S.q[0] && q.y > SAFE.t + 56 && q.y < H - dock() - 6; // A swipe anywhere on the photo's part of the screen moves the current file, even while the last one is still flying off
const flung = (x, y, vx, vy) => (Math.hypot(vx, vy) < .45 || Math.hypot(x, y) < 28 ? '' : Math.abs(vy) > Math.abs(vx) ? (vy < 0 ? 'trash' : S.g || S.tour ? 'put' : '') : vx < 0 ? 'hold' : 'later'); // A quick flick counts even when it's short
const sayPh = Object.assign(document.createElement('div'), { className: 'aim1', hidden: true }); tags.before(sayPh);
function tellPh(aim, quiet) { // Shows the outcome at the top of the screen, away from the finger, while the file is held. quiet: only marks the button, for the tutorial
  const g = aim === 'put' ? (S.drop && typeof S.drop !== 'string' ? S.drop : S.tour ? box1() : S.g) : null, key1 = aim && aim + (g?.name || '') + !!quiet; if (sayPh.key1 === key1) return; sayPh.key1 = key1; sayPh.hidden = !aim || !!quiet; $$('.low2 .key', ui).forEach(b => { const k = b.dataset.do, on = k === aim; b.classList.toggle('aim', on); DROPS.spread(b, on, k === 'hold' ? .6 : k === 'later' ? -.6 : 0, -.6); }); if (!aim) return; if (!quiet) buzz();
  const [i, t] = { hold: ['kp', tr('Keep')], later: ['sk', tr('Skip')], trash: ['t', tr('Delete')], put: ['dir', esc((g === spare ? S.tell?.[0] : g?.name) || '')] }[aim] || []; sayPh.dataset.aim = aim; sayPh.innerHTML = `${ic(i)}<b>${t}</b>`;
}
function pilePh(p) { // One by one: the file fills the width, with the next ones showing behind it
  const a = area(), i = p.oi, cx = W / 2, cy = (a.y0 + a.y1) / 2, ah = Math.max(60, a.y1 - a.y0), q = S.pull, most = l => (drawn1(l) ? 340 : 1e9); if (i == null && p.skip) return { ...away(p), a: 0 };
  const [lw, lh] = fit(p.asp, W - 32, ah, most(p)); if (i || i == null) { const f = S.q[0], [fw, fh] = f ? fit(f.asp, W - 32, ah, most(f)) : [lw, lh], [w, h] = fit(p.asp, fw * .97, fh * 1.02), d = i === 2 ? -1 : 1; return flat(cx + d * 9, cy - 4, w, h, d * (i === 2 ? .05 : .042), { r: 16, s: .24, sb: 20, sy: 10, o: 50 - (i || 9), a: i === 1 || i === 2 ? 1 : 0, ac: 1, th: 7 }); }
  if (!q) { const sw = sway(), [mx, my] = sw && PULLS2[step1()] || [0, 0]; if (sw) return flat(cx + mx * sw, cy + my * sw, lw, lh, mx * sw / W * .2, { r: 18, s: .36, sb: 34, sy: 20, o: 1e8, ac: 1, th: 8 }); }
  if (!q) return flat(cx, cy, lw, lh, 0, { r: 18, s: .34, sb: 30, sy: 18, o: 60, ac: 1, th: 8 });
  const d = soft(40, 200, q.dy), [hw, hh] = fit(p.asp, 132, 132), nr = S.near || 0, s = 1 - nr * .3; return flat(mix(cx + q.dx, q.x, d), mix(cy + q.dy, q.y - hh * s * .5 - 26 * nr, d), mix(lw, hw * s, d), mix(lh, hh * s, d), clamp(q.dx / W, -1, 1) * .2 * (1 - d), { r: mix(18, 12, d), s: .36, sb: 34, sy: 20, o: 1e8, ac: 1, th: 8 });
}
const topPh = (p, sub) => { const now1 = part(p.t)[0] === new Date().getFullYear(); return `<div class="hd ab"><button data-do="info" aria-expanded="${S.info}"><b><span class="cut">${now1 ? md(p.t) : full(p.t)}</span>${now1 ? `<i>${clock(p.t)}</i>` : ''}${ic('d')}</b></button><div class="left2">${sub}</div></div><div class="acts">${undo1()}</div>` + (S.info ? `<div class="card">${facts(p)}</div>` : ''); }; // Date, how far along, and undo
const lowPh = L => `<div class="keys low3${L.length < 3 ? ' wide3' : ''}" style="--n:${L.length}">${L.join('')}</div>`; // The buttons at the bottom of a screen
function onePh(p) { // One file from a folder, a search or a list
  const del = key('trash', tr('Delete'), 't', 'k0'); return exit1('shut') + topPh(p, `<p>${num1(S.i + 1)} / ${num1(S.list.length)}</p>`)
    + lowPh(S.back === 'bin' ? [key('unbin1', tr('Put back|Undo', 1), 'hm', '')] : S.back === 'left' ? [del, key('unleave1', tr('Move back to files to sort'), 'lay', '')] : [del, ...(p.g ? [key('out', tr('Remove from folder'), 'x', ''), key('folders', tr('Change folder'), 'dir', '')] : [key('lone', tr('Add to folder'), 'dir', '')])]);
}
function pickPh(off) { // While selecting several files
  const v = S.view, k = (d, t, i, c = '', o = off) => key(d, t, i, c, o); return `<div class="keys low3${v === 'group' || v === 'left' ? '' : ' wide3'}" style="--n:${v === 'group' || v === 'left' ? 3 : 2}">` + (v === 'bin' ? k('unbin', tr('Put back|Undo', 1), 'hm', '', off || S.erasing) + k('erase', S.erasing ? tr('Deleting') : tr('Delete'), 't', 'red', off || S.erasing || !picked().some(able)) : k('trash', tr('Delete'), 't', 'k0') + (v === 'group' ? k('takeout', tr('Remove from folder'), 'x') : v === 'left' ? k('unleave', tr('Move back to files to sort'), 'lay') : '') + k('folders', v === 'group' ? tr('Change folder') : tr('Add to folder'), 'dir')) + '</div>';
}
function sortPh(p, count, L) { // What's drawn over the sorting screen. Keep is at the left and Skip at the right, the way the file is swiped.
  const past = S.q.reduce((a, q) => a + (q.skip > 0), 0), any = groups.length || lead1();
  return exit1('stop') + topPh(p, `<p>${tr('{0} left', num1(count))}</p>${S.kept.length ? `<button data-do="unhold" aria-label="${tr('Bring all back')}">${tr('Kept')} ${num1(S.kept.length)}${ic('u')}</button>` : ''}`)
    + (any ? round('folders', tr('All folders'), 'g', ' all1') : round('fresh', tr('New folder'), 'p', ' all1 mid1')) + `<p class="all2${any ? '' : ' mid1'}" aria-hidden="true">${any ? tr('All folders') : tr('New folder')}</p>`
    + `<div class="keys low2">${key('hold', tr('Keep'), 'kp', '', !L.length) + key('trash', tr('Delete'), 't', 'k0', !L.length) + key('later', past ? `${tr('Skip')} <i>${num1(past)}</i>` : tr('Skip'), 'sk', '', false)}</div>`;
}

/* ---------- Albums ---------- */
// iPhone: folders are albums in the Photos app. Rust carries changes over a moment after the last one, and brings in the ones made there on each read.
let albumT = 0, albumSaid = '';
function album(now1) {
  clearTimeout(albumT); albumT = setTimeout(async () => {
    try { if (await call('album')) { S.wait = true; renew(); } albumSaid = ''; } catch (e) { if (albumSaid === e || S.view === 'first') return; albumSaid = e; toast(e === 'some' ? tr('To save folders as albums, allow all photos in Settings') : tr('Couldn’t save to an album. Keepskip will try again.'), true); }
  }, now1 === true ? 0 : 700);
}
if (IOS) document.addEventListener('visibilitychange', () => { if (document.hidden) flush().then(() => album(true)); });
// File names come after the photos, as iOS can take long to tell them, or never do. An empty list ends them.
let asked1 = null, came1 = 0;
const fileNames = () => asked1 ??= new Promise(done => call('names', { tell: heard(L => { came1++; L.length ? named1(L) : done(); }) }).then(on => on || done()).catch(done)).then(() => { asked1 = null; });
function named1(L) {
  for (const [id, n, rec] of L) { const p = byItem.get(id); if (!p || !n) continue; p.sp[0].n = p.name = n; p.ext = extOf(p); if (rec && p.kind === 'video') p.label = tr('Screen recording'); if (p !== S.p) p.toV = -1; /* A name can suggest another folder, but not for the one on the screen */ }
}
async function allNames() { // Waits for the names while they keep coming, and goes on without them if there's nothing new for three seconds
  fileNames(); for (let n = -1; asked1 && n !== came1;) { n = came1; await Promise.race([asked1, nap(3000)]); }
}
function folded(L) { // Brings the folders here in line with the saved ones
  const on = new Set(L.map(f => f.id)); for (const g of groups.filter(g => saved.has(g.id) && !on.has(g.id))) { groups.splice(groups.indexOf(g), 1); delete byId[g.id]; saved.delete(g.id); g.el.remove(); }
  for (const { id, name } of L) { const g = byId[id]; if (g) { if (saved.has(id)) g.name = name; } else { byId[id] = mark({ id, name, m: [], n: 0 }); groups.push(byId[id]); saved.add(id); } } if (S.view === 'group' && !byId[S.g?.id]) S.view = 'all';
}
