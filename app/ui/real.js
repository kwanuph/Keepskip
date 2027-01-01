/* ---------- Folders on disk ---------- */
// A folder in Keepskip is a real folder. Whenever an item's folder changes, its files are moved to match: into the folder, or back to where they were before.
// g.path the real folder, g.made whether Keepskip created it, g.own whether every file found inside counts as sorted. A spot's g is the folder a file is in on disk, and h is where it was before Keepskip moved it.
// Phones have no folders to move files into, so none of this happens there.
const PC = () => B.os === 'win' || B.os === 'mac', bare3 = s => s.replace(/[\\/]+$/, ''), upDir = s => bare3(s).replace(/[\\/][^\\/]*$/, ''), join3 = (a, b) => (b ? `${bare3(a)}${SEP()}${b}` : a);
const key3 = s => { s = bare3(s).normalize('NFC'); return WIN ? s.replace(/\\/g, '/').toLowerCase() : s; }, inDir = (a, b) => key3(a) === key3(b) || key3(a).startsWith(key3(b) + '/'), dirOf = s => (srcOf(s) ? join3(srcOf(s).path, s.d) : ''); // dirOf: the real folder a file is in
const dirName = s => { s = [...s].map(c => (c < ' ' || c === '\x7f' || '<>:"/\\|?*'.includes(c) ? ' ' : c)).join('').split(/\s+/).filter(Boolean).join(' ').replace(/^[. ]+|[. ]+$/g, ''); return !s || /^(con|prn|aux|nul|com\d|lpt\d)$/i.test(s.split('.')[0]) ? `Folder ${s}`.trim() : s; }; // Same rules as dir_name in files.rs
const inSrc = dir => sources.filter(s => !s.app && inDir(dir, s.path)).sort((a, b) => a.root - b.root || b.path.length - a.path.length)[0], under = (dir, s) => bare3(dir).slice(bare3(s.path).length).split(/[\\/]/).filter(Boolean);
const trail = dir => { const s = inSrc(dir); return s && !s.root ? [nameOf(s), ...under(dir, s)].join(' › ') : dir; }; // A real path, starting from the name of its location
const dirLabel = path => { const at = B.places.find(p => key3(p.path) === key3(path)); return at ? at.name.replace(NAMED, k => tr(k)) : last1(path); }; // What a folder on this computer is called. Windows and macOS show their own folders in the user's language.
const canGo = s => { const r = srcOf(s); return !!r?.online && !r.app && !s.a; }, fresh0 = g => made0(g) && !g.path; // canGo: notes that live in another app stay there. fresh0: a suggested folder that isn't on this computer yet
function placed(p) { // Where an item came from, for suggestions. A file Keepskip moved still counts as coming from its old folder.
  const s = p.sp[0], h = s.h && upDir(s.h), r = h && inSrc(h), d = h ? (r ? under(h, r).join(SEP()) : h) : s.d; p.dir = dirName1(d.replace(/\.enex$/i, '')); p.dk = `${h ? r?.id : s.s}/${d}`;
}
function dirUp(p) { // The real folder an item's folder name comes from
  const s = p.sp[0], l = s.d.split(/[\\/]/).filter(Boolean), i = l.lastIndexOf(p.dir); return PC() && !S.demo && i >= 0 && canGo(s) ? join3(srcOf(s).path, l.slice(0, i + 1).join(SEP())) : undefined;
}
function ground() { // Looks up again which folder each file is in, after folders were added, renamed or removed
  const L = groups.filter(g => g.path).map(g => [key3(g.path) + '/', g.id]).sort((a, b) => b[0].length - a[0].length), seen = new Map();
  const of = s => { const k = `${s.s}|${s.d}`; if (!seen.has(k)) { const d = canGo(s) ? key3(dirOf(s)) + '/' : ''; seen.set(k, d ? L.find(([q]) => d.startsWith(q))?.[1] : undefined); } return seen.get(k); }; for (const p of items) for (const s of p.sp) s.g = of(s);
}
const nestOf = p => { if (S.nest) return S.nest; const s = p && spot1(p.ref || p), r = s && srcOf(s); return r && !r.app && !r.root && !s.a ? r.path : B.nest; }; // Where a new folder goes: the place the user chose, or the location of the file being sorted

