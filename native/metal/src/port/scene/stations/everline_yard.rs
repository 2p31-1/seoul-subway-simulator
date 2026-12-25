//! `src/scene/stations/everline-yard.ts`.
//!
//! Crossovers and service walks of the EverLine, read from the cab recordings
//! Jt-wJk5vgaQ (to Everland) and RPyeaOIIqRE (to Giheung). Distances come from
//! the crossovers in OpenStreetMap (1026259146, 147, 157, 158, 554528008, 009),
//! measured from the middle of the mapped platforms at both ends of the line.
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, P3, Sweep};
use crate::scene::guideway::marks;
use crate::scene::turnout::Axis;
use crate::scene::way::gap_at;
use std::sync::LazyLock;

/// Metres from the station towards Everland: where a crossover leaves the
/// track to Everland and where it meets the track to Giheung.
fn links(code: &str) -> &'static [[f64; 2]] {
    match code {
        "Y110" => &[[22., 65.], [170., 108.]],
        "Y116" => &[[-133., -79.], [-338., -373.]],
        "Y124" => &[[-106., -164.], [-89., -43.]],
        _ => &[],
    }
}
/// Railed walks outside both parapets, in the same direction.
const WALKS: [(&str, [f64; 2]); 3] = [("Y110", [14., 195.]), ("Y116", [-392., -15.]), ("Y124", [-235., -16.])];

/// The same at Gojin: Jt-wJk5vgaQ 570-576 s and RPyeaOIIqRE 1245-1251 s. The map has no
/// crossover there, so the ends come from the seconds of both films and may be 30 m off.
const GOJIN: (&str, [f64; 2]) = ("Y121", [-155., -55.]);

/// Triangle to the depot south of Samga, OpenStreetMap 486791130 and 131:
/// metres towards Everland and to the right of that track. The viaduct meets
/// the hillside at its far end.
#[rustfmt::skip]
const TRIANGLE: [&[[f64; 2]]; 2] = [
    &[[-156., 0.], [-172., 1.2], [-188., 3.5], [-202., 6.2], [-212., 11.], [-220., 17.7], [-228., 28.], [-233., 40.], [-234.6, 54.], [-234.6, 88.], [-234.6, 116.]],
    &[[-322., 0.], [-306., 0.7], [-291., 2.], [-280., 4.2], [-271., 7.6], [-258., 14.7], [-249., 23.8], [-243., 34.], [-239.6, 48.], [-238.9, 60.], [-238.9, 88.], [-238.9, 116.]],
];

/// Points on a smooth curve through these.
fn curve(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let n = points.len();
    for i in 0..n - 1 {
        let (p, q, r, w) = (points[i.saturating_sub(1)], points[i], points[i + 1], points[(i + 2).min(n - 1)]);
        let steps = js::max(2., js::ceil(js::hypot(&[r[0] - q[0], r[1] - q[1]]) / 2.6));
        for k in js::range(0., if i == n - 2 { steps + 1. } else { steps }) {
            let t = k / steps;
            out.push([0, 1].map(|j| {
                0.5 * (2. * q[j]
                    + (r[j] - p[j]) * t
                    + (2. * p[j] - 5. * q[j] + 4. * r[j] - w[j]) * t * t
                    + (3. * q[j] - p[j] - 3. * r[j] + w[j]) * js::pow(t, 3.))
            }));
        }
    }
    out
}
static DEPOT_ROADS: LazyLock<[Vec<[f64; 2]>; 2]> = LazyLock::new(|| TRIANGLE.map(curve));

/// A crossing road between the two tracks.
struct Link {
    /// Where it leaves the player's own track, and where it meets the other.
    own: f64,
    far: f64,
}
impl Link {
    fn span(&self) -> [f64; 2] {
        [js::min(self.own, self.far), js::max(self.own, self.far)]
    }
    /// Offset of the crossing road from the player's track.
    fn at(&self, c: &Course, d: f64) -> f64 {
        gap_at(c, d) * smoothstep(0., 1., js::max(0., js::min(1., (d - self.own) / (self.far - self.own))))
    }
}
fn course_links(c: &Course) -> Vec<Link> {
    let mut out = vec![];
    for st in &c.stations {
        for &[east, west] in links(&st.stop.code) {
            // The player's own track is the one to Everland when dir is 1.
            let place = |t: f64| st.d + t * c.dir;
            let (own, far) = if c.dir > 0. { (east, west) } else { (west, east) };
            out.push(Link { own: place(own), far: place(far) });
        }
    }
    out
}
fn clip(runs: impl Iterator<Item = [f64; 2]>, a: f64, z: f64, margin: f64) -> Vec<[f64; 2]> {
    runs.map(|[from, to]| [js::max(a, from - margin), js::min(z, to + margin)]).filter(|[p, q]| q - p > 0.05).collect()
}

