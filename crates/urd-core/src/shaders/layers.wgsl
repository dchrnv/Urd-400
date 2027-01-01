// Свет по глубине: слои и лампа внутри снимка. Глубина: 1 рядом, 0 вдали.
// t0 снимок, t1 глубина и силуэт, t2 форма: глубина без силуэта, чуть сглаженная, t3 снимок, размытый широко
// p0 ближнее, середина, даль, человек: свет в ступенях   p1 они же: тепло   p2 граница ближнего, граница дали, показать слои, есть ли лампа
// p3 лампа: место xy, глубина, размах   p4 сила, тепло, рельеф, тени   p5 воздух, размеры снимка в долях длинной стороны
// p6..p10: какая доля снимка дальше каждой из двадцати глубин
const THICK = .85;   // насколько снимок глубок по сравнению со своей длинной стороной
fn lum(c: vec3f) -> f32 { return dot(c, LW); }
fn warmth(k: f32) -> vec3f { let g = exp2(vec3f(.85, .02, -1.25) * k); return g / lum(g); }
// глубина у каждого снимка распределена по-своему: наполовину сама глубина, наполовину место в очереди
fn place(z: f32) -> f32 { let x = clamp(z, 0., 1.) * 19.; let i = min(i32(x), 18); let a = U.p[6 + i / 4][i % 4]; let j = i + 1; let b = U.p[6 + j / 4][j % 4]; return .5 * z + .5 * mix(a, b, x - f32(i)); }
fn form(uv: vec2f) -> f32 { return textureSampleLevel(t2, smp, uv, 0.).r; }
fn dice(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(.06711056, .00583715)))); }
// у края предмета карта размыта: глубину точке подсказывают соседи её же цвета
fn sharp(uv: vec2f, c: vec3f, z: f32, man: f32) -> f32 {
  let p = pow(c, vec3f(1. / 2.2)); var s = z * .3; var n = .3; for (var i = 0; i < 28; i++) { let q = sqrt((f32(i) + .5) / 28.); let a = f32(i) * 2.39996323; let at = uv + vec2f(cos(a), sin(a)) * q * .026 / U.p[5].yz; let d = pow(max(tap(t0, at), vec3f(0.)), vec3f(1. / 2.2)) - p; let m = tap(t1, at); let g = exp(-dot(d, d) * 160.) * (1. - abs(m.g - man)); s += m.r * g; n += g; }
  return mix(s / n, z, man);
}

// t0 сглаженная глубина, t1 исходная: в зелёном небо, его край сглаживать нельзя
@fragment fn duo(v: V) -> @location(0) vec4f { return vec4f(tap(t0, v.uv).r, tap(t1, v.uv).g, 0., 1.); }
// небо красится иначе: синее в тёплом уходит в золото и розовый, а не в зелень
// у горизонта золото, выше розовое, а самый верх остаётся почти своим
fn dawn(c: vec3f, k: f32, high: f32) -> vec3f { if (k <= 0.) { return c * warmth(k); } let l = lum(c); let low = smoothstep(0., .42, high); let hot = mix(vec3f(1.10, .80, 1.02), vec3f(1.60, .90, .36), low); let much = (1. - (1. - k) * (1. - k)) * mix(.55, .95, low); return mix(c, l * hot / lum(hot), much); }
// край неба подсказывают соседи того же цвета, иначе вдоль горизонта остаётся светлая нитка
fn heaven(uv: vec2f, c: vec3f) -> f32 {
  let own = tap(t2, uv).g; let p = pow(c, vec3f(1. / 2.2)); var s = own * .05; var n = .05; for (var i = 0; i < 24; i++) { let q = sqrt((f32(i) + .5) / 24.); let a = f32(i) * 2.39996323; let at = uv + vec2f(cos(a), sin(a)) * q * .009 / U.p[5].yz; let d = pow(max(tap(t0, at), vec3f(0.)), vec3f(1. / 2.2)) - p; let g = exp(-dot(d, d) * 90.); s += tap(t2, at).g * g; n += g; }
  return smoothstep(.12, .62, s / n);
}

