//! Sites seen from the train or in a street walk. Keep the site's durable
//! silhouette in the host model. Only the near relief uses distance ranges.
use super::facade::{BrickDetail, PoleCover, brick_detail, pole_cover};
use super::weathered::add_open;
use super::{Batch, Frame, Lod, Mat, UNITS, Vector3, add_detail};
use crate::canvas::{canvas_map, css};
use crate::geom::v2;
use crate::material::{Material, Surfaces};
use std::sync::Arc;

#[cfg(test)]
mod examples;
mod homes;
mod overhead;
mod singil;
pub(crate) mod unplaced;
#[cfg(test)]
pub(crate) use examples::{Example, sample};

/// Same mounts and fan grille for villas and alley walls.
pub(super) fn condenser(f: &Frame<'_>, lod: Lod) {
    homes::condenser(f, lod);
}

// All the fittings reuse the batch's unit mesh and the common surface.
fn drum(f: &Frame<'_>, x: f64, y: f64, z: f64, diameter: f64, h: f64, tint: u32) {
    let a = f.at(x, y, z);
    f.batch
        .solid(&UNITS.tube, Mat::BASE, a.x, a.y, a.z, diameter, h, diameter, tint, f.yaw);
}

fn cable(f: &Frame<'_>, points: &[[f64; 3]], size: f64, tint: u32) {
    let at = |[x, y, z]: [f64; 3]| f.at(x, y, z);
    for pair in points.windows(2) {
        f.batch.rod(Mat::BASE, at(pair[0]), at(pair[1]), size * 0.5, tint, size);
    }
}

fn sleeve(x: f64, z: f64) -> Option<PoleCover> {
    match (x, z) {
        // Singil. O2w-twbAeRQ, 552 and 615 s. At uniform walking speed on
        // route-s 4kj120, these inferred roadside poles are 13 and 15 m
        // from the camera estimates. Neither is a surveyed pole position.
        (-5198.5, 5570.5) | (-5162.6, 5587.7) => Some(PoleCover::Hazard),
        // Solsaem intersection, the start of the 2024 Gangbuk-gu anti-flyer
        // works. The corridor is known, individual installations estimated.
        (3173.5, -6029.7) | (3134.3, -6035.8) => Some(PoleCover::Studded),
        _ => None,
    }
}

/// True when the original half-wrap should be omitted.
pub(crate) fn distribution_wrap(b: &Batch, p: Vector3, yaw: f64, seed: u32) -> bool {
    // A single existing tile owner per surveyed walk. Houses and garden
    // walls have independent ground samples and camera distance centres.
    singil::at_support(b, p);
    let cover = sleeve(p.x, p.z);
    let pots = overhead::pot_site(p.x, p.z);
    if !pots && cover.is_none() {
        return false;
    }
    add_detail(b, p, "Alley pole fittings", |b, lod| {
        if let Some(kind) = cover {
            pole_cover(b, p, yaw, seed, lod, 0.375, kind);
        }
        overhead::fittings(&Frame::new(b, p, yaw), seed, lod, pots);
    });
    cover.is_some()
}

// Metric running bond, four bricks by twelve courses. UVs on Batch::quad
// count metres. A joint is 10 mm, a stretcher 190 x 57 mm. The alternate
// course wraps at both sides with the same colour for the two half bricks.
const REPEAT_W: f64 = 0.800;
const REPEAT_H: f64 = 0.804;
struct FiredClay(Mat);
pub(super) fn masonry(kit: &Surfaces) -> Mat {
    kit.memo
        .peek(|| {
            let mut map = canvas_map(400., 402., |pen, w, h| {
                pen.set_fill_style(css("#fcfaf3"));
                pen.fill_rect(0., 0., w, h);
                let shades = ["#ea9680", "#cf7e6d", "#e18770", "#b66d62", "#e0947a", "#cc856f"];
                for row in 0..12 {
                    for i in -1i32..4 {
                        let x = (i * 100 + (row % 2) * 50) as f64;
                        let y = row as f64 * 33.5;
                        let n = (i.rem_euclid(4) * 13 + row * 7 + row * row * 3) as usize;
                        pen.set_fill_style(css(shades[n % shades.len()]));
                        pen.fill_rect(x + 2.5, y + 2.5, 95., 28.5);
                        pen.set_fill_style(css("#24151247"));
                        pen.fill_rect(x + 2.5, y + 29., 95., 2.);
                        pen.set_fill_style(css("#ffe8cc36"));
                        pen.fill_rect(x + 2.5, y + 2.5, 95., 1.5);
                    }
                }
            })
            .repeating();
            map.repeat = v2(1. / REPEAT_W, 1. / REPEAT_H);
            let map = Some(Arc::new(map));
            FiredClay(kit.set(
                "sangbong-fired-clay",
                Material {
                    map: map.clone(),
                    bump_map: map,
                    bump_scale: 0.004,
                    roughness: 0.82,
                    ..Material::standard()
                },
            ))
        })
        .0
}

