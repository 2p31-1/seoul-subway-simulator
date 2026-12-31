//! 가까이에서 보는 고속열차. 거리마다 세 단계이고, 먼 단계는 `intercity::make_intercity`의 모형이다.
//! 겉의 도장과 이음선은 셰이더가 차의 좌표로 그린다(shaders/glsl/express*.glsl).
mod cab_models;
mod cheongchun;
pub mod drive;
mod cheongryong;
mod eum;
mod finishes;
mod itx;
mod ktx;
mod ktx_cab;
mod maeum;
mod mugunghwa;
mod parts;
pub(crate) mod pickup;
pub mod rig;
mod sancheon;
pub mod signs;
mod srt;
pub use sancheon::{Lights, guide, switch};
#[cfg(test)]
mod tests;

use crate::canvas::{Align, Baseline, Font, Stack, canvas_map, canvas_map_later, hex};
use crate::geom::{Euler, Matrix4, color, v3};
use crate::js;
use crate::material::{Mat, Material, Program, Side, Surfaces, mat};
use crate::model::{CoachGeometry, Draw, Model, Shape};
use crate::train::geometry::{CoachMesh, Rect, SIDES};
use crate::train::index::posed;
use crate::train::intercity::IntercityKind;
use std::sync::Arc;

/// 속과 대차까지 있는 단계는 이 거리(m) 안에서만 그린다.
pub const NEAR: f64 = 45.;
/// 그 밖에서 겉만 정확한 단계.
pub const MIDDLE: f64 = 170.;

const BODY: [Mat; 2] = [mat("express"), mat("express tail")];
const GLASS: [Mat; 2] = [mat("express glass"), mat("express glass tail")];
const PRINT: Mat = mat("express print");
/// 표시기가 꺼진 글자 그림.
const UNLIT: Mat = mat("express print dark");
const SHEET: [f64; 2] = [1024., 512.];
const LETTERS: Stack = &["Inter Variable", "Noto Sans KR Variable", "Apple SD Gothic Neo", "sans-serif"];

/// 한 모양의 세 부분.
pub struct Shapes {
    body: Arc<CoachGeometry>,
    glass: Arc<CoachGeometry>,
    text: Arc<CoachGeometry>,
}
impl Shapes {
    fn pack(body: CoachMesh, glass: CoachMesh, text: CoachMesh) -> Self {
        let whole = |m: CoachMesh| Arc::new(m.take().body);
        Self { body: whole(body), glass: whole(glass), text: whole(text) }
    }
}
/// 글자 그림에서의 자리.
pub struct Style;
impl Style {
    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
        [x / SHEET[0], y / SHEET[1], w / SHEET[0], h / SHEET[1]]
    }
    fn number(&self, n: usize) -> Rect {
        let i = (n - 1) as f64;
        Self::rect((i % 8.) * 128., js::floor(i / 8.) * 128., 128., 128.)
    }
    fn print(&self, name: &str) -> Rect {
        match name {
            "set" => Self::rect(256., 256., 256., 122.),
            _ => Self::rect(512., 256., 256., 128.),
        }
    }
}
/// 차체에 인쇄된 글자. 문 옆 표시기는 열차마다 달라 `signs`가 따로 그린다.
fn prints() -> crate::texture::Texture {
    canvas_map_later(SHEET[0], SHEET[1], move |c, w, h| {
        c.clear_rect(0., 0., w, h);
        c.set_text_align(Align::Center);
        c.set_text_baseline(Baseline::Middle);
        let write = |s: &str, x: f64, y: f64, size: f64, weight: u16, color: u32| {
            c.set_fill_style(hex(color));
            c.set_font(Font::new(LETTERS, weight, size));
            c.fill_text(s, x, y, None);
        };
        for n in 1..=18usize {
            let i = (n - 1) as f64;
            let (x, y) = ((i % 8.) * 128., js::floor(i / 8.) * 128.);
            c.set_stroke_style(hex(0x15181c));
            c.set_line_width(4.);
            c.begin_path();
            c.round_rect(x + 6., y + 6., 116., 116., 18.);
            c.stroke();
            c.set_fill_style(hex(0xf2f2ee));
            c.begin_path();
            c.round_rect(x + 27., y + 31., 74., 64., 7.);
            c.fill();
            write("car", x + 64., y + 19., 21., 500, 0x15181c);
            write(&n.to_string(), x + 64., y + 65., 54., 700, 0x101215);
            write("호차", x + 64., y + 108., 20., 500, 0x15181c);
        }
        write("033", 384., 317., 104., 600, 0x2c2e31);
        write("좌석번호", 640., 292., 40., 500, 0xf4f4f0);
        write("14D ← 1A", 640., 344., 50., 500, 0xf4f4f0);
    })
}
fn furnish(kit: &Surfaces) {
    guide::furnish(kit);
    signs::furnish(kit);
    if kit.has(PRINT) {
        return;
    }
    for (i, tail) in [0f64, 1.].into_iter().enumerate() {
        let body = Material { vertex_colors: true, side: Side::Double, ..Material::standard() };
        kit.set(["express", "express tail"][i], body.with_program(Program("express"), vec![("tailLamps", tail.into())]));
        let glass = Material { vertex_colors: true, transparent: true, depth_write: false, ..Material::standard() };
        kit.set(["express glass", "express glass tail"][i], glass.with_program(Program("express-glass"), vec![("tailLamps", tail.into())]));
    }
    let print = Material {
        map: Some(Arc::new(prints())),
        emissive: color(0xffffff),
        emissive_intensity: 1.6,
        // 인쇄된 글자는 빛나지 않는다. 셰이더의 갈래를 늘리지 않으려고 작은 검은 그림을 둔다.
        emissive_map: Some(Arc::new(canvas_map(8., 8., |c, w, h| {
            c.set_fill_style(hex(0x000000));
            c.fill_rect(0., 0., w, h);
        }))),
        transparent: true,
        depth_write: false,
        roughness: 0.4,
        polygon_offset: Some([-1., -2.]),
        ..Material::standard()
    };
    kit.set("express print dark", Material { emissive: color(0x000000), ..print.clone() });
    kit.set("express print", print);
}

