/* ---------- Small menu ---------- */
const FINDER = () => (WIN ? tr('Open in File Explorer') : tr('Open in Finder')), MENU = '.menu:not(.shut1)', noMenu = () => { const m = $(MENU, stage); if (!m) return; if (!PH || still || !m.animate) return m.remove(); m.classList.add('shut1'); m.inert = true; (runny(m) /* It closes once the ink has run through the line that was chosen */ ? m.animate({ opacity: [1, 1, 0], scale: [1, 1, .9], offset: [0, .5, 1] }, { duration: 460, easing: 'ease-in-out', fill: 'forwards' }) : m.animate({ opacity: 0, scale: .82 }, { duration: 170, easing: 'cubic-bezier(.4, 0, .7, .4)', fill: 'forwards' })).finished.catch(() => {}).then(() => m.remove()); };
function menu(L, at) { // L: [text, what it does, icon, red]. at: the pointer's position, or the button to open under
  noMenu(); L = L.filter(Boolean); if (!L.length) return; hush(); untip(); const e = document.createElement('div'), from = at.matches ? at : null; e.className = 'menu'; e.setAttribute('role', 'menu'); e.innerHTML = L.map(([t, , i, red], n) => `<button role="menuitem" data-n="${n}"${red ? ' class="red"' : ''}>${ic(i)}<span>${esc(t)}</span></button>`).join(''); stage.append(e);
  const o = stage.getBoundingClientRect(), r = from?.getBoundingClientRect(), w = e.offsetWidth, h = e.offsetHeight, gap = at.gap || 0, x = r ? r.right - o.left - w : at.x - (gap && w / 2), y = r ? r.bottom - o.top + 8 : at.y + gap; /* gap: room for the finger */ e.style.left = clamp(x, 10, W - w - 10) + 'px'; e.style.top = (y + h > H - 10 ? Math.max(10, (r ? r.top - o.top - 8 : at.y - gap) - h) : y) + 'px';
  if (PH) { const q = e.getBoundingClientRect(), px = r ? r.right - 40 : at.x + o.left, py = r ? (r.top + r.bottom) / 2 : at.y + o.top; e.style.transformOrigin = `${clamp(px - q.left, 0, w)}px ${clamp(py - q.top, 0, h)}px`; }
  e.addEventListener('click', x => { x.stopPropagation(); const b = x.target.closest('button'); if (!b) return PH ? noMenu() : 0; noMenu(); L[+b.dataset.n][1](); }); if (x0()) $('button', e).focus();
}
function menuKey(e) { // While a menu is open, keys only work inside it
  const m = $(MENU, stage), L = m && $$('button', m); if (!m) return false; if (['Enter', ' '].includes(e.key) && m.contains(document.activeElement)) return true; e.preventDefault(); const i = L.indexOf(document.activeElement); if (e.key === 'Escape' || e.key === 'Tab') noMenu(); else if (e.key === 'ArrowDown') L[(i + 1) % L.length].focus(); else if (e.key === 'ArrowUp') L[(i < 1 ? L.length : i) - 1].focus(); return true;
}
addEventListener('pointerdown', e => { if (!e.target.closest?.('.menu')) noMenu(); }, true); addEventListener('blur', noMenu); addEventListener('wheel', noMenu, { passive: true });
const folderMenu = g => [S.view !== 'group' && S.view !== 'sort' && g.n && [tr('Open'), () => open(g), 'ex'], g.path && !IOS && [FINDER(), () => act.places(g), 'dir'], [tr('Rename'), () => act.rename(g), 'pen'], groups.length > 1 && [tr('Merge with another folder'), () => act.merge(g), 'mrg'], [ours(g) ? tr('Delete folder') : tr('Remove from list'), () => act.unfolder(g), ours(g) ? 't' : 'x', 1]];
function fileMenu(q) { // What can be done with one file, depending on the screen
  const p = q.ref || q, v = S.view, s = spot1(p), bin = !!p.bin, sorting = v === 'sort'; return [peer1(p) && [tr('Enlarge'), () => enlarge(q), 'ex'], s && [tr('Open file location'), () => act.where(s.f), 'dir'], !IOS && !p.lost && !p.sp[0].c && p.kind !== 'memo' && [tr('Open in another app'), () => openIn(p), 'r'],
    (v === 'all' || v === 'src') && !p.g && [tr('Sort from this file'), () => sort(null, p), 'ar'], spread() && v !== 'one' && [tr('Select'), () => picks(q), 'ck'], bin && [tr('Put back|Undo', 1), () => act.unbin([p]), 'u'], p.left > 0 && !bin && [tr('Move back to files to sort'), () => act.unleave([p]), 'u'],
    !sorting && !bin && [p.g ? tr('Change folder') : tr('Add to folder'), () => act.folders([p]), 'g'], v === 'group' && [tr('Remove from folder'), () => act.takeout([q]), 'x'], !sorting && !bin && [tr('Delete'), () => toss([p]), 't', 1]];
}
function menuAt(q) { // The menu of a folder or a file, and whether there was one
  const m = markAt(q.x, q.y), p = m ? null : pickAt(q.x, q.y); if (m ? m.src || m === spare : !p || S.view === 'sort' && (PH || !(p.oi === 0 || p.bx || p.skip < 0))) return false; menu(m ? folderMenu(m) : fileMenu(p), q); return true;
}
addEventListener('contextmenu', e => { if (e.target === cv && !PH && !$('.sheet', stage) && !S.tour && !S.burst && S.view !== 'first' && !(WIN && e.clientY < 72)) menuAt(pos(e)); }); // Right-click. For a finger, see touch.js

