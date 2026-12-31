//! 레일이 한 선로에서 옆 선로로 건너뛰지 않는지 본다. 선로를 나타내는 거리가 한 단면에서 다른 선로의 것으로 바뀌면,
//! 앞뒤의 두 점을 이은 레일이 침목 위를 가로지른다. 그려진 레일의 삼각형을 그대로 읽는다.
use super::clearance::{Stretch, extent, line_one_train, seoul_expresses};
use super::{FILES, land, lines};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Material, Surfaces};
use seoul_port::scene::land::Land;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::wayside::{cross_section, road_axes};
use seoul_port::scene::wide_yards::suwon_main;
use seoul_port::scene::way::{far_siding_at, gap_at, siding_at, track_section};
use seoul_port::seoul::map::l1::{open_roads, under, yard_links};
use std::sync::Arc;

const SECTION: f64 = 60.;
/// 가장 급한 분기기(5번)의 기울기 1/5에 굽은 곳의 여유를 더한 값. 추정.
const STEEP: f64 = 0.25;
/// 레일 머리의 폭보다 넉넉히 넓은 옆 이동.
const ASIDE: f64 = 0.3;

/// 레일을 읽는 폭. 판정은 `NEAR`까지만 한다. 거기까지만 읽으면, 가장자리를 비스듬히 넘어가는 레일의 다음 마디가 없어
/// 끊긴 것으로 보인다.
const READ: f64 = 60.;
/// 이보다 멀리 있는 레일은 판정하지 않는다.
const NEAR: f64 = 40.;

/// 텅레일의 끝보다 크게 꺾인 레일. 분기기의 텅레일은 1/20보다 완만하게 벌어진다. 추정.
const KINK: f64 = 0.12;

/// 면 `q`가 거리 `d`를 지나 양쪽으로 이어지면, 거기서의 옆 자리와 높이. 가장 긴 변에서 잰다.
fn passing(q: &[[f64; 3]; 3], d: f64) -> Option<[f64; 2]> {
    let long = |[i, j]: &[usize; 2]| (q[*j][0] - q[*i][0]).hypot(q[*j][1] - q[*i][1]);
    let [i, j] = [[0, 1], [1, 2], [2, 0]].into_iter().max_by(|a, b| long(a).total_cmp(&long(b))).unwrap();
    let (a, b) = (q[i], q[j]);
    let inside = a[0].min(b[0]) < d && d < a[0].max(b[0]);
    inside.then(|| [1, 2].map(|k| a[k] + (b[k] - a[k]) * (d - a[0]) / (b[0] - a[0])))
}

/// 이 면의 두 끝에 닿은 다른 레일과 이룬 꺾임 가운데 큰 것. 입체로 건너는 선로는 비스듬해도 앞뒤가 매끈하게 이어진다.
/// `rails`에는 이웃 토막의 레일도 들어 있다. 토막의 끝(`bounds`)에서 배경 선로로 이어지는 것은 세지 않는다. 토막 안에서 어디에도 닿지 않는 비스듬한 레일은 튄 것이다.
///
/// 구로 남쪽의 갈림은 선로마다 제 거리로 토막을 끊는다. 비스듬한 선로가 끊긴 데는 이 열차의 단면으로 토막의 끝에서 수십 m
/// 떨어져 있고, 앞뒤 토막의 레일이 거기서 3 m를 겹친다(`guro_links.rs`의 `LAP`). 그래서 끝끼리 만나지 않고 다른 토막의 레일이
/// 그 끝을 지나간다. 같은 자리와 높이로 지나가는 레일도 닿은 것으로 보고, 꺾임은 똑같이 잰다.
fn kink(at: &[[f64; 3]; 3], rails: &[[[f64; 3]; 3]], bounds: [f64; 2]) -> f64 {
    let ((a, z), (l, r)) = (extent(at, 0), extent(at, 1));
    // 가장 긴 두 변의 하나가 레일의 방향이다.
    let way = |p: &[[f64; 3]; 3]| {
        let sides = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| (p[j][0] - p[i][0], p[j][1] - p[i][1]));
        let long = sides.into_iter().max_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1))).unwrap();
        (long.1 / long.0).atan()
    };
    let own = way(at);
    let ends = [a, z].map(|d| {
        let [_, x, y0] = *at.iter().min_by(|p, q| (p[0] - d).abs().total_cmp(&(q[0] - d).abs())).unwrap();
        let touching = rails.iter().filter(|q| {
            let ((b, y), (m, s)) = (extent(*q, 0), extent(*q, 1));
            // 같은 면의 다른 삼각형은 두 끝이 같다.
            let same = (b - a).abs() < 0.05 && (y - z).abs() < 0.05 && (m - l).abs() < 0.2 && (s - r).abs() < 0.2;
            let ends = || q.iter().any(|p| (p[0] - d).abs() < 0.2 && (p[1] - x).abs() < 0.2);
            let passes = || passing(q, d).is_some_and(|[u, h]| (u - x).abs() < 0.2 && (h - y0).abs() < 0.1);
            !same && y - b > 0.5 && (ends() || passes())
        });
        let off = touching.map(|q| (way(q) - own).abs()).fold(f64::INFINITY, f64::min);
        if bounds.iter().any(|b| (b - d).abs() < 1.) && off.is_infinite() { 0. } else { off }
    });
    ends.into_iter().fold(0., f64::max)
}
/// 가로지른 레일: 거리와 좌우의 두 끝.
fn jumps(built: &Stretch, around: &[Stretch], bounds: [f64; 2]) -> Vec<[f64; 4]> {
    let mut out: Vec<[f64; 4]> = vec![];
    let rails: Vec<_> = around.iter().chain([built]).flat_map(|b| &b.pieces).filter(|p| p.material == Mat::CHROME).map(|p| p.at).collect();
    for p in built.pieces.iter().filter(|p| p.material == Mat::CHROME) {
        let ((a, z), (l, r), (low, high)) = (extent(&p.at, 0), extent(&p.at, 1), extent(&p.at, 2));
        // 세운 거울이나 표지의 면은 레일이 아니다.
        if r - l < ASIDE || r - l < STEEP * (z - a) || high - low > 0.5 || l.abs().min(r.abs()) > NEAR {
            continue;
        }
        if kink(&p.at, &rails, bounds) < KINK {
            continue;
        }
        match out.iter_mut().find(|q| a <= q[1] + 0.5 && z >= q[0] - 0.5) {
            Some(q) => *q = [q[0].min(a), q[1].max(z), q[2].min(l), q[3].max(r)],
            None => out.push([a, z, l, r]),
        }
    }
    out
}
fn along(name: &str, c: &Arc<Course>, kit: &Arc<Surfaces>, want: impl Fn(f64) -> bool) -> Vec<String> {
    let mut found = vec![];
    for i in 0..(c.length / SECTION).ceil() as usize {
        let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
        if z - a < 1. || !want((a + z) / 2.) {
            continue;
        }
        // 땅에서 잰다. 대방에서는 완행과 급행 사이의 배치가 땅의 네 배까지 늘어나, 그 밑을 곧게 지나는 경부 본선이 배치의 좌표로는 1 m에
        // 1.15 m씩 옆으로 가다 꺾인다. 화면에 놓이는 것은 땅의 자리다.
        let part = |from: f64, to: f64| Stretch::on_land_within(&track_section(c, kit, from, to).model, c, a, z, READ);
        let built = part(a, z);
        // 비스듬히 멀어지는 선로는 그 선로에 직각으로 잘려, 토막의 끝에서 몇 m 떨어져 끝난다. 앞뒤 두 토막까지 놓고 이어지는지 본다.
        // 비스듬한 레일이 있는 토막에서만 이웃을 짓는다.
        let mut found_here = jumps(&built, &[], [a, z]);
        if !found_here.is_empty() {
            let around: Vec<Stretch> = [-2., -1., 1., 2.].map(|k| (a + k * SECTION, c.length.min(a + (k + 1.) * SECTION))).into_iter().filter(|(u, v)| *u >= 0. && v - u > 1.).map(|(u, v)| part(u, v)).collect();
            found_here = jumps(&built, &around, [a, z]);
        }
        for [u, v, l, r] in found_here {
            let (d, st) = ((u + v) / 2., c.nearest((u + v) / 2.));
            let p = c.frame(d);
            let near = [-1., 0., 1.].map(|e| {
                let open = open_roads(c, d + e).map(|r| r.map(|[x, _]| (x * 100.).round() / 100.));
                format!("{:.2}/{:.2}/{:.2}/{open:?}", gap_at(c, d + e), siding_at(c, d + e), far_siding_at(c, d + e))
            });
            found.push(format!(
                "{name}: {} {:+.1} m [{:.1}, {:.1}]에서 {:.1} m 앞으로 가는 동안 땅에서 옆 {l:+.2}~{r:+.2} m, 배치의 간격 {}",
                st.stop.name, (d - st.d) * c.dir, p.x, p.z, v - u, near.join(" ")
            ));
        }
    }
    found
}

