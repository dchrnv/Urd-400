// Объектив. Глубина z: 1 близко, 0 далеко. Кружок размытия растёт прямо пропорционально разнице глубин.
// p0: глубина резкости, пикселей размытия на единицу глубины, k (фокусное к 50 мм), во сколько раз вырос предмет
// p1: точка наводки xy, размер снимка в пикселях zw   p2: срез оправой, ободок, лепестки, кривизна поля
// p3: проб, открытость диафрагмы, наибольший кружок вблизи, -
fn tap4(t: texture_2d<f32>, uv: vec2f) -> vec4f { return textureSampleLevel(t, smp, uv, 0.); }
fn mirror(p: vec2f) -> vec2f { return 1. - abs(1. - abs(p)); }
fn circle(z: f32, uv: vec2f) -> f32 { let e = (uv - .5) * 2.; return max(abs(z - U.p[0].x) - .03, 0.) * U.p[0].y * (1. + U.p[2].w * dot(e, e) * .5); }

// фон отдельно от предмета. p4.x: 0 цвет, 1 глубина
@fragment fn split(v: V) -> @location(0) vec4f {
  let z = tap(t1, v.uv); let a = 1. - smoothstep(.0, .5, z.b);
  return vec4f(select(tap(t0, v.uv), vec3f(min(z.r, U.p[0].x)), U.p[4].x > .5) * a, a);
}
@fragment fn down(v: V) -> @location(0) vec4f { return tap4(t0, v.uv); }
// пустота за предметом зарастает тем, что вокруг неё
@fragment fn grow(v: V) -> @location(0) vec4f { let f = tap4(t0, v.uv); let c = tap4(t1, v.uv); return vec4f(f.rgb + (1. - f.a) * c.rgb / max(c.a, 1e-4), 1.); }
@fragment fn pack(v: V) -> @location(0) vec4f { return vec4f(tap(t0, v.uv), tap(t1, v.uv).r); }

// где на снимке лежит то, что новый объектив покажет в точке uv: дальнее растёт сильнее ближнего
fn back(t: texture_2d<f32>, uv: vec2f) -> vec2f {
  let k = U.p[0].z; let c = U.p[1].xy; if (abs(k - 1.) < .002) { return uv; } var p = uv;
  for (var i = 0; i < 7; i++) { let rho = clamp(tap4(t, mirror(p)).a / max(U.p[0].x, .05), 0., 1.); p = c + (uv - c) / (k / (k * rho + 1. - rho) * max(1., 1. / k)); }
  return mirror(p);
}
fn shape(p: vec2f, r: f32, cen: vec2f) -> f32 {
  let clip = 1. - smoothstep(.94, 1.06, length(p + cen * U.p[2].x * .62));
  let n = U.p[2].z; let a = atan2(p.y, p.x) + .3; let seg = 6.2831853 / n; let poly = r * cos(abs(fract(a / seg) - .5) * seg) / cos(seg * .5) * cos(seg * .5);
  let leaf = 1. - smoothstep(cos(seg * .5) * .97, cos(seg * .5) * 1.03, poly) * smoothstep(1., .55, U.p[3].y);
  let rim = U.p[2].y; return clip * leaf * max(1. + select(rim * r * r, rim * smoothstep(.62, .98, r) * 1.6, rim > 0.), .02);
}
fn spot(i: i32, n: f32) -> vec3f { let r = sqrt((f32(i) + .5) / n); let a = f32(i) * 2.39996323; return vec3f(cos(a) * r, sin(a) * r, r); }

// t0: фон, в альфе его глубина. В ответе альфа: кружок в пикселях
@fragment fn far(v: V) -> @location(0) vec4f {
  let c = back(t0, v.uv); let o = tap4(t0, c); let r = circle(o.a, v.uv); if (r < .6) { return vec4f(o.rgb, r); }
  let n = U.p[3].x; let cen = (v.uv - .5) * 2.; var s = vec3f(0.); var w = 0.;
  for (var i = 0; i < i32(n); i++) {
    let q = spot(i, n); let t = tap4(t0, mirror(c + q.xy * r / U.p[1].zw)); let g = shape(q.xy, q.z, cen) * max(step(t.a, o.a + .03), clamp(circle(t.a, v.uv) - q.z * r + 1., 0., 1.));
    s += t.rgb * g; w += g;
  }
  return vec4f(select(o.rgb, s / w, w > 1e-3), r);
}
// то, что ближе резкого: его кружки ложатся поверх. Цвет умножен на покрытие
@fragment fn near(v: V) -> @location(0) vec4f {
  let c = U.p[1].xy + (v.uv - U.p[1].xy) / U.p[0].w; let m = U.p[3].z; let n = U.p[3].x; let cen = (v.uv - .5) * 2.; var s = vec4f(0.);
  for (var i = 0; i < i32(n); i++) {
    let q = spot(i, n); let t = tap4(t0, c + q.xy * m / U.p[1].zw); if (t.a < U.p[0].x + .05) { continue; } let r = circle(t.a, v.uv);
    let g = clamp(r - q.z * m + 1., 0., 1.) * smoothstep(1.5, 4., r) * shape(q.xy * m / max(r, 1.), min(q.z * m / max(r, 1.), 1.), cen) * m * m / (max(r * r, 1.) * n); s += vec4f(t.rgb, 1.) * g;
  }
  return s / max(1., s.a);
}
// t0 снимок, t1 глубина, t2 фон с глубиной, t3 размытый фон
@fragment fn join(v: V) -> @location(0) vec4f {
  let c = U.p[1].xy + (v.uv - U.p[1].xy) / U.p[0].w; let a = tap(t1, c).g;
  let f = tap4(t3, v.uv); let b = mix(cubic(t2, back(t2, v.uv)), f.rgb, smoothstep(.7, 2.4, f.a)); return vec4f(max(mix(b, cubic(t0, c), a), vec3f(0.)), 1.);
}
@fragment fn over(v: V) -> @location(0) vec4f { let n = tap4(t1, v.uv); return vec4f(tap(t0, v.uv) * (1. - n.a) + n.rgb, 1.); }

// стекло: p0 окраска краёв, сияние, виньетка, вуаль   p1 оттенок, контраст   p2 насыщенность, мелкий контраст, мягкость краёв, открытость
// t0 сцена, t1 чуть размытая, t2 и t3 сияние вблизи и вдали
@fragment fn glass(v: V) -> @location(0) vec4f {
  let e = v.uv - .5; let r2 = dot(e, e) * 2.; let op = U.p[2].w; let ca = U.p[0].x * .0022 * r2;
  var c = vec3f(tap(t0, .5 + e * (1. - ca)).r, tap(t0, v.uv).g, tap(t0, .5 + e * (1. + ca)).b); let b = tap(t1, v.uv);
  c += (c - b) * U.p[2].y * .8; c = mix(c, b, clamp(U.p[2].z * r2 * r2 * (.3 + .7 * op) + max(U.p[0].y - .9, 0.) * .28 * op, 0., .8));
  c = max(c, vec3f(0.)) + U.p[0].y * op * (tap(t2, v.uv) * .15 + tap(t3, v.uv) * .15);
  c *= exp2(-U.p[0].z * (.2 + .8 * op) * r2 * r2 * 1.1); let veil = U.p[0].w * op; c = (c * (1. - veil) + veil * .16) * U.p[1].xyz;
  let l = max(dot(c, LW), 1e-5); let k = .18 * pow(l / .18, U.p[1].w) / l; return vec4f(max(mix(vec3f(l), c, U.p[2].x), vec3f(0.)) * k, 1.);
}
