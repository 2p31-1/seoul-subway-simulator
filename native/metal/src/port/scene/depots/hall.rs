//! The sheds over the tracks of a depot: long walls with narrow upright
//! windows and a doorway for every track, open at both ends.
use super::car::{Shell, blend};
use super::{SETS, STABLED, placed};
use crate::geom::{Geometry, Matrix4, Vector3, color, v3};
use crate::js;
use crate::material::Mat;
use crate::model::{Draw, Instance, Range};
use crate::scene::geometry::Batch;
use crate::scene::land::Cell;
use crate::scene::props::{Lod, add_changed, yard_detail as yard};
use crate::scene::seoul_land::SeoulLand;
use crate::scene::street_finish::after_dark;
use std::sync::{Arc, LazyLock};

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
    /// Of the roof and its edge, if not plain metal.
    roof: Option<u32>,
    windows: bool,
    /// Every track where it enters and where it leaves.
    tracks: Vec<[f64; 2]>,
}
const CREAM: u32 = 0xe6dfc6;
const STONE: u32 = 0xc9c5b8;
const METAL: u32 = 0xaeb3b7;
const BLUE: u32 = 0x4a7fa8;
const BRICK: u32 = 0x8a5142;
// Place, length and tracks: the covered tracks of OpenStreetMap (ODbL). The
// wall at Jichuk follows a view from a train between Samsong and Jichuk.
// Those at Dobong and Yangchon follow photographs on Wikimedia Commons: cream
// walls under a blue roof, and grey sheet. So does the shed beside Ansan station:
// brick, a steeper gable and three doors. The heights, the roofs and the walls
// elsewhere are estimates. The sheds of the other depots are in halls.txt:
// place, turn, half the length, both sides and the ends of every track.
static HALLS: LazyLock<Vec<Hall>> = LazyLock::new(|| {
    let row = |row: &str| {
        let n: Vec<f64> = row.split(' ').map(|p| p.parse().unwrap()).collect();
        let near = |x: f64, z: f64| (n[0] - x).hypot(n[1] - z) < 900.;
        let (wall, roof) = match () {
            _ if near(6695., -15173.) => (CREAM, Some(BLUE)),
            _ if near(-31978., -8120.) => (METAL, None),
            _ => (STONE, None),
        };
        Hall {
            at: [n[0], n[1]],
            turn: n[2],
            along: [-n[3], n[3]],
            across: [n[4], n[5]],
            height: 9.,
            wall,
            roof,
            windows: true,
            tracks: n[6..].chunks_exact(2).map(|p| [p[0], p[1]]).collect(),
        }
    };
    seen().into_iter().chain(include_str!("halls.txt").lines().map(row)).collect()
});
fn seen() -> Vec<Hall> {
    vec![
        // Jichuk: inspection and repair under one roof.
        Hall {
            at: [-6394., -9402.9],
            turn: 41.2,
            along: [-109., 112.],
            across: [-27., 28.],
            height: 9.6,
            wall: CREAM,
            roof: None,
            windows: true,
            tracks: vec![
                [-24.5, -19.7],
                [-16., -14.4],
                [-8.7, -8.6],
                [-3.5, -2.3],
                [3.7, 3.9],
                [11.8, 11.8],
                [17.2, 18.3],
                [24.4, 24.],
            ],
        },
        Hall {
            at: [-6394., -9402.9],
            turn: 41.2,
            along: [-100., 111.],
            across: [-63.8, -27.2],
            height: 9.,
            wall: CREAM,
            roof: None,
            windows: true,
            tracks: vec![[-55.3, -59.8], [-41.3, -42.2], [-34.6, -36.1], [-30., -29.5]],
        },
        Hall {
            at: [-5974.5, -9319.1],
            turn: 24.3,
            along: [-193., 193.],
            across: [-31.5, 14.],
            height: 9.,
            wall: CREAM,
            roof: None,
            windows: true,
            tracks: vec![[-21.2, -27.1], [-9.9, -9.8], [-2., 0.1], [5.6, 10.]],
        },
        Hall {
            at: [-6202.8, -9356.2],
            turn: 42.8,
            along: [-19., 19.],
            across: [-6.6, 6.6],
            height: 7.2,
            wall: CREAM,
            roof: None,
            windows: false,
            tracks: vec![[-3.1, -3.1], [1.3, 3.1]],
        },
        // Ansan
        Hall {
            at: [-16585.9, 26629.7],
            turn: 29.16,
            along: [-111.5, 111.5],
            across: [-11., 11.],
            height: 8.2,
            wall: BRICK,
            roof: None,
            windows: true,
            tracks: vec![[-5.2, -6.4], [0.8, -2.15], [7.2, 5.2]],
        },
        // Gunja
        Hall {
            at: [6594.7, 721.1],
            turn: 68.8,
            along: [-113., 113.],
            across: [-26., 26.],
            height: 9.6,
            wall: STONE,
            roof: None,
            windows: true,
            tracks: vec![
                [-21.5, -22.],
                [-15.2, -15.6],
                [-8.2, -9.9],
                [-3., -4.8],
                [2.4, 1.2],
                [7.9, 7.5],
                [16.3, 16.3],
                [22., 21.9],
            ],
        },
        Hall {
            at: [6751.7, 1077.9],
            turn: 88.8,
            along: [-106., 106.],
            across: [-18.4, 18.4],
            height: 9.,
            wall: STONE,
            roof: None,
            windows: true,
            tracks: vec![[-14., -14.4], [-3.5, -4.2], [3.9, 2.2], [8.7, 8.3], [14.4, 14.3]],
        },
    ]
}
/// Half the width of a doorway and its height above the rails.
const DOOR: [f64; 2] = [2.1, 5.7];
const DARK: u32 = 0x33373a;
const INSIDE: u32 = 0x6d6c66;
const THICK: f64 = 0.3;
/// The top of the concrete floor, below the rail heads.
const SLAB: f64 = -0.12;
/// The seven bars of a digit, 0.36 m wide and 0.72 m high: the top one, on
/// round to the right, and the middle one last. Then those of every digit.
const BARS: [[f64; 4]; 7] = [
    [-0.18, 0.18, 0.62, 0.72],
    [0.08, 0.18, 0.36, 0.72],
    [0.08, 0.18, 0., 0.36],
    [-0.18, 0.18, 0., 0.1],
    [-0.18, -0.08, 0., 0.36],
    [-0.18, -0.08, 0.36, 0.72],
    [-0.18, 0.18, 0.31, 0.41],
];
const SEGMENTS: [u8; 10] = [
    0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111, 0b1111111, 0b1101111,
];
/// The walls go down past the ballast.
const FOOT: f64 = -1.4;

