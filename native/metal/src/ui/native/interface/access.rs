//! What assistive technology and tests of the application see.
use crate::touch::Fly;
use crate::train_map::Control as Traffic;
use super::{Interface, Open, Phase, Screen};
use crate::{
    act::{Act, Bar, Choice, Toggle, Word},
    core::{
        Field,
        layout::{Content, Node},
        style::{Overflow, Position},
    },
};

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// The same for a control as long as the application runs.
    pub id: u32,
    /// button, select, field, time, range, toggle, image or text.
    pub kind: &'static str,
    pub label: String,
    pub value: String,
    /// Left, top, width and height in points.
    pub rect: [f32; 4],
    pub disabled: bool,
    /// Chosen or switched on.
    pub on: bool,
    /// Scrolled out of its list, or behind the buttons at its lower end.
    /// `rect` is then what is left of it, or the edge where it went.
    pub hidden: bool,
}

fn id(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
impl Act {
    pub(super) fn id(self) -> u32 {
        id(&format!("{self:?}"))
    }
    /// Only marks an area.
    pub(super) fn silent(self) -> bool {
        matches!(
            self,
            Self::Plan | Self::Aside | Self::Shade | Self::Board | Self::Around | Self::Foot | Self::NameOf(_) | Self::Brakes | Self::Cars | Self::Sheet | Self::Results | Self::Trains | Self::Stops | Self::Options | Self::Chart
                | Self::Traffic(Traffic::Canvas | Traffic::Rows | Traffic::Picker | Traffic::Info)
        )
    }
    /// Explained after a moment, with the key which does the same.
    pub(super) fn tip(self, pull_power: bool) -> Option<&'static str> {
        use crate::touch::trip::View;
        Some(match self {
            Self::Line => "정차역과 현재 위치 (L)",
            Self::Rate => "시간 배속 (T)",
            Self::Pause => "일시 정지 (P)",
            Self::Menu => "메뉴 (Esc)",
            Self::Sound => "소리 전환 (M)",
            Self::Hide => "계기판 전환 (H)",
            Self::Map => "노선도에서 위치 보기 (G)",
            Self::PreviousCar => "앞 차량",
            Self::NextCar => "뒤 차량",
            Self::Seat => "가까운 빈자리에 앉기 · 일어서기 (E)",
            Self::View(View::Cab) => "운전실 (2)",
            Self::View(View::Passenger) => "객실 (3)",
            Self::View(View::Window) => "창가 (4)",
            Self::View(View::Exterior) => "외부 (5)",
            Self::View(View::Front) => "전방 (6)",
            Self::Dispatch => "관제 시점 (7)",
            Self::View(View::Drone) => "드론 시점 (8)",
            Self::View(View::Free) => "걷기 (9)",
            Self::View(View::Glide) => "날기 (0)",
            Self::Swap => "운전 전환 (C)",
            Self::Brakes => "최대 상용제동 대비 제동량",
            Self::Regen => "회생제동 개방·복귀 (I)",
            Self::Reverser(1) => "전진 선택 [ · 정차 후 N이나 제동에서 전환",
            Self::Reverser(0) => "역전기 중립 선택 \\ · 정차 후 N이나 제동에서 전환",
            Self::Reverser(_) => "후진 선택 ] · 정차 후 N이나 제동에서 전환",
            Self::DoorAuto => "자동문 전환 (X)",
            Self::Headlight => "전조등 (U)",
            Self::Foglight => "안개등 (O)",
            Self::CabLamp => "운전실 실내등 (Shift + U)",
            Self::Wiper => "와이퍼 정지 · 간헐 · 저속 · 고속 (;)",
            Self::Door => "출입문 (Space)",
            Self::Talk => "관제에 물어보기 (')",
            Self::Answer => "관제의 지시를 복창 (Enter)",
            Self::Ato => "자동운전 출발·해제 (F)",
            Self::Brake if pull_power => "제동 (W)",
            Self::Brake => "제동 (S)",
            Self::Neutral => "타행 (N)",
            Self::Power if pull_power => "가속 (S)",
            Self::Power => "가속 (W)",
            Self::Emergency => "비상 제동 (1, B, /)",
            Self::SwitchPower => "교직 절환 · AC / DC (J)",
            Self::SwitchSignal => "신호 절환 · ATS / ATC (K)",
            Self::Pace(true) => "나는 속도 높이기 (휠 위로)",
            Self::Pace(false) => "나는 속도 줄이기 (휠 아래로)",
            Self::ZoomIn => "확대",
            Self::ZoomOut => "축소",
            Self::Locate => "출발역으로 이동",
            Self::Fit => "선택 노선 전체 보기",
            Self::StartLive => "현재 시각과 지정 시각 전환",
            Self::Forget => "저장한 운행 지우기",
            Self::Toggle(Toggle::Captions) => "차내와 승강장의 안내방송을 글로도 보여 줍니다",
            Self::Toggle(Toggle::Shade) => "벽과 바닥이 만나는 구석과 좁은 틈을 어둡게 그립니다. 느려질 수 있습니다",
            Self::Toggle(Toggle::SoftShadows) => "물체에서 멀어질수록 해의 그림자 가장자리가 흐려집니다. 느려질 수 있습니다",
            Self::Toggle(Toggle::Skin) => "살갗의 명암 경계가 붉고 부드럽게 넘어가고, 귀와 콧방울에 뒷빛이 조금 비칩니다",
            Self::Toggle(Toggle::FloorMirror) => "승강장과 대합실의 바닥에 화면 밖의 천장, 기둥, 열차까지 비칩니다. 장면을 한 번 더 그려 느려질 수 있습니다",
            Self::Toggle(Toggle::Ballast3d) => "선로의 자갈을 입체로 그립니다. 끄면 모든 거리에서 바닥 무늬로만 보입니다",
            Self::Toggle(Toggle::DetailedTrains) => "주변 열차를 자세히 그립니다. 끄면 가까워져도 간단한 모형으로 보이며 운행과 신호는 그대로입니다",
            Self::Toggle(Toggle::Hdr) => "전조등, 신호등, 해처럼 빛나는 것을 흰색보다 밝게 보여 줍니다. 글자와 버튼의 밝기는 그대로입니다",
            Self::Toggle(Toggle::Rays) => "구석의 그늘과 열차 옆면, 안전문 유리의 반사를 GPU의 광선으로 더 정확하게 그립니다. 느려지고 메모리를 더 씁니다",
            Self::Toggle(Toggle::Shafts) => "터널과 밤, 안개와 비에서 전조등의 빛이 공기에 비쳐 보입니다. 느려질 수 있습니다",
            Self::Toggle(Toggle::MotionBlur) => "빠르게 지나가는 바깥 풍경이 사진처럼 번집니다. 차 안과 신호기, 표지는 또렷합니다. 느려질 수 있습니다",
            Self::Toggle(Toggle::Interpolate) => "그린 두 장 사이에 한 장을 만들어 넣어 더 부드럽게 움직입니다. 조작한 것이 조금 늦게 보이고, 기기에 따라 느려질 수 있습니다",
            Self::Toggle(Toggle::Wipers) => "비나 눈이 오면 와이퍼가 저절로 움직입니다. 직접 돌리면 그 운행 동안은 손으로 조작합니다",
            Self::Toggle(Toggle::Trains) => "시간표로 달릴 때 앞뒤 열차에 맞춰 신호와 허용 속도가 바뀝니다",
            Self::Toggle(Toggle::Radio) => "관제의 지시를 받고 복창합니다. 꺼도 신호와 규칙은 그대로입니다",
            Self::Toggle(Toggle::RadioVoice) => "관제의 말을 소리로 듣습니다. 음성과 자막을 모두 끄면 무전도 오지 않습니다",
            Self::Toggle(Toggle::RadioCaptions) => "관제의 말을 글로 봅니다. 꺼도 복창 버튼은 나옵니다",
            Self::Toggle(Toggle::Incidents) => "신호 고장, 정전, 서행 지시처럼 평소와 다른 일이 일어납니다",
            Self::Toggle(Toggle::Times) => "다음 역의 도착·통과 시각과 문을 닫을 시각, 출발 시각, 늦거나 빠른 정도를 보여 줍니다",
            Self::Toggle(Toggle::Fps) => "초당 프레임 수 표시 (F3)",
            Self::Toggle(Toggle::Debug) => "프레임 시간, 메모리, 앱 버전과 위치를 화면에 적습니다 (Shift+F3)",
            Self::Toggle(Toggle::MouseLook) => "마우스를 움직여 시선을 돌립니다 (Y)",
            _ => return None,
        })
    }
    /// Names of controls which show a drawing or only a value.
    fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::Line => "정차역과 현재 위치",
            Self::Rate => "시간 배속",
            Self::Pause => "일시 정지",
            Self::Menu => "메뉴",
            Self::Sound => "소리 전환",
            Self::Hide => "계기판 전환",
            Self::Map => "노선도에서 위치 보기",
            Self::Stations => "다른 역으로 이동",
            Self::PreviousCar => "앞 차량",
            Self::NextCar => "뒤 차량",
            Self::Neutral => "타행",
            Self::Emergency => "비상 제동",
            Self::Regen => "회생제동",
            Self::Settings => "설정",
            Self::Help => "도움말",
            Self::Answer => "무전 복창",
            Self::Full => "전체 화면",
            Self::CloseStops | Self::CloseSheet => "닫기",
            Self::StartTime => "자유 운행 출발 시각",
            Self::TrainTime => "출발 시각",
            Self::SceneTime => "시각 설정",
            Self::ZoomIn => "확대",
            Self::ZoomOut => "축소",
            Self::Locate => "출발역으로 이동",
            Self::Fit => "선택 노선 전체 보기",
            Self::Query => "역 이름 · 역번호",
            Self::Slide(Bar::Volume) => "음량",
            Self::Slide(Bar::Fall) => "비와 눈의 양",
            Self::Slide(Bar::Radio) => "무전 음량",
            Self::Slide(Bar::Captions) => "자막 높이",
            Self::Slide(Bar::Lever) => "마스콘 크기",
            Self::Slide(Bar::LeverPlace) => "마스콘 위치",
            Self::Slide(Bar::Pad) => "이동 단추 크기",
            Self::Slide(Bar::Look) => "둘러보기 감도",
            Self::PlainSizes => "조작 크기 기본값",
            Self::Choose(c) => match c {
                Choice::Region => "수도권 전철 노선",
                Choice::Car => "1호선 차량",
                Choice::Route => "운행 계통",
                Choice::Station => "출발역",
                Choice::Day => "운행일",
                Choice::Kind => "열차 종류",
                Choice::Light => "시간대",
                Choice::Quality => "그래픽",
                Choice::Upscale => "업스케일링",
                Choice::Notch => "노치 방향",
                Choice::Turn => "화면 방향",
                Choice::Operator => "운영사",
                Choice::Preset => "프리셋",
            },
            Self::Word(Word::Korean) => "한글 이름",
            Self::Word(Word::English) => "영문 이름",
            Self::Word(Word::Preset) => "프리셋 이름",
            Self::Fly(way) => match way {
                Fly::Forward => "앞으로",
                Fly::Back => "뒤로",
                Fly::Left => "왼쪽",
                Fly::Right => "오른쪽",
                Fly::Up => "상승",
                Fly::Down => "하강",
                Fly::Crouch => "웅크리기",
                Fly::Run => "뛰기",
            },
            Self::Pace(true) => "나는 속도 높이기",
            Self::Pace(false) => "나는 속도 줄이기",
            Self::Talk => "관제에 물어보기",
            Self::ResetCamera => "시점 초기화",
            Self::Forget => "저장한 운행 지우기",
            Self::Toggle(Toggle::Fps) => "FPS 표시",
            Self::Toggle(Toggle::Debug) => "디버그 모드",
            Self::Toggle(Toggle::MouseLook) => "마우스로 둘러보기",
            Self::Toggle(Toggle::LookFlip) => "마우스 위아래 뒤집기",
            Self::Toggle(Toggle::LookAlong) => "끌기 방향 반대로",
            _ => return None,
        })
    }
}

