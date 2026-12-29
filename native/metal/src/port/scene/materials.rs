//! src/scene/materials.ts. The table itself is `material::Surfaces`.
use crate::canvas::{Gradient, Pen, canvas_map, css, hex};
use crate::geom::{Color, color, rgb, v2};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Blending, Mat, Material, Param, Program, Surfaces, WEB_LOOK, mat};
use crate::scene::concrete_weathering::cast_finish;
use crate::scene::geometry::random;
use crate::texture::Texture;
use std::sync::Arc;

pub(super) mod maps;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightMode {
    Day,
    Dusk,
    Night,
}
/// 낮과 저녁, 저녁과 밤이 갈리는 해의 높이(도).
const EVENING: f64 = 6.;
const NIGHT: f64 = -5.;
/// 두 경계의 위아래로 이만큼(도)은 앞뒤의 빛을 섞는다. 서울의 해는 이 1도를 5분에서 6분 10초에 지난다. 때는 1분마다
/// 바뀌므로 반쪽이 해가 1분에 가는 0.2도보다 넓어야 섞는 동안에 바뀐다.
const TURNING: f64 = 0.5;

/// 낮과 저녁, 저녁과 밤 사이를 넘어가는 중. `from`이 늘 더 밝은 쪽이라 새벽에는 `share`가 1에서 0으로 간다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub from: LightMode,
    pub to: LightMode,
    /// `to`의 몫.
    pub share: f64,
}
/// 시각만으로 정해져, 같은 시각의 그림은 앞에 무엇을 보았든 같다. 빛을 직접 고르면 없다.
pub fn turning(choice: Option<LightMode>, time: f64) -> Option<Turn> {
    if WEB_LOOK || choice.is_some() {
        return None;
    }
    let height = sun_height(time);
    [(EVENING, LightMode::Day, LightMode::Dusk), (NIGHT, LightMode::Dusk, LightMode::Night)]
        .into_iter()
        .find(|(edge, ..)| js::abs(height - edge) < TURNING)
        .map(|(edge, from, to)| Turn { from, to, share: 1. - smoothstep(edge - TURNING, edge + TURNING, height) })
}
/// 해가 진 뒤 하늘이 저녁에서 밤으로 가는 높이(도). 창과 가로등, 도시의 칸은 전처럼 `NIGHT`에서 바뀐다. 모두 추정이다.
const TWILIGHT: [f64; 2] = [0., -12.];
/// 밤하늘이 저녁 하늘의 몇 배로 보이는지. 그림의 밝기와 세기, 노출을 곱해 셈했다.
const DARKEST: f64 = 0.09;
/// 하늘과 거기서 오는 빛이 넘어가는 중. 낮과 저녁 사이는 `turning`과 같고, 저녁과 밤 사이는 `TWILIGHT` 내내다.
pub fn sky_turn(choice: Option<LightMode>, time: f64) -> Option<Turn> {
    if WEB_LOOK || choice.is_some() {
        return None;
    }
    let height = sun_height(time);
    if height < TWILIGHT[0] && height > TWILIGHT[1] {
        return Some(Turn { from: LightMode::Dusk, to: LightMode::Night, share: nightfall(height) });
    }
    turning(None, time).filter(|t| t.from == LightMode::Day)
}
/// 해가 이 높이(도)에 있을 때 하늘에 든 밤의 몫. 하늘의 밝기가 같은 비율로 줄어 눈에 고르게 어두워지고, -6도에
/// 저녁의 0.3배다. 재질을 프레임마다 고치지 않게 계단으로 준다. 한 계단은 해가 가장 빨리 어두워질 때도 1초쯤이다.
pub fn nightfall(height: f64) -> f64 {
    let way = 1. - smoothstep(TWILIGHT[1], TWILIGHT[0], height);
    ((1. - js::pow(DARKEST, way)) / (1. - DARKEST) * 2048.).round() / 2048.
}
/// 밤의 몫이 `share`인 저녁의 하늘과 안개에 곱하는 색. 노을은 푸른 회색을 거쳐 짙은 파랑이 된다. 밝기는 바꾸지 않는다.
pub fn blue_hour(share: f64) -> Color {
    let k = share * share;
    rgb(mix(1., 0.7, k), mix(1., 1.04, k), mix(1., 1.487, k))
}
/// 밤의 몫이 `share`일 때 눈에 보이는 밝기로 밤까지 온 길, 0에서 1. -6도에 0.5, -10도에 0.93이다.
fn night_way(share: f64) -> f64 {
    js::log(1. - (1. - DARKEST) * share) / js::log(DARKEST)
}
/// 저녁의 하늘에서 제 색을 잃고 `blue_hour`의 파랑이 된 몫. 지평선과 높이 12도 위의 것이다. 붉은빛은 위에서 먼저
/// 사라져 -6도쯤부터 지평선으로 좁아지고, -11도에는 거의 없다. 모두 추정이다.
pub fn afterglow_lost(share: f64) -> [f64; 2] {
    let way = night_way(share);
    [way * way * way * way, smoothstep(0.15, 0.85, way)]
}
/// 하늘을 따르는 단색(안개, 구름, 물)을 저녁의 `from`에서 밤의 `to`로 옮긴다. 밝기는 `share`만큼, 색은 지평선의 하늘처럼
/// 파래졌다가 하늘의 그림이 바뀔 무렵(-10도부터) 밤의 색이 된다. `part`는 이렇게 할 몫이고, 0이면 고르게 섞기만 한다.
pub fn into_night(from: Color, to: Color, share: f64, part: f64) -> Color {
    let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let mut plain = from;
    plain.lerp(to, share);
    let blue = blue_hour(share);
    let mut own = from;
    own.multiply(blue);
    let (a, b) = (bright(own), bright(to));
    if part <= 0. || a <= 0. || b <= 0. {
        return plain;
    }
    let mut night = to;
    night.multiply_scalar(1. / b);
    own.multiply_scalar(1. / a).lerp(blue, afterglow_lost(share)[0]);
    own.lerp(night, smoothstep(0.93, 1., night_way(share))).multiply_scalar(mix(a, b, share));
    plain.lerp(own, part);
    plain
}
/// 때마다 정한 값. 넘어가는 동안은 그 사이다.
pub fn by_light(turn: Option<Turn>, day: LightMode, value: impl Fn(LightMode) -> f64) -> f64 {
    turn.map_or_else(|| value(day), |t| mix(value(t.from), value(t.to), t.share))
}
/// 해가 이 높이(도)에 있을 때 저녁의 빛에 남은 낮의 몫. 낮과 섞기 시작하는 6.5도에서 1이고, 밤과 섞기 시작하는 -4.5도에서
/// 0이라 밤은 전과 같다. 눈에 보이는 밝기가 고르게 줄도록 굽혔다(추정). 재질을 프레임마다 고치지 않게 계단으로 준다.
pub fn daylight_left(height: f64) -> f64 {
    if WEB_LOOK {
        return 0.;
    }
    let (low, high) = (NIGHT + TURNING, EVENING + TURNING);
    (js::pow(((height - low) / (high - low)).clamp(0., 1.), 1.2) * 512.).round() / 512.
}
/// `by_light`와 같되, 저녁의 값에 낮의 값을 `left`만큼 남긴다.
pub fn by_sun(turn: Option<Turn>, day: LightMode, left: f64, value: impl Fn(LightMode) -> f64) -> f64 {
    by_light(turn, day, |mode| match mode {
        LightMode::Dusk if left > 0. => mix(value(mode), value(LightMode::Day), left),
        _ => value(mode),
    })
}
/// 바깥이 얼마나 어두운지. 승강장의 등이 사람을 비추는 몫과 신호등의 먼 빛이 쓴다.
pub fn darkness(mode: LightMode) -> f64 {
    match mode {
        LightMode::Day => 0.,
        LightMode::Dusk => 0.5,
        LightMode::Night => 1.,
    }
}
/// `lightingMode`: `choice` is None for 'real'. `time` is in milliseconds.
pub fn lighting_mode(choice: Option<LightMode>, time: f64) -> LightMode {
    if let Some(choice) = choice {
        return choice;
    }
    let local = time + 32400000.;
    if !WEB_LOOK {
        // 서울의 가로등은 해가 진 뒤 곧 켜진다. 해가 6도 아래로 내려오면 저녁, 지평선 밑 5도를 지나면 밤이다.
        return match sun_height(time) {
            h if h > EVENING => LightMode::Day,
            h if h > NIGHT => LightMode::Dusk,
            _ => LightMode::Night,
        };
    }
    let minutes = (local / 60000.).floor().rem_euclid(1440.);
    let hour = (minutes / 60.).floor() + minutes % 60. / 60.;
    let k = js::cos((month(local) as f64 - 0.12) * js::PI / 6.);
    let (dawn, dusk) = (5.4 + 1.15 * k, 17.6 - 1.11 * k);
    if hour < dawn - 0.55 || hour > dusk + 0.58 {
        LightMode::Night
    } else if hour < dawn + 0.52 || hour > dusk - 0.64 {
        LightMode::Dusk
    } else {
        LightMode::Day
    }
}
/// 서울(북위 37.55도, 동경 127도)에서 본 해의 높이. 도로 센다. `time`은 1970년부터의 밀리초다.
/// 적위와 균시차의 어림식이라 0.5도쯤 틀릴 수 있다. 대기의 굴절은 넣지 않는다.
pub fn sun_height(time: f64) -> f64 {
    let days = time / 86400000.;
    // 2000년 1월 1일부터 센 한 해의 몇 분의 몇.
    let year = (days - 10957.) / 365.2425;
    let turn = 2. * js::PI;
    let tilt = -23.44 * js::cos(turn * (year + 10. / 365.2425));
    let b = turn * (year - 81. / 365.2425);
    let slip = 9.87 * js::sin(2. * b) - 7.53 * js::cos(b) - 1.5 * js::sin(b);
    let hour = ((days - days.floor()) * 1440. + slip + 4. * 127.) / 4. - 180.;
    let rad = js::PI / 180.;
    let (lat, tilt) = (37.55 * rad, tilt * rad);
    let up = js::sin(lat) * js::sin(tilt) + js::cos(lat) * js::cos(tilt) * js::cos(hour * rad);
    up.clamp(-1., 1.).asin() / rad
}
/// `getUTCMonth()` of a time in milliseconds.
fn month(ms: f64) -> i64 {
    let days = (ms / 86400000.).floor() as i64 + 719468;
    let of_era = days.rem_euclid(146097);
    let year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146096) / 365;
    let day = of_era - (365 * year + year / 4 - year / 100);
    // Months counted from March.
    let shifted = (5 * day + 2) / 153;
    (shifted + 2) % 12
}

