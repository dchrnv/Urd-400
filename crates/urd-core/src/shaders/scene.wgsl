// Сцена после объектива и до плёнки: исправить, успокоить, проявить детали, перекрасить, испортить нарочно.
// Места считаются в долях длинной стороны, поэтому на экране и в сохранённом файле всё выглядит одинаково.
fn lu(c: vec3f) -> f32 { return dot(c, LW); }
fn up(c: vec3f) -> vec3f { return pow(max(c, vec3f(0.)), vec3f(1. / 2.2)); }
fn dn(c: vec3f) -> vec3f { return pow(max(c, vec3f(0.)), vec3f(2.2)); }

// коррекция объектива. p0: дисторсия, свет по углам, пурпурная и зелёная кайма   p1: цветная кайма, размеры, шаг точки
@fragment fn mend(v: V) -> @location(0) vec4f {
  let a = U.p[1].yz; let d = (v.uv - .5) * a; let r2 = dot(d, d) * 4.; let k = U.p[0].x * .16; let full = max(1., 1. - k * dot(a, a)); let s = (1. - k * r2) / full; let at = d * s;
  let f = U.p[1].x * .007; let q = .5 + at / a; var c = vec3f(tap(t0, .5 + at * (1. + f) / a).r, tap(t0, q).g, tap(t0, .5 + at * (1. - f) / a).b);
  if (U.p[0].z + U.p[0].w > 0.) {
    let h = U.p[1].w * 2.; let l = lu(c); var e = 0.; for (var i = 0; i < 8; i++) { let g = f32(i) * .785398; e = max(e, abs(lu(up(tap(t0, q + vec2f(cos(g), sin(g)) * h / a))) - lu(up(c)))); } e = smoothstep(.06, .25, e);
    let m = max(min(c.r, c.b) - c.g, 0.) * U.p[0].z * e; c -= vec3f(m, 0., m); let g = max(c.g - max(c.r, c.b), 0.) * U.p[0].w * e; c.g -= g; c *= max(l, 1e-4) / max(lu(c), 1e-4);
  }
  let w = U.p[0].y; return vec4f(c * select(1. / (1. - w * 1.3 * r2), 1. + w * .8 * r2, w > 0.), 1.);
}
// шум. p0: яркость, цвет, шаг xy
@fragment fn calm(v: V) -> @location(0) vec4f {
  let c = up(tap(t0, v.uv)); let y = lu(c); let h = c - y; let sl = .012 + .10 * U.p[0].x; let sc = .03 + .20 * U.p[0].y; var ay = 0.; var wy = 0.; var ah = vec3f(0.); var wh = 0.;
  for (var j = -2; j <= 2; j++) { for (var i = -2; i <= 2; i++) {
    let o = vec2f(f32(i), f32(j)); let q = up(tap(t0, v.uv + o * U.p[0].zw)); let qy = lu(q); let qh = q - qy; let g = exp(-dot(o, o) * .3); let dy = qy - y; let dh = qh - h;
    let a = g * exp(-dy * dy / (2. * sl * sl)); ay += qy * a; wy += a; let b = g * exp(-dot(dh, dh) / (2. * sc * sc) - dy * dy / .03); ah += qh * b; wh += b;
  } }
  return vec4f(dn(mix(y, ay / wy, min(U.p[0].x * 3., 1.)) + mix(h, ah / wh, min(U.p[0].y * 3., 1.))), 1.);
}
// детали. t1 размыт на радиус резкости, t2 чуть, t3 широко. p0: текстура, чёткость, резкость, детали   p1: по контурам
@fragment fn crisp(v: V) -> @location(0) vec4f {
  let c = max(tap(t0, v.uv), vec3f(0.)); let l = vec4f(lu(c), lu(tap(t1, v.uv)), lu(tap(t2, v.uv)), lu(tap(t3, v.uv))); let g = log2(max(l, vec4f(0.)) + .004); let p = pow(clamp(l.x, 0., 1.), 1. / 2.2); let mid = 1. - pow(abs(2. * p - 1.), 3.);
  var d = U.p[0].x * .85 * clamp(g.x - g.z, -1., 1.); let wide = clamp(g.z - g.w, -1.6, 1.6); d += U.p[0].y * .55 * wide * (.25 + .75 * mid);
  var s = g.x - g.y; let t = .05 * (1. - U.p[0].w); s = sign(s) * max(abs(s) - t, 0.); let m = U.p[1].x; let e = mix(1., smoothstep(m * .35, m * .35 + .2, abs(g.y - g.z) * 1.5 + abs(s)), step(.001, m)); d += U.p[0].z * 2.6 * clamp(s, -.7, .7) * e;
  return vec4f(c * exp2(d), 1.);
}
// дымка. t1 глубина (1 рядом, 0 вдали), t2 широко размытый снимок. p0: сила, есть ли глубина
@fragment fn haze(v: V) -> @location(0) vec4f {
  let c = max(tap(t0, v.uv), vec3f(0.)); let k = U.p[0].x; let far = select(.55, 1. - tap(t1, v.uv).r, U.p[0].y > .5); let b = tap(t2, v.uv);
  if (k > 0.) { let air = vec3f(.92); let dark = min(b.r, min(b.g, b.b)); let veil = clamp(min(dark * 1.15, min(c.r, min(c.g, c.b)) * 1.02 + .02), 0., .7) * k * (.30 + .45 * far); let o = (c - air * veil) / (1. - veil); return vec4f(max(mix(vec3f(lu(o)), o, 1. - .06 * k), vec3f(0.)), 1.); }
  let air = mix(vec3f(.60, .67, .75), b / max(lu(b), .05) * .66, .10); return vec4f(mix(c, air, 1. - exp(k * 2.6 * pow(far, 1.7))), 1.);
}
// p0..p7: тон, насыщенность, яркость восьми цветов   p8, p9, p10: цвет и сила теней, средних, светов; p8.w баланс
fn wheel(h: f32) -> vec3f { return clamp(abs(fract(h + vec3f(0., 2. / 3., 1. / 3.)) * 6. - 3.) - 1., vec3f(0.), vec3f(1.)); }
@fragment fn hues(v: V) -> @location(0) vec4f {
  var c = max(tap(t0, v.uv), vec3f(0.)); let p = up(c); let hi = max(p.r, max(p.g, p.b)); let lo = min(p.r, min(p.g, p.b)); let ch = hi - lo;
  if (ch > 1e-4 && U.p[11].x > .5) {
    var h = 0.; if (hi == p.r) { h = (p.g - p.b) / ch; } else if (hi == p.g) { h = 2. + (p.b - p.r) / ch; } else { h = 4. + (p.r - p.g) / ch; } h = fract(h / 6. + 1.); let s = ch / hi;
    var at = array<f32, 9>(0., .08333, .16667, .33333, .5, .625, .75, .875, 1.); var k = vec3f(0.); for (var i = 0; i < 8; i++) { if (h >= at[i] && h <= at[i + 1]) { let t = smoothstep(0., 1., (h - at[i]) / (at[i + 1] - at[i])); k = mix(U.p[i].xyz, U.p[(i + 1) % 8].xyz, t); } }
    let w = smoothstep(.04, .22, s); let n = clamp(s * (1. + k.y * w), 0., 1.); let q = hi * mix(vec3f(1.), wheel(h + k.x * .0833 * w), n); let y = lu(c); let o = dn(q); c = o * (y / max(lu(o), 1e-5)) * exp2(k.z * 1.3 * w);
  }
  if (U.p[11].y > .5) {
    let y = clamp(lu(c), 0., 1.); let e = pow(pow(y, 1. / 2.2), exp2(-U.p[8].w * 1.2)); let w = vec3f((1. - e) * (1. - e), 2. * e * (1. - e), e * e); var t = vec3f(0.); for (var i = 0; i < 3; i++) { let r = wheel(U.p[8 + i].x / 360.); t += (r - lu(r)) * U.p[8 + i].y * w[i]; }
    let l = lu(c); c = dn(up(c) + t * .34); c *= mix(1., l / max(lu(c), 1e-4), .8 * smoothstep(0., .02, l));
  }
  return vec4f(c, 1.);
}
// тилт-шифт: t1 размыт чуть, t2 сильно. p0: сила, линия, полоса, угол   p1: размеры
@fragment fn tilt(v: V) -> @location(0) vec4f {
  let a = U.p[1].xy; let d = (v.uv - .5) * a; let g = U.p[0].w; let x = abs(dot(d, vec2f(sin(g), cos(g))) - (U.p[0].y - .5) * a.y); let b = U.p[0].z * .4; let m = smoothstep(b, b + .28, x) * U.p[0].x;
  return vec4f(select(mix(tap(t1, v.uv), tap(t2, v.uv), m * 2. - 1.), mix(tap(t0, v.uv), tap(t1, v.uv), m * 2.), m < .5), 1.);
}
@fragment fn smear(v: V) -> @location(0) vec4f { var c = vec3f(0.); var w = 0.; for (var i = -24; i <= 24; i++) { let t = f32(i) / 24.; let k = 1. - .6 * abs(t); c += tap(t0, v.uv + U.p[0].xy * t) * k; w += k; } return vec4f(c / w, 1.); }
// свечения. t1 и t2 яркие места, размытые близко и далеко, t3 весь снимок размыт. p0: ореол, сияние, рассеивание, свечение
@fragment fn mist(v: V) -> @location(0) vec4f {
  var c = tap(t0, v.uv); let a = tap(t1, v.uv); let b = tap(t2, v.uv); let s = tap(t3, v.uv); let k = U.p[0];
  c += k.x * vec3f(1., .26, .07) * (lu(a) * .7 + lu(b) * .8); c += k.y * .9 * (a * .6 + b); c = mix(c, s * .92 + .025, k.z * .42) + b * k.z * .22;
  let q = clamp(c, vec3f(0.), vec3f(1.)); let g = 1. - (1. - q) * (1. - clamp(s, vec3f(0.), vec3f(1.))); return vec4f(mix(c, g * g * 1.05, k.w * .75), 1.);
}
fn h1(p: vec2f) -> f32 { var q = fract(vec3f(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn n1(p: vec2f) -> f32 { let i = floor(p); let f = fract(p); let u = f * f * (3. - 2. * f); return mix(mix(h1(i), h1(i + vec2f(1., 0.)), u.x), mix(h1(i + vec2f(0., 1.)), h1(i + 1.), u.x), u.y); }
fn ember(x: f32) -> vec3f { return vec3f(1., .20, .03) * smoothstep(0., .5, x) * x * 1.3 + vec3f(1., .55, .12) * x * x * 1.1 + vec3f(1., .92, .7) * pow(x, 5.) * 1.4; }
fn flare(uv: vec2f, form: i32, seed: f32) -> vec3f {
  let n = .55 + .9 * n1(vec2f(uv.y * 2.3 + seed, seed * 1.7)) * n1(vec2f(uv.y * 5.1 - seed, 3.)); let x = uv.x + .5;
  switch form {
    case 1: { let d = distance(uv, vec2f(-.52, -.40)); return ember(clamp(1.05 - d * (1.5 + .5 * n1(uv * 3. + seed)), 0., 1.)); }
    case 2: { let q = uv.x + uv.y * .35 + .06 * (n1(vec2f(uv.y * 3., seed)) - .5); let t = (q + .13) / .26; let e = smoothstep(0., .18, t) * smoothstep(1., .82, t); return dn(mix(vec3f(.62), wheel(.78 * (1. - t)), .62)) * e * (.30 + .45 * n); }
    case 3: { var c = vec3f(0.); for (var i = 0; i < 6; i++) { let f = f32(i); let o = vec2f(-.42, -.24) * (1. - f * .38); let r = .025 + .07 * h1(vec2f(f, seed + 2.)); let d = distance(uv, o); let ring = smoothstep(r, r * .86, d) * (.35 + .65 * smoothstep(r * .55, r, d)); c += dn(wheel(h1(vec2f(f, seed + 9.)))) * .35 * ring + vec3f(.22) * ring; } let d = distance(uv, vec2f(-.42, -.24)); return c * .55 + vec3f(1., .85, .6) * exp(-d * 9.) * 1.6; }
    case 4: { let y = uv.y + .10 + .02 * sin(uv.x * 3. + seed); return ember(exp(-abs(y) * 13.) * (.45 + .55 * n1(vec2f(uv.x * 2. + seed, 1.)))); }
    case 5: { let o = .55 + .9 * n1(vec2f(uv.y * 2.1 - seed, 8.)); return ember(clamp(exp(-x * 5.2) * n * 1.25, 0., 1.)) + ember(clamp(exp(-(1. - x) * 6.5) * o, 0., 1.)); }
    default: { return ember(clamp(exp(-x * 4.4) * n * 1.4, 0., 1.)); }
  }
}
// p0 виньетка: сила, середина, округлость, растушёвка   p1, p2: кадр на плёнке   p3: плёнка, пыль, царапины   p4 засветка: сила, форма, угол, наложение   p5.x узор
@fragment fn wear(v: V) -> @location(0) vec4f {
  var c = max(tap(t0, v.uv), vec3f(0.)); let film = U.p[3].xy; let long = max(film.x, film.y); let q = v.uv * film / long; let seed = U.p[5].x;
  if (U.p[4].x > 0.) {
    let g = U.p[4].z; let d = (v.uv - .5) * film / long; let u = vec2f(cos(g) * d.x + sin(g) * d.y, cos(g) * d.y - sin(g) * d.x); let l = flare(u, i32(U.p[4].y), seed * 1.37) * U.p[4].x; let m = i32(U.p[4].w);
    if (m == 0) { let e = clamp(up(l), vec3f(0.), vec3f(1.)); c = max(c, dn(1. - (1. - clamp(up(c), vec3f(0.), vec3f(1.))) * (1. - e))); } else if (m == 1) { c += l; } else { let a = clamp(up(c), vec3f(0.), vec3f(1.)); let b = .5 + .5 * clamp(up(l), vec3f(0.), vec3f(1.)); c = dn(a + (2. * b - 1.) * (sqrt(a) - a) * 1.6); }
  }
  if (abs(U.p[0].x) > 0.) {
    let e = v.uv * film - U.p[2].xy; let s0 = vec2f(dot(U.p[1].xz, e), dot(U.p[1].yw, e)); let s = s0 / max(1. - dot(U.p[5].yz, s0), .02) / U.p[2].zw * 2.; let side = U.p[2].zw / max(U.p[2].z, U.p[2].w); let r = U.p[0].z; let k = s * mix(vec2f(1.), side, max(r, 0.)); let n = 2. + 6. * max(-r, 0.);
    let d = pow(pow(abs(k.x), n) + pow(abs(k.y), n), 1. / n); let at = mix(.25, 1.35, U.p[0].y); let f = mix(.04, .75, U.p[0].w); let m = smoothstep(at - f, at + f, d); let a = U.p[0].x; if (a < 0.) { c *= exp2(a * 3.6 * m); } else { c = mix(c, vec3f(max(1., lu(c))), a * m * .9); }
  }
  let old = U.p[3].z; if (old > 0.) {
    var k = 0.; for (var z = 0; z < 2; z++) { let n = select(46., 17., z == 1); let g = q * n + seed * 3.1 + f32(z) * 7.; let i = floor(g); if (h1(i) < old * select(.30, .16, z == 1)) { let o = vec2f(h1(i + 31.), h1(i + 57.)) * .5 + .25; let e = fract(g) - o; let r = (.018 + .05 * h1(i + 11.) * h1(i + 13.)); k = max(k, smoothstep(r, r * .6, length(e * vec2f(1., 1. + h1(i + 5.))))); } }
    let g = q * 5. + seed; let i = floor(g); if (h1(i + 3.) < old * .5) { let e = fract(g) - .5; let a = h1(i + 8.) * 6.28; let u = vec2f(cos(a) * e.x + sin(a) * e.y, cos(a) * e.y - sin(a) * e.x); let bend = .16 * (h1(i + 9.) - .5) * 8. * u.x * u.x + .02 * sin(u.x * 26. + a); let len = .10 + .16 * h1(i + 12.); k = max(k, smoothstep(.0075, .0035, abs(u.y - bend)) * smoothstep(len, len * .8, abs(u.x))); }
    c = mix(c, vec3f(.90, .87, .80), k * .85);
  }
  let cut = U.p[3].w; if (cut > 0.) {
    var k = 0.; let along = select(q.yx, q, film.x >= film.y); for (var z = 0; z < 3; z++) { let n = 38. + 23. * f32(z); let y = along.y + .004 * (n1(vec2f(along.x * 2.5, f32(z) + seed)) - .5); let i = floor(y * n + seed * 2.); let r = h1(vec2f(i, f32(z) + 40.)); if (r < cut * .20) { let e = abs(fract(y * n + seed * 2.) - .5) / n; let a = h1(vec2f(i, 71.)); let part = smoothstep(.30, .55, n1(vec2f(along.x * (1.5 + 3. * a), i + seed))); k = max(k, smoothstep(.0011, .0003, e) * part * (.20 + .60 * a)); } }
    c = mix(c, vec3f(.93, .92, .88), k * .8);
  }
  return vec4f(c, 1.);
}

// светофильтры перед объективом. t1 светлое вблизи, t2 всё вдали. p0 цвет и сила, p1 дымка, p2 верх градиента и сила, p3 граница, мягкость, поворот, p4 размеры
@fragment fn sieve(v: V) -> @location(0) vec4f {
  var c = max(tap(t0, v.uv), vec3f(0.));
  if (U.p[1].w > .5) { let far = tap(t2, v.uv); let keep = U.p[1].z; let sum = U.p[1].x * tap(t1, v.uv) + U.p[1].y * far * .55; let y = lu(c); c = mix(c, c * (1. - .45 * (U.p[1].x + U.p[1].y)) + sum * .8, mix(1., smoothstep(0., .22, y + lu(far) * .35), max(keep, 0.))); c += max(-keep, 0.) * U.p[1].y * (.10 + .35 * lu(far)) * vec3f(.97, 1., 1.03); }
  if (U.p[2].w > 0.) { let a = U.p[4].xy; let d = (v.uv - vec2f(.5, U.p[3].x)) * a; let t = dot(d, vec2f(-sin(U.p[3].z), cos(U.p[3].z))); c *= mix(vec3f(1.), U.p[2].xyz, U.p[2].w * smoothstep(U.p[3].y, -U.p[3].y, t)); }
  // потерянную яркость возвращает выдержка: серое остаётся той же светлоты
  if (U.p[0].w > 0.) { let f = mix(vec3f(1.), U.p[0].xyz, U.p[0].w); c *= f / lu(f); }
  return vec4f(c, 1.);
}
// Огни сквозь диафрагму. t0 снимок. p0: лепестков, открытость, отблески, черта   p1: размеры, сколько огней   p2…: место, сила, цвет одним числом
fn paint_of(n: f32) -> vec3f { let k = u32(n); return pow(vec3f(f32(k >> 16u), f32((k >> 8u) & 255u), f32(k & 255u)) / 255., vec3f(1.5)); }
// насколько точка внутри отверстия: у прикрытой диафрагмы стороны прямые, у открытой почти круг
fn hole(d: vec2f, r: f32, n: f32, open: f32) -> f32 { let seg = 6.2831853 / n; let a = atan2(d.y, d.x) + .35; let side = length(d) * cos((fract(a / seg) - .5) * seg) / cos(seg * .5); return mix(side, length(d), smoothstep(.55, 1., open)) / r; }
@fragment fn irises(v: V) -> @location(0) vec4f {
  let c = tap(t0, v.uv); let n = U.p[0].x; let open = U.p[0].y; let shut = 1. - open; let px = 1. / max(f32(textureDimensions(t0).x), f32(textureDimensions(t0).y)); var s = vec3f(0.); let at = (v.uv - .5) * U.p[1].xy;
  for (var i = 0; i < i32(U.p[1].w); i++) {
    let f = U.p[2 + i]; let tint = paint_of(f.w); let o = (f.xy - .5) * U.p[1].xy; let d = at - o; let r = length(d);
    if (n > 0.) {
      // чётное число лепестков: лучи двух сторон совпадают; нечётное: их вдвое больше. Света на всех столько же
      let odd = (i32(n) & 1) == 1; let lines = select(n * .5, n, odd); let far = (.018 + .085 * shut) * (.4 + .6 * f.z); let w = max(.0011 * (.7 + .5 * f.z), px * .8);
      if (r < far) { var a = 0.; for (var j = 0; j < i32(lines); j++) { let g = .26 + f32(j) * 3.14159265 / lines; let q = vec2f(cos(g), sin(g)); let t = abs(dot(d, q)); let off = abs(dot(d, vec2f(-q.y, q.x))); let e = clamp(1. - t / far, 0., 1.); let k = w * (.25 + .75 * e); a += e * e * e * exp(-off * off / (k * k)); }
        // к концу луч краснеет: длинная волна отклоняется сильнее
        let t = r / far; s += a * mix(vec3f(1.), tint, .3 + .5 * t) * mix(vec3f(1.), vec3f(1.15, .95, .78), t) * f.z * pow(shut, .7) * 1.5 * pow(3. / lines, .5); }
      // отблески только от двух главных огней: чем сильнее огонь и чем дальше он от середины, тем они заметнее
      let out = smoothstep(.06, .22, length(o)); let power = f.z * f.z * U.p[0].z * out * select(0., 1. - .45 * f32(i), i < 2);
      if (power > .01) { for (var j = 0; j < 7; j++) {
        var ms = array<f32, 7>(.52, .24, -.18, -.42, -.74, -1.05, -1.5); var bs = array<f32, 7>(.012, .021, .009, .030, .016, .044, .026); let m = ms[j]; let big = bs[j] * (.55 + .75 * open); var cs = array<vec3f, 7>(vec3f(1., .72, .42), vec3f(.45, .85, .70), vec3f(.95, .55, .85), vec3f(.50, .68, 1.), vec3f(.98, .85, .50), vec3f(.48, .80, .62), vec3f(.72, .58, 1.)); let col = cs[j];
        let e = at - o * m; if (length(e) > big * 1.3) { continue; } let q = hole(e, big, n, open); let soft = max(px * 1.2 / big, .035); let inside = 1. - smoothstep(1. - soft, 1. + soft, q); let edge = smoothstep(.72, .97, q); s += col * mix(vec3f(1.), tint, .35) * inside * (.55 + .75 * edge) * power * .062 * (1.15 - .75 * open);
      } }
    }
    if (U.p[0].w > 0.) { let far = .20 * (.4 + .6 * f.z); let t = clamp(1. - abs(d.x) / far, 0., 1.); let k = max(.0014 * (.35 + .65 * t), px * .7); s += vec3f(.35, .68, 1.25) * t * t * t * exp(-d.y * d.y / (k * k)) * f.z * .75 * U.p[0].w; }
  }
  return vec4f(c + s, 1.);
}
