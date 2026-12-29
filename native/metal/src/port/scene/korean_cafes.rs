//! src/scene/korean-cafes.ts
use crate::canvas::{Align, Baseline, Font, Gradient, Ink, Pen, Stack, canvas_map, css, hex};
use crate::geom::*;
use crate::operators;
use crate::js;
use crate::material::{Mat, Material};
use crate::model::Draw;
use crate::scene::evening_glow::{Glow, follow};
use crate::scene::geometry::{Batch, random};
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::shop_map::ShopKind;
use crate::scene::shopfronts::{SHUT, own_material};
use crate::scene::storefronts::glow;
use std::sync::{Arc, LazyLock};

const WHITE: u32 = 0xfdfbf6;
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub width: f64,
    pub name: &'static str,
    pub kind: ShopKind,
    pub floors: Option<f64>,
}
#[derive(Clone, Copy, Debug)]
struct Finish {
    /// Its row of [`FINISHES`], which also chooses the build of the front.
    house: Option<usize>,
    /// The words come from a preset.
    own: bool,
    title: &'static str,
    detail: &'static str,
    badge: &'static str,
    body: u32,
    accent: u32,
    ink: u32,
}

// Lettering drawn locally. Palette, glazing and awning references:
// https://www.speconomy.com/news/articleView.html?idxno=316421
// https://www.foodbank.co.kr/news/articleView.html?idxno=64751
// https://gajaseoul.com/en/store/paris_baguette_gyodaebopjotown
// https://www.mk.co.kr/news/realestate/11354603
// https://kr.pinterest.com/pin/twosome-place-wayfinding-signage--267893877823593859/
// https://www.theventi.co.kr/new2022/store/index.html?page=66
// https://utravel.com.hk/spot/detail/40525/dunkin-donuts
// https://www.segye.com/newsView/20240617508841
// Fourteen made-up houses, each with the finish of a common kind of chain.
// A preset may give one the words of its fascia, small print and badge.
type House = (&'static str, &'static str, &'static str, u32, u32, u32);
#[rustfmt::skip]
const FINISHES: [House; 14] = [
    ("별밭커피", "COFFEE", "★", 0x232a28, 0x00754b, WHITE),
    ("느티커피", "COFFEE", "느", 0x16387a, 0x244880, WHITE),
    ("가득한커피", "BIG SIZE", "가", 0x363636, 0xffce12, WHITE),
    ("골목커피", "COFFEE", "골", 0x302c2c, 0xffba15, 0xffdb67),
    ("두자리카페", "DESSERT", "두", 0x323338, 0xc0282f, WHITE),
    ("동네다방", "COFFEE", "다", 0xffdc2e, 0x132e6f, 0x132e6f),
    ("고운빵집", "BAKERY", "빵", 0x124683, 0x105194, WHITE),
    ("나날빵집", "BAKERY", "나", 0x154c40, 0xba8754, 0xfff9db),
    ("언덕커피", "COFFEE", "언", 0x4a2626, 0xb52738, WHITE),
    ("콩볶는언덕", "ROASTERY", "콩", 0x4a374a, 0x713a80, WHITE),
    ("넉넉한커피", "COFFEE", "넉", 0x622e74, 0x72398b, 0xe8f5ff),
    ("동그란도넛", "DONUTS", "도", 0x473835, 0xea7521, 0xffa443),
    ("찻잎한잔", "TEA", "茶", 0xb51c28, 0xd6212a, WHITE),
    ("큰잔커피", "COFFEE", "큰", 0x333334, 0xb55133, WHITE),
];

fn finish(s: &Site) -> Finish {
    for (house, (name, detail, badge, body, accent, ink)) in FINISHES.into_iter().enumerate() {
        if name == s.name {
            let (words, own) = operators::sign(name);
            let word = |i: usize, plain| if own { words.get(i).copied().unwrap_or("") } else { plain };
            let (title, detail, badge) = (words[0], word(1, detail), word(2, badge));
            return Finish { house: Some(house), own, title, detail, badge, body, accent, ink };
        }
    }
    let bakery = s.kind == ShopKind::Bakery;
    let light = js::to_int32(js::floor(s.x + s.z)) & 1 == 1;
    Finish {
        house: None,
        own: false,
        title: operators::sign(s.name).0[0],
        detail: if bakery { "BAKERY" } else { "COFFEE" },
        badge: if bakery { "B" } else { "C" },
        body: if light { 0xede5d7 } else { 0x303c38 },
        accent: if bakery { 0x9f5436 } else { 0x3b594b },
        ink: if light { 0x302824 } else { WHITE },
    }
}

const LETTERS: Stack = &["Inter Variable", "Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
const SHEET_WIDTH: f64 = 768.;
const SCALE: f64 = 2. / 3.;
const TOP: f64 = 384.;
const ROW: f64 = 96.;
fn graphics(c: &Pen, rows: &[Finish]) {
    let rand = random(9284.);
    let rect = |x: f64, y: f64, w: f64, h: f64, col: Ink| {
        c.set_fill_style(col);
        c.fill_rect(x, y, w, h);
    };
    let dot = |x: f64, y: f64, r: f64, col: Ink| {
        c.set_fill_style(col);
        c.begin_path();
        c.arc(x, y, r, 0., js::PI * 2.);
        c.fill();
    };
    let text = |value: &str, x: f64, y: f64, w: f64, h: f64, color: Ink, weight: u16| {
        c.set_fill_style(color);
        c.set_font(Font::new(LETTERS, weight, h));
        c.set_text_baseline(Baseline::Middle);
        c.set_text_align(Align::Center);
        c.fill_text(value, x, y, w);
    };
    // Back bar, pendant lights, ceiling slats and a wall of cups behind tinted glass.
    let mut glow = Gradient::linear(0., 0., 0., 216.);
    glow.add_color_stop(0., css("#14201d"));
    glow.add_color_stop(0.57, css("#ba7d4a"));
    glow.add_color_stop(1., css("#403325"));
    c.set_fill_style(&glow);
    c.fill_rect(0., 0., 768., 216.);
    for i in (0..24).map(f64::from) {
        rect(32. * i, 0., 7., 52., css("#2b241d70"));
    }
    for i in (0..3).map(f64::from) {
        rect(245. + 94. * i, 57., 91., 60., css("#221f1e"));
        text(["COFFEE", "DRINKS", "DESSERT"][i as usize], 290. + i * 94., 67., 73., 8., css("#f8eace"), 800);
        for j in (0..6).map(f64::from) {
            rect(253. + 94. * i, 76. + j * 6., 20. + rand.next() * 28., 2., css("#fffadcab"));
            rect(315. + 94. * i, 76. + j * 6., 13., 2., css("#fffadcab"));
        }
    }
    for start in [8., 538.] {
        for k in (0..3).map(f64::from) {
            let y = 85. + k * 26.;
            for i in (0..21).map(f64::from) {
                let h = 7. + rand.next() * 13.;
                let x = start + i * 10.6;
                rect(
                    x,
                    y - h,
                    8.,
                    h,
                    [css("#ede4cd"), css("#692f21"), css("#33241f"), css("#cf8b46")][(rand.next() * 4.) as usize],
                );
                rect(x, y - h * 0.64, 8., 3., css("#e7dbbe90"));
            }
            rect(start, y, 222., 5., css("#3c2a21"));
            rect(start, y + 5., 222., 1., css("#ffd990"));
        }
    }
    rect(0., 151., 768., 65., css("#663f29"));
    for i in (0..130).map(f64::from) {
        rect(i * 6., 151., 2., 65., css("#301c1466"));
    }
    rect(0., 149., 768., 3., css("#ffdb86"));
    for i in (0..7).map(f64::from) {
        let x = 55. + i * 111.;
        let y = 25. + rand.next() * 25.;
        rect(x, 0., 2., y, css("#151b1b"));
        c.set_shadow_blur(18.);
        c.set_shadow_color(css("#ffbb46"));
        dot(x, y, 9., css("#fff8d4"));
        c.set_shadow_blur(0.);
        rect(x - 13., y - 9., 26., 10., css("#272524"));
    }
    rect(0., 0., 768., 216., css("#16333e38"));
    for x in [46., 94., 472., 615.] {
        c.begin_path();
        c.move_to(x, 0.);
        c.line_to(x + 36., 0.);
        c.line_to(x - 46., 215.);
        c.line_to(x - 82., 215.);
        c.set_fill_style(css("#d9eafa0b"));
        c.fill();
    }
    // Glass bakery case and two window cards.
    rect(0., 216., 448., 168., css("#4e392b"));
    for j in (0..3).map(f64::from) {
        let y = 263. + j * 53.;
        for i in (0..13).map(f64::from) {
            let x = i * 35. + 16.;
            dot(x, y - 13., 9. + rand.next() * 6., if j == 0. { css("#f7d984") } else { css("#c37c3d") });
            rect(x - 9., y - 17., 16., 3., css("#fff2d788"));
            rect(x - 5., y - 3., 12., 5., css("#fff1d1"));
        }
        rect(0., y + 2., 448., 5., css("#261919"));
        rect(0., y + 7., 448., 3., css("#ffd791"));
    }
    for i in [0., 1.] {
        let x = 448. + 160. * i;
        let bread = i != 0.;
        rect(x, 216., 160., 168., if bread { css("#f6dfb3") } else { css("#1c594a") });
        text(
            if bread { "FRESH BREAD" } else { "ICED LATTE" },
            x + 80.,
            245.,
            136.,
            19.,
            if bread { css("#553225") } else { css("#ffffda") },
            800,
        );
        if bread {
            for k in (0..5).map(f64::from) {
                dot(
                    x + 37. + k * 20.,
                    322. - js::sin(k * js::PI / 4.) * 16.,
                    19.,
                    if k % 2. != 0. { css("#b15f30") } else { css("#cf8445") },
                );
            }
        } else {
            rect(x + 52., 279., 56., 77., css("#ddb47b"));
            rect(x + 52., 279., 56., 20., css("#6e3d23"));
            rect(x + 46., 275., 68., 8., css("#f5efda"));
            rect(x + 63., 262., 5., 27., css("#fffbe1"));
            dot(x + 80., 322., 16., css("#194534"));
        }
    }
    for (i, f) in rows.iter().enumerate() {
        let t = TOP + i as f64 * ROW;
        let house = f.house.filter(|_| f.own);
        let star = house == Some(0);
        let ink = hex(f.ink);
        let accent = hex(f.accent);
        rect(0., t, 672., ROW, hex(f.body));
        c.set_shadow_color(css("#0009"));
        c.set_shadow_blur(5.);
        c.set_shadow_offset_y(4.);
        let words: Vec<&str> = f.title.split(' ').collect();
        if let (Some(2), [one, two, three]) = (house, &words[..]) {
            text(one, 141., t + 42., 210., 59., ink, 900);
            text(two, 325., t + 42., 131., 48., accent, 920);
            text(three, 522., t + 42., 246., 59., ink, 900);
        } else if let (Some(11), [one, two]) = (house, &words[..]) {
            text(one, 195., t + 52., 269., 59., ink, 890);
            text(two, 477., t + 52., 274., 59., css("#ff6db4"), 890);
        } else if house == Some(4) {
            let spaced: Vec<String> = words.iter().map(|w| w.chars().map(String::from).collect::<Vec<_>>().join(" ")).collect();
            text(&spaced.join("  "), 264., t + 49., 449., 43., ink, 650);
        } else {
            text(
                f.title,
                if !f.detail.is_empty() { 267. } else { 336. },
                t + 51.,
                if !f.detail.is_empty() { 458. } else { 526. },
                if star { 68. } else { 56. },
                ink,
                if star { 920 } else { 780 },
            );
        }
        c.set_shadow_blur(0.);
        c.set_shadow_offset_y(0.);
        if house == Some(2) {
            text(f.detail, 341., t + 79., 235., 15., ink, 620);
        } else if !f.detail.is_empty() {
            text(f.detail, 561., t + 53., 108., 18., ink, 620);
        }
        rect(672., t, 96., ROW, accent);
        dot(720., t + 48., 44., accent);
        dot(720., t + 48., 40., css("#ffffee"));
        dot(720., t + 48., 37., accent);
        if star {
            text("★", 720., t + 23., 25., 18., css("#fff"), 900);
            dot(720., t + 46., 12., css("#fff"));
            c.set_stroke_style(css("#fff"));
            c.set_line_width(3.);
            for side in [-1., 1.] {
                for k in (0..3).map(f64::from) {
                    let x = 720. + side * (13. + 5. * k);
                    c.begin_path();
                    c.move_to(x, t + 33.);
                    c.bezier_curve_to(x + side * 10., t + 46., x - side * 5., t + 52., x + side * 1.5, t + 68. - k * 2.);
                    c.stroke();
                }
            }
            rect(711., t + 62., 18., 3., css("#fff"));
            rect(710., t + 70., 20., 3., css("#fff"));
        } else {
            text(f.badge, 720., t + 49., 68., 49., if f.accent == 0xffce12 { css("#342821") } else { css("#ffffec") }, 800);
        }
    }
}
static BLADE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 24.]).bound()));
static PLANE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[]).bound()));

