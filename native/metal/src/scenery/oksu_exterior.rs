//! 335, above and below Dongho-ro. Dimensions are visual fits, not a survey.
//! https://commons.wikimedia.org/wiki/File:Line_3_Oksu_Station_Outside.JPG
//! https://railroad.tistory.com/15654480 (first two exterior photos: blue
//! girders, tiled hall, open stairs to the shared 5/6 landing).
//! Plan and grade pins: src/scene/{oksu-station,han-crossings}.ts.
use super::{
    ASPHALT, CONCRETE, Frame, Land, Mesh, REFLECT, Route, STEEL, Stop, TILE, Vec3, block, level,
    offset, strip,
};
use crate::mesh::GLASS;
use std::f32::consts::PI;

const ORANGE: u32 = 0xd87635;
const BLUE: u32 = 0x447e9f;
const SILL: f32 = 22.21;
// The following five-metre bay belongs to the Dongho bridge renderer.
const SOUTH_END: i32 = 28;
const ENTRIES: [([f32; 2], [f32; 2], &[[f32; 2]]); 3] = [
    (
        [3475., 2693.],
        [3460., 2697.5],
        &[[3453.4, 2680.], [3467.1, 2717.]],
    ),
    ([3479., 2692.], [3494., 2687.], &[[3486., 2654.]]),
    ([3510., 2765.], [3493., 2770.], &[[3479., 2742.]]),
];

fn upper(land: &Land) -> bool {
    // Only when the streamed line runs on the upper Oksu alignment. The
    // Gyeongwon line crosses south of this window, at a different height.
    land.samples.iter().any(|f| {
        (2660.0..2730.).contains(&f.p.z)
            && (f.p.y - 27.79).abs() < 0.5
            && (f.p.x - 3478. - 0.39 * (f.p.z - 2694.)).abs() < 6.
    })
}

// The 64 m DEM samples the elevated roads, not the street below. Match
// Hallimmal-gil at the 32 m terrain vertices surrounding the stair feet.
pub(super) fn ground(land: &Land, x: f32, z: f32, grade: f32) -> f32 {
    let dx = (x - 3476. - 0.39 * (z - 2694.)).abs();
    let dz = (z - 2694.).abs();
    if dx > 86. || dz > 110. || !upper(land) {
        return grade;
    }
    let fade = ((dx - 42.) / 44.).max((dz - 60.) / 50.).clamp(0., 1.);
    13.14 + (grade - 13.14) * fade
}

// Replace only the two elevated carriageways (OSM 97537663/97537665).
// Leave the transverse street, service lane and expressway ramps alone.
pub(super) fn replaces(route: &Route, land: &Land, row: &[f32; 16]) -> bool {
    route.code == "K3"
        && row[5] != 0.
        && matches!(row[9] as i32, 2075 | 1884 | 6730)
        && row[1].min(row[3]) >= 2532.
        && row[1].max(row[3]) <= 2810.
        && upper(land)
}

