//! What stands against the walls of the side platforms below ground:
//! emergency telephones with their red plates, cases with relief goods, a
//! drink machine, a defibrillator, hand lamps, air coolers and extinguishers on
//! the floor. Which things
//! a station has and what they stand beside was seen in the photographs named
//! below. The metres along the platform and the sizes are estimates.
//! This table has Lines 1 to 4 and the first stations of the others. Those that
//! follow of Lines 5 to 8 are in `under_b.rs`, of the other lines in `under_c.rs`.
//! Islands have no wall. Theirs is `under_island.rs`.
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::scene::korean_signs::station_font;
use crate::scene::lane_station::facing;
use crate::scene::stations::fit_out::wire_bin;
use crate::scene::stations::lean_wall::lean_at;
use crate::scene::stations::line2_campus::print;
use crate::scene::stations::metro_kit::{extinguisher as bottle, metro_kit, sos_pillar};
use crate::scene::stations::platform_form::{Form, Leaning, wall_runs};
use crate::scene::stations::platform_lift::platform_lift;
use crate::scene::stations::tower_cooler::tower_cooler;
use crate::scene::stations::transfer_piers::pier_row;
use crate::scene::stations::wall_patterns::stands_out;
use crate::scene::stations::wall_safety::hand_lamps;

pub(super) const RED: u32 = 0xb5202a;
pub(super) const PINK: u32 = 0xd8256a;
pub(super) const BLUE: u32 = 0x2f7fb5;
pub(super) const YELLOW: u32 = 0xe0b81f;
pub(super) const ORANGE: u32 = 0xd9812a;

/// A thing with a model of its own. `draw` takes the batch, the distance, the
/// face of the wall, the side it looks to and the floor.
pub(super) struct Piece {
    /// Begins with "under ". The test finds the things by it.
    pub name: &'static str,
    /// Half of the wall it takes up, with a little room.
    pub half: f64,
    /// From the wall to the middle of it.
    pub out: f64,
    pub draw: fn(&Batch, f64, f64, f64, f64),
}
/// Dark cabinet on castors with a screen and a round sensor on its top.
pub(super) const CABINET: Thing = Thing::Own(&Piece { name: "under cabinet", half: 0.42, out: 0.36, draw: cabinet });

#[derive(Clone, Copy)]
pub(super) enum Thing {
    /// Colours of the plate and of the telephone below it.
    Phone(u32, u32),
    /// The red pillar of the older lines.
    Pillar,
    /// Relief goods behind two sliding panes, and the colour of the frame.
    Case(u32),
    /// Steel doors with small panes, let into the wall.
    Doors,
    Drinks(u32),
    /// Machines and cupboards side by side (`under_row.rs`), from left to right for
    /// somebody before them. The bits above the colours are those of `vendors`.
    Row(&'static [u32]),
    Heart,
    Bottle,
    /// White doors with dark panes, level with the wall under a blue strip.
    Niche,
    /// Red case with three hand lamps.
    Lamps,
    /// White tower that cools or cleans the air.
    Tower,
    Own(&'static Piece),
}
impl Thing {
    pub(super) fn name(self) -> &'static str {
        match self {
            Thing::Phone(..) => "under phone",
            Thing::Pillar => "under pillar",
            Thing::Case(_) | Thing::Doors => "under case",
            Thing::Drinks(_) => "under drinks",
            Thing::Row([_, _]) => "under pair",
            Thing::Row(_) => "under row",
            Thing::Heart => "under heart",
            Thing::Bottle => "under bottle",
            Thing::Niche => "under niche",
            Thing::Lamps => "under lamps",
            Thing::Tower => "under tower",
            Thing::Own(piece) => piece.name,
        }
    }
    /// Half of the wall it takes up, with a little room.
    pub(super) fn half(self) -> f64 {
        match self {
            Thing::Phone(..) => 0.28,
            Thing::Pillar => 0.27,
            Thing::Case(_) => 0.65,
            Thing::Doors => 0.7,
            Thing::Drinks(_) => 0.65,
            Thing::Row(row) => row.len() as f64 * 0.62 + 0.03,
            Thing::Heart => 0.33,
            Thing::Bottle => 0.2,
            Thing::Niche => 0.67,
            Thing::Lamps => 0.3,
            Thing::Tower => 0.33,
            Thing::Own(piece) => piece.half,
        }
    }
    /// Its highest part that is close to the wall, above the floor.
    fn head(self) -> f64 {
        match self {
            Thing::Phone(..) => 2.42,
            Thing::Pillar => 2.19,
            Thing::Bottle => 0.6,
            Thing::Heart => 1.6,
            Thing::Niche => 2.06,
            Thing::Lamps => 1.61,
            _ => 1.9,
        }
    }
    /// From the wall to the middle of it.
    pub(super) fn out(self) -> f64 {
        match self {
            Thing::Phone(..) => 0.1,
            Thing::Pillar => 0.17,
            Thing::Case(_) => 0.24,
            Thing::Doors => 0.04,
            Thing::Drinks(_) | Thing::Row(_) => 0.42,
            Thing::Heart => 0.3,
            Thing::Bottle => 0.17,
            Thing::Niche => 0.04,
            Thing::Lamps => 0.07,
            Thing::Tower => 0.26,
            Thing::Own(piece) => piece.out,
        }
    }
}

/// The platforms of a station with one on either side, by where their trains go.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Way {
    /// No photograph tells which one it is.
    Both,
    /// Towards the last station of the table of the line.
    Up,
    Down,
}
impl Way {
    /// Whether the wall at `x` is behind such a platform. The track of the course
    /// lies at 0 and the other one across the gap.
    pub(crate) fn here(self, b: &Batch, st: &Platform, x: f64) -> bool {
        let own = js::abs(x) < js::abs(x - gap_at(&b.course, st.d));
        self == Way::Both || (self == Way::Up) == (own == (b.course.dir > 0.))
    }
}

/// Instead of the metres in a table, for what stands beside a name board. Which
/// board is drawn by lot from the code of the station, the same from either
/// direction. Metres are for places that a photograph tells, the free spot
/// nearest to them.
pub(super) const ANY: f64 = f64::NAN;
/// For the second of two things: the other side of the same board, if there is
/// room, or else the nearest place beside a board.
pub(super) const NEXT: f64 = f64::INFINITY;
/// On the floor under the middle of a name board. Only for what is lower than
/// the board. The lot is as for `ANY`.
pub(super) const BELOW: f64 = f64::NEG_INFINITY;

