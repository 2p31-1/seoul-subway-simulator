//! What stands at the very ends of single Korail platforms beside the railing
//! of `end_gate`. What is there was seen in photographs. Sizes are estimates.
use super::*;

/// Things keep this far from the edges, some 2.5 m from the track.
const FREE: f64 = 0.9;
const BAR: u32 = 0xb4b9bb;

/// Called for both ends of every platform, `way` from the platform to its end.
pub(super) fn dress(b: &Batch, stop: &str, d: f64, way: f64, span: [f64; 2], floor: f64) {
    if bare() || WEB_LOOK {
        return;
    }
    let c = &b.course;
    let last = way == c.dir;
    match stop {
        "159" if last => striped(b, d, way, span, floor),
        "P166" if last => housed(b, d, way, span, floor),
        "102" if !last && c.line.code.starts_with("K1") => warned(b, stop, d, way, span, floor),
        // Only the platform of the inner circle, whose trains come in there.
        "232" | "233" if !last && c.line.code == "K2" && own(c, d, span) == (c.dir > 0.) => warned(b, stop, d, way, span, floor),
        _ => (),
    }
}
/// Whether a platform is that of the trains of the course.
fn own(c: &Course, d: f64, [left, right]: [f64; 2]) -> bool {
    let middle = (left + right) / 2.;
    js::abs(middle) < js::abs(middle - gap_at(c, d))
}

/// A white plate that tells people to stay out, beside the edge of the tracks.
/// Bosan (#19542) has one on both platforms at the end towards Dongducheon, on
/// the wall under the roof, which is a railing here. Guro Digital Complex
/// (#54466) and Daerim (#8014, #54453) have it on the tiles below the window at
/// the end where the trains of the inner circle come in. Daerim has a small
/// notice beside it, here without its words. The sizes are estimates.
fn warned(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    let gap = gap_at(&b.course, d);
    let main = |x: f64| js::min(js::abs(x), js::abs(x - gap));
    let (edge, s) = if main(left) < main(right) { (left, 1.) } else { (right, -1.) };
    // On the railing, or on the tiles below the sill.
    let (wide, y) = if stop == "102" { (0.66, 0.86) } else { (0.6, 0.76) };
    let x = edge + s * (FREE + wide / 2.);
    placed("danger", d, x);
    no_entry(b, d - way * 0.05, way, x, floor + y, wide);
    if stop == "233" {
        let x = x + s * (wide / 2. + 0.22);
        b.box_(Mat::PAINT, d - way * 0.05, x, floor + y + 0.04, 0.3, 0.38, 0.01, 0xe6dcb8);
        b.box_(Mat::PAINT, d - way * 0.057, x, floor + y + 0.13, 0.16, 0.12, 0.004, 0x6f86a8);
        for j in [0., 1., 2.] {
            b.box_(Mat::PAINT, d - way * 0.057, x, floor + y - 0.1 + 0.05 * j, 0.22, 0.014, 0.004, 0x6b6250);
        }
    }
}

