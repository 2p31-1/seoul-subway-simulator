//! Seongsu (211), looking along the island in the 2018 Commons platform photo.
//! Two islands flank a pair of inner tracks.

use super::{Frame, LIT, Mesh, Route, Stop, block, circle_column, level, strip};
use crate::route::Seongsu;
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;

// Station materials in scene.wgsl: weathered reflective metal and dusty
// daylight panels. Only the fluorescent tubes should glow at night.
const INOX: u32 = 86 << 24;
const OPAL: u32 = 88 << 24;
const TEAL: u32 = 0x397a70;
const GIRDER: u32 = 0x254e44;

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    matches!(route.code.as_str(), "K2" | "K2S") && stop.code == "211"
}

// The export carries the width across the outer roads. K2 actually runs
// on the central pair; translate scenery only, not the cab or the train.
const BASE: f32 = 3.86;
pub(super) fn outer(route: &Route, d: f32) -> Frame {
    let mut f = route.sample(d);
    if route.code == "K2"
        && route
            .seongsu
            .as_ref()
            .is_some_and(|j| (d - j.start).abs() < 430.)
    {
        f.p = f.at(-f.side * split(f), 0., 0.);
    }
    f
}
pub(super) fn split(f: Frame) -> f32 {
    ((f.gap - BASE) * 0.5).max(0.)
}

pub(super) fn inner(f: Frame) -> Frame {
    Frame {
        p: f.at(f.side * split(f), 0., 0.),
        gap: BASE,
        ..f
    }
}

#[test]
fn islands_and_approaches_fit_both_services() {
    let mut runs = 0;
    for route in Route::catalog() {
        let Some(stop) = route.stops.iter().find(|s| matches(&route, s)) else {
            continue;
        };
        runs += 1;
        let centre = outer(&route, stop.d);
        assert!((split(centre) - 8.4).abs() < 0.01);
        let running = if route.code == "K2" {
            inner(centre)
        } else {
            centre
        };
        assert!(running.p.distance(route.sample(stop.d).p) < 0.002);
        let j = route.seongsu.as_ref().unwrap();
        let east = route.east_yard.as_ref().unwrap();
        assert_eq!(east.links.len(), 6);
        for ((first, path), (from, to)) in
            east.links
                .iter()
                .zip([(1, 2), (2, 1), (0, 1), (1, 0), (2, 3), (3, 2)])
        {
            let last = first + path.len() - 1;
            assert_eq!(Vec3::from_slice(&path[0]), east.road(*first, from).p);
            assert_eq!(
                Vec3::from_slice(path.last().unwrap()),
                east.road(last, to).p
            );
            assert!(path.iter().all(|p| (p[1] - 24.7).abs() < 0.01));
        }
        let buffers = east.buffers.unwrap();
        if route.code == "K2S" {
            assert!(east.rows.len() > buffers + 100);
        }
        for i in 0..east.rows.len() {
            for k in if i > buffers { 1..2 } else { 0..3 } {
                assert!(east.road(i, k).p.distance(east.road(i, k + 1).p) > 3.8);
            }
            if route.code == "K2" {
                let d = east.start + east.sign * i as f32 * 5.;
                let main = if route.dir == 1 { 1 } else { 2 };
                assert!(east.road(i, main).p.distance(route.sample(d).p) < 0.04);
            }
        }
        let own = match (route.code.as_str(), route.dir) {
            ("K2S", -1) => 0,
            ("K2", 1) => 1,
            ("K2", -1) => 2,
            ("K2S", 1) => 3,
            _ => unreachable!(),
        };
        let throat = outer(&route, j.start);
        for (k, road) in if own < 2 { [0, 3, 1, 2] } else { [3, 0, 2, 1] }
            .into_iter()
            .enumerate()
        {
            let face = throat.at(super::track_axis(throat, k as i32), 0., 0.);
            assert!(face.distance(j.road(0, road).p) < 0.04);
        }
        for i in 0..j.rows.len() {
            let d = j.start + j.sign * i as f32 * 5.;
            assert!(j.road(i, own).p.distance(route.sample(d).p) < 0.04);
            for k in [1, 2] {
                let delta = j.road(i, k).p - j.road(i, 0).p;
                if delta.x.hypot(delta.z) < 3. {
                    assert!(delta.y > 8.5);
                }
            }
        }
    }
    assert_eq!(runs, 4);
}

