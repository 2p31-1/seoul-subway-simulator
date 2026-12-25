//! src/train/shell.ts
#![allow(non_snake_case)]
use crate::train::util::*;
use crate::js;
use crate::train::photo::{has_photo_model, kl, km, photo_stripe};
use crate::train::doorway;
use crate::train::partition::panels_start;
use crate::train::crew_window::{CrewLimits, CrewWindow, crew_limits, crew_window};
use crate::train::woojin::{woojin_side};
use crate::train::arex::{airport_side, airport_stripe};
use crate::train::automated::{automated_bay, open_end, SILLIM_BLUE, sillim_door};
use crate::train::fleet::{TrainSpec};
use crate::train::geometry::*;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::lcd::gangway_led as has_gangway_led;
use crate::train::saloon_profile::{Trim, door_monitor, light_rail_profile, saloon_profile};
use crate::train::light_rail_interior::{light_rail_door, light_rail_ends};
use crate::train::gtx_interior::{gtx_display, gtx_vestibule};

pub struct CarSpace {
pub front: f64,
pub back: f64,
pub cab_back: f64,
pub eave: f64,
pub ceiling: f64,
pub door_height: f64,
pub half: f64,
/// Where the body has its full section, behind a nose that turns into the sides.
pub shoulder: f64,
}

pub fn car_space(f: &TrainSpec, cab: bool) -> CarSpace {
let limits = crew_limits(f);
let front = if cab { limits.front } else { -f.length / 2. + 0.216 };
let back = if f.code == "Kk" { -front } else { f.length / 2. - 0.216 };
let cab_back = if cab && !open_end(&*f.code) { limits.cab_back } else { front + 0.05 };
let eave = f.height - (if f.code == "E" { 0.218 } else { 0.251 });
let ceiling = js::min(f.height - 0.097, f.floor + 2.265);
let door_height = if f.code == "E" { 1.85 } else if f.code == "G" { 1.84 } else { 1.87 };
// The moulded nose of Line 4 ends at the front jamb of the crew door.
// That of the U Line rakes back as far as the first window.
let shoulder = match &*f.code {
"K4" if cab => cab_back - 0.794,
"Kj" if cab => front + 0.425,
_ => front,
};
CarSpace { front, back, cab_back, eave, ceiling, door_height, half: f.width / 2., shoulder }
}

pub fn painted(f: &TrainSpec) -> Finish {
if open_end(&*f.code) || "GMA".contains(&*f.code) || (f.code == "K2" && f.count == 6.) || matches!(f.code.as_bytes(), [b'K', b'3' | b'4' | b'5' | b'l' | b'm' | b'p']) || f.code == "KeX" || f.number == "312025" { PAINT } else { ALLOY }
}

fn bay_width(code: &str) -> Option<f64> {
Some(match code {
"K1" => 1.734,
"K3" => 1.84,
"K5" => 1.993,
"K9" => 2.,
"Kc" => 1.734,
"Kd" => 1.734,
_ => return None,
})
}

fn steel_doors(code: &str) -> Option<f64> {
Some(match code {
"K1" => rgb(0xc8cfd4),
"K3" => rgb(0xbab9b3),
"K4" => rgb(0x969c9e),
"K5" => rgb(0x969c9e),
"Kc" | "Kd" | "Kh" | "Kg" => rgb(0xb0b6b9),
_ => return None,
})
}

const EXPRESS_ORANGE: f64 = rgb(0xff8d0c);

const BLACK_FRAME: f64 = rgb(0x17232e);

const GASKET: f64 = rgb(0x182027);

const CREAM: f64 = rgb(0xe6e5df);

fn band_profile(f: &TrainSpec) -> Vec<V> {
let a = f.band;
let b = f.accent;
match &*f.code {
"G" => {
return vec![[0.473, 0.537, a], [0.529, 0.568, b], [0.565, 0.581, rgb(0x5c2221)]];
}
"M" => {
return vec![];
}
"H" => {
return vec![[0.56, 0.65, rgb(0xf0f5f6)], [0.65, 0.70, b], [0.70, 0.746, a]];
}
"T" => {
return vec![[0.37, 0.474, b], [0.474, 0.605, a], [0.605, 0.628, rgb(0xe6f0f1)]];
}
"C" => {
return vec![[0.385, 0.523, a], [0.523, 0.595, b], [0.595, 0.632, a]];
}
"Y" | "F" => {
return vec![[0.406, 0.479, b], [0.479, 0.612, a]];
}
"Z" => {
return vec![[0.38, 0.521, b], [0.521, 0.622, a]];
}
"S" => {
return vec![[0.29, 0.385, b], [0.385, 0.654, a], [0.654, 0.714, b]];
}
"N" => {
return vec![[0.286, 0.371, a], [0.371, 0.407, rgb(0xffffff)], [0.407, 0.434, rgb(0x737578)], [0.434, 0.473, rgb(0xefefeb)], [0.473, 0.561, b]];
}
"Kj" => {
return vec![[0.35, 0.422, rgb(0x17489f)], [0.503, 0.571, rgb(0x6cb449)]];
}
"Kn" => {
return vec![];
}
"Kk" => {
return vec![[0.29, 0.345, rgb(0x7cc832)], [0.371, 0.59, rgb(0x479b28)]];
}
"K1" => {
return vec![];
}
"K2" | "K4" => {
return vec![[0.281, 0.573, a], [0.598, 0.653, b]];
}
"K5" => {
return vec![];
}
"K3" | "K8" => {
return vec![[0.355, 0.611, a], [0.283, 0.314, b]];
}
"K6" | "K7" => {
return vec![[0.394, 0.632, a], [0.31, 0.364, b]];
}
"K9" => {
return vec![[0.253, 0.491, a], [0.491, 0.661, b]];
}
_ => {
return if f.code.starts_with("K") { vec![[0.32, 0.57, a], [0.59, 0.66, b]] } else { vec![] };
}
}
}

fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, cab: bool) {
if photo_stripe(m, f, x, z0, z1, cab) {
return;
}
let floor = f.floor;
let code = &*f.code;
let S = side_at(x + js::sign(x) * (if open_end(code) { 0.006 } else { 0.003 }));
for [lo, hi, c] in band_profile(f).into_iter() {
if code == "N" {
let wave = |z: f64| -0.095 * js::cos(js::PI * 4. * z / f.length);
let n = js::max(1., js::ceil((z1 - z0) / 0.28));
for j in js::range(0., n) {
let a = mix(z0, z1, j / n);
let b = mix(z0, z1, (j + 1.) / n);
m.quad(PAINT, c, S(a, floor + lo + wave(a)), S(b, floor + lo + wave(b)), S(b, floor + hi + wave(b)), S(a, floor + hi + wave(a)), None, None, None);
}
} else {
m.sheet(PAINT, c, &S, z0, floor + lo, z1, floor + hi, None);
}
}
}

/// The broad black rubber around the windows of the EverLine.
fn rubber_rim(m: &CoachMesh, o: f64, z: f64, y: f64, w: f64) {
if !m.distant {
m.ring(RUBBER, GASKET, &side_at(o + js::sign(o) * 0.006), z, y, w + 0.01, 0.86, 0.13, 0.05);
}
}

fn roof_bands(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, eave: f64, cab_back: Option<f64>) {
if has_photo_model(&*f.code) {
return;
}
let code = &*f.code;
let band = f.band;
let accent = f.accent;
let S = side_at(x + js::sign(x) * 0.003);
let b = |lo: f64, hi: f64, color: f64| { m.sheet(PAINT, color, &S, z0, eave - lo, z1, eave - hi, None); };
if code == "Ke" {
let outside = side_at(x + js::sign(x) * 0.009);
m.sheet(PAINT, accent, &outside, z0, eave - 0.122, z1, eave - 0.017, None);
if cab_back.is_some() {
m.sheet(PAINT, band, &side_at(x + js::sign(x) * 0.012), z0, eave - 0.112, -4.72, eave - 0.017, None);
}
} else if code == "M" {
b(0.199, 0.027, rgb(0xe9e7e1));
for sign in SIDES {
for j in js::range(0., 150.) {
let a = mix(z0, z1, j / 150.);
let v = mix(z0, z1, (j + 1.) / 150.);
let y = |z: f64| eave - 0.113 + sign * 0.034 * js::sin(z * 7.7);
m.quad(PAINT, rgb(0x6b2335), [x + js::sign(x) * 0.006, y(a) - 0.006, a], [x + js::sign(x) * 0.006, y(v) - 0.006, v], [x + js::sign(x) * 0.006, y(v) + 0.006, v], [x + js::sign(x) * 0.006, y(a) + 0.006, a], None, None, None);
}
}
if cab_back.is_some() {
m.fill(PAINT, rgb(0xe9e7e1), &S, &[[cab_back.unwrap() - 0.067, eave - 0.066], [cab_back.unwrap() + 0.03, eave - 0.072], [cab_back.unwrap() + 0.13, f.floor - 0.11], [cab_back.unwrap() + 0.026, f.floor - 0.11]]);
}
} else if code == "Kj" {
b(0.322, 0.102, rgb(0xe53940));
} else if code == "Kk" {
b(0.209, 0., rgb(0x195ca6));
} else if code == "T" {
b(0.137, 0.028, band);
b(0.164, 0.137, rgb(0xf2f0eb));
b(0.188, 0.164, accent);
} else if code == "N" {
b(0.08, 0.02, band);
b(0.124, 0.08, rgb(0xf5f1f0));
b(0.164, 0.124, accent);
} else if code == "A" {
b(0.12, 0., band);
} else if "CHFZY".contains(code) {
b(0.087, 0.008, band);
b(0.124, 0.087, accent);
}
}

