//! The paths on both banks of the Jungnangcheon where the line from
//! Kwangwoon University to Sangbong crosses it. Passengers look down on them
//! from the right windows (film DRWXtPhUCZU, #56227, #56228, #56236): in the
//! east a red cycle path behind a hedge of the expressway, in the west an
//! ochre walk beside a dark path under a row of trees. The expressways come
//! from the map. Widths and how far the paths go on are estimates.
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::*;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::random;
use crate::scene::avenue_trees::WOOD;
use crate::scene::seoul_facades::{FOLIAGE, hedge_bush, tree};
use crate::scene::stations::lot::{BLACKTOP, LINE, Lot, Path, Point, ROAD};
use crate::scene::street_finish::ASPHALT;
use crate::scene::verge::verge_land;

/// Middle of the expressway on each bank, southwards.
const EAST: [Point; 16] = [
    [8380., -3767.],
    [8372., -3755.],
    [8348., -3723.],
    [8323., -3692.],
    [8300., -3663.],
    [8278., -3634.],
    [8253., -3601.],
    [8229., -3567.],
    [8219., -3553.],
    [8214., -3541.],
    [8204., -3519.],
    [8196., -3502.],
    [8179., -3458.],
    [8174., -3439.],
    [8169., -3406.],
    [8166., -3373.],
];
const WEST: [Point; 11] = [
    [8241., -3856.],
    [8225., -3819.],
    [8214., -3798.],
    [8200., -3775.],
    [8178., -3745.],
    [8156., -3715.],
    [8128., -3677.],
    [8100., -3638.],
    [8077., -3599.],
    [8053., -3560.],
    [8037., -3526.],
];
/// Edges of the paths and the hedge to the right of those lines. The river is
/// on the right of the eastern one and on the left of the western one.
const RED: [f64; 2] = [10.2, 13.8];
const HEDGE: [f64; 2] = [7.2, 8.8];
/// Taller bushes in the middle of the hedge, one every so many metres: how far to the right,
/// their least height and what is added to it, and their width. The film shows the hedge up
/// to the edge of the expressway (#56236), which lies some metres over the paths here and hid
/// the low ones. Estimates.
const TALL: f64 = 8.2;
const EVERY: f64 = 2.2;
const BUSH: [f64; 3] = [2.7, 0.8, 2.4];
const OCHRE: [f64; 2] = [-19.4, -17.2];
const DARK: [f64; 2] = [-17.2, -14.2];
const TREES: f64 = -21.4;
const CYCLE: (Mat, u32) = (ASPHALT, 0xe0705e);
const WALK: (Mat, u32) = (ASPHALT, 0xf2cf9e);
const EDGE: u32 = 0xe3c46a;
/// The low fence between the red path and the grass by the river: how far to the right,
/// and its stretch from the north end of the line, est. The bridge crosses at 115 m, and
/// the film shows it only south of there (#56236).
const FENCE: f64 = 14.2;
const FENCED: [f64; 2] = [130., 190.];
/// How far off the whole of it, and its thin lines, are drawn.
const FAR: f64 = 420.;
const LINES: f64 = 200.;
/// Where the railway passes over.
const BRIDGE: Point = [8262., -3700.];

/// How far to the right of `line` a point lies, if it is beside it.
fn beside(line: &[Point], x: f64, z: f64) -> Option<f64> {
    let near = line.windows(2).map(|w| {
        let [[a, b], [u, v]] = [w[0], w[1]];
        let (dx, dz) = (u - a, v - b);
        let l = js::hypot(&[dx, dz]);
        let t = ((x - a) * dx + (z - b) * dz) / l;
        let over = js::max(0., js::max(-t, t - l));
        let q = ((z - b) * dx - (x - a) * dz) / l;
        (js::hypot(&[over, q]), over, q)
    });
    let (_, over, q) = near.min_by(|p, q| p.0.total_cmp(&q.0))?;
    (over < 3.).then_some(q)
}
/// Ground of the paths, where nothing else may grow.
pub(crate) fn jungnang_ground(x: f64, z: f64) -> bool {
    !WEB_LOOK && WITH_STREETS && covered(x, z)
}
fn covered(x: f64, z: f64) -> bool {
    if !(8040. ..8390.).contains(&x) || !(-3870. ..-3360.).contains(&z) {
        return false;
    }
    beside(&EAST, x, z).is_some_and(|q| q > HEDGE[0] - 0.4 && q < RED[1] + 0.6)
        || beside(&WEST, x, z).is_some_and(|q| q > OCHRE[0] - 0.6 && q < DARK[1] + 0.6)
}

