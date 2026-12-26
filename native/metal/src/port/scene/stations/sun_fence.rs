//! The white fence behind the platform for Munsan at Goksan, on the side of Seoul from
//! the station hall (33318, 354, 393 and 5775): round posts and, in every bay, a sun with
//! its rays over two waves and a row of loops. It stands on a low kerb beyond a strip of
//! grass. The bays are counted and measured against the railing of the platform; the
//! metres along the platform are estimates to 10 m.
use super::platform_backs::bound;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::props::form::{Form, GLOSSY, Made};
use crate::scene::props::placing::{POSTS, THIN, thinned};
use std::sync::{Arc, LazyLock};

const BAY: f64 = 1.5;
const BAYS: usize = 18;
/// The first post, in metres from the middle of the platforms towards Seoul.
const FROM: f64 = -48.;
/// From the rear edge of the platform.
const OUT: f64 = 4.5;
const HIGH: f64 = 1.15;
/// The kerb above the rail, and its foot.
const KERB: f64 = 0.15;
const DEEP: f64 = -1.3;

const WHITE: u32 = 0xe6eaec;
const BLUE: u32 = 0x3f7fb5;

/// Models lie along z, the way of the track.
fn at(u: f64, y: f64) -> [f64; 3] {
    [0., y, u]
}
fn post() -> Made {
    let mut f = Form::default();
    f.turned(GLOSSY, WHITE, [0.; 3], &[(0.045, 0.), (0.045, HIGH), (0.03, HIGH + 0.03), (0., HIGH + 0.04)], 8);
    f.done()
}
/// The two rails and the upright sides of a bay.
fn frame() -> Made {
    let mut f = Form::default();
    for y in [0.1, 1.06] {
        f.rod(GLOSSY, WHITE, at(-BAY / 2., y), at(BAY / 2., y), 0.018, 6);
    }
    for u in [-0.66, 0.66] {
        f.rod(GLOSSY, WHITE, at(u, 0.1), at(u, 1.06), 0.014, 6);
    }
    f.done()
}
/// What the frame holds.
fn sun() -> Made {
    const SUN: f64 = 0.5;
    let mut f = Form::default();
    let arc = |r: f64| js::range_to(0., 8.).map(|i| js::sin_cos(js::PI * i / 8.)).map(|(s, c)| at(r * c, SUN + r * s)).collect::<Vec<_>>();
    for r in [0.12, 0.21, 0.3] {
        f.tube(GLOSSY, WHITE, &arc(r), [0.009; 2], 4);
    }
    for i in 0..9 {
        let (s, c) = js::sin_cos(js::PI * f64::from(i) / 8.);
        let long = js::min(0.66 / js::max(js::abs(c), 1e-6), 0.56 / js::max(s, 1e-6));
        f.rod(GLOSSY, WHITE, at(0.3 * c, SUN + 0.3 * s), at(long * c, SUN + long * s), 0.008, 4);
    }
    for y in [0.42, 0.33] {
        let wave: Vec<_> = js::range_to(-6., 6.).map(|i| at(0.11 * i, y + 0.03 * js::cos(js::PI * i / 2.))).collect();
        f.tube(GLOSSY, WHITE, &wave, [0.008; 2], 4);
    }
    for i in -2..=2 {
        let mid = 0.264 * f64::from(i);
        let ring: Vec<_> =
            js::range_to(0., 8.).map(|k| js::sin_cos(js::PI * k / 4.)).map(|(s, c)| at(mid + 0.13 * c, 0.2 + 0.07 * s)).collect();
        f.pipe(GLOSSY, WHITE, &ring, [0.008; 2], 4);
    }
    // A small plate without its writing.
    f.block(GLOSSY, BLUE, at(0., SUN + 0.05), [0.03, 0.09, 0.26], 0.01);
    f.done()
}
fn models() -> &'static [Arc<Made>; 3] {
    static MADE: LazyLock<[Arc<Made>; 3]> = LazyLock::new(|| [post(), frame(), sun()].map(Arc::new));
    &MADE
}

/// The part of the fence behind the piece of a platform from `a` to `z`. `x` is its rear
/// edge and `s` points away from the track.
pub(super) fn sun_fence(b: &Batch, x: f64, s: f64, a: f64, z: f64) {
    let c = &*b.course;
    let Some(st) = c.stations.iter().find(|st| st.stop.code == "K323") else { return };
    if bound(c, (a + z) / 2., x) != -1. {
        return;
    }
    let q = x + s * OUT;
    let along = |i: f64| st.d + c.dir * (FROM + BAY * i);
    let ends = [along(0.), along(BAYS as f64)];
    let (from, to) = (js::max(a, js::min(ends[0], ends[1]) - 0.1), js::min(z, js::max(ends[0], ends[1]) + 0.1));
    if from >= to {
        return;
    }
    let (inner, outer) = (q - s * 0.12, q + s * 0.12);
    b.sweep(Mat::CEMENT, from, to, &[P(inner, DEEP), P(inner, KERB), P(outer, KERB), P(outer, DEEP)], 0xa9a69c, 2., 3.2);
    let [post, frame, sun] = models();
    let put = |b: &Batch, made: &Made, i: f64| {
        let d = along(i);
        if d >= a && d < z {
            made.put(b, b.coord(d, q, KERB), b.frame(d).yaw);
        }
    };
    thinned(b, [from, to], &|_| q, POSTS, |b| {
        js::range_to(0., BAYS as f64).for_each(|i| put(b, post, i));
        js::range(0., BAYS as f64).for_each(|i| put(b, frame, i + 0.5));
    });
    thinned(b, [from, to], &|_| q, THIN, |b| js::range(0., BAYS as f64).for_each(|i| put(b, sun, i + 0.5)));
}

