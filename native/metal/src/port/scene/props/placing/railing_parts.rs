//! What the railings of the viaducts share: where their posts stand and how far off
//! their parts are drawn. A bar as thin as a finger is narrower than a pixel from
//! some 40 m on, so beyond that only the thick bars stay, and at last not even the posts.
use super::verge::ranged;
use super::*;
use crate::course::Course;
use crate::material::WEB_LOOK;
use crate::scene::geometry::{P, ProfilePoint};
use crate::scene::turnout::Axis;

/// Metres from the end of a piece to the camera, for bars of a few centimetres
/// and for posts and plates.
pub(crate) const THIN: f64 = 60.;
pub(crate) const POSTS: f64 = 200.;

/// Parts of the piece from `a` to `z` that are drawn within `reach` of it.
pub(super) fn within(b: &Batch, [a, z]: [f64; 2], line: Axis, reach: f64, build: impl FnOnce(&Batch)) {
    let mid = (a + z) / 2.;
    ranged(b, b.coord(mid, line(mid), 0.8), "Railing", [0., (z - a) / 2. + reach], build);
}
/// The same for the older railings, which the web draws at any distance. Their rails stay
/// with the caller, so that the railing keeps its lines from far off.
pub(crate) fn thinned(b: &Batch, ends: [f64; 2], line: Axis, reach: f64, build: impl FnOnce(&Batch)) {
    if WEB_LOOK || b.lifted() { build(b) } else { within(b, ends, line, reach, build) }
}
/// Whether walls and fences have a second form for far off. Without it they are drawn in
/// full at any distance.
const FORMS: bool = true;
/// Metres from the end of a section to the camera where the second form takes over. A fold of
/// 0.125 m is one pixel high at 210 m, with 1650 pixels to the unit of the picture (2234 lines
/// at 68 degrees). A mark 0.7 m wide on a wall 15 m to the side is one pixel wide at 130 m in
/// the cab, and at 200 m at the edge of the picture for someone who looks out of a window
/// halfway ahead.
const AWAY: f64 = 240.;
/// Length of the cells for walls that belong to no section, such as those of a street tile.
const CELL: f64 = 240.;

