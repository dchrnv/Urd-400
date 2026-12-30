// Отпечаток: из чего сделан снимок. Работает в координатах листа (длинная сторона = 1), поэтому фактура приближается вместе со снимком.
fn hs(p: vec2f) -> f32 { return f32(pcg(vec3u(u32(i32(p.x) + 70000), u32(i32(p.y) + 70000), 7u)).x) * (1. / 4294967296.); }
fn vn(p: vec2f) -> f32 { let i = floor(p); let f = fract(p); let u = f * f * (3. - 2. * f); return mix(mix(hs(i), hs(i + vec2f(1., 0.)), u.x), mix(hs(i + vec2f(0., 1.)), hs(i + 1.), u.x), u.y); }
fn fbm(p0: vec2f) -> f32 { var p = p0; var a = .5; var s = 0.; for (var i = 0; i < 5; i++) { s += a * vn(p); p = vec2f(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 17.3; a *= .5; } return s / .96875; }
fn turn(p: vec2f, a: f32) -> vec2f { let c = cos(a); let s = sin(a); return vec2f(c * p.x - s * p.y, s * p.x + c * p.y); }
// волокна бумаги, от -1 до 1
fn fibre(q: vec2f) -> f32 { var s = 0.; for (var i = 0; i < 4; i++) { let p = turn(q, f32(i) * .83 + .3) + f32(i) * 3.1; let k = vn(p * vec2f(130., 900.) + 14. * vn(p * 60.)); s += smoothstep(.62, 1., k); } return s * .22 - .10 + (fbm(q * 130.) - .5) * .75 + (fbm(q * 480.) - .5) * .8; }
fn ramp(v: f32, a: vec3f, b: vec3f, c: vec3f, d: vec3f) -> vec3f { return mix(mix(a, b, smoothstep(0., .4, v)), mix(c, d, smoothstep(.62, 1., v)), smoothstep(.26, .74, v)); }
// расстояние до края листа и место вдоль него
fn side(q: vec2f, s: vec2f) -> vec3f { let a = min(q, s - q); if (a.x < a.y) { return vec3f(a.x, q.y, select(1., 2., q.x > s.x * .5)); } return vec3f(a.y, q.x, select(3., 4., q.y > s.y * .5)); }
// край, нанесённый кистью: внутри 1, снаружи 0
fn brush(q: vec2f, s: vec2f, k: f32) -> f32 {
  if (k < .01) { return 1.; } let a = min(q, s - q); let hx = (vn(vec2f(q.y * 230., select(3., 9., q.x > s.x * .5))) * .45 + vn(vec2f(q.y * 95., select(5., 2., q.x > s.x * .5))) * .35) * smoothstep(.2, .8, vn(vec2f(q.y * 9., 6.))) + vn(vec2f(q.y * 16., select(1., 7., q.x > s.x * .5))) * .75; let hy = vn(vec2f(q.x * 7., select(4., 8., q.y > s.y * .5))) * .8 + vn(vec2f(q.x * 60., q.y * 60.)) * .25;
  let w = .062 * k; return smoothstep(0., .010 + .02 * k * vn(vec2f(q.y * 60., 2.)), a.x - w * hx) * smoothstep(0., .004, a.y - w * (.25 + hy));
}
// край жидкой эмульсии, которую слили со стекла через угол
fn pour(q: vec2f, s: vec2f, k: f32) -> f32 {
  if (k < .01) { return 1.; } let a = min(q, s - q); let w = .05 * k; let n = fbm(q * 9.); let c = distance(q, s); let drip = smoothstep(.10 * k, .13 * k, c + (vn(q * 40.) - .5) * .03);
  return smoothstep(0., .005, min(a.x, a.y) - w * n * n * 1.7) * drip;
}
fn specks(q: vec2f, n: f32, share: f32) -> f32 { let i = floor(q * n); let h = hs(i); if (h > share) { return 0.; } let o = vec2f(hs(i + 31.7), hs(i + 77.1)); let r = .08 + .30 * hs(i + 11.); return 1. - smoothstep(r * .7, r, distance(fract(q * n), .3 + .4 * o)); }
fn scratches(q: vec2f, n: f32, share: f32) -> f32 {
  var s = 0.; for (var i = 0; i < 3; i++) { let p = turn(q, .25 + f32(i) * .55) * vec2f(n, 2.3); let id = floor(p); if (hs(id + f32(i) * 13.) < share) { let x = fract(p.x) - .5 + (vn(vec2f(p.y * 5., id.x)) - .5) * .25; s = max(s, (1. - smoothstep(.0, .028, abs(x))) * smoothstep(.1, .4, vn(vec2f(p.y * 9., id.x + 3.)))); } } return s;
}
fn cracks(q: vec2f, n: f32) -> f32 { let p = q * n + (.10 + n * .006) * vec2f(vn(q * 30.), vn(q * 30. + 9.)); let i = floor(p); var a = 9.; var b = 9.; for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) { let c = i + vec2f(f32(x), f32(y)); let d = distance(p, c + vec2f(hs(c), hs(c + 41.))); if (d < a) { b = a; a = d; } else { b = min(b, d); } } } return 1. - smoothstep(.0, .0016 * n + .002, b - a); }
fn finger(q: vec2f, at: vec2f, r: f32, a: f32) -> f32 { let p = turn(q - at, a) / vec2f(r * .72, r); let l = length(p); if (l > 1.) { return 0.; } let c = p + vec2f(0., .28); let ln = sin((length(c * vec2f(1., .8)) + .10 * vn(p * 3.)) * 62.); return smoothstep(.1, .8, ln) * smoothstep(1., .6, l) * smoothstep(.25, .6, vn(p * 7. + 3.)); }

