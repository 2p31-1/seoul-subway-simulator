//! Distribution poles in metres. +X follows the crossarm and +Z faces
//! the reflector. The caller owns ground, heading, spans and the distance band.
//! A complete pole replaces a support. Do not put one over a powerlines pole.
//! At 12 m nominal height the three wire seats are at x = -1, -0.25, 1
//! and y = 11.904. The lower rail is at y = 6.936.
//!
//! Photo references: Guro Digital Complex #22348 (braces, leads and cradles),
//! Sinchon #53278 (pale tank sides, dark bases and loose loops), Gayang
//! #21471–21472 (lower cable bundles and black cover with yellow band) and
//! Sinbanghwa #23142 (diagonal reflectors). Heights and fittings are estimates.

use super::super::form::{Form, MATTE, METAL, Made, P};
use super::super::street_kr::{self, Street};
use super::super::{Batch, Lod, Vector3, js};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utility {
    /// Complete pole, foot at p.
    Distribution,
    /// Complete pole including a transformer bank and two curved incoming leads.
    TwinTransformers,
    /// Complete pole with the existing telecom hardware and a banded cover.
    Service,
    /// Fittings only. p is on the host pole axis at tank centre height.
    /// Fits a shaft of radius 0.10–0.17 m. On the complete model p is
    /// 8.988 m above the ground. Both the shelf and the return leads
    /// extend below this point. Supply the host
    /// and its overhead connections separately. Do not stack on a fitted pole.
    TransformerPair,
}

impl Utility {
    pub const ALL: [Self; 4] = [
        Self::Distribution,
        Self::TwinTransformers,
        Self::Service,
        Self::TransformerPair,
    ];
}

const HEIGHT: f64 = 12.0;
const PHASE_Y: f64 = 0.992 * HEIGHT;
const ARM_Y: f64 = 0.96 * HEIGHT;
const BANK_Y: f64 = 0.749 * HEIGHT;
const OFFSET: f64 = 0.485;
const TANK_R: f64 = 0.277;
const TANK_HALF: f64 = 0.399;
const STEEL: u32 = 0x838885;
const CABLE: u32 = 0x252629;
const AMBER: u32 = 0xf1b630;
const SIDES: [f64; 2] = [-1., 1.];

struct Assembly {
    body: Made,
    gear: Option<(Arc<Made>, f64)>,
    bounds: [P; 2],
}

fn assembly(kind: Utility, lod: Lod) -> &'static Assembly {
    const N: usize = Utility::ALL.len() * 2;
    static MODELS: [OnceLock<Assembly>; N] = [const { OnceLock::new() }; N];
    let near = lod == Lod::Near;
    MODELS[2 * kind as usize + usize::from(!near)].get_or_init(|| {
        let mut f = Form::default();
        if kind != Utility::TransformerPair {
            pole(&mut f, near, kind == Utility::Service);
        }
        match kind {
            Utility::TwinTransformers => {
                pair(&mut f, near, BANK_Y);
                incoming(&mut f, near);
            }
            Utility::TransformerPair => pair(&mut f, near, 0.),
            Utility::Distribution | Utility::Service => {}
        }
        let body = f.done();
        // Resolve the shared mesh outside street_kr's cache builder. Its
        // splice boxes, riser and coils already share the pole foot origin.
        let [mut lo, mut hi] = body.bounds();
        let gear = (kind == Utility::Service).then(|| {
            let g = street_kr::mesh(Street::PoleGear, lod);
            let [mut a, mut b] = g.bounds();
            // The tilted riser's round end dips a fraction of a mm below
            // the origin. Seat that end on the same plane as the shaft.
            let lift = (-a[1]).max(0.);
            a[1] += lift;
            b[1] += lift;
            for i in 0..3 {
                lo[i] = lo[i].min(a[i]);
                hi[i] = hi[i].max(b[i]);
            }
            (g, lift)
        });
        Assembly {
            body,
            gear,
            bounds: [lo, hi],
        }
    })
}

