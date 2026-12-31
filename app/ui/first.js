/* ---------- First run: what to sort, where to look, importing ---------- */
// S.pk chosen kinds, S.shown chosen kinds as saved, S.kc how many of each kind to sort, S.at paths of chosen folders, S.hand sources changed by hand, S.got status of each connection, S.term time range, S.open whether sorting has ever started, S.picks kinds at the last import
Object.assign(S, { hot: {}, bind: null, tab: 'base', usage: null, fs: 'what', at: new Set(), hand: new Set(), got: new Map(), my: [], open: false, run: 0, picks: '', shown: '', real: new Set() });
const read1 = () => new Set(S.picks.split(' ').filter(Boolean)), keep2 = () => { S.shown = [...S.pk].join(' '); keepSet('shown', S.shown); S.was1 = S.was2 = null; }, opened = () => { S.open = true; keepSet('open', 1); keep2(); }; // read1: kinds that have been imported at least once
const ANY = 'photo video shot doc memo voice', FINDS = { pic: ['photo video shot', 'photo video shot'], sh: ['shot', 'shot'], vi: ['video shot', 'video shot'], dl: [ANY, 'photo video shot doc'], dt: [ANY, 'photo video shot doc'], dc: [ANY, ANY], ob: ['memo', 'memo'], an: ['memo', 'memo'], fd: [ANY, ''], cl: [ANY, ''], dr: [ANY, ''], my: [ANY, ANY] }; // The kinds each source can have, and the ones that select it by default
const flags = ['photo', 'video', 'shot', 'memo', 'doc', 'voice'].map((id, i) => mark({ id, pk: true, i, n: 0, lit: 0 })); // One slab for each kind
const seen = m => S.view === 'first' && (S.fs === 'what' || !S.open && S.fs === 'where' && S.pk.has(m.id)), any = (s, k) => FINDS[s.id][k].split(' ').some(x => S.pk.has(x)), spotAt = path => sources.find(s => s.path === path && !s.root);
const TERM = live(() => [['all', tr('All')], ['year', tr('This year')], ['month', tr('Past month')]]), since = k => (k === 'all' ? -1e15 : k === 'year' ? Date.UTC(Dt(nowLocal()).getUTCFullYear(), 0, 1) : nowLocal() - 30 * DAY);
const SIGN = { // The icon engraved on a slab when there's no file to show
  photo: 'M-58-44h116a14 14 0 0 1 14 14v60a14 14 0 0 1-14 14h-116a14 14 0 0 1-14-14v-60a14 14 0 0 1 14-14zM-70 26l36-34 28 26 26-30 50 46M34-16a9 9 0 1 0-18 0 9 9 0 1 0 18 0',
  video: 'M-58-44h116a14 14 0 0 1 14 14v60a14 14 0 0 1-14 14h-116a14 14 0 0 1-14-14v-60a14 14 0 0 1 14-14zM-14-22l36 22-36 22z',
  shot: 'M-72-22v-14a12 12 0 0 1 12-12h16M44-48h16a12 12 0 0 1 12 12v14M72 22v14a12 12 0 0 1-12 12h-16M-44 48h-16a12 12 0 0 1-12-12v-14M-30-16h60M-30 8h38',
  memo: 'M-46-52h92a12 12 0 0 1 12 12v56l-36 36h-68a12 12 0 0 1-12-12v-80a12 12 0 0 1 12-12zM58 16h-24a12 12 0 0 0-12 12v24M-32-24h64M-32 0h40',
  doc: 'M-32-56h44l36 36v64a12 12 0 0 1-12 12h-68a12 12 0 0 1-12-12v-88a12 12 0 0 1 12-12zM12-56v24a12 12 0 0 0 12 12h24M-22 8h46M-22 30h30',
  voice: 'M-66-10v20M-44-28v56M-22-14v28M0-50v100M22-32v64M44-16v32M66-8v16',
};
const plateArt = new Map(); function plate(id) { // Artwork for an engraved slab
  const key = id + dark; if (plateArt.has(key)) return plateArt.get(key); const c = document.createElement('canvas'), g = c.getContext('2d'); c.width = 572; c.height = 398; const [a, b, k] = dark ? ['#3a4150', '#262b36', '#eef0f4'] : ['#ffffff', '#dfe5ee', '#23262e'], f = g.createLinearGradient(0, 0, 200, 398); f.addColorStop(0, a); f.addColorStop(1, b); g.fillStyle = f; g.fillRect(0, 0, 572, 398);
  if (id) { g.translate(286, 199); g.scale(1.5, 1.5); g.lineCap = g.lineJoin = 'round'; const s = new Path2D(SIGN[id]); g.lineWidth = 6; g.save(); g.translate(0, 1.4); g.strokeStyle = dark ? '#0000008c' : '#ffffff'; g.stroke(s); g.restore(); g.strokeStyle = k; g.stroke(s); }
  const o = { t: E.big(c), as: 572 / 398, c: E.tone(c), top: 0 }; plateArt.set(key, o); return o;
}
const n0 = m => !!m.face?.[0]?.sign; // Whether the slab was showing its icon
async function glance() { // Shows two recently saved files of each kind on the slabs. They aren't added to the queue.
  if (S.glance) return; S.glance = true; S.near1 = (await call('glance').catch(() => [])).map(make); await shine(S.near1);
}
async function faced() { // When starting a session, show files that still need sorting. Only kinds that were never imported fall back to recent files.
  const by = {}; for (const p of items) if (!p.lead && !p.g && !p.left && !p.bin && !p.gone) (by[p.kind] ??= []).push(p); const L = KINDS1.flatMap(k => (by[k] || []).sort((a, b) => b.t - a.t).slice(0, 5)), key = L.map(p => p.id).join(); if (S.faced === key) return; S.faced = key; await shine(L, m => by[m.id]);
  const none = flags.filter(m => !by[m.id]); if (!none.length) return; S.near1 ??= (await call('glance').catch(() => [])).map(make); await shine(S.near1, m => none.includes(m));
}
async function shine(L, some = () => true) {
  await Promise.all(flags.filter(some).map(async m => {
    const face = [], old = (m.face || []).filter(f => !f.sign); let free = !old.length; const drop1 = () => { if (!free) { free = true; old.forEach(f => E.drop(f.t)); } }; setTimeout(() => { if (!m.face) { m.face = [{ sign: true, t0: 0 }]; dirty = 3; } }, 350); // If an image takes a while, as with video, show the icon in the meantime
    for (const p of L.filter(p => p.kind === m.id)) {
      if (face.length > 1) break; if (p.kind === 'voice') await Promise.race([waves(p), nap(1500)]); let im = drawn1(p) ? PAGES.paint(p, 1.8) : false; for (let i = 0; im === false && i <= LATE.length; i++) { im = await fetchIm(p.kind === 'doc' ? `/p/${p.id}/0/640` : `/v/${p.id}/640`).catch(() => null); if (im === false) await nap(LATE[i] || 0); } if (!im) continue;
      const o = { t: E.big(im), as: im.width / im.height, c: E.tone(im), top: drawn1(p) || p.kind === 'doc' ? 1 : 0, t0: 0, on: n0(m) }; im.close?.(); face.push(o); m.face = [...face]; drop1(); dirty = 3;
    }
    if (!face.length) { m.face = [{ sign: true, t0: 0 }]; drop1(); } dirty = 3;
  }));
}
function skin(m, n, t, none) { // The image on a slab. Blank until it's loaded, then fades in.
  const f = m.face?.[n]; if (!f) return { t: none, u: none, mix: 0 }; f.t0 ||= t + m.i * 70; const k = still ? 1 : clamp((t - f.t0) / 420, 0, 1), im = f.sign ? plate(m.id) : f; if (k < 1) dirty = 3; return k < 1 ? { t: f.on && !n ? plate(m.id) : none, u: im, mix: io(k) } : { t: im, u: none, mix: 0 };
}
function stand() { // Fit the slabs as large as possible in the space left by the text and card
  const e = $('.flow', ui), side = e ? e.offsetWidth + 24 : 0, w = W - side, y0 = 84, h = H - y0 - (S.fs === 'what' ? TUB() + 44 : 24), L = flags.filter(seen), n = L.length; if (!n) return; let b = { k: 0 };
  for (let c = 1; c <= n; c++) { const r = Math.ceil(n / c), k = Math.min(.42, (w - 60) / c / 800, h / r / 660) * (1 - .1 * (c * r - n) / c); if (k > b.k) b = { k, c, r }; }
  const { k, c, r } = b, dy = Math.min(h / r, k * 720); L.forEach((m, i) => { const a = Math.floor(i / c), q = Math.min(c, n - a * c); m.to = [(i % c - (q - 1) / 2) * Math.min((w - 40) / c, k * 880) + w / 2, y0 + h / 2 + (a - (r - 1) / 2) * dy - 88 * k, k]; });
}
function plates(dt) { // Chosen slabs stand up and float; the others lie flat
  const out = [], e = still ? 1 : 1 - Math.exp(-dt / 120), move = (m, f, v, lim) => { const d = v - (m[f] ?? v); m[f] = Math.abs(d) < lim ? v : (dirty = Math.max(dirty, 2), m[f] + d * e); };
  for (const m of flags) {
    const on = seen(m); if (on && m.la < .02) { m.px = m.to?.[0]; m.py = m.to?.[1]; m.pk1 = m.to?.[2]; } move(m, 'la', on ? 1 : 0, .004); if (!m.to || m.la < .02) continue; if (on) { move(m, 'px', m.to[0], .1); move(m, 'py', m.to[1], .1); move(m, 'pk1', m.to[2], .0004); } move(m, 'lit', S.pk.has(m.id) ? 1 : 0, .003);
    const k = m.pk1 * m.sq, l = Math.min(1, m.lit + m.hv * .45), z = TILT[m.i % 5], a = m.la * (.93 + .07 * m.lit), y = m.py + (1 - m.la) * 70 - m.lit * 26 * k - m.hv * 14 * k, none = plate('');
    out.push({ ...SLAB, x: m.px + (20 + 24 * l) * k, y: y + (46 + 34 * l) * k, rz: -z * .9 * (1.2 + l * .4), s: k * .92, rx: LEAN + 16 * (1 - l), d: 56, rim: 34, a: a * .9, back1: true, ...skin(m, 1, now, none) }, { ...SLAB, x: m.px, y, rz: z * (1.25 - .5 * l), s: k, rx: LEAN * (1.5 - 1.1 * l), z: 60 * l, d: 70, rim: 34, a, ...skin(m, 0, now, none) });
  } return out;
}
const hunt1 = () => { const w = S.pit.read[0]; return [w / 2, H * .43, Math.min(1, w / 760, H / 820)]; }; // The middle and size of what shows while loading
function sift() { // Only puts items of the chosen kinds, folders and range on the table
  const from = since(S.term), some = narrowed(), T = TERM.map(([k]) => [k, since(k)]), c = S.cnt = { all: 0, year: 0, month: 0 }, by = new Map(), kc = S.kc = {}; S.found = by;
  for (const p of items) { if (p.lead || p.g || p.left || p.bin || p.gone || p.demo) { p.out = 0; continue; } const far = some && !p.sp.some(within); if (!far && p.t >= from) kc[p.kind] = (kc[p.kind] || 0) + 1; if (!S.pk.has(p.kind)) { p.out = 's'; continue; } if (far) { p.out = 'f'; continue; } for (const id of places1(p)) by.set(id, (by.get(id) || 0) + 1); for (const [k, t] of T) if (p.t >= t) c[k]++; p.out = p.t >= from ? 0 : 't'; }
}
function heapUp(dur = 760, raw) { const was = new Set(S.seek ? [] : S.heap); const mix = !!S.seek; if (mix) S.dkx = 0; change(() => { S.seek = null; raw ? take(raw) : sift(); index(mix); if (raw) relist(); draw(); }, { dur, e: outQ }); deskIn().forEach(p => { if (!was.has(p)) fall(p, 700); }); }
const wider = () => { const k = TERM.findIndex(t => t[0] === S.term), L = S.open ? TERM.slice(0, k).reverse().map(([id, name]) => { const t = since(id); return [id, id === 'all' ? tr('the rest') : name, items.reduce((n, p) => n + (p.out === 't' && p.t >= t), 0)]; }).filter(x => x[2]) : [], n = !L.length && S.open && narrowed() ? items.reduce((n, p) => n + (p.out === 'f'), 0) : 0; return L[0] || (n ? ['dirs', tr('the other folders'), n] : null); }; // If anything is left outside the range: [next range, label, count]
const mind = m => { S.pk.has(m.id) ? S.pk.delete(m.id) : S.pk.add(m.id); m.sv = S.pk.has(m.id) ? 5 : -3; change(() => { if (S.open) { sift(); index(); } draw(); }, { dur: 420, e: outQ }); }; // Adds or removes something from what to sort
function shops() { // Sources to choose from. Folders added by hand are listed separately.
  const known = new Set([...B.places, ...(S.more?.L || [])].map(s => s.path)), own = [...S.my, ...sources.filter(s => !s.root && !known.has(s.path) && !S.my.some(m => m.path === s.path)).map(s => ({ id: 'my', name: s.name, path: s.path, cloud: s.cloud }))], of = f => B.places.filter(s => f(s.id) && (any(s, 0) || spotAt(s.path))), more = S.more?.for === [...S.pk].join() ? S.more.L.filter(s => !spotAt(s.path)) : [];
  return [[HERE(), of(k => !['cl', 'dr', 'ob', 'an'].includes(k))], [tr('Folders found'), more], [tr('Note apps'), of(k => k === 'ob' || k === 'an')], [tr('Cloud folders'), of(k => k === 'cl')], [tr('Drive|Drives'), of(k => k === 'dr')], [tr('Other folders'), own]];
}
const shop = () => shops().flatMap(([, L]) => L), held1 = s => S.open && !!spotAt(s.path), chosen = () => shop().filter(s => held1(s) || S.at.has(s.path)), fresh1 = () => chosen().filter(s => !held1(s) && S.got.get(s.path)?.st !== 'done');
const preset = () => S.open || shop().forEach(s => { if (S.hand.has(s.path) || held1(s) || S.got.has(s.path)) return; any(s, 1) ? S.at.add(s.path) : S.at.delete(s.path); });
const go1 = () => { const n = fresh1().length; return btn('fread', n ? tr('Load files') : tr('Next'), 1, !chosen().length); };
const tally1 = s => KINDS1.map((k, i) => s.n[i] && tr('{0} ({1})', KIND[k], num1(s.n[i]))).filter(Boolean).join(AND()), KINDS1 = ['photo', 'video', 'shot', 'memo', 'doc', 'voice']; // KINDS1: in the order of KINDS in look.rs
async function hunt() { // Searches folders outside the list for files of the chosen kinds. Press again to stop.
  if (S.hunt) { S.hunt = null; call('unlook').catch(() => {}); return draw(); }
  const me = S.hunt = {}, kinds = [...S.pk]; S.more = null; draw(); const left = timer('look'), r = await call('look', { kinds, tell: heard(([n, done]) => { const e = me === S.hunt && $('.seek i', ui); if (e) e.textContent = [tr('Checked {0} folder|Checked {0} folders', num1(n)), soon(left(done))].join(AND('，')); }) }).catch(() => []); if (me !== S.hunt) return; left.end();
  S.hunt = null; S.more = { for: kinds.join(), L: (r || []).map(s => ({ id: 'fd', ...s })) }; if (S.view !== 'first' || S.fs !== 'where') return; draw(); $('.found', ui)?.scrollIntoView({ block: 'nearest', behavior: still ? 'auto' : 'smooth' });
}
const quit1 = () => { if (S.hunt) { S.hunt = null; call('unlook').catch(() => {}); } };
function pin(b) { const k = b.dataset.at1; S.hand.add(k); S.at.has(k) ? S.at.delete(k) : S.at.add(k); b.setAttribute('aria-pressed', S.at.has(k)); $('.two .pri', ui).outerHTML = go1(); }
const OOPS = { app: () => tr('Programs on this computer use this folder, so it can’t be sorted'), auto: () => tr('Allow Notes in System Settings > Privacy & Security > Automation'), off: () => tr('Folder not found'), denied: () => (B.os === 'win' ? tr('You don’t have permission to view this folder') : tr('Allow access in System Settings > Privacy & Security')) };
function opening(count) {
  const x = S.fs === 'where' ? exit1('fback') : S.open && S.fs === 'what' ? exit1('fend') : '', logo = x ? '' : `<h1 class="brand still1"><span><i class="mk ${icon}"></i>${WORD}</span></h1>`, set2 = round('prefs', tr('Settings'), 'gear', '', CMD(',')), calm = S.fsWas === S.fs ? ' still' : ''; S.fsWas = S.fs;
  const terms = () => `<div class="pick term" role="group" aria-label="${tr('Period to sort')}">${TERM.map(([k, t]) => `<button data-term="${k}" aria-pressed="${S.term === k}"${S.cnt[k] ? '' : ' disabled'}>${t}<i>${num1(S.cnt[k])}</i></button>`).join('')}</div>`;
  if (S.fs === 'what' && S.open) { const had = read1(), more = [...S.pk].some(k => !had.has(k)); return x + `<div class="acts">${btn('fmore', tr('Add location'))}${round('prefs', tr('Settings'), 'gear', '', CMD(','))}</div>` + tub(`<p class="ask"><b>${tr('Choose what to sort')}</b><span>${tr('{0}', count)}</span></p>${dirsBtn()}${terms()}${btn('fpick', more ? tr('Load files') : tr('Start sorting'), 1, !S.pk.size || !more && !S.n, 'ar')}`, ' many'); }
  if (S.fs === 'what') return x + logo + set2 + tub(`<p class="ask"><b>${tr('Choose what to sort')}</b><span>${tr('Your original files stay where they are')}</span></p>${btn('fnext', tr('Next'), 1, !S.pk.size, 'ar')}`);
  if (S.fs === 'where') {
    const tips = [S.pk.has('memo') && tr('Reads txt and md files, and exports from Evernote, Notion and Google Keep, as notes'), S.pk.has('memo') && B.places.some(s => s.path === 'app:apple-notes') && tr('macOS asks for permission the first time Apple Notes is loaded. Locked notes are not read.'), B.places.some(s => s.cloud) && tr('Photos and videos that are only in the cloud are not downloaded. Only their previews are loaded.')].filter(Boolean);
    return x + set2 + `<div class="flow list tall${calm}"><h2>${tr('Choose locations')}</h2><p class="say">${tr('Loads the files in the locations you choose')}</p><div class="scr">${shops().map(([t, L], i, A) => (L.length || i === 0 || i === A.length - 1 || i === 1 && S.more && !S.hunt ? `<section${i === 1 ? ' class="found"' : ''}><h3>${t}</h3><ul>${L.map(s => { const on = held1(s); return `<li><button data-at1="${esc(s.path)}" aria-pressed="${on || S.at.has(s.path)}"${on ? ' disabled' : ''}><span><b class="cut">${esc(nameOf(s))}</b>${s.n ? `<i>${tally1(s)}</i>` : ''}<i class="cut${on || s.say ? '' : ' tail'}" title="${esc(s.say ? tr(s.say) : s.path)}">${on ? tr('Connected') : s.say ? esc(tr(s.say)) : `<bdi>${esc(s.path)}</bdi>`}</i></span><svg class="ck"><use href="#ck"/></svg></button></li>`; }).join('')}${i === 0 ? `<li><button data-do="seek" class="add seek"><span><b>${S.hunt ? tr('Searching') : (B.os === 'win' ? tr('Find folders on this PC') : tr('Find folders on this Mac'))}</b><i>${S.hunt ? '&nbsp;' : tr('Only checks folder and file names')}</i></span><svg class="ic"><use href="#${S.hunt ? 'x' : 's'}"/></svg></button></li>` : i === 1 && !L.length ? `<li class="none2">${tr('No more folders found')}</li>` : ''}${i === A.length - 1 ? `<li><button data-do="fadd" class="add"><b>${tr('Add folder')}</b><svg class="ic"><use href="#p"/></svg></button></li>` : ''}</ul></section>` : '')).join('')}${tips.length ? `<div class="tips">${tips.map(t => `<p>${t}</p>`).join('')}</div>` : ''}</div><div class="two">${btn('fback', tr('Back##step'))}${go1()}</div></div>`;
  }
  const L = shop().filter(s => S.got.has(s.path)), busy = !!S.seek, [hx, hy, hk] = hunt1(), none = !busy && !S.cnt.all;
  return logo + (busy ? `<p class="seeking${S.seek.seen ? '' : ' in'}" style="left:${hx}px;top:${(hy + 186 * hk).toFixed()}px"><span>${esc(S.seek.at)}</span><b>${num1(S.seek.n)}</b><i>${S.seek.all ? tr('/ {0}', num1(S.seek.all)) : ''}</i><span class="eta">${esc(S.seek.left || '')}</span></p>` : '') + `<div class="flow list${calm}">${busy ? `<h2>${tr('Loading')}</h2>` : `<p class="cnt"><b>${count}</b><span>${tr('file to sort|files to sort', S.n)}</span></p>`}<ul class="got">${L.map(s => { const r = S.got.get(s.path), n = S.found.get(spotAt(s.path)?.id) || 0; return `<li class="${r.st}"><div><b class="cut">${esc(nameOf(s))}</b>${r.st === 'on' ? '<span class="run"></span><em></em>' : `<span>${r.st === 'done' ? (n ? tr('{0}', num1(n)) : tr('None')) : r.st === 'no' ? tr('Couldn’t be read') : ''}</span>`}</div>${r.st === 'no' ? `<p>${OOPS[r.why]?.() || OOPS.off()}</p>` : ''}</li>`; }).join('')}</ul>` + (busy ? '' : none ? `<p class="say">${tr('No files found. Try another location.')}</p>` : `${dirsBtn()}<h3>${tr('Period to sort')}</h3>${terms()}`) + `<div class="two">${busy ? btn('fback', tr('Back##step')) : none ? btn('fback', tr('Choose locations'), 1) : btn('fback', tr('Back##step')) + btn('fgo', tr('Start sorting'), 1, !S.n)}</div></div>`;
}
async function bring() { // Reads the chosen sources one by one
  const L = chosen(), my = ++S.run, picks = KINDS1.filter(k => S.pk.has(k) || S.open && read1().has(k)).join(' '), again = picks !== S.picks, on = () => my === S.run; keepSet('picks', picks); await flush(); if (!on()) return;
  if (!S.open) for (const s of sources.filter(s => !s.root && !L.some(l => l.path === s.path))) { await call('disconnect', { id: s.id }); S.got.delete(s.path); } // Chosen during first run, then removed
  L.forEach(s => { if (again || S.got.get(s.path)?.st !== 'done') S.got.set(s.path, { st: !again && held1(s) ? 'done' : 'wait' }); }); setSources(await call('sources')); const raw = await pull(); if (!on()) return; S.seek = { n: 0, at: '' }; change(() => { S.fs = 'read'; take(raw); index(); draw(); }, { dur: 700 });
  const t1 = performance.now(), found = (n, all = 0) => { S.seek.n = n; S.seek.all = all; const e = $('.seeking', ui); if (e) { $('b', e).textContent = num1(n); $('i', e).textContent = all ? tr('/ {0}', num1(all)) : ''; } }; if (!still) SCENE.start('load', hunt1); await nap(still ? 0 : 480); if (!on()) return; S.seek.seen = true;
  const todo = L.filter(s => S.got.get(s.path).st === 'wait'), many = todo.length; let nth = 0;
  for (const s of L) {
    const r = S.got.get(s.path); if (!on()) return; if (r.st !== 'wait') continue; r.st = 'on'; S.seek.at = many > 1 ? tr('Loading {0} ({1} of {2})', nameOf(s), ++nth, many) : tr('Loading {0}', nameOf(s)); S.seek.left = ''; draw(); const base = S.seek.n = S.n, at = performance.now(), left = reading(), later = todo.slice(todo.indexOf(s) + 1).reduce((a, s) => a + PACE.walk + (s.n ? KINDS1.reduce((n, k, i) => n + (S.pk.has(k) ? s.n[i] : 0), 0) : 0) * (PACE.read + PACE.same), 0); let raw = null;
    try { const had = spotAt(s.path)?.id, id = had ?? await call('connect', { path: s.path, name: s.name }); setSources(await call('sources')); if (had == null && narrowed()) { S.only = [...only0(), `${id}|`]; keepSet('only', JSON.stringify(S.only)); } /* A location added now is meant to be sorted */ await call('read', { source: id, quiet: false, tell: heard(m => { const [step, n, all] = m; if (step === 3) { if (on()) SCENE.feed(n, KINDS1[all]); return; } const rest = left(m), e = on() && $('.got .on .run', ui); if (e) e.textContent = step > 1 ? tr('Comparing copies') : step ? `${num1(n)} / ${num1(all)}` : tr('{0} found', num1(n)); if (!on()) return; if (step < 2) found(base + n, step ? base + all : 0); const run = performance.now() - at; SCENE.say((nth - 1 + run / Math.max(1, run + rest)) / many); S.seek.left = soon(rest + later); const t = $('.seeking .eta', ui); if (t) t.textContent = S.seek.left; }) }); left.end(); raw = await pull(); } catch (e) { if (!on()) return; r.st = 'no'; r.why = e; }
    if (!on()) return; if (raw) r.st = 'done'; await nap(Math.max(0, (still ? 0 : 420) - performance.now() + at)); if (!on()) return; if (raw) { take(raw); index(); relist(); S.seek.n = S.n; S.seek.all = 0; SCENE.say(nth / many); heapIn(); } draw();
  }
  for (const t0 = performance.now(); !still && on() && performance.now() - t0 < 1600 && !heapIn();) await nap(30);
  if (!still) { await nap(1700 - performance.now() + t1); await SCENE.finish(600); } if (!on()) return; const [x, y0, y1] = S.pit.read; SCENE.sink(x / 2, mix(y0, y1, .5)); heapUp(); S.picks = picks; S.checked = Date.now(); if (S.open) mates();
}
Object.assign(act, {
  fnext() { if (!S.pk.size) return; preset(); change(() => { S.fs = 'where'; draw(); }, { dur: 640 }); }, fread() { quit1(); bring(); }, seek() { hunt(); },
  begin() { hush(); S.brief = null; S.was1 ??= S.term; S.was2 ??= S.only; faced(); change(() => { S.view = 'first'; S.fs = 'what'; S.src = null; S.scroll = 0; S.hov = S.hovp = S.glide = null; sift(); index(); draw(); }, { dur: 780, delay: p => p.rnd[3] * 160 }); }, // Choose the kinds and range to sort
  fpick() { const had = read1(); if ([...S.pk].some(k => !had.has(k))) { S.brief = 'what'; S.got.clear(); S.at.clear(); return bring(); } keep2(); sort(); },
  fback() { if (S.fs === 'where' && S.brief === true) return act.fend(); S.run++; S.seek = null; SCENE.sink(S.pit.read[0] / 2, H * .6); quit1(); if (S.fs === 'read') call('stop').catch(() => {}); S.got.forEach((r, k) => { if (r.st !== 'done') S.got.delete(k); }); change(() => { S.fs = S.fs === 'read' && S.brief !== 'what' ? 'where' : 'what'; if (S.open) { sift(); index(); } draw(); }, { dur: 640 }); },
  async fadd() { const r = await call('pick', { title: tr('Choose folder') }); if (!r || S.view !== 'first') return; if (!shop().some(s => s.path === r.path)) S.my.push(r); S.at.add(r.path); S.hand.add(r.path); draw(); const e = $('.scr', ui); if (e) e.scrollTop = e.scrollHeight; }, term(k) { if (k === S.term) return; S.term = k; keepSet('term', k); if (S.fs === 'what') change(() => { sift(); index(); draw(); }, { dur: 420 }); else heapUp(620); },
  fgo() { opened(); mates(); sort(); }, fend() { quit1(); S.pk = new Set(S.shown.split(' ').filter(Boolean)); if (S.was1 && S.was1 !== S.term) { S.term = S.was1; keepSet('term', S.term); } if (S.was2 && S.was2 !== S.only) { S.only = S.was2; keepSet('only', JSON.stringify(S.only)); } S.was1 = S.was2 = null; change(() => { sift(); home(); }, { dur: 720 }); },
  fmore() { hush(); S.got.clear(); S.at.clear(); S.hand.clear(); S.my = []; S.more = null; S.brief = S.view === 'first' ? 'what' : true; preset(); change(() => { S.view = 'first'; S.fs = 'where'; S.scroll = 0; S.hov = S.hovp = null; draw(); }, { dur: 720 }); },
  fwide() { const w = wider(); if (!w) return; if (w[0] === 'dirs') return choose1([]); S.term = w[0]; keepSet('term', S.term); heapUp(); },
});

