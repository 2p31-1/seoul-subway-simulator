//! What stands around the ways down to underground stations: cycles against
//! the wall of the exit, beds and hedges, lamps, a grit bin and a stall. Only
//! exits whose number can be read in a photograph, or is given with it, have
//! a row. What stands there and on which side was seen. The metres are
//! estimates against the door, cycles and rails in the picture.
//!
//! The rows follow the rules of `forecourt`, which also draws them, and go
//! with the switch of the street stations (`sites::WITH_STREETS`). The roofs
//! and pillars of the exits themselves are those of `subway_entrances`.
use super::super::form::{Form, GLOSSY, LEAFY, LENS, MATTE, METAL, Made};
use super::super::street_kr::{Street, mesh, mesh_of};
use super::cycles::{Detail, model};
use super::forecourt::{
    FOOT, Look, Square,
    Thing::{Banded, Metro, Rack},
};
use super::left_cycles::{Row, leant, own, shade};
use super::{Batch, Lod, Vector3, askew, chance, share, sway};
use crate::geom::Matrix4;
use crate::js;
use crate::scene::flora::Shrub;
use crate::scene::street_finish::LED;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Extra {
    /// This many cycles side by side on their stands, without a rail. Their
    /// front wheels point to the back of the row.
    Cycles(u32),
    /// Lengths of a clipped hedge that stands on the pavement.
    Hedge(u32),
    /// Lengths of a bed of shrubs between granite kerbs.
    Bed(u32),
    /// Lengths of a tall clipped hedge in a planter of red brick.
    Bank(u32),
    /// A low lamp in this colour with one head to the front.
    Lamp(u32),
    /// The same with a flat head to either side.
    Twin(u32),
    /// A yellow bin for the grit of the winter.
    Grit,
    /// A ball of stone that keeps cars out.
    Ball,
    /// A folding table with crates under a parasol.
    Stall,
    /// A stall on small wheels, closed for the day.
    Cart,
    /// Two round bins for refuse and glass.
    Bins,
    /// A dark post with yellow bands.
    Bollard,
    /// A tall lamp with one broad flat head to the front.
    Leaf,
    /// `Stall` under a parasol of four pale colours.
    Parasol,
    /// A lamp of two square bars.
    Arm,
    /// An old lantern on a brown iron post.
    Lantern,
    /// A clipped conifer.
    Cone,
    /// A dark slab that keeps cars out.
    Wedge,
    /// A blue tub with a domed lid.
    Tub,
    /// A lamp with a globe under a round hood.
    Bell,
    /// `Stall` under a parasol of bright colours.
    Rainbow,
    /// A yellow post, worn dark at both ends.
    Stub,
}
use Extra::*;

const WHITE: u32 = 0xc9cdcc;
const BLACK: u32 = 0x2b2d2f;
const STEEL: u32 = 0x9aa0a3;
/// Lit glass of the lamps.
const GLASS: u32 = 0xf1ecd9;
/// The bulb of a stall, warmer than the lamps of the street (#14612, #47414).
const BULB: u32 = 0xffd9a0;

