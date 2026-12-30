//! 승객이 고른 역으로 바로 옮겨 가는 것. docs/going-to-a-station.md
use super::NETWORK;
use seoul_port::game::Game;
use seoul_port::scene::board::StationBoard;
use seoul_port::scene::world::state::board as board_input;
use seoul_port::scene::world::view::Mode as View;
use seoul_port::seoul::environment::Preferences;
use seoul_port::seoul::service::{available, departures};
use seoul_port::session::{By, Pick, Railway};
use seoul_port::simulation::saved::{Look, Saved};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::sync::LazyLock;

static RAILWAY: LazyLock<Railway> = LazyLock::new(|| {
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets").to_string());
    Railway::open().unwrap()
});
/// 셋째 칸, 짧은 열차면 마지막 칸에 선 승객.
fn look(s: &Simulation) -> Look {
    let cars = s.course.line.train.count as usize;
    Look { view: View::Passenger, car: 2.min(cars - 1), sitting: false, at: None, cab: None }
}
const NOW: f64 = 1.76e12;

fn wishes() -> Preferences {
    Preferences { radio: false, incidents: false, ..Preferences::default() }
}
/// 그 계통의 열차 하나를 탄다. 시각표가 있으면 아침 아홉 시 무렵 멀리 가는 열차다.
fn board(key: &str, dir: f64, booked: bool) -> Option<(Pick, Game)> {
    let n = NETWORK.iter().find(|l| l.code == key).unwrap().stops.len();
    let runs = if booked { Some(RAILWAY.runs(key, 0.).unwrap()) } else { None };
    (0..n - 1).find_map(|k| {
        let index = if dir > 0. { k } else { n - 1 - k };
        let booking = match &runs {
            None => None,
            Some(runs) => {
                let far = |b: &seoul_port::seoul::service::Booking| (b.run.calls[b.at].dep / 3600. - 9.).abs() - 0.1 * (b.run.calls.len() - b.at) as f64;
                let all = departures(runs, key, index, dir, 0.);
                Some(all.into_iter().filter(|b| b.at + 2 < b.run.calls.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?)
            }
        };
        let pick = Pick { key: key.into(), index, dir, booking, vehicle: "312025".into() };
        let game = RAILWAY.depart(&pick, Mode::Ride, wishes(), NOW, None).ok()?;
        Some((pick, game))
    })
}
fn go(pick: &Pick, game: &Game, index: usize) -> (Pick, Game) {
    RAILWAY.go_to(pick, &game.sim, index, look(&game.sim), wishes(), NOW).unwrap_or_else(|| panic!("{} {}: {index}로 옮기지 못함", pick.key, pick.dir))
}
fn clock(game: &Game) -> f64 {
    game.sim.environment_start / 1000. + game.sim.elapsed
}

/// 첫 역, 가운데 역, 끝 역으로 옮기면 열차가 그 역에 문을 열고 서 있고, 저장했다 이어 갈 수
/// 있으며, 다시 떠나 다음 역에 닿는다.
#[test]
fn a_train_stands_at_the_chosen_station_and_goes_on() {
    let mut wrong = vec![];
    let mut count = 0;
    for line in NETWORK.iter().filter(|l| l.code.starts_with('K')) {
        let key = &*line.code;
        for (dir, booked) in [(1., false), (-1., false), (1., true), (-1., true)] {
            if booked && !available(key) {
                continue;
            }
            let Some((mut pick, mut game)) = board(key, dir, booked) else {
                println!("{key} {dir} {booked}: 탈 열차가 없음");
                continue;
            };
            for _ in 0..60 {
                game.sim.step(1.);
            }
            let list = RAILWAY.stations(&pick, &game.sim);
            assert_eq!(list.iter().filter(|s| s.here).count(), usize::from(game.sim.stopped()), "{key} {dir}");
            // 앞으로 갔다가 끝에서 지나온 역으로 돌아온다.
            for want in [list[list.len() / 2].clone(), list[list.len() - 1].clone(), list[0].clone(), list[list.len() / 3].clone()] {
                let name = format!("{key} {dir} {} {}", if booked { "시각표" } else { "자유" }, want.name);
                // 방향이 바뀌면 역의 번호도 다를 수 있으므로 지금 목록에서 다시 찾는다.
                let now = RAILWAY.stations(&pick, &game.sim);
                let Some(target) = now.iter().find(|s| s.name == want.name) else {
                    println!("{name}: {}에는 없는 역", pick.key);
                    continue;
                };
                let (to, moved) = go(&pick, &game, target.index);
                count += 1;
                let s = &moved.sim;
                let st = s.current_platform();
                let mut bad = |what: String| wrong.push(format!("{name} → {} {}: {what}", to.key, to.dir));
                if st.stop.name != want.name {
                    bad(format!("{}에 섬", st.stop.name));
                    continue;
                }
                // 긴 열차의 승강장에서 짧은 열차는 앞쪽에 선다. 승강장의 가운데가 아니라 제 정차 위치에서 잰다.
                if s.phase != Phase::Open || s.doors != 1. || s.speed != 0. || (s.position - st.berth).abs() > 0.5 {
                    bad(format!("{:?}, 문 {:.1}, {:.1} m 어긋남", s.phase, s.doors, s.position - st.berth));
                }
                if !s.events.is_empty() || !s.results.is_empty() {
                    bad("지나친 역의 일이 남음".into());
                }
                if booked != to.booking.is_some() {
                    bad("시각표가 사라짐".into());
                }
                if let Some(service) = &s.plan.service {
                    let call = &service.times[&st.i];
                    if !(call.dep - s.service_time() > 0. && call.dep - s.service_time() < 900.) {
                        bad(format!("떠날 때까지 {:.0}초", call.dep - s.service_time()));
                    }
                    if (clock(&moved) - clock(&game) - (s.service_time() - game.sim.service_time())).abs() > 1e-3 {
                        bad("시각표와 하늘의 시각이 따로 감".into());
                    }
                    // 같은 열차면 시각표가 말하는 만큼만 움직인다.
                    // 2호선은 성수에서 다음 운행을 이어받아 번호가 바뀐다.
                    let (old, new) = (pick.booking.as_ref().unwrap(), to.booking.as_ref().unwrap());
                    let same = old.run.number == new.run.number || old.run.next.as_ref() == Some(&new.run.number);
                    if target.by == By::Same && !same && to.key != "K6" {
                        bad("같은 열차가 아님".into());
                    }
                }
                let text = Saved::new(s, &to, look(s), "real", NOW).unwrap().write();
                match Saved::read(&text, &RAILWAY.network) {
                    None => bad("저장한 운행을 읽지 못함".into()),
                    Some(saved) => {
                        let again = saved.pick(to.booking.as_ref().map(|b| b.runs.clone())).unwrap();
                        let mut on = RAILWAY.depart(&again, Mode::Ride, wishes(), NOW, None).ok().unwrap();
                        if on.resume_from(&saved, "real", NOW).is_err() || on.sim.current_platform().stop.name != want.name {
                            bad("저장한 운행을 이어 가지 못함".into());
                        }
                    }
                }
                let mut s = s.clone();
                let from = s.current;
                let end = s.elapsed + 2400.;
                while s.elapsed < end && !(s.current != from && s.stopped()) && s.derailment.is_none() {
                    s.step(0.5);
                }
                if s.current == from || !s.stopped() || s.derailment.is_some() {
                    bad(format!("다음 역에 닿지 못함({:?}, {:.0} m)", s.phase, s.position));
                }
                (pick, game) = (to, moved);
            }
        }
    }
    println!("옮긴 것 {count}번");
    assert!(count > 200 && wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}

/// 신내에서 온 6호선 열차는 응암에서 끝나지 않고 순환 구간을 돌아 다시 신내로 간다.
#[test]
fn a_line_six_train_goes_round_the_loop_and_back() {
    for booked in [true, false] {
        let (pick, mut game) = board("K6", -1., booked).unwrap();
        let first = pick.booking.as_ref().map(|b| b.run.number.clone());
        let mut seen = vec![];
        let s = &mut game.sim;
        while s.phase != Phase::End && s.elapsed < 9000. {
            s.step(1.);
            if s.doors == 1. && seen.last() != Some(&s.current) {
                seen.push(s.current);
            }
        }
        // 승강장 전광판도 차내 표시기처럼 부르고, 한 바퀴 뒤의 응암을 종착역이라 하지 않는다.
        let at = game.sim.course.stations[game.sim.current].clone();
        let shown = StationBoard::new(&game.sim.course, &at, false).update(&board_input(&game.sim)).unwrap();
        let english = shown.page % 2. == 1.;
        assert_eq!(shown.dest, if english { "Eungam Loop" } else { "응암순환" }, "{booked}");
        assert_eq!(shown.status, if english { "Now boarding" } else { "열차 정차 중" }, "{booked}");
        let names: Vec<_> = seen.iter().map(|&i| game.sim.course.stations[i].stop.name.as_str()).collect();
        assert_eq!(names[names.len() - 8..], ["새절", "응암", "역촌", "불광", "독바위", "연신내", "구산", "응암"], "{booked}");
        let sim = &game.sim;
        let (to, next) = RAILWAY.onward(&pick, sim, look(sim), wishes(), NOW).expect("다시 신내로 가지 않음");
        assert_eq!((to.dir, &*next.sim.current_platform().stop.name), (1., "응암"));
        assert_eq!((next.sim.distance_travelled, next.sim.results.len()), (sim.distance_travelled, sim.results.len()), "{booked}");
        let ahead = next.sim.course.stations[next.sim.calls[1]].stop.name.clone();
        assert_eq!(ahead, "새절", "{booked}");
        assert!((-1. ..200.).contains(&(clock(&next) - clock(&game))), "{booked}: {}", clock(&next) - clock(&game));
        if booked {
            let number = &sim.plan.train.as_ref().unwrap().number;
            assert_ne!(Some(number), first.as_ref());
            assert_eq!(*number, next.sim.plan.train.as_ref().unwrap().number);
        }
        // 같은 자리에 같은 쪽을 보고 선다.
        let (a, b) = (sim.course.frame(sim.position), next.sim.course.frame(next.sim.position));
        assert!((a.x - b.x).hypot(a.z - b.z) < 3. && (a.yaw - b.yaw).cos() > 0.99, "{booked}: {} m", (a.x - b.x).hypot(a.z - b.z));
        // 직접 몰았으면 결과를 보도록 응암에서 끝난다.
        game.sim.mode = Mode::Drive;
        let driven = RAILWAY.onward(&pick, &game.sim, look(&game.sim), wishes(), NOW);
        assert!(driven.is_none(), "{booked}");
        let mut s = next.sim;
        for _ in 0..600 {
            s.step(1.);
        }
        assert!(s.current > 6, "{booked}: {}", s.current);
    }
}

/// 급행이 지나는 역은 완행으로 갈아타야 한다고 알리고, 옮기면 완행이 서 있다.
#[test]
fn a_station_the_express_passes_is_reached_by_a_local() {
    for booked in [false, true] {
        let (pick, game) = board("K9X", 1., booked).unwrap();
        let list = RAILWAY.stations(&pick, &game.sim);
        let by = |name: &str| list.iter().find(|s| s.name == name).unwrap();
        assert_eq!((by("샛강").by, by("동작").by), (By::Local, By::Same));
        let (to, moved) = go(&pick, &game, by("샛강").index);
        assert_eq!((&*to.key, &*moved.sim.current_platform().stop.name), ("K9", "샛강"));
        let (to, moved) = go(&pick, &game, by("동작").index);
        assert_eq!((&*to.key, &*moved.sim.current_platform().stop.name), ("K9X", "동작"));
    }
}
/// 시각표가 없는 운행은 가는 데 걸릴 만큼 시각이 흐르고, 지나온 역으로 가면 그만큼 되돌아간다.
#[test]
fn the_clock_moves_with_the_passenger() {
    let (pick, game) = board("K3", 1., false).unwrap();
    let list = RAILWAY.stations(&pick, &game.sim);
    let (there, far) = go(&pick, &game, list[10].index);
    let passed = clock(&far) - clock(&game);
    assert!((900. ..2400.).contains(&passed), "{passed}");
    let (_, back) = go(&there, &far, list[4].index);
    let returned = clock(&back) - clock(&far);
    assert!(returned < -400. && -returned < passed, "{returned}");
    assert_eq!(back.sim.timing().unwrap().late, Some(0.));
}
#[test]
fn the_controls_cannot_be_taken_elsewhere() {
    let (pick, _) = board("K3", 1., false).unwrap();
    let game = RAILWAY.depart(&pick, Mode::Drive, wishes(), NOW, None).ok().unwrap();
    assert!(RAILWAY.stations(&pick, &game.sim).is_empty());
    assert!(RAILWAY.go_to(&pick, &game.sim, 5, look(&game.sim), wishes(), NOW).is_none());
}