impl Interface {
    fn words(&self, index: usize, out: &mut Vec<String>) {
        let n = &self.tree.nodes[index];
        if let Content::Text(items) = &n.content {
            let line: String = items.iter().flat_map(|i| i.chars.iter()).collect();
            out.push(line.trim().to_owned());
        }
        n.children.iter().for_each(|&c| self.words(c, out));
    }
    pub(super) fn label(&self, act: Act, index: usize) -> String {
        if let Some(Open::TrainMap(board)) = &self.open {
            let en = board.english();
            match act {
                Act::CloseSheet if en => return "Close".into(),
                Act::Traffic(Traffic::Zoom(true)) => return if en { "Zoom in" } else { "확대" }.into(),
                Act::Traffic(Traffic::Zoom(false)) => return if en { "Zoom out" } else { "축소" }.into(),
                Act::Traffic(Traffic::Language) => return if en { "한국어" } else { "English" }.into(),
                Act::Traffic(Traffic::Branch) => {
                    let mut words = Vec::new();
                    self.words(index, &mut words);
                    let label = if en { "Choose branch" } else { "갈래 선택" };
                    return format!("{label} · {}", words.join(" ").trim_end_matches(" ▾"));
                }
                _ => (),
            }
        }
        if let Act::Group(i) = act {
            return self.catalog.routes[usize::from(i)].name.clone();
        }
        if act == Act::Hide && self.bare {
            return "계기판 표시".into();
        }
        if act == Act::Sound && self.screen == Screen::Start {
            return "음소거".into();
        }
        if act == Act::Help && self.screen != Screen::Start {
            return "조작법".into();
        }
        if let Some(name) = act.name() {
            return name.into();
        }
        if let (Act::Mark(i) | Act::NoMark(i), Some(Open::Names(sheet))) = (act, &self.open) {
            let place = sheet.names.places.get(usize::from(i)).map_or("", |p| p.name);
            return format!("{place} {}", if matches!(act, Act::Mark(_)) { "그림 고르기" } else { "그림 지우기" });
        }
        let mut words = Vec::new();
        self.words(index, &mut words);
        words.retain(|w| !w.is_empty());
        if words.is_empty() {
            // Only a picture, where the window is narrow.
            let tip = act.tip(self.prefs.pull_power).unwrap_or_default();
            return tip.rsplit_once(" (").map_or(tip, |t| t.0).into();
        }
        words.join(" ")
    }
    /// Controls and texts which can be seen, in reading order. What lies
    /// under a sheet, a list or a menu is left out.
    pub fn elements(&self) -> Vec<Element> {
        self.collect(false, false).into_iter().map(|e| e.1).collect()
    }
    /// For a screen reader, which goes through the whole list and shows what
    /// it has come to (`show`).
    pub fn all_elements(&self) -> Vec<Element> {
        self.collect(false, true).into_iter().map(|e| e.1).collect()
    }
    /// `tab`: in the order of the Tab key. `hidden`: with those which are
    /// scrolled out of their list. Each with its node, if it has one.
    fn collect(&self, tab: bool, hidden: bool) -> Vec<(Option<usize>, Element)> {
        let nodes = &self.tree.nodes;
        // The topmost cover, whose content comes after it. The Tab key also
        // goes through the instruments under a menu, as in the page.
        let covers = |n: &Node<Act>| (matches!(n.action, Some(Act::Around | Act::Options)) || !tab && n.action == Some(Act::Shade)) && !n.children.is_empty() && n.style.positioned();
        let from = nodes.iter().rposition(|n| covers(n) && n.style.z > 0).unwrap_or(0);
        let mut out = Vec::new();
        for (i, n) in nodes.iter().enumerate().skip(from + 1) {
            if from > 0 && !self.within(i, from) {
                continue;
            }
            let seen = self.visible(i);
            if !seen && !tab && !(hidden && self.listed(i)) {
                continue;
            }
            let rect = if seen { n.area() } else { self.rest(i) };
            let act = n.action.filter(|a| !a.silent());
            let Some(act) = act else {
                // The Tab key does not stop at the map.
                if !tab && n.action == Some(Act::Traffic(Traffic::Canvas))
                    && let Some(Open::TrainMap(board)) = &self.open
                {
                    out.push((None, Element {
                        id: Act::Traffic(Traffic::Canvas).id(), kind: "image", label: board.description().into(),
                        value: String::new(), rect, disabled: false, on: false, hidden: !seen,
                    }));
                    continue;
                }
                if n.action == Some(Act::Plan) && !tab {
                    out.push((None, Element { id: Act::Plan.id(), kind: "image", label: "수도권 전철 지도".into(), value: String::new(), rect, disabled: false, on: false, hidden: !seen }));
                    continue;
                }
                // Texts outside of controls.
                if matches!(n.content, Content::Text(_)) && !self.in_control(i) {
                    let mut words = Vec::new();
                    self.words(i, &mut words);
                    let label = words.concat();
                    if !label.is_empty() {
                        let id = id(&format!("text {i}"));
                        out.push((None, Element { id, kind: "text", label, value: String::new(), rect, disabled: false, on: false, hidden: !seen }));
                    }
                }
                continue;
            };
            let (kind, value) = match &n.content {
                Content::Field(Field::Select(v)) => ("select", v.clone()),
                Content::Field(Field::Time(v, _)) => ("time", v.clone()),
                Content::Field(Field::Text { value, .. }) => ("field", value.clone()),
                Content::Field(Field::Range { .. }) if act == Act::Slide(Bar::Fall) => ("range", (self.falling)(&self.prefs.weather, self.prefs.fall)),
                Content::Field(Field::Range { .. }) if act == Act::Slide(Bar::Lever) => ("range", format!("{}%", self.prefs.lever_size)),
                Content::Field(Field::Range { .. }) if act == Act::Slide(Bar::Pad) => ("range", format!("{}%", self.prefs.pad_size)),
                Content::Field(Field::Range { .. }) if act == Act::Slide(Bar::Look) => ("range", format!("{}%", self.prefs.look_speed)),
                Content::Field(Field::Range { value, .. }) => ("range", format!("{}%", (value * 100.).round())),
                _ if matches!(act, Act::Toggle(_)) => ("toggle", String::new()),
                _ => ("button", String::new()),
            };
            let label = self.label(act, i);
            // The name above a field is not read twice.
            if out.last().is_some_and(|(_, e): &(_, Element)| e.kind == "text" && e.label == label) {
                out.pop();
            }
            out.push((Some(i), Element { id: act.id(), kind, label, value, rect, disabled: !n.enabled, on: n.on, hidden: !seen }));
        }
        if from == 0
            && let Some(small) = self.small.as_ref().filter(|s| s.shown)
        {
            let texts = small.hud.texts().into_iter().enumerate();
            out.extend(texts.map(|(i, (label, a))| {
                let rect = [a.x, a.y, a.w, a.h];
                (None, Element { id: id(&format!("trip text {i}")), kind: "text", label, value: String::new(), rect, disabled: false, on: false, hidden: false })
            }));
            let spots = small.hud.spots().iter().filter(|s| !s.name.is_empty());
            out.extend(spots.map(|s| {
                let (rect, on) = ([s.area.x, s.area.y, s.area.w, s.area.h], s.on == Some(true));
                (None, Element { id: s.number(), kind: "button", label: s.name.clone(), value: String::new(), rect, disabled: !s.enabled, on, hidden: false })
            }));
        }
        out
    }
    /// The place of a node for the Tab key. The page has the choice of the
    /// branches behind all other instruments, but the results have it inside.
    pub(super) fn order(&self, i: usize) -> usize {
        let nodes = &self.tree.nodes;
        match nodes[i].action {
            // Those of the results are in their panel, above the shade.
            Some(Act::Branch(n)) => {
                let end = nodes.iter().position(|n| n.action == Some(Act::Shade)).unwrap_or(nodes.len());
                if i < end { end * 8 - 7 + usize::from(n).min(6) } else { i * 8 }
            }
            // In a small window it stands behind the station.
            Some(Act::Choose(Choice::Car)) => self.place(Act::Choose(Choice::Route)).map_or(i, |route| route.min(i)) * 8 - 1,
            _ => i * 8,
        }
    }
    /// Controls for the keyboard, in their order: the places, and how many
    /// before do the same.
    pub(super) fn reachable(&self) -> Vec<(usize, Act, usize)> {
        let mut out: Vec<(usize, Act, usize)> = Vec::new();
        for (i, e) in self.collect(true, true) {
            if let Some((i, act)) = i.and_then(|i| Some((i, self.tree.nodes[i].action?)))
                && !e.disabled
            {
                let twin = out.iter().filter(|o| o.1 == act).count();
                out.push((self.order(i), act, twin));
            }
        }
        out.sort_by_key(|o| o.0);
        out
    }
    fn parents(&self, index: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(Some(index), |&i| (i > 0).then(|| self.tree.nodes[i].parent)).skip(1)
    }
    fn within(&self, index: usize, outer: usize) -> bool {
        self.parents(index).any(|p| p == outer)
    }
    fn in_control(&self, index: usize) -> bool {
        self.parents(index).any(|p| self.tree.nodes[p].action.is_some_and(|a| !a.silent()))
    }
    /// The button row which stays at the lower end of a list, unless the
    /// node is in it.
    pub(super) fn foot(&self, list: usize, index: usize) -> Option<usize> {
        let stays = |i: &usize| self.tree.nodes[*i].style.position == Position::Sticky && self.within(*i, list);
        (list + 1..self.tree.nodes.len()).find(stays).filter(|&f| f != index && !self.within(index, f))
    }
    /// Left, top, right and lower edge of what the window and the lists
    /// around show.
    fn frame_of(&self, index: usize) -> [f32; 4] {
        let mut edge = [0., 0., self.window.width, self.window.height];
        for p in self.parents(index).filter(|&p| self.tree.nodes[p].style.overflow != Overflow::Visible) {
            let [x, y, w, h] = self.tree.nodes[p].area();
            let foot = self.foot(p, index).map_or(y + h, |f| self.tree.nodes[f].area()[1]);
            edge = [edge[0].max(x), edge[1].max(y), edge[2].min(x + w), edge[3].min(y + h).min(foot)];
        }
        edge
    }
    /// The lower edge of what is shown around a node.
    pub(super) fn low(&self, index: usize) -> f32 {
        self.frame_of(index)[3]
    }
    /// The nearest list around a node.
    pub(super) fn around(&self, index: usize) -> Option<Act> {
        self.parents(index).map(|p| &self.tree.nodes[p]).find(|n| n.style.overflow == Overflow::Scroll).and_then(|n| n.action)
    }
    /// Scrolling a list around it can bring it into view.
    fn listed(&self, index: usize) -> bool {
        let [_, _, w, h] = self.tree.nodes[index].area();
        let list = |p: usize| self.tree.nodes[p].style.overflow == Overflow::Scroll && self.tree.nodes[p].action.is_some();
        w >= 1. && h >= 1. && self.parents(index).any(list)
    }
    /// The middle can be seen.
    fn visible(&self, index: usize) -> bool {
        let [x, y, w, h] = self.tree.nodes[index].area();
        let (cx, cy) = (x + w / 2., y + h / 2.);
        let [left, top, right, low] = self.frame_of(index);
        w >= 1. && h >= 1. && cx >= left && cy >= top && cx < right && cy < low
    }
    /// The part which can be seen, or a narrow one at the edge.
    fn rest(&self, index: usize) -> [f32; 4] {
        let [x, y, w, h] = self.tree.nodes[index].area();
        let [left, top, right, low] = self.frame_of(index);
        let cut = |from: f32, size: f32, low: f32, high: f32| {
            let start = from.clamp(low, (high - 1.).max(low));
            (start, ((from + size).min(high) - start).max(1.))
        };
        let ((x, w), (y, h)) = (cut(x, w, left, right), cut(y, h, top, low));
        [x, y, w, h]
    }
    /// Scroll an element into view, by its number.
    pub fn show(&mut self, number: u32) {
        let is = |(i, n): (usize, &Node<Act>)| match n.action.filter(|&a| !a.silent() || a == Act::Plan) {
            Some(act) => act.id() == number,
            None => matches!(n.content, Content::Text(_)) && id(&format!("text {i}")) == number,
        };
        let found = self.tree.nodes.iter().enumerate().position(is);
        if let Some(i) = found.filter(|&i| !self.visible(i)) {
            self.reveal_node(i, true);
        }
    }
    /// Press a control by its number, as with a finger on its middle.
    pub fn activate(&mut self, id: u32) -> bool {
        let now = self.now;
        if let Some((hud, _)) = self.controls()
            && let Some(part) = hud.spots().iter().find(|s| s.enabled && s.number() == id).map(|s| s.part)
        {
            hud.tap(part, now);
            let commands = std::mem::take(&mut hud.commands);
            self.requests.extend(commands.into_iter().map(super::Request::Touch));
            return true;
        }
        let found = self.tree.nodes.iter().rfind(|n| n.enabled && n.action.is_some_and(|a| !a.silent() && a.id() == id));
        let Some([x, y, w, h]) = found.map(Node::area) else { return false };
        let finger = u64::MAX;
        for phase in [Phase::Down, Phase::Up] {
            self.point(phase, finger, x + w / 2., y + h / 2., true);
        }
        true
    }
}
