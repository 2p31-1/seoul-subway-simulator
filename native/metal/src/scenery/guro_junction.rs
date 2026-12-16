//! Guro flying junction (Guro +145 m to +1100 m) and the Guil approach.
//! The roads come from src/scene/guro-junction.ts and guil.ts through
//! scripts/guro.mjs, so both renderers share one OSM fit and profile.
//! Structure follows the field references: ballasted single-track decks,
//! grey reinforced-concrete T piers with thick caps on the long spans and
//! short multi-column portal bents only where a deck crosses lower roads
//! at an acute angle (Gyeongin up, youtu.be/vVKWyFbRGKY 47:30-47:42).
//! One parapet is pale teal with close vertical bars, the other dull grey;
//! masts stand on the left with triangular brackets (youtu.be/S9hQu2RW5nw
//! 32:50). Heights 26.3/17.5 m remain the web estimates.
use super::{Land, TIE_PITCH, block, hash, sleeper, strip, track};
use crate::mesh::Mesh;
use crate::route::{Frame, Route, Stop};
use glam::Vec3;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

mod guil;

const FIRST: f32 = 145.;
const LAST: f32 = 1100.;
const GREY: u32 = 0x8f8f89;
const DECK: u32 = 0x9c9b94;
const CAP: u32 = 0x86867f;
const TEAL: u32 = 0x9fc7c0;
const MAST: u32 = 0x8b928f;
const WIRE: u32 = 0x70523d;

struct RoadData {
    id: usize,
    upper: Vec<bool>,
    nodes: Vec<[f32; 4]>,
}
struct GuilData {
    active: usize,
    // Guil stop chainage and half platform length.
    station: f32,
    half: f32,
    rows: Vec<[f32; 13]>,
}
struct RunData {
    key: String,
    dir: i32,
    start: f32,
    player: usize,
    roads: Vec<RoadData>,
    guil: Option<GuilData>,
}
struct MaskData {
    x0: f32,
    z0: f32,
    cell: f32,
    w: usize,
    h: usize,
    bits: String,
}
struct Data {
    runs: Vec<RunData>,
    mask: MaskData,
}

#[derive(Clone, Copy)]
struct Segment {
    id: usize,
    k: usize,
    a: Vec3,
    b: Vec3,
    upper: bool,
}

pub(super) struct Junction {
    pub(super) start: f32,
    dir: f32,
    player: usize,
    bays: Vec<Vec<Segment>>,
    grid: HashMap<(i32, i32), Vec<(usize, Vec3)>>,
    guil: Option<GuilData>,
}

struct Store {
    runs: Vec<(String, i32, Junction)>,
    mask: (MaskData, Vec<u8>),
}

fn floats<const N: usize>(v: &Value) -> [f32; N] {
    let mut out = [0.; N];
    for (o, x) in out.iter_mut().zip(v.as_array().unwrap()) {
        *o = x.as_f64().unwrap() as f32;
    }
    out
}

fn parse(v: &Value) -> Data {
    let num = |v: &Value, k: &str| v[k].as_f64().unwrap() as f32;
    let m = &v["mask"];
    Data {
        mask: MaskData {
            x0: num(m, "x0"),
            z0: num(m, "z0"),
            cell: num(m, "cell"),
            w: m["w"].as_u64().unwrap() as usize,
            h: m["h"].as_u64().unwrap() as usize,
            bits: m["bits"].as_str().unwrap().to_owned(),
        },
        runs: v["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| RunData {
                key: r["key"].as_str().unwrap().to_owned(),
                dir: r["dir"].as_i64().unwrap() as i32,
                start: num(r, "start"),
                player: r["player"].as_u64().unwrap() as usize,
                roads: r["roads"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|road| RoadData {
                        id: road["id"].as_u64().unwrap() as usize,
                        upper: road["upper"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|b| b.as_bool().unwrap())
                            .collect(),
                        nodes: road["nodes"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(floats)
                            .collect(),
                    })
                    .collect(),
                guil: r.get("guil").map(|g| GuilData {
                    active: g["active"].as_u64().unwrap() as usize,
                    station: num(g, "station"),
                    half: num(g, "half"),
                    rows: g["rows"].as_array().unwrap().iter().map(floats).collect(),
                }),
            })
            .collect(),
    }
}

