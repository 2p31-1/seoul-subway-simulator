//! Stations of the outer lines on the surface: the airport railway, the
//! Gyeonggang line and the Gyeongchun line. What stands there and on which
//! side of the door was seen in the photographs. The metres are estimates
//! against the door, the cars and the columns in the picture.
//!
//! The rows follow the rules of `forecourt`, which also draws them, and go
//! with the switch of the street stations (`sites::WITH_STREETS`).
use super::forecourt::{Look, Square, Thing};
use super::sites_l1::Door;
use super::sites_metro::Extra;
use super::{Site, site_of};
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::gaehwa::gaehwa_yard;
use crate::scene::gyeonggang::{UNDER, street_paving};
use crate::scene::jayang::jayang_brick;
use crate::scene::stations::arex_unseo_plaza::SQUARE;
use crate::scene::stations::exit_court::{COURT, court_ground};
use crate::scene::stations::forecourt::PAVED;
use crate::scene::stations::gonjiam::gonjiam_paving;
use crate::scene::stations::sindun::sindun_granite;
use crate::scene::stations::station_front::front_paving;
use crate::scene::stations::suin::{nonhyeon_paving, sorae_paving};
use crate::scene::stations::suin_hall::namdong_paving;
use crate::scene::way::gap_at;
use crate::scene::wayside::cross_section;
use crate::scene::yeongdeungpo::yeongdeungpo_plaza;
use Thing::{Bowl, Map, Metro, Rack, Shed, Slab};

/// Cables, refuse, bins and posts, as in `sites`. None of the photographs
/// shows the lanes, so all of it is kept low.
pub(super) const OUTER: &[Site] = &[
    // Wide squares between bus roads.
    site_of("검암", 0.3, 0.3, 0.1, 0.3),
    site_of("청라국제도시", 0.1, 0.1, 0.1, 0.4),
    site_of("운서", 0.1, 0.2, 0.1, 0.3),
    // A crossing among tower blocks.
    site_of("별내", 0.1, 0.2, 0.1, 0.3),
    // Bus lanes before the viaduct.
    site_of("삼동", 0.4, 0.2, 0.1, 0.4),
    site_of("경기광주", 0.2, 0.3, 0.1, 0.3),
    // A pole with a striped sleeve at the bus stop.
    site_of("초월", 0.7, 0.3, 0.1, 0.3),
    // Loaded poles along the fields.
    site_of("신둔도예촌", 0.6, 0.1, 0.1, 0.2),
    // A new street with a cycle lane and no poles.
    site_of("갈매", 0.1, 0.1, 0.1, 0.2),
    // Loaded poles before the viaduct.
    site_of("금곡", 0.6, 0.2, 0.1, 0.3),
    // A lane between the woods.
    site_of("백양리", 0.2, 0.1, 0.1, 0.1),
];

const CREAM: u32 = 0xd8c9ae;
const LEAD: u32 = 0x55585b;

/// Ways down whose number can be read in the photograph.
pub(super) static MOUTHS: &[Square] = &[
    // The arched green roof along the left wall (#24886, #30749, #34534).
    Square { station: "공항화물청사", exit: "2", spots: &[(Rack(2), -3.8, -4., Look::Left)] },
    // The hedge at the foot of the glass and the cycles before it, behind the
    // pillar on the right (#44333, #24678).
    Square {
        station: "별내",
        exit: "4",
        spots: &[(Metro(Extra::Hedge(4)), 4.6, -4.8, Look::Right), (Shed(2), 6.3, -4.8, Look::Right)],
    },
];

