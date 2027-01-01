// Лук: готовый цвет и тон. Числа в look.rs.
// p0: контраст, чёрное, белое, гамма   p1: теням, сила   p2: серединам, настроение   p3: светам, виньетка   p4: насыщенность, сочность, чёрно-белый
// p5: веса чёрно-белого   p6..8: тёплые, зелёные, синие: поворот в радианах, насыщенность, яркость   p9: середина и размер кадра   p10: оси кадра   p11: плёнка, перспектива
fn top(c: vec3f) -> f32 { return max(c.r, max(c.g, c.b)); }
fn hue_of(c: vec3f, hi: f32, d: f32) -> f32 { if (d < 1e-4) { return 0.; } var h = 0.; if (hi == c.r) { h = (c.g - c.b) / d; } else if (hi == c.g) { h = 2. + (c.b - c.r) / d; } else { h = 4. + (c.r - c.g) / d; } return fract(h / 6.) * 360.; }
fn near(h: f32, mid: f32, wide: f32) -> f32 { let d = abs(h - mid); return 1. - smoothstep(wide * .35, wide, min(d, 360. - d)); }
// поворот вокруг серой оси
fn spin(c: vec3f, a: f32) -> vec3f { let k = vec3f(.57735); return c * cos(a) + cross(k, c) * sin(a) + k * dot(k, c) * (1. - cos(a)); }
@fragment fn look(v: V) -> @location(0) vec4f {
  let src = max(tap(t0, v.uv), vec3f(0.)); let over = max(1., top(src)); var was = to_srgb(src / over); var c = was; let P = U.p[0]; let mood = U.p[2].w;
  let hi = top(c); let d = hi - min(c.r, min(c.g, c.b)); let s = smoothstep(.03, .22, d / max(hi, 1e-4)); let h = hue_of(c, hi, d); let w = vec3f(near(h, 24., 46.), near(h, 104., 66.), near(h, 214., 62.)) * s;
  // чёрно-белый всегда без цвета: сила меняет только тон
  if (U.p[4].z > .5) { was = vec3f(dot(was, LW)); c = vec3f(max(dot(c, U.p[5].xyz), 0.)); }
  else {
    c = max(spin(c, w.x * U.p[6].x + w.y * U.p[7].x + w.z * U.p[8].x), vec3f(0.)); let l = dot(c, LW);
    let sat = U.p[4].x * mix(1., 1. + U.p[4].y, 1. - d / max(hi, 1e-4)) * (1. + w.x * (U.p[6].y - 1.) + w.y * (U.p[7].y - 1.) + w.z * (U.p[8].y - 1.)) * (1. + .12 * mood);
    c = max(vec3f(l) + (c - l) * sat, vec3f(0.)) * (1. + w.x * U.p[6].z + w.y * U.p[7].z + w.z * U.p[8].z);
  }
  // настроение: влево темнее, холоднее и плотнее, вправо светлее, теплее и воздушнее
  c = pow(clamp(c, vec3f(0.), vec3f(1.)), vec3f(P.w * exp2(-select(.40, .62, mood > 0.) * mood))); let k = P.x + .08 * max(-mood, 0.) - .10 * max(mood, 0.);
  if (k > 0.) { c = mix(c, c * c * (3. - 2. * c), k); } else { c = mix(c, .5 + (c - .5) * .62, -k); }
  c = P.y + .03 * max(mood, 0.) + c * (P.z - P.y - .03 * max(mood, 0.));
  let l = clamp(dot(c, LW), 0., 1.); let a = (1. - l) * (1. - l) * smoothstep(0., .10, l + .04); let b = 4. * l * (1. - l); let e = l * l * (1. - .55 * smoothstep(.86, 1., l));
  c += U.p[1].xyz * a * 1.5 + U.p[2].xyz * b + U.p[3].xyz * e + vec3f(.026, .006, -.030) * mood * b;
  // углы темнеют по кадру, а не по всему снимку
  if (U.p[3].w > 0.) { let o = v.uv * U.p[11].xy - U.p[9].xy; let g0 = vec2f(dot(U.p[10].xy, o), dot(U.p[10].zw, o)); let g = g0 / max(1. - dot(U.p[11].zw, g0), .02) / U.p[9].zw * 2.; c *= 1. - U.p[3].w * smoothstep(.45, 1.9, dot(g, g)) * 1.6; }
  return vec4f(to_lin(clamp(mix(was, c, U.p[1].w), vec3f(0.), vec3f(1.))) * over, 1.);
}