/// The exits, in the order of the number of photographs that show one.
pub(super) static METRO: &[Square] = &[
    // Along the wall right of the door, and the long bed on the other side of
    // the path (#19512).
    Square {
        station: "종합운동장",
        exit: "2",
        spots: &[(Metro(Cycles(8)), 3.5, -3.4, Look::Right), (Metro(Bed(6)), 8.8, -3., Look::Left)],
    },
    // Left of the front, a cycle behind the bin (#4646).
    Square {
        station: "종합운동장", exit: "8", spots: &[(Metro(Grit), -3.6, -0.5, Look::Out), (Metro(Cycles(1)), -3.3, -2.6, Look::Out)]
    },
    // Left of the door on the day of a match (#26951). The crowd hides the
    // table, which is that of the stalls on the same square (#28220).
    Square { station: "종합운동장", exit: "6", spots: &[(Metro(Stall), -6.5, 2.5, Look::Out)] },
    // Three balls by the drive on the left (#2563, #3720). The lamps at the corners
    // of exits 1 to 3 are in k6_west.rs.
    Square {
        station: "월드컵경기장",
        exit: "1",
        spots: &[
            (Metro(Ball), -4.6, 6.5, Look::Out),
            (Metro(Ball), -3.95, 7., Look::Out),
            (Metro(Ball), -4.75, 7.2, Look::Out),
        ],
    },
    // Shrubs behind a kerb on the right (#2565).
    Square { station: "월드컵경기장", exit: "2", spots: &[(Metro(Bed(4)), 4.8, 4., Look::Left)] },
    // A hedge on the left, past the sign pillar (#2567).
    Square { station: "월드컵경기장", exit: "3", spots: &[(Metro(Hedge(5)), -4.4, 3.9, Look::Right)] },
    // About twenty in one row along the wall and a black lamp before them
    // (#29333).
    Square {
        station: "주엽",
        exit: "6",
        spots: &[(Metro(Cycles(16)), -2.78, -6.9, Look::Left), (Metro(Twin(BLACK)), -4.1, -7.5, Look::Out)],
    },
    // On both sides (#23339). The house on the right leaves no room here.
    Square { station: "주엽", exit: "2", spots: &[(Metro(Cycles(5)), -2.78, -2.95, Look::Left)] },
    // Bed against the wall, lamp on the square beyond (#3753).
    Square {
        station: "홍대입구",
        exit: "6",
        spots: &[(Metro(Bed(3)), -2.5, -3.4, Look::Left), (Metro(Lamp(BLACK)), -5.6, -1.5, Look::Left)],
    },
    // Two hedges along the kerb with a gap between them (#3693).
    Square {
        station: "서대문",
        exit: "4",
        spots: &[(Metro(Hedge(2)), -4.15, 5.7, Look::Right), (Metro(Hedge(2)), -4.48, 9.3, Look::Right)],
    },
    // Two at the kerb (#2194, #1179), turned along it since the pavement is
    // narrower here. The bed runs along the house on the right (#2194).
    Square {
        station: "보라매",
        exit: "8",
        spots: &[
            (Metro(Cycles(1)), -1.2, 4.6, Look::Out),
            (Metro(Cycles(1)), -1.2, 6.8, Look::Out),
            (Metro(Bed(3)), 3.3, -3.9, Look::Left),
        ],
    },
    // One behind the other against the wall on the left (#28486).
    Square {
        station: "봉천",
        exit: "4",
        spots: &[
            (Metro(Cycles(1)), -2.3, -2.2, Look::Out),
            (Metro(Cycles(1)), -2.3, -4.4, Look::Out),
            (Metro(Cycles(1)), -2.3, -6.6, Look::Out),
        ],
    },
    // One alone in the same place (#28513).
    Square { station: "봉천", exit: "5", spots: &[(Metro(Cycles(1)), -2.3, -2.2, Look::Out)] },
    // Against the rail of the road (#24254, #29593).
    Square {
        station: "문래",
        exit: "2",
        spots: &[(Metro(Cycles(1)), 1.6, 4.4, Look::Out), (Metro(Cycles(1)), 1.6, 6.5, Look::Out), (Metro(Cycles(1)), 1.6, 8.6, Look::Out)],
    },
    // Beside the house, seen behind the pillar (#46422).
    Square { station: "정부과천청사", exit: "11", spots: &[(Metro(Lamp(STEEL)), -2.6, -3.5, Look::Out)] },
    // A bed before the door and cycles far on the right (#30198).
    Square { station: "사평", exit: "1", spots: &[(Metro(Bed(2)), -3.9, 6.5, Look::Out), (Metro(Cycles(3)), 7., -3., Look::Out)] },
    // On the right (#23472), here at the kerb, for the strip runs beside the
    // house.
    Square { station: "사평", exit: "2", spots: &[(Metro(Hedge(4)), 3.33, -3.6, Look::Right)] },
    // On the right before the house (#434), whose wall leaves room further out.
    Square { station: "디지털미디어시티", exit: "2", spots: &[(Metro(Bed(2)), 4.6, 6.8, Look::Out)] },
    // One before the door and one on its right (#2382).
    Square { station: "교대", exit: "4", spots: &[(Metro(Bollard), 0.5, 3.4, Look::Out), (Metro(Bollard), 2.1, 3.4, Look::Out)] },
    // Behind the pillar on the left (#3731).
    Square { station: "교대", exit: "12", spots: &[(Metro(Cycles(2)), -2.78, -2.2, Look::Left)] },
    // The lamp behind the hedge on the right (#4637).
    Square { station: "한성백제", exit: "1", spots: &[(Metro(Leaf), 3.4, -2.4, Look::Left), (Metro(Hedge(3)), 5.3, -1., Look::Out)] },
    // Round the pillar on the left (#27230), here beside it.
    Square { station: "한성백제", exit: "2", spots: &[(Metro(Bed(2)), -3.4, 0.6, Look::Left)] },
    // Left of the door, the head over the way in (#27231, #3283).
    Square { station: "한성백제", exit: "3", spots: &[(Metro(Leaf), -3.5, -1.3, Look::Right)] },
    Square { station: "한성백제", exit: "4", spots: &[(Metro(Leaf), -2.1, -1.8, Look::Right)] },
    // Against the rail of the road (#27261).
    Square {
        station: "서울대입구",
        exit: "1",
        spots: &[
            (Metro(Cycles(1)), 3.4, 0.8, Look::Out),
            (Metro(Cycles(1)), 3.4, 2.9, Look::Out),
            (Metro(Cycles(1)), 3.4, 5., Look::Out),
            (Metro(Cycles(1)), 3.4, 7.1, Look::Out),
        ],
    },
    // Left of the exit (#24757), beside the ramp around it.
    Square { station: "서울대입구", exit: "3", spots: &[(Metro(Cart), -4.1, -3.2, Look::Out)] },
    // A long row among the trees on the left (#2543).
    Square { station: "흑석", exit: "1", spots: &[(Metro(Cycles(6)), -7.4, -3., Look::Out)] },
    // The lamp at the kerb, the hedge behind the house (#2544).
    Square {
        station: "흑석", exit: "4", spots: &[(Metro(Lamp(STEEL)), -4.1, 1.6, Look::Right), (Metro(Hedge(3)), 5.1, -1.4, Look::Out)]
    },
    // Two bays along the right side (#442).
    Square { station: "공덕", exit: "3", spots: &[(Banded(2), 3., -4.2, Look::Right)] },
    // Against the rail of the road (#29316), turned along it.
    Square {
        station: "춘의",
        exit: "3",
        spots: &[
            (Metro(Cycles(1)), 4.1, 0.6, Look::Out),
            (Metro(Cycles(1)), 4.1, 2.7, Look::Out),
            (Metro(Cycles(1)), 4.1, 4.8, Look::Out),
            (Metro(Cycles(1)), 4.1, 6.9, Look::Out),
        ],
    },
    // Before the door on the right (#5705).
    Square { station: "춘의", exit: "5", spots: &[(Metro(Bins), 1.6, 5.7, Look::Left)] },
    // From the corner of the house to the right (#29917).
    Square { station: "양재", exit: "5", spots: &[(Metro(Hedge(3)), 5., 0., Look::Out)] },
    // Two on the left (#3733). People stand before the tables.
    Square { station: "불광", exit: "7", spots: &[(Metro(Parasol), -5., 2.4, Look::Out), (Metro(Parasol), -4.2, -4.5, Look::Out)] },
    // The same lamp at the corner and cycles behind it (#488, #3281, #3282).
    Square {
        station: "송파나루",
        exit: "1",
        spots: &[(Metro(Arm), -2.15, -1.4, Look::Right), (Metro(Cycles(3)), -2.78, -2.9, Look::Left)],
    },
    Square {
        station: "송파나루", exit: "2", spots: &[(Metro(Arm), 2.15, -0.5, Look::Left), (Metro(Cycles(2)), 2.78, -1.9, Look::Right)]
    },
    Square {
        station: "송파나루",
        exit: "3",
        // The cycles stand between the lamp and the glass of the lift (#3282).
        spots: &[(Metro(Arm), -2.15, -1.4, Look::Right), (Metro(Cycles(2)), -3.45, -0.9, Look::Left)],
    },
    // Round the pillar on the right (#30392).
    Square { station: "올림픽공원", exit: "1", spots: &[(Metro(Cycles(5)), 4.7, 5.2, Look::Left)] },
    // Behind the wall on the right (#487).
    Square { station: "석촌고분", exit: "2", spots: &[(Metro(Bed(2)), 2.6, -2.2, Look::Right)] },
    // One bed with a conifer at either end, before the lift on the left (#3280).
    // `street_lifts` puts that lift 4.3 m behind the first step.
    Square {
        station: "석촌고분",
        exit: "3",
        spots: &[(Metro(Bed(2)), -4.3, -1.05, Look::Out), (Metro(Cone), -2.32, -1.24, Look::Out), (Metro(Cone), -6.3, -1.1, Look::Out)],
    },
    // Along the right side, the heads over the steps (#136, #24616).
    Square {
        station: "오금",
        exit: "2",
        spots: &[(Metro(Lamp(BLACK)), 2.05, -1., Look::Left), (Metro(Lamp(BLACK)), 2.05, -6.2, Look::Left)],
    },
    // Across the path on the left (#4728).
    Square { station: "오금", exit: "5", spots: &[(Metro(Hedge(4)), -5.4, 0.5, Look::Right)] },
    // Along the right side (#23655) and along the left one (#42773).
    Square { station: "미사", exit: "1", spots: &[(Metro(Cycles(8)), 2.78, -3.5, Look::Right)] },
    Square { station: "미사", exit: "9", spots: &[(Metro(Cycles(4)), -2.78, -2.7, Look::Left)] },
    // At the kerb on the left (#1195).
    Square { station: "삼각지", exit: "3", spots: &[(Metro(Lantern), -3.4, 1.2, Look::Right)] },
    // Behind on the left (#24706).
    Square { station: "삼각지", exit: "7", spots: &[(Rack(1), -2.9, -5.6, Look::Left), (Metro(Lantern), -2.6, -8.8, Look::Left)] },
    // Between the house and the road on the left (#28436).
    Square { station: "선유도", exit: "2", spots: &[(Metro(Hedge(3)), -3.1, -3.3, Look::Left)] },
    // Along the right side (#28420), and one alone in the same place (#28421).
    Square { station: "목동", exit: "3", spots: &[(Rack(2), 3.3, -4.4, Look::Right)] },
    Square { station: "목동", exit: "4", spots: &[(Metro(Cycles(1)), 2.65, -1.6, Look::Out)] },
    // Along the square of the house on the right (#3739).
    Square { station: "선정릉", exit: "2", spots: &[(Metro(Wedge), 5.8, 2.6, Look::Out), (Metro(Wedge), 5.8, -0.6, Look::Out)] },
    // Behind the pillar on the left (#28581) and a row along the wall on the
    // right (#28582).
    Square { station: "삼성", exit: "6", spots: &[(Metro(Cycles(1)), -2.78, -1.7, Look::Left)] },
    Square { station: "삼성", exit: "5", spots: &[(Metro(Cycles(4)), 3.38, -3., Look::Right)] },
    // Shrubs between the wall and the road (#28550).
    Square { station: "논현", exit: "5", spots: &[(Metro(Bed(3)), 3.4, -2.6, Look::Right)] },
    // At the kerb, left of the steps (#29607).
    Square { station: "청담", exit: "12", spots: &[(Metro(Tub), -1., 4.9, Look::Out)] },
    // At the corner on the right (#4691).
    Square { station: "경복궁", exit: "3-1", spots: &[(Metro(Bollard), 2.6, -0.7, Look::Out)] },
    // Along the whole wall on the left (#28498).
    Square { station: "석촌", exit: "1", spots: &[(Metro(Cycles(10)), -2.78, -4.4, Look::Left)] },
    // Hired ones along the wall on the left (#2028, #30294).
    Square { station: "독립문", exit: "3-1", spots: &[(Metro(Cycles(8)), -2.78, -4.2, Look::Left)] },
    // At the far end of the wall on the left (#28543).
    Square { station: "을지로입구", exit: "7", spots: &[(Metro(Cycles(5)), -4.38, -6.2, Look::Left)] },
    // Across the path on the right (#28545), here without its dark wall.
    Square { station: "을지로입구", exit: "8", spots: &[(Metro(Hedge(5)), 5., 0., Look::Left)] },
    // Against the rail of the road (#5709, #5711), turned along it.
    Square { station: "마두", exit: "5", spots: &[(Metro(Cycles(1)), 3.35, 1.2, Look::Out)] },
    Square { station: "마두", exit: "1", spots: &[(Metro(Cycles(1)), 8.6, 1.2, Look::Out), (Metro(Bell), 8.6, -1.2, Look::Left)] },
    // Between the wall and the road (#20767).
    Square { station: "남태령", exit: "4", spots: &[(Metro(Hedge(4)), -2.2, -3.1, Look::Left)] },
    // Against the rail of the road (#20766), turned along it.
    Square { station: "상도", exit: "4", spots: &[(Metro(Cycles(1)), -3.45, 1.4, Look::Out)] },
    // Along the wall behind the pillar (#4507, #2375).
    Square { station: "을지로3가", exit: "12", spots: &[(Metro(Hedge(2)), -2.35, -2.5, Look::Left)] },
    // Many on the left of the way in and a few at the road (#3678, #4526).
    Square {
        station: "잠실새내",
        exit: "1",
        spots: &[(Metro(Cycles(8)), -3.9, 3.8, Look::Left), (Metro(Cycles(2)), 3.8, 4.2, Look::Right)],
    },
    // One behind the pillar, two before the bed across the path (#28462).
    Square {
        station: "잠실새내",
        exit: "2",
        spots: &[
            (Metro(Cycles(1)), -2.78, -1.7, Look::Left),
            (Metro(Bed(4)), 4.5, -2.6, Look::Left),
            (Metro(Cycles(2)), 3.8, 1.7, Look::Out),
        ],
    },
    // Low shrubs along the wall on the right (#4734).
    Square { station: "상일동", exit: "8", spots: &[(Metro(Bed(4)), 2.6, -3.5, Look::Right)] },
    // Beside the wall on the right (#2538).
    Square { station: "신정네거리", exit: "2", spots: &[(Metro(Rainbow), 3.1, -2.4, Look::Out)] },
    // At the corner on the left (#29841) and beyond the far wall (#1180).
    Square { station: "송정", exit: "3", spots: &[(Metro(Cycles(1)), -2.3, -2.2, Look::Out)] },
    Square { station: "송정", exit: "1", spots: &[(Metro(Cycles(3)), -1.7, -11.2, Look::Door)] },
    // At the kerb, left of the steps (#29391).
    Square { station: "사당", exit: "14", spots: &[(Metro(Stub), -1.8, 3.4, Look::Out)] },
    // The lamp and a bush at the kerb, a low row along the wall on the right
    // (#2536).
    Square {
        station: "낙성대",
        exit: "8",
        spots: &[
            (Metro(Bell), -2.35, 7.2, Look::Right),
            (Metro(Hedge(1)), -2.2, 5., Look::Right),
            (Metro(Hedge(3)), 2.2, -3.2, Look::Right),
        ],
    },
    // Against the rail of the road on the left (#4499), turned along it.
    Square { station: "선릉", exit: "4", spots: &[(Metro(Cycles(1)), -5.9, 4., Look::Out)] },
    // Along the wall on the right (#28490).
    Square { station: "신사", exit: "2", spots: &[(Metro(Hedge(4)), 2.2, -3.4, Look::Right)] },
    // A planter against the wall on the right, its hedge above the heads of people (#1166).
    Square { station: "혜화", exit: "2", spots: &[(Metro(Bank(5)), 2.8, -2.9, Look::Right)] },
    // From the pillar to the left (#4709).
    Square { station: "혜화", exit: "3", spots: &[(Metro(Hedge(3)), -4.6, -1.5, Look::Out)] },
    // At the far end of the wall on the left (#30054).
    Square { station: "미아", exit: "3", spots: &[(Metro(Cycles(3)), -2.2, -8.8, Look::Out)] },
    // Hired ones at both ends of an empty rack on the left (#28542).
    Square {
        station: "금호",
        exit: "3",
        spots: &[(Metro(Cycles(1)), -2.78, -1.7, Look::Left), (Metro(Cycles(1)), -2.78, -6.9, Look::Left)],
    },
    // Behind the pillar on the right (#24827).
    Square { station: "경찰병원", exit: "1", spots: &[(Metro(Cycles(1)), 2.3, -2.2, Look::Out)] },
    // Left of the steps, and at the kerb (#3677). The row along the wall has no
    // room here.
    Square {
        station: "대치",
        exit: "5",
        spots: &[(Metro(Tub), -2.4, 1.2, Look::Out), (Metro(Cycles(1)), 1.6, 4.6, Look::Out), (Metro(Cycles(1)), 1.6, 6.7, Look::Out)],
    },
];

