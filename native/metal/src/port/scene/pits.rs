//! Holes in the ground for the stairs down from the platforms and for the
//! ticket halls at their feet. The elevations are too coarse to show them, so
//! the triangles of the land are cut along their edges.
use super::daebang_platforms::daebang_aprons;
use super::gyeongin_station::gyeongin_aprons;
use super::gyeongwon_station::gyeongwon_access;
use super::lane_station::on_map;
use super::open_station::{stair_wells, well_centre};
use super::other_lines::partners;
use super::platform_access::{STAIR_HALF, UNDERPASS_DROP, stairs_way};
use super::split_side::split_aprons;
use super::stations::bridge_hall::under_hall;
use super::stations::sangbong::sangbong;
use super::turnout::platform_access;
use super::way::{gap_at, siding_at};
use super::wide_yards::four_aprons;
use crate::course::{Course, Platform};
use crate::geom::{ExtraData, Geometry, Vertex};
use crate::js;
use std::sync::Arc;

/// Clear height of a hall, with its ceiling.
const ROOM: f64 = 3.05;

/// A convex quadrilateral on the map, and the heights between which land
/// would stand in the way.
pub struct Pit {
    corners: [[f64; 2]; 4],
    low: f64,
    high: f64,
    lid: Option<Lid>,
    /// The corners start at the far end.
    turned: bool,
}
/// Land lies on the roof of a hall, which may stand out of the slope around
/// it. Walls of earth close its outer sides.
#[derive(Clone, Copy)]
struct Lid {
    /// The pieces at the stairs and at the doors to the street.
    first: bool,
    last: bool,
    /// Without windows.
    sides: bool,
}
/// Above the ceiling, below the bed of the tracks.
const COVER: f64 = 0.05;
/// Height of the way out below the roof.
const DOORWAY: f64 = 2.6;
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
        let turned = side(corners[0], corners[1], corners[2]) < 0.;
        if turned {
            corners.reverse();
        }
        let low = c.frame(mid).y + low;
        Self { corners, low, high: low + room, lid: None, turned }
    }
    /// A hole of any depth.
    pub fn over(mut corners: [[f64; 2]; 4]) -> Self {
        if side(corners[0], corners[1], corners[2]) < 0. {
            corners.reverse();
        }
        Self { corners, low: f64::NEG_INFINITY, high: f64::INFINITY, lid: None, turned: false }
    }
    fn edges(&self) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        (0..4).map(|i| (self.corners[i], self.corners[(i + 1) % 4]))
    }
    pub fn corners(&self) -> [[f64; 2]; 4] {
        self.corners
    }
    /// Height of the land over a hall. Nothing covers stairs.
    pub fn roof(&self) -> Option<f64> {
        self.lid.map(|_| self.high)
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
pub fn platforms(c: &Course, st: &Platform) -> Vec<[f64; 2]> {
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
        // An island up to the third road, and the platform back beyond its own (Kwangwoon Univ.).
        Some("beside") if st.side > 0. => vec![[e, extra - e], [gap + e, gap + e + 5.8]],
        _ if st.side > 0. => vec![[e, gap - e]],
        _ => {
            let wall = js::min(0., extra) - e - width;
            vec![[wall, -e], [gap + e, gap - wall]]
        }
    }
}

