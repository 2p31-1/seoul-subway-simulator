//! 콘크리트 도상이 레일과 함께 기우는지, 두 선로에 모두 체결구가 있는지, 양촌의 바깥이 콘크리트 판인지 본다.
//! `track_section`이 지은 삼각형만 읽는다. 실제 도상이 그만큼 기우는지는 알 수 없다.
//! `cargo test --release -p seoul-port --test ground slabs -- --nocapture`
use super::clearance::Stretch;
use super::db;
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::bores::slab_track;
use seoul_port::scene::byeollae_bore;
use seoul_port::scene::way::{gap_at, track_section};
use seoul_port::seoul::network::departure;
use std::sync::Arc;

const SECTION: f64 = 60.;
/// 레일의 중심에서 선로의 중심까지.
const RAIL: f64 = 0.751;
/// 바닥과 레일의 어긋남에 두는 한도.
const LOOSE: f64 = 0.01;

fn course(key: &str, dir: f64) -> Arc<Course> {
    let db = db();
    let start = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
    let (plan, tracks) = departure(&db, key, start, dir, None, None);
    Arc::new(Course::new(&plan.line, dir, &tracks))
}
/// `d`가 든 토막.
fn section(c: &Arc<Course>, kit: &Arc<Surfaces>, d: f64) -> Stretch {
    let a = (d / SECTION).floor() * SECTION;
    Stretch::new(&track_section(c, kit, a, a + SECTION).model, c, a, a + SECTION)
}
/// `x`에서 레일 머리 밑 -0.6 m까지에 있는 가장 높은 면.
fn top(built: &Stretch, d: f64, x: f64, wanted: impl Fn(Mat) -> bool) -> Option<f64> {
    let cuts = built.across(d, wanted);
    let at = cuts.iter().filter(|[p, q]| p[0] <= x && q[0] >= x && q[0] - p[0] > 1e-6);
    let level = at.map(|[p, q]| p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]));
    level.filter(|y| (-0.6..-0.05).contains(y)).reduce(f64::max)
}
/// 선로 `road`의 왼쪽과 오른쪽 레일의 윗면.
fn heads(built: &Stretch, d: f64, road: f64) -> Option<[f64; 2]> {
    let all = built.rails(d);
    let near = |x: f64| all.iter().filter(|r| (r[0] - x).abs() < 0.06 && r[1].abs() < 0.17).map(|r| r[1]).reduce(f64::max);
    Some([near(road - RAIL)?, near(road + RAIL)?])
}

#[test]
fn slabs_lean_with_the_rails() {
    let kit = Surfaces::open();
    for key in ["Kb", "Kg", "Kh", "Ko", "KoS", "K8", "Kd"] {
        let c = course(key, 1.);
        let slab = |d: f64| match key {
            "Kb" => true,
            "K8" => c.tunnel(d) && slab_track(&c, d) && byeollae_bore::slab(&c, d),
            _ => c.tunnel(d) && slab_track(&c, d),
        };
        // 토막의 끝에 걸리지 않는, 가장 많이 기운 자리.
        let places = (0..(c.length / 10.) as usize).map(|i| i as f64 * 10. + 5.).filter(|d| slab(*d));
        let d = places.max_by(|p, q| c.frame(*p).roll.abs().total_cmp(&c.frame(*q).roll.abs())).unwrap();
        let built = section(&c, &kit, d);
        // 인천 2호선은 넓은 받침의, 다른 노선은 블록 바깥 판의 두 끝에서 잰다.
        let out = if key == "Kb" { 1.05 } else { 1.25 };
        let mut roads = 0;
        for road in [0., gap_at(&c, d)] {
            let Some([l, r]) = heads(&built, d, road) else { continue };
            let slope = (r - l) / (2. * RAIL);
            let floor = [-out, out].map(|x| top(&built, d, road + x, |m| m == Mat::CEMENT).unwrap_or_else(|| panic!("{key} {d:.0}: 바닥이 없음")));
            println!("{key} {d:.0} m, 선로 {road:+.2}: 레일 {l:+.3} {r:+.3}, 바닥 {floor:.3?}");
            assert!(slope.abs() > 0.02, "{key} {d:.0}: 기운 자리가 아님");
            let off = floor[1] - floor[0] - 2. * out * slope;
            assert!(off.abs() < LOOSE, "{key} {d:.0} {road:+.2}: {off:+.3}");
            roads += 1;
            if key == "Kb" {
                continue;
            }
            // 레일 밑의 블록은 어느 쪽에서나 레일 머리에서 같은 깊이다.
            let deep = [(-RAIL, l), (RAIL, r)].map(|(x, head)| {
                let tops = (0..15).filter_map(|i| top(&built, d - 0.35 + f64::from(i) * 0.05, road + x, |m| m == Mat::CEMENT));
                tops.reduce(f64::max).unwrap() - head
            });
            assert!((deep[0] - deep[1]).abs() < LOOSE, "{key} {d:.0} {road:+.2}: {deep:.3?}");
        }
        assert!(roads > 0, "{key} {d:.0}: 레일이 없음");
    }
}

