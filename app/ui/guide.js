/* ---------- Suggestions: compares with what's already sorted, plus original folder, date, place and name ---------- */
const ideas = new Map(), made0 = g => !!g && !byId[g.id]; // made0: a suggested folder that doesn't exist yet
const cellOf = g => `${Math.round(g[0] * 40)}/${Math.round(g[1] * 32)}`, dirKey = p => p.dk, words = s => s.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(w => w.length > 1 && !/^\d[\d년월일年月日]*$/.test(w));
const latin = w => /^\p{Script=Latin}/u.test(w), dull = () => new Set(Array.from({ length: 12 }, (_, i) => full(Date.UTC(2026, i, 15)).toLowerCase().split(/[^\p{L}]+/u)).flat()); // Words in folder names that say nothing useful, like month names and the "de" in dates
let know = { ver: -1 };
function learn() { // Collects the dates, original folders and places of what's in each folder
  if (know.ver === S.ver) return know; const k = know = { ver: S.ver, day: new Map(), dir: new Map(), cell: new Map(), word: [], trip: new Map(), near: new Map() };
  const put = (m, key, g) => { let t = m.get(key); if (!t) m.set(key, t = new Map()); t.set(g, (t.get(g) || 0) + 1); };
  const no = dull(); for (const g of groups) { for (const p of g.m) { if (p.kind !== 'shot') put(k.day, dkey(p.t), g); if (p.dir) put(k.dir, dirKey(p), g); if (p.geo) put(k.cell, cellOf(p.geo), g); } words(g.name).filter(w => !no.has(w) && (w.length > 3 || !latin(w))).forEach(w => k.word.push([w, g])); }
  const L = items.filter(p => alive(p) && (p.kind === 'photo' || p.kind === 'video')).sort((a, b) => a.t - b.t); let run = []; // Photos with no gap longer than a day and a half count as one set. Include sorted ones, or the folder name would keep changing.
  const end = () => { if (run.length > 3) { const n = new Map(), t = { L: run, name: yspan(run) }; run.forEach(p => { if (p.g) n.set(p.g, (n.get(p.g) || 0) + 1); k.trip.set(p, t); }); const b = most(n); t.in = b && b[1] > 1 ? byId[b[0]] : null; } run = []; };
  for (const p of L) { if (run.length && (p.t - run.at(-1).t > 1.5 * DAY || p.t - run[0].t > 16 * DAY)) end(); run.push(p); } end();
  for (const p of items) if (!p.g && !p.left && alive(p) && p.dir) { const d = dirKey(p); k.near.has(d) ? k.near.get(d).push(p) : k.near.set(d, [p]); } return k;
}
const most = m => { let b = null; m?.forEach((n, g) => { if (!b || n > b[1]) b = [g, n]; }); return b; };
function idea(name, path) { const old = path && groups.find(g => g.path && key3(g.path) === key3(path)) || groups.find(g => g.name === name), k = path || name; if (old) return old; if (!ideas.has(k)) ideas.set(k, { id: 0, name, path, m: [], n: 0 }); return ideas.get(k); } // path: a folder that's already on this computer
const SHOT = (L, n) => (L.every(q => q.kind === 'photo') ? tr('{0} photo|{0} photos', n) : L.every(q => q.kind === 'photo' || q.kind === 'video') ? tr('{0} photo or video|{0} photos and videos', n) : ''); // What to call things taken with a camera
function advise(p) { // { g folder, say reason, is whether an item was the reason }
  if (p.toV === S.ver) return p.adv; const k = learn(); p.toV = S.ver; const same = (g, say, is) => (p.adv = { g, say, is }), on1 = byId[p.sp.find(s => s.g)?.g]; if (on1) return same(on1, () => tr('Already in this folder'), () => true);
  const text = ' ' + words(`${ownName(p).replace(/\.[^.]+$/, '')} ${p.sp[0].d} ${p.body.slice(0, 300)}`).join(' '), w = k.word.find(([w]) => text.includes(latin(w) ? ' ' + w : w)); if (w) return same(w[1], () => tr('Name contains “{0}”', w[0]), () => true);
  const day = p.kind !== 'shot' && most(k.day.get(dkey(p.t))); if (day) return same(day[0], (n, L) => (!doc(p) && SHOT(L, n) ? tr('{0} from the same day', SHOT(L, n)) : tr('{0} file from the same day|{0} files from the same day', n)), q => dkey(q.t) === dkey(p.t));
  const dir = p.dir && most(k.dir.get(dirKey(p))); if (dir) return same(dir[0], n => tr('{0} file from the same folder|{0} files from the same folder', n), q => dirKey(q) === dirKey(p));
  const cell = p.geo && most(k.cell.get(cellOf(p.geo))); if (cell) return same(cell[0], n => tr('{0} photo taken nearby|{0} photos taken nearby', n), q => q.geo && cellOf(q.geo) === cellOf(p.geo));
  const near = p.dir && k.near.get(dirKey(p)); if (near?.length > 1) return same(idea(p.dir, dirUp(p)), () => tr('{0} file from the same folder|{0} files from the same folder', near.length - 1), null), p.adv.L = near, p.adv;
  const trip = k.trip.get(p), tg = trip && (trip.in || idea(trip.name)); if (trip && !made0(tg)) return same(tg, (n, L) => tr('{0} taken around the same time', SHOT(L, n) || tr('{0} file|{0} files', n)), q => k.trip.get(q) === trip); if (trip) return same(tg, () => tr('{0} taken around the same time', SHOT(trip.L, trip.L.length - 1) || tr('{0} file|{0} files', trip.L.length - 1)), null), p.adv.L = trip.L, p.adv; return same(null, null, null);
}
const TO = p => (p && OPT.tips === '1' ? advise(p).g : null);
function why(p) { // [folder name, reason, items behind it]
  const g = S.g; if (!g) return [OPT.tips === '1' ? tr('No folder to suggest') : '', groups.length ? tr('Choose a folder') : tr('Create a new folder'), []];
  const a = advise(p); if (a.L) return [g.name, a.say(), a.L.filter(q => q !== p)]; const L = g.m.filter(q => a.is(q)); return [g.name, a.say(L.length, L), L];
}
const proof = (L, n) => { const by = new Map(); L.slice(-200).forEach(p => { by.has(p.kind) ? by.get(p.kind).push(p) : by.set(p.kind, [p]); }); const o = []; for (let i = 0; o.length < n && i < L.length; i++) for (const m of by.values()) if (m[i] && o.length < n) o.push(m[i]); return o; }; // Pick ones that don't repeat the same kind of reason
const ends = L => { const t = L.map(p => p.t).sort((a, b) => a - b); return [t[0], t.at(-1)]; }, span = L => range1(...ends(L)), yspan = L => range1(...ends(L), true), tspan = L => range1(...ends(L), false, true), term = L => (L.length ? yspan(L) : '');
