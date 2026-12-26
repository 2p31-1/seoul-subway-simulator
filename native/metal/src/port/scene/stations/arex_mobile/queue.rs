//! Movable posts on the airport railway. At Unseo (7976, 222 s) the first
//! red rope hangs lower than the two carrying notices. The blue belt at
//! the lift (412) is taut. At Gongdeok (19371) the second pair in the glass
//! is a reflection. Sizes and equal spacing are estimates from those views.
use super::{Anchor, Detail, Link, Queue};
use crate::geom::{CylinderGeometry, Geometry, LatheGeometry, SphereGeometry, Vector3, v2, v3};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use std::sync::{Arc, LazyLock};

const FOOT: f64 = 0.165;
const EYE: f64 = 0.875;
const RADIUS: f64 = 0.015;
const CHROME: u32 = 0xbcc2c2;
const CORD: u32 = 0x9f2324;
const INK: u32 = 0x25292b;
const PAPER: u32 = 0xf2f1e8;
const RED: u32 = 0xb72527;

// One continuous turned surface per post, open against the floor and
// inside the finial. Radii are in metres, heights are fractions of the
// overall post height. Reuse the same geometry at every installation.
struct Parts {
    pole: Arc<Geometry>,
    ball: Arc<Geometry>,
    cassette: Arc<Geometry>,
}

fn parts(profile: &[[f64; 2]], sides: f64, ball: [f64; 2]) -> Parts {
    let rings: Vec<_> = profile.iter().map(|&[r, y]| v2(r, y)).collect();
    Parts {
        pole: Arc::new(LatheGeometry(&rings, &[sides]).bound()),
        ball: Arc::new(SphereGeometry(&[0.5, ball[0], ball[1]]).bound()),
        cassette: Arc::new(CylinderGeometry(&[0.040, 0.040, 1., sides, 1.]).bound()),
    }
}

fn profile(detail: Detail) -> &'static Parts {
    static NEAR: LazyLock<Parts> = LazyLock::new(|| {
        parts(
            &[
                [FOOT, 0.],
                [FOOT, 0.013],
                [0.148, 0.025],
                [0.083, 0.034],
                [0.032, 0.056],
                [0.021, 0.079],
                [0.020, 0.844],
                [0.031, 0.854],
                [0.031, 0.901],
                [0.019, 0.910],
                [0.019, 0.942],
            ],
            12.,
            [10., 6.],
        )
    });
    static MID: LazyLock<Parts> =
        LazyLock::new(|| parts(&[[FOOT, 0.], [FOOT, 0.021], [0.054, 0.046], [0.021, 0.071], [0.021, 0.845], [0.026, 0.942]], 8., [8., 4.]));
    static FAR: LazyLock<Parts> = LazyLock::new(|| parts(&[[FOOT, 0.], [FOOT, 0.022], [0.023, 0.067], [0.023, 0.942]], 6., [6., 3.]));
    match detail {
        Detail::Near => &NEAR,
        Detail::Mid => &MID,
        Detail::Far => &FAR,
    }
}

// Return the joint on the centre line. The rope enters the silver collar
// on both ends. Even on a gradient both feet stand on their own floor.
fn post(b: &Batch, site: Anchor, spec: Queue, part: &Parts, i: usize) -> Vector3 {
    let [d, x] = spec.offset(i, site);
    let (y, h) = (site.floor, spec.height);
    b.place(&part.pole, Mat::STEEL, d, x, y, 1., h, 1., CHROME);
    match spec.link {
        Link::Rope { .. } => b.place(&part.ball, Mat::STEEL, d, x, y + h - 0.043, 0.086, 0.086, 0.086, 0xd4d7d6),
        Link::Belt { .. } | Link::Elbow { .. } => b.place(&part.cassette, Mat::PAINT, d, x, y + h * 0.92, 1., h * 0.16, 1., INK),
    }
    b.coord(d, x, y + h * EYE)
}

#[derive(Clone, Copy)]
struct Span {
    a: Vector3,
    delta: Vector3,
    run: f64,
}

impl Span {
    fn between(a: Vector3, b: Vector3) -> Option<Self> {
        let delta = v3(b.x - a.x, b.y - a.y, b.z - a.z);
        let run = delta.x.hypot(delta.z);
        (run > 2. * FOOT && run.is_finite() && delta.y.is_finite()).then_some(Self { a, delta, run })
    }

