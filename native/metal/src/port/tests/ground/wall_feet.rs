//! 옹벽의 앞면과 선로 사이로 땅이 드러나는 자리를 찾는다. 땅을 비우는 구멍은 32 m마다의 꼭짓점에서 정해지므로, 구멍의
//! 가장자리가 옹벽 앞으로 들어오면 풀밭이 벽을 띠처럼 가로지른다. 인천대공원 남쪽에서 그랬다.
//! `ground_walls.rs`가 세우는 벽만 본다. 표에서 오는 벽(`verge.rs`)은 `cuts.rs`의 ledge가 본다.
//! 노선 하나: `PLACES=K4 cargo test --release -p seoul-port --test ground wall_feet::no_wall -- --nocapture`
use super::{Built, FILES, Runs, Slice, land, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::ground_walls::{foot, stands};
use seoul_port::scene::land::Surface;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::way::{track_section, walls_elsewhere};
use seoul_port::seoul::map::own_decks;
use std::collections::BTreeMap;
use std::sync::Arc;

const STEP: f64 = 12.;
/// 벽의 조각은 4 m마다 이어지므로 이음매를 비켜 잰다.
const OFF_JOINT: f64 = 1.;
const SECTION: f64 = 60.;
/// 앞면에서 선로 쪽으로 이만큼씩 들어온 자리를 본다. 첫째는 `cuts.rs`의 ledge와 같다.
const BEFORE: [f64; 3] = [0.12, 0.4, 0.8];
/// 이보다 낮은 면은 도상이나 배수로이고, 그 밑의 땅은 보이지 않는다.
const FLOOR: f64 = 0.3;

/// 그려진 벽의 앞면이 선로에서 떨어진 거리와 벽 밑의 높이. `at`은 벽 가운데의 거리다.
fn face(walls: &[Slice], side: f64, at: f64) -> Option<[f64; 2]> {
    let near = |s: &&Slice| s.iter().all(|p| (-0.6..0.6).contains(&(p[0] * side - at)));
    // 도상 판의 옆면은 레일보다 0.35 m 밑에서 끝난다.
    let upright = |s: &&Slice| (s[0][1] - s[1][1]).abs() > 0.3 && s[0][1].max(s[1][1]) > -0.3;
    let own = || walls.iter().filter(near).filter(upright).flatten();
    let least = own().map(|p| p[0] * side).fold(f64::INFINITY, f64::min);
    let low = own().map(|p| p[1]).fold(f64::INFINITY, f64::min);
    least.is_finite().then_some([least, low])
}
/// `x`에서 높이 `up`인 땅을 덮는 바닥이 있는가.
fn covered(built: &[Slice], x: f64, up: f64) -> bool {
    built.iter().filter(|[p, q]| p[0] <= x && q[0] >= x && q[0] - p[0] > 1e-6).any(|[p, q]| {
        let y = p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]);
        y >= up && y < FLOOR
    })
}
/// 벽을 잰 자리의 수, 벽이 서야 하는데 그려진 것을 찾지 못한 자리의 수와 그 구간, 벽 앞에 드러난 땅.
/// 벽을 다른 데서 짓거나 짓지 않는 자리는 못 찾은 수에 넣지 않고 까닭마다 세어 적는다.
fn look(c: &Arc<Course>, land: &SeoulLand) -> (usize, usize, Runs, Runs) {
    let mut elsewhere: BTreeMap<&str, usize> = BTreeMap::new();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (mut looked, mut lost) = (0, 0);
    let (mut gone, mut runs) = (Runs::default(), Runs::default());
    let mut section: Option<(f64, Built, Built)> = None;
    for d in (0..).map(|i| f64::from(i) * STEP + OFF_JOINT).take_while(|d| *d < c.length) {
        if c.tunnel(d) {
            continue;
        }
        let apart = own_decks(c, d);
        let sides = [(0, -1.), (0, 1.), (1, -1.), (1, 1.)].into_iter().filter(|(bed, side)| (*bed == 0 || apart) && stands(c, d, *bed, *side));
        let sides: Vec<(usize, f64)> = sides.collect();
        if sides.is_empty() {
            continue;
        }
        let from = (d / SECTION).floor() * SECTION;
        if section.as_ref().is_none_or(|s| s.0 != from) {
            let model = track_section(c, &kit, from, c.length.min(from + SECTION)).model;
            section = Some((from, Built::of(&model, |m| m == Mat::CEMENT || m == Mat::COLUMN), Built::new(&model)));
        }
        let (_, walls, all) = section.as_ref().unwrap();
        let (walls, all) = (walls.at(c, d), all.at(c, d));
        let (p, sign) = (c.frame(d), c.layout_sign(d));
        for (bed, side) in sides {
            let Some([front, low]) = face(&walls, side, foot(c, d, bed, apart, side) * side) else {
                if let Some(why) = walls_elsewhere(c, d) {
                    *elsewhere.entry(why).or_default() += 1;
                    continue;
                }
                lost += 1;
                gone.note(if side < 0. { "왼쪽 벽을 못 찾음" } else { "오른쪽 벽을 못 찾음" }, d, 0., STEP * 1.5);
                continue;
            };
            looked += 1;
            let bare = BEFORE.iter().filter_map(|out| {
                let x = side * (front - out);
                let across = p.onto(x * sign);
                let (u, v) = (p.x - p.dz * across, p.z + p.dx * across);
                let up = land.ground(u, v) - p.y;
                (up > low && !land.surface.open(u, v) && !covered(&all, x, up)).then_some(up - low)
            });
            if let Some(most) = bare.reduce(f64::max) {
                runs.note(if side < 0. { "왼쪽 벽 앞의 땅" } else { "오른쪽 벽 앞의 땅" }, d, most, STEP * 1.5);
            }
        }
    }
    if !elsewhere.is_empty() {
        println!("  {} 벽을 여기서 짓지 않는 자리 {elsewhere:?}", c.line.code);
    }
    (looked, lost, gone, runs)
}
/// 벽을 잰 자리와 못 찾은 자리의 수, 걸린 구간의 수. 구간마다 역과 거리, 벽 밑에서 잰 높이를 적는다.
fn count(key: &str) -> [usize; 3] {
    let (c, land) = land(key, 1.);
    let (looked, lost, gone, runs) = look(&c, &land);
    println!("{key}: 벽 {looked}곳을 재고 {lost}곳은 찾지 못함, 땅이 드러난 구간 {}", runs.0.len());
    gone.list(key, &c, STEP);
    runs.list(key, &c, STEP);
    [looked, lost, runs.0.len()]
}