/// Metres one tile of the photographs covers.
pub mod tile {
    pub const CEMENT: f64 = 1.82;
    pub const LINER: f64 = 2.1;
    pub const BED: f64 = 2.5;
    pub const STONE: f64 = 1.7;
    pub const GRANITE: f64 = 1.8;
    pub const TILE: f64 = 1.27;
    pub const PORCELAIN: f64 = 1.9;
    pub const GRIME: f64 = 2.;
}
const PHOTOGRAPHS: [(&str, &str); 8] = [
    ("cement", "concrete_wall_009"),
    ("liner", "concrete_slab_wall_02"),
    ("bed", "concrete_floor_03"),
    ("stone", "gravel_floor"),
    ("granite", "granite_tile_03"),
    ("tile", "long_white_tiles"),
    ("porcelain", "interior_tiles"),
    ("grime", "metal_plate_02"),
];

fn shadow(c: &Pen, w: f64, h: f64) {
    let gr = Gradient::radial(w / 2., h / 2., 0., w / 2., h / 2., w / 2.)
        .stop(0., css("#fff"))
        .stop(0.44, css("#ffffffdc"))
        .stop(0.8, css("#ffffff27"))
        .stop(1., css("#ffffff00"));
    c.set_fill_style(gr);
    c.fill_rect(0., 0., w, h);
}
fn reflection(c: &Pen, w: f64, h: f64) {
    let gr = Gradient::linear(0., 0., w, 0.)
        .stop(0., css("#ffffff00"))
        .stop(0.48, css("#ffffffae"))
        .stop(0.52, css("#ffffffae"))
        .stop(1., css("#ffffff00"));
    c.set_fill_style(gr);
    c.fill_rect(0., 0., w, h);
}
/// Glazed tiles, .17 m by .23 m, laid in a plain grid with dark joints.
/// Four by three fill the .69 m sheet. Vertex colours carry the glaze.
fn square_tiles(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#6d6a64"));
    c.fill_rect(0., 0., w, h);
    let rng = random(77.);
    for i in js::range(0., 4.) {
        for j in js::range(0., 3.) {
            let v = 236 + (rng.next() * 18.) as u32;
            c.set_fill_style(hex(v * 0x01_01_01));
            c.fill_rect(i * w / 4. + 2.5, j * h / 3. + 2.5, w / 4. - 5., h / 3. - 5.);
        }
    }
}
fn dangsan_floor(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(css("#5c584e"));
    c.fill_rect(0., 0., w, h);
    let stone = ["#b4afa8", "#aba8a2", "#b1ada7", "#a8a6a1"];
    for i in 0..4 {
        for j in 0..4 {
            let (x, y) = (i as f64 * 64., j as f64 * 64.);
            c.set_fill_style(css("#77736f"));
            c.fill_rect(x, y, 20., 20.);
            c.set_fill_style(css(stone[(i + 2 * j) % 4]));
            c.fill_rect(x + 21., y, 42., 20.);
            c.set_fill_style(css(stone[(2 * i + j + 1) % 4]));
            c.fill_rect(x, y + 21., 20., 42.);
            c.set_fill_style(css(stone[(i + j + 2) % 4]));
            c.fill_rect(x + 21., y + 21., 42., 42.);
        }
    }
}
/// Ochre, not lemon: in platform photographs of 19 lines the blue of these
/// blocks is about half their red and the green four fifths.
fn draw_tactile(c: &Pen, w: f64, h: f64, bump: bool) {
    tactile_in(c, w, h, bump, ["#d9b069", "#95774a", "#66502a", "#ecc67c", "#e6bf74"]);
}
/// Colours of the ground, the joint, the shade under a stud, the stud and its edge.
fn tactile_in(c: &Pen, w: f64, h: f64, bump: bool, [ground, joint, shade, stud, edge]: [&str; 5]) {
    c.set_fill_style(css(ground));
    c.fill_rect(0., 0., w, h);
    let rng = random(4771.);
    for _ in 0..7000 {
        c.set_fill_style(if rng.next() > 0.5 { css("#fff2") } else { css("#2222") });
        let (x, y) = (rng.next() * w, rng.next() * h);
        c.fill_rect(x, y, 1.5, 1.5);
    }
    c.set_stroke_style(css(joint));
    c.set_line_width(3.);
    c.stroke_rect(0., 0., w, h);
    let (across, down) = if bump { (5, 5) } else { (4, 1) };
    for i in 0..across {
        for j in 0..down {
            let x = w / across as f64 * (i as f64 + 0.5);
            let y = if bump { h / 5. * (j as f64 + 0.5) } else { h / 2. };
            c.begin_path();
            if bump {
                c.arc(x, y, 12., 0., js::PI * 2.);
            } else {
                c.round_rect(x - 10., 9., 20., h - 18., 6.);
            }
            c.set_shadow(0., 4., 3., css(shade));
            c.set_fill_style(css(stud));
            c.fill();
            c.set_shadow(0., 0., 0., css(shade));
            c.set_stroke_style(css(edge));
            c.set_line_width(1.);
            c.stroke();
        }
    }
}
fn tactile(bump: bool) -> Texture {
    canvas_map(256., 256., |c, w, h| draw_tactile(c, w, h, bump))
    .repeating()
}

