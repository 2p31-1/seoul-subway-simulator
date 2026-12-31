//! One immutable pause, shared by the map, the calls and the time–distance diagram.
pub mod data;
mod diagram;
mod geography;
#[cfg(feature = "map-test")]
pub use geography::{compare_headings, take_first_paint};
mod plan;

use crate::{
    act::Act,
    canvas::{color::{Color, css}, surface::Image},
    core::{Fit, Picture, Ui, style::*},
    icons,
    start::{Space, catalog::{Catalog, Route}, map::Map},
};
use data::{Role, Snapshot, Source, Train};
use diagram::Diagram;
use geography::Geography;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Map,
    Plan,
    Graph,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Tab(Tab),
    Language,
    Branch,
    Route(usize),
    All,
    Near,
    Mine,
    List,
    Select(usize),
    Zoom(bool),
    Stops,
    Kinds,
    Day,
    Canvas,
    Rows,
    Picker,
    Info,
}

use Control as C;

enum Chooser {
    Branches,
    Trains(Vec<usize>),
}

pub(crate) struct Board {
    data: Snapshot,
    tab: Tab,
    branch: usize,
    selected: usize,
    en: bool,
    stops: bool,
    compare: bool,
    /// Choosing or dismissing a candidate must not move the current selection.
    list: Option<Chooser>,
    center_next: bool,
    prepared: Option<plan::Prepared>,
    geography: Geography,
    graph: Diagram,
    size: [f64; 2],
    image: Option<Image>,
    version: u64,
}

const PANEL: Color = css("#152231");
const MUTED: Color = css("#b0c3d6");
const HI: Color = css("#d8f77c");
const GOLD: Color = css("#ffdf74");
const TEXT: Type = Type::new(14., 500., PAPER).line(1.28).tabular();

fn tr<'a>(en: bool, ko: &'a str, english: &'a str) -> &'a str {
    if en { english } else { ko }
}

fn name(route: &Route, at: usize, en: bool) -> &str {
    route.stops.get(at).map_or("—", |s| tr(en && !s.en.is_empty(), &s.name, &s.en))
}

fn clock(sec: f64) -> String {
    let s = sec.floor() as i64;
    format!("{:02}:{:02}:{:02}{}", s.div_euclid(3600).rem_euclid(24), s.div_euclid(60).rem_euclid(60), s.rem_euclid(60), if s >= 86400 { " +1" } else { "" })
}

fn kind(t: &Train, en: bool) -> &str {
    if t.kind.is_empty() { return "—" }
    if !en { return &t.kind }
    match t.kind.as_str() {
        s if s.contains("특급") => "Limited express",
        s if s.contains("급행") => "Express",
        s if s.contains("직통") => "Nonstop",
        s if s.starts_with("일반") || s == "완행" => "Local",
        other => other,
    }
}

fn title(t: &Train, catalog: &Catalog, en: bool) -> String {
    let route = &catalog.routes[t.route];
    let dest = if t.dest.is_empty() { "—" } else if en {
        match t.dest.as_str() {
            "내선순환" => "Inner loop",
            "외선순환" => "Outer loop",
            "응암순환" => "Eungam loop",
            dest => route.stops.iter().position(|s| s.name == dest.trim_end_matches('행')).map_or(dest, |i| name(route, i, true)),
        }
    } else { &t.dest };
    let tag = match t.role {
        Role::Player => tr(en, "내 열차", "Mine"),
        Role::Ahead => tr(en, "앞", "Ahead"),
        Role::Behind => tr(en, "뒤", "Behind"),
        Role::Meeting => tr(en, "맞은편", "Oncoming"),
        Role::Passing => tr(en, "추월", "Overtaking"),
        Role::Other => "",
    };
    let number = if t.number.is_empty() { "—" } else { &t.number };
    format!("{tag} {number} · {} → {dest}", kind(t, en)).trim_start().into()
}

