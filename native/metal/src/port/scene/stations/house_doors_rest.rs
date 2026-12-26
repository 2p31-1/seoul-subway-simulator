//! Ways in at stations whose model had no door towards the street, or whose
//! made-up canopy stood in the road.
//!
//! The map of the game has no exits at these stations. The places are those of
//! the entrances and steps in OpenStreetMap, the shapes those of the photographs
//! named beside each. Only the way in itself is built, not the whole house.
//! Sizes are estimates. No web counterpart.
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::land::Land;
use crate::scene::subway_entrances::Entrance;

/// What stands behind the front edge of the entrance.
#[derive(Clone, Copy)]
enum Front {
    /// The model of the station has the door.
    Model,
    /// Width, depth and height of a plain porch, the width of its opening and
    /// the colors of the walls and the board. A depth of nothing leaves only the doors.
    Door([f64; 3], f64, [u32; 2]),
    /// Covered stairs. Height of the landing, how far a covered bridge goes on
    /// from its middle to the right (left if negative), and the color of the board.
    Stairs(f64, f64, u32),
}
use Front::{Door, Model, Stairs};

const BLUE: u32 = 0x22509a;
const AMBER: u32 = 0xe39a25;
/// Entrance, then x, z and the way in. The front edge lies 2.6 m before a door
/// and 1.7 m before the lowest step.
const DOORS: [(&str, [f64; 3], Front); 14] = [
    // One of two long stairs at the end of the hall, 58 steps (18958, 28674, 28675).
    ("+연천", [8493.76, -59317.54, 2.9886], Stairs(70.8, 0., BLUE)),
    // Broad stairs of exit 1 up beside the old station house (1629, 1630).
    ("+신촌 KcS", [-3123.02, 728.35, -3.1115], Stairs(42.2, 0., BLUE)),
    // Open portal of exit 4 under the tracks (3695, 32676).
    ("+중랑", [8609.18, -3179.99, -2.8662], Door([8.4, 1.4, 3.4], 6.6, [0xc9c1b2, BLUE])),
    // Glass front of exit 1 (31483, 37133).
    ("+사릉", [17590.19, -9500.03, -0.6336], Door([9., 1.2, 4.2], 3.6, [0xe2e3e0, BLUE])),
    // Doors in the middle of the stone front (19035), built by houses_east.rs. The map gives
    // only the wall.
    ("+용문", [54481.94, 9254.85, 0.5161], Model),
    // Glass doors of exit 1 (31628). The bridge before them is left out.
    ("+백양리", [53981.53, -29382.56, 2.9554], Door([6.4, 2.4, 3.6], 3.6, [0xdfe0dc, BLUE])),
    // 25101, 31729.
    ("+양원", [11496.2, -4485.71, -2.8337], Model),
    // 19049, 27073, 33466.
    ("+남춘천", [65937.48, -33071.25, 2.5488], Model),
    // Stairs beside the hall and the bridge to it, exit 2 (31145).
    ("+곤제", [9379.65, -20499.39, -2.7173], Stairs(53.53, 21.1, AMBER)),
    // Exit 2 (23904, 25066, 31149).
    ("+어룡", [9492.84, -19612.75, -2.8784], Stairs(64.1, 6.3, AMBER)),
    // Exit 2 (31153, 44721). Exit 1 on the other side of the road (44715) is not built.
    ("+송산", [9672.75, -19006.4, -2.8028], Stairs(57.53, 4.4, AMBER)),
    // Exit 1 (32992). Which way it climbs is an estimate.
    ("+범골", [5818.52, -18068.35, 0.0086], Stairs(43.53, -3.7, AMBER)),
    // Door at the end of the ramp (41526).
    ("+차량기지임시승강장", [10345.92, -18040.15, -2.1761], Door([3.6, 2., 3.6], 2.2, [0x8b8e90, AMBER])),
    // Door of the glass lift that comes down to the street (34688, 46906).
    ("+고진", [20897.73, 35657.5, -0.3257], Door([2.4, 0., 3.4], 1.8, [0xb4babb, BLUE])),
];
/// No deeper than the doorway, so that it stays off the tracks behind.
const DEPTH: f64 = 4.;

