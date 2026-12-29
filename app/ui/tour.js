/* ---------- Tutorial ---------- */
// The first time you sort, you try Keep, Skip, a folder and Delete once each on the front file. Only the card moves; nothing is saved.
const TOUR = live(() => [
  ['hold', tr('Drag left to keep'), tr('Set a file aside while you decide')],
  ['later', tr('Drag right to skip'), tr('Sends it to the end and moves on')],
  ['put', tr('Drag onto a folder to add'), tr('You can also make a new folder')],
  ['trash', tr('Drag onto Delete to set for deletion'), tr('You review them once more before originals are deleted')],
]);
const PULLS = { hold: [-96, 0], later: [96, 0], put: [0, 52], trash: [-64, 46] }, step1 = () => TOUR[S.tour?.i]?.[0];
const coach = () => { const [k, t, say] = TOUR[S.tour.i]; return `<div class="coach" role="status"><i>${tr('Tutorial')} ${S.tour.i + 1} / ${TOUR.length}</i><b>${t}</b><span>${say}${kbd(esc(cap(k)))}</span></div>${btn('untour', tr('Skip tutorial'))}`; };
function sway() { // The card leans toward where it should go. 0 to 1
  const T = S.tour; if (!T || T.fly || S.pull || still || now < T.t) return 0; const k = (now - T.t) % 2400 / 1300; return k > 1 ? 0 : soft(0, 1, Math.sin(Math.PI * k));
}
const hint1 = () => { const k = !S.tour ? '' : S.tour.fly || (still || sway() > .5 ? step1() : ''); return k === 'put' && !lead1() && !groups.length ? 'fresh' : k; }; // The button to ink now
function toured(p, cx, cy) { // Where the card goes when you follow along
  const k = S.tour.fly, w = RAIL(), [a, b] = fit(p.asp, w, w * .78); if (k === 'hold') return flat(24 + w / 2, cy, a, b, -.05, { r: 10, s: .32, sb: 16, sy: 8, o: 1e8, ac: 1, th: 5 }); if (k === 'later') return flat(W + w, cy, a * 1.6, b * 1.6, .08, { r: 14, s: .3, sb: 24, sy: 12, o: 1e8, ac: 1 });
  const g = k === 'put' && (lead1() || groups[0] || { geo: { x: S.kx, y: rack().y, h: 60 } }).geo; return g ? flat(g.x, g.y - g.h + b * .55, a * 1.15, b * 1.15, -.03, { r: 12, s: .3, sb: 9, sy: 5, o: 1149, ac: .7 }) : k === 'trash' ? sink(p) : flat(cx, cy + 60, a, b, 0, { r: 12, a: 0, o: 60 });
}
function tried(k) { // If it was the right move, show it and go on
  const T = S.tour; if (!T || T.fly) return; if (k === 'fresh' || k === 'folders') k = 'put'; if (k !== step1()) { back(); const c = $('.coach', ui); if (c) { c.classList.remove('nudge'); void c.offsetWidth; c.classList.add('nudge'); } return; }
  hush(); change(() => { T.fly = k; S.pull = S.drop = null; }, { dur: 560, top: S.p }); if (k === 'trash') eaten([S.p]);
  setTimeout(() => { if (S.tour !== T) return; if (T.i + 1 >= TOUR.length) { act.untour(true); return poured([S.p]); } change(() => { T.fly = null; T.i++; T.t = performance.now() + 900; draw(); }, { dur: 560, top: S.p }); }, still ? 700 : 1050);
}
const toured1 = () => { S.tour = null; OPT.tour = '1'; keepSet('tour', '1'); };
act.untour = done => { if (!S.tour) return; change(() => { toured1(); S.pull = S.drop = null; aim(); draw(); }, { dur: 520 }); if (done === true) toast(tr('You can replay the tutorial in Settings'), true); };
act.tour = () => { // Show it again from Settings
  if (S.n < 3) return; OPT.tour = ''; S.src = null; if (S.view === 'sort') turn('one'); if (S.view === 'sort' && S.q.length > 2) change(() => { S.tour = { i: 0, t: performance.now() + 900 }; S.info = false; draw(); }, { dur: 520 }); else sort(null, S.q.length > 2 || S.view !== 'sort' ? null : S.p);
};
