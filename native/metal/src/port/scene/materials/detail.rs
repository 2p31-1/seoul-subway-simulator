//! Reference for broad variations of the albedo of fixed, opaque surfaces.
//! The UV maps already carry the fine grain. Do not bake this into a batch:
//! effective quality can change while the same batch remains on screen.
use crate::geom::Vector3;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::{acoustic_wall, platform_finish, street_finish};

/// The renderer resolves Auto. Supply its effective Low flag, not a stored
/// user preference. A zero coefficient leaves the shader path unchanged.
fn amount(key: Mat, low: bool) -> f64 {
    if low || WEB_LOOK {
        return 0.;
    }
    match key {
        street_finish::ASPHALT => 0.035,
        street_finish::SIDEWALK => 0.030,
        _ => platform_finish::wear_amount(key).max(acoustic_wall::wear_amount(key)),
    }
}

/// Light and dark patches have equal weight. The same grid corner must
/// have the same value on either side of a chunk, including west of zero.
#[inline]
fn corner(x: i32, z: i32) -> f64 {
    let mut bits = (x as u32).wrapping_mul(0x9e37_79b1) ^ (z as u32).wrapping_mul(0x85eb_ca77);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x7feb_352d);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x846c_a68b);
    (bits ^ (bits >> 16)) as f64 * (2. / u32::MAX as f64) - 1.
}

#[inline]
fn field(u: f64, v: f64) -> f64 {
    let (x, z) = (u.floor(), v.floor());
    let smooth = |t: f64| t * t * (3. - 2. * t);
    let (a, b) = (smooth(u - x), smooth(v - z));
    let (x, z) = (x as i32, z as i32);
    let row = |j| corner(x, j) * (1. - a) + corner(x.wrapping_add(1), j) * a;
    row(z) * (1. - b) + row(z.wrapping_add(1)) * b
}

/// Multiply the three linear diffuse channels by this factor. Use metres
/// in the fixed map frame, before the camera origin is subtracted. Neither
/// the track distance nor the UV origin is continuous between all sections.
#[inline]
fn gain(p: Vector3, amount: f64) -> f64 {
    if amount <= 0. || !amount.is_finite() || !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
        return 1.;
    }
    // Two oblique grids, roughly 16 m and 7 m across, are wider than the
    // usual station sweep step. Height separates stacked decks and makes
    // the variation run up the wall, without a stripe on the horizon.
    let broad = field(0.057 * p.x + 0.024 * p.z + 3.25, 0.057 * p.z - 0.024 * p.x + 0.11 * p.y - 8.75);
    let fine = field(0.113 * p.x - 0.083 * p.z - 0.19 * p.y + 12.75, 0.113 * p.z + 0.083 * p.x + 5.5);
    1. + amount.min(0.06) * (0.61 * broad + 0.39 * fine)
}

mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::material::mat;

    #[test]
    fn low_bypasses_the_whole_field_and_only_dedicated_keys_are_eligible() {
        let p = v3(5., -7., 17.);
        for key in [
            street_finish::ASPHALT,
            street_finish::SIDEWALK,
            platform_finish::PAVING,
            platform_finish::Wall::Brick.material(),
            mat("acoustic-slots"),
            mat("acoustic-folds"),
            mat("acoustic-ashlar"),
        ] {
            let normal = amount(key, false);
            assert!(normal <= 0.04 && (normal > 0.) != WEB_LOOK, "{key:?}");
            assert_eq!(amount(key, true), 0.);
            assert_eq!(gain(p, amount(key, true)), 1.);
        }
        for key in [
            street_finish::PAINTED,
            street_finish::PANELS,
            street_finish::LED,
            Mat::BASE,
            Mat::PAINT,
            Mat::STEEL,
            Mat::GLASS,
            Mat::SCREEN_GLASS,
            Mat::RIBS,
            Mat::LIGHT,
            Mat::REFLECTION,
            Mat::CEMENT,
            mat("acoustic-dusty"),
        ] {
            assert_eq!(amount(key, false), 0., "{key:?}");
        }
    }

    #[test]
    fn a_patch_crosses_negative_cell_boundaries_smoothly() {
        for edge in [-2701., -1., 0., 1., 10458.] {
            for t in [-17.2, -1., 0.5, 70.] {
                for d in [-1e-6, 1e-6] {
                    assert!((field(edge + d, t) - field(edge, t)).abs() < 1e-10);
                    assert!((field(t, edge + d) - field(t, edge)).abs() < 1e-10);
                }
            }
        }
    }

    #[test]
    fn variation_is_bounded_centred_and_independent_of_tile_repeats() {
        let mut sum = 0.;
        let mut contrast = 0.;
        let mut across = [0.; 3];
        for i in -512..512 {
            let x = 65536. + i as f64 * 3.2;
            let at = |dx, dy| gain(v3(x + dx, 15. + dy, -41724.), 0.04);
            let base = at(0., 0.);
            assert!((0.96..=1.04).contains(&base));
            sum += base - 1.;
            contrast += (base - 1.).abs();
            for (diff, target) in across.iter_mut().zip([at(1.6, 0.), at(64., 0.), at(0., 4.)]) {
                *diff += (base - target).abs();
            }
        }
        assert!(sum.abs() / 1024. < 0.004);
        assert!(contrast / 1024. > 0.004);
        assert!(across.iter().all(|d| *d / 1024. > 0.001));
    }

    #[test]
    fn zero_strength_and_invalid_points_leave_the_colour_alone() {
        let p = v3(12., -6., 14.);
        assert_eq!(gain(p, 0.), 1.);
        assert_eq!(gain(p, -0.2), 1.);
        assert_eq!(gain(p, 1.), gain(p, 0.06));
        assert_eq!(gain(v3(f64::NAN, 0., 0.), 0.04), 1.);
    }
}
