//! The start screen: a panel with the trip to choose, and the map. Numbers
//! are those of src/seoul/style.css.
pub mod catalog;
pub mod map;
#[cfg(all(test, target_os = "macos"))]
mod tests;

use crate::{
    act::{Act, Choice, Named},
    canvas::{
        color::{Color, css},
        surface::Image,
    },
    core::{Field, Fit, Picture, Tree, style::*, widget::Ui},
    icons::{self, Icon},
};
use catalog::{Catalog, LINE_ONE_CARS, Pick, car_label};

pub const LIME: Color = css("#d9fc65");
const EDGE: Color = css("#2b3543");
const MUTED: Color = css("#a2b0c2");
const FIELD: Color = css("#1c2735");
const FIELD_EDGE: Color = css("#374556");

/// The train of the timetable which was chosen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Booked {
    /// "07:02:30 · 3012 일반 · 오금행"
    pub label: String,
    /// "12개 구간 · 07:40:00 도착 예정"
    pub summary: String,
    /// Kind of the train: 일반, 급행 or 직통.
    pub kind: String,
}
/// A trip that was cut short.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved {
    /// "3호선 오금행 · 옥수 → 압구정"
    pub place: String,
    /// "20:41 저장"
    pub when: String,
}
pub struct Start<'a> {
    pub catalog: &'a Catalog,
    pub pick: Pick,
    /// Train of line 1, as an index of `LINE_ONE_CARS`.
    pub car: usize,
    pub booked: Option<&'a Booked>,
    /// "12:00", and whether it stays at that.
    pub time: &'a str,
    /// Part of the time which is being typed.
    pub typed: Option<usize>,
    pub fixed: bool,
    /// "12:00:00"
    pub clock: &'a str,
    pub muted: bool,
    /// A trip waits for the player.
    pub waiting: bool,
    pub saved: Option<&'a Saved>,
    pub map: Option<(Image, u64)>,
    /// The map follows a finger or the wheel.
    pub moving: bool,
    /// Picture of the train.
    pub art: Option<(Image, u64)>,
    /// Offset of the panel.
    pub scroll: f32,
}

/// Letters are closer here than elsewhere.
const fn say(size: f32, weight: f32, color: Color) -> Type {
    Type::new(size, weight, color).spacing(-0.35)
}
/// Brighter under the pointer, like `filter:brightness(1.18)`.
fn bright(c: Color, over: f32) -> Color {
    let [r, g, b, a] = c.0;
    let k = 1. + 0.18 * over;
    Color([(r * k).min(1.), (g * k).min(1.), (b * k).min(1.), a])
}

/// The window and what it is touched with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub width: f32,
    pub height: f32,
    pub touch: bool,
    /// Parts which the case or the system covers: top, right, bottom, left.
    pub insets: [f32; 4],
    /// Height of the system keyboard, which lies over the lower part.
    pub keyboard: f32,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    /// The panel beside a large map.
    Wide,
    /// The map above the panel, on a phone held upright.
    Stacked,
    /// A phone on its side.
    Beside,
}
impl Space {
    fn plan(&self) -> Plan {
        let Self { width: w, height: h, touch, .. } = *self;
        if w >= 520. && (w <= 760. && w > h || h <= 540. && touch) {
            Plan::Beside
        } else if w <= 760. || h <= 540. && touch {
            Plan::Stacked
        } else {
            Plan::Wide
        }
    }
    /// Small windows have their own sizes.
    pub fn small(&self) -> bool {
        self.plan() != Plan::Wide
    }
    fn top(&self) -> f32 {
        match self.plan() {
            Plan::Wide => 72.,
            Plan::Stacked => 52.,
            Plan::Beside => 46.,
        }
    }
    /// Between the covered parts, below the bar.
    fn body(&self) -> [f32; 2] {
        let [t, r, _, l] = if self.small() { self.insets } else { [self.insets[0], 0., 0., 0.] };
        [self.width - r - l, self.height - t - self.top()]
    }
    fn panel(&self) -> f32 {
        match self.plan() {
            Plan::Wide => (0.29 * self.width).clamp(352., 422.),
            Plan::Stacked => self.body()[0],
            Plan::Beside => (0.53 * self.body()[0]).min(350.),
        }
    }
}