/* ---------- New and missing files ---------- */
let checking = false, renewT = 0, checkT = 0; const calm = () => S.view === 'all' && !S.demo && !$('.sheet', stage) && !$('.toast', stage) && !dn && !touched.size;
async function check(now1, say) { // Reads the sources again on launch and when the window comes back. say: gets the milliseconds left
  if (checking || !S.open || S.view === 'first') return 0; checking = true; S.checked = Date.now(); let n = 0; const was = JSON.stringify(sources); for (const s of [...sources]) { if (S.view === 'first') break; if (!s.online) continue; const left = reading(); await call('read', { source: s.id, quiet: true, tell: heard(m => { const t = left(m); say?.(t); }) }).then(r => { left.end(); n += r.fresh + r.gone; }).catch(e => { if (e === 'later') { clearTimeout(checkT); checkT = setTimeout(check, 8000); } }); /* Deleting and moving go first, so look again after they're done */ }
  const L = await call('sources').catch(() => null); if (L && JSON.stringify(L) !== was) { setSources(L); n++; } checking = false; if (n && now1 === true) await reload(); else if (n) { S.wait = true; renew(); } mates(); return n;
}
async function renew() { // Adds newly found files while the home screen is idle
  clearTimeout(renewT); if (!S.wait || S.view !== 'all') return; const again = () => { renewT = setTimeout(renew, 2500); }; if (!calm()) return again(); const v = S.ver, raw = await pull(); if (!calm() || S.ver !== v) return again(); S.wait = false; heapUp(760, raw);
}
