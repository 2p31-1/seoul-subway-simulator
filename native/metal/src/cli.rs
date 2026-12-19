//! Command-line options shared by the macOS binary and the iOS host.
use crate::{Drive, Route, app, capture as still, parse_time, render};
use glam::Vec3;
use std::path::PathBuf;
use std::sync::Arc;

fn parse_point(arg: &str, text: &str) -> Result<Vec3, String> {
    let mut parts = text.split(',');
    let mut xyz = [0.; 3];
    for component in &mut xyz {
        *component = parts
            .next()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("{arg} X,Y,Z 형식 오류"))?;
    }
    if parts.next().is_some() {
        return Err(format!("{arg} X,Y,Z 형식 오류"));
    }
    let point = Vec3::from_array(xyz);
    // Keep the renderer's four-metre sample indices inside signed i32 range.
    if point.abs().max_element() > 1e9 {
        return Err(format!("{arg} 월드 좌표 범위 초과"));
    }
    Ok(point)
}

#[derive(Default)]
struct CaptureCamera {
    eye: Option<Vec3>,
    target: Option<Vec3>,
    fov: Option<f32>,
}

impl CaptureCamera {
    fn apply(self, drive: &mut Drive, capturing: bool) -> Result<(), String> {
        if !capturing && (self.eye.is_some() || self.target.is_some() || self.fov.is_some()) {
            return Err("--eye, --look-at, --fov 옵션은 --capture 전용입니다.".into());
        }
        if let Some(fov) = self.fov {
            let focal = (fov.to_radians() * 0.5).tan().recip();
            if !(0. < fov && fov < 180. && focal.is_finite() && focal > 0.) {
                return Err("--fov 수직 시야각은 0도 초과 180도 미만이어야 합니다.".into());
            }
        }
        match (self.eye, self.target) {
            (Some(eye), Some(target)) => drive.capture_from(eye, target)?,
            (None, None) => {}
            _ => return Err("--eye와 --look-at을 함께 지정하세요.".into()),
        }
        if let Some(fov) = self.fov {
            drive.fov = fov;
        }
        Ok(())
    }
}

fn startup_args(mut args: impl Iterator<Item = String>) -> (bool, impl Iterator<Item = String>) {
    // Finder can prepend a process serial number, not a simulator option.
    let first = args.find(|arg| !arg.starts_with("-psn_"));
    (first.is_none(), first.into_iter().chain(args))
}

/// A configured session, before it is shown in a window, a capture or an
/// embedding host.
pub(crate) struct Launch {
    pub routes: Arc<Vec<Route>>,
    pub key: usize,
    pub index: usize,
    pub drive: Drive,
    pub startup: bool,
    pub headless: bool,
    pub capture: Option<PathBuf>,
    /// Pixel size of a still.
    pub size: (u32, u32),
    pub frames: Option<u64>,
    pub sampled_traction: bool,
    /// Compact HUD key hints for touch hosts.
    pub touch: bool,
    /// `--list` / `--help`: print this and exit without a session.
    pub print: Option<String>,
}

pub(crate) fn configure(args: impl Iterator<Item = String>) -> Result<Launch, String> {
    let routes = Arc::new(Route::catalog());
    configure_with(routes, args)
}

