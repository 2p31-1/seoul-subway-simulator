//! `src/scene/goldline-tunnel.ts`.
//!
//! Gimpo Goldline. The rear-cab ride ptJN14apaVc shows one twin-track vault
//! all the way from Gurae to Gimpo Airport, opening into a box with piers just
//! before each station, and a plain box between Yangchon and Gurae. A raised
//! walkway with a baluster railing runs between the roads. Heights, spacings
//! and the lengths of the boxes are read off the frames and are estimates.
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::seoul_tunnel::{COMMON, TunnelShape, seoul_tunnel, tunnel_profile};
use super::turnout::{junction, rail_centre};
use super::way::{gap_at, proportions};
use crate::course::{Course, Platform};
use crate::geom::{Extrude, ExtrudeGeometry, Geometry, Shape};
use crate::js::{self, PI};
use crate::material::{Blending, Mat, Material, mat};
use std::sync::{Arc, OnceLock};

const SPRING: f64 = 2.35;
const RISE: f64 = 3.3;
/// Boxes reach this far from a station centre.
const REACH: f64 = 52.;
const DECK: f64 = 0.83;
const HALF_DECK: f64 = 0.3;
const RAIL: f64 = 1.2;
/// The walkway stops for the crossovers, as fractions between two stations.
const BREAKS: [(&str, &str, [f64; 2]); 2] = [("G106", "G107", [0.765, 0.805]), ("G108", "G109", [0.945, 0.985])];

/// The wall lamps light the whole lining evenly. The scene has only a few real
/// lights, so their spill is a thin additive skin just inside the concrete.
const SPILL: Mat = mat("goldline-spill");

