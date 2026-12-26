//! What is let into the ground of the streets: grates over the gullies, lids
//! of manholes and the relief of the tactile paving. The road builder draws
//! the plain bands below. Spacing is an estimate from the photographs, where
//! lids were counted at the crossroads only. Snow does not lie on the iron,
//! which is warm from below, est.
use super::super::form::Form;
use super::super::form::{MATTE, METAL};
use super::super::street_kr::{Street, mesh, mesh_of};
use super::super::{Frame, Mat, Matrix4, street_sites};
use super::*;
use crate::model::Model;
use crate::scene::road_network::{Road, RoadNetwork};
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

/// The wide form, 0.34 × 0.66 m of iron in a frame of concrete. It covers the
/// mark of the host and cuts the yellow line, as at Hapjeong (#5449).
fn wide_grate(f: &mut Form, near: bool) {
    let iron = 0x686762;
    f.block(MATTE, 0x97968e, [0., 0., 0.], [0.39, 0.008, 0.71], 0.);
    f.block(MATTE, 0x2c2b29, [0., 0.0015, 0.], [0.34, 0.008, 0.66], 0.);
    if !near {
        for i in [-1.5, -0.5, 0.5, 1.5] {
            f.block(METAL, iron, [i * 0.08, 0.0045, 0.], [0.034, 0.008, 0.64], 0.);
        }
        return;
    }
    for s in [-1., 1.] {
        f.block(METAL, iron, [s * 0.162, 0.0075, 0.], [0.016, 0.010, 0.66], 0.);
        f.block(METAL, iron, [0., 0.0075, s * 0.321], [0.308, 0.010, 0.018], 0.);
    }
    for i in -7..=7 {
        f.block(METAL, iron, [0., 0.0055, f64::from(i) * 0.041], [0.308, 0.008, 0.012], 0.);
    }
    for i in [-1.5, -0.5, 0.5, 1.5] {
        f.block(METAL, iron, [i * 0.066, 0.007, 0.], [0.010, 0.008, 0.624], 0.);
    }
}
/// Share of the wide ones, est. Six that are clear in the photographs are all
/// wide: Hapjeong (#5449), Sinpung (#46072), Dangsan (#5383, #26676), Doksan
/// (#26990), Surisan (#44249). The narrow form was seen on two streets, see
/// `gutter` in roadside.rs.
const WIDE: f64 = 0.75;

/// A gully of the host at `d`. Those with a survey of their own stay.
pub(crate) fn drain(b: &Batch, row: &Road, sign: f64, d: f64, at: At<'_>) {
    let q = sign * (row.width * 0.5 - 0.167);
    if street_sites::has_grate(row, sign) || !covered(at(d, q, 0.)) {
        return;
    }
    if chance(seed(at(d, q, 0.)), 25, WIDE) {
        let pose = flat(at, d, sign * (row.width * 0.5 - 0.225), 0.036);
        add_dry(b, at(d, q, 0.), "Gully grate", |b, lod| mesh_of("wide gully grate", lod, wide_grate).set(b, &pose));
        return;
    }
    let pose = flat(at, d, q, 0.036);
    add_dry(b, at(d, q, 0.), "Gully grate", |b, lod| mesh_of("gully grate", lod, grate).set(b, &pose));
}

/// Rusty ones among the lids of cast iron. Of 38 round lids that are clear in
/// the photographs 9 are brown beside the ground around them (#24272, #27132,
/// #28089, #34447, #53689) and 3 may be. As many lie in the paving as in the
/// road, in proportion.
const RUSTY: f64 = 0.28;
/// Over the greys of the mesh, est. from the same photographs.
const RUST: u32 = 0xffdac3;
/// The same lid keeps its colour, whoever draws it.
fn iron(p: Vector3) -> u32 {
    if chance(seed(p), 23, RUSTY) { RUST } else { 0xffffff }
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
        let tint = iron(at(t, q, 0.));
        add_dry(b, at(t, q, 0.), "Sewer lid", |b, lod| mesh(Street::LidSewer, lod).stained(b, &pose, tint));
    }
}

/// Where two photographs or more have a large round lid in the paving: Sindang
/// (#3699, #5531), Seokgye (#42050, #42078), Majang (#4742 and #27132, which
/// show the same exit).
const ROUND: [&str; 3] = ["신당", "석계", "마장"];

