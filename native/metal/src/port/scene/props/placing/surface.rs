//! What is let into the ground of the streets: grates over the gullies, lids
//! of manholes and the relief of the tactile paving. The road builder draws
//! the plain bands below. Spacing is an estimate from the photographs, where
//! lids were counted at the crossroads only.
use super::super::form::Form;
use super::super::form::METAL;
use super::super::street_kr::{Street, mesh, mesh_of};
use super::super::{Frame, Mat, Matrix4, street_sites};
use super::*;
use crate::model::Model;
use crate::scene::road_network::Road;
use crate::scene::street_walkers::Side;

/// Along the street, across it to the right of its middle, and up.
pub(super) type At<'a> = &'a dyn Fn(f64, f64, f64) -> Vector3;

/// Lies on the slope of the street with +Z along it.
fn flat(at: At<'_>, t: f64, q: f64, y: f64) -> Matrix4 {
    let (a, b, p) = (at(t - 0.5, q, y), at(t + 0.5, q, y), at(t, q, y));
    let level = js::hypot(&[b.x - a.x, b.z - a.z]);
    let mut m = *Matrix4::new().make_rotation_y(js::atan2(b.x - a.x, b.z - a.z));
    m.multiply(*Matrix4::new().make_rotation_x(-js::atan2(b.y - a.y, level)));
    m.set_position(p.x, p.y, p.z);
    m
}
fn turned(mut m: Matrix4, angle: f64) -> Matrix4 {
    m.multiply(*Matrix4::new().make_rotation_y(angle));
    m
}

/// Bars of a grate over the dark mark of the host, 205 × 672 mm.
fn grate(f: &mut Form, near: bool) {
    if !near {
        return;
    }
    let iron = 0x686762;
    for s in [-1., 1.] {
        f.block(METAL, iron, [s * 0.094, 0.004, 0.], [0.016, 0.010, 0.672], 0.);
        f.block(METAL, iron, [0., 0.004, s * 0.327], [0.172, 0.010, 0.018], 0.);
    }
    for i in -7..=7 {
        f.block(METAL, iron, [0., 0.003, f64::from(i) * 0.041], [0.172, 0.008, 0.012], 0.);
    }
    f.block(METAL, iron, [0., 0.002, 0.], [0.012, 0.008, 0.636], 0.);
}

/// A gully of the host at `d`. Those with a survey of their own stay.
pub(crate) fn drain(b: &Batch, row: &Road, sign: f64, d: f64, at: At<'_>) {
    let q = sign * (row.width * 0.5 - 0.167);
    if street_sites::has_grate(row, sign) || !covered(at(d, q, 0.)) {
        return;
    }
    let pose = flat(at, d, q, 0.036);
    add_detail(b, at(d, q, 0.), "Gully grate", |b, lod| mesh_of("gully grate", lod, grate).set(b, &pose));
}

/// Between lids of the sewer, est. One in 40 m of a main street.
const SEWER: [f64; 2] = [30., 40.];
/// Lids in the carriageway. `free` tells whether the asphalt is plain there.
pub(crate) fn lids(b: &Batch, row: &Road, length: f64, at: At<'_>, free: &dyn Fn(f64, f64) -> bool) {
    if row.bridge || row.freeway || !covered(at(length * 0.5, 0., 0.)) {
        return;
    }
    let wide = row.width >= 10.;
    let step = SEWER[usize::from(wide)];
    // The rows of one street count on from each other.
    let run = row.chain * 0.1;
    for n in js::upto(js::floor(run / step), (run + length) / step, 1.) {
        let t = (n + 0.45) * step - run;
        if t < 0.6 || t > length - 0.6 {
            continue;
        }
        // The outer lanes in turn, clear of the lines and of the gutter.
        let side = if n % 2. == 0. { 1. } else { -1. };
        let q = side * if wide { row.width * 0.5 - 1.9 } else { row.width * 0.24 };
        if !free(t, q) {
            continue;
        }
        let pose = turned(flat(at, t, q, 0.012), n);
        add_detail(b, at(t, q, 0.), "Sewer lid", |b, lod| mesh(Street::LidSewer, lod).set(b, &pose));
    }
}