/// The things of each platform and about how far from its middle they stand, in
/// the direction of the first course, or one of the words above.
pub(super) fn things(line: &str, stop: &str) -> &'static [(Thing, f64)] {
    use Thing::*;
    match (line, stop) {
        // Between two benches (7143, 7147) and at the end of one (42907).
        ("K5", "558") => &[(Doors, 39.3), (Phone(PINK, ORANGE), 28.)],
        // The cabinet beside a name board, the telephone past it (6676, 6677).
        ("K5", "557") => &[(CABINET, 25.), (Phone(PINK, ORANGE), 29.)],
        // Past a name board and a hydrant (5836), beside a name board (36567). The
        // machine and its cupboards (36568).
        ("K7", "757") => &[(Phone(RED, YELLOW), 30.), (Case(0xe4e6e4), -30.), (Row(under_row::TWO_CUPBOARDS), ANY)],
        // Past a name board (6666), before the lift (6663).
        ("K7", "760") => &[(Phone(RED, YELLOW), -34.), (Case(0xc8743a), 28.)],
        // On the leaning wall, just before the foot of the stairs (6341). Both
        // directions share one model, whose stairs rise from 9.6 m before the
        // middle towards the end of the line.
        ("K7", "761") => &[(Phone(RED, ORANGE), -13.35)],
        // Between hydrants and a bench (6612), beside the hand lamps (6616), and
        // beside a hydrant near a corner (36185).
        ("K8", "804") => &[(Phone(PINK, ORANGE), 35.4), (Drinks(0xe9ebec), -28.), (Heart, -48.)],
        // Beside a name board (5794) and near a hydrant (42366). The machine (36419).
        ("K3", "310") => &[(Phone(RED, YELLOW), 30.), (Bottle, -34.), (Row(under_row::GREY_PAIR), ANY)],
        // Beside a name board (42369).
        ("K3", "311") => &[(Phone(RED, YELLOW), 30.)],
        // Between a name board and a bench (6816). The row (36652), the snacks (2968).
        ("K2", "238") => &[(Pillar, -35.), (Row(under_row::TAN_COFFEE_LAST), ANY), (under_row::SNACKS, ANY), (under_low::GREEN_BASKET, ANY)],
        // Beside a name board and the maps (29688).
        ("K2", "207") => &[(CABINET, ANY)],
        // The lamps right beside a name board (7322, 7324, 7327). The pillar stands
        // past them in 7324. There is no room for both on that side of the board.
        ("K2D", "234-1") => &[(Lamps, 30.7), (Pillar, 25.7)],
        // Between a name board and the blue locker (7315).
        ("K2D", "234-2") => &[(Lamps, 30.7)],
        // At the end of a picture, past a bench (7295). The machine (38675).
        ("K4", "439") => &[(Bottle, 39.6), (Row(under_row::GREY_PAIR), ANY)],
        // At the wall behind the stools (35385).
        ("K1" | "K1S" | "K1D", "128") => &[(Bottle, 30.)],
        // The case of lamps at one end of a name board (34003).
        ("K1" | "K1S" | "K1D", "125") => &[(Lamps, ANY)],
        // The same (34006). The tower stands past it (2096).
        ("K1" | "K1S" | "K1D", "126") => &[(Lamps, ANY), (Tower, NEXT)],
        // Against the wall (24527).
        ("K1" | "K1S" | "K1D", "132") => &[(Tower, ANY)],
        // Lamps and a bottle at the ends of a board (33487, 3515). The steel piers
        // leave no room there, so they stand near the ends of the platform.
        ("K2", "202") => &[(Lamps, 101.5), (Bottle, -101.5)],
        // On both sides of the blue locker, about 25 m before stairs (18503). The
        // machines, those for snacks apart from the others (27431, 37656).
        ("K2", "203") => {
            &[(Pillar, 40.), (Tower, NEXT), (Row(under_row::DARK_CUPBOARD), ANY), (under_row::SNACKS, ANY), (under_low::GREEN_BASKET, ANY)]
        }
        // Beside a name board (7531; 2776, 2821, 33993).
        ("K2", "205" | "208") => &[(Lamps, ANY)],
        // A name board between the two, the end of the platform behind them (31687).
        // The snacks beside a name board (4186), the others left of them (37762).
        ("K2", "227") => &[(Tower, 88.), (Pillar, NEXT), (under_row::SNACKS, ANY), (Row(under_row::TAN_COFFEE_MIDDLE), ANY)],
        // Near a name board (41597, 33570). The four machines (38070) are parted: no
        // bay has room for all.
        ("K2", "236") => &[(Lamps, ANY), (Bottle, NEXT), (Row(under_row::COFFEE_FIRST), ANY), (under_row::SNACKS, ANY)],
        // At the end of the maps, right before stairs (4189). The row (39439).
        ("K2", "240") => &[(Bottle, 23.), (Row(under_row::SNACKS_FIRST), ANY), (under_low::GREEN_BASKET, ANY)],
        // The snacks at the right end of the row (39194) stand apart, as at 236.
        ("K2", "218") => &[(Row(under_row::COFFEE_LAST), ANY), (under_row::SNACKS, ANY)],
        // The basket left of the machine (38854).
        ("K2", "221") => &[(under_row::SNACKS, ANY), (under_low::GREEN_BASKET, NEXT)],
        // The snacks (27391, 38327), the row with a basket (38328). The cooler right of
        // the snacks (38327), on the other side of the board here.
        ("K2", "223") => {
            &[(Row(under_row::COFFEE_FIRST), ANY), (under_row::SNACKS, ANY), (under_low::GREEN_BASKET, ANY), (under_cooler::COOLER, NEXT)]
        }
        // The snacks (744, 771), the row with a basket (38843).
        ("K2", "224") => &[(Row(under_row::COFFEE_LAST), ANY), (under_row::SNACKS, ANY), (under_low::GREEN_BASKET, ANY)],
        // The lamps at one end of a name board (33722). The snacks (27812), the row
        // with a basket and a cooler (38831).
        ("K2", "225") => &[
            (Lamps, ANY),
            (Row(under_row::PALE_COFFEE_LAST), ANY),
            (under_row::SNACKS, ANY),
            (under_low::GREEN_BASKET, ANY),
            (under_cooler::COOLER, NEXT),
        ],
        // The row (31220). That it is on this platform is an estimate from the tiles.
        ("K2", "226") => &[(Row(under_row::COFFEE_LAST), ANY)],
        // Beside a name board (33908).
        ("K2", "242") => &[(Lamps, ANY)],
        // Lamps past a name board (34009), the pillar past the notice beside one (25322).
        ("K1" | "K1S" | "K1D", "127") => &[(Lamps, ANY), (Pillar, NEXT)],
        // At one end of a name board (250).
        ("K2", "204") => &[(Lamps, ANY)],
        // Left of a name board (3648).
        ("K2S", "211-3") => &[(Lamps, ANY)],
        // Past the pier beside a name board (257).
        ("K2D", "234-3") => &[(Lamps, ANY)],
        // On the floor at one end of a name board (33906).
        ("K2D", "234-4") => &[(Bottle, ANY)],
        // At one end of a name board (33633; 24967, 805).
        ("K3", "337" | "348") => &[(Lamps, ANY)],
        // The same (33987). The snacks with a basket (40061).
        ("K3", "344") => &[(Lamps, ANY), (under_row::SNACKS, ANY), (under_low::ORANGE_BASKET, NEXT)],
        // Below one end of a name board (5870), lamps past another (20114). The row,
        // the snacks to the right of it (38590).
        ("K3", "341") => &[(under_low::ORANGE_BASKET, ANY), (Lamps, ANY), (Row(under_row::PALE_COFFEE_MIDDLE), ANY), (under_row::SNACKS, ANY)],
        // The row (36385).
        ("K3", "312") => &[(Row(under_row::CUPBOARD_FIRST), ANY)],
        // The row (39544), the snacks with a cooler (39543).
        ("K3", "336") => &[(Row(under_row::COFFEE_LAST), ANY), (under_row::SNACKS, ANY), (under_cooler::COOLER, NEXT)],
        // The snacks near a name board (26380), the cooler (27579).
        ("K3", "339") => &[(under_row::SNACKS, ANY), (under_cooler::COOLER, NEXT)],
        // Beside a relief case (39532).
        ("K3", "338") => &[(under_row::SNACKS, ANY)],
        // The row and one of the two coolers past it (36580), the snacks (36581).
        ("K3", "347") => &[(Row(under_row::DARK_CUPBOARD), ANY), (under_cooler::COOLER, NEXT), (under_row::SNACKS, ANY)],
        // The row, then a basket and a cooler (38766).
        ("K4", "414") => &[(Row(under_row::TAN_COFFEE_LAST), ANY), (under_low::BLUE_BASKET, ANY), (under_cooler::COOLER, NEXT)],
        // The machine with the screen, right of a name board (33694, 38652).
        ("K4", "442") => &[(Row(under_row::SCREEN), ANY)],
        // Past the relief case beside a name board (28560), beside one (851).
        ("K3", "342" | "343") => &[(under_low::ORANGE_BASKET, ANY)],
        // Below the two ends of a name board (330).
        ("K4", "415") => &[(under_low::BLUE_BASKET, ANY), (Bottle, NEXT)],
        // Left of a name board (33708).
        ("K4", "416") => &[(Lamps, ANY)],
        // Between the maps beside a name board and a bench (28517).
        ("K4", "420") => &[(under_low::BLUE_BASKET, ANY)],
        // Right of a name board (33370).
        ("K4", "405") => &[(Pillar, ANY)],
        // Lamps and a bottle at the ends of a name board (5933), the pillar beside
        // another (2463). Beside the piers no board has both ends free.
        ("K2", "206") => &[(Lamps, ANY), (Bottle, NEXT), (Pillar, ANY)],
        // A machine, the relief case and a bottle in a row (780; 40149). The row
        // is parted: the short platform has no such gap.
        // 두 방향이 한 모형을 보면서 이름판이 한쪽 끝에만 남아 자판기에 이름판 옆자리가 없다.
        // 그래서 전에 서던 자리를 거리로 적는다. 추정.
        ("K2S", "211-4") => &[(Case(BLUE), ANY), (Bottle, NEXT), (Drinks(0xe9ebec), -40.45)],
        // Below one end of a name board (5519; 3572; 2625).
        ("K3", "322") | ("K4", "418" | "432") => &[(Lamps, ANY)],
        // Lamps beside a name board, the bottle at the end of a bench (20108).
        ("K3", "325") => &[(Lamps, ANY), (Bottle, 36.)],
        // A bottle below one end of a name board (5889).
        ("K3", "349") => &[(Bottle, ANY)],
        // Between a bench and a map (24606, 24614).
        ("K3", "350") => &[(Pillar, ANY)],
        // Against the renewed walls (38775; 38701).
        ("K4", "413") => &[(Row(under_row::COFFEE_LAST), ANY)],
        ("K4", "435") => &[(Drinks(0x8f949a), ANY)],
        // In a row of machines (39916), for which the wall has no room.
        ("K4", "427") => &[(under_low::BLUE_BASKET, ANY)],
        // Between a name board and a hydrant (46543). The machine (36358).
        ("K3", "315") => &[(Phone(RED, YELLOW), ANY), (Row(under_row::CREAM_CUPBOARD), ANY)],
        // Between a name board and a bench (7336). The lamps hang below a notice
        // near stairs (47196). The machine (38682).
        ("K4", "438") => &[(Bottle, ANY), (Lamps, -23.), (Row(under_row::GREY_PAIR), ANY)],
        // The steel case right under a name board (6981), the basket by the wall (6995).
        ("K4", "406") => &[(under_low::GEAR, BELOW), (under_low::BASKET, ANY)],
        _ => match under_b::things(line, stop) {
            [] => under_c::things(line, stop),
            list => list,
        },
    }
}

