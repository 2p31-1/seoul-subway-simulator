//! Low walls around the stairs down from the open platforms of Line 4, with the
//! same finish inside the shaft. Finish and colour are read from the
//! photographs named below. Heights and widths are estimates.
use super::ansan_line::station_key;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::platform_finish::Wall;

struct Parapet {
    key: Mat,
    tile: f64,
    color: u32,
    /// The stone or steel on top.
    cap: (Mat, u32),
    /// Colour of the finish in the shaft.
    shaft: u32,
    high: f64,
}
fn parapet(route: &str, id: &str) -> Option<Parapet> {
    let of = |wall: Wall, k: f64, color: u32, cap: (Mat, u32), shaft: u32, high: f64| Parapet { key: wall.material(), tile: wall.pitch() * k, color, cap, shaft, high };
    // The Suin-Bundang Line stops at Jungang as well.
    let ("K4", id) = station_key(route, id) else { return None };
    Some(match id {
        // Buramsan: pale brown brick under black stone (#30974).
        "409" => of(Wall::Brick, 1., 0xc3a291, (Mat::RUBBER, 0x1d1f22), 0xc3a291, 1.05),
        // Nowon: orange tiles outside, cream ones inside, speckled pale stone on top (#20117).
        "411" => of(Wall::Course, 1., 0xcc7a22, (Mat::CEMENT, 0xcfcac1), 0xe2d3b4, 1.),
        // Changdong: large white tiles in a bond under polished dark stone (#24793).
        "412" => of(Wall::Brick, 2., 0xe8e2d3, (Mat::STEEL, 0x565c59), 0xe8e2d3, 1.05),
        // Dongjak: pale panels all round (#30210, #28624, #33811).
        "431" if !WEB_LOOK => Parapet { key: Mat::BASE, tile: 1., color: 0xd9dcde, cap: (Mat::BASE, 0xe2e4e5), shaft: 0xe4e6e5, high: 1.1 },
        // Sangnoksu: grey panels under a dark cap (#30010).
        "448" if !WEB_LOOK => Parapet { key: Mat::BASE, tile: 1., color: 0xc3c6c6, cap: (Mat::RUBBER, 0x3c4042), shaft: 0xc3c6c6, high: 1.05 },
        // Sanbon: small white tiles (#52872).
        "444" => of(Wall::Square, 1., 0xd5d8d9, (Mat::CEMENT, 0x9b9d9c), 0xd5d8d9, 1.1),
        // Jungang: cream plaster under pink granite (#294).
        "450" => Parapet { key: Mat::BASE, tile: 1., color: 0xe3dcc6, cap: (Mat::CEMENT, 0xb79f8f), shaft: 0xe3dcc6, high: 1.05 },
        // Choji: beige tiles between dark joints under grey stone, cream ones inside (#384, #3027).
        "452" if !WEB_LOOK => of(Wall::Square, 1., 0xd8b79c, (Mat::CEMENT, 0xa9a39a), 0xe6dccb, 1.05),
        _ => return None,
    })
}
/// `x` is the middle of an opening 14 m long whose stairs go down towards rising `d`.
/// False where a station keeps its rails.
pub fn well_parapet(b: &Batch, route: &str, id: &str, d: f64, x: f64, f: f64) -> bool {
    let Some(Parapet { key, tile, color, cap, shaft, high }) = parapet(route, id) else { return false };
    let top = f + high;
    let (a, z) = (d - 7.05, d + 7.13);
    let foot = f - UNDERPASS_DROP;
    for s in [-1., 1.] {
        let q = x + s * 1.12;
        b.box_(Mat::CEMENT, d, q, (f + top) / 2., 0.13, high, 14.1, 0x8f9190);
        b.sweep(key, a, z, &[P(q + s * 0.068, f), P(q + s * 0.068, top)], color, tile, 3.2);
        b.sweep(key, a, d + 7., &[P(q - s * 0.073, foot), P(q - s * 0.073, top)], shaft, tile, 3.2);
        b.sweep(Mat::BASE, a, z, &[P(q + s * 0.072, f), P(q + s * 0.072, f + 0.1)], 0x2a2b2c, 1., 3.2);
        b.box_(cap.0, d, q, top + 0.025, 0.2, 0.05, 14.2, cap.1);
        // The end of the wall beside the first step.
        let [l, r] = [q - 0.069, q + 0.069];
        b.quad(key, b.coord(a - 0.003, l, f), b.coord(a - 0.003, l, top), b.coord(a - 0.003, r, top), b.coord(a - 0.003, r, f), color, tile);
        // A steel rail on short arms goes down with the stairs.
        let rail = x + s * 0.97;
        b.rod(Mat::STEEL, b.coord(d - 7., rail, f + 0.84), b.coord(d - 1.24, rail, f - 1.95), 0.022, 0xc9cbca, 0.);
    }
    // Across the end above the foot of the stairs.
    b.box_(Mat::CEMENT, d + 7.06, x, (f + top) / 2., 2.37, high, 0.12, 0x8f9190);
    let [l, r] = [x - 1.188, x + 1.188];
    b.quad(key, b.coord(z, l, f), b.coord(z, l, top), b.coord(z, r, top), b.coord(z, r, f), color, tile);
    let [l, r, low, near] = [x - 1.047, x + 1.047, foot + 2.5, d + 6.995];
    b.quad(key, b.coord(near, l, low), b.coord(near, l, top), b.coord(near, r, top), b.coord(near, r, low), shaft, tile);
    b.box_(cap.0, d + 7.06, x, top + 0.026, 2.44, 0.05, 0.2, cap.1);
    true
}