/// 한 차에서 단계마다 보일 것.
#[derive(Clone, Default, Debug)]
pub struct Car {
    near: Vec<usize>,
    middle: Vec<usize>,
    /// 문이 열리면 나오는 발판.
    steps: Vec<usize>,
    /// 문짝의 마디와 닫힌 자리. 차의 왼쪽(-x), 오른쪽 차례다.
    leaves: Option<[(usize, Matrix4); 2]>,
    /// 집전장치, 와이퍼, 바퀴, 대차와 둘째 문.
    joints: Vec<rig::Joint>,
    /// 앞 운전실의 기관사. 가까운 단계에만 있다.
    driver: Vec<usize>,
    /// 문짝이 미끄러지는 거리(m). 없으면 0.97이다.
    slide: Option<f64>,
    /// 청춘·무궁화호의 둘째 문은 첫 문과 같은 시점에 차체에서 빠져나온다.
    rear_plug: bool,
    /// 뒤로 돌려 이은 차. 차의 왼쪽이 편성의 오른쪽이다.
    turned: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Near,
    Middle,
    Far,
}
impl Level {
    /// 주변 열차는 멀리 있어도 문이 움직이는 간편형을 남긴다.
    /// 눈에서 차량 중심까지의 거리에서 차장 절반을 뺀 값이다.
    pub fn other(distance: f64, now: Self) -> Self {
        if distance <= 100. || (now == Self::Near && distance < 108.) { Self::Near } else { Self::Middle }
    }

    /// 단계가 바뀌는 자리에서 깜박이지 않게 지금 단계에 조금 더 머문다.
    pub fn at(distance: f64, now: Self) -> Self {
        let slack = |edge: f64, inside: bool| if inside { edge * 1.08 } else { edge };
        if distance < slack(NEAR, now == Self::Near) {
            Self::Near
        } else if distance < slack(MIDDLE, now != Self::Far) {
            Self::Middle
        } else {
            Self::Far
        }
    }
}
#[derive(Clone)]
pub struct Detail {
    pub model: Model,
    pub cars: Vec<Car>,
}

impl Detail {
    /// 운행별 번호와 행선이 거리나 상세 설정에 따라 사라지지 않게 한다.
    /// 두 단계가 같은 정점을 쓰되 각자 따로 켜고 끈다. 이음·청룡은 이미 둘 다 있다.
    pub fn for_traffic(mut self) -> Self {
        for car in &mut self.cars {
            for &i in &car.near {
                let board = &self.model.draws[i];
                if board.material != signs::SIGN && board.material != signs::MAEUM {
                    continue;
                }
                let same = |&j: &usize| {
                    let other = &self.model.draws[j];
                    other.node == board.node && other.material == board.material
                };
                if !car.middle.iter().any(same) {
                    let copy = board.clone();
                    car.middle.push(self.model.push(copy));
                }
            }
        }
        self
    }

    /// 간편형만 새로 준비한 경우 무거운 근경 버퍼는 화면에 보내기 전에 놓는다.
    /// 마디 번호와 순서는 유지한다. 문과 집전장치의 관절은 그 번호로 움직인다.
    pub fn middle_only(mut self) -> Self {
        let mut index = vec![usize::MAX; self.model.draws.len()];
        for car in &self.cars {
            for &i in &car.middle {
                index[i] = 0;
            }
        }
        let mut next = 0;
        self.model.draws = self
            .model
            .draws
            .into_iter()
            .enumerate()
            .filter_map(|(i, draw)| {
                if index[i] == usize::MAX {
                    return None;
                }
                index[i] = next;
                next += 1;
                Some(draw)
            })
            .collect();
        for car in &mut self.cars {
            car.near = vec![];
            car.driver = vec![];
            car.steps = vec![];
            for i in &mut car.middle {
                *i = index[*i];
            }
        }
        self
    }
}

