//! src/train/photo/K2.ts
#![allow(non_snake_case)]
use crate::operators::{has_mark, Operator};
use crate::train::util::*;
use crate::js;
// Dimensions estimated by scaling the 3.12 m body width in photos and video.
// Rotem 217 at Gangbyeon (0:33–0:50), 258 at Seongsu (0:08) and Sindap (0:04).
// https://www.youtube.com/watch?v=Vn5fVbuJe6c&t=33s
// https://www.youtube.com/watch?v=N1ENLCuaky0&t=8s
// https://www.youtube.com/watch?v=aWwbpMy0TUM&t=4s
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_Line_2_train_arriving_at_Guro_Digital_Complex_(2-68).jpg
// https://commons.wikimedia.org/wiki/File:Seoul-metro-2022-20180916-102152.jpg
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_2000_(2nd-gen),_Line_2,_Gangbyeon_(20250817)_(54776424027).jpg
// https://commons.wikimedia.org/wiki/File:Seoul_Metro_2000_(2nd-gen),_Line_2,_Sindaebang_(20240406)_(54219626122).jpg
use crate::train::fleet::TrainSpec;
use crate::train::shell::{CarSpace};
use crate::train::printing::PLACARD;
use crate::train::carriage_map::ATLAS_HEIGHT;
use crate::train::geometry::*;

/// Greener than it looks in the shade of the sky. Compared on 2925 and 2970.
const MINT: f64 = rgb(0x5ad39a);
const BLACK: f64 = rgb(0x242830);
const METAL: f64 = rgb(0xc3bfba);
const SEAL: f64 = rgb(0x111216);

// Dawonsys 245, fifth batch. 2045 in the cover photo and on the test track
// (0:29), 2545 at Guro Digital Complex (0:02), tail at Yangcheon-gu Office (0:35).
// https://www.youtube.com/watch?v=3KAiH97TAZo
// https://www.youtube.com/watch?v=RmKLRV2E2ng&t=29s
// https://www.youtube.com/watch?v=alKuq-VAhQY&t=2s
// https://www.youtube.com/watch?v=JtqHlg_QkOE&t=35s
const POST: f64 = rgb(0x40464d);
const GREEN: f64 = rgb(0x0ca467);

const WAIST: f64 = 0.506;
const BAND_HEIGHT: f64 = 0.221;

// A static operator plaque fits in the service slot. The red LED combines
// the train number and destination on a single board.
const LOGO: Rect = [770. / 2048., 2. / ATLAS_HEIGHT, 252. / 2048., 124. / ATLAS_HEIGHT];

