//! Korean traffic signal hardware. Measurements are estimates against the
//! existing lamp pitch, not a survey. Local +Z looks at the approaching
//! observer. The fixed faces are unlit, including the unpowered LED masks.
//! RoadCrossings alone owns colour, phasing, countdown and flashing.
//!
//! A head is centred at its fixing, with the row of vehicle lights at y=0.
//! The mast and arm share a foot. Use the same orientation for arm and
//! heads, and a signed reach for the side of the arm. The head positions
//! belong to the road. At a divided crossing the pedestrian front may be
//! at a right angle to the vehicle front. No head is duplicated here.
use super::super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::super::{Batch, Frame, Lod, Mat, Vector3, js};
use crate::scene::street_signals::{HEAD_HEIGHT, LENS_PITCH};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// One hanging unit, repeated across lanes as required (Gunja).
    HungThree,
    HungFour,
    /// The support is below the lamps (Namdong Indus Park).
    RaisedThree,
    RaisedFour,
    /// Independently aimed auxiliary head. Estimated rear clamps, mast
    /// centre 0.34 m behind the origin. Reuse the parent's indication.
    RepeaterThree,
    RepeaterFour,
    /// Two walking indications. The last variant also has a digit module.
    Walk,
    WalkTimer,
    /// Ground origin. The shorter mast carries walking indications only.
    Mast,
    WalkMast,
}
use Signal::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indication {
    Red,
    Amber,
    Left,
    Green,
    Stand,
    Walk,
    Seconds,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub indication: Indication,
    /// Centre of the host's light, in the local frame of the head.
    pub center: P,
}

pub const VEHICLE_HEIGHT: f64 = HEAD_HEIGHT;
pub const PEDESTRIAN_HEIGHT: f64 = 2.40;
/// Distance from the mast to the centre of the walking head along +Z.
pub const WALK_OFFSET: f64 = 0.21;
pub const REPEATER_OFFSET: f64 = 0.34;
/// Unlit seven-segment tracks are centred on these offsets for two
/// digits. The host centres a single remaining digit at x=0.
pub const DIGIT_X: [f64; 2] = [-0.079, 0.079];
const CAR_Z: f64 = 0.176;
const WALK_Z: f64 = 0.365 - WALK_OFFSET;
const GAP: f64 = 6.10 - VEHICLE_HEIGHT;
const MAST_H: f64 = 7.13;
const SHORT_H: f64 = 3.04;
const STEEL: u32 = 0x7e8789;
const CLAMP: u32 = 0x9ba5a5;
const BLACK: u32 = 0x202528;
const LIP: u32 = 0x32383a;
const INSIDE: u32 = 0x101518;

const fn vehicle(mark: Indication, column: f64) -> Face {
    Face {
        indication: mark,
        center: [column * LENS_PITCH, 0., CAR_Z],
    }
}
const THREE: [Face; 3] = [
    vehicle(Indication::Red, -1.),
    vehicle(Indication::Amber, 0.),
    vehicle(Indication::Green, 1.),
];
const FOUR: [Face; 4] = [
    vehicle(Indication::Red, -1.5),
    vehicle(Indication::Amber, -0.5),
    vehicle(Indication::Left, 0.5),
    vehicle(Indication::Green, 1.5),
];
const PEOPLE: [Face; 3] = [
    Face {
        indication: Indication::Stand,
        center: [0., 0.20, WALK_Z],
    },
    Face {
        indication: Indication::Walk,
        center: [0., -0.20, WALK_Z],
    },
    Face {
        indication: Indication::Seconds,
        center: [0., -0.62, WALK_Z],
    },
];

impl Signal {
    pub const ALL: [Self; 10] = [
        HungThree,
        HungFour,
        RaisedThree,
        RaisedFour,
        RepeaterThree,
        RepeaterFour,
        Walk,
        WalkTimer,
        Mast,
        WalkMast,
    ];