/// Around the screen while a keyboard would cover what is typed in.
pub fn lifted(by: f32) -> Style {
    Style { overflow: Overflow::Hidden, ..BLOCK.absolute_at([Px(-by), Px(0.), Px(by), Px(0.)]) }
}

/// Lengths of the panel.
struct Room {
    /// Top, right, bottom, left.
    pad: [f32; 4],
    gap: f32,
    form: f32,
    art: f32,
    field: f32,
    above: f32,
    small: bool,
    tiny: bool,
    /// The train in one low row, so that the timetable is in sight as well.
    row: bool,
}
impl Room {
    fn new(s: &Space) -> Self {
        let h = s.height;
        let low = s.width > 760. && h <= 935.;
        if s.small() {
            let (gap, block) = if low { (10., [13., 13.]) } else { (9., [10., 0.]) };
            let art = if low { (0.13 * h).clamp(80., 116.) } else { 61. };
            return Self { pad: [block[0], 12., block[1], 12.], gap, form: 9., art, field: 44., above: 4., small: true, tiny: s.width <= 355., row: true };
        }
        if low {
            let (side, field, above) = if h <= 905. { (22., 37., 6.) } else { (24., 44., 8.) };
            return Self { pad: sides(13., side), gap: 10., form: 9., art: (0.13 * h).clamp(80., 116.), field, above, small: false, tiny: false, row: h <= 800. };
        }
        Self {
            pad: sides((0.03 * h).clamp(16., 30.), 24.),
            gap: (0.026 * h).clamp(14., 26.),
            form: (0.022 * h).clamp(12., 23.),
            art: (0.18 * h).clamp(95., 177.),
            field: 44.,
            above: 8.,
            small: false,
            tiny: false,
            row: false,
        }
    }
}
/// Where the map is in a placed frame, and the controls over it, for its
/// labels: left, top, right and bottom from its corner.
pub fn map_place(tree: &Tree<Act>) -> Option<([f32; 4], Vec<[f64; 4]>)> {
    let find = |act: Act| tree.nodes.iter().find(|n| n.action == Some(act));
    let map = find(Act::Plan)?.area();
    let zoom = &tree.nodes[find(Act::ZoomIn)?.parent];
    let saved = find(Act::GoOn).map(|n| &tree.nodes[n.parent]);
    let controls = [find(Act::Find)?, zoom, find(Act::Credit)?].into_iter().chain(saved).map(|n| {
        let [x, y, w, h] = n.area().map(f64::from);
        let (x, y) = (x - f64::from(map[0]), y - f64::from(map[1]));
        [x, y, x + w, y + h]
    });
    Some((map, controls.collect()))
}
const CREDIT: &str = "© OpenStreetMap contributors";

/// Add the whole screen to the window.
pub fn screen(ui: &mut Ui<Act>, s: &Start, space: &Space) {
    let [t, r, _, l] = if space.small() { space.insets } else { [space.insets[0], 0., 0., 0.] };
    let page = Style { background: css("#111a26"), ..COLUMN.pad([t, r, 0., l]).absolute_at([Px(0.); 4]) };
    let page = ui.tree.enter(page);
    header(ui, s, space);
    let plan = space.plan();
    let body = ui.tree.enter(Style { column: plan == Plan::Stacked, ..BLOCK.height(space.body()[1]).fixed() });
    // On top in both senses.
    if plan == Plan::Stacked {
        map(ui, s, space);
    }
    panel(ui, s, space);
    if plan != Plan::Stacked {
        map(ui, s, space);
    }
    ui.tree.leave(body);
    ui.tree.leave(page);
}

