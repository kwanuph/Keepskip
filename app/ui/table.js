/* ---------- Folders and positions ---------- */
const FLOOR = Q.axis(1, 0, 0, -Math.PI / 2);
const HUES = ['#3f7bff', '#12a06a', '#ff7d4d', '#8a6bff', '#f0b400', '#12a5c4', '#ff6f9f', '#7d9a2c']; // Box colors
const PG = () => ({ w: W / 96, p: Math.PI / 2 }), zat = (y, c) => { const F = H / 2 / Math.tan(.19), v = y - H / 2; return v * c.w * F / W / (Math.sin(c.p) * F + v * Math.cos(c.p)); }; // Open folder: converts screen height (px) to a position on the table
const stage = $('.stage'), cv = $('#c'), ui = $('#ui'), tags = $('#tags'), bar = $('.find'), word = $('.find input');
let W = 1, H = 1, dpr = 1, cam = {}, camTw = null, now = 0, dirty = 2, drawn = [], cast = [], round1 = 0, dn = null, sl = false; // cast: the items on screen, sl: whether there are too many folders for one row
const mark = m => { Object.assign(m, { vis: null, th: null, tb: null, tw2: 0, hv: 0, sq: 1, sv: 0, la: 0, show: [], face: [], geo: null, gf: null, in: null, flip: null, pc: [] }); for (const k of ['dx', 'dy', 'x', 'z']) m[k] ??= 0; const e = m.el = document.createElement('button'); e.className = 'tag'; e.style.pointerEvents = 'none'; e.addEventListener('click', () => choose(m)); tags.append(e); return m; };
const TUB = () => (H < 700 ? 82 : 104), LEFT = () => (W < 1100 ? 40 : 76), FOOT = () => (H < 700 ? 82 : 100); // Height of the bottom panel. On the home screen, the side margins and the height of the bottom row.
function seats() { // Home: files cover the desk, with folders or sources below. Scrolls sideways if they don't fit.
  if (PH) return seatsPh();
  S.pit = { read: [W - (W < 960 ? 444 : 484), 84, H - 24] }; S.hmax = {}; const N = 52, kN = .925; // S.pit: the desk's width, top and bottom. N: height of the name and count, kN: height relative to the folder's width
  for (const v of ['all', 'src', 'find']) {
    const L = v === 'src' ? srcs.filter(s => s.n) : groups, n = L.length, y0 = v === 'find' ? 146 : 84, y1 = v === 'find' ? H - 28 : H - FOOT() - (H < 700 ? 14 : 34), A = y1 - y0, share = A * (S.n ? .37 : .98), top = S.n ? 172 : 236, lines = S.n && H < 1000 ? 1 : S.n ? 2 : 3; let b = { r: 0, c: 1, w: 0 };
    for (let r = 1; r <= Math.min(lines, n); r++) { const c = Math.ceil(n / r), w = Math.min(top, (W - 80) / c / 1.232, (share / r - N) / kN); if (w > b.w * 1.06) b = { r, c, w }; }
    if (n && b.w < 100) { const r = clamp(Math.floor(share / (100 * kN + N)), 1, lines); b = { r, c: Math.ceil(n / r), w: clamp((share / r - N) / kN, 90, 124) }; }
    const { r, c, w } = b, h = w * kN + N, cell = w * 1.232, wide = c * cell + 80; S.hmax[v] = Math.max(0, wide - W); const from = S.n ? y1 - r * h : y0 + (A - r * h) / 2;
    (S.nms ??= {})[v] = cell < 146 || L.some(g => { const k = [...g.name].reduce((k, c) => k + (c > '⺀' ? 17.5 : 9.7), 0) / (cell - 8); return k > 1 && k < 1.12; }); // If a name would fit slightly smaller, shrink the whole row
    L.forEach((g, i) => { const a = Math.floor(i / c), m = S.hmax[v] ? c : Math.min(c, n - a * c), x = (S.hmax[v] ? 40 + cell / 2 : W / 2 - (m - 1) / 2 * cell) + i % c * cell, y = from + a * h, k = w / SLAB.w; (g.at ??= {})[v] = { x, y: y + w * .87, w, h: w * .80, f: w * .535, pw: w * 1.5, m: 1, sx: x, sy: y + w * .315, sk: k * .76, ly: y + w * kN, lw: cell - 8 }; });
    S.pit[v] = [W, y0, n ? from + 8 : y1 + 10]; if (v === 'all' && (S.big = S.hmax.all > 0 ? [0, y1] : null)) herd(L, y0, y1);
  }
}
function herd(L, y0, y1) { // Too many folders for the home screen: a row of small ones, which grow into rows with names
  const n = L.length, N = 52, kN = .925, set = (g, k, w, x, y, nm, lw) => { (g.at ??= {})[k] = { x, y: y + w * .87, w, h: w * .80, f: w * .535, pw: w * 1.5, m: 1, sx: x, sy: y + w * .315, sk: w / SLAB.w * .76, ly: y + w * kN, lw, nm }; }; let w = 0, c = 1, r = 1; for (let a = 1; a <= n && w < 92; a++) { const v = Math.min(112, (W - 80) / Math.ceil(n / a) / 1.232, ((y1 - y0) * .84 / a - N) / kN); if (v > w) [w, r] = [v, a]; }
  c = Math.ceil(n / r); const cell = w * 1.232, h = w * kN + N, top = y1 - r * h; S.hz = top - 14; S.hmax.all = 0; S.nms.all = cell < 146; L.forEach((g, i) => { const a = Math.floor(i / c), m = Math.min(c, n - a * c); set(g, 'up', w, W / 2 + (i % c - (m - 1) / 2) * cell, top + a * h, 1, cell - 8); });
  if (!S.n) { L.forEach(g => { g.at.all = g.at.up; }); S.big = null; S.pit.all[2] = top + 8; return; } const s = clamp((W - 96) / (n * 1.2), 40, 78), step = Math.min(s * 1.2, (W - 96 - s) / (n - 1)), y = y1 - s * kN - 4; S.big[0] = step * (n - 1) + s; L.forEach((g, i) => set(g, 'all', s, W / 2 + (i - (n - 1) / 2) * step, y, 0, cell - 8)); S.pit.all[2] = y + 4;
}
function faces(g, L) { // The three items peeking out of a box. Photos go in front, or the reason for a suggestion.
  g.face.forEach(p => { p.k = -1; }); const R = g.m.slice(-200).reverse(), pic = R.find(p => p.kind === 'photo' || p.kind === 'video'); g.face = [...new Set([...(L || []).slice(0, 3), ...(pic ? [pic] : []), ...R.slice(0, 3)])].slice(0, 3); g.face.forEach((p, i) => { p.k = i; });
}
const keeps = () => { S.kept = S.loose.filter(p => p.skip < 0 && (!S.src || p.sp[0].s === S.src)).sort((a, b) => b.skip - a.skip); }; // Kept files, in the order they were kept
function index(mix = !!S.seek) { // Goes through every item once and counts what's in each folder
  S.ver++; const L = []; let nb = 0, nl = 0; groups.forEach((g, i) => { g.i = i; g.m = []; }); srcs.forEach(s => { s.m = []; });
  if (S.mixed?.length !== items.length) S.mixed = [...items].sort((a, b) => a.rnd[5] - b.rnd[5]); // The order of the pile, sorted once per load
  for (const p of S.mixed) { if (p.lead || p.gone) continue; if (p.bin) { nb += p.shots?.length || 1; continue; } if (p.g) { byId[p.g].m.push(p); p.refs?.forEach(q => byId[q.g].m.push(q)); } else if (p.left) nl++; else if (!p.out) L.push(p); }
  groups.forEach(g => { g.m.sort((a, b) => a.seq - b.seq); g.n = g.m.length; g.m.forEach(p => { p.k = -1; }); faces(g); }); S.n = L.length; S.nb = nb; S.nl = nl; S.loose = L; keeps();
  const by = new Map(srcs.map(s => [s.id, s])); L.forEach(p => { p.s = by.get(p.sp[0].s); p.s?.m.push(p); }); let at = 0; for (const s of srcs) { s.n = s.m.length; s.i = at; if (s.n) at++; s.face = proof([...s.m].reverse(), 2); }
  const at1 = Array(L.length).fill(null), rest = []; if (mix) L.forEach(p => { p.hi = null; }); for (const p of L) { if (p.hi != null && p.hi < at1.length && !at1[p.hi]) at1[p.hi] = p; else rest.push(p); } // Items that remain stay where they were. mix: shuffle evenly from the start
  for (let i = 0; i < at1.length; i++) { at1[i] ||= rest.pop(); at1[i].hi = i; } S.heap = at1; seats();
}

