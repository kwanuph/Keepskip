/* ---------- Glass ---------- */
// The front of each box is tinted acrylic on the canvas. It refracts a copy of the frame so far, bending and deepening toward the edges.
const VIEW = `uniform sampler2D uS; uniform vec2 uV; uniform vec3 uG0, uG1;
  vec3 scene(vec2 q){ q = clamp(q, vec2(1.), uV - 1.); vec4 c = texture(uS, vec2(q.x, uV.y - q.y) / uV); return c.rgb + mix(uG0, uG1, q.y / uV.y) * (1. - c.a); }`; // uG0 and uG1: the background behind the canvas, top and bottom. Same as --far and --bg in app.css.
function Glass(gl) {
  const VS = `#version 300 es
  in vec2 a; uniform vec2 uV; uniform vec4 uQ; out vec2 p; void main(){ p = uQ.xy + a * uQ.zw; gl_Position = vec4(p.x / uV.x * 2. - 1., 1. - p.y / uV.y * 2., 0, 1); }`;
  const FS = `#version 300 es
  precision highp float; in vec2 p; out vec4 o; ${VIEW} uniform vec4 uB; uniform vec3 uT; uniform float uR, uA, uHot, uTop, uDark, uLx, uPx, uPool;
  float rr(vec2 q, vec2 h, float r){ q = abs(q) - h + r; return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r; }
  vec3 soft9(vec2 q, float s){ vec3 c = scene(q) * 2.; for (int i = 0; i < 8; i++) { float a = float(i) * .7854 + .39; c += scene(q + vec2(cos(a), sin(a)) * s * (i % 2 == 0 ? 1. : .55)); } return c / 10.; }
  void main(){ vec2 q = p - uB.xy; float e = rr(q, uB.zw, uR);
    if (uPool > .5) { float g = 1. - smoothstep(-20., 26., rr(q - vec2(0., 17.), uB.zw - vec2(12., 10.), uR)); o = vec4(uT, 1.) * g * g * smoothstep(-1., 2., e) * uA; return; } // Light that passed through the acrylic onto the floor
    float a = clamp(.5 - e / uPx, 0., 1.), hair = clamp(1.5 - abs(e - .5) / max(uPx, .8), 0., 1.) * step(0., e); if (a + hair <= 0.) discard;
    vec2 g = abs(q) - uB.zw + uR, n = g.x > 0. && g.y > 0. ? normalize(g) : g.x > g.y ? vec2(1, 0) : vec2(0, 1); n *= sign(q + 1e-4); float d = max(-e, 0.), bz = min(17., uB.w * .5), t = clamp(1. - d / bz, 0., 1.), m = 1. - sqrt(max(1. - t * t, 0.)), y = q.y + uB.w;
    float fr = smoothstep(uTop - 14., uTop + 12., y); vec2 b = -n * m * 30.; float s = mix(.9, 9., fr); vec3 c = vec3(soft9(p + b * .92, s).r, soft9(p + b, s).g, soft9(p + b * 1.08, s).b); // Pull inward at the edges, bending each color slightly differently
    vec3 T = uT / max(uT.r, max(uT.g, uT.b)), bg = mix(uG0, uG1, p.y / uV.y); float deep = t * t; T = max(mix(vec3(dot(T, vec3(.3, .55, .15))), T, mix(.70, .86, uDark)), vec3(.12)); T = pow(T, vec3(1. + .3 * uDark));
    if (uDark < .5) { c = c * pow(T, vec3(.17 + .50 * deep + .12 * uHot)); c = mix(c, vec3(1.), .06); c = mix(c, mix(bg, vec3(1.), .5) * pow(T, vec3(.21 + .50 * deep + .13 * uHot)), fr * .80); }
    else { c = c * .74 * pow(T, vec3(.62)) + T * (.03 + .24 * deep + .05 * uHot); c = mix(c, bg * .7 * pow(T, vec3(.4)) + T * (.13 + .24 * deep + .06 * uHot), fr * .84); }
    float tl = max(dot(n, vec2(-.51, -.86)), 0.), br = max(dot(n, vec2(.51, .86)), 0.), line = 1. - smoothstep(.2, 1.5, d), k = mix(1., .72, uDark);
    float sheen = smoothstep(.55, 0., abs(q.x / uB.z * .62 - q.y / uB.w * .30 + .42 + uLx * 2.2)); c += sheen * mix(.10, .055, uDark) * (1. - .55 * fr); // A window reflected at an angle
    c += exp(-pow((d - bz * .62) / 1.5, 2.)) * (.05 + .30 * tl * tl) * k; // A second glint inside the edge
    c = mix(c, vec3(1.), line * (.16 + .84 * pow(tl, 1.3) + .62 * pow(br, 2.)) * k); c = clamp(c, 0., 1.);
    o = vec4(c, 1.) * a * uA; o += vec4(mix(vec3(.04, .12, .2), vec3(0.), uDark), 1.) * hair * (1. - a) * mix(.24, .5, uDark) * uA; }`;
  const was = gl.getParameter(gl.CURRENT_PROGRAM), wasA = gl.getParameter(gl.VERTEX_ARRAY_BINDING), wasB = gl.getParameter(gl.ARRAY_BUFFER_BINDING), pr = gl.createProgram();
  for (const [t, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]]) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); gl.attachShader(pr, x); }
  gl.bindAttribLocation(pr, 0, 'a'); gl.linkProgram(pr); if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getAttachedShaders(pr).map(x => gl.getShaderInfoLog(x)).join() || gl.getProgramInfoLog(pr));
  const u = {}; for (let i = 0; i < gl.getProgramParameter(pr, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(pr, i).name; u[n] = gl.getUniformLocation(pr, n); }
  const va = gl.createVertexArray(); gl.bindVertexArray(va); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.useProgram(pr); gl.uniform1i(u.uS, 4); const end = () => { gl.bindVertexArray(wasA); gl.bindBuffer(gl.ARRAY_BUFFER, wasB); gl.useProgram(was); }; end();
  const tex = gl.createTexture(); let tw = 0, th = 0;
  const grab = () => { // Copy the frame so far into texture 4
    const w = gl.drawingBufferWidth, h = gl.drawingBufferHeight; gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, tex);
    if (w !== tw || h !== th) { tw = w; th = h; gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE); }
    gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 0, 0, w, h);
  };
  return {
    grab,
    draw(L, W, H, dpr, lx, hue) { // One front: x y center, w h size, r corner radius, c color, a, hot how much it's hovered, top how far down it stays clear
      if (!L.length) return; gl.useProgram(pr); gl.bindVertexArray(va); gl.uniform2f(u.uV, W, H); gl.uniform3fv(u.uG0, hue.sky); gl.uniform3fv(u.uG1, hue.fog); gl.uniform1f(u.uDark, hue.night); gl.uniform1f(u.uLx, lx); gl.uniform1f(u.uPx, 1 / dpr);
      const put = (o, pool, a) => { gl.uniform4f(u.uB, o.x, o.y, o.w / 2, o.h / 2); gl.uniform4f(u.uQ, o.x, o.y + pool * 24, o.w / 2 + 2 + pool * 26, o.h / 2 + 2 + pool * 30); gl.uniform1f(u.uR, Math.min(o.r, o.h / 2)); gl.uniform3fv(u.uT, o.c); gl.uniform1f(u.uHot, o.hot); gl.uniform1f(u.uTop, o.top); gl.uniform1f(u.uPool, pool); gl.uniform1f(u.uA, a); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); };
      for (const o of L) put(o, 1, o.a * hue.pool); grab(); for (const o of L) put(o, 0, o.a); end();
    },
  };
}

