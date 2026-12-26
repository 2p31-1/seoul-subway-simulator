//! Colours of the pavements. The pattern of the blocks stays that of the road
//! builder. Only stations where two photographs or more agree on something
//! else than its grey are listed. Below them, how high the paving lies that the
//! exits of the subway lay around themselves.
mod exits;
use exits::CLAY;

use super::*;
use crate::scene::exit_shape::{Shape, exit_shape};
use crate::scene::land::Land;
use crate::scene::stations::exit_form::{RISER, exit_form};
use crate::scene::stations::station_front::front_mouth;
use crate::scene::subway_entrances::{Entry, entrance_levels, entrances_near, ground_levels};

/// What the road builder lays beside a road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Paving {
    /// Over the texture of the blocks.
    pub blocks: u32,
    /// The tactile strip along the street.
    pub strip: u32,
    /// Over the texture of its ribs, which are drawn close by.
    pub(super) ribs: u32,
}
/// `false` keeps the colours of the first six stations of `LOOKS` alone.
const MORE: bool = true;
const PLAIN: Paving = Paving { blocks: 0xffffff, strip: 0xd4a545, ribs: 0xffffff };
/// Grey-green blocks. Between them lie paler ones, which are left out.
const GREEN: Paving = Paving { blocks: 0xcedcda, ..PLAIN };
/// The same with a strip faded to a dull brown.
const FADED: Paving = Paving { strip: 0xa58a70, ribs: 0xbdc2ff, ..GREEN };
const LOOKS: [(&str, Paving); 15] = [
    // Dull red-brown: #42050, #42055, #42057, #42078, at three exits.
    ("석계", Paving { blocks: 0xd8c6c6, ..PLAIN }),
    // Red and ochre bricks in turn: #27844, #29161, #34216, #53668.
    ("주안", Paving { blocks: 0xf6cbbc, ..PLAIN }),
    // #19728, #19730, #28572. Exit 1 has other blocks (#28558).
    ("이촌", FADED),
    // #23361, #23363, #34487.
    ("옥수", FADED),
    // Along the kerb #44230, #44239, #44240, #44244. The red ones lie behind.
    ("수리산", GREEN),
    // #3666, #31278, #34276.
    ("신이문", GREEN),
    // #34416, #38908.
    ("보산", CLAY),
    // #36053, #36054.
    ("소요산", CLAY),
    // #34412, #38884.
    ("덕계", CLAY),
    // #25247, #27019, #27020, #24722, #30593, #1158, at both exits.
    ("가좌", ORANGE),
    // #19112, #31432. Grey bands cross them.
    ("덕소", RED),
    // #34364, #37952, #19395.
    ("아신", RED),
    // #31782, #34366.
    ("양수", BRICKS),
    // #32946, #34514.
    ("운정", BRICKS),
    // Red and grey-green blocks in turn along the kerbs, 2022: #32227, #32228,
    // #34419. Behind them lie orange ones. One of 2024 shows no more (#25839).
    ("송도", CLAY),
];

