use super::*;
#[path = "train_map/opening.rs"] pub(super) mod opening;
use seoul_port::{
    drive::wiper::Speed,
    scene::{derailment::Cause, person::Controls, world::view::Post},
    seoul::environment::Preferences,
    simulation::Phase,
};
use seoul_ui::{
    interface::Phase as Finger,
    touch::{Part, trip::View as Seen},
};

/// A scene without any picture.
struct Still {
    mode: Camera,
    car: usize,
    sitting: bool,
    frames: usize,
    /// What every step on foot or in the air was given.
    steps: Vec<Controls>,
    /// What every frame of walking through the car was given.
    strolls: Vec<[f64; 2]>,
    /// The same in the cab, with the hurry.
    paces: Vec<([f64; 2], bool)>,
    /// How often somebody sat down on the seat, and chose the cab again.
    seats: [usize; 2],
    post: Post,
    /// The next step leads out onto a platform.
    door: bool,
    wiper: Speed,
}
impl Still {
    fn new(mode: Camera) -> Self {
        Self { mode, car: 0, sitting: false, frames: 0, steps: vec![], strolls: vec![], paces: vec![], seats: [0; 2], post: Post::default(), door: false, wiper: Speed::Off }
    }
}
impl Scene for Still {
    fn mode(&self) -> Camera {
        self.mode
    }
    fn car(&self) -> usize {
        self.car
    }
    fn sitting(&self) -> bool {
        self.sitting
    }
    fn switch_to(&mut self, _: &Simulation, mode: Camera) {
        (self.mode, self.sitting) = (mode, false);
    }
    fn reset(&mut self, _: &Simulation) {}
    fn passenger_choice(&mut self, _: &Simulation, car: usize, sitting: bool) {
        (self.car, self.sitting) = (car, sitting);
    }
    fn focus_dispatch(&mut self, _: &Simulation) {}
    fn move_flight(&mut self, _: f64, held: Controls) {
        self.steps.push(held);
    }
    fn move_cab(&mut self, _: f64) {}
    fn turn_head(&mut self, _: f64, _: f64) {}
    fn zoom(&mut self, _: f64) {}
    fn walk(&mut self, _: f64, _: f64) {}
    fn walkable(&self) -> bool {
        self.mode.riding()
    }
    fn stroll(&mut self, _: f64, forward: f64, right: f64, _: bool) {
        self.strolls.push([forward, right]);
        if std::mem::take(&mut self.door) {
            self.mode = Camera::Free;
        }
    }
    fn pace(&mut self, _: f64, forward: f64, right: f64, fast: bool) {
        self.paces.push(([forward, right], fast));
    }
    fn sit_down(&mut self) {
        self.seats[0] += 1;
    }
    fn sit_anew(&mut self) -> bool {
        let there = self.mode == Camera::Cab;
        if there {
            (self.seats[1], self.post) = (self.seats[1] + 1, Post::default());
        }
        there
    }
    fn post(&self) -> Post {
        self.post
    }
    fn take_post(&mut self, post: Post) {
        self.post = post;
    }
    fn settle(&mut self) -> Option<bool> {
        self.sitting = !self.sitting;
        Some(true)
    }
    fn wiper(&mut self, turn: bool) -> Speed {
        if turn {
            self.wiper = self.wiper.next();
        }
        self.wiper
    }
    fn render(&mut self, _: &Simulation, _: &Preferences, _: f64, _: f64) {
        self.frames += 1;
    }
    fn check_contact(&mut self, _: &mut Simulation) {}
    fn crash(&mut self, _: &mut Simulation) {}
    fn restore(&mut self) {}
    fn update_settings(&mut self) {}
}

/// 2026-03-20 12:00 in Seoul
const NOON: f64 = 1_773_975_600_000.;
struct Player {
    session: Session,
    /// The names in use. They are the same for the whole program.
    names: Option<std::sync::MutexGuard<'static, ()>>,
    scene: Option<Still>,
    now: f64,
    /// The file of the trip to go on with.
    file: Option<String>,
    /// What was heard.
    heard: Vec<EventName>,
    /// The problems which were told.
    told: Vec<(Kind, seoul_ui::report::Facts)>,
}
impl Player {
    fn new(width: f32, height: f32) -> Self {
        Self::again(width, height, None)
    }
    /// The app is opened with this file.
    fn again(width: f32, height: f32, file: Option<String>) -> Self {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets");
        let mut session = Session::new(&data, "{}", Window { width, height, scale: 1. }).unwrap();
        session.ui.still(true);
        session.ui.patient(true);
        if let Some(text) = &file {
            session.remember(text);
        }
        let mut p = Self { session, names: None, scene: None, now: 0., file, heard: vec![], told: vec![] };
        p.frame();
        p
    }
    /// A sixtieth of a second, with what the owner does.
    fn frame(&mut self) {
        self.now += 1000. / 60.;
        self.session.frame(self.scene.as_mut(), self.now, NOON + self.now, None);
        for order in self.session.orders() {
            match order {
                Order::Open { ticket, view, .. } => {
                    let mut scene = Still::new(view);
                    assert!(self.session.opened(ticket, &mut scene, self.now));
                    self.scene = Some(scene);
                }
                Order::Close => self.scene = None,
                Order::Keep(trip) => self.file = trip,
                Order::Report(kind, facts) => self.told.push((kind, facts)),
                Order::Sound(Effect::Event(name, _)) => self.heard.push(name),
                _ => (),
            }
        }
    }
    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.) as usize {
            self.frame();
        }
    }
    fn point(&mut self, phase: Finger, x: f32, y: f32, touch: bool) {
        self.session.event(self.scene.as_mut(), Event::Point { phase, id: 1, x, y, touch });
    }
    fn at(&self, label: &str) -> (f32, f32) {
        let all = self.session.ui.elements();
        let e = all.iter().find(|e| e.label.contains(label) && e.kind != "text");
        let [x, y, w, h] = e.unwrap_or_else(|| panic!("{label}: {all:#?}")).rect;
        (x + w / 2., y + h / 2.)
    }
    fn click(&mut self, label: &str) {
        // Further down in a sheet one has to scroll first.
        let ui = &mut self.session.ui;
        let named = |e: &&seoul_ui::interface::Element| e.label.contains(label) && e.kind != "text";
        if !ui.elements().iter().any(|e| named(&e))
            && let Some(id) = ui.all_elements().iter().find(named).map(|e| e.id)
        {
            ui.show(id);
            self.frame();
        }
        let (x, y) = self.at(label);
        self.point(Finger::Down, x, y, false);
        self.point(Finger::Up, x, y, false);
        // The first may only open the scene.
        self.frame();
        self.frame();
    }
    fn press(&mut self, code: &str) {
        let key = Key::parse(code).unwrap();
        self.session.key(self.scene.as_mut(), KeyPress { key, repeat: false, shift: false, control: false, command: false }, true);
        self.session.key(self.scene.as_mut(), KeyPress { key, repeat: false, shift: false, control: false, command: false }, false);
        self.frame();
    }
    fn sim(&self) -> &Simulation {
        &self.session.game().expect("a trip").sim
    }
    fn says(&self, text: &str) -> bool {
        self.session.ui.elements().iter().any(|e| e.label.contains(text))
    }
}

/// The dispatch camera and the paused train map are separate actions. Only
/// the latter offers the call list and the time–distance diagram.
#[test]
fn train_map_is_visible_without_scrolling_when_the_phone_is_held_sideways() {
    for mode in [Mode::Drive, Mode::Ride] {
        let mut p = Player::new(1440., 900.);
        let index = p.session.network().iter().find(|line| line.code == "K7").unwrap().home;
        p.session.set_out(Pick { key: "K7".into(), index, dir: 1., booking: None, vehicle: "312025".into() }, mode);
        p.frame();
        p.frame();
        if mode == Mode::Drive {
            assert!(p.says("관제 시점") && !p.says("열차 위치"));
            p.press("Digit7");
            assert!(p.session.ride.as_ref().unwrap().show.dispatch && p.session.ui.sheet_name().is_empty());
        }
        p.press("KeyP");
        let before = (p.sim().elapsed, p.sim().position, p.session.ui.pick());
        for (width, height, insets) in [
            (932., 430., [0., 59., 21., 59.]),
            (852., 393., [0., 59., 21., 59.]),
            (667., 375., [0.; 4]),
            (568., 320., [0.; 4]),
        ] {
            p.session.ui.resize(Window { width, height, scale: 2. }, true, insets);
            p.frame();
            let visible = p.session.ui.elements();
            let key = format!("{width}×{height} {mode:?}");
            let button = |text: &str| visible.iter().find(|e| e.kind == "button" && e.label == text && !e.disabled)
                .unwrap_or_else(|| panic!("{key} {text}")).rect;
            let map = button("열차 위치");
            let guide = visible.iter().find(|e| e.kind == "text" && e.label.contains("열차 위치")
                && e.label.contains("정차·통과 계획표") && e.label.contains("다이어그램")).expect("map guide").rect;
            let restart = button("다시 시작");
            assert!(map[1] + map[3] <= guide[1] + 0.5 && guide[1] + guide[3] <= restart[1] + 0.5, "{key}");
            for [x, y, w, h] in [button("계속 운행"), map, guide, restart, button("노선도로 돌아가기")] {
                assert!(x >= insets[3] && y >= insets[0] && x + w <= width - insets[1] + 0.5 && y + h <= height - insets[2] + 0.5, "{key}");
            }
            assert!(map[2] >= 44. && map[3] >= 44.);
            assert!(!p.says("관제 시점"));
            assert_eq!(p.says("다른 역으로 이동"), mode == Mode::Ride);
        }
        // Use the button as seen on the smallest screen, never show/scroll it first.
        let (x, y) = p.at("열차 위치");
        p.point(Finger::Down, x, y, true);
        p.point(Finger::Up, x, y, true);
        p.frame();
        assert_eq!(p.session.ui.sheet_name(), "열차 위치");
        assert!(p.says("정차·통과 계획표") && p.says("다이어그램"));
        p.click("닫기");
        assert_eq!(p.session.ui.sheet_name(), "");
        assert_eq!(p.session.game().unwrap().stage, Stage::Pause);
        assert_eq!((p.sim().elapsed, p.sim().position, p.session.ui.pick()), before);
    }
}

/// An inspection must leave the trip and its saved state alone. The
/// dispatch view and the route chooser have different shortcuts.
#[test]
fn train_map_returns_to_pause_and_keeps_the_trip_frozen() {
    let mut p = Player::new(932., 430.);
    let index = p.session.network().iter().find(|l| l.code == "K7").unwrap().home;
    p.session.set_out(Pick { key: "K7".into(), index, dir: 1., booking: None, vehicle: "312025".into() }, Mode::Drive);
    p.frame();
    p.frame();
    p.press("KeyP");
    let before = (p.sim().elapsed, p.sim().position, p.sim().speed, p.session.ui.pick());
    let saved = p.file.clone();
    p.click("열차 위치");
    assert_eq!(p.session.ui.sheet_name(), "열차 위치");
    p.now += 60_000.;
    p.frame();
    p.click("정차·통과 계획표");
    assert!(p.says("운행 계획이 없습니다"));
    p.click("다이어그램");
    p.click("하루");
    for key in ["KeyP", "KeyG", "Digit7", "Escape"] {
        p.session.press(p.scene.as_mut(), key, true, Held::default());
        p.session.press(p.scene.as_mut(), key, false, Held::default());
        p.frame();
    }
    assert_eq!(p.session.ui.sheet_name(), "");
    assert_eq!(p.session.game().unwrap().stage, Stage::Pause);
    assert_eq!((p.sim().elapsed, p.sim().position, p.sim().speed, p.session.ui.pick()), before);
    assert_eq!(p.file, saved);
    p.click("계속 운행");
    assert_eq!(p.session.game().unwrap().stage, Stage::On);
    assert!(p.sim().elapsed - before.0 < 0.1);
}

#[test]
fn a_trip_without_the_start_screen_is_shown_on_the_map() {
    let mut p = Player::new(1440., 810.);
    let stop = p.session.network().iter().find(|l| l.code == "K7").unwrap().stops.iter().position(|s| s.name == "자양");
    let pick = Pick { key: "K7".into(), index: stop.unwrap(), dir: -1., booking: None, vehicle: "312025".into() };
    p.session.set_out(pick, Mode::Drive);
    let shown = p.session.ui.pick();
    assert_eq!(p.session.ui.catalog().routes[shown.route].code, "K7");
    assert_eq!((Some(shown.stop), shown.way), (stop, -1));
}

#[test]
fn the_map_names_the_train_of_a_trip_without_the_start_screen() {
    use seoul_port::seoul::{city, service};
    let mut p = Player::new(1440., 810.);
    let index = p.session.network().iter().find(|l| l.code == "K9X").unwrap().home;
    let file = city::read(&format!("data/{}", service::runs_file("K9X", 0.))).unwrap();
    let runs = service::read_runs(&file, "K9X").unwrap();
    let train = service::departures(&runs, "K9X", index, 1., 0.).swap_remove(1);
    let number = train.run.number.clone();
    let pick = Pick { key: "K9X".into(), index, dir: 1., booking: Some(train), vehicle: "312025".into() };
    p.session.set_out(pick, Mode::Drive);
    p.frame();
    p.press("KeyG");
    assert!(!p.session.riding() && p.says("운행 계속") && p.says(&number));
}