impl Extra {
    /// The number of its parts and the metres from one to the next.
    pub(super) fn row(self) -> (u32, f64) {
        match self {
            Cycles(n) => (n, 0.7),
            Hedge(n) | Bed(n) | Bank(n) => (n, 1.5),
            _ => (1, 0.),
        }
    }
    /// One part of it.
    pub(super) fn one(self) -> Self {
        match self {
            Cycles(_) => Cycles(1),
            Hedge(_) => Hedge(1),
            Bed(_) => Bed(1),
            Bank(_) => Bank(1),
            other => other,
        }
    }
    /// Half the width and half the depth on the ground. A lamp takes the
    /// room of its foot, as its head is above the people.
    pub(super) fn half(self) -> [f64; 2] {
        let long = |n: u32, bay: f64| f64::from(n) * bay / 2.;
        let (n, bay) = self.row();
        match self {
            Cycles(_) => [long(n, bay), 0.95],
            Hedge(_) => [long(n, bay), 0.4],
            Bed(_) => [long(n, bay), 0.55],
            Bank(_) => [long(n, bay), 0.72],
            Lamp(_) | Twin(_) | Leaf | Arm => [0.15, 0.15],
            Lantern => [0.22, 0.22],
            Cone => [0.42, 0.42],
            Wedge => [0.17, 0.1],
            Tub => [0.4, 0.3],
            Bell => [0.18, 0.18],
            Stub => [0.12, 0.12],
            Grit => [0.5, 0.35],
            Ball => [0.26, 0.26],
            Stall | Parasol | Rainbow => [1.25, 1.25],
            Cart => [0.75, 0.5],
            Bins => [0.5, 0.25],
            Bollard => [0.11, 0.11],
        }
    }
    /// How many forms it has. Lamps, posts and clipped hedges are alike.
    fn forms(self) -> u32 {
        match self {
            Bed(_) | Cart => 3,
            Parasol | Rainbow => 4,
            _ => 1,
        }
    }
    /// The form of the one at this place.
    fn form(self, seed: u32) -> u32 {
        (share(seed, FORM) * f64::from(self.forms())) as u32
    }
    /// How far it is turned from its row. Beds and hedges look the same from
    /// both sides but for their leaves.
    fn turn(self, seed: u32) -> f64 {
        match self {
            Hedge(_) | Bed(_) | Bank(_) => half_turn(seed),
            Cone => f64::from(seed % 8) * js::PI / 4.,
            Stall | Parasol | Rainbow => sway(seed, 52, 0.06),
            Cart => sway(seed, 52, 0.04),
            _ => 0.,
        }
    }
    /// `form` counts up to `forms`.
    fn mesh(self, lod: Lod, form: u32) -> Arc<Made> {
        match self {
            Cycles(_) => mesh(Street::Cycle, lod),
            Hedge(_) => mesh_of("clipped hedge", lod, |f, near| clipped_run(f, near, 0., 0.36, 0.72)),
            Bed(_) => mesh_of(&format!("kerbed bed {form}"), lod, |f, near| bed(f, near, [0.44, 0.5, 0.57][form as usize])),
            Bank(_) => mesh_of("hedge in brick", lod, bank),
            Lamp(tint) => mesh_of(&format!("exit lamp {tint:x}"), lod, |f, near| lamp(f, near, tint)),
            Twin(tint) => mesh_of(&format!("exit twin lamp {tint:x}"), lod, |f, near| twin(f, near, tint)),
            Grit => mesh_of("grit bin", lod, grit),
            Ball => mesh_of("stone ball", lod, ball),
            Stall => mesh_of("parasol", lod, |f, near| parasol(f, near, &[0x3a5fb4], 0)),
            Parasol => {
                let cloth = [0xdf8f9a, 0x8cc9b4, 0xe6dc8e, 0xe4e6df];
                mesh_of(&format!("pale parasol {form}"), lod, |f, near| parasol(f, near, &cloth, form as usize))
            }
            Cart => mesh_of(&format!("closed cart {form}"), lod, |f, near| cart(f, near, form as usize)),
            Bins => mesh_of("pair of round bins", lod, bins),
            Bollard => mesh(Street::BollardRubber, lod),
            Leaf => mesh_of("exit lamp with a broad head", lod, leaf),
            Arm => mesh_of("exit lamp of square bars", lod, arm),
            Lantern => mesh_of("old lantern", lod, lantern),
            Cone => mesh_of("clipped conifer", lod, cone),
            Wedge => mesh_of("slab against cars", lod, wedge),
            Tub => mesh_of("blue tub", lod, tub),
            Bell => mesh_of("hooded exit lamp", lod, bell),
            Rainbow => {
                let cloth = [0x2f5fc0, 0xc9342f, 0x2f9a4a, 0xb9cf3a];
                mesh_of(&format!("bright parasol {form}"), lod, |f, near| parasol(f, near, &cloth, form as usize))
            }
            Stub => mesh_of("worn yellow post", lod, stub),
        }
    }
    /// How far before its foot a lamp lights the ground.
    pub(super) fn shines(self) -> Option<f64> {
        match self {
            Lamp(_) | Leaf | Arm | Bell => Some(0.4),
            Lantern => Some(0.5),
            Twin(_) => Some(0.),
            // Before the table.
            Stall | Parasol | Rainbow => Some(0.9),
            _ => None,
        }
    }
    /// A hedge or a bed along the slope. `pose` says where it is and takes whether it
    /// looks to the back.
    pub(super) fn lie(self, b: &Batch, pose: impl Fn(bool) -> Matrix4, seed: u32, lod: Lod) {
        let tint = if let Hedge(_) = self { shade(seed) } else { 0xffffff };
        let seat = pose(self.turn(seed) != 0.);
        self.mesh(lod, self.form(seed)).stained(b, &seat, tint);
        self.leafed(b, &seat, seed, lod);
    }
    /// The leaves over a clipped hedge, the shrubs of a bed and a clipped conifer. Their own
    /// meshes stay as the dark inside.
    fn leafed(self, b: &Batch, seat: &Matrix4, seed: u32, lod: Lod) {
        let far = lod != Lod::Near;
        let light = 0.86 + 0.2 * share(seed, 85);
        match self {
            Hedge(_) => {
                for x in [-0.375, 0.375] {
                    Shrub::Boxwood.over(b, seat, [x, 0., 0.], 0., [0.76, 0.76, 0.78], light, far);
                }
            }
            Bed(_) => {
                let high = [0.44, 0.5, 0.57][self.form(seed) as usize];
                for (k, x) in [-0.44, 0.02, 0.46].into_iter().enumerate() {
                    let size = [0.68, high * [0.98, 1.04, 0.94][k], 0.76];
                    Shrub::Azalea.over(b, seat, [x, 0.27, 0.], (seed % 7) as f64 + 2. * k as f64, size, light, far);
                }
            }
            Cone => Shrub::Cypress.over(b, seat, [0., 0.1, 0.], 0., [0.78, 1.62, 0.78], light, far),
            _ => (),
        }
    }
    /// A cart on the slope that `pose` lies on, turned a little as it was left.
    pub(super) fn roll(self, b: &Batch, pose: &Matrix4, seed: u32, lod: Lod) {
        self.mesh(lod, self.form(seed)).set(b, &askew(pose, 0., self.turn(seed)));
    }
    /// Draws one part. The cycles have a function of their own.
    pub(super) fn draw(self, b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
        let made = self.mesh(lod, self.form(seed));
        let yaw = yaw + self.turn(seed);
        match self {
            Lamp(_) | Twin(_) | Leaf | Arm | Lantern | Bell => made.lit(b, p, yaw, GLASS),
            Cone => made.scaled(b, p, yaw, Vector3 { x: 1., y: 1., z: 1. }, shade(seed)),
            _ => made.put(b, p, yaw),
        }
        self.leafed(b, &crate::scene::flora::pose(p, yaw, [1.; 3]), seed, lod);
        // Neither rain nor snow gets under the parasol.
        if let Stall | Parasol | Rainbow = self {
            wares(lod, (share(seed, WARES) * 3.) as u32).sheltered(b, p, yaw, 0xffffff);
            // It burns with the lamps of the street.
            if b.kit.has(LED) {
                mesh_of("stall bulb", lod, bulb).lit(b, p, yaw, BULB);
            }
        }
    }
}
/// Salts for the form of a thing and for the crates of a stall. The stalls
/// and carts that stand in pairs differ with these.
const FORM: u32 = 60;
const WARES: u32 = 63;
/// One in two looks the other way. For what is the same at both ends.
pub(super) fn half_turn(seed: u32) -> f64 {
    if chance(seed, 51, 0.5) { js::PI } else { 0. }
}
/// The table of a stall, one of three.
fn wares(lod: Lod, form: u32) -> Arc<Made> {
    mesh_of(&format!("stall goods {form}"), lod, |f, near| goods(f, near, form as usize))
}
/// One place of a row of `n` cycles. `pose` turns it to the back of the row.
pub(super) fn cycle(b: &Batch, pose: &Matrix4, seed: u32, detail: Detail, n: u32, row: Row) {
    if row.gaps && chance(seed, 30, 0.125) {
        return;
    }
    if let Some(tint) = row.hired {
        model(detail).stained(b, &askew(pose, 0., sway(seed, 49, 0.015)), tint);
        return;
    }
    // Without a rail nobody lines them up. One alone has more room before and
    // behind it, and one in three of those was left the other way round.
    let (on, aside, back) = if n == 1 { (0.1, 0., chance(seed, 53, 0.35)) } else { (0.04, 0.025, false) };
    let mut place = *Matrix4::new().make_translation(sway(seed, 56, aside), 0., 0.);
    place.premultiply(*pose);
    let turn = sway(seed, 49, 0.05) + if back { js::PI } else { 0. };
    model(detail).stained(b, &leant(&askew(&place, sway(seed, 48, on), turn), seed), own(seed, 70));
}

