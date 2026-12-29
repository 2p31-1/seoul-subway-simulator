//! Crossovers and slips on both throats of Guro.
//!
//! The roads themselves are in `guro_yard` and `guro_junction`. This joins
//! them the way the yard is laid out: platforms 1 to 4 have no way to the
//! depot, 5 to 9 reach it through these points.
use crate::course::Course;
use crate::geom::{Matrix4, Vector3, v3};
use crate::js;
use crate::lines::{clamp, mix};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::ballast::{ballast, beside};
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::guro_junction::{Plan, guro_bounds, layout};
use crate::scene::guro_yard::{guro_layout, guro_station};
use crate::scene::turnout::rail_centre;

pub struct Link {
    /// Roads as in `guro_junction`: platform number less one, 11 is the lead
    /// from platform 9 to the depot.
    pub from: usize,
    pub to: usize,
    /// Where the straight lines through both ends meet the two roads, in
    /// metres south-west of the platforms.
    pub a: f64,
    pub b: f64,
}
const fn link(from: usize, to: usize, a: f64, b: f64) -> Link {
    Link { from, to, a, b }
}
// The switches of OSM 315166241, 315166242, 311747043, 311725659 (from 5 to 6
// in the middle of the lengthened platform, for trains from Gasan which end
// here), 311725661, the scissors 311725655 and 311725658 with a diamond at
// 226 m, 311725646, 311725650 and 311725664.
pub const LINKS: [Link; 10] = [
    link(1, 3, -698., -641.),
    link(3, 5, -584., -538.),
    link(7, 6, -284., -220.),
    link(4, 5, 79., 113.),
    link(6, 7, 125., 165.),
    link(5, 6, 175., 261.),
    link(6, 5, 176., 274.),
    link(7, 11, 183., 221.),
    link(11, 8, 257., 332.),
    link(6, 11, 384., 422.),
];
/// The two that cross each other.
const SCISSORS: [usize; 2] = [5, 6];
const STEP: f64 = 2.5;
/// How far rails run on past the end of a stretch. The roads do not all cross
/// it at right angles, and those that share a bed have to end together.
pub(super) const LAP: f64 = 1.5;
/// Half the length of a sleeper and of its share beside another one.
pub(super) const TIE: f64 = 1.22;

struct Yard<'a> {
    c: &'a Course,
    start: f64,
    plan: &'a Plan,
}
impl Yard<'_> {
    /// The rail level centre of a road.
    fn road(&self, id: usize, t: f64) -> Vector3 {
        let d = self.start + t * self.c.dir;
        if t <= 145. {
            let p = self.c.frame(d);
            let x = guro_layout(self.c, d).expect("the approach to Guro").positions[if id == 11 { 8 } else { id }];
            return v3(p.x - p.dz * p.onto(x), p.y, p.z + p.dx * p.onto(x));
        }
        self.plan.at(id, t)
    }
    fn point(&self, l: &Curve, t: f64) -> Vector3 {
        *self.road(l.link.from, t).lerp(self.road(l.link.to, t), l.share(t))
    }
    fn axes(&self, at: impl Fn(f64) -> Vector3, t: f64) -> (Vector3, Vector3) {
        axes(at, t)
    }
}
/// Along the road and to its right looking south-west.
pub(super) fn axes(at: impl Fn(f64) -> Vector3, t: f64) -> (Vector3, Vector3) {
    let mut along = *at(t + 0.5).sub(at(t - 0.5));
    along.normalize();
    (along, *v3(-along.z, 0., along.x).normalize())
}
struct Curve<'a> {
    link: &'a Link,
    /// Length of the arc at each end.
    arc: f64,
}
impl Curve<'_> {
    fn start(&self) -> f64 {
        self.link.a - self.arc / 2.
    }
    fn end(&self) -> f64 {
        self.link.b + self.arc / 2.
    }
    /// How far across from one road to the other: an arc, a straight and the
    /// opposite arc, so the slope never turns back.
    fn share(&self, t: f64) -> f64 {
        let (run, arc) = (self.link.b - self.link.a, self.arc);
        let s = clamp(t - self.start(), 0., run + arc);
        let bend = |s: f64| s * s / (2. * arc * run);
        if s < arc {
            bend(s)
        } else if s > run {
            1. - bend(run + arc - s)
        } else {
            (s - arc / 2.) / run
        }
    }
}
/// The arc of a turnout grows with the cotangent of its angle: the radius of
/// Korean turnouts No. 8 to No. 15 is close to 2.3 m times its square.
fn curve<'a>(y: &Yard, link: &'a Link) -> Curve<'a> {
    let mid = (link.a + link.b) / 2.;
    let gap = y.road(link.from, mid).distance_to(y.road(link.to, mid));
    let run = link.b - link.a;
    Curve { link, arc: js::min(2.3 * run / js::max(gap, 1.), run * 0.8) }
}
/// Points on the links every few metres, for masts and piers to keep clear of.
pub(super) fn link_nodes(plan: &Plan, c: &Course, start: f64) -> Vec<Vector3> {
    let y = Yard { c, start, plan };
    LINKS
        .iter()
        .flat_map(|l| {
            let l = curve(&y, l);
            js::through(l.start(), l.end(), STEP).map(|t| y.point(&l, t)).collect::<Vec<_>>()
        })
        .collect()
}

