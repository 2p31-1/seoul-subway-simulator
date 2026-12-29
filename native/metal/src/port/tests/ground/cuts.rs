//! 옹벽 사이로 지나는 구간을 한 방향으로 8 m마다 본다. 값은 모두 선로의 길이(m)다.
//! - bare: 옹벽이 뒤쪽 땅보다 3 m 넘게 높이 서 있다
//! - open: 땅이 옆의 구조물보다 1 m 넘게 높다. 벽이 있어야 할 자리다
//! - ledge: 땅을 비운 곳과 그려진 벽의 안쪽 면 사이에 땅이 0.3 m 넘게 남았다
//! - hole: 바깥 선로에서 5 m 넘게 떨어진 땅이, 거기 놓인 것(`Known`) 없이 비어 있다
//! - buried: 벽 안쪽에서 땅이 레일이나 열차 자리를 덮는다
//! - roads: 도로나 보도가 열차 자리로 들어온다(도로의 길이)
use super::{Built, Runs, land, lines};
use seoul_port::course::Course;
use seoul_port::material::Surfaces;
use seoul_port::scene::arex_west::arex_west_at;
use seoul_port::scene::byeongjeom_dive::trench;
use seoul_port::scene::cut_sides::{Sides, own_sides};
use seoul_port::scene::land::{Land, Surface};
use seoul_port::scene::other_lines::along;
use seoul_port::scene::pits::{Pit, pits};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::{SeoulLand, cut_rise};
use seoul_port::scene::stair_pit::outline;
use seoul_port::scene::stations::sindun::walled_cut;
use seoul_port::scene::subway_entrances::entrances;
use seoul_port::scene::underpass::wells;
use seoul_port::scene::way::{gap_at, outer_axis, track_section};
use seoul_port::scene::yard_joins::join_openings;
use seoul_port::seoul::map::own_decks;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const STEP: f64 = 8.;
const SIDES: [f64; 2] = [-1., 1.];

#[derive(Debug, Default)]
struct Found {
    walls: f64,
    bare: f64,
    open: f64,
    ledge: f64,
    hole: f64,
    buried: f64,
    roads: f64,
    /// Highest of the bare walls.
    most: f64,
}

fn most(of: impl IntoIterator<Item = f64>) -> f64 {
    of.into_iter().fold(f64::NEG_INFINITY, f64::max)
}

/// 옹벽 사이로 내려가는 옆 선로의 한 단면. 땅에서 잰다.
struct Strip {
    at: [f64; 2],
    way: [f64; 2],
    /// 단면에서 앞뒤로 이만큼까지.
    reach: f64,
    /// 선로마다, 또는 한 노반마다 두 옹벽의 바깥 면.
    walls: Vec<[f64; 2]>,
}
/// 옆 구조물이 놓이느라 땅을 비운 자리. 지하차도와 출구의 계단은 `seoul_land.rs`가 구멍을 낼 때 쓰는 네모 그대로이고, 옆 선로는 그
/// 옹벽까지다. 그보다 넓게 빈 땅은 그대로 hole이다.
#[derive(Default)]
struct Known {
    pits: Vec<Pit>,
    strips: Vec<Strip>,
}
impl Known {
    /// 옹벽의 바깥 면까지(way.rs, byeongjeom_dive.rs)와, 땅의 격자를 옹벽에 맞출 때 벽 뒤로 두는 틈(seoul_land.rs의 `fit_to_walls`).
    const WALL: f64 = 3.02;
    const LOOSE: f64 = 0.3;
    fn new(land: &SeoulLand) -> Self {
        let c = &land.course;
        let ramps = wells(&land.grade, &|x, z| land.ground(x, z));
        let stairs = entrances().filter_map(|e| Some(outline(e, land.dug_to(e)?)));
        let pits = ramps.into_iter().chain(stairs).map(Pit::over).collect();
        let out = Self::WALL + Self::LOOSE;
        // 병점 남쪽에서 경부선 밑을 지나는 서동탄 상행.
        let mut strips: Vec<Strip> = trench(c).iter().map(|p| Strip { at: [p.x, p.z], way: [p.dx, p.dz], reach: 4.5, walls: vec![[-out, out]] }).collect();
        // 제 연선을 스스로 짓는 옆 노선. 금정의 범계 쪽에서 4호선의 두 선로는 1호선의 양옆에서 저마다 옹벽 사이로 내려간다.
        for (o, [u, v]) in along(c).iter().flat_map(|row| row.spans.iter().map(move |[_, there]| (&row.course, *there))) {
            let platform = |d: f64| o.stations.iter().any(|s| (s.d - d).abs() < s.half + 12.);
            let walled = |d: f64| d > 0. && d < o.length && !o.tunnel(d) && cut_rise(o, d) > 0.8 && !platform(d) && own_sides(o, d) != Some(Sides::Open);
            let from = u.min(v) - 48.;
            for d in (0..).map(|i| from + f64::from(i) * 4.).take_while(|d| *d <= u.max(v) + 48.) {
                if d <= 0. || d >= o.length || o.tunnel(d) || ![-48., -24., 0., 24., 48.].iter().any(|e| walled(d + e)) {
                    continue;
                }
                let (p, sign) = (o.frame(d), o.layout_sign(d));
                let beds = if own_decks(o, d) { vec![[0.; 2], [gap_at(o, d); 2]] } else { vec![SIDES.map(|e| outer_axis(o, d, e))] };
                let wall = |[l, r]: [f64; 2]| {
                    let [l, r] = [l - out, r + out].map(|x| p.onto(x * sign));
                    [l.min(r), l.max(r)]
                };
                strips.push(Strip { at: [p.x, p.z], way: [p.dx, p.dz], reach: 2.5, walls: beds.into_iter().map(wall).collect() });
            }
        }
        Self { pits, strips }
    }
    fn holds(&self, x: f64, z: f64) -> bool {
        let between = |s: &Strip| {
            let ([dx, dz], [u, v]) = (s.way, [x - s.at[0], z - s.at[1]]);
            let across = v * dx - u * dz;
            (u * dx + v * dz).abs() <= s.reach && s.walls.iter().any(|[l, r]| (*l..=*r).contains(&across))
        };
        self.pits.iter().any(|pit| pit.holds(x, z)) || self.strips.iter().any(between)
    }
}

