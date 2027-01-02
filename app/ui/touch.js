/* ---------- Touch ---------- */
// A finger can't hover, right-click or press Esc, and it hides what it presses. So things answer while they're held, holding a file or a folder opens its menu, dialogs are pulled down to close, and a swipe from the left edge goes back.
const byMouse = on => document.documentElement.classList.toggle('mouse', on); byMouse(matchMedia('(hover: hover)').matches); // Without this class, :hover does nothing (see build.mjs)
for (const k of ['pointerdown', 'pointermove']) addEventListener(k, e => byMouse(e.pointerType !== 'touch'), true);
const buzz = (firm = false) => { if (IOS && OPT.buzz === '1') call('buzz', { firm }).catch(() => {}); }, SPRING = 'cubic-bezier(.32, .72, 0, 1)';
addEventListener('click', e => { if (PH && e.target.closest?.('[role=switch], .pick button, .many1 button, [data-lang], .pair button, .menu button')) buzz(); }, true);

/* The ink that runs through glass buttons under a finger (drop.js) runs through the others too, and after a quick tap as well. iOS shows :active late or not at all. */
const WET = new Set(); let wetT = 0; // WET: the inks that are on the move. b: the button, e: the ink, bt and wt: seconds it has run and thinned out
const BLOT = 1.3, blot1 = new Image(); setTimeout(() => { // A drop with a soft uneven front, drawn once and then only made larger. Its radius is 1 / BLOT of half the picture.
  const n = 256, v = document.createElement('canvas'), c = v.getContext('2d'), im = c.createImageData(n, n); v.width = v.height = n; for (let i = 0; i < n * n; i++) { const x = (i % n - n / 2 + .5) * 2 * BLOT / n, y = ((i / n | 0) - n / 2 + .5) * 2 * BLOT / n, a = Math.atan2(y, x), R = 1 + .07 * Math.sin(a * 2 + .6) + .055 * Math.sin(a * 3 + 2.1) + .035 * Math.sin(a * 5 + 4) + .02 * Math.sin(a * 9 + 1); im.data[i * 4 + 3] = 255 * (1 - soft(R - .3, R, Math.hypot(x, y))); }
  c.putImageData(im, 0, 0); blot1.src = v.toDataURL(); document.documentElement.style.setProperty('--blot', `url(${blot1.src})`);
});
let heldB = null, heldT = 0; const unheld = () => { clearTimeout(heldT); const b = heldB; heldB = null; if (!b) return; b.classList.remove('held'); if (b.ink) b.ink.out = true; };
const slid = () => { const b = heldB, o = b?.ink; heldB = null; clearTimeout(heldT); if (!b) return; b.classList.remove('held'); if (o && !o.out) o.cut = performance.now(); }; /* The finger scrolls instead: the ink stops where it is and fades */
const inList = b => { for (let n = b.parentElement; n && n !== stage; n = n.parentElement) { const s = getComputedStyle(n); if (n.scrollHeight > n.clientHeight + 1 && /auto|scroll/.test(s.overflowY) || n.scrollWidth > n.clientWidth + 1 && /auto|scroll/.test(s.overflowX)) return true; } return false; };
const dried = o => { WET.delete(o); o.e.remove(); if (o.b.ink === o) o.b.ink = null; if (![...WET].some(q => q.b === o.b)) o.b.classList.remove('held1', 'held2'); }, who1 = b => b.className.replace(/\b(held\d?|wet)\b/g, '').trim() + JSON.stringify({ ...b.dataset });
function pour1(o) { // Puts the ink into its button, with a light copy of the button in it, so text turns light exactly where the ink is
  const { b, e } = o, s = getComputedStyle(b), under = b.matches('.ab > button') && b.nextElementSibling, box = e.firstChild; /* The ink reaches the line below the title too */ e.className = parseFloat(s.borderTopLeftRadius) < 8 ? 'bare' : ''; o.who = who1(b); b.ink = o;
  const L = [b, under].filter(Boolean).map(n => { const c = n.cloneNode(true), own = $$('canvas', n); $$('canvas', c).forEach((q, i) => { if (own[i].width) q.getContext('2d')?.drawImage(own[i], 0, 0); }); $$('ink-1', c).forEach(q => q.remove()); for (const q of [c, ...$$('*', c)]) for (const k of Object.keys(q.dataset)) q.removeAttribute('data-' + k); c.classList.remove('held', 'held1', 'held2'); c.classList.add('lit1'); return [n, c]; });
  b.classList.add('held1'); if (s.position === 'static') b.classList.add('held2'); b.append(e); const r = e.getBoundingClientRect(), z1 = r.width / e.offsetWidth || 1, z = Math.abs(z1 - 1) < .02 ? 1 : z1; /* offsetWidth is rounded */ box.replaceChildren(...L.map(([n, c]) => { const q = n.getBoundingClientRect(); Object.assign(c.style, { left: (q.left - r.left) / z + 'px', top: (q.top - r.top) / z + 'px', width: q.width / z + 'px', height: q.height / z + 'px' }); return c; })); return [r, z];
}
function inked(b, x, y) { // x, y: where the finger landed. What's left of the last tap's ink thins out under the new one.
  if (heldB !== b || b.ink && !b.ink.out && !b.ink.cut) return; const e = document.createElement('ink-1'); e.ariaHidden = 'true'; e.inert = true; e.append(document.createElement('div')); const o = { b, e, bt: still ? 9 : 0, wt: 0, out: false, cut: 0, was: performance.now() }; for (const q of [...WET].filter(q => q.b === b).slice(0, -1)) dried(q);
  const [r, z] = pour1(o), w = r.width / z, h = r.height / z; b.classList.add('held'); o.x = (x - r.left) / z; o.y = (y - r.top) / z; o.at = [r.left + r.width / 2, r.top + r.height / 2]; o.end = Math.hypot(Math.max(o.x, w - o.x), Math.max(o.y, h - o.y)); o.secs = INK.secs(w) * (b.slides ? .78 : 1); /* It starts a moment later in a list, so it's quicker there */ WET.add(o); show4(o); wetT ||= requestAnimationFrame(run4);
}
function show4(o) {
  const { e, x, y, end } = o, s = 2 * BLOT * (7 + end * INK.far * INK.run(o.bt / o.secs)), p = o.wt / INK.THIN, box = e.firstChild.style; box.webkitMaskSize = box.maskSize = `${s.toFixed(1)}px ${s.toFixed(1)}px`; box.webkitMaskPosition = box.maskPosition = `${(x - s / 2).toFixed(1)}px ${(y - s / 2).toFixed(1)}px`;
  if (p > 0) e.style.webkitMaskImage = e.style.maskImage = `radial-gradient(circle ${end.toFixed(1)}px at ${x.toFixed(1)}px ${y.toFixed(1)}px, ${[0, .2, .4, .6, .8, 1].map(q => `rgb(0 0 0 / ${(still ? 1 - p : INK.left(p, q)).toFixed(3)}) ${q * 100}%`).join(', ')})`;
}
function run4(t) { // Frame by frame, since a CSS transition that starts as a list scrolls can be over at once. It keeps to the clock even when frames come late.
  wetT = 0; for (const o of [...WET]) { const dt = clamp(t - o.was, 0, 64) / 1000; o.was = t; if (!o.b.isConnected) { dried(o); continue; } if (o.cut) { const a = (t - o.cut) / 150; if (a >= 1) dried(o); else o.e.style.opacity = 1 - Math.max(0, a); continue; } o.bt += dt; if (o.out && o.bt >= o.secs * INK.FULL) o.wt += dt; if (o.wt >= INK.THIN) dried(o); else show4(o); }
  if (WET.size) wetT = requestAnimationFrame(run4);
}
new MutationObserver(() => { // A button that was drawn again keeps its ink
  for (const o of WET) { if (o.b.isConnected) continue; const near = b => { const r = b.getBoundingClientRect(); return Math.hypot(r.left + r.width / 2 - o.at[0], r.top + r.height / 2 - o.at[1]); }, b = $$('button', stage).filter(b => who1(b) === o.who && !b.disabled).map(b => [near(b), b]).filter(v => v[0] < 60).sort((p, q) => p[0] - q[0])[0]?.[1]; if (!b) continue; if (heldB === o.b) { heldB = b; b.spot = o.b.spot; b.slides = o.b.slides; } o.b = b; pour1(o); }
}).observe(stage, { childList: true, subtree: true });
addEventListener('touchstart', e => { unheld(); if (!PH || e.touches.length > 1) return; const b = e.target.closest?.('button:not(:disabled, .wet)'); if (b) { const { clientX: x, clientY: y } = e.touches[0]; heldB = b; b.spot = [x, y]; b.slides = inList(b); if (b.slides) heldT = setTimeout(() => inked(b, x, y), 70); else inked(b, x, y); /* In a list, a moment later, so that scrolling doesn't set it off */ } }, { capture: true, passive: true });
addEventListener('touchend', e => { if (heldB && !e.touches.length) { inked(heldB, ...heldB.spot); unheld(); } }, true); addEventListener('touchcancel', slid, true); addEventListener('scroll', slid, true);
addEventListener('touchmove', e => { if (!heldB) return; const t = e.touches[0], r = heldB.getBoundingClientRect(); if (heldB.slides && Math.hypot(t.clientX - heldB.spot[0], t.clientY - heldB.spot[1]) > 8) slid(); else if (t.clientX < r.left - 8 || t.clientX > r.right + 8 || t.clientY < r.top - 8 || t.clientY > r.bottom + 8) unheld(); }, { capture: true, passive: true });

