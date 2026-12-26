//! The light of the fittings over a platform in the open at night on the people
//! below them. The scene has only a few real lamps, which stay near the eye,
//! so faces further along were black under a lit roof. Here everybody gets the
//! light of the fittings that the model of the station really has.
use super::rig::{V3, add, dot, scale, sub};
use crate::lines::smoothstep;

/// Fittings of a station in the world, with how much light each sends down.
#[derive(Clone, Debug, Default)]
pub struct Fittings {
    list: Vec<(V3, f64)>,
    /// How high the platform lies: a lamp shines on those who stand there.
    floor: f64,
}
/// What falls on somebody.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glow {
    /// Towards the light, as long as it is strong.
    pub light: V3,
    /// 1 where these lamps take the place of those that stay near the eye.
    pub share: f64,
}
/// How strong the light is in the middle of a platform, where that in a car is
/// 2.8 (`rider.rs`). Platforms in the open are darker than the
/// cars in the night photographs. An estimate.
const USUAL: f64 = 1.8;
/// Faces are this high.
const FACE: f64 = 1.5;
/// Beyond so many metres nothing of a lamp is left to see.
const REACH: f64 = 14.;
/// The light thrown back by the floor and the roof: how strong it is beside the direct one, and how
/// widely it is spread, in square metres. Between lamps far from each other this is most of what
/// there is. Both are estimates by eye, after the floor of the same platforms.
const BACK: f64 = 5.;
const SPREAD: f64 = 20.;

impl Fittings {
    /// From the middle of each fitting and its area. Small lamps are often
    /// modelled larger or smaller than they are, so what counts is where they
    /// are: together they are as bright as platforms usually are.
    pub fn new(all: &[[f64; 4]], floor: f64) -> Self {
        let over = all.iter().filter(|l| (2.1..9.5).contains(&(l[1] - floor)));
        let mut out = Self { list: over.map(|l| ([l[0], l[1], l[2]], l[3].clamp(0.02, 0.6))).collect(), floor };
        let mut below: Vec<f64> = out.list.iter().map(|(p, _)| out.sum([p[0], floor + FACE, p[2]])).map(|l| dot(l, l).sqrt()).collect();
        if !below.is_empty() {
            below.sort_by(f64::total_cmp);
            let usual = below[below.len() / 2];
            out.list.iter_mut().for_each(|l| l.1 *= USUAL / usual);
        }
        out
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    fn sum(&self, face: V3) -> V3 {
        let (mut to, mut strength) = ([0.; 3], 0.);
        for (p, power) in &self.list {
            let way = sub(*p, face);
            let far = dot(way, way);
            if way[1] <= 0.1 || far > REACH * REACH {
                continue;
            }
            // Flat fittings shine down, less and less to the side. No lamp is a point.
            // What the floor and the roof throw back is spread further along.
            let fall = way[1] / far.sqrt() / (far + 0.5) + BACK / (far + SPREAD);
            let fall = fall * power * (1. - smoothstep(0.7 * REACH, REACH, far.sqrt()));
            to = add(to, scale(way, fall / far.sqrt()));
            strength += fall;
        }
        // Lamps on both sides of somebody add up, they do not cancel out.
        let long = dot(to, to).sqrt();
        if long > 0. { scale(to, strength / long) } else { to }
    }
    /// On somebody with the feet `at` a place, when the lamps are on by `lit`.
    pub fn on(&self, at: V3, lit: f64) -> Glow {
        // Upstairs and in the street other lamps count.
        let share = lit * (1. - smoothstep(0.6, 1.8, (at[1] - self.floor).abs()));
        if share <= 0. || self.is_empty() {
            return Glow::default();
        }
        Glow { light: scale(self.sum(add(at, [0., FACE, 0.])), share), share }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_lit_below_the_lamps_and_not_past_the_last() {
        let row: Vec<[f64; 4]> = (0..12).map(|i| [0., 4.2, 6. * f64::from(i), 0.24]).collect();
        let f = Fittings::new(&row, 1.1);
        let at = |x: f64, z: f64| f.on([x, 1.1, z], 1.);
        let strong = |g: Glow| dot(g.light, g.light).sqrt();
        for z in 1..11 {
            assert!((0.9..=2.1).contains(&strong(at(1., 6.3 * f64::from(z)))), "{z}: {:?}", at(1., 6.3 * f64::from(z)));
        }
        assert!(at(3., 30.).light[0] < 0. && at(3., 30.).light[1] > 0.);
        assert!(strong(at(0., 74.)) < 0.35 && strong(at(0., 80.)) == 0. && at(0., 80.).share == 1.);
        // By day, in the hall above and without any lamp nothing changes.
        assert_eq!(f.on([0., 1.1, 6.], 0.), Glow::default());
        assert_eq!(f.on([0., 6., 6.], 1.), Glow::default());
        assert_eq!(Fittings::default().on([0., 1.1, 6.], 1.), Glow::default());
    }
}
