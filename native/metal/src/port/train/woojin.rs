//! src/train/woojin.ts
#![allow(non_snake_case)]
use crate::train::util::*;
use crate::js;
use crate::train::fleet::{TrainSpec};
use crate::train::shell::{CarSpace};
use crate::train::geometry::*;
use crate::train::printing::PLACARD;

// Approximate the outline from the straight-on photo of 5101 (HKBS 665116)
// and the two views of the cab ends in Seoul Media Hub 2003699 and 2009264.
pub fn woojin_face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
let h = g.half;
let b = f.floor;
let mask = rgb(0x10141a);
let base = b - 0.225;
let front = -f.length / 2. + 0.102;
let ledge = b + 0.349;
let lo = b + 1.028;
let hi = b + 1.987;
// Leave a narrow return at the corners so the patch still has normals
// where the bevel meets the bottom of the black mask.
let chine = |x: f64| b - 0.058 + 0.406 * js::pow(clamp((js::abs(x) - 1.104) / 0.3, 0., 1.), 2.);
let S = |d: f64| move |x: f64, y: f64| {
let a = js::abs(x) / h;
let lip = chine(x);
let z = front + 0.153 * clamp((y - b) / 2.59, 0., 1.) + 0.063 * a * a + 0.143 * js::pow(a, 12.) + 0.059 * clamp((lip - y) / (lip - base), 0., 1.);
[x, y, z - d]
};
let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
let aperture = |y: f64| 1.329 + 0.018 * (y - lo);
let edge = |y: f64| 1.391 + 0.028 * (y - lo);
// One uninterrupted transparent aperture, bordered by a tapered ceramic band.
let n = if m.detailed { 40. } else { 20. };
let band = |mat: Finish, col: f64, x0: f64, x1: f64, a: &dyn Fn(f64) -> f64, v: &dyn Fn(f64) -> f64, d: f64, count: f64| {
let p = S(d);
m.patch(mat, col, &(|u: f64, t: f64| {
let x = mix(x0, x1, u);
p(x, mix(a(x), v(x), t))
}), count, 2.);
};
band(PAINT, f.body, -h, h, &|_: f64| base, &chine, 0., n);
band(PAINT, rgb(0xfafaf7), -h, h, &chine, &|_: f64| ledge, 0., n);
band(PAINT, mask, -h, h, &|_: f64| ledge, &|_: f64| lo, 0., n);
band(RUBBER, rgb(0x080e14), -aperture(lo), aperture(lo), &|_: f64| lo - 0.016, &|_: f64| lo + 0.002, 0.006, n);
m.patch(PANE, rgb(0x162332), &(|u: f64, v: f64| {
let y = mix(lo, hi, v);
S(0.)(aperture(y) * (u * 2. - 1.), y)
}), n, 4.);
let brow = |x: f64| cap(x) - 0.032 - 0.161 * js::pow(clamp((js::abs(x) - 1.213) / 0.228, 0., 1.), 3.);
band(PAINT, mask, -1.441, 1.441, &|_: f64| hi, &brow, 0., n);
band(RUBBER, rgb(0x060d10), -aperture(hi), aperture(hi), &|_: f64| hi - 0.003, &|_: f64| hi + 0.019, 0.006, n);
band(PAINT, f.body, -1.441, 1.441, &brow, &cap, 0., n);
for s in SIDES {
let strip = |mat: Finish, col: f64, from: f64, to: f64, l: &dyn Fn(f64) -> f64, r: &dyn Fn(f64) -> f64, depth: f64| {
let p = S(depth);
m.patch(mat, col, &(|u: f64, v: f64| {
let y = mix(from, to, v);
p(s * mix(l(y), r(y), u), y)
}), 7., 4.);
};
strip(RUBBER, rgb(0x14191d), lo, hi, &aperture, &edge, 0.);
strip(PAINT, mask, lo, hi, &edge, &(|_: f64| h), 0.);
strip(PAINT, f.body, ledge + 0.11, hi, &edge, &(|y: f64| edge(y) + 0.044), 0.009);
strip(PAINT, f.body, hi, g.eave, &edge, &(|_: f64| 1.461), 0.009);
band(PAINT, f.body, 1.441 * s, h * s, &|_: f64| hi, &cap, 0., 8.);
// The corner wraps into a black side-window surround just ahead of the
// crew door. Seal the end profile to the straight section of the car.
for [a, v, color] in [[base, ledge, f.body], [ledge, hi, mask], [hi, g.eave, f.body]] {
m.patch(PAINT, color, &(|u: f64, t: f64| {
let y = mix(a, v, t);
[s * h, y, mix(S(0.)(s * h, y)[2], g.front, u)]
}), 1., 2.);
}
let cx = s * 1.045;
let cy = ledge + 0.109;
m.round(RUBBER, rgb(0x080b0f), &S(0.015), cx, cy, 0.6, 0.132, 0.014, 5.);
for q in SIDES {
let x = cx + q * 0.151;
m.round(TRIM, rgb(0x495156), &S(0.022), x, cy, 0.272, 0.103, 0.012, 5.);
let lit = if rear { q == s } else { q != s };
m.round(GEL, if lit { if rear { rgb(0xaf181b) } else { rgb(0xb9bbad) } } else { rgb(0x232932) }, &S(0.025), x, cy, 0.258, 0.088, 0.012, 5.);
if lit {
m.sticker(PANE, [if rear { 4. } else { 2. }, 0., 1., 1.], &S(0.051), x, cy, 0.684, 0.357);
}
for i in js::range(0., 5.) {
for row in SIDES {
let px = x + 0.043 * (i - 2.) + row * 0.006;
let py = cy + row * 0.019;
m.rod(if lit { LED } else { CHROME }, if lit { if rear { rgb(0xff1827) } else { rgb(0xfffbe9) } } else { rgb(0x868b88) }, S(0.026)(px, py), S(0.033)(px, py), 0.014, 7., 0.014, true);
}
}
}
}
m.patch(PAINT, f.body, &(|u: f64, v: f64| {
let x = h * js::sin((u - 0.5) * js::PI);
let y = cap(x);
[x, y, mix(S(0.)(x, y)[2], g.front, v)]
}), n, 1.);
m.patch(TRIM, rgb(0x414746), &(|u: f64, v: f64| {
let x = mix(-h, h, u);
[x, base, mix(S(0.)(x, base)[2], g.front, v)]
}), n, 1.);
let sign = |rect: Rect, x: f64, y: f64, w: f64, height: f64, mat: Finish| {
let [u, v, uw, vh] = rect;
let p = S(0.013);
for i in js::range(0., 10.) {
let a = x + w * (0.5 - i / 10.);
let z = a - w / 10.;
m.card(mat, [u + uw * i / 10., v, uw / 10., vh], p(a, y + height / 2.), p(z, y + height / 2.), p(z, y - height / 2.), p(a, y - height / 2.));
}
};
sign(PLACARD.destination, 0., hi + 0.277, 1.384, 0.272, INK);
sign(if rear { PLACARD.service } else { PLACARD.number }, 1.039, lo - 0.123, 0.374, 0.128, GLYPH);
band(RUBBER, rgb(0x050608), -1.375, 1.375, &|_: f64| lo - 0.254, &|_: f64| lo - 0.245, 0.006, n);
band(RUBBER, rgb(0x050608), -1.375, 1.375, &|_: f64| ledge + 0.235, &|_: f64| ledge + 0.242, 0.006, n);
band(RUBBER, rgb(0x050608), 0.394, 0.402, &|_: f64| ledge, &|_: f64| lo, 0.007, 1.);
band(RUBBER, rgb(0x050608), 0.394, 0.402, &|_: f64| hi, &brow, 0.007, 1.);
// One pantograph wiper, parked horizontally across the right-hand pane.
let p = S(0.046);
m.wiper(p(0., lo - 0.289), [p(-1.196, lo + 0.147), p(-0.478, lo + 0.15)], || {
m.rod(TRIM, rgb(0x242a2f), S(0.003)(0., lo - 0.289), p(0., lo - 0.289), 0.047, 14., 0.047, true);
for dx in [0., 0.037] {
m.rod(TRIM, rgb(0x191c20), p(dx, lo - 0.289), p(dx - 0.813, lo + 0.158), 0.011, 7., 0.011, true);
}
m.tube(RUBBER, rgb(0x0b0f12), &[p(-1.196, lo + 0.147), p(-0.954, lo + 0.157), p(-0.712, lo + 0.16), p(-0.478, lo + 0.15)], 0.015, 8., false);
});
m.box_(TRIM, rgb(0x323638), [-0.006, hi - 0.043, S(0.)(0., hi)[2] + 0.06], [0.092, 0.122, 0.09]);
m.rod(CHROME, rgb(0xced3d2), S(0.)(0., hi - 0.041), S(0.013)(0., hi - 0.041), 0.034, 12., 0.034, true);
m.rod(RUBBER, rgb(0x0b161a), S(0.014)(0., hi - 0.041), S(0.017)(0., hi - 0.041), 0.022, 12., 0.022, true);
m.rod(CHROME, rgb(0xdde0df), S(0.008)(0., ledge + 0.105), S(0.018)(0., ledge + 0.105), 0.088, 24., 0.088, true);
m.rod(TRIM, rgb(0x32373c), S(0.018)(0., ledge + 0.105), S(0.022)(0., ledge + 0.105), 0.077, 24., 0.077, true);
m.sticker(GLYPH, PLACARD.emblem, &S(0.023), 0., ledge + 0.105, -0.13, 0.13);
cab_trim(m, f, g, ledge);
}