fn header(ui: &mut Ui<Act>, s: &Start, space: &Space) {
    let small = space.small();
    let (gap, pad) = if small { (0., [0., 8., 0., 12.]) } else { (7., sides(0., 24.)) };
    let bar = Style { border: [0., 0., 1., 0.], border_color: EDGE, background: css("#0c131e"), ..ROW.height(space.top()).gaps(gap).pad(pad).fixed() };
    let bar = ui.tree.enter(bar);
    let tiny = space.width <= 355.;
    ui.add(Style { margin: [Px(0.), Auto, Px(0.), Px(0.)], ..ROW.gaps(if small { 8. } else { 12. }) }, |ui| {
        let sign = if small { 32. } else { 39. };
        if !(s.waiting && space.width <= 410.) {
            ui.add(MIDDLE.square(sign).round(13.).fill(LIME), |ui| {
                ui.icon(icons::TRAIN_FRONT, 25., css("#182612"));
            });
        }
        ui.add(COLUMN, |ui| {
            ui.say(say(if tiny { 13. } else if small { 14. } else { 18. }, 800., WHITE), "서울 지하철 시뮬레이터");
            if !tiny && !(small && s.waiting) {
                let size = if small { 7. } else { 9. };
                let t = say(size, 800., css("#93a6ba")).spacing(0.17 * size);
                ui.text(BLOCK.text(t).margin(3., 0., 0., 0.), "SEOUL SUBWAY SIMULATOR");
            }
        });
    });
    if s.waiting {
        let ink = css("#152117");
        let style = MIDDLE.gaps(6.).round(20.).fill(LIME);
        let style = if small { style.pad(sides(10., 8.)) } else { style.pad(sides(10., 15.)).margin(0., 10., 0., 0.) };
        ui.control(Act::Return, true, style, |ui| {
            ui.icon(icons::PLAY, 18., ink);
            ui.text(BLOCK.text(say(if small { 12. } else { 14. }, 700., ink)).nowrap(), "운행 계속");
        });
    }
    if !small {
        let t = Type { family: Family::Latin, ..say(13., 600., css("#b3c3d5")) };
        ui.text(BLOCK.text(t).nowrap().margin(0., 14., 0., 0.), &format!("{} KST", s.clock));
    }
    let sound = if s.muted { icons::VOLUME_OFF } else { icons::VOLUME_2 };
    for (act, icon, size) in [(Act::Sound, sound, 19.), (Act::Settings, icons::SETTINGS, 18.), (Act::Help, icons::CIRCLE_HELP, 18.)] {
        let back = ui.fade(act, Color::CLEAR, css("#ffffff11"));
        let ink = ui.fade(act, css("#c2cbd7"), WHITE);
        let (w, h) = if small { (42., 44.) } else { (36., 36.) };
        ui.control(act, true, MIDDLE.width(w).height(h).round(9.).fill(back), |ui| {
            ui.icon(icon, size, ink);
        });
    }
    ui.tree.leave(bar);
}

/// A field which opens a list of choices.
pub fn choice(ui: &mut Ui<Act>, act: Choice, style: Style, label: String) {
    ui.field(Act::Choose(act), style, Field::Select(label));
}
const INPUT: Style = Style {
    border: [1.; 4],
    border_color: FIELD_EDGE,
    radius: 10.,
    background: FIELD,
    padding: [0., 12., 0., 12.],
    text: say(14., 650., WHITE),
    ..BLOCK
};

