//! K4 410/411. The web's openStation.ts uses separate platform roofs and
//! paired light runs here. Profiles, window divisions and finishes follow:
//! https://commons.wikimedia.org/wiki/File:20250515_상계역_승강장.jpg
//! https://commons.wikimedia.org/wiki/File:Sanggye_Station.jpg
//! https://commons.wikimedia.org/wiki/File:Seoul-metro-411-Nowon-station-platform-20181126-111944.jpg
//! https://ko.wikipedia.org/wiki/파일:Nowon_Seoulline4_station.JPG
//! Dimensions, repetition and the extent of the roof lights are estimates.
use super::{Frame, LIT, Mesh, block, offset, strip};
use crate::mesh::GLASS;

pub(super) const TIE: f32 = 5.32;
const SILL: f32 = 2.13; // top of the shared platform parapet
const OPAL: u32 = 88 << 24;
const WINDOW: u32 = GLASS | 0xabc3c6;

#[derive(Clone, Copy)]
pub(super) enum Hall {
    Sanggye,
    Nowon,
}

impl Hall {
    pub(super) fn at(route: &str, stop: &str) -> Option<Self> {
        match (route, stop) {
            ("K4", "410") => Some(Self::Sanggye),
            ("K4", "411") => Some(Self::Nowon),
            _ => None,
        }
    }

    pub(super) fn bay(self, m: &mut Mesh, a: Frame, b: Frame, wall: f32, s: f32, last: bool) {
        // Measure inwards from each outside wall. The screens are 6.01 m
        // in; the overhead crossbars reach 6.695 m above rail.
        let x = |u: f32| wall - s * u;
        let (steel, skin, head, eave) = match self {
            Self::Sanggye => (0xa7a69c, 0xc5c3b8, 4.18, 4.92),
            Self::Nowon => (0x46697e, 0x81939e, 4.02, 6.13),
        };
        let run = |m: &mut Mesh, u, y, w, h, color| {
            m.beam(a.at(x(u), y, 0.), b.at(x(u), y, 0.), w, h, color)
        };
        let pane = |t: f32, y| a.at(wall, y, 0.).lerp(b.at(wall, y, 0.), t);
        // Nowon's windows have raked jambs in a tiled surround, unlike
        // the continuous strip of glazing at Sanggye.
        let (lo, hi) = match self {
            Self::Sanggye => (0., 0.),
            Self::Nowon => {
                let l = 0.17 - 0.085 * s;
                let h = 0.17 + 0.085 * s;
                for (edge, bottom, top) in [(0., l, h), (1., 1. - h, 1. - l)] {
                    m.quad(
                        pane(edge, SILL),
                        pane(bottom, SILL),
                        pane(top, head),
                        pane(edge, head),
                        super::TILE | 0xc6b69f,
                    );
                    m.beam(pane(bottom, SILL), pane(top, head), 0.09, 0.09, steel);
                }
                (l, h)
            }
        };
        m.quad(
            pane(lo, SILL),
            pane(1. - hi, SILL),
            pane(1. - lo, head),
            pane(hi, head),
            WINDOW,
        );
        // Uprights stay vertical inside the sloping jambs.
        for t in [0.3, 0.5, 0.7] {
            let p = pane(t, SILL);
            m.cuboid(
                p + a.up * ((head - SILL) * 0.5),
                a.r,
                a.up,
                a.f,
                [0.08, head - SILL, 0.065].into(),
                0x50595b,
            );
        }
        strip(m, a, b, wall, wall, head, head, 0., eave - head, 0xcac9c0);
        run(m, 0., SILL, 0.18, 0.11, steel);
        run(m, 0., head, 0.18, 0.18, steel);
        run(m, 0., 3.57, 0.09, 0.063, 0x50595b);
        run(m, 0., eave, 0.23, 0.22, steel);

        // One rib per joint plus the far end. The curved shoulders turn
        // into separate high lips at 410; at 411 the trusses meet at a
        // translucent ridge directly over the track midpoint.
        let ribs = [a, b].into_iter().take(if last { 2 } else { 1 });
        let half = (wall - offset(a) * 0.5).abs();
        let profile = match self {
            Self::Sanggye => [
                (0., eave),
                (0.42, 5.93),
                (1.31, 6.84),
                (2.64, 7.46),
                (4.32, 7.83),
                (6.1, 7.98),
                (half - 1.12, 7.98),
            ],
            Self::Nowon => [
                (0., eave),
                (1.32, 6.68),
                (2.64, 7.23),
                (4.15, 7.68),
                (5.73, 8.15),
                (7.38, 8.42),
                (half, 8.77),
            ],
        };
        for (i, pair) in profile.windows(2).enumerate() {
            let [(u, y), (v, h)] = [pair[0], pair[1]];
            let panel = match (self, i) {
                (Self::Sanggye, 2 | 4) => OPAL | 0xd6e3df,
                (Self::Nowon, 3 | 5) => OPAL | 0xe0edf2,
                _ => skin,
            };
            strip(m, a, b, x(u), x(u), y, y, x(v) - x(u), h - y, panel);
            if v < half || s > 0. {
                run(m, v, h - 0.07, 0.14, 0.17, steel);
            }
            for f in ribs.clone() {
                let p = |u, y| f.at(x(u), y, 0.);
                m.beam(p(u, y), p(v, h), 0.2, 0.14, steel);
                match self {
                    Self::Sanggye => {
                        m.beam(p(u, y - 0.19), p(v, h - 0.19), 0.08, 0.34, steel);
                        m.beam(p(u, y - 0.36), p(v, h - 0.36), 0.23, 0.055, steel);
                    }
                    Self::Nowon => {
                        m.beam(p(u, y - 0.78), p(v, h - 0.78), 0.15, 0.15, steel);
                        let mid = p((u + v) * 0.5, (y + h) * 0.5 - 0.78);
                        m.beam(p(u, y), mid, 0.08, 0.08, steel);
                        m.beam(mid, p(v, h), 0.08, 0.08, steel);
                    }
                }
            }
        }
        for f in ribs {
            block(
                m,
                f,
                [wall, (SILL + eave) * 0.5, 0.],
                [0.2, eave - SILL, 0.18],
                steel,
            );
            // Match the common bench and station-name board column line.
            // At Nowon the column meets the lower truss chord, not the
            // next (higher) roof vertex. Keep the cap below the skin.
            let (top, hanger) = match self {
                Self::Sanggye => (profile[3].1 - 0.36, 7.55),
                Self::Nowon => (profile[2].1 - 0.78, 7.20),
            };
            block(
                m,
                f,
                [x(2.64), (1.13 + top) * 0.5, 0.],
                [0.51, top - 1.13, 0.48],
                steel,
            );
            block(m, f, [x(2.64), 2.31, 0.], [0.52, 2.36, 0.49], 0xeeeae0);
            m.beam(
                f.at(x(1.), TIE, 0.),
                f.at(x(5.38), TIE, 0.),
                0.11,
                0.12,
                steel,
            );
            m.beam(
                f.at(x(5.1), TIE, 0.),
                f.at(x(5.1), hanger, 0.),
                0.055,
                0.055,
                steel,
            );
        }
        for u in [1.16, 5.1] {
            run(m, u, TIE - 0.11, 0.25, 0.12, 0x60696d);
            run(m, u, TIE - 0.19, 0.17, 0.048, LIT | 0xf6f6e6);
        }
    }
}

