//! The stations whose surroundings are dressed, and a quick search for the
//! nearest of them. Only stations with streets around them are
//! listed. The amounts are estimates from photographs, not counts.
use super::sites_b::STREETS;
use super::sites_l1::LINE_1;
use super::sites_more::MORE;
use super::sites_outer::OUTER;
use super::sites_gyeongui::GYEONGUI;
use super::sites_suin::SUIN;
use super::{REACH, Site, Vector3, site_of};
use crate::js;
use crate::scene::subway_entrances::entrances;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Cables, refuse, bins and posts. "Lanes not seen" means that the photographs
/// show the square or the main street only and the rest is kept low.
pub(super) static SITES: &[Site] = &[
    site_of("한양대", 0.7, 0.8, 0.15, 1.),
    site_of("용산", 0.6, 0.6, 0.4, 1.3),
    // Walls and hedges of apartments. Wheeled bins at the market.
    site_of("이촌", 0.4, 0.3, 0.5, 0.3),
    // Restaurant lanes with tangled lines.
    site_of("왕십리", 1.3, 1., 0.15, 1.3),
    site_of("청량리", 1., 1., 0.15, 1.),
    // Ironworks, not restaurants.
    site_of("신도림", 1.2, 0.3, 0., 0.8),
    site_of("상봉", 1.3, 1., 0.15, 0.6),
    // No photographs of the lanes. As at Sangbong, a little less.
    site_of("망우", 1.2, 0.8, 0.15, 0.6),
    site_of("중랑", 1.1, 0.9, 0.15, 1.),
    // Pajeon lane.
    site_of("회기", 1.4, 1.5, 0.4, 0.4),
    // Line 1, north. Black posts at the crossing, lanes not seen.
    site_of("의정부", 0.6, 0.6, 0.1, 1.2),
    // Striped sleeves on the poles, lanes not seen.
    site_of("회룡", 0.6, 0.4, 0.1, 0.6),
    // Poles with many lines beside the station.
    site_of("망월사", 0.9, 0.5, 0.1, 0.5),
    // Restaurants on the way to the mountain.
    site_of("도봉산", 0.8, 0.8, 0.15, 0.4),
    // Loaded poles at the crossroads of the main street, a market.
    site_of("도봉", 0.9, 0.6, 0.1, 0.4),
    // Lanes not seen.
    site_of("방학", 0.7, 0.5, 0.1, 0.4),
    // Market lane with poles on one side.
    site_of("창동", 1., 0.9, 0.15, 0.5),
    // Lanes with poles, scooters and boxes.
    site_of("월계", 1.1, 0.6, 0.1, 0.4),
    // No poles in the shopping street, some in the lanes. Pots at the walls.
    site_of("광운대", 0.9, 0.7, 0.1, 0.4),
    // Paved square with bars, lanes not seen.
    site_of("석계", 0.8, 0.8, 0.15, 0.4),
    site_of("신이문", 1.2, 0.8, 0.1, 0.5),
    // Brick lanes under tangled lines. The heap there was a clearance, so the
    // refuse is of the common amount.
    site_of("외대앞", 1.3, 1., 0.15, 0.3),
    // Heavy lines over the main street.
    site_of("남영", 1.1, 0.7, 0.15, 0.4),
    // Line 1, west. Poles on one side of the main street, snack lanes.
    site_of("노량진", 0.9, 1., 0.15, 1.),
    site_of("대방", 0.7, 0.6, 0.15, 0.4),
    // Lanes of brick houses with bags at the poles.
    site_of("신길", 1., 0.8, 0.1, 0.4),
    // Lanes not seen.
    site_of("영등포", 0.9, 0.8, 0.15, 0.6),
    // Wide streets, lanes not seen.
    site_of("구로", 0.6, 0.5, 0.1, 0.5),
    // Stalls and stone posts in front of the station.
    site_of("개봉", 0.9, 0.8, 0.15, 0.8),
    // Poles along the main street.
    site_of("오류동", 0.9, 0.5, 0.1, 0.3),
    // Low houses among trees.
    site_of("온수", 0.7, 0.4, 0.1, 0.3),
    // Lanes not seen.
    site_of("역곡", 0.7, 0.6, 0.15, 0.5),
    site_of("소사", 0.8, 0.5, 0.1, 0.3),
    // Lanes not seen, shops on both sides.
    site_of("부천", 0.7, 0.8, 0.15, 0.5),
    // Narrow shopping lane with transformers and tangled lines.
    site_of("중동", 1.2, 0.7, 0.15, 0.3),
    // Rebuilt square, lanes not seen.
    site_of("송내", 0.5, 0.5, 0.15, 0.5),
    // Apartments.
    site_of("부개", 0.5, 0.4, 0.1, 0.3),
    // Lanes not seen.
    site_of("부평", 0.7, 0.8, 0.15, 0.5),
    // Studded sheet on a pole. Apartments, lanes not seen.
    site_of("백운", 0.7, 0.4, 0.1, 0.3),
    // Poles with many lines at the bus stops, black posts.
    site_of("동암", 1., 0.7, 0.15, 0.8),
    site_of("간석", 0.8, 0.7, 0.15, 0.4),
    // Coils and a striped sleeve beside an exit.
    site_of("주안", 1., 0.7, 0.15, 0.4),
    // Loaded poles along the main street.
    site_of("제물포", 1.1, 0.6, 0.1, 0.5),
    // Wide new pavement with a row of posts.
    site_of("도원", 0.4, 0.3, 0.1, 0.9),
    // Lanes not seen.
    site_of("동인천", 0.6, 0.6, 0.1, 0.5),
    site_of("인천", 0.6, 0.5, 0.2, 0.4),
    // Line 1, south. Lanes of workers' houses, tangled lines and cones.
    site_of("가산디지털단지", 1.2, 0.7, 0.1, 0.6),
    // Transformers and tangled lines at the crossing.
    site_of("독산", 1.2, 0.6, 0.1, 0.5),
    // Offices and building land, no poles on the main street.
    site_of("금천구청", 0.4, 0.3, 0.1, 0.4),
    // Lanes from above only.
    site_of("석수", 0.7, 0.5, 0.1, 0.4),
    // Lanes not seen.
    site_of("관악", 0.5, 0.4, 0.1, 0.5),
    // Roundabout without poles, lanes not seen.
    site_of("안양", 0.6, 0.7, 0.15, 0.5),
    // One photograph, round posts along the shops.
    site_of("명학", 0.6, 0.6, 0.15, 0.8),
    // Two black posts at an exit. Dense low houses from above.
    site_of("금정", 1., 0.7, 0.1, 0.8),
    // One photograph of the square, lanes not seen.
    site_of("군포", 0.6, 0.5, 0.1, 0.4),
    // Poles with many lines on the square.
    site_of("의왕", 0.9, 0.5, 0.1, 0.5),
    // Stone posts and fruit boxes, old photographs.
    site_of("성균관대", 0.7, 0.6, 0.1, 0.6),
    // Lanes not seen.
    site_of("수원", 0.7, 0.8, 0.15, 0.5),
    // Line 3. Boxes and bags heaped at a sleeved pole.
    site_of("옥수", 1.1, 0.8, 0.1, 0.3),
    // Building land and new blocks, lanes not seen.
    site_of("지축", 0.3, 0.3, 0.1, 0.3),
    // Loaded pole on the main street, lanes not seen.
    site_of("원당", 0.9, 0.5, 0.15, 0.4),
    // Line 4, north. Houses under a web of lines, bags at the walls.
    site_of("불암산", 1.4, 0.8, 0.1, 0.2),
    // Market street, cones.
    site_of("상계", 1.1, 1., 0.15, 0.5),
    // No poles on the main street. Pedestrian street with round posts.
    site_of("노원", 0.7, 0.9, 0.2, 0.8),
    // Line 4, south. New towns with their lines under the ground.
    site_of("산본", 0., 0.3, 0.2, 0.6),
    site_of("수리산", 0., 0.2, 0.2, 0.2),
    site_of("대야미", 0.7, 0.3, 0.1, 0.7),
    // Lanes not seen.
    site_of("상록수", 0.4, 0.5, 0.15, 0.4),
    // Large poles on one side of the main street.
    site_of("한대앞", 0.5, 0.4, 0.1, 0.3),
    // No poles on the main street, lanes not seen.
    site_of("중앙", 0.3, 0.5, 0.2, 0.4),
    // Lines across the square, lanes not seen.
    site_of("고잔", 0.4, 0.4, 0.1, 0.3),
    // Wide streets and new blocks.
    site_of("초지", 0.2, 0.2, 0.1, 0.4),
    // Scrap yards under many lines, shops.
    site_of("안산", 0.9, 0.7, 0.15, 0.4),
    // Lanes not seen.
    site_of("정왕", 0.3, 0.6, 0.15, 0.4),
];
/// `false` leaves the stations of `sites_b` and of the lines on the surface bare, should a frame
/// take too long.
pub(super) const WITH_STREETS: bool = true;

