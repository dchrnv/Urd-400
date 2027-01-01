// Снимок из зёрен. Кристаллы разбросаны случайно (пуассоновский поток по ячейкам); точка светлая, если её накрыл хотя бы один.
// Число кристаллов подобрано так, что накрытая доля равна яркости отпечатка в этом месте: издали это снова снимок.
// Модель: Newson, Delon, Galerne, 2017. Реализация своя.
// Слоёв несколько, как в толще эмульсии: каждая проба видит один из них, а вместе они держат полутон и вблизи.
// Складывается плотность, а не свет: доля накрытого считается по тону, каким его видит глаз. Иначе одно зерно в тени горит, как звезда.
// p0: размер выхода xy, мкм на пиксель, радиус кристалла   p1: кадр в мкм xy, центр вида в мкм zw
// p2: дробная часть центра внутри ячейки xy, сторона ячейки, форма   p3: ячейка центра xy, проб за проход, номер первой пробы   p4.x: цвет
// p12: место вблизи, поднятое отдельно: начало и обратный размер в долях снимка   p13.x: слоёв, p13.y: смотрят в лупу, а не печатают файл
fn pcg(a: vec3u) -> vec3u {
  var v = a * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; return v;
}
// кадр: p8 как лист повёрнут относительно плёнки, p7.zw как он наклонён, p9 размер листа и середина вида на нём
fn lay(d: vec2f) -> vec2f { return vec2f(dot(U.p[8].xy, d), dot(U.p[8].zw, d)) / max(1. + dot(U.p[7].zw, d), .02); }
fn off(at: vec2f, sh: vec2f) -> bool { return any(at < vec2f(0.)) || any(at > U.p[1].xy) || any(sh < vec2f(0.)) || any(sh > U.p[9].xy); }
fn rnd(c: vec2i, k: i32) -> vec3f { return vec3f(pcg(vec3u(u32(c.x + 100000), u32(c.y + 100000), u32(k)))) * (1. / 4294967296.); }

fn spot(uv: vec2f) -> vec2f { return (uv - U.p[12].xy) * U.p[12].zw; }
fn silver(q: vec2f, ch: i32, floor_: i32) -> f32 { return bed(q, ch, floor_, U.p[0].w, U.p[2].z, i32(U.p[2].w), vec2i(U.p[3].xy), -1.); }
// даль `even`: ровная засветка вместо снимка
fn bed(q: vec2f, ch: i32, floor_: i32, r0: f32, cs: f32, shape: i32, base: vec2i, even: f32) -> f32 {
  let cf = floor(q / cs); let f = q - cf * cs; let c0 = base + vec2i(cf); let sd = vec2i(step(vec2f(cs * .5), f) * 2. - 1.);
  var keep = 1.;
  for (var j = 0; j < 4; j++) {
    let d = vec2i(j & 1, j >> 1u) * sd; let c = c0 + d; let uv = (vec2f(c) + .5) * cs / U.p[1].xy;
    if (any(uv < vec2f(0.)) || any(uv > vec2f(1.))) { continue; }
    var u = even; if (even < 0.) { u = clamp(to_srgb(tap(t0, spot(uv)))[ch], .004, .992); } if (shape == 2) { u = 1. - u; } let lam = -log(1. - u) * cs * cs / (3.14159265 * r0 * r0);
    let sq = ch * 4096 + floor_ * 65536; let h = rnd(c, sq); var p = exp(-lam); var s = p; var n = 0;
    while (h.x > s && n < 44) { n++; p *= lam / f32(n); s += p; }
    for (var k = 1; k <= n; k++) {
      let a = rnd(c, sq + k * 2); let b = rnd(c, sq + k * 2 + 1); var e = f - vec2f(d) * cs - a.xy * cs;
      let g = sqrt(-2. * log(a.z + 1e-6)) * cos(6.2831853 * b.x); let sg = select(.28, .14, shape == 2);
      let r = r0 * min(exp(sg * g - sg * sg), select(1.7, 1.38, shape == 2));
      if (dot(e, e) > r * r * 2.1) { continue; }
      let an = b.y * 6.2831853; let co = cos(an); let si = sin(an); e = vec2f(co * e.x + si * e.y, co * e.y - si * e.x) / r;
      if (shape == 0) { let st = mix(.78, 1.28, b.z); e *= vec2f(st, 1. / st); let w = e * e * e * e; if (w.x + w.y < .718) { return 1.; } }
      else if (shape == 1) { e = abs(e); if (max(e.x, e.x * .5 + e.y * .866) < .952) { return 1.; } }
      else { let w = atan2(e.y, e.x); keep *= smoothstep(.8, 1.19, length(e) * (1. + .11 * sin(2. * w + a.x * 6.28) + .08 * sin(3. * w + a.y * 6.28))); }   // облачко красителя: комок с чётким краем
    }
  }
  return select(1. - keep, keep, shape == 2);   // краситель закрывает свет, серебро на отпечатке его открывает
}

