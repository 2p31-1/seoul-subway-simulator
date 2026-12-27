//! src/train/korail.ts
#![allow(non_snake_case)]
use crate::train::util::*;
use crate::js;
use crate::train::fleet::{TrainSpec};
use crate::train::shell::{CarSpace};
use crate::train::geometry::*;
use crate::train::printing::PLACARD;

// Approximate proportions from 블루힐's photographs of the actual four sets.
// https://hnlee6.tistory.com/1767  5111 before renumbering (2008-06-17)
// https://hnlee6.tistory.com/1768  311047 (2023-10-13)
// https://hnlee6.tistory.com/1769  312014 and 312025 (2023-10-10 and 18)
// Oblique views of the same generations clarify the lamp bezels and side returns.
// https://commons.wikimedia.org/wiki/File:Korail_Class_311000_EMU.jpg
// https://commons.wikimedia.org/wiki/File:Korail_Class_311_(2nd_generation).JPG
// https://commons.wikimedia.org/wiki/File:둥글이_31151.jpg
// https://commons.wikimedia.org/wiki/File:331000호대_311B65편성.jpg
// https://commons.wikimedia.org/wiki/File:Korail_312000_(5th-gen),_Line_1,_Yongsan_(20240404).jpg
// https://commons.wikimedia.org/wiki/File:큐브(31219)_와_신주둥이(31215).jpg
// type Edge=number|((x:number)=>number)

fn at(edge: &dyn Fn(f64) -> f64, x: f64) -> f64 {
edge(x)
}

const SEAL: f64 = rgb(0x11161b);
const BLUE: f64 = rgb(0x123b91);
const BLACK: f64 = rgb(0x1b2029);

/// Upper edge of the open coupler bay on 312014 and 312025, metres above the rail.
const BAY: f64 = 1.094;

const REFLECTOR: Finish = Finish::new([0.19, 0.34, 0.114, 2.]);

const LIGHT_METAL: Finish = Finish::new([0.32, 0.32, 0.103, 2.]);

fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, car: &str, rear: bool, d: f64) {
let flat = car == "5111";
let round = car == "311047";
let white = car == "312025";
let x = d * (if flat { 1.036 } else if round { 1.021 } else if white { 1.024 } else { 1.017 });
let y = if flat { 1.331 } else if round { 1.403 } else if white { 1.594 } else { 1.487 };
if round {
// The metal insert flares outwards, interrupting the red paint at the door seam.
let cheek = |depth: f64, inset: f64| move |u: f64, v: f64| {
let theta = (v - 0.5) * js::PI;
let dx = mix(-0.095 - (0.149 - inset) * js::cos(theta), 0.321, u);
S(depth)(x + d * dx, y + 0.032 * u + js::sin(theta) * (0.149 + 0.064 * js::pow(u, 2.) - inset))
};
m.patch(TRIM, rgb(0x464744), &cheek(0.032, 0.), 6., 10.);
m.patch(LIGHT_METAL, rgb(0xbdbdb5), &cheek(0.039, 0.012), 6., 10.);
} else if flat || white {
let w = if white { 0.238 } else { 0.523 };
let h = if white { 0.312 } else { 0.278 };
let r = if white { 0.027 } else { 0.014 };
m.round(RUBBER, SEAL, &S(0.049), x, y, w + 0.018, h + 0.019, r, 5.);
m.ring_with(LIGHT_METAL, if white { rgb(0x6c7175) } else { rgb(0x706d65) }, &S(0.052), x, y, w, h, r, 0.018, &S(0.057), js::max(0.001, r - 0.018), 5.);
m.round(if white { TRIM } else { LIGHT_METAL }, if white { rgb(0x292b30) } else { rgb(0xb3afa3) }, &S(0.058), x, y, w - 0.035, h - 0.035, 0.008, 5.);
if m.detailed {
for side in SIDES {
for sign in SIDES {
let a = x + side * (w * 0.5 - 0.028);
let b = y + sign * (h * 0.5 - 0.028);
m.rod(TRIM, rgb(0x484643), S(0.057)(a, b), S(0.063)(a, b), 0.008, 6., 0.008, true);
}
}
}
} else {
// The large diagonal pair of corner radii on 312014 gives the clear
// cover its handed outline. An ordinary capsule loses the lower lip.
let bezel = |inset: f64, depth: f64| {
let mut rim: Vec<V> = vec![];
for j in js::range(0., 4.) {
let radius = vec![0.071, 0.179, 0.065, 0.176][j as usize];
let cx = (if j == 0. || j == 3. { 1. } else { -1. }) * (0.216 - radius);
let cy = (if j < 2. { 1. } else { -1. }) * (0.335 - radius);
for k in js::range_to(0., 5.) {
let angle = (j + k / 5.) * js::PI / 2.;
let dy = cy + js::sin(angle) * (radius - inset);
rim.push(S(depth)(x + d * (cx + js::cos(angle) * (radius - inset) + dy * 0.068), y + dy));
}
}
rim
};
let glass = bezel(0.04, 0.059);
m.loft(RUBBER, SEAL, &bezel(0., 0.038), &bezel(0.014, 0.055), true);
m.loft(LIGHT_METAL, rgb(0x62656a), &bezel(0.014, 0.055), &glass, true);
let center = S(0.059)(x, y);
for k in js::range(0., glass.len() as f64) {
m.tri(REFLECTOR, rgb(0x525964), glass[k as usize], glass[((k + 1.) % glass.len() as f64) as usize], center);
if m.detailed && k % 3. == 0. {
let [a, b, _] = glass[k as usize];
m.rod(TRIM, SEAL, S(0.059)(a, b), S(0.064)(a, b), 0.007, 6., 0.007, true);
}
}
}
for e in SIDES {
let a = x + d * e * (if round { 0.11 } else if flat { -0.114 } else if white { 0. } else { 0.009 });
let b = y + (if flat || round { 0. } else { e * (if white { 0.064 } else { 0.133 }) });
let active = (e > 0.) != rear;
let beam = if rear { rgb(0xff1108) } else { rgb(0xfff8ef) };
let lens = if e > 0. { rgb(0x87938e) } else if white { rgb(0x982735) } else { rgb(0x4a2727) };
if active {
// Local lens scatter, batched into the glazing pass. The two UV
// intervals select white headlights or the red tail markers.
let width = if rear { 0.51 } else { 0.69 };
m.sticker(PANE, [if rear { 4. } else { 2. }, 0., 1., 1.], &S(0.106), a, b, width, width);
}
if flat {
// The 2008 set has two separate rectangular reflectors per side.
m.round(RUBBER, SEAL, &S(0.061), a, b, 0.211, 0.173, 0.031, 5.);
m.ring_with(REFLECTOR, if e > 0. { rgb(0xdbd7cc) } else { rgb(0x69635f) }, &S(0.067), a, b, 0.199, 0.161, 0.026, 0.018, &S(0.072), js::max(0.001, 0.026 - 0.018), 5.);
m.round(if active { LED } else { PAINT }, if active { beam } else { lens }, &S(0.074), a, b, 0.163, 0.125, 0.018, 5.);
if m.detailed && e > 0. {
for sign in SIDES {
m.rod(REFLECTOR, rgb(0xc3bcb2), S(0.075)(a - 0.081, b + sign * 0.046), S(0.075)(a + 0.081, b + sign * 0.046), 0.005, 5., 0.005, true);
}
}
} else if white {
let w = 0.154;
let h = 0.118;
m.ring_with(REFLECTOR, rgb(0xa5a196), &S(0.06), a, b, w + 0.007, h + 0.007, 0.019, 0.008, &S(0.066), js::max(0.001, 0.019 - 0.008), 5.);
m.round(PAINT, if active { if rear { rgb(0x9c1412) } else { rgb(0xbac2bd) } } else { lens }, &S(0.067), a, b, w - 0.008, h - 0.01, 0.012, 5.);
if m.detailed {
for j in js::range(0., 4.) {
for k in js::range(0., 5.) {
let cx = a + (k - 2.) * w * 0.171;
let cy = b + (j - 1.5) * h * 0.217;
m.rod(if active { LED } else { REFLECTOR }, if active { beam } else { lens }, S(0.067)(cx, cy), S(0.072)(cx, cy), 0.012, 7., 0.012, true);
}
}
} else if active {
m.round(LED, beam, &S(0.068), a, b, w - 0.021, h - 0.021, 0.009, 5.);
}
} else {
let rad = if round && e < 0. { 0.079 } else if round { 0.112 } else if e > 0. { 0.125 } else { 0.106 };
m.rod(RUBBER, rgb(0x1d2127), S(0.045)(a, b), S(0.068)(a, b), rad + 0.009, 20., rad + 0.009, true);
m.rod(REFLECTOR, rgb(0xbdb8ae), S(0.068)(a, b), S(0.075)(a, b), rad, 20., rad - 0.008, true);
m.rod(TRIM, rgb(0x4a4948), S(0.075)(a, b), S(0.079)(a, b), rad - 0.012, 20., rad - 0.012, true);
m.rod(if active { LED } else { PAINT }, if active { beam } else { lens }, S(0.08)(a, b), S(0.084)(a, b), rad * 0.704, 20., rad * 0.704, true);
if m.detailed {
for k in js::range(0., 8.) {
let u = a + rad * 0.81 * js::sin(k * 0.7854);
let v = b + rad * 0.81 * js::cos(k * 0.7854);
m.rod(REFLECTOR, rgb(0xe1dfd1), S(0.079)(u, v), S(0.082)(u, v), 0.005, 5., 0.005, true);
}
}
}
}
}

fn wiper<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, car: &str, sill: f64, d: f64) {
let flat = car == "5111";
let round = car == "311047";
let single = flat || round;
if single && d > 0. {
return;
}
let lean = if flat { 1. } else { d };
// Read off the parked blades: spindle below the glass, then both ends of the
// rubber. Two in a V on 312014, 312019, 312024, 312025 and 312033, one on
// 311047 and 5111. The tips end 40 to 50 % up the glass.
// https://hnlee6.tistory.com/1769
let [px, drop, lower, low, upper, high] = match car {
"5111" => [-0.038, 0.076, 0.278, 1.985, 0.324, 2.409],
"311047" => [0.195 * d, 0.137, 0.46, 1.977, 0.81, 2.284],
"312025" => [0.087 * d, 0.108, 0.44, 2.06, 1.0, 2.457],
_ => [0.135 * d, 0.24, 0.5, 2.028, 1.04, 2.478],
};
let py = sill - drop;
let v = S(0.094);
let u = lean * mix(lower, upper, 0.56);
let h = mix(low, high, 0.56);
m.wiper(v(px, py), [S(0.065)(lean * lower, low), S(0.065)(lean * upper, high)], || {
m.rod(TRIM, SEAL, S(0.022)(px, py), v(px, py), 0.046, 12., 0.046, true);
m.rod(REFLECTOR, rgb(0x51514f), v(px, py), S(0.103)(px, py), 0.022, 9., 0.022, true);
m.tube(RUBBER, SEAL, &[v(px, py), v(mix(px, u, 0.171), mix(py, h, 0.171)), S(0.083)(u, h)], 0.011, 7., false);
m.rod(TRIM, rgb(0x383837), v(px, py + 0.021), S(0.087)(u, h + 0.022), 0.005, 6., 0.005, true);
let blade = |a: f64, rise: f64| S(0.065)(lean * mix(lower, upper, a), mix(low, high, a) + rise);
m.rod(RUBBER, rgb(0x0c1010), blade(0., 0.), blade(1., 0.), 0.012, 7., 0.012, true);
m.rod(TRIM, rgb(0x313334), blade(0.08, 0.017), blade(0.92, 0.017), 0.005, 6., 0.005, true);
m.rod(TRIM, rgb(0x171819), S(0.085)(u, h), S(0.057)(u, h), 0.018, 7., 0.018, true);
});
}