#[cfg(test)]
#[test]
fn nearby_trains_keep_a_single_level_through_the_hysteresis_band() {
    use Level::*;
    let mut level = Far;
    for (distance, expected) in [
        (600., Middle),
        (170., Middle),
        (100.01, Middle),
        (100., Near),
        (100.01, Near),
        (107.99, Near),
        (108., Middle),
        (107.99, Middle),
        (-12., Near),
    ] {
        level = Level::other(distance, level);
        assert_eq!(level, expected, "{distance}");
    }
    assert_eq!(Level::at(100., Near), Middle);
}

// 먼저 설주를 벗어나고 양 끝에서 감속한다. 첫 문과 둘째 문은 종방향 부호만 다르다.
fn plug_position(home: Matrix4, t: f64, across: f64, travel: f64) -> Matrix4 {
    let out = js::min(1., t / 0.22);
    let along = js::max(0., (t - 0.14) / 0.86);
    let shift = Matrix4::new().make_translation(across * out, 0., travel * along * along * (3. - 2. * along)).to_owned();
    *Matrix4::new().multiply_matrices(home, shift)
}

/// 겉만 있는 중간 단계와 차체 밖의 부품을 하늘 밑에 드러난 것으로 적는다.
/// 가까운 차체는 속과 한 모양이라 만들 때 `CoachMesh::outdoors`로 가른다. 유리와 글자는 그대로다.
fn expose(kit: &Surfaces, set: &mut Detail) {
    let mut chosen = vec![false; set.model.draws.len()];
    for car in &set.cars {
        let doors = car.leaves.iter().flatten().map(|l| l.0);
        let nodes: Vec<usize> = doors.chain(car.joints.iter().map(|j| j.node)).collect();
        car.middle.iter().chain(&car.steps).for_each(|d| chosen[*d] = true);
        for d in &car.near {
            chosen[*d] |= nodes.contains(&set.model.draws[*d].node);
        }
    }
    set.model.expose(|i, draw| chosen[i] && !kit.material(draw.material).transparent);
}

impl Car {
    pub fn show(&self, sink: &mut dyn crate::model::SceneSink, id: crate::model::ModelId, level: Level, open: bool) {
        let lists = [(&self.near, level == Level::Near), (&self.driver, level == Level::Near), (&self.middle, level == Level::Middle), (&self.steps, level == Level::Near && open)];
        for (list, visible) in lists {
            list.iter().for_each(|d| sink.set_draw_visible(id, *d, visible));
        }
    }
    /// 직접 운전할 때 눈앞을 가리는 기관사를 숨긴다. `show`가 다시 켜므로 그 뒤에 부른다.
    pub fn leave_cab(&self, sink: &mut dyn crate::model::SceneSink, id: crate::model::ModelId) {
        self.driver.iter().for_each(|d| sink.set_draw_visible(id, *d, false));
    }
    pub fn joints(&self) -> &[rig::Joint] {
        &self.joints
    }
    /// `open`은 편성의 왼쪽, 오른쪽 문이 열린 정도(0~1)다. 문짝은 먼저 밖으로 나온 뒤 객실 쪽으로 민다.
    pub fn doors(&self, open: [f64; 2]) -> Option<[(usize, Matrix4); 2]> {
        let mut leaves = self.leaves?;
        for (k, (_, local)) in leaves.iter_mut().enumerate() {
            let t = open[if self.turned { 1 - k } else { k }];
            *local = plug_position(*local, t, SIDES[k] * 0.075, self.slide.unwrap_or(0.97));
        }
        Some(leaves)
    }
    /// 문짝과 둘째 문, 발판의 개방률에 따른 자세. 둘째 문의 관절은 전체 이동량을 담고,
    /// 이 함수가 횡방향과 종방향의 위상을 따로 계산한다.
    pub fn opened(&self, open: [f64; 2]) -> impl Iterator<Item = (usize, Matrix4)> {
        let more = self.joints.iter().filter_map(move |j| {
            let rig::Part::Door(k) = j.part else { return None };
            let t = open[if self.turned { 1 - k } else { k }];
            let pose = match j.motion {
                rig::Motion::Slide([x, y, z]) if self.rear_plug && y == 0. => plug_position(j.home, t, x, z),
                _ => j.at(t),
            };
            Some((j.node, pose))
        });
        self.doors(open).into_iter().flatten().chain(more)
    }
}