/* Holding a file or a folder */
let pressT = 0, holdT = 0;
function pressed(q) { // q: where the finger landed, or nothing once it moves or lifts
  clearTimeout(pressT); clearTimeout(holdT); const mark = (g, p) => { if (S.press !== g) { S.press = g; dirty = 3; } if (S.hovp !== p) { nudge(S.hovp); nudge(p); S.hovp = p; dirty = 3; } }; if (!q) return mark(null, null); if (covers(q.y)) return;
  const g = markAt(q.x, q.y), p = !g && (S.view !== 'sort' || S.burst) && S.view !== 'one' && S.view !== 'first' ? under1(q.x, q.y) : null, it = g || (p && !p.g || spread() || S.burst ? p : null); if (!it) return;
  pressT = setTimeout(() => mark(g, g ? null : p), 50); /* A moment later, so that scrolling doesn't set it off */ if (S.many || S.tour || S.view === 'first' || $('.sheet', stage)) return;
  holdT = setTimeout(() => { if (!dn || dn.mv || (S.burst ? !p?.bx || !peer1(p.ref || p) : !menuAt({ ...q, gap: 22 }))) return; dn = null; taps1.clear(); cv.classList.remove('hold'); if (S.burst) { pressed(); enlarge(p); } buzz(true); }, 420); // A shot of a burst opens, so it can be looked at before choosing
}