/// Steps from the end of a platform down to the ground.
struct Flight {
    stop: &'static str,
    /// At the end towards the last stop of the line, or towards the first.
    last: bool,
    /// Only on the platform of the trains towards the last stop, or the first.
    only: Option<bool>,
    /// The place across the platform, 0 at the main track and 1 at the far side.
    /// On an island between the tracks 0 is the edge of the trains for the last stop.
    at: f64,
}
/// Dowon apart, whose end is an estimate, all are from cab views that tell the
/// ends apart: Cheonmasan (#52804), Samdong (#60793, #8594, #8595), Gonjiam
/// (#60842), Icheon (#60888), Sejongdaewangneung (#60966), Yeoju (#61001) and
/// Gwanggyo (#8923, #54791), behind the landing of `ends_gwanggyo`.
/// Places across the platform are estimates from the same pictures.
/// Those of Gangbyeon, Jamsillaru and Daerim are in `ends_decks`.
static FLIGHTS: [Flight; 9] = [
    Flight { stop: "159", last: true, only: None, at: 0.5 },
    Flight { stop: "P129", last: true, only: Some(false), at: 0.5 },
    Flight { stop: "K412", last: false, only: None, at: 0. },
    Flight { stop: "K412", last: true, only: None, at: 0. },
    Flight { stop: "K415", last: false, only: None, at: 1. },
    Flight { stop: "K417", last: false, only: Some(false), at: 0.5 },
    Flight { stop: "K419", last: false, only: Some(false), at: 0.5 },
    Flight { stop: "K420", last: false, only: None, at: 0.3 },
    Flight { stop: "D19", last: true, only: None, at: 0. },
];
/// The middle of the steps at the end `way` from a platform, if it has any.
pub(super) fn flight(c: &Course, stop: &str, d: f64, way: f64, [left, right]: [f64; 2]) -> Option<f64> {
    // Half the steps with their railing, and what keeps them off the tracks.
    const ROOM: f64 = 0.45 + FREE;
    if bare() || WEB_LOOK && stop != "159" {
        return None;
    }
    let gap = gap_at(c, d);
    let middle = (left + right) / 2.;
    // Whether these are the trains towards the last stop, and their platform.
    let own = js::abs(middle) < js::abs(middle - gap);
    let platform = own == (c.dir > 0.);
    let f = FLIGHTS.iter().find(|f| f.stop == stop && f.last == (way * c.dir > 0.) && f.only.is_none_or(|only| only == platform))?;
    let (low, high) = (left + ROOM, right - ROOM);
    if low > high {
        return Some(middle);
    }
    let main = |x: f64| js::min(js::abs(x), js::abs(x - gap));
    let between = left > js::min(0., gap) && right < js::max(0., gap);
    let from_left = if between { c.dir > 0. } else { main(left) < main(right) };
    let across = (right - left) * f.at;
    Some(js::max(low, js::min(high, if from_left { left + across } else { right - across })))
}

/// Dowon (#18747): slanting stripes of black and yellow on the wall below the
/// end with the steps, on both platforms.
fn striped(b: &Batch, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    const PITCH: f64 = 0.46;
    let (low, high) = (-0.5, floor - 0.18);
    placed("stripes", d, (left + right) / 2.);
    b.box_(Mat::PAINT, d + way * 0.082, (left + right) / 2., (low + high) / 2., right - left, high - low, 0.006, 0xe0ac1e);
    let lean = (high - low) * 0.6;
    let at = |x: f64, y: f64| b.coord(d + way * 0.088, x, y);
    // The height at which a slanting line from `x` at the foot crosses `u`.
    let up = |x: f64, u: f64| js::max(low, js::min(high, low + (u - x) / 0.6));
    let n = js::ceil((right - left + lean) / PITCH);
    for i in js::range(0., n) {
        let p = left - lean + PITCH * i;
        let q = p + PITCH / 2.;
        let cut = |x: f64| js::max(left, js::min(right, x));
        let corners = [(cut(p), up(p, cut(p))), (cut(q), up(q, cut(q))), (cut(q + lean), up(q, cut(q + lean))), (cut(p + lean), up(p, cut(p + lean)))];
        let [e, f, g, h] = corners.map(|(x, y)| at(x, y));
        // Out of the wall, whichever way the line is laid out.
        let out = b.coord(d + way, left, low);
        let near = b.coord(d, left, low);
        let normal = *g.clone().sub(e).cross(*h.clone().sub(f));
        let (e, f, g, h) = if normal.dot(*out.clone().sub(near)) >= 0. { (e, f, g, h) } else { (h, g, f, e) };
        b.quad(Mat::PAINT, e, f, g, h, 0x1d1d1c, 1.);
    }
}

