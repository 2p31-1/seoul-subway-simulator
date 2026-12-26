//! The ticket halls of the Yongin EverLine, only in this version. Below the
//! platforms they take the storey drawn in everline.rs, from the foot of the
//! stairs to its end. Over the tracks at Kangnam Univ. and Jeondae·Everland
//! they stand on a slab at the head of the stairs. Grey glazed panels, square
//! columns, one row of steel gates with teal glass beside it, a ticket office
//! at its end and a wall of windows were read off one photograph or more of
//! every station (25727, 18903 to 18911, 25107, 25301, 25069, 25072, 25073).
//! Lengths and the way each hall faces are estimates.
use super::everline::twin_well;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{DOOR_HEAD, Flight, Hall, keep_hall};
use crate::scene::geometry::Batch;
use crate::scene::platform_access::{UNDERPASS_DROP, below_concourse};
use crate::scene::turnout::platform_end;
use std::sync::Arc;

/// From the middle of the platforms to the wall with the doors.
const FROM: f64 = 7.14;
/// Between that wall and the gates.
const PAID: f64 = 3.7;
/// Left between the hall and the end of the platforms, for the doors to the street.
const TAIL: f64 = 1.5;
/// Behind the gates the windows go on for this long, up to the ticket machines.
const PAST: f64 = 2.3;
/// Floor of a hall over the tracks, and its opening above the stairs, as in bridge_hall.rs.
const UPPER: f64 = 7.62;
const WELL: [f64; 2] = [-1.25, 6.62];

/// Which way along the course the stairs lead down to the hall. Those of
/// Giheung run towards the buffers.
fn hall_way(c: &Course, st: &Platform) -> Option<f64> {
    (!WEB_LOOK && c.line.code == "Kk" && below_concourse(st)).then(|| if twin_well(c, st).is_some() { -c.dir } else { 1. })
}
/// `doors`: middle and width of the ways in from the stairs. `glass`: where the
/// storey has windows on the side that is the left one on the way to the gates.
pub fn storey_hall(c: &Course, st: &Platform, doors: &[[f64; 2]], [lo, hi]: [f64; 2], f: f64, glass: Option<[f64; 2]>) -> Option<Arc<Hall>> {
    let way = hall_way(c, st)?;
    let (left, right) = (lo + 0.3, hi - 0.3);
    // It is planned ahead of the middle of the platforms, and turned round it at Giheung.
    let a = st.d + FROM;
    let gate = a + PAID;
    let z = st.d + js::abs(platform_end(c, st, way) - st.d) - TAIL;
    if doors.is_empty() || z < gate + 5. || right - left < 9.5 {
        return None;
    }
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let across = |x: f64| if way < 0. { left + right - x } else { x };
    let glass = glass.map(|[p, q]| if way < 0. { [2. * st.d - q, 2. * st.d - p] } else { [p, q] });
    let hall = Hall {
        y: f - UNDERPASS_DROP,
        a,
        gate,
        z,
        left,
        right,
        flights: doors.iter().map(|&[x, width]| Flight { d: st.d - 7., x: across(x), width, low: 0., count: 0. }).collect(),
        well: [a, a],
        doors: true,
        under: true,
        mouths: [mid - off, mid + off],
        windows: glass.and_then(|[p, q]| {
            let (u, v) = (js::max(p, a + 0.6), js::min(q, gate + PAST));
            (v - u > 2.).then_some([[u, v], [z, z]])
        }),
        turn: (way < 0.).then_some(st.d),
        ..Hall::default()
    };
    Some(keep_hall(c, st, hall))
}
/// The hall over the tracks. `wells`: both sides of each opening for the stairs
/// and the escalator beside them.
pub fn upper_hall(c: &Course, st: &Platform, wells: &[[f64; 2]], [lo, hi]: [f64; 2]) -> Option<Arc<Hall>> {
    if WEB_LOOK {
        return None;
    }
    let (left, right) = (lo + 0.05, hi - 0.05);
    let gate = st.d + WELL[1] + 3.6;
    let z = platform_end(c, st, 1.) - 1.7;
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    let hall = Hall {
        y: UPPER,
        a: st.d + WELL[0] - 5.,
        gate,
        z,
        left,
        right,
        flights: wells.iter().map(|&[p, q]| Flight { d: st.d - 7.8, x: (p + q) / 2., width: q - p - 0.22, low: 0., count: 0. }).collect(),
        well: WELL.map(|w| st.d + w),
        mouths: [mid - off, mid + off],
        windows: Some([[st.d + WELL[1] + 0.6, gate + PAST], [z, z]]),
        ..Hall::default()
    };
    Some(keep_hall(c, st, hall.above()))
}
/// The window of a hall: its ends along the course and the side of the line it is on.
pub fn window(hall: &Hall) -> Option<([f64; 2], f64)> {
    let [[u, v], _] = hall.windows?;
    let (p, q) = (hall.track_d(u), hall.track_d(v));
    Some(([js::min(p, q), js::max(p, q)], if hall.turn.is_some() { 1. } else { -1. }))
}
/// Sill and head of that window, as concourse.rs draws it.
pub fn window_heights(hall: &Hall) -> [f64; 2] {
    [hall.y + 0.86, hall.y + 2.42]
}
/// The cut face of the deck over each door and the threshold below it.
pub fn door_heads(b: &Batch, hall: &Hall, f: f64) {
    let head = hall.y + DOOR_HEAD + 0.04;
    for &Flight { x, width, .. } in &hall.flights {
        let x = if hall.turn.is_some() { hall.left + hall.right - x } else { x };
        b.box_(Mat::CEMENT, hall.track_d(hall.a - 0.09), x, (f - 0.15 + head) / 2., width + 0.06, f - 0.15 - head, 0.1, 0xa9adab);
        b.box_(Mat::GRANITE, hall.track_d(hall.a - 0.06), x, hall.y - 0.066, width, 0.132, 0.24, 0xb7b7b2);
    }
}
