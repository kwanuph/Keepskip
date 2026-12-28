/* ---------- 글과 단추 ---------- */
const facts = p => `<dl class="facts"><div><dt>${p.kind === 'memo' && p.exact ? '쓴 날' : p.exact || p.kind === 'shot' ? '날짜' : '파일 날짜'}</dt><dd>${full(p.t)} ${clock(p.t)}</dd></div>${p.edit ? `<div><dt>고친 날</dt><dd>${full(p.edit)} ${clock(p.edit)}</dd></div>` : ''}<div class="k"><dt>종류</dt><dd>${p.label}</dd></div><div><dt>${p.app && p.app !== 'Obsidian' ? '제목' : '파일 이름'}</dt><dd class="cut" title="${esc(p.name)}">${esc(p.name)}</dd></div><div><dt>저장 위치</dt><dd>${p.lost ? '원본 없음' : spots(p).map(s => `<span class="cut" title="${esc(whole(s))}">${esc(whole(s))}</span>`).join('')}</dd></div>${p.mates ? `<div><dt>함께 있는 파일</dt><dd>${p.mates}개</dd></div>` : ''}${homes(p).length ? `<div class="f"><dt>폴더</dt><dd>${homes(p).map(id => esc(byId[id].name)).join(', ')}</dd></div>` : ''}</dl>`;
const ic = k => `<svg class="ic" aria-hidden="true"><use href="#${k}"/></svg>`, btn = (act, t, pri, dis, key) => `<button class="btn${pri ? ' pri' : ''}" data-do="${act}"${dis ? ' disabled' : ''}>${esc(t)}${key ? ic(key) : ''}</button>`, round = (act, t, k, c = '') => `<button class="rnd${c}" data-do="${act}" aria-label="${t}" title="${t}">${ic(k)}</button>`, exit1 = d => round(d, '뒤로', 'bk', ' back');
const key = (act, t, k, c, dis) => `<button class="key ${c}" data-do="${act}"${dis ? ' disabled' : ''}>${ic(k)}<span>${t}</span></button>`, head = (b, s, c = '') => `<div class="hd${c}"><b>${b}</b>${s ? `<span class="cut">${s}</span>` : ''}</div>`, tub = (t, c = '') => `<div class="tub${c}">${t}</div>`;
const YOIL = '일월화수목금토', day1 = t => `${Dt(t).getUTCFullYear() === Dt(nowLocal()).getUTCFullYear() ? '' : Dt(t).getUTCFullYear() + '년 '}${md(t)} ${YOIL[Dt(t).getUTCDay()]}요일`, about = p => `<button class="hd" data-do="info" aria-expanded="${S.info}" title="정보"><b><span class="cut">${day1(p.t)}</span>${ic('d')}</b><span class="cut">${esc(p.app ? p.label : srcName(p.sp[0].s))}, ${clock(p.t)}</span></button>`;
const ICONS = { acrylic: '아크릴', felt: '펠트' }; let icon = 'acrylic', num = null;
const picked = () => (S.mode === 'one' ? (S.p ? [S.p] : []) : S.mode === 'set' ? (S.cur ? S.cur.m.filter(p => !S.off.has(p)) : []) : S.wall.filter(p => S.sel.has(p)));
function draw() {
  const v = S.view, ks = $('.kinds > div', ui)?.scrollLeft || 0, p = v === 'sort' ? S.p : v === 'one' ? S.list[S.i] : null, n = S.src && v === 'sort' ? S.q.length : S.n; stage.dataset.view = v; let h = ''; const count = `<em class="${num != null && num !== n ? 'tick' : ''}">${num1(n)}</em>`;
  if (v === 'first') h = opening(count);
  else if (v === 'all' || v === 'src') {
    const mv = movable().length, wd = wider(), bin = S.nb && (n || mv || wd), mvs = mv && (n || wd), seg = (d, t, c) => `<button data-do="${d}">${t}<i>${num1(c)}</i></button>`;
    h = `<h1 class="brand"><button data-do="icon" title="앱 아이콘 선택"><i class="mk ${icon}"></i>${WORD}</button></h1><div class="acts">${(v === 'src' || !n) && !(mv && !n && !wd) ? btn('real', '실제 폴더로 옮기기') + btn('fmore', '저장 위치 추가') : ''}${round('find', '검색', 's')}</div>`
      + `<div class="foot">` + ((n ? `<p class="cnt"><b>${count}</b><span>정리할 파일</span></p>` : '<p class="cnt none1"><span>정리할 파일이 없습니다</span></p>') + (`<div class="tabs" role="group" aria-label="보기">${n ? `<button data-do="heap" aria-pressed="${v === 'all'}">${groups.length ? '폴더' : '전체'}</button><button data-do="src" aria-pressed="${v === 'src'}">저장 위치</button>` : ''}${bin ? seg('bin', '지울 파일', S.nb) : ''}${mvs ? seg('moves', '옮길 파일', mv) : ''}</div>`)
      + (n ? btn('sort', '정리 시작', 1, 0, 'ar') : wd ? btn('fwide', `${wd[1]} ${num1(wd[2])}개 ${wd[0] === 'all' ? '' : '더 '}정리`, 1) : mv ? btn('moves', `옮길 파일 ${num1(mv)}개 확인`, 1) : S.nb ? btn('bin', `지울 파일 ${num1(S.nb)}개 확인`, 1) : '')) + '</div>';
  }
  else if (v === 'group') h = exit1('home') + head(`${esc(S.g.name)}<i>${num1(S.g.n)}</i>`, term(S.g.m), ' big');
  else if (v === 'bin') { const c = S.list.filter(able).length, no = S.list.length - c; h = exit1('home') + head(`지울 파일<i>${num1(S.list.length)}</i>`, no ? `${num1(no)}개는 지금 지울 수 없습니다` : '', ' big') + tub(btn('unbin', '모두 되돌리기') + (no && !c ? btn('stuck', '이유 보기') : '') + (c ? btn('erase', `${num1(c)}개 지우기`, 1) : ''), ' slim'); }
  else if (S.burst) { const c = S.burst.shots.length, k = S.sh.size; h = exit1('fold') + head(`연사<i>${c}장</i>`, '', ' big') + tub(`<p class="ask"><b>${k}장 선택</b><span>${!k ? '남길 사진을 고르세요' : k < c ? `나머지 ${c - k}장은 지울 파일로 옮깁니다` : '지우는 사진이 없습니다'}</span></p>${btn('fold', '취소')}${btn('keep', k === c ? '모두 남기기' : k ? `${k}장만 남기기` : '남기기', 1, !k)}`, ' slim'); }
  else if (v === 'find') h = exit1('home') + (S.word ? (S.list.length ? head(num1(S.list.length) + '개', '', ' big') : '<p class="none">검색 결과 없음</p>') : '');
  else if (v === 'one' && p) h = exit1('shut') + about(p) + (S.info ? `<div class="card">${facts(p)}</div>` : '') + tub(`<p class="ix">${num1(S.i + 1)} / ${num1(S.list.length)}</p>` + (S.back === 'bin' ? btn('unbin1', '되돌리기', 1) : btn('trash', '지우기') + (p.g ? btn('out', '폴더에서 제거') + btn('folders', '폴더 변경', 1) : btn('lone', '폴더에 추가', 1))), ' slim');
  else if (p) {
    const one = S.mode === 'one', kind = S.mode === 'kind', L = picked(), g = S.g; S.tell = !lead1() ? null : bare() ? ['새 폴더', '아직 만든 폴더가 없습니다', '만들기'] : [g.name, one ? S.why[1] : `${made0(g) ? '새 폴더, ' : ''}${span(L.length ? L : S.cur?.m || S.wall)}`, one ? '추가' : `${num1(L.length)}개 추가`];
    h = exit1('stop') + (one ? about(p) : head(L.length ? `${num1(L.length)}개 선택` : '선택한 파일이 없습니다', S.src ? esc(srcName(S.src)) : '정리할 파일')) + `<div class="pick mode" role="group" aria-label="정리 방식">${MODE.map(([k, t]) => `<button data-mode="${k}" aria-pressed="${S.mode === k}">${t}</button>`).join('')}</div>` + `<p class="left1"><b>${count}</b>개 남음</p>` + round('undo', '실행 취소', 'u', ' un' + (S.past.length ? '' : ' off')) + (one && S.info ? `<div class="card">${facts(p)}</div>` : '');
    if (kind) h += `<div class="kinds"><div role="group" aria-label="종류">${SORTS.map((k, i) => [k, i, S.tally[i]]).filter(k => k[2]).map(([k, i, c]) => `<button data-kind="${i}" aria-pressed="${i === S.kd}">${k.name}<i>${num1(c)}</i></button>`).join('')}</div><button data-do="every">모두 선택</button></div>`;
    h += key('trash', '지우기', 't', 'k0', !L.length) + (bare() ? '' : `<div class="keys k1${groups.length ? '' : ' solo'}">${key('fresh', '새 폴더', 'p', '', !L.length)}${groups.length ? key('folders', '모든 폴더', 'g', '', !L.length) : ''}</div>`) + (kind ? key('clear', '선택 해제', 'x', 'k2', !L.length) : key('later', '나중에', 'ar', 'k2'));
  }
  num = n; const at0 = $('.scr', ui)?.scrollTop || 0; stage.classList.remove('born'); ui.innerHTML = h; if (v === 'first') { const e = $('.scr', ui); if (e) e.scrollTop = at0; stand(); } mid1(); const kb = $('.kinds > div', ui); if (kb) kb.scrollLeft = ks;
  const b = $('[data-do=trash], [data-do=bin]', ui); if (b) { const r = b.getBoundingClientRect(), o = stage.getBoundingClientRect(); S.sink = { x: r.left - o.left + r.width / 2, y: r.top - o.top + r.height / 2 }; } stage.style.setProperty('--cb', (v === 'group' || v === 'find' ? 28 : TUB() + 44) + 'px');
  const f = v === 'find'; if (bar.hidden === f) bar.hidden = !f; $('.chips', bar).hidden = !!S.word; $('.wipe', bar).hidden = !word.value; play(); dirty = 3;
}
let tt; const hush = () => { $('.toast', stage)?.remove(); clearTimeout(tt); }, keep1 = (fn, later) => { fn.later = later; S.past.push(fn); if (S.past.length > 60) S.past.shift(); };
function mid1() { // 가운데 놓은 것이 왼쪽 글이나 오른쪽 단추에 닿으면 옆으로 옮긴다
  const m = $('.mode', ui), n = $('.hd', ui); if (!m || !n) return; const at = m.getBoundingClientRect(), R = Math.min(W, ...$$('.left1, .un', ui).map(e => e.getBoundingClientRect()).filter(r => r.width).map(r => r.left)) - 14, L = n.getBoundingClientRect().right + 14, x = clamp(at.left, L, Math.max(L, R - at.width)) - at.left; if (Math.abs(x) > .5) m.style.marginLeft = x + 'px';
}
function toast(t, once) { hush(); const e = document.createElement('div'); e.className = 'toast'; e.setAttribute('role', 'status'); e.innerHTML = `<span>${esc(t)}</span>${once ? '' : '<button data-do="undo">실행 취소</button>'}`; e.classList.toggle('once', !!once); e.addEventListener('click', x => { if (!x.target.closest('button')) hush(); }); stage.append(e); tt = setTimeout(hush, 4200); }