struct Facades(Arc<Texture>);
impl Surfaces {
    /// `kit.facades`, the sheet of building fronts.
    pub fn facades(&self) -> Arc<Texture> {
        let sheet = self.memo.get(|| {
            let mut t = Texture::file("art/facades.png");
            t.srgb = true;
            t.anisotropy = 8.;
            Facades(Arc::new(t))
        });
        sheet.0.clone()
    }
    /// The constructor and `load` of the web. Pictures are named here and
    /// read by the renderer.
    pub fn open() -> Arc<Self> {
        let kit = Self::default();
        let standard = |roughness, metalness| Material { roughness, metalness, ..Material::standard() };
        let basic = |r, g, b| Material { color: rgb(r, g, b), ..Material::basic() };
        kit.set("base", standard(0.64, 0.08));
        kit.set("rubber", standard(0.91, 0.));
        kit.set("paint", standard(0.26, 0.19));
        kit.set("steel", standard(0.33, 0.76));
        kit.set("chrome", standard(0.16, 0.91));
        kit.set(
            "glass",
            Material { color: color(0xbddeea), transparent: true, opacity: 0.185, depth_write: false, ..standard(0.12, 0.4) },
        );
        // Screen doors. Seen from a lit platform the panes are dark and carry its
        // image. Depth is written so that the image is found on the pane itself.
        kit.set(
            "screen-glass",
            Material { color: color(0x6d787c), transparent: true, opacity: 0.27, ..standard(0.07, 0.1) },
        );
        // The platform side of the panes at a covered station. In photographs they
        // are nearly black and hide most of the track. The track side stays clear,
        // because films from the cab show the platform bright behind them. Each
        // sheet is seen from its own side only. Drawn from both, the nearer of the
        // two would win or lose by the order in which the station is drawn.
        kit.set_apart(
            "dark-glass",
            Material { color: color(0x20282b), transparent: true, opacity: 0.76, ..standard(0.07, 0.1) },
        );
        kit.set_apart(
            "track-glass",
            Material { color: color(0x6d787c), transparent: true, opacity: 0.27, ..standard(0.07, 0.1) },
        );
        kit.set("post-enamel", standard(0.24, 0.04));
        kit.set("door-head", standard(0.3, 0.06));
        kit.set("light", Material::basic());
        kit.set("dim", basic(0.48, 0.48, 0.48));
        kit.set("gloom", Material { color: color(0x020509), ..Material::basic() });
        kit.set("red", basic(2.8, 0.065, 0.02));
        kit.set("lamp", basic(3.6, 3.56, 3.39));
        kit.set("strip", basic(1.44, 1.5, 1.54));
        kit.set(
            "shadow",
            Material {
                transparent: true,
                opacity: 0.72,
                depth_write: false,
                color: color(0x050708),
                map: Some(Arc::new(canvas_map(128., 128., shadow))),
                ..Material::basic()
            },
        );
        kit.set(
            "reflection",
            Material {
                transparent: true,
                opacity: 0.1,
                depth_write: false,
                blending: Blending::Additive,
                map: Some(Arc::new(canvas_map(128., 128., reflection))),
                ..Material::basic()
            },
        );
        for bump in [true, false] {
            let texture = Some(Arc::new(tactile(bump)));
            let name = if bump { "bumps" } else { "ribs" };
            kit.set(name, Material { map: texture.clone(), bump_map: texture, bump_scale: 0.04, ..standard(0.49, 0.) });
            if !WEB_LOOK {
                let open = if bump { "bumps-open" } else { "ribs-open" };
                kit.set(open, kit.material(mat(name)).plain_copy());
                let pale = ["#dfb06c", "#a98350", "#77552c", "#f0c684", "#ecbf7a"];
                let texture = Some(Arc::new(canvas_map(256., 256., |c, w, h| tactile_in(c, w, h, bump, pale)).repeating()));
                let name = if bump { "bumps-ochre" } else { "ribs-ochre" };
                kit.set(name, Material { map: texture.clone(), bump_map: texture, bump_scale: 0.04, ..standard(0.42, 0.) });
            }
        }
        if !WEB_LOOK {
            let pale = ["#dbd5c9", "#a39d92", "#7d786f", "#e8e3d9", "#dfdacf"];
            let texture = Some(Arc::new(canvas_map(256., 256., |c, w, h| tactile_in(c, w, h, false, pale)).repeating()));
            kit.set("ribs-stone", Material { map: texture.clone(), bump_map: texture, bump_scale: 0.04, ..standard(0.5, 0.) });
        }
        let paving = Some(Arc::new(canvas_map(256., 256., dangsan_floor).repeating()));
        kit.set(
            "dangsan-skylight",
            Material { transparent: true, opacity: 0.63, depth_write: false, ..standard(0.46, 0.) },
        );
        kit.set(
            "dangsan-floor",
            Material { map: paving.clone(), bump_map: paving, bump_scale: 0.008, ..standard(0.43, 0.) },
        );
        let grid = Some(Arc::new(canvas_map(256., 256., square_tiles).repeating()));
        kit.set("square-tile", Material { map: grid, ..standard(0.32, 0.) });
        for (key, name) in PHOTOGRAPHS {
            let photo = |kind: &str| {
                let mut t = Texture::file(&format!("materials/{name}_{kind}.jpg")).repeating();
                t.anisotropy = if kind == "Diffuse" { 8. } else { 4. };
                t.srgb = kind == "Diffuse";
                Some(Arc::new(t))
            };
            let glossy = matches!(key, "granite" | "tile" | "porcelain");
            let scale = if glossy {
                0.48
            } else if key == "stone" {
                1.25
            } else {
                0.88
            };
            let roughness = if key == "granite" {
                0.47
            } else if glossy {
                0.55
            } else {
                0.94
            };
            let metalness = if key == "grime" {
                0.56
            } else if glossy {
                0.1
            } else {
                0.
            };
            kit.set(
                key,
                Material {
                    map: photo("Diffuse"),
                    normal_map: photo("nor_gl"),
                    roughness_map: photo("Rough"),
                    normal_scale: v2(scale, scale),
                    ..standard(roughness, metalness)
                },
            );
        }
        // Four posters on one sheet.
        let poster = || {
            let mut sheet = Texture::file("art/posters.png");
            sheet.srgb = true;
            sheet.anisotropy = 8.;
            sheet
        };
        for n in 0..4 {
            let mut t = poster();
            t.offset = v2((n % 2) as f64 * 0.5 + 0.002, (if n < 2 { 0.5 } else { 0. }) + 0.002);
            t.repeat = v2(0.496, 0.496);
            kit.set(&format!("ad{n}"), Material { map: Some(Arc::new(t)), ..basic(0.86, 0.86, 0.86) });
        }
        // The faces of instanced moulded parts are far smaller than one metre.
        // Sample in local object metres to avoid stretching a full concrete slab
        // over one clamp, sleeper or steel post.
        let patina = kit.material(Mat::BED).map.clone().unwrap();
        kit.set("sleeper", standard(0.92, 0.).with_program(Program("weathered-sleeper"), vec![("patina", (&patina).into())]));
        // Reuse the metal plate's surface detail, with the matte finish and
        // warm oxide of the web instead of the polished rail head's reflection.
        let plate = kit.material(Mat::GRIME);
        kit.set(
            "rail-web",
            Material {
                map: plate.map.clone(),
                normal_map: plate.normal_map.clone(),
                normal_scale: v2(0.42, 0.42),
                ..standard(0.82, 0.14)
            },
        );
        // 이어 그린 레일뿐 아니라 조각으로 놓는 텅레일도 같은 녹빛이어야 한다.
        for vertex in [false, true] {
            kit.edit(Mat::RAIL_WEB, vertex, |m| m.program = Some(Program("oxidised-rail")));
        }
        kit.set("column", standard(0.83, 0.));
        kit.set("cast-pier", standard(0.78, 0.));
        kit.set("ironwork", standard(0.34, 0.19));
        cast_finish(&kit, Mat::SEOUL_PIER);
        cast_finish(&kit, Mat::CAST_PANEL);
        for (key, amount) in [
            (Mat::BASE, 0.25),
            (Mat::STEEL, 0.115),
            (Mat::RUBBER, 0.17),
            (Mat::PAINT, 0.085),
            (Mat::CHROME, 0.051),
            (Mat::COLUMN, 0.38),
            (Mat::PIER, 0.3),
            (Mat::IRON, 0.085),
        ] {
            kit.edit(key, false, |m| {
                m.program = Some(Program("built-surface-v1"));
                m.params = vec![("patina", (&patina).into()), ("amount", Param::Number(amount))];
            });
        }
        Arc::new(kit)
    }
}
/// The panes of a screen door are two sheets which both write depth.
#[test]
fn the_sheets_of_a_dark_pane_are_seen_from_one_side() {
    let kit = Surfaces::open();
    for key in [Mat::DARK_GLASS, Mat::TRACK_GLASS] {
        for m in [kit.material(key), kit.vertex_material(key)] {
            assert_eq!((m.side, m.transparent, m.polish), (crate::material::Side::Front, true, 1.), "{}", m.name);
        }
    }
}

