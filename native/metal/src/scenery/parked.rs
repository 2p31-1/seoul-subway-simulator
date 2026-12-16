//! Only the fixed Seoul lots. Street segments and moving traffic are not bays.
use super::{ASPHALT, LIT, Land, Mesh, REFLECT, Vec3};
use std::collections::HashMap;

// geometry.ts random(). Keep occupancy independent of the streamed window.
fn random(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f64 / 4294967296.
    }
}

pub(super) fn build(m: &mut Mesh, land: &Land<'_>) {
    // Interpolate the actual terrain triangles, including west of x=0.
    let mut grid = HashMap::new();
    let mut surface = |p: Vec3| {
        let corner = (p / 32.).floor() * 32.;
        let mut height = |dx, dz| {
            let (x, z) = (corner.x + dx, corner.z + dz);
            *grid
                .entry((x as i32, z as i32))
                .or_insert_with(|| land.ground(x, z))
        };
        let (u, v) = (p.x - corner.x, p.z - corner.z);
        let a = height(0., 0.);
        let b = if u > v {
            height(32., 0.)
        } else {
            height(0., 32.)
        };
        let c = height(32., 32.);
        p.with_y(a + ((b - a) * u.max(v) + (c - b) * u.min(v)) / 32.)
    };
    if land.nearest(7944., 3930.).1 < 1300. {
        ttukseom(m, |p| surface(p) + Vec3::Y * 0.12);
    }
    if land.nearest(-1820., 4554.).1 < 1300. {
        ichon(m, |p| surface(p) + Vec3::Y * 0.23);
    }
}

// ttukseom.ts: eastern surface lot, adjoining OSM 552615436. Each pair
// joins opposite vertices of the pavement outline, not a traffic lane.
const LOT: [[(f32, f32); 2]; 4] = [
    [(7880., 3923.), (7862., 3935.)],
    [(7915., 3918.), (7913., 3942.)],
    [(7963., 3924.), (8007., 3945.)],
    [(8035., 3943.), (8034., 3947.)],
];
const PARKING: [(f32, f32); 4] = [
    (7884., 3927.),
    (7917., 3923.),
    (7962., 3928.),
    (8010., 3940.),
];

fn bays(mut place: impl FnMut(Vec3, Vec3)) {
    let mut d = 1.3;
    for pair in PARKING.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, z)| Vec3::new(x, 0., z));
        let side = (b - a).normalize();
        while d < a.distance(b) {
            place(a + side * d, side);
            d += 2.6;
        }
        d -= a.distance(b);
    }
}

fn ttukseom(m: &mut Mesh, mut ground: impl FnMut(Vec3) -> Vec3) {
    for span in LOT.windows(2) {
        let [[a, b], [c, d]] = [span[0], span[1]].map(|row| row.map(|(x, z)| Vec3::new(x, 0., z)));
        let n = (a.distance(c).max(b.distance(d)) / 3.).ceil() as usize;
        let point = |i: usize, j: usize| {
            let t = i as f32 / n as f32;
            a.lerp(c, t).lerp(b.lerp(d, t), j as f32 / 16.)
        };
        for i in 0..n {
            for j in 0..16 {
                m.quad(
                    ground(point(i, j)),
                    ground(point(i, j + 1)),
                    ground(point(i + 1, j + 1)),
                    ground(point(i + 1, j)),
                    ASPHALT | 0x777774,
                );
            }
        }
    }
    let mut rng = random(552615436);
    bays(|p, side| {
        let fore = side.cross(Vec3::Y);
        let stripe = |p| p + Vec3::Y * 0.025;
        m.beam(
            stripe(ground(p)),
            stripe(ground(p + fore * 5.)),
            0.24,
            0.015,
            0xf8f4df,
        );
        let center = p + side * 1.3 + fore * 2.5;
        if !(7944. ..=7983.).contains(&center.x) || rng() < 0.23 {
            return;
        }
        let Some((base, forward, up)) = fit(center, side, &mut ground) else {
            return;
        };
        let forward = if rng() < 0.5 { -forward } else { forward };
        let suv = rng() < 0.3;
        let paint = [0xd9dad8, 0x3a4143, 0xf1f1ec, 0x324052, 0xa3a5a9][(rng() * 5.) as usize];
        car(m, base, forward, up, suv, paint);
    });
}

// Web wheel-plane and crease limits. Reject a bay rather than bury wheels.
fn fit(p: Vec3, side: Vec3, ground: &mut impl FnMut(Vec3) -> Vec3) -> Option<(Vec3, Vec3, Vec3)> {
    let fore = side.cross(Vec3::Y);
    let mut slope = |d| (ground(p + d).y - ground(p - d).y) * 0.5;
    let fore = fore.with_y(slope(fore));
    let side = side.with_y(slope(side));
    if fore.y.hypot(side.y) > 0.113 {
        return None;
    }
    let center = ground(p);
    for s in [-1., 1.] {
        for t in [-1.48, 1.48] {
            let q = center + side * s + fore * t;
            if (ground(q).y - q.y).abs() > 0.065 {
                return None;
            }
        }
    }
    Some((center, fore.normalize(), fore.cross(side).normalize()))
}

