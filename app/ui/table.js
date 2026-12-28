/* ---------- 폴더와 자리 ---------- */
const FLOOR = Q.axis(1, 0, 0, -Math.PI / 2), lie = r => Q.mul(Q.axis(0, 1, 0, r), FLOOR), TT = .075, DEEP = 44, HEAP = 200; // TT: 한 장의 두께, DEEP: 더미에서 그리는 장수, HEAP: 가운데에 펼치는 장수
const dims = p => (p.asp > 1.2 ? [2.4, 2.4 / p.asp] : p.asp > .62 ? [1.75, Math.min(2, 1.75 / p.asp)] : [1.02, 2.04]);
const SPOT = [...[0, -1, 1, -2, 2, -3, 3].map(i => [i * 3.35, -5]), [-8.4, .1], [8.4, .1], [-8.4, 4.5], [8.4, 4.5], [-12, .1], [12, .1], [-12, 4.5], [12, 4.5], [-13.4, -5]]; // 가운데 더미의 뒤 일곱 자리와 양옆
const PG = () => ({ w: W / 96, p: Math.PI / 2 }), zat = (y, c) => { const F = H / 2 / Math.tan(.19), v = y - H / 2; return v * c.w * F / W / (Math.sin(c.p) * F + v * Math.cos(c.p)); }; // 펼친 폴더: 화면 높이(px)를 상 위의 자리로
const stage = $('.stage'), cv = $('#c'), ui = $('#ui'), tags = $('#tags'), bar = $('.find'), word = $('.find input'), still = matchMedia('(prefers-reduced-motion: reduce)').matches;
let W = 1, H = 1, dpr = 1, cam = {}, camTw = null, now = 0, dirty = 2, drawn = [], cast = [], round1 = 0, dn = null, sl = false, pan = false; // cast: 지금 화면에서 다루는 항목, sl: 아래 폴더 줄을 옆으로 넘기는지, pan: 정리 화면의 글과 단추를 오른쪽 칸에 두는 넓은 창
const heap = { x: 0, z: 2.6, r: 3.5 }, thick = n => TT * (n <= DEEP ? n : DEEP + 13 * Math.log(n / DEEP)); // 많이 담긴 폴더는 완만하게 높아진다
const mark = m => { Object.assign(m, { vis: null, th: null, tb: null, tw2: 0, hv: 0, sq: 1, sv: 0, la: 0, ds: 1, show: [], high: 0, up: TT }); for (const k of ['dx', 'dy', 'x', 'z']) m[k] ??= 0; const e = m.el = document.createElement('button'); e.className = 'tag'; e.style.pointerEvents = 'none'; e.addEventListener('click', () => choose(m)); tags.append(e); return m; };
function room(v) { const f = v === 'find'; return { w: W - 72, y0: f ? 138 : 96, y1: H - (f ? 34 : S.n ? 116 : 96) }; } // 글과 단추를 뺀 자리
const box3 = m => [-1.25, 1.25].flatMap(x => [[m.x + x, 0, m.z + 1, 0], [m.x + x, m.high, m.z - 1, 0], [m.x + x, m.high, m.z + 1, 0]]).concat([[m.x, 0, m.z + 1.02, 30]]); // 마지막은 이름이 들어갈 자리
function frameIn(pts, R, max) { // 모두 자리 안에 들어오는 가장 가까운 거리
  const F = H / 2 / Math.tan(.19), pitch = .8, s = Math.sin(pitch), c = Math.cos(pitch); let d = 30, x, a, b;
  for (let i = 0; i < 16; i++) { x = 0; a = 1e9; b = -1e9; for (const [px, py, pz, pad] of pts) { const k = F / Math.max(1, d - py * s - pz * c), y = (pz * s - py * c) * k; x = Math.max(x, Math.abs(px) * k); a = Math.min(a, y); b = Math.max(b, y + pad); } d = Math.max(F / max, d * Math.max(2 * x / R.w, (b - a) / (R.y1 - R.y0))); }
  return { t: [0, 0, 0], pitch, d, fov: .38, oy: (R.y0 + R.y1) / 2 - H / 2 - (a + b) / 2, k: F / d };
}
function rows(l, c, z, dx) { for (let i = 0; i < l.length; i += c) { const r = l.slice(i, i + c); z += Math.max(...r.map(m => m.high)) * .97 + 1; r.forEach((m, j) => { m.x = (j - (r.length - 1) / 2) * dx; m.z = z; }); z += 1.95; } }
function widest(l, z, dx, R, extra, max) { let best = null; for (let c = Math.min(l.length, 2); c <= l.length; c++) { rows(l, c, z, dx); const f = frameIn([...l.flatMap(box3), ...extra], R, max), v = f.k * (1 - .14 * ((c - l.length % c) % c) / c); if (!best || v > best.v * 1.01) best = { c, f, v }; } if (best) rows(l, best.c, z, dx); return best?.f; } // 크게 보이면서 마지막 줄이 비지 않는 칸 수를 고른다
function seats(few) { // 창의 모양과 폴더 수에 맞춰 폴더와 더미, 저장 위치를 놓는다
  const R = room('all'), many = groups.length > SPOT.length, tall = many || R.w / (R.y1 - R.y0) < 1.3, r = 3.5 * few, edge = z => [-1, 1].flatMap(k => [[k * (r * 1.25 + 1.2), 0, z + r * .82 + 1, 0], [k * r, 1, z - r * .82 - .6, 0]]); let f; Object.assign(heap, { r, z: 2.6 });
  if (!S.n) f = widest(groups, 0, 3.7, R, [], 80); else if (tall) { heap.z = 0; f = widest(groups, r * .82 + 1.4, 3.7, R, edge(0), 80); }
  else { // 높은 더미는 뒤쪽에
    if (groups.some(g => g.spot == null)) { const hi = [...groups].sort((a, b) => b.n - a.n).slice(0, 7), used = new Set(groups.map(g => g.spot)), all = SPOT.map((_, i) => i); groups.forEach(g => { if (g.spot != null) return; g.spot = (hi.includes(g) ? all : [...all.slice(7), ...all.slice(0, 7)]).find(i => !used.has(i)); used.add(g.spot); }); }
    groups.forEach(g => { [g.x, g.z] = SPOT[g.spot]; }); f = frameIn([...groups.flatMap(box3), ...edge(heap.z)], R, 80);
  }
  f ||= frameIn(edge(heap.z), R, 80); S.cams = { first: S.cams?.first, all: f, find: frameIn([...groups.flatMap(box3), ...(S.n || !groups.length ? edge(heap.z) : [])], room('find'), 80), src: widest(srcs.filter(s => s.n), 0, 3.9, R, [], 92) || f };
}
function pileOf(m, key) { m.n = m.m.length; m.high = thick(m.n); m.m.forEach(p => { p[key] = -1; }); m.show = m.m.slice(-DEEP); m.show.forEach((p, i) => { p[key] = i; }); m.up = m.show.length ? m.high / m.show.length : TT; }
function index() { // 항목이 어디에 담겨 있는지 한 번 훑어 다시 센다
  S.ver++; const L = []; let nb = 0; groups.forEach((g, i) => { g.i = i; g.m = []; }); srcs.forEach(s => { s.m = []; });
  for (const p of items) { if (p.lead || p.gone) continue; if (p.bin) { nb++; continue; } if (p.g) { byId[p.g].m.push(p); p.refs?.forEach(q => byId[q.g].m.push(q)); } else if (!p.out) L.push(p); }
  groups.forEach(g => { g.m.sort((a, b) => a.seq - b.seq); pileOf(g, 'k'); }); L.sort((a, b) => a.rnd[5] - b.rnd[5]); S.n = L.length; S.nb = nb; S.loose = L;
  L.forEach(p => { p.s = srcs.find(s => s.id === p.sp[0].s); p.s?.m.push(p); p.hs = false; }); srcs.forEach(s => pileOf(s, 'k'));
  const few = .42 + .58 * Math.sqrt(Math.min(1, S.n / 170)); seats(few); S.heap = L.slice(0, HEAP); S.heap.forEach((p, i) => {
    p.hs = true; const a = p.rnd[0] * 6.283, d = heap.r * p.rnd[1] ** .62; p.hx = Math.cos(a) * d * 1.25; p.hz = heap.z + Math.sin(a) * d * .82; p.hr = (p.rnd[2] - .5) * 2.4;
    let y = .02; for (let k = 0; k < i; k++) { const q = S.heap[k]; if (Math.hypot(q.hx - p.hx, q.hz - p.hz) < 1.15) y = Math.max(y, q.hy + .042); } p.hy = Math.min(y, 1.15);
  });
}