// Four independent cab profiles, all relative to the end of the car.
// The windscreen is an opening in the loft, also used from the driver's eye.
pub fn korail_nose(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
let flat = f.number == "5111";
let round = f.number == "311047";
let white = f.number == "312025";
let classic = flat || round;
let blunt = !classic && !white;
let red = if round { rgb(0xe57771) } else if flat { rgb(0xd32732) } else { rgb(0xe65657) };
let h = g.half;
let base = f.floor - 0.225;
let z = -f.length / 2. + 0.126;
let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), if round { 0.66 } else { 0.29 });
let S = |depth: f64| move |x: f64, y: f64| {
let r = js::abs(x) / h;
let top = js::max(0., y - 1.82) / 1.93;
// A nearly planar first-generation face, the bulbous 311047 and
// two different corner radii for the later composite nose mouldings.
let shoulder = |start: f64| 1. - js::sqrt(js::max(0., 1. - js::pow(js::max(0., r - start) / (1. - start), 2.)));
let sweep = if flat { 0.02 * r * r + 0.138 * shoulder(0.91) } else if round { 0.154 * r * r + 0.158 * shoulder(0.704) } else if white { 0.038 * r * r + 0.235 * shoulder(0.815) } else { 0.062 * r * r + 0.171 * shoulder(0.74) };
let rake = if round { 0.226 } else if flat { 0.013 } else if white { 0.216 } else { 0.267 };
let chin = (if blunt { 0.057 } else if round { 0.037 } else { 0. }) * js::pow(js::max(0., 1.67 - y), 2.);
[x, y, z + sweep + rake * js::pow(top, 2.) * (1. - 0.82 * js::pow(r, 7.)) + chin - depth]
};
let strip = |mat: Finish, col: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, depth: f64| {
let edge = S(depth);
m.patch(mat, col, &(|u: f64, v: f64| {
let x = mix(a, b, u);
edge(x, mix(at(&lo, x), at(&hi, x), v))
}), js::max(4., js::ceil(js::abs(b - a) * 16.)), 4.);
};
let plate = if rear { PLACARD.tail_number } else { PLACARD.number };
let label = |rect: Rect, x: f64, y: f64, w: f64, height: f64| {
let [u, v, du, dv] = rect;
let face = S(0.052);
let mat = if rect == plate && classic { DARK_GLYPH } else if rect == PLACARD.ad[4] || rect == plate { GLYPH } else { INK };
// Leave a little more vertical gutter around the white wordmark so
// the next row of ads is not sampled by the smaller mip levels.
let margin = if rect == PLACARD.ad[4] { 0.053 } else { 0. };
for i in js::range(0., 12.) {
let a = x + w * (0.5 - i / 12.);
let b = a - w / 12.;
let t = y + height * (0.5 - margin);
let l = y - height * (0.5 - margin);
m.card(mat, [u + i * du / 12., v + dv * margin, du / 12., dv * (1. - 2. * margin)], face(a, t), face(b, t), face(b, l), face(a, l));
}
};
let skin = if white { PAINT } else { LIGHT_METAL };
// The painted face of 312014 lies 9 mm outside its skin. On the curved shoulder
// the two are divided differently and cross, which showed in the cab as torn
// patches of steel in the lining. With one finish on both nothing is seen.
let front_skin = if blunt { PAINT } else { skin };
let outer = if flat { 1.451 } else if round { 1.338 } else { h };
let w = if flat { 1.369 } else if round { 1.216 } else if white { 1.317 } else { 1.161 };
let edge = |x: f64| js::min(1., js::abs(x) / w);
let arc = |x: f64| { if round { 0.078 * js::pow(edge(x), 2.) } else if flat { 0.008 * js::pow(edge(x), 4.) } else { 0.012 * js::pow(edge(x), 6.) } };
let corner = |x: f64| js::pow(edge(x), 28.) * (if classic { 0.096 } else { 0.039 });
let bottom = |x: f64| (if flat { 1.878 } else if round { 1.882 } else if white { 1.918 } else { 1.964 }) + arc(x) + corner(x);
let top = |x: f64| (if flat { 2.925 } else if round { 2.886 } else if white { 3.018 } else { 2.992 }) - 0.012 * js::pow(edge(x), 6.) - corner(x);
let brow = |x: f64| cap(x) - (if round { 0.249 } else if white { 0.092 } else if blunt { 0.018 } else { 0.087 }) - (if round { 0.084 } else if classic { 0.148 } else { 0.016 }) * js::pow(x / outer, 12.);
let lip = |x: f64| { if white { 1.299 + 0.314 * js::pow(x / outer, 16.) } else if round { 1.092 + 0.013 * js::pow(edge(x), 2.) } else if flat { 1.055 } else { BAY } };
// Use the same horizontal divisions for all three pieces at the opening.
// A full-width strip skips the corner vertices and leaks sky beside the seal.
let opening = if white { 1.267 } else { 1.092 };
if classic {
strip(skin, f.body, -w, w, &|_: f64| base, &bottom, 0.);
} else {
// The coupler bay is open to the front below this line. The narrow overlap
// is behind the skin, so different horizontal divisions leave no slit.
strip(front_skin, f.body, -w, w, &|_: f64| BAY, &bottom, 0.);
for d in SIDES {
strip(skin, f.body, d * opening, d * w, &|_: f64| base, &|_: f64| BAY + 0.015, -0.002);
m.patch(RUBBER, SEAL, &(|u: f64, v: f64| {
let y = mix(base, BAY, v);
[d * opening, y, mix(S(0.)(opening, y)[2], g.front, u)]
}), 2., 2.);
}
}
strip(front_skin, f.body, -w, w, &top, &cap, 0.);
strip(PANE, rgb(0x0e2434), -w, w, &bottom, &top, 0.);
for d in SIDES {
let x = d * h;
strip(front_skin, f.body, w * d, x, &|_: f64| base, &bottom, 0.);
strip(front_skin, f.body, w * d, x, &bottom, &top, 0.);
strip(front_skin, f.body, w * d, x, &top, &cap, 0.);
m.patch(skin, f.body, &(|u: f64, v: f64| {
let y = mix(base, g.eave, v);
[x, y, mix(S(0.)(x, y)[2], g.front, u)]
}), 1., 6.);
strip(PAINT, if classic { SEAL } else if blunt { rgb(0x1456a4) } else { BLUE }, d * w, d * outer, &bottom, &top, 0.009);
strip(RUBBER, SEAL, d * w, d * (if classic { outer } else if blunt { 1.254 } else { 1.371 }), &bottom, &top, 0.019);
}
m.patch(skin, f.body, &(|u: f64, v: f64| {
let x = h * js::sin((u - 0.5) * js::PI);
let y = cap(x);
[x, y, mix(S(0.)(x, y)[2], g.front, v)]
}), 48., 1.);
m.patch(TRIM, BLACK, &(|u: f64, v: f64| {
let x = mix(-h, h, u);
let y = if !classic && js::abs(x) < opening { BAY } else { base };
[x, y, mix(S(0.)(x, y)[2], g.front, v)]
}), 40., 1.);
// Inside the cab the deep reveal and flexible inner gasket follow the
// actual opening. No interior overlay is placed across the driver's view.
for q in SIDES {
let line = |x: f64| if q < 0. { bottom(x) } else { top(x) };
strip(RUBBER, rgb(0x11181c), -w, w, &(|x: f64| line(x) - q * 0.006), &(|x: f64| line(x) + q * 0.038), -0.001);
strip(RUBBER, rgb(0x151819), -w, w, &line, &(|x: f64| line(x) + q * 0.024), 0.03);
strip(RUBBER, rgb(0x11181c), q * (w - 0.01), q * (w + 0.019), &(|x: f64| bottom(x) - 0.024), &(|x: f64| top(x) + 0.024), -0.002);
if !m.detailed {
continue;
}
let steps = js::ceil(32. * w);
// Connect the projecting outer gasket to its inside edge, including
// the short return at each pillar seen obliquely from the driving seat.
m.patch(RUBBER, SEAL, &(|u: f64, v: f64| {
let x = mix(-w, w, u);
S(mix(0.03, -0.003, v))(x, line(x) + q * 0.014 * v)
}), steps, 1.);
m.patch(RUBBER, SEAL, &(|u: f64, v: f64| S(mix(0.03, -0.003, v))(q * w, mix(bottom(w) - 0.014 * v, top(w) + 0.014 * v, u))), 6., 1.);
m.patch(DESK, rgb(0x343739), &(|u: f64, v: f64| {
let t = 2. * u - 1.;
S(-0.003 - v * 0.109)(t * (w + 0.042 * v), line(t * w) + q * (0.014 + v * 0.027))
}), steps, 4.);
m.patch(DESK, rgb(0x283034), &(|u: f64, v: f64| {
let t = 2. * u - 1.;
S(-0.112)(t * (w + 0.042 + 0.05 * v), line(t * w) + q * (0.041 + 0.042 * v))
}), steps, 1.);
let flange = |u: f64, v: f64| {
let x = q * (w + 0.042 * v);
S(-0.003 - 0.109 * v)(x, mix(bottom(w) - 0.014 - v * 0.027, top(w) + 0.014 + v * 0.027, u))
};
m.patch(DESK, rgb(0x393d3f), &flange, 6., 4.);
m.patch(DESK, rgb(0x26282a), &(|u: f64, v: f64| {
let margin = 0.041 + 0.042 * v;
S(-0.112)(q * (w + 0.042 + 0.05 * v), mix(bottom(w) - margin, top(w) + margin, u))
}), 6., 1.);
strip(RAIL, rgb(0x9b9c99), q * (w + 0.092), q * (w + 0.096), &|_: f64| bottom(w) - 0.083, &|_: f64| top(w) + 0.083, -0.112);
}
strip(PAINT, if classic { red } else { BLUE }, -outer, outer, &lip, &bottom, 0.009);
strip(PAINT, if classic { SEAL } else { BLUE }, -outer, outer, &top, &brow, 0.009);
let inner = if classic { outer - 0.041 } else if blunt { 1.254 } else { 1.371 };
let glass_top = |x: f64| brow(x) - 0.024 - (if classic { 0.093 } else { 0.119 }) * js::pow(x / inner, 18.);
strip(PAINT, if flat { rgb(0x1b3a8a) } else { BLACK }, -inner, inner, &top, &glass_top, 0.018);
strip(TRIM, SEAL, -inner, inner, &(|x: f64| glass_top(x) - 0.013), &glass_top, 0.022);
strip(RUBBER, SEAL, -inner, inner, &top, &(|x: f64| top(x) + 0.053), 0.022);
if classic {
let band = |x: f64| bottom(x) - corner(x) - 0.156;
strip(PAINT, BLUE, -outer, outer, &band, &bottom, 0.017);
strip(TRIM, SEAL, -outer, outer, &(|x: f64| bottom(x) - 0.037), &bottom, 0.025);
// The pillar of 311047 is a wide dark frame around one bright strip.
let frame = if round { [0.633, 0.777] } else { [0.652, 0.76] };
strip(RUBBER, SEAL, frame[0], frame[1], &bottom, if flat { &brow } else { &top }, 0.035);
strip(if round { LIGHT_METAL } else { TRIM }, if round { rgb(0xe6e6e2) } else { rgb(0x33363a) }, if round { 0.674 } else { 0.682 }, if round { 0.734 } else { 0.725 }, &bottom, &top, 0.041);
for d in SIDES {
m.round(TRIM, SEAL, &S(0.034), d * 0.432, bottom(0.432) - 0.077, 0.191, 0.031, 0.009, 5.);
}
strip(RUBBER, BLACK, 0.698, 0.708, &lip, &bottom, 0.033);
if round {
strip(CHROME, rgb(0x85898a), 0.695, 0.699, &lip, &bottom, 0.035);
strip(TRIM, rgb(0x54534e), 0.702, 0.71, &top, &brow, 0.027);
strip(PAINT, rgb(0xe87c74), -outer, outer, &(|x: f64| band(x) - 0.154), &band, 0.019);
} else {
strip(PAINT, rgb(0xed4c49), -outer, outer, &(|x: f64| band(x) - 0.064), &band, 0.019);
}
label(PLACARD.ad[4], 0., if round { 1.471 } else { 1.242 }, if round { 0.874 } else { 0.878 }, 0.229);
label(plate, 0., if round { 1.244 } else { 1.433 }, if round { 0.671 } else { 0.549 }, 0.166);
strip(CHROME, rgb(0xb9bbb8), -outer, outer, &(|x: f64| lip(x) - 0.026), &lip, 0.016);
} else {
for d in SIDES {
let x = d * h;
if blunt {
// The convex blue cheeks run over the shoulder to the roof seam.
m.patch(PAINT, rgb(0x1456a4), &(|u: f64, v: f64| {
let y = mix(base, g.eave, v);
[x + d * 0.004, y, mix(S(0.025)(x, y)[2], g.front + 0.224, u)]
}), 1., 10.);
strip(PAINT, rgb(0x1456a4), d * inner, x, &|_: f64| base, &brow, 0.024);
} else {
// The Cube carries the set ID on the solid side ahead of the crew door.
let end = g.front + 0.409;
m.patch(PAINT, BLUE, &(|u: f64, v: f64| {
let y = mix(lip(x) + 0.306 * u + 0.054 * js::pow(u, 16.), brow(x) + 0.039 * js::sin(js::PI * u), v);
[x + d * 0.004, y, mix(S(0.01)(x, y)[2], end, u)]
}), 14., 8.);
let [u, v, du, dv] = PLACARD.set_number;
m.sticker(GLYPH, [u + du * 0.033, v + dv * 0.085, du * 0.934, dv * 0.83], &side_at(x + d * 0.008), end - 0.185, 2.212, -d * 0.264, 0.261);
}
}
let lower_edge = |x: f64| lip(x) + (if white { 0.073 } else { 0. }) + 0.045 * js::pow(x / inner, 12.);
strip(PAINT, BLACK, -inner, inner, &lower_edge, &bottom, 0.027);
strip(RUBBER, SEAL, -inner, inner, &lower_edge, &(|x: f64| lower_edge(x) + 0.018), 0.028);
// A dark return follows the edge of the bay and rounds its upper corners.
strip(RUBBER, rgb(0x10151c), -opening, opening, &|_: f64| BAY - 0.004, &|_: f64| BAY + 0.014, 0.034);
for d in SIDES {
let corner = |x: f64| BAY - 0.09 * js::pow(js::max(0., (js::abs(x) / opening - 0.9) / 0.1), 2.);
strip(if white { skin } else { PAINT }, if white { f.body } else { BLACK }, d * opening * 0.9, d * opening, &corner, &|_: f64| BAY + 0.01, if white { 0. } else { 0.026 });
if blunt {
// The black face runs down between the bay and the blue cheek.
strip(PAINT, BLACK, d * opening, d * inner, &|_: f64| base, &|_: f64| BAY + 0.06, 0.026);
}
}
let accent = |x: f64| bottom(x) - corner(x) - 0.139 + 0.054 * js::pow(x / inner, 4.);
let width = if white { 0.083 } else { 0.113 };
strip(PAINT, red, if white { -0.776 } else { -inner }, inner, &accent, &(|x: f64| accent(x) + width), 0.037);
if white {
m.fill(PAINT, red, &S(0.037), &[[-0.776, accent(-0.776)], [-0.838, accent(-0.776) + width], [-0.776, accent(-0.776) + width]]);
}
strip(CHROME, rgb(0x858b96), -w, w, &(|x: f64| bottom(x) - 0.018), &(|x: f64| bottom(x) - 0.006), 0.034);
strip(CHROME, rgb(0xb5babb), -w, w, &(|x: f64| top(x) + 0.006), &(|x: f64| top(x) + 0.016), 0.034);
let py = if white { 1.564 } else { 1.452 };
let pw = if white { 1.151 } else { 0.971 };
let ph = if white { 0.344 } else { 0.391 };
m.ring_with(RUBBER, rgb(0x0e1119), &S(0.036), 0., py, pw, ph, 0.016, 0.016, &S(0.042), js::max(0.001, 0.016 - 0.016), 5.);
m.round(PAINT, rgb(0x252931), &S(0.043), 0., py, pw - 0.031, ph - 0.031, 0.004, 5.);
if m.detailed {
for d in SIDES {
for e in SIDES {
let a = d * (pw / 2. - 0.033);
let b = py + e * (ph / 2. - 0.038);
m.rod(TRIM, rgb(0x80868b), S(0.044)(a, b), S(0.048)(a, b), 0.008, 6., 0.008, true);
}
}
}
label(PLACARD.ad[4], if white { -1.122 } else { 0. }, if white { 1.815 } else { 1.524 }, if white { 0.417 } else { 0.864 }, if white { 0.101 } else { 0.201 });
label(plate, 0., if white { py } else { 1.366 }, if white { 0.937 } else { 0.701 }, if white { 0.248 } else { 0.163 });
}
// Both modern cars have a single glazed header and a central auxiliary lamp.
let display_y = if flat { 3.199 } else if round { 3.116 } else if white { 3.285 } else { 3.221 };
if !classic {
let span = if white { 1.171 } else { 1.179 };
let arc = |x: f64| display_y + 0.124 + (if white { 0.017 } else { 0.071 }) * (1. - js::pow(x / span, 2.)) - 0.074 * js::pow(x / span, 20.);
let sill = |x: f64| display_y - 0.127 + 0.026 * js::pow(x / span, 20.);
strip(RUBBER, SEAL, -span, span, &sill, &arc, 0.032);
strip(REFLECTOR, rgb(0x36424b), -span + 0.03, span - 0.03, &(|x: f64| sill(x) + 0.026), &(|x: f64| arc(x) - 0.026), 0.036);
}
let box_ = |rect: Rect, x: f64, w: f64, h: f64| {
m.round(TRIM, rgb(0x1a2025), &S(0.041), x, display_y, w + 0.041, h + 0.033, 0.024, 5.);
label(rect, x, display_y, w, h);
};
box_(PLACARD.destination, if flat { 0. } else if round { -0.143 } else { -0.514 }, if flat { 0.622 } else if round { 0.728 } else { 0.642 }, if flat { 0.243 } else { 0.173 });
box_(PLACARD.service, if flat { 0.997 } else if round { 0.884 } else { 0.5 }, 0.411, 0.16);
if !classic {
m.rod(TRIM, rgb(0x838987), S(0.034)(0., display_y), S(0.046)(0., display_y), 0.071, 18., 0.071, true);
m.rod(ALLOY, rgb(0xc3c9c9), S(0.047)(0., display_y), S(0.051)(0., display_y), 0.055, 14., 0.055, true);
if m.detailed {
for i in js::range(0., 6.) {
let a = 0.036 * js::cos(i * js::PI / 3.);
let b = display_y + 0.036 * js::sin(i * js::PI / 3.);
m.rod(REFLECTOR, rgb(0xf0e6cb), S(0.051)(a, b), S(0.055)(a, b), 0.011, 7., 0.011, true);
}
}
}
for d in SIDES {
lamps(m, &S, &*f.number, rear, d);
wiper(m, &S, &*f.number, bottom(0.), d);
}
}