/// Bays of the walls in station.rs.
pub(super) const BAY: f64 = 4.7;
/// The stairs take up from 11 m before the middle to 0.9 m past it. Lines 1, 2
/// and 4 draw them the other way round for the trains back, so both sides are
/// left free. After them the foot of the stairs and two metres.
const STAIRS: f64 = 11. + 11.07;
/// The telephone of Seongnam hangs beside the stairs. It stands in nobody's way.
fn nearest(line: &str, stop: &str) -> f64 {
    if (line, stop) == ("K7", "761") { 11. + 1.8 } else { STAIRS + crate::scene::station::stair_shift(line, stop) }
}

/// No photograph of the renewed walls at Onam (6980, 6995), Ssangmun (2886,
/// 38775) and Seonbawi (33701, 38701) shows a poster. At the others the photographs of
/// the walls show no rows of posters either, only name boards, maps, seats and now and
/// then a single board of notices, and machines stand there:
/// 203 (18503, 28544), 218 (28207), 221 (25775, 25877, 28338), 223 (26280, 29914),
/// 224 (744, 3150, 28762), 225 (28464, 28961, 30085), 226 (772, 5605, 28960),
/// 227 (24596, 26702), 236 (263, 23755, 27375), 238 (2794, 3154, 6816), 240 (2971, 4187),
/// 310 (5794, 28695), 312 (5712, 33227), 315 (18752, 26449), 336 (19167, 28514),
/// 338 (20113, 33884), 341 (5870, 20114), 344 (804, 26766), 347 (25361, 28356),
/// 339 (27576, 27579, 28643), 346 (4194, 41354, 46537), 414 (24612), 436 (5743, 46850),
/// 438 (20133), 439 (7291, 33697) and 442 (26112, 33694). A single lit frame or a screen
/// hangs at 203 (18503), 221 (769) and 225 (18749).
///
/// Of Lines 5 to 8 long views along the walls: 513 (906), 514 (4546, 27786), 515 (907),
/// 516 (810), 519 (811), 520 (3346, 52950), 521 (20135), 522 (856), 524 (4208, 5420),
/// 526 (5403, 26801), 530 (816), 540 (915, 28008), 542 (908, 5678), 545 (820), 552 (823),
/// P549 (844), P550 (52972), P553 (846), P554 (52973), P555 (52974), 611 (506, 24741),
/// 612 (27327), 613 (24999), 614 (28537), 615 (299), 617 (909), 618 (24912), 620 (826),
/// 621 (26810), 632 (866, 28562), 633 (4211), 639 (52955), 640 (18787), 643 (5857),
/// 646 (830, 7557), 716 (911), 720 (28644), 721 (833), 723 (24776), 727 (25901),
/// 735 (836), 738 (52963), 747 (840), 749 (841), 754 (5742), 757 (5836), 810 (28454),
/// 816 (25583), 822 (24694), 825 (843) and 826 (26826).
pub(crate) fn no_posters(line: &str, stop: &str) -> bool {
    let plain = match line {
        "K2" => matches!(stop, "203" | "218" | "221" | "223" | "224" | "225" | "226" | "227" | "236" | "238" | "240"),
        "K3" => matches!(stop, "310" | "312" | "315" | "336" | "338" | "339" | "341" | "344" | "346" | "347"),
        "K4" => matches!(stop, "406" | "413" | "414" | "435" | "436" | "438" | "439" | "442"),
        "K5" | "K5M" => {
            matches!(stop, "513" | "514" | "515" | "516" | "519" | "520" | "521" | "522" | "524" | "526" | "530" | "540" | "542" | "545" | "552")
                || matches!(stop, "P549" | "P550" | "P553" | "P554" | "P555")
        }
        "K6" => {
            matches!(stop, "611" | "612" | "613" | "614" | "615" | "617" | "618" | "620" | "621" | "632" | "633" | "639" | "640" | "643" | "646")
        }
        "K7" => matches!(stop, "716" | "720" | "721" | "723" | "727" | "735" | "738" | "747" | "749" | "754" | "757"),
        "K8" => matches!(stop, "810" | "816" | "822" | "825" | "826"),
        _ => false,
    };
    plain && !bare() && !WEB_LOOK
}

/// Both side walls of a platform as station.rs draws them.
pub(crate) struct Sides<'a> {
    pub form: Option<&'a Form>,
    pub walls: [f64; 2],
    pub ends: [f64; 2],
    pub floor: f64,
    /// Width of the name boards.
    pub board: f64,
    /// Metres from the middle to the lockers.
    pub lockers: [f64; 2],
    /// The wall of a bored hall that leans in.
    pub lean: Option<Leaning>,
}

/// What hangs or stands against the walls already, in metres from the middle.
/// The boards are counted from one end, so trains of the two directions find
/// them in other bays. The places of both are left free.
pub(super) fn taken(line: &str, stop: &str, half: f64, sides: &Sides) -> Vec<[f64; 2]> {
    let late = matches!(line, "K5" | "K5M" | "K6" | "K7" | "K8");
    // No posters or charts, by the rule of station.rs.
    let plain = stop.parse::<u32>().is_ok_and(|n| line == "K8" && n < 810 || line == "K5" && n > 553);
    let end = js::floor((half - 3.) / BAY) as i32;
    let bays = (-end..=end).filter_map(|n| {
        let index = n + end;
        let room = if n == 0 || index % 3 == 1 {
            // Every other board of Lines 5 to 8 has lamps and a hydrant beside it.
            // Below some boards of the older lines hangs a notice of 3.03 m (`wall_kit`).
            let notice = metro_kit(line, stop) && n % 2 == 0 && n % 4 != 0;
            let wide = if notice { js::max(sides.board, 3.03) } else { sides.board };
            if late && index / 3 % 2 == 0 { 3.65 } else { wide / 2. + 0.05 }
        } else if plain {
            return None;
        } else if index % 10 == 2 {
            if late { 1.55 } else { 2.35 }
        } else if index % 5 == 2 || late && index % 6 != 0 || no_posters(line, stop) {
            return None;
        } else {
            1.7
        };
        Some((f64::from(n) * BAY, room))
    });
    let benches = BENCHES.map(|o| (o, bench(line)));
    let lockers = sides.lockers.map(|o| (o, 0.75)).into_iter().filter(|_| !late);
    let lift = platform_lift(line, stop).map(|lift| (lift.at, lift.width / 2. + 0.7));
    let joints = joints(half);
    let joint = |near: f64| joints.iter().copied().min_by(|p, q| js::abs(p - near).total_cmp(&js::abs(q - near)));
    // Machines that stand in some joints between two posters, and steel piers in
    // all of them at Euljiro 1-ga.
    let more: Vec<(f64, f64)> = match (line, stop) {
        ("K1" | "K1S" | "K1D", "126" | "128") => [-60., -47., 47., 60.].into_iter().filter_map(joint).map(|o| (o, 0.8)).collect(),
        // They stand beside the name boards too, everywhere but beside a map.
        ("K2", "202") => (-end..end)
            .filter(|n| [n + end, n + end + 1].iter().all(|i| i % 5 != 2 || i % 3 == 1))
            .map(|n| ((f64::from(n) + 0.5) * BAY, 0.3))
            .collect(),
        // Broad piers at Sindang (248, 25344).
        ("K2", "206") => joints.iter().map(|&o| (o, 0.65)).collect(),
        // The dark wall with screens at Bangbae fills an open bay.
        ("K2", "225") => (-end..=end).filter(|n| (n + end) % 10 == 7).map(|n| (f64::from(n) * BAY, 1.85)).collect(),
        // 하남검단산의 푸른 입체 벽 장식(k5_walls.rs의 `relief`, 7144~7146). 37.6 m와 51.7 m의
        // 이름판 사이 한가운데에 7.5 m로 걸린다. 자리는 추정.
        ("K5", "558") => vec![(9.5 * BAY, 3.75)],
        // Hydrants, pillars and the case of metro_kit.rs stand in joints.
        _ if metro_kit(line, stop) => {
            [(2., 0.75), (-7., 0.75), (9., 0.75), (5., 0.27), (-4., 0.27), (-6., 0.56)].map(|(n, room)| ((n + 0.5) * BAY, room)).to_vec()
        }
        _ => vec![],
    };
    let own = under_b::fixed(line, stop, half, sides.lockers);
    let piers = pier_row((line, stop)).map_or(vec![], |row| row.middles(half)).into_iter().map(|o| (o, 0.8));
    let all = bays.chain(benches).chain(lockers).chain(lift).chain(more).chain(own).chain(piers);
    all.flat_map(|(o, room)| [[o - room, o + room], [-o - room, room - o]]).collect()
}
/// Middles of the benches on either side, and half the length of one.
const BENCHES: [f64; 2] = [18.8, 37.6];
fn bench(line: &str) -> f64 {
    if line.starts_with("K1") { 2.3 } else { 1.1 }
}
/// Joints between two bays of posters, as `locker_bay` in station.rs finds them.
fn joints(half: f64) -> Vec<f64> {
    let end = js::floor((half - 3.) / BAY) as i32;
    let poster = |n: i32| n != 0 && (n + end) % 3 != 1 && (n + end) % 5 != 2;
    (-end..end).filter(|&n| poster(n) && poster(n + 1)).map(|n| (f64::from(n) + 0.5) * BAY).collect()
}
/// Whether something `room` wide to each side can stand at `u`, at least `least`
/// from the middle.
fn free(taken: &[[f64; 2]], half: f64, least: f64, u: f64, room: f64) -> bool {
    let far = js::abs(u);
    far - room >= least && far + room <= half - 3. && taken.iter().all(|[from, to]| u + room <= *from || u - room >= *to)
}
/// The free place nearest to `near`.
pub(super) fn place(taken: &[[f64; 2]], half: f64, least: f64, near: f64, room: f64) -> Option<f64> {
    js::range(0., 1200.).flat_map(|k| [near + k * 0.05, near - k * 0.05]).find(|u| free(taken, half, least, *u, room))
}