/// Pieces of a to z where the raised walkway between the tracks remains.
pub fn walkway_runs(c: &Course, a: f64, z: f64) -> Vec<[f64; 2]> {
    let mut cuts = clip(course_links(c).iter().map(Link::span), a, z, 5.);
    js::sort_by(&mut cuts, |p, q| p[0] - q[0]);
    let mut out = vec![];
    let mut from = a;
    for [p, q] in cuts {
        if p - from > 0.05 {
            out.push([from, p]);
        }
        from = js::max(from, q);
    }
    if z - from > 0.05 {
        out.push([from, z]);
    }
    out
}

/// Offsets of the crossovers and of the depot roads near the player's track.
pub fn everline_axes(c: &Course, d: f64, out: &mut Vec<f64>) {
    if c.line.code != "Kk" {
        return;
    }
    out.extend(course_links(c).iter().filter(|l| d >= l.span()[0] && d <= l.span()[1]).map(|l| l.at(c, d)));
    // They leave the track to Everland.
    let Some(st) = samga(c).filter(|_| c.dir > 0.) else { return };
    let t = d - st.d;
    if t < -150. && t > -325. {
        for road in DEPOT_ROADS.iter() {
            let near = road.windows(2).take_while(|w| w[1][1] < 5.);
            if let Some(&[[p, x], [q, y]]) = near.map(|w| <&[_; 2]>::try_from(w).unwrap()).find(|[p, q]| (t - p[0]) * (t - q[0]) <= 0.) {
                out.push(-(x + (y - x) * (t - p) / (q - p)));
            }
        }
    }
}

/// Curved rails, chairs, reaction rail and the yellow point machines.
pub fn crossovers(b: &Batch, a: f64, z: f64, gauge: f64) {
    let c = &*b.course;
    for link in course_links(c) {
        let [from, to] = link.span();
        let (p, q) = (js::max(a, from), js::min(z, to));
        if q - p < 0.05 {
            continue;
        }
        let mid = |d: f64| gap_at(c, d) / 2.;
        let at = |d: f64| link.at(c, d);
        let shift = |axis| Sweep { shift: Some(axis), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, p, q, &[P(-0.6, -0.288), P(0.6, -0.288)], 0xc4cad2, 2.4, 2.5, shift(&mid));
        for s in [-1., 1.] {
            let x = s * gauge;
            // Just below the running surface, where it lies inside the main rail.
            let web = [
                P3(x - 0.07, -0.15, 0.4),
                P(x - 0.011, -0.12),
                P(x - 0.011, -0.052),
                P(x - 0.0335, -0.044),
                P(x - 0.0335, -0.016),
                P(x + 0.0335, -0.016),
                P(x + 0.0335, -0.044),
                P(x + 0.011, -0.052),
                P(x + 0.011, -0.12),
                P3(x + 0.07, -0.15, 0.4),
            ];
            b.sweep_with(Mat::RAIL_WEB, p, q, &web, 0x724c36, 0.65, 2.2, shift(&at));
            let head = [P3(x - 0.0335, -0.016, 0.42), P(x, -0.004), P3(x + 0.0335, -0.016, 0.42)];
            b.sweep_with(Mat::CHROME, p, q, &head, 0xd7c9b5, 1., 2., shift(&at));
        }
        for d in marks(p, q, 0.625) {
            let (x, gap) = (at(d), gap_at(c, d));
            if x < 0.9 || x > gap - 0.9 {
                continue;
            }
            for s in [-1., 1.] {
                b.box_(Mat::CEMENT, d, x + s * gauge, -0.225, 0.44, 0.13, 0.36, 0xa4aab0);
                b.box_(Mat::STEEL, d, x + s * gauge, -0.15, 0.3, 0.02, 0.17, 0x54473d);
            }
        }
        // The reaction rail stops where the crossing road runs over the others.
        for d in marks(p, q, 3.) {
            let (x, gap) = (at(d), gap_at(c, d));
            if x > 1.35 && x < gap - 1.35 {
                b.box_(Mat::STEEL, d, x, -0.055, 0.48, 0.036, 2.5, 0xd2cfc9);
            }
        }
        for (d, x) in [(from + 1.6, at(from)), (to - 1.6, at(to))] {
            if d >= a && d < z {
                b.box_(Mat::PAINT, d, x, -0.1, 2.5, 0.09, 0.26, 0xd9a62c);
                b.box_(Mat::STEEL, d, x, -0.06, 0.5, 0.1, 0.3, 0xb9bcba);
            }
        }
    }
}