/// Doors of the houses above the ground.
pub(super) static FRONTS: &[Door] = &[
    // Exit 1. Cycles before the bed with the pines, far on the left (#24754).
    Door { station: "운서", at: [-42842.4, 8099.8], yaw: 1.05, spots: &[(Metro(Extra::Cycles(4)), -30., 4., Look::Out)] },
    // Exit 1. Dark posts with yellow bands across the walk, before the first
    // crossing (#26625). The door lies on the outline of the house.
    Door {
        station: "청라국제도시",
        at: [-31146.9, 1216.7],
        yaw: -2.911,
        spots: &[
            (Metro(Extra::Bollard), -2.2, 11., Look::Out),
            (Metro(Extra::Bollard), 0., 11., Look::Out),
            (Metro(Extra::Bollard), 2.2, 11., Look::Out),
        ],
    },
    // Exit 1. Two low bowls along the glass front, on the left (#42747).
    Door {
        station: "검암",
        at: [-26903.74, -319.],
        yaw: -3.0866,
        spots: &[(Bowl(LEAD), -12., 8.5, Look::Out), (Bowl(LEAD), -6., 8.5, Look::Out)],
    },
    // Exit 2. The clipped hedge along the wall on the left and the dark roof
    // before the first arch beyond it (#19765). The hedge keeps to the edge of
    // the slab behind the parked cars, the roof to the walk before the hall.
    Door {
        station: "경기광주",
        at: [24287.84, 18506.06],
        yaw: -0.479,
        spots: &[(Metro(Extra::Hedge(4)), -14., 3.1, Look::Out), (Shed(2), -26.4, 6., Look::Out)],
    },
    // Exit 1. The long roof beyond the right end of the house, its back to
    // the railway (#34526). Which end it is was read from the tracks behind.
    // The land is open up to 13 m from the near track, above the platforms.
    Door { station: "초월", at: [28455.08, 21406.7], yaw: 2.6428, spots: &[(Shed(2), 62., -12., Look::Out)] },
    // Exit 1. The map before the front (#19313), and past the jar the row of
    // bowls along the kerb (#19782, #19780), clear of the foot of the jar in
    // both directions.
    Door {
        station: "신둔도예촌",
        at: [37748.34, 27792.59],
        yaw: 0.313,
        spots: &[
            (Slab, 23.4, -9.6, Look::Right),
            (Bowl(CREAM), 25.4, -16.6, Look::Out),
            (Bowl(CREAM), 25.5, -20.1, Look::Out),
            (Bowl(CREAM), 25.6, -23.6, Look::Out),
            (Bowl(CREAM), 25.7, -26.9, Look::Out),
        ],
    },
    // Exit 1. Two dark roofs along the south end of the square, off the pillar
    // at the road (#34385, #38404). The map hangs between them there.
    Door {
        station: "갈매",
        at: [12095.32, -7523.51],
        yaw: -1.8913,
        spots: &[(Shed(2), -28., 17.5, Look::Right), (Map, -28., 12.6, Look::Right)],
    },
    // Exit 1. The long row along the fence before the car park, across the
    // square under the viaduct (#34316).
    Door { station: "금곡", at: [20349.5, -7906.98], yaw: -1.3765, spots: &[(Metro(Extra::Cycles(8)), 34.5, -0.9, Look::Left)] },
    // Exit 1. Dark bowls of flowers on either side of the way in from the
    // lane (#34338). What stands behind them there would hang on the slope.
    Door {
        station: "백양리",
        at: [53976.6, -29351.62],
        yaw: 3.0515,
        spots: &[(Bowl(LEAD), -27.5, -2., Look::Left), (Bowl(LEAD), -27.5, 3., Look::Left)],
    },
    // Exit 2. The green roof left of the steps, and on the right
    // the bed with a conifer (#52884).
    Door {
        station: "곡산",
        at: [-15545.32, -8861.06],
        yaw: -1.1537,
        spots: &[(Rack(2), -8.5, 2.2, Look::Out), (Metro(Extra::Bed(4)), 9.9, 2.2, Look::Out), (Metro(Extra::Cone), 8.5, 1., Look::Out)],
    },
    // Exit 2. Cycles on both sides of the steps (#2546).
    Door {
        station: "일산",
        at: [-18420.3, -12936.1],
        yaw: -0.504,
        spots: &[(Metro(Extra::Cycles(5)), -15.3, 2.5, Look::Out), (Metro(Extra::Cycles(2)), 7.5, 2.5, Look::Out)],
    },
];

