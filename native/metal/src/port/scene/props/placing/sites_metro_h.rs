//! Exits of lines 3 and 4 that had nothing before them. The number of each was
//! read in the picture or its title, and the road or the house beside it lies on the
//! same side of the door in both. The rules are those of `sites_metro`: what stands
//! there and on which side was seen. Metres and numbers are estimates.
use super::super::fittings_kr::Fitting::Bench;
use super::forecourt::{
    Look, Square,
    Thing::{Fitted, Metro},
};
use super::sites_metro::Extra::{Bed, Cone, Grit, Hedge};
use crate::material::WEB_LOOK;

/// `false` leaves the ground before these exits as it was.
pub(super) const ON: bool = !WEB_LOOK;

pub(super) static METRO_H: &[Square] = &[
    // Low shrubs behind the fence and the sign pillar over the end of the stairs.
    Square { station: "충무로", exit: "4", spots: &[(Metro(Hedge(2)), 0., -9.2, Look::Out)] },
    // Shrubs under the pines on the left, seen below the roof.
    Square { station: "양재", exit: "12", spots: &[(Metro(Hedge(3)), -3., -5., Look::Right)] },
    // Shrubs behind a low kerb of dark stone along the wall on the right.
    Square { station: "일원", exit: "7", spots: &[(Metro(Bed(4)), 2.7, -3.8, Look::Right)] },
    // Two beds under trees, across the pavement on the right. The real ones
    // have kerbs of brick.
    Square { station: "정발산", exit: "2", spots: &[(Metro(Bed(2)), 6., -0.5, Look::Right), (Metro(Bed(2)), 6., -6.5, Look::Right)] },
    // Along the glass on the left, behind the rail.
    Square { station: "별내별가람", exit: "1", spots: &[(Metro(Hedge(4)), -3.1, -4.4, Look::Right)] },
    // Low shrubs along the wall on the right.
    Square { station: "신용산", exit: "2", spots: &[(Metro(Hedge(3)), 2.7, -3.6, Look::Right)] },
    // Over the low wall on the right. The real one is taller.
    Square { station: "이촌", exit: "5", spots: &[(Metro(Hedge(4)), 2.9, -3.6, Look::Right)] },
    // Conifers close together on the right, which are taller, and benches before the
    // shrubs on the left behind the exit, which look at the road.
    Square {
        station: "남태령",
        exit: "2",
        spots: &[
            (Metro(Cone), 2.7, 0., Look::Out),
            (Metro(Cone), 2.7, -1.2, Look::Out),
            (Metro(Cone), 2.7, -2.4, Look::Out),
            (Metro(Cone), 2.7, -3.6, Look::Out),
            (Metro(Cone), 2.7, -4.8, Look::Out),
            (Fitted(Bench), -2.6, -11.1, Look::Left),
            (Fitted(Bench), -2.6, -13.3, Look::Left),
            (Fitted(Bench), -2.6, -15.5, Look::Left),
        ],
    },
    // Before the right pillar.
    Square { station: "과천", exit: "5", spots: &[(Metro(Grit), 2.4, 0.4, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::kept;
    use super::super::sites::WITH_STREETS;
    use super::super::viaduct::tests::courses;
    use super::*;
    use crate::scene::clearance::Clearance;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::storefronts::testing::batch;
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// On the real streets every part has room beside its exit, from both directions of
    /// the lines that call there.
    #[test]
    fn everything_before_these_exits_has_room() {
        if !ON || !WITH_STREETS {
            return;
        }
        let maps = LandData::load().unwrap();
        let mut seen = BTreeSet::new();
        for line in ["K3", "K4"] {
            for c in courses(line) {
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let here = |s: &Square| c.stations.iter().any(|st| *st.stop.name == *s.station);
                for s in METRO_H.iter().filter(|s| here(s)) {
                    let rows = kept(&batch(), &*land, |station| station == s.station);
                    for spot in s.spots {
                        let name = format!("{} {spot:?}", s.exit);
                        let row = rows.iter().find(|r| r.1 == name).unwrap_or_else(|| panic!("{} {name} is in no table", s.station));
                        assert_eq!(row.2[0], row.2[1], "{line} {} {} {name}", c.dir, s.station);
                    }
                    seen.insert((s.station, c.dir > 0_f64));
                }
            }
        }
        assert_eq!(seen.len(), 2 * METRO_H.len());
    }
}
