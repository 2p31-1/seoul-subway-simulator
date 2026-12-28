//! Sheets over the start screen and the trip: search, timetable, settings
//! and instructions. Lists of choices, notes and the loading screen too.
pub mod diagram;
mod help;
mod names;
mod settings;
pub mod stations;
mod timetable;

use crate::{
    act::{Act, Choice, Named},
    canvas::{
        color::{Color, css},
        surface::Path,
    },
    core::{Field, Picture, Shape, Tree, style::*, widget::Ui},
    icons,
    start::{LIME, Space, catalog::Catalog},
};
pub use names::Sheet as NamesSheet;
pub use settings::Settings;
pub use timetable::{Row, Table, chart_size, train_row_height};

use std::rc::Rc;

const MUTED: Color = css("#a2b0c2");
const FIELD_EDGE: Color = css("#374556");
/// Fields of all sheets.
const INPUT: Style = Style {
    border: [1.; 4],
    border_color: FIELD_EDGE,
    radius: 10.,
    background: css("#1c2735"),
    padding: [0., 12., 0., 12.],
    text: Type::new(14., 400., WHITE),
    ..BLOCK
};
/// Row of a list of results with the line below it.
const ROW_LINE: Color = css("#ffffff16");

pub struct Search<'a> {
    pub catalog: &'a Catalog,
    pub text: &'a str,
    /// Position of the caret, and whether it is lit just now.
    pub caret: Option<(usize, bool)>,
    /// Characters which are marked.
    pub marked: Option<std::ops::Range<usize>>,
    /// The text goes into the field.
    pub focus: bool,
    /// Pairs of route and stop.
    pub found: &'a [(usize, usize)],
    pub scroll: f32,
}
pub enum Sheet<'a> {
    Search(Search<'a>),
    Stations(stations::Stations<'a>),
    Settings(&'a Settings<'a>),
    Names(NamesSheet<'a>),
    /// Instructions, with those for fingers.
    Help { touch: bool, pull_power: bool },
    Timetable(&'a Table<'a>),
}

/// The panel in the middle of a darkened window. `scroll` is the offset of
/// sheets which are taller than the window.
pub fn sheet(ui: &mut Ui<Act>, sheet: &Sheet, space: &Space, scroll: f32) {
    let &Space { width, height, insets, keyboard, .. } = space;
    let small = space.small();
    let wide = match sheet {
        Sheet::Timetable(_) => (0.94 * width).min(690.),
        Sheet::Settings(_) | Sheet::Names(_) => (0.94 * width).min(476.),
        _ => (0.92 * width).min(490.),
    };
    // The browser leaves some room around dialogs.
    let wide = wide.min(width - 34.);
    let above = height - keyboard - insets[0] - 12.;
    let tall = match sheet {
        _ if keyboard > 0. => (0.94 * height).min(above),
        _ if small => (0.94 * height).min(height - insets[0] - insets[2] - 12.),
        Sheet::Timetable(_) | Sheet::Settings(_) | Sheet::Names(_) => 0.92 * height,
        _ => height - 34.,
    };
    let shade = Style { justify: Align::Center, align: Align::Center, blur: 6., background: css("#020710a8"), z: 50, ..BLOCK.absolute_at([Px(0.); 4]) };
    let shade = if keyboard > 0. { shade.pad([insets[0], 0., keyboard, 0.]) } else { shade };
    let shade = ui.tree.enter(shade);
    ui.tree.nodes[shade].action = Some(Act::Around);
    let panel = Style {
        max: [Auto, Px(tall)],
        overflow: Overflow::Scroll,
        position: Position::Relative,
        // On phones all sheets start on a whole point.
        whole: space.touch && ui.scale > 1.,
        // The timetable opens before its trains are there. Its diagram and
        // its list are layers of their own, which do not follow.
        began: (matches!(sheet, Sheet::Timetable(_)) && !space.touch).then(|| (height - timetable::empty_height(space, ui.tree.grid)) / 2.),
        ..COLUMN.width(wide).pad(all(if small { 12. } else { 23. })).round(20.).line(1., css("#364252")).fill(css("#141e2b"))
    };
    let panel = ui.solid(Act::Sheet, panel, |_| ());
    ui.tree.nodes[panel].scroll = scroll;
    ui.tree.reopen(panel);
    match sheet {
        Sheet::Search(s) => search(ui, s, space),
        Sheet::Stations(s) => s.show(ui, space),
        Sheet::Settings(s) => s.show(ui, space),
        Sheet::Names(s) => s.show(ui, space),
        Sheet::Help { touch, pull_power } => help::show(ui, *touch, *pull_power, small),
        Sheet::Timetable(t) => t.show(ui, space),
    }
    // Last, so that it lies above the title.
    let (size, edge) = if small { (44., Px(12.)) } else { (18., Px(23.)) };
    let close = MIDDLE.square(size).absolute_at([edge, edge, Auto, Auto]);
    ui.control(Act::CloseSheet, true, close, |ui| {
        ui.icon(icons::X, 18., WHITE);
    });
    ui.tree.leave(panel);
    ui.tree.leave(shade);
}
fn title(ui: &mut Ui<Act>, text: &str, small: bool) {
    // The title keeps clear of the button.
    if small {
        let t = Type::new(17., 700., WHITE).line(1.35);
        ui.add(Style { min: [Auto, Px(44.)], ..ROW.margin(0., 44., 8., 0.).fixed() }, |ui| {
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(t) }, text);
        });
        return;
    }
    ui.text(BLOCK.text(Type::new(21., 700., WHITE)).margin(0., 18., 22., 0.).fixed(), text);
}

