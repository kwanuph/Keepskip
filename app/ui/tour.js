/* ---------- Tutorial ---------- */
// Runs the real screens with example files and folders. The user's files are put away until it ends, and nothing done here is saved.
// k: the action that moves it on, at: what the speech bubble points to, side: where the bubble goes, hint: how to do it, key: its shortcut
const TOURS = live(() => ({ pc: [
  { k: 'next', at: 'card', side: 'right left', t: tr('How sorting works'), say: tr('Look at the file in the middle and choose what to do with it. We’ll go through each button with example files.'), ok: tr('Start') },
  { k: 'hold', at: 'hold', side: 'top right', t: tr('Keep'), say: tr('For files you can’t decide on yet. They wait on the left and come back after the rest are sorted.'), hint: tr('Drag the picture left, or press Keep'), key: 'hold' },
  { k: 'unhold', at: 'kept', side: 'right', t: tr('Kept files'), say: tr('You can also bring a kept file back right away.'), hint: tr('Click the file on the left') },
  { k: 'later', at: 'later', side: 'top left', t: tr('Skip'), say: tr('Moves on to the next file without deciding. Skipped files go to the end.'), hint: tr('Drag the picture right, or press Skip'), key: 'later' },
  { k: 'put', at: 'folder', side: 'top right', t: tr('Add to folder'), say: tr('The file moves into the folder you choose at the bottom.'), hint: tr('Drag the picture onto a folder, or click the folder') },
  { k: 'undo', at: 'undo', side: 'bottom left', t: tr('Undo'), say: tr('Takes back what you just did. Press it again to go back further.'), hint: tr('Press Undo'), key: 'undo' },
  { k: 'next', at: 'fresh', side: 'top left', t: tr('New folder'), say: () => (!PC() ? tr('Makes a new folder and puts the file in it.') : WIN ? tr('Makes a new folder on this PC and moves the file into it. You can choose where to put the folder.') : tr('Makes a new folder on this Mac and moves the file into it. You can choose where to put the folder.')), ok: tr('Next') },
  { k: 'trash', at: 'trash', side: 'top right', t: tr('Delete'), say: tr('The file isn’t deleted yet. It’s collected in files to delete.'), hint: tr('Drag the picture onto Delete, or press Delete'), key: 'trash' },
  { k: 'stop', at: 'stop', side: 'bottom right', t: tr('Home'), say: tr('The files you chose to delete are waiting on the home screen.'), hint: tr('Press Home') },
  { k: 'bin', at: 'bin', side: 'top', t: tr('To delete|Files to delete'), say: tr('Look over the files here once more before you delete them.'), hint: tr('Open the files to delete') },
  { k: 'erase', at: 'erase', side: 'top', t: tr('Deleting files'), say: tr('Files go to the Recycle Bin only when you press this button.'), hint: tr('Press Delete') },
  { k: 'next', at: '', side: '', t: tr('End of the tutorial'), say: tr('You can see it again in Settings.'), ok: tr('Sort my files') },
], ph: [ // On a phone the picture itself is swiped in four directions, and folders are albums
  { k: 'next', at: 'card', t: tr('How sorting works'), say: tr('Look at the file in the middle and choose what to do with it. We’ll go through each button with example files.'), ok: tr('Start') },
  { k: 'hold', at: 'hold', side: 'top', t: tr('Keep'), say: tr('For files you can’t decide on yet. They come back after the rest are sorted.'), hint: tr('Swipe the picture left, or tap Keep') },
  { k: 'unhold', at: 'unhold', side: 'bottom', t: tr('Kept files'), say: tr('You can also bring a kept file back right away.'), hint: tr('Tap Kept at the top') },
  { k: 'later', at: 'later', side: 'top', t: tr('Skip'), say: tr('Moves on to the next file without deciding. Skipped files go to the end.'), hint: tr('Swipe the picture right, or tap Skip') },
  { k: 'put', at: 'folder', side: 'top', t: tr('Add to folder'), say: tr('The file goes into the folder you choose. Folders are saved as albums in the Photos app.'), hint: tr('Swipe the picture down, or tap the folder') },
  { k: 'undo', at: 'undo', side: 'bottom', t: tr('Undo'), say: tr('Takes back what you just did. Press it again to go back further.'), hint: tr('Tap Undo') },
  { k: 'next', at: 'folders', side: 'top', t: tr('All folders'), say: tr('Shows every folder. You can make a new one here too.'), ok: tr('Next') },
  { k: 'trash', at: 'trash', side: 'top', t: tr('Delete'), say: tr('The file isn’t deleted yet. It’s collected in files to delete.'), hint: tr('Swipe the picture up, or tap Delete') },
  { k: 'stop', at: 'stop', side: 'bottom', t: tr('Home'), say: tr('The files you chose to delete are waiting on the home screen.'), hint: tr('Tap the home button') },
  { k: 'bin', at: 'bin', side: 'top', t: tr('To delete|Files to delete'), say: tr('Look over the files here once more before you delete them.'), hint: tr('Open the files to delete') },
  { k: 'erase', at: 'erase', side: 'top', t: tr('Deleting files'), say: tr('Files are deleted only when you press this button. Deleted photos stay in Recently Deleted in the Photos app for 30 days.'), hint: tr('Tap Delete') },
  { k: 'next', at: '', side: '', t: tr('End of the tutorial'), say: tr('You can see it again in Settings.'), ok: tr('Sort my files') },
] })), TOUR = () => (PH ? TOURS.ph : TOURS.pc);
const PULLS = { hold: [-96, 0], later: [96, 0], put: [0, 52], trash: [-64, 46] }, PULLS2 = { hold: [-104, 0], later: [104, 0], put: [0, 92], trash: [0, -92] }, step1 = () => TOUR()[S.tour?.i]?.k; // PULLS2: on a phone
const box1 = () => (PH && groups.includes(S.g) ? S.g : groups[0]); // The folder the example goes into. On a phone a swipe down means the suggested one.
function sway() { // The card leans toward where it should go. 0 to 1
  const T = S.tour; if (!T || T.busy || S.pull || still || now < T.t) return 0; const k = (now - T.t) % 2400 / 1300; return k > 1 ? 0 : soft(0, 1, Math.sin(Math.PI * k));
}
const hint1 = () => (S.tour && !S.tour.busy && (still && !S.pull || sway() > .5) && PULLS[step1()] ? step1() : ''); // The button to ink now

