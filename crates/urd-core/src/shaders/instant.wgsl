// Что случается с моментальной карточкой, пока она проявляется и пока лежит. Работает по готовому отпечатку до зерна.
// t0 отпечаток, t1 где на снимке человек: лицо палочкой не трогают. p0: с плёнки на карточку   p1: середина и размер карточки   p2: размер снимка, узор, отрывная ли   p3: перспектива, зелёные пятна от холода, лежит ли карточка набок
// p4…p6: реагента не хватило, сухая капсула, свет при выходе, пузыри | кристаллы, рано оторвали, передержали, трещины | рентген, палочкой, выцвела
fn rn(p: vec2f) -> f32 { let q = fract(p * vec2f(.1031, .1030) + .0371); let r = vec3f(q.x, q.y, q.x) + dot(vec3f(q.x, q.y, q.x), vec3f(q.y, q.x, q.x) + 33.33); return fract((r.x + r.y) * r.z); }
fn nz(p: vec2f) -> f32 { let i = floor(p); let f = fract(p); let u = f * f * (3. - 2. * f); return mix(mix(rn(i), rn(i + vec2f(1., 0.)), u.x), mix(rn(i + vec2f(0., 1.)), rn(i + 1.), u.x), u.y); }
fn fb(p0: vec2f) -> f32 { var p = p0; var a = .5; var s = 0.; for (var i = 0; i < 5; i++) { s += a * nz(p); p = vec2f(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 11.7; a *= .5; } return s / .96875; }
fn rot(p: vec2f, a: f32) -> vec2f { let c = cos(a); let s = sin(a); return vec2f(c * p.x - s * p.y, s * p.x + c * p.y); }
// разница расстояний до двух ближайших точек: ноль на границе клеток
fn cell(p: vec2f) -> f32 { let i = floor(p); var a = 9.; var b = 9.; for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) { let c = i + vec2f(f32(x), f32(y)); let d = distance(p, c + vec2f(rn(c), rn(c + 41.3))); if (d < a) { b = a; a = d; } else { b = min(b, d); } } } return b - a; }