/* ---------- Selecting several files ---------- */
// S.many: whether files are being selected in an open list, S.sel: the selected ones, S.tick: where a range starts
function picks(q, range) { change(() => { if (!S.many) { S.many = true; S.sel = new Set(); S.tick = null; } if (q) { const a = S.list.indexOf(S.tick), b = S.list.indexOf(q); if (range && a >= 0) S.list.slice(Math.min(a, b), Math.max(a, b) + 1).forEach(p => S.sel.add(p)); else { S.sel.has(q) ? S.sel.delete(q) : S.sel.add(q); S.tick = q; } } S.hovp = null; draw(); }, { dur: 200, e: outQ }); }
const heft = L => L.reduce((a, p) => a + weight(p.ref || p), 0), sized = n => (IOS && !n ? '' : bytes(n)); // sized: a photo library doesn't say how large its files are
function pickBar() { // The top and bottom of the screen while selecting
  const L = picked(), n = count1(L.map(p => p.ref || p)), v = S.view, off = !n; return round('pickoff', tr('Cancel'), 'x', ' back', 'Esc') + head(n ? tr('{0} selected', num1(n)) : tr('No files selected'), n ? sized(heft(L)) : '', ' big') + `<div class="acts">${btn('pickall', L.length === S.list.length ? tr('Deselect all') : tr('Select all'))}</div>`
    + (PH ? pickPh(off) : '') + (PH ? '' : tub(v === 'bin' ? btn('unbin', tr('Put back|Undo', 1), 0, off) + btn('erase', n ? tr('Delete {0} file|Delete {0} files', num1(n)) : tr('Delete'), 1, off || !L.some(able), 't', ' red') : (v === 'group' ? btn('takeout', tr('Remove from folder'), 0, off) : v === 'left' ? btn('unleave', tr('Move back to files to sort'), 0, off) : '') + btn('trash', tr('Delete'), 0, off, 't', ' red') + btn('folders', v === 'group' ? tr('Change folder') : tr('Add to folder'), 1, off), ' slim'));
}
Object.assign(act, { pickon() { picks(); }, pickoff() { change(() => { S.many = false; S.sel = new Set(); draw(); }, { dur: 200, e: outQ }); }, pickall() { change(() => { S.many = true; S.sel = S.sel.size === S.list.length ? new Set() : new Set(S.list); draw(); }, { dur: 200, e: outQ }); }, more() { const b = $('[data-do=more]', ui); if (b && S.g) menu(folderMenu(S.g), b); } });