pub(super) fn platform(code: &str, stop: Option<&Stop>) -> bool {
    code == "K3" && stop.is_some_and(|s| s.code == "335")
}

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop, land: &Land) {
    if !platform(&route.code, Some(stop)) {
        return;
    }
    let dir = route.dir as f32;
    let origin = (stop.d / 5.).round() * 5.;
    let at = |d: f32| route.sample(origin + dir * d);
    // Ease back to the existing 5.5 m railway clearance after the last
    // platform bay. End on the same 5 m grid as the adjoining renderer.
    let inside = |d: f32| 10. + (5.5 - 10.) * ((d - 105.) / 35.).clamp(0., 1.);
    for i in -21..SOUTH_END {
        let d = i as f32 * 5.;
        let a = at(d);
        let b = at(d + 5.);
        for s in [-1., 1.] {
            roadway(m, a, b, s, [inside(d), inside(d + 5.)], i % 2 == 0);
        }
    }
    // Tie into the two retained road ends, rather than leaving the
    // terrain-derived decks suspended at eye level by the north portal.
    let north = at(-105.);
    for (side, x, z) in [(dir, 3423., 2532.), (-dir, 3446., 2546.)] {
        let (rail, _) = land.nearest(x, z);
        let end = Vec3::new(x, rail.p.y + 8.25, z);
        let lateral = offset(north) * 0.5 + side * 15.25;
        let mut a = north;
        for i in 1..=12 {
            let t = i as f32 / 12.;
            let mut b = north;
            b.p += (end - north.at(lateral, 0.6, 0.)) * t;
            roadway(m, a, b, side, [10.; 2], i % 2 == 0);
            if i % 5 == 0 {
                let x = lateral - side * 0.55;
                block(m, b, [x, -1.49, 0.], [8.38, 1., 1.86], CONCRETE);
                support(m, land, b.at(x, -1.9, 0.), 1.65);
            }
            a = b;
        }
    }
    // Leave the full cross street clear at +30 m and keep supports off
    // the walks below the girders. Positive x faces west in this frame.
    for d in [-95., -65., -34., -3., 14., 49., 76., 97.] {
        let a = at(d);
        let mid = offset(a) * 0.5;
        block(m, a, [mid, -6.47, 0.], [16., 0.9, 1.72], CONCRETE);
        for s in [-1., 1.] {
            support(m, land, a.at(mid + s * 5.64, -6.7, 0.), 1.44);
            let x = mid + s * 14.7;
            block(m, a, [x, -1.49, 0.], [8.38, 1., 1.86], CONCRETE);
            support(m, land, a.at(x, -1.9, 0.), 1.65);
        }
    }
    access(m, land);
}

// The shared shoulders stop at the platform columns, leaving the two tracks
// open to the sky. Spring the barrel from those shoulders, not the track axis.
fn barrel(m: &mut Mesh, a: Frame, b: Frame, radius: f32, roof: f32, first: bool, last: bool) {
    let point = |f: Frame, i: usize, inset: f32| {
        let angle = PI * i as f32 / 16.;
        f.at(
            offset(f) * 0.5 + (radius - inset) * angle.cos(),
            roof + (4.65 - inset) * angle.sin(),
            0.,
        )
    };
    for i in 0..16 {
        let p = point(a, i, 0.);
        let q = point(a, i + 1, 0.);
        let r = point(b, i + 1, 0.);
        let s = point(b, i, 0.);
        let panel = if matches!(i, 7 | 8) {
            GLASS | 0xb6d5d2
        } else {
            (88 << 24) | 0xc6cecb
        };
        m.quad(p, q, r, s, panel);
        if i % 2 == 1 {
            m.beam(p, s, 0.085, 0.11, 0x725145);
        }
        m.beam(p, q, 0.14, 0.14, ORANGE);
        if first || last {
            let f = if last { b } else { a };
            let outer = point(f, i, 0.);
            let next = point(f, i + 1, 0.);
            let inner = point(f, i, 0.56);
            let inner_next = point(f, i + 1, 0.56);
            m.beam(outer, next, 0.29, 0.29, ORANGE);
            m.beam(inner, inner_next, 0.16, 0.16, ORANGE);
            m.beam(inner, outer.lerp(next, 0.5), 0.075, 0.075, ORANGE);
            m.beam(inner_next, outer.lerp(next, 0.5), 0.075, 0.075, ORANGE);
        }
    }
}