#[test]
fn a_trip_from_the_start_screen_to_the_next_station() {
    let mut p = Player::new(1440., 1300.);
    p.click("3호선");
    p.click("직접 운전");
    assert!(p.session.riding() && p.says("출입문을 닫아 주세요"));
    assert_eq!(p.sim().course.line.code, "K3");
    p.run(12.);
    p.click("문 닫기");
    p.run(8.);
    assert_eq!(p.sim().phase, Phase::Closed);
    // The button repeats while it is held.
    let (x, y) = p.at("가속");
    p.point(Finger::Down, x, y, false);
    p.run(1.);
    p.point(Finger::Up, x, y, false);
    let notch = p.sim().notch;
    assert_eq!(notch, 5);
    p.run(10.);
    assert!(p.sim().speed > 5. && p.says("타행"));
    assert!(p.scene.as_ref().unwrap().frames > 1000);
    p.press("KeyN");
    assert_eq!(p.sim().notch, 0);
    p.click("외부");
    assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Exterior);

    // Pause, look at the map, come back and leave.
    p.press("Escape");
    let at = p.sim().position;
    p.run(1.);
    assert!(p.says("계속 운행") && p.sim().position == at);
    p.click("계속 운행");
    p.click("노선도에서 위치 보기");
    assert!(!p.session.riding() && p.says("운행 계속"));
    p.press("KeyG");
    assert!(p.session.riding());
    p.run(0.5);
    assert!(p.sim().position > at);
    p.press("KeyL");
    assert!(p.says("구간 고도"));
    p.press("Escape");
    p.press("Escape");
    p.click("노선도로 돌아가기");
    assert!(p.session.game().is_none() && p.scene.is_none() && p.says("직접 운전"));
}

/// With the lever the other way round S gives power and W brakes, also on a
/// desk with two handles. The keys of the separate handles stay as they are.
#[test]
fn the_keys_follow_the_way_of_the_lever() {
    for (line, vehicle, twin) in [("K3", "", false), ("Kd", "351017", true)] {
        let mut p = Player::new(1440., 1300.);
        let index = p.session.network().iter().find(|l| l.code == line).unwrap().home;
        p.session.set_out(Pick { key: line.into(), index, dir: 1., booking: None, vehicle: vehicle.into() }, Mode::Drive);
        p.run(12.);
        p.press("Space");
        p.run(8.);
        assert!(p.sim().phase == Phase::Closed && p.says("원핸들") != twin, "{line}");
        let mut run = |pull_power: bool, keys: &[(&str, i32)]| {
            let prefs = Prefs { pull_power, ..p.session.ui.prefs.clone() };
            p.session.set(p.scene.as_mut(), prefs);
            for &(key, notch) in keys {
                p.press(key);
                assert_eq!(p.sim().notch, notch, "{line} {pull_power} {key}");
            }
        };
        run(false, &[("KeyW", 1), ("KeyS", 0), ("KeyS", -1), ("KeyW", 0)]);
        run(true, &[("KeyS", 1), ("KeyS", 2), ("KeyW", 1), ("KeyW", 0), ("KeyW", -1), ("KeyS", 0)]);
        // Q above Z brakes as if it was pushed, comma and full stop have the
        // brake alone, whatever was chosen.
        let least = if twin { 0 } else { -1 };
        for pull_power in [false, true] {
            run(pull_power, &[("KeyZ", 1), ("KeyQ", 0), ("KeyQ", least), ("KeyN", 0), ("Period", -1), ("KeyZ", if twin { -1 } else { 0 }), ("KeyN", 0), ("Period", -1), ("Comma", 0)]);
        }
    }
}

/// One button of the menu holds the screen the other way, and it is stored.
#[test]
fn the_screen_is_held_from_the_menu_of_a_trip() {
    for (width, height, label, turn) in [(393., 852., "가로 고정", "landscape"), (852., 393., "세로 고정", "portrait"), (568., 320., "세로 고정", "portrait")] {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, true, [0.; 4]);
        p.frame();
        p.click("직접 운전");
        p.run(1.);
        p.click("메뉴");
        let (x, y) = p.at(label);
        assert!(x < width && y < height);
        p.point(Finger::Down, x, y, true);
        p.point(Finger::Up, x, y, true);
        p.session.frame(p.scene.as_mut(), p.now + 1., NOON, None);
        let stored = p.session.orders().into_iter().find_map(|o| if let Order::Save(text) = o { Some(text) } else { None }).expect("저장");
        assert_eq!((&*Prefs::read(&stored).turn, &*p.session.ui.prefs.turn), (turn, turn), "{width}x{height}");
        // The trip goes on in the turned window.
        p.session.ui.resize(Window { width: height, height: width, scale: 1. }, true, [0.; 4]);
        p.run(0.5);
        assert!(p.session.riding() && p.session.game().unwrap().stage == Stage::On);
    }
    // Nobody turns the window of a Mac.
    let mut p = Player::new(640., 480.);
    p.click("직접 운전");
    p.run(1.);
    p.click("메뉴");
    assert!(!p.says("세로 고정"));
}

/// The keys of the driver do the same in the saloon, where the arrows walk.
#[test]
fn a_driver_can_walk_through_the_saloon() {
    fn hold(p: &mut Player, code: &str, down: bool) {
        let key = Key::parse(code).unwrap();
        p.session.key(p.scene.as_mut(), KeyPress { key, repeat: false, shift: false, control: false, command: false }, down);
        p.frame();
    }
    let mut p = Player::new(1440., 1300.);
    p.click("3호선");
    p.click("직접 운전");
    p.run(12.);
    p.click("문 닫기");
    p.run(8.);
    // In the cab the arrows move the reverser.
    let reverser = p.sim().reverser;
    p.press("ArrowDown");
    assert!(p.sim().reverser != reverser);
    p.press("ArrowUp");
    assert_eq!(p.sim().reverser, reverser);
    assert!(p.scene.as_ref().unwrap().strolls.is_empty());
    p.click("객실");
    assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Passenger);
    // Here they walk and leave it alone.
    hold(&mut p, "ArrowDown", true);
    p.run(0.2);
    hold(&mut p, "ArrowDown", false);
    hold(&mut p, "ArrowUp", true);
    p.run(0.2);
    hold(&mut p, "ArrowUp", false);
    let walked = std::mem::take(&mut p.scene.as_mut().unwrap().strolls);
    assert!(walked.contains(&[-1., 0.]) && walked.contains(&[1., 0.]), "{walked:?}");
    assert!(p.sim().reverser == reverser && p.sim().notch == 0);
    // W still is the handle, and nobody walks by it.
    p.press("KeyW");
    assert!(p.sim().notch > 0);
    assert!(p.scene.as_ref().unwrap().strolls.iter().all(|s| *s == [0., 0.]));
    p.press("KeyN");
    assert_eq!(p.sim().notch, 0);
    p.press("KeyE");
    assert!(p.scene.as_ref().unwrap().sitting);
    // The wiper is one key in every view.
    for (view, step) in [("운전실", "간헐"), ("외부", "저속"), ("객실", "고속"), ("운전실", "정지")] {
        p.click(view);
        p.press("Semicolon");
        assert!(p.says(&format!("와이퍼 {step}")), "{view} {step}");
    }
    assert!(p.scene.as_ref().unwrap().strolls.iter().all(|s| *s == [0., 0.]));
    // Out of a door the arrow that was held does not go on turning the head.
    p.click("객실");
    p.scene.as_mut().unwrap().door = true;
    hold(&mut p, "ArrowUp", true);
    p.run(0.2);
    assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Free);
    assert!(p.session.game().unwrap().held_keys().is_empty());
    hold(&mut p, "ArrowUp", false);
}

#[test]
fn settings_reach_the_trip_and_are_stored() {
    let mut p = Player::new(1440., 1300.);
    p.session.ui.app = "1.0 (45)".into();
    p.click("직접 운전");
    p.press("Escape");
    p.click("설정");
    assert!(p.session.ui.all_elements().iter().any(|e| e.label.contains("버전 1.0 (45)")));
    p.click("눈");
    p.click("제동 보조");
    let game = p.session.game().unwrap();
    assert_eq!(game.preferences.weather.key(), "snow");
    assert!(game.sim.driver_assist);
    // Keys belong to the sheet.
    assert!(!p.session.key(p.scene.as_mut(), KeyPress { key: Key::Escape, repeat: false, shift: false, control: false, command: false }, true));
    p.session.edit(p.scene.as_mut(), edit::Key::Escape);
    p.frame();
    p.click("계속 운행");
    p.press("KeyY");
    assert!(!p.session.ui.prefs.mouse_look && !Prefs::read(&p.session.ui.prefs.write()).mouse_look);
}

/// The counter has nothing but the frames, and the readings are on their own.
#[test]
fn the_counter_and_the_readings_are_apart() {
    let mut p = Player::new(1440., 900.);
    p.session.ui.app = "1.0 (45)".into();
    p.click("3호선");
    p.click("직접 운전");
    p.session.debug = vec!["프레임 95% 9.0".into()];
    let shift = |p: &mut Player| {
        p.session.key(p.scene.as_mut(), KeyPress { key: Key::F3, repeat: false, shift: true, control: false, command: false }, true);
        p.frame();
    };
    assert!(!p.says("FPS") && !p.says("프레임 95%") && !p.says("앱 1.0"));
    p.press("F3");
    assert!(p.says("— FPS") && !p.says("프레임 95%") && !p.says("앱 1.0"));
    assert!(p.session.ui.prefs.fps && !p.session.ui.prefs.debug);
    shift(&mut p);
    assert!(p.says("— FPS") && p.says("프레임 95% 9.0") && p.says("앱 1.0 (45)") && p.says("3호선 · ") && p.says("위치 "));
    let find = |p: &Player, text: &str| p.session.ui.elements().into_iter().find(|e| e.label.contains(text)).unwrap().rect;
    let (count, first) = (find(&p, "— FPS"), find(&p, "프레임 95%"));
    assert!(count[1] + count[3] < first[1], "{count:?} {first:?}");
    p.press("F3");
    assert!(!p.says("FPS") && p.says("프레임 95%"));
    assert!(!p.session.ui.prefs.fps && Prefs::read(&p.session.ui.prefs.write()).debug);
    shift(&mut p);
    assert!(!p.says("프레임 95%") && !p.says("앱 1.0"));
}

/// Nothing changes by it, and the trip goes on after the browser.
#[test]
fn a_problem_is_told_with_the_place() {
    let mut p = Player::new(1440., 1300.);
    let told = |p: &mut Player| {
        p.click("문제 신고");
        let (kind, f) = p.told.pop().unwrap();
        assert_eq!(kind, Kind::Problem);
        // The title may have scrolled away above the button.
        assert!(p.told.is_empty() && p.session.ui.all_elements().iter().any(|e| e.label.contains("환경 설정")));
        [f.line, f.bound, f.station, f.view, f.sound]
    };
    p.click("2호선");
    p.click("설정");
    let [line, bound, station, view, sound] = told(&mut p);
    let shown = p.session.ui.pick();
    assert_eq!((&*line, &*bound, &*view, &*sound), ("2호선", "내선순환", "", "음량 74%"));
    assert_eq!(station, p.session.ui.catalog().routes[shown.route].stops[shown.stop].name);
    p.session.edit(p.scene.as_mut(), edit::Key::Escape);
    p.frame();
    p.click("3호선");
    p.click("직접 운전");
    p.click("외부");
    p.session.hide(p.scene.as_mut());
    p.frame();
    // From the pause itself, with the time on the clock of the trip.
    for (name, kind) in [("개선 요청", Kind::Improvement), ("문제 신고", Kind::Problem)] {
        p.click(name);
        let (told, f) = p.told.pop().unwrap();
        assert!(told == kind && p.told.is_empty() && p.session.game().unwrap().stage == Stage::Pause);
        assert_eq!((&*f.line, &*f.view, f.time.len(), &f.time[2..3]), ("3호선", "외부", 5, ":"));
    }
    p.click("설정");
    let from = p.sim().current_platform().stop.name.clone();
    assert_eq!(told(&mut p)[..4], ["3호선".into(), format!("{}행", p.sim().destination()), format!("{from} 정차 중"), "외부".into()]);
    p.session.edit(p.scene.as_mut(), edit::Key::Escape);
    p.frame();
    p.click("계속 운행");
    let before = p.sim().elapsed;
    p.run(1.);
    assert!(p.sim().elapsed > before + 0.9);
}

#[test]
fn a_trip_goes_on_before_the_first_frame_after_a_long_absence() {
    let mut p = Player::new(1440., 1300.);
    p.click("3호선");
    p.click("직접 운전");
    p.run(1.);
    p.session.hide(p.scene.as_mut());
    p.frame();
    assert!(p.says("계속 운행"));
    // No frames while the app is away. The finger comes before the first one.
    p.now += 60_000.;
    let before = p.sim().elapsed;
    p.click("계속 운행");
    p.run(1.);
    assert!(!p.says("계속 운행"));
    let passed = p.sim().elapsed - before;
    assert!((0.9..1.2).contains(&passed), "{passed}");
    // A long gap in the middle of a trip still pauses it.
    p.now += 60_000.;
    p.frame();
    p.frame();
    assert!(p.says("계속 운행"));
}

#[test]
fn a_booked_train_runs_by_its_timetable() {
    let mut p = Player::new(1440., 1300.);
    p.click("3호선");
    p.session.ui.prefs.time = "07:00".into();
    p.click("시간표");
    let row = p.session.ui.elements().into_iter().find(|e| e.label.starts_with("07:")).expect("trains after seven");
    p.session.activate(p.scene.as_mut(), row.id);
    p.frame();
    assert!(p.says("도착 예정"));
    p.click("탑승하기");
    let service = p.sim().plan.service.as_ref().expect("a timetable");
    assert!(service.start > 25000. && service.start < 28800.);
    assert_eq!(p.sim().mode, Mode::Ride);
    assert!(p.says("대피") || p.says("출발 07:"));
    p.run(1.);
    p.click("일시 정지");
    p.click("다시 시작");
    assert!(p.sim().plan.service.is_some());
}

