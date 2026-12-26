//! Pairs of grey cases against the railing of the Gyeongchun viaducts, on the
//! outer side of the track to Chuncheon, after the film xd6NO3G6Lh8 at 1449,
//! 2118 and 2253 s. The case nearer to Chuncheon is the taller one. The film
//! tells the leg, the side and a mast near by, not the metre, so the places are
//! estimates. So are the sizes, read against the gauge of the rails.
use super::super::form::{Form, GLOSSY, MATTE, METAL, Made};
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::WEB_LOOK;
use crate::scene::catenary::{ORIGIN, SPAN};
use crate::scene::rail_ground::rail_decks;
use crate::scene::turnout::Axis;
use crate::scene::verge::bare_edges;
use std::sync::{Arc, LazyLock};

/// The stations around each pair, the first towards Seoul, and metres from it.
const SEEN: [(&str, &str, f64); 3] = [("사릉", "금곡", 2490.), ("금곡", "평내호평", 2846.), ("대성리", "청평", 4845.)];
/// From the outermost track to the middle of the cases: before a railing of the
/// tables, which stands 3.16 m off, and against the one of a bare deck. Its tubes
/// run into the backs of the cases, as these decks are narrower than in the film.
const LINES: [f64; 2] = [2.88, 2.52];
/// Level of the slab beside the ballast.
const FOOT: f64 = -0.51;
/// From the middle of the pair to either case, about 2 m between them.
const APART: f64 = 1.;
/// From the middle of the pair to a mast at least.
const ROOM: f64 = APART + 0.8;

/// Width, height above the rail and depth.
const TALL: [f64; 3] = [0.70, 1.65, 0.32];
const SHORT: [f64; 3] = [0.56, 1.24, 0.32];

/// Tall and short case. X runs along the track, +Z looks at it, p is on the slab.
fn models() -> &'static [Arc<Made>; 2] {
    static MADE: LazyLock<[Arc<Made>; 2]> = LazyLock::new(|| [TALL, SHORT].map(|size| Arc::new(case(size))));
    &MADE
}
fn case([w, top, deep]: [f64; 3]) -> Made {
    const PLINTH: f64 = 0.4;
    const CAP: f64 = 0.07;
    let high = top - FOOT;
    let body = high - PLINTH - CAP;
    let mut f = Form::default();
    f.block(MATTE, 0xa39f96, [0., PLINTH / 2., 0.], [w, PLINTH, deep], 0.);
    f.block(GLOSSY, 0x74828c, [0., PLINTH + body / 2., -0.01], [w - 0.04, body, deep - 0.02], 0.);
    f.block(GLOSSY, 0xb6bfc2, [0., high - CAP / 2., 0.], [w + 0.05, CAP, deep], 0.);
    f.block(METAL, 0x9aa1a1, [w * 0.36, PLINTH + body * 0.5, deep / 2. - 0.017], [0.03, 0.12, 0.014], 0.);
    f.done()
}

/// Middles of the pairs, the same for both directions.
fn places(c: &Course) -> Vec<f64> {
    if c.line.code != "Kf" {
        return vec![];
    }
    let mut out = vec![];
    for (from, to, on) in SEEN {
        for (p, q) in c.stations.iter().zip(c.stations.iter().skip(1)) {
            let names = (p.stop.name.as_str(), q.stop.name.as_str());
            let st = if names == (from, to) {
                p
            } else if names == (to, from) {
                q
            } else {
                continue;
            };
            // Outwards from the estimate, counted from Seoul.
            let near = js::range(0., 60.).map(|i| on + js::ceil(i / 2.) * 0.5 * if i % 2. == 0. { 1. } else { -1. });
            out.extend(near.map(|s| st.d + c.dir * s).find(|d| roomy(c, *d)));
        }
    }
    out
}
/// Whether the pair stands on a bridge and clear of the masts, which each
/// direction counts from its own start.
fn roomy(c: &Course, d: f64) -> bool {
    let mast = |d: f64| js::abs(d - ORIGIN - js::round((d - ORIGIN) / SPAN) * SPAN);
    mast(d) > ROOM && mast(c.length - d) > ROOM && rail_decks(c).iter().any(|s| d > s.a + 4. && d < s.z - 4.)
}
/// The left of a train to Chuncheon.
fn outside(c: &Course, d: f64, side: f64) -> bool {
    side * c.layout_sign(d) * c.dir < 0.
}