/// The stations of all tables.
pub(super) fn listed() -> impl Iterator<Item = &'static Site> {
    SITES.iter().chain(MORE).chain(STREETS.iter().chain(LINE_1).chain(OUTER).chain(SUIN).chain(GYEONGUI).filter(|_| WITH_STREETS))
}

type Exit = ([f64; 2], &'static Site);
/// Side of the squares that share a list of exits.
const CELL: f64 = 250.;
fn cell(v: f64) -> i32 {
    js::floor(v / CELL) as i32
}

/// Under each square, the exits of the list that reach into it, in the order
/// of the file. The first one wins where two are as near.
static CELLS: LazyLock<HashMap<(i32, i32), Vec<Exit>>> = LazyLock::new(|| {
    // A metre more, against rounding at the edge.
    const ROOM: f64 = REACH + 1.;
    let mut cells = HashMap::<_, Vec<Exit>>::new();
    for e in entrances() {
        let Some(site) = listed().find(|s| s.station == e.station) else { continue };
        for i in cell(e.x - ROOM)..=cell(e.x + ROOM) {
            for j in cell(e.z - ROOM)..=cell(e.z + ROOM) {
                cells.entry((i, j)).or_default().push(([e.x, e.z], site));
            }
        }
    }
    cells
});

/// The station with the nearest exit, if the props are laid out around here.
pub(super) fn nearest(p: Vector3) -> Option<&'static Site> {
    among(CELLS.get(&(cell(p.x), cell(p.z)))?, p)
}
fn among(exits: &[Exit], p: Vector3) -> Option<&'static Site> {
    let far = |[x, z]: [f64; 2]| js::hypot(&[p.x - x, p.z - z]);
    let near = exits.iter().map(|(at, site)| (far(*at), *site)).filter(|(d, _)| *d < REACH);
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, site)| site)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use std::collections::BTreeSet;

    fn all() -> Vec<Exit> {
        entrances().filter_map(|e| Some(([e.x, e.z], listed().find(|s| s.station == e.station)?))).collect()
    }

    #[test]
    fn every_station_is_listed_once_and_has_an_exit() {
        let mut names = BTreeSet::new();
        for s in listed() {
            assert!(names.insert(s.station), "{} twice", s.station);
            assert!(entrances().any(|e| e.station == s.station), "{} has no exit", s.station);
            assert!([s.cables, s.refuse, s.posts].iter().all(|v| (0. ..=1.5).contains(v)), "{}", s.station);
            assert!((0. ..=1.).contains(&s.bins), "{}", s.station);
        }
    }

    #[test]
    fn the_squares_find_the_same_station_as_all_exits() {
        let exits = all();
        let name = |s: Option<&Site>| s.map(|s| s.station);
        let mut found = 0;
        for ([x, z], _) in &exits {
            let mut spots = vec![];
            // Around the exit, past its reach.
            for i in -8..=8 {
                for j in -8..=8 {
                    spots.push([x + f64::from(i) * 53.7, z + f64::from(j) * 53.7]);
                }
            }
            // On both sides of the reach.
            for d in [REACH - 0.001, REACH, REACH + 0.001] {
                spots.extend([[x + d, *z], [x - d, *z], [*x, z + d], [*x, z - d]]);
            }
            // The corners of the squares.
            for i in -1..=2 {
                for j in -1..=2 {
                    spots.push([f64::from(cell(*x) + i) * CELL, f64::from(cell(*z) + j) * CELL]);
                }
            }
            for [x, z] in spots {
                let p = v3(x, 0., z);
                let slow = name(among(&exits, p));
                assert_eq!(name(nearest(p)), slow, "{x:.3},{z:.3}");
                found += usize::from(slow.is_some());
            }
        }
        assert!(found > exits.len() * 50, "{found}");
        assert!(nearest(v3(1e7, 0., 1e7)).is_none());
    }

    #[test]
    fn a_square_holds_few_exits() {
        let most = CELLS.values().map(Vec::len).max().unwrap();
        assert!(most <= 16 && most * 8 < all().len(), "{most} of {}", all().len());
    }
}
