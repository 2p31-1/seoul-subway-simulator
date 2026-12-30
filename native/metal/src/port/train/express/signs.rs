//! 문 옆 표시기의 열차 번호와 행선. 모형은 차종마다 하나를 나누어 쓰고, 이 판의 재질만 열차마다 다르다.
//!
//! 고속열차 번호는 다섯 자리다(서울역의 제133열차 00133, 부산역의 제158열차 00158, 산천 00810, 이음 00703, 청룡 09017).
//! ITX-마음은 호차 아래에 네 자리 번호와 영문 종착지를 표시한다.
//! KTX의 한 판은 번호, 한글 행선, 영문 행선을 바꾸어 가며 보인다(서울역 사진 셋: 00133, 부산, BUSAN).
//! 산천의 한 판도 한글과 영문을 바꾼다(00810 서울, Seoul). 넘기는 차례와 사이는 확인하지 못해 한 장에 멈추어 두었다.
//! KTX는 홀수 호차에 번호, 짝수 호차에 행선을 적는다(추정). SRT 도장의 판과 ITX-새마을의 글자색도 추정이다.
use super::*;
use crate::seoul::intercity_schedule::Row;
use crate::texture::Texture;

mod maeum_board;

pub(super) const SIGN: Mat = mat("express door sign");
pub(super) const MAEUM: Mat = mat("maeum door sign");
const DARK: Mat = mat("express door sign dark");
/// KTX의 두 장. 앞이 번호, 뒤가 행선이다.
pub(super) const PAGES: [Rect; 2] = [[0., 0., 1., 79.5 / 160.], [0., 0.5, 1., 79.5 / 160.]];

/// 표시기의 배열. 판 전체의 자리로 그리되, 차마다 다른 호차의 칸은 비워 두고 공용 글자 그림에서 읽는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    Ktx,
    Emu,
    Sancheon,
    Itx,
}
/// ITX의 판은 공용 그림에서 205x80이다.
const ITX: f64 = 256. / 205.;
impl Face {
    fn of(kind: IntercityKind) -> Option<Self> {
        match kind {
            IntercityKind::Ktx => Some(Self::Ktx),
            IntercityKind::Eum | IntercityKind::Cheongryong => Some(Self::Emu),
            IntercityKind::Sancheon | IntercityKind::Srt => Some(Self::Sancheon),
            IntercityKind::Itx => Some(Self::Itx),
            // 무궁화호는 끼우는 행선표이고, 청춘의 판은 호차만 보인다. 마음은 세 줄짜리 전용 판이다.
            IntercityKind::Mugunghwa | IntercityKind::Cheongchun | IntercityKind::Maeum => None,
        }
    }
    const fn size(self) -> [f64; 2] {
        match self {
            Self::Ktx => [256., 160.],
            Self::Emu => [256., 124.],
            Self::Sancheon => [256., 112.],
            Self::Itx => [256., 100.],
        }
    }
    /// 호차 칸의 오른쪽 끝과 아래쪽 끝.
    const fn cut(self) -> [f64; 2] {
        match self {
            Self::Ktx => [0., 0.],
            Self::Emu => [125., 60.],
            Self::Sancheon => [150., 58.],
            Self::Itx => [106. * ITX, 40. * ITX],
        }
    }
    const fn glow(self) -> f64 {
        match self {
            Self::Ktx | Self::Sancheon => 1.6,
            Self::Emu => 1.25,
            Self::Itx => 1.4,
        }
    }
    /// 판에서 호차 칸의 자리(판의 크기에 대한 비율).
    pub const fn lead(self) -> Rect {
        let ([w, h], [x, y]) = (self.size(), self.cut());
        [0., 0., x / w, y / h]
    }
    /// 열차마다 다른 두 칸: 윗줄의 번호와 아랫줄의 행선.
    pub const fn cells(self) -> [Rect; 2] {
        let [_, _, x, y] = self.lead();
        [[x, 0., 1. - x, y], [0., y, 1., 1. - y]]
    }
}
/// `wide`x`tall` m인 판의 한 칸을 붙일 자리: 판의 가운데에서 읽는 쪽과 위로 간 거리, 너비와 높이.
pub(super) fn place([x, y, w, h]: Rect, [wide, tall]: [f64; 2]) -> Rect {
    [(x + w / 2. - 0.5) * wide, (0.5 - y - h / 2.) * tall, w * wide, h * tall]
}
/// 판이 큰 그림의 `whole`에 있을 때 그 칸의 자리.
pub(super) fn within(whole: Rect, part: Rect) -> Rect {
    [whole[0] + part[0] * whole[2], whole[1] + part[1] * whole[3], part[2] * whole[2], part[3] * whole[3]]
}

