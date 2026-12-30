//! 역으로 바로 옮긴 사람이 걷고 있었으면 그 역의 승강장 위에 내려서는가. docs/going-to-a-station.md
//! 계통마다 첫 역, 가운데 역, 끝 역에 앱과 같은 장면을 만들어 본다. `ALL=1`이면 모든 역을 본다.
#![cfg(feature = "oracle")]
use seoul_port::game::{Game, Scene};
use seoul_port::scene::lane_station::drawn_reach;
use seoul_port::scene::person::Controls;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::controls::Stagehand;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode as View;
use seoul_port::seoul::environment::{Preferences, Quality};
use seoul_port::session::{Pick, Railway};
use seoul_port::simulation::Mode;
use seoul_port::simulation::saved::Look;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const NOON: f64 = 1_790_000_000_000.;

#[test]
fn a_walker_comes_down_on_the_platform() {
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets").to_string());
    let railway = Railway::open().unwrap();
    let quality = Quality::Low;
    let prefs = Preferences {
        quality,
        ballast_3d: quality.near_detail(),
        detailed_trains: quality.near_detail(),
        radio: false,
        incidents: false,
        ..Preferences::default()
    };
    let look = Look { view: View::Glide, car: 0, sitting: false, at: None, cab: None };
    let all = std::env::var("ALL").is_ok();
    let mut jobs = vec![];
    for line in railway.network.iter().filter(|l| l.code.starts_with('K')) {
        let n = line.stops.len();
        let start = (0..n - 1).find_map(|index| {
            let pick = Pick { key: line.code.clone(), index, dir: 1., booking: None, vehicle: "312025".into() };
            railway.depart(&pick, Mode::Ride, prefs.clone(), NOON, None).ok().map(|game| (pick, game.sim))
        });
        let (pick, sim) = start.unwrap_or_else(|| panic!("{}: 떠날 수 없음", line.code));
        let list = railway.stations(&pick, &sim);
        let last = list.len() - 1;
        for (i, st) in list.into_iter().enumerate().filter(|(i, _)| all || [0, last / 2, last].contains(i)) {
            jobs.push((pick.clone(), sim.clone(), st.index, format!("{} {i} {}", line.code, st.name)));
        }
    }
    let (next, wrong) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || {
        while let Some((pick, sim, index, name)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (_, mut game) = railway.go_to(pick, sim, *index, look, prefs.clone(), NOON).unwrap_or_else(|| panic!("{name}: 옮기지 못함"));
            let mut stage = Stage::default();
            let mut world = RailWorld::open(&game.sim, &railway.network, Game::first_view(Mode::Ride), 16. / 9., &mut stage).unwrap();
            let mut hand = Stagehand { world: &mut world, sink: &mut stage, complete: true };
            let mut now = 1e6;
            game.begin(&mut hand, now);
            for _ in 0..60 {
                now += 1000. / 30.;
                game.frame(&mut hand, now);
                hand.move_flight(1. / 30., Controls::default());
            }
            let c = game.sim.course.clone();
            let st = game.sim.current_platform();
            let person = &world.view.flight.person;
            let mut bad = |what: String| wrong.lock().unwrap().push(format!("{name}: {what}"));
            if world.view.mode != View::Free || !person.grounded || person.flying {
                bad(format!("{:?}, 디딤 {}, 낢 {}", world.view.mode, person.grounded, person.flying));
            }
            // 그 역의 선로에서 본 자리.
            let d = (-1200..=1200).map(|k| st.d + f64::from(k) * 0.25).min_by(|a, b| {
                let far = |d: f64| (c.frame(d).x - person.eye.x).hypot(c.frame(d).z - person.eye.z);
                far(*a).total_cmp(&far(*b))
            });
            let d = d.unwrap();
            let q = c.frame(d);
            let across = ((person.eye.z - q.z) * q.dx - (person.eye.x - q.x) * q.dz) * c.door_side(st) - st.edge;
            let high = person.feet - q.y - c.line.train.floor;
            println!("{name}: 가장자리에서 {across:.2} m 안, 역 가운데에서 {:+.0} m, 바닥과 {high:+.2} m", d - st.d);
            // 짧은 열차는 긴 열차의 승강장 앞쪽에 선다. 제 길이가 아니라 그려진 승강장의 끝으로 잰다.
            let off = d - st.d;
            let past = off.abs() > drawn_reach(&c, st, off.signum());
            if !(0.3..4.).contains(&across) || past || high.abs() > 0.3 {
                bad(format!("승강장이 아님: 가장자리에서 {across:.2} m, 역 가운데에서 {:+.0} m, 높이 {high:+.2} m", d - st.d));
            }
        }
    };
    std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(work))));
    let wrong = wrong.into_inner().unwrap();
    assert!(next.load(Ordering::Relaxed) > 100 && wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}