fn walls(c: &Arc<Course>, land: &SeoulLand, seen: &mut HashSet<(i64, i64)>, out: &mut Found, runs: &mut Runs) {
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    // The land also opens over the stairs and halls of stations.
    let stairs = pits(c, |x, z| land.ground(x, z));
    let known = Known::new(land);
    let mut section: Option<(f64, Built)> = None;
    let mut note = |kind, d, size| runs.note(kind, d, size, STEP * 3.);
    for d in (0..).map(|i| f64::from(i) * STEP).take_while(|d| *d < c.length) {
        if c.tunnel(d) || c.track.water.iter().flatten().any(|[a, b]| d > a - 10. && d < b + 10.) {
            continue;
        }
        let (p, sign, top) = (c.frame(d), c.layout_sign(d), cut_rise(c, d));
        let at = |across: f64| {
            let x = p.onto(across * sign);
            (p.x - p.dz * x, p.z + p.dx * x)
        };
        let open = |across: f64| {
            let (x, z) = at(across);
            land.surface.open(x, z) && !stairs.iter().any(|pit| pit.holds(x, z))
        };
        let level = |across: f64| {
            let (x, z) = at(across);
            land.ground(x, z) - p.y
        };
        let bare = |across: f64| {
            let (x, z) = at(across);
            open(across) && !known.holds(x, z)
        };
        if SIDES.iter().any(|e| [5., 7., 9.].iter().any(|w| bare(outer_axis(c, d, *e) + e * w))) {
            out.hole += STEP;
            note("hole", d, 1.);
        }
        if top < 0.8 || walled_cut(c, d).is_some() || c.line.code.starts_with("K1") && c.before(d).stop.code == "139" {
            continue;
        }
        // The same railway belongs to several routes.
        if !seen.insert(((p.x / 12.).round() as i64, (p.z / 12.).round() as i64)) {
            continue;
        }
        let from = (d / 60.).floor() * 60.;
        if section.as_ref().is_none_or(|s| s.0 != from) {
            section = Some((from, Built::new(&track_section(c, &kit, from, c.length.min(from + 60.)).model)));
        }
        // Walls are rows of 4 m boxes, which part by a hair on the outside of
        // a bend. Look between their joints.
        let built = section.as_ref().unwrap().1.at(c, d + 1.);
        let loose = most(SIDES.map(|e| {
            let x = outer_axis(c, d, e) * e;
            let earth = level(e * (x + 4.5));
            if earth < 1. {
                return 0.;
            }
            let beside = built.iter().filter(|s| {
                let (l, r) = if e > 0. { (s[0][0], s[1][0]) } else { (-s[1][0], -s[0][0]) };
                r > x + 1.6 && l < x + 4.5
            });
            earth - most(beside.map(|s| s[0][1].max(s[1][1]))).max(-1.)
        }));
        if loose > 1. {
            out.open += STEP;
            note("open", d, loose);
        }
        let strip = most(SIDES.map(|e| {
            if !join_openings(c, d, d + 0.01, e).is_empty() {
                return 0.;
            }
            let x = outer_axis(c, d, e) * e;
            // Low bases lie before the wall; ask at half a metre and up.
            let faces = built.iter().filter(|s| s[0][1].max(s[1][1]) > 1.);
            let faces = faces.map(|s| if e > 0. { s[0][0] } else { -s[1][0] }).filter(|l| *l > x + 1.6 && *l < x + 4.5);
            let face = faces.fold(f64::INFINITY, f64::min);
            if face.is_infinite() || open(e * (face - 0.12)) { 0. } else { level(e * (face - 0.12)) }
        }));
        if strip > 0.3 {
            out.ledge += STEP;
            note("ledge", d, strip);
        }
        if arex_west_at(c, d) {
            continue;
        }
        out.walls += STEP;
        let back = most(SIDES.map(|e| {
            let joined = !join_openings(c, d, d + 0.01, e).is_empty();
            if joined { 0. } else { top - level(outer_axis(c, d, e) + e * 4.5) }
        }));
        if back > 3. {
            out.bare += STEP;
            out.most = out.most.max(back);
            note("bare", d, back);
        }
        let gap = gap_at(c, d);
        let deep = most([-1.5, 0., 1.5, gap - 1.5, gap, gap + 1.5].map(|q| {
            let ground = level(q);
            if ground > -0.3 && ground < 5. && !open(q) { ground } else { -1. }
        }));
        if deep > -1. {
            out.buried += STEP;
            note("buried", d, deep);
        }
    }
}

