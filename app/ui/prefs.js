/* ---------- Preferences ---------- */
const FORMS = live(() => ({ drop: tr('Droplet'), flat: tr('Flat') })), SHOWS = live(() => ({ stack: tr('Stack##progress'), fill: tr('Fill##progress'), flip: tr('Flip##progress') }));
const PICKS = live(() => ({
  hours: [['auto', tr('Automatic')], ['12', tr('12-hour')], ['24', tr('24-hour')]],
  begin: [['home', tr('Home')], ['sort', tr('Sorting##screen')]],
  motion: [['auto', tr('System')], ['on', tr('On')], ['less', tr('Reduced')]],
  zoom: ZOOMS.map(z => [z, z + '%']),
  way: MODE,
  roll: [['left', tr('Left')], ['right', tr('Right')]],
  order: [['new', tr('Newest first')], ['old', tr('Oldest first')], ['big', tr('Largest first')]],
}));
const retold = async () => { // Changing the language or time format also rebuilds names and dates already written
  if (!B.sources) return; items.forEach(p => { p.pc = null; if (drawn1(p) && p.kind !== 'memo') forgetPic(p); }); setSources(await call('sources')); take(await pull()); index(); relist(); if (S.view === 'sort') aim(); draw();
};
const DO = { // What happens right away when an option is picked
  hours(v) { hours = v; FM.clear(); return retold(); }, motion: calmer, zoom: () => zoomed(), clear: look2,
  way(v) { S.mode = v; }, roll() { change(() => { S.dkx = 0; S.glide = null; }, { dur: 620 }); }, order() { if (S.view === 'sort') { S.q = line2(); aim(); draw(); } }, alike(v) { if (v === '1') mates(true); else unmate(); }, tips() { S.ver++; if (S.view === 'sort') { aim(); draw(); } },
};
const setOpt = (k, v) => { OPT[k] = v; keepSet(k, v); return DO[k]?.(v); };

/* ---------- Shortcuts ---------- */
// Keys used while sorting can be changed. OPT.keys only holds the changed ones, as { action: key }.
const HOT = { put: 'Enter', later: 'ArrowRight', hold: 'ArrowLeft', trash: 'Delete', peek: ' ', big: 'f', info: 'i', where: 'o', undo: 'z' }, HOTS = live(() => ({ put: tr('Start sorting, add to suggested folder'), later: tr('Skip'), hold: tr('Keep'), trash: tr('Delete'), peek: tr('Play or preview'), big: tr('Enlarge'), info: tr('About|Info'), where: tr('Open file location'), undo: tr('Undo') })), MEAN = live(() => ({ later: tr('Sends the file to the end and shows the next one.'), hold: tr('Sets the file aside on the left while you decide. It comes back after the rest are sorted.'), trash: tr('Collects the file in files to delete. It’s deleted when you press Delete there.') }));
const NAMES = live(() => ({ ' ': 'Space', ArrowRight: '→', ArrowLeft: '←', ArrowUp: '↑', ArrowDown: '↓', Delete: DEL, Backspace: WIN ? 'Backspace' : '⌫', PageUp: 'Page Up', PageDown: 'Page Down' }));
const hotOf = k => S.hot[k] ?? HOT[k], cap = k => (k === 'undo' && !S.hot.undo ? CMD('Z') : NAMES[hotOf(k)] || (hotOf(k).length === 1 ? hotOf(k).toUpperCase() : hotOf(k)));
function heat(k) { // Maps a pressed key back to its default. A key taken over by another action becomes an empty string.
  const l = k.length === 1 ? k.toLowerCase() : k, id = Object.keys(HOT).find(i => hotOf(i) === l); if (id) return HOT[id]; const old = l === 'Backspace' ? 'Delete' : l; return Object.keys(S.hot).some(i => HOT[i] === old) ? '' : k;
}