pub fn goldline_slab(c: &Course) -> bool {
    c.line.code == "Km"
}
/// Gurae has a longer box on the Yangchon side and another over its turnouts
/// on the Masan side.
fn boxed(c: &Course, s: &Platform, side: f64) -> f64 {
    if s.stop.code != "G101" {
        REACH
    } else if side * c.dir > 0. {
        165.
    } else {
        240.
    }
}
fn place(c: &Course, code: &str) -> Option<f64> {
    c.stations.iter().find(|s| &*s.stop.code == code).map(|s| s.d)
}
fn crossovers(c: &Course) -> impl Iterator<Item = [f64; 2]> {
    BREAKS.iter().filter_map(|(from, to, cut)| {
        let (p, q) = (place(c, from)?, place(c, to)?);
        let [u, v] = cut.map(|u| p + (q - p) * u);
        Some([js::min(u, v), js::max(u, v)])
    })
}
fn walk(c: &Course, d: f64) -> bool {
    !crossovers(c).any(|[p, q]| d > p && d < q)
}
/// Distances at which the lining changes between vault and box.
pub fn goldline_cuts(c: &Course) -> Vec<f64> {
    if c.line.code != "Km" {
        return vec![];
    }
    let boxes = c.stations.iter().filter(|s| s.stop.code != "G100");
    boxes.flat_map(|s| [s.d - boxed(c, s, -1.), s.d + boxed(c, s, 1.)]).filter(|&d| d > 0. && d < c.length).collect()
}
/// Every place where a section has to start or end.
pub fn goldline_splits(c: &Course) -> Vec<f64> {
    let mut out = goldline_cuts(c);
    if c.line.code == "Km" {
        out.extend(crossovers(c).flatten());
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoldlineShape {
    Vault,
    Piers,
    Box,
}
pub fn goldline_shape(c: &Course, d: f64) -> GoldlineShape {
    let st = c.nearest(d);
    if st.stop.code != "G100" && js::abs(d - st.d) < boxed(c, st, d - st.d) {
        return GoldlineShape::Piers;
    }
    match (place(c, "G100"), place(c, "G101")) {
        (Some(first), Some(second)) if (d - second) * (first - second) > 0. => GoldlineShape::Box,
        _ => GoldlineShape::Vault,
    }
}
/// Which side of its track the power rail is on. It runs along the wall and
/// changes to the middle where a platform takes that place (frames 60488, 60492
/// and 60544).
pub fn goldline_power(c: &Course, d: f64, second: bool) -> f64 {
    let st = c.nearest(d);
    let platform = st.layout.as_deref() != Some("island") && (goldline_shape(c, d) == GoldlineShape::Piers || js::abs(d - st.d) < st.half + 20.);
    if second == platform { -1. } else { 1. }
}
/// The link from the Gimpo Airport road to the Yangchon road, seen in frames
/// 60504 and 60626. It leaves the first on the Yangchon side of the break.
fn link(b: &Batch, a: f64, z: f64, p: f64, q: f64) {
    let c = &*b.course;
    let half = 24.;
    let mid = (p + q) / 2.;
    let (start, end) = (mid - c.dir * half, mid + c.dir * half);
    let main = |d: f64| if c.dir > 0. { 0. } else { gap_at(c, d) };
    let other = |d: f64| gap_at(c, d) - main(d);
    let axis = |d: f64| {
        let t = js::min(1., js::max(0., (d - start) / (end - start)));
        main(d) + (other(d) - main(d)) * t * t * (3. - 2. * t)
    };
    let (low, high) = (mid - half, mid + half);
    let w = rail_centre(c.line.train.gauge);
    if start >= a && start < z {
        junction(b, start, end, &main, &axis);
    }
    if end >= a && end < z {
        junction(b, end, start, &other, &axis);
    }
    // The blades take over where the heads would run into the main rails.
    let (from, to) = (js::max(a, low + 4.), js::min(z, high - 4.));
    if to > from {
        for x in [-w, w] {
            let foot = [P(x - 0.061, -0.157), P(x - 0.031, -0.09), P(x - 0.031, -0.02), P(x + 0.031, -0.02), P(x + 0.031, -0.09), P(x + 0.061, -0.157)];
            let head = [P(x - 0.034, -0.02), P(x - 0.033, -0.002), P(x + 0.033, -0.002), P(x + 0.034, -0.02)];
            let along = Sweep { shift: Some(&axis), banked: true, ..Sweep::default() };
            b.sweep_with(Mat::STEEL, from, to, &foot, 0x86563b, 1., 1., along);
            b.sweep_with(Mat::CHROME, from, to, &head, 0xb5aca0, 1., 1., along);
        }
    }
    // Timber bearers lie across the slab under the whole link.
    for d in js::upto(js::ceil(js::max(a, low) / 0.625) * 0.625, js::min(z, high), 0.625) {
        let x = axis(d);
        let near = if js::abs(x - main(d)) < js::abs(x - other(d)) { main(d) } else { other(d) };
        b.box_(Mat::SLEEPER, d, (x + near) / 2., -0.263, js::abs(x - near) + 2.4, 0.23, 0.24, 0x6d5a49);
    }
}
fn vault_profile(wall: f64) -> Vec<ProfilePoint> {
    let mut line = vec![P3(-wall, -0.4, 0.55)];
    line.extend((0..=24).map(|i| {
        let t = PI * i as f64 / 24.;
        P3(-wall * js::cos(t), SPRING + RISE * js::sin(t), 0.94 + 0.06 * js::cos(t * 4.))
    }));
    line.push(P3(wall, -0.4, 0.55));
    line
}
fn repeat(a: f64, z: f64, pitch: f64, offset: f64, draw: impl Fn(f64)) {
    let mut i = ((a - offset) / pitch).ceil();
    while i * pitch + offset < z - 1e-5 {
        draw(i * pitch + offset);
        i += 1.;
    }
}

static COLLAR: OnceLock<Arc<Geometry>> = OnceLock::new();
/// The end wall that closes the corners between a box and the vault.
pub fn goldline_portal(b: &Batch, d: f64) {
    let c = &*b.course;
    let centre = gap_at(c, d) / 2.;
    let dim = proportions(c);
    // Drawn at the scale of the box, so only the width is stretched.
    let collar = COLLAR.get_or_init(|| {
        let top = dim.roof + 0.12;
        let mut face = Shape::new();
        face.move_to(-1., SPRING);
        for i in 1..=32 {
            let t = PI * i as f64 / 32.;
            face.line_to(-js::cos(t), SPRING + RISE * js::sin(t));
        }
        face.line_to(1., top);
        face.line_to(-1., top);
        face.close_path();
        Arc::new(ExtrudeGeometry(&face, Extrude { depth: 0.3, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.15))
    });
    b.place(collar, Mat::CEMENT, d, centre, 0., centre + dim.side, 1., 1., 0x9a9b93);
}

pub fn goldline_tunnel(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let shape = goldline_shape(c, (a + z) / 2.);
    if shape == GoldlineShape::Piers {
        seoul_tunnel(b, a, z, false);
        return;
    }
    let dim = proportions(c);
    let (side, roof) = (dim.side, dim.roof);
    let centre = |d: f64| gap_at(c, d) / 2.;
    let half = |d: f64| side + centre(d);
    let width = |d: f64| half(d) / side;
    // Frames 60626 and 9092 show the lamps 7 to 8 m apart, 60404 rather more.
    let pitch = 9.;
    let light = |d: f64, _: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / pitch);
        (0.78 + 0.42 * pool * pool) * (0.7 + 0.3 * js::min(1., js::max(0., y) / 1.5))
    };
    let glow = |d: f64, _: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / pitch);
        (0.42 + 0.5 * pool * pool) * (0.45 + 0.55 * js::min(1., js::max(0., y) / 2.4))
    };
    let vault = shape == GoldlineShape::Vault;
    let profile = if vault { vault_profile(side) } else { tunnel_profile(TunnelShape::Box, side, roof, 0., &COMMON) };
    let lit = Sweep { shift: Some(&centre), lum: Some(&light), ..Sweep::default() };
    let plain = Sweep { shift: Some(&centre), ..Sweep::default() };
    b.sweep_with(Mat::LINER, a, z, &profile, 0xaec4b9, 4.8, 1.5, Sweep { stretch: Some(&width), ..lit });
    if !b.kit.has(SPILL) {
        let map = b.kit.material(Mat::LINER).map.clone();
        b.kit.set("goldline-spill", Material { map, transparent: true, depth_write: false, blending: Blending::Additive, ..Material::basic() });
    }
    let skin = 0.985;
    let inner: Vec<_> = profile.iter().map(|&[x, y, _]| P(x * skin, if y > SPRING { SPRING + (y - SPRING) * skin } else { y })).collect();
    let shine = Sweep { shift: Some(&centre), lum: Some(&glow), stretch: Some(&width), ..Sweep::default() };
    b.sweep_with(SPILL, a, z, &inner, 0xcfe3d6, 4.8, 3.5, shine);
    b.sweep_with(Mat::BED, a, z, &[P(-side, -0.38), P(side, -0.38)], 0x4c4d4d, 3., 1.5, Sweep { stretch: Some(&width), ..plain });
    // Lining joints of the travelling formwork.
    if vault {
        let line = vault_profile(side);
        repeat(a, z, 10., 0., |d| {
            let (w, m) = (width(d), centre(d));
            for i in (1..line.len()).step_by(2) {
                let (p, q) = (line[i - 1], line[(i + 1).min(line.len() - 1)]);
                b.rod(Mat::RUBBER, b.coord(d, m + p[0] * w, p[1]), b.coord(d, m + q[0] * w, q[1]), 0.014, 0x5b5c57, 0.);
            }
        });
    }
    // Raised walkway between the roads, low enough to step onto from a car.
    if walk(c, (a + z) / 2.) {
        let deck = [
            P3(-HALF_DECK, DECK - 0.13, 0.6),
            P(-HALF_DECK, DECK),
            P(HALF_DECK, DECK),
            P3(HALF_DECK, DECK - 0.13, 0.6),
            P3(-HALF_DECK, DECK - 0.13, 0.4),
        ];
        b.sweep_with(Mat::CEMENT, a, z, &deck, 0x8f918c, 2., 1.5, lit);
        for s in [-1., 1.] {
            let (l, r) = (s * HALF_DECK - 0.02, s * HALF_DECK + 0.02);
            let kerb = [P(l, DECK - 0.1), P(l, DECK + 0.025), P(r, DECK + 0.025), P(r, DECK - 0.1)];
            b.sweep_with(Mat::STEEL, a, z, &kerb, 0xa9acab, 1., 3., plain);
        }
        repeat(a, z, 2., 0., |d| {
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, d, centre(d) + s * (HALF_DECK - 0.05), (DECK - 0.51) / 2., 0.07, DECK + 0.25, 0.07, 0xa09f9b);
            }
        });
        let (low, high) = (DECK + RAIL - 0.05, DECK + RAIL);
        let rail = [P(-0.035, low), P(-0.035, high), P(0.035, high), P(0.035, low), P(-0.035, low)];
        b.sweep_with(Mat::STEEL, a, z, &rail, 0xb4b6b3, 1., 3., plain);
        repeat(a, z, 0.8, 0., |d| b.box_(Mat::STEEL, d, centre(d), DECK + RAIL / 2., 0.05, RAIL, 0.07, 0xb4b6b3));
    }
    for [p, q] in crossovers(c) {
        link(b, a, z, p, q);
    }
    for s in [-1., 1.] {
        let edge = |d: f64| centre(d) + s * half(d);
        let x = -s;
        let lit = Sweep { shift: Some(&edge), lum: Some(&light), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &[P(0., 0.12), P(x * 0.62, 0.12), P(x * 0.62, -0.4)], 0x83847f, 3., 2., lit);
        // Two cable trays on the wall, and the supply cable up on the vault.
        for y in [1.33, 2.55] {
            b.sweep_with(Mat::STEEL, a, z, &[P(0., y - 0.07), P(x * 0.17, y - 0.07), P(x * 0.17, y + 0.05)], 0xbcc0bb, 1., 2., lit);
            for q in [0.05, 0.11] {
                let cable = [P(x * (q - 0.022), y - 0.06), P(x * q, y - 0.018), P(x * (q + 0.022), y - 0.06)];
                b.sweep_with(Mat::RUBBER, a, z, &cable, 0x2d2f30, 1., 5., Sweep { shift: Some(&edge), ..Sweep::default() });
            }
        }
        let u: f64 = if vault { 0.8 } else { 1. };
        let high = if vault { SPRING + RISE * js::sqrt(1. - u * u) - 0.05 } else { 4.3 };
        let conduit = |d: f64| centre(d) + s * (half(d) * u - 0.03);
        let cable = [P(-0.03, high), P(0., high - 0.035), P(0.03, high), P(0., high + 0.035), P(-0.03, high)];
        b.sweep_with(Mat::RUBBER, a, z, &cable, 0x3a3c3b, 1., 5., Sweep { shift: Some(&conduit), ..Sweep::default() });
        repeat(a, z, 4., 0., |d| {
            for y in [1.33, 2.55] {
                b.box_(Mat::STEEL, d, edge(d) + x * 0.085, y - 0.1, 0.17, 0.045, 0.05, 0x8b8e8a);
            }
        });
        let v: f64 = if vault { 0.88 } else { 1. };
        let lamp = if vault { SPRING + RISE * js::sqrt(1. - v * v) - 0.04 } else { 3.7 };
        repeat(a, z, pitch, 1.25, |d| {
            let q = centre(d) + s * (half(d) * v - 0.09);
            b.pole(Mat::STEEL, d, q + s * 0.05, lamp + 0.09, 0.1, 0.05, 0x777a78);
            b.pole(Mat::LAMP, d, q, lamp, 0.14, 0.2, 0xf2fbf4);
        });
        // Lit guide panels low on the wall.
        repeat(a, z, 56., if s > 0. { 20. } else { 48. }, |d| {
            b.box_(Mat::STEEL, d, edge(d) + x * 0.03, 0.92, 0.06, 0.42, 0.36, 0x808381);
            b.box_(Mat::LAMP, d, edge(d) + x * 0.066, 0.92, 0.012, 0.36, 0.3, 0xe6f3ff);
        });
    }
}