fn newer(f: &TrainSpec) -> bool {
f.count == 6.
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, cab: bool) {
let d = js::sign(x);
let side = side_at(x + d * 0.004);
let modern = newer(f);
let leaf = js::abs(x) < f.width / 2. - 0.01;
let b = f.floor;
let high = f.height - 0.505;
let first = f.doors[0] - f.door_width / 2.;
let crew = cab && !leaf && z1 < first - 0.001;
if modern && leaf {
// The stainless door leaves contrast with the white panels. Keep the
// existing .50 × .946 m glazed opening clear as the leaf slides.
let S = side_at(x + d * 0.002);
m.sheet(ALLOY, rgb(0x898783), &S, z0, b + 0.014, z1, b + 0.777, None);
m.sheet(ALLOY, rgb(0x898783), &S, z0, b + 1.723, z1, b + 1.866, None);
m.sheet(ALLOY, rgb(0x898783), &S, z0, b + 0.777, z0 + 0.062, b + 1.723, None);
m.sheet(ALLOY, rgb(0x898783), &S, z1 - 0.062, b + 0.777, z1, b + 1.723, None);
}
if !modern && crew {
return;
}
let nose = cab && !leaf && js::abs(z1 - first) < 0.001;
let band = |y: f64, h: f64, color: f64| { m.sheet(PAINT, color, &side, z0, b + y, z1, b + y + h, None); };
if modern {
band(WAIST, BAND_HEIGHT, GREEN);
} else if !nose {
band(0.45, 0.207, MINT);
band(0.704, 0.036, rgb(0x238765));
if m.detailed && !leaf {
for h in [0.405, 0.687] {
m.sheet(TRIM, rgb(0x929491), &side, z0, b + h, z1, b + h + 0.009, None);
}
}
}
if leaf || crew {
return;
}
// Only fixed bays supply the upper stripe, including the adjacent lintel.
let end = if f.doors.iter().copied().any(|z| js::abs(z - f.door_width / 2. - z1) < 0.001) { z1 + f.door_width } else { z1 };
let mut start = z0;
if !modern && nose {
// The Rotem return curves around the first passenger doorway. The shared
// body has a shorter pocket between this doorway and the crew door.
let edge = z0 - 0.074;
start = z1 + 0.13;
m.patch(PAINT, MINT, &(|u: f64, v: f64| {
let z = mix(edge, edge + 0.059, v);
let y = b + mix(0.45, 0.657, v);
let r = z1 - z;
let t = u * js::PI / 2.;
side(z1 - r * js::sin(t), y + (0.742 + b - y) * (1. - js::cos(t)))
}), 10., 1.);
m.patch(PAINT, rgb(0x238765), &(|u: f64, v: f64| {
let t = u * js::PI / 2.;
side(z1 - (0.139 - 0.035 * v) * js::sin(t), b + 0.858 - (0.154 - 0.036 * v) * js::cos(t))
}), 8., 1.);
m.patch(PAINT, MINT, &(|u: f64, v: f64| {
let dz = 0.059 * v;
side(edge + dz + (0.135 - dz) * u * u + 0.06 * v * u, mix(b + 0.742, high - 0.207, u))
}), 12., 1.);
m.patch(PAINT, MINT, &(|u: f64, v: f64| {
let t = u * js::PI / 2.;
side(start - (start - edge - 0.135 - 0.06 * v) * js::cos(t), high - 0.207 + (0.279 - 0.072 * v) * js::sin(t))
}), 8., 1.);
}
m.sheet(PAINT, if modern { GREEN } else { MINT }, &side, start, high, end, high + 0.072, None);
}

// type Edge=number|((x:number)=>number)

// type Plane=(offset:number)=>Surface

// A segmented decal follows the bow of the front across its full width.
// The driver looks toward -Z, hence the reversed X order seen from the track.
fn sign<R: Fn(f64, f64) -> V>(m: &CoachMesh, layer: &impl Fn(f64) -> R, rect: Rect, x: f64, y: f64, w: f64, h: f64, d: f64, mat: Finish) {
let front = layer(d);
let n = if m.detailed { 10. } else { 5. };
let [u, v, du, dv] = rect;
for i in js::range(0., n) {
let a = x + w * (0.5 - i / n);
let b = a - w / n;
m.card(mat, [u + du * i / n, v, du / n, dv], front(a, y + h / 2.), front(b, y + h / 2.), front(b, y - h / 2.), front(a, y - h / 2.));
}
}