/* ---------- 정리와 이동 ---------- */
const line2 = () => S.loose.filter(p => !S.src || p.sp[0].s === S.src).map(p => [p.skip || 0, -dkey(p.t), p.t, p]).sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]).map(a => a[3]); // 최근 날부터 같은 날끼리. 미룬 것은 뒤로
function cluster() { // 같은 폴더로 갈 것끼리 묶는다. 미룬 것은 따로 뒤로 보낸다
  const by = new Map(), n = 9, o = []; S.q.slice(0, 600).forEach(p => { const g = TO(p), k = (p.skip ? '~' : '') + (g ? g.id || g.name : '-'); by.has(k) ? by.get(k).m.push(p) : by.set(k, { g, late: !!p.skip, m: [p] }); });
  by.forEach(c => { for (let i = 0; i < c.m.length; i += n) o.push({ g: c.g, late: c.late, m: c.m.slice(i, i + n).sort((a, b) => a.t - b.t) }); }); return o.sort((a, b) => a.late - b.late || !a.g - !b.g);
}
function guess() { const c = new Map(), L = picked(); L.slice(0, 400).forEach(p => { const g = TO(p); if (g) c.set(g, (c.get(g) || 0) + 1); }); const b = most(c); S.g = b && b[1] * 2 > Math.min(400, L.length) ? b[0] : null; } // 고른 것의 절반 넘게 같은 폴더로 갈 때만 추천한다
function aim() {
  S.info = false; S.burst = null; S.pull = S.drop = S.hov = null; S.free = false; S.off = new Set(); clearTimeout(S.warm); if (S.fg) { faces(S.fg); S.fg = null; }
  if (S.mode === 'set') { S.cur = cluster()[0] || null; S.p = S.cur?.m[0] || null; S.g = S.cur?.g || null; return; }
  if (S.mode === 'kind') { S.tally = SORTS.map(k => S.q.reduce((n, p) => n + k.has.has(p.kind), 0)); if (!S.tally[S.kd]) { S.kd = Math.max(0, S.tally.findIndex(n => n)); S.wy = 0; } S.wall = S.q.filter(p => SORTS[S.kd].has.has(p.kind)).sort((a, b) => b.t - a.t); S.wallV++; S.sel = new Set(S.wall.filter(p => S.sel.has(p))); S.p = S.wall[0] || null; guess(); return; }
  S.p = S.q[0] || null; S.g = TO(S.p); S.why = S.p ? why(S.p) : null; if (S.g && !made0(S.g)) faces(S.fg = S.g, proof(S.why[2], 3)); S.warm = setTimeout(() => S.q.slice(1, 3).forEach(p => sharp(p, 1200)), 700);
}
function relist() {
  const v = base1(); S.list.forEach(p => { p.li = null; }); S.list = v === 'bin' ? items.filter(p => p.bin && !p.gone).sort((a, b) => a.t - b.t) : v === 'group' ? [...S.g.m].sort((a, b) => a.t - b.t) : v === 'find' && S.word ? search(S.word) : []; S.listV++;
  let was = ''; const far1 = v === 'find' || S.list.length > 1 && S.list.at(-1).t - S.list[0].t > 45 * DAY; S.list.forEach((p, i) => { p.li = i; const d = Dt(p.t), k = far1 ? `${d.getUTCFullYear()}년 ${d.getUTCMonth() + 1}월` : md(p.t); p.ms = was.slice(0, 5) === k.slice(0, 5) ? k.slice(6) : ''; p.mk = k === was ? null : was = k; });
}
const terms = w => w.toLowerCase().replace(/[ㄱ-ㅎㅏ-ㅣ]+$/, '').split(/\s+/).filter(Boolean);
async function dig(w) { // 화면에 다 받지 않은 긴 메모는 기록에서 찾는다
  const words = terms(w); if (!words.length || !items.some(p => p.long)) return; const L = await call('grep', { words }).catch(() => []); if (S.view !== 'find' || S.word !== w || !L.length) return; S.deep = { w, ids: new Set(L) }; const n = S.list.length; if (search(w).length !== n) change(() => { relist(); draw(); }, { dur: 460 });
}
function search(w) { const q = terms(w); if (!q.length) return []; return items.filter(p => { if (!alive(p)) return false; if (S.deep?.w === w && S.deep.ids.has(p.id)) return true; const h = [p.label, ...spots(p).flatMap(s => [s.n, srcName(s.s), s.d]), p.body, full(p.t), ...homes(p).map(id => byId[id].name)].join(' ').toLowerCase(); return q.every(x => h.includes(x)); }).sort((a, b) => a.t - b.t); }
const home = () => { Object.assign(S, { view: 'all', g: null, p: null, src: null, word: '', hov: null, hovp: null, info: false, burst: null, pull: null, drop: null, sv: 0, scroll: 0, glide: null }); word.value = ''; index(); relist(); draw(); if (S.wait) setTimeout(renew, 900); };
function sort(src, first) { hush(); if (!S.n) return; S.past = []; change(() => { S.src = src || null; S.view = 'sort'; S.word = ''; S.scroll = 0; S.hovp = null; index(); relist(); S.q = line2(); S.sel = new Set(); S.wy = 0; if (first) { S.mode = 'one'; S.q = [first, ...S.q.filter(p => p !== first)]; } aim(); S.snap = true; draw(); }, { dur: 860, delay: p => (p.g ? Math.min(20, byId[p.g].i) * 12 : 0) }); }
const leave = ms => { if (!S.p) setTimeout(() => { if (S.view === 'sort' && !S.p) { S.past = S.past.filter(f => !f.later); change(home, { dur: 780 }); } }, still ? 0 : ms); }; // 모두 정리하면 첫 화면으로
const newId = () => Math.max(Date.now(), ...groups.map(g => g.id + 1));
function put(g, more = []) {
  const L = picked(); if (S.view !== 'sort' || !g) return; if (!L.length) return nudge2(); const made = made0(g); if (made) { g = { id: newId(), name: g.name, m: [], n: 0 }; }
  const from = new Map(L.map(p => [p, p.cur])), d = 860, gap = Math.min(70, 420 / L.length), undo = snap(L), also = [];
  keep1(() => change(() => { undo(); if (made) { groups.splice(groups.indexOf(g), 1); delete byId[g.id]; g.el.remove(); later1(); } index(); if (S.view === 'sort') { S.q = [...L, ...S.q]; aim(); } relist(); draw(); }, { dur: 640, top: L[0] }));
  change(() => { if (made) { groups.push(g); byId[g.id] = mark(g); for (const k of ['geo', 'la', 'bw', 'bh', 'bf']) g[k] = k === 'geo' ? spare.geo && { ...spare.geo } : spare[k]; spare.la = 0; } L.forEach(p => { p.g = g.id; p.seq = ++S.seq; p.skip = 0; p.refs = null; }); more.forEach(h => L.forEach(p => { const q = pair(p, h.id, ++S.seq, from.get(p)); (p.refs ??= []).push(q); also.push([q, h, from.get(p)]); })); const gone = new Set(L); S.q = S.q.filter(q => !gone.has(q)); S.sel = new Set(); index(); aim(); draw(); }, { dur: 620 });
  const land = g => { g.sv = -5.5; }; const fly = S.flying = new Map(); [...L.slice(-40).map(p => [p, g, from.get(p)]), ...also.slice(-80)].forEach(([p, g, f], k) => { if (still || !f) return land(g); if (!cast.includes(p)) cast.push(p); fly.set(g, (fly.get(g) || 0) + 1); p.tw = { f, t0: performance.now() + (more.length ? Math.min(k * 110, 900) : k * gap), d, e: io, fly: 1, end: () => { fly.set(g, fly.get(g) - 1); land(g); } }; }); if (still) S.flying = null;
  toast(`${more.length ? `폴더 ${more.length + 1}개` : g.name}에 ${L.length > 1 ? num1(L.length) + '개 ' : ''}추가했습니다`); leave(d + Math.min(1300, gap * L.length + 110 * also.length) + 420);
}
function refile(p, ids, say, back) { // 한 항목이 담긴 폴더를 바꾼다
  const b = p.ref || p, g = S.g, undo = snap([b]), at = p.cur; hush(); keep1(() => change(() => { undo(); index(); if (S.view !== 'sort') relist(); else { S.q = S.q.filter(q => !q.g); aim(); } draw(); }, { dur: 600 }));
  change(() => {
    const was = new Map([[b.g, b.seq], ...(b.refs || []).map(q => [q.g, q])]), keep = homes(b).filter(id => ids.includes(id)), L = [...keep, ...ids.filter(id => !keep.includes(id))]; b.g = L[0] ?? null; b.seq = L[0] ? (was.get(L[0])?.seq ?? was.get(L[0]) ?? ++S.seq) : 0; b.refs = L.length > 1 ? L.slice(1).map(id => (was.get(id)?.ref ? was.get(id) : pair(b, id, ++S.seq, at))) : null;
    S.info = false; index(); relist(); const i = S.list.findIndex(q => (q.ref || q) === b); if (i < 0 || back) { S.view = S.back; relist(); } else S.i = i; draw();
  }, { dur: 620, top: p }); toast(say); if (S.back === 'group' && !g.n) change(home, { dur: 720 });
}
const nudge2 = () => { const c = $('.hd', ui); if (c) { c.classList.remove('nudge'); void c.offsetWidth; c.classList.add('nudge'); } }; // 고른 것이 없을 때 안내 글을 흔든다
const toggle = p => change(() => { const s = S.mode === 'set' ? S.off : S.sel; s.has(p) ? s.delete(p) : s.add(p); if (S.mode === 'kind') guess(); draw(); }, { dur: 260, e: outQ }), turn = m => { if (m === S.mode) return; hush(); change(() => { S.mode = m; S.sel = new Set(); S.wy = 0; aim(); draw(); }, { dur: 680, delay: p => (p.g ? 0 : p.rnd[4] * 90) }); };
function open(g) { hush(); if (!g.n) return; S.past = []; change(() => { S.view = 'group'; S.g = g; S.hov = S.hovp = null; S.scroll = 0; relist(); draw(); }, { dur: 780, from: g, delay: p => (p.g === g.id ? Math.max(0, p.k) * 40 : 0) }); }
function single(i) { hush(); change(() => { if (S.view !== 'one') S.back = S.view; S.view = 'one'; S.i = i; S.info = false; S.hovp = null; draw(); }, { dur: 540, top: S.list[i] }); }
function step(d) { if (S.burst) return; const i = clamp(S.i + d, 0, S.list.length - 1); if (i === S.i) return change(() => { S.pull = null; }, { dur: 320, e: outQ }); change(() => { S.i = i; S.pull = null; S.info = false; draw(); }, { dur: 460, e: outQ }); }
function swap(fn) { // 폴더와 저장 위치를 바꿔 볼 때 판을 하나씩 뒤집는다
  hush(); const was = marks().filter(g => g !== spare && g.geo && g.la > .5); S.hox = 0; change(fn, { dur: 560 }); if (still) return; const t0 = performance.now();
  marks().filter(g => g !== spare).forEach((g, i) => { const o = was[i]; g.la = 1; g.in = null; if (o) { o.la = 0; o.flip = null; g.flip = { o, t0: t0 + i * 45, d: 560 }; g.geo = { ...o.geo }; g.gf = { f: { ...o.geo }, t0, d: 560, e: io }; } else { g.flip = g.gf = g.geo = null; g.in = [{ t0: t0 + i * 45, d: 700 }, { t0: t0 + 120 + i * 45, d: 640 }]; } });
}
const choose = m => { if (m.pk) return mind(m); if (S.view === 'sort') push1(m); else if (m.src) sort(m.id); else open(m); };

