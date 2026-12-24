//! src/scene/stations/arex-ramp.ts
use super::arex_hall_parts::{Spot, ground, spot};
use super::arex_parts::{Shed, across, along};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::geom::Shade;

// Ramp from the airport expressway over Yeongjong station. The plan follows
// OSM 316533258, 316533283 and 316533289. Photos taken beside the platforms
// show green steel girders on hammerhead piers just above the station roofs.
// The levels are estimates that clear the passages of the station.
const LINE: [Spot; 22] = [
    [-300., -10.6, -5.6],
    [-250., -10.6, -3.4],
    [-200., -10.6, -0.2],
    [-150., -10.7, 3.6],
    [-100., -10.8, 7.6],
    [-60., -11., 11.],
    [-22., -11., 13.6],
    [-4., -11., 14.2],
    [18., -10., 14.5],
    [39., -9., 14.6],
    [59., -4., 14.7],
    [81., 2., 14.7],
    [107., 15., 14.7],
    [135., 28., 14.5],
    [173., 53., 13.4],
    [193., 69., 12.2],
    [214., 91., 10.6],
    [233., 118., 8.4],
    [244., 138., 6.6],
    [260., 173., 3.4],
    [278., 225., -1.],
    [296., 300., -5.4],
];
/// `x`, or the nearest place clear of the outer track on the side of the pier.
fn beside_tracks(s: &Shed, d: f64, x: f64) -> f64 {
    // Half of the pier and the room of a passing train.
    const ROOM: f64 = 1.05 + 2.1;
    let c = &s.b.course;
    for road in [siding_at(c, d), far_siding_at(c, d)] {
        let off = x - road;
        if js::abs(off) < ROOM {
            // The outer side, unless the pier already stands well inside.
            let out = if road < gap_at(c, d) / 2. { -1. } else { 1. };
            return road + ROOM * if off * out > -1.5 { out } else { -out };
        }
    }
    x
}
const GREEN: u32 = 0x73a06b;
pub fn yeongjong_ramp(s: &Shed) {
    // The cement texture is brown. Cool it to the grey of the photographs.
    let concrete = tint(0xc3cfdf, 1.55);
    let road = tint(0x76808c, 1.4);
    let half = 4.4;
    let normal: [[f64; 2]; LINE.len()] = std::array::from_fn(|i| {
        let a = LINE[i.saturating_sub(1)];
        let b = LINE[(i + 1).min(LINE.len() - 1)];
        let l = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
        [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
    });
    let at = |i: usize, u: f64, y: f64| spot(s, [LINE[i][0] + normal[i][0] * u, LINE[i][1] + normal[i][1] * u, LINE[i][2] + y]);
    for i in 1..LINE.len() {
        let strip = |key: Mat, u: f64, y: f64, v: f64, h: f64, color: Shade| {
            s.b.quad(key, at(i - 1, u, y), at(i, u, y), at(i, v, h), at(i - 1, v, h), color, 3.)
        };
        strip(Mat::CEMENT, -half, 0.32, half, 0.32, road.into());
        strip(Mat::CEMENT, half, 0., -half, 0., concrete.into());
        for k in [-1., 1.] {
            strip(Mat::CEMENT, k * half, -0.05, k * half, 1.15, concrete.into());
            strip(Mat::CEMENT, k * (half - 0.25), 1.15, k * half, 1.15, concrete.into());
            strip(Mat::CEMENT, k * (half - 0.25), 0.32, k * (half - 0.25), 1.15, concrete.into());
            for y in [1.5, 1.85] {
                strip(Mat::STEEL, k * (half - 0.12), y, k * (half - 0.12), y + 0.08, 0xb8bdbf.into());
            }
            // Box girders with a pale lower flange.
            let inner = k * 1.1;
            let outer = k * 3.;
            strip(Mat::BASE, outer, 0., outer, -1.75, GREEN.into());
            strip(Mat::BASE, inner, 0., inner, -1.75, GREEN.into());
            strip(Mat::BASE, outer, -1.75, inner, -1.75, 0x5f8a58.into());
        }
    }
    // One pier near every thirty-second metre, away from all the tracks.
    let mut next = 20.;
    let mut run = 0.;
    for pair in LINE.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let l = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
        for at in js::upto(next, run + l, 32.) {
            next = at + 32.;
            let w = (at - run) / l;
            let t = a[0] + (b[0] - a[0]) * w;
            let q = a[1] + (b[1] - a[1]) * w;
            let deck = a[2] + (b[2] - a[2]) * w - 1.8;
            let x = across(s, q);
            let floor = ground(s, t, q);
            if x > -4.6 && x < s.gap + 4.6 || deck - floor < 2. {
                continue;
            }
            // The islands are wider here than in reality, so an outer track may run
            // where the pier belongs. It then steps aside under a longer head.
            let foot = beside_tracks(s, along(s, t), x);
            let (l, r) = (js::min(x - 3.2, foot - 1.3), js::max(x + 3.2, foot + 1.3));
            s.b.box_(Mat::CEMENT, along(s, t), (l + r) / 2., deck - 0.75, r - l, 1.4, 1.9, concrete);
            s.b.box_(Mat::CEMENT, along(s, t), foot, (deck - 1.4 + floor - 0.6) / 2., 2.1, deck - 0.8 - floor, 1.7, concrete);
        }
        run += l;
    }
}