/// Bars in a frame across the platform from `p` to `q`.
pub(super) fn bars(b: &Batch, d: f64, [p, q]: [f64; 2], floor: f64) {
    if q - p < 0.2 {
        return;
    }
    let [p, q] = [p + 0.03, q - 0.03];
    let [flat, steel] = sky(b);
    for y in [1.15, 1.03, 0.12] {
        // Flat towards the train. Smooth steel would throw the headlamps back.
        b.box_(flat, d, (p + q) / 2., floor + y, q - p, 0.05, 0.05, BAR);
    }
    for x in [p, q] {
        b.pole(steel, d, x, floor + 0.575, 0.025, 1.15, BAR);
    }
    let n = js::ceil((q - p) / 0.14);
    for i in js::upto(1., n, 1.) {
        b.pole(steel, d, p + (q - p) * i / n, floor + 0.575, 0.011, 0.91, BAR);
    }
}

/// Neunggok on the Seohae Line (#46971), at the end towards Daegok: bars right
/// across the island in two leaves that meet in the middle. Each has a white
/// plate with a yellow head at its inner end. False where there is a railing.
pub(crate) fn leaves(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) -> bool {
    if bare() || WEB_LOOK || stop != "S12" || way == b.course.dir {
        return false;
    }
    let mid = (left + right) / 2.;
    placed("leaves", d, mid);
    bars(b, d, [left + 0.05, mid - 0.02], floor);
    bars(b, d, [mid + 0.02, right - 0.05], floor);
    for s in [-1., 1.] {
        let x = mid + s * 0.36;
        b.box_(Mat::PAINT, d - way * 0.04, x, floor + 0.62, 0.24, 0.62, 0.012, 0xf0f0ea);
        b.box_(Mat::PAINT, d - way * 0.048, x, floor + 0.855, 0.24, 0.15, 0.004, 0xe6ac20);
    }
    true
}

/// Seonghwan (#52976): a grey hut without windows closes the end, on the right
/// for somebody who faces it. Beside it are bars with a panel that carries the
/// white plate. One end was seen, which one is an estimate.
fn housed(b: &Batch, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    const DEEP: f64 = 2.;
    const HIGH: f64 = 2.7;
    if right - left < 5.5 {
        return;
    }
    let front = d - way * (DEEP + 0.15);
    let middle = (left + right) / 2.;
    // Metres to the right of the middle, facing the end.
    let at = |u: f64| middle + way * u;
    let span = |u: f64, v: f64| [js::min(at(u), at(v)), js::max(at(u), at(v))];
    let side = (right - left) / 2. - FREE;
    let (from, to) = (-0.3, js::min(side, 2.9));
    let (x, w) = (at((from + to) / 2.), to - from);
    placed("hut", front, x);
    let mid = front + way * DEEP / 2.;
    let [flat, _] = sky(b);
    b.box_(flat, mid, x, floor + HIGH / 2., w, HIGH, DEEP, 0xc3c6c5);
    b.box_(flat, mid, x, floor + HIGH + 0.04, w + 0.12, 0.08, DEEP + 0.12, 0x9a9fa0);
    // The door with its gap, handle and two small plates.
    let face = front - way * 0.008;
    let door = at((from + to) / 2. + 0.25);
    b.box_(Mat::RUBBER, face, door, floor + 1.06, 0.94, 2.1, 0.012, 0x55595a);
    b.box_(Mat::BASE, face - way * 0.008, door, floor + 1.05, 0.9, 2.06, 0.012, 0xbabebd);
    b.box_(Mat::STEEL, face - way * 0.03, at((from + to) / 2. - 0.08), floor + 1.02, 0.03, 0.14, 0.04, 0x6d7275);
    b.box_(Mat::PAINT, face - way * 0.018, door, floor + 1.6, 0.34, 0.2, 0.008, 0xf1f1ee);
    b.box_(Mat::PAINT, face - way * 0.004, at(from + 0.42), floor + 1.72, 0.3, 0.4, 0.012, 0x2a6fae);
    let panel = js::min(1., side + from);
    bars(b, front, span(-side, from - panel), floor);
    bars(b, front, span(from - panel, from), floor);
    no_entry(b, front - way * 0.04, way, at(from - panel / 2.), floor + 0.78, js::min(0.7, panel - 0.2));
    bars(b, front, span(to, side), floor);
}