/// Lids of cables and of water in the paving behind the tactile strip, est.
/// one in 60 m. The strip ends 1.75 m from the edge of the road.
pub(super) fn walk_lid(b: &Batch, walk: &Side<'_>, paving: f64) {
    const APART: f64 = 60.;
    if walk.footpath || walk.side < 2.5 || walk.to - walk.from < 4. {
        return;
    }
    let start = (walk.at)(walk.from, walk.edge, 0.);
    if !covered(start) {
        return;
    }
    let seed = seed(start);
    if !chance(seed, 11, (walk.to - walk.from) / APART) {
        return;
    }
    let t = walk.from + 1.2 + (walk.to - walk.from - 2.4) * f64::from(seed % 97) / 96.;
    let q = walk.edge + walk.sign * 2.21;
    if (walk.blocked)(t, 1.) || js::abs(t - walk.crossing_at) < 3. || !(walk.clear)((walk.at)(t, q, 0.), 0.4) {
        return;
    }
    let kind = if chance(seed, 12, 0.7) { Street::LidTelecom } else { Street::LidValve };
    let pose = turned(flat(walk.at, t, q, paving + 0.004), js::PI / 2.);
    add_detail(b, (walk.at)(t, q, paving), "Pavement lid", |b, lod| mesh(kind, lod).set(b, &pose));
}

fn laid(b: &Batch, pose: &Matrix4, draw: impl FnOnce(&Frame<'_>)) {
    let local = Batch::new(&b.course, &b.kit, "Tactile relief");
    draw(&Frame::new(&local, v3(0., 0., 0.), 0.));
    let mut model = Model::default();
    let node = model.node(0, *pose);
    model.append(node, local.finish());
    b.append(model);
}

/// Four ribs to a tile on the yellow strip of the host, whose top is 148 mm
/// above the road. `q` is its middle.
pub(crate) fn guide(b: &Batch, q: f64, lo: f64, hi: f64, at: At<'_>) {
    const TILE: f64 = 0.3;
    const REACH: f64 = 9.;
    let parts = js::ceil((hi - lo) / REACH);
    for i in js::range_to(0., parts) {
        let (a, z) = (lo + i * REACH, js::min(hi, lo + (i + 1.) * REACH));
        let (middle, count) = ((a + z) * 0.5, js::floor((z - a) / TILE));
        if count < 1. || !covered(at(middle, q, 0.)) {
            continue;
        }
        let pose = flat(at, middle, q, 0.1505);
        add_detail(b, at(middle, q, 0.148), "Guide tiles", |b, lod| {
            if lod == Lod::Near {
                laid(b, &pose, |f| {
                    for k in js::range_to(0., count) {
                        f.pad(Mat::RIBS, 0., 0., (k - (count - 1.) * 0.5) * TILE, 0.27, TILE, 0xffffff);
                    }
                });
            }
        });
    }
}

/// Warning studs at a crossing, on the yellow slab of the host 0.66 m from
/// the edge of the road.
pub(crate) fn warn(b: &Batch, row: &Road, sign: f64, t: f64, at: At<'_>) {
    let q = sign * (row.width * 0.5 + 0.66);
    if street_sites::has_studs(row, sign) || !covered(at(t, q, 0.)) {
        return;
    }
    let mut pose = flat(at, t, q, 0.1695);
    // +X toward the kerb.
    let kerb = *v3(1., 0., 0.).apply_matrix4(pose);
    let (here, road) = (at(t, q, 0.), at(t, 0., 0.));
    if (kerb.x - here.x) * (road.x - here.x) + (kerb.z - here.z) * (road.z - here.z) < 0. {
        pose = turned(pose, js::PI);
    }
    add_detail(b, here, "Warning tiles", |b, lod| {
        if lod == Lod::Near {
            laid(b, &pose, |f| street_sites::studs(f));
        }
    });
}
