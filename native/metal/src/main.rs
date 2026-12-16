mod announcement;
mod ato;
mod audio;
mod coach;
mod hud;
mod mesh;
mod render;
mod route;
mod scenery;
mod sim;
pub use hud::font;
pub use mesh::Mesh;
pub use route::{Frame, Route, Stop};
pub use sim::{Drive, View};
pub fn data_path(name: &str) -> std::path::PathBuf {
    if let Some(root) = std::env::var_os("SEOUL_DATA") {
        return PathBuf::from(root).join(name);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundle = dir.join("../Resources/data");
            // A broken app bundle must not silently load a nearby checkout.
            if dir.ends_with("Contents/MacOS") || bundle.is_dir() {
                return bundle.join(name);
            }
        }
        for base in exe.ancestors() {
            let data = base.join("public/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    if let Ok(dir) = std::env::current_dir() {
        for base in dir.ancestors() {
            let data = base.join("public/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    PathBuf::from("public/data").join(name)
}

mod app;
use std::path::PathBuf;
use std::sync::Arc;

fn parse_time(text: &str) -> Option<u16> {
    let (hh, mm) = text.split_once(':')?;
    if hh.len() != 2 || mm.len() != 2 || !hh.bytes().chain(mm.bytes()).all(|x| x.is_ascii_digit()) {
        return None;
    }
    let h = hh.parse::<u16>().ok()?;
    let m = mm.parse::<u16>().ok()?;
    (h < 24 && m < 60).then_some(h * 60 + m)
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let routes = Arc::new(Route::catalog());
    let mut code = "K3".to_string();
    let mut dir = 1;
    let mut station = None;
    let mut capture = None;
    let mut frames = None;
    let mut menu = false;
    let mut hidden = false;
    let mut departure = 720;
    let mut mute = false;
    let mut ato = false;
    let mut view = View::Cab;
    let mut notch = 0;
    let mut speed = 0.;
    let mut seconds = 0.;
    let mut offset = 0.;
    let mut yaw = 0.;
    let mut pitch = 0.;
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} 값이 필요합니다."));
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
            "--capture" => capture = Some(PathBuf::from(value()?)),
            "--frames" => frames = Some(value()?.parse::<u64>().map_err(|_| "--frames 형식 오류")?),
            "--offset" => offset = number()?,
            "--seconds" => seconds = number()?.clamp(0., 10800.),
            "--notch" => notch = number()? as i32,
            "--speed" => speed = number()?.clamp(0., 198.) / 3.6,
            "--yaw" => yaw = number()?.to_radians() as f32,
            "--pitch" => pitch = number()?.to_radians() as f32,
            "--view" => {
                view = match value()?.as_str() {
                    "cab" => View::Cab,
                    "front" => View::Front,
                    "chase" => View::Chase,
                    "drone" => View::Drone,
                    _ => return Err("--view cab|front|chase|drone".into()),
                }
            }
            "--menu" => menu = true,
            "--night" => departure = 1320,
            "--time" => {
                let time = value()?;
                departure = parse_time(&time).ok_or("출발 시각은 HH:MM 형식으로 입력하세요.")?;
            }
            "--ato" => ato = true,
            "--mute" => mute = true,
            "--hide-hud" => hidden = true,
            "--list" => {
                for r in routes.iter().step_by(2) {
                    println!(
                        "{}  {}  {} · {} → {}",
                        r.code,
                        r.name,
                        r.title,
                        r.stops[0].name,
                        r.stops.last().unwrap().name
                    );
                }
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "seoul-metal [--list] [--route K3] [--direction 1|-1] [--station 옥수] [--offset m] [--speed km/h] [--notch -9..5] [--seconds n] [--view cab|front|chase|drone] [--yaw deg] [--pitch deg] [--menu] [--ato] [--time HH:MM] [--night] [--mute] [--hide-hud] [--capture file.png] [--frames n]"
                );
                return Ok(());
            }
            _ => return Err(format!("알 수 없는 옵션 {arg}")),
        }
    }
    let key = routes
        .iter()
        .position(|r| r.code == code && r.dir == dir)
        .ok_or_else(|| format!("계통 {code} 없음. --list로 확인하세요."))?;
    let route = &routes[key];
    let index = match station {
        Some(name) => route
            .stops
            .iter()
            .position(|s| s.serve && (s.name == name || s.code == name))
            .ok_or_else(|| format!("{} 정차역 {name} 없음", code))?,
        None => route.default_stop,
    };
    let mut drive = Drive::new(&route.stops[index]);
    drive.position = (drive.position + offset).clamp(0., route.length as f64);
    drive.view(view);
    drive.look(yaw, pitch);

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
    drive.advance(route, seconds);
    drive.menu = menu;
    println!(
        "{} {} → {}  {:.1}m  {:.1}km/h",
        route.code,
        route.stops[index].name,
        route.stops.last().unwrap().name,
        drive.position,
        drive.speed * 3.6
    );
    if let Some(path) = capture {
        render::Renderer::new(None, 1440, 810).draw(
            &routes,
            key,
            &drive,
            (key, index),
            Some(&path),
            None,
        );
        return Ok(());
    }
    app::launch(routes, key, index, drive, frames)
}

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