// Door etching stays on the inside skin and travels with the leaf. The
// fourth finish component selects the motif in the car material.
fn etching(code: &str) -> Option<Finish> {
Some(match code {
"K7" => Finish::new([0.34, 0.65, 0.58, 16.]),
"Ki" => Finish::new([0.34, 0.65, 0.58, 16.]),
"K9" => Finish::new([0.36, 0.65, 0.58, 17.]),
_ => return None,
})
}

struct Bay {
pub interior_finish: Option<Finish>,
pub moulded_reveal: Option<bool>,
pub single_pane: Option<bool>,
pub dark_frame: Option<bool>,
pub window_z: Option<f64>,
/// Width of the bright frame.
pub frame: Option<f64>,
pub z0: f64,
pub z1: f64,
pub bottom: f64,
pub top: f64,
pub wy: f64,
pub ww: f64,
pub wh: f64,
pub radius: f64,
pub skin: Finish,
pub color: f64,
pub inside: f64,
pub outer: f64,
pub inner: f64,
}

// Wall bay with an actual window cutout, beveled gasket and an inward reveal.
fn panel(m: &CoachMesh, p: &Bay) {
let z0 = p.z0;
let z1 = p.z1;
let bottom = p.bottom;
let top = p.top;
let wy = p.wy;
let ww = p.ww;
let wh = p.wh;
let radius = p.radius;
let outer = p.outer;
let inner = p.inner;
let center = p.window_z.unwrap_or_else(|| (z0 + z1) / 2.);
let dir = js::sign(outer);
let a = center - ww / 2.;
let b = center + ww / 2.;
let l = wy - wh / 2.;
let h = wy + wh / 2.;
let outside = side_at(outer);
let inside = side_at(inner);
let skin = |f: Finish, c: f64, S: Surface, dark: bool| {
let dark = dark && p.dark_frame == Some(true);
if ww <= 0.15 {
m.sheet(f, c, &S, z0, bottom, z1, top, None);
if dark {
m.sheet(PAINT, BLACK_FRAME, &side_at(outer + dir * 0.002), z0, l, z1, h, None);
}
return;
}
m.sheet(f, c, &S, z0, bottom, z1, l, None);
m.sheet(f, c, &S, z0, h, z1, top, None);
let surround = if dark { BLACK_FRAME } else { c };
m.sheet(f, surround, &S, z0, l, a, h, None);
m.sheet(f, surround, &S, b, l, z1, h, None);
};
skin(p.skin, p.color, &outside, true);
skin(p.interior_finish.unwrap_or(LINING), p.inside, &inside, false);
if ww <= 0.15 {
return;
}
if m.distant {
if let Some(frame) = p.frame {
let lip = side_at(outer + dir * 0.004);
m.ring_with(p.skin, p.color, &outside, center, wy, ww, wh, 0.001, 0.007, &outside, radius, 3.);
m.ring_with(CHROME, rgb(0xd7dadb), &outside, center, wy, ww - 0.014, wh - 0.014, radius, frame, &lip, radius - frame, 3.);
}
m.ring_with(RUBBER, GASKET, &outside, center, wy, ww, wh, 0.002, 0.029, &inside, 0.028, 2.);
m.round(WINDOW, rgb(0x263747), &inside, center, wy, ww - 0.057, wh - 0.057, 0.029, 2.);
if ww > 1.43 && !(p.single_pane == Some(true)) {
m.box_(TRIM, rgb(0x495258), [outer, wy, center], [0.016, wh - 0.028, 0.034]);
}
return;
}
let lip = side_at(outer + dir * 0.004);
let glass = side_at(outer - dir * 0.014);
let seal = side_at(inner + dir * 0.012);
let k = if m.detailed { 7. } else if p.frame.is_some() { 4. } else { 3. };
let frame = p.frame.unwrap_or(0.011);
// A wide frame is bevelled itself, on a skin that stays flat around it.
let rim: Surface = if p.frame.is_some() { &outside } else { &lip };
m.ring_with(p.skin, if p.dark_frame == Some(true) { BLACK_FRAME } else { p.color }, &outside, center, wy, ww, wh, 0.001, 0.007, rim, radius, k);
m.ring_with(if p.dark_frame == Some(true) { RUBBER } else { CHROME }, if p.dark_frame == Some(true) { BLACK_FRAME } else { rgb(0xd7dadb) }, rim, center, wy, ww - 0.014, wh - 0.014, radius, frame, &lip, radius - frame, k);
m.ring_with(RUBBER, GASKET, &lip, center, wy, ww - 0.014 - 2. * frame, wh - 0.014 - 2. * frame, radius - frame, 0.018, &glass, radius - frame - 0.018, k);
m.ring_with(p.interior_finish.unwrap_or(LINING), p.inside, &inside, center, wy, ww, wh, 0.001, 0.009, &inside, radius, k);
if p.moulded_reveal == Some(true) {
let trim = side_at(inner - dir * 0.012);
m.ring_with(LINING, rgb(0xd5d7d3), &inside, center, wy, ww + 0.014, wh + 0.014, radius, 0.012, &trim, radius, k);
m.ring_with(LINING, rgb(0xe7e9e7), &trim, center, wy, ww - 0.010, wh - 0.010, radius, 0.017, &seal, radius - 0.009, k);
m.ring_with(LINING, rgb(0xf1f1ec), &seal, center, wy, ww - 0.044, wh - 0.044, radius - 0.009, 0.007, &glass, radius - 0.018, k);
} else {
m.ring_with(RAIL, rgb(0xbac3c5), &inside, center, wy, ww - 0.018, wh - 0.018, radius, 0.006, &seal, radius - 0.004, k);
m.ring_with(RAIL, rgb(0xabb2b5), &seal, center, wy, ww - 0.030, wh - 0.030, radius - 0.004, 0.014, &glass, radius - 0.018, k);
}
m.ring_with(RUBBER, rgb(0x1e2224), &glass, center, wy, ww - 0.058, wh - 0.058, radius - 0.018, 0.007, &glass, radius - 0.029, k);
m.round(WINDOW, rgb(0x243e49), &glass, center, wy, ww - 0.0715, wh - 0.0715, radius - 0.029, k);
if ww > 1.43 && !(p.single_pane == Some(true)) {
let a = (outer + inner) * 0.5;
m.box_(TRIM, rgb(0x5f6768), [a, wy, center], [js::abs(outer - inner) + 0.004, wh - 0.032, 0.042]);
m.box_(CHROME, rgb(0xe2e6e4), [inner, wy - 0.007, center], [0.012, wh - 0.065, 0.026]);
m.box_(RUBBER, rgb(0x263635), [inner - dir * 0.012, wy + 0.155, center], [0.019, 0.09, 0.046]);
}
}