    /// Fraction of the chord, then offsets along, up and across. Defining
    /// the cross-section in world space keeps the near and far faces
    /// outward on both track directions, even when the layout is mirrored.
    fn point(self, t: f64, along: f64, up: f64, across: f64) -> Vector3 {
        let v = self.delta;
        let u = t + along / self.run;
        v3(self.a.x + u * v.x - v.z * across / self.run, self.a.y + t * v.y + up, self.a.z + u * v.z + v.x * across / self.run)
    }
}

// Solve the catenary from its measured mid-span drop. With k = L/(2a),
// cosh(k) - 1 = 2k*sag/L. The parabolic limit starts Newton's iteration
// on the positive root. Add the small rail gradient through Span::point.
#[derive(Clone, Copy)]
struct Curve {
    span: Span,
    k: f64,
    scale: f64,
    sag: f64,
}

impl Curve {
    fn new(span: Span, sag: f64) -> Self {
        let ratio = 2. * sag / span.run;
        let mut k = 2. * ratio;
        for _ in 0..5 {
            k -= (k.cosh() - 1. - ratio * k) / (k.sinh() - ratio);
        }
        Self { span, k, scale: sag / (k.cosh() - 1.), sag }
    }

    fn height(self, t: f64) -> f64 {
        self.scale * ((self.k * (2. * t - 1.)).cosh() - 1.) - self.sag
    }

    // A complete section perpendicular to the local tangent. Successive
    // sections share their vertices exactly, with no caps inside a bend.
    fn section(self, t: f64, sides: usize) -> [Vector3; 6] {
        let slope = (self.span.delta.y + 2. * self.k * self.scale * (self.k * (2. * t - 1.)).sinh()) / self.span.run;
        let normal = 1. / slope.hypot(1.);
        let mut ring = [Vector3::default(); 6];
        let y = self.height(t);
        for (i, p) in ring[..sides].iter_mut().enumerate() {
            let (s, c) = (std::f64::consts::TAU * i as f64 / sides as f64).sin_cos();
            let up = RADIUS * s * normal;
            *p = self.span.point(t, -slope * up, y + up, RADIUS * c);
        }
        ring
    }
}

fn rope(b: &Batch, curve: Curve, detail: Detail) {
    let (segments, sides) = match detail {
        Detail::Near => (12, 6),
        Detail::Mid => (8, 4),
        Detail::Far => (4, 4),
    };
    let mut section = curve.section(0., sides);
    for i in 1..=segments {
        // Reserve the ends for the metal sockets. The lowest section is
        // always sampled at t=.5, including in the four-segment far model.
        let collar = detail == Detail::Near && (i == 1 || i == segments);
        let t = if detail == Detail::Near && i < segments {
            let end = 0.069 / curve.span.run;
            end + (1. - 2. * end) * f64::from(i - 1) / f64::from(segments - 2)
        } else {
            f64::from(i) / f64::from(segments)
        };
        let next = curve.section(t, sides);
        let (mat, tint) = if collar { (Mat::STEEL, CHROME) } else { (Mat::PAINT, CORD) };
        for j in 0..sides {
            let k = (j + 1) % sides;
            b.quad(mat, section[j], next[j], next[k], section[k], tint, 1.);
        }
        section = next;
    }
}

// The two long faces of a woven belt are flat. Close both narrow edges,
// with the ends buried in the cassette, even at the shared corner post.
fn tape_end(span: Span, t: f64) -> [Vector3; 4] {
    [span.point(t, 0., -0.026, 0.004), span.point(t, 0., 0.026, 0.004), span.point(t, 0., 0.026, -0.004), span.point(t, 0., -0.026, -0.004)]
}

fn belt(b: &Batch, span: Span, color: u32) {
    let a = tape_end(span, 0.);
    let z = tape_end(span, 1.);
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad(Mat::PAINT, a[i], z[i], z[j], a[j], color, 1.);
    }
}

const CARD_W: f64 = 0.172;
const CARD_H: f64 = 0.23;
const CARD_DROP: f64 = 0.008;

