//! Where the cases and signs of `lineside_kr` stand. `track.rs` asks `cases`
//! at each signal, and the level crossing calls in with the places it has
//! built. The pair of cases was seen between Seobinggo and Hannam and between
//! Gwangun University and Sangbong; that it stands at the signals is an estimate.
use super::super::lineside_kr::{Lineside, Print, mesh};
use super::super::trackside_kr::TROUGH;
use super::track::cut_wall;
use super::*;
use crate::course::Course;
use crate::geom::Matrix4;
use crate::scene::catenary::from_mast;
use crate::scene::lane_station::drawn_reach;
use crate::scene::rail_ground::rail_decks;
use crate::scene::rail_signals::places::rails;
use crate::scene::turnout::Axis;
use crate::scene::verge::{barriers, scrub};
use crate::scene::way::outer_axis;
use crate::scene::wayside_plan::{WaysidePlan, WaysideSite};

/// From the middle of a length of the trough to either case, est.
const APART: f64 = 0.7;

/// Whether the two cases were seen between these stations, in either order.
fn paired(line: &str, from: &str, to: &str) -> bool {
    [("Kc", "서빙고", "한남"), ("KfG", "광운대", "상봉")]
        .iter()
        .any(|&(l, a, z)| line.starts_with(l) && ((from, to) == (a, z) || (from, to) == (z, a)))
}
/// Two cases in place of the relay case at `d`. `pose` gives the frame of a
/// thing on the line of the trough whose front looks at the track, on its right
/// (1) or its left (-1) for someone who looks along the distances. False on the
/// stretches that keep the relay case. Seen from the track the tall one is on the
/// left: 59681 from a train to Hannam and 56172 from one to Sangbong.
pub(super) fn cases(b: &Batch, d: f64, right: f64, pose: impl Fn(f64) -> Matrix4) -> bool {
    let Some([tall, short]) = pair_at(b, d, right) else { return false };
    mesh(Lineside::TallCase, Lod::Mid).stained(b, &pose(d + right * APART), tall);
    mesh(Lineside::ShortCase, Lod::Mid).stained(b, &pose(d - right * APART), short);
    true
}
/// The paint of the pair at `d`, None on the stretches that keep the relay case. Over the
/// rails of another line `b` is built on that one, and only the train tells the stretch: the
/// trains from Gwangun University come onto the Gyeongchun Line before Sangbong.
fn pair_at(b: &Batch, d: f64, right: f64) -> Option<[u32; 2]> {
    let on = |c: &Course, d: f64, right: f64| {
        let p = c.before(d);
        let q = c.stations.get(p.index + 1)?;
        paired(&c.line.code, &p.stop.name, &q.stop.name).then(|| paints(c, d, right))
    };
    on(&b.course, d, right).or_else(|| {
        let (train, home) = b.train.as_ref()?;
        let [at, _] = home.back(d, d);
        on(train, at, if home.mirrored() { -right } else { right })
    })
}
/// Whether the pair stands at `d` instead of the relay case.
pub(super) fn paired_at(b: &Batch, d: f64, right: f64) -> bool {
    pair_at(b, d, right).is_some()
}
/// What the paint of the pair is multiplied by. The film DRWXtPhUCZU passes two pairs past
/// Gwangun University at 126 s, just beyond the platforms: first a brown case with a pale
/// one, then a blue grey one with one in a greenish cream. The model has the blue grey and
/// the pale one, as at Seobinggo. The tints are the ratios of the colours in that frame.
/// The pairs further on were not seen, so their place picks one of the two.
const PAINTS: [[u32; 2]; 2] = [[0xd1b799, 0xffffff], [0xffffff, 0xe6e1cf]];
/// Between the signals of the two pairs, 111 and 143 m from the station, and beyond them.
const FILMED: [f64; 2] = [127., 300.];
fn paints(c: &Course, d: f64, right: f64) -> [u32; 2] {
    if c.line.code != "KfG" {
        return [0xffffff; 2];
    }
    let p = c.before(d);
    let from = if c.dir > 0. { p } else { c.stations.get(p.index + 1).unwrap_or(p) };
    let on = js::abs(d - from.d);
    if from.stop.name == "광운대" && on < FILMED[1] {
        return PAINTS[usize::from(on > FILMED[0])];
    }
    // The pair stands in the middle of a length of the trough.
    let own = super::unlike::unit(c, d, right * c.layout_sign(d), js::floor(on / TROUGH));
    PAINTS[usize::from(chance(own, 84, 0.5))]
}

/// Where the two cases stand without a trough, on the stretches of `scrub`:
/// line, stations and metres from the first of them. It is the gap in the
/// bushes of `verge` next to the signal 795 m past Seobinggo. The other signals
/// there stand beside a fence or a wall of creeper that leaves no room. The
/// film does not tell the metre, so the place is an estimate.
const SCRUB: [(&str, &str, &str, f64); 1] = [("Kc", "서빙고", "한남", 782.)];
/// From the outermost track to the middle of the cases, as for the trough.
const LINE: f64 = 2.84;
/// Their foot, a little below the edge of the shoulder.
const SHOULDER: f64 = -0.5;
/// Half the room of the pair along the track and across it.
const HALF: [f64; 2] = [APART + 0.4, 0.28];
/// No part comes nearer to any track centre, as in `track.rs`.
const GAUGE: f64 = 2.35;