/* ---------- Changing which folders files are in ---------- */
function rehome(b, ids, at) { // Puts a file in this folder, or in none. Folders from before could share a file, so it also takes several.
  const was = new Map([[b.g, b.seq], ...(b.refs || []).map(q => [q.g, q])]), keep = homes(b).filter(id => ids.includes(id)), L = [...new Set([...keep, ...ids])]; b.g = L[0] ?? null; b.seq = L.length ? (was.get(L[0])?.seq ?? was.get(L[0]) ?? ++S.seq) : 0; b.refs = L.length > 1 ? L.slice(1).map(id => (was.get(id)?.ref ? was.get(id) : pair(b, id, ++S.seq, at))) : null; if (b.g) { b.left = 0; b.skip = 0; }
}
function refiles(L, to, say, made, what = tr('Change folder')) { // The same for several files. to: the new folders of a file, made: a folder created for this
  L = [...new Set(L.map(p => p.ref || p))]; hush(); const undo = snap(L), at = new Map(L.map(p => [p, p.cur])); back1(() => { undo(); if (made) unmake(made.id); }, what, L);
  change(() => { L.forEach(p => rehome(p, to(p), at.get(p))); S.many = false; S.sel = new Set(); index(); if (S.view === 'group' && !S.g.n || S.view === 'left' && !S.nl) return home(); relist(); draw(); }, { dur: 620 }); toast(say);
}
act.takeout = L => { L = L || picked(); const g = S.view === 'group' ? S.g : byId[(L[0]?.ref || L[0])?.g]; if (L.length && g) refiles(L, p => homes(p).filter(id => id !== g.id), L.length > 1 ? tr('Removed {1} from {0}', brief(g.name), num1(L.length)) : tr('Removed from {0}', brief(g.name)), null, tr('Remove from folder')); };
function changed1(p, g, from) { // The folders of a file after it moves to this one. On a computer a file is in one folder. A photo on a phone can be in several albums, and stays in the others.
  const L = PC() ? [] : homes(p), old = from || (S.g && (S.view === 'group' || S.view === 'one' && S.back === 'group') && L.includes(S.g.id) ? S.g.id : L[0]); return [...new Set([...L.filter(id => id !== old), g.id])];
}
async function into(L, g) { // Puts files from a list in a folder
  const made = !byId[g.id]; g = await solid(g); if (!g) return; enlist(g); L = L.filter(p => here1(p.ref || p)); if (!L.length) return; const say = L.length > 1 ? tr('Added {1} to {0}', brief(g.name), num1(L.length)) : tr('Added to {0}', brief(g.name)); S.view === 'one' ? refile(L[0], changed1(L[0], g), say, false, made && g) : refiles(L, p => changed1(p, g), say, made && g);
}
const named = (L, value = '') => naming({ title: tr('New folder'), ok: tr('Create and add'), value, tips: hints(L[0]), p: L[0].ref || L[0], done: async (name, old, dir) => { const g = old || await found2(name, { dir }); if (g) into(L, g); } });

