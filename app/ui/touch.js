/* ---------- Touch ---------- */
// A finger can't hover, right-click or press Esc, and it hides what it presses. So things answer while they're held, holding a file or a folder opens its menu, dialogs are pulled down to close, and a swipe from the left edge goes back.
const byMouse = on => document.documentElement.classList.toggle('mouse', on); byMouse(matchMedia('(hover: hover)').matches); // Without this class, :hover does nothing (see build.mjs)
for (const k of ['pointerdown', 'pointermove']) addEventListener(k, e => byMouse(e.pointerType !== 'touch'), true);
const buzz = (firm = false) => { if (IOS) call('buzz', { firm }).catch(() => {}); }, SPRING = 'cubic-bezier(.32, .72, 0, 1)';
addEventListener('click', e => { if (PH && e.target.closest?.('[role=switch], .pick button, .many1 button')) buzz(); }, true);

/* The color that spreads through glass buttons (drop.js) spreads through the others too, after a quick tap as well. iOS shows :active late or not at all. */
let heldB = null, heldT = 0; const unheld = () => { clearTimeout(heldT); const b = heldB; heldB = null; if (!b) return; b.classList.remove('held'); const e = b.ink; if (e) setTimeout(() => e.classList.add('out'), Math.max(0, 200 - (performance.now() - e.t0))); };
function inked(b, x, y) { // x, y: where the finger landed
  if (heldB !== b || b.ink?.isConnected && !b.ink.matches('.out')) return; b.ink?.remove(); const e = b.ink = document.createElement('ink-1'), i = document.createElement('b'), s = getComputedStyle(b), bare = parseFloat(s.borderTopLeftRadius) < 8; b.classList.add('held', 'held1'); if (s.position === 'static') b.classList.add('held2'); e.ariaHidden = 'true'; e.t0 = performance.now(); if (bare) e.className = 'bare'; if (b.matches('.red, [data-do=trash]')) e.classList.add('red'); e.append(i); b.append(e);
  const r = e.getBoundingClientRect(), dx = x - r.left, dy = y - r.top, far = Math.hypot(Math.max(dx, r.width - dx), Math.max(dy, r.height - dy)) * 1.32 + 8; Object.assign(i.style, { left: dx - far + 'px', top: dy - far + 'px', width: far * 2 + 'px', height: far * 2 + 'px', animationDuration: still ? '1ms' : clamp(360 + r.width * .5, 420, 620) + 'ms' });
  e.addEventListener('transitionend', x => { if (x.target === e) { e.remove(); if (b.ink === e) { b.ink = null; b.classList.remove('held1', 'held2'); } } });
}
addEventListener('touchstart', e => { unheld(); if (!PH || e.touches.length > 1) return; const b = e.target.closest?.('button:not(:disabled, .wet)'); if (b) { const { clientX: x, clientY: y } = e.touches[0]; heldB = b; b.spot = [x, y]; heldT = setTimeout(() => inked(b, x, y), 60); /* A moment later, so that scrolling doesn't set it off */ } }, { capture: true, passive: true });
addEventListener('touchend', e => { if (heldB && !e.touches.length) { inked(heldB, ...heldB.spot); unheld(); } }, true); addEventListener('touchcancel', unheld, true); addEventListener('scroll', unheld, true);
addEventListener('touchmove', e => { if (!heldB) return; const t = e.touches[0], r = heldB.getBoundingClientRect(); if (t.clientX < r.left - 8 || t.clientX > r.right + 8 || t.clientY < r.top - 8 || t.clientY > r.bottom + 8) unheld(); }, { capture: true, passive: true });

