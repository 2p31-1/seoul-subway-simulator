//! Holes in the ground for the stairs down from the platforms and for the
//! ticket halls at their feet. The elevations are too coarse to show them, so
//! the triangles of the land are cut along their edges.
use super::daebang_platforms::daebang_aprons;
use super::gyeongin_station::gyeongin_aprons;
use super::gyeongwon_station::gyeongwon_access;
use super::open_station::{stair_wells, well_centre};
use super::platform_access::{STAIR_HALF, UNDERPASS_DROP};
use super::split_side::split_aprons;
use super::stations::bridge_hall::under_hall;
use super::stations::sangbong::sangbong;
use super::turnout::platform_access;
use super::way::{gap_at, siding_at};
use super::wide_yards::four_aprons;
use crate::course::{Course, Platform};
use crate::geom::{ExtraData, Geometry, Vertex};
use crate::js;

/// Clear height of a hall, with its ceiling.
const ROOM: f64 = 3.05;

/// A convex quadrilateral on the map, and the heights between which land
/// would stand in the way.
pub struct Pit {
    corners: [[f64; 2]; 4],
    low: f64,
    high: f64,
}
/// Twice the area of the triangle, positive on the inner side of an edge.
fn side([a, b]: [f64; 2], [u, v]: [f64; 2], [x, z]: [f64; 2]) -> f64 {
    (u - a) * (z - b) - (v - b) * (x - a)
}
impl Pit {
    fn new(c: &Course, [a, z]: [f64; 2], [left, right]: [f64; 2], low: f64, room: f64) -> Self {
        let mid = (a + z) / 2.;
        let sign = c.layout_sign(mid);
        let at = |d: f64, x: f64| {
            let p = c.place(d, x * sign, 0.);
            [p.x, p.z]
        };
        let mut corners = [at(a, left), at(a, right), at(z, right), at(z, left)];
        if side(corners[0], corners[1], corners[2]) < 0. {
            corners.reverse();
        }
        let low = c.frame(mid).y + low;
        Self { corners, low, high: low + room }
    }
    fn edges(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        (0..4).map(|i| (self.corners[i], self.corners[(i + 1) % 4]))
    }
    pub fn holds(&self, x: f64, z: f64) -> bool {
        self.edges().all(|(p, q)| side(p, q, [x, z]) > 0.)
    }
    /// Whether the land would cross the stairs or the hall.
    fn crossed(&self, ground: impl Fn(f64, f64) -> f64) -> bool {
        let middle = [0, 1].map(|k| self.corners.iter().map(|p| p[k]).sum::<f64>() / 4.);
        self.corners.iter().chain([&middle]).any(|p| {
            let y = ground(p[0], p[1]);
            y > self.low && y < self.high
        })
    }
}

/// Left and right edge of every platform of a surface station, as `station.rs`
/// lays them.
fn platforms(c: &Course, st: &Platform) -> Vec<[f64; 2]> {
    let (gap, extra, e) = (gap_at(c, st.d), siding_at(c, st.d), st.edge);
    if c.line.code == "K1" && st.layout.as_deref() == Some("twin") {
        return gyeongin_aprons(st, gap, extra).iter().map(|p| [p.left, p.right]).collect();
    }
    if let Some(own) = daebang_aprons(c, st).or_else(|| split_aprons(c, st)).or_else(|| four_aprons(c, st)) {
        return own.iter().map(|p| [p.left, p.right]).collect();
    }
    let width = js::max(4.1, js::min(js::or(st.width.unwrap_or(0.), 5.3), 7.7));
    match st.siding.as_deref() {
        Some("outer" | "middle") => vec![[e, extra - e], [gap - extra + e, gap - e]],
        Some("inner") => vec![[extra + e, -e], [gap + e, gap - extra - e]],
        _ if st.side > 0. => vec![[e, gap - e]],
        _ => {
            let wall = js::min(0., extra) - e - width;
            vec![[wall, -e], [gap + e, gap - wall]]
        }
    }
}

/// The holes of all stations where the land is higher than the foot of the
/// stairs down.
pub fn pits(c: &Course, ground: impl Fn(f64, f64) -> f64) -> Vec<Pit> {
    let f = c.line.train.floor - 0.026;
    let mut out = vec![];
    for st in c.stations.iter().filter(|st| st.outside && !st.absent) {
        let wells = stair_wells(c, st);
        if wells.is_empty() {
            continue;
        }
        let spans = platforms(c, st);
        for well in &wells {
            for &[left, right] in &spans {
                let x = well.x.unwrap_or_else(|| well_centre(c, st, left, right));
                let half = js::max(well.half, STAIR_HALF);
                out.push(Pit::new(c, [well.d - well.run, well.d + well.run + 0.2], [x - half, x + half], f - UNDERPASS_DROP - 0.2, f64::INFINITY));
            }
        }
        // As `open_station` plans it.
        let access = gyeongwon_access(c, st).unwrap_or_else(|| platform_access(c, st));
        if sangbong(&c.line.code, &st.stop.code) || access != st.d && c.line.code != "Kh" {
            continue;
        }
        let Some(hall) = under_hall(c, st, &spans, f, access, None) else { continue };
        // In short pieces, which follow a curve.
        let end = hall.z + 1.9;
        let n = js::ceil((end - hall.a) / 9.);
        for i in js::range_to(0., n) {
            let part = [i, i + 1.].map(|k| hall.a - 0.4 + (end - hall.a + 0.4) * k / n);
            out.push(Pit::new(c, part, [hall.left - 0.1, hall.right + 0.1], hall.y - 0.1, ROOM + 0.1));
        }
    }
    out.retain(|pit| pit.crossed(&ground));
    out
}