/// 가까운 두 단계. 차 `i`의 마디는 `i + 1`이라 먼 모형과 같다. 처음에는 모두 숨어 있다.
pub fn make_detail(kit: &Surfaces, kind: IntercityKind) -> Option<Detail> {
    furnish(kit);
    let mut set = match kind {
        IntercityKind::Itx => itx::make(kit),
        IntercityKind::Maeum => maeum::make(kit),
        _ => return Some(make_with_controls(kit, kind)?.0),
    };
    expose(kit, &mut set);
    Some(set)
}

/// 차의 순번(0부터), 조작부 이름, 마디, 기준 자세, 그 자세에 대한 변위.
/// 마디에 `motion.at(home, amount)`를 적용한다. 뒤쪽 운전실의 회전은 이미 부모에 들어 있다.
pub type Control = (usize, &'static str, usize, Matrix4, rig::Motion);

/// 조작부가 분리된 편성만 만든다. 보통의 `make_detail`과 첫 자세가 같다.
/// 역전기·청춘의 토글 스위치·무궁화호의 `effort`는 -1..1, 나머지는 0..1이다.
/// 속도계는 눈금의 비율로, 이음과 청룡의 1은 400 km/h다.
/// 무궁화호는 0번 기관차에 두 운전실이 있다. 뒤쪽 조작부 이름에는 `rear_`가 붙는다.
/// 와이퍼 스위치와 별개로 날은 `Car::joints`에서만 구동한다.
/// 그 외 차종도 와이퍼는 `Car::joints`와 같은 마디이므로 두 번 움직이지 않는다.
/// 좌우 한 쌍이면 기관사 기준으로 `wiper_left`가 -x다. 산천의 단일 와이퍼는
/// 사진에서 왼쪽(+x)에 서 있는 한 벌을 `wiper_left`로 부른다.
pub fn make_with_controls(kit: &Surfaces, kind: IntercityKind) -> Option<(Detail, Vec<Control>)> {
    use IntercityKind::*;
    if !matches!(kind, Ktx | Mugunghwa | Cheongchun | Sancheon | Srt | Eum | Cheongryong) {
        return None;
    }
    furnish(kit);
    let (mut set, controls) = match kind {
        Mugunghwa => mugunghwa::make_with_controls(kit, mugunghwa::RUNNING),
        Cheongchun => cheongchun::make_with_controls(kit, cheongchun::RUNNING),
        Sancheon => sancheon::make_with_controls(kit, &sancheon::LOOK),
        Srt => sancheon::make_with_controls(kit, &srt::LOOK),
        Eum => eum::make_with_controls(kit),
        Cheongryong => cheongryong::make_with_controls(kit),
        _ => make_lit_with_controls(kit, Circuits::RUNNING),
    };
    let fitted = cab_models::fit(kind, &mut set, &controls);
    debug_assert!(fitted, "{kind:?}의 운전대 부품을 붙이지 못함");
    expose(kit, &mut set);
    Some((set, controls))
}

/// 먼 단계까지 새로 만든 차종의 먼 모형. 나머지는 `intercity::make_intercity`가 만든다.
pub fn make_far(kit: &Surfaces, kind: IntercityKind) -> Option<Model> {
    furnish(kit);
    match kind {
        IntercityKind::Ktx => Some(ktx::far::make(kit)),
        IntercityKind::Mugunghwa => Some(mugunghwa::far(kit)),
        IntercityKind::Cheongchun => Some(cheongchun::far(kit)),
        IntercityKind::Maeum => Some(maeum::far(kit)),
        IntercityKind::Sancheon => Some(sancheon::far(kit)),
        IntercityKind::Srt => Some(srt::far(kit)),
        _ => None,
    }
}
/// 운전과 승차에 쓸 자료. 아직 만들지 않은 차종은 없다.
pub fn rig(kind: IntercityKind) -> Option<&'static rig::Rig> {
    match kind {
        IntercityKind::Ktx => Some(&ktx::RIG),
        IntercityKind::Sancheon => Some(&sancheon::RIG),
        IntercityKind::Srt => Some(&srt::RIG),
        IntercityKind::Mugunghwa => Some(&mugunghwa::RIG),
        IntercityKind::Itx => Some(&itx::RIG),
        IntercityKind::Cheongchun => Some(&cheongchun::RIG),
        IntercityKind::Maeum => Some(&maeum::RIG),
        IntercityKind::Eum => Some(&eum::RIG),
        IntercityKind::Cheongryong => Some(&cheongryong::RIG),
        _ => None,
    }
}
/// KTX의 등을 회로마다 켜고 끈다. 앞뒤 어느 쪽 동력차가 전조등을 켜는지는 셰이더가 정한다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circuits {
    pub front: bool,
    pub tail: bool,
    pub saloon: bool,
    /// 운전실 천장의 등. 달릴 때는 앞이 잘 보이게 끈다.
    pub cab: bool,
    /// 운전대의 계기와 화면.
    pub desk: bool,
    pub board: bool,
}
impl Circuits {
    pub const ON: Self = Self { front: true, tail: true, saloon: true, cab: true, desk: true, board: true };
    pub const RUNNING: Self = Self { cab: false, ..Self::ON };
    /// 꺼진 등의 밝기를 0으로 한 모양. `power`는 동력차라 실내등이 운전실의 것이고, 갈래 1은 계기뿐이다.
    fn wire(self, shape: &Arc<CoachGeometry>, power: bool) -> Arc<CoachGeometry> {
        let room = if power { self.cab } else { self.saloon };
        let off = |part: u8| match part {
            2 => !self.front,
            3 => !self.tail,
            1 if power => !self.desk,
            1 | 20..=27 | 30 => !room,
            _ => false,
        };
        if !shape.vertices.iter().any(|v| off(v.finish[3])) {
            return shape.clone();
        }
        let mut shape = CoachGeometry::clone(shape);
        for v in shape.vertices.iter_mut().filter(|v| off(v.finish[3])) {
            v.finish[2] = 0;
        }
        Arc::new(shape)
    }
}
#[cfg(test)]
fn ktx_set() -> Detail {
    ktx_lit(Circuits::RUNNING)
}
/// 등의 상태를 고른 KTX. 직접 운전할 때 쓴다.
pub fn make_lit(kit: &Surfaces, lights: Circuits) -> Detail {
    furnish(kit);
    ktx_lit(lights)
}
fn ktx_lit(lights: Circuits) -> Detail {
    ktx_with_controls(lights).0
}
/// 원형 KTX의 각 등 회로를 선택하고 양쪽 운전실의 조작 마디까지 받는다.
pub fn make_lit_with_controls(kit: &Surfaces, lights: Circuits) -> (Detail, Vec<Control>) {
    furnish(kit);
    ktx_with_controls(lights)
}
// 접었을 때 습판 아래 가로축이 아래팔에 닿지 않게 한다. 세 각의 합은 0이다.
const KTX_FOLD: [f64; 3] = [0.07, -0.072, 0.002];
// 팔이 돌아가도 받침은 각 관절의 국소 좌표에 붙어 있어야 한다.
fn ktx_arm(m: &CoachMesh, k: usize, pivot: crate::train::geometry::V) {
    parts::arm(m, k, ktx::MAST, 1., pivot);
    let grey = crate::train::util::rgb(0x4b4a47);
    match k {
        0 => {
            // 아래팔에 평행한 보조봉의 두 끝을 본봉에 잇는다.
            m.rod(parts::STEEL, grey, [0., 0.020, 0.26], [0.10, 0., 0.26], 0.022, 6., 0.022, true);
            m.rod(parts::STEEL, grey, [0., 0.087, 1.16], [0.03, 0.03, 1.16], 0.022, 6., 0.022, true);
        }
        1 => m.rod(parts::STEEL, grey, [-0.08, 0., 0.], [0.08, 0., 0.], 0.034, 8., 0.034, true),
        _ => {
            for s in SIDES {
                for d in SIDES {
                    m.box_(parts::STEEL, grey, [0.30 * s, 0.044, 0.19 * d], [0.032, 0.072, 0.028]);
                }
            }
        }
    }
}
fn ktx_with_controls(lights: Circuits) -> (Detail, Vec<Control>) {
    use ktx::Kind;
    let mut controls = Vec::new();
    let style = Style;
    let mut model = Model::default();
    for _ in 0..20 {
        model.node(0, Matrix4::new());
    }
    let wired = |shapes: Shapes, power: bool| Shapes { body: lights.wire(&shapes.body, power), ..shapes };
    let power = [ktx::power_near(&style), ktx::power_mid()].map(|s| wired(s, true));
    let crew = wired(ktx_cab::crew(), true);
    let coach = |kind, centre, pairs: &[(u32, usize)]| -> (Vec<Shapes>, Shapes) {
        let near = pairs.iter().map(|&(seed, number)| wired(ktx::coach_near(kind, seed, number), false)).collect();
        (near, wired(ktx::coach_mid(kind, centre), false))
    };
    // 근거리 모형마다 승객 배치용 시드와 좌석 배치가 같은 대표 호차를 짝짓는다.
    let end = coach(Kind::End, false, &[(11, 1)]);
    let first = coach(Kind::First, false, &[(23, 2)]);
    let middle = coach(Kind::Middle, false, &[(37, 6), (52, 7)]);
    // 마지막 근거리 모형은 5호차의 일방향 좌석, 중거리 모형은 9호차의 양쪽 관절 대차에 쓴다.
    let centre = coach(Kind::Middle, true, &[(71, 5)]);
    let leaves = [false, true].map(|first| SIDES.map(|s| wired(ktx::leaf(s, first), false)));
    let one = |draw: &dyn Fn(&CoachMesh)| {
        let m = CoachMesh::new(false, false, false);
        draw(&m);
        Shapes::pack(m, CoachMesh::new(false, false, false), CoachMesh::new(false, false, false))
    };
    // 대차의 틀과 바퀴 축. 첫째는 동력 대차, 둘째는 관절 대차다.
    let trucks = [false, true].map(|joint| one(&|m| parts::truck(m, 0., joint, !joint)));
    let axles = [false, true].map(|joint| one(&|m| parts::wheelset(m, 0., 0., !joint)));
    let steps = SIDES.map(ktx::step);
    let wipers = SIDES.map(ktx::wiper);
    let hinges = parts::hinges(ktx::MAST, 1.);
    let arms = [0, 1, 2].map(|k| one(&|m| ktx_arm(m, k, hinges[k])));
    let mut cars = vec![];
    for i in 0..20usize {
        let turned = i >= 10;
        let turn = |angle| posed(v3(0., 0., 0.), Euler::new(0., angle, 0.));
        let node = if turned { model.node(i + 1, turn(js::PI)) } else { i + 1 };
        let tail = turned as usize;
        let mut car = Car { turned, ..Car::default() };
        let put = |model: &mut Model, shapes: &Shapes, node: usize| -> Vec<usize> {
            let parts = [(&shapes.body, BODY[tail]), (&shapes.glass, GLASS[tail]), (&shapes.text, if lights.board { PRINT } else { UNLIT })];
            let filled = parts.into_iter().filter(|p| !p.0.indices.is_empty());
            filled
                .map(|(shape, material)| {
                    let mut draw = Draw::new(Shape::Coach(shape.clone()), material);
                    (draw.node, draw.visible, draw.receive_shadow) = (node, false, true);
                    draw.cast_shadow = material == BODY[tail];
                    model.push(draw)
                })
                .collect()
        };
        let joint = |model: &mut Model, car: &mut Car, parent: usize, part: rig::Part, home: Matrix4, motion: rig::Motion, amount: f64| -> usize {
            let mut j = rig::Joint { part, node: 0, home, motion };
            j.node = model.node(parent, j.at(amount));
            car.joints.push(j);
            j.node
        };
        let to = |[x, y, z]: crate::train::geometry::V, angle: f64| posed(v3(x, y, z), Euler::new(angle, 0., 0.));
        const ACROSS: crate::train::geometry::V = [1., 0., 0.];
        let truck = |model: &mut Model, car: &mut Car, z: f64, shared: bool| {
            let bogie = joint(model, car, node, rig::Part::Bogie, to([0., 0., z], 0.), rig::Motion::Turn([0., 1., 0.], 1.), 0.);
            car.near.extend(put(model, &trucks[shared as usize], bogie));
            for d in SIDES {
                let spin = rig::Motion::Turn(ACROSS, if turned { 1. } else { -1. });
                let axle = joint(model, car, bogie, rig::Part::Wheels, to([0., parts::WHEEL, d * parts::AXLE], 0.), spin, 0.);
                car.near.extend(put(model, &axles[shared as usize], axle));
            }
        };
        if i == 0 || i == 19 {
            car.near = put(&mut model, &power[0], node);
            if i == 0 {
                car.driver = put(&mut model, &crew, node);
            }
            car.middle = put(&mut model, &power[1], node);
            ktx_cab::install(&mut model, &mut car, i, node, lights, &mut controls);
            for z in ktx::RIG.spec.cars[0].bogies {
                truck(&mut model, &mut car, z, false);
            }
            for (k, s) in SIDES.into_iter().enumerate() {
                let home = to(ktx::wiper_root(s), 0.);
                let motion = ktx::wipe(s);
                let w = joint(&mut model, &mut car, node, rig::Part::Wiper, home, motion, 0.);
                controls.push((i, ["wiper_left", "wiper_right"][k], w, home, motion));
                car.near.extend(put(&mut model, &wipers[k], w));
                car.middle.extend(put(&mut model, &wipers[k], w));
            }
            // 값이 0이면 접은 자리다. 달릴 때는 뒤쪽 동력차의 것만 편다.
            let raised = if turned { 1. } else { 0. };
            let mut parent = node;
            for (k, fold) in KTX_FOLD.into_iter().enumerate() {
                let from = if k == 0 { [0.; 3] } else { hinges[k - 1] };
                let origin = [0, 1, 2].map(|c| hinges[k][c] - from[c]);
                parent = joint(&mut model, &mut car, parent, rig::Part::Pantograph, to(origin, fold), rig::Motion::Turn(ACROSS, -fold), raised);
                car.near.extend(put(&mut model, &arms[k], parent));
                car.middle.extend(put(&mut model, &arms[k], parent));
            }
        } else {
            // 2~4호차가 특실이다.
            let (kind, (_, mid)) = match i {
                1 | 18 => (Kind::End, &end),
                2..=4 => (Kind::First, &first),
                9 => (Kind::Middle, &centre),
                _ => (Kind::Middle, &middle),
            };
            car.near = put(&mut model, ktx::coach_body(i, &end.0, &first.0, &middle.0, &centre.0), node);
            if let Some(extra) = ktx::first_extension(i) {
                car.near.extend(put(&mut model, &wired(extra, false), node));
            }
            car.middle = put(&mut model, mid, node);
            ktx::bogies(kind, i == 9, |z, shared| truck(&mut model, &mut car, z, shared));
            let text = Shapes::pack(CoachMesh::new(false, false, false), CoachMesh::new(false, false, false), ktx::labels(kind, i, &style));
            car.near.extend(put(&mut model, &text, node));
            signs::fit(&mut model, [&mut car.near], ktx::boards(kind, i), node, lights.board);
            ktx::guide(kind, |list, wall| guide::fit(&mut model, &mut car, node, list, wall));
            let home = posed(v3(0., 0., kind.door() - Kind::Middle.door()), Euler::new(0., 0., 0.));
            let nodes = [0, 1].map(|k| {
                let hinge = model.node(node, home);
                // 중간 단계에서도 문 자리가 뚫려 보이지 않게 문짝을 쓴다. 단계마다 따로 켜고 끄므로 그리기도 둘이다.
                for list in [&mut car.near, &mut car.middle] {
                    list.extend(put(&mut model, &leaves[(kind == Kind::First) as usize][k], hinge));
                }
                // 발판은 닫혔을 때 문턱 밑에 들어가 있다.
                let s = SIDES[k];
                let slide = rig::Motion::Slide([s * 0.30, 0., 0.]);
                let step = joint(&mut model, &mut car, node, rig::Part::Door(k), to([-s * 0.30, 0., kind.door()], 0.), slide, 0.);
                car.near.extend(put(&mut model, &steps[k], step));
                (hinge, home)
            });
            car.leaves = Some(nodes);
        }
        cars.push(car);
    }
    (Detail { model, cars }, controls)
}

