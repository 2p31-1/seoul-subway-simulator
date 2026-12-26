//! Fittings of `fittings_kr` before exits whose photographs show them. The rules are
//! those of `sites_metro`: the number of the exit was read in the picture, and the
//! road lies on the same side of the door in both. Metres are estimates. The exits
//! had no row in the other tables, but the door of Jinwi has one in `sites_metro_g`
//! and exit 3 of Namseong one in `sites_metro_b`.
//!
//! No pavilion has a row. Where one was seen, its place before the door is not known,
//! or the exit of the app looks another way than the door.
use super::super::fittings_kr::Fitting::{Bench, Case, Hydrant, Papers};
use super::forecourt::{Look, Square, Thing::Fitted};
use super::sites_l1::Door;

/// `false` takes the fittings of both tables away.
pub(super) const ON: bool = true;
pub(super) static SQUARES: &[Square] = &[
    // A hydrant behind the rail at the right post and a bin at the pillar, with its
    // slot to the walk (#28349).
    Square { station: "아현", exit: "1", spots: &[(Fitted(Hydrant), 2.3, 0.3, Look::Out), (Fitted(Case(1)), 2.5, 3.9, Look::Left)] },
    // Two bins in one before the pillar on the left (#20743).
    Square { station: "돌곶이", exit: "2", spots: &[(Fitted(Case(2)), -1.3, 3.9, Look::Right)] },
    // Left of the steps, at the rail along the road (#1119). The paving beside the
    // steps is narrower here and falls by a step, so the bin stands on past them.
    Square { station: "쌍문", exit: "4", spots: &[(Fitted(Case(1)), -1.45, 3.9, Look::Right)] },
    // Between the steps and the kerb on the right (#20732), past the steps for the
    // same reason.
    Square { station: "방이", exit: "1", spots: &[(Fitted(Hydrant), 1.6, 3.6, Look::Out)] },
    // Right of the steps, at the end of the railing (#1196).
    Square { station: "삼각지", exit: "13", spots: &[(Fitted(Hydrant), 2.5, 2.4, Look::Out)] },
    // Stands of paper boxes, their boxes to the walk. At the pillar on the right
    // (#20754), short of the drop in front.
    Square { station: "애오개", exit: "1", spots: &[(Fitted(Papers(1)), 1.9, 3.9, Look::Left)] },
    // Before the pillar on the right, nearer than the cycle (#1141).
    Square { station: "남성", exit: "3", spots: &[(Fitted(Papers(1)), 1.8, 7.7, Look::Left)] },
    // Along the road on the left (#1139).
    Square { station: "신대방삼거리", exit: "3", spots: &[(Fitted(Papers(1)), -2.2, 7.6, Look::Right)] },
    // Beside the pillar on the left, clear of the strip that crosses here (#1135).
    Square { station: "수락산", exit: "3", spots: &[(Fitted(Papers(1)), -2., 6.5, Look::Right)] },
    // At the kerb on the left, before the lamp. Boxes on both sides (#28347).
    Square { station: "낙성대", exit: "2", spots: &[(Fitted(Papers(2)), -1.5, 3.7, Look::Right)] },
];

pub(super) static DOORS: &[Door] = &[
    // Exit 1. Before the bed of shrubs past the two bowls, looking back at them (#34329).
    Door { station: "진위", at: [7491.72, 50621.31], yaw: -1.6634, spots: &[(Fitted(Bench), 12., 0.8, Look::Left)] },
];

#[cfg(test)]
mod tests {
    use super::super::super::fittings_kr::mesh;
    use super::super::Lod;
    use super::super::forecourt::{Spot, feet, square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::model::{Draw, Shape};
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    /// Level ground, free but for the tactile strip if there is one.
    struct Street(bool);
    impl Surface for Street {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Street {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            true
        }
        fn tactile(&self, _: f64, _: f64, _: f64) -> bool {
            self.0
        }
    }

    /// Each stands once in near and once in mid detail, and none is drawn from further than 80 m.
    fn once(draws: &[Draw], spots: &[Spot], shown: bool, name: &str) {
        for spot in spots {
            let Fitted(fitting) = spot.0 else { panic!("{name} {spot:?}") };
            for lod in [Lod::Near, Lod::Mid] {
                let made = mesh(fitting, lod);
                let own: Vec<_> = draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if made.first(shape))).collect();
                let count: usize = own.iter().map(|d| d.instances.len()).sum();
                assert_eq!(count, usize::from(shown), "{name} {spot:?} {lod:?}");
                assert!(own.iter().all(|d| d.range.is_some_and(|r| r.far <= 80.)), "{name} {spot:?} {lod:?}");
            }
        }
    }

    #[test]
    fn fittings_stand_on_free_ground_and_never_on_a_strip() {
        for strip in [false, true] {
            for s in SQUARES {
                let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
                let b = batch();
                square(&b, &Street(strip), e);
                once(&b.finish().draws, s.spots, WITH_STREETS && !strip, s.station);
            }
            for d in DOORS {
                assert_eq!(feet(&batch(), &Street(strip), d).len(), if strip { 0 } else { d.spots.len() }, "{}", d.station);
                let b = batch();
                for e in entrances().filter(|e| e.station == d.station) {
                    street_doors(&b, &Street(strip), e);
                }
                once(&b.finish().draws, d.spots, WITH_STREETS && !strip, d.station);
            }
        }
    }
}
