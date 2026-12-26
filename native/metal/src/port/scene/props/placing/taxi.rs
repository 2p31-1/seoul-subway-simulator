//! Taxi stands before stations on the surface: a shelter, a post with a board,
//! or cabs in a bay of their own. Each place is a taxi stand of OpenStreetMap,
//! moved off the carriageway where the road here is wider, and a photograph of
//! the station shows cabs or a shelter there. The boards carry a generic sign,
//! no name and no number. Chuncheon has its own (`chuncheon.rs`), and so have
//! the squares of `town::square`.
use super::super::forecourt_transit::{TaxiRank, taxi_rank};
use super::sites::WITH_STREETS;
use super::yanghwa::limited;
use super::*;
use crate::geom::Matrix4;
use crate::scene::land::Land;
use crate::scene::props::road_cars::street::standing;
use crate::scene::road_models::{FLEET, RoadVehicle, fleet_material};
use crate::scene::stations::lot::{BLACKTOP, Lot};
use crate::scene::subway_entrances::{Entry, entrances as every_exit};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Shelter,
    Post,
    /// Cabs of these colours nose to tail, on asphalt behind the pavement.
    Bay(&'static [u32]),
}
struct Stand {
    station: &'static str,
    /// Its middle on the map.
    at: [f64; 2],
    /// The way to the road.
    yaw: f64,
    kind: Kind,
}
static STANDS: &[Stand] = &[
    // On the long island beside the road, with cabs along it (#42459).
    Stand { station: "검암", at: [-26885.4, -276.9], yaw: 0., kind: Kind::Shelter },
    // On the south square, with a white cab behind it (#34226). The loop of the
    // square is not drawn here, so no cab stands there.
    Stand { station: "부천", at: [-17293.8, 9139.4], yaw: -0.13, kind: Kind::Shelter },
    // A row of cabs beside the name pillar (#37222). The board is an estimate.
    Stand { station: "가평", at: [47132.41, -27484.14], yaw: 0.65, kind: Kind::Post },
    // Cabs behind the name pillar (#37244). The board is an estimate.
    Stand { station: "청평", at: [39627.22, -18869.43], yaw: -2.661, kind: Kind::Post },
    // Cabs along the edge of the square (#26995). The board is an estimate.
    Stand { station: "안양", at: [-4892.28, 18319.1], yaw: -0.871, kind: Kind::Post },
    // A round board at the rail between the square and its loop (#27004). The
    // map has the stand across the lane, so the post is moved to the walk.
    Stand { station: "천안", at: [14999.45, 83964.7], yaw: 1.13, kind: Kind::Post },
    // Two pale cabs before the house (#24954), in the bay of the map.
    Stand { station: "봉명", at: [13920.54, 84934.5], yaw: 0.5743, kind: Kind::Bay(&[0xe6e7e5, 0xc4c8ca]) },
];
/// From one cab to the next, and the asphalt over the ground.
const PITCH: f64 = 8.;
const LIFT: f64 = 0.09;
/// How far off the cabs still show.
const FAR: f64 = 300.;

impl Stand {
    /// Half its length along the road and half its depth.
    fn half(&self) -> [f64; 2] {
        match self.kind {
            Kind::Shelter => [1.8, 1.05],
            Kind::Post => [0.2, 0.13],
            Kind::Bay(_) => [15., 1.95],
        }
    }
    /// `u` metres along the road and `v` towards it.
    fn point(&self, u: f64, v: f64) -> [f64; 2] {
        let (s, c) = js::sin_cos(self.yaw);
        [self.at[0] + c * u + s * v, self.at[1] - s * u + c * v]
    }
    /// Its ground, with a step of a metre at most.
    fn ground(&self) -> impl Iterator<Item = [f64; 2]> {
        let [half, deep] = self.half();
        let n = js::ceil(half);
        js::through(-n, n, 1.).flat_map(move |i| [-1., 0., 1.].map(|j| self.point(i / n * half, j * deep)))
    }
    fn free(&self, land: &dyn Land) -> bool {
        self.ground().all(|[x, z]| {
            land.rail_pier_clear(x, z, 0.05, false)
                && !land.water(x, z)
                && !land.on_track(x, z, 0.5, 0.5, 0.)
                && !at_entrance(x, z, 0.2)
                && !land.tactile(x, z, 0.1)
                && land.roof_at(x, z) == f64::NEG_INFINITY
        })
    }
    fn draw(&self, b: &Batch, land: &dyn Land) {
        let [x, z] = self.at;
        let paved = land.paving(x, z);
        let p = v3(x, if paved.is_finite() { paved } else { land.ground(x, z) }, z);
        match self.kind {
            Kind::Shelter => add_detail(b, p, "Taxi stand", |b, lod: Lod| {
                taxi_rank(b, p, self.yaw, seed(p), lod, TaxiRank::Shelter);
            }),
            Kind::Post => add_open(b, p, "Taxi stand", |b, lod: Lod| {
                taxi_rank(b, p, self.yaw, seed(p), lod, TaxiRank::Post);
            }),
            Kind::Bay(cabs) => limited(b, p, FAR, |b| self.bay(b, land, cabs)),
        }
    }
    fn bay(&self, b: &Batch, land: &dyn Land, cabs: &[u32]) {
        let Some(lot) = Lot::new(b) else { return };
        let [half, deep] = self.half();
        lot.patch(BLACKTOP, &[self.point(-half, -deep), self.point(-half, deep), self.point(half, deep), self.point(half, -deep)], LIFT);
        fleet_material(&b.kit);
        // Traffic keeps right, so the bay lies on the right of the cabs.
        let yaw = self.yaw - js::PI / 2.;
        for (i, color) in cabs.iter().enumerate() {
            let p = self.point((i as f64 - (cabs.len() - 1) as f64 / 2.) * PITCH, 0.);
            let ground = |x: f64, z: f64| land.ground(p[0] + x, p[1] + z);
            let [gx, gz] = [(1., 0.), (0., 1.)].map(|(x, z)| (ground(x, z) - ground(-x, -z)) / 2.);
            // Upright, with the wheels on the slope, as `road_traffic::park_on` does.
            let ((s, c), y) = (js::sin_cos(yaw), ground(0., 0.) + LIFT);
            let mut m = Matrix4::new();
            m.set([c, 0., s, p[0], c * gx - s * gz, 1., s * gx + c * gz, y, -s, 0., c, p[1], 0., 0., 0., 1.]);
            b.add(standing(RoadVehicle::Taxi), FLEET, &m, *color);
        }
    }
}

