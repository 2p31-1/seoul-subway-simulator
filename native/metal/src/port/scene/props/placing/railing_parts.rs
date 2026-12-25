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
    use crate::model::Draw;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::stations::chowol_viaduct::viaduct_rail;
    use crate::scene::verge::{Barrier, Place, bare_edges, barrier};
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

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
