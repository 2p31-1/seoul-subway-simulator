//! 1호선에서 나란한 선로마다 그려진 두 레일의 사이를 땅 위에서 잰다. 배치를 지도의 중심선으로 옮기는 곳(warp.rs)에서는 목록에
//! 없는 선로의 레일 사이가 달라진 적이 있다. 지은 삼각형만 읽는다.
//! `cargo test --release -p seoul-port --test ground gauge -- --nocapture`
use super::clearance::Stretch;
use super::{land, lines};
use seoul_port::course::{Course, MARGIN};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::other_lines::{axis, line_code, other_roads};
use seoul_port::scene::turnout::{Turnout, crossing_turnouts, turnouts};
use seoul_port::scene::way::{far_siding_at, gap_at, siding_at, track_section};
use seoul_port::seoul::map::l1::open_roads;

/// 앱이 선로를 흘려 짓는 토막의 길이.
const SECTION: f64 = 60.;
/// 토막 안에서 재는 자리.
const PLACES: [f64; 3] = [10.3, 30.3, 50.3];
/// 두 레일의 가운데 사이로 볼 수 있는 값.
const GAUGE: [f64; 2] = [1.4, 1.6];
/// 이보다 넓은 머리는 텅레일이나 크로싱에서 두 레일이 맞닿은 것이다.
const JOINED: f64 = 0.12;

/// `d`의 단면에서 레일 머리마다 땅 위의 두 끝.
fn heads(built: &Stretch, c: &Course, d: f64) -> Vec<[f64; 2]> {
    let (p, side) = (c.frame(d), c.layout_sign(d));
    let ground = |x: f64| p.onto(x * side) * side;
    let mut heads: Vec<[f64; 2]> = vec![];
    let mut parts: Vec<[f64; 2]> = built.across(d, |m| m == Mat::CHROME).iter().map(|s| [ground(s[0][0]), ground(s[1][0])]).collect();
    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for [l, r] in parts {
        match heads.last_mut() {
            Some(last) if l <= last[1] + 0.005 => last[1] = last[1].max(r),
            _ => heads.push([l, r]),
        }
    }
    heads
}
/// 땅 위의 `road`에 가운데가 있는 두 레일의 사이 가운데 표준궤에 가장 가까운 것. 분기기에는 다른 선로의 레일도 있다.
fn gauge(heads: &[[f64; 2]], road: f64, square: f64) -> Option<f64> {
    let rails = heads.iter().filter(|h| h[1] - h[0] < JOINED).map(|h| (h[0] + h[1]) / 2.);
    let near: Vec<f64> = rails.filter(|x| (x - road).abs() < 1.4).collect();
    let pairs = near.iter().flat_map(|l| near.iter().map(move |r| (l, r))).filter(|(l, r)| r > l && ((*l + *r) / 2. - road).abs() < 0.3);
    pairs.map(|(l, r)| (r - l) * square).min_by(|a, b| (a - 1.502).abs().total_cmp(&(b - 1.502).abs()))
}

