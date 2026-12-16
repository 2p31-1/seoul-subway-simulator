//! Geometry equivalent of the repeating sheets in src/scene/seoul-facades.ts.
//! Compare the deep bands around the shop glazing at Konkuk (Seoul Institute,
//! https://data.si.re.kr/photo/07F00313Dc10000생활) and the pale balcony frames
//! at Seobinggo (https://sta.nuttari.net/photo/17/05/307c519eb4.jpg).
//! Projections are estimates within shopfronts' existing 24 cm pier allowance.
use super::{LIT, Mesh, OFFICE_WINDOW, Vec3, WINDOW, hash, shade};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Style {
    Apartment,
    Office,
    Brick,
    Shop,
}

impl Style {
    pub(super) fn new(kind: f32, w: f32, l: f32, h: f32) -> Self {
        if kind == 1. || kind == 0. && h > 28. && w.max(l) > 2. * w.min(l) {
            Self::Apartment
        } else if kind == 2. || h >= 27. && kind == 0. {
            Self::Office
        } else if h < 14. && w * l < 300. {
            Self::Brick
        } else {
            // shopfronts also uses kind 3 for masonry with named tenants.
            Self::Shop
        }
    }
}

pub(super) struct Facade {
    style: Style,
    rows: i32,
    pub(super) pitch: f32,
    tone: u32,
    seed: u32,
}

impl Facade {
    pub(super) fn new(style: Style, h: f32, levels: f32, tone: u32, seed: u32) -> Self {
        let nominal = if style == Style::Office { 4. } else { 3. };
        let rows = if levels > 0. { levels } else { h / nominal };
        let rows = rows.round().clamp(1., 100.) as i32;
        Self {
            style,
            rows,
            pitch: h / rows as f32,
            tone,
            seed,
        }
    }

