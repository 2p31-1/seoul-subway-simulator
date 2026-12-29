//! Small things on the flat ceilings of the underground platforms of Lines 3
//! to 8: hanging loudspeakers, square air outlets and dark intakes, detectors
//! and cameras. The green emergency exit sign belongs to the stairs.
//!
//! Seen at Cheonho (#861, #24869), Madu (#5712), Seoul National University of
//! Education (#28519), Gasan Digital Complex (#28511) and Konkuk University
//! (#4717). Elsewhere, and in the spacing everywhere, they are an estimate.
//! Sizes are read against the ceiling panels, not measured.
use super::ceiling_cameras::{self, Eye};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Batch;

pub struct Aisle<'a> {
    /// The platform along the track, and the middle of the station.
    pub a: f64,
    pub z: f64,
    pub centre: f64,
    /// Edge at the doors and the back, and the way from the back to the edge.
    pub edge: f64,
    pub back: f64,
    pub s: f64,
    /// Where the flat panels begin, from the edge.
    pub rim: f64,
    /// The row of columns, from the edge.
    pub post: f64,
    pub lamps: &'a [f64],
    /// Half the length of a lamp, and the pitch of a row. Zero for a line.
    pub pitch: f64,
    /// The station draws its own air outlets.
    pub vented: bool,
    /// Round lights along the doors, where the intakes would stand.
    pub spots: bool,
    /// The shape of the cameras where a photograph shows another than the barrel.
    pub eye: Option<Eye>,
    /// 천장을 나누어 그릴 때 온 승강장의 두 끝.
    pub whole: Option<[f64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Prop {
    Intake,
    Outlet,
    Speaker,
    Detector,
    /// Looking ahead or back.
    Camera(f64),
}
impl Prop {
    /// Half its width on the ceiling.
    fn half(self) -> f64 {
        match self {
            Self::Intake | Self::Outlet => 0.31,
            Self::Speaker => 0.14,
            Self::Detector => 0.06,
            Self::Camera(_) => 0.1,
        }
    }
}

/// `height` is the underside at an offset, `open` a hole for stairs.
pub fn ceiling_props(b: &Batch, r: &Aisle, height: impl Fn(f64) -> f64, open: impl Fn(f64, f64, f64) -> bool) {
    for (prop, at) in places(r, open) {
        let h = height(at[1]);
        match prop {
            Prop::Intake => intake(b, at, h),
            Prop::Outlet => outlet(b, at, h),
            Prop::Speaker => speaker(b, at, h),
            Prop::Detector => detector(b, at, h),
            Prop::Camera(way) => match r.eye {
                Some(eye) => ceiling_cameras::hang(b, eye, at, h, way),
                None => camera(b, at, h, way),
            },
        }
    }
}
/// What hangs where, along and across the track.
fn places(r: &Aisle, open: impl Fn(f64, f64, f64) -> bool) -> Vec<(Prop, [f64; 2])> {
    let mut out = vec![];
    let w = js::abs(r.edge - r.back);
    if w < 2.6 {
        return out;
    }
    // Beside the columns, never inside one.
    let beside = |u: f64| {
        let off = u - r.post;
        r.edge - r.s * if js::abs(off) < 0.85 { r.post + if off > 0. && r.post + 1.1 < w { 0.85 } else { -0.85 } } else { u }
    };
    let at = |k: f64| beside(w * k);
    // Everything stands half way between two lamps.
    let clear = |[d, x]: [f64; 2], m: f64| {
        let away = js::abs((d - r.centre) - js::round((d - r.centre) / r.pitch) * r.pitch);
        let lamp = r.lamps.iter().any(|row| js::abs(x - row) < m + 0.14 && (r.pitch < 2.4 || away < m + 0.7));
        d > r.a + 1. && d < r.z - 1. && !lamp && !open(d, x, m + 0.3)
    };
    let row = r.lamps.iter().map(|x| js::abs(x - r.edge)).fold(w, js::min);
    let steps = js::floor((r.centre - r.a - 1.) / 8.4);
    let first = r.centre - steps * 8.4;
    // 천장을 나누어 그려도 차례는 온 승강장의 끝에서 센다.
    let last = r.whole.map_or(steps, |[a, _]| js::floor((r.centre - a - 1.) / 8.4));
    // Round lights stand where the rest would, so all of it moves on by half.
    let turn = if r.spots { 1.4 } else { 0. };
    for (i, o) in js::upto(first, r.z, 8.4).map(|o| o + turn).enumerate() {
        // Counted from the middle, so that trains of both directions find the same ones.
        let k = i as f64 - steps;
        let even = (k + last).rem_euclid(2.) == 0.;
        // Outlets fill gaps in the lamp row (Gasan), intakes stand between that
        // row and the doors (Cheonho). A row without gaps leaves only the latter.
        let gap = [o + 1.4, r.edge - r.s * row];
        let door = [o + 1.4, beside(js::max(row * 0.62, r.rim + 0.38))];
        let vent = if !even && js::abs(row - r.post) > 0.7 && clear(gap, 0.31) { gap } else { door };
        if !r.vented {
            out.push((if even { Prop::Intake } else { Prop::Outlet }, vent));
        }
        out.push((Prop::Speaker, [o + 4.2, at(0.6)]));
        out.push((Prop::Detector, [o + 7., at(0.32)]));
        out.push((Prop::Detector, [o + 1.4, at(0.86)]));
        if k.rem_euclid(3.) == 1. && k < last {
            let x = r.edge - r.s * js::max(0.95, r.rim + 0.15);
            out.push((Prop::Camera(if even { 1. } else { -1. }), [o + 4.2, x]));
        }
    }
    let mut hung: Vec<(Prop, [f64; 2])> = vec![];
    for (prop, at) in out {
        let apart = |&(p, q): &(Prop, [f64; 2])| js::max(js::abs(q[0] - at[0]), js::abs(q[1] - at[1])) > p.half() + prop.half();
        if clear(at, prop.half()) && hung.iter().all(apart) {
            hung.push((prop, at));
        }
    }
    hung
}

/// A white cone on a short neck, open side down.
fn speaker(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.pole(Mat::BASE, d, x, h - 0.03, 0.05, 0.06, 0xc9c7c1);
    for (r, y) in [(0.072, 0.075), (0.098, 0.1), (0.124, 0.125), (0.146, 0.148)] {
        b.pole(Mat::BASE, d, x, h - y, r, 0.026, 0xdedcd6);
    }
    b.pole(Mat::BASE, d, x, h - 0.163, 0.118, 0.006, 0x8d8b87);
}
/// A square air outlet of 0.62 m: square cones one inside the other, each flaring downwards, and
/// the dark duct between them, which shows from one side only (733, 18802, 4652, 7379).
/// Colours of the frame, the blades and the duct.
pub fn louvre(b: &Batch, key: Mat, [d, x]: [f64; 2], h: f64, [frame, blade, duct]: [u32; 3]) {
    const LOW: f64 = 0.034;
    const PITCH: f64 = 0.048;
    let ring = |(r, y): (f64, f64), (q, v): (f64, f64), paint: u32| {
        let at = |i: usize, r: f64, y: f64| {
            let [u, w] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][i % 4];
            b.coord(d + u * r, x + w * r, y)
        };
        for i in 0..4 {
            b.quad(key, at(i, r, y), at(i + 1, r, y), at(i + 1, q, v), at(i, q, v), paint, 1.);
        }
    };
    b.box_(key, d, x, h - 0.003, 0.57, 0.004, 0.57, duct);
    ring((0.31, h), (0.3, h - LOW), frame);
    ring((0.3, h - LOW), (0.275, h - LOW), frame);
    for i in 0..5 {
        let r = 0.275 - i as f64 * PITCH;
        ring((r, h - LOW), (r - PITCH * 0.8, h - 0.007), blade);
    }
    b.box_(key, d, x, h - LOW, 0.07, 0.004, 0.07, blade);
}
/// Nested square louvres, one panel of 0.6 m.
fn outlet(b: &Batch, [d, x]: [f64; 2], h: f64) {
    if !WEB_LOOK {
        return louvre(b, Mat::BASE, [d, x], h, [0xd2d0ca, 0xc6c4be, 0x4c4a47]);
    }
    for (i, half) in [0.3, 0.225, 0.15, 0.075].into_iter().enumerate() {
        let y = h - 0.01 - i as f64 * 0.004;
        b.box_(Mat::BASE, d, x, y, half * 2., 0.016, half * 2., 0x6b6964);
        b.box_(Mat::BASE, d, x, y - 0.003, half * 2. - 0.05, 0.016, half * 2. - 0.05, 0xd2d0ca);
    }
}
fn intake(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.box_(Mat::BASE, d, x, h - 0.01, 0.6, 0.016, 0.6, 0xc4c2bc);
    b.box_(Mat::BASE, d, x, h - 0.014, 0.52, 0.016, 0.52, 0x1f2021);
    for i in [-3., -2., -1., 0., 1., 2., 3.] {
        b.box_(Mat::BASE, d + i * 0.066, x, h - 0.02, 0.52, 0.016, 0.018, 0x55534f);
    }
}
fn detector(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.pole(Mat::BASE, d, x, h - 0.012, 0.055, 0.024, 0xe2e0da);
    b.pole(Mat::BASE, d, x, h - 0.034, 0.032, 0.024, 0xcfcdc7);
}
/// A dark barrel under a white mount on a thin pole (#861), looking along the
/// platform and a little down.
fn camera(b: &Batch, [d, x]: [f64; 2], h: f64, way: f64) {
    b.pole(Mat::STEEL, d, x, h - 0.2, 0.014, 0.4, 0xb9b8b4);
    b.box_(Mat::PAINT, d, x, h - 0.44, 0.09, 0.12, 0.13, 0xdcdcd8);
    let at = |u: f64| b.coord(d + way * u, x, h - 0.55 - u * 0.2);
    b.rod(Mat::PAINT, at(-0.11), at(0.13), 0.058, 0x8f8f8d, 0.);
    b.rod(Mat::BASE, at(0.06), at(0.135), 0.064, 0x2a2b2d, 0.);
    b.rod(Mat::BASE, at(0.12), at(0.128), 0.056, 0x0e0f11, 0.112);
    b.rod(Mat::PAINT, at(-0.112), at(-0.106), 0.056, 0x8f8f8d, 0.1);
}