#[cfg(test)]
mod daylight {
    use super::*;

    /// 해가 뜨고 지는 때에 저녁이고, 그 앞뒤로 낮과 밤이다. 2026년 서울의 일출은 6월 15일 5시 11분과
    /// 12월 15일 7시 39분, 일몰은 19시 52분과 17시 15분이다.
    #[test]
    fn the_evening_follows_the_sun_over_seoul() {
        use LightMode::{Day, Dusk, Night};
        if WEB_LOOK {
            return;
        }
        // 2026년 6월 15일과 12월 15일 0시(한국 표준시)의 밀리초.
        let (june, december) = (1781449200000., 1797260400000.);
        for (day, hour, minute, mode) in [
            (june, 4, 0, Night),
            (june, 5, 10, Dusk),
            (june, 6, 10, Day),
            (june, 19, 0, Day),
            (june, 19, 50, Dusk),
            (june, 21, 0, Night),
            (december, 6, 30, Night),
            (december, 7, 40, Dusk),
            (december, 12, 0, Day),
            (december, 17, 10, Dusk),
            (december, 18, 10, Night),
        ] {
            let time = day + f64::from(hour * 60 + minute) * 60000.;
            assert_eq!(lighting_mode(None, time), mode, "{day} {hour}:{minute}");
        }
        assert_eq!(lighting_mode(Some(Night), june + 43200000.), Night);
    }

