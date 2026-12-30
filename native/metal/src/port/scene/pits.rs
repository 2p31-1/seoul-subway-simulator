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
        // 끝 번호의 조각은 없다. 하나를 더 놓으면 흙이 대합실 너머로 나가 옆의 길을 막는다(굴봉산).
        for i in js::range(0., n) {
            let mut part = [i, i + 1.].map(|k| hall.track_d(hall.a - 0.4 + (end - hall.a + 0.4) * k / n));
            let (mut first, mut last) = (i == 0., i + 1. == n);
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
/// Only an unchanged corner can still refer to the vertex of the source
/// triangle. Never infer sharing from a position: UVs, colour, normals and
/// tunnel masks may differ on opposite sides of the same edge.
#[derive(Clone)]
struct Corner(Vertex, Vec<f32>, Option<u32>);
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
        Self(vertex, self.1.iter().zip(&to.1).map(|(p, q)| p + (q - p) * t).collect(), None)
    }
}

/// Streams cut a subset while holding indices for the rest of the tile.
/// Never renumber vertices there, even if the subset disappears entirely.
pub fn cut(geometry: &mut Geometry, pits: &[Pit], origin: [f64; 2]) {
    clip(geometry, pits, origin, None, |_, _, _| {});
}

const PACK_INTERVAL: usize = 131_072;

// Vec storage at a complete cut, including the input index buffer and the
// exact bit/prefix array lengths for the next pack. Not process RSS or
// temporary overlap during reallocation.
#[cfg(any(test, feature = "oracle"))]
fn working_bytes(g: &Geometry, scratch_bytes: usize, packing: bool) -> usize {
    let extra: usize = g
        .extra
        .iter()
        .map(|e| match &e.data {
            ExtraData::F32(v) => v.capacity() * 4,
            _ => unreachable!(),
        })
        .sum();
    let bits = if packing { g.vertices.len().div_ceil(64) * 12 } else { 0 };
    g.vertices.capacity() * size_of::<Vertex>() + g.indices.capacity() * 4 + scratch_bytes + extra + bits
}

/// A replacement can be empty. Once a group has been cut, its old indices
/// are dead and may even be out of range after a previous collection.
/// Mark and remap exactly the same slices without joining them for each pack.
fn active_indices(source: &mut [u32], parts: &mut [Option<Vec<u32>>], mut visit: impl FnMut(&mut [u32])) {
    if parts.is_empty() {
        visit(source);
        return;
    }
    assert_eq!(source.len().div_ceil(GROUP), parts.len());
    for (whole, part) in source.chunks_mut(GROUP).zip(parts) {
        visit(part.as_deref_mut().unwrap_or(whole));
    }
}

/// Pack in source order. Each 64 vertices need one word and one prefix
/// count, not another vertex array or one full index per vertex.
fn pack(g: &mut Geometry, source: &mut [u32], parts: &mut [Option<Vec<u32>>]) {
    let n = g.vertices.len();
    debug_assert!(g.morphs.is_empty() && g.later.is_none());
    let mut live = vec![0u64; n.div_ceil(64)];
    active_indices(source, parts, |indices| {
        for &i in indices.iter() {
            live[i as usize / 64] |= 1u64 << (i % 64);
        }
    });
    let mut prefix = Vec::with_capacity(live.len());
    let mut count = 0u32;
    for &bits in &live {
        prefix.push(count);
        count += bits.count_ones();
    }
    if count as usize == n {
        return;
    }
    active_indices(source, parts, |indices| {
        for i in indices {
            let word = *i as usize / 64;
            let below = (1u64 << (*i % 64)) - 1;
            *i = prefix[word] + (live[word] & below).count_ones();
        }
    });
    for (word, &bits) in live.iter().enumerate() {
        let mut left = bits;
        let mut to = prefix[word] as usize;
        while left != 0 {
            let from = word * 64 + left.trailing_zeros() as usize;
            if to != from {
                g.vertices[to] = g.vertices[from];
                for e in &mut g.extra {
                    let ExtraData::F32(values) = &mut e.data else { panic!("{} is not made of floats", e.name) };
                    values.copy_within(from * e.size..(from + 1) * e.size, to * e.size);
                }
            }
            to += 1;
            left &= left - 1;
        }
    }
    g.vertices.truncate(count as usize);
    for e in &mut g.extra {
        let ExtraData::F32(values) = &mut e.data else { panic!("{} is not made of floats", e.name) };
        assert_eq!(values.len(), n * e.size);
        values.truncate(count as usize * e.size);
    }
}

