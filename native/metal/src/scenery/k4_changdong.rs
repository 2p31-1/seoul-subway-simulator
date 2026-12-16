//! Chang-dong 412 / 116. Reference pins: Wikimedia Commons File: titles,
//! thumbnail widths and SHA-256 prefixes of the inspected images.
//! https://commons.wikimedia.org/wiki/File:Changdong_Station_Line_4_20240306_1.jpg (960, 312e0e7f1b059dfd)
//! https://commons.wikimedia.org/wiki/File:Changdong_Station_Line_4_20240306_2.jpg (960, a78b6f2806ce9c5d)
//! https://commons.wikimedia.org/wiki/File:20260929_4호선_창동역_승강장.jpg (500, 5227ad7fc8adad0d)
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-412-Chang-dong-station-platform-20181126-120822.jpg (500, 18b9a6b1bdf05199)
//! https://commons.wikimedia.org/wiki/File:20260710_1호선_창동역_승강장.jpg (500, 3e340884fbb77ae6)
//! Web 6b6dd1ead3a23de39e17f4a78ecde96871495393: src/scene/openStation.ts
//! uses separate pitched aprons; src/scene/way.ts sidingAt and public/data/seoul.json
//! give the lower RPRRPR layout. Replace the apron roofs with one gable,
//! two daylight strips and a panelled enclosure. Dimensions are estimates.
use super::{
    Frame, LIT, Land, Mesh, Route, Stop, Vec3, axis, block, offset, sleeper, strip, track,
};
use crate::mesh::GLASS;

const BLUE: u32 = 0x30638a;
const FRAME: u32 = 0x186085;
const PANEL: u32 = 0xd4d7d8;
const SEPARATION: f32 = 12.;
const HALF: f32 = 9.55;
const EAVE: f32 = 6.95;
const RIDGE: f32 = 8.65;

// The two exports disagree in absolute height (32.16 K4 vs 36.50 K1).
// Use the active line's datum, never move a running rail. These are the
// horizontal tangents of the exported tracks, not a right-angle shortcut.
const UPPER: Vec3 = Vec3::new(-0.959, 0., 0.284);
const LOWER: Vec3 = Vec3::new(0.341, 0., 0.940);
const CENTRE: Vec3 = Vec3::new(6165., 0., -9678.);

pub(super) fn viaduct(f: Frame) -> bool {
    let delta = axis(f) - CENTRE;
    delta.dot(UPPER).abs() < 195.
        && delta.dot(UPPER.cross(Vec3::Y)).abs() < 8.
        && f.f.dot(UPPER).abs() > 0.99
}

// The atlas also contains short fragments of both lines as yard tracks.
// Only suppress fragments inside the replacement crossing, not the sidings
// alongside it or the approaches beyond the modelled length.
pub(super) fn replaces_yard(f: Frame, x: f32, z: f32) -> bool {
    let delta = Vec3::new(x, 0., z) - CENTRE;
    if delta.length_squared() > 220. * 220. {
        return false;
    }
    if f.f.dot(UPPER).abs() > 0.99 {
        delta.dot(LOWER).abs() < 125. && delta.dot(LOWER.cross(Vec3::Y)).abs() < 16.
    } else {
        f.f.dot(LOWER).abs() > 0.99
            && delta.dot(UPPER).abs() < 210.
            && delta.dot(UPPER.cross(Vec3::Y)).abs() < 5.
    }
}

pub(super) fn ground(land: &Land, x: f32, z: f32, grade: f32) -> f32 {
    let delta = Vec3::new(x, 0., z) - CENTRE;
    let along = delta.dot(UPPER).abs();
    let across = delta.dot(LOWER).abs();
    if along > 238. || across > 220. {
        return grade;
    }
    let (f, _) = land.nearest(CENTRE.x, CENTRE.z);
    if f.f.dot(UPPER).abs() < 0.99 || (axis(f) - CENTRE).with_y(0.).length() > 40. {
        return grade;
    }
    // Include a whole terrain-cell diagonal around the lower track bed.
    let fade = ((along - 148.) / 90.)
        .max((across - 162.) / 58.)
        .clamp(0., 1.);
    grade.min(f.p.y - SEPARATION - 1.26) * (1. - fade) + grade * fade
}

pub(super) fn upper(route: &Route, stop: &Stop) -> bool {
    route.code == "K4" && stop.code == "412"
}

pub(super) fn islands(route: &Route, stop: &Stop) -> bool {
    matches!(route.code.as_str(), "K1" | "K1S" | "K1D") && stop.code == "116"
}

