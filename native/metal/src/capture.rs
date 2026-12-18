//! Command line options which place a capture exactly like the WebGL build.
use crate::{
    Drive, Route,
    lens::{self, Lens, Viewpoint},
    sim::NEAR,
};
use glam::Vec3;
use serde_json::{Value, json};
use std::path::PathBuf;

pub const HELP: &str = "\
웹판과 같은 화면을 저장하는 옵션 (--capture 전용)
--view window|passenger|exterior|glide: 창가 / saloon·chase·flight의 웹판 이름
--camera native|web: Metal 고유 시점(기본) 또는 웹판의 카메라 수식
--lens x,y,z,fx,fy,fz,ux,uy,uz: 눈 위치, 시선, 위쪽 방향을 월드 좌표로 지정
--near m / --spot 전방,우측,높이 / --orbit 거리,높이: 근평면 / 웹 자유 시점 / 웹 드론
--size 1440x810, --doors, --screen help|pause, --elapsed 초
--weather clear|cloudy|rain|snow|fog, --headlight on|off, --foglight on|off
--state file.json: 사용한 카메라와 웹판 수식, 지원하지 않는 항목";

// Name, camera index of Drive::select_camera and the matching web camera.
// The platform camera has no counterpart in the web build.
const VIEWS: [(&str, usize, Option<Viewpoint>); 12] = [
    ("cab", 0, Some(Viewpoint::Cab)),
    ("front", 1, Some(Viewpoint::Front)),
    ("chase", 2, Some(Viewpoint::Exterior)),
    ("exterior", 2, Some(Viewpoint::Exterior)),
    ("drone", 3, Some(Viewpoint::Drone)),
    ("platform", 4, None),
    ("saloon", 5, Some(Viewpoint::Passenger)),
    ("passenger", 5, Some(Viewpoint::Passenger)),
    ("window", 5, Some(Viewpoint::Window)),
    ("free", 6, Some(Viewpoint::Free)),
    ("flight", 7, Some(Viewpoint::Glide)),
    ("glide", 7, Some(Viewpoint::Glide)),
];

pub struct Options {
    view: Option<Viewpoint>,
    pub size: (u32, u32),
    /// An option other than --view was given.
    pub used: bool,
    web: bool,
    lens: Option<[f32; 9]>,
    near: Option<f32>,
    spot: Option<[f32; 3]>,
    orbit: Option<[f32; 2]>,
    doors: bool,
    screen: Option<String>,
    elapsed: Option<f32>,
    weather: String,
    headlight: bool,
    foglight: bool,
    state: Option<PathBuf>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            view: Some(Viewpoint::Cab),
            size: (1440, 810),
            used: false,
            web: false,
            lens: None,
            near: None,
            spot: None,
            orbit: None,
            doors: false,
            screen: None,
            elapsed: None,
            weather: "clear".into(),
            headlight: true,
            foglight: false,
            state: None,
        }
    }
}

fn floats<const N: usize>(name: &str, text: &str) -> Result<[f32; N], String> {
    let values: Option<Vec<f32>> = text
        .split(',')
        .map(|v| v.trim().parse().ok().filter(|v: &f32| v.is_finite()))
        .collect();
    values
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| format!("{name} 쉼표로 구분한 숫자 {N}개가 필요합니다."))
}
fn number(name: &str, text: &str, lo: f32, hi: f32) -> Result<f32, String> {
    let [v] = floats(name, text)?;
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(format!("{name} {lo}~{hi} 범위로 입력하세요."))
    }
}
fn switch(name: &str, text: &str) -> Result<bool, String> {
    match text {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{name} on 또는 off")),
    }
}

impl Options {
    /// Select a view by name and return its index for Drive::select_camera.
    pub fn view(&mut self, name: &str) -> Result<usize, String> {
        let (_, index, web) = VIEWS.iter().find(|v| v.0 == name).ok_or_else(|| {
            let names: Vec<_> = VIEWS.iter().map(|v| v.0).collect();
            format!("--view {}", names.join("|"))
        })?;
        self.view = *web;
        Ok(*index)
    }