/* ---------- Camera ---------- */
function look(c) { const q = Q.mul(Q.axis(0, 1, 0, c.yaw || 0), Q.axis(1, 0, 0, -(c.pitch || 0))), b = Q.rot(q, [0, 0, 1]); return { ...c, q, r: Q.rot(q, [1, 0, 0]), u: Q.rot(q, [0, 1, 0]), b, eye: V.add(c.t, V.mul(b, c.d)), F: H / 2 / Math.tan(c.fov / 2), ox: 0, oy: c.oy || 0 }; }
const project = p => { const v = V.sub(p, cam.eye), z = -V.dot(v, cam.b); return z < .05 ? null : { x: W / 2 + V.dot(v, cam.r) * cam.F / z, y: H / 2 + cam.oy - V.dot(v, cam.u) * cam.F / z, k: cam.F / z, z }; };
const DD = 20, at = (x, y) => { const k = DD / cam.F; return V.add(cam.eye, V.add(V.add(V.mul(cam.r, (x - W / 2) * k), V.mul(cam.u, -(y - H / 2 - cam.oy) * k)), V.mul(cam.b, -DD))); };
const flat = (x, y, w, h, rot = 0, o = {}) => { const k = DD / cam.F; return { p: at(x, y), q: rot ? Q.mul(cam.q, Q.axis(0, 0, 1, -rot)) : cam.q, w: w * k, h: h * k, r: (o.r ?? 0) * k, a: o.a ?? 1, s: o.s || 0, sb: (o.sb || 0) * k, so: V.mul(cam.u, -(o.sy || 0) * k), fog: o.fog || 0, sh: o.sh ?? 1, o: o.o || 0, ac: o.ac || 0, th: o.th ?? 11 }; }; // ac: how much it looks like acrylic, th: thickness of the edge
const fit = (a, w, h, max = 1e9) => { let x = Math.min(w, max), y = x / a; if (y > h) { y = h; x = y * a; } return [x, y]; };
const base1 = () => (S.view === 'one' ? S.back : S.view), spread = () => { const v = base1(); return v === 'group' || v === 'bin' || v === 'left' || v === 'find' && !!S.word; }, lay = () => S.view === 'all' || S.view === 'src' || S.view === 'first' || S.view === 'find' && !S.word;
function camera() {
  const k = H / 2 / Math.tan(.19) / W;
  if (spread()) { const c = PG(); return { t: [0, 0, S.scroll], yaw: 0, pitch: c.p, d: c.w * k, fov: .38, oy: 0 }; }
  return { t: [0, 0, 0], yaw: 0, pitch: .8, d: 26.4 * Math.max(1, W / H / 1.72) * k, fov: .38, oy: 8 };
}

/* ---------- Files scattered on the desk ---------- */
// Laid out in rows and columns, then nudged. If they don't fit, the desk continues sideways.
const HK = { photo: 1, video: 1, voice: .8 }, busy1 = () => S.view === 'first' && (S.fs === 'read' ? !!S.seek : S.fs === 'what' || !S.open); // busy1: nothing to lay out yet
function desk() { // How the current screen uses the desk
  const v = S.view === 'first' ? 'read' : lay() ? S.view : 'all', [w, y0, y1] = S.pit[v], h = y1 - y0, n = S.heap.length, key = `${v}/${W}/${H}/${y1}/${n}`; if (S.desk?.key === key) return S.desk;
  const most = clamp(Math.round(h / 138), 1, 7); let r = most, c = Math.ceil(n / r), ch = h / r, cw = ch * 1.27; if (c * cw < w - 40) { r = clamp(Math.round(Math.sqrt(n * h / w * 1.35)), 1, most); c = Math.max(1, Math.ceil(n / r)); ch = Math.min(h / r, 250); cw = clamp((w - 90) / c, ch * 1.12, ch * 1.75); } // With only a few, spread them out to fill the desk
  const wide = c * cw, x0 = wide + 40 < w ? (w - wide) / 2 : 26; S.dkx = clamp(S.dkx || 0, 0, Math.max(0, wide + 52 - w)); return S.desk = { key, r, ch, cw, x0, y0: y0 + (h - r * ch) / 2, end: v === 'read' ? H : y1, a: Math.min(ch * 1.17, 236), max: Math.max(0, wide + 52 - w) };
}
const deskIn = () => { const d = desk(), i = Math.max(0, Math.floor(((S.dkx || 0) - d.x0) / d.cw) - 1) * d.r; return S.heap.slice(i, i + (Math.ceil(W / d.cw) + 3) * d.r); }; // As many as are visible
function table(p) {
  if (p.g) return docked(p); if (S.view === 'first' && S.fs === 'what') { const m = flags.find(m => m.id === p.kind)?.to; if (m) return flat(m[0] + (p.rnd[0] - .5) * 90, m[1] + (p.rnd[1] - .5) * 60, 90 * p.asp, 90, (p.rnd[2] - .5) * .5, { r: 7, a: 0, o: 5 }); } /* When choosing what to sort, files on the desk gather at the slab of their kind */ if (p.out || p.hi == null || S.heap[p.hi] !== p) return flat(W / 2, H * .4, 70 * p.asp, 70, 0, { r: 7, a: 0, o: 5 });
  const d = desk(), [r0, r1, r2, r3, r4] = p.rnd, c = Math.floor(p.hi / d.r), i = (p.hi + c * 2) % d.r, up = p === S.hovp && !busy1(), w = Math.sqrt(p.asp) * d.a * (HK[p.kind] || .9) * (.9 + r4 * .22) * (up ? 1.13 : 1), turn = (r2 - .5) * .62, tall = (w / p.asp * Math.cos(turn) + w * Math.abs(Math.sin(turn))) / 2, low = Math.max(Math.min(d.y0 + (i + .5) * d.ch + (r1 - .5) * d.ch * .5, d.end - r3 * 14 - tall), d.y0 - 6 + r3 * 18 + tall); // Stay clear of the buttons above and the text below
  let x = d.x0 + (c + .5 + (d.r > 1 ? (i % 2 - .5) * .46 : 0) + (r0 - .5) * .56) * d.cw; if (!d.max) x = clamp(x, w * .56 + 20, S.pit[S.view === 'first' ? 'read' : 'all'][0] - w * .56 - 20); // If everything fits, don't let anything run off screen
  x -= S.dkx || 0; if (OPT.roll === 'left') x = S.pit[S.view === 'first' ? 'read' : 'all'][0] - x; // The newest is at the right end and the rest run left
  return flat(x + (r3 - .5) * (S.yx || 0) * 9, up ? low - 7 : low, w, w / p.asp, turn * (up ? .3 : 1), { r: clamp(d.a * .05, 6, 11), s: up ? .5 : .44, sb: up ? 34 : 17, sy: up ? 26 : 12, o: up ? 900 : 10 + r3 * 80, a: busy1() ? 0 : 1, ac: 1, th: d.a * .032 * (up ? 1.3 : 1) });
}