fn store() -> &'static Store {
    static STORE: OnceLock<Store> = OnceLock::new();
    STORE.get_or_init(|| {
        let data = parse(
            &serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/guro.json"))).unwrap(),
        );
        let bits = decode(&data.mask.bits);
        Store {
            runs: data
                .runs
                .into_iter()
                .map(|r| (r.key.clone(), r.dir, Junction::new(r)))
                .collect(),
            mask: (data.mask, bits),
        }
    })
}

fn decode(s: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let clean: Vec<u8> = s.bytes().filter(|&c| c != b'=').collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= (value(c) as u32) << (18 - 6 * i);
        }
        for i in 0..chunk.len().saturating_sub(1) {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    out
}

/// The Guro right of way (station fan and junction roads) in world space.
/// Offline yard tiles there sit at ground level, far below the decks.
pub(super) fn replaces_yard(x: f32, z: f32) -> bool {
    let (m, bits) = &store().mask;
    let i = ((x - m.x0) / m.cell).floor();
    let k = ((z - m.z0) / m.cell).floor();
    if i < 0. || k < 0. || i >= m.w as f32 || k >= m.h as f32 {
        return false;
    }
    let b = i as usize * m.h + k as usize;
    bits[b >> 3] >> (b & 7) & 1 == 1
}

/// Anyangcheon at Guil: Some(in channel) inside the stream window.
pub(super) fn anyangcheon(x: f32, z: f32) -> Option<bool> {
    guil::water(x, z)
}

/// The lowered Anyangcheon bed under Guil; other ground is unchanged.
pub(super) fn anyangcheon_bed(x: f32, z: f32, grade: f32) -> f32 {
    guil::bed(x, z, grade)
}

/// Guil (K1 142) is two-level: guil::station replaces the generic decks.
pub(super) fn guil_station(m: &mut Mesh, route: &Route, stop: &Stop) -> bool {
    if route.code != "K1" || stop.code != "142" {
        return false;
    }
    let Some(j) = find(route) else {
        return false;
    };
    guil::station(j, m, route, stop);
    true
}

pub(super) fn find(route: &Route) -> Option<&'static Junction> {
    store()
        .runs
        .iter()
        .find(|(k, d, _)| *k == route.code && *d == route.dir)
        .map(|(_, _, j)| j)
}

/// The cab's road alone. Route samples carry the native pair gap, and
/// sleeper() would lay a second row of ties at that offset, in mid-air
/// beside a road this scenery draws on its own alignment.
fn single(mut f: Frame) -> Frame {
    f.gap = 0.;
    f
}

fn frame(a: Vec3, b: Vec3) -> Frame {
    let f = (b - a).normalize_or(Vec3::NEG_Z);
    let r = f.cross(Vec3::Y).normalize_or(Vec3::X);
    Frame {
        p: a,
        f,
        r,
        up: r.cross(f),
        tunnel: false,
        gap: 0.,
        side: -1.,
        wire: 5.5,
        limit: 80.,
        grade: f.y,
    }
}