/// Trains from Sinnae go round the loop at Eungam and back. They are not
/// called after the circle of Line 2, nor do they end there.
#[test]
fn a_line_six_train_is_called_after_its_loop() {
    let mut p = Player::new(1440., 1300.);
    let labels = |p: &Player| p.session.ui.all_elements().into_iter().map(|e| e.label).collect::<Vec<_>>().join("\n");
    p.session.select("K6", 7, -1.);
    p.frame();
    p.session.ui.prefs.time = "07:00".into();
    p.click("시간표");
    let row = p.session.ui.elements().into_iter().find(|e| e.label.starts_with("07:")).expect("trains after seven");
    assert!(labels(&p).contains("응암순환") && !labels(&p).contains("외선순환"), "{}", labels(&p));
    p.session.activate(p.scene.as_mut(), row.id);
    p.frame();
    assert!(p.says("응암순환") && !p.says("외선순환"));
    p.click("탑승하기");
    assert_eq!(p.session.ride.as_ref().unwrap().journey.bound(), "응암순환");
    // Its next run ends at Bonghwasan or at Sinnae.
    let onward = p.session.ride.as_ref().unwrap().pick.booking.as_ref().unwrap().follower().expect("another run");
    let end = p.sim().plan.line.stops[onward.calls.last().unwrap().station as usize].name.clone();
    assert!(["봉화산", "신내"].contains(&&*end), "{end}");
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    while sim.phase != Phase::End && sim.elapsed < 4000. {
        sim.step(1.);
    }
    assert_eq!((sim.phase, &*sim.current_platform().stop.name), (Phase::End, "응암"));
    let (journey, trip) = (readings::journey(sim), readings::trip(sim, 0.));
    let read = seoul_ui::touch::reading::read(&journey, &trip, &p.session.ride.as_ref().unwrap().show);
    assert_eq!(read.when, "정차 중");
    // For a driver the trip ends here.
    let driven = trip::Trip { mode: trip::Mode::Drive, ..trip };
    let read = seoul_ui::touch::reading::read(&journey, &driven, &p.session.ride.as_ref().unwrap().show);
    assert_eq!(read.when, "종착역");
    for _ in 0..600 {
        p.frame();
        assert!(!p.says("응암 도착") && !p.says("종착역"), "{}", labels(&p));
        if p.sim().course.dir > 0. {
            break;
        }
    }
    let ride = p.session.ride.as_ref().unwrap();
    assert_eq!((ride.journey.bound(), &*ride.game.sim.current_platform().stop.name), (format!("{end}행"), "응암"));
}

/// Whoever drives that train sees the result of the trip at Eungam.
#[test]
fn a_driver_sees_the_result_after_the_loop_at_eungam() {
    let mut p = Player::new(1440., 900.);
    p.session.select("K6", 7, -1.);
    p.frame();
    p.click("직접 운전");
    p.run(1.);
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    assert_eq!((&*sim.course.line.code, sim.mode, sim.course.dir), ("K6", Mode::Drive, -1.));
    // The automatic operation brings it round, and the doors open by themselves.
    sim.auto_doors = true;
    while sim.phase != Phase::End && sim.elapsed < 6000. {
        if sim.phase == Phase::Open && sim.stage > 20. {
            sim.use_door();
        }
        if sim.can_dispatch() {
            sim.operate_ato();
        }
        sim.step(1.);
    }
    assert_eq!((sim.phase, &*sim.current_platform().stop.name), (Phase::End, "응암"));
    let kept = |p: &Player| (p.sim().results.len(), p.sim().score(), p.sim().distance_travelled, p.sim().course.dir);
    let result = kept(&p);
    assert!(result.0 >= 7 && result.2 > 4000., "{result:?}");
    p.run(10.);
    assert!(p.session.game().unwrap().stage == Stage::Finish);
    assert_eq!(kept(&p), result);
}

#[test]
fn branches_go_on_with_the_same_trip() {
    let mut p = Player::new(1440., 1300.);
    p.click("역 이름");
    for c in ["ㄱ", "구", "굴"] {
        p.session.event(p.scene.as_mut(), Event::Compose(c.into()));
    }
    p.session.event(p.scene.as_mut(), Event::Text("구로".into()));
    p.frame();
    p.click("구로 141");
    p.click("직접 운전");
    p.run(2.);
    let elapsed = p.sim().elapsed;
    p.click("분기 · 신창");
    assert_eq!(p.sim().course.line.code, "K1S");
    assert!(p.sim().elapsed >= elapsed);
    assert_eq!(p.sim().current_platform().stop.name, "구로");
}

#[test]
fn an_accident_ends_the_trip_with_a_report() {
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    let ride = p.session.ride.as_mut().unwrap();
    let sim = &mut ride.game.sim;
    (sim.phase, sim.position, sim.speed) = (Phase::Driving, sim.position + 700., 26.);
    sim.derail(Cause::Overspeed, 0, 1.);
    p.run(6.);
    assert!(p.says("탈선으로 운행 종료") && p.says("제한속도 초과"), "{:?}", p.sim().phase);
    p.click("다시 시작");
    assert!(p.sim().derailment.is_none() && p.session.riding());
    // Again, and on with the return key.
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    (sim.phase, sim.position, sim.speed) = (Phase::Driving, sim.position + 700., 26.);
    sim.derail(Cause::Overspeed, 0, 1.);
    p.run(6.);
    assert!(p.says("탈선으로 운행 종료"));
    assert!(p.session.edit(p.scene.as_mut(), seoul_ui::edit::Key::Enter));
    p.run(0.1);
    assert!(p.sim().derailment.is_none() && p.session.riding());
}

/// The buttons of the replay, and back to the drive before the accident.
#[test]
fn an_accident_can_be_watched_and_undone() {
    for (width, height, touch) in [(1440., 810., false), (390., 844., true), (844., 390., true)] {
        // The start screen of a low window has to be scrolled to its button.
        let mut p = Player::new(width, 1300.);
        let insets = if touch { [47., 0., 34., 0.] } else { [0.; 4] };
        p.session.ui.resize(Window { width, height: 1300., scale: 1. }, touch, insets);
        p.run(0.2);
        p.click("직접 운전");
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, insets);
        let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
        (sim.phase, sim.position, sim.speed, sim.doors) = (Phase::Driving, sim.position + 300., 20., 0.);
        p.run(4.);
        let at = p.sim().position;
        p.session.ride.as_mut().unwrap().game.sim.derail(Cause::Overspeed, 0, 1.);
        p.run(0.5);
        for line in ["이전으로 돌아가기", "나가기", "추적", "측면", "위에서", "결과"] {
            assert!(p.says(line), "{line}: {:#?}", p.session.ui.elements());
        }
        let least = if touch { 44. } else { 24. };
        let mut covered = 0.;
        for e in p.session.ui.elements() {
            let [x, y, w, h] = e.rect;
            assert!(h >= least && x >= 0. && y >= 0. && x + w <= width && y + h <= height, "{e:?}");
            covered += w * h;
        }
        assert!(covered / (width * height) < if touch { 0.17 } else { 0.05 }, "{covered}");
        p.click("위에서");
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Top);
        p.press("KeyV");
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Cab);
        p.press("Digit1");
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Side);
        // Drawings have names for those who listen.
        p.click("걷기");
        p.run(0.1);
        let buttons = p.session.ui.elements();
        assert!(buttons.iter().filter(|e| e.kind == "button").all(|e| !e.label.is_empty()), "{buttons:#?}");
        for line in ["앞으로", "상승", "시점 초기화"] {
            assert_eq!(p.says(line), touch, "{line}: {buttons:#?}");
        }
        p.click("결과");
        p.run(0.1);
        assert!(p.says("탈선으로 운행 종료"));
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Scene);
        p.click("이전으로 돌아가기");
        p.run(0.1);
        assert!(p.sim().derailment.is_none() && p.sim().position < at && p.sim().notch == 0 && p.session.riding());
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Cab);
        // Neither key has a meaning in an ordinary drive.
        assert!(!p.session.press(p.scene.as_mut(), "Backspace", true, Held::default()));
    }
}

#[test]
fn touch_controls_are_new_in_every_trip() {
    let mut p = Player::new(393., 852.);
    p.session.ui.resize(Window { width: 393., height: 852., scale: 1. }, true, [59., 0., 34., 0.]);
    p.run(20.);
    p.click("직접 운전");
    p.run(1.);
    for line in ["출입문을 닫아 주세요", "비공식 시뮬레이터", "제동 거리"] {
        assert!(p.says(line), "{line}: {:#?}", p.session.ui.elements());
    }
    let names = |p: &mut Player| p.session.ui.small().unwrap().awake();
    assert!(names(&mut p), "이름은 시작 화면에서 보낸 시간과 무관하게 처음에 보인다");
    p.run(9.);
    assert!(!names(&mut p));
    p.click("메뉴");
    p.frame();
    assert!(p.session.ui.small().unwrap().sheet().is_some());
    p.press("KeyP");
    p.click("노선도로 돌아가기");
    p.run(20.);
    p.click("직접 운전");
    p.run(1.);
    assert!(names(&mut p));
    assert!(p.session.ui.small().unwrap().sheet().is_none(), "지난 운행에서 연 판");
}

/// The pad steers under a resting thumb, and a tap shorter than a frame counts.
#[test]
fn a_person_moves_under_two_thumbs() {
    for (width, height, insets) in [(393., 852., [59., 0., 34., 0.]), (852., 393., [0., 59., 21., 59.]), (568., 320., [0.; 4])] {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, true, insets);
        p.frame();
        p.click("직접 운전");
        p.run(1.);
        p.session.press(p.scene.as_mut(), "Digit9", true, Held::default());
        p.frame();
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Free);
        let step = |p: &mut Player| {
            p.scene.as_mut().unwrap().steps.clear();
            p.frame();
            p.scene.as_ref().unwrap().steps[0]
        };
        let names = ["앞으로", "뒤로", "왼쪽", "오른쪽", "웅크리기", "점프", "초기화"];
        for name in names {
            p.at(name);
        }
        let still = Controls::default();
        assert_eq!(step(&mut p), still);
        let (x, y) = p.at("앞으로");
        p.point(Finger::Down, x, y, true);
        assert_eq!(step(&mut p), Controls { forward: true, ..still });
        p.point(Finger::Move, x + 40., y, true);
        assert_eq!(step(&mut p), Controls { forward: true, right: true, ..still });
        p.point(Finger::Move, x - 40., y + 44., true);
        assert_eq!(step(&mut p), Controls { left: true, ..still });
        p.point(Finger::Up, x - 40., y + 44., true);
        assert_eq!(step(&mut p), still);
        // Down and up between two frames.
        for (name, held) in [("점프", Controls { up: true, ..still }), ("웅크리기", Controls { crouch: true, ..still })] {
            let (x, y) = p.at(name);
            p.point(Finger::Down, x, y, true);
            p.point(Finger::Up, x, y, true);
            assert_eq!(step(&mut p), held);
            assert_eq!(step(&mut p), still);
        }
        // Two quick taps before a slow frame are still two.
        let (x, y) = p.at("점프");
        for _ in 0..2 {
            p.point(Finger::Down, x, y, true);
            p.point(Finger::Up, x, y, true);
        }
        let up = Controls { up: true, ..still };
        step(&mut p);
        assert_eq!(p.scene.as_ref().unwrap().steps, [up, still, up]);
        assert_eq!(step(&mut p), still);
        p.session.press(p.scene.as_mut(), "Digit0", true, Held::default());
        p.run(0.1);
        for name in ["상승", "하강", "뛰기", "나는 속도 높이기", "km/h", "지상"] {
            assert!(p.says(name), "{name}: {:#?}", p.session.ui.elements());
        }
    }
}

/// As in the web edition, whose page stays the same when a phone is turned.
#[test]
fn turning_keeps_the_touch_controls() {
    let mut p = Player::new(393., 852.);
    let turn = |p: &mut Player, wide: bool| {
        let (size, insets) = if wide { ((852., 393.), [0., 59., 21., 59.]) } else { ((393., 852.), [59., 0., 34., 0.]) };
        p.session.ui.resize(Window { width: size.0, height: size.1, scale: 1. }, true, insets);
        p.frame();
    };
    turn(&mut p, false);
    p.click("직접 운전");
    p.run(10.);
    turn(&mut p, true);
    assert!(!p.session.ui.small().unwrap().awake(), "이름이 돌린 뒤에 다시 보인다");
    p.click("메뉴");
    p.run(1.);
    for wide in [false, true] {
        turn(&mut p, wide);
        assert!(p.session.ui.small().unwrap().sheet().is_some(), "열어 둔 판이 닫혔다");
        assert!(p.says("설정"), "{:#?}", p.session.ui.elements());
    }
    p.run(10.);
    assert!(p.session.ui.small().unwrap().sheet().is_none(), "판은 쓰지 않으면 닫힌다");
}

/// Found by scripts/parity/fingers.mjs.
#[test]
fn the_menu_stays_open_under_other_buttons() {
    let mut p = Player::new(393., 852.);
    p.session.ui.resize(Window { width: 393., height: 852., scale: 1. }, true, [59., 0., 34., 0.]);
    p.frame();
    p.click("직접 운전");
    p.run(1.);
    let sheet = |p: &mut Player| p.session.ui.small().unwrap().sheet().is_some();
    let touch = |p: &mut Player, (x, y): (f32, f32)| {
        p.point(Finger::Down, x, y, true);
        p.point(Finger::Up, x, y, true);
        p.frame();
    };
    let menu = p.at("메뉴");
    touch(&mut p, menu);
    let door = p.at("문 닫기");
    touch(&mut p, door);
    assert_eq!(p.sim().phase, Phase::Closing);
    assert!(sheet(&mut p), "문은 메뉴에 있지 않다");
    // The list of the stops wakes the names when it is touched.
    let stops = p.at("정차역과 현재 위치");
    touch(&mut p, stops);
    p.run(6.);
    assert!(!p.session.ui.small().unwrap().awake());
    let close = p.at("닫기");
    touch(&mut p, close);
    assert!(p.session.ui.small().unwrap().awake());
}