/// The lit green running man, hung beside the way out board at the stairs.
pub fn exit_lamp(b: &Batch, d: f64, x: f64, y: f64, top: f64) {
    b.box_(Mat::BASE, d, x, y, 0.42, 0.24, 0.07, 0x4b4e4d);
    for o in [-0.15, 0.15] {
        b.box_(Mat::STEEL, d, x + o, (y + 0.12 + top) / 2., 0.014, js::max(0.02, top - y - 0.12), 0.014, 0x8e8f8c);
    }
    for (o, yaw) in [(-1., 0.), (1., js::PI)] {
        b.face(crate::material::mat("exit-lamp"), d + o * (0.037 + b.print_gap(d)), x, y, 0.4, 0.22, yaw, 0xffffff, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_hangs_in_a_lamp_a_column_or_another_thing() {
        let mut seen = 0;
        for s in [-1., 1.] {
            for (w, post, rows) in [(4.2, 2.35, vec![0.4]), (7., 3.9, vec![2.26, 5.45]), (7., 3.1, vec![2.5, 5.4]), (3.4, 2.35, vec![1.2])] {
                for (pitch, spots) in [(2.8, false), (5.6, false), (0.1, false), (0.1, true)] {
                    let edge = 2. * s;
                    let lamps: Vec<f64> = rows.iter().map(|u| edge - s * u).collect();
                    let r = Aisle {
                        a: 100.,
                        z: 305.,
                        centre: 202.5,
                        edge,
                        back: edge - s * w,
                        s,
                        rim: 0.5,
                        post,
                        lamps: &lamps,
                        pitch,
                        vented: false,
                        spots,
                        eye: None,
                        whole: None,
                    };
                    let hole = |d: f64, _: f64, m: f64| d > 180. - m && d < 190. + m;
                    let all = places(&r, hole);
                    assert!(all.iter().any(|p| p.0 == Prop::Speaker) && all.iter().any(|p| matches!(p.0, Prop::Camera(_))), "{w} {pitch}");
                    for (i, &(prop, [d, x])) in all.iter().enumerate() {
                        let (m, u) = (prop.half(), (edge - x) * s);
                        assert!(u > m && u < w - m, "{prop:?}가 천장 밖 {u} / {w}");
                        assert!(!hole(d, x, m));
                        // The columns are 0.5 to 0.7 m across.
                        assert!(matches!(prop, Prop::Camera(_)) || (u - post).abs() > 0.35 + m, "{prop:?}가 기둥 안 {u}, 기둥 {post}");
                        for &(other, [e, y]) in &all[..i] {
                            assert!((d - e).abs().max((x - y).abs()) > m + other.half(), "{prop:?}와 {other:?}가 겹침 {d} {u}");
                        }
                        if spots {
                            // Round lights 1.5 m from the edge, every 2.8 m.
                            let near = (d - r.centre - 1.4).rem_euclid(2.8);
                            assert!((u - 1.5).abs() > m + 0.13 || near.min(2.8 - near) > m + 0.13, "{prop:?}가 둥근 등 위 {d} {u}");
                        }
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 1000, "{seen}");
    }
    /// The course of the other direction runs from the far end.
    #[test]
    fn the_cameras_are_the_same_ones_for_both_directions() {
        let mut seen = 0;
        // Trains of six, eight and ten cars, and odd lengths between.
        for half in [40., 61., 66., 81., 85., 92., 101., 102.5] {
            let lamps = [-3.];
            let r = Aisle {
                a: 300. - half,
                z: 300. + half,
                centre: 300.,
                edge: -2.,
                back: -7.,
                s: 1.,
                rim: 1.02,
                post: 3.1,
                lamps: &lamps,
                pitch: 2.8,
                vented: false,
                spots: false,
                eye: None,
                whole: None,
            };
            let all: Vec<(f64, f64)> = places(&r, |_, _, _| false)
                .into_iter()
                .filter_map(|(prop, at)| match prop {
                    Prop::Camera(way) => Some((at[0] - r.centre, way)),
                    _ => None,
                })
                .collect();
            for &(u, way) in &all {
                assert!(all.iter().any(|&(v, other)| (u + v).abs() < 0.001 && way == -other), "{half}: {u} {way} in {all:?}");
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen}");
    }
    /// 천장을 가운데 가까이에서 나누어 그려도 카메라는 나누지 않은 승강장과 같다.
    #[test]
    fn a_parted_ceiling_keeps_its_cameras() {
        for half in [81., 85., 92., 101.] {
            let lamps = [-3.];
            let cameras = |a: f64, z: f64, whole: Option<[f64; 2]>| -> Vec<(i64, Prop)> {
                let r = Aisle { a, z, centre: 300., edge: -2., back: -7., s: 1., rim: 1.02, post: 3.1, lamps: &lamps, pitch: 2.8, vented: false, spots: false, eye: None, whole };
                let all = places(&r, |_, _, _| false).into_iter().filter(|(prop, _)| matches!(prop, Prop::Camera(_)));
                all.map(|(prop, at)| ((at[0] * 1000.).round() as i64, prop)).collect()
            };
            let ends = [300. - half, 300. + half];
            for middle in [302.2, 303.] {
                let parted = [cameras(ends[0], middle, Some(ends)), cameras(middle, ends[1], Some(ends))].concat();
                assert_eq!(parted, cameras(ends[0], ends[1], None), "{half} {middle}");
            }
        }
    }
}