/* ---------- Open folder ---------- */
let flowKey = '', flowY = 0;
function flow(list, w, rh, gap, lh) { // Rows where the date changes leave room for it (lh). Laid out again only when the list or width changes.
  const key = [S.listV, w.toFixed(3), rh].join(); if (key === flowKey) return flowY; flowKey = key; let y = 0, i = 0; S.fw = w;
  while (i < list.length) {
    let s = 0, j = i; while (j < list.length && (!s || s * rh + (j - i) * gap < w)) s += list[j++].asp; let h = (w - (j - i - 1) * gap) / s; if (j >= list.length && h > rh * 1.1) h = rh; h = Math.min(h, rh * 1.5); if (list.slice(i, j).some(p => p.mk)) y += lh;
    let x = 0; const first = !i; for (; i < j; i++) { const p = list[i]; p.fx = x + p.asp * h / 2; p.fy = y + h / 2; p.fw = p.asp * h; p.fh = h; x += p.fw + gap; } y += h + gap; if (first && j >= list.length) S.fw = Math.min(w, x - gap);
  }
  return flowY = y;
}
function spreadIn() { const few = S.list.length < 4, c = PG(), px = c.w / W, n = flow(S.list, (W - 68) * px, few ? 4 : S.list.length < 10 ? 3.1 : 2.4, 14 * px, 34 * px); S.y0 = zat(PH ? SAFE.t + 88 : 106, c); S.max = Math.max(0, n + S.y0 - zat(H - 40 - (base1() === 'bin' || base1() === 'left' || S.many ? 72 : 0), c)); S.scroll = clamp(S.scroll, 0, S.max); }
const FZ = () => S.y0 || 0; // Position of the first row
const laid = p => { const up = p === S.hovp && S.view !== 'one' ? .3 : 0, out = S.view === 'one', k = up && PH ? .94 : 1; /* Under a finger it gives way instead of rising */ return { p: [p.fx - S.fw / 2, .03 + p.rnd[1] * .02 + up, p.fy + FZ()], q: FLOOR, w: p.fw * k, h: p.fh * k, r: .17, ac: .6, a: out ? 0 : 1, s: .26, sb: .16 + up * .4, so: [.05, -.01 - up, .09 + up * .5], fog: 0, sh: 1, o: up ? 1 : (p.li % 4096) * .0002 }; };