/// 계단이 지나는 구멍의 앞뒤 끝과 좌우 끝. 승강장마다 하나씩이다.
fn well_spans(c: &Course, st: &Platform, spans: &[[f64; 2]]) -> Vec<[[f64; 2]; 2]> {
    // The foot of the stairs needs a little more.
    let back = if stairs_way(c, st) < 0. { 0.2 } else { 0. };
    let mut out = vec![];
    for well in stair_wells(c, st) {
        for &[left, right] in spans {
            let x = well.x.unwrap_or_else(|| well_centre(c, st, left, right));
            let half = js::max(well.half, STAIR_HALF);
            out.push([[well.d - well.run - back, well.d + well.run + 0.2 - back], [x - half, x + half]]);
        }
    }
    out
}
fn well_pits(c: &Course, st: &Platform, spans: &[[f64; 2]]) -> Vec<Pit> {
    let f = c.line.train.floor - 0.026;
    let pit = |[along, across]: [[f64; 2]; 2]| Pit::new(c, along, across, f - UNDERPASS_DROP - 0.2, f64::INFINITY);
    well_spans(c, st, spans).into_iter().map(pit).collect()
}
/// `d`에서 `x`만큼 옆에 선 것이 이 역의 내려가는 계단에 걸리는가. `room`은 그것의 반너비다. 땅을 파는 자리와 같은 표에서 본다.
pub fn in_stairs(c: &Course, st: &Platform, d: f64, x: f64, room: f64) -> bool {
    let within = |at: f64, [from, to]: [f64; 2]| at > from - room && at < to + room;
    well_spans(c, st, &platforms(c, st)).into_iter().any(|[along, across]| within(d, along) && within(x, across))
}

/// The holes of all stations where the land is higher than the foot of the
/// stairs down.
pub fn pits(c: &Arc<Course>, ground: impl Fn(f64, f64) -> f64) -> Vec<Pit> {
    let mut out = vec![];
    for st in c.stations.iter().filter(|st| st.outside && !st.absent) {
        // The trains for Seodongtan leave from the third road of Kwangwoon Univ., but the
        // stairs are those of the model, which stands on Line 1.
        let stand = if &*st.stop.code == "119" { on_map(c, st) } else { None };
        let (c, st) = stand.as_ref().map_or((&**c, st), |stand| (&*stand.home.course, &stand.st));
        // 광운대는 1호선과 망우선의 모형을 어느 장면에서나 함께 짓는다(other_lines.rs의 `PARTNERS`). 옆 노선의 계단도
        // 땅 밑으로 내려가므로 그 자리도 판다. 옆 노선의 대합실 방은 그리지 않으므로 계단만이다.
        if &*st.stop.code == "119" {
            for (beside, at) in partners(c, &st.stop.name) {
                out.append(&mut well_pits(beside, at, &platforms(beside, at)));
            }
        }
        let f = c.line.train.floor - 0.026;
        if stair_wells(c, st).is_empty() {
            continue;
        }
        let spans = platforms(c, st);
        out.append(&mut well_pits(c, st, &spans));
        // As `open_station` plans it.
        let access = gyeongwon_access(c, st).unwrap_or_else(|| platform_access(c, st));
        if sangbong(&c.line.code, &st.stop.code) || access != st.d && c.line.code != "Kh" {
            continue;
        }
        let Some(hall) = under_hall(c, st, &spans, f, access, None) else { continue };
        // In short pieces, which follow a curve.
        let end = hall.z + 1.9;
        let mut parts = vec![];
        let n = js::ceil((end - hall.a) / 9.);
        for i in js::range_to(0., n) {
            let mut part = [i, i + 1.].map(|k| hall.track_d(hall.a - 0.4 + (end - hall.a + 0.4) * k / n));
            let (mut first, mut last) = (i == 0., i == n);
            // A hall on the other side of the stairs runs back along the course.
            if part[0] > part[1] {
                part.reverse();
                std::mem::swap(&mut first, &mut last);
            }
            let pit = Pit::new(c, part, [hall.left - 0.1, hall.right + 0.1], hall.y - 0.1, ROOM + 0.1);
            parts.push(Pit { lid: Some(Lid { first, last, sides: hall.windows.is_none() }), ..pit });
        }
        // One roof, or its end would be open.
        if parts.iter().any(|pit| pit.crossed(&ground)) {
            out.append(&mut parts);
        }
    }
    out.retain(|pit| pit.lid.is_some() || pit.crossed(&ground));
    out
}

