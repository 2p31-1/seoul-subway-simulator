//! src/train/nose.ts
#![allow(non_snake_case)]
use crate::train::util::*;
use crate::js;
use crate::train::photo::{photo_face};
use crate::train::woojin::{woojin_face};
use crate::train::arex::{airport_nose};
use crate::train::metropolitan::{korail_nose};
use crate::train::fleet::{TrainSpec};
use crate::train::geometry::*;
use crate::train::shell::{painted, CarSpace};
use crate::train::printing::PLACARD;

struct FaceStyle {
pub width: f64,
pub curve: f64,
pub rake: f64,
// Outer limits of the center escape door, measured on the mask.
pub seams: UV,
}

const OVAL: FaceStyle = FaceStyle { width: 0.926, curve: 0.207, rake: 0.058, seams: [-0.114, 0.446] };

fn styles(code: &str) -> Option<FaceStyle> {
Some(match code {
"Ka" => FaceStyle { width: 0.927, curve: 0.348, rake: 0.19, seams: [-0.212, 0.212] },
"Kb" => FaceStyle { width: 0.96, curve: 0.16, rake: 0.13, seams: [-0.2, 0.2] },
"Kc" => FaceStyle { width: 0.964, curve: 0.31, rake: 0.18, seams: [-0.22, 0.22] },
"Kd" => FaceStyle { width: 0.967, curve: 0.14, rake: 0.036, seams: [-0.22, 0.22] },
"Kf" => FaceStyle { width: 0.949, curve: 0.235, rake: 0.24, seams: [-0.21, 0.21] },
"Kg" => FaceStyle { width: 0.945, curve: 0.29, rake: 0.304, seams: [-0.2, 0.2] },
"Ko" => FaceStyle { width: 0.956, curve: 0.355, rake: 0.46, seams: [-0.23, 0.23] },
"Kp" => FaceStyle { width: 0.941, curve: 0.33, rake: 0.27, seams: [-0.18, 0.18] },
"K2" => FaceStyle { width: 0.942, curve: 0.28, rake: 0.09, seams: [-0.223, 0.223] },
"K3" => FaceStyle { width: 0.964, curve: 0.124, rake: 0.046, seams: [-0.214, 0.214] },
"K4" => FaceStyle { width: 0.948, curve: 0.218, rake: 0.125, seams: [-0.202, 0.202] },
"K6" => FaceStyle { width: 0.949, curve: 0.202, rake: 0.068, seams: [-0.207, 0.207] },
"K7" => FaceStyle { width: 0.957, curve: 0.176, rake: 0.065, seams: [-0.196, 0.196] },
"K8" => FaceStyle { width: 0.972, curve: 0.094, rake: 0.022, seams: [-0.215, 0.215] },
"K9" => FaceStyle { width: 0.946, curve: 0.246, rake: 0.174, seams: [-0.218, 0.218] },
"G" => FaceStyle { width: 0.997, curve: 0.256, rake: 0.013, seams: [-0.067, 0.514] },
"M" => FaceStyle { width: 0.966, curve: 0.202, rake: 0.09, seams: [-0.085, 0.509] },
"H" => FaceStyle { width: 0.988, curve: 0.20, rake: 0.055, seams: [-0.059, 0.474] },
"T" => FaceStyle { width: 0.93, curve: 0.14, rake: 0.058, seams: [-0.107, 0.449] },
"C" => FaceStyle { width: 0.929, curve: 0.178, rake: 0.096, seams: [-0.085, 0.436] },
"Y" => OVAL,
"F" => OVAL,
"Z" => OVAL,
"N" => FaceStyle { width: 0.976, curve: 0.188, rake: 0.048, seams: [-0.086, 0.462] },
"A" => FaceStyle { width: 0.912, curve: 0.131, rake: 0.174, seams: [0.24, 0.995] },
"I" => FaceStyle { width: 0.922, curve: 0.023, rake: 0.013, seams: [-0.034, 0.535] },
"S" => FaceStyle { width: 0.941, curve: 0.067, rake: 0.04, seams: [0.431, 0.996] },
"E" => FaceStyle { width: 0.996, curve: 0.263, rake: 0.019, seams: [0.305, 0.993] },
_ => return None,
})
}

// type Profile=(x:number)=>number

pub fn driving_side(f: &TrainSpec) -> f64 {
if f.code == "E" || f.code == "K7" || f.code == "K9" { -1. } else { 1. }
}

const MASK_BLACK: f64 = rgb(0x151c25);

const UNDERCOAT: f64 = rgb(0x080d13);

const BRIGHT_METAL: f64 = rgb(0xc9d1d1);

const DARK_METAL: f64 = rgb(0x444b50);

