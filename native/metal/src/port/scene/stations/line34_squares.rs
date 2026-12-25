//! Paved squares in front of the exits of Lines 3 and 4, and the pond of the
//! park at Dongguk University. The road map leaves them out, so grass grew
//! there. Photographs: the brick squares of Ilsan (42342, 42347, 42021, 42026),
//! Choji (44676), Pyeongchon (34403), Marronnier Park (1748) and the pond
//! (22680). Outlines follow OpenStreetMap (ODbL, way numbers in the data).
//! Colours are read from the photographs. Where a square has no photograph the
//! common stone is an estimate.
use super::line34_town::{Site, axes};
use super::line78_town::{ground, ground_by, tile_of};
use super::lot::{Point, within};
use super::town_parts::{Pen, hash, length, round, sides, turn};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::subway_entrances::at_entrance;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Brick,
    Stone,
    Pale,
    /// Dark setts with scattered white ones.
    Dots,
    /// Sports grounds: bare sand, grass, grass inside a red running track, green
    /// or red hard courts.
    Sand,
    Turf,
    Stadium,
    Court,
    Clay,
    Pond,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Square {
    kind: Kind,
    /// Number of the outline on the map.
    #[allow(dead_code)]
    way: u64,
    area: Vec<Point>,
}
impl Square {
    /// Lowest and highest corner.
    fn span(&self) -> [Point; 2] {
        let ends = |k: usize| {
            let all = || self.area.iter().map(move |p| p[k]);
            (js::min_of(all()), js::max_of(all()))
        };
        let ((x0, x1), (z0, z1)) = (ends(0), ends(1));
        [[x0, z0], [x1, z1]]
    }
}
static SQUARES: LazyLock<Vec<Square>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/line34-squares.json")).unwrap());
type Tiles = HashMap<(i32, i32), Vec<&'static Square>>;
/// By the tile of the middle, which draws it.
static MIDDLES: LazyLock<Tiles> = LazyLock::new(|| {
    let mut all = Tiles::new();
    for s in SQUARES.iter() {
        let [a, z] = s.span();
        all.entry(tile_of((a[0] + z[0]) / 2., (a[1] + z[1]) / 2.)).or_default().push(s);
    }
    all
});
/// By every tile that it touches.
static TOUCHED: LazyLock<Tiles> = LazyLock::new(|| {
    let mut all = Tiles::new();
    for s in SQUARES.iter() {
        let [a, z] = s.span();
        let (p, q) = (tile_of(a[0] - 3., a[1] - 3.), tile_of(z[0] + 3., z[1] + 3.));
        for i in p.0..=q.0 {
            for j in p.1..=q.1 {
                all.entry((i, j)).or_default().push(s);
            }
        }
    }
    all
});

/// Whether a plant of this width is out of place here. Trees may stand along
/// the edge of a square, as in the photographs, but not in its middle.
pub fn square_ground(x: f64, z: f64, width: f64) -> bool {
    let Some(near) = TOUCHED.get(&tile_of(x, z)) else { return false };
    near.iter().any(|s| {
        within(&s.area, x, z) && {
            let edge = sides(&s.area).map(|(_, a, b)| {
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let t = js::max(0., js::min(1., ((x - a[0]) * dx + (z - a[1]) * dz) / js::max(1e-6, dx * dx + dz * dz)));
                js::hypot(&[x - a[0] - dx * t, z - a[1] - dz * t])
            });
            s.kind == Kind::Pond || width < 2.5 || edge.fold(f64::INFINITY, js::min) > 7.
        }
    })
}
pub(super) fn has_square(tile: (i32, i32)) -> bool {
    MIDDLES.contains_key(&tile)
}
/// Middle and radius of the round basin at Hansung University (way 632698288).
const BASIN: (f64, f64, f64) = (2528.5, -2464.5, 6.4);

