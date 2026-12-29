//! `--capture file.png`: one picture of the game as a window would show it,
//! from options instead of a replay script.
use super::native::Still;
use seoul_port::seoul::network::boardable;
use serde_json::{Map, Value, json};
use std::path::PathBuf;

pub const HELP: &str = "\
--capture file.png: 창을 열지 않고 화면 한 장 저장. 아래는 함께 쓰는 옵션
--route K3, --direction 1|-1, --station 이름|번호, --offset m: 열차 위치
--view cab|front|passenger|window|exterior|drone|free|glide (saloon, chase, flight도 같은 시점)
--yaw 도, --pitch 도, --fov 도: 시선과 수직 시야각
--eye X,Y,Z --look-at X,Y,Z: 월드 좌표(m, +Y 위쪽)에 둔 눈과 바라보는 곳
--spot 전방,우측,높이 / --orbit 거리,높이: 자유 시점 / 드론의 위치
--speed km/h, --notch -9..5, --doors, --elapsed 초, --headlight on|off, --foglight on|off
--time HH:MM, --night, --date YYYY-MM-DD, --weather clear|cloudy|rain|snow|fog, --fall 0..100(눈·비의 양), --quality high|medium|low
--size 1440x810, --hide-hud, --menu(시작 화면), --map(운행도), --frames N(1/60초씩 달린 뒤 저장)";

const VIEWS: [(&str, &str); 11] = [
    ("cab", "cab"),
    ("front", "front"),
    ("passenger", "passenger"),
    ("saloon", "passenger"),
    ("window", "window"),
    ("exterior", "exterior"),
    ("chase", "exterior"),
    ("drone", "drone"),
    ("free", "free"),
    ("glide", "glide"),
    ("flight", "glide"),
];
const WEATHERS: [&str; 5] = ["clear", "cloudy", "rain", "snow", "fog"];

fn numbers<const N: usize>(name: &str, text: &str) -> Result<[f64; N], String> {
    let parts: Option<Vec<f64>> =
        text.split(',').map(|v| v.trim().parse().ok().filter(|v: &f64| v.is_finite() && v.abs() <= 1e9)).collect();
    parts.and_then(|v| v.try_into().ok()).ok_or_else(|| format!("{name} 쉼표로 구분한 숫자 {N}개가 필요합니다."))
}
fn number(name: &str, text: &str, low: f64, high: f64) -> Result<f64, String> {
    let [v] = numbers(name, text)?;
    if (low..=high).contains(&v) { Ok(v) } else { Err(format!("{name} {low}~{high} 범위로 입력하세요.")) }
}
/// The name of a view in the poses. Some have a second name.
pub(crate) fn view(name: &str) -> Result<&'static str, String> {
    let found = VIEWS.iter().find(|v| v.0 == name).map(|v| v.1);
    found.ok_or_else(|| format!("--view {}", VIEWS.map(|v| v.0).join("|")))
}
fn switch(name: &str, text: &str) -> Result<bool, String> {
    match text {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{name} on 또는 off")),
    }
}

/// The options of a still. The scene needs the GPU, reading them does not.
pub(super) fn read(args: &[String]) -> Result<Still, String> {
    let mut pose = Map::new();
    let mut still = Still { size: (1440, 810), ..Still::default() };
    let (mut eye, mut target) = (None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let name = arg.as_str();
        match name {
            // A still stands still anyway.
            "--mute" | "--headless" | "--paused" => continue,
            // `Renderer::device` looks for it by itself.
            crate::render::rays::SOFT => continue,
            "--doors" => {
                pose.insert("doors".into(), true.into());
                continue;
            }
            "--night" => {
                pose.insert("time".into(), "22:00".into());
                continue;
            }
            "--hide-hud" => {
                still.bare = true;
                continue;
            }
            "--menu" => {
                still.menu = true;
                continue;
            }
            "--map" => {
                still.map = true;
                continue;
            }
            _ => (),
        }
        let value = rest.next().filter(|v| !v.is_empty() && !v.starts_with("--"));
        let text = value.ok_or_else(|| format!("{name} 값이 필요합니다."))?.as_str();
        let mut put = |key: &str, value: Value| _ = pose.insert(key.into(), value);
        match name {
            "--capture" => still.file = PathBuf::from(text),
            "--route" => put("route", text.into()),
            "--station" => put("station", text.into()),
            "--direction" => match text {
                "1" => put("dir", json!(1.)),
                "-1" => put("dir", json!(-1.)),
                _ => return Err("--direction 1 또는 -1".into()),
            },
            "--view" => {
                put("view", view(text)?.into());
            }
            "--offset" => put("offset", number(name, text, -1e6, 1e6)?.into()),
            "--yaw" | "--pitch" => put(&name[2..], number(name, text, -360., 360.)?.into()),
            "--speed" => put("speed", number(name, text, 0., 198.)?.into()),
            "--notch" => match text.parse::<i32>() {
                Ok(v @ -9..=5) => put("notch", v.into()),
                _ => return Err("--notch -9~5 범위의 정수".into()),
            },
            "--elapsed" => put("elapsed", number(name, text, 0., 10800.)?.into()),
            "--fov" => {
                let fov = number(name, text, 0., 180.)?;
                if fov == 0. || fov == 180. {
                    return Err("--fov 수직 시야각은 0도 초과 180도 미만이어야 합니다.".into());
                }
                put("fov", fov.into());
            }
            "--eye" => eye = Some(numbers::<3>(name, text)?),
            "--look-at" => target = Some(numbers::<3>(name, text)?),
            "--spot" => put("spot", json!(numbers::<3>(name, text)?)),
            "--orbit" => {
                let [radius, height] = numbers(name, text)?;
                put("orbit", json!({ "radius": radius, "height": height }));
            }
            "--headlight" | "--foglight" => put(&name[2..], switch(name, text)?.into()),
            "--time" => {
                crate::parse_time(text).ok_or("출발 시각은 HH:MM 형식으로 입력하세요.")?;
                put("time", text.into());
            }
            "--date" => still.wall = Some(crate::host::pose::noon(text).ok_or("--date YYYY-MM-DD")?),
            "--weather" if WEATHERS.contains(&text) => put("weather", text.into()),
            "--fall" => put("fall", number(name, text, 0., 100.)?.into()),
            "--quality" if ["high", "medium", "low"].contains(&text) => put("quality", text.into()),
            "--weather" => return Err(format!("--weather {}", WEATHERS.join("|"))),
            "--size" => {
                let size = text.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                let fits = |(w, h): &(u32, u32)| (64..=8192).contains(w) && (64..=8192).contains(h);
                still.size = size.filter(fits).ok_or("--size 1440x810 형식, 한 변 64~8192")?;
            }
            "--frames" => {
                still.frames = text.parse().ok().filter(|n| *n > 0).ok_or("--frames 값은 양의 정수여야 합니다.")?;
            }
            _ => return Err(format!("--capture와 함께 쓸 수 없는 옵션 {name}")),
        }
    }
    if still.file.as_os_str().is_empty() {
        return Err("--capture file.png이 필요합니다.".into());
    }
    match (eye, target) {
        (Some([x, y, z]), Some([a, b, c])) => {
            if (x - a).hypot(z - c) < 1e-6 {
                return Err("--eye와 --look-at은 같은 수직선 위에 둘 수 없습니다.".into());
            }
            // A fixed eye belongs to no seat, unless a view was asked for.
            if !pose.contains_key("view") {
                pose.insert("view".into(), "free".into());
            }
            pose.insert("world".into(), json!([x, y, z, a, b, c]));
        }
        (None, None) => (),
        _ => return Err("--eye와 --look-at을 함께 지정하세요.".into()),
    }
    if pose.get("view").is_some_and(|v| v == "drone") && pose.contains_key("world") {
        return Err("드론은 --eye 대신 --orbit으로 놓으세요.".into());
    }
    pose.entry("route").or_insert("K3".into());
    still.pose = pose;
    Ok(still)
}