fn skirt<R: Fn(f64, f64) -> V>(m: &CoachMesh, layer: &impl Fn(f64) -> R, z: f64, modern: bool) {
let face = layer(0.);
let cut = if modern { 1.018 } else { 0.585 };
// The 245 skirt wraps around the side buffers. The Rotem sets have
// separate auxiliary light pockets in the skirt.
m.housing(TRIM, rgb(0x151719), [0., 0.748, z + 0.415], [cut * 2. + 0.06, 0.506, 0.208], 0.058, 'z', 4.);
for d in SIDES {
let rows = if modern { 16. } else { 6. };
let shape = |u: f64, v: f64| {
let toe = 1. - v;
let notch = if modern { 0.154 * js::sqrt(js::max(0., 1. - js::pow((v - 0.508) / 0.231, 2.))) } else { 0. };
let edge = cut + 0.043 * js::exp(-v * 16.) - 0.067 * js::pow(v, 12.) + notch;
let x = d * mix(edge, 1.558 - 0.042 * toe, u);
let y = mix(0.452 + 0.225 * js::pow(u, 8.), 1.032, v);
let p = face(x, y);
[x, y, p[2] + 0.093 * js::pow(toe, 3.)]
};
m.patch(if modern { PAINT } else { ALLOY }, if modern { rgb(0xeeeeef) } else { METAL }, &shape, 14., rows);
let arc = |u: f64| shape(u, 0.);
let lip = js::range(0., 15.).map(|i| arc(i / 14.)).collect::<Vec<_>>();
m.loft(TRIM, rgb(0x404044), &lip, &lip.iter().copied().map(|[x, y, t]| [x, y + 0.015, t + 0.25]).collect::<Vec<_>>(), false);
let jamb = js::range(0., rows + 1.).map(|i| shape(0., i / rows)).collect::<Vec<_>>();
m.loft(TRIM, rgb(0x252528), &jamb, &jamb.iter().copied().map(|[x, y, t]| [x, y, t + 0.197]).collect::<Vec<_>>(), false);
let edge = js::range(0., 7.).map(|i| shape(1., i / 6.)).collect::<Vec<_>>();
m.loft(ALLOY, METAL, &edge, &edge.iter().copied().map(|[x, y, _]| [x, y, z + 0.79]).collect::<Vec<_>>(), false);
let rim = js::range(0., 17.).map(|i| shape(i / 16., 1.)).collect::<Vec<_>>();
m.tube(TRIM, rgb(0x423f41), &rim, 0.005, 5., false);
if modern {
m.rod(RUBBER, SEAL, [d * 1.023, 0.743, z + 0.32], [d * 1.023, 0.743, z + 0.118], 0.123, 14., 0.123, true);
m.rod(TRIM, rgb(0x333539), [d * 1.023, 0.743, z + 0.12], [d * 1.023, 0.743, z + 0.109], 0.081, 14., 0.081, true);
} else {
let pocket = |depth: f64| move |u: f64, v: f64| {
let [x, y, k] = layer(depth)(d * 0.934 + u, 0.837 + v);
[x, y, k + 0.093 * js::pow((1.032 - y) / 0.58, 3.)]
};
m.round(RUBBER, SEAL, &pocket(0.01), 0., 0.039, 0.183, 0.244, 0.082, 5.);
let p = |depth: f64| pocket(depth)(0., 0.);
m.rod(TRIM, rgb(0x4f4c49), p(0.009), p(0.026), 0.056, 12., 0.051, true);
m.rod(GEL, rgb(0x918772), p(0.026), p(0.033), 0.038, 10., 0.038, true);
}
let stop = d * (if modern { 0.817 } else { 0.703 });
m.housing(RUBBER, SEAL, [stop, 0.893, z + 0.12], [0.225, 0.186, 0.17], 0.025, 'z', 4.);
for i in js::range(0., 4.) {
m.box_(TRIM, rgb(0x555658), [stop, 0.828 + i * 0.044, z + 0.033], [0.214, 0.015, 0.023]);
}
if !m.detailed {
continue;
}
m.housing(TRIM, rgb(0x464545), [d * 0.468, 0.767, z + 0.258], [0.124, 0.229, 0.119], 0.033, 'z', 4.);
m.housing(RUBBER, SEAL, [d * 0.468, 0.767, z + 0.197], [0.079, 0.157, 0.033], 0.025, 'z', 4.);
m.tube(RUBBER, rgb(0x252326), &[[d * 0.15, 0.786, z + 0.045], [d * 0.298, 0.64, z + 0.102], [d * 0.451, 0.577, z + 0.19], [d * 0.49, 0.681, z + 0.31]], 0.02, 6., false);
}
m.housing(TRIM, rgb(0x28292a), [0., 0.796, z + 0.058], [0.431, 0.332, 0.476], 0.037, 'z', 4.);
m.housing(TRIM, rgb(0x858586), [0., 0.543, z - 0.059], [0.338, 0.152, 0.201], 0.023, 'z', 4.);
for d in SIDES {
m.fill(PAINT, rgb(0xe8b833), &(|x: f64, y: f64| [d * 0.079 + x, 0.536 + y, z - 0.161]), &[[0., 0.024], [-0.02, -0.018], [0.02, -0.018]]);
}
if modern {
m.box_(ALLOY, rgb(0x8d8f90), [0., 0.828, z - 0.18], [0.31, 0.241, 0.092]);
m.rod(TRIM, rgb(0x424248), [0.046, 0.829, z - 0.211], [-0.075, 0.789, z - 0.357], 0.068, 9., 0.051, true);
m.housing(RUBBER, SEAL, [0.087, 0.844, z - 0.241], [0.105, 0.171, 0.036], 0.018, 'z', 4.);
return;
}
// A fitted, folded canvas cover is visible in the Gangbyeon photograph.
let fold = [[0.22, 0.963, z - 0.151], [0.115, 0.951, z - 0.218], [-0.178, 0.962, z - 0.18], [-0.23, 0.74, z - 0.19], [-0.186, 0.659, z - 0.187], [0.03, 0.621, z - 0.225], [0.211, 0.657, z - 0.202], [0.216, 0.784, z - 0.174]];
m.loft(RUBBER, rgb(0x222224), &fold, &fold.iter().copied().map(|[x, y, _]| [x, y, z + 0.127]).collect::<Vec<_>>(), true);
let knot = [-0.025, 0.787, z - 0.239];
for i in js::range(0., fold.len() as f64) {
m.tri(RUBBER, vec![rgb(0x303034), rgb(0x202022), rgb(0x28292b)][(i % 3.) as usize], fold[i as usize], fold[((i + 1.) % fold.len() as f64) as usize], knot);
}
}