/// A place by the middle of a name board.
#[derive(Clone, Copy)]
struct Site {
    u: f64,
    board: f64,
}
/// Lines whose stations have a model of their own for each direction until they run on
/// the shared map.
pub(super) fn two_models(line: &str) -> bool {
    line.starts_with("K1") || line.starts_with("K2") || matches!(line, "K4" | "Kd")
}
/// Middles of the name boards in the direction of the first course. Where each direction
/// has a model of its own, `two`, the boards hang in other bays there. All are counted.
fn boards(two: bool, half: f64) -> Vec<f64> {
    let end = js::floor((half - 3.) / BAY) as i32;
    let own = |n: i32| n == 0 || (n + end) % 3 == 1;
    (-end..=end).filter(|&n| own(n) || two && own(-n)).map(|n| f64::from(n) * BAY).collect()
}
/// All places right beside a name board, from one end of the platform to the
/// other, up to three metres before the ends.
fn beside(taken: &[[f64; 2]], boards: &[f64], half: f64, least: f64, room: f64) -> Vec<Site> {
    let sides = boards.iter().flat_map(|&board| [(board, -1.), (board, 1.)]);
    sides
        .filter_map(|(board, s)| {
            // Some boards have more on both sides of them.
            let own = taken.iter().filter(|[from, to]| js::abs(from + to - 2. * board) < 0.01);
            let reach = own.map(|[from, to]| (to - from) / 2.).fold(0_f64, |p, q| js::max(p, q));
            let spots = [0.15, 0.08, 0.02].map(|gap| board + s * (reach + gap + room));
            spots.into_iter().find(|u| free(taken, half, least, *u, room)).map(|u| Site { u, board })
        })
        .collect()
}
/// From the end of a board to the middle of what stands beside it, at most. A row of machines
/// is as near with its end as a single one.
pub(super) fn beside_board(thing: Thing) -> f64 {
    js::max(1.6, thing.half() + 0.95)
}
/// Whether there is a pilaster in every joint of the wall, as at Euljiro 4-ga.
fn pilasters(line: &str, stop: &str) -> bool {
    [0.5, 1.5].iter().all(|n| stands_out(line, stop, 1., n * BAY) > 0.)
}
/// The pilasters beside the name boards. They leave no other room there, so a thing hangs
/// before one of them, est.
fn before_piers(taken: &[[f64; 2]], boards: &[f64], half: f64, least: f64, room: f64) -> Vec<Site> {
    let sides = boards.iter().flat_map(|&board| [(board, -1.), (board, 1.)]);
    sides
        .filter_map(|(board, s)| {
            let rest: Vec<[f64; 2]> = taken.iter().copied().filter(|[from, to]| js::abs(from + to - 2. * board) > 0.01).collect();
            let u = board + s * BAY / 2.;
            free(&rest, half, least, u, room).then_some(Site { u, board })
        })
        .collect()
}
/// The places right under a name board. The board itself is all that may be there.
fn below(taken: &[[f64; 2]], boards: &[f64], half: f64, least: f64, room: f64, [board, bench]: [f64; 2]) -> Vec<Site> {
    let clear = |&u: &f64| {
        let itself = |[from, to]: &[f64; 2]| js::abs(from + to - 2. * u) < 0.01 && js::abs(to - from - board - 0.1) < 0.01;
        let rest: Vec<[f64; 2]> = taken.iter().copied().filter(|range| !itself(range)).collect();
        BENCHES.iter().all(|o| js::abs(js::abs(u) - o) > bench + room) && free(&rest, half - 5., least, u, room)
    };
    boards.iter().copied().filter(clear).map(|u| Site { u, board: u }).collect()
}
/// One of `count`, by the number of the station. Steps of the golden section
/// keep neighbours apart: with three places or more they never share one.
pub(super) fn lot(stop: &str, count: usize) -> usize {
    let n = stop.bytes().filter(u8::is_ascii_digit).fold(0_f64, |n, c| n * 10. + f64::from(c - b'0'));
    let part = n * 0.618_033_988_75;
    ((part - js::floor(part)) * count as f64) as usize % count
}
/// Where the things of a table stand, in the direction of the first course.
/// `open` tells whether there is a wall of the platform at a place, `two` is that of `boards`.
fn settle(
    (line, stop): (&str, &str),
    two: bool,
    half: f64,
    sides: &Sides,
    list: &[(Thing, f64)],
    open: &dyn Fn(f64, f64) -> bool,
) -> Vec<(Thing, f64)> {
    // Every other board of these has lamps and a hydrant beside it.
    let late = matches!(line, "K5" | "K5M" | "K6" | "K7" | "K8");
    let least = nearest(line, stop);
    let boards = boards(two, half);
    let mut full = taken(line, stop, half, sides);
    let mut last: Option<Site> = None;
    let mut out = vec![];
    for (i, &(thing, near)) in list.iter().enumerate() {
        let room = thing.half();
        let by = |room: f64| -> Vec<Site> {
            let find = if pilasters(line, stop) { before_piers } else { beside };
            let all: Vec<Site> = find(&full, &boards, half, least, room).into_iter().filter(|site| open(site.u, room)).collect();
            // Five more metres at either end only where a short platform has no other place.
            let inner: Vec<Site> = all.iter().copied().filter(|site| js::abs(site.u) + room <= half - 8.).collect();
            if inner.is_empty() { all } else { inner }
        };
        let drawn = |all: Vec<Site>| if all.is_empty() { None } else { Some(all[lot(stop, all.len())]) };
        let site = if near == BELOW {
            let mut all = below(&full, &boards, half, least, room, [sides.board, bench(line)]);
            all.retain(|site| open(site.u, room));
            drawn(all)
        } else if let Some(last) = last.filter(|_| near == NEXT) {
            // Another board counts as 200 m more.
            let away = |site: &Site| js::abs(site.u - last.u) + if js::abs(site.board - last.board) < 0.01 { 0. } else { 200. };
            by(room).into_iter().min_by(|p, q| away(p).total_cmp(&away(q)))
        } else if near.is_nan() || near == NEXT {
            let all = by(room);
            // Boards with room for the next thing on their other side come first.
            let across = list.get(i + 1).filter(|next| next.1 == NEXT).map_or(vec![], |next| by(next.0.half()));
            let pair = |site: &Site| across.iter().any(|q| q.board == site.board && (q.u - q.board) * (site.u - site.board) < 0.);
            let pairs: Vec<Site> = all.iter().copied().filter(pair).collect();
            let site = drawn(if pairs.is_empty() { all.clone() } else { pairs });
            // Where trains of both directions see one model, a chart of the other direction
            // may keep it too far from a narrow board. Then it goes to the nearest other one.
            let close = |site: &Site| two || late || js::abs(site.u - site.board) - sides.board / 2. <= beside_board(thing);
            match site {
                Some(far) if !close(&far) => {
                    all.into_iter().filter(close).min_by(|p, q| js::abs(p.u - far.u).total_cmp(&js::abs(q.u - far.u))).or(site)
                }
                _ => site,
            }
        } else {
            place(&full, half, least, near, room).map(|u| {
                let board = boards.iter().copied().min_by(|p, q| js::abs(p - u).total_cmp(&js::abs(q - u)));
                Site { u, board: board.unwrap_or(u) }
            })
        };
        let Some(site) = site else { continue };
        full.push([site.u - room - 0.4, site.u + room + 0.4]);
        last = Some(site);
        out.push((thing, site.u));
    }
    out
}

