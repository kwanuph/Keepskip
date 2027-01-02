/* ---------- Basics ---------- */
const $ = (q, e = document) => e.querySelector(q), $$ = (q, e = document) => [...e.querySelectorAll(q)];
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t, soft = (a, b, v) => { const t = clamp((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const io = t => (t < .5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2), outQ = t => 1 - (1 - t) ** 4, rng = s => () => (s = (s * 16807) % 2147483647) / 2147483647, esc = s => String(s).replace(/[&<>"]/g, c => '&#' + c.charCodeAt(0) + ';');

// Motion on a phone. GLIDE: quick to answer and soft at the end, like a spring that doesn't bounce.
const GLIDE = t => (1 - (1 + 7 * t) * Math.exp(-7 * t)) / (1 - 8 * Math.exp(-7));
// Ink under a finger, the same in glass buttons (drop.js) and the others (touch.js). It runs on by itself after a tap, as a tap is over before it gets anywhere. ms: how long it takes to soak a button this wide, run: how far it has come, FULL: when it's black all through and may thin out, THIN: seconds that takes, left: how much is left at a distance from the finger (1 is the farthest corner).
const INK = { secs: w => clamp(.46 + w / 1300, .5, .7), run: k => 1 - (1 - Math.min(1, k)) ** 1.7, far: 1.65, FULL: .6, THIN: .42, left: (p, q) => (1 - soft(0, 1, p * 1.7 - .7 * q)) ** 1.5 };

const DAY = 864e5, Dt = t => new Date(t), dkey = t => Math.floor(t / DAY), mmss = v => { const m = Math.floor(v / 60), z = n => String(Math.floor(n)).padStart(2, '0'); return m > 59 ? `${Math.floor(m / 60)}:${z(m % 60)}:${z(v % 60)}` : `${m}:${z(v % 60)}`; };
const nap = ms => new Promise(f => setTimeout(f, ms)), nowLocal = () => Date.now() - new Date().getTimezoneOffset() * 6e4;

const { invoke, Channel } = window.__TAURI__.core, call = (name, args) => invoke(name, args), KS = navigator.userAgent.includes('Windows') ? 'http://ks.localhost' : 'ks://localhost';
const heard = fn => { const c = new Channel(); c.onmessage = fn; return c; }; // Receives running counts

/* ---------- The top bar on Windows ---------- */
const WIN = navigator.userAgent.includes('Windows'), IOS = window.KEEP_OS === 'ios'; /* An iPhone app sees the photo library and the folders the user picks in the Files app, but no drives or other apps */ document.documentElement.classList.toggle('win', WIN);
const SEEN = IOS ? '2' : '1'; // What's saved once the tutorial has been seen. Raise it to show a tutorial that changed once more.
let cover1 = () => {}; // When the scale changes, move the cover over the maximize button too
if (WIN) {
  // Dragging an empty part of the top bar moves the window. CSS app-region isn't used: WebView2 and the app can end up waiting on each other during a transition.
  const bar = e => e.clientY < 72 && !e.target.closest?.('button, input, .card, .flow, .toast, .find label, .sheet > *'), ask = act => call('chrome', { act }).catch(console.error); let held = null;
  addEventListener('pointerdown', e => { held = null; if (e.pointerType !== 'mouse' || e.button || !bar(e)) return; e.stopPropagation(); held = [e.screenX, e.screenY]; }, true);
  addEventListener('pointermove', e => { if (held && e.buttons & 1 && Math.hypot(e.screenX - held[0], e.screenY - held[1]) > 3) { held = null; ask('drag'); } }, true);
  addEventListener('pointerup', () => { held = null; }, true); addEventListener('dblclick', e => { if (bar(e)) ask('max'); }, true); addEventListener('contextmenu', e => { if (bar(e)) ask('menu'); }, true);
}

/* ---------- Data ---------- */
// items: everything. A burst counts as its lead (the first of shots); the rest point to it with lead.
// left: files the user decided to leave as they are, saved as folder 0
// An item in several folders gets one entry per folder in refs, and each points back to the item with ref
const items = [], byItem = new Map(), groups = [], byId = {}, sources = [], srcs = [], B = { places: [], nest: '', os: 'win' };
const S = { view: 'all', g: null, p: null, q: [], list: [], i: 0, back: 'all', src: null, word: '', hov: null, hovp: null, seq: 0, ver: 0, listV: 0, scroll: 0, max: 0, sv: 0, yx: 0, mx: 0, my: 0, px: -1e4, py: -1e4, pull: null, drop: null, info: false, dox: 0, mode: 'one', kd: 0, cur: null, wall: [], wallV: 0, sel: new Set(), off: new Set(), wy: 0, wmax: 0, many: false, last: null, nl: 0, burst: null, sh: new Set(), n: 0, nb: 0, kept: [], ks: 0, tour: null, demo: null, sink: null, heap: [], past: [], pk: new Set(['photo']), term: 'all' };
const KIND = live(() => ({ photo: tr('Photo|Photos'), video: tr('Video|Videos'), shot: tr('Screenshot|Screenshots'), doc: tr('Document|Documents'), voice: tr('Recording|Recordings'), memo: tr('Note|Notes') })), ONE = live(() => ({ photo: tr('Photo|Photos', 1), video: tr('Video|Videos', 1), shot: tr('Screenshot|Screenshots', 1), doc: tr('Document|Documents', 1), voice: tr('Recording|Recordings', 1), memo: tr('Note|Notes', 1) })), DOCS = live(() => ({ pdf: 'PDF', hwp: tr('Hangul document'), hwpx: tr('Hangul document'), xls: tr('Spreadsheet'), xlsx: tr('Spreadsheet'), csv: tr('Spreadsheet'), numbers: tr('Spreadsheet'), ppt: tr('Presentation'), pptx: tr('Presentation'), key: tr('Presentation') }));
const SORTS = live(() => [[tr('Photo|Photos'), 'photo video'], [tr('Screenshot|Screenshots'), 'shot'], [tr('Document|Documents'), 'doc'], [tr('Note|Notes'), 'memo'], [tr('Recording|Recordings'), 'voice']].map(([name, k]) => ({ name, has: new Set(k.split(' ')) })));
const pic = p => p.kind === 'photo' || p.kind === 'video' || p.kind === 'shot', doc = p => !pic(p), drawn1 = p => p.bad || p.kind === 'memo' || p.kind === 'voice' || p.kind === 'doc' && p.ext !== 'pdf'; // drawn1: items the app draws itself
const homes = p => { const b = p.ref || p; return b.g ? [b.g, ...(b.refs || []).map(q => q.g)] : []; }, alive = p => !p.bin && !p.gone && !p.lead && !(p.out && !p.g), spots = p => p.sp;

function shape(p) { // Aspect ratio. Photos we don't know yet are corrected once the thumbnail arrives.
  if (drawn1(p)) { p.box = PAGES.size(p); p.asp = p.box[0] / p.box[1]; } else p.asp = p.w && p.h ? clamp(p.w / p.h, .42, 2.8) : p.kind === 'doc' ? .707 : p.kind === 'video' ? 16 / 9 : 4 / 3;
}
const ownName = p => p.sp[0].n || p.body.split('\n')[0].slice(0, 40); // Nothing if it has none, while p.name then says “Photo”. Compare this one with words, or a folder called “Family photos” would take every photo without a name.
const extOf = p => p.kind !== 'memo' && p.name.includes('.') ? p.name.split('.').pop().toLowerCase() : '';
function fill(p, o) { Object.assign(p, { t: o.t, edit: o.e || 0, long: !!o.l, more: null, exact: o.x, w: o.w, h: o.h, geo: o.g || null, secs: o.sec || 0, body: o.b || '', lost: !!o.lost, mates: o.m || 0, sp: o.sp, v: o.v || 0, bin: o.bin || 0, skip: o.later || 0, left: 0, g: null, seq: 0, refs: null, lead: null, from: null, shots: null, gone: false, out: 0, toV: -1 }); p.name = ownName(p) || ONE[p.kind]; p.ext = extOf(p); p.app = p.kind === 'memo' && p.sp[0].a || ''; p.label = p.kind === 'doc' ? DOCS[p.ext] || ONE.doc : o.r ? tr('Screen recording') : p.app ? (/Notes$/.test(p.app) ? tr(p.app) : tr('{0} note', p.app)) : ONE[p.kind]; placed(p); return p; }
function make(o) { const r = rng(o.id * 7919 + 17); r(); r(); const p = fill({ id: o.id, kind: o.k, bytes: o.z, lay: -1, cur: null, tw: null, rnd: [r(), r(), r(), r(), r(), r()] }, o); shape(p); return p; }
const pair = (p, id, seq, cur) => { const r = rng(p.id * 131 + id % 9973 * 17 + 3); r(); return Object.assign(Object.create(p), { ref: p, g: id, seq, rnd: Array.from({ length: 6 }, r), cur: cur || null, tw: null, li: null, oi: null, bx: null, mk: null, tg: 0 }); }; // A stand-in that points to the same item, not a copy
// The original folder's name. Names made up by cameras and programs mean nothing, so skip them.
const PLAIN = /^(dcim|camera( roll)?|\d{3}[a-z_]+|[\d._ -]+|screenshots?|스크린샷|사진|pictures|photos|images?|downloads?|다운로드|documents?|문서|메모|notes?|files?|kakaotalk.*|카카오톡.*|whatsapp.*|새 폴더.*|new folder.*|untitled.*|제목 없음.*|backup|백업|temp|tmp|keep|takeout|captures|screen recordings|화면 녹화)$/i;
const dirName1 = d => { const l = d.split(/[\\/]/).filter(Boolean).reverse().find(x => !PLAIN.test(x)); return l || ''; };

const pic1 = p => `${KS}/t/${p.id}${p.v ? '?' + p.v : ''}`, stale = p => { forgetPic(p); letgo(p); Object.assign(p, { pc: null, tone: null, bad: false, mute: false, late: 0, late2: 0, lost1: 0, next: 0 }); }; // stale: the photo was edited in another app, so its pictures are of an older version
function take(list) { // Turns index rows into items. Existing items keep their images and positions.
  if (S.demo) { S.demo.raw = list; return 0; } // The tutorial is running. Read them when it ends.
  if (list.folders) folded(list.folders); const old = new Map(byItem); items.length = 0; S.mixed = null; byItem.clear(); let top = S.seq;
  for (const o of list) { let p = old.get(o.id); if (p && p.bytes === o.z && p.kind === o.k) { if (p.v !== (o.v || 0)) stale(p); fill(p, o); shape(p); } else p = make(o); old.delete(o.id); items.push(p); byItem.set(p.id, p); top = Math.max(top, p.bin, Math.abs(p.skip)); }
  list.forEach((o, i) => {
    const p = items[i]; for (const [k, [id, seq]] of (o.fo || []).filter(f => byId[f[0]]).entries()) { top = Math.max(top, seq); if (k) (p.refs ??= []).push(pair(p, id, seq)); else { p.g = id; p.seq = seq; } } if (!p.g) p.left = (o.fo || []).find(f => !f[0])?.[1] || 0; top = Math.max(top, p.left);
    const l = o.lead && byItem.get(o.lead); if (l) { if (p.bin) p.from = l; else { p.lead = l; (l.shots ??= [l]).push(p); } } // Shots in the bin go back to their burst when restored
  });
  for (const p of items) if (p.shots) p.shots.sort((a, b) => (b === p) - (a === p) || a.t - b.t || a.id - b.id);
  old.forEach(p => { p.gone = true; }); S.past = S.past.filter(f => !f.on || f.on.some(here1)); S.seq = top; sift(); return old.size; // Steps whose files are all gone can't be undone
}

/* ---------- Saving choices ---------- */
const touched = new Set(), saved = new Set(), homes1 = new Map(), sets = {}; let steps = 0, saveT = 0, saving = Promise.resolve();
const later1 = () => { clearTimeout(saveT); saveT = setTimeout(flush, 80); }, keepSet = (k, v) => { sets[k] = String(v); later1(); };
function flush() {
  clearTimeout(saveT); const off = !!S.demo, L = off ? [] : [...touched].filter(p => !p.gone && byItem.get(p.id) === p), add = off ? [] : groups.filter(g => !saved.has(g.id)), drop = off ? [] : [...saved].filter(id => !byId[id]), /* off: only settings are saved during the tutorial */ set = { ...sets }, home = off ? [] : [...homes1]; touched.clear(); homes1.clear(); for (const k in sets) delete sets[k];
  if (!L.length && !add.length && !drop.length && !home.length && !Object.keys(set).length) return saving;
  add.forEach(g => saved.add(g.id)); drop.forEach(id => saved.delete(id));
  const change = { add: add.map(g => ({ id: g.id, name: g.name, path: g.path ?? null, made: !!g.made, own: !!g.own })), drop, home, set, items: L.map(p => ({ id: p.id, bin: p.bin, later: p.skip, lead: (p.lead || p.from)?.id ?? null, fo: p.g ? [[p.g, p.seq], ...(p.refs || []).map(q => [q.g, q.seq])] : p.left ? [[0, p.left]] : [] })) };
  saving = saving.then(() => call('save', { change })).then(IOS ? album : null).catch(e => { console.error('Could not save', e); toast(tr('Your changes couldn’t be saved'), true); }); if (!off) { astray(L); saving.then(() => follow()); } return saving;
}
const here1 = p => !p.gone && byItem.get(p.id) === p, KEPT = ['g', 'seq', 'refs', 'bin', 'skip', 'left', 'lead', 'from', 'shots'];
function snap(L) { // Remember the state of the items about to change, for undo
  const was = L.map(p => [p, KEPT.map(k => (Array.isArray(p[k]) ? [...p[k]] : p[k]))]), mark = () => { was.forEach(([p]) => touched.add(p)); steps++; later1(); }; mark();
  return () => { // Files deleted since then stay deleted, and folders that no longer exist aren't brought back
    for (const [p, v] of was) { if (!here1(p)) continue; KEPT.forEach((k, i) => { p[k] = v[i]; }); if (p.g && !byId[p.g]) { p.g = null; p.seq = 0; p.refs = null; } for (const k of ['lead', 'from']) if (p[k] && !here1(p[k])) p[k] = null; if (p.shots) { p.shots = p.shots.filter(here1); if (p.shots.length < 2) p.shots = null; } } mark();
  };
}