fn samga(c: &Course) -> Option<&Platform> {
    c.stations.iter().find(|s| c.line.code == "Kk" && s.stop.code == "Y116")
}
/// Where the parapet on one side opens for the depot triangle.
pub fn depot_openings(c: &Course, a: f64, z: f64, side: f64) -> Vec<[f64; 2]> {
    // The branch leaves on the outside of the track to Everland, which runs on
    // the right.
    let Some(st) = samga(c).filter(|_| side == -c.dir) else { return vec![] };
    let runs = [[-199., -158.], [-319., -278.]].map(|[p, q]| {
        let (u, v) = (st.d + p * c.dir, st.d + q * c.dir);
        [js::min(u, v), js::max(u, v)]
    });
    clip(runs.into_iter(), a, z, 0.)
}

/// A point on a depot road: distance and offset on the main line, the unit
/// normal in that plane, and the offset to the right of the Everland track.
#[derive(Clone, Copy)]
struct Node {
    d: f64,
    x: f64,
    u: f64,
    v: f64,
    s: f64,
}
/// The two curved viaducts to the depot, drawn with the section that holds
/// their middle.
pub fn depot_triangle(b: &Batch, a: f64, z: f64, gauge: f64) {
    let c = &*b.course;
    let Some(st) = samga(c) else { return };
    let middle = st.d - 236. * c.dir;
    if middle < a || middle >= z {
        return;
    }
    let roads = DEPOT_ROADS.each_ref().map(|points| {
        let mut out: Vec<Node> = points
            .iter()
            .map(|&[t, s]| {
                let d = st.d + t * c.dir;
                Node { d, s, x: if c.dir > 0. { -s } else { gap_at(c, d) + s }, u: 0., v: 0. }
            })
            .collect();
        for i in 0..out.len() {
            let (p, q) = (out[i.saturating_sub(1)], out[(i + 1).min(out.len() - 1)]);
            let l = js::hypot(&[q.d - p.d, q.x - p.x]);
            out[i].u = -(q.x - p.x) / l;
            out[i].v = (q.d - p.d) / l;
        }
        out
    });
    let point = |o: &Node, e: f64, y: f64| b.coord(o.d + o.u * e, o.x + o.v * e, y);
    let strip = |key: Mat, o: &Node, q: &Node, row: &[[f64; 2]], color: u32, tile: f64| {
        for pair in row.windows(2) {
            let ([e, h], [f, k]) = (pair[0], pair[1]);
            let p = [point(o, e, h), point(o, f, k), point(q, f, k), point(q, e, h)];
            b.quad(key, p[0], p[1], p[2], p[3], color, tile);
            b.quad(key, p[3], p[2], p[1], p[0], color, tile);
        }
    };
    for (n, road) in roads.iter().enumerate() {
        let other = &roads[1 - n];
        // Nothing solid may stand in the other branch or on the main deck.
        let free = |o: &Node, e: f64| {
            o.s + (if c.dir > 0. { -1. } else { 1. }) * o.v * e > 2.5
                && other.iter().all(|q| js::hypot(&[q.d - o.d - o.u * e, q.x - o.x - o.v * e]) > 2.2)
        };
        let mut run = 0.;
        for pair in road.windows(2) {
            let (o, q) = (&pair[0], &pair[1]);
            if q.s > 1.2 {
                strip(Mat::CEMENT, o, q, &[[-1.95, -0.31], [1.95, -0.31]], 0xcad0d8, 2.4);
            }
            if q.s > 3. {
                strip(Mat::CEMENT, o, q, &[[-2.63, -0.4], [-2.3, -1.7], [2.3, -1.7], [2.63, -0.4]], 0xb4b9bd, 2.4);
            }
            for s in [-1., 1.] {
                let e = s * gauge;
                if o.s > 0.12 {
                    let left = [[e - 0.06, -0.15], [e - 0.012, -0.12], [e - 0.012, -0.05], [e - 0.033, -0.016]];
                    let right = [[e + 0.033, -0.016], [e + 0.012, -0.05], [e + 0.012, -0.12], [e + 0.06, -0.15]];
                    strip(Mat::RAIL_WEB, o, q, &left, 0x724c36, 0.65);
                    strip(Mat::RAIL_WEB, o, q, &right, 0x724c36, 0.65);
                    strip(Mat::CHROME, o, q, &[[e - 0.033, -0.012], [e + 0.033, -0.012]], 0xd7c9b5, 1.);
                }
                let w = s * 2.36;
                if free(o, w) && free(q, w) {
                    let wall = [[w, -0.4], [w, 1.14], [w + s * 0.27, 1.14], [w + s * 0.27, -0.4]];
                    strip(Mat::CEMENT, o, q, &wall, 0xb4c2d2, 2.);
                }
            }
            if q.s > 1.4 {
                strip(Mat::STEEL, o, q, &[[-0.24, -0.07], [-0.24, -0.04], [0.24, -0.04], [0.24, -0.07]], 0xd2cfc9, 0.8);
            }
            if o.s > 0.9 {
                let yaw = js::atan2(q.x - o.x, q.d - o.d);
                for s in [-1., 1.] {
                    for t in [0., 0.5] {
                        let (d, x) = (o.d + (q.d - o.d) * t, o.x + (q.x - o.x) * t);
                        b.box_r(Mat::CEMENT, d + o.u * s * gauge, x + o.v * s * gauge, -0.225, 0.44, 0.13, 0.36, 0xa4aab0, yaw, 0., 0.);
                    }
                }
            }
            run += js::hypot(&[q.d - o.d, q.x - o.x]);
            // Round piers with a flared head, one for each road until they meet.
            if run > 24. && q.s > 9. && q.s < 100. && (n == 0 || q.s < 52.) {
                run = 0.;
                let shared = q.s >= 52.;
                let d = if shared { q.d - 2.15 * c.dir } else { q.d };
                b.pole(Mat::CEMENT, d, q.x, -6.6, 0.85, 9.2, 0xb7b9b8);
                b.pole(Mat::CEMENT, d, q.x, -2.1, if shared { 2.6 } else { 1.7 }, 0.8, 0xb7b9b8);
            }
        }
    }
}

