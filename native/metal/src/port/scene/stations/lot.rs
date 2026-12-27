//! Paved ground beside a station, laid in map coordinates on the terrain:
//! access roads, forecourts and car parks that the road map leaves out.
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::avenue_trees;
use crate::scene::props::road_cars::street::standing;
use crate::scene::props::trees_kr::Species;
use crate::scene::road_models::RoadVehicle;
use crate::scene::seoul_facades::{BARK, CROWNS, FOLIAGE};
use crate::scene::street_finish::{ASPHALT, LED, MARKING, PAINTED, SIDEWALK, street_materials};
use crate::scene::verge::{VergeLand, verge_land};
use std::sync::{Arc, LazyLock};

pub type Point = [f64; 2];

/// Fresh blacktop, and the bleached surface of an old car park.
pub const BLACKTOP: (Mat, u32) = (ASPHALT, 0xb4b6b8);
pub const WORN: (Mat, u32) = (ASPHALT, 0xf4f2ec);
pub const GREY_BLOCK: (Mat, u32) = (SIDEWALK, 0xd6d8d8);
/// Blocks round the exits of the newer extensions.
pub const WALK_BLOCK: (Mat, u32) = (SIDEWALK, 0xd9d7d1);
pub const RED_BLOCK: (Mat, u32) = (SIDEWALK, 0xe0b896);
pub const LINE: u32 = 0xeae9df;
pub const AMBER: u32 = 0xe6ac27;
const KERB: u32 = 0xb9b8b1;
const POST: u32 = 0x34383b;
/// Tops above the terrain.
pub const ROAD: f64 = 0.12;
pub const WALK: f64 = 0.27;
/// Facets of the paving are no longer than this, so they follow the terrain.
const GRID: f64 = 4.;

/// Negative U selects the pattern laid in map space, as in `campus`.
static TRIANGLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let uv = [-1., 0., -1., 0., -1., 0.];
    let triangle = Geometry::from_lists(&[], &[0., 0., 0., 0., 0., 1., 1., 0., 0.], None, Some(&uv), None);
    Arc::new(triangle.compute_vertex_normals().bound())
});
const CARS: Mat = mat("Seoul road vehicles");

/// A smooth line on the map, measured from its first knot.
pub struct Path {
    points: Vec<Point>,
    chain: Vec<f64>,
}
impl Path {
    pub fn new(knots: &[Point]) -> Self {
        let mut curve = CatmullRomCurve3::new(knots.iter().map(|[x, z]| v3(*x, 0., *z)).collect());
        curve.arc_length_divisions = 1000;
        let n = js::max(1., js::ceil(curve.get_length() / 1.5)) as usize;
        let points: Vec<Point> = curve.get_spaced_points(n).iter().map(|p| [p.x, p.z]).collect();
        let mut chain = vec![0.];
        for w in points.windows(2) {
            chain.push(chain[chain.len() - 1] + js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]));
        }
        Self { points, chain }
    }
    pub fn length(&self) -> f64 {
        self.chain[self.chain.len() - 1]
    }
    /// The point at `t` and the direction there, blended between the pieces.
    fn frame(&self, t: f64) -> (Point, Point) {
        let last = self.points.len() - 1;
        let i = self.chain.partition_point(|c| *c <= t).clamp(1, last);
        let piece = |i: usize| {
            let (p, q) = (self.points[i - 1], self.points[i]);
            let l = self.chain[i] - self.chain[i - 1];
            [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
        };
        let (own, along) = (piece(i), t - self.chain[i - 1]);
        let k = along / (self.chain[i] - self.chain[i - 1]);
        let beside = piece(if k < 0.5 { js::max(1., i as f64 - 1.) as usize } else { (i + 1).min(last) });
        let share = js::min(js::abs(k - 0.5), 0.5);
        let mix = |j: usize| own[j] * (1. - share) + beside[j] * share;
        let l = js::hypot(&[mix(0), mix(1)]);
        let p = self.points[i - 1];
        ([p[0] + own[0] * along, p[1] + own[1] * along], [mix(0) / l, mix(1) / l])
    }
    /// `q` metres to the right of the way at `t`.
    pub fn at(&self, t: f64, q: f64) -> Point {
        let ([x, z], [dx, dz]) = self.frame(t);
        [x - dz * q, z + dx * q]
    }
    pub fn yaw(&self, t: f64) -> f64 {
        let (_, [dx, dz]) = self.frame(t);
        js::atan2(dx, dz)
    }
}
/// Evenly spaced from `a` to `b`, both included.
fn stops(a: f64, b: f64, pitch: f64) -> impl Iterator<Item = f64> {
    let n = js::max(1., js::ceil((b - a) / pitch));
    js::range_to(0., n).map(move |i| a + (b - a) * i / n)
}
pub fn within(polygon: &[Point], x: f64, z: f64) -> bool {
    let mut inside = false;
    let mut a = polygon[polygon.len() - 1];
    for &b in polygon {
        if (a[1] > z) != (b[1] > z) && x < a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
        a = b;
    }
    inside
}