/// Evergreen shrubs: as much blue as red keeps the leaves green in autumn (`shaders/clipped.rs`).
const LEAF: u32 = 0x4b684a;
/// One length of 1.5 m that joins the next, `deep` to each side and `high` over the ground at
/// `y`. Boxwood and yew are clipped to a flat top with worn, round edges; the leaves
/// themselves come from the material. The swells repeat after one length.
fn clipped_run(f: &mut Form, near: bool, y: f64, deep: f64, high: f64) {
    const LONG: f64 = 1.5;
    let foot = if y > 0. { 0. } else { FOOT };
    // Share of the depth and of the height, up one side and down the other.
    let half: &[[f64; 2]] = if near {
        &[[0.86, 0.], [0.93, 0.18], [0.95, 0.42], [0.94, 0.68], [0.87, 0.86], [0.68, 0.955], [0.36, 0.98]]
    } else {
        &[[0.86, 0.], [0.95, 0.42], [0.92, 0.78], [0.62, 0.96]]
    };
    let count = if near { 14 } else { 5 };
    let ring = |i: usize| {
        let part = i as f64 / count as f64;
        let (x, a) = ((part - 0.5) * LONG, part * js::PI * 2.);
        // A shallow fold where one length meets the next.
        let fold = if i == 0 || i == count { 0.94 } else { 1. };
        let point = |[out, up]: [f64; 2], side: f64| {
            let swell = 0.026 * js::sin(2. * a + 7. * up + 1.3 * side) + 0.018 * js::sin(5. * a - 9. * up + side);
            let rise = 0.012 * js::sin(3. * a + 2. * side) + 0.01 * js::sin(7. * a - side);
            let low = if up == 0. { foot } else { 0. };
            [x, y - low + up * high * (fold + rise), side * deep * (out * fold + swell)]
        };
        half.iter().map(|p| point(*p, -1.)).chain(half.iter().rev().map(|p| point(*p, 1.))).collect::<Vec<_>>()
    };
    f.loft(LEAFY, LEAF, &(0..=count).map(ring).collect::<Vec<_>>(), [true; 2]);
}
/// Shrubs that nobody clips: three round heads of leaves over a low body.
fn shrubs(f: &mut Form, near: bool, y: f64, deep: f64, high: f64) {
    clipped_run(f, near, y, deep * 0.92, high * 0.72);
    let sides = if near { 12 } else { 6 };
    for (k, x) in [-0.44, 0.02, 0.46].into_iter().enumerate() {
        let (r, h) = ([0.27, 0.3, 0.25][k], high * [0.95, 1., 0.9][k]);
        let leaf = [0x55734f, 0x476248, 0x5d7a55][k];
        let side = [(0.9, 0.3), (1., 0.55), (0.85, 0.78), (0.5, 0.94), (0., 1.)].map(|(a, b)| (a * r, b * h));
        f.oval(LEAFY, leaf, [x, y, [0.03, -0.03, 0.02][k]], &side, sides, 0.86 * deep / r);
    }
}
/// Kerbs of 0.35 m, est. (#2565, #3753, #19512). Nobody clips the shrubs, which
/// rise `high` over the soil.
fn bed(f: &mut Form, near: bool, high: f64) {
    let edge = if near { 0.012 } else { 0. };
    for s in [-1., 1.] {
        f.block(MATTE, 0xa7a39b, [0., 0.175 - FOOT / 2., s * 0.47], [1.5, 0.35 + FOOT, 0.15], edge);
    }
    f.block(MATTE, 0x4d4034, [0., 0.14 - FOOT / 2., 0.], [1.5, 0.28 + FOOT, 0.8], 0.);
    shrubs(f, near, 0.28, 0.36, high);
}
/// Brick up to 0.55 m under a flat course and a hedge up to 2.3 m, both scaled from the
/// pillar of the exit beside them (#1166).
fn bank(f: &mut Form, near: bool) {
    let brick = 0x8c5140;
    for s in [-1., 1.] {
        f.block(MATTE, brick, [0., 0.24 - FOOT / 2., s * 0.6], [1.5, 0.48 + FOOT, 0.2], 0.);
        f.block(MATTE, 0x9d6552, [0., 0.515, s * 0.59], [1.5, 0.07, 0.25], if near { 0.01 } else { 0. });
        if near {
            for i in 0..5 {
                f.block(MATTE, 0xa89a8c, [0., 0.05 + 0.09 * f64::from(i), s * 0.7005], [1.5, 0.01, 0.003], 0.);
            }
        }
    }
    f.block(MATTE, 0x4d4034, [0., 0.22 - FOOT / 2., 0.], [1.5, 0.44 + FOOT, 1.], 0.);
    clipped_run(f, near, 0.44, 0.56, 1.86);
}
fn post(f: &mut Form, near: bool, tint: u32, top: f64) {
    let side = [(0.075, -FOOT), (0.075, 0.9), (0.048, 0.96), (0.042, top)];
    f.turned(GLOSSY, tint, [0.; 3], &side, if near { 12 } else { 5 });
    if near {
        f.block(GLOSSY, tint, [0., 0.01, 0.], [0.24, 0.02, 0.24], 0.);
    }
}
/// The white one is 3.8 m high with a round head, scaled from the rails
/// beside it (#2565). The black one is 4.1 m high with a flat arm (#3753).
fn lamp(f: &mut Form, near: bool, tint: u32) {
    if tint != WHITE {
        post(f, near, tint, 4.1);
        head(f, tint, 4.06, 0.04, 0.6);
        return;
    }
    post(f, near, tint, 3.7);
    let arm = [[0., 3.66, 0.], [0., 3.8, 0.08], [0., 3.84, 0.24], [0., 3.8, 0.4]];
    f.tube(GLOSSY, tint, &arm, [0.03, 0.026], if near { 8 } else { 4 });
    let sides = if near { 18 } else { 8 };
    f.turned(GLOSSY, tint, [0., 0., 0.42], &[(0.2, 3.7), (0.2, 3.73), (0.13, 3.82), (0.03, 3.85)], sides);
    f.turned(LENS, GLASS, [0., 0., 0.42], &[(0.05, 3.62), (0.14, 3.65), (0.18, 3.7)], sides);
}
/// A flat arm from `from` to `to` with a pale lens below.
fn head(f: &mut Form, tint: u32, y: f64, from: f64, to: f64) {
    let (mid, long) = ((from + to) / 2., js::abs(to - from));
    f.block(GLOSSY, tint, [0., y, mid], [0.18, 0.07, long], 0.);
    f.block(LENS, GLASS, [0., y - 0.04, mid], [0.13, 0.012, long * 0.7], 0.);
}
/// 4.3 m high in white (#3720) and 3.2 m with short arms in black (#29333).
fn twin(f: &mut Form, near: bool, tint: u32) {
    let (top, reach) = if tint == WHITE { (4.3, 0.62) } else { (3.2, 0.24) };
    post(f, near, tint, top);
    for turn in [-1., 1.] {
        f.at([0.; 3], turn * js::PI / 2., |f| head(f, tint, top - 0.03, 0.04, reach));
    }
}
/// 0.95 m wide and 0.85 m high, est. (#4646).
fn grit(f: &mut Form, near: bool) {
    let (yellow, lid) = (0xe0a21c, 0xd2951a);
    let edge = if near { 0.02 } else { 0. };
    f.tapered(GLOSSY, yellow, [0., 0.33 - FOOT / 2., 0.], [0.82, 0.66 + FOOT, 0.54], [0.92, 0.62], edge);
    f.tapered(GLOSSY, lid, [0., 0.755, 0.], [0.98, 0.19, 0.68], [0.9, 0.5], edge);
    f.block(METAL, 0x3a3c3e, [0., 0.65, 0.33], [0.07, 0.14, 0.03], 0.);
}
/// 0.5 m across, est. (#2563).
fn ball(f: &mut Form, near: bool) {
    let (n, sides) = if near { (10, 18) } else { (5, 8) };
    let mut side = vec![(0.14, -FOOT), (0.14, 0.02)];
    side.extend((1..=n).map(|i| {
        let (s, c) = js::sin_cos(js::PI * (0.18 + 0.82 * f64::from(i) / f64::from(n)));
        (js::max(0., 0.25 * s), 0.23 - 0.25 * c)
    }));
    f.turned(MATTE, 0x8f8c86, [0.; 3], &side, sides);
}
/// A parasol 2.3 m across over the table of `goods`, est. (#26951, #28220,
/// #3733, #2538). Its eight panels take the colours in turn from `first`, and
/// nothing is printed on them.
fn parasol(f: &mut Form, near: bool, panels: &[u32], first: usize) {
    let pale = 0xc9d3e6;
    let sides = if near { 16 } else { 8 };
    f.turned(GLOSSY, 0xd9dcdb, [0., 0., -0.1], &[(0.02, 0.04), (0.02, 2.5)], if near { 8 } else { 4 });
    f.turned(MATTE, 0x55585a, [0., 0., -0.1], &[(0.24, -FOOT), (0.24, 0.05), (0.05, 0.12)], sides);
    // The canopy leans forward over the table.
    f.moved(
        |[x, y, z]| [x, y - 0.1 * z, z],
        |f| {
            f.turned(MATTE, pale, [0., 0., -0.1], &[(1.15, 2.06), (1.15, 2.14)], sides);
            let at = |(r, y): (f64, f64), i: usize| {
                let (s, c) = js::sin_cos(i as f64 / sides as f64 * 2. * js::PI);
                [s * r, y, c * r - 0.1]
            };
            for i in 0..sides {
                let tint = panels[(i * 8 / sides + first) % panels.len()];
                for rings in [(1.15, 2.14), (0.7, 2.36), (0.05, 2.52), (0., 2.56)].windows(2) {
                    f.quad(MATTE, tint, [at(rings[0], i), at(rings[0], i + 1), at(rings[1], i + 1), at(rings[1], i)]);
                }
            }
        },
    );
}
/// A bare bulb under the cloth, over the back of the table. Stalls that are
/// open after dark have some (#14612, #14594, #47414). Its place is an estimate.
fn bulb(f: &mut Form, near: bool) {
    let side = [(0., 1.9), (0.032, 1.915), (0.042, 1.95), (0.03, 1.99), (0.014, 2.03)];
    f.turned(LENS, BULB, [0., 0., 0.35], &side, if near { 12 } else { 6 });
}
/// The table before the pole of the parasol, with crates on and under it. `form`
/// deals out their colours.
fn goods(f: &mut Form, near: bool, form: usize) {
    f.block(MATTE, 0x2f57a0, [0., 0.71, 0.54], [1.8, 0.04, 0.72], 0.);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.block(METAL, 0x8b9092, [x * 0.84, 0.345 - FOOT / 2., 0.54 + z * 0.3], [0.03, 0.69 + FOOT, 0.03], 0.);
    }
    // Those on the ground go into it, as it may fall towards one side.
    let crates = [
        (-0.6, 0.86, 0.54, 0.46, 0.26, 0.4, 0),
        (-0.06, 0.84, 0.56, 0.48, 0.22, 0.42, 1),
        (0.56, 0.89, 0.52, 0.5, 0.32, 0.4, 2),
        (-0.4, 0.17 - FOOT / 2., 0.54, 0.6, 0.34 + FOOT, 0.5, 1),
        (0.44, 0.17 - FOOT / 2., 0.54, 0.56, 0.34 + FOOT, 0.46, 0),
    ];
    for (x, y, z, w, h, d, own) in crates {
        let tint = [0xb8392f, 0x2f7a4c, 0xdfe4e6][(own + form) % 3];
        f.block(MATTE, tint, [x, y, z], [w, h, d], if near { 0.012 } else { 0. });
    }
}
/// 1.4 m wide and 1.55 m high, est. (#24757). Three rows of pale sheets on a
/// rusty frame, in an order that `form` turns.
fn cart(f: &mut Form, near: bool, form: usize) {
    let edge = if near { 0.01 } else { 0. };
    f.block(MATTE, 0x3a3836, [0., 0.83, 0.], [1.34, 1.24, 0.84], 0.);
    for (i, (y, h)) in [(0.42, 0.44), (0.83, 0.36), (1.24, 0.44)].into_iter().enumerate() {
        let tint = [0xb9b098, 0xc2c4c0, 0xa9a496][(i + form) % 3];
        f.block(MATTE, tint, [0., y, 0.], [1.4, h, 0.9], edge);
    }
    f.block(MATTE, 0x77736b, [0., 1.5, 0.], [1.5, 0.1, 1.], edge);
    f.block(MATTE, 0x7a3f2e, [0., 0.17, 0.], [1.46, 0.06, 0.96], 0.);
    f.block(METAL, 0x5c6062, [0., 0.98, 0.455], [0.05, 0.1, 0.02], 0.);
    for (x, z) in [(-0.45, -0.36), (-0.45, 0.36), (0.45, -0.36), (0.45, 0.36)] {
        f.rod(MATTE, 0x29292a, [x, 0.08, z - 0.025], [x, 0.08, z + 0.025], 0.08, if near { 16 } else { 6 });
    }
}
/// 1.1 m high with a blank board behind each lid, est. (#5705).
fn bins(f: &mut Form, near: bool) {
    let sides = if near { 20 } else { 8 };
    for (x, tint) in [(-0.25, 0x4a5c9a), (0.25, 0x2f8450)] {
        f.turned(GLOSSY, 0xb9b4a5, [x, 0., 0.], &[(0.19, -FOOT), (0.2, 0.), (0.23, 0.45), (0.21, 0.8)], sides);
        f.turned(GLOSSY, tint, [x, 0., 0.], &[(0.235, 0.8), (0.235, 0.86), (0.1, 0.93), (0., 0.94)], sides);
        f.block(GLOSSY, tint, [x, 0.99, -0.14], [0.34, 0.24, 0.02], 0.);
    }
}
/// 4.2 m high, scaled from the pillar beside it (#3283, #27231).
fn leaf(f: &mut Form, near: bool) {
    post(f, near, 0xb4b9bb, 4.1);
    let sides = if near { 18 } else { 8 };
    // The head rises to its tip.
    f.moved(
        |[x, y, z]| [x, y + 0.25 * z, z],
        |f| {
            f.oval(GLOSSY, 0x3b3f42, [0., 3.98, 0.35], &[(0.13, 0.), (0.13, 0.04), (0.08, 0.07)], sides, 2.4);
            f.oval(LENS, GLASS, [0., 3.968, 0.35], &[(0.1, 0.), (0.1, 0.012)], sides, 2.4);
        },
    );
}
/// 3.6 m high, scaled from the cycles beside it (#3282).
fn arm(f: &mut Form, near: bool) {
    let (grey, edge) = (0xa3a8ab, if near { 0.008 } else { 0. });
    f.block(GLOSSY, grey, [0., 1.8 - FOOT / 2., 0.], [0.14, 3.6 + FOOT, 0.14], edge);
    f.block(GLOSSY, grey, [0., 3.54, 0.36], [0.14, 0.12, 0.6], edge);
    f.block(LENS, GLASS, [0., 3.475, 0.42], [0.1, 0.014, 0.4], 0.);
}
/// 4.3 m high, est. (#1195, #24706).
fn lantern(f: &mut Form, near: bool) {
    let (iron, sides) = (0x6b4b2f, if near { 14 } else { 6 });
    let foot = [(0.2, -FOOT), (0.2, 0.12), (0.14, 0.3), (0.12, 0.9), (0.055, 1.05), (0.045, 3.6)];
    f.turned(GLOSSY, iron, [0.; 3], &foot, sides);
    let neck = [[0., 3.55, 0.], [0., 4.05, 0.05], [0., 4.25, 0.24], [0., 4.18, 0.44], [0., 3.98, 0.5]];
    f.tube(GLOSSY, iron, &neck, [0.04, 0.025], if near { 8 } else { 4 });
    f.turned(LENS, GLASS, [0., 0., 0.5], &[(0.09, 3.5), (0.13, 3.86)], 6);
    f.turned(GLOSSY, iron, [0., 0., 0.5], &[(0.16, 3.86), (0.15, 3.9), (0.04, 4.)], 6);
    f.turned(GLOSSY, iron, [0., 0., 0.5], &[(0.04, 3.44), (0.105, 3.5)], 6);
}
/// 1.7 m high, est. (#3280).
fn cone(f: &mut Form, near: bool) {
    let sides = if near { 14 } else { 7 };
    f.turned(MATTE, 0x5a4433, [0.; 3], &[(0.05, -FOOT), (0.05, 0.14)], 5);
    let side = [(0.22, 0.1), (0.35, 0.28), (0.29, 0.75), (0.15, 1.3), (0., 1.66)];
    f.turned(MATTE, 0x2f4629, [0.; 3], &side, sides);
    for i in 0..if near { 48 } else { 0 } {
        // Tufts along a spiral, as on the shrubs.
        let t = (f64::from(i) + 0.5) / 48.;
        let (s, c) = js::sin_cos(f64::from(i) * 2.4);
        let r = 0.33 * (1. - t);
        let tint = [0x3d5a34, 0x35502e, 0x48683c][i as usize % 3];
        f.turned(MATTE, tint, [s * r, 0.28 + 1.3 * t, c * r], &[(0.055, 0.), (0.035, 0.05), (0., 0.1)], 4);
    }
}
/// 0.95 m high, est. (#3739).
fn wedge(f: &mut Form, near: bool) {
    let edge = if near { 0.012 } else { 0. };
    f.tapered(GLOSSY, 0x2f3a49, [0., 0.475 - FOOT / 2., 0.], [0.32, 0.95 + FOOT, 0.18], [0.24, 0.1], edge);
}
/// 0.76 m wide and 0.8 m high, est. (#29607).
fn tub(f: &mut Form, near: bool) {
    let edge = if near { 0.02 } else { 0. };
    f.tapered(GLOSSY, 0x1f56b0, [0., 0.31 - FOOT / 2., 0.], [0.6, 0.62 + FOOT, 0.42], [0.7, 0.52], edge);
    f.block(GLOSSY, 0x1b4c9e, [0., 0.635, 0.], [0.76, 0.05, 0.57], 0.);
    f.tapered(GLOSSY, 0x2f69c4, [0., 0.73, 0.], [0.72, 0.14, 0.54], [0.5, 0.32], edge);
}
/// 4.1 m high, est. (#2536, #5711).
fn bell(f: &mut Form, near: bool) {
    let (iron, sides) = (0x4a4642, if near { 16 } else { 7 });
    post(f, near, iron, 4.1);
    let arm = [[0., 3.72, 0.02], [0., 3.98, 0.22], [0., 4.02, 0.42]];
    f.tube(GLOSSY, iron, &arm, [0.026, 0.022], if near { 8 } else { 4 });
    f.turned(GLOSSY, iron, [0., 0., 0.42], &[(0.26, 3.84), (0.25, 3.87), (0.12, 3.98), (0.03, 4.05)], sides);
    f.turned(LENS, GLASS, [0., 0., 0.42], &[(0.05, 3.62), (0.14, 3.68), (0.17, 3.78), (0.16, 3.84)], sides);
}
/// 0.9 m high, est. (#29391).
fn stub(f: &mut Form, near: bool) {
    let sides = if near { 14 } else { 6 };
    f.turned(MATTE, 0x34342f, [0.; 3], &[(0.095, -FOOT), (0.095, 0.16)], sides);
    f.turned(MATTE, 0xb9a92e, [0.; 3], &[(0.085, 0.16), (0.085, 0.8)], sides);
    f.turned(MATTE, 0x3b3a30, [0.; 3], &[(0.09, 0.8), (0.09, 0.88), (0., 0.9)], sides);
}

