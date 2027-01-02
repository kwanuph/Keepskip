/* ---------- What shows while files are loaded, deleted or moved ---------- */
// One of three, chosen in Settings. stack: photos fly onto a pile, into the can or into a folder. fill: slabs fill with water, drain, or pour into each other. flip: a row of photos goes by, one at a time.
// Sizes are measured around a center point, on a scale where the whole scene is about 1140 x 640.
const SCENE = (() => {
  const BEAT = 290, AIR = { load: 900, trash: 600, move: 660, undo: 660 }, SEE = 8; let on = null; // BEAT: the time between two photos, AIR: how long each one is in the air, SEE: how many of a pile are drawn
  const rnd = i => { const x = Math.sin(i * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); }, hump = t => Math.sin(clamp(t, 0, 1) * Math.PI), card = o => ({ w: 300, h: 209, d: 20, r: 22, rx: 0, ry: 0, rz: 0, z: 0, s: 1, a: 1, ...o }), slab = (t, o) => ({ ...SLAB, t, ...o });

  /* Pictures. Files being deleted or moved are never opened for this, only the thumbnails that are already saved. */
  async function fetch1(c) {
    let im = null; for (const p of [c.p, ...(c.near || [])]) { try { im = p.near ? await fetchIm(p.kind === 'doc' ? `/p/${p.id}/0/640` : `/v/${p.id}/640`) : drawn1(p) ? PAGES.paint(p, 1.4) : await fetchIm('/c/' + p.id); } catch { /* Tries the files next to it, then shows an icon */ } if (im || c.off) { c.p = im ? p : c.p; break; } } const p = c.p;
    if (c.off) return im?.close?.(); c.o = im ? { t: E.big(im), as: im.width / im.height, c: E.tone(im), top: !p.near && drawn1(p) || p.kind === 'doc' ? 1 : 0, own: true } : plate(p.kind); c.t0 = performance.now(); im?.close?.();
  }
  const ask = c => { if (c && !c.go) c.go = fetch1(c); return c?.go; }, drop = c => { c.off = true; if (c.o?.own) E.drop(c.o.t); c.o = null; };
  function skin2(c, t) { // The picture on a card. Pale until it arrives.
    if (!c) return { t: LK.none }; const p = c.p, big1 = p.id > 0 && less1(`${p.id}/${p.vr?.k || ''}/`); if (big1) return { t: { t: big1, as: p.asp, c: p.tone || LK.pale, top: drawn1(p) || p.kind === 'doc' ? 1 : 0 } };
    if (!c.o) return { t: LK.none }; const k = clamp((t - c.t0) / 200, 0, 1); return k < 1 ? { t: LK.none, u: c.o, mix: k } : { t: c.o };
  }
  const sign = i => { const L = [...S.pk], F = flags.filter(m => S.pk.has(m.id)).flatMap(m => (m.face || []).filter(f => !f.sign)); return { o: F.length ? F[i % F.length] : plate(L.length ? L[i % L.length] : 'photo'), p: { id: 0 }, t0: 0 }; }; // The pictures the slabs were just showing, or an icon if there are none
  const ripe = c => c.o && !c.used;
  function next(i) { // The next picture for a card while loading: one that was just read, or one from the slabs until there is one
    const L = on.feed; for (const c of L) if (ripe(c)) { c.used = true; return c; } const had = L.filter(c => c.o); return had.length > 5 ? had[on.turn = ((on.turn ?? -1) + 1) % had.length] : sign(i);
  }

  /* stack */
  const lie = (i, x, y, lv) => card({ x: x + (rnd(i) - .5) * 26, y: y - lv * 5.2 * (1 - .34 * hump((on.t - on.hit) / 190)), rz: (rnd(i + 50) - .5) * 17, s: 1.06 }), high = (n, all) => Math.min(n, SEE) + Math.max(0, n - SEE) / Math.max(1, all - SEE) * 5;
  function pile(t, i0, dir, x, y, top) { // Photos lying still. The one on top is i0, and the rest go on in the direction dir.
    const out = []; for (let j = SEE; j >= 0; j--) { const i = i0 + j * dir; if (i < 0 || i >= on.cards.length) continue; const c = on.cards[i], to = top - j; c.lv = c.lv == null ? to : mix(to, c.lv, Math.exp(-on.dt / 90)); out.push({ ...lie(i, x, y, c.lv), ...skin2(c, t) }); } return out;
  }
  function stack(t) {
    const J = on.job, L = [], C = on.cards, air = AIR[J], load = J === 'load', out = J === 'trash' || J === 'move', all = C.length, behind = load ? 0 : Math.min(all, on.end ? all : 1 + Math.floor(on.goal * (all - 1))) - on.sent;
    if (load ? !on.end && t - on.last > BEAT : behind > 0 && t - on.last > Math.max(on.end ? 50 : 110, BEAT - 60 * (behind - 1))) { on.last = t; if (load) { C.push({ ...next(on.sent), lv: null }); if (C.length > 40) C[C.length - 40].o = null; } C[on.sent].air = t; const g = C[on.sent].p.g; if (on.box && g && g !== on.box.g) on.box.to = [g, t]; on.sent++; }
    if (!load) for (let i = on.sent; i < Math.min(all, on.sent + SEE + 3); i++) ask(C[i]);
    let land = on.landed; while (land < on.sent && t - C[land].air >= air) { land++; on.hit = t; if (J === 'trash') DROPS.gulp(on.bin); if (!load && land > 12) drop(C[land - 13]); } on.landed = land; on.open = false;
    const X = J === 'trash' || load ? 0 : -240, Y = J === 'trash' ? -74 : load ? 0 : -30, F = [250, -100], held = J === 'move' ? land : J === 'undo' ? on.sent : 0;
    if (on.box) { const B = on.box, M = []; for (let i = J === 'move' ? land - 1 : on.sent; i >= 0 && i < all && M.length < 3; i += J === 'move' ? -1 : 1) if (C[i].p.g === B.g) M.push(i); M.reverse().forEach((i, j) => { const n = M.length - 1 - j; L.push({ ...card({ x: F[0] + (rnd(i) - .5) * 22, y: F[1] - n * 9 + B.dy, rz: (rnd(i) - .5) * 14, s: .82, a: B.a, sh: .5 }), ...skin2(C[i], t) }); }); }
    if (out) L.push(...pile(t, on.sent, 1, X, Y, high(all - on.sent, all) - 1)); else L.push(...pile(t, land - 1, -1, X, Y, load ? Math.min(land, SEE) - 1 + on.p * 6 : high(land, all) - 1));
    for (let i = land; i < on.sent; i++) {
      const c = C[i], u = clamp((t - c.air) / air, 0, 1), g = { ...lie(i, X, Y, out ? high(all - i, all) - 1 : load ? Math.min(i + 1, SEE) - 1 + on.p * 6 : high(i + 1, all) - 1), ...skin2(c, t) }, e = io(u);
      if (load) { const s = i % 2 ? 1 : -1; L.push({ ...g, x: mix(s * 700, g.x, e), y: mix(170 - rnd(i) * 420, g.y, e) - hump(e) * 70, rz: mix(s * 46, g.rz, e), rx: hump(e) * 34, ry: hump(e) * s * -30, z: hump(u) * 150 }); }
      else if (J === 'trash') { const e = u * u * (3 - 2 * u), q = soft(.35, 1, u); if (u > .3 && u < .96) on.open = true; L.push({ ...g, x: mix(g.x, 0, e), y: mix(g.y, 104, u ** 2.2) - hump(u) * 20, w: 300 * mix(1, .14, q), h: 209 * mix(1, .30, q), r: mix(22, 9, q), rz: mix(g.rz, 0, e), rx: 38 * e, z: 60 * hump(u), a: soft(1, .93, u) }); }
      else { const v = J === 'move' ? e : 1 - e; L.push({ ...g, x: mix(g.x, F[0], v), y: mix(g.y, F[1], v) - hump(v) * 130, rz: mix(g.rz, (rnd(i) - .5) * 14, v), ry: hump(v) * -34, s: mix(1.06, .82, v), z: 140 * hump(u) }); }
    }
    on.done = on.sent >= all && land >= on.sent; return L;
  }

  /* fill */
  function fill(t) {
    const J = on.job, w = t / 1000, back = J === 'trash' || J === 'undo', p = back ? 1 - on.p : on.p, fin = on.end ? (performance.now() - on.end) / 330 : 0, hop = hump(fin) * 26, sway = on.end ? 0 : Math.sin(w * 2.1) * 1.4, h = (on.end ? .012 : .02 + .012 * Math.sin(w * 1.3)), age = t - on.seen, eye = popE(clamp((age - 520) / 380, 0, 1)), lid = w % 3.1 < .12 || fin > .55 && fin < .8 ? .07 : 1, from = i => { const e = clamp((age - i * 95) / 620, 0, 1); return { dy: -420 * (1 - setE(e)), a: soft(0, .2, e), rx: 50 * (1 - setE(e)) }; }, wet = (v, x = 0) => [clamp(v, 0, 1), w + x, v > .002 && v < .998 ? h : 0, 1];
    on.done = on.end && fin >= 1; if (J === 'move' || J === 'undo') {
      const [a, b] = [from(0), from(1)], L = [slab(FLAT.sea, { x: -225, y: -50 + a.dy, a: a.a, rx: a.rx, s: .5, rz: -5 + sway, wet: wet(1 - p), eye: back ? eye : 0, lid, ex: 26 * p, ey: mix(-30, 12, 1 - p) }), slab(FLAT.sea, { x: 225, y: -50 + b.dy - hop, a: b.a, rx: b.rx, s: .5, rz: 5 - sway * .8, wet: wet(p, 2), eye: back ? 0 : eye, lid, ex: -26 * (1 - p), ey: mix(-30, 12, p) })];
      if (p > .01 && p < .985 && !on.end && age > 700) for (let i = 0; i < 6; i++) { const u = (w * .62 + i / 6) % 1, v = back ? 1 - u : u; L.push({ t: FLAT.sea, x: mix(-100, 102, v), y: -122 - hump(v) * 92, w: 26, h: 26, d: 24, r: 13, s: hump(u) * .7 + .35, rx: 0, ry: 0, rz: 0, z: 30, a: soft(0, .08, u) * soft(1, .92, u), sh: 0 }); } return L;
    }
    const k = .56, y = -86, [a, b, c] = [from(0), from(1), from(2)]; // The two behind only show at the bottom, so they fill first and drain last
    return [slab(FLAT.hill, { x: 17 * k, y: y + 237 * k + a.dy, a: a.a, rx: a.rx, s: k * .842, rz: 3, wet: wet(p * 6, 4) }), slab(FLAT.dune, { x: -7 * k, y: y + 157 * k + b.dy, a: b.a, rx: b.rx, s: k * .895, rz: -3, wet: wet(p * 4 - .3, 2) }), slab(FLAT.sea, { x: 0, y: y + c.dy - hop, a: c.a, rx: c.rx, s: k, rz: -8 + sway, wet: wet(p), eye, lid, ex: Math.sin(w * .9) * 10, ey: mix(-26, 14, p) })];
  }

  /* flip */
  function flip1(t) {
    const J = on.job, C = on.cards, n = C.length, back = J === 'undo', load = J === 'load', fin = on.end ? soft(0, 330, performance.now() - on.end) : 0, f = (back ? 1 - on.p : on.p) * (n - 1) + (back ? -3 : 3) * fin, gap = Math.min(64, (load ? 400 : 730) / Math.max(1, n - 1)), L = [], age = t - on.seen; on.done = on.end && fin >= 1;
    for (let i = 0; i < n; i++) {
      const c = C[i], d = i - f, near = Math.exp(-(d * d) / .9), side = clamp(d, -1, 1), e = outQ(clamp((age - i * 16) / 480, 0, 1)); if (load) { if (d < .6 && (!c.p || !c.p.near && d > -8 && on.feed.some(ripe))) Object.assign(c, next(i), { t0: t }); } else ask(c);
      const o = { ...card({ x: (i - (n - 1) / 2) * gap + side * 74 * (1 - near) * soft(0, 1, Math.abs(d) + .2), y: -42 - near * 16 + 60 * (1 - e), s: .74 + near * .42, ry: -side * 62 * (1 - near * .9), z: near * 120, a: e }), ord: -Math.abs(d) };
      if (load) { const k = c.p ? clamp((t - c.t0) / 260, 0, 1) : 0; o.t = LK.none; if (k) { o.u = c.o || LK.none; o.mix = k; } } else Object.assign(o, skin2(c, t));
      if (J === 'trash') { const g = clamp((-d - .35) / 1.7, 0, 1); if (g > 0) { o.y += g * g * 250; o.rx = -g * 70; o.a *= 1 - soft(.45, 1, g); o.s *= 1 - g * .3; } } else if (!load) { const g = io(clamp((-d - .25) / 1.6, 0, 1)); o.y = mix(o.y + 72, -172, g) - hump(g) * 30; o.s = mix(o.s * .86, .5, g); }
      if (o.a > .01) L.push(o);
    } return L.sort((a, b) => a.ord - b.ord);
  }

  const DRAW = { stack, fill, flip: flip1 };
  function lay2(now2, dt) { // Moves everything on and returns the slabs, placed in the window. Runs faster at the end, so nobody waits for the animation.
    if (on.end) on.skew += dt * 1.4; const t = now2 + on.skew; on.t = t; on.dt = dt; on.p = on.end ? mix(1, on.p, Math.exp(-dt / 60)) : mix(on.goal, on.p, Math.exp(-dt / 260)); const B = on.box; if (B) { const k = B.to ? clamp((t - B.to[1]) / 420, 0, 1) : 1; if (B.to && k > .5 && B.g !== B.to[0]) { B.g = B.to[0]; on.name?.(byId[B.g]); } const c1 = rgb1(byId[B.g]?.i ?? 0); B.c = B.c ? B.c.map((v, i) => mix(c1[i], v, Math.exp(-dt / 110))) : c1; if (k >= 1) B.to = null; const e = B.to ? hump(k) : 0; B.dy = e * 20; B.a = 1 - e; }
    const [cx, cy, k] = on.at(), Z = on.sink, z = Z ? clamp((now2 - Z.t0) / 460, 0, 1) : 0, a = Z ? 1 : on.cover ? soft(0, 200, t - on.seen) * (on.gone ? 1 - soft(0, 110, now2 - on.gone) : 1) : 1; const L = DRAW[on.kind](t);
    return L.map((o, i) => { const e = z ? clamp(z * 1.3 - i / L.length * .3, 0, 1) ** 2 : 0, x = cx + o.x * k, y = cy + o.y * k; return { ...o, x: e ? mix(x, Z.x + (rnd(i) - .5) * 260, e) : x, y: e ? mix(y, Z.y, e) : y, s: o.s * k * (1 - .45 * e), rz: o.rz + (rnd(i + 9) - .5) * 50 * e, eye: e ? 0 : o.eye, a: o.a * a * (1 - e) }; });
  }
  const free1 = () => { if (!stage.classList.contains('held')) return; stage.classList.replace('held', 'freed'); setTimeout(() => stage.classList.remove('freed'), 280); }; // The buttons and names fade back in
  const stop = () => { if (!on) return; [...on.cards, ...on.feed].forEach(drop); free1(); on = null; dirty = 3; };
  return {
    get on() { return !!on; }, get open() { return !!on?.open; },
    start(job, at, o = {}) { // o.list: the items, in the order they're handled. o.cover: hides everything else, after o.wait milliseconds.
      stop(); const t = performance.now(), kind = OPT.wait in DRAW ? OPT.wait : 'stack', N = o.list?.length || 0, n = job === 'load' ? 0 : clamp(Math.round((o.ms || 0) / BEAT), Math.min(N, 5), Math.min(N, 400)), many = kind === 'flip' ? job === 'load' ? 17 : Math.min(N, 25) : n;
      on = { job, kind, at, t, dt: 16, t0: t, skew: 0, seen: o.cover ? Infinity : t, cover: o.cover, wait: o.wait || 0, goal: 0, p: 0, end: 0, sent: 0, landed: 0, last: -1e4, hit: -1e4, feed: [], cards: Array.from({ length: job === 'load' && kind === 'stack' ? 0 : many }, (_, i) => { if (job === 'load') return {}; const j = many > 1 ? Math.round(i * (N - 1) / (many - 1)) : 0, p = o.list[j]; return { p, near: o.list.slice(j + 1, Math.min(j + 5, many > 1 ? Math.round((i + 1) * (N - 1) / (many - 1)) : N)).filter(q => q.g === p.g) }; }), bin: o.bin, name: o.name, place: o.place };
      if (kind === 'stack' && (job === 'move' || job === 'undo')) { on.box = { g: on.cards[0]?.p.g, dy: 0, a: 1 }; on.name?.(byId[on.box.g]); } dirty = 3; return job === 'load' || kind === 'fill' ? null : Promise.all(on.cards.slice(0, 8).map(ask));
    },
    say(p) { if (on) on.goal = Math.max(on.goal, clamp(p, 0, 1)); }, feed(id, kind) { if (!on || on.feed.length > 30) return; const c = { p: { id: -id, kind, near: true } }; on.feed.push(c); ask(c); },
    async finish(max = 330) { const me = on; if (!me) return; me.goal = 1; if (me.seen === Infinity) { if (!(me.v > 0)) return stop(); me.back = performance.now(); return free1(); } me.end = performance.now(); while (on === me && !me.done && performance.now() - me.end < max) await nap(16); if (on !== me || !me.cover) return; me.gone = performance.now(); await nap(110); if (on !== me) return; me.v = 1; me.back = performance.now(); free1(); }, // Lets the last ones land first
    async sink(x, y) { const me = on; if (!me || me.sink) return; me.sink = { x, y, t0: performance.now() }; await nap(480); if (on === me) stop(); }, stop, // Drops into the pile of files below
    list: (t, dt) => (on && !on.cover ? (dirty = 3, lay2(t, dt)) : []),
    hide(t) { // How much of the normal window to hide, from 0 to 1
      if (!on?.cover) return 0; if (on.back) { const v = on.v * (1 - soft(0, 260, t - on.back)); if (v <= 0) stop(); else dirty = 3; return v; } if (t - on.t0 < on.wait) { if (dirty <= 0) dirty = 1; return 0; } stage.classList.add('held'); const v = on.v = soft(0, 200, t - on.t0 - on.wait); if (v >= 1 && on.seen === Infinity) on.seen = t; dirty = 3; return v;
    },
    paint(t, dt) { // Draws the scene by itself, once everything else is hidden
      const L = lay2(t, dt), B = on.box, [cx, cy, k] = on.at(); E.begin(); let F = []; if (B) {
        const kk = DD / cam.F, a = soft(0, 200, t - on.seen) * (on.gone ? 1 - soft(0, 110, t - on.gone) : 1), w = 340 * k, x = cx + 250 * k, y = cy + (84 + B.dy) * k, h = 262 * k, tab = clamp(w * .06, 14, 20), c = B.c;
        E.shadow(at(x, y - 2), cam.r, cam.u, w * .92 * kk, 24 * kk, 12 * kk, 24 * kk, .34 * a); E.folder(at(x, y - h / 2), cam.r, cam.u, w * kk, h * kk, 28 * k * kk, LK.back * a, c.map(v => mix(LK.night ? .10 : 1, v, LK.night ? .55 : .42)), .9, w * .42 * kk, tab * kk); F = [{ x, y: y - 82 * k, w, h: 164 * k, r: 28 * k, c, a, hot: 0, top: 74 * k }]; on.place?.(x - w / 2, y - 164 * k, w, a * B.a, k);
      } E.end(cam, W, H, LK, null, 0, dpr); SL.draw(L, W, H, dpr, S.yx * .22, LK, GL.grab); if (F.length) GL.draw(F, W, H, dpr, S.yx * .22, LK); lids(dt); E.show(); DROPS.look(false); dirty = 3;
    },
  };
})();