fn cab_trim(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, ledge: f64) {
let half = g.half;
let front = g.front;
let cab_back = g.cab_back;
let eave = g.eave;
let b = f.floor;
let end = cab_back - 0.09;
let start = end - 0.704;
let door = (start + end) / 2.;
// The black joint follows the roof across the cab and terminates in the
// quarter lights. The white pillar separates the small pane and crew door.
m.patch(RUBBER, rgb(0x161821), &(|u: f64, v: f64| {
let a = (u - 0.5) * js::PI;
[(half + 0.003) * js::sin(a), eave + (f.height - eave + 0.004) * js::pow(js::cos(a), 0.58), front - 0.047 + v * 0.053]
}), 32., 1.);
for s in SIDES {
let side = side_at(s * (half + 0.009));
let pillar = front + 0.509;
m.sheet(RUBBER, rgb(0x161821), &side, front - 0.047, b + 1.987, front + 0.006, eave, None);
m.sheet(PAINT, f.body, &side, front, b + 1.987, start, eave, None);
m.sheet(PAINT, f.body, &side, front - 0.038, b - 0.225, start, ledge, None);
m.sheet(PAINT, f.body, &side, pillar, ledge, start, b + 1.987, None);
m.sheet(PAINT, rgb(0x171b1f), &side, front + 0.44, b + 0.783, pillar, b + 1.799, None);
for q in SIDES {
let y = if q > 0. { b + 1.987 } else { ledge };
m.patch(PAINT, f.body, &(|u: f64, v: f64| [s * (half + 0.011), y - q * 0.076 * v, pillar - 0.076 * u * (1. - js::sqrt(1. - js::pow(1. - v, 2.)))]), 1., 8.);
}
m.ring(RUBBER, rgb(0x0f171c), &side_at(s * (half + 0.012)), front + 0.238, b + 1.302, 0.438, 0.964, 0.064, 0.034);
m.ring(TRIM, rgb(0x24292c), &side, door, b + 0.904, 0.716, 1.918, 0.048, 0.034);
m.box_(RUBBER, rgb(0x191d21), [s * (half + 0.004), b - 0.076, door], [0.036, 0.087, 0.633]);
m.box_(ALLOY, rgb(0xcacac3), [s * (half + 0.022), b - 0.037, door], [0.083, 0.022, 0.637]);
m.tube(ALLOY, rgb(0xc6c8c6), &[[s * (half + 0.018), b + 1.853, start - 0.034], [s * (half + 0.018), b + 1.91, start + 0.015], [s * (half + 0.018), b + 1.91, end - 0.015], [s * (half + 0.018), b + 1.853, end + 0.034]], 0.014, 7., false);
}
}