#[cfg(test)]
#[test]
fn ktx_moving_panes_follow_the_saloon_in_full_and_simple_models() {
    fn leaf<'a>(set: &'a Detail, list: &[usize], node: usize) -> [&'a Draw; 2] {
        let mut found = list.iter().map(|&i| &set.model.draws[i]).filter(|d| d.node == node);
        let pair = [found.next().unwrap(), found.next().unwrap()];
        assert!(found.next().is_none());
        pair
    }
    fn mesh(draw: &Draw) -> &Arc<CoachGeometry> {
        let Shape::Coach(g) = &draw.shape else { panic!() };
        g
    }
    for lit in [true, false] {
        // 영업 중 객실 점등과, 운전실을 켠 채 객실만 소등한 경우를 각각 한 편성씩 검사한다.
        let set =
            if lit { make_detail(&Surfaces::default(), IntercityKind::Ktx).unwrap() } else { ktx_lit(Circuits { saloon: false, ..Circuits::ON }) }
                .for_traffic();
        let simple = set.clone().middle_only();
        let mut hinges = std::collections::HashSet::new();
        let mut panes = std::collections::HashSet::new();
        assert_eq!(set.cars.len(), 20);
        for (i, car) in set.cars.iter().enumerate() {
            let compact = &simple.cars[i];
            if i == 0 || i == 19 {
                assert!(car.leaves.is_none() && compact.leaves.is_none());
                continue;
            }
            let tail = usize::from(i >= 10);
            let sign = |model: &Model, list: &[usize]| list.iter().copied().find(|&d| model.draws[d].material == signs::SIGN).unwrap();
            let original = &set.model.draws[sign(&set.model, &car.near)];
            assert_eq!(original, &simple.model.draws[sign(&simple.model, &compact.middle)]);
            let fixed = mesh(&set.model.draws[car.middle[0]]);
            let mut windows = fixed.vertices.iter().filter(|v| v.finish[3] == 30).peekable();
            let finish = windows.peek().unwrap().finish;
            assert_eq!(finish[2], if lit { 18 } else { 0 });
            // 문간 천장등은 객실 스위치에만 연결된다. 투명 유리 바로 뒤에 고정 판이 없어야 한다.
            let lamps = fixed.vertices.iter().filter(|v| v.finish[3] == 1 && v.finish[2] == 128).count();
            assert_eq!(lamps, if lit { 3 * 24 } else { 0 });
            let door = if i == 1 || i == 18 { -5.95 } else { -6.60 };
            assert!(windows.all(|v| v.finish == finish && f64::from(v.position[2]) > door + 0.444 + 0.97));
            for (k, (hinge, home)) in car.leaves.unwrap().into_iter().enumerate() {
                assert!(hinges.insert(hinge));
                let [plate, glass] = leaf(&set, &car.near, hinge);
                let [shell, tint] = leaf(&set, &car.middle, hinge);
                let [body, window] = leaf(&simple, &compact.middle, hinge);
                assert_eq!((plate.material, shell.material, glass.material), (BODY[tail], BODY[tail], GLASS[tail]));
                assert_eq!((glass, shell), (tint, body));
                assert_eq!(tint, window);
                assert!(Arc::ptr_eq(mesh(glass), mesh(tint)) && Arc::ptr_eq(mesh(tint), mesh(window)));
                assert!(Arc::ptr_eq(mesh(shell), mesh(body)));
                let (a, b, g) = (mesh(plate), mesh(shell), mesh(glass));
                panes.insert(Arc::as_ptr(b));
                assert_eq!(plate, shell);
                assert!(Arc::ptr_eq(a, b));
                assert!(b.vertices.iter().all(|v| v.finish[3] != 30));
                assert_eq!((g.vertices.len(), g.indices.len()), (8, 12));
                assert!(g.vertices.iter().all(|v| v.finish == [13, 0, 0, 14]));
                for side in 0..2 {
                    for t in [0., 0.5, 1.] {
                        let mut open = [0.; 2];
                        open[side] = t;
                        let full = car.doors(open).unwrap();
                        assert_eq!(Some(full), compact.doors(open));
                        let (node, at) = full[k];
                        assert_eq!(node, hinge);
                        if side != (k ^ tail) || t == 0. {
                            assert_eq!(at, home);
                        } else {
                            let slide = at.elements[14] - home.elements[14];
                            assert!((at.elements[12] - SIDES[k] * 0.075).abs() < 1e-9);
                            assert!(if t == 1. { (slide - 0.97).abs() < 1e-9 } else { slide > 0. && slide < 0.97 });
                        }
                    }
                }
            }
        }
        assert_eq!((hinges.len(), panes.len()), (36, 4));
    }
}

