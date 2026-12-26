//! 폭이 넓은 문형 전철주의 가운데 기둥이 두 승강장 사이의 경부 본선에 서지 않는지 본다.
use crate::{FILES, db};
use seoul_port::course::Course;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::wide_yards::{between_roads, mast_between};
use seoul_port::seoul::network::departure;

#[test]
fn portal_masts_keep_clear_of_the_gyeongbu_roads() {
    let last = FILES.net.iter().find(|l| l.code == "K1S").unwrap().stops.len() - 1;
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&db(), "K1S", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        for code in ["P155", "P157", "P168"] {
            let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
            let mut middle = f64::INFINITY;
            for t in -60..=60 {
                let d = st.d + t as f64 * 5. * dir;
                let (gap, roads) = (gap_at(&c, d), between_roads(&c, d));
                if gap < 27. || roads.is_empty() {
                    continue;
                }
                let near = |x: f64| roads.iter().map(|r| (r - x).abs()).fold(f64::INFINITY, f64::min);
                middle = middle.min(near(gap / 2.));
                if let Some(x) = mast_between(&c, d, 0., gap) {
                    assert!(near(x) > 2.29, "{code} {dir} {t}: {x} {roads:?}");
                }
            }
            println!("{code} {dir}: 한가운데에 세우면 본선까지 {middle:.2} m");
            assert!(middle < 1.6, "{code}: {middle}");
        }
    }
}