// The 2008 photo shows the uncapped 5000-series head and stepped support.
// All three 2023 sets were photographed with the dust cover in place.
fn coupling(m: &CoachMesh, front: f64, y: f64, flat: bool) {
// All four heads sit back in their wells, under the edge of the face.
let front = front + 0.2;
let body = if flat { rgb(0x514842) } else { rgb(0x292d31) };
m.box_(TRIM, body, [0., y, front + 0.136], [0.321, 0.247, 0.503]);
if flat {
let face = flat_at(front - 0.148);
m.housing(TRIM, body, [0., y, front - 0.045], [0.407, 0.336, 0.193], 0.039, 'z', 4.);
m.ring(ALLOY, rgb(0x807269), &face, 0., y, 0.396, 0.301, 0.026, 0.043);
m.round(RUBBER, SEAL, &flat_at(front - 0.145), 0., y, 0.323, 0.218, 0.021, 5.);
m.rod(TRIM, rgb(0x71665f), [0.043, y, front - 0.139], [0.006, y, front - 0.279], 0.077, 8., 0.036, true);
m.box_(TRIM, rgb(0x565453), [-0.097, y - 0.016, front - 0.172], [0.051, 0.086, 0.059]);
for d in SIDES {
m.box_(TRIM, rgb(0x554d45), [d * 0.321, y - 0.167, front + 0.078], [0.422, 0.058, 0.133]);
m.box_(ALLOY, rgb(0x89867d), [d * 0.514, y - 0.056, front + 0.083], [0.108, 0.177, 0.054]);
m.rod(RUBBER, SEAL, [d * 0.514, y - 0.032, front + 0.067], [d * 0.514, y - 0.032, front + 0.031], 0.041, 10., 0.041, true);
if m.detailed {
for s in SIDES {
let x = d * 0.162;
let b = y + s * 0.115;
m.rod(TRIM, rgb(0x292825), face(x, b), [x, b, front - 0.161], 0.019, 6., 0.019, true);
}
}
}
return;
}
// Offset the crown and taper the folds towards the front of the cover.
let ring = |z: f64, w: f64, h: f64, shift: f64| {
let profile = [[1., 0.42], [0.74, 0.91], [0.02, 1.], [-0.83, 0.773], [-1., 0.13], [-0.784, -0.79], [-0.42, -1.], [0.623, -0.971], [0.899, -0.44]];
profile.iter().enumerate().map(|(i, [a, b])| { let i = i as f64; [w * a + shift, y + b * h - 0.068, front + z + 0.036 * js::sin(i * 19. + z * 7.)] }).collect::<Vec<_>>()
};
let a = ring(0.126, 0.259, 0.201, 0.);
let b = ring(-0.153, 0.242, 0.197, 0.021);
let c = ring(-0.321, 0.191, 0.156, -0.017);
m.loft(RUBBER, rgb(0x202328), &a, &b, true);
m.loft(RUBBER, rgb(0x292a2f), &b, &c, true);
let center = [0.036, y - 0.123, front - 0.296];
for i in js::range(0., c.len() as f64) {
m.tri(RUBBER, if js::truthy(i % 2.) { rgb(0x2f3134) } else { rgb(0x222426) }, c[i as usize], c[((i + 1.) % c.len() as f64) as usize], center);
}
}