    pub fn faces(self) -> &'static [Face] {
        match self {
            HungThree | RaisedThree | RepeaterThree => &THREE,
            HungFour | RaisedFour | RepeaterFour => &FOUR,
            Walk => &PEOPLE[..2],
            WalkTimer => &PEOPLE,
            Mast | WalkMast => &[],
        }
    }

    /// Height from the foot to the arm axis. The lamps stay at the same
    /// height even if a different mount is selected.
    pub fn arm_height(self) -> Option<f64> {
        match self {
            HungThree | HungFour => Some(VEHICLE_HEIGHT + GAP),
            RaisedThree | RaisedFour => Some(VEHICLE_HEIGHT - GAP),
            _ => None,
        }
    }
}

struct Part {
    mesh: Made,
    bounds: [P; 2],
}

fn part(kind: Signal, lod: Lod) -> &'static Part {
    // Build just the requested shell. The attachment point can be well
    // inside the local bounds, and bounds() scans all vertices of Made.
    static PARTS: [[OnceLock<Part>; 2]; Signal::ALL.len()] = [const { [const { OnceLock::new() }; 2] }; Signal::ALL.len()];
    let near = lod == Lod::Near;
    PARTS[kind as usize][near as usize].get_or_init(|| {
        let mut f = Form::default();
        match kind {
            Mast | WalkMast => mast(&mut f, near, kind == Mast),
            Walk | WalkTimer => walking(&mut f, near, kind),
            _ => head(&mut f, near, kind),
        }
        let mesh = f.done();
        Part {
            bounds: mesh.bounds(),
            mesh,
        }
    })
}

pub fn bounds(kind: Signal, lod: Lod) -> [P; 2] {
    part(kind, lod).bounds
}

pub fn triangles(kind: Signal, lod: Lod) -> usize {
    part(kind, lod).mesh.triangles()
}

/// The unlit lenses are glossy in daylight but never tied to street lamps.
pub fn draw(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Signal) -> [P; 2] {
    let part = part(kind, lod);
    part.mesh.put(b, p, yaw);
    part.bounds
}

// From the side the brim runs farther forward at the crown, curving
// back below the lens centreline. Both sides of the sheet and its rolled
// leading edge remain visible at glancing angles.
fn visor(f: &mut Form, near: bool, x: f64) {
    let steps = if near { 18 } else { 8 };
    let row = |i: usize| {
        let (s, c) = js::sin_cos((i as f64 / steps as f64 - 0.5) * 3.55);
        let nose = 0.232 + 0.15 * c;
        let at = |r: f64, z| [x + r * s, r * c, z];
        [at(0.199, 0.122), at(0.190, 0.122), at(0.190, nose), at(0.182, nose)]
    };
    let [a, b, c, d] = row(0);
    f.quad(MATTE, LIP, [a, b, d, c]);
    for i in 0..steps {
        let ([a, b, c, d], [e, g, h, k]) = (row(i), row(i + 1));
        f.quad(MATTE, BLACK, [a, c, h, e]);
        f.quad(MATTE, INSIDE, [b, g, k, d]);
        f.quad(GLOSSY, LIP, [c, d, k, h]);
        f.quad(MATTE, BLACK, [a, e, g, b]);
    }
    let [a, b, c, d] = row(steps);
    f.quad(MATTE, LIP, [a, c, d, b]);
}