impl Seongsu {
    pub(super) fn bay(&self, d: f32) -> Option<usize> {
        let i = ((d - self.start) * self.sign / 5.).floor();
        (i >= 0. && i < (self.rows.len() - 1) as f32).then_some(i as usize)
    }
    fn road(&self, i: usize, k: usize) -> Frame {
        let [x, y, z, roll] = self.rows[i][k];
        let a = self.rows[i.saturating_sub(1)][k];
        let end = if k == 0 || k == 3 {
            self.buffers.unwrap_or(self.rows.len() - 1)
        } else {
            self.rows.len() - 1
        };
        let b = self.rows[(i + 1).min(end)][k];
        let f = Vec3::new(b[0] - a[0], b[1] - a[1], b[2] - a[2]).normalize();
        let level = f.cross(Vec3::Y).normalize();
        let r = level * roll.cos() + level.cross(f) * roll.sin();
        Frame {
            p: Vec3::new(x, y, z),
            f,
            r,
            up: r.cross(f),
            tunnel: false,
            gap: 0.,
            side: -1.,
            wire: 5.5,
            limit: 80.,
            grade: f.y,
        }
    }
    pub(super) fn clearance(&self, samples: &mut Vec<Frame>, start: f32, end: f32) {
        for i in (0..self.rows.len()).step_by(2) {
            let d = self.start + self.sign * i as f32 * 5.;
            if d >= start - 10. && d <= end + 10. {
                for k in if self.buffers.is_some_and(|b| i > b) {
                    1..3
                } else {
                    0..4
                } {
                    samples.push(self.road(i, k))
                }
            }
        }
    }
    pub(super) fn draw(&self, m: &mut Mesh, land: &super::Land, i: usize) {
        let yard = !self.links.is_empty();
        if yard {
            for (first, path) in &self.links {
                if i < *first || i + 1 >= first + path.len() {
                    continue;
                }
                let p = Vec3::from_slice(&path[i - first]);
                let q = Vec3::from_slice(&path[i + 1 - first]);
                let right = (q - p).cross(Vec3::Y).normalize();
                for n in 0..8 {
                    let tie = p.lerp(q, n as f32 / 8.) - Vec3::Y * 0.22;
                    m.beam(tie - right * 1.24, tie + right * 1.24, 0.24, 0.14, 0x938c81);
                }
                for r in [-0.751, 0.751] {
                    let offset = right * r;
                    let web = offset - Vec3::Y * 0.07;
                    m.beam(p + web, q + web, 0.055, 0.14, 0x76543c);
                    let head = offset - Vec3::Y * 0.01;
                    m.beam(p + head, q + head, 0.067, 0.024, 0xcdc6b9);
                }
                m.beam(p + Vec3::Y * 5.5, q + Vec3::Y * 5.5, 0.036, 0.036, 0x70523d);
            }
        }
        let extension = self.buffers.is_some_and(|n| i >= n);
        let (left, right) = if extension { (1, 2) } else { (0, 3) };
        for k in left..=right {
            let a = self.road(i, k);
            let b = self.road(i + 1, k);
            let edge = if (k < 2) != yard { -2.32 } else { 2.32 };
            if !yard {
                super::base(m, a, b, true, true);
            } else if k == left {
                let span = |j| {
                    let mut f = self.road(j, left);
                    f.gap = f.p.distance(self.road(j, right).p);
                    f
                };
                super::base(m, span(i), span(i + 1), true, true);
            }
            super::track(m, a, b, 0., false, super::hash(i as i32, k as i32));
            let count = (a.p.distance(b.p) / super::TIE_PITCH).round() as i32;
            for j in 0..count {
                let f = Frame {
                    p: a.p.lerp(b.p, j as f32 / count as f32),
                    ..a
                };
                super::sleeper(m, f, j, true);
            }
            for h in [5.5, 6.26] {
                m.beam(a.at(0., h, 0.), b.at(0., h, 0.), 0.036, 0.036, 0x70523d);
            }
            m.beam(a.at(0., 5.5, 0.), a.at(0., 6.26, 0.), 0.03, 0.03, 0x70523d);
            if yard && !extension && (k == 1 || k == 2) {
                continue;
            }
            if self.buffers == Some(i + 1) {
                super::buffer_stop(m, a)
            }
            strip(m, a, b, edge, edge, -0.65, -0.65, 0., 0.9, 0x98968b);
            m.beam(
                a.at(edge, 0.93, 0.),
                b.at(edge, 0.93, 0.),
                0.08,
                0.08,
                super::STEEL,
            );
            m.beam(
                a.at(edge, 0.24, 0.),
                a.at(edge, 0.93, 0.),
                0.08,
                0.08,
                super::STEEL,
            );
            if !i.is_multiple_of(6) {
                continue;
            }
            block(m, a, [edge, 3., 0.], [0.22, 7.4, 0.22], super::STEEL);
            block(m, a, [edge * 0.5, 6.5, 0.], [2.55, 0.18, 0.2], super::STEEL);
            block(m, a, [0., 6.38, 0.], [0.12, 0.26, 0.12], 0x454341);
            if yard && k == left {
                let other = self.road(i, right);
                m.beam(
                    a.at(edge, 6.65, 0.),
                    other.at(-edge, 6.65, 0.),
                    0.2,
                    0.26,
                    super::STEEL,
                );
                m.beam(
                    a.at(0., -1.9, 0.),
                    other.at(0., -1.9, 0.),
                    2.,
                    0.96,
                    0xada99f,
                );
            }
            if !yard && (k == 1 || k == 2) && (54..=66).contains(&i) {
                continue;
            }
            // One bent for the parallel decks, not a post in every lane.
            // Beyond the flying junction the branch curves away from the
            // main line, so each branch deck needs its own support again.
            if super::k2_seongsu_streets::deck(a.p) {
                let group = if yard {
                    left..=right
                } else if i < 54 {
                    0..=3
                } else if k == 1 || k == 2 {
                    1..=2
                } else {
                    k..=k
                };
                if k == *group.start() {
                    let seats = group.map(|j| self.road(i, j).p).collect::<Vec<_>>();
                    land.atlas.seongsu.support(m, land, &seats, a.f, 2.32);
                }
                continue;
            }
            let top = a.at(0., -1.85, 0.);
            let bottom = top.with_y(land.ground(top.x, top.z) - 1.);
            m.beam(top, bottom, 1.72, 1.72, 0x97958e);
            block(m, a, [0., -1.9, 0.], [4.64, 0.96, 2.], 0xada99f);
        }
    }
}