fn modern_apron(m: &CoachMesh, f: &TrainSpec, front: f64) {
let white = f.number == "312025";
let half = f.width / 2.;
let steel = rgb(0x3d4042);
// Recessed equipment and a narrower lower guard behind the two buffers.
m.box_(RUBBER, SEAL, [0., 0.778, front + 0.5], [if white { 2.53 } else { 2.18 }, 0.632, 0.05]);
m.box_(TRIM, steel, [0., 0.342, front + 0.473], [2.024, 0.346, 0.117]);
m.box_(TRIM, rgb(0x252729), [0., 0.169, front + 0.422], [2.027, 0.027, 0.055]);
for d in SIDES {
if white {
let rows = [[0.931, 1.266], [0.669, 1.269], [0.551, 1.302], [0.511, 1.357]];
let row = |[h, width]: UV| {
let k = (0.925 - h) * 0.067;
vec![[d * width, h, front + 0.142 + k], [d * 1.376, h, front + 0.179 + k], [d * 1.49, h, front + 0.236 + k], [d * 1.541, h, front + 0.305 + k], [d * half, h, front + 0.407], [d * half, h, front + 1.081]]
};
for k in js::range(1., rows.len() as f64) {
m.loft(PAINT, f.body, &row(rows[(k - 1.) as usize]), &row(rows[k as usize]), false);
}
let edge = row(rows[0]).into_iter().map(|[x, y, z]| [x, y - 0.018, z - 0.008]).collect::<Vec<_>>();
m.tube(TRIM, rgb(0x5b5955), &edge, 0.006, 5., false);
m.tube(TRIM, rgb(0x706f69), &row(rows[rows.len() - 1]), 0.008, 5., false);
} else {
// The 13th batch's blue skin terminates above this dark corner plate.
let S = flat_at(front + 0.237);
m.fill(TRIM, steel, &S, &[[d * 0.927, 0.469], [d * 1.419, 0.469], [d * 1.516, 0.539], [d * 1.516, 0.933], [d * 0.927, 0.933]]);
m.fill(TRIM, steel, &S, &[[d * 0.784, 0.469], [d * 0.927, 0.469], [d * 0.927, 0.649], [d * 0.784, 0.616]]);
m.box_(TRIM, rgb(0x343639), [d * 1.487, 0.735, front + 0.644], [0.059, 0.392, 0.815]);
}
// The two ribbed blocks sit inside the opening, behind the front.
let x = d * (if white { 0.852 } else { 0.805 });
// Read from the 2023 photographs. Those of 312014 are higher and wider.
let deep = front + if white { 0.31 } else { 0.28 };
let middle = if white { 0.8 } else { 0.93 };
m.housing(TRIM, rgb(0x1f2123), [x, middle, deep + 0.103], [if white { 0.339 } else { 0.423 }, 0.337, 0.261], 0.055, 'z', 4.);
for k in js::range(0., 5.) {
let y = middle + (k - 2.) * 0.058;
m.box_(TRIM, rgb(0x3b3e40), [x, y, deep - 0.038], [if white { 0.286 } else { 0.371 }, 0.029, 0.066]);
if m.detailed {
m.box_(TRIM, rgb(0x55585a), [x, y + 0.013, deep - 0.058], [if white { 0.28 } else { 0.365 }, 0.008, 0.027]);
}
}
let socket = d * (if white { 1.182 } else { 1.288 });
let hold = front + if white { 0.16 } else { 0.07 };
m.housing(RUBBER, SEAL, [socket, 0.778, hold + 0.171], [0.134, 0.229, 0.163], 0.031, 'z', 4.);
m.rod(ALLOY, rgb(0x767977), [socket, 0.798, hold + 0.091], [socket, 0.798, hold + 0.059], 0.034, 8., 0.034, true);
m.rod(TRIM, rgb(0x525659), [d * 0.425, 0.687, front + 0.276], [d * 0.452, 0.586, front + 0.126], 0.047, 8., 0.047, true);
m.rod(ALLOY, rgb(0x949493), [d * 0.452, 0.586, front + 0.126], [d * 0.46, 0.556, front + 0.106], 0.051, 8., 0.051, true);
}
m.tube(RUBBER, rgb(0x202224), &[[-0.46, 0.556, front + 0.106], [-0.321, 0.404, front + 0.057], [-0.152, 0.329, front + 0.032], [0., 0.31, front + 0.029], [0.166, 0.338, front + 0.045], [0.345, 0.442, front + 0.081], [0.46, 0.556, front + 0.106]], 0.026, 8., false);
m.tube(RUBBER, rgb(0x252725), &[[0.452, 0.586, front + 0.126], [0.557, 0.388, front + 0.132], [0.911, 0.375, front + 0.171], [1.149, 0.452, front + 0.184], [if white { 1.182 } else { 1.288 }, 0.798, front + if white { 0.219 } else { 0.129 }]], 0.016, 6., false);
}