// Keep the carriageway outside the *actual* apron. The 17 m wide east
// polygon in seoul-streets.bin would otherwise run through its windows.
fn roadway(m: &mut Mesh, a: Frame, b: Frame, side: f32, inside: [f32; 2], dash: bool) {
    let x = offset(a) * 0.5 + side * inside[0];
    let u = offset(b) * 0.5 + side * inside[1];
    let mut band = |r: f32, y, w, h, color| {
        strip(
            m,
            a,
            b,
            x + side * r,
            u + side * r,
            y,
            y,
            side * w,
            h,
            color,
        );
    };
    band(0., 0.60, 10.5, 0., ASPHALT | 0x505156);
    band(0., 0.32, 10.5, 0., CONCRETE);
    band(8., 0.72, 2.5, 0., 0x989894);
    for r in [0., 8., 10.5] {
        band(r, 0.32, 0., if r == 0. { 0.28 } else { 0.4 }, CONCRETE);
    }
    band(0.61, 0.625, 0.13, 0., 0xefbd4f);
    band(7.53, 0.625, 0.13, 0., 0xedece3);
    if dash {
        band(4.08, 0.625, 0.15, 0., 0xedece3);
    }
    for (r, y, w, h, color) in [
        (0.23, 1.03, 0.46, 0.86, CONCRETE),
        (7.96, 1.02, 0.31, 0.84, CONCRETE),
        (10.35, 1.68, 0.1, 0.11, STEEL),
        (10.35, 1.21, 0.08, 0.08, STEEL),
        (2.1, -0.34, 1.68, 1.34, BLUE),
        (7.3, -0.34, 1.68, 1.34, BLUE),
    ] {
        m.beam(
            a.at(x + side * r, y, 0.),
            b.at(u + side * r, y, 0.),
            w,
            h,
            color,
        );
    }
    block(m, a, [x + side * 10.35, 1.21, 0.], [0.1, 1., 0.1], STEEL);
}

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    outside: f32,
    column: f32,
    roof: f32,
    first: bool,
    last: bool,
) {
    let mid = offset(a) * 0.5;
    let wall = (outside - mid).abs();
    barrel(m, a, b, (column - mid).abs(), roof, first, last);
    let hall = wall - 1.61;
    for y in [-6.06, SILL - a.p.y] {
        level(m, a, b, mid - hall, mid + hall, y, CONCRETE);
    }
    for s in [-1., 1.] {
        let mut band =
            |r: f32, y, w, h, c| strip(m, a, b, mid + s * r, mid + s * r, y, y, s * w, h, c);
        band(wall + 0.04, 1.54, 0., 0.54, ORANGE);
        band(wall + 0.04, 2.89, 0., 0.07, STEEL);
        band(hall, -1.49, wall - hall, 0., CONCRETE);
        band(hall, -6.06, 0., 0.48, CONCRETE);
        facade(m, a, b, mid + s * hall, s);
        if first || last {
            let f = if first { a } else { b };
            let x = mid + s * (wall - 3.);
            block(
                m,
                f,
                [mid + s * hall * 0.5, -3.76, 0.],
                [hall, 4.6, 0.14],
                TILE | 0xbdbab0,
            );
            block(m, f, [x, -0.16, 0.], [6., 2.58, 0.15], CONCRETE);
            block(m, f, [x, 2.46, 0.], [6., 2.66, 0.08], GLASS | 0x97a8ad);
            for i in 0..=4 {
                block(
                    m,
                    f,
                    [x + (i as f32 - 2.) * 1.47, 2.46, 0.],
                    [0.09, 2.7, 0.13],
                    STEEL,
                );
            }
            block(m, f, [x, 3.81, 0.], [6., 0.13, 0.19], STEEL);
            block(m, f, [x - s * 0.95, roof, 0.], [4.9, 0.33, 0.3], ORANGE);
            // Match the ten segments of oksu::canopy's eave at each end.
            let spring = (column - mid).abs() + 0.73;
            let mut top = f.at(mid + s * (wall - 6.), roof, 0.);
            for j in 0..=10 {
                let angle = PI * j as f32 / 20.;
                let r = spring + (wall - spring) * angle.sin();
                let y = 3.84 + (roof - 3.84) * angle.cos();
                let next = f.at(mid + s * r, y, 0.);
                let sill = |p: Vec3| p.with_y(f.p.y + 3.81);
                m.quad(top, next, sill(next), sill(top), GLASS | 0x9ca9a9);
                m.beam(top, next, 0.13, 0.13, STEEL);
                top = next;
            }
        }
    }
}