#[test]
fn incheon_two_shows_no_land_before_its_walls() {
    let [looked, lost, bare] = count("Kb");
    assert!(looked > 0 && lost == 0, "벽을 {looked}곳에서 쟀고 {lost}곳에서 찾지 못함");
    assert_eq!(bare, 0, "옹벽 앞에 땅이 드러남");
}

/// 옹벽이 서는 모든 노선. `PLACES`로 나눠 부른다.
#[test]
fn no_wall_shows_land_before_its_face() {
    let every: Vec<&str> = FILES.net.iter().map(|l| l.code.as_str()).collect();
    let (mut bad, mut all, mut missing) = (vec![], 0, 0);
    for key in lines(&every) {
        let [looked, lost, bare] = count(&key);
        all += looked;
        missing += lost;
        if bare > 0 {
            bad.push(format!("{key} {bare}"));
        }
    }
    println!("모두: 벽 {all}곳을 재고 {missing}곳은 찾지 못함");
    // 벽이 없는 노선만 `PLACES`로 부르면 잴 것이 없다.
    assert!(all > 0 || std::env::var_os("PLACES").is_some(), "벽을 하나도 재지 못함");
    assert_eq!(missing, 0, "서야 할 옹벽이 그려지지 않음");
    assert!(bad.is_empty(), "옹벽 앞에 땅이 드러난 노선과 구간의 수: {bad:?}");
}