impl Hall {
    fn direction(&self) -> [f64; 2] {
        let turn = self.turn.to_radians();
        [turn.cos(), turn.sin()]
    }
    /// Of the roof, for every metre across.
    fn rise(&self) -> f64 {
        if self.wall == BRICK { 0.35 } else { 0.05 }
    }
    fn world(&self, along: f64, across: f64) -> [f64; 2] {
        let [c, s] = self.direction();
        [self.at[0] + along * c - across * s, self.at[1] + along * s + across * c]
    }
    /// Some doors are down. Never one with a train in it.
    fn shut(&self, n: usize, end: usize) -> bool {
        let [c, s] = self.direction();
        let turned = self.tracks.len() - 1 - n;
        let mut order: Vec<_> = self.tracks.iter().map(|t| t[end]).collect();
        order.sort_by(f64::total_cmp);
        let (along, across) = (self.along[end], order[turned]);
        let blocked = SETS.iter().any(|set| {
            set.ends.windows(2).any(|p| {
                let near = |p: [f64; 2]| {
                    let (x, z) = (p[0] - self.at[0], p[1] - self.at[1]);
                    ((x * c + z * s) - along, (z * c - x * s) - across)
                };
                let ((a, q), (b, v)) = (near(p[0]), near(p[1]));
                js::min(a, b) < 1. && js::max(a, b) > -1. && js::min(q.abs(), v.abs()) < 2.5
            })
        });
        !blocked && (n * 7 + end * 3 + self.tracks.len()) % 5 < 2
    }
    /// Origin on the rails in the middle, z along the tracks and x to the
    /// left, opposite to `across`.
    fn shape(&self, fine: bool) -> Geometry {
        let mut m = Shell::default();
        let half = (self.along[1] - self.along[0]) / 2.;
        let mid = (self.across[0] + self.across[1]) / 2.;
        let wide = (self.across[1] - self.across[0]) / 2.;
        let (top, eave) = (self.height, self.height - 0.9);
        let paint = color(self.wall);
        let trim = color(if self.wall == BRICK { 0xd5d2c8 } else { self.roof.unwrap_or(0xa9a391) });
        // Concrete between the rails, out to an apron before the doors, and a
        // path along both walls. Its top lies just over the sleepers.
        m.block([0., SLAB - 1., 0.], [(wide + 1.3) * 2., 1., (half + 11.) * 2.], 0xa3a097);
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
        slab(&mut m, wide - THICK, eave, half, false, INSIDE);
        // One low gable of folded sheet with bands of light, straight from the
        // ridge to both eaves.
        let step = if fine { 2.2 } else { 11. };
        let rows = (half * 2. / step).round();
        let step = half * 2. / rows;
        let (low, high) = (top - 0.25, top + self.rise() * wide);
        for i in 0..rows as i32 {
            let z = -half + step * i as f64;
            let parts: &[(f64, f64, u32)] = if !fine {
                &[(0., 0.8, 0x8f938f), (0.8, 1., 0xcfd6d3)]
            } else if i % 5 == 4 {
                &[(0., 1., 0xcfd6d3)]
            } else if i % 2 == 0 {
                &[(0., 0.9, 0x949894), (0.9, 1., 0x6f7370)]
            } else {
                &[(0., 0.9, 0x8b8f8b), (0.9, 1., 0x6f7370)]
            };
            for (n, (a, b, paint)) in parts.iter().enumerate() {
                let paint = &match (self.roof, *paint) {
                    (Some(roof), 0x8b8f8b | 0x8f938f | 0x949894) => roof,
                    _ => *paint,
                };
                let (u, v) = (z + step * a, z + step * b);
                // Rain draws soot and rust down to the eaves, from sheet to
                // sheet more or less.
                let stain = |side: f64| {
                    let k = self.at[0] + i as f64 * 12.9898 + side * 78.233 + n as f64 * 3.7;
                    let k = (js::sin(k) * 43758.5453).rem_euclid(1.);
                    let rust = if k > 0.82 { 0x7a5a44 } else { 0x55564f };
                    (blend(*paint, 0x5e605b, 0.03 + 0.09 * k), blend(*paint, rust, 0.08 + 0.2 * k))
                };
                let (ridge, foot) = stain(0.);
                m.shaded(
                    [[-wide, low, v], [0., high, v], [0., high, u], [-wide, low, u]],
                    [foot, ridge, ridge, foot],
                );
                let (ridge, foot) = stain(1.);
                m.shaded(
                    [[0., high, v], [wide, low, v], [wide, low, u], [0., high, u]],
                    [ridge, foot, foot, ridge],
                );
            }
        }
        m.quad([[-wide, low, half], [wide, low, half], [0., high, half], [0., high, half]], paint);
        m.quad(
            [[wide, low, -half], [-wide, low, -half], [0., high, -half], [0., high, -half]],
            paint,
        );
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
            for (n, door) in doors.into_iter().enumerate() {
                plate([from, door - DOOR[0]], [FOOT, DOOR[1] + 0.7], paint, color(INSIDE));
                // The box of the rolling shutter.
                plate(
                    [(door - DOOR[0]).max(from), door + DOOR[0]],
                    [DOOR[1], DOOR[1] + 0.7],
                    color(0x8b8f90),
                    color(DARK),
                );
                if self.shut(n, end) {
                    for i in 0..if fine { 19 } else { 1 } {
                        let h = if fine { 0.3 } else { DOOR[1] };
                        let paint = if i % 2 == 0 { 0x7f8788 } else { 0x747c7d };
                        plate(
                            [door - DOOR[0], door + DOOR[0]],
                            [h * i as f64, h * (i + 1) as f64],
                            color(paint),
                            color(DARK),
                        );
                    }
                } else if fine {
                    // Striped guards inside both posts.
                    for x in [door - DOOR[0], door + DOOR[0] - 0.14] {
                        for i in 0..6 {
                            let y = 0.3 * i as f64;
                            plate(
                                [x, x + 0.14],
                                [y, y + 0.3],
                                color(if i % 2 == 0 { 0xe8b71d } else { 0x26282a }),
                                color(DARK),
                            );
                        }
                    }
                }
                from = door + DOOR[0];
            }
            plate([from, wide], [FOOT, DOOR[1] + 0.7], paint, color(INSIDE));
            // The number of the track on a white board over its door.
            if !fine {
                continue;
            }
            let mut doors: Vec<f64> = self.tracks.iter().map(|t| mid - t[end]).collect();
            doors.sort_by(f64::total_cmp);
            for (n, door) in doors.into_iter().enumerate() {
                let mut patch = |[a, b]: [f64; 2], [y, v]: [f64; 2], out: f64, paint: u32| {
                    // Across as read from outside.
                    let (a, b, z) = (door + way * a, door + way * b, z + way * out);
                    m.quad([[a, y, z], [b, y, z], [b, v, z], [a, v, z]], color(paint));
                };
                patch([-0.62, 0.62], [6.62, 7.62], 0.03, 0xf2f1ea);
                let text = (n + 1).to_string();
                for (k, digit) in text.bytes().enumerate() {
                    let x = (k as f64 - (text.len() as f64 - 1.) / 2.) * 0.52;
                    for (bar, [a, b, y, v]) in BARS.into_iter().enumerate() {
                        if SEGMENTS[(digit - b'0') as usize] >> bar & 1 == 1 {
                            patch([x + a, x + b], [6.76 + y, 6.76 + v], 0.05, 0x25282b);
                        }
                    }
                }
            }
        }
        m.finish()
    }
}

