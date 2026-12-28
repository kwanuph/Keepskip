/* ---------- 움직임 ---------- */
function change(fn, o = {}) { // fn에서 상태를 바꾸면, 지금 자리에서 새 자리로 옮겨 간다
  const t0 = performance.now(), L = cast.filter(p => p.cur && !p.tw?.fly), c = cam.eye ? { ...cam } : null, at = p => (p.g && p.k >= 0 && boxed() ? p.g + '/' + p.k : ''), was = L.map(at), B1 = cases().map(g => [g, g.geo && g.la > .02 ? g.geo : null]); fn(); if (still) { cast.forEach(p => { p.tw = null; }); camTw = null; dirty = 3; return; }
  B1.forEach(([g, f]) => { g.gf = f && { f, t0, d: o.dur || 720, e: o.e || io }; }); L.forEach((p, i) => { if (was[i] && was[i] === at(p)) { p.tw = null; return; } /* 상자에 꽂힌 채로 상자와 함께 움직인다 */ p.tw = { f: p.cur, t0: t0 + (o.delay ? o.delay(p) : 0), d: o.dur || 720, e: o.e || io, top: o.top === p }; }); if (c && !o.keep) camTw = { f: c, t0, d: o.dur || 720, e: o.e || io }; S.enter = { till: t0 + 260, from: o.from, d: o.dur || 720 }; dirty = 3;
}
const nudge = p => { if (p?.cur && !p.tw && !still) p.tw = { f: p.cur, t0: now, d: 240, e: outQ }; };
function blend(f, g, tw) {
  const k = clamp(tw.k, 0, 1), t = tw.e(k), m = (n, e = t) => mix(f[n] ?? 0, g[n] ?? 0, e), fly = tw.fly, es = fly ? outQ(Math.min(1, k / .62)) : t, ep = fly ? io(clamp((k - .04) / .96, 0, 1)) : t; let p = V.mix(f.p, g.p, ep), q = Q.slerp(f.q, g.q, fly ? io(clamp((k - .2) / .8, 0, 1)) : t);
  if (fly) { p = V.add(p, V.mul(cam.u, Math.sin(k * Math.PI) * 60 * DD / cam.F)); q = Q.mul(q, Q.axis(0, 0, 1, Math.sin(k * Math.PI) * .13 * Math.sign(f.p[0] - g.p[0] || 1))); }
  return { p, q, w: m('w', es), h: m('h', es), r: m('r', es), a: fly ? 1 : g.a < .01 ? f.a * (1 - (tw.toss ? soft(.7, 1, k) : soft(0, .5, t))) : f.a < .01 ? g.a * soft(.35, 1, t) : m('a'), s: fly ? mix(.3, g.s, ep) : m('s'), sb: m('sb', es), so: V.mix(f.so, g.so, t), fog: m('fog'), sh: m('sh'), ac: m('ac'), o: fly && k < .97 || tw.top && k < .8 || tw.toss ? 1e8 : g.o };
}
function fall(p, gap) { if (still) return; const g = goal(p); p.tw = { f: { ...g, p: V.add(g.p, [(p.rnd[0] - .5) * 2, 3 + p.rnd[2] * 3, 0]), a: 0, q: Q.mul(g.q, Q.axis(.3, .2, 1, (p.rnd[3] - .5) * 1.6)) }, t0: performance.now() + p.rnd[1] * gap, d: 900, e: outQ }; } // 위에서 상으로 떨어진다