/// Red blocks. The hue is measured beside the granite of the steps, how dark
/// they are is an estimate.
const RED: Paving = Paving { blocks: 0xe7c2ba, ..PLAIN };
/// Red and ochre bricks in turn, as at 주안.
const BRICKS: Paving = Paving { blocks: 0xf6cbbc, ..PLAIN };
/// A dull red, as at 석계.
const DULL: Paving = Paving { blocks: 0xd8c6c6, ..PLAIN };
/// Pale orange, measured like `RED`.
const ORANGE: Paving = Paving { blocks: 0xf0dccb, ..PLAIN };
/// A deeper red, by the same two steps.
const BRICK: Paving = Paving { blocks: 0xe7b0b2, ..PLAIN };
/// Around single exits of the lines under the ground, whose stations have no
/// `Site`. The other exits there are grey or were not seen. A station above the
/// ground has one exit without a number.
const EXITS: [(&str, &[&str], Paving); 22] = [
    // #3702, #18986, #1166, #4709.
    ("혜화", &["1", "2", "3"], RED),
    // #4741, #27134, #34481, #20834, #20833.
    ("답십리", &["5", "7", "8"], RED),
    // #46196, #46199, #46193, #46195. Ochre and grey ones lie between them.
    // The red measured there is within the spread of 혜화.
    ("정부과천청사", &["1", "2", "10", "11"], RED),
    // #42172, #42167, #42162.
    ("경마공원", &["1", "2", "3"], GREEN),
    // #43930, #43935, #30675. Exit 3 was not seen.
    ("만수", &["1", "2", "3", "4"], GREEN),
    // #18849, #25430, #25597, #25717.
    ("남동구청", &["1", "2", "3", "4"], GREEN),
    // #19306, #27251.
    ("석바위시장", &["1", "2"], GREEN),
    // #30681, #46232, #46237, #46238, #46241.
    ("석천사거리", &["1", "2", "3", "4"], BRICK),
    // Along the kerb #20905, #27157. The red ones lie on the square behind.
    ("개화", &[""], GREEN),
    // #528, #23891, #27857, #30240, #433.
    ("증미", &["1", "2", "3", "4"], RED),
    // #221, #23938. Exit 8 is grey (#23705).
    ("양천향교", &["4", "7"], RED),
    // #18716, #23971. Exit 2 is grey (#4669).
    ("가양", &["1", "9"], RED),
    // #2091, #27158, #27159.
    ("국회의사당", &["1"], RED),
    // #41285, #47005. Exit 1 is paler (#26178, #29979).
    ("샛강", &["3"], RED),
    // #30204, #42676, #42673.
    ("구반포", &["1", "2", "3"], DULL),
    // Along the kerb #2568, #24882, #24886, #30749. Behind lie beige ones.
    ("공항화물청사", &["1", "2"], DULL),
    // #27078, #20790.
    ("한티", &["3", "4"], RED),
    // #20794, #20795, #28461. Grey ones lie between them.
    ("개포동", &["6", "7", "8"], RED),
    // #27758, #31324, #34289.
    ("풍산", &[""], BRICKS),
    // #27191, #34356.
    ("도농", &[""], BRICKS),
    // Along the kerb #19103, #24494, and #23519, #24489.
    ("도라산", &[""], RED),
    // #34420, #34421, #38967, all of 2022, around the grey square. No later
    // one shows the ground.
    ("연수", &["1"], RED),
];
/// By the nearest exit, as far as `entrances_near` covers.
fn by_exit(p: Vector3) -> Paving {
    let far = |e: &Entry| js::hypot(&[p.x - e.x, p.z - e.z]);
    let near = entrances_near(p.x, p.z).filter(|e| far(e) < 176.).min_by(|a, b| far(a).total_cmp(&far(b)));
    let look = |e: &Entry| EXITS.iter().find(|(station, exits, _)| *station == e.station && exits.contains(&e.exit));
    near.filter(|_| MORE).and_then(look).map_or(PLAIN, |l| l.2)
}

/// Of the pavement at `p`. A road asks once, at its middle.
pub(crate) fn paving(p: Vector3) -> Paving {
    #[cfg(test)]
    if super::super::BARE.get() {
        return PLAIN;
    }
    if MORE && let Some(look) = exits::look(p) {
        return look;
    }
    let Some(here) = site(p) else { return by_exit(p) };
    let looks = if MORE { &LOOKS[..] } else { &LOOKS[..6] };
    looks.iter().find(|(station, _)| *station == here.station).map_or(PLAIN, |(_, look)| *look)
}