/// A fixture close by, whose lamps burn after dark only.
fn detail(b: &Batch, at: Vector3, build: impl Fn(&Batch, Lod)) {
    let flood = after_dark(&b.kit, Mat::LAMP);
    add_changed(b, at, "depot fixtures", |key| if key == Mat::LAMP { flood } else { key }, build);
}
/// The model of a fixture close by and `plain` beyond its reach.
fn fixture(b: &Batch, at: Vector3, plain: Option<(&Arc<Geometry>, Instance, f64)>, build: impl Fn(&Batch, Lod)) {
    detail(b, at, build);
    if let Some((shape, instance, far)) = plain {
        let mut draw = Draw::instanced(shape, STABLED, vec![instance]);
        draw.receive_shadow = true;
        draw.cast_shadow = true;
        b.push_within(
            draw,
            Range {
                center: at,
                near: 80.,
                far,
                hysteresis: 0.,
            },
        );
    }
}
/// The sheds whose middle lies in a 250 m cell.
pub fn halls(b: &Batch, land: &SeoulLand, (i, j): Cell) {
    for hall in HALLS.iter() {
        let [x, z] = hall.at;
        if ((x / 250.).floor() as i32, (z / 250.).floor() as i32) != (i, j) {
            continue;
        }
        let track = hall.tracks[hall.tracks.len() / 2];
        let [x, z] = hall.world(0., (track[0] + track[1]) / 2.);
        let Some(y) = land.siding_level(x, z) else { continue };
        let across = (hall.across[0] + hall.across[1]) / 2.;
        let [tail, head] = hall.along.map(|d| hall.world(d, across)).map(|[x, z]| v3(x, y, z));
        let instance = placed(tail, head);
        let center = v3(x, y, z);
        for (fine, near, far) in [(true, 0., 520.), (false, 520., 1e6)] {
            let mut draw = Draw::instanced(&hall.shape(fine).into(), STABLED, vec![instance.clone()]);
            draw.receive_shadow = true;
            draw.cast_shadow = true;
            b.push_within(
                draw,
                Range {
                    center,
                    near,
                    far,
                    hysteresis: 0.,
                },
            );
        }
        // Tubes over the tracks behind each doorway.
        let yaw = js::atan2(head.x - tail.x, head.z - tail.z);
        for track in &hall.tracks {
            for (end, way) in [(0, 1.), (1, -1.)] {
                for k in 0..3 {
                    let along = hall.along[end] + way * (6. + 12. * k as f64);
                    let share = (along - hall.along[0]) / (hall.along[1] - hall.along[0]);
                    let [x, z] = hall.world(along, track[0] + (track[1] - track[0]) * share + 2.2);
                    b.block(Mat::LAMP, x, y + hall.height - 1.1, z, 0.24, 0.1, 4., 0xf3f0e2, yaw);
                }
            }
        }
        let turned = |at: Vector3| {
            let mut m = Matrix4::new();
            m.make_rotation_y(-hall.turn.to_radians()).set_position(at.x, at.y, at.z);
            Instance::new(&m, [1.; 3])
        };
        // Ventilators on the ridge.
        if hall.windows {
            let vent = Arc::new(vent());
            let high = y + hall.height + hall.rise() * (hall.across[1] - hall.across[0]) / 2.;
            for k in 0..((hall.along[1] - hall.along[0]) / 24.) as u32 {
                let [x, z] = hall.world(hall.along[0] + 12. + 24. * k as f64, across);
                let at = v3(x, high, z);
                fixture(b, at, Some((&vent, turned(at), 520.)), |b, lod| {
                    yard::roof_vent(b, at, yaw, k, lod);
                });
            }
        }
        let rooms = Arc::new(annex());
        for (k, ([x, z], out)) in annexes(hall, land).into_iter().enumerate() {
            let at = v3(x, y, z);
            fixture(b, at, Some((&rooms, turned(at), 900.)), |b, lod| {
                yard::annex(b, at, out, k as u32, lod);
            });
        }
        // Lamps on the end walls, beside the number of every other door.
        for (end, way) in [(0, -1.), (1, 1.)] {
            let [c, s] = hall.direction();
            for (k, track) in hall.tracks.iter().enumerate().step_by(2) {
                let [x, z] = hall.world(hall.along[end], track[end] + 1.25);
                let at = v3(x, y + 7.1, z);
                fixture(b, at, None, |b, lod| {
                    yard::work_light(b, at, js::atan2(way * c, way * s), k as u32, lod, true);
                });
            }
        }
        let places = lights(hall, land);
        let far_mast = Arc::new(mast());
        let glare = {
            let mut m = Shell::default();
            m.block([0., 0., 0.], [2.4, 0.07, 2.9], 0xffffff);
            Arc::new(m.finish())
        };
        for (k, [x, z]) in places.into_iter().enumerate() {
            let at = v3(x, y, z);
            // Measured from the lamps, not from the foot.
            let top = v3(x, y + 24., z);
            detail(b, top, |b, lod| {
                yard::light_tower(b, at, yaw + js::PI / 2., k as u32, lod, true);
            });
            let range = Range {
                center: top,
                near: 80.,
                far: 900.,
                hysteresis: 0.,
            };
            let mut draw = Draw::instanced(&far_mast, STABLED, vec![turned(at)]);
            draw.receive_shadow = true;
            draw.cast_shadow = true;
            b.push_within(draw, range);
            let mut lamp = turned(v3(x, y + 24.46, z));
            lamp.color = [1., 0.88, 0.67];
            b.push_within(Draw::instanced(&glare, after_dark(&b.kit, Mat::LAMP), vec![lamp]), range);
        }
    }
}
/// A plain cap for a ventilator seen from afar.
fn vent() -> Geometry {
    let mut m = Shell::default();
    // Turned with the shed: x along the ridge.
    m.block([0., -0.1, 0.], [1.6, 0.9, 1.1], 0xb4b7b5);
    m.finish()
}
/// Length, depth and height of the rooms built against a long wall.
const ANNEX: [f64; 3] = [16., 3.4, 3.5];
/// Where they fit between the wall and the nearest siding, one a side, and
/// the way they face.
fn annexes(hall: &Hall, land: &SeoulLand) -> Vec<([f64; 2], f64)> {
    let mut out = vec![];
    let [c, s] = hall.direction();
    if hall.along[1] - hall.along[0] < 80. {
        return out;
    }
    for (side, way) in [(0, -1.), (1, 1.)] {
        let across = hall.across[side] + way * (ANNEX[1] / 2. + 0.02);
        let free = |along: &f64| {
            (-4..=4).all(|k| {
                // The step before the door stands out a little more.
                let [x, z] = hall.world(along + ANNEX[0] / 8. * k as f64, across + way * (ANNEX[1] / 2. + 0.4));
                !land.siding_near(x, z, 2.6)
            })
        };
        let places = (0..9).map(|k| (hall.along[0] + hall.along[1]) / 2. + [1., -1.][k % 2] * 9. * k.div_ceil(2) as f64);
        let fits = |along: &f64| along - ANNEX[0] / 2. > hall.along[0] + 2. && along + ANNEX[0] / 2. < hall.along[1] - 2.;
        out.extend(
            places
                .filter(fits)
                .find(free)
                .map(|along| (hall.world(along, across), js::atan2(-way * s, way * c))),
        );
    }
    out
}
/// Offices and stores under a flat roof, x along the shed, seen from afar.
/// An estimate.
fn annex() -> Geometry {
    let mut m = Shell::default();
    let [long, deep, high] = ANNEX;
    m.block([0., FOOT, 0.], [long, high - FOOT, deep], 0xb9b4a5);
    m.block([0., high, 0.], [long + 0.3, 0.22, deep], 0x8c8f8c);
    for i in 0..6 {
        let x = -long / 2. + 1.5 + 2.6 * i as f64;
        let ([y, h], w, paint) = if i == 2 {
            ([0., 2.2], 1., 0x5d6a70)
        } else {
            ([1.05, 1.15], 1.5, DARK)
        };
        m.block([x, y, 0.], [w, h, deep + 0.05], paint);
    }
    for x in [-4.8, 1.1, 5.6] {
        m.block([x, high + 0.22, 0.], [0.95, 0.75, 0.5], 0xc3c6c2);
    }
    m.finish()
}
/// Clear places for the light masts, near the four corners of a shed.
fn lights(hall: &Hall, land: &SeoulLand) -> Vec<[f64; 2]> {
    let clear = |[x, z]: &[f64; 2]| !land.siding_near(*x, *z, 2.6);
    let mut out = vec![];
    for (end, way) in [(0, -1.), (1, 1.)] {
        for (side, out_) in [(0, -1.), (1, 1.)] {
            let at = |k: i32| {
                hall.world(
                    hall.along[end] + way * (9. + 4. * (k / 6) as f64),
                    hall.across[side] + out_ * (1.5 + (k % 6) as f64),
                )
            };
            out.extend((0..36).map(at).find(clear));
        }
    }
    out
}
/// A lattice mast of 24 m with a ring of floodlights. The height is an
/// estimate.
fn mast() -> Geometry {
    let mut m = Shell::default();
    let steel = 0x9aa0a1;
    m.block([0., -1., 0.], [1.7, 1.5, 1.7], 0x9c988d);
    for i in 0..8 {
        let (y, w) = (0.5 + 3. * i as f64, 0.62 - 0.045 * i as f64);
        m.block([0., y, 0.], [w, 3., w], steel);
    }
    m.block([0., 24.3, 0.], [3.2, 0.16, 3.2], 0x7e8485);
    for x in [-1.1, 0., 1.1] {
        for z in [-1.45, 1.45] {
            m.block([x, 24.5, z], [0.62, 0.46, 0.3], 0x3d4244);
        }
    }
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::super::SETS;
    use super::*;

    /// A train may stand inside or in a doorway, never in a wall. None of the rows stands
    /// inside today, so what is counted are the places close to a hall.
    #[test]
    fn trains_pass_through_the_doorways() {
        let mut near = 0_usize;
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
                        near += usize::from(within(hall.along, along, 20.) && within(hall.across, across, 20.));
                        if !within(hall.along, along, 0.) || !within(hall.across, across, 1.9) {
                            continue;
                        }
                        assert!(
                            within(hall.across, across, -1.9),
                            "set {k} in a side wall of hall {n}: {along:.1} {across:.1}"
                        );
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
        assert!(near > 0, "no train stands near a hall");
    }
    #[test]
    fn doorways_do_not_overlap() {
        assert!(mast().triangles() < 200 && annex().triangles() < 200);
        for hall in HALLS.iter() {
            for end in 0..2 {
                let mut at: Vec<f64> = hall.tracks.iter().map(|t| t[end]).collect();
                at.sort_by(f64::total_cmp);
                assert!(at.windows(2).all(|p| p[1] - p[0] > DOOR[0] * 2.));
                assert!(at[0] - DOOR[0] > hall.across[0] && at[at.len() - 1] + DOOR[0] < hall.across[1]);
            }
            let [fine, plain] = [true, false].map(|f| hall.shape(f).triangles());
            assert!(fine < 9000 && plain < 2000, "{fine} {plain}");
        }
    }
}