@fragment fn card(v: V) -> @location(0) vec4f {
  let film = U.p[2].xy; let size = U.p[1].zw; let sd = U.p[2].z; let peel = U.p[2].w > .5; let B = U.p[0];
  let e = v.uv * film - U.p[1].xy; let s0 = vec2f(dot(B.xy, e), dot(B.zw, e)); let q = s0 / max(1. - dot(U.p[3].xy, s0), .02) / size + .5;
  // x поперёк карточки, y от верхнего края к широкому полю; единица это ширина карточки
  let side = U.p[3].w > .5; let w = select(size.x, size.y, side); let tall = select(size.y, size.x, side) / w; let x = select(q.x, 1. - q.y, side); let y = select(q.y, q.x, side); let u = vec2f(x, y * tall); let a = U.p[4]; let b = U.p[5]; let d = U.p[6];

  // палочкой по мягкой эмульсии: краска сдвигается мазками
  var off = vec2f(0.); var ridge = 0.;
  if (d.y > 0.) { let g = fb(u * 3.1 + sd) * 11.; let dir = vec2f(cos(g), sin(g)); let z = rot(u, -g * .12 + 1.); let stroke = nz(z * vec2f(70., 9.) + sd) - .5; let where_ = smoothstep(.30, .55, fb(u * 2.3 + sd * 1.7)); let spare = 1. - .94 * smoothstep(.02, .35, tap(t1, v.uv).g + .8 * tap(t1, v.uv).b); off = dir * stroke * .060 * d.y * where_ * spare; ridge = stroke * where_ * d.y * spare; }
  let D = B.x * B.w - B.y * B.z; let m = vec2f(B.w * off.x - B.y * off.y, B.x * off.y - B.z * off.x) / D * w / film;
  var o = max(tap(t0, v.uv + m), vec3f(0.)) * (1. + .34 * ridge); let l = dot(o, LW);

  if (b.y > 0.) { let band = .8 + .4 * fb(vec2f(x * 2., y * 7.) + sd); o = mix(o, mix(vec3f(l), o, .55) * vec3f(1.02, .88, .66) * .72 + vec3f(.115, .082, .045) * band, b.y); }   // тёплая муть
  if (b.z > 0.) { o = mix(o, pow(o, vec3f(1.28)) * vec3f(.84, 1., 1.16), b.z); }   // холоднее и жёстче
  if (d.z > 0.) { let t = .7 + .5 * fb(u * 1.3 + sd); o = mix(o, pow(mix(vec3f(l), o, .62), vec3f(.84)) * vec3f(1.02, .90, .70) * .80 + vec3f(.11, .085, .045), min(d.z * t, 1.)); }
  if (U.p[3].z > 0.) { let t = smoothstep(.46, .72, fb(u * 2.6 + sd * 2.)) * U.p[3].z; o = mix(o, o * vec3f(.62, 1.04, .84) + vec3f(.0, .035, .018), t); }   // холод: зелёные пятна
  if (d.x > 0.) { let t = pow(.5 + .5 * sin((y * 2.6 + .11 * sin(x * 6.3 + sd)) * 6.2832 + sd), 4.); o = mix(o, vec3f(.74, .70, .60), t * d.x * .34); }   // волны от просвечивания

  // пустое место: у сплошной карточки видна коричневая изнанка, у отрывной голая бумага
  let bare = select(vec3f(.060, .028, .014), vec3f(.70, .66, .57), peel) * (.75 + .6 * fb(u * vec2f(9., 3.) + sd)); let rim = select(vec3f(.42, .30, .10), vec3f(.30, .20, .10), peel);
  var gap = 0.; var lip = 0.;
  if (a.x > 0.) { for (var i = 0; i < 2; i++) { let c = .18 + .64 * rn(vec2f(sd + f32(i) * 7., 3.)); let wide = .16 + .24 * rn(vec2f(sd, f32(i) + 9.)); let way = 1. - abs(x - c) / wide; let t = max(way, 0.); let deep = a.x * (.12 + .24 * rn(vec2f(f32(i), sd + 5.))) * mix(t, sqrt(t), rn(vec2f(sd + 2., f32(i)))) * step(f32(i), .5 + a.x); let z = deep + (fb(vec2f(x * 14. + sd, y * 5.)) - .5) * .045 * t + .10 * min(way, 0.) - .012 * (1. - smoothstep(0., .2, t)) - y * tall; gap = max(gap, smoothstep(-.002, .007, z)); lip = max(lip, exp(-z * z / .00016)); } }
  if (a.y > 0.) {   // высохшая капсула: до дальних углов не дошло, остальное легло полосами
    for (var i = 0; i < 2; i++) { let c = vec2f(f32(i), 0.); let r = a.y * (.16 + .34 * rn(vec2f(sd + 1., f32(i) + 21.))); let z = r + (fb(u * vec2f(7., 7.) + sd) - .5) * .22 * a.y - length((u - c) * vec2f(.75, 1.)); gap = max(gap, smoothstep(-.003, .010, z)); lip = max(lip, exp(-z * z / .00030)); }
    let run = fb(vec2f(x * 26. + sd, y * 1.1)); o = mix(o, o * (.62 + .76 * run) + .05 * run, a.y * .75); let miss = smoothstep(.74, .84, nz(vec2f(x * 60. + sd, y * 2.2))) * smoothstep(.75, .1, y) * a.y; gap = max(gap, miss * .6);
  }
  if (a.z > 0.) {   // непрозрачный слой не успел закрыть негатив: синие перья сверху вниз
    let f = fb(vec2f(x * 7. + sd + 1.6 * fb(u * 3. + sd), y * 1.7)); let vein = 1. - abs(2. * fb(vec2f(x * 21. + 2. * f, y * 5.) + sd) - 1.); let t = smoothstep(.44, .78, f + .30 * (1. - y * 1.25)) * smoothstep(1.02, .15, y) * (.45 + .8 * smoothstep(.72, 1., vein)) * a.z; o = mix(o, o * vec3f(.42, .72, 1.) + vec3f(.035, .125, .34), clamp(t, 0., .92)); }
  if (a.w > 0.) { for (var j = 0; j < 2; j++) { let n = select(9., 21., j == 1); let z = u * n + sd; let c = floor(z); let h = rn(c + 3.); if (h < (.03 + .17 * a.w) * (.35 + 1.3 * smoothstep(.3, .7, fb(u * 2. + sd * 5.)))) { let big = rn(c + 8.); let r = (.05 + .24 * big * big * big) * (.55 + .6 * a.w); let p = (fract(z) - .5 - (vec2f(rn(c), rn(c + 5.)) - .5) * .5) * vec2f(1., .62); let t = length(p) + (nz(z * 5.) - .5) * .05; gap = max(gap, (1. - smoothstep(r * .8, r * .92, t)) * .92); lip = max(lip, .55 * exp(-pow((t - r) / (.14 * r), 2.))); } } }
  o = mix(o, rim, clamp(lip, 0., 1.) * .62); o = mix(o, bare, clamp(gap, 0., 1.));

  if (b.x > 0.) {   // запертая влага: кристаллы растут от краёв внутрь
    let edge = min(min(x, 1. - x), min(y, 1. - y) * tall); let z = fb(u * 2.7 + sd) * .75 + .42 * exp(-edge * 7.) + (fb(u * 17. + sd) - .5) * .30; let at = 1.02 - .52 * b.x; let t = smoothstep(at, at + .05, z); let zz = u + .05 * vec2f(fb(u * 5. + sd), fb(u * 5. + 8.)); let needle = clamp(.5 * fb(zz * 38. + sd) + .3 * nz(rot(zz, .9) * vec2f(210., 30.)) + .3 * nz(rot(zz, -.5) * vec2f(190., 34.) + 5.) - .05, 0., 1.); let ring = exp(-pow((z - at) / .022, 2.));
    o = mix(o, mix(vec3f(.080, .038, .018), vec3f(.36, .205, .095), smoothstep(.2, .8, needle)) * (.45 + 1.0 * fb(u * 7. + sd)), t * .88); o = mix(o, vec3f(.055, .022, .008), ring * .55 * min(b.x * 2., 1.)); }
  if (b.w > 0.) { let z = rot(u, .3) + .05 * vec2f(fb(u * 9. + sd), fb(u * 9. + 7.)) + .010 * vec2f(nz(u * 70.), nz(u * 70. + 3.)); let big = cell(z * vec2f(5., 8.) + sd); let fine = cell(z * vec2f(20., 30.) + sd); let here = smoothstep(.40, .62, fb(u * 2.4 + sd * 3.)); let t = max((1. - smoothstep(.003, .016, big)) * mix(.25, 1., here), (1. - smoothstep(.008, .05, fine)) * smoothstep(.55, .95, here) * .65); o = mix(o, mix(vec3f(.80, .76, .64), vec3f(.20, .13, .07), smoothstep(.35, .75, l)), clamp(t * b.w * 1.1, 0., .9)); }
  return vec4f(max(o, vec3f(0.)), 1.);
}