#[test]
fn a_small_window_has_the_lever() {
    let mut p = Player::new(852., 393.);
    p.session.ui.resize(Window { width: 852., height: 393., scale: 1. }, true, [0., 59., 21., 59.]);
    p.frame();
    p.click("직접 운전");
    p.run(12.);
    p.click("문 닫기");
    p.run(8.);
    assert_eq!(p.sim().phase, Phase::Closed);
    assert!(p.says("가속해 출발"));
    let hud = p.session.ui.small().expect("small controls");
    let lever = hud.spots().iter().find(|s| s.part == Part::Handle(touch::Press::Power)).unwrap().area;
    let (x, y) = (lever.x + lever.w / 2., lever.y + lever.h / 2.);
    p.point(Finger::Down, x, y, true);
    p.frame();
    for i in 1..=10 {
        p.point(Finger::Move, x, y - 8. * i as f32, true);
        p.frame();
    }
    p.point(Finger::Up, x, y - 80., true);
    assert!(p.sim().notch >= 3, "{}", p.sim().notch);
    p.run(3.);
    assert!(p.sim().speed > 0.5);
    // Menus blur the controls below them.
    let sharp = |p: &Player| {
        let s = p.session.ui.controls_picture().unwrap();
        let rows = s.pixels().chunks_exact(s.width * 4);
        rows.map(|r| r.chunks_exact(4).zip(r[4..].chunks_exact(4)).map(|(a, b)| u64::from(a[3].abs_diff(b[3]))).sum::<u64>()).sum::<u64>()
    };
    let before = sharp(&p);
    p.click("메뉴");
    p.click("일시 정지");
    assert!(sharp(&p) * 3 < before, "{} {before}", sharp(&p));
    assert!(p.says("계속 운행"));
    let show = &p.session.ride.as_ref().unwrap().show;
    assert_eq!(show.view, Seen::Cab);
}

/// A train which its brake holds can change direction, by the buttons of every
/// layout.
#[test]
fn the_reverser_moves_while_the_brake_holds() {
    use seoul_port::simulation::Reverser;
    for (width, height, touch) in [(1440., 900., false), (640., 400., false), (393., 852., true), (852., 393., true)] {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, [0.; 4]);
        p.frame();
        p.click("직접 운전");
        p.run(1.);
        if touch {
            p.click("운전대");
        }
        let name = format!("{width}x{height}");
        for notch in [-1, -3, -8, -9] {
            if notch == -9 {
                p.press("KeyB");
            }
            while p.sim().notch > notch {
                p.press("KeyS");
            }
            p.run(0.3);
            for (label, way) in [("후진", Reverser::Reverse), ("중립", Reverser::Neutral), ("전진", Reverser::Forward)] {
                p.click(label);
                p.run(0.3);
                assert_eq!((p.sim().reverser, p.sim().notch, p.sim().speed), (way, notch, 0.), "{name} {label}");
            }
        }
    }
}

/// The first step of a held lever comes 300 ms after the finger, before the
/// trip moves on in that frame, and the next ones count from there. Messages
/// keep clear of the lever.
#[test]
fn a_held_lever_steps_by_its_own_clock() {
    let mut p = Player::new(852., 393.);
    p.session.ui.resize(Window { width: 852., height: 393., scale: 1. }, true, [0., 59., 21., 59.]);
    p.frame();
    p.click("직접 운전");
    p.run(12.);
    p.click("문 닫기");
    p.run(8.);
    let spot = |p: &mut Player, press| p.session.ui.small().unwrap().spots().iter().find(|s| s.part == Part::Handle(press)).unwrap().area;
    let middle = |a: touch::Area| (a.x + a.w / 2., a.y + a.h / 2.);
    let (x, y) = middle(spot(&mut p, touch::Press::Power));
    let down = p.now;
    let frame = |p: &mut Player, after: f64| {
        p.now = down + after - 1000. / 60.;
        p.frame();
        p.sim().notch
    };
    p.point(Finger::Down, x, y, true);
    assert_eq!(frame(&mut p, 290.), 0);
    assert_eq!(p.sim().speed, 0.);
    assert_eq!(frame(&mut p, 330.), 1);
    let moved = p.sim().accel;
    assert!(moved != 0. || p.sim().speed > 0., "the trip moved on without the lever");
    assert_eq!(frame(&mut p, 605.), 1);
    assert_eq!(frame(&mut p, 615.), 2);
    p.point(Finger::Up, x, y, true);

    let (x, y) = middle(spot(&mut p, touch::Press::Emergency));
    p.point(Finger::Down, x, y, true);
    p.point(Finger::Up, x, y, true);
    p.frame();
    p.frame();
    let all = p.session.ui.elements();
    let hint = all.iter().find(|e| e.label.contains("비상제동은 길게")).expect("a hint");
    // 54 below the safe area, which is at least 6.
    assert_eq!(hint.rect[1], 60.);

    // The picture stands still for half a second, and a finger taps at its end.
    let tap = |p: &mut Player, held: f64| {
        let still = p.now;
        p.session.ui.moment(still + 450.);
        p.point(Finger::Down, x, y, true);
        p.now = still + 500.;
        p.frame();
        p.session.ui.moment(still + 450. + held);
        p.point(Finger::Up, x, y, true);
        p.frame();
        p.sim().notch
    };
    assert_ne!(tap(&mut p, 70.), touch::EMERGENCY);
    assert_eq!(tap(&mut p, 400.), touch::EMERGENCY);
}

/// A small window has the instruments of a large one as long as the pointer
/// is a mouse. Over them the wheel and a drag do not reach the camera.
#[test]
fn a_small_window_with_a_mouse_keeps_the_instruments() {
    let mut p = Player::new(640., 400.);
    p.click("직접 운전");
    p.run(1.);
    assert!(p.session.ui.small().is_none());
    assert!(p.says("공기 제동") && p.says("문 닫기"), "{:?}", p.session.ui.elements());
    let shares = p.session.ui.elements().iter().find(|e| e.label.contains("공기 제동")).unwrap().rect;
    let (x, y) = (shares[0] + 4., shares[1] + shares[3] / 2.);
    let wheel = |p: &mut Player, x, y| p.session.event(p.scene.as_mut(), Event::Wheel { x, y, dx: 0., dy: 30. });
    let drag = |p: &mut Player, x, y| {
        let at = |phase| Event::Point { phase, id: 1, x, y, touch: false };
        let used = p.session.event(p.scene.as_mut(), at(Finger::Down));
        p.session.event(p.scene.as_mut(), at(Finger::Up));
        used
    };
    let (w, h) = p.at("일시 정지");
    assert!(wheel(&mut p, x, y) && drag(&mut p, x, y) && wheel(&mut p, w, h));
    assert!(!wheel(&mut p, 320., 200.) && !drag(&mut p, 320., 200.));
    // Explained like by the web.
    p.session.event(p.scene.as_mut(), Event::Point { phase: Finger::Move, id: 1, x, y, touch: false });
    p.run(2.);
    assert!(p.says("최대 상용제동 대비 제동량"));
}

#[test]
fn the_keyboard_presses_buttons_in_a_trip() {
    let mut p = Player::new(1440., 1300.);
    // Enter also answers the control room.
    p.session.ui.prefs.radio = false;
    let press = |p: &mut Player, code: &str, how: Held| {
        let used = p.session.press(p.scene.as_mut(), code, true, how);
        p.session.press(p.scene.as_mut(), code, false, how);
        p.frame();
        p.frame();
        used
    };
    let once = Held::default();
    let reach = |p: &mut Player, name: &str| {
        for _ in 0..60 {
            if p.session.ui.ringed().is_some_and(|r| r.0 == name && r.1) {
                return;
            }
            press(p, "Tab", once);
        }
        panic!("{name} is not reached");
    };
    // From the start screen, where the space bar presses as well.
    reach(&mut p, "설정");
    assert!(press(&mut p, "Space", once) && p.session.ui.sheet_name() == "환경 설정");
    press(&mut p, "Escape", once);
    reach(&mut p, "직접 운전");
    press(&mut p, "Enter", once);
    assert!(p.session.riding() && p.session.ui.ringed().is_none());
    let rate = |p: &Player| p.session.game().unwrap().rate;
    reach(&mut p, "시간 배속");
    press(&mut p, "Enter", once);
    assert_eq!(rate(&p), 2.);
    // The button does not keep the keyboard, but the next Tab goes on there.
    assert!(!press(&mut p, "Enter", once));
    assert_eq!(rate(&p), 2.);
    press(&mut p, "Tab", Held { shift: true, ..once });
    reach(&mut p, "시간 배속");
    // Here the space bar is for the doors.
    press(&mut p, "Space", once);
    assert_eq!((rate(&p), p.sim().phase), (2., Phase::Closing));
    reach(&mut p, "제동");
    press(&mut p, "Enter", once);
    assert_eq!(p.sim().notch, -1);
    press(&mut p, "KeyP", once);
    reach(&mut p, "계속 운행");
    press(&mut p, "Enter", once);
    assert_eq!(p.session.game().unwrap().stage, Stage::On);
}

/// The page has the choice of the branches behind all other instruments.
#[test]
fn the_tab_key_comes_to_the_branches_last() {
    let mut p = Player::new(1440., 1300.);
    // Without the button to answer.
    p.session.ui.prefs.radio = false;
    let line = p.session.network().iter().find(|l| l.code == "K5").unwrap();
    let index = line.stops.iter().position(|s| s.name == "강동").unwrap();
    let pick = Pick { key: "K5".into(), index, dir: 1., booking: None, vehicle: "312025".into() };
    p.session.set_out(pick, Mode::Drive);
    p.frame();
    p.frame();
    let mut tab = |shift| {
        p.session.press(p.scene.as_mut(), "Tab", true, Held { shift, ..Held::default() });
        p.frame();
        p.session.ui.ringed().unwrap().0
    };
    assert_eq!(tab(false), "정차역과 현재 위치");
    assert!(tab(true).contains("분기"));
    assert_eq!(tab(true), "와이퍼");
    assert!(tab(false).contains("분기"));
    assert_eq!(tab(false), "정차역과 현재 위치");
    assert_eq!(tab(false), "시간 배속");
    // Also before the menu, and where a small window draws them elsewhere.
    let window = seoul_ui::desk::Window { width: 640., height: 400., scale: 1. };
    p.session.ui.resize(window, false, [0.; 4]);
    p.session.press(p.scene.as_mut(), "KeyP", true, Held::default());
    p.frame();
    p.frame();
    let mut names = vec![];
    for _ in 0..60 {
        p.session.press(p.scene.as_mut(), "Tab", true, Held::default());
        p.frame();
        names.push(p.session.ui.ringed().unwrap().0);
    }
    let menu = names.iter().position(|n| n == "계속 운행").unwrap();
    assert!(names[menu - 1].contains("분기"), "{names:?}");
    assert!(!names[menu + 1].contains("분기"), "{names:?}");
}

/// The page has the list of the stops at its very end, so that the Tab key
/// begins anew after it, also when a menu was opened since.
#[test]
fn the_tab_key_begins_anew_after_the_stops() {
    let mut p = Player::new(1440., 1300.);
    let line = p.session.network().iter().find(|l| l.code == "K4").unwrap();
    let index = line.stops.iter().position(|s| s.name == "이촌").unwrap();
    let pick = Pick { key: "K4".into(), index, dir: 1., booking: None, vehicle: "312025".into() };
    p.session.set_out(pick, Mode::Drive);
    p.frame();
    p.frame();
    for code in ["KeyL", "Escape", "KeyP", "Tab"] {
        p.session.press(p.scene.as_mut(), code, true, Held::default());
        p.session.press(p.scene.as_mut(), code, false, Held::default());
        p.frame();
        p.frame();
    }
    assert_eq!(p.session.game().unwrap().stage, Stage::Pause);
    assert_eq!(p.session.ui.ringed().unwrap().0, "정차역과 현재 위치");
}

/// The button of a passenger for the stops is behind the desk of the driver.
#[test]
fn the_tab_key_goes_on_behind_the_desk() {
    for (shift, next) in [(false, "정차역과 현재 위치"), (true, "와이퍼")] {
        let mut p = Player::new(1440., 1300.);
        // Without the button to answer.
        p.session.ui.prefs.radio = false;
        let pick = Pick { key: "K3".into(), index: 20, dir: 1., booking: None, vehicle: "312025".into() };
        p.session.set_out(pick, Mode::Ride);
        p.frame();
        p.frame();
        let press = |p: &mut Player, code: &str, shift| {
            p.session.press(p.scene.as_mut(), code, true, Held { shift, ..Held::default() });
            p.frame();
            p.frame();
            p.session.ui.ringed().map(|r| r.0)
        };
        assert!((0..60).any(|_| press(&mut p, "Tab", false).is_some_and(|n| n.starts_with("자동 운전"))));
        assert_eq!(press(&mut p, "Tab", false).as_deref(), Some("정차역과 현재 위치"));
        assert_eq!(press(&mut p, "KeyC", false), None);
        assert_eq!(press(&mut p, "Tab", shift).as_deref(), Some(next));
    }
}

/// So is a sheet, which gives the keyboard back to no button of a trip.
#[test]
fn the_tab_key_begins_anew_after_a_sheet() {
    for (shift, next) in [(false, "정차역과 현재 위치"), (true, "개선 요청")] {
        let mut p = Player::new(1440., 1300.);
        let line = p.session.network().iter().find(|l| l.code == "K4").unwrap();
        let index = line.stops.iter().position(|s| s.name == "이촌").unwrap();
        let pick = Pick { key: "K4".into(), index, dir: 1., booking: None, vehicle: "312025".into() };
        p.session.set_out(pick, Mode::Drive);
        p.frame();
        p.frame();
        let press = |p: &mut Player, code: &str, shift| {
            p.session.press(p.scene.as_mut(), code, true, Held { shift, ..Held::default() });
            p.frame();
            p.frame();
            p.session.ui.ringed().map(|r| r.0)
        };
        press(&mut p, "KeyP", false);
        while press(&mut p, "Tab", true).as_deref() != Some("설정") {}
        press(&mut p, "Enter", false);
        assert_eq!(p.session.ui.sheet_name(), "환경 설정");
        assert_eq!(press(&mut p, "Escape", false), None);
        assert_eq!(press(&mut p, "Tab", shift).as_deref(), Some(next));
    }
}

/// The button which shows the instruments again is behind them all and before
/// the menu, which shows them as well.
#[test]
fn the_tab_key_goes_on_behind_the_instruments() {
    for (code, next) in [("KeyP", "계속 운행"), ("KeyH", "정차역과 현재 위치")] {
        let mut p = Player::new(1440., 1300.);
        let line = p.session.network().iter().find(|l| l.code == "K4").unwrap();
        let index = line.stops.iter().position(|s| s.name == "이촌").unwrap();
        let pick = Pick { key: "K4".into(), index, dir: 1., booking: None, vehicle: "312025".into() };
        p.session.set_out(pick, Mode::Drive);
        p.frame();
        p.frame();
        let press = |p: &mut Player, code: &str| {
            p.session.press(p.scene.as_mut(), code, true, Held::default());
            p.session.press(p.scene.as_mut(), code, false, Held::default());
            p.frame();
            p.frame();
            p.session.ui.ringed().map(|r| r.0)
        };
        press(&mut p, "KeyH");
        assert_eq!(press(&mut p, "Tab").as_deref(), Some("계기판 표시"));
        assert_eq!(press(&mut p, code), None);
        assert_eq!(press(&mut p, "Tab").as_deref(), Some(next));
    }
}