/// Lids in the paving behind the tactile strip, est.: one of cables or water in
/// 60 m, and at the stations of `ROUND` a round one in 80 m. The strip ends
/// 1.75 m from the edge of the road and the blocks of a crossing before that.
pub(super) fn walk_lid(b: &Batch, walk: &Side<'_>, paving: f64) {
    const APART: f64 = 60.;
    const ROUND_APART: f64 = 80.;
    /// Half of each along the street, and the gap between them.
    const BOTH: f64 = 0.65 + 0.38 + 0.6;
    let long = walk.to - walk.from;
    if walk.footpath || walk.side < 2.5 || long < 4. {
        return;
    }
    let start = (walk.at)(walk.from, walk.edge, 0.);
    let Some(here) = site(start) else { return };
    let seed = seed(start);
    let q = walk.edge + walk.sign * 2.21;
    let along = |n: u32| walk.from + 1.2 + (long - 2.4) * f64::from(n % 97) / 96.;
    let free = |t: f64| !(walk.blocked)(t, 1.) && js::abs(t - walk.crossing_at) >= 3. && (walk.clear)((walk.at)(t, q, 0.), 0.4);
    let put = |t: f64, kind: Street| {
        let pose = turned(flat(walk.at, t, q, paving + 0.004), js::PI / 2.);
        let tint = if kind == Street::LidValve { 0xffffff } else { iron((walk.at)(t, q, 0.)) };
        add_dry(b, (walk.at)(t, q, paving), "Pavement lid", |b, lod| mesh(kind, lod).stained(b, &pose, tint));
    };
    let t = along(seed);
    let first = chance(seed, 11, long / APART) && free(t);
    if first {
        put(t, if chance(seed, 12, 0.7) { Street::LidTelecom } else { Street::LidValve });
    }
    let r = along(seed / 97);
    // A long pavement can lead away from the station.
    let near = |t: f64| site((walk.at)(t, q, 0.)).is_some_and(|s| ROUND.contains(&s.station));
    if ROUND.contains(&here.station) && near(r) && chance(seed, 24, long / ROUND_APART) && !(first && js::abs(r - t) < BOTH) && free(r) {
        put(r, Street::LidSewer);
    }
}

fn laid(b: &Batch, pose: &Matrix4, draw: impl FnOnce(&Frame<'_>)) {
    let local = Batch::new(&b.course, &b.kit, "Tactile relief");
    draw(&Frame::new(&local, v3(0., 0., 0.), 0.));
    let mut model = Model::default();
    let node = model.node(0, *pose);
    model.append(node, local.finish());
    b.append(model);
}

/// Whether something of this radius reaches the tactile strip that the road
/// builder lays 1.61 m from the edge of streets of 10 m and more. The gaps of
/// the strip at the junctions count as strip.
pub(crate) fn on_strip(roads: &RoadNetwork, x: f64, z: f64, radius: f64) -> bool {
    let cells = |v: f64| js::floor((v - 50.) / 250.) as i32..=js::floor((v + 50.) / 250.) as i32;
    cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|cell| roads.corrected(cell)).any(|id| {
        let r = &roads[id];
        let length = r.length();
        if r.width < 10. || r.bridge || r.freeway || length < 1. {
            return false;
        }
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
        (-radius..=length + radius).contains(&t)
            && !(r.divided && q < 0.)
            && js::abs(js::abs(q) - r.width * 0.5 - 1.61) < 0.135 + radius
    })
}

/// Four ribs to a tile on the yellow strip of the host, whose top is 148 mm
/// above the road. `q` is its middle.
pub(crate) fn guide(b: &Batch, q: f64, lo: f64, hi: f64, look: &Paving, at: At<'_>) {
    const TILE: f64 = 0.3;
    const REACH: f64 = 9.;
    let parts = js::ceil((hi - lo) / REACH);
    for i in js::range(0., parts) {
        let (a, z) = (lo + i * REACH, js::min(hi, lo + (i + 1.) * REACH));
        let (middle, count) = ((a + z) * 0.5, js::floor((z - a) / TILE));
        if count < 1. || !covered(at(middle, q, 0.)) {
            continue;
        }
        let pose = flat(at, middle, q, 0.1505);
        add_detail(b, at(middle, q, 0.148), "Guide tiles", |b, lod| {
            if lod == Lod::Near {
                laid(b, &pose, |f| {
                    for k in js::range(0., count) {
                        f.pad(Mat::RIBS, 0., 0., (k - (count - 1.) * 0.5) * TILE, 0.27, TILE, look.ribs);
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