    /// 바깥의 어둠은 낮에 0, 한밤에 1이고 그 사이는 어두워지기만 하며 10초에 100분의 5를 넘게 뛰지 않는다.
    #[test]
    fn darkness_falls_without_a_jump() {
        if WEB_LOOK {
            return;
        }
        // 2026년 3월 20일 0시(한국 표준시)부터 센 초.
        let at = |second: u32| {
            let time = 1773932400000. + f64::from(second) * 1000.;
            by_sun(turning(None, time), lighting_mode(None, time), daylight_left(sun_height(time)), darkness)
        };
        assert!(js::abs(at(43200)) < 1e-9 && js::abs(at(86000) - 1.) < 1e-9);
        for second in (43200..86000).step_by(10) {
            let step = at(second + 10) - at(second);
            assert!((-1e-9..0.05).contains(&step), "{second}: {step}");
        }
    }

    /// 하루에 네 번, 5분에서 6분 남짓만 섞는다. 그 양 끝에서는 섞지 않은 때와 같고, 사이에서 튀지 않는다.
    #[test]
    fn the_light_turns_slowly_and_only_at_the_edges() {
        if WEB_LOOK {
            return;
        }
        let value = |m| match m {
            LightMode::Day => 0.,
            LightMode::Dusk => 1.,
            LightMode::Night => 2.,
        };
        let at = |time: f64| by_light(turning(None, time), lighting_mode(None, time), value);
        // 2026년 3월 20일, 6월 15일, 12월 15일 0시(한국 표준시).
        for midnight in [1773932400000., 1781449200000., 1797260400000.] {
            let (mut runs, mut long, mut last) = (vec![], 0, at(midnight));
            for second in 1..86400 {
                let time = midnight + f64::from(second) * 1000.;
                let now = at(time);
                assert!(js::abs(now - last) < 0.006, "{midnight} {second}: {last} {now}");
                last = now;
                match turning(None, time) {
                    Some(t) => {
                        assert!((0. ..=1.).contains(&t.share));
                        assert!([t.from, t.to].contains(&lighting_mode(None, time)));
                        long += 1;
                    }
                    None if long > 0 => runs.push(std::mem::take(&mut long)),
                    None => {}
                }
            }
            assert_eq!(runs.len(), 4, "{midnight}");
            assert!(runs.iter().all(|s| (290..=380).contains(s)), "{midnight}: {runs:?}");
        }
        // 6월 15일 19시 15분. 고른 빛은 그대로다.
        let dusk = 1781449200000. + (19. * 60. + 15.) * 60000.;
        assert!(turning(None, dusk).is_some());
        assert_eq!(turning(Some(LightMode::Dusk), dusk), None);
    }