/* ---------- Example files ---------- */
const DEMO = { '-9011': 'sea', '-9012': 'hill', '-9013': 'dune', '-9014': 'night', '-9021': 'hill', '-9022': 'dune' }; // The images are in load. fetchIm reads them by number. Recent files count down from -1, so these start far below.
function demoIn() { // Puts the user's files and folders away and lays out the examples
  if (PH) Object.assign(DEMO, { '-9011': 'dune', '-9012': 'sea', '-9013': 'hill' }); // In the order of the slabs in the logo, as they turn into these on the first run
  flush(); S.mixed = null; S.demo = { items: items.splice(0), groups: groups.splice(0), past: S.past, src: S.src, mode: S.mode }; S.demo.groups.forEach(g => g.el.remove()); Object.assign(S, { past: [], src: null, mode: 'one' });
  const s = srcs[0]?.id ?? 0, t = nowLocal(), folder = (id, name) => { const g = mark({ id, name, m: [], n: 0 }); groups.push(g); byId[id] = g; }, file = (id, k, n, day, o = {}) => { const p = Object.assign(make({ id, k, t: t - day * DAY, x: true, z: o.z || 2.4e6, w: 1520, h: 1060, sp: [{ s, d: '', n, f: id }], ...o }), { demo: true, g: o.g || null, seq: o.g ? 1 : 0 }); items.push(p); byItem.set(id, p); };
  folder(-101, tr('Trips')); folder(-102, tr('Note|Notes')); file(-9011, 'photo', 'sea.jpg', 1); file(-9012, 'photo', 'hill.jpg', 2); file(-9015, 'memo', '', 3, { b: tr('Groceries\nMilk\nEggs\nBread\nApples'), z: 40 }); file(-9013, 'photo', 'dune.jpg', 4); file(-9014, 'photo', 'night.jpg', 5);
  file(-9021, 'photo', 'hill 2.jpg', 30, { g: -101 }); file(-9022, 'photo', 'dune 2.jpg', 31, { g: -101 }); file(-9023, 'memo', '', 32, { b: tr('Packing list\nCharger\nUmbrella\nSunscreen'), z: 40, g: -102 });
}
function demoOut() { // Brings everything back as it was
  const o = S.demo; S.mixed = null; items.splice(0).forEach(p => { byItem.delete(p.id); touched.delete(p); }); for (const p of o.items) items.push(p); /* One by one: with very many, passing them all at once fails */ S.demo = null; groups.splice(0, groups.length, ...o.groups).forEach(g => { g.el.remove(); delete byId[g.id]; });
  groups.forEach(g => { tags.append(g.el); g.geo = g.gf = g.in = null; g.la = 0; }); Object.assign(S, { past: o.past, src: o.src, mode: o.mode }); if (o.raw) take(o.raw);
}

