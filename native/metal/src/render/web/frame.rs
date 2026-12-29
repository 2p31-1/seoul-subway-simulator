//! 웹 장면 묶음 없이, 이식한 장면의 한 프레임을 그린다. 모델은 `SceneSink`로 이미 들어와 있고
//! 여기서는 시점과 조명을 패스로 바꾼다. 순서는 웹의 `RailWorld.render`와 같다.
use super::{
    environment::face,
    grade::Grade,
    native::NATIVE,
    planar::{self, Planar},
    scene::{Renderer, Stats},
    scn::{self, Background, Camera, Light, Pass, PassTarget, Shadow, ShadowCamera},
    texture::Pixels,
};
use glam::{DMat4, DVec3};
use seoul_port::{
    geom::{Color, Geometry, Matrix4, PlaneGeometry, SphereGeometry, Vector3, v3},
    material::{Blending, Mat, Material, Program, Side, WEB_LOOK, mat},
    model::{Draw, Instance, Model, ModelId, SceneSink},
    scene::{
        rivers::{MIRROR_SIZE, Mirror},
        weather::{SEEDS, WeatherEffects, field_seeds},
        windscreen::Drops,
        world::{
            lighting::{Backdrop, Lighting, Point, Reflection, Spot},
            view::Eye,
        },
    },
    train::player::{FeedShots, SALOON_FEED},
};
use std::sync::Arc;

/// 한 프레임을 그리는 데 필요한 모든 것. `RailWorld::render` 뒤의 값을 그대로 빌려 준다.
pub struct Frame<'a> {
    pub eye: &'a Eye,
    pub lighting: &'a Lighting,
    pub weather: &'a WeatherEffects,
    /// 앞유리가 젖었을 때만 있다.
    pub glass: Option<Arc<Drops>>,
    /// 구름과 비가 흐르는 시계. 운행을 시작한 뒤의 초다.
    pub seconds: f64,
    /// 강 반사를 다시 그릴 때만 있다. 없으면 지난 그림을 쓴다.
    pub mirror: Option<&'a Mirror>,
    /// 객실 화면을 다시 그릴 때만 있다.
    pub feed: Option<&'a FeedShots>,
    /// 역 반사를 찍는 곳(`lighting::probe_position`).
    pub probe: Vector3,
    /// `RailWorld::settings`. 값이 달라지면 같은 역의 반사도 다시 찍는다.
    pub settings: u32,
    /// 역 반사를 찍는 동안 숨길 모델.
    pub hidden_from_probe: &'a [ModelId],
    /// 본 화면을 그리는 화소 수.
    pub size: [u32; 2],
    /// 낮은 화질.
    pub low: bool,
    /// 느릴 때 줄이는 효과.
    pub grade: Grade,
}

// 이 번호들은 장면이 바뀌어도 같다. 모델의 자료는 이보다 뒤의 번호를 받는다.
pub(super) const HALL: u32 = NATIVE;
pub(super) const DAY: u32 = NATIVE + 1;
const DARK: u32 = NATIVE + 2;
/// 배경이 되는 하늘. 보이는 쪽만 큐브로 둔다.
pub(super) const SKIES: [u32; 3] = [DAY, DUSK, DARK];
const CUBE: u32 = NATIVE + 3;
const STATION: u32 = NATIVE + 4;
const BLEND: u32 = NATIVE + 5;
const MIRROR: u32 = NATIVE + 6;
const FEED: u32 = NATIVE + 7;
pub(super) const DUSK: u32 = NATIVE + 8;
/// 낮과 저녁, 저녁과 밤 사이의 환경맵.
const TURNING: u32 = NATIVE + 10;
/// 고른 바닥에 비친 장면.
pub(super) const FLOOR: u32 = NATIVE + 9;
/// 예약한 번호의 수.
pub(super) const RESERVED: u32 = 16;

/// 조명의 번호. 그림자 지도를 이 번호로 찾는다.
const LIGHTS: u32 = NATIVE;

/// `Surfaces.load`가 읽는 파노라마.
pub(super) const PANORAMAS: [(u32, &str); 4] = [
    (HALL, "materials/dresden_station_night.hdr"),
    (DAY, "materials/kloofendal_38d_partly_cloudy_puresky.hdr"),
    // scripts/sky/dusk.py로 만든다.
    (DUSK, "materials/dusk_clear_sky.hdr"),
    (DARK, "materials/qwantani_dusk_1_puresky.hdr"),
];

const CLOUDS: Mat = mat("weather-clouds");
const FIELD: Mat = mat("weather-field");
const BEADS: Mat = mat("weather-beads");

/// 큐브에서 평면 텍스처로 바꾸는 중인 하늘.
pub(super) struct Fold {
    pub id: u32,
    pub pixels: Pixels,
    pub texture: wgpu::Texture,
    /// 지금까지 올린 줄.
    pub rows: u32,
}