/* ---------- 그림 ---------- */
// 작은 그림은 512칸을 돌려 쓰고, 큰 그림은 300 MB까지만 갖고 있는다. 오래 보지 않은 것부터 지운다
const SLOTS = 512, slots = Array(SLOTS).fill(null), BIG = 3e8, big = new Map(); let E, tickN = 0, busyLo = 0, busyHi = 0, busyTone = 0, bigSum = 0, want = [], pale = [];
const shapes = new Map(); let shapeT = 0; const tell1 = (p, w, h) => { shapes.set(p.id, [p.id, w, h]); clearTimeout(shapeT); shapeT = setTimeout(() => { const list = [...shapes.values()]; shapes.clear(); call('shape', { list }).catch(() => {}); }, 600); };
async function fetchIm(url, op) { const r = await fetch(KS + url); if (!r.ok) return null; const b = await r.blob(); return createImageBitmap(b, op).catch(() => null); }
function measured(p, im) { // 가로세로를 몰랐던 항목은 그림을 보고 맞춘다
  if (p.w && p.h || drawn1(p) || p.demo) return; p.w = im.width; p.h = im.height; tell1(p, im.width, im.height); const was = p.asp; shape(p); if (Math.abs(was - p.asp) > .02) { S.listV++; S.wallV++; if (S.cur) S.cur.key = ''; nudge(p); }
}
async function small1(p) { // 작은 그림 한 장. 미리보기를 만들 수 없는 파일은 이름표로 그린다
  if (p.demo) return createImageBitmap(await (await fetch(p.src)).blob()); if (drawn1(p)) return PAGES.paint(p, 1.4);
  const im = await fetchIm('/t/' + p.id); if (im) { measured(p, im); return im; } p.bad = true; shape(p); S.listV++; S.wallV++; return PAGES.paint(p, 1.4);
}
function free1() { let b = -1, t = tickN - 1; for (let i = 0; i < SLOTS; i++) { if (!slots[i]) return i; if (!slots[i].ld && slots[i].used < t) { t = slots[i].used; b = i; } } return b; }
function pump() { // 크게 보이는 것부터 받는다
  if (want.length && busyLo < 8) { want.sort((a, b) => b.px - a.px); for (const q of want) { const p = q.ref || q; if (busyLo >= 8) break; if (p.ld || p.lay >= 0) continue; const i = free1(); if (i < 0) break; if (slots[i]) slots[i].lay = -1; slots[i] = p; p.ld = true; busyLo++; small1(p).then(im => { if (slots[i] !== p) return; p.tone = E.load(i, im); p.lay = i; im.close?.(); }).catch(e => { if (slots[i] === p) slots[i] = null; p.lost1 = (p.lost1 || 0) + 1; console.error('그림을 열지 못했습니다', p.id, e); }).finally(() => { p.ld = false; busyLo--; dirty = 3; }); } }
  else if (!busyLo && busyTone < 4) for (const q of pale) { const p = q.ref || q; if (busyTone >= 4) break; if (p.tone || p.ld) continue; p.ld = true; busyTone++; small1(p).then(im => { p.tone = E.tone(im); im.close?.(); }).catch(() => { p.tone = PALE; }).finally(() => { p.ld = false; busyTone--; dirty = Math.max(dirty, 1); }); }
}
const PALE = [.86, .87, .89];
const less1 = key => { for (const s of [640, 1.8, 3.2, 1600, 2560]) { const o = big.get(key + s); if (o?.t) { o.used = tickN; return o.t; } } return null; }; // 작은 그림이 아직 없을 때 이미 올린 큰 그림으로 대신한다
function sharp(q, px, vr = q.vr) { // 크게 볼 그림. 아직 없으면 그보다 작은 것을 돌려준다
  const p = q.ref || q, own = drawn1(p) || p.demo, size = own ? (px > 900 ? 3.2 : 1.8) : px <= 700 ? 640 : px <= 1700 ? 1600 : 2560, key = `${p.id}/${vr?.k || ''}/`, hit = big.get(key + size); if (hit?.t) { hit.used = tickN; return hit.t; }
  const less = () => { for (const s of [3.2, 1.8, 2560, 1600, 640]) { const o = big.get(key + s); if (o?.t) { o.used = tickN; return o.t; } } return null; }; if (hit || p.demo || q.tw && less()) return less() || null; // 움직이는 동안에는 더 큰 그림을 올리지 않는다
  const o = { t: null, used: tickN, size: 0 }, keep = (im, w, h) => { o.t = E.big(im); o.size = w * h * 5.34; bigSum += o.size; if (bigSum > BIG) for (const [k, d] of [...big].sort((a, b) => a[1].used - b[1].used)) { if (bigSum < BIG * .8 || d.used > tickN - 3) break; if (d.t) E.drop(d.t); bigSum -= d.size; big.delete(k); } dirty = 3; return o.t; };
  if (own) { big.set(key + size, o); const v = PAGES.paint(p, size, vr || {}); return keep(v, v.width, v.height); } if (busyHi > 4) { dirty = Math.max(dirty, 1); return less(); } big.set(key + size, o); busyHi++;
  fetchIm(p.kind === 'doc' ? `/p/${p.id}/${vr?.page || 0}/${size}` : `/v/${p.id}/${size}`).then(im => { if (!im) { o.none = true; return; } measured(p, im); keep(im, im.width, im.height); im.close(); }).catch(() => { o.none = true; }).finally(() => { busyHi--; dirty = 3; }); return less();
}
function forgetPic(p) { if (p.lay >= 0) { slots[p.lay] = null; p.lay = -1; } for (const [k, d] of big) if (k.startsWith(p.id + '/')) { if (d.t) E.drop(d.t); bigSum -= d.size; big.delete(k); } }
const thumb = q => { if (!q) return '<span class="th"></span>'; const p = q.ref || q, own = drawn1(p); if (own) p.pc ??= PAGES.paint(p, .8).toDataURL('image/webp', .8); return `<span class="th${own || p.kind === 'doc' ? p.asp < 1.25 ? ' doc' : ' doc flat' : ''}"><img src="${own ? p.pc : `${KS}/t/${p.id}`}" alt="" loading="lazy" decoding="async"></span>`; };

