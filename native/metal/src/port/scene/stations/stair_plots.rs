//! Ground taken up by the covered stairs of Line 1 that are drawn with their
//! station (hwaseo_stairs.rs, nokcheon_south.rs): no tree stands in it and the
//! slope beside the track ends before it.
use crate::js;
use crate::material::WEB_LOOK;

/// The two ends of the outer wall and the depth behind it.
pub(super) struct Plot {
    pub left: [f64; 2],
    pub right: [f64; 2],
    pub deep: f64,
}
/// Room kept free before the mouths.
const MOUTH: f64 = 3.;
const PLOTS: [&Plot; 3] = [&super::hwaseo_stairs::PLOT, &super::nokcheon_south::WEST, &super::nokcheon_south::EAST];

impl Plot {
    /// Distance from the plot with its mouths, 0 inside.
    fn gap(&self, x: f64, z: f64) -> f64 {
        let ([px, pz], [qx, qz]) = (self.left, self.right);
        let n = js::hypot(&[qx - px, qz - pz]);
        let (dx, dz) = ((qx - px) / n, (qz - pz) / n);
        let (u, w) = (x - (px + qx) / 2., z - (pz + qz) / 2.);
        let (along, out) = (u * dx + w * dz, w * dx - u * dz);
        // The wall faces the side with `out` above 0.
        let beside = js::max(0., js::abs(out + self.deep / 2.) - self.deep / 2.);
        js::hypot(&[js::max(0., js::abs(along) - n / 2. - MOUTH), beside])
    }
}
/// Whether something of this radius stands in the stairs or before their mouths.
pub fn at_stairs(x: f64, z: f64, radius: f64) -> bool {
    !WEB_LOOK && PLOTS.iter().any(|p| p.gap(x, z) < radius)
}
/// Whether any of the stairs are within `reach`.
pub fn stairs_near(x: f64, z: f64, reach: f64) -> bool {
    at_stairs(x, z, reach)
}
/// How far a slope may go from its upper edge towards `ahead`, a point 1 m
/// further down. The stairs behind it do not matter.
pub fn slope_room([x, z]: [f64; 2], ahead: [f64; 2]) -> f64 {
    /// Between the slope and the wall.
    const GAP: f64 = 0.1;
    if WEB_LOOK {
        return f64::INFINITY;
    }
    PLOTS.iter().filter(|p| p.gap(ahead[0], ahead[1]) < p.gap(x, z)).map(|p| js::max(0., p.gap(x, z) - GAP)).fold(f64::INFINITY, js::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slopes_end_before_the_stairs_and_only_on_their_side() {
        if WEB_LOOK {
            return;
        }
        for plot in PLOTS {
            let ([px, pz], [qx, qz]) = (plot.left, plot.right);
            let n = js::hypot(&[qx - px, qz - pz]);
            let (dx, dz) = ((qx - px) / n, (qz - pz) / n);
            // `out` metres before the middle of the outer wall.
            let at = |out: f64| [(px + qx) / 2. - dz * out, (pz + qz) / 2. + dx * out];
            let inside = at(-plot.deep / 2.);
            assert!(at_stairs(inside[0], inside[1], 0.1));
            // Two metres behind the inner wall, where the track is.
            let edge = -plot.deep - 2.;
            assert!((slope_room(at(edge), at(edge + 1.)) - 1.9).abs() < 1e-6);
            assert!(slope_room(at(edge), at(edge - 1.)) > 10.);
        }
        assert!(!at_stairs(0., 0., 5.));
    }
}