/// 프레임 사이에 남는 상태.
#[derive(Default)]
pub struct Memory {
    /// 마지막으로 찍은 역과 그때의 `Frame::settings`.
    station: Option<(usize, u32)>,
    /// 마지막으로 섞은 비율과 방향.
    mixed: Option<(f64, f64)>,
    /// 나눠 거르는 중인 역 환경맵과 그 원본 타깃.
    pub(super) waiting: Option<(u32, u32)>,
    /// 낮과 저녁, 저녁과 밤 사이에서 마지막으로 섞은 환경맵.
    turning: Option<(bool, f64)>,
    /// 마지막으로 보인 하늘과 그 위에 더한 하늘.
    pub(super) sky: Option<(u32, Option<u32>)>,
    pub(super) folding: Option<Fold>,
    pub(super) weather: Option<ModelId>,
}

impl Memory {
    /// 지금 보이는 하늘인지.
    pub(super) fn shows(&self, id: u32) -> bool {
        self.sky.is_some_and(|(sky, second)| sky == id || second == Some(id))
    }
}

fn panorama(sky: Backdrop) -> Option<u32> {
    match sky {
        Backdrop::Day => Some(DAY),
        Backdrop::Dusk => Some(DUSK),
        Backdrop::Dark => Some(DARK),
        Backdrop::None => None,
    }
}

/// 반사에 비치는 구름: 눈에 보이는 구름(`WeatherEffects::clouds`)의 색 셋과 무늬의 세기, 지붕 밑과 트인 곳에서 맑은 하늘의
/// 그림을 가리는 몫, 두 곳에서의 세기. 구름이 없으면 모두 0이고 셰이더는 환경맵의 값을 그대로 쓴다.
fn overcast(weather: &WeatherEffects, light: &Lighting) -> [f64; 8] {
    match &weather.clouds {
        Some(c) if !WEB_LOOK => {
            let [under, open] = light.cloud_light(c.horizon);
            [c.horizon.r, c.horizon.g, c.horizon.b, c.texture, c.cover * light.reflection.sky(), c.cover, under, open]
        }
        _ => [0.; 8],
    }
}

fn vector(v: Vector3) -> DVec3 {
    DVec3::new(v.x, v.y, v.z)
}

fn rgb(c: Color) -> DVec3 {
    DVec3::new(c.r, c.g, c.b)
}

fn matrix(m: &Matrix4) -> DMat4 {
    DMat4::from_cols_array(&m.elements)
}

/// 시점 행렬로 만든 카메라.
fn camera(view: DMat4, projection: DMat4, near: f64, far: f64, layers: i64) -> Camera {
    Camera {
        world: view.inverse(),
        view,
        projection,
        near,
        far,
        layers,
    }
}

fn perspective(fov: f64, aspect: f64, near: f64, far: f64) -> DMat4 {
    DMat4::perspective_rh_gl(fov.to_radians(), aspect, near, far)
}

/// 하늘에서 보이는 해의 반지름. 각으로 0.267도다.
const SUN_DISC: f64 = 0.00465;
/// 가까운 물체의 그림자가 번지는 반지름. 그림자 지도의 화소 수이고, 한 변 76 m의 지도에서 약 5 cm다.
/// 해의 원반으로는 11 m 떨어진 물체의 폭이다. 이보다 좁히면 지도의 칸이 드러난다(어림).
const NEAR_EDGE: f64 = 1.4;

/// 땅의 한 점이 그림자 지도에서 1 m 옮겨 갈 때 달라지는 깊이. 빛의 높이의 코탄젠트이고, 낮의 해에서 1.28이다.
pub(super) fn slant(sun: &Light) -> f64 {
    let back = sun.position - sun.target;
    back.x.hypot(back.z) / back.y.max(0.1)
}

/// 이보다 비스듬한 빛에서만 지도의 깊이와 편차를 늘린다. 낮과 밤의 빛은 모두 이 안이다.
const STEEP: f64 = 1.3;

