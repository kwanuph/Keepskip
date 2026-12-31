// Thick acrylic slabs. The image is on the back face, bends at the edges, and the lights reflect on the front. Drawn over the frame that already has the items.
function Slabs(gl) {
  const VS = `#version 300 es
  in vec2 a; uniform vec2 uV; uniform vec4 uQ; out vec2 p; void main(){ p = uQ.xy + a * uQ.zw; gl_Position = vec4(p.x / uV.x * 2. - 1., 1. - p.y / uV.y * 2., 0, 1); }`;
  const HEAD = `#version 300 es
  precision highp float; in vec2 p; out vec4 o; uniform vec2 uC, uL; uniform vec3 uH; uniform mat3 uM; uniform float uR, uA, uPx, uB, uIn; // uIn: width of the clear border around the photo
  float rr(vec2 q, vec2 h, float r){ q = abs(q) - h + r; return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r; }
  vec3 env(vec3 r){ // A white room, a square light top left and a long one on the right
    vec3 c = mix(vec3(.50,.53,.60), vec3(.93,.95,1.), smoothstep(-.35, .95, r.y * .55 + r.z * .6)); c *= uB; vec3 q = r; q.xy += uL; // uB: brightness of the room
    vec2 a = vec2(dot(q, normalize(vec3(.80,.0,.60))), dot(q, normalize(vec3(.30,-.80,.52)))); float z = step(0., r.z);
    c += 9. * z * smoothstep(.09, .0, rr(vec2(a.x + .02, a.y + .02), vec2(.34, .20), .05)) * smoothstep(-.1, .5, r.y);
    c += 4. * smoothstep(.07, .0, abs(q.x - .82)) * smoothstep(.7, .3, abs(q.y)); return c; }`;
  const BODY = HEAD + VIEW + `
  uniform sampler2D uT, uU; uniform float uMix, uN; uniform vec4 uP, uWet; // uN: samples per pixel. uP: aspect ratios of the two images, and whether an overflowing one is shown from the top left. uWet: water level from 0 to 1, time, height of the waves, and how much the part above the water is drained of color
  float bev; float sd(vec3 q){ vec2 w = vec2(rr(q.xy, uH.xy - bev, max(uR - bev, 1.)), abs(q.z) - uH.z + bev); return min(max(w.x, w.y), 0.) + length(max(w, 0.)) - bev; }
  vec3 pic(sampler2D t, vec2 g, vec2 q){ vec2 h = uH.xy - uIn, u = q / h; float k = h.x / h.y; if (g.x > k) { float s = k / g.x; u.x = u.x * s - g.y * (1. - s); } else { float s = g.x / k; u.y = u.y * s + g.y * (1. - s); } return texture(t, vec2(.5 + u.x * .5, .5 - u.y * .5), -.7).rgb; }
  vec4 one(vec2 p){
    bev = min(uH.z * .82, 15.); vec3 ro = vec3(0, 0, 1900.), rd = normalize(vec3(p.x - uC.x, uC.y - p.y, 0) - ro); ro = ro * uM; rd = rd * uM; bool back = ro.z < 0.; if (back) { ro.xz *= -1.; rd.xz *= -1.; }
    float R = length(uH) + 4., b = dot(ro, rd), t = max(0., -b - R), m = 1e5, d = 0.; vec3 q; bool hit = false; vec3 near;
    for (int i = 0; i < 72; i++) { q = ro + rd * t; d = sd(q); if (d < m) { m = d; near = q; } if (d < .04) { hit = true; break; } t += d; if (t > -b + R) break; }
    float a = hit ? 1. : clamp(1. - m / uPx, 0., 1.); if (a <= 0.) return vec4(0); if (!hit) q = near;
    vec2 e = vec2(.35, 0); vec3 n = normalize(vec3(sd(q + e.xyy) - sd(q - e.xyy), sd(q + e.yxy) - sd(q - e.yxy), sd(q + e.yyx) - sd(q - e.yyx)));
    vec3 f = refract(rd, n, 1. / 1.46); float k = (-uH.z - q.z) / min(f.z, -.12); vec2 u = q.xy + f.xy * k; float s = rr(u, uH.xy - 2., uR - 2.), side = 0.;
    if (s > 0.) { vec2 g = vec2(rr(u + e.xy, uH.xy, uR) - rr(u - e.xy, uH.xy, uR), rr(u + e.yx, uH.xy, uR) - rr(u - e.yx, uH.xy, uR)); u -= normalize(g + 1e-5) * s * 2.; side = clamp(s / 14., 0., 1.); }
    vec3 c = back ? pic(uU, uP.zw, u) : mix(pic(uT, uP.xy, u), pic(uU, uP.zw, u), uMix);
    if (uWet.w > 0.) { // The water stays level while the slab tilts
      vec3 v = uM * vec3(u, -uH.z); vec2 top = vec2(abs(uM[0].x) * uH.x + abs(uM[1].x) * uH.y, abs(uM[0].y) * uH.x + abs(uM[1].y) * uH.y); float x = v.x / top.x, y = v.y / top.y * .5 + .5, w = uWet.y, h = uWet.z, base = mix(-.06, 1.06, uWet.x), px = uPx / top.y;
      float a1 = base + h * (sin(x * 3.4 + w * 3.1) + .35 * sin(x * 8.1 - w * 2.3)), a2 = base + h * (sin(x * 2.9 - w * 2.4 + 1.9) + .35 * sin(x * 7.3 + w * 2.9 + 1.)) + h * .6, day = smoothstep(.4, .9, uB), l = dot(c, vec3(.3, .59, .11));
      vec3 dry = mix(vec3((l * mix(.42, 1.25, day) - .5) * mix(.7, .42, day) + .5), mix(vec3(.227, .255, .31), vec3(.902, .918, .949), day), .45); float in1 = smoothstep(px, -px, y - a1), in2 = smoothstep(px, -px, y - a2) * .45;
      c = mix(mix(c, dry, uWet.w), c, max(in1, in2)); c = mix(c, vec3(1.), .62 * smoothstep(.011, .004, abs(y - a1)) * step(1e-4, h)); }
    c = pow(c, vec3(2.1)); c *= 1.06;
    if (uIn > 0.) { // Outside the photo it's clear acrylic. What's behind bends through it, and the photo's color bleeds faintly to the sides.
      float z = rr(u, uH.xy - uIn, max(uR - uIn, 3.)), on = clamp(.5 - z / uPx, 0., 1.); if (on < 1.) { vec3 v = uM * (back ? vec3(-u.x, u.y, uH.z) : vec3(u, -uH.z)); vec3 b = pow(scene(uC + vec2(v.x, -v.y)), vec3(2.1)) * vec3(.95, .985, 1.) * (1. + .30 * uB); b = mix(b, c, .42 * exp(-max(z, 0.) / (uIn * .55))); b *= 1. - .10 * exp(-max(z, 0.) / 1.6); c = mix(b, c, on); } }
    float w = smoothstep(0., -26., s); c = mix(c + (c * .22 + .035) * (1. - .92 * max(c.r, max(c.g, c.b))), c, w); c = mix(c, c * .80 + vec3(.05,.06,.08), side * .55);
    float c0 = clamp(dot(n, -rd), 0., 1.), F = .042 + .958 * pow(1. - c0, 5.); vec3 r = uM * (back ? reflect(rd, n) * vec3(-1, 1, -1) : reflect(rd, n)); c = c * (1. - F) + env(r) * F;
    float rim = smoothstep(.985, .80, n.z); c += rim * .05; if (uIn > 0.) { vec3 wn = uM * (back ? n * vec3(-1, 1, -1) : n); float hi = max(dot(wn, vec3(-.45, .84, .30)), 0.), lo = max(dot(wn, vec3(.45, -.84, .30)), 0.); c += smoothstep(.94, .5, n.z) * (.75 * pow(hi, 5.) + .42 * pow(lo, 5.)) * mix(.55, 1., uB); } c = pow(clamp(c, 0., 1.), vec3(1. / 2.1)); return vec4(c, 1) * a * uA; }
  void main(){ if (uN < 2.) o = one(p); else { o = vec4(0); for (int i = 0; i < 4; i++) o += one(p + uPx * vec2(i == 0 ? -.125 : i == 1 ? .375 : i == 2 ? -.375 : .125, float(i) * .25 - .375)); o *= .25; } if (o.a <= 0.) discard; }`;
  const SHADE = HEAD + `
  uniform float uS; uniform vec3 uTint; void main(){ vec2 v = vec2(p.x - uC.x, uC.y - p.y); mat2 B = mat2(uM[0].xy, uM[1].xy); float D = determinant(B), up = smoothstep(.05, .45, abs(D)); if (abs(D) < .04) D = .04 * (D < 0. ? -1. : 1.); vec2 l = mat2(B[1][1], -B[0][1], -B[1][0], B[0][0]) * v / D;
    float d = rr(l, uH.xy, uR) * min(1., sqrt(abs(D)) + .1), g = 1. - smoothstep(-uS, uS, d); o = vec4(uTint, 1) * g * g * up * uA; }`; // up: less shadow as the slab turns edge-on
  const EYE = HEAD + `
  uniform vec3 uE, uW; void main(){ vec3 ro = vec3(0, 0, 1900.), rd = normalize(vec3(p.x - uC.x, uC.y - p.y, 0) - ro); ro = (ro * uM - uE) / uW; vec3 r1 = (rd * uM) / uW; float A = dot(r1, r1), B = dot(ro, r1), C = dot(ro, ro) - 1., D = B * B - A * C, a = clamp(.5 + D / (fwidth(D) + 1e-6), 0., 1.); if (a <= 0.) discard;
    vec3 h = ro + r1 * ((-B - sqrt(max(D, 0.))) / A), n = normalize(uM * (h / uW)); vec3 r = reflect(rd, n); float F = .05 + .95 * pow(1. - clamp(dot(n, -rd), 0., 1.), 5.); vec3 c = vec3(.004,.004,.006) + max(env(r) - 1., 0.) * F * .10; c += smoothstep(.93, .975, dot(r, normalize(vec3(-.62, .60, .55)))) * .9; o = vec4(pow(max(c, 0.), vec3(1. / 2.1)), 1) * a * uA; }`;
  const was = gl.getParameter(gl.CURRENT_PROGRAM), wasA = gl.getParameter(gl.VERTEX_ARRAY_BINDING), wasB = gl.getParameter(gl.ARRAY_BUFFER_BINDING);
  const made = [BODY, SHADE, EYE].map(f => { const pr = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, f]]) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); gl.attachShader(pr, x); } gl.bindAttribLocation(pr, 0, 'a'); gl.linkProgram(pr); return pr; }); // Start all three, then check the results
  const [body, shade, eye] = made.map(pr => { if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getAttachedShaders(pr).map(x => gl.getShaderInfoLog(x)).join() || gl.getProgramInfoLog(pr)); const u = {}; for (let i = 0; i < gl.getProgramParameter(pr, gl.ACTIVE_UNIFORMS); i++) { const n = gl.getActiveUniform(pr, i).name; u[n] = gl.getUniformLocation(pr, n); } return { pr, u }; });
  const va = gl.createVertexArray(); gl.bindVertexArray(va); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.useProgram(body.pr); gl.uniform1i(body.u.uT, 2); gl.uniform1i(body.u.uU, 3); gl.uniform1i(body.u.uS, 4); const end = () => { gl.bindVertexArray(wasA); gl.bindBuffer(gl.ARRAY_BUFFER, wasB); gl.useProgram(was); }; end();
  const turn = (x, y, z) => { const d = Math.PI / 180, a = x * d, b = y * d, c = -z * d, A = Math.cos(a), B = Math.sin(a), C = Math.cos(b), D = Math.sin(b), E = Math.cos(c), F = Math.sin(c); return new Float32Array([E * C - F * B * D, F * C + E * B * D, -A * D, -F * A, E * A, B, E * D + F * B * C, F * D - E * B * C, A * C]); }; // Rz·Rx·Ry
  const DRY = [0, 0, 0, 0], chip = c => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([...c.map(v => v * 255), 255])); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); return { t, as: 1.43, c }; };
  return {
    chip, // A flat color until the image arrives
    draw(list, W, H, dpr, light, hue, grab) { // grab: copies the frame seen through the border. Taken once for the backs (back1) and once for the fronts.
      // One slab: x y center, w h d r size and corner radius, s scale, rx ry rz tilt in degrees, z height, a, t and u two images, mix the blend between them, wet the water in it (see uWet), sh strength of the shadow, eye how open the eyes are, ex ey where they look. Flipped over, it shows u.
      if (!list.length) return; gl.bindVertexArray(va); let P = null;
      const each = (o, cast) => {
        if (!(o.a > .003)) return; const M = turn(o.rx || 0, o.ry || 0, o.rz || 0), k = o.s, hx = o.w * k / 2, hy = o.h * k / 2, hz = o.d * k / 2, z = (o.z || 0) * k, A = o.t, B = o.u || o.t, rad = Math.hypot(hx, hy, hz) * 1.12;
        const go = (p, x, y, q) => { P = p; gl.useProgram(p.pr); const u = p.u; gl.uniform2f(u.uV, W, H); gl.uniform4f(u.uQ, x, y, q, q); gl.uniform2f(u.uC, x, y); gl.uniform3f(u.uH, hx, hy, hz); gl.uniformMatrix3fv(u.uM, false, M); gl.uniform1f(u.uR, o.r * k); if (u.uL) gl.uniform2f(u.uL, light, 0); if (u.uPx) gl.uniform1f(u.uPx, 1 / dpr); if (u.uB) gl.uniform1f(u.uB, hue.room); if (u.uIn) { gl.uniform1f(u.uIn, (o.rim || 0) * k); gl.uniform3fv(u.uG0, hue.sky); gl.uniform3fv(u.uG1, hue.fog); } return u; };
        if (cast) { if (o.sh !== 0) for (const [dx, dy, s, al, c] of [[3, 9, 9, .24, .18], [9 + z * .10, 26 + z * .42, 30 + z * .30, .34, .55]]) { const u = go(shade, o.x + dx * k, o.y + dy * k, rad + s * 2); gl.uniform1f(u.uS, s * k); gl.uniform3f(u.uTint, ...hue.cast.map((v, i) => v * (1 - c) + A.c[i] * c * hue.glow)); gl.uniform1f(u.uA, al * o.a * (o.sh ?? 1)); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); } return; }
        const u = go(body, o.x, o.y, rad); gl.uniform1f(u.uA, o.a); gl.uniform1f(u.uMix, o.mix || 0); gl.uniform4f(u.uWet, ...(o.wet || DRY)); gl.uniform1f(u.uN, dpr < 1.5 ? 4 : 1); gl.uniform4f(u.uP, A.as, A.top || 0, B.as, B.top || 0); gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, B.t); gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, A.t); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        if (o.eye > .01) for (const sx of [-1, 1]) { const v = go(eye, o.x, o.y, rad), w = o.w * k; gl.uniform3f(v.uE, sx * w * .153 + (o.ex || 0) * k, w * .016 + (o.ey || 0) * k, hz + w * .008); gl.uniform3f(v.uW, w * .071 * o.eye, w * .101 * o.eye * Math.max(.06, o.lid ?? 1), w * .035); gl.uniform1f(v.uA, o.a); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }
      };
      for (const L of [list.filter(o => o.back1), list.filter(o => !o.back1)]) { if (!L.length) continue; if (L.some(o => o.rim)) { L.forEach(o => each(o, true)); gl.bindVertexArray(wasA); grab(); gl.bindVertexArray(va); L.forEach(o => each(o)); } else L.forEach(o => { each(o, true); each(o); }); }
      if (P) end(); else gl.bindVertexArray(wasA);
    },
  };
}