impl Junction {
    fn new(r: RunData) -> Self {
        let n = ((LAST - FIRST) / 5.).ceil() as usize;
        let mut bays = vec![Vec::new(); n];
        let mut grid: HashMap<(i32, i32), Vec<(usize, Vec3)>> = HashMap::new();
        let cuts = cuts(&r);
        for road in &r.roads {
            for k in 1..road.nodes.len() {
                if road.nodes[k][0] > cuts[road.id] {
                    break;
                }
                let [t0, x0, y0, z0] = road.nodes[k - 1];
                let [t1, x1, y1, z1] = road.nodes[k];
                let (a, b) = (Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1));
                let bay = (((t0 + t1) * 0.5 - FIRST) / 5.).floor();
                if bay >= 0. && (bay as usize) < n {
                    bays[bay as usize].push(Segment {
                        id: road.id,
                        k,
                        a,
                        b,
                        upper: road.upper[k],
                    });
                }
                let steps = (a.distance(b) / 1.4).ceil() as i32;
                for s in 0..=steps {
                    let p = a.lerp(b, s as f32 / steps.max(1) as f32);
                    grid.entry(key(p)).or_default().push((road.id, p));
                }
            }
        }
        // Guil roads join the same clearance grid as ids 100..103.
        if let Some(g) = &r.guil {
            for w in g.rows.windows(2) {
                for k in 0..4 {
                    let (a, b) = (row(&w[0], k), row(&w[1], k));
                    let steps = (a.distance(b) / 1.4).ceil().max(1.) as i32;
                    for s in 0..=steps {
                        let p = a.lerp(b, s as f32 / steps as f32);
                        grid.entry(key(p)).or_default().push((100 + k, p));
                    }
                }
            }
        }
        Self {
            start: r.start,
            dir: r.dir as f32,
            player: r.player,
            bays,
            grid,
            guil: r.guil,
        }
    }

    fn t(&self, d: f32) -> f32 {
        (d - self.start) * self.dir
    }

    /// Whether this scenery owns the track at chainage d.
    pub(super) fn contains(&self, d: f32) -> bool {
        (FIRST..LAST).contains(&self.t(d)) || self.on_guil(d)
    }

    fn on_guil(&self, d: f32) -> bool {
        self.guil.as_ref().is_some_and(|g| {
            let (a, b) = (g.rows[0][0], g.rows[g.rows.len() - 1][0]);
            (a.min(b)..b.max(a)).contains(&d)
        })
    }

    // Keep piers, masts and fill toes off every other running road.
    fn clear(&self, p: Vec3, bottom: f32, top: f32, r: f32, skip: Option<usize>) -> bool {
        let (i, j) = key(p);
        for di in -1..=1 {
            for dj in -1..=1 {
                let Some(points) = self.grid.get(&(i + di, j + dj)) else {
                    continue;
                };
                for &(id, q) in points {
                    if Some(id) == skip || bottom > q.y + 6.64 || top < q.y - 0.41 {
                        continue;
                    }
                    if (p.x - q.x).powi(2) + (p.z - q.z).powi(2) < (r + 1.99).powi(2) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Building and tree clearance for the diverging roads.
    pub(super) fn clearance(&self, samples: &mut Vec<Frame>, start: f32, end: f32) {
        for (i, bay) in self.bays.iter().enumerate().step_by(2) {
            let d = self.start + self.dir * (FIRST + i as f32 * 5.);
            if d < start - 10. || d > end + 10. {
                continue;
            }
            for s in bay {
                if s.id != self.player {
                    samples.push(frame(s.a, s.b));
                }
            }
        }
        if let Some(g) = &self.guil {
            for w in g.rows.windows(2).step_by(2) {
                if w[0][0] < start - 10. || w[0][0] > end + 10. {
                    continue;
                }
                for i in 0..4 {
                    if i != g.active {
                        samples.push(frame(row(&w[0], i), row(&w[1], i)));
                    }
                }
                if (w[0][0] - g.station).abs() < g.half + 10. {
                    samples.push(guil::span(&w[0], &w[1]));
                }
            }
        }
    }

    pub(super) fn draw(&self, m: &mut Mesh, land: &Land, route: &Route, d: f32) {
        if self.on_guil(d + 2.5) {
            let g = self.guil.as_ref().unwrap();
            for i in 0..g.rows.len() - 1 {
                let mid = (g.rows[i][0] + g.rows[i + 1][0]) * 0.5;
                if (d..d + 5.).contains(&mid) {
                    guil::bay(self, m, land, route, i);
                }
            }
            return;
        }
        let bay = ((self.t(d + 2.5) - FIRST) / 5.).floor() as usize;
        let Some(segments) = self.bays.get(bay) else {
            return;
        };
        for s in segments {
            let player = s.id == self.player;
            // The cab's own road uses the exact route samples.
            let (a, b) = if player {
                (single(route.sample(d)), single(route.sample(d + 5.)))
            } else {
                (frame(s.a, s.b), frame(s.b, s.b + (s.b - s.a)))
            };
            let seed = hash(bay as i32, s.id as i32 + 40);
            track(m, a, b, 0., false, seed);
            let count = (a.p.distance(b.p) / TIE_PITCH).round().max(1.) as i32;
            for j in 0..count {
                let f = Frame {
                    p: a.p.lerp(b.p, (j as f32 + 0.5) / count as f32),
                    ..a
                };
                sleeper(m, f, j + bay as i32 * 8, true);
            }
            if s.upper {
                self.deck(m, land, a, b, s);
            } else {
                self.fill(m, land, a, b, s);
            }
            self.catenary(m, land, a, b, s);
        }
    }

    // Embankment between the station throat and the low Gyeongin roads.
    // Each road carries its own shoulders down to the surveyed ground,
    // except where a toe would bury a neighbouring track.
    fn fill(&self, m: &mut Mesh, land: &Land, a: Frame, b: Frame, s: &Segment) {
        let ground = |f: Frame, x: f32| {
            let p = f.at(x, 0., 0.);
            land.ground(p.x, p.z) - p.y - 0.3
        };
        for side in [-1., 1.] {
            let x = side * 2.1;
            let (ya, yb) = (ground(a, x).min(-0.7), ground(b, x).min(-0.7));
            let toe = |y: f32| x + side * (-0.65 - y) * 1.4;
            let mid = a.p.lerp(b.p, 0.5) + a.r * (side * 3.9) + Vec3::Y * ((ya + yb) * 0.5);
            let low = self.clear(mid, mid.y - 0.5, a.p.y - 0.4, 1.2, Some(s.id));
            let (ta, tb) = if low { (toe(ya), toe(yb)) } else { (x, x) };
            m.quad(
                a.at(x, -0.65, 0.),
                b.at(x, -0.65, 0.),
                b.at(tb, yb, 0.),
                a.at(ta, ya, 0.),
                super::GROUND | if side > 0. { 0x7d7262 } else { 0x766b5b },
            );
        }
        strip(m, a, b, -2.1, -2.1, -0.65, -0.65, 4.2, 0., 0x7f7666);
    }

    fn deck(&self, m: &mut Mesh, land: &Land, a: Frame, b: Frame, s: &Segment) {
        // Ballast trough, slab and a shallow grey box below it.
        strip(m, a, b, -2.09, -2.09, -0.41, -0.41, 4.18, 0., DECK);
        strip(m, a, b, -2.09, -2.09, -0.9, -0.9, 4.18, 0., 0x77766f);
        for side in [-1., 1.] {
            let x = side * 2.09;
            strip(m, a, b, x, x, -0.9, -0.9, 0., 0.49, 0xa3a29a);
            // Webs of the box, set in from the cantilevers.
            let w = side * 1.35;
            strip(m, a, b, w, w, -1.95, -1.95, 0., 1.05, GREY);
        }
        strip(m, a, b, -1.35, -1.35, -1.95, -1.95, 2.7, 0., 0x6f6e68);
        // Pale teal railing with close vertical bars on the right, a dull
        // grey solid parapet on the left.
        let rail = 2.0;
        strip(m, a, b, -rail, -rail, -0.41, -0.41, 0., 1.05, 0x8a8a84);
        m.beam(
            a.at(-rail, 0.66, 0.),
            b.at(-rail, 0.66, 0.),
            0.2,
            0.08,
            0x9a9a93,
        );
        m.beam(a.at(rail, 0.96, 0.), b.at(rail, 0.96, 0.), 0.07, 0.06, TEAL);
        m.beam(a.at(rail, 0.12, 0.), b.at(rail, 0.12, 0.), 0.07, 0.05, TEAL);
        let length = a.p.distance(b.p);
        let n = (length / 0.42).round().max(1.) as i32;
        for j in 0..n {
            let f = (j as f32 + 0.5) / n as f32;
            let p = a.p.lerp(b.p, f) + a.r * rail;
            m.beam(p + Vec3::Y * 0.1, p + Vec3::Y * 0.96, 0.03, 0.03, TEAL);
        }
        self.bent(m, land, a, s);
    }

    // Bents at about 30 m spacing, one per six chords.
    fn bent(&self, m: &mut Mesh, land: &Land, a: Frame, s: &Segment) {
        if s.k % 6 != 0 {
            return;
        }
        let top = a.p.y - 1.95;
        let ground = land.ground(a.p.x, a.p.z) - 0.6;
        let h = top - ground;
        if h < 1.5 {
            return;
        }
        let cap = |m: &mut Mesh, x: f32, width: f32| {
            block(m, a, [x, -2.45, 0.], [width, 0.98, 1.85], CAP);
            // Sloped haunches under both ends of the cap.
            for side in [-1., 1.] {
                let e = x + side * (width * 0.5 - 0.2);
                let i = x + side * (width * 0.5 - 1.35);
                m.quad(
                    a.at(e, -2.94, 0.9),
                    a.at(i, -3.75, 0.9),
                    a.at(i, -3.75, -0.9),
                    a.at(e, -2.94, -0.9),
                    0x7c7c75,
                );
            }
        };
        if self.clear(a.p, ground, top, 1.1, Some(s.id)) {
            // T pier: square shaft and a thick cap.
            let mid = a.p.with_y(ground + h * 0.5 - 0.5);
            m.cuboid(
                mid,
                a.r.with_y(0.).normalize(),
                Vec3::Y,
                a.f.with_y(0.).normalize(),
                Vec3::new(1.95, h - 1., 1.95),
                0x93928b,
            );
            cap(m, 0., 4.17);
            return;
        }
        // Portal bent over the lower road: two or three rectangular legs
        // on clear ground, one cross head with haunches at the corners.
        let leg = |x: f32| {
            let p = a.at(x, 0., 0.);
            self.clear(p, ground, top, 0.8, Some(s.id))
        };
        let offsets = (4..=26).map(|k| k as f32 * 0.5);
        let left = offsets.clone().find(|&x| leg(-x));
        let right = offsets.clone().find(|&x| leg(x));
        let (Some(l), Some(r)) = (left, right) else {
            return;
        };
        let width = l + r + 1.6;
        let centre = (r - l) * 0.5;
        cap(m, centre, width);
        for x in [-l, r] {
            let p = a.at(x, 0., 0.);
            let g = land.ground(p.x, p.z) - 0.6;
            // Legs meet the underside of the cross head (rail - 2.94 m).
            let head = top - 0.99;
            let mid = p.with_y((g + head) * 0.5);
            m.cuboid(
                mid,
                a.r.with_y(0.).normalize(),
                Vec3::Y,
                a.f.with_y(0.).normalize(),
                Vec3::new(1.3, head - g, 1.7),
                0x93928b,
            );
        }
    }

    // Left mast with a triangular bracket every 30 m, wire on every road.
    fn catenary(&self, m: &mut Mesh, land: &Land, a: Frame, b: Frame, s: &Segment) {
        for h in [5.5, 6.26] {
            m.beam(a.at(0., h, 0.), b.at(0., h, 0.), 0.034, 0.034, WIRE);
        }
        if s.k % 6 != 3 {
            return;
        }
        let Some(side) = [-1., 1.].into_iter().find(|&x| {
            // A metre of radius keeps the mast out from under a parallel
            // deck 5 m away (the Guil upper road), not just its centre.
            self.clear(
                a.at(x * 2.4, 0., 0.),
                a.p.y - 0.4,
                a.p.y + 7.4,
                1.,
                Some(s.id),
            )
        }) else {
            return;
        };
        let x = side * 2.4;
        let foot = if s.upper {
            a.p.y - 0.41
        } else {
            let p = a.at(x, 0., 0.);
            land.ground(p.x, p.z).max(a.p.y - 1.2)
        };
        let base = a.at(x, 0., 0.).with_y(foot);
        let tip = a.p.y + 7.2;
        m.beam(base, base.with_y(tip), 0.2, 0.2, MAST);
        m.beam(
            a.at(x, 6.6, 0.),
            a.at(-side * 0.4, 6.6, 0.),
            0.12,
            0.14,
            MAST,
        );
        m.beam(
            a.at(x, 5.15, 0.),
            a.at(side * 0.7, 6.6, 0.),
            0.07,
            0.07,
            MAST,
        );
        m.beam(a.at(0., 6.6, 0.), a.at(0., 6.26, 0.), 0.04, 0.04, 0x5c4940);
        let _ = b;
    }
}

const TRIANGLE: usize = 12;
// guro-junction.ts `mates`: the road that becomes the running pair's
// other track beyond +1100 m.
const MATES: [usize; 11] = [2, 3, 0, 1, 8, 7, 7, 5, 4, 10, 9];
// Less than this between two roads crossing in plan is a collision.
const CLASH: f32 = 5.5;

/// Chainage at which each road stops. Past +890 m the web pulls the mate
/// towards the running pair (build(), `mates`), across dead-end
/// background roads that stop at +1100 m anyway (K1S/K1D up: road 2 over
/// road 4 at 0.7 m; K1G: the shuttle mates over Gyeongbu 2, 9 and 10).
/// The driven road and its mate keep their full length; any other road
/// ends at its first collision with them. The triangle merges by design.
fn cuts(r: &RunData) -> Vec<f32> {
    let mate = MATES.get(r.player).copied().unwrap_or(usize::MAX);
    let kept: Vec<&RoadData> = r
        .roads
        .iter()
        .filter(|x| x.id == r.player || x.id == mate)
        .collect();
    r.roads
        .iter()
        .map(|road| {
            if road.id == r.player || road.id == mate || road.id == TRIANGLE {
                return f32::INFINITY;
            }
            road.nodes
                .iter()
                .find(|p| {
                    kept.iter().flat_map(|k| &k.nodes).any(|q| {
                        let h = (p[1] - q[1]).hypot(p[3] - q[3]);
                        let dy = (p[2] - q[2]).abs();
                        h < 2.2 && dy > 0.6 && dy < CLASH
                    })
                })
                .map_or(f32::INFINITY, |p| p[0] - 5.)
        })
        .collect()
}

fn row(r: &[f32; 13], i: usize) -> Vec3 {
    Vec3::new(r[1 + i * 3], r[2 + i * 3], r[3 + i * 3])
}

fn key(p: Vec3) -> (i32, i32) {
    ((p.x / 8.).floor() as i32, (p.z / 8.).floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::offset;

    fn runs() -> Vec<Route> {
        Route::catalog()
            .into_iter()
            .filter(|r| matches!(r.code.as_str(), "K1" | "K1S" | "K1D" | "K1G"))
            .collect()
    }

    #[test]
    fn every_line_one_service_has_both_directions() {
        for r in runs() {
            assert!(find(&r).is_some(), "{} {}", r.code, r.dir);
        }
    }

    // The running road must be exactly the route the cab drives: compare
    // the exported player nodes against the native samples.
    #[test]
    fn player_road_matches_the_driven_profile() {
        for r in runs() {
            let j = find(&r).unwrap();
            for bay in &j.bays {
                for s in bay.iter().filter(|s| s.id == j.player) {
                    let (_, d) = nearest(&r, j, s.a);
                    assert!(d < 0.35, "{} {} off by {d}", r.code, r.dir);
                }
            }
        }
    }

    fn nearest(r: &Route, j: &Junction, p: Vec3) -> (f32, f32) {
        let mut best = (0., f32::MAX);
        let mut t = FIRST - 5.;
        while t <= LAST + 5. {
            let q = r.sample(j.start + j.dir * t).p;
            let dist = q.distance(p);
            if dist < best.1 {
                best = (t, dist);
            }
            t += 0.5;
        }
        best
    }

    // Heights both ways: the two Gyeongbu flyovers and the Incheon local
    // reach the 26.3 m deck, the Gyeongin pair stays at 17.5 m.
    #[test]
    fn decks_and_low_roads_keep_their_levels() {
        for r in runs() {
            let j = find(&r).unwrap();
            let top = |id: usize| {
                j.bays
                    .iter()
                    .flatten()
                    .filter(|s| s.id == id)
                    .map(|s| s.a.y)
                    .fold(f32::MIN, f32::max)
            };
            let low = |id: usize| {
                j.bays
                    .iter()
                    .flatten()
                    .filter(|s| s.id == id)
                    .map(|s| s.a.y)
                    .fold(f32::MAX, f32::min)
            };
            for id in [0, 2, 3, 8] {
                assert!(top(id) > 25.8, "{} {} road {id} {}", r.code, r.dir, top(id));
            }
            for id in [1, 5, 7] {
                assert!(
                    (low(id) - 17.5).abs() < 0.2,
                    "{} {} road {id}",
                    r.code,
                    r.dir
                );
                assert!(
                    top(id) < 23.,
                    "{} {} road {id} top {}",
                    r.code,
                    r.dir,
                    top(id)
                );
            }
            // Where two drawn roads cross in plan, the upper one clears
            // the lower by a deck plus the train. The web grade() estimate
            // for the shuttle (road 4) under 311725666 (road 0) leaves only
            // 5.9 m (5.88 between chord samples), short of a full wire
            // envelope; keep it from shrinking further. Collisions from
            // the mate blend are cut by `cuts`.
            for s in j.bays.iter().flatten() {
                // The triangle merges into roads 0 and 7 at its ends.
                let merging = |a: usize, b: usize| a == TRIANGLE && (b == 0 || b == 7);
                for o in j
                    .bays
                    .iter()
                    .flatten()
                    .filter(|o| o.id != s.id && !merging(s.id, o.id) && !merging(o.id, s.id))
                {
                    let h = Vec3::new(s.a.x - o.a.x, 0., s.a.z - o.a.z).length();
                    let dy = (s.a.y - o.a.y).abs();
                    if h < 2. && dy > 0.6 {
                        assert!(
                            dy > CLASH,
                            "{} {} roads {} {} dy {dy}",
                            r.code,
                            r.dir,
                            s.id,
                            o.id
                        );
                    }
                }
            }
        }
    }

    // Consecutive bays are continuous: no road starts or ends mid-air
    // except the depot spur (6, 11) and the triangle ends tied to rails.
    #[test]
    fn roads_are_continuous_through_the_junction() {
        for r in runs() {
            let j = find(&r).unwrap();
            let mut by_road: HashMap<usize, Vec<Segment>> = HashMap::new();
            for s in j.bays.iter().flatten() {
                by_road.entry(s.id).or_default().push(*s);
            }
            for (id, mut segs) in by_road {
                segs.sort_by_key(|s| s.k);
                for w in segs.windows(2) {
                    if w[1].k == w[0].k + 1 {
                        assert!(w[0].b.distance(w[1].a) < 1e-3, "road {id}");
                    }
                }
                let ks: Vec<_> = segs.iter().map(|s| s.k).collect();
                assert!(
                    ks.windows(2).all(|w| w[1] == w[0] + 1),
                    "{} road {id} gap",
                    r.code
                );
            }
        }
    }

    // The Guil approach must start where the junction ends and end at the
    // Guro end of Guil's platforms, meeting the Gyeongin scenery there.
    #[test]
    fn guil_is_two_level_and_meets_the_gyeongin_axes() {
        for r in runs().into_iter().filter(|r| r.code == "K1") {
            let j = find(&r).unwrap();
            let g = j.guil.as_ref().unwrap();
            // Starts where the junction ends, on the cab's own road.
            assert!((j.t(g.rows[0][0]) - LAST).abs() < 0.01);
            for w in &g.rows {
                let p = row(w, g.active);
                assert!(p.distance(r.sample(w[0]).p) < 0.35, "{} at {}", r.dir, w[0]);
            }
            // Station: only the Incheon-bound local (index 0) is upstairs,
            // 8.8 m over the other three, in both directions.
            let guil = r.stops.iter().find(|s| s.code == "142").unwrap();
            let at = g
                .rows
                .iter()
                .min_by(|a, b| (a[0] - guil.d).abs().total_cmp(&(b[0] - guil.d).abs()))
                .unwrap();
            let y: Vec<f32> = (0..4).map(|k| row(at, k).y).collect();
            assert!((y[0] - y[1] - 8.8).abs() < 0.05, "{} {y:?}", r.dir);
            assert!((y[1] - y[2]).abs() < 0.05 && (y[2] - y[3]).abs() < 0.05);
            assert!(j.contains(guil.d));
            // Far end on the 5 m grid past +855 m, on the native axes at
            // one level: the other local at the route gap and the express
            // pair where k1_gyeongin draws it (sidingAt).
            let last = *g.rows.last().unwrap();
            assert!(last[0] % 5. == 0. && ((last[0] - guil.d) * r.dir as f32) >= 855.);
            let f = r.sample(last[0]);
            let s = r.gyeongin.as_ref().map_or(0., |y| y.siding(last[0]));
            assert!(s > 3., "G1 middle pair must continue at {}", last[0]);
            let native = [0., f.side * s, offset(f) - f.side * s, offset(f)];
            let mut xs: Vec<f32> = (0..4).map(|k| (row(&last, k) - f.p).dot(f.r)).collect();
            for k in 0..4 {
                let h = (row(&last, k) - f.p).dot(f.up);
                assert!(h.abs() < 0.05, "{} road {k} height {h}", r.dir);
            }
            let mut want = native.to_vec();
            xs.sort_by(f32::total_cmp);
            want.sort_by(f32::total_cmp);
            for (x, n) in xs.iter().zip(&want) {
                assert!((x - n).abs() < 0.05, "{} {xs:?} vs {want:?}", r.dir);
            }
            // The next native bay is outside this scenery.
            assert!(!j.contains(last[0] + r.dir as f32 * 2.5));
        }
    }

    // Nothing floats at cab height where the native pair would put the
    // other local: at Guil that road is 8.8 m lower and 20.4 m away.
    #[test]
    fn no_ties_float_beside_the_upper_guil_road() {
        let r = runs()
            .into_iter()
            .find(|r| r.code == "K1" && r.dir == 1)
            .unwrap();
        let guil = r.stops.iter().find(|s| s.code == "142").unwrap();
        let mut m = Mesh::default();
        crate::scenery::build(&mut m, &r, guil.d - 60., guil.d + 60., None);
        let f = r.sample(guil.d);
        let mate = offset(f);
        assert!(mate.abs() > 10.);
        let stray = m
            .vertices
            .iter()
            .map(|v| Vec3::from_array(v.position) - f.p)
            .filter(|p| p.dot(f.f).abs() < 40.)
            .filter(|p| p.dot(f.up).abs() < 0.4)
            .filter(|p| (p.dot(f.r) - mate).abs() < 1.4)
            .count();
        assert_eq!(stray, 0);
    }

    #[test]
    fn guil_signs_hang_under_the_canopy() {
        assert!(guil::SIGN + 2.89 + 0.45 < guil::ROOF);
        assert!(guil::SIGN + 2.89 - 0.45 > guil::FLOOR + 1.9);
        // Canopy posts stop at the soffit, not above the roof sheet.
        assert!(guil::FLOOR + guil::POST < guil::ROOF);
    }

    // The stream only changes the Guil window and eases back into the DEM
    // at its edges, so neither the cover cells nor the ground step there.
    #[test]
    fn anyangcheon_stays_in_its_window_and_blends_out() {
        let x = guil::anyang_x(7750.);
        assert_eq!(anyangcheon(x, 7750.), Some(true));
        assert_eq!(anyangcheon(x + 50., 7750.), Some(false));
        assert_eq!(anyangcheon(x + 120., 7750.), None);
        assert_eq!(anyangcheon(x, 7400.), None);
        assert_eq!(anyangcheon(0., 0.), None);
        for g in [9., 14., 25.] {
            assert!((anyangcheon_bed(x, 7750., g) - g.min(7.5)).abs() < 1e-4);
            for (dx, z) in [(113.99, 7750.), (0., 7750. + 315.99), (0., 7750. - 315.99)] {
                let near = anyangcheon_bed(guil::anyang_x(z) + dx, z, g);
                assert!((near - g).abs() < 0.01, "step at {dx} {z}: {near} vs {g}");
            }
            assert_eq!(anyangcheon_bed(x + 200., 7750., g), g);
        }
    }

    #[test]
    fn mask_covers_the_junction_but_not_the_city() {
        let r = runs().into_iter().next().unwrap();
        let j = find(&r).unwrap();
        let s = j.bays[100].iter().find(|s| s.id == 9).unwrap();
        assert!(replaces_yard(s.a.x, s.a.z));
        assert!(!replaces_yard(0., 0.));
    }
}