/// From and to, along the course.
pub(in crate::scene) fn walks(c: &Course, gojin: bool) -> Vec<[f64; 2]> {
    let known = |code: &str| WALKS.iter().chain(gojin.then_some(&GOJIN)).filter(move |w| *w.0 == *code).map(|w| w.1).collect::<Vec<_>>();
    c.stations
        .iter()
        .flat_map(|st| known(&st.stop.code).into_iter().map(|w| w.map(|t| st.d + t * c.dir)))
        .map(|[p, q]| [js::min(p, q), js::max(p, q)])
        .collect()
}
/// Walk outside the parapet with a white tube railing.
pub fn service_walk(b: &Batch, a: f64, z: f64, side: f64, edge: f64, axis: Axis) {
    let c = &*b.course;
    let (inner, outer) = (side * edge, side * (edge + 1.05));
    let along = || Sweep { shift: Some(axis), ..Sweep::default() };
    for [p, q] in clip(walks(c, !WEB_LOOK).into_iter(), a, z, 0.) {
        let deck = [P(inner, 0.98), P(inner, 1.14), P(outer, 1.14), P(outer, 0.98), P(inner, 0.98)];
        b.sweep_with(Mat::CEMENT, p, q, &deck, 0xc6ccd0, 2., 2.5, along());
        for h in [1.55, 1.92, 2.24] {
            let tube = [P(outer - 0.024, h), P(outer, h + 0.024), P(outer + 0.024, h), P(outer, h - 0.024), P(outer - 0.024, h)];
            b.sweep_with(Mat::STEEL, p, q, &tube, 0xe2e5e5, 1., 2.5, along());
        }
        for d in marks(p, q, 2.) {
            b.box_(Mat::STEEL, d, axis(d) + outer, 1.69, 0.05, 1.1, 0.05, 0xe2e5e5);
        }
    }
}