/// A field in the size of the window.
fn input(small: bool) -> Style {
    let field = INPUT.height(44.);
    if small { field.pad(sides(0., 6.)).text(field.text.size(16.)) } else { field }
}

fn search(ui: &mut Ui<Act>, s: &Search, space: &Space) {
    let small = space.small();
    title(ui, "역 검색", small);
    let field = Field::Text { value: s.text.to_owned(), placeholder: "서울역, 133, Seoul", caret: s.caret.map(|(at, lit)| (at, lit && s.marked.is_none())), marked: s.marked.clone() };
    let at = ui.field(Act::Query, input(small).fixed(), field);
    if s.focus {
        ui.tree.nodes[at].style.outline = Some((2., 2., css("#ffbd55")));
    }
    let visible = if small { 0.48 } else { 0.49 } * space.height;
    // All of the panel has room above the keyboard: without its padding, the
    // title, the field and the gap below it. At least one row is there.
    let rest = if small { 24. + 2. + 52. + 44. + 12. } else { 46. + 2. + 50. + 44. + 12. };
    let above = space.height - space.keyboard - space.insets[0] - 12. - rest;
    let visible = if space.keyboard > 0. { visible.min(above.max(56.)) } else { visible };
    let list = Style { max: [Auto, Px(visible)], overflow: Overflow::Scroll, ..COLUMN.margin(12., 0., 0., 0.) };
    let list = ui.solid(Act::Results, list, |_| ());
    ui.tree.nodes[list].scroll = s.scroll;
    ui.tree.reopen(list);
    if s.found.is_empty() {
        let t = Type::new(14., 400., css("#bfccdb")).line(1.85);
        ui.text(BLOCK.text(t).margin(14., 0., 14., 0.), "검색 결과가 없습니다.");
    }
    // Only rows which can be seen. The others are empty space.
    let (names, notes) = if small { (Type::new(15., 400., WHITE), 15.) } else { (Type::new(14., 400., WHITE), 14.) };
    let notes = Type::new(notes / 1.2, 400., MUTED);
    let heights = result_heights(s.catalog, s.found, small, ui.tree.grid);
    let from = s.scroll.clamp(0., (heights.iter().sum::<f32>() - visible).max(0.));
    let (mut first, mut above) = (0, 0.);
    while first < heights.len() && above + heights[first] <= from {
        above += heights[first];
        first += 1;
    }
    let (mut end, mut low) = (first, above);
    while end < heights.len() && low < from + visible {
        low += heights[end];
        end += 1;
    }
    gap(ui, above);
    for i in first..end {
        let (route, stop) = s.found[i];
        let r = &s.catalog.routes[route];
        let stop = &r.stops[stop];
        let act = Act::Result(i as u16);
        let back = ui.fade(act, Color::CLEAR, css("#ffffff0f"));
        let row = Style { border: [0., 0., 1., 0.], border_color: ROW_LINE, ..ROW.fill(back).fixed() };
        let row = if small { row.gaps(8.).pad(sides(9., 2.)) } else { row.gaps(8.).pad(sides(12., 4.)) };
        ui.control(act, true, row, |ui| {
            let tint = Color::parse(&r.color).unwrap_or(LIME);
            let short: String = r.name.chars().take(2).collect();
            let (size, letters) = badge(small);
            let two = !small && folded(&r.name);
            let around = COLUMN.width(size).height(if two { 2. * size } else { size }).fixed();
            let around = if two { Style { position: Position::Relative, ..around } } else { around.round(size).fill(tint) };
            ui.add(around, |ui| {
                if two {
                    let shape = Shape { path: ELLIPSE.with(Rc::clone), fill: Some(tint), stroke: None };
                    ui.picture(BLOCK.width(size).height(2. * size).absolute_at([Px(0.), Auto, Auto, Px(0.)]), Picture::Drawing { shapes: [shape].into(), size: [24., 48.] });
                }
                let line = Style { text_align: Align::Center, position: Position::Relative, ..BLOCK.width(size).text(letters) };
                if two {
                    short.chars().for_each(|c| _ = ui.text(line, &c.to_string()));
                } else {
                    ui.text(line, &short);
                }
            });
            let note = format!("{} · {}", stop.code, r.title);
            if small {
                ui.add(COLUMN.gaps(3.), |ui| {
                    ui.say(names, &stop.name);
                    ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(notes) }, &note);
                });
            } else {
                ui.say(names, &stop.name);
                ui.text(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK.text(notes) }, &note);
            }
        });
    }
    gap(ui, heights[end..].iter().sum());
    ui.tree.leave(list);
}
thread_local!(static ELLIPSE: Rc<Path> = Rc::new(crate::canvas::svg::path("M0 24a12 24 0 1 0 24 0a12 24 0 1 0-24 0Z")));
/// The badge of a route: its width and letters.
const fn badge(small: bool) -> (f32, Type) {
    let (size, letters) = if small { (30., 13.) } else { (24., 14.) };
    (size, Type { line: LineHeight::Px(size), ..Type::new(letters, 700., WHITE) })
}
/// Two syllables are wider than the badge, so that the page breaks them into
/// two lines and draws an ellipse.
fn folded(name: &str) -> bool {
    name.chars().take(2).filter(|c| !c.is_ascii()).count() == 2
}
fn result_heights(catalog: &Catalog, found: &[(usize, usize)], small: bool, grid: f32) -> Vec<f32> {
    if small {
        let (names, notes) = (Type::new(15., 400., WHITE), Type::new(12.5, 400., MUTED));
        let tall = (line_height(names, grid) + 3. + line_height(notes, grid)).max(30.) + 19.;
        return vec![tall; found.len()];
    }
    found.iter().map(|f| if folded(&catalog.routes[f.0].name) { 73. } else { 49. }).collect()
}
/// Where a row of the results begins in their list, and its height.
pub fn result_place(catalog: &Catalog, found: &[(usize, usize)], row: usize, small: bool, grid: f32) -> (f32, f32) {
    let heights = result_heights(catalog, found, small, grid);
    (heights[..row].iter().sum(), heights[row])
}
/// Height of a line with Korean and Latin letters.
fn line_height(t: Type, grid: f32) -> f32 {
    let shape = crate::canvas::font::shape(&t.spec(), "행 0");
    let (a, d) = crate::core::inline::metrics(&t, Some((&shape, 0..3)), grid);
    a + d
}
/// Room of rows which are not shown.
fn gap(ui: &mut Ui<Act>, height: f32) {
    if height > 0. {
        ui.add(BLOCK.height(height).fixed(), |_| ());
    }
}