/// 침목이 있는 굴의 도상도 레일과 함께 기울고, 침목의 끝이 도상에서 뜨거나 깊이 묻히지 않는다.
#[test]
fn sleeper_beds_lean_with_the_rails() {
    /// 침목의 밑면과 도상 사이에 두는 한도. 가장 낮은 쪽의 도상은 굴 바닥 위에 남으므로 그만큼 묻힌다.
    const SUNK: f64 = 0.025;
    let kit = Surfaces::open();
    // 굴 어귀에 가까운 토막에는 나무가 든다.
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    for key in ["K1", "K2", "K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "Ka", "Kc", "Kd", "Ke", "Kf", "Ki"] {
        let c = course(key, 1.);
        let block = |d: f64| slab_track(&c, d) && (key != "K8" || byeollae_bore::slab(&c, d));
        // 토막이 굴인지, 블록 판인지는 그 가운데에서 정해진다.
        let sleepers = |d: f64| {
            let middle = ((d / SECTION).floor() + 0.5) * SECTION;
            [d, middle].iter().all(|p| c.tunnel(*p) && !block(*p))
        };
        let places = (0..(c.length / 10.) as usize).map(|i| i as f64 * 10. + 5.).filter(|d| sleepers(*d));
        let d = places.max_by(|p, q| c.frame(*p).roll.abs().total_cmp(&c.frame(*q).roll.abs())).unwrap();
        let built = section(&c, &kit, d);
        let mut roads = 0;
        for road in [0., gap_at(&c, d)] {
            let Some([l, r]) = heads(&built, d, road) else { continue };
            let slope = (r - l) / (2. * RAIL);
            assert!(slope.abs() > 0.02, "{key} {d:.0}: 기운 자리가 아님");
            let bed = |d: f64, x: f64| top(&built, d, road + x, |m| m == Mat::BED).unwrap_or_else(|| panic!("{key} {d:.0} {x:+.2}: 도상이 없음"));
            let floor = [-1., 1.].map(|x| bed(d, x));
            println!("{key} {d:.0} m, 선로 {road:+.2}: 레일 {l:+.3} {r:+.3}, 도상 {floor:.3?}");
            // 평평할 때 왼쪽이 1.2 cm 높다.
            let off = floor[1] - floor[0] + 0.0115 - 2. * slope;
            assert!(off.abs() < LOOSE, "{key} {d:.0} {road:+.2}: {off:+.3}");
            // 레일의 바깥까지 굴 바닥(-0.38)이 도상 위로 나오지 않는다.
            for x in (-18..=18).map(|i| f64::from(i) * 0.1) {
                assert!(bed(d, x) > -0.365, "{key} {d:.0} {:+.2}: 굴 바닥이 보임", road + x);
            }
            // 가장 가까운 침목의 두 끝.
            let at = (0..15).map(|i| d - 0.35 + f64::from(i) * 0.05).find_map(|e| {
                let cuts = built.across(e, |m| m == Mat::SLEEPER);
                let under = |x: f64| {
                    let on = cuts.iter().filter(|[p, q]| p[0] <= road + x && q[0] >= road + x && q[0] - p[0] > 1e-6);
                    on.map(|[p, q]| p[1] + (q[1] - p[1]) * (road + x - p[0]) / (q[0] - p[0])).reduce(f64::min)
                };
                Some((e, [under(-1.1)?, under(1.1)?]))
            });
            let (e, under) = at.unwrap_or_else(|| panic!("{key} {d:.0} {road:+.2}: 침목이 없음"));
            for (x, y) in [-1.1, 1.1].into_iter().zip(under) {
                let gap = y - bed(e, x);
                assert!(gap.abs() < SUNK, "{key} {d:.0} {road:+.2}: 침목 끝 {x:+.1}이 도상에서 {gap:+.3}");
            }
            roads += 1;
        }
        assert!(roads > 0, "{key} {d:.0}: 레일이 없음");
    }
}