/* ---------- Naming a folder ---------- */
const hints = p => { const q = p.ref || p; return [...new Set([made0(S.g) && S.g.name, q.dir, ym(q.t)])].filter(t => t && t.length < 25 && !groups.some(g => g.name === t)).slice(0, 3); };
function naming({ title, ok, value = '', tips = [], low, self, p, same = tr('Add to existing folder'), done }) { // low: sits at the bottom, so the file stays visible. self: the folder being renamed, same: the button if another folder already has the name. p: the file it's for, which decides where the folder goes
  let dir = self || !PC() ? '' : nestOf(p); const e = document.createElement('div'); e.className = `sheet name1${low ? ' low1' : ''}`; e.innerHTML = `<form role="dialog" aria-label="${esc(title)}"><h2>${esc(title)}</h2><button type="button" class="rnd shut" aria-label="${tr('Close')}">${ic('x')}</button><div class="nm1"><input placeholder="${tr('Folder name')}" aria-label="${tr('Folder name')}" maxlength="24" autocomplete="off" spellcheck="false"><button class="btn pri" disabled></button></div>${tips.length ? `<div class="chips">${tips.map(t => `<button type="button" data-idea>${esc(t)}</button>`).join('')}</div>` : ''}${dir || self?.path ? `<div class="nest1">${ic('dir')}<span><b>${tr('Location')}</b><i class="cut"></i></span>${dir ? `<button type="button" class="btn" data-nest>${tr('Change')}</button>` : ''}</div>` : ''}${IOS && !self && (!p || shelf1(p)) ? `<p class="say">${tr('An album with this name is made in the Photos app')}</p>` : ''}</form>`;
  const f = $('form', e), i = $('input', e), b = $('.pri', e), at = $('.nest1 i', e), twin = () => groups.find(g => g !== self && g.name === i.value.trim()), show = () => { const n = i.value.trim(), old = twin(), t = old ? same : ok; if (b.textContent !== t) b.textContent = t; b.disabled = !n || !!self && n === self.name; if (at) { const to = !self && old?.path || join3(self ? self.path.replace(/[\\/][^\\/]*$/, '') : dir, n && dirName(n)); at.textContent = trail(to); at.title = to; } }; e.remove = () => { Element.prototype.remove.call(e); dirty = 3; }; i.value = value; show(); stage.append(e); dirty = 3; i.addEventListener('input', show);
  e.addEventListener('click', async x => { if (x.target === e || x.target.closest('.shut')) return e.remove(); if (x.target.closest('[data-idea]')) { i.value = x.target.closest('[data-idea]').textContent; show(); i.focus(); } else if (x.target.closest('[data-nest]')) { if (await pickNest()) { dir = S.nest; show(); } i.focus(); } }); f.addEventListener('submit', x => { x.preventDefault(); const name = i.value.trim(); if (!name || b.disabled) return; const old = twin(); e.remove(); done(name, old, dir); }); i.focus(); i.select();
}