fn button(ui: &mut Ui<Act>, control: C, title: &str, on: bool, weight: f32) {
    let action = Act::Traffic(control);
    let color = if on { HI } else { ui.fade(action, css("#25374b"), css("#38516c")) };
    let style = Style { min: [Px(44.), Auto], ..MIDDLE.height(44.).flexible(weight).pad(sides(0., 2.)).round(9.).fill(color) };
    let text = Type::new(13., 650., if on { css("#16200c") } else { PAPER }).line(1.18);
    ui.on(on).control(action, true, style, |ui| {
        ui.text(Style { text_align: Align::Center, wrap: Wrap::WordsAnywhere, ..BLOCK.text(text) }, title);
    });
}

fn words(ui: &mut Ui<Act>, text: &str, style: Type) {
    ui.text(Style { wrap: Wrap::WordsAnywhere, ..BLOCK.text(style).fixed() }, text);
}

fn scrolling(ui: &mut Ui<Act>, control: C, height: f32, scroll: f32) -> usize {
    let frame = if control == C::Rows {
        Style { min: [Auto, Px(1.)], ..COLUMN.flexible(1.) }
    } else { COLUMN.height(height).fixed() };
    let style = Style { overflow: Overflow::Scroll, ..frame.full_width() };
    let list = ui.solid(Act::Traffic(control), style, |_| ());
    ui.tree.nodes[list].scroll = scroll;
    ui.tree.reopen(list);
    list
}

impl Board {
    pub(crate) fn new(data: Snapshot) -> Self {
        let selected = data.player;
        let branch = data.trains[selected].route;
        Self {
            data, selected, branch, tab: Tab::Map, en: false, stops: false, compare: false,
            list: None, center_next: true, prepared: None, geography: Geography::default(), graph: Diagram::default(),
            size: [0.; 2], image: None, version: 0,
        }
    }

    pub(crate) fn english(&self) -> bool { self.en }