/// The two cases beside the scrub between `a` and `z`, on the `side` where
/// `scrub` is true.
pub(crate) fn scrub_cases(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let c = &*b.course;
    // Every section looks along the same places and only one builds the pair.
    for d in scrub_sites(c, side, outer).into_iter().filter(|d| *d >= a && *d < z) {
        let x = outer(d) + side * LINE;
        let p = b.coord(d, x, 0.);
        if b.streets.as_ref().is_some_and(|on| on(p.x, p.z, HALF[0])) {
            continue;
        }
        // As in `cases`.
        let right = side * c.layout_sign(d);
        for (kind, way) in [(Lineside::TallCase, right), (Lineside::ShortCase, -right)] {
            put(b, kind, Lod::Mid, d + way * APART, x, SHOULDER, -side * js::PI / 2.);
        }
    }
}
fn scrub_sites(c: &Course, side: f64, outer: Axis) -> Vec<f64> {
    let mut out = vec![];
    for (line, from, to, on) in SCRUB {
        for (p, q) in c.stations.iter().zip(c.stations.iter().skip(1)) {
            let names = (p.stop.name.as_str(), q.stop.name.as_str());
            let st = if names == (from, to) { p } else if names == (to, from) { q } else { continue };
            if c.line.code == line {
                let near = [0., 1.5, -1.5, 3., -3.].map(|o| st.d + c.dir * (on + o));
                out.extend(near.into_iter().find(|d| roomy(c, *d, side, outer(*d) + side * LINE)));
            }
        }
    }
    out
}
/// `false` lets the grass of the shoulder grow through the pair again.
const MOWN: bool = true;
/// The middle of every pair in the scrub: along the course and to the right of it.
struct Pairs(Vec<[f64; 2]>);
/// Whether a plant with its root at `x`, whose leaves end up to `reach` away from it, would come through the pair.
pub(crate) fn grass_in_cases(c: &Course, d: f64, x: f64, reach: f64) -> bool {
    if WEB_LOOK || !MOWN || !SCRUB.iter().any(|row| c.line.code == row.0) {
        return false;
    }
    let pairs = c.memo.peek(|| {
        let beside = |side: f64| {
            let outer = |d: f64| outer_axis(c, d, side);
            let sites = scrub_sites(c, side, &outer).into_iter().filter(|d| scrub(c, *d, side));
            sites.map(|d| [d, outer(d) + side * LINE]).collect::<Vec<_>>()
        };
        Pairs([-1., 1.].into_iter().flat_map(beside).collect())
    });
    pairs.0.iter().any(|[at, line]| js::abs(d - at) < HALF[0] + reach && js::abs(x - line) < HALF[1] + reach)
}
/// Whether the trains, platforms, bridges, masts, signals, boards and fences
/// leave room for the pair.
fn roomy(c: &Course, d: f64, side: f64, x: f64) -> bool {
    let [long, deep] = HALF;
    let st = c.nearest(d);
    let mast = from_mast(c, d);
    // A board stands up to 4.2 m from where it counts.
    let post = WaysidePlan::of(c).sites_in(d - 8., d + 8.).iter().any(|s| {
        let at = match s {
            WaysideSite::Marker(m) => m.post.unwrap_or(m.d),
            WaysideSite::Signal(h) => h.d,
            WaysideSite::Beacon(_) => return false,
        };
        js::abs(at - d) < long + 0.5
    });
    !post
        && mast > long + 0.35
        && js::abs(d - st.d) > drawn_reach(c, st, d - st.d) + 6.
        && !rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.)
        && !cut_wall(c, d, x)
        && !barriers(c, d - 3., d + 3.).iter().any(|r| r.side == 0. || r.side == side)
        && [d - long, d, d + long].iter().all(|d| !c.tunnel(*d) && !rails(c, *d).into_iter().any(|axis| js::abs(axis - x) < GAUGE + deep))
}

/// The triangle and the octagon beside a road that meets the railway. `yaw`
/// turns their front to the drivers, in the sense of `Batch::face`.
pub(crate) fn crossing_signs(b: &Batch, d: f64, x: f64, yaw: f64) {
    /// Pavement at the foot, below the rail. The post goes deeper.
    const FOOT: f64 = -0.05;
    add_detail(b, b.coord(d, x, 0.), "Crossing signs", |b, lod| {
        put(b, Lineside::CrossingSigns, lod, d, x, FOOT, yaw);
        hang(b, Print::Stop, d, x, FOOT, yaw);
        hang(b, Print::Train, d, x, FOOT, yaw);
    });
}
/// Beacon, lettered lamp and notice on the warning post at `x`.
pub(crate) fn crossing_head(b: &Batch, d: f64, x: f64, yaw: f64) {
    add_detail(b, b.coord(d, x, 0.), "Crossing post", |b, lod| {
        put(b, Lineside::CrossingHead, lod, d, x, 0., yaw);
        hang(b, Print::Letters, d, x, 0., yaw);
    });
}

/// `yaw` 0 looks back at a train that comes along +d.
fn put(b: &Batch, kind: Lineside, lod: Lod, d: f64, x: f64, y: f64, yaw: f64) {
    mesh(kind, lod).put(b, b.coord(d, x, y), b.frame(d).yaw + yaw * b.course.layout_sign(d));
}
fn hang(b: &Batch, print: Print, d: f64, x: f64, y: f64, yaw: f64) {
    let ([w, h], [up, front]) = (print.size(), print.seat());
    b.plate(print.key(b), d, x, y + up, w, h, yaw, front, 0xffffff);
}

#[cfg(test)]
mod tests {
    use super::super::super::form::Made;
    use super::super::super::trackside_kr::{self, Trackside};
    use super::super::super::verge_kr::{self, Verge};
    use super::super::super::yard_kr::{self, Yard};
    use super::super::crossing_motion::CrossingBarriers;
    use super::super::track::{GROUND, WIDE, cable_side};
    use super::super::yard::{HOLD, LIT, blocked};
    use super::*;
    use crate::material::{Mat, Material, Surfaces, mat};
    use crate::model::{Model, Shape};
    use crate::scene::clearance::Clearance;
    use crate::scene::pieces::{Piece, pieces, put};
    use crate::scene::rail_ground::{AIR, carried, ground_beside, shoulder_level};
    use crate::scene::rail_signals::models::{self, mount};
    use crate::scene::rail_signals::places::mast;
    use crate::scene::rail_signals::plan_head;
    use crate::scene::road_features::load_road_features;
    use crate::scene::road_rail::rail_crossing;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::seoul_roads::{RoadTile, StreetSource};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::Streets;
    use crate::scene::verge::verge_land;
    use crate::scene::way::{gap_at, outer_axis, track_section};
    use crate::scene::wayside::drawn_beside;
    use crate::scene::wayside_boards::marker;
    use crate::scene::wayside_plan::{Marker, MarkerKind, Signal, SignalRole};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::collections::HashSet;
    use std::sync::{Arc, LazyLock};