/// The menu repeats buttons of the trip. When it closes over one of those,
/// the keyboard stays at its place, behind the last control of the trip.
#[test]
fn the_tab_key_stays_at_a_button_of_the_closed_menu() {
    let mut p = Player::new(640., 400.);
    // Without the button to answer.
    p.session.ui.prefs.radio = false;
    let line = p.session.network().iter().find(|l| l.code == "K4").unwrap();
    let index = line.stops.iter().position(|s| s.name == "이촌").unwrap();
    let pick = Pick { key: "K4".into(), index, dir: 1., booking: None, vehicle: "312025".into() };
    p.session.set_out(pick, Mode::Drive);
    p.frame();
    p.frame();
    let press = |p: &mut Player, code: &str, shift| {
        p.session.press(p.scene.as_mut(), code, true, Held { shift, ..Held::default() });
        p.session.press(p.scene.as_mut(), code, false, Held::default());
        p.frame();
        p.frame();
        p.session.ui.ringed().map(|r| r.0)
    };
    press(&mut p, "KeyP", false);
    while press(&mut p, "Tab", true).as_deref() != Some("소리 전환") {}
    assert_eq!(press(&mut p, "Escape", false), None);
    assert_eq!(press(&mut p, "Tab", true).as_deref(), Some("와이퍼"));
}

/// The time at which trips start is for the next one.
#[test]
fn the_time_of_the_start_screen_leaves_the_waiting_trip() {
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    p.run(1.);
    let began = p.session.game().unwrap().sim.environment_start;
    p.session.press(p.scene.as_mut(), "KeyG", true, Held::default());
    p.frame();
    assert!(!p.session.riding());
    p.click("실시간");
    assert!(!p.session.ui.prefs.time.is_empty());
    p.run(90.);
    p.click("고정");
    assert_eq!(p.session.game().unwrap().sim.environment_start, began);
}

/// The menu of a low window is taller than its place. Below 440 the choices go
/// two to a row and all fit.
#[test]
fn a_menu_scrolls_in_a_low_window() {
    for touch in [false, true] {
        let mut p = Player::new(640., 460.);
        if touch {
            p.session.ui.resize(Window { width: 640., height: 460., scale: 1. }, true, [0.; 4]);
            p.frame();
        }
        p.click("직접 운전");
        p.run(1.);
        p.session.press(p.scene.as_mut(), "KeyP", true, Held::default());
        p.frame();
        let moved = |p: &Player| p.session.ui.scrolled();
        assert_eq!(moved(&p), [0.], "{touch}");
        if touch {
            p.point(Finger::Down, 320., 300., true);
            p.frame();
            p.point(Finger::Move, 320., 150., true);
            p.frame();
            p.point(Finger::Up, 320., 150., true);
        } else {
            p.session.event(p.scene.as_mut(), Event::Wheel { x: 320., y: 200., dx: 0., dy: 400. });
        }
        p.frame();
        assert!(moved(&p)[0] > 20., "{touch} {:?}", moved(&p));
        // The last button can be pressed now.
        let (_, y) = p.at("개선 요청");
        assert!(y < 440., "{touch} {y}");
        // It is a new menu after a setting was changed.
        let mut prefs = p.session.ui.prefs.clone();
        prefs.shake = !prefs.shake;
        p.session.set(p.scene.as_mut(), prefs);
        p.frame();
        p.frame();
        assert_eq!(moved(&p), [0.], "{touch}");
    }
}

/// All that a trip consists of, apart from the line.
fn state(p: &Player) -> String {
    let game = p.session.game().unwrap();
    let ride = p.session.ride.as_ref().unwrap();
    let look = Look { view: Camera::Cab, car: 0, sitting: false, at: None, cab: None };
    Saved::new(&game.sim, &ride.pick, look, "", 0.).unwrap().write()
}
/// The app is ended without a word in each of these moments, opened again,
/// and the same is done as if it had not been.
#[test]
fn a_trip_goes_on_where_the_app_was_ended() {
    let moments: [(&str, f64, &[&str]); 4] = [
        ("between stations", 16., &[]),
        ("the doors are open", 3., &[]),
        ("paused", 12., &["Escape"]),
        ("in flight", 14., &["Digit0"]),
    ];
    for (name, seconds, keys) in moments {
        let mut p = Player::new(1440., 1300.);
        assert!(!p.says("계속하기"));
        p.click("3호선");
        p.click("탑승하기");
        p.run(seconds);
        for key in keys {
            p.press(key);
        }
        // At most five seconds are lost.
        let last = p.file.clone().expect(name);
        p.run(if *keys == ["Escape"] { 6. } else { 0. });
        assert_eq!(p.file.as_ref(), Some(&last), "{name}");
        while p.file.as_ref() == Some(&last) && p.session.game().unwrap().stage == Stage::On {
            p.frame();
        }
        let (wanted, mode) = (state(&p), p.scene.as_ref().unwrap().mode);

        let mut q = Player::again(1440., 1300., p.file.clone());
        assert!(q.says("계속하기") && q.says("3호선 ") && q.says(" 저장"), "{name}: {:#?}", q.session.ui.elements());
        q.click("계속하기");
        let game = q.session.game().expect(name);
        assert_eq!((game.stage, state(&q)), (Stage::Pause, wanted), "{name}");
        assert_eq!(q.scene.as_ref().unwrap().mode, mode, "{name}");
        q.run(2.);
        assert_eq!(state(&q), state(&p), "{name}: it stands still");
        assert!(q.heard.is_empty(), "{name}: {:?}", q.heard);
        p.heard.clear();
        // Both with the same steps from the same moment, to the next station.
        // A frame would not do: its length differs in the last digits.
        for r in [&mut p, &mut q] {
            let game = &mut r.session.ride.as_mut().unwrap().game;
            for _ in 0..8000 {
                game.sim.step(1. / 60.);
            }
            let events = std::mem::take(&mut game.sim.events);
            r.heard.extend(events.iter().map(|e| e.0));
        }
        assert!(p.heard.len() > 1, "{name}: {:?}", p.heard);
        assert_eq!((state(&p), &p.heard), (state(&q), &q.heard), "{name}");
        let before = q.session.game().unwrap().sim.elapsed;
        q.press("Escape");
        q.run(1.);
        let game = q.session.game().unwrap();
        assert!(game.stage == Stage::On && game.sim.elapsed > before + 0.9, "{name}");
    }
}
#[test]
fn a_kept_trip_is_forgotten_at_its_end() {
    // The player leaves.
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    p.run(1.);
    let kept = p.file.clone().expect("kept from the beginning");
    p.press("Escape");
    p.click("노선도로 돌아가기");
    assert!(p.file.is_none() && !p.says("계속하기"));
    // The button beside it.
    let mut p = Player::again(1440., 1300., Some(kept.clone()));
    p.click("저장한 운행 지우기");
    assert!(p.file.is_none() && !p.says("계속하기") && p.says("저장한 운행을 지웠습니다."));
    // Another trip takes its place only when it has begun.
    let mut p = Player::again(1440., 1300., Some(kept.clone()));
    p.click("2호선");
    assert_eq!(p.file.as_ref(), Some(&kept));
    p.click("탑승하기");
    assert!(p.file.as_ref().is_some_and(|f| f.contains("\"key\":\"K2\"")));
    // The last station.
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    sim.phase = Phase::End;
    p.run(0.1);
    assert!(p.session.game().unwrap().stage == Stage::Finish && p.file.is_none());
    p.click("노선도로 돌아가기");
    assert!(!p.says("계속하기"));
}
#[test]
fn a_file_that_cannot_be_used_is_thrown_away() {
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    let kept = p.file.clone().unwrap();
    for text in ["", "{", "null", &kept[..kept.len() / 2], &kept.replace("\"version\":1", "\"version\":0"), &kept.replace("\"key\":\"K1\"", "\"key\":\"K0\"")] {
        let p = Player::again(1440., 1300., Some(text.into()));
        assert!(p.file.is_none() && !p.says("계속하기") && p.says("직접 운전"), "{text}");
    }
    // Sound by itself, but the line has changed since.
    let from = p.sim().current_platform().stop.name.clone();
    let text = kept.replace(&format!("\"from\":\"{from}\""), "\"from\":\"없는역\"");
    assert_ne!(text, kept);
    let mut p = Player::again(1440., 1300., Some(text));
    p.click("계속하기");
    assert!(p.file.is_none() && !p.says("계속하기") && p.says("이어 갈 수 없습니다") && p.session.game().is_none());
}
/// Ended after a derailment, it goes on where the train still ran safely.
#[test]
fn a_wreck_is_not_kept() {
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    (sim.phase, sim.position, sim.speed, sim.doors) = (Phase::Driving, sim.position + 300., 20., 0.);
    p.run(14.);
    let (elapsed, notch) = (p.sim().elapsed, p.sim().notch);
    p.session.ride.as_mut().unwrap().game.sim.derail(Cause::Overspeed, 0, 1.);
    p.run(8.);
    assert!(p.says("탈선으로 운행 종료"));
    let mut q = Player::again(1440., 1300., p.file.clone());
    q.click("계속하기");
    let s = q.sim();
    assert!(s.derailment.is_none() && s.notch == 0 && notch == 0 && s.speed > 0.);
    assert!((9. ..11.).contains(&(elapsed - s.elapsed)), "{elapsed} {}", s.elapsed);
    // The same place as that of the button.
    p.click("이전으로 돌아가기");
    let back = p.sim();
    assert!((back.elapsed - s.elapsed).abs() < 1.1, "{} {}", back.elapsed, s.elapsed);
}
#[test]
fn a_booked_train_goes_on_with_its_timetable() {
    let mut p = Player::new(1440., 1300.);
    p.click("3호선");
    p.session.ui.prefs.time = "07:00".into();
    p.click("시간표");
    let row = p.session.ui.elements().into_iter().find(|e| e.label.starts_with("07:")).unwrap();
    p.session.activate(p.scene.as_mut(), row.id);
    p.frame();
    // The next one goes by the clock, as somebody who opens the app does.
    p.session.ui.prefs.time.clear();
    p.click("탑승하기");
    p.run(20.);
    p.press("Escape");
    let mut q = Player::again(1440., 1300., p.file.clone());
    q.click("계속하기");
    assert_eq!(q.sim().plan.service.as_ref().unwrap().start, p.sim().plan.service.as_ref().unwrap().start);
    assert_eq!(state(&q), state(&p));
}

/// The first drive in the rain tells of slippery rails, and no other.
#[test]
fn wet_rails_are_told_of_once() {
    let mut p = Player::new(1440., 900.);
    let told = |p: &Player| p.says("레일이 미끄럽습니다");
    p.click("직접 운전");
    assert!(p.session.riding() && !told(&p) && !p.session.ui.prefs.wet_told);
    let mut p = Player::new(1440., 900.);
    p.session.ui.prefs.weather = "rain".into();
    p.click("직접 운전");
    assert!(p.session.riding() && told(&p) && p.session.ui.prefs.wet_told);
    let mut p = Player::new(1440., 900.);
    (p.session.ui.prefs.weather, p.session.ui.prefs.wet_told) = ("rain".into(), true);
    p.click("직접 운전");
    assert!(p.session.riding() && !told(&p));
}

/// The button and Enter answer the control room, and the slider speaks of
/// millimetres.
#[test]
fn an_order_is_repeated_by_the_button() {
    let mut p = Player::new(1440., 900.);
    p.click("직접 운전");
    let open = |p: &Player| p.sim().radio.as_ref().is_some_and(|r| r.open().is_some());
    for _ in 0..60 {
        if open(&p) {
            break;
        }
        p.run(1.);
    }
    assert!(open(&p));
    // The readings follow a little later.
    p.run(0.5);
    assert!(p.says("관제"));
    p.click("무전 복창");
    p.run(0.5);
    assert!(!open(&p));
    assert!(p.says("기관사"));
    assert_eq!((p.session.ui.falling)("rain", 50.), "강한 비 15 mm/h");
}

/// Without the words of the control room the button is left. Without voice and
/// words there are no orders.
#[test]
fn an_order_without_words_keeps_its_button() {
    for (width, height, touch) in [(1440., 900., false), (393., 852., true)] {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, [0.; 4]);
        p.session.ui.prefs.radio_captions = false;
        p.frame();
        p.click("직접 운전");
        let open = |p: &Player| p.sim().radio.as_ref().is_some_and(|r| r.open().is_some());
        for _ in 0..60 {
            if open(&p) {
                break;
            }
            p.run(1.);
        }
        p.run(0.5);
        let words = p.sim().radio.as_ref().unwrap().log.last().unwrap().text.clone();
        assert!(open(&p) && !p.says(&words) && p.says("복창"), "{width}x{height}");
        p.session.ui.prefs.radio_captions = true;
        p.frame();
        assert!(p.says(&words), "{width}x{height}");
    }
    let mut p = Player::new(1440., 900.);
    (p.session.ui.prefs.radio_captions, p.session.ui.prefs.radio_voice) = (false, false);
    p.click("직접 운전");
    assert!(p.sim().radio.is_none());
}