pub fn woojin_gear(m: &CoachMesh, f: &TrainSpec, front: f64, y: f64) {
for s in SIDES {
let top = [[s * 1.136, y + 0.091, front + 0.184], [s * 1.396, y + 0.091, front + 0.241], [s * 1.544, y + 0.091, front + 0.437], [s * 1.544, y + 0.091, front + 1.119]];
let low = top.iter().copied().enumerate().map(|(i, [x, h, z])| { let i = i as f64; [x * (if i == 0. { 1.127 } else { 0.976 }), h - 0.214, z + 0.057] }).collect::<Vec<_>>();
m.loft(PAINT, f.body, &top, &low, false);
m.loft(RUBBER, rgb(0x13171b), &top, &top.iter().copied().map(|[x, h, z]| [x, h + 0.02, z]).collect::<Vec<_>>(), false);
let px = s * 0.996;
m.box_(TRIM, rgb(0x373c40), [px, y - 0.048, front + 0.263], [0.321, 0.163, 0.338]);
m.rod(TRIM, rgb(0x505658), [px, y - 0.059, front + 0.147], [px, y - 0.059, front - 0.084], 0.091, 10., 0.091, true);
for i in js::range(0., 3.) {
m.box_(PAINT, rgb(0xcbd0cf), [px, y - 0.117 + i * 0.056, front - 0.101], [0.341, 0.048, 0.054]);
}
m.rod(ALLOY, rgb(0x797e7e), [s * 1.236, y - 0.038, front + 0.263], [s * 1.236, y - 0.038, front + 0.013], 0.081, 10., 0.081, true);
m.ring(ALLOY, rgb(0xb0b3b0), &flat_at(front + 0.009), s * 1.236, y - 0.038, 0.131, 0.129, 0.046, 0.022);
m.tube(RUBBER, rgb(0x1b2022), &[[s * 1.236, y - 0.087, front + 0.053], [s * 1.19, y - 0.24, front + 0.119], [s * 1.07, 0.397, front + 0.215], [s * 0.957, 0.34, front + 0.258], [s * 0.813, 0.329, front + 0.321], [s * 0.679, 0.377, front + 0.364], [s * 0.531, y - 0.158, front + 0.371]], 0.019, 8., false);
m.box_(TRIM, rgb(0x686e71), [s * 0.187, 0.57, front - 0.048], [0.069, 0.177, 0.143]);
m.fill(PAINT, rgb(0xffcc27), &flat_at(front - 0.175), &[[s * 0.126, 0.552], [s * 0.156, 0.496], [s * 0.096, 0.496]]);
}
m.housing(PAINT, rgb(0xcccfc9), [0., 0.517, front - 0.062], [0.428, 0.178, 0.222], 0.033, 'z', 4.);
}

