/* ---------- Languages ---------- */
// tr(text, 1) picks the first form when a word has two: Photo|Photos, About|Info, Put back|Undo
// PRE: settings that arrive before the page. After restoring a backup the page reloads and reads them from sessionStorage.
// The UI is written in English, and lang/ holds the translations keyed by the same text. 'one|many' is chosen by the number.
// 'Back##step' is the same word with its own translation, and 'Desktop##mac' is what a Mac calls it
const PRE = JSON.parse(sessionStorage.getItem('set') || 'null') || window.KEEP_SET || {}, WISH = window.KEEP_LANGS?.length ? window.KEEP_LANGS : navigator.languages || [navigator.language], LANGS = { ko: '한국어', en: 'English', ja: '日本語', 'zh-Hans': '简体中文', 'zh-Hant': '繁體中文', es: 'Español', fr: 'Français', de: 'Deutsch' };
let LANG = 'en', LOC = 'en-US', DICT = null, trash1 = null, tongue = LANGS[PRE.lang] ? PRE.lang : 'auto', hours = PRE.hours || 'auto';
const lives = [], live = fn => { const o = fn(); lives.push(() => Object.assign(o, fn())); return o; }; // Rebuilt when the language changes
const lone = a => { let n = a.find(x => /^(<b>)?[\d.,\s]+(<\/b>)?$/.test(x)); return n != null && (n = +String(n).replace(/\D/g, ''), LANG === 'fr' ? n < 2 : n === 1); };
function tr(k, ...a) { let t = (DICT && (!WIN && DICT[k + '##mac'] || DICT[k])) ?? k.replace(/##.*/, ''); if (trash1) t = t.replaceAll(...trash1); if (t.includes('|')) t = t.split('|')[lone(a) ? 0 : 1]; return a.length ? t.replace(/\{(\d)\}/g, (_, i) => a[i]) : t; }
function native() { // The system language (WISH lists the preferred ones). English if we don't have it.
  for (const l of WISH) { const [a] = l.split('-'); if (a === 'zh') return /hant|tw|hk|mo/i.test(l) ? 'zh-Hant' : 'zh-Hans'; if (LANGS[a]) return a; } return 'en';
}
let said = 0;
async function speak() { // Loads a translation and renames everything already on screen. Gives up if another language is chosen meanwhile.
  const my = ++said;  const l = tongue === 'auto' ? native() : tongue; let d = null; if (l !== 'en') { try { d = await (await fetch(`lang/${l}.json`)).json(); } catch (e) { console.error('Could not load the translation', l, e); if (l === LANG) return true; } }
  if (my !== said) return false;
  trash1 = !WIN && { en: ['Recycle Bin', 'Trash'], 'zh-Hans': ['回收站', '废纸篓'], 'zh-Hant': ['資源回收筒', '垃圾桶'] }[l] || null; // A Mac calls it the Trash
  LANG = l; DICT = d; LOC = WISH.find(x => x.split('-')[0] === l) || { ko: 'ko-KR', en: 'en-US', 'zh-Hans': 'zh-CN', 'zh-Hant': 'zh-TW' }[l] || l; FM.clear(); document.documentElement.lang = l; lives.forEach(f => f()); if (!WIN) call('words', { lang: l }).catch(() => {}); return true;
}

/* ---------- Dates and numbers ---------- */
// Times are what the clock showed where the photo was taken, so everything is read as UTC
const FM = new Map(), fm = (k, o) => { let f = FM.get(k); if (!f) FM.set(k, f = new Intl.DateTimeFormat(LOC, { timeZone: 'UTC', ...o })); return f; };
const YMD = { year: 'numeric', month: 'long', day: 'numeric' }, MD = { month: 'long', day: 'numeric' }, part = t => { const d = new Date(t); return [d.getUTCFullYear(), d.getUTCMonth() + 1, d.getUTCDate()]; };
const full = t => fm('ymd', YMD).format(t), md = t => fm('md', MD).format(t), ym = t => cap0(fm('ym', { year: 'numeric', month: 'long' }).format(t)), mon = t => cap0(fm('m', { month: 'long' }).format(t));
const AND = (z = '、') => (LANG === 'ja' ? '、' : LANG[0] === 'z' ? z : ', '), headCap = s => s[0].toUpperCase() + s.slice(1), cap0 = s => (LANG === 'es' || LANG === 'fr' ? headCap(s) : s); // The separator between names, and the first letter of a date used as a title
const day1 = (t, less) => { const n = less && !/^(ko|ja|zh)/.test(LANG) ? 'short' : 'long', o = { month: n, day: 'numeric', weekday: n }; return cap0((part(t)[0] === new Date().getFullYear() ? fm('mdw' + n, o) : fm('ymdw' + n, { year: 'numeric', ...o })).format(t)); }; // less: abbreviated, for narrow windows
const clock = t => fm('hm' + hours, { hour: 'numeric', minute: '2-digit', ...(hours === '12' ? { hour12: true } : hours === '24' ? { hourCycle: 'h23' } : {}) }).format(t), at2 = t => `${full(t)} ${clock(t)}`;
function range1(a, b, year, less) { // The first and last of several days. year: include the year. less: a short month. Also used in folder names, so no slashes or special spaces.
  if (less && !/^(ko|ja|zh)/.test(LANG)) { const s = fm('mds', { month: 'short', day: 'numeric' }).formatRange(a, b).replace(/[\u2009\u202f]/g, ' '); return s.replace(/(\d\.?) – (?=\d)/, '$1–'); }
  const [y, m, d] = part(a), [Y, M, D] = part(b), one = y === Y && m === M; if (one && d === D) return year ? full(a) : md(a); year ||= y !== Y;
  const [u, v, w] = LANG === 'ko' ? ['년 ', '월 ', '일'] : 'jz'.includes(LANG[0]) ? '年月日' : []; if (u) return `${year ? y + u : ''}${m}${v}${d}${one ? `–${D}${w}` : `${w}–${y !== Y ? Y + u : ''}${M}${v}${D}${w}`}`;
  const s = (year ? fm('ymd', YMD) : fm('md', MD)).formatRange(a, b).replace(/[\u2009\u202f]/g, ' '); return one ? s.replace(' – ', '–') : s;
}
const num1 = n => n.toLocaleString(LOC), dec1 = n => n.toLocaleString(LOC, { minimumFractionDigits: 1, maximumFractionDigits: 1 }), bytes = n => (n < 1e6 ? `${num1(Math.max(1, Math.round(n / 1024)))} KB` : n < 1e9 ? `${dec1(n / 1048576)} MB` : `${dec1(n / 1073741824)} GB`);