/// The driver asks from the list, by button and by key, and hears an answer.
/// The list is shut meanwhile. Passengers have no radio to ask with.
#[test]
fn the_control_room_answers_the_driver() {
    use seoul_port::drive::{
        asking::Ask,
        radio::{From, Kind},
    };
    for (width, height, touch) in [(1440., 900., false), (640., 400., false), (393., 852., true), (852., 393., true)] {
        let name = format!("{width}x{height}");
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, [0.; 4]);
        p.session.ui.prefs.incidents = false;
        p.frame();
        p.click("직접 운전");
        p.run(1.);
        let button = if touch { "무전" } else { "관제에 물어보기" };
        p.click(button);
        assert_eq!(p.session.ui.talking(), Some(false), "{name}");
        p.click(Ask::Leave.label());
        assert_eq!((p.sim().asking(), p.session.ui.talking()), (Some(Ask::Leave), None), "{name}");
        p.run(1.);
        // The list may be looked at, but the call has to end first.
        p.press("Quote");
        assert_eq!(p.session.ui.talking(), Some(false), "{name}");
        p.press("Digit1");
        assert_eq!(p.sim().asking(), Some(Ask::Leave), "{name}");
        p.press("Escape");
        assert_eq!(p.session.ui.talking(), None, "{name}");
        for _ in 0..180 {
            let radio = p.sim().radio.as_ref().unwrap();
            if radio.open().is_some() {
                p.press("Enter");
            }
            if p.sim().asking().is_none() {
                break;
            }
            p.run(1.);
        }
        assert_eq!(p.sim().asking(), None, "{name}");
        let log = &p.sim().radio.as_ref().unwrap().log;
        let said = |from| log.iter().filter(|l| l.kind == Kind::Asked(Ask::Leave) && l.from == from).count();
        assert!(said(From::Driver) >= 2 && said(From::Control) >= 2, "{name}: {log:?}");
        // By the keys, a report of the second page.
        p.run(0.5);
        let reports: Vec<_> = p.sim().asks().into_iter().filter(|a| a.report()).collect();
        assert!(!reports.is_empty(), "{name}");
        p.press("Quote");
        p.press("Digit0");
        assert_eq!(p.session.ui.talking(), Some(true), "{name}");
        // Its last row, too, lies above the panel to drive with.
        p.click("묻기");
        assert_eq!(p.session.ui.talking(), Some(false), "{name}");
        p.click("보고하기");
        assert_eq!(p.session.ui.talking(), Some(true), "{name}");
        p.press("Digit1");
        assert_eq!((p.sim().asking(), p.session.ui.talking()), (Some(reports[0]), None), "{name}");
    }
    let mut p = Player::new(1440., 900.);
    p.click("탑승하기");
    p.run(1.);
    p.press("Quote");
    assert_eq!((p.sim().mode, p.session.ui.talking()), (Mode::Ride, None));
}

/// The words of the control room are read wherever its voice is heard, and
/// nowhere else. Without the voice they are read at the same places.
#[test]
fn the_control_room_is_read_where_it_is_heard() {
    use seoul_port::{
        audio::{Listener, radio_reach},
        drive::radio::{From, Kind, Line},
    };
    use Camera::*;
    let mut p = Player::new(1440., 900.);
    p.click("직접 운전");
    p.run(1.);
    let mut n = 0;
    for voice in [true, false] {
        p.session.ui.prefs.radio_voice = voice;
        for mode in [Mode::Drive, Mode::Ride] {
            for view in [Cab, Passenger, Window, Exterior, Front, Drone, Free, Glide, Side, Top, Scene] {
                n += 1;
                let text = format!("여기는 관제, 시험 {n}번.");
                let scene = p.scene.as_mut().unwrap();
                p.session.set_up(scene, |game, scene| {
                    (game.sim.mode, scene.mode) = (mode, view);
                    let at = game.sim.elapsed;
                    game.sim.radio.as_mut().unwrap().log.push(Line { from: From::Control, kind: Kind::Check, text: text.clone(), at });
                });
                p.session.ride.as_mut().unwrap().show.view = convert::shown(view);
                p.frame();
                assert_eq!(p.says(&text), radio_reach(mode, Listener::at(view)) > 0., "{mode:?} {view:?} {voice}");
            }
        }
    }
}

/// Subtitles move up as far as there is room, and never over anything which
/// they do not cover at their usual place.
#[test]
fn subtitles_move_up_without_covering_anything() {
    let sizes = [
        (1440., 900., false),
        (1024., 700., false),
        (800., 600., false),
        (640., 400., false),
        (700., 1000., false),
        (393., 852., true),
        (320., 568., true),
        (667., 375., true),
        (852., 393., true),
        (820., 1180., true),
    ];
    let sizes = sizes.into_iter().flat_map(|(w, h, touch)| if touch { vec![80., 140., 220.] } else { vec![140.] }.into_iter().map(move |lever| (w, h, touch, lever)));
    for (width, height, touch, lever) in sizes {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, [0.; 4]);
        p.session.ui.prefs.radio = false;
        p.session.ui.prefs.lever_size = lever;
        p.frame();
        p.click("직접 운전");
        p.run(6.);
        for caption in ["출입문 닫습니다.", "이번 역은 압구정, 압구정역입니다. 내리실 문은 오른쪽입니다. 고객 여러분께서는 안전하게 내리시기 바랍니다."] {
            let start: String = caption.chars().take(6).collect();
            let mut last = f32::MAX;
            let mut usual = vec![];
            for lift in [0., 0.5, 1.] {
                p.session.caption(caption);
                p.session.ui.prefs.caption_lift = lift;
                p.run(0.1);
                let all = p.session.ui.elements();
                let own = all.iter().find(|e| e.label.contains(&start)).unwrap_or_else(|| panic!("{width}x{height}: {all:#?}")).rect;
                let covers = |e: &&seoul_ui::interface::Element| {
                    let [x, y, w, h] = e.rect;
                    e.rect != own && x < own[0] + own[2] && own[0] < x + w && y < own[1] + own[3] && own[1] < y + h
                };
                let covered: Vec<String> = all.iter().filter(covers).map(|e| e.label.clone()).collect();
                let name = format!("{width}x{height} {lift} {lever} {caption}");
                assert!(own[1] >= 0. && own[1] <= last, "{name}: {own:?}");
                if touch || height == 400. {
                    assert!(covered.is_empty(), "{name}: {covered:?}");
                }
                if lift == 0. {
                    usual = covered;
                } else {
                    assert!(covered.iter().all(|c| usual.contains(c)), "{name}: {covered:?}");
                }
                println!("{name}: {}", own[1]);
                last = own[1];
            }
            if width == 1440. {
                assert!(last < 30., "{last}");
            }
            // Between the card and the buttons, above the state of the doors.
            if width == 1024. && caption.len() < 40 {
                assert!(last < 80., "{last}");
            }
        }
    }
}

static NAMES: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// A window in which names can be changed, and which leaves those of the app.
struct Names(Player);
impl Names {
    fn new() -> Self {
        let lock = NAMES.lock().unwrap_or_else(|e| e.into_inner());
        let mut p = Player::new(1440., 1300.);
        p.names = Some(lock);
        p.session.names_in(None);
        Self(p)
    }
}
impl Drop for Names {
    fn drop(&mut self) {
        seoul_port::operators::install(Default::default());
    }
}
/// A preset of a company which does not exist.
fn preset(name: &str) -> Vec<u8> {
    let mut book = seoul_port::operators::Book::default();
    book.entitle(name);
    book.rename(seoul_port::operators::Operator::City, "한빛도시철도", "Hanbit Metro");
    book.rename(seoul_port::operators::Operator::Gimpo, "가온골드", "Gaon Gold");
    book.write().into_bytes()
}
fn operator(p: &Player) -> String {
    let c = p.session.ui.catalog();
    c.routes[c.find("K2").unwrap()].operator.clone()
}
#[test]
fn names_are_edited_in_the_settings() {
    let mut names = Names::new();
    let p = &mut names.0;
    assert_eq!(operator(p), "서울지하철");
    p.click("설정");
    p.click("이름과 마크");
    assert_eq!(p.session.ui.sheet_name(), "이름과 마크");
    let field = |p: &Player, label: &str| p.session.ui.all_elements().into_iter().find(|e| e.kind == "field" && e.label == label).map(|e| e.value);
    assert_eq!(field(p, "한글 이름").as_deref(), Some("서울지하철"));
    // The first change makes a preset, whose name can be changed, too.
    assert!(field(p, "프리셋 이름").is_none());
    p.click("한글 이름");
    p.session.event(p.scene.as_mut(), Event::Replace("한빛".into()));
    p.frame();
    p.session.event(p.scene.as_mut(), Event::Compose("도".into()));
    p.session.event(p.scene.as_mut(), Event::Text("도시철도".into()));
    p.frame();
    assert_eq!((operator(p).as_str(), field(p, "한글 이름").as_deref()), ("한빛도시철도", Some("한빛도시철도")));
    assert_eq!(field(p, "프리셋 이름").as_deref(), Some("내 이름"));
    // An empty line is the plain name once it is left.
    p.session.event(p.scene.as_mut(), Event::Replace(String::new()));
    p.frame();
    assert_eq!((operator(p).as_str(), field(p, "한글 이름").as_deref()), ("서울지하철", Some("")));
    p.session.event(p.scene.as_mut(), Event::Blur);
    p.frame();
    assert_eq!(field(p, "한글 이름").as_deref(), Some("서울지하철"));
}
#[test]
fn a_preset_from_outside_is_shown_and_a_wrong_one_changes_nothing() {
    let mut names = Names::new();
    let p = &mut names.0;
    p.session.received(p.scene.as_mut(), Ok(b"{}".to_vec()));
    p.frame();
    assert_eq!((operator(p).as_str(), p.session.ui.sheet_name()), ("서울지하철", ""));
    p.session.received(p.scene.as_mut(), Ok(preset("한빛")));
    p.frame();
    assert_eq!((operator(p).as_str(), p.session.ui.sheet_name()), ("한빛도시철도", "이름과 마크"));
    // This line has the name of its operator.
    let c = p.session.ui.catalog();
    assert_eq!(c.routes[c.find("Km").unwrap()].name, "가온골드");
    // The facts for a report have no names of the user's.
    p.click("완료");
    assert_eq!(p.session.ui.sheet_name(), "환경 설정");
    p.click("완료");
    p.session.received(p.scene.as_mut(), Err("파일을 읽지 못했습니다.".into()));
    p.frame();
    assert_eq!((operator(p).as_str(), p.session.ui.sheet_name()), ("한빛도시철도", ""));
}
/// The note at the doors of Line 9 and the badges of the transfer signs.
#[test]
fn signs_take_the_names_of_the_settings() {
    use seoul_port::{canvas::Pen, operators::{self, Operator}, train::carriage_signs::line_nine_door};
    let _names = Names::new();
    let note = || {
        let p = Pen::new(314., 105.);
        line_nine_door(&p, "9523", 8.);
        p.read(0, 0, 314, 105)
    };
    let before = note();
    assert_eq!((note() == before, operators::badge(Operator::Gimpo)), (true, "김포"));
    let mut book = operators::Book::default();
    book.rename(Operator::Nine, "한빛선", "");
    book.rename(Operator::Gimpo, "가온골드", "");
    operators::install(book);
    assert_eq!((note() == before, operators::badge(Operator::Gimpo)), (false, "골드"));
}
#[test]
fn a_trip_goes_on_with_its_new_names() {
    let mut names = Names::new();
    let p = &mut names.0;
    p.click("직접 운전");
    p.run(3.);
    let (at, elapsed) = (p.sim().position, p.sim().elapsed);
    let before = p.session.ticket;
    p.session.received(p.scene.as_mut(), Ok(preset("한빛")));
    p.frame();
    assert_eq!(p.session.ui.sheet_name(), "이름과 마크");
    p.click("닫기");
    p.frame();
    // The scene is made anew at the same place, and waits there.
    assert_eq!(p.session.ticket, before + 1);
    assert!(p.session.riding() && p.session.game().unwrap().stage == Stage::Pause);
    assert!((p.sim().position - at).abs() < 0.5 && p.sim().elapsed >= elapsed && p.sim().elapsed - elapsed < 1.);
    // Without a change nothing is made.
    p.click("설정");
    p.click("이름과 마크");
    p.click("닫기");
    p.frame();
    assert_eq!(p.session.ticket, before + 1);
}
/// The words of the control room leave the buttons free which it asks for,
/// also on the smallest phone and while a station is announced.
#[test]
fn an_order_leaves_the_buttons_free() {
    let caption = "이번 역은 압구정, 압구정역입니다. 내리실 문은 오른쪽입니다. 고객 여러분께서는 안전하게 내리시기 바랍니다.";
    for (width, height, insets) in [(320., 568., [20., 0., 0., 0.]), (375., 667., [20., 0., 0., 0.]), (393., 852., [59., 0., 34., 0.])] {
        for lefty in [false, true] {
            let mut p = Player::new(width, height);
            p.session.ui.resize(Window { width, height, scale: 1. }, true, insets);
            p.session.ui.prefs.lefty = lefty;
            p.frame();
            p.click("직접 운전");
            for _ in 0..60 {
                if p.sim().radio.as_ref().is_some_and(|r| r.open().is_some()) {
                    break;
                }
                p.run(1.);
            }
            p.run(0.5);
            p.session.caption(caption);
            p.run(0.1);
            let all = p.session.ui.elements();
            let name = format!("{width}x{height} {lefty}");
            assert!(all.iter().any(|e| e.label.contains("복창")), "{name}: {all:#?}");
            let words: Vec<_> = all.iter().filter(|e| e.label.contains("관제  ") || e.label.contains("이번 역은 압구정")).collect();
            assert_eq!(words.len(), if height == 568. { 1 } else { 2 }, "{name}: {all:#?}");
            for w in &words {
                let [x, y, wide, high] = w.rect;
                let hit = |e: &&seoul_ui::interface::Element| e.rect[0] < x + wide && x < e.rect[0] + e.rect[2] && e.rect[1] < y + high && y < e.rect[1] + e.rect[3];
                let covered: Vec<_> = all.iter().filter(|e| e.rect != w.rect).filter(hit).map(|e| &e.label).collect();
                assert!(covered.is_empty(), "{name}: {covered:?}");
            }
        }
    }
}