fn notice(b: &Batch, span: Span, sag: f64, detail: Detail) {
    let y = -sag - CARD_DROP - CARD_H * 0.5;
    let c = span.point(0.5, 0., y, 0.);
    let yaw = (-span.delta.z).atan2(span.delta.x);
    b.block(Mat::BASE, c.x, c.y, c.z, CARD_W, CARD_H, 0.012, PAPER, yaw);

    // A generic no-passage pictogram. Each face has its own outward
    // winding. Keep the paint layers distinct at f32 world precision.
    let edges = match detail {
        Detail::Near => 12,
        Detail::Mid => 8,
        Detail::Far => 6,
    };
    for side in [1., -1.] {
        let p = |x: f64, h: f64, z: f64| span.point(0.5, side * x, y + h, side * z);
        let circle = |i: i32, r: f64| {
            let (s, c) = (std::f64::consts::TAU * f64::from(i) / f64::from(edges)).sin_cos();
            p(r * c, r * s + 0.012, 0.014)
        };
        for i in 0..edges {
            b.quad(Mat::PAINT, circle(i, 0.068), circle(i + 1, 0.068), circle(i + 1, 0.053), circle(i, 0.053), RED, 1.);
        }
        let stroke = |[x, h]: [f64; 2], [u, v]: [f64; 2], width: f64, z: f64, color: u32| {
            let scale = 0.5 * width / (u - x).hypot(v - h);
            let (dx, dy) = ((h - v) * scale, (u - x) * scale);
            b.quad(Mat::PAINT, p(x - dx, h - dy, z), p(u - dx, v - dy, z), p(u + dx, v + dy, z), p(x + dx, h + dy, z), color, 1.);
        };
        if detail == Detail::Near {
            stroke([0., 0.048], [0.016, 0.048], 0.016, 0.014, INK);
            stroke([0.006, 0.035], [-0.005, 0.008], 0.014, 0.014, INK);
            stroke([0.003, 0.028], [-0.025, 0.018], 0.008, 0.014, INK);
            stroke([0.003, 0.028], [0.025, 0.009], 0.008, 0.014, INK);
            stroke([-0.004, 0.01], [-0.03, -0.018], 0.01, 0.014, INK);
            stroke([-0.004, 0.01], [0.02, -0.026], 0.01, 0.014, INK);
        }
        stroke([-0.044, 0.056], [0.044, -0.032], 0.013, 0.023, RED);
    }
}