/* Lists go a little past their ends and spring back */
let rub = 0; const slack = d => Math.sign(d) * H * (1 - 1 / (Math.abs(d) * .5 / H + 1)), rubbed = () => { cv.style.translate = rub ? `0 ${slack(rub).toFixed(1)}px` : ''; };
function pullList(dx, dy) { // Scrolls with the finger. What the list can't take stretches it.
  if (!PH || !spread() || S.view === 'one' || still) return drift(dx, dy); const back = rub && Math.sign(rub) !== Math.sign(dy) ? Math.sign(dy) * Math.min(Math.abs(dy), Math.abs(rub)) : 0; rub += back; dy -= back; const was = S.scroll; if (dy && !rub) drift(0, dy); if (dy && S.scroll === was) rub += dy; rubbed();
}
function unstretch() { if (!rub) return; const at = slack(rub); rub = 0; rubbed(); cv.animate([{ translate: `0 ${at}px` }, { translate: '0 0' }], { duration: 480, easing: SPRING }); }
const bump = v => { if (PH && !still && spread()) cv.animate([{ translate: '0 0', easing: 'cubic-bezier(.2, .7, .4, 1)' }, { translate: `0 ${clamp(v * 26, -56, 56)}px`, offset: .3, easing: 'cubic-bezier(.4, 0, .2, 1)' }, { translate: '0 0' }], { duration: 460 }); }; // A list that was still moving when it reached its end