/// 옹벽 없이 트인 곳으로 적힌 줄. 땅을 낮추었어도 길은 본다.
fn listed_open(c: &Course, d: f64) -> bool {
    matches!(own_sides(c, d), Some(Sides::Open))
}

/// 땅이 레일보다 0.8 m 넘게 높던 곳. 트인 줄로 땅을 낮춘 앞뒤도 들어간다.
fn dug(c: &Course, d: f64) -> bool {
    cut_rise(c, d).max(c.surface_level(d) - c.frame(d).y) >= 0.8 || listed_open(c, d)
}

fn streets(c: &Course, land: &SeoulLand, seen: fn(&Course, f64) -> bool, out: &mut Found, runs: &mut Runs) {
    let mut near: HashMap<(i32, i32), Vec<f64>> = HashMap::new();
    let mut tiles = vec![];
    let cell = |x: f64, z: f64, size: f64| ((x / size).floor() as i32, (z / size).floor() as i32);
    let around = |(i, j): (i32, i32)| (i - 1..=i + 1).flat_map(move |i| (j - 1..=j + 1).map(move |j| (i, j)));
    for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length) {
        if c.tunnel(d) || !seen(c, d) {
            continue;
        }
        let p = c.frame(d);
        near.entry(cell(p.x, p.z, 16.)).or_default().push(d);
        for tile in around(cell(p.x, p.z, 250.)) {
            if !tiles.contains(&tile) {
                tiles.push(tile);
            }
        }
    }
    let inside = |x: f64, z: f64, y: f64| {
        around(cell(x, z, 16.)).filter_map(|k| near.get(&k)).flatten().find_map(|&d| {
            let p = c.frame(d);
            if ((x - p.x) * p.dx + (z - p.z) * p.dz).abs() > 2.1 || y < p.y + 0.4 || y > p.y + 4.5 {
                return None;
            }
            let across = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
            let way = outer_axis(c, d, -1.) - 1.7..outer_axis(c, d, 1.) + 1.7;
            way.contains(&across).then_some((d, y - p.y))
        })
    };
    for id in tiles.into_iter().flat_map(|tile| land.roads.corrected(tile)) {
        let (r, length) = (&land.roads[id], land.roads[id].length());
        if length < 1. {
            continue;
        }
        let grade = land.grade.profile(id);
        // 폭이 6 m에 못 미치는 길에는 보도를 깔지 않는다(seoul_roads.rs).
        let pavement = if r.bridge || r.freeway || r.width < 6. { 0. } else if r.width >= 10. { 2.56 } else { 1.64 };
        let (dx, dz, reach) = ((r.u - r.x) / length, (r.v - r.z) / length, r.width / 2. + pavement);
        let count = (length / 4.).ceil();
        for i in 0..count as usize {
            let t = (i as f64 + 0.5) / count;
            let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, grade.a + (grade.b - grade.a) * t);
            let hit = [-1., -0.5, 0., 0.5, 1.].iter().find_map(|e| inside(x - dz * reach * e, z + dx * reach * e, y));
            if let Some((d, height)) = hit {
                out.roads += length / count;
                runs.note("roads", d, height, 0.);
            }
        }
    }
}