fn moved(p: Vector3, x: f64, y: f64, z: f64) -> Vector3 {
    v3(p.x + x, p.y + y, p.z + z)
}

/// The same at a given foot, for a batch without a lot.
pub fn red_pine(b: &Batch, foot: Vector3, h: f64, rng: &Random) {
    if !b.kit.has(FOLIAGE) || !b.kit.has(BARK) {
        return;
    }
    let brace = |top: Vector3| {
        // Three props hold a new tree.
        for k in 0..3 {
            let a = k as f64 * PI * 2. / 3.;
            b.rod(BARK, moved(foot, js::sin(a) * 1.1, 0., js::cos(a) * 1.1), top, 0.035, 0x8a7258, 0.);
        }
    };
    if b.kit.has(avenue_trees::WOOD) {
        // As many numbers as the cards below take.
        let chance: [f64; 18] = std::array::from_fn(|_| rng.next());
        avenue_trees::stand(b, Species::Pine, foot, [h * (0.5 + 0.14 * chance[2]), h, 1.], [chance[0], chance[1]]);
        brace(moved(foot, 0., h * 0.2, 0.));
        return;
    }
    let lean = [(rng.next() - 0.5) * h * 0.08, (rng.next() - 0.5) * h * 0.08];
    let on = |r: f64| moved(foot, lean[0] * r, h * r, lean[1] * r);
    b.rod(BARK, moved(foot, 0., -0.4, 0.), on(0.55), h * 0.017, 0x6d4f3f, 0.);
    b.rod(BARK, on(0.55), on(0.93), h * 0.01, 0x7b5544, 0.);
    for [r, wide] in [[0.5, 0.3], [0.62, 0.4], [0.74, 0.34], [0.84, 0.24]] {
        let spread = h * wide * (0.85 + rng.next() * 0.3);
        let at = on(r);
        let off = (rng.next() - 0.5) * h * 0.1;
        let mut m = Matrix4::new();
        m.make_rotation_y(rng.next() * PI);
        m.scale(v3(spread, h * 0.2, spread));
        m.set_position(at.x + off, at.y - h * 0.03, at.z - off);
        b.add(&CROWNS[2], FOLIAGE, &m, tint(0x6f8a68, 0.55 + rng.next() * 0.3));
    }
    brace(on(0.2));
}

/// One flat triangle of paving, right side up, its pattern laid in map space.
pub fn paved(b: &Batch, key: Mat, [a, q, r]: [Vector3; 3], color: u32) {
    let (mut x, mut z) = (*q.clone().sub(a), *r.clone().sub(a));
    let area = x.z * z.x - x.x * z.z;
    if js::abs(area) < 0.001 {
        return;
    }
    // The normal of the shape points up when Z turns to X.
    if area > 0. {
        std::mem::swap(&mut x, &mut z);
    }
    let m = *Matrix4::new().make_basis(x, v3(0., 1., 0.), z).set_position(a.x, a.y, a.z);
    b.add(&TRIANGLE, key, &m, color);
}

