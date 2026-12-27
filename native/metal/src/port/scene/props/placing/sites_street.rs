//! Things of `street_more_kr` before exits whose photographs show them. The
//! exits may have a row in another table too, `forecourt::square` draws both.
//! The number of the exit is read in the photograph. What stands there and on
//! which side was seen. The metres are estimates against the door.
use super::super::street_more_kr::More;
use super::forecourt::{Look, Square, Thing::Other};
use More::{Dark, Hoop, Letters, Pot, Ringed, Shelter, Tub};

pub(super) static SQUARES: &[Square] = &[
    // Along the kerb, from the steps to the row of cycles (#4719).
    Square {
        station: "용마산",
        exit: "1",
        spots: &[(Other(Ringed), -2.6, 3.2, Look::Out), (Other(Ringed), -3.4, 1.8, Look::Out), (Other(Ringed), -4., 0.4, Look::Out)],
    },
    // The one on the far right (#28607). Two more stand before the wide doors,
    // where the app has its stairs.
    Square { station: "대곡", exit: "5", spots: &[(Other(Hoop), 6.1, 2.3, Look::Out)] },
    // At the kerb on the left, its slots to the pavement (#1155).
    Square { station: "학동", exit: "2", spots: &[(Other(Letters), -2.6, 3.8, Look::Right)] },
    // Beyond the stone post on the right (#1184).
    Square { station: "연신내", exit: "4", spots: &[(Other(Letters), 2.4, -0.4, Look::Out)] },
    // Left of the left pillar (#28408).
    Square { station: "숭실대입구", exit: "3", spots: &[(Other(Pot), -3., -0.7, Look::Out)] },
    // Two posts at the edge of the pavement before the stairs (#20831).
    Square { station: "금정", exit: "7", spots: &[(Other(Dark), 0.3, 5.7, Look::Out), (Other(Dark), 1.5, 5.7, Look::Out)] },
    // Three tubs right of the steps, before the low houses (#19130).
    Square {
        station: "잠원",
        exit: "4",
        spots: &[(Other(Tub), 2.75, -0.5, Look::Out), (Other(Tub), 3.9, -1.4, Look::Out), (Other(Tub), 5., -0.9, Look::Out)],
    },
    // Right of the doors, along the kerb (#42728), between two trees of `town`.
    Square { station: "광명", exit: "4", spots: &[(Other(Shelter), 12.1, 5.1, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::super::street_more_kr::{mesh, plants};
    use super::super::Lod;
    use super::super::forecourt::{grounds, square};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::js;
    use crate::model::Shape;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    /// Level ground, all of it free.
    struct Free;
    impl Surface for Free {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Free {
        fn water(&self, _: f64, _: f64) -> bool {
            false
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            true
        }
    }

    /// All things of a row are drawn, and what another table has before the
    /// same exit is not lost.
    #[test]
    fn rows_come_with_those_of_the_other_tables() {
        assert_eq!(SQUARES.len(), 8);
        for s in SQUARES {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            let b = batch();
            square(&b, &Free, e);
            let draws = b.finish().draws;
            let mut own = 0;
            for spot in s.spots {
                let Other(more) = spot.0 else { panic!("{} {spot:?}", s.station) };
                let made = mesh(more, Lod::Near);
                let drawn: usize = draws
                    .iter()
                    .filter(|d| matches!(&d.shape, Shape::Standard(shape) if made.first(shape)))
                    .map(|d| d.instances.len())
                    .sum();
                let planned = s.spots.iter().filter(|q| q.0 == spot.0).count();
                assert_eq!(drawn, if WITH_STREETS { planned } else { 0 }, "{} {spot:?}", s.station);
                own += drawn;
            }
            assert_eq!(own > 0, WITH_STREETS);
            if ["용마산", "연신내", "숭실대입구"].contains(&s.station) {
                let of_ours = |shape: &_| {
                    s.spots.iter().any(|q| matches!(q.0, Other(m) if mesh(m, Lod::Near).has(shape) || plants(Lod::Near).has(shape)))
                };
                let others = draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if !of_ours(shape)));
                let near = others.filter(|d| d.range.as_ref().is_some_and(|r| r.near == 0.)).count();
                assert_eq!(near > 0, WITH_STREETS, "{} has lost its other row", s.station);
            }
        }
    }

    /// Things of two tables before one exit do not stand in each other.
    #[test]
    fn rows_of_two_tables_stand_apart() {
        let mut seen = 0_usize;
        for s in SQUARES {
            let rows: Vec<_> = grounds().into_iter().filter(|(station, _)| *station == s.station).map(|(_, points)| points).collect();
            for (i, row) in rows.iter().enumerate() {
                for other in &rows[i + 1..] {
                    assert!(!row.is_empty() && !other.is_empty(), "{}", s.station);
                    seen += 1;
                    let gap = row
                        .iter()
                        .flat_map(|p| other.iter().map(move |q| js::hypot(&[p[0] - q[0], p[1] - q[1]])))
                        .fold(f64::INFINITY, js::min);
                    assert!(gap > 0.05, "{} {gap:.2}", s.station);
                }
            }
        }
        assert!(seen > 0, "no two rows at one station");
    }
}