#[test]
fn every_road_of_line_one_keeps_its_gauge() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut failed = vec![];
    for key in lines(&["K1", "K1S"]) {
        for dir in [1., -1.] {
            let (c, _land) = land(&key, dir);
            let (mut looked, mut bare, mut worst, mut bad) = (0, 0, [f64::INFINITY, f64::NEG_INFINITY], 0);
            for i in 0..(c.length / SECTION) as usize {
                let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
                if c.tunnel(a) && c.tunnel(z) {
                    continue;
                }
                let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
                for d in PLACES.map(|t| a + t) {
                    let side = c.layout_sign(d);
                    let heads = heads(&built, &c, d);
                    let roads = |d: f64| {
                        let q = c.frame(d);
                        let beside = open_roads(&c, d).into_iter().flatten().map(|[x, _]| x);
                        [0., gap_at(&c, d)].into_iter().chain(beside).map(|x| q.onto(x * side) * side).collect::<Vec<f64>>()
                    };
                    let (here, before, after) = (roads(d), roads(d - 1.), roads(d + 1.));
                    for (k, road) in here.iter().enumerate() {
                        // 선로의 수가 바뀌는 자리에서는 기울기를 재지 못한다.
                        let (Some(q), Some(r)) = (before.get(k), after.get(k)) else { continue };
                        let square = 1f64.hypot((r - q) / 2.).recip();
                        let Some(wide) = gauge(&heads, *road, square) else {
                            bare += 1;
                            continue;
                        };
                        looked += 1;
                        worst = [worst[0].min(wide), worst[1].max(wide)];
                        if !(GAUGE[0]..=GAUGE[1]).contains(&wide) {
                            bad += 1;
                            let st = c.before(d);
                            println!("  {key} {dir} {} {:+.0} m, 옆 {road:.1} m: 궤간 {wide:.3} m", st.stop.name, d - st.d);
                        }
                    }
                }
            }
            println!("{key} {dir}: 잰 곳 {looked}, 레일의 짝이 없는 곳 {bare}, 궤간 {:.3}~{:.3} m, 틀린 곳 {bad}", worst[0], worst[1]);
            if bad > 0 || looked < 1000 {
                failed.push(format!("{key} {dir}: 잰 곳 {looked}, 짝이 없는 곳 {bare}, 틀린 곳 {bad}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 천안~신창의 분기기마다 갈라지는 두 선로의 궤간을 0.5 m마다 잰다. 좁은 자리가 5~10 m뿐이라 위의 시험은 20 m 사이로 지나칠 수 있다.
/// 두 방향의 열차가 하행의 기준 선형이 지은 한 장면을 달리므로 하행만 본다.
#[test]
fn the_turnouts_south_of_cheonan_keep_their_gauge() {
    const BY: f64 = 0.5;
    /// 두 레일이 맞닿은 머리가 제 레일 자리에서 이 안에 있으면, 그 레일은 한 가닥으로 보이는 것이라 재지 않는다.
    const NEAR: f64 = 0.3;
    /// 레일의 가운데 사이.
    const WIDE: f64 = 1.502;
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (c, _land) = land("K1S", 1.);
    let here = |t: &&Turnout| matches!(c.nearest(t.start).stop.code.as_str(), "P169" | "P172" | "P174" | "P176" | "P177");
    let list: Vec<Turnout> = turnouts(&c).iter().chain(crossing_turnouts(&c)).filter(here).copied().collect();
    let spans: Vec<[f64; 2]> = list.iter().map(|t| [t.start.min(t.end), t.start.max(t.end)]).collect();
    // 분기기마다 잰 곳, 한 가닥이라 넘긴 곳, 짝이 없는 곳, 가장 좁은 궤간과 넓은 궤간, 틀린 곳.
    let mut found = vec![(0, 0, 0, [f64::INFINITY, f64::NEG_INFINITY], 0); list.len()];
    // 앱은 종점 너머의 토막도 똑같이 짓는다(world/stream.rs). 신창 남쪽의 분기기는 역에서 310~450 m라 노선의 길이 밖에 있다.
    let last = spans.iter().map(|s| s[1]).fold(c.length, f64::max);
    assert!(last < c.length + MARGIN, "선형을 아는 끝을 넘는 분기기: {:+.0} m", last - c.length);
    for i in 0..(last / SECTION).ceil() as usize {
        let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
        if !spans.iter().any(|[u, v]| *u < z && *v > a) {
            continue;
        }
        let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
        for d in (0..).map(|j| a + BY / 2. + f64::from(j) * BY).take_while(|d| *d < z) {
            let heads = heads(&built, &c, d);
            for ((t, _), found) in list.iter().zip(&spans).zip(&mut found).filter(|((_, [u, v]), _)| (*u..*v).contains(&d)) {
                for road in [t.main, t.branch] {
                    let place = |d: f64| c.frame(d).onto(road.at(&c, d) * c.layout_sign(d)) * c.layout_sign(d);
                    let (x, square) = (place(d), 1f64.hypot((place(d + 1.) - place(d - 1.)) / 2.).recip());
                    let joined = |q: f64| heads.iter().any(|[l, r]| r - l >= JOINED && l - NEAR < x + q && x + q < r + NEAR);
                    if joined(-WIDE / 2.) || joined(WIDE / 2.) {
                        found.1 += 1;
                        continue;
                    }
                    let Some(wide) = gauge(&heads, x, square) else {
                        found.2 += 1;
                        continue;
                    };
                    found.0 += 1;
                    found.3 = [found.3[0].min(wide), found.3[1].max(wide)];
                    found.4 += usize::from(!(GAUGE[0]..=GAUGE[1]).contains(&wide));
                }
            }
        }
    }
    let mut bad = vec![];
    for (t, (looked, joined, bare, [least, most], wrong)) in list.iter().zip(found) {
        let st = c.nearest(t.start);
        let text = format!("{} {:+.0} m {:?}-{:?}: 잰 곳 {looked}, 한 가닥 {joined}, 짝이 없는 곳 {bare}, 궤간 {least:.3}~{most:.3} m, 틀린 곳 {wrong}", st.stop.name, t.start - st.d, t.main, t.branch);
        println!("{text}");
        // 한 분기기는 두 선로를 수십 m 잰다. 거의 재지 못했으면 통과한 것이 아니다.
        if wrong > 0 || looked < 40 {
            bad.push(text);
        }
    }
    // 배방~신창의 역마다 두 쪽에 있다.
    for code in ["P174", "P176", "P177"] {
        let count = list.iter().filter(|t| c.nearest(t.start).stop.code == code).count();
        assert!(count >= 2, "{code}: 분기기 {count}곳");
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
/// `d`에서 옆을 달리는 광명셔틀의 하행과 상행. 배치의 자리다.
fn shuttle(c: &Course, d: f64) -> [f64; 2] {
    let here = other_roads(c).filter(|(i, [a, z])| line_code(c, *i) == Some("K1G") && (*a..=*z).contains(&d));
    here.map(|(i, _)| axis(c, i, d)).fold([f64::INFINITY, f64::NEG_INFINITY], |[l, r], x| [l.min(x), r.max(x)])
}
/// 옆 선로에 가까운 자리에서도 달리는 선로와 대피선의 궤간이 그대로인지 0.5 m마다 잰다: 병점 남쪽의 분기기, 배치의 8번이 7번에 다가오는
/// 수원의 북쪽 끝, 두정의 상행 쪽 대피선, 금천구청 남쪽에서 본선 사이를 지나는 광명셔틀. 두 방향이 한 장면을 달리므로 하행만 본다.
#[test]
fn the_roads_beside_a_joining_road_keep_their_gauge() {
    const BY: f64 = 0.5;
    /// 레일의 가운데 사이와, 거기서 벗어나도 눈에 띄지 않는 폭.
    const WIDE: [f64; 2] = [1.502, 0.03];
    /// 레일 머리 하나의 너비는 0.067 m다. 이보다 넓으면 두 레일이 겹친 것이라 가운데를 재지 못한다.
    const ONE: f64 = 0.08;
    type Road = fn(&Course, f64) -> f64;
    const SPOTS: [(&str, [f64; 2], &str, Road); 7] = [
        ("P157", [205., 262.], "하행", |_, _| 0.),
        ("P157", [205., 262.], "하행 대피선", siding_at),
        ("P155", [-145., -55.], "상행 8번", gap_at),
        ("P168", [-205., 295.], "상행 쪽 대피선", far_siding_at),
        ("P144", [185., 255.], "광명셔틀 하행", |c, d| shuttle(c, d)[0]),
        ("P144", [500., 542.], "광명셔틀 하행", |c, d| shuttle(c, d)[0]),
        ("P144", [500., 542.], "광명셔틀 상행", |c, d| shuttle(c, d)[1]),
    ];
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let (c, _land) = land("K1S", 1.);
    let mut bad = vec![];
    for (code, [from, to], name, road) in SPOTS {
        let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
        let (mut looked, mut joined, mut wrong, mut worst) = (0, 0, 0, [f64::INFINITY, f64::NEG_INFINITY]);
        let (u, v) = (st.d + from, st.d + to);
        for i in (u / SECTION).floor() as usize..(v / SECTION).ceil() as usize {
            let (a, z) = (i as f64 * SECTION, (i + 1) as f64 * SECTION);
            let built = Stretch::new(&track_section(&c, &kit, a, z).model, &c, a, z);
            for d in (0..).map(|j| a + BY / 2. + f64::from(j) * BY).take_while(|d| *d < z).filter(|d| (u..v).contains(d)) {
                let place = |d: f64| c.frame(d).onto(road(&c, d) * c.layout_sign(d)) * c.layout_sign(d);
                let (x, square) = (place(d), 1f64.hypot((place(d + 1.) - place(d - 1.)) / 2.).recip());
                let heads = heads(&built, &c, d);
                let covers = |q: f64| heads.iter().any(|[l, r]| r - l > ONE && *l < x + q + 0.1 && *r > x + q - 0.1);
                if covers(-WIDE[0] / 2.) || covers(WIDE[0] / 2.) {
                    joined += 1;
                    continue;
                }
                looked += 1;
                // 짝이 없는 것도 레일이 제자리에 없는 것이다.
                let wide = gauge(&heads, x, square).unwrap_or(0.);
                worst = [worst[0].min(wide), worst[1].max(wide)];
                if (wide - WIDE[0]).abs() > WIDE[1] {
                    wrong += 1;
                    println!("  {} {:+.1} m {name}: 궤간 {wide:.3} m", st.stop.name, d - st.d);
                }
            }
        }
        let text = format!("{} {name}: 잰 곳 {looked}, 겹친 곳 {joined}, 궤간 {:.3}~{:.3} m, 틀린 곳 {wrong}", st.stop.name, worst[0], worst[1]);
        println!("{text}");
        if wrong > 0 || f64::from(looked) < (to - from) / BY * 0.6 {
            bad.push(text);
        }
    }
    assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
}
