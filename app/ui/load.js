/* ---------- Loading: the top slab flips to the back until they form the logo and it opens its eyes ---------- */
const spring = (z, f) => t => { if (t >= 1) return 1; const w = 6.2832 * f, d = w * Math.sqrt(1 - z * z); return 1 - Math.exp(-z * w * t) * (Math.cos(d * t) + z * w / d * Math.sin(d * t)); }, setE = spring(.74, 1.15), popE = spring(.5, 1.5);
const SLAB = { w: 640, h: 446, d: 50, r: 74, rim: 0, z: 0, rx: 0, ry: 0, rz: 0, a: 1, mix: 0, eye: 0, lid: 1 }; // The folders on the home screen are drawn with the same slabs
/* On a phone the name stands below the logo. Both are centered as one, a little above the middle. In the units of a slab: the name's width, height and distance from the middle of the front slab, and the middle of the two together.
   app/src-tauri/ios/LaunchScreen.storyboard shows the same two at the same place, so change both. Its picture is .66 of the screen's width, and the middle of it is at 45% of the height. */
const CREST = { w: 563, h: 133.6, top: 557, mid: 203, k: .66 / 1040, at: .45 };
const crest = () => { const e = S.view === 'first' && S.fs === 'ask' && $('.ask1', ui), y0 = SAFE.t, y1 = e ? e.offsetTop : 0, k = Math.min(W * CREST.k, e ? (y1 - y0 - 36) / 900 : 1); return [W / 2, (e ? (y0 + y1) / 2 : H * CREST.at) - CREST.mid * k, k]; }; // Above the card about the photo library it stands in the middle of what's left
const LOAD = (() => {
  const STACK = [[0, 0, -8, 1], [-7, 157, -3, .895], [17, 237, 3, .842]]; // Stacked like the logo
  let tw = [], deck = [], order = [], run = 0, eyes = false, name = null, spot = () => [W / 2, H * .37, .5]; const sleep = nap, wait = async (ms, my) => { await sleep(ms); return my === run; };
  const at = i => { const [x, y, r, s] = STACK[i], [cx, cy, k] = spot(); return { x: cx + x * k, y: cy + y * k, rz: r, s: s * k, z: 0, rx: 0, ry: 0 }; };
  const to = (o, v, ms, e = setE, delay = 0) => new Promise(done => { for (const t of tw) if (t.o === o) for (const k in v) delete t.v[k]; tw.push({ o, v: { ...v }, f: null, t0: performance.now() + delay, ms, e, done }); });
  const off = () => tw.filter(t => t.o === name); // Stops the slabs. The name goes on.
  const step = now => { for (const t of tw) { if (now < t.t0) continue; t.f ??= Object.fromEntries(Object.keys(t.v).map(k => [k, t.o[k] ?? 0])); const x = Math.min(1, (now - t.t0) / t.ms), y = t.e(x); for (const k in t.v) t.o[k] = t.f[k] + (t.v[k] - t.f[k]) * y; if (x >= 1) { t.end = true; t.done(); } } tw = tw.filter(t => !t.end); write(); };
  const below = () => { const [x, y, k] = spot(); return { x: x - CREST.w / 2 * k, y: y + CREST.top * k, k }; }, write = () => { if (!name) return; const { e, x, y, k, a } = name; e.style.transform = `translate(${x.toFixed(2)}px, ${y.toFixed(2)}px) scale(${k.toFixed(5)})`; e.style.opacity = a; }; // The name below the logo, in the same units as the slabs
  const sine = t => t * t, blink = o => to(o, { lid: .06 }, 80, sine).then(() => to(o, { lid: 1 }, 240, popE));
  async function over(my, T) { // Slide the top slab out and put it at the back
    const [a, b, c] = deck, k = spot()[2], p = at(0), e = at(2); to(a, { x: p.x + (PH ? 505 : 575) * k, y: p.y - 40 * k, rz: PH ? 5 : 9, ry: PH ? 58 : 34, rx: -8, z: 150, s: k * 1.05 }, T * .5, io); /* A phone is too narrow for a slab lying flat, so it turns further */ to(b, at(0), T * 1.25, popE, T * .22); to(c, at(1), T * 1.25, popE, T * .3);
    if (a.eye) { to(a, { lid: .05 }, T * .22, sine).then(() => { a.eye = 0; a.lid = 1; }); b.lid = .05; sleep(T * .5).then(() => { if (my !== run) return; b.eye = 1; to(b, { lid: 1 }, 260, popE); }); }
    if (!await wait(T * .5, my)) return false; deck = [b, c, a]; order = [a, c, b]; to(a, { ...e, rz: e.rz + 2 }, T * .52, io).then(() => my === run && to(a, { rz: e.rz }, 200, outQ)); return wait(T * .52, my);
  }
  function set() { // Where it starts before falling. The first one peeks in at the top edge. An iPhone already shows the finished logo on its launch screen, at the same place and size, so there it starts as the logo.
    if (IOS) return whole();
    run++; tw = off(); deck = ['dune', 'sea', 'hill'].map(k => ({ ...SLAB, t: FLAT[k] })); order = [deck[2], deck[1], deck[0]]; eyes = false;
    [2, 1, 0].forEach((i, n) => { const g = at(i); Object.assign(deck[i], g, { y: g.y - Math.min(H * .6, g.y - 60 * spot()[2]), rx: 50, rz: g.rz + [18, -15, 12][i], a: n ? 0 : 1 }); });
  }
  function whole() { if (!name) { const e = document.createElement('div'); e.className = 'name0'; e.innerHTML = WORD; stage.append(e); name = { e, a: 1 }; } Object.assign(name, below()); write(); run++; tw = off(); deck = ['dune', 'sea', 'hill'].map((k, i) => ({ ...SLAB, t: FLAT[k], ...at(i), eye: i ? 0 : 1 })); order = [deck[2], deck[1], deck[0]]; eyes = true; }
  async function open(until) { // Three slabs drop and form the logo. Keeps flipping until `until` is done.
    set(); const my = run; let ready = false; until.then(() => { ready = true; }, () => { ready = true; });
    if (IOS) { if (!await wait(160, my)) return; blink(deck[0]); if (!await wait(420, my)) return; while (!ready) if (!await over(my, 640) || !await wait(220, my)) return; return; }
    [2, 1, 0].forEach((i, n) => { const o = deck[i]; if (n) to(o, { a: 1 }, 120, outQ, n * 95); to(o, at(i), 620, setE, n * 95); });
    if (!await wait(500, my) || !await over(my, 400)) return; eyes = true; to(deck[0], { eye: 1 }, 380, popE); if (!await wait(260, my)) return; blink(deck[0]); if (!await wait(300, my)) return; while (!ready) if (!await over(my, 640) || !await wait(220, my)) return;
  }
  const clear = my => { if (my === run) { deck = []; order = []; tw = off(); } };
  return {
    step, set, open, at: f => { spot = f; }, get list() { return order; }, get on() { return order.length > 0 || tw.length > 0; }, get moving() { return tw.length > 0; },
    stay(ms = 300, e = outQ) { deck.forEach((o, i) => to(o, at(i), ms, e)); if (name) to(name, below(), ms, e); }, // When the window is resized, or the logo makes room for something
    async named() { // The name goes up to where the top bar has it, or fades where there's no top bar
      const o = name; if (!o) return; const r = $('.brand .wd', ui)?.getBoundingClientRect(), s = stage.getBoundingClientRect(); if (!r?.width) { await to(o, { a: 0 }, 180, outQ); o.e.remove(); if (name === o) name = null; return; }
      stage.classList.add('naming'); await to(o, { x: r.left - s.left, y: r.top - s.top, k: r.height / CREST.h }, 620, io); await sleep(300); o.e.remove(); if (name === o) name = null; stage.classList.remove('naming'); // By now the logo next to it has appeared too
    },
    give() { const L = deck; run++; deck = []; order = []; tw = off(); return L; }, // The folders on the home screen take over the slabs
    async logo(x, y, k) { const my = ++run; tw = off(); deck.forEach((o, i) => { const [a, b, r, s] = STACK[i]; to(o, { x: x + a * k, y: y + b * k, rz: r, s: s * k, z: 0, rx: 0, ry: 0 }, 620, io); }); await sleep(560); if (my !== run) return; deck.forEach(o => to(o, { a: 0 }, 140, outQ)); await sleep(150); clear(my); }, // Becomes the logo at the top left
    async become(to) { // Opening straight into sorting: each slab grows into a file, and its picture changes to that file
      const my = ++run; tw = off(); deck.forEach((o, i) => { const v = to[i], k = o.s; if (o.eye) this.shut(o); if (!v) { this.to(o, { y: o.y + 60, s: k * .8, a: 0 }, 380, sine); return; } if (v.im) { o.u = v.im; this.to(o, { mix: 1 }, 380, io, 60 + i * 40); } this.to(o, { x: v.x, y: v.y, w: v.w / k, h: v.h / k, r: v.r / k, d: 26 / k, rz: v.rz, rx: 0, ry: 0, z: 0, a: Math.max(v.a, .02) }, 640, io, i * 40); });
      await sleep(740); if (my !== run) return; deck.forEach(o => to[deck.indexOf(o)] && this.to(o, { a: 0 }, 200, outQ)); await sleep(220); clear(my);
    }, to, shut: o => to(o, { lid: .05 }, 150, sine).then(() => { o.eye = 0; }),
    async sink(x, y) { const my = ++run; tw = off(); deck.forEach((o, i) => { o.eye = 0; to(o, { x: x + (i - 1) * 60, y, s: o.s * .55, rz: [-14, 9, 20][i], a: 0 }, 420, sine, i * 50); }); await sleep(540); clear(my); }, // Sinks into the pile of files below
  };
})();
let SL, GL, FLAT = {}; // FLAT: the three loading images
async function flats() { for (const k in HUE) HUE[k].none = SL.chip(HUE[k].none); tint(); await Promise.all([['dune', [.96, .5, .3]], ['sea', [.35, .5, .95]], ['hill', [.3, .7, .5]]].map(async ([k, c]) => { try { const im = await createImageBitmap(await (await fetch(`load/${k}.webp`)).blob()); FLAT[k] = { t: E.big(im), as: im.width / im.height, c: E.tone(im) }; } catch { FLAT[k] = SL.chip(c); } })); } // If an image can't be read, use a flat color
