//! The sheds over the tracks of a depot: long walls with narrow upright
//! windows and a doorway for every track, open at both ends.
use super::car::Shell;
use super::{STABLED, placed};
use crate::geom::{Geometry, color, v3};
use crate::model::Draw;
use crate::scene::geometry::Batch;
use crate::scene::land::Cell;
use crate::scene::seoul_land::SeoulLand;

/// Lengths in metres. `along` is measured from `at` in the direction of
/// `turn`, `across` to the right of it, seen from above.
pub struct Hall {
    at: [f64; 2],
    /// Degrees from the x axis towards the z axis.
    turn: f64,
    along: [f64; 2],
    across: [f64; 2],
    height: f64,
    wall: u32,
    windows: bool,
    /// Every track where it enters and where it leaves.
    tracks: &'static [[f64; 2]],
}
const CREAM: u32 = 0xe0d2a6;
const STONE: u32 = 0xc9c5b8;
// Place, length and tracks: the covered tracks of OpenStreetMap (ODbL). The
// wall at Jichuk follows a view from a train between Samsong and Jichuk.
// The heights, the roofs and the walls at Gunja are estimates.
pub static HALLS: [Hall; 6] = [
    // Jichuk: inspection and repair under one roof.
    Hall {
        at: [-6394., -9402.9],
        turn: 41.2,
        along: [-109., 112.],
        across: [-27., 28.],
        height: 9.6,
        wall: CREAM,
        windows: true,
        tracks: &[[-24.5, -19.7], [-16., -14.4], [-8.7, -8.6], [-3.5, -2.3], [3.7, 3.9], [11.8, 11.8], [17.2, 18.3], [24.4, 24.]],
    },
    Hall {
        at: [-6394., -9402.9],
        turn: 41.2,
        along: [-100., 111.],
        across: [-63.8, -27.2],
        height: 9.,
        wall: CREAM,
        windows: true,
        tracks: &[[-55.3, -59.8], [-41.3, -42.2], [-34.6, -36.1], [-30., -29.5]],
    },
    Hall {
        at: [-5974.5, -9319.1],
        turn: 24.3,
        along: [-193., 193.],
        across: [-31.5, 14.],
        height: 9.,
        wall: CREAM,
        windows: true,
        tracks: &[[-21.2, -27.1], [-9.9, -9.8], [-2., 0.1], [5.6, 10.]],
    },
    Hall {
        at: [-6202.8, -9356.2],
        turn: 42.8,
        along: [-19., 19.],
        across: [-6.6, 6.6],
        height: 7.2,
        wall: CREAM,
        windows: false,
        tracks: &[[-3.1, -3.1], [1.3, 3.1]],
    },
    // Gunja
    Hall {
        at: [6594.7, 721.1],
        turn: 68.8,
        along: [-113., 113.],
        across: [-26., 26.],
        height: 9.6,
        wall: STONE,
        windows: true,
        tracks: &[[-21.5, -22.], [-15.2, -15.6], [-8.2, -9.9], [-3., -4.8], [2.4, 1.2], [7.9, 7.5], [16.3, 16.3], [22., 21.9]],
    },
    Hall {
        at: [6751.7, 1077.9],
        turn: 88.8,
        along: [-106., 106.],
        across: [-18.4, 18.4],
        height: 9.,
        wall: STONE,
        windows: true,
        tracks: &[[-14., -14.4], [-3.5, -4.2], [3.9, 2.2], [8.7, 8.3], [14.4, 14.3]],
    },
];
/// Half the width of a doorway and its height above the rails.
const DOOR: [f64; 2] = [2.1, 5.7];
const DARK: u32 = 0x33373a;
const INSIDE: u32 = 0x6d6c66;
const THICK: f64 = 0.3;
/// The walls go down past the ballast.
const FOOT: f64 = -1.4;