/// `Known`은 구조물이 놓인 자리만 뺀다. 그 네모나 옹벽보다 넓게 빈 땅은 여전히 hole이다.
#[test]
fn only_the_ground_of_a_known_structure_is_no_hole() {
    let known = Known {
        pits: vec![Pit::over([[0., 0.], [4., 0.], [4., 10.], [0., 10.]])],
        strips: vec![Strip { at: [40., 0.], way: [1., 0.], reach: 2.5, walls: vec![[-3.32, 3.32], [20., 26.64]] }],
    };
    for [x, z] in [[2., 5.], [3.9, 9.9], [40., 0.], [42., 3.2], [38., -3.2], [40., 23.]] {
        assert!(known.holds(x, z), "{x} {z}");
    }
    // 네모의 바로 밖, 두 옹벽의 바로 뒤, 두 노반의 사이, 단면의 앞.
    for [x, z] in [[4.2, 5.], [2., 10.2], [40., 3.6], [40., -3.6], [40., 12.], [40., 27.], [43., 0.]] {
        assert!(!known.holds(x, z), "{x} {z}");
    }
    assert!(!Known::default().holds(2., 5.));
}

// 남위례와 검바위에서는 옹벽이 땅보다 18 m, 10 m 높게 서 있었다.
#[test]
fn walls_of_open_cuts_end_near_the_land_and_hold_no_earth_or_street_inside() {
    let mut seen = HashSet::new();
    let (mut failed, mut looked) = (vec![], 0.);
    for key in lines(&["K1", "K1S", "K1G", "K2", "K4", "K7", "K8", "Kb", "Ke"]) {
        let (c, land) = land(&key, 1.);
        let (mut out, mut runs) = (Found::default(), Runs::default());
        walls(&c, &land, &mut seen, &mut out, &mut runs);
        streets(&c, &land, dug, &mut out, &mut runs);
        println!("{key} {out:.1?}");
        runs.print(&key, &c, STEP);
        looked += out.walls;
        // One sample behind Dangsan stands in the open.
        let ledge = if key == "K8" { 0. } else { 56. };
        // The bank of the Han at Oksu, and the hills of Line 1.
        let most = if key.starts_with("K1") { 9. } else if key.starts_with("K3") { 12.6 } else { 6. };
        // The wide cutting made for Eungbong, and the hill of the campus by
        // Wangsimni, which has a shape of its own.
        let hole = if key.starts_with("Kc") { 312. } else if key == "K2" { 200. } else { 0. };
        let good = out.buried == 0. && out.roads < 0.5 && out.open <= 8. && out.ledge <= ledge && out.hole <= hole && out.most < most;
        if !good {
            failed.push(key);
        }
    }
    assert!(looked > 0., "no open cut");
    assert!(failed.is_empty(), "{failed:?}");
}

// 위의 시험이 돌지 않는 노선도 트인 줄만은 본다.
#[test]
fn no_street_crosses_the_trains_on_the_open_rows() {
    let mut failed = vec![];
    for key in lines(&["K1", "K1D", "Kd", "Kc", "Kf", "KfG", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let open = (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length).filter(|d| listed_open(&c, *d)).count();
        let (mut out, mut runs) = (Found::default(), Runs::default());
        streets(&c, &land, listed_open, &mut out, &mut runs);
        println!("{key} {:.0} m open, {:.1} m of streets", open as f64 * 4., out.roads);
        runs.print(&key, &c, STEP);
        if open == 0 || out.roads >= 0.5 {
            failed.push(key);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