// Floating buttons and dialogs use backdrop-filter, with the background bent like a lens at the edges. Only bends on Windows; WebKit on a Mac only blurs.
const PANE = '.rnd, .pick, .tabs, .tub, .key, .tag.pk, .find label, .chips button, .kinds > *, .acts .btn, .toast, .card, .flow, .list, .sheet form';
const lens = (() => {
  if (!WIN) return () => {}; const NS = 'http://www.w3.org/2000/svg', BEZ = 18, BEND = 26, KEEP = 60, made = new Map(); let defs = null;
  const el = (n, o) => { const e = document.createElementNS(NS, n); for (const k in o) e.setAttribute(k, o[k]); return e; };
  function bent(w, h, r, bz) { // How far to pull inward at the edges. Red is horizontal, green is vertical, 128 is no change.
    const k = w * h > 60000 ? .5 : 1, [X, Y] = [Math.max(1, Math.round(w * k)), Math.max(1, Math.round(h * k))], v = document.createElement('canvas'); v.width = X; v.height = Y; const c = v.getContext('2d'), im = c.createImageData(X, Y), D = im.data;
    for (let j = 0, o = 0; j < Y; j++) for (let i = 0; i < X; i++, o += 4) {
      const x = (i + .5) / k - w / 2, y = (j + .5) / k - h / 2, qx = Math.abs(x) - (w / 2 - r), qy = Math.abs(y) - (h / 2 - r), q = Math.hypot(Math.max(qx, 0), Math.max(qy, 0)), d = r - q - Math.min(Math.max(qx, qy), 0), [nx, ny] = qx > 0 && qy > 0 ? [qx / q, qy / q] : qx > qy ? [1, 0] : [0, 1];
      const t = clamp(1 - d / bz, 0, 1), m = 1 - Math.sqrt(1 - t * t); D[o] = 128 - Math.sign(x) * nx * m * 127; D[o + 1] = 128 - Math.sign(y) * ny * m * 127; D[o + 2] = 128; D[o + 3] = 255;
    }
    c.putImageData(im, 0, 0); return v.toDataURL();
  }
  function filter(w, h, r) {
    const key = `${w}x${h}r${r}`, had = made.get(key); if (had) { made.delete(key); made.set(key, had); return had.id; } const bz = Math.min(BEZ, h * .42);
    const f = el('filter', { id: `lens-${key}`, filterUnits: 'userSpaceOnUse', primitiveUnits: 'userSpaceOnUse', x: 0, y: 0, width: w, height: h, 'color-interpolation-filters': 'sRGB' });
    f.append(el('feImage', { href: bent(w, h, r, bz), x: 0, y: 0, width: w, height: h, preserveAspectRatio: 'none', result: 'b' }), el('feDisplacementMap', { in: 'SourceGraphic', in2: 'b', scale: 2 * BEND * bz / BEZ, xChannelSelector: 'R', yChannelSelector: 'G' }));
    if (!defs) { const s = el('svg', { width: 0, height: 0, 'aria-hidden': 'true', style: 'position:absolute' }); document.body.append(s); s.append(defs = el('defs', {})); } defs.append(f); made.set(key, f); if (made.size > KEEP) for (const [k, e] of made) if (k !== key && !document.querySelector(`[style*="#lens-${k})"]`)) { made.delete(k); e.remove(); } return f.id; // Drop only what the page no longer uses
  }
  const sizes = new ResizeObserver(L => { for (const { target: e } of L) { if (!e.isConnected) { sizes.unobserve(e); continue; } if (e.matches(WELL) && !DROPS.flat) continue; const w = e.offsetWidth, h = e.offsetHeight; if (!w || !h) continue; const r = Math.min(parseFloat(getComputedStyle(e).borderTopLeftRadius) || 0, w / 2, h / 2); e.style.setProperty('--lens', `url(#${filter(w, h, Math.round(r))})`); } });
  const see = e => { if (e.matches(PANE)) sizes.observe(e, { box: 'border-box' }); e.querySelectorAll(PANE).forEach(x => sizes.observe(x, { box: 'border-box' })); };
  addEventListener('form', () => { for (const e of document.querySelectorAll(PANE)) { sizes.unobserve(e); sizes.observe(e, { box: 'border-box' }); } });
  return root => { see(root); new MutationObserver(L => { for (const m of L) for (const e of m.addedNodes) if (e.nodeType === 1) see(e); }).observe(root, { childList: true, subtree: true }); };
})();