@fragment fn layers(v: V) -> @location(0) vec4f {
  let own = max(tap(t0, v.uv), vec3f(0.)); var c = own; let m = tap(t1, v.uv); let man = clamp(m.g, 0., 1.); let deep = sharp(v.uv, c, m.r, man); let e = place(deep); let soft = .16;
  let near = smoothstep(U.p[2].x - soft, U.p[2].x + soft, e); let far = (1. - smoothstep(U.p[2].y - soft, U.p[2].y + soft, e)) * (1. - near); let sky = heaven(v.uv, own) * (1. - man); let w = vec4f(near * (1. - sky), (1. - near - far) * (1. - sky), far * (1. - sky), man);
  c *= exp2(dot(w, U.p[0])) * warmth(dot(w, U.p[1])); c = mix(c, dawn(c, U.p[11].y, v.uv.y) * exp2(U.p[11].x), sky);
  if (U.p[2].w > .5) {
    let side = U.p[5].yz; let at = vec3f(U.p[3].xy * side, U.p[3].z * THICK); let z = form(v.uv); let here = vec3f(v.uv * side, z * THICK); let to = at - here; let far2 = dot(to, to); let dir = to / sqrt(max(far2, 1e-6)); let r = U.p[3].w;
    // наклон поверхности; обрыв глубины это край предмета, а не склон
    let s = 1. / 380.; let gx = (form(v.uv + vec2f(s, 0.) / side) - form(v.uv - vec2f(s, 0.) / side)) * THICK / (2. * s); let gy = (form(v.uv + vec2f(0., s) / side) - form(v.uv - vec2f(0., s) / side)) * THICK / (2. * s);
    let g = vec2f(gx, gy); let n = normalize(vec3f(-g * 2.2 / (1. + .8 * length(g)), 1.)); let lit = clamp(dot(n, dir) * .75 + .25, 0., 1.);
    var open = 1.; if (U.p[4].w > 0. && U.p[4].x > 0.) {
      let start = dice(v.pos.xy); var hid = 0.; for (var i = 0; i < 28; i++) { let t = (f32(i) + start) / 28. * .94 + .03; let q = here + to * t; let over = form(q.xy / side) * THICK - q.z; hid = max(hid, smoothstep(.035, .09, over) * (1. - smoothstep(.26, .42, over)) * smoothstep(.0, .12, t)); }
      open = 1. - hid * U.p[4].w * smoothstep(.04, .22, z); }
    let fall = 1. / pow(1. + far2 / (r * r), 1.6); let k = U.p[4].x * fall * mix(1., lit * 1.35, U.p[4].z) * open * (1. - sky);
    if (k < 0.) { c *= exp2(k * 3.2); } else { let wide = max(lum(tap(t3, v.uv)), .012); let bare = pow(.18 / wide, .38); let more = own * k * 4.2 * clamp(bare, .4, 2.6) * warmth(U.p[4].y); c += more / (1. + .9 * lum(c + more)); }
    // свечение в воздухе видно только там, где за лампой пусто
    let d = length((v.uv - U.p[3].xy) * side); let behind = smoothstep(at.z + .02, at.z - .07, deep * THICK); let q = d / r; let glow = exp(-q * q * 260.) * .7 + .36 * exp(-q * 8.) + .15 * exp(-q * 2.4);
    c += U.p[5].x * max(U.p[4].x, 0.) * glow * behind * warmth(U.p[4].y);
  }
  if (U.p[2].z > .5) { let y = pow(lum(c), 1. / 2.2) * .75 + .12; let ink = vec3f(1., .55, .2) * w.x + vec3f(.35, .75, .4) * w.y + vec3f(.25, .5, 1.) * w.z + vec3f(.75, .45, .95) * sky; c = pow(mix(vec3f(y), ink * (y + .15), .72), vec3f(2.2)); }
  return vec4f(c, 1.);
}