impl Hall {
    fn direction(&self) -> [f64; 2] {
        let turn = self.turn.to_radians();
        [turn.cos(), turn.sin()]
    }
    fn world(&self, along: f64, across: f64) -> [f64; 2] {
        let [c, s] = self.direction();
        [self.at[0] + along * c - across * s, self.at[1] + along * s + across * c]
    }
    /// Origin on the rails in the middle, z along the tracks and x to the
    /// left, opposite to `across`.
    fn shape(&self) -> Geometry {
        let mut m = Shell::default();
        let half = (self.along[1] - self.along[0]) / 2.;
        let mid = (self.across[0] + self.across[1]) / 2.;
        let wide = (self.across[1] - self.across[0]) / 2.;
        let (top, eave) = (self.height, self.height - 0.9);
        let paint = color(self.wall);
        let trim = color(0xa9a391);
        for s in [-1., 1.] {
            // Outside and inside of a long wall.
            let mut wall = |x: f64, [y, v]: [f64; 2], [a, b]: [f64; 2], paint| {
                let mut corners = [[s * x, y, b], [s * x, y, a], [s * x, v, a], [s * x, v, b]];
                if s < 0. {
                    corners.reverse();
                }
                m.quad(corners, paint);
            };
            wall(wide, [eave, top], [-half, half], trim);
            if self.windows {
                let count = (half * 2. / 5.5).round();
                let pitch = half * 2. / count;
                let (low, high) = (1.5, eave - 1.1);
                wall(wide, [FOOT, low], [-half, half], paint);
                wall(wide, [high, eave], [-half, half], paint);
                for i in 0..count as i32 {
                    let a = -half + i as f64 * pitch;
                    let (p, q) = (a + pitch / 2. - 0.55, a + pitch / 2. + 0.55);
                    wall(wide, [low, high], [a, p], paint);
                    wall(wide, [low, high], [p, q], color(DARK));
                    wall(wide, [low, high], [q, a + pitch], paint);
                }
            } else {
                wall(wide, [FOOT, eave], [-half, half], paint);
            }
            let x = s * (wide - THICK);
            let mut lining = [[x, FOOT, -half], [x, FOOT, half], [x, eave, half], [x, eave, -half]];
            if s < 0. {
                lining.reverse();
            }
            m.quad(lining, color(INSIDE));
        }
        // The roof, low behind a parapet, and the ceiling.
        let slab = |m: &mut Shell, w: f64, y: f64, l: f64, up: bool, paint: u32| {
            let mut corners = [[-w, y, l], [w, y, l], [w, y, -l], [-w, y, -l]];
            if !up {
                corners.reverse();
            }
            m.quad(corners, color(paint));
        };
        slab(&mut m, wide, top, half, true, 0x9a9b97);
        slab(&mut m, wide - THICK, eave, half, false, INSIDE);
        // Raised lights along the middle of the roof.
        if self.windows {
            let count = (half / 14.).floor() as i32;
            for i in 0..count {
                let z = -half + (i as f64 + 0.5) * half * 2. / count as f64;
                m.block([0., top, z], [wide * 1.3, 1.1, 5.], 0xb4b7b5);
            }
        }
        for (end, way) in [(0, -1.), (1, 1.)] {
            let mut doors: Vec<f64> = self.tracks.iter().map(|t| mid - t[end]).collect();
            doors.sort_by(f64::total_cmp);
            let z = way * half;
            // Seen from outside, and its back from within.
            let mut plate = |[a, b]: [f64; 2], [y, v]: [f64; 2], outside, inside| {
                if b <= a {
                    return;
                }
                let face = |z: f64, ahead: bool| {
                    let mut corners = [[a, y, z], [b, y, z], [b, v, z], [a, v, z]];
                    if !ahead {
                        corners.reverse();
                    }
                    corners
                };
                m.quad(face(z, way > 0.), outside);
                m.quad(face(z - way * THICK, way < 0.), inside);
            };
            plate([-wide, wide], [DOOR[1] + 0.7, eave], paint, color(INSIDE));
            plate([-wide, wide], [eave, top], trim, color(INSIDE));
            let mut from = -wide;
            for door in doors {
                plate([from, door - DOOR[0]], [FOOT, DOOR[1] + 0.7], paint, color(INSIDE));
                // The box of the rolling shutter.
                plate([(door - DOOR[0]).max(from), door + DOOR[0]], [DOOR[1], DOOR[1] + 0.7], color(0x8b8f90), color(DARK));
                from = door + DOOR[0];
            }
            plate([from, wide], [FOOT, DOOR[1] + 0.7], paint, color(INSIDE));
        }
        m.finish()
    }
}

/// The sheds whose middle lies in a 250 m cell.
pub fn halls(b: &Batch, land: &SeoulLand, (i, j): Cell) {
    for hall in &HALLS {
        let [x, z] = hall.at;
        if ((x / 250.).floor() as i32, (z / 250.).floor() as i32) != (i, j) {
            continue;
        }
        let track = hall.tracks[hall.tracks.len() / 2];
        let [x, z] = hall.world(0., (track[0] + track[1]) / 2.);
        let Some(y) = land.siding_level(x, z) else { continue };
        let across = (hall.across[0] + hall.across[1]) / 2.;
        let [tail, head] = hall.along.map(|d| hall.world(d, across)).map(|[x, z]| v3(x, y, z));
        let mut draw = Draw::instanced(&hall.shape().into(), STABLED, vec![placed(tail, head)]);
        draw.receive_shadow = true;
        draw.cast_shadow = true;
        b.push(draw);
    }
}

#[cfg(test)]
mod tests {
    use super::super::SETS;
    use super::*;

    /// A train may stand inside or in a doorway, never in a wall.
    #[test]
    fn trains_pass_through_the_doorways() {
        for (n, hall) in HALLS.iter().enumerate() {
            let [c, s] = hall.direction();
            let local = |[x, z]: [f64; 2]| {
                let (x, z) = (x - hall.at[0], z - hall.at[1]);
                (x * c + z * s, z * c - x * s)
            };
            for (k, set) in SETS.iter().enumerate() {
                for p in set.ends.windows(2) {
                    for t in 0..40 {
                        let t = t as f64 / 40.;
                        let (along, across) = local([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t]);
                        let within = |[a, b]: [f64; 2], v: f64, room: f64| v > a - room && v < b + room;
                        if !within(hall.along, along, 0.) || !within(hall.across, across, 1.9) {
                            continue;
                        }
                        assert!(within(hall.across, across, -1.9), "set {k} in a side wall of hall {n}: {along:.1} {across:.1}");
                        for end in 0..2 {
                            if (along - hall.along[end]).abs() < 0.6 {
                                let off = hall.tracks.iter().map(|t| (t[end] - across).abs()).fold(9., f64::min);
                                assert!(off < 0.45, "set {k} beside the doorway of hall {n}: {across:.1}");
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn doorways_do_not_overlap() {
        for hall in &HALLS {
            for end in 0..2 {
                let mut at: Vec<f64> = hall.tracks.iter().map(|t| t[end]).collect();
                at.sort_by(f64::total_cmp);
                assert!(at.windows(2).all(|p| p[1] - p[0] > DOOR[0] * 2.));
                assert!(at[0] - DOOR[0] > hall.across[0] && at[at.len() - 1] + DOOR[0] < hall.across[1]);
            }
            assert!(hall.shape().triangles() < 900);
        }
    }
}