// 28.76 m between the exported outer roads; the middle pair retains
// 4.30 m between centres. Only scenery fills the missing pair.
const INNER_GAP: f32 = 4.30;
const PITCH: f32 = (28.76 - INNER_GAP) * 0.5;
pub(super) const DECK: f32 = PITCH - 2. * 1.61;

fn inner(f: Frame) -> Frame {
    let gap = f.gap.min(INNER_GAP);
    Frame {
        p: f.at(f.side * (f.gap - gap) * 0.5, 0., 0.),
        gap,
        ..f
    }
}

fn through_roads(m: &mut Mesh, route: &Route, stop: &Stop) {
    let start = (stop.d / 5.).round() as i32;
    for i in start - 46..start + 46 {
        let d = i as f32 * 5.;
        let a = route.sample(d);
        let b = route.sample(d + 5.);
        if a.gap.max(b.gap) < INNER_GAP + 0.2 {
            continue;
        }
        let split = (a.gap - INNER_GAP) * 0.5;
        let (a, b) = (inner(a), inner(b));
        for road in [0., 1.] {
            track(m, a, b, road, false, 0);
            m.beam(
                a.at(offset(a) * road, a.wire, 0.),
                b.at(offset(b) * road, b.wire, 0.),
                0.05,
                0.05,
                0x654c39,
            );
        }
        if split > 2.48 {
            for j in 0..8 {
                sleeper(
                    m,
                    inner(route.sample(d + j as f32 * 0.625)),
                    i * 8 + j,
                    false,
                );
            }
        }
    }
}

pub(super) fn island(m: &mut Mesh, a: Frame, b: Frame, edge: f32, side: f32) {
    let x = edge + side * DECK;
    strip(m, a, b, x, x, -0.65, -0.65, 0., 1.78, 0xaba9a1);
    strip(m, a, b, x, x, 1.14, 1.14, -side * 0.24, 0., 0xd6b440);
    let mid = edge + side * DECK * 0.5;
    m.beam(
        a.at(mid, 6.42, 0.),
        b.at(mid, 6.42, 0.),
        DECK + 0.52,
        0.34,
        0x73787a,
    );
    for y in [1.44, 1.91, 2.35] {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), 0.06, 0.06, 0x7c8180);
    }
    for z in [0., 2.5] {
        block(m, a, [x, 1.75, z], [0.08, 1.25, 0.08], 0x7c8180);
    }
}

fn cross_frame(active: Frame, direction: Vec3, rise: f32) -> Frame {
    let f = direction.normalize();
    Frame {
        p: CENTRE.with_y(active.p.y + rise),
        f,
        r: f.cross(Vec3::Y),
        up: Vec3::Y,
        gap: 0.,
        ..active
    }
}

pub(super) fn crossing(m: &mut Mesh, route: &Route, stop: &Stop) {
    if upper(route, stop) {
        let active = route.sample(stop.d);
        lower(m, cross_frame(active, LOWER, -SEPARATION));
        supports(m, cross_frame(active, UPPER, 0.));
    } else if islands(route, stop) {
        through_roads(m, route, stop);
        let active = route.sample(stop.d);
        let mut upper = cross_frame(active, UPPER, SEPARATION);
        // The export offsets the far track from the player's rail. Re-centre
        // the span on the full envelope, not just the occupied track.
        let shift = (axis(active) - CENTRE).dot(active.r) / upper.f.dot(active.r);
        upper.p = upper.at(0., 0., shift);
        supports(m, upper);
        for s in [-1., 1.] {
            block(m, upper, [s * 6.545, -0.1, 0.], [6.01, 2.46, 210.], PANEL);
            block(m, upper, [s * 3.69, 2.56, 0.], [0.12, 2.86, 210.], 0x58727b);
            block(
                m,
                upper,
                [0., -0.93, s * 157.5],
                [9.2, 1.22, 105.],
                0xaaa69c,
            );
            let d = s * 157.5;
            for x in [-4.46, 4.46] {
                block(m, upper, [x, 0.36, d], [0.28, 1.4, 105.], 0x878582);
            }
            for z in [126., 166., 206.] {
                block(m, upper, [0., -7.5, s * z], [2.8, 12.2, 2.8], 0xafaba3);
            }
        }
        let at = |d| Frame {
            p: upper.at(0., 0., d),
            ..upper
        };
        for i in -42..42 {
            let a = at(i as f32 * 5.);
            let b = at((i + 1) as f32 * 5.);
            if (-21..21).contains(&i) {
                bay(m, a, b, i == -21, i == 20);
            }
            for x in [-1.93, 1.93] {
                track(
                    m,
                    Frame {
                        p: a.at(x, 0., 0.),
                        ..a
                    },
                    Frame {
                        p: b.at(x, 0., 0.),
                        ..b
                    },
                    0.,
                    true,
                    0,
                );
            }
        }
    }
}