fn lens(f: &mut Form, near: bool, face: Face) {
    let x = face.center[0];
    // Turn the axis from Y to Z, keeping the winding. Forward glass
    // stops before the nearest moving disc at z=.176-.085*.24/2.
    f.moved(
        |[u, v, w]| [x + u, -w, v],
        |f| {
            let n = if near { 24 } else { 12 };
            let profile: &[(f64, f64)] = if near {
                &[(0.193, 0.111), (0.189, 0.144), (0.181, 0.153), (0.168, 0.153), (0.165, 0.138)]
            } else {
                &[(0.193, 0.111), (0.170, 0.145)]
            };
            f.turned(MATTE, 0x080d10, [0.; 3], profile, n);
            f.turned(LENS, 0x121a1d, [0.; 3], &[(0.166, 0.134), (0.162, 0.154), (0., 0.156)], n);
        },
    );
    visor(f, near, x);
    // A dark arrow matrix is discernible even when unpowered. It is
    // recessed behind the host's centre stroke and both angled strokes.
    if near || face.indication == Indication::Left {
        let tint = match face.indication {
            Indication::Red => 0x342222,
            Indication::Amber => 0x342e21,
            Indication::Left => 0x26423b,
            _ => 0x19322b,
        };
        for i in -6_i32..=6 {
            for j in -6_i32..=6 {
                if i * i + j * j > 41 {
                    continue;
                }
                if face.indication == Indication::Left
                    && !(j == 0 && i.abs() <= 5 || (1..=4).contains(&j.abs()) && i == j.abs() - 5)
                {
                    continue;
                }
                let (u, v) = (x + f64::from(i) * 0.022, f64::from(j) * 0.022);
                let r = if face.indication == Indication::Left { 0.010 } else { 0.006 };
                f.quad(
                    MATTE,
                    tint,
                    [[u - r, v, 0.160], [u, v - r, 0.160], [u + r, v, 0.160], [u, v + r, 0.160]],
                );
            }
        }
    }
}

// Gunja: several dark horizontal heads, each with two short hangers.
// Bucheon Stadium: four bays, width about four times height, a tubular
// arm above and short looped wires under the end. Sizes of hardware est.
fn head(f: &mut Form, near: bool, kind: Signal) {
    let faces = kind.faces();
    let width = faces.len() as f64 * LENS_PITCH + 0.075;
    let half = width / 2.;
    let edge = if near { 0.012 } else { 0. };
    f.block(MATTE, BLACK, [0.; 3], [width, 0.49, 0.232], edge);
    f.block(MATTE, LIP, [0., 0., 0.120], [width - 0.044, 0.436, 0.022], edge * 0.5);
    for &face in faces {
        lens(f, near, face);
        if near {
            let x = face.center[0];
            // Removable rear door, recessed latch and four screw heads.
            f.block(MATTE, 0x2c3133, [x, 0., -0.118], [0.414, 0.403, 0.030], 0.009);
            f.block(MATTE, BLACK, [x + 0.17, -0.01, -0.137], [0.035, 0.056, 0.014], 0.003);
            for dx in [-0.184, 0.184] {
                for y in [-0.177, 0.177] {
                    f.rod(METAL, 0x687072, [x + dx, y, -0.131], [x + dx, y, -0.139], 0.008, 6);
                }
            }
        }
    }
    for s in [-1., 1.] {
        f.block(MATTE, LIP, [0., 0.246 * s, 0.], [width + 0.020, 0.022, 0.249], edge * 0.5);
    }
    if let Some(axis) = kind.arm_height() {
        let lift = axis - VEHICLE_HEIGHT;
        for x in [-0.3 * width, 0.3 * width] {
            f.block(MATTE, BLACK, [x, lift * 0.78, 0.], [0.068, 0.186, 0.084], edge);
            // A clamp around the beam, with a retaining pin.
            f.rod(
                METAL,
                CLAMP,
                [x - 0.052, lift, 0.],
                [x + 0.052, lift, 0.],
                0.084,
                if near { 14 } else { 8 },
            );
            if near {
                f.rod(METAL, STEEL, [x, lift * 0.71, -0.056], [x, lift * 0.71, 0.056], 0.016, 6);
            }
        }
        if near {
            // Flexible lead on the back, clear of the cantilever.
            let x = half - 0.154;
            f.tube(
                MATTE,
                0x171b1d,
                &[
                    [x, 0.075, -0.13],
                    [x + 0.064, 0.016, -0.184],
                    [x + 0.126, -0.038, -0.183],
                    [x + 0.192, -0.014, -0.141],
                    [x + 0.201, lift * 0.66, -0.108],
                    [x + 0.161, lift, -0.042],
                ],
                [0.009; 2],
                6,
            );
        }
    } else {
        // Narrow standoff for an auxiliary head, independent of the boom.
        for y in [-0.126, 0.126] {
            f.block(METAL, STEEL, [0., y, -0.197], [0.11, 0.062, 0.17], edge);
            f.turned(
                METAL,
                CLAMP,
                [0., y - 0.031, -REPEATER_OFFSET],
                &[(0.119, 0.), (0.119, 0.062)],
                if near { 16 } else { 8 },
            );
        }
    }
}