// ---- сетки. Чёрная пластина, на ней ячейки. У ячейки один цвет и одна яркость, снимка внутри неё нет: он складывается только издали
fn ton(p: vec2f) -> vec3f { return tap(t0, spot(clamp(p / U.p[1].xy, vec2f(0.), vec2f(1.)))); }
// свет, который собрала вся ячейка
fn lot(m: vec2f, r: f32) -> vec3f { return (ton(m) * 2. + ton(m + vec2f(r, r)) + ton(m + vec2f(-r, r)) + ton(m + vec2f(r, -r)) + ton(m - vec2f(r, r))) / 6.; }
fn odd(a: i32, n: i32) -> i32 { return ((a % n) + n) % n; }
// Ячейка светит своим цветом, тем ярче, чем больше света на неё пришлось. Когда ей уже некуда ярче, она белеет.
// area: какую долю пластины занимают красные, зелёные и синие ячейки; остальное чёрное. p4.w: лампа за пластиной
fn shine(light: vec3f, area: vec3f, dye: bool) -> vec3f {
  let all = area.x + area.y + area.z; let close = max(1. - U.p[13].y, smoothstep(.04, .5, U.p[0].z / U.p[0].w * select(1., 3., U.p[2].w > 20.))); let l = light * mix(.25, 1.1875, U.p[4].w) * mix(.42, 1., close);   // когда смотришь в лупу, глаз привыкает к свету, и ячейки показывают свой цвет
  let t = min(l / (all + (1. - all) * l), vec3f(1.)) * all;   // средние тона не темнеют, самые светлые прижаты: чёрное между ячейками света не даёт
  if (dye) { return max(vec3f(1.3997 * t.x - .1053 * t.y - .2944 * t.z, -.3967 * t.x + 1.4915 * t.y - .0948 * t.z, -.0225 * t.x - .23 * t.y + 1.2525 * t.z), vec3f(0.)); } return t;
}
fn tint(y: vec3f, dye: bool) -> vec3f { if (!dye) { return y; } return vec3f(dot(y, vec3f(.74, .08, .18)), dot(y, vec3f(.20, .70, .10)), dot(y, vec3f(.05, .13, .82))); }   // крахмал красили оранжевым, зелёным и фиолетовым
fn glow(light: vec3f, ch: i32, area: vec3f, dye: bool) -> vec3f {
  let all = area.x + area.y + area.z; let t = shine(light, area, dye);
  var y = clamp((t - area) / (all - area), vec3f(0.), vec3f(1.)); y[ch] = min(t[ch] / area[ch], 1.);
  return tint(y, dye);
}
// за цветом лежит серебро: где темнее, там его больше. Видно, только если подойти совсем близко
fn plate(c: vec3f, p: vec2f, k: i32) -> vec3f {
  let far = smoothstep(1.2, 3.5, U.p[0].z); if (far >= 1.) { return c; } let cs = 5.2; let u = mix(.5, .96, sqrt(clamp(max(c.x, max(c.y, c.z)), 0., 1.))); let b = floor(U.p[1].zw / cs);
  return c * mix(bed(p - b * cs, 0, k, 1.3, cs, 0, vec2i(b), u) / u, 1., far);
}
// квадратная ячейка со скруглёнными углами
fn box(f: vec2f) -> bool { let q = max(abs(f - .5) - .3, vec2f(0.)); return dot(q, q) < .0225; }
// издали, когда ячейка мельче точки экрана, глаз видит только сумму: ни ряби, ни разводов
fn mesh(p: vec2f, kind: i32, k: i32) -> vec3f {
  let far = smoothstep(1.6, 5., U.p[0].z / U.p[0].w * select(1., 3., kind > 20)); if (far <= 0.) { return near(p, kind, k); }
  var area = vec3f(.2821); var dye = false; switch kind { case 10: { area = vec3f(.2367); dye = true; } case 11: { area = vec3f(.32, .276, .276); } case 12, 15: { area = vec3f(.1977, .3953, .1977); } case 13: { area = vec3f(.1757, .4393, .1757); } case 14: {} default: { area = vec3f(.3); dye = kind == 16; } }
  let sum = tint(min(shine(ton(p), area, dye), vec3f(area.x + area.y + area.z)), dye); if (far >= 1.) { return sum; } return mix(near(p, kind, k), sum, far);
}
fn near(p: vec2f, kind: i32, k: i32) -> vec3f {
  let c = U.p[0].w;
  switch kind {
    case 10: { // автохром: крашеные крупинки крахмала вразброс, между ними угольная пыль, за ними серебро
      let g = p / c; let i = vec2i(floor(g)); var a = 9.; var b = 9.; var at = vec2i(0); var m = vec2f(0.);
      for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) { let n = i + vec2i(x, y); let o = vec2f(n) + .1 + rnd(n, 5).xy * .8; let d = distance(g, o); if (d < a) { b = a; a = d; at = n; m = o; } else { b = min(b, d); } } }
      if (b - a < .12 || a > .66) { return vec3f(0.); } return plate(glow(lot(m * c, c * .28), i32(rnd(at, 9).x * 2.9999), vec3f(.2367), true), p, k);
    }
    case 11: { let g = vec2f(.9205 * p.x + .3907 * p.y, -.3907 * p.x + .9205 * p.y) / c; let f = fract(g); let n = floor(g); let s = vec3f(.32, .276, .276); var ch = 0; var m = vec2f(.18, .5); var h = vec2f(.16, .5); if (f.x < .36) { m.y = f.y; } else { ch = select(2, 1, f.y < .5); m = vec2f(.68, select(.75, .25, f.y < .5)); h = vec2f(.3, .23); }
      if (any(abs(f - m) > h)) { return vec3f(0.); } let w = (n + m) * c; return plate(glow(lot(vec2f(.9205 * w.x - .3907 * w.y, .3907 * w.x + .9205 * w.y), c * .13), ch, s, false), p, k); }
    case 12, 15: { let i = vec2i(floor(p / c)); if (!box(fract(p / c))) { return vec3f(0.); } let q = select(i, vec2i(i.x >> 1u, i.y >> 1u), kind == 15); let n = (q.x & 1) + (q.y & 1) * 2; return glow(lot((vec2f(i) + .5) * c, c * .3), select(select(1, 2, n == 3), 0, n == 0), vec3f(.1977, .3953, .1977), false); }
    case 13: { let i = vec2i(floor(p / c)); if (!box(fract(p / c))) { return vec3f(0.); } let x = odd(i.x, 6); let y = odd(i.y, 6); // 0 красный, 1 зелёный, 2 синий: читается справа налево
      var r = array<u32, 6>(1u + (2u << 4u) + (1u << 8u) + (1u << 12u) + (0u << 16u) + (1u << 20u), 0u + (1u << 4u) + (0u << 8u) + (2u << 12u) + (1u << 16u) + (2u << 20u), 1u + (2u << 4u) + (1u << 8u) + (1u << 12u) + (0u << 16u) + (1u << 20u), 1u + (0u << 4u) + (1u << 8u) + (1u << 12u) + (2u << 16u) + (1u << 20u), 2u + (1u << 4u) + (2u << 8u) + (0u << 12u) + (1u << 16u) + (0u << 20u), 1u + (0u << 4u) + (1u << 8u) + (1u << 12u) + (2u << 16u) + (1u << 20u));
      return glow(lot((vec2f(i) + .5) * c, c * .3), i32((r[y] >> (u32(x) * 4u)) & 15u), vec3f(.1757, .4393, .1757), false); }
    case 14: { // соты
      let g = p / c; let rs = .8660254; let ra = round(g.y / rs); var best = 9.; var at = vec2f(0.); var id = vec2i(0);
      for (var y = -1; y < 2; y++) { let ry = ra + f32(y); let sh = .5 * f32(odd(i32(ry), 2)); let cx = round(g.x - sh); let m = vec2f(cx + sh, ry * rs); let d = distance(g, m); if (d < best) { best = d; at = m; id = vec2i(i32(cx) - (i32(ry) - odd(i32(ry), 2)) / 2, i32(ry)); } }
      let e = abs(g - at); if (max(e.x, e.x * .5 + e.y * rs) > .46) { return vec3f(0.); } return glow(lot(at * c, c * .28), odd(id.x - id.y, 3), vec3f(.2821), false);
    }
    case 16: { let x = p.x / c; if (abs(fract(x) - .5) > .45) { return vec3f(0.); } return plate(glow(lot(vec2f((floor(x) + .5) * c, p.y), c * .28), odd(i32(floor(x)), 3), vec3f(.3), true), p, k); }   // Жоли: линейка в три краски
    case 21: { let o = U.p[1].xy * vec2f(.5, .46); let d = p - o; let r = length(d) / c * 3.; let n = floor(r); if (abs(r - n - .5) > .45) { return vec3f(0.); } return glow(lot(o + d * ((n + .5) / max(r, 1e-3)), c * .09), odd(i32(n), 3), vec3f(.3), false); }
    default: { let g = turn(p, .32) / c; let w = 1.1 * sin(g.x * .115) + .55 * sin(g.x * .047 + g.y * .06); let y = (g.y + w) * 3.; let n = floor(y); if (abs(y - n - .5) > .45) { return vec3f(0.); } return glow(lot(turn(vec2f(g.x, g.y + (n + .5 - y) / 3.) * c, -.32), c * .09), odd(i32(n), 3), vec3f(.3), false); }
  }
}