    /// 하늘은 0도에서 -12도까지 이어져 어두워지고, 그 밖에서는 `turning`의 낮과 저녁 사이만 남는다. 칸과 등이 바뀌는 때는
    /// 언제나 이 안에 있다.
    #[test]
    fn the_sky_darkens_until_twelve_degrees_below() {
        if WEB_LOOK {
            return;
        }
        let near = |a: f64, b: f64| js::abs(a - b) < 1e-9;
        assert!(near(nightfall(0.), 0.) && near(nightfall(6.), 0.) && near(nightfall(-12.), 1.) && near(nightfall(-40.), 1.));
        // 보이는 하늘의 밝기.
        let sky = |h: f64| mix(1., DARKEST, nightfall(h));
        assert!(js::abs(sky(-6.) - 0.3) < 0.01, "{}", sky(-6.));
        for k in 1..=1200 {
            let (a, b) = (sky(-0.01 * f64::from(k - 1)), sky(-0.01 * f64::from(k)));
            assert!(b <= a && a - b < 0.012 * a, "{k}: {a} {b}");
        }
        for midnight in [1773932400000., 1781449200000., 1797260400000.] {
            let (mut long, mut last) = (0, 0.);
            for second in 0..86400 {
                let time = midnight + f64::from(second) * 1000.;
                let (height, sky, lamps) = (sun_height(time), sky_turn(None, time), turning(None, time));
                match sky {
                    Some(t) if t.to == LightMode::Night => {
                        assert!(height < 0. && height > -12. && near(t.share, nightfall(height)));
                        assert!(last <= 0. || js::abs(t.share - last) < 0.002, "{midnight} {second}");
                        (long, last) = (long + 1, t.share);
                    }
                    _ => {
                        assert_eq!(sky, lamps);
                        assert!(height >= 0. || lighting_mode(None, time) == LightMode::Night);
                        last = 0.;
                    }
                }
            }
            // 저녁과 새벽을 더해 두 시간에서 두 시간 반이다.
            assert!((7000..=9300).contains(&long), "{midnight}: {long}");
        }
        assert_eq!(sky_turn(Some(LightMode::Night), 1781449200000. + 73200e3), None);
    }

