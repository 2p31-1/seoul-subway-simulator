//! Instruments and controls of a large window with a pointer, as src/hud.ts
//! and src/hud.css have them. Small windows and touch screens use `touch`.
mod cab;
mod card;
mod hint;
mod menu;
mod orders;
#[cfg(all(test, target_os = "macos"))]
mod tests;
mod replay;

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
        Area, reading,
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
    /// Panels which take these rules from medium windows also in low ones.
    fn medium(&self) -> bool {
        self.narrow() || self.height <= 570.
    }
    /// Small windows: the cameras have no names, letters are smaller.
    fn compact(&self) -> bool {
        self.width <= 820. || self.height <= 570.
    }
    /// Higher than wide, and small.
    fn upright(&self) -> bool {
        self.width <= 665. && self.height >= self.width
    }
    /// Wider than high, and low.
    fn flat(&self) -> bool {
        self.height <= 480. && self.width > self.height
    }
    fn flattest(&self) -> bool {
        self.flat() && self.height <= 410.
    }
    /// The value for wide, medium, compact, upright and flat windows.
    fn pick<T: Copy>(&self, [wide, medium, compact, upright, flat]: [T; 5]) -> T {
        match () {
            () if self.flat() => flat,
            () if self.upright() => upright,
            () if self.compact() => compact,
            () if self.narrow() => medium,
            () => wide,
        }
    }
    /// Width of the panel to drive with, and the room at its edges.
    fn console(&self) -> (f32, f32) {
        self.pick([(232., 14.), (203., 12.), (174., 10.), (0.48 * (self.width - 20.), 10.), (157., 8.)])
    }
    fn pad(&self) -> f32 {
        if self.compact() { 10. } else { (0.0165 * self.width).clamp(16., 31.) }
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
    /// Offset of the menu in a window which is too low for it.
    pub board: f32,
    /// Large buttons for fingers, and what covers the edges of the screen.
    pub touch: bool,
    pub insets: [f32; 4],
    /// Lower edge of a message over the small controls, which the subtitles
    /// keep clear of. 0 without one.
    pub message: f32,
    /// The control room is not written down.
    pub mute_radio: bool,
    /// An example shows where subtitles are, above everything.
    pub sample: bool,
    /// The list for the control room is open, with the reports or without.
    pub talk: Option<bool>,
    /// The lever for a finger.
    pub lever: Option<Area>,
}
/// Subtitles, and what they keep clear of when they move up.
pub struct Words {
    column: usize,
    above: Vec<usize>,
    /// How far they go down at most.
    most: f32,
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
    /// Panels at the upper edge.
    above: Vec<usize>,
    talk: Option<bool>,
}