/* Holding a file or a folder */
let pressT = 0, holdT = 0;
function pressed(q) { // q: where the finger landed, or nothing once it moves or lifts
  clearTimeout(pressT); clearTimeout(holdT); const mark = (g, p) => { if (S.press !== g) { S.press = g; dirty = 3; } if (S.hovp !== p) { nudge(S.hovp); nudge(p); S.hovp = p; dirty = 3; } }; if (!q) return mark(null, null); if (covers(q.y)) return;
  const g = markAt(q.x, q.y), p = !g && S.view !== 'sort' && S.view !== 'one' && S.view !== 'first' ? under1(q.x, q.y) : null, it = g || (p && !p.g || spread() ? p : null); if (!it) return;
  pressT = setTimeout(() => mark(g, g ? null : p), 50); /* A moment later, so that scrolling doesn't set it off */ if (S.many || S.tour || S.burst || S.view === 'first' || $('.sheet', stage)) return;
  holdT = setTimeout(() => { if (!dn || dn.mv) return; dn = null; tap1 = null; cv.classList.remove('hold'); if (menuAt({ ...q, gap: 22 })) buzz(true); }, 420);
}

/* Lists go a little past their ends and spring back */
let rub = 0; const slack = d => Math.sign(d) * H * (1 - 1 / (Math.abs(d) * .5 / H + 1)), rubbed = () => { cv.style.translate = rub ? `0 ${slack(rub).toFixed(1)}px` : ''; };
function pullList(dx, dy) { // Scrolls with the finger. What the list can't take stretches it.
  if (!PH || !spread() || S.view === 'one' || still) return drift(dx, dy); const back = rub && Math.sign(rub) !== Math.sign(dy) ? Math.sign(dy) * Math.min(Math.abs(dy), Math.abs(rub)) : 0; rub += back; dy -= back; const was = S.scroll; if (dy && !rub) drift(0, dy); if (dy && S.scroll === was) rub += dy; rubbed();
}
function unstretch() { if (!rub) return; const at = slack(rub); rub = 0; rubbed(); cv.animate([{ translate: `0 ${at}px` }, { translate: '0 0' }], { duration: 480, easing: SPRING }); }
const bump = v => { if (PH && !still && spread()) cv.animate([{ translate: '0 0', easing: 'cubic-bezier(.2, .7, .4, 1)' }, { translate: `0 ${clamp(v * 26, -56, 56)}px`, offset: .3, easing: 'cubic-bezier(.4, 0, .2, 1)' }, { translate: '0 0' }], { duration: 460 }); }; // A list that was still moving when it reached its end

