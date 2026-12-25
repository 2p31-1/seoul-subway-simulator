//! Small things of the platforms that photographs show and the station files
//! did not have. The stations ask here whether to place them.

use super::super::platform_korail::{self as kit, Kind};
use super::super::{Frame, Mat};
use super::*;
use crate::material::mat;
use crate::scene::stations::canopies::vendors;
use crate::scene::stations::platform_furniture::litter_basket;
use crate::material::WEB_LOOK;

/// Telephones with the red plate on the platform posts. Hoegi, Line 1.
pub(crate) fn phones(stop: &str) -> bool {
    !bare() && stop == "123"
}
/// Drink machines against the platform walls, and how far from the middle.
/// Ichon, Line 4: a green and a yellow one side by side. The distance is
/// chosen to keep clear of the seats and the hydrant, not measured.
pub(crate) fn machines(line: &str, stop: &str) -> Option<([u32; 2], f64)> {
    (!bare() && line == "K4" && stop == "430").then_some(([0x1f6a3e, 0xd9cf6a], 60.))
}
fn bare() -> bool {
    #[cfg(test)]
    return super::super::BARE.get();
    #[cfg(not(test))]
    false
}

/// What the columns and the edges of a Korail platform carry. Which things
/// are there was seen in photographs (props.md). No photograph tells which
/// column it is, so the distances are estimates, as are those between the
/// cameras. Metres from the stairs in the direction of the first course, so
/// that trains of both directions find the same column.
#[derive(Clone, Copy, Default)]
pub(super) struct Fit {
    pub phones: &'static [f64],
    /// Red plates on each side of the column instead of on one.
    double: bool,
    pub hydrants: &'static [f64],
    /// Extinguishers at the foot of the column.
    pub bottles: &'static [f64],
    pub baskets: &'static [f64],
    pub cameras: bool,
}
pub(super) fn fit(line: &str, stop: &str) -> Option<Fit> {
    if bare() {
        return None;
    }
    let none = Fit::default();
    let line = match line {
        "KfG" => "Kf",
        "K1S" | "K1D" | "K1G" => "K1",
        _ => line,
    };
    Some(match (line, stop) {
        ("Kc", "K111") => Fit { phones: &[18.], baskets: &[18.], cameras: true, ..none },
        ("Kc", "K112") => Fit { baskets: &[33.], ..none },
        ("Kc" | "Kf", "K117") => Fit { hydrants: &[-40., 40.], ..none },
        ("Kc" | "Kf", "K118") => Fit { phones: &[-18., 18.], double: true, baskets: &[-33., 33.], ..none },
        ("Kc" | "Kf", "K119") => Fit { cameras: true, ..none },
        ("Kc", "K120") => Fit { phones: &[18.], hydrants: &[18.], bottles: &[18.], cameras: true, ..none },
        ("Kf", "K120") => Fit { phones: &[45.], bottles: &[45.], baskets: &[-45.], cameras: true, ..none },
        ("Kc" | "Kf", "K121") => Fit { phones: &[18.], baskets: &[33.], ..none },
        ("Kc", "K126") => Fit { phones: &[18.], bottles: &[33.], baskets: &[-33.], ..none },
        ("Kd", "K210") => Fit { phones: &[-18.], hydrants: &[18.], cameras: true, ..none },
        ("K1", "135") => Fit { phones: &[33.], ..none },
        ("K1", "136") => Fit { baskets: &[-33., 33.], ..none },
        ("K1", "137") => Fit { phones: &[33.], baskets: &[-33.], ..none },
        ("K1", "138") => Fit { phones: &[33.], bottles: &[33.], baskets: &[-33.], ..none },
        ("K1", "139") => Fit { bottles: &[33.], baskets: &[33.], ..none },
        ("K1", "140") => Fit { baskets: &[-33., 33.], ..none },
        ("K1", "P144") => Fit { bottles: &[33.], ..none },
        ("K1", "P147") => Fit { phones: &[33.], bottles: &[33.], ..none },
        ("K1", "119") => Fit { bottles: &[33.], baskets: &[-33.], ..none },
        ("K1", "123") => Fit { bottles: &[-33., 33.], ..none },
        _ => return None,
    })
}
/// Paint of the machines between two columns, seen in photographs. The Line 1
/// stations repeat a dark coffee machine beside a pale one. Where only one was
/// seen, only one stands.
pub(crate) fn vending(line: &str, stop: &str) -> Option<&'static [u32]> {
    const COFFEE: u32 = 0x3b4044;
    const PALE: u32 = 0xe4e6e4;
    const GREY: u32 = 0xb4b8bb;
    const ORANGE: u32 = 0xd0662a;
    match (line, stop) {
        _ if bare() => None,
        ("Kd", "K210") => Some(&[PALE, COFFEE]),
        ("Kd", "K209") => Some(&[0xc9d94a, GREY]),
        ("Kc", "K111") => Some(&[PALE, GREY]),
        (l, "135") if l.starts_with("K1") => Some(&[GREY, PALE]),
        (l, "136" | "137" | "138" | "119") if l.starts_with("K1") => Some(&[COFFEE, PALE]),
        // Yeongdeungpo #2965 and #38185, Sindorim #39576, Guro #30590.
        (l, "139") if l.starts_with("K1") => Some(&[0x222426, COFFEE]),
        (l, "140") if l.starts_with("K1") => Some(&[PALE, ORANGE]),
        (l, "141") if l.starts_with("K1") => Some(&[ORANGE]),
        (l, "P144" | "P147") if l.starts_with("K1") => Some(&[PALE, COFFEE]),
        _ => None,
    }
}
/// The machines of a station file with a row of its own, `s` the side they
/// face. False if the station has none.
pub(crate) fn machine_row(b: &Batch, stop: &str, d: f64, x: f64, s: f64, floor: f64) -> bool {
    let Some(paint) = vending(&b.course.line.code, stop) else { return false };
    placed("vending", d, x);
    vendors(b, d, x, floor, s, paint, false);
    true
}