/// Entries of an open list, over the field which offers them.
pub struct Popup<'a> {
    pub field: Choice,
    pub names: &'a [String],
    /// Entries which cannot be chosen.
    pub closed: &'a [bool],
    pub at: usize,
    pub scroll: f32,
    /// Rows are taller for fingers.
    pub touch: bool,
}
impl Popup<'_> {
    fn row(&self) -> f32 {
        if self.touch { 44. } else { 24. }
    }
    /// Keep the entry in sight.
    pub fn reveal(&mut self, height: f32) {
        let seen = self.height(height) - 12.;
        let top = self.at as f32 * self.row();
        self.scroll = self.scroll.clamp((top + self.row() - seen).max(0.), top.max(0.));
    }
    fn height(&self, window: f32) -> f32 {
        // Phones keep a part above and below free.
        let most = if self.touch { 0.84 * window } else { window - 16. };
        (self.names.len() as f32 * self.row() + 12.).min(most)
    }
    /// The last picture says where the field is. Like the system, put the
    /// current row over it.
    pub fn show(&self, ui: &mut Ui<Act>, before: &Tree<Act>, window: (f32, f32)) {
        let Some(field) = before.nodes.iter().find(|n| n.action == Some(Act::Choose(self.field))) else { return };
        let [x, y, w, h] = field.area();
        let tall = self.height(window.1);
        let edge = if self.touch { 0.08 * window.1 } else { 8. };
        let top = (y + h / 2. - 6. - (self.at as f32 + 0.5) * self.row()).max(edge).min(window.1 - edge - tall);
        let shade = Style { z: 90, ..BLOCK.absolute_at([Px(0.); 4]) };
        let shade = ui.solid(Act::Options, shade, |_| ());
        ui.tree.reopen(shade);
        let list = Style {
            overflow: Overflow::Scroll,
            blur: 24.,
            shadow: [Shadow::drop(8., 28., css("#0009")), Shadow::NONE],
            ..COLUMN.width(w + 12.).height(tall).pad(all(5.)).round(8.).fill(css("#2a2c30f5")).line(1., css("#ffffff2b"))
        };
        let list = ui.solid(Act::Options, list.absolute_at([Px(top), Auto, Auto, Px((x - 6.).max(8.))]), |_| ());
        ui.tree.nodes[list].scroll = self.scroll;
        ui.tree.reopen(list);
        for (i, name) in self.names.iter().enumerate() {
            let act = Act::Option(i as u16);
            let open = !self.closed.get(i).copied().unwrap_or(false);
            let on = i == self.at;
            let t = Type { family: Family::System, ..Type::new(if self.touch { 16. } else { 13. }, 400., css(if open { "#f5f7fa" } else { "#f5f7fa66" })).spacing(0.) };
            let back = if on { css("#3478f6") } else { Color::CLEAR };
            let row = Style { overflow: Overflow::Hidden, ..ROW.height(self.row()).pad(sides(0., 10.)).round(5.).fill(back).fixed() };
            let at = ui.add(row, |ui| {
                ui.text(BLOCK.text(t).nowrap(), name);
            });
            ui.tree.nodes[at].action = Some(act);
            ui.tree.nodes[at].enabled = open;
            ui.tree.nodes[at].on = on;
        }
        ui.tree.leave(list);
        ui.tree.leave(shade);
    }
}