/// The parent validates the entire bay and discards the temporary batch if
/// any span fails. Form one continuous run so a turn adds no duplicate foot.
pub(super) fn draw(b: &Batch, site: Anchor, spec: Queue, detail: Detail) -> bool {
    let part = profile(detail);
    let mut prev = post(b, site, spec, part, 0);
    for i in 0..spec.count - 1 {
        let next = post(b, site, spec, part, i + 1);
        let Some(span) = Span::between(prev, next) else { return false };
        // A discontinuity in the transformed track would carry the link
        // outside the verified footprint. Allow ordinary curvature.
        if (span.run - spec.pitch).abs() > 0.1 {
            return false;
        }
        match spec.link {
            Link::Belt { color } | Link::Elbow { color, .. } => belt(b, span, color),
            Link::Rope { first_sag, sag, notices } => {
                let drop = if i == 0 { first_sag } else { sag };
                rope(b, Curve::new(span, drop), detail);
                if notices & (1 << i) != 0 {
                    notice(b, span, drop, detail);
                }
            }
        }
        prev = next;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{Bay, Item};
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    const SITE: Anchor = Anchor { d: 100., x: 3., floor: 1.1, along: 0., across: 1. };
    const UNSEO: Queue = Queue { count: 4, pitch: 1.05, height: 0.9, link: Link::Rope { first_sag: 0.25, sag: 0.09, notices: 0b110 } };

    #[test]
    fn smooth_drops_keep_joints_and_clear_the_floor() {
        let base = v3(1., 0.8 * EYE, 2.);
        for (run, drop) in [(0.75, 0.262), (1.05, 0.25), (1.05, 0.09), (1.05, 0.22), (2.8, 0.045), (2.8, 0.32)] {
            // The second post is slightly uphill and the line is oblique.
            let end = v3(base.x - 0.6 * run, base.y + 0.02, base.z + 0.8 * run);
            let span = Span::between(base, end).unwrap();
            let curve = Curve::new(span, drop);
            assert!(curve.height(0.).abs() < 1e-10 && curve.height(1.).abs() < 1e-10);
            assert!((curve.height(0.5) + drop).abs() < 1e-10);
            assert!((0..6).all(|i| curve.height(f64::from(i) / 12.) > curve.height(f64::from(i + 1) / 12.)));
            let c = span.point(0.5, 0., curve.height(0.5), 0.);
            assert!(c.y - CARD_DROP - CARD_H > 0.13 && CARD_DROP < RADIUS);
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let p = span.point(t, 0., curve.height(t), 0.);
                for v in curve.section(t, 6) {
                    assert!((p.distance_to(v) - RADIUS).abs() < 1e-10);
                }
            }
            for (t, joint) in [(0., base), (1., end)] {
                for v in tape_end(span, t) {
                    assert!((v.y - joint.y).abs() <= 0.026001);
                    assert!((v.x - joint.x).hypot(v.z - joint.z) < 0.04);
                }
            }
        }
        assert!(Span::between(base, base).is_none());
        assert!(Span::between(base, v3(2., f64::NAN, 3.)).is_none());
    }

    #[test]
    fn a_bend_needs_the_whole_bay_including_its_inside_corner() {
        let bay = Bay { d: [98.65, 101.35], x: [2.70, 4.35], floor: SITE.floor, height: 1.02 };
        for right in [false, true] {
            let q = Queue { count: 3, link: Link::Elbow { color: 0x1761ab, right }, ..UNSEO };
            let corner = q.offset(1, SITE);
            let end = q.offset(2, SITE);
            assert_eq!(corner, SITE.at(q.pitch, 0.));
            assert_eq!(end, SITE.at(q.pitch, if right { q.pitch } else { -q.pitch }));
            let area = bay.fit(SITE, Item::Queue(q)).unwrap();
            let r = q.pitch * 0.5 + 0.18 + 0.1;
            assert!((area.half - r).abs() < 1e-9 && (area.width - r).abs() < 1e-9);
            let short = Bay { d: [98.70, 101.30], ..bay };
            assert!(short.fit(SITE, Item::Queue(q)).is_none());
            assert!(bay.fit(SITE, Item::Queue(Queue { count: 4, ..q })).is_none());
        }
        // The usable side of a continuous tactile guide ends at u=1.80.
        // Even the minimum allowed spacing cannot put four posts there.
        let guide = Bay { x: [0., 1.8], ..bay };
        let close = Queue { pitch: 0.75, ..UNSEO };
        assert!(guide.fit(Anchor { x: 0.55, ..SITE }, Item::Queue(close)).is_none());
    }

    #[test]
    fn one_foot_per_post_and_one_card_per_marked_span_in_all_bands() {
        let gongdeok = Queue { count: 2, link: Link::Rope { first_sag: 0.22, sag: 0.22, notices: 0 }, ..UNSEO };
        let corner = Queue { count: 3, link: Link::Elbow { color: 0x1761ab, right: true }, ..UNSEO };
        let straight = Queue { count: 2, link: Link::Belt { color: 0x1761ab }, ..UNSEO };
        for (detail, limit) in [(Detail::Near, 2200), (Detail::Mid, 1100), (Detail::Far, 500)] {
            let pole = &profile(detail).pole;
            let mut grounded = false;
            for v in &pole.vertices {
                let [x, y, z] = v.position;
                assert!(y >= 0. && x.hypot(z) <= FOOT as f32 + 1e-6);
                grounded |= y == 0. && (x.hypot(z) - FOOT as f32).abs() < 1e-6;
            }
            assert!(grounded);
            for (spec, expected) in [(UNSEO, 2), (gongdeok, 0), (corner, 0), (straight, 0)] {
                let b = batch();
                assert!(draw(&b, SITE, spec, detail));
                let (mut cards, mut feet, mut triangles) = (0, 0, 0);
                for d in b.finish().draws {
                    let Shape::Standard(g) = &d.shape else { panic!("queue uses standard geometry") };
                    if d.material == Mat::BASE {
                        cards += d.instances.len();
                    }
                    if d.material == Mat::STEEL && !d.instances.is_empty() && g.vertices.len() == pole.vertices.len() && g.indices.len() == pole.indices.len() {
                        feet += d.instances.len();
                    }
                    let n = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
                    triangles += n / 3 * d.instances.len().max(1);
                }
                assert_eq!((feet, cards), (spec.count, expected));
                assert!(triangles > 0 && triangles <= limit);
            }
        }
    }
}