pub struct Lot<'a> {
    pub b: &'a Batch,
    land: Arc<VergeLand>,
}
impl<'a> Lot<'a> {
    /// Nothing where the terrain is unknown.
    pub fn new(b: &'a Batch) -> Option<Self> {
        let land = verge_land(&b.course).filter(|l| l.ground.is_some())?;
        street_materials(&b.kit);
        Some(Self { b, land })
    }
    pub fn level(&self, [x, z]: Point) -> f64 {
        self.land.ground.as_ref().map_or(0., |ground| ground(x, z))
    }
    pub fn on(&self, p: Point, lift: f64) -> Vector3 {
        v3(p[0], self.level(p) + lift, p[1])
    }
    fn triangle(&self, key: Mat, a: Vector3, b: Vector3, c: Vector3, color: u32) {
        paved(self.b, key, [a, b, c], color);
    }
    fn four(&self, key: Mat, p: [Point; 4], lift: f64, color: u32) {
        let [a, b, c, d] = p.map(|p| self.on(p, lift));
        self.facet(key, a, b, c, d, color);
    }
    /// Only the finishes of the street know the pattern laid in map space.
    fn facet(&self, key: Mat, a: Vector3, b: Vector3, c: Vector3, d: Vector3, color: u32) {
        if key != ASPHALT && key != SIDEWALK {
            return self.b.quad(key, a, d, c, b, color, if key == Mat::RIBS { 0.3 } else { 1. });
        }
        self.triangle(key, a, b, c, color);
        self.triangle(key, a, c, d, color);
    }
    /// A convex piece of ground.
    pub fn patch(&self, (key, color): (Mat, u32), corners: &[Point], lift: f64) {
        let mut pieces = vec![corners.to_vec()];
        for axis in 0..2 {
            let values = || corners.iter().map(move |p| p[axis]);
            let (low, high) = (js::min_of(values()), js::max_of(values()));
            let mut k = (js::floor(low / GRID) + 1.) * GRID;
            while k < high {
                let mut parts = vec![];
                for polygon in pieces {
                    let (mut under, mut over) = (vec![], vec![]);
                    let mut a = polygon[polygon.len() - 1];
                    for b in polygon {
                        let (s, t) = (a[axis] - k, b[axis] - k);
                        if s * t < 0. {
                            let r = s / (s - t);
                            let p = [a[0] + (b[0] - a[0]) * r, a[1] + (b[1] - a[1]) * r];
                            under.push(p);
                            over.push(p);
                        }
                        if t <= 0. {
                            under.push(b);
                        }
                        if t >= 0. {
                            over.push(b);
                        }
                        a = b;
                    }
                    parts.extend([under, over].into_iter().filter(|p| p.len() >= 3));
                }
                pieces = parts;
                k += GRID;
            }
        }
        for polygon in pieces {
            let a = self.on(polygon[0], lift);
            for side in polygon[1..].windows(2) {
                let (b, c) = (self.on(side[0], lift), self.on(side[1], lift));
                self.facet(key, a, b, c, c, color);
            }
        }
    }
    /// A strip along a path. Both edges may move with the distance.
    pub fn strip(&self, (key, color): (Mat, u32), path: &Path, [from, to]: Point, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64, lift: &dyn Fn(f64) -> f64) {
        let along: Vec<f64> = stops(from, to, 2.).collect();
        for w in along.windows(2) {
            let (u, v) = (w[0], w[1]);
            let (l, r) = ([left(u), left(v)], [right(u), right(v)]);
            let n = js::max(1., js::ceil(js::max(r[0] - l[0], r[1] - l[1]) / GRID));
            for i in js::range(0., n) {
                let q = |k: usize, i: f64| l[k] + (r[k] - l[k]) * i / n;
                let point = |t: f64, k: usize, i: f64| self.on(path.at(t, q(k, i)), lift(t));
                let (a, b, c, d) = (point(u, 0, i), point(u, 0, i + 1.), point(v, 1, i + 1.), point(v, 1, i));
                self.facet(key, a, b, c, d, color);
            }
        }
    }
    /// Kerbstones whose road side is at `q(t)`. `side` points to the walk.
    pub fn kerb(&self, path: &Path, [from, to]: Point, q: &dyn Fn(f64) -> f64, side: f64) {
        let along: Vec<f64> = stops(from, to, 2.).collect();
        for w in along.windows(2) {
            self.stone(path.at(w[0], q(w[0])), path.at(w[1], q(w[1])), path.at(w[1], q(w[1]) + side * 0.18), path.at(w[0], q(w[0]) + side * 0.18));
        }
    }
    fn stone(&self, a: Point, b: Point, c: Point, d: Point) {
        self.four(Mat::CEMENT, [a, b, c, d], WALK + 0.012, KERB);
        for (p, q) in [(a, b), (c, d)] {
            self.b.quad(Mat::CEMENT, self.on(p, -0.1), self.on(q, -0.1), self.on(q, WALK + 0.012), self.on(p, WALK + 0.012), KERB, 1.);
        }
    }
    /// Kerbstones round a convex bed or island.
    pub fn rim(&self, corners: &[Point]) {
        let middle = corners.iter().fold([0., 0.], |m, p| [m[0] + p[0] / corners.len() as f64, m[1] + p[1] / corners.len() as f64]);
        let inner = |p: Point| {
            let l = js::hypot(&[p[0] - middle[0], p[1] - middle[1]]);
            [p[0] + (middle[0] - p[0]) * 0.22 / l, p[1] + (middle[1] - p[1]) * 0.22 / l]
        };
        let mut a = corners[corners.len() - 1];
        for &b in corners {
            let cut: Vec<f64> = stops(0., 1., 1. / js::max(1., js::ceil(js::hypot(&[b[0] - a[0], b[1] - a[1]]) / 3.))).collect();
            let mix = |p: Point, q: Point, r: f64| [p[0] + (q[0] - p[0]) * r, p[1] + (q[1] - p[1]) * r];
            for w in cut.windows(2) {
                self.stone(mix(a, b, w[0]), mix(a, b, w[1]), mix(inner(a), inner(b), w[1]), mix(inner(a), inner(b), w[0]));
            }
            a = b;
        }
    }
    /// Paint `w` across and `l` along `yaw`, centred on `p`.
    pub fn paint(&self, p: Point, yaw: f64, w: f64, l: f64, color: u32) {
        let (s, c) = js::sin_cos(yaw);
        let rise = (self.level([p[0] + s * l / 2., p[1] + c * l / 2.]) - self.level([p[0] - s * l / 2., p[1] - c * l / 2.])) / l;
        let turn = *Quaternion::default().set_from_euler(Euler::ordered(-js::atan2(rise, 1.), yaw, 0., Order::YXZ));
        self.b.add(&MARKING, PAINTED, Matrix4::new().compose(self.on(p, ROAD + 0.022), turn, v3(w, 1., l)), color);
    }
    pub fn stripe(&self, path: &Path, [from, to]: Point, q: &dyn Fn(f64) -> f64, w: f64, color: u32) {
        let along: Vec<f64> = stops(from, to, 2.).collect();
        for t in along.windows(2) {
            let (a, b) = (path.at(t[0], q(t[0])), path.at(t[1], q(t[1])));
            self.line(a, b, w, color);
        }
    }
    pub fn line(&self, a: Point, b: Point, w: f64, color: u32) {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        self.paint([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], js::atan2(dx, dz), w, js::hypot(&[dx, dz]) + 0.02, color);
    }
    pub fn block(&self, key: Mat, p: Point, low: f64, high: f64, w: f64, l: f64, color: u32, yaw: f64) {
        let y = self.level(p);
        self.b.block(key, p[0], y + (low + high) / 2., p[1], w, high - low, l, color, yaw);
    }
    pub fn mast(&self, key: Mat, p: Point, r: f64, h: f64, color: u32) {
        self.b.rod(key, self.on(p, -0.3), self.on(p, h), r, color, 0.);
    }
    /// Street light with one short arm towards `yaw`.
    pub fn lamp(&self, p: Point, yaw: f64, h: f64, color: u32) {
        let (s, c) = js::sin_cos(yaw);
        let out = |r: f64, y: f64| moved(self.on(p, 0.), s * r, y, c * r);
        self.mast(Mat::STEEL, p, 0.07, h, color);
        self.block(Mat::STEEL, p, 0.2, 0.9, 0.24, 0.24, color, yaw);
        self.b.rod(Mat::STEEL, out(0., h - 0.35), out(1.3, h + 0.1), 0.035, color, 0.);
        let head = out(1.65, h + 0.12);
        self.b.block(Mat::PAINT, head.x, head.y, head.z, 0.28, 0.1, 0.8, POST, yaw);
        self.b.block(LED, head.x, head.y - 0.056, head.z, 0.2, 0.012, 0.6, 0xffffff, yaw);
    }
    pub fn bollard(&self, p: Point, color: u32) {
        self.mast(Mat::PAINT, p, 0.045, 0.86, color);
        self.b.rod(Mat::PAINT, self.on(p, 0.62), self.on(p, 0.74), 0.049, 0xf2f0ea, 0.);
    }
    /// Stout black post with two yellow bands.
    pub fn stub(&self, p: Point) {
        self.b.rod(Mat::PAINT, self.on(p, 0.1), self.on(p, 0.98), 0.1, 0x222426, 0.);
        for y in [0.62, 0.86] {
            self.b.rod(Mat::PAINT, self.on(p, y), self.on(p, y + 0.09), 0.104, 0xe8b51f, 0.);
        }
    }
    /// Stainless railing whose bars bow between the posts.
    pub fn hoops(&self, a: Point, b: Point) {
        let long = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
        let n = js::max(1., js::round(long / 2.));
        let at = |i: f64| [a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n];
        for i in js::range_to(0., n) {
            self.b.rod(Mat::STEEL, self.on(at(i), 0.1), self.on(at(i), 1.12), 0.045, 0xc3c6c6, 0.);
            if i == n {
                break;
            }
            for y in [0.5, 0.72, 0.94] {
                for j in 0..4 {
                    let bow = |k: f64| 0.16 * js::sin(PI * k);
                    let (u, v) = (j as f64 / 4., (j as f64 + 1.) / 4.);
                    self.b.rod(Mat::STEEL, self.on(at(i + u), y + bow(u)), self.on(at(i + v), y + bow(v)), 0.024, 0xc3c6c6, 0.);
                }
            }
        }
    }
    pub fn car(&self, p: Point, yaw: f64, rng: &Random) {
        if !self.b.kit.has(CARS) {
            return;
        }
        const PAINTS: [u32; 8] = [0xf0f1ef, 0xe4e6e6, 0x9ca1a4, 0x5b6165, 0x1f2326, 0x15181a, 0x34435a, 0x7c2b2a];
        let pick = rng.next();
        use RoadVehicle::*;
        let kind = if pick < 0.5 { Sedan } else if pick < 0.86 { Suv } else if pick < 0.93 { Truck } else { Van };
        let color = if matches!(kind, Truck | Van) { 0xeceeee } else { PAINTS[(rng.next() * 8.) as usize] };
        let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), yaw + (rng.next() - 0.5) * 0.03);
        self.b.add(standing(kind), CARS, Matrix4::new().compose(self.on(p, ROAD), turn, v3(1., 1., 1.)), color);
    }
    /// Red pine of a street planting: a bare trunk below flat tufts.
    pub fn red_pine(&self, p: Point, h: f64, rng: &Random) {
        red_pine(self.b, self.on(p, 0.), h, rng);
    }
    /// Low bushes scattered over a convex bed.
    pub fn shrubs(&self, corners: &[Point], pitch: f64, h: f64, color: u32, rng: &Random) {
        if !self.b.kit.has(FOLIAGE) {
            return;
        }
        let range = |axis: usize| {
            let values = || corners.iter().map(move |p| p[axis]);
            js::upto(js::min_of(values()), js::max_of(values()), pitch).collect::<Vec<_>>()
        };
        for x in range(0) {
            for z in range(1) {
                let p = [x + rng.next() * pitch, z + rng.next() * pitch];
                let (turn, size) = (rng.next() * PI, h * (0.75 + rng.next() * 0.5));
                if !within(corners, p[0], p[1]) {
                    continue;
                }
                let y = self.level(p);
                if self.b.kit.has(avenue_trees::WOOD) {
                    // Low clipped shrubs of a station square keep their leaves.
                    avenue_trees::bush(self.b, true, v3(p[0], y + 0.05, p[1]), [size * 1.45, size], [turn / PI, rng.next()]);
                    continue;
                }
                let mut m = Matrix4::new();
                m.make_rotation_y(turn);
                m.scale(v3(size * 1.35, size, size * 1.35));
                m.set_position(p[0], y - size * 0.18 + 0.1, p[1]);
                self.b.add(&CROWNS[if turn < 1.5 { 0 } else { 2 }], FOLIAGE, &m, tint(color, 0.5 + rng.next() * 0.4));
            }
        }
    }
    /// Black exit pillar with an amber head, on all four sides.
    pub fn pillar(&self, p: Point, yaw: f64, station: &str, en: &str, exit: &str, [w, h]: [f64; 2]) {
        let name = format!("Lot exit {station} {exit}");
        let key = mat(&name);
        if !self.b.kit.has(key) {
            let map = canvas_map(128., 1280., |c, w, h| {
                c.set_fill_style(css("#2b2b2c"));
                c.fill_rect(0., 0., w, h);
                c.set_fill_style(css("#eba421"));
                c.fill_rect(0., 0., w, 132.);
                c.set_fill_style(css("#26272a"));
                c.fill_rect(36., 28., 56., 60.);
                c.fill_rect(30., 98., 68., 7.);
                c.set_fill_style(css("#eba421"));
                c.fill_rect(44., 40., 40., 20.);
                c.set_text_align(Align::Center);
                c.set_text_baseline(Baseline::Middle);
                let text = |t: &str, y: f64, size: f64, color: &str| {
                    c.set_fill_style(css(color));
                    c.set_font(Font::new(station_font(false, t), 700, size));
                    c.fill_text(t, w / 2., y, Some(w - 16.));
                };
                text(exit, 204., 100., "#eba421");
                text("출입구", 276., 24., "#eba421");
                for (i, t) in station.chars().enumerate() {
                    text(&t.to_string(), 366. + 88. * i as f64, 74., "#f3f3f0");
                }
                text(en, 366. + 88. * station.chars().count() as f64, 21., "#d8d8d4");
            });
            self.b.kit.sign(&name, &Arc::new(map), 0.92);
        }
        self.b.own_sign(key);
        self.block(Mat::RUBBER, p, -0.1, WALK + 0.06, w + 0.5, w + 0.5, 0x3a3c3d, yaw);
        self.block(key, p, WALK, h, w, w, 0xffffff, yaw);
        self.block(Mat::PAINT, p, h, h + 0.03, w + 0.02, w + 0.02, 0xeba421, yaw);
    }
    /// Dark steel bus shelter with a cantilevered roof. The roof reaches
    /// towards the road, `yaw` looks along it with the road on the left.
    pub fn bus_roof(&self, p: Point, yaw: f64, long: f64) {
        let (s, c) = js::sin_cos(yaw);
        let at = |along: f64, out: f64| [p[0] + s * along + c * out, p[1] + c * along - s * out];
        for k in [-1., 1.] {
            self.block(Mat::PAINT, at(k * (long / 2. - 0.35), -0.55), 0.2, 2.75, 0.22, 0.3, 0x2a2c2f, yaw);
        }
        self.block(Mat::PAINT, at(0., 0.05), 2.72, 2.82, 2.1, long, 0x2a2c2f, yaw);
        self.block(Mat::PAINT, at(0., 1.09), 2.66, 2.86, 0.08, long + 0.1, 0x1d1f21, yaw);
        self.block(Mat::GLASS, at(0.4, -0.55), 0.5, 2.3, 0.03, long - 1.6, 0xbfd3d6, yaw);
        self.block(Mat::PAINT, at(0.3, -0.05), 0.68, 0.75, 0.42, 1.9, 0x8a4a2c, yaw);
        for k in [-0.6, 1.2] {
            self.block(Mat::PAINT, at(k, -0.05), 0.25, 0.68, 0.36, 0.09, 0x2a2c2f, yaw);
        }
        // The route board beside it.
        self.block(Mat::PAINT, at(-long / 2. - 0.9, 0.5), 0.2, 2.5, 0.09, 0.5, 0x2a2c2f, yaw);
        self.block(Mat::PAINT, at(-long / 2. - 0.9, 0.5), 1.95, 2.42, 0.11, 0.42, 0x2f7fb4, yaw);
    }
}

