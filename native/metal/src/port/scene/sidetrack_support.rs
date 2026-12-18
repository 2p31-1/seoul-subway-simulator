//! `src/scene/sidetrack-support.ts`.
use super::geometry::Batch;
use super::yongsan_tracks::yongsan_tracks;
use crate::course::Course;
use crate::geom::{BoxGeometry, Geometry, Matrix4};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

/// `land.ground(x, z)`.
pub type Ground<'a> = &'a dyn Fn(f64, f64) -> f64;
/// Rows of `[x, z, u, v]` by tile, with the keys of the data files.
pub type Yards = HashMap<String, Vec<Vec<f64>>>;
/// What `Clearance.adjacent` finds.
#[derive(Clone, Copy, Debug)]
pub struct Adjacent {
    pub distance: f64,
    pub height: f64,
}
struct Edge {
    to: usize,
    drop: f64,
}
struct Node {
    x: f64,
    z: f64,
    y: f64,
    edges: Vec<Edge>,
}
/// Coordinates as bits, with one zero.
type Key = (u64, u64);
fn tile_key(x: f64, z: f64) -> String {
    format!("{},{}", js::string(x), js::string(z))
}
fn key(x: f64, z: f64) -> Key {
    ((x + 0.).to_bits(), (z + 0.).to_bits())
}
/// `for (let i = a; i <= b; i++)`.
fn each(a: f64, b: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(a), |i| Some(i + 1.)).take_while(move |i| *i <= b)
}

// Check mapped neighbours as well as the player's clearance. The owner
// of an 18 m section is at most 9.1 m from either end, even across tiles.
pub fn sidetrack_mast_clear(yards: &Yards, x: f64, z: f64) -> bool {
    for i in each(((x - 11.) / 250.).floor(), ((x + 11.) / 250.).floor()) {
        for j in each(((z - 11.) / 250.).floor(), ((z + 11.) / 250.).floor()) {
            let Some(rows) = yards.get(&tile_key(i, j)) else { continue };
            for row in rows {
                let (a, b, u, v) = (row[0], row[1], row[2], row[3]);
                if (x - (a + u) / 2.).abs() > 11. || (z - (b + v) / 2.).abs() > 11. {
                    continue;
                }
                let (dx, dz) = (u - a, v - b);
                let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
                if js::pow(x - a - dx * t, 2.) + js::pow(z - b - dz * t, 2.) < js::pow(1.8, 2.) {
                    return false;
                }
            }
        }
    }
    true
}

// On the Yongsan Line, a fan of ground-level roads runs under the
// player's flyover and the KTX approach. Use the lower Line 1 alignment
// for parallel roads. Matching by proximity alone hides the crossings.
fn yongsan_level(ground: Ground, c: &Course, nodes: &mut [Node]) {
    let Some(hub) = yongsan_tracks(c) else { return };
    let road = &hub.one_down;
    let origin = road.point(-580.);
    for n in 0..nodes.len() {
        let p = &nodes[n];
        if js::hypot(&[origin.x - p.x, origin.z - p.z]) > 185. {
            continue;
        }
        let mut q = origin;
        for _ in 0..2 {
            q = road.point(q.s + (p.x - q.x) * q.dx + (p.z - q.z) * q.dz);
        }
        let distance = js::hypot(&[p.x - q.x, p.z - q.z]);
        let blend = js::max(smoothstep(51., 76., distance), smoothstep(80., 165., (q.s - origin.s).abs()));
        if blend == 1.
            || !p.edges.iter().any(|e| {
                let to = &nodes[e.to];
                let (dx, dz) = (to.x - p.x, to.z - p.z);
                (dx * q.dx + dz * q.dz).abs() > 0.97 * js::hypot(&[dx, dz])
            })
        {
            continue;
        }
        let y = js::max(ground(p.x, p.z), mix(q.y - 0.58, p.y, blend));
        nodes[n].y = y;
    }
}

