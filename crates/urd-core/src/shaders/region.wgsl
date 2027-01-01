// Место снимка, на которое смотрят вблизи. p0: начало места на снимке xy и его размер zw, в долях   p1.x: чёрно-белое
// как отпечаток откликается на снимок: наклон в окошке пять на пять. Размыто объективом: наклон почти нулевой, и лишняя резкость туда не вернётся
fn key(c: vec3f) -> vec3f { return select(c, vec3f(dot(c, vec3f(.299, .587, .114))), U.p[1].x > .5); }
// t0 отпечаток, t1 снимок, оба в размере окна
@fragment fn reply(v: V) -> @location(0) vec4f {
  let q = U.p[0].xy + v.uv * U.p[0].zw; let px = 1. / vec2f(textureDimensions(t1)); var x = vec3f(0.); var y = x; var xx = x; var xy = x; var n = 0.;
  for (var j = -2; j < 3; j++) { for (var i = -2; i < 3; i++) { let at = q + vec2f(f32(i), f32(j)) * px; let w = exp(-f32(i * i + j * j) * .2); let a = key(tap(t1, at)); let b = to_srgb(tap(t0, at)); x += a * w; y += b * w; xx += a * a * w; xy += a * b * w; n += w; } }
  x /= n; y /= n; return vec4f(clamp((xy / n - x * y) / (xx / n - x * x + 1.5e-5), vec3f(0.), vec3f(4.)), 1.);
}
// t0 отпечаток, t1 снимок, t2 отклик, t3 это место, поднятое
@fragment fn blend(v: V) -> @location(0) vec4f {
  let q = U.p[0].xy + v.uv * U.p[0].zw; let more = key(cubic(t3, v.uv)) - key(cubic(t1, q)); let was = to_srgb(max(cubic(t0, q), vec3f(0.)));
  return vec4f(to_lin(clamp(was + more * tap(t2, v.uv), vec3f(0.), vec3f(1.))), 1.);
}
// поднятый кусок встаёт на своё место: p2 его начало и размер в долях места
@fragment fn stamp(v: V) -> @location(0) vec4f { let q = (v.uv - U.p[2].xy) / U.p[2].zw; if (any(q < vec2f(0.)) || any(q >= vec2f(1.))) { discard; } return vec4f(tap(t0, q), 1.); }
@fragment fn plain(v: V) -> @location(0) vec4f { return vec4f(clamp(cubic(t0, v.uv), vec3f(0.), vec3f(1.)), 1.); }