/* ---------- 눈의 위치 ---------- */
function look(c) { const q = Q.mul(Q.axis(0, 1, 0, c.yaw || 0), Q.axis(1, 0, 0, -(c.pitch || 0))), b = Q.rot(q, [0, 0, 1]); return { ...c, q, r: Q.rot(q, [1, 0, 0]), u: Q.rot(q, [0, 1, 0]), b, eye: V.add(c.t, V.mul(b, c.d)), F: H / 2 / Math.tan(c.fov / 2), ox: 0, oy: c.oy || 0 }; }
const project = p => { const v = V.sub(p, cam.eye), z = -V.dot(v, cam.b); return z < .05 ? null : { x: W / 2 + V.dot(v, cam.r) * cam.F / z, y: H / 2 + cam.oy - V.dot(v, cam.u) * cam.F / z, k: cam.F / z, z }; };
const DD = 20, at = (x, y) => { const k = DD / cam.F; return V.add(cam.eye, V.add(V.add(V.mul(cam.r, (x - W / 2) * k), V.mul(cam.u, -(y - H / 2 - cam.oy) * k)), V.mul(cam.b, -DD))); };
const flat = (x, y, w, h, rot = 0, o = {}) => { const k = DD / cam.F; return { p: at(x, y), q: rot ? Q.mul(cam.q, Q.axis(0, 0, 1, -rot)) : cam.q, w: w * k, h: h * k, r: (o.r ?? 0) * k, a: o.a ?? 1, s: o.s || 0, sb: (o.sb || 0) * k, so: V.mul(cam.u, -(o.sy || 0) * k), fog: o.fog || 0, sh: o.sh ?? 1, o: o.o || 0 }; };
const fit = (a, w, h, max = 1e9) => { let x = Math.min(w, max), y = x / a; if (y > h) { y = h; x = y * a; } return [x, y]; };
const base1 = () => (S.view === 'one' ? S.back : S.view), spread = () => { const v = base1(); return v === 'group' || v === 'bin' || v === 'find' && !!S.word; }, lay = () => S.view === 'all' || S.view === 'src' || S.view === 'first' || S.view === 'find' && !S.word;
function camera() {
  if (S.view === 'first') return { ...S.cams.first, yaw: S.sv + S.yx * .03 }; const k = H / 2 / Math.tan(.19) / W;
  if (spread()) { const c = PG(); return { t: [0, 0, S.scroll], yaw: 0, pitch: c.p, d: c.w * k, fov: .38, oy: 0 }; }
  if (lay()) return { ...S.cams[S.view], yaw: S.sv + S.yx * .03 }; return { t: [0, 0, 0], yaw: 0, pitch: .8, d: 26.4 * Math.max(1, W / H / 1.72) * k, fov: .38, oy: 8 };
}

