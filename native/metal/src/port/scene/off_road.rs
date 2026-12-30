//! Keeps what stands along the line off the carriageways that are drawn on the ground beside
//! it. The app leaves out or moves a road that comes within 3.27 m of a track, but one that
//! runs along the line just past that can hold a fence that stands further out.
use super::gyeongwon_river::{gyeongwon_crossings, pavement};
use super::road_network::Road;
use super::road_rail::level_openings;
use super::seoul_land::SeoulLand;
use super::way::outer_axis;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;
use std::sync::RwLock;

/// Whether a carriageway is drawn on the ground at a point of the map, between two levels
/// and more than some metres inside its edge.
pub type OnRoad = Box<dyn Fn([f64; 2], [f64; 2], f64) -> bool + Send + Sync>;
#[derive(Default)]
struct Drawn(RwLock<Option<OnRoad>>);
/// Like `set_verge_land`, for the sections built from now on.
pub fn set_carriageways(c: &Course, on: OnRoad) {
    *c.memo.get(Drawn::default).0.write().unwrap() = Some(on);
}
/// The answer of the land. Bridges and roads on decks pass overhead, and `blocked` roads are
/// not drawn.
pub fn drawn_at(land: &SeoulLand, [x, z]: [f64; 2], [low, high]: [f64; 2], inside: f64) -> bool {
    let cells = |q: f64| ((q - 50.) / 250.).floor() as i32..=((q + 50.) / 250.).floor() as i32;
    cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)).any(|id| {
        let r = &land.roads[id];
        let (dx, dz) = (r.u - r.x, r.v - r.z);
        let square = dx * dx + dz * dz;
        if r.bridge || r.is_campus() || square < 1. {
            return false;
        }
        let along = ((x - r.x) * dx + (z - r.z) * dz) / square;
        let t = js::max(0., js::min(1., along));
        if js::hypot(&[x - r.x - dx * t, z - r.z - dz * t]) >= r.width * 0.5 - inside {
            return false;
        }
        // The asphalt is cut square a little past both ends. No disc lies round them.
        if js::max(-along, along - 1.) * js::sqrt(square) > js::max(0., asphalt_past(r) - inside) {
            return false;
        }
        let grade = land.grade.profile(id);
        let y = grade.a + (grade.b - grade.a) * t;
        !grade.upper && !grade.overpass && !grade.blocked() && low < y && y < high
    })
}
/// How far the asphalt of a road reaches past its ends (`seoul_roads.rs`). The map leaves out
/// many ways below the tracks, so that a road ends beside the railway.
fn asphalt_past(r: &Road) -> f64 {
    if !r.is_street() {
        return js::min(0.9, r.length() * 0.35);
    }
    let turn = js::max(js::abs(js::tan(r.begin * 0.005)), js::abs(js::tan(r.end * 0.005)));
    0.21 + js::min(r.width * 0.22, r.width * 0.5 * turn)
}
/// Whether the point `x` to the right of the course at `d` lies in such a carriageway.
/// `reach` is the lowest and highest point of what stands there, above the rail.
fn on_carriageway(c: &Course, d: f64, x: f64, reach: [f64; 2], inside: f64) -> bool {
    let known = c.memo.peek(Drawn::default).0.read().unwrap();
    let Some(on) = known.as_ref() else { return false };
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let rail = c.frame(d).y;
    on([p.x, p.z], reach.map(|y| rail + y), inside)
}
/// How far above or below the foot of a plant the road can lie, for the coarse land.
const ROOTS: f64 = 1.5;
/// Whether a plant with its foot at this point of the map would grow out of a carriageway.
pub fn plant_in_road(c: &Course, [x, y, z]: [f64; 3]) -> bool {
    if WEB_LOOK {
        return false;
    }
    let known = c.memo.peek(Drawn::default).0.read().unwrap();
    known.as_ref().is_some_and(|on| on([x, z], [y - ROOTS, y + ROOTS], 0.)) || on_crossing(c, [x, y, z], 0.)
}
/// The crossings between Yongsan and Hannam lay a pavement of their own.
fn on_crossing(c: &Course, [x, y, z]: [f64; 3], inside: f64) -> bool {
    gyeongwon_crossings(c).0.iter().any(|p| {
        let [[a, b, ..], [u, v, ..]] = p.joints;
        // The pavement bends, but not as far out as this.
        if js::hypot(&[x - (a + u) / 2., z - (b + v) / 2.]) > js::hypot(&[u - a, v - b]) || js::abs(y - c.frame(p.d).y) >= ROOTS + 1. {
            return false;
        }
        pavement(c, p).windows(2).any(|ends| {
            let ([a, b], [u, v]) = (ends[0], ends[1]);
            let long = js::hypot(&[u - a, v - b]);
            let (dx, dz) = ((u - a) / long, (v - b) / long);
            let (t, q) = ((x - a) * dx + (z - b) * dz, (z - b) * dx - (x - a) * dz);
            (0. ..long).contains(&t) && js::abs(q) < p.width / 2. - inside
        })
    })
}
/// The same for grass at `d`, `x` to the right of the course and `y` above the rail. Away from
/// the crossings no road at its level comes within 3.2 m of a track.
pub fn grows_in_road(c: &Course, d: f64, x: f64, y: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    let side = js::sign(x);
    let crossing = || {
        level_openings(c).iter().any(|[at, half]| js::abs(d - at) < half + 10.)
            || gyeongwon_crossings(c).0.iter().any(|p| js::abs(d - p.d) < p.reach + 10.)
    };
    if side * (x - outer_axis(c, d, side)) < 3.2 && !crossing() {
        return false;
    }
    let p = c.place(d, x * c.layout_sign(d), y);
    plant_in_road(c, [p.x, p.y, p.z])
}
/// The parts of a fence between `a` and `z` along `x` that stand in no carriageway.
pub fn off_carriageways(c: &Course, a: f64, z: f64, x: impl Fn(f64) -> f64, reach: [f64; 2]) -> Vec<(f64, f64)> {
    const PIECE: f64 = 1.;
    if WEB_LOOK || z <= a || c.memo.peek(Drawn::default).0.read().unwrap().is_none() {
        return vec![(a, z)];
    }
    let n = js::ceil((z - a) / PIECE);
    let at = |i: f64| a + (z - a) * i / n;
    let free: Vec<bool> = js::through(0., n, 1.).map(|i| !on_carriageway(c, at(i), x(at(i)), reach, 0.)).collect();
    let mut out: Vec<(f64, f64)> = vec![];
    for (i, ends) in free.windows(2).enumerate() {
        if !(ends[0] && ends[1]) {
            continue;
        }
        let (u, v) = (at(i as f64), at(i as f64 + 1.));
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, Surfaces, mat};
    use crate::model::{Draw, Shape};
    use crate::scene::avenue_trees::{LEAVES, NEEDLES};
    use crate::scene::clearance::Clearance;
    use crate::scene::cut_sides::long_boxes;
    use crate::scene::far_walls;
    use crate::scene::gyeongui::{CUT_FACE, gyeongui_margin};
    use crate::scene::gyeongwon_river::Crossing;
    use crate::scene::line1_lineside::lineside_walls;
    use crate::scene::off_tracks::{BLIND, ROOM};
    use crate::scene::props::placing::{fence_at, strip_at};
    use crate::scene::road_rail::{OPENED, level_sites};
    use crate::scene::seoul_facades::{FOLIAGE, load_seoul_trees};
    use crate::scene::seoul_land::{LandData, line_roads};
    use crate::scene::stations::bank_scrub::{cut_banks, slope_top};
    use crate::scene::stations::neighbour::{beside_neighbours, wall_parts};
    use crate::scene::verge::{barriers, room_beyond, stands_at};
    use crate::scene::way::{FENCE, FENCE_REACH, track_beside, track_section};
    use crate::scene::wayside::cross_section;
    use crate::scene::yard_joins::join_openings;
    use crate::seoul::city;
    use crate::seoul::map::on;
    use crate::seoul::network::{Database, ROUTES, make_departure};
    use std::collections::{BTreeMap, HashMap};
    use std::sync::{Arc, LazyLock};

    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());
    static MAPS: LazyLock<Arc<LandData>> = LazyLock::new(|| LandData::load().unwrap());

    /// The lines that have rails of their own in the file. The express of line 9 has none.
    fn listed() -> Vec<&'static str> {
        let file: HashMap<String, serde::de::IgnoredAny> = serde_json::from_slice(&city::read("data/seoul.json").unwrap()).unwrap();
        let (listed, without): (Vec<_>, Vec<_>) = ROUTES.iter().map(|r| r.0).partition(|line| file.contains_key(*line));
        assert_eq!(without, ["K9X"]);
        listed
    }
    /// The course as the trains run now and, while the line is not yet on the shared map, there.
    fn courses(line: &str, dir: f64) -> Vec<Arc<Course>> {
        courses_of(&DATA, line, dir)
    }
    fn courses_of(data: &Arc<Database>, line: &str, dir: f64) -> Vec<Arc<Course>> {
        let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
        let maps: &[bool] = if on(line) { &[true] } else { &[false, true] };
        let course = |shared: &bool| {
            let (plan, tracks) = make_departure(data, line, start, dir, None, None, *shared);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        };
        maps.iter().map(course).collect()
    }
    /// The course that the trains of the line run on now.
    fn ridden(line: &str, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { DATA.route(line).stops.len() - 1 };
        let (plan, tracks) = make_departure(&DATA, line, start, dir, None, None, on(line));
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }
    /// The feet of all that this project puts along the line between `a` and `z`: what it is,
    /// the distance, to the right of the course, and its reach above the rail.
    fn feet(c: &Course, a: f64, z: f64) -> Vec<(&'static str, f64, f64, [f64; 2])> {
        let mut out = vec![];
        for run in barriers(c, a, z) {
            let sides = if run.side == 0. { vec![-1., 1.] } else { vec![run.side] };
            for side in sides {
                for (u, v) in wall_parts(c, [run.first, run.last], run.a, run.z, room_beyond(run.style), |d| stands_at(c, &run, side, d).0) {
                    for d in js::through(u, v, 2.) {
                        let (x, reach) = stands_at(c, &run, side, d);
                        out.push((run.style, d, x, reach));
                    }
                }
            }
        }
        for side in [-1., 1.] {
            for d in js::through(a, z, 2.) {
                let outer = outer_axis(c, d, side);
                if join_openings(c, d - 1., d + 1., side).is_empty() {
                    out.extend(strip_at(c, d, side).map(|(x, reach)| ("pale strip", d, x, reach)));
                }
                out.extend(fence_at(c, d, side).map(|[x, y]| ("fence of a cutting", d, outer + side * x, [y, y + 2.])));
                if gyeongui_margin(c, d, side).is_some_and(|m| m.kind == "cut") {
                    out.push(("wall of a cutting", d, outer + side * CUT_FACE, [-0.52, 1.8]));
                }
            }
        }
        for d in js::through(a, z, 2.) {
            out.extend(far_walls::feet(c, d).into_iter().map(|(x, reach)| ("far wall", d, x, reach)));
        }
        out
    }
    /// 벽이 옆 선로에 내주는 자리에는 콘크리트 받침까지 들고, 전차선보다 높은 처마는 들지 않는다.
    #[test]
    fn walls_leave_room_for_their_footing_and_not_for_the_eaves() {
        use crate::scene::off_tracks::ROOM;
        if WEB_LOOK {
            return;
        }
        for style in ["hanyang", "rainbow", "skyGlass"] {
            assert!(room_beyond(style) >= ROOM + 0.17 - 1e-9, "{style}: {}", room_beyond(style));
        }
        let eaves = room_beyond("stained");
        assert!((ROOM + 1.1..ROOM + 1.3).contains(&eaves), "{eaves}");
    }
    /// The map knows the width of a road by its kind only, so a foot this little inside passes.
    const SLACK: f64 = 0.35;
    fn check(lines: &[&str]) {
        if WEB_LOOK {
            println!("not in the look of the web");
            return;
        }
        let mut wrong: Vec<String> = vec![];
        let (mut opened, mut seen) = (0_usize, 0_usize);
        for line in lines {
            for c in [1., -1.].into_iter().flat_map(|dir| courses(line, dir)) {
                let name = format!("{line} {:+} shared {}", c.dir, c.line.shared);
                let open: Vec<f64> = js::through(0., c.length - 60., 60.).filter(|a| !c.tunnel(*a) || !c.tunnel(a + 60.)).collect();
                if open.is_empty() {
                    continue;
                }
                opened += 1;
                let land = SeoulLand::new(&c, &MAPS, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let (mut looked, mut left_out) = (0_usize, 0.);
                let mut bad: BTreeMap<(&str, i64), (usize, f64, f64)> = BTreeMap::new();
                let mut look = |what: &'static str, d: f64, x: f64, reach: [f64; 2], slack: f64| {
                    looked += 1;
                    if !c.tunnel(d) && on_carriageway(&c, d, x, reach, slack) {
                        let row = bad.entry((what, (d / 60.).floor() as i64)).or_insert((0, d, x));
                        row.0 += 1;
                    }
                };
                for a in open {
                    let z = a + 60.;
                    for (what, d, x, reach) in feet(&c, a, z) {
                        look(what, d, x, reach, SLACK);
                    }
                    for side in [-1., 1.] {
                        let x = |d: f64| outer_axis(&c, d, side) + side * FENCE;
                        let parts = off_carriageways(&c, a, z, x, FENCE_REACH);
                        left_out += z - a - parts.iter().map(|(u, v)| v - u).sum::<f64>();
                        // It is asked every metre, so half a metre of a road that crosses can slip in.
                        for d in parts.into_iter().flat_map(|(u, v)| js::through(u, v, 0.5)) {
                            look("wire fence", d, x(d), FENCE_REACH, 0.6);
                        }
                    }
                }
                for cut in cut_banks(&c) {
                    for d in js::through(cut.a, cut.z, 4.) {
                        for out in [5.5, 8., 10.5, 13.] {
                            let Some(top) = slope_top(&c, d, cut.side, out).filter(|top| *top > 0.) else { continue };
                            look("slope", d, outer_axis(&c, d, cut.side) + cut.side * out, [-1.5, top], SLACK);
                        }
                    }
                }
                seen += looked;
                println!("{name}: {looked} feet, {left_out:.0} m where the wire fence would stand in a road");
                for ((what, _), (n, d, x)) in bad {
                    let st = c.nearest(d);
                    wrong.push(format!("{name} {what}: {n} feet from {d:.0} m, {:+.0} m from {}, {x:.1} m to the right", d - st.d, st.stop.name));
                }
            }
        }
        assert!(seen > 0, "nothing was looked at on {opened} courses in the open");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(60)]);
    }

    /// Everything of `feet`, the wire fence and the mapped walls of Line 1 between `a` and `z`:
    /// what it is, the distance and the place to the right of the course.
    fn along(c: &Course, a: f64, z: f64) -> Vec<(&'static str, f64, f64)> {
        let mut out: Vec<_> = feet(c, a, z).into_iter().map(|(what, d, x, _)| (what, d, x)).collect();
        for side in [-1., 1.] {
            let x = |d: f64| outer_axis(c, d, side) + side * FENCE;
            // Where a siding runs in, the whole flank is open.
            let mut from = a;
            let mut openings = join_openings(c, a, z, side);
            openings.sort_by(|p, q| p[0].total_cmp(&q[0]));
            openings.push([z, z]);
            for [p, q] in openings {
                if p - from > 0.05 {
                    let parts = beside_neighbours(c, from, p, x);
                    out.extend(parts.into_iter().flat_map(|(u, v)| js::through(u, v, 1.)).map(|d| ("wire fence", d, x(d))));
                }
                from = js::max(from, q);
            }
        }
        for wall in lineside_walls(c).iter() {
            for pair in wall.pins.windows(2) {
                let ([p, x, _], [q, y, _]) = (pair[0], pair[1]);
                let at = js::through(js::max(a, p), js::min(z, q), 1.).filter(|_| q > a && p < z);
                out.extend(at.map(|d| (wall.style, d, x + (y - x) * (d - p) / (q - p))));
            }
        }
        out
    }
    /// How much of that stands where a train on a side track of the map would pass, with the
    /// cuts of `off_tracks.rs` and without them. Only tracks that the land draws are asked, and
    /// every line in the course that its trains run on now. At least one has to have open track,
    /// and with `some` each of them something for the cuts to do.
    fn check_tracks(lines: &[&str], some: bool) {
        // The walls are cut in pieces of 2 m, so a corner of one comes a little nearer.
        const NEAR: f64 = ROOM - 0.25;
        if WEB_LOOK {
            println!("not in the look of the web");
            return;
        }
        let mut wrong: Vec<String> = vec![];
        let mut ran = 0_usize;
        for line in lines {
            for c in [1., -1.].map(|dir| ridden(line, dir)) {
                let name = format!("{line} {:+}", c.dir);
                let open: Vec<f64> = js::through(0., c.length - 60., 60.).filter(|a| !c.tunnel(*a) || !c.tunnel(a + 60.)).collect();
                if open.is_empty() {
                    continue;
                }
                ran += 1;
                let land = SeoulLand::new(&c, &MAPS, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let [before, now] = [true, false].map(|blind| {
                    BLIND.set(blind);
                    let mut bad: BTreeMap<(&str, i64), (usize, f64, f64)> = BTreeMap::new();
                    for (what, d, x) in open.iter().flat_map(|a| along(&c, *a, a + 60.)) {
                        let (p, rail) = (c.place(d, x * c.layout_sign(d), 0.), c.frame(d).y);
                        if !c.tunnel(d) && land.siding_drawn([p.x, p.z], [rail - 4., rail + 4.], NEAR) {
                            bad.entry((what, (d / 60.).floor() as i64)).or_insert((0, d, x)).0 += 1;
                        }
                    }
                    BLIND.set(false);
                    bad
                });
                println!("{name}: {} stretches on side tracks without the cuts, {} with them", before.len(), now.len());
                if some && before.is_empty() {
                    wrong.push(format!("{name}: no side track was found in the way"));
                }
                for ((what, _), (n, d, x)) in now {
                    let st = c.nearest(d);
                    wrong.push(format!("{name} {what}: {n} feet from {d:.0} m, {:+.0} m from {}, {x:.1} m to the right", d - st.d, st.stop.name));
                }
            }
        }
        assert!(ran > 0, "no line was looked at: {lines:?}");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(60)]);
    }
    /// Lines with side tracks in the way of a fence, each with a test of its own.
    const CROSSED: [&str; 9] = ["K1", "K1S", "K1D", "K1G", "Kd", "Kc", "KcS", "Kf", "KfG"];
    #[test]
    fn nothing_stands_on_a_side_track_of_line_1_to_incheon() {
        check_tracks(&["K1"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_line_1_to_sinchang() {
        check_tracks(&["K1S"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_line_1_to_seodongtan() {
        check_tracks(&["K1D"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_shuttle_to_gwangmyeong() {
        check_tracks(&["K1G"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_suin_bundang_line() {
        check_tracks(&["Kd"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_jungang_line() {
        check_tracks(&["Kc"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_line_from_seoul_station() {
        check_tracks(&["KcS"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_gyeongchun_line() {
        check_tracks(&["Kf"], true);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_gyeongchun_line_from_gwangundae() {
        check_tracks(&["KfG"], true);
    }
    /// One of three parts of all the other lines.
    fn check_others(part: usize) {
        let others = listed().into_iter().filter(|line| !CROSSED.contains(line));
        check_tracks(&others.skip(part).step_by(3).collect::<Vec<_>>(), false);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_first_part_of_the_other_lines() {
        check_others(0);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_second_part_of_the_other_lines() {
        check_others(1);
    }
    #[test]
    fn nothing_stands_on_a_side_track_of_the_third_part_of_the_other_lines() {
        check_others(2);
    }

    /// The trees, bushes and grass that the sections of the track bring, without the roads on
    /// screen, which would leave more of them out.
    fn check_plants(lines: &[&str]) {
        const BLADE: Mat = mat("blade");
        if WEB_LOOK {
            println!("not in the look of the web");
            return;
        }
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        // 계통들이 함께 타는 줄기는 자료 하나에 한 벌이고 땅은 거기에 약하게 붙는다. 함께 도는 다른 시험이 제 땅을 붙였다가
        // 버리면 심을 때 길을 묻지 못하므로, 자료를 따로 읽는다.
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        let (mut opened, mut seen) = (0_usize, 0_usize);
        for line in lines {
            for c in [1., -1.].into_iter().flat_map(|dir| courses_of(&data, line, dir)) {
                let name = format!("{line} {:+} shared {}", c.dir, c.line.shared);
                let open: Vec<f64> = js::through(0., c.length - 60., 60.).filter(|a| !c.tunnel(*a) || !c.tunnel(a + 60.)).collect();
                if open.is_empty() {
                    continue;
                }
                opened += 1;
                let land = SeoulLand::new(&c, &MAPS, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let mut grown = [0_usize; 2];
                for a in open {
                    let mut bad: Vec<[f64; 3]> = vec![];
                    for draw in &track_beside(&c, &kit, a, a + 60., None).model.draws {
                        let grass = draw.material == BLADE;
                        // Trees and bushes that are more than cards. Both of their models count.
                        let whole = [LEAVES, NEEDLES].contains(&draw.material);
                        if !grass && !whole && draw.material != FOLIAGE {
                            continue;
                        }
                        for i in &draw.instances {
                            let [x, y, z] = i.columns[3].map(f64::from);
                            let high = f64::from(i.columns[1][1]);
                            grown[usize::from(grass)] += 1;
                            // `tree` sinks a crown by one of two shares of its height.
                            let sunk = if grass || whole { [0., 0.] } else { [0.078 * high, if high < 6. { 0.27 * high } else { 0.078 * high }] };
                            let reach = [y + sunk[1] - 1.2, y + sunk[0] + 1.2];
                            if drawn_at(&land, [x, z], reach, SLACK) || on_crossing(&c, [x, y + sunk[0], z], SLACK) {
                                bad.push([x, y, z]);
                            }
                        }
                    }
                    if let Some([x, _, z]) = bad.first() {
                        let st = c.nearest(a);
                        wrong.push(format!(
                            "{name}: {} plants from {a:.0} m, {:+.0} m from {}, one at {x:.1} {z:.1}",
                            bad.len(),
                            a - st.d,
                            st.stop.name
                        ));
                    }
                }
                seen += grown[0] + grown[1];
                println!("{name}: {} trees and bushes, {} tufts of grass", grown[0], grown[1]);
            }
        }
        assert!(seen > 0, "nothing was looked at on {opened} courses in the open");
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(60)]);
    }

    /// The middle line of a road over a crossing, half its width and how much longer it is at both ends.
    type Way = ([[f64; 2]; 2], f64, [f64; 2]);
    fn ways(c: &Course, nodes: &[[f64; 2]]) -> Vec<Way> {
        let roads = line_roads(c, &MAPS);
        let mut out = vec![];
        for [x, z] in nodes {
            let [i, j] = [x, z].map(|q| (q / 250.).floor() as i32);
            for id in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).flat_map(|cell| roads.corrected(cell)) {
                let r = &roads[id];
                let meets = |u: f64, v: f64| js::hypot(&[u - x, v - z]) < 1.;
                if !r.bridge && !r.is_campus() && r.length() > 1. && (meets(r.x, r.z) || meets(r.u, r.v)) {
                    out.push(([[r.x, r.z], [r.u, r.v]], r.width / 2., [14., 14.]));
                }
            }
        }
        out
    }
    fn on_way(ways: &[Way], [x, z]: [f64; 2]) -> bool {
        ways.iter().any(|([[a, b], [u, v]], half, past)| {
            let long = js::hypot(&[u - a, v - b]);
            let (dx, dz) = ((u - a) / long, (v - b) / long);
            let (t, q) = ((x - a) * dx + (z - b) * dz, (z - b) * dx - (x - a) * dz);
            (-past[0]..long + past[1]).contains(&t) && js::abs(q) < half - SLACK
        })
    }
    /// The parts of the pavement that is drawn between Yongsan and Hannam.
    fn paved(c: &Course, site: &Crossing) -> [Way; 3] {
        let line = pavement(c, site);
        let past = [[14., 0.], [0., 0.], [0., 14.]];
        [0, 1, 2].map(|i| ([line[i], line[i + 1]], site.width / 2., past[i]))
    }
    /// The road that plants and fences are kept off is the one that is drawn: between each joint and the tracks the
    /// middle of `pavement` lies on the asphalt.
    #[test]
    fn the_pavement_of_a_crossing_is_where_it_is_drawn() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let (mut wrong, mut looked) = (vec![], 0_usize);
        for c in [1., -1.].into_iter().flat_map(|dir| courses("Kc", dir)) {
            for site in &gyeongwon_crossings(&c).0 {
                let a = (site.d / 60.).floor() * 60.;
                let model = track_section(&c, &kit, a, a + 60.).model;
                let rail = c.frame(site.d).y;
                let mut faces: Vec<[[f64; 3]; 3]> = vec![];
                for draw in model.draws.iter().filter(|draw| draw.material == Mat::BASE && draw.instances.is_empty()) {
                    let Shape::Standard(shape) = &draw.shape else { continue };
                    faces.extend(shape.indices.chunks_exact(3).map(|f| [0, 1, 2].map(|i| shape.vertices[f[i] as usize].position.map(f64::from))));
                }
                let covered = |x: f64, z: f64| {
                    faces.iter().filter(|f| f.iter().all(|p| (-0.8..0.1).contains(&(p[1] - rail)))).any(|f| {
                        let turned = [0, 1, 2].map(|i| {
                            let (p, q) = (f[i], f[(i + 1) % 3]);
                            (q[0] - p[0]) * (z - p[2]) - (q[2] - p[2]) * (x - p[0])
                        });
                        // A face on edge has no room for the point.
                        js::abs(turned.iter().sum::<f64>()) > 1e-3 && (turned.iter().all(|v| *v >= 0.) || turned.iter().all(|v| *v <= 0.))
                    })
                };
                let line = pavement(&c, site);
                for (from, to) in [(line[1], line[0]), (line[2], line[3])] {
                    for t in [0.1, 0.3, 0.5, 0.7, 0.9] {
                        let [x, z] = [0, 1].map(|k| from[k] + (to[k] - from[k]) * t);
                        looked += 1;
                        if !covered(x, z) || !on_crossing(&c, [x, rail - 0.3, z], 0.) {
                            wrong.push(format!("{:+} {} ({x:.1}, {z:.1})", c.dir, site.name));
                        }
                    }
                }
            }
        }
        assert!(looked >= 80, "{looked}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Points of the swept walls, fences and wires, and of the long concrete boxes, that stand on
    /// the road beside the tracks, 0.4 to 3.5 m above the rail, as the test at Baengma counts them.
    fn across(c: &Arc<Course>, kit: &Arc<Surfaces>, d: f64, ways: &[Way]) -> [usize; 2] {
        let k = (d / 60.).floor();
        let models = [-1., 0., 1.].map(|i| track_section(c, kit, (k + i) * 60., (k + i + 1.) * 60.).model);
        let swept = |draw: &&Draw| draw.instances.is_empty();
        let mut faces: Vec<[[f64; 3]; 3]> = vec![];
        for draw in models.iter().flat_map(|m| &m.draws).filter(swept) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            faces.extend(shape.indices.chunks_exact(3).map(|f| [0, 1, 2].map(|i| shape.vertices[f[i] as usize].position.map(f64::from))));
        }
        let on_road = |p: [[f64; 3]; 3]| {
            let mut count = 0_usize;
            for (p, q) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                // A long piece can pass over the whole road without a corner on it.
                let n = js::max(1., js::ceil(js::hypot(&[q[0] - p[0], q[2] - p[2]])));
                for i in js::range(0., n) {
                    let [x, y, z] = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * i / n);
                    if !on_way(ways, [x, z]) {
                        continue;
                    }
                    let (at, off) = cross_section(c, x, z, d);
                    let out = js::max(outer_axis(c, at, -1.) - off, off - outer_axis(c, at, 1.));
                    count += usize::from((2.4..12.).contains(&out) && (0.4..3.5).contains(&(y - c.frame(at).y)));
                }
            }
            count
        };
        [faces, long_boxes(&models)].map(|all| all.into_iter().map(on_road).sum())
    }
    /// Every level crossing but Baengma, which has a test of its own (`road_rail.rs`) and only
    /// shows here that the walls are seen, and the three streets and the yard road between
    /// Yongsan and Hannam.
    #[test]
    fn nothing_stands_across_the_road_at_the_other_crossings() {
        let kit = Surfaces::open();
        let (mut wrong, mut seen, mut before, mut looked) = (vec![], 0_usize, 0_usize, 0_usize);
        for line in listed() {
            for c in [1., -1.].into_iter().flat_map(|dir| courses(line, dir)) {
                for (name, nodes, d) in level_sites(&c) {
                    let ways = ways(&c, nodes);
                    if name.starts_with("백마") {
                        OPENED.set(Some(false));
                        before += across(&c, &kit, d, &ways).iter().sum::<usize>();
                        OPENED.set(None);
                        continue;
                    }
                    let [shut, open] = [false, true].map(|open| {
                        OPENED.set(Some(open));
                        (across(&c, &kit, d, &ways), barriers(&c, d - 1., d + 1.).len())
                    });
                    OPENED.set(None);
                    println!("{line} {:+} {name}: {} roads, {shut:?} without the openings, {open:?} with them", c.dir, ways.len());
                    looked += 1;
                    seen += shut.0.iter().sum::<usize>() + shut.1;
                    if ways.is_empty() || open != ([0, 0], 0) {
                        wrong.push(format!("{line} {:+} {name} at {d:.0}: {} roads, {open:?}", c.dir, ways.len()));
                    }
                }
                for site in &gyeongwon_crossings(&c).0 {
                    let found = across(&c, &kit, site.d, &paved(&c, site));
                    println!("{line} {:+} {}: {found:?}", c.dir, site.name);
                    looked += 1;
                    if found != [0, 0] {
                        wrong.push(format!("{line} {:+} {} at {:.0}: {found:?}", c.dir, site.name, site.d));
                    }
                }
            }
        }
        // Without the openings the fences do cross the roads, so the test can see them.
        assert!(looked > 12 && seen > 0 && before > 0, "{looked} {seen} {before}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Each group builds the land of its lines, so they can run apart.
    macro_rules! groups {
        ($($name:ident $plants:ident: $($line:literal)+;)+) => {
            $(#[test]
            fn $name() {
                check(&[$($line),+]);
            }
            #[test]
            fn $plants() {
                check_plants(&[$($line),+]);
            })+
            const NAMED: &[&str] = &[$($($line),+),+];
        };
    }
    groups! {
        nothing_stands_in_a_road_on_line_1 nothing_grows_in_a_road_on_line_1: "K1";
        nothing_stands_in_a_road_on_line_1_south nothing_grows_in_a_road_on_line_1_south: "K1S";
        nothing_stands_in_a_road_on_the_branches_of_line_1 nothing_grows_in_a_road_on_the_branches_of_line_1: "K1D" "K1G";
        nothing_stands_in_a_road_on_the_jungang_line nothing_grows_in_a_road_on_the_jungang_line: "Kc" "KcS";
        nothing_stands_in_a_road_on_the_gyeongchun_line nothing_grows_in_a_road_on_the_gyeongchun_line: "Kf" "KfG";
        nothing_stands_in_a_road_on_the_gyeonggang_line nothing_grows_in_a_road_on_the_gyeonggang_line: "Kh";
        nothing_stands_in_a_road_on_lines_2_and_3 nothing_grows_in_a_road_on_lines_2_and_3: "K2" "K2S" "K3";
        nothing_stands_in_a_road_on_lines_4_and_7 nothing_grows_in_a_road_on_lines_4_and_7: "K4" "K7";
        nothing_stands_in_a_road_on_the_suin_bundang_line nothing_grows_in_a_road_on_the_suin_bundang_line: "Kd";
        nothing_stands_in_a_road_on_the_airport_and_seohae_lines nothing_grows_in_a_road_on_the_airport_and_seohae_lines: "Ke" "Ki";
    }
    /// Every other line, so that a new one is looked at as well.
    fn rest() -> Vec<&'static str> {
        listed().into_iter().filter(|line| !NAMED.contains(line)).collect()
    }
    #[test]
    fn nothing_stands_in_a_road_on_the_other_lines() {
        check(&rest());
    }
    #[test]
    fn nothing_grows_in_a_road_on_the_other_lines() {
        check_plants(&rest());
    }
    /// A road that nothing joins is cut square: what stands past its end is not on it. The map says
    /// which roads end so, since the ways below the tracks are filled in as they are found.
    #[test]
    fn a_road_that_ends_at_the_railway_is_cut_square() {
        if WEB_LOOK {
            return;
        }
        /// How near the railway the roads are looked at.
        const NEAR: f64 = 400.;
        let c = courses("K1", 1.).remove(0);
        let land = SeoulLand::new(&c, &MAPS, &Arc::new(Clearance::new(&c)));
        let on = |[x, z]: [f64; 2]| drawn_at(&land, [x, z], [-1000., 1000.], 0.);
        let around = |[x, z]: [f64; 2]| {
            let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
            cells(x).flat_map(move |i| cells(z).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)).collect::<Vec<_>>()
        };
        let track: Vec<_> = js::upto(0., c.length, 100.).map(|d| c.place(d, 0., 0.)).collect();
        let near = |x: f64, z: f64| track.iter().any(|p| (p.x - x).hypot(p.z - z) < NEAR);
        let (mut ends, mut wrong) = (0, vec![]);
        for id in land.roads.cells().flat_map(|cell| land.roads.corrected(cell)) {
            let r = &land.roads[id];
            let length = r.length();
            if r.width < 6. || r.bridge || r.is_campus() || length < 8. || !near(r.x, r.z) {
                continue;
            }
            for (end, from) in [([r.u, r.v], [r.x, r.z]), ([r.x, r.z], [r.u, r.v])] {
                let ahead = |by: f64| [0, 1].map(|i| end[i] + (end[i] - from[i]) / length * by);
                // Clear of every other road for as far as the points below go.
                let joined = around(end).into_iter().filter(|other| *other != id).any(|other| {
                    let o = &land.roads[other];
                    let (dx, dz) = (o.u - o.x, o.v - o.z);
                    let t = ((end[0] - o.x) * dx + (end[1] - o.z) * dz) / js::max(dx * dx + dz * dz, 1e-9);
                    let t = t.clamp(0., 1.);
                    (end[0] - o.x - dx * t).hypot(end[1] - o.z - dz * t) < o.width / 2. + 10.
                });
                // Roads on decks and those that are not drawn do not count here either.
                if joined || !on(ahead(-1.)) {
                    continue;
                }
                ends += 1;
                let cut = asphalt_past(r);
                for past in [cut + 0.5, cut + 2., 6.] {
                    if on(ahead(past)) {
                        wrong.push(format!("{end:.0?}, {} m wide: {past:.1} m past the end", r.width));
                    }
                }
            }
        }
        println!("{ends} ends");
        assert!(ends > 10, "{ends} ends");
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
        // Singil-ro goes on below the railway from where the street ends on the map.
        assert!([1., 3., 6.].iter().all(|past| on([-5802., 5431. + past])), "the way below the railway at Singil");
    }
    /// The fence leaves out a road at its own level and passes over one that lies deeper.
    #[test]
    fn the_fence_opens_for_a_road_at_its_level() {
        if WEB_LOOK {
            return;
        }
        let c = courses("Kf", 1.).remove(0);
        let (a, line) = (c.stations[3].d + 400., |_: f64| -4.);
        let mid = c.place(a + 30., -4. * c.layout_sign(a + 30.), 0.);
        let (u, v) = (mid.x, mid.z);
        for (deep, gap) in [(0.5, 10.), (3., 0.)] {
            let road = c.frame(a + 30.).y - deep;
            let on =
                move |[x, z]: [f64; 2], [low, high]: [f64; 2], inside: f64| js::hypot(&[x - u, z - v]) < 5. - inside && (low..high).contains(&road);
            set_carriageways(&c, Box::new(on));
            let parts = off_carriageways(&c, a, a + 60., line, FENCE_REACH);
            let left = 60. - parts.iter().map(|(p, q)| q - p).sum::<f64>();
            assert!((left - gap).abs() <= 2., "{deep}: {left} {parts:?}");
        }
    }
}
