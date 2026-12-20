//! Trains of a day at a station.
use super::*;
use crate::{
    canvas::surface::Image,
    core::{Fit, Picture, Span},
};

/// A train of the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// "07:02:30"
    pub time: String,
    pub kind: String,
    pub local: bool,
    /// "오금행 · 수서 대피"
    pub text: String,
    pub number: String,
}
pub struct Table<'a> {
    pub station: &'a str,
    pub way: &'a str,
    pub holiday: bool,
    pub kind: &'a str,
    pub time: &'a str,
    pub typed: Option<usize>,
    /// The branch whose trains share the first part of the route.
    pub other: Option<&'a str>,
    pub chart: Option<(Image, u64)>,
    pub rows: &'a [Row],
    /// The train of the bright line.
    pub active: usize,
    /// The rows are the last trains, all before the wanted time.
    pub over: bool,
    /// Instead of the rows.
    pub message: Option<&'a str>,
    pub touch: bool,
    pub scroll: f32,
}
/// Size of the diagram in points.
pub fn chart_size(s: &Space) -> [f32; 2] {
    let wide = (0.94 * s.width).min(690.).min(s.width - 34.);
    if s.small() { [wide - 26., (0.25 * s.height).clamp(150., 225.)] } else { [wide - 48., (0.27 * s.height).clamp(140., 245.)] }
}
/// Height of the sheet while it looks for trains, as Chromium lays it out on
/// screens with one and with two pixels per point.
pub(super) fn empty_height(s: &Space, grid: f32) -> f32 {
    let [title, notes, message] = if grid > 1. { [27., 15., 17.5] } else { [26., 16., 18.] };
    let chart = chart_size(s)[1];
    if s.small() {
        // Border and padding, title, fields, diagram, notes, message.
        let fields = if s.width > s.height { 44. } else { 95. };
        26. + 52. + fields + 13. + chart + notes + 12. + message
    } else {
        48. + title + 22. + 44. + 19. + chart + notes + 12. + message
    }
}
pub fn train_row_height(small: bool, grid: f32) -> f32 {
    let tall = line_height(Type::new(13., 400., WHITE), grid) + 25.;
    if small { tall.max(48.) } else { tall }
}