/// The stand of a station comes with the first of its exits.
pub(super) fn stands(b: &Batch, land: &dyn Land, e: &Entry) {
    if !WITH_STREETS || !every_exit().find(|o| o.station == e.station).is_some_and(|o| std::ptr::eq(o, e)) {
        return;
    }
    for stand in STANDS.iter().filter(|s| s.station == e.station && s.free(land)) {
        stand.draw(b, land);
    }
}
/// The ground of every stand, as `forecourt::grounds` has it.
#[cfg(test)]
pub(super) fn grounds() -> impl Iterator<Item = (&'static str, Vec<[f64; 2]>)> {
    STANDS.iter().filter(|_| WITH_STREETS).map(|s| (s.station, s.ground().collect()))
}
/// The stands of the stations asked for, and whether they are drawn on this land.
#[cfg(test)]
pub(super) fn kept(land: &dyn Land, asked: impl Fn(&str) -> bool) -> impl Iterator<Item = (&'static str, bool)> {
    STANDS.iter().filter(move |s| WITH_STREETS && asked(s.station)).map(move |s| (s.station, s.free(land)))
}
/// Whether something of this radius would stand in or against a stand.
pub(super) fn at_stand(x: f64, z: f64, radius: f64) -> bool {
    WITH_STREETS
        && STANDS.iter().any(|s| {
            let ([half, deep], (dx, dz)) = (s.half(), (x - s.at[0], z - s.at[1]));
            let reach = half + deep + radius;
            if js::abs(dx) > reach || js::abs(dz) > reach {
                return false;
            }
            let (sin, cos) = js::sin_cos(s.yaw);
            js::abs(cos * dx - sin * dz) < half + radius && js::abs(sin * dx + cos * dz) < deep + radius
        })
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::flat;
    use super::*;
    use crate::model::Shape;
    use crate::scene::land::Surface;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::verge::set_verge_land;

    /// Level ground, with a road or a tactile strip over all of it.
    struct Street {
        road: bool,
        strip: bool,
    }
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
            !self.road
        }
        fn tactile(&self, _: f64, _: f64, _: f64) -> bool {
            self.strip
        }
    }

    /// Each station gets its stand once. Nothing stands on a road or a strip.
    #[test]
    fn stands_come_once_and_leave_the_road_free() {
        for s in STANDS {
            for (road, strip) in [(false, false), (true, false), (false, true)] {
                let b = batch();
                set_verge_land(&b.course, flat(5., 9.));
                for e in every_exit().filter(|e| e.station == s.station) {
                    stands(&b, &Street { road, strip }, e);
                }
                let draws = b.finish().draws;
                if road || strip || !WITH_STREETS {
                    assert!(draws.is_empty(), "{}", s.station);
                    continue;
                }
                let near = || draws.iter().filter(|d| d.range.is_some_and(|r| r.near == 0.));
                let count: usize = near()
                    .map(|d| {
                        let Shape::Standard(g) = &d.shape else { panic!("a mesh of its own") };
                        g.triangles() * d.instances.len().max(1)
                    })
                    .sum();
                assert!(count > 0 && count <= 39_000, "{}: {count}", s.station);
                let cabs: usize = near().filter(|d| d.material == FLEET).map(|d| d.instances.len()).sum();
                assert_eq!(cabs, if let Kind::Bay(list) = s.kind { list.len() } else { 0 });
            }
        }
    }

    /// The cabs and the shelters have the ground to themselves.
    #[test]
    fn the_ground_of_a_stand_is_taken() {
        for s in STANDS {
            let [half, deep] = s.half();
            for (u, v) in [(0., 0.), (half, deep), (-half, deep), (half, -deep), (-half, -deep)] {
                let [x, z] = s.point(u * 0.99, v * 0.99);
                assert_eq!(at_stand(x, z, 0.), WITH_STREETS, "{} {u} {v}", s.station);
            }
            let [x, z] = s.point(half + 0.6, 0.);
            assert!(!at_stand(x, z, 0.5));
        }
    }
}
