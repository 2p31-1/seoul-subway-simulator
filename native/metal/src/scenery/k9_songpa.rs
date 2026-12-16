//! Commons: Seokchon_Gobun_Station_2.JPG, 934_Songpanaru_platform.jpg,
//! 935_Hansung_Baekje_platform.jpg. Dimensions estimated from the door bays.
use super::{
    Frame, Mesh, Route, Stop, block, circle_column, inscription, k8_lights, level, platform_doors,
    strip, suspended_sign,
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hall {
    Gobun,
    Songpanaru,
    Hanseong,
}

const SOFFIT: f32 = 4.58;

pub(super) fn sign(m: &mut Mesh, route: &Route, stop: &Stop, a: Frame, x: f32) {
    let mounts = [x - 1.04, x + 1.04].map(|x| (x, SOFFIT));
    suspended_sign(m, route, stop, a, x, 3.94, 2.5, mounts, false);
}

impl Hall {
    pub(super) fn at(route: &Route, stop: &Stop) -> Option<Self> {
        if !matches!(route.code.as_str(), "K9" | "K9X") {
            return None;
        }
        match stop.code.as_str() {
            "932" => Some(Self::Gobun),
            "934" => Some(Self::Songpanaru),
            "935" => Some(Self::Hanseong),
            _ => None,
        }
    }

    pub(super) fn bay(
        self,
        m: &mut Mesh,
        route: &Route,
        stop: &Stop,
        a: Frame,
        b: Frame,
        edge: f32,
        side: f32,
        deck: f32,
        floor: f32,
        bay: i32,
        face: i32,
    ) {
        let x = |u| edge + side * u;
        let mid = x(deck);
        let stairs = self != Self::Gobun && (6..8).contains(&bay);
        let span = if stairs { deck - 1.42 } else { deck };
        level(m, a, b, edge, x(span), SOFFIT, 0xe1e2dd);
        strip(
            m,
            a,
            b,
            x(0.22),
            x(0.22),
            3.89,
            3.89,
            0.,
            SOFFIT - 3.89,
            0x41464a,
        );
        k8_lights::bay(m, a, edge, side, span.min(3.46), SOFFIT);
        if stairs {
            strip(
                m,
                a,
                b,
                x(span),
                x(span),
                floor,
                floor,
                0.,
                SOFFIT - floor,
                0xd4d3cd,
            );
        }
        if face != 0 {
            return;
        }
        // Own the centreline once, looking towards the same end of the island
        // on both services and in both directions.
        let (a, mid) = if route.dir > 0 {
            (a, mid)
        } else {
            (
                Frame {
                    r: -b.r,
                    f: -b.f,
                    ..b
                },
                -mid,
            )
        };
        if self != Self::Gobun && bay == 6 {
            self.access(m, a, mid, floor);
            let landing = a.at(mid, floor, 0.);
            let door_z = platform_doors::positions(route, stop)
                .map(|d| {
                    let f = route.sample(d);
                    (f.at(f.side * f.gap * 0.5, floor, 0.) - landing).dot(a.f)
                })
                .filter(|&z| z < -1.5)
                .max_by(f32::total_cmp);
            if let Some(z) = door_z {
                self.guidance(m, a, mid, floor, deck, z);
            }
        } else if bay % 2 == 0 && bay != 0 {
            if self == Self::Gobun {
                round_post(m, a, mid, floor);
            } else {
                square_post(m, a, mid, floor);
            }
        }
    }

    fn guidance(self, m: &mut Mesh, a: Frame, mid: f32, floor: f32, deck: f32, z: f32) {
        let x = mid + if self == Self::Hanseong { 0.57 } else { -0.57 };
        let y = floor + 0.015;
        block(m, a, [x, y, z * 0.5], [0.3, 0.01, -z], 0xe9af38);
        if self == Self::Hanseong {
            block(
                m,
                a,
                [mid, y, z],
                [2. * (deck - 0.83), 0.012, 0.3],
                0xe9af38,
            );
        }
        for dz in [z, -0.24] {
            block(
                m,
                a,
                [x, y + 0.005, dz],
                [0.6, 0.01, 0.46],
                (72 << 24) | 0xffcb43,
            );
        }
    }

    fn access(self, m: &mut Mesh, a: Frame, mid: f32, floor: f32) {
        // Looking up the flight, the escalator is on the right at Songpanaru.
        let s = if self == Self::Songpanaru { 1. } else { -1. };
        for side in [-1., 1.] {
            square_post(m, a, mid + side * 1.75, floor);
        }
        block(m, a, [mid, SOFFIT - 0.22, 0.], [2.82, 0.44, 0.1], 0x292a2b);
        inscription(
            m,
            "나가는 곳 ↑",
            a.at(mid, SOFFIT - 0.22, -0.057),
            a.r,
            a.up,
            1.54,
            0.21,
            super::LIT | 0xffce58,
        );
        block(
            m,
            a,
            [mid, (floor + SOFFIT) * 0.5, 9.87],
            [2.84, SOFFIT - floor, 0.1],
            0xd4d3cd,
        );
        for i in 0..28 {
            let z = i as f32 * 0.30 + 0.15;
            let h = (i + 1) as f32 * 0.17;
            for (x, w, color) in [(-0.57, 1.67, 0xaaa9a4), (0.84, 0.94, 0x515559)] {
                block(m, a, [mid + s * x, floor + h * 0.5, z], [w, h, 0.30], color);
            }
        }
        for x in [0.32, 1.36] {
            let p = |z: f32, h| a.at(mid + s * x, floor + h + z * 0.17 / 0.30, z);
            for (lo, hi, color) in [(0., 0.93, 0x879fa3), (0.93, 1.02, 0x222526)] {
                m.quad(p(0., lo), p(8.4, lo), p(8.4, hi), p(0., hi), color);
            }
        }
    }
}

fn square_post(m: &mut Mesh, a: Frame, x: f32, floor: f32) {
    block(m, a, [x, floor + 0.003, 0.], [1.14, 0.006, 1.32], 0x777875);
    let pitch = (SOFFIT - floor) / 6.;
    for i in 0..6 {
        let y = floor + i as f32 * pitch;
        block(
            m,
            a,
            [x, y + pitch * 0.5, 0.],
            [0.68, pitch, 0.83],
            0xe7e6df,
        );
        block(m, a, [x, y + 0.01, 0.], [0.69, 0.02, 0.84], 0x717472);
    }
}

fn round_post(m: &mut Mesh, a: Frame, x: f32, floor: f32) {
    circle_column(m, a, x, floor, 0.72, SOFFIT - floor, 0xe6e4df);
    for i in 1..5 {
        circle_column(m, a, x, floor + i as f32 * 0.69, 0.725, 0.018, 0x737677);
    }
    for (inner, outer, color) in [(0.67, 0.93, 0x9a9b96), (0.93, 1.19, 0x676a69)] {
        let p = |r: f32, i: i32| {
            let angle = std::f32::consts::TAU * i as f32 / 32.;
            a.at(x + r * angle.cos(), floor + 0.006, r * angle.sin())
        };
        for i in 0..32 {
            m.quad(
                p(inner, i),
                p(outer, i),
                p(outer, i + 1),
                p(inner, i + 1),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mesh::GLASS,
        scenery::{platform_doors, station},
    };

    #[test]
    fn both_services_keep_two_screen_lines_but_only_local_opens() {
        let mut count = 0;
        for route in Route::catalog() {
            for stop in &route.stops {
                let hall = Hall::at(&route, stop);
                assert_eq!(
                    hall.is_some(),
                    matches!(route.code.as_str(), "K9" | "K9X")
                        && matches!(stop.code.as_str(), "932" | "934" | "935")
                );
                if hall.is_none() {
                    continue;
                }
                let f = route.sample(stop.d);
                assert!(f.gap > 11.);
                assert_eq!(f.side, stop.side);
                let mut m = Mesh::default();
                let active = station(&mut m, &route, stop);
                assert_eq!(active, route.code == "K9");
                let quads = |indices: &[u32], color| {
                    indices
                        .chunks_exact(6)
                        .filter(|q| {
                            let v = &m.vertices[q[0] as usize];
                            let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(v));
                            words[6] == color
                        })
                        .count()
                };
                // Two rows per half-deck, two square diffusers per 5 m bay.
                assert_eq!(quads(&m.indices, super::super::LIT | 0xf3f9ed), 8 * 26);
                let doors = platform_doors::positions(&route, stop).count();
                let fixed_faces = if active { 1 } else { 2 };
                assert_eq!(quads(&m.glazing, GLASS | 0x99b9c3), 2 * doors * fixed_faces);
                if active {
                    let mut open = Mesh::default();
                    platform_doors::leaves(&mut open, &route, stop, 1.);
                    assert_eq!(open.glazing.len(), 12 * doors);
                }
                count += 1;
            }
        }
        assert_eq!(count, 12);
    }
}