/* ---------- Renaming, merging and deleting folders ---------- */
function regroup(L, say, what, fn) { // Changes folders themselves. Undo brings back their names, order and files.
  hush(); const was = groups.map(g => [g, g.name]), undo = snap(L), at = S.view === 'group' ? S.g : null; let more = null; const back2 = () => { groups.filter(g => !was.some(w => w[0] === g)).forEach(g => { g.el.remove(); delete byId[g.id]; }); groups.splice(0, groups.length, ...was.map(w => w[0])); was.forEach(([g, name]) => { if (g.name !== name) saved.delete(g.id); g.name = name; byId[g.id] = g; gone1.delete(g.path); if (!g.el.isConnected) { tags.append(g.el); g.geo = g.gf = null; g.la = 0; } }); ground(); undo(); more?.(); later1(); };
  keep1(() => change(() => { back2(); if (at && S.view === 'group') S.g = at; put2(L); }, { dur: 620 }), what, L.length ? L : undefined); change(() => { more = fn(); S.many = false; index(); if (S.view === 'group' && !byId[S.g.id]) return home(); if (S.view === 'sort') aim(); relist(); draw(); }, { dur: 620 }); later1(); toast(say);
}
const inside = g => items.filter(p => !p.gone && homes(p).includes(g.id)), ours = g => g.made || !g.path, drop2 = g => { groups.splice(groups.indexOf(g), 1); delete byId[g.id]; g.el.remove(); if (g.path && g.made) gone1.add(g.path); ground(); }; // ours: a folder Keepskip made. Others are only taken off the list.
async function mergeIn(g, h) { if (!(h = await solid(h))) return; regroup(inside(g), tr('Merged {0} into {1}', brief(g.name), brief(h.name)), tr('Merge folders'), () => { inside(g).sort((a, b) => a.seq - b.seq).forEach(p => rehome(p, changed1(p, h, g.id), p.cur)); drop2(g); if (S.view === 'group') S.g = h; }); }
async function rename1(g, name) { // Renames the folder on disk too
  const was = g.name, run = async n => { await flush(); await moving; try { Object.assign(g, await call('rename', { id: g.id, name: n })); } catch (e) { toast(NOT[e] || NOT.busy, true); return false; } await reload(); return true; };
  if (!await run(name)) return; const back = async () => { if (await run(was)) toast(tr('Undone: {0}', tr('Rename folder')), true); }; back.tells = true; keep1(back, tr('Rename folder')); toast(tr('Folder renamed'));
}
Object.assign(act, {
  rename(g = S.g) { naming({ title: tr('Rename folder'), ok: tr('Rename'), same: tr('Merge'), value: g.name, self: g, done: (name, old) => (old ? mergeIn(g, old) : rename1(g, name)) }); },
  merge(g = S.g) { const L = groups.filter(h => h !== g), e = sheet('', tr('Merge {0} with', esc(g.name)), `<p class="say">${tr('All files move to the folder you choose, and {0} is removed', esc(g.name))}</p><div class="grid">${L.map(h => `<button data-to="${h.id}">${fold1(h)}<b>${esc(h.name)}</b><i>${num1(h.n)}</i></button>`).join('')}</div>`); e.addEventListener('click', x => { const b = x.target.closest('[data-to]'); if (b) { e.remove(); mergeIn(g, byId[b.dataset.to]); } }); },
  async unfolder(g = S.g) {
    const L = inside(g), own = ours(g); if ((g.n || !own) && !IOS /* iOS asks before it deletes the album */ && !await ask(own ? tr('Delete {0}', esc(g.name)) : tr('Remove {0} from the list', esc(g.name)), !own ? tr('The folder and its files stay where they are. In Keepskip, the files go back to files to sort.') : g.path ? tr('The {0} file inside isn’t deleted. It goes back to where it was, and to files to sort.|The {0} files inside aren’t deleted. They go back to where they were, and to files to sort.', num1(L.length)) : tr('The {0} file inside isn’t deleted. It goes back to files to sort.|The {0} files inside aren’t deleted. They go back to files to sort.', num1(L.length)), own ? tr('Delete folder') : tr('Remove'))) return;
    regroup(L, own ? tr('Folder deleted') : tr('Removed from the list'), own ? tr('Delete folder') : tr('Remove from list'), () => { const back = own ? null : stay1(L.flatMap(all1)); L.forEach(p => rehome(p, homes(p).filter(id => id !== g.id))); drop2(g); if (S.view === 'sort') S.q.push(...L.filter(p => !p.g && !p.bin && (!S.src || p.sp[0].s === S.src))); return back; });
  },
});

/* ---------- Opening the folder on disk ---------- */
const rootBtn = g => (g.path ? `<button class="pa" data-do="places" data-tip="${FINDER()}">${ic('dir')}<span class="cut" title="${esc(g.path)}">${esc(trail(g.path))}</span></button>` : '');
act.places = async (g = S.g) => { try { S.told = await call('show', { id: g.id }); } catch (e) { toast(e === 'gone' ? tr('Folder not found') : tr('Couldn’t open the folder'), true); } };