/* ---------- 내용 확인: 녹음 듣기, PDF 넘기기, 동영상 ---------- */
const front = () => (S.view === 'sort' ? (S.mode === 'one' ? S.p : null) : S.view === 'one' ? S.list[S.i] : null), online = p => p.sp.some(s => !s.c && byItem.size && srcOf(s)?.online);
const can = p => (!p ? '' : p.kind === 'memo' ? ((p.more ??= p.long || PAGES.more(p)) ? 'memo' : '') : !online(p) ? '' : p.kind === 'voice' || p.kind === 'video' ? (p.mute ? 'open' : p.kind) : p.shots?.length > 1 ? 'burst' : p.np > 1 ? 'pdf' : '');
let playing = null;
function play() { // 맨 앞에 온 동영상은 소리 없이 튼다. 앞에서 물러난 것은 멈춘다
  const q = front(), l = q && (q.ref || q); if (playing && playing !== l) { const p = playing; p.film?.pause(); p.film?.removeAttribute('src'); p.film = null; if (p.ft) E.drop(p.ft); p.ft = null; p.rec?.el.pause(); p.rec = p.vr = p.flip = null; p.pg = 0; p.held = false; playing = null; } if (!l || !online(l)) return; playing = l;
  if (l.ext === 'pdf' && l.np == null) { l.np = 0; call('pages', { id: l.id }).then(n => { l.np = n || 1; dirty = 3; }).catch(() => {}); } if (l.kind === 'voice' && !l.wave) waves(l);
  if (l.kind !== 'video' || l.held || l.mute) return; if (!l.film) { const v = l.film = Object.assign(document.createElement('video'), { crossOrigin: 'anonymous', muted: true, loop: true, playsInline: true }); v.addEventListener('error', () => { if (l.film === v) { l.mute = true; l.film = null; dirty = 3; } }); v.src = `${KS}/f/${l.id}`; } l.film.play().catch(() => {});
}
async function waves(p) { // 소리의 크기를 마흔 토막으로 나눠 막대로 그린다. 너무 긴 녹음은 막대 없이 둔다
  p.wave = []; if (p.bytes > 4e7) return; try { const b = await (await fetch(`${KS}/f/${p.id}`)).arrayBuffer(), a = await new OfflineAudioContext(1, 8000, 8000).decodeAudioData(b), d = a.getChannelData(0), n = Math.floor(d.length / 40), v = Array.from({ length: 40 }, (_, i) => { let s = 0; for (let j = 0; j < n; j += 7) s += d[i * n + j] ** 2; return Math.sqrt(s / (n / 7)); }), top = Math.max(...v, 1e-4); p.wave = v.map(x => (x / top) ** .7); p.secs ||= a.duration; p.pc = null; forgetPic(p); dirty = 3; } catch { /* 이 기기에서 풀 수 없는 형식 */ }
}
function listen(p) {
  if (!p.rec) { const el = new Audio(`${KS}/f/${p.id}`); p.rec = { el, on: false }; el.addEventListener('error', () => { p.mute = true; p.rec = p.vr = null; toast('이 기기에서 재생할 수 없는 녹음입니다', true); }); el.addEventListener('ended', () => { p.rec = p.vr = null; dirty = 3; }); }
  const r = p.rec; r.on = !r.on; r.on ? r.el.play().catch(() => {}) : r.el.pause(); p.vr = { k: r.on ? 'on' : 'off', dim: 1, on: r.on ? 1 : 0 }; dirty = 3;
}
function leaf(q, d) { const p = q.ref || q, n = p.np, a = p.pg || 0, b = (a + d + n) % n; p.flip = still ? null : { t0: performance.now(), d, vr: p.vr }; p.pg = b; p.vr = b ? { k: 'g' + b, page: b } : null; dirty = 3; }
function peek(x) { // 항목을 눌렀을 때: 내용이 더 있으면 내용을, 없으면 정보를 연다
  const q = front(), k = can(q), p = q && (q.ref || q); if (!p) return; if (S.info || !k || k === 'open') return act.info(); if (k === 'burst') return act.shots(); if (k === 'memo') return act.whole(); if (k === 'voice') listen(p); else if (k === 'pdf') { const c = x == null ? null : project(q.cur.p), w = c && q.cur.w * c.k; leaf(p, c && x < c.x - w * .2 ? -1 : 1); } else { p.held = !p.held; p.held ? p.film?.pause() : play(); } S.ctlKey = ''; dirty = 3;
}
function heardTo(p, g, ux, uy) { // 들은 만큼 막대를 밝게
  const r = p.rec, t = sharp(p, p.px || 600, null), len = r?.el.duration; if (!r || !t || !(len > 0)) return; const [bw, bh] = p.box, k = g.w / bw, [x, y, w, h] = [92, 56, 284 * clamp(r.el.currentTime / len, 0, 1), 62]; if (w > .5) E.piece(V.add(g.p, V.add(V.mul(ux, (x + w / 2 - bw / 2) * k), V.mul(uy, (bh / 2 - y - h / 2) * k))), ux, uy, w * k, h * k, 0, g.a, 0, [x / bw, y / bh, w / bw, h / bh], g.fog, 0, g.sh ?? 1, t);
}
const ctl = document.createElement('div'); ctl.className = 'ctl'; ctl.hidden = true; tags.before(ctl);
function controls() { // 맨 앞 항목 위에 놓이는 단추
  const q = front(), p = q && (q.ref || q), k = can(p), g = q?.cur, ok = k && !S.burst && g && !q.tw && !camTw && !S.pull && g.a > .9 && !$('.sheet', stage); if (!ok) { if (!ctl.hidden) { ctl.hidden = true; S.ctlKey = ''; } return; }
  const c = project(g.p), w = g.w * c.k, h = g.h * c.k, key = [p.id, k, p.rec?.on, p.held, p.pg || 0, p.shots?.length].join(); if (S.ctlKey !== key) {
    S.ctlKey = key; ctl.dataset.kind = k; const ic = (d, t, i, c = '') => `<button data-do="${d}" class="${c}" aria-label="${t}">${i ? `<svg class="ic"><use href="#${i}"/></svg>` : ''}</button>`;
    ctl.innerHTML = k === 'voice' ? ic('peek', p.rec?.on ? '일시정지' : '재생', '', 'spot') + (p.rec ? '<span></span>' : '') : k === 'video' ? ic('peek', p.held ? '재생' : '일시정지', p.held ? 'play' : 'pause', 'film') : k === 'burst' ? `<div><button data-do="shots" class="all">연사 ${p.shots.length}장</button></div>` : k === 'memo' ? '<div><button data-do="whole" class="all">전체 보기</button></div>' : k === 'open' ? '<div><button data-do="open" class="all">다른 앱에서 열기</button></div>' : `<div>${ic('prev', '이전 쪽', 'l')}<b>${(p.pg || 0) + 1} / ${p.np}</b>${ic('next', '다음 쪽', 'r')}</div>`;
  }
  if (k === 'voice' && p.rec) { const t = mmss(p.rec.el.currentTime || 0), e = $('span', ctl); if (e.textContent !== t) e.textContent = t; } ctl.hidden = false; ctl.style.cssText = `left:${(c.x - w / 2).toFixed(1)}px;top:${(c.y - h / 2).toFixed(1)}px;width:${w.toFixed(1)}px;height:${h.toFixed(1)}px;--u:${(w / (p.box?.[0] || 400)).toFixed(4)}px`;
}