fn panel(ui: &mut Ui<Act>, s: &Start, space: &Space) {
    let room = Room::new(space);
    let small = room.small;
    let route = &s.catalog.routes[s.pick.route];
    let width = space.panel();
    let base = Style {
        z: 1,
        overflow: Overflow::Scroll,
        position: Position::Relative,
        shadow: [Shadow { x: 6., blur: 24., color: css("#030a122b"), ..Shadow::NONE }, Shadow::NONE],
        ..COLUMN.width(width).pad(room.pad).gaps(room.gap).fixed()
    };
    let style = match space.plan() {
        Plan::Wide => Style { border: [0., 1., 0., 0.], border_color: EDGE, ..base },
        // Beside the map the line above remains, too.
        Plan::Beside => Style { border: [1., 0., 0., 0.], border_color: css("#ffffff24"), ..base },
        Plan::Stacked => {
            let most = (0.65 * space.height).min(space.height - space.top() - 140. - space.insets[0]);
            Style { border: [1., 0., 0., 0.], border_color: css("#ffffff24"), max: [Auto, Px(most)], ..base }
        }
    };
    let at = ui.solid(Act::Aside, style, |_| ());
    ui.tree.nodes[at].scroll = s.scroll;
    ui.tree.reopen(at);

    let side = if small { 2. } else { 0. };
    let inner = width - room.pad[1] - room.pad[3] - if space.plan() == Plan::Wide { 1. } else { 0. } - 2. * side;
    let row = Style { min: [Auto, if small { Px(38.) } else { Auto }], ..ROW.spread().fixed().margin(0., side, 0., side) };
    let row = ui.tree.enter(row);
    for (i, r) in s.catalog.numbered() {
        let act = Act::Group(i as u8);
        let h = ui.over(act);
        let tint = Color::parse(&r.color).unwrap_or(WHITE);
        let wide = if small { (inner * 0.09).min(37.) } else { inner * 0.09 };
        let mut style = MIDDLE.square(wide).round(99.).fill(tint).margin(-2. * h, 0., 2. * h, 0.);
        style.shadow[0] = Shadow::rim(1., css("#ffffff30"));
        if small {
            style.reach = [6., 1.];
        }
        if r.group() == route.group() {
            style.outline = Some((2., 3., WHITE));
        }
        ui.on(r.group() == route.group()).control(act, true, style, |ui| {
            ui.say(say(15., 800., WHITE), &r.code[1..]);
        });
    }
    ui.tree.leave(row);
    let region = s.catalog.regional().find(|(_, r)| r.group() == route.group());
    let region = region.map_or("그 외 수도권 전철", |(_, r)| &r.name).to_owned();
    let t = say(if small { 14. } else { 13. }, 400., css("#d6e4ed"));
    let field = Style { radius: 9., text: t, ..INPUT.fixed() };
    choice(ui, Choice::Region, if small { field.height(44.).pad(sides(0., 7.)) } else { field.pad(sides(7., 12.)) }, region);
    train(ui, s, &room);
    form(ui, s, &room);
    if s.booked.is_none() {
        departure(ui, s, space);
    }
    timetable(ui, s, route, small);
    summary(ui, s, small);
    actions(ui, space, room.pad[2]);
    ui.tree.leave(at);
}
const HALVES: [Track; 2] = [Track::Fraction(1.); 2];
const SHARES: [Track; 2] = [Track::Share(1.); 2];
/// Both columns of a form in small windows.
const WHOLE: [Place; 2] = [Place::Line(1), Place::Line(-1)];