    /// 저녁의 색은 밝기를 두고 파래지기만 한다.
    #[test]
    fn the_evening_turns_blue_at_the_same_brightness() {
        let c = blue_hour(0.);
        assert!([c.r, c.g, c.b].iter().all(|v| js::abs(v - 1.) < 1e-9));
        let mut last = 1.;
        for k in 1..=100 {
            let c = blue_hour(0.01 * f64::from(k));
            assert!(js::abs(0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b - 1.) < 0.002, "{k}");
            assert!(c.b / c.r > last && c.b / c.r < last + 0.04, "{k}");
            last = c.b / c.r;
        }
    }

    /// 붉은빛은 위에서 먼저 사라지고, 두 끝에서 이어진다. 안개와 물은 하늘과 함께 파래지되 밝기는 고르게 옮긴다.
    #[test]
    fn the_afterglow_sinks_to_the_horizon() {
        let at = |h: f64| afterglow_lost(nightfall(h));
        assert_eq!(at(0.), [0.; 2]);
        assert!(at(-12.).iter().all(|v| js::abs(v - 1.) < 1e-9));
        assert!(at(-4.)[1] < 0.15 && at(-6.)[0] < 0.1 && at(-6.)[1] > 0.4 && at(-8.)[0] < 0.4 && at(-11.)[0] > 0.9);
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let (dusk, night) = (rgb(0.45, 0.28, 0.25), rgb(0.009, 0.021, 0.045));
        let red = |c: Color| c.r / bright(c);
        let (mut last, mut before) = (at(0.), dusk);
        for k in 1..=1200 {
            let height = -0.01 * f64::from(k);
            let (now, share) = (at(height), nightfall(height));
            assert!((0..2).all(|i| now[i] >= last[i] && now[i] - last[i] < 0.01) && now[1] >= now[0] - 0.001, "{height}: {last:?} {now:?}");
            let c = into_night(dusk, night, share, 1.);
            let mut own = dusk;
            let light = mix(bright(*own.multiply(blue_hour(share))), bright(night), share);
            assert!(js::abs(bright(c) - light) < 0.003 * light, "{height}");
            assert!(red(c) < red(before) + 1e-3 && red(before) - red(c) < 0.03, "{height}: {before:?} {c:?}");
            (last, before) = (now, c);
        }
        assert!([before.r - night.r, before.g - night.g, before.b - night.b].iter().all(|v| js::abs(*v) < 1e-9));
        // 굴속처럼 두 때의 색이 같으면 그대로다.
        assert_eq!(format!("{:?}", into_night(night, night, 0.4, 0.)), format!("{night:?}"));
    }

