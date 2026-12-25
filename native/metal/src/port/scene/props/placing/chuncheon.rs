//! The square north of the station house at Chuncheon, between the yard and
//! Gongji-ro. The driver sees it ahead on the right at the end of the line.
//! Grey slabs lie before the house (#27075, #27076) and red blocks with pale
//! bands beside it (#25617, #23975). At the kerb is a rank of taxis with its
//! shelter (#27076, #32914). Stones stand to the right of the name pole
//! (#40346), and two pines at the south end of the house (#25617). Sizes and
//! places are estimates. The bay behind the walk is one too: in the
//! photographs the taxis wait at the kerb, where the road here has a lane.
use super::super::forecourt_transit::{TaxiRank, taxi_rank};
use super::super::form::finishes;
use super::super::weathered::OPEN;
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::yanghwa::limited;
use super::*;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::random;
use crate::scene::pine::pine;
use crate::scene::road_models::fleet_material;
use crate::scene::road_traffic::park_on;
use crate::scene::seoul_facades::FOLIAGE;
use crate::scene::stations::lot::{BLACKTOP, Lot, Point};
use crate::scene::street_finish::SIDEWALK;
use crate::scene::verge::verge_land;

/// Middle of the station house, and the way of the tracks past it northwards.
const HOUSE: Point = [65351., -35366.];
const NORTH: [f64; 2] = [0.42764, -0.90395];
/// As the forecourt of the house, which ends at `COURT`.
const LIFT: f64 = 0.09;
const COURT: [f64; 2] = [24., 17.4];
/// The road is wider before the house than beside it, and the walk takes 3 m.
/// It comes nearer towards the south.
const KERB: [f64; 2] = [20.2, 24.];
const SOUTH: f64 = 18.7;
/// Grey slabs reach to here, the red blocks to `END`, clear of the two low
/// buildings at the back.
const GREY: f64 = 32.;
const END: f64 = 72.;
const BACK: f64 = -2.4;
/// The taxis, the first one next to the shelter.
const BAY: [f64; 2] = [21.2, 24.];
const FIRST: f64 = 38.;
const PITCH: f64 = 6.1;
const CABS: f64 = 6.;
const SHELTER: Point = [36., 19.4];
const PINES: [Point; 2] = [[-33., 4.], [-39., 1.5]];
const SLABS: (Mat, u32) = (SIDEWALK, 0xcfcdc6);
const RED: (Mat, u32) = (SIDEWALK, 0xb9705c);
const BAND: (Mat, u32) = (SIDEWALK, 0xd6bd92);
/// How far off all of it is drawn.
const FAR: f64 = 420.;

/// On the map, `u` metres north of the middle of the house and `v` towards the
/// road.
fn at([u, v]: Point) -> Point {
    let [x, z] = NORTH;
    [HOUSE[0] + x * u - z * v, HOUSE[1] + z * u + x * v]
}
fn local(x: f64, z: f64) -> Point {
    let ([p, q], x, z) = (NORTH, x - HOUSE[0], z - HOUSE[1]);
    [x * p + z * q, z * p - x * q]
}
/// Ground of the square, where nothing else may grow.
pub(crate) fn chuncheon_ground(x: f64, z: f64) -> bool {
    !WEB_LOOK && WITH_STREETS && covered(x, z)
}
fn covered(x: f64, z: f64) -> bool {
    let [u, v] = local(x, z);
    u > COURT[0] && u < END + 0.5 && v > BACK - 0.5 && v < KERB[1] + 0.5 || js::abs(u) <= COURT[0] && v > COURT[1] && v < KERB[0] + 0.3
}