// yards.py splits mapped surface railways into sections at most 18 m long.
// Solve one connected component at a time, including its neighbours across
// tile boundaries. A junction must have the same level whichever tile loads
// first. Only the scenery is adjusted, never the playable track profile.
#[derive(Default)]
pub struct SidetrackLevels {
    levels: HashMap<Key, f64>,
    /// Rows at a node, as indices into the tile.
    tiles: HashMap<String, HashMap<Key, Vec<usize>>>,
}
impl SidetrackLevels {
    pub fn new() -> Self {
        Self::default()
    }
    fn rows(&mut self, yards: &Yards, i: f64, j: f64, id: Key) -> Vec<[f64; 4]> {
        let tile = tile_key(i, j);
        let Some(list) = yards.get(&tile) else { return vec![] };
        let rows = self.tiles.entry(tile).or_insert_with(|| {
            let mut rows: HashMap<Key, Vec<usize>> = HashMap::new();
            for (n, row) in list.iter().enumerate() {
                for k in [0, 2] {
                    rows.entry(key(row[k], row[k + 1])).or_default().push(n);
                }
            }
            rows
        });
        rows.get(&id).map_or(vec![], |at| at.iter().map(|n| [0, 1, 2, 3].map(|k| list[*n][k])).collect())
    }
    pub fn at(&mut self, ground: Ground, yards: &Yards, adjacent: &dyn Fn(f64, f64) -> Adjacent, c: &Course, x: f64, z: f64) -> f64 {
        if let Some(y) = self.levels.get(&key(x, z)) {
            return *y;
        }
        let mut nodes: Vec<Node> = vec![];
        let mut known: HashMap<Key, usize> = HashMap::new();
        let code = c.line.code.as_bytes();
        let follow = code.len() > 1 && code[0] == b'K' && matches!(code[1], b'1' | b'c'..=b'f' | b'h' | b'i');
        let mut point = |nodes: &mut Vec<Node>, x: f64, z: f64| -> usize {
            *known.entry(key(x, z)).or_insert_with(|| {
                let level = ground(x, z);
                let mut y = level;
                if follow {
                    let Adjacent { height, distance } = adjacent(x, z);
                    // A deep road cutting below the railway must not make one endpoint
                    // fall to the street. Conversely, never pull a surface yard underground.
                    y = mix(js::max(level, height - 0.58), level, smoothstep(23., 58., distance));
                }
                nodes.push(Node { x, z, y, edges: vec![] });
                nodes.len() - 1
            })
        };
        let first = point(&mut nodes, x, z);
        let mut n = 0;
        while n < nodes.len() {
            let (px, pz) = (nodes[n].x, nodes[n].z);
            // Ownership is by the segment midpoint, at most 9.1 m away.
            for i in each(((px - 10.) / 250.).floor(), ((px + 10.) / 250.).floor()) {
                for j in each(((pz - 10.) / 250.).floor(), ((pz + 10.) / 250.).floor()) {
                    for [x, z, u, v] in self.rows(yards, i, j, key(px, pz)) {
                        let to = if px == x && pz == z { point(&mut nodes, u, v) } else { point(&mut nodes, x, z) };
                        let drop = 0.08 * js::hypot(&[px - nodes[to].x, pz - nodes[to].z]);
                        nodes[n].edges.push(Edge { to, drop });
                    }
                }
            }
            n += 1;
        }
        if c.line.code == "Kc" {
            yongsan_level(ground, c, &mut nodes);
        }
        // Carry high points out along the rails, raising only the lower end
        // of a steep segment. 8% is a scenery limit, not a surveyed gradient.
        let mut queue: Vec<usize> = (0..nodes.len()).collect();
        let mut n = 0;
        while n < queue.len() {
            let p = queue[n];
            for e in 0..nodes[p].edges.len() {
                let Edge { to, drop } = nodes[p].edges[e];
                if nodes[to].y < nodes[p].y - drop {
                    nodes[to].y = nodes[p].y - drop;
                    queue.push(to);
                }
            }
            n += 1;
        }
        for p in &nodes {
            self.levels.insert(key(p.x, p.z), p.y);
        }
        nodes[first].y
    }
}

const WIDTH: f64 = 4.88;
const STONE_WIDTH: f64 = 3.85;
static WALL: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut wall = BoxGeometry(&[]);
    for v in &mut wall.vertices {
        if v.position[1] > 0. {
            v.position[0] = (v.position[0] as f64 * 4.13 / WIDTH) as f32;
        }
    }
    Arc::new(wall.compute_vertex_normals().bound())
});