    pub(crate) fn description(&self) -> &'static str {
        match self.tab {
            Tab::Map => tr(self.en, "열차 위치 지도 · 목록에서 열차 선택", "Train positions · select a train from the list"),
            Tab::Graph => tr(self.en, "열차 다이어그램 · 가로는 시각, 세로는 역 사이 거리", "Train graph · time horizontally, distance vertically"),
            Tab::Plan => tr(self.en, "정차·통과 계획표", "Stops & passes"),
        }
    }

    pub(crate) fn zoom(&mut self, factor: f64, point: [f64; 2]) {
        match self.tab {
            Tab::Map => self.geography.zoom(factor, point),
            Tab::Graph => self.graph.zoom(factor, point),
            Tab::Plan => return,
        }
        self.image = None;
    }

    pub(crate) fn pan(&mut self, dx: f64, dy: f64) {
        match self.tab {
            Tab::Map => self.geography.pan(dx, dy),
            Tab::Graph => self.graph.pan(dx, dy),
            Tab::Plan => return,
        }
        self.image = None;
    }

    pub(crate) fn back(&mut self) -> bool {
        self.list.take().is_some()
    }

    pub(crate) fn picking(&self) -> bool { self.list.is_some() }

    fn select(&mut self, i: usize, open_plan: bool) {
        let Some(t) = self.data.trains.get(i) else { return };
        if self.data.routes.contains(&t.route) {
            self.branch = t.route;
        }
        if open_plan { self.tab = Tab::Plan; }
        if self.selected != i { self.stops = false; }
        self.selected = i;
        self.list = None;
        self.compare = false;
        self.center_next = true;
        self.image = None;
    }

    fn pick_mark(&mut self, ids: Vec<usize>) {
        match ids.as_slice() {
            [] => (),
            &[i] => self.select(i, false),
            _ => self.list = Some(Chooser::Trains(ids)),
        }
    }

    pub(crate) fn choose(&mut self, c: C, point: [f64; 2]) {
        self.prepared = None;
        match c {
            C::Canvas if self.tab == Tab::Map => {
                let candidates = self.geography.hit(point);
                self.pick_mark(candidates);
            }
            C::Canvas if self.tab == Tab::Graph => {
                if let Some(i) = self.graph.hit(point) { self.select(i, true) }
            }
            C::Tab(tab) => {
                self.tab = tab;
                self.list = None;
                if tab == Tab::Plan {
                    self.center_next = true;
                    let route = self.data.trains[self.selected].route;
                    if self.branch != route && self.data.routes.contains(&route) {
                        self.compare = true;
                    }
                }
            }
            C::Language => self.en = !self.en,
            C::Branch => {
                self.list = if matches!(self.list, Some(Chooser::Branches)) { None }
                    else { Some(Chooser::Branches) };
            }
            C::Route(route) if self.data.routes.contains(&route) => {
                let changed = self.branch != route;
                self.branch = route;
                self.list = None;
                if changed {
                    self.compare = self.data.trains[self.selected].route != route;
                    self.center_next = true;
                    self.graph.reset();
                }
            }
            C::Select(i) => self.select(i, true),
            C::Mine => {
                self.select(self.data.player, false);
                if self.tab == Tab::Map { self.geography.near(self.data.trains[self.selected].pos) }
                if self.tab == Tab::Graph { self.graph.reset() }
            }
            C::All => {
                if self.tab == Tab::Map { self.geography.reset() } else { self.graph.reset() }
            }
            C::Near => self.geography.near(self.data.trains[self.data.player].pos),
            C::Day => self.graph.day(),
            C::Zoom(inward) => self.zoom(if inward { 1.5 } else { 1. / 1.5 }, self.size.map(|s| s * 0.5)),
            C::List => {
                if !self.back() {
                    let mut ids: Vec<_> = self.data.trains.iter().enumerate().filter_map(|(i, t)| t.pos.map(|_| i)).collect();
                    ids.sort_by_key(|&i| match self.data.trains[i].role {
                        Role::Player => 0, Role::Ahead => 1, Role::Behind => 2, Role::Meeting | Role::Passing => 3, Role::Other => 4,
                    });
                    self.list = Some(Chooser::Trains(ids));
                }
            }
            C::Stops => { self.stops = !self.stops; self.center_next = true; }
            C::Kinds => {
                if self.compare { self.select(self.selected, false); }
                else { self.compare = true; }
                self.center_next = true;
            }
            _ => return,
        }
        self.image = None;
    }

    fn branch_name(&self, catalog: &Catalog, compact: bool) -> String {
        let r = &catalog.routes[self.branch];
        let last = name(r, r.stops.len().saturating_sub(1), self.en);
        let branch = match r.code.as_str() {
            "K2" => tr(self.en, "순환", "Loop"),
            "K9X" => tr(self.en, "급행", "Express"),
            _ => last,
        };
        let line = tr(self.en, &r.name, &r.code);
        if self.data.routes.len() == 1 { return line.into(); }
        if compact { format!("{branch} ▾") } else { format!("{line} · {branch} ▾") }
    }

    fn tabs(&self, ui: &mut Ui<Act>) {
        for (tab, ko, en, weight) in [
            (Tab::Map, "지도", "Map", 0.8),
            (Tab::Plan, "정차·통과 계획표", "Stops & passes", 1.65),
            (Tab::Graph, "다이어그램", "Train graph", 1.25)
        ] {
            button(ui, C::Tab(tab), tr(self.en, ko, en), self.tab == tab && self.list.is_none(), weight);
        }
    }

    fn tools(&self, ui: &mut Ui<Act>) {
        let en = self.en;
        let mine = tr(en, "내 열차로", "Mine");
        let list = tr(en, "목록", "List");
        if self.list.is_some() {
            button(ui, C::List, tr(en, "돌아가기", "Back"), false, 1.);
            button(ui, C::Mine, mine, false, 1.);
        } else if self.tab == Tab::Plan {
            button(ui, C::Kinds, if self.compare { tr(en, "이 열차", "Train") } else { tr(en, "종별 비교", "By type") }, self.compare, 1.25);
            if !self.compare { button(ui, C::Stops, tr(en, "정차역만 보기", "Stops only"), self.stops, 1.8); }
            button(ui, C::Mine, mine, false, 1.15);
            button(ui, C::List, list, false, 1.);
        } else {
            let graph = self.tab == Tab::Graph;
            button(ui, C::All, if graph { tr(en, "1시간", "Hour") } else { tr(en, "전체", "All") }, false, 1.);
            if graph { button(ui, C::Day, tr(en, "하루", "Day"), false, 1.15); }
            else { button(ui, C::Near, tr(en, "내 둘레", "Nearby"), false, 1.15); }
            button(ui, C::Mine, mine, false, 1.35);
            button(ui, C::List, list, false, 1.);
            button(ui, C::Zoom(false), "−", false, 0.85);
            button(ui, C::Zoom(true), "+", false, 0.85);
        }
    }

    fn branches(&self, ui: &mut Ui<Act>, catalog: &Catalog, h: f32, scroll: f32) {
        let list = scrolling(ui, C::Picker, h, scroll);
        for &id in &self.data.routes {
            let r = &catalog.routes[id];
            let row = Act::Traffic(C::Route(id));
            let on = id == self.branch;
            let fill = if on { css("#264536") } else { ui.fade(row, PANEL, css("#273e52")) };
            let style = Style { min: [Auto, Px(48.)], ..COLUMN.pad(sides(9., 14.)).gaps(4.).fill(fill).line(0.5, css("#2d4359")).fixed() };
            ui.on(on).control(row, true, style, |ui| {
                let title = tr(self.en, &r.name, &r.code);
                let ends = if r.circular() { tr(self.en, "순환선", "Loop").into() }
                    else { format!("{} ↔ {}", name(r, 0, self.en), name(r, r.stops.len().saturating_sub(1), self.en)) };
                let mark = if on { "✓ " } else { "" };
                words(ui, &format!("{mark}{title} · {ends}"), TEXT.color(if on { HI } else { PAPER }));
            });
        }
        ui.tree.leave(list);
    }

    fn train_list(&self, ui: &mut Ui<Act>, catalog: &Catalog, ids: &[usize], h: f32, scroll: f32) {
        let list = scrolling(ui, C::Picker, h, scroll);
        for &i in ids {
            let t = &self.data.trains[i];
            let row = Act::Traffic(C::Select(i));
            let on = i == self.selected;
            let fill = if on { css("#264536") } else { ui.fade(row, PANEL, css("#273e52")) };
            let style = Style { min: [Auto, Px(48.)], ..COLUMN.pad(sides(9., 14.)).gaps(4.).fill(fill).line(0.5, css("#2d4359")).fixed() };
            ui.on(on).control(row, true, style, |ui| {
                words(ui, &title(t, catalog, self.en), TEXT.color(if on { HI } else { PAPER }));
                words(ui, &self.reading(t, catalog), TEXT.color(MUTED).size(13.));
            });
        }
        ui.tree.leave(list);
    }

    fn reading(&self, t: &Train, catalog: &Catalog) -> String {
        let en = self.en;
        if t.pos.is_none() { return tr(en, "지금은 운행하지 않습니다", "Not running now").into(); }
        let next = t.next.and_then(|i| t.calls.get(i)).map_or("—", |s| name(&catalog.routes[t.route], s.stop, en));
        let lag = t.delay.map_or_else(|| "—".into(), |s| {
            let qualifier = if t.delay_estimated { tr(en, " 추정", " est.") } else { "" };
            format!("{:+}{}{qualifier}", s.round() as i64, tr(en, "초", "s"))
        });
        let speed = t.speed.map_or_else(|| "—".into(), |m| format!("{:.0} km/h", m * 3.6));
        let source = match t.source {
            Source::Player => tr(en, "운행 기록", "Player"),
            Source::Signal => tr(en, "신호", "Signal"),
            Source::Scene => tr(en, "운행 중", "In game"),
            Source::Timetable => tr(en, "시각표 추정", "Timetable estimate"),
            Source::Interval => tr(en, "간격 추정", "Interval estimate"),
        };
        let mut line = format!("{} {next} · {} {lag} · {speed} · {source}", tr(en, "다음", "Next"), tr(en, "지연", "Delay"));
        if matches!(t.role, Role::Ahead | Role::Behind) {
            let distance = t.gap.map_or_else(|| "—".into(), |d| format!("{d:.0} m"));
            let gap = t.headway.map_or_else(|| "—".into(), |s| format!("{s:.0}{}", tr(en, "초", "s")));
            line.push_str(&format!(" · {distance} · {} {gap}", tr(en, "계획 간격", "Scheduled gap")));
        }
        line
    }

    fn info(&self, ui: &mut Ui<Act>, catalog: &Catalog, h: f32, scroll: f32) {
        let list = scrolling(ui, C::Info, h, scroll);
        let t = &self.data.trains[self.selected];
        ui.add(COLUMN.pad(sides(7., 12.)).gaps(4.).fixed(), |ui| {
            words(ui, &title(t, catalog, self.en), TEXT.color(GOLD).size(15.));
            words(ui, &self.reading(t, catalog), TEXT.color(MUTED).size(13.));
            if !self.data.routes.contains(&t.route) || t.route != self.branch {
                words(ui, tr(self.en, "선택한 열차의 갈래가 다릅니다", "Train on another branch"), TEXT.color(GOLD));
            }
            if self.tab == Tab::Graph {
                words(ui, tr(self.en, "굵은 선은 내 열차 · 흰색은 실제 주행", "Bold · my train   White · recorded"), TEXT.color(MUTED).size(13.));
            }
            if self.data.partial_history {
                words(ui, tr(self.en, "내 열차의 주행 기록은 일부 구간만 있습니다", "Only part of my trip was recorded"), TEXT.color(GOLD).size(13.));
            }
        });
        ui.tree.leave(list);
    }

    fn chart(&mut self, ui: &mut Ui<Act>, catalog: &Catalog, map: &Map, w: f32, h: f32) {
        let size = [f64::from(w), f64::from(h)];
        if size != self.size {
            self.image = None;
            self.size = size;
        }
        if self.image.is_none() {
            let image = if self.tab == Tab::Graph {
                self.graph.draw(size, &self.data, catalog, self.selected, self.branch, self.en)
            } else {
                self.geography.draw(size, &self.data, catalog, map, self.selected, self.branch, self.en)
            };
            self.image = Some(image);
            self.version = self.version.wrapping_add(1);
        }
        let picture = Picture::Image {
            image: self.image.as_ref().unwrap().clone(), version: self.version,
            fit: Fit::Fill, brightness: 1., shadow: Shadow::NONE,
        };
        let id = ui.picture(BLOCK.width(w).height(h).fixed(), picture);
        ui.tree.nodes[id].action = Some(Act::Traffic(C::Canvas));
    }

    pub(crate) fn show(&mut self, ui: &mut Ui<Act>, catalog: &Catalog, map: &Map, space: &Space, scroll: f32, info: f32) -> Option<(usize, usize)> {
        let [top, right, bottom, left] = space.insets;
        let width = (space.width - left - right).clamp(1., 1440.);
        let height = (space.height - top - bottom).clamp(1., 1050.);
        let cover = Style { z: 50, align: Align::Center, justify: Align::Center, ..BLOCK.absolute_at([Px(0.); 4]).pad(space.insets).fill(css("#0a121d")) };
        let root = ui.tree.enter(cover);
        ui.tree.nodes[root].action = Some(Act::Around);
        let panel = ui.tree.enter(Style { overflow: Overflow::Hidden, ..COLUMN.width(width).height(height).fixed().fill(PANEL) });
        ui.tree.nodes[panel].action = Some(Act::Sheet);
        let wide = width >= 630.;
        let row = ROW.height(48.).pad(sides(2., 4.)).gaps(4.).fixed();
        ui.add(row, |ui| {
            ui.control(Act::CloseSheet, true, MIDDLE.square(44.).fixed(), |ui| { ui.icon(icons::X, 18., WHITE); });
            let label = self.branch_name(catalog, width < 400. || wide && width < 860.);
            if self.data.routes.len() > 1 {
                button(ui, C::Branch, &label, matches!(self.list, Some(Chooser::Branches)), 1.6);
            } else {
                ui.add(MIDDLE.flexible(1.6), |ui| words(ui, &label, TEXT));
            }
            ui.say(TEXT.color(HI), &clock(self.data.now));
            if wide { self.tabs(ui); }
            button(ui, C::Language, tr(self.en, "EN", "한글"), self.en, 0.63);
        });
        if !wide { ui.add(row, |ui| self.tabs(ui)); }
        ui.add(row, |ui| self.tools(ui));
        let mut h = height - if wide { 96. } else { 144. };
        if self.data.timetable_missing || self.data.estimated {
            ui.add(MIDDLE.height(24.).fixed(), |ui| {
                let note = if self.data.timetable_missing {
                    tr(self.en, "노선 전체 시간표를 불러오지 못했습니다", "Line timetable unavailable")
                } else {
                    tr(self.en, "시간표가 없어 배차 간격으로 위치를 추정합니다", "Positions estimated from service intervals")
                };
                ui.say(TEXT.size(12.).color(GOLD), note);
            });
            h -= 24.;
        }
        let h = h.max(1.);
        let mut center = None;
        if let Some(Chooser::Trains(ids)) = &self.list {
            self.train_list(ui, catalog, ids, h, scroll);
        } else if matches!(self.list, Some(Chooser::Branches)) {
            self.branches(ui, catalog, h, scroll);
        } else if self.tab == Tab::Plan {
            center = self.plan(ui, catalog, h, scroll);
        } else {
            let beside = width >= 540. && (width >= 720. || height <= 440.);
            if beside {
                let side = (0.3 * width).clamp(196., 310.);
                ui.add(ROW.height(h).fixed(), |ui| {
                    self.chart(ui, catalog, map, width - side, h);
                    ui.add(COLUMN.width(side).fixed(), |ui| self.info(ui, catalog, h, info));
                });
            } else {
                let side = (h * 0.24).clamp(62., 98.).min(h / 2.);
                self.chart(ui, catalog, map, width, h - side);
                self.info(ui, catalog, side, info);
            }
        }
        ui.tree.leave(panel);
        ui.tree.leave(root);
        center
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen() -> Board {
        Board::new(Snapshot {
            routes: vec![0, 1],
            trains: vec![
                Train { role: Role::Player, ..Default::default() },
                Train { route: 1, ..Default::default() },
                Train::default(),
            ],
            ..Default::default()
        })
    }

    #[test]
    fn overlapping_marks_do_not_commit_a_choice_on_cancel() {
        let mut b = frozen();
        b.pick_mark(vec![1, 2]);
        assert!(b.picking());
        assert!(b.back());
        assert_eq!((b.selected, b.branch, b.tab), (0, 0, Tab::Map));
        b.pick_mark(vec![1, 2]);
        b.choose(C::Select(1), [0.; 2]);
        assert_eq!((b.selected, b.branch, b.tab), (1, 1, Tab::Plan));
        assert!(!b.picking() && !b.compare);
        b.choose(C::Tab(Tab::Map), [0.; 2]);
        b.pick_mark(vec![2]);
        assert_eq!((b.selected, b.branch, b.tab), (2, 0, Tab::Map));
    }

    #[test]
    fn comparing_another_branch_keeps_the_train_and_returns_to_its_plan() {
        let mut b = frozen();
        b.choose(C::Tab(Tab::Plan), [0.; 2]);
        b.choose(C::Branch, [0.; 2]);
        b.choose(C::Route(99), [0.; 2]);
        assert!(b.picking());
        assert_eq!(b.branch, 0);
        b.choose(C::Route(1), [0.; 2]);
        assert!(!b.picking() && b.compare);
        assert_eq!((b.selected, b.branch), (0, 1));
        b.choose(C::Kinds, [0.; 2]);
        assert!(!b.compare);
        assert_eq!((b.selected, b.branch), (0, 0));
    }

    #[test]
    fn train_clock_waits_for_the_actual_second_across_midnight() {
        assert_eq!(clock(86_399.9999), "23:59:59");
        assert_eq!(clock(86_400.0001), "00:00:00 +1");
    }

    #[test]
    fn interval_identity_is_private_and_an_inferred_delay_is_marked() {
        let b = frozen();
        let t = Train { source: Source::Interval, interval_id: Some(61789), delay: Some(15.), delay_estimated: true,
            pos: Some([0., 0.]), ..Default::default() };
        let catalog = Catalog::new(vec![Route::default()]);
        assert!(!title(&t, &catalog, false).contains("61789"));
        assert!(b.reading(&t, &catalog).contains("+15초 추정"));
    }
}