fn car_door(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64, z: f64, index: f64, reverse: bool, cab: bool) {
let half = g.half;
let dh = g.door_height;
let eave = g.eave;
let D = f.door_width;
let o = side * half;
let i = side * (half - 0.115);
let b = f.floor;
let top = b + dh;
let S = side_at(o);
let airport = f.code == "Ke";
let express = f.code == "KeX";
let orange = express && cab && index == 0.;
let plan = saloon_profile(f);
let steel = steel_doors(&*f.code);
let korail = f.code == "K1";
let legacy = korail && (f.number == "5111" || f.number == "311047");
let upper_paint = if legacy { if f.number == "5111" { rgb(0xcf4943) } else { rgb(0xda645b) } } else { rgb(0x23488a) };
let door_color = steel.unwrap_or_else(|| if airport { rgb(0x171e26) } else if orange { EXPRESS_ORANGE } else if f.code == "Kn" { SILLIM_BLUE } else if f.code == "A" { f.band } else { f.body });
let lining_color = if airport { rgb(0x929bb1) } else if f.code == "Kj" { rgb(0x8b8072) } else if f.code == "K5" { rgb(0xa5aaac) } else if plan.is_some() { rgb(0xb1b3b3) } else if "GHM".contains(&*f.code) { rgb(0xe8e4dd) } else { rgb(0xe1e1dc) };
let header = if orange { door_color } else { f.body };
m.sheet(painted(f), header, &S, z - D / 2., top, z + D / 2., eave, None);
if legacy {
m.sheet(PAINT, upper_paint, &side_at(o + side * 0.003), z - D / 2. + 0.028, top, z + D / 2. - 0.028, eave - 0.052, None);
m.sheet(PAINT, rgb(0x1e3974), &side_at(o + side * 0.003), z - D / 2. + 0.028, b - 0.186, z + D / 2. - 0.028, b, None);
}
if f.code == "Kn" {
let outside = side_at(o + side * 0.006);
m.sheet(PAINT, SILLIM_BLUE, &outside, z - D / 2., top, z + D / 2., 2.948, None);
let arch = |u: f64| 2.948 + 0.235 * js::sqrt(1. - js::pow(2. * u - 1., 2.));
m.patch(PAINT, SILLIM_BLUE, &(|u: f64, v: f64| outside(z + (u - 0.5) * D, 2.948 + (arch(u) - 2.948) * v)), 20., 1.);
m.patch(PAINT, rgb(0x4c78aa), &(|u: f64, v: f64| side_at(o + side * 0.01)(z + (u - 0.5) * D, arch(u) - 0.067 + 0.051 * v)), 20., 1.);
}
if f.code == "Kf" {
m.sheet(PAINT, rgb(0x1755a2), &side_at(o + side * 0.003), z - D / 2., eave - 0.16, z + D / 2., eave - 0.035, None);
}
if airport {
m.sheet(PAINT, door_color, &side_at(o + side * 0.004), z - D / 2., top, z + D / 2., 3.158, None);
}
m.sheet(LINING, CREAM, &side_at(i), z - D / 2., top, z + D / 2., eave, None);
m.sheet(painted(f), if orange { EXPRESS_ORANGE } else { f.body }, &S, z - D / 2., if f.code == "Kj" { b - 0.005 } else { b - 0.225 }, z + D / 2., b, None);
if express {
stripe(m, f, o, z - D / 2., z + D / 2., cab);
}
// Behind the skin where the head has rounded corners.
let rounded_hole = doorway::rounded_hole(&f.code);
m.box_(TRIM, rgb(0x687376), [side * (half - if rounded_hole { 0.062 } else { 0.057 }), top + 0.006, z], [0.119, 0.02, D + 0.061]);
m.box_(CHROME, rgb(0x9ea8a7), [side * (half - 0.063), b + 0.002, z], [0.149, 0.018, D + 0.05]);
for d in SIDES {
let jamb = z + d * D / 2.;
if f.code == "Kb" {
m.box_(RUBBER, BLACK_FRAME, [o + side * 0.002, b + dh / 2., jamb + d * 0.026], [0.015, dh, 0.055]);
}
// A narrow air gap between the two skins receives the sliding door.
if !rounded_hole {
m.box_(RUBBER, GASKET, [o - side * 0.006, b + dh / 2., jamb], [0.015, dh, 0.03]);
}
m.box_(TRIM, rgb(0xb6b9b7), [i + side * 0.015, b + dh / 2., jamb], [0.035, dh, 0.047]);
if m.detailed {
let x = i - side * 0.016;
let zc = jamb + d * 0.097;
m.tube(RAIL, rgb(0xd9dddb), &[[x + side * 0.02, b + 0.36, zc], [x - side * 0.042, b + 0.42, zc], [x - side * 0.042, b + 1.53, zc], [x + side * 0.02, b + 1.59, zc]], 0.011, 8., false);
m.sticker(STICKER, PLACARD.caution, &side_at(i - side * 0.009), jamb + d * 0.029, b + 1.21, side * 0.034, 0.34);
}
if f.code == "Ko" {
// One wide plug leaf. Its signed unit travel fits in the packed
// Int16 motion channel. The shader clears the skin before sliding.
if d == 1. {
let travel = if z > 0. { -1. } else { 1. };
m.slide.set(if (if reverse { -side } else { side }) < 0. { [travel, 0.] } else { [0., travel] });
let outer = o - side * 0.003;
let inner = o - side * 0.048;
let light = doorway::light("Ko").unwrap();
panel(m, &Bay { z0: z - D / 2. + 0.004, z1: z + D / 2. - 0.004, bottom: b + 0.012, top: top - 0.006, wy: b + light.y, ww: light.w - 2. * doorway::LIP + 0.014, wh: light.h - 2. * doorway::LIP + 0.014, radius: light.r - doorway::LIP + 0.007, outer, inner, skin: PAINT, color: rgb(0xececee), inside: rgb(0xe4e2db), interior_finish: None, moulded_reveal: None, single_pane: None, dark_frame: None, window_z: None, frame: Some(light.frame) });
m.ring(RUBBER, rgb(0x15181c), &side_at(outer + side * 0.004), z, b + light.y, light.w, light.h, light.r, doorway::LIP);
for x in [outer + side * 0.002, inner - side * 0.002] {
m.sheet(PAINT, rgb(0xce3087), &side_at(x), z - D / 2. + 0.004, top - 0.137, z + D / 2. - 0.004, top - 0.006, None);
}
for u in SIDES {
m.box_(RUBBER, rgb(0x242429), [o - side * 0.025, b + dh / 2., z + u * (D / 2. - 0.009)], [0.045, dh - 0.024, 0.016]);
}
m.box_(RAIL, rgb(0xbdc2c6), [inner - side * 0.001, b + 0.053, z], [0.004, 0.08, D - 0.025]);
m.slide.set([0., 0.]);
}
continue;
}
let w = D / 2. - 0.008;
let a = z + d * 0.005;
let h = z + d * (D / 2. - 0.003);
let center = z + d * D / 4.;
let lo = js::min(a, h);
let hi = js::max(a, h);
// `railPlug` holds the travel of leaves that swing out first.
let plug = doorway::plug(&f.code);
let travel = if plug { d } else { d * w };
m.slide.set(if (if reverse { -side } else { side }) < 0. { [travel, 0.] } else { [0., travel] });
let outer = if f.code == "Kj" { o + side * 0.034 } else if f.code == "Kb" { o + side * 0.059 } else if f.code == "Kk" { o + side * 0.03 } else if express { o - side * 0.012 } else if doorway::low_lights(&f.code) { o - side * 0.021 } else if plug { o - side * 0.006 } else { o - side * 0.029 };
let inner = if f.code == "Kj" { o + side * 0.004 } else if f.code == "Kb" { o + side * 0.027 } else if f.code == "Kk" { o - side * 0.014 } else if plug { o - side * 0.05 } else { i + side * 0.042 };
let frame_top = b + dh - 0.004;
let metro = f.code == "K4" || f.code == "K5";
let nine = f.code == "K9";
let ww = js::min(if f.code == "Kn" { 0.37 } else if f.code == "Kj" { 0.385 } else if express { 0.395 } else if nine { 0.32 } else if metro { 0.417 } else { 0.565 }, w - 0.142);
let wy = b + (if f.code == "Kn" { 1.287 } else if f.code == "Kj" { 1.03 } else if express { 1.195 } else if nine { 1.245 } else { 1.25 });
let wh = if f.code == "Kn" { 0.859 } else if f.code == "Kj" { 1.35 } else if express { 0.75 } else if nine { 0.73 } else if f.code == "M" { 1.071 } else { 0.946 };
let radius = if express { 0.032 } else if f.code == "Kj" { 0.07 } else if metro { 0.105 } else { 0.086 };
// The panel's own lip of 7 mm lies outside the frame.
let light = doorway::light(&f.code);
let (ww, wh, wy, radius) = light.as_ref().map_or((ww, wh, wy, radius), |l| (l.w + 0.014, l.h + 0.014, b + l.y, l.r));
panel(m, &Bay { z0: lo, z1: hi, bottom: b + 0.013, top: frame_top, wy, ww, wh, radius, outer, inner, interior_finish: if m.detailed { etching(&*f.code) } else { None }, skin: if korail { PAINT } else if steel.is_some() { ALLOY } else { painted(f) }, color: if korail { upper_paint } else { door_color }, inside: lining_color, moulded_reveal: None, single_pane: None, dark_frame: None, window_z: None, frame: light.as_ref().map(|l| l.frame) });
if korail {
// See the four dated photographs in korail.ts. Carry the colours with
// the sliding leaf and leave the glass opening clear above the belt.
let S = side_at(outer + side * 0.003);
if legacy {
m.sheet(PAINT, rgb(0x1e3974), &S, lo, b + 0.013, hi, b + 0.658, None);
} else {
m.sheet(ALLOY, rgb(0xadb3b7), &S, lo, b + 0.013, hi, b + 0.612, None);
m.sheet(PAINT, rgb(0xd4574c), &S, lo, b + 0.612, hi, b + 0.692, None);
}
}
let centre = (outer + inner) / 2.;
// The dark joint is about 45 mm wide over both leaves.
m.box_(RUBBER, rgb(0x161d1b), [centre, b + dh / 2., a + d * if light.is_some() { 0.005 } else { 0. }], [if light.is_some() { js::abs(outer - inner) + 0.014 } else { 0.047 }, dh - 0.007, if light.is_some() { 0.021 } else { 0.012 }]);
m.box_(TRIM, rgb(0xb2b9bf), [centre, b + dh / 2., h], [0.044, dh - 0.007, 0.012]);
// The cars of the light rail lines and of Incheon 2 have a plain black joint.
if f.code != "K5" && f.code != "Kb" && light_rail_profile(&*f.code).is_none() {
m.box_(ENAMEL, rgb(0xf6b700), [inner - side * 0.002, b + dh / 2., a + d * 0.012], [0.006, dh - 0.016, 0.015]);
}
m.box_(RAIL, rgb(0xa4a9aa), [inner - side * 0.002, b + 0.04, center], [0.005, 0.056, w - 0.013]);
if m.detailed {
// Both print faces sit on the window itself, not on the inner/outer
// door skins. The hidden print face is culled in the label shader.
let glass = outer - side * 0.014;
if f.code == "K5" {
let face = side_at(inner - side * 0.002);
m.sticker(STICKER, PLACARD.ad[7], &face, center, b + 0.378, side * d * 0.597, 0.624);
m.sticker(STICKER, PLACARD.doornote, &face, z + d * 0.061, b + 1.762, side * 0.087, 0.087);
} else if plan.is_some() {
// Warning discs and the hotline/coach plate move with the leaves.
let inside = side_at(inner - side * 0.002);
let left = side * d < 0.;
m.sticker(STICKER, if left { PLACARD.doornote } else { PLACARD.lean }, &inside, z + d * (if nine { 0.095 } else { 0.061 }), b + (if nine { 0.72 } else { 1.762 }), side * 0.077, 0.077);
if nine && !left {
// 도시철도 시스템 일반 5-20, fig. 5-11. Number doors from the
// car's own front, so a trailing cab also starts at its cab.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=81
let n = 2. * index + (if side > 0. { 1. } else { 2. });
m.sticker(STICKER, PLACARD.door9[n as usize - 1], &inside, center, b + 1.721, side * 0.337, 0.112);
} else if !nine && left && door_monitor(f) {
m.sticker(MONITOR, SCREEN.hotline, &inside, center, b + 1.793, side * 0.298, 0.079);
}
} else {
m.sticker(GLASS_NOTE, PLACARD.doornote, &side_at(glass - side * 0.0007), center, wy + 0.125, side * 0.118, 0.151);
m.sticker(GLASS_NOTE, PLACARD.doornote, &side_at(glass + side * 0.0007), center, wy + 0.125, -side * 0.118, 0.151);
}
}
if doorway::single_plate(&f.code) && m.detailed && !plug {
doorway::pulls(m, f, outer, z, d);
}
if f.code == "Kn" {
sillim_door(m, f, outer, z, d);
} else if airport {
airport_stripe(m, f, outer, lo + 0.003, hi - 0.003, cab, true);
} else if f.code == "Kj" {
// Both lines stop at the tall panes.
let mid = (lo + hi) / 2.;
let S = side_at(outer + side * 0.006);
for [from, to] in [[lo + 0.003, mid - ww / 2. - 0.012], [mid + ww / 2. + 0.012, hi - 0.003]] {
for [low, high, color] in band_profile(f) {
m.sheet(PAINT, color, &S, from, b + low, to, b + high, None);
}
}
} else if !"IAE".contains(&*f.code) {
stripe(m, f, outer, lo + 0.003, hi - 0.003, cab);
}
m.slide.set([0., 0.]);
}
if f.code == "Km" {
km::door_frame(m, f, o, z, dh);
}
let edge = if f.code == "Ki" { [rgb(0x555864), rgb(0xf2f3f3)] } else { [f.body; 2] };
doorway::doorway(m, f, o, z, dh, painted(f), edge);
let led_y = b + dh + 0.116;
let board_w = js::min(D - 0.07, if f.code.starts_with("K") { 0.676 } else { 1.14 });
if light_rail_profile(&*f.code).is_some() {
light_rail_door(m, f, side, z);
} else if f.code == "Ko" {
gtx_display(m, f, side, z, true);
gtx_vestibule(m, f, side, z, index);
} else if f.code == "Kg" && index % 2. == 0. {
let x = i - side * 0.042;
let y = top + 0.195;
m.box_(LINING, rgb(0xeaeae6), [i - side * 0.016, y, z], [0.032, 0.372, D + 0.014]);
m.box_(RUBBER, rgb(0x38393b), [x + side * 0.003, y, z], [0.015, 0.263, 0.447]);
if !m.distant {
m.sticker(MONITOR, SCREEN.door_lcd, &side_at(x - side * 0.005), z, y, side * 0.413, 0.232);
}
} else if f.code == "K9" {
// Full width, flush mounted replacement in the 9000 series, e.g. 923.
// https://youtu.be/YK4iWpAFJ-Y?t=115 shows the diagram across the seam.
let x = i - side * 0.061;
let y = top + 0.176;
m.box_(LINING, rgb(0xe1e0dd), [i - side * 0.028, y, z], [0.056, 0.323, D + 0.018]);
m.box_(RAIL, rgb(0xbfc2c4), [x + side * 0.002, y, z], [0.012, 0.26, 0.882]);
if !m.distant {
m.sticker(MONITOR, SCREEN.travel, &side_at(x - side * 0.005), z, y, side * 0.864, 0.243);
}
m.box_(RAIL, rgb(0xa8acac), [x, top + 0.022, z], [0.014, 0.011, D + 0.016]);
if m.detailed {
for q in SIDES {
let screw = z + q * 0.55;
m.rod(RAIL, rgb(0x666869), [x, top + 0.041, screw], [x - side * 0.009, top + 0.041, screw], 0.01, 8., 0.01, true);
}
}
} else if door_monitor(f) && f.code != "Kg" && !(f.code == "Kb" && index == 1.) && !(f.code == "Ki" && index % 2. == (if side > 0. { 1. } else { 0. })) {
let end_sign = has_gangway_led(&*f.code, &*f.number);
let metro = matches!(f.code.as_bytes(), [b'K', b'6' | b'7' | b'8']);
let width = if metro { 0.381 } else { 0.457 };
let height = if metro { 0.234 } else { 0.257 };
let y = top + 0.197;
let x = i - side * 0.061;
m.box_(TRIM, rgb(0x515458), [i - side * 0.019, y, z], [0.048, 0.367, D + 0.026]);
m.box_(LINING, if metro { rgb(0xeae6de) } else { rgb(0xe2e3df) }, [i - side * 0.028, y, z], [0.056, 0.357, D + 0.018]);
for q in SIDES {
let v = z + q * side * (if metro { 0.315 } else { 0.299 });
m.box_(RUBBER, rgb(0x181c21), [x + side * 0.003, y, v], [0.007, height + 0.009, width + 0.009]);
let uv = if q < 0. { SCREEN.door_lcd } else if end_sign { SCREEN.door_ad5 } else { SCREEN.door_ad };
if !m.distant {
m.sticker(MONITOR, uv, &side_at(x - side * 0.0009), v, y, side * width, height);
}
if m.detailed {
m.rod(RAIL, rgb(0x828384), [x, y - 0.157, v + q * 0.247], [x + side * 0.008, y - 0.157, v + q * 0.247], 0.007, 8., 0.007, true);
}
}
m.box_(RAIL, rgb(0xb7b9b7), [i - side * 0.035, top + 0.021, z], [0.049, 0.013, D + 0.016]);
} else if plan.is_some() {
// The ceiling displays show the next stop. Leave a route strip above
// each doorway, alternating local and network maps on KORAIL stock.
let y = top + 0.198;
m.box_(LINING, rgb(0xe3e4df), [i - side * 0.024, y, z], [0.056, 0.364, D + 0.05]);
m.box_(RAIL, rgb(0xb8bcb7), [i - side * 0.052, y, z], [0.004, 0.243, 1.208]);
let diagram = if js::truthy(index % 2.) && matches!(f.code.as_bytes(), [b'K', b'1' | b'c' | b'd' | b'f' | b'h' | b'g']) { PLACARD.metro_strip } else { PLACARD.strip };
if !m.distant {
m.sticker(STICKER, diagram, &side_at(i - side * 0.055), z, y, side * 1.196, 0.231);
}
m.box_(TRIM, rgb(0x6c706e), [i - side * 0.044, top + 0.021, z], [0.018, 0.011, D + 0.014]);
} else if !airport {
m.box_(ENAMEL, rgb(0x1c2225), [i - side * 0.024, led_y, z], [0.049, 0.214, board_w + 0.029]);
if !m.distant {
m.sticker(MONITOR, SCREEN.travel, &side_at(i - side * 0.05), z, led_y, side * board_w, 0.186);
}
}
if !airport {
m.box_(if reverse { REAR_LAMP } else { DOOR_LAMP }, rgb(0xff7724), [i - side * 0.056, top + 0.006, z], [0.012, 0.012, 0.28]);
}
if m.detailed {
let metal = side_at(i - side * 0.014);
let exterior = side_at(o + side * 0.017);
let yellow = rgb(0xe2b62d);
// Rubber door seals, brushed guide channels and two staggered sill steps.
m.box_(RUBBER, rgb(0x1c2426), [i - side * 0.008, top - 0.012, z], [0.016, 0.017, D + 0.046]);
m.box_(RAIL, rgb(0xc5cdce), [i - side * 0.017, top - 0.032, z], [0.012, 0.014, D + 0.064]);
m.box_(RAIL, rgb(0xa1a6a3), [o + side * 0.008, b - 0.012, z], [0.091, 0.025, D + 0.046]);
// KORAIL's stock has a single plate, with the door's paint going on below it.
if !doorway::single_plate(&f.code) {
m.box_(RUBBER, rgb(0x191d21), [o + side * 0.023, b - 0.072, z], [0.036, 0.081, D + 0.057]);
m.box_(ALLOY, rgb(0xbcc0c2), [o + side * 0.042, b - 0.109, z], [0.044, 0.022, D + 0.103]);
}
for j in js::range(0., 6.) {
m.box_(RAIL, if js::truthy(j % 2.) { rgb(0x4b5152) } else { rgb(0xb3b7bc) }, [o - side * (0.007 + j * 0.019), b + 0.012, z], [0.007, 0.004, D - 0.012]);
}
for k in SIDES {
let edge = z + k * D / 2.;
m.box_(RAIL, rgb(0xbfc3c2), [i - side * 0.014, b + dh / 2., edge + k * 0.011], [0.013, dh + 0.014, 0.016]);
m.box_(RUBBER, rgb(0x262925), [i - side * 0.007, b + dh / 2., edge - k * 0.001], [0.007, dh, 0.009]);
if !rounded_hole {
m.box_(RAIL, rgb(0xd1d8d8), [o + side * 0.008, b + dh / 2., edge + k * 0.015], [0.014, dh + 0.012, 0.013]);
}
m.box_(ENAMEL, yellow, [i - side * 0.017, b + 0.182, edge + k * 0.033], [0.012, 0.171, 0.037]);
m.box_(RAIL, rgb(0xd1d8d8), [i - side * 0.014, b + 1.816, edge + k * 0.021], [0.047, 0.069, 0.059]);
m.box_(RAIL, rgb(0xbac2c3), [i - side * 0.013, b + 0.123, edge + k * 0.028], [0.041, 0.22, 0.071]);
for h in [0.183, 0.474, 1.689, 1.827] {
m.rod(TRIM, rgb(0x656762), [i - side * 0.021, b + h, edge + k * 0.047], [i - side * 0.024, b + h, edge + k * 0.047], 0.0051, 6., 0.0051, true);
if !rounded_hole {
m.rod(CHROME, rgb(0xa8b2b3), [o + side * 0.011, b + h, edge + k * 0.021], [o + side * 0.017, b + h, edge + k * 0.021], 0.0041, 6., 0.0041, true);
}
}
if f.code != "K9" && f.code != "Ko" && f.code != "Ki" && f.code != "Kc" {
m.box_(RAIL, rgb(0x9da6a7), [i - side * 0.012, top + 0.125, edge + k * 0.074], [0.022, 0.137, 0.126]);
for j in js::range(0., 6.) {
m.box_(TRIM, rgb(0x424849), [i - side * 0.027, top + 0.083 + j * 0.016, edge + k * 0.074], [0.007, 0.006, 0.093]);
}
m.box_(RAIL, rgb(0xa7a8a4), [i - side * 0.008, top + 0.18, edge + k * 0.236], [0.011, 0.043, 0.031]);
}
m.box_(LINING, rgb(0xbfc0bc), [i + side * 0.0001, b + 1.296, edge + k * 0.44], [0.003, 0.886, 0.008]);
if !rounded_hole {
m.box_(RAIL, rgb(0xbabcbf), [o + side * 0.01, top + 0.017, edge - k * 0.053], [0.024, 0.029, 0.146]);
}
}
if plan.is_none() || index == 0. || index == f.doors.len() as f64 - 1. {
m.sticker(STICKER, PLACARD.door_label, &metal, z + D / 2. + 0.201, b + 1.612, side * 0.174, 0.113);
m.ring(RAIL, rgb(0xaeb4b1), &metal, z + D / 2. + 0.201, b + 1.612, 0.185, 0.125, 0.003, 0.005);
}
if !doorway::plain_head(&f.code) {
m.box_(RAIL, rgb(0xc2c7c5), [o + side * 0.014, top + 0.091, z], [0.034, 0.029, D + 0.108]);
m.box_(TRIM, rgb(0x444d52), [o + side * 0.016, top + 0.073, z], [0.027, 0.01, D + 0.106]);
}
if f.code != "K5" && !airport && !express && f.code != "Km" && !open_end(&*f.code) && index == 0. {
m.sticker(INK, PLACARD.line, &exterior, z + D / 2. + 0.234, b + 1.459, -side * 0.176, 0.099);
}
}
if m.detailed {
// Ahead of the first door of a cab car is the cab. Its wall has the call point.
let in_cab = cab && index == 0. && super::partition::wall(f).is_some();
if !in_cab && (plan.is_none() || index == (if side > 0. { f.doors.len() as f64 - 1. } else { 0. })) {
m.sticker(STICKER, PLACARD.call, &side_at(i - side * 0.008), z - D / 2. - 0.19, b + 1.57, side * 0.089, 0.14);
let call = z - D / 2. - 0.19;
m.housing(TRIM, rgb(0x85898b), [i - side * 0.007, b + 1.435, call], [0.015, 0.144, 0.096], 0.007, 'x', 4.);
m.housing(GEL, rgb(0xe6e1ce), [i - side * 0.02, b + 1.435, call], [0.024, 0.136, 0.09], 0.007, 'x', 4.);
m.rod(RAIL, rgb(0x8e8b84), [i - side * 0.032, b + 1.46, call], [i - side * 0.037, b + 1.46, call], 0.025, 16., 0.025, true);
m.rod(RUBBER, rgb(0x232829), [i - side * 0.036, b + 1.46, call], [i - side * 0.038, b + 1.46, call], 0.02, 16., 0.02, true);
m.rod(GEL, rgb(0xb42521), [i - side * 0.038, b + 1.46, call], [i - side * 0.047, b + 1.46, call], 0.017, 16., 0.014, true);
for j in js::range(0., 5.) {
m.box_(RUBBER, rgb(0x282927), [i - side * 0.033, b + 1.387 + j * 0.007, call], [0.002, 0.003, 0.032]);
}
for u in SIDES {
for v in SIDES {
m.rod(TRIM, rgb(0x686866), [i - side * 0.032, b + 1.435 + v * 0.05, call + u * 0.032], [i - side * 0.033, b + 1.435 + v * 0.05, call + u * 0.032], 0.003, 6., 0.003, true);
}
}
}
if f.code != "K5" && !airport && !express && f.code != "Km" && !open_end(&*f.code) {
m.sticker(MONITOR, SCREEN.car, &side_at(o + side * 0.006), z - D / 2. - 0.216, b + 1.706, -side * 0.127, 0.127);
}
if index == 0. && !matches!(&*f.code, "Ko" | "Km") && !express && !open_end(&*f.code) {
m.sticker(INK, PLACARD.access, &side_at(o + side * 0.006), z + D / 2. + 0.236, b + 1.662, -side * 0.212, 0.114);
}
}
}