/* ---------- 상 위: 쌓인 폴더, 더미, 저장 위치 ---------- */
const foot = m => { if (m.ftn !== S.ver) { m.ftn = S.ver; const top = i => (m.n ? Math.max(...m.show.map(p => dims(p)[i])) : 9); m.ftw = Math.min(1, top(0) / 2.4); m.fth = Math.min(1, top(1) / 1.8); } return m.ftw; }; // 더미에서 가장 넓은 항목과 가장 긴 항목. 그림자의 크기로 쓴다
const far = (x, z) => -Math.hypot(x - cam.eye[0], cam.eye[1], z - cam.eye[2]) * 1000, edgeOf = (m, k) => 1 - .16 * soft(5, 0, k) * soft(0, 3, m.show.length - 1 - k);
function pile(m, p) { const [w, h] = dims(p), up = m.up * m.sq * (1 + m.hv * 1.5), k = Math.max(0, p.k); return { p: [m.x + (p.rnd[0] - .5) * .1, .03 + k * up, m.z + (p.rnd[1] - .5) * .1], q: lie((p.rnd[2] - .5) * .1), w, h, r: .1, a: p.k < 0 ? 0 : 1, s: .34, sb: .1, so: [.03, -up * .9, .05], fog: 0, sh: edgeOf(m, k), o: far(m.x, m.z) + k }; }
function table(p) {
  const src = S.view === 'src', f = S.view === 'first'; if (p.g) { const g = pile(byId[p.g], p); if (src || f) g.a = 0; return g; }
  if (p.out || !src && !p.hs || src && !p.s) return { p: [0, p.out ? 2.4 : .6, heap.z], q: lie(p.rnd[2] - .5), w: 2, h: 2 / p.asp, r: .1, a: 0, s: 0, sb: .16, so: [0, 0, 0], fog: 0, sh: 1, o: 0 };
  if (src) return pile(p.s, p); const [w, h] = dims(p), up = p === S.hovp ? .5 : 0;
  return { p: [p.hx, p.hy + up, p.hz], q: lie(up ? p.hr * .8 : p.hr), w, h, r: .1, a: f && S.fs !== 'read' ? 0 : 1, s: .3, sb: .16 + up * .3, so: [.05, -.03 - up * .5, .08 + up * .3], fog: 0, sh: 1, o: far(0, heap.z) + p.hy * 20 + p.rnd[5] * .1 };
}