/* ---------- Settings dialog ---------- */
const TABS = live(() => [['base', tr('General'), 'gear'], ['look', tr('Appearance'), 'sun'], ['sort', tr('Sorting'), 'lay'], ['place', tr('Locations'), 'dir'], ['move', tr('Moving files'), 'mv'], ['keys', tr('Shortcuts'), 'kb'], ['data', tr('Backup and reset'), 'db'], ['about', tr('About|Info', 1), 'i']]);
const row = (t, say, ctl = '') => `<div class="row"><span><b>${t}</b>${say ? `<i>${say}</i>` : ''}</span>${ctl}</div>`, flip = (k, t, say) => `<button class="row" role="switch" data-flip="${k}"><span><b>${t}</b>${say ? `<i>${say}</i>` : ''}</span><em></em></button>`;
const seg = (k, t, L = PICKS[k]) => row(t, '', `<div class="pick" role="group" aria-label="${t}">${L.map(([v, n]) => `<button data-opt="${k}" data-v="${v}">${n}</button>`).join('')}</div>`), tiles = (k, t, L, c = '') => `<h3>${t}</h3><div class="pair ${c}" role="group" aria-label="${t}">${L.map(([v, n, s, off]) => `<button data-${k}="${v}"${off ? ' disabled' : ''}><span${s}</span><b>${n}</b></button>`).join('')}</div>`;
const small = (d, t, c = '') => `<button class="btn${c}" data-${d}>${t}</button>`, ask = (title, text, ok) => new Promise(f => { const e = sheet('fate', title, `<p class="say">${text}</p><div class="two">${small('no', tr('Cancel'))}${small('ok', ok, ' pri')}</div>`); e.classList.add('top'); $('.shut', e).remove(); e.addEventListener('click', x => { const d = x.target.closest('button')?.dataset; if (d?.no == null && d?.ok == null) return; e.remove(); if (d.ok != null) f(true); }); });
const counts = () => { const has = new Map(); items.forEach(p => { if (!p.gone && !p.bin && !p.lead) places1(p).forEach(id => has.set(id, (has.get(id) || 0) + 1)); }); return has; };
const PANES = {
  base: () => `<h3>${tr('Language')}</h3><div class="many1" role="group" aria-label="${tr('Language')}">${[['auto', tr('System')], ...Object.entries(LANGS)].map(([v, n]) => `<button data-lang="${v}"${v === 'auto' ? '' : ` lang="${v}"`}><span>${n}</span></button>`).join('')}</div>`
    + seg('hours', tr('Time format')) + (S.open ? seg('begin', tr('Opening screen')) + flip('find', tr('Check for new files automatically'), tr('Checks for new files each time you open the app')) + row(tr('Tutorial'), '', `<button class="btn" data-tour>${tr('Replay')}</button>`) : ''),
  look: () => tiles('look', tr('Theme'), Object.entries(MODES).map(([k, t]) => [k, t, ` class="scene ${k}"><i></i><i></i>`]), 'three')
    + tiles('form', tr('Button style'), Object.entries(FORMS).map(([k, t]) => [k, t, `><i class="${k === 'drop' ? 'dew' : 'plain'}" aria-hidden="true">${tr('Next')}${ic('ar')}</i>`, k === 'drop' && DROPS.dead]), 'shapes') + (DROPS.dead ? `<p class="say">${tr('This computer’s graphics can’t show the droplet style')}</p>` : '')
    + tiles('icon', tr('App icon'), Object.entries(ICONS).map(([k, t]) => [k, t, `><i class="mk ${k}"></i>`]), 'logos')
    + tiles('wait', tr('Progress animation'), Object.entries(SHOWS).map(([k, t]) => [k, t, ` class="run1 ${k}">${'<i></i>'.repeat(k === 'flip' ? 7 : 3)}`, still]), 'three')
    + seg('zoom', tr('Display size')) + seg('motion', tr('Animations')) + seg('roll', tr('Home scroll direction')) + flip('clear', tr('Transparency'), tr('Shows what’s behind panels and buttons')),
  sort: () => seg('way', tr('Default sorting method')) + seg('order', tr('Order')) + flip('tips', tr('Folder suggestions'), tr('Suggests a folder based on date, place and original folder')) + flip('alike', tr('Group similar photos'), tr('Sorts photos that look nearly the same together')) + flip('film', tr('Autoplay videos'), tr('Plays without sound')),
  place() {
    const has = counts(), L = sources.filter(s => !s.root); return `<ul class="spots">${L.map(s => `<li class="row"><span><b class="cut">${esc(nameOf(s))}</b><i class="cut" title="${esc(s.path)}">${[s.online ? '' : tr('Not connected'), tr('{0} file|{0} files', num1(has.get(s.id) || 0)), s.app ? '' : `<bdi>${esc(s.path)}</bdi>`].filter(Boolean).join(AND('，'))}</i></span>${small(`cut="${s.id}"`, tr('Disconnect'))}</li>`).join('')}</ul><div class="two">${small('more', tr('Add location'))}${small('scan', checking ? tr('Searching') : tr('Look for new files'))}</div>`;
  },
  move() { // Moving into real folders
    const has = counts(), n = movable().length, L = sources.filter(s => !s.root && !s.app);
    const on = S.real.size > 0, first = `<button class="row" role="switch" data-real aria-checked="${on}"${L.some(s => s.online) ? '' : ' disabled'}><span><b>${tr('Move files into real folders')}</b><i>${on ? tr('After sorting, you review the list and then the original files are moved') : tr('Your files stay in their original folders. The folders you make are only in Keepskip.')}</i></span><em></em></button>`; if (!on && !n) return first;
    return first + `<div class="row dest"><span><b>${tr('Destination')}</b><i class="cut" title="${esc(B.root)}">${esc(B.root)}</i>${B.rootCloud ? `<i>${tr('Moved files are also uploaded to {0}', esc(tr(B.rootCloud)))}</i>` : ''}</span>${small('root', tr('Change'))}</div>`
      + (L.length < 2 ? '' : `<h3>${tr('Locations files can be moved from')}</h3><div class="real">${L.map(s => `<button class="row" role="switch" data-spot="${s.id}" aria-checked="${S.real.has(s.id)}"${s.online ? '' : ' disabled'}><span><b>${esc(nameOf(s))}</b><i>${[s.online ? '' : tr('Not connected'), tr('{0} file|{0} files', num1(has.get(s.id) || 0)), s.cloud && s.cloud !== B.rootCloud ? tr('moved files leave {0}', esc(tr(s.cloud))) : ''].filter(Boolean).join(AND('，'))}</i></span><em></em></button>`).join('')}</div>`)
      + (S.real.size || n ? `<div class="two"><button class="btn" data-go${n ? '' : ' disabled'}>${n ? tr('Review {0} file to move|Review {0} files to move', num1(n)) : tr('No files to move')}</button></div>` : '');
  },
  keys: () => `<p class="say">${tr('Click a shortcut, then press a new key')}</p><div class="hots">${Object.entries(HOTS).map(([k, t]) => `<button class="row" data-hot="${k}"><span><b>${t}</b>${MEAN[k] ? `<i>${MEAN[k]}</i>` : ''}</span><span class="kb">${S.bind === k ? `<u>${tr('Press a new key')}</u>` : kbd(cap(k))}</span></button>`).join('')}${[[tr('Add to a folder in the bottom row'), '1–9'], [tr('Move playback by 5 seconds'), 'Shift ← →'], [tr('Playback speed'), '&lt; &gt;'], [tr('Mute'), 'M'], [tr('Search'), CMD('K')], [tr('Zoom in, zoom out'), `${CMD('+')} −`], [tr('Settings'), CMD(',')], [tr('Back'), 'Esc']].map(([t, k]) => row(t, '', `<span class="kb">${kbd(k)}</span>`)).join('')}</div>${Object.keys(S.hot).length ? `<div class="two">${small('cold', tr('Restore default shortcuts'))}</div>` : ''}`,
  data() {
    const n = items.reduce((a, p) => a + (!p.gone && !p.lead && p.g ? 1 : 0), 0), u = S.usage;
    return row(tr('Files sorted'), '', `<span class="val">${tr('{0}', num1(n))}</span>`) + row(tr('Folders created'), '', `<span class="val">${tr('{0}', num1(groups.length))}</span>`)
      + row(tr('Create backup'), tr('Saves your sorting and settings to a single file'), small('save1', tr('Save'))) + row(tr('Restore from backup'), tr('Your current sorting and settings will be replaced with those in the backup'), small('load1', tr('Restore')))
      + row(tr('Preview cache'), u ? tr('Using {0}', bytes(u)) : '', small('sweep', tr('Clear'))) + row(tr('Reset settings'), tr('Resets language, appearance, sorting options and shortcuts'), small('back0', tr('Reset'))) + row(tr('Reset sorting'), tr('Clears all folders and sorting. Your original files are not touched.'), small('zero', tr('Reset')));
  },
  about: () => `<div class="who"><i class="mk ${icon}"></i>${WORD}</div>` + row(tr('Version {0}', esc(B.version || '')), S.newer ? tr('Version {0} is available', esc(S.newer.v)) : S.latest ? tr('This is the latest version') : '', S.newer ? small('update', tr('Update'), ' pri') : small('ask', tr('Check for updates'))) + flip('news', tr('Check for new versions automatically'), tr('Asks GitHub once a day')) + row(tr('Made by'), '', '<span class="val">Antimeridian</span>') + row(tr('License'), '', '<span class="val">MPL-2.0</span>') + `<button class="row" data-credit><span><b>${tr('Open source licenses')}</b></span>${ic('r')}</button>`,
};
const ON = { // Whether this is the current value
  look: v => v === mode, form: v => (v === 'flat') === DROPS.flat, icon: v => v === icon, wait: v => v === OPT.wait, lang: v => v === tongue, opt: (v, k) => (k === 'hours' ? hours : OPT[k]) === v,
};
act.prefs = tab => {
  const old = $('.sheet .set1', stage); if (old) return typeof tab === 'string' ? $(`[data-tab=${tab}]`, old)?.click() : undefined; if ($('.sheet', stage)) return; hush(); const some = TABS.filter(([k]) => !['sort', 'place', 'move', 'data'].includes(k) || S.open && S.view !== 'first').map(t => t[0]); let at = some.includes(tab) ? tab : some.includes(S.tab) ? S.tab : 'base';
  const e = sheet('set1', tr('Settings'), '<nav></nav><section></section>'), nav = $('nav', e), box = $('section', e);
  const mark1 = () => { for (const k in ON) $$(`[data-${k}]`, box).forEach(b => b.setAttribute('aria-pressed', k === 'opt' ? ON.opt(b.dataset.v, b.dataset.opt) : ON[k](b.dataset[k]))); $$('[data-flip]', box).forEach(b => b.setAttribute('aria-checked', OPT[b.dataset.flip] === '1')); };
  const menu = () => { $('h2', e).textContent = tr('Settings'); nav.innerHTML = `${TABS.filter(([k]) => some.includes(k)).map(([k, t, i]) => `<button data-tab="${k}">${ic(i)}<span>${t}</span></button>`).join('')}<p class="ver">${tr('Version {0}', esc(B.version || ''))}${S.newer ? `<button class="btn" data-update>${tr('Update')}</button>` : ''}</p>`; slide(); };
  const slide = () => $$('[data-tab]', nav).forEach(x => x.toggleAttribute('aria-current', x.dataset.tab === at));
  let sub = false; const show = keep => { if (sub) { box.innerHTML = `<h2 class="sub1"><button class="up1" data-up aria-label="${tr('Back')}">${ic('bk')}</button>${tr('Open source licenses')}</h2><div class="scr2 oss" tabindex="0">${credits()}</div>`; return; } const y = $('.scr2', box)?.scrollTop || 0, t = TABS.find(t => t[0] === at)[1]; box.innerHTML = `<h2>${t}</h2><div class="scr2${keep ? ' still2' : ''}">${PANES[at]()}</div>`; if (keep) $('.scr2', box).scrollTop = y; mark1(); if (at === 'data') call('usage').then(n => { if (n !== S.usage) { S.usage = n; if (at === 'data' && e.isConnected) show(true); } }).catch(() => {}); }; e.show = show; e.back = () => { if (!sub) return false; sub = false; show(); $('[data-credit]', box)?.focus({ preventScroll: true }); return true; };
  menu(); show(); DROPS.begin();
  const go = k => { if (k === at && !sub) return; sub = false; S.bind = null; at = S.tab = k; slide(); show(); };
  nav.addEventListener('keydown', x => { const L = $$('[data-tab]', nav), i = L.indexOf(document.activeElement), d = x.key === 'ArrowDown' ? 1 : x.key === 'ArrowUp' ? -1 : 0; if (!d || i < 0) return; x.preventDefault(); const b = L[clamp(i + d, 0, L.length - 1)]; b.focus(); go(b.dataset.tab); });
  e.addEventListener('click', async x => {
    const b = x.target.closest('button'), d = b?.dataset; if (!d) return; if (d.tab) return go(d.tab); if (d.update != null) return act.update(); if (d.ask != null) { b.disabled = true; b.textContent = tr('Checking'); S.latest = await askNew(); if (!e.isConnected) return; menu(); if (at === 'about') show(true); if (!S.latest) toast(tr('Couldn’t check for updates. Check your internet connection.'), true); return; }
    if (d.look) { setMode(d.look, x.clientX || undefined, x.clientY || undefined); mark1(); } else if (d.form) { DROPS.pick(d.form); mark1(); } else if (d.icon) { icon = d.icon; keepSet('icon', icon); call('icon', { name: icon }).catch(() => {}); mark1(); draw(); }
    else if (d.lang) { if (d.lang === tongue) return; tongue = d.lang; keepSet('lang', tongue); mark1(); if (!await speak() || !e.isConnected) return retold(); menu(); show(true); await retold(); if (!B.sources) draw(); }
    else if (d.wait) { setOpt('wait', d.wait); mark1(); } else if (d.opt) { await setOpt(d.opt, d.v); d.opt === 'motion' ? show(true) : mark1(); } else if (d.flip) { setOpt(d.flip, OPT[d.flip] === '1' ? '0' : '1'); mark1(); }
    else if (d.hot) { S.bind = S.bind === d.hot ? null : d.hot; show(true); $(`[data-hot=${d.hot}]`, box).focus(); } else if (d.cold != null) { S.hot = {}; keepSet('keys', '{}'); show(true); draw(); }
    else if (d.more != null) { e.remove(); act.fmore(); } else if (d.tour != null) { e.remove(); act.tour(); } else if (d.scan != null) { b.disabled = true; b.textContent = tr('Searching'); const n = await check(true, ms => { if (b.isConnected) b.textContent = `${tr('Searching')}${AND('，')}${soon(ms)}`; }); if (e.isConnected && at === 'place') show(true); toast(n ? tr('{0} file added or removed|{0} files added or removed', num1(n)) : tr('No new files'), true); }
    else if (d.cut) { const s = byS.get(+d.cut), n = counts().get(s.id) || 0; if (!await ask(tr('Disconnect {0}', esc(nameOf(s))), tr('The {0} file found here and its sorting will be removed from Keepskip. The original file is not touched.|The {0} files found here and their sorting will be removed from Keepskip. The original files are not touched.', num1(n)), tr('Disconnect'))) return; await flush(); S.real.delete(s.id); keepSet('real', [...S.real].join(' ')); await call('disconnect', { id: s.id }).catch(console.error); await reload(); if (e.isConnected) show(true); }
    else if (d.spot) { const k = +d.spot; S.real.has(k) ? S.real.delete(k) : S.real.add(k); keepSet('real', [...S.real].join(' ')); show(true); $(`[data-spot="${k}"]`, box)?.focus(); draw(); } else if (d.real != null) { S.real = new Set(S.real.size ? [] : sources.filter(s => !s.root && !s.app && s.online).map(s => s.id)); keepSet('real', [...S.real].join(' ')); show(true); $('[data-real]', box)?.focus(); draw(); } else if (d.go != null) { e.remove(); act.moves(); }
    else if (d.root != null) { const r = await call('pick', { title: tr('Choose destination') }); if (!r || !e.isConnected) return; const at0 = r.path.replace(/[\\/]$/, ''); B.root = /[\\/]Keepskip$/.test(at0) ? at0 : at0 + SEP() + 'Keepskip'; B.rootCloud = r.cloud; keepSet('root', B.root); show(true); draw(); }
    else if (d.save1 != null) { await flush(); const ok = await call('backup', { title: tr('Create backup'), name: `Keepskip ${new Date().toLocaleDateString('sv')}.keepskip`, kind: tr('Keepskip backup') }).catch(() => 'no'); if (ok) toast(ok === 'no' ? tr('The backup couldn’t be saved') : tr('Backup saved'), true); }
    else if (d.load1 != null) { if (!await ask(tr('Restore from backup'), tr('Your current sorting and settings will be replaced with those in the backup'), tr('Choose file'))) return; await flush(); const ok = await call('restore', { title: tr('Restore from backup'), kind: tr('Keepskip backup') }).catch(() => 'no'); if (ok === 'no') toast(tr('This isn’t a Keepskip backup'), true); else if (ok) { sessionStorage.setItem('set', JSON.stringify(ok)); location.reload(); } }
    else if (d.sweep != null) { await call('sweep').catch(console.error); S.usage = null; show(true); toast(tr('Cache cleared'), true); }
    else if (d.back0 != null) { if (!await ask(tr('Reset settings'), tr('Resets language, appearance, sorting options and shortcuts'), tr('Reset'))) return; for (const k of ['lang', 'hours', 'mode', 'form', 'icon', 'keys', ...Object.keys(FIRST)]) sets[k] = { lang: 'auto', hours: 'auto', mode: 'auto', form: 'drop', icon: 'acrylic', keys: '{}' }[k] ?? FIRST[k]; const now0 = { ...sets }; await flush(); await call('zoom', { by: 1 }).catch(() => {}); call('icon', { name: 'acrylic' }).catch(() => {}); sessionStorage.setItem('set', JSON.stringify(now0)); location.reload(); }
    else if (d.zero != null) { if (await ask(tr('Reset sorting'), tr('Clears {0} folder and all sorting. Your original files are not touched.|Clears {0} folders and all sorting. Your original files are not touched.', num1(groups.length)), tr('Reset'))) { e.remove(); zero(); } } else if (d.credit != null) { CRED ||= await (await fetch('credits.txt')).text(); sub = true; show(); } else if (d.up != null) e.back();
  });
  if (tab === 'keys' || x0()) $(`[data-tab=${at}]`, nav).focus({ preventScroll: true });
};
const x0 = () => document.activeElement?.matches?.(':focus-visible');
act.real = () => act.prefs('move'); act.keys = () => act.prefs('keys');
addEventListener('keydown', e => { // Records a new shortcut. If the key is taken, the two actions swap.
  if (!S.bind || ['Shift', 'Control', 'Alt', 'Meta', 'Process', 'HangulMode', 'CapsLock'].includes(e.key)) return; e.preventDefault(); e.stopImmediatePropagation(); const id = S.bind, box = $('.sheet .set1', stage)?.parentElement; S.bind = null;
  const k = e.key.length === 1 ? e.key.toLowerCase() : e.key, bad = e.ctrlKey || e.metaKey || e.altKey || ['Tab', '/', 'F5'].includes(k); if (k !== 'Escape' && !bad) { const was = hotOf(id), v = k === 'Backspace' ? 'Delete' : k, o = Object.keys(HOT).find(i => i !== id && hotOf(i) === v); const put1 = (i, v) => { if (v === HOT[i]) delete S.hot[i]; else S.hot[i] = v; }; if (o) put1(o, was); put1(id, v); keepSet('keys', JSON.stringify(S.hot)); draw(); }
  box?.show(true); $(`[data-hot=${id}]`, box)?.focus(); if (bad) toast(tr('This key can’t be used'), true);
}, true);
function zero() { // Clears the folders and everything sorted. Undo brings it back.
  const L = items.filter(p => p.g || p.bin || p.skip), was = groups.map(g => [g.id, g.name]), undo = snap(L), clear = () => { groups.forEach(g => { delete byId[g.id]; g.el.remove(); }); groups.length = 0; }; if (!L.length && !was.length) return;
  change(() => { L.forEach(p => { if (p.bin) restore([p]); p.g = null; p.seq = 0; p.refs = null; p.skip = 0; }); clear(); S.view = 'all'; home(); }, { dur: 760 });
  keep1(() => change(() => { was.forEach(([id, name]) => { const g = mark({ id, name, m: [], n: 0 }); byId[id] = g; groups.push(g); }); undo(); put2(); }, { dur: 760 }), tr('All sorting cleared')); later1(); draw(); toast(tr('All sorting cleared'));
}
let CRED = ''; // Open source licenses, shown inside Settings
const credits = () => { const H = { Fonts: tr('Fonts'), Libraries: tr('Libraries') }; return CRED.trim().split(/\r?\n\r?\n/).map(b => { let L = b.split(/\r?\n/), h = ''; if (L[0].startsWith('# ')) { h = `<h3>${H[L[0].slice(2)] || esc(L[0].slice(2))}</h3>`; L = L.slice(1); } return `${h}<p><b>${esc(L[0])}</b>${L.slice(1).map(l => `<i>${esc(l)}</i>`).join('')}</p>`; }).join(''); };
