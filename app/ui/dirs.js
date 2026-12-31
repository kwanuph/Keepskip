/* ---------- Where files are, and which folders to sort ---------- */
// S.only lists the folders to sort as 'source|path'. Empty means everywhere.
// A folder covers everything inside it, including folders added later. 'path/.' covers only the files directly in it.
S.only = [];
const dirAt = s => `${s.s}|${s.d.replace(/\\/g, '/')}`, own1 = k => (k.endsWith('|') ? k : k + '/') + '.', up1 = k => { const i = k.lastIndexOf('/'), b = k.indexOf('|'); return i > b ? k.slice(0, i) : k.length > b + 1 ? k.slice(0, b + 1) : null; };
let reach = { on: null }; function within(s) { // Whether a file's folder is one of the chosen ones
  if (reach.on !== S.only) reach = { on: S.only, set: new Set(S.only), has: new Map() }; const k = dirAt(s); let v = reach.has.get(k); if (v == null) { v = reach.set.has(own1(k)); for (let q = k; !v && q != null; q = up1(q)) v = reach.set.has(q); reach.has.set(k, v); } return v;
}
const bare2 = k => (k.endsWith('/.') ? k.slice(0, -2) : k.endsWith('|.') ? k.slice(0, -1) : k), only0 = () => S.only.filter(k => byS.has(parseInt(k))), narrowed = () => only0().length > 0; // Folders of a source that was removed no longer count
const legs = s => [srcName(s.s), ...s.d.split(/[\\/]/)].filter(Boolean), short1 = t => (t.length > 18 ? t.slice(0, 17) + '…' : t);
function scope1() { // What the button says: the chosen folder's name, or how many are chosen
  const L = only0(); if (!L.length) return tr('Folders to sort'); if (L.length > 1) return tr('{0} folder|{0} folders', L.length); const [id, d] = [parseInt(L[0]), bare2(L[0]).slice(L[0].indexOf('|') + 1)]; return short1(d ? d.split('/').at(-1) : srcName(id));
}
const dirsBtn = () => `<button class="btn dirs" data-do="dirs" aria-label="${esc(`${tr('Folders to sort')}${narrowed() ? `, ${scope1()}` : ''}`)}" data-tip="${narrowed() ? tr('Folders to sort') : ''}">${ic('dir')}<span>${esc(scope1())}</span></button>`;
function path1(p) { // The folder a file is in. Opens it when pressed.
  if (p.lost) return `<span class="pa">${tr('Original missing')}</span>`; const s = spot1(p) || p.sp[0], L = legs(s), z = L.length > 1 ? L.pop() : '', more = p.sp.length - 1, t = `${ic('dir')}<span class="cut">${esc(L.join(' › '))}</span>${z ? `<span class="cut z">${esc(`› ${z}`)}</span>` : ''}${more ? `<i>+${num1(more)}</i>` : ''}`;
  return filed(s) ? `<button class="pa" data-do="where" aria-label="${tr('Open file location')}: ${esc(whole(s))}" data-tip="${tr('Open file location')}" data-key="${esc(cap('where'))}">${t}</button>` : `<span class="pa" title="${esc(whole(s))}">${t}</span>`;
}
const path2 = L => (L.length && !L[0].lost && L.every(p => dirAt(p.sp[0]) === dirAt(L[0].sp[0])) ? esc(legs(L[0].sp[0]).join(' › ')) : S.src ? esc(srcName(S.src)) : tr('Files to sort')); // When everything selected is in one folder, say which