// seoul-facades.ts ichon(): isolate seed 582 from unrelated willow draws.
fn ichon(m: &mut Mesh, mut ground: impl FnMut(Vec3) -> Vec3) {
    let mut rng = random(582);
    let side = Vec3::new(0.781_f32.cos(), 0., 0.781_f32.sin());
    let fore = side.cross(Vec3::Y);
    for i in 0..38 {
        let p = Vec3::new(-2009. + i as f32 * 1.95, 0., 4528. + i as f32 * 1.93);
        let center = ground(p);
        m.cuboid(
            center - Vec3::Y * 0.85,
            side,
            Vec3::Y,
            fore,
            Vec3::new(2.79, 1.7, 12.8),
            ASPHALT | 0x57585a,
        );
        for sign in [-1., 1.] {
            let base = center + Vec3::new(-2.76, 0., 2.76) * sign;
            if i % 8 == 0 {
                m.beam(base, base + Vec3::Y * 6.9, 0.12, 0.12, 0x808485);
                m.cuboid(
                    base + Vec3::Y * 6.9,
                    side,
                    Vec3::Y,
                    fore,
                    Vec3::new(0.35, 0.15, 0.9),
                    LIT | 0xffce8d,
                );
            } else if rng() <= 0.7 {
                let paint =
                    [0xd6d6d1, 0x334457, 0x99968e, 0x343537, 0xc9cbcb][(rng() * 5.) as usize];
                car(m, base, fore * sign, Vec3::Y, rng() > 0.63, paint);
            }
        }
    }
}

// road-models.ts distant sedan/SUV belt sections, in metres.
fn car(m: &mut Mesh, base: Vec3, fore: Vec3, up: Vec3, suv: bool, paint: u32) {
    let side = up.cross(fore);
    let at = |x: f32, y: f32, z: f32| base + side * x + up * y + fore * z;
    let (h, rear, waist, belt) = if suv {
        (1.69, -2.061, 1.033, 0.91)
    } else {
        (1.386, -0.981, 0.866, 0.715)
    };
    let ring = |y, w: f32, z0, z1| [at(-w, y, z0), at(-w, y, z1), at(w, y, z1), at(w, y, z0)];
    let [a, b, c, d] = ring(0.013, 0.99, -2.36, 2.36);
    m.quad(a, b, c, d, 0x383838);
    let mut lower = ring(0.149, 0.851, -2.23, 2.19);
    for (upper, color, cap) in [
        (ring(0.59, 0.941, -2.345, 2.36), paint, false),
        (ring(belt, 0.928, -2.314, 2.323), paint, false),
        (ring(waist, 0.881, -2.18, 1.36), paint, true),
        (ring(h, 0.715, rear, 0.34), REFLECT | 0x293640, false),
        (ring(h + 0.064, 0.637, rear + 0.127, 0.24), paint, true),
    ] {
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad(lower[i], lower[j], upper[j], upper[i], color);
        }
        if cap {
            m.quad(upper[0], upper[1], upper[2], upper[3], color);
        }
        lower = upper;
    }
    for s in [-1., 1.] {
        for z in [-1.46, 1.44] {
            m.cuboid(
                at(s * 0.84, 0.25, z),
                side,
                up,
                fore,
                Vec3::new(0.23, 0.5, 0.59),
                0x222326,
            );
        }
        for (z, color) in [(-2.35, 0xa32a27), (2.36, 0xedece4)] {
            m.cuboid(
                at(s * 0.63, 0.61, z),
                side,
                up,
                fore,
                Vec3::new(0.46, 0.115, 0.04),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_spacing_carries_across_bends() {
        let mut marks = vec![];
        bays(|p, _| marks.push(p));
        assert_eq!(marks.len(), 49);
        assert!((marks[0].distance(Vec3::new(7884., 0., 3927.)) - 1.3).abs() < 0.001);
        for pair in marks.windows(2) {
            assert!((2.57..2.602).contains(&pair[0].distance(pair[1])));
        }
    }

    #[test]
    fn wheel_plane_follows_crossfall_but_rejects_steep_or_broken_bays() {
        let plane = |p: Vec3| p.with_y(p.x * 0.06 + p.z * 0.08);
        let (_, fore, up) = fit(Vec3::ZERO, Vec3::X, &mut { plane }).unwrap();
        assert!(up.distance(Vec3::new(-0.06, 1., -0.08).normalize()) < 1e-5);
        assert!(fore.dot(up).abs() < 1e-5);
        assert!(fit(Vec3::ZERO, Vec3::X, &mut |p| p.with_y(p.z * 0.114)).is_none());
        assert!(fit(Vec3::ZERO, Vec3::X, &mut |p| p.with_y(p.x.abs() * 0.066)).is_none());
    }
}
