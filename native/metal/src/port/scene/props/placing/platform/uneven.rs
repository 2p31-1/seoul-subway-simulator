//! Things that people set down or that grow, so that no two on a platform are quite
//! alike: the litter baskets at the posts and the plants of the Sindap beds. Posts,
//! seats, extinguishers and plates are set out alike and do not come through here.
//! All follows from the number of the thing down the line, so that trains of both
//! directions find it the same.
//!
//! Baskets stand a little to one side of the post, and the note on them is turned to
//! somebody who walks along the platform (29194, 35846, 279, 283). The shrubs of Sindap
//! are of all sizes with gaps between them, and the stones around them too (198, 2053,
//! 2054, 139). How far each goes is an estimate.
use super::super::unlike::mixed;
use super::*;
use crate::js;

/// The side of the tracks that a platform is on as the ground has it, 0 between them.
fn side(b: &Batch, d: f64, x: f64) -> f64 {
    let c = &b.course;
    let off = x - gap_at(c, d) / 2.;
    if js::abs(off) < 3. { 0. } else { js::sign(off) * c.dir * b.layout_sign(d) }
}
fn seed(stop: &str, side: f64, n: f64) -> u32 {
    let name = stop.bytes().fold(11u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
    mixed(name ^ ((side + 2.) as u32).wrapping_mul(0x4f1b), n)
}

/// How the `n`th basket stands: metres to the right and away from the post, and the turn of
/// its note. The next one is on the other side of its post.
fn stance(own: u32, n: f64) -> [f64; 3] {
    let hand = if n % 2. == 0. { 1. } else { -1. };
    [hand * (0.02 + share(own, 91) * 0.08), share(own, 92) * 0.06, js::PI / 2. + (share(own, 93) - 0.5) * 1.8]
}
/// The `n`th basket of a platform at `d`, `x`. `away` is the way along the line that leaves
/// its post, or 0 for one that stands against a wall and keeps its place.
pub(crate) fn basket(b: &Batch, stop: &str, n: f64, [d, x]: [f64; 2], f: f64, away: f64, clear: bool) {
    if WEB_LOOK {
        return litter_basket(b, d, x, f, clear);
    }
    let [right, out, turn] = stance(seed(stop, side(b, d, x), n), n);
    // To the right of somebody who looks down the line, whichever way the train runs.
    let across = b.course.dir * b.layout_sign(d);
    let (d, x) = if away == 0. { (d, x) } else { (d + away * out, x + across * right) };
    if clear {
        return litter_basket(b, d, x, f, true);
    }
    b.pole(Mat::PAINT, d, x, f + 0.31, 0.25, 0.6, 0x5a9d52);
    b.pole(Mat::GLASS, d, x, f + 0.66, 0.27, 0.12, 0xe4ece6);
    for o in [-1., 1.] {
        let (u, v) = (b.course.dir * js::sin(turn) * 0.24 * o, across * js::cos(turn) * 0.24 * o);
        b.box_r(Mat::PAINT, d + u, x + v, f + 0.42, 0.02, 0.17, 0.24, 0xe9ebe8, turn * b.layout_sign(d), 0., 0.);
    }
}

/// A place in the beds of Sindap: a stone at the edge and a plant behind it.
pub(crate) struct Place {
    /// Of the height and the width of the plant.
    pub tall: f64,
    pub wide: f64,
    /// Metres down the line.
    pub along: f64,
    /// No shrub here.
    pub bare: bool,
    /// Height and length of the stone, its turn and its tilt as `box_r` wants them.
    pub stone: [f64; 4],
    pub grey: u32,
}
/// The `j`th place of the bed `k` beside the platform at `x`.
pub(crate) fn place(b: &Batch, d: f64, x: f64, k: f64, j: f64) -> Place {
    let own = seed("211-2", side(b, d, x), k * 100. + j);
    let of = |salt: u32, low: f64, high: f64| low + share(own, salt) * (high - low);
    let grey = js::round(255. * of(98, 0.8, 1.)) as u32;
    Place {
        tall: of(94, 0.62, 1.12),
        wide: of(95, 0.7, 1.05),
        along: b.course.dir * of(96, -0.18, 0.18),
        bare: chance(own, 97, 0.14),
        stone: [of(99, 0.24, 0.44), of(100, 0.6, 0.86), of(101, -0.2, 0.2) * b.layout_sign(d), 0.],
        grey: tinted(0x8c8781, grey),
    }
}
/// A colour with each part taken down to `of` 255ths.
fn tinted(color: u32, of: u32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |all, at| all | (((color >> at) & 255) * of / 255) << at)
}

#[cfg(test)]
mod tests {
    use super::super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::seoul::network::Database;
    use std::sync::Arc;

