//! Keeps the cars, the scooters and what stands on a square out of each other.
//! Their places come from rules in the files, and the rules do not know each
//! other.
use super::data::{Plot, Thing};
use crate::js;

/// Things that touch by less than this are left alone.
const TOUCH: f64 = 0.05;
/// Half the length and half the width of a standing car.
const CAR: [f64; 2] = [2.25, 0.9];

/// The outline of a thing: its middle, the direction of its length and half
/// its length and width.
#[derive(Clone, Copy, Debug)]
pub struct Outline {
    pub at: [f64; 2],
    pub angle: f64,
    pub half: [f64; 2],
}
impl Outline {
    pub fn car([x, z, angle]: [f64; 3]) -> Self {
        Self { at: [x, z], angle, half: CAR }
    }
    fn post(x: f64, z: f64) -> Self {
        Self { at: [x, z], angle: 0., half: [0.17; 2] }
    }
    /// Whether two outlines cover the same ground.
    pub fn meets(&self, other: &Self) -> bool {
        let reach = |o: &Self, a: f64| o.half[0] * js::abs(js::cos(o.angle - a)) + o.half[1] * js::abs(js::sin(o.angle - a));
        [self.angle, self.angle + js::PI / 2., other.angle, other.angle + js::PI / 2.].into_iter().all(|a| {
            let apart = (self.at[0] - other.at[0]) * js::cos(a) + (self.at[1] - other.at[1]) * js::sin(a);
            reach(self, a) + reach(other, a) - js::abs(apart) > TOUCH
        })
    }
}

/// The cars of a tile that leave the poles and the cars before them alone.
pub fn cars(plot: &Plot) -> Vec<([f64; 3], u8)> {
    let mut stood: Vec<Outline> = plot.poles.iter().map(|p| Outline::post(p[0], p[1])).collect();
    let mut out = vec![];
    for &(place, n) in &plot.cars {
        let car = Outline::car(place);
        if stood.iter().all(|o| !o.meets(&car)) {
            stood.push(car);
            out.push((place, n));
        }
    }
    out
}

/// Whether a tree or a lamp of a square would stand in a kiosk.
pub fn in_kiosk(plot: &Plot, x: f64, z: f64) -> bool {
    let kiosks = plot.things.iter().filter(|t| t.1 == Thing::Kiosk);
    kiosks.map(|&([u, v, angle], _)| Outline { at: [u, v], angle, half: [1.5, 1.15] }).any(|k| k.meets(&Outline::post(x, z)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_meet_where_they_cover_each_other() {
        let car = |x: f64, z: f64, angle: f64| Outline::car([x, z, angle]);
        assert!(car(0., 0., 0.).meets(&car(1.7, 0., 0.)));
        // Side by side, and nose to tail.
        assert!(!car(0., 0., 0.).meets(&car(0., 1.8, 0.)));
        assert!(!car(0., 0., 0.).meets(&car(4.5, 0., 0.)));
        // Across the nose of the other.
        assert!(car(0., 0., 0.).meets(&car(3., 0., js::PI / 2.)));
        assert!(!car(0., 0., 0.).meets(&car(3.2, 0., js::PI / 2.)));
    }
    #[test]
    fn a_car_leaves_the_pole_and_the_first_car_alone() {
        let plot = Plot {
            poles: vec![[0., 0., 0.]],
            cars: vec![([1., 0., 0.], 0), ([10., 0., 0.], 1), ([11., 0.5, 0.], 2), ([10., 2.5, 0.], 3)],
            things: vec![([30., 0., 0.], Thing::Kiosk)],
            ..Plot::default()
        };
        assert_eq!(cars(&plot).iter().map(|c| c.1).collect::<Vec<_>>(), [1, 3]);
        assert!(in_kiosk(&plot, 31., 0.5) && !in_kiosk(&plot, 32., 0.));
    }
}