#[cfg(test)]
#[test]
fn windows_and_high_roof_cover_both_faces_and_directions() {
    use super::{Route, station, track_axis};
    use glam::Vec3;

    let mut checked = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K4") {
        for stop in route
            .stops
            .iter()
            .filter(|s| matches!(s.code.as_str(), "410" | "411"))
        {
            let mut m = Mesh::default();
            assert!(station(&mut m, route, stop));
            let mut panels = Vec::new();
            for quad in m.vertices.chunks_exact(4) {
                let words: &[u32] = bytemuck::cast_slice(quad);
                let color = words[6];
                assert!(!matches!(color, 0x698792 | 0x8b9493));
                if color == WINDOW || color >> 24 == 88 || color == 0xc4c8c8 {
                    let points: [Vec3; 4] = std::array::from_fn(|i| quad[i].position.into());
                    panels.push((color, points));
                }
            }
            assert_eq!(stop.length, 210.);
            let start = ((stop.d - 105.) / 5.).round() * 5.;
            for i in 0..42 {
                let d = start + i as f32 * 5.;
                let a = route.sample(d);
                let b = route.sample(d + 5.);
                for k in 0..2 {
                    let side = if k == 0 { -a.side } else { a.side };
                    let wall = track_axis(a, k) + side * 7.62;
                    let (inset, height, roof) = if stop.code == "410" {
                        (6.1, 7.98, OPAL | 0xd6e3df)
                    } else {
                        (7.38, 8.42, OPAL | 0xe0edf2)
                    };
                    for (color, x, y, tolerance) in [
                        (roof, wall - side * inset, height, 0.01),
                        (WINDOW, wall, SILL, 1.35),
                        // The platform-door header remains 0.16 m behind
                        // the edge, 0.20 m wide, independent of the roof.
                        (0xc4c8c8, wall - side * 5.85 - 0.10, 3.9, 0.01),
                        (0xc4c8c8, wall - side * 5.85 + 0.10, 3.9, 0.01),
                    ] {
                        assert!(
                            panels.iter().any(|(c, points)| {
                                *c == color
                                    && [a, b].iter().all(|f| {
                                        points
                                            .iter()
                                            .any(|p| p.distance(f.at(x, y, 0.)) < tolerance)
                                    })
                            }),
                            "{} {} bay {i} face {k} {color:x}",
                            stop.code,
                            route.dir
                        );
                    }
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 336);
}