pub(crate) fn jungnang_paths(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS {
        paths(b);
    }
}
fn paths(b: &Batch) {
    let Some(land) = verge_land(&b.course) else { return };
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    let free = |[x, z]: Point, r: f64| clear(x, z, r) && land.water.as_ref().is_none_or(|wet| !wet(x, z));
    let [x, z] = BRIDGE;
    let center = v3(x, ground(x, z), z);
    let [east, west] = [Path::new(&EAST), Path::new(&WEST)];
    ranged(b, center, "Jungnangcheon paths", [0., FAR], |b| {
        let Some(lot) = Lot::new(b) else { return };
        for (path, finish, [left, right]) in [(&east, CYCLE, RED), (&west, WALK, OCHRE), (&west, BLACKTOP, DARK)] {
            lot.strip(finish, path, [0., path.length()], &|_| left, &|_| right, &|_| ROAD);
        }
        let rng = random(56236.);
        for i in js::range(0., js::floor(east.length() / 8.)) {
            let t = i * 8.;
            let bed = [east.at(t, HEDGE[0]), east.at(t + 7.6, HEDGE[0]), east.at(t + 7.6, HEDGE[1]), east.at(t, HEDGE[1])];
            // Always the same draws from the seed, so that both ways agree.
            if free(east.at(t + 4., (HEDGE[0] + HEDGE[1]) / 2.), 1.) {
                lot.shrubs(&bed, 1.5, 1.3, 0x7f9a5c, &random(56236. + i));
            }
        }
        for i in js::range(0., js::floor(east.length() / EVERY)) {
            let p = east.at((i + 0.5) * EVERY, TALL);
            let [least, more, wide] = BUSH;
            if b.kit.has(WOOD) && free(p, 1.) {
                let rng = random(56227. + i);
                hedge_bush(b, [p[0], ground(p[0], p[1]), p[1]], least + rng.next() * more, wide, &rng);
            }
        }
        for i in js::range(0., js::floor(west.length() / 9.)) {
            let p = west.at(4. + i * 9. + rng.next() * 2., TREES - rng.next());
            let (h, w) = (6. + rng.next() * 2.5, 4.6 + rng.next() * 1.4);
            if b.kit.has(FOLIAGE) && free(p, 2.) {
                tree(b, p[0], ground(p[0], p[1]), p[1], h, &rng, w, false);
            }
        }
    });
    ranged(b, center, "Jungnangcheon lines", [0., LINES], |b| {
        let Some(lot) = Lot::new(b) else { return };
        for q in [RED[0] + 0.2, RED[1] - 0.2] {
            lot.stripe(&east, [0., east.length()], &|_| q, 0.1, EDGE);
        }
        for i in js::range(0., js::floor(east.length() / 5.)) {
            let (t, q) = (i * 5. + 1., (RED[0] + RED[1]) / 2.);
            lot.line(east.at(t, q), east.at(t + 2., q), 0.12, LINE);
        }
        let [from, to] = FENCED;
        for t in js::upto(from, to, 2.) {
            let [p, q] = [east.at(t, FENCE), east.at(t + 2., FENCE)];
            lot.mast(Mat::STEEL, p, 0.03, 1., 0x8c938f);
            for y in [0.5, 0.95] {
                b.rod(Mat::STEEL, lot.on(p, y), lot.on(q, y), 0.022, 0x8c938f, 0.);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Draw;
    use crate::scene::avenue_trees::LEAVES;
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::stations::lot::lot_ground;
    use crate::scene::verge::set_verge_land;

    /// Corners of the paving that one direction of a line lays.
    fn paving(line: &str, dir: usize) -> Vec<[f64; 2]> {
        let c = &courses(line)[dir];
        set_verge_land(c, flat(16., 9.));
        let b = Batch::new(c, &Surfaces::open(), "jungnang");
        paths(&b);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR)));
        let mut out: Vec<_> =
            draws.iter().filter(|d| d.material == ASPHALT).flat_map(|d| &d.instances).map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)).collect();
        out.sort_by(|p, q| p.partial_cmp(q).unwrap());
        out
    }
    #[test]
    fn paths_keep_off_the_expressway_on_every_line() {
        let list = paving("KfG", 0);
        assert!(list.len() > 400, "{}", list.len());
        // The same ones on the way back and from the other bridge.
        assert!(list == paving("KfG", 1) && list == paving("Kc", 0));
        for [x, z] in list {
            assert!(covered(x, z), "{x} {z}");
            // The carriageway of the map is 10 m wide.
            assert!([&EAST[..], &WEST[..]].iter().filter_map(|l| beside(l, x, z)).all(|q| js::abs(q) > 9.), "{x} {z}");
        }
    }
    #[test]
    fn the_fence_stands_between_the_path_and_the_river() {
        let posts = |dir: usize| -> Vec<[f64; 2]> {
            let c = &courses("KfG")[dir];
            set_verge_land(c, flat(16., 9.));
            let b = Batch::new(c, &Surfaces::open(), "jungnang");
            paths(&b);
            let draws = b.finish().draws;
            let steel = draws.iter().filter(|d| d.material == Mat::STEEL).flat_map(|d| &d.instances);
            steel.map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)).collect()
        };
        let list = posts(0);
        assert!(list.len() >= 90 && list.len() == posts(1).len(), "{}", list.len());
        for [x, z] in list {
            assert!(covered(x, z) && beside(&EAST, x, z).is_some_and(|q| q > RED[1] + 0.2), "{x} {z}");
        }
    }
    /// The hedge has bushes that reach over the edge of the road, without a gap, and none of
    /// it hangs over the carriageway or the red path.
    #[test]
    fn the_hedge_rises_between_the_road_and_the_path() {
        let plants = |dir: usize| -> Vec<([f64; 2], f64, f64)> {
            let c = &courses("KfG")[dir];
            set_verge_land(c, flat(16., 9.));
            let kit = Surfaces::open();
            load_seoul_trees(&kit);
            let b = Batch::new(c, &kit, "jungnang");
            paths(&b);
            let draws = b.finish().draws;
            // The low shrubs are cards. The tall bushes are twigs with leaves, in a near and a far form.
            let near = |d: &&Draw| d.material == FOLIAGE || d.material == LEAVES && d.range.is_some_and(|r| r.near == 0.);
            let leaves = draws.iter().filter(near).flat_map(|d| &d.instances);
            let all = leaves.map(|i| {
                let [u, up, v, at] = i.columns.map(|c| c.map(f64::from));
                // Both are about one unit wide and high.
                ([at[0], at[2]], js::max(js::hypot(&u), js::hypot(&v)) / 2., js::hypot(&up))
            });
            // The trees of the other bank stand 100 m and more to the right of the road.
            let mut out: Vec<_> = all.filter(|(p, ..)| beside(&EAST, p[0], p[1]).is_some_and(|q| q > 0. && q < 50.)).collect();
            out.sort_by(|p, q| p.partial_cmp(q).unwrap());
            out
        };
        let list = plants(0);
        assert!(list == plants(1));
        let mut tall = vec![];
        for (p, reach, high) in list {
            let q = beside(&EAST, p[0], p[1]).unwrap();
            assert!(q - reach > 5. && q + reach < RED[0], "{p:?} {q} {reach}");
            if high > 2.6 {
                tall.push(p);
            }
        }
        assert!(tall.len() > 180, "{}", tall.len());
        for p in &tall {
            let near = tall.iter().filter(|q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < EVERY + 0.6).count();
            assert!(near > 1, "{p:?} stands alone");
        }
    }
    #[test]
    fn nothing_grows_on_the_paths() {
        let [east, west] = [Path::new(&EAST), Path::new(&WEST)];
        for (path, q) in [(&east, 12.), (&west, -18.), (&west, -15.)] {
            for t in js::range(1., 11.) {
                let [x, z] = path.at(path.length() * t / 12., q);
                assert!(covered(x, z), "{x} {z}");
                for line in ["Kc", "Kf", "KfG"] {
                    assert_eq!(lot_ground(line, x, z), jungnang_ground(x, z));
                }
                let [x, z] = path.at(path.length() * t / 12., 0.);
                assert!(!covered(x, z), "{x} {z}");
            }
        }
    }
}