/// The speed in the air changes by the buttons and by the wheel, which leaves
/// the picture as wide as it is, and is kept.
#[test]
fn the_speed_to_fly_at_is_set_in_the_air_only() {
    use seoul_port::scene::person::Person;
    let mut p = Player::new(1440., 900.);
    p.click("탑승하기");
    p.run(1.);
    assert!(!p.session.wheel(-40.), "객실에서는 화각이다");
    p.press("Digit0");
    p.run(0.2);
    let speed = |p: &Player| {
        let mut person = Person::default();
        person.set_flight(p.session.game().unwrap().preferences.flight);
        (person.flight(false) * 3.6).round()
    };
    assert_eq!(speed(&p), 40.);
    p.click("나는 속도 높이기");
    assert_eq!((p.session.ui.prefs.flight_speed, speed(&p)), (60., 60.));
    assert!(p.says("60 km/h"));
    // Up is faster. A trackpad comes in small pieces.
    assert!(p.session.wheel(-40.));
    assert_eq!(speed(&p), 80.);
    for _ in 0..4 {
        assert!(p.session.wheel(10.));
    }
    assert_eq!(speed(&p), 60.);
    for _ in 0..20 {
        p.session.wheel(-40.);
    }
    assert_eq!(speed(&p), 470.);
    let text = p.session.ui.prefs.write();
    assert_eq!(Prefs::read(&text).flight_speed, 470.);
    p.press("Digit9");
    p.run(0.2);
    assert!(!p.session.wheel(-40.) && !p.says("나는 속도"), "걸을 때는 없다");
}

/// A passenger goes straight to a station from the menu and from the list of
/// the stops. Nobody does at the controls.
#[test]
fn a_passenger_goes_straight_to_a_station() {
    for (width, height, touch) in [(1440., 900., false), (393., 852., true), (852., 393., true), (320., 568., true)] {
        let mut p = Player::new(width, height);
        p.session.ui.resize(Window { width, height, scale: 1. }, touch, [0.; 4]);
        p.frame();
        p.click("탑승하기");
        p.run(1.);
        let all = p.session.stations();
        let name = format!("{width}x{height}");
        assert!(all.len() > 5, "{name}");
        // From the menu, with nothing chosen: the button waits.
        p.press("KeyP");
        p.click("다른 역으로 이동");
        assert_eq!(p.session.ui.sheet_name(), "역으로 이동", "{name}");
        let go = |p: &Player| p.session.ui.elements().into_iter().rfind(|e| e.label.ends_with("으로 이동") && e.kind == "button" && e.rect[3] == 46.).unwrap_or_else(|| panic!("{:#?}", p.session.ui.elements()));
        assert!(go(&p).disabled, "{name}");
        let [_, y, _, h] = go(&p).rect;
        assert!(y + h <= height, "{name}: 단추가 화면 밖");
        // The one where the train stands cannot be chosen.
        let here = all.iter().position(|s| s.here).unwrap();
        let to = all.iter().enumerate().position(|(i, s)| i > here && s.by == seoul_port::session::By::Same && all.iter().filter(|o| o.name.contains(&s.name)).count() == 1).unwrap();
        p.click(&all[to].name);
        assert!(!go(&p).disabled && go(&p).label.starts_with(&all[to].name), "{name}: {:?}", go(&p));
        let [x, y, w, h] = go(&p).rect;
        p.point(Finger::Down, x + w / 2., y + h / 2., touch);
        p.point(Finger::Up, x + w / 2., y + h / 2., touch);
        p.run(0.5);
        let sim = p.sim();
        assert_eq!((sim.course.stations[sim.current].stop.name.clone(), sim.mode), (all[to].name.clone(), Mode::Ride), "{name}");
        assert!(p.session.riding() && p.session.ui.sheet_name().is_empty());
        // From the list of the stops with that one chosen.
        p.press("KeyL");
        let next = p.session.stations().into_iter().skip_while(|s| !s.here).nth(1).unwrap();
        p.click(&next.name);
        assert!(!go(&p).disabled && go(&p).label.starts_with(&next.name), "{name}: {:?}", go(&p));
        p.click("닫기");
        assert!(p.session.ui.sheet_name().is_empty());
    }
    let mut p = Player::new(1440., 900.);
    p.click("직접 운전");
    p.run(1.);
    p.press("KeyP");
    assert!(p.says("계속 운행") && !p.says("다른 역으로 이동"));
}

/// The map is an opaque sheet. Save its UI surface only, with no scene,
/// rider files, device access or screenshot code linked into the app.
#[test]
#[ignore = "열차 위치 평면 그림 · SCREENS_OUTPUT"]
fn train_map_pictures_of_the_frozen_trip() {
    use seoul_port::seoul::{city, service};
    use std::{fs, io::Write, time::Instant};

    let folder = std::path::PathBuf::from(std::env::var_os("SCREENS_OUTPUT").expect("SCREENS_OUTPUT"));
    fs::create_dir_all(&folder).unwrap();
    let window = std::env::var("SCREENS").ok();
    let route = std::env::var("TRAIN_MAP_ROUTE").ok();
    let mut saved = 0;
    for (code, index, dir, number, mode) in [
        ("K1S", 42, -1., "K1904", Mode::Drive),
        ("K2", 0, -1., "S2093", Mode::Ride),
        ("KcS", 0, 1., "K2503", Mode::Drive),
        ("Kj", 0, 1., "", Mode::Drive),
    ] {
        if route.as_ref().is_some_and(|r| r != code) { continue; }
        let booking = if number.is_empty() { None } else {
            let file = city::read(&format!("data/{}", service::runs_file(code, 0.))).unwrap();
            let runs = service::read_runs(&file, code).unwrap();
            Some(service::departures(&runs, code, index, dir, 0.).into_iter()
                .find(|b| b.run.number == number).unwrap_or_else(|| panic!("Missing {code} {number}")))
        };
        for (width, height, touch, insets) in [
            (320., 568., true, [20., 0., 0., 0.]),
            (568., 320., true, [0.; 4]),
            (430., 932., true, [59., 0., 34., 0.]),
            (932., 430., true, [0., 59., 21., 59.]),
            (744., 1133., true, [24., 0., 20., 0.]),
            (1440., 900., false, [0.; 4]),
        ] {
            let size = format!("{width}x{height}");
            if window.as_ref().is_some_and(|s| *s != size) { continue; }
            let mut p = Player::new(width, height);
            p.session.ui.resize(Window { width, height, scale: if touch { 2. } else { 1. } }, touch, insets);
            p.session.ui.prefs.incidents = false;
            p.session.set_out(Pick { key: code.into(), index, dir, booking: booking.clone(), vehicle: "312025".into() }, mode);
            p.run(0.1);
            if code == "KcS" { p.press("Digit0"); }
            p.press("KeyP");
            let before = (p.sim().elapsed, p.sim().position, p.sim().speed, p.session.ui.pick());
            let start = Instant::now();
            p.click("열차 위치");
            let opened = start.elapsed();
            assert_eq!(p.session.ui.sheet_name(), "열차 위치");
            let mut save = |p: &Player, page: &str| {
                let top = p.session.ui.surface();
                let mut f = std::io::BufWriter::new(fs::File::create(folder.join(format!("train-{code}-{size}-{page}.ppm"))).unwrap());
                writeln!(f, "P6 {} {} 255", top.width, top.height).unwrap();
                for row in top.pixels().chunks_exact(top.width as usize * 4) {
                    let rgb: Vec<u8> = row.chunks_exact(4).flat_map(|q| [q[0], q[1], q[2]]).collect();
                    f.write_all(&rgb).unwrap();
                }
                f.flush().unwrap();
                saved += 1;
            };
            save(&p, "ko-map");
            p.click("정차·통과 계획표");
            if !number.is_empty() {
                assert!(p.session.ui.all_elements().iter().any(|e| e.label.contains(number)), "{code} {number}");
            }
            save(&p, "ko-plan");
            p.click("다이어그램");
            save(&p, "ko-graph");
            if width == 320. {
                p.click("English");
                save(&p, "en-graph");
                p.click("Stops & passes");
                save(&p, "en-plan");
                p.click("Map");
                save(&p, "en-map");
            }
            let closing = Instant::now();
            assert!(p.session.edit(p.scene.as_mut(), edit::Key::Escape));
            p.frame();
            eprintln!("{code} {size} UI open {opened:?}, close {:?}", closing.elapsed());
            assert_eq!(p.session.ui.sheet_name(), "");
            assert_eq!(p.session.game().unwrap().stage, Stage::Pause);
            assert_eq!((p.sim().elapsed, p.sim().position, p.sim().speed, p.session.ui.pick()), before);
        }
    }
    assert!(saved > 0, "No matching TRAIN_MAP_ROUTE or SCREENS");
}

/// Pictures of the screens with the real lines and timetables, over a plain
/// ground: SCREENS_OUTPUT=<folder>. SCREENS=393x852 keeps one window.
#[test]
#[ignore = "그림"]
fn pictures_of_the_screens() {
    let folder = std::path::PathBuf::from(std::env::var_os("SCREENS_OUTPUT").expect("SCREENS_OUTPUT"));
    std::fs::create_dir_all(&folder).unwrap();
    let only = std::env::var("SCREENS").ok();
    let sizes = [
        (393., 852., true, [59., 0., 34., 0.]),
        (852., 393., true, [0., 59., 21., 59.]),
        (320., 568., true, [20., 0., 0., 0.]),
        (568., 320., true, [0.; 4]),
        (820., 1180., true, [24., 0., 20., 0.]),
        (1133., 744., true, [24., 0., 20., 0.]),
        (1440., 900., false, [0.; 4]),
        (900., 640., false, [0.; 4]),
    ];
    for (width, height, touch, insets) in sizes {
        let size = format!("{width}x{height}");
        if only.as_ref().is_some_and(|o| *o != size) {
            continue;
        }
        let open = || {
            let mut p = Player::new(width, height);
            p.session.ui.resize(Window { width, height, scale: if touch { 2. } else { 1. } }, touch, insets);
            p.session.ui.prefs.incidents = false;
            p.session.ui.app = "0.1.0 (50)".into();
            p.run(0.1);
            p
        };
        let save = |p: &mut Player, name: &str| {
            p.run(0.1);
            let ui = &p.session.ui;
            let top = ui.surface();
            let (w, h) = (top.width, top.height);
            let mut rgb: Vec<u8> = (0..w * h).flat_map(|i| if i / w * 2 < h { [150, 175, 200] } else { [96, 100, 98] }).collect();
            let trip = p.session.riding();
            for s in [ui.controls_picture().filter(|_| trip), Some(top)].into_iter().flatten() {
                for (q, o) in s.pixels().chunks_exact(4).zip(rgb.chunks_exact_mut(3)) {
                    for c in 0..3 {
                        o[c] = (u32::from(q[c]) + u32::from(o[c]) * (255 - u32::from(q[3])) / 255).min(255) as u8;
                    }
                }
            }
            let mut file = format!("P6 {w} {h} 255\n").into_bytes();
            file.extend(rgb);
            std::fs::write(folder.join(format!("{size}-{name}.ppm")), file).unwrap();
        };
        let mut p = open();
        for (line, stop, name) in [("K3", 3, "3호선"), ("K2", 10, "2호선"), ("K1", 60, "1호선")] {
            p.session.select(line, stop, 1.);
            p.run(0.1);
            save(&mut p, &format!("시작-{name}"));
            p.click("시간표");
            save(&mut p, &format!("시간표-{name}"));
            p.session.edit(p.scene.as_mut(), edit::Key::Escape);
            p.frame();
        }
        let down = |p: &mut Player, by: f32| {
            p.session.event(p.scene.as_mut(), Event::Wheel { x: width / 2., y: height / 2., dx: 0., dy: by });
        };
        p.session.ui.help();
        save(&mut p, "도움말");
        down(&mut p, 1e5);
        save(&mut p, "도움말-끝");
        p.session.edit(p.scene.as_mut(), edit::Key::Escape);
        p.session.ui.settings();
        save(&mut p, "설정");
        down(&mut p, 0.6 * height);
        save(&mut p, "설정-가운데");
        down(&mut p, 1e5);
        save(&mut p, "설정-끝");

        for (mode, name) in [("직접 운전", "운전"), ("탑승하기", "승객")] {
            let mut p = open();
            p.session.select("K3", 20, 1.);
            p.frame();
            p.click(mode);
            p.run(2.);
            save(&mut p, &format!("{name}-정차"));
            for (key, view) in [("Digit5", "외부"), ("Digit9", "걷기"), ("Digit0", "날기")] {
                p.press(key);
                save(&mut p, &format!("{name}-{view}"));
            }
            p.press("KeyL");
            save(&mut p, &format!("{name}-정차역"));
        }
        let mut p = open();
        p.click("직접 운전");
        p.run(1.);
        p.press("Quote");
        save(&mut p, "무전-묻기");
        p.press("Digit0");
        save(&mut p, "무전-보고");
        p.press("Digit1");
        p.run(4.);
        save(&mut p, "무전-말");
        let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
        (sim.phase, sim.position, sim.speed, sim.doors) = (Phase::Driving, sim.position + 300., 20., 0.);
        p.run(1.);
        save(&mut p, "주행");
        p.session.ride.as_mut().unwrap().game.sim.derail(Cause::Overspeed, 0, 1.);
        p.run(0.5);
        save(&mut p, "사고");
        p.click("결과");
        save(&mut p, "사고-보고");
    }
}

/// The pointer is seen where something is clicked, and else only with the key.
#[test]
fn the_pointer_hides_during_a_trip() {
    use Pointer::*;
    let mut p = Player::new(1440., 900.);
    let is = |p: &Player, want: Pointer, what: &str| {
        assert_eq!(p.session.pointer(false), want, "{what}");
        assert_eq!(p.session.pointer(true), Shown, "{what} 부름");
    };
    is(&p, Shown, "첫 화면");
    p.click("시간표");
    is(&p, Shown, "시간표");
    p.session.edit(p.scene.as_mut(), edit::Key::Escape);
    p.frame();
    p.click("직접 운전");
    p.run(1.);
    // The mouse turns the view from the start, until that is switched off.
    for want in [Held, Hidden] {
        for key in ["Digit3", "Digit4", "Digit5", "Digit6", "Digit8", "Digit9", "Digit0", "Digit2"] {
            p.press(key);
            is(&p, want, key);
        }
        p.press("KeyY");
    }
    // Everything with something to choose, and back.
    for (open, close) in [("Escape", "Escape"), ("KeyL", "Escape"), ("KeyG", "KeyG"), ("Quote", "Quote")] {
        p.press(open);
        is(&p, Shown, open);
        p.press(close);
        is(&p, Held, close);
    }
    p.session.ui.settings();
    p.frame();
    is(&p, Shown, "설정");
    p.session.edit(p.scene.as_mut(), edit::Key::Escape);
    p.frame();
    is(&p, Held, "설정을 닫음");
    let sim = &mut p.session.ride.as_mut().unwrap().game.sim;
    (sim.phase, sim.position, sim.speed) = (Phase::Driving, sim.position + 700., 26.);
    sim.derail(Cause::Overspeed, 0, 1.);
    p.frame();
    is(&p, Held, "탈선 장면");
    p.run(6.);
    is(&p, Shown, "결과");
}

