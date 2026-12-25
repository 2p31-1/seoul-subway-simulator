//! The wire fence at the foot of the cuttings before Icheon and past
//! Sejongdaewangneung, after the film y1SC3C0GhiI at 2031-2040, 2829, 2835 and 2838 s:
//! pale concrete posts on the low kerb, bent towards the track at the top, with grey
//! green netting between them, on both sides. At 2022-2028 and 2832 s the slopes
//! come down without it, and so do the other cuttings. All sizes are estimates from
//! those frames. The ends were divided between the seconds of the film and may be
//! 60 m off.
use super::super::form::{Form, MATTE, Made};
use super::railing_parts::{POSTS, THIN, steps, tube, within};
use super::track::along_track;
use super::*;
use crate::course::Course;
use crate::material::{Mat, Material, Side, WEB_LOOK, mat};
use crate::scene::geometry::{P, Sweep};
use crate::scene::stations::bank_scrub::kerb_top;
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

const NET: Mat = mat("cut-fence-net");
const PALE: u32 = 0xcfcdc3;
/// From the outermost track to the posts, in the middle of the kerb of the slope.
const LINE: f64 = 5.;
const PITCH: f64 = 3.;
const HALF: f64 = 0.07;
/// Height above the kerb and how far the post stands in towards the track.
const POST: [[f64; 2]; 4] = [[-0.12, 0.], [1.95, 0.], [2.12, 0.07], [2.36, 0.28]];
/// Station and metres past it, away from Seoul.
const RUNS: [(&str, [f64; 2]); 3] = [("K416", [7315., 7530.]), ("K419", [1210., 1300.]), ("K419", [1375., 1585.])];

/// The stretches in the course.
fn runs(c: &Course) -> impl Iterator<Item = [f64; 2]> {
    let rows: &[(&str, [f64; 2])] = if WEB_LOOK || c.line.code != "Kh" { &[] } else { &RUNS };
    rows.iter().filter_map(move |&(code, [from, to])| {
        let d = c.stations.iter().find(|s| s.stop.code == code)?.d;
        let (p, q) = (d + c.dir * from, d + c.dir * to);
        Some([js::min(p, q), js::max(p, q)])
    })
}
/// Whether the fence stands at `d`. The bushes of the slope keep behind it there.
pub(crate) fn cut_fenced(c: &Course, d: f64) -> bool {
    runs(c).any(|[a, z]| a <= d && d <= z)
}
/// X runs along the track and +Z looks at it. p is on the kerb.
fn post() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        let ring = |&[y, z]: &[f64; 2]| [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)].map(|(s, t)| [s * HALF, y, z + t * HALF]).to_vec();
        f.loft(MATTE, PALE, &POST.iter().map(ring).collect::<Vec<_>>(), [true; 2]);
        Arc::new(f.done())
    });
    MADE.clone()
}

/// The part of the fence between `a` and `z`.
pub(crate) fn cut_fence(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    for [from, to] in runs(c) {
        let (a, z) = (js::max(a, from), js::min(z, to));
        if z - a > 0.1 && kerb_top(c, (a + z) / 2., side).is_some() {
            build(b, a, z, side, x0);
        }
    }
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    let foot = |d: f64| kerb_top(c, d, side).unwrap_or(0.);
    let height = |d: f64, _: f64, y: f64| foot(d) + y;
    let line = |d: f64| x0(d) + side * LINE;
    let along = Sweep { shift: Some(&line), height: Some(&height), ..Sweep::default() };
    if !b.kit.has(NET) {
        let net = Material {
            opacity: 0.34,
            transparent: true,
            side: Side::Double,
            force_single_pass: true,
            roughness: 0.9,
            metalness: 0.,
            depth_write: false,
            ..Material::standard()
        };
        b.kit.set("cut-fence-net", net);
    }
    // Along the track side of the posts, up to the end of the bend.
    let sheet = POST.map(|[y, z]| P(-side * (z + HALF), js::max(0.04, y)));
    b.sweep_with(NET, a, z, &sheet, 0x93a69e, 2.6, 3., along);
    within(b, [a, z], &line, THIN, |b| {
        for y in [0.06, 1.95] {
            b.sweep_with(Mat::PAINT, a, z, &tube(-side * HALF, y, side, 0.012), 0x9aa59f, 2., 3., along);
        }
    });
    within(b, [a, z], &line, POSTS, |b| {
        for d in steps(c, a, z, PITCH) {
            let turned = if side * c.layout_sign(d) > 0. { js::PI } else { 0. };
            post().set(b, &along_track(b, d, line(d), foot(d), turned));
        }
    });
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

    /// The posts stand on the kerb on both sides of the two cuttings and nowhere else,
    /// lean over the track side without reaching a train, and are the same out and back.
    #[test]
    fn the_fence_stands_on_the_kerb_of_two_cuttings() {
        assert!(volume(&post()) > 0.0_f64 && post().triangles() < 60_usize);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let rows: Vec<Vec<[f64; 2]>> = [1.0_f64, -1.0_f64]
            .into_iter()
            .map(|dir| {
                let start: usize = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
                let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let mut all: Vec<[f64; 2]> = vec![];
                for [a, z] in runs(&c) {
                    for side in [-1.0_f64, 1.0_f64] {
                        let outer = |d: f64| outer_axis(&c, d, side);
                        let b = Batch::new(&c, &kit, "");
                        cut_fence(&b, a - 40.0_f64, z + 40.0_f64, side, &outer);
                        let draws = b.finish().draws;
                        let posts: Vec<[f64; 3]> = draws
                            .iter()
                            .filter(|r| matches!(&r.shape, Shape::Standard(s) if post().has(s)))
                            .flat_map(|r| &r.instances)
                            .map(|i| [0_usize, 1, 2].map(|k| f64::from(i.columns[3][k])))
                            .collect();
                        if (posts.len() as f64 - (z - a) / PITCH).abs() > 1.0_f64 {
                            wrong.push(format!("{dir} {side} {a:.0}: {} posts", posts.len()));
                        }
                        for (d, p) in steps(&c, a, z, PITCH).zip(&posts) {
                            let level: f64 = p[1] - c.frame(d).y;
                            if !(0.4_f64..1.0_f64).contains(&level) {
                                wrong.push(format!("{dir} {side} {d:.0}: foot at {level:.2} m"));
                            }
                            let reach: f64 = outer(d) + side * (LINE - post().bounds()[1][2]);
                            if c.tunnel(d) || rails(&c, d).into_iter().any(|axis| (axis - reach).abs() < 2.35_f64) {
                                wrong.push(format!("{dir} {side} {d:.0}: in the way"));
                            }
                        }
                        all.extend(posts.iter().map(|p| [p[0], p[2]]));
                    }
                }
                let b = Batch::new(&c, &kit, "");
                let far: f64 = runs(&c).map(|r| r[1]).fold(0.0_f64, f64::max) + 5.0_f64;
                cut_fence(&b, far, far + 60.0_f64, 1.0_f64, &|d| outer_axis(&c, d, 1.0_f64));
                if !b.finish().draws.is_empty() {
                    wrong.push(format!("{dir}: a fence past the end"));
                }
                all
            })
            .collect();
        let alone: usize = rows[0].iter().filter(|p| !rows[1].iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.5_f64)).count();
        if rows[0].len() < 300_usize || alone * 20 > rows[0].len() {
            wrong.push(format!("{alone} of {} posts without a partner", rows[0].len()));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