// A folded sheet over a square display. From the side it drops behind
// the face of the next indication. The leading edge and underside have
// distinct tones. Three stacked hoods seen at Namdong and Hogupo.
fn walk_hood(f: &mut Form, y: f64, near: bool) {
    f.block(
        MATTE,
        LIP,
        [0., y + 0.180, 0.236],
        [0.398, 0.018, 0.22],
        if near { 0.005 } else { 0. },
    );
    f.moved(
        |[x, y, z]| [z, y, -x],
        |f| {
            for x in [-0.186, 0.197] {
                f.slab(
                    MATTE,
                    BLACK,
                    &[
                        [-0.337, y + 0.159],
                        [-0.145, y - 0.096],
                        [-0.119, y - 0.096],
                        [-0.119, y + 0.176],
                        [-0.337, y + 0.176],
                    ],
                    x,
                    0.011,
                );
            }
        },
    );
}

// Seven dark strips behind each of the existing seven lit segments.
fn counter(f: &mut Form, y: f64) {
    for x in DIGIT_X {
        for dy in [-0.122, 0., 0.122] {
            f.block(MATTE, 0x1d272a, [x, y + dy, 0.141], [0.112, 0.018, 0.006], 0.);
        }
        for dx in [-0.056, 0.056] {
            for dy in [-0.061, 0.061] {
                f.block(MATTE, 0x1e292c, [x + dx, y + dy, 0.141], [0.016, 0.100, 0.006], 0.);
            }
        }
    }
}

fn walking(f: &mut Form, near: bool, kind: Signal) {
    let bevel = if near { 0.014 } else { 0. };
    for face in kind.faces() {
        let y = face.center[1];
        f.block(MATTE, BLACK, [0., y, 0.], [0.395, 0.393, 0.25], bevel);
        f.block(MATTE, LIP, [0., y, 0.126], [0.375, 0.365, 0.012], bevel * 0.25);
        // No part of the glass may intersect the moving LEDs at z=.155.
        f.block(LENS, INSIDE, [0., y, 0.134], [0.345, 0.331, 0.012], bevel * 0.25);
        walk_hood(f, y, near);
        if near {
            if face.indication == Indication::Seconds {
                counter(f, y);
            } else {
                // Rows of small unpowered diodes leave no persistent ghost
                // figure when the crossing starts to flash.
                for i in -6_i32..=6 {
                    for j in -6_i32..=6 {
                        let (x, v) = (f64::from(i) * 0.023, y + f64::from(j) * 0.023);
                        f.quad(
                            MATTE,
                            0x192124,
                            [
                                [x - 0.005, v, 0.143],
                                [x, v - 0.005, 0.143],
                                [x + 0.005, v, 0.143],
                                [x, v + 0.005, 0.143],
                            ],
                        );
                    }
                }
            }
            for x in [-0.198, 0.198] {
                for dy in [-0.116, 0.116] {
                    f.block(MATTE, LIP, [x, y + dy, 0.056], [0.015, 0.064, 0.042], 0.004);
                }
            }
        }
    }
    // A single back spine also supports the optional lowest module.
    let timer = kind == WalkTimer;
    f.block(
        METAL,
        STEEL,
        [0., if timer { -0.20 } else { 0. }, -0.127],
        [0.132, if timer { 1.15 } else { 0.76 }, 0.041],
        bevel * 0.75,
    );
    for y in [-0.33, 0.33] {
        f.turned(
            METAL,
            CLAMP,
            [0., y - 0.03, -WALK_OFFSET],
            &[(0.121, 0.), (0.121, 0.060)],
            if near { 16 } else { 8 },
        );
        if near {
            f.rod(METAL, STEEL, [-0.139, y, -0.163], [0.139, y, -0.163], 0.011, 6);
        }
    }
}

