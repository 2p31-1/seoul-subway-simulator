//! A square in front of a station climbs to the pavement of its street. The
//! streets keep to the high side of the land, so their pavements can lie a
//! metre above it. Without this a bank of earth stands between the two.
use super::data::{Cover, Plot, Thing};
use super::ground::{Point, taxi_bay, within};
use crate::js;
use crate::scene::land::{Cell, Land, SideTrack, Surface};
use crate::scene::subway_entrances::Entry;

/// Rise over run. Ramps for wheelchairs may be this steep in Korea.
const SLOPE: f64 = 1. / 12.;
/// Up to the first level the square meets the pavement, from the second on
/// the pavement keeps its retaining wall.
const DROP: [f64; 2] = [1.8, 2.4];
/// The square is laid this far above the land it asks for.
const RISE: f64 = 0.12;

/// The land with the square on it. Everything else answers as before.
pub struct Raised<'a> {
    pub land: &'a dyn Land,
    /// The outer edges of the pavements and the drop from both ends.
    edges: Vec<(SideTrack, [f64; 2])>,
}
impl<'a> Raised<'a> {
    pub fn new(land: &'a dyn Land, plot: &Plot) -> Self {
        let rings = plot.covers.iter().filter(|c| c.0 == Cover::Plaza).flat_map(|c| &c.2[0]).copied();
        let cabs = plot.things.iter().filter(|t| t.1 == Thing::Taxi).map(|t| [t.0[0], t.0[1]]);
        let mut area = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for [x, z] in rings.chain(cabs) {
            area = [js::min(area[0], x), js::min(area[1], z), js::max(area[2], x), js::max(area[3], z)];
        }
        if area[0] > area[2] {
            return Self { land, edges: vec![] };
        }
        let reach = DROP[1] / SLOPE;
        let [x, z, u, v] = area;
        let edges = land.pavement_edges([x - reach, z - reach, u + reach, v + reach]);
        let drop = |e: &SideTrack| [e.y - land.ground(e.x, e.z), e.h - land.ground(e.u, e.v)];
        let edges = edges.into_iter().map(|e| (e, drop(&e))).filter(|(_, d)| js::max(d[0], d[1]) > 0.02).collect();
        Self { land, edges }
    }
    pub fn any(&self) -> bool {
        !self.edges.is_empty()
    }
}
/// The ground of the squares and taxi bays of this tile at a place on one of them.
/// None beside them, where the land itself is the ground.
pub fn level(land: &dyn Land, plot: &Plot, at: Point) -> Option<f64> {
    let lifted = |(cover, _, rings): &(Cover, u8, Vec<Vec<Point>>)| {
        (*cover == Cover::Plaza || *cover == Cover::Parking && taxi_bay(plot, &rings[0])) && within(rings, at)
    };
    plot.covers.iter().any(lifted).then(|| Raised::new(land, plot).ground(at[0], at[1]))
}
impl Surface for Raised<'_> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        let ground = self.land.ground(x, z);
        self.edges.iter().fold(ground, |top, (e, drop)| {
            let (dx, dz) = (e.u - e.x, e.v - e.z);
            let t = (((x - e.x) * dx + (z - e.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            let away = js::hypot(&[x - e.x - dx * t, z - e.z - dz * t]);
            let drop = drop[0] + (drop[1] - drop[0]) * t;
            // Land that falls faster than the ramp takes the square down with it.
            let level = js::min(e.y + (e.h - e.y) * t, ground + drop) - RISE - away * SLOPE;
            if level <= top {
                return top;
            }
            let part = ((DROP[1] - drop) / (DROP[1] - DROP[0])).clamp(0., 1.);
            js::max(top, ground + (level - ground) * part)
        })
    }
}
impl Land for Raised<'_> {
    fn road_base(&self, x: f64, z: f64) -> f64 {
        self.land.road_base(x, z)
    }
    fn water(&self, x: f64, z: f64) -> bool {
        self.land.water(x, z)
    }
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
        self.land.on_track(x, z, w, l, angle)
    }
    fn planting_clear(&self, x: f64, z: f64, width: f64) -> bool {
        self.land.planting_clear(x, z, width)
    }
    fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
        self.land.rail_pier_clear(x, z, radius, ignore_paths)
    }
    fn roof_at(&self, x: f64, z: f64) -> f64 {
        self.land.roof_at(x, z)
    }
    fn paving(&self, x: f64, z: f64) -> f64 {
        self.land.paving(x, z)
    }
    fn rounded_off(&self, x: f64, z: f64) -> bool {
        self.land.rounded_off(x, z)
    }
    fn dug_to(&self, e: &crate::scene::subway_entrances::Entry) -> Option<f64> {
        self.land.dug_to(e)
    }
    fn pavement_edges(&self, area: [f64; 4]) -> Vec<SideTrack> {
        self.land.pavement_edges(area)
    }
    fn dug(&self, e: &Entry) -> bool {
        self.land.dug(e)
    }
    fn background_tracks(&self, cell: Cell) -> Vec<SideTrack> {
        self.land.background_tracks(cell)
    }
    fn background_towers(&self, cell: Cell) -> &[[f64; 6]] {
        self.land.background_towers(cell)
    }
    fn hollow(&self, x: f64, z: f64) -> bool {
        self.land.hollow(x, z)
    }
    fn sunken(&self, x: f64, z: f64) -> bool {
        self.land.sunken(x, z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Hill(Vec<SideTrack>);
    impl Surface for Hill {
        fn ground(&self, _: f64, _: f64) -> f64 {
            10.
        }
    }
    impl Land for Hill {
        fn pavement_edges(&self, _: [f64; 4]) -> Vec<SideTrack> {
            self.0.clone()
        }
    }
    fn plot() -> Plot {
        let ring = vec![[0., 0.], [40., 0.], [40., 40.], [0., 40.]];
        Plot { covers: vec![(Cover::Plaza, 3, vec![ring])], ..Plot::default() }
    }

    #[test]
    fn a_square_meets_the_pavement_and_runs_out_on_the_land() {
        let hill = Hill(vec![SideTrack { x: 0., z: 0., u: 40., v: 0., y: 11., h: 10.6 }]);
        let raised = Raised::new(&hill, &plot());
        assert!((raised.ground(0., 0.) + RISE - 11.).abs() < 0.01);
        assert!((raised.ground(40., 0.) + RISE - 10.6).abs() < 0.01);
        assert_eq!(raised.ground(20., 14.), 10.);
        for i in 0..400 {
            let z = i as f64 * 0.05;
            let step = raised.ground(20., z) - raised.ground(20., z + 0.05);
            assert!((-1e-9..=0.05 * SLOPE + 1e-9).contains(&step), "{z}: {step}");
        }
    }
    /// Things on a square stand on the ground it is drawn on.
    #[test]
    fn the_level_of_a_square_is_the_one_it_is_drawn_at() {
        let hill = Hill(vec![SideTrack { x: 0., z: 0., u: 40., v: 0., y: 11., h: 10.6 }]);
        let raised = Raised::new(&hill, &plot());
        for [x, z] in [[1., 1.], [20., 3.], [39., 8.], [20., 30.]] {
            assert_eq!(level(&hill, &plot(), [x, z]), Some(raised.ground(x, z)), "{x} {z}");
        }
        assert!(level(&hill, &plot(), [1., 1.]).unwrap() > 10.5);
        assert_eq!(level(&hill, &plot(), [20., -1.]), None);
    }

    /// Land that falls away from the pavement at one in five.
    struct Bank;
    impl Surface for Bank {
        fn ground(&self, _: f64, z: f64) -> f64 {
            10. - z * 0.2
        }
    }
    impl Land for Bank {
        fn pavement_edges(&self, _: [f64; 4]) -> Vec<SideTrack> {
            vec![SideTrack { x: 0., z: 0., u: 40., v: 0., y: 10.5, h: 10.5 }]
        }
    }
    #[test]
    fn a_square_below_a_steep_street_is_not_lifted_off_the_land() {
        let raised = Raised::new(&Bank, &plot());
        assert!((raised.ground(20., 0.) + RISE - 10.5).abs() < 1e-9);
        for i in 0..400 {
            let z = i as f64 * 0.1;
            let lift = raised.ground(20., z) - Bank.ground(20., z);
            assert!((-1e-9..=0.5 - RISE + 1e-9).contains(&lift), "{z}: {lift}");
            assert!(z < 4.6 || lift < 1e-9, "{z}: {lift}");
        }
    }
    #[test]
    fn high_and_low_pavements_leave_the_square_alone() {
        for level in [9.5, 10., 12.5] {
            let hill = Hill(vec![SideTrack { x: 0., z: 0., u: 40., v: 0., y: level, h: level }]);
            assert_eq!(Raised::new(&hill, &plot()).ground(20., 0.), 10., "{level}");
        }
    }
}
