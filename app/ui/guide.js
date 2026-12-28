/* ---------- 추천: 이미 정리한 것과 원래 폴더, 날짜, 위치, 이름을 견준다 ---------- */
const ideas = new Map(), made0 = g => !!g && !byId[g.id]; // made0: 아직 만들지 않은, 추천만 한 폴더
const cellOf = g => `${Math.round(g[0] * 40)}/${Math.round(g[1] * 32)}`, dirKey = p => `${p.sp[0].s}/${p.sp[0].d}`, words = s => s.toLowerCase().split(/[^0-9a-z가-힣]+/).filter(w => w.length > 1 && !/^\d+$/.test(w) && !/^\d*(년|월|일)$/.test(w));
let know = { ver: -1 };
function learn() { // 폴더마다 담긴 것의 날짜, 원래 폴더, 위치를 모아 둔다
  if (know.ver === S.ver) return know; const k = know = { ver: S.ver, day: new Map(), dir: new Map(), cell: new Map(), word: [], trip: new Map(), near: new Map() };
  const put = (m, key, g) => { let t = m.get(key); if (!t) m.set(key, t = new Map()); t.set(g, (t.get(g) || 0) + 1); };
  for (const g of groups) { for (const p of g.m) { if (p.kind !== 'shot') put(k.day, dkey(p.t), g); if (p.dir) put(k.dir, dirKey(p), g); if (p.geo) put(k.cell, cellOf(p.geo), g); } words(g.name).forEach(w => k.word.push([w, g])); }
  const L = items.filter(p => alive(p) && (p.kind === 'photo' || p.kind === 'video')).sort((a, b) => a.t - b.t); let run = []; // 하루 반 넘게 쉬지 않고 이어진 사진을 한 묶음으로 본다. 이미 정리한 것도 세어야 폴더 이름이 바뀌지 않는다
  const end = () => { if (run.length > 3) { const n = new Map(), t = { L: run, name: `${Dt(run[0].t).getUTCFullYear()}년 ${span(run)}` }; run.forEach(p => { if (p.g) n.set(p.g, (n.get(p.g) || 0) + 1); k.trip.set(p, t); }); const b = most(n); t.in = b && b[1] > 1 ? byId[b[0]] : null; } run = []; };
  for (const p of L) { if (run.length && (p.t - run.at(-1).t > 1.5 * DAY || p.t - run[0].t > 16 * DAY)) end(); run.push(p); } end();
  for (const p of items) if (!p.g && alive(p) && p.dir) { const d = dirKey(p); k.near.has(d) ? k.near.get(d).push(p) : k.near.set(d, [p]); } return k;
}
const most = m => { let b = null; m?.forEach((n, g) => { if (!b || n > b[1]) b = [g, n]; }); return b; };
function idea(name) { const old = groups.find(g => g.name === name); if (old) return old; if (!ideas.has(name)) ideas.set(name, { id: 0, name, m: [], n: 0 }); return ideas.get(name); }
const SHOT = (L, n) => (L.every(q => q.kind === 'photo') ? `사진 ${n}장` : L.every(q => q.kind === 'photo' || q.kind === 'video') ? `사진과 동영상 ${n}개` : ''); // 찍은 것을 부르는 말
function advise(p) { // { g 폴더, say 이유, is 이유가 된 항목인지 }
  if (p.toV === S.ver) return p.adv; const k = learn(); p.toV = S.ver; const same = (g, say, is) => (p.adv = { g, say, is });
  const text = ' ' + words(`${p.name.replace(/\.[^.]+$/, '')} ${p.sp[0].d} ${p.body.slice(0, 300)}`).join(' '), w = k.word.find(([w]) => text.includes(w)); if (w) return same(w[1], () => `이름에 ‘${w[0]}’ 포함`, () => true);
  const day = p.kind !== 'shot' && most(k.day.get(dkey(p.t))); if (day) return same(day[0], (n, L) => (!doc(p) && SHOT(L, n) ? `같은 날 찍은 ${SHOT(L, n)}` : `같은 날 파일 ${n}개`), q => dkey(q.t) === dkey(p.t));
  const dir = p.dir && most(k.dir.get(dirKey(p))); if (dir) return same(dir[0], n => `같은 폴더에 있던 파일 ${n}개`, q => dirKey(q) === dirKey(p));
  const cell = p.geo && most(k.cell.get(cellOf(p.geo))); if (cell) return same(cell[0], n => `가까운 곳에서 찍은 사진 ${n}장`, q => q.geo && cellOf(q.geo) === cellOf(p.geo));
  const near = p.dir && k.near.get(dirKey(p)); if (near?.length > 1) return same(idea(p.dir), () => `새 폴더, 같은 폴더에 있던 파일 ${near.length - 1}개`, null), p.adv.L = near, p.adv;
  const trip = k.trip.get(p), tg = trip && (trip.in || idea(trip.name)); if (trip && !made0(tg)) return same(tg, (n, L) => `이어서 찍은 ${SHOT(L, n) || `파일 ${n}개`}`, q => k.trip.get(q) === trip); if (trip) return same(tg, () => `새 폴더, 이어서 찍은 ${SHOT(trip.L, trip.L.length - 1) || `파일 ${trip.L.length - 1}개`}`, null), p.adv.L = trip.L, p.adv; return same(null, null, null);
}
const TO = p => (p ? advise(p).g : null);
function why(p) { // [폴더 이름, 이유, 이유가 된 항목들]
  const g = S.g; if (!g) return ['추천할 폴더가 없습니다', groups.length ? '폴더를 고르세요' : '새 폴더를 만드세요', []];
  const a = advise(p); if (a.L) return [g.name, a.say(), a.L.filter(q => q !== p)]; const L = g.m.filter(q => a.is(q)); return [g.name, a.say(L.length, L), L];
}
const proof = (L, n) => { const by = new Map(); L.slice(-200).forEach(p => { by.has(p.kind) ? by.get(p.kind).push(p) : by.set(p.kind, [p]); }); const o = []; for (let i = 0; o.length < n && i < L.length; i++) for (const m of by.values()) if (m[i] && o.length < n) o.push(m[i]); return o; }; // 종류가 겹치지 않게 고른다
const span = L => { const t = L.map(p => p.t).sort((a, b) => a - b), a = md(t[0]), b = md(t.at(-1)); return a === b ? a : a.split(' ')[0] === b.split(' ')[0] ? `${a.replace('일', '')}–${b.split(' ')[1]}` : `${a}–${b}`; };
const term = L => { if (!L.length) return ''; const t = L.map(p => p.t).sort((a, b) => a - b), y = v => Dt(v).getUTCFullYear(), a = t[0], b = t.at(-1); return y(a) === y(b) ? `${y(a)}년 ${span(L)}` : `${full(a)}–${full(b)}`; };
