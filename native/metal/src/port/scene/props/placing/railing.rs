//! The railing of the Gyeonggang viaducts from Gyeonggi Gwangju to Gonjiam,
//! after the film y1SC3C0GhiI at 834, 840, 849, 861, 1176, 1182 and 1452 s. Two
//! thick bars run over four thin ones, on plates that are narrow at the top and
//! bow towards the track. Seen on both sides. East of Icheon the decks have
//! another railing, so this one ends with the stretch around Gonjiam. All sizes
//! are estimates from those frames, by the gauge of the rails.
use super::super::form::{Form, GLOSSY, Made};
use super::railing_parts::{POSTS, THIN, tube, within};
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::Sweep;
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

const WHITE: u32 = 0xe6e9e8;
/// From the outermost track to the feet, in the middle of the kerb.
const LINE: f64 = 2.63;
/// As the plain railing had it. The frames leave 1.6 to 2 m open.
const PITCH: f64 = 2.;
/// Height above the rail and radius of each bar.
const BARS: [[f64; 2]; 6] = [[1.20, 0.030], [1.05, 0.026], [0.82, 0.011], [0.70, 0.011], [0.58, 0.011], [0.46, 0.011]];
/// Height, how far the plate stands in towards the track, and its width there.
const PLATE: [[f64; 3]; 7] = [
    [0.28, 0., 0.22],
    [0.38, 0.03, 0.18],
    [0.55, 0.07, 0.155],
    [0.75, 0.08, 0.145],
    [0.95, 0.055, 0.115],
    [1.10, 0.02, 0.085],
    [1.20, 0., 0.065],
];
const THICK: f64 = 0.05;

/// How far the plate stands in at a height.
fn bow(y: f64) -> f64 {
    let i = PLATE.iter().skip(1).position(|p| y <= p[0]).unwrap_or(PLATE.len() - 2);
    let ([low, a, _], [high, b, _]) = (PLATE[i], PLATE[i + 1]);
    a + (b - a) * js::max(0., js::min(1., (y - low) / (high - low)))
}
/// X runs along the track and +Z looks at it. p is on the line of the feet at the height of the rail.
fn plate() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        let ring =
            |&[y, z, w]: &[f64; 3]| [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)].map(|(s, t)| [s * THICK / 2., y, z + t * w / 2.]).to_vec();
        f.loft(GLOSSY, WHITE, &PLATE.iter().map(ring).collect::<Vec<_>>(), [true; 2]);
        Arc::new(f.done())
    });
    MADE.clone()
}

/// Whether the railing at `d` is of this kind.
pub(super) fn seen(c: &Course, d: f64) -> bool {
    c.line.code == "Kh" && matches!(c.nearest(d).stop.code.as_str(), "K413" | "K414" | "K415")
}
/// The railing over the kerb between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn bowed_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2.) {
        return false;
    }
    build(b, a, z, side, x0);
    true
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let line = |d: f64| x0(d) + side * LINE;
    let bar = |b: &Batch, [y, r]: [f64; 2]| {
        let x = side * (LINE - bow(y));
        b.sweep_with(Mat::PAINT, a, z, &tube(x, y, side, r), WHITE, 2., 2.5, Sweep { shift: Some(x0), ..Sweep::default() });
    };
    let (thick, thin) = BARS.split_at(2);
    thick.iter().for_each(|p| bar(b, *p));
    within(b, [a, z], &line, THIN, |b| thin.iter().for_each(|p| bar(b, *p)));
    // Counted from Seoul, so that trains of both directions pass the same posts.
    let c = &*b.course;
    let from = if c.dir > 0. { 0. } else { c.length % PITCH };
    within(b, [a, z], &line, POSTS, |b| {
        for i in js::range(js::ceil((a - from) / PITCH), js::ceil((z - from) / PITCH)) {
            let d = from + i * PITCH;
            let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
            plate().set(b, &along_track(b, d, line(d), 0., turned));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::bare_edges;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// The plates stand on the viaducts between Gwangju and Gonjiam on both
    /// sides, bow towards the track and keep clear of every train. A train the
    /// other way finds them at the same places.
    #[test]
    fn plates_bow_towards_the_track_on_both_sides() {
        assert!(volume(&plate()) > 0. && plate().triangles() < 60);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let rows = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut all = vec![];
            for deck in rail_decks(&c).iter().filter(|s| seen(&c, (s.a + s.z) / 2.)) {
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    for [a, z] in bare_edges(&c, deck.a, deck.z, side).into_iter().filter(|[a, z]| z - a > 10.) {
                        let b = Batch::new(&c, &kit, "");
                        build(&b, a, z, side, &outer);
                        let draws = b.finish().draws;
                        let posts: Vec<_> = draws
                            .iter()
                            .filter(|r| matches!(&r.shape, crate::model::Shape::Standard(s) if plate().has(s)))
                            .flat_map(|r| &r.instances)
                            .collect();
                        assert!((posts.len() as f64 - (z - a) / PITCH).abs() <= 1., "{a} {z}: {}", posts.len());
                        for i in posts {
                            let [x, y, w] = [0, 1, 2].map(|k| f64::from(i.columns[3][k]));
                            let front = [0, 2].map(|k| f64::from(i.columns[2][k]));
                            // The frame of the track nearest to this post, looked up along the deck.
                            let away = |d: f64| {
                                let p = c.place(d, outer(d) * c.layout_sign(d), 0.);
                                [p.x - x, p.y - y, p.z - w]
                            };
                            let gap = |d: f64| away(d)[0].hypot(away(d)[2]);
                            let d = js::range(0., ((z - a) / 0.5).ceil())
                                .map(|k| a + k * 0.5)
                                .min_by(|p, q| gap(*p).total_cmp(&gap(*q)))
                                .unwrap();
                            let to = away(d);
                            assert!(front[0] * to[0] + front[1] * to[2] > 0.9 * gap(d), "{dir} {side} {d}");
                            all.push([x, w]);
                        }
                        // The foremost part of a plate, against every track.
                        let reach = plate().bounds()[1][2];
                        for d in js::upto(a, z, 10.) {
                            let x = outer(d) + side * (LINE - reach);
                            let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                            assert!(near > 2.35, "{dir} {side} {d}: {near}");
                        }
                    }
                }
            }
            all
        });
        let far = |p: &[f64; 2], row: &[[f64; 2]]| row.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
        // A stretch may end a post earlier the other way, so a few have no partner.
        let alone = rows[0].iter().filter(|p| far(p, &rows[1]) > 0.5).count();
        println!("{} and {} posts, {alone} without a partner", rows[0].len(), rows[1].len());
        assert!(rows[0].len() > 1500 && alone * 50 < rows[0].len(), "{alone} of {}", rows[0].len());
    }
}
