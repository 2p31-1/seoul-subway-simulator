//! 철길 밑 지하차도: 길과 차의 자리에 땅이 끼지 않는지, 내려가는 비탈이 너무 가파르지 않은지,
//! 옹벽이 땅과 만나는 곳에서 끝나는지 본다.
use super::wells::height;
use super::{Built, land, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Cell, Land, SideTrack, Surface};
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_network::{RoadId, RoadKind};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::subway_entrances::Entry;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const TILE: f64 = 4096.;
/// 모든 운행. 양평의 지하차도에서 장면을 만들다 멈춘 것을 놓친 적이 있어 노선을 고르지 않는다.
const ALL: &[&str] = &["K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D", "K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "KcS", "KcN", "KcD", "Kd", "Ke", "Kf", "KfG", "Kg", "Kh", "Ki", "Kj", "KjD", "Kp", "Kk", "Kl", "Km", "Kn", "Ko", "KoS"];

/// 둘레의 땅에서는 얕아도 선로의 둑을 지나는 굴에는 지붕과 어귀가 있고, 땅 위에 놓인 그 앞뒤의 길에는 옹벽이 없다. 고가와 다리
/// 밑의 굴은 땅 위의 길로 남는다.
#[test]
fn shallow_bores_through_the_bank_are_roofed() {
    /// 신도림과 구로 사이 공원로의 줄기와, 선로의 두 옆에서 땅 위로 이어지는 자리.
    const GONGWON: f64 = 900079.;
    const OPEN: [[f64; 2]; 2] = [[-8131., 6634.], [-8080.8, 6703.3]];
    /// 다리와 고가 밑의 굴: 노선, 줄기.
    const BELOW_DECKS: [(&str, f64); 2] = [("K1", 900057.), ("K2", 900062.)];
    fn all(land: &seoul_port::scene::seoul_land::SeoulLand, salt: f64) -> Vec<RoadId> {
        let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        ids.filter(|id| land.roads[*id].salt == salt).collect()
    }
    for key in lines(&["K1", "K1S", "K1D", "K1G", "K2", "K2D"]) {
        for dir in [1., -1.] {
            let (_, land) = land(&key, dir);
            let grade = &land.grade;
            // 신정지선은 땅 위로 나온 데가 1 km쯤 떨어져 이 길의 높이를 풀지 않는다. 거기서는 나눈 토막만 본다.
            let solved = key != "K2D";
            let bores = seoul_port::scene::underpass::bores(grade, &|x, z| seoul_port::scene::land::Surface::ground(&land.surface, x, z));
            let mut under = 0;
            for id in all(&land, GONGWON) {
                let r = &land.roads[id];
                let bored = matches!(r.kind, RoadKind::Under { .. });
                assert_eq!(grade.known(id).is_some(), solved, "{key} {dir}: ({:.0}, {:.0})의 높이", r.x, r.z);
                assert_eq!(grade.trenches.contains_key(&id), bored && solved, "{key} {dir}: ({:.0}, {:.0})", r.x, r.z);
                if !bored {
                    continue;
                }
                under += 1;
                if !solved {
                    continue;
                }
                let g = grade.profile(id);
                for t in [0.05, 0.5, 0.95] {
                    let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, g.a + (g.b - g.a) * t);
                    let roof = bores.iter().map(|b| b.near(x, z)).find(|(gap, roof)| *gap < 0. && roof.is_some()).and_then(|(_, roof)| roof);
                    let roof = roof.unwrap_or_else(|| panic!("{key} {dir}: ({x:.0}, {z:.0})에 지붕이 없음"));
                    println!("{key} {dir}: ({x:.0}, {z:.0}) 도로 {y:.2}, 지붕 {roof:.2}, 땅 {:.2}", (grade.ground)(x, z));
                    assert!((4.4..5.2).contains(&(roof - y)), "{key} {dir}: 지붕이 도로에서 {:.2} m", roof - y);
                }
            }
            assert_eq!(under, 2, "{key} {dir}");
            for [x, z] in OPEN {
                assert!(bores.iter().all(|b| b.near(x, z).0 > 0.), "{key} {dir}: ({x:.0}, {z:.0})에 쓸데없는 옹벽");
            }
        }
    }
    for (key, salt) in BELOW_DECKS {
        for key in lines(&[key]).iter().filter(|k| *k == key) {
            let (_, land) = land(key, 1.);
            let ids = all(&land, salt);
            assert!(!ids.is_empty(), "{key} {salt}");
            assert!(ids.iter().all(|id| !land.grade.trenches.contains_key(id)), "{key}: 다리 밑의 길 {salt}에 옹벽이 섬");
        }
    }
}