#[cfg(test)]
thread_local! {
    /// What was placed: its name, metres along and across the line.
    pub(crate) static PLACED: std::cell::RefCell<Vec<(&'static str, f64, f64)>> = const { std::cell::RefCell::new(vec![]) };
}
fn placed(_name: &'static str, _d: f64, _x: f64) {
    #[cfg(test)]
    PLACED.with_borrow_mut(|p| p.push((_name, _d, _x)));
}

pub(crate) struct Column {
    pub d: f64,
    pub x: f64,
    /// Radius, or half the width of a square one.
    pub r: f64,
    pub floor: f64,
    pub access: f64,
    /// Distance between the columns.
    pub pitch: f64,
}
/// The sides of a column have the name boards, so all this is on the faces
/// that look along the platform.
pub(crate) fn column(b: &Batch, stop: &str, at: &Column) {
    let c = &b.course;
    let Some(fit) = fit(&c.line.code, stop) else { return };
    let here = |places: &[f64]| {
        let u = (at.d - at.access) * c.dir;
        places.iter().any(|p| u - p >= -at.pitch / 2. && u - p < at.pitch / 2.)
    };
    // A frame on the face towards the end of the first course, or its opposite.
    let face = |way: f64| {
        let s = way * c.dir;
        let yaw = b.frame(at.d).yaw + if s > 0. { js::PI } else { 0. };
        (b.coord(at.d + s * at.r, at.x, at.floor), yaw)
    };
    if here(fit.phones) {
        placed("phone", at.d, at.x);
        let (p, yaw) = face(1.);
        add_detail(b, p, "Platform telephone", |b, _| {
            telephone(&Frame::new(b, p, yaw), at.r, fit.double, matches!(stop, "138" | "K126"))
        });
    }
    if here(fit.hydrants) {
        placed("hydrant", at.d, at.x);
        let (p, yaw) = face(-1.);
        add_detail(b, p, "Platform hydrant", |b, _| hydrant(&Frame::new(b, p, yaw)));
    }
    if here(fit.bottles) {
        placed("bottle", at.d, at.x);
        // Beside the hydrant if there is one. At Anyang it hangs on the column.
        let beside = here(fit.hydrants);
        let (p, yaw) = face(if beside { -1. } else { 1. });
        let hung = if stop == "P147" { 0.4 } else { 0. };
        add_detail(b, p, "Platform extinguisher", |b, lod| {
            let f = Frame::new(b, p, yaw);
            let x = if beside { 0.56 } else { 0. };
            kit::model(b, f.at(x, hung, 0.15), yaw, 0, lod, Kind::Extinguisher);
            if !beside {
                f.block(x, 1.05, 0.008, 0.2, 0.28, 0.01, 0xc0272d);
            }
        });
    }
    if here(fit.baskets) {
        placed("basket", at.d, at.x);
        let (p, _) = face(-1.);
        let d = at.d - c.dir * (at.r + 0.3);
        add_detail(b, p, "Platform basket", |b, _| litter_basket(b, d, at.x, at.floor, false));
    }
}
/// Baskets that stand against the outer wall or fence instead of a column:
/// Hannam (#39948), Cheongnyangni (#35378) and Yangwon (#37850).
pub(super) fn walled(line: &str, stop: &str) -> bool {
    !bare() && matches!((line, stop), ("Kc", "K113" | "K117" | "K122") | ("Kf" | "KfG", "K117"))
}
/// `wall` is the inner face of the wall and `s` the side it is on.
pub(crate) fn wall_basket(b: &Batch, stop: &str, d: f64, wall: f64, s: f64, floor: f64) {
    if !walled(&b.course.line.code, stop) {
        return;
    }
    placed("basket", d, wall);
    let x = wall - s * 0.42;
    add_detail(b, b.coord(d, x, floor), "Platform basket", |b, _| litter_basket(b, d, x, floor, false));
}
/// A pale case at the height of a hand and, above people, red plates that
/// stand out from the column.
fn telephone(f: &Frame<'_>, r: f64, double: bool, orange: bool) {
    if orange {
        // Singil (#24458) and Deokso (#18586): an intercom with a green button.
        f.block(0., 1.2, 0.05, 0.3, 0.5, 0.1, 0xe0691f);
        f.block(0., 1.39, 0.102, 0.26, 0.07, 0.006, 0xf1f0ea);
        f.block(0., 1.24, 0.102, 0.16, 0.12, 0.006, 0x34383a);
        f.block(0., 1.07, 0.108, 0.07, 0.07, 0.018, 0x2f9a55);
    } else {
        f.block(0., 1.42, 0.08, 0.26, 0.42, 0.16, 0xd9dcdb);
        f.block(0.05, 1.44, 0.165, 0.08, 0.24, 0.03, 0x2a2d30);
    }
    f.block(0., 1.74, 0.012, 0.24, 0.12, 0.012, 0xb52534);
    let plate = mat("phone-plate");
    let back = Frame::new(f.batch, f.at(0., 0., -2. * r), f.yaw + js::PI);
    for s in if double { &[-1., 1.][..] } else { &[1.] } {
        let x = s * (r + 0.24);
        f.block(s * (r + 0.03), 2.52, -r, 0.08, 0.05, 0.03, 0x8d9295);
        f.block(x, 2.52, -r, 0.36, 0.36, 0.03, 0xb52534);
        f.panel(plate, x, 2.52, -r + 0.019, 0.35, 0.35, 0xffffff);
        back.panel(plate, -x, 2.52, -r + 0.019, 0.35, 0.35, 0xffffff);
    }
}
/// Stainless case, 0.74 × 1.62 m as on the walls (wall_safety.rs), 0.25 m
/// deep, est.
fn hydrant(f: &Frame<'_>) {
    let p = f.at(0., 0.98, 0.125);
    f.batch.block(Mat::STEEL, p.x, p.y, p.z, 0.74, 1.62, 0.25, 0xa3a6a5, f.yaw);
    f.block(0., 0.085, 0.12, 0.70, 0.17, 0.22, 0x6d7171);
    for y in [1.785, 1.2, 0.178] {
        f.block(0., y, 0.25, 0.70, 0.008, 0.004, 0x4c4f4f);
    }
    for x in [-0.35, 0.35] {
        f.block(x, 0.98, 0.25, 0.008, 1.6, 0.004, 0x4c4f4f);
    }
    f.block(-0.06, 1.46, 0.262, 0.13, 0.13, 0.024, 0xb3201f);
    f.block(0.14, 1.5, 0.262, 0.07, 0.05, 0.024, 0xc9322c);
    f.block(0., 1.68, 0.251, 0.24, 0.05, 0.004, 0xe9e6e0);
    // The plates are painted for the app only.
    if !WEB_LOOK {
        f.panel(mat("hydrant-name"), 0., 0.72, 0.254, 0.14, 0.455, 0xffffff);
    }
}

/// From the edge to the pole of a camera, the height of the lens over the
/// platform and the distance between two of them, est.
const INSET: f64 = 0.9;
const LENS: f64 = 2.95;
const APART: f64 = 25.;
pub(crate) struct Edges {
    pub from: f64,
    pub to: f64,
    pub left: f64,
    pub right: f64,
    /// The side with a wall or a fence instead of a track, or 0.
    pub fence: f64,
    pub access: f64,
    pub floor: f64,
}
/// Cameras on bent poles above both edges, looking away from the stairs.
/// `soffit` is the underside of the roof. Called once for each platform.
pub(crate) fn cameras(b: &Batch, stop: &str, e: &Edges, soffit: impl Fn(f64) -> f64) {
    let c = &b.course;
    if !fit(&c.line.code, stop).is_some_and(|f| f.cameras) {
        return;
    }
    for (k, edge) in [(-1., e.left), (1., e.right)] {
        if e.fence == k {
            continue;
        }
        let x = edge - k * INSET;
        let top = soffit(x);
        // Without a roof nothing would carry them.
        if top < e.floor + LENS + 0.3 {
            continue;
        }
        for n in -4..4 {
            let u = (f64::from(n) + 0.5) * APART;
            let d = e.access + c.dir * u;
            if d > e.from + 2. && d < e.to - 2. {
                placed("camera", d, x);
                camera(b, d, x, e.floor + LENS, top, c.dir * js::sign(u));
            }
        }
    }
}
/// The pole comes down from the roof, bends and carries a box camera, as at
/// Hoegi. Sizes are estimates.
fn camera(b: &Batch, d: f64, x: f64, y: f64, top: f64, way: f64) {
    add_detail(b, b.coord(d, x, y), "Platform camera", |b, _| {
        let at = |s: f64, y: f64| b.coord(d + way * s, x, y);
        let pole = |a: Vector3, z: Vector3| b.rod(Mat::PAINT, a, z, 0.024, 0xd9dad6, 0.);
        pole(at(-0.32, top), at(-0.32, y - 0.08));
        pole(at(-0.32, y - 0.08), at(-0.24, y - 0.15));
        pole(at(-0.24, y - 0.15), at(0., y - 0.15));
        pole(at(0., y - 0.15), at(0., y));
        b.rod(Mat::PAINT, at(-0.17, y + 0.09), at(0.17, y + 0.03), 0.055, 0xdededa, 0.);
        b.rod(Mat::PAINT, at(-0.19, y + 0.14), at(0.21, y + 0.07), 0.03, 0xe8e8e4, 0.);
        b.rod(Mat::RUBBER, at(0.17, y + 0.03), at(0.18, y + 0.028), 0.042, 0x17191c, 0.);
    });
}

/// A railing right across the end of a platform instead of the plain bars:
/// rounded frames of steel tube with upright bars, a door and a white plate.
/// Seen at Oksu (#655, #47553), Jungnang (#30435) and Deokso (#31438), whose
/// door has no plate. At Donong (#4521) only the plate is certain. Heights and
/// widths are estimates. `way` points from the platform to its end along d.
pub(crate) fn end_gate(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) -> bool {
    let (door, plate) = match stop {
        _ if bare() => return false,
        "K114" | "K119" => (true, true),
        "K126" => (true, false),
        "K124" => (false, true),
        _ => return false,
    };
    placed("gate", d, (left + right) / 2.);
    let w = right - left - 0.1;
    let from = left + 0.05;
    let doorway = if door { 0.8 } else { 0. };
    let wide = (w - doorway) * 0.6;
    let mut spans = vec![[from, from + wide]];
    if door {
        spans.push([from + wide, from + wide + doorway]);
    }
    spans.push([from + wide + doorway, from + w]);
    for [p, q] in &spans {
        let [p, q] = [p + 0.03, q - 0.03];
        for y in [1.15, 1.03, 0.12] {
            b.box_(Mat::STEEL, d, (p + q) / 2., floor + y, q - p, 0.05, 0.05, 0xb4b9bb);
        }
        for x in [p, q] {
            b.pole(Mat::STEEL, d, x, floor + 0.575, 0.025, 1.15, 0xb4b9bb);
        }
        let n = js::ceil((q - p) / 0.14);
        for i in js::upto(1., n, 1.) {
            b.pole(Mat::STEEL, d, p + (q - p) * i / n, floor + 0.575, 0.011, 0.91, 0xb4b9bb);
        }
    }
    if door {
        let x = spans[1][1] - 0.1;
        b.box_(Mat::STEEL, d - way * 0.04, x, floor + 0.9, 0.12, 0.16, 0.05, 0x7d8386);
        for y in [0.3, 0.9] {
            b.pole(Mat::STEEL, d, spans[1][0], floor + y, 0.034, 0.12, 0x8a8f92);
        }
    }
    if plate {
        let [p, q] = spans[spans.len() - 1];
        let (x, wide) = ((p + q) / 2., js::min(0.9, q - p - 0.2));
        let high = wide * 0.7 / 0.9;
        b.box_(Mat::PAINT, d - way * 0.04, x, floor + 0.68, wide, high, 0.012, 0xf1f1ee);
        if !WEB_LOOK {
            let yaw = if way > 0. { 0. } else { js::PI };
            b.face(mat("no-entry"), d - way * 0.049, x, floor + 0.68, wide, high, yaw, 0xffffff, 0.);
        }
    }
    true
}
