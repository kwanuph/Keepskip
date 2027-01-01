
/* Only in the simulator test, for finding out why a tap is missed: shows the last touches on the screen and what they hit */
{
  const box = document.createElement('pre'), L = []; box.style.cssText = 'position:fixed;left:6px;right:6px;top:376px;z-index:9999;pointer-events:none;margin:0;font:9px/10px monospace;color:#c00;white-space:pre-wrap;word-break:break-all'; document.body.append(box);
  const put9 = s => { L.push(s); while (L.length > 13) L.shift(); box.textContent = 'TRACE ' + L.join('\n'); }, n9 = e => (e?.id ? '#' + e.id : e?.tagName || '?') + (e?.className?.baseVal ?? e?.className ? '.' + String(e.className?.baseVal ?? e.className).split(' ').slice(0, 2).join('.') : '');
  for (const t of ['pointerdown', 'pointerup', 'pointercancel', 'touchstart', 'touchend', 'touchcancel', 'click', 'lostpointercapture']) addEventListener(t, e => put9(`${t} ${Math.round(e.timeStamp)} ${n9(e.target)} ${e.pointerType || ''}${e.pointerId ?? ''} b${e.button ?? '-'} ${Math.round(e.clientX ?? e.changedTouches?.[0]?.clientX)},${Math.round(e.clientY ?? e.changedTouches?.[0]?.clientY)} dn${dn ? 1 : 0}${dn?.mv ? 'm' : ''}`), { capture: true, passive: true });
  cv.addEventListener('pointerup', e => { const q = pos(e), f = flags.find(f => f.id === 'video'), m = markAt(q.x, q.y); put9(`= ${S.view}/${S.fs} at ${Math.round(q.x)},${Math.round(q.y)} hits ${m?.id ?? m?.name ?? 'none'} [${[...S.pk]}] video ${Math.round(f.px)},${Math.round(f.py)} k${f.pk1?.toFixed(2)} ${f.tb?.map(Math.round)} W${W} H${H}`); });
  const was9 = console.error; console.error = (...a) => { was9(...a); put9(`! ${a.map(x => x?.stack || x).join(' ')}`.slice(0, 300)); }; put9(`page ${location.hash || AGAIN || 'first'} ${Math.round(performance.now())}ms`);
  addEventListener('error', e => put9(`! ${e.message} ${e.lineno}:${e.colno}`)); addEventListener('unhandledrejection', e => put9(`! ${e.reason?.stack || e.reason}`.slice(0, 200)));
  night.addEventListener('change', () => put9(`night ${night.matches} mode ${mode}`)); setTimeout(() => put9(`start ${W}x${H} night ${night.matches} mode ${mode} ${document.documentElement.dataset.theme}`), 1500);
}