/// Geumjeong (#7855, #7856, #7862): the white plate on the bars at the end,
/// between the vending machines or the machine room and the edge of Line 1.
/// `wall` is the side of that room and `edge` the edge.
pub(crate) fn danger(b: &Batch, d: f64, way: f64, wall: f64, edge: f64, floor: f64) {
    let room = js::abs(edge - wall) - FREE;
    if bare() || WEB_LOOK || room < 0.6 {
        return;
    }
    let wide = js::min(0.72, room - 0.1);
    let x = wall + js::sign(edge - wall) * (0.05 + wide / 2.);
    placed("danger", d, x);
    no_entry(b, d - way * 0.05, way, x, floor + 0.86, wide);
}

#[cfg(test)]
mod tests {
    use super::super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::pieces::{points, put};
    use crate::scene::props::shine::dull;
    use crate::scene::station::Station;
    use crate::scene::storefronts::testing::batch;
    use crate::seoul::map::on;
    use crate::seoul::network::{Database, seoul_network};

    /// The three flat bars face the headlamps, so they are not of the steel of the round ones.
    #[test]
    fn flat_bars_are_no_mirrors() {
        let b = batch();
        bars(&b, 100_f64, [-2_f64, 2_f64], 1_f64);
        let draws = b.finish().draws;
        let count = |key: Mat| draws.iter().filter(|d| d.material == key).map(|d| d.instances.len()).sum::<usize>();
        let [flat, steel] = sky(&batch());
        assert_eq!(count(flat), 3_usize);
        assert!(count(steel) > 20_usize);
    }