/* ---------- 펼친 폴더 ---------- */
let flowKey = '', flowY = 0;
function flow(list, w, rh, gap, lh) { // 날이 바뀌는 항목이 있는 줄에는 날짜가 들어갈 자리(lh)를 둔다. 목록이나 너비가 바뀔 때만 다시 놓는다
  const key = [S.listV, w.toFixed(3), rh].join(); if (key === flowKey) return flowY; flowKey = key; let y = 0, i = 0; S.fw = w;
  while (i < list.length) {
    let s = 0, j = i; while (j < list.length && (!s || s * rh + (j - i) * gap < w)) s += list[j++].asp; let h = (w - (j - i - 1) * gap) / s; if (j >= list.length && h > rh * 1.1) h = rh; h = Math.min(h, rh * 1.5); if (list.slice(i, j).some(p => p.mk)) y += lh;
    let x = 0; const first = !i; for (; i < j; i++) { const p = list[i]; p.fx = x + p.asp * h / 2; p.fy = y + h / 2; p.fw = p.asp * h; p.fh = h; x += p.fw + gap; } y += h + gap; if (first && j >= list.length) S.fw = Math.min(w, x - gap);
  }
  return flowY = y;
}
function spreadIn() { const few = S.list.length < 4, c = PG(), px = c.w / W, n = flow(S.list, (W - 68) * px, few ? 4 : S.list.length < 10 ? 3.1 : 2.4, 14 * px, 34 * px); S.y0 = zat(106, c); S.max = Math.max(0, n + S.y0 - zat(H - 40 - (base1() === 'bin' ? 72 : 0), c)); S.scroll = clamp(S.scroll, 0, S.max); }
const FZ = () => S.y0 || 0; // 첫 줄의 자리
const laid = p => { const up = p === S.hovp && S.view !== 'one' ? .3 : 0, out = S.view === 'one'; return { p: [p.fx - S.fw / 2, .03 + p.rnd[1] * .02 + up, p.fy + FZ()], q: FLOOR, w: p.fw, h: p.fh, r: .1, a: out ? 0 : 1, s: .26, sb: .16 + up * .4, so: [.05, -.01 - up, .09 + up * .5], fog: 0, sh: 1, o: up ? 1 : (p.li % 4096) * .0002 }; };