#[cfg(test)]
mod tests {
    use super::super::rear_fences::rear_fence;
    use super::*;
    use crate::course::Course;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::model::Shape;
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::station::Station;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, seoul_network};

    /// On the finished station: the masts stand at the rear edge of the platform, whose
    /// concrete is 0.72 m wide, and the fence well beyond them.
    #[test]
    fn the_fence_stands_clear_of_the_masts() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&data);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kc", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|s| s.stop.code == "K323").unwrap();
            let station = Station::new(&c, &kit, st, &net);
            let (mut posts, mut masts): (Vec<[f64; 2]>, Vec<[f64; 2]>) = (vec![], vec![]);
            for draw in &station.model.draws {
                let Shape::Standard(shape) = &draw.shape else { continue };
                for i in &draw.instances {
                    let at: [f64; 2] = [i.columns[3][0], i.columns[3][2]].map(f64::from);
                    if models()[0].first(shape) {
                        posts.push(at);
                    } else if [Mat::BASE, Mat::CEMENT, Mat::STEEL].contains(&draw.material) {
                        let turn = i.matrix();
                        let points: Vec<[f64; 3]> =
                            shape.vertices.iter().map(|v| *v.p().apply_matrix4(turn)).map(|p| [p.x, p.y, p.z]).collect();
                        let size = [0, 1, 2].map(|k| {
                            let of = |f: fn(f64, f64) -> f64, from: f64| points.iter().map(|p| p[k]).fold(from, f);
                            of(f64::max, f64::NEG_INFINITY) - of(f64::min, f64::INFINITY)
                        });
                        if size[1] > 5.0_f64 && size[0] < 1.0_f64 && size[2] < 1.0_f64 {
                            masts.push(at);
                        }
                    }
                }
            }
            let near: f64 = posts.iter().flat_map(|p| masts.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1]))).fold(f64::INFINITY, f64::min);
            println!("{dir}: {} posts, {} parts of masts, {near:.2} m", posts.len(), masts.len());
            assert!(posts.len() == BAYS + 1 && !masts.is_empty() && near > 1.0_f64, "{dir}: {near:.2} m");
        }
    }

    /// Every post and bay once, behind the platform for Munsan only, and at one place for
    /// the trains of both directions. The railing of the platform stays.
    #[test]
    fn the_fence_stands_behind_the_platform_for_munsan() {
        if WEB_LOOK {
            return;
        }
        for made in models() {
            let [low, high] = made.bounds();
            println!("{low:.2?} {high:.2?}, {} triangles", made.triangles());
            assert!(low[1] > -0.01_f64 && high[1] < HIGH + 0.05_f64 && high[2] < BAY / 2.0_f64 + 0.01_f64 && made.triangles() < 1000);
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let [there, back] = [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kc").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kc", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let kit = Surfaces::open();
            let mid: f64 = c.stations.iter().find(|s| s.stop.code == "K323").unwrap().d;
            let sides = [-1.0_f64, 1.0_f64].map(|s| {
                let x: f64 = outer_axis(&c, mid, s) + s * 7.5_f64;
                let mut found: [Vec<[f64; 2]>; 3] = [vec![], vec![], vec![]];
                // Pieces that part a bay, as the sections of the track do.
                for [a, z] in [[-90.0_f64, -34.0_f64], [-34.0_f64, 33.0_f64], [33.0_f64, 90.0_f64]] {
                    let b = Batch::new(&c, &kit, "");
                    assert!(!rear_fence(&b, "K323", x, s, mid + a, mid + z, 1.1_f64));
                    for draw in b.finish().draws {
                        let Shape::Standard(shape) = &draw.shape else { continue };
                        for (made, list) in models().iter().zip(&mut found) {
                            if made.first(shape) {
                                list.extend(draw.instances.iter().map(|i| [i.columns[3][0], i.columns[3][2]].map(f64::from)));
                            }
                        }
                    }
                }
                found
            });
            // The right-hand road is the one for Munsan on the way to Seoul.
            let (with, none) = if dir > 0.0_f64 { (&sides[1], &sides[0]) } else { (&sides[0], &sides[1]) };
            assert!(none.iter().all(Vec::is_empty), "{dir}: on both sides");
            assert_eq!([0, 1, 2].map(|k| with[k].len()), [BAYS + 1, BAYS, BAYS], "{dir}");
            with[0].clone()
        });
        for p in &there {
            let far: f64 = back.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
            println!("{p:.1?}: {far:.2} m from the one of the other direction");
            assert!(far < 6.0_f64, "{p:.1?}: {far:.2} m");
        }
    }
}
