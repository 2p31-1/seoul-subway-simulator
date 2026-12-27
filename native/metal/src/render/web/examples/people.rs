//! 사람을 가까이서 보는 개발용 캡처. 한 역에서 자리를 바꿔 가며 여러 장을 그린다.
//!
//! `cargo run --release -p seoul-render --features captures --example people -- <계통> <역> <1|-1> <시각> <폴더> <장면>...`
//!
//! 장면은 `이름=종류:수,수...`이고 끝에 `@초`를 붙이면 그만큼 운행을 돌린 뒤 찍는다. 초는 앞 장면보다 늦어야 한다.
//! - `seat:오른쪽,위[,화각]`: 앉은 자리에서 본다. 각도는 도.
//! - `ride:거리,오른쪽,위[,화각]`: 열차를 역에서 그만큼 지난 곳에 놓고 앉은 자리에서 본다.
//! - `dark:초,오른쪽,위[,화각]`: `ride` 뒤에, 열차가 부딪혀 객실등이 깜빡인 지 그만큼 지난 때를 같은 자리에서 본다(0.4초에 꺼짐, 0.8초 뒤에는 승객이 없음).
//! - `rail:d,x,h,d,x,h[,화각]`: 역 가운데에서 잰 선로 거리, 문이 열리는 쪽으로 간 거리, 레일 위 높이로 눈과 볼 곳.
//! - `eye:x,y,z,x,y,z[,화각]`: 월드 좌표의 눈과 볼 곳. 앱의 `--eye`, `--look-at`과 같다. 앱에서 타고 내리는 사람을 보려면 `--doors --elapsed 0 --frames <초×60>`도 준다. 자리는 같지만 나오는 사람은 다를 수 있다.
//! - `row:번호,수,노인(0|1),돌린 각도,거리,높이[,화각]`: 승강장에 여러 사람을 나란히 세워 앞에서 본다. 높이는 바닥에서 잰다.
//! - `face:얼굴,돌린 각도[,화각]`: 승강장에 그 얼굴의 사람을 세워 가까이서 본다. 노인은 머리가 흰 사람을 고른다.
//! - `stairs:번호[,화각]`: 승강장 출구 계단의 아래에서 걸어 나가는 사람을 본다. 번호는 가까운 순서.
//! - `walk:거리,순위[,화각]`: 보행자가 많은 인도를 골라 사람 사이에서 본다. 거리는 볼 곳까지.
use seoul_port::{
    geom::{Vector3, v3},
    scene::{
        derailment::Cause,
        flight::Stand,
        passengers::{Cast, Habit, Look, Piece, look as person, standing},
        platform_access::platform_exits,
        world::{RailWorld, lighting::probe_position, view::Mode as View},
    },
    seoul::environment::Preferences,
    session::{Pick, Railway},
    simulation::{Mode, Phase},
};
use seoul_render::{frame::Frame, scene::Renderer, tool::save, warm};
use std::path::Path;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [key, station, dir, time, folder, shots @ ..] = &args[..] else {
        return Err("people <계통> <역> <1|-1> <시각> <폴더> <이름=종류:수,...[@초]>...".into());
    };
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public.to_str().unwrap());
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let railway = Railway::open()?;
    let line = railway.line(key).ok_or("계통 없음")?;
    let index = line.stops.iter().position(|s| s.name == *station).ok_or("역 없음")?;
    let pick = Pick { key: key.clone(), index, dir: dir.parse().map_err(|_| "방향")?, booking: None, vehicle: line.train.number.clone() };
    let prefs = Preferences { time: time.clone(), shake: false, ..Preferences::default() };
    let mut game = railway.depart(&pick, Mode::Drive, prefs.clone(), 1_773_975_600_000., None).map_err(|_| "종점에서 출발")?;
    let size = [1440, 810];
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    renderer.warm_for(warm::Origin::Native, false);
    let mut world = RailWorld::open(&game.sim, &railway.network, View::Passenger, 16. / 9., &mut renderer)?;
    let mut now = 0.;
    let mut row = Cast::new(true);
    for shot in shots {
        let bad = || format!("장면 {shot}");
        let (name, rest) = shot.split_once('=').ok_or_else(bad)?;
        let (rest, at) = rest.split_once('@').unwrap_or((rest, "0"));
        let (kind, numbers) = rest.split_once(':').ok_or_else(bad)?;
        let n = numbers.split(',').map(str::parse).collect::<Result<Vec<f64>, _>>().map_err(|_| bad())?;
        let at: f64 = at.parse().map_err(|_| bad())?;
        while game.sim.elapsed < at {
            game.sim.step(1. / 60.);
        }
        if let ("ride", [far, ..]) = (kind, &n[..]) {
            game.sim.position = game.sim.current_platform().berth + far;
            if *far != 0. {
                (game.sim.phase, game.sim.doors) = (Phase::Driving, 0.);
            }
        }
        if let ("dark", [after, ..]) = (kind, &n[..]) {
            game.sim.derail(Cause::Collision, 0, 1.);
            world.crash(&mut game.sim, &mut renderer);
            while game.sim.derailment.as_ref().ok_or("달리는 중이 아님")?.elapsed < *after {
                game.sim.step(1. / 60.);
            }
        }
        let place = |d: f64, x: f64, h: f64| {
            let (c, st) = (&game.sim.course, game.sim.current_platform());
            let p = c.place(st.d + d, x * c.door_side(st), h);
            v3(p.x, p.y, p.z)
        };
        let lined = kind == "row" || kind == "face";
        // 줄 세운 사람 앞을 막지 않게 승객은 감춘다.
        let prefs = Preferences { passengers: !lined, ..prefs.clone() };
        let mut render = |world: &mut RailWorld, renderer: &mut Renderer| {
            world.render(&game.sim, &prefs, now, 0., true, renderer);
            now += 1000. / 60.;
        };
        let look = |world: &mut RailWorld, renderer: &mut Renderer, eye: Vector3, target: Vector3, fov: Option<&f64>| {
            if !world.view.flying() {
                world.switch_to(&game.sim, View::Free, renderer);
            }
            // 앱의 --capture로 같은 자리를 찍을 때 쓴다.
            println!("앱 {name} --eye {:.3},{:.3},{:.3} --look-at {:.3},{:.3},{:.3}", eye.x, eye.y, eye.z, target.x, target.y, target.z);
            world.stand(&game.sim, Some(Stand::World { eye, target }), 0., 0., Some(fov.copied().unwrap_or(48.)));
        };
        if !lined {
            row.begin(Cast::around(Vector3::default()));
            row.sync(&mut renderer);
        }
        let floor = game.sim.course.line.train.floor - 0.026;
        let mut line_up = |renderer: &mut Renderer, people: Vec<Look>, turn: f64, far: f64| {
            let (a, b) = (place(-4., 3.0, floor), place(-3., 3.0, floor));
            let yaw = (b.x - a.x).atan2(b.z - a.z);
            row.begin(Cast::around(a));
            let base = row.base().elements;
            let middle = (people.len() as f64 - 1.) / 2.;
            for (i, mut l) in people.into_iter().enumerate() {
                // 얼굴이 보이게 고개를 든다.
                l.habit = Habit::Idle;
                let at = place(-4., 3.0 + (i as f64 - middle) * 0.56, floor);
                let pose = standing(&l, at.x + i as f64, 0.);
                row.add(&l, &pose, [at.x - base[12], at.y, at.z - base[14]], yaw + turn.to_radians(), far, false, Default::default());
            }
            row.sync(renderer);
            row.place(renderer);
        };
        match (kind, &n[..]) {
            ("seat", [turn, tilt, fov @ ..]) => {
                if world.view.flying() {
                    world.switch_to(&game.sim, View::Passenger, &mut renderer);
                }
                world.stand(&game.sim, None, turn.to_radians(), tilt.to_radians(), fov.first().copied());
            }
            ("ride" | "dark", [_, turn, tilt, fov @ ..]) => {
                if world.view.flying() {
                    world.switch_to(&game.sim, View::Passenger, &mut renderer);
                }
                world.stand(&game.sim, None, turn.to_radians(), tilt.to_radians(), fov.first().copied());
            }
            ("rail", [d, x, h, td, tx, th, fov @ ..]) => look(&mut world, &mut renderer, place(*d, *x, *h), place(*td, *tx, *th), fov.first()),
            ("eye", [x, y, z, tx, ty, tz, fov @ ..]) => look(&mut world, &mut renderer, v3(*x, *y, *z), v3(*tx, *ty, *tz), fov.first()),
            ("row", [first, count, senior, turn, far, height, fov @ ..]) => {
                let people = (0..*count as u32).map(|i| person(*first as u32 + i, *senior == 1.)).collect();
                line_up(&mut renderer, people, *turn, *far);
                let up = |v: Vector3| v3(v.x, v.y + height, v.z);
                look(&mut world, &mut renderer, up(place(-4. + far, 3.0, floor)), up(place(-4., 3.0, floor)), fov.first());
            }
            ("face", [head, turn, fov @ ..]) => {
                let senior = *head >= 6.;
                let fits = |l: &Look| l.portrait == Some(*head as usize) && !l.pieces.iter().any(|p| matches!(p, Piece::Mask(_))) && (!senior || l.paint[2][0] > 0.2);
                let someone = (0..4000).map(|i| person(i, senior)).find(fits).ok_or("그 얼굴이 없음")?;
                let height = 1.53 * someone.build.height;
                line_up(&mut renderer, vec![someone], *turn, 0.9);
                let up = |v: Vector3| v3(v.x, v.y + height, v.z);
                look(&mut world, &mut renderer, up(place(-3.1, 3.0, floor)), up(place(-4., 3.0, floor)), fov.first());
            }
            ("stairs", [rank, fov @ ..]) => {
                let (c, st) = (&game.sim.course, game.sim.current_platform());
                let mut exits: Vec<_> = platform_exits(c, st).iter().copied().filter(|e| e.steps > 0.).collect();
                exits.sort_by(|a, b| (a.d - st.d).abs().total_cmp(&(b.d - st.d).abs()));
                let e = exits.get(*rank as usize).ok_or("계단이 없음")?;
                let back = if e.end_d < e.d { 1. } else { -1. };
                let point = |d: f64, x: f64, h: f64| {
                    let p = c.place(d, x, h);
                    v3(p.x, p.y, p.z)
                };
                // 사람의 옆모습이 보이게 난간 바깥쪽으로 조금 비켜선다.
                let eye = point(e.d + back * 4.5, e.x + 0.9, e.y + 1.55);
                let along = 0.22;
                let target = point(e.d + (e.end_d - e.d) * along, e.x, e.y + (e.end_y - e.y) * along + 0.7);
                look(&mut world, &mut renderer, eye, target, fov.first());
            }
            ("walk", [far, rank, fov @ ..]) => {
                // 길과 사람이 먼저 와야 고를 수 있다.
                look(&mut world, &mut renderer, place(0., 30., 12.), place(0., 90., 4.), None);
                render(&mut world, &mut renderer);
                let all: Vec<_> = world.walkers().flatten().filter(|w| w.way().1 < 0.5).collect();
                let middle = |w: &seoul_port::scene::street_walkers::Walker| *w.way().0[0].clone().lerp(w.way().0[1], 0.5);
                let mut ways: Vec<_> = all
                    .iter()
                    .filter(|w| w.way().0[0].distance_to(w.way().0[1]) > far + 4.)
                    .map(|w| (all.iter().filter(|o| middle(o).distance_to(w.way().0[1]) < 14.).count(), *w))
                    .collect();
                ways.sort_by_key(|w| std::cmp::Reverse(w.0));
                let mut seen: Vec<Vector3> = vec![];
                ways.retain(|w| {
                    let new = seen.iter().all(|s| s.distance_to(middle(w.1)) > 25.);
                    if new {
                        seen.push(middle(w.1));
                    }
                    new
                });
                let (count, w) = ways.get(*rank as usize).ok_or("보행자가 있는 길이 없음")?;
                let ([a, b], _) = w.way();
                let length = a.distance_to(b);
                let eye = *a.clone().lerp(b, 1. - (far + 2.) / length);
                println!("{name}: 둘레 보행자 {count}");
                let (eye, target) = (v3(eye.x, eye.y + 1.55, eye.z), v3(b.x, b.y + 0.95, b.z));
                look(&mut world, &mut renderer, eye, target, fov.first());
            }
            _ => return Err(bad()),
        }
        // 둘째 화면에서는 늦게 온 것까지 모두 있다.
        for _ in 0..2 {
            render(&mut world, &mut renderer);
        }
        let (hidden, course) = (world.hidden_from_probe(), &world.course);
        let frame = Frame {
            eye: &world.view.eye,
            lighting: &world.lighting,
            weather: &world.weather,
            glass: world.drops(),
            seconds: game.sim.elapsed,
            mirror: world.reflection.mirror.as_ref(),
            feed: world.feed.as_ref(),
            probe: probe_position(course, course.nearest(world.view.eye_distance).index),
            settings: world.settings,
            hidden_from_probe: &hidden,
            size,
            low: false,
            grade: Default::default(),
        };
        renderer.settle();
        renderer.patient(true);
        let stats = renderer.frame(&frame, size);
        renderer.wait();
        println!("{name}: 그리기 {}  삼각형 {}  빠짐 {:?}", stats.draws, stats.triangles, stats.skipped);
        save(&Path::new(folder).join(format!("{name}.png")), size, &renderer.pixels())?;
    }
    Ok(())
}
