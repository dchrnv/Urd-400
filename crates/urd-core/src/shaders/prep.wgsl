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