// p6: чем сделан, фактура, возраст, край   p7.x: наклон дагеротипа
fn material(c: vec3f, q: vec2f, s: vec2f) -> vec3f {
  let id = i32(U.p[6].x); let tex = U.p[6].y; let age = U.p[6].z; let edge = U.p[6].w; var v = pow(clamp(dot(c, LW) / .9, 0., 1.), 1. / 2.2); let sd = side(q, s);
  switch id {
    case 1: { return ramp(v, vec3f(.115, .11, .105), vec3f(.36, .35, .335), vec3f(.66, .645, .62), vec3f(.95, .935, .905)) * (1. + fibre(q) * .07 * tex) * mix(vec3f(1.), to_srgb(c) / max(to_srgb(vec3f(dot(c, LW))), vec3f(.02)), .85); }   // цветная плёнка на матовой остаётся цветной
    case 2: { // цианотипия
      let f = fibre(q); v = clamp(v + f * .07 * tex, 0., 1.); let paper = mix(vec3f(.945, .94, .905), vec3f(.90, .87, .77), age * .6) * (1. + f * .04 * tex);
      let ink = ramp(v, vec3f(.035, .105, .225), vec3f(.10, .275, .47), vec3f(.46, .64, .755), paper); let w = brush(q, s, edge) * (1. - .16 * tex * smoothstep(.6, .9, fbm(q * vec2f(5., 38.)))); return mix(paper, ink, w);
    }
    case 3: { // калотип
      let f = fibre(q); v = clamp(v * .93 + .02 + f * .20 * tex + (fbm(q * 26.) - .5) * .10 * tex, 0., 1.); let p = ramp(v, vec3f(.20, .115, .095), vec3f(.43, .295, .235), vec3f(.70, .575, .455), vec3f(.915, .85, .725));
      let fade = age * .55 * smoothstep(.22, 0., sd.x + (fbm(q * 7.) - .5) * .12); return mix(p, vec3f(.86, .775, .61), fade) * (1. + f * .05 * tex);
    }
    case 4: { // дагеротип: зеркало
      let t = U.p[7].x; let x = (q.x / s.x + q.y / s.y * .35) / 1.35; let m = smoothstep(-.16, .16, t * 1.5 - .25 - x * .999); let line = exp(-pow((t * 1.5 - .25 - x) / .10, 2.)) * smoothstep(0., .12, t) * smoothstep(1., .88, t);
      v = mix(v, 1. - v * .92, m); let polish = (vn(vec2f(q.x * 6., q.y * 1500.)) + vn(vec2f(q.x * 14., q.y * 620.)) - 1.) * .05 * tex; var p = ramp(clamp(v + polish, 0., 1.), vec3f(.055, .06, .075), vec3f(.255, .27, .30), vec3f(.60, .62, .64), vec3f(.875, .885, .88));
      p += line * vec3f(.42, .45, .50); let d = sd.x + (fbm(q * 5.) - .5) * .09; let k = age * 1.25; let ring = clamp(1. - d / (.17 * k + .001), 0., 1.) * min(k * 2., 1.);
      let film = ramp(ring, vec3f(1.), vec3f(1.02, .93, .79), vec3f(.70, .72, .82), vec3f(.44, .38, .33)); p *= mix(vec3f(1.), film, min(ring * 1.6, 1.)); return p + (specks(q, 120., .035 * age) * .16 - specks(q + 3., 150., .04 * age) * .2);
    }
    case 5: { // альбумин
      let f = fibre(q); var p = ramp(clamp(v + f * .03 * tex, 0., 1.), vec3f(.205, .085, .085), vec3f(.44, .245, .20), vec3f(.715, .545, .42), mix(vec3f(.955, .91, .80), vec3f(.90, .80, .58), age)); p += .05 * tex * smoothstep(.45, 0., abs(q.x / s.x + q.y / s.y * .6 - .75)) * (1. - v * .5);
      p = mix(p, p * vec3f(1.10, 1.03, .88) + vec3f(.05, .035, .0), age * .7); return p - cracks(q, 60.) * .10 * age * smoothstep(.45, .8, fbm(q * 4.));
    }
    case 6: { // амбротип
      let m = pour(q, s, edge); let fog = fbm(q * vec2f(3., 11.) + 4.) * smoothstep(.16, 0., sd.x) * .30 * tex; v = clamp(v * .96 + fog + specks(q, 130., .05 * age) * .4, 0., 1.);
      let p = ramp(v, vec3f(.045, .040, .036), vec3f(.225, .20, .175), vec3f(.54, .485, .41), vec3f(.845, .78, .67)); let glass = vec3f(.030, .028, .027) + .035 * smoothstep(.02, .0, sd.x); return mix(glass, p, m) * (1. - .55 * age * cracks(q + 5., 5.) * step(.6, fbm(q * 2.)));
    }
    case 7: { // ферротип
      let m = pour(q, s, edge * .8); v = clamp(v * .95 + (fbm(q * 90.) - .5) * .09 * tex, 0., 1.); let p = ramp(v, vec3f(.060, .046, .038), vec3f(.205, .172, .145), vec3f(.49, .43, .365), vec3f(.77, .70, .605));
      let dent = (fbm(q * 4.5) - .5) * .10 * age; let rust = smoothstep(.66, .80, fbm(q * 8. + 20.)) * age; return mix(mix(vec3f(.035, .028, .025), p, m) + dent, vec3f(.27, .135, .065), rust * .75) * (1. - .45 * scratches(q, 30., .10 * age)) + .16 * scratches(q + 7., 36., .16 * age);
    }
    case 8: { // сухая пластинка
      let n = fbm(q * 7.) * .7 + fbm(q * 30.) * .3; let gone = smoothstep(0., .004, .085 * age * edge * 1.6 - sd.x + (n - .52) * .16 * age * edge); v = clamp(v + (fbm(q * 150.) - .5) * .05 * tex, 0., 1.);
      var p = ramp(v, vec3f(.060, .060, .062), vec3f(.30, .298, .29), vec3f(.65, .642, .62), vec3f(.955, .945, .915)); p *= 1. - .35 * age * finger(q, s * vec2f(.86, .84), .085, .5); p += .22 * age * finger(q, s * vec2f(.15, .28), .08, -.35);
      p = mix(p, vec3f(.92, .905, .87), .9 * min(age * 1.6, 1.) * cracks(q + 2., 2.6) * smoothstep(.47, .52, vn(q * 1.9 + 3.))); p += specks(q, 150., .05 * age) * .3 - specks(q + 5., 120., .05 * age) * .35; return mix(p, vec3f(.045, .044, .043), gone);
    }
    case 9: { // платина
      let f = fibre(q); v = .5 + (v - .5) * .90; let paper = vec3f(.945, .925, .885); let p = ramp(clamp(v + f * .055 * tex, 0., 1.), vec3f(.155, .14, .132), vec3f(.37, .345, .325), vec3f(.665, .635, .598), paper); return mix(paper, p, brush(q, s, edge)) * (1. + f * .05 * tex);
    }
    case 10: { // гуммиарабик
      let f = fibre(q); let g = q + .012 * vec2f(vn(q * 14.), vn(q * 14. + 5.)); let one = turn(g, .55) * vec2f(16., 260.); let two = turn(g, -.42) * vec2f(20., 300.); let st = mix(vn(one) * .65 + vn(one * vec2f(1.7, 2.6)) * .35, vn(two) * .65 + vn(two * vec2f(1.7, 2.6)) * .35, smoothstep(.42, .58, vn(q * 7. + 2.))) - .5; v = clamp(v + st * .34 * tex + f * .16 * tex, 0., 1.); let x = v * 5.; let lv = (floor(x) + smoothstep(.30, .70, fract(x))) / 5.; v = mix(v, lv, .75);
      let paper = vec3f(.925, .88, .785); let p = ramp(v, vec3f(.135, .105, .115), vec3f(.355, .265, .235), vec3f(.655, .54, .435), paper); return mix(paper, p, brush(q, s, edge)) * (1. + f * .07 * tex);
    }
    case 11: { // оротон
      let g = .5 + .5 * sin((q.x * .8 + q.y) * 3.4 + .6); let leaf = (fbm(q * 130.) - .5) * .20 * tex + (fbm(q * 15.) - .5) * .08 * tex; let p = ramp(v, vec3f(.070, .038, .020), vec3f(.325, .185, .065), vec3f(.76, .53, .20), vec3f(1.0, .87, .545)); return p * (1. + (leaf + (g - .5) * .26) * (.25 + v)) * (1. - .5 * age * smoothstep(.10, 0., sd.x + (fbm(q * 9.) - .5) * .07));
    }
    default: { return vec3f(v); }
  }
}
