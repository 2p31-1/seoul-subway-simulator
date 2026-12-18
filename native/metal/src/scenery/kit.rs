//! Material flags and the small mesh helpers shared by every scenery module.
use super::*;

pub(super) const LIT: u32 = 0x1000000;
pub(super) const REFLECT: u32 = 0x2000000;
pub(super) const GRAIN: u32 = 0x4000000;
// A window combines the reflective flag with a patterned interior.
pub(super) const WINDOW: u32 = GRAIN | REFLECT;
// Office glazing, chosen from the building's style rather than a shader
// hash. Like WINDOW it is reflective, and LIT still marks a ribbon (11).
// WINDOW | 8 would be 14, the paving flag, so 10 and 11 are used; no other
// material takes them.
pub(super) const OFFICE_WINDOW: u32 = 0x0a000000;
pub(super) const ASPHALT: u32 = 0x0c000000;
pub(super) const GROUND: u32 = 0x10000000;
pub(super) const LEAVES: u32 = 0x20000000;
// Bit 6 selects the material array; low bits index the build.rs pairs.
pub(super) const GRANITE: u32 = 0x40000000;
pub(super) const TILE: u32 = 0x41000000;
pub(super) const CAST: u32 = 0x42000000;
// 0x43 is reserved for the transparent pass.
pub(super) const BALLAST: u32 = 0x44000000;
pub(super) const SLAB: u32 = 0x45000000;
// The two low flag bits select a tree image when bit 7 is set.
pub(super) const TREE: u32 = 0x80000000;
pub(super) const CONCRETE: u32 = 0x9e9d95;
pub(super) const STEEL: u32 = 0x767f7d;

// A coordinate seed keeps colours, street trees and roof equipment stable
// when the scene window advances or the return service is selected.
pub(super) fn hash(i: i32, j: i32) -> u32 {
    let mut h = (i as u32).wrapping_mul(0x9e3779b9) ^ (j as u32).wrapping_mul(0x7f4a7c15);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h ^ (h >> 13)
}
pub(super) fn shade(c: u32, k: f32) -> u32 {
    let rgb = |n: u32| ((((c >> n) & 255) as f32 * k).min(255.) as u32) << n;
    rgb(16) | rgb(8) | rgb(0)
}
pub(super) fn offset(f: Frame) -> f32 {
    f.gap * f.side
}
// The outer pair is always first. Seongsu also boards the two inner lines.
pub(super) fn track_axis(f: Frame, k: i32) -> f32 {
    match k {
        0 => 0.,
        1 => offset(f),
        2 => f.side * seongsu::split(f),
        _ => offset(f) - f.side * seongsu::split(f),
    }
}
pub(super) fn axis(f: Frame) -> Vec3 {
    f.at(offset(f) * 0.5, 0., 0.)
}
pub(super) fn width(f: Frame) -> f32 {
    f.gap * 0.5 + 2.65
}
pub(super) fn block(m: &mut Mesh, f: Frame, pos: [f32; 3], size: [f32; 3], color: u32) {
    m.cuboid(
        f.at(pos[0], pos[1], pos[2]),
        f.r,
        f.up,
        f.f,
        size.into(),
        color,
    );
}
pub(super) fn strip(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    x: f32,
    u: f32,
    y: f32,
    z: f32,
    w: f32,
    h: f32,
    c: u32,
) {
    m.quad(
        a.at(x, y, 0.),
        b.at(u, z, 0.),
        b.at(u + w, z + h, 0.),
        a.at(x + w, y + h, 0.),
        c,
    )
}
pub(super) fn level(m: &mut Mesh, a: Frame, b: Frame, l: f32, r: f32, y: f32, c: u32) {
    strip(m, a, b, l, l, y, y, r - l, 0., c)
}
pub(super) fn distance2(p: Vec3, x: f32, z: f32) -> f32 {
    (p.x - x).powi(2) + (p.z - z).powi(2)
}

// A detached city is one bounded window, not a rectangle stretching
// from the railway to the eye. Rail clearances still use Land::nearest.
#[derive(Clone, Copy, Default)]
pub(super) struct City {
    pub(super) eye: Option<Vec3>,
    pub(super) buried: bool,
}

impl City {
    // Skyline culling only needs LOD. A detached eye doesn't need to
    // search every rail sample to decide which mesh owns a tower.
    pub(super) fn lod_distance(self, x: f32, z: f32, rail: impl FnOnce() -> f32) -> f32 {
        self.eye
            .map_or_else(rail, |eye| distance2(eye, x, z).sqrt())
    }

    pub(super) fn distances(self, land: &Land, x: f32, z: f32) -> (Frame, f32, f32) {
        let (frame, rail) = land.nearest(x, z);
        let lod = self.lod_distance(x, z, || rail);
        // A buried line doesn't reserve a strip of empty land overhead.
        let clearance = if self.buried { f32::INFINITY } else { rail };
        (frame, clearance, lod)
    }
}

pub(super) fn circle_column(m: &mut Mesh, f: Frame, x: f32, y: f32, r: f32, h: f32, c: u32) {
    let p = |i: i32| {
        let angle = i as f32 * std::f32::consts::TAU / 10.;
        f.at(x + r * angle.cos(), y, r * angle.sin())
    };
    for i in 0..10 {
        let (a, b) = (p(i), p(i + 1));
        let up = f.up * h;
        m.quad(a, b, b + up, a + up, c)
    }
}
