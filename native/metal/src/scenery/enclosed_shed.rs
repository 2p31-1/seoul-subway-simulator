//! Commons: Seoul-metro-710-Dobongsan-station-platform-20181122-125514.jpg
//! and Namwirye_station_platform.jpg. Profiles follow dobong.ts and namwirye.ts,
//! raised to clear the native overhead line crossbars (top 6.695 m).
use super::{Frame, LIT, Mesh, block, offset, strip};
use crate::mesh::GLASS;

pub(super) const BEARING: f32 = 7.25;
const STEEL: u32 = 0x868c8b;
const OPAL: u32 = 88 << 24;

#[derive(Clone, Copy)]
pub(super) enum Shed {
    Dobongsan,
    Namwirye,
}

impl Shed {
    pub(super) fn at(route: &str, stop: &str) -> Option<Self> {
        match (route, stop) {
            ("K7", "710") => Some(Self::Dobongsan),
            ("K8", "821") => Some(Self::Namwirye),
            _ => None,
        }
    }

    // Each platform owns half the shed. Both halves terminate at the same
    // sampled track midpoint, including the curved approach at Dobongsan.
    pub(super) fn bay(self, m: &mut Mesh, a: Frame, b: Frame, wall: f32, s: f32, last: bool) {
        let half = (wall - offset(a) * 0.5).abs();
        let point = |f: Frame, x: f32, y: f32| f.at(offset(f) * 0.5 + s * x, y, 0.);
        let panel = |m: &mut Mesh, x, y, u, v, color| {
            m.quad(
                point(a, x, y),
                point(b, x, y),
                point(b, u, v),
                point(a, u, v),
                color,
            );
            m.beam(point(a, u, v), point(b, u, v), 0.10, 0.15, STEEL);
        };
        let ribs = [a, b].into_iter().take(if last { 2 } else { 1 });
        let top = BEARING + 0.48;
        match self {
            Self::Dobongsan => {
                let arch = |i: i32| {
                    let t = i as f32 / 8.;
                    (half * t, top + 1.94 * (1. - t * t))
                };
                for i in 0..8 {
                    let (x, y) = arch(i);
                    let (u, v) = arch(i + 1);
                    let color = if i == 0 { OPAL | 0xe1e9e8 } else { 0xc2c3ba };
                    panel(m, x, y, u, v, color);
                    for f in ribs.clone() {
                        let low = point(f, x, y - 0.48);
                        let high = point(f, u, v);
                        m.beam(point(f, x, y), high, 0.11, 0.12, STEEL);
                        m.beam(low, point(f, u, v - 0.48), 0.11, 0.11, STEEL);
                        m.beam(low, high, 0.066, 0.066, STEEL);
                    }
                }
            }
            Self::Namwirye => {
                panel(m, 0., top, 2.7, top, 0x51595e);
                panel(m, 2.7, top, 4.49, top, OPAL | 0xe0ecf3);
                panel(m, 4.49, top, half, top, 0xd6d6cc);
                for f in ribs.clone() {
                    m.beam(
                        point(f, 0., top - 0.24),
                        point(f, half, top - 0.24),
                        0.19,
                        0.48,
                        STEEL,
                    );
                }
            }
        }

        // The common platform includes a knee wall up to 2.13 m. Glaze
        // above it rather than leaving a gap up to the new eaves.
        strip(
            m,
            a,
            b,
            wall,
            wall,
            2.13,
            2.13,
            0.,
            top - 2.13,
            GLASS | 0xbccfd2,
        );
        for z in [0., 2.5] {
            block(
                m,
                a,
                [wall, (top + 2.13) * 0.5, z],
                [0.14, top - 2.13, 0.13],
                STEEL,
            );
        }
        for y in [3.75, 5.9, BEARING] {
            m.beam(a.at(wall, y, 0.), b.at(wall, y, 0.), 0.16, 0.13, STEEL);
        }
        // Tie both light rails and sign hangers into the transverse ribs.
        for f in ribs {
            if let Self::Dobongsan = self {
                let tie = half - 2.64;
                let rise = 1.94 * (1. - (tie / half).powi(2));
                m.beam(
                    point(f, tie, BEARING),
                    point(f, tie, BEARING + rise),
                    0.15,
                    0.15,
                    STEEL,
                );
                m.beam(
                    point(f, half - 6., BEARING),
                    point(f, half, BEARING),
                    0.18,
                    0.20,
                    STEEL,
                );
            }
        }
        for x in [half - 5.55, half - 4.25] {
            m.beam(
                point(a, x, BEARING - 0.13),
                point(b, x, BEARING - 0.13),
                0.17,
                0.30,
                STEEL,
            );
        }
        block(
            m,
            a,
            [wall - s * 5.55, BEARING - 0.33, 2.5],
            [0.13, 0.11, 4.72],
            LIT | 0xf3f9fa,
        );
    }
}

#[test]
fn roof_panels_cover_every_bay_in_both_directions() {
    use super::{Route, station};
    let mut checked = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let (faces, panel) = match (route.code.as_str(), stop.code.as_str()) {
                ("K2", "231" | "232") => (2, GLASS | 0xf5edcd),
                ("K2", "233" | "237") => (2, GLASS | 0xfff5da),
                ("K7", "709") => (1, OPAL | 0xcbd4dd),
                ("K7", "710") => (2, OPAL | 0xe1e9e8),
                ("K8", "821") => (2, OPAL | 0xe0ecf3),
                ("Ke", "A11") => (2, 0xe6e7e4),
                ("Kb", "I201" | "I202") => (2, GLASS | 0xddeff6),
                _ => continue,
            };
            let mut mesh = Mesh::default();
            station(&mut mesh, &route, stop);
            let mut rods = 0;
            let mut boards = 0;
            let panels = mesh.vertices.chunks_exact(4).filter(|quad| {
                let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                match words[6] {
                    0x51585a => rods += 1,
                    0x22272e => boards += 1,
                    0x8b9493 => panic!("duplicate default canopy at {}", stop.name),
                    _ => {}
                }
                words[6] == panel
            });
            let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            let end = ((stop.d + stop.length * 0.5) / 5.).round() * 5.;
            let mut bays = vec![0u8; ((end - start) / 5.) as usize];
            for quad in panels {
                let p = |i: usize| {
                    let xyz: &[f32] = bytemuck::cast_slice(&quad[i..=i]);
                    super::Vec3::from_slice(xyz)
                };
                let centre = (p(0) + p(1) + p(2) + p(3)) * 0.25;
                let (i, f) = (0..bays.len())
                    .map(|i| (i, route.sample(start + i as f32 * 5. + 2.5)))
                    .find(|(_, f)| (centre - f.p).dot(f.f).abs() < 2.5)
                    .unwrap();
                let side = ((centre - f.p).dot(f.r) > offset(f) * 0.5) as u8;
                assert_eq!(bays[i] & (1 << side), 0, "{} bay {i}", stop.name);
                bays[i] |= 1 << side;
            }
            let signs = (3..bays.len()).step_by(8).count() * faces;
            assert_eq!(boards, signs * 6, "{}", stop.name);
            assert_eq!(rods, signs * 12, "{}", stop.name);
            for mask in bays {
                assert_eq!(
                    mask.count_ones() as usize,
                    faces,
                    "{} {}",
                    stop.name,
                    route.dir
                );
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 20);
}
