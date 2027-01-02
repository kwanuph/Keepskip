// Draws items that have no image: notes, recordings, documents and files without a preview.
// size(p) is based on a width of 300 (400 for recordings). paint(p, scale) returns a canvas.
const PAGES = (() => {
  const ink = '#17181b', sub = '#5b5e66'; let SYS = 'Pretendard, sans-serif', MEMO = '"Gowun Dodum", sans-serif';
  // If the text has characters the app's Hangul font lacks, all of it uses another font, so one line never mixes two
  const face1 = t => (/[가-힣]/.test(t) || !/[\u00a1-\u1fff\u3040-\u30ff\u3400-\u9fff]/.test(t) ? null : /[\u3040-\u30ff]/.test(t) ? '"Yu Gothic UI", "Hiragino Sans", sans-serif' : /[\u3400-\u9fff]/.test(t) ? (LANG === 'zh-Hant' ? '"Microsoft JhengHei UI", "PingFang TC", sans-serif' : LANG === 'ja' ? '"Yu Gothic UI", "Hiragino Sans", sans-serif' : '"Microsoft YaHei UI", "PingFang SC", sans-serif') : /[\u0250-\u1fff]/.test(t) ? 'system-ui, sans-serif' : 'Wanted, system-ui, sans-serif');
  const dress = p => { const f = face1(`${p.name} ${(p.body || '').slice(0, 1200)}`); SYS = f || 'Pretendard, sans-serif'; MEMO = f || '"Gowun Dodum", sans-serif'; };
  const probe = document.createElement('canvas').getContext('2d');
  const box = (c, x, y, w, h, r, f) => { c.beginPath(); c.roundRect(x, y, w, h, r); c.fillStyle = f; c.fill(); };
  const say = (c, t, x, y, size, weight = 400, f = ink, face = SYS, al = 'left') => { c.font = `${weight} ${size}px ${face}`; c.fillStyle = f; c.textAlign = al; c.fillText(t, x, y); };
  const stroke = (c, pts, w, f) => { c.beginPath(); pts.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y))); c.lineWidth = w; c.strokeStyle = f; c.lineCap = c.lineJoin = 'round'; c.stroke(); };
  function wrap(t, w, size, weight, face, max = 99) { // Wraps at spaces and splits words that are too long
    probe.font = `${weight} ${size}px ${face}`; const wide = s => probe.measureText(s).width, o = []; let l = '';
    for (let k of t.split(/\s+/)) {
      if (l && wide(l + ' ' + k) <= w) { l += ' ' + k; continue; } if (l) o.push(l); l = '';
      while (wide(k) > w) { let n = k.length; while (n > 1 && wide(k.slice(0, n)) > w) n = Math.ceil(n * .8) - (n < 6 ? 1 : 0) || 1; o.push(k.slice(0, n)); k = k.slice(n); if (o.length > max) break; } l = k;
      if (o.length > max) break;
    }
    if (l) o.push(l); if (o.length > max) { o.length = max; o[max - 1] = o[max - 1].replace(/.{1,2}$/, '') + '…'; } return o;
  }
  const tidy = t => t.replace(/^#{1,6}\s+/, '').replace(/^[*-]\s+(?!\[)/, '').replace(/\*\*|__|`/g, '').replace(/!?\[\[?([^\]]*)\]?\](\([^)]*\))?/g, '$1').trim();
  const stem = p => p.name.replace(/\.[^.]+$/, ''), lines = p => (p.body || stem(p)).split('\n').filter(t => t.trim());
  const TICK = /^\s*[-*]\s+\[( |x|X)\]\s*(.*)$/, todo = p => { const L = lines(p), n = L.filter(t => TICK.test(t)).length; return n > 1 && n * 2 >= L.length; }, soft = t => { const m = TICK.exec(t); return m ? `${m[1] === ' ' ? '–' : '✓'} ${tidy(m[2])}` : tidy(t); }; // Drawn as a list if more than half of it is to-dos, otherwise as text
  const note = p => { const o = []; lines(p).slice(0, 24).forEach((t, i) => { if (o.length < 13) wrap(soft(t), 252, i ? 20 : 26, 400, MEMO, i ? 13 - o.length : 3).forEach(l => o.push([l, !i])); }); return o; };
  const list = p => lines(p).slice(0, 11).map(t => { const m = TICK.exec(t); return m ? { on: m[1] !== ' ', t: wrap(tidy(m[2]), 212, 20, 400, SYS, 1)[0] } : { head: true, t: wrap(tidy(t), 252, 24, 600, SYS, 1)[0] }; });
  const more = p => { dress(p); if (todo(p)) return lines(p).length > 11; let n = 0; return lines(p).some((t, i) => { const l = wrap(soft(t), 252, i ? 20 : 26, 400, MEMO); if (!i && l.length > 3) return true; n += l.length; return n > 13; }); }; // Whether the text is too long for the paper
  const COLOR = { PDF: '#d3412f', HWP: '#2a72d8', HWPX: '#2a72d8', DOC: '#2b5fb4', DOCX: '#2b5fb4', XLS: '#1f8a57', XLSX: '#1f8a57', CSV: '#1f8a57', NUMBERS: '#1f8a57', PPT: '#c9512c', PPTX: '#c9512c', KEY: '#c9512c' };
  const badge = (c, t, x, y) => { c.font = `600 14px ${SYS}`; const w = c.measureText(t).width + 16; box(c, x, y, w, 24, 6, COLOR[t] || '#5b5e66'); say(c, t, x + 8, y + 17, 14, 600, '#fff'); return w; };
  const draw = {
    note: { h: p => Math.max(200, 48 + note(p).length * 31 + 22), d(c, p, h) { box(c, 0, 0, 300, h, 0, '#fff3c4'); let y = 24; note(p).forEach(([t, big]) => { y += big ? 32 : 30; say(c, t, 24, y, big ? 26 : 20, 400, big ? '#211c0e' : '#51472d', MEMO); if (big) y += 3; }); } },
    todo: { h: p => 30 + list(p).length * 40 + 16, d(c, p, h) {
      box(c, 0, 0, 300, h, 0, '#fff'); list(p).forEach((r, i) => {
        const y = 58 + i * 40; if (r.head) return say(c, r.t, 24, y, 24, 600);
        if (r.on) { box(c, 24, y - 17, 23, 23, 7, '#15161a'); stroke(c, [[30, y - 5.5], [34.5, y - 1], [42, y - 10]], 2.6, '#fff'); } else { c.beginPath(); c.roundRect(25, y - 16, 21, 21, 6); c.lineWidth = 2; c.strokeStyle = '#b4b7bf'; c.stroke(); }
        say(c, r.t, 60, y + 1, 20, 400, r.on ? '#7c7f88' : ink);
      }); } },
    voice: { h: () => 146, d(c, p, h, o) { // o.dim: playing or paused. A brighter copy is drawn over the part already played.
      box(c, 0, 0, 400, h, 0, '#22242a'); say(c, wrap(stem(p), p.secs ? 290 : 350, 19, 600, SYS, 1)[0], 24, 40, 19, 600, '#fff'); if (p.secs) say(c, mmss(p.secs), 376, 40, 19, 400, '#b9bcc6', SYS, 'right');
      c.beginPath(); c.arc(50, 87, 25, 0, 6.3); c.fillStyle = '#fff'; c.fill(); if (o.on) { box(c, 42, 77, 5.5, 20, 1.5, '#22242a'); box(c, 52.5, 77, 5.5, 20, 1.5, '#22242a'); } else { c.beginPath(); c.moveTo(43.5, 76.5); c.lineTo(61, 87); c.lineTo(43.5, 97.5); c.closePath(); c.fillStyle = c.strokeStyle = '#22242a'; c.lineWidth = 2.5; c.lineJoin = 'round'; c.fill(); c.stroke(); }
      for (let i = 0; i < 40; i++) { const v = Math.max(5, (p.wave?.[i] || 0) * 54); box(c, 94 + i * 7.1, 87 - v / 2, 3.6, v, 1.8, o.dim ? '#5f626d' : '#ff7a5c'); } } }, // Loudness is read once the recording comes to the front
    file: { h: p => (p.kind === 'doc' ? 404 : 225), d(c, p, h) { // The label for documents and files without a preview
      const paper = p.kind === 'doc'; box(c, 0, 0, 300, h, 0, paper ? '#fff' : '#e9ebef'); wrap(stem(p).replace(/_/g, ' '), 244, 25, 600, SYS, paper ? 6 : 3).forEach((l, i) => say(c, l, 28, 58 + i * 34, 25, 600));
      const w = badge(c, p.ext.toUpperCase(), 28, h - 48); say(c, paper ? bytes(p.bytes) : tr('No preview'), 28 + w + 9, h - 31, 16, 500, sub, face1(tr('No preview')) || SYS); } },
  };
  const of = p => (p.kind === 'voice' ? 'voice' : p.kind === 'memo' ? (todo(p) ? 'todo' : 'note') : 'file'), wide = p => (p.kind === 'voice' ? 400 : 300);
  const size = p => { dress(p); return [wide(p), Math.round(draw[of(p)].h(p))]; };
  return { size, tidy, TICK, more, paint(p, k, o = {}) { const [w, h] = size(p), v = document.createElement('canvas'); v.width = Math.round(w * k); v.height = Math.round(h * k); const c = v.getContext('2d'); c.scale(k, k); draw[of(p)].d(c, p, h, o); return v; } };
})();