// A 12-600 series light pocket. The sheet metal stops at a capsule-shaped
// opening. Its folded lip, rubber seal, reflectors and lenses sit behind it.
fn oedo_pocket<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, side: f64, b: f64, low: &impl Fn(f64) -> f64, band: f64, rear: bool) {
let cx = side * 0.927;
let cy = b - 0.022;
let base = b - 0.225;
let size = if m.detailed { 36. } else { 16. };
let section = |extent: f64, r: f64, rise: f64, depth: f64, u: f64, q: f64| {
let dx = extent * js::sin((u - 0.5) * js::PI);
let round = js::max(0., js::abs(dx) - extent + r);
let edge = js::sqrt(js::max(0., r * r - round * round));
S(depth)(cx + dx, cy + rise + q * edge)
};
let pocket = Finish::new([0.267, 0.12, 0.477, 1.]);
let shadow = Finish::new([0.31, 0.08, 0.24, 1.]);
for q in SIDES {
let edge = |u: f64| section(0.239, 0.132, 0., 0., u, q);
m.patch(PAINT, band, &(|u: f64, v: f64| {
let pt = edge(u);
let x = -pt[0];
S(0.)(x, mix(pt[1], if q < 0. { base } else { low(x) }, v))
}), size, 2.);
let arc = |extent: f64, r: f64, rise: f64, depth: f64| {
let mut path: Vec<V> = vec![];
for j in js::range_to(0., size) {
path.push(section(extent, r, rise, depth, j / size, q));
}
path
};
let mouth = arc(0.239, 0.132, 0., 0.);
let bevel = arc(0.232, 0.125, 0.001, 0.003);
let inner = arc(0.205, 0.101, 0.008, -0.041);
let seal = arc(0.193, 0.089, 0.011, -0.052);
let back = arc(0.185, 0.082, 0.011, -0.059);
m.loft(pocket, rgb(0xe8588f), &mouth, &bevel, false);
m.loft(if q < 0. { pocket } else { shadow }, if q < 0. { rgb(0xe34383) } else { rgb(0x831b4e) }, &bevel, &inner, false);
m.loft(PAINT, rgb(0x68253e), &inner, &seal, false);
m.loft(RUBBER, rgb(0x13171d), &seal, &back, false);
let mid = back.iter().copied().map(|[x, _, _]| S(-0.062)(-x, cy + 0.011)).collect::<Vec<_>>();
m.loft(TRIM, rgb(0x272c34), &back, &mid, false);
}
for q in SIDES {
let x = cx + q * side * 0.078;
let y = cy + 0.011;
let lit = if rear { q > 0. } else { q < 0. };
let axis = |depth: f64| S(depth)(x, y);
let n = if m.detailed { 24. } else { 12. };
m.rod(RUBBER, rgb(0x0d1216), axis(-0.076), axis(-0.047), 0.077, n, 0.077, true);
m.rod(CHROME, rgb(0xd4d6dc), axis(-0.048), axis(-0.037), 0.069, n, 0.064, true);
m.rod(TRIM, rgb(0x4b525b), axis(-0.036), axis(-0.029), 0.06, n, 0.06, true);
m.rod(if lit { LED } else { GEL }, if lit { if rear { rgb(0xfc1527) } else { rgb(0xfffaf2) } } else { rgb(0x69717a) }, axis(-0.028), axis(-0.02), 0.055, n, 0.051, true);
if m.detailed {
for i in js::range_to(-3., 3.) {
let a = js::sqrt(js::pow(0.048, 2.) - js::pow(i * 0.012, 2.)) * 0.707;
let h = i * 0.0085;
m.rod(if lit { LIGHT } else { TRIM }, if lit { if rear { rgb(0xff2630) } else { rgb(0xfff7ec) } } else { rgb(0x2a323b) }, [axis(-0.019)[0] - a + h, y - a - h, axis(-0.019)[2]], [axis(-0.019)[0] + a + h, y + a - h, axis(-0.019)[2]], 0.003, 5., 0.003, true);
}
}
}
}