// The cut ground is piecewise linear on 32 m triangles. The largest drop
// below a straight bed occurs at a corner, a mesh edge crossing or an
// enclosed grid vertex. Keep the footing centred vertically under the ramp.
pub fn sidetrack_bed(ground: Ground, row: &[f64], y: f64, h: f64) -> Matrix4 {
    let (x, z, u, v) = (row[0], row[1], row[2], row[3]);
    let (dx, dz, dy, length) = (u - x, v - z, h - y, js::hypot(&[u - x, v - z]));
    let (nx, nz) = (dz / length, -dx / length);
    let extend = js::min(0.1, 0.13 / js::hypot(&[length, dy]));
    let mut drop = 0.;
    let mut check = |a: f64, b: f64| {
        let t = ((a - x) * dx + (b - z) * dz) / (length * length);
        drop = js::max(drop, y + dy * t - ground(a, b));
    };
    let corner = |t: f64, r: f64| [x + t * dx + nx * r, z + t * dz + nz * r];
    let corners =
        [corner(-extend, -WIDTH / 2.), corner(-extend, WIDTH / 2.), corner(1. + extend, WIDTH / 2.), corner(1. + extend, -WIDTH / 2.)];
    for i in 0..4 {
        let ([a, b], [c, d]) = (corners[i], corners[(i + 1) % 4]);
        check(a, b);
        for [s, t] in [[a, c], [b, d], [a + b, c + d]] {
            let grid = (js::min(s, t) / 32.).ceil() * 32.;
            if grid > js::min(s, t) && grid < js::max(s, t) {
                let f = (grid - s) / (t - s);
                check(mix(a, c, f), mix(b, d, f));
            }
        }
    }
    let (a, b) = (js::round((x + u) / 64.) * 32., js::round((z + v) / 64.) * 32.);
    if ((a - x) * nx + (b - z) * nz).abs() <= WIDTH / 2.
        && ((a - (x + u) / 2.) * dx + (b - (z + v) / 2.) * dz).abs() <= length * length * (0.5 + extend)
    {
        check(a, b);
    }
    let scale = 1. + 2. * extend;
    *Matrix4::new().set([
        WIDTH * nx,
        0.,
        dx * scale,
        (x + u) / 2.,
        0.,
        0.61 + drop,
        dy * scale,
        (y + h) / 2. + 0.035 - drop / 2.,
        WIDTH * nz,
        0.,
        dz * scale,
        (z + v) / 2.,
        0.,
        0.,
        0.,
        1.,
    ])
}

// One gravel bed on level ground. For deep cuts let a tapered retaining
// wall take the load under the ballast, including the outside of bends.
pub fn draw_sidetrack_bed(b: &Batch, paving: &Arc<Geometry>, ground: Ground, row: &[f64], y: f64, h: f64) {
    let mut bed = sidetrack_bed(ground, row, y, h);
    let mut top = bed;
    let e = &mut top.elements;
    e[0] *= STONE_WIDTH / WIDTH;
    e[2] *= STONE_WIDTH / WIDTH;
    if e[5] > 1.25 {
        e[5] = 0.61;
        e[13] = (y + h) / 2. + 0.035;
        bed.elements[5] -= 0.55;
        bed.elements[13] -= 0.275;
        b.add(&WALL, Mat::SEOUL_PIER, &bed, 0x99968c);
    }
    b.add(paving, Mat::STONE, &top, 0x80776d);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};

    #[test]
    fn levels_and_beds_equal_the_web() {
        let kit = Surfaces::open();
        let ground = |x: f64, z: f64| 12. + 9. * js::sin(x * 0.013) * js::cos(z * 0.017) + 3. * js::sin(z * 0.19);
        let adjacent = |x: f64, z: f64| Adjacent { distance: (x * 0.31 + z * 0.17).abs() % 60., height: 15. + 4. * js::sin(x * 0.01) };
        check("scene/sidetrack-support", |_, input| {
            let c = course(input);
            let tiles = input["yards"].entries();
            let yards: Yards = tiles.iter().map(|(k, v)| (k.clone(), v.list().iter().map(Value::nums).collect())).collect();
            let (mut levels, mut heights, mut clear) = (SidetrackLevels::new(), vec![], vec![]);
            let b = Batch::new(&c, &kit, "");
            let paving = Arc::new(BoxGeometry(&[]).bound());
            for row in tiles.iter().flat_map(|(k, _)| &yards[k]) {
                let [y, h] = [0, 2].map(|k| levels.at(&ground, &yards, &adjacent, &c, row[k], row[k + 1]));
                heights.extend([y, h]);
                draw_sidetrack_bed(&b, &paving, &ground, row, y, h);
                clear.extend([0., 1.7, 1.9, 11.].map(|d| sidetrack_mast_clear(&yards, row[0] + d, row[1] - d)));
            }
            Value::object([("heights", heights.into()), ("clear", clear.into()), ("group", model(&b.finish(), &kit))])
        });
    }
}