/// Only after the stream banks and their saved triangles have been joined.
/// Empty indices must leave no vertices to draw as a non-indexed mesh.
pub(super) fn finish_land(g: &mut Geometry) {
    let mut indices = std::mem::take(&mut g.indices);
    pack(g, &mut indices, &mut []);
    g.indices = indices;
    g.indices.shrink_to_fit();
    g.vertices.shrink_to_fit();
    for e in &mut g.extra {
        if let ExtraData::F32(values) = &mut e.data {
            values.shrink_to_fit();
        }
    }
}

/// 지도에서 차지하는 범위. x와 z의 가장 작은 값과 큰 값.
type Span = [[f64; 2]; 2];
fn span(points: impl IntoIterator<Item = [f64; 2]>) -> Span {
    let none = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
    points.into_iter().fold(none, |all, p| [0, 1].map(|k| [all[k][0].min(p[k]), all[k][1].max(p[k])]))
}
fn apart(p: &Span, q: &Span) -> bool {
    (0..2).any(|k| p[k][1] <= q[k][0] || p[k][0] >= q[k][1])
}
/// 한 묶음의 꼭짓점 번호. 세모 64개라 땅 한 칸이 512묶음이 된다.
const GROUP: usize = 64 * 3;

/// Cuts holes out of a mesh whose middle lies at `(ox, oz)`. Over a hall the
/// land is laid on the roof instead.
///
/// 구멍마다 세모를 모두 훑지 않게 이어진 세모를 묶고, 범위가 구멍에 닿는 묶음만 자른다. 잘린 조각은
/// 제 묶음의 제자리에 남으므로 세모와 꼭짓점의 차례는 하나씩 훑을 때와 같다. `finish`를 불러야 메시에 돌아간다.
#[must_use = "finish the cut to return the tile indices"]
pub(super) struct Cutter<'a> {
    geometry: &'a mut Geometry,
    origin: [f64; 2],
    source: Vec<u32>,
    /// 잘린 묶음만 따로 든다.
    parts: Vec<Option<Vec<u32>>>,
    spans: Vec<Span>,
    packed_at: usize,
}
impl<'a> Cutter<'a> {
    pub(super) fn new(geometry: &'a mut Geometry, [ox, oz]: [f64; 2]) -> Self {
        let source = std::mem::take(&mut geometry.indices);
        let at = |i: &u32| {
            let p = geometry.vertices[*i as usize].position;
            [ox + f64::from(p[0]), oz + f64::from(p[2])]
        };
        let spans: Vec<Span> = source.chunks(GROUP).map(|whole| span(whole.iter().map(at))).collect();
        let parts = vec![None; spans.len()];
        let packed_at = geometry.vertices.len();
        Self { geometry, origin: [ox, oz], source, parts, spans, packed_at }
    }
    /// For a complete indexed terrain tile, collect superseded vertices between
    /// cuts. Keep the full list of pits for the doors in `walls`.
    pub(super) fn cut(&mut self, pits: &[Pit]) {
        #[cfg(feature = "oracle")]
        let (mut high, mut vertices, mut passes) = (0usize, 0usize, 0usize);
        self.clip(pits, Some(PACK_INTERVAL), |_mesh, _scratch, _packing| {
            #[cfg(feature = "oracle")]
            {
                high = high.max(working_bytes(_mesh, _scratch, _packing));
                vertices = vertices.max(_mesh.vertices.len());
                passes += usize::from(_packing);
            }
        });
        #[cfg(feature = "oracle")]
        if passes > 0 {
            eprintln!("land {:?} cuts={} packs={passes} max_cut_vertices={vertices} cut_boundary_buffer_B={high}", self.origin, pits.len());
        }
    }
    fn clip(&mut self, pits: &[Pit], interval: Option<usize>, mut after_cut: impl FnMut(&Geometry, usize, bool)) {
        let [ox, oz] = self.origin;
        let at = |v: &Vertex| [ox + f64::from(v.position[0]), oz + f64::from(v.position[2])];
        let geometry = &mut *self.geometry;
        let mut next: Vec<u32> = vec![];
        for pit in pits {
            let hole = span(pit.corners);
            for ((reach, part), whole) in self.spans.iter_mut().zip(&mut self.parts).zip(self.source.chunks(GROUP)) {
                if apart(reach, &hole) {
                    continue;
                }
                next.clear();
                let mut touched = false;
                for t in part.as_deref().unwrap_or(whole).as_chunks::<3>().0 {
                    let places = t.map(|i| at(&geometry.vertices[i as usize]));
                    if apart(&span(places), &hole) || pit.edges().any(|(p, q)| places.iter().all(|&r| side(p, q, r) <= 0.)) {
                        next.extend(t);
                    } else {
                        touched = true;
                        cut_triangle(geometry, *t, pit, pits, &at, &mut next, interval.is_some());
                    }
                }
                if touched {
                    *reach = span(next.iter().map(|&i| at(&geometry.vertices[i as usize])));
                    // Keep the scratch allocation for the next cut. Don't clone
                    // a large replacement while its previous copy is still held.
                    let current = part.get_or_insert_with(Vec::new);
                    if next.capacity() > (next.len() * 2).max(GROUP * 2) {
                        current.clear();
                        current.extend_from_slice(&next);
                    } else {
                        std::mem::swap(current, &mut next);
                    }
                }
            }
            let packing = interval.is_some_and(|step| geometry.vertices.len() >= self.packed_at + step);
            #[cfg(any(test, feature = "oracle"))]
            let scratch = {
                let replacement: usize = self.parts.iter().flatten().map(Vec::capacity).sum();
                (self.source.capacity() + next.capacity() + replacement) * size_of::<u32>()
                    + self.parts.capacity() * size_of::<Option<Vec<u32>>>()
                    + self.spans.capacity() * size_of::<Span>()
            };
            #[cfg(not(any(test, feature = "oracle")))]
            let scratch = 0;
            after_cut(geometry, scratch, packing);
            if packing {
                pack(geometry, &mut self.source, &mut self.parts);
                self.packed_at = geometry.vertices.len();
            }
        }
    }
    pub(super) fn finish(self) {
        let Self { geometry, source, parts, .. } = self;
        if parts.iter().all(Option::is_none) {
            geometry.indices = source;
            return;
        }
        let len = parts.iter().zip(source.chunks(GROUP)).map(|(part, whole)| part.as_deref().unwrap_or(whole).len()).sum();
        let mut joined = Vec::with_capacity(len);
        for (part, whole) in parts.into_iter().zip(source.chunks(GROUP)) {
            joined.extend_from_slice(part.as_deref().unwrap_or(whole));
        }
        geometry.indices = joined;
    }
}