fn crew_side(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, side: f64) {
let front = g.front;
let cab_back = g.cab_back;
let eave = g.eave;
let half = g.half;
let b = f.floor;
let z0 = front;
// One long light up to the first door.
let long = kl::long_light(&f.code);
let z1 = if long { f.doors[0] - f.door_width / 2. } else { cab_back };
let o = side * half;
let i = side * (half - 0.115);
let CrewWindow { size, dc, left, right, fixed_width, single, z, .. } = crew_window(f, CrewLimits { front, cab_back });
if single {
let [level, tall] = doorway::side_light(&f.code).unwrap_or([1.277, 0.916]);
let dark_frame = f.code == "Kb";
let ww = if f.code == "Km" { km::FRONT_LIGHT[1] } else if long { kl::LIGHT } else { z1 - z0 - 0.66 };
// The black surround starts at the glass. Ahead of it the mask is painted on.
let glass = if dark_frame { z0 } else { z - ww / 2. - 0.012 };
if glass > z0 {
m.sheet(painted(f), f.body, &side_at(o), z0, b - 0.225, glass, eave, None);
m.sheet(LINING, CREAM, &side_at(i), z0, b - 0.225, glass, eave, None);
}
panel(m, &Bay { z0: glass, z1, bottom: b - 0.225, top: eave, wy: b + level, ww, wh: tall, radius: 0.085, outer: o, inner: i, skin: painted(f), color: f.body, inside: CREAM, single_pane: Some(true), dark_frame: Some(dark_frame || matches!(&*f.code, "Kl" | "Km" | "Kp")), interior_finish: None, moulded_reveal: None, window_z: Some(z), frame: None });
if dark_frame {
m.sheet(PAINT, BLACK_FRAME, &side_at(o + side * 0.002), z0, b + 1.735, z1, b + g.door_height, None);
}
stripe(m, f, o, z0, z1, true);
return;
}
let express = f.code == "KeX";
let body = if express { EXPRESS_ORANGE } else { f.body };
// On Line 1 the crew door sits directly behind the solid cab corner.
// Leave room behind its window for the fully open first passenger door.
let korail = f.code == "K1";
if g.shoulder == g.front {
panel(m, &Bay { z0, z1: dc - size / 2., bottom: b - 0.225, top: eave, wy: b + 1.302, ww: fixed_width, wh: 0.906, radius: 0.055, outer: o, inner: i, skin: painted(f), color: if f.code == "K5" || f.code == "Ke" { rgb(0x171b1f) } else { body }, inside: rgb(0xa7a491), interior_finish: None, moulded_reveal: None, single_pane: None, dark_frame: None, window_z: None, frame: None });
if f.code == "K3" && !m.distant {
// The lower edge of this light rises towards the crew door. Read from 3016:
// https://www.korea.net/NewsFocus/Korea_in_photos/view?articleId=210686
let S = side_at(o + side * 0.005);
let mid = (z0 + dc - size / 2.) / 2.;
let [near, far, low] = [mid - fixed_width / 2. - 0.004, mid + fixed_width / 2. + 0.004, b + 0.845];
let [a, v] = [[near, low + 0.02], [far, low + 0.19]];
m.fill(painted(f), body, &S, &[[near, low], [far, low], v, a]);
m.fill(RUBBER, GASKET, &side_at(o + side * 0.006), &[a, v, [far, v[1] + 0.034], [near, a[1] + 0.034]]);
}
}
if f.code == "K5" {
let face = side_at(o + side * 0.006);
m.sheet(PAINT, f.body, &face, z0, b - 0.225, dc - size / 2., b + 0.325, None);
m.sheet(PAINT, f.body, &face, z0, b + 2.086, dc - size / 2., eave, None);
}
// Keep the leading passenger door's pocket opaque even when it extends
// under the aft edge of the crew door. Leave the door stations fixed.
panel(m, &Bay { z0: dc - size / 2., z1: dc + size / 2., bottom: b - 0.038, top: b + 1.85, wy: b + 1.238, window_z: Some((left + right) / 2.), ww: right - left, wh: if express { 0.734 } else { 0.915 }, radius: if express { 0.029 } else { 0.048 }, outer: o - side * 0.013, inner: i, skin: painted(f), color: if f.code == "Ke" { rgb(0x171b1f) } else if f.code == "A" { rgb(0xcccac1) } else { body }, inside: rgb(0xcac5b6), interior_finish: None, moulded_reveal: None, single_pane: None, dark_frame: None, frame: None });
m.sheet(painted(f), body, &side_at(o), if korail { dc + size / 2. - 0.001 } else { z1 - 0.091 }, b - 0.225, z1, eave, None);
m.sheet(painted(f), body, &side_at(o), dc - size / 2., b - 0.225, dc + size / 2., b - 0.038, None);
m.sheet(painted(f), body, &side_at(o), dc - size / 2., b + 1.85, dc + size / 2., eave, None);
m.sheet(LINING, rgb(0xcac5b6), &side_at(i), dc - size / 2., b + 1.85, z1, eave, None);
m.sheet(LINING, rgb(0xcac5b6), &side_at(i), dc + size / 2., b, z1, b + 1.85, None);
m.ring_with(TRIM, rgb(0x515658), &side_at(o + side * 0.006), dc, b + 0.904, size + 0.022, 1.904, 0.019, 0.013, &side_at(o - side * 0.014), js::max(0.001, 0.019 - 0.013), 5.);
m.box_(CHROME, rgb(0xd7dbe0), [o + side * 0.019, b + 0.713, dc - 0.11], [0.036, 0.033, 0.178]);
m.box_(RUBBER, rgb(0x22272d), [o, b + 0.043, dc], [0.009, 0.088, 0.36]);
m.box_(CHROME, rgb(0xbfc6c8), [o + side * 0.011, b - 0.014, dc], [0.061, 0.02, 0.418]);
for d in SIDES {
let z = dc + d * (size / 2. + 0.04);
m.tube(CHROME, rgb(0xe2e6e7), &[[o, b + 0.289, z], [o + side * 0.032, b + 0.32, z], [o + side * 0.032, b + 1.13, z], [o, b + 1.158, z]], 0.011, 6., false);
}
if korail {
// Crew-door corner posts, running board and stacked side indicators.
m.box_(RAIL, rgb(0xb4b7b5), [o + side * 0.008, b - 0.067, dc], [0.036, 0.035, size + 0.081]);
let lamp = dc + size / 2. + 0.25;
m.box_(TRIM, rgb(0x272d31), [o + side * 0.014, b + 1.978, lamp], [0.037, 0.187, 0.089]);
for j in js::range(0., 3.) {
m.box_(ENAMEL, vec![rgb(0xa83337), rgb(0xe9b02f), rgb(0xb1cd8c)][j as usize], [o + side * 0.037, b + 1.932 + j * 0.052, lamp], [0.017, 0.028, 0.048]);
}
korail_ribs(m, f, o, dc + size / 2. + 0.022, z1);
}
if f.code == "Ke" {
let face = side_at(o + side * 0.005);
m.sheet(ALLOY, f.body, &face, z0, 3.158, z1, eave, None);
m.sheet(PAINT, rgb(0x171e26), &face, dc - size / 2., b + 1.85, z1, 3.158, None);
m.sheet(ALLOY, f.body, &face, z0, b - 0.225, z1, 1.818, None);
m.fill(PAINT, rgb(0xdde3ea), &side_at(o + side * 0.009), &[[z0, 1.751], [z1, 1.147], [z1, 0.939], [z0, 1.59]]);
m.fill(PAINT, f.band, &side_at(o + side * 0.013), &[[z0, 1.741], [z1, 1.146], [z1, 1.863], [z0, 1.883]]);
m.ring(TRIM, rgb(0x272f37), &side_at(o + side * 0.015), dc, b + 0.904, size + 0.022, 1.904, 0.019, 0.018);
} else if !"IAE".contains(&*f.code) {
stripe(m, f, o, front, cab_back, true);
}
}