// The violet belt meets the lower part of the windows and stops at each
// stainless door. It curves around the small end windows at the gangway.
pub fn woojin_side(m: &CoachMesh, f: &TrainSpec, side: f64, a: f64, v: f64, j: f64, ww: f64) {
let x = side * (f.width / 2. + 0.002);
let b = f.floor;
let z = (a + v) / 2.;
let S = |u: f64, y: f64| [x, b + y, u];
let end = j == 0. || j == 4.;
if !end {
let curve = |u: f64| {
let t = clamp(u, 0., 1.);
t * t * (3. - 2. * t)
};
for q in SIDES {
m.patch(PAINT, f.band, &(|u: f64, t: f64| {
let d = u * (v - a) / 2.;
let rise = curve((d - ww / 2. - 0.004) / 0.26);
S(z + q * d, mix(0.679 + 0.282 * rise, 0.788 + 0.447 * rise, t))
}), if m.detailed { 32. } else { 18. }, 1.);
}
if j == 1. || j == 3. {
m.sticker(DARK_GLYPH, PLACARD.operator, &S, if j == 1. { a + 0.341 } else { v - 0.341 }, 0.466, -side * 0.482, 0.129);
}
return;
}
if ww <= 0.15 {
m.round(PAINT, f.band, &S, v - 0.087, 1.092, 0.174, 0.275, 0.08, 5.);
return;
}
let q = if j == 0. { 1. } else { -1. };
let r = (v - a) / 2.;
let w = ww / 2. + 0.022;
let T = |u: f64, y: f64| S(z + q * (u - r), y);
// Half of the diagonal design on each side of the bellows. Keep paint
// out of the actual glass, even on the narrower end-saloon windows.
m.sheet(PAINT, f.band, &T, 0., 0.953, r - w, 1.231, None);
m.sheet(PAINT, f.band, &T, r + w, 0.953, 2. * r, 1.231, None);
if q * side > 0. {
m.fill(PAINT, f.band, &T, &[[0., -0.171], [r * 1.93, -0.171], [r * 1.73, 0.253], [0., 0.253]]);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(r * 1.64 * u, 1.764 + t * 0.53 * js::sqrt(1. - u * u))), 20., 1.);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(mix(0., r - w, u), mix(1.764 - 0.485 * js::sqrt(u), 1.765, t))), 12., 1.);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(mix(r + w, r * 1.64, u), mix(1.273 + 0.49 * u * u, 1.765, t))), 12., 1.);
} else {
m.fill(PAINT, f.band, &T, &[[0., 1.876], [r * 1.68, 1.876], [r * 1.86, 2.29], [0., 2.29]]);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(r * 1.64 * u, mix(0.791 - 0.973 * js::sqrt(1. - u * u), 0.791, t))), 20., 1.);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(mix(0., r - w, u), mix(0.786, 0.79 + 0.128 * u, t))), 10., 1.);
m.patch(PAINT, f.band, &(|u: f64, t: f64| T(mix(r + w, r * 1.64, u), mix(0.786, 0.914 - 0.128 * u, t))), 10., 1.);
}
}

// Small permanent lettering is separate from the instanced centre-car
// shell so every car keeps its number when the player changes interior.
pub fn woojin_numbers(m: &CoachMesh, f: &TrainSpec, index: f64) {
for s in SIDES {
let S = side_at(s * (f.width / 2. + 0.005));
for q in SIDES {
let edge = f.doors[(if q < 0. { 1. } else { 2. }) as usize] + q * f.door_width / 2.;
m.sticker(DARK_GLYPH, PLACARD.woojin[index as usize], &S, edge + q * 0.341, f.floor + 0.478, -s * 0.308, 0.101);
}
}
}