pub(crate) fn chuncheon_square(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS {
        square(b);
    }
}
fn square(b: &Batch) {
    let Some(land) = verge_land(&b.course) else { return };
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    let free = |[x, z]: Point, r: f64| clear(x, z, r) && !b.on_street(x, z, r * 0.4);
    let on = |p: Point, lift: f64| v3(p[0], ground(p[0], p[1]) + lift, p[1]);
    let center = on(at([30., 10.]), 0.);
    let [north, road] = [js::atan2(NORTH[0], NORTH[1]), js::atan2(-NORTH[1], NORTH[0])];
    limited(b, center, FAR, |b| {
        let Some(lot) = Lot::new(b) else { return };
        let lay = |finish: (Mat, u32), [a, z]: [f64; 2], [p, q]: [f64; 2]| lot.patch(finish, &[at([a, p]), at([z, p]), at([z, q]), at([a, q])], LIFT);
        let [half, front] = COURT;
        lot.patch(SLABS, &[at([-half, front]), at([half, front]), at([half, KERB[0]]), at([-half, SOUTH])], LIFT);
        lay(SLABS, [COURT[0], GREY], [2., KERB[0]]);
        // A pale band every eight metres, and one along the bay.
        let step = (END - GREY) / 5.;
        for i in js::range(0., 5.) {
            let u = GREY + i * step;
            lay(BAND, [u, u + 0.6], [BACK, BAY[0] - 0.6]);
            lay(RED, [u + 0.6, u + step], [BACK, BAY[0] - 0.6]);
        }
        lay(BAND, [GREY, END], [BAY[0] - 0.6, BAY[0]]);
        lay(BLACKTOP, [GREY, END], BAY);

        fleet_material(&b.kit);
        let rng = random(27076.);
        for i in js::range(0., CABS) {
            // Always the same draws from the seed, so that both ways agree.
            let color = if rng.next() < 0.7 { 0xc4c8ca } else { 0xe6e7e5 };
            let p = at([FIRST + i * PITCH, (BAY[0] + BAY[1]) / 2.]);
            if !free(p, 2.4) {
                continue;
            }
            let slope = [(1., 0.), (0., 1.)].map(|(x, z)| (ground(p[0] + x, p[1] + z) - ground(p[0] - x, p[1] - z)) / 2.);
            // Traffic keeps right, so on this side of the road it goes south.
            park_on(b, on(p, LIFT), north + js::PI, slope, color, false);
            lot.block(Mat::BASE, p, LIFT + 1.44, LIFT + 1.58, 0.42, 0.2, 0xe9d47a, north);
        }
        let p = at(SHELTER);
        if free(p, 2.4) {
            // It shows as far as the cabs.
            for (lod, band) in [(Lod::Near, [0., 25.]), (Lod::Mid, [25., FAR])] {
                ranged(b, on(p, LIFT), "Taxi stand", band, |b| {
                    taxi_rank(b, on(p, LIFT), road, 17, lod, TaxiRank::Shelter);
                });
            }
            for o in [-0.85, 0.85] {
                lot.block(Mat::BASE, at([SHELTER[0] + o, SHELTER[1]]), -0.1, 0.52, 0.42, 0.42, 0x4a4038, north);
            }
        }
        // Snow lies on them as on the paving around.
        finishes(&b.kit);
        for i in js::range(0., 5.) {
            let p = at([-9.4 + 1.8 * i, SOUTH + 0.1]);
            if free(p, 0.4) {
                lot.block(OPEN, p, -0.1, 0.55, 0.42, 0.42, 0x9a9890, north);
            }
        }
        for (i, p) in PINES.into_iter().enumerate() {
            let [x, z] = at(p);
            if b.kit.has(FOLIAGE) && free([x, z], 1.6) {
                pine(b, x, ground(x, z), z, 8.5 - i as f64, &random(25617. + i as f64));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::road_models::FLEET;
    use crate::scene::stations::lot::lot_ground;
    use crate::scene::street_finish::ASPHALT;
    use crate::scene::verge::set_verge_land;

    /// Middle and half width of the carriageway on the map, southwards.
    const ROAD: [([f64; 2], f64); 6] =
        [([-60.1, 29.6], 10.), ([-27.1, 31.6], 10.), ([2.4, 33.2], 10.), ([17.2, 33.9], 7.), ([76.6, 35.7], 7.), ([119.5, 37.5], 7.)];
    /// Metres from the near edge of the road, below zero on it.
    fn off(u: f64, v: f64) -> f64 {
        let w = ROAD.windows(2).find(|w| u >= w[0].0[0] && u <= w[1].0[0]).unwrap();
        let ([a, p], [c, q]) = (w[0].0, w[1].0);
        p + (q - p) * (u - a) / (c - a) - w[0].1 - v
    }
    /// Places of the paving and of the taxis, on open ground or with no room.
    fn built(line: &str, dir: usize, open: bool) -> [Vec<[f64; 2]>; 2] {
        let c = &courses(line)[dir];
        set_verge_land(c, flat(78., if open { 9. } else { 0. }));
        let b = Batch::new(c, &Surfaces::open(), "chuncheon");
        square(&b);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR && r.near < r.far)));
        let list = |keys: &[Mat]| {
            let near = draws.iter().filter(|d| keys.contains(&d.material) && d.range.is_some_and(|r| r.near == 0.));
            let mut out: Vec<_> = near.flat_map(|d| &d.instances).map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)).collect();
            out.sort_by(|p, q| p.partial_cmp(q).unwrap());
            out
        };
        [list(&[SIDEWALK, ASPHALT]), list(&[FLEET])]
    }
    #[test]
    fn snow_lies_on_the_stones() {
        let c = &courses("Kf")[0];
        set_verge_land(c, flat(78., 9.));
        let b = Batch::new(c, &Surfaces::open(), "chuncheon");
        square(&b);
        let stones = b.finish().draws.iter().filter(|d| d.material == OPEN).map(|d| d.instances.len()).sum::<usize>();
        assert_eq!(stones, 5);
    }
    #[test]
    fn the_square_leaves_the_road_and_the_yard_free() {
        let [paving, cabs] = built("Kf", 0, true);
        assert!(paving.len() > 200, "{}", paving.len());
        assert_eq!(cabs.len(), CABS as usize);
        // The same on the way back and for the trains from Kwangwoon University.
        assert!([("Kf", 1), ("KfG", 0), ("KfG", 1)].iter().all(|(line, dir)| built(line, *dir, true) == [paving.clone(), cabs.clone()]));
        assert!(built("Kf", 0, false)[1].is_empty());
        for (list, room) in [(&paving, 2.8), (&cabs, 3.9)] {
            for &[x, z] in list {
                let [u, v] = local(x, z);
                assert!(off(u, v) > room, "{u} {v}");
                // The low buildings at the back end at -2.8.
                assert!(v > -2.8, "{u} {v}");
            }
        }
        for (i, p) in cabs.iter().enumerate() {
            assert!(covered(p[0], p[1]));
            assert!(cabs[..i].iter().all(|q| js::hypot(&[q[0] - p[0], q[1] - p[1]]) > 5.));
        }
    }
    #[test]
    fn nothing_grows_on_the_square() {
        let spots = [([48., 10.], true), ([28., 10.], true), ([0., 19.], true), ([48., 34.], false), ([90., 10.], false), ([48., -8.], false)];
        for (p, inside) in spots {
            let [x, z] = at(p);
            let [u, v] = local(x, z);
            assert!(js::hypot(&[u - p[0], v - p[1]]) < 0.01, "{u} {v}");
            assert_eq!(covered(x, z), inside, "{p:?}");
            for line in ["Kf", "KfG"] {
                assert_eq!(lot_ground(line, x, z), chuncheon_ground(x, z));
            }
        }
    }
}