fn classic_apron(m: &CoachMesh, front: f64, round: bool) {
let rows = if round { vec![[0.917, 0.462], [0.714, 0.446], [0.564, 0.384], [0.487, 0.278], [0.459, 0.], [0.345, 0.]] } else { vec![[0.917, 0.703], [0.548, 0.668], [0.484, 0.605], [0.474, 0.], [0.221, 0.]] };
m.box_(RUBBER, rgb(0x0e1217), [0., 0.681, front + 0.417], [1.541, 0.523, 0.137]);
for d in SIDES {
// The earlier flat plate tapers inwards. The later pressed skirt also
// curls underneath and lifts at each corner of the running board.
let row = |[h, width]: UV| {
let t = (0.917 - h) / (if round { 0.572 } else { 0.696 });
let point = |x: f64, z: f64, lift: f64| [d * (x - (if round { 0.074 } else { 0.082 }) * t * x / 1.45), h + (if round { js::pow(t, 3.) * lift } else { 0. }), front + z + (if round { 0.161 * js::pow(t, 3.) } else { 0.063 * t })];
vec![point(width, 0.148, 0.), point(0.944, 0.179, 0.), point(1.253, 0.217, 0.018), point(1.387, 0.284, 0.072), point(1.436, 0.393, 0.13), point(1.436, 0.953, 0.13)]
};
for k in js::range(1., rows.len() as f64) {
let p = row(rows[(k - 1.) as usize]);
let q = row(rows[k as usize]);
m.loft(LIGHT_METAL, if round { rgb(0xb5b5b0) } else { rgb(0xbcbcb6) }, &p, &q, false);
if rows[(k - 1.) as usize][1] > 0.008 {
m.rod(TRIM, rgb(0x494846), p[0], q[0], 0.009, 6., 0.009, true);
}
}
m.tube(TRIM, rgb(0x696961), &row(rows[rows.len() - 1]), 0.011, 6., false);
let high = if round { 1.089 } else { 1.057 };
let sill = |y: f64| vec![[d * 0.389, y, front + 0.068], [d * 0.937, y, front + (if round { 0.123 } else { 0.075 })], [d * 1.324, y, front + (if round { 0.209 } else { 0.087 })], [d * 1.481, y, front + (if round { 0.283 } else { 0.152 })], [d * 1.56, y, front + (if round { 0.448 } else { 0.293 })]];
let lip = |x: f64, y: f64| [d * x, y, front + 0.068];
m.patch(ALLOY, rgb(0x999a95), &(|u: f64, v: f64| lip(0.389 * u, mix(0.987 - 0.1 * js::pow(u, 9.), high, v))), 10., 1.);
m.sheet(CHROME, rgb(0xcdcfc9), &lip, 0., high, 0.389, high + 0.018, None);
m.loft(ALLOY, rgb(0x999a95), &sill(0.887), &sill(high), false);
m.loft(CHROME, rgb(0xcdcfc9), &sill(high), &sill(high + 0.018), false);
m.loft(TRIM, rgb(0x575852), &sill(0.887), &row(rows[0])[..5], false);
let x = d * (if round { 0.949 } else { 1.013 });
m.round(RUBBER, SEAL, &flat_at(front + 0.129), x, 0.779, 0.196, 0.246, 0.044, 5.);
m.rod(TRIM, rgb(0x5b5c5b), [x, 0.797, front + 0.131], [x, 0.797, front + 0.078], 0.07, 10., 0.07, true);
m.rod(ALLOY, rgb(0xadaba7), [x, 0.797, front + 0.078], [x, 0.797, front + 0.051], 0.044, 8., 0.044, true);
if m.detailed {
for s in SIDES {
m.rod(TRIM, rgb(0x787870), [x + s * 0.072, 0.701, front + 0.13], [x + s * 0.072, 0.701, front + 0.117], 0.009, 6., 0.009, true);
}
}
}
if round {
m.rod(ALLOY, rgb(0x878985), [0.713, 0.883, front + 0.136], [0.726, 0.742, front + 0.034], 0.049, 8., 0.049, true);
m.rod(TRIM, rgb(0x56585a), [-0.569, 0.871, front + 0.187], [-0.592, 0.789, front + 0.162], 0.064, 8., 0.064, true);
m.tube(RUBBER, SEAL, &[[0.726, 0.742, front + 0.034], [0.716, 0.532, front - 0.041], [0.769, 0.469, front - 0.063], [0.963, 0.478, front - 0.031], [1.003, 0.538, front + 0.012], [0.949, 0.797, front + 0.051]], 0.017, 7., false);
m.tube(RUBBER, rgb(0x232426), &[[-0.592, 0.789, front + 0.162], [-0.474, 0.551, front + 0.110], [-0.288, 0.431, front + 0.005], [-0.079, 0.408, front - 0.022], [0.124, 0.504, front - 0.037], [0.174, 0.611, front - 0.001]], 0.031, 8., false);
} else {
m.rod(ALLOY, rgb(0x858375), [-0.623, 0.831, front + 0.141], [-0.562, 0.686, front + 0.012], 0.051, 12., 0.051, true);
m.tube(RUBBER, rgb(0x202022), &[[-0.562, 0.686, front + 0.012], [-0.489, 0.53, front - 0.024], [-0.358, 0.406, front - 0.047], [-0.244, 0.367, front - 0.051], [-0.093, 0.346, front - 0.050], [0.103, 0.367, front - 0.028]], 0.031, 9., false);
m.rod(ALLOY, rgb(0x8a8178), [0.078, 0.367, front - 0.028], [0.231, 0.403, front - 0.005], 0.043, 10., 0.043, true);
m.rod(TRIM, rgb(0x535350), [0.184, 0.403, front - 0.005], [0.195, 0.56, front + 0.139], 0.011, 6., 0.011, true);
}
}

pub fn korail_apron(m: &CoachMesh, f: &TrainSpec, front: f64, y: f64) {
coupling(m, front, y, f.number == "5111");
if f.number.starts_with("312") {
modern_apron(m, f, front);
} else {
classic_apron(m, front, f.number == "311047");
}
}