pub(crate) fn fit(b: &Batch, st: &Platform, sides: &Sides) {
    let (line, stop) = (&*b.course.line.code, st.stop.code.as_str());
    let list = things(line, stop);
    if bare() || WEB_LOOK || list.is_empty() {
        return;
    }
    // Across the track from an island or from the one platform of a terminus the
    // wall stands right beside the trains.
    let platform = |s: f64| match st.layout.as_deref() {
        Some("island") => false,
        Some("stacked") => s == -st.side,
        _ => true,
    };
    let walls: Vec<_> = [(sides.walls[0], 1.), (sides.walls[1], -1.)]
        .into_iter()
        .filter(|&(_, s)| platform(s))
        .map(|(wall, s)| (s, wall_runs(sides.form, sides.ends[0], sides.ends[1], st.d, wall, s, Some(b.course.dir))))
        .collect();
    let whole = |d: f64, room: f64| walls.iter().all(|(_, runs)| runs.iter().any(|run| d - room > run.a && d + room < run.z));
    // On both sides of the middle, so that the lot is the same from either direction.
    let open = |u: f64, room: f64| whole(st.d + u, room + 0.4) && whole(st.d - u, room + 0.4);
    let two = two_models(line) && facing(&b.course, st).is_none();
    for (thing, u) in settle((line, stop), two, st.half, sides, list, &open) {
        let room = thing.half() + 0.4;
        let d = st.d + u * b.course.dir;
        for (s, runs) in &walls {
            let s = *s;
            let Some(run) = runs.iter().find(|run| d - room > run.a && d + room < run.z) else { continue };
            let lean = sides.form.is_some_and(|form| form.tilt);
            // Where the wall leans in, a thing is as far out as the wall at its head.
            let x = run.x + s * (sides.lean.map_or(0., |lean| lean.at(thing.head())) + stands_out(line, stop, b.course.dir, u));
            draw(b, thing, d, x, s, sides.floor, lean);
        }
    }
}
/// Things on the back walls of the lines of `Fit`.
pub(crate) fn back_wall(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    if bare() || WEB_LOOK {
        return;
    }
    let at = |u: f64| st.d + u * b.course.dir;
    match (&*b.course.line.code, st.stop.code.as_str()) {
        // Seoul Forest (46019): a red plate and a round call point on the wall
        // between the notices and the foot of the stairs.
        ("Kd", "K211") => {
            let d = at(12.8);
            placed("under phone", d, x + s * 0.1);
            if !aside(b, "under phone", [d, x, s, f], 0.1, |b| plate(b, d, x, s, f, RED)) {
                plate(b, d, x, s, f, RED);
            }
            let own = apart(b);
            let b = own.as_ref().unwrap_or(b);
            b.pole(Mat::BASE, d, x + s * 0.03, f + 1.5, 0.05, 0.1, 0xe4e4e0);
            b.box_(Mat::BASE, d, x + s * 0.02, f + 1.5, 0.04, 0.12, 0.12, 0xdadbd8);
            #[cfg(test)]
            if own.is_some() {
                super::seated::note(b, "under call", [d, x, s, f], 0.02, &b.boxes.take().unwrap_or_default());
            }
        }
        // Magongnaru (35224): bags on shelves in a grey frame, beside a bench. Here
        // it stands clear of the dark band of the wall at 43.2 m.
        ("Ke", "A042") => draw(b, Thing::Case(0x8d979f), at(44.1), x, s, f, false),
        (line, stop) => {
            for &(thing, u, _) in under_c::walls(line, stop).iter().filter(|row| row.2.here(b, st, x)) {
                draw(b, thing, at(u), x, s, f, false);
            }
        }
    }
}
/// The walls of `fit_out`, on the Seohae Line and Incheon Line 1.
pub(crate) fn seohae_wall(b: &Batch, st: &Platform, x: f64, s: f64, f: f64) {
    let list: &[(Thing, f64, Way)] = match (&*b.course.line.code, st.stop.code.as_str()) {
        // Sosa (36536): the goods are let into the wall. Between the map and a bench.
        ("Ki", "S16") => &[(Thing::Niche, -2.45, Way::Both)],
        // Geomdan Lake Park (34646): at the end of a bench.
        ("Ka", "I107") => &[(Thing::Tower, 9., Way::Both)],
        (line, stop) => under_c::walls(line, stop),
    };
    if bare() || WEB_LOOK {
        return;
    }
    for &(thing, u, _) in list.iter().filter(|row| row.2.here(b, st, x)) {
        draw(b, thing, st.d + u * b.course.dir, x, s, f, false);
    }
}
/// Incheon (42226, 42227): a red plate on a round pier and an extinguisher
/// below it. Which pier is an estimate. Both faces have them. A steel bin with
/// a clear bag stands beside such a pier (34644).
pub(crate) fn pier(b: &Batch, st: &Platform, d: f64, x: f64, r: f64, f: f64) {
    let here = (&*b.course.line.code, st.stop.code.as_str()) == ("Kd", "K272") && js::abs(d - st.d - 54. * b.course.dir) < 0.1;
    if bare() || WEB_LOOK || !here {
        return;
    }
    for s in [-1., 1.] {
        let face = x + s * r;
        placed("under plate", d, face + s * 0.2);
        if !aside(b, "under plate", [d, face, s, f], 0.2, |b| plate(b, d, face, s, f, RED)) {
            plate(b, d, face, s, f, RED);
        }
        draw(b, Thing::Bottle, d, face, s, f, false);
    }
    let at = d + (r + 0.32) * b.course.dir;
    placed("under bin", at, x);
    wire_bin(b, at, x, f);
}

#[cfg(test)]
thread_local! {
    /// Leaves the things of `draw` out of the model. Their places and boxes are noted.
    pub(super) static APART: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Under `APART` a thing is noted for `seated.rs` and not drawn. `at` is metres along the
/// line, the face of the wall, the way from it and the floor, `out` how far from the wall
/// the middle of the thing is.
#[cfg(test)]
pub(crate) fn aside(b: &Batch, name: &'static str, at: [f64; 4], out: f64, put: impl Fn(&Batch)) -> bool {
    if !APART.get() {
        return false;
    }
    let own = Batch::new(&b.course, &b.kit, "Apart");
    own.boxes.replace(Some(vec![]));
    put(&own);
    let boxes = own.boxes.take().unwrap_or_default();
    super::seated::note(b, name, at, out, &boxes);
    if let Some(list) = b.boxes.borrow_mut().as_mut() {
        list.extend(boxes);
    }
    true
}
/// Under `APART` a batch that takes a thing instead of the model.
fn apart(_b: &Batch) -> Option<Batch> {
    #[cfg(test)]
    if APART.get() {
        let own = Batch::new(&_b.course, &_b.kit, "Apart");
        own.boxes.replace(Some(vec![]));
        return Some(own);
    }
    None
}
#[cfg(not(test))]
pub(crate) fn aside(_: &Batch, _: &'static str, _: [f64; 4], _: f64, _: impl Fn(&Batch)) -> bool {
    false
}
pub(super) fn draw(b: &Batch, thing: Thing, d: f64, x: f64, s: f64, f: f64, lean: bool) {
    placed(thing.name(), d, x + s * thing.out());
    if !aside(b, thing.name(), [d, x, s, f], thing.out(), |b| put(b, thing, d, x, s, f, lean)) {
        put(b, thing, d, x, s, f, lean);
    }
}
fn put(b: &Batch, thing: Thing, d: f64, x: f64, s: f64, f: f64, lean: bool) {
    match thing {
        Thing::Phone(sign, body) => {
            // Each part keeps to the wall at its own height.
            let at = |h: f64| x + s * if lean { lean_at(h) } else { 0. };
            plate(b, d, at(2.2), s, f, sign);
            telephone(b, d, at(1.2), s, f, body);
        }
        Thing::Pillar => sos_pillar(b, d, x, s, f),
        Thing::Case(frame) => relief_case(b, d, x, s, f, frame),
        Thing::Doors => steel_doors(b, d, x, s, f),
        // One machine of a row is drawn half a pitch before the middle.
        Thing::Drinks(body) => vendors(b, d + 0.62, x + s * 0.42, f, s, &[body], false),
        Thing::Row(row) => {
            // `vendors` goes along the course, to the left of somebody before the other wall.
            let mut row = row.to_vec();
            if s < 0. {
                row.reverse();
            }
            vendors(b, d, x + s * 0.42, f, s, &row, false);
        }
        Thing::Heart => heart_stand(b, d, x + s * 0.3, s, f),
        Thing::Bottle => bottle(b, d, x + s * 0.17, f),
        Thing::Niche => niche(b, d, x, s, f),
        Thing::Lamps => hand_lamps(b, d, x, s, f + 1.36),
        Thing::Tower => tower_cooler(b, d, x + s * 0.26, s, f, 0xe6e7e4),
        Thing::Own(piece) => (piece.draw)(b, d, x, s, f),
    }
}

/// A plate that stands out from the wall and is read along the platform.
pub(super) fn plate(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let sign = print(b, "under-sos", 256., 256., handset);
    let (out, y) = (x + s * 0.22, f + 2.32);
    b.box_(Mat::STEEL, d, x + s * 0.02, y, 0.04, 0.2, 0.05, 0x9da1a2);
    // The pink ones are lit (2170, 6612, 7147, 36233).
    let key = if color == PINK { Mat::LIGHT } else { Mat::PAINT };
    b.box_(key, d, out, y, 0.36, 0.36, 0.03, color);
    for o in [-1., 1.] {
        b.face(sign, d + o * (0.018 + b.print_gap(d)), out, y, 0.33, 0.33, if o < 0. { 0. } else { js::PI }, 0xffffff, 0.);
    }
}
/// White handset over the letters.
fn handset(p: &Pen, _: f64, _: f64) {
    p.set_fill_style(css("#f6f4f0"));
    p.save();
    p.translate(120., 92.);
    p.rotate(-0.42);
    p.fill_rect(-34., -66., 26., 132.);
    for y in [-70., 28.] {
        p.fill_rect(-34., y, 62., 42.);
    }
    p.restore();
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, "SOS"), 800, 76.));
    p.fill_text("SOS", 128., 212., Some(220.));
}
/// Telephone with a black handset on the left and a dark dial.
pub(super) fn telephone(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let y = f + 1.36;
    b.box_(Mat::STEEL, d, x + s * 0.02, y, 0.04, 0.46, 0.3, 0x9da1a2);
    b.box_(Mat::PAINT, d, x + s * 0.09, y, 0.12, 0.38, 0.25, color);
    b.box_(Mat::RUBBER, d - s * 0.075, x + s * 0.17, y, 0.05, 0.25, 0.05, 0x1c1e20);
    b.box_(Mat::RUBBER, d + s * 0.05, x + s * 0.152, y + 0.04, 0.008, 0.14, 0.1, 0x2b2e31);
}