/// 두 토막이 겹쳐 놓은 레일은 이어진 것이고, 옆 선로로 튄 레일은 겹쳐 있어도 튄 것이다.
#[test]
fn a_cut_rail_goes_on_but_a_jump_does_not() {
    /// 두 점을 이은 레일 머리의 두 면.
    fn rail([a, l]: [f64; 2], [z, r]: [f64; 2], y: f64) -> [[[f64; 3]; 3]; 2] {
        const HALF: f64 = 0.0335;
        let p = [[a, l - HALF, y], [a, l + HALF, y], [z, r + HALF, y], [z, r - HALF, y]];
        [[p[0], p[1], p[2]], [p[0], p[2], p[3]]]
    }
    let bounds = [0., 60.];
    let worst = |own: [[[f64; 3]; 3]; 2], around: &[[[[f64; 3]; 3]; 2]]| {
        let all: Vec<_> = around.iter().chain([&own]).flatten().copied().collect();
        own.iter().map(|p| kink(p, &all, bounds)).fold(0., f64::max)
    };
    // 기울기 0.3의 한 선로를 거리 31.5에서 끊고 앞뒤로 1.5 m씩 늘였다.
    let on = |d: f64| [d, 10. + 0.3 * d];
    let (before, cut) = (rail(on(25.), on(30.), 0.), rail(on(30.), on(33.), 0.));
    let (over, after) = (rail(on(30.), on(35.), 0.), rail(on(35.), on(40.), 0.));
    assert!(worst(cut, &[before, over, after]) < KINK);
    // 다음 토막의 레일이 없거나 다른 높이에 있으면 이어지지 않는다.
    assert!(worst(cut, &[before]) > KINK);
    assert!(worst(cut, &[before, rail(on(30.), on(35.), -5.), after]) > KINK);
    // 곧은 두 선로 사이를 4 m 가는 동안 건너뛴 레일. 가운데에서 두 토막이 겹쳐도 두 끝에서 꺾인다.
    let (left, right) = (rail([20., 0.], [30., 0.], 0.), rail([34., 4.], [44., 4.], 0.));
    let across = |d: f64| [d, d - 30.];
    assert!(worst(rail(across(30.), across(34.), 0.), &[left, right]) > KINK);
    assert!(worst(rail(across(30.), across(33.), 0.), &[left, right, rail(across(31.), across(34.), 0.)]) > KINK);
    assert!(worst(rail(across(31.), across(34.), 0.), &[left, right, rail(across(30.), across(33.), 0.)]) > KINK);
    // 건너뛴 레일의 끝을 곧은 레일이 지나가도 마찬가지다.
    assert!(worst(rail(across(30.), across(34.), 0.), &[rail([20., 0.], [50., 0.], 0.), rail([10., 4.], [44., 4.], 0.)]) > KINK);
}