fn korail_ribs(m: &CoachMesh, f: &TrainSpec, o: f64, start: f64, end: f64) {
if f.number == "312025" {
return;
}
let side = js::sign(o);
let mid = (start + end) / 2.;
for h in [0.025, 0.211, 0.397, 0.762] {
m.box_(ALLOY, rgb(0xbfc1bf), [o + side * 0.006, f.floor + h, mid], [0.017, 0.022, end - start]);
}
}

// The text faces the reader. The arrows point to the same physical door
// when looking towards either gangway, including in the reversed rear coach.
fn gangway_led(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, reverse: bool) {
let [u, v, w, h] = SCREEN.end_led5;
let sign = if reverse { -1. } else { 1. };
for side in SIDES {
let z = if side > 0. { g.cab_back } else { g.back - 0.027 };
let y = f.floor + 2.094;
let face = flat_at(z + side * 0.071);
m.box_(LINING, rgb(0xd5d7d4), [0., y, z + side * 0.033], [1.16, 0.29, 0.066]);
m.box_(RUBBER, rgb(0x293438), [0., y + 0.028, z + side * 0.066], [0.94, 0.119, 0.007]);
m.sticker(MONITOR, [u + w / 8., v, w * 0.75, h], &face, 0., y + 0.028, side * 0.696, 0.111);
m.sticker(MONITOR, SCREEN.car_label, &face, 0., y - 0.089, side * 0.197, 0.083);
for q in SIDES {
m.sticker(MONITOR, [u + (if q > 0. { w * 0.875 } else { 0. }), v, w / 8., h], &face, q * sign * 0.406, y + 0.028, sign * 0.116, 0.111);
m.box_(LIGHT, rgb(0xfff9ed), [q * 0.304, y - 0.146, z + side * 0.037], [0.049, 0.004, 0.041]);
}
}
}