fn clip(geometry: &mut Geometry, pits: &[Pit], origin: [f64; 2], interval: Option<usize>, after_cut: impl FnMut(&Geometry, usize, bool)) {
    let mut cutter = Cutter::new(geometry, origin);
    cutter.clip(pits, interval, after_cut);
    cutter.finish();
}

#[cfg(test)]
fn cut_land(geometry: &mut Geometry, pits: &[Pit], origin: [f64; 2]) {
    let mut cutter = Cutter::new(geometry, origin);
    cutter.cut(pits);
    cutter.finish();
}

/// 구멍에 걸친 세모 하나를 잘라 남는 세모를 `out`에 잇는다.
fn cut_triangle(geometry: &mut Geometry, t: [u32; 3], pit: &Pit, pits: &[Pit], at: &impl Fn(&Vertex) -> [f64; 2], out: &mut Vec<u32>, reuse: bool) {
    let corner = |i: u32| {
        let extra = geometry.extra.iter().flat_map(|e| match &e.data {
            ExtraData::F32(v) => &v[i as usize * e.size..][..e.size],
            _ => panic!("{} is not made of floats", e.name),
        });
        Corner(geometry.vertices[i as usize], extra.copied().collect(), Some(i))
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
        kept.extend(walls(pit, lid, &inside, pits, at));
        let top = (pit.high + COVER) as f32;
        for v in &mut inside {
            v.0.position[1] = v.0.position[1].max(top);
            v.2 = None;
        }
        kept.push(inside);
    }
    for ring in kept {
        let (mut first, mut previous) = (0, 0);
        for (k, Corner(vertex, extra, original)) in ring.iter().enumerate() {
            let index = if let Some(old) = original.filter(|_| reuse) {
                old
            } else {
                let next = geometry.vertices.len() as u32;
                geometry.vertices.push(*vertex);
                let mut from = 0;
                for e in &mut geometry.extra {
                    if let ExtraData::F32(v) = &mut e.data {
                        v.extend(&extra[from..from + e.size]);
                    }
                    from += e.size;
                }
                next
            };
            if k == 0 {
                first = index;
            } else if k >= 2 {
                out.extend([first, previous, index]);
            }
            previous = index;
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
    // Compare the GPU-visible data *in index order*, so changes to winding,
    // seams, hard normals, signed zero or a single mask component are caught.
    fn same_triangles(a: &Geometry, b: &Geometry) {
        assert_eq!(a.has, b.has);
        assert_eq!(a.groups, b.groups);
        assert_eq!(a.indices.len(), b.indices.len());
        assert_eq!(a.extra.len(), b.extra.len());
        let mut referenced = vec![false; b.vertices.len()];
        for (&i, &j) in a.indices.iter().zip(&b.indices) {
            let (i, j) = (i as usize, j as usize);
            referenced[j] = true;
            assert_eq!(bytemuck::bytes_of(&a.vertices[i]), bytemuck::bytes_of(&b.vertices[j]));
            for (x, y) in a.extra.iter().zip(&b.extra) {
                assert_eq!((x.name, x.size, x.normalized), (y.name, y.size, y.normalized));
                let stride = x.size * 4;
                assert_eq!(y.bytes().len(), b.vertices.len() * stride);
                assert_eq!(&x.bytes()[i * stride..][..stride], &y.bytes()[j * stride..][..stride]);
            }
        }
        assert!(referenced.iter().all(|x| *x));
        assert_eq!(b.vertices.capacity(), b.vertices.len());
        assert_eq!(b.indices.capacity(), b.indices.len());
        for e in &b.extra {
            let ExtraData::F32(values) = &e.data else { panic!() };
            assert_eq!(values.capacity(), values.len());
            assert_eq!(values.len(), e.size * b.vertices.len());
        }
    }

    fn tile() -> Geometry {
        let mut g = PlaneGeometry(&[96., 96., 12., 12.]).rotate_x(-js::PI / 2.);
        let mut masks = Vec::new();
        let mut flags = Vec::new();
        for (i, v) in g.vertices.iter_mut().enumerate() {
            v.color = [v.uv[1], i as f32, 0.75];
            masks.extend([v.position[0], v.position[2], i as f32]);
            flags.push(if i % 2 == 0 { 0. } else { -0. });
        }
        g.has.color = true;
        g.extra.push(Extra::f32("tunnelFrame", 3, masks));
        g.extra.push(Extra::f32("flag", 1, flags));
        g
    }

    #[test]
    fn cutting_a_tile_preserves_each_triangle_and_all_its_attributes() {
        let mut pits = vec![Pit {
            corners: [[-4., -6.], [12., -6.], [12., 6.], [-4., 6.]],
            low: -2.,
            high: 1.,
            lid: Some(Lid { first: true, last: true, sides: true }),
            turned: false,
        }];
        pits.push(Pit::over([[-2., -12.], [2., -12.], [2., -4.], [-2., -4.]]));
        // Each two-metre section cuts through a triangle from the previous one.
        for i in 0..36 {
            let x = -36. + 2. * i as f64;
            pits.push(Pit::over([[x - 0.02, 17.1], [x + 2.02, 17.1], [x + 2.02, 21.2], [x - 0.02, 21.2]]));
        }
        let base = tile();
        let (mut original, mut packed) = (base.clone(), base.clone());
        let mut peak = [0; 2];
        for (k, g) in [&mut original, &mut packed].into_iter().enumerate() {
            clip(g, &pits, [0., 0.], (k == 1).then_some(1), |g, scratch, packing| {
                peak[k] = peak[k].max(working_bytes(g, scratch, packing));
            });
        }
        finish_land(&mut packed);
        same_triangles(&original, &packed);
        assert!(packed.vertices.len() < original.vertices.len());
        eprintln!("cuts={} working arrays at cut boundaries, bytes: {peak:?}", pits.len());
        assert!(peak[1] < 1_048_576, "{peak:?}");
        assert!(packed.vertices.capacity() < original.vertices.capacity());
        let sphere = packed.bounding_sphere();
        assert!(packed.vertices.iter().all(|v| sphere.center.distance_to_squared(v.p()) <= sphere.radius * sphere.radius + 1e-7));
    }

    #[test]
    fn land_reuses_only_the_original_corners_and_keeps_fan_order() {
        let vertex = |x, z| Vertex::at([x, 0., z], [0., 0.]);
        let mut g = Geometry {
            vertices: vec![vertex(-1., -1.), vertex(1., -1.), vertex(1., 1.), vertex(1., 1.)],
            indices: vec![0, 1, 2, 0, 1, 3],
            ..Geometry::default()
        };
        let west = Pit::over([[-10., -10.], [0., -10.], [0., 10.], [-10., 10.]]);
        cut_land(&mut g, &[west], [0., 0.]);
        finish_land(&mut g);
        // Both triangles use vertex 0. Vertices 1 and 2 were coincident but
        // independent. The two new intersections on each retain fan order.
        assert_eq!(g.indices, [3, 0, 1, 3, 1, 4, 5, 0, 2, 5, 2, 6]);
        assert_eq!(g.vertices, [vertex(1., -1.), vertex(1., 1.), vertex(1., 1.), vertex(0., -1.), vertex(0., 0.), vertex(0., -1.), vertex(0., 0.),]);
    }

    #[test]
    fn a_large_cut_is_packed_before_the_next_one() {
        // Force a collection at the production interval without loading a city.
        let mut base = Geometry {
            vertices: [[-1., -1.], [1., -1.], [1., 1.]].map(|[x, z]| Vertex::at([x, 0., z], [0., 0.])).to_vec(),
            indices: [0, 1, 2].repeat(65_536),
            ..Geometry::default()
        };
        base.extra.push(Extra::f32("tunnelFrame", 3, vec![1.; 9]));
        let west = Pit::over([[-10., -10.], [0., -10.], [0., 10.], [-10., 10.]]);
        let (mut before, mut after) = (base.clone(), base.clone());
        let mut peak = [0; 2];
        for (k, g) in [&mut before, &mut after].into_iter().enumerate() {
            clip(g, std::slice::from_ref(&west), [0., 0.], (k == 1).then_some(PACK_INTERVAL), |g, scratch, packing| {
                assert_eq!(packing, k == 1);
                peak[k] = working_bytes(g, scratch, packing);
            });
        }
        assert_eq!(after.vertices.len(), 131_074);
        assert!(peak[1] < peak[0] && peak[1] < 16_000_000, "{peak:?}");
        finish_land(&mut after);
        same_triangles(&before, &after);
    }

    #[test]
    fn banks_keep_the_indices_held_aside_and_an_empty_tile_has_no_faces() {
        let mut g = tile();
        let all = [Pit::over([[-50., -50.], [50., -50.], [50., 50.], [-50., 50.]])];
        let rest = g.indices.split_off(3);
        let mut expected = g.clone();
        expected.indices.clone_from(&rest);
        cut(&mut g, &all, [0., 0.]);
        assert!(g.indices.is_empty());
        g.indices.extend(rest);
        finish_land(&mut g);
        same_triangles(&expected, &g);
        cut_land(&mut g, &all, [0., 0.]);
        finish_land(&mut g);
        assert!(g.indices.is_empty() && g.vertices.is_empty());
        assert!(g.extra.iter().all(|e| e.bytes().is_empty()));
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
    /// 묶지 않고 구멍마다 세모를 모두 훑는다.
    fn cut_one_by_one(geometry: &mut Geometry, pits: &[Pit], [ox, oz]: [f64; 2], reuse: bool) {
        let at = |v: &Vertex| [ox + f64::from(v.position[0]), oz + f64::from(v.position[2])];
        for pit in pits {
            let source = std::mem::take(&mut geometry.indices);
            let mut out = vec![];
            for t in source.as_chunks::<3>().0 {
                let places = t.map(|i| at(&geometry.vertices[i as usize]));
                let clear = pit.edges().any(|(p, q)| places.iter().all(|&r| side(p, q, r) <= 0.))
                    || (0..2).any(|k| {
                        let reach = |all: &[[f64; 2]]| all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
                        let (p, q) = (reach(&places), reach(&pit.corners));
                        p.1 <= q.0 || p.0 >= q.1
                    });
                if clear {
                    out.extend(t);
                } else {
                    cut_triangle(geometry, *t, pit, pits, &at, &mut out, reuse);
                }
            }
            geometry.indices = out;
        }
    }
    /// Replace one group with nothing, split another and leave both a full
    /// group and a short tail on the original index buffer during collection.
    #[test]
    fn packing_remaps_only_live_groups_between_lists_of_holes() {
        let mut g = Geometry::default();
        for (i, [a, b]) in [[-4., -3.], [-1., 1.], [3., 4.], [5., 7.]].into_iter().enumerate() {
            let start = g.vertices.len() as u32;
            for [x, z] in [[a, -1.], [b, -1.], [b, 1.]] {
                g.vertices.push(Vertex::at([x, 0., z], [x, z]));
            }
            g.indices.extend([start, start + 1, start + 2].repeat(if i == 3 { 1 } else { GROUP / 3 }));
        }
        let masks = g.vertices.iter().enumerate().flat_map(|(i, v)| [i as f32, v.position[0], -0.]).collect();
        g.extra.push(Extra::f32("tunnelFrame", 3, masks));
        let west = [Pit::over([[-10., -2.], [0., -2.], [0., 2.], [-10., 2.]])];
        let east = [Pit::over([[6., -2.], [10., -2.], [10., 2.], [6., 2.]])];
        let mut reference = g.clone();
        for holes in [&west, &east] {
            cut_one_by_one(&mut reference, holes, [0., 0.], true);
        }
        finish_land(&mut reference);
        let mut cutter = Cutter::new(&mut g, [0., 0.]);
        cutter.clip(&west, Some(1), |_, _, packing| assert!(packing));
        assert!(matches!(cutter.parts[0].as_deref(), Some([])));
        assert_eq!(cutter.parts[1].as_ref().unwrap().len(), GROUP * 2);
        assert!(cutter.parts[2].is_none() && cutter.parts[3].is_none());
        assert_eq!(cutter.geometry.vertices.len(), 2 * (GROUP / 3) + 8);
        assert_eq!(&cutter.source[GROUP * 3..], &[5, 6, 7]);
        cutter.clip(&east, Some(1), |_, _, packing| assert!(packing));
        cutter.finish();
        finish_land(&mut g);
        same_triangles(&reference, &g);
        assert_eq!(g.indices, reference.indices);
    }

    /// 겹친 구멍, 지붕이 있는 구멍, 격자의 선에 꼭 맞는 구멍을 이어 잘라도 꼭짓점과 세모가 차례와 비트까지 같다.
    #[test]
    fn groups_cut_the_same_mesh() {
        let origin = [2048., -6144.];
        let mut plain = PlaneGeometry(&[2048., 2048., 64., 64.]).rotate_x(-js::PI / 2.);
        for v in &mut plain.vertices {
            v.position[1] = (v.position[0] * 0.013).sin() * 4. + (v.position[2] * 0.021).cos() * 3.;
        }
        let frames = plain.vertices.iter().flat_map(|v| [v.position[2], v.position[0], v.position[1]]).collect();
        plain.extra.push(Extra::f32("tunnelFrame", 3, frames));
        let mut plain = plain.compute_vertex_normals();
        // 굽은 선로를 따라 두 줄로 놓인 구멍.
        let along: Vec<Pit> = (0..160)
            .map(|i| {
                let (row, d) = (f64::from(i % 2) * 4.3 - 2., f64::from(i / 2) * 2.);
                let (s, c) = js::sin_cos(0.6 + d * 0.004);
                let put = |a: f64, x: f64| [origin[0] - 60. + (d + a) * c - (x + row) * s, origin[1] + 40. + (d + a) * s + (x + row) * c];
                let mut corners = [put(-0.02, -2.05), put(-0.02, 2.05), put(2.02, 2.05), put(2.02, -2.05)];
                let turned = side(corners[0], corners[1], corners[2]) < 0.;
                if turned {
                    corners.reverse();
                }
                let lid = (i % 7 == 0).then_some(Lid { first: i % 2 == 0, last: true, sides: i % 3 == 0 });
                Pit { corners, low: -3., high: 1., lid, turned }
            })
            .collect();
        let square = |x: f64, z: f64, w: f64| {
            let (x, z) = (origin[0] + x, origin[1] + z);
            Pit::over([[x, z], [x + w, z], [x + w, z + w], [x, z + w]])
        };
        // 묶음의 끝, 칸 밖, 이미 잘린 자리.
        let wells = [square(-32., 0., 32.), square(0., 32., 64.), square(1000., 1000., 90.), square(3000., 0., 9.), square(-62., 38., 7.5), square(-1024., -1024., 5.)];
        let bits = |g: &Geometry| {
            let vertices = g.vertices.iter().flat_map(|v| v.position.into_iter().chain(v.normal).chain(v.uv).chain(v.color).map(f32::to_bits)).collect::<Vec<_>>();
            let ExtraData::F32(frames) = &g.extra[0].data else { panic!() };
            (vertices, frames.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), g.indices.clone())
        };
        let mut packed = plain.clone();
        let mut slow = plain.clone();
        for pits in [&along[..], &wells, &[]] {
            cut_one_by_one(&mut slow, pits, origin, false);
        }
        let whole = bits(&plain);
        let mut cutter = Cutter::new(&mut plain, origin);
        for pits in [&along[..], &wells, &[]] {
            cutter.clip(pits, None, |_, _, _| {});
        }
        cutter.finish();
        assert!(slow.vertices.len() > 65 * 65 + 500);
        assert!(bits(&plain) == bits(&slow));
        // Exercise the complete-tile path as well as the unpacked subset above.
        let mut cutter = Cutter::new(&mut packed, origin);
        for pits in [&along[..], &wells, &[]] {
            cutter.cut(pits);
        }
        cutter.finish();
        finish_land(&mut packed);
        same_triangles(&slow, &packed);
        // 닿는 구멍이 없으면 그대로 둔다.
        let mut untouched = PlaneGeometry(&[2048., 2048., 64., 64.]);
        let before = untouched.indices.clone();
        cut(&mut untouched, &wells[3..4], origin);
        assert!(untouched.indices == before && before == whole.2);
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