/* Pulling a dialog down, and going back from the left edge */
let own2 = null, slideT = 0, skip1 = false; /* skip1: the old screen already left with the finger */ const slideUi = (x, ms) => { // Moves the whole screen sideways. What's moved becomes the box its buttons are placed in, so it has to be as large as the screen, and nothing may stay behind afterwards.
  clearTimeout(slideT); stage.classList.add('slid'); for (const e of [cv, ui, tags]) { e.style.transition = ms ? `translate ${ms}ms ${SPRING}` : ''; e.style.translate = x + 'px 0'; } if (ms) slideT = setTimeout(unslid, ms + 20);
}, unslid = () => { clearTimeout(slideT); stage.classList.remove('slid'); for (const e of [cv, ui, tags]) e.style.transition = e.style.translate = ''; };
function back3(x) { // Goes back, and the photos leave from where the finger let go of them
  const b = $('.back', ui); if (S.many) { b?.click(); return slideUi(0, 360); } /* Only the selection ends, and the list stays */ const by = V.mul(cam.r, x * DD / cam.F), days = $$('.day', tags); unslid(); for (const e of days) e.style.translate = x + 'px 0'; setTimeout(() => days.forEach(e => { e.style.translate = ''; }), 240); /* They fade where they are */
  for (const p of cast) if (p.cur) p.cur = { ...p.cur, p: V.add(p.cur.p, by) }; skip1 = true; b?.click(); skip1 = false;
}
addEventListener('touchstart', e => {
  if (own2?.on) return; /* Another finger doesn't let go of what the first one is moving */ own2 = null; if (!PH || e.touches.length > 1 || S.tour) return; const t = e.touches[0], s = $$('.sheet', stage).at(-1), card = s && $(':scope > .list', s); let down = !!card && !s.busy && !!$(':scope > .shut', card) && card.contains(e.target) && !e.target.closest('input');
  for (let n = e.target; down && n !== card; n = n.parentNode) if (n.scrollTop > 0) down = false; const edge = t.clientX < 30 && (s ? !!card?.matches('.in2') : spread() && S.view !== 'one' && !S.burst && !!$('.back', ui)); if (down || edge) own2 = { s, card, down, edge, x: t.clientX, y: t.clientY, to: '', on: false, tr: [] };
}, { capture: true, passive: true });
addEventListener('touchmove', e => {
  const g = own2; if (!g) return; const t = e.touches[0], dx = t.clientX - g.x, dy = t.clientY - g.y, far = Math.hypot(dx, dy); if (!g.to) { if (far < 4) return; g.to = g.edge && dx > Math.abs(dy) ? 'back' : g.down && dy > Math.abs(dx) ? 'down' : ''; }
  if (!g.to || !e.cancelable) { if (!g.on) own2 = null; return; } e.preventDefault(); /* From the first move on, or iOS scrolls instead */ if (!g.on) { if (far < 10) return; g.on = true; taps1.clear(); unheld(); if (!g.s) { dn = null; S.glide = null; cv.classList.remove('hold'); pressed(); } if (g.card) g.card.style.transition = ''; }
  g.tr.push([e.timeStamp, t.clientX, t.clientY]); while (g.tr.length > 2 && e.timeStamp - g.tr[1][0] >= 90) g.tr.shift(); g.d = Math.max(0, (g.to === 'down' ? dy : dx) - 10);
  if (g.to === 'down') { g.card.style.translate = `0 ${g.d}px`; g.s.style.setProperty('--vo', (1 - g.d / g.card.offsetHeight * .7).toFixed(3)); } else if (!g.s) slideUi(g.d); else g.s.page?.(1 - Math.min(1, g.d / g.card.clientWidth));
}, { capture: true, passive: false });
function ended(e) {
  const g = own2; own2 = null; if (!g?.on) return; if (e.cancelable) e.preventDefault(); const k = g.to === 'down' ? 2 : 1, a = g.tr[0], b = g.tr.at(-1), v = e.timeStamp - b[0] > 90 ? 0 : (b[k] - a[k]) / Math.max(16, b[0] - a[0]), all = g.to === 'down' ? g.card.offsetHeight : W, go = e.type === 'touchend' && (g.d > Math.min(180, all * .36) && v > -.15 || v > .45 && g.d > 16);
  if (g.to === 'down') { if (go) $(':scope > .shut', g.card).click(); if (!g.s.isConnected) return; g.card.style.transition = `translate .4s ${SPRING}`; g.card.style.translate = '0 0'; g.s.style.removeProperty('--vo'); return; }
  if (g.s) return go ? g.s.back() : g.s.page?.(1, true); go ? back3(g.d) : slideUi(0, 360);
}
addEventListener('touchend', ended, { capture: true, passive: false }); addEventListener('touchcancel', ended, true);

