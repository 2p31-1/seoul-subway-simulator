//! src/scene/stations/cheongnyangni.ts
//!
//! Cheongnyangni, surface platforms. The station building stands on a deck high
//! over the tracks, and thick two-tone columns carry it through the flat
//! platform ceilings (42002, 42003, 42011, 4223). Heights and the extent of the
//! deck are estimates from those photographs.
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3};

pub fn cheongnyangni(line: &str, code: &str) -> bool {
    (line.starts_with("Kc") || line.starts_with("Kf")) && code == "K117"
}
/// Underside of the deck above the rail, and its reach either side of the stop.
pub const DECK_UNDER: f64 = 12.3;
pub const DECK_REACH: f64 = 62.;
pub fn cheongnyangni_hall(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let (under, reach) = (DECK_UNDER, DECK_REACH);
    let left = lo - 2.6;
    let right = hi + 2.6;
    let mid = (left + right) / 2.;
    let w = right - left;
    let a = st.d - reach;
    let z = st.d + reach;
    b.sweep(Mat::BASE, a, z, &[P3(right, under, 0.8), P3(left, under, 0.8)], 0x55534f, 2., 3.2);
    b.sweep(Mat::CEMENT, a, z, &[P(left, under), P(left, under + 0.95), P(right, under + 0.95), P(right, under)], 0x9a9893, 2., 3.2);
    for end in [a, z] {
        b.box_(Mat::CEMENT, end, mid, under + 0.47, w, 0.95, 0.2, 0x9a9893);
    }
    // Deep girders across the tracks, tied by three along them.
    let n = js::round(2. * reach / 7.75);
    for i in js::range_to(0., n) {
        b.box_(Mat::BASE, a + 0.2 + (2. * reach - 0.4) * i / n, mid, under - 0.34, w - 0.1, 0.68, 0.34, 0x3f3e3c);
    }
    for t in [0.2, 0.5, 0.8] {
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[
                P(left + w * t - 0.16, under),
                P3(left + w * t - 0.16, under - 0.5, 0.7),
                P3(left + w * t + 0.16, under - 0.5, 0.7),
                P(left + w * t + 0.16, under),
            ],
            0x454441,
            2.,
            3.2,
        );
    }
    // Teal glass storeys of the station building above the deck.
    let low = under + 0.95;
    let high = low + 8.4;
    b.box_(Mat::BASE, st.d, mid, high + 0.3, w + 0.5, 0.6, 2. * reach + 0.5, 0xd4d6d3);
    let panes = |p: &dyn Fn(f64, f64) -> Vector3, count: f64| {
        b.quad(Mat::GLASS, p(0., low), p(1., low), p(1., high), p(0., high), 0x5f9c98, 1.);
        for i in js::range_to(0., count) {
            b.rod(Mat::PAINT, p(i / count, low), p(i / count, high), 0.09, 0xdfe3e1, 0.);
        }
        for y in [low + 0.1, (low + high) / 2.] {
            b.rod(Mat::PAINT, p(0., y), p(1., y), 0.12, 0xdfe3e1, 0.);
        }
    };
    for x in [left, right] {
        panes(&|t: f64, y: f64| b.coord(a + (z - a) * t, x, y), js::round(2. * reach / 3.9));
    }
    for d in [a, z] {
        panes(&|t: f64, y: f64| b.coord(d, left + w * t, y), js::round(w / 3.9));
    }
}
