//! 1호선에서 나란한 선로마다 그려진 두 레일의 사이를 땅 위에서 잰다. 배치를 지도의 중심선으로 옮기는 곳(warp.rs)에서는 목록에
//! 없는 선로의 레일 사이가 달라진 적이 있다. 지은 삼각형만 읽는다.
//! `cargo test --release -p seoul-port --test ground gauge -- --nocapture`
use super::clearance::Stretch;
use super::{land, lines};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::way::{gap_at, track_section};
use seoul_port::seoul::map::l1::open_roads;

/// 앱이 선로를 흘려 짓는 토막의 길이.
const SECTION: f64 = 60.;
/// 토막 안에서 재는 자리.
const PLACES: [f64; 3] = [10.3, 30.3, 50.3];
/// 두 레일의 가운데 사이로 볼 수 있는 값.
const GAUGE: [f64; 2] = [1.4, 1.6];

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
                    let (p, side) = (c.frame(d), c.layout_sign(d));
                    let ground = |x: f64| p.onto(x * side) * side;
                    // 레일 머리마다 땅 위의 두 끝.
                    let mut heads: Vec<[f64; 2]> = vec![];
                    let mut parts: Vec<[f64; 2]> = built.across(d, |m| m == Mat::CHROME).iter().map(|s| [ground(s[0][0]), ground(s[1][0])]).collect();
                    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
                    for [l, r] in parts {
                        match heads.last_mut() {
                            Some(last) if l <= last[1] + 0.005 => last[1] = last[1].max(r),
                            _ => heads.push([l, r]),
                        }
                    }
                    let rails: Vec<f64> = heads.iter().filter(|h| h[1] - h[0] < 0.12).map(|h| (h[0] + h[1]) / 2.).collect();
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
                        let near: Vec<f64> = rails.iter().copied().filter(|x| (x - road).abs() < 1.4).collect();
                        // 분기기에는 다른 선로의 레일도 있어, 가운데가 이 선로인 짝 가운데 표준궤에 가장 가까운 것을 본다.
                        let pairs = near.iter().flat_map(|l| near.iter().map(move |r| (l, r))).filter(|(l, r)| r > l && ((*l + *r) / 2. - road).abs() < 0.3);
                        let wide = pairs.map(|(l, r)| (r - l) * square).min_by(|a, b| (a - 1.502).abs().total_cmp(&(b - 1.502).abs()));
                        let Some(wide) = wide else {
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