/// 달리는 선로에서 먼 구내의 측선은 둘레의 땅까지 내려온다. 얕은 굴의 지붕이 그 선로 위로 솟지 않는다.
#[test]
fn shallow_roofs_stay_below_the_side_tracks() {
    /// 측선이 달리는 선로에서 23 m 넘게 떨어져 지나는 굴: 노선, 줄기.
    const YARDS: [(&str, f64); 6] = [("K1", 900013.), ("K1", 900044.), ("Kc", 900013.), ("Kc", 900044.), ("Kc", 900176.), ("Kf", 900031.)];
    let mut failed = vec![];
    for (key, salt) in YARDS {
        for key in lines(&[key]).iter().filter(|k| *k == key) {
            let (_, land) = land(key, 1.);
            let grade = &land.grade;
            let bores = seoul_port::scene::underpass::bores(grade, &|x, z| seoul_port::scene::land::Surface::ground(&land.surface, x, z));
            let mut roofed = 0;
            for r in land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()).map(|id| &land.roads[id]).filter(|r| r.salt == salt) {
                let (n, turn) = ((r.length() / 4.).ceil().max(1.) as usize, -(r.u - r.x).atan2(r.v - r.z));
                for t in (0..n).map(|i| (i as f64 + 0.5) / n as f64) {
                    let (x, z) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t);
                    // 하늘이 열린 칸에 옆 칸의 둥근 끝이 걸치므로 가장 깊이 든 것을 본다.
                    let deepest = bores.iter().map(|b| b.near(x, z)).filter(|(gap, _)| *gap < 0.).min_by(|a, b| a.0.total_cmp(&b.0));
                    let Some(roof) = deepest.and_then(|(_, roof)| roof) else { continue };
                    roofed += 1;
                    let bed = grade.tracks.below(x, z, r.width, 0., turn);
                    if bed != f64::NEG_INFINITY && bed < roof - 0.31 {
                        failed.push(format!("{key} {salt} ({x:.0}, {z:.0}): 지붕 {roof:.2}, 측선의 노반 {bed:.2}"));
                    }
                }
            }
            println!("{key} {salt}: 지붕이 있는 칸 {roofed}");
            assert!(roofed > 0 || key != "K1", "{key} {salt}: 달리는 선로 밑에 지붕이 없음");
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 용산 구내의 둑 밑을 지나는 새창로의 두 굴은 달리는 선로가 건너는 데마다 지붕 밑으로 뚫려 있다. 본선에서 45 m 넘게 떨어진 선로를
/// 둑으로 보지 않아 굴이 통째로 땅 위의 길로 남았고, 자갈 비탈이 차도를 막았다. 차도를 가로지르는 것은
/// `nothing_stands_across_the_roads_in_the_bores`가 본다.
#[test]
fn saechang_ro_is_open_below_the_yard_of_yongsan() {
    use seoul_port::scene::underpass::{bores, headroom};
    const TUBES: [f64; 2] = [900013., 900044.];
    let mut failed = vec![];
    for key in lines(&["K1", "K1S", "K1D", "Kc"]) {
        for dir in [1., -1.] {
            let (_, land) = land(&key, dir);
            let grade = &land.grade;
            let bores = bores(grade, &|x, z| Surface::ground(&land.surface, x, z));
            for salt in TUBES {
                let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
                let (mut under, mut shut) = (0, vec![]);
                for id in ids.filter(|id| land.roads[*id].salt == salt) {
                    let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
                    let (n, turn) = (r.length().ceil().max(1.) as usize, -(r.u - r.x).atan2(r.v - r.z));
                    for t in (0..n).map(|i| (i as f64 + 0.5) / n as f64) {
                        let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, g.a + (g.b - g.a) * t);
                        if (grade.clearance)(x, z, r.width, 0., turn) == f64::NEG_INFINITY {
                            continue;
                        }
                        under += 1;
                        let deepest = bores.iter().map(|b| b.near(x, z)).filter(|(gap, _)| *gap < 0.).min_by(|a, b| a.0.total_cmp(&b.0));
                        let roof = deepest.and_then(|(_, roof)| roof);
                        if roof.is_none_or(|roof| roof - y <= headroom(r)) {
                            shut.push((x, z, y, roof));
                        }
                    }
                }
                println!("{key} {dir:+} {salt}: 달리는 선로 밑의 자리 {under}, 막힌 자리 {}", shut.len());
                if under == 0 {
                    failed.push(format!("{key} {dir:+} {salt}: 달리는 선로 밑의 자리를 찾지 못함"));
                }
                if let Some((x, z, y, roof)) = shut.first() {
                    failed.push(format!("{key} {dir:+} {salt} ({x:.0}, {z:.0}): 도로 {y:.2}, 지붕 {roof:.2?}, 모두 {}/{under}곳", shut.len()));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 승강장이 위까지 뻗은 배방의 한내로에도 지붕과 어귀가 있다. 땅 위의 길로 두었을 때는 옹벽에 네모난 구멍만 났다.
#[test]
fn the_bores_below_the_platforms_of_baebang_are_roofed() {
    for key in lines(&["K1S"]).iter().filter(|k| *k == "K1S") {
        let (_, land) = land(key, 1.);
        let bores = seoul_port::scene::underpass::bores(&land.grade, &|x, z| Surface::ground(&land.surface, x, z));
        for salt in [900128., 900155.] {
            let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
            let mut roofed = 0;
            for r in ids.map(|id| &land.roads[id]).filter(|r| r.salt == salt) {
                roofed += (1..20).map(|i| f64::from(i) / 20.).filter(|t| bores.iter().any(|b| b.roofs(r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t))).count();
            }
            println!("{key} {salt}: 지붕 밑의 자리 {roofed}");
            assert!(roofed > 0, "{key} {salt}: 지붕이 없음");
        }
    }
}

/// 월롱 구내의 둑은 도감로의 서쪽 어귀 뒤에서 끝난다. 지붕까지 내린 비탈의 판이 어귀의 앞으로 튀어나왔다.
#[test]
fn the_bank_ends_behind_the_mouths_of_dogam() {
    use seoul_port::scene::ballast::{ballast, shoulder_stone};
    use seoul_port::scene::rail_ground::project;
    use seoul_port::scene::way::track_section;
    /// 굴의 줄기와 지도에서 서쪽 어귀의 자리.
    const WEST: [(f64, [f64; 2]); 2] = [(900198., [-16344., -25789.]), (900199., [-16347., -25779.])];
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    for key in lines(&["Kc"]).iter().filter(|k| *k == "Kc") {
        let (c, land) = land(key, 1.);
        let stones = [Mat::STONE, Mat::CEMENT, ballast(&kit), shoulder_stone(&kit, 0).0];
        let mut failed = vec![];
        for (salt, [x, z]) in WEST {
            let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
            // 어귀에 닿은 토막과 그 방향.
            let near = |p: [f64; 2]| (p[0] - x).hypot(p[1] - z) < 3.;
            let mouth = ids.filter(|id| land.roads[*id].salt == salt).find_map(|id| {
                let (r, g) = (&land.roads[id], land.grade.known(id)?);
                let ends = [([r.x, r.z], [r.u, r.v], g.a), ([r.u, r.v], [r.x, r.z], g.b)];
                ends.into_iter().find(|e| near(e.0))
            });
            let ([x, z], [u, v], y) = mouth.unwrap_or_else(|| panic!("{key} {salt}: 어귀를 찾지 못함"));
            let l = (x - u).hypot(z - v);
            let (dx, dz) = ((x - u) / l, (z - v) / l);
            let d = project(&c, x, z).expect("어귀 옆의 선로");
            let walls: Vec<[[f64; 3]; 3]> = Built::of(&track_section(&c, &kit, d - 20., d + 20.).model, |m| stones.contains(&m)).0.into_iter().map(|t| t.map(|p| p.map(f64::from))).collect();
            assert!(!walls.is_empty());
            for out in [0.5, 1., 2., 3., 4., 5.] {
                for q in [-3., -1.5, 0., 1.5, 3.] {
                    let (px, pz) = (x + dx * out - dz * q, z + dz * out + dx * q);
                    // 굴의 앞은 하늘이 열려 있다.
                    if walls.iter().any(|t| hits(t, [px, y + 0.3, pz], [px, y + 7., pz])) {
                        failed.push(format!("{key} {salt} 어귀에서 {out} m 앞, 옆 {q} m"));
                    }
                }
            }
        }
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }
}

/// 실제의 땅과 같지만 온 땅이 비었다고 답한다. `sunk`가 참이면 그것이 모두 지하차도라고도 답한다.
struct Emptied {
    land: Arc<SeoulLand>,
    sunk: bool,
}
impl Surface for Emptied {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.land.ground(x, z)
    }
    fn uncut(&self, x: f64, z: f64) -> f64 {
        self.land.uncut(x, z)
    }
    fn leveled(&self, i: i32, j: i32) -> Option<f64> {
        self.land.leveled(i, j)
    }
}
impl Land for Emptied {
    fn road_base(&self, x: f64, z: f64) -> f64 {
        self.land.road_base(x, z)
    }
    fn water(&self, x: f64, z: f64) -> bool {
        self.land.water(x, z)
    }
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
        Land::on_track(&*self.land, x, z, w, l, angle)
    }
    fn planting_clear(&self, x: f64, z: f64, width: f64) -> bool {
        Land::planting_clear(&*self.land, x, z, width)
    }
    fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
        Land::rail_pier_clear(&*self.land, x, z, radius, ignore_paths)
    }
    fn roof_at(&self, x: f64, z: f64) -> f64 {
        self.land.roof_at(x, z)
    }
    fn paving(&self, x: f64, z: f64) -> f64 {
        self.land.paving(x, z)
    }
    fn rounded_off(&self, x: f64, z: f64) -> bool {
        self.land.rounded_off(x, z)
    }
    fn covering(&self, x: f64, z: f64) -> f64 {
        self.land.covering(x, z)
    }
    fn tactile(&self, x: f64, z: f64, radius: f64) -> bool {
        self.land.tactile(x, z, radius)
    }
    fn dug_to(&self, e: &Entry) -> Option<f64> {
        self.land.dug_to(e)
    }
    fn hollow(&self, _: f64, _: f64) -> bool {
        true
    }
    fn sunken(&self, x: f64, z: f64) -> bool {
        self.sunk || self.land.sunken(x, z)
    }
    fn pavement_edges(&self, area: [f64; 4]) -> Vec<SideTrack> {
        self.land.pavement_edges(area)
    }
    fn background_tracks(&self, cell: Cell) -> Vec<SideTrack> {
        Land::background_tracks(&*self.land, cell)
    }
    fn background_towers(&self, cell: Cell) -> &[[f64; 6]] {
        Land::background_towers(&*self.land, cell)
    }
}

/// 두 차도 사이의 흙은 지하차도로 내려가는 길 위에서만 빠진다. 평택지제 남쪽에서는 내려가는 길이 흙에 묻혔고, 땅이 빈 자리를
/// 모두 거르면 얕은 굴의 위와 굴 어귀에서도 흙이 빠진다.
#[test]
fn medians_leave_out_only_the_ways_down() {
    /// 평택지제 남쪽에서 두 큰길 사이로 내려가는 길.
    const DOWN: [f64; 2] = [8466., 61640.];
    super::road_features();
    let (course, land) = land("K1S", 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let cells: Vec<Cell> = (32..=34).flat_map(|i| (245..=247).map(move |j| (i, j))).collect();
    let streets = Streets { roads: land.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let cement = |on: Arc<dyn Land>| {
        let source = StreetSource { course: course.clone(), kit: kit.clone(), land: on, clearance: clearance.clone(), grade: land.grade.clone() };
        let mut out = vec![];
        for cell in &cells {
            let mut grove = Batch::new(&course, &kit, "");
            grove.streets = Some(streets.check());
            out.extend(Built::of(&RoadTile::new(&source, &grove, *cell, &streets).street, |m| m == Mat::CEMENT).0);
        }
        out
    };
    let real = cement(land.clone());
    let emptied = cement(Arc::new(Emptied { land: land.clone(), sunk: false }));
    let sunk = cement(Arc::new(Emptied { land: land.clone(), sunk: true }));
    println!("시멘트의 세모: 실제 {}, 온 땅이 빔 {}, 온 땅이 지하차도 {}", real.len(), emptied.len(), sunk.len());
    assert!(sunk.len() < real.len(), "둘레에 두 차도 사이의 흙이 없다");
    assert_eq!(emptied.len(), real.len(), "지하차도가 아닌 빈 땅에서 두 차도 사이의 흙이 빠짐");
    // 내려가는 길의 차로 위.
    let (mut seen, mut buried) = (0, vec![]);
    let real: Vec<[[f64; 3]; 3]> = real.into_iter().map(|t| t.map(|p| p.map(f64::from))).collect();
    let mut ids: Vec<RoadId> = land.grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let (r, g) = (&land.roads[id], land.grade.profile(id));
        let l = r.length();
        let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
        for t in (0..(l / 1.5) as usize).map(|i| 0.75 + i as f64 * 1.5) {
            for q in [-r.width / 4., 0., r.width / 4.] {
                let (x, z, y) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q, g.a + (g.b - g.a) * t / l);
                if (x - DOWN[0]).hypot(z - DOWN[1]) > 40. || !land.sunken(x, z) {
                    continue;
                }
                seen += 1;
                assert!(land.hollow(x, z), "({x:.1}, {z:.1})");
                let over = real.iter().filter_map(|t| height(t, x, z)).find(|h| *h > y + 0.05 && *h < y + 4.4);
                buried.extend(over.map(|h| format!("({x:.1}, {z:.1}) 도로에서 {:.2} m", h - y)));
            }
        }
    }
    println!("내려가는 길 위의 점 {seen}, 덮인 점 {}: {:?}", buried.len(), &buried[..buried.len().min(8)]);
    assert!(seen > 20, "내려가는 길을 찾지 못함: {seen}");
    assert!(buried.is_empty(), "내려가는 길이 덮임 {}점", buried.len());
}

/// 굴의 도로는 그 위를 지나는 선로 가운데 가장 낮은 것에 맞는다. 가장 높은 것에 맞추면 구로와 구일 사이의 길은 8.8 m 높은 하행 완행에 맞아 낮은 선로의 바닥판에 차가 닿는다.
#[test]
fn roads_in_the_bores_fit_the_lowest_track_above() {
    use seoul_port::scene::other_lines::lines_beside;
    use seoul_port::scene::rail_ground::project;
    use seoul_port::scene::underpass::headroom;
    use seoul_port::scene::way::gap_at;
    use seoul_port::seoul::map::l1::open_roads;
    /// 노선, 굴의 줄기, 그 굴 위를 함께 지나는 옆 노선. 행당지하보차도에서는 수인분당선이 경의중앙선보다 낮다.
    const UNEVEN: [(&str, f64, Option<&str>); 2] = [("K1", 900254., None), ("Kc", 900050., Some("Kd"))];
    /// 두 선로가 거의 한 높이인 굴. 걸림만 같은 값으로 본다. 구목포지하차도는 서동탄 상행이 다 올라오기 30 m쯤 앞이라, 1 m쯤 낮다고
    /// 셈했던 상행이 장면에서는 하행보다 0.21 m 낮다(레일 25.85 m와 26.06 m).
    const LEVEL: [(&str, f64, Option<&str>); 1] = [("K1D", 900046., None)];
    /// 굴의 여유 높이. 버스가 지나지 못하는 낮은 굴의 도로는 여기서 모자라는 만큼 얕다.
    const TALL: f64 = 4.42;
    /// 레일에서 도로면까지는 5.55 m다. 표본이 3 m마다 있어 비탈에서 0.1 m까지 어긋난다.
    const ROOM: f64 = 5.4;
    /// 선로의 가운데에서 이 안쪽이면 그 선로의 밑이다.
    const NEAR: f64 = 1.;
    for ((key, salt, other), uneven) in UNEVEN.map(|u| (u, true)).into_iter().chain(LEVEL.map(|u| (u, false))) {
        if !lines(&["K1", "K1D", "Kc"]).iter().any(|k| k == key) {
            continue;
        }
        let (c, land) = land(key, 1.);
        let over = other.map(|code| &**lines_beside(&c).iter().find(|o| o.line.code == code).expect("옆 노선"));
        let courses: Vec<&Course> = std::iter::once(&*c).chain(over).collect();
        let mut met = vec![0; courses.len()];
        let all = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        let mut ids: Vec<RoadId> = all.filter(|id| land.roads[*id].salt == salt).collect();
        ids.sort_unstable();
        ids.dedup();
        // 가장 낮은 레일과 가장 높은 레일.
        let mut rails = [f64::INFINITY, f64::NEG_INFINITY];
        let mut failed = vec![];
        for id in ids {
            let (r, Some(g)) = (&land.roads[id], land.grade.known(id)) else { continue };
            let (n, room) = (r.length().ceil().max(1.), ROOM - (TALL - headroom(r)));
            for i in 0..=n as usize {
                let t = i as f64 / n;
                let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, g.a + (g.b - g.a) * t);
                for (c, met) in courses.iter().copied().zip(&mut met) {
                    let Some(d) = project(c, x, z) else { continue };
                    let p = c.frame(d);
                    let side = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
                    let own = [[0., 0.], [gap_at(c, d), c.beside(d)]];
                    for [_, rise] in own.into_iter().chain(open_roads(c, d).into_iter().flatten()).filter(|[at, _]| (at - side).abs() < NEAR) {
                        let rail = p.y + rise;
                        *met += 1;
                        rails = [rails[0].min(rail), rails[1].max(rail)];
                        if y > rail - room {
                            failed.push(format!("{key} {salt} ({x:.1}, {z:.1}): {} 레일 {rail:.2}, 도로 {y:.2}", c.line.code));
                        }
                    }
                }
            }
        }
        println!("{key} {salt}: 레일 {rails:.2?}");
        assert!(met.iter().all(|n| *n > 0), "{key} {salt}: 굴 위에서 선로를 찾지 못한 노선이 있음 {met:?}");
        assert!(!uneven || rails[1] - rails[0] > 0.5, "{key} {salt}: 높이가 다른 두 선로를 찾지 못함 {rails:.2?}");
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }
}

/// 선분이 세모를 지나는가. 벽은 곧게 서 있어 위에서 내려다보는 `height`로는 잡히지 않는다.
fn hits([a, b, c]: &[[f64; 3]; 3], p: [f64; 3], q: [f64; 3]) -> bool {
    let less = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let (e, f, way, from) = (less(*b, *a), less(*c, *a), less(q, p), less(p, *a));
    let h = cross(way, f);
    let det = dot(e, h);
    if det.abs() < 1e-9 {
        return false;
    }
    let k = cross(from, e);
    let (u, v, t) = (dot(from, h) / det, dot(way, k) / det, dot(f, k) / det);
    u >= 0. && v >= 0. && u + v <= 1. && (0. ..=1.).contains(&t)
}
/// 세모를 지도의 32 m 칸마다 모은 것.
struct Bins(HashMap<(i32, i32), Vec<(String, [[f64; 3]; 3])>>);
impl Bins {
    fn bin(v: f64) -> i32 {
        (v / 32.).floor() as i32
    }
    fn add(&mut self, what: &str, t: [[f64; 3]; 3]) {
        let span = |k: usize| t.iter().map(|p| p[k]).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], v| [a.min(v), b.max(v)]).map(Self::bin);
        let ([a, b], [c, d]) = (span(0), span(2));
        (a..=b).flat_map(|i| (c..=d).map(move |j| (i, j))).for_each(|k| self.0.entry(k).or_default().push((what.to_string(), t)));
    }
    /// 선분이 지나는 것들.
    fn met(&self, p: [f64; 3], q: [f64; 3]) -> Vec<&str> {
        let mut keys: Vec<_> = [p, q].map(|p| (Self::bin(p[0]), Self::bin(p[2]))).into();
        keys.dedup();
        let near = keys.iter().filter_map(|k| self.0.get(k)).flatten();
        near.filter(|(_, t)| hits(t, p, q)).map(|(what, _)| what.as_str()).collect()
    }
}
/// 어느 노선의 장면에서도 지하차도의 차로를 무엇도 가로지르지 않는다. 선로의 토막과 지도의 측선과 땅을 모두 지어, 차로를 따라 간
/// 선분이 세모를 만나는지 본다. 백범로와 갈월동에서는 측선의 옹벽이, 구목포에서는 방음벽의 받침으로 보이는 벽이 길을 막았다.
#[test]
fn nothing_stands_across_the_roads_in_the_bores() {
    use seoul_port::scene::rail_ground::project;
    use seoul_port::scene::underpass::{buried, headroom};
    use seoul_port::scene::way::track_section;
    /// 도로면에서 재는 높이.
    const HEIGHTS: [f64; 3] = [0.3, 1., 2.];
    /// 막혀 있던 갈월동과 공원로와 새창로. 1호선의 장면에서 빠지면 시험이 자리를 놓친 것이다.
    const BLOCKED: [i64; 4] = [900117, 900079, 900013, 900044];
    /// 한 번에 짓는 선로의 길이.
    const LONG: f64 = 60.;
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (mut failed, mut count) = (vec![], 0);
    // 노선마다 보지 않은 선분: 높이가 2.2 m가 안 되는 낮은 굴의 것과, 비운 자리에 온전히 들지 않는 것.
    let mut left_out = vec![];
    for key in lines(ALL) {
        let (c, land) = land(&key, 1.);
        let grade = &land.grade;
        let rooms: Vec<_> = land.rooms().collect();
        let [mut low, mut outside] = [0; 2];
        // 줄기, 두 끝, 지붕 밑인가. 땅 위의 길로 둔 지하차도에서는 다리의 교대가 아니라 측선만 본다.
        let mut runs: Vec<(i64, [[f64; 3]; 2], bool)> = vec![];
        for id in grade.bored() {
            let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
            assert!(buried(r));
            let l = r.length();
            let (dx, dz, n) = ((r.u - r.x) / l, (r.v - r.z) / l, l.ceil().max(1.));
            for q in [0.5 - r.width / 2., 0., r.width / 2. - 0.5] {
                let at = |t: f64| [r.x + dx * t - dz * q, g.a + (g.b - g.a) * t / l, r.z + dz * t + dx * q];
                for i in 0..n as usize {
                    let ends = [at(l * i as f64 / n), at(l * (i + 1) as f64 / n)];
                    let inside = |p: [f64; 3]| rooms.iter().any(|room| room.holds([p[0], p[1] + 1., p[2]]));
                    if headroom(r) <= 2.2 {
                        low += 1;
                    } else if ends.into_iter().all(inside) {
                        runs.push((r.salt as i64, ends, grade.trenches.contains_key(&id)));
                    } else {
                        outside += 1;
                    }
                }
            }
        }
        let salts: std::collections::BTreeSet<i64> = runs.iter().map(|r| r.0).collect();
        println!("{key}: 지하차도 {}, 선분 {}, 보지 않은 선분은 낮은 굴 {low}, 비운 자리 밖 {outside}", salts.len(), runs.len());
        left_out.push(format!("{key} {low}+{outside}/{}", runs.len() + low + outside));
        count += salts.len();
        if key == "K1" {
            failed.extend(BLOCKED.iter().filter(|s| !salts.contains(s)).map(|s| format!("K1 {s}: 살필 자리가 없음")));
        }
        // 경의중앙선의 장면에서는 함께 짓는 1호선 구내의 노반이 새창로의 서쪽 끝을 막았다.
        if key == "Kc" {
            failed.extend(BLOCKED[2..].iter().filter(|s| !salts.contains(s)).map(|s| format!("Kc {s}: 살필 자리가 없음")));
        }
        // 굴이 있는 자리의 선로와 측선과 땅만 짓는다.
        let (mut spans, mut cells, mut tiles) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for (_, [p, _], _) in &runs {
            spans.extend(project(&c, p[0], p[2]).map(|d| (d / LONG).floor() as i32));
            // 측선 한 칸은 18 m까지다.
            let cell = |v: f64| (v / 250.).floor() as i32;
            cells.extend([-20., 20.].into_iter().flat_map(|u| [-20., 20.].map(|v| (cell(p[0] + u), cell(p[2] + v)))));
            tiles.insert(((p[0] / TILE).floor() as i32, (p[2] / TILE).floor() as i32));
        }
        let mut bins = Bins(HashMap::new());
        // 살필 칸이 아니면 담지 않는다.
        let wanted: std::collections::HashSet<(i32, i32)> = runs.iter().flat_map(|r| r.1).map(|p| (Bins::bin(p[0]), Bins::bin(p[2]))).collect();
        let near = |t: &[[f64; 3]; 3]| {
            let span = |k: usize| t.iter().map(|p| p[k]).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], v| [a.min(v), b.max(v)]).map(Bins::bin);
            let ([a, b], [c, d]) = (span(0), span(2));
            (a..=b).any(|i| (c..=d).any(|j| wanted.contains(&(i, j))))
        };
        let mut take = |what: &str, model: &seoul_port::model::Model| {
            for (name, built) in Built::by_material(model) {
                let faces = built.0.into_iter().map(|t| t.map(|p| p.map(f64::from))).filter(|t| near(t));
                faces.for_each(|t| bins.add(&format!("{what} {name}"), t));
            }
        };
        for span in spans {
            let a = f64::from(span) * LONG;
            let z = (a + LONG).min(c.length);
            if z > a {
                take("선로", &track_section(&c, &kit, a, z).model);
            }
        }
        for cell in cells {
            let b = Batch::new(&c, &kit, "");
            land.sidetracks(&b, cell);
            take("측선", &b.finish());
        }
        for tile in tiles {
            let mesh = land.surface.mesh(tile);
            let middle = [tile.0, tile.1].map(|k| (f64::from(k) + 0.5) * TILE);
            for t in mesh.indices.as_chunks::<3>().0 {
                let t = t.map(|i| {
                    let p = mesh.vertices[i as usize].p();
                    [p.x + middle[0], p.y, p.z + middle[1]]
                });
                if near(&t) {
                    bins.add("땅", t);
                }
            }
        }
        // 줄기와 막은 것마다 처음 만난 자리와 만난 횟수.
        let mut found: BTreeMap<(i64, String), ([f64; 3], usize)> = BTreeMap::new();
        for (salt, [p, q], roofed) in &runs {
            for h in HEIGHTS {
                let up = |p: [f64; 3]| [p[0], p[1] + h, p[2]];
                for what in bins.met(up(*p), up(*q)).into_iter().filter(|what| *roofed || what.starts_with("측선")) {
                    found.entry((*salt, what.to_string())).or_insert((up(*p), 0)).1 += 1;
                }
            }
        }
        for ((salt, what), ([x, y, z], n)) in found {
            failed.push(format!("{key} {salt} ({x:.1}, {y:.1}, {z:.1}): {what} {n}번"));
        }
    }
    let left_out = left_out.join(", ");
    println!("보지 않은 선분(낮은 굴+비운 자리 밖/모두): {left_out}");
    assert!(count > 0 || std::env::var_os("PLACES").is_some(), "살핀 지하차도가 없음");
    assert!(failed.is_empty(), "{}곳, 보지 않은 선분 {left_out}\n{}", failed.len(), failed.join("\n"));
}