@fragment fn grain(v: V) -> @location(0) vec4f {
  let res = U.p[0].xy; let um = U.p[0].z; let was = select(textureLoad(acc, vec2i(v.pos.xy), 0), vec4f(0.), U.p[3].w < .5);   // первая проба начинает с чистого листа
  let px = v.pos.xy - res * .5; let at = U.p[1].zw + lay(px * um); let sh = U.p[9].zw + px * um;
  if (off(at, sh)) { return vec4f(0.); }
  let n = i32(U.p[3].z); let first = i32(U.p[3].w); var a = vec3f(0.);
  for (var i = 0; i < n; i++) {
    let k = (first + i) % i32(U.p[13].x); let j = fract(vec2f(.5) + f32(first + i) * vec2f(.754877666, .569840291)) - .5; let q = U.p[2].xy + lay((px + j) * um);
    if (U.p[2].w > 9.) { a += mesh(clamp(U.p[1].zw + lay((px + j) * um), vec2f(0.), U.p[1].xy), i32(U.p[2].w), (first + i) % 8); }
    else if (U.p[4].x > .5) { a += vec3f(silver(q, 0, k), silver(q, 1, k), silver(q, 2, k)); } else { a += vec3f(silver(q, 1, k)); }
  }
  let all = was.a + f32(n);
  return vec4f(was.rgb + (a - was.rgb * f32(n)) / all, all);
}