/* ---------- 한 장면 그리기 ---------- */
let sig = '', tk; const tick = () => (tk ??= (() => { const v = document.createElement('canvas'); v.width = v.height = 64; const c = v.getContext('2d'); c.fillStyle = '#2f6bff'; c.fillRect(0, 0, 64, 64); c.strokeStyle = '#fff'; c.lineWidth = 7; c.lineCap = c.lineJoin = 'round'; c.beginPath(); c.moveTo(19, 33); c.lineTo(28.5, 42.5); c.lineTo(46, 23); c.stroke(); return E.big(v); })()); // 고른 항목의 체크 표시
function frame(t) {
  requestAnimationFrame(frame); const dt = clamp(t - now, 1, 48); now = t;
  for (const g of [...groups, spare, ...srcs, ...flags]) { const h = S.hov === g && (lay() || S.view === 'sort') ? 1 : 0; if (Math.abs(h - g.hv) > .002) { g.hv += (h - g.hv) * (1 - Math.exp(-dt / 110)); dirty = 2; } if (Math.abs(g.sq - 1) + Math.abs(g.sv) > .002) { for (let i = 0; i < 4; i++) { g.sv += (-(g.sq - 1) * 420 - g.sv * 17) * dt / 4000; g.sq += g.sv * dt / 4000; } dirty = 2; } }
  if (S.glide) { drift(S.glide.x * dt, S.glide.y * dt); const k = Math.exp(-dt / 300); S.glide.x *= k; S.glide.y *= k; if (Math.hypot(S.glide.x, S.glide.y) < .012) S.glide = null; dirty = 2; } if (S.live || playing?.rec?.on) dirty = 2; if (dirty <= 0) return; dirty--; tickN++;
  if (lay()) S.yx += (S.mx - S.yx) * (1 - Math.exp(-dt / 180)); if (spread()) spreadIn();
  const c = look(camera()); if (camTw) { const k = clamp((t - camTw.t0) / camTw.d, 0, 1), e = camTw.e(k), f = camTw.f; if (k >= 1) { camTw = null; cam = c; } else cam = look({ t: V.mix(f.t, c.t, e), yaw: mix(f.yaw, c.yaw, e), pitch: mix(f.pitch, c.pitch, e), d: Math.exp(mix(Math.log(f.d), Math.log(c.d), e)), fov: c.fov, oy: mix(f.oy, c.oy, e) }); dirty = 3; } else cam = c;
  place(); if (S.view === 'sort') shelf(dt); stands(t); troupe(); const pl = !!S.pull, aim = !S.pull || S.view !== 'sort' ? '' : typeof S.drop === 'string' ? S.drop : !S.drop && Math.abs(S.pull.dx) > 170 ? 'later' : ''; if (pl !== !!S.pl) { S.pl = pl; stage.classList.toggle('pulling', pl); } if (aim !== S.aim) stage.dataset.aim = S.aim = aim;
  const s2 = [(S.near || 0) * 60, S.dox, S.yx * 90, ...cases().flatMap(g => (g.geo ? [g.geo.x, g.geo.w, g.geo.h, g.ea * 30] : []))].map(v => (v * 4) | 0).join(); if (s2 !== sig) { sig = s2; dirty = Math.max(dirty, 3); }
  drawn = []; want = []; pale = []; const en = S.enter && t < S.enter.till ? S.enter : null; for (const p of cast) {
    let g = goal(p); if (!p.cur && !p.tw && en && !still && g.a > .01) p.tw = { f: en.from ? { ...docked({ g: en.from.id, k: Math.floor(p.rnd[4] * 3) }), a: 1 } : { ...g, a: 0 }, t0: t, d: en.from ? en.d : 320, e: en.from ? io : outQ };
    if (p.tw) { p.tw.k = (t - p.tw.t0) / p.tw.d; if (p.tw.k >= 1) { const e = p.tw.end; p.tw = null; e?.(); } else { g = blend(p.tw.f, g, p.tw); dirty = 3; } } p.cur = g; if (g.a < .004) continue; const s = project(g.p); if (!s) continue; const R = Math.max(g.w, g.h) * s.k * .75 + 60; if (s.x < -R || s.x > W + R || s.y < -R || s.y > H + R) continue; p.px = Math.max(g.w, g.h) * s.k * dpr; drawn.push(p); }
  drawn.sort((a, b) => a.cur.o - b.cur.o); E.begin(); under(); let live = false, front1 = -1; const kk = DD / cam.F;
  for (const q of drawn) {
    const p = q.ref || q, g = q.cur, ux = Q.rot(g.q, [1, 0, 0]), uy = Q.rot(g.q, [0, 1, 0]); if (front1 < 0 && g.o >= 1000) { front1 = E.mark(); tray(); } if (g.s > .01 && g.a > .02) E.shadow(V.add(g.p, g.so), ux, uy, g.w, g.h, g.r, g.sb, g.s * g.a);
    const on = q.bx && !q.tw?.fly ? (S.burst ? S.sh.has(p) : S.view === 'sort' ? (S.mode === 'set' ? !S.off.has(p) : S.sel.has(p)) : null) : null; if (on && (S.burst || S.mode === 'kind')) E.solid(g.p, ux, uy, g.w + 7 * kk, g.h + 7 * kk, g.r + 3.5 * kk, g.a, [.184, .42, 1]);
    const more = p.np > 1 && g.o < 1000 && !q.tw?.fly && (S.view === 'sort' || S.view === 'one') && !q.tw?.toss ? Math.min(2, p.np - 1) : 0; for (let i = more; i; i--) E.solid(V.add(g.p, V.add(V.mul(ux, 4.5 * i * kk), V.mul(uy, -4.5 * i * kk))), ux, uy, g.w, g.h, g.r, g.a, [.98 - .05 * i, .982 - .05 * i, .987 - .05 * i]);
    const slab = more ? 0 : soft(.75, 1, g.ac || 0) * soft(120, 260, g.w / kk); if (slab > .02) { E.solid(V.add(g.p, V.mul(uy, -8 * kk)), ux, uy, g.w, g.h, g.r, .55 * slab * g.a, [.6, .67, .78]); E.solid(V.add(g.p, V.mul(uy, -7 * kk)), ux, uy, g.w, g.h, g.r, .82 * slab * g.a, [1, 1, 1]); } // 아크릴 판의 두께
    const m = q.s && !q.g && S.view === 'src' && !q.tw ? q.s : null, deep = m && q.k < m.show.length - 7; if (deep) { if (!p.tone) pale.push(p); E.solid(g.p, ux, uy, g.w, g.h, g.r, g.a, (p.tone || PALE).map(v => v * g.sh)); continue; } // 더미 속은 가장자리만 보이니 평균 색으로 그린다
    if (p.lay >= 0) p.used = tickN; else if (!p.ld && !(p.lost1 > 2)) want.push(q); const ar = g.w / g.h, ia = p.asp, uv = ar > ia ? [0, drawn1(p) ? 0 : (1 - ia / ar) / 2, 1, ia / ar] : [(1 - ar / ia) / 2, 0, ar / ia, 1]; let h = q.px > 300 && !p.demo ? sharp(q, q.px / Math.max(.2, ar > ia ? 1 : uv[2])) : p.lay < 0 && !p.demo ? less1(`${p.id}/${q.vr?.k || ''}/`) : null;
    if (p.film && !p.film.paused && p.film.readyState > 1 && q === front()) { p.ft = E.film(p.ft, p.film); h = p.ft; live = true; } else if (p.ft && p.held && q === front()) h = p.ft;
    if (h || p.lay >= 0) E.piece(g.p, ux, uy, g.w, g.h, g.r, g.a, Math.max(0, p.lay), uv, g.fog, doc(p) && p.kind !== 'voice' || p.bad ? .13 : lay() ? .05 : 0, g.sh ?? 1, h, (g.ac || 0) * .85); else E.solid(g.p, ux, uy, g.w, g.h, g.r, g.a * (p.demo ? 0 : 1), p.tone || PALE);
    if (p.rec && q.px > 300 && q === front()) heardTo(p, g, ux, uy); if (p.flip && q === front()) { const k = clamp((t - p.flip.t0) / 460, 0, 1), e = outQ(k), d = p.flip.d, r = Q.mul(g.q, Q.axis(0, 0, 1, d * .16 * e)), c = V.add(g.p, V.add(V.mul(ux, -d * g.w * .72 * e), V.mul(uy, g.h * .05 * e))), a = g.a * (1 - soft(.25, .95, k)), im = sharp(p, q.px, p.flip.vr); if (k >= 1) p.flip = null; else { E.shadow(c, Q.rot(r, [1, 0, 0]), Q.rot(r, [0, 1, 0]), g.w, g.h, g.r, 26 * kk, .3 * a); if (im) E.piece(c, Q.rot(r, [1, 0, 0]), Q.rot(r, [0, 1, 0]), g.w, g.h, g.r, a, 0, uv, 0, .13, 1, im); } dirty = 3; }
    if (on != null && g.a > .5) { const m = 3 * kk, c = V.add(g.p, V.add(V.mul(ux, g.w / 2 - m), V.mul(uy, g.h / 2 - m))), z = 25 * kk; E.solid(c, ux, uy, z, z, z / 2, g.a, on ? [1, 1, 1] : [.62, .64, .68]); if (on) E.piece(c, ux, uy, z - 3.4 * kk, z - 3.4 * kk, z / 2, g.a, 0, [0, 0, 1, 1], 0, 0, 1, tick()); else E.solid(c, ux, uy, z - 3.4 * kk, z - 3.4 * kk, z / 2, g.a, [1, 1, 1]); }
  }
  if (front1 < 0) { front1 = E.mark(); tray(); } const wall = S.view === 'sort' && S.mode === 'kind' && !S.burst, d1 = H - dock(), edge = [...(wall ? [110, 142] : spread() && S.view !== 'one' ? [66, 102] : [-90, -60]), ...(wall ? [d1 - 30, d1] : [H + 60, H + 90])]; S.edge = S.edge && !still ? S.edge.map((v, i) => (Math.abs(edge[i] - v) < .5 ? edge[i] : (dirty = Math.max(dirty, 2), mix(v, edge[i], .2)))) : edge;
  E.end(cam, W, H, [.955, .965, .98], S.edge, front1, dpr); S.live = live; names(); controls(); if (want.length || pale.length) { pump(); if (!busyLo && !busyTone && want.length) dirty = Math.max(dirty, 1); }
}
function label(m) {
  if (S.view === 'first' || m.pk) { const q = m.pk && seen(m) && project([m.x, 0, m.z + 1.12]); return q ? { x: q.x, y: q.y + 10, cls: 'pk' + (S.pk.has(m.id) ? ' on' : ''), a: 1 } : null; }
  if (S.view !== 'src' || !m.n) return null; const q = project([m.x, 0, m.z + 1.02]); return q && { x: q.x, y: q.y + 6, cls: '', a: 1 };
}
const dayEl = []; function days() { // 폴더 안의 날짜. 보이는 줄의 것만 만든다
  const on = spread() && S.view !== 'one' && !camTw, L = on ? drawn.filter(p => p.mk && p.li != null && !p.tw).sort((a, b) => a.li - b.li) : [], far1 = L[0]?.mk.includes('년'), top = 108; let bx = 0, by = -1e4;
  L.forEach((p, i) => { const e = dayEl[i] ??= tags.appendChild(Object.assign(document.createElement('span'), { className: 'day' })), q = project([p.fx - p.fw / 2 - S.fw / 2, .03, p.fy - p.fh / 2 + FZ()]), t = p.ms && far1 && Math.abs(q.y - by) < 4 && q.x < bx + 10 ? p.ms : p.mk; /* 앞의 날짜와 붙으면 달만 적는다 */ if (e.textContent !== t) { e.textContent = t; e.wd = e.offsetWidth; } bx = Math.max(12, q.x) + e.wd; by = q.y; e.style.transform = `translate(${clamp(q.x, 12, W - e.wd - 12).toFixed(1)}px,${(q.y - 27).toFixed(1)}px)`; e.style.opacity = q.y > H + 40 ? 0 : soft(top, top + 16, q.y - 16).toFixed(2); });
  for (let i = L.length; i < dayEl.length; i++) dayEl[i].style.opacity = 0;
}
function fronts() { // 상자의 앞판. 뒤에 있는 사진과 뒤판은 그림으로 그린다
  const best = S.view === 'sort' ? lead1() : null; for (const g of cases()) {
    const e = g.el, b = g.geo, vis = !!b && g.la > .02; if (vis !== g.vis) { g.vis = vis; e.style.visibility = vis ? 'visible' : 'hidden'; } if (!vis) continue; const big = g === best && S.tell, c = `tag bx${big ? ' best' : ''}${b.w < 138 ? ' sm' : ''}${S.hov === g || S.drop === g ? ' on' : ''}`, n = g.n - (S.flying?.get(g) || 0);
    const h = big ? `<span class="tx"><b>${esc(S.tell[0])}</b><i>${esc(S.tell[1])}</i></span><span class="go">${esc(S.tell[2])}<svg class="ic" aria-hidden="true"><use href="#en"/></svg></span>` : `<b>${esc(g.name)}</b><i>${num1(n)}개</i>`; if (e.className !== c) e.className = c; if (g.th !== h) e.innerHTML = g.th = h; if (g.hue !== g.i) { g.hue = g.i; e.style.setProperty('--c', HUES[g.i % HUES.length]); }
    const w = b.w.toFixed(1) + 'px', f = b.f.toFixed(1) + 'px'; if (e.style.width !== w) e.style.width = w; if (e.style.height !== f) e.style.height = f; e.style.transform = `translate(${(b.x - b.w / 2).toFixed(1)}px,${(b.y - b.f + (g.up1 || 0)).toFixed(1)}px)`; e.style.opacity = g.la.toFixed(2);
  }
}
function names() {
  fronts(); for (const m of [...srcs, ...flags]) {
    const e = m.el, l = now < S.hush ? null : label(m), t = l ? l.a : 0; m.la += (t - m.la) * .24; if (Math.abs(t - m.la) > .01) dirty = Math.max(dirty, 2); else m.la = t; const vis = m.la > .02; if (vis !== m.vis) { m.vis = vis; e.style.visibility = vis ? 'visible' : 'hidden'; } if (!vis) { m.tb = null; continue; }
    if (l) { const c = 'tag ' + l.cls; if (e.className !== c) { e.className = c; m.tw2 = 0; if (m.pk) e.setAttribute('aria-pressed', S.pk.has(m.id)); } const n = m.n - (S.flying?.get(m) || 0), h = m.pk ? `<svg class="ck"><use href="#ck"/></svg>${m.name}` : `<b>${esc(m.name)}</b><i>${num1(n)}${m.src && !byS.get(m.id)?.online ? ', 연결 안 됨' : ''}</i>`; if (m.th !== h) { e.innerHTML = m.th = h; m.tw2 = 0; } m.tw2 ||= e.offsetWidth; m.tb = [l.x - m.tw2 / 2, l.y, m.tw2, m.pk ? 48 : 22]; e.style.transform = `translate(${m.tb[0].toFixed(1)}px,${l.y.toFixed(1)}px)`; } e.style.opacity = m.la.toFixed(2);
  }
  days();
}