/// How far from a portal the land may lie in the way of the trains: as far as an open cut
/// climbs out of the ground at the steepest grade.
const MOUTH: f64 = 320.;
/// Length of one hole.
const PIECE: f64 = 2.;
/// Half the width of a train with its overhang on a curve and some room.
const TRAIN_HALF: f64 = 2.05;
/// Between the rails and the ceiling. Land above it lies on the tunnel.
const TRAIN_ROOM: [f64; 2] = [-0.05, 4.7];
/// Holes on both roads where the land lies in the way of the trains at the mouths of the
/// tunnels. The vertices of the land are 32 m apart, so between one on the tunnel and one in
/// the cut in front of it the land slopes down through the mouth.
pub fn mouth_pits(c: &Course, portals: &[f64], ground: impl Fn(f64, f64) -> f64) -> Vec<Pit> {
    let mut pieces: Vec<i64> = portals.iter().flat_map(|p| (js::floor((p - MOUTH) / PIECE) as i64)..=(js::floor((p + MOUTH) / PIECE) as i64)).collect();
    pieces.sort_unstable();
    pieces.dedup();
    let mut out = vec![];
    for a in pieces.into_iter().map(|i| i as f64 * PIECE) {
        let mid = a + PIECE / 2.;
        for (x, up) in [(0., 0.), (gap_at(c, mid), c.beside(mid))] {
            let level = c.frame(mid).y + up;
            // A little longer than the piece, or strips of land stay between them.
            let blocked = (0..15).any(|i| {
                let (along, across) = ((i / 5) as f64 / 2., (i % 5) as f64 / 2. - 1.);
                let p = c.place(a + along * PIECE, (x + across * TRAIN_HALF) * c.layout_sign(mid), 0.);
                (TRAIN_ROOM[0]..TRAIN_ROOM[1]).contains(&(ground(p.x, p.z) - level))
            });
            if blocked {
                let sides = [x - TRAIN_HALF, x + TRAIN_HALF];
                out.push(Pit::new(c, [a - 0.02, a + PIECE + 0.02], sides, up + TRAIN_ROOM[0], TRAIN_ROOM[1] - TRAIN_ROOM[0]));
            }
        }
    }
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

/// Cut the holes out of a mesh whose middle lies at `(ox, oz)`. Over a hall the
/// land is laid on the roof instead.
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
            if let Some(lid) = pit.lid.filter(|_| inside.len() > 2) {
                kept.extend(walls(pit, lid, &inside, pits, &at));
                let top = (pit.high + COVER) as f32;
                inside.iter_mut().for_each(|v| v.0.position[1] = v.0.position[1].max(top));
                kept.push(inside);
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

/// The sides of the land on a roof, down to the land around it.
fn walls(pit: &Pit, lid: Lid, land: &[Corner], pits: &[Pit], at: &impl Fn(&Vertex) -> [f64; 2]) -> Vec<Vec<Corner>> {
    // A reversed outline starts at the far end (`Pit::new`).
    let first = usize::from(pit.turned) * 2;
    let top = (pit.high + COVER) as f32;
    let mut out = vec![];
    for (k, (p, q)) in pit.edges().enumerate() {
        let (stairs, doors) = (k == first, k == 2 - first);
        if !(if stairs { lid.first } else if doors { lid.last } else { lid.sides }) {
            continue;
        }
        let length = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        // Away from the hall, on the map.
        let out_x = (q[1] - p[1]) / length * -1.;
        let out_z = (q[0] - p[0]) / length;
        let away = if side(p, q, [p[0] + out_x, p[1] + out_z]) > 0. { [-out_x, -out_z] } else { [out_x, out_z] };
        let on = |v: &Corner| js::abs(side(p, q, at(&v.0))) / length < 2e-3;
        for (i, from) in land.iter().enumerate() {
            let to = &land[(i + 1) % land.len()];
            if !on(from) || !on(to) {
                continue;
            }
            let (u, v) = (at(&from.0), at(&to.0));
            let n = js::ceil(js::hypot(&[v[0] - u[0], v[1] - u[1]]) / 0.4);
            for j in js::range(0., n) {
                let middle = from.mix(to, (j + 0.5) / n);
                let [x, z] = at(&middle.0);
                // The stairs come in here.
                if stairs && pits.iter().any(|other| other.lid.is_none() && other.holds(x + away[0] * 0.5, z + away[1] * 0.5)) {
                    continue;
                }
                let ends = [j / n, (j + 1.) / n].map(|t| from.mix(to, t));
                let low = |y: f32| if doors { y.max((pit.low + DOORWAY) as f32) } else { y.min(pit.low as f32) };
                let high = ends.each_ref().map(|v| v.0.position[1].max(top));
                let low = ends.each_ref().map(|v| low(v.0.position[1]));
                if (0..2).all(|i| high[i] - low[i] < 0.02) {
                    continue;
                }
                let corner = |i: usize, y: f32| {
                    let mut v = ends[i].clone();
                    v.0.position[1] = y;
                    v.0.normal = [away[0] as f32, 0., away[1] as f32];
                    v
                };
                let wall = vec![corner(0, high[0]), corner(1, high[1]), corner(1, low[1].min(high[1])), corner(0, low[0].min(high[0]))];
                // Counterclockwise as seen from outside.
                let along = [v[0] - u[0], v[1] - u[1]];
                let faces_out = along[1] * away[0] - along[0] * away[1] > 0.;
                out.push(if faces_out { wall } else { wall.into_iter().rev().collect() });
            }
        }
    }
    out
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
        let pit = Pit { corners: [[1., 2.], [13., 11.], [10., 15.], [-2., 6.]], low: 0., high: 1., lid: None, turned: false };
        cut(&mut g, &[pit], [0., 0.]);
        assert!((whole.abs() - area(&g).abs() - 75.).abs() < 1e-2, "{whole} {}", area(&g));
        let ExtraData::F32(frames) = &g.extra[0].data else { panic!() };
        for (v, frame) in g.vertices.iter().zip(frames.as_chunks::<3>().0) {
            assert!((v.position[0] - frame[0]).abs() < 1e-4 && (v.position[2] - frame[1]).abs() < 1e-4);
        }
    }
    /// The land over a hall lies on its roof and has walls all round but where
    /// the stairs come in.
    #[test]
    fn a_hall_is_covered() {
        let mut g = PlaneGeometry(&[96., 96., 3., 3.]).rotate_x(-js::PI / 2.);
        let whole = area(&g);
        let lid = Some(Lid { first: true, last: true, sides: true });
        let stairs = Pit { corners: [[-9., 4.], [1., 4.], [1., 6.], [-9., 6.]], low: -5., high: f64::INFINITY, lid: None, turned: false };
        let hall = Pit { corners: [[0., 0.], [0., 10.], [20., 10.], [20., 0.]], low: -2., high: 1., lid, turned: true };
        let hall = Pit { corners: [hall.corners[3], hall.corners[2], hall.corners[1], hall.corners[0]], ..hall };
        cut(&mut g, &[stairs, hall], [0., 0.]);
        assert!((whole.abs() - area(&g).abs() - 20.).abs() < 1e-2);
        let top = |v: &Vertex| (f64::from(v.position[1]) - 1. - COVER).abs() < 1e-4;
        assert!(g.vertices.iter().any(top));
        // The upright area on each side, by the way it faces.
        let mut walls = [0.; 4];
        for t in g.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| g.vertices[i as usize].p());
            let (mut u, mut v) = (b, c);
            let n = *u.sub(a).cross(*v.sub(a));
            if n.y.abs() < 1e-3 {
                walls[if n.x > 0.1 { 0 } else if n.x < -0.1 { 1 } else if n.z > 0. { 2 } else { 3 }] += n.length() / 2.;
            }
        }
        // Down to the floor at the sides, over the doors at the far end, and
        // down to the land beside the stairs.
        let (side, doors) = (20. * (3. + COVER), 10. * (1. + COVER - 0.6));
        let beside = |w: f64| (w - 8. * (3. + COVER)).abs() < 1.5;
        assert!((walls[0] - doors).abs() < 0.1 && beside(walls[1]), "{walls:?}");
        assert!((walls[2] - side).abs() < 0.1 && (walls[3] - side).abs() < 0.1, "{walls:?}");
    }
}