    /// 낮의 몫은 6.5도에서 -4.5도까지 튀지 않고 줄고, 그 밖에서는 바뀌지 않는다. 낮과 밤의 값에는 닿지 않는다.
    #[test]
    fn the_day_lingers_into_the_evening() {
        if WEB_LOOK {
            return;
        }
        for (height, want) in [(60., 1.), (6.5, 1.), (-4.5, 0.), (-5., 0.), (-40., 0.)] {
            assert!(js::abs(daylight_left(height) - want) < 1e-9, "{height}");
        }
        let mut last = daylight_left(6.5);
        for k in 1..=1100 {
            let now = daylight_left(6.5 - 0.01 * f64::from(k));
            assert!(now <= last && last - now < 0.004, "{k}: {last} {now}");
            last = now;
        }
        assert!(daylight_left(5.) > 0.75 && daylight_left(-3.) < 0.15);
        let value = |m| match m {
            LightMode::Day => 1.,
            LightMode::Dusk => 0.4,
            LightMode::Night => 0.1,
        };
        for (mode, want) in [(LightMode::Day, 1.), (LightMode::Dusk, 0.7), (LightMode::Night, 0.1)] {
            assert!(js::abs(by_sun(None, mode, 0.5, value) - want) < 1e-9, "{mode:?}");
            assert!(js::abs(by_sun(None, mode, 0., value) - value(mode)) < 1e-9, "{mode:?}");
        }
    }
}