// On the fifth batch the white clusters are outboard and the red ones
// inboard, reversed relative to the older Rotem sets.
fn lamps<R: Fn(f64, f64) -> V>(m: &CoachMesh, layer: &impl Fn(f64) -> R, rear: bool, modern: bool) {
for d in SIDES {
let plane = |depth: f64| move |u: f64, v: f64| layer(depth)(d * ((if modern { 0.667 } else { 0.94 }) + u + v * (if modern { 0.578 } else { 0.225 })), (if modern { 1.728 } else { 1.514 }) + v);
let width = if modern { 0.648 } else { 0.463 };
let height = if modern { 0.284 } else { 0.212 };
m.round(TRIM, rgb(0x3e4241), &plane(0.017), 0., 0., width + 0.025, height + 0.026, 0.019, 5.);
m.round(RUBBER, rgb(0x070809), &plane(0.022), 0., 0., width, height, 0.015, 5.);
let main = if modern { 0.151 } else { -0.104 };
let marker = if modern { -0.151 } else { 0.114 };
let lens = if modern { 0.267 } else { 0.19 };
for x in [main, marker] {
m.round(TRIM, rgb(0x515458), &plane(0.029), x, 0., lens, height - 0.058, 0.009, 5.);
m.round(GEL, if x == main { rgb(0x545c5f) } else if modern { rgb(0x494241) } else { rgb(0x3b1a1c) }, &plane(0.034), x, 0., lens - 0.017, height - 0.075, 0.009, 5.);
}
let cols = if m.detailed { 5. } else { 3. };
let rows = if m.detailed { 3. } else { 2. };
let center = if rear { marker } else { main };
for i in js::range(0., cols) {
for j in js::range(0., rows) {
let x = center + (i / (cols - 1.) - 0.5) * (if modern { 0.189 } else { 0.133 });
let y = (j / (rows - 1.) - 0.5) * (if modern { 0.119 } else { 0.078 });
let p = |depth: f64| plane(depth)(x, y);
let size = if m.detailed { if modern { 0.015 } else { 0.012 } } else { 0.021 };
if modern && m.detailed {
m.round(GEL, rgb(0x989896), &plane(0.038), x - 2. * center, y, 0.024, 0.018, 0.005, 1.);
}
if m.detailed {
m.rod(CHROME, rgb(0xc5bfb3), p(0.032), p(0.039), 0.016, 7., 0.016, true);
}
m.rod(LED, if rear { rgb(0xfc1e0d) } else { rgb(0xfff6dc) }, p(0.038), p(0.042), size, 7., size, true);
}
}
if m.detailed {
m.rod(LIGHT, if rear { rgb(0xc32514) } else { rgb(0xfffaee) }, plane(0.042)(center - 0.067, 0.), plane(0.042)(center + 0.067, 0.), 0.0034, 6., 0.0034, true);
}
}
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
let modern = newer(f);
let h = g.half;
let z = -f.length / 2.;
let base = 1.032;
let glass_lo = if modern { 1.973 } else { 1.967 };
let glass_hi = if modern { 3.041 } else { 3.006 };
let layer = |depth: f64| move |x: f64, y: f64| {
let u = js::abs(x) / h;
let r = clamp((u - 0.78) / 0.22, 0., 1.);
let bow = 0.105 * u * u + 0.151 * (1. - js::sqrt(1. - r * r));
let lean = (if modern { 0.168 } else { 0.28 }) * js::pow((y - base) / 2.73, 2.) * (1. - 0.62 * r * r);
[x, y, z + 0.094 + bow + lean - depth]
};
let front = layer(0.);
let skin = if modern { PAINT } else { ALLOY };
let colour = if modern { f.body } else { METAL };
let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
let patch = |mat: Finish, color: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, d: f64, n: f64, k: f64| {
let S = layer(d);
m.patch(mat, color, &(|u: f64, v: f64| {
let x = mix(a, b, u);
S(x, mix(lo(x), hi(x), v))
}), if m.detailed { n } else { js::max(2., f64::from(js::to_int32(n) >> js::to_int32(1.))) }, k);
};
let outer = if modern { 1.319 } else { 1.395 };
let w = if modern { 1.276 } else { 1.249 };
let lower_corner = 1.161;
let bevel = |x: f64| 1.534 + js::max(0., js::abs(x) - 0.894) * (glass_lo - 1.534) / (lower_corner - 0.894);
let sill = |x: f64| { if modern { js::max(glass_lo, bevel(x)) } else { glass_lo } };
for d in SIDES {
patch(skin, colour, d * outer, d * h, &|_: f64| base, &cap, 0., 10., 8.);
m.patch(skin, colour, &(|u: f64, v: f64| {
let y = mix(base, g.eave, v);
[d * h, y, mix(front(d * h, y)[2], g.front, u)]
}), 1., 6.);
}
m.patch(skin, colour, &(|u: f64, v: f64| {
let x = h * js::sin(js::PI * (u - 0.5));
let y = cap(x);
[x, y, mix(front(x, y)[2], g.front, v)]
}), 48., 1.);
let S = layer(0.012);
let head = |x: f64| cap(x) - (if modern { 0.296 } else { 0.175 }) - 0.082 * js::pow(x / w, 8.);
let arc = |x: f64, end: f64, r: f64| r - js::sqrt(js::max(0., r * r - js::pow(js::max(0., js::abs(x) - end + r), 2.)));
let marked = has_mark(Operator::City);
if !modern {
let lo = |x: f64| 1.124 + arc(x, outer, 0.289);
let dark_lo = |x: f64| 1.318 + arc(x, w, 0.123);
patch(skin, colour, -outer, outer, &|_: f64| base, &lo, 0., 64., 3.);
patch(PAINT, MINT, -outer, outer, &lo, &|_: f64| glass_lo, 0., 64., 3.);
patch(PAINT, MINT, -outer, outer, &|_: f64| glass_hi, &cap, 0., 64., 3.);
for d in SIDES {
patch(PAINT, MINT, w * d, outer * d, &|_: f64| glass_lo, &|_: f64| glass_hi, 0., 6., 3.);
}
patch(PAINT, BLACK, -w, w, &dark_lo, &|_: f64| glass_lo, 0.007, 62., 3.);
patch(PAINT, BLACK, -w, w, &|_: f64| glass_hi, &head, 0.007, 62., 3.);
// Off-centre emergency door on the left when viewed from track level.
for x in [1.249, 0.661] {
patch(RUBBER, SEAL, x - 0.005, x + 0.005, &|_: f64| 1.194, &|_: f64| glass_hi, 0.016, 1., 7.);
}
patch(RUBBER, SEAL, 0.661, 1.249, &|_: f64| 1.187, &|_: f64| 1.201, 0.016, 12., 3.);
m.tube(RUBBER, SEAL, &[S(0.661, glass_hi), S(0.676, glass_hi + 0.079), S(0.797, head(0.797))], 0.008, 6., false);
if marked {
m.round(GEL, rgb(0x2556b7), &layer(0.016), 0., 1.71, 0.238, 0.216, 0.108, 5.);
}
sign(m, &layer, LOGO, 0., 1.595, 1.065, 0.484, 0.019, GLYPH);
} else {
// 2045 has a broad grey lamp panel below the one-piece windscreen.
// The green stripe dips around it and joins the waist stripe at the cab.
patch(PAINT, colour, -outer, outer, &|_: f64| base, &sill, 0., 80., 3.);
patch(PAINT, POST, -outer, outer, &|_: f64| glass_hi, &cap, 0., 44., 3.);
for d in SIDES {
patch(PAINT, POST, w * d, outer * d, &sill, &|_: f64| glass_hi, 0., 4., 3.);
}
let dip = |x: f64| {
let u = clamp((js::abs(x) - 0.962) / 0.551, 0., 1.);
mix(1.116, f.floor + WAIST, u * u * (3. - 2. * u))
};
patch(PAINT, POST, -lower_corner, lower_corner, &bevel, &|_: f64| glass_lo, 0.006, 60., 3.);
patch(PAINT, BLACK, -w, w, &|_: f64| glass_hi, &head, 0.007, 48., 3.);
patch(PAINT, GREEN, -h, h, &dip, &(|x: f64| dip(x) + BAND_HEIGHT), 0.011, 80., 3.);
for d in SIDES {
let y = f.floor + WAIST;
m.patch(PAINT, GREEN, &(|u: f64, v: f64| {
let p = layer(0.011)(d * h, y + v * BAND_HEIGHT);
[d * (h + u * 0.004), p[1], mix(p[2], g.front, u)]
}), 1., 2.);
}
if marked {
m.round(CHROME, rgb(0xc3c6ca), &layer(0.015), 0., 1.695, 0.276, 0.276, 0.138, 8.);
m.round(GEL, rgb(0x244eaa), &layer(0.016), 0., 1.695, 0.257, 0.257, 0.128, 8.);
sign(m, &layer, [LOGO[0] + LOGO[2] * 0.354, LOGO[1], LOGO[2] * 0.292, LOGO[3] * 0.55], 0., 1.695, 0.307, 0.29, 0.019, GLYPH);
}
}
// Genuine openings with a recessed glass shader, never an opaque texture
// behind the driving position. The wide pane is on the driver's side.
let sections = if modern { vec![-w, w] } else { vec![-w, 0.661, w] };
for i in js::range(1., sections.len() as f64) {
let a = sections[(i - 1.) as usize];
let b = sections[i as usize];
let l = a + 0.057;
let r = b - 0.053;
let low = |x: f64| glass_lo + 0.084 + (if modern { 0.173 * clamp((js::abs(x) - 1.071) / 0.145, 0., 1.) } else { arc(x - l - (r - l) * 0.5, (r - l) * 0.5, 0.059) });
patch(TRIM, BLACK, a, l, &sill, &|_: f64| glass_hi, 0.008, 2., 3.);
patch(TRIM, BLACK, r, b, &sill, &|_: f64| glass_hi, 0.008, 2., 3.);
patch(TRIM, BLACK, l, r, &sill, &low, 0.008, 64., 3.);
patch(TRIM, BLACK, l, r, &|_: f64| glass_hi - 0.047, &|_: f64| glass_hi, 0.008, 32., 3.);
patch(PANE, rgb(0x1f3440), l, r, &low, &|_: f64| glass_hi - 0.047, 0.006, 24., 4.);
patch(RUBBER, SEAL, l, r, &|_: f64| glass_hi - 0.063, &|_: f64| glass_hi - 0.047, 0.013, 18., 3.);
}
if m.detailed {
// A separate inner liner closes the seam to the roof and the backs of
// the outer mint mask and destination box cannot show through in cab.
let inside = layer(-0.054);
patch(LINING, rgb(0xb5b6b1), -h, h, &|_: f64| glass_hi, &cap, -0.056, 32., 4.);
patch(DESK, rgb(0x393b3e), -h, h, &|_: f64| glass_lo - 0.27, &|_: f64| glass_lo, -0.054, 32., 3.);
for d in SIDES {
patch(LINING, rgb(0xc9c8bb), d * w, d * h, &|_: f64| glass_lo, &|_: f64| glass_hi, -0.056, 12., 3.);
m.loft(RUBBER, SEAL, &[front(d * w, glass_lo), front(d * w, glass_hi)], &[inside(d * w, glass_lo), inside(d * w, glass_hi)], false);
m.rod(TRIM, SEAL, inside(d * w, glass_lo), inside(d * w, glass_hi), 0.017, 10., 0.017, true);
}
patch(RUBBER, SEAL, -w, w, &|_: f64| glass_hi - 0.044, &|_: f64| glass_hi + 0.032, -0.061, 32., 3.);
patch(DESK, rgb(0x40454a), -w, w, &|_: f64| glass_hi + 0.032, &|_: f64| glass_hi + 0.115, -0.065, 32., 3.);
for u in [-1.16, -0.55, 0.55, 1.16] {
m.rod(CHROME, METAL, inside(u, glass_hi + 0.07), layer(-0.077)(u, glass_hi + 0.07), 0.008, 8., 0.008, true);
}
}
let display_y = if modern { 3.221 } else { 3.229 };
m.patch(TRIM, rgb(0x373b42), &(|u: f64, v: f64| S((2. * u - 1.) * mix(0.765, 0.674, v), display_y + 0.316 * (v - 0.5))), 10., 2.);
sign(m, &layer, PLACARD.destination, 0., display_y, 1.363, 0.263, 0.022, INK);
sign(m, &layer, if rear { PLACARD.tail_number } else { PLACARD.number }, 0., if modern { 1.116 + BAND_HEIGHT / 2. } else { 1.224 }, if modern { 0.536 } else { 0.49 }, if modern { 0.174 } else { 0.145 }, 0.019, GLYPH);
// A single wiper parks diagonally from its spindle under the main pane.
let spindle = if modern { 0.034 } else { -0.182 };
let y = glass_lo - 0.112;
m.rod(CHROME, rgb(0xaaa8a1), S(spindle, y), layer(0.045)(spindle, y), 0.026, 10., 0.026, true);
let point = layer(0.053);
m.wiper(point(spindle, y), [point(-0.42, glass_lo + 0.063), point(-0.964, glass_lo + 0.428)], || {
m.tube(TRIM, SEAL, &[point(spindle, y), point(-0.34, y + 0.079), point(-0.69, glass_lo + 0.225)], 0.013, 7., false);
m.tube(RUBBER, rgb(0x141418), &[point(-0.42, glass_lo + 0.063), point(-0.69, glass_lo + 0.225), point(-0.964, glass_lo + 0.428)], 0.009, 7., false);
m.rod(CHROME, rgb(0xbebfb9), S(0.009, y), point(0.009, y), 0.012, 7., 0.012, true);
});
lamps(m, &layer, rear, modern);
skirt(m, &layer, z, modern);
seongsu_carrier(m, f, z);
}