/// Stations that lay a floor before their doors.
fn lays(st: &&Platform) -> bool {
    let kh = matches!(&*st.stop.name, "경기광주" | "곤지암" | "신둔도예촌" | "이천" | "부발" | "세종대왕릉" | "여주");
    kh || matches!(&*st.stop.name, "운서" | "인천논현" | "소래포구" | "남동인더스파크" | "고잔" | "영등포" | "자양")
}
/// The level at a place where a station has laid a floor of its own over the
/// land. Elsewhere, and on other lines, it stays at `land`. The extents are
/// those the stations draw with.
pub(super) fn floor(c: &Course, x: f64, z: f64, land: f64) -> f64 {
    if court_ground(x, z, 0.) {
        return land + COURT;
    }
    // Line 9 lays the yard at Gaehwa well above the land that the map has there.
    if let Some(top) = gaehwa_yard(x, z).filter(|_| c.line.code == "K9") {
        return js::max(land, top);
    }
    let near = |st: &&Platform| {
        let p = c.frame(st.d);
        js::hypot(&[x - p.x, z - p.z]) < 200.
    };
    let Some(st) = c.stations.iter().filter(lays).find(near) else { return land };
    if !matches!(&*st.stop.name, "운서" | "경기광주") {
        let (d, q) = cross_section(c, x, z, st.d);
        if let Some(top) = sindun_granite(c, st, d, q).filter(|_| st.stop.name == "신둔도예촌") {
            return js::max(land, top);
        }
        let on = |v: f64, a: f64, z: f64| v > js::min(a, z) && v < js::max(a, z);
        if st.stop.name == "영등포" {
            let ([a, z, u, v], top) = yeongdeungpo_plaza(c, st);
            let laid = c.line.code.starts_with("K1") && on(d, a, z) && on(q, u, v);
            return if laid { js::max(land, top) } else { land };
        }
        let s = if q < gap_at(c, st.d) / 2. { -1. } else { 1. };
        let paving = match &*st.stop.name {
            "곤지암" => Some(gonjiam_paving(c, st, s)),
            "인천논현" => Some(nonhyeon_paving(c, st, s)),
            "소래포구" => Some(sorae_paving(c, st, s)),
            "남동인더스파크" => Some(namdong_paving(c, st, s)),
            "고잔" => front_paving(c, st, s),
            "자양" => Some(jayang_brick(c, st)),
            _ => street_paving(c, st),
        };
        return if paving.is_some_and(|[a, z, u, v]| on(d, a, z) && on(q, u, v)) { land + PAVED } else { land };
    }
    let p = c.frame(st.d);
    let (dx, dz) = (x - p.x, z - p.z);
    let along = js::abs(dx * p.dx + dz * p.dz);
    // Out from the middle between the tracks, towards the side of the square at Unseo.
    let off = p.flat(dz * p.dx - dx * p.dz) * c.layout_sign(st.d) - gap_at(c, st.d) / 2.;
    if st.stop.name == "운서" {
        let laid = along < 35. && (34.3..75.8).contains(&(off * c.dir));
        return if laid { land + SQUARE } else { land };
    }
    // The slab before the hall, and the parking on both sides of it.
    let laid = along < 39. && js::abs(off) < 27. || along < 71. && js::abs(off) < 17.7;
    if laid { js::max(land, p.y + UNDER) } else { land }
}

#[cfg(test)]
mod tests {
    use super::super::forecourt::{grounds, square, street_doors};
    use super::super::sites::WITH_STREETS;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::geometry::Batch;
    use crate::scene::land::{Land, Surface};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::street_materials;
    use crate::scene::subway_entrances::entrances;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Level ground without roads or strips.
    struct Bare;
    impl Surface for Bare {
        fn ground(&self, _: f64, _: f64) -> f64 {
            5.
        }
    }
    impl Land for Bare {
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

    /// What one station shows to somebody who stands before it.
    #[test]
    fn every_station_gets_its_things_below_forty_thousand_triangles() {
        let stations = MOUTHS.iter().map(|s| s.station).chain(FRONTS.iter().map(|d| d.station));
        for station in stations {
            let b = batch();
            // The light on the ground counts too.
            street_materials(&b.kit);
            for e in entrances().filter(|e| e.station == station) {
                square(&b, &Bare, e);
                street_doors(&b, &Bare, e);
            }
            let draws = b.finish().draws;
            assert_eq!(draws.is_empty(), !WITH_STREETS, "{station}");
            for band in [0., 25.] {
                let count: usize = draws
                    .iter()
                    .filter(|d| d.range.as_ref().unwrap().near == band)
                    .map(|d| {
                        let Shape::Standard(g) = &d.shape else { panic!("a mesh of its own") };
                        g.triangles() * d.instances.len()
                    })
                    .sum();
                assert!(count <= 40_000 && (count > 0) == WITH_STREETS, "{station} from {band} m: {count}");
            }
        }
    }