/// 바깥에서 해의 그림자가 덮는 범위를 고친다. 웹은 한 변 76 m를 보아서, 드론으로 보면 건물과
/// 지붕의 그림자가 중간에서 잘린다. 시점이 멀수록 넓히고, 해 쪽으로는 높은 건물까지 담는다.
fn widen(sun: &mut Light, eye: DVec3) {
    let lean = slant(sun);
    let Some(s) = sun.shadow.as_mut().filter(|s| s.camera.right.is_some_and(|r| r > 30.)) else {
        return;
    };
    // 거리가 조금 바뀔 때마다 그림자의 결이 떨리지 않게 계단으로 넓힌다.
    let step = ((eye.distance(sun.target) / 45.).ln() / 1.4f64.ln()).ceil().clamp(0., 5.);
    let scale = 1.4f64.powf(step);
    let old = s.camera.far - s.camera.near;
    sun.position = sun.target + (sun.position - sun.target) * scale;
    for side in [&mut s.camera.left, &mut s.camera.right, &mut s.camera.top, &mut s.camera.bottom] {
        *side = side.map(|v| v * scale);
    }
    s.camera.far *= scale;
    s.camera.near = -260.;
    // 빛이 낮으면 지도의 위아래 끝에 걸린 땅이 그만큼 앞뒤로 멀어진다.
    let more = s.camera.right.unwrap_or(0.) * (lean - STEEP).max(0.);
    s.camera.far += more;
    s.camera.near -= more;
    // 편차는 깊이 범위에 대한 비율이라 넓어진 만큼 줄이고, 화소가 커진 만큼 늘린다.
    s.bias *= scale * old / (s.camera.far - s.camera.near) * (lean / STEEP).max(1.);
    s.normal_bias *= scale;
    s.disc = SUN_DISC;
}

/// 그림자 지도를 그 화소의 칸에 맞춰 옮긴다. 지도는 시점과 보는 쪽을 따라다니므로, 칸의 몇 분의 일씩 밀리면
/// 전주와 전선처럼 가는 그림자가 프레임마다 다른 화소에 걸려 떨린다.
fn steady(sun: &mut Light) {
    let Some(s) = &sun.shadow else { return };
    let (Some(right), Some(top)) = (s.camera.right, s.camera.top) else { return };
    // `scene.rs`의 `shadow_view`가 지도를 놓는 축과 같다.
    let back = (sun.position - sun.target).normalize_or_zero();
    let across = DVec3::Y.cross(back).normalize_or_zero();
    let up = back.cross(across);
    let slip = |axis: DVec3, half: f64, size: u32| {
        let cell = 2. * half / f64::from(size);
        let at = sun.target.dot(axis);
        axis * ((at / cell).round() * cell - at)
    };
    let slip = slip(across, right, s.size[0]) + slip(up, top, s.size[1]);
    sun.position += slip;
    sun.target += slip;
}

/// 웹에서 장면에 넣은 순서대로의 조명. `lit`이 거짓이면 열차를 따라다니는 등을 끈다.
fn lights(l: &Lighting, shadows: bool, lit: bool) -> Vec<Light> {
    let plain = |k: u32, kind: &str, color: Color, intensity: f64, position: Vector3| Light {
        id: LIGHTS + k,
        kind: kind.into(),
        color: rgb(color),
        ground: DVec3::ZERO,
        intensity,
        position: vector(position),
        target: DVec3::ZERO,
        distance: 0.,
        decay: 2.,
        angle: 0.,
        penumbra: 0.,
        shadow: None,
    };
    let power = |v: f64| if lit { v } else { 0. };
    let spot = |k: u32, s: &Spot| Light {
        target: vector(s.target),
        distance: s.distance,
        decay: s.decay,
        angle: s.angle,
        penumbra: s.penumbra,
        ..plain(k, "spot", s.color, power(s.intensity), s.position)
    };
    let point = |k: u32, p: &Point, intensity: f64| Light {
        distance: p.distance,
        decay: p.decay,
        ..plain(k, "point", p.color, intensity, p.position)
    };
    let sun = Light {
        target: vector(l.sun.target),
        shadow: shadows.then(|| Shadow {
            size: [2048; 2],
            bias: l.sun.bias,
            normal_bias: l.sun.normal_bias,
            radius: l.sun.radius,
            disc: 0.,
            camera: ShadowCamera {
                left: Some(-l.sun.extent),
                right: Some(l.sun.extent),
                top: Some(l.sun.extent),
                bottom: Some(-l.sun.extent),
                near: 1.,
                far: l.sun.far,
            },
        }),
        ..plain(1, "directional", l.sun.color, l.sun.intensity, l.sun.position)
    };
    let lamp = Light {
        shadow: shadows.then_some(Shadow {
            size: [1024; 2],
            bias: -0.00026,
            normal_bias: 0.021,
            radius: 2.1,
            disc: 0.,
            camera: ShadowCamera {
                left: None,
                right: None,
                top: None,
                bottom: None,
                near: 0.5,
                far: l.lamp.distance,
            },
        }),
        ..spot(2, &l.lamp)
    };
    let sky = Light {
        ground: rgb(l.ambient.ground),
        ..plain(0, "hemisphere", l.ambient.sky, l.ambient.intensity, v3(0., 1., 0.))
    };
    let mut out = vec![sky, sun, lamp, spot(3, &l.fill), point(4, &l.bounce, power(l.bounce.intensity))];
    out.extend(l.dots.iter().zip(5..).map(|(p, k)| point(k, p, p.intensity)));
    out.push(spot(9, &l.beam));
    out
}