pub(crate) fn configure_with(
    routes: Arc<Vec<Route>>,
    args: impl Iterator<Item = String>,
) -> Result<Launch, String> {
    // --touch only changes the HUD; a touch launch without other options
    // still opens the route selector.
    let mut args: Vec<String> = args.collect();
    let touch = args.iter().any(|a| a == "--touch");
    args.retain(|a| a != "--touch");
    let (startup, mut args) = startup_args(args.into_iter());
    let mut menu = startup;
    let mut code = "K3".to_string();
    let mut dir = 1;
    let mut station = None;
    let mut capture = None;
    let mut headless = false;
    let mut camera = CaptureCamera::default();
    let mut frames = None;
    let mut map = false;
    let mut hidden = false;
    let mut departure = 720;
    let mut mute = false;
    let mut sampled_traction = true;
    let mut ato = false;
    let mut view = 0;
    let mut shot = still::Options::default();
    let mut paused = false;
    let mut notch = 0;
    let mut speed = 0.;
    let mut seconds = 0.;
    let mut offset = 0.;
    let mut yaw = 0.;
    let mut pitch = 0.;
    while let Some(arg) = args.next() {
        if shot.accept(&arg, &mut args)? {
            continue;
        }
        let mut value = || {
            args.next()
                .filter(|s| !s.is_empty() && !s.starts_with("--") && s != "-h")
                .ok_or_else(|| format!("{arg} 값이 필요합니다."))
        };
        let mut number = || {
            value()?
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("{arg} 숫자 형식 오류"))
        };
        match arg.as_str() {
            "--route" => code = value()?,
            "--direction" => {
                dir = match value()?.as_str() {
                    "1" => 1,
                    "-1" => -1,
                    _ => return Err("--direction 1 또는 -1".into()),
                }
            }
            "--station" => station = Some(value()?),
            "--headless" => headless = true,
            "--capture" => capture = Some(PathBuf::from(value()?)),
            "--eye" => camera.eye = Some(parse_point(&arg, &value()?)?),
            "--look-at" => camera.target = Some(parse_point(&arg, &value()?)?),
            "--fov" => camera.fov = Some(number()? as f32),
            "--frames" => {
                frames = Some(
                    value()?
                        .parse::<u64>()
                        .ok()
                        .filter(|&n| n > 0)
                        .ok_or("--frames 값은 양의 정수여야 합니다.")?,
                )
            }
            "--offset" => offset = number()?,
            "--seconds" => seconds = number()?.clamp(0., 10800.),
            "--notch" => notch = number()? as i32,
            "--speed" => speed = number()?.clamp(0., 198.) / 3.6,
            "--yaw" => yaw = number()?.to_radians() as f32,
            "--pitch" => pitch = number()?.to_radians() as f32,
            "--view" => view = shot.view(&value()?)?,
            "--menu" => menu = true,
            "--paused" => paused = true,
            "--map" => map = true,
            "--night" => departure = 1320,
            "--time" => {
                let time = value()?;
                departure = parse_time(&time).ok_or("출발 시각은 HH:MM 형식으로 입력하세요.")?;
            }
            "--ato" => ato = true,
            "--mute" => mute = true,
            "--sampled-traction" => {
                sampled_traction = match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err("--sampled-traction on 또는 off".into()),
                }
            }
            "--hide-hud" => hidden = true,
            "--list" => {
                let mut text = String::new();
                for r in routes.iter().step_by(2) {
                    text += &format!(
                        "{}  {}  {} · {} → {}\n",
                        r.code,
                        r.name,
                        r.title,
                        r.stops[0].name,
                        r.stops.last().unwrap().name
                    );
                }
                return Ok(Launch::print(routes, text));
            }
            "--help" | "-h" => {
                let text = format!(
                    "seoul-metal [--list] [--route K3] [--direction 1|-1] [--station 옥수] [--offset m] [--speed km/h] [--notch -9..5] [--seconds n] [--view cab|front|chase|drone|platform|saloon|free|flight] [--yaw deg] [--pitch deg] [--menu] [--paused] [--ato] [--time HH:MM] [--night] [--mute] [--hide-hud] [--headless] [--capture file.png [--eye X,Y,Z --look-at X,Y,Z] [--fov DEGREES]] [--frames n]\n\
                     --scene file.scn [--capture file.png] [--frames N] [--size WxH]: 웹 장면 묶음을 창 없이 그림\n\
                     --legacy: 웹 장면 대신 기존 Rust 장면으로 창 열기. 상태를 지정하는 옵션(--speed, --ato 등)도 같은 화면을 사용\n\
                     --headless: 창·소리 없이 실행 (--capture file.png 또는 --frames N 필요)\n\
                     --capture file.png: 창 없이 1440×810 PNG 저장 (--headless 생략 가능)\n\
                     --frames N: 기본은 실제 창. --headless에서는 매 프레임 1/60초 진행하며 --capture 지정 시 마지막 프레임만 저장\n\
                     --map: 열차 위치 지도 (--menu와 함께 사용하면 노선 전체 표시)\n\
                     --sampled-traction on|off: 구동음 샘플 사용(기본 on, 운전 중 T로 전환). 미지원 계통은 합성음만 사용\n\
                     --eye / --look-at: 월드 좌표(m, +Y 위쪽), --view / --yaw / --pitch 대신 사용\n\
                     --fov: 수직 시야각(기본 64도, 승강장 49도, 0도 초과 180도 미만)\n\
                     --touch: 터치 호스트용 짧은 HUD 안내\n{}",
                    still::HELP
                );
                return Ok(Launch::print(routes, text));
            }
            _ => return Err(format!("알 수 없는 옵션 {arg}")),
        }
    }
    if shot.used && capture.is_none() {
        return Err("--lens, --size, --doors 등 화면 비교 옵션은 --capture 전용입니다.".into());
    }
    if headless && capture.is_none() && frames.is_none() {
        return Err("--headless에는 --capture file.png 또는 --frames N이 필요합니다.".into());
    }
    if !headless && capture.is_some() && frames.is_some() {
        return Err("--frames와 --capture를 함께 사용하려면 --headless를 지정하세요.".into());
    }
    let key = routes
        .iter()
        .position(|r| r.code == code && r.dir == dir)
        .ok_or_else(|| format!("계통 {code} 없음. --list로 확인하세요."))?;
    let route = &routes[key];
    let mut index = match station {
        Some(name) => route
            .stops
            .iter()
            .position(|s| s.serve && (s.name == name || s.code == name))
            .ok_or_else(|| format!("{} 정차역 {name} 없음", code))?,
        None => route.default_stop,
    };
    let mut drive = Drive::new(&route.stops[index]);
    drive.position = (drive.position + offset).clamp(0., route.length as f64);
    drive.select_camera(route, view);
    drive.look(yaw, pitch);
    let fov = camera.fov;
    camera.apply(&mut drive, capture.is_some())?;

    drive.muted = mute;
    drive.hud = !hidden;
    // Replays begin after the departure tone. Live keyboard starts must
    // receive a fresh input once the tone has completed.
    if capture.is_some() || frames.is_some() || ato || speed > 0. || seconds > 0. {
        drive.advance(route, drive.buzzer);
    }
    drive.start_time(departure);
    drive.speed = speed;
    drive.power(notch);
    if ato {
        drive.dispatch(route);
        if drive.ato.is_none() {
            return Err("ATO 지원 계통의 출발역에서 정차·문 닫힘·중립 상태로 선택하세요.".into());
        }
    }
    if seconds > 0. {
        drive.advance(route, seconds);
    }
    drive.menu = menu;
    drive.paused = paused;
    if map {
        if !menu || index + 1 == route.stops.len() {
            index = route.nearest_departure(drive.position);
        }
        app::open_map(&mut drive, &routes, Some(key), (key, index));
    }
    shot.apply(&mut drive, route, (yaw, pitch), fov)?;
    Ok(Launch {
        routes,
        key,
        index,
        drive,
        startup,
        headless,
        capture,
        size: shot.size,
        frames,
        sampled_traction,
        touch,
        print: None,
    })
}