/// DRWXtPhUCZU at 324–390 s. White frames stand proud of the darker courses
/// at 336 s. The long block at 390 s has a central glazed stair and paired
/// small windows. Keep the original building footprints and window widths.
pub(crate) struct Villa {
    pub foot: Vector3,
    pub yaw: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub metres: u32,
}

impl Villa {
    pub(crate) fn point(&self, b: &Batch, along: f64, y: f64, depth: f64) -> Vector3 {
        Frame::new(b, self.foot, self.yaw).at(-along, y, -depth)
    }

    pub(crate) fn walls(&self, b: &Batch, reveals: &[[f64; 4]]) {
        let f = Frame::new(b, self.foot, self.yaw);
        let (x, z, h) = (self.width / 2., self.depth, self.height);
        let texture = masonry(&b.kit);
        let tint = match self.metres {
            3230 => 0x878d97,
            3768 => 0xcab8a3,
            _ => 0xae9e92,
        };
        let edge = |a, c, d, e| b.quad(texture, f.at(a, 0., c), f.at(d, 0., e), f.at(d, h, e), f.at(a, h, c), tint, 1.);
        let (right, front, back) = (x + 0.006, 0.006, -z - 0.006);
        edge(-right, front, right, front);
        edge(right, front, right, back);
        edge(-right, back, -right, front);
        edge(right, back, -right, back);
        // Short returns at the top of the parapet. The front faces the
        // track and the right return faces local +X in either train direction.
        let at = f.at(x + 0.006, h - 0.67, 0.006);
        add_open(b, f.at(0., h / 2., 0.), "Sangbong villa details", |b, lod| {
            brick_detail(b, at, self.yaw, self.metres, lod, BrickDetail::Corner);
            for &[u, y, w, h] in reveals {
                self.reveal(b, lod, u, y, w, h);
            }
            homes::details(self, b, lod);
        });
    }

    /// Keep original host glazing visible from a distance. This adds the
    /// paired sliding tracks, sill shadow and narrow centre lights above it.
    fn reveal(&self, b: &Batch, lod: Lod, u: f64, y: f64, w: f64, h: f64) {
        let anchor = Frame::new(b, self.foot, self.yaw).at(-u, y, 0.12);
        let f = Frame::new(b, anchor, self.yaw);
        let trim = if self.metres == 3230 { 0xeee9d8 } else { 0xc7c5b9 };
        f.block(0., -0.5 * h - 0.046, -0.005, w + 0.20, 0.076, 0.206, trim);
        f.block(0., -0.5 * h - 0.091, -0.02, w + 0.19, 0.014, 0.156, 0x493731);
        if lod == Lod::Near {
            for sign in [-1., 1.] {
                f.block(sign * (w / 2. + 0.029), 0., 0., 0.046, h + 0.012, 0.057, trim);
            }
            let panes = if w < 1.2 && self.metres == 3230 { 4 } else { 2 };
            for i in 1..panes {
                let x = (i as f64 / panes as f64 - 0.5) * w;
                f.block(x, 0., 0.036, 0.029, h, 0.026, trim);
            }
            f.block(0., h * 0.5 + 0.018, -0.004, w + 0.13, 0.04, 0.058, trim);
            if matches!(self.metres, 3230 | 3768) {
                // Narrow lower slide and a latch on the overlapping leaf.
                // The hardware is inferred from the paired frames.
                f.block(0., -h * 0.5 + 0.013, 0.025, w, 0.028, 0.054, trim);
                f.block(0.023, 0., 0.052, 0.036, 0.098, 0.018, 0x85877e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;

    #[test]
    fn wrap_matches_a_specific_support_only() {
        assert_eq!(sleeve(-5162.6, 5587.7), Some(PoleCover::Hazard));
        assert_eq!(sleeve(3173.5, -6029.7), Some(PoleCover::Studded));
        assert_eq!(sleeve(-5162.7, 5587.7), None);
        assert_eq!(sleeve(0., 0.), None);
    }

    #[test]
    fn running_bond_uses_metre_uvs() {
        let b = crate::scene::storefronts::testing::batch();
        let kit = b.kit.clone();
        let key = masonry(&kit);
        assert_eq!(key, masonry(&kit));
        let mat = kit.material(key);
        let repeat = mat.map.as_ref().unwrap().repeat;
        assert!((repeat.x * 0.2 - 0.25).abs() < 1e-9);
        assert!((repeat.y * 0.067 - 1. / 12.).abs() < 1e-9);
        Villa {
            foot: v3(0., 0., 0.),
            yaw: 0.41,
            width: 10.,
            depth: 8.,
            height: 8.4,
            metres: 3156,
        }
        .walls(&b, &[[1.2, 1.8, 1.9, 1.25]]);
        let model = b.finish();
        assert!(model.draws.iter().any(|draw| draw.material == key));
        for draw in model.draws {
            assert!(kit.has(draw.material));
        }
    }
}