/// What a control is for, beside the pointer.
pub fn tip(ui: &mut Ui<Act>, text: &str, x: f32, y: f32, window: (f32, f32)) {
    let t = Type { family: Family::System, ..Type::new(11., 400., css("#f5f7fa")) }.spacing(0.);
    let shape = crate::canvas::font::shape(&t.spec(), text);
    let (wide, tall) = (shape.width() + 14., line_height(t, ui.tree.grid) + 8.);
    let left = (x + 10.).min(window.0 - wide - 6.).max(6.);
    let top = if y + 22. + tall > window.1 - 6. { y - tall - 8. } else { y + 22. };
    let shadow = [Shadow::drop(2., 8., css("#0006")), Shadow::NONE];
    let style = Style { z: 120, shadow, ..BLOCK.pad(sides(3., 6.)).round(4.).line(1., css("#ffffff24")).fill(css("#2a2c30f5")).text(t).nowrap() };
    ui.text(style.absolute_at([Px(top), Auto, Auto, Px(left)]), text);
}
/// A short message near the lower edge. Over the touch controls it keeps
/// clear of them: `top` is its distance from the upper edge there.
pub fn toast(ui: &mut Ui<Act>, text: &str, width: f32, top: Option<f32>) {
    let narrow = width < 740.;
    let shadow = [Shadow::drop(5., 26., css("#0007")), Shadow::NONE];
    let style = Style {
        shadow,
        z: 110,
        shift: [-0.5, 0.],
        // It begins in the middle, which leaves half of the window.
        max: [Px(if narrow { 0.8 } else { 0.5 } * width), Auto],
        size: [Length::MaxContent, Auto],
        text_align: Align::Center,
        ..crate::core::widget::GLASS.round(10.).fill(css("#101720ed")).pad(sides(13., 18.)).text(Type::new(13., 540., WHITE))
    };
    let place = match top {
        Some(top) => [Px(top), Auto, Auto, Pc(0.5)],
        None => [Auto, Auto, if narrow { Pc(0.48) } else { Px(122.) }, Pc(0.5)],
    };
    ui.text(style.absolute_at(place), text);
}

