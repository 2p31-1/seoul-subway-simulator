use super::{Matrix4, Vector2, Vector3, clamp, v2};
use crate::js;
use std::sync::OnceLock;

/// What a curve needs from its points.
pub trait Point: Copy + PartialEq + Default {
    fn minus(self, other: Self) -> Self;
    fn unit(self) -> Self;
    fn distance(self, other: Self) -> f64;
}
impl Point for Vector2 {
    fn minus(mut self, other: Self) -> Self {
        *self.sub(other)
    }
    fn unit(mut self) -> Self {
        *self.normalize()
    }
    fn distance(self, other: Self) -> f64 {
        self.distance_to(other)
    }
}
impl Point for Vector3 {
    fn minus(mut self, other: Self) -> Self {
        *self.sub(other)
    }
    fn unit(mut self) -> Self {
        *self.normalize()
    }
    fn distance(self, other: Self) -> f64 {
        self.distance_to(other)
    }
}

/// Cumulative chord lengths of a curve, computed once.
#[derive(Clone, Debug, Default)]
pub struct Lengths(OnceLock<Vec<f64>>);

/// `extras/core/Curve`. Only `get_point` differs between most curves.
pub trait Curve {
    type P: Point;
    fn get_point(&self, t: f64) -> Self::P;
    fn cache(&self) -> &Lengths;
    fn arc_length_divisions(&self) -> usize {
        200
    }

    fn get_point_at(&self, u: f64) -> Self::P {
        self.get_point(self.get_u_to_t_mapping(u))
    }
    fn get_points(&self, divisions: usize) -> Vec<Self::P> {
        (0..=divisions).map(|d| self.get_point(d as f64 / divisions as f64)).collect()
    }
    fn get_spaced_points(&self, divisions: usize) -> Vec<Self::P> {
        (0..=divisions).map(|d| self.get_point_at(d as f64 / divisions as f64)).collect()
    }
    fn get_length(&self) -> f64 {
        *self.get_lengths().last().unwrap()
    }
    fn get_lengths(&self) -> &[f64] {
        self.cache().0.get_or_init(|| {
            let mut list = vec![0.];
            let mut last = self.get_point(0.);
            let mut sum = 0.;
            let divisions = self.arc_length_divisions();
            for p in 1..=divisions {
                let current = self.get_point(p as f64 / divisions as f64);
                sum += current.distance(last);
                list.push(sum);
                last = current;
            }
            list
        })
    }
    fn get_u_to_t_mapping(&self, u: f64) -> f64 {
        let lengths = self.get_lengths();
        let at = |i: isize| usize::try_from(i).ok().and_then(|i| lengths.get(i).copied()).unwrap_or(f64::NAN);
        let last = lengths.len() as isize - 1;
        let target = u * at(last);
        let (mut low, mut high) = (0, last);
        while low <= high {
            let i = low + (high - low) / 2;
            let comparison = at(i) - target;
            if comparison < 0. {
                low = i + 1;
            } else if comparison > 0. {
                high = i - 1;
            } else {
                high = i;
                break;
            }
        }
        let i = high;
        if at(i) == target {
            return i as f64 / last as f64;
        }
        let (before, after) = (at(i), at(i + 1));
        (i as f64 + (target - before) / (after - before)) / last as f64
    }
    fn get_tangent(&self, t: f64) -> Self::P {
        let delta = 0.0001;
        let (mut t1, mut t2) = (t - delta, t + delta);
        if t1 < 0. {
            t1 = 0.;
        }
        if t2 > 1. {
            t2 = 1.;
        }
        let (a, b) = (self.get_point(t1), self.get_point(t2));
        b.minus(a).unit()
    }
    fn get_tangent_at(&self, u: f64) -> Self::P {
        self.get_tangent(self.get_u_to_t_mapping(u))
    }
}