/* ---------- Files left as they are ---------- */
const stays = L => { L.forEach(p => { p.left = ++S.seq; p.skip = 0; }); };
Object.assign(act, {
  rest() { // Only skipped files are left: look at them again, or leave them where they are
    const L = S.q.filter(p => p.skip > 0), n = L.length; if (!n) return; hush(); const e = sheet('fate', tr('{0} skipped file left|{0} skipped files left', num1(n)), `<p class="say">${tr('Everything else is sorted. You can go through the skipped files again, or leave them as they are without sorting. Files left as they are can be brought back from the home screen.')}</p>${strip(L)}<div class="two"><button class="btn" data-stay>${tr('Leave as they are')}</button><button class="btn pri" data-again>${tr('Go through them again')}</button></div>`), shut = e.remove; let stay = false; e.remove = () => { shut.call(e); if (stay || S.view !== 'sort') return; stay = true; change(() => { renewed(L); aim(); draw(); }, { dur: 520 }); }; /* Closing it goes through them again, or it would come back after every file */
    e.addEventListener('click', x => { const d = x.target.closest('button')?.dataset; if (d?.again != null) e.remove(); else if (d?.stay != null) { stay = true; e.remove(); const undo = snap(L); back1(undo, tr('Leave as they are'), L); change(() => { stays(L); S.q = S.q.filter(p => !p.left); index(); aim(); draw(); }, { dur: 520 }); toast(tr('Left {0} file as it is|Left {0} files as they are', num1(n))); leave(500); } });
  },
  left() { hush(); S.back = 'left'; change(() => { S.view = 'left'; S.scroll = 0; S.hov = S.hovp = null; relist(); draw(); }, { dur: 700 }); },
  unleave(L) { L = (L || (S.many ? picked() : S.list)).map(p => p.ref || p); if (!L.length) return; hush(); const undo = snap(L); back1(undo, tr('Move back to files to sort'), L); change(() => { L.forEach(p => { p.left = 0; }); S.many = false; S.sel = new Set(); index(); if (S.view === 'one') S.view = S.back; if (S.view === 'left' && !S.nl) return home(); relist(); draw(); }, { dur: 640 }); toast(tr('Moved {0} file back|Moved {0} files back', num1(L.length))); },
});
const renewed = L => { if (L.length) { snap(L); L.forEach(p => { p.skip = 0; }); } }; // Takes the skip marks off

/* ---------- Similar photos ---------- */
const rapid = L => L?.length > 2 && L.map(p => p.t).sort((a, b) => a - b).every((t, i, A) => !i || t - A[i - 1] <= 1000), SET = L => (rapid(L) ? tr('Bursts') : tr('Similar photos')), setOf = p => (rapid(p.shots) ? tr('burst of {0}', p.shots.length) : tr('{0} similar photos', p.shots.length)); // rapid: taken in one press of the shutter
let mateL = [], mateT = 0;
async function mates(again) { if (OPT.alike !== '1' || !S.open) return; const L = await call('alike', { again: !!again }).catch(() => []); mateL.push(...L); mateUp(); }
function mateUp(now1) { // Groups them while the home screen is idle, or right before sorting starts
  clearTimeout(mateT); if (!mateL.length || OPT.alike !== '1') return; if (!now1 && !calm()) { mateT = setTimeout(mateUp, 2500); return; } const L = mateL; mateL = []; let n = 0;
  for (const ids of L) { const M = ids.map(id => byItem.get(id)).filter(p => p && alive(p) && !p.g && !p.left && !p.skip && !p.shots); if (M.length < 2) continue; M.sort((a, b) => a.t - b.t || a.id - b.id); M[0].shots = M; M.slice(1).forEach(p => { p.lead = M[0]; }); M.forEach(p => touched.add(p)); n++; } if (!n) return; steps++; later1(); if (now1) return; change(() => { sift(); index(); draw(); }, { dur: 620 });
}
function unmate() { // Turned off in Settings: photos that weren't sorted yet stand on their own again
  mateL = []; const L = items.filter(p => p.shots?.length > 1 && !p.g && !p.bin && !p.left && !p.gone && !rapid(p.shots)); if (!L.length) return; L.forEach(p => { const M = p.shots; M.forEach(q => { q.lead = null; q.shots = null; touched.add(q); }); }); steps++; later1(); sift(); index(); if (S.view === 'sort') { S.q = line2(); aim(); } relist(); draw();
}