    pub(super) fn wall(&self, m: &mut Mesh, centre: Vec3, out: Vec3, span: f32, near: bool) {
        // Top and height in the web atlas' 64-pixel storey. Brick has two
        // distinct punched openings per 6.2 m module.
        let (module, top, height, coverage) = match self.style {
            Style::Apartment => (6.2, 6., 46., 0.94),
            Style::Office => (7.4, 3., 45., 0.97),
            Style::Brick => (6.2, 11., 30., 44. / 64.),
            Style::Shop => (6.2, 7., 44., 0.93),
        };
        let mut bays = (span / module).round().max(1.) as i32;
        if self.style == Style::Brick && span > 4. {
            bays *= 2;
        }
        let bay = span / bays as f32;
        let width = bay * coverage;
        let sill = self.pitch * (64. - top - height) / 64.;
        let rise = Vec3::Y * (self.pitch * height / 64.);
        let full = Vec3::Y * (self.pitch * self.rows as f32);
        let side = Vec3::Y.cross(out);
        let left = centre - side * (span * 0.5);
        let office = self.style == Style::Office;
        let frame = if office { 0x324550 } else { 0xdee1df };
        let pier = if office {
            0x465863
        } else {
            shade(self.tone, 1.04)
        };
        let balcony = self.style == Style::Apartment;
        // In the middle distance, cover each ribbon with shared full-height
        // dividers: O(floors + bays), without stretching seven rows up a tower.
        for j in 1..bays {
            let p = left + side * (bay * j as f32);
            let edge = side * ((bay - width) * 0.5).max(0.08);
            let front = p + out * if near { 0.24 } else { 0.15 };
            let a = front - edge;
            let b = front + edge;
            m.quad(a, b, b + full, a + full, pier);
            if near {
                for (a, b) in [(p - edge, a), (b, p + edge)] {
                    m.quad(a, b, b + full, a + full, shade(pier, 0.76));
                }
            }
        }
        let margin = (bay - width) * 0.5;
        let panels = if near { bays } else { 1 };
        for n in 0..self.rows {
            let start = left + Vec3::Y * (self.pitch * n as f32 + sill);
            for j in 0..panels {
                let a = start + side * (bay * j as f32 + margin) + out * 0.08;
                let length = if near { width } else { span - margin * 2. };
                let b = a + side * length;
                let tint = hash(self.seed as i32, n * 101 + j) % 12;
                let glass = match tint {
                    0..=2 if near && !office => 0x929e9e,
                    3..=5 => 0x415969,
                    6..=9 => 0x546b75,
                    _ => 0x698693,
                };
                let glazing = if office { OFFICE_WINDOW } else { WINDOW };
                let flags = if length > 12. { glazing | LIT } else { glazing };
                let low = shade(glass, 0.77) | flags;
                let high = shade(glass, 1.22) | flags;
                m.tinted_quad([a, b, b + rise, a + rise], [low, low, high, high]);
                if !near {
                    continue;
                }
                // A continuous backing outlines the sash. The glass remains
                // behind the vertical bars and the projecting sill.
                let trim = Vec3::Y * (self.pitch * 0.022).min(0.08);
                let edge = side * margin.min(0.07);
                let p = a - edge - out * 0.04;
                let q = b + edge - out * 0.04;
                m.quad(p - trim, q - trim, q + rise + trim, p + rise + trim, frame);
                let panes = (width / 1.12).round().clamp(2., 6.) as i32;
                for k in 1..panes {
                    let mid = a.lerp(b, k as f32 / panes as f32) + out * 0.04;
                    let half = side * if k * 2 == panes { 0.064 } else { 0.033 };
                    let (p, q) = (mid - half, mid + half);
                    m.quad(p, q, q + rise, p + rise, frame);
                }
            }
            if near {
                let a = start + side * margin;
                let b = a + side * (span - 2. * margin);
                let lip = out * 0.21;
                let drop = Vec3::Y * (self.pitch * 0.05).min(0.15);
                m.quad(a, a + lip, b + lip, b, frame);
                let p = a + lip;
                let q = b + lip;
                m.quad(p - drop, q - drop, q, p, shade(pier, 0.82));
                if balcony {
                    let rail = out * 0.17 + rise * (15. / 46.);
                    let bar = Vec3::Y * 0.075;
                    m.quad(a + rail, b + rail, b + rail + bar, a + rail + bar, frame);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_levels_override_web_estimates() {
        assert_eq!(Style::new(0., 31., 11., 47.), Style::Apartment);
        assert_eq!(Style::new(0., 31., 21., 47.), Style::Office);
        assert_eq!(Style::new(0., 15., 11., 12.), Style::Brick);
        assert_eq!(Style::new(3., 30., 12., 12.), Style::Shop);
        assert_eq!(Facade::new(Style::Office, 36., 0., 0, 0).rows, 9);
        assert_eq!(Facade::new(Style::Apartment, 36., 0., 0, 0).rows, 12);
        assert_eq!(Facade::new(Style::Apartment, 47., 17., 0, 0).rows, 17);
    }

    #[test]
    fn both_faces_of_a_corner_keep_the_building_use() {
        // Two walls meeting at a corner, near and middle distance. The
        // shader used to hash each wall plane, mixing uses round a corner.
        for (style, glazing) in [
            (Style::Apartment, WINDOW >> 24),
            (Style::Shop, WINDOW >> 24),
            (Style::Office, OFFICE_WINDOW >> 24),
        ] {
            let f = Facade::new(style, 60., 0., 0xd8d4cc, 7);
            for near in [true, false] {
                for (centre, out, span) in [
                    (Vec3::new(0., 0., 10.), Vec3::Z, 31.),
                    (Vec3::new(15.5, 0., 0.), Vec3::X, 20.),
                ] {
                    let mut mesh = Mesh::default();
                    f.wall(&mut mesh, centre, out, span, near);
                    let uses: Vec<u32> = mesh
                        .vertices
                        .iter()
                        .map(|v| v.color >> 24 & !1)
                        .filter(|&b| b == WINDOW >> 24 || b == OFFICE_WINDOW >> 24)
                        .collect();
                    assert!(!uses.is_empty());
                    assert!(uses.iter().all(|&b| b == glazing), "{style:?}");
                }
            }
        }
    }

    #[test]
    fn guui_slab_keeps_seventeen_storeys_and_shared_piers() {
        // seoul-buildings.bin: [10142, 3129, 31, 11, 2523, 47, 1, 17].
        let f = Facade::new(Style::Apartment, 47., 17., 0xe7e6df, hash(10142, 3129));
        let wall = |near| {
            let mut mesh = Mesh::default();
            f.wall(&mut mesh, Vec3::ZERO, Vec3::Z, 31., near);
            for v in &mesh.vertices {
                let [x, y, z] = v.position;
                assert!(x.abs() <= 15.501 && (0. ..=47.001).contains(&y));
                assert!((0. ..=0.241).contains(&z));
            }
            mesh
        };
        let near = wall(true);
        let middle = wall(false);
        assert_eq!(middle.indices.len(), (17 + 4) * 6);
        assert!(near.indices.len() > middle.indices.len());
        for n in 0..17 {
            let sill = f.pitch * (n as f32 + 12. / 64.);
            for mesh in [&near, &middle] {
                assert!(mesh.vertices.chunks_exact(4).any(|q| {
                    (q[0].position[1] - sill).abs() < 0.001
                        && (q[0].position[2] - 0.08).abs() < 0.001
                        && (q[2].position[1] - sill - f.pitch * 46. / 64.).abs() < 0.001
                }));
            }
        }
    }
}