/// The number pad walks and does nothing else, also while the train is driven.
#[test]
fn the_number_pad_only_walks() {
    fn key(p: &mut Player, code: &str, down: bool, control: bool, shift: bool, repeat: bool) {
        let key = Key::parse(code).unwrap();
        p.session.key(p.scene.as_mut(), KeyPress { key, repeat, shift, control, command: false }, down);
    }
    fn last(p: &Player) -> ([f64; 2], bool) {
        *p.scene.as_ref().unwrap().paces.last().unwrap()
    }
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    p.run(1.);
    let ways = [(8, [1., 0.]), (2, [-1., 0.]), (4, [0., -1.]), (6, [0., 1.]), (7, [1., -1.]), (9, [1., 1.]), (1, [-1., -1.]), (3, [-1., 1.])];
    for (n, way) in ways {
        let code = format!("Numpad{n}");
        key(&mut p, &code, true, false, false, false);
        p.frame();
        assert_eq!(last(&p), (way, false), "{n}");
        key(&mut p, "Numpad0", true, false, false, false);
        // The handle goes on meanwhile.
        let notch = p.sim().notch;
        p.press("KeyS");
        assert_eq!((last(&p), p.sim().notch), ((way, true), (notch - 1).max(-8)), "{n}");
        key(&mut p, &code, false, false, false, false);
        key(&mut p, "Numpad0", false, false, false, false);
        p.frame();
        assert_eq!(last(&p), ([0., 0.], false));
        assert_eq!(p.scene.as_ref().unwrap().mode, Camera::Cab, "{n}");
    }
    assert!(p.sim().notch > -9);
    // The seat ends the walk.
    key(&mut p, "Numpad8", true, false, false, false);
    key(&mut p, "Numpad5", true, false, false, false);
    p.frame();
    assert_eq!((last(&p), p.scene.as_ref().unwrap().seats), (([0., 0.], false), [1, 0]));
    key(&mut p, "Numpad8", false, false, false, false);
    // Without a number pad: with Control, which may be let go first.
    let notch = p.sim().notch;
    key(&mut p, "KeyW", true, true, false, false);
    p.frame();
    assert_eq!(last(&p), ([1., 0.], false));
    key(&mut p, "ShiftLeft", true, true, true, false);
    key(&mut p, "KeyD", true, true, true, false);
    p.frame();
    assert_eq!(last(&p), ([1., 1.], true));
    key(&mut p, "KeyW", true, false, false, true);
    for code in ["ShiftLeft", "KeyD", "KeyW"] {
        key(&mut p, code, false, false, false, false);
    }
    p.run(1.);
    assert_eq!((last(&p), p.sim().notch), (([0., 0.], false), notch));
    key(&mut p, "KeyE", true, true, false, false);
    assert_eq!(p.scene.as_ref().unwrap().seats, [2, 0]);
    // On foot, in the air and in the saloon.
    for (view, fast) in [("Digit9", true), ("Digit0", true), ("Digit8", true)] {
        p.press(view);
        p.run(0.1);
        let mode = p.scene.as_ref().unwrap().mode;
        for n in ["Numpad7", "Numpad0"] {
            key(&mut p, n, true, false, false, false);
        }
        p.scene.as_mut().unwrap().steps.clear();
        p.frame();
        let held = *p.scene.as_ref().unwrap().steps.last().unwrap();
        assert!(held.forward && held.left && held.fast == fast && !held.right && !held.back, "{view} {held:?}");
        for n in ["Numpad7", "Numpad0"] {
            key(&mut p, n, false, false, false, false);
        }
        p.run(0.1);
        assert_eq!(*p.scene.as_ref().unwrap().steps.last().unwrap(), Controls::default());
        assert_eq!(p.scene.as_ref().unwrap().mode, mode);
    }
    p.press("Digit3");
    key(&mut p, "Numpad3", true, false, false, false);
    p.frame();
    assert_eq!(p.scene.as_ref().unwrap().strolls.last(), Some(&[-1., 1.]));
    key(&mut p, "Numpad3", false, false, false, false);
    // Nor does it choose where the wreck is seen from.
    p.session.ride.as_mut().unwrap().game.sim.derail(Cause::Overspeed, 0, 1.);
    p.frame();
    let mode = p.scene.as_ref().unwrap().mode;
    for n in 0..10 {
        p.press(&format!("Numpad{n}"));
        assert_eq!(p.scene.as_ref().unwrap().mode, mode);
    }
}

/// The view of the cab is kept with the trip and for the next one in the same
/// kind of train. Chosen again it is as at first.
#[test]
fn the_view_of_the_cab_is_remembered() {
    let post = Post { at: Some([0.25, -8.5]), shift: 0., turn: [0.5, -0.125], zoom: -10. };
    let of = |p: &Player| p.scene.as_ref().unwrap().post;
    let mut p = Player::new(1440., 1300.);
    p.click("직접 운전");
    assert_eq!(of(&p), Post::default());
    p.scene.as_mut().unwrap().post = post;
    p.run(6.);
    p.press("Digit5");
    p.press("Escape");
    // Closed and opened again.
    let mut q = Player::again(1440., 1300., p.file.clone());
    q.click("계속하기");
    assert_eq!((of(&q), q.scene.as_ref().unwrap().mode), (post, Camera::Exterior));
    // Another trip.
    let prefs = p.session.ui.prefs.write();
    let anew = |cab: &str| {
        let mut q = Player::new(1440., 1300.);
        q.session.ui.prefs = Prefs::read(&prefs);
        q.click(cab);
        q.click("직접 운전");
        of(&q)
    };
    assert_eq!((anew("1호선"), anew("3호선")), (post, Post::default()));
    // The other end of the train is a new cab.
    p.press("Escape");
    p.session.ride.as_mut().unwrap().game.act(p.scene.as_mut().unwrap(), seoul_port::game::Action::Turn);
    p.run(1.);
    assert_eq!(of(&p), Post::default());
    // Going through the views is no second choice of the cab, nor is a key
    // that is held.
    p.scene.as_mut().unwrap().post = post;
    // As many as V goes through.
    for _ in 0..8 {
        p.press("KeyV");
    }
    let press = KeyPress { key: Key::Digit(2), repeat: true, shift: false, control: false, command: false };
    p.session.key(p.scene.as_mut(), press, true);
    assert_eq!((of(&p), p.scene.as_ref().unwrap().mode), (post, Camera::Cab));
    p.press("Digit2");
    assert_eq!((of(&p), p.scene.as_ref().unwrap().mode), (Post::default(), Camera::Cab));
    p.scene.as_mut().unwrap().post = post;
    p.click("운전실");
    assert_eq!(of(&p), Post::default());
}

/// The distance is to the train's stopping point, once, even on the way back.
/// Inspect the touch HUD's actual Draw::Text rows, not a copy of its formatter.
#[test]
fn touch_stop_berth_in_both_directions_and_after_turning() {
    fn row(p: &mut Player, door: &str, enabled: bool) -> String {
        // Draw this exact state without integrating past the stop in the same frame.
        p.now += 1000. / 60.;
        p.session.frame::<Still>(None, p.now, NOON + p.now, None);
        let r = p.session.ride.as_ref().unwrap();
        let s = &r.game.sim;
        let what = format!("{} {:+} {} {:?}", r.pick.key, s.course.dir, s.target_platform().stop.name, s.phase);
        assert_eq!(s.mode, Mode::Drive, "{what}");
        assert_eq!(r.trip.remaining(&r.journey), s.remaining(), "{what}");
        let read = touch::reading::read(&r.journey, &r.trip, &r.show);
        assert_eq!((read.door, read.door_enabled), (door, enabled), "{what}");
        let name = &s.target_platform().stop.name;
        assert_eq!(&read.next, name, "{what}");
        let when = if s.current == s.last { "종착역" } else { "정차 목표" };
        let label = format!("{when} {name} {}", read.meters);
        let hud = p.session.ui.fingers().expect("touch instruments");
        let screen = hud.screen();
        let pose = touch::frame::Pose { awake: hud.awake(), ..Default::default() };
        let mut frame = touch::frame::build(&screen, &r.journey, &r.trip, &r.show, &read, &pose);
        // texts() normally hides button captions. Expose this row after layout,
        // without changing any draw commands or the live touch targets.
        let stop = frame.spots.iter_mut().find(|s| s.part == Part::Stops).unwrap();
        assert_eq!(stop.area, hud.spots().iter().find(|s| s.part == Part::Stops).unwrap().area);
        stop.name.clear();
        let lines = frame.texts();
        let (_, a) = lines.iter().find(|(text, _)| text == &label).unwrap_or_else(|| panic!("{what}: {label} in {lines:?}"));
        assert!(a.w > 0. && a.h > 0. && a.x >= 0. && a.y >= 0. && a.x + a.w <= screen.width && a.y + a.h <= screen.height);
        // Also check that the controls surface has ink in the distance column at 1x.
        let image = p.session.ui.controls_picture().unwrap();
        let right = (a.x + a.w) as usize;
        let ink = image.pixels().chunks_exact(image.width * 4).skip(a.y as usize).take(a.h as usize)
            .any(|line| line[4 * right.saturating_sub(20)..4 * right].chunks_exact(4).any(|px| px[3] != 0));
        assert!(ink, "{what}: {label}");
        read.meters
    }
    fn approach(p: &mut Player) {
        for (left, expected) in [(1., "1.0 m"), (-1., "1.0 m 초과"), (0., "0.0 m")] {
            p.session.set_up(p.scene.as_mut().unwrap(), |game, _| {
                let s = &mut game.sim;
                // Independent samples. Do not run traffic through the skipped track.
                s.signals = None;
                s.radio = None;
                s.auto_doors = false;
                s.phase = Phase::Driving;
                s.doors = 0.;
                s.position = s.target_platform().berth - left;
            }).unwrap();
            assert_eq!(row(p, "출입문 잠김", false), expected);
        }
    }
    let mut p = Player::new(932., 430.);
    p.session.ui.resize(Window { width: 932., height: 430., scale: 1. }, true, [0.; 4]);
    for (key, name, nominal) in [("K1G", "신도림", 60.), ("Ki", "풍산", 40.), ("Kd", "고잔", 40.), ("K1", "신도림", 0.)] {
        let line = p.session.railway.line(key).unwrap();
        let index = line.stops.iter().position(|st| st.name == name).unwrap() - 1;
        p.session.set_out(Pick { key: key.into(), index, dir: 1., booking: None, vehicle: "312025".into() }, Mode::Drive);
        p.frame();
        p.frame();
        for dir in [1., -1.] {
            let s = &mut p.session.ride.as_mut().unwrap().game.sim;
            assert_eq!((&*s.course.line.code, s.course.dir), (key, dir));
            // On the return trip skip to the same platform from the other side.
            let i = s.calls.iter().position(|&i| s.course.stations[i].stop.name == name).unwrap();
            (s.current, s.target) = (s.calls[i - 1], s.calls[i]);
            let st = s.target_platform();
            let train = &s.course.line.train;
            assert_eq!((st.bank.unwrap_or(train.count) - train.count) * train.length / 2., nominal);
            // Real chainage varies with the track. Ensure we exercised a displaced berth.
            let shift = st.berth - st.d;
            assert!((shift - nominal).abs() < 2., "{key} {dir:+} {name}: {shift}");
            let target = s.target;
            approach(&mut p);

            // The arrival step advances the target before the doors open.
            p.session.set_up(p.scene.as_mut().unwrap(), |g, _| g.sim.step(1. / 60.)).unwrap();
            let s = p.sim();
            assert_eq!((s.phase, s.current, s.doors), (Phase::Stopped, target, 0.));
            assert!(s.last_error.abs() < 1e-5 && s.target == s.calls[i + 1] && s.remaining() > 100.);
            let next = row(&mut p, "문 열기", true);
            assert_ne!(next, "0.0 m");
            p.session.set_up(p.scene.as_mut().unwrap(), |g, _| {
                g.sim.use_door();
                g.sim.step(2.2);
            }).unwrap();
            assert_eq!((p.sim().phase, p.sim().doors), (Phase::Open, 1.));
            assert_eq!(row(&mut p, "문 닫기", true), next);

            // Skip to the last approach, finish the stop and use the game's Turn action.
            let s = &mut p.session.ride.as_mut().unwrap().game.sim;
            (s.current, s.target) = (s.calls[s.calls.len() - 2], s.last);
            let end = s.target_platform().stop.name.clone();
            approach(&mut p);
            p.session.set_up(p.scene.as_mut().unwrap(), |g, _| g.sim.step(1. / 60.)).unwrap();
            assert_eq!(p.sim().phase, Phase::Stopped);
            assert_eq!(row(&mut p, "문 열기", true), "도착");
            let game = &mut p.session.ride.as_mut().unwrap().game;
            game.sim.use_door();
            game.sim.step(2.2);
            assert_eq!(game.sim.phase, Phase::End);
            p.frame();
            p.session.ride.as_mut().unwrap().game.act(p.scene.as_mut().unwrap(), seoul_port::game::Action::Turn);
            p.frame();
            p.frame();
            let s = p.sim();
            assert_eq!((&s.current_platform().stop.name, s.course.dir, s.phase, s.doors), (&end, -dir, Phase::Open, 1.));
            assert_eq!(s.position, s.current_platform().berth);
            assert_eq!(s.target, s.calls[1]);
            let first = row(&mut p, "문 닫기", true);
            assert_ne!(first, "0.0 m");
            approach(&mut p);
        }
    }
}