/* Pulling a dialog down, and going back from the left edge */
let own2 = null, slideT = 0; const slideUi = (x, ms) => { // Moves the whole screen sideways. What's moved becomes the box its buttons are placed in, so it has to be as large as the screen, and nothing may stay behind afterwards.
  clearTimeout(slideT); stage.classList.add('slid'); for (const e of [cv, ui, tags]) { e.style.transition = ms ? `translate ${ms}ms ${SPRING}` : ''; e.style.translate = x + 'px 0'; } if (ms) slideT = setTimeout(() => { stage.classList.remove('slid'); for (const e of [cv, ui, tags]) e.style.transition = e.style.translate = ''; }, ms + 20);
};
addEventListener('touchstart', e => {
  own2 = null; if (!PH || e.touches.length > 1 || S.tour) return; const t = e.touches[0], s = $$('.sheet', stage).at(-1), card = s && $(':scope > .list', s); let down = !!card && !s.busy && !!$(':scope > .shut', card) && card.contains(e.target) && !e.target.closest('input');
  for (let n = e.target; down && n !== card; n = n.parentNode) if (n.scrollTop > 0) down = false; const edge = t.clientX < 30 && (s ? !!card?.matches('.in2') : spread() && S.view !== 'one' && !S.burst && !!$('.back', ui)); if (down || edge) own2 = { s, card, down, edge, x: t.clientX, y: t.clientY, to: '', on: false, tr: [] };
}, { capture: true, passive: true });
addEventListener('touchmove', e => {
  const g = own2; if (!g) return; const t = e.touches[0], dx = t.clientX - g.x, dy = t.clientY - g.y, far = Math.hypot(dx, dy); if (!g.to) { if (far < 4) return; g.to = g.edge && dx > Math.abs(dy) ? 'back' : g.down && dy > Math.abs(dx) ? 'down' : ''; }
  if (!g.to || !e.cancelable) { if (!g.on) own2 = null; return; } e.preventDefault(); /* From the first move on, or iOS scrolls instead */ if (!g.on) { if (far < 10) return; g.on = true; tap1 = null; unheld(); if (!g.s) { dn = null; S.glide = null; cv.classList.remove('hold'); pressed(); } if (g.card) g.card.style.transition = ''; }
  g.tr.push([e.timeStamp, t.clientX, t.clientY]); while (g.tr.length > 2 && e.timeStamp - g.tr[1][0] >= 90) g.tr.shift(); g.d = Math.max(0, (g.to === 'down' ? dy : dx) - 10);
  if (g.to === 'down') { g.card.style.translate = `0 ${g.d}px`; g.s.style.setProperty('--vo', (1 - g.d / g.card.offsetHeight * .7).toFixed(3)); } else if (!g.s) slideUi(g.d); else g.s.page?.(1 - Math.min(1, g.d / g.card.clientWidth));
}, { capture: true, passive: false });
function ended(e) {
  const g = own2; own2 = null; if (!g?.on) return; if (e.cancelable) e.preventDefault(); const k = g.to === 'down' ? 2 : 1, a = g.tr[0], b = g.tr.at(-1), v = e.timeStamp - b[0] > 90 ? 0 : (b[k] - a[k]) / Math.max(16, b[0] - a[0]), all = g.to === 'down' ? g.card.offsetHeight : W, go = e.type === 'touchend' && (g.d > Math.min(180, all * .36) && v > -.15 || v > .45 && g.d > 16);
  if (g.to === 'down') { if (go) $(':scope > .shut', g.card).click(); if (!g.s.isConnected) return; g.card.style.transition = `translate .4s ${SPRING}`; g.card.style.translate = '0 0'; g.s.style.removeProperty('--vo'); return; }
  if (g.s) return go ? g.s.back() : g.s.page?.(1, true); if (go) $('.back', ui)?.click(); slideUi(0, go ? 320 : 360);
}
addEventListener('touchend', ended, { capture: true, passive: false }); addEventListener('touchcancel', ended, true);

/* A closed dialog slides out the way it came. The dialog itself is gone at once, and a picture of it leaves. */
addEventListener('scroll', e => { if (e.target.nodeType === 1) e.target.was1 = e.target.scrollTop; }, { capture: true, passive: true });
new MutationObserver(L => {
  if (!PH || still) return; const e = L.flatMap(m => [...m.removedNodes]).filter(n => n.matches?.('.sheet:not(.look1, .auto, .busy)')).at(-1); if (!e || $('.sheet.next, .sheet.busy', stage)) return;
  const box = document.createElement('div'), c = e.cloneNode(true), card = c.firstElementChild, own = $$('*', e), L2 = $$('*', c); box.className = stage.className + ' gone1'; box.style.cssText = stage.style.cssText; box.inert = true; box.ariaHidden = 'true'; box.append(c); stage.after(box);
  own.forEach((n, i) => { const m = L2[i]; if (n.was1) m.scrollTop = n.was1; if (n.nodeName === 'INPUT') m.value = n.value; if (n.nodeName === 'CANVAS' && n.width && n.height) m.getContext('2d')?.drawImage(n, 0, 0); });
  card.animate(e.matches('.name1') ? [{ opacity: 1 }, { opacity: 0, translate: '0 -14px' }] : [{ translate: card.style.translate || '0 0' }, { translate: '0 calc(100% + 60px)' }], { duration: e.matches('.name1') ? 180 : 340, easing: SPRING, fill: 'forwards' }).onfinish = () => box.remove();
}).observe(stage, { childList: true });