/// Returns local min and max corners, before rotation or translation.
pub fn draw(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Utility) -> [P; 2] {
    let model = assembly(kind, lod);
    model.body.put(b, p, yaw);
    if let Some((gear, lift)) = &model.gear {
        let mut at = p;
        at.y += *lift;
        gear.put(b, at, yaw);
    }
    model.bounds
}

pub fn bounds(kind: Utility, lod: Lod) -> [P; 2] {
    assembly(kind, lod).bounds
}

pub fn triangles(kind: Utility, lod: Lod) -> usize {
    let model = assembly(kind, lod);
    model.body.triangles() + model.gear.as_ref().map_or(0, |(g, _)| g.triangles())
}

// Same taper as Street::PoleGear, including the space below its straps.
fn radius(y: f64) -> f64 {
    0.17 - y / 150.
}

fn pole(f: &mut Form, near: bool, service: bool) {
    let n = if near { 16 } else { 8 };
    f.turned(
        MATTE,
        0xaba89e,
        [0.; 3],
        &[(radius(0.), 0.), (radius(HEIGHT), HEIGHT)],
        n,
    );
    cover(f, n, service);

    // Use the existing powerlines distribution fractions at a nominal 12 m.
    // The three wire seats are at the same heights in both distance bands.
    f.block(METAL, STEEL, [0., ARM_Y, 0.], [2.30, 0.109, 0.092], 0.);
    f.block(
        METAL,
        STEEL,
        [0., 0.578 * HEIGHT, 0.],
        [0.76, 0.068, 0.068],
        0.,
    );
    for s in SIDES {
        f.pipe(
            METAL,
            STEEL,
            &[[0., 0.885 * HEIGHT, 0.], [s * 0.86, ARM_Y, 0.]],
            [0.031; 2],
            if near { 6 } else { 4 },
        );
    }
    for x in [-1., -0.25, 1.] {
        let at = [x, ARM_Y, 0.];
        let top = PHASE_Y - ARM_Y + 0.015;
        if near {
            let ribs = [
                (0.042, 0.044),
                (0.050, 0.109),
                (0.079, 0.123),
                (0.049, 0.164),
                (0.082, 0.183),
                (0.049, 0.225),
                (0.086, 0.246),
                (0.046, 0.304),
                (0.045, top),
            ];
            f.turned(MATTE, 0x60574d, at, &ribs, 8);
        } else {
            f.turned(
                MATTE,
                0x60574d,
                at,
                &[(0.060, 0.044), (0.082, 0.225), (0.045, top)],
                6,
            );
        }
    }
    if near {
        for fraction in [0.97, 0.78, 0.61, 0.51] {
            let y = fraction * HEIGHT;
            let r = radius(y) + 0.008;
            f.turned(METAL, STEEL, [0., y, 0.], &[(r, -0.033), (r, 0.033)], n);
        }
        // Unlettered tag above the jacket, centred on the outward face.
        f.block(MATTE, 0xdadad4, [0., 2.55, 0.155], [0.17, 0.31, 0.024], 0.);
        f.block(
            MATTE,
            0x386384,
            [0., 2.63, 0.170],
            [0.155, 0.057, 0.010],
            0.,
        );
    }
}

fn cover(f: &mut Form, n: usize, service: bool) {
    let axial = [0.; 3];
    if service {
        f.turned(MATTE, 0x2b2c2b, axial, &[(0.177, 0.012), (0.172, 1.56)], n);
        f.turned(MATTE, AMBER, axial, &[(0.180, 0.87), (0.180, 0.96)], n);
        return;
    }
    f.turned(MATTE, 0x26272a, axial, &[(0.176, 0.92), (0.176, 1.80)], n);
    // Match the sleeve facets so the two half-wraps cannot sink into it.
    // The diagonal slope and 0.46 m band field come from powerlines::stripes.
    let edge = |i: usize, y: f64| {
        let (s, c) = js::sin_cos(js::PI * (2. * i as f64 / n as f64 - 0.5));
        let x = 0.181 * s;
        [x, y + 0.86 * x, 0.181 * c]
    };
    for y in [1.13, 1.437] {
        for i in 0..n / 2 {
            f.quad(
                MATTE,
                AMBER,
                [
                    edge(i, y),
                    edge(i + 1, y),
                    edge(i + 1, y + 0.153),
                    edge(i, y + 0.153),
                ],
            );
        }
    }
}

