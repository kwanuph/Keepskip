/* ---------- Automatic sorting: what goes where ---------- */
// Files that already sit in a folder with a name stay there. The rest goes, in this order: folders sorted into before, receipts, screenshots, documents, notes and recordings, photos from messengers, trips and busy days, then months or years.
const BILL = /영수증|거래명세|세금계산서|청구서|견적서|receipt|invoice|rechnung|quittung|factura|recibo|facture|領収|請求書|レシート|发票|收据|發票|收據/i;
const FROM = live(() => [[/kakaotalk|카카오톡/i, tr('KakaoTalk')], [/^(IMG|VID)-\d{8}-WA\d|whatsapp/i, 'WhatsApp'], [/^(FB_IMG_|received_\d)/i, 'Facebook'], [/^photo_\d{4}-\d\d-\d\d_\d\d|telegram/i, 'Telegram'], [/^(mmexport|wx_camera|weixin|wechat)/i, tr('WeChat')], [/^line(_\d|$)/i, 'LINE'], [/instagram/i, 'Instagram']]);
const ROOM = { shot: /^(screenshots?|스크린샷|captures|bildschirmfotos|capturas de pantalla)$/i, doc: /^(documents?|문서|dokumente|documentos)$/i, voice: /^(sound recordings|voice memos|recordings|소리 녹음)$/i, memo: /^(notes?|메모)$/i }; // The computer's own folder for each kind, used instead of making another
const shelf1 = p => IOS && srcOf(p.sp[0])?.path === 'photos'; // From the phone's photo library. Its folder is the album of the app that saved it.
const last1 = d => bare3(d).split(/[\\/]/).at(-1), yr = t => fm('y', { year: 'numeric' }).format(t), km = (a, b) => Math.hypot(a[0] - b[0], (a[1] - b[1]) * Math.cos(a[0] / 57.3)) * 111;
function ownDir(p) { // The outermost folder with a real name that a file is in, inside its location
  const s = p.sp.find(canGo); if (shelf1(p)) return null; if (!PC() || !s) return p.dir ? { name: p.dir } : null; const l = s.d.split(/[\\/]/).filter(Boolean), i = l.findIndex(x => !PLAIN.test(x)); return i < 0 ? null : { name: l[i], path: join3(srcOf(s).path, l.slice(0, i + 1).join(SEP())) };
}
function known(p, k) { // A folder on the shelf this file belongs in, going by what's already sorted
  const at = byId[p.sp.find(s => s.g)?.g]; if (at) return at; const enough = (b, n) => (b && b[1] >= n ? b[0] : null), cam = p.kind === 'photo' || p.kind === 'video';
  const text = ' ' + words(`${ownName(p).replace(/\.[^.]+$/, '')} ${p.sp[0].d}`).join(' '), w = k.word.find(([w]) => text.includes(latin(w) ? ' ' + w : w)); if (w) return w[1];
  return cam && (enough(most(k.day.get(dkey(p.t))), 3) || k.trip.get(p)?.in || p.geo && enough(most(k.cell.get(cellOf(p.geo))), 3)) || p.dir && enough(most(k.dir.get(dirKey(p))), 2) || null;
}
function outings(L) { // Photos and videos, oldest first. Returns trips away from home and days with a lot of photos.
  const by = new Map(), days = new Set(); for (const p of items) if (p.geo && !p.gone) { const k = p.geo.map(v => Math.round(v * 2)).join(), d = dkey(p.t); days.add(d); by.has(k) ? by.get(k).add(d) : by.set(k, new Set([d])); }
  const top = [...by].sort((a, b) => b[1].size - a[1].size)[0], home1 = top && days.size > 5 && top[1].size * 4 >= days.size ? top[0].split(',').map(v => v / 2) : null, far = p => (home1 && p.geo ? km(p.geo, home1) > 70 : null); // home1: where photos were taken on the most days
  const segs = [], out = [], parts = [], each = new Map(); for (const p of L) { const f = far(p); let s = segs.at(-1); if (!s || p.t - s.L.at(-1).t > 1.5 * DAY || f != null && s.far != null && f !== s.far) segs.push(s = { far: null, L: [] }); s.far ??= f; s.L.push(p); }
  for (const s of segs) {
    const long = s.L.at(-1).t - s.L[0].t; if (s.far && s.L.length > 5) { out.push({ name: tr('{0} trip', yspan(s.L)), tiny: tspan(s.L), L: s.L }); continue; } if (s.far == null && long > DAY && long < 12 * DAY && s.L.length > Math.max(20, long / DAY * 8)) { parts.push(s.L); continue; }
    for (const p of s.L) { const k = dkey(p.t - 5 * 36e5); each.has(k) ? each.get(k).push(p) : each.set(k, [p]); } // A day ends at five in the morning
  }
  let n = 0; each.forEach(M => { n += M.length; }); const K = [...each.keys()], usual = K.length ? n / (K.at(-1) - K[0] + 1) : 0; let least = Math.max(10, usual * 3, Math.min(16, usual * 8)), big = []; // A day stands out when it has far more photos than usual
  for (;;) { big = []; let at = -9; for (const k of K) { const M = each.get(k); if (M.length < least) continue; if (k === at + 1) big.at(-1).push(...M); else big.push([...M]); at = k; } big = [...parts.filter(M => M.length >= least), ...big.filter(M => M.at(-1).t - M[0].t < 10 * DAY)]; if (big.length <= 14) break; least *= 1.3; }
  return [...out, ...big.map(r => { const ends1 = [r[0], r.at(-1)].map(p => ({ ...p, t: p.t - 5 * 36e5 })); return { name: yspan(ends1), tiny: tspan(ends1), L: r }; })];
}
function divide(L, near = []) { // L: the files to sort, near: photos that are nearly the same, best first. Returns folders (B), repeats (sets) and what's left (rest).
  const k = learn(), box = new Map(), rest = new Set(L), add = (key, o, p) => { let b = box.get(key); if (!b) box.set(key, b = { ...o, key, L: [], off: new Set(), on: true }); b.L.push(p); rest.delete(p); }, into1 = (g, p) => add(g.id, { g, name: g.name, path: g.path }, p), dirs = new Map(), left = [];
  for (const p of L) { const g = known(p, k); if (g) { into1(g, p); continue; } const d = ownDir(p); if (d) { const key = d.path ? key3(d.path) : d.name; dirs.has(key) ? dirs.get(key).L.push(p) : dirs.set(key, { ...d, key, L: [p] }); } else left.push(p); }
  for (const d of dirs.values()) if (d.L.length > 2) d.L.forEach(p => add(d.key, { name: d.name, path: d.path, own: PC() }, p)); // One or two files in a folder of their own stay where they are
  const cam = []; for (const p of left) {
    if (['doc', 'shot', 'photo'].includes(p.kind) && BILL.test(ownName(p))) add('bill', { name: tr('Receipts') }, p); else if (ROOM[p.kind]) add(p.kind, { name: KIND[p.kind], room: ROOM[p.kind] }, p);
    else { const s = p.sp[0], f = FROM.find(([re]) => re.test(ownName(p)) || re.test(last1(s.d || ''))); const app = f && shelf1(p) && s.d; f ? add(app || f[1], { name: app || f[1], room: f[0], app }, p) : cam.push(p); }
  }
  cam.sort((a, b) => a.t - b.t); const days = new Set(); outings(cam).forEach((o, i) => o.L.forEach(p => { days.add(p); add('out' + i, { name: o.name, tiny: o.tiny }, p); })); const more = cam.filter(p => !days.has(p)), wide = more.length && more.at(-1).t - more[0].t > 400 * DAY; more.forEach(p => { const n = wide ? yr(p.t) : ym(p.t); add(n, { name: n }, p); });
  let B1 = [...box.values()]; for (const b of B1) if (!b.g) { // Where it goes: a folder that's already there, or a new one next to most of its files
    const at = new Map(), dirs1 = new Map(); b.L.forEach(p => { const n = nestOf(p), s = p.sp.find(canGo), d = s && dirOf(s); at.set(n, (at.get(n) || 0) + 1); if (d && PC() && b.room?.test(last1(d))) dirs1.set(d, (dirs1.get(d) || 0) + 1); }); b.path ??= most(dirs1)?.[0]; if (b.path) { b.name = dirLabel(b.path); b.g = groups.find(g => g.path && key3(g.path) === key3(b.path)); } else { b.dir = most(at)?.[0]; b.g = groups.find(g => g.name === b.name); if (b.g) b.path = b.g.path; }
  }
  const one = new Map(); for (const b of B1) { const k = b.g?.id || (b.path ? key3(b.path) : b.name), o = one.get(k); if (o) o.L.push(...b.L); else one.set(k, b); } B1 = [...one.values()].filter(b => b.g || b.path || b.L.length > 2).sort((a, b) => b.L.length - a.L.length).slice(0, 40);
  const in1 = new Set(B1.flatMap(b => b.L)), sets = near.map(M => M.map(id => byItem.get(id)).filter(p => p && here1(p) && !p.bin)).map(M => [M[0], ...M.slice(1).filter(p => !p.shots)]).filter(M => M.length > 1); return { B: B1, sets, rest: L.filter(p => !in1.has(p)) };
}