    /// Heights of everything before the doors of a station.
    fn heights(b: Batch, station: &str) -> Vec<f64> {
        entrances().filter(|e| e.station == station).for_each(|e| street_doors(&b, &Bare, e));
        let mut out: Vec<f64> = b.finish().draws.iter().flat_map(|d| d.instances.iter().map(|i| i.matrix().elements[13])).collect();
        out.sort_by(f64::total_cmp);
        out
    }
    /// Seen from both directions, against the same things on the bare land.
    #[test]
    fn things_stand_on_the_floor_of_the_station() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, station) in [("Ke", "운서"), ("Kh", "경기광주"), ("Kh", "초월"), ("K9", "개화"), ("K7", "자양")] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.name == station).unwrap();
                let lift = match station {
                    "운서" => 0.07,
                    "경기광주" => c.frame(st.d).y - 6.31 - 5.,
                    "개화" => 13.836 - 5.,
                    "자양" => PAVED,
                    _ => 0.,
                };
                let here = heights(Batch::new(&c, &Surfaces::open(), ""), station);
                let bare = heights(batch(), station);
                assert_eq!((here.len(), here.is_empty()), (bare.len(), !WITH_STREETS), "{station}");
                for (y, land) in here.iter().zip(bare) {
                    assert!(js::abs(y - land - lift) < 0.001, "{station} {dir}: {}", y - land);
                }
            }
        }
    }

    /// Places read from the plan: on the floor of the station, or past its edge.
    #[test]
    fn the_floor_reaches_as_far_as_the_station_lays_it() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (line, station, at, lift) in [
            ("Kh", "부발", [45307.5, 33996.1], PAVED),
            ("Kh", "부발", [45317.5, 34007.2], 0.),
            ("Kh", "이천", [41057.8, 33429.5], 0.),
            ("Kh", "곤지암", [32565.9, 23946.4], PAVED),
            ("Kd", "인천논현", [-22574.6, 18377.], PAVED),
            ("Kd", "소래포구", [-21634.4, 18328.1], PAVED),
            ("Kd", "남동인더스파크", [-25012.1, 17596.6], PAVED),
            ("Kd", "남동인더스파크", [-24982.6, 17549.1], PAVED),
            ("Kd", "달월", [-20535.3, 20618.5], 0.),
            ("K4", "고잔", [-13672.3, 27667.2], PAVED),
            ("Kf", "별내", [13129.2, -8548.1], COURT),
        ] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let y = floor(&c, at[0], at[1], 5.);
                assert!(js::abs(y - 5. - lift) < 0.001, "{station} {dir}: {}", y - 5.);
            }
        }
    }
    /// The granite of Sindundoyechon lies about 4.4 m above the rail.
    #[test]
    fn the_granite_is_the_floor_where_it_is_above_the_land() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "Kh", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.name == "신둔도예촌").unwrap();
            let above = floor(&c, 37733.8, 27805.9, 5.) - c.frame(st.d).y;
            assert!(js::abs(above - 4.4) < 0.3, "{dir}: {above}");
            assert_eq!(floor(&c, 37733.8, 27805.9, 500.), 500.);
            // The map and the bowls stand past its edge towards the road.
            let things: Vec<_> = grounds().into_iter().filter(|(station, _)| *station == "신둔도예촌").collect();
            assert_eq!(things.len(), 5);
            for [x, z] in things.into_iter().flat_map(|(_, ground)| ground) {
                assert_eq!(floor(&c, x, z, 5.), 5., "{dir}: {x} {z}");
            }
        }
    }
    /// The cycles of Yeongdeungpo stand on the slab before the front, and the
    /// street beyond it stays as it is.
    #[test]
    fn the_slab_of_yeongdeungpo_is_the_floor_of_the_plaza() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K1", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.name == "영등포").unwrap();
            let y = c.frame(st.d).y;
            for [x, z] in [[-6285.3, 5529.3], [-6289.8, 5524.7]] {
                assert!(js::abs(floor(&c, x, z, y - 0.7) - y + 0.545) < 0.001, "{dir}: {x} {z}");
            }
            assert_eq!(floor(&c, -6291.5, 5516.3, y - 0.7), y - 0.7);
        }
    }
}
