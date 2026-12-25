//! Where the cases and signs of `lineside_kr` stand. `track.rs` asks `cases`
//! at each signal, and the level crossing calls in with the places it has
//! built. The pair of cases was seen between Seobinggo and Hannam and between
//! Gwangun University and Sangbong; that it stands at the signals is an estimate.
use super::super::lineside_kr::{Lineside, Print, mesh};
use super::track::cut_wall;
use super::*;
use crate::course::Course;
use crate::geom::Matrix4;
use crate::scene::catenary::{ORIGIN, SPAN};
use crate::scene::rail_ground::rail_decks;
use crate::scene::rail_signals::places::rails;
use crate::scene::turnout::{Axis, platform_reach};
use crate::scene::verge::barriers;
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
/// thing on the line of the trough whose front looks at the track. False on
/// the stretches that keep the relay case.
pub(super) fn cases(b: &Batch, d: f64, pose: impl Fn(f64) -> Matrix4) -> bool {
    let c = &*b.course;
    let p = c.before(d);
    if !c.stations.get(p.index + 1).is_some_and(|q| paired(&c.line.code, &p.stop.name, &q.stop.name)) {
        return false;
    }
    mesh(Lineside::TallCase, Lod::Mid).set(b, &pose(d - APART));
    mesh(Lineside::ShortCase, Lod::Mid).set(b, &pose(d + APART));
    true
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
        for (kind, way) in [(Lineside::TallCase, -1.), (Lineside::ShortCase, 1.)] {
            put(b, kind, Lod::Mid, d + way * APART * c.dir, x, SHOULDER, -side * js::PI / 2.);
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
/// Whether the trains, platforms, bridges, masts, signals, boards and fences
/// leave room for the pair.
fn roomy(c: &Course, d: f64, side: f64, x: f64) -> bool {
    let [long, deep] = HALF;
    let st = c.nearest(d);
    let mast = js::abs(d - ORIGIN - js::round((d - ORIGIN) / SPAN) * SPAN);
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
        && js::abs(d - st.d) > platform_reach(c, st, d - st.d) + 6.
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
    use super::super::super::trackside_kr::{self, TROUGH, Trackside};
    use super::super::super::verge_kr::{self, Verge};
    use super::super::super::yard_kr::{self, Yard};
    use super::super::crossing_motion::CrossingBarriers;
    use super::super::yard::{HOLD, LIT, blocked};
    use super::*;
    use crate::material::{Mat, Material, Surfaces, mat};
    use crate::model::{Model, Shape};
    use crate::scene::clearance::Clearance;
    use crate::scene::rail_signals::places::mast;
    use crate::scene::road_features::load_road_features;
    use crate::scene::road_rail::rail_crossing;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::seoul_roads::{RoadTile, StreetSource};
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::Streets;
    use crate::scene::verge::verge_land;
    use crate::scene::way::{gap_at, outer_axis, track_section};
    use crate::scene::wayside_plan::SignalRole;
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
        [d, ((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d)]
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
        assert!((middle - st.d).abs() > platform_reach(&c, st, middle - st.d) + 6.);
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
    /// South of Seoksu and before Sangbong the line lies between low walls, which
    /// stand where the trough would run. Outside of them it goes on.
    #[test]
    fn walls_of_a_cutting_take_the_place_of_the_trough() {
        for (line, name, from, to) in [("K1S", "석수", 700., 1500.), ("KfG", "광운대", 900., 1900.)] {
            let c = course(line);
            let st = at(&c, name);
            let models = drive(&c, &Surfaces::open(), &[[st + from, st + to]]);
            let mid = st + (from + to) / 2.;
            let walled = js::through(st + from, st + to, 4.).filter(|d| [-1., 1.].iter().any(|s| cut_wall(&c, *d, outer_axis(&c, *d, *s) + s * LINE))).count();
            println!("{line}: {walled} of {} places have a wall", ((to - from) / 4.) as usize + 1);
            assert!(walled > 0, "{line}");
            let things = [trackside_kr::mesh(Trackside::Trough, Lod::Mid), trackside_kr::mesh(Trackside::RelayCase, Lod::Mid)];
            let cases = [Lineside::TallCase, Lineside::ShortCase].map(|k| mesh(k, Lod::Mid));
            for [d, x] in things.iter().chain(&cases).flat_map(|m| standing(&c, &models, m, mid)) {
                assert!(!cut_wall(&c, d, x), "{line} {} {x}", d - st);
            }
        }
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
        let found = feet(&c, [d - 200., d - 150.]);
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