/// 굴 위를 지나는 측선과 짧은 다리는 도로를 낸 뒤에도 차가 지날 만큼 위에 놓인다. 측선은 옆길이 깎은 땅을 따라 내려앉았고, 다리는
/// 도로의 깊이를 정할 때 세지 않았다.
#[test]
fn sidings_and_their_bridges_stay_above_the_bores() {
    use seoul_port::scene::underpass::headroom;
    /// 노선, 굴의 줄기, 다리가 건너는가.
    const PLACES: [(&str, f64, bool); 9] = [
        ("K2", 900050., false),
        ("K6", 900203., false),
        ("K6", 900204., false),
        ("K1S", 900090., true),
        ("K1D", 900076., true),
        ("K1D", 900139., true),
        ("Kj", 900076., true),
        ("Kj", 900164., true),
        ("Kj", 900219., true),
    ];
    /// 다리의 노반에서 보의 밑면까지(road_over.rs의 `over_bore`).
    const BEAM: f64 = 0.9;
    /// 놓인 자리와 셈한 자리가 어긋나도 되는 높이. 어림이다.
    const SPARE: f64 = 0.15;
    let mut failed = vec![];
    for (key, salt, bridged) in PLACES {
        if !lines(&["K1S", "K1D", "K2", "K6", "Kj"]).iter().any(|k| k == key) {
            continue;
        }
        let (_, land) = land(key, 1.);
        let all = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        let mut ids: Vec<RoadId> = all.filter(|id| land.roads[*id].salt == salt).collect();
        ids.sort_unstable();
        ids.dedup();
        // 굴의 도로에서 가장 낮은 노반까지. 다리는 보의 밑면으로 잰다.
        let mut least = f64::INFINITY;
        let mut need = 0.;
        for id in ids {
            let (r, Some(g)) = (&land.roads[id], land.grade.known(id)) else { continue };
            let l = r.length().max(1e-9);
            let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
            let cell = |v: f64| (v / 250.).floor() as i32;
            let (i, j) = (cell((r.x + r.u) / 2.), cell((r.z + r.v) / 2.));
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let tracks: Vec<SideTrack> = cells.flat_map(|c| if bridged { land.siding_bridges(c) } else { land.background_tracks(c) }).collect();
            need = headroom(r) - SPARE;
            for p in &tracks {
                for t in (0..=20).map(|i| f64::from(i) / 20.) {
                    let (x, z) = (p.x + (p.u - p.x) * t - r.x, p.z + (p.v - p.z) * t - r.z);
                    let (along, across) = (x * dx + z * dz, z * dx - x * dz);
                    if (0. ..=l).contains(&along) && across.abs() < r.width / 2. {
                        let bed = p.y + (p.h - p.y) * t - if bridged { BEAM } else { 0. };
                        least = least.min(bed - g.a - (g.b - g.a) * along / l);
                    }
                }
            }
        }
        println!("{key} {salt}: 도로에서 {least:.2} m, 있어야 할 것 {need:.2} m");
        if !least.is_finite() || least < need {
            failed.push(format!("{key} {salt}: 도로에서 {least:.2} m"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 밭의 둑은 하늘이 열린 지하차도 위에 놓이지 않는다. 땅속의 길은 `on_street`가 세지 않아, 병점 북쪽의 봉영로에서 둑의 토막들이 차도의
/// 5 m쯤 위에 한 줄로 떠 있었다(그림). 둘레의 밭에는 둑이 그대로 있다.
#[test]
fn no_field_bank_hangs_over_an_open_underpass() {
    use seoul_port::scene::fields::embankments;
    use seoul_port::scene::geometry::random;
    use seoul_port::scene::season::turf;
    use seoul_port::scene::seoul_land_planting::Planting;
    use seoul_port::scene::seoul_landmarks::pavement;
    /// 봉영로의 두 굴이 지나는 칸.
    const CELL: Cell = (18, 156);
    for key in lines(&["K1S"]).iter().filter(|k| *k == "K1S") {
        let (course, land) = land(key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let tiles = (CELL.0 - 1..=CELL.0 + 1).flat_map(|i| (CELL.1 - 1..=CELL.1 + 1).map(move |j| (i, j)));
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(tiles.collect()) };
        let mut b = Batch::new(&course, &kit, "");
        b.streets = Some(streets.check());
        // 둑을 놓을 자리 가운데 땅이 빈 데가 있어야 이 시험에 뜻이 있다.
        let mut over = 0;
        embankments(&land.cover.cover, CELL, |x, z| pavement(&*land, x, z), |x, _, z, _, _, _| over += usize::from(land.sunken(x, z)));
        assert!(over > 0, "봉영로 위의 밭둑 자리를 찾지 못함");
        let planting = Planting {
            course: &course,
            land: &*land,
            cover: &land.cover.cover,
            envelope: &land.envelope,
            water: &land.data.water,
            woodland: &land.data.woodland,
            hamlet: &[],
        };
        planting.bunds(&b, CELL, &random(1.));
        let earth = turf(&b, Mat::RUBBER);
        let banks = Built::of(&b.finish(), |m| m == earth).0;
        assert!(banks.len() > 24 * 10, "둑의 삼각형이 {}개뿐이다", banks.len());
        let hung: Vec<_> = banks.iter().flatten().filter(|[x, _, z]| land.sunken(f64::from(*x), f64::from(*z))).collect();
        assert!(hung.is_empty(), "{} {:?}", hung.len(), &hung[..hung.len().min(20)]);
    }
}

/// 흥선지하차도의 서쪽 어귀 위를 지나는 골목은 천장과 어귀의 앞으로 내려오지 않는다. 골목을 받친 흙의 상자가 얇은 지붕을 뚫고 0.6 m쯤
/// 내려와, 어귀의 빗금을 가리고 굴 안에 어두운 판으로 걸렸다(그림에서 잰 값).
#[test]
fn the_alley_over_heungseon_stays_above_the_ceiling() {
    use seoul_port::scene::underpass::headroom;
    const TUBE: f64 = 900076.;
    const WEST: [f64; 2] = [5968., -19412.];
    super::road_features();
    let mut failed = vec![];
    for key in lines(&["K1", "K1D", "Kj"]) {
        let (course, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let cells: Vec<Cell> = (22..=25).flat_map(|i| (-79..=-77).map(move |j| (i, j))).collect();
        let streets = Streets { roads: land.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
        let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        let mut paved: Vec<[[f64; 3]; 3]> = vec![];
        for cell in cells {
            let mut grove = Batch::new(&course, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            paved.extend(Built::of(&tile.pavement, |_| true).0.into_iter().map(|t| t.map(|p| p.map(f64::from))));
        }
        let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        let mut ids: Vec<RoadId> = ids.filter(|id| land.roads[*id].salt == TUBE).collect();
        ids.sort_unstable();
        ids.dedup();
        let (mut seen, mut mouths) = (0, 0);
        for id in ids.into_iter().filter(|id| land.grade.trenches.contains_key(id)) {
            let (r, g) = (&land.roads[id], land.grade.profile(id));
            let l = r.length();
            let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
            // 지도의 서쪽 어귀에서는 그 앞의 하늘이 열린 길도 본다.
            let before: &[f64] = if (r.x - WEST[0]).hypot(r.z - WEST[1]) < 1. { &[-1.5, -0.8, -0.3] } else { &[] };
            mouths += usize::from(!before.is_empty());
            for t in before.iter().copied().chain((0..(l * 2.) as usize).map(|i| 0.25 + i as f64 * 0.5)) {
                for q in [-2.5, -1.25, 0., 1.25, 2.5] {
                    let (x, z, y) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q, g.a + (g.b - g.a) * t.max(0.) / l);
                    seen += 1;
                    if paved.iter().any(|f| hits(f, [x, y + 0.5, z], [x, y + headroom(r) - 0.05, z])) {
                        failed.push(format!("{key} 어귀에서 {t:.1} m, 옆 {q:.1} m"));
                    }
                }
            }
        }
        println!("{key}: 본 자리 {seen}, 걸린 자리 모두 {}", failed.len());
        assert!(seen > 300, "{key}: 굴을 찾지 못함");
        assert_eq!(mouths, 1, "{key}: 서쪽 어귀를 찾지 못함");
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 그 어귀의 앞은 꺾인 길의 온 폭에서 비어 있다. 골목의 포장이 윗벽보다 0.5 m쯤 앞으로 나와 빗금의 왼쪽 끝에 판으로 걸리고, 오른쪽에는
/// 자르다 남은 흙이 막대로 남았다(그림).
#[test]
fn nothing_hangs_before_the_bent_mouth_of_heungseon() {
    use seoul_port::scene::underpass::headroom;
    const TUBE: f64 = 900076.;
    /// 어귀로 내려오는 길의 시작과 어귀, 굴의 다음 마디.
    const BEFORE: [f64; 2] = [5939., -19418.];
    const MOUTH: [f64; 2] = [5968., -19412.];
    const INTO: [f64; 2] = [5989.5, -19405.5];
    super::road_features();
    let mut failed = vec![];
    for key in lines(&["K1", "K1D"]) {
        let (course, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let cells: Vec<Cell> = (22..=25).flat_map(|i| (-79..=-77).map(move |j| (i, j))).collect();
        let streets = Streets { roads: land.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
        let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        let mut paved: Vec<[[f64; 3]; 3]> = vec![];
        for cell in cells {
            let mut grove = Batch::new(&course, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            paved.extend(Built::of(&tile.pavement, |_| true).0.into_iter().map(|t| t.map(|p| p.map(f64::from))));
        }
        let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        let first = ids.filter(|id| land.roads[*id].salt == TUBE).find(|id| (land.roads[*id].x - MOUTH[0]).hypot(land.roads[*id].z - MOUTH[1]) < 1.);
        let first = first.expect("서쪽 어귀를 찾지 못함");
        let (y, room) = (land.grade.profile(first).a, headroom(&land.roads[first]));
        let way = |a: [f64; 2], b: [f64; 2]| {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
        };
        let (down, into) = (way(BEFORE, MOUTH), way(MOUTH, INTO));
        let along = [down[0] + into[0], down[1] + into[1]];
        let l = along[0].hypot(along[1]);
        // 어귀의 줄은 두 길의 가운데 방향에 직각이다. 옹벽의 안쪽까지(3.35 m) 본다.
        for q in (-11..=11).map(|i| f64::from(i) * 0.3) {
            for back in [0.1, 0.25, 0.4] {
                let (x, z) = (MOUTH[0] - along[1] / l * q - down[0] * back, MOUTH[1] + along[0] / l * q - down[1] * back);
                if paved.iter().any(|f| hits(f, [x, y + 1.6, z], [x, y + room + 0.5, z])) {
                    failed.push(format!("{key} 어귀에서 {back:.2} m 앞, 옆 {q:.1} m"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} {:#?}", failed.len(), &failed[..failed.len().min(40)]);
}

/// 호국로는 가능과 의정부 사이에서 교외선 고가의 밑을 지나 평화로와 땅의 높이에서 만난다. 1호선의 본선이 없는 장면에서는 고가가 땅에
/// 놓여, 그 밑으로 내려간 길이 34 m 앞의 네거리까지 올라오지 못하고 땅보다 2.4 m와 3.2 m 낮은 데서 옹벽이 끊겼다(셈).
#[test]
fn hoguk_ro_comes_back_up_to_the_crossing() {
    /// 네거리의 두 마디와, 길을 내기 전의 땅(64 m 표고를 이은 값).
    const CROSSING: [([f64; 2], f64); 2] = [([6058., -19704.], 47.70), ([6055., -19715.], 47.68)];
    /// 도로가 그 땅보다 낮아도 되는 높이.
    const SINK: f64 = 0.5;
    /// 고가가 호국로를 건너는 줄과, 거기서 1호선의 레일 높이.
    const OVER: ([f64; 2], f64) = ([5951., -19707.], 52.9);
    let mut failed = vec![];
    for key in lines(&["K1D", "Kj", "KjD"]) {
        let (_, land) = land(&key, 1.);
        let cell = |v: f64| (v / 250.).floor() as i32;
        for ([x, z], ground) in CROSSING {
            let cells = (cell(x) - 1..=cell(x) + 1).flat_map(|i| (cell(z) - 1..=cell(z) + 1).map(move |j| (i, j)));
            let mut met = vec![];
            for id in cells.flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()) {
                let r = &land.roads[id];
                let Some(g) = land.grade.known(id).filter(|_| !r.bridge) else { continue };
                met.extend([([r.x, r.z], g.a), ([r.u, r.v], g.b)].into_iter().filter(|([a, b], _)| (a - x).hypot(b - z) < 0.5).map(|p| p.1));
            }
            let least = met.iter().copied().fold(f64::INFINITY, f64::min);
            println!("{key} ({x}, {z}): 도로 {least:.2} m, 땅 {ground:.2} m, 만나는 토막 {}", met.len());
            if met.is_empty() || least < ground - SINK {
                failed.push(format!("{key} ({x}, {z}): 도로 {least:.2} m, 만나는 토막 {}", met.len()));
            }
        }
        let ([x, z], rail) = OVER;
        let cells = (cell(x) - 1..=cell(x) + 1).flat_map(|i| (cell(z) - 1..=cell(z) + 1).map(move |j| (i, j)));
        let decks = cells.flat_map(|c| land.siding_bridges(c)).filter(|t| (t.z - z) * (t.v - z) < 0. && (t.x - x).abs() < 15.);
        let levels: Vec<f64> = decks.map(|t| t.y + (t.h - t.y) * (z - t.z) / (t.v - t.z) + 0.593).collect();
        println!("{key}: 고가의 레일 {levels:.2?}");
        if levels.is_empty() || levels.iter().any(|y| (y - rail).abs() > 0.6) {
            failed.push(format!("{key}: 고가의 레일 {levels:.2?}, 1호선 {rail} m"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// `c`와, 그 토막을 대신 짓는 기준 선형과 줄기의 땅에서 굴을 지운다. 나머지는 그대로다.
fn forget_bores(c: &Course) {
    use seoul_port::scene::verge::{VergeLand, set_verge_land, verge_land};
    if let Some(old) = verge_land(c) {
        let [planting, ground, pier, under, water, roof, street, yard, joins] = [(); 9].map(|_| old.clone());
        set_verge_land(c, VergeLand {
            planting_clear: Box::new(move |x, z, w| (planting.planting_clear)(x, z, w)),
            ground: Some(Box::new(move |x, z| ground.ground.as_ref().map_or(0., |f| f(x, z)))),
            rail_pier_clear: Some(Box::new(move |x, z, r| pier.rail_pier_clear.as_ref().is_none_or(|f| f(x, z, r)))),
            under: Some(Box::new(move |x, z, level| under.under.as_ref().is_some_and(|f| f(x, z, level)))),
            water: Some(Box::new(move |x, z| water.water.as_ref().is_some_and(|f| f(x, z)))),
            roof_at: Some(Box::new(move |x, z| roof.roof_at.as_ref().map_or(f64::NEG_INFINITY, |f| f(x, z)))),
            street: Some(Box::new(move |x, z| street.street.as_ref().is_some_and(|f| f(x, z)))),
            yard: Some(Box::new(move |x, z| yard.yard.as_ref().is_some_and(|f| f(x, z)))),
            joins: Some(Box::new(move |c, i, j, near| joins.joins.as_ref().map_or(vec![], |f| f(c, i, j, near)))),
            bores: None,
        });
    }
    let lane = c.track.lane.iter().map(|lane| &lane.course);
    for home in lane.chain(c.track.trunks.iter().map(|on| &on.course)) {
        forget_bores(home);
    }
}

/// 굴을 비워도 달리는 선로 밑의 자갈과 바닥판은 그대로다. 굴이 없는 땅에서 지은 토막과 견주어, 굴 위의 선로 밑에서 레일에 가장 가까운
/// 면이 사라지거나 내려앉지 않는지 본다. 밑면이 잘리는 것은 굴의 천장이 가리므로 보지 않는다.
#[test]
fn the_running_roads_keep_their_beds_over_the_bores() {
    use seoul_port::scene::ballast::{ballast, shoulder_stone};
    use seoul_port::scene::rail_ground::project;
    use seoul_port::scene::underpass::bores;
    use seoul_port::scene::way::{gap_at, track_section};
    use seoul_port::seoul::map::l1::open_roads;
    /// 앱이 선로를 짓는 토막의 길이.
    const LONG: f64 = 60.;
    /// 선로의 가운데에서 침목의 끝까지보다 조금 좁다.
    const NEAR: f64 = 1.15;
    /// 레일 면에서 자갈과 바닥판의 윗면을 찾는 데. 본선의 바닥판은 레일 밑 1.56 m에서 끝난다.
    const DEEP: [f64; 2] = [-1.5, 0.05];
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let bed = [Mat::STONE, Mat::CEMENT, ballast(&kit), shoulder_stone(&kit, 0).0];
    let (mut failed, mut count) = (vec![], 0);
    for key in lines(ALL) {
        let (c, land) = land(&key, 1.);
        let grade = &land.grade;
        let bores = bores(grade, &|x, z| Surface::ground(&land.surface, x, z));
        let mut ids: Vec<RoadId> = grade.trenches.iter().filter(|(_, t)| t.covered).map(|(id, _)| *id).collect();
        ids.sort_unstable();
        // 토막마다, 지붕 위에서 달리는 선로가 지나는 자리: 줄기, 땅의 점, 레일의 높이.
        let mut spots: BTreeMap<i32, Vec<(i64, [f64; 2], f64)>> = BTreeMap::new();
        for id in ids {
            let r = &land.roads[id];
            let l = r.length();
            let (dx, dz, n, wide) = ((r.u - r.x) / l, (r.v - r.z) / l, l.ceil().max(1.), (r.width / 2.).floor() as i32);
            for t in (0..n as usize).map(|i| l * (i as f64 + 0.5) / n) {
                for q in (-wide..=wide).map(f64::from) {
                    let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                    if !bores.iter().any(|b| matches!(b.near(x, z), (gap, Some(_)) if gap < 0.)) {
                        continue;
                    }
                    let Some(d) = project(&c, x, z).filter(|d| (0. ..c.length).contains(d) && !c.tunnel(*d)) else { continue };
                    let p = c.frame(d);
                    let side = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
                    let own = [[0., 0.], [gap_at(&c, d), c.beside(d)]];
                    let roads = own.into_iter().chain(open_roads(&c, d).into_iter().flatten());
                    // 토막의 이음매 바로 위에서는 어느 쪽도 답이 없을 수 있다.
                    let inside = (0.2..LONG - 0.2).contains(&d.rem_euclid(LONG));
                    for [_, up] in roads.filter(|[at, _]| inside && (at - side).abs() < NEAR) {
                        spots.entry((d / LONG).floor() as i32).or_default().push((r.salt as i64, [x, z], p.y + up));
                    }
                }
            }
        }
        // 자리마다 레일에 가장 가까운 윗면.
        let tops = || -> Vec<Vec<Option<f64>>> {
            let one = |(span, list): (&i32, &Vec<(i64, [f64; 2], f64)>)| {
                let a = f64::from(*span) * LONG;
                let model = track_section(&c, &kit, a, (a + LONG).min(c.length)).model;
                let faces: Vec<[[f64; 3]; 3]> = Built::of(&model, |m| bed.contains(&m)).0.into_iter().map(|t| t.map(|p| p.map(f64::from))).collect();
                let top = |(_, [x, z], rail): &(i64, [f64; 2], f64)| {
                    let found = faces.iter().filter_map(|t| height(t, *x, *z)).filter(|h| (DEEP[0]..DEEP[1]).contains(&(h - rail)));
                    found.max_by(f64::total_cmp)
                };
                list.iter().map(top).collect()
            };
            spots.iter().map(one).collect()
        };
        let cleared = tops();
        forget_bores(&c);
        let whole = tops();
        // 줄기의 선형은 다른 장면도 함께 쓰므로 땅을 되돌린다.
        land.attach_to(&c);
        let mut found: BTreeMap<i64, ([f64; 2], usize, f64)> = BTreeMap::new();
        let (mut seen, mut bare) = (0, 0);
        for ((salt, at, rail), (now, before)) in spots.values().flatten().zip(cleared.iter().flatten().zip(whole.iter().flatten())) {
            let Some(before) = before else {
                bare += 1;
                continue;
            };
            seen += 1;
            let lost = now.map_or(before - rail - DEEP[0], |now| before - now);
            if lost > 0.02 {
                let e = found.entry(*salt).or_insert((*at, 0, 0.));
                (e.1, e.2) = (e.1 + 1, e.2.max(lost));
            }
        }
        println!("{key}: 굴 위의 자리 {seen}, 자갈도 바닥판도 없는 자리 {bare}");
        count += seen;
        failed.extend(found.into_iter().map(|(salt, ([x, z], n, lost))| format!("{key} {salt} ({x:.1}, {z:.1}): {n}점, {lost:.2} m까지 내려앉음")));
    }
    assert!(count > 0 || std::env::var_os("PLACES").is_some(), "굴 위의 선로를 찾지 못함");
    assert!(failed.is_empty(), "{}곳\n{}", failed.len(), failed.join("\n"));
}

/// 새창로의 서쪽에서 둑의 밖으로 나온 길을 집이 막지 않는다. 지도의 집 한 채(-1113, 3803)가 두 차도에 걸쳐 섰다. 건물의 외곽을
/// 도로에서 물릴 때 지하차도는 빼기 때문이다.
#[test]
fn no_house_stands_on_the_open_end_of_saechang_ro() {
    use seoul_port::scene::cityscape::{Blocks, City};
    use seoul_port::scene::materials::LightMode;
    use seoul_port::scene::underpass::buried;
    const SALTS: [f64; 2] = [900013., 900044.];
    /// 도로면에서 재는 높이.
    const HEIGHTS: [f64; 2] = [1., 3.];
    /// 건물의 한 칸.
    const BLOCK: f64 = 176.;
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut failed = vec![];
    for key in lines(&["K1", "Kc"]) {
        let (c, land) = land(&key, 1.);
        let envelope = land.envelope.clone();
        let city = City::new(
            c.clone(),
            kit.clone(),
            land.clone(),
            Box::new(move |x, z, w, l, r| envelope.floor(x, z, w, l, r)),
            land.roads.clone(),
            Blocks::load().unwrap(),
            Box::new(|_, _, _, _| ()),
            |_, _, _, _, _, _, _| (),
        );
        // 차도의 가운데와 그 두 옆 2 m에서 1 m쯤씩 나눈 선분.
        let mut runs = vec![];
        for id in land.grade.bored().into_iter().filter(|id| SALTS.contains(&land.roads[*id].salt)) {
            let (r, Some(g)) = (&land.roads[id], land.grade.known(id)) else { continue };
            assert!(buried(r));
            let l = r.length();
            let (dx, dz, n) = ((r.u - r.x) / l, (r.v - r.z) / l, l.ceil().max(1.));
            for q in [-2., 0., 2.] {
                let at = |t: f64| [r.x + dx * t - dz * q, g.a + (g.b - g.a) * t / l, r.z + dz * t + dx * q];
                runs.extend((0..n as usize).map(|i| (r.salt, [at(l * i as f64 / n), at(l * (i + 1) as f64 / n)])));
            }
        }
        assert!(!runs.is_empty(), "{key}: 새창로가 없음");
        let tile = |v: f64| (v / BLOCK).floor() as i32;
        let tiles: std::collections::BTreeSet<Cell> =
            runs.iter().flat_map(|r| r.1).flat_map(|p| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (tile(p[0]) + i, tile(p[2]) + j)))).collect();
        let mut bins = Bins(HashMap::new());
        for at in tiles {
            let street = [at.0, at.1].map(|v| ((f64::from(v) + 0.5) * BLOCK / 250.).floor() as i32);
            for (name, built) in Built::by_material(&city.tile(at, LightMode::Day, (street[0], street[1]))) {
                built.0.into_iter().for_each(|t| bins.add(&name, t.map(|p| p.map(f64::from))));
            }
        }
        for (salt, [p, q]) in runs {
            for h in HEIGHTS {
                let up = |p: [f64; 3]| [p[0], p[1] + h, p[2]];
                failed.extend(bins.met(up(p), up(q)).into_iter().map(|what| format!("{key} {salt} ({:.1}, {:.1}): {what}", p[0], p[2])));
            }
        }
    }
    assert!(failed.is_empty(), "{}곳\n{}", failed.len(), failed.join("\n"));
}

/// 차도까지 겹친 양원역 남쪽의 두 굴은 어디서나 한 높이이고, 한 마디에서 갈라져 거기로 가는 짧은 길들은 평평하다. 굴마다 제 위의
/// 측선에만 맞춰 0.22 m가 어긋났고, 갈라지는 길의 비탈이 저마다 달라 어귀 앞에 턱이 섰다.
#[test]
fn the_two_bores_south_of_yangwon_share_one_level() {
    /// 두 굴의 줄기와, 두 어귀에서 이어지는 짧은 길의 두 끝.
    const BORES: [f64; 2] = [900203., 900204.];
    const LEADS: [[[f64; 2]; 2]; 4] = [
        [[11317., -4460.], [11321., -4457.]],
        [[11317., -4460.], [11317., -4455.]],
        [[11328., -4430.], [11329., -4439.]],
        [[11328., -4430.], [11324., -4437.]],
    ];
    const EVEN: f64 = 0.02;
    for key in lines(&["K6"]).iter().filter(|k| *k == "K6") {
        for dir in [1., -1.] {
            let (_, land) = land(key, dir);
            let grade = &land.grade;
            let mut ids: Vec<RoadId> = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()).collect();
            ids.sort_unstable();
            ids.dedup();
            // 두 굴의 끝의 높이. 어귀 넷이 두 길에서 짝을 이룬다.
            let mut levels = vec![];
            for salt in BORES {
                let own: Vec<_> = ids.iter().filter(|id| land.roads[**id].salt == salt).collect();
                assert_eq!(own.len(), 1, "{salt}");
                let g = grade.known(*own[0]).expect("굴의 높이가 없음");
                levels.push([g.a, g.b]);
            }
            println!("{key} {dir}: {levels:.3?}");
            let [one, two] = [levels[0], levels[1]];
            assert!((0..2).all(|i| (one[i] - two[i]).abs() < EVEN), "{key} {dir}: {levels:.3?}");
            for [a, b] in LEADS {
                let near = |p: [f64; 2], x: f64, z: f64| (p[0] - x).hypot(p[1] - z) < 0.6;
                let lead = ids.iter().find(|id| {
                    let r = &land.roads[**id];
                    near(a, r.x, r.z) && near(b, r.u, r.v) || near(b, r.x, r.z) && near(a, r.u, r.v)
                });
                let lead = lead.unwrap_or_else(|| panic!("{a:?}-{b:?}: 길이 없음"));
                let g = grade.known(*lead).expect("길의 높이가 없음");
                assert!((g.a - g.b).abs() < EVEN, "{key} {dir}: {a:?}-{b:?}에서 {:.2} m", g.a - g.b);
            }
        }
    }
}

/// 차도가 겹친 두 길 사이에 턱이 없다. 두 굴의 마디가 어긋난 채 저마다의 선로와 어귀에 높이를 맞춰, 나누는 벽도 없는 차도의 가운데가
/// 0.3~0.9 m 어긋났다. 답십리굴다리에서는 굴이 아니라 서쪽 어귀에서 이어지는 두 길이 그랬다.
#[test]
fn overlapping_carriageways_share_one_level() {
    use seoul_port::scene::underpass::facing;
    /// 노선, 겹친 두 길의 줄기, 보는 자리의 가운데와 반지름.
    const PAIRS: [(&str, [f64; 2], [f64; 2], f64); 7] = [
        ("K1S", [900094., 900095.], [-2590., 22856.], 80.),
        ("K1S", [900075., 900218.], [4585., 39158.], 100.),
        ("K1S", [900071., 900222.], [5960., -1237.], 40.),
        ("K1S", [305., 2483.], [5927., -1256.], 12.),
        ("Kc", [305., 2483.], [5927., -1256.], 12.),
        ("K2", [900000., 900225.], [-5817., 2378.], 200.),
        ("Kd", [900087., 900152.], [-6840., 34720.], 160.),
    ];
    /// 마주 보는 마디는 1.6 m까지 어긋나고 굴의 비탈은 3%다.
    const EVEN: f64 = 0.1;
    let mut failed = vec![];
    for key in lines(&["K1S", "Kc", "K2", "Kd"]) {
        let pairs: Vec<_> = PAIRS.iter().filter(|p| p.0 == key).collect();
        if pairs.is_empty() {
            continue;
        }
        let (_, land) = land(&key, 1.);
        let mut ids: Vec<RoadId> = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()).collect();
        ids.sort_unstable();
        ids.dedup();
        for (_, salts, [x, z], far) in pairs {
            let [own, others] = salts.map(|salt| ids.iter().copied().filter(|id| land.roads[*id].salt == salt).collect::<Vec<_>>());
            let (mut seen, mut worst) = (0, (0., [0.; 2]));
            for id in own {
                let (r, Some(g)) = (&land.roads[id], land.grade.known(id)) else { continue };
                let steps = r.length().ceil();
                for i in 0..=steps as usize {
                    let t = i as f64 / steps;
                    let p = [r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t];
                    if (p[0] - x).hypot(p[1] - z) > *far {
                        continue;
                    }
                    for other in &others {
                        let (o, Some(h)) = (&land.roads[*other], land.grade.known(*other)) else { continue };
                        let Some(along) = facing(r, o, p).filter(|s| (0. ..=o.length()).contains(s)) else { continue };
                        let lip = (g.a + (g.b - g.a) * t - h.a - (h.b - h.a) * along / o.length()).abs();
                        seen += 1;
                        if lip > worst.0 {
                            worst = (lip, p);
                        }
                    }
                }
            }
            println!("{key} {salts:?}: {seen}점, 가장 큰 턱 {:.3} m {:.1?}", worst.0, worst.1);
            assert!(seen > 3, "{key} {salts:?}: 겹친 자리를 찾지 못함");
            if worst.0 > EVEN {
                failed.push(format!("{key} {salts:?}: {:.2} m {:.0?}", worst.0, worst.1));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// 굴의 벽이 이웃한 굴의 차도에 서지 않는다. 나란한 두 굴이 저마다의 벽이 설 자리보다 가까운 데서, 한 굴의 바깥 면이 다른 굴의
/// 차도 안에 비스듬히 섰다(도감로). 차도를 가로지른 선분이 굴의 벽을 만나는지 본다.
#[test]
fn walls_of_a_bore_stay_out_of_the_next_one() {
    use seoul_port::scene::underpass::{Walls, headroom};
    /// 도로면에서 재는 높이. 턱(0.2 m)보다 높다.
    const HEIGHTS: [f64; 3] = [0.3, 1., 2.];
    /// 차도의 가장자리에서 안쪽으로.
    const EDGE: f64 = 0.3;
    /// 토막의 끝에서 이만큼은 보지 않는다. 굽은 데서는 다음 토막의 벽이 가로지른 선분에 닿는다.
    const END: f64 = 2.;
    /// 벽이 차도에 서 있던 도감로의 두 굴.
    const DOGAM: [f64; 2] = [900198., 900199.];
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (mut failed, mut count) = (vec![], 0);
    for key in lines(ALL) {
        let (c, land) = land(&key, 1.);
        let grade = &land.grade;
        let rooms: Vec<_> = land.rooms().collect();
        let mut ids: Vec<RoadId> = grade.trenches.keys().copied().collect();
        ids.sort_unstable();
        let (mut walls, b) = (Walls::default(), Batch::new(&c, &kit, ""));
        for id in &ids {
            walls.add(grade, *id, &|x, z| land.ground(x, z), &|_, _| true, &mut Default::default(), &Default::default());
        }
        walls.place(&b);
        let mut bins = Bins(HashMap::new());
        for t in Built::new(&b.finish()).0 {
            bins.add("벽", t.map(|p| p.map(f64::from)));
        }
        let mut seen = BTreeMap::<i64, usize>::new();
        let mut found = BTreeMap::<i64, ([f64; 3], usize)>::new();
        for id in ids {
            let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
            let l = r.length();
            if headroom(r) <= 2.2 || l <= 2. * END {
                continue;
            }
            let (dx, dz, w) = ((r.u - r.x) / l, (r.v - r.z) / l, r.width / 2. - EDGE);
            let n = (l - 2. * END).ceil();
            for t in (0..=n as usize).map(|i| END + (l - 2. * END) * i as f64 / n) {
                let at = |q: f64, h: f64| [r.x + dx * t - dz * q, g.a + (g.b - g.a) * t / l + h, r.z + dz * t + dx * q];
                if !rooms.iter().any(|room| room.holds(at(0., 1.))) {
                    continue;
                }
                *seen.entry(r.salt as i64).or_default() += 1;
                for h in HEIGHTS {
                    // 32 m 칸을 건너뛰지 않게 반씩 본다.
                    if !bins.met(at(-w, h), at(0., h)).is_empty() || !bins.met(at(0., h), at(w, h)).is_empty() {
                        found.entry(r.salt as i64).or_insert((at(0., h), 0)).1 += 1;
                    }
                }
            }
        }
        println!("{key}: 지하차도 {}, 가로지른 줄 {}", seen.len(), seen.values().sum::<usize>());
        count += seen.len();
        if key == "Kc" {
            failed.extend(DOGAM.iter().filter(|s| !seen.contains_key(&(**s as i64))).map(|s| format!("Kc {s}: 살필 자리가 없음")));
        }
        failed.extend(found.into_iter().map(|(salt, ([x, y, z], n))| format!("{key} {salt} ({x:.1}, {y:.1}, {z:.1}): {n}번")));
    }
    assert!(count > 0 || std::env::var_os("PLACES").is_some(), "살핀 지하차도가 없음");
    assert!(failed.is_empty(), "{}곳\n{}", failed.len(), failed.join("\n"));
}

/// 달리는 선로를 받친 벽이 그 밑의 굴을 가로막지 않고, 굴의 지붕까지는 내려온다. 구로 남쪽의 비탈은 레일 밑 30 m까지 이어진
/// 콘크리트로 가마산로의 굴을 막았고, 병점 남쪽에서 올라오는 상행의 옹벽은 뿌리가 구목포지하차도의 천장을 뚫었다.
/// 구내의 넓은 노반과 측선을 잇는 노반의 옆면도 굴 안으로 내려오지 않는다. 도감로와 행당지하보차도에서는 자갈의 둑이 굴을 막았다.
#[test]
fn walls_of_the_line_stand_on_the_roofs_of_the_bores() {
    use seoul_port::scene::ballast::{ballast, shoulder_stone};
    use seoul_port::scene::rail_ground::project;
    use seoul_port::scene::underpass::headroom;
    use seoul_port::scene::way::{gap_at, track_section};
    /// 선로의 가운데에서 벽의 바깥 면(3.05 m)까지보다 조금 넓다.
    const REACH: f64 = 3.6;
    /// 노선, 굴의 줄기, 상행에서 재는가, 선로의 가운데에서 살필 거리. `REACH`보다 넓으면 벽이 아니라 노반의 옆면을 본다.
    const UNDER: [(&str, f64, bool, f64); 9] = [
        ("K1S", 900004., false, REACH),
        ("K1D", 900004., false, REACH),
        ("K1G", 900004., false, REACH),
        ("K1D", 900046., true, REACH),
        ("K1S", 900075., false, 13.),
        ("K1S", 900243., false, 13.),
        // 경의선 노반의 끝은 14.6~19.6 m, 왕십리의 노반은 8.5 m까지다. 그 바깥의 수인분당선은 제 높이로 달리고, 보차도 위에서는
        // 두 노반의 사이를 옹벽이 아니라 측선의 자갈이 잇는다.
        ("Kc", 900198., false, 21.),
        ("Kc", 900199., false, 21.),
        ("Kc", 900050., false, 9.),
    ];
    /// 도로면에서 재는 높이. 버스의 지붕은 3.4 m다. 그 위는 천장(4.42 m)까지 선로의 바닥판이 조금 내려오는 데가 있어 보지 않는다.
    const HEIGHTS: [f64; 3] = [0.5, 2., 3.4];
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut failed = vec![];
    for key in lines(&["K1S", "K1D", "K1G", "Kc"]) {
        let cases: Vec<_> = UNDER.iter().filter(|u| u.0 == key).collect();
        if cases.is_empty() {
            continue;
        }
        let (c, land) = land(&key, 1.);
        let grade = &land.grade;
        let bores = seoul_port::scene::underpass::bores(grade, &|x, z| Surface::ground(&land.surface, x, z));
        for (_, salt, up, reach) in cases {
            let wide = *reach > REACH;
            // 선로를 따라 잰 거리와, 벽이 받친 선로의 가운데에서 옆으로 벗어난 거리.
            let aside = |x: f64, z: f64| {
                let d = project(&c, x, z)?;
                let p = c.frame(d);
                let side = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
                Some((d, side - if *up { gap_at(&c, d) } else { 0. }))
            };
            let mut ids: Vec<RoadId> = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()).filter(|id| land.roads[*id].salt == *salt).collect();
            ids.sort_unstable();
            ids.dedup();
            // 굴의 바닥을 차로의 가운데와 두 가장자리에서 1 m쯤씩 나눈 선분: 몇째 줄인가, 두 끝.
            let mut runs = vec![];
            for &id in &ids {
                let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
                let l = r.length();
                let (dx, dz, n) = ((r.u - r.x) / l, (r.v - r.z) / l, l.ceil().max(1.));
                for (line, q) in [0.5 - r.width / 2., 0., r.width / 2. - 0.5].into_iter().enumerate() {
                    let at = |t: f64| [r.x + dx * t - dz * q, g.a + (g.b - g.a) * t / l, r.z + dz * t + dx * q];
                    runs.extend((0..n as usize).map(|i| (line, [at(l * i as f64 / n), at(l * (i + 1) as f64 / n)])));
                }
            }
            let middle = |[p, q]: &[[f64; 3]; 2]| [(p[0] + q[0]) / 2., (p[2] + q[2]) / 2.];
            let below: Vec<_> = runs.iter().filter_map(|(line, run)| {
                let [x, z] = middle(run);
                let (d, side) = aside(x, z)?;
                // 넓은 노반은 지붕이 있는 데서만 본다. 어귀의 밖에는 옹벽과 비탈이 있다.
                let roofed = || bores.iter().any(|b| matches!(b.near(x, z), (gap, Some(_)) if gap < 0.));
                (side.abs() < *reach && (!wide || roofed())).then_some((*line, *run, d))
            }).collect();
            assert!(!below.is_empty(), "{key} {salt}: 굴이 선로를 건너지 않음");
            let d = below.iter().map(|b| b.2).sum::<f64>() / below.len() as f64;
            let model = track_section(&c, &kit, d - 30., d + 30.).model;
            let stones = [Mat::STONE, ballast(&kit), shoulder_stone(&kit, 0).0];
            let solid = |m: Mat| m == Mat::CEMENT || m == Mat::BASE || wide && stones.contains(&m);
            let walls: Vec<[[f64; 3]; 3]> = Built::of(&model, solid).0.into_iter().map(|t| t.map(|p| p.map(f64::from))).collect();
            let raised = |p: [f64; 3], y: f64| [p[0], p[1] + y, p[2]];
            let mut met = [0; 3];
            // 행당지하보차도는 천장이 2.35 m로 낮다.
            let low = headroom(&land.roads[ids[0]]);
            for (line, [p, q], d) in &below {
                let [x, z] = middle(&[*p, *q]);
                for h in HEIGHTS.into_iter().filter(|h| *h < low) {
                    if walls.iter().any(|t| hits(t, raised(*p, h), raised(*q, h))) {
                        failed.push(format!("{key} {salt} {d:.0} m ({x:.1}, {z:.1}): 도로에서 {h} m 높이가 막힘"));
                    }
                }
                // 지붕의 바로 위에서는 벽을 만난다. 만나지 못하면 벽과 지붕 사이에 틈이 있다.
                let roof = bores.iter().map(|b| b.near(x, z)).min_by(|a, b| a.0.total_cmp(&b.0)).and_then(|(_, roof)| roof);
                if let Some(roof) = roof {
                    let [p, q] = [*p, *q].map(|p| [p[0], roof + 0.02, p[2]]);
                    met[*line] += usize::from(walls.iter().any(|t| hits(t, p, q)));
                }
            }
            println!("{key} {salt}: 벽 밑의 선분 {}, 지붕 바로 위에서 만난 벽 {met:?}", below.len());
            if !wide && met.iter().any(|n| *n < 2) {
                failed.push(format!("{key} {salt}: 지붕 바로 위에서 만난 벽 {met:?}, 두 면이어야 함"));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn streets_pass_under_the_railway() {
    let mut failed = vec![];
    let mut seen = 0;
    for key in lines(ALL) {
        let (_, land) = land(&key, 1.);
        let grade = &land.grade;
        let mut ids: Vec<RoadId> = grade.trenches.keys().copied().collect();
        ids.sort_unstable();
        // 굴마다 이름, 자리, 깊이.
        let mut bores: BTreeMap<i64, (Option<String>, [f64; 2], f64, bool)> = BTreeMap::new();
        let known = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        for id in known.filter(|id| matches!(land.roads[*id].kind, RoadKind::Under { .. })) {
            let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
            let deep = (grade.ground)((r.x + r.u) / 2., (r.z + r.v) / 2.) - (g.a + g.b) / 2.;
            let e = bores.entry(r.salt as i64).or_insert((r.name.as_deref().map(str::to_string), [r.x, r.z], f64::NEG_INFINITY, false));
            e.2 = e.2.max(deep);
            e.3 |= grade.trenches.contains_key(&id);
            if g.blocked() {
                failed.push(format!("{key} 열차 자리에 막힘 {:?} ({:.0}, {:.0}) {:.1} {:.1}", r.name, r.x, r.z, g.a, g.roof));
            }
        }
        seen += bores.len();
        println!("{key}: 지하차도 {}, 그 가운데 땅 밑 {}, 옹벽이 있는 토막 {}", bores.len(), bores.values().filter(|b| b.3).count(), ids.len());
        for (name, [x, z], deep, on) in bores.values() {
            println!("  {} ({x:.0}, {z:.0}) 깊이 {deep:.1}{}", name.as_deref().unwrap_or("이름 없음"), if *on { "" } else { ", 땅 위" });
        }
        // 지붕이 길과 출구 앞의 땅을 덮은 곳(녹천 1번과 대방 6번 출구 앞).
        let mut lids: BTreeMap<i64, (Option<String>, [f64; 2], f64, usize)> = BTreeMap::new();
        for (id, at, over) in seoul_port::scene::underpass::bare_lids(grade) {
            let r = &land.roads[id];
            let e = lids.entry(r.salt as i64).or_insert((r.name.as_deref().map(str::to_string), at, over, 0));
            e.3 += 1;
            if over > e.2 {
                (e.1, e.2) = (at, over);
            }
        }
        for (name, [x, z], over, count) in lids.into_values() {
            failed.push(format!("{key} 지붕이 땅 위로 {over:.1} m 드러남 {} ({x:.0}, {z:.0}), {count}칸", name.as_deref().unwrap_or("이름 없음")));
        }
        let mut tiles: HashMap<(i32, i32), Vec<RoadId>> = HashMap::new();
        let mut nodes: HashMap<[u64; 2], Vec<RoadId>> = HashMap::new();
        for id in &ids {
            let r = &land.roads[*id];
            tiles.entry((((r.x + r.u) / 2. / TILE).floor() as i32, ((r.z + r.v) / 2. / TILE).floor() as i32)).or_default().push(*id);
            for p in [[r.x, r.z], [r.u, r.v]] {
                nodes.entry(p.map(f64::to_bits)).or_default().push(*id);
            }
            let g = grade.profile(*id);
            if g.blocked() {
                failed.push(format!("{key} 내려가는 길이 열차 자리에 막힘 {:?} ({:.0}, {:.0})", r.name, r.x, r.z));
            }
            let slope = (g.a - g.b).abs() / r.length();
            if slope > 0.12 {
                failed.push(format!("{key} 가파름 {:.0}% {:?} ({:.0}, {:.0})", slope * 100., r.name, r.x, r.z));
            }
        }
        // 옹벽이 끝나는 곳은 땅과 만나야 한다.
        for (p, list) in &nodes {
            let [x, z] = p.map(f64::from_bits);
            let r = &land.roads[list[0]];
            if list.len() == 1 && !matches!(r.kind, RoadKind::Under { .. }) {
                let deep = seoul_port::scene::land::Surface::ground(&land.surface, x, z) - grade.known_height(x, z).unwrap_or(f64::INFINITY);
                if deep > 1. {
                    failed.push(format!("{key} 옹벽 끝이 {deep:.1} m 깊이에서 끊김 {:?} ({x:.0}, {z:.0})", r.name));
                }
            }
        }
        for (tile, list) in tiles {
            let mesh = land.surface.mesh(tile);
            let middle = [tile.0, tile.1].map(|k| (f64::from(k) + 0.5) * TILE);
            // 32 m 칸마다 걸친 세모.
            let mut bins: HashMap<(i32, i32), Vec<[[f64; 3]; 3]>> = HashMap::new();
            let bin = |v: f64| (v / 32.).floor() as i32;
            for t in mesh.indices.as_chunks::<3>().0 {
                let t = t.map(|i| {
                    let p = mesh.vertices[i as usize].p();
                    [p.x + middle[0], p.y, p.z + middle[1]]
                });
                let span = |k: usize| t.iter().map(|p| p[k]).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], v| [a.min(v), b.max(v)]).map(bin);
                let ([a, b], [c, d]) = (span(0), span(2));
                (a..=b).flat_map(|i| (c..=d).map(move |j| (i, j))).for_each(|k| bins.entry(k).or_default().push(t));
            }
            for id in list {
                let (r, g) = (&land.roads[id], grade.profile(id));
                let (l, half) = (r.length(), r.width / 2. - 0.2);
                let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
                let mut hits = 0;
                // 토막의 시작에서 잰 거리, 옆, 도로에서 흙까지, 그 자리에서 셈한 땅, 구멍 안인가.
                let mut spots = vec![];
                let clear = seoul_port::scene::underpass::headroom(r) - 0.02;
                for i in 0..(l / 1.5) as usize {
                    let t = 0.75 + i as f64 * 1.5;
                    let y = g.a + (g.b - g.a) * t / l;
                    for q in [-half, -half / 2., 0., half / 2., half] {
                        let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                        let near = bins.get(&(bin(x), bin(z))).into_iter().flatten();
                        let found: Vec<f64> = near.filter_map(|t| height(t, x, z)).filter(|h| *h > y + 0.05 && *h < y + clear).collect();
                        hits += found.len();
                        let soil = seoul_port::scene::land::Surface::ground(&land.surface, x, z) - y;
                        spots.extend(found.iter().map(|h| format!("t {t:.2}/{l:.2} q {q:.2} 흙 {:+.3} 땅 {soil:+.3} 구멍 {}", h - y, land.sunken(x, z))));
                    }
                }
                if hits > 0 {
                    println!("  {key} ({:.1}, {:.1})-({:.1}, {:.1}) 도로 {:.2}→{:.2}: {spots:?}", r.x, r.z, r.u, r.v, g.a, g.b);
                    failed.push(format!("{key} 땅이 낀 자리 {hits}점 {:?} ({:.0}, {:.0})-({:.0}, {:.0}) {:?}", r.name, r.x, r.z, r.u, r.v, grade.trenches[&id].covered));
                }
            }
        }
    }
    failed.iter().for_each(|f| println!("  {f}"));
    assert!(seen > 40, "지하차도가 너무 적다: {seen}");
    assert!(failed.is_empty(), "{}곳", failed.len());
}