// Centre height y allows the same bank to be fitted to an existing shaft.
// Keep the 0.554 × 0.798 m shells and 0.970 m pitch of powerlines.
// In #53278 the apparent 42–46 px sides against 26 px across suggest
// about 0.9–1.0 m with fittings. The rims here span 0.896 m.
fn pair(f: &mut Form, near: bool, y: f64) {
    let n = if near { 16 } else { 8 };
    let tube = if near { 6 } else { 4 };
    // Shelf, paired diagonal stays and a front connection box below the cans.
    f.block(METAL, 0x737873, [0., y - 0.48, 0.], [1.38, 0.10, 0.24], 0.);
    f.block(
        MATTE,
        0xaaa99f,
        [0., y - 0.70, 0.18],
        [0.23, 0.28, 0.18],
        0.,
    );
    for s in SIDES {
        f.pipe(
            METAL,
            STEEL,
            &[[0., y - 0.84, 0.], [s * 0.58, y - 0.48, 0.]],
            [0.032; 2],
            tube,
        );
        let x = s * OFFSET;
        let at = [x, y, 0.];
        f.turned(
            MATTE,
            0xd1d1c8,
            at,
            &[(TANK_R, -TANK_HALF), (TANK_R, TANK_HALF)],
            n,
        );
        f.turned(METAL, 0x505557, at, &[(0.284, -0.440), (0.284, -0.395)], n);
        f.turned(METAL, 0x979c9b, at, &[(0.295, 0.395), (0.295, 0.456)], n);
        if near {
            for h in [-0.31, 0.31] {
                f.turned(
                    METAL,
                    0xb2b5b1,
                    at,
                    &[(0.283, h - 0.012), (0.283, h + 0.012)],
                    n,
                );
            }
        }
        for z in [-0.11, 0.11] {
            let cap = [x, y, z];
            if near {
                f.turned(
                    MATTE,
                    0x554d40,
                    cap,
                    &[(0.044, 0.45), (0.058, 0.54), (0.036, 0.57), (0.036, 0.65)],
                    8,
                );
            } else {
                f.turned(MATTE, 0x554d40, cap, &[(0.050, 0.45), (0.036, 0.65)], 5);
            }
        }
        // Loose lead comes out of the forward bushing and returns to the
        // front box. Both ends are buried. The runs between poles are external.
        let start = [x, y + 0.63, 0.11];
        let end = [s * 0.086, y - 0.76, 0.21];
        let outer = [s * 0.95, y - 0.08, 0.245];
        let low = [s * 0.42, y - 1.10, 0.24];
        if near {
            let path = [
                start,
                [s * 0.53, y + 0.748, 0.12],
                [s * 0.715, y + 0.785, 0.145],
                [s * 0.88, y + 0.557, 0.20],
                outer,
                [s * 0.899, y - 0.65, 0.28],
                [s * 0.70, y - 0.988, 0.29],
                low,
                [s * 0.18, y - 1.03, 0.21],
                end,
            ];
            f.pipe(MATTE, CABLE, &path, [0.0145; 2], tube);
        } else {
            let path = [
                start,
                [s * 0.77, y + 0.77, 0.145],
                outer,
                [s * 0.86, y - 0.80, 0.28],
                low,
                end,
            ];
            f.pipe(MATTE, CABLE, &path, [0.0145; 2], tube);
        }
    }
}