/* ---------- 정리 화면: 하나씩, 묶어서, 종류별 ---------- */
const MODE = [['one', '하나씩'], ['set', '묶어서'], ['kind', '종류별']], PAN = 340; // PAN: 넓은 창에서 글과 단추가 놓이는 오른쪽 칸
const dock = () => (S.view === 'sort' ? 172 : 0), base = () => dock() + 22; // base: 카드의 아래 끝
function area() { // 항목이 놓이는 자리
  const sort = S.view === 'sort', wall = sort && S.mode === 'kind', side1 = Math.max(34, W * .1); if (S.burst) return { x0: pan && sort ? 34 : side1, x1: W - (pan && sort ? PAN + 58 : side1), y0: 118, y1: H - (pan && sort ? dock() + 22 : base() + S.cardH + 26) };
  if (pan && sort) return { x0: 34, x1: W - PAN - 58, y0: wall ? 136 : 96, y1: H - dock() - 22 }; const side = wall || W < 1100 ? 60 : 210; return { x0: side, x1: W - side, y0: wall ? 146 : !sort ? (B.os === 'win' && side < 200 ? 84 : 34) : 104, y1: H - base() - S.cardH - 26 };
}
const wide1 = p => (!drawn1(p) ? 1e9 : p.asp > 1.8 ? 600 : p.asp > 1.2 ? 500 : 430);
function pack(list, w, h, gap, cap) { // 줄마다 길이가 비슷하게 나누고, 자리에 들어가는 가장 큰 높이를 쓴다
  const n = list.length, sum = (a, b) => list.slice(a, b).reduce((q, p) => q + p.asp, 0); let best = null; const most1 = n > 24 ? 0 : 4;
  const cuts = (at, k) => (k === 1 ? [[n]] : Array.from({ length: Math.max(0, n - at - k + 1) }, (_, i) => at + i + 1).flatMap(e => cuts(e, k - 1).map(c => [e, ...c])));
  const even = k => [Array.from({ length: k }, (_, i) => Math.round((i + 1) * n / k))]; // 장수가 많으면 줄마다 고르게 나눈다
  for (let k = 1; k <= Math.min(n, most1 || 12); k++) for (const c of most1 ? cuts(0, k) : even(k)) { const rh = Math.min(cap, (h - (k - 1) * gap) / k, ...c.map((e, i) => (w - (e - (c[i - 1] || 0) - 1) * gap) / sum(c[i - 1] || 0, e))), l = c.map((e, i) => sum(c[i - 1] || 0, e)), v = rh * (1 - .12 * (Math.max(...l) - Math.min(...l)) / Math.max(...l)); if (!best || v > best.v) best = { v, c, rh }; }
  const { c, rh } = best; let y = (h - c.length * (rh + gap) + gap) / 2, a = 0; return c.flatMap(e => { const row = list.slice(a, e); let x = (w - row.reduce((q, p) => q + p.asp * rh + gap, -gap)) / 2; a = e; const o = row.map(p => { const b = [x + p.asp * rh / 2, y + rh / 2, p.asp * rh, rh]; x += p.asp * rh + gap; return b; }); y += rh + gap; return o; });
}
let set1 = [], wallKey = '';
function place() { // 앞에 놓인 항목의 차례(oi)와 펼친 자리(bx)
  set1.forEach(p => { p.oi = null; p.bx = null; }); set1 = []; const put = (p, oi, bx) => { p.oi = oi; p.bx = bx; set1.push(p); }, sort = S.view === 'sort';
  if (S.burst) { const a = area(), L = [...S.burst.shots].sort((a, b) => a.t - b.t || a.id - b.id), c = pack(L, a.x1 - a.x0, Math.max(80, a.y1 - a.y0), 16, 300); L.forEach((p, i) => put(p, null, c[i])); if (S.view !== 'one') return; }
  if (S.view === 'one') { for (let i = Math.max(0, S.i - 4); i < Math.min(S.list.length, S.i + 5); i++) { const p = S.list[i]; put(p, i - S.i, p.bx); } return; } if (!sort) return;
  if (S.mode === 'one') { for (let i = 0; i < Math.min(6, S.q.length); i++) put(S.q[i], i, null); return; }
  const a = area(), w = a.x1 - a.x0; if (S.mode === 'set') { const c = S.cur, h = Math.max(80, a.y1 - a.y0), key = `${w}/${h}`; if (c) { if (c.key !== key) { c.key = key; c.at = pack(c.m, w, h, 18, 300); } c.m.forEach((p, i) => put(p, null, c.at[i])); } return; }
  const key = `${S.wallV}/${w}`, L = S.wall; if (key !== wallKey) { wallKey = key; S.wallY = wallUp(L, w); } S.wmax = Math.max(0, S.wallY - (H - (pan ? dock() + 8 : base() + S.cardH + 16) - a.y0)); S.wy = clamp(S.wy, 0, S.wmax);
  const y0 = S.wy - a.y0 - 260, y1 = S.wy + H; for (const p of L) if (p.wx[1] > y0 && p.wx[1] - p.wx[3] < y1) put(p, null, p.wx);
}
function wallUp(L, w) { // 종류별로 모두 펼치기
  const gap = 18; let y = 6;
  if (L[0] && doc(L[0])) { // 글과 문서는 너비를 맞춰 세로 줄로
    const long = L[0].asp > 1.9, n = Math.max(2, Math.round(w / (long ? 330 : 256))), cw = (w - (n - 1) * gap) / n, used = Math.min(n, L.length), x0 = (w - used * cw - (used - 1) * gap) / 2, c = Array(used).fill(6);
    for (const p of L) { const k = c.indexOf(Math.min(...c)), h = cw / p.asp; p.wx = [x0 + k * (cw + gap) + cw / 2, c[k] + h / 2, cw, h]; c[k] += h + gap; } return Math.max(...c);
  }
  const rh = 176; let i = 0; while (i < L.length) { // 사진은 높이를 맞춰 가로 줄로
    let s = 0, j = i; while (j < L.length && (!s || (s + L[j].asp) * rh + (j - i) * gap <= w * 1.04 || j - i < 2 && s + L[j].asp < 3.7)) s += L[j++].asp; const h = Math.min((w - (j - i - 1) * gap) / s, j < L.length ? rh * 1.3 : rh); let x = (w - s * h - (j - i - 1) * gap) / 2;
    for (; i < j; i++) { const p = L[i]; p.wx = [x + p.asp * h / 2, y + h / 2, p.asp * h, h]; x += p.asp * h + gap; } y += h + gap; }
  return y;
}
function pileUp(p) { // 하나씩: 맨 앞은 온전히, 다음 것들은 뒤에 비스듬히
  const a = area(), i = p.oi, cx = (a.x0 + a.x1) / 2, cy = (a.y0 + a.y1) / 2, aw = (a.x1 - a.x0) * (pan ? .86 : 1), ah = Math.max(60, a.y1 - a.y0), q = S.pull, n = Math.min(i ?? 9, 4), [lw, lh] = S.p ? fit(S.p.asp, aw, ah * .97, wide1(S.p)) : [200, 200];
  if (n) { const d = n % 2 ? 1 : -1, [w, h] = fit(p.asp, aw * .74, ah * .8, wide1(p) * .86); return flat(cx + d * (lw + w) / 2 * .17 * (1 + n * .12), cy + ((p.rnd[1] - .5) * .1 - .02 * n) * ah, w, h, d * (.035 + .07 * p.rnd[2]), { r: 10, s: .26, sb: 22, sy: 8, o: 50 - n, a: n > 3 || S.burst ? 0 : 1, sh: 1 - .015 * n, fog: S.info ? .5 : .12 }); }
  if (!q) return flat(cx, cy, lw, lh, 0, { r: 12, s: .34, sb: 40, sy: 16, o: 60 });
  const d = soft(0, 190, Math.hypot(q.dx, q.dy)), [hw, hh] = fit(p.asp, 210, 210), nr = S.near || 0, s = 1 - nr * .42; return flat(mix(cx + q.dx, q.x, d), mix(cy + q.dy, q.y - nr * (hh * s / 2 + 40), d), mix(lw, hw * s, d), mix(lh, hh * s, d), d * .04 * (1 - nr), { r: 12, s: .36, sb: 38, sy: 20, o: 1e8 });
}
function spreadOut(p) { // 묶어서, 종류별: 펼쳐 놓기
  const a = area(), b = p.bx, set = S.mode === 'set', q = S.pull; if (!b) return flat((a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2 + 30, 90 * p.asp, 90, 0, { r: 8, a: 0 }); const off = set && S.off.has(p), k = off ? .9 : 1;
  return flat(a.x0 + b[0] + (q ? q.dx : 0), a.y0 + b[1] - (set ? 0 : S.wy) + (q ? Math.max(0, q.dy) : 0), b[2] * k, b[3] * k, set ? (p.rnd[2] - .5) * .05 : 0, { r: 8, s: off ? .1 : .24, sb: set ? 20 : 14, sy: set ? 8 : 5, fog: off ? .72 : 0, o: 40 });
}
function page(p) { // 폴더 안의 항목 하나를 볼 때
  const a = area(), q = S.pull, i = p.oi, cy = (a.y0 + a.y1) / 2, aw = a.x1 - a.x0, box = l => fit(l.asp, aw, a.y1 - a.y0, drawn1(l) ? (l.asp > 1.2 ? 620 : 540) : 1e9), [w, h] = box(p), lead = S.list[S.i], x = !i ? 0 : i * ((box(lead)[0] + w) / 2 + 70); if (i && S.info || S.burst) return flat((a.x0 + a.x1) / 2 + x, cy, w, h, 0, { a: 0 });
  return flat((a.x0 + a.x1) / 2 + x + (q ? q.dx : 0), cy + (q && !i ? Math.max(0, q.dy) : 0), w, h, 0, { r: 10, s: .26, sb: 34, sy: 14, o: 50 - Math.abs(i), fog: i ? .55 : 0 });
}
const UN = 26, TILT = .6; // 상 한 단위를 아래 줄에서 몇 px로 볼지, 내려다보는 각도
function shelf(dt) {
  const k = 1 - Math.exp(-dt / 90), n = groups.length, goal = S.drop && S.drop !== 'new' ? S.drop : S.g; S.near = (S.near || 0) + ((S.drop ? 1 : 0) - (S.near || 0)) * k; sl = (W - 160) / n < 66; S.slot = sl ? 88 : Math.min(150, (W - 160) / n); if (S.slotW !== S.slot) { S.slotW = S.slot; tags.style.setProperty('--slot', `${Math.floor(S.slot) - 10}px`); groups.forEach(g => { g.tw2 = 0; }); } const total = S.slot * n; S.dmax = Math.max(0, total + 108 - W);
  if (sl) { if (S.pull && S.pull.y > H - dock() - 20) S.dox += (S.pull.x < 60 ? -.5 : S.pull.x > W - 140 && S.pull.x < W - 80 ? .5 : 0) * dt; else if (!S.free && S.g && !made0(S.g)) S.dox += (S.slot * (S.g.i + .5) + 16 - (W - 60) / 2 - S.dox) * k; S.dox = clamp(S.dox, 0, S.dmax); }
  const x0 = sl ? 16 - S.dox : (W - total - 92) / 2; groups.forEach((g, i) => { g.i = i; const t = goal === g ? 1.42 : S.hov === g && !S.drop ? 1.2 : 1; g.ds += (t - g.ds) * k; g.dx = x0 + S.slot * (i + .5); g.dy = H - 60 - (g.ds - 1) * 16; }); S.plusX = sl ? W - 46 : x0 + total + 50; stage.classList.toggle('sl', sl);
}
function docked(p) { const g = byId[p.g], kk = DD / cam.F, u = UN * g.ds * kk, k = Math.max(0, p.k), [w, h] = dims(p), q = Q.mul(cam.q, Q.axis(1, 0, 0, TILT - Math.PI / 2)), n = Q.rot(q, [0, 0, 1]), th = Math.min(1.15, 52 / g.show.length) * g.ds * g.sq * kk; return { p: V.add(at(g.dx + (p.rnd[0] - .5) * 2, g.dy + (p.rnd[1] - .5) * 1.5), V.mul(n, k * th)), q: Q.mul(q, Q.axis(0, 0, 1, (p.rnd[2] - .5) * .12)), w: w * u, h: h * u, r: .1 * u, a: p.k < 0 ? 0 : 1, s: .3, sb: 3 * kk, so: V.mul(n, -th), fog: 0, sh: edgeOf(g, k), o: 1000 + g.i * 150 + k }; }
const sink = p => { const o = S.sink || { x: W / 2, y: H - 80 }; return flat(o.x, o.y, 36 * p.asp, 36, 0, { r: 6, a: 0, o: 900 }); }; // 지울 항목이 들어가는 단추의 자리
function fan(p) { // 연사 펼치기
  const a = area(), b = p.bx; return b ? flat(a.x0 + b[0], a.y0 + b[1], b[2], b[3], (p.rnd[2] - .5) * .03, { r: 8, s: .24, sb: 20, sy: 8, o: 70 }) : flat((a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2, 90 * p.asp, 90, 0, { a: 0 });
}
function tuck(p) { // 연사의 나머지 장면은 대표 뒤에 두 장까지 겹쳐 보인다
  const f = front(), L = f?.ref === p.lead ? f : p.lead, g = goal(L), n = p.lead.shots.indexOf(p), on = n < 3 && (S.view === 'sort' ? L.oi === 0 || !!L.bx : L.li != null || L.oi != null);
  return { ...g, q: Q.mul(g.q, Q.axis(0, 0, 1, (n % 2 ? -.05 : .04) * (S.view === 'one' || S.view === 'sort' ? 1 : .5))), o: g.o - .0003 * n, a: on ? g.a : 0, s: g.s * .7 };
}
function goal(p) {
  if (p.demo) return specimen(p); if (S.burst && (p === S.burst || p.lead === S.burst)) return fan(p); if (p.lead) return tuck(p); if (p.gone || p.bin && base1() !== 'bin') return sink(p);
  if (S.view === 'sort') return p.g ? docked(p) : S.mode === 'one' ? pileUp(p) : spreadOut(p); if (S.view === 'one' && p.oi != null && Math.abs(p.oi) < 3) return page(p);
  if (spread()) { if (p.li != null) return laid(p); const g = table(p); g.a = 0; return g; } return table(p);
}
function troupe() { // 지금 화면에 나올 항목만 모은다. 움직이던 것은 끝날 때까지 남긴다
  const out = [], tag = ++round1, add = p => { if (p && p.tg !== tag) { p.tg = tag; out.push(p); } }, one = p => { add(p); const b = p.ref || p; if (b.shots?.length > 1 && !p.g || b.shots && spread()) b.shots.slice(1, 3).forEach(add); }, v = S.view;
  if (v === 'first' && S.fs !== 'read') flags.forEach(m => m.m.forEach(add)); if (S.burst) S.burst.shots.forEach(add);
  if (v === 'sort' || v === 'one') set1.forEach(p => { if (p.oi == null || Math.abs(p.oi) < 5) one(p); });
  if (spread()) { const c = PG(), a = S.scroll + zat(-60, c) - FZ(), b = S.scroll + zat(H + 60, c) - FZ(); if (S.view !== 'one' || camTw) for (const p of S.list) if (p.fy + p.fh / 2 > a && p.fy - p.fh / 2 < b) one(p); }
  else { if (v !== 'src' && v !== 'first') groups.forEach(g => g.show.forEach(add)); if (v === 'src') srcs.forEach(s => s.show.forEach(add)); else if (v !== 'sort' && (v !== 'first' || S.fs === 'read')) S.heap.forEach(add); }
  for (const p of cast) if (p.tg !== tag) { if (p.tw) add(p); else p.cur = null; } cast = out;
}
function tray() { // 아래 폴더 줄의 바탕과 그림자
  const kk = DD / cam.F, q = Q.mul(cam.q, Q.axis(1, 0, 0, TILT - Math.PI / 2)), a = Q.rot(q, [1, 0, 0]), b = Q.rot(q, [0, 1, 0]); if (S.mode === 'kind') E.solid(at(W / 2, H - dock() / 2 + 2), cam.r, cam.u, (W + 8) * kk, (dock() + 4) * kk, 0, 1, [.918, .922, .93]);
  for (const g of groups) { const u = UN * g.ds * kk, h = Math.min(1, g.n / 40); if (g.dx < -80 || g.dx > W + 80) continue; E.shadow(at(g.dx + 5 + h * 5, g.dy + 2), a, b, 2.4 * u * foot(g), 1.8 * u * g.fth, .3 * u, (.35 + h * .4) * u, .2); }
}
function under() {
  const ux = [1, 0, 0], uy = Q.rot(FLOOR, [0, 1, 0]), on = lay(), src = S.view === 'src';
  for (const m of [...groups, ...srcs, ...flags]) { const t = on && (S.view === 'first' || m.pk ? m.pk && seen(m) : m.src ? src && m.n : !src) ? 1 : 0; m.sa = (m.sa ?? 0) + (t - (m.sa ?? 0)) * .14; if (Math.abs(t - m.sa) > .01) dirty = Math.max(dirty, 2); if (m.sa < .02 || S.view === 'sort') continue; const h = m.high * m.sq * (1 + m.hv * 1.5); E.shadow([m.x + .12 + h * .16, 0, m.z + .14 + h * .1], ux, uy, 2.3 * foot(m) + h * .1, 1.75 * m.fth + h * .1, .3, .22 + h * .2, .2 * m.sa); E.shadow([m.x + .3 + h * .3, 0, m.z + .3 + h * .16], ux, uy, 2.5 * m.ftw, 2 * m.fth, .6, .9 + h * .4, .12 * m.sa); }
  if (on && !src && S.n && (S.view !== 'first' || S.fs === 'read')) E.shadow([.2, 0, heap.z + .3], ux, uy, heap.r * 2.3, heap.r * 1.6, 3, 1.4, .14 * Math.min(1, S.n / 60));
}