#[cfg(test)]
mod tests {
    use super::super::forecourt::{square, taken};
    use super::*;
    use crate::scene::exit_shape::exit_shape;
    use crate::scene::land::{Land, Surface};
    use crate::scene::stations::exit_form::pole_place;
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

    /// Every exit of the table is a way down, gets its things on free ground
    /// and none of them on a tactile strip.
    #[test]
    fn exits_get_their_things_off_the_strip() {
        let mut wrong = vec![];
        for s in METRO {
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

    /// The sign pillar of an exit stands beside it, where `at_entrance` leaves
    /// room. No thing of the tables stands in one or against it.
    #[test]
    fn things_stand_off_the_pillars_of_the_exits() {
        let mut wrong = std::collections::BTreeSet::new();
        let mut pillars = 0_usize;
        for e in entrances().filter(|e| exit_shape(e).pole.is_some()) {
            let Some([u, v]) = pole_place(e) else { continue };
            pillars += 1;
            let (s, c) = js::sin_cos(e.yaw);
            // Half a pillar is 0.235 m.
            if taken(e.x + c * u + s * v, e.z - s * u + c * v, 0.3_f64) {
                wrong.insert(format!("{} {}", e.station, e.exit));
            }
        }
        assert!(pillars > 1000_usize, "{pillars}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The sign pillars of these exits stand on the right in photographs (#30023,
    /// #18564, #29814). The things there leave them that place.
    #[test]
    fn pillars_on_the_right_have_their_place() {
        for (station, exit) in [("인덕원", "1"), ("인덕원", "8"), ("영등포시장", "4")] {
            let e = entrances().find(|e| e.station == station && e.exit == exit).unwrap();
            let (s, c) = js::sin_cos(e.yaw);
            // As `pole_place` has it. Someone who walks in has the local -u on the right.
            let [u, v] = [-e.width / 2. - 0.55_f64, -e.length / 2. + 0.45_f64];
            assert!(!taken(e.x + c * u + s * v, e.z - s * u + c * v, 0.3_f64), "{station} {exit}");
        }
    }

    /// The table has the finishes that the weather leaves alone, the parasol has not.
    #[test]
    fn the_goods_of_a_stall_stay_dry() {
        for stall in [Stall, Parasol, Rainbow] {
            let b = batch();
            stall.draw(&b, Vector3::default(), 0., 7_u32, Lod::Near);
            let draws = b.finish().draws;
            let goods = wares(Lod::Near, (share(7_u32, WARES) * 3.) as u32);
            let (mut under, mut over) = (0, 0);
            for d in &draws {
                let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                let dry = d.material != MATTE && d.material != GLOSSY && d.material != METAL;
                if goods.has(shape) {
                    // Nothing ends at the level of the ground, which may fall.
                    assert!(shape.vertices.iter().all(|v| js::abs(f64::from(v.position[1])) > 0.1_f64), "{stall:?}");
                    assert_eq!(dry, !crate::material::WEB_LOOK, "{stall:?} {:?}", d.material);
                    under += 1;
                } else {
                    assert!(!dry, "{stall:?} {:?}", d.material);
                    over += 1;
                }
            }
            assert_eq!((under, over), (2, 2), "{stall:?}");
            // All of it stands in the room of the stall, below the cloth.
            let ([low, high], [half, deep]) = (goods.bounds(), stall.half());
            assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep && high[1] < 1.9);
        }
    }

    /// Things that people put out differ from one place to the next, and those
    /// that the city sets out alike do not.
    #[test]
    fn only_what_people_put_out_differs() {
        for thing in [Bed(1), Cart, Parasol, Rainbow] {
            let mut seen = vec![0_i32; thing.forms() as usize];
            (0_u32..300).for_each(|i| seen[thing.form(i * 7919) as usize] += 1);
            assert!(seen.iter().all(|n| *n > 40_i32), "{thing:?} {seen:?}");
        }
        for thing in [Lamp(STEEL), Twin(WHITE), Ball, Bollard, Wedge, Leaf, Stub] {
            assert!((0_u32..300).all(|i| thing.form(i * 7919) == 0_u32 && thing.turn(i * 7919) == 0_f64), "{thing:?}");
        }
        // The two stalls and the two carts that stand side by side.
        for (thing, pair) in [(Rainbow, [12569493_u32, 3251985_u32]), (Cart, [11149036_u32, 12545841_u32])] {
            assert_ne!(thing.form(pair[0]), thing.form(pair[1]), "{thing:?}");
        }
    }

    /// One alone may look the other way, a row does not. None leaves its room
    /// by more than the gap to the next, and all stay on the ground.
    #[test]
    fn cycles_are_left_as_people_leave_them() {
        for (n, reach) in [(1_u32, [0.36_f64, 1.02_f64]), (5_u32, [0.38_f64, 0.95_f64])] {
            let (mut stand, mut back) = (0_i32, 0_i32);
            for i in 0_u32..120 {
                let b = batch();
                cycle(&b, &Matrix4::new(), i * 7919, Detail::Row, n, Row { gaps: n > 1_u32, hired: None });
                let draws = b.finish().draws;
                let Some(first) = draws.first() else { continue };
                stand += 1_i32;
                back += i32::from(first.instances[0].matrix().elements[10] < 0_f64);
                for d in &draws {
                    let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                    for q in d.instances.iter().flat_map(|m| shape.vertices.iter().map(move |v| *v.p().apply_matrix4(m.matrix()))) {
                        assert!(js::abs(q.x) < reach[0] && js::abs(q.z) < reach[1] && q.y > -0.01_f64, "{n} {:.3} {:.3} {:.3}", q.x, q.y, q.z);
                    }
                }
            }
            if n == 1_u32 {
                assert!(stand == 120_i32 && (20_i32..70_i32).contains(&back), "{stand} {back}");
            } else {
                assert!((85_i32..120_i32).contains(&stand) && back == 0_i32, "{stand} {back}");
            }
        }
    }

    #[test]
    fn models_fit_their_room() {
        let things = [
            Cycles(1),
            Hedge(1),
            Bed(1),
            Bank(1),
            Lamp(WHITE),
            Lamp(BLACK),
            Lamp(STEEL),
            Twin(WHITE),
            Twin(BLACK),
            Grit,
            Ball,
            Stall,
            Cart,
            Bins,
            Bollard,
            Leaf,
            Parasol,
            Arm,
            Lantern,
            Cone,
            Wedge,
            Tub,
            Bell,
            Rainbow,
            Stub,
        ];
        for thing in things {
            // Heads of lamps reach out over the people.
            let [half, deep] = if let Lamp(_) | Twin(_) | Leaf | Arm | Lantern | Bell = thing { [0.7; 2] } else { thing.half() };
            for (lod, most, form) in (0..thing.forms()).flat_map(|k| [(Lod::Near, 1500_usize, k), (Lod::Mid, 400_usize, k)]) {
                let made = thing.mesh(lod, form);
                let [low, high] = made.bounds();
                assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep, "{thing:?} {low:?} {high:?}");
                assert!(low[1] >= -FOOT - 1e-6 && low[1] <= 0.03 && high[1] < 4.4, "{thing:?} {low:?} {high:?}");
                // The cost of a cycle is watched where it is drawn.
                assert!(matches!(thing, Cycles(_)) || made.triangles() <= most, "{thing:?} {lod:?} {}", made.triangles());
            }
        }
    }
}