/// 판에 적는 글.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub number: String,
    /// 종착역을 모르면 비워 둔다.
    pub goal: String,
}
impl Words {
    pub fn new(number: &str, goal: Option<&str>) -> Self {
        let goal = match goal {
            Some("서울역") => "서울",
            Some(name) => name,
            None => "",
        };
        // 두 글자는 띄어 적는다(부 산, 행 신, 서 울).
        let spaced = goal.chars().count() == 2;
        let goal = if spaced { goal.chars().map(String::from).collect::<Vec<_>>().join(" ") } else { goal.into() };
        Self { number: format!("{number:0>5}"), goal }
    }
}
/// `lit`이면 스스로 빛나는 글자만 남긴다.
fn paint(face: Face, words: &Words, lit: bool) -> Texture {
    let [w, h] = face.size();
    canvas_map(w, h, |c, w, h| {
        c.clear_rect(0., 0., w, h);
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let block = |tint: u32, x: f64, y: f64, w: f64, h: f64| {
            c.set_fill_style(hex(tint));
            c.fill_rect(x, y, w, h);
        };
        let write = |s: &str, [x, y]: [f64; 2], size: f64, weight: u16, most: f64, tint: u32| {
            c.set_fill_style(hex(tint));
            c.set_font(Font::new(LETTERS, weight, size));
            c.fill_text(s, x, y, Some(most));
        };
        // 점 사이의 어두운 눈금
        let grid = |tint: u32, [x, y]: [f64; 2], [wide, tall]: [f64; 2], step: f64, line: f64| {
            for i in 0..(wide / step).round() as usize {
                block(tint, x + step * i as f64, y, line, tall);
            }
            for i in 0..(tall / step).round() as usize {
                block(tint, x, y + step * i as f64, wide, line);
            }
        };
        if lit {
            block(0x000000, 0., 0., w, h);
        }
        match face {
            Face::Ktx => {
                let k = 256. / 412.;
                for (y, s) in [(0., &words.number), (80., &words.goal)] {
                    if !lit {
                        for (tint, d, r) in [(0x15161a, 0., 26.), (0x2c2728, 14., 16.)] {
                            c.set_fill_style(hex(tint));
                            c.begin_path();
                            c.round_rect(d * k, y + d * k, (412. - 2. * d) * k, (128. - 2. * d) * k, r * k);
                            c.fill();
                        }
                    }
                    write(s, [128., y + 66. * k], 78. * k, 600, 372. * k, if lit { 0xff3a52 } else { 0xff4038 });
                    grid(0x201c1e, [14. * k, y + 14. * k], [384. * k, 100. * k], 6. * k, 1.6 * k);
                }
            }
            Face::Emu => {
                block(0x0c0d0e, 0., 0., w, h);
                write(&words.number, [189., 34.], 42., 700, 122., 0xffb43a);
                write(&words.goal, [128., 88.], 50., 700, 240., 0xff5038);
                grid(0x0c0d0e, [0., 0.], [w, h], 5., 1.1);
            }
            Face::Sancheon => {
                if !lit {
                    block(0x0b0c0e, 0., 0., w, h);
                    block(0x1d1d18, 12., 10., 232., 92.);
                }
                write(&words.number, [197., 34.], 38., 700, 90., 0xff8a2a);
                write(&words.goal, [128., 79.], 40., 700, 224., 0xff3a34);
                grid(if lit { 0x000000 } else { 0x12120f }, [12., 10.], [232., 92.], 4., 1.2);
            }
            Face::Itx => {
                if !lit {
                    block(0x171513, 2. * ITX, 2. * ITX, 201. * ITX, 76. * ITX);
                }
                write(&words.number, [152.5 * ITX, 23. * ITX], 27. * ITX, 700, 88. * ITX, 0xffb02a);
                write(&words.goal, [102.5 * ITX, 58.5 * ITX], 30. * ITX, 700, 186. * ITX, 0xff4a3a);
                grid(if lit { 0x000000 } else { 0x080d10 }, [6. * ITX, 5. * ITX], [193. * ITX, 70. * ITX], 5. * ITX, 0.85 * ITX);
            }
        }
    })
}
fn plate(map: Arc<Texture>, light: Arc<Texture>, glow: f64) -> Material {
    Material {
        map: Some(map),
        emissive: color(0xffffff),
        emissive_intensity: glow,
        emissive_map: Some(light),
        transparent: true,
        depth_write: false,
        roughness: 0.4,
        polygon_offset: Some([-1., -2.]),
        ..Material::standard()
    }
}
fn written(face: Face, words: &Words) -> Material {
    let map = Arc::new(paint(face, words, false));
    // 이음과 청룡의 판은 바탕이 어두워 두 그림이 같다.
    let light = if face == Face::Emu { map.clone() } else { Arc::new(paint(face, words, true)) };
    plate(map, light, face.glow())
}
/// 운행이 정해지기 전의 꺼진 판. 공용 모형은 이 재질을 가리킨다.
pub(super) fn furnish(kit: &Surfaces) {
    if kit.has(SIGN) {
        return;
    }
    let blank = Arc::new(canvas_map(8., 8., |c, w, h| {
        c.set_fill_style(hex(0x0c0d0e));
        c.fill_rect(0., 0., w, h);
    }));
    let blank = plate(blank.clone(), blank, 1.25);
    kit.set("maeum door sign", Material { side: Side::Double, emissive: color(0x000000), ..blank.clone() });
    kit.set("express door sign dark", Material { emissive: color(0x000000), ..blank.clone() });
    kit.set("express door sign", blank);
}
/// 판을 단계의 목록마다 단다. 꼭짓점은 함께 쓴다.
pub(super) fn fit<const N: usize>(model: &mut Model, lists: [&mut Vec<usize>; N], cards: CoachMesh, node: usize, on: bool) {
    let shape = Arc::new(cards.take().body);
    for list in lists {
        let mut draw = Draw::new(Shape::Coach(shape.clone()), if on { SIGN } else { DARK });
        (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
        list.push(model.push(draw));
    }
}

/// 한 열차의 표시기.
pub struct Live {
    key: Mat,
    pub words: Words,
}
impl Live {
    /// 시각표의 한 운행을 그대로 받는다. 상대 진행 방향이나 지금 지나고 있는 역으로 행선을 정하지 않는다.
    pub fn for_service(
        kit: &Surfaces,
        name: &str,
        model: &mut Model,
        kind: IntercityKind,
        service: Option<(&str, Option<&str>)>,
    ) -> Option<Self> {
        if kind == IntercityKind::Maeum {
            let words = maeum_board::words(service?)?;
            return Self::bind(kit, name, model, MAEUM, words, maeum_board::written);
        }
        let words = service.map_or_else(Words::default, |(number, end)| Words::new(number, end));
        Self::new(kit, name, model, kind, words)
    }
    /// 표시기가 있는 차종이면 그 판에 제 재질을 준다. 모양은 다른 열차와 함께 쓴다.
    pub fn new(kit: &Surfaces, name: &str, model: &mut Model, kind: IntercityKind, words: Words) -> Option<Self> {
        let face = Face::of(kind)?;
        Self::bind(kit, name, model, SIGN, words, |w| written(face, w))
    }
    fn bind(kit: &Surfaces, name: &str, model: &mut Model, blank: Mat, words: Words, paint: impl FnOnce(&Words) -> Material) -> Option<Self> {
        let mut boards = model.draws.iter_mut().filter(|d| d.material == blank).peekable();
        boards.peek()?;
        let key = kit.set(&format!("express door sign {name}"), paint(&words));
        kit.own_sign(key);
        boards.for_each(|d| d.material = key);
        Some(Self { key, words })
    }
    pub fn remove(self, kit: &Surfaces) {
        kit.drop_sign(self.key);
    }
}
/// 달리는 열차가 없는 개발용 그림에 그 열차의 번호와 행선을 띄운다.
pub(super) fn preview(kit: &Surfaces, row: &Row) {
    let face = match row.type_ {
        "KTX" => Face::Ktx,
        "KTX-이음" | "KTX-청룡" => Face::Emu,
        "KTX-산천" => Face::Sancheon,
        "ITX-새마을" => Face::Itx,
        _ => return,
    };
    kit.set("express door sign", written(face, &Words::new(row.number, row.terminus())));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texture::Image;
    use std::collections::HashSet;

    const KINDS: [(IntercityKind, usize); 6] = [
        (IntercityKind::Ktx, 18),
        (IntercityKind::Sancheon, 8),
        (IntercityKind::Srt, 8),
        (IntercityKind::Eum, 12),
        (IntercityKind::Cheongryong, 16),
        (IntercityKind::Itx, 6),
    ];
    #[test]
    fn numbers_have_five_digits_and_short_names_are_spaced() {
        for (number, goal, shown) in [
            ("31", Some("부산"), ["00031", "부 산"]),
            ("869", Some("강릉"), ["00869", "강 릉"]),
            ("429", Some("광주송정"), ["00429", "광주송정"]),
            ("810", Some("서울역"), ["00810", "서 울"]),
            ("1001", Some("동대구"), ["01001", "동대구"]),
            ("161", None, ["00161", ""]),
        ] {
            let words = Words::new(number, goal);
            assert_eq!([&*words.number, &*words.goal], shown);
        }
    }
    #[test]
    fn the_cells_cover_the_board_once() {
        for face in [Face::Emu, Face::Sancheon, Face::Itx] {
            let [a, b] = face.cells();
            let all = [face.lead(), a, b];
            assert!((all.iter().map(|r| r[2] * r[3]).sum::<f64>() - 1.).abs() < 1e-9);
            // 나눈 칸을 다시 모으면 판의 네 변에 닿는다.
            let spots = all.map(|r| place(r, [2., 1.]));
            let edge = |f: &dyn Fn(&Rect) -> f64| spots.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
            assert!((edge(&|r| r[0] + r[2] / 2.) - 1.).abs() < 1e-9 && (edge(&|r| r[2] / 2. - r[0]) - 1.).abs() < 1e-9);
            assert!((edge(&|r| r[1] + r[3] / 2.) - 0.5).abs() < 1e-9 && (edge(&|r| r[3] / 2. - r[1]) - 0.5).abs() < 1e-9);
        }
    }
    /// 두 열차가 같은 모형을 나누어 쓰면서 판의 글만 다르다.
    #[test]
    fn each_train_has_a_board_of_its_own() {
        let kit = Surfaces::default();
        for (kind, boards) in KINDS {
            let set = make_detail(&kit, kind).unwrap();
            assert_eq!(set.model.draws.iter().filter(|d| d.material == SIGN).count(), boards, "{kind:?}");
            let [mut one, mut two] = [set.model.clone(), set.model.clone()];
            let a = Live::new(&kit, "1", &mut one, kind, Words::new("31", Some("부산"))).unwrap();
            let b = Live::new(&kit, "2", &mut two, kind, Words::new("33", Some("부산"))).unwrap();
            for ((plain, one), two) in set.model.draws.iter().zip(&one.draws).zip(&two.draws) {
                let at = |shape: &Shape| match shape {
                    Shape::Coach(g) => Arc::as_ptr(g).cast::<u8>(),
                    Shape::Standard(g) => Arc::as_ptr(g).cast::<u8>(),
                };
                assert!(at(&plain.shape) == at(&one.shape) && at(&plain.shape) == at(&two.shape));
                let own = if plain.material == SIGN { [a.key, b.key] } else { [plain.material; 2] };
                assert_eq!([one.material, two.material], own);
            }
            let light = |key: Mat| {
                let map = kit.material(key).emissive_map.clone().unwrap();
                let Image::Canvas(c) = &map.image else { panic!() };
                c.pixels().unwrap()
            };
            assert!(light(a.key) != light(b.key), "{kind:?}");
            let keys = [a.key, b.key];
            a.remove(&kit);
            assert!(!kit.has(keys[0]) && kit.has(keys[1]));
            b.remove(&kit);
        }
        for kind in [IntercityKind::Mugunghwa, IntercityKind::Cheongchun, IntercityKind::Maeum] {
            let mut model = make_detail(&kit, kind).unwrap().model;
            assert!(Live::new(&kit, "3", &mut model, kind, Words::default()).is_none(), "{kind:?}");
        }
    }
    /// 한 열차에 새로 드는 그림은 작은 그림들까지 0.5 MB를 넘지 않는다.
    #[test]
    fn a_board_costs_less_than_half_a_megabyte() {
        for face in [Face::Ktx, Face::Emu, Face::Sancheon, Face::Itx] {
            let sign = written(face, &Words::new("9509", Some("여수엑스포")));
            let mut seen = HashSet::new();
            let mut bytes = 0.;
            for map in [&sign.map, &sign.emissive_map].into_iter().flatten().filter(|m| seen.insert(m.id)) {
                let Image::Canvas(c) = &map.image else { panic!() };
                bytes += (c.width * c.height * 4) as f64 * 4. / 3.;
            }
            println!("{face:?} {:.2} MB", bytes / 1e6);
            assert!(bytes < 500_000., "{face:?} {bytes}");
        }
    }
}
