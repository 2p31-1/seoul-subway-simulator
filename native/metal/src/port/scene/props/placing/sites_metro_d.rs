//! The exits of the lines 2 to 9 that one or two photographs show, after those
//! of `sites_metro_c` and under the same rules. Only what can be told at first
//! sight has a row. What stands there and on which side was seen, the metres
//! are estimates. A cycle that stood across a narrow pavement is turned along it.
use super::forecourt::{Look, Square, Thing::Metro};
use super::sites_metro::Extra::{Bed, Cone, Cycles, Grit, Hedge, Tub};

pub(super) static METRO_D: &[Square] = &[
    // Before the steps on the left, beside the sign (#1140).
    Square { station: "먹골", exit: "6", spots: &[(Metro(Cycles(1)), -1.85, 4.3, Look::Out), (Metro(Cycles(1)), -1.85, 6.4, Look::Out)] },
    // Behind the pillar on the right (#30016).
    Square { station: "범계", exit: "7", spots: &[(Metro(Cycles(2)), 2.78, -2.2, Look::Right)] },
    // Against the rail of the road on the right (#30237).
    Square { station: "등촌", exit: "4", spots: &[(Metro(Cycles(1)), 1.8, 4.3, Look::Out)] },
    // A long row before the glass on the left (#30175).
    Square { station: "둔촌오륜", exit: "1", spots: &[(Metro(Cycles(8)), -3.35, -4.8, Look::Left)] },
    // Behind the sign on the right (#30023).
    Square { station: "인덕원", exit: "1", spots: &[(Metro(Tub), 2.6, -1., Look::Out)] },
    // Along the wall on the right (#1145).
    Square { station: "장지", exit: "2", spots: &[(Metro(Hedge(4)), 2.2, -3.9, Look::Right)] },
    // Against the wall on the right (#3696).
    Square { station: "암사", exit: "4", spots: &[(Metro(Cycles(1)), 2.35, -3.6, Look::Out)] },
    // A conifer at the corner on the right and shrubs behind it (#29300).
    Square {
        station: "암사역사공원", exit: "3", spots: &[(Metro(Cone), 3.3, -1.7, Look::Out), (Metro(Hedge(3)), 3.3, -4.6, Look::Right)]
    },
    // Low shrubs along the wall on the left (#29285).
    Square { station: "다산", exit: "4", spots: &[(Metro(Bed(4)), -3.7, -4., Look::Left)] },
    // Beside the sign on the right (#4383), without the scooter.
    Square { station: "원흥", exit: "1", spots: &[(Metro(Cycles(3)), 4.3, 1.6, Look::Right)] },
    // Against the rail of the steps on the right (#29547).
    Square { station: "구파발", exit: "2", spots: &[(Metro(Cycles(1)), 2.4, -0.6, Look::Out)] },
    // On the left, before the rail of the road (#4591).
    Square { station: "선바위", exit: "1", spots: &[(Metro(Grit), -3.6, -1.6, Look::Out)] },
    // Along the kerb on the right (#4696).
    Square { station: "매봉", exit: "1", spots: &[(Metro(Hedge(5)), 4., -0.6, Look::Right)] },
    // Beside the sign on the right (#1134), without the motorcycle.
    Square { station: "돌곶이", exit: "5", spots: &[(Metro(Cycles(1)), 2.1, 5., Look::Out)] },
    // Two lengths across the path on the right (#4417).
    Square {
        station: "삼산체육관",
        exit: "3",
        spots: &[(Metro(Hedge(2)), 5.4, 2., Look::Right), (Metro(Hedge(2)), 5.4, -3., Look::Right)],
    },
    // Two sides of a bed across the path on the right (#3721).
    Square {
        station: "화랑대", exit: "6", spots: &[(Metro(Hedge(3)), 6.7, -0.4, Look::Out), (Metro(Hedge(3)), 3.8, -2.9, Look::Right)]
    },
    // One bush at the kerb on the right (#30057).
    Square { station: "수유", exit: "3", spots: &[(Metro(Hedge(1)), 1.5, 4.2, Look::Right)] },
    // Behind the pillar on the right, and shrubs further out (#30030).
    Square { station: "대공원", exit: "5", spots: &[(Metro(Grit), 2.6, -1.4, Look::Out), (Metro(Hedge(2)), 4.6, 0., Look::Right)] },
    // Many at the kerb on the left and a few along the wall on the right (#28455).
    Square {
        station: "강동구청",
        exit: "5",
        spots: &[
            (Metro(Cycles(1)), -1.5, 4.3, Look::Out),
            (Metro(Cycles(1)), -1.5, 6.4, Look::Out),
            (Metro(Cycles(3)), 2.78, -2.6, Look::Right),
        ],
    },
    // At the kerb on the right (#1128).
    Square { station: "역촌", exit: "2", spots: &[(Metro(Cycles(1)), 1.9, 4.3, Look::Out), (Metro(Cycles(1)), 1.9, 6.4, Look::Out)] },
    // Against the rail of the road on the right (#2547).
    Square {
        station: "복정",
        exit: "1",
        spots: &[
            (Metro(Cycles(1)), 2.25, 4.3, Look::Out),
            (Metro(Cycles(1)), 2.25, 6.4, Look::Out),
            (Metro(Cycles(1)), 2.25, 8.5, Look::Out),
        ],
    },
    // Beside the sign on the left (#30408), here along the tactile strip and not
    // across it.
    Square { station: "굽은다리", exit: "4", spots: &[(Metro(Cycles(1)), -1.66, 7., Look::Out)] },
    // One of the two at the kerb on the right (#30258).
    Square { station: "공항시장", exit: "1", spots: &[(Metro(Cycles(1)), 1.8, 4.3, Look::Out)] },
    // By the sign on the right (#30276). At the rail there it would lie across the
    // tactile strip.
    Square { station: "대화", exit: "4", spots: &[(Metro(Cycles(1)), 1.6, 4.9, Look::Out)] },
    // At the kerb on the left (#4665).
    Square { station: "염창", exit: "4", spots: &[(Metro(Cycles(1)), -1.65, 4.3, Look::Out)] },
    // Behind the rail on the left, and one against that rail (#30188).
    Square { station: "삼전", exit: "4", spots: &[(Metro(Hedge(2)), -3.4, -2.2, Look::Left), (Metro(Cycles(1)), -4.5, -1.2, Look::Out)] },
    // Low shrubs along the wall on the left (#30019).
    Square { station: "평촌", exit: "2", spots: &[(Metro(Hedge(2)), -2.2, -2.2, Look::Left)] },
    // A row along the wall on the right (#30375).
    Square { station: "마천", exit: "1", spots: &[(Metro(Cycles(6)), 4.2, -3.7, Look::Right)] },
    // Behind the corner on the left (#30232).
    Square { station: "신목동", exit: "1", spots: &[(Metro(Cycles(1)), -2.7, -2., Look::Out)] },
    // Against the rail of the road on the left (#1152).
    Square { station: "태릉입구", exit: "5", spots: &[(Metro(Cycles(1)), -1., 5.6, Look::Out)] },
];