// https://commons.wikimedia.org/wiki/File:20250708_성수역_승강장.jpg
// https://commons.wikimedia.org/wiki/File:20260501_성수역_승강장.jpg
// As in openStation.ts, the window wall is beyond the branch road.
fn outer_wall(m: &mut Mesh, a: Frame, b: Frame, wall: f32) {
    strip(m, a, b, wall, wall, -1.23, -1.23, 0., 2.65, 0xb4bab1);
    strip(
        m,
        a,
        b,
        wall,
        wall,
        1.42,
        1.42,
        0.,
        3.24,
        crate::mesh::GLASS | 0xb6cdc8,
    );
    strip(m, a, b, wall, wall, 4.66, 4.66, 0., 0.435, 0x979f9f);
    for y in [1.42, 3.58, 4.66, 5.035] {
        m.beam(a.at(wall, y, 0.), b.at(wall, y, 0.), 0.15, 0.11, GIRDER);
    }
    block(m, a, [wall, 1.93, 0.], [0.25, 6.33, 0.215], TEAL);
    for z in [1.25, 2.5, 3.75] {
        block(m, a, [wall, 3.04, z], [0.085, 3.24, 0.068], INOX | 0xbac0bc);
    }
}

/// One 5 m bay per island. The common station builder owns the door
/// headers, suspended station signs and platform furniture.
pub(super) fn canopy(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    column: f32,
    outside: f32,
    floor: f32,
    standard_roof: f32,
    post: bool,
) {
    let s = (outside - edge).signum();
    // Green shed section from openStation.ts. Keep the roof skin
    // above the existing four-road crossbar (6.695 m above rail).
    let roof = standard_roof + 1.;
    let wall = edge - s * (1.61 + 2.65);
    let spring = wall + s * 1.88;
    let crown = column - s * 1.48;
    let spine = column + s * 0.85;
    outer_wall(m, a, b, wall);

    // Alternate heavy hoops and thin beads over the outside road.
    let arc = |f: Frame, j: usize| {
        let t = FRAC_PI_2 * j as f32 / 8.;
        f.at(spring - s * 1.88 * t.cos(), 5.095 + 1.88 * t.sin(), 0.)
    };
    for j in 0..8 {
        let (p, q) = (arc(a, j), arc(a, j + 1));
        let (u, v) = (arc(b, j), arc(b, j + 1));
        let tint = if j == 0 { 0xdcdac9 } else { 0xf6f7ed };
        m.quad(p, q, v, u, OPAL | tint);
        m.beam(p, q, 0.14, 0.16, TEAL);
        m.beam(p.lerp(u, 0.5), q.lerp(v, 0.5), 0.056, 0.065, 0x74988e);
        if j == 0 || j == 5 {
            m.beam(p, u, 0.047, 0.054, GIRDER);
        }
    }
    strip(
        m,
        a,
        b,
        spring,
        spring,
        6.975,
        6.975,
        crown - spring,
        roof - 6.975,
        OPAL | 0xe6e7d1,
    );
    for t in [0., 0.5] {
        let p = arc(a, 8).lerp(arc(b, 8), t);
        let q = a.at(crown, roof, 0.).lerp(b.at(crown, roof, 0.), t);
        m.beam(p, q, 0.14, 0.16, TEAL);
    }

    // Recessed green steelwork under the dark service roof.
    level(m, a, b, crown, spine, roof, 0x302f31);
    let run = |m: &mut Mesh, x, y, w, h, color| {
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, h, color);
    };
    for x in [crown, column, spine] {
        run(m, x, roof - 0.18, 0.15, 0.36, GIRDER);
        run(m, x, roof - 0.36, 0.26, 0.04, TEAL);
    }
    for t in [0., 0.25, 0.5, 0.75] {
        let across = |x| a.at(x, roof - 0.09, 0.).lerp(b.at(x, roof - 0.09, 0.), t);
        m.beam(across(crown), across(spine), 0.09, 0.17, GIRDER);
    }
    // Cable tray and parallel conduits above the column heads.
    let tray = column - s * 0.46;
    for dx in [-0.12, -0.04, 0.04, 0.12] {
        run(m, tray + dx, roof - 0.33, 0.055, 0.06, INOX | 0x818784);
    }
    block(m, a, [tray, roof - 0.39, 0.], [0.4, 0.06, 0.09], 0x474c48);
    for dx in [-0.18, 0.18] {
        block(
            m,
            a,
            [tray + dx, roof - 0.24, 0.],
            [0.03, 0.28, 0.05],
            0x717971,
        );
    }
    // The shared hanging signs have rods at z=1.64, ending at 6.93.
    // Run the carrier across both halves so either face can use it.
    if !post {
        block(m, a, [column, 6.97, 1.64], [3.68, 0.1, 0.11], GIRDER);
        for x in [crown, spine] {
            block(m, a, [x, 7.04, 1.64], [0.09, 0.16, 0.09], TEAL);
        }
    }

    // Shallow gridded skylight towards the inner track.
    let slope = |f: Frame, t: f32| f.at(spine + (outside - spine) * t, roof - 0.65 * t, 0.);
    m.quad(
        slope(a, 0.),
        slope(a, 1.),
        slope(b, 1.),
        slope(b, 0.),
        OPAL | 0xc3ced0,
    );
    for t in [0., 0.5] {
        let point = |x| slope(a, x).lerp(slope(b, x), t);
        m.beam(point(0.), point(1.), 0.13, 0.15, 0x343e40);
    }
    for t in [0.33, 0.67] {
        m.beam(slope(a, t), slope(b, t), 0.07, 0.09, 0x414b49);
    }
    let lamp = spine + (outside - spine) * 0.33;
    run(m, lamp, roof - 0.32, 0.32, 0.13, 0x394247);
    for dx in [-0.072, 0.072] {
        let x = lamp + dx;
        let (p, q) = (a.at(x, roof - 0.41, 0.), b.at(x, roof - 0.41, 0.));
        m.beam(
            p.lerp(q, 0.04),
            p.lerp(q, 0.96),
            0.073,
            0.052,
            LIT | 0xe1edff,
        );
    }

    if post {
        // Stainless jacket ends below the exposed green support. The
        // narrow dark seam and scuffed kick ring break up the reflection.
        let collar = 5.57;
        circle_column(m, a, column, floor, 0.246, collar - floor, INOX | 0xc1c3bc);
        circle_column(m, a, column, floor, 0.277, 0.25, INOX | 0x717a82);
        for y in [3.63, 5.46] {
            circle_column(m, a, column, y, 0.255, 0.083, INOX | 0x686e70);
        }
        block(
            m,
            a,
            [column, (collar + roof) * 0.5, 0.],
            [0.38, roof - collar, 0.39],
            GIRDER,
        );
        for z in [-0.235, 0.235] {
            block(
                m,
                a,
                [column, (floor + collar) * 0.5, z],
                [0.018, collar - floor, 0.019],
                0x393637,
            );
        }
        for x in [crown, spine] {
            m.beam(
                a.at(column, collar, 0.),
                a.at(x, roof - 0.28, 0.),
                0.17,
                0.21,
                TEAL,
            );
        }
        let pipe = column - s * 0.35;
        circle_column(
            m,
            a,
            pipe,
            floor,
            0.068,
            roof - 0.36 - floor,
            INOX | 0xb3b8b4,
        );
        for y in [floor + 0.09, 3.63, 5.46] {
            circle_column(m, a, pipe, y, 0.079, 0.07, INOX | 0x717779);
            block(
                m,
                a,
                [column - s * 0.27, y + 0.035, 0.],
                [0.14, 0.05, 0.06],
                GIRDER,
            );
        }
        for side in [-1., 1.] {
            let x = column + side * 0.54;
            block(
                m,
                a,
                [column + side * 0.36, 5.87, 0.],
                [0.45, 0.08, 0.09],
                GIRDER,
            );
            block(m, a, [x, 5.75, 0.], [0.31, 0.2, 0.31], INOX | 0x747a78);
            block(m, a, [x, 5.64, 0.], [0.25, 0.035, 0.25], LIT | 0xfff1d7);

            // Two sightlines along the island, above the central partition.
            block(
                m,
                a,
                [column, 4.21, side * 0.254],
                [0.42, 0.61, 0.055],
                0x087446,
            );
            let face = a.at(column, 4.21, side * 0.285);
            for (text, dy) in [("211", 0.13), ("성수", -0.11)] {
                super::inscription(
                    m,
                    text,
                    face + a.up * dy,
                    -a.r * side,
                    a.up,
                    0.34,
                    0.16,
                    0xffffff,
                );
            }
        }
    }
}
