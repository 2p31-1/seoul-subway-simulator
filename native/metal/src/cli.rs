//! The macOS command line: the window of the game, pictures and replays.
use crate::{
    app::{
        native::{self, Start},
        still,
    },
    data_path, parse_time,
};
use seoul_port::{
    game::Key,
    lines::Network,
    seoul::{
        city::set_source_dir,
        network::boardable,
    },
    session::Railway,
};

const HELP: &str = "\
seoul-metal: 시작 화면으로 창 열기
--route K3 [--direction 1|-1] [--station 이름|번호]: 시작 화면을 건너뛰고 바로 출발
--time HH:MM, --night, --view 시점, --mute: 바로 출발할 때의 시각과 시점, 소리 끄기
--list: 계통 목록
--native --play 파일: 창 없이 조작을 재생 (scripts/play/native, docs/metal-parity/port-game.md)
--scene 장면: 장면 하나를 창 없이 그림 (docs/metal-parity/harness.md)";

/// How the window opens.
#[derive(Debug, Default, PartialEq)]
struct Open {
    muted: bool,
    route: Option<String>,
    station: Option<String>,
    direction: Option<i32>,
    minutes: Option<u16>,
    view: Option<u8>,
}
impl Open {
    fn read(args: &[String]) -> Result<Self, String> {
        let mut open = Self::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--mute" => open.muted = true,
                "--night" => open.minutes = Some(22 * 60),
                // Finder can prepend a process serial number.
                a if a.starts_with("-psn_") => (),
                "--route" | "--station" | "--direction" | "--time" | "--view" => {
                    let value = rest.next().filter(|v| !v.is_empty() && !v.starts_with("--"));
                    let value = value.ok_or_else(|| format!("{arg} 값이 필요합니다."))?;
                    match arg.as_str() {
                        "--route" => open.route = Some(value.clone()),
                        "--station" => open.station = Some(value.clone()),
                        "--time" => {
                            let minutes = parse_time(value).ok_or("출발 시각은 HH:MM 형식으로 입력하세요.")?;
                            open.minutes = Some(minutes);
                        }
                        "--view" => open.view = Some(digit(value)?),
                        _ => match value.as_str() {
                            "1" => open.direction = Some(1),
                            "-1" => open.direction = Some(-1),
                            _ => return Err("--direction 1 또는 -1".into()),
                        },
                    }
                }
                _ => return Err(format!("알 수 없는 옵션 {arg} (--help로 확인하세요)")),
            }
        }
        Ok(open)
    }
    /// The trip which begins at once. None shows the start screen.
    fn start(&self, network: &Network) -> Result<Option<Start>, String> {
        let asked = self.route.is_some()
            || self.station.is_some()
            || self.direction.is_some()
            || self.minutes.is_some()
            || self.view.is_some();
        if !asked {
            return Ok(None);
        }
        let code = self.route.as_deref().unwrap_or("K3");
        let line = network.iter().find(|l| l.code == code);
        let line = line.ok_or_else(|| format!("계통 {code} 없음. --list로 확인하세요."))?;
        let stop = match &self.station {
            None => &line.stops[line.home],
            Some(name) => {
                let found = line.stops.iter().find(|s| (s.name == *name || s.code == *name) && boardable(code, &s.name));
                found.ok_or_else(|| format!("{code} 정차역 {name} 없음"))?
            }
        };
        Ok(Some(Start {
            route: code.into(),
            direction: self.direction.unwrap_or(1),
            station: stop.code.clone(),
            minutes: self.minutes,
            view: Key::Digit(self.view.unwrap_or(2)),
        }))
    }
}

/// The key of a view while driving.
fn digit(view: &str) -> Result<u8, String> {
    Ok(match still::view(view)? {
        "cab" => 2,
        "passenger" => 3,
        "window" => 4,
        "exterior" => 5,
        "front" => 6,
        "drone" => 8,
        "free" => 9,
        _ => 0,
    })
}

fn railway() -> Result<Railway, String> {
    if !native::available() {
        return Err("장면 자료가 빠져 있습니다(materials, art/seoul, data).".into());
    }
    let data = data_path("");
    let public = data.parent().and_then(|p| p.to_str()).ok_or("자료 폴더를 찾지 못했습니다.")?;
    set_source_dir(public);
    Railway::open()
}

pub fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}\n{}", still::HELP);
        return Ok(());
    }
    if args.iter().any(|a| a == "--list") {
        for line in railway()?.network.iter() {
            let [first, .., last] = &line.stops[..] else { continue };
            println!("{}  {}  {} → {}", line.code, line.name, first.name, last.name);
        }
        return Ok(());
    }
    if let Some(result) = crate::render::web::command(&args) {
        return result;
    }
    if let Some(result) = crate::audio::record::command(&args) {
        return result;
    }
    if let Some(result) = still::command(&args) {
        return result;
    }
    if let Some(result) = native::command(&args) {
        return result;
    }
    #[cfg(feature = "web-oracle")]
    if let Some(result) = crate::app::live::command(&args) {
        return result;
    }
    let open = Open::read(&args)?;
    let start = open.start(&railway()?.network)?;
    native::open(open.muted, start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Open, String> {
        Open::read(&text.split_whitespace().map(str::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn options_begin_a_trip_and_none_show_the_start_screen() {
        let network = railway().unwrap().network;
        assert!(read("").unwrap().start(&network).unwrap().is_none());
        let muted = read("-psn_0_12345 --mute").unwrap();
        assert!(muted.muted && muted.start(&network).unwrap().is_none());
        let start = read("--route K7 --direction -1 --view front").unwrap().start(&network).unwrap().unwrap();
        assert_eq!((start.route.as_str(), start.direction, start.view, start.minutes), ("K7", -1, Key::Digit(6), None));
        let timed = read("--station 옥수 --time 07:45").unwrap().start(&network).unwrap().unwrap();
        assert_eq!((timed.route.as_str(), timed.station.as_str(), timed.minutes), ("K3", "335", Some(465)));
        for wrong in ["--route K99", "--route K3 --station 강남", "--route K9X --station 신방화"] {
            assert!(read(wrong).unwrap().start(&network).is_err(), "{wrong}");
        }
    }
    #[test]
    fn unknown_and_incomplete_options_are_refused() {
        for wrong in ["--route", "--route --mute", "--direction 2", "--time 24:00", "--view platform", "--speed 60", "--legacy", "--headless"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}
