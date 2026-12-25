//! `src/scene/teal-overpass.ts`.
//!
//! The ring expressway past Daegok, chain salts 5008 (south) and 6687
//! (north) in seoul-streets.bin. Its two decks pass low over line 3 some
//! 880 m towards Hwajeong at about 27 degrees. A cab video (4:00-4:10) shows teal
//! plate girders under a pale slab and round white piers with flared caps.
//! https://www.youtube.com/watch?v=yHWBW80aEOk
//! Girder depth, pier radius and spacing are estimates from that video.
use super::geometry::Batch;
use super::road_network::Road;
use super::seoul_land::Land;
use super::street_trees::Floor;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use std::sync::{Arc, LazyLock};

pub fn ring_road(road: &Road) -> bool {
    let &Road { x, z, u, v, freeway, salt, .. } = road;
    freeway && (salt == 5008. || salt == 6687.) && x.min(u) >= -14760. && x.max(u) <= -13100. && z.min(v) >= -10670. && z.max(v) <= -4570.
}
pub fn teal_span(road: &Road) -> bool {
    road.bridge && (ring_road(road) || west_span(road) || sindorim_span(road))
}
/// The viaducts beside Dorimcheon at Sindorim (12885-12893, 12958, 12964,
/// 20443, 21223, 21224, 24256): a two way ramp, chain 5627, and the wide road
/// next to it. Both cross the platforms on turquoise plate girders.
fn sindorim_span(road: &Road) -> bool {
    let &Road { x, z, u, v, salt, .. } = road;
    !WEB_LOOK
        && [5627., 7099., 7555., 7718., 8008.].contains(&salt)
        && x.min(u) >= -7800.
        && x.max(u) <= -7180.
        && z.min(v) >= 5900.
        && z.max(v) <= 7000.
}
/// Where the road passes Gyeongin-ro it carries blue panes that bend inwards
/// (12885-12889). Which stretch has them is an estimate.
fn screened(road: &Road) -> bool {
    sindorim_span(road) && (road.salt == 8008. || road.salt == 7718.)
}
/// The same expressway between Baekseok and Daegok, some 570 m from Daegok.
/// The video (1:27-1:30) shows a pale green girder over the end of the cutting.
fn west_span(road: &Road) -> bool {
    let &Road { x, z, u, v, freeway, salt, .. } = road;
    freeway && (salt == 3814. || salt == 6894.) && x.min(u) >= -15480. && x.max(u) <= -15200. && z.min(v) >= -7560. && z.max(v) <= -7230.
}
/// Width and lanes of a deck. The map has two lanes per deck, 14 m apart.
/// The real decks meet.
pub const RING_LANES: (f64, f64) = (13.6, 4.);
/// Room under the road surface for slab and girders.
pub const TEAL_DEPTH: f64 = 2.75;

static SHAFT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[1., 1., 1., 20., 1.]).bound()));
static FLARE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[1.75, 1., 1., 20., 1.]).bound()));

/// `strip` lays a box along the road: offset, height, width, depth, colour,
/// start and end.
pub fn teal_girders(
    b: &Batch,
    road: &Road,
    a: f64,
    z: f64,
    overlap: f64,
    strip: &dyn Fn(f64, f64, f64, f64, u32, f64, f64),
    land: &dyn Land,
    floor: &Floor,
) {
    let &Road { x, z: s, u, v, width, .. } = road;
    let length = js::hypot(&[u - x, v - s]);
    let (lo, hi) = (-overlap, length + overlap);
    for q in [-0.5, 0.5] {
        strip(q * (width + 0.1), -0.42, 0.34, 0.84, 0xc3c3ba, lo, hi);
    }
    for q in [-0.44, -0.15, 0.15, 0.44] {
        let outer = js::abs(q) > 0.4;
        strip(q * width, -1.62, 0.16, 1.72, if outer { 0x3fae95 } else { 0x2c7566 }, lo, hi);
        strip(q * width, -2.52, 0.62, 0.1, if outer { 0x37a08a } else { 0x2c7566 }, lo, hi);
    }
    for t in js::upto(4., length, 8.) {
        strip(0., -1.6, width * 0.88, 0.7, 0x2a6a5d, t - 0.09, t + 0.09);
    }
    if screened(road) {
        for s in [-1., 1.] {
            let edge = s * (width / 2. - 0.12);
            strip(edge, 1.65, 0.05, 1.5, 0x7fa9c6, lo, hi);
            strip(edge - s * 0.2, 2.75, 0.05, 0.75, 0x8ab2cc, lo, hi);
            strip(edge - s * 0.55, 3.28, 0.7, 0.05, 0x93b9d1, lo, hi);
            for (inward, y) in [(0., 0.88), (0., 2.4), (0.2, 3.14), (0.9, 3.3)] {
                strip(edge - s * inward, y, 0.1, 0.08, 0x8f9896, lo, hi);
            }
            for t in js::upto(1., length, 2.) {
                strip(edge, 1.6, 0.14, 1.7, 0x8f9896, t - 0.05, t + 0.05);
                strip(edge - s * 0.2, 2.78, 0.14, 0.75, 0x8f9896, t - 0.05, t + 0.05);
                strip(edge - s * 0.55, 3.24, 0.75, 0.1, 0x8f9896, t - 0.05, t + 0.05);
            }
        }
    }
    // The bend of the ramp comes in short pieces.
    if length < if sindorim_span(road) { 17.5 } else { 24. } {
        return;
    }
    let yaw = -js::atan2(u - x, v - s);
    // Keep the pier beside the running lines on the skew crossing.
    for t in [0.5, 0.24, 0.76, 0.08, 0.92] {
        let (px, pz, top) = (x + (u - x) * t, s + (v - s) * t, a + (z - a) * t - TEAL_DEPTH + 0.15);
        if floor(px, pz, width * 0.6, 4., yaw) != f64::NEG_INFINITY {
            continue;
        }
        let foot = js::min(top - 3., land.ground(px, pz) - 1.);
        if land.on_track(px, pz, 4., 4., 0.) {
            continue;
        }
        b.block(Mat::CEMENT, px, top - 0.55, pz, width * 0.8, 1.1, 2.3, 0xd6d5ce, -yaw);
        b.solid(&FLARE, Mat::CEMENT, px, top - 1.75, pz, 1.3, 1.3, 1.3, 0xd6d5ce, 0.);
        b.solid(&SHAFT, Mat::CEMENT, px, (top - 2.4 + foot) / 2., pz, 1.3, top - 2.4 - foot, 1.3, 0xd6d5ce, 0.);
        break;
    }
}