/* ---------- Sorting: one by one, in groups, by type ---------- */
const MODE = live(() => [['one', tr('One by one')], ['set', tr('In groups')], ['kind', tr('By type')]]), TOP = 92; // TOP: below the top bar
const rack = () => { const s = soft(520, 860, H); return { y: H - mix(14, 26, s), h: mix(124, 176, s), f: mix(76, 116, s), h1: mix(178, 230, s), f1: mix(130, 160, s) }; }; // Row of boxes: the floor, heights of the box and its front, and of the suggested box and its front
const dock = () => { if (S.view !== 'sort' || S.burst) return 0; const r = rack(); return S.dk ?? H - r.y + r.h1 + 6; };
function area() { // Where the item goes
  if (PH && S.view === 'sort' && !S.burst) { const [a, b] = S.tour?.room || [0, 0]; return { x0: 16, x1: W - 16, y0: SAFE.t + 62 + a, y1: H - dock() - 14 - b }; }
  const sort = S.view === 'sort', side = Math.max(24, W * .06); if (S.burst) return { x0: side, x1: W - side, y0: PH ? SAFE.t + 88 : TOP + 8, y1: H - TUB() - 56 };
  const kp = sort && S.kept.length ? RAIL() + 50 : 0; if (sort) return S.mode === 'kind' ? { x0: kp || 34, x1: W - 34, y0: 146, y1: H - dock() } : { x0: S.mode === 'set' ? Math.max(side, kp) : side, x1: W - side, y0: TOP, y1: H - dock() - 18 }; return { x0: PH ? 16 : side, x1: W - (PH ? 16 : side), y0: PH ? SAFE.t + (S.view === 'find' ? 92 : S.burst ? 82 : 66) : TOP, y1: PH ? H - SAFE.b - 96 : H - TUB() - 52 };
}
const RAIL = () => clamp(W * .1, 92, 138); // Width of kept files
function rail() { // Left side while sorting: kept files overlap in a stack, and scroll if they don't fit
  const n = S.kept.length; if (S.view !== 'sort' || S.burst || !n || PH) return S.rail = null; const a = area(), w = RAIL(), h = w * .78, y0 = a.y0 + (S.mode === 'kind' ? 6 : 12), y1 = a.y1 - (S.mode === 'kind' ? 16 : 0) - 58, H1 = Math.max(h, y1 - y0), m = Math.min(n, clamp(Math.floor((H1 - h) / (w * .44)) + 1, 1, 7));
  S.ks = clamp(S.ks, 0, n - m); const step = m > 1 ? Math.min(h + 12, (H1 - h) / (m - 1)) : 0, tall = h + step * (m - 1), at = y0 + (H1 - tall) / 2, i0 = n - m - S.ks; return S.rail = { x: 24, w, h, step, at, i0, more: n > m, L: S.kept.slice(i0, i0 + m), end: at + tall };
}
function parked(p) { // Position of a kept file
  const r = S.rail, i = r ? r.L.indexOf(p) : -1, w0 = RAIL(); if (i < 0) return flat(24 + w0 / 2, r ? r.at + (S.kept.indexOf(p) < r.i0 ? 0 : r.end - r.at - r.h) + r.h / 2 : H * .4, 50 * p.asp, 50, 0, { r: 8, a: 0, o: 20 }); const up = p === S.hovp, [w, h] = fit(p.asp, r.w, r.h);
  return flat(r.x + r.w / 2 + (up ? 10 : (p.rnd[0] - .5) * 6), r.at + r.h / 2 + i * r.step, w * (up ? 1.08 : 1), h * (up ? 1.08 : 1), (p.rnd[2] - .5) * (up ? .04 : .17), { r: 10, s: up ? .42 : .32, sb: up ? 26 : 16, sy: up ? 16 : 8, o: up ? 59 : 20 + i, a: S.info && S.mode === 'one' ? .3 : 1, ac: 1, th: 5 });
}
const wide1 = p => (!drawn1(p) ? 1e9 : p.asp > 1.8 ? 580 : p.asp > 1.2 ? 520 : 430);
function setAt(a) { // Where each item of the current group goes, measured from the corner of the area
  const c = S.cur, w = a.x1 - a.x0, h = Math.max(80, a.y1 - a.y0), key = `${w}/${h}`; if (!c) return []; if (c.key !== key) { c.key = key; c.at = pack(c.m, w, h, 26, 300); } return c.at;
}
function pack(list, w, h, gap, cap) { // Split into rows of similar length at the largest height that fits
  const n = list.length, sum = (a, b) => list.slice(a, b).reduce((q, p) => q + p.asp, 0); let best = null; const most1 = n > 24 ? 0 : 4;
  const cuts = (at, k) => (k === 1 ? [[n]] : Array.from({ length: Math.max(0, n - at - k + 1) }, (_, i) => at + i + 1).flatMap(e => cuts(e, k - 1).map(c => [e, ...c])));
  const even = k => [Array.from({ length: k }, (_, i) => Math.round((i + 1) * n / k))]; // With many items, split the rows evenly
  for (let k = 1; k <= Math.min(n, most1 || 12); k++) for (const c of most1 ? cuts(0, k) : even(k)) { const rh = Math.min(cap, (h - (k - 1) * gap) / k, ...c.map((e, i) => (w - (e - (c[i - 1] || 0) - 1) * gap) / sum(c[i - 1] || 0, e))), l = c.map((e, i) => sum(c[i - 1] || 0, e)), v = rh * (1 - .12 * (Math.max(...l) - Math.min(...l)) / Math.max(...l)); if (!best || v > best.v) best = { v, c, rh }; }
  const { c, rh } = best; let y = (h - c.length * (rh + gap) + gap) / 2, a = 0; return c.flatMap(e => { const row = list.slice(a, e); let x = (w - row.reduce((q, p) => q + p.asp * rh + gap, -gap)) / 2; a = e; const o = row.map(p => { const b = [x + p.asp * rh / 2, y + rh / 2, p.asp * rh, rh]; x += p.asp * rh + gap; return b; }); y += rh + gap; return o; });
}
const BAND = 600; let set1 = [], sides = [], wallKey = '', bands = [], tall1 = 0; // bands: the wall cut into strips, so scrolling only looks at the items nearby
function place() { // Order (oi) and spread position (bx) of the items in front
  rail(); set1.forEach(p => { p.oi = null; p.bx = null; }); set1 = []; const put = (p, oi, bx) => { p.oi = oi; p.bx = bx; set1.push(p); }, sort = S.view === 'sort';
  if (S.burst) { const a = area(), L = [...S.burst.shots].sort((a, b) => a.t - b.t || a.id - b.id), c = pack(L, a.x1 - a.x0, Math.max(80, a.y1 - a.y0), 16, 300); L.forEach((p, i) => put(p, null, c[i])); if (S.view !== 'one') return; }
  if (S.view === 'one') { for (let i = Math.max(0, S.i - 4); i < Math.min(S.list.length, S.i + 5); i++) { const p = S.list[i]; put(p, i - S.i, p.bx); } return; } if (!sort) return;
  if (S.mode === 'one') { // One upcoming item on each side. When one comes forward, the next fills its place.
    const [f, a, b] = S.q; for (const p of sides) if (p !== a && p !== b) p.sd = 0; if (f) f.sd = 0; if (a && !a.sd) a.sd = b?.sd ? -b.sd : 1; if (b && (!b.sd || b.sd === a.sd)) b.sd = -a.sd; if (S.kept.length) for (const p of [a, b]) if (p) p.sd = 1; /* With kept files on the left, upcoming files only go on the right */ sides = [a, b].filter(Boolean);
    for (let i = 0; i < Math.min(4, S.q.length); i++) put(S.q[i], i, null); return;
  }
  const a = area(), w = a.x1 - a.x0; if (S.mode === 'set') { const at = setAt(a); S.cur?.m.forEach((p, i) => put(p, null, at[i])); return; }
  const key = `${S.wallV}/${w}`, L = S.wall; if (key !== wallKey) { wallKey = key; S.wallY = wallUp(L, w); bands = []; tall1 = 0; for (const p of L) { (bands[p.wx[1] / BAND | 0] ??= []).push(p); tall1 = Math.max(tall1, p.wx[3]); } } S.wmax = Math.max(0, S.wallY - (a.y1 - 20 - a.y0)); S.wy = clamp(S.wy, 0, S.wmax);
  const y0 = S.wy - a.y0 - 260, y1 = S.wy + H; for (let i = Math.max(0, y0 / BAND | 0), n = Math.min(bands.length - 1, (y1 + tall1) / BAND | 0); i <= n; i++) for (const p of bands[i] || []) if (p.wx[1] > y0 && p.wx[1] - p.wx[3] < y1) put(p, null, p.wx);
}
function wallUp(L, w) { // Everything spread out by type
  const gap = 18; let y = 6;
  if (L[0] && doc(L[0])) { // Text and documents in columns of equal width
    const long = L[0].asp > 1.9, n = Math.max(2, Math.round(w / (long ? 330 : 256))), cw = (w - (n - 1) * gap) / n, used = Math.min(n, L.length), x0 = (w - used * cw - (used - 1) * gap) / 2, c = Array(used).fill(6);
    for (const p of L) { const k = c.indexOf(Math.min(...c)), h = cw / p.asp; p.wx = [x0 + k * (cw + gap) + cw / 2, c[k] + h / 2, cw, h]; c[k] += h + gap; } return Math.max(...c);
  }
  const rh = 176; let i = 0; while (i < L.length) { // Photos in rows of equal height
    let s = 0, j = i; while (j < L.length && (!s || (s + L[j].asp) * rh + (j - i) * gap <= w * 1.04 || j - i < 2 && s + L[j].asp < 3.7)) s += L[j++].asp; const h = Math.min((w - (j - i - 1) * gap) / s, j < L.length ? rh * 1.3 : rh); let x = (w - s * h - (j - i - 1) * gap) / 2;
    for (; i < j; i++) { const p = L[i]; p.wx = [x + p.asp * h / 2, y + h / 2, p.asp * h, h]; x += p.asp * h + gap; } y += h + gap; }
  return y;
}
const beside1 = () => { const a = area(), c = S.view === 'sort' && S.mode === 'set' && S.cur; if (c) { const free = W - 46 - a.x0 - Math.max(0, ...setAt(a).filter(b => a.y0 + b[1] - b[3] / 2 < 170).map(b => b[0] + b[2] / 2)); return free < 230 ? 440 : free; } const p = S.view === 'sort' && S.mode === 'one' && S.p; if (!p) return 318; return Math.max(230, W / 2 - fit(p.asp, W * (W < 1100 ? .5 : .52), a.y1 - a.y0 - 10, wide1(p))[0] / 2 - 34); }; // Free width to the right of the current card or group, where messages go. A group can fill the window, and then the message covers it with a single line.
function pileUp(p) { // One by one: the current item is large in the center, with the next ones beside it
  if (PH) return pilePh(p);
  const a = area(), i = p.oi, cx = W / 2, cy = (a.y0 + a.y1) / 2, ah = Math.max(60, a.y1 - a.y0), q = S.pull; if (i == null && p.skip) return { ...away(p), a: 0 };
  if (i || i == null) { const near = i === 1 || i === 2 && !S.kept.length, d = p.sd || (S.q[1]?.sd ?? -1) * -1, h = .62 * Math.min(ah, 480) * Math.min(1, 1.25 / p.asp); return flat(cx + d * W * (near ? .335 : .46), cy + ah * .05, h * p.asp, h, d * .035, { r: 18, s: .32, sb: 28, sy: 14, o: 50 - (i || 9), a: !near || S.burst ? 0 : S.info ? .4 : .76, ac: 1 }); }
  const [lw, lh] = fit(p.asp, W * (W < 1100 ? .5 : .52), ah - 10, wide1(p)), sw = sway(), [mx, my] = sw && PULLS[step1()] || [0, 0]; if (!q) return flat(cx + mx * sw, cy + my * sw, lw, lh, mx * sw * .0004, { r: 24, s: .34, sb: 40, sy: 26, o: 60, ac: 1 });
  const d = soft(0, 190, Math.hypot(q.dx, q.dy)), [hw, hh] = fit(p.asp, 210, 210), nr = S.near || 0, s = 1 - nr * .42; return flat(mix(cx + q.dx, q.x, d), mix(cy + q.dy, q.y - nr * (hh * s / 2 + 40), d), mix(lw, hw * s, d), mix(lh, hh * s, d), d * .04 * (1 - nr), { r: mix(24, 14, d), s: .36, sb: 38, sy: 22, o: 1e8, ac: 1 });
}
function spreadOut(p) { // In groups or by type: spread out
  const a = area(), b = p.bx, set = S.mode === 'set', q = S.pull; if (!b) return flat((a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2 + 30, 90 * p.asp, 90, 0, { r: 8, a: 0 }); const off = set && S.off.has(p), k = off ? .9 : 1;
  return flat(a.x0 + b[0] + (q ? q.dx : 0), a.y0 + b[1] - (set ? 0 : S.wy) + (q ? Math.max(0, q.dy) : 0), b[2] * k, b[3] * k, set ? (p.rnd[2] - .5) * .05 : 0, { r: set ? 16 : 12, s: off ? .1 : .24, sb: set ? 22 : 14, sy: set ? 12 : 6, fog: off ? .72 : 0, o: 40, ac: set ? off ? .3 : 1 : .6 });
}
function page(p) { // Viewing one item in a folder
  const a = area(), q = S.pull, i = p.oi, cy = (a.y0 + a.y1) / 2, aw = (a.x1 - a.x0) * (PH ? 1 : W < 1100 ? .8 : .74), box = l => fit(l.asp, aw, a.y1 - a.y0, PH && !drawn1(l) ? 1e9 : drawn1(l) ? (l.asp > 1.2 ? 620 : 540) : 1e9), [w, h] = box(p), lead = S.list[S.i], x = !i ? 0 : i * ((box(lead)[0] + w) / 2 + 70); if (S.burst) return flat((a.x0 + a.x1) / 2 + x, cy, w, h, 0, { a: 0 });
  return flat((a.x0 + a.x1) / 2 + x + (q ? q.dx : 0), cy + (q && !i ? Math.max(0, q.dy) : 0), w, h, 0, { r: 22, s: .3, sb: 38, sy: 24, o: 50 - Math.abs(i), a: i ? .55 : 1, ac: 1 });
}
/* ---------- Folder boxes ---------- */
const spare = mark({ id: -1, name: '', m: [], n: 0 }), cases = () => [...groups, spare], marks = () => (S.view === 'src' ? srcs.filter(s => s.n) : boxed() ? cases() : []), boxed = () => !S.burst && (S.view === 'all' || S.view === 'sort' || S.view === 'find' && !S.word); // spare: an empty box for a suggested folder that doesn't exist yet
const extra = () => S.view === 'sort' && made0(S.g), lead1 = () => (extra() ? spare : S.g); // lead1: the suggested box
const push1 = m => { if (S.tour) return tried('put', m); put(m === spare ? S.g : m); };
let belt = { k: '' };
function girth() { // Width of the Keep, Delete, Skip and New folder buttons. They widen together when a language needs more room.
  const n = W < 1040, k = `${LANG}${n}${dark}`; if (belt.k === k) return belt; const s = getComputedStyle(document.documentElement), c = document.createElement('canvas').getContext('2d'), wide = (z, L) => { c.font = `${s.getPropertyValue('--w')} ${z}px ${s.getPropertyValue('--font')}`; return Math.max(...L.map(t => c.measureText(t).width)); };
  const kw = Math.ceil(clamp(wide(n ? 15 : 16, [tr('Delete'), tr('Skip'), tr('Keep'), tr('Deselect')]) + 22, n ? 80 : 92, 138)), nw = Math.ceil(clamp(wide(15, [tr('New folder'), tr('All folders')]) + (n ? 46 : 52), n ? 104 : 118, 190));
  stage.style.setProperty('--kw', kw + 'px'); stage.style.setProperty('--nw', nw + 'px'); return belt = { k, kw, nw };
}
// With too many folders for one row, they wait at the bottom edge and come up in rows when the pointer gets close or a file is dragged down
const lead2 = () => (S.up ? null : lead1()), covers = y => !!S.up && y > (S.view === 'all' ? S.hz : H - S.dh); // lead2: the box drawn large. None while the folders are up. covers: whether raised folders are in front of this spot
function edge1(x, y) { // Whether the pointer is on the folders waiting at the bottom
  if (S.view === 'all') return !!S.big && y > S.pit.all[2] - 6 && y < S.big[1] + 6 && Math.abs(x - W / 2) < S.big[0] / 2 + 24; const g = S.view === 'sort' && !S.burst && sl && S.low2, b = lead1(); return !!g && y > H - g[2] - 14 && x > g[0] - 14 && x < g[1] + 14 && !(b && Math.abs(x - b.dx) < b.bw / 2 + 8);
}
function raise(dt) { // Whether the folders are up
  const v = S.view, on = v === 'sort' ? sl && !S.burst && !$('.low1', stage) : v === 'all' && !!S.big, q = S.pull; if (S.upv !== v || !on) { S.upv = v; S.up = S.want = S.tap = false; }
  const want = on && (S.tour ? v === 'sort' && (S.aim === 'put' || TOUR()[S.tour.i]?.at === 'folder') : q ? S.up || S.mode === 'one' && (q.y > H - dock() - 60 || q.dy > 40 && q.dy > Math.abs(q.dx) * .5) : !!S.tap || (S.up ? covers(S.py + 20) : edge1(S.px, S.py)));
  if (want !== S.want) { S.want = want; S.upt = now + (q || S.tap || S.tour ? 0 : want ? 70 : 240); } if (!S.up !== !want) { if (now >= S.upt) S.up = want; dirty = Math.max(dirty, 2); }
  const e = S.up ? 1 : 0; S.hu = still || Math.abs((S.hu || 0) - e) < .003 ? e : mix(e, S.hu || 0, Math.exp(-dt / 100)); if (S.hu !== e) dirty = 3;
}
function tiers(n, A, B, gp, most) { // How wide the boxes are and how many go in each row. A: the width of the upper rows, B: of the lowest one, between the buttons
  const c = (x, w) => Math.floor((x + gp) / (w + gp)), fits = (r, w) => c(A, w) * (r - 1) + c(B, w) >= n; let r = 2, w = 128; while (w > 82 && !fits(r, w)) { w -= 2; if (w < 92 && r < most) { r++; w = 128; } }
  const ok = fits(r, w), m = Math.round(n * B / (A * (r - 1) + B)), last = ok ? clamp(m, Math.max(1, n - c(A, w) * (r - 1)), c(B, w)) : m, out = []; for (let left = n - last, k = r - 1; k > 0; k--) { const x = Math.ceil(left / k); out.push(x); left -= x; } return { w, rows: [...out, last] }; // More than that overlap
}
function shelf(dt) { // Width and position of the boxes. The suggested one grows. The buttons at both ends only depend on the window's size, so they never move while sorting.
  if (PH) return shelfPh(dt); const snap1 = S.snap || still || S.dk == null, k = snap1 ? 1 : 1 - Math.exp(-dt / 90), r = rack(), { kw, nw } = girth(), gp = W < 1040 ? 10 : 14, all = Math.min(W - 48, 1480), l0 = (W - all) / 2, end1 = Math.max(kw * 2, W < 1200 ? 0 : kw + nw) + gp * 2, x0 = l0 + end1, x1 = l0 + all - (W < 1200 ? kw + nw + gp * 2 : end1), R = x1 - x0, best = lead2(), spare1 = extra(), L = [...groups, ...(spare1 ? [spare] : [])], n = L.length, big1 = clamp(R * .3, 216, 290), full = H - r.y + r.h1 + 6;
  S.near = (S.near || 0) + ((S.drop ? 1 : 0) - (S.near || 0)) * k; sl = groups.length > 1 && (R - big1) / groups.length - gp < 92; const to = new Map(); let dk = full;
  if (!sl) { const room = R - gp * (n - 1), bw = best ? Math.min(clamp(room * .3, 216, 290), room) : 0, w = Math.min(200, (room - bw) / Math.max(1, n - (best ? 1 : 0))); L.forEach(g => to.set(g, g === best ? { bw, bh: r.h1, bf: r.f1, by: r.y } : { bw: w, bh: Math.min(r.h, r.f + w * .40), bf: r.f, by: r.y })); }
  else {
    const { w, rows } = tiers(groups.length + 1, all, R, 10, H < 700 ? 2 : 3), f = clamp(w * .72, H < 700 ? 60 : 78, 90), h = f + w * .36, tall = h + 12, peek = H < 700 ? 48 : 62; S.dh = H - r.y + rows.length * tall + 6; S.low2 = [x0, x1, peek]; // One more place than there are folders, for a suggested one, so the others stay where they are
    if (S.up) { let i = 0; rows.forEach((c, a) => { const [u0, u1] = a < rows.length - 1 ? [l0, l0 + all] : [x0, x1], step = Math.min(w + 10, (u1 - u0 - w) / Math.max(1, c - 1)); for (let j = 0; j < c; j++, i++) if (L[i]) to.set(L[i], { bw: w, bh: h, bf: f, by: r.y - (rows.length - 1 - a) * tall, dx: (u0 + u1) / 2 + (j - (c - 1) / 2) * step }); }); if (S.mode === 'one') dk = S.dh; }
    else {
      const M = L.filter(g => g !== best), cx = (x0 + x1) / 2, half = Math.ceil(M.length / 2), row = (G, u0, u1) => { const lw = clamp((u1 - u0) / G.length * 2.3, 58, w), step = Math.min(lw * .84, (u1 - u0 - lw) / Math.max(1, G.length - 1)); G.forEach((g, j) => to.set(g, { bw: lw, bh: f + peek, bf: f, by: H + f + 2, dx: (u0 + u1) / 2 + (j - (G.length - 1) / 2) * step })); }; if (best) { to.set(best, { bw: big1, bh: r.h1, bf: r.f1, by: r.y, dx: cx }); row(M.slice(0, half), x0, cx - big1 / 2 - gp); row(M.slice(half), cx + big1 / 2 + gp, x1); } else { row(M, x0, x1); if (S.mode === 'one') dk = peek + 28; }
    }
  }
  cases().forEach((g, i) => { g.i = i; const v = to.get(g); if (!v) { g.bw = null; return; } const e = snap1 || g.bw == null ? 1 : k; for (const f in v) g[f] = mix(g[f] ?? v[f], v[f], e); }); S.dk = Math.abs(S.dk - dk) < .3 || snap1 ? dk : mix(S.dk, dk, k);
  if (!sl) { let x = (x0 + x1 - L.reduce((a, g) => a + g.bw + gp, 0) + gp) / 2; for (const g of L) { g.dx = x + g.bw / 2; x += g.bw + gp; } }
  const xs = [l0 + kw + gp, l0 + all - kw - gp - nw, l0 + all - kw, l0], key = xs.map(v => v.toFixed(1)).join(); S.kx = xs[1] + nw / 2; if (S.kk !== key) { S.kk = key; xs.forEach((v, i) => ui.style.setProperty('--k' + i, v.toFixed(1) + 'px')); ui.style.setProperty('--kb', (H - r.y).toFixed(1) + 'px'); } S.snap = false;
}
function stands(t, dt) { // Boxes move to their new places when the screen changes
  const on = boxed(), v = S.view, hid = !!$('.low1', stage); /* Makes room for naming a new folder */ S.hox = clamp(S.hox || 0, 0, S.hmax[v] || 0); for (const g of [...cases(), ...srcs]) {
    const here = g.src ? v === 'src' && g.n > 0 : on && (g !== spare || v === 'sort' && extra()), a0 = here && g.at?.[v], a = a0 && v === 'all' && S.big && S.hu ? Object.fromEntries(Object.keys(a0).map(k => [k, mix(a0[k], g.at.up[k], S.hu)])) : a0, to = here ? (v === 'sort' && PH && !S.burst ? { x: g.dx, y: g.by, w: g.bw, h: g.bh, f: g.bf, pw: g.bw * 1.5, m: 1, sx: g.dx, sy: g.by - g.bw * .555, sk: g.bw / SLAB.w * .76, ly: g.by + g.bw * .055, lw: g.lw } : v === 'sort' ? { x: g.dx, y: g.by, w: g.bw, h: g.bh, f: g.bf, pw: g.bw, m: 0, sx: g.dx, sy: g.by - g.bh + g.bw * .25, sk: g.bw * .58 / SLAB.w, ly: g.by - g.bf, lw: g.bw, nm: 1 } : a && { ...a, x: a.x - S.hox, sx: a.sx - S.hox }) : null, want1 = here && to ? (S.drop && g !== S.drop && typeof S.drop === 'object' ? .55 : 1) * (hid ? 0 : 1) : 0;
    if (to) { if (g.gf && g.geo && g.la > .02) { const k = clamp((t - g.gf.t0) / g.gf.d, 0, 1), e = g.gf.e(k), o = {}; for (const f in to) o[f] = mix(g.gf.f[f], to[f], e); g.geo = o; if (k >= 1) g.gf = null; else dirty = 3; } else { g.gf = null; g.geo = { ...to }; } g.up1 = (1 - g.sq) * 34 - g.hv * 8 - (S.drop === g ? 10 : 0); }
    else { g.gf = null; if (g.la < .02) g.flip = g.in = null; }
    g.la += (want1 - g.la) * (still ? 1 : 1 - Math.exp(-dt / 75)); if (Math.abs(want1 - g.la) > .01) dirty = Math.max(dirty, 2); else g.la = want1;
  }
}
const FACE = [[.128, .04, .122], [-.128, .06, -.14], [0, -.01, .01]]; // From the front: sideways, down, tilt
function docked(p) {
  const g = p.at || byId[p.g], b = g.geo; if (!b) return flat(W / 2, H + 60, 40 * p.asp, 40, 0, { a: 0, o: 900 }); const k = p.k, on = k >= 0, [fx, fy, r] = g.face.length < 2 ? [0, .03, -.035] : FACE[Math.max(0, k)], w = b.pw * .58, h = w / 1.15;
  const m = b.m, home = m > 0 && k < 2 ? slot(g, Math.max(0, k)) : null, X = b.x + fx * b.w, Y = b.y - b.h + h / 2 + fy * b.pw + (g.up1 || 0) * 1.5; // m: between a home screen slab (1) and a sorting box (0)
  return flat(home ? mix(X, home.x, m) : X, home ? mix(Y, home.y, m) : Y, home ? mix(w, SLAB.w * home.s, m) : w, home ? mix(h, SLAB.h * home.s, m) : h, home ? mix(r, home.rz * Math.PI / 180, m) : r, { r: Math.min(14, w * .13), a: on ? g.la * (k < 2 ? 1 - soft(.7, .98, m) : 1 - m) : 0, s: .3, sb: 9, sy: 5, o: 1000 + g.i * 150 + (on ? 3 - k : 0), ac: .7 });
}
const away = p => { const a = area(), h = Math.min(250, (a.y1 - a.y0) * .5) * Math.min(1, 1.4 / p.asp); return flat(W * .93, (a.y0 + a.y1) / 2 + (a.y1 - a.y0) * .06, h * p.asp, h, .07, { r: 14, s: .28, sb: 24, sy: 12, o: 5, ac: 1 }); }; // Where a skipped item goes: out to the right, behind the ones still waiting
const sink = p => { const o = S.sink || { x: W / 2, y: H - 80 }; return flat(o.x, o.y, 36 * p.asp, 36, 0, { r: 6, a: 0, o: 900 }); }; // Where deleted items go
/* ---------- The trash can ---------- */
// Deleted files are drawn into the can, and undoing pours them back out. The lid opens for whatever is on its way.
const lid = { a: 0, v: 0 }, steady = t => t; let canT;
function mouth(e) { // The opening of the can: a button with its icon, or just a button
  const v = $('svg', e), r = (v || e).getBoundingClientRect(), o = stage.getBoundingClientRect(); S.can = e; return { x: r.left - o.left + r.width / 2, y: r.top - o.top + r.height * (v ? .34 : .5), w: v ? r.width * .46 : Math.min(40, r.width * .5) };
}
function can1(ms) { // Screens without a Delete button get a can for as long as it takes
  clearTimeout(canT); let e = $('.can', stage); if (!e) { e = document.createElement('i'); e.className = 'rnd can'; e.ariaHidden = 'true'; e.innerHTML = ic('t'); stage.append(e); } e.classList.remove('off'); S.sink = { ...mouth(e), x: W / 2 }; canT = setTimeout(() => { e.classList.add('off'); canT = setTimeout(() => e.remove(), 260); }, ms);
}
function eaten(L, e) { // e: the button they go into, if it isn't Delete
  if (still) return; L = L.filter(p => p.tw || e && p.cur).slice(0, 60); if (!L.length) return; const t0 = performance.now(), gap = Math.min(80, 640 / L.length), ms = gap * L.length + 620; if (e) S.sink = mouth(e); else if (!S.can?.isConnected || !S.can.matches('.key')) can1(ms + 260);
  L.forEach((p, i) => { p.tw = { f: p.tw?.f || p.cur, eye: p.tw?.eye, t0: t0 + i * gap, d: 620, e: steady, toss: 1, n: i, end: () => { lid.v += 160; DROPS.gulp(S.can, i === L.length - 1); } }; }); dirty = 3; return nap(ms);
}
function poured(L) { // Undo: back out of the can
  if (still || !L.length) return; L = L.slice(0, 40); const t0 = performance.now() + 90, gap = Math.min(70, 480 / L.length); if (!S.can?.isConnected || !S.can.matches('.key')) can1(gap * L.length + 640); DROPS.gulp(S.can); L.forEach((p, i) => { if (!cast.includes(p)) cast.push(p); const done = p.tw?.toss > 0 ? 1 - clamp(p.tw.k || 0, 0, 1) : 0; p.tw = { t0: t0 + (done ? -90 - done * 600 : i * gap), d: 600, e: steady, toss: -1, n: i }; }); dirty = 3;
}
function tossed(tw, g) { // Stays where it was while the engine bends it into the can
  const k = clamp(tw.k, 0, 1), j = tw.toss > 0 ? k : (1 - k) ** 1.5; return { ...(tw.toss > 0 ? tw.f : g), o: 1e8 - tw.n, a: tw.toss < 0 && (tw.k < 0 || g.a < .01) ? 0 : 1 - soft(.9, 1, j), bend: Math.max(j, 1e-4) };
}
function bent1(g) { // What the engine needs to know about a sheet that bends
  const ux = V.mul(Q.rot(g.q, [1, 0, 0]), g.w / 2), uy = V.mul(Q.rot(g.q, [0, 1, 0]), g.h / 2), L = [[1, 1], [1, -1], [-1, 1], [-1, -1]].map(([a, b]) => project(V.add(g.p, V.add(V.mul(ux, a), V.mul(uy, b))))).filter(Boolean), x = L.map(c => c.x), y = L.map(c => c.y), o = S.sink; return [o.x, o.y, o.w || 14, g.bend, Math.min(...y), Math.max(...y), (Math.min(...x) + Math.max(...x)) / 2, Math.max(1, (Math.max(...x) - Math.min(...x)) / 2)];
}
function lids(dt) {
  const e = S.can; if (!e?.isConnected) { lid.a = lid.v = 0; return; } let to = S.drop === 'trash' ? 30 : e.matches(':hover:not(:disabled)') ? 12 : 0; if (SCENE.open) to = 48; else for (const p of cast) if (p.tw?.toss) { const k = (now - p.tw.t0) / p.tw.d; if (p.tw.toss > 0 ? k > -.2 && k < .94 : k < .5) { to = 48; break; } }
  if (Math.abs(to - lid.a) + Math.abs(lid.v) < .3) { if (lid.a === to) return; lid.a = to; lid.v = 0; } else { for (let i = 0; i < 4; i++) { lid.v += ((to - lid.a) * 460 - lid.v * 25) * dt / 4000; lid.a += lid.v * dt / 4000; if (lid.a < 0) { lid.a = 0; lid.v *= -.3; } } dirty = Math.max(dirty, 2); } e.style.setProperty('--lid', -lid.a.toFixed(1) + 'deg'); DROPS.redo(e);
}
function fan(p) { // A burst, spread out
  const a = area(), b = p.bx; return b ? flat(a.x0 + b[0], a.y0 + b[1], b[2], b[3], (p.rnd[2] - .5) * .03, { r: 16, s: .24, sb: 22, sy: 12, o: 70, ac: 1 }) : flat((a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2, 90 * p.asp, 90, 0, { a: 0 });
}
function tuck(p) { // Up to two more shots of a burst show behind its lead
  const f = front(), L = f?.ref === p.lead ? f : p.lead, g = goal(L), n = p.lead.shots.indexOf(p), on = n < 3 && (S.view === 'sort' ? L.oi === 0 || !!L.bx : L.li != null || L.oi != null);
  return { ...g, q: Q.mul(g.q, Q.axis(0, 0, 1, (n % 2 ? -.05 : .04) * (S.view === 'one' || S.view === 'sort' ? 1 : .5))), o: g.o - .0003 * n, a: on ? g.a : 0, s: g.s * .7 };
}
function goal(p) {
  if (!p.demo !== !S.demo && p.cur) return { ...p.cur, a: 0 }; // Fades out in place when the tutorial's examples come or go
  if (S.burst && (p === S.burst || p.lead === S.burst)) return fan(p); if (p.lead) return tuck(p); if (p.gone || p.bin && base1() !== 'bin') return sink(p);
  if (S.view === 'sort') return p.left ? flat(W / 2, H * .3, 70 * p.asp, 70, 0, { r: 7, a: 0, o: 5 }) : p.g ? docked(p) : p.skip < 0 ? parked(p) : S.mode === 'one' ? pileUp(p) : spreadOut(p); if (S.view === 'one' && p.oi != null && Math.abs(p.oi) < 3) return page(p);
  if (spread()) { if (p.li != null) return laid(p); const g = table(p); g.a = 0; return g; } const g = table(p); if (S.hu > .01 && S.view === 'all') g.fog = Math.max(g.fog, 0.8 * S.hu); return g; // Fades behind the raised folders
}
function troupe() { // Collects only the items on screen. Ones in motion stay until they finish.
  const out = [], tag = ++round1, add = p => { if (p && p.tg !== tag) { p.tg = tag; out.push(p); } }, one = p => { add(p); const b = p.ref || p; if (b.shots?.length > 1 && !p.g || b.shots && spread()) b.shots.slice(1, 3).forEach(add); }, v = S.view;
  if (S.burst) S.burst.shots.forEach(add);
  if (v === 'sort' || v === 'one') set1.forEach(p => { if (p.oi == null || Math.abs(p.oi) < 5) one(p); }); if (v === 'sort' && S.rail) S.rail.L.forEach(one);
  if (spread()) { const c = PG(), a = S.scroll + zat(-60, c) - FZ(), b = S.scroll + zat(H + 60, c) - FZ(); if (S.view !== 'one' || camTw) for (const p of S.list) if (p.fy + p.fh / 2 > a && p.fy - p.fh / 2 < b) one(p); }
  else { if (boxed()) groups.forEach(g => g.face.forEach(add)); if (v !== 'sort' && !busy1()) deskIn().forEach(add); }
  for (const p of cast) if (p.tg !== tag) { if (p.tw) add(p); else p.cur = null; } cast = out;
}
let trays = []; // Boxes not drawn yet in this frame
function tray(n = 1e9) { // Folder backs and shadows, up to this one, so a folder covers the files of the one before it. The glass fronts go on after everything else.
  const kk = DD / cam.F; while (trays.length && trays[0].i <= n) { const g = trays.shift(), b = g.geo, la = b ? g.la : 0; if (la < .02) continue; const y = b.y + (g.up1 || 0), tab = clamp(b.w * .10, 12, 20), top = y - b.h + b.w * .11 - tab, r = Math.min(mix(26, 18, b.m), b.w * mix(.14, .095, b.m)), c = rgb1(g.i);
    E.shadow(at(b.x, b.y - 2), cam.r, cam.u, b.w * .92 * kk, 24 * kk, 12 * kk, 20 * kk, .34 * la); E.folder(at(b.x, (top + y) / 2), cam.r, cam.u, b.w * kk, (y - top) * kk, r * kk, LK.back * la, c.map(v => mix(LK.night ? .10 : 1, v, LK.night ? .55 : .42)), .9, b.w * .42 * kk, tab * kk); }
}
const RGB = HUES.map(h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255)), rgb1 = i => RGB[(i < 0 ? 0 : i) % RGB.length];
function panes() { // Folder fronts
  const out = []; for (const g of [...cases(), ...srcs]) { const b = g.geo; if (!b) continue; const a = g.la; if (a < .02) continue; const big = S.tell && g === lead2(); out.push({ x: b.x, y: b.y - b.f / 2 + (g.up1 || 0), w: b.w, h: b.f, r: Math.min(mix(26, 18, b.m), b.w * mix(.17, .095, b.m)), c: rgb1(g.i), a, hot: Math.max(g.hv, S.drop === g ? 1 : 0, S.view === 'sort' && S.up && g === lead1() ? .5 : 0), top: mix(b.f - (big ? (S.tell[3] ? 142 : 120) : g.tall ? 90 : 68), b.f + 40, b.m) }); // Frosted from where the text starts
  } return out;
}
/* ---------- Home screen slabs ---------- */
const LEAN = 24, TILT = [-5, 3, -3, 5, -2]; // Tilt of a slab
function slot(g, n) { // The two files peeking out of a folder. They rise further on hover.
  const b = g.geo, k = b.sk, z = TILT[g.i % 5], h = g.hv; return n ? { x: b.sx + (118 + 14 * h) * k, y: b.sy - (30 + 78 * h) * k, rz: 5 - z * .5 + 3 * h, s: k * .92, rx: 6, d: 40, r: 40, rim: 14, back1: true } : { x: b.sx + (g.face.length > 1 ? 26 : 62) * k, y: b.sy + (44 - 84 * h) * k, rz: z * .5 - 1, s: k * .98, rx: 6, d: 44, r: 40, rim: 14 };
}
function face1(g, n, t) { // The image on a slab. A pale color until it arrives, then fades in.
  const p = g.face[n], q = p && (p.ref || p); if (!q) return [LK.none, null, 0]; const im = sharp(p, SLAB.w * g.geo.sk * dpr), c = g.pc[n]?.p === q ? g.pc[n] : g.pc[n] = { p: q, t0: 0 }; if (!im) return [LK.none, null, 0]; c.t0 ||= t; const k = still ? 1 : clamp((t - c.t0) / 260, 0, 1); if (k < 1) dirty = 3;
  return [LK.none, { t: im, as: q.asp, c: q.tone || LK.pale, top: drawn1(q) || q.kind === 'doc' ? 1 : 0 }, k];
}
function slabs(t) {
  const out = []; for (const g of [...groups, ...srcs]) {
    const b = g.geo; if (!b || b.m < .3 || g.la < .01) continue; const a = g.la * soft(.35, .8, b.m); if (b.sx < -b.w || b.sx > W + b.w) continue; if (g.flip && t >= g.flip.t0 + g.flip.d) g.flip = null; if (g.in && !g.in.some(x => x && t < x.t0 + x.d)) g.in = null; if (g.wait && t >= g.wait.till) g.wait = null; if (g.flip || g.in || g.wait) dirty = 3; const c = g.wait ? { ...g, ...g.wait } : g; if (g.wait) for (const n of [1, 0]) if (g.face[n]) face1(g, n, t); /* So it's there in time */
    for (const n of c.face.length > 1 || g.flip?.o.face.length > 1 ? [1, 0] : c.face.length || g.flip ? [0] : []) {
      const o = { ...SLAB, ...slot(c, n), a }, [none, im, k] = face1(c, n, t); o.t = none; o.u = im || none; o.mix = k; if (k >= 1) { o.t = im; o.mix = 0; }
      const f = g.flip, x = g.in?.[n]; if (f && t >= f.t0) { const e = clamp((t - f.t0) / f.d, 0, 1), old = face1(f.o, n, t)[1] || none; o.t = old; o.u = im || none; if (n) { o.mix = io(clamp(e * 1.9, 0, 1)); if (!g.face[1]) o.a *= 1 - o.mix; else if (!f.o.face[1]) o.a *= o.mix; } else { o.mix = 0; o.ry = 180 * setE(e); } } else if (f) { o.t = face1(f.o, n, t)[1] || none; o.u = null; o.mix = 0; if (n && !f.o.face[1]) o.a = 0; }
      if (x) { const e = clamp((t - x.t0) / x.d, 0, 1), s = setE(e); if (x.o) { for (const v of ['x', 'y', 's', 'rz', 'ry', 'rx', 'z', 'd', 'rim']) o[v] = mix(x.o[v] ?? 0, o[v] ?? 0, s); o.eye = x.o.eye * (1 - soft(.05, .18, e)); o.lid = 1 - soft(0, .16, e) * .95; if (e < .45) { o.t = x.o.t; o.u = im || none; o.mix = io(e / .45); } } else { o.y -= H * .2 * (1 - s); o.a *= soft(0, .2, e); } }
      if (o.mix >= 1) { o.t = o.u; o.mix = 0; } out.push(o);
    }
  } return out;
}