#[cfg(test)]
#[test]
fn ktx_closed_moving_panes_line_up_with_fixed_distant_doors() {
    use crate::train::geometry::finish_bytes;

    let far = make_far(&Surfaces::default(), IntercityKind::Ktx).unwrap();
    let detail = ktx_set();
    let finish = finish_bytes(ktx::FAR_PANE);
    assert_eq!(far.draws.len(), 20);
    let mut count = 0;
    for (i, car) in detail.cars.iter().enumerate().skip(1).take(18) {
        let draw = &far.draws[i];
        assert_eq!(draw.material, BODY[usize::from(i >= 10)]);
        let Shape::Coach(shell) = &draw.shape else { panic!() };
        let door = if i == 1 || i == 18 { -5.95 } else { -6.60 };
        for (k, (hinge, at)) in car.doors([0., 0.]).unwrap().into_iter().enumerate() {
            let tint = GLASS[usize::from(i >= 10)];
            let glass = car.middle.iter().map(|&d| &detail.model.draws[d]).find(|d| d.node == hinge && d.material == tint).unwrap();
            let Shape::Coach(leaf) = &glass.shape else { panic!() };
            let fixed = shell.vertices.iter().filter(|v| {
                let [x, _, z] = v.position.map(f64::from);
                v.finish[3] == 30 && x * SIDES[k] > 0. && (z - door).abs() < 0.45
            });
            assert_eq!((leaf.vertices.len(), fixed.clone().count()), (8, 8));
            let mut edges = [false; 2];
            for (a, b) in leaf.vertices.iter().zip(fixed) {
                assert_eq!(a.finish, [13, 0, 0, 14]);
                assert_eq!(b.finish, finish);
                assert_eq!(a.normal[..3], b.normal[..3]);
                let inset = SIDES[k] * f64::from(a.position[0] - b.position[0]);
                assert!((inset - 0.004).abs() < 1e-6);
                assert_eq!(a.position[1], b.position[1]);
                let outer = f64::from(a.position[2]) + at.elements[14] - door;
                let inner = f64::from(b.position[2]) - door - 0.14;
                assert!((outer.abs() - 0.444).abs() < 1e-6 && (inner.abs() - 0.23).abs() < 1e-6);
                assert_eq!(outer.signum(), inner.signum());
                edges[usize::from(inner > 0.)] = true;
            }
            assert_eq!(edges, [true; 2]);
            count += 1;
        }
    }
    assert_eq!(count, 36);
}
