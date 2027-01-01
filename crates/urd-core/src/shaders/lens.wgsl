// Силуэт человека в крупном размере (им пользуется «Глубина света») и характер старого стекла.
fn tap4(t: texture_2d<f32>, uv: vec2f) -> vec4f { return textureSampleLevel(t, smp, uv, 0.); }

// t0 снимок, t1 карта, t2 как край выражается через цвет, t3 край людей в крупном размере. p0.x: 0 без него, 1 с ним, 2 снимок ещё крупнее
@fragment fn cut(v: V) -> @location(0) vec4f {
  let m = tap(t1, v.uv); let k = tap4(t2, v.uv); var a = clamp(dot(k.rgb, tap(t0, v.uv)) + k.a, 0., 1.);
  if (U.p[0].x > .5) { let f = clamp(cubic(t3, v.uv).r, 0., 1.); if (U.p[0].x < 1.5) { a = f; } a *= smoothstep(.0, .01, f) * smoothstep(.0, .02, m.g + m.b * .1); }
  return vec4f(m.r, select(a, 0., m.b < .01), m.b, 1.);
}

// стекло: p0 окраска краёв, сияние, виньетка, вуаль   p1 оттенок, контраст   p2 насыщенность, мелкий контраст, мягкость краёв, открытость   p3 насколько тают края, ровная мягкость
// t0 сцена, t1 чуть размытая, t2 и t3 сияние вблизи и вдали, acc размытая сильнее
@fragment fn glass(v: V) -> @location(0) vec4f {
  let e = v.uv - .5; let r2 = dot(e, e) * 2.; let op = U.p[2].w; let ca = U.p[0].x * .0022 * r2;
  var c = vec3f(tap(t0, .5 + e * (1. - ca)).r, tap(t0, v.uv).g, tap(t0, .5 + e * (1. + ca)).b); let b = tap(t1, v.uv);
  c += (c - b) * U.p[2].y * .8; c = mix(c, b, clamp(U.p[2].z * r2 * r2 * (.3 + .7 * op) + max(U.p[0].y - .9, 0.) * .28 * op, 0., .8));
  let melt = clamp(U.p[3].x * op * smoothstep(.06, .62, r2), 0., 1.); c = mix(mix(c, b, min(melt * 2., 1.)), textureLoad(acc, vec2i(v.pos.xy), 0).rgb, smoothstep(.35, 1., melt)); c = mix(c, b, U.p[3].y * op);
  c = max(c, vec3f(0.)) + U.p[0].y * op * (tap(t2, v.uv) * .15 + tap(t3, v.uv) * .15);
  c *= exp2(-U.p[0].z * (.2 + .8 * op) * r2 * r2 * 1.1); let veil = U.p[0].w * op; c = (c * (1. - veil) + veil * .16) * U.p[1].xyz;
  let l = max(dot(c, LW), 1e-5); let k = .18 * pow(l / .18, U.p[1].w) / l; return vec4f(max(mix(vec3f(l), c, U.p[2].x), vec3f(0.)) * k, 1.);
}