/// Case with bags of masks on five shelves (36567). The red strips say what it
/// is for. The mark and the small print of the photograph are left out.
pub(super) fn relief_case(b: &Batch, d: f64, x: f64, s: f64, f: f64, frame: u32) {
    let front = print(b, "under-relief", 480., 700., shelves);
    b.box_(Mat::PAINT, d, x + s * 0.24, f + 0.97, 0.42, 1.82, 1.2, frame);
    b.box_(Mat::RUBBER, d, x + s * 0.24, f + 0.03, 0.4, 0.06, 1.16, 0x23272b);
    b.box_(Mat::RUBBER, d, x + s * 0.452, f + 0.99, 0.004, 1.66, 1.08, 0x20252a);
    b.face(front, d, x + s * 0.457, f + 0.99, 1.06, 1.64, s * js::PI / 2., 0xffffff, 0.);
    // The two panes slide past each other.
    b.box_(Mat::PAINT, d, x + s * 0.465, f + 0.99, 0.02, 1.66, 0.07, frame);
    b.box_(Mat::RUBBER, d + 0.02, x + s * 0.477, f + 0.93, 0.004, 0.12, 0.02, 0x2b2e31);
}
fn shelves(p: &Pen, w: f64, h: f64) {
    const BAGS: [&str; 4] = ["#b9bfc3", "#d5d9db", "#a3abb1", "#c7ccce"];
    p.set_fill_style(css("#272d32"));
    p.fill_rect(0., 0., w, h);
    for row in 0..5 {
        let y = f64::from(row) * h / 5.;
        for i in 0..6 {
            let x = 12. + f64::from(i) * 78.;
            let low = f64::from((i * 5 + row * 3) % 4) * 7.;
            p.set_fill_style(css(BAGS[((i + row * 3) % 4) as usize]));
            p.fill_rect(x, y + 30. + low, 66., h / 5. - 42. - low);
            p.fill_rect(x + 14., y + 20. + low, 34., 14.);
        }
        p.set_fill_style(css("#8a9094"));
        p.fill_rect(0., y + h / 5. - 10., w, 8.);
    }
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    for (text, y) in [("구호용품보관함", 118.), ("화재발생시 사용", 300.)] {
        p.set_fill_style(css("#cf3326"));
        p.fill_rect(w / 2. + 14., y, w / 2. - 22., 54.);
        p.set_fill_style(css("#f6f4f0"));
        p.set_font(Font::new(station_font(false, text), 700, 32.));
        p.fill_text(text, w * 0.75, y + 27., Some(w / 2. - 34.));
    }
}

/// Five steel doors with small panes, two above and three below, all but level
/// with the wall (42907).
pub(super) fn steel_doors(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::STEEL, d, x + s * 0.03, f + 1.02, 0.06, 1.8, 1.3, 0xa9adae);
    for [at, h, wide, tall] in
        [[-0.32, 1.52, 0.62, 0.76], [0.32, 1.52, 0.62, 0.76], [-0.42, 0.63, 0.42, 0.98], [0.22, 0.86, 0.82, 0.52], [0.22, 0.34, 0.82, 0.4]]
    {
        let q = d + s * at;
        b.box_(Mat::STEEL, q, x + s * 0.066, f + h, 0.012, tall, wide, 0xbec2c3);
        b.box_(Mat::RUBBER, q, x + s * 0.074, f + h, 0.004, tall * 0.56, wide * 0.6, 0x262c31);
        b.box_(Mat::BASE, q, x + s * 0.078, f + h - tall * 0.1, 0.004, tall * 0.32, wide * 0.5, 0xc4c9cb);
        b.box_(Mat::RUBBER, q + s * wide * 0.42, x + s * 0.078, f + h, 0.012, 0.12, 0.025, 0x25282a);
    }
}