impl Launch {
    fn print(routes: Arc<Vec<Route>>, text: String) -> Self {
        let drive = Drive::new(&routes[0].stops[routes[0].default_stop]);
        Self {
            routes,
            key: 0,
            index: 0,
            drive,
            startup: false,
            headless: true,
            capture: None,
            size: (1440, 810),
            frames: None,
            sampled_traction: true,
            touch: false,
            print: Some(text),
        }
    }
}

/// The macOS command line: a window, a headless frame run or a capture.
pub fn run() -> Result<(), String> {
    let web: Vec<String> = std::env::args().skip(1).collect();
    if let Some(result) = crate::render::web::command(&web) {
        return result;
    }
    if let Some(result) = crate::audio::record::command(&web) {
        return result;
    }
    #[cfg(target_os = "macos")]
    if let Some(result) = app::native::command(&web) {
        return result;
    }
    #[cfg(feature = "web-oracle")]
    if let Some(result) = app::live::command(&web) {
        return result;
    }
    let Launch {
        routes,
        key,
        index,
        mut drive,
        startup,
        headless,
        capture,
        size: (width, height),
        frames,
        sampled_traction,
        touch: _,
        print,
    } = configure(web.iter().filter(|a| *a != "--legacy").cloned())?;
    if let Some(text) = print {
        print!("{}", text.trim_end_matches('\n'));
        println!();
        return Ok(());
    }
    let route = &routes[key];
    #[cfg(target_os = "macos")]
    if !headless
        && capture.is_none()
        && let Some(start) = game_start(&web, route, index, &drive, startup)
    {
        return app::native::open(drive.muted, start);
    }
    if startup {
        println!("운행 선택 · 노선, 방향, 출발역을 선택하고 Enter로 운전을 시작하세요.");
    } else {
        println!(
            "{} {} → {}  {:.1}m  {:.1}km/h",
            route.code,
            route.stops[index].name,
            route.stops.last().unwrap().name,
            drive.position,
            drive.speed * 3.6
        );
    }
    if headless || capture.is_some() {
        let mut renderer = render::Renderer::new(None, width, height);
        let count = frames.unwrap_or(1);
        for frame in 1..=count {
            // A still captures the configured instant; only frame runs tick.
            if frames.is_some() {
                drive.advance(route, 1. / 60.);
            }
            let save = capture.as_deref().filter(|_| frame == count);
            renderer.draw(&routes, key, &drive, (key, index), save, None);
        }
        if frames.is_some() {
            println!(
                "Metal {count} frames  {:.2}m  {:.1} km/h",
                drive.position,
                drive.speed * 3.6
            );
        }
        return Ok(());
    }
    app::launch(routes, key, index, drive, frames, sampled_traction, startup)
}