/// Route, station and direction.
fn form(ui: &mut Ui<Act>, s: &Start, room: &Room) {
    let small = room.small;
    let route = &s.catalog.routes[s.pick.route];
    let form = Style { columns: if small { &SHARES } else { &[] }, column: true, ..BLOCK.gaps(room.form).fixed() };
    let form = ui.tree.enter(form);
    let pad = if small { 7. } else { 12. };
    let field = INPUT.height(room.field).pad(sides(0., pad)).margin(room.above, 0., 0., 0.);
    let label = say(13., 650., MUTED);
    let labelled = |ui: &mut Ui<Act>, name: &str, act: Choice, field: Style, value: String, at: Style| {
        let at = ui.tree.enter(Style { column: true, min: [Px(0.), Auto], ..at });
        ui.tree.nodes[at].action = Some(Act::NameOf(Named::List(act)));
        ui.say(label, name);
        choice(ui, act, field, value);
        ui.tree.leave(at);
    };
    let first = route.group() == "K1";
    let car = car_label(LINE_ONE_CARS[s.car]);
    if first && !small {
        labelled(ui, "1호선 차량", Choice::Car, field, car.clone(), BLOCK);
    }
    let whole = Style { at_column: if small { WHOLE } else { BLOCK.at_column }, ..BLOCK };
    labelled(ui, "운행 계통", Choice::Route, field, route.title.clone(), whole);
    labelled(ui, "출발역", Choice::Station, field, s.catalog.label(s.pick.route, s.pick.stop), if first { BLOCK } else { whole });
    if first && small {
        labelled(ui, "1호선 차량", Choice::Car, field.text(say(12., 650., WHITE)), car, BLOCK);
    }
    ui.add(Style { column: true, ..whole }, |ui| {
        if !small {
            ui.say(label, "운행 방향");
        }
        let above = if small { 0. } else { 9. };
        let ways = ui.tree.enter(Style { columns: &HALVES, ..BLOCK.gaps(9.).margin(above, 0., 0., 0.) });
        for way in [1i8, -1] {
            let w = s.catalog.way(s.pick, way);
            let on = s.pick.way == way;
            let (ink, back, edge) = if on { ("#defc7a", "#d9fc6510", "#ccf64f") } else { ("#e2e9f0", "#1b2634", "#354355") };
            let pad = if small { all(8.) } else { sides(12., 0.) };
            let style = Style { opacity: if w.open { 1. } else { 0.44 }, column: true, ..MIDDLE.pad(pad).round(10.).fill(css(back)).line(1., css(edge)) };
            ui.on(on).control(Act::Way(way), w.open, style, |ui| {
                let center = Style { text_align: Align::Center, ..BLOCK };
                ui.text(center.text(say(15., 650., css(ink))), &w.name);
                ui.text(center.text(say(11., 650., MUTED)).margin(5., 0., 0., 0.), &w.note);
            });
        }
        ui.tree.leave(ways);
    });
    ui.tree.leave(form);
}

/// The picture of the train on the colour of its line.
fn train(ui: &mut Ui<Act>, s: &Start, room: &Room) {
    let route = &s.catalog.routes[s.pick.route];
    let tint = Color::parse(&route.color).unwrap_or(WHITE);
    let direct = route.code == "Ke" && s.booked.is_some_and(|b| b.kind == "직통");
    let model = if route.group() == "K1" {
        car_label(LINE_ONE_CARS[s.car])
    } else {
        format!("{} 전동차", if direct { "1000호대 직통" } else { &route.model })
    };
    let card = Style { wash: Wash::Train(tint), overflow: Overflow::Hidden, position: Position::Relative, ..COLUMN.line(1., css("#ffffff24")).round(18.).fixed() };
    let pale = css("#e4edf7");
    let narrow = room.tiny;
    let picture = |ui: &mut Ui<Act>, place: Style| match &s.art {
        Some((image, version)) => {
            let shadow = Shadow::drop(11., 8., css("#07132980"));
            ui.picture(place, Picture::Image { image: image.clone(), version: *version, fit: Fit::Contain, brightness: 1.34, shadow })
        }
        None => ui.add(place, |_| ()),
    };
    if room.row {
        let card = Style { column: false, align: Align::Center, ..card.height(if room.small { 57. } else { 64. }).round(12.) };
        ui.add(card, |ui| {
            ui.text(BLOCK.pad(sides(0., 8.)).fixed().text(say(15., 850., WHITE)).nowrap(), &route.name);
            picture(ui, Style { position: Position::Relative, size: [Pc(0.34), Px(room.art)], ..BLOCK });
            ui.add(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..COLUMN.gaps(4.).pad(sides(0., 8.)) }, |ui| {
                ui.say(say(if narrow { 10. } else { 11. }, 700., WHITE), &model);
                ui.say(say(12., 400., pale), &format!("{}량 편성", route.cars));
            });
        });
        return;
    }
    ui.add(card, |ui| {
        ui.add(ROW.spread().gaps(8.).pad([15., 18., 0., 18.]), |ui| {
            ui.say(say(25., 850., WHITE), &route.name);
            ui.say(say(12., 400., pale), &route.operator);
        });
        let place = Style { position: Position::Relative, size: [Pc(1.12), Px(room.art)], margin: [Px(-3.), Px(0.), Px(-4.), Pc(-0.07)], ..BLOCK.fixed() };
        picture(ui, place);
        ui.add(Style { wash: Wash::Down(css("#0b192461")), ..ROW.spread().gaps(8.).pad([11., 18., 14., 18.]) }, |ui| {
            ui.say(say(14., 700., WHITE), &model);
            ui.say(say(12., 400., pale), &format!("{}량 편성", route.cars));
        });
    });
}