/// `[lo, hi]` without the part within reach of the sleepers at `centres`.
pub(super) fn exposed([lo, hi]: [f64; 2], centres: &[f64]) -> Vec<[f64; 2]> {
    let mut left = vec![[lo, hi]];
    for x in centres {
        let [u, v] = [x - TIE, x + TIE];
        left = left.into_iter().flat_map(|[a, b]| [[a, js::min(b, u)], [js::max(a, v), b]]).filter(|[a, b]| b - a > 0.2).collect();
    }
    left
}

fn bar(b: &Batch, u: Vector3, v: Vector3, key: Mat, w: f64, h: f64, color: u32) {
    let mut axis = *v.clone().sub(u);
    let length = axis.length();
    axis.normalize();
    let side = *Vector3::default().cross_vectors(v3(0., 1., 0.), axis).normalize();
    let mut m = *Matrix4::new().make_basis(side, *Vector3::default().cross_vectors(axis, side), axis);
    let middle = *u.clone().lerp(v, 0.5);
    m.scale(v3(w, h, length + 0.03)).set_position(middle.x, middle.y, middle.z);
    b.add(&UNITS.unit_box, key, &m, color);
}
/// 분기기의 전철기와, 크로싱 맞은편의 가드레일. `main`에서 `at`이 `toe`부터 `way` 쪽으로 갈라진다. 두 선로는 같은 거리로 잰다.
pub(super) fn switch_gear(b: &Batch, [toe, way]: [f64; 2], main: &dyn Fn(f64) -> Vector3, at: &dyn Fn(f64) -> Vector3, inside: &dyn Fn(f64) -> bool) {
    let gauge = rail_centre(b.course.line.train.gauge);
    let beam = |u: Vector3, v: Vector3, key: Mat, w: f64, h: f64, color: u32| bar(b, u, v, key, w, h, color);
    let spread = |t: f64| at(t).distance_to(main(t));
    // Machine beside the blades, on the side the link does not leave to.
    let blade = toe + way * 2.4;
    let p = main(blade);
    let (along, right) = axes(main, blade);
    let s = js::sign(at(toe + way * 14.).sub(main(toe + way * 14.)).dot(right));
    if inside(blade) {
        let put = |f: f64, x: f64, h: f64| {
            *p.clone().add_scaled_vector(along, f).add_scaled_vector(right, x).add_scaled_vector(v3(0., 1., 0.), h)
        };
        beam(put(-0.52, -s * 1.57, -0.11), put(0.52, -s * 1.57, -0.11), Mat::BASE, 0.57, 0.25, 0x393e3c);
        beam(put(-0.54, -s * 1.57, 0.036), put(0.54, -s * 1.57, 0.036), Mat::STEEL, 0.61, 0.055, 0x8d938f);
        for f in [-0.23, 0.23] {
            beam(put(f, -s * 1.3, -0.119), put(f, s * 0.7, -0.119), Mat::STEEL, 0.07, 0.054, 0x4d5150);
        }
    }
    // Check rails across from the crossing of the two inner rails.
    let Some(nose) = js::range(0., 160.).map(|k| toe + way * k * 0.5).find(|t| spread(*t) >= 2. * gauge) else { return };
    for own in [true, false] {
        let track = |t: f64| if own { main(t) } else { at(t) };
        let side = if own { -s } else { s };
        let point = |f: f64| {
            let (t, flare) = (nose + f, 0.1 * js::max(0., js::abs(f) - 1.6));
            *track(t).add_scaled_vector(axes(track, t).1, side * (0.632 - flare)).add_scaled_vector(v3(0., 1., 0.), -0.075)
        };
        if inside(nose) {
            for f in [-2.4, -1.6, 0., 1.6].windows(2).map(|w| [w[0], w[1]]).chain([[1.6, 2.4]]) {
                beam(point(f[0]), point(f[1]), Mat::STEEL, 0.07, 0.12, 0x704733);
            }
        }
    }
}