fn row(node: &str) -> Option<([f64; 3], Front)> {
    DOORS.iter().find(|(name, ..)| !WEB_LOOK && *name == node).map(|&(_, at, front)| (at, front))
}
/// Whether the way in is built here or by the station, without a canopy.
pub fn own(e: &Entrance) -> bool {
    row(e.node).is_some()
}
/// Whether stairs beside the hall stand in for those at its ends (U Line).
pub fn beside(station: &str) -> bool {
    row(&format!("+{station}")).is_some_and(|(_, front)| matches!(front, Stairs(..)))
}
pub fn settle(all: &mut [Entrance<'static>]) {
    for e in all.iter_mut() {
        if let Some(([x, z, yaw], front)) = row(e.node) {
            (e.x, e.z, e.yaw, e.length) = (x, z, yaw, DEPTH);
            // The lift at Gojin leaves less room beside the road.
            if let Door([wide, deep, _], ..) = front
                && deep == 0.
            {
                e.width = wide;
            }
        }
    }
}

pub fn porch(b: &Batch, land: &dyn Land, e: &Entrance) {
    let Some((_, front)) = row(e.node) else { return };
    let (s, c) = js::sin_cos(e.yaw);
    let at = |u: f64, y: f64, v: f64| v3(e.x + c * u + s * v, y, e.z - s * u + c * v);
    let floor = |u: f64, v: f64| {
        let p = at(u, 0., v);
        js::max(land.ground(p.x, p.z), land.paving(p.x, p.z))
    };
    let block = |key: Mat, u: f64, y: f64, v: f64, w: f64, h: f64, d: f64, color: u32| {
        let p = at(u, y, v);
        b.block(key, p.x, y, p.z, w, h, d, color, e.yaw);
    };
    match front {
        Model => {}
        Door([wide, deep, high], open, [wall, board]) => {
            let v = -DEPTH / 2. + 2.6;
            let y = floor(0., v);
            if deep > 0. {
                block(Mat::BASE, 0., y + high / 2. - 0.4, v + deep / 2., wide, high + 0.8, deep, wall);
                block(Mat::BASE, 0., y + high + 0.08, v + deep / 2., wide + 0.3, 0.16, deep + 0.3, 0x8f9496);
            }
            block(Mat::RUBBER, 0., y + 1.25, v - 0.03, open, 2.5, 0.06, 0x26313a);
            if open > 4. {
                // An open portal with a round column off its middle.
                let p = at(-2., y + 1.35, v - 0.3);
                b.solid(&UNITS.pillar, Mat::BASE, p.x, p.y, p.z, 0.8, 2.7, 0.8, wall, 0.);
            } else {
                for i in js::range_to(0., 4.) {
                    block(Mat::STEEL, open * (i / 4. - 0.5), y + 1.25, v - 0.08, 0.07, 2.5, 0.06, 0xc3c7c8);
                }
                block(Mat::STEEL, 0., y + 2.1, v - 0.08, open, 0.07, 0.06, 0xc3c7c8);
            }
            block(Mat::PAINT, 0., y + 2.72, v - 0.65, open + 0.6, 0.12, 1.3, 0xb4babb);
            block(Mat::PAINT, 0., y + 3.05, v - 0.1, js::min(open, 3.), 0.5, 0.1, board);
        }
        Stairs(top, bridge, board) => {
            const WIDE: f64 = 2.4;
            const HEAD: f64 = 2.5;
            const RAIL: u32 = 0xc9cdce;
            let foot = -DEPTH / 2. + 1.7;
            let y = floor(0., foot);
            let rise = js::max(0.17, top - y);
            let n = js::round(rise / 0.17);
            let run = n * 0.3;
            let (head, back) = (foot + run, foot + run + 1.5);
            for i in js::range(0., n) {
                block(Mat::CEMENT, 0., y + rise * (i + 1.) / n - 0.16, foot + run * (i + 0.5) / n, WIDE, 0.32, run / n + 0.02, 0x9b9d9c);
            }
            block(Mat::CEMENT, 0., top - 0.15, (head + back) / 2., WIDE + 0.3, 0.3, 1.5, 0xaeb0ae);
            let rod = |a: Vector3, z: Vector3, r: f64, color: u32| b.rod(Mat::PAINT, a, z, r, color, 0.);
            // Both faces of a roof whose edges run from `a` to `z`.
            let roof = |a: [Vector3; 2], z: [Vector3; 2]| {
                let ([p, q], [r, t]) = (a, z);
                b.quad(Mat::PAINT, p, r, t, q, 0x9fb3bb, 1.);
                b.quad(Mat::PAINT, q, t, r, p, 0x9fb3bb, 1.);
            };
            let o = WIDE / 2. + 0.08;
            let posts = js::max(1., js::round(run / 3.6));
            for u in [-o, o] {
                rod(at(u, y - 0.1, foot), at(u, top - 0.1, head), 0.15, 0xb9bcbc);
                rod(at(u, y + 0.95, foot), at(u, top + 0.95, head), 0.03, RAIL);
                rod(at(u, y + HEAD, foot), at(u, top + HEAD, head), 0.07, RAIL);
                for i in js::range_to(0., posts) {
                    let v = foot + run * i / posts;
                    let (low, high) = (floor(u, v) - 0.2, y + rise * i / posts + HEAD);
                    block(Mat::PAINT, u, (low + high) / 2., v, 0.12, high - low, 0.12, RAIL);
                }
                // The landing stands on the ground too.
                let low = floor(u, back) - 0.2;
                block(Mat::PAINT, u, (low + top + HEAD) / 2., back - 0.1, 0.16, top + HEAD - low, 0.16, RAIL);
            }
            let lift = HEAD + 0.05;
            roof([at(-o - 0.1, y + lift, foot), at(o + 0.1, y + lift, foot)], [at(-o - 0.1, top + lift, head), at(o + 0.1, top + lift, head)]);
            roof([at(-o - 0.1, top + lift, head), at(o + 0.1, top + lift, head)], [at(-o - 0.1, top + lift, back), at(o + 0.1, top + lift, back)]);
            block(Mat::PAINT, 0., y + HEAD + 0.2, foot - 0.1, WIDE + 0.5, 0.55, 0.14, board);
            if bridge == 0. {
                block(Mat::RUBBER, 0., top + 1.2, back - 0.02, WIDE - 0.2, 2.4, 0.05, 0x263036);
                if e.node == "+신촌 KcS" {
                    // The mapped station is left out over the cutting. This is the part the stairs lead into.
                    let low = floor(0., back + 2.) - 0.4;
                    block(Mat::BASE, 0., (low + top + 3.6) / 2., back + 2.02, 7., top + 3.6 - low, 4., 0xdfe3e4);
                    block(Mat::BASE, 0., top + 3.7, back + 2.02, 7.4, 0.2, 4.4, 0x8f9496);
                }
                return;
            }
            // Deck to the wall of the hall, a dark doorway at its end.
            let side = bridge.signum();
            let (from, v) = (side * o, (head + back) / 2.);
            let (middle, long) = ((from + bridge) / 2., js::abs(bridge - from));
            block(Mat::CEMENT, middle, top - 0.15, v, long, 0.3, 1.7, 0xaeb0ae);
            block(Mat::PAINT, middle, top + lift, v, long, 0.08, 1.9, 0x9fb3bb);
            block(Mat::RUBBER, bridge - side * 0.04, top + 1.2, v, 0.05, 2.4, 1.5, 0x263036);
            for q in [head + 0.03, back - 0.03] {
                block(Mat::PAINT, middle, top + 0.55, q, long, 1.1, 0.05, 0xd5d8d8);
            }
            let bays = js::ceil(long / 8.);
            for i in js::range(1., bays) {
                let u = from + (bridge - from) * i / bays;
                let low = floor(u, v) - 0.2;
                block(Mat::COLUMN, u, (low + top) / 2. - 0.1, v, 0.5, top - low - 0.2, 0.5, 0xb0b1ae);
                for q in [head + 0.03, back - 0.03] {
                    block(Mat::PAINT, u, top + HEAD / 2., q, 0.1, HEAD, 0.1, RAIL);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_door_is_one_entrance() {
        for (node, [x, z, _], _) in DOORS.iter().filter(|_| !WEB_LOOK) {
            let mine: Vec<_> = entrances().filter(|e| e.node == *node).collect();
            assert!(mine.len() == 1 && (mine[0].x, mine[0].z) == (*x, *z), "{node}");
            assert!(own(mine[0]) && mine[0].above, "{node}");
        }
        assert!(WEB_LOOK || beside("곤제") && !beside("동오"));
    }
}
