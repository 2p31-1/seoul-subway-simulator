//! Instruments and controls of a large window with a pointer, as src/hud.ts
//! and src/hud.css have them. Small windows and touch screens use `touch`.
mod cab;
mod card;
mod hint;
mod menu;
#[cfg(all(test, target_os = "macos"))]
mod tests;
#[cfg(test)]
mod over;

use crate::{
    act::Act,
    canvas::color::{Color, css},
    core::{
        Tree,
        style::{self, *},
        widget::{Hands, KEY, Ui},
    },
    icons::{self, Icon},
    touch::{
        reading,
        trip::{Journey, Mode, Scene, Trip, View},
    },
};
use style::Length::{Auto, Part, Px};

/// What lies over the instruments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Pause,
    /// The trip is over.
    Finish,
    Incident,
    /// Stops and heights of the line, with the offset of the list.
    Stops,
}

/// Window in points and pixels per point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}
impl Window {
    /// The layout of medium windows.
    fn narrow(&self) -> bool {
        self.width <= 1080.
    }
    fn pad(&self) -> f32 {
        (0.0165 * self.width).clamp(16., 31.)
    }
}

/// Everything a frame shows.
pub struct Show<'a> {
    pub journey: &'a Journey,
    pub trip: &'a Trip,
    pub scene: &'a Scene,
    /// Without the instruments, which `touch` draws.
    pub bare: bool,
    pub layer: Option<Layer>,
    /// Offset of the list of stops. None brings the current one to the middle.
    pub scroll: Option<f32>,
}

/// A panel of the instruments.
const PANEL: Style = Style {
    background: css("#0d141de0"),
    border: [1.; 4],
    border_color: css("#cddff032"),
    radius: 15.,
    shadow: [Shadow::drop(3., 18., css("#0004")), Shadow::NONE],
    blur: 20.,
    align: Align::Center,
    ..BLOCK
};

struct Desk<'a, 'h> {
    ui: Ui<'h, Act>,
    w: Window,
    j: &'a Journey,
    t: &'a Trip,
    s: &'a Scene,
    route: Color,
}

/// Build and place the tree of a frame.
pub fn frame(window: Window, show: &Show, hands: &mut Hands<Act>) -> Tree<Act> {
    let ui = Ui::new(BLOCK.width(window.width).height(window.height), hands, window.scale);
    let (ui, list) = build(ui, window, show);
    let mut tree = ui.tree;
    tree.place(window.width, window.height);
    if let Some((list, row)) = list.filter(|_| show.scroll.is_none()) {
        bring_to_middle(&mut tree, list, row);
    }
    tree
}
/// Add the instruments and what lies over them. Returns the list of stops
/// and the row of the current one, when they are shown.
pub fn build<'h>(ui: Ui<'h, Act>, window: Window, show: &Show) -> (Ui<'h, Act>, Option<(usize, usize)>) {
    let (j, t, s) = (show.journey, show.trip, show.scene);
    let route = Color::parse(&j.line.color).unwrap_or(css("#ffa51f"));
    let mut desk = Desk { ui, w: window, j, t, s, route };
    if t.fault.is_none() && !show.bare {
        if s.hidden { desk.shown_again() } else { desk.instruments() }
    }
    if t.fault.is_none() && !s.hidden && !s.caption.is_empty() {
        desk.caption();
    }
    let list = show.layer.and_then(|l| desk.layer(l));
    if let Some(((list, _), at)) = list.zip(show.scroll) {
        desk.ui.tree.nodes[list].scroll = at;
    }
    (desk.ui, list)
}
/// Scroll a list so that a row lies in its middle.
pub fn bring_to_middle(tree: &mut Tree<Act>, list: usize, row: usize) {
    let (row, n) = (&tree.nodes[row], &tree.nodes[list]);
    let at = row.area()[1] - n.area()[1] + n.scroll + (row.size().1 - n.size().1) / 2.;
    tree.nodes[list].scroll = at;
    tree.settle();
}

/// Fills its parent.
const COVER: Style = BLOCK.absolute_at([Px(0.); 4]);

