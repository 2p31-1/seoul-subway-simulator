//! 두 선로의 높이가 다른 곳에서 상행의 지상자와 신호기가 상행 레일의 높이에 놓이는지 본다.
use super::clearance::Stretch;
use super::{FILES, land};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::rail_signals::plan_head;
use seoul_port::scene::wayside::wayside;
use seoul_port::scene::wayside_plan::{WaysidePlan, WaysideSite};
use seoul_port::seoul::track_spacing::shared_route;

/// 이만큼은 달라야 어느 레일에 맞췄는지 가릴 수 있다.
const APART: f64 = 0.3;

#[test]
fn equipment_of_the_opposite_road_stands_at_its_rails() {
    let kit = Surfaces::open();
    let (mut beacons, mut signals, mut wrong) = (0, 0, vec![]);
    for line in FILES.net.iter() {
        let (c, _) = land(&line.code, 1.);
        let plan = WaysidePlan::of(&c);
        for site in &plan.sites {
            // 지상자의 고무판과 전선은 레일 바로 아래, 신호기의 기초는 레일에서 0.39 m 아래부터다.
            // 국철의 신호기는 기초가 더 깊어 0.66 m 아래부터다.
            let (d, beacon, fits) = match site {
                WaysideSite::Beacon(b) if b.reverse => (b.d, true, -0.26..-0.08),
                WaysideSite::Signal(s) if s.reverse && plan_head::applies(&c, s) => (s.d, false, -0.72..-0.6),
                WaysideSite::Signal(s) if s.reverse => (s.d, false, -0.45..-0.33),
                _ => continue,
            };
            let rise = c.beside(d);
            let (a, z) = (d - 0.01, d + 0.01);
            // 다른 물건이 같은 자리에 있으면 어느 것의 높이인지 모른다.
            if rise.abs() < APART || shared_route(&c, d, 0.) || plan.sites_in(a, z).len() != 1 {
                continue;
            }
            let batch = Batch::new(&c, &kit, "");
            wayside(&batch, a, z);
            let model = Stretch::new(&batch.finish(), &c, d - 5., d + 5.);
            let part = if beacon { Mat::RUBBER } else { Mat::CEMENT };
            let near = model.pieces.iter().filter(|p| p.material == part).flat_map(|p| p.at).filter(|p| (p[0] - d).abs() < 1.);
            let foot = near.map(|p| p[2] - rise).fold(f64::INFINITY, f64::min);
            if foot.is_infinite() {
                continue;
            }
            *(if beacon { &mut beacons } else { &mut signals }) += 1;
            if !fits.contains(&foot) {
                let kind = if beacon { "beacon" } else { "signal" };
                wrong.push(format!("{} {kind} at {d:.0}: {foot:+.2} m from rails {rise:+.2} m up", line.code));
            }
        }
    }
    println!("{beacons} beacons and {signals} signals of a road at a level of its own");
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(signals > 0);
    // 높이가 다른 옆 선로의 지상자는 성수지선에만 있었다. 거기 두 선로가 같은 높이로 내려가게 된 뒤로는 없을 수 있어
    // (`both_roads_of_the_seongsu_branch_descend_together`), 있는 것만 잰다.
}

/// 성수지선의 두 선로는 성수를 나와 같은 자리에서 같은 높이로 내려간다. 상행의 높이를 승강장의
/// 다른 끝에서 재면 본선 아래를 지나는 남쪽 선로가 2 m 넘게 떠오른다.
#[test]
fn both_roads_of_the_seongsu_branch_descend_together() {
    let (c, _) = land("K2S", 1.);
    if !c.line.shared {
        return println!("성수지선은 아직 한 지도로 옮기지 않음");
    }
    let start = c.stations.iter().find(|s| s.stop.name == "성수").expect("no Seongsu").d;
    let apart: Vec<_> = (0..200).map(|i| start + i as f64 * 10.).filter(|&d| c.beside(d).abs() > 0.05).map(|d| (d - start, c.beside(d))).collect();
    assert!(apart.is_empty(), "{apart:?}");
}