/// When a trip without a timetable starts.
fn departure(ui: &mut Ui<Act>, s: &Start, space: &Space) {
    let tall = if space.width <= 760. { 44. } else { 38. };
    ui.add(ROW.gaps(8.).fixed(), |ui| {
        let ink = css("#c2cedc");
        ui.solid(Act::NameOf(Named::StartTime), Style { margin: [Px(0.), Auto, Px(0.), Px(0.)], ..ROW.gaps(6.) }, |ui| {
            ui.icon(icons::CLOCK, 16., ink);
            ui.text(BLOCK.text(say(13., 650., ink)).nowrap(), "출발 시각");
        });
        let field = Style { text: say(13., 650., WHITE).tabular(), ..INPUT.width(139.).height(tall).pad(sides(0., 9.)) };
        ui.field(Act::StartTime, field, Field::Time(s.time.to_owned(), s.typed));
        let (ink, back, edge) = if s.fixed { ("#defc89", "#2b392d", "#728c3b") } else { ("#bfd0df", "#1c2735", "#374556") };
        let button = Style { min: [Px(60.), Auto], ..MIDDLE.height(tall).round(10.).fill(css(back)).line(1., css(edge)) };
        ui.on(s.fixed).control(Act::StartLive, true, button, |ui| {
            ui.say(say(13., 650., css(ink)), if s.fixed { "고정" } else { "실시간" });
        });
    });
}
fn timetable(ui: &mut Ui<Act>, s: &Start, route: &catalog::Route, small: bool) {
    let open = route.timetable();
    let label = match s.booked {
        Some(b) => &*b.label,
        None if !open => "자유 운행 전용",
        None if route.code == "Kg" => "신분당선 시간표 · 운행 연결 추정　›",
        None => "시간표 · 운행 다이아 보기　›",
    };
    let (ink, back, edge) = if !open {
        (css("#94a6b7"), css("#1e2936"), Color::CLEAR)
    } else {
        (LIME, css(if s.booked.is_some() { "#38472a" } else { "#1e2b30" }), css("#435243"))
    };
    let least = if small { Px(44.) } else { Auto };
    let style = Style { opacity: if open { 1. } else { 0.44 }, min: [Auto, least], ..MIDDLE.pad(all(11.)).round(10.).fill(back).line(1., edge) };
    ui.control(Act::Timetable, open, style, |ui| {
        ui.text(Style { text_align: Align::Center, ..BLOCK.text(say(13., 650., ink)) }, label);
    });
}
fn summary(ui: &mut Ui<Act>, s: &Start, small: bool) {
    let ink = css("#b7c7d9");
    let t = say(if small { 12. } else { 13. }, 400., ink);
    let row = Style { margin: [Auto, Px(0.), Px(0.), Px(0.)], ..ROW.centered().gaps(9.).fixed() };
    ui.add(row, |ui| {
        if let Some(b) = s.booked {
            ui.say(t, &b.summary);
            return;
        }
        let (calls, long) = s.catalog.length(s.pick);
        let round = if s.catalog.routes[s.pick.route].circular() { "한 바퀴 · " } else { "" };
        ui.icon(icons::ROUTE, 16., ink);
        ui.say(t, &format!("{round}{calls}개 구간"));
        ui.add(BLOCK.square(3.).round(2.).fill(css("#7e90a3")).fixed(), |_| ());
        ui.say(t, &format!("{} km", crate::touch::reading::fixed(long / 1000., 1)));
    });
}
/// `edge` is the padding of the panel below the buttons, which they cover.
fn actions(ui: &mut Ui<Act>, space: &Space, edge: f32) {
    let small = space.small();
    // Always in sight while the panel scrolls, and as wide as the outline of
    // what lies under it.
    const SIDE: f32 = 5.;
    let row = Style { columns: &HALVES, position: Position::Sticky, z: 1, ..BLOCK.gaps(9.).fixed().fill(css("#111a26")) };
    let mut row = if small {
        Style { border: [1., 0., 0., 0.], border_color: EDGE, ..row.pad([8., SIDE, space.insets[2].max(8.).max(edge), SIDE]).margin(0., -SIDE, -edge, -SIDE) }
    } else {
        // Where all of the panel fits, the buttons lie as if they had no room.
        row.pad([8., SIDE, space.insets[2].max(edge), SIDE]).margin(-8., -SIDE, -edge, -SIDE)
    };
    row.inset[2] = Px(-edge);
    let row = ui.tree.enter(row);
    ui.tree.nodes[row].action = Some(Act::Foot);
    let (tall, letters) = if small { (45., 15.) } else { (51., 16.) };
    for (act, icon, size, name, ink, back) in
        [(Act::Ride, icons::ARMCHAIR, 20., "탑승하기", WHITE, css("#273749")), (Act::Drive, icons::GAUGE, 21., "직접 운전", css("#122116"), LIME)]
    {
        let h = ui.over(act);
        ui.control(act, true, MIDDLE.gaps(8.).height(tall).round(12.).fill(bright(back, h)), |ui| {
            ui.icon(icon, size, bright(ink, h));
            ui.say(say(letters, 800., bright(ink, h)), name);
        });
    }
    ui.tree.leave(row);
}