function choose1(L) { // Sorts only these folders
  S.only = L; keepSet('only', JSON.stringify(L)); if (S.view === 'first' && S.fs === 'what') change(() => { sift(); index(); draw(); }, { dur: 420 }); else heapUp(620);
}
const LEFT1 = live(() => [['app', tr('Program folders')], ['code', tr('Development projects')], ['parts', tr('Textures, icons and fonts used by other files')], ['page', tr('Saved web pages')]]);
act.dirs = async () => {
  hush(); const from = since(S.term), nodes = new Map(), roots = [], sort1 = new Intl.Collator(LOC, { numeric: true }).compare, some = narrowed(), L = [];
  const node = k => { let n = nodes.get(k); if (n) return n; const u = up1(k); n = { k, kids: [], n: 0, own: 0, has: false, on: false, name: u == null ? srcName(parseInt(k)) : k.slice(Math.max(k.lastIndexOf('/'), k.indexOf('|')) + 1) }; nodes.set(k, n); (u == null ? roots : node(u).kids).push(n); return n; };
  for (const p of items) { if (p.lead || p.g || p.left || p.bin || p.gone) continue; const at = [...new Set(p.sp.map(dirAt))].map(node), show = S.pk.has(p.kind) && p.t >= from, up = new Set(); at.forEach(n => { n.has = true; if (show) { n.own++; for (let k = n.k; k != null; k = up1(k)) up.add(k); } }); up.forEach(k => nodes.get(k).n++); if (show) L.push(at); }
  for (const k of only0()) { const n = node(bare2(k)); if (!n.n) n.pin = n.has = true; } // A chosen folder stays listed even when nothing in it needs sorting
  for (const n of nodes.values()) { n.kids.sort((a, b) => sort1(a.name, b.name)); const i = n.k.indexOf('|'); n.on = n.has && (!some || within({ s: parseInt(n.k), d: n.k.slice(i + 1) })); } roots.sort((a, b) => b.n - a.n);
  const seen1 = n => n.n > 0 || n.pin || n.kids.some(k => k.pin), all = (n, f) => { f(n); n.kids.forEach(k => all(k, f)); };
  const state = n => { let on = 0, no = 0, on2 = 0, no2 = 0; all(n, m => { if (!m.has) return; m.on ? on2++ : no2++; if (m.own || m.pin) m.on ? on++ : no++; }); return on + no ? (no ? (on ? 'mixed' : 'false') : 'true') : on2 && !no2 ? 'true' : 'false'; }; // Folders with nothing to show follow the ones that are visible
  const open = new Set(roots.length < 4 ? roots.map(n => n.k) : []); if (some) for (const n of nodes.values()) if (state(n) === 'mixed') open.add(n.k);
  const pack1 = () => { const out = [], go = n => { const s = state(n); if (s === 'true') return out.push(n.k); if (n.has && n.on) out.push(own1(n.k)); n.kids.forEach(go); }; roots.forEach(go); return roots.every(n => state(n) === 'true') ? [] : out; };
  const line = (n, d) => { let m = n, name = n.name; while (d && !m.own && !m.pin) { const v = m.kids.filter(seen1); if (v.length !== 1) break; m = v[0]; name += ` › ${m.name}`; } const kids = m.kids.filter(seen1), on = open.has(m.k); /* A folder that only holds another folder shares its row */ return `<li style="--in:${Math.min(d, 6)}">${kids.length ? `<button class="tw" data-fold="${esc(m.k)}" aria-expanded="${on}" aria-label="${tr('Folders inside {0}', esc(m.name))}">${ic('d')}</button>` : '<span class="tw"></span>'}<button data-dir="${esc(m.k)}" role="checkbox" aria-checked="${state(m)}"><b class="cut" title="${esc(name)}">${esc(name)}</b><i>${num1(m.n)}</i><svg class="ck"><use href="#ck"/></svg></button></li>${on ? kids.map(k => line(k, d + 1)).join('') : ''}`; };
  const aside = await call('aside').catch(() => []); if ($('.sheet', stage)) return; const e = sheet('dirs1', tr('Folders to sort'), `<ul class="tree"></ul><div class="two"><button class="btn" data-add>${tr('Add location')}</button><button class="btn pri" data-ok></button></div>`), tree = $('.tree', e); let more = false;
  const left = () => (!aside.length ? '' : `<li class="aside1"><button data-left aria-expanded="${more}"><b>${tr('Folders left out')}</b><i>${num1(aside.length)}</i>${ic('d')}</button>${more ? `<div><p>${tr('Programs and projects need the files in these folders, so they aren’t listed and can’t be deleted here.')}</p>${LEFT1.map(([w, t]) => { const M = aside.filter(a => a[2] === w); return M.length ? `<h3>${t}<i>${num1(M.length)}</i></h3>${M.slice(0, 60).map(([s, d]) => `<p class="cut" title="${esc(legs({ s, d }).join(` ${SEP()} `))}"><bdi>${esc(legs({ s, d }).join(' › '))}</bdi></p>`).join('')}${M.length > 60 ? `<p>${tr('and {0} more', num1(M.length - 60))}</p>` : ''}` : ''; }).join('')}</div>` : ''}</li>`);
  const show = () => {
    const at = tree.scrollTop, had = document.activeElement?.dataset, key1 = had?.dir != null ? ['dir', had.dir] : had?.fold != null ? ['fold', had.fold] : null; tree.innerHTML = `${roots.length > 1 ? `<li class="all1"><button data-every role="checkbox" aria-checked="${roots.every(n => state(n) === 'true') ? 'true' : roots.some(n => state(n) !== 'false') ? 'mixed' : 'false'}"><b>${tr('All##places')}</b><i>${num1(L.length)}</i><svg class="ck"><use href="#ck"/></svg></button></li>` : ''}${roots.filter(seen1).map(n => line(n, 0)).join('')}${left()}`; tree.scrollTop = at; if (key1) $(`[data-${key1[0]}="${CSS.escape(key1[1])}"]`, tree)?.focus({ preventScroll: true });
    const n = L.reduce((a, at) => a + at.some(m => m.on), 0), b = $('[data-ok]', e); b.textContent = n ? tr('Sort {0} file|Sort {0} files', num1(n)) : tr('No files selected'); b.disabled = !n && !pack1().length;
  }; show();
  e.addEventListener('click', x => {
    const b = x.target.closest('button'), d = b?.dataset; if (!d) return; if (d.fold != null) { open.has(d.fold) ? open.delete(d.fold) : open.add(d.fold); show(); } else if (d.dir != null) { const n = nodes.get(d.dir), v = state(n) !== 'true'; all(n, m => { m.on = v && m.has; }); show(); } else if (d.every != null) { const v = !roots.every(n => state(n) === 'true'); roots.forEach(n => all(n, m => { m.on = v && m.has; })); show(); }
    else if (d.left != null) { more = !more; show(); if (more) $('.aside1', tree).scrollIntoView({ block: 'start', behavior: still ? 'auto' : 'smooth' }); } else if (d.add != null) { e.remove(); act.fmore(); } else if (d.ok != null) { const o = pack1(); e.remove(); if (o.join('\n') !== only0().join('\n')) choose1(o); }
  });
};
