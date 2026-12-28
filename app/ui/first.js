/* ---------- 처음 실행: 정리할 것, 저장 위치, 불러오기 ---------- */
// S.pk 고른 종류, S.at 고른 폴더의 경로, S.hand 손으로 바꾼 곳, S.got 연결한 곳마다의 상태, S.term 기간, S.open 정리를 한 번이라도 시작했는지, S.picks 마지막으로 읽을 때의 종류
Object.assign(S, { fs: 'what', at: new Set(), hand: new Set(), got: new Map(), my: [], open: false, run: 0, picks: '', real: new Set() });
const ANY = 'photo video shot doc memo voice', FINDS = { pic: ['photo video shot', 'photo video shot'], sh: ['shot', 'shot'], vi: ['video shot', 'video shot'], dl: [ANY, 'photo video shot doc'], dt: [ANY, 'photo video shot doc'], dc: [ANY, ANY], ob: ['memo', 'memo'], an: ['memo', 'memo'], fd: [ANY, ''], cl: [ANY, ''], dr: [ANY, ''], my: [ANY, ANY] }; // 저장 위치마다 찾을 수 있는 종류와, 고르면 미리 선택할 종류
const flags = [['photo', '사진', Array(5).fill(4 / 3)], ['video', '동영상', Array(4).fill(16 / 9)], ['shot', '스크린샷', Array(4).fill(510 / 952)], ['memo', '메모', [680 / 241, 510 / 296, 510 / 374, 510 / 357]], ['doc', '문서', [510 / 292, 510 / 408, 510 / 687]], ['voice', '녹음', Array(3).fill(680 / 318)]].map(([id, name, A], i) => {
  const m = mark({ id, name, pk: true, m: [], n: A.length }); m.m = A.map((asp, k) => { const r = rng(i * 991 + k * 77 + 5); r(); return { id: `${id}-${k}`, src: `demo/${id}-${k}.webp`, demo: m, kind: id, k, asp, w: 1, h: 1, sp: [], lay: -1, cur: null, tw: null, rnd: Array.from({ length: 6 }, r) }; }); m.show = m.m; m.high = TT * m.n; return m;
}); // 아직 아무것도 읽지 않은 때라 앱에 든 견본을 보여 준다
const seen = m => S.view === 'first' && (S.fs === 'what' || S.fs === 'where' && S.pk.has(m.id)), any = (s, k) => FINDS[s.id][k].split(' ').some(x => S.pk.has(x)), spotAt = path => sources.find(s => s.path === path && !s.root);
const TERM = [['all', '전체'], ['year', '올해'], ['month', '최근 한 달']], since = k => (k === 'all' ? -1e15 : k === 'year' ? Date.UTC(Dt(nowLocal()).getUTCFullYear(), 0, 1) : nowLocal() - 30 * DAY);
function specimen(p) { // 고른 더미는 가지런히 모여 떠오르고, 고르지 않은 더미는 흐트러져 있다
  const m = p.demo, lit = S.pk.has(m.id), g = pile(m, p), j = (lit ? .2 : .62) * (1 - p.k / m.n * .75); g.p = [m.x + (p.rnd[0] - .5) * j * 1.6, g.p[1] + (lit ? .1 : 0), m.z + (p.rnd[1] - .5) * j]; g.q = lie((p.rnd[2] - .5) * j * 1.15); g.fog = lit ? 0 : .58; g.s = lit ? .36 : .16; g.sh = 1; g.a = seen(m) ? 1 : 0; return g;
}
function deck(L, R) { // 자리에 가장 크게 들어가는 칸 수로 놓는다
  let best = null; const put1 = (c, dz) => { const rows = Math.ceil(L.length / c); L.forEach((m, i) => { const a = Math.floor(i / c), n = Math.min(c, L.length - a * c); m.x = (i % c - (n - 1) / 2) * 3.75; m.z = (a - (rows - 1) / 2) * dz; }); };
  for (let c = 1; c <= L.length; c++) { let f, dz = 3.45; for (let i = 0; i < 5; i++) { put1(c, dz); f = frameIn(L.flatMap(m => [-1.5, 1.5].flatMap(x => [[m.x + x, 0, m.z + 1.05, 0], [m.x + x, .5, m.z - 1.05, 0]]).concat([[m.x, 0, m.z + 1.12, 62]])), R, 112); if (c >= L.length) break; dz = Math.max(dz, 2.17 + (58 / f.k + .35) / .717); /* 이름이 아랫줄 더미에 닿지 않게 줄을 벌린다 */ } const v = f.k * (1 - .1 * ((c - L.length % c) % c) / c); if (!best || v > best.v * 1.01) best = { c, f, v, dz }; } put1(best.c, best.dz); return best.f;
}
function stand() { // 견본이 글과 카드를 뺀 자리에 들어오게 한다
  const e = $('.flow', ui), side = e ? e.offsetWidth + 24 : 0, y1 = H - (S.fs === 'what' ? TUB() + 48 : 40), L = flags.filter(seen); if (!L.length) { S.cams ??= {}; S.cams.first ??= frameIn([[-4, 0, -3, 0], [4, 0, 3, 0]], { w: W, y0: 92, y1 }, 92); return; }
  const f = deck(L, { w: Math.max(150, W - side - 80), y0: 92, y1: Math.max(192, y1) }); f.t = [side / 2 / f.k, 0, 0]; S.cams = { first: f };
}
const hunt1 = () => [S.pit.read[0], H * .37, .5 * Math.min(1, (W - 484) / 700, H / 860)]; // 찾는 동안 판이 놓이는 자리
function sift() { // 고른 종류와 기간에 맞는 항목만 상에 올린다
  const from = since(S.term), T = TERM.map(([k]) => [k, since(k)]), c = S.cnt = { all: 0, year: 0, month: 0 }, by = new Map(); S.found = by;
  for (const p of items) { if (p.lead || p.g || p.bin || p.gone) { p.out = 0; continue; } if (!S.pk.has(p.kind)) { p.out = 's'; continue; } for (const id of places1(p)) by.set(id, (by.get(id) || 0) + 1); for (const [k, t] of T) if (p.t >= t) c[k]++; p.out = p.t >= from ? 0 : 't'; }
}
function heapUp(dur = 760, raw) { const was = new Set(S.seek ? [] : S.heap); change(() => { S.seek = null; raw ? take(raw) : sift(); index(); if (raw) relist(); draw(); }, { dur, e: outQ }); S.heap.forEach(p => { if (!was.has(p)) fall(p, 620); }); }
const wider = () => { const k = TERM.findIndex(t => t[0] === S.term), L = S.open ? TERM.slice(0, k).reverse().map(([id, name]) => { const t = since(id); return [id, name === '전체' ? '나머지' : name, items.reduce((n, p) => n + (p.out === 't' && p.t >= t), 0)]; }).filter(x => x[2]) : []; return L[0] || null; }; // 기간 밖에 남은 항목이 있으면 [다음 기간, 이름, 개수]
const mind = m => { S.pk.has(m.id) ? S.pk.delete(m.id) : S.pk.add(m.id); m.sv = S.pk.has(m.id) ? 5 : -3; change(() => draw(), { dur: 420, e: outQ }); }; // 정리할 것을 고르거나 뺀다
function shops() { // 고를 수 있는 저장 위치. 직접 추가한 폴더는 따로 모은다
  const known = new Set([...B.places, ...(S.more?.L || [])].map(s => s.path)), own = [...S.my, ...sources.filter(s => !s.root && !known.has(s.path) && !S.my.some(m => m.path === s.path)).map(s => ({ id: 'my', name: s.name, path: s.path, cloud: s.cloud }))], of = f => B.places.filter(s => f(s.id) && (any(s, 0) || spotAt(s.path))), more = S.more?.for === [...S.pk].join() ? S.more.L.filter(s => !spotAt(s.path)) : [];
  return [[HERE(), of(k => !['cl', 'dr', 'ob', 'an'].includes(k))], ['찾은 폴더', more], ['메모 앱', of(k => k === 'ob' || k === 'an')], ['클라우드 폴더', of(k => k === 'cl')], ['드라이브', of(k => k === 'dr')], ['다른 폴더', own]];
}
const shop = () => shops().flatMap(([, L]) => L), held1 = s => S.open && !!spotAt(s.path), chosen = () => shop().filter(s => held1(s) || S.at.has(s.path)), fresh1 = () => chosen().filter(s => !held1(s) && S.got.get(s.path)?.st !== 'done');
const preset = () => S.open || shop().forEach(s => { if (S.hand.has(s.path) || held1(s) || S.got.has(s.path)) return; any(s, 1) ? S.at.add(s.path) : S.at.delete(s.path); });
const go1 = () => { const n = fresh1().length; return btn('fread', n ? `${n}곳 불러오기` : '다음', 1, !chosen().length); };
const tally1 = s => KINDS1.map((k, i) => s.n[i] && `${KIND[k]} ${num1(s.n[i])}개`).filter(Boolean).join(', '), KINDS1 = ['photo', 'video', 'shot', 'memo', 'doc', 'voice'];
async function hunt() { // 목록에 없는 폴더에서 고른 종류의 파일을 찾는다. 다시 누르면 멈춘다
  if (S.hunt) { S.hunt = null; call('unlook').catch(() => {}); return draw(); }
  const me = S.hunt = {}, kinds = [...S.pk]; S.more = null; draw(); const r = await call('look', { kinds, tell: heard(n => { const e = me === S.hunt && $('.seek i', ui); if (e) e.textContent = `폴더 ${num1(n)}개 확인`; }) }).catch(() => []); if (me !== S.hunt) return;
  S.hunt = null; S.more = { for: kinds.join(), L: (r || []).map(s => ({ id: 'fd', ...s })) }; if (S.view !== 'first' || S.fs !== 'where') return; draw(); $('.found', ui)?.scrollIntoView({ block: 'nearest', behavior: still ? 'auto' : 'smooth' });
}
const quit1 = () => { if (S.hunt) { S.hunt = null; call('unlook').catch(() => {}); } };
function pin(b) { const k = b.dataset.at1; S.hand.add(k); S.at.has(k) ? S.at.delete(k) : S.at.add(k); b.setAttribute('aria-pressed', S.at.has(k)); $('.two .pri', ui).outerHTML = go1(); }
const OOPS = { auto: () => '시스템 설정의 개인정보 보호 및 보안에 있는 자동화에서 메모를 허용할 수 있습니다', off: () => '폴더를 찾을 수 없습니다', denied: () => (B.os === 'win' ? '이 폴더를 볼 권한이 없습니다' : '시스템 설정의 개인정보 보호 및 보안에서 허용할 수 있습니다') };
function opening(count) {
  const x = S.fs === 'where' ? exit1('fback') : S.open && S.fs === 'what' ? exit1('fend') : '', logo = x ? '' : `<h1 class="brand still1"><span><i class="mk ${icon}"></i>${WORD}</span></h1>`, calm = S.fsWas === S.fs ? ' still' : ''; S.fsWas = S.fs;
  if (S.fs === 'what') return x + logo + tub(`<p class="ask"><b>정리할 파일 종류를 고르세요</b><span>고른 종류만 찾습니다. 원본은 옮기지 않습니다</span></p>${btn('fnext', '다음', 1, !S.pk.size, 'ar')}`);
  if (S.fs === 'where') {
    const tips = [S.pk.has('memo') && 'txt, md 파일과 Evernote, Notion, Google Keep에서 내보낸 파일을 메모로 읽습니다', S.pk.has('memo') && B.places.some(s => s.path === 'app:apple-notes') && 'Apple 메모를 처음 불러오면 macOS가 허용할지 묻습니다. 잠근 메모는 읽지 않습니다', B.places.some(s => s.cloud) && '온라인 전용 파일은 내려받지 않고 이름과 날짜만 읽습니다'].filter(Boolean);
    return x + `<div class="flow list tall${calm}"><h2>찾을 곳을 고르세요</h2><p class="say">고르지 않은 곳은 열어 보지 않습니다</p><div class="scr">${shops().map(([t, L], i, A) => (L.length || i === 0 || i === A.length - 1 || i === 1 && S.more && !S.hunt ? `<section${i === 1 ? ' class="found"' : ''}><h3>${t}</h3><ul>${L.map(s => { const on = held1(s); return `<li><button data-at1="${esc(s.path)}" aria-pressed="${on || S.at.has(s.path)}"${on ? ' disabled' : ''}><span><b class="cut">${esc(s.name)}</b>${s.n ? `<i>${tally1(s)}</i>` : ''}<i class="cut${on || s.say ? '' : ' tail'}" title="${esc(s.say || s.path)}">${on ? '연결됨' : s.say ? esc(s.say) : `<bdi>${esc(s.path)}</bdi>`}</i></span><svg class="ck"><use href="#ck"/></svg></button></li>`; }).join('')}${i === 0 ? `<li><button data-do="seek" class="add seek"><span><b>${S.hunt ? '찾는 중' : `${HERE()}에서 더 찾기`}</b><i>${S.hunt ? '&nbsp;' : '파일을 열지 않고 이름만 확인합니다'}</i></span><svg class="ic"><use href="#${S.hunt ? 'x' : 's'}"/></svg></button></li>` : i === 1 && !L.length ? '<li class="none2">더 찾은 폴더가 없습니다</li>' : ''}${i === A.length - 1 ? '<li><button data-do="fadd" class="add"><b>폴더 추가</b><svg class="ic"><use href="#p"/></svg></button></li>' : ''}</ul></section>` : '')).join('')}${tips.length ? `<div class="tips">${tips.map(t => `<p>${t}</p>`).join('')}</div>` : ''}</div><div class="two">${btn('fback', '이전')}${go1()}</div></div>`;
  }
  const L = shop().filter(s => S.got.has(s.path)), busy = !!S.seek, [hx, hy, hk] = hunt1(), none = !busy && !S.cnt.all;
  return logo + (busy ? `<p class="seeking" style="left:${hx}px;top:${(hy + 640 * hk).toFixed()}px"><b>${num1(S.seek.n)}</b><span>${esc(S.seek.at)}</span></p>` : '') + `<div class="flow list${calm}">${busy ? '<h2>파일을 찾고 있습니다</h2>' : `<p class="cnt"><b>${count}</b><span>정리할 파일</span></p>`}<ul class="got">${L.map(s => { const r = S.got.get(s.path), n = S.found.get(spotAt(s.path)?.id) || 0; return `<li class="${r.st}"><div><b class="cut">${esc(s.name)}</b>${r.st === 'on' ? '<span class="run"></span><em></em>' : `<span>${r.st === 'done' ? (n ? `${num1(n)}개` : '없음') : r.st === 'no' ? '읽지 못했습니다' : ''}</span>`}</div>${r.st === 'no' ? `<p>${OOPS[r.why]?.() || OOPS.off()}</p>` : ''}</li>`; }).join('')}</ul>` + (busy ? '' : none ? '<p class="say">찾은 파일이 없습니다. 다른 곳을 골라 보세요</p>' : `<h3>먼저 정리할 기간</h3><div class="pick term" role="group" aria-label="기간">${TERM.map(([k, t]) => `<button data-term="${k}" aria-pressed="${S.term === k}"${S.cnt[k] ? '' : ' disabled'}>${t}<i>${num1(S.cnt[k])}</i></button>`).join('')}</div>`) + `<div class="two">${busy ? btn('fback', '이전') : none ? btn('fback', '저장 위치 선택', 1) : btn('fback', '이전') + btn('fgo', '정리 시작', 1, !S.n)}</div></div>`;
}
async function bring() { // 고른 곳을 하나씩 읽는다
  const L = chosen(), my = ++S.run, picks = [...S.pk].join(' '), again = picks !== S.picks, on = () => my === S.run; keepSet('picks', picks); await flush(); if (!on()) return;
  if (!S.open) for (const s of sources.filter(s => !s.root && !L.some(l => l.path === s.path))) { await call('disconnect', { id: s.id }); S.got.delete(s.path); } // 처음 실행에서 골랐다가 뺀 곳
  L.forEach(s => { if (again || S.got.get(s.path)?.st !== 'done') S.got.set(s.path, { st: !again && held1(s) ? 'done' : 'wait' }); }); setSources(await call('sources')); const raw = await pull(); if (!on()) return; S.past = []; S.seek = { n: 0, at: '' }; change(() => { S.fs = 'read'; take(raw); index(); draw(); }, { dur: 700 });
  LOAD.at(hunt1); let end; const seek = still ? null : LOAD.open(new Promise(f => { end = f; })), found = n => { S.seek.n = n; const e = $('.seeking b', ui); if (e) e.textContent = num1(n); }; await nap(still ? 0 : 480);
  for (const s of L) {
    const r = S.got.get(s.path); if (!on()) return; if (r.st !== 'wait') continue; r.st = 'on'; S.seek.at = `${s.name}에서 찾는 중`; draw(); const base = S.seek.n = S.n, at = performance.now(); let raw = null;
    try { const id = spotAt(s.path)?.id ?? await call('connect', { path: s.path, name: s.name }); setSources(await call('sources')); await call('read', { source: id, quiet: false, tell: heard(([n, all]) => { const e = on() && $('.got .on .run', ui); if (e) e.textContent = all ? `${num1(n)} / ${num1(all)}` : `${num1(n)}개 찾음`; if (on()) found(base + (all || n)); }) }); raw = await pull(); } catch (e) { if (!on()) return; r.st = 'no'; r.why = e; }
    if (!on()) return; if (raw) r.st = 'done'; await nap(Math.max(0, (still ? 0 : 420) - performance.now() + at)); if (!on()) return; if (raw) { take(raw); index(); relist(); S.seek.n = S.n; heapIn(); } draw();
  }
  for (const t0 = performance.now(); !still && on() && performance.now() - t0 < 1600 && !heapIn();) await nap(30);
  end?.(); await seek; if (!on()) return; const [x, y0, y1] = S.pit.read; LOAD.sink(x, mix(y0, y1, .5)); heapUp(); S.picks = picks; S.checked = Date.now();
}
Object.assign(act, {
  fnext() { if (!S.pk.size) return; preset(); change(() => { S.fs = 'where'; draw(); }, { dur: 640 }); }, fread() { quit1(); bring(); }, seek() { hunt(); },
  fback() { S.run++; S.seek = null; if (LOAD.on) LOAD.sink(S.pit.read[0], H * .6); quit1(); if (S.fs === 'read') call('stop').catch(() => {}); S.got.forEach((r, k) => { if (r.st !== 'done') S.got.delete(k); }); change(() => { S.fs = S.fs === 'read' ? 'where' : 'what'; draw(); }, { dur: 640 }); },
  async fadd() { const r = await call('pick', { title: '폴더 선택' }); if (!r || S.view !== 'first') return; if (!shop().some(s => s.path === r.path)) S.my.push(r); S.at.add(r.path); S.hand.add(r.path); draw(); const e = $('.scr', ui); if (e) e.scrollTop = e.scrollHeight; }, term(k) { if (k === S.term) return; S.term = k; keepSet('term', k); heapUp(620); },
  fgo() { S.open = true; keepSet('open', 1); sort(); }, fend() { quit1(); S.pk = new Set(S.picks.split(' ')); change(() => { sift(); home(); }, { dur: 720 }); },
  fmore() { hush(); S.past = []; S.got.clear(); S.at.clear(); S.hand.clear(); S.my = []; S.more = null; change(() => { S.view = 'first'; S.fs = 'what'; S.scroll = 0; S.sv = 0; S.hov = S.hovp = null; draw(); }, { dur: 720 }); },
  fwide() { const w = wider(); if (!w) return; S.term = w[0]; keepSet('term', S.term); S.past = []; heapUp(); },
});