/// Builds a piece in full for near by and once more, with `true`, for far off. One of the
/// two is drawn at a time. All walls of a section change at the same place.
pub(crate) fn two_forms(b: &Batch, [a, z]: [f64; 2], build: impl Fn(&Batch, bool)) {
    if WEB_LOOK || !FORMS || b.lifted() {
        return build(b, false);
    }
    let mid = (a + z) / 2.;
    let (middle, half) = match b.section {
        Some([p, q]) if mid >= p && mid <= q => ((p + q) / 2., (q - p) / 2.),
        _ if z - a > CELL / 4. => (mid, (z - a) / 2.),
        _ => ((js::floor(mid / CELL) + 0.5) * CELL, CELL / 2.),
    };
    b.in_forms(b.coord(middle, 0., 0.8), half + AWAY, build);
}
/// Every `step` metres from `a` to `z`, counted from Seoul, so that trains of
/// both directions pass the same posts.
pub(super) fn steps(c: &Course, a: f64, z: f64, step: f64) -> impl Iterator<Item = f64> {
    let from = if c.dir > 0. { 0. } else { c.length % step };
    js::range(js::ceil((a - from) / step), js::ceil((z - from) / step)).map(move |i| from + i * step)
}
/// The outline of a tube at `x` and `y`.
pub(super) fn tube(x: f64, y: f64, side: f64, r: f64) -> [ProfilePoint; 5] {
    [P(x, y - r), P(x - side * r, y), P(x, y + r), P(x + side * r, y), P(x, y - r)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Mat, Surfaces};
    use crate::model::{Draw, Shape};
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::stations::chowol_viaduct::viaduct_rail;
    use crate::scene::verge::{Barrier, Place, bare_edges, barrier};
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Triangles that a camera `away` from the middle of the piece sees.
    fn seen(draws: &[Draw], away: f64) -> usize {
        let shown = draws.iter().filter(|r| r.range.is_none_or(|g| (g.near..g.far).contains(&away)));
        let count = |r: &Draw| match &r.shape {
            Shape::Standard(g) => (if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() }) / 3 * r.instances.len().max(1),
            _ => 0,
        };
        shown.map(count).sum()
    }
    /// From far off a wall has fewer triangles, but at every distance it is there, and no
    /// part of it is there twice.
    #[test]
    fn walls_have_a_second_form() {
        if WEB_LOOK || !FORMS {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kf", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        let half: f64 = 30.0_f64;
        let mut wrong: Vec<String> = vec![];
        // Style, and the least share of its triangles that goes.
        for (style, least) in [
            ("grey", 0.75_f64),
            ("tan", 0.5_f64),
            ("glass", 0.7_f64),
            ("stoneRib", 0.5_f64),
            ("stained", 0.75_f64),
            ("cableCast", 0.5_f64),
            ("bridgeWall", 0.5_f64),
            ("lowFence", 0.25_f64),
        ] {
            let mut b = Batch::new(&c, &kit, "");
            let (a, z): (f64, f64) = (3000.0_f64, 3000.0_f64 + 2.0_f64 * half);
            b.section = Some([a, z]);
            wall(&b, style, 1.0_f64, [a, z]);
            let draws = b.finish().draws;
            let [near, last]: [usize; 2] = [half + AWAY - 1., half + AWAY + 1.].map(|away| seen(&draws, away));
            println!("{style}: {near} {last}");
            if last == 0 || last as f64 > near as f64 * (1.0_f64 - least) {
                wrong.push(format!("{style}: {near} {last}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    fn wall(b: &Batch, style: &'static str, side: f64, [a, z]: [f64; 2]) {
        let x = |_: f64| side * 5.0_f64;
        let run = Barrier { first: a, last: z, side, style, a, z };
        barrier(b, &run, side, &x, Some(Place { x: &x, lift: &|_| 0.0_f64, deep: 1.0_f64, free: [false; 2] }));
    }
    /// The walls of a section and what else has their materials take one draw for each shape
    /// and material at any distance, and nothing is lost or there twice.
    #[test]
    fn walls_bring_no_draws_of_their_own() {
        if WEB_LOOK || !FORMS {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kf", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for styles in [["grey", "sand"], ["grey", "stoneRib"], ["glass", "lowFence"], ["cableCast", "cableCast"]] {
            let mut b = Batch::new(&c, &kit, "");
            b.section = Some([3000.0_f64, 3060.0_f64]);
            // The walls come in pieces, and a mast and a rail stand beside them.
            for (style, side) in styles.into_iter().zip([-1.0_f64, 1.0_f64]) {
                wall(&b, style, side, [3000.0_f64, 3024.0_f64]);
                wall(&b, style, side, [3024.0_f64, 3060.0_f64]);
            }
            b.box_(Mat::BASE, 3010.0_f64, 0.0_f64, 50.0_f64, 0.3_f64, 7.0_f64, 0.3_f64, 0x808080);
            b.sweep(Mat::STEEL, 3000.0_f64, 3060.0_f64, &[P(0., 60.), P(0.1, 60.)], 0x808080, 1.0_f64, 2.0_f64);
            let high: f64 = c.frame(3010.0_f64).y + 45.0_f64;
            let draws = b.finish().draws;
            let middle = draws.iter().find_map(|r| r.range).expect("no range").center;
            for away in [0.0_f64, 30. + AWAY - 1., 30. + AWAY + 1., 700.0_f64] {
                let shown: Vec<&Draw> = draws.iter().filter(|r| r.range.is_none_or(|g| (g.near..g.far).contains(&away))).collect();
                let mut keys: Vec<(Mat, usize)> = vec![];
                let (mut masts, mut rails): (usize, usize) = (0, 0);
                for r in &shown {
                    let Shape::Standard(g) = &r.shape else { continue };
                    // The meshes of a section are its own, the instances share a shape.
                    let key = (r.material, if r.instances.is_empty() { 0 } else { Arc::as_ptr(g) as usize });
                    if keys.contains(&key) {
                        wrong.push(format!("{styles:?} at {away}: {:?} twice", r.material));
                    }
                    keys.push(key);
                    masts += r.instances.iter().filter(|i| f64::from(i.columns[3][1]) > high).count();
                    rails += g.vertices.iter().filter(|v| r.instances.is_empty() && f64::from(v.position[1]) > high).count();
                }
                println!("{styles:?} at {away}: {} draws", shown.len());
                if masts != 1 || rails != 62 {
                    wrong.push(format!("{styles:?} at {away}: {masts} masts, {rails} points of the rail"));
                }
            }
            if draws.iter().filter_map(|r| r.range).any(|g| g.center != middle) {
                wrong.push(format!("{styles:?}: two centres"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// A station finds its exits, and room for its things, in the list of its boxes. The
    /// posts of a wall are in it once, as they are where a wall is drawn in one form.
    #[test]
    fn walls_leave_their_boxes_in_the_list() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kf", 0, 1.0_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        for style in ["grey", "stoneRib", "lowFence"] {
            let [forms, single] = [false, true].map(|lifted| {
                let b = Batch::new(&c, &kit, "");
                b.boxes.replace(Some(vec![]));
                b.box_(Mat::BASE, 2990.0_f64, 0.0_f64, 1.0_f64, 0.3_f64, 2.0_f64, 0.3_f64, 0x808080);
                let draw = || wall(&b, style, 1.0_f64, [3000.0_f64, 3060.0_f64]);
                // At a height of its own a wall has one form.
                if lifted {
                    b.raised((0, |_, _, _| 0.0_f64), draw)
                } else {
                    draw()
                }
                b.box_(Mat::BASE, 3070.0_f64, 0.0_f64, 1.0_f64, 0.3_f64, 2.0_f64, 0.3_f64, 0x808080);
                b.boxes.take().expect("no list")
            });
            println!("{style}: {} boxes, {} in one form", forms.len(), single.len());
            assert!(single.len() > 10 && forms == single, "{style}");
        }
    }
    fn far(draws: &[Draw], over: f64) -> usize {
        draws.iter().filter(|r| r.range.is_none_or(|g| g.far > over)).count()
    }
    /// From far off the older railings lose their bars first and then their posts. The rails
    /// stay, and a wall keeps all it has.
    #[test]
    fn older_railings_keep_their_rails() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let course = |line: &str| {
            let (plan, tracks) = departure(&data, line, 0, 1., None, None);
            Arc::new(Course::new(&plan.line, 1., &tracks))
        };
        let c = course("Kf");
        let long: f64 = 60.0_f64;
        let mut wrong: Vec<String> = vec![];
        // Style, and whether its bars and its posts go.
        for (style, bars, posts) in [
            ("bars", true, true),
            ("picketFence", true, true),
            ("pipeRail", false, true),
            ("twinRail", false, true),
            ("whiteRail", false, true),
            ("grey", false, false),
            ("lowFence", false, false),
        ] {
            let b = Batch::new(&c, &kit, "");
            let run = Barrier { first: 3000.0_f64, last: 3000.0_f64 + long, side: 1.0_f64, style, a: 3000.0_f64, z: 3000.0_f64 + long };
            barrier(&b, &run, 1.0_f64, &|_| 5.0_f64, Some(Place { x: &|_| 5.0_f64, lift: &|_| 0.0_f64, deep: 1.0_f64, free: [false; 2] }));
            let draws = b.finish().draws;
            let [near, middle, last]: [usize; 3] = [0.0_f64, long / 2. + THIN + 1., long / 2. + POSTS + 1.].map(|over| far(&draws, over));
            println!("{style}: {near} {middle} {last}");
            if last == 0 || (middle < near) != bars || (last < middle) != posts {
                wrong.push(format!("{style}: {near} {middle} {last}"));
            }
        }
        // The four bars of the viaducts of the Suin Line.
        let kd = course("Kd");
        let b = Batch::new(&kd, &kit, "");
        let deck =
            rail_decks(&kd).iter().map(|s| [s.a, s.z]).find(|[a, z]| z - a > long && !bare_edges(&kd, *a, *a + long, 1.0_f64).is_empty());
        let [a, _] = deck.expect("no viaduct");
        viaduct_rail(&b, a, a + long, 1.0_f64, &|_| 5.0_f64);
        let draws = b.finish().draws;
        if far(&draws, long / 2. + POSTS + 1.) == 0 || far(&draws, long / 2. + POSTS + 1.) >= draws.len() {
            wrong.push(format!("four bars: {} of {}", far(&draws, long / 2. + POSTS + 1.), draws.len()));
        }
        // The three tubes on the bare decks of the Gyeongchun Line, as its sections have them.
        let tubes =
            rail_decks(&c).iter().map(|s| (s.a + s.z) / 2.).filter(|d| !super::super::barred_railing::seen(&c, *d) && !c.tunnel(*d)).any(
                |d| {
                    let bare = [-1.0_f64, 1.0_f64].iter().any(|side| bare_edges(&c, d - 5., d + 5., *side).len() == 1);
                    let model = track_section(&c, &kit, d - 5.0_f64, d + 5.0_f64).model;
                    bare && model
                        .draws
                        .iter()
                        .any(|r| r.material == Mat::STEEL && r.range.is_some_and(|g| (POSTS..POSTS + long).contains(&g.far)))
                },
            );
        if !tubes {
            wrong.push("three tubes: no posts with a reach".into());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