impl Renderer {
    /// 장면을 새로 열 때 파노라마와 렌더 타깃을 마련한다.
    pub(super) fn prepare_frames(&mut self) {
        self.memory = Memory::default();
        for (id, path) in PANORAMAS {
            self.load_panorama(id, path);
        }
        for id in [HALL, DAY, DUSK] {
            self.set_probe(scn::Probe {
                id,
                kind: "equirect".into(),
                image: Some(id),
                target: None,
                base: None,
                station: None,
                weight: 0.,
                yaw: 0.,
            });
        }
        self.make_target(MIRROR, "mirror", MIRROR_SIZE);
    }

    /// 이식한 재질이 이름으로 가리키는 렌더 타깃.
    pub(super) fn native_target(&mut self, name: &str) -> Option<u32> {
        match name {
            SALOON_FEED => {
                if !self.has_target(FEED) {
                    self.make_target(FEED, SALOON_FEED, [336, 210]);
                }
                Some(FEED)
            }
            "mirror" => Some(MIRROR),
            _ => None,
        }
    }

    /// 바닥에 비친 장면을 그릴 카메라. 고른 바닥이 없으면 그림의 메모리도 놓는다.
    fn reflect_floor(&mut self, eye: &Camera, f: &Frame) -> Option<Camera> {
        let ready = self.planar.take().is_some_and(|p| p.ready);
        // 반사를 빼는 단계에서는 이 그림을 읽는 곳도 없다.
        let floor = self.floor.filter(|_| !f.low && f.grade.reflections == 0);
        let Some(made) = floor.and_then(|floor| Planar::new(eye, &floor)) else {
            self.drop_target(FLOOR);
            return None;
        };
        let size = planar::size(f.size);
        if self.target_size(FLOOR) != Some(size) {
            self.make_plain(FLOOR, size);
        }
        let camera = made.camera.clone();
        self.planar = Some(Planar { ready, ..made });
        Some(camera)
    }

