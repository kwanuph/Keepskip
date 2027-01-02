/* ---------- Touch ---------- */
// A finger can't hover, right-click or press Esc, and it hides what it presses. So things answer while they're held, holding a file or a folder opens its menu, dialogs are pulled down to close, and a swipe from the left edge goes back.
const byMouse = on => document.documentElement.classList.toggle('mouse', on); byMouse(matchMedia('(hover: hover)').matches); // Without this class, :hover does nothing (see build.mjs)
for (const k of ['pointerdown', 'pointermove']) addEventListener(k, e => byMouse(e.pointerType !== 'touch'), true);
const buzz = (firm = false) => { if (IOS && OPT.buzz === '1') call('buzz', { firm }).catch(() => {}); }, SPRING = 'cubic-bezier(.32, .72, 0, 1)';
addEventListener('click', e => { if (PH && e.target.closest?.('[role=switch], .pick button, .many1 button, [data-lang], .pair button, .menu button')) buzz(); }, true);

/* The ink that runs through glass buttons under a finger (drop.js) runs through the others too, and after a quick tap as well. iOS shows :active late or not at all. */
let heldB = null, heldT = 0; const unheld = () => { clearTimeout(heldT); const b = heldB; heldB = null; if (!b) return; b.classList.remove('held'); const e = b.ink; if (e) setTimeout(() => dry(b, e), Math.max(0, 210 - (performance.now() - e.t0))); };
const slid = () => { const b = heldB, e = b?.ink; heldB = null; clearTimeout(heldT); if (!b) return; b.classList.remove('held'); if (e && !e.out) { e.out = e.cut = performance.now(); e.run(); } }; /* The finger scrolls instead: the ink stops where it is and fades */
const inList = b => { for (let n = b.parentElement; n && n !== stage; n = n.parentElement) { const s = getComputedStyle(n); if (n.scrollHeight > n.clientHeight + 1 && /auto|scroll/.test(s.overflowY) || n.scrollWidth > n.clientWidth + 1 && /auto|scroll/.test(s.overflowX)) return true; } return false; };
const dry = (b, e) => { if (b.ink === e && !e.out) { e.out = performance.now(); e.run(); } }, dried = b => { b.ink?.remove(); b.ink = null; b.classList.remove('held1', 'held2'); };
function inked(b, x, y) { // x, y: where the finger landed. The ink holds a light copy of the button, so text turns light exactly where the ink is.
  if (heldB !== b || b.ink?.isConnected && !b.ink.out) return; dried(b); const e = document.createElement('ink-1'), s = getComputedStyle(b), under = b.matches('.ab > button') && b.nextElementSibling; /* The ink reaches the line below the title too */ e.ariaHidden = 'true'; e.inert = true; if (parseFloat(s.borderTopLeftRadius) < 8) e.className = 'bare';
  const L = [b, under].filter(Boolean).map(n => { const c = n.cloneNode(true), own = $$('canvas', n); for (const q of [c, ...$$('*', c)]) for (const k of Object.keys(q.dataset)) q.removeAttribute('data-' + k); $$('canvas', c).forEach((q, i) => { if (own[i].width) q.getContext('2d')?.drawImage(own[i], 0, 0); }); c.classList.add('lit1'); return [n, c]; }); b.classList.add('held', 'held1'); if (s.position === 'static') b.classList.add('held2'); b.ink = e; b.append(e);
  const r = e.getBoundingClientRect(), z = r.width / e.offsetWidth || 1; for (const [n, c] of L) { const q = n.getBoundingClientRect(); Object.assign(c.style, { left: (q.left - r.left) / z + 'px', top: (q.top - r.top) / z + 'px', width: n.offsetWidth + 'px', height: n.offsetHeight + 'px' }); e.append(c); }
  const w = r.width / z, h = r.height / z, dx = (x - r.left) / z, dy = (y - r.top) / z, end = Math.hypot(Math.max(dx, w - dx), Math.max(dy, h - dy)), ms = still ? 1 : clamp(380 + w * .5, 440, 640), t0 = e.t0 = performance.now(); let on = false;
  const step = () => { if (b.ink !== e) return; const t = performance.now(); if (e.cut) { const a = still ? 1 : (t - e.cut) / 150; if (a >= 1) return dried(b); e.style.opacity = 1 - a; return requestAnimationFrame(step); } const k = Math.min(1, (t - t0) / ms), o = e.out ? (still ? 1 : (t - e.out) / 420) : 0; if (o >= 1) return dried(b); const R = 7 + (end * 1.22 + 12) * (1 - (1 - k) ** 3), d = 3 + R * .12, C = end * 1.4 * (1 - (1 - o) ** 1.8); e.style.webkitMaskImage = e.style.maskImage = `radial-gradient(circle at ${dx}px ${dy}px, ${o ? `#0000 ${(C * .68 - 4).toFixed(1)}px, #000 ${C.toFixed(1)}px, ` : ''}#000 ${Math.max(R - d, C).toFixed(1)}px, #0000 ${Math.max(R, C + 1).toFixed(1)}px)`; if (k < 1 || e.out) requestAnimationFrame(step); else on = false; }; // Frame by frame, since a CSS transition that starts as a list scrolls can be over at once
  e.run = () => { if (!on) { on = true; step(); } }; e.run();
}
addEventListener('touchstart', e => { unheld(); if (!PH || e.touches.length > 1) return; const b = e.target.closest?.('button:not(:disabled, .wet)'); if (b) { const { clientX: x, clientY: y } = e.touches[0]; heldB = b; b.spot = [x, y]; b.slides = inList(b); heldT = setTimeout(() => inked(b, x, y), b.slides ? 120 : 60); /* A moment later, so that scrolling doesn't set it off */ } }, { capture: true, passive: true });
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

/* What's gone from the screen leaves a picture behind, which nothing can press */
function shade(e) {
  const box = document.createElement('div'), c = e.cloneNode(true), own = $$('*', e), L2 = $$('*', c); box.className = stage.className + ' gone1'; box.style.cssText = stage.style.cssText; box.inert = true; box.ariaHidden = 'true'; box.append(c); stage.after(box);
  own.forEach((n, i) => { const m = L2[i]; if (n.was1) m.scrollTop = n.was1; if (n.nodeName === 'INPUT') m.value = n.value; if (n.nodeName === 'CANVAS' && n.width && n.height) m.getContext('2d')?.drawImage(n, 0, 0); }); return [box, c];
}
/* From one screen to the next: buttons that aren't on the next one fade, new ones swell in their place one after another, and those on both stay */
let scene1 = ''; const parts = root => { const L = [], go = e => { for (const c of e.children) c.matches('.foot, .cw, .tabs, .go2, .acts, .keys, .low2, .tub.slim') ? go(c) : L.push(c); }; go(root); return L; };
function leaving(key) { // Called before the screen is drawn again. Returns what to do afterwards.
  const was = scene1, none = () => {}; scene1 = key; if (!PH || still || !was || was === key || stage.matches('.slid, .wait') || skip1) return none; const mark = e => { const r = e.getBoundingClientRect(); return { k: `${e.dataset.do || e.className}|${e.textContent}`, x: r.left, y: r.top, w: r.width, h: r.height }; }, old = parts(ui).map(mark); if (!old.length) return none; const [box, c] = shade(ui), L = parts(c);
  return () => {
    let i = 0; const same = new Set(); for (const e of parts(ui)) { const m = mark(e), j = old.findIndex((o, j) => !same.has(j) && o.k === m.k && Math.abs(o.x - m.x) + Math.abs(o.y - m.y) + Math.abs(o.w - m.w) + Math.abs(o.h - m.h) < 2); if (j >= 0) { same.add(j); continue; } if (!m.w || getComputedStyle(e).animationName !== 'none') continue; const drop = e.matches(WELL); e.animate(drop ? { opacity: [0, 1], scale: [.78, 1] } : { opacity: [0, 1] }, { id: 'in1', duration: drop ? 420 : 260, delay: 40 + Math.min(i++, 6) * 24, easing: drop ? 'cubic-bezier(.3, 1.5, .5, 1)' : 'ease-out', fill: 'backwards' }); }
    same.forEach(j => { L[j].style.visibility = 'hidden'; }); L.forEach((e, j) => { if (!same.has(j) && e.matches(WELL)) e.animate({ scale: [1, .9] }, { duration: 170, easing: 'ease-in', fill: 'forwards' }); }); c.animate({ opacity: [1, 0] }, { duration: 190, easing: 'ease-out', fill: 'forwards' }).onfinish = () => box.remove();
  };
}

/* A closed dialog slides out the way it came. The dialog itself is gone at once, and a picture of it leaves. */
addEventListener('scroll', e => { if (e.target.nodeType === 1) e.target.was1 = e.target.scrollTop; }, { capture: true, passive: true });
new MutationObserver(L => {
  if (!PH || still) return; const e = L.flatMap(m => [...m.removedNodes]).filter(n => n.matches?.('.sheet:not(.look1, .auto, .busy)')).at(-1); if (!e || $('.sheet.next, .sheet.busy', stage)) return;
  const [box, c] = shade(e), card = c.firstElementChild;
  card.animate(e.matches('.name1') ? [{ opacity: 1 }, { opacity: 0, translate: '0 -14px' }] : [{ translate: card.style.translate || '0 0' }, { translate: '0 calc(100% + 60px)' }], { duration: e.matches('.name1') ? 180 : 340, easing: SPRING, fill: 'forwards' }).onfinish = () => box.remove();
}).observe(stage, { childList: true });
