//! Roadside models, with no map or clock. The road supplies a world point,
//! yaw and an explicit detail level. The returned corners are **local** to
//! the documented attachment point, in metres (+X right, +Y up, +Z front).
//! Reserve both corners in the same rotated frame, including any overhang.
//!
//! Call `bounds` to plan clearance, then `draw` once at the selected level.
//! `Lod::at` is suitable for extra detail. Keep the host's distant signal
//! and lights where they must remain visible past 80 m. Do not draw the
//! original shell as well as its replacement.
use super::form::P;
use super::{Batch, Lod, Vector3};

pub mod lighting;
pub mod pavement;
pub(crate) mod posts;
pub mod signal;
pub mod utility;

pub use lighting::Lighting;
pub use pavement::Pavement;
pub use signal::Signal;
pub use utility::Utility;

/// Each family also exposes its own draw, bounds and triangles functions.
/// See signal::arm for a span, lighting::faces for text attachment points,
/// and pavement::draw_cover for a tilted pavement or carriageway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    Signal(Signal),
    Lighting(Lighting),
    Utility(Utility),
    Pavement(Pavement),
}

pub fn bounds(kind: Fixture, lod: Lod) -> [P; 2] {
    match kind {
        Fixture::Signal(k) => signal::bounds(k, lod),
        Fixture::Lighting(k) => lighting::bounds(k, lod),
        Fixture::Utility(k) => utility::bounds(k, lod),
        Fixture::Pavement(k) => pavement::bounds(k, lod),
    }
}

/// Static triangles per instance. Text, wires between sites, the variable
/// arm, moving lights and pools on the ground are separate.
pub fn triangles(kind: Fixture, lod: Lod) -> usize {
    match kind {
        Fixture::Signal(k) => signal::triangles(k, lod),
        Fixture::Lighting(k) => lighting::triangles(k, lod),
        Fixture::Utility(k) => utility::triangles(k, lod),
        Fixture::Pavement(k) => pavement::triangles(k, lod),
    }
}

pub fn draw(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Fixture) -> [P; 2] {
    match kind {
        Fixture::Signal(k) => signal::draw(b, p, yaw, lod, k),
        Fixture::Lighting(k) => lighting::draw(b, p, yaw, lod, k),
        Fixture::Utility(k) => utility::draw(b, p, yaw, lod, k),
        Fixture::Pavement(k) => pavement::draw(b, p, yaw, lod, k),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn the_catalogue_reports_each_draw_in_its_local_frame() {
        let all = Signal::ALL
            .into_iter()
            .map(Fixture::Signal)
            .chain(Lighting::ALL.into_iter().map(Fixture::Lighting))
            .chain(Utility::ALL.into_iter().map(Fixture::Utility))
            .chain(Pavement::ALL.into_iter().map(Fixture::Pavement));
        let b = batch();
        for (i, kind) in all.enumerate() {
            for lod in [Lod::Near, Lod::Mid] {
                let at = crate::geom::v3(12. * i as f64, 0.25, -2.);
                let [lo, hi] = draw(&b, at, 0.63, lod, kind);
                assert_eq!(bounds(kind, lod), [lo, hi], "{kind:?} {lod:?}");
                assert!((0..3).all(|j| lo[j].is_finite() && hi[j].is_finite() && lo[j] < hi[j]));
                assert!(triangles(kind, lod) > 0, "{kind:?} {lod:?}");
            }
        }
        assert!(!b.finish().draws.is_empty());
    }
}
