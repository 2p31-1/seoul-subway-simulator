//! Cheongdam north bank. Survey lines from src/scene/ttukseom.ts and
//! riverbus-route.ts. Seoul field photographs (path, landing, river façade):
//! https://mediahub.seoul.go.kr/archives/2013975, /2015566 and /2017458.
use super::{ASPHALT, Land, Mesh, Vec3, WINDOW};
use std::collections::HashMap;

const BIKE: &[(f32, f32)] = &[
    (7158., 3700.),
    (7232., 3749.),
    (7305., 3803.),
    (7362., 3841.),
    (7396., 3861.),
    (7510., 3922.),
    (7631., 3994.),
    (7651., 4011.),
    (7690., 4029.),
    (7750., 4052.),
    (7789., 4072.),
    (7870., 4105.),
    (7965., 4139.),
    (8181., 4205.),
    (8350., 4249.),
];
const WALK: &[(f32, f32)] = &[
    (7554., 3944.),
    (7604., 3974.),
    (7638., 3989.),
    (7732., 4036.),
    (7782., 4059.),
    (7967., 4131.),
    (8009., 4152.),
];
const LANDINGS: [(f32, f32); 2] = [(7827., 4093.), (7843., 4099.)];

pub(super) fn build(m: &mut Mesh, land: &Land<'_>) {
    if land.nearest(7700., 4030.).1 > 1500. {
        return;
    }
    // Drape both edges over the rendered 32 m triangles, not the finer
    // shoreline height function. Cache vertices shared by adjacent strips.
    let mut heights = HashMap::new();
    let mut surface = |p: Vec3| {
        let mut sample = |x: f32, z: f32| {
            *heights.entry((x as i32, z as i32)).or_insert_with(|| {
                if land.atlas.river.wet(x, z) {
                    3.55
                } else {
                    land.ground(x, z)
                }
            })
        };
        let (u, v) = (p.x % 32., p.z % 32.);
        let (x, z) = (p.x - u, p.z - v);
        let a = sample(x, z);
        let c = sample(x + 32., z + 32.);
        let b = if u > v {
            sample(x + 32., z)
        } else {
            sample(x, z + 32.)
        };
        let h = a + ((b - a) * u.max(v) + (c - b) * u.min(v)) / 32.;
        p.with_y(h.max(5.7) + 0.12)
    };
    for (path, bike) in [(WALK, false), (BIKE, true)] {
        for pair in path.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, z)| Vec3::new(x, 0., z));
            let along = (b - a).normalize();
            let across = along.cross(Vec3::Y);
            let steps = (a.distance(b) / 3.).ceil() as usize;
            let mut last: Option<(Vec3, Vec3)> = None;
            for i in 0..=steps {
                let p = a.lerp(b, i as f32 / steps as f32);
                let half = if bike { 1.875 } else { 2.35 };
                let l = surface(p - across * half);
                let r = surface(p + across * half);
                if let Some((left, right)) = last {
                    if bike {
                        // Share the edges of paint and asphalt to avoid depth fighting.
                        for (from, to, color) in [
                            (0., 0.06, 0xebe7d9),
                            (0.06, 0.47, ASPHALT | 0x504642),
                            (0.47, 0.53, 0xe3ac44),
                            (0.53, 0.94, ASPHALT | 0x504642),
                            (0.94, 1., 0xebe7d9),
                        ] {
                            m.quad(
                                left.lerp(right, from),
                                left.lerp(right, to),
                                l.lerp(r, to),
                                l.lerp(r, from),
                                color,
                            );
                        }
                    } else {
                        m.quad(left, right, r, l, 0xb5aaa0);
                    }
                }
                last = Some((l, r));
            }
        }
    }
    let landings = LANDINGS.map(|(x, z)| {
        let end = surface(Vec3::new(x, 0., z));
        let mut prev = end;
        for i in 1..=5 {
            let p = surface(end + Vec3::new(5.6, 0., -14.) * (i as f32 / 5.));
            let offset = Vec3::Y * 0.08;
            m.beam(prev - offset, p - offset, 3.6, 0.14, 0xb5aaa0);
            prev = p;
        }
        end
    });
    terminal(m, landings);
}

fn terminal(m: &mut Mesh, landings: [Vec3; 2]) {
    let origin = Vec3::new(7821., 5.7, 4126.);
    let (s, c) = 0.35_f32.sin_cos();
    let axis = Vec3::new(c, 0., s);
    let river = axis.cross(Vec3::Y);
    let at = |x: f32, y: f32, z: f32| origin + axis * x + Vec3::Y * y + river * z;
    let mut block = |x, y, z, w, h, d, color| {
        m.cuboid(at(x, y, z), axis, Vec3::Y, river, Vec3::new(w, h, d), color);
    };
    block(0., 0.4, 0., 47., 2., 14., 0x535b60);
    block(0., 0.06, 0., 47.1, 0.24, 14.1, 0x9b4232);
    for i in 0..3 {
        let y = 1.4 + i as f32 * 3.72;
        block(0., y + 1.66, 0., 43., 3.32, 10.4, WINDOW | 0x344654);
        block(0., y + 3.52, 0., 44.84, 0.4, 12.17, 0xe9e8df);
    }
    for side in [-1., 1.] {
        for i in -10..=10 {
            block(i as f32 * 2., 6.78, side * 5.21, 0.1, 10.76, 0.12, 0x222a30);
        }
        for i in -2..=2 {
            block(
                side * 21.51,
                6.78,
                i as f32 * 2.,
                0.12,
                10.76,
                0.1,
                0x222a30,
            );
        }
    }
    block(-5., 13.86, 0., 12., 2.6, 6., 0x687b87);
    for end in landings {
        let start = at((end - origin).dot(axis), 1.4, -7.);
        m.beam(
            start - Vec3::Y * 0.16,
            end - Vec3::Y * 0.16,
            2.94,
            0.32,
            0x929a9c,
        );
        for side in [-1., 1.] {
            let edge = axis * (side * 1.43);
            let rail = edge + Vec3::Y * 1.2;
            m.beam(start + rail, end + rail, 0.12, 0.14, 0xd4d7d4);
            for i in 0..10 {
                let a = start.lerp(end, i as f32 / 10.);
                let b = start.lerp(end, (i + 1) as f32 / 10.);
                m.beam(a + edge, b + rail, 0.09, 0.09, 0xacb2b0);
                m.beam(a + rail, b + edge, 0.09, 0.09, 0xacb2b0);
            }
        }
    }
}