    /// Consume an option and its value. False leaves it to the main parser.
    pub fn accept(
        &mut self,
        arg: &str,
        args: &mut impl Iterator<Item = String>,
    ) -> Result<bool, String> {
        const NAMES: [&str; 12] = [
            "--camera",
            "--lens",
            "--near",
            "--spot",
            "--orbit",
            "--size",
            "--screen",
            "--elapsed",
            "--weather",
            "--headlight",
            "--foglight",
            "--state",
        ];
        if arg == "--doors" {
            self.doors = true;
            self.used = true;
            return Ok(true);
        }
        if !NAMES.contains(&arg) {
            return Ok(false);
        }
        self.used = true;
        let value = args
            .next()
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .ok_or_else(|| format!("{arg} 값이 필요합니다."))?;
        let text = value.as_str();
        match arg {
            "--camera" => {
                self.web = match text {
                    "web" => true,
                    "native" => false,
                    _ => return Err("--camera native|web".into()),
                }
            }
            "--lens" => {
                let v: [f32; 9] = floats(arg, text)?;
                let forward = Vec3::new(v[3], v[4], v[5]);
                let up = Vec3::new(v[6], v[7], v[8]);
                let right = forward.normalize_or_zero().cross(up.normalize_or_zero());
                if right.length() < 0.5 {
                    return Err("--lens 시선과 위쪽 방향은 서로 수직에 가까워야 합니다.".into());
                }
                self.lens = Some(v)
            }
            "--near" => self.near = Some(number(arg, text, 0.001, 100.)?),
            "--spot" => self.spot = Some(floats(arg, text)?),
            "--orbit" => self.orbit = Some(floats(arg, text)?),
            "--elapsed" => self.elapsed = Some(number(arg, text, 0., 10800.)?),
            "--size" => {
                self.size = text
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .filter(|(w, h)| (64..=8192).contains(w) && (64..=8192).contains(h))
                    .ok_or("--size 1440x810 형식, 한 변 64~8192")?
            }
            "--screen" => match text {
                "help" | "pause" => self.screen = Some(value),
                _ => return Err("--screen help|pause".into()),
            },
            "--weather" => match text {
                "clear" | "cloudy" | "rain" | "snow" | "fog" => self.weather = value,
                _ => return Err("--weather clear|cloudy|rain|snow|fog".into()),
            },
            "--headlight" => self.headlight = switch(arg, text)?,
            "--foglight" => self.foglight = switch(arg, text)?,
            _ => self.state = Some(value.into()),
        }
        Ok(true)
    }

    /// Pose features which the native renderer ignores. Remove an entry once
    /// the renderer implements it. The comparison tool prints this list.
    fn unsupported(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if self.weather != "clear" {
            missing.push(format!("weather:{}", self.weather));
        }
        // The saloon is drawn, but there is no such camera in the window.
        if self.view == Some(Viewpoint::Window) {
            missing.push("view:window".into());
        }
        missing
    }