/// White doors level with the wall, a tall pane beside two others, under a
/// blue strip (36536). The small print and the mark are left out.
pub(super) fn niche(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let head = print(b, "under-strip", 640., 100., strip);
    b.box_(Mat::PAINT, d, x + s * 0.02, f + 1.26, 0.04, 1.2, 1.28, 0xe8e8e5);
    b.box_(Mat::PAINT, d, x + s * 0.02, f + 1.96, 0.04, 0.2, 1.28, BLUE);
    b.face(head, d, x + s * 0.044, f + 1.96, 1.26, 0.19, s * js::PI / 2., 0xffffff, 0.);
    for [at, h, wide, tall] in [[-0.42, 1.24, 0.26, 0.98], [0.2, 1.62, 0.66, 0.26], [0.2, 1.06, 0.66, 0.62]] {
        let q = d + s * at;
        b.box_(Mat::BASE, q, x + s * 0.041, f + h, 0.006, tall + 0.1, wide + 0.1, 0xd9dad7);
        b.box_(Mat::RUBBER, q, x + s * 0.046, f + h, 0.006, tall, wide, 0x23292d);
        b.box_(Mat::BASE, q, x + s * 0.051, f + h - tall * 0.16, 0.004, tall * 0.5, wide * 0.8, 0xa9b0b4);
    }
}
fn strip(p: &Pen, w: f64, h: f64) {
    const TEXT: &str = "구호용품보관함";
    p.set_fill_style(css("#2f7fb5"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#f6f4f0"));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, TEXT), 700, 58.));
    p.fill_text(TEXT, w / 2., h / 2., Some(w - 60.));
}

/// Dark steel cabinet with a small screen in its upper half (6677, 29688). What
/// it does cannot be read in the photographs. Small print is left out.
pub(super) fn cabinet(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let (q, front) = (x + s * 0.36, x + s * 0.662);
    b.box_(Mat::PAINT, d, q, f + 0.88, 0.6, 1.6, 0.76, 0x2d3135);
    for [o, k] in [[-0.3, -0.22], [-0.3, 0.22], [0.3, -0.22], [0.3, 0.22]] {
        b.box_(Mat::RUBBER, d + o, q + k, f + 0.04, 0.06, 0.08, 0.06, 0x17191b);
    }
    b.box_(Mat::RUBBER, d, front, f + 1.36, 0.006, 0.34, 0.5, 0x15181b);
    b.box_(Mat::LIGHT, d, front + s * 0.004, f + 1.36, 0.004, 0.28, 0.43, 0x4a5866);
    b.box_(Mat::RUBBER, d, front, f + 0.98, 0.004, 0.012, 0.74, 0x111315);
    for k in 0..6 {
        b.box_(Mat::RUBBER, d, front, f + 0.3 + f64::from(k) * 0.08, 0.004, 0.025, 0.56, 0x111315);
    }
    b.pole(Mat::STEEL, d, q, f + 1.74, 0.04, 0.12, 0x8d9294);
    b.pole(Mat::PAINT, d, q, f + 1.82, 0.12, 0.05, 0x33373b);
}

/// Red stand with a defibrillator behind a small window over a white sheet.
pub(super) fn heart_stand(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let paint: u32 = 0xc42028;
    b.box_(Mat::PAINT, d, x, f + 0.02, 0.4, 0.04, 0.5, paint);
    b.box_(Mat::PAINT, d, x, f + 0.82, 0.12, 1.56, 0.42, paint);
    b.box_(Mat::BASE, d, x + s * 0.062, f + 1.3, 0.004, 0.42, 0.33, 0xe9e8e4);
    b.box_(Mat::RUBBER, d, x + s * 0.066, f + 1.31, 0.004, 0.3, 0.23, 0x3a1a20);
    b.box_(Mat::BASE, d, x + s * 0.062, f + 0.6, 0.004, 0.86, 0.35, 0xefeeea);
    for i in 0..5 {
        let h = f + 0.92 - f64::from(i) * 0.15;
        b.box_(Mat::PAINT, d - s * 0.13, x + s * 0.066, h, 0.004, 0.06, 0.05, paint);
        b.box_(Mat::BASE, d + s * 0.03, x + s * 0.066, h, 0.004, 0.015, 0.2, 0x8d9091);
    }
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Half the length along the wall, half the depth, the lowest and the
    /// highest part above the floor. The tables have baskets of their own.
    fn size(line: &str, name: &str) -> [f64; 4] {
        let table = match &line[..2] {
            "K1" | "K2" | "K3" | "K4" => under_low::SIZES,
            "K5" | "K6" | "K7" | "K8" => under_b::SIZES,
            _ => under_c::SIZES,
        };
        if let Some((_, size)) = table.iter().find(|(own, _)| *own == name) {
            return *size;
        }
        match name {
            "under phone" => [0.2, 0.32, 1.1, 2.52],
            "under pillar" => [0.21, 0.22, 0., 2.37],
            "under case" => [0.66, 0.25, 0., 1.94],
            "under drinks" => [0.58, 0.43, 0., 1.87],
            "under pair" => [1.2, 0.43, 0., 1.87],
            "under row" => [1.82, 0.43, 0., 1.87],
            "under cooler" => [0.4, 0.27, 0., 1.92],
            "under heart" => [0.26, 0.21, 0., 1.62],
            "under niche" => [0.66, 0.06, 0.6, 2.08],
            "under plate" => [0.2, 0.21, 2.12, 2.52],
            "under lamps" => [0.26, 0.09, 1.1, 1.62],
            "under cabinet" => [0.4, 0.32, 0., 1.86],
            "under tower" => [0.31, 0.24, 0., 1.92],
            "under bin" => [0.27, 0.27, 0., 0.78],
            _ => [0.14, 0.14, 0., 0.6],
        }
    }
    /// Things that hang on the wall beside the foot of the stairs, as in the
    /// photographs 6341 and 46019. The 11.07 m are for what stands on the floor
    /// in the way of people before the stairs. These two reach at most 20 cm
    /// from the foot of the wall, and a plate above the heads, from 2.1 m up, at
    /// most 40 cm (an estimate). The last number is how far the foot of the wall
    /// stands out from where the thing is hung: that of Seongnam leans back.
    fn beside_stairs(line: &str, code: &str, name: &str) -> Option<f64> {
        match (line, code, name) {
            ("K7", "761", "under phone") => Some(lean_at(0.)),
            ("Kd", "K211", "under phone") => Some(0.),
            _ => None,
        }
    }
    /// Where the flights are, before and past the middle.
    fn flights(line: &str) -> [[f64; 2]; 2] {
        if let Some((_, flights)) = under_c::FLIGHTS.iter().find(|(own, _)| *own == line) {
            return *flights;
        }
        match line {
            "Kd" | "Ke" => [[16., 25.8], [-25.8, -16.]],
            "Ki" => [[14.5, 35.5], [-35.5, -14.5]],
            "Ka" => [[25.5, 46.5], [-46.5, -25.5]],
            _ => [[-11., 0.9], [-0.9, 11.]],
        }
    }
    /// The foot of each flight in the model, from the middle along its course.
    fn feet(line: &str) -> &'static [f64] {
        if line == "Kd" { &[16., -16.] } else { &[-9.65] }
    }
    /// The lot spreads the things over the platforms of a line. They stand right
    /// beside a name board, and two of them by the same one where there is room.
    #[test]
    fn neighbours_differ() {
        let stops = ["204", "205", "207", "208", "236", "242"];
        for half in [105., 108., 112., 116.] {
            let joints = joints(half);
            let joint = |near: f64| joints.iter().copied().min_by(|p, q| js::abs(p - near).total_cmp(&js::abs(q - near))).unwrap();
            let sides = Sides { form: None, walls: [0.; 2], ends: [-half, half], floor: 0., board: 4.16, lockers: [-25.85, 30.55].map(joint), lean: None };
            let boards = boards(true, half);
            let mut spots: Vec<i32> = vec![];
            for stop in stops {
                let list = things("K2", stop);
                let found = settle(("K2", stop), true, half, &sides, list, &|_, _| true);
                assert_eq!(found.len(), list.len(), "{stop} at {half}");
                for (thing, u) in &found {
                    let away = boards.iter().map(|board| js::abs(board - u)).fold(f64::INFINITY, |p, q| js::min(p, q));
                    assert!(away < sides.board / 2. + 0.05 + 0.15 + thing.half() + 0.3, "{stop} at {half}: {away:.2} m from a name board");
                }
                spots.push(js::round(found[0].1) as i32);
            }
            spots.sort_unstable();
            spots.dedup();
            assert!(spots.len() >= 4, "{half}: {spots:?}");
        }
        for (code, count) in (201..445).flat_map(|code| (3..40).map(move |count| (code, count))) {
            assert_ne!(lot(&code.to_string(), count), lot(&(code + 1).to_string(), count), "{code} of {count}");
        }
    }
    /// The lamps of Euljiro 4-ga hang before the pilasters, with their whole width.
    #[test]
    fn the_lamps_hang_before_a_pilaster() {
        for half in [100_f64, 105_f64, 112_f64] {
            let sides = Sides { form: None, walls: [0.; 2], ends: [-half, half], floor: 0., board: 4.16, lockers: [-25.85, 30.55], lean: None };
            let found = settle(("K2", "204"), true, half, &sides, things("K2", "204"), &|_, _| true);
            assert_eq!(found.len(), 1);
            for (thing, u) in found {
                for side in [-1_f64, 0_f64, 1_f64] {
                    assert!(stands_out("K2", "204", 1_f64, u + side * (thing.half() - 0.05_f64)) > 0.1_f64, "{half}: {u:.2}");
                }
            }
        }
        assert!(pilasters("K2", "204") && !pilasters("K2", "242") && !pilasters("K2", "240") && !pilasters("K2", "205"));
    }
    /// Every wall has its things. They are at the same spot on the ground from
    /// either direction, away from the stairs and the doors, and in nothing else.
    #[test]
    fn the_walls_below_ground_have_room() {
        const ROOM: f64 = 11.07;
        const SAME: f64 = 5.;
        const ROWS: &[(&str, &str, &[&str])] = &[
            ("K5", "558", &["under case", "under phone"]),
            ("K5", "557", &["under cabinet", "under phone"]),
            ("K2", "207", &["under cabinet"]),
            ("K2D", "234-1", &["under lamps", "under pillar"]),
            ("K2D", "234-2", &["under lamps"]),
            ("Ka", "I107", &["under tower"]),
            ("K7", "757", &["under phone", "under case", "under row"]),
            ("K7", "760", &["under phone", "under case"]),
            ("K7", "761", &["under phone"]),
            ("K8", "804", &["under phone", "under drinks", "under heart"]),
            ("K3", "310", &["under phone", "under bottle", "under pair"]),
            ("K3", "311", &["under phone"]),
            ("K2", "238", &["under pillar", "under row", "under drinks", "under basket"]),
            ("K4", "439", &["under bottle", "under pair"]),
            ("K1", "128", &["under bottle"]),
            ("Kd", "K211", &["under phone"]),
            ("Ki", "S16", &["under niche"]),
            ("Ke", "A042", &["under case"]),
            ("Kd", "K272", &["under plate", "under bottle", "under bin"]),
            ("K1", "125", &["under lamps"]),
            ("K1", "126", &["under lamps", "under tower"]),
            ("K1", "132", &["under tower"]),
            ("K2", "202", &["under lamps", "under bottle"]),
            ("K2", "203", &["under pillar", "under tower", "under row", "under drinks", "under basket"]),
            ("K2", "205", &["under lamps"]),
            ("K2", "208", &["under lamps"]),
            ("K2", "227", &["under tower", "under pillar", "under drinks", "under row"]),
            ("K2", "236", &["under lamps", "under bottle", "under row", "under drinks"]),
            ("K2", "240", &["under bottle", "under row", "under basket"]),
            ("K2", "242", &["under lamps"]),
            ("K3", "315", &["under phone", "under pair"]),
            ("K4", "438", &["under bottle", "under lamps", "under pair"]),
            ("K4", "406", &["under gear", "under basket"]),
            ("K1", "127", &["under lamps", "under pillar"]),
            ("K2", "204", &["under lamps"]),
            ("K2", "225", &["under lamps", "under row", "under drinks", "under basket", "under cooler"]),
            ("K2S", "211-3", &["under lamps"]),
            ("K2D", "234-3", &["under lamps"]),
            ("K2D", "234-4", &["under bottle"]),
            ("K3", "337", &["under lamps"]),
            ("K3", "341", &["under basket", "under lamps", "under row", "under drinks"]),
            ("K3", "342", &["under basket"]),
            ("K3", "343", &["under basket"]),
            ("K3", "344", &["under lamps", "under drinks", "under basket"]),
            ("K3", "348", &["under lamps"]),
            ("K4", "405", &["under pillar"]),
            ("K4", "415", &["under basket", "under bottle"]),
            ("K4", "416", &["under lamps"]),
            ("K4", "420", &["under basket"]),
            ("K2", "206", &["under lamps", "under bottle", "under pillar"]),
            ("K2S", "211-4", &["under case", "under bottle", "under drinks"]),
            ("K3", "322", &["under lamps"]),
            ("K3", "325", &["under lamps", "under bottle"]),
            ("K3", "349", &["under bottle"]),
            ("K3", "350", &["under pillar"]),
            ("K4", "413", &["under row"]),
            ("K4", "418", &["under lamps"]),
            ("K4", "427", &["under basket"]),
            ("K4", "432", &["under lamps"]),
            ("K4", "435", &["under drinks"]),
            ("K2", "218", &["under row", "under drinks"]),
            ("K2", "221", &["under drinks", "under basket"]),
            ("K2", "223", &["under row", "under drinks", "under basket", "under cooler"]),
            ("K2", "224", &["under row", "under drinks", "under basket"]),
            ("K2", "226", &["under row"]),
            ("K3", "312", &["under row"]),
            ("K3", "336", &["under row", "under drinks", "under cooler"]),
            ("K3", "339", &["under drinks", "under cooler"]),
            ("K3", "338", &["under drinks"]),
            ("K3", "347", &["under row", "under drinks", "under cooler"]),
            ("K4", "414", &["under row", "under basket", "under cooler"]),
            ("K4", "442", &["under pair"]),
        ];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let mut courses: std::collections::HashMap<(&str, usize), Arc<Course>> = std::collections::HashMap::new();
        for &(line, code, names) in ROWS.iter().chain(under_b::ROWS).chain(under_c::ROWS).chain(under_island::ROWS) {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            let mut middles: Vec<[f64; 2]> = vec![];
            for dir in [1_f64, -1_f64] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let make = || {
                    let (plan, tracks) = departure(&db, line, start, dir, None, None);
                    Arc::new(Course::new(&plan.line, dir, &tracks))
                };
                let c = courses.entry((line, start)).or_insert_with(make).clone();
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap_or_else(|| panic!("{line} {code}"));
                let size = |name: &str| size(line, name);
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                // From here on `c` and `st` are those of the model.
                let model = drawn().unwrap_or_else(|| panic!("{line} {code} gave no boxes"));
                // The things of an island: how many stand on each that has columns.
                let island = under_island::ROWS.iter().any(|row| (row.0, row.1) == (line, code));
                let each: Vec<(&str, Vec<usize>)> = names.iter().map(|name| (*name, model.each(name))).collect();
                let Drawn { c, st, boxes, things, posts, strips, floors, .. } = model;
                let (floor, gap) = (c.line.train.floor - 0.026, gap_at(&c, st.d));
                let shift = crate::scene::station::stair_shift(line, code);
                let steps = flights(line).map(|[from, to]| if from + to < 0. { [from - shift, to - shift] } else { [from + shift, to + shift] });
                let mut bad = |what: String| wrong.push(format!("{line} {dir:+} {code} {what}"));
                // Without a shared map each direction has a model on a survey of its own, and
                // the two stand apart. That is a fault too, and the distance is printed.
                let middle = c.place(st.d, gap / 2. * c.layout_sign(st.d), 0.);
                middles.push([middle.x, middle.z]);
                let mut spots = vec![];
                for (name, counts) in each.iter().filter(|_| island) {
                    let want = names.iter().filter(|own| *own == name).count();
                    let bare = |&[left, right]: &[f64; 2]| !posts.is_empty() && !posts.iter().any(|p| p[1] > left && p[1] < right);
                    let right = floors.len() == counts.len() && floors.iter().zip(counts).all(|(span, count)| *count == if bare(span) { 0 } else { want });
                    if !right || counts.iter().all(|count| *count == 0) {
                        bad(format!("{name}: {counts:?} on the islands"));
                    }
                }
                for name in names.iter().filter(|_| !island) {
                    let count = things.iter().filter(|t| t.0 == *name).count();
                    // The bin stands alone in the middle of an island.
                    let alone = *name == "under bin" || under_c::ONE.contains(&(line, code, *name));
                    // So does the platform at the one road of a terminus.
                    let walls = if alone || st.layout.as_deref() == Some("stacked") { 1 } else { 2 };
                    if count != walls {
                        bad(format!("{name}: {count} on {walls} walls"));
                    }
                }
                for &(name, d, x) in things.iter().filter(|t| t.0.starts_with("under ")) {
                    let u = (d - st.d) * c.dir;
                    let [mut long, mut deep, low, high] = size(name);
                    // At a column they look along the platform.
                    if island && !under_island::sideways(line, code, name) {
                        (long, deep) = (deep, long);
                    }
                    if island {
                        let span = floors.iter().find(|[left, right]| x > *left && x < *right);
                        let least = span.map_or(0., |[left, right]| js::min(x - left, right - x) - deep);
                        if least < under_island::PASS - 0.02 {
                            bad(format!("{name} at {u:.1}: {least:.2} m to walk past"));
                        }
                        // On the floor they are clear of every column.
                        let into = |p: &[f64; 3]| js::abs(d - p[0]) < p[2] + long - 0.03 && js::abs(x - p[1]) < p[2] + deep - 0.03;
                        if low < 0.5 && posts.iter().any(into) {
                            bad(format!("{name} at {u:.1} is in a column"));
                        }
                        // It is well away from a guiding strip, or a column that it
                        // stands before is at least as wide on that side.
                        for strip in &strips {
                            let side = js::sign(strip - x);
                            let hidden = |p: &[f64; 3]| js::abs(d - p[0]) < p[2] + 0.8 && (x + side * deep - p[1]) * side <= p[2] && js::abs(x - p[1]) < p[2];
                            if js::abs(strip - x) - deep < 0.7 && !posts.iter().any(hidden) {
                                bad(format!("{name} at {u:.1} crowds the guiding strip at {strip:.2}"));
                            }
                        }
                    }
                    let away = steps.iter().map(|[from, to]| js::max(from - u, u - to)).fold(f64::INFINITY, js::min);
                    let hung = beside_stairs(line, code, name);
                    if away < if hung.is_some() { 1.5 } else { ROOM } {
                        bad(format!("{name} at {u:.1}: {away:.2} m from the stairs"));
                    }
                    let edge = js::min(js::abs(x), js::abs(x - gap)) - js::abs(st.edge) - deep;
                    if edge < 0.9 {
                        bad(format!("{name} at {u:.1}: {edge:.2} m from the edge"));
                    }
                    let ends = |at: f64, size: f64| [at - js::abs(size) / 2., at + js::abs(size) / 2.];
                    if let Some(foot) = hung {
                        // Before the lowest step, not past the top of the stairs.
                        if !feet(line).iter().any(|at| (1.5..4.5).contains(&js::abs(at - (d - st.d))) && away >= 1.5) {
                            bad(format!("{name} at {u:.1} is not beside the foot of the stairs"));
                        }
                        // The rows of tactile paving before the doors end within 1.5 m.
                        if edge < 1.5 {
                            bad(format!("{name} at {u:.1}: {edge:.2} m from the edge, over the paving"));
                        }
                        let s = if x < gap / 2. { 1. } else { -1. };
                        let wall = x - s * 0.1 + s * foot;
                        let mut parts = 0;
                        for q in &boxes {
                            let ([from, to], [under, top], [left, right]) = (ends(q.d - d, q.l), ends(q.y - floor, q.h), ends(q.x, q.w));
                            let near = js::max(left - x, x - right) < deep;
                            if near && from > -long - 0.01 && to < long + 0.01 && under > low - 0.01 && top < high + 0.01 {
                                parts += 1;
                                let reach = js::max((left - wall) * s, (right - wall) * s);
                                if reach > if under >= 2.1 { 0.405 } else { 0.205 } {
                                    bad(format!("{name} at {u:.1} reaches {reach:.2} m from the wall at {under:.2} m"));
                                }
                                continue;
                            }
                            // A name board, a notice or a display behind or right beside it.
                            let board = js::abs(q.h) > 0.3 && (0.3..5.).contains(&js::abs(q.l)) && under > 0.9;
                            if board && js::max(left - x, x - right) < deep + 0.4 && from < long + 0.3 && to > -long - 0.3 {
                                bad(format!("{name} at {u:.1} hides the board of {:.2}×{:.2} at {:.1}", q.l, q.h, (q.d - st.d) * c.dir));
                            }
                        }
                        if parts == 0 {
                            bad(format!("{name} at {u:.1} has no parts"));
                        }
                    }
                    for q in &boxes {
                        // The sheets and the coat of the column a telephone hangs on.
                        let on = |p: &[f64; 3]| js::abs(q.d - p[0]) + js::abs(q.l) / 2. < p[2] + 0.06 && js::abs(q.x - p[1]) + js::abs(q.w) / 2. < p[2] + 0.06;
                        if low > 0.5 && posts.iter().any(on) {
                            continue;
                        }
                        let ([from, to], [foot, top], [left, right]) = (ends(q.d - d, q.l), ends(q.y - floor, q.h), ends(q.x - x, q.w));
                        let own = from > -long - 0.01 && to < long + 0.01 && foot > low - 0.01 && top < high + 0.01;
                        // The lines between the panels are the face of the wall itself.
                        if js::abs(q.w) < 0.011 && js::abs(q.l) < 0.013 && js::abs(q.h) > 2. {
                            continue;
                        }
                        let meets = from < long - 0.02 && to > 0.02 - long && foot < high - 0.02 && top > low + 0.02;
                        if !own && meets && left < deep - 0.02 && right > 0.02 - deep {
                            bad(format!("{name} at {u:.1} is in {:.2}×{:.2}×{:.2} at {:.1}", q.w, q.h, q.l, (q.d - st.d) * c.dir));
                        }
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    spots.push((name, [p.x, p.z]));
                }
                seen.push(spots);
            }
            let apart: f64 = (middles[0][0] - middles[1][0]).hypot(middles[0][1] - middles[1][1]);
            if apart > SAME {
                println!("{line} {code}: the models of the two directions are {apart:.1} m apart");
            }
            for (here, there) in [(0, 1), (1, 0)] {
                for (name, p) in &seen[here] {
                    if !seen[there].iter().any(|(other, q)| other == name && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME) {
                        wrong.push(format!("{line} {code} {name} at {:.1}, {:.1} is seen from one direction only", p[0], p[1]));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