// One dynamically sized atlas and one extra draw per occupied city batch.
// OSM observations identify tenants only. Floor heights, displays and shop
// depth are estimates constrained by the host building and passing traffic.
#[derive(Default)]
pub struct CafeFronts {
    rows: Vec<Finish>,
    geometry: Geometry,
    /// V in pixels of the sheet, whose height is known at the end.
    v: Vec<f64>,
    /// 영업이 끝난 카페의 면과 그 `v`. 같은 그림을 어둡게 그린다.
    dark: (Geometry, Vec<f64>),
    mode: Option<LightMode>,
}
/// 칸마다 제 것인 그림의 이름. 뒤에 그림의 번호가 붙는다.
pub(super) const SHEET: &str = "Korean café signs and interiors";
/// 영업이 끝난 카페의 유리 안이 간판보다 어두운 정도. 추정이다.
const INSIDE: f64 = 0.35;
/// 영업이 끝난 카페. 낮에는 연 카페와 같고, 밤에는 거리의 빛에 겨우 보인다. 추정이다.
pub(super) fn shut_cafe_light(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 0.06,
        LightMode::Dusk => 0.22,
        LightMode::Day => cafe_light(mode),
    }
}
/// How bright the signs and the rooms behind the glass are.
pub(super) fn cafe_light(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 1.49,
        LightMode::Dusk => 1.15,
        LightMode::Day => 0.86,
    }
}
/// 문 앞 바닥의 불빛. 낮에는 없다.
pub(super) fn cafe_pool(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 0.28,
        LightMode::Dusk => 0.12,
        LightMode::Day => 0.,
    }
}
impl CafeFronts {
    pub fn add(&mut self, b: &Batch, s: &Site, ceiling: f64, land: &dyn Land, mode: LightMode, open: bool) -> bool {
        let Site { x, z, width: w, angle, .. } = *s;
        let dx = js::cos(angle);
        let dz = js::sin(angle);
        if s.name.is_empty() || w < 4.6 || land.water(x, z) || land.on_track(x, z, w + 1., 4., angle) {
            return false;
        }
        let ax = |u: f64, v: f64| x + dx * u - dz * v;
        let az = |u: f64, v: f64| z + dz * u + dx * v;
        let mut grades = vec![];
        for u in [-w * 0.5, 0., w * 0.5] {
            if b.on_street(ax(u, 1.86), az(u, 1.86), 0.12) {
                return false;
            }
            for v in [0., 1.86] {
                grades.push(pavement(land, ax(u, v), az(u, v)));
            }
        }
        let high = js::max_of(grades.iter().copied());
        let low = js::min_of(grades);
        let y = high + 0.11;
        let h = js::min(ceiling - y, if (s.floors.unwrap_or(1.)) > 1. { 3.8 } else { 4.1 });
        if high - low > 0.58 || h < 2.8 {
            return false;
        }
        let f = finish(s);
        let star = f.house == Some(0);
        let bread = s.kind == ShopKind::Bakery || matches!(f.house, Some(6 | 7));
        let takeout = matches!(f.house, Some(2 | 3 | 5 | 10));
        let half = w / 2.;
        let band = js::max(0.68, js::min(1., h * 0.227));
        let lintel = h - band;
        let door_side = if js::to_int32(js::floor(x + z)) & 1 != 0 { 1. } else { -1. };
        let door = w * door_side * (if takeout { 0.225 } else { 0.156 });
        let opening = if takeout { 1.09 } else { 1.56 };
        let frame = if star {
            0x212525
        } else if bread {
            f.body
        } else {
            0x343638
        };
        let i = self.rows.iter().position(|r| r.title == f.title && r.body == f.body).unwrap_or_else(|| {
            self.rows.push(f);
            self.rows.len() - 1
        });
        let strip = TOP + i as f64 * ROW;
        let box_ = |key: Mat, u: f64, v: f64, t: f64, width: f64, depth: f64, height: f64, color: u32| {
            b.block(key, ax(u, v), y + t, az(u, v), width, height, depth, color, -angle)
        };
        let (sheet, rows) = if open { (&mut self.geometry, &mut self.v) } else { (&mut self.dark.0, &mut self.dark.1) };
        let mut panel = |u: f64,
                         v: f64,
                         t: f64,
                         width: f64,
                         height: f64,
                         [sx, sy, sw, sh]: [f64; 4],
                         brightness: f64,
                         turn: f64,
                         round: bool| {
            let Geometry { vertices, indices, .. } = &mut *sheet;
            let start = vertices.len() as u32;
            let e = js::cos(angle + turn);
            let g = js::sin(angle + turn);
            let mut vertex = |a: f64, q: f64| {
                let at = [ax(u, v) + e * width * a, y + t + height * q, az(u, v) + g * width * a];
                vertices
                    .push(Vertex::at(at, [(sx + sw * 0.5 + a * (sw - 3.)) / SHEET_WIDTH, 0.]).with_color([brightness; 3]));
                rows.push(sy + sh * 0.5 - q * (sh - 3.));
            };
            if round {
                vertex(0., 0.);
                for j in 0..24 {
                    let r = j as f64 * js::PI / 12.;
                    vertex(0.5 * js::cos(r), 0.5 * js::sin(r));
                    indices.extend([start, start + j + 1, start + 1 + (j + 1) % 24]);
                }
            } else {
                vertex(-0.5, -0.5);
                vertex(0.5, -0.5);
                vertex(-0.5, 0.5);
                vertex(0.5, 0.5);
                indices.extend([start, start + 1, start + 2, start + 1, start + 3, start + 2]);
            }
        };
        // 때마다의 밝기는 재질이 갖고, 정점에는 면마다의 차이만 남긴다.
        let light = 1.;
        let inside = if open { 1. } else { INSIDE };
        let lamp = if open { Mat::LIGHT } else { Mat::PAINT };
        self.mode = Some(mode);
        let depth = y - low + 0.1;
        box_(Mat::BASE, 0., 0.734, -depth * 0.5, w, 1.476, depth, 0x98978e);
        box_(Mat::BASE, 0., 0.5, 0.035, w, 1., 0.07, 0xbeb1a2);
        if star || bread {
            let divider = if star { 0.32 } else { 0.62 };
            let bar = divider * w;
            let display = w - bar;
            panel(
                -display * 0.5,
                0.048,
                lintel * 0.5,
                bar,
                lintel,
                if star { [242., 2., 285., 212.] } else { [0., 4., 524., 209.] },
                light * inside * 0.87,
                0.,
                false,
            );
            panel(
                bar * 0.5,
                0.048,
                lintel * 0.5,
                display,
                lintel,
                [530., 1., 234., 213.],
                light * inside * (if star { 0.61 } else { 1. }),
                0.,
                false,
            );
            box_(Mat::BASE, bar - half, 0.105, lintel * 0.5, 0.129, 0.21, lintel, frame);
        } else {
            panel(
                0.,
                0.048,
                lintel * 0.5,
                w - 0.14,
                lintel,
                if takeout { [161., 37., 437., 178.] } else { [0., 0., 768., 216.] },
                light * inside * 0.94,
                0.,
                false,
            );
        }
        for side in [-1., 1.] {
            let edge = door + side * opening * 0.5;
            let span = half - side * edge - 0.18;
            let mid = edge + side * span * 0.5;
            box_(Mat::BASE, side * (half - 0.09), 0.49, lintel * 0.5, 0.18, 0.98, lintel, frame);
            box_(Mat::BASE, edge, 0.884, lintel * 0.5, 0.07, 0.116, lintel, frame);
            let panes = js::ceil(span / (if star { 1.7 } else { 1.36 }));
            for j in (1..js::ceil(panes) as i32).map(f64::from) {
                box_(Mat::BASE, edge + side * j * span / panes, 0.9, lintel * 0.5, 0.055, 0.093, lintel, frame);
            }
            let counter = takeout && side != door_side;
            if counter || bread {
                box_(Mat::BASE, mid, 0.49, 0.46, span - 0.08, 0.6, 0.92, if counter { f.accent } else { 0xb47747 });
                if bread {
                    panel(mid, 0.799, 0.62, span - 0.12, 0.92, [0., 216., 448., 168.], light * inside, 0., false);
                }
                box_(Mat::PAINT, mid, 0.63, 0.95, span - 0.05, 0.78, 0.066, 0xaa8963);
                if counter {
                    box_(Mat::BASE, edge + side * 0.5, 0.82, 1.237, 0.308, 0.161, 0.497, frame);
                    box_(lamp, edge + side * 0.5, 0.908, 1.278, 0.253, 0.018, 0.312, 0xfff9cf);
                }
            } else if span > 1. {
                box_(Mat::BASE, mid, 0.574, 0.76, span - 0.14, 0.41, 0.086, 0x926340);
                for o in [-1., 1.] {
                    box_(Mat::BASE, mid + o * span * 0.32, 0.55, 0.39, 0.061, 0.08, 0.74, frame);
                    box_(Mat::BASE, mid + o * span * 0.29, 0.792, 0.52, 0.394, 0.108, 0.52, 0x5e412b);
                }
            }
            let pane_h = if counter { 0.81 } else { lintel };
            box_(Mat::GLASS, mid, 0.863, lintel - pane_h * 0.5, span, 0.015, pane_h, if star { 0x60939b } else { 0x9bbcc7 });
            box_(Mat::PAINT, mid, 0.937, if counter { 0.92 } else { 0.128 }, span, 0.12, 0.147, frame);
            box_(Mat::BASE, mid, 0.923, lintel - 0.35, span, 0.08, 0.054, frame);
            if side == door_side && span > 0.85 {
                panel(
                    mid,
                    0.963,
                    if star { 1.44 } else { 1.12 },
                    0.735,
                    0.79,
                    [if bread || f.house == Some(4) { 608. } else { 448. }, 216., 160., 168.],
                    light * 0.91,
                    0.,
                    false,
                );
            }
            box_(Mat::STEEL, door + side * 0.116, 0.893, 1.08, 0.032, 0.052, 0.672, 0xd4d1c8);
            box_(Mat::PAINT, door + side * opening * 0.244, 0.838, 1.34, opening * 0.41, 0.019, 0.046, f.accent);
        }
        box_(Mat::GLASS, door, 0.791, lintel * 0.5, opening - 0.045, 0.022, lintel, 0x98b7b8);
        box_(Mat::BASE, door, 0.817, lintel * 0.5, 0.052, 0.082, lintel, frame);
        box_(Mat::BASE, door, 0.821, 0.106, opening, 0.077, 0.128, frame);
        box_(Mat::BASE, 0., 0.54, h - band * 0.5, w, 1.08, band, f.body);
        // Keep the aspect of the wordmark on a wide bay. Carry the blank
        // painted ends out to the edge, using the same illuminated surface.
        let lettering = js::min(w - 0.04, band * (if star { 8.7 } else { 9.62 }));
        let margin = (w - 0.04 - lettering) * 0.5;
        panel(0., 1.092, h - band * 0.5, lettering, band - 0.03, [0., strip, 672., ROW], light, 0., false);
        if margin > 0.003 {
            for side in [-1., 1.] {
                panel(
                    side * (lettering + margin) * 0.5,
                    1.092,
                    h - band * 0.5,
                    margin,
                    band - 0.03,
                    [3., strip, 8., ROW],
                    light,
                    0.,
                    false,
                );
            }
        }
        box_(Mat::PAINT, 0., 1.096, h - 0.025, w, 0.08, 0.049, frame);
        if star {
            box_(Mat::STEEL, 0., 1.04, lintel - 0.043, w, 0.47, 0.089, frame);
            for o in [-1., 0., 1.] {
                let u = -door_side * w * (0.21 + o * 0.14);
                box_(Mat::BASE, u, 0.492, lintel - 0.34, 0.019, 0.019, 0.67, frame);
                box_(Mat::PAINT, u, 0.492, lintel - 0.71, 0.24, 0.236, 0.15, 0xb28347);
                box_(lamp, u, 0.492, lintel - 0.786, 0.212, 0.203, 0.023, 0xffd9a3);
            }
            // A separate disk on the glass reads from the train when the blade
            // is nearly edge-on. Keep it clear of the entrance and window card.
            let emblem = js::min(0.64, band * 0.77);
            panel(-door_side * w * 0.33, 0.963, lintel - 0.74, emblem, emblem, [672., strip, 96., ROW], light, 0., true);
        } else {
            let count = if f.house == Some(4) { 3. } else { 1. };
            for j in (0..count as i32).map(f64::from) {
                let u = w * ((j + 0.5) / count - 0.5);
                box_(Mat::BASE, u, 1.216, lintel - 0.038, w / count - 0.11, 0.52, 0.111, f.accent);
                box_(Mat::BASE, u, 1.452, lintel - 0.168, w / count - 0.11, 0.055, 0.164, f.accent);
            }
        }
        box_(lamp, 0., 1.153, lintel - 0.105, w - 0.32, 0.062, 0.021, 0xffe3ae);
        let sign = -door_side * (half - 0.29);
        let elevation = h - band * 0.51;
        let radius = js::min(0.347, band * 0.43);
        box_(Mat::STEEL, sign, 1.227, elevation, 0.083, 0.31, 0.125, frame);
        let mut matrix = *Matrix4::new().make_rotation_y(-angle).multiply(*Matrix4::new().make_rotation_z(js::PI / 2.));
        matrix.scale(v3(radius * 2., 0.13, radius * 2.)).set_position(ax(sign, 1.49), y + elevation, az(sign, 1.49));
        b.add(&BLADE, Mat::BASE, &matrix, f.accent);
        for side in [-1., 1.] {
            panel(
                sign + 0.069 * side,
                1.49,
                elevation,
                radius * 1.98,
                radius * 1.98,
                [672., strip, 96., ROW],
                light,
                -side * js::PI * 0.5,
                true,
            );
        }
        if open && mode != LightMode::Day && b.kit.has(Mat::SHADOW) {
            let name = if mode == LightMode::Night { "Cafe glow night" } else { "Cafe glow dusk" };
            let key = glow(&b.kit, name, cafe_pool(mode), Glow::CafePool);
            let grade = |u: f64, v: f64| pavement(land, ax(u, v), az(u, v));
            let floor = *Matrix4::new().set([
                dx * w,
                dz * 4.,
                0.,
                ax(0., 1.62),
                grade(half, 1.62) - grade(-half, 1.62),
                grade(0., -0.38) - grade(0., 3.62),
                1.,
                grade(0., 1.62) + 0.045,
                dz * w,
                -dx * 4.,
                0.,
                az(0., 1.62),
                0.,
                0.,
                0.,
                1.,
            ]);
            b.add(&PLANE, key, &floor, 0xffcc84);
        }
        true
    }
    fn height(&self) -> f64 {
        TOP + self.rows.len() as f64 * ROW
    }
    fn draw(&self, c: &Pen) {
        c.scale(SCALE, SCALE);
        graphics(c, &self.rows);
    }
    pub fn finish(&mut self, b: &Batch) {
        if self.rows.is_empty() {
            return;
        }
        let height = self.height();
        // The 448 × 64 wordmark remains sharp even at the nearest curb while
        // keeping a one-tenant tile to 512 × 320 pixels, including the interior.
        let map = Arc::new(canvas_map(SHEET_WIDTH * SCALE, height * SCALE, |c, _, _| self.draw(c)));
        let lit = (std::mem::take(&mut self.geometry), std::mem::take(&mut self.v));
        for ((mut g, rows), open) in [(lit, true), (std::mem::take(&mut self.dark), false)] {
            if g.vertices.is_empty() {
                continue;
            }
            g.has = Has { uv: true, color: true, normal: false };
            for (vertex, v) in g.vertices.iter_mut().zip(rows) {
                vertex.uv[1] = (1. - v / height) as f32;
            }
            // 이름이 빈 재질은 없는 것으로 쳐서 `follow`가 잊는다.
            let (tail, glow) = if open { ("", Glow::Cafe) } else { (SHUT, Glow::ShutCafe) };
            let light = self.mode.map_or(1., if open { cafe_light } else { shut_cafe_light });
            let look = Material { name: SHEET.into(), map: Some(map.clone()), color: rgb(light, light, light), vertex_colors: true, ..Material::basic() };
            let key = own_material(b, &format!("{SHEET} {}{tail}", map.id), look);
            follow(&b.kit, key, glow);
            b.push(Draw::new(g.bound(), key));
        }
        self.rows.clear();
    }
}
#[cfg(test)]
impl CafeFronts {
}