    /// Place the drive for a still. Run after every simulated step. The
    /// angles are the requested ones: a detached drive stores its azimuth.
    pub fn apply(
        &self,
        d: &mut Drive,
        r: &Route,
        (yaw, pitch): (f32, f32),
        fov: Option<f32>,
    ) -> Result<(), String> {
        if !self.used {
            return Ok(());
        }
        d.doors |= self.doors;
        d.lights = self.headlight;
        d.fog_lights = self.foglight;
        if let Some(seconds) = self.elapsed {
            d.elapsed = f64::from(seconds);
        }
        match self.screen.as_deref() {
            Some("help") => d.help = true,
            Some(_) => {
                d.paused = true;
                d.pause_menu = Some(0);
            }
            None => (),
        }
        if self.web && self.view.is_none() {
            return Err(
                "승강장 시점은 웹판에 없습니다. --camera web과 함께 쓸 수 없습니다.".into(),
            );
        }
        let model = self
            .view
            .filter(|_| self.web || self.state.is_some())
            .map(|view| {
                let pose = lens::Pose {
                    view,
                    position: d.position as f32,
                    speed: d.speed as f32,
                    yaw,
                    pitch,
                    fov,
                    spot: self.spot,
                    orbit: self.orbit,
                    aspect: self.size.0 as f32 / self.size.1 as f32,
                };
                lens::web(r, &pose)
            });
        let given = self.lens.map(|v| Lens {
            eye: Vec3::new(v[0], v[1], v[2]),
            forward: Vec3::new(v[3], v[4], v[5]).normalize(),
            up: Vec3::new(v[6], v[7], v[8]).normalize(),
            fov: fov.unwrap_or(d.fov),
            near: NEAR,
            detached: matches!(self.view, Some(Viewpoint::Free | Viewpoint::Glide)),
        });
        if let Some(mut lens) = given.or(model.filter(|_| self.web)) {
            lens.near = self.near.unwrap_or(lens.near);
            d.set_lens(lens);
        }
        if let Some(path) = &self.state {
            let (eye, forward, up) = d.camera(r);
            let state = json!({
                "position": d.position, "speed": d.speed * 3.6, "clock": d.clock,
                "camera": report(eye, forward, up, d.fov, d.near()),
                "model": model.map(|m| report(m.eye, m.forward, m.up, m.fov, m.near)),
                "unsupported": self.unsupported(),
            });
            std::fs::write(path, state.to_string())
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(())
    }
}

fn report(eye: Vec3, forward: Vec3, up: Vec3, fov: f32, near: f32) -> Value {
    json!({"eye": eye.to_array(), "forward": forward.to_array(), "up": up.to_array(),
        "fov": fov, "near": near})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::View;

    fn parse(args: &[&str]) -> Result<Options, String> {
        let mut list = args.iter().map(|s| s.to_string());
        let mut o = Options::default();
        while let Some(arg) = list.next() {
            assert!(o.accept(&arg, &mut list)?, "{arg}");
        }
        Ok(o)
    }

    #[test]
    fn options_reject_bad_values() {
        let o = parse(&["--size", "800x450", "--doors", "--spot", "1,-2,3"]).unwrap();
        assert_eq!(o.size, (800, 450));
        assert_eq!(o.spot, Some([1., -2., 3.]));
        assert!(o.doors && o.used);
        for bad in [
            ["--size", "0x9"],
            ["--lens", "1,2"],
            ["--lens", "0,0,0,0,0,1,0,0,1"],
            ["--spot", "1,x,2,3"],
            ["--weather", "hail"],
            ["--near", "0"],
            ["--headlight", "--doors"],
        ] {
            assert!(parse(&bad).is_err(), "{bad:?}");
        }
        let mut none = std::iter::empty();
        let mut o = Options::default();
        assert_eq!(o.accept("--route", &mut none), Ok(false));
        assert!(!o.used);
        let mut snow = parse(&["--weather", "snow"]).unwrap();
        assert_eq!(snow.view("window"), Ok(5));
        assert_eq!(snow.unsupported(), ["weather:snow", "view:window"]);
        assert!(snow.view("roof").is_err());
    }

    #[test]
    fn a_lens_replaces_the_selected_camera_until_the_view_changes() {
        let route = &Route::catalog()[0];
        let start = || {
            let mut d = Drive::new(&route.stops[route.default_stop]);
            d.select_camera(route, 6);
            d
        };
        let args = ["--lens", "5,6,7,0,0,-2,0,3,0", "--near", "2"];
        let mut o = parse(&args).unwrap();
        for (name, detached) in [("cab", false), ("free", true)] {
            let index = o.view(name).unwrap();
            let mut d = start();
            d.select_camera(route, index);
            o.apply(&mut d, route, (0., 0.), Some(61.)).unwrap();
            let eye = Vec3::new(5., 6., 7.);
            assert_eq!(d.camera(route), (eye, Vec3::NEG_Z, Vec3::Y));
            assert_eq!((d.fov, d.near()), (61., 2.));
            assert_eq!(d.detached_eye(), detached.then_some(eye));
            assert_eq!(d.capture_distance(route).is_some(), detached);
            d.view(View::Front);
            assert_eq!(d.near(), NEAR);
            assert_ne!(d.camera(route).0, eye);
        }
        o.view("platform").unwrap();
        o.web = true;
        assert!(o.apply(&mut start(), route, (0., 0.), None).is_err());
    }
}