fn incoming(f: &mut Form, near: bool) {
    for s in SIDES {
        let top = [s, PHASE_Y, 0.];
        let bend = [s * 0.82, 0.91 * HEIGHT, -0.21];
        let end = [s * OFFSET, BANK_Y + 0.63, -0.11];
        if near {
            f.pipe(
                MATTE,
                CABLE,
                &[
                    top,
                    [s * 0.91, 11.63, -0.128],
                    bend,
                    [s * 0.69, 10.12, -0.19],
                    end,
                ],
                [0.013; 2],
                6,
            );
        } else {
            f.pipe(MATTE, CABLE, &[top, bend, end], [0.013; 2], 4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::*;
    use Utility::*;

    #[test]
    fn the_two_distance_bands_share_origins_and_keep_the_silhouette() {
        for kind in Utility::ALL {
            let [near, mid] = [Lod::Near, Lod::Mid].map(|lod| {
                let m = assembly(kind, lod);
                assert!(std::ptr::eq(m, assembly(kind, lod)));
                assert_eq!(m.gear.is_some(), kind == Service);
                assert!(volume(&m.body) > 0.);
                let [lo, hi] = bounds(kind, lod);
                assert!((0..3).all(|i| lo[i].is_finite() && hi[i].is_finite() && lo[i] < hi[i]));
                if kind == TransformerPair {
                    assert!(lo[1] < -1.09 && lo[1] >= -1.115 && hi[1] > 0.76 && hi[1] < 0.801);
                    assert!(lo[0] < -0.94 && hi[0] > 0.94);
                    assert!(lo[0] >= -0.965 && hi[0] <= 0.965);
                } else {
                    assert!(lo[1].abs() < 1e-6 && (hi[1] - HEIGHT).abs() < 1e-6);
                    assert!((lo[0] + 1.15).abs() < 1e-6 && (hi[0] - 1.15).abs() < 1e-6);
                }
                assert!(lo[2] > -0.50 && hi[2] < 0.50);
                [lo, hi]
            });
            for (a, b) in near.into_iter().flatten().zip(mid.into_iter().flatten()) {
                // The shared telecom mesh omits the projecting splice sleeves at 25 m.
                assert!(
                    (a - b).abs() < if kind == Service { 0.18 } else { 0.04 },
                    "{kind:?}"
                );
            }
        }
    }

    #[test]
    fn the_pair_fits_between_the_messenger_and_the_braces() {
        for lod in [Lod::Near, Lod::Mid] {
            let [lo, hi] = bounds(TransformerPair, lod);
            assert!(BANK_Y + lo[1] > 0.652 * HEIGHT + 0.043 / 2.);
            assert!(BANK_Y + hi[1] < 0.885 * HEIGHT);
            let twin = bounds(TwinTransformers, lod);
            for j in 0..2 {
                assert!((twin[j][2] - [lo, hi][j][2]).abs() < 1e-5);
            }
        }
        let clearance = OFFSET - 0.295 - radius(BANK_Y - TANK_HALF);
        assert!(clearance > 0.07);
    }

    #[test]
    fn count_the_shared_gear_once_and_drop_small_parts_at_distance() {
        // Per-instance budgets include the standalone body's two finishes.
        for (kind, close, distant) in [
            (Distribution, 900, 220),
            (TwinTransformers, 2100, 600),
            (Service, 6200, 1200),
            (TransformerPair, 1120, 360),
        ] {
            let near = triangles(kind, Lod::Near);
            let mid = triangles(kind, Lod::Mid);
            assert!(
                near <= close && mid <= distant && 2 * mid < near,
                "{kind:?}: {near}/{mid}"
            );
        }
        for lod in [Lod::Near, Lod::Mid] {
            let service = assembly(Service, lod);
            let old = street_kr::mesh(Street::PoleGear, lod);
            assert!(Arc::ptr_eq(&service.gear.as_ref().unwrap().0, &old));
            assert_eq!(
                triangles(Service, lod),
                service.body.triangles() + old.triangles()
            );
            let feeds = if lod == Lod::Near { 96 } else { 32 };
            assert_eq!(
                triangles(TwinTransformers, lod),
                triangles(Distribution, lod) + triangles(TransformerPair, lod) + feeds
            );
        }
    }
}
