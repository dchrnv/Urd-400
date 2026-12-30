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
// кадр: p8 как лист повёрнут относительно плёнки, p7.zw как он наклонён, p9 размер листа и середина вида на нём
fn lay(d: vec2f) -> vec2f { return vec2f(dot(U.p[8].xy, d), dot(U.p[8].zw, d)) / max(1. + dot(U.p[7].zw, d), .02); }
fn off(at: vec2f, sh: vec2f) -> bool { return any(at < vec2f(0.)) || any(at > U.p[1].xy) || any(sh < vec2f(0.)) || any(sh > U.p[9].xy); }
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

// ---- узоры сеткой. Точка берёт цвет из середины своей ячейки; издали ячейки снова складываются в снимок
fn ton(p: vec2f) -> vec3f { return tap(t0, clamp(p / U.p[1].xy, vec2f(0.), vec2f(1.))); }
// цвет для ячейки: больше от самого места, меньше от её середины, иначе края предметов идут ступеньками
fn cel(m: vec2f, p: vec2f) -> vec3f { return mix(ton(m), ton(p), .75); }
fn odd(a: i32, n: i32) -> i32 { return ((a % n) + n) % n; }
// ячейка своего цвета пропускает больше, чужих меньше, но в среднем ровно столько, сколько было света
fn pane(t: vec3f, ch: i32, share: vec3f) -> vec3f { let on = min(mix(vec3f(1.), 1. / share, .74), 1. / max(t, vec3f(1e-3))); var f = (1. - share * on) / (1. - share); f[ch] = on[ch]; return t * f; }
// точка подсолнуха: n-я по счёту стоит на расстоянии sqrt(n), повёрнутая на n золотых углов
fn gold(n: i32) -> f32 { return f32(u32(n) * 2654435769u) * (1. / 4294967296.); }
fn sunflower(p: vec2f, ch: i32) -> f32 {
  let c = U.p[0].w; let o = U.p[1].xy * .5 + vec2f(cos(f32(ch) * 2.1), sin(f32(ch) * 2.1)) * c * .35; let q = (p - o) / c; let r2 = dot(q, q); let t = fract(atan2(q.y, q.x) / 6.2831853 + 1.);
  let e = max(2., floor(log2(max(r2, 1.) * 7.02) / 1.38848)); let f0 = round(pow(1.6180340, e) / 2.2360680); let f1 = round(pow(1.6180340, e + 1.) / 2.2360680);
  let a0 = gold(i32(f0)) - round(gold(i32(f0))); let a1 = gold(i32(f1)) - round(gold(i32(f1))); let det = a0 * f1 - a1 * f0; let m = floor(vec2f(t * f1 - a1 * r2, a0 * r2 - t * f0) / det);
  for (var y = -1; y < 3; y++) { for (var x = -1; x < 3; x++) {
    let n = i32(round((m.x + f32(x)) * f0 + (m.y + f32(y)) * f1)); if (n < 0) { continue; } let an = gold(n) * 6.2831853; let g = sqrt(f32(n) + .5) * vec2f(cos(an), sin(an)); let d = 1. - ton(o + g * c)[ch];
    if (distance(q, g) < sqrt(d) * (1. + .27 * d * d * d * d * d * d)) { return 0.; }
  } }
  return 1.;
}
fn mesh(p: vec2f, kind: i32) -> vec3f {
  let c = U.p[0].w;
  switch kind {
    case 10: { // автохром: крашеный крахмал вразброс
      let g = p / c; let i = vec2i(floor(g)); var a = 9.; var b = 9.; var at = vec2i(0);
      for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) { let k = i + vec2i(x, y); let d = distance(g, vec2f(k) + rnd(k, 5).xy); if (d < a) { b = a; a = d; at = k; } else { b = min(b, d); } } }
      return pane(cel((vec2f(at) + .5) * c, p), i32(rnd(at, 9).x * 2.9999), vec3f(.3333)) * select(1.05, .45, b - a < .07);
    }
    case 11: { let g = vec2f(.9205 * p.x + .3907 * p.y, -.3907 * p.x + .9205 * p.y) / c; let f = fract(g); let k = floor(g); let s = vec3f(.36, .32, .32); let m = (k + vec2f(.68, .5)) * c; let t = cel(vec2f(.9205 * m.x - .3907 * m.y, .3907 * m.x + .9205 * m.y), p); if (f.x < .36) { return pane(t, 0, s); } return pane(t, select(2, 1, f.y < .5), s); }
    case 12: { let i = vec2i(floor(p / c)); let k = (i.x & 1) + (i.y & 1) * 2; return pane(cel((vec2f(i) + .5) * c, p), select(select(1, 2, k == 3), 0, k == 0), vec3f(.25, .5, .25)); }
    case 13: { let i = vec2i(floor(p / c)); let x = odd(i.x, 6); let y = odd(i.y, 6); // 0 красный, 1 зелёный, 2 синий: читается справа налево
      var r = array<u32, 6>(1u + (2u << 4u) + (1u << 8u) + (1u << 12u) + (0u << 16u) + (1u << 20u), 0u + (1u << 4u) + (0u << 8u) + (2u << 12u) + (1u << 16u) + (2u << 20u), 1u + (2u << 4u) + (1u << 8u) + (1u << 12u) + (0u << 16u) + (1u << 20u), 1u + (0u << 4u) + (1u << 8u) + (1u << 12u) + (2u << 16u) + (1u << 20u), 2u + (1u << 4u) + (2u << 8u) + (0u << 12u) + (1u << 16u) + (0u << 20u), 1u + (0u << 4u) + (1u << 8u) + (1u << 12u) + (2u << 16u) + (1u << 20u));
      return pane(cel((vec2f(i) + .5) * c, p), i32((r[y] >> (u32(x) * 4u)) & 15u), vec3f(.2222, .5556, .2222)); }
    case 14: { // соты
      let g = p / c; let rs = .8660254; let ra = round(g.y / rs); var best = 9.; var at = vec2f(0.); var id = vec2i(0);
      for (var y = -1; y < 2; y++) { let ry = ra + f32(y); let sh = .5 * f32(odd(i32(ry), 2)); let cx = round(g.x - sh); let m = vec2f(cx + sh, ry * rs); let d = distance(g, m); if (d < best) { best = d; at = m; id = vec2i(i32(cx) - (i32(ry) - odd(i32(ry), 2)) / 2, i32(ry)); } }
      return pane(cel(at * c, p), odd(id.x - id.y, 3), vec3f(.3333));
    }
    case 15: { let i = vec2i(floor(p / c)); let k = ((i.x >> 1u) & 1) + ((i.y >> 1u) & 1) * 2; return pane(cel((vec2f(i) + .5) * c, p), select(select(1, 2, k == 3), 0, k == 0), vec3f(.25, .5, .25)); }
    case 20: { return vec3f(sunflower(p, 0), sunflower(p, 1), sunflower(p, 2)); }
    case 21: { var r = vec3f(0.); let t = ton(p); for (var i = 0; i < 3; i++) { let o = U.p[1].xy * vec2f(.5, .46) + vec2f(cos(f32(i) * 2.1 + .5), sin(f32(i) * 2.1 + .5)) * c * (.55 + .3 * f32(i)); r[i] = step(1. - t[i], abs(fract(distance(p, o) / c) - .5) * 2.); } return r; }
    default: { var r = vec3f(0.); let t = ton(p); for (var i = 0; i < 3; i++) { let g = turn2(p, .32 + f32(i) * .09) / c; let y = g.y + 1.1 * sin(g.x * .115 + f32(i)) + .55 * sin(g.x * .047 + g.y * .06); r[i] = step(1. - t[i], abs(fract(y) - .5) * 2.); } return r; }
  }
}
fn turn2(p: vec2f, a: f32) -> vec2f { return vec2f(cos(a) * p.x - sin(a) * p.y, sin(a) * p.x + cos(a) * p.y); }