pub(super) fn squares(b: &Batch, land: &dyn Land, tile: (i32, i32), mode: LightMode) {
    for s in MIDDLES.get(&tile).into_iter().flatten() {
        match s.kind {
            Kind::Brick => ground(b, land, &s.area, [0xbab3a9, 0xb57f66]),
            Kind::Stone => ground(b, land, &s.area, [0xc6c3bc, 0xaaa8a2]),
            Kind::Pale => ground(b, land, &s.area, [0xd3cec1, 0xc3beb2]),
            Kind::Dots => {
                ground(b, land, &s.area, [0x87888a, 0x828386]);
                dots(b, land, &s.area);
            }
            Kind::Sand => {
                field(b, land, &s.area, 0xc4b08f, 0.);
                goals(b, land, &s.area, mode);
            }
            Kind::Turf => {
                field(b, land, &s.area, 0x5a8050, 0.);
                goals(b, land, &s.area, mode);
            }
            Kind::Stadium => {
                field(b, land, &s.area, 0xa85a48, 0.);
                field(b, land, &shrunk(&s.area, 10.), 0x55824b, 0.03);
            }
            Kind::Court => {
                field(b, land, &s.area, 0x4c7a63, 0.);
                lines(b, land, &s.area);
            }
            Kind::Clay => {
                field(b, land, &s.area, 0xb0704e, 0.);
                lines(b, land, &s.area);
            }
            Kind::Pond => pond(b, land, &s.area, mode),
        }
    }
    let (x, z, r) = BASIN;
    if tile == tile_of(x, z) {
        let d = Pen { b, y: pavement(land, x, z) + 0.1, mode };
        d.prism(&turn(round(x, z, r, 24)), -0.5, 0.42, 0x8d8c88, 0x9a9994);
        d.prism(&turn(round(x, z, r - 0.55, 24)), 0.3, 0.435, 0x46585c, 0x46585c);
    }
}
/// White setts strewn over the approach to the zoo (25814).
fn dots(b: &Batch, land: &dyn Land, area: &[Point]) {
    let low = [0, 1].map(|k| js::min_of(area.iter().map(|p| p[k])));
    let high = [0, 1].map(|k| js::max_of(area.iter().map(|p| p[k])));
    // Along the longest side.
    let (_, a, z) = sides(area).max_by(|p, q| length(p.1, p.2).total_cmp(&length(q.1, q.2))).unwrap();
    let l = length(a, z);
    let (c, s) = ((z[0] - a[0]) / l, (z[1] - a[1]) / l);
    const PITCH: f64 = 2.1;
    for i in js::range(js::floor(low[0] / PITCH), js::ceil(high[0] / PITCH)) {
        for j in js::range(js::floor(low[1] / PITCH), js::ceil(high[1] / PITCH)) {
            let (x, y) = ((i + hash([i, j, 1.])) * PITCH, (j + hash([i, j, 2.])) * PITCH);
            let corners = [[-0.3, -0.16], [0.3, -0.16], [0.3, 0.16], [-0.3, 0.16]].map(|[u, v]: Point| [x + c * u - s * v, y + s * u + c * v]);
            if corners.iter().any(|p| !within(area, p[0], p[1]) || land.paving(p[0], p[1]).is_finite() || at_entrance(p[0], p[1], 0.1)) {
                continue;
            }
            let [p, q, r, e] = corners.map(|p| Vector3::new(p[0], pavement(land, p[0], p[1]) + 0.112, p[1]));
            b.quad(Mat::CEMENT, e, r, q, p, 0xd6d6d2, 1.);
        }
    }
}
/// The outline drawn in towards its middle by about this much.
fn shrunk(area: &[Point], by: f64) -> Vec<Point> {
    let n = area.len() as f64;
    let mid = [0, 1].map(|k| area.iter().map(|p| p[k]).sum::<f64>() / n);
    let near = |p: &Point| {
        let k = 1. - js::min(0.6, by / js::max(1., length(mid, *p)));
        [mid[0] + (p[0] - mid[0]) * k, mid[1] + (p[1] - mid[1]) * k]
    };
    area.iter().map(near).collect()
}
/// Plain ground of a sports field. The colours of the field at Seoul National
/// University of Education are read from 19524 and of sand from 22516. The map
/// rarely names the surface of the others, so theirs is an estimate.
fn field(b: &Batch, land: &dyn Land, area: &[Point], color: u32, lift: f64) {
    ground_by(land, area, &mut |corners, _| {
        let [p, q, r] = corners.map(|p| Vector3::new(p.x, p.y + lift, p.z));
        let up = (q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z) > 0.;
        let (q, r) = if up { (q, r) } else { (r, q) };
        b.quad(Mat::BASE, p, q, r, r, color, 6.);
    });
}
/// White lines inside the edge of a court with four corners and across it.
fn lines(b: &Batch, land: &dyn Land, area: &[Point]) {
    if area.len() != 4 {
        return;
    }
    let c = shrunk(area, 2.2);
    let half = |a: Point, z: Point| [(a[0] + z[0]) / 2., (a[1] + z[1]) / 2.];
    let long = length(c[0], c[1]) > length(c[1], c[2]);
    let across = if long { [half(c[0], c[1]), half(c[2], c[3])] } else { [half(c[1], c[2]), half(c[3], c[0])] };
    for [a, z] in [[c[0], c[1]], [c[1], c[2]], [c[2], c[3]], [c[3], c[0]], across] {
        let l = js::max(0.1, length(a, z));
        let n = js::ceil(l / 3.);
        let (c, s) = ((z[0] - a[0]) / l * 0.04, (z[1] - a[1]) / l * 0.04);
        let at = |k: f64, o: f64| {
            let (x, y) = (a[0] + (z[0] - a[0]) * k / n - s * o, a[1] + (z[1] - a[1]) * k / n + c * o);
            Vector3::new(x, pavement(land, x, y) + 0.125, y)
        };
        for k in js::range(0., n) {
            b.quad(Mat::PAINT, at(k, 1.), at(k + 1., 1.), at(k + 1., -1.), at(k, -1.), 0xe4e6e2, 1.);
        }
    }
}
/// Goals at the two short ends of a field with four corners.
fn goals(b: &Batch, land: &dyn Land, area: &[Point], mode: LightMode) {
    let &[p, q, r, e] = area else { return };
    let ends = if length(p, q) < length(q, r) { [[p, q], [r, e]] } else { [[q, r], [e, p]] };
    let half = |[a, z]: [Point; 2]| [(a[0] + z[0]) / 2., (a[1] + z[1]) / 2.];
    let (from, to) = (half(ends[0]), half(ends[1]));
    let l = length(from, to);
    if l < 30. {
        return;
    }
    let (c, s) = ((to[0] - from[0]) / l, (to[1] - from[1]) / l);
    for (o, k) in [(from, 1.), (to, -1.)] {
        let mid = [o[0] + c * k * 5., o[1] + s * k * 5.];
        let d = Pen { b, y: pavement(land, mid[0], mid[1]) + 0.1, mode };
        let at = |v: f64, back: f64, y: f64| d.at([mid[0] - s * v - c * k * back, mid[1] + c * v - s * k * back], y);
        for v in [-2.5, 2.5] {
            b.rod(Mat::PAINT, at(v, 0., -0.3), at(v, 0., 2.1), 0.05, 0xe9ebe9, 0.);
            b.rod(Mat::PAINT, at(v, 0., 2.1), at(v, 1.4, 0.), 0.03, 0xd3d6d5, 0.);
        }
        b.rod(Mat::PAINT, at(-2.5, 0., 2.1), at(2.5, 0., 2.1), 0.05, 0xe9ebe9, 0.);
        b.rod(Mat::PAINT, at(-2.5, 1.4, 0.03), at(2.5, 1.4, 0.03), 0.03, 0xd3d6d5, 0.);
    }
}
/// Still green water between rough stones.
fn pond(b: &Batch, land: &dyn Land, area: &[Point], mode: LightMode) {
    ground_by(land, area, &mut |[p, q, r], _| {
        let up = (q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z) > 0.;
        let (q, r) = if up { (q, r) } else { (r, q) };
        b.quad(Mat::PAINT, p, q, r, r, 0x4b5a48, 1.);
    });
    for (i, a, z) in sides(area) {
        let n = js::max(1., js::round(length(a, z) / 1.7));
        for k in js::range(0., n) {
            let t = (k + 0.5) / n;
            let (x, c) = (a[0] + (z[0] - a[0]) * t, a[1] + (z[1] - a[1]) * t);
            let v = hash([i, k, 7.]);
            let d = Pen { b, y: pavement(land, x, c), mode };
            let s = Site { d: &d, at: axes(x, c, v * 3.1) };
            s.block([0., 0., 0.9 + v * 0.7, 0.6 + v * 0.4], -0.3, 0.25 + v * 0.35, if v > 0.5 { 0x8b8880 } else { 0x77766f });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_keep_shrubs_out_of_the_middle() {
        assert!(SQUARES.len() > 30);
        for s in SQUARES.iter() {
            let [a, z] = s.span();
            assert!(z[0] - a[0] < 300. && z[1] - a[1] < 300., "{}", s.way);
            assert!(!square_ground(a[0] - 1., a[1] - 1., 1.) || SQUARES.iter().any(|o| within(&o.area, a[0] - 1., a[1] - 1.)));
        }
        // The square at Pyeongchon.
        assert!(square_ground(-1261., 19060., 1.) && square_ground(-1261., 19060., 5.));
    }
}