/* ---------- 새 파일과 사라진 파일 ---------- */
let checking = false, renewT = 0; const calm = () => S.view === 'all' && !$('.sheet', stage) && !$('.toast', stage) && !dn && !touched.size;
async function check() { // 앱을 켤 때와 다시 볼 때 저장 위치를 다시 읽는다
  if (checking || !S.open || S.view === 'first') return; checking = true; S.checked = Date.now(); let n = 0; const was = JSON.stringify(sources); for (const s of [...sources]) { if (S.view === 'first') break; if (s.online) await call('read', { source: s.id, quiet: true, tell: heard(() => {}) }).then(r => { n += r.fresh + r.gone; }).catch(() => {}); }
  const L = await call('sources').catch(() => null); if (L && JSON.stringify(L) !== was) { setSources(L); n++; } checking = false; if (n) { S.wait = true; renew(); }
}
async function renew() { // 첫 화면에서 아무것도 하지 않을 때 새로 찾은 것을 더한다
  clearTimeout(renewT); if (!S.wait || S.view !== 'all') return; const again = () => { renewT = setTimeout(renew, 2500); }; if (!calm()) return again(); const v = S.ver, raw = await pull(); if (!calm() || S.ver !== v) return again(); S.wait = false; S.past = []; heapUp(760, raw);
}
