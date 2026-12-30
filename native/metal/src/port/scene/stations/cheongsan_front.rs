//! Cheongsan (100-1): the station wall under the platforms beside the road,
//! photographs 18944, 23656, 23676, 23679, 28671 and 28672.
//!
//! Beige plates with small square windows and a slanting joint, dark grey stone
//! to the right of it, a glass lift tower, the platform storey projecting at
//! the right end over a round column, and a dark shelter for buses along the
//! doors. The plan is the long side of OSM 1082920058 with way in 2 (node
//! 13065763302) in the middle. The sun in 28672 shows that this is the side in
//! the south-east. Heights are scaled by the doors.
use super::landing::{Block, carve};
use super::street_face::{StreetFace, banner, chord, cut_letters, entrance_board, panels};
use crate::course::{Frame, Platform};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, stair_wells, well_centre};

const PANEL: Mat = mat("front-panel");
const PLATE: u32 = 0xc9c3b2;
const JOINT: u32 = 0x9f9988;
const STONE: u32 = 0x74777a;
const SEAM: u32 = 0x4f5356;
const METAL: u32 = 0xb9bec1;
const PANE: u32 = 0x566f76;
const HALF: f64 = 43.8;

fn axis(t: f64) -> Frame {
    chord([8497.6, -47578.2], [8545.9, -47651.3], t)
}
/// `rail` is the level of the rails at the platforms.
pub fn cheongsan_front(b: &Batch, st: &Platform, aprons: &[Apron], rail: f64) {
    let wells = wells(b, st, aprons);
    b.on_axis(axis, || {
        if let Some(f) = StreetFace::on_map(b) {
            front(&f, js::max(4.6, rail - f.level - 0.2), &wells);
        }
    });
}
/// 승강장에서 내려가는 우물이 앞면의 좌표에서 차지하는 자리. 높이는 가리지 않는다.
fn wells(b: &Batch, st: &Platform, aprons: &[Apron]) -> Vec<Block> {
    let c = &b.course;
    let o = axis(0.);
    let mut out = vec![];
    for well in stair_wells(c, st) {
        for p in aprons {
            let x = well.x.unwrap_or_else(|| well_centre(c, st, p.left, p.right));
            let at = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)].map(|(i, j)| {
                let q = b.coord(well.d + i * well.run, x + j * well.half, 0.);
                let (u, w) = (q.x - o.x, q.z - o.z);
                [u * o.dx + w * o.dz, w * o.dx - u * o.dz]
            });
            let span = |k: usize| [js::min_of(at.iter().map(|p| p[k])), js::max_of(at.iter().map(|p| p[k]))];
            out.push([span(0), span(1), [f64::NEG_INFINITY, f64::INFINITY]]);
        }
    }
    out
}
/// `top` is the upper edge of the wall, at the platforms.
fn front(f: &StreetFace, top: f64, wells: &[Block]) {
    let b = f.b;
    let low = -1.5;
    let end = HALF - 11.;
    // The joint climbs from the doors to the upper edge.
    let (foot, head) = (-11., 11.);
    let slant = |y: f64| foot + (head - foot) * js::max(0., y) / top;
    let rows = js::ceil((top - low) / 0.6);
    let h = (top - low) / rows;
    for i in js::range(0., rows) {
        let (y, z) = (low + i * h, low + (i + 1.) * h);
        let (p, q) = (slant(y), slant(z));
        f.quad(PANEL, [[-HALF, 0.12, y], [p, 0.12, y], [q, 0.12, z], [-HALF, 0.12, z]], PLATE, 2.4);
        f.quad(PANEL, [[p, 0., y], [end, 0., y], [end, 0., z], [q, 0., z]], STONE, 2.4);
        f.quad(PANEL, [[p, 0., y], [q, 0., z], [q, 0.12, z], [p, 0.12, y]], JOINT, 2.4);
        // Courses of stone with broken joints.
        f.slab(Mat::BASE, [slant(z), end], [0., 0.012], [z - 0.012, z + 0.012], SEAM);
        for a in js::upto(slant(z) + 0.4 + (i % 3.) * 0.4, end, 1.25) {
            f.slab(Mat::BASE, [a - 0.01, a + 0.01], [0., 0.012], [y, z], SEAM);
        }
    }
    for y in js::upto(1.2, top, 1.2) {
        f.slab(Mat::BASE, [-HALF, slant(y)], [0.12, 0.13], [y - 0.01, y + 0.01], JOINT);
    }
    for a in js::upto(-HALF + 2.4, slant(0.), 2.4) {
        f.slab(Mat::BASE, [a - 0.01, a + 0.01], [0.12, 0.13], [low, top], JOINT);
    }
    f.slab(PANEL, [end - 0.3, end], [-9., 0.], [low, top], STONE);
    f.slab(PANEL, [-HALF, -HALF + 0.3], [-9., 0.], [low, top], PLATE);
    // 벽 위를 승강장 밑까지 덮는다. 에스컬레이터의 우물 위까지 덮으면 내려가던 사람이 그 위에 올라선다.
    for [along, across, up] in carve([[-HALF, end], [-9., 0.1], [top - 0.1, top]], wells) {
        f.slab(PANEL, along, across, up, 0x9b9e9e);
    }
    for [a, y] in [[-40.5, 3.2], [-36., 1.7], [-20., 4.6], [-15.5, 5.], [-17.6, 3.3], [-2.6, 3.9], [3., 5.9]] {
        if y < top - 0.8 {
            f.slab(f.glass(), [a - 0.42, a + 0.42], [0.12, 0.15], [y - 0.42, y + 0.42], 0x46606c);
            f.slab(Mat::PAINT, [a - 0.48, a + 0.48], [0.12, 0.17], [y - 0.5, y - 0.42], 0xe0ddd2);
        }
    }
    tower(f, -30., top);
    platform_storey(f, end, top);
    // Name on the plates left of the joint, and the doors under the shelter.
    let name = cut_letters(b, "cheongsan-letters", [1024., 320.], &[("청산역", 0.36, 0.6, 0.14, 0x27427f), ("Cheongsan Station 靑山驛", 0.86, 0.17, 0., 0x27427f)]);
    f.letters(name, -4.8, 0.32, top - 1.45, 5.8, 1.8125, 0.14);
    let (p, q) = (-11.6, -2.);
    f.slab(PANEL, [p, q], [0.1, 0.2], [low, 0.], 0x9a9a96);
    f.glazing([p, q], 0.2, [0., 3.], [1.2, 1.5], PANE, 0xc3c8c8);
    for span in [[-10.4, -7.4], [-6.4, -3.4]] {
        f.doorway(span, 0.26, 2.45, 0xc3c8c8);
    }
    let sign = entrance_board(b, "cheongsan-way-in", &[("100-1", "#2a62b8")], ["청산", "Cheongsan", "靑山"], "2");
    f.box_(Mat::PAINT, -6.8, 0.36, 3.3, 5.4, 0.66, 0.12, 0x1d4f9e);
    f.sign(sign, -6.8, 0.43, 3.3, 5.2, 0.596);
    shelter(f);
    // Blue pillar with the name at the road.
    let (a, v) = (HALF - 9., 9.);
    if f.free(a, v, 0.8) {
        let y = f.ground(a, v);
        f.box_(Mat::PAINT, a, v, y + 2.9, 1.3, 5.8, 0.3, 0x3d4246);
        banner(f, "cheongsan-pillar", [a, v + 0.18], [y + 1.7, y + 5.6], 1., "#24468f", "#f2f4f6", "청산역");
    }
}
/// Glass lift in a frame of steel, a little higher than the platforms' roof.
fn tower(f: &StreetFace, mid: f64, top: f64) {
    let (w, d, high) = (1.8, 2.6, top + 5.4);
    for a in [mid - w, mid + w] {
        f.slab(f.glass(), [a - 0.03, a + 0.03], [0.12, d], [0., high], PANE);
        for v in [0.2, d] {
            f.box_(Mat::STEEL, a, v, high / 2., 0.16, high, 0.16, METAL);
        }
    }
    f.slab(f.glass(), [mid - w, mid + w], [d - 0.03, d + 0.03], [0., high], PANE);
    for y in js::through(1.4, high, 1.4) {
        f.slab(Mat::STEEL, [mid - w, mid + w], [d, d + 0.08], [y - 0.04, y + 0.04], METAL);
        for a in [mid - w, mid + w] {
            f.slab(Mat::STEEL, [a - 0.05, a + 0.05], [0.12, d], [y - 0.04, y + 0.04], METAL);
        }
    }
    f.slab(PANEL, [mid - w - 0.2, mid + w + 0.2], [-0.4, d + 0.2], [high, high + 0.35], METAL);
    f.box_(Mat::PAINT, mid + 0.9, d + 0.12, top + 2.2, 0.8, 2.6, 0.08, 0xe5b92e);
    f.slab(PANEL, [mid - w, mid + w], [0.12, d], [-1.2, 0.05], 0x9a9a96);
}
/// Metal skirt and beam under the windows of the platforms, going on past the
/// stone to the right on a leaning round column.
fn platform_storey(f: &StreetFace, end: f64, top: f64) {
    f.slab(PANEL, [-HALF, HALF], [0.05, 0.9], [top - 0.2, top + 0.7], METAL);
    f.slab(PANEL, [end - 0.3, HALF], [-6., 0.9], [top - 0.7, top - 0.2], 0x8d9294);
    for a in js::upto(-HALF + 3., HALF, 3.) {
        f.slab(Mat::BASE, [a - 0.01, a + 0.01], [0.9, 0.91], [top - 0.2, top + 0.7], 0x858c90);
    }
    // Windows of the platforms and the grey roof that leans back over them. It
    // runs out as a prow beyond the right end.
    let (sill, head, far) = (top + 0.7, top + 2.5, HALF + 3.);
    f.glazing([-HALF, HALF], 0.6, [sill, head], [3., 0.9], PANE, METAL);
    for (y, color) in [(head, 0x9ea4a7), (head - 0.12, 0x82898c)] {
        f.quad(PANEL, [[-HALF, 1.3, y], [far, 1.3, y], [far, -3.6, y + 2.1], [-HALF, -3.6, y + 2.1]], color, 2.4);
    }
    f.slab(PANEL, [-HALF, far], [1.24, 1.36], [head - 0.2, head + 0.12], METAL);
    for a in js::upto(-HALF + 3., far, 3.) {
        f.rod([a, 1.32, head + 0.02], [a, -3.6, head + 2.12], 0.02, 0x858c90);
    }
    f.glazing([end, HALF], 0.75, [sill, head], [1.5, 0.45], PANE, METAL);
    let foot = f.ground(HALF - 1.2, 1.4) - 0.3;
    f.rod([HALF - 1.2, 1.4, foot], [HALF - 2.4, 0.4, top - 0.6], 0.36, METAL);
}
/// Dark steel shelter with benches along the kerb.
fn shelter(f: &StreetFace) {
    let (p, q, u, v) = (-22., 18., 3.4, 5.9);
    let dark = 0x33302f;
    let n = 10.;
    for i in js::range_to(0., n) {
        let a = p + (q - p) * i / n;
        if !f.free(a, v, 0.6) {
            continue;
        }
        let y = f.ground(a, u);
        for w in [u + 0.2, v - 0.2] {
            f.box_(Mat::PAINT, a, w, y + 1.3, 0.14, 2.6, 0.14, dark);
        }
        f.box_(Mat::PAINT, a, (u + v) / 2., y + 2.62, 0.16, 0.18, v - u, dark);
        if i < n {
            let mid = a + (q - p) / n / 2.;
            f.box_(f.glass(), mid, (u + v) / 2., y + 2.76, (q - p) / n - 0.1, 0.03, v - u - 0.1, 0x6d7a7c);
            for w in [u, (u + v) / 2., v] {
                f.box_(Mat::PAINT, mid, w, y + 2.72, (q - p) / n, 0.12, 0.1, dark);
            }
            if i % 2. == 1. {
                f.box_(Mat::BASE, mid, u + 0.5, y + 0.44, 2., 0.07, 0.42, 0x7a5a3c);
                for o in [-0.8, 0.8] {
                    f.box_(Mat::PAINT, mid + o, u + 0.5, y + 0.2, 0.08, 0.42, 0.36, dark);
                }
            }
        }
    }
}