impl Desk<'_, '_> {
    fn button(&mut self, act: Act, style: Style, icon: Icon, size: f32, enabled: bool, ink: Color) {
        let h = self.ui.over(act);
        let mut style = Style { background: Color::CLEAR.mix(css("#ffffff11"), h), radius: 9., ..style };
        if !enabled {
            style.opacity = 0.44;
        }
        let ink = ink.mix(WHITE, h);
        self.ui.control(act, enabled, style, |ui| {
            ui.icon(icon, size, ink);
        });
    }
    fn shown_again(&mut self) {
        let h = self.ui.over(Act::Hide);
        let at = MIDDLE.square(37.).round(10.).fill(css("#0004")).absolute_at([Px(15.), Px(15.), Auto, Auto]);
        self.ui.control(Act::Hide, true, Style { opacity: 0.17 + 0.83 * h, ..at }, |ui| {
            ui.icon(icons::EYE, 18., WHITE);
        });
    }
    fn instruments(&mut self) {
        let pad = self.w.pad();
        let read = reading::read(self.j, self.t, self.s);
        let at = self.ui.tree.enter(Style { wash: Wash::Instruments, ..COVER });
        let bar = BLOCK.spread();
        let top = self.ui.tree.enter(Style { align: Align::Start, ..bar.absolute_at([Px(pad), Px(pad), Auto, Px(pad)]) });
        self.trip_card(&read);
        self.tools(&read);
        self.ui.tree.leave(top);
        let bottom = self.ui.tree.enter(Style { align: Align::End, ..bar.absolute_at([Auto, Px(pad), Px(pad), Px(pad)]) });
        self.speedometer(&read);
        self.views();
        self.console(&read);
        self.ui.tree.leave(bottom);
        if self.s.score && !self.beside_card() {
            let at = [Px(pad), Auto, Auto, Part(0.5)];
            self.score(PANEL.absolute_at(at), false);
        }
        self.ui.tree.leave(at);
    }
    /// Announcement without a voice, see src/seoul/announcement.ts.
    fn caption(&mut self) {
        let Window { width, height, .. } = self.w;
        let size = (0.012 * width).clamp(12., 16.);
        let style = Style {
            size: [Length::MaxContent, Auto],
            max: [Px((0.78 * width).min(40. * size)), Auto],
            shift: [-0.5, 0.],
            text_align: Align::Center,
            wrap: Wrap::WordsAnywhere,
            ..PANEL.pad(sides(8., 14.)).text(Type::new(size, 400., PAPER).line(1.5))
        };
        let top = (0.15 * height).clamp(98., 132.);
        self.ui.text(style.absolute_at([Px(top), Auto, Auto, Part(0.5)]), &self.s.caption);
    }
    /// The trip card shows the next limits, and other panels hang below it.
    fn guided(&self) -> bool {
        self.t.mode == Mode::Drive
    }
    fn beside_card(&self) -> bool {
        self.w.narrow()
    }