/* ---------- 지울 항목에 모으기 ---------- */
function toss(L) { // 바로 지우지 않고 모아 둔다
  const srt = S.view === 'sort'; if (!L.length) return nudge2(); hush(); L = L.map(p => p.ref || p); const undo = snap(L), g = S.g, gone = new Set(L);
  keep1(() => change(() => { undo(); index(); if (S.view === 'sort') { S.q = [...L.filter(p => !p.g), ...S.q]; aim(); } relist(); draw(); }, { dur: 560, top: L[0] }));
  change(() => { L.forEach(p => { p.bin = ++S.seq; }); S.sel = new Set(); if (srt) S.q = S.q.filter(q => !gone.has(q)); else { S.view = S.back; S.info = false; } index(); if (srt) aim(); else relist(); draw(); }, { dur: 620, e: t => t * t * (3 - 2 * t) }); L.forEach(p => { if (p.tw) p.tw.toss = 1; });
  toast(`${L.length > 1 ? num1(L.length) + '개를 ' : ''}지울 파일로 옮겼습니다`); if (srt) leave(900); else if (S.back === 'group' && !g.n) change(home, { dur: 720 });
}
function restore(L) { L.forEach(p => { p.bin = 0; if (p.from) { const l = p.from; if (!l.bin && !l.gone && !l.lead) { p.lead = l; l.shots = [...(l.shots || [l]), p]; } p.from = null; } }); } // 연사에서 고르지 않았던 장면은 연사로 돌아간다
const settle = () => { index(); if (S.view !== 'bin') { relist(); return draw(); } S.nb ? (relist(), draw()) : home(); }; // 보던 목록이 비면 첫 화면으로
const back1 = (undo, dur = 600) => keep1(() => change(() => { undo(); index(); relist(); draw(); }, { dur })), withBurst = p => [...new Set([p, p.from, ...(p.from?.shots || p.shots || [])].filter(Boolean))];
const act = {
  home() { hush(); S.past = []; change(home, { dur: 720 }); }, stop() { hush(); S.past = []; change(home, { dur: 780, top: S.p }); }, sort: () => sort(), src() { if (S.view !== 'src') swap(() => { S.view = 'src'; S.scroll = 0; S.hov = S.hovp = null; index(); draw(); }); }, heap() { if (S.view !== 'all') swap(home); },
  find() { hush(); S.past = []; chips(); S.view = 'find'; S.scroll = 0; S.word = word.value = ''; S.hov = S.hovp = null; draw(); word.focus(); }, put() { put(S.g); },
  later() { const L = S.mode === 'set' ? S.cur?.m : S.p && [S.p]; if (S.mode === 'kind') return act.clear(); if (!L || S.q.length <= L.length) return back(); hush(); const undo = snap(L), gone = new Set(L); keep1(() => change(() => { undo(); S.q = [...L, ...S.q.filter(p => !gone.has(p))]; aim(); draw(); }, { dur: 560, top: L[0] }), true); L.forEach(p => { p.skip = ++S.seq; }); change(() => { S.q = [...S.q.filter(p => !gone.has(p)), ...L]; aim(); draw(); }, { dur: 600 }); },
  clear() { change(() => { S.sel = new Set(); guess(); draw(); }, { dur: 240, e: outQ }); }, every() { change(() => { S.sel = new Set(S.wall); guess(); draw(); }, { dur: 240, e: outQ }); },
  peek() { peek(); }, next() { leaf(front(), 1); }, prev() { leaf(front(), -1); }, undo() { hush(); S.past.pop()?.(); }, trash() { if (S.burst) return; toss(S.view === 'one' ? [S.list[S.i]] : picked()); },
  bin() { hush(); S.past = []; S.back = 'bin'; change(() => { S.view = 'bin'; S.scroll = 0; S.hov = S.hovp = null; relist(); draw(); }, { dur: 700 }); },
  unbin() { const L = S.list, undo = snap([...new Set(L.flatMap(withBurst))]); hush(); back1(undo); change(() => { restore(L); settle(); }, { dur: 760 }); toast(`${num1(L.length)}개를 되돌렸습니다`); },
  unbin1() { const p = S.list[S.i], undo = snap(withBurst(p)); hush(); back1(undo); change(() => { restore([p]); S.view = 'bin'; S.info = false; settle(); }, { dur: 620, top: p }); toast(`${p.g ? byId[p.g].name + ' 폴더' : '정리할 파일'}로 되돌렸습니다`); },
  shots() { const p = front(); if (!(p?.shots?.length > 1)) return; hush(); change(() => { S.burst = p.ref || p; S.sh = new Set([S.burst]); S.info = false; draw(); }, { dur: 560, e: outQ }); }, fold() { change(() => { S.burst = null; draw(); }, { dur: 460, e: outQ }); },
  keep() { // 고른 장면만 남기고 나머지는 지울 항목으로. 대표를 고르지 않았으면 고른 첫 장이 대표가 된다
    const L = S.burst, all = L.shots, on = S.sh; if (!on.size) return nudge2(); if (on.size === all.length) return act.fold(); const undo = snap(all), q0 = [...S.q], head = on.has(L) ? L : [...on].sort((a, b) => a.t - b.t || a.id - b.id)[0], off = all.filter(p => !on.has(p)), left = all.filter(p => on.has(p));
    keep1(() => change(() => { undo(); index(); if (S.view === 'sort') { S.q = q0.filter(p => !p.g && !p.bin); aim(); } relist(); draw(); }, { dur: 560 }));
    change(() => { if (head !== L) crown(L, head); off.forEach(p => { p.lead = null; p.shots = null; p.from = head; p.bin = ++S.seq; }); head.shots = left.length > 1 ? [head, ...left.filter(p => p !== head)] : null; S.burst = null; S.q = S.q.map(p => (p === L ? head : p)); if (S.p === L) S.p = head; index(); relist(); if (S.view === 'one') S.i = Math.max(0, S.list.findIndex(p => (p.ref || p) === head)); draw(); }, { dur: 640 }); off.forEach(p => { if (p.tw) p.tw.toss = 1; }); toast(`${off.length}장을 지울 파일로 옮겼습니다`);
  }, info() { hush(); change(() => { S.info = !S.info; draw(); }, { dur: 420, e: outQ }); },
  shut() { const p = S.list[S.i]; change(() => { S.view = S.back; S.info = false; S.pull = null; if (p) S.scroll = clamp((p.fy || 0) + S.y0, 0, S.max); draw(); }, { dur: 520, top: p }); },
  out() { const p = S.list[S.i], g = S.back === 'group' ? S.g : byId[p.g]; refile(p, homes(p).filter(id => id !== g.id), `${g.name} 폴더에서 제거했습니다`, true); }, lone() { sort(null, S.list[S.i]); },
  fresh() { // 새 폴더 이름
    const p = picked()[0]; if (!p) return nudge2(); change(() => { S.pull = S.drop = null; }, { dur: 360, e: outQ }); const tips = [...new Set([made0(S.g) && S.g.name, p.dir, `${Dt(p.t).getUTCFullYear()}년 ${Dt(p.t).getUTCMonth() + 1}월`])].filter(t => t && t.length < 25 && !groups.some(g => g.name === t)).slice(0, 3), e = document.createElement('div'); e.className = 'sheet';
    e.innerHTML = `<form role="dialog" aria-label="새 폴더"><h2>새 폴더</h2><button type="button" class="rnd shut" aria-label="닫기"><svg class="ic"><use href="#x"/></svg></button><input placeholder="폴더 이름" aria-label="폴더 이름" maxlength="24" autocomplete="off" spellcheck="false">${tips.length ? `<div class="chips">${tips.map(t => `<button type="button" data-idea>${esc(t)}</button>`).join('')}</div>` : ''}<button class="btn pri" disabled>만들기</button></form>`; stage.append(e); const f = $('form', e), i = $('input', e), b = $('.pri', e), ok = () => { b.disabled = !i.value.trim(); }; i.addEventListener('input', ok);
    e.addEventListener('click', x => { if (x.target === e || x.target.closest('.shut')) return e.remove(); if (x.target.dataset.idea != null) { i.value = x.target.textContent; ok(); i.focus(); } }); f.addEventListener('submit', x => { x.preventDefault(); const name = i.value.trim(); if (!name) return; e.remove(); put(idea(name)); }); i.focus(); },
};
function crown(a, b) { // 연사의 대표를 a에서 b로 바꾼다. 담긴 폴더도 이어받는다
  b.lead = null; b.shots = a.shots; b.g = a.g; b.seq = a.seq; b.skip = a.skip; b.refs = a.refs?.map(q => pair(b, q.g, q.seq, q.cur)) || null; a.g = null; a.seq = 0; a.refs = null; a.shots = null; b.shots.forEach(p => { if (p !== b) p.lead = b; }); }