pub fn guro_links(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let (Some(start), Some(j)) = (guro_station(c), guro_bounds(c)) else { return };
    let time = |d: f64| (d - start) * c.dir;
    let [from, to] = [js::min(time(a), time(z)), js::max(time(a), time(z))];
    if from > 440. || to < -720. {
        return;
    }
    let plan = layout(c, &j);
    let y = Yard { c, start, plan: &plan };
    let gauge = rail_centre(c.line.train.gauge);
    let stone = ballast(&b.kit);
    let beam = |u: Vector3, v: Vector3, key: Mat, w: f64, h: f64, color: u32| bar(b, u, v, key, w, h, color);
    for (n, link) in LINKS.iter().enumerate() {
        if from > link.b + 40. || to < link.a - 40. {
            continue;
        }
        let l = curve(&y, link);
        let at = |t: f64| y.point(&l, t);
        let inside = |t: f64| (from..to).contains(&t);
        // The parents, and the other half of the scissors for its second one.
        let crossed = (n == SCISSORS[1]).then(|| curve(&y, &LINKS[SCISSORS[0]]));
        let others = |t: f64, p: Vector3, right: Vector3| {
            let across = |q: Vector3| *q.clone().sub(p);
            let mut out: Vec<f64> = [link.from, link.to].map(|id| across(y.road(id, t)).dot(right)).to_vec();
            if let Some(o) = crossed.as_ref().filter(|o| t > o.start() && t < o.end()) {
                out.push(across(y.point(o, t)).dot(right));
            }
            out
        };
        let count = js::ceil((l.end() - l.start()) / STEP);
        let step = (l.end() - l.start()) / count;
        for i in js::range(0., count) {
            let t = l.start() + i * step;
            // The part within the stretch, or up to `lap` past its ends.
            let part = |lap: f64| {
                let ends = [js::max(t, from - lap), js::min(t + step, to + lap)];
                (ends[1] - ends[0] > 0.01).then(|| ends.map(|t| (at(t), y.axes(at, t).1)))
            };
            let line = |ends: [(Vector3, Vector3); 2], x: f64, h: f64| {
                ends.map(|(p, right)| *p.clone().add_scaled_vector(right, x).add_scaled_vector(v3(0., 1., 0.), h))
            };
            let strip = |ends, key: Mat, x: f64, h: f64, w: f64, tall: f64, color: u32| {
                let [u, v] = line(ends, x, h);
                beam(u, v, key, w, tall, color);
            };
            if let Some(ends) = part(LAP) {
                for s in [-1., 1.] {
                    if !WEB_LOOK {
                        let [u, v] = line(ends, s * gauge, 0.);
                        beside::rail(b, u, v);
                        continue;
                    }
                    strip(ends, Mat::RAIL_WEB, s * gauge, -0.085, 0.092, 0.142, 0x724c36);
                    strip(ends, Mat::CHROME, s * gauge, -0.012, 0.067, 0.027, 0xd7c9b5);
                }
            }
            if let Some(ends) = part(0.) {
                // Just below the beds it runs into.
                strip(ends, stone, 0., if WEB_LOOK { -0.352 } else { -0.3 }, 3.3, 0.17, 0xb6ada1);
                for h in [4.6, 5.69] {
                    strip(ends, Mat::STEEL, 0., h, 0.033, 0.034, 0x4f4941);
                }
            }
        }
        for t in js::upto(js::ceil(l.start() / 0.62) * 0.62, l.end(), 0.62).filter(|t| inside(*t)) {
            let p = at(t);
            let right = y.axes(at, t).1;
            for [u, v] in exposed([-TIE, TIE], &others(t, p, right)) {
                if !WEB_LOOK && v - u > 2. * TIE - 0.01 {
                    beside::tie(b, p, y.axes(at, t).0);
                    continue;
                }
                let end = |x: f64| *p.clone().add_scaled_vector(right, x).add_scaled_vector(v3(0., 1., 0.), -0.241);
                beam(end(u), end(v), Mat::SLEEPER, 0.26, 0.18, 0x8c857a);
            }
        }
        for (id, toe, way) in [(link.from, l.start(), 1.), (link.to, l.end(), -1.)] {
            switch_gear(b, [toe, way], &|t| y.road(id, t), &at, &inside);
        }
    }
}
/// The lead to the depot sinks later than the roads beside it: it has points
/// to the tracks of platforms 7, 8 and 9 on the way.
pub(super) fn lead_level(t: f64) -> f64 {
    mix(21.9, 17.5, crate::lines::smoothstep(180., 440., t))
}