/// 두 방향의 열차가 한 장면을 달린다. 반대쪽 선로에도 레일을 잡는 클립이 있어야 한다.
#[test]
fn both_mains_have_their_clips() {
    let kit = Surfaces::open();
    for key in ["Km", "Kl", "Kg", "K5", "K7", "Kk"] {
        let c = course(key, 1.);
        let mut seen = 0;
        for st in c.stations.iter().filter(|s| !s.absent && (key == "Kk" || c.tunnel(s.d))).take(4) {
            let built = section(&c, &kit, st.d);
            let d = (st.d / SECTION).floor() * SECTION + 30.;
            for road in [0., gap_at(&c, d)] {
                if heads(&built, d, road).is_none() {
                    continue;
                }
                let clip = |x: f64| {
                    (0..28).any(|i| {
                        let cuts = built.across(d - 0.35 + f64::from(i) * 0.025, |m| m == Mat::BASE);
                        cuts.iter().any(|[p, q]| (p[0] - x).abs() < 0.15 && (q[0] - x).abs() < 0.15 && (-0.2..-0.05).contains(&p[1]))
                    })
                };
                assert!(clip(road - RAIL) && clip(road + RAIL), "{key} {} 선로 {road:+.2}: 체결구가 없음", st.stop.name);
                seen += usize::from(road != 0.);
            }
        }
        assert!(seen > 0, "{key}: 반대쪽 선로를 재지 못함");
    }
}

/// 양촌에서는 굴 어귀부터 승강장 끝까지 두 선로가 콘크리트 판에 놓이고, 차량기지 쪽은 자갈이다.
#[test]
fn yangchon_stands_on_a_slab() {
    let kit = Surfaces::open();
    let c = course("Km", 1.);
    let at = |code: &str| c.stations.iter().find(|s| &*s.stop.code == code).unwrap();
    let st = at("G100");
    let way = (at("G101").d - st.d).signum();
    let mut seen = 0;
    // 판의 윗면은 레일 머리에서 0.154 m 밑이다.
    let poured = |built: &Stretch, d: f64, road: f64| top(built, d, road, |m| m == Mat::CEMENT).is_some_and(|y| (y + 0.154).abs() < 0.02);
    for i in 0..40 {
        let d = st.d + way * (f64::from(i) * 5. - st.half);
        if c.tunnel(d) {
            break;
        }
        let built = section(&c, &kit, d);
        for road in [0., gap_at(&c, d)] {
            assert!(poured(&built, d, road), "{:+.0} m {road:+.2}: 판이 없음", d - st.d);
            for e in (0..15).map(|i| d - 0.35 + f64::from(i) * 0.05) {
                assert!(built.across(e, |m| m == Mat::SLEEPER).iter().all(|[p, q]| q[0] < road - 1. || p[0] > road + 1.), "{:+.0} m {road:+.2}: 침목", d - st.d);
            }
        }
        seen += 1;
    }
    assert!(seen > 10, "{seen}");
    // 판은 승강장 끝이 아니라 그 너머 건물의 앞까지 간다.
    let d = st.d - way * (st.half + 7.);
    let built = section(&c, &kit, d);
    for road in [0., gap_at(&c, d)] {
        assert!(poured(&built, d, road), "건물 앞 {road:+.2}: 판이 없음");
    }
    let d = st.d - way * (st.half + 15.);
    assert!(!poured(&section(&c, &kit, d), d, 0.), "차량기지 쪽까지 판이 있음");
}