/// Dark board across an entrance: route badge, both names and the number of
/// the exit. Fifteen times as wide as high.
pub fn door_board(b: &Batch, station: &str, en: &str, exit: &str, badge: &str) -> Mat {
    let name = format!("Lot door {station} {exit}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(1440., 96., |c, w, h| {
            c.set_fill_style(css("#4b4744"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css(badge));
            c.begin_path();
            c.arc(70., h / 2., 30., 0., PI * 2.);
            c.fill();
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let text = |t: &str, x: f64, size: f64, width: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(station_font(false, t), 700, size));
                c.fill_text(t, x, h / 2. + 3., Some(width));
            };
            text(station, w * 0.45, 60., 240., "#f3f2ee");
            text(en, w * 0.58, 27., 180., "#dcdad4");
            text(exit, w - 80., 66., 60., "#eba421");
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

/// Ground taken by the lots below, where the land of the line grows nothing.
pub fn lot_ground(line: &str, x: f64, z: f64) -> bool {
    match line {
        "K7" => within(&super::jangam_yard::GROUND, x, z),
        "K8" => within(&super::namwirye_yard::GROUND, x, z),
        "K2" => crate::scene::props::placing::yanghwa_ground(x, z),
        "K4" | "Kd" => crate::scene::props::placing::under_viaduct_ground(x, z),
        "Kc" => crate::scene::props::placing::jungnang_ground(x, z),
        "Kj" | "KjD" | "K1" | "K1S" | "K1D" => crate::scene::props::placing::under_between_ground(line, x, z),
        "Kf" | "KfG" => crate::scene::props::placing::jungnang_ground(x, z) || crate::scene::props::placing::chuncheon_ground(x, z),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_keeps_its_offset() {
        let path = Path::new(&[[0., 0.], [40., 0.], [60., 20.], [60., 60.]]);
        assert!(path.length() > 90. && path.length() < 125.);
        let [x, z] = path.at(1., 3.);
        assert!(js::abs(x - 1.) < 0.7 && js::abs(z - 3.) < 0.7, "{x} {z}");
        for t in stops(1., path.length() - 1., 3.) {
            let ([x, z], [u, v]) = (path.at(t, 0.), path.at(t, -4.));
            assert!(js::abs(js::hypot(&[u - x, v - z]) - 4.) < 1e-6);
        }
    }
    #[test]
    fn grounds() {
        assert!(lot_ground("K8", 14270., 11425.) && !lot_ground("K8", 14210., 11440.) && !lot_ground("K7", 14270., 11425.));
        assert!(lot_ground("K7", 6740., -14940.) && !lot_ground("K7", 6640., -14890.));
    }
}
