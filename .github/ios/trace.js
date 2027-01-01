
/* Only in the simulator test, for finding out why a tap is missed: shows the last touches on the screen and what they hit */
{
  const box = document.createElement('pre'), L = (sessionStorage.trace9 || '').split('\n').filter(Boolean); /* Kept when the page opens again */ box.style.cssText = 'position:fixed;left:6px;right:6px;top:376px;z-index:9999;pointer-events:none;margin:0;font:9px/10px monospace;color:#c00;white-space:pre-wrap;word-break:break-all'; document.body.append(box);
  const put9 = s => { L.push(s); while (L.length > 11) L.shift(); sessionStorage.trace9 = L.join('\n'); box.textContent = 'TRACE ' + L.join('\n'); }, n9 = e => (e?.id ? '#' + e.id : e?.tagName || '?') + (e?.className?.baseVal ?? e?.className ? '.' + String(e.className?.baseVal ?? e.className).split(' ').slice(0, 2).join('.') : '');
  for (const t of ['pointerdown', 'pointerup', 'pointercancel', 'touchstart', 'touchend', 'touchcancel', 'click', 'lostpointercapture']) addEventListener(t, e => put9(`${t} ${Math.round(e.timeStamp)}+${Math.round(performance.now() - e.timeStamp)} ${n9(e.target)} ${e.pointerType || ''}${e.pointerId ?? ''} b${e.button ?? '-'} ${Math.round(e.clientX ?? e.changedTouches?.[0]?.clientX)},${Math.round(e.clientY ?? e.changedTouches?.[0]?.clientY)} dn${dn ? 1 : 0}${dn?.mv ? 'm' : ''}`), { capture: true, passive: true });
  cv.addEventListener('pointerup', e => { const q = pos(e), f = flags.find(f => f.id === 'video'), m = markAt(q.x, q.y); put9(`= ${S.view}/${S.fs} at ${Math.round(q.x)},${Math.round(q.y)} hits ${m?.id ?? m?.name ?? 'none'} [${[...S.pk]}] video ${Math.round(f.px)},${Math.round(f.py)} k${f.pk1?.toFixed(2)} ${f.tb?.map(Math.round)} W${W} H${H}`); });
  const was9 = console.error; console.error = (...a) => { was9(...a); put9(`! ${a.map(x => x?.stack || x).join(' ')}`.slice(0, 300)); }; put9(`page ${location.hash || AGAIN || 'first'} ${Math.round(performance.now())}ms`);
  cv.addEventListener('webglcontextlost', () => put9(`graphics lost ${Math.round(performance.now())}`));
  addEventListener('error', e => put9(`! ${e.message} ${e.lineno}:${e.colno}`)); addEventListener('unhandledrejection', e => put9(`! ${e.reason?.stack || e.reason}`.slice(0, 200)));
  night.addEventListener('change', () => put9(`night ${night.matches} mode ${mode}`)); setTimeout(() => put9(`start ${W}x${H} night ${night.matches} mode ${mode} ${document.documentElement.dataset.theme}`), 1500);
  // The small pictures in a sheet stay gray, so this puts the same picture there in other ways and tells how each one is doing
  const pics = document.createElement('pre'); pics.style.cssText = 'position:fixed;left:6px;right:6px;top:110px;z-index:9999;pointer-events:none;margin:0;font:9px/10px monospace;color:#00c;white-space:pre-wrap;word-break:break-all'; document.body.append(pics);
  setInterval(() => {
    const s = $('.sheet', stage), im = s && $('.th img', s); if (!im) return; s.at9 ??= performance.now();
    if (!s.way9) {
      const row = document.createElement('div'), out = document.createElement('div'), u = im.src; s.way9 = {}; row.style.cssText = 'display:flex;gap:6px;height:36px;flex:none'; out.style.cssText = 'position:fixed;left:10px;top:200px;z-index:9999;pointer-events:none'; $('.list', s).append(row); document.body.append(out);
      const way = (n, to, src, set = {}) => { const m = Object.assign(new Image(), set); m.style.cssText = 'width:36px;height:36px;object-fit:cover'; to.append(m); m.src = src; s.way9[n] = m; };
      way('plain', row, u); way('async', row, u, { decoding: 'async' }); way('lazy', row, u, { loading: 'lazy', decoding: 'async' }); way('other', row, u + '?9'); way('own', row, 'load/sea.webp'); way('outside', out, u); fetch(u).then(r => r.blob()).then(b => way('blob', row, URL.createObjectURL(b)), e => put9(`! ${e}`));
    }
    const tell = m => { const r = m.getBoundingClientRect(); return `${m.complete ? 'done' : 'waiting'} ${m.naturalWidth} at ${Math.round(r.left)},${Math.round(r.top)} ${Math.round(r.width)}x${Math.round(r.height)}`; }, c = getComputedStyle(im);
    pics.textContent = `PICS ${Math.round(performance.now() - s.at9)}ms ${im.src} first: ${tell(im)} ${c.display} ${c.visibility} ${c.opacity} ${im.loading} ${im.decoding}; ${Object.entries(s.way9).map(([n, m]) => `${n}: ${tell(m)}`).join('; ')}`;
  }, 500);
}