/* ---------- Making folders ---------- */
const NOT = live(() => ({ taken: tr('This name is already in use there'), app: tr('Programs on this computer use this folder, so it can’t be used'), denied: tr('Keepskip can’t create a folder here. Choose another location.'), off: tr('Folder not found'), kept: tr('This folder is a connected location, so it can’t be renamed'), busy: tr('Another app is using it, or you don’t have permission to change it'), gone: tr('Folder not found') }));
let making = false;
async function found2(name, at = {}) { // Makes a folder on disk, or takes one that's there. at.dir: where to make it, at.path: the folder to take, at.id: a folder from before that was only a name, at.or: where to try next
  if (S.demo || !PC()) return mark({ id: newId(), name, m: [], n: 0 }); if (making) return null; making = true;
  try {
    const { folder: f } = await call('found', { id: at.id || newId(), dir: at.path || at.dir, name: at.path ? null : name }), old = byId[f.id]; if (!inSrc(f.path)) setSources(await call('sources')); saved.add(f.id); if (at.path && !old && f.name !== dirLabel(f.path)) { f.name = dirLabel(f.path); saved.delete(f.id); } return old ? Object.assign(old, f) : mark({ ...f, m: [], n: 0 });
  } catch (e) { if (at.or && at.or !== at.dir) { making = false; return found2(name, { ...at, dir: at.or, or: null }); } toast(NOT[e] || NOT.denied, true); return null; } finally { making = false; }
}
const enlist = g => { if (!byId[g.id]) { groups.push(g); byId[g.id] = g; if (g.path && !g.made) ground(); later1(); } return g; }; // Puts a folder on the shelf
async function pickDir() { // Takes a folder that's already on this computer. Files inside can count as sorted or stay in the queue.
  const r = await call('pick', { title: tr('Choose folder') }); if (!r) return null; const g = await found2(r.name, { path: r.path }); if (!g || byId[g.id]) return g; enlist(g);
  const L = items.filter(p => !p.gone && !p.lead && !p.g && !p.left && !p.bin && p.sp.some(s => s.g === g.id)); if (!L.length) return g;
  if (await either(tr('{0} already has {1} file|{0} already has {1} files', esc(g.name), num1(L.length)), tr('Count them as sorted, or leave them in files to sort?'), tr('Leave in files to sort'), tr('Count as sorted'))) { const out = new Set(L), undo = snap(L), own = v => { g.own = v; saved.delete(g.id); later1(); }; own(true); L.forEach(p => { p.g = g.id; p.seq = ++S.seq; p.skip = 0; }); keep1(() => { undo(); own(false); put2(L); }, tr('Count as sorted'), L); S.q = S.q.filter(p => !out.has(p)); index(); } return g;
}
const either = (title, text, no, yes) => new Promise(f => { const e = sheet('fate', title, `<p class="say">${text}</p><div class="two">${small('no', no)}${small('ok', yes, ' pri')}</div>`); $('.shut', e).remove(); e.busy = true; e.addEventListener('click', x => { const d = x.target.closest('button')?.dataset; if (d?.no == null && d?.ok == null) return; e.remove(); f(d.ok != null); }); });