pub fn sides_and_doors(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool, reverse: bool) {
let front = g.front;
let back = g.back;
let cab_back = g.cab_back;
let eave = g.eave;
let half = g.half;
let airport = f.code == "Ke";
let express = f.code == "KeX";
let single_pane = f.code.starts_with("K") && !["K6", "Ka", "Kd", "Ko"].contains(&&*f.code);
let generic_signs = !airport && !express && !matches!(f.code.as_bytes(), [b'K', b'4' | b'5' | b'i' | b'o']) && !open_end(&*f.code) && f.code != "Km" && !(f.code == "K1" && f.number.starts_with("312"));
let D = f.door_width;
let b = f.floor;
let finish = painted(f);
if has_gangway_led(&*f.code, &*f.number) && m.detailed {
gangway_led(m, f, g, reverse);
}
if light_rail_profile(&*f.code).is_some() {
light_rail_ends(m, f, g, reverse);
}
if f.code == "K1" && m.detailed {
// The selected coach can change without rebuilding its geometry.
for s in SIDES {
if cab && s > 0. {
continue;
}
let z = if s > 0. { g.cab_back + 0.017 } else { g.back - 0.048 };
m.sticker(MONITOR, SCREEN.car_label, &flat_at(z), 0., b + 2.116, s * 0.306, 0.102);
}
}
let cabin = saloon_profile(f);
if cabin.is_some() && m.detailed && !door_monitor(f) && !(f.code == "K1" && cabin.unwrap().trim == Trim::Legacy) && f.code != "Kc" {
// Physical arrows flank both monitors and follow the door on the
// viewer's side of the coach, including the reversed trailing cab.
for z in [-4.6, 4.6] {
for face in SIDES {
for q in SIDES {
let at = flat_at(z + face * 0.065);
let y = g.ceiling - 0.227;
let edge = if cabin.unwrap().trim == Trim::Rotem || cabin.unwrap().trim == Trim::Incheon { 0.436 } else { 0.506 };
m.fill(if reverse { REAR_LAMP } else { DOOR_LAMP }, if cabin.unwrap().trim == Trim::Incheon { rgb(0xf02823) } else { rgb(0xff792a) }, &at, &[[q * edge, y - 0.056], [q * (edge + 0.04), y], [q * edge, y + 0.056]]);
}
}
}
}
for side in SIDES {
let o = side * half;
let i = side * (half - 0.115);
if cab && !open_end(&*f.code) {
crew_side(m, f, g, side);
}
for j in js::range_to(0., f.doors.len() as f64) {
let a = if j == 0. { if cab && !open_end(&*f.code) { cab_back } else if f.code == "Kj" { g.shoulder } else { front } } else { f.doors[(j - 1.) as usize] + D / 2. };
let v = if j == f.doors.len() as f64 { back } else { f.doors[j as usize] - D / 2. };
let len = v - a;
let mid = (a + v) / 2.;
let end = j == f.doors.len() as f64 || j == 0.;
// Reserve a full door-leaf pocket on both sides so the panel never
// slides across a clear saloon window, including the Tozai wide doors.
let twin = matches!(&*f.code, "Kl" | "Km" | "Kp");
// The wall beside the gangway has no window on these.
let blank = twin && j == f.doors.len() as f64;
let width = if blank { 0. } else { js::max(0., js::min(len - D - 0.106, if end { 1.19 } else { bay_width(&*f.code).unwrap_or(2.34) })) };
// The end window of the EverLine is next to the doors, whose leaves pass outside.
let wide = f.code == "Kk" && end;
let width = if wide {
1.24
} else if twin && !end {
let [light, post] = km::lights(&f.code);
2. * light + post
} else {
width
};
let pane = if !wide { mid } else if j == 0. { v - 0.89 } else { a + 0.89 };
let blue_window = f.code == "Kn";
let [level, tall] = doorway::side_light(&f.code).unwrap_or([1.277, 0.916]);
let wy = b + level;
let porthole = f.code == "M" && end && width > 0.74;
let radius = if porthole { 0.359 } else if f.code == "K5" || airport { 0.112 } else if matches!(f.code.as_bytes(), [b'K', b'3' | b'4']) { 0.105 } else { 0.054 };
let mut bay = Bay { z0: a, z1: v, bottom: if f.code == "Kj" { b - 0.005 } else { b - 0.225 }, top: eave, single_pane: Some(single_pane), wy, ww: if porthole { 0.73 } else { width }, wh: if porthole { 0.73 } else { tall }, radius, outer: o, inner: i, skin: finish, color: if airport { rgb(0x171e26) } else if blue_window { SILLIM_BLUE } else if express && cab && j == 0. { EXPRESS_ORANGE } else { f.body }, inside: if ["G", "M"].contains(&&*f.code) { rgb(0xf0e6df) } else { rgb(0xe7e9e6) }, interior_finish: None, moulded_reveal: None, dark_frame: None, window_z: None, frame: None };
if f.code == "K1" && f.number == "5111" {
bay.single_pane = Some(false);
}
if f.code == "Ki" || f.code == "Kc" || f.code == "K3" {
bay.moulded_reveal = Some(true);
bay.radius = 0.103;
}
if matches!(&*f.code, "Kc" | "Kd" | "Kh") {
// The same bright moulding as around the lights of the doors.
bay.frame = Some(0.026);
bay.radius = 0.115;
}
// The crew side already reaches the first door.
let done = kl::long_light(&f.code) && cab && j == 0.;
if done {
} else if f.code == "Ko" {
if end {
panel(m, &Bay { ww: width, radius: 0.105, ..bay });
} else {
// Two independent fixed lights over each seven-place seat bank.
let ww = 1.65;
for s in SIDES {
panel(m, &Bay { z0: if s < 0. { a } else { mid }, z1: if s < 0. { mid } else { v }, window_z: Some(mid + s * (ww / 2. + 0.165)), ww, wh: 0.914, radius: 0.132, single_pane: Some(true), ..bay });
}
}
} else if twin && !end {
// Two lights with a post between them.
let [light, post] = km::lights(&f.code);
for s in SIDES {
panel(m, &Bay { z0: if s < 0. { a } else { mid }, z1: if s < 0. { mid } else { v }, window_z: Some(mid + s * (light + post) / 2.), ww: light, radius: 0.09, dark_frame: Some(true), ..bay });
}
} else if f.code == "Kk" && !end {
// Three fixed lights between the two doorway pockets on ART 105.
let pitch = (len - D - 0.16) / 3.;
for n in [-1., 0., 1.] {
let center = mid + n * pitch;
panel(m, &Bay { z0: if n == -1. { a } else { center - pitch / 2. }, z1: if n == 1. { v } else { center + pitch / 2. }, window_z: Some(center), ww: pitch - 0.295, wh: 0.85, wy: b + 1.27, radius: 0.13, ..bay });
rubber_rim(m, o, center, b + 1.27, pitch - 0.295);
}
} else if express && !end {
// The airport express has a continuous black surround, six real
// openings and an opaque pocket for each sliding door leaf.
let pocket = D / 2. + 0.053;
let step = (len - 2. * pocket) / 6.;
for k in js::range(0., 6.) {
let z0 = a + pocket + k * step;
panel(m, &Bay { z0, z1: z0 + step, ww: step - 0.042, radius: 0.038, dark_frame: Some(true), ..bay });
}
for z0 in [a, v - pocket] {
panel(m, &Bay { z0, z1: z0 + pocket, ww: 0., dark_frame: Some(true), ..bay });
}
} else {
if f.code == "Kj" {
// Black from the doors to the ends, down to just above the green line.
bay.wh = 1.135;
bay.wy = b + 1.2325;
bay.dark_frame = Some(true);
if end {
bay.ww = 0.435;
bay.window_z = if j == 0. { Some(if cab { a + 0.38 } else { a + 0.547 }) } else { None };
}
}
if f.code == "Kk" {
// Level with the lights of the doors: 61a-8y105.jpg.
bay.wh = 0.85;
bay.wy = b + 1.27;
bay.radius = 0.13;
bay.window_z = Some(pane);
rubber_rim(m, o, pane, b + 1.27, width);
}
if blue_window {
bay.radius = 0.092;
if end && (!cab || j > 0.) {
bay.ww = 0.415;
bay.window_z = if j == 0. { Some(a + 0.365) } else { Some(v - 0.365) };
}
}
if f.code == "Kj" && j == f.doors.len() as f64 {
// The black ends beside the door, and the rest up to the gangway is a plain
// white panel. https://2427junction.com/61a-8u101.jpg
let split = a + 0.9;
panel(m, &Bay { z1: split, ww: 0.6, window_z: Some(a + 0.45), dark_frame: Some(true), ..bay });
panel(m, &Bay { z0: split, ww: 0., window_z: None, dark_frame: None, ..bay });
} else {
panel(m, &Bay { dark_frame: Some(f.code == "Kb" || f.code == "Kj"), ..bay });
}
if f.code == "Kb" {
m.sheet(PAINT, BLACK_FRAME, &side_at(o + side * 0.002), a, b + 1.735, v, b + g.door_height, None);
}
if f.code == "K4" && width > 1.43 && !m.distant {
m.box_(TRIM, rgb(0x304043), [o - side * 0.013, wy, mid], [0.004, 0.849, 0.009]);
}
}
if open_end(&*f.code) {
automated_bay(m, f, o, a, v, j, reverse);
}
if f.code == "K5" {
woojin_side(m, f, side, a, v, j, width);
} else if airport {
airport_side(m, f, g, side, a, v, j, cab);
} else if f.code == "Kj" {
let [low, high] = super::automated::VAL_BLUE;
m.sheet(PAINT, rgb(0x17489f), &side_at(o + side * 0.006), a, low, v, high, None);
} else if !(done || f.code == "Kk" && end) {
stripe(m, f, o, a, v, cab);
}
if f.code == "K1" {
// 312014 retains pressed stainless panels. The Cube has smooth white sides.
korail_ribs(m, f, o, a, v);
if len > 2. && (j == 1. || j == 3.) {
m.sticker(DARK_GLYPH, PLACARD.ad[7], &side_at(o + side * 0.018), mid, b + 0.574, -side * 0.84, 0.244);
}
if cab && !reverse && len > 1.9 && j == 2. {
m.sticker(DARK_GLYPH, PLACARD.cab_number, &side_at(o + side * 0.021), mid + len * 0.28, b + 0.126, -side * 0.338, 0.106);
}
}
if f.code == "I" || f.code == "E" || f.code == "A" {
let S = side_at(o + side * 0.004);
let color = if f.code == "A" { rgb(0x85817f) } else { f.band };
for d in SIDES {
let start = if d > 0. { mid + width / 2. } else { v - len };
let stop = if d > 0. { v } else { mid - width / 2. };
m.sheet(PAINT, color, &S, start, wy - 0.455, stop, wy + 0.455, None);
if f.code == "A" && stop - start > 0.22 {
for h in js::range(0., 4.) {
let line = side_at(o + side * 0.006);
let t = if d > 0. { stop } else { start };
let y = wy + 0.346 - h * 0.115;
m.sheet(PAINT, f.accent, &line, t, y, t - d * (stop - start) * (0.96 - 0.159 * h), y + 0.068, None);
}
}
}
}
if len > 0.42 {
m.box_(RAIL, rgb(0xb9bfc0), [i - side * 0.002, b + 0.054, mid], [0.014, 0.108, len]);
m.box_(RUBBER, rgb(0x635f5d), [i - side * 0.012, b + 0.011, mid], [0.012, 0.018, len]);
}
if width > 0.4 && f.code != "Ko" && !(express && !end) {
m.box_(RAIL, rgb(0xd5dbdb), [i - side * 0.008, if f.code == "Kj" { b + 0.64 } else { wy - 0.482 }, pane], [0.039, 0.025, width + 0.057]);
if m.detailed {
if !end && cabin.is_none() && f.code != "K5" {
m.sticker(STICKER, PLACARD.ad[((j + (if side < 0. { 1. } else { 3. })) % 8.) as usize], &side_at(i - side * 0.004), v - 0.275, wy - 0.089, side * 0.258, 0.128);
}
if j == 1. && cabin.is_some() {
let y = wy - 0.027;
m.ring(RAIL, rgb(0xb6bbbd), &side_at(i - side * 0.008), v - 0.44, y, 0.493, 0.331, 0.009, 0.008);
m.sticker(STICKER, PLACARD.map, &side_at(i - side * 0.006), v - 0.44, y, side * 0.478, 0.315);
} else if j == 1. && f.code != "K5" {
m.sticker(STICKER, PLACARD.map, &side_at(i - side * 0.004), a + 0.24, wy + 0.11, side * 0.32, 0.219);
}
// Line 3's rear-left bay has either seats or a wheelchair space.
// Its notice is attached to the removable fittings.
if end && !(f.code == "K3" && j == f.doors.len() as f64 && side < 0.) {
let label = if cabin.is_some() { PLACARD.access_bar } else { PLACARD.access };
m.sticker(STICKER, label, &side_at(i - side * 0.006), pane, wy + 0.08, side * (if cabin.is_some() { 0.476 } else { 0.327 }), if cabin.is_some() { 0.105 } else { 0.171 });
}
}
}
if generic_signs && (j == 1. || (!cab && j == 2.)) {
let y = eave - 0.232;
m.box_(RUBBER, rgb(0x172329), [o + side * 0.007, y, mid], [0.015, 0.185, 0.738]);
m.sticker(INK, PLACARD.destination, &side_at(o + side * 0.017), mid, y, -side * 0.651, 0.159);
}
if generic_signs && !matches!(f.code.as_bytes(), [b'K', b'c' | b'f' | b'h']) && j == 1. {
// Small vitreous-enamel ownership plate alongside the destination LED.
let z = mid + 0.642;
let y = eave - 0.26;
m.box_(TRIM, rgb(0x60686b), [o + side * 0.006, y, z], [0.013, 0.129, 0.378]);
m.sticker(INK, PLACARD.operator, &side_at(o + side * 0.014), z, y, -side * 0.359, 0.117);
}
if generic_signs && f.code != "K1" && f.code != "Kc" && f.code != "Kd" && j == 1. && m.detailed {
m.sticker(if f.code == "G" { GLYPH } else { INK }, PLACARD.number, &side_at(o + side * 0.005), mid, b + 0.195, -side * 0.415, 0.14);
}
if j < f.doors.len() as f64 {
car_door(m, f, g, side, f.doors[j as usize], j, reverse, cab);
}
}
roof_bands(m, f, o, g.shoulder, back, eave, if cab { Some(cab_back) } else { None });
if f.code == "K1" && f.number != "312025" {
let start = if cab { front + 0.528 } else { front };
for y in [eave - 0.344, eave - 0.082] {
m.box_(ALLOY, rgb(0xbfc1bf), [o + side * 0.005, y, (start + back) / 2.], [0.014, 0.021, back - start]);
}
}
let full = g.shoulder;
if f.code == "Kk" {
// Blue below the floor, along the whole car.
m.sheet(PAINT, rgb(0x195ca6), &side_at(o + side * 0.005), full, b - 0.223, back, b - 0.004, None);
}
if f.code == "Km" {
km::side_marks(m, f, o, reverse);
continue;
}
m.box_(TRIM, rgb(0x737c82), [o - side * 0.008, if f.code == "Kj" { b - 0.012 } else { b - 0.222 }, (full + back) / 2.], [0.024, 0.023, back - full]);
m.box_(CHROME, rgb(0xcad2d4), [o + side * 0.005, eave - 0.013, (full + back) / 2.], [0.013, 0.024, back - full]);
for z in f.doors.iter().copied() {
m.box_(TRIM, rgb(0x55595c), [o + side * 0.009, eave - 0.191, z + 0.915], [0.019, 0.133, 0.077]);
m.box_(if reverse { REAR_LAMP } else { DOOR_LAMP }, rgb(0x8c2424), [o + side * 0.025, eave - 0.167, z + 0.915], [0.021, 0.059, 0.042]);
}
}
}