/* What's gone from the screen stays for a moment as it leaves, where nothing can press it. It's the same elements, so ink that was running through a button runs on. */
const off2 = () => { const box = document.createElement('div'); box.className = stage.className + ' gone1'; box.style.cssText = stage.style.cssText; box.inert = true; box.ariaHidden = 'true'; stage.after(box); return box; }, runny = e => [e, ...$$('button', e)].some(b => DROPS.inky(b) || b.ink && !b.ink.cut);
const close2 = box => { $$('.wet', box).forEach(b => DROPS.dry(b)); box.remove(); }, rolled1 = root => { for (const n of $$('*', root)) if (n.was1) n.scrollTop = n.was1; };
/* From one screen to the next: buttons that aren't on the next one fade, new ones swell in their place one after another, and those on both stay. The one that was pressed stays until its ink has run through it. */
let scene1 = ''; const parts = root => { const L = [], go = e => { for (const c of e.children) c.matches('.foot, .cw, .tabs, .go2, .acts, .keys, .low2, .tub.slim') ? go(c) : L.push(c); }; go(root); return L; };
function leaving(key) { // Called before the screen is drawn again. Returns what to do afterwards.
  const was = scene1, none = () => {}; scene1 = key; if (!PH || still || !was || stage.matches('.slid, .wait') || skip1) return none; const card = $('.card', ui);
  if (was === key) return !card ? none : () => { if ($('.card', ui)) return; const box = off2(); box.append(card); card.animate({ opacity: [1, 0], translate: ['0 0', '0 -8px'] }, { duration: 170, easing: 'ease-in', fill: 'forwards' }).onfinish = () => close2(box); };
  const mark = e => { const r = e.getBoundingClientRect(); return { k: `${e.dataset.do || e.className}|${e.textContent}`, x: r.left, y: r.top, w: r.width, h: r.height }; }, L = parts(ui), old = L.map(mark), kids = [...ui.childNodes], bar1 = bar.hidden ? null : copy2(bar); if (!old.length && !bar1) return none;
  return () => {
    const c = ui.cloneNode(false), box = off2(), same = new Set(), now1 = parts(ui), M = now1.map(mark), fresh = []; now1.forEach((e, i) => { const m = M[i], j = old.findIndex((o, j) => !same.has(j) && o.k === m.k && Math.abs(o.x - m.x) + Math.abs(o.y - m.y) + Math.abs(o.w - m.w) + Math.abs(o.h - m.h) < 2); if (j >= 0) same.add(j); else if (m.w) fresh.push([e, m]); });
    same.forEach(j => { const e = L[j], q = e.cloneNode(true); q.style.visibility = 'hidden'; if (e.parentNode) e.replaceWith(q); else kids[kids.indexOf(e)] = q; }); /* Only keeps the place. The ink goes to the one that's drawn now. */ c.append(...kids); box.append(c); rolled1(c); let ms = 180; const hot = [], cold = [], over = (m, L) => L.some(h => m.x < h.x + h.w && m.x + m.w > h.x && m.y < h.y + h.h && m.y + m.h > h.y);
    L.forEach((e, j) => { if (same.has(j)) return; if (runny(e)) { hot.push(old[j]); ms = 460; e.animate({ opacity: [1, 1, 0], offset: [0, .4, 1] }, { duration: ms, easing: 'ease-in-out', fill: 'forwards' }); } else cold.push(old[j]), e.animate(e.matches(WELL) ? { opacity: [1, 0], scale: [1, .92] } : { opacity: [1, 0] }, { duration: 180, easing: 'ease-out', fill: 'forwards' }); });
    if (bar1 && S.view !== 'find') { box.append(bar1); bar1.animate({ opacity: [1, 0] }, { duration: 180, easing: 'ease-out', fill: 'forwards' }); } setTimeout(() => close2(box), ms);
    let i = 0; for (const [e, m] of fresh) { if (getComputedStyle(e).animationName !== 'none') continue; const drop = e.matches(WELL), wait = over(m, hot) ? 220 : over(m, cold) ? 90 : 20; /* What was there before goes first */ e.animate(drop ? { opacity: [0, 1], scale: [.8, 1] } : { opacity: [0, 1] }, { id: 'in1', duration: drop ? 400 : 240, delay: wait + Math.min(i++, 5) * 16, easing: drop ? 'cubic-bezier(.3, 1.4, .5, 1)' : 'ease-out', fill: 'backwards' }); }
  };
}
const copy2 = e => { const c = e.cloneNode(true), own = $$('canvas, input', e); $$('canvas, input', c).forEach((m, i) => { const n = own[i]; if (n.nodeName === 'INPUT') m.value = n.value; else if (n.width && n.height) m.getContext('2d')?.drawImage(n, 0, 0); }); return c; };

/* A closed dialog slides out the way it came */
addEventListener('scroll', e => { if (e.target.nodeType === 1) e.target.was1 = e.target.scrollTop; }, { capture: true, passive: true });
new MutationObserver(L => {
  if (!PH || still) return; const e = L.flatMap(m => [...m.removedNodes]).filter(n => n.matches?.('.sheet:not(.look1, .auto, .busy)') && !n.isConnected).at(-1); if (!e || $('.sheet.next, .sheet.busy', stage)) return;
  const box = off2(), card = e.firstElementChild; box.append(e); rolled1(e);
  card.animate(e.matches('.name1') ? [{ opacity: 1 }, { opacity: 0, translate: '0 -14px' }] : [{ translate: card.style.translate || '0 0' }, { translate: '0 calc(100% + 60px)' }], { duration: e.matches('.name1') ? 180 : 420, delay: runny(card) ? 70 : 0, easing: SPRING, fill: 'both' }).onfinish = () => close2(box);
}).observe(stage, { childList: true });