    fn tools(&mut self, read: &reading::Reading) {
        let narrow = self.w.narrow();
        let column = Style { align: Align::End, ..COLUMN.gaps(10.).fixed() };
        let at = self.ui.tree.enter(column);
        let ink = css("#e0e7ef");
        let ib = MIDDLE.square(36.);
        let row = PANEL.pad([5., 6., 5., 14.]).gaps(if narrow { 0. } else { 3. });
        let buttons = self.ui.tree.enter(row);
        let watch = Style { border: [0., 1., 0., 0.], border_color: css("#ffffff21"), padding: [0., 12., 0., 0.], ..BLOCK.margin(0., 2., 0., 0.) };
        self.ui.text(watch.nowrap().text(Type::new(14., 620., PAPER).tabular()), &read.watch);
        let h = self.ui.over(Act::Rate);
        let label = Type::new(13., 700., ink.mix(WHITE, h));
        self.ui.control(Act::Rate, true, ib.round(9.).fill(Color::CLEAR.mix(css("#ffffff11"), h)), |ui| {
            ui.say(label, &format!("{}×", self.s.rate));
        });
        let sound = if self.s.muted { icons::VOLUME_OFF } else { icons::VOLUME_2 };
        self.button(Act::Pause, ib, icons::PAUSE, 19., true, ink);
        self.button(Act::Sound, ib, sound, 19., true, ink);
        self.button(Act::Hide, ib, icons::EYE_OFF, 19., true, ink);
        self.button(Act::Menu, ib, icons::SETTINGS, 19., true, ink);
        self.button(Act::Map, ib, icons::MAP_ICON, 19., true, ink);
        self.ui.tree.leave(buttons);
        self.state(read);
        if matches!(self.s.view, View::Passenger | View::Window) {
            self.seats();
        }
        self.ui.tree.leave(at);
    }
    fn state(&mut self, read: &reading::Reading) {
        let mut pill = Style { radius: 24., ..PANEL.pad([7., 13., 7., 13.]).gaps(7.) };
        let mut t = Type::new(12., 560., PAPER);
        let mut dot = (css("#58e0a8"), Shadow::drop(0., 8., css("#58e0a88c")));
        if read.alarm {
            t.color = css("#ff976d");
            dot = (css("#ff7749"), Shadow::drop(0., 9., css("#ff825f")));
        }
        if read.buzzing {
            t = t.color(css("#ffda8e")).tabular();
            pill = pill.pad([7., 7., 7., 7.]).gaps(4.);
            dot = (css("#ffbc44"), Shadow::drop(0., 8., css("#ffbc44")));
        }
        if read.risk > 0. {
            pill = Style { radius: 10., background: css("#51181af5"), border_color: css("#ff967e"), position: Position::Relative, ..pill };
            pill.padding[2] = 11.;
            t = t.color(css("#fff2db")).weight(720.);
        }
        self.ui.add(pill, |ui| {
            let light = Style { shadow: [dot.1, Shadow::NONE], ..BLOCK.square(6.).round(3.).fill(dot.0).fixed() };
            ui.add(light, |_| ());
            ui.text(BLOCK.text(t).nowrap(), &read.state);
            if read.risk > 0. {
                let part = (read.risk * 100.).ceil() as f32 / 100.;
                let bar = Style { wash: Wash::Bar(part, css("#ff9971"), css("#ffffff38")), ..BLOCK };
                ui.add(bar.height(4.).round(2.).absolute_at([Auto, Px(9.), Px(4.), Px(9.)]), |_| ());
            }
        });
    }
    fn seats(&mut self) {
        let panel = PANEL.pad([4., 6., 4., 6.]).gaps(3.).round(12.);
        let at = self.ui.tree.enter(Style { min: [Auto, Px(39.)], ..panel });
        let t = Type::new(12., 580., PAPER);
        let ib = MIDDLE.square(26.);
        self.button(Act::PreviousCar, ib, icons::CHEVRON_LEFT, 19., self.s.car > 0, css("#c2cbd7"));
        let car = Style { min: [Px(40.), Auto], text_align: Align::Center, ..BLOCK };
        self.ui.text(car.text(t.tabular()).nowrap(), &format!("{}호차", self.s.car + 1));
        self.button(Act::NextCar, ib, icons::CHEVRON_RIGHT, 19., self.s.car + 1 < self.j.line.cars, css("#c2cbd7"));
        let ink = self.ui.fade(Act::Seat, css("#ffbe57"), WHITE);
        let sit = Style { border: [0., 0., 0., 1.], border_color: css("#ffffff2b"), ..MIDDLE.pad([0., 8., 0., 11.]) };
        self.ui.control(Act::Seat, true, sit, |ui| {
            ui.text(BLOCK.text(t.color(ink)).nowrap(), if self.s.seated { "일어서기" } else { "앉기" });
        });
        self.ui.tree.leave(at);
    }

    fn score(&mut self, style: Style, small: bool) {
        let Some(r) = self.t.results.last() else { return };
        let t = Type::new(if small { 11. } else { 13. }, 400., PAPER);
        let mut style = style.gaps(if small { 8. } else { 16. });
        style.padding = if small { sides(5., 9.) } else { sides(12., 17.) };
        if !small {
            style.shift = [-0.5, 0.];
        }
        let error = format!("{}{} m", if r.error >= 0. { "+" } else { "" }, reading::fixed(r.error, 2));
        self.ui.add(style, |ui| {
            ui.text(BLOCK.text(t.weight(700.)).nowrap(), &format!("{}　정차", r.name));
            ui.text(BLOCK.text(t).nowrap(), &error);
            ui.text(BLOCK.text(t.weight(700.).color(css("#ffae2d"))).nowrap(), &format!("{} 점", r.score));
        });
    }
}

/// A key of the keyboard beside a label.
fn key(ui: &mut Ui<Act>, style: Style, label: &str) {
    let t = style.text;
    ui.add(style, |ui| {
        ui.say(t, label);
    });
}