@fragment fn grain(v: V) -> @location(0) vec4f {
  let res = U.p[0].xy; let um = U.p[0].z; let was = select(textureLoad(acc, vec2i(v.pos.xy), 0), vec4f(0.), U.p[3].w < .5);   // первая проба начинает с чистого листа
  let px = v.pos.xy - res * .5; let at = U.p[1].zw + lay(px * um); let sh = U.p[9].zw + px * um;
  if (off(at, sh)) { return vec4f(0.); }
  let n = i32(U.p[3].z); let first = i32(U.p[3].w); var a = vec3f(0.);
  for (var i = 0; i < n; i++) {
    let j = fract(vec2f(.5) + f32(first + i) * vec2f(.754877666, .569840291)) - .5; let q = U.p[2].xy + lay((px + j) * um);
    if (U.p[2].w > 9.) { a += mesh(clamp(U.p[1].zw + lay((px + j) * um), vec2f(0.), U.p[1].xy), i32(U.p[2].w)); }
    else if (U.p[4].x > .5) { a += vec3f(silver(q, 0), silver(q, 1), silver(q, 2)); } else { a += vec3f(silver(q, 1)); }
  }
  let all = was.a + f32(n);
  return vec4f(was.rgb + (a - was.rgb * f32(n)) / all, all);
}