/// The game opens its window unless the options describe something only
/// the earlier scenery can show: `--legacy`, counted replays, a start inside
/// a run, or its own selector and map.
#[cfg(target_os = "macos")]
fn game_start(
    args: &[String],
    route: &Route,
    index: usize,
    drive: &Drive,
    startup: bool,
) -> Option<Option<app::native::Start>> {
    const EARLIER: [&str; 13] = [
        "--legacy",
        "--frames",
        "--speed",
        "--notch",
        "--ato",
        "--offset",
        "--seconds",
        "--menu",
        "--map",
        "--paused",
        "--yaw",
        "--pitch",
        "--hide-hud",
    ];
    if args.iter().any(|a| EARLIER.contains(&a.as_str())) {
        return None;
    }
    if !app::native::available() {
        eprintln!("장면 자료가 없어 기존 화면으로 실행합니다.");
        return None;
    }
    if startup {
        return Some(None);
    }
    // In the order of Drive::select_camera. There is no platform view.
    const KEYS: [u8; 8] = [2, 6, 5, 8, 5, 3, 9, 0];
    let timed = args.iter().any(|a| a == "--time" || a == "--night");
    Some(Some(app::native::Start {
        route: route.code.clone(),
        direction: route.dir,
        station: route.stops[index].code.clone(),
        minutes: timed.then_some(drive.departure),
        view: seoul_port::game::Key::Digit(KEYS[drive.camera_index()]),
    }))
}

#[cfg(all(test, target_os = "macos"))]
mod window_tests {
    use super::*;

    fn choose(args: &[&str]) -> Option<Option<app::native::Start>> {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let launch = configure(args.iter().filter(|a| *a != "--legacy").cloned()).unwrap();
        game_start(
            &args,
            &launch.routes[launch.key],
            launch.index,
            &launch.drive,
            launch.startup,
        )
    }