/// The station to stand at: the one that was named, or the usual first one.
pub(super) fn station(still: &mut Still, network: &[std::sync::Arc<seoul_port::lines::Line>]) -> Result<(), String> {
    let code = still.pose["route"].as_str().unwrap_or_default();
    let line = network.iter().find(|l| l.code == code).ok_or_else(|| format!("계통 {code} 없음. --list로 확인하세요."))?;
    match still.pose.get("station").and_then(Value::as_str) {
        Some(name) => {
            let found = line.stops.iter().any(|s| (s.name == name || s.code == name) && boardable(code, &s.name));
            found.then_some(()).ok_or_else(|| format!("{code} 정차역 {name} 없음"))
        }
        None => {
            let usual = line.stops[line.home].code.clone();
            still.pose.insert("station".into(), usual.into());
            Ok(())
        }
    }
}

/// `--capture` without a scene file.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    let has = |name: &str| args.iter().any(|a| a == name);
    ((has("--capture") || has("--headless")) && !has("--scene")).then(|| super::native::still(read(args)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Still, String> {
        read(&text.split_whitespace().map(str::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn options_become_the_pose_of_the_comparison_tool() {
        let still = parse("--headless --capture a.png --route K1 --station 용산 --direction -1 --offset 1400 --view chase --yaw 5 --night --size 800x600 --hide-hud").unwrap();
        assert_eq!((still.size, still.bare, still.file.to_str()), ((800, 600), true, Some("a.png")));
        let wanted = json!({ "route": "K1", "station": "용산", "dir": -1., "offset": 1400., "view": "exterior", "yaw": 5., "time": "22:00" });
        assert_eq!(Value::from(still.pose.clone()), wanted);
        serde_json::from_value::<crate::host::pose::Pose>(still.pose.into()).unwrap();
        let eye = parse("--capture a.png --eye -4,2,8 --look-at -1,-2,8 --fov 55").unwrap();
        assert_eq!(eye.pose["world"], json!([-4., 2., 8., -1., -2., 8.]));
        assert_eq!(eye.pose["view"], "free");
        assert_eq!(parse("--capture a.png --date 2026-03-20").unwrap().wall, Some(1_773_975_600_000.));
    }

    #[test]
    fn what_cannot_be_drawn_is_refused() {
        for text in [
            "--capture",
            "--capture --headless",
            "--capture a.png --eye 1,2,3",
            "--capture a.png --look-at 1,2,3",
            "--capture a.png --eye 1,2 --look-at 1,2,3",
            "--capture a.png --eye 1,2,3 --look-at 1,5,3",
            "--capture a.png --eye inf,2,3 --look-at 1,5,3",
            "--capture a.png --view drone --eye 1,2,3 --look-at 4,5,6",
            "--capture a.png --view platform",
            "--capture a.png --fov 0",
            "--capture a.png --fov 180",
            "--capture a.png --notch 6",
            "--capture a.png --frames 0",
            "--capture a.png --size 10x10",
            "--capture a.png --weather hail",
            "--capture a.png --time 25:00",
            "--capture a.png --date spring",
            "--capture a.png --ato",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