fn supports(m: &mut Mesh, f: Frame) {
    // Keep the whole four-road throat clear, including the K1 gantries.
    block(m, f, [0., -2.68, 0.], [18.8, 2.24, 46.], 0xa6a7a4);
    for x in [-9.43, 9.43] {
        block(m, f, [x, -2.44, 0.], [0.09, 1.1, 46.], 0x647a85);
        for i in -9..=9 {
            block(m, f, [x, -2.44, i as f32 * 2.5], [0.14, 1.15, 0.1], PANEL);
        }
    }
    for sign in [-1., 1.] {
        // Enclosed concourse wings beyond the tracks and their overhead lines.
        block(m, f, [0., -4.3, sign * 64.], [18.8, 5.5, 82.], PANEL);
        for x in [-9.43, 9.43] {
            block(m, f, [x, -4., sign * 64.], [0.1, 1.6, 82.], 0x647a85);
            block(m, f, [x, -5., sign * 64.], [0.1, 0.24, 82.], BLUE);
            for i in 0..33 {
                block(
                    m,
                    f,
                    [x, -4.3, sign * (24. + i as f32 * 2.5)],
                    [0.14, 5.4, 0.08],
                    0x94999e,
                );
            }
        }
        for d in [23., 60., 97.] {
            block(m, f, [0., -2.14, sign * d], [19.1, 1.36, 2.4], 0x938f87);
            for x in [-5.8, 5.8] {
                block(m, f, [x, -8., sign * d], [1.85, 11., 2.1], 0xb4afa6);
            }
        }
    }
}

fn lower(m: &mut Mesh, f: Frame) {
    for sign in [-1., 1.] {
        let pair = Frame {
            p: f.at(sign * INNER_GAP * 0.5, 0., 0.),
            side: sign,
            gap: PITCH,
            ..f
        };
        for i in -25..25 {
            let at = |d| Frame {
                p: pair.at(0., 0., d),
                ..pair
            };
            let d = i as f32 * 5.;
            let (a, b) = (at(d), at(d + 5.));
            for road in [0., 1.] {
                track(m, a, b, road, false, 0);
                let x = offset(a) * road;
                m.beam(a.at(x, 5.5, 0.), b.at(x, 5.5, 0.), 0.05, 0.05, 0x654c39);
            }
            for j in 0..8 {
                sleeper(m, at(d + j as f32 * 0.625), i * 8 + j, false);
            }
        }
        let x = sign * (INNER_GAP + PITCH) * 0.5;
        block(m, f, [x, 0., 0.], [DECK, 2.26, 210.], 0xaba9a1);
        block(m, f, [x, 6.1, 0.], [DECK + 0.52, 0.42, 210.], 0x73787a);
        for i in -10..=10 {
            block(m, f, [x, 3.5, i as f32 * 10.], [0.82, 5., 0.86], 0xddd9cd);
        }
    }
}