fn map(ui: &mut Ui<Act>, s: &Start, space: &Space) {
    let small = space.small();
    let side = Style { position: Position::Relative, overflow: Overflow::Hidden, min: [Px(0.); 2], ..BLOCK.flexible(1.) };
    let at = ui.solid(Act::Plan, side, |_| ());
    ui.tree.reopen(at);
    if let Some((image, version)) = &s.map {
        let picture = Picture::Image { image: image.clone(), version: *version, fit: if s.moving { Fit::Rough } else { Fit::Fill }, brightness: 1., shadow: Shadow::NONE };
        ui.picture(BLOCK.absolute_at([Px(0.); 4]), picture);
    }
    let shadow = [Shadow::drop(4., 18., css("#0005")), Shadow::NONE];
    let edge = css("#ffffff29");
    let h = ui.over(Act::Find);
    let ink = bright(css("#d0dbe9"), h);
    let find = Style { shadow, ..ROW.round(12.).line(1., edge).fill(bright(css("#101925f5"), h)) };
    let find = if small {
        Style { min: [Auto, Px(40.)], ..find.gaps(6.).pad(sides(0., 10.)).absolute_at([Px(8.), Auto, Auto, Px(8.)]) }
    } else {
        find.width(218.).gaps(12.).pad(sides(14., 17.)).absolute_at([Px(20.), Auto, Auto, Px(22.)])
    };
    ui.control(Act::Find, true, find, |ui| {
        ui.icon(icons::SEARCH, 18., ink);
        ui.text(BLOCK.text(say(if small { 12. } else { 14. }, 400., ink)).nowrap(), "역 이름 · 역번호 검색");
    });
    let zoom = Style { shadow, overflow: Overflow::Hidden, ..COLUMN.round(12.).line(1., edge).fill(css("#101925f5")) };
    const BUTTONS: [Track; 2] = [Track::Size(Px(40.)); 2];
    let zoom = if small {
        Style { columns: &BUTTONS, ..zoom.absolute_at([Px(8.), Px(8.), Auto, Auto]) }
    } else {
        zoom.absolute_at([Auto, Px(20.), Px(36.), Auto])
    };
    let zoom = ui.tree.enter(zoom);
    let list: [(Act, Icon); 4] = [(Act::ZoomIn, icons::PLUS), (Act::ZoomOut, icons::MINUS), (Act::Locate, icons::LOCATE_FIXED), (Act::Fit, icons::SCAN)];
    for (i, (act, icon)) in list.into_iter().enumerate() {
        let h = ui.over(act);
        let mut style = MIDDLE.square(if small { 40. } else { 42. }).fill(bright(css("#192535"), h));
        style.border_color = css("#ffffff1a");
        // Lines between the buttons.
        style.border = match (small, i) {
            (_, 0) => [0.; 4],
            (false, _) => [1., 0., 0., 0.],
            (true, _) => [f32::from(i > 1), 0., 0., f32::from(i % 2 == 1)],
        };
        ui.control(act, true, style, |ui| {
            ui.icon(icon, 18., WHITE);
        });
    }
    ui.tree.leave(zoom);
    if let Some(saved) = s.saved {
        go_on(ui, saved, small);
    }
    let credit = BLOCK.pad(sides(5., 9.)).fill(css("#0e1825d9"));
    ui.control(Act::Credit, true, credit.absolute_at([Auto, Px(0.), Px(0.), Auto]), |ui| {
        ui.text(BLOCK.text(say(10., 400., css("#9db0c3"))).nowrap(), CREDIT);
    });
    ui.tree.leave(at);
}

