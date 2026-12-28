// 항목을 입체 공간의 종이처럼 그리는 바탕. 위치·방향·크기·그림자만 넘기면 뒤에서 앞으로 차례대로 그린다.
const V = { add: (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], sub: (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mul: (a, k) => [a[0] * k, a[1] * k, a[2] * k], dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], mix: (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] };
const Q = {
  axis(x, y, z, a) { const s = Math.sin(a / 2); return [x * s, y * s, z * s, Math.cos(a / 2)]; },
  mul: (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]],
  rot(q, v) { const [x, y, z, w] = q, tx = 2 * (y * v[2] - z * v[1]), ty = 2 * (z * v[0] - x * v[2]), tz = 2 * (x * v[1] - y * v[0]); return [v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx]; },
  slerp(a, b, t) { let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3], s = 1; if (d < 0) { d = -d; s = -1; } let u = 1 - t, v = t; if (d < .9995) { const o = Math.acos(d), k = Math.sin(o); u = Math.sin((1 - t) * o) / k; v = Math.sin(t * o) / k; } const r = [0, 1, 2, 3].map(i => a[i] * u + b[i] * v * s), l = Math.hypot(...r); return r.map(k => k / l); },
};
function Engine(cv, count) {
  const gl = cv.getContext('webgl2', { antialias: true, alpha: true, premultipliedAlpha: true }); if (!gl) return null;
  const VS = `#version 300 es
  in vec2 q; in vec4 A,B,C,D,E,G; uniform vec3 eye; uniform mat3 R; uniform vec4 P; uniform vec2 O; out vec2 l, uv; flat out vec4 d, m; flat out float lay, al; 
  void main(){ float pad = D.w > .5 && D.w < 1.5 ? D.z * 1.2 : 0.; vec2 s = D.xy + pad; l = q * s; vec3 w = A.xyz + B.xyz * l.x + C.xyz * l.y; vec3 v = (w - eye) * R; float k = -v.z;
  gl_Position = vec4(v.x * P.x + O.x * k, v.y * P.y + O.y * k, 0., k); uv = E.xy + (q * vec2(.5, -.5) + .5) * E.zw; d = D; m = G; lay = C.w; al = A.w; m.w = B.w; }`;
  const FS = `#version 300 es
  precision highp float; precision highp sampler2DArray; in vec2 l, uv; flat in vec4 d, m; flat in float lay, al; uniform sampler2DArray lo; uniform sampler2D hi; uniform float useHi; uniform vec3 fogc; uniform vec4 cut; uniform float pxs; out vec4 o;
  vec3 lit(vec3 k, float e, float aa, float g){ float w = 2.2 * pxs * aa, b = 1. - smoothstep(0., w, -e), up = clamp(.62 + .5 * (l.y / d.y - l.x / d.x * .5), .25, 1.), s = (l.x / d.x * .72 - l.y / d.y * .7 + 1.42) / 2.84; return mix(k, vec3(1.), g * max(b * up * .85, .2 * (1. - smoothstep(.0, .3, s)))); }
  float rr(vec2 p, vec2 b, float r){ vec2 a = abs(p) - b + r; return length(max(a, 0.)) + min(max(a.x, a.y), 0.) - r; }
  void main(){ float r = min(m.w, min(d.x, d.y)); float e = rr(l, d.xy, r);
  if (d.w > .5 && d.w < 1.5) { float t = clamp(.5 - e / (2. * d.z), 0., 1.); t = t * t * (3. - 2. * t); o = vec4(vec3(.1,.14,.24) * t * al, t * al) * smoothstep(cut.x, cut.y, gl_FragCoord.y) * (1. - smoothstep(cut.z, cut.w, gl_FragCoord.y)); return; }
  float aa = max(fwidth(e), 1e-5), c = clamp(.5 - e / aa, 0., 1.); if (c <= 0.) discard; vec3 k;
  if (d.w > 1.5) { k = m.xyz; if (d.z > 0.) k = lit(k, e, aa, d.z); } else { k = useHi > .5 ? texture(hi, uv).rgb : texture(lo, vec3(uv, lay)).rgb; if (!gl_FrontFacing) k = vec3(.965,.963,.955); float h = smoothstep(-aa * 1.6, 0., e) * m.y; k = mix(k, vec3(.09,.1,.12), h); k *= m.z; k = mix(k, fogc, m.x); if (d.z > 0.) k = lit(k, e, aa, d.z); }
  o = vec4(k, 1.) * c * al * smoothstep(cut.x, cut.y, gl_FragCoord.y) * (1. - smoothstep(cut.z, cut.w, gl_FragCoord.y)); }`;
  const sh = (t, s) => { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); return x; };
  const pr = gl.createProgram(); gl.attachShader(pr, sh(gl.VERTEX_SHADER, VS)); gl.attachShader(pr, sh(gl.FRAGMENT_SHADER, FS)); gl.linkProgram(pr); if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(pr)); gl.useProgram(pr);
  const U = Object.fromEntries(['eye', 'R', 'P', 'O', 'lo', 'hi', 'useHi', 'fogc', 'cut', 'pxs'].map(n => [n, gl.getUniformLocation(pr, n)])), at = n => gl.getAttribLocation(pr, n);
  gl.bindVertexArray(gl.createVertexArray()); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW); gl.enableVertexAttribArray(at('q')); gl.vertexAttribPointer(at('q'), 2, gl.FLOAT, false, 0, 0);
  const N = 24, MAX = 6000, buf = new Float32Array(N * MAX), ib = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, ib); gl.bufferData(gl.ARRAY_BUFFER, buf.byteLength, gl.DYNAMIC_DRAW); const loc = ['A', 'B', 'C', 'D', 'E', 'G'].map(at); loc.forEach(k => { gl.enableVertexAttribArray(k); gl.vertexAttribDivisor(k, 1); });
  const LW = 256, LH = 192, lo = gl.createTexture(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D_ARRAY, lo); gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 8, gl.RGBA8, LW, LH, count); gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, gl.CLAMP_TO_EDGE);
  const an = gl.getExtension('EXT_texture_filter_anisotropic'); if (an) gl.texParameterf(gl.TEXTURE_2D_ARRAY, an.TEXTURE_MAX_ANISOTROPY_EXT, 8);
  gl.uniform1i(U.lo, 0); gl.uniform1i(U.hi, 1); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); let n = 0, runs = [];
  const push = (p, ux, uy, w, h, rad, a, layer, blur, kind, u, f0, f1, f2) => { if (n >= MAX) return; const i = n++ * N; buf[i] = p[0]; buf[i + 1] = p[1]; buf[i + 2] = p[2]; buf[i + 3] = a; buf[i + 4] = ux[0]; buf[i + 5] = ux[1]; buf[i + 6] = ux[2]; buf[i + 7] = rad; buf[i + 8] = uy[0]; buf[i + 9] = uy[1]; buf[i + 10] = uy[2]; buf[i + 11] = layer; buf[i + 12] = w / 2; buf[i + 13] = h / 2; buf[i + 14] = blur; buf[i + 15] = kind; buf[i + 16] = u[0]; buf[i + 17] = u[1]; buf[i + 18] = u[2]; buf[i + 19] = u[3]; buf[i + 20] = f0; buf[i + 21] = f1; buf[i + 22] = f2; };
  const NO = [0, 0, 1, 1], pad = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h }).getContext('2d', { willReadFrequently: true }), step = Array.from({ length: 8 }, (_, l) => pad(Math.max(1, LW >> l), Math.max(1, LH >> l))), small = pad(8, 6);
  const tone = c => { const d = c.getImageData(0, 0, 8, 6).data, o = [0, 0, 0]; for (let i = 0; i < d.length; i++) if (i % 4 < 3) o[i % 4] += d[i]; return o.map(v => v / 48 / 255); };
  return {
    gl, LW, LH, load(i, im) { // 칸 하나와 그 축소판만 올린다. 돌려주는 값은 그림의 평균 색
      gl.activeTexture(gl.TEXTURE0); for (let l = 0, w = LW, h = LH, from = im; l < 8; l++, w = Math.max(1, w >> 1), h = Math.max(1, h >> 1)) { const c = step[l]; c.drawImage(from, 0, 0, w, h); from = c.canvas; gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, l, 0, 0, i, w, h, 1, gl.RGBA, gl.UNSIGNED_BYTE, c.canvas); }
      return tone(step[5]);
    },
    tone(im) { small.drawImage(im, 0, 0, 8, 6); return tone(small); },
    film(t, v) { gl.activeTexture(gl.TEXTURE1); if (!t) { t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE); } else gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, v); return t; },
    big(im) { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, im); gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE); if (an) gl.texParameterf(gl.TEXTURE_2D, an.TEXTURE_MAX_ANISOTROPY_EXT, 8); return t; }, drop: t => gl.deleteTexture(t),
    begin() { n = 0; runs = []; },
    shadow(p, ux, uy, w, h, rad, blur, a) { push(p, ux, uy, w, h, rad, a, 0, Math.max(blur, 1e-4), 1, NO, 0, 0, 0); }, solid(p, ux, uy, w, h, rad, a, c, gloss = 0) { push(p, ux, uy, w, h, rad, a, 0, gloss, 2, NO, c[0], c[1], c[2]); },
    piece(p, ux, uy, w, h, rad, a, layer, uv, fog, edge, shade, hi, gloss = 0) { if (hi) runs.push([n, hi]); push(p, ux, uy, w, h, rad, a, layer, gloss, 0, uv, fog, edge, shade); },
    mark: () => n,
    end(cam, W, H, fog, cut, upto, dpr) { // cut: 위와 아래에서 서서히 사라지는 자리(px). upto 앞에 그린 것에만 쓴다
      gl.viewport(0, 0, cv.width, cv.height); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); if (!n) return;
      gl.uniform3fv(U.eye, cam.eye); gl.uniformMatrix3fv(U.R, false, [...cam.r, ...cam.u, ...cam.b]); gl.uniform4f(U.P, cam.F * 2 / W, cam.F * 2 / H, 0, 0); gl.uniform2f(U.O, 2 * cam.ox / W, -2 * cam.oy / H); gl.uniform3fv(U.fogc, fog); gl.uniform1f(U.pxs, dpr); const whole = [-2, -1, 1e8, 1.1e8], cy = y => (H - y) * dpr;
      gl.bindBuffer(gl.ARRAY_BUFFER, ib); gl.bufferSubData(gl.ARRAY_BUFFER, 0, buf, 0, n * N); const go = (a, b, hi) => { if (b <= a) return; loc.forEach((k, j) => gl.vertexAttribPointer(k, 4, gl.FLOAT, false, N * 4, a * N * 4 + j * 16)); gl.uniform1f(U.useHi, hi ? 1 : 0); if (hi) { gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, hi); } gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, b - a); };
      const all = (a, b) => { let c = a; for (const [i, t] of runs) { if (i < a || i >= b) continue; go(c, i); go(i, i + 1, t); c = i + 1; } go(c, b); }, set = v => gl.uniform4fv(U.cut, v);
      if (!cut) { set(whole); return all(0, n); } set([cy(cut[3]), cy(cut[2]), cy(cut[1]), cy(cut[0])]); all(0, upto); set(whole); all(upto, n);
    },
  };
}