/// Drops smaller than this are left as they are.
pub(super) const LEAST: f64 = 0.02;
/// What an exit lays around itself.
struct Laid {
    /// Triangles that people walk on.
    faces: Vec<[Vector3; 3]>,
    /// The entrance itself, at the level where the paving meets it.
    slab: [Vector3; 4],
}
/// The paving around the exits near a place. What stands or shines on it asks
/// here how high it lies.
pub(super) struct Aprons(Vec<Laid>);
impl Aprons {
    pub(super) fn around(b: &Batch, land: &dyn Land, e: &Entry) -> Self {
        const NEAR: f64 = 60.;
        let near = entrances_near(e.x, e.z).filter(|o| js::hypot(&[o.x - e.x, o.z - e.z]) < NEAR);
        Self(near.filter_map(|o| laid(&b.course.line.code, land, o)).collect())
    }
    /// The top of the paving. Under an entrance it goes on from edge to edge.
    pub(super) fn top(&self, x: f64, z: f64) -> Option<f64> {
        let paved = self.0.iter().flat_map(|l| &l.faces).filter_map(|t| over(*t, x, z)).max_by(f64::total_cmp);
        paved.or_else(|| self.0.iter().find_map(|l| under(&l.slab, x, z)))
    }
    /// Whether a point lies in an entrance itself.
    pub(super) fn inside(&self, x: f64, z: f64) -> bool {
        self.0.iter().any(|l| under(&l.slab, x, z).is_some() && l.faces.iter().all(|t| over(*t, x, z).is_none()))
    }
}
fn under(p: &[Vector3; 4], x: f64, z: f64) -> Option<f64> {
    over([p[0], p[1], p[2]], x, z).or_else(|| over([p[0], p[2], p[3]], x, z))
}
/// The height of a triangle at a point of the map, if it covers it.
fn over([a, b, c]: [Vector3; 3], x: f64, z: f64) -> Option<f64> {
    let area = |p: Vector3, q: Vector3, x: f64, z: f64| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
    let all = area(a, b, c.x, c.z);
    if js::abs(all) < 1e-6 {
        return None;
    }
    let [i, j, k] = [area(b, c, x, z), area(c, a, x, z), area(a, b, x, z)].map(|part| part / all);
    (js::min(i, js::min(j, k)) > -1e-6).then_some(i * a.y + j * b.y + k * c.y)
}
/// Two triangles, split as `Batch::quad` does.
fn quad(faces: &mut Vec<[Vector3; 3]>, [a, b, c, d]: [Vector3; 4]) {
    faces.extend([[a, b, c], [a, c, d]]);
}
/// As `subway_entrances` lays it, which the test below compares. The new exits
/// with a forecourt of their own and those in the front of a station are left out.
fn laid(line: &str, land: &dyn Land, e: &Entry) -> Option<Laid> {
    if front_mouth(line, e.station, e.exit) {
        return None;
    }
    let ([_, highest], [_, high]) = (ground_levels(land, e)?, entrance_levels(land, e)?);
    let (s, c) = js::sin_cos(e.yaw);
    let at = |u: f64, y: f64, v: f64| v3(e.x + c * u + s * v, y, e.z - s * u + c * v);
    let earth = |u: f64, v: f64| {
        let p = at(u, 0., v);
        land.ground(p.x, p.z)
    };
    // Lifted to a pavement far above the ground.
    let raised = high > highest + 0.01;
    if !raised && matches!(exit_shape(e).shape, Shape::Lean(_)) {
        return None;
    }
    let steps = exit_form(e).steps;
    let rise = match steps > 0. {
        true => steps * RISER + 0.02,
        false if e.curb => 0.52,
        false => 0.12,
    };
    let sill = high + rise;
    let pavement = |u: f64, v: f64| at(u, if raised { high } else { earth(u, v) } + 0.05, v);
    let foot = |u: f64, v: f64| if steps > 0. { pavement(u, v) } else { at(u, sill, v) };
    let (half, front, back) = (e.width / 2., -e.length / 2., e.length / 2.);
    let [left, right, ahead, rear] = e.apron;
    let slab = [foot(-half, front), foot(half, front), foot(half, back), foot(-half, back)];
    let edge = [
        pavement(-half - left, front - ahead),
        pavement(half + right, front - ahead),
        pavement(half + right, back + rear),
        pavement(-half - left, back + rear),
    ];
    let mut faces = vec![];
    for (i, distance) in [ahead, right, rear, left].into_iter().enumerate() {
        if distance > 0. {
            let j = (i + 1) % 4;
            quad(&mut faces, [slab[i], slab[j], edge[j], edge[i]]);
        }
    }
    Some(Laid { faces, slab })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Color;
    use crate::material::Mat;
    use crate::model::{Draw, Shape};
    use crate::scene::land::Surface;
    use crate::scene::road_corner::{self, Corner};
    use crate::scene::stations::hall_stands::plain;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::street_materials;
    use crate::scene::subway_entrances::subway_entrances;

    fn tint(c: u32) -> [f32; 3] {
        Color::of(c).to_array().map(|v| v as f32)
    }
    fn exits() -> impl Iterator<Item = (&'static str, Vector3)> {
        entrances().filter_map(|e| {
            let p = v3(e.x, 0., e.z);
            Some((site(p)?.station, p)).filter(|_| exits::look(p).is_none())
        })
    }

    #[test]
    fn the_other_stations_keep_their_pavement() {
        // As the road builder had them before this table.
        assert_eq!(PLAIN, Paving { blocks: 0xffffff, strip: 0xd4a545, ribs: 0xffffff });
        assert_eq!(paving(v3(0., 0., 0.)), PLAIN);
        let mut seen = std::collections::BTreeSet::new();
        for (station, p) in exits() {
            let look = LOOKS.iter().find(|l| l.0 == station);
            assert_eq!(paving(p), look.map_or(PLAIN, |l| l.1), "{station}");
            seen.extend(look.map(|l| l.0));
        }
        assert_eq!(seen.len(), LOOKS.len(), "{seen:?}");
        assert!(LOOKS.iter().all(|l| l.1 != PLAIN));
        super::super::super::BARE.set(true);
        let bare = exits().all(|(_, p)| paving(p) == PLAIN);
        super::super::super::BARE.set(false);
        assert!(bare);
    }

    /// Roads of the second line of Incheon, whose stations have no `Site`, between
    /// two exits that face each other.
    #[test]
    fn the_pavement_reaches_across_the_road_from_exit_to_exit() {
        let pairs = [("석천사거리", "2", "3", BRICK), ("만수", "1", "4", GREEN), ("석바위시장", "1", "2", GREEN)];
        for (station, a, z, look) in pairs {
            let at = |exit| entrances().find(|e| e.station == station && e.exit == exit).map(|e| [e.x, e.z]).unwrap();
            let ([x0, z0], [x1, z1]) = (at(a), at(z));
            for i in 0..=8 {
                let k = f64::from(i) / 8.;
                assert_eq!(paving(v3(x0 + (x1 - x0) * k, 0., z0 + (z1 - z0) * k)), look, "{station} {i}");
            }
        }
    }

    #[test]
    fn single_exits_have_their_pavement() {
        let mut seen = 0_usize;
        for e in entrances() {
            let p = v3(e.x, 0., e.z);
            let look = EXITS.iter().find(|l| l.0 == e.station && l.1.contains(&e.exit));
            if site(p).is_none() && exits::look(p).is_none() {
                assert_eq!(paving(p), look.map_or(PLAIN, |l| l.2), "{} {}", e.station, e.exit);
                seen += usize::from(look.is_some());
            }
        }
        // All of them, none beside a station that has a `Site`.
        assert_eq!(seen, EXITS.iter().map(|l| l.1.len()).sum::<usize>());
        // Each of them on one line, and none that says nothing.
        let all: std::collections::BTreeSet<_> = EXITS.iter().flat_map(|l| l.1.iter().map(|exit| (l.0, *exit))).collect();
        assert_eq!(all.len(), seen);
        assert!(EXITS.iter().all(|l| l.2 != PLAIN));
    }

    #[test]
    fn corners_and_ribs_follow_the_pavement() {
        for name in ["옥수", "석계", "상봉"] {
            let (_, p) = exits().find(|e| e.0 == name).unwrap();
            let look = paving(p);
            let (ground, street) = (batch(), batch());
            street_materials(&ground.kit);
            street_materials(&street.kit);
            let corner = Corner { at: [p.x, p.z], arms: [[1., 0.], [0., 1.]], size: 6., level: [0.; 3], side: [2.56; 2] };
            road_corner::place(&ground, &street, &corner);
            let colors: Vec<_> = street.finish().draws.iter().flat_map(|d| d.instances.iter().map(|i| i.color)).collect();
            assert_eq!(colors.len(), 2, "{name}");
            assert!(colors.contains(&tint(look.blocks)) && colors.contains(&tint(0xc6c4bd)), "{name} {colors:?}");
            let b = batch();
            street_materials(&b.kit);
            guide(&b, 0., 0., 9., &look, &|t, q, y| v3(p.x + q, y, p.z + t));
            let ribs = b.finish();
            assert!(!ribs.draws.is_empty());
            assert!(ribs.draws.iter().flat_map(|d| &d.instances).all(|i| i.color == tint(look.ribs)), "{name}");
        }
    }

    /// Waves of land with strips of pavement across it, `lift` above the ground.
    struct Waves {
        lift: f64,
    }
    impl Surface for Waves {
        fn ground(&self, x: f64, z: f64) -> f64 {
            20. + 2.5 * js::sin(x * 0.021) + 2. * js::cos(z * 0.027)
        }
    }
    impl Land for Waves {
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            false
        }
        fn paving(&self, x: f64, z: f64) -> f64 {
            let walk = (x + 0.4 * z).rem_euclid(17.) < 3.4;
            if walk { self.ground(x, z) + self.lift } else { f64::NEG_INFINITY }
        }
    }
    /// The paving among the draws, as triangles.
    fn drawn(draws: &[Draw]) -> Vec<[Vector3; 3]> {
        let tone = tint(0xbfbcb6);
        let mut out = vec![];
        for draw in draws.iter().filter(|d| d.material == Mat::TILE && d.instances.len() < 2) {
            let Shape::Standard(g) = &draw.shape else { continue };
            for t in g.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| g.vertices[i as usize]);
                if a.color.iter().zip(tone).all(|(p, q)| (p - q).abs() < 1e-4) {
                    out.push([a.p(), b.p(), c.p()]);
                }
            }
        }
        out
    }
    /// `laid` says how the exits are paved, and nothing but this keeps it like
    /// the drawing.
    #[test]
    fn the_paving_lies_where_the_exits_draw_it() {
        const STATIONS: &str = "오금 송파나루 남성 월드컵경기장 한성백제 개롱 삼각지 낙성대 내방 천왕 종각 중계 아라 봉천";
        fn tile(e: &Entry) -> (i32, i32) {
            ((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32)
        }
        let tiles: std::collections::BTreeSet<_> = entrances().filter(|e| STATIONS.split(' ').any(|s| s == e.station)).map(|e| tile(e)).collect();
        let mut wrong: Vec<String> = vec![];
        let (mut seen, mut raised) = (0_usize, 0_usize);
        // The exits of the web are not lifted to a high pavement, those of the app are.
        plain::set(false);
        for lift in [0.135_f64, 0.7_f64, 2.4_f64] {
            let land = Waves { lift };
            for &tile_ in &tiles {
                let b = batch();
                super::super::super::BARE.set(true);
                subway_entrances(&b, &land, tile_);
                super::super::super::BARE.set(false);
                let line = b.course.line.code.to_string();
                let shown = drawn(&b.finish().draws);
                let exits: Vec<_> = entrances().filter(|e| tile(e) == tile_).collect();
                let all = Aprons(exits.iter().filter_map(|e| laid(&line, &land, e)).collect());
                raised += exits.iter().filter(|e| entrance_levels(&land, e).is_some_and(|l| l[1] > land.ground(e.x, e.z) + 1.5)).count();
                for e in &exits {
                    let grid = || js::through(-9., 9., 0.47);
                    let (mut both, mut one) = (0_usize, 0_usize);
                    for [x, z] in grid().flat_map(|u| grid().map(move |v| [e.x + u, e.z + v])) {
                        let there = shown.iter().filter_map(|t| over(*t, x, z)).max_by(f64::total_cmp);
                        let here = all.0.iter().flat_map(|l| &l.faces).filter_map(|t| over(*t, x, z)).max_by(f64::total_cmp);
                        match (there, here) {
                            (Some(p), Some(q)) if js::abs(p - q) > LEAST => {
                                wrong.push(format!("{} {} lift {lift}: {q:.2} for {p:.2} at {x:.1} {z:.1}", e.station, e.exit));
                            }
                            (Some(_), Some(_)) => both += 1,
                            (None, None) => {}
                            _ => one += 1,
                        }
                    }
                    // A point on an edge may fall to either side.
                    if one * 50 > both {
                        wrong.push(format!("{} {} lift {lift}: {one} of {both} points on one side only", e.station, e.exit));
                    }
                    seen += usize::from(both > 0);
                }
            }
        }
        plain::set(true);
        assert!(seen > 60_usize && raised > 5_usize, "{seen} {raised}");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }
}
