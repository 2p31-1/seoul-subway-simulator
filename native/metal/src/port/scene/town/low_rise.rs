//! Close models for the low houses of a quarter that are seen from a train.
//! The models take rectangles on nearly level ground. Everything else keeps
//! the walls of `SeoulBlocks::building` and the roof of `homes::finish`.
use super::data::{Cover, Home, Kind, Plot};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::props::low_rise_kr::{self, Kind as Form};
use crate::scene::seoul_facades::SeoulBlock;

/// How far from a track a house still takes a close model.
const SEEN: f64 = 110.;
/// The most the ground may fall under a house. A plinth fills it.
const FALL: f64 = 0.7;

/// The lanes of a tile, each with its box.
pub struct Lanes<'a>(Vec<([f64; 4], &'a [Vec<[f64; 2]>])>);
impl<'a> Lanes<'a> {
    pub fn of(plot: &'a Plot) -> Self {
        let lanes = plot.covers.iter().filter(|c| c.0 == Cover::Alley && !c.2.is_empty());
        Self(
            lanes
                .map(|(_, _, rings)| {
                    let span = |k: usize| {
                        let along = || rings[0].iter().map(move |p| p[k]);
                        [js::min_of(along()), js::max_of(along())]
                    };
                    let ([a, u], [b, v]) = (span(0), span(1));
                    ([a, b, u, v], &rings[..])
                })
                .collect(),
        )
    }
    fn hold(&self, x: f64, z: f64) -> bool {
        self.0.iter().any(|([a, b, u, v], rings)| {
            // Holes flip the answer back.
            x >= *a && x <= *u && z >= *b && z <= *v && rings.iter().filter(|r| within(r, x, z)).count() % 2 == 1
        })
    }
}
/// Whether a ring goes round a point.
fn within(ring: &[[f64; 2]], x: f64, z: f64) -> bool {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).filter(|(p, q)| (p[1] > z) != (q[1] > z) && x < p[0] + (q[0] - p[0]) * (z - p[1]) / (q[1] - p[1])).count() % 2 == 1
}

/// The side that faces the nearest street or lane, as quarter turns from +L
/// towards +W. Without one within 8 m the number of the house decides.
fn front(b: &Batch, row: &SeoulBlock, lanes: &Lanes, seed: u32) -> usize {
    let (c, s) = (js::cos(row.yaw * 0.001), js::sin(row.yaw * 0.001));
    for out in [1.5, 3., 5., 8.] {
        for turn in 0..4 {
            let (dx, dz, half) = [(-s, c, row.l), (c, s, row.w), (s, -c, row.l), (-c, -s, row.w)][turn];
            let (x, z) = (row.x + dx * (half / 2. + out), row.z + dz * (half / 2. + out));
            if b.on_street(x, z, 0.) || lanes.hold(x, z) {
                return turn;
            }
        }
    }
    seed as usize % 4
}

/// Draws a house as a close model. False leaves it to the plain walls.
pub fn draw(b: &Batch, home: &Home, land: &dyn Land, lanes: &Lanes) -> bool {
    let SeoulBlock { x, z, w, l, yaw, h, floors, .. } = home.row;
    if home.row.outline.is_some() || !land.on_track(x, z, SEEN * 2., SEEN * 2., 0.) {
        return false;
    }
    let seed = ((x * 20.).round() as i64 * 7919 + (z * 20.).round() as i64 * 104729).rem_euclid(1 << 20) as u32;
    let form = match home.kind {
        // Parking under the house came with the cars of the nineties and
        // needs a wide lot. The share is an estimate.
        Kind::Villa if floors >= 3. && js::min(w, l) >= 8. && seed / 3 % 100 < 45 => Form::Pilotis,
        Kind::Villa => Form::Brick,
        Kind::Shop => Form::Shop,
        // The models have flat roofs. The rest keep the ridges of `homes::finish`.
        Kind::House if seed / 7 % 100 < 60 => Form::House,
        _ => return false,
    };
    let angle = yaw * 0.001;
    let (c, s) = (js::cos(angle), js::sin(angle));
    let grade = |i: f64, j: f64| land.ground(x + (c * i * w - s * j * l) / 2., z + (s * i * w + c * j * l) / 2.);
    let levels = [grade(0., 0.), grade(-1., -1.), grade(1., -1.), grade(1., 1.), grade(-1., 1.)];
    let (low, high) = (js::min_of(levels), js::max_of(levels));
    if high - low > FALL {
        return false;
    }
    let turn = front(b, &home.row, lanes, seed);
    let (width, depth) = if turn % 2 == 0 { (w, l) } else { (l, w) };
    let foot = v3(x, high + 0.04, z);
    // The roof stays where the records have it unless the storeys get too low.
    let height = js::max(land.ground(x, z) + h - foot.y, 2.46 * floors);
    if low_rise_kr::model(b, foot, turn as f64 * js::PI / 2. - angle, form, width, depth, floors as usize, height, seed).is_none() {
        return false;
    }
    // The model stands on a level floor, the lot may slope.
    b.block(Mat::CEMENT, x, (low - 0.3 + foot.y) / 2., z, w - 0.1, foot.y - low + 0.3, l - 0.1, 0xa7a49b, -angle);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hole_is_outside_its_ring() {
        let square = |a: f64| vec![[-a, -a], [a, -a], [a, a], [-a, a]];
        let rings = [square(5.), square(2.)];
        let lanes = Lanes(vec![([-5., -5., 5., 5.], &rings)]);
        assert!(lanes.hold(3., 3.) && lanes.hold(-4., 0.));
        assert!(!lanes.hold(0., 1.) && !lanes.hold(6., 0.));
    }
}
