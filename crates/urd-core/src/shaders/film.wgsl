// Проявка: свет -> плотность негатива -> отпечаток. На выходе яркость отпечатка в линейном свете, без зерна.
// t0 снимок, t1 и t2 ореол вблизи и вдали, t3 размытый снимок для краевого эффекта
fn sp(x: f32) -> f32 { return select(log(1. + exp(x)), x, x > 30.); }
fn s01(t: f32, k0: f32, k1: f32) -> f32 { return sp(k0 * t) / k0 - sp(k1 * (t - 1.)) / k1; }

fn rn(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453); }
fn nz(p: vec2f) -> f32 { let i = floor(p); let f = fract(p); let u = f * f * (3. - 2. * f); return mix(mix(rn(i), rn(i + vec2f(1., 0.)), u.x), mix(rn(i + vec2f(0., 1.)), rn(i + 1.), u.x), u.y); }
// приёмы. p17: какой, сила, размеры снимка. До плёнки: свет, который до неё дошёл
fn before(c: vec3f, uv: vec2f) -> vec3f {
  let id = i32(U.p[17].x); let k = U.p[17].y; let q = uv * U.p[17].zw;
  if (id == 3) { let y = dot(c, LW); return mix(c, vec3f(c.r * .55 + y * .95, c.g * .30 + y * .22, c.b * .04 + y * .03), k); }
  if (id == 4) { let d = q.x + (nz(vec2f(q.y * 5., 2.)) - .5) * .16 + (nz(vec2f(q.y * 1.7, 8.)) - .5) * .2; let g = exp(-max(d, 0.) / (.05 + .20 * k)); return c + vec3f(1.5, .48, .09) * g * k + vec3f(.9, .7, .35) * exp(-max(d, 0.) / .03) * k; }
  return c;
}
// После печати
fn after(o: vec3f, ed: f32, uv: vec2f) -> vec3f {
  let id = i32(U.p[17].x); let k = U.p[17].y; let q = uv * U.p[17].zw;
  if (id == 1) { let t = pow(max(o, vec3f(0.)), vec3f(1. / 2.2)); let y = dot(t, LW); var r = mix(t, t / max(y, .03) * 1.55 * y * (1. - .9 * pow(y, 2.2)), k); let rim = smoothstep(.25, 1., abs(ed)) * smoothstep(.18, .5, y); r = r * (1. - .55 * k * rim * step(ed, 0.)) + .30 * k * rim * step(0., ed); return pow(max(r, vec3f(0.)), vec3f(2.2)); }
  if (id == 2) { let e = min(q.y, U.p[17].w - q.y); let band = exp(-e / .05) * (.4 + .9 * nz(vec2f(q.x * 9., 1.))) + .55 * smoothstep(.35, 1., nz(vec2f(q.x * 15., q.y * .8))) * exp(-e / .16); let flow = nz(q * vec2f(2.4, 3.1) + nz(q * 3.) * 1.4) - .5; return o * exp2(k * (1.1 * band + .75 * flow)); }
  return o;
}
@fragment fn film(v: V) -> @location(0) vec4f {
  let mono = U.p[0].w > .5;
  var c = before(max(tap(t0, v.uv), vec3f(0.)), v.uv);
  if (U.p[0].w > 1.5) { let y = min(c * pow(vec3f(10.), vec3f(U.p[2].w) - U.p[16].xyz), vec3f(1.)); return vec4f(min(after(y, log2(dot(c, LW) + .004) - log2(dot(tap(t3, v.uv), LW) + .004), v.uv), vec3f(1.)), 1.); }   // без плёнки: только свет
  // свет прошёл эмульсию, отразился от подложки и вернулся: сначала красный, потом рыжий
  let h1 = dot(tap(t1, v.uv), LW); let h2 = dot(tap(t2, v.uv), LW); let hal = U.p[4].w;
  if (mono) { c += hal * .35 * (h1 + h2); } else { c += hal * vec3f(h1 * .55 + h2 * .65, h1 * .20 + h2 * .10, h1 * .03); }
  // у границ проявитель работает сильнее
  let ed = log2(dot(c, LW) + .004) - log2(dot(tap(t3, v.uv), LW) + .004);
  var e: vec3f;
  // на чёрно-белой стёкла работают светофильтром: голубое темнит красное, жёлтое небо, а серое остаётся серым
  if (mono) { let g = pow(vec3f(10.), -U.p[16].xyz); c *= g / dot(g, U.p[6].xyz); e = vec3f(max(dot(c, U.p[6].xyz), .035 * dot(c, LW))); }
  else { e = max(vec3f(dot(U.p[7].xyz, c), dot(U.p[8].xyz, c), dot(U.p[9].xyz, c)), vec3f(1e-5)); }
  // камера уже вложила в файл свой контраст: снимаем его, прежде чем плёнка добавит собственный
  let x = .78 * log(max(e, vec3f(2e-5)) / .18) / 2.302585 + U.p[2].w + U.p[6].w * clamp(ed, -1.2, 1.2) * .075;
  var d: vec3f; var pr: vec3f; let k = U.p[3];
  for (var i = 0; i < 3; i++) { d[i] = U.p[1][i] * s01(U.p[0][i] * (x[i] - U.p[2][i]) / U.p[1][i], k.x, k.y); }
  d = max(d, vec3f(0.)); d += U.p[13].w * exp(-d * 2.);
  let rng = U.p[5].w;
  for (var i = 0; i < 3; i++) { pr[i] = rng * s01(U.p[4][i] * (U.p[5][i] - d[i]) / rng, k.z, k.w); }
  pr = vec3f(dot(U.p[10].xyz, pr), dot(U.p[11].xyz, pr), dot(U.p[12].xyz, pr));
  // идеально чистых красителей не бывает: даже чистый цвет сохраняет немного тела
  let m = dot(pr, vec3f(.33333)); let lo = min(pr.r, min(pr.g, pr.b)); let kn = .16 * smoothstep(0., .5, m);
  if (lo < kn && m > lo + 1e-4) { pr = m + (pr - m) * (m - kn * exp((lo - kn) / max(kn, 1e-3))) / (m - lo); }
  let dn = clamp(dot(pr, vec3f(.3333)) / 1.8, 0., 1.);
  pr += U.p[13].xyz * smoothstep(.35, 1., dn) + U.p[14].xyz * (1. - smoothstep(0., .55, dn));
  pr = max(pr, vec3f(0.)) + U.p[15].xyz; var o = pow(vec3f(10.), -pr);
  // насыщенный цвет не должен светиться: его яркость держим рядом с яркостью серого, который глаз видит таким же
  if (!mono) { let gx = .78 * log(max(dot(c, LW), 2e-5) / .18) / 2.302585 + U.p[2].w; let gd = U.p[1].y * s01(U.p[0].y * (gx - U.p[2].y) / U.p[1].y, k.x, k.y); let gp = rng * s01(U.p[4].y * (U.p[5].y - gd) / rng, k.z, k.w) + U.p[15].y; let hot = dot(o, LW) / pow(10., -max(gp, 0.)); if (hot > 1.) { o *= pow(hot, -.75); } }
  return vec4f(after(o, ed, v.uv), 1.);
}