#[test]
fn no_rail_jumps_to_the_next_road_before_the_seoul_express() {
    let kit = Surfaces::open();
    let mut found = vec![];
    for c in seoul_expresses() {
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (a, z) = (at("133"), at("P142"));
        found.extend(along(&format!("서울 급행 {}", c.dir), &c, &kit, |d| (a.min(z)..a.max(z)).contains(&d)));
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

#[test]
fn no_rail_jumps_to_the_next_road() {
    let every: Vec<String> = FILES.net.iter().map(|l| l.code.to_string()).collect();
    let usual: Vec<&str> = every.iter().map(String::as_str).collect();
    let mut found = vec![];
    for key in lines(&usual) {
        let kit = Surfaces::open();
        // 앱에서는 거리의 나무가 올리는 재질이다. 없으면 풀을 심는 노선에서 멈춘다.
        kit.set("Seoul foliage", Material::standard());
        for dir in [1., -1.] {
            let (c, _ground) = land(&key, dir);
            found.extend(along(&format!("{key} {dir}"), &c, &kit, |_| true));
        }
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 레일은 다른 레일에 닿거나 막다른 선로의 끝에서만 끊긴다. 남영 북쪽의 건넘선에서, 토막이 다르거나 배경 선로로 놓인
/// 분기의 레일이 본선에 닿기 전에 뭉툭하게 끝나는 자리를 찾는다.
#[test]
fn no_rail_ends_between_the_sleepers_north_of_namyeong() {
    use seoul_port::scene::geometry::Batch;
    use std::collections::HashSet;
    /// 재는 간격과, 한 간격에 레일이 옆으로 옮겨 갈 수 있는 거리.
    const BY: f64 = 0.5;
    const DRIFT: f64 = 0.06;
    /// 재는 폭. 가장자리에서 드나드는 레일은 세지 않는다.
    const WIDE: f64 = 8.;
    /// 레일 두 줄이 닿은 것으로 보는 거리. 텅레일의 끝이 기본레일에 붙는 폭이다.
    const TOUCH: f64 = 0.16;
    let kit = Surfaces::open();
    let mut found = vec![];
    // 완행의 장면도 본다. 완행 상행에서 갈라지는 두 선로는 그 바로 앞에서 시작한다.
    let locals = [1., -1.].map(|dir| line_one_train("일반", dir));
    let all = seoul_expresses().into_iter().map(|c| ("서울 급행", c)).chain(locals.into_iter().map(|c| ("완행", c)));
    for (name, c) in all {
        let ground = super::land_of(&c);
        let inside = |d: f64| {
            let p = c.frame(d);
            (1700. ..2120.).contains(&p.z) && p.x.abs() < 1000. && !c.tunnel(d)
        };
        let at: Vec<f64> = (0..(c.length / BY) as usize).map(|i| i as f64 * BY + 0.05).filter(|d| inside(*d)).collect();
        let (from, to) = (at[0], at[at.len() - 1]);
        let mut models = vec![];
        for i in (from / SECTION) as usize..=(to / SECTION) as usize {
            models.push(track_section(&c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model);
        }
        let cells: HashSet<_> = at.iter().flat_map(|d| {
            let p = c.frame(*d);
            [-30., 30.].map(|x| (((p.x + x) / 250.).floor() as i32, (p.z / 250.).floor() as i32))
        }).collect();
        for cell in cells {
            let b = Batch::new(&ground.course, &kit, "");
            ground.sidetracks(&b, cell);
            models.push(b.finish());
        }
        let parts: Vec<Stretch> = models.iter().map(|m| Stretch::new(m, &c, from, to)).collect();
        let rails = |d: f64| {
            let mut all: Vec<(f64, usize)> = parts.iter().enumerate().flat_map(|(i, p)| p.rails(d).into_iter().map(move |r| (r, i))).filter(|(r, _)| r[0].abs() < 9. && r[1].abs() < 0.3).map(|(r, i)| (r[0], i)).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            all
        };
        let rows: Vec<Vec<(f64, usize)>> = at.iter().map(|d| rails(*d)).collect();
        println!("== {name} {:+}, 길이 {:.1} m", c.dir, c.length);
        for (d, row) in at.iter().zip(&rows).step_by(10) {
            let text: Vec<String> = row.iter().map(|(x, i)| format!("{x:+.2}{}", if parts.len() - *i <= models.len() - ((to / SECTION) as usize - (from / SECTION) as usize + 1) { "b" } else { "" })).collect();
            println!("{:+} z {:.1}: {}", c.dir, c.frame(*d).z, text.join(" "));
        }
        for (k, pair) in rows.windows(2).enumerate() {
            for (one, two, d, what) in [(&pair[0], &pair[1], at[k], "끝남"), (&pair[1], &pair[0], at[k + 1], "시작함")] {
                for (j, (x, _)) in one.iter().enumerate() {
                    let next = if what == "끝남" { at[k + 1] } else { at[k] };
                    // 두 레일이 만나는 자리는 한 줄로 이어 붙어 `rails`가 넓은 것으로 보고 뺀다.
                    let met = || parts.iter().any(|p| p.across(next, |m| m == Mat::CHROME).iter().any(|[a, b]| a[0] - DRIFT < *x && b[0] + DRIFT > *x && a[1].abs() < 0.3));
                    // 비스듬한 레일의 두 토막은 끝의 면이 어긋나, 이음에 꼭 맞은 단면에서는 비어 보인다. 12 cm 앞뒤에 있으면 이어진 것이다.
                    let joined = || [-0.12, 0.12].iter().any(|e| rails(next + e).iter().any(|(y, _)| (x - y).abs() < DRIFT + 0.02));
                    let goes_on = x.abs() > WIDE || two.iter().any(|(y, _)| (x - y).abs() < DRIFT) || met() || joined();
                    let touches = one.iter().enumerate().any(|(i, (y, _))| i != j && (x - y).abs() < TOUCH);
                    if !goes_on && !touches {
                        let p = c.frame(d);
                        found.push(format!("{name} {:+}(길이 {:.1} m): z {:.1}, 옆 {x:+.2} m에서 {what}", c.dir, c.length, p.z));
                    }
                }
            }
        }
    }
    println!("{}", found.join("\n"));
    assert!(found.is_empty(), "{}곳", found.len());
}

/// 남영 북쪽의 X자 건넘선은 두 갈래의 레일이 모두 보이는 침목에 놓인다. 본선과 배경 선로의 자갈이 두 본선 사이를 메우며 그 침목을
/// 묻어, 레일이 자갈 위에 놓인 것처럼 보였다. 본선이 배경 선로로 바뀌는 z 1,875 m의 양쪽을 다 본다.
#[test]
fn the_scissors_north_of_namyeong_rest_on_ties_above_the_ballast() {
    use seoul_port::material::mat;
    use seoul_port::scene::geometry::Batch;
    use std::collections::HashSet;
    /// 건넘선 두 갈래의 마디(지도의 z, x). 그린 자리와 0.1 m 안에서 같다.
    const ROADS: [[[f64; 2]; 6]; 2] = [
        [[1839., -603.6], [1853.1, -604.2], [1867.2, -604.8], [1881.4, -605.4], [1898.8, -606.1], [1916.3, -606.8]],
        [[1839.3, -608.1], [1853.3, -607.2], [1867.3, -606.3], [1881.4, -605.4], [1898.8, -604.2], [1916.3, -603.1]],
    ];
    /// 침목 두 칸. 이만큼 가는 동안 레일 밑에 보이는 침목이 하나는 있어야 한다.
    const TWO: f64 = 1.25;
    const BY: f64 = 0.1;
    let kit = Surfaces::open();
    let (mut seen, mut bad) = (0, vec![]);
    let locals = [1., -1.].map(|dir| line_one_train("일반", dir));
    let all = seoul_expresses().into_iter().map(|c| ("서울 급행", c)).chain(locals.into_iter().map(|c| ("완행", c)));
    for (name, c) in all {
        let ground = super::land_of(&c);
        let inside = |d: f64| {
            let p = c.frame(d);
            (1844. ..1912.).contains(&p.z) && p.x.abs() < 1000. && !c.tunnel(d)
        };
        let at: Vec<f64> = (0..(c.length / BY) as usize).map(|i| i as f64 * BY + 0.03).filter(|d| inside(*d)).collect();
        let (from, to) = (at[0], at[at.len() - 1]);
        let sections = (from / SECTION) as usize..=(to / SECTION) as usize;
        let mut models: Vec<_> = sections.map(|i| track_section(&c, &kit, i as f64 * SECTION, (i + 1) as f64 * SECTION).model).collect();
        let cells: HashSet<_> = at.iter().flat_map(|d| {
            let p = c.frame(*d);
            [-30., 30.].map(|x| (((p.x + x) / 250.).floor() as i32, (p.z / 250.).floor() as i32))
        }).collect();
        for cell in cells {
            let b = Batch::new(&ground.course, &kit, "");
            ground.sidetracks(&b, cell);
            models.push(b.finish());
        }
        let parts: Vec<Stretch> = models.iter().map(|m| Stretch::new(m, &c, from, to)).collect();
        let top = |d: f64, x: f64, wanted: &dyn Fn(Mat) -> bool| {
            let cuts = parts.iter().flat_map(|p| p.across(d, wanted)).filter(|[p, q]| p[0] < x && x < q[0]);
            cuts.map(|[p, q]| p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0])).filter(|y| y.abs() < 0.5).fold(f64::NEG_INFINITY, f64::max)
        };
        // 단면 `d`에서 갈래가 지나는 옆 자리.
        let across = |road: &[[f64; 2]; 6], d: f64| {
            let p = c.frame(d);
            let local = |[z, x]: [f64; 2]| [(x - p.x) * p.dx + (z - p.z) * p.dz, (z - p.z) * p.dx - (x - p.x) * p.dz];
            road.windows(2).find_map(|w| {
                let ([u, a], [v, b]) = (local(w[0]), local(w[1]));
                (u * v <= 0. && u != v).then(|| p.flat(a + (b - a) * u / (u - v)) * c.layout_sign(d))
            })
        };
        for (which, road) in ROADS.iter().enumerate() {
            for rail in [-0.751, 0.751] {
                for span in at.chunks_exact((TWO / BY).round() as usize) {
                    seen += 1;
                    let over = |d: &f64| {
                        let x = across(road, *d)? + rail;
                        let stone = top(*d, x, &|m| [mat("track-ballast"), mat("yard-ballast"), mat("ballast")].contains(&m));
                        Some(top(*d, x, &|m| m == Mat::SLEEPER) - stone)
                    };
                    let best = span.iter().filter_map(over).fold(f64::NEG_INFINITY, f64::max);
                    if best <= 0. {
                        let p = c.frame(span[0]);
                        bad.push(format!("{name} {:+}: 갈래 {which}, 레일 {rail:+}, z {:.1}: 침목이 자갈보다 {:.1} mm", c.dir, p.z, best * 1000.));
                    }
                }
            }
        }
    }
    println!("견준 자리 {seen}, 침목이 보이지 않는 자리 {}", bad.len());
    assert!(seen > 600, "{seen}");
    assert!(bad.is_empty(), "{}곳\n{}", bad.len(), bad.join("\n"));
}

/// 한 단면에서 잘린 면들(`Stretch::across`)을 레일 머리마다 묶은 가운데와 윗면. 한 레일의 면들은 끝점을 나누고, 엇갈리는 두 레일은 겹쳐
/// 있어도 나누지 않는다. `Stretch::rails`는 겹친 두 머리를 한 레일로 읽어, 크로싱에서는 가운데가 두 레일의 사이로 옮겨 간다.
fn single_heads(cuts: Vec<[[f64; 2]; 2]>) -> Vec<[f64; 2]> {
    /// 같은 끝점으로 볼 거리.
    const SAME: f64 = 1e-5;
    /// `Stretch::rails`와 같은 폭의 한도.
    const WIDEST: f64 = 0.12;
    let touch = |p: &[f64; 2], q: &[f64; 2]| (p[0] - q[0]).abs() < SAME && (p[1] - q[1]).abs() < SAME;
    let mut heads: Vec<Vec<[f64; 2]>> = vec![];
    for cut in cuts {
        let (mine, rest): (Vec<_>, Vec<_>) = heads.into_iter().partition(|head| head.iter().any(|p| cut.iter().any(|q| touch(p, q))));
        heads = rest;
        heads.push(mine.into_iter().flatten().chain(cut).collect());
    }
    let read = |head: Vec<[f64; 2]>| {
        let ((l, r), (_, top)) = (extent2(&head, 0), extent2(&head, 1));
        (r - l < WIDEST).then_some([(l + r) / 2., top])
    };
    heads.into_iter().filter_map(read).collect()
}
fn extent2(points: &[[f64; 2]], k: usize) -> (f64, f64) {
    points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), p| (a.min(p[k]), z.max(p[k])))
}
/// 이음 `d`에서 `way` 쪽 토막의 레일을 이음까지 곧게 늘린 자리. `heads`는 그 토막의 한 단면에 있는 레일들이다. 크로싱에서는 옆 레일이
/// 제 레일보다 가까울 수 있어, 세 단면에서 가장 곧게 이어지는 것을 제 레일로 본다.
fn ends_at(heads: impl Fn(f64) -> Vec<[f64; 2]>, d: f64, way: f64, wide: f64) -> Vec<[f64; 2]> {
    /// 0.5 m를 가는 동안 레일이 옮겨 갈 수 있는 거리.
    const NEXT: f64 = 0.15;
    let [near, far, farther] = [0.3, 0.8, 1.3].map(|u| heads(d + way * u));
    let gap = |p: &[f64; 2], q: &[f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    let end = |r: [f64; 2]| {
        // 셋째 단면에 이어지는 레일이 없으면 가까운 것을 고른다.
        let bend = |q: &[f64; 2]| {
            let on = [0, 1].map(|k| 2. * q[k] - r[k]);
            farther.iter().filter(|s| gap(s, q) < NEXT).map(|s| gap(s, &on)).fold(f64::INFINITY, f64::min)
        };
        let next = far.iter().filter(|q| gap(q, &r) < NEXT);
        let q = next.min_by(|a, b| bend(a).total_cmp(&bend(b)).then(gap(a, &r).total_cmp(&gap(b, &r))))?;
        Some([0, 1].map(|k| r[k] + (r[k] - q[k]) * 0.6))
    };
    near.iter().copied().filter(|r| r[0].abs() < wide).filter_map(end).collect()
}

/// 이음이 크로싱에 걸려도 곧게 이어지는 두 선로는 어긋난 것으로 세지 않고, 이음에서 3 cm 옮겨 간 선로는 센다. 굽이에서는 선로마다 따로
/// 기울어 만나는 두 레일의 높이가 다르다. 남영 남쪽의 구내에서 두 머리를 한 레일로 읽던 때는, 이어진 레일이 옆으로 2.3 cm 어긋난 것으로
/// 적혔다.
#[test]
fn a_joint_in_a_crossing_is_read_rail_by_rail() {
    /// `way::whole_rail`의 레일 머리.
    static HEAD: [[f64; 2]; 6] = [[-0.0335, -0.013], [-0.032, -0.004], [-0.02, 0.], [0.022, 0.], [0.033, -0.004], [0.0335, -0.013]];
    let cut = |[x, y]: [f64; 2]| HEAD.windows(2).map(move |w| [w[0], w[1]].map(|p| [x + p[0], y + p[1]]));
    let apart = |left: &[[f64; 2]], right: &[[f64; 2]]| {
        let off = |r: &[f64; 2]| right.iter().map(|q| (q[0] - r[0]).abs().max((q[1] - r[1]).abs())).fold(f64::INFINITY, f64::min);
        left.iter().map(off).fold(0., f64::max)
    };
    for cant in [0., 0.03, 0.06, 0.1] {
        for i in -100..=100 {
            // 이음에서 두 레일의 사이. 갈라지는 선로는 1 m에 5.8 cm씩 벌어진다.
            let start = f64::from(i) * 0.001 + 0.0003;
            let rails = |shift: f64| move |e: f64| [[0., -cant / 2.], [start + 0.058 * e + if e > 0. { shift } else { 0. }, cant / 2.]];
            let ends = |shift: f64, way: f64| ends_at(|e| single_heads(rails(shift)(e).into_iter().flat_map(cut).collect()), 0., way, 9.);
            let (left, right) = (ends(0., -1.), ends(0., 1.));
            assert_eq!((left.len(), right.len()), (2, 2), "{cant} {start}");
            assert!(apart(&left, &right) < 0.005, "{cant} {start}: {left:?} {right:?}");
            // 기울지 않은 두 레일이 2 cm 안에 겹치면, 옮겨 간 자리도 옆 레일에서 2 cm 안이라 자리만으로는 가를 수 없다.
            if cant == 0. && start.abs() <= 0.02 {
                continue;
            }
            let moved = ends(0.03, 1.);
            assert!(apart(&left, &moved).max(apart(&moved, &left)) > 0.02, "{cant} {start}: {left:?} {moved:?}");
        }
    }
}

/// 토막이 이어지는 자리에서 앞 토막의 레일과 뒤 토막의 레일이 옆이나 위로 어긋난 자리와, 맞은편에 레일이 없는 자리의 수.
/// 두 토막의 레일을 이음까지 곧게 늘려 견준다. 레일의 면은 짓는 선로에 직각으로 끝나, 이음에서 바로 재면 비어 있다.
fn joints(name: &str, c: &Arc<Course>, kit: &Arc<Surfaces>, want: impl Fn(f64) -> bool) -> (usize, usize, Vec<String>) {
    /// 레일마다 허용하는 어긋남.
    const APART: f64 = 0.02;
    /// 같은 레일로 보는 거리.
    const SAME: f64 = 0.3;
    const WIDE: f64 = 9.;
    let built = |i: usize| {
        let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
        Stretch::new(&track_section(c, kit, a, z).model, c, a, z)
    };
    let ends = |part: &Stretch, d: f64, way: f64| ends_at(|d| single_heads(part.across(d, |m| m == Mat::CHROME)), d, way, WIDE);
    // 어긋난 레일의 둘레에서 두 토막이 저마다 어느 선로를 그리려 했는지.
    let axes = |d: f64, x: f64| -> Vec<f64> { road_axes(c, d, true).into_iter().filter(|q| (q - x).abs() < 2.5).collect() };
    let (mut seen, mut alone, mut found) = (0, 0, vec![]);
    let mut before: Option<(usize, Stretch)> = None;
    for i in 1..(c.length / SECTION).ceil() as usize {
        let d = i as f64 * SECTION;
        if !want(d) || c.length - d < 2. {
            continue;
        }
        let one = before.take().filter(|(k, _)| *k == i - 1).map_or_else(|| built(i - 1), |(_, part)| part);
        let two = built(i);
        let (left, right) = (ends(&one, d, -1.), ends(&two, d, 1.));
        for (from, to) in [(&left, &right), (&right, &left)] {
            for r in from {
                seen += 1;
                let gap = |q: &[f64; 2]| (q[0] - r[0]).abs().max((q[1] - r[1]).abs());
                let Some(q) = to.iter().min_by(|a, b| gap(a).total_cmp(&gap(b))).filter(|q| gap(q) < SAME) else {
                    alone += 1;
                    continue;
                };
                // 한 이음은 앞 토막에서 한 번만 적는다.
                if gap(q) > APART && std::ptr::eq(from, &left) {
                    if gap(q) > 0.1 {
                        for e in [-40., -20., -10., -5., -2., -0.8, -0.3, 0.3, 0.8, 2., 5., 10., 20., 40.] {
                            let part = if e < 0. { &one } else { &two };
                            let near = |x: f64| part.rails(d + e).into_iter().map(|q| q[0]).filter(|q| (q - x).abs() < 1.2).collect::<Vec<_>>();
                            println!("  이음에서 {e:+.1} m: 레일 {:.3?}, 표 {:.3?}", near(r[0]), axes(d + e, r[0]));
                        }
                    }
                    let (st, p) = (c.nearest(d), c.frame(d));
                    found.push(format!(
                        "{name}: {} {:+.1} m [{:.1}, {:.1}] 옆 {:+.2} m의 레일이 옆으로 {:+.1} cm, 위로 {:+.1} cm, 표의 선로 앞 {:.2?} 뒤 {:.2?}",
                        st.stop.name, (d - st.d) * c.dir, p.x, p.z, r[0], (q[0] - r[0]) * 100., (q[1] - r[1]) * 100.,
                        axes(d - 0.5, r[0]), axes(d + 0.5, r[0])
                    ));
                }
            }
        }
        before = Some((i, two));
    }
    println!("{name}: 레일의 끝 {seen}개를 봄, 맞은편에 레일이 없는 끝 {alone}개, 어긋난 이음 {}개", found.len());
    (seen, alone, found)
}

#[test]
fn rails_meet_where_the_sections_join_before_the_seoul_express() {
    let kit = Surfaces::open();
    let (mut seen, mut found) = (0, vec![]);
    for c in seoul_expresses() {
        // 땅과 이웃 선로의 자료를 읽어 둔다.
        let _ground = super::land_of(&c);
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (a, z) = (at("133"), at("P142"));
        let (n, _, list) = joints(&format!("서울 급행 {}", c.dir), &c, &kit, |d| (a.min(z)..a.max(z)).contains(&d));
        seen += n;
        found.extend(list);
    }
    assert!(seen > 0, "본 레일이 없습니다");
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

#[test]
#[ignore = "모든 노선의 토막을 짓는다"]
fn rails_meet_where_the_sections_join() {
    let every: Vec<String> = FILES.net.iter().map(|l| l.code.to_string()).collect();
    let usual: Vec<&str> = every.iter().map(String::as_str).collect();
    let (mut seen, mut found) = (0, vec![]);
    for key in lines(&usual) {
        let kit = Surfaces::open();
        // 굴의 어귀에 심는 관목의 재질. 없으면 재지 못하고 멈춘다.
        kit.set("Seoul foliage", Material::standard());
        for dir in [1., -1.] {
            let (c, _ground) = land(&key, dir);
            let (n, _, list) = joints(&format!("{key} {dir}"), &c, &kit, |_| true);
            seen += n;
            found.extend(list);
        }
    }
    assert!(seen > 0, "본 레일이 없습니다");
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 서울 급행이 달리는 길의 한가운데에 레일 두 줄이 정말로 그려져 있는가. 어느 선형이 선로를 짓는지는 묻지 않고, 그려진
/// 삼각형과 열차의 자리만 견준다. 남영 북쪽의 건넘선에서는 5 m마다 두 자리를 적는다. 배치의 좌표는 땅에서 줄거나 늘고 열차의
/// 단면은 줄기에 직각이므로, 두 레일의 자리는 땅에서, 제 선로에 직각으로 잰다. 레일도 땅에서 읽는다(`Stretch::on_land`). 배치로
/// 읽던 때는 완행과 비스듬한 대방의 두 자리에서, 제자리에 그려진 레일의 머리가 넓게 늘어나 없는 것으로 세였다.
#[test]
fn the_seoul_express_runs_between_the_rails_that_are_drawn() {
    /// 다른 시험과 같은 한도.
    const APART: f64 = 0.05;
    let kit = Surfaces::open();
    let mut found = vec![];
    for c in seoul_expresses() {
        let _ground = super::land_of(&c);
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
        let (seoul, namyeong, end) = (at("133") + c.dir * 5., at("134"), at("P142"));
        let half = (c.line.train.gauge + 0.067) / 2.;
        let mut parts: Option<(usize, Stretch)> = None;
        let (mut seen, mut most) = (0, (0., 0.));
        for k in (seoul.min(end) / 5.).ceil() as usize..(seoul.max(end) / 5.) as usize {
            // 토막의 끝을 비켜 잰다.
            let d = k as f64 * 5. + 1.;
            let i = (d / SECTION) as usize;
            if parts.as_ref().is_none_or(|(n, _)| *n != i) {
                let (a, z) = (i as f64 * SECTION, c.length.min((i + 1) as f64 * SECTION));
                parts = Some((i, Stretch::on_land(&track_section(&c, &kit, a, z).model, &c, a, z)));
            }
            let rails = parts.as_ref().unwrap().1.rails(d);
            let near = |x: f64| rails.iter().filter(|r| r[1].abs() < 0.3).map(|r| r[0]).min_by(|p, q| (p - x).abs().total_cmp(&(q - x).abs()));
            // 분기기에서 두 레일이 만난 자리는 한 줄로 이어져 `rails`가 뺀다. 레일의 윗면이 바퀴 자리를 덮으면 레일이 있는 것이다.
            let faces = parts.as_ref().unwrap().1.across(d, |m| m == Mat::CHROME);
            let under = |x: f64| faces.iter().any(|[a, b]| a[0] <= x && b[0] >= x && a[1].abs() < 0.3);
            let wheel = |x: f64| near(x).filter(|r| (r - x).abs() < 0.2).or_else(|| under(x).then_some(x));
            let (p, back) = (c.frame(d), (d - namyeong) * c.dir);
            let (side, u, v) = (c.layout_sign(d), c.frame(d - 1.), c.frame(d + 1.));
            // 이 선로가 단면과 이루는 기울기 때문에 단면에서 궤간이 넓어지는 배수.
            let (ahead, aside) = ((v.x - u.x) * p.dx + (v.z - u.z) * p.dz, (v.z - u.z) * p.dx - (v.x - u.x) * p.dz);
            let wide = 1f64.hypot(aside / ahead);
            let pair = wheel(-half * wide).zip(wheel(half * wide)).map(|(l, r)| (l / wide, r / wide));
            // 상행은 거리가 커지는 쪽이 서울역이다.
            let away = if (seoul - namyeong) > 0. { d - namyeong } else { namyeong - d };
            seen += 1;
            let off = pair.map_or(f64::INFINITY, |(l, r)| ((l + half).abs()).max((r - half).abs()));
            if off > most.0 {
                most = (off, d);
            }
            if (890. ..=1000.).contains(&away) {
                let middle = pair.map(|(l, r)| {
                    let q = c.place(d, p.flat((l + r) / 2. * wide * side), 0.);
                    [q.x, q.z]
                });
                println!("{:+} 남영에서 서울역 쪽으로 {away:.0} m: 열차 [{:.3}, {:.3}], 레일의 가운데 {middle:.3?}, 레일 두 줄 {pair:.3?}", c.dir, p.x, p.z);
            }
            if off > APART {
                let st = c.nearest(d);
                found.push(format!("서울 급행 {:+}: {} {:+.0} m(남영 {back:+.0} m) [{:.1}, {:.1}] 레일 {pair:.3?}", c.dir, st.stop.name, (d - st.d) * c.dir, p.x, p.z));
            }
        }
        println!("서울 급행 {:+}: {seen}곳을 봄, 가장 큰 어긋남 {:.3} m (남영 {:+.0} m)", c.dir, most.0, (most.1 - namyeong) * c.dir);
        assert!(seen > 0, "본 자리가 없습니다");
    }
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}

/// 영등포 남쪽에서 완행의 장면이 급행 선로 20 m를 빠뜨렸다. 급행의 두 선로와 대피선의 표를 나란히 적고, 급행 선로와 측선 둘의 자리마다
/// 레일이 그려졌는지 본다. 본선은 열차에서 44 m까지 떨어진다. 분기기에서 텅레일과 붙은 레일도 레일로 센다.
#[test]
fn the_express_roads_go_on_south_of_yeongdeungpo() {
    let kit = Surfaces::open();
    let mut found = vec![];
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let (c, _ground) = land(key, dir);
            let Some(st) = c.stations.iter().find(|s| s.stop.code == "139") else { continue };
            for t in 0..40 {
                let d = st.d + (480. + f64::from(t) * 10.) * c.dir + 0.3;
                let i = (d / SECTION).floor();
                let (a, z) = (i * SECTION, (i + 1.) * SECTION);
                let part = Stretch::within(&track_section(&c, &kit, a, z).model, &[], &c, a, z, 60.);
                let (rails, heads) = (part.rails(d), part.across(d, |m| m == Mat::CHROME));
                let Some(roads) = open_roads(&c, d) else { continue };
                // 4번과 5번은 급행 하행과 본선 상행으로 이어지는 구내의 측선이다. 그 표가 끝난 뒤에는 없다.
                let links = yard_links(&c, d);
                if t < 10 && links.iter().any(Option::is_none) {
                    found.push((key, dir, t));
                }
                let all = roads.into_iter().map(|[x, _]| Some(x)).chain(links).enumerate();
                for (k, x) in all.filter_map(|(k, x)| Some((k, x?))) {
                    let near = [-0.751, 0.751].into_iter().filter(|q| heads.iter().any(|[l, r]| l[0] < x + q + 0.05 && r[0] > x + q - 0.05)).count();
                    if near < 2 {
                        let table = format!("급행 {:.3}, 대피선 {:.3}/{:.3}, 간격 {:.3}", x, siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d));
                        let around: Vec<String> = rails.iter().filter(|r| (r[0] - x).abs() < 4.).map(|r| format!("{:+.3}/{:+.2}", r[0] - x, r[1])).collect();
                        let p = c.place(d, x * c.layout_sign(d), 0.);
                        println!("{key} {dir:+}: 영등포에서 달리는 쪽으로 {:+.0} m [{:.1}, {:.1}], {k}번 선로에 레일 {near}줄, 둘레의 레일(옆/높이) {around:?} ({table}, 토막 {:.1}..{:.1})", (d - st.d) * c.dir, p.x, p.z, (a - st.d) * c.dir, (z - st.d) * c.dir);
                        found.push((key, dir, t));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:?}");
}

/// 수원의 북쪽에서 두 본선이 급행의 안쪽 선로와 갈라진 뒤에도 그 밑에 지도의 레일이 이어지는가. 급행의 여유에 가려져
/// 간선열차가 레일 없는 자갈 위를 달렸다. 줄기가 그리지 않는 구간만 본다.
#[test]
fn the_mains_beside_the_express_north_of_suwon_keep_their_rails() {
    let (c, ground) = land("K1S", 1.);
    let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
    let mut bare = vec![];
    for (down, from) in [(true, -405.), (false, -580.)] {
        for t in (0..60).map(|k| from + f64::from(k) * 5.).filter(|t| *t < -305.) {
            let d = st.d + t * c.dir;
            let p = c.place(d, suwon_main(&c, st, d, down).unwrap() * c.layout_sign(d), 0.);
            if !ground.siding_drawn([p.x, p.z], [p.y - 0.7, p.y + 0.7], 0.1) {
                bare.push(format!("하행 {down} {t:+.0} m"));
            }
        }
    }
    assert!(bare.is_empty(), "{}곳 {bare:?}", bare.len());
}

/// 수원을 지나는 완행과 서울 급행의 두 방향. 줄기에는 마지막에 지은 땅만 남으므로 땅은 하나씩 짓는다.
fn at_suwon() -> impl Iterator<Item = (String, Arc<Course>, Arc<SeoulLand>)> {
    let locals = [1., -1.].map(|dir| land("K1S", dir)).into_iter();
    let limited = seoul_expresses().into_iter().map(|c| (c.clone(), super::land_of(&c)));
    let named = |name: &'static str| move |(c, ground): (Arc<Course>, Arc<SeoulLand>)| (format!("{name} {:+}", c.dir), c, ground);
    locals.map(named("완행")).chain(limited.map(named("서울 급행")))
}

/// 수원의 북쪽에서 두 본선을 그리는 지도의 조각은 장면이 그리는 선로와 겹치지 않고, 끝마다 다음 조각이나 장면의 선로에 닿는다.
/// 서울 급행의 장면에서는 상행 본선이 33 m 동안 두 벌이었고, 북쪽 끝은 어느 장면에서나 옆 선로의 1.0 m와 1.2 m 옆에서 끊겼다.
#[test]
fn the_mains_north_of_suwon_are_drawn_once_and_lead_on() {
    // 레일의 머리가 0.07 m다. 두 배보다 벌어지면 이어진 것으로 보이지 않는다. 높이는 이음의 비탈을 더해 그보다 작게 본다.
    const MEETS: f64 = 0.15;
    const LEVEL: f64 = 0.1;
    // 궤간보다 가까운 채로 한 칸을 함께 가면 두 벌이다.
    const DOUBLE: f64 = 1.;
    let mut failed = vec![];
    for (key, c, ground) in at_suwon() {
        let map = c.map();
        let own = map.stations.iter().find(|s| s.stop.code == "P155").unwrap().d;
        // 선로를 짓는 줄기의 선형.
        let (home, _) = under(&map, own - 500.).unwrap_or((&*map, own - 500.));
        let suwon = home.stations.iter().find(|s| s.stop.code == "P155").unwrap();
        let st = suwon.d;
        let cells: std::collections::HashSet<(i32, i32)> = (0..12)
            .map(|k| home.frame(st - 750. + f64::from(k) * 50.))
            .flat_map(|p| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| ((p.x / 250.).floor() as i32 + i, (p.z / 250.).floor() as i32 + j))))
            .collect();
        // 두 끝이 모두 한 본선 위인 조각. 끝마다 줄기의 거리, 좌우 거리, 레일의 높이를 적는다.
        let end = |x: f64, y: f64, z: f64| {
            let (d, q) = cross_section(home, x, z, st - 450.);
            (d, q, y + 0.593 - home.frame(d).y)
        };
        let mut rows = vec![];
        for t in cells.into_iter().flat_map(|cell| ground.background_tracks(cell)) {
            let ends = [end(t.x, t.y, t.z), end(t.u, t.h, t.v)];
            let on = |down: bool| ends.iter().all(|(d, q, _)| (-720. ..-210.).contains(&(d - st)) && suwon_main(home, suwon, *d, down).is_some_and(|x| (x - q).abs() < 0.8));
            if on(true) || on(false) {
                rows.push(ends);
            }
        }
        rows.sort_by(|p, q| p.partial_cmp(q).unwrap());
        rows.dedup();
        let away = |d: f64, q: f64| road_axes(home, d, true).into_iter().map(|x| (x - q).abs()).fold(f64::INFINITY, f64::min);
        for (i, ends) in rows.iter().enumerate() {
            let [(a, p, _), (b, q, _)] = *ends;
            if [(a, p), ((a + b) / 2., (p + q) / 2.), (b, q)].into_iter().all(|(d, x)| away(d, x) < DOUBLE) {
                failed.push(format!("{key} {:+.0}~{:+.0} m: 장면의 선로와 겹침", a - st, b - st));
            }
            for (d, x, y) in *ends {
                let next = rows.iter().enumerate().any(|(j, r)| j != i && r.iter().any(|(e, z, _)| (e - d).hypot(z - x) < MEETS));
                // 남쪽은 구내의 조각이 이어받는다.
                if next || d - st > -240. {
                    continue;
                }
                let gap = [-1., 0., 1.].into_iter().map(|u| away(d + u, x)).fold(f64::INFINITY, f64::min);
                if gap > MEETS || y.abs() > LEVEL {
                    failed.push(format!("{key} {:+.1} m: 옆으로 {gap:.2} m, 위로 {y:.2} m 떨어져 끝남", d - st));
                }
            }
        }
        println!("{key}: 본선의 조각 {}칸", rows.len());
        assert!(rows.len() > 20, "{key}: 견줄 칸이 없다({})", rows.len());
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 수원의 북쪽에서 간선열차가 달리는 두 본선 밑에 레일이 그려져 있는가. 열차는 본선의 중심선을 따르고 레일은 줄기의
/// 옆 선로와 이음, 지도의 측선이 나누어 그리므로, 어느 쪽도 그리지 않는 틈이 남을 수 있다. 완행과 서울 급행의 두 방향에서 본다.
#[test]
fn the_mains_north_of_suwon_have_rails() {
    let kit = Surfaces::open();
    // 앱에서는 거리의 나무가 올리는 재질이다. 없으면 풀을 심는 노선에서 멈춘다.
    kit.set("Seoul foliage", seoul_port::material::Material::standard());
    let (mut found, mut seen) = (vec![], 0);
    for (key, c, ground) in at_suwon() {
        let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
        let mut parts: Option<(f64, Stretch)> = None;
        for k in 0..78 {
            let t = -1060. + f64::from(k) * 10.;
            // 토막의 끝을 비켜 잰다.
            let d = st.d + t * c.dir + 0.3;
            let i = (d / SECTION).floor();
            if parts.as_ref().is_none_or(|(n, _)| *n != i) {
                let (a, z) = (i * SECTION, (i + 1.) * SECTION);
                parts = Some((i, Stretch::within(&track_section(&c, &kit, a, z).model, &[], &c, a, z, 60.)));
            }
            let part = &parts.as_ref().unwrap().1;
            let heads = part.across(d, |m| m == Mat::CHROME);
            for down in [true, false] {
                seen += 1;
                let Some(x) = suwon_main(&c, st, d, down) else {
                    found.push(format!("{key} {t:+.0} m 하행 {down}: 자리 없음"));
                    continue;
                };
                let near = [-0.751, 0.751].into_iter().filter(|q| heads.iter().any(|[l, r]| l[0] < x + q + 0.1 && r[0] > x + q - 0.1)).count();
                // 줄기가 그리지 않는 데서는 지도의 측선이 같은 한도 안에 있어야 한다.
                let p = c.place(d, x * c.layout_sign(d), 0.);
                if near < 2 && !ground.siding_drawn([p.x, p.z], [p.y - 0.7, p.y + 0.7], 0.1) {
                    let around: Vec<String> = part.rails(d).iter().filter(|r| (r[0] - x).abs() < 4.).map(|r| format!("{:.2}", r[0] - x)).collect();
                    found.push(format!("{key} {t:+.0} m 하행 {down}: 본선 {x:.2}, 대피선 {:.2}/{:.2}, 간격 {:.2}, 둘레의 레일 {around:?}", siding_at(&c, d), far_siding_at(&c, d), gap_at(&c, d)));
                }
            }
        }
    }
    println!("{seen}곳을 봄");
    assert!(found.is_empty(), "{}곳\n{}", found.len(), found.join("\n"));
}
