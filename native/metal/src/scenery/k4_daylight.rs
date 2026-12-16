//! https://commons.wikimedia.org/wiki/File:20250515_불암산역_승강장.jpg
//! https://commons.wikimedia.org/wiki/File:20200911_한대앞역_승강장.jpg
//! Dimensions estimated from the platform views and the web apron layout.
use super::{Frame, LIT, Mesh, circle_column, level, strip};

const OPAL: u32 = 88 << 24;
const BLUE: u32 = 0x326594;
const STEEL: u32 = 0x748984;
const CHORD: f32 = 6.91; // above the 6.695 m overhead crossbar

#[derive(Clone, Copy)]
pub(super) enum Roof {
    Buramsan,
    Handaeap,
}

impl Roof {
    pub(super) fn at(route: &str, stop: &str) -> Option<Self> {
        match (route, stop) {
            ("K4", "409") => Some(Self::Buramsan),
            ("K4", "449") => Some(Self::Handaeap),
            _ => None,
        }
    }

    pub(super) fn post_inset(self, f: Frame) -> f32 {
        match self {
            Self::Buramsan => 3.37,
            // Web station.ts: two separate aprons flanking the inner pair.
            // Keep the existing Metal deck; centre each roof on its web apron.
            Self::Handaeap => super::seongsu::split(f) * 0.5 - 1.61,
        }
    }

    pub(super) fn radius(self) -> f32 {
        match self {
            Self::Buramsan => 0.38,
            Self::Handaeap => 0.16,
        }
    }

    pub(super) fn sign(self) -> (f32, [f32; 2]) {
        match self {
            Self::Buramsan => (4.18, [CHORD, 4.99]),
            Self::Handaeap => (4.63, [CHORD; 2]),
        }
    }