/* ---------- Speech bubble ---------- */
let say1 = null, ring1 = null;
const unsay = () => { for (const e of [say1, ring1]) if (e) { e.classList.add('off'); setTimeout(() => e.remove(), 180); } say1 = ring1 = null; };
function spot0(at) { // Where the thing being explained is: x, y, width, height
  if (at === 'card') { const g = S.p?.cur, c = g && project(g.p); return c && { x: c.x + g.w * c.k * .26, y: c.y + g.h * c.k * .06, w: 0, h: 0 }; } if (at === 'kept') { const r = S.rail; return r && { x: r.x - 6, y: r.at - 6, w: r.w + 12, h: r.end - r.at + 12 }; } if (at === 'folder') { const g = box1()?.geo; return g && { x: g.x - g.w / 2 - 5, y: g.y - g.h - 5, w: g.w + 10, h: g.h + 10 }; }
  const e = at && $(`[data-do=${at}]`, ui); if (!e) return null; const o = stage.getBoundingClientRect(), r = e.getBoundingClientRect(), v = r.height < 24 ? 0 : 5; return { x: r.left - o.left - 5, y: r.top - o.top - v, w: r.width + 10, h: r.height + v * 2, round: true }; // v: a line of text has another line right above it
}
function perch(dt) { // Keeps the bubble next to what it explains. Called every frame.
  const T = S.tour, s = TOUR()[T.i], mid = PH && s.at === 'card'; if (T.busy || $('.sheet', stage)) return; if (!say1) { // mid: between the picture and the folders, as a phone has no room beside the picture
    if (now < T.t - 700 || s.at && !spot0(s.at)) return; const e = say1 = document.createElement('div'); e.className = 'say1'; e.setAttribute('role', 'dialog'); e.setAttribute('aria-label', tr('Tutorial'));
    e.innerHTML = `<i class="tail"></i><small>${T.i + 1} / ${TOUR().length}</small><b>${esc(s.t)}</b><p>${esc(typeof s.say === 'string' ? s.say : s.say())}</p>${s.hint ? `<p class="how1"><span>${esc(s.hint)}</span>${s.key ? kbd(esc(cap(s.key))) : ''}</p>` : ''}<div class="two">${T.i + 1 < TOUR().length ? `<button class="skip1" data-do="untour">${tr('Skip tutorial')}</button>` : ''}${s.ok ? `<button class="btn pri" data-do="next">${esc(s.ok)}</button>` : ''}</div>`; stage.append(e); if (PH) stage.dataset.tour = s.k === 'put' || s.at === 'folders' || mid ? 'folders' : ''; // On a phone the bubble covers the folders in the other steps, so their names go too
    if (s.at && s.at !== 'card') { ring1 = document.createElement('div'); ring1.className = 'ring1'; stage.append(ring1); }
  }
  const w = say1.offsetWidth, h = say1.offsetHeight, r = mid ? { x: W / 2, y: H - dock() - h - 30, w: 0, h: 0 } : s.at ? spot0(s.at) : null, gap = 20, pad = 14; let side = '', x = (W - w) / 2, y = (H - h) * .42; if (s.at && !r) return;
  if (r) { const mx = r.x + r.w / 2, my = r.y + r.h / 2, put = { top: [mx - w / 2, r.y - h - gap], bottom: [mx - w / 2, r.y + r.h + gap], right: [r.x + r.w + gap, my - h / 2], left: [r.x - w - gap, my - h / 2] }, fits = k => (k === 'top' ? put.top[1] > pad : k === 'bottom' ? put.bottom[1] + h < H - pad : k === 'right' ? put.right[0] + w < W - pad : put.left[0] > pad); side = mid ? 'bottom' : s.side.split(' ').find(fits) || s.side.split(' ')[0]; x = clamp(put[side][0], pad, W - w - pad); y = clamp(put[side][1], pad, H - h - pad); const up = side === 'top' || side === 'bottom'; say1.style.setProperty('--tx', clamp(up ? mx - x : my - y, 34, (up ? w : h) - 34).toFixed(1) + 'px'); }
  if (PH && S.view === 'sort') { const k = S.snap || still ? 1 : 1 - Math.exp(-dt / 110), low = side === 'top' || mid, to = [low ? 0 : Math.max(0, y + h + 12 - SAFE.t - 62), low ? Math.max(0, H - dock() - y + (mid ? 8 : -4)) : 0]; T.room = T.room.map((v, i) => { if (Math.abs(v - to[i]) < .5) return to[i]; dirty = 3; return mix(v, to[i], k); }); } // Keeps the picture clear of the bubble
  say1.dataset.side = side; say1.style.translate = `${x.toFixed(1)}px ${y.toFixed(1)}px`; if (ring1 && r) ring1.style.cssText = `left:${r.x.toFixed(1)}px;top:${r.y.toFixed(1)}px;width:${r.w.toFixed(1)}px;height:${r.h.toFixed(1)}px;border-radius:${r.round ? 99 : 24}px`;
}