/* ---------- Moving the files ---------- */
const off1 = new Set(), gone1 = new Set(); let moving = null; // off1: items whose files may have to move, gone1: folders Keepskip made that were taken off the shelf
const goal1 = p => { const b = p.lead || p; return p.gone || p.bin || b.bin || b.left || p.lost || p.demo ? undefined : b.g ? (byId[b.g]?.path ? b.g : undefined) : null; }; // The folder an item belongs in, null for its original place, or nothing if it stays where it is
const trips = p => { const to = goal1(p), L = to === undefined ? [] : p.sp.filter(canGo); if (to === null) return L.filter(s => s.h).map(s => [s.f, null]); if (!L.length || p.sp.some(s => s.g === to)) return []; return [[(L.find(s => !s.c) || L[0]).f, to]]; };
const astray = L => { if (PC()) L.forEach(p => { off1.add(p); p.shots?.forEach(q => off1.add(q)); }); };
function follow(w) { // Moves them, one batch after another, until every file is where it belongs. w: a progress screen, for a big move the user asked for
  if (moving || S.demo || !off1.size && !gone1.size) return moving || Promise.resolve(); return moving = haul(w).catch(e => console.error('Could not move', e)).finally(() => { moving = null; if (off1.size || gone1.size) follow(); });
}
async function haul(w) {
  const bad = []; let any = false;
  while (off1.size || gone1.size) {
    const own = new Map(), list = []; for (const p of off1) if (here1(p)) for (const t of trips(p)) { list.push(t); own.set(t[0], p); } off1.clear(); const clear = [...gone1]; gone1.clear(); if (!list.length && !clear.length) break;
    const say = w || pill(list.length), r = await call('settle', { list, clear, tell: heard(say.say) }).finally(() => w || say.end()), fail = new Map(); any = true; if (r.some(d => d.spot && !byS.has(d.spot.s))) setSources(await call('sources'));
    for (const d of r) { const o = own.get(d.id), p = byItem.get(o.id) || o, i = p.sp.findIndex(s => s.f === d.id); if (i >= 0 && d.spot) { p.sp[i] = d.spot; if (!i) { p.name = d.spot.n || p.name; placed(p); } } if (!d.ok) fail.set(p, d.why); }
    if (!fail.size) continue; const L = [...new Set([...fail.keys()].map(p => p.lead || p))].filter(here1); fail.forEach((why, p) => bad.push([p.name, why]));
    L.forEach(p => { // Back to the folder its files are really in, or to files to sort
      const at = p.sp.map(s => s.g).find(id => byId[id]) ?? null, to = p.g; p.g = at === to ? null : at; p.seq = p.g ? ++S.seq : 0; if (!to && !p.g) stay1(all1(p)); touched.add(p);
    }); steps++; later1(); change(() => put2(L), { dur: 620 });
  }
  if (bad.length) failed(tr('Files that weren’t moved'), bad); else if (any && ['group', 'one'].includes(S.view) && !S.many && !$('.sheet', stage) && !$('.menu', stage)) draw();
}
function stay1(L) { // Forgets where files came from, so they stay where they are now. Returns how to undo it.
  const was = L.flatMap(p => p.sp.filter(s => s.h).map(s => [s, s.h])), set = back => { was.forEach(([s, h]) => { s.h = back ? h : undefined; homes1.set(s.f, back ? h : ''); }); steps++; later1(); }; set(false); return () => set(true);
}
function pill(n) { // A small sign that files are still moving. Only shows if it takes a while.
  let at = 0, e = null; const left = timer('move', n), t0 = performance.now(), show = () => { if (!e) { if (performance.now() - t0 < 700 || !n) return; e = document.createElement('div'); e.className = 'going'; e.setAttribute('role', 'status'); e.innerHTML = `<svg viewBox="0 0 44 44" aria-hidden="true"><circle cx="22" cy="22" r="19"/><circle cx="22" cy="22" r="19" pathLength="1"/><path d="M12 18a2.5 2.5 0 0 1 2.5-2.5h4.6l2.4 2.8h8A2.5 2.5 0 0 1 32 20.8v7.4a2.5 2.5 0 0 1-2.5 2.5h-15A2.5 2.5 0 0 1 12 28.2z"/></svg><span><b></b><i></i></span>`; stage.append(e); } e.style.setProperty('--k', (at / n).toFixed(3)); $('b', e).textContent = tr('Moving {0} of {1}', num1(Math.min(n, at + 1)), num1(n)); $('i', e).textContent = soon(left(at / n)); }, t = setInterval(show, 200);
  return { say: k => { at = Math.min(n, k); }, end() { clearInterval(t); if (n && at >= n) left.end(); if (e) { e.classList.add('off'); setTimeout(() => e.remove(), 240); } } };
}
function catchUp() { // After opening: finishes moves the app was closed in the middle of, and puts the files of folders from before 0.1.7 into real folders
  if (!PC()) return; astray(items); follow(); const go = async () => { if (!olds().length) return; if (!calm()) return setTimeout(go, 2500); const n = await solidify(olds()); if (n) toast(tr('Moved {0} file into its folder|Moved {0} files into their folders', num1(n)), true); }; go();
}

/* ---------- Folders from before 0.1.7, which were only names ---------- */
const olds = () => (PC() && !S.demo ? groups.filter(g => !g.path && g.n) : []), reals = g => g.m.filter(p => p.sp.some(canGo));
function nestAll(g) { // Where such a folder goes. If most of its files are already in a folder with that name, that's the one.
  const name = key3(dirName(g.name)), kin = new Map(), by = new Map(); reals(g).forEach(p => { const s = p.sp.find(canGo), top = key3(srcOf(s).path); for (let d = dirOf(s); key3(d) !== top && d.length > top.length; d = upDir(d)) if (key3(d).split('/').at(-1) === name) { kin.set(upDir(d), (kin.get(upDir(d)) || 0) + 1); break; } const k = nestOf(p); by.set(k, (by.get(k) || 0) + 1); });
  const k = most(kin); return k && k[1] * 2 > g.n ? k[0] : S.nest || most(by)?.[0] || B.nest;
}
async function solid(g) { // Gives such a folder a place on disk before something is put in it
  if (g.path || S.demo || !PC()) return g; if (!reals(g).length) return found2(g.name, { id: byId[g.id] ? g.id : 0, dir: nestAll(g) }); await solidify([g]); return byId[g.id]?.path ? g : null;
}
async function solidify(L) { // Makes the folders on disk and moves the files in. A file that was in several goes into the first one. Returns how many files.
  const at = L.map(g => [g, nestAll(g)]), M = new Set(); await flush();
  for (const [g, dir] of at) { const h = await found2(g.name, { id: g.id, dir, or: B.nest }); if (!h) continue; for (const q of [...g.m]) { const p = q.ref || q; if (M.has(p)) continue; if (p.g !== h.id || p.refs) { p.g = h.id; p.seq = q.seq; p.refs = null; touched.add(p); } M.add(p); } if (h !== g) drop2(g); }
  if (!M.size) return 0; ground(); const n = [...M].flatMap(all1).filter(p => trips(p).length).length; steps++; await flush(); await moving; ground(); astray([...M]); S.past = []; await follow(); await reload(); return n;
}
async function pickNest() { const r = await call('pick', { title: tr('Location of new folders') }); if (!r) return false; S.nest = /^[a-z]:[\\/]?$/i.test(r.path) ? r.path.slice(0, 2) + SEP() : bare3(r.path); keepSet('nest', S.nest); return true; }