// пересветы тёплым, провалы холодным
fn mark(c: vec3f) -> vec3f { if (U.p[7].y < .5) { return c; } if (max(c.r, max(c.g, c.b)) >= .995) { return vec3f(1., .45, .25); } if (max(c.r, max(c.g, c.b)) <= .008) { return vec3f(.22, .42, .95); } return c; }
// вид: t0 отпечаток без зерна, t1 исходный снимок, acc накопленное зерно. p4.y: сколько проб нужно, p4.z: доля экрана с исходным снимком, p4.w: насколько проступает узор
fn shot(v: V) -> vec4f {
  let d = (v.pos.xy - U.p[0].xy * .5) * U.p[0].z; let at = U.p[1].zw + lay(d); let sh = U.p[9].zw + d; let uv = at / U.p[1].xy;
  if (v.pos.x < U.p[4].z * U.p[0].x) { return vec4f(clamp(cubic(t1, uv), vec3f(0.), vec3f(1.)), 1.); }
  let g = textureLoad(acc, vec2i(v.pos.xy), 0); let need = U.p[4].y; let w = min(1., 1.12 * g.a / (g.a + need * .12 + 1e-6));
  let c = mix(cubic(t0, uv), g.rgb, select(w, 0., need < .5) * U.p[4].w); if (U.p[6].x < .5) { return vec4f(mark(to_srgb(c)), 1.); }
  let long = max(U.p[9].x, U.p[9].y); let m = material(c, sh / long, U.p[9].xy / long); return vec4f(mark(clamp(m, vec3f(0.), vec3f(1.))), 1.);
}

// лист целиком. t2 рамка, цвет умножен на плотность; p10: размер листа и место снимка на нём, p11.x: есть ли рамка
@fragment fn view(v: V) -> @location(0) vec4f {
  let d = (v.pos.xy - U.p[0].xy * .5) * U.p[0].z; let at = U.p[1].zw + lay(d); let sh = U.p[9].zw + d;
  if (U.p[11].x < .5) { if (off(at, sh)) { return vec4f(U.p[5].xyz, 1.); } return shot(v); }
  let b = sh + U.p[10].zw; if (any(b < vec2f(0.)) || any(b > U.p[10].xy)) { return vec4f(U.p[5].xyz, 1.); }
  let m = textureLoad(t2, vec2i(v.pos.xy), 0); if (m.a > .998) { return vec4f(m.rgb, 1.); } return vec4f(m.rgb + shot(v).rgb * (1. - m.a), 1.);
}