// 2358 at Yongdap and 2058 at Sindap. The two bent arms reach almost
// across the opening. Width scaled to the skirt, depth estimated to sit
// behind the jumpers. Keep the head and its removable cover unchanged.
// https://2427junction.com/61a-2s01kr.jpg
// https://2427junction.com/61a-2s02kr.jpg
fn seongsu_carrier(m: &CoachMesh, f: &TrainSpec, z: f64) {
    if f.code != "K2" || f.count != 4. || !matches!(f.number.as_str(), "2058" | "2358") {
        return;
    }
    for s in SIDES {
        // skirt() already includes the mounting eyes on the detailed car.
        if !m.detailed {
            m.box_(TRIM, rgb(0x464545), [s * 0.468, 0.767, z + 0.258], [0.124, 0.229, 0.119]);
        }
        let section = |x: f64, y: f64| [[-s, -1.], [s, -1.], [s, 1.], [-s, 1.]].map(|[h, d]| [s * x, y + h * 0.024, z + 0.175 + d * 0.039]);
        let arm = [section(0.184, 0.735), section(0.263, 0.735), section(0.397, 0.662), section(0.513, 0.662)];
        let steel = rgb(0x858586);
        for pair in arm.windows(2) {
            m.loft(TRIM, steel, &pair[0], &pair[1], true);
        }
        // Inner end is seated inside the head. Only the outer end is exposed.
        let [a, b, c, d] = arm[3];
        m.quad(TRIM, steel, a, b, c, d, None, None, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::{get_train_spec, rear_number};

    #[test]
    fn only_the_two_seongsu_cabs_get_carriers() {
        let mut f = get_train_spec("K2S", None);
        let z = -f.length / 2.;
        assert_eq!(f.number, "2058");
        let tail = rear_number(&f);
        assert_eq!(tail, "2358");
        for rear in [false, true] {
            if rear {
                f.number.clone_from(&tail);
            }
            for (detail, far) in [(true, false), (false, false), (false, true)] {
                let m = CoachMesh::new(detail, far, rear);
                seongsu_carrier(&m, &f, z);
                let body = m.take().body;
                assert_eq!(body.indices.len() / 3, if detail { 52 } else { 76 });
                let has = |x: f64, y: f64, depth: f64| {
                    body.vertices.iter().any(|v| {
                        let [a, b, c] = v.position.map(f64::from);
                        (a - x).abs() < 1e-5 && (b - y).abs() < 1e-5 && (c - z - depth).abs() < 1e-5
                    })
                };
                for s in SIDES {
                    assert!(has(s * 0.184, 0.711, 0.136));
                    assert!(has(s * 0.263, 0.759, 0.214));
                    assert!(has(s * 0.397, 0.638, 0.136));
                    assert!(has(s * 0.513, 0.686, 0.214));
                    assert_eq!(has(s * 0.530, 0.8815, 0.3175), !detail);
                }
            }
        }
        let m = CoachMesh::new(true, false, false);
        for code in ["K2", "K2D"] {
            seongsu_carrier(&m, &get_train_spec(code, None), z);
        }
        for count in [10., 6.] {
            f.count = count;
            seongsu_carrier(&m, &f, z);
        }
        f.count = 4.;
        f.number = "2059".into();
        seongsu_carrier(&m, &f, z);
        assert!(m.take().body.indices.is_empty());
    }
}