    /// Length of the sections that the world builds.
    const SECTION: f64 = 60.;
    const FOLIAGE: Mat = mat("Seoul foliage");
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());
    static MAPS: LazyLock<Arc<LandData>> = LazyLock::new(|| LandData::load().unwrap());

    fn course(line: &str) -> Arc<Course> {
        let (plan, tracks) = departure(&DATA, line, 0, 1., None, None);
        Arc::new(Course::new(&plan.line, 1., &tracks))
    }
    fn landed(c: &Arc<Course>) -> Arc<SeoulLand> {
        let land = SeoulLand::new(c, &MAPS, &Arc::new(Clearance::new(c)));
        land.attach_verges();
        land
    }
    fn at(c: &Course, name: &str) -> f64 {
        c.stations.iter().find(|s| s.stop.name == name).unwrap_or_else(|| panic!("{} has no {name}", c.line.code)).d
    }
    /// The whole sections that touch these stretches, as in a drive.
    fn drive(c: &Arc<Course>, kit: &Arc<Surfaces>, spans: &[[f64; 2]]) -> Vec<Model> {
        let cells = spans.iter().flat_map(|[a, z]| (a / SECTION).floor() as i64..=(z / SECTION).floor() as i64);
        let mut cells: Vec<i64> = cells.collect();
        cells.sort_unstable();
        cells.dedup();
        cells.into_iter().map(|i| track_section(c, kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model).collect()
    }
    /// Where the objects of one kind stand: along the course and across it.
    fn standing(c: &Course, models: &[Model], made: &Made, near: f64) -> Vec<[f64; 2]> {
        let mut out = vec![];
        for d in models.iter().flat_map(|m| &m.draws) {
            let Shape::Standard(shape) = &d.shape else { continue };
            if made.first(shape) {
                out.extend(d.instances.iter().map(|i| local(c, near, i.columns[3].map(f64::from))));
            }
        }
        out
    }
    fn local(c: &Course, near: f64, [x, _, z]: [f64; 3]) -> [f64; 2] {
        let mut d = near;
        for _ in 0..4 {
            let p = c.frame(d);
            d += (x - p.x) * p.dx + (z - p.z) * p.dz;
        }
        let p = c.frame(d);
        [d, p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d)]
    }
    /// How many of `found` stand within `reach` of `d`.
    fn count(found: &[[f64; 2]], d: f64, reach: f64) -> usize {
        found.iter().filter(|p| (p[0] - d).abs() < reach).count()
    }

    #[test]
    fn pairs_only_where_they_were_seen() {
        for (line, a, z, there) in [
            ("Kc", "서빙고", "한남", true),
            ("Kc", "한남", "서빙고", true),
            ("KfG", "광운대", "상봉", true),
            ("Kc", "이촌", "서빙고", false),
            ("Kf", "중랑", "상봉", false),
        ] {
            assert_eq!(paired(line, a, z), there, "{line} {a}–{z}");
        }
    }
    /// The pair stays apart, within one length of the trough and within the
    /// depth that `track.rs` has found free.
    #[test]
    fn cases_fit_the_place_of_the_relay_case() {
        let half = |kind| mesh(kind, Lod::Near).bounds()[1];
        let (tall, short) = (half(Lineside::TallCase), half(Lineside::ShortCase));
        assert!(tall[0] + short[0] < 2. * APART);
        for size in [tall, short] {
            assert!(APART + size[0] <= TROUGH / 2. && size[2] <= 0.33);
        }
    }
    /// Whoever stands on the track and looks at the pair has the tall case on the left,
    /// whichever way the distances run and on both sides.
    #[test]
    fn the_tall_case_is_on_the_left() {
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { DATA.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&DATA, "Kc", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let d: f64 = (at(&c, "서빙고") + at(&c, "한남")) / 2.0_f64;
            for right in [1.0_f64, -1.0_f64] {
                let b = Batch::new(&c, &Surfaces::open(), "");
                let x: f64 = right * c.layout_sign(d) * 6.0_f64;
                let turned: f64 = if right > 0.0_f64 { js::PI } else { 0.0_f64 };
                assert!(cases(&b, d, right, |d| super::super::track::along_track(&b, d, x, GROUND, turned)), "{dir}: no pair");
                let models = [b.finish()];
                let [tall, short] = [Lineside::TallCase, Lineside::ShortCase].map(|k| standing(&c, &models, &mesh(k, Lod::Mid), d));
                assert!(tall.len() == 1 && short.len() == 1, "{tall:?} {short:?}");
                // On the right side of the track the left hand points along the distances.
                let left: f64 = (tall[0][0] - short[0][0]) * right;
                if (left - 2.0_f64 * APART).abs() > 0.05_f64 {
                    wrong.push(format!("{dir} {right}: {left:.2} m"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Both sets of paint that were seen are used past Gwangun University, the same for both
    /// directions. At Seobinggo the model has the colours of the film.
    #[test]
    fn the_pairs_are_painted_as_they_were_seen() {
        use super::super::shared_ground::courses;
        let ways = [1.0_f64, -1.0_f64].map(|dir| {
            let c = courses(&DATA, "KfG", dir).pop().unwrap();
            let from: f64 = at(&c, "광운대");
            (100..1300)
                .map(|n| {
                    let d: f64 = from + c.dir * (f64::from(n) + 0.5_f64) * TROUGH;
                    // On the left of a train down the line.
                    paints(&c, d, -c.dir)
                })
                .collect::<Vec<_>>()
        });
        assert_eq!(ways[0], ways[1]);
        let brown = ways[0].iter().filter(|p| **p == PAINTS[0]).count();
        assert!((500..700).contains(&brown), "{brown}");
        let c = courses(&DATA, "KfG", 1.0_f64).pop().unwrap();
        let film = [111.0_f64, 143.0_f64].map(|on| paints(&c, at(&c, "광운대") + on, 1.0_f64));
        assert_eq!(film, PAINTS);
        let c = course("Kc");
        assert_eq!(paints(&c, at(&c, "서빙고") + SCRUB[0].3, 1.0_f64), [0xffffff; 2]);
    }
    #[test]
    fn crossing_signs_are_only_drawn_nearby() {
        let b = batch();
        crossing_signs(&b, 500., 8., 0.);
        crossing_head(&b, 500., 7., js::PI / 2.);
        let draws = b.finish().draws;
        assert!(!draws.is_empty());
        assert!(draws.iter().all(|d| d.range.as_ref().is_some_and(|r| r.far <= 80.)));
    }

    /// One pair past Seobinggo, clear of all that the section has beside it.
    #[test]
    fn the_pair_in_the_scrub_is_drawn_and_touches_nothing() {
        let c = course("Kc");
        let kit = Surfaces::open();
        // Without it no bush is planted.
        kit.set("Seoul foliage", Material::standard());
        let d = at(&c, "서빙고") + SCRUB[0].3;
        let models = drive(&c, &kit, &[[d - 5., d + 5.]]);
        let [tall, short] = [Lineside::TallCase, Lineside::ShortCase].map(|k| standing(&c, &models, &mesh(k, Lod::Mid), d));
        assert!(tall.len() == 1 && short.len() == 1, "{tall:?} {short:?}");
        let middle = (tall[0][0] + short[0][0]) / 2.;
        assert!((middle - d).abs() < 3.1 && (tall[0][0] - short[0][0]).abs() > 2. * APART - 0.05);
        let x = tall[0][1];
        for u in [-HALF[0], 0., HALF[0]] {
            let gap = rails(&c, middle + u).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
            assert!(gap - HALF[1] >= GAUGE, "{gap}");
            assert!(!mast(&c, middle + u));
        }
        let st = c.nearest(middle);
        assert!((middle - st.d).abs() > drawn_reach(&c, st, middle - st.d) + 6.);
        // The estimate is that such cases belong to a signal.
        let plan = WaysidePlan::of(&c);
        assert!(plan.sites_in(middle - 20., middle + 20.).iter().any(|s| matches!(s, WaysideSite::Signal(h) if h.role != SignalRole::Circuit)));
        let mut bushes = 0;
        for draw in models.iter().flat_map(|m| &m.draws).filter(|d| d.material == FOLIAGE) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            for i in &draw.instances {
                let points = shape.vertices.iter().map(|v| {
                    let p = *v.p().apply_matrix4(i.matrix());
                    local(&c, middle, [p.x, p.y, p.z])
                });
                let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
                for p in points {
                    for k in 0..2 {
                        (low[k], high[k]) = (low[k].min(p[k]), high[k].max(p[k]));
                    }
                }
                bushes += 1;
                let hit = low[0] < middle + HALF[0] && high[0] > middle - HALF[0] && low[1] < x + HALF[1] && high[1] > x - HALF[1];
                assert!(!hit, "a bush at {low:?} {high:?}, the cases at {middle} {x}");
            }
        }
        assert!(bushes > 0);
        // Nor does anything else stand in the pair, from above the ballast to its top: no wall,
        // post, sign or grass, drawn as a box or as a mesh.
        const HIGH: [f64; 2] = [0.1, 1.];
        let foot: f64 = c.frame(middle).y;
        let inside = |p: &Piece| {
            let far = p.draw.range.as_ref().is_some_and(|r| r.near > 0.0_f64);
            let own = p.origin.map(|at| local(&c, middle, at));
            let own = own.is_some_and(|at| [tall[0], short[0]].iter().any(|q| (at[0] - q[0]).hypot(at[1] - q[1]) < 0.01_f64));
            if far || own || !p.draw.visible || p.draw.material == FOLIAGE || p.draw.material == Mat::SHADOW {
                return false;
            }
            let at = c.place(middle, x * c.layout_sign(middle), 0.0_f64);
            let at = crate::geom::v3(at.x, at.y, at.z);
            let level = |t: &[crate::geom::Vector3; 3]| {
                t.iter().any(|q| q.y > foot + HIGH[0]) && t.iter().any(|q| q.y < foot + HIGH[1]) && {
                    // Within 3 m, before the slower question of the place beside the track.
                    let near = |k: fn(&crate::geom::Vector3) -> f64| {
                        t.iter().any(|q| k(q) > k(&at) - 3.0_f64) && t.iter().any(|q| k(q) < k(&at) + 3.0_f64)
                    };
                    near(|q| q.x) && near(|q| q.z)
                }
            };
            p.triangles().filter(level).any(|t| {
                let t = t.map(|q| local(&c, middle, [q.x, q.y, q.z]));
                let spans = |k: usize, low: f64, high: f64| t.iter().any(|q| q[k] < high) && t.iter().any(|q| q[k] > low);
                spans(0, middle - HALF[0], middle + HALF[0]) && spans(1, x - HALF[1], x + HALF[1])
            })
        };
        let hits: Vec<Mat> = models.iter().flat_map(pieces).filter(|p| inside(p)).map(|p| p.draw.material).collect();
        assert!(hits.is_empty(), "in the pair at {middle:.1}, {x:.2}: {hits:?}");
        for m in &put(&c, &kit, [middle, x, 0.5_f64]) {
            assert!(pieces(m).iter().any(inside), "a thing in the pair is not seen");
        }
    }

    /// No blade of grass comes through the pair, for the trains of both directions. Where the
    /// blades do not reach it the grass grows as before. 다발의 곁에 나는 잡초도 함께 본다.
    #[test]
    fn no_grass_grows_through_the_pair() {
        use crate::scene::flora::WEEDS;
        use crate::scene::geometry::random;
        use crate::scene::verge::{WEED, grass_clump};
        if crate::material::WEB_LOOK {
            return;
        }
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { DATA.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&DATA, "Kc", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut found: Vec<[f64; 2]> = vec![];
            for side in [-1.0_f64, 1.0_f64] {
                let sites = scrub_sites(&c, side, &|d| outer_axis(&c, d, side)).into_iter().filter(|d| scrub(&c, *d, side));
                found.extend(sites.map(|d| [d, side]));
            }
            assert_eq!(found.len(), 1, "{dir}: {found:?}");
            let [middle, side] = found[0];
            let x: f64 = outer_axis(&c, middle, side) + side * LINE;
            let kit = Surfaces::open();
            let (mut grown, mut left_out, mut weeds) = (0_usize, 0_usize, 0_usize);
            for i in -30_i32..=30_i32 {
                for (off, height) in [(0.13_f64, 0.15_f64), (0.3_f64, 0.4_f64), (0.85_f64, 0.7_f64), (-0.7_f64, 0.2_f64)] {
                    let d: f64 = middle + f64::from(i) * 0.1_f64;
                    let b = Batch::new(&c, &kit, "");
                    grass_clump(&b, d, x + side * off, -0.5_f64, height, &random(f64::from(i) * 71.0_f64 + 5.0_f64));
                    let model = b.finish();
                    let tufts = pieces(&model);
                    if tufts.is_empty() {
                        left_out += 1;
                        continue;
                    }
                    grown += 1;
                    for weed in tufts.iter().filter(|p| p.draw.material == WEEDS) {
                        let [u, _, v] = weed.origin.expect("a weed is a model");
                        let wide: f64 = weed.points.iter().map(|p| (p.x - u).hypot(p.z - v)).fold(0.0_f64, f64::max);
                        assert!(wide < WEED + 0.005_f64, "a weed is {wide:.3} m wide to one side");
                        weeds += 1;
                    }
                    let blades = tufts.iter().flat_map(|p| &p.points).map(|p| local(&c, middle, [p.x, p.y, p.z]));
                    let hit = blades.filter(|p| (p[0] - middle).abs() < HALF[0] && (p[1] - x).abs() < HALF[1]).count();
                    assert_eq!(hit, 0, "{dir}: grass {off} aside at {:+.1} m", d - middle);
                }
            }
            println!("{dir:+}: {grown} clumps and {weeds} weeds beside the pair, {left_out} clumps left out");
            assert!(grown > 60 && left_out > 40 && weeds > 0, "{dir}: {grown} {left_out} {weeds}");
        }
    }

    // What follows builds real sections, for a thing that is in the code may
    // still lie behind a branch that returns before it.

    #[test]
    fn cases_are_drawn_between_gwangun_and_sangbong() {
        let c = course("KfG");
        let [from, to] = [at(&c, "광운대"), at(&c, "상봉")];
        let plan = WaysidePlan::of(&c);
        let signals: Vec<f64> = plan.sites_in(from, to).iter().filter_map(|s| if let WaysideSite::Signal(h) = s { Some(h.d) } else { None }).collect();
        let spans: Vec<[f64; 2]> = signals.iter().map(|d| [d - 2., d + 2.]).collect();
        let models = drive(&c, &Surfaces::open(), &spans);
        let mut drawn = vec![];
        for d in signals {
            let [tall, short] = [Lineside::TallCase, Lineside::ShortCase].map(|k| count(&standing(&c, &models, &mesh(k, Lod::Mid), d), d, 5.));
            assert_eq!(tall, short);
            println!("{:.0} m past Gwangun University: {tall}", d - from);
            drawn.extend((tall > 0).then_some(d));
        }
        assert!(!drawn.is_empty());
    }
    /// Before Sangbong the trains from Gwangun University run on the rails of the Gyeongchun
    /// Line, and the sections are built on that line. The pairs stand there as well.
    #[test]
    fn pairs_go_on_over_the_rails_of_another_line() {
        use super::super::shared_ground::courses;
        use crate::seoul::trunk::Home;
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let ways = [1.0_f64, -1.0_f64].map(|dir| {
            let c = courses(&DATA, "KfG", dir).pop().unwrap();
            let [from, to] = [at(&c, "광운대"), at(&c, "상봉")];
            let ends: [f64; 2] = [to - c.dir * 200.0_f64, to - c.dir * 90.0_f64];
            let plan = WaysidePlan::of(&c);
            let sites = plan.sites_in(ends[0].min(ends[1]), ends[0].max(ends[1]));
            let head = |s: &WaysideSite| if let WaysideSite::Signal(h) = s { (h.role != SignalRole::Circuit).then_some(h.d) } else { None };
            let signals: Vec<f64> = sites.iter().filter_map(head).collect();
            let spans: Vec<[f64; 2]> = signals.iter().map(|d| [d - 2.0_f64, d + 2.0_f64]).collect();
            let models = drive(&c, &kit, &spans);
            let cases = [mesh(Lineside::TallCase, Lod::Mid), mesh(Lineside::ShortCase, Lod::Mid), trackside_kr::mesh(Trackside::RelayCase, Lod::Mid)];
            for &d in &signals {
                let found = cases.each_ref().map(|made| count(&standing(&c, &models, made, d), d, 5.0_f64));
                println!("KfG {dir:+} {:.0} m before Sangbong: {found:?}", js::abs(to - d));
                if found != [1, 1, 0] {
                    wrong.push(format!("{dir:+} {:.0} m before Sangbong: {found:?}", js::abs(to - d)));
                }
            }
            if signals.is_empty() {
                wrong.push(format!("{dir:+}: no signal"));
            }
            // The same places on the rails, whichever way the train goes.
            let mut over = 0;
            let paints: Vec<Option<[u32; 2]>> = (1200..1390)
                .map(|n| {
                    let d: f64 = from + c.dir * (f64::from(n) + 0.5_f64) * TROUGH;
                    let home = Home::of(&c, d, d, |_, _, _| true);
                    over += usize::from(home.course.line.code != c.line.code);
                    let mut b = Batch::new(&home.course, &kit, "");
                    b.train = Some((c.clone(), home.clone()));
                    pair_at(&b, home.reference(d), 1.0_f64)
                })
                .collect();
            println!("KfG {dir:+}: {over} places on another line");
            assert!(paints.iter().all(Option::is_some), "{dir:+}");
            paints
        });
        assert_eq!(ways[0], ways[1]);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// South of Seoksu the line lies between low walls, which stand where the trough
    /// would run. Outside of them it goes on. Past Gwangun University the land is open
    /// (`cut_sides.rs`), and only the web has walls there.
    #[test]
    fn walls_of_a_cutting_take_the_place_of_the_trough() {
        let web = crate::material::WEB_LOOK;
        for (line, name, from, to, held) in [("K1S", "석수", 700., 1500., true), ("KfG", "광운대", 900., 1900., web)] {
            let c = course(line);
            let st = at(&c, name);
            let models = drive(&c, &Surfaces::open(), &[[st + from, st + to]]);
            let mid = st + (from + to) / 2.;
            let walled = js::through(st + from, st + to, 4.).filter(|d| [-1., 1.].iter().any(|s| cut_wall(&c, *d, outer_axis(&c, *d, *s) + s * LINE))).count();
            println!("{line}: {walled} of {} places have a wall", ((to - from) / 4.) as usize + 1);
            assert_eq!(walled > 0, held, "{line}");
            let things = [trackside_kr::mesh(Trackside::Trough, Lod::Mid), trackside_kr::mesh(Trackside::RelayCase, Lod::Mid)];
            let cases = [Lineside::TallCase, Lineside::ShortCase].map(|k| mesh(k, Lod::Mid));
            for [d, x] in things.iter().chain(&cases).flat_map(|m| standing(&c, &models, m, mid)) {
                assert!(!cut_wall(&c, d, x), "{line} {} {x}", d - st);
            }
        }
    }
    /// Highest point of the gravel and the grass that are drawn at a place, up to `top`.
    fn bank_below(models: &[Model], [x, z]: [f64; 2], top: f64) -> f64 {
        let mut y = f64::NEG_INFINITY;
        for draw in models.iter().flat_map(|m| &m.draws).filter(|d| d.instances.is_empty() && [Mat::STONE, mat("rail-shoulder"), mat("rail-bank"), mat("dry-soil")].contains(&d.material)) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            for corners in shape.indices.chunks_exact(3) {
                let [p, q, r] = [0, 1, 2].map(|i| shape.vertices[corners[i] as usize].position.map(f64::from));
                let area = (q[0] - p[0]) * (r[2] - p[2]) - (r[0] - p[0]) * (q[2] - p[2]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let v = ((x - p[0]) * (r[2] - p[2]) - (r[0] - p[0]) * (z - p[2])) / area;
                let w = ((q[0] - p[0]) * (z - p[2]) - (x - p[0]) * (q[2] - p[2])) / area;
                let at = p[1] + v * (q[1] - p[1]) + w * (r[1] - p[1]);
                if v >= 0. && w >= 0. && v + w <= 1. && at < top {
                    y = y.max(at);
                }
            }
        }
        y
    }
    /// The lines on banks.
    const BANKS: [&str; 11] = ["K1", "K1S", "K1D", "K1G", "K4", "Kc", "KcS", "Kd", "Kf", "KfG", "Ki"];
    /// The sections that the scenery of a line builds itself.
    fn own_sections(c: &Arc<Course>) -> Vec<[f64; 2]> {
        use crate::scene::way::common;
        use crate::seoul::trunk::Home;
        let all = (0..(c.length / SECTION) as usize).map(|n| [n as f64 * SECTION, (n + 1) as f64 * SECTION]);
        all.filter(|&[a, z]| Arc::ptr_eq(&Home::of(c, a, z, common).course, c)).collect()
    }
    /// How many metres beside the trough have a shoulder that is too narrow for it, though the
    /// other line leaves the trains their room.
    fn narrow(c: &Course, from: f64, to: f64) -> usize {
        let short = js::through(from, to, 1.).filter(|&d| {
            let side = cable_side(c, d);
            let outer = |d: f64| outer_axis(c, d, side);
            let level = shoulder_level(c, d, d + 0.2, side, &outer, LINE + WIDE);
            (0.1..1.).contains(&(GROUND - level))
        });
        short.count()
    }
    /// A lower line beside the bank makes its shoulder narrower. The trough stops there instead
    /// of standing in the air. The three places have had such a line on one map or another. Where
    /// it lies on this one is looked for along all banks. 토막의 끝에 놓인 트로프는 1.5 m까지 다음 토막의 어깨 위로 나가므로,
    /// 거기서는 다음 토막이 그리는 어깨에서 잰다.
    #[test]
    fn the_trough_lies_on_the_shoulder_that_is_drawn() {
        const AIR: f64 = 0.1;
        let pole = trackside_kr::mesh(Trackside::Trough, Lod::Mid);
        /// Sections of each line that are built where the shoulder is narrow.
        const BUILT: usize = 3;
        let (mut wrong, mut lying, mut left_out) = (vec![], 0, 0);
        let mut places: Vec<(Arc<Course>, String, f64, [f64; 2])> = vec![];
        for (line, name, from, to) in [("K1S", "구로", 380., 500.), ("Ki", "곡산", 1480., 1590.), ("Kc", "응봉", 1120., 1240.)] {
            let c = course(line);
            let st = at(&c, name);
            places.push((c, name.into(), st, [from, to]));
        }
        for line in BANKS {
            let c = course(line);
            let found = own_sections(&c).into_iter().filter(|&[a, z]| !c.tunnel((a + z) / 2.) && narrow(&c, a, z) > 4).take(BUILT);
            // Inside of the section, or the next ones would be built as well.
            places.extend(found.map(|[a, z]| (c.clone(), "narrow".into(), a, [0.5, z - a - 0.5])));
        }
        for (c, name, st, [from, to]) in places {
            let line = &*c.line.code;
            let kit = Surfaces::open();
            let models = drive(&c, &kit, &[[st + from, st + to]]);
            // 지은 토막들의 두 끝과, 그 너머의 토막. 너머는 물을 때만 짓는다.
            let ends: [f64; 2] = [((st + from) / SECTION).floor() * SECTION, ((st + to) / SECTION).floor() * SECTION + SECTION];
            let mut next: [Option<Vec<Model>>; 2] = [None, None];
            let narrow = narrow(&c, st + from, st + to);
            let (mut troughs, mut most) = (0, f64::NEG_INFINITY);
            for draw in models.iter().flat_map(|m| &m.draws) {
                if !matches!(&draw.shape, Shape::Standard(shape) if pole.first(shape)) {
                    continue;
                }
                for i in &draw.instances {
                    troughs += 1;
                    for (u, v) in [(-1.45, -0.2), (-1.45, 0.2), (0., -0.2), (0., 0.2), (1.45, -0.2), (1.45, 0.2)] {
                        let p = *v3(u, 0., v).apply_matrix4(i.matrix());
                        let mut air: f64 = p.y - bank_below(&models, [p.x, p.z], p.y + 0.3);
                        if air > AIR {
                            let [d, _] = local(&c, st + (from + to) / 2., [p.x, p.y, p.z]);
                            let over = if d < ends[0] {
                                Some((0_usize, ends[0] - SECTION))
                            } else if d > ends[1] {
                                Some((1_usize, ends[1]))
                            } else {
                                None
                            };
                            if let Some((k, a)) = over.filter(|&(_, a)| a >= 0. && a + SECTION <= c.length) {
                                let beyond = next[k].get_or_insert_with(|| drive(&c, &kit, &[[a + 1., a + SECTION - 1.]]));
                                air = air.min(p.y - bank_below(beyond, [p.x, p.z], p.y + 0.3));
                            }
                        }
                        most = most.max(air);
                        if air > AIR {
                            let [d, x] = local(&c, st + (from + to) / 2., [p.x, p.y, p.z]);
                            wrong.push(format!("{line} {name} {st:.0} {:+.1}, {x:.2}: {air:.2} m of air", d - st));
                        }
                    }
                }
            }
            println!("{line} {name} {st:.0}: {troughs} troughs, at most {most:.3} m of air, {narrow} m too narrow");
            lying += troughs;
            left_out += narrow;
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(lying > 0 && left_out > 0, "{lying} {left_out}");
    }
    /// Nor does a bush hang in the air there. Each that `verge` plants has the bank that is
    /// drawn under its root. How many are left out is counted along all lines on banks.
    #[test]
    fn no_bush_hangs_beside_a_narrow_shoulder() {
        use crate::scene::verge::BUSHES;
        use crate::scene::way::common;
        use crate::seoul::trunk::Home;
        // Only the app leaves them out.
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let (mut wrong, mut lying): (Vec<String>, usize) = (vec![], 0);
        BUSHES.take();
        for (line, name, from, to) in [
            ("K1S", "구로", 380.0_f64, 500.0_f64),
            ("Ki", "곡산", 1480.0_f64, 1590.0_f64),
            ("Kc", "응봉", 1120.0_f64, 1240.0_f64),
        ] {
            let c = course(line);
            let st: f64 = at(&c, name);
            let models = drive(&c, &kit, &[[st + from, st + to]]);
            let (roots, hanging) = BUSHES.take();
            println!("{line} {name}: {} bushes, {hanging} left out", roots.len());
            lying += roots.len();
            for [x, y, z] in roots {
                let air: f64 = y - bank_below(&models, [x, z], y + 0.3_f64);
                if air > AIR + 0.05_f64 {
                    let [d, x] = local(&c, st + (from + to) / 2.0_f64, [x, y, z]);
                    wrong.push(format!("{line} {name} {:+.1}, {x:.2}: {air:.2} m of air", d - st));
                }
            }
        }
        // Several lines run over one trunk. Each of its sections counts once.
        let (mut met, mut all) = (HashSet::new(), 0_usize);
        for line in BANKS {
            let c = course(line);
            let (mut sections, mut hanging) = (0_usize, 0_usize);
            for n in 0..(c.length / SECTION) as usize {
                let home = Home::of(&c, n as f64 * SECTION, (n + 1) as f64 * SECTION, common);
                let (host, [from, to]) = (&home.course, home.span(n as f64 * SECTION, (n + 1) as f64 * SECTION));
                for i in (from / SECTION).floor() as i64..=(to / SECTION).floor() as i64 {
                    let [a, z] = [i, i + 1].map(|i| i as f64 * SECTION);
                    if a < 0.0_f64 || z > host.length || !met.insert((host.line.code.clone(), host.dir > 0.0_f64, i)) {
                        continue;
                    }
                    let narrow = [-1.0_f64, 1.0_f64].into_iter().any(|side| {
                        let outer = |d: f64| outer_axis(host, d, side);
                        // The bank in full is 1.79 m below the rail there.
                        shoulder_level(host, a - 2.5_f64, z + 2.5_f64, side, &outer, 4.9_f64) < -1.8_f64
                    });
                    if narrow && Arc::ptr_eq(&Home::of(host, a, z, common).course, host) {
                        sections += 1;
                        let model = [track_section(host, &kit, a, z).model];
                        let (roots, out) = BUSHES.take();
                        hanging += out;
                        for [x, y, z] in roots {
                            let air: f64 = y - bank_below(&model, [x, z], y + 0.3_f64);
                            if air > AIR + 0.05_f64 {
                                let [d, x] = local(host, a + SECTION / 2.0_f64, [x, y, z]);
                                wrong.push(format!("{} {d:.1}, {x:.2}: {air:.2} m of air", host.line.code));
                            }
                        }
                    }
                }
            }
            println!("{line}: {hanging} bushes left out in {sections} more sections with a narrow bank");
            all += hanging;
        }
        println!("{lying} bushes on the bank at the three places, {all} left out along all lines");
        assert!(lying > 0 && all > 0 && wrong.is_empty(), "{lying} {all} {wrong:#?}");
    }
    /// From the outermost track to a post, as in `post_position`.
    const POST: f64 = 2.17;
    /// Where a lower line beside the bank leaves no shoulder for a post, on either side. They are
    /// looked for on the map: the Suin-Bundang Line lay so beside the Gyeongui-Jungang Line before
    /// Wangsimni until its climb was moved.
    fn low_places(c: &Arc<Course>) -> Vec<[f64; 2]> {
        const PITCH: f64 = 5.;
        let mut out = vec![];
        for [a, z] in own_sections(c) {
            for d in js::range(0., (z - a) / PITCH).map(|i| a + i * PITCH) {
                let low = |side: f64| ground_beside(c, d, outer_axis(c, d, side) + side * POST, 0.122).is_some_and(|y| y < -0.6);
                // The models of the fork south of Guro and of Guil lay a deck there.
                if [-1., 1.].into_iter().any(low) && drawn_beside(c, d).is_empty() {
                    out.extend([-1., 1.].into_iter().filter(|side| low(*side)).map(|side| [d, side]));
                }
            }
        }
        out
    }
    /// Beside the lower road of the other line the concrete goes on to the ground.
    /// The plan has no board at the lowest places, so one of its boards is put there.
    #[test]
    fn boards_reach_the_ground_beside_a_lower_line() {
        let (mut deep, mut wrong) = (0, vec![]);
        let kit = Surfaces::open();
        let kc = course("Kc");
        let board = |s: &WaysideSite| if let WaysideSite::Marker(m) = s { Some(*m).filter(|m| matches!(m.kind, MarkerKind::Grade { .. })) } else { None };
        let board = WaysidePlan::of(&kc).sites.iter().find_map(board).expect("no board");
        for (c, [d, side]) in BANKS.map(course).iter().flat_map(|c| low_places(c).into_iter().map(move |p| (c, p))) {
            let line = &c.line.code;
            let x = outer_axis(c, d, side) + side * POST;
            let Some(ground) = ground_beside(c, d, x, 0.122) else {
                wrong.push(format!("{line} {d:.0}: no ground"));
                continue;
            };
            deep += 1;
            let b = Batch::new(c, &kit, "Boards");
            marker(&b, &Marker { d, post: None, ..board }, x);
            let model = b.finish();
            let boxes = model.draws.iter().filter(|d| d.material == Mat::CEMENT).flat_map(|d| &d.instances);
            let foot = boxes.map(|i| f64::from(i.columns[3][1]) - f64::from(i.columns[1][1]).abs() / 2.).fold(f64::INFINITY, f64::min);
            let air = foot - c.frame(d).y - ground;
            println!("{line} {d:.0} {side:+}: ground {ground:.2}, {air:.2} m of air");
            if air > AIR {
                wrong.push(format!("{line} {d:.0} {side:+}: {air:.2}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(deep > 0);
    }
    /// So does that under the signals, in both of their shapes.
    #[test]
    fn signals_reach_the_ground_beside_a_lower_line() {
        let (mut deep, mut wrong) = (0, vec![]);
        let kit = Surfaces::open();
        for (c, [d, side]) in BANKS.map(course).iter().flat_map(|c| low_places(c).into_iter().map(move |p| (c, p))) {
            let line = &c.line.code;
            // One that the train obeys, whose post stands at the level of its own road.
            let signal = |s: &WaysideSite| if let WaysideSite::Signal(h) = s { Some(*h).filter(|h| !h.reverse && plan_head::applies(c, h)) } else { None };
            let Some(signal) = WaysidePlan::of(c).sites.iter().find_map(signal) else { continue };
            let place = plan_head::Place { x: outer_axis(c, d, side) + side * POST, tall: true, up: None };
            let own = plan_head::site(c, &Signal { d, ..signal }, place, 3, plan_head::MAIN);
            let post = mount::post(own.kind, own.mount).expect("a post");
            let Some(ground) = ground_beside(c, d, own.x, mount::sole(post) / 2.) else {
                wrong.push(format!("{line} {d:.0}: no ground"));
                continue;
            };
            if ground >= own.base - 0.39 - AIR {
                continue;
            }
            deep += 1;
            let b = Batch::new(c, &kit, "Signals");
            models::draw(&b, &own, &mut |_| {});
            let model = b.finish();
            for plain in [false, true] {
                let shown = model.draws.iter().filter(|d| d.material == Mat::CEMENT && d.range.is_some_and(|r| (r.near > 0.) == plain));
                let foot = shown.flat_map(|d| &d.instances).map(|i| f64::from(i.columns[3][1]) - f64::from(i.columns[1][1]).abs() / 2.);
                let air = foot.fold(f64::INFINITY, f64::min) - c.frame(d).y - ground;
                println!("{line} {d:.0} at {:.2}, plain {plain}: ground {ground:.2}, {air:.2} m of air", own.x);
                if air > AIR {
                    wrong.push(format!("{line} {d:.0} {side:+}, plain {plain}: {air:.2}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(deep > 0);
    }
    /// The plain drain, on the side without the cables, and the fence.
    #[test]
    fn drain_and_fence_end_where_the_shoulder_does() {
        let (mut left_out, mut wrong): (f64, Vec<String>) = (0.0_f64, vec![]);
        for c in BANKS.map(course) {
            let line = &c.line.code;
            for ([from, to], side) in own_sections(&c).into_iter().flat_map(|s| [(s, -1.), (s, 1.)]) {
                let outer = |d: f64| outer_axis(&c, d, side);
                for (x, foot) in [(2.91, -0.42), (4.035, -1.575)] {
                    let parts = carried(&c, from, to, side, &outer, x, foot);
                    let kept: f64 = parts.iter().map(|(u, v)| v - u).sum();
                    // It asks the whole of a section first, and only cuts one that is too narrow.
                    if to - from - kept < 0.01 {
                        continue;
                    }
                    println!("{line} {from:.0} {side:+}, {x}: {kept:.0} of {:.0} m", to - from);
                    left_out += to - from - kept;
                    for (u, v) in parts {
                        // The place with the most air under it.
                        let mut worst: Option<(f64, f64)> = None;
                        for d in js::through(u, v, 0.5) {
                            let level = shoulder_level(&c, d, d + 0.2, side, &outer, x);
                            let lies = foot - level < AIR + 0.05;
                            if !lies && worst.is_none_or(|(_, least)| level < least) {
                                worst = Some((d, level));
                            }
                        }
                        if let Some((d, level)) = worst {
                            wrong.push(format!("{line} {side:+}, {x}, {d:.1}: {level:.2} under {foot}"));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(left_out > 0.);
    }
    #[test]
    fn drains_are_drawn_in_the_three_cuttings() {
        let c = course("Kh");
        let kit = Surfaces::open();
        let mut missing = vec![];
        for (name, on) in [("이천", 2967.), ("세종대왕릉", 1326.), ("세종대왕릉", 3435.)] {
            let d = at(&c, name) + on;
            let models = drive(&c, &kit, &[[d, d]]);
            let units = standing(&c, &models, &verge_kr::mesh(Verge::Drain, Lod::Mid), d);
            if units.is_empty() || units.iter().any(|p| p[1] > 0.) {
                missing.push((name, on, units.len()));
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
    }
    /// The place of each door as the films gave it. The bay may be a few off.
    #[test]
    fn doors_are_drawn_in_the_six_walls() {
        let kit = Surfaces::open();
        let mut wrong = vec![];
        for (line, rows) in [
            ("Kf", &[("신내", "갈매", 0.8, 1.), ("갈매", "별내", 0.232, 1.), ("갈매", "별내", 0.416, -1.), ("천마산", "마석", 0.785, -1.)][..]),
            ("Kh", &[("초월", "곤지암", 0.683, -1.), ("초월", "곤지암", 0.707, -1.)][..]),
        ] {
            let c = course(line);
            for &(from, to, part, side) in rows {
                let (a, z) = (at(&c, from), at(&c, to));
                let d = a + (z - a) * part;
                let models = drive(&c, &kit, &[[d - 30., d + 30.]]);
                let mut found = standing(&c, &models, &verge_kr::mesh(Verge::WallDoor, Lod::Mid), d);
                found.retain(|p| (p[0] - d).abs() < 30. && (p[1] - outer_axis(&c, p[0], side)) * side > GAUGE);
                if found.len() != 1 {
                    wrong.push((from, part, found));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
    /// Loads the land of four lines, for the masts stand on it. The one of
    /// Oryu-dong comes from `oryu_yard.rs`. Buildings are not loaded here.
    #[test]
    fn a_ring_mast_is_drawn_at_each_of_the_four_stations() {
        let pole = yard_kr::mesh(Yard::RingMast, Lod::Mid);
        // Feet of the masts that the sections of a stretch bring.
        let feet = |c: &Arc<Course>, span: [f64; 2]| -> Vec<[f64; 3]> {
            let models = drive(c, &Surfaces::open(), &[span]);
            let draws = models.iter().flat_map(|m| &m.draws);
            draws
                .filter(|d| matches!(&d.shape, Shape::Standard(shape) if pole.first(shape)))
                .flat_map(|d| d.instances.iter().map(|i| i.columns[3].map(f64::from)))
                .collect()
        };
        let mut wrong = vec![];
        let c = course("K1");
        let _land = landed(&c);
        let d = at(&c, "오류동");
        let found = feet(&c, [d + 100., d + 150.]);
        if found.len() != 1 {
            wrong.push(format!("오류동: {found:?}"));
        }
        for (line, name, places) in LIT {
            let c = course(line);
            let _land = landed(&c);
            let d = at(&c, name);
            let found = feet(&c, [d - c.dir * HOLD; 2]);
            println!("{name}: rail {:.2}, feet {found:.2?}", c.frame(d).y);
            if found.len() != places.len() {
                wrong.push(format!("{name}: {} masts of {}", found.len(), places.len()));
            }
            let land = verge_land(&c).unwrap();
            for &[x, z] in places {
                let ground = land.ground.as_ref().unwrap()(x, z);
                if !found.iter().any(|p| js::hypot(&[p[0] - x, p[1] - ground, p[2] - z]) < 0.02) {
                    wrong.push(format!("{name}: none on the ground at {x}, {ground:.2}, {z}"));
                }
                let why = blocked(&c, [x, z], d);
                if !why.is_empty() {
                    wrong.push(format!("{name}: at {x}, {z} there is {}", why.join(" and ")));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The crossing north of Baengma belongs to the streets, not to the track.
    #[test]
    fn the_barriers_of_baengma_are_drawn_with_the_street() {
        const NODE: [f64; 2] = [-16353., -10526.];
        load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
        let c = course("Kc");
        let land = landed(&c);
        let kit = Surfaces::open();
        let envelope = land.envelope.clone();
        let source = StreetSource {
            course: c.clone(),
            kit: kit.clone(),
            land: land.clone(),
            clearance: Arc::new(move |x, z, w, l, yaw| envelope.floor(x, z, w, l, yaw)),
            grade: land.grade.clone(),
        };
        let [u, v] = NODE.map(|q| (q / 250.).floor() as i32);
        let around: HashSet<(i32, i32)> = (u - 1..=u + 1).flat_map(|i| (v - 1..=v + 1).map(move |j| (i, j))).collect();
        // Only the tiles with a road that ends at the node.
        let meets = |cell: &(i32, i32)| {
            land.roads.corrected(*cell).any(|id| {
                let r = &land.roads[id];
                [[r.x, r.z], [r.u, r.v]].iter().any(|p| js::hypot(&[p[0] - NODE[0], p[1] - NODE[1]]) < 1.) && rail_crossing(&c, r).is_some()
            })
        };
        let mut drawn = 0;
        for cell in around.iter().filter(|cell| meets(cell)) {
            let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(around.clone()) };
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let mut tile = RoadTile::new(&source, &grove, *cell, &streets);
            drawn += usize::from(CrossingBarriers::attach(&c, &mut tile.street).is_some());
        }
        assert!(drawn > 0);
        // Between the two roads of the line and beyond them nothing else may stand.
        let d = local(&c, at(&c, "백마") - 397., [NODE[0], 0., NODE[1]])[0];
        assert!((d - at(&c, "백마") + 397.).abs() < 30. && gap_at(&c, d) > 0.);
    }
}