// #59819: broad flat shoe, narrow radial webs and exposed anchor nuts,
// a smooth tapered grey shaft and a short cap. The 7.13 / 3.04 heights
// and the shaft diameters are those of street_signals::fixtures.
fn mast(f: &mut Form, near: bool, tall: bool) {
    let h = if tall { MAST_H } else { SHORT_H };
    let n = if near { 20 } else { 10 };
    f.block(
        METAL,
        0x525a5d,
        [0., 0.021, 0.],
        [0.435, 0.042, 0.435],
        if near { 0.008 } else { 0. },
    );
    f.turned(METAL, STEEL, [0.; 3], &[(0.117, 0.035), (0.078, h - 0.07)], n);
    f.turned(
        METAL,
        CLAMP,
        [0.; 3],
        &[(0.084, h - 0.083), (0.084, h - 0.020), (0.066, h), (0., h)],
        n,
    );
    for i in 0..8 {
        let turn = js::PI * i as f64 / 4.;
        f.at([0.; 3], turn, |f| {
            f.slab(
                METAL,
                0x686f73,
                &[[0.104, 0.04], [0.202, 0.04], [0.202, 0.066], [0.124, 0.336], [0.104, 0.336]],
                0.006,
                0.012,
            );
        });
        if near {
            f.at([0.; 3], turn + js::PI / 8., |f| {
                f.turned(METAL, 0x626b6d, [0.177, 0.041, 0.], &[(0.022, 0.), (0.022, 0.007)], 10);
                f.turned(
                    METAL,
                    CLAMP,
                    [0.177, 0.046, 0.],
                    &[(0.015, 0.), (0.015, 0.023), (0.011, 0.026)],
                    6,
                );
            });
        }
    }
    if near {
        // Narrow access panel on the back, outside the button footprint.
        let r = 0.117 - 0.039 * 0.66 / h;
        f.block(METAL, 0x646f72, [0., 0.66, -r + 0.006], [0.121, 0.274, 0.023], 0.006);
        f.block(METAL, 0x8e9695, [0., 0.66, -r], [0.105, 0.258, 0.020], 0.005);
        f.rod(METAL, 0x3a4142, [0., 0.759, -r], [0., 0.759, -r - 0.015], 0.009, 6);
    }
}

/// Cantilever for one or more hanging or raised heads. `p` is the same
/// foot as `Signal::Mast`, signed `reach` runs along local X to the tip.
/// The arm and mast are drawn once each regardless of the number of heads.
/// Return the arm's conservative, local bounds. Reject a missing span or a
/// head with no arm before submitting anything.
pub fn arm(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Signal, reach: f64) -> Option<[P; 2]> {
    let h = kind.arm_height()?;
    let span = reach.abs();
    if !span.is_finite() || span < 0.50 || !yaw.is_finite() || ![p.x, p.y, p.z].iter().all(|c| c.is_finite()) {
        return None;
    }
    let f = Frame::new(b, p, yaw);
    let sign = reach.signum();
    let rod = |a: P, c: P, r, tint: u32| {
        let at = |[x, y, z]: P| f.at(sign * x, y, z);
        b.rod(Mat::BASE, at(a), at(c), r, tint, 0.);
    };
    // In the raised form the guy passes *behind* the lamps. Both anchors
    // must then reach the offset plane, including at middle distance.
    let z = if h < VEHICLE_HEIGHT { -0.237 } else { 0. };
    let end = span - 0.18;
    rod([0., h, 0.], [span, h, 0.], 0.067, STEEL);
    rod([0., h - 0.15, 0.], [0., h + 0.15, 0.], 0.126, 0x535e63);
    rod([0., h, 0.], [0.31, h, 0.], 0.087, 0x666e71);
    rod([0., 6.94, 0.], [0., 7.05, 0.], 0.103, CLAMP);
    rod([0., 7.01, 0.], [0.12, 7.01, z], 0.032, STEEL);
    rod([end, h, 0.], [end, h + 0.063, z], 0.035, CLAMP);
    rod([0.12, 7.01, z], [end, h + 0.063, z], 0.014, 0x42484a);
    if lod == Lod::Near {
        for x in [0.148, 0.272] {
            rod([x, h - 0.093, 0.], [x, h + 0.093, 0.], 0.014, CLAMP);
        }
        rod([span - 0.04, h, 0.], [span + 0.008, h, 0.], 0.071, CLAMP);
        // Turnbuckle and the two clevis pins at the ends of the guy.
        let tx = 0.12 + (end - 0.12) * 0.22;
        rod([0.12, 7.01, z], [tx, 7.01 + (h + 0.063 - 7.01) * 0.22, z], 0.026, 0x848e91);
        for [x, y] in [[0.12, 7.01], [end, h + 0.063]] {
            rod([x, y, z - 0.044], [x, y, z + 0.044], 0.018, CLAMP);
        }
    }
    let [lo, hi] = if sign > 0. {
        [-0.126, span + 0.008]
    } else {
        [-span - 0.008, 0.126]
    };
    Some([[lo, h - 0.15, (z - 0.045).min(-0.126)], [hi, 7.05, 0.126]])
}