// пересветы тёплым, провалы холодным
fn mark(c: vec3f) -> vec3f { if (U.p[7].y < .5) { return c; } if (max(c.r, max(c.g, c.b)) >= .995) { return vec3f(1., .45, .25); } if (max(c.r, max(c.g, c.b)) <= .008) { return vec3f(.22, .42, .95); } return c; }
// вид: t0 отпечаток без зерна, t1 исходный снимок, acc накопленное зерно. p4.y: сколько проб нужно, p4.z: доля экрана с исходным снимком, p4.w: у сеток лампа за пластиной
fn shot(v: V) -> vec4f {
  let d = (v.pos.xy - U.p[0].xy * .5) * U.p[0].z; let at = U.p[1].zw + lay(d); let sh = U.p[9].zw + d; let uv = at / U.p[1].xy;
  if (v.pos.x < U.p[4].z * U.p[0].x) { return vec4f(clamp(cubic(t1, spot(uv)), vec3f(0.), vec3f(1.)), 1.); }
  let g = textureLoad(acc, vec2i(v.pos.xy), 0); let need = U.p[4].y; let w = min(1., 1.12 * g.a / (g.a + need * .12 + 1e-6));
  let c = mix(cubic(t0, spot(uv)), select(to_lin(g.rgb), g.rgb, U.p[2].w > 9.), select(w, 0., need < .5)); if (U.p[6].x < .5) { return vec4f(mark(to_srgb(c)), 1.); }
  let long = max(U.p[9].x, U.p[9].y); let m = laidon(material(c, sh / long, U.p[9].xy / long), sh / long); return vec4f(mark(clamp(m, vec3f(0.), vec3f(1.))), 1.);
}

// лист целиком. t2 рамка, цвет умножен на плотность; p10: размер листа и место снимка на нём, p11.x: есть ли рамка
@fragment fn view(v: V) -> @location(0) vec4f {
  let d = (v.pos.xy - U.p[0].xy * .5) * U.p[0].z; let at = U.p[1].zw + lay(d); let sh = U.p[9].zw + d;
  if (U.p[11].x < .5) { if (off(at, sh)) { return vec4f(U.p[5].xyz, 1.); } return shot(v); }
  let b = sh + U.p[10].zw; if (any(b < vec2f(0.)) || any(b > U.p[10].xy)) { return vec4f(U.p[5].xyz, 1.); }
  let m = textureLoad(t2, vec2i(v.pos.xy), 0); if (m.a > .998) { return vec4f(m.rgb, 1.); } return vec4f(m.rgb + shot(v).rgb * (1. - m.a), 1.);
}