pub fn roof(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
let eave = g.eave;
let half = g.half;
let front = g.front;
let back = g.back;
let ceiling = g.ceiling;
let color = if f.code == "G" { rgb(0xa52c29) } else if f.code == "M" { rgb(0xd41424) } else if "E".contains(&*f.code) { rgb(0xa09a94) } else { tint(f.body, 0.76) };
let crown = f.height - eave;
let soffit = ceiling - (if f.code == "K5" || f.code == "K6" { 0.019 } else { 0.087 });
let cap = |a: f64, z: f64| [half * js::sin(a), eave + crown * js::pow(js::max(0., js::cos(a)), 0.58), z];
// The cove stays inside a nose that narrows.
let panels = panels_start(f, g);
let cove = js::max(panels, g.shoulder - 0.3);
let start = g.shoulder + if f.code == "Kj" && g.shoulder > front { super::automated::VAL_BROW } else { 0. };
m.patch(painted(f), color, &(|u: f64, v: f64| cap((u - 0.5) * js::PI, mix(start, back, v))), if m.detailed { 32. } else { 14. }, 1.);
m.box_(LINING, rgb(0xe7e6e0), [0., ceiling + 0.016, (panels + back) / 2.], [(half - 0.24) * 2., 0.038, back - panels]);
for sign in SIDES {
let p = [[sign * (half - 0.116), eave - 0.006, cove], [sign * (half - 0.193), soffit, cove], [sign * (half - 0.366), ceiling, cove]];
m.loft(LINING, rgb(0xd5d5d1), &p, &p.iter().copied().map(|[x, y, _]| [x, y, back]).collect::<Vec<_>>(), false);
if m.detailed {
for z in js::upto(g.shoulder + 1.21, back - 0.62, 1.62) {
m.box_(TRIM, rgb(0x69686a), [sign * js::min(0.69, half - 0.423), f.height - 0.014, z], [0.771, 0.017, 0.032]);
}
}
}
}