    /// 한 프레임을 그린다. `output`은 창의 화소 수이고 결과는 [`Self::output`]에 남는다.
    pub fn frame(&mut self, f: &Frame, output: [u32; 2]) -> Stats {
        self.weather(f);
        self.wet = if f.weather.field.is_some() { f.lighting.outside } else { 0. };
        self.overcast = overcast(f.weather, f.lighting);
        self.grade = f.grade;
        self.set_plain(f.low);
        let l = f.lighting;
        let background = match panorama(l.backdrop) {
            Some(texture) => Background::Texture {
                texture,
                second: l.second.and_then(|(sky, light)| Some((panorama(sky)?, light))),
                tint: rgb(l.backdrop_tint).to_array(),
                fade: l.backdrop_fade,
            },
            None => Background::Color {
                color: rgb(l.backdrop_color).to_array(),
            },
        };
        if self.memory.turning.is_some() && !matches!(l.reflection, Reflection::Turning { .. }) {
            self.memory.turning = None;
            self.drop_probe(TURNING);
        }
        self.memory.waiting = None;
        let mut turn = l.reflection_yaw;
        let environment = match l.reflection {
            Reflection::Day => DAY,
            Reflection::Dusk => DUSK,
            Reflection::Hall => HALL,
            Reflection::Turning { day, weight } => {
                // 5분 남짓에 많아야 128번만 다시 섞는다. 한 번에 바뀌는 빛은 눈에 띄지 않는다. 저녁의 것이 바탕이라
                // 크기는 한 면 256이다.
                let mixed = (day, (weight * 128.).round() / 128.);
                if self.memory.turning != Some(mixed) {
                    self.memory.turning = Some(mixed);
                    self.set_probe(scn::Probe {
                        id: TURNING,
                        kind: "blend".into(),
                        base: Some(DUSK),
                        station: Some(if day { DAY } else { HALL }),
                        image: None,
                        target: None,
                        weight: mixed.1,
                        yaw: 0.,
                    });
                }
                TURNING
            }
            Reflection::Probe { index, weight, yaw } => {
                let taken = self.memory.station == Some((index, f.settings));
                // 큐브가 그대로면 걸러 둔 역 환경맵도 그대로다. 섞는 비율만 바뀔 때 버리지 않는다.
                if !taken {
                    self.set_probe(scn::Probe {
                        id: STATION,
                        kind: "cube".into(),
                        target: Some(CUBE),
                        image: None,
                        base: None,
                        station: None,
                        weight: 0.,
                        yaw: 0.,
                    });
                    self.memory.mixed = None;
                }
                // 주행 중에는 찍기와 거르기를 몇 프레임에 나눈다. 그동안은 비율이 3%가 안 되는 역을
                // 빼고 바탕만 비춘다. 섞을 때와 달리 바탕을 돌리는 일은 장면이 맡는다.
                if !f.low && !self.is_patient() && weight < 0.03 && !(taken && self.filtered(STATION)) {
                    self.memory.waiting = Some((STATION, CUBE));
                    turn = yaw;
                    HALL
                } else {
                    if self.memory.mixed != Some((weight, yaw)) {
                        self.set_probe(scn::Probe {
                            id: BLEND,
                            kind: "blend".into(),
                            base: Some(HALL),
                            station: Some(STATION),
                            image: None,
                            target: None,
                            weight,
                            yaw,
                        });
                        self.memory.mixed = Some((weight, yaw));
                    }
                    BLEND
                }
            }
        };
        let shadows = !f.low;
        let lights = |l: &Lighting, shadows, lit| {
            let mut list = lights(l, shadows, lit);
            list.iter_mut().filter(|l| l.kind == "directional").for_each(|l| widen(l, vector(f.eye.position)));
            for s in list.iter_mut().filter_map(|l| l.shadow.as_mut()) {
                s.size = s.size.map(|v| f.grade.shadow(v));
                // 끄거나 느려져 그림자를 줄인 단계에서는 가장자리도 전처럼 다섯 번만 읽는다.
                if f.grade.shadows > 0 || f.grade.soft > 0 {
                    // 음수는 흐리지 않는다는 뜻이다. 면의 기울기를 묶는 데 크기는 그대로 쓴다.
                    s.disc = -s.disc;
                } else if s.disc > 0. {
                    s.radius = NEAR_EDGE;
                }
            }
            list.iter_mut().filter(|l| l.kind == "directional").for_each(steady);
            list
        };
        let pass = |name: &str, target: Option<PassTarget>, camera: Camera| Pass {
            name: name.into(),
            target,
            clear: true,
            camera,
            background: Some(background.clone()),
            background_intensity: l.backdrop_intensity,
            background_rotation: [0.; 3],
            environment: Some(environment),
            environment_intensity: l.reflection_intensity,
            environment_rotation: [0., turn, 0.],
            open: l.open.map(|o| scn::Open {
                environment: match o.reflection {
                    Reflection::Day => DAY,
                    Reflection::Dusk => DUSK,
                    _ => HALL,
                },
                intensity: o.intensity,
                glow: rgb(o.glow).to_array(),
                lit: rgb(o.lit).to_array(),
            }),
            fog: Some(scn::Fog {
                color: rgb(l.fog.color).to_array(),
                density: l.fog.density,
            }),
            shadows: false,
            lights: lights(l, shadows, true),
            draws: None,
            list: vec![],
            hidden: vec![],
        };
        let mut passes = vec![];
        if let Reflection::Probe { index, yaw, .. } = l.reflection
            && self.memory.station != Some((index, f.settings))
            && !f.low
        {
            self.memory.station = Some((index, f.settings));
            if !self.has_target(CUBE) {
                self.make_cube(CUBE, 256);
            }
            let at = DMat4::from_translation(-vector(f.probe));
            for k in 0..6 {
                let (turn, projection) = face(k, 0.2, 94.);
                let target = PassTarget {
                    id: CUBE,
                    face: k,
                    viewport: None,
                    scissor: None,
                };
                passes.push(Pass {
                    environment: Some(HALL),
                    environment_intensity: l.probe_intensity,
                    environment_rotation: [0., yaw, 0.],
                    open: None,
                    lights: lights(l, shadows, false),
                    hidden: f.hidden_from_probe.iter().map(|m| m.0).collect(),
                    ..pass("probe", Some(target), camera(turn * at, projection, 0.2, 94., 1))
                });
            }
        }
        if let Some(m) = f.mirror {
            let target = PassTarget {
                id: MIRROR,
                face: 0,
                viewport: None,
                scissor: None,
            };
            let eye = camera(matrix(&m.view), matrix(&m.projection), 0.5, f.eye.far, 1 << 6);
            passes.push(pass("mirror", Some(target), eye));
        }
        if let Some(feed) = f.feed {
            if self.target_size(FEED) != Some(feed.size) {
                self.make_target(FEED, SALOON_FEED, feed.size);
            }
            let [fov, aspect, near, far] = feed.lens;
            for shot in &feed.shots {
                let v = shot.viewport;
                let target = PassTarget {
                    id: FEED,
                    face: 0,
                    viewport: Some(v.map(|v| v as f32)),
                    scissor: Some(v),
                };
                let eye = camera(matrix(&shot.camera).inverse(), perspective(fov, aspect, near, far), near, far, 1);
                passes.push(Pass {
                    hidden: vec![feed.hidden.0],
                    ..pass("cctv", Some(target), eye)
                });
            }
        }
        let e = f.eye;
        let q = e.rotation;
        let turn = glam::DQuat::from_xyzw(q.x, q.y, q.z, q.w);
        let world = DMat4::from_rotation_translation(turn, vector(e.position));
        let eye = camera(world.inverse(), matrix(&e.projection()), e.near, e.far, 1);
        if let Some(below) = self.reflect_floor(&eye, f) {
            let target = PassTarget {
                id: FLOOR,
                face: 0,
                viewport: None,
                scissor: None,
            };
            passes.push(pass(planar::PASS, Some(target), below));
        }
        passes.push(Pass { shadows, ..pass("main", None, eye) });
        self.set_passes(
            passes,
            scn::Frame {
                exposure: l.exposure,
                daylight: l.daylight,
                contrast: l.contrast,
                high: !f.low,
                flat: f.grade.shade > 0,
                size: f.size,
                quality: if f.low { "low" } else { "high" }.into(),
            },
        );
        self.drops = f.glass.clone();
        self.render(output)
    }