impl Table<'_> {
    pub(super) fn show(&self, ui: &mut Ui<Act>, space: &Space) {
        let small = space.small();
        title(ui, &format!("열차 시간표 · {} · {}", self.station, self.way), small);
        const FOUR: [Track; 4] = [Track::Share(1.); 4];
        const TWO: [Track; 2] = [Track::Share(1.); 2];
        let field = Style { min: [Px(0.), Auto], ..input(small) };
        // Phones on their side have room for a single row.
        let beside = small && space.width > space.height;
        let field = if beside { field.text(field.text.size(14.)) } else { field };
        let columns: &[Track] = if small && !beside { &TWO } else { &FOUR };
        let controls = ui.tree.enter(Style { columns, ..BLOCK.gaps(if small { 7. } else { 10. }).fixed() });
        crate::start::choice(ui, Choice::Day, field, if self.holiday { "휴일" } else { "평일" }.into());
        crate::start::choice(ui, Choice::Kind, field, self.kind.to_owned());
        ui.field(Act::TrainTime, field, Field::Time(self.time.to_owned(), self.typed));
        let pad = if small { sides(8., 3.) } else { all(11.) };
        ui.control(Act::Free, true, MIDDLE.pad(pad).round(10.).fill(css("#1e2b30")).line(1., css("#435243")), |ui| {
            ui.say(Type::new(13., 650., LIME), "자유 운행");
        });
        ui.tree.leave(controls);

        let (above, below) = if small { (10., 3.) } else { (15., 4.) };
        let place = Style { unmoved: !space.touch, ..BLOCK.full_width().height(chart_size(space)[1]).margin(above, 0., below, 0.).fixed() };
        let chart = match &self.chart {
            Some((image, version)) => {
                let picture = Picture::Image { image: image.clone(), version: *version, fit: Fit::Fill, brightness: 1., shadow: Shadow::NONE };
                ui.picture(place, picture)
            }
            None => ui.add(place, |_| ()),
        };
        ui.tree.nodes[chart].action = Some(Act::Chart);

        let t = Type::new(12., 400., css("#66c4f3"));
        let (warm, lime) = (t.color(css("#ff9265")), t.color(LIME));
        let shared = self.other.map(|o| format!("┄ {o} 공통 구간"));
        let second = match &shared {
            Some(s) => Span(s, t.color(css("#bb9de3"))),
            None => Span("급행·직통", warm),
        };
        let tail = if shared.is_some() { "" } else { "　·　대피는 시각표로 추정" };
        ui.rich(BLOCK.text(t).fixed(), &[Span("일반　", t), second, Span("　", t), Span("선택 열차", lime), Span(tail, t)]);
        if self.touch {
            let tip = Type::new(12., 400., css("#c1cddd"));
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(tip).margin(6., 0., 0., 0.).fixed() }, "탑승 가능한 열차의 선을 눌러 목록에서 찾으세요.");
        }
        self.list(ui, space);
    }
    fn list(&self, ui: &mut Ui<Act>, space: &Space) {
        let small = space.small();
        let share = if !small { 0.33 } else if space.width > space.height { 0.55 } else { 0.32 };
        let visible = share * space.height;
        let list = Style { max: [Auto, Px(visible)], overflow: Overflow::Scroll, unmoved: !space.touch, ..COLUMN.margin(12., 0., 0., 0.).fixed() };
        let list = ui.solid(Act::Trains, list, |_| ());
        ui.tree.nodes[list].scroll = self.scroll;
        ui.tree.reopen(list);
        if let Some(m) = self.message {
            ui.say(Type::new(14., 400., WHITE), m);
        }
        let mut above = 0.;
        if self.over {
            let t = Type::new(14., 400., css("#bfccdb")).line(1.85);
            ui.text(BLOCK.text(t).margin(14., 0., 14., 0.).fixed(), "막차 이전의 열차를 표시합니다.");
            above = 14. * 1.85 + 28.;
        }
        // Only rows which can be seen.
        let tall = train_row_height(small, ui.tree.grid);
        let last = (above + self.rows.len() as f32 * tall - visible).max(0.);
        let first = (((self.scroll.clamp(0., last) - above).max(0.) / tall) as usize).min(self.rows.len());
        let end = (first + (visible / tall) as usize + 2).min(self.rows.len());
        gap(ui, first as f32 * tall);
        for (i, row) in self.rows.iter().enumerate().take(end).skip(first) {
            self.row(ui, i, row, small);
        }
        gap(ui, (self.rows.len() - end) as f32 * tall);
        ui.tree.leave(list);
    }
    fn row(&self, ui: &mut Ui<Act>, i: usize, row: &Row, small: bool) {
        let act = Act::Train(i as u16);
        let on = i == self.active;
        let back = if on { css("#d9fc6512") } else { ui.fade(act, Color::CLEAR, css("#ffffff0f")) };
        let mut style = Style { border: [0., 0., 1., 0.], border_color: ROW_LINE, min: [Auto, if small { Px(48.) } else { Auto }], ..ROW.gaps(if small { 6. } else { 8. }).pad([12., 4., 12., if on { 9. } else { 4. }]).fill(back).fixed() };
        if on {
            style.shadow[0] = Shadow { inset: true, x: 3., color: LIME, ..Shadow::NONE };
        }
        ui.on(on).control(act, true, style, |ui| {
            let t = Type::new(13., 400., WHITE);
            ui.text(BLOCK.text(t.tabular()).fixed(), &row.time);
            let kind = t.size(12.).weight(700.).color(css(if row.local { "#66c4f3" } else { "#ff9265" }));
            ui.text(BLOCK.text(kind).fixed(), &row.kind);
            ui.text(Style { wrap: if small { Wrap::Words } else { Wrap::Normal }, ..BLOCK.text(t) }, &row.text);
            let number = t.size(13. / 1.2).color(MUTED);
            ui.text(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK.text(number).fixed() }, &row.number);
        });
    }
}