/// Shown while a trip is prepared. `turn` runs from 0 to 1 and back.
pub fn loading(ui: &mut Ui<Act>, title: &str, note: &str, turn: f32) {
    let shade = Style { align: Align::Center, justify: Align::Center, blur: 12., background: css("#081019d9"), z: 100, column: true, ..BLOCK.gaps(13.) };
    let at = ui.solid(Act::Shade, shade.absolute_at([Px(0.); 4]), |_| ());
    ui.tree.reopen(at);
    ui.icon(icons::TRAIN_FRONT, 38., WHITE);
    ui.text(BLOCK.text(Type::new(20., 700., WHITE).spacing(0.6)).margin(10., 0., 0., 0.), title);
    let gray = css("#aebaca");
    ui.say(Type::new(14., 400., gray), note);
    let bar = Style { overflow: Overflow::Hidden, position: Position::Relative, ..BLOCK.width(204.).height(3.).round(2.).fill(css("#ffffff11")).margin(10., 0., 0., 0.).fixed() };
    ui.add(bar, |ui| {
        let eased = turn * turn * (3. - 2. * turn);
        let part = Style { size: [Pc(0.38), Pc(1.)], shift: [1.64 * eased, 0.], ..BLOCK.round(5.).fill(css("#ffb03b")) };
        ui.add(part.absolute_at([Px(0.), Auto, Auto, Px(0.)]), |_| ());
    });
    ui.control(Act::CancelLoading, true, BLOCK.margin(18., 0., 0., 0.), |ui| {
        ui.say(Type::new(12., 400., gray), "취소");
    });
    ui.tree.leave(at);
}

/// The lever at its real place and in its real size, above everything, while
/// the player changes it.
pub fn lever(ui: &mut Ui<Act>, l: &crate::touch::Lever) {
    let a = l.area;
    let at = |x: f32, y: f32, w: f32, h: f32| MIDDLE.width(w).height(h).absolute_at([Px(y), Auto, Auto, Px(x)]);
    let plate = Style { z: 110, ..at(a.x, a.y, a.w, a.h).round(14.).fill(css("#0d141ee6")).line(1., css("#cddff050")) };
    ui.add(plate, |ui| {
        let w = l.wide;
        for notch in -8..=5 {
            ui.add(at(25. * w, l.at(notch as f32) - a.y, 16. * w, 1.5).fill(css("#ffffffd9")), |_| ());
        }
        let word = |size: f32, ink: &str| Type::new(size, 780., css(ink)).line(1.);
        let knob = 30. * l.knob;
        let mut plate = |y: f32, h: f32, round: f32, back: &str, edge: &str, t: Type, words: &str| {
            let style = at(13. * w, y - h / 2., 40. * w, h).round(round).fill(css(back)).line(1.5, css(edge));
            ui.add(style, |ui| _ = ui.say(t, words));
        };
        plate(l.at(0.) - a.y, knob, 9., "#33404f", "#ffffffd0", word(14. * l.knob, "#fff"), "N");
        let tall = 26. * l.button / 44.;
        plate(l.turned(a.bottom() - l.button / 2., 0.) - a.y, tall, tall / 2., "#3a0e11", "#ff8f85", word(12. * w.min(tall / 26.), "#ffd0cb"), "비상");
    });
}
/// The buttons to walk where they are during a trip, at their true size.
pub fn pad(ui: &mut Ui<Act>, sample: &crate::touch::pad::Sample) {
    use crate::touch::Fly;
    for (way, a) in &sample.buttons {
        let icon = match way {
            Fly::Forward => icons::CHEVRON_UP,
            Fly::Back => icons::CHEVRON_DOWN,
            Fly::Left => icons::CHEVRON_LEFT,
            Fly::Right => icons::CHEVRON_RIGHT,
            Fly::Up => icons::CHEVRONS_UP,
            Fly::Down => icons::CHEVRONS_DOWN,
            Fly::Crouch => icons::CROUCHER,
            Fly::Run => icons::RUNNER,
        };
        let round = if *way == Fly::Up { a.w / 2. } else { 12. };
        let at = MIDDLE.width(a.w - 4.).height(a.h - 4.).absolute_at([Px(a.y + 2.), Auto, Auto, Px(a.x + 2.)]);
        ui.add(Style { z: 110, ..at.round(round).fill(css("#0d141ee6")).line(1., css("#cddff050")) }, |ui| {
            ui.icon(icon, (a.w * 0.5).round(), WHITE);
        });
    }
}
