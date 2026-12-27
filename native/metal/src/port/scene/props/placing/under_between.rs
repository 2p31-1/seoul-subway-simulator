//! Paths on the ground beside the piers between two stations. The places follow the
//! map of the paths; widths, bushes and blocks are estimates. The arrows and letters
//! on the paths are left out, and so is the water, which the terrain does not have
//! there.
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::*;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::random;
use crate::scene::stations::lot::{BLACKTOP, LINE, Lot, Path, Point, ROAD};
use crate::scene::street_finish::ASPHALT;
use crate::scene::verge::verge_land;

/// `false` leaves the ground beside the piers without its paths.
const ON: bool = true;
const RED: (Mat, u32) = (ASPHALT, 0xe0806c);
const GREEN: (Mat, u32) = (ASPHALT, 0x86b48c);
const CONCRETE: u32 = 0x8f8d86;
const BUSH: u32 = 0x5f8048;

/// A path on the map.
struct Way {
    /// The lines that pass it, its own first.
    lines: &'static [&'static str],
    /// The tile that draws it, one with a building.
    tile: (i32, i32),
    /// Left and right edge and finish of what is laid, from left to right.
    strips: &'static [([f64; 2], (Mat, u32))],
    /// A white line: how far to the right, and its length in each piece.
    line: Option<[f64; 2]>,
    /// Bushes on the right.
    bushes: bool,
    /// Low long blocks of concrete on the right, one for each span.
    blocks: bool,
    knots: &'static [Point],
}
const ULINE: &[&str] = &["Kj", "KjD"];
/// Line 1 passes there too, and asks for the same tiles.
const PAST_HOERYONG: &[&str] = &["Kj", "KjD", "K1", "K1S", "K1D"];
/// Red with a broken white line, and a green strip on the side of the stream.
const CYCLE: &[([f64; 2], (Mat, u32))] = &[([-2.5, -0.7], GREEN), ([-0.7, 2.3], RED)];
const DASHES: Option<[f64; 2]> = Some([0.8, 3.]);
const GREY: &[([f64; 2], (Mat, u32))] = &[([-1.5, 1.5], BLACKTOP)];
const WAYS: &[Way] = &[
    // Hoeryong to Beomgol, on the near bank of the stream (#41812, #41813).
    Way {
        lines: PAST_HOERYONG,
        tile: (33, -101),
        strips: GREY,
        line: None,
        bushes: false,
        blocks: false,
        knots: &[[5892.9, -17705.2], [5935., -17702.8], [5977.2, -17700.3], [6007.5, -17694.2], [6025., -17689.6], [6043.6, -17683.1]],
    },
    // Dongo to Saemal, along the stream (#44739, #46008, #46013).
    Way {
        lines: ULINE,
        tile: (40, -114),
        strips: CYCLE,
        line: DASHES,
        bushes: true,
        blocks: false,
        knots: &[[6980.6, -19915.2], [7026.8, -19953.1], [7088.1, -20029.1], [7116.5, -20056.], [7134.9, -20073.4]],
    },
    // Saemal to the Northern Office: the same path (#44739, #44750).
    Way {
        lines: ULINE,
        tile: (47, -117),
        strips: CYCLE,
        line: DASHES,
        bushes: true,
        blocks: false,
        knots: &[
            [8222., -20504.5],
            [8254.6, -20514.2],
            [8287.2, -20523.8],
            [8333., -20537.4],
            [8360., -20545.3],
            [8378.8, -20550.9],
            [8440., -20591.],
        ],
    },
    // Balgok to Hoeryong: the blocks lie before the piers (#41811).
    Way {
        lines: PAST_HOERYONG,
        tile: (35, -101),
        strips: GREY,
        line: None,
        bushes: false,
        blocks: true,
        knots: &[[6225.8, -17609.9], [6241.3, -17600.4], [6283., -17577.7], [6323.8, -17553.7]],
    },
];
/// How far off the paths, and the small things on them, are drawn.
const FAR: f64 = 420.;
const SMALL: f64 = 200.;
/// A piece of a path. Where the map has a road or water, one is left out.
const PIECE: f64 = 8.;