    /// The real stations have these things, trains of both directions see them
    /// in the same place, and nothing comes near a track.
    #[test]
    fn ends_keep_their_place_and_the_tracks_free() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let sites =
            [("K1", "159", "stripes"), ("K1S", "P166", "hut"), ("K1S", "P149", "danger"), ("K4", "443", "danger"), ("Kf", "P129", "steps")];
        let sites = sites.into_iter().chain([("Ki", "S12", "leaves"), ("Kg", "D19", "steps")]);
        let flights = ["K412", "K415", "K417", "K419", "K420"].map(|code| ("Kh", code, "steps"));
        let plates = [("K1", "102", "danger"), ("K2", "232", "danger"), ("K2", "233", "danger")];
        // Everything that is wrong, told at the end.
        let mut wrong: Vec<String> = vec![];
        // As the lines run now, and on the shared map those that are not yet on it.
        let all = sites.chain(flights).chain(plates).flat_map(|row| [(row, false), (row, true)]);
        for ((line, code, name), later) in all.filter(|((line, ..), later)| !later || !on(line)) {
            let mut seen: Vec<Vec<[f64; 2]>> = vec![];
            for dir in [1., -1.] {
                let c = courses(&db, line, dir)[usize::from(later)].clone();
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Some(model) = clear::drawn() else {
                    wrong.push(format!("{line} {dir:+} {code} has no platform ends"));
                    seen.push(vec![]);
                    continue;
                };
                let (c, st) = (&model.c, &model.st);
                let ground = |d: f64, x: f64| {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    [p.x, p.z]
                };
                let list: Vec<_> = model.things.iter().filter(|p| p.0 == name).collect();
                if list.is_empty() {
                    wrong.push(format!("{line} {dir:+} {code} has no {name}"));
                }
                let want: usize = if line == "K2" { 1 } else { 2 };
                if name == "danger" && !matches!(code, "P149" | "443") && list.len() != want {
                    wrong.push(format!("{line} {dir:+} {code}: {} of {name}, not {want}", list.len()));
                }
                seen.push(list.iter().map(|p| ground(p.1, p.2)).collect());
                // Again by themselves, each measured from both tracks.
                let floor = c.line.train.floor - 0.026;
                // The gates of other stations and the case of the hydrant, at this one.
                for &[left, right] in &model.floors {
                    let (b, d) = (Batch::new(c, &kit, "platform end"), st.d + st.half);
                    let drawn = end_gate(&b, "K114", d, 1_f64, [left, right], floor) && tiled_end(&b, d, [left, right], floor);
                    assert!(drawn, "{line} {dir:+} {code}");
                    let axis = c.frame(d);
                    dull("platform end", &b.finish().draws, &kit, Some([axis.dx, axis.dz]));
                    let b = Batch::new(c, &kit, "hydrant");
                    hydrant(&Frame::new(&b, b.coord(d, left, floor), axis.yaw + js::PI / 2_f64));
                    dull("hydrant", &b.finish().draws, &kit, Some([axis.dx, axis.dz]));
                }
                // The least room of all the points, and where.
                let least_of = |model: &crate::model::Model, free: f64| {
                    let mut least: (f64, f64) = (f64::INFINITY, 0.0_f64);
                    for q in points(model) {
                        // The end of the platform that it stands at.
                        let near = |way: f64| {
                            let axis = c.frame(st.d + way * st.half);
                            (q.x - axis.x).hypot(q.z - axis.z)
                        };
                        let d = st.d + if near(1.) < near(-1.) { st.half } else { -st.half };
                        let axis = c.frame(d);
                        let along = d + (q.x - axis.x) * axis.dx + (q.z - axis.z) * axis.dz;
                        let axis = c.frame(along);
                        let x = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * c.layout_sign(along);
                        let spare = js::min(js::abs(x), js::abs(x - gap_at(c, along))) - free;
                        if spare.is_nan() || spare < least.0 {
                            least = (spare, along - st.d);
                        }
                    }
                    least
                };
                let mut least: (f64, f64) = (f64::INFINITY, 0.0_f64);
                for &[left, right] in &model.floors {
                    let b = Batch::new(c, &kit, "platform end");
                    for way in [1., -1.] {
                        let d = st.d + way * st.half;
                        if name == "danger" && matches!(code, "P149" | "443") {
                            let mid = (left + right) / 2.;
                            for edge in [left, right] {
                                danger(&b, d, way, mid + js::sign(edge - mid) * 1.8, edge, floor);
                            }
                        } else if name == "leaves" {
                            leaves(&b, code, d, way, [left, right], floor);
                        } else {
                            end_steps(&b, code, d, way, [left, right], floor);
                        }
                    }
                    // The stripes are paint on the wall, which ends at the edge as the leaves do.
                    let free = if matches!(name, "stripes" | "leaves") { c.line.train.width / 2. + 0.02 } else { 2.35 };
                    let (own, axis) = (b.finish(), c.frame(st.d));
                    dull("platform end", &own.draws, &kit, Some([axis.dx, axis.dz]));
                    let now = least_of(&own, free);
                    if now.0.is_nan() || now.0 < least.0 {
                        least = now;
                    }
                    // A box or a mesh on the track would be seen.
                    if put(c, &kit, [st.d + st.half, 0.0_f64, 1.0_f64]).iter().any(|m| least_of(m, free).0 > 0.0_f64) {
                        wrong.push(format!("{line} {dir:+} {code}: a thing on the track is not seen"));
                    }
                }
                let roomy = least.0 > 0.0_f64;
                if !roomy {
                    wrong.push(format!("{line} {dir:+} {code}: {name} is {:.3} m inside at {:.1}", least.0, least.1));
                }
            }
            // The two tracks beside a wide island are surveyed apart (`clear::SLACK`).
            let slack = if name == "leaves" || line == "K2" || code == "102" { 3.5 } else { 0.6 };
            for (one, two) in [(0, 1), (1, 0)] {
                let near = |p: &[f64; 2]| seen[two].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, js::min);
                let off: f64 = seen[one].iter().map(near).fold(0.0_f64, js::max);
                println!("{line} {code} shared {}: {name} {off:.2} m from the other direction, at most {slack}", later || on(line));
                let same = off < slack;
                if !same {
                    wrong.push(format!("{line} {code}: {name} is {off:.1} m from the one of the other direction"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