// Clip the hall wall, glazing and mullions to the same 3.5 m opening.
// The two running alignments put the door on different bay boundaries.
fn facade(m: &mut Mesh, a: Frame, b: Frame, x: f32, s: f32) {
    let p = a.at(x, 0., 0.);
    let q = b.at(x, 0., 0.);
    let point = |t: f32, y: f32| p.lerp(q, t) + Vec3::Y * y;
    let mut panels = |lo: f32, hi: f32| {
        if hi - lo < 0.001 {
            return;
        }
        m.quad(
            point(lo, -6.06),
            point(hi, -6.06),
            point(hi, -1.42),
            point(lo, -1.42),
            TILE | 0xc9c4ba,
        );
        let edge = a.r * (s * 0.06);
        for (y, h, c) in [(-2.92, 1.21, REFLECT | 0x354955), (-5.78, 0.26, BLUE)] {
            m.beam(point(lo, y) + edge, point(hi, y) + edge, 0.09, h, c);
        }
        for t in [lo, (lo + hi) * 0.5] {
            let pt = point(t, -2.92) + edge * 2.;
            m.beam(pt - Vec3::Y * 0.64, pt + Vec3::Y * 0.64, 0.11, 0.1, STEEL);
        }
    };
    for (inner, outer, _) in ENTRIES {
        let start = Vec3::new(inner[0], p.y, inner[1]);
        let span = Vec3::new(outer[0], p.y, outer[1]) - start;
        if span.dot(a.r) * s < 0. {
            continue;
        }
        let n = span.cross(Vec3::Y).normalize();
        let delta = (q - p).dot(n);
        let t = (start - p).dot(n) / delta;
        let half = 1.75 / delta.abs();
        if t + half <= 0. || t - half >= 1. {
            continue;
        }
        let lo = (t - half).max(0.);
        let hi = (t + half).min(1.);
        panels(0., lo);
        panels(hi, 1.);
        m.quad(
            point(lo, -2.6),
            point(hi, -2.6),
            point(hi, -1.42),
            point(lo, -1.42),
            TILE | 0xc9c4ba,
        );
        m.beam(point(lo, -2.75), point(hi, -2.75), 0.33, 0.34, ORANGE);
        return;
    }
    panels(0., 1.);
}

fn support(m: &mut Mesh, land: &Land, top: Vec3, width: f32) {
    let foot = Vec3::new(
        top.x,
        land.ground(top.x, top.z).min(top.y - 0.5) - 1.2,
        top.z,
    );
    m.beam(foot, top, width, width, 0xbab9af);
}

// Split stairs at 5/6 to the west and 1/2 to the east. Keep the first
// landing open laterally to the cross-passage, with no rail across its mouth.
fn stairs(m: &mut Mesh, land: &Land, start: Vec3, end: [f32; 2]) {
    let target = Vec3::new(end[0], SILL, end[1]);
    let along = (target - start).normalize();
    let across = along.cross(Vec3::Y);
    let len = start.distance(target);
    let walk = (len - 16.64).max(1.8);
    let run = (len - walk - 2.24) / 3.;
    let drop = (SILL - land.ground(target.x, target.z) - 0.22) / 3.;
    let rail = |m: &mut Mesh, p: Vec3, q: Vec3| {
        let n = (p.distance(q) / 1.15).ceil() as usize;
        for s in [-1., 1.] {
            let side = across * (s * 1.72);
            for (y, w, h, c) in [
                (-0.26, 0.14, 0.51, BLUE),
                (0.51, 0.06, 0.06, STEEL),
                (1.06, 0.09, 0.09, 0xe1dfda),
            ] {
                let shift = side + Vec3::Y * y;
                m.beam(p + shift, q + shift, w, h, c);
            }
            for i in 0..=n {
                let base = p.lerp(q, i as f32 / n as f32) + side;
                m.beam(
                    base - Vec3::Y * 0.1,
                    base + Vec3::Y * 1.06,
                    0.065,
                    0.065,
                    STEEL,
                );
            }
        }
    };
    let mut p = start + along * walk;
    m.beam(
        start - Vec3::Y * 0.24,
        p - Vec3::Y * 0.24,
        3.5,
        0.48,
        CONCRETE,
    );
    rail(m, start + along * 1.76, p);
    let n = (drop / 0.175).ceil();
    for flight in 0..3 {
        let q = p + along * run - Vec3::Y * drop;
        rail(m, p, q);
        for i in 0..n as usize {
            let step = p.lerp(q, (i + 1) as f32 / n);
            let edge = step - Vec3::Y * 0.24;
            m.beam(edge - along * (run / n + 0.012), edge, 3.42, 0.48, 0xaaa99f);
            m.beam(step - along * 0.042, step, 3.38, 0.026, 0x675f52);
        }
        p = q + along * 1.12;
        m.beam(q - Vec3::Y * 0.24, p - Vec3::Y * 0.24, 3.45, 0.48, CONCRETE);
        if flight < 2 {
            rail(m, q, p);
            support(m, land, q.lerp(p, 0.5) - Vec3::Y * 0.44, 0.92);
        } else {
            m.beam(q + along * 0.36, p - along * 0.36, 3.36, 0.035, 0xe5b343);
        }
    }
}