/// A trip that was cut short, over the lower edge of the map.
fn go_on(ui: &mut Ui<Act>, saved: &Saved, small: bool) {
    const PARTS: [Track; 2] = [Track::Fraction(1.), Track::Size(Auto)];
    let shadow = [Shadow::drop(6., 24., css("#0008")), Shadow::NONE];
    let card = Style { shadow, overflow: Overflow::Hidden, ..BLOCK.gaps(1.).round(14.) };
    // As wide as the map allows beside its buttons.
    let card = if small {
        Style { max: [Px(380.), Auto], ..card.absolute_at([Auto, Px(8.), Px(26.), Px(8.)]) }
    } else {
        Style { max: [Px(380.), Auto], ..card.absolute_at([Auto, Px(82.), Px(36.), Px(22.)]) }
    };
    let card = ui.tree.enter(card);
    let ink = css("#122116");
    let h = ui.over(Act::GoOn);
    let lit = |c: Color, over: f32| {
        let [r, g, b, a] = c.0;
        let k = 1. + 0.08 * over;
        Color([(r * k).min(1.), (g * k).min(1.), (b * k).min(1.), a])
    };
    let button = Style { min: [Px(0.), Auto], ..ROW.flexible(1.) }.fill(lit(LIME, h));
    let button = if small { button.gaps(10.).pad(sides(8., 12.)) } else { button.gaps(12.).pad(sides(12., 16.)) };
    let (title, place) = if small { (15., 12.) } else { (16., 13.) };
    let ink = lit(ink, h);
    ui.control(Act::GoOn, true, button, |ui| {
        ui.icon(icons::PLAY, 22., ink);
        let words = Style { columns: &PARTS, gap: [8., 4.], align: Align::Baseline, min: [Px(0.), Auto], ..BLOCK.flexible(1.) };
        ui.add(words, |ui| {
            ui.say(say(title, 800., ink), "계속하기");
            ui.text(BLOCK.text(say(11., 600., ink)).nowrap(), &saved.when);
            let line = Style { at_column: WHOLE, ellipsis: true, overflow: Overflow::Hidden, min: [Px(0.), Auto], ..BLOCK };
            ui.text(line.text(say(place, 600., ink)).nowrap(), &saved.place);
        });
    });
    let h = ui.over(Act::Forget);
    ui.control(Act::Forget, true, MIDDLE.width(44.).fixed().fill(lit(css("#273749"), h)), |ui| {
        ui.icon(icons::X, 18., lit(css("#d0dbe9"), h));
    });
    ui.tree.leave(card);
}