fn line(c: &Course, d: f64, side: f64) -> f64 {
    let railed = bare_edges(c, d - 3., d + 3., side).is_empty();
    LINES[if railed { 0 } else { 1 }]
}

/// The cases on the edge of a bridge between `a` and `z`.
pub(crate) fn deck_cases(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    if !WEB_LOOK {
        build(b, a, z, side, x0);
    }
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    // Every section looks along the same places and only one builds the pair.
    for middle in places(c).into_iter().filter(|d| *d >= a && *d < z && outside(c, *d, side)) {
        let off = line(c, middle, side);
        for (made, way) in models().iter().zip([1., -1.]) {
            let d = middle + way * APART * c.dir;
            let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
            made.set(b, &along_track(b, d, x0(d) + side * off, FOOT, turned));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::form::volume;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Three pairs stand on their bridges at the same places for both
    /// directions, on one side only and clear of every train.
    #[test]
    fn pairs_stand_beside_the_track_to_chuncheon() {
        models().iter().for_each(|made| crate::scene::props::shine::dull_model("deck case", made));
        for made in models() {
            let [low, high] = made.bounds();
            assert!(volume(made) > 0. && low[1].abs() < 1e-3, "{low:?} {high:?}");
            // The tubes of the bare decks, up to 2.662 m, end inside the case.
            let [railed, bare] = LINES;
            assert!(bare - high[2] > 2.35 && bare - low[2] > 2.67 && railed - low[2] < 3.1, "{low:?} {high:?}");
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let rows = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut middles = places(&c);
            assert_eq!(middles.len(), SEEN.len(), "{dir}");
            middles.sort_by(|p, q| (p * dir).total_cmp(&(q * dir)));
            let mut all = vec![];
            for middle in middles {
                assert!(roomy(&c, middle) && !c.tunnel(middle), "{dir} {middle}");
                let mut sides = 0;
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    let b = Batch::new(&c, &kit, "");
                    // Two sections that meet at the pair still build it once.
                    build(&b, middle - 60., middle, side, &outer);
                    build(&b, middle, middle + 60., side, &outer);
                    let draws = b.finish().draws;
                    let stand = |made: &Made| -> Vec<[f64; 2]> {
                        let own = draws.iter().filter(|r| matches!(&r.shape, Shape::Standard(s) if made.first(s)));
                        own.flat_map(|r| &r.instances).map(|i| [0, 2].map(|k| f64::from(i.columns[3][k]))).collect()
                    };
                    let [tall, short] = models().each_ref().map(|made| stand(made));
                    assert_eq!(tall.len(), short.len());
                    if tall.is_empty() {
                        continue;
                    }
                    assert_eq!(tall.len(), 1, "{dir} {middle}");
                    sides += 1;
                    for d in [middle - APART, middle + APART] {
                        let face = outer(d) + side * (line(&c, middle, side) - TALL[2] / 2.);
                        let near = rails(&c, d).into_iter().map(|axis| (axis - face).abs()).fold(f64::INFINITY, f64::min);
                        assert!(near > 2.35, "{dir} {side} {d}: {near}");
                    }
                    all.push([tall[0], short[0]]);
                }
                assert_eq!(sides, 1, "{dir} {middle}");
            }
            all
        });
        for (there, back) in rows[0].iter().zip(&rows[1]) {
            for (p, q) in there.iter().zip(back) {
                let off = (p[0] - q[0]).hypot(p[1] - q[1]);
                assert!(off < 0.5, "{p:?} {q:?}");
            }
        }
    }
}
