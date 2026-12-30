// Подготовка: из файла в линейный свет, размытие, вынос ярких мест.
@fragment fn linear(v: V) -> @location(0) vec4f { return vec4f(to_lin(tap(t0, v.uv)), 1.); }
@fragment fn copy(v: V) -> @location(0) vec4f { return vec4f(tap(t0, v.uv), 1.); }

// p0: шаг по осям (xy), сигма (z)
@fragment fn blur(v: V) -> @location(0) vec4f {
  let s = U.p[0].z; let r = min(i32(ceil(s * 2.6)), 24); let k = -.5 / (s * s);
  var a = vec3f(0.); var w = 0.;
  for (var i = -r; i <= r; i++) { let f = f32(i); let q = exp(f * f * k); a += tap(t0, v.uv + U.p[0].xy * f) * q; w += q; }
  return vec4f(a / w, 1.);
}
// p0: порог, подъём
@fragment fn high(v: V) -> @location(0) vec4f {
  let c = tap(t0, v.uv); let m = max(c.r, max(c.g, c.b));
  return vec4f(c * (1. + U.p[0].y * smoothstep(.8, 1., m)) * smoothstep(U.p[0].x, 1., m), 1.);
}
// три пластинки подряд через цветные стёкла: пока меняли пластинку, камера чуть сдвинулась. p0: сдвиг красной и синей, p1: их масштаб
@fragment fn three(v: V) -> @location(0) vec4f {
  let e = v.uv - .5; let a = .5 + e * U.p[1].x + U.p[0].xy; let b = .5 + e * U.p[1].y + U.p[0].zw; let c = vec3f(tap(t0, a).r, tap(t0, v.uv).g, tap(t0, b).b);
  let i = vec3f(f32(all(a > vec2f(0.)) && all(a < vec2f(1.))), 1., f32(all(b > vec2f(0.)) && all(b < vec2f(1.)))); return vec4f(c * i + (1. - i) * .9, 1.);
}

// свет и цвет. p0: контраст, света, тени, белые   p1: чёрные, сочность, насыщенность, экспозиция   p2: баланс белого
fn hill(p: f32) -> f32 { let q = clamp(p, 0., 1.); return 9.5 * q * (1. - q) * (1. - q) * (1. - q); }
fn bend(p0: f32) -> f32 {
  var p = p0; let k = U.p[0];
  if (p < 1.) { let e = 1. + select(.5, .7, k.x > 0.) * k.x; let m = .46; p = select(1. - (1. - m) * pow((1. - p) / (1. - m), e), m * pow(p / m, e), p < m); }
  p += k.z * select(.09, .18, k.z > 0.) * hill(p); if (k.y > 0.) { p += k.y * .09 * hill(1. - p); } else if (p > .6) { let t = (p - .6) / .4; p = .6 + .4 * t / (1. - k.y * .42 * t); }
  p += k.w * .16 * p * p; let d = 1. - clamp(p, 0., 1.); return max(p + U.p[1].x * .10 * d * d * d * d, 0.);
}
@fragment fn adjust(v: V) -> @location(0) vec4f {
  var c = max(tap(t0, v.uv), vec3f(0.)) * U.p[2].xyz; let e = U.p[1].w; let y = dot(c, LW) * e; let n = pow(bend(pow(max(y, 0.), 1. / 2.2)), 2.2);
  // чёрное без цвета поднимается серым
  c = (c * e * n + vec3f(1e-4) * n) / (y + 1e-4) / e;
  let l = dot(c, LW); let hi = max(c.r, max(c.g, c.b)); let s = (hi - min(c.r, min(c.g, c.b))) / max(hi, 1e-5); return vec4f(max(mix(vec3f(l), c, max((1. + U.p[1].z) * (1. + U.p[1].y * (1. - s) * .9), 0.)), vec3f(0.)), 1.);
}