    #[test]
    fn the_game_opens_unless_options_of_the_earlier_scenery_are_given() {
        assert!(matches!(choose(&[]), Some(None)));
        let start = choose(&["--route", "K7", "--direction", "-1", "--view", "front"]);
        let start = start.flatten().unwrap();
        assert_eq!((start.route.as_str(), start.direction), ("K7", -1));
        assert_eq!((start.view, start.minutes), (seoul_port::game::Key::Digit(6), None));
        let timed = choose(&["--route", "K3", "--station", "옥수", "--time", "07:45"]);
        let timed = timed.flatten().unwrap();
        assert_eq!((timed.station.as_str(), timed.minutes), ("335", Some(465)));
        for earlier in [
            &["--legacy"][..],
            &["--legacy", "--route", "K3"],
            &["--speed", "60"],
            &["--frames", "2"],
            &["--map"],
        ] {
            assert!(choose(earlier).is_none(), "{earlier:?}");
        }
    }
}

#[cfg(test)]
mod startup_tests {
    use super::startup_args;

    #[test]
    fn only_unconfigured_launches_default_to_the_selector() {
        for prefix in [vec![], vec!["-psn_0_12345"]] {
            for options in [
                &[][..],
                &["--route", "K3"],
                &["--capture", "scene.png"],
                &["--headless", "--capture", "scene.png"],
                &["--headless", "--frames", "2"],
                &["--frames", "2"],
                &["--menu"],
                &["--help"],
            ] {
                let args = prefix.iter().chain(options).map(|s| s.to_string());
                let (startup, remaining) = startup_args(args);
                assert_eq!(startup, options.is_empty());
                assert!(remaining.eq(options.iter().copied()));
            }
        }
    }
}

#[cfg(test)]
mod capture_tests {
    use super::*;
    use crate::View;

    #[test]
    fn point_requires_three_finite_components() {
        assert_eq!(
            parse_point("--eye", "-3, 1.65,0").unwrap(),
            Vec3::new(-3., 1.65, 0.)
        );
        for text in ["1,2", "1,,3", "1,2,3,", "1,2,NaN", "inf,2,3", "1,1e12,3"] {
            assert!(parse_point("--eye", text).is_err(), "{text}");
        }
    }

    #[test]
    fn world_camera_is_fixed_and_fov_can_be_used_independently() {
        let route = &Route::catalog()[0];
        let mut drive = Drive::new(&route.stops[route.default_stop]);
        let cab = drive.camera(route);
        let zoom = CaptureCamera {
            fov: Some(45.),
            ..Default::default()
        };
        zoom.apply(&mut drive, true).unwrap();
        assert_eq!(drive.camera(route), cab);
        assert_eq!(drive.fov, 45.);

        let eye = Vec3::new(-4., 2., 8.);
        let camera = CaptureCamera {
            eye: Some(eye),
            target: Some(eye + Vec3::new(3., -4., 0.)),
            fov: Some(55.),
        };
        camera.apply(&mut drive, true).unwrap();
        drive.position += 30.;
        drive.look(1., 0.5);
        let (p, direction, up) = drive.camera(route);
        assert_eq!(p, eye);
        assert!(direction.abs_diff_eq(Vec3::new(0.6, -0.8, 0.), 1e-6));
        assert_eq!(up, Vec3::Y);
        assert_eq!(drive.view, View::Drone);
        assert_eq!(drive.fov, 55.);
    }

    #[test]
    fn reject_live_overrides_and_invalid_capture_geometry() {
        let route = &Route::catalog()[0];
        let mut drive = Drive::new(&route.stops[route.default_stop]);
        let pose = |eye, target| CaptureCamera {
            eye,
            target,
            fov: None,
        };
        let zoom = |fov| CaptureCamera {
            fov: Some(fov),
            ..Default::default()
        };
        let eye = Some(Vec3::ZERO);
        let target = Some(Vec3::X);
        assert!(pose(eye, target).apply(&mut drive, false).is_err());
        assert!(zoom(60.).apply(&mut drive, false).is_err());
        for camera in [
            pose(eye, None),
            pose(None, target),
            pose(eye, eye),
            pose(eye, Some(Vec3::Y)),
        ] {
            assert!(camera.apply(&mut drive, true).is_err());
        }
        for fov in [-1., 0., 180., 181., f32::NAN, f32::INFINITY] {
            assert!(zoom(fov).apply(&mut drive, true).is_err());
        }
    }
}
