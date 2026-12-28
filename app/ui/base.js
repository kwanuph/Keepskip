/* ---------- 바탕 ---------- */
const $ = (q, e = document) => e.querySelector(q), $$ = (q, e = document) => [...e.querySelectorAll(q)];
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t, soft = (a, b, v) => { const t = clamp((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const io = t => (t < .5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2), outQ = t => 1 - (1 - t) ** 4, rng = s => () => (s = (s * 16807) % 2147483647) / 2147483647, esc = s => String(s).replace(/[&<>"]/g, c => '&#' + c.charCodeAt(0) + ';');
// 시각은 찍은 곳의 시계가 가리킨 값이라, 모두 UTC로 읽는다
const DAY = 864e5, Dt = t => new Date(t), dkey = t => Math.floor(t / DAY), full = t => `${Dt(t).getUTCFullYear()}년 ${Dt(t).getUTCMonth() + 1}월 ${Dt(t).getUTCDate()}일`, md = t => `${Dt(t).getUTCMonth() + 1}월 ${Dt(t).getUTCDate()}일`;
const clock = t => { const h = Dt(t).getUTCHours(); return `${h < 12 ? '오전' : '오후'} ${h % 12 || 12}:${String(Dt(t).getUTCMinutes()).padStart(2, '0')}`; }, mmss = v => `${Math.floor(v / 60)}:${String(Math.floor(v % 60)).padStart(2, '0')}`;
const num1 = n => n.toLocaleString('ko-KR'), bytes = n => (n < 1e6 ? `${Math.max(1, Math.round(n / 1024))} KB` : n < 1e9 ? `${(n / 1048576).toFixed(1)} MB` : `${(n / 1073741824).toFixed(1)} GB`);
const nap = ms => new Promise(f => setTimeout(f, ms)), nowLocal = () => Date.now() - new Date().getTimezoneOffset() * 6e4;

const { invoke, Channel } = window.__TAURI__.core, call = (name, args) => invoke(name, args), KS = navigator.userAgent.includes('Windows') ? 'http://ks.localhost' : 'ks://localhost';
const heard = fn => { const c = new Channel(); c.onmessage = fn; return c; }; // 도중에 알려 주는 개수를 받는다

/* ---------- Windows의 창 단추 ---------- */
const WIN = navigator.userAgent.includes('Windows'); document.documentElement.classList.toggle('win', WIN);
if (WIN) {
  const row = $('.wins'), max = $('[data-win=max]', row), big = on => { max.setAttribute('aria-label', on ? '이전 크기로 복원' : '최대화'); $('use', max).setAttribute('href', on ? '#w2' : '#w1'); document.documentElement.classList.toggle('big', on); };
  // 최대화 단추에는 Windows가 창 배치를 띄우도록 보이지 않는 창을 덮어 두었다. 마우스가 닿고 눌린 것은 그 창이 알려 준다
  const told = k => (k === 'big' || k === 'small' ? big(k === 'big') : (max.classList.toggle('over', k !== 'out'), max.classList.toggle('down', k === 'down'))), r = max.getBoundingClientRect(); call('cover', { at: [innerWidth - r.right, r.width, r.height], tell: heard(told) }).then(big).catch(console.error);
  row.addEventListener('mousedown', e => e.preventDefault()); // 누르고 있던 자리의 초점을 그대로 둔다
  row.addEventListener('click', e => { const b = e.target.closest('[data-win]'); if (b) call('chrome', { act: b.dataset.win }).catch(console.error); });
  // 윗줄의 빈 곳으로 창을 옮긴다. CSS의 app-region은 화면이 바뀔 때 WebView2와 앱이 서로 기다리다 멈추게 해서 쓰지 않는다. 크게 연 사진의 윗부분은 얇게만 쓴다
  const bar = e => e.clientY < ($('.stage[data-view=one]', document) && e.clientX > 200 && e.clientX < innerWidth - 200 ? 34 : 72) && !e.target.closest?.('button, input, .card, .flow, .toast, .find label, .sheet > *'), ask = act => call('chrome', { act }).catch(console.error); let held = null;
  addEventListener('pointerdown', e => { held = null; if (e.pointerType !== 'mouse' || e.button || !bar(e)) return; e.stopPropagation(); held = [e.screenX, e.screenY]; }, true);
  addEventListener('pointermove', e => { if (held && e.buttons & 1 && Math.hypot(e.screenX - held[0], e.screenY - held[1]) > 3) { held = null; ask('drag'); } }, true);
  addEventListener('pointerup', () => { held = null; }, true); addEventListener('dblclick', e => { if (bar(e)) ask('max'); }, true); addEventListener('contextmenu', e => { if (bar(e)) ask('menu'); }, true);
  const near = () => document.documentElement.classList.toggle('away', !document.hasFocus()); addEventListener('focus', near); addEventListener('blur', near); near();
}

/* ---------- 자료 ---------- */
// items: 모든 항목. 연사는 대표(shots의 첫 장)만 세고 나머지는 lead로 대표를 가리킨다
// 한 항목을 여러 폴더에 담으면 refs에 폴더마다 짝을 둔다. 짝은 ref로 원래 항목을 가리킨다
const items = [], byItem = new Map(), groups = [], byId = {}, sources = [], srcs = [], B = { places: [], root: '', os: 'win' };
const S = { view: 'all', g: null, p: null, q: [], list: [], i: 0, back: 'all', src: null, word: '', hov: null, hovp: null, seq: 0, ver: 0, listV: 0, scroll: 0, max: 0, sv: 0, yx: 0, mx: 0, my: 0, px: -1e4, py: -1e4, pull: null, drop: null, info: false, dox: 0, cardH: 0, mode: 'one', kd: 0, cur: null, wall: [], wallV: 0, sel: new Set(), off: new Set(), wy: 0, wmax: 0, burst: null, sh: new Set(), n: 0, nb: 0, sink: null, heap: [], past: [], pk: new Set(['photo']), term: 'all' };
const KIND = { photo: '사진', video: '동영상', shot: '스크린샷', doc: '문서', voice: '녹음', memo: '메모' }, DOCS = { pdf: 'PDF', hwp: '한글 문서', hwpx: '한글 문서', xls: '표', xlsx: '표', csv: '표', numbers: '표', ppt: '발표 자료', pptx: '발표 자료', key: '발표 자료' };
const SORTS = [['사진', 'photo video'], ['스크린샷', 'shot'], ['문서', 'doc'], ['메모', 'memo'], ['녹음', 'voice']].map(([name, k]) => ({ name, has: new Set(k.split(' ')) }));
const pic = p => p.kind === 'photo' || p.kind === 'video' || p.kind === 'shot', doc = p => !pic(p), drawn1 = p => p.bad || p.kind === 'memo' || p.kind === 'voice' || p.kind === 'doc' && p.ext !== 'pdf'; // drawn1: 앱이 직접 그리는 항목
const homes = p => { const b = p.ref || p; return b.g ? [b.g, ...(b.refs || []).map(q => q.g)] : []; }, alive = p => !p.bin && !p.gone && !p.lead && !(p.out && !p.g), spots = p => p.sp;

function shape(p) { // 가로세로 비율. 아직 모르는 사진은 작은 그림을 받은 뒤에 맞춘다
  if (drawn1(p)) { p.box = PAGES.size(p); p.asp = p.box[0] / p.box[1]; } else p.asp = p.w && p.h ? clamp(p.w / p.h, .42, 2.8) : p.kind === 'doc' ? .707 : p.kind === 'video' ? 16 / 9 : 4 / 3;
}
function fill(p, o) { Object.assign(p, { t: o.t, edit: o.e || 0, long: !!o.l, more: null, exact: o.x, w: o.w, h: o.h, geo: o.g || null, secs: o.sec || 0, body: o.b || '', lost: !!o.lost, mates: o.m || 0, sp: o.sp, name: o.sp[0].n || (o.b || '').split('\n')[0].slice(0, 40) || KIND[p.kind], bin: o.bin || 0, skip: o.later || 0, g: null, seq: 0, refs: null, lead: null, from: null, shots: null, gone: false, out: 0, toV: -1 }); p.ext = p.kind !== 'memo' && p.name.includes('.') ? p.name.split('.').pop().toLowerCase() : ''; p.app = p.kind === 'memo' && p.sp[0].a || ''; p.label = p.kind === 'doc' ? DOCS[p.ext] || '문서' : o.r ? '화면 녹화' : p.app ? p.app.replace(/ ?메모$/, '') + ' 메모' : KIND[p.kind]; p.dir = dirName1(p.sp[0].d.replace(/\.enex$/i, '')); return p; }
function make(o) { const r = rng(o.id * 7919 + 17); r(); r(); const p = fill({ id: o.id, kind: o.k, bytes: o.z, lay: -1, cur: null, tw: null, rnd: [r(), r(), r(), r(), r(), r()] }, o); shape(p); return p; }
const pair = (p, id, seq, cur) => { const r = rng(p.id * 131 + id % 9973 * 17 + 3); r(); return Object.assign(Object.create(p), { ref: p, g: id, seq, rnd: Array.from({ length: 6 }, r), cur: cur || null, tw: null, li: null, oi: null, bx: null, mk: null, tg: 0 }); }; // 사본이 아니라 같은 항목을 가리키는 짝
// 원래 폴더의 이름. 카메라나 프로그램이 붙인 이름은 뜻이 없으니 쓰지 않는다
const PLAIN = /^(dcim|camera( roll)?|\d{3}[a-z_]+|[\d._ -]+|screenshots?|스크린샷|사진|pictures|photos|images?|downloads?|다운로드|documents?|문서|메모|notes?|files?|kakaotalk.*|카카오톡.*|whatsapp.*|새 폴더.*|new folder.*|untitled.*|제목 없음.*|backup|백업|temp|tmp|keep|takeout|captures|screen recordings|화면 녹화)$/i;
const dirName1 = d => { const l = d.split(/[\\/]/).filter(Boolean).reverse().find(x => !PLAIN.test(x)); return l || ''; };

function take(list) { // 기록을 화면의 항목으로 바꾼다. 이미 있던 항목은 그림과 자리를 그대로 쓴다
  const old = new Map(byItem); items.length = 0; byItem.clear(); let top = S.seq;
  for (const o of list) { let p = old.get(o.id); if (p && p.bytes === o.z && p.kind === o.k) { fill(p, o); shape(p); } else p = make(o); old.delete(o.id); items.push(p); byItem.set(p.id, p); top = Math.max(top, p.bin, p.skip); }
  list.forEach((o, i) => {
    const p = items[i]; for (const [k, [id, seq]] of (o.fo || []).filter(f => byId[f[0]]).entries()) { top = Math.max(top, seq); if (k) (p.refs ??= []).push(pair(p, id, seq)); else { p.g = id; p.seq = seq; } }
    const l = o.lead && byItem.get(o.lead); if (l) { if (p.bin) p.from = l; else { p.lead = l; (l.shots ??= [l]).push(p); } } // 지울 항목에 있는 장면은 되돌릴 때 연사로 돌아간다
  });
  for (const p of items) if (p.shots) p.shots.sort((a, b) => (b === p) - (a === p) || a.t - b.t || a.id - b.id);
  old.forEach(p => { p.gone = true; }); S.seq = top; sift(); return old.size;
}

/* ---------- 정리한 것 적기 ---------- */
const touched = new Set(), saved = new Set(), sets = {}; let saveT = 0, saving = Promise.resolve();
const later1 = () => { clearTimeout(saveT); saveT = setTimeout(flush, 80); }, keepSet = (k, v) => { sets[k] = String(v); later1(); };
function flush() {
  clearTimeout(saveT); const L = [...touched].filter(p => !p.gone && byItem.get(p.id) === p), add = groups.filter(g => !saved.has(g.id)), drop = [...saved].filter(id => !byId[id]), set = { ...sets }; touched.clear(); for (const k in sets) delete sets[k];
  if (!L.length && !add.length && !drop.length && !Object.keys(set).length) return saving;
  add.forEach(g => saved.add(g.id)); drop.forEach(id => saved.delete(id));
  const change = { add: add.map(g => [g.id, g.name]), drop, set, items: L.map(p => ({ id: p.id, bin: p.bin, later: p.skip, lead: (p.lead || p.from)?.id ?? null, fo: p.g ? [[p.g, p.seq], ...(p.refs || []).map(q => [q.g, q.seq])] : [] })) };
  return saving = saving.then(() => call('save', { change })).catch(e => { console.error('기록하지 못했습니다', e); toast('정리한 내용을 기록하지 못했습니다', true); });
}
const KEPT = ['g', 'seq', 'refs', 'bin', 'skip', 'lead', 'from', 'shots'];
function snap(L) { // 바뀔 항목의 상태를 적어 두었다가 되돌린다
  const was = L.map(p => [p, KEPT.map(k => (Array.isArray(p[k]) ? [...p[k]] : p[k]))]), mark = () => { was.forEach(([p]) => touched.add(p)); later1(); }; mark();
  return () => { was.forEach(([p, v]) => KEPT.forEach((k, i) => { p[k] = v[i]; })); mark(); };
}