/// Cylinders are shared across spans. Counts exclude the mast and heads.
pub fn arm_triangles(lod: Lod) -> usize {
    let count = if lod == Lod::Near { 13 } else { 7 };
    count * super::super::UNITS.tube.triangles()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::model::Shape;
    use crate::scene::props::form::volume;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::{LED, street_materials};

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-5, "{a} differs from {b}");
    }

    #[test]
    fn two_approaches_keep_the_hosts_red_and_arrow_on_the_correct_sides() {
        let b = batch();
        let (dx, dz) = (0.6, -0.8);
        for sign in [-1., 1.] {
            let vehicle = Frame::new(&b, v3(0., VEHICLE_HEIGHT, 0.), js::atan2(-sign * dx, -sign * dz));
            for head in [HungThree, HungFour, RaisedThree, RaisedFour, RepeaterThree, RepeaterFour] {
                let faces = head.faces();
                assert_eq!(faces[0].indication, Indication::Red);
                assert_eq!(faces[1].indication, Indication::Amber);
                if faces.len() == 4 {
                    assert_eq!(faces[2].indication, Indication::Left);
                }
                assert_eq!(faces.last().unwrap().indication, Indication::Green);
                for (i, face) in faces.iter().enumerate() {
                    let q = sign * (i as f64 - (faces.len() - 1) as f64 / 2.) * LENS_PITCH;
                    let [x, y, z] = face.center;
                    let p = vehicle.at(x, y, z);
                    close(p.x, -sign * dx * 0.176 - dz * q);
                    close(p.z, -sign * dz * 0.176 + dx * q);
                    close(p.y, HEAD_HEIGHT);
                }
            }
            let origin = v3(sign * dz * WALK_OFFSET, PEDESTRIAN_HEIGHT, -sign * dx * WALK_OFFSET);
            let walking = Frame::new(&b, origin, js::atan2(sign * dz, -sign * dx));
            assert_eq!(Walk.faces(), &WalkTimer.faces()[..2]);
            for (face, height) in WalkTimer.faces().iter().zip([2.60, 2.20, 1.78]) {
                let [x, y, z] = face.center;
                let p = walking.at(x, y, z);
                close(p.x, sign * dz * 0.365);
                close(p.z, -sign * dx * 0.365);
                close(p.y, height);
            }
        }
    }

    #[test]
    fn lit_planes_clear_the_dark_glass_and_the_hoods() {
        for kind in Signal::ALL {
            for lod in [Lod::Near, Lod::Mid] {
                let b = batch();
                draw(&b, v3(0., 0., 0.), 0., lod, kind);
                for draw in b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("signal geometry")
                    };
                    for vertex in &g.vertices {
                        let [x, y, z] = vertex.position.map(f64::from);
                        assert!(vertex.normal.iter().all(|v| v.is_finite()));
                        for face in kind.faces() {
                            let [u, v, w] = face.center;
                            if matches!(kind, Walk | WalkTimer) {
                                if (x - u).abs() <= 0.149 && (y - v).abs() <= 0.144 {
                                    assert!(z < w - 0.007, "{kind:?} {x} {y} {z}");
                                }
                            } else if (x - u).hypot(y - v) <= 0.157 {
                                assert!(z < w - 0.0102, "{kind:?} {x} {y} {z}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bounds_and_static_triangle_limits() {
        for kind in Signal::ALL {
            let (limit, mid) = match kind {
                HungThree | RaisedThree | RepeaterThree => (3500, 620),
                HungFour | RaisedFour | RepeaterFour => (4200, 820),
                Walk => (2000, 240),
                WalkTimer => (2700, 320),
                Mast | WalkMast => (1100, 240),
            };
            for (lod, maximum) in [(Lod::Near, limit), (Lod::Mid, mid)] {
                let [lo, hi] = bounds(kind, lod);
                let n = triangles(kind, lod);
                assert!(n > 0 && n <= maximum, "{kind:?} {lod:?}: {n}");
                assert!(volume(&part(kind, lod).mesh) > 0.);
                match kind {
                    Mast | WalkMast => {
                        close(lo[1], 0.);
                        close(hi[1], if kind == Mast { MAST_H } else { SHORT_H });
                    }
                    Walk | WalkTimer => {
                        close(hi[1], 0.3965);
                        close(lo[1], if kind == Walk { -0.3965 } else { -0.8165 });
                    }
                    _ => {
                        let width = kind.faces().len() as f64 * LENS_PITCH + 0.075;
                        assert!(hi[0] - lo[0] >= width && hi[0] - lo[0] < width + 0.08);
                    }
                }
            }
        }
    }

    #[test]
    fn arms_match_both_mounts_and_decline_invalid_spans() {
        let p = v3(0., 0., 0.);
        for lod in [Lod::Near, Lod::Mid] {
            let b = batch();
            for bad in [f64::NAN, 0., f64::INFINITY] {
                assert!(arm(&b, p, 0., lod, HungThree, bad).is_none());
            }
            for other in [Walk, WalkTimer, RepeaterThree, RepeaterFour, Mast, WalkMast] {
                assert!(arm(&b, p, 0., lod, other, 4.).is_none());
            }
            assert!(b.finish().draws.is_empty());
            for (head, span) in [(RaisedThree, -3.2), (HungFour, 10.5)] {
                let b = batch();
                let [lo, hi] = arm(&b, p, 0., lod, head, span).unwrap();
                let y = head.arm_height().unwrap();
                close((y - VEHICLE_HEIGHT).abs(), GAP);
                let mut total = 0;
                for draw in b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("arm geometry")
                    };
                    for instance in &draw.instances {
                        total += g.triangles();
                        for vertex in &g.vertices {
                            let v = *vertex.p().apply_matrix4(instance.matrix());
                            for (i, c) in [v.x, v.y, v.z].into_iter().enumerate() {
                                assert!((lo[i] - 1e-5..=hi[i] + 1e-5).contains(&c), "{head:?} {i} {c}");
                            }
                        }
                    }
                }
                assert_eq!(total, arm_triangles(lod));
            }
        }
    }

    #[test]
    fn street_lights_do_not_power_the_signal_lenses() {
        let scene = batch();
        street_materials(&scene.kit);
        let copies = |n: usize| {
            let b = Batch::new(&scene.course, &scene.kit, "separate signal aspects");
            for i in 0..n {
                let p = v3(i as f64 * 3., 0., 0.);
                draw(&b, p, 0., Lod::Near, HungFour);
                draw(&b, p, 0., Lod::Near, WalkTimer);
            }
            assert!(b.uses(LENS) && !b.uses(LED));
            b.finish().draws.len()
        };
        assert_eq!(copies(1), copies(5));
    }
}
