// Общее для всех проходов: полный экран, параметры, текстуры.
struct Params { p: array<vec4f, 20> }
@group(0) @binding(0) var<uniform> U: Params;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var t0: texture_2d<f32>;
@group(0) @binding(3) var t1: texture_2d<f32>;
@group(0) @binding(4) var t2: texture_2d<f32>;
@group(0) @binding(5) var t3: texture_2d<f32>;
@group(0) @binding(6) var acc: texture_2d<f32>;   // накопление, без фильтрации

const LW = vec3f(.2126, .7152, .0722);
struct V { @builtin(position) pos: vec4f, @location(0) uv: vec2f }

@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  var o: V;
  o.pos = vec4f(q.x * 2. - 1., 1. - q.y * 2., 0., 1.);
  o.uv = q;
  return o;
}
fn tap(t: texture_2d<f32>, uv: vec2f) -> vec3f { return textureSampleLevel(t, smp, uv, 0.).rgb; }
fn to_lin(c: vec3f) -> vec3f { return select(pow((c + .055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(.04045)); }
fn to_srgb(x: vec3f) -> vec3f { let c = clamp(x, vec3f(0.), vec3f(1.)); return select(1.055 * pow(c, vec3f(1. / 2.4)) - .055, c * 12.92, c <= vec3f(.0031308)); }

// выборка Катмулла-Рома: точно проходит через пиксели и остаётся гладкой при большом увеличении
fn cubic(t: texture_2d<f32>, uv: vec2f) -> vec3f {
  let n = vec2f(textureDimensions(t)); let q = uv * n; let c = floor(q - .5) + .5; let f = q - c;
  let w0 = f * (-.5 + f * (1. - .5 * f)); let w1 = 1. + f * f * (-2.5 + 1.5 * f); let w2 = f * (.5 + f * (2. - 1.5 * f)); let w3 = f * f * (-.5 + .5 * f);
  let wm = w1 + w2; let a = (c - 1.) / n; let b = (c + w2 / wm) / n; let d = (c + 2.) / n;
  return tap(t, a) * w0.x * w0.y + tap(t, vec2f(b.x, a.y)) * wm.x * w0.y + tap(t, vec2f(d.x, a.y)) * w3.x * w0.y
    + tap(t, vec2f(a.x, b.y)) * w0.x * wm.y + tap(t, b) * wm.x * wm.y + tap(t, vec2f(d.x, b.y)) * w3.x * wm.y
    + tap(t, vec2f(a.x, d.y)) * w0.x * w3.y + tap(t, vec2f(b.x, d.y)) * wm.x * w3.y + tap(t, d) * w3.x * w3.y;
}