/* ---------- Moving through it ---------- */
async function erase1() { const L = S.list.filter(p => p.bin), b = $('[data-do=erase]', ui); await eaten(L, b); if (S.demo) change(() => { L.forEach(p => { p.gone = true; }); home(); }, { dur: 640 }); }
const DID = { hold: () => act.hold(), unhold: () => act.unhold(), later: () => act.later(), put: () => put(S.tour.to || box1()), undo: () => act.undo(), trash: () => toss(picked()), stop: () => act.stop(), bin: () => act.bin(), erase: erase1 };
function tried(k, to) { // If it was the right move, do it and go on. to: the folder it was dropped on
  const T = S.tour, s = TOUR()[T?.i]; if (!s) return; if (k === 'untour') return act.untour(); if (T.busy) return back(); if (k === 'enter') k = s.k === 'next' || s.k === 'put' ? s.k : ''; if (k !== s.k) { back(); if (say1) { say1.classList.remove('nudge'); void say1.offsetWidth; say1.classList.add('nudge'); } return; }
  if (T.i + 1 >= TOUR().length) return act.untour(true); T.busy = true; T.to = to && groups.includes(to) ? to : null; unsay(); if (s.k !== 'next') DID[s.k](); setTimeout(() => { if (S.tour !== T) return; T.i++; T.busy = false; T.t = performance.now() + 700; dirty = 3; }, s.k === 'next' ? 160 : still ? 200 : s.k === 'erase' ? 1500 : 950);
}
const drill = then => { demoIn(); S.tour = { i: 0, t: performance.now() + 1500, then, room: [0, 0] }; sorting(); }; // room: what the bubble takes from the picture on a phone, at the top and at the bottom
function tour(then) { // then: what to sort when it's over
  if (S.demo || !S.open) return; hush(); change(() => drill(then), { dur: 780 });
}
act.untour = done => {
  const T = S.tour; if (!T) return; unsay(); hush(); S.tour = null; delete stage.dataset.tour; OPT.tour = SEEN; keepSet('tour', SEEN); change(() => { demoOut(); S.pull = S.drop = null; if (!S.open) { home(); S.view = 'first'; S.fs = 'what'; return draw(); } /* An iPhone shows it before anything is chosen */ T.then && S.loose ? (index(), S.n ? sorting(...T.then) : home()) : home(); }, { dur: 780 }); if (done !== true) toast(tr('You can replay the tutorial in Settings'), true);
};
act.tour = () => tour(S.view === 'sort' ? [S.src] : null); // Show it again from Settings