impl Way {
    fn covered(&self, x: f64, z: f64) -> bool {
        const EDGE: f64 = 0.5;
        let strips = self.strips;
        let [left, right] = [strips[0].0[0] - EDGE, strips[strips.len() - 1].0[1] + EDGE];
        self.knots.windows(2).any(|w| {
            let [[a, b], [u, v]] = [w[0], w[1]];
            let (dx, dz) = (u - a, v - b);
            let l = js::hypot(&[dx, dz]);
            let (t, q) = (((x - a) * dx + (z - b) * dz) / l, ((z - b) * dx - (x - a) * dz) / l);
            // The curve through the knots leaves their chords a little.
            t > -1. && t < l + 1. && q > left - l * 0.012 && q < right + l * 0.012
        })
    }
}
/// Ground of the paths of a line, where nothing else may grow.
pub(crate) fn under_between_ground(line: &str, x: f64, z: f64) -> bool {
    ON && !WEB_LOOK && WITH_STREETS && WAYS.iter().any(|w| w.lines.contains(&line) && w.covered(x, z))
}
/// What the tile `k` of the city has of them.
pub(crate) fn under_between(b: &Batch, k: (i32, i32)) {
    if ON && !WEB_LOOK && WITH_STREETS {
        WAYS.iter().filter(|w| w.tile == k).for_each(|w| draw(b, w));
    }
}
fn draw(b: &Batch, way: &Way) {
    let Some(land) = verge_land(&b.course) else { return };
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    let free = |[x, z]: Point, r: f64| clear(x, z, r) && land.water.as_ref().is_none_or(|wet| !wet(x, z));
    let path = Path::new(way.knots);
    let [x, z] = path.at(path.length() / 2., 0.);
    let center = v3(x, ground(x, z), z);
    let count = js::round(path.length() / PIECE);
    let long = path.length() / count;
    let open: Vec<[f64; 2]> = js::range(0., count)
        .map(|i| [i * long, (i + 1.) * long])
        .filter(|[from, to]| [*from, (from + to) / 2., *to].iter().all(|t| free(path.at(*t, 0.), 3.)))
        .collect();
    ranged(b, center, "Paths beside the piers", [0., FAR], |b| {
        let Some(lot) = Lot::new(b) else { return };
        for piece in &open {
            for ([left, right], finish) in way.strips {
                lot.strip(*finish, &path, *piece, &|_| *left, &|_| *right, &|_| ROAD);
            }
        }
        if !way.bushes {
            return;
        }
        for (i, [from, _]) in open.iter().enumerate().step_by(2) {
            // Seeded by the place, so that both ways agree.
            let rng = random(way.knots[0][0] + i as f64);
            let (t, q) = (from + rng.next() * 3., 4.6 + rng.next() * 1.6);
            let bed = [path.at(t, q), path.at(t + 4., q), path.at(t + 4., q + 2.6), path.at(t, q + 2.6)];
            if free(path.at(t + 2., q + 1.3), 3.) {
                lot.shrubs(&bed, 1.5, 1.3, BUSH, &rng);
            }
        }
    });
    ranged(b, center, "Small things on the paths", [0., SMALL], |b| {
        let Some(lot) = Lot::new(b) else { return };
        for (i, [from, to]) in open.iter().enumerate() {
            let middle = (from + to) / 2.;
            if let Some([q, long]) = way.line {
                let half = js::min(long, to - from) / 2.;
                lot.stripe(&path, [middle - half, middle + half], &|_| q, 0.12, LINE);
            }
            if way.blocks && i % 4 == 1 {
                lot.block(Mat::CEMENT, path.at(middle, 2.1), -0.2, 0.5, 0.5, 6., CONCRETE, path.yaw(middle));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::rail_ground::rail_pier_site;
    use crate::scene::seoul_land::{LandData, SeoulLand, rail_pier_clear};
    use crate::scene::stations::lot::lot_ground;
    use crate::scene::subway_entrances::entrances_near;
    use crate::scene::verge::set_verge_land;
    use crate::scene::way::gap_at;
    use std::sync::Arc;

    /// Half the diagonal of a pier.
    const PIER: f64 = 1.51;

    /// Places of the paving, or of the blocks.
    fn built(c: &Arc<Course>, way: &Way, key: Mat) -> Vec<[f64; 3]> {
        let b = Batch::new(c, &Surfaces::open(), "under between");
        under_between(&b, way.tile);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR && r.near < r.far)));
        let things = draws.iter().filter(|d| d.material == key).flat_map(|d| &d.instances);
        let mut out: Vec<_> = things.map(|i| [0, 1, 2].map(|k| f64::from(i.columns[3][k]))).collect();
        out.sort_by(|p, q| p.partial_cmp(q).unwrap());
        out
    }
    /// On the real ground, with the real roads and piers.
    #[test]
    fn the_paths_leave_roads_piers_and_exits_free() {
        if WEB_LOOK {
            return;
        }
        let maps = LandData::load().unwrap();
        for way in WAYS {
            let pair = courses(way.lines[0]);
            let [list, back] = [0, 1].map(|i| {
                let land = SeoulLand::new(&pair[i], &maps, &Arc::new(Clearance::new(&pair[i])));
                land.attach_verges();
                [ASPHALT, Mat::CEMENT].map(|key| built(&pair[i], way, key))
            });
            assert_eq!(list, back, "{:?}", way.tile);
            assert!(list[0].len() > 100, "{:?} {}", way.tile, list[0].len());
            assert_eq!(!list[1].is_empty(), way.blocks);
            let all: Vec<_> = list.concat();
            for &[x, _, z] in &all {
                assert!(rail_pier_clear(&maps.streets, &maps.yards, x, z, 0.4, false), "road at {x} {z}");
                assert!(!on_strip(&maps.streets, x, z, 0.3), "tactile paving at {x} {z}");
                assert!(entrances_near(x, z).all(|e| js::hypot(&[e.x - x, e.z - z]) > 8.), "exit at {x} {z}");
            }
            for c in &pair {
                let centre = |d: f64| gap_at(c, d) / 2.;
                for i in js::range(0., js::floor(c.length / 3.)) {
                    let p = c.frame(i * 3.);
                    let near: Vec<_> = all.iter().filter(|[x, _, z]| js::hypot(&[p.x - x, p.z - z]) < 40.).collect();
                    if near.is_empty() {
                        continue;
                    }
                    // Beams and crossheads reach 6 m from the track and 3.2 m below the rails.
                    let above = |at: &&&[f64; 3]| js::hypot(&[p.x - at[0], p.z - at[2]]) < 6.;
                    assert!(near.iter().filter(above).all(|at| at[1] + 2.2 < p.y - 3.2), "{} {:?}", c.dir, way.tile);
                    let Some(site) = rail_pier_site(c, i * 3., &centre, &[0.]) else { continue };
                    let p = c.frame(site.d);
                    for post in &site.posts {
                        let q = (centre(site.d) + post) * c.layout_sign(site.d);
                        let [u, v] = [p.x - p.dz * p.onto(q), p.z + p.dx * p.onto(q)];
                        for [x, _, z] in &near {
                            let off = js::hypot(&[u - x, v - z]);
                            assert!(off > PIER + 0.3, "{} {:?} pier {off} m off {x} {z}", c.dir, way.tile);
                        }
                    }
                }
            }
        }
    }
    /// A road through a path leaves nothing of it there.
    #[test]
    fn a_path_ends_at_a_road() {
        for way in WAYS {
            let c = &courses(way.lines[0])[0];
            for (gap, some) in [(9., !WEB_LOOK), (2., false)] {
                set_verge_land(c, flat(0., gap));
                assert_eq!(!built(c, way, ASPHALT).is_empty(), some, "{:?} {gap}", way.tile);
            }
        }
    }
    #[test]
    fn nothing_grows_on_the_paths() {
        for way in WAYS {
            let path = Path::new(way.knots);
            for i in js::range(1., 40.) {
                let t = path.length() * i / 40.;
                for ([left, right], _) in way.strips {
                    for q in [*left, *right] {
                        let [x, z] = path.at(t, q);
                        assert!(way.covered(x, z), "{:?} {x} {z}", way.tile);
                        for line in way.lines {
                            assert_eq!(lot_ground(line, x, z), !WEB_LOOK);
                        }
                        assert!(!lot_ground("K9", x, z));
                    }
                }
                for q in [-8., 8.] {
                    let [x, z] = path.at(t, q);
                    assert!(!way.covered(x, z), "{:?} {x} {z}", way.tile);
                }
            }
        }
    }
}