/// Build and place the tree of a frame.
pub fn frame(window: Window, show: &Show, hands: &mut Hands<Act>) -> Tree<Act> {
    let ui = Ui::new(BLOCK.width(window.width).height(window.height), hands, window.scale);
    let (ui, list, _) = build(ui, window, show);
    let mut tree = ui.tree;
    tree.place(window.width, window.height);
    if let Some((list, row)) = list.filter(|_| show.scroll.is_none()) {
        bring_to_middle(&mut tree, list, row);
    }
    tree
}
/// Add the instruments and what lies over them. Returns the list of stops
/// and the row of the current one, when they are shown.
pub fn build<'h>(ui: Ui<'h, Act>, window: Window, show: &Show) -> (Ui<'h, Act>, Option<(usize, usize)>, Option<Words>) {
    let (j, t, s) = (show.journey, show.trip, show.scene);
    let route = Color::parse(&j.line.color).unwrap_or(css("#ffa51f"));
    let mut desk = Desk { ui, w: window, j, t, s, route, above: vec![], talk: show.talk };
    let mut words = None;
    if t.fault.is_none() && !show.bare {
        if s.hidden { desk.shown_again() } else { desk.instruments() }
    }
    if t.fault.is_none() && !s.hidden {
        words = desk.subtitles(show).map(|(column, below)| Words { column, above: std::mem::take(&mut desk.above), most: lowest(window, show, below) });
    }
    // Also without the instruments and in an accident.
    if !show.bare && !s.debug.is_empty() {
        desk.debug();
    }
    if t.fault.is_some() && show.layer.is_none() {
        desk.replay(show.touch, show.insets);
    }
    let list = show.layer.and_then(|l| desk.layer(l, show.board, show.insets));
    if let Some(((list, _), at)) = list.zip(show.scroll) {
        desk.ui.tree.nodes[list].scroll = at;
    }
    (desk.ui, list, words)
}
/// Move subtitles up by a share of the room above them, or down until they
/// cover nothing, in a tree which is placed. `others` are controls outside of
/// the tree, `least` is the upper edge of what may be covered.
pub fn raise(tree: &mut Tree<Act>, words: &Words, share: f32, others: &[[f32; 4]], least: f32) {
    let panels = tree.nodes.iter().filter(|n| n.parent == words.column).map(|n| n.area());
    let Some([left, top, right, bottom]) = panels.map(|p| [p[0], p[1], p[0] + p[2], p[1] + p[3]]).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]) else { return };
    let own = words.above.iter().map(|&i| tree.nodes[i].area());
    let all: Vec<_> = own.chain(others.iter().copied()).collect();
    let by = shift([left, top, right - left, bottom - top], &all, share, least, words.most);
    if by != 0. {
        tree.nodes[words.column].layout.location.y += by;
        tree.settle();
    }
}
/// How far down subtitles go at most, so that they stay above a sheet. In the
/// lowest window it is 93 to below the branches. An upright phone has these in
/// rows of 50, one below the other. What begins `below` them stays above the
/// button for the doors.
fn lowest(window: Window, show: &Show, below: bool) -> f32 {
    let rows = if !below && show.bare && window.height >= window.width { show.scene.branches.len() } else { 0 };
    100. + 50. * rows as f32
}
/// How far subtitles at `area` move down, or up if negative.
fn shift(area: [f32; 4], all: &[[f32; 4]], share: f32, least: f32, most: f32) -> f32 {
    const GAP: f32 = 6.;
    let [x, top, w, h] = area;
    let near: Vec<_> = all.iter().filter(|a| a[2] * a[3] > 0. && a[0] < x + w + GAP && a[0] + a[2] > x - GAP).collect();
    // Below one line there may be the next.
    let mut y = top.max(least);
    while let Some(next) = near.iter().filter(|a| a[1] < y + h && a[1] + a[3] + GAP > y).map(|a| a[1] + a[3] + GAP).filter(|&to| to <= top + most).reduce(f32::max) {
        y = next;
    }
    // Without a free place it is the one where the least is covered, which
    // leaves a button rather than a short note.
    let covered = |y: f32| near.iter().map(|a| ((x + w).min(a[0] + a[2]) - x.max(a[0])).max(0.) * ((y + h).min(a[1] + a[3]) - y.max(a[1])).max(0.)).sum::<f32>();
    if covered(y) > 0. {
        let first = top.max(least);
        let places = near.iter().flat_map(|a| [a[1] - GAP - h, a[1] + a[3] + GAP]).filter(|&to| to >= first && to <= top + most);
        y = places.chain([first]).fold(y, |best, to| if covered(to) < covered(best) { to } else { best });
    }
    if y > top {
        return (y - top).ceil();
    }
    let limit = near.iter().filter(|a| a[1] < top).map(|a| a[1] + a[3] + GAP).fold(least, f32::max);
    if limit < top { (share * (limit - top)).round() } else { 0. }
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
        // The list for the control room lies over the panel to drive with.
        let z = if self.talk.is_some() { 1 } else { 0 };
        let top = self.ui.tree.enter(Style { align: Align::Start, z, ..bar.absolute_at([Px(pad), Px(pad), Auto, Px(pad)]) });
        self.trip_card(&read);
        self.tools(&read);
        self.ui.tree.leave(top);
        // The panels one by one: beside a lower one there may be room.
        let nodes = &self.ui.tree.nodes;
        self.above.extend((top + 1..nodes.len()).filter(|&i| nodes[nodes[i].parent].parent == top));
        // In upright windows the cameras have a row of their own below.
        let upright = self.w.upright();
        let column = Style { align: if upright { Align::Auto } else { Align::End }, column: upright, ..bar.absolute_at([Auto, Px(pad), Px(pad), Px(pad)]) };
        let bottom = self.ui.tree.enter(column);
        let row = upright.then(|| self.ui.tree.enter(Style { align: Align::End, ..BLOCK.spread() }));
        self.speedometer(&read);
        if !upright {
            self.views();
        }
        self.console(&read);
        if let Some(row) = row {
            self.ui.tree.leave(row);
            self.views();
        }
        self.ui.tree.leave(bottom);
        if self.s.score && !self.beside_card() {
            let at = [Px(pad), Auto, Auto, Part(0.5)];
            self.above.push(self.ui.tree.nodes.len());
            self.score(PANEL.absolute_at(at), false);
        }
        self.ui.tree.leave(at);
    }
    /// Readings for developers at the left edge, where no instrument is.
    fn debug(&mut self) {
        let t = Type::new(11., 600., css("#86ebc7")).line(1.5).tabular();
        let style = Style { column: true, shift: [0., -0.5], ..BLOCK.pad(sides(6., 9.)).fill(css("#08111cb8")).round(6.) };
        let (lines, pad) = (&self.s.debug, self.w.pad());
        self.ui.add(style.absolute_at([Part(0.5), Auto, Auto, Px(pad)]), |ui| {
            for line in lines {
                ui.text(BLOCK.text(t).nowrap(), line);
            }
        });
    }
    /// The trip card shows the next limits, and other panels hang below it.
    fn guided(&self) -> bool {
        self.t.mode == Mode::Drive
    }
    fn beside_card(&self) -> bool {
        self.w.medium()
    }

    fn tools(&mut self, read: &reading::Reading) {
        let narrow = self.w.narrow();
        let w = self.w;
        let (flat, spare) = (w.flat(), w.flat() || w.upright());
        // A few windows have the state beside the buttons, not below them.
        let beside = w.flattest();
        let column = Style { align: Align::End, column: !beside, position: Position::Relative, ..COLUMN.gaps(if flat { 6. } else { 10. }).fixed() };
        let at = self.ui.tree.enter(column);
        if beside {
            self.state(read);
        }
        let ink = css("#e0e7ef");
        let flying = self.s.view.flying();
        let ib = match () {
            () if beside || spare && flying => MIDDLE.width(25.).height(30.),
            () if w.compact() => MIDDLE.width(31.).height(30.),
            () => MIDDLE.square(36.),
        };
        let row = PANEL.pad(if spare { all(3.) } else { [5., 6., 5., 14.] }).gaps(if narrow { 0. } else { 3. });
        let buttons = self.ui.tree.enter(row);
        let watch = Style { border: [0., 1., 0., 0.], border_color: css("#ffffff21"), padding: [0., 12., 0., 0.], ..BLOCK.margin(0., 2., 0., 0.) };
        if !spare {
            self.ui.text(watch.nowrap().text(Type::new(if w.compact() { 12. } else { 14. }, 620., PAPER).tabular()), &read.watch);
        }
        let h = self.ui.over(Act::Rate);
        let label = Type::new(13., 700., ink.mix(WHITE, h));
        self.ui.control(Act::Rate, true, ib.round(9.).fill(Color::CLEAR.mix(css("#ffffff11"), h)), |ui| {
            ui.say(label, &format!("{}×", self.s.rate));
        });
        let sound = if self.s.muted { icons::VOLUME_OFF } else { icons::VOLUME_2 };
        if self.t.talk.is_some() {
            let ink = if self.talk.is_some() { css("#8fd0ff") } else { ink };
            self.button(Act::Talk, ib, icons::RADIO, 19., true, ink);
        }
        self.button(Act::Pause, ib, icons::PAUSE, 19., true, ink);
        if !w.upright() {
            self.button(Act::Sound, ib, sound, 19., true, ink);
        }
        if !spare || flying {
            self.button(Act::Hide, ib, icons::EYE_OFF, 19., true, ink);
        }
        if !w.upright() {
            self.button(Act::Menu, ib, icons::SETTINGS, 19., true, ink);
        }
        self.button(Act::Map, ib, icons::MAP_ICON, 19., true, ink);
        self.ui.tree.leave(buttons);
        if !beside {
            self.state(read);
        }
        if matches!(self.s.view, View::Passenger | View::Window) {
            self.seats();
        }
        self.topics();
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
        if read.slip {
            t.color = css("#ffda8e");
            dot = (css("#ffbc44"), Shadow::drop(0., 8., css("#ffbc44")));
        }
        if read.buzzing {
            t = t.color(css("#ffda8e")).tabular();
            pill = pill.pad([7., 7., 7., 7.]).gaps(4.);
            dot = (css("#ffbc44"), Shadow::drop(0., 8., css("#ffbc44")));
        }
        if self.w.upright() {
            t.size = 10.;
            if !read.buzzing {
                pill = pill.pad([6., 9., 6., 9.]);
            }
        }
        if self.w.flattest() {
            t.size = 11.;
            (pill.padding[1], pill.padding[3]) = (6., 6.);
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
        let small = self.w.width <= 665.;
        let panel = if small { PANEL.pad(sides(3., 5.)) } else { PANEL.pad([4., 6., 4., 6.]).gaps(3.) }.round(12.);
        let panel = Style { min: [Auto, Px(if small { 32. } else { 39. })], ..panel };
        let at = self.ui.tree.enter(if self.w.flattest() { panel.absolute_at([Px(40.), Px(161.), Auto, Auto]) } else { panel });
        self.ui.tree.nodes[at].action = Some(Act::Cars);
        let t = Type::new(if small { 10. } else { 12. }, 580., PAPER);
        let ib = MIDDLE.square(if small { 20. } else { 26. });
        let size = if small { 14. } else { 19. };
        self.button(Act::PreviousCar, ib, icons::CHEVRON_LEFT, size, self.s.car > 0, css("#c2cbd7"));
        let car = Style { min: [Px(if small { 33. } else { 40. }), Auto], text_align: Align::Center, ..BLOCK };
        self.ui.text(car.text(t.tabular()).nowrap(), &format!("{}호차", self.s.car + 1));
        self.button(Act::NextCar, ib, icons::CHEVRON_RIGHT, size, self.s.car + 1 < self.j.line.cars, css("#c2cbd7"));
        let ink = self.ui.fade(Act::Seat, css("#ffbe57"), WHITE);
        let sit = Style { border: [0., 0., 0., 1.], border_color: css("#ffffff2b"), ..MIDDLE.pad(if small { [0., 3., 0., 6.] } else { [0., 8., 0., 11.] }) };
        self.ui.control(Act::Seat, true, sit, |ui| {
            ui.text(BLOCK.text(t.color(ink)).nowrap(), if self.s.seated { "일어서기" } else { "앉기" });
        });
        self.ui.tree.leave(at);
    }

    fn score(&mut self, style: Style, small: bool) {
        let Some(r) = self.t.results.last() else { return };
        let mut t = Type::new(if small { 11. } else { 13. }, 400., PAPER);
        let low = self.w.height <= 690. && self.w.height >= self.w.width;
        if low {
            t = t.line(1.1);
        }
        let mut style = style.gaps(if small { 8. } else { 16. });
        style.padding = if small { sides(if low { 1. } else { 5. }, 9.) } else { sides(12., 17.) };
        if !small {
            style.shift = [-0.5, 0.];
        }
        let named = self.w.width > 670.;
        let error = format!("{}{} m", if r.error >= 0. { "+" } else { "" }, reading::fixed(r.error, 2));
        self.ui.add(style, |ui| {
            if named {
                ui.text(BLOCK.text(t.weight(700.)).nowrap(), &format!("{}　정차", r.name));
            }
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