const X = '<button class="rnd shut" aria-label="닫기"><svg class="ic"><use href="#x"/></svg></button>', sheet = (cls, title, body) => { const e = document.createElement('div'); e.className = 'sheet'; e.innerHTML = `<div class="list ${cls}" role="dialog" aria-label="${esc(title)}"><h2>${esc(title)}</h2>${X}${body}</div>`; e.addEventListener('click', x => { if ((x.target === e || x.target.closest('.shut')) && !e.busy) e.remove(); }); stage.append(e); return e; };
act.folders = () => { // 전체 폴더에서 고르기. 평소에는 하나를 누르면 끝나고, 여러 폴더는 따로 켠다
  const one = S.view === 'one', p = one ? S.list[S.i] : null; if (!one && !picked().length) return nudge2(); if (!groups.length) return act.fresh(); const was = one ? homes(p) : S.g && !made0(S.g) ? [S.g.id] : [], on = new Set(was); let many = one;
  const e = sheet('', one ? '폴더 변경' : '폴더 선택', `<div class="grid">${groups.map(g => `<button data-to="${g.id}">${thumb(g.m.at(-1))}<svg class="ck"><use href="#ck"/></svg><b>${esc(g.name)}</b><i>${num1(g.n)}</i></button>`).join('')}</div><div class="two"></div>`);
  const show = () => { $('.list', e).classList.toggle('many', many); $$('[data-to]', e).forEach(b => { const h = on.has(+b.dataset.to); b.toggleAttribute('aria-current', !many && h); many ? b.setAttribute('aria-pressed', h) : b.removeAttribute('aria-pressed'); }); const same = on.size === was.length && was.every(id => on.has(id));
    $('.two', e).innerHTML = one ? `<button class="btn pri" data-ok${same ? ' disabled' : ''}>${on.size ? '저장' : '모든 폴더에서 제거'}</button>` : many ? `<button class="btn" data-many>취소</button><button class="btn pri" data-ok${on.size ? '' : ' disabled'}>${on.size > 1 ? `폴더 ${on.size}개에 추가` : '추가'}</button>` : '<button class="btn" data-new>새 폴더</button><button class="btn" data-many>여러 폴더 선택</button>'; };
  show(); e.addEventListener('click', x => { const b = x.target.closest('button'), d = b?.dataset; if (!b) return; const id = +d.to;
    if (d.to && !many) { e.remove(); put(byId[id]); } else if (d.to) { on.has(id) ? on.delete(id) : on.add(id); show(); } else if (d.many != null) { many = !many; if (!many) { on.clear(); was.forEach(id => on.add(id)); } show(); } else if (d.new != null) { e.remove(); act.fresh(); }
    else if (d.ok != null) { e.remove(); const ids = [...on]; if (one) return refile(p, ids, ids.length ? '폴더를 바꿨습니다' : '모든 폴더에서 제거했습니다'); const [g, ...more] = ids.map(id => byId[id]); put(g, more); } });
};
act.icon = () => { // 로고 재질 고르기
  hush(); const e = sheet('icons', '앱 아이콘', `<div class="pair">${Object.entries(ICONS).map(([k, t]) => `<button data-icon="${k}" aria-pressed="${k === icon}"><span><i class="mk ${k}"></i></span><b>${t}</b></button>`).join('')}</div>`);
  e.addEventListener('click', x => { const b = x.target.closest('[data-icon]'); if (!b) return; icon = b.dataset.icon; keepSet('icon', icon); call('icon', { name: icon }).catch(() => {}); e.querySelectorAll('[data-icon]').forEach(c => c.setAttribute('aria-pressed', c === b)); draw(); });
};
let ft; const chips = () => { const c = new Map(); groups.forEach(g => c.set(g.name, g.n + 1e6)); items.forEach(p => { if (p.dir && alive(p)) c.set(p.dir, (c.get(p.dir) || 0) + 1); }); $('.chips', bar).innerHTML = [...c].filter(x => x[0].length < 14).sort((a, b) => b[1] - a[1]).slice(0, 5).map(([t]) => `<button data-word>${esc(t)}</button>`).join(''); };
$('.wipe', bar).addEventListener('click', () => { word.value = ''; word.dispatchEvent(new Event('input')); word.focus(); }); word.addEventListener('input', () => { $('.wipe', bar).hidden = !word.value; clearTimeout(ft); ft = setTimeout(() => { const w = word.value.trim(); if (S.view !== 'find' || w === S.word) return; change(() => { S.word = w; S.scroll = 0; relist(); draw(); }, { dur: 640 }); dig(w); }, 170); });