// Each bay owns both sides. The active route supplies the platform decks,
// tactile strips, moving doors and train; the crossing view needs a soffit.
pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, first: bool, last: bool) {
    let mid = offset(a) * 0.5;
    let run = |m: &mut Mesh, x, y, w, h, color| {
        m.beam(a.at(mid + x, y, 0.), b.at(mid + x, y, 0.), w, h, color);
    };
    run(m, 0., -1.41, HALF * 2., 0.36, 0x94928e);
    for s in [-1., 1.] {
        let wall = mid + s * HALF;
        let height = |x: f32| RIDGE - (RIDGE - EAVE) * x / HALF;
        for (l, r) in [(0., 3.4), (5.9, HALF)] {
            let x = mid + s * l;
            strip(
                m,
                a,
                b,
                x,
                x,
                height(l),
                height(l),
                s * (r - l),
                height(r) - height(l),
                0xa6a59d,
            );
            run(m, s * r, height(r) - 0.08, 0.12, 0.17, FRAME);
        }
        // Raised translucent barrel between the two sheets of roofing.
        let light = |f: Frame, i: i32| {
            let t = i as f32 / 8.;
            let x = 3.4 + 2.5 * t;
            f.at(mid + s * x, height(x) + 2.8 * t * (1. - t), 0.)
        };
        for i in 0..8 {
            let (p, q) = (light(a, i), light(a, i + 1));
            let (u, v) = (light(b, i), light(b, i + 1));
            m.quad(p, q, v, u, GLASS | 0xbce4ed);
            m.beam(p, q, 0.09, 0.1, FRAME);
            if last {
                m.beam(u, v, 0.09, 0.1, FRAME);
            }
            if i == 4 {
                m.beam(p, u, 0.06, 0.08, FRAME);
            }
        }
        run(m, s * 5.9, height(5.9) - 0.08, 0.12, 0.17, FRAME);
        for (bottom, top, color) in [
            (-1.59, 2.12, PANEL),
            (2.12, 2.36, BLUE),
            (2.36, 4.1, GLASS | 0x7997a8),
            (4.1, 4.36, BLUE),
            (4.36, 6.65, PANEL),
            (6.65, EAVE, BLUE),
        ] {
            strip(m, a, b, wall, wall, bottom, bottom, 0., top - bottom, color);
        }
        for z in [0., 2.5] {
            block(m, a, [wall, 2.69, z], [0.075, 8.52, 0.065], 0x838f98);
        }
        run(m, s * HALF, 0.88, 0.1, 0.21, BLUE);
        run(m, s * 8.9, 4.55, 0.18, 0.14, LIT | 0xfff8df);
        run(m, s * 4.58, 4.03, 0.24, 0.16, LIT | 0xfff8df);
        for x in [4.79, 4.9, 5.01] {
            run(m, s * x, 4.13, 0.075, 0.08, 0x474d50);
        }
        run(m, s * 5.28, 6.05, 0.21, 0.14, LIT | 0xfff9e8);
        for (f, end) in [(a, first), (b, last)]
            .into_iter()
            .take(if last { 2 } else { 1 })
        {
            let pos = |x, y| f.at(mid + s * x, y, 0.);
            let post = mid + s * 6.91;
            block(m, f, [post, 4., 0.], [0.51, 5.85, 0.53], 0xcecccc);
            block(m, f, [post, 1.56, 0.], [0.55, 0.86, 0.57], 0x747979);
            block(m, f, [post, 3.22, 0.], [0.54, 0.25, 0.56], BLUE);
            m.beam(pos(4.58, 4.13), pos(4.58, 6.89), 0.045, 0.045, FRAME);
            m.beam(pos(4.46, 4.15), pos(6.91, 4.15), 0.1, 0.08, FRAME);
            m.beam(pos(0., 6.89), pos(HALF, 6.89), 0.19, 0.23, FRAME);
            m.beam(pos(0., RIDGE), pos(HALF, EAVE), 0.18, 0.2, FRAME);
            for i in 0..6 {
                let x = i as f32 * 1.4;
                let (y, z) = if i % 2 == 0 {
                    (height(x), 6.89)
                } else {
                    (6.89, height(x + 1.4))
                };
                m.beam(pos(x, y), pos(x + 1.4, z), 0.086, 0.1, FRAME);
            }
            for x in [5.28, 8.9] {
                m.beam(
                    pos(x, 6.89),
                    pos(x, if x > 8. { 4.55 } else { 6.05 }),
                    0.05,
                    0.05,
                    FRAME,
                );
            }
            if end {
                m.quad(
                    pos(0., 6.7),
                    pos(HALF, 6.7),
                    pos(HALF, EAVE),
                    pos(0., RIDGE),
                    PANEL,
                );
                block(m, f, [mid + s * 7.25, 2.6, 0.], [4.6, 8.32, 0.23], PANEL);
                for y in [0.88, 2.23, 4.22, 6.8] {
                    let w = if y > 6. { HALF } else { 4.6 };
                    block(m, f, [wall - s * w * 0.5, y, 0.], [w, 0.25, 0.26], BLUE);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_fits_both_running_directions() {
        let mut runs = 0;
        for route in Route::catalog() {
            let Some(stop) = route.stops.iter().find(|s| s.name == "창동") else {
                continue;
            };
            let active = route.sample(stop.d);
            let mut mesh = Mesh::default();
            crossing(&mut mesh, &route, stop);
            assert!(!mesh.vertices.is_empty());
            let upper = upper(&route, stop);
            let tangent = if upper { UPPER } else { LOWER };
            assert!(active.f.dot(tangent).abs() > 0.99);
            if upper {
                assert!((axis(active) - CENTRE).with_y(0.).length() < 3.);
                assert!((active.gap - 3.86).abs() < 0.01);
            }
            for v in mesh.vertices {
                let p = Vec3::from(v.position) - active.p;
                assert!(p.is_finite());
                // No crossing structure in either train or pantograph envelope.
                let x = p.dot(active.r);
                if x.abs().min((x - offset(active)).abs()) < 1.61 && p.dot(active.f).abs() < 95. {
                    assert!(p.y < -1. || p.y > 8.);
                }
            }
            runs += 1;
        }
        assert_eq!(runs, 8);
    }
}
