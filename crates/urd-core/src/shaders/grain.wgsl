// Снимок из зёрен. Кристаллы разбросаны случайно (пуассоновский поток по ячейкам); точка светлая, если её накрыл хотя бы один.
// Число кристаллов подобрано так, что накрытая доля равна яркости отпечатка в этом месте: издали это снова снимок.
// Модель: Newson, Delon, Galerne, 2017. Реализация своя.
// p0: размер выхода xy, мкм на пиксель, радиус кристалла   p1: кадр в мкм xy, центр вида в мкм zw
// p2: дробная часть центра внутри ячейки xy, сторона ячейки, форма   p3: ячейка центра xy, проб за проход, номер первой пробы   p4.x: цвет
fn pcg(a: vec3u) -> vec3u {
  var v = a * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; return v;
}
fn rnd(c: vec2i, k: i32) -> vec3f { return vec3f(pcg(vec3u(u32(c.x + 100000), u32(c.y + 100000), u32(k)))) * (1. / 4294967296.); }

fn silver(q: vec2f, ch: i32) -> f32 {
  let r0 = U.p[0].w; let cs = U.p[2].z; let shape = i32(U.p[2].w); let base = vec2i(U.p[3].xy);
  let cf = floor(q / cs); let f = q - cf * cs; let c0 = base + vec2i(cf); let sd = vec2i(step(vec2f(cs * .5), f) * 2. - 1.);
  var keep = 1.;
  for (var j = 0; j < 4; j++) {
    let d = vec2i(j & 1, j >> 1u) * sd; let c = c0 + d; let uv = (vec2f(c) + .5) * cs / U.p[1].xy;
    if (any(uv < vec2f(0.)) || any(uv > vec2f(1.))) { continue; }
    let u = clamp(tap(t0, uv)[ch], .002, .985); let lam = -log(1. - u) * cs * cs / (3.14159265 * r0 * r0);
    let sq = ch * 4096; let h = rnd(c, sq); var p = exp(-lam); var s = p; var n = 0;
    while (h.x > s && n < 44) { n++; p *= lam / f32(n); s += p; }
    for (var k = 1; k <= n; k++) {
      let a = rnd(c, sq + k * 2); let b = rnd(c, sq + k * 2 + 1); var e = f - vec2f(d) * cs - a.xy * cs;
      let g = sqrt(-2. * log(a.z + 1e-6)) * cos(6.2831853 * b.x); let sg = select(.28, .14, shape == 2);
      let r = r0 * min(exp(sg * g - sg * sg), select(1.7, 1.38, shape == 2));
      if (dot(e, e) > r * r * 2.1) { continue; }
      let an = b.y * 6.2831853; let co = cos(an); let si = sin(an); e = vec2f(co * e.x + si * e.y, co * e.y - si * e.x) / r;
      if (shape == 0) { let st = mix(.78, 1.28, b.z); e *= vec2f(st, 1. / st); let w = e * e * e * e; if (w.x + w.y < .718) { return 1.; } }
      else if (shape == 1) { e = abs(e); if (max(e.x, e.x * .5 + e.y * .866) < .952) { return 1.; } }
      else { keep *= smoothstep(.53, 1.44, length(e)); }
    }
  }
  return 1. - keep;
}

@fragment fn grain(v: V) -> @location(0) vec4f {
  let res = U.p[0].xy; let um = U.p[0].z; let was = select(textureLoad(acc, vec2i(v.pos.xy), 0), vec4f(0.), U.p[3].w < .5);   // первая проба начинает с чистого листа
  let px = v.pos.xy - res * .5; let at = U.p[1].zw + px * um;
  if (any(at < vec2f(0.)) || any(at > U.p[1].xy)) { return vec4f(0.); }
  let n = i32(U.p[3].z); let first = i32(U.p[3].w); var a = vec3f(0.);
  for (var i = 0; i < n; i++) {
    let j = fract(vec2f(.5) + f32(first + i) * vec2f(.754877666, .569840291)) - .5; let q = U.p[2].xy + (px + j) * um;
    if (U.p[4].x > .5) { a += vec3f(silver(q, 0), silver(q, 1), silver(q, 2)); } else { a += vec3f(silver(q, 1)); }
  }
  let all = was.a + f32(n);
  return vec4f(was.rgb + (a - was.rgb * f32(n)) / all, all);
}

// вид: t0 отпечаток без зерна, t1 исходный снимок, acc накопленное зерно. p4.y: сколько проб нужно, p4.z: 0 плёнка, 1 исходный
@fragment fn view(v: V) -> @location(0) vec4f {
  let uv = (U.p[1].zw + (v.pos.xy - U.p[0].xy * .5) * U.p[0].z) / U.p[1].xy;
  if (any(uv < vec2f(0.)) || any(uv > vec2f(1.))) { return vec4f(U.p[5].xyz, 1.); }
  if (U.p[4].z > .5) { return vec4f(clamp(cubic(t1, uv), vec3f(0.), vec3f(1.)), 1.); }
  let g = textureLoad(acc, vec2i(v.pos.xy), 0); let need = U.p[4].y; let w = min(1., 1.12 * g.a / (g.a + need * .12 + 1e-6));
  return vec4f(to_srgb(mix(cubic(t0, uv), g.rgb, select(w, 0., need < .5))), 1.);
}