    /// 구름, 비와 눈, 창의 물방울. 재질의 값과 보이는지만 프레임마다 바꾼다.
    fn weather(&mut self, f: &Frame) {
        let w = f.weather;
        if self.memory.weather.is_none() && w.clouds.is_none() {
            return;
        }
        let Some(kit) = self.kit() else {
            return;
        };
        let model = match self.memory.weather {
            Some(id) => id,
            None => {
                let shader = |name: &'static str, side: Side| Material {
                    transparent: true,
                    depth_write: false,
                    blending: Blending::Normal,
                    side,
                    params: vec![("seconds", 0f64.into())],
                    ..Material::custom(Program(name))
                };
                for (name, side) in [("weather-clouds", Side::Back), ("weather-field", Side::Double), ("weather-beads", Side::Double)] {
                    let key = kit.set(name, shader(name, side));
                    // `Surfaces::set`은 늘 양면으로 만든다.
                    kit.edit(key, false, |m| m.side = side);
                }
                let mut model = Model::default();
                let beads = model.node(0, Matrix4::new());
                let sky = Draw {
                    layers: 1 | 1 << 6,
                    order: -100.,
                    culled: false,
                    ..Draw::new(SphereGeometry(&[1., 24., 12.]), CLOUDS)
                };
                let corner = |x: f32, y: f32| seoul_port::geom::Vertex {
                    position: [x, y, 0.],
                    ..Default::default()
                };
                let quad = Geometry {
                    vertices: vec![corner(-1., -1.), corner(1., -1.), corner(1., 1.), corner(-1., 1.)],
                    indices: vec![0, 1, 2, 0, 2, 3],
                    ..Default::default()
                };
                let seeds: Vec<f32> = field_seeds().into_iter().flatten().collect();
                let field = Draw {
                    order: 14.,
                    culled: false,
                    instances: vec![Instance::new(&Matrix4::new(), [1.; 3]); SEEDS],
                    instance_extra: vec![seoul_port::geom::Extra::f32("seed", 4, seeds)],
                    ..Draw::new(quad, FIELD)
                };
                let glass = Draw {
                    node: beads,
                    order: 15.,
                    culled: false,
                    ..Draw::new(PlaneGeometry(&[1., 1.]), BEADS)
                };
                for draw in [sky, field, glass] {
                    model.push(draw);
                }
                let id = self.insert(model);
                self.memory.weather = Some(id);
                id
            }
        };
        self.set_draw_visible(model, 0, w.clouds.is_some());
        self.set_draw_visible(model, 1, w.field.is_some());
        self.set_draw_visible(model, 2, w.beads.is_some());
        if let Some(c) = &w.clouds {
            kit.edit(CLOUDS, false, |m| {
                m.set_param("seconds", f.seconds);
                m.set_param("horizon", c.horizon);
                m.set_param("cover", c.cover);
                m.set_param("textureStrength", c.texture);
            });
        }
        if let Some(p) = &w.field {
            self.set_instance_count(model, 1, p.count());
            let four = |v: seoul_port::geom::Vector4| vec![v.x, v.y, v.z, v.w];
            kit.edit(FIELD, false, |m| {
                m.set_param("seconds", f.seconds);
                m.set_param("dropColor", p.color);
                m.set_param("snow", p.snow as u8 as f64);
                m.set_param("amount", p.amount);
                m.set_param("speed", p.speed);
                m.set_param("roofY", p.roof_y);
                m.set_param("track", p.track.to_vec());
                m.set_param("platform", p.platform.to_vec());
                for (name, sky) in ["skyNear", "skyFar", "skyHalls"].into_iter().zip(p.sky) {
                    m.set_param(name, sky.to_vec());
                }
                m.set_param("opening", p.opening.to_vec());
                m.set_param("halfCoach", p.half_coach.to_vec());
                m.set_param("coaches", p.coaches.concat());
                m.set_param("carCount", p.car_count as f64);
                m.set_param("deck", four(w.cover.deck));
                m.set_param("carriageway", four(w.cover.road));
                m.set_param("deckPlane", four(w.cover.plane));
            });
            if let Some(b) = &w.beads {
                let place = *Matrix4::new().compose(b.position, b.rotation, v3(b.size[0], b.size[1], 1.));
                self.set_transform(model, 1, &place);
                kit.edit(BEADS, false, |m| {
                    m.set_param("seconds", f.seconds);
                    m.set_param("dropColor", p.color);
                    m.set_param("amount", b.amount);
                    m.set_param("dimensions", b.size.to_vec());
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 비치는 구름은 보이는 구름의 값 그대로다. 맑은 날에는 아무것도 바뀌지 않고, 역 안의 그림에는 구름이 들지 않는다.
    #[test]
    fn the_reflections_take_the_clouds_in_view() {
        if WEB_LOOK {
            return;
        }
        let under = |reflection, reflection_intensity| Lighting { reflection, reflection_intensity, ..Lighting::default() };
        let blend = Reflection::Turning { day: false, weight: 0.3 };
        let hall = Reflection::Probe { index: 0, weight: 1., yaw: 0. };
        for from in [Reflection::Day, Reflection::Dusk, Reflection::Hall, blend, hall] {
            assert_eq!(overcast(&WeatherEffects::default(), &under(from, 0.3)), [0.; 8]);
        }
        let horizon = seoul_port::geom::rgb(0.4, 0.47, 0.53);
        let clouds = seoul_port::scene::weather::Clouds { horizon, cover: 0.89, texture: 0.65 };
        let grey = WeatherEffects { clouds: Some(clouds), ..WeatherEffects::default() };
        for from in [Reflection::Day, Reflection::Dusk, Reflection::Turning { day: true, weight: 0.3 }] {
            let made = overcast(&grey, &under(from, 9.));
            assert_eq!(made, [0.4, 0.47, 0.53, 0.65, 0.89, 0.89, 1., 1.]);
            // 맑은 하늘이 주던 빛보다 밝아지지 않는다.
            assert!(overcast(&grey, &under(from, 0.1))[6..].iter().all(|v| *v > 0. && *v < 0.3));
        }
        for from in [Reflection::Hall, hall] {
            assert_eq!(overcast(&grey, &under(from, 0.3))[4..6], [0., 0.89]);
        }
        let part = overcast(&grey, &under(blend, 0.3))[4];
        assert!(part > 0. && part < 0.89, "{part}");
    }

    /// 시점이 조금씩 움직여도 땅의 한 점은 그림자 지도의 화소 안에서 늘 같은 자리에 온다.
    #[test]
    fn the_shadow_map_moves_by_whole_cells() {
        let (extent, size) = (38., 2048.);
        let part = |k: f64| {
            let mut l = Lighting::default();
            let target = v3(-3058.3 + 0.0173 * k, 41.8, 21495.7 - 0.0291 * k);
            l.sun.extent = extent;
            l.sun.far = 166.;
            l.sun.target = target;
            l.sun.position = v3(target.x - 32.4, target.y + 59.4, target.z - 32.4);
            let mut sun = lights(&l, true, true).into_iter().find(|l| l.kind == "directional").unwrap();
            let before = sun.target;
            steady(&mut sun);
            // 반 칸이 넘게 밀리지 않는다.
            assert!((sun.target - before).length() < 2. * extent / size);
            let view = DMat4::look_at_rh(sun.position, sun.target, DVec3::Y);
            let at = view.transform_point3(DVec3::new(-3050., 41., 21500.));
            [at.x, at.y].map(|v| (v / (2. * extent / size)).rem_euclid(1.))
        };
        let first = part(0.);
        for k in 1..60 {
            for (a, b) in first.iter().zip(part(f64::from(k))) {
                let off = (a - b).abs();
                assert!(off.min(1. - off) < 1e-3, "{k}: {a} {b}");
            }
        }
    }

    /// 높이 `height`도에서 오는 해의 빛을 `away` m 떨어져 볼 때.
    fn widened(height: f64, away: f64) -> Light {
        let mut l = Lighting::default();
        l.sun.extent = 38.;
        l.sun.far = 166.;
        l.sun.bias = -0.00009;
        l.sun.normal_bias = 0.014;
        let (up, along) = height.to_radians().sin_cos();
        l.sun.position = v3(75. * along, 75. * up, 0.);
        let mut sun = lights(&l, true, true).into_iter().find(|l| l.kind == "directional").unwrap();
        widen(&mut sun, DVec3::new(0., away, 0.));
        sun
    }

    /// 낮과 밤의 빛에서는 지도의 깊이와 편차가 전과 같다.
    #[test]
    fn the_high_sun_keeps_its_shadow_map() {
        for (away, step) in [(30., 0), (60., 1), (1000., 5)] {
            let s = widened(38., away).shadow.unwrap();
            let scale = 1.4f64.powf(f64::from(step));
            assert_eq!((s.camera.near, s.camera.far), (-260., 166. * scale), "{away}");
            assert_eq!(s.bias, -0.00009 * (scale * 165. / (166. * scale + 260.)), "{away}");
        }
    }

    /// 낮은 빛에서도 지도에 걸린 땅이 모두 깊이 안에 들고, 제 그림자에 걸리지 않으며, 물체의 밑에서 그림자가
    /// 뜨는 높이는 낮과 비슷하다.
    #[test]
    fn the_low_sun_covers_the_ground_and_keeps_shadows_attached() {
        // `look.rs`의 `getSoftShadow`가 옮기는 깊이. 단위는 m다.
        let lift = |sun: &Light| {
            let s = sun.shadow.as_ref().unwrap();
            let cell = 2. * s.camera.right.unwrap() / f64::from(s.size[0]);
            let rise = 1. / slant(sun).hypot(1.);
            let depth = -s.bias * (s.camera.far - s.camera.near) + 0.75 * slant(sun) * cell;
            ((depth + s.normal_bias / rise) / (slant(sun) * cell), (depth * rise + s.normal_bias) / cell)
        };
        for away in [30., 60., 1000.] {
            let (day, low) = (widened(38., away), widened(10., away));
            for sun in [&day, &low] {
                let s = sun.shadow.as_ref().unwrap();
                let edge = s.camera.right.unwrap() * slant(sun);
                let middle = sun.position.distance(sun.target);
                assert!(middle + edge < s.camera.far && middle - edge > s.camera.near, "{away}");
            }
            // 해 쪽 끝의 땅에서도 50 m 높이의 건물이 지도에 든다.
            let s = low.shadow.as_ref().unwrap();
            let room = low.position.distance(low.target) - s.camera.near - s.camera.right.unwrap() * slant(&low);
            assert!(room * 10f64.to_radians().sin() > 49., "{away}: {room}");
            let ((clear, gap), (usual, before)) = (lift(&low), lift(&day));
            assert!(clear > 1.3 && usual > 1.3, "{away}: {clear} {usual}");
            assert!(gap < 1.3 * before, "{away}: {gap} {before}");
        }
    }

    /// 해의 그림자만, 바깥에서만 거리에 따라 흐려진다.
    #[test]
    fn only_the_sun_outside_softens_with_distance() {
        for (extent, disc) in [(38., SUN_DISC), (16., 0.)] {
            let mut l = Lighting::default();
            l.sun.extent = extent;
            l.sun.far = 166.;
            l.sun.position = v3(0., 80., 0.);
            for mut light in lights(&l, true, true) {
                let sun = light.kind == "directional";
                if sun {
                    widen(&mut light, DVec3::new(0., 30., 0.));
                }
                if let Some(s) = light.shadow {
                    assert_eq!(s.disc, if sun { disc } else { 0. }, "{} {extent}", light.kind);
                }
            }
        }
    }

    /// 겹쳐 보이는 두 하늘은 모두 큐브로 남고, 남은 하나만 평면으로 되돌린다.
    #[test]
    fn both_skies_stay_while_the_light_turns() {
        let shown = |sky| {
            let memory = Memory { sky, ..Memory::default() };
            SKIES.map(|id| memory.shows(id))
        };
        assert_eq!(shown(None), [false; 3]);
        assert_eq!(shown(Some((DAY, None))), [true, false, false]);
        assert_eq!(shown(Some((DAY, Some(DUSK)))), [true, true, false]);
        assert_eq!(shown(Some((DUSK, Some(DARK)))), [false, true, true]);
    }

    #[test]
    fn lights_keep_the_order_and_count_of_the_web() {
        let l = Lighting::default();
        let kinds = |lit| lights(&l, true, lit).iter().map(|l| l.kind.clone()).collect::<Vec<_>>();
        assert_eq!(kinds(true)[..5], ["hemisphere", "directional", "spot", "spot", "point"]);
        assert_eq!(kinds(true).len(), 10);
        assert_eq!(kinds(true)[9], "spot");
        assert_eq!(kinds(true), kinds(false));
        assert!(lights(&l, false, true).iter().all(|l| l.shadow.is_none()));
    }
}
