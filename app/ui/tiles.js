/* ---------- Automatic sorting: thousands of small pictures ---------- */
// They drift in a heap, line up in a grid, get looked at and fall into folders. Every position is worked out on the graphics card from a few numbers per picture, so the page only passes the time.
// 256 pictures share one texture layer, 16 x 16. Times are in milliseconds since the start.
function Tiles(gl) {
  const VS = `#version 300 es
  precision highp float;
  in vec4 R, I, T; uniform float t; uniform vec2 V; uniform vec4 heap, grid, grid2, K, X, F[48]; out vec2 l, uv; flat out vec4 m; flat out vec3 z;
  // R: four random numbers. I: picture number, when it arrived, place in the grid, 1 if it's a repeat. T: its place next to others like it, folder number or -1, when it leaves.
  // heap: center, half width, half height. grid: left, top, cell, columns, and grid2 for when they're next to others like them. K: when the grid starts, picture size in the heap, x of the light passing over, its strength. X: how red repeats are, opacity of what stays behind, when pictures move next to others like them. F: x, y and size at the folders.
  float ease(float x){ return x < .5 ? 4. * x * x * x : 1. - pow(2. - 2. * x, 3.) / 2.; }
  vec2 cell(vec4 g, float n){ return g.xy + g.z * (vec2(mod(n, g.w), floor(n / g.w)) + .5); }
  void main(){
    vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.; float b = clamp((t - I.y) / 1100., 0., 1.); gl_Position = vec4(2., 2., 0., 1.); if (I.y <= 0. || b <= 0.) return; b = 1. - pow(1. - b, 4.);
    float rr = sqrt(R.y), a = R.x * 6.2832 + t * .00019 * (1.75 - rr); vec3 c = vec3(cos(a) * rr, (R.z - .5) * (1.25 - rr) * 1.5, sin(a) * rr); c = vec3(c.x, c.y * .88 - c.z * .47, c.y * .47 + c.z * .88);
    float d = 2.5 / (2.5 - c.z); vec2 h = heap.xy + vec2(c.x * heap.z, c.y * heap.w) * d, far = heap.xy + normalize(vec2(cos(a), max(sin(a) * .8, -.12) + .001)) * length(V) * .75, p = mix(far, h, b);
    float s = K.y * d * mix(.72, 1.28, R.w), w = (R.z - .5) * 1.5 + sin(t * .0007 + R.x * 6.3) * .14 + (1. - b) * 1.6 * (R.x - .5), al = smoothstep(0., .3, b), sh = 1., fog = mix(.45, 1., smoothstep(-1.1, .7, c.z));
    vec2 g = cell(grid, I.z); float u = K.x > 0. ? clamp((t - K.x - mod(I.z, grid.w) / grid.w * 420. - R.w * 260.) / 780., 0., 1.) : 0., e = ease(u), v = X.z > 0. ? ease(clamp((t - X.z - R.w * 260.) / 720., 0., 1.)) : 0.; g = mix(g, cell(grid2, T.x), v);
    p = mix(p, g, e); p.y -= sin(u * 3.1416) * (24. + 60. * R.x); s = mix(s, mix(grid.z, grid2.z, v) * .92, e) * (1. + .5 * sin(v * 3.1416) * R.x); w *= 1. - e; fog = mix(fog, 1., e); sh = 1. - e + sin(v * 3.1416) * .8;
    float glow = K.w * e * exp(-pow((K.z - g.x) / 44., 2.)); s *= 1. + glow * .2; float red = X.x * I.w;
    if (T.z > 0. && T.y >= 0.) { vec4 o = F[int(T.y)]; float f = clamp((t - T.z) / (720. + R.w * 240.), 0., 1.), k = f * f * (3. - 2. * f); vec2 up = vec2(mix(g.x, o.x, .35), min(g.y, o.y) - 40. - 90. * R.x); p = mix(mix(p, up, k), mix(up, o.xy + vec2((R.x - .5) * o.z * .9, 0.), k), k); s = mix(s, min(o.z, max(s, 18.)), k); w += sin(f * 3.1416) * (R.z - .5) * 2.4; al *= 1. - smoothstep(.92, 1., f); sh = max(sh, sin(f * 3.1416)); } else al *= X.y;
    if (al < .004) return; float pad = 1. + .55 * min(sh, 1.); vec2 r = q * s * .5 * pad; p += vec2(r.x * cos(w) - r.y * sin(w), r.x * sin(w) + r.y * cos(w)); gl_Position = vec4(p.x / V.x * 2. - 1., 1. - p.y / V.y * 2., 0., 1.);
    l = q * pad; float n = I.x; z = vec3(floor(n / 256.), s, min(sh, 1.)); n = mod(n, 256.); uv = vec2(mod(n, 16.), floor(n / 16.)); m = vec4(al, fog, glow, red);
  }`, FS = `#version 300 es
  precision highp float; precision highp sampler2DArray;
  in vec2 l, uv; flat in vec4 m; flat in vec3 z; uniform sampler2DArray pic; uniform vec3 back; out vec4 o;
  void main(){
    float r = .17, px = 2. / z.y; vec2 k = abs(l) - (1. - r); float d = length(max(k, 0.)) + min(max(k.x, k.y), 0.) - r, a = 1. - smoothstep(-px * .5, px * .5, d);
    vec3 v = texture(pic, vec3((uv + clamp(l * .5 + .5, .02, .98)) / 16., z.x)).rgb; v = mix(back, v, m.y); v = mix(v, vec3(.86, .16, .13), m.w * .6); v += (1. - v) * m.z * .5;
    float s = (1. - smoothstep(-.1, .5, d)) * .3 * z.z, al = a + s * (1. - a); o = vec4(v * a, al) * m.x;
  }`;
  const make = (k, s) => { const x = gl.createShader(k); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); return x; }, pr = gl.createProgram(); gl.attachShader(pr, make(gl.VERTEX_SHADER, VS)); gl.attachShader(pr, make(gl.FRAGMENT_SHADER, FS)); gl.linkProgram(pr); if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(pr));
  const N = 12, SIDE = 64, U = {}, was = () => [gl.getParameter(gl.CURRENT_PROGRAM), gl.getParameter(gl.VERTEX_ARRAY_BINDING), gl.getParameter(gl.ARRAY_BUFFER_BINDING)], back = ([p, v, b]) => { gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.useProgram(p); gl.activeTexture(gl.TEXTURE0); }; for (const k of ['t', 'V', 'heap', 'grid', 'grid2', 'K', 'X', 'F', 'pic', 'back']) U[k] = gl.getUniformLocation(pr, k);
  let tex = null, va = null, vb = null, n = 0, D = null, from = 1e9, to = 0;
  const set = (i, k, v) => { D[i * N + k] = v; from = Math.min(from, i); to = Math.max(to, i + 1); };
  return {
    SIDE, set, get: (i, k) => D[i * N + k], get n() { return n; },
    open(count) { // Makes room for this many pictures
      this.close(); n = count; const s = was(); tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex); gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 3, gl.RGBA8, 16 * SIDE, 16 * SIDE, Math.max(1, Math.ceil(n / 256))); gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, gl.CLAMP_TO_EDGE);
      D = new Float32Array(n * N); for (let i = 0; i < n; i++) { const r = rng(i * 7919 + 31); r(); r(); D.set([r(), r(), r(), r(), i, 0, i, 0, i, -1, 0, 0], i * N); } va = gl.createVertexArray(); vb = gl.createBuffer(); gl.bindVertexArray(va); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, D, gl.DYNAMIC_DRAW); ['R', 'I', 'T'].forEach((k, i) => { const at = gl.getAttribLocation(pr, k); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, 4, gl.FLOAT, false, N * 4, i * 16); gl.vertexAttribDivisor(at, 1); }); from = 1e9; to = 0; back(s);
    },
    sheet(i0, L) { // Some pictures have arrived, starting with number i0. L: the same image at full, half and quarter size.
      if (!tex) return; const s = was(), y = (i0 % 256) / 16 * SIDE; gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex); L.forEach((im, l) => gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, l, 0, y >> l, i0 >> 8, im.width, im.height, 1, gl.RGBA, gl.UNSIGNED_BYTE, im)); back(s);
    },
    draw(t, W, H, o) { // o: the numbers that are the same for every picture, named as in the shader
      if (!tex || !n) return; const s = was(); gl.useProgram(pr); gl.bindVertexArray(va); if (to > from) { gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferSubData(gl.ARRAY_BUFFER, from * N * 4, D, from * N, (to - from) * N); from = 1e9; to = 0; }
      gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex); gl.uniform1i(U.pic, 5); gl.uniform1f(U.t, t); gl.uniform2f(U.V, W, H); for (const k of ['heap', 'grid', 'grid2', 'K', 'X']) gl.uniform4f(U[k], ...o[k]); gl.uniform4fv(U.F, o.F); gl.uniform3f(U.back, ...o.back); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, n); back(s);
    },
    close() { if (!tex) return; gl.deleteTexture(tex); gl.deleteBuffer(vb); gl.deleteVertexArray(va); tex = va = vb = D = null; n = 0; },
  };
}