#[cfg(test)]
mod tests {
    use super::super::forecourt::{grounds, square};
    use super::*;
    use crate::js;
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

    /// Every exit is a way down, gets its things on free ground and none of them
    /// on a tactile strip.
    #[test]
    fn exits_seen_once_get_their_things_off_the_strip() {
        let mut wrong = vec![];
        for s in METRO_D {
            let e = entrances().find(|e| e.station == s.station && e.exit == s.exit).unwrap();
            assert!(!e.above, "{} {}", s.station, s.exit);
            for strip in [false, true] {
                let b = batch();
                square(&b, &Street(strip), e);
                if b.finish().draws.is_empty() != strip {
                    wrong.push(format!("{} {}, strip {strip}", s.station, s.exit));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// An exit may have rows in two tables, since all of them are drawn. But no
    /// part of a row stands where one of another row of the station does.
    #[test]
    fn nothing_stands_twice_in_one_place() {
        let corners = grounds().into_iter().enumerate();
        // The middle of every part, which is the eighth of its fifteen points.
        let parts: Vec<(usize, &str, [f64; 2])> =
            corners.flat_map(|(row, (station, at))| at.chunks_exact(15).map(|part| (row, station, part[7])).collect::<Vec<_>>()).collect();
        assert!(parts.len() > 700_usize, "{}", parts.len());
        let mut twice = std::collections::BTreeSet::new();
        for (i, (row, station, a)) in parts.iter().enumerate() {
            for (_, _, b) in parts[..i].iter().filter(|(r, s, _)| r != row && s == station) {
                // Half the way from one cycle of a row to the next.
                if js::hypot(&[a[0] - b[0], a[1] - b[1]]) < 0.35_f64 {
                    twice.insert(format!("{station} {a:.1?}"));
                }
            }
        }
        assert!(twice.is_empty(), "{twice:#?}");
    }

    /// Nor do their outlines meet, whichever tables they are from. The things of
    /// one row are held apart in `forecourt.rs`.
    #[test]
    fn rows_of_all_tables_stand_apart() {
        // A part has columns of three points: middle, half its width, half its depth.
        let mut parts: Vec<(usize, &str, [[f64; 2]; 3])> = vec![];
        for (row, (station, at)) in grounds().into_iter().enumerate() {
            // A taxi stand is one part of its own size.
            let size = if at.len() % 15 == 0 { 15_usize } else { at.len() };
            for part in at.chunks_exact(size) {
                let o = part[size / 2];
                let to = |i: usize| [part[i][0] - o[0], part[i][1] - o[1]];
                parts.push((row, station, [o, to(size - 2), to(size / 2 + 1)]));
            }
        }
        let gap = |[p, a, b]: &[[f64; 2]; 3], [q, u, v]: &[[f64; 2]; 3]| {
            let apart = |n: &[f64; 2]| {
                let along = |w: &[f64; 2]| js::abs(w[0] * n[0] + w[1] * n[1]);
                let reach: f64 = [a, b, u, v].into_iter().map(along).sum();
                (along(&[p[0] - q[0], p[1] - q[1]]) - reach) / js::hypot(n)
            };
            [a, b, u, v].into_iter().map(apart).fold(f64::NEG_INFINITY, js::max)
        };
        let (mut wrong, mut near) = (vec![], 0_usize);
        for (i, (row, station, one)) in parts.iter().enumerate() {
            for (_, _, other) in parts[..i].iter().filter(|(r, s, _)| r != row && s == station) {
                let free = gap(one, other);
                near += usize::from(free < 1_f64);
                if free <= 0_f64 {
                    wrong.push(format!("{station} {:.1?}: {free:.2}", one[0]));
                }
            }
        }
        assert!(near > 50_usize, "{near}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
