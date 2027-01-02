/* ---------- Touch ---------- */
// A finger can't hover, right-click or press Esc, and it hides what it presses. So things answer while they're held, holding a file or a folder opens its menu, dialogs are pulled down to close, and a swipe from the left edge goes back.
const byMouse = on => document.documentElement.classList.toggle('mouse', on); byMouse(matchMedia('(hover: hover)').matches); // Without this class, :hover does nothing (see build.mjs)
for (const k of ['pointerdown', 'pointermove']) addEventListener(k, e => byMouse(e.pointerType !== 'touch'), true);
const buzz = (firm = false) => { if (IOS) call('buzz', { firm }).catch(() => {}); }, SPRING = 'cubic-bezier(.32, .72, 0, 1)';
addEventListener('click', e => { if (PH && e.target.closest?.('[role=switch], .pick button, .many1 button')) buzz(); }, true);

/* The ink that runs through glass buttons under a finger (drop.js) runs through the others too, behind their text, and after a quick tap as well. iOS shows :active late or not at all. */
const blot = () => { // One picture of an ink blot, which then only grows, so it costs nothing while it moves. The same edge and smoke as in drop.js.
  const N = 320, c = document.createElement('canvas'), x = c.getContext('2d'), im = x.createImageData(N, N), { floor, hypot, sin, cos } = Math, step = (a, b, v) => { v = clamp((v - a) / (b - a), 0, 1); return v * v * (3 - 2 * v); }, dir = new Map();
  c.width = c.height = N; const at = (i, j, u, v) => { const k = i * 997 + j; let d = dir.get(k); if (!d) { const a = sin(i * 127.1 + j * 311.7) * 43758.5453, t = 6.28318 * (a - floor(a)); dir.set(k, d = [cos(t), sin(t)]); } return d[0] * u + d[1] * v; }, noi = (x, y) => { const i = floor(x), j = floor(y), u = x - i, v = y - j, a = u * u * u * (u * (u * 6 - 15) + 10), b = v * v * v * (v * (v * 6 - 15) + 10); return .5 + .72 * mix(mix(at(i, j, u, v), at(i + 1, j, u - 1, v), a), mix(at(i, j + 1, u, v - 1), at(i + 1, j + 1, u - 1, v - 1), a), b); };
  for (let j = 0, n = 3; j < N; j++) for (let i = 0; i < N; i++, n += 4) { const X = (i / N * 2 - 1) * 100, Y = (j / N * 2 - 1) * 100, w = noi(X * .024 + 3.1, Y * .024 + 3.1) - .5, z = noi(X * .024 + 17.7, Y * .024 + 17.7) - .5, k = step(0, 45, hypot(X, Y)), p = X + w * 16 * k, q = Y + z * 16 * k, a = p + (noi(p * .062 + 41.3, q * .062 + 8.6) - .5) * 24 * k, b = q + (noi(p * .062 + 23.9, q * .062 + 61.2) - .5) * 24 * k, l = hypot(a, b) + (noi(a * .15 + 5, b * .15 + 5) - .5) * 7, all = 1 - step(57, 65, l), thread = (1 - Math.abs(2 * noi(a * .07 + w * 2 + 9, b * .07 + z * 2 + 9) - 1)) ** 5 * (1 - step(64, 82, l)) * (1 - all); im.data[n - 3] = im.data[n - 2] = 9; im.data[n - 1] = 12; im.data[n] = 255 * clamp(all * mix(.80, .97, step(.2, .62, noi(a * .021 + w, b * .032 + z))) + .5 * thread, 0, 1) * (1 - step(92, 99, hypot(X, Y))); }
  x.putImageData(im, 0, 0); return c.toDataURL();
};
let ink = ''; const inkReady = () => { if (!ink) document.documentElement.style.setProperty('--blot', `url(${ink = blot()})`); }; if (PH) setTimeout(inkReady, 2600); // After the first screen has settled
let heldB = null, heldT = 0; const unheld = () => { clearTimeout(heldT); const b = heldB; heldB = null; if (!b) return; b.classList.remove('held'); const e = b.ink; if (e) setTimeout(() => dry(b, e), Math.max(0, 210 - (performance.now() - e.t0))); };
function dry(b, e) { // Frame by frame, since a CSS transition that starts as a list scrolls can be over at once
  if (b.ink !== e || e.matches('.out')) return; e.classList.add('out'); const t0 = performance.now(), step = () => { if (b.ink !== e) return; const k = still ? 1 : (performance.now() - t0) / 300; if (k >= 1) return dried(b); e.style.opacity = (1 - k) ** 1.6; if (k > .3) for (const n of e.words) n.classList.replace('inked', 'dried'); requestAnimationFrame(step); }; step();
}
function inked(b, x, y) { // x, y: where the finger landed
  if (heldB !== b || b.ink?.isConnected && !b.ink.matches('.out')) return; dried(b); inkReady(); const e = b.ink = document.createElement('ink-1'), i = document.createElement('b'), s = getComputedStyle(b); b.classList.add('held', 'held1'); if (s.position === 'static') b.classList.add('held2'); e.ariaHidden = 'true'; e.t0 = performance.now(); if (parseFloat(s.borderTopLeftRadius) < 8) e.className = 'bare'; e.append(i);
  const words = e.words = [...b.querySelectorAll('*')].filter(n => n.matches('svg') || n.namespaceURI !== 'http://www.w3.org/2000/svg' && [...n.childNodes].some(t => t.nodeType === 3 && t.data.trim())); if ([...b.childNodes].some(t => t.nodeType === 3 && t.data.trim())) words.push(b); const under = b.matches('.ab > button') && b.nextElementSibling; if (under) words.push(under, ...under.querySelectorAll('*')); /* The ink reaches the line below the title too */ b.append(e);
  const r = e.getBoundingClientRect(), dx = x - r.left, dy = y - r.top, far = (Math.hypot(Math.max(dx, r.width - dx), Math.max(dy, r.height - dy)) + 4) / .47, /* The picture is solid up to there */ ms = still ? 1 : clamp(360 + r.width * .5, 420, 620); Object.assign(i.style, { left: dx - far + 'px', top: dy - far + 'px', width: far * 2 + 'px', height: far * 2 + 'px', animationDuration: ms + 'ms', rotate: (x * 7 + y * 13) % 360 + 'deg' });
  for (const n of words) { const q = n.getBoundingClientRect(), d = Math.hypot(x - clamp(x, q.left, q.right), y - clamp(y, q.top, q.bottom)) * .6 + Math.hypot(Math.max(x - q.left, q.right - x), Math.max(y - q.top, q.bottom - y)) * .4; n.style.setProperty('--at', Math.round(Math.max(0, ms * (1 - (1 - Math.min(1, d / (far * .57))) ** (1 / 3)) - 30)) + 'ms'); n.classList.remove('dried'); n.classList.add('inked'); } // Each piece of text turns light as the ink gets to it
}
function dried(b) { const e = b.ink; if (!e) return; b.ink = null; e.remove(); for (const n of e.words) { n.classList.remove('inked', 'dried'); n.style.removeProperty('--at'); } b.classList.remove('held1', 'held2'); }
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
  clearTimeout(slideT); stage.classList.add('slid'); for (const e of [cv, ui, tags]) { e.style.transition = ms ? `translate ${ms}ms ${SPRING}` : ''; e.style.translate = x + 'px 0'; } if (ms) slideT = setTimeout(unslid, ms + 20);
}, unslid = () => { clearTimeout(slideT); stage.classList.remove('slid'); for (const e of [cv, ui, tags]) e.style.transition = e.style.translate = ''; };
function back3(x) { // Goes back, and the photos leave from where the finger let go of them
  const b = $('.back', ui); if (S.many) { b?.click(); return slideUi(0, 360); } /* Only the selection ends, and the list stays */ const by = V.mul(cam.r, x * DD / cam.F), days = $$('.day', tags); unslid(); for (const e of days) e.style.translate = x + 'px 0'; setTimeout(() => days.forEach(e => { e.style.translate = ''; }), 240); /* They fade where they are */
  for (const p of cast) if (p.cur) p.cur = { ...p.cur, p: V.add(p.cur.p, by) }; b?.click();
}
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
  if (g.s) return go ? g.s.back() : g.s.page?.(1, true); go ? back3(g.d) : slideUi(0, 360);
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
