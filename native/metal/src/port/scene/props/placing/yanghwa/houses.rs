//! The red kiosk and the pavilion on posts beyond the park road, north of the
//! car park (#c4115). Their places come from the angles in that one frame and
//! the height of the rails, so they may be some 10 m off. Sizes are estimates.
use super::*;

/// The kiosk, a box across its far end, and the pavilion: middle, and half
/// their size away from the railway and along it.
const KIOSK: [[f64; 2]; 2] = [[0., 41.], [4., 1.25]];
const CROSS: [[f64; 2]; 2] = [[5.4, 42.6], [1.25, 3.]];
const DECK: [[f64; 2]; 2] = [[2., 55.], [4.6, 7.]];
const ROOM: [f64; 2] = [2.2, 5.];
/// Floor of the pavilion over the ground, and its ceiling over the floor.
const RAISED: f64 = 3.2;
const TALL: f64 = 2.8;

const RED: u32 = 0xa8322e;
const DARK: u32 = 0x3b434b;
const WALL: u32 = 0x59697c;
const PANE: u32 = 0x9fb0b4;
const ROOF: u32 = 0x8b857b;
const RAIL: u32 = 0xa9adad;

/// Ground of the two, in metres of the car park, where nothing may grow.
pub(super) fn covers(u: f64, v: f64) -> bool {
    [KIOSK, CROSS, DECK].iter().any(|[[a, c], [p, q]]| js::abs(u - a) < p + 1. && js::abs(v - c) < q + 1.)
}

pub(super) fn build(b: &Batch, ground: &dyn Fn(f64, f64) -> f64, free: &dyn Fn(Point, f64) -> bool) {
    let [q, r] = [at(0., 0.), at(1., 0.)];
    let yaw = js::atan2(r[0] - q[0], r[1] - q[1]);
    // The highest and the lowest ground under a footprint.
    let under = |[[u, v], [p, q]]: [[f64; 2]; 2]| {
        let level = [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (0., 0.)].map(|(s, t)| {
            let [x, z] = at(u + s * p, v + t * q);
            ground(x, z)
        });
        (level.into_iter().fold(f64::NEG_INFINITY, js::max), level.into_iter().fold(f64::INFINITY, js::min))
    };
    let clear = |[[u, v], [p, q]]: [[f64; 2]; 2]| {
        [-1., 0., 1.].into_iter().all(|s| if p > q { free(at(u + s * (p - q), v), q + 0.5) } else { free(at(u, v + s * (q - p)), p + 0.5) })
    };
    // Between two heights, by its half sizes.
    let block = |[u, v]: [f64; 2], [p, q]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        let [x, z] = at(u, v);
        b.block(Mat::PAINT, x, (low + high) / 2., z, 2. * q, high - low, 2. * p, color, yaw);
    };
    if clear(KIOSK) && clear(CROSS) {
        for [mid, half] in [KIOSK, CROSS] {
            let (top, low) = under([mid, half]);
            block(mid, half, [top + 0.1, top + 2.6], RED);
            block(mid, half.map(|w| w - 0.1), [low - 0.4, top + 0.1], 0x77756e);
        }
        // An awning at the end towards the railway.
        let [[u, v], [p, q]] = KIOSK;
        let (top, _) = under(KIOSK);
        block([u - p - 0.5, v], [0.5, q], [top + 2.2, top + 2.28], 0xd9a39c);
    }
    if !clear(DECK) {
        return;
    }
    let ([[u, v], [p, q]], (top, low)) = (DECK, under(DECK));
    let floor = top + RAISED;
    // The floor is oval: slices across it.
    let slices = 14.;
    for i in js::range(0., slices) {
        let t = (i + 0.5) / slices * 2. - 1.;
        block([u, v + t * q], [p * (1. - t * t).sqrt(), q / slices], [floor - 0.3, floor], DARK);
    }
    let rim = |i: f64, lift: f64| {
        let (s, c) = js::sin_cos(i / 24. * 2. * js::PI);
        let [x, z] = at(u + (p - 0.1) * c, v + (q - 0.1) * s);
        v3(x, floor + lift, z)
    };
    for i in js::range(0., 24.) {
        b.rod(Mat::STEEL, rim(i, 0.), rim(i, 1.1), 0.03, RAIL, 0.);
        for lift in [0.6, 1.1] {
            b.rod(Mat::STEEL, rim(i, lift), rim(i + 1., lift), 0.025, RAIL, 0.);
        }
    }
    // Below: a closed part at the south end and posts.
    block([u, v - 3.3], [ROOM[0], 1.7], [low - 0.4, floor - 0.3], WALL);
    for (s, t) in [(-1., 0.), (1., 0.), (-1., 4.6), (1., 4.6)] {
        block([u + s * (ROOM[0] - 0.2), v + t], [0.16, 0.16], [low - 0.4, floor - 0.3], RAIL);
    }
    block([u, v], ROOM, [floor, floor + TALL], WALL);
    for (t, wide, color) in [(-0.2, 1., PANE), (2., 0.9, DARK), (3.9, 0.7, PANE)] {
        for s in [-1., 1.] {
            block([u + s * ROOM[0], v + t], [0.04, wide], [floor + 0.7, floor + 2.3], color);
        }
    }
    block([u, v], [ROOM[0] + 0.7, ROOM[1] + 0.4], [floor + TALL, floor + TALL + 0.3], ROOF);
    block([u, v], [ROOM[0] + 0.7, 0.07], [floor + TALL + 0.3, floor + TALL + 0.36], 0xb3aea4);
}

#[cfg(test)]
mod tests {
    use super::super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::verge::{VergeLand, set_verge_land};

    /// Middles of all the parts on ground that falls away from the railway.
    fn parts(dir: usize, open: bool) -> Vec<[f64; 3]> {
        let c = &courses("K2")[dir];
        let slope = |x: f64, z: f64| 12. - 0.16 * local(x, z)[0];
        set_verge_land(c, VergeLand { ground: Some(Box::new(slope)), ..flat(8., 9.) });
        let b = Batch::new(c, &Surfaces::open(), "houses");
        build(&b, &slope, &|_, _| open);
        let mut out: Vec<_> = b.finish().draws.iter().flat_map(|d| &d.instances).map(|i| [0, 1, 2].map(|k| f64::from(i.columns[3][k]))).collect();
        out.sort_by(|p, q| p.partial_cmp(q).unwrap());
        out
    }
    #[test]
    fn houses_stand_off_the_road_and_the_track() {
        let list = parts(0, true);
        assert!(list.len() > 90, "{}", list.len());
        assert_eq!(list, parts(1, true));
        assert!(parts(0, false).is_empty());
        let c = &courses("K2")[0];
        let track: Vec<_> = js::range(0., c.length / 5.).map(|i| c.frame(i * 5.)).collect();
        for [x, y, z] in list {
            let [u, v] = local(x, z);
            assert!(covered(x, z) && v > LANE[1][1] + 1., "{u} {v}");
            assert!(y > 9. && y < 21., "{u} {v} {y}");
            assert!(track.iter().all(|p| js::hypot(&[p.x - x, p.z - z]) > 30.), "{u} {v}");
        }
        let [x, z] = at(DECK[0][0], DECK[0][1]);
        assert!(covered(x, z));
    }
}