    pub(super) fn bay(
        self,
        m: &mut Mesh,
        a: Frame,
        b: Frame,
        edge: f32,
        side: f32,
        floor: f32,
        post: bool,
        last: bool,
    ) {
        let x = |t| edge + side * t;
        let column = x(self.post_inset(a));
        let at = |f: Frame, t, h| f.at(x(t), h, 0.);
        let run = |m: &mut Mesh, t, h, w, depth, color| {
            m.beam(at(a, t, h), at(b, t, h), w, depth, color);
        };
        let support = |m: &mut Mesh, f: Frame| {
            let r = self.radius();
            let ring = |m: &mut Mesh, y, radius, h, color| {
                circle_column(m, f, column, y, radius, h, color);
            };
            match self {
                Self::Buramsan => {
                    ring(m, floor, r, 5.0 - floor, 0xebe6d9);
                    ring(m, floor, r + 0.018, 0.11, 0x272932);
                    for y in [2.23, 2.31, 3.29, 3.37, 4.89] {
                        ring(m, y, r + 0.008, 0.024, 0x827e74);
                    }
                }
                Self::Handaeap => {
                    ring(m, floor, r, 2.52 - floor, 0x78b6ca);
                    ring(m, 2.52, r, CHORD - 2.52, 0xd3d8d2);
                    ring(m, 2.5, r + 0.013, 0.05, STEEL);
                }
            }
        };
        if post {
            support(m, a);
        }
        if last {
            support(m, b);
        }

        // One half-span per face at Buramsan. At Handaeap both wings of
        // each apron slope to a narrow translucent ridge over the post line.
        let (left, right, crown, steel, cells) = match self {
            Self::Buramsan => {
                let back = x(6.01);
                level(m, a, b, edge, back, -1.45, 0x777770);
                strip(
                    m,
                    a,
                    b,
                    back,
                    back,
                    -1.47,
                    -1.47,
                    0.,
                    floor + 2.47,
                    0xb6aba0,
                );
                strip(
                    m,
                    a,
                    b,
                    back,
                    back,
                    floor + 1.,
                    floor + 1.,
                    0.,
                    1.36,
                    crate::mesh::GLASS | 0x9dbec3,
                );
                strip(
                    m,
                    a,
                    b,
                    back,
                    back,
                    floor + 2.36,
                    floor + 2.36,
                    0.,
                    5.22 - floor - 2.36,
                    0xb6aba0,
                );
                m.beam(at(a, 6., floor), at(a, 6., 5.2), 0.17, 0.18, 0x9d9489);
                run(m, 5.98, 2.66, 0.09, 0.07, 0x637b80);
                level(m, a, b, x(2.57), back, 4.99, 0xd3d1c9);
                level(m, a, b, x(2.57), back, 5.22, 0x888e92);
                run(m, 2.57, 5.11, 0.11, 0.27, 0xe0dfda);
                run(m, 4.45, 4.94, 0.21, 0.09, LIT | 0xfff6e6);
                strip(
                    m,
                    a,
                    b,
                    x(2.57),
                    x(2.57),
                    5.22,
                    5.22,
                    0.,
                    2.1,
                    OPAL | 0xc4deec,
                );
                for f in [Some(a), last.then_some(b)].into_iter().flatten() {
                    m.beam(at(f, 2.57, 5.2), at(f, 2.57, 7.32), 0.18, 0.18, BLUE);
                    m.beam(at(f, 3.37, 5.2), at(f, 2.57, CHORD), 0.14, 0.14, BLUE);
                }
                (-1.61 - a.gap * 0.5, 2.57, 8.31, BLUE, 6)
            }
            Self::Handaeap => {
                let centre = self.post_inset(a);
                for t in [1.16, 2. * centre - 1.16] {
                    run(m, t, CHORD - 0.13, 0.2, 0.12, LIT | 0xf9f5e8);
                }
                for t in [0.85, 2.93, 2. * centre - 2.93, 2. * centre - 0.85] {
                    run(m, t, CHORD, 0.11, 0.13, STEEL);
                }
                (-0.34, 2. * centre + 0.34, 8.02, STEEL, 8)
            }
        };
        let node = |f, i: usize, top| {
            let t = i as f32 / cells as f32;
            let rise = match self {
                Self::Buramsan => 1. - t * t,
                Self::Handaeap => 1. - (2. * t - 1.).abs(),
            };
            let y = if top {
                7.32 + (crown - 7.32) * rise
            } else {
                CHORD
            };
            at(f, left + (right - left) * t, y)
        };
        for i in 0..=cells {
            let (p, q) = (node(a, i, true), node(b, i, true));
            m.beam(p, q, 0.09, 0.1, steel);
            if i == cells {
                break;
            }
            let (u, v) = (node(a, i + 1, true), node(b, i + 1, true));
            let panel = match self {
                Self::Buramsan => OPAL | 0xc4deec,
                Self::Handaeap if (3..5).contains(&i) => OPAL | 0xffefc6,
                Self::Handaeap => 0x435963,
            };
            m.quad(p, u, v, q, panel);
            for f in [Some(a), last.then_some(b)].into_iter().flatten() {
                let from = node(f, i, i % 2 == 0);
                let to = node(f, i + 1, i % 2 != 0);
                m.beam(from, to, 0.08, 0.08, steel);
                m.beam(node(f, i, true), node(f, i + 1, true), 0.13, 0.13, steel);
            }
            m.beam(p.lerp(q, 0.5), u.lerp(v, 0.5), 0.07, 0.07, steel);
            m.beam(p, v, 0.05, 0.05, steel);
        }
        for f in [Some(a), last.then_some(b)].into_iter().flatten() {
            m.beam(at(f, left, CHORD), at(f, right, CHORD), 0.16, 0.17, steel);
            if matches!(self, Self::Handaeap) {
                for i in [0, cells / 2, cells] {
                    m.beam(node(f, i, false), node(f, i, true), 0.13, 0.13, steel);
                }
            }
        }
        match self {
            Self::Buramsan => run(m, 0.85, CHORD, 0.11, 0.13, steel),
            Self::Handaeap => {
                for i in [0, cells / 2, cells] {
                    let p = node(a, i, false);
                    let q = node(b, i, false);
                    let peak = node(a, i, true).lerp(node(b, i, true), 0.5);
                    m.beam(p, q, 0.14, 0.15, steel);
                    m.beam(p, peak, 0.09, 0.09, steel);
                    m.beam(peak, q, 0.09, 0.09, steel);
                }
            }
        }
    }
}

#[test]
fn both_faces_clear_the_running_roads_from_end_to_end() {
    let mut runs = 0;
    for route in crate::Route::catalog() {
        for stop in &route.stops {
            let Some(roof) = Roof::at(&route.code, &stop.code) else {
                continue;
            };
            assert_eq!(route.code, "K4");
            assert!(matches!(stop.code.as_str(), "409" | "449"));
            runs += 1;
            let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            assert_eq!(stop.length, 210.);
            for i in 0..42 {
                let d = start + 5. * i as f32;
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                for (axis, side) in [(0., stop.side), (super::offset(a), -stop.side)] {
                    let mut m = Mesh::default();
                    roof.bay(
                        &mut m,
                        a,
                        b,
                        axis + side * 1.61,
                        side,
                        1.13,
                        i % 2 == 0,
                        i == 41,
                    );
                    let mut high = false;
                    let mut support = false;
                    for vertex in m.vertices {
                        let p = glam::Vec3::from_array(vertex.position) - a.p;
                        let inset = (p.dot(a.r) - axis) * side - 1.61;
                        let y = p.dot(a.up);
                        // Ignore the underside of the viaduct below rail level.
                        if inset < 0. && y >= 0. {
                            assert!(y > 6.695, "{} bay {i}: {inset}, {y}", stop.code);
                        }
                        high |= y > 7.9;
                        support |= y < 1.2 && (inset - roof.post_inset(a)).abs() < 0.45;
                    }
                    assert!(high);
                    assert_eq!(support, i % 2 == 0 || i == 41);
                }
            }
        }
    }
    assert_eq!(runs, 4);
}