// Actual apertures are cut between the sill, pillars and header. Every
// layer conforms to the bodyshell, including the lights, LED masks and wipers.
pub fn nose(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
if photo_face(m, f, g, rear) {
return;
}
if f.code == "Ke" {
return airport_nose(m, f, g, rear);
}
if f.code == "K5" {
return woojin_face(m, f, g, rear);
}
if f.code == "K1" {
return korail_nose(m, f, g, rear);
}
let c = &*f.code;
let body = f.body;
let band = f.band;
let accent = f.accent;
let b = f.floor;
let style = styles(c).or_else(|| styles(if f.length < 18. { "K9" } else { "K4" })).unwrap();
let h = g.half;
let w = h * style.width;
let front = -f.length / 2. + 0.135;
let sign = driving_side(f);
let base = b - 0.225;
let skin = painted(f);
let face = |x: f64, y: f64| {
let n = js::abs(x) / h;
let corner = clamp((n - 0.70) / 0.30, 0., 1.);
let curve = style.curve * (0.29 * n * n + 0.23 * js::pow(n, 6.) + 0.48 * (1. - js::sqrt(1. - 0.999 * corner * corner)));
let rake = style.rake * js::pow((y - b) / 2., 2.);
front + curve + rake
};
let S = |depth: f64| move |x: f64, y: f64| [sign * x, y, face(x, y) - depth];
let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
let rounded = matches!(c.as_bytes(), [b'K', b'a' | b'c' | b'e' | b'f' | b'g' | b'h' | b'i' | b'l' | b'm' | b'n' | b'p']);
let top = |x: f64| {
let q = js::abs(x / w);
match c {
"G" => {
return g.eave - 0.007;
}
"M" => {
return f.height - 0.075 - 0.073 * q * q - 0.273 * js::pow(q, 9.);
}
"N" => {
return cap(x) - 0.118 - 0.072 * js::pow(q, 8.);
}
"S" => {
return cap(x) - 0.097 - 0.057 * js::pow(q, 8.);
}
"I" => {
return f.height - 0.119 - 0.13 * clamp((q - 0.913) / 0.087, 0., 1.);
}
"E" => {
return cap(x) - 0.144;
}
_ => {
return cap(x) - 0.014 - 0.074 * js::pow(q, 7.);
}
}
};
let low = |x: f64| {
let q = js::abs(x / w);
if rounded {
return b + 0.43 + 0.4 * js::pow(q, 3.);
}
match c {
"K9" => {
return b + 0.712;
}
"G" => {
return b + 0.586;
}
"M" => {
return b + 0.329 + 0.19 * q * q + 0.52 * js::pow(q, 5.);
}
"H" => {
return b + 0.695 + 0.03 * q * q;
}
"T" => {
return b + 0.146;
}
"C" => {
return b + 0.61 + 0.322 * q * q + 0.113 * js::pow(q, 6.);
}
"F" | "Y" | "Z" => {
return b + 0.677 + 0.064 * q * q + 0.39 * js::pow(q, 8.);
}
"N" => {
return b + 0.66 + 0.021 * q * q;
}
"E" => {
return b + 0.663 + 0.011 * q * q;
}
"S" => {
return b + 0.73;
}
"I" => {
return b + 0.023;
}
"A" => {
return b - 0.153;
}
_ => {
return b + 0.664;
}
}
};
let head = |x: f64| js::min(top(x) - 0.057, g.eave - (if c == "G" { 0.258 } else if c == "M" { 0.174 } else if c == "E" { 0.213 } else { 0.217 }));
let sill = |x: f64| {
let q = js::abs(x / w);
if rounded {
return b + 0.715 + 0.26 * js::pow(q, 3.);
}
match c {
"G" => {
return b + 0.717;
}
"M" => {
return b + 0.768 + 0.115 * q * q + 0.214 * js::pow(q, 6.);
}
"H" => {
return b + 0.856 + 0.034 * q * q;
}
"T" => {
return b + 0.747 + 0.293 * clamp((q - 0.61) / 0.399, 0., 1.);
}
"C" => {
return low(x) + 0.072;
}
"Y" | "Z" | "F" => {
return b + 0.909 + 0.041 * q * q + 0.044 * js::pow(q, 6.);
}
"A" => {
return b + 0.727 + 0.15 * q * q;
}
"S" => {
return b + 0.762;
}
"E" => {
return b + 0.726;
}
_ => {
return b + 0.773;
}
}
};
let strip = |mat: Finish, color: f64, x0: f64, x1: f64, y0: &dyn Fn(f64) -> f64, y1: &dyn Fn(f64) -> f64, depth: f64, n: f64, k: f64| {
let surface = S(depth);
m.patch(mat, color, &(|u: f64, v: f64| {
let x = mix(x0, x1, u);
let a = y0(x);
let b = y1(x);
surface(x, mix(a, b, v))
}), if m.detailed { n } else { js::max(2., js::ceil(n / 2.)) }, k);
};
let seoul = c.starts_with("K");
let swept = ["K2", "K3", "K4"].contains(&c);
let lower_color = if seoul { if c == "K9" { band } else { body } } else if c == "E" { band } else if c == "I" { band } else { body };
let top_color = if c == "G" { band } else if c == "I" { band } else if c == "E" { band } else { body };
let rim_color = if seoul { body } else if c == "I" || c == "T" || c == "Y" || c == "F" || c == "Z" { band } else { body };
let mask = if c == "G" { rgb(0x241d22) } else if c == "H" { rgb(0x14212d) } else { MASK_BLACK };
if c == "E" {
// Clear the coupling head and two optical wells before closing the fascia.
let cut = 0.394;
strip(PAINT, band, -cut, cut, &|_: f64| base + 0.15, &low, 0., 16., 3.);
strip(RUBBER, rgb(0x10131a), -cut, cut, &|_: f64| base - 0.01, &|_: f64| base + 0.151, -0.119, 12., 1.);
m.quad(TRIM, rgb(0x484550), S(0.)(-cut, base + 0.15), S(0.)(cut, base + 0.15), S(-0.12)(cut, base + 0.15), S(-0.12)(-cut, base + 0.15), None, None, None);
for d in SIDES {
strip(PAINT, band, d * cut, d * 0.688, &|_: f64| base, &low, 0., 8., 3.);
strip(PAINT, band, d * 1.166, d * w, &|_: f64| base, &low, 0., 10., 3.);
m.quad(TRIM, rgb(0x462534), S(0.)(cut * d, base), S(0.)(cut * d, base + 0.15), S(-0.12)(cut * d, base + 0.15), S(-0.12)(cut * d, base), None, None, None);
oedo_pocket(m, &S, d, b, &low, band, rear);
}
strip(ALLOY, rgb(0xdadbd6), -w, w, &(|x: f64| low(x) - 0.029), &low, 0.01, 54., 1.);
} else {
strip(if c == "I" { PAINT } else { skin }, lower_color, -w, w, &|_: f64| base, &low, 0., 42., 3.);
}
strip(if c == "I" || c == "E" { PAINT } else { skin }, top_color, -w, w, &top, &cap, 0., 44., 2.);
for d in SIDES {
strip(if c == "I" { PAINT } else { skin }, rim_color, d * w, d * h, &|_: f64| base, &cap, 0., 10., 8.);
let x = h * d;
m.patch(skin, body, &(|u: f64, v: f64| {
let y = mix(base, g.eave, v);
[sign * x, y, mix(face(x, y), g.front, u)]
}), 1., 6.);
if c == "G" {
for [lo, hi, col] in [[0.467, 0.52, band], [0.52, 0.555, rgb(0xfff2d5)]] {
m.patch(PAINT, col, &(|u: f64, v: f64| {
let y = b + mix(lo, hi, v);
[sign * (x + d * 0.003), y, mix(face(x, y) - 0.001, g.front, u)]
}), 1., 1.);
}
}
}
m.patch(if c == "G" || c == "E" || c == "I" { PAINT } else { skin }, top_color, &(|u: f64, v: f64| {
let x = js::sin((u - 0.5) * js::PI) * h;
let y = cap(x);
[x * sign, y, mix(face(x, y), g.front, v)]
}), 42., 2.);
m.patch(TRIM, DARK_METAL, &(|u: f64, v: f64| {
let x = mix(-h, h, u);
[x, base, mix(face(x, base), g.front, v)]
}), 30., 1.);
// Header, anti-glare pillars and metal/rubber window flange.
let [l, r] = style.seams.map(|x| x * w);
let center_header = seoul || c == "I" || c == "A" || c == "E" || c == "M";
let divider = if c == "K9" { 0.72 } else { 0.55 };
let bounds = if seoul { if swept { vec![-w, w] } else { vec![-w, divider * w, w] } } else { [&[-w, l][..], &(if r < 0.97 * w { vec![r] } else { vec![] })[..], &[w][..]].concat() };
for i in js::range(1., bounds.len() as f64) {
let left = bounds[(i - 1.) as usize];
let right = bounds[i as usize];
let a = left + (if i == 1. { 0.048 } else { 0.032 });
let v = right - (if i == bounds.len() as f64 - 1. { 0.048 } else { 0.032 });
let edge = i == 1. || i == bounds.len() as f64 - 1.;
let raised_head = |x: f64| { if i == 2. && !center_header && c != "S" { js::min(top(x) - 0.043, head(x) + 0.234) } else { head(x) } };
let y0 = |x: f64| js::min(raised_head(x) - 0.24, js::max(sill(x), low(x) + 0.028));
strip(PAINT, mask, left, right, &low, &y0, 0., 16., 2.);
strip(PAINT, mask, left, right, &raised_head, &top, 0., 16., 2.);
strip(PAINT, mask, left, a, &y0, &raised_head, 0., 3., 3.);
strip(PAINT, mask, v, right, &y0, &raised_head, 0., 3., 3.);
let seal = 0.023;
for [margin, fg] in [[0., rgb(0x707577)], [0.009, UNDERCOAT]] {
let dx = seal - margin;
strip(TRIM, fg, a + margin, v - margin, &(|x: f64| y0(x) + margin), &(|x: f64| y0(x) + seal), 0.002 + margin, 15., 1.);
strip(TRIM, fg, a + margin, v - margin, &(|x: f64| raised_head(x) - margin), &(|x: f64| raised_head(x) - seal), 0.002 + margin, 15., 1.);
for x in [a + margin, v - seal] {
strip(TRIM, fg, x, x + dx, &y0, &raised_head, 0.002 + margin, 1., 3.);
}
}
strip(PANE, rgb(0x142537), a + seal, v - seal, &(|x: f64| y0(x) + seal), &(|x: f64| raised_head(x) - seal), 0., if edge { 16. } else { 8. }, 4.);
// Short anti-glare sun visor behind the front window.
if i == 1. {
strip(RUBBER, rgb(0x122027), a + seal, v - seal, &(|x: f64| raised_head(x) - 0.074), &(|x: f64| raised_head(x) - 0.024), -0.035, 12., 1.);
}
}
let door_base = if c == "E" { b + 0.151 } else { base + 0.032 };
if !seoul {
for x in [l, r] {
if x > h * 0.96 {
continue;
}
strip(RUBBER, rgb(0x242426), x - 0.006, x + 0.006, &|_: f64| door_base, &(|x: f64| top(x) - 0.012), 0.014, 1., 6.);
strip(CHROME, rgb(0x858986), x + 0.006, x + 0.009, &|_: f64| door_base + 0.006, &(|x: f64| top(x) - 0.037), 0.0145, 1., 6.);
}
}
if c == "E" {
strip(TRIM, rgb(0x332730), l, w - 0.054, &|_: f64| door_base - 0.004, &|_: f64| door_base + 0.007, 0.012, 24., 1.);
strip(TRIM, rgb(0x342b2c), w - 0.058, w - 0.05, &|_: f64| door_base, &(|x: f64| low(x) - 0.021), 0.014, 2., 1.);
} else if !seoul {
strip(TRIM, rgb(0x393637), l, js::min(r, w - 0.012), &|_: f64| base + 0.029, &|_: f64| base + 0.041, 0.012, 10., 1.);
}
if c == "G" {
strip(PAINT, rgb(0xfff2d5), -w, w, &|_: f64| b + 0.519, &|_: f64| b + 0.555, 0.011, 42., 1.);
strip(PAINT, band, -w, w, &|_: f64| b + 0.467, &|_: f64| b + 0.519, 0.011, 42., 1.);
}
if c == "T" || c == "M" || c == "N" || c == "G" || c == "S" {
let anti = if c == "N" { b - 0.12 } else { b - 0.115 };
for j in js::range(0., if c == "N" { 2. } else { 3. }) {
let y = anti + j * 0.034;
strip(if c == "M" { PAINT } else { CHROME }, if c == "M" { rgb(0x9b1824) } else { rgb(0x9a9d99) }, -h + 0.03, h - 0.03, &|_: f64| y - 0.014, &|_: f64| y + 0.014, 0.012, 36., 1.);
strip(TRIM, rgb(0x393b3e), -h + 0.03, h - 0.03, &|_: f64| y - 0.019, &|_: f64| y - 0.013, 0.016, 36., 1.);
}
}
if seoul {
if rounded {
let skirt = |x: f64| b + 0.296 + 0.395 * js::pow(x / w, 4.);
strip(PAINT, band, -w, w, &skirt, &low, 0.018, 60., 1.);
strip(PAINT, accent, -w, w, &(|x: f64| skirt(x) - 0.071), &skirt, 0.021, 60., 1.);
if c == "Kc" || c == "Kf" || c == "Kh" {
strip(PAINT, band, -w, w, &top, &cap, 0.02, 36., 1.);
}
} else if c == "Kd" || c == "Kj" || c == "Kb" || c == "Kk" {
strip(PAINT, MASK_BLACK, -w, w, &|_: f64| b + 0.532, &low, 0.01, 36., 1.);
strip(PAINT, if c == "Kj" { rgb(0x7fbd49) } else { band }, -w, w, &|_: f64| b + 0.287, &|_: f64| b + 0.532, 0.02, 36., 1.);
strip(PAINT, accent, -w, w, &|_: f64| b + 0.22, &|_: f64| b + 0.277, 0.02, 36., 1.);
} else if c == "Ko" {
let chevron = |x: f64| b + 0.074 + 0.531 * js::abs(x / w);
strip(PAINT, band, -w, w, &chevron, &low, 0.023, 40., 1.);
strip(PAINT, accent, -w, w, &(|x: f64| chevron(x) - 0.072), &chevron, 0.025, 40., 1.);
} else if swept {
let chin = |x: f64| b + 0.06 + (if c == "K3" { 0.27 } else { 0.45 }) * clamp((js::abs(x) / w - 0.64) / 0.36, 0., 1.);
strip(PAINT, mask, -w, w, &chin, &low, 0.009, 54., 1.);
if c != "K4" {
let edge = |x: f64| chin(x) - (if c == "K3" { 0.33 } else { 0.19 });
strip(PAINT, band, -w, w, &edge, &(|x: f64| chin(x) - 0.034), 0.021, 54., 1.);
} else {
strip(PAINT, mask, -h, h, &|_: f64| b - 0.016, &|_: f64| b + 0.055, 0.026, 24., 1.);
}
} else if c == "K9" {
strip(PAINT, body, -w, w, &|_: f64| base, &|_: f64| b - 0.056, 0.02, 24., 1.);
strip(RUBBER, mask, -w * 0.82, w * 0.82, &|_: f64| b + 0.236, &|_: f64| b + 0.344, 0.02, 24., 1.);
m.round(PAINT, rgb(0xf6f5ef), &S(0.03), 0., b + 0.29, 0.31, 0.31, 0.155, 5.);
} else {
// Two curved ribbons sweep from below the coupler to the right lamp.
for off in [0., 0.128] {
let rise = |x: f64| b - 0.23 + off + 0.55 * js::sin(js::PI * 0.5 * clamp((0.27 - x) / 0.96, 0., 1.));
strip(PAINT, band, -w, 0.27, &rise, &(|x: f64| rise(x) + 0.095), 0.021, 42., 1.);
}
strip(PAINT, band, 0.43, w, &|_: f64| b + 0.31, &|_: f64| b + 0.444, 0.018, 24., 1.);
}
}
if c == "T" {
strip(PAINT, band, -w, w, &|_: f64| b - 0.019, &|_: f64| b + 0.079, 0.007, 24., 1.);
strip(PAINT, accent, -w, w, &|_: f64| b + 0.079, &|_: f64| b + 0.12, 0.007, 24., 1.);
strip(PAINT, rgb(0xffffff), -w, w, &|_: f64| b + 0.12, &|_: f64| b + 0.144, 0.007, 24., 1.);
}
if c == "H" {
strip(ALLOY, rgb(0x859199), -w, w, &|_: f64| b + 0.152, &|_: f64| b + 0.675, 0.008, 24., 1.);
strip(PAINT, accent, -w * 0.91, w * 0.91, &|_: f64| b + 0.20, &|_: f64| b + 0.219, 0.022, 24., 1.);
strip(PAINT, rgb(0xbfc9d2), -w * 0.918, w * 0.918, &|_: f64| b + 0.328, &|_: f64| b + 0.427, 0.026, 24., 1.);
}
if c == "C" {
let j = w * 0.844;
strip(PAINT, band, -j, j, &|_: f64| b + 0.031, &low, 0.008, 24., 1.);
strip(PAINT, accent, -j, j, &(|x: f64| low(x) - 0.169), &(|x: f64| low(x) - 0.054), 0.013, 24., 1.);
strip(PAINT, rgb(0x068679), -j, j, &|_: f64| b + 0.026, &|_: f64| b + 0.225, 0.013, 24., 1.);
}
if "FYZ".contains(c) {
let base_tint = if c == "Z" { b + 0.28 } else { b + 0.359 };
strip(PAINT, band, -w * 0.704, w * 0.704, &|_: f64| base_tint, &low, 0.009, 24., 1.);
strip(PAINT, accent, -w * 0.704, w * 0.704, &|_: f64| b + if c == "Z" { 0.027 } else { 0.291 }, &|_: f64| base_tint, 0.009, 24., 1.);
for d in SIDES {
strip(PAINT, band, d * w * 0.704, d * w, &|_: f64| base_tint, &low, 0.005, 24., 1.);
}
}
if c == "N" {
strip(PAINT, band, -h, h, &|_: f64| b - 0.072, &|_: f64| b + 0.056, 0.012, 24., 1.);
strip(PAINT, rgb(0xf2f1ec), -h, h, &|_: f64| b + 0.056, &|_: f64| b + 0.119, 0.012, 24., 1.);
strip(PAINT, accent, -h, h, &|_: f64| b + 0.119, &|_: f64| b + 0.194, 0.012, 24., 1.);
strip(PAINT, rgb(0x46656a), -h, h, &|_: f64| b + 0.077, &|_: f64| b + 0.093, 0.016, 24., 1.);
}
if c == "S" {
strip(PAINT, band, -w, w, &|_: f64| b + 0.241, &|_: f64| b + 0.614, 0.009, 24., 1.);
strip(PAINT, accent, -w, w, &|_: f64| b + 0.614, &|_: f64| b + 0.728, 0.009, 24., 1.);
strip(PAINT, rgb(0xf8f7ed), -w, w, &|_: f64| b + 0.159, &|_: f64| b + 0.241, 0.009, 24., 1.);
}
if c == "A" {
for d in SIDES {
m.patch(PAINT, band, &(|u: f64, v: f64| {
let y = mix(base, top(w), v);
let x = d * w * (0.756 + 0.217 * v + 0.043 * u);
S(0.014)(x, y)
}), 1., 16.);
m.patch(PAINT, body, &(|u: f64, v: f64| {
let y = mix(base, top(w), v);
let x = d * w * mix(0.799 + 0.217 * v, 1.019, u);
S(0.015)(x, y)
}), 6., 8.);
}
}
// LED signs are mounted on the curved header. Subdivide to avoid a flat
// panel floating above or slicing through the ends of a bowed front.
let sign_card = |rect: Rect, x: f64, y: f64, width: f64, height: f64, depth: f64| {
let [tx, ty, tw, th] = rect;
let edge = S(depth);
let n = 8.;
for i in js::range(0., n) {
let x0 = x + width / 2. - sign * width * i / n - (if sign < 0. { width } else { 0. });
let x1 = x0 - sign * width / n;
let finish = if rect == PLACARD.number { GLYPH } else if rect == PLACARD.emblem { GLASS_NOTE } else { INK };
m.card(finish, [tx + tw * i / n, ty, tw / n, th], edge(x0, y + height / 2.), edge(x1, y + height / 2.), edge(x1, y - height / 2.), edge(x0, y - height / 2.));
}
};
let display_y = head(0.) + (if c == "G" { 0.122 } else { 0.138 });
let split = seoul || ["I", "M", "A", "E"].contains(&c);
let dx = if split { -0.208 } else { -0.55 * w };
let dw = if split { 1.082 } else { 0.848 * w };
sign_card(PLACARD.destination, dx, display_y, dw, if c == "G" { 0.209 } else { 0.239 }, 0.031);
let sx = if split { 0.517 } else { 0.704 * w };
sign_card(PLACARD.service, sx, display_y, if split { 0.317 } else { 0.354 }, if c == "G" { 0.173 } else { 0.196 }, 0.031);
if seoul {
sign_card(PLACARD.number, 0., b + (if swept { 0.342 } else { 0.504 }), 0.517, 0.135, 0.031);
} else if c == "G" {
sign_card(PLACARD.number, (l + r) / 2., b + 0.177, 0.388, 0.127, 0.031);
} else if c == "M" {
sign_card(PLACARD.number, (l + r) / 2., b + 0.858, 0.391, 0.127, 0.031);
} else if c == "E" {
sign_card(PLACARD.number, -0.285, b + 0.829, 0.455, 0.122, 0.031);
} else if c == "I" || c == "A" {
sign_card(PLACARD.number, -0.83, b + 1.769, 0.434, 0.103, 0.031);
} else if c == "S" {
sign_card(PLACARD.number, 0.912, b + 0.677, 0.382, 0.101, 0.031);
} else if c == "N" {
sign_card(PLACARD.number, (l + r) / 2., display_y, 0.486, 0.161, 0.031);
} else {
sign_card(PLACARD.number, (l + r) / 2., b + (if c == "C" { 0.327 } else if c == "T" { 0.355 } else { 0.539 }), 0.422, 0.12, 0.031);
}
if c == "A" || c == "I" {
sign_card(PLACARD.emblem, -0.552, b + 1.768, 0.104, 0.104, 0.031);
}
if c == "E" {
sign_card(PLACARD.emblem, 0.737, b + 0.414, 0.14, 0.14, 0.031);
}
if c == "S" {
sign_card(PLACARD.emblem, 0.937, b + 0.418, 0.18, 0.18, 0.031);
}
// Paired linkage and swept-rubber windscreen blades.
let wipe = |x: f64, y: f64, dx: f64, len: f64| {
let p = S(0.044);
let x0 = x + 0.042;
let y0 = y + 0.054;
let mx = x + dx * 0.81;
let my = y + len * 0.52;
m.rod(TRIM, DARK_METAL, S(0.016)(x, y), p(x, y), 0.031, 9., 0.031, true);
m.tube(TRIM, rgb(0x191f23), &[p(x, y), p(x0, y0), p(mx, my)], 0.012, 6., false);
m.tube(TRIM, rgb(0x454c4e), &[p(x + 0.052, y), p(x0 + 0.044, y0), p(mx + 0.016, my)], 0.0068, 6., false);
m.tube(RUBBER, rgb(0x12171a), &[p(mx - 0.069, my - len * 0.375), p(mx, my), p(mx + 0.13, my + len * 0.455)], 0.013, 6., false);
m.rod(TRIM, rgb(0x6d7171), p(mx - 0.033, my - 0.093), p(mx + 0.018, my + 0.073), 0.008, 6., 0.008, true);
if m.detailed {
let q = S(0.054);
m.rod(CHROME, BRIGHT_METAL, p(x, y), q(x, y), 0.017, 8., 0.017, true);
m.rod(TRIM, rgb(0x20252a), S(0.047)(mx, my), S(0.065)(mx, my), 0.014, 8., 0.014, true);
m.tube(TRIM, rgb(0x48494c), &[q(mx - 0.062, my - len * 0.375), q(mx - 0.024, my - 0.084), q(mx, my), q(mx + 0.13, my + len * 0.455)], 0.0055, 5., false);
m.rod(TRIM, rgb(0x172023), q(mx - 0.039, my - 0.164), q(mx + 0.079, my + 0.197), 0.007, 6., 0.007, true);
}
};
wipe(-0.671, sill(-0.671) - 0.057, 0.291, 0.759);
if seoul || ["H", "I", "A", "S"].contains(&c) {
wipe(0.574, sill(0.574) - 0.051, -0.179, 0.611);
}
// Polished lens cups and individual emitters, modeled separately per series.
let beam = if rear { rgb(0xf61b16) } else if c == "S" { rgb(0xffe3a9) } else { rgb(0xf2faff) };
let round_lamp = |x: f64, y: f64, r: f64, on: bool, depth: f64| {
let p = |d: f64| S(d)(x, y);
let n = if m.detailed { 20. } else { 12. };
m.rod(RUBBER, rgb(0x121a20), p(depth - 0.045), p(depth - 0.02), r * 1.24, n, r * 1.24, true);
m.rod(CHROME, rgb(0xd8d7cf), p(depth - 0.023), p(depth - 0.005), r * 1.06, n, r, true);
m.rod(TRIM, rgb(0x444c4f), p(depth - 0.006), p(depth + 0.001), r * 0.89, n, r * 0.89, true);
m.rod(if on { LED } else { GEL }, if on { beam } else { rgb(0x7e191a) }, p(depth + 0.002), p(depth + 0.011), r * 0.761, n, r * 0.683, true);
if on && m.detailed {
for i in js::range_to(-1., 1.) {
m.rod(LIGHT, beam, S(depth + 0.013)(x - r * 0.477, y + i * r * 0.28), S(depth + 0.013)(x + r * 0.477, y + i * r * 0.28), 0.004, 5., 0.004, true);
}
}
};
for d in SIDES {
let x = d * h;
if seoul {
let y = b + (if swept { 0.326 } else { 0.355 });
let cx = x * (if rounded { 0.54 } else if swept { 0.54 } else { 0.691 });
if c == "K9" || c == "K4" || matches!(c.as_bytes(), [b'K', b'b' | b'e' | b'f' | b'i' | b'k' | b'n' | b'o']) {
m.round(RUBBER, MASK_BLACK, &S(0.048), cx, y, 0.517, 0.138, 0.033, 5.);
for off in [-0.029, 0.029] {
m.round(LED, beam, &S(0.056), cx, y + off, 0.412, 0.024, 0.01, 5.);
}
} else {
m.round(CHROME, rgb(0xcccccc), &S(0.026), cx, y, 0.523, 0.257, 0.034, 5.);
m.round(RUBBER, MASK_BLACK, &S(0.038), cx, y, 0.488, 0.207, 0.031, 5.);
if swept {
for j in js::range_to(-2., 2.) {
round_lamp(cx + j * 0.072, y, 0.031, true, 0.066);
}
} else {
round_lamp(cx - 0.096, y, 0.074, true, 0.066);
round_lamp(cx + 0.096, y, 0.074, true, 0.066);
}
}
} else if c == "G" {
m.round(RUBBER, rgb(0x24252a), &S(0.026), 0.083 * d, g.eave + 0.138, 0.202, 0.208, 0.084, 5.);
if !rear {
round_lamp(0.084 * d, g.eave + 0.138, 0.071, true, 0.085);
}
round_lamp(0.789 * x, b + 0.175, 0.051, rear, 0.073);
} else if c == "M" {
m.round(CHROME, rgb(0xe0e1dc), &S(0.034), x * 0.713, b + 0.417, 0.313, 0.24, 0.116, 5.);
m.round(RUBBER, rgb(0x1a171c), &S(0.043), x * 0.713, b + 0.417, 0.285, 0.217, 0.093, 5.);
round_lamp(0.69 * x, b + 0.398, 0.071, true, 0.055);
round_lamp(0.757 * x, b + 0.449, 0.038, true, 0.055);
} else if c == "H" {
m.round(RUBBER, rgb(0x21282a), &S(0.037), x * 0.754, b + 0.445, 0.404, 0.242, 0.028, 5.);
for j in js::range(0., 5.) {
round_lamp(x * 0.754 + d * (j - 2.) * 0.048, b + 0.504, 0.022, true, 0.061);
}
m.sheet(ALLOY, rgb(0xb9c3cc), &S(0.052), x * 0.898, b + 0.31, x * 0.602, b + 0.422, None);
} else if c == "T" || c == "C" {
let y = b + (if c == "T" { 0.372 } else { 0.428 });
m.round(CHROME, rgb(0xbcbeb8), &S(0.028), x * 0.748, y, 0.376, 0.193, 0.086, 5.);
m.round(RUBBER, rgb(0x19232a), &S(0.038), x * 0.748, y, 0.352, 0.17, 0.078, 5.);
round_lamp(x * 0.687, y, if c == "T" { 0.076 } else { 0.055 }, true, 0.055);
} else if "YF".contains(c) {
let y = b + 0.485;
m.round(RUBBER, rgb(0x141f23), &S(0.037), x * 0.759, y, 0.354, 0.296, 0.142, 5.);
round_lamp(x * 0.709, y - 0.039, 0.057, true, 0.055);
round_lamp(x * 0.808, y + 0.038, 0.073, true, 0.055);
} else if c == "Z" {
m.fill(RUBBER, rgb(0x13181c), &S(0.032), &[[x * 0.599, b + 0.277], [x * 0.838, b + 0.332], [x * 0.881, b + 0.488], [x * 0.644, b + 0.425]]);
for j in js::range(0., 4.) {
round_lamp(x * (0.707 + 0.037 * j), b + 0.372 + 0.009 * j, 0.023, true, 0.064);
}
} else if c == "N" {
m.round(RUBBER, rgb(0x171e24), &S(0.028), x * 0.745, b + 0.326, 0.458, 0.191, 0.029, 5.);
round_lamp(x * 0.677, b + 0.322, 0.064, true, 0.055);
} else if c == "A" {
let trapezoid = |k: f64| vec![[x * (0.763 + k), b + 0.041 + k], [x * (0.855 - k), b + 0.075 + k], [x * (0.92 - k), b + 0.463 - k], [x * (0.843 + k), b + 0.437 - k]];
m.fill(RUBBER, rgb(0x171d20), &S(0.032), &trapezoid(0.));
m.fill(LED, beam, &S(0.041), &trapezoid(0.019));
} else if c == "I" {
m.round(RUBBER, rgb(0x060b10), &S(0.021), x * 0.77, display_y, 0.279, 0.255, 0.026, 5.);
for u in SIDES {
for v in SIDES {
round_lamp(x * 0.77 + u * 0.051, display_y + v * 0.05, 0.038, true, 0.046);
}
}
} else if c == "S" {
round_lamp(0.105 * d, display_y, 0.077, true, 0.055);
m.fill(RUBBER, rgb(0x1b2729), &S(0.031), &[[x * 0.487, b + 0.131], [x * 0.939, b + 0.131], [x * 0.939, b + 0.226], [x * 0.591, b + 0.226]]);
}
}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::photo::COATS;
    use crate::train::shell::car_space;

    /// The Gyeongui–Jungang cars and others had coats of their own that the lining did not
    /// know, and most of the cab showed the colour of the outside.
    #[test]
    fn the_whole_shell_has_a_lining_to_go_behind_it() {
        let finish = |f: Finish| {
            let m = CoachMesh::new(true, false, false);
            m.quad(f, 0xffffff as f64, [0.; 3], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.], None, None, None);
            m.take().body.vertices[0].finish
        };
        let known: Vec<_> = COATS.into_iter().chain([TRIM, CHROME, RAIL]).map(finish).collect();
        let mut bare = std::collections::BTreeSet::new();
        for code in ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Ke", "KeX", "Kf", "Kg", "Kh", "Ki", "Kl", "Km", "Ko", "Kp"] {
            let f = &get_train_spec(code, None);
            let m = CoachMesh::new(true, false, false);
            nose(&m, f, &car_space(f, true), false);
            let body = m.take().body;
            for t in body.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| &body.vertices[t[k] as usize]);
                let [u, v] = [b, c].map(|p| [0, 1, 2].map(|k| f64::from(p.position[k] - a.position[k])));
                let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let area = js::hypot(&n) / 2.;
                let coat = matches!(a.finish[3], 1 | 2) && a.color[..3].iter().any(|c| *c > 18);
                if coat && area > 0.01 && !known.contains(&a.finish) {
                    bare.insert(format!("{code} {:?}", a.finish));
                }
            }
        }
        assert!(bare.is_empty(), "{bare:?}");
    }
}