pub struct FrenetFrames {
    pub tangents: Vec<Vector3>,
    pub normals: Vec<Vector3>,
    pub binormals: Vec<Vector3>,
}
pub fn compute_frenet_frames(curve: &dyn Curve<P = Vector3>, segments: usize, closed: bool) -> FrenetFrames {
    let tangents: Vec<Vector3> = (0..=segments).map(|i| curve.get_tangent_at(i as f64 / segments as f64)).collect();
    let mut normal = Vector3::default();
    let mut min = f64::MAX;
    let [tx, ty, tz] = [tangents[0].x.abs(), tangents[0].y.abs(), tangents[0].z.abs()];
    if tx <= min {
        min = tx;
        normal.set(1., 0., 0.);
    }
    if ty <= min {
        min = ty;
        normal.set(0., 1., 0.);
    }
    if tz <= min {
        normal.set(0., 0., 1.);
    }
    let mut vec = *tangents[0].clone().cross(normal).normalize();
    let mut normals = vec![*tangents[0].clone().cross(vec)];
    let mut binormals = vec![*tangents[0].clone().cross(normals[0])];
    for i in 1..=segments {
        let mut n = normals[i - 1];
        vec.cross_vectors(tangents[i - 1], tangents[i]);
        if vec.length() > js::EPSILON {
            vec.normalize();
            let theta = js::acos(clamp(tangents[i - 1].dot(tangents[i]), -1., 1.));
            n.apply_matrix4(*Matrix4::new().make_rotation_axis(vec, theta));
        }
        normals.push(n);
        binormals.push(*tangents[i].clone().cross(n));
    }
    if closed {
        let mut theta = js::acos(clamp(normals[0].dot(normals[segments]), -1., 1.));
        theta /= segments as f64;
        if tangents[0].dot(*normals[0].clone().cross(normals[segments])) > 0. {
            theta = -theta;
        }
        for i in 1..=segments {
            normals[i].apply_matrix4(*Matrix4::new().make_rotation_axis(tangents[i], theta * i as f64));
            binormals[i] = *tangents[i].clone().cross(normals[i]);
        }
    }
    FrenetFrames { tangents, normals, binormals }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CurveType {
    #[default]
    Centripetal,
    Chordal,
    CatmullRom,
}
#[derive(Clone, Debug)]
pub struct CatmullRomCurve3 {
    pub points: Vec<Vector3>,
    pub closed: bool,
    pub curve_type: CurveType,
    pub tension: f64,
    pub arc_length_divisions: usize,
    cache: Lengths,
}
impl CatmullRomCurve3 {
    pub fn new(points: Vec<Vector3>) -> Self {
        Self::with(points, false, CurveType::Centripetal, 0.5)
    }
    pub fn with(points: Vec<Vector3>, closed: bool, curve_type: CurveType, tension: f64) -> Self {
        Self { points, closed, curve_type, tension, arc_length_divisions: 200, cache: Lengths::default() }
    }
}
impl Curve for CatmullRomCurve3 {
    type P = Vector3;
    fn arc_length_divisions(&self) -> usize {
        self.arc_length_divisions
    }
    fn cache(&self) -> &Lengths {
        &self.cache
    }
    fn get_point(&self, t: f64) -> Vector3 {
        let points = &self.points;
        let l = points.len() as isize;
        let p = (l - if self.closed { 0 } else { 1 }) as f64 * t;
        let mut int = p.floor() as isize;
        let mut weight = p - p.floor();
        if self.closed {
            if int <= 0 {
                int += (int.abs() / l + 1) * l;
            }
        } else if weight == 0. && int == l - 1 {
            int = l - 2;
            weight = 1.;
        }
        let at = |i: isize| points[(i % l) as usize];
        let p0 = if self.closed || int > 0 { at(int - 1) } else { *points[0].clone().sub(points[1]).add(points[0]) };
        let p1 = at(int);
        let p2 = at(int + 1);
        let end = l as usize - 1;
        let p3 =
            if self.closed || int + 2 < l { at(int + 2) } else { *points[end].clone().sub(points[end - 1]).add(points[end]) };
        let poly = |x0: f64, x1: f64, t0: f64, t1: f64| {
            let c2 = -3. * x0 + 3. * x1 - 2. * t0 - t1;
            let c3 = 2. * x0 - 2. * x1 + t0 + t1;
            let t2 = weight * weight;
            let t3 = t2 * weight;
            x0 + t0 * weight + c2 * t2 + c3 * t3
        };
        if self.curve_type == CurveType::CatmullRom {
            let axis = |a: f64, b: f64, c: f64, d: f64| poly(b, c, self.tension * (c - a), self.tension * (d - b));
            return Vector3::new(axis(p0.x, p1.x, p2.x, p3.x), axis(p0.y, p1.y, p2.y, p3.y), axis(p0.z, p1.z, p2.z, p3.z));
        }
        let pow = if self.curve_type == CurveType::Chordal { 0.5 } else { 0.25 };
        let mut dt0 = js::pow(p0.distance_to_squared(p1), pow);
        let mut dt1 = js::pow(p1.distance_to_squared(p2), pow);
        let mut dt2 = js::pow(p2.distance_to_squared(p3), pow);
        if dt1 < 1e-4 {
            dt1 = 1.;
        }
        if dt0 < 1e-4 {
            dt0 = dt1;
        }
        if dt2 < 1e-4 {
            dt2 = dt1;
        }
        let axis = |x0: f64, x1: f64, x2: f64, x3: f64| {
            let mut t1 = (x1 - x0) / dt0 - (x2 - x0) / (dt0 + dt1) + (x2 - x1) / dt1;
            let mut t2 = (x2 - x1) / dt1 - (x3 - x1) / (dt1 + dt2) + (x3 - x2) / dt2;
            t1 *= dt1;
            t2 *= dt1;
            poly(x1, x2, t1, t2)
        };
        Vector3::new(axis(p0.x, p1.x, p2.x, p3.x), axis(p0.y, p1.y, p2.y, p3.y), axis(p0.z, p1.z, p2.z, p3.z))
    }
}

/// The plane curves a `Path` is made of.
#[derive(Clone, Debug)]
pub enum Segment {
    Line(Vector2, Vector2),
    Ellipse { center: Vector2, radius: Vector2, start: f64, end: f64, clockwise: bool, rotation: f64 },
    Quadratic(Vector2, Vector2, Vector2),
    Cubic(Vector2, Vector2, Vector2, Vector2),
    Spline(Vec<Vector2>),
}
#[derive(Clone, Debug)]
pub struct PathCurve {
    pub segment: Segment,
    cache: Lengths,
}
impl From<Segment> for PathCurve {
    fn from(segment: Segment) -> Self {
        Self { segment, cache: Lengths::default() }
    }
}
impl PathCurve {
    /// `new T.EllipseCurve(...)`.
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(x: f64, y: f64, rx: f64, ry: f64, start: f64, end: f64, clockwise: bool, rotation: f64) -> Self {
        Segment::Ellipse { center: v2(x, y), radius: v2(rx, ry), start, end, clockwise, rotation }.into()
    }
}
impl Curve for PathCurve {
    type P = Vector2;
    fn cache(&self) -> &Lengths {
        &self.cache
    }
    fn get_point(&self, t: f64) -> Vector2 {
        match &self.segment {
            Segment::Line(a, b) => {
                if t == 1. {
                    return *b;
                }
                *b.clone().sub(*a).multiply_scalar(t).add(*a)
            }
            Segment::Ellipse { center, radius, start, end, clockwise, rotation } => {
                let full = js::PI * 2.;
                let mut delta = end - start;
                let same = delta.abs() < js::EPSILON;
                while delta < 0. {
                    delta += full;
                }
                while delta > full {
                    delta -= full;
                }
                if delta < js::EPSILON {
                    delta = if same { 0. } else { full };
                }
                if *clockwise && !same {
                    delta = if delta == full { -full } else { delta - full };
                }
                let angle = start + t * delta;
                let mut x = center.x + radius.x * js::cos(angle);
                let mut y = center.y + radius.y * js::sin(angle);
                if *rotation != 0. {
                    let (c, s) = (js::cos(*rotation), js::sin(*rotation));
                    let (tx, ty) = (x - center.x, y - center.y);
                    x = tx * c - ty * s + center.x;
                    y = tx * s + ty * c + center.y;
                }
                v2(x, y)
            }
            Segment::Quadratic(a, b, c) => {
                let axis = |p0: f64, p1: f64, p2: f64| {
                    let k = 1. - t;
                    k * k * p0 + 2. * (1. - t) * t * p1 + t * t * p2
                };
                v2(axis(a.x, b.x, c.x), axis(a.y, b.y, c.y))
            }
            Segment::Cubic(a, b, c, d) => {
                let axis = |p0: f64, p1: f64, p2: f64, p3: f64| {
                    let k = 1. - t;
                    k * k * k * p0 + 3. * k * k * t * p1 + 3. * (1. - t) * t * t * p2 + t * t * t * p3
                };
                v2(axis(a.x, b.x, c.x, d.x), axis(a.y, b.y, c.y, d.y))
            }
            Segment::Spline(points) => {
                let n = points.len();
                let p = (n - 1) as f64 * t;
                let i = p.floor() as usize;
                let weight = p - p.floor();
                let p0 = points[if i == 0 { i } else { i - 1 }];
                let p1 = points[i];
                let p2 = points[if i + 2 > n { n - 1 } else { i + 1 }];
                let p3 = points[if i + 3 > n { n - 1 } else { i + 2 }];
                let axis = |p0: f64, p1: f64, p2: f64, p3: f64| {
                    let (v0, v1) = ((p2 - p0) * 0.5, (p3 - p1) * 0.5);
                    let (t2, t3) = (weight * weight, weight * (weight * weight));
                    (2. * p1 - 2. * p2 + v0 + v1) * t3 + (-3. * p1 + 3. * p2 - 2. * v0 - v1) * t2 + v0 * weight + p1
                };
                v2(axis(p0.x, p1.x, p2.x, p3.x), axis(p0.y, p1.y, p2.y, p3.y))
            }
        }
    }
    fn get_point_at(&self, u: f64) -> Vector2 {
        // Straight lines have no need of the length table.
        match self.segment {
            Segment::Line(..) => self.get_point(u),
            _ => self.get_point(self.get_u_to_t_mapping(u)),
        }
    }
    fn get_tangent(&self, t: f64) -> Vector2 {
        match &self.segment {
            Segment::Line(a, b) => b.minus(*a).unit(),
            _ => {
                let (a, b) = (self.get_point(if t - 0.0001 < 0. { 0. } else { t - 0.0001 }), {
                    let t2 = t + 0.0001;
                    self.get_point(if t2 > 1. { 1. } else { t2 })
                });
                b.minus(a).unit()
            }
        }
    }
    fn get_tangent_at(&self, u: f64) -> Vector2 {
        match &self.segment {
            Segment::Line(..) => self.get_tangent(u),
            _ => self.get_tangent(self.get_u_to_t_mapping(u)),
        }
    }
}

/// `T.Path` and, with `holes`, `T.Shape`.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub curves: Vec<PathCurve>,
    pub current_point: Vector2,
    pub auto_close: bool,
    pub holes: Vec<Shape>,
}
pub type Path = Shape;
impl Shape {
    pub fn new() -> Self {
        Self::default()
    }
    /// `new T.Shape(points)`.
    pub fn from_points(points: &[Vector2]) -> Self {
        let mut out = Self::new();
        out.set_from_points(points);
        out
    }
    pub fn set_from_points(&mut self, points: &[Vector2]) -> &mut Self {
        self.move_to(points[0].x, points[0].y);
        for p in &points[1..] {
            self.line_to(p.x, p.y);
        }
        self
    }
    pub fn add(&mut self, curve: PathCurve) {
        self.curves.push(curve);
    }
    fn push(&mut self, segment: Segment, end: Vector2) -> &mut Self {
        self.curves.push(segment.into());
        self.current_point = end;
        self
    }
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self {
        self.current_point = v2(x, y);
        self
    }
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self {
        self.push(Segment::Line(self.current_point, v2(x, y)), v2(x, y))
    }
    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> &mut Self {
        self.push(Segment::Quadratic(self.current_point, v2(cx, cy), v2(x, y)), v2(x, y))
    }
    pub fn bezier_curve_to(&mut self, ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64) -> &mut Self {
        self.push(Segment::Cubic(self.current_point, v2(ax, ay), v2(bx, by), v2(x, y)), v2(x, y))
    }
    pub fn spline_thru(&mut self, points: &[Vector2]) -> &mut Self {
        let mut list = vec![self.current_point];
        list.extend(points);
        self.push(Segment::Spline(list), *points.last().unwrap())
    }
    pub fn arc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64, clockwise: bool) -> &mut Self {
        let p = self.current_point;
        self.absarc(x + p.x, y + p.y, radius, start, end, clockwise)
    }
    pub fn absarc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64, clockwise: bool) -> &mut Self {
        self.absellipse(x, y, radius, radius, start, end, clockwise, 0.)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, start: f64, end: f64, clockwise: bool, rotation: f64) -> &mut Self {
        let p = self.current_point;
        self.absellipse(x + p.x, y + p.y, rx, ry, start, end, clockwise, rotation)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn absellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, start: f64, end: f64, clockwise: bool, rotation: f64) -> &mut Self {
        let curve = PathCurve::ellipse(x, y, rx, ry, start, end, clockwise, rotation);
        if !self.curves.is_empty() {
            let first = curve.get_point(0.);
            if !first.equals(self.current_point) {
                self.line_to(first.x, first.y);
            }
        }
        self.current_point = curve.get_point(1.);
        self.curves.push(curve);
        self
    }
    pub fn close_path(&mut self) -> &mut Self {
        let start = self.curves[0].get_point(0.);
        let end = self.curves.last().unwrap().get_point(1.);
        if !start.equals(end) {
            self.curves.push(Segment::Line(end, start).into());
        }
        self
    }
    pub fn get_points(&self, divisions: usize) -> Vec<Vector2> {
        let mut points: Vec<Vector2> = vec![];
        for curve in &self.curves {
            let resolution = match &curve.segment {
                Segment::Ellipse { .. } => divisions * 2,
                Segment::Line(..) => 1,
                Segment::Spline(p) => divisions * p.len(),
                _ => divisions,
            };
            for p in curve.get_points(resolution) {
                if points.last().is_none_or(|last| !last.equals(p)) {
                    points.push(p);
                }
            }
        }
        if self.auto_close && points.len() > 1 && !points[points.len() - 1].equals(points[0]) {
            points.push(points[0]);
        }
        points
    }
    fn curve_lengths(&self) -> Vec<f64> {
        let mut sum = 0.;
        self.curves
            .iter()
            .map(|c| {
                sum += c.get_length();
                sum
            })
            .collect()
    }
    pub fn get_length(&self) -> f64 {
        *self.curve_lengths().last().unwrap()
    }
    pub fn get_point(&self, t: f64) -> Vector2 {
        let lengths = self.curve_lengths();
        let d = t * lengths[lengths.len() - 1];
        for (sum, curve) in lengths.iter().zip(&self.curves) {
            if *sum >= d {
                let length = curve.get_length();
                return curve.get_point_at(if length == 0. { 0. } else { 1. - (sum - d) / length });
            }
        }
        panic!("point beyond the end of the path")
    }
    pub fn get_spaced_points(&self, divisions: usize) -> Vec<Vector2> {
        let mut points: Vec<Vector2> = (0..=divisions).map(|i| self.get_point(i as f64 / divisions as f64)).collect();
        if self.auto_close {
            points.push(points[0]);
        }
        points
    }
    /// The outline and its holes.
    pub fn extract_points(&self, divisions: usize) -> (Vec<Vector2>, Vec<Vec<Vector2>>) {
        (self.get_points(divisions), self.holes.iter().map(|h| h.get_points(divisions)).collect())
    }
}
