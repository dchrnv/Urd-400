// Подъём: кусок снимка становится вчетверо крупнее. Форму ведёт сеть, тон и фактура остаются от самого снимка.
// Кусок 160 на 160 точек, из них по 16 с каждого края только для запаса. Слой: сторона куска, групп на входе, групп на выходе, начало весов
struct Step { side: u32, ins: u32, outs: u32, at: u32 }
@group(0) @binding(0) var<uniform> S: Step;
@group(0) @binding(1) var<storage, read> W: array<vec4f>;
@group(0) @binding(2) var<storage, read> A: array<vec4f>;
@group(0) @binding(3) var<storage, read_write> B: array<vec4f>;
@group(0) @binding(4) var<storage, read> C: array<vec4f>;     // сам кусок, sRGB
@group(0) @binding(5) var image: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8) fn conv(@builtin(global_invocation_id) id: vec3u) {
  let n = S.side; if (id.x >= n || id.y >= n) { return; }
  var v: array<vec4f, 144>; let ins = S.ins;
  for (var k = 0u; k < 9u; k++) {
    let x = i32(id.x) + i32(k % 3u) - 1; let y = i32(id.y) + i32(k / 3u) - 1; if (x < 0 || y < 0 || x >= i32(n) || y >= i32(n)) { continue; }
    let at = (u32(y) * n + u32(x)) * ins; for (var i = 0u; i < ins; i++) { v[k * ins + i] = A[at + i]; }
  }
  let all = 9u * ins; let tail = S.at + S.outs * all * 4u; let to = (id.y * n + id.x) * S.outs;
  for (var o = 0u; o < S.outs; o++) {
    var s = W[tail + o]; var w = S.at + o * all * 4u;
    for (var i = 0u; i < all; i++) { let q = v[i]; s += W[w] * q.x + W[w + 1u] * q.y + W[w + 2u] * q.z + W[w + 3u] * q.w; w += 4u; }
    B[to + o] = select(s, s * W[tail + S.outs + o], s < vec4f(0.));
  }
}

const L = vec3f(.299, .587, .114);
fn inside(p: vec2i) -> u32 { let q = clamp(p, vec2i(0), vec2i(i32(S.side) - 1)); return u32(q.y) * S.side + u32(q.x); }
// что сеть потеряла: снимок минус её ответ, уменьшенный обратно. В альфе яркость ответа
@compute @workgroup_size(8, 8) fn lost(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u(S.side))) { return; } let i = inside(vec2i(id.xy)); var m = vec3f(0.); for (var c = 0u; c < 3u; c++) { for (var j = 0u; j < 4u; j++) { m[c] += dot(A[i * 12u + c * 4u + j], vec4f(.0625)); } }
  B[i] = vec4f(-m, dot(C[i].rgb + m, L));
}
fn slope(p: vec2i) -> f32 {
  var g: array<f32, 9>; for (var j = 0; j < 9; j++) { g[j] = A[inside(p + vec2i(j % 3 - 1, j / 3 - 1))].a; }
  return length(vec2f(3. * (g[2] + g[8] - g[0] - g[6]) + 10. * (g[5] - g[3]), 3. * (g[6] + g[8] - g[0] - g[2]) + 10. * (g[7] - g[1]))) * 7.97;
}
// три частоты: мелочь вместе с мусором сжатия, складки и неровности, тон. На линиях фактура почти не возвращается: там прав ответ сети
@compute @workgroup_size(8, 8) fn bands(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u(S.side))) { return; } let p = vec2i(id.xy); let d = A[inside(p)].rgb; var a = vec4f(0.); var b = vec4f(0.); var e = vec2f(0.);
  for (var y = -9; y < 10; y++) { for (var x = -9; x < 10; x++) { let r = f32(x * x + y * y); let q = A[inside(p + vec2i(x, y))].rgb; a += vec4f(q, 1.) * exp(-r * .5); b += vec4f(q, 1.) * exp(-r / 24.5); if (abs(x) < 4 && abs(y) < 4) { let w = exp(-r / 4.5); e += vec2f(slope(p + vec2i(x, y)), 1.) * w; } } }
  let near = a.rgb / a.a; let low = b.rgb / b.a; let line = clamp((e.x / e.y - 2.5) / 7., 0., 1.);
  let skin = vec3f(dot(near - low, L) * 1.25 + dot(d - near, L) * .55);   // только яркость: цветная рябь это сжатие
  B[inside(p)] = vec4f(low + skin * (1. - line) + .2 * d * line, 1.);
}
fn back(q: vec2f) -> vec3f {
  let c = floor(q - .5); let f = q - .5 - c; let wx = weights(f.x); let wy = weights(f.y); var s = vec3f(0.);
  for (var y = 0; y < 4; y++) { for (var x = 0; x < 4; x++) { s += B[inside(vec2i(c) + vec2i(x - 1, y - 1))].rgb * wx[x] * wy[y]; } } return s;
}
fn weights(f: f32) -> vec4f { return vec4f(f * (-.5 + f * (1. - .5 * f)), 1. + f * f * (-2.5 + 1.5 * f), f * (.5 + f * (2. - 1.5 * f)), f * f * (-.5 + .5 * f)); }
@compute @workgroup_size(8, 8) fn lay(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u((S.side - 32u) * 4u))) { return; } let q = id.xy + 64u; let i = inside(vec2i(q / 4u)); let k = (q.y % 4u) * 4u + q.x % 4u; var c = C[i].rgb;
  for (var j = 0u; j < 3u; j++) { c[j] += A[i * 12u + j * 4u + k / 4u][k % 4u]; }
  textureStore(image, id.xy, vec4f(clamp(clamp(c, vec3f(0.), vec3f(1.)) + back((vec2f(q) + .5) / 4.), vec3f(0.), vec3f(1.)), 1.));
}