/// A corner of a triangle with everything that is interpolated over it.
#[derive(Clone)]
struct Corner(Vertex, Vec<f32>);
impl Corner {
    fn mix(&self, to: &Self, t: f64) -> Self {
        fn all<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
        }
        let (a, b, t) = (&self.0, &to.0, t as f32);
        let vertex = Vertex {
            position: all(a.position, b.position, t),
            normal: all(a.normal, b.normal, t),
            uv: all(a.uv, b.uv, t),
            color: all(a.color, b.color, t),
        };
        Self(vertex, self.1.iter().zip(&to.1).map(|(p, q)| p + (q - p) * t).collect())
    }
}

/// Cut the holes out of a mesh whose middle lies at `(ox, oz)`.
pub fn cut(geometry: &mut Geometry, pits: &[Pit], [ox, oz]: [f64; 2]) {
    let at = |v: &Vertex| [ox + f64::from(v.position[0]), oz + f64::from(v.position[2])];
    for pit in pits {
        let source = std::mem::take(&mut geometry.indices);
        for t in source.as_chunks::<3>().0 {
            let places = t.map(|i| at(&geometry.vertices[i as usize]));
            let apart = pit.edges().any(|(p, q)| places.iter().all(|&r| side(p, q, r) <= 0.))
                || (0..2).any(|k| {
                    let (low, high) = (|a: f64, b: f64| a.min(b), |a: f64, b: f64| a.max(b));
                    let reach = |all: &[[f64; 2]]| {
                        all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (low(a, p[k]), high(b, p[k])))
                    };
                    let (p, q) = (reach(&places), reach(&pit.corners));
                    p.1 <= q.0 || p.0 >= q.1
                });
            if apart {
                geometry.indices.extend(t);
                continue;
            }
            let corner = |i: u32| {
                let extra = geometry.extra.iter().flat_map(|e| match &e.data {
                    ExtraData::F32(v) => &v[i as usize * e.size..][..e.size],
                    _ => panic!("{} is not made of floats", e.name),
                });
                Corner(geometry.vertices[i as usize], extra.copied().collect())
            };
            let mut inside = t.map(corner).to_vec();
            let mut kept = vec![];
            for (p, q) in pit.edges() {
                let (mut within, mut beyond) = (vec![], vec![]);
                for (i, from) in inside.iter().enumerate() {
                    let to = &inside[(i + 1) % inside.len()];
                    let (u, v) = (side(p, q, at(&from.0)), side(p, q, at(&to.0)));
                    if u >= 0. { within.push(from.clone()) }
                    if u <= 0. { beyond.push(from.clone()) }
                    if u * v < 0. {
                        let edge = from.mix(to, u / (u - v));
                        within.push(edge.clone());
                        beyond.push(edge);
                    }
                }
                if beyond.len() > 2 {
                    kept.push(beyond);
                }
                inside = within;
                if inside.len() < 3 {
                    break;
                }
            }
            for ring in kept {
                let first = geometry.vertices.len() as u32;
                for Corner(vertex, extra) in &ring {
                    geometry.vertices.push(*vertex);
                    let mut from = 0;
                    for e in &mut geometry.extra {
                        if let ExtraData::F32(v) = &mut e.data {
                            v.extend(&extra[from..from + e.size]);
                        }
                        from += e.size;
                    }
                }
                for i in 1..ring.len() as u32 - 1 {
                    geometry.indices.extend([first, first + i, first + i + 1]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Extra, PlaneGeometry};

    /// The area on the map, each triangle with the sign of its winding.
    fn area(g: &Geometry) -> f64 {
        let at = |i: u32| {
            let p = g.vertices[i as usize].position;
            [f64::from(p[0]), f64::from(p[2])]
        };
        g.indices.as_chunks::<3>().0.iter().map(|t| side(at(t[0]), at(t[1]), at(t[2])) / 2.).sum()
    }
    #[test]
    fn a_hole_has_the_area_of_the_pit() {
        let mut g = PlaneGeometry(&[96., 96., 3., 3.]).rotate_x(-js::PI / 2.);
        let frames = g.vertices.iter().flat_map(|v| [v.position[0], v.position[2], 1.]).collect();
        g.extra.push(Extra::f32("tunnelFrame", 3, frames));
        let whole = area(&g);
        let pit = Pit { corners: [[1., 2.], [13., 11.], [10., 15.], [-2., 6.]], low: 0., high: 1. };
        cut(&mut g, &[pit], [0., 0.]);
        assert!((whole.abs() - area(&g).abs() - 75.).abs() < 1e-2, "{whole} {}", area(&g));
        let ExtraData::F32(frames) = &g.extra[0].data else { panic!() };
        for (v, frame) in g.vertices.iter().zip(frames.as_chunks::<3>().0) {
            assert!((v.position[0] - frame[0]).abs() < 1e-4 && (v.position[2] - frame[1]).abs() < 1e-4);
        }
    }
}