    /// Where the middle of each box or pole lies on the ground, and its first axis.
    fn made(b: Batch) -> Vec<[f64; 4]> {
        let model = b.finish();
        let all = model.draws.iter().flat_map(|draw| &draw.instances);
        all.map(|i| [(3, 0), (3, 2), (0, 0), (0, 2)].map(|(row, k)| f64::from(i.columns[row][k]))).collect()
    }
    /// Both ways of a line on the shared map.
    fn ways(line: &str) -> [Arc<Course>; 2] {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        [1.0_f64, -1.0_f64].map(|dir| courses(&db, line, dir).pop().unwrap())
    }
    /// A place `t` metres down the line from the station and `right` of the middle of the tracks.
    fn at(c: &Course, name: &str, t: f64, right: f64) -> [f64; 2] {
        let d = c.stations.iter().find(|s| s.stop.name == name).unwrap().d + c.dir * t;
        [d, gap_at(c, d) / 2.0_f64 + c.dir * c.layout_sign(d) * right]
    }

    /// The baskets of a platform differ, stay beside their posts, and are the same for the
    /// trains of both directions.
    #[test]
    fn no_two_baskets_stand_alike() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let ways = ways("K1");
        for stop in ["P144", "P153", "151"] {
            let mut seen: Vec<[f64; 3]> = vec![];
            for right in [-8.0_f64, 0.0_f64, 8.0_f64] {
                for n in 0..5 {
                    let t = f64::from(n) * 28.0_f64 - 56.0_f64;
                    let [down, up] = [&ways[0], &ways[1]].map(|c| {
                        let b = Batch::new(c, &kit, "Baskets");
                        basket(&b, stop, f64::from(n), at(c, "부개", t, right), 1.0_f64, -c.dir, false);
                        made(b)
                    });
                    assert_eq!((down.len(), up.len()), (4_usize, 4_usize));
                    // The courses themselves may be some centimetres apart.
                    let shift = [0, 1].map(|k| up[0][k] - down[0][k]);
                    assert!(js::hypot(&shift) < 0.3_f64, "{stop} {right} {n}: {shift:?}");
                    for p in &down {
                        let same = |q: &&[f64; 4]| {
                            let off = js::hypot(&[q[0] - p[0] - shift[0], q[1] - p[1] - shift[1]]);
                            let turned = js::abs(p[2] * q[3] - p[3] * q[2]) / (js::hypot(&[p[2], p[3]]) * js::hypot(&[q[2], q[3]]));
                            // Poles are round, only the notes have a way to face.
                            off < 0.02_f64 && (turned < 0.05_f64 || js::hypot(&[p[2], p[3]]) > 0.1_f64)
                        };
                        assert!(up.iter().any(|q| same(&q)), "{stop} {right} {n}: {p:?} not in {up:?}");
                    }
                    let own = stance(seed(stop, js::sign(right), f64::from(n)), f64::from(n));
                    assert!(js::abs(own[0]) <= 0.1_f64 && (0.0_f64..=0.06_f64).contains(&own[1]));
                    seen.push(own);
                }
            }
            // Nobody sees two in a row that stand alike.
            for (i, pair) in seen.windows(2).enumerate().filter(|(i, _)| i % 5 < 4) {
                let [p, q] = [pair[0], pair[1]];
                assert!(js::abs(p[0] - q[0]) > 0.03_f64, "{stop} {i}: {p:?} and {q:?}");
            }
        }
    }

    /// The plants of Sindap are of many sizes, some places are bare, and it is one garden for
    /// both directions.
    #[test]
    fn the_beds_of_sindap_are_not_a_row() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let ways = ways("K2S");
        let beds = [&ways[0], &ways[1]].map(|c| {
            let b = Batch::new(c, &kit, "Beds");
            let mut all = vec![];
            for right in [-8.0_f64, 8.0_f64] {
                let [d, x] = at(c, "신답", 0.0_f64, right);
                for k in [-1.0_f64, 1.0_f64] {
                    for j in -19..=19 {
                        let p = place(&b, d, x, k, f64::from(j));
                        let [high, long, turn, _] = p.stone;
                        let turn = turn * b.layout_sign(d);
                        all.push(([p.tall, p.wide, p.along * c.dir, high, long, turn], p.bare, p.grey));
                    }
                }
            }
            all
        });
        assert_eq!(beds[0], beds[1]);
        let heights: Vec<f64> = beds[0].iter().map(|p| p.0[0]).collect();
        let (low, high) = (js::min_of(heights.iter().copied()), js::max_of(heights.iter().copied()));
        assert!(low >= 0.62_f64 && high <= 1.12_f64 && high - low > 0.35_f64, "{low} to {high}");
        let bare = beds[0].iter().filter(|p| p.1).count();
        assert!((8_usize..=40_usize).contains(&bare), "{bare} of {} bare", beds[0].len());
    }
}