fn access(m: &mut Mesh, land: &Land) {
    for (inner, outer, feet) in ENTRIES {
        let p = Vec3::new(inner[0], SILL, inner[1]);
        let q = Vec3::new(outer[0], SILL, outer[1]);
        let along = (q - p).normalize();
        let right = along.cross(Vec3::Y);
        let slab = Vec3::Y * 0.33;
        m.beam(p - slab, q + along * 1.78 - slab, 3.67, 0.66, BLUE);
        support(m, land, q - slab, 1.19);
        for s in [-1., 1.] {
            let side = right * (1.78 * s);
            let end = q + side - along * 1.74;
            let start = p + side;
            for y in [0.53, 1.06] {
                m.beam(start + Vec3::Y * y, end + Vec3::Y * y, 0.08, 0.08, STEEL);
            }
            for i in 0..=12 {
                let foot = start.lerp(end, i as f32 / 12.);
                m.beam(foot, foot + Vec3::Y * 1.06, 0.08, 0.08, STEEL);
            }
        }
        for &foot in feet {
            stairs(m, land, q, foot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::{Atlas, dongho, index, read};
    use glam::{Vec2, Vec3Swizzles};

    #[test]
    fn southern_roadways_meet_dongho_without_a_gap_or_duplicate_bay() {
        for route in Route::catalog().iter().filter(|r| r.code == "K3") {
            let stop = route.stops.iter().find(|s| s.code == "335").unwrap();
            let origin = (stop.d / 5.).round() * 5.;
            let at = |i: i32| route.sample(origin + (route.dir * i) as f32 * 5.);
            let joint = at(SOUTH_END);
            assert!(!dongho::contains("K3", at(SOUTH_END - 1), joint));
            assert!(dongho::contains("K3", joint, at(SOUTH_END + 1)));
        }
    }

    #[test]
    fn both_directions_clear_the_aprons_and_street_below() {
        let atlas = Atlas {
            terrain: index(read("seoul-dem.bin")),
            ..Atlas::default()
        };
        let mut directions = 0;
        for route in Route::catalog().iter().filter(|r| r.code == "K3") {
            let stop = route.stops.iter().find(|s| s.code == "335").unwrap();
            let land = Land {
                atlas: &atlas,
                samples: (-12..=12)
                    .map(|i| route.sample(stop.d + i as f32 * 20.))
                    .collect(),
                campus: None,
                konkuk: None,
            };
            let mut mesh = Mesh::default();
            station(&mut mesh, route, stop, &land);
            let mut deck = 0;
            for v in &mesh.vertices {
                let p = Vec3::from_array(v.position);
                assert!(p.is_finite());
                if p.y > 27. && (2610.0..2780.).contains(&p.z) {
                    let (rail, distance) = land.nearest(p.x, p.z);
                    assert!(distance > rail.gap * 0.5 + 1.61 + 6.01, "{p}");
                    deck += 1;
                }
                if p.y >= 18. {
                    continue;
                }
                for (a, b, width) in [
                    ([3468., 2731.], [3507., 2723.], 14.),
                    ([3435., 2738.], [3468., 2731.], 7.),
                    ([3448., 2686.], [3455., 2703.], 5.),
                    ([3455., 2703.], [3461., 2719.], 5.),
                    ([3461., 2719.], [3468., 2731.], 5.),
                ] {
                    let a = Vec2::from(a);
                    let span = Vec2::from(b) - a;
                    let t = (p.xz() - a).dot(span) / span.length_squared();
                    let closest = a + span * t.clamp(0., 1.);
                    assert!(p.xz().distance(closest) > width * 0.5, "{p} near {closest}");
                }
            }
            assert!(deck > 0);
            for (_, _, feet) in ENTRIES {
                for &[x, z] in feet {
                    let y = land.ground(x, z);
                    assert!((y - 13.14).abs() < 0.01);
                }
            }
            directions += 1;
        }
        assert_eq!(directions, 2);
    }
}
