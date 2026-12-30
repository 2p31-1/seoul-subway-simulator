//! Where everything goes: src/touch-hud.css with the rules it inherits from
//! src/hud.css, as numbers. Lengths are points.
use super::{
    draw::{Area, Draw, Edge, Label, Type, label, rgb, rgba, up, wrapped},
    lever::{Fit, Lever},
    pad::{Form, Pad, Space},
    reading::{Control, Reading},
    trip::{Journey, Mode, Phase, Scene, Talk, Trip, View},
};
use crate::{canvas::color::Color, core::pan::{self, Room}};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub width: f32,
    pub height: f32,
    /// Pixels per point.
    pub scale: f32,
    /// Safe areas: top, right, bottom, left.
    pub insets: [f32; 4],
    /// Edges lie on whole points instead of pixels, as in the emulated
    /// browser the tests compare with.
    pub whole_points: bool,
    /// The system asks for more contrast: dark plates behind the readings.
    pub contrast: bool,
    pub lever: Fit,
    /// Size of the buttons to walk and fly, 1 for the usual one.
    pub pad: f32,
}
impl Screen {
    pub fn new(width: f32, height: f32, scale: f32, insets: [f32; 4]) -> Self {
        Self { width, height, scale, insets, whole_points: false, contrast: false, lever: Fit::default(), pad: 1. }
    }
    /// Windows in which the interpreted web interface shows this layout. The
    /// native one has it wherever fingers are the pointers.
    pub fn small(width: f32, height: f32) -> bool {
        width < 900. || height <= 570.
    }
    pub(super) fn landscape(&self) -> bool {
        self.width > self.height
    }
    pub(super) fn tablet(&self) -> bool {
        self.width >= 700. && self.height >= 700.
    }
    /// A phone on its side.
    pub(super) fn short(&self) -> bool {
        self.landscape() && self.height <= 500.
    }
    /// What nothing comes closer to: the left and the right edge.
    pub(super) fn sides(&self) -> [f32; 2] {
        let edge = if self.tablet() { 18. } else { 10. };
        [self.insets[3].max(edge), self.insets[1].max(edge)]
    }
    /// Distance of two notches of the lever at its size 1.
    pub(super) fn step(&self) -> f32 {
        match () {
            () if self.tablet() => 17.,
            () if self.height <= 380. => 10.5,
            () => 13.,
        }
    }
    /// Steps per point to which edges are rounded.
    pub fn grid(&self) -> f32 {
        if self.whole_points { 1. } else { self.scale }
    }
    fn border(&self, w: f32) -> f32 {
        (w * self.grid()).floor().max(1.) / self.grid()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sheet {
    Views,
    Cab,
    Menu,
    /// What the control room can be asked.
    Radio,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Press {
    Power,
    Neutral,
    Brake,
    Emergency,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fly {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    /// Down until it is pressed again.
    Crouch,
    /// On until it is pressed again or the walk ends.
    Run,
}
/// What lies under a finger. Everything which is not listed is the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// The next stop, which opens the list of stops.
    Stops,
    Toggle(Sheet),
    /// The lever between its buttons, or a disabled one of them.
    Lever,
    Handle(Press),
    Fly(Fly),
    /// Fly faster or slower from now on.
    Pace(bool),
    ResetCamera,
    Reverser(i32),
    SwitchPower,
    SwitchSignal,
    Door,
    Ato,
    PreviousCar,
    NextCar,
    Seat,
    View(View),
    Dispatch,
    SwapMode,
    AutoDoors,
    Headlight,
    Foglight,
    CabLamp,
    Wiper,
    Assist,
    Regen,
    Pause,
    Rate,
    Sound,
    Map,
    Settings,
    Help,
    Fullscreen,
    /// Hold the screen upright, or lying.
    Hold(bool),
    HideInstruments,
    ShowInstruments,
    Branch(usize),
    /// Repeat the order of the control room.
    Answer,
    /// Ask or tell the control room this, or turn to the other page.
    Topic(u8),
    TopicPage,
    /// The background of a sheet or of a group of buttons.
    Panel,
}
/// Something to touch, also for assistive technology.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub part: Part,
    pub area: Area,
    pub enabled: bool,
    /// State of a switch.
    pub on: Option<bool>,
    pub name: String,
    /// In an open sheet. The list of stops has a button there as well.
    pub sheet: bool,
}
impl Spot {
    /// The same for one button as long as the program runs.
    pub fn number(&self) -> u32 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        match self.part {
            // A disabled part of the lever is only known by its name.
            Part::Lever | Part::Handle(_) => self.name.hash(&mut h),
            part => (part, self.sheet).hash(&mut h),
        }
        h.finish() as u32
    }
}
/// Buttons which come to the thumb when the train can act on them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Reverser,
    Changeover,
    Door,
    Ato,
    /// The control room waits for an answer.
    Answer,
    /// In the cab, while it rains or snows.
    Wiper,
}
impl Cue {
    pub const ALL: [Self; 6] = [Self::Reverser, Self::Changeover, Self::Door, Self::Ato, Self::Answer, Self::Wiper];
    pub fn due(self, t: &Trip, s: &Scene) -> bool {
        if self == Self::Wiper {
            return s.wiper.wet && s.view == View::Cab && !s.dispatch;
        }
        t.mode == Mode::Drive
            && match self {
                Self::Reverser => {
                    t.speed == 0. && (t.phase == Phase::Missed || t.reverser != 1 && t.phase != Phase::Open)
                }
                Self::Changeover => t.changeover.as_ref().is_some_and(|c| !c.notice.is_empty()),
                Self::Door => matches!(t.phase, Phase::Open | Phase::Stopped),
                Self::Ato => t.ato || t.ato_available && t.phase == Phase::Closed && t.buzzer <= 0.,
                Self::Wiper => false,
                Self::Answer => super::orders::asks(t),
            }
    }
}
/// State of the controls themselves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub awake: bool,
    pub sheet: Option<Sheet>,
    /// The list for the control room shows the reports.
    pub reports: bool,
    /// In order of appearance.
    pub cues: Vec<Cue>,
    pub gripped: bool,
    /// How far the emergency button has filled.
    pub arming: Option<f32>,
    /// Position of the knob in notches, while it glides to a new one.
    pub knob: f32,
    pub pressed: Option<Part>,
    /// How far that button has given way, 0 to 1.
    pub sink: f32,
    /// The person runs as long as it goes forward.
    pub running: bool,
    /// Distance an open sheet is scrolled.
    pub scroll: f32,
    /// How much its scroll bar shows, 0 to 1.
    pub bar: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub draws: Vec<Draw>,
    pub spots: Vec<Spot>,
    /// Background of the knob of the lever, in `draws`.
    pub knob: Option<usize>,
    /// How far the open sheet can scroll.
    pub overflow: f32,
    /// Height of its window.
    pub tall: f32,
    /// Which form the pad to walk and fly has, and where it is.
    pub(super) pad: Option<(usize, Pad)>,
}
impl Frame {
    pub fn room(&self) -> Room {
        Room { range: self.overflow, tall: self.tall }
    }
    pub fn at(&self, x: f32, y: f32) -> Option<&Spot> {
        self.spots.iter().rev().find(|s| s.area.contains(x, y))
    }
    /// What is written outside of the buttons, a line at a time, for a
    /// screen reader.
    pub fn texts(&self) -> Vec<(String, Area)> {
        let mut lines: Vec<(String, Area, f32)> = vec![];
        for d in &self.draws {
            let Draw::Text { label, x, y, .. } = d else { continue };
            let area = Area { x: *x, y: y - label.ascent, w: label.width, h: label.height };
            let (cx, cy) = (area.x + area.w / 2., area.y + area.h / 2.);
            let written = !label.text.trim().is_empty();
            if !written || self.spots.iter().any(|s| !s.name.is_empty() && s.area.contains(cx, cy)) {
                continue;
            }
            match lines.last_mut() {
                // Parts of one line, as "2.00" and "km".
                Some((text, line, base)) if (*base - y).abs() < 4. && area.x >= line.x && area.x - line.x - line.w < 24. => {
                    if !text.ends_with(' ') {
                        text.push(' ');
                    }
                    text.push_str(&label.text);
                    let (top, right) = (line.y.min(area.y), area.x + area.w);
                    let bottom = (line.y + line.h).max(area.y + area.h);
                    *line = Area { x: line.x, y: top, w: right - line.x, h: bottom - top };
                }
                _ => lines.push((label.text.clone(), area, *y)),
            }
        }
        lines.into_iter().map(|(text, area, _)| (text.trim().to_string(), area)).collect()
    }
}

const WHITE: Color = rgb(0xffffff);
const AMBER: Color = rgb(0xffae2d);
const ON_AMBER: Color = rgb(0x1c160a);
const PILL: Color = rgba(0x0d141eb8);
const KEY: Color = rgb(0x263241);
const KEY_TEXT: Color = rgb(0xe2ebf5);
const PLATE: Color = rgba(0x0d141ecc);
const FAINT: Color = rgba(0xffffff0d);
const ON: Color = rgb(0x185143);
const ON_TEXT: Color = rgb(0x87f5ce);

fn handle(control: Control) -> Color {
    match control {
        Control::Power => rgba(0x0b7d5ce6),
        Control::Brake => rgba(0xbd5a18e6),
        Control::Coast => rgba(0x33404fe0),
    }
}

struct Row {
    label: Label,
    color: Color,
    /// Space before it, beyond the gap.
    lead: f32,
}
fn item(text: &str, t: Type, color: Color) -> Row {
    Row { label: label(text, t), color, lead: 0. }
}

struct Build<'a> {
    screen: &'a Screen,
    journey: &'a Journey,
    trip: &'a Trip,
    scene: &'a Scene,
    read: &'a Reading,
    pose: &'a Pose,
    out: Frame,
    /// Inside a sheet, which clips its buttons.
    within: Option<Area>,
    top: f32,
    low: f32,
    left: f32,
    right: f32,
    /// Where the room below the next stop and the branches begins.
    free: f32,
    /// Width of the pad to walk and fly, 0 without one.
    pad: f32,
    /// Width of the buttons to jump and climb beside it.
    jump: f32,
    /// The upper edge of these.
    climb: f32,
    /// The pad with all words, which stays as it is without them: nothing
    /// moves under a thumb.
    grown: Option<(usize, Pad)>,
    /// Passengers have none, but the same room for the rest.
    lever: Lever,
}

pub fn build(screen: &Screen, journey: &Journey, trip: &Trip, scene: &Scene, read: &Reading, pose: &Pose) -> Frame {
    let ([left, right], [top, _, bottom, _]) = (screen.sides(), screen.insets);
    let pads = !scene.hidden && trip.phase != Phase::Derailed && (scene.view.flying() || scene.view.riding());
    let grown = if pads && !pose.awake {
        build(screen, journey, trip, scene, read, &Pose { awake: true, ..pose.clone() }).pad
    } else {
        None
    };
    let own = if trip.mode == Mode::Drive { screen.lever } else { Fit { size: 1., place: 0., ..screen.lever } };
    let mut b = Build {
        screen,
        journey,
        trip,
        scene,
        read,
        pose,
        out: Frame::default(),
        within: None,
        top: top.max(6.),
        low: bottom.max(8.),
        left,
        right,
        free: top.max(6.) + 52.,
        pad: 0.,
        jump: 0.,
        climb: f32::MAX,
        grown,
        lever: Lever::new(&Screen { lever: own, ..*screen }, scene.lefty),
    };
    if scene.hidden {
        b.hidden();
    } else if trip.phase != Phase::Derailed {
        b.next_stop();
        b.toggle(Sheet::Menu, screen.width - b.right - 44., b.top);
        b.left_column();
        if trip.mode == Mode::Drive {
            b.lever();
        }
        b.branches();
        match pose.sheet {
            Some(Sheet::Views) => b.views(),
            Some(Sheet::Cab) => b.cab(),
            Some(Sheet::Menu) => b.menu(),
            Some(Sheet::Radio) => b.radio(),
            None => (),
        }
        if pose.gripped && trip.mode == Mode::Drive {
            b.grasp();
        }
    }
    // Also without the instruments and in an accident.
    b.debug();
    b.out
}

impl Build<'_> {
    fn draw(&mut self, d: Draw) {
        self.out.draws.push(d);
    }
    fn spot(&mut self, part: Part, area: Area, enabled: bool, name: &str) -> &mut Spot {
        let area = match self.within {
            Some(w) => {
                let (x, y) = (area.x.max(w.x), area.y.max(w.y));
                Area::new(x, y, area.right().min(w.right()) - x, area.bottom().min(w.bottom()) - y)
            }
            None => area,
        };
        self.out.spots.push(Spot { part, area, enabled, on: None, name: name.to_owned(), sheet: self.within.is_some() });
        self.out.spots.last_mut().unwrap()
    }
    /// A button shrinks a little under the finger.
    fn begin(&mut self, part: Part, area: Area) -> bool {
        let pressed = self.pose.pressed == Some(part);
        if pressed {
            let z = 1. - 0.03 * self.pose.sink;
            self.draw(Draw::Zoom(area.x + area.w / 2., area.y + area.h / 2., z));
        }
        pressed
    }
    fn end(&mut self, pressed: bool) {
        if pressed {
            self.draw(Draw::Pop);
        }
    }
    fn fade(&mut self, alpha: f32) {
        self.draw(Draw::Fade(alpha));
    }
    /// `top` is the top of the line box.
    fn text(&mut self, l: Label, x: f32, top: f32, color: Color, ink: bool) {
        let y = top + l.ascent;
        if l.text.is_empty() {
            return;
        }
        self.draw(Draw::Text { label: l, x, y, color, ink });
    }
    /// Text in the middle of a box.
    fn centred(&mut self, text: &str, t: Type, area: Area, color: Color) {
        let l = label(text, t);
        let at = area.middle(l.width, l.height);
        self.text(l, at.x, at.y, color, false);
    }
    fn icon(&mut self, name: &'static str, area: Area, color: Color, edge: Edge) {
        self.draw(Draw::Icon { name, area, color, edge });
    }
    /// Words on one base line. Returns the height of the line.
    fn baseline(&mut self, row: Vec<Row>, mut x: f32, top: f32, gap: f32) -> f32 {
        let (ascent, height) = extent(&row);
        for (i, r) in row.into_iter().enumerate() {
            x += r.lead + if i > 0 { gap } else { 0. };
            let (w, y) = (r.label.width, top + ascent - r.label.ascent);
            self.text(r.label, x, y, r.color, true);
            x += w;
        }
        height
    }
    /// The old rules for a window which is not large.
    fn compact(&self) -> bool {
        self.screen.width <= 820. || self.screen.height <= 570.
    }

    fn hidden(&mut self) {
        let at = Area::new(self.screen.width - self.right - 44., self.top, 44., 44.);
        let pressed = self.begin(Part::ShowInstruments, at);
        self.fade(0.5);
        self.draw(Draw::Fill(at, 10., rgba(0x00000044)));
        self.icon("Eye", at.middle(18., 18.), WHITE, Edge::None);
        self.draw(Draw::Pop);
        self.end(pressed);
        self.spot(Part::ShowInstruments, at, true, "계기판 표시");
    }

    fn next_stop(&mut self) {
        let (s, r) = (self.screen, self.read);
        let tablet = s.tablet();
        let awake = self.pose.awake;
        // Room between a plate and its text, across and down.
        let (side, lid) = if s.contrast { (8., 4.) } else { (0., 2.) };
        let head = self.head();
        let x = head + side;
        let most = s.width - head - self.right - if s.short() { 120. } else { 52. };
        let small = if tablet { 14. } else { 12. };

        let when = item(r.when, Type::new(small, 600.), if r.guided { rgb(0xb9cfdf) } else { rgb(0xe6eef7) });
        let name = Type::new(if tablet { 23. } else { 18. }, 730.).spacing(if tablet { -0.23 } else { -0.18 });
        let meters = Type::new(if tablet { 17. } else { 14. }, if r.guided { 650. } else { 700. }).tabular();
        let mut meters = item(&r.meters, meters, if r.guided { rgb(0xecf5ff) } else { WHITE });
        meters.lead = 2.;

        // The heading shows after a tap: line, destination and a chevron.
        let badge = label(&self.journey.line.short, Type::new(10., 810.).spacing(-0.35));
        let badge_width = (badge.width + 2. * s.border(2.9)).max(20.);
        let line = label(&self.journey.line.name, Type::new(13., 650.));
        let destination = Type::new(12., 400.);
        let heading = badge_width + line.width + label(&r.destination, destination).width + 16. + 18.;

        let mut width = most;
        if r.guided {
            width = if s.landscape() && s.height <= 480. {
                240.
            } else if !s.landscape() && s.width <= 665. {
                260.
            } else if s.width <= 1080. {
                286.
            } else {
                336.
            };
        } else {
            let stop = when.label.width + label(&r.next, name).width + meters.label.width + 14.;
            width = width.min(stop.max(132.).max(if awake { heading } else { 0. }) + 2. * side);
        }
        let outer = width.min(most);
        let width = outer - 2. * side;

        let mut y = self.top + lid;
        let start = self.out.draws.len();
        if awake {
            let room = (width - heading + label(&r.destination, destination).width).max(0.);
            let dest = shortened(&r.destination, destination, room);
            let h = line.height.max(dest.height).max(20.);
            let mut at = x;
            let mark = Area::new(at, y + (h - 20.) / 2., badge_width, 20.);
            let route = Color::parse(&self.journey.line.color).unwrap_or(WHITE);
            self.draw(Draw::Fill(mark, 99., route));
            let inner = mark.middle(badge.width, badge.height.min(10.));
            let badge = label(&self.journey.line.short, Type::new(10., 810.).spacing(-0.35).line(10.));
            self.text(badge, inner.x, inner.y, WHITE, true);
            at += badge_width + 6.;
            let top = y + (h - line.height) / 2.;
            let w = line.width;
            self.text(line, at, top, WHITE, true);
            at += w + 6.;
            let (w, top) = (dest.width.min(room), y + (h - dest.height) / 2.);
            self.text(dest, at, top, rgb(0xe6eef7), true);
            at += w + 6.;
            self.icon("ChevronDown", Area::new(at, y + (h - 16.) / 2., 16., 16.), rgb(0x96a5b6), Edge::Icon);
            y += h + 3.;
        }

        // Long names break rather than push the distance away.
        let room = width - when.label.width - meters.label.width - 14.;
        let free = r.guided && self.compact();
        let mut lines = wrapped(&r.next, name, if free { room } else { f32::MAX }, true);
        let more = lines.split_off(1);
        let first = lines.remove(0);
        // A broken name fills all the room there is.
        if !more.is_empty() {
            meters.lead += room - first.width;
        }
        let indent = x + when.label.width + 6.;
        let row = vec![when, Row { label: first, color: WHITE, lead: 0. }, meters];
        y += self.baseline(row, x, y, 6.);
        for l in more {
            let h = l.height;
            self.text(l, indent, y, WHITE, true);
            y += h;
        }

        y += 3.;
        let bar = Area::new(x, y, 132., 2.);
        self.draw(Draw::Shadow(bar, 0., [0., 2., 0.], super::draw::INK));
        self.draw(Draw::Fill(bar, 0., rgba(0xffffff59)));
        let route = Color::parse(&self.journey.line.color).unwrap_or(WHITE);
        // Steps of a pixel: a smaller change would only be painted again.
        let w = (132. * r.progress as f32 * s.grid() + 0.5).floor() / s.grid();
        self.draw(Draw::Fill(Area { w, ..bar }, 0., route));
        y += 2.;

        let guide = Type::new(small, 400.).line(small * 1.35).tabular();
        let strong = Type { weight: 680., ..guide };
        let plain = rgb(0xf0f5fb);
        if let Some(p) = r.pass.as_ref().filter(|p| awake || p.near) {
            let lead = item("통과", guide, plain);
            let distance = item(&p.distance, guide, plain);
            let mut time = item(&p.time, guide, rgb(0x85e5d3));
            time.lead = 2.;
            let room = width - lead.label.width - distance.label.width - time.label.width - 17.;
            let mut lines = wrapped(&p.name, strong, room.max(1.), true);
            let more = lines.split_off(1);
            let first = lines.remove(0);
            let mut distance = distance;
            if !more.is_empty() {
                distance.lead = room - first.width;
            }
            let indent = x + lead.label.width + 5.;
            y += 3.;
            y += self.baseline(vec![lead, Row { label: first, color: WHITE, lead: 0. }, distance, time], x, y, 5.);
            for l in more {
                let h = l.height;
                self.text(l, indent, y, WHITE, true);
                y += h;
            }
        }
        if let Some(l) = r.limit_ahead.as_ref().filter(|l| awake || l.near) {
            let caution = !l.notice.is_empty();
            let tint = if caution { rgb(0xffc371) } else { WHITE };
            let mut row = vec![item(&l.kind, guide, plain), item(&l.limit, strong, tint)];
            if caution {
                row.push(item(l.notice, Type { size: small * 0.93, weight: 700., ..guide }, tint));
            }
            if !l.distance.is_empty() {
                let mut d = item(&l.distance, guide, plain);
                d.lead = 2.;
                row.push(d);
            }
            y += 3.;
            y += self.baseline(row, x, y, 5.);
        }

        // A button keeps short content in the middle of its least height.
        let content = y - self.top - lid;
        let height = (content + 2. * lid).max(44.);
        let shift = (height - content - 2. * lid) / 2.;
        if shift > 0. {
            self.out.draws[start..].iter_mut().for_each(|d| lower(d, shift));
        }
        // The button is as wide as the line below it.
        let below = self.identity();
        let wide = below.iter().map(|r| r.0.width + r.2).sum::<f32>() + 7. * below.len().saturating_sub(1) as f32;
        let all = Area::new(head, self.top, outer.max(wide.min(most)), height);
        if s.contrast {
            self.out.draws.insert(start, Draw::Fill(all, 10., PLATE));
        }
        self.spot(Part::Stops, all, true, "정차역과 현재 위치");
        let y = self.top + height + 2.;
        let tall = below.iter().map(|r| r.0.height).fold(0., f32::max);
        let mut x = head;
        for (l, color, pad) in below {
            x += pad;
            let (w, top) = (l.width, y + (tall - l.height) / 2.);
            self.text(l, x, top, color, true);
            x += w + 7.;
        }
        self.free = y + tall + 6.;
        self.timetable(x + 3., y, tall);
    }
    /// When the train has to be where, behind the clock at `x` and below it.
    fn timetable(&mut self, x: f32, y: f32, tall: f32) {
        let Some(times) = &self.read.times else { return };
        let t = Type::new(12., 600.).line(tall.max(14.4)).tabular();
        // Thin grey letters are lost before a white sky.
        let (plain, strong) = (rgb(0xdde7f1), rgb(0xeef4fb));
        let part = |(name, value): &(&'static str, String)| {
            let mut list = vec![];
            if !name.is_empty() {
                list.push((label(name, Type { weight: 530., ..t }), plain));
            }
            list.push((label(value, t), strong));
            list
        };
        let mut lines: Vec<Vec<Vec<(Label, Color)>>> = vec![times.first.iter().map(part).collect(), times.second.iter().map(part).collect()];
        lines[0].extend(times.late.iter().map(|(words, how)| vec![(label(words, t), how.color())]));
        // The pad is laid out later and stays below these lines.
        let (left, most) = self.beside(false);
        let (mut x, mut y, high) = (x, y, tall.max(14.4) + 2.);
        let mut fresh = false;
        for (i, line) in lines.into_iter().filter(|l| !l.is_empty()).enumerate() {
            if i > 0 && !fresh {
                (x, y, fresh) = (left, y + high, true);
            }
            for part in line {
                let wide = part.iter().map(|p| p.0.width + 4.).sum::<f32>() - 4.;
                if !fresh && x + wide > left + most.min(340.) {
                    (x, y) = (left, y + high);
                }
                for (l, color) in part {
                    let w = l.width;
                    self.text(l, x, y, color, true);
                    x += w + 4.;
                }
                (x, fresh) = (x + 5., false);
            }
        }
        self.free = y + high + 4.;
    }
    /// Clock, notice and frame counter below the next stop: each with its
    /// colour and the room before it.
    fn identity(&self) -> Vec<(Label, Color, f32)> {
        let mut row = Vec::new();
        let tone = rgb(0xeef4fb);
        // The clock stays when the other readings go.
        row.push((label(&self.read.watch, Type::new(12., 620.).spacing(0.275).line(14.4).tabular()), tone, 0.));
        if self.pose.awake {
            row.push((label("비공식 시뮬레이터", Type::new(11., 530.).spacing(0.275).line(13.2)), tone, 0.));
        }
        if let Some(fps) = &self.scene.fps {
            let size = if self.screen.width <= 375. { 9. } else { 11. };
            let l = label(fps, Type::new(size, 700.).spacing(0.275).line(size).tabular());
            let pad = (size * 4.2 - l.width).max(0.);
            row.push((l, rgb(0x86ebc7), pad));
        }
        row
    }

    fn toggle(&mut self, sheet: Sheet, x: f32, y: f32) {
        let (icon, name) = match sheet {
            Sheet::Views => ("Camera", "시점"),
            Sheet::Cab => ("Gamepad2", "운전대"),
            Sheet::Menu => ("Ellipsis", "메뉴"),
            Sheet::Radio => ("Radio", "무전"),
        };
        let at = Area::new(x, y, 44., 44.);
        let open = self.pose.sheet == Some(sheet);
        let color = if open { rgb(0xffce7a) } else { WHITE };
        let quiet = !open && !self.pose.awake && !self.screen.contrast;
        let pressed = self.begin(Part::Toggle(sheet), at);
        if quiet {
            self.fade(0.82);
        }
        if self.screen.contrast {
            self.draw(Draw::Fill(at, 14., PLATE));
        }
        self.icon(icon, at.middle(22., 22.), color, Edge::Icon);
        if self.pose.awake {
            let l = label(name, Type::new(11., 650.));
            let x = x + 22. - l.width / 2.;
            self.text(l, x, y + 35., color, true);
        }
        if quiet {
            self.draw(Draw::Pop);
        }
        self.end(pressed);
        self.spot(Part::Toggle(sheet), at, true, name).on = Some(open);
    }

    /// Room of the button for the radio.
    fn third(&self) -> f32 {
        if self.trip.talk.is_some() { 50. } else { 0. }
    }
    /// What the control room can be asked: few and low rows, for one thumb.
    fn radio(&mut self) {
        let Some(talk) = &self.trip.talk else { return };
        let reports = self.pose.reports;
        let mut list: Vec<_> = talk.page(reports).map(|t| (Part::Topic(t.id), t.label.clone(), !talk.busy)).collect();
        if talk.turns(reports) {
            list.push((Part::TopicPage, Talk::turn(reports).to_owned(), true));
        }
        let columns = if self.screen.short() { 3 } else { 2 };
        let area = self.sheet(Sheet::Radio, list.len().div_ceil(columns) as f32 * 44. - 4.);
        let w = (area.w - 4. * (columns - 1) as f32) / columns as f32;
        for (i, (part, name, enabled)) in list.into_iter().enumerate() {
            let (c, r) = ((i % columns) as f32, (i / columns) as f32);
            let color = if part == Part::TopicPage { rgb(0x8fd0ff) } else { KEY_TEXT };
            let b = Button { enabled, alpha: if enabled { 1. } else { 0.44 }, ..self.slab(part, &name, if part == Part::TopicPage { FAINT } else { KEY }, color) };
            self.plate(&b, Area::new(area.x + c * (w + 4.), area.y + r * 44., w, 40.), None);
        }
        self.close();
    }
    /// Messages, camera pad, speed and the sheet buttons, from below.
    fn left_column(&mut self) {
        let (s, lefty) = (self.screen, self.scene.lefty);
        let mut x0 = self.left;
        let mut x1 = s.width - self.right - self.beam() - 4.;
        if lefty {
            x0 += self.beam() + 12.;
            x1 = s.width - self.right;
        }
        let base = s.height - self.low;
        let mut y = base - 44.;
        // The row reaches 8 to the left of its content.
        let x = if lefty { x1 - 94. - self.third() } else { x0 - 8. };
        self.toggle(Sheet::Views, x, y);
        self.toggle(Sheet::Cab, x + 50., y);
        if self.trip.talk.is_some() {
            self.toggle(Sheet::Radio, x + 100., y);
        }
        y -= 6.;
        y = self.speed(x0, x1, y);
        let covered = matches!(self.pose.sheet, Some(Sheet::Views | Sheet::Cab | Sheet::Radio));
        if self.scene.view.flying() || self.scene.view.riding() {
            y = self.flight(x0, x1, y - 6., covered);
        }
        if covered {
            return;
        }
        // Clear of the button to jump.
        let clear = self.jump + if self.jump > 0. { 18. } else { 20. };
        let beside = 170_f32.max(self.pad + 12.);
        let (a, b, bottom) = if s.landscape() && lefty {
            (x0 + clear, x1 - beside, base)
        } else if s.tablet() {
            (x0 + 150., x1 - 90., base)
        } else if s.landscape() {
            (x0 + beside, x1 - clear, base)
        } else {
            (x0, x1, y - 6.)
        };
        self.cues(a, b, bottom);
    }

    /// Returns the top.
    fn speed(&mut self, x0: f32, x1: f32, bottom: f32) -> f32 {
        let (s, r) = (self.screen, self.read);
        let (side, lid) = if s.contrast { (8., 4.) } else { (0., 0.) };
        let (x0, x1, bottom) = (x0 + side, x1 - side, bottom - lid);
        let tablet = s.tablet();
        let size = if tablet { 66. } else { 46. };
        let sign = if tablet { 40. } else { 29. };
        let speed = Type { narrow: true, ..Type::new(size, 600.).line(size * 0.86) };
        let speed = label(&r.speed, speed);
        let mut first = speed.width.max(up(size * 1.1));
        let mut second = sign;

        // Too narrow or too low windows have no room for the target.
        let shown = (self.pose.awake || r.approach || r.overspeed)
            && s.width > 355.
            && !(s.landscape() && s.height <= 480.);
        let small = Type::new(if tablet { 14. } else { 12. }, 400.).tabular();
        let tone = rgb(0xf0f5fb);
        let target = [
            (label("목표 ", small), tone),
            (label(&r.ideal, Type { weight: 700., ..small }), rgb(0xf9fafd)),
        ];
        let braking = label(&r.braking, small);
        let target_width = up(target[0].0.width + target[1].0.width);
        let mut height = 0.;
        if shown {
            let wide = target_width + 9. + braking.width;
            let more = ((wide - first - 7. - second) / 2.).max(0.);
            first += more;
            second += more;
            height = braking.height.max(target[0].0.height).max(target[1].0.height) + 5.;
        }
        let total = first + 7. + second;
        let row = if self.compact() { 2. } else { 5. };
        let tall = speed.height.max(sign);
        let top = bottom - 3. - 5. - row - tall - if shown { height + row } else { 0. };
        // The plate takes part of the least width.
        let least = total.max(84. - 2. * side);
        let x = if self.scene.lefty { x1 - least } else { x0 };
        if s.contrast {
            self.draw(Draw::Fill(Area::new(x, top, least, bottom - top).grow(side, lid), 10., PLATE));
        }
        let mut y = top;
        if shown {
            let line = height - 5.;
            let mut at = x;
            let ascent = target[0].0.ascent.max(target[1].0.ascent);
            let lift = (line - target[0].0.height.max(target[1].0.height)) / 2.;
            for (l, color) in target {
                let (w, up) = (l.width, ascent - l.ascent);
                self.text(l, at, y + lift + up, color, true);
                at += w;
            }
            let lift = (line - braking.height) / 2.;
            self.text(braking, x + target_width + 9., y + lift, tone, true);
            y += height + row;
        }
        let color = if r.overspeed { rgb(0xff8e78) } else { WHITE };
        let lift = (tall - speed.height) / 2.;
        self.text(speed, x, y + lift, color, true);

        let disc = Area::new(x + first + 7., y + (tall - sign) / 2., sign, sign);
        if r.overspeed {
            self.draw(Draw::Shadow(disc, sign / 2., [0., 14., 0.], rgba(0xff5239c4)));
        }
        let border = s.border(if tablet { 4. } else { 3.5 });
        self.draw(Draw::Fill(disc.grow(-border / 2., -border / 2.), sign / 2., rgb(0xf6f8fa)));
        self.draw(Draw::Ring(disc, sign / 2., border, rgb(0xe83d38)));
        let size = if tablet { 16. } else { 12. };
        self.centred(&r.limit, Type::new(size, 810.).spacing(-size * 0.045), disc, rgb(0x191c22));

        // The drawing starts on a whole pixel.
        let bar_top = ((bottom - 3.) * s.grid() + 0.5).floor() / s.grid();
        let bar = Area::new(x, bar_top, total, 3.);
        let fill = if r.overspeed { rgb(0xff6048) } else { WHITE };
        let quarter = s.scale * 4.;
        let part = Area { w: (total * r.gauge as f32 * quarter).round() / quarter, ..bar };
        self.draw(Draw::Bars(vec![(bar, rgba(0xffffff59)), (part, fill)], Edge::Bar));
        top - lid
    }

    fn flight(&mut self, x0: f32, x1: f32, bottom: f32, covered: bool) -> f32 {
        use Fly::*;
        let view = self.scene.view;
        let low = self.screen.height <= 380.;
        let (glide, riding) = (view == View::Glide, view.riding());
        let person = view.person() || riding;
        let move_ = |m: Fly| {
            let (icon, name) = match (m, person) {
                (Forward, false) => ("Plus", "가까이"),
                (Back, false) => ("Minus", "멀리"),
                (Left, false) => ("ChevronLeft", "좌회전"),
                (Right, false) => ("ChevronRight", "우회전"),
                (Forward, true) => ("ChevronUp", "앞으로"),
                (Back, true) => ("ChevronDown", "뒤로"),
                (Left, true) => ("ChevronLeft", "왼쪽"),
                (Right, true) => ("ChevronRight", "오른쪽"),
                (Up, _) => ("ChevronsUp", if view == View::Free { "점프" } else { "상승" }),
                (Down, _) => ("ChevronsDown", "하강"),
                (Crouch, _) => ("Croucher", "웅크리기"),
                (Run, _) => ("Runner", "뛰기"),
            };
            Some((Part::Fly(m), icon, name))
        };
        let reset = Some((Part::ResetCamera, "RotateCcw", "초기화"));
        let [slower, faster] = [(false, "Minus", "나는 속도 줄이기"), (true, "Plus", "나는 속도 높이기")].map(|(up, icon, name)| Some((Part::Pace(up), icon, name)));
        // Three rows, or two where the height is scarce or the buttons get
        // larger that way.
        // On foot the directions lie under the left thumb, and jumping beside
        // the controller.
        let cells = |low: bool| match (person, low) {
            // A passenger needs four buttons, which hide less in two rows.
            _ if riding => vec![None, move_(Forward), None, move_(Left), move_(Back), move_(Right)],
            (false, false) => vec![move_(Up), move_(Forward), move_(Down), move_(Left), reset, move_(Right), None, move_(Back)],
            (false, true) => vec![move_(Up), move_(Forward), move_(Down), reset, move_(Left), move_(Back), move_(Right)],
            // Another button goes down.
            (true, false) if glide => vec![move_(Run), move_(Forward), None, move_(Left), None, move_(Right), None, move_(Back), reset],
            (true, false) => vec![move_(Run), move_(Forward), None, move_(Left), move_(Crouch), move_(Right), None, move_(Back), reset],
            (true, true) if glide => vec![slower, move_(Forward), faster, move_(Run), move_(Left), move_(Back), move_(Right), reset],
            (true, true) => vec![move_(Run), move_(Forward), move_(Crouch), reset, move_(Left), move_(Back), move_(Right)],
        };
        let g = self.scene.glide;
        let t = Type::new(12., 400.).tabular();
        let whole = |v: f64| super::guide::round(v) as i64;
        let (now, chosen) = (whole(g.speed * 3.6), whole(self.scene.pace));
        let height = label(&format!("지상 {} m", whole(g.height)), t);
        let line = if glide { height.height + 4. } else { 0. };
        // The speed which was chosen has a row of its own, or its buttons
        // are beside forward.
        const ROW: f32 = 46.;
        // As wide as the longest ones, so that nothing moves with them.
        let words = |speed: &str| label(speed, t).width + 8. + label("지상 888 m", t).width;
        let tall = Form { columns: 3, rows: if riding { 2 } else { 3 }, head: if glide { line + ROW } else { 0. }, words: if glide { words("지금 888 km/h") } else { 0. } };
        let wide = Form { columns: 4, rows: 2, head: line, words: if glide { words("지금 888/888 km/h") } else { 0. } };
        let forms: &[Form] = if riding { &[tall] } else if low { &[wide] } else { &[tall, wide] };
        let jumps = match view {
            _ if riding => vec![],
            View::Drone => vec![],
            View::Glide => vec![move_(Down), move_(Up)],
            _ => vec![move_(Up)],
        };
        let taken: Vec<Area> = self.out.spots.iter().map(|s| s.area).chain(self.out.draws.iter().filter_map(Draw::line)).collect();
        let space = Space::new(self.screen, [x0, x1], bottom, self.free, self.scene.branches.len(), self.scene.lefty);
        let (form, place) = match self.grown.take() {
            Some(same) => same,
            None => space.fit(self.screen.pad, forms, jumps.len(), &taken),
        };
        self.out.pad = Some((form, place.clone()));
        self.climb = place.alone.last().map_or(f32::MAX, |a| a.y);
        let (Form { columns, head, .. }, cell) = (forms[form], place.cell);
        let (x, top, pad) = (place.area.x, place.area.y, place.area.y + head);
        (self.pad, self.jump) = (place.area.w, place.alone.first().map_or(0., |a| a.w));
        if covered {
            return top;
        }
        if glide {
            let own = head > line;
            let now = label(&if own { format!("지금 {now} km/h") } else { format!("지금 {now}/{chosen} km/h") }, t);
            let far = x + now.width + 8.;
            let both = Area::new(x, top, now.width + 8. + height.width, now.height);
            if !own && taken.iter().any(|a| a.meets(both)) {
                // The lowest screens have no room above the pad: one below the
                // other beside the speed of the train, away from subtitles.
                let at = |l: &Label| if self.scene.lefty { x1 - 100. - l.width } else { x0 + 100. };
                let y = bottom + 10.;
                let ((a, b), low) = ((at(&now), at(&height)), y + now.height);
                self.text(now, a, y, WHITE, true);
                self.text(height, b, low, WHITE, true);
            } else {
                self.text(now, x, top, WHITE, true);
                self.text(height, far, top, WHITE, true);
            }
            if own {
                let row = Area::new(x, top + line, place.area.w.min(200.), 44.);
                let chosen = label(&format!("{chosen} km/h"), Type::new(15., 700.).tabular());
                let (dx, dy) = ((row.w - chosen.width) / 2., (row.h - chosen.height) / 2.);
                self.text(chosen, row.x + dx, row.y + dy, WHITE, true);
                for ((part, icon, name), x) in [slower, faster].into_iter().flatten().zip([row.x, row.right() - 44.]) {
                    self.fly(part, icon, name, Area::new(x, row.y, 44., 44.), false);
                }
            }
        }
        for (i, button) in cells(columns == 4).into_iter().enumerate() {
            let Some((part, icon, name)) = button else { continue };
            let at = Area::new(x + (i % columns) as f32 * cell, pad + (i / columns) as f32 * cell, cell, cell);
            self.fly(part, icon, name, at, false);
        }
        for ((part, icon, name), at) in jumps.into_iter().flatten().zip(place.alone) {
            self.fly(part, icon, name, at, true);
        }
        top
    }

    /// One button of the camera pad. `round`: it stands alone over the scene.
    fn fly(&mut self, part: Part, icon: &'static str, name: &str, at: Area, round: bool) {
        let pressed = self.begin(part, at);
        if part == Part::ResetCamera {
            self.fade(0.8);
        }
        if round {
            let border = self.screen.border(1.5);
            self.draw(Draw::Fill(at, at.w / 2., rgba(0x0d141e52)));
            self.draw(Draw::Ring(at, at.w / 2., border, rgba(0xffffffa6)));
        }
        let on = (part == Part::Fly(Fly::Run)).then_some(self.pose.running);
        let lit = on == Some(true);
        if lit {
            self.draw(Draw::Fill(at.grow(-3., -3.), 12., AMBER));
        }
        let color = if lit { ON_AMBER } else if pressed { rgb(0xffce7a) } else { WHITE };
        let size = (at.w * if round { 0.48 } else { 0.57 }).round();
        self.icon(icon, at.middle(size, size), color, if lit { Edge::None } else { Edge::Icon });
        if part == Part::ResetCamera {
            self.draw(Draw::Pop);
        }
        self.end(pressed);
        self.spot(part, at, true, name).on = on;
    }

    /// Messages and the one action the train waits for, in a column which
    /// ends at `bottom`.
    fn cues(&mut self, x0: f32, x1: f32, bottom: f32) {
        let (s, r) = (self.screen, self.read);
        let room = x1 - x0;
        let middle = x0 + room / 2.;
        let hint = Type::new(if s.tablet() { 17. } else { 14. }, 680.);
        let hint = hint.line(hint.size * 1.35);
        let crowded = !s.landscape() && s.height <= 640. && self.scene.view.flying();
        let hint = if r.hint.is_empty() || r.timing && !self.pose.awake || crowded {
            Vec::new()
        } else {
            wrapped(&r.hint, hint, room, false)
        };
        let pill = self.pose.awake || r.alarm || r.notable || r.buzzing || r.risk > 0.;
        let seats = matches!(self.scene.view, View::Passenger | View::Window);
        let score = if self.scene.score { self.trip.results.last() } else { None };
        let mut keys = self.context();
        // In the air subtitles need the room of the note on the smallest
        // phones, where the button to close the doors tells the same.
        let told = crowded && self.scene.view == View::Glide && self.trip.phase == Phase::Open && !keys.is_empty() && !r.alarm && !r.buzzing && r.risk <= 0.;
        let pill = pill && !told;

        let pill_text = Type::new(12., if r.risk > 0. { 720. } else { 560. });
        let pill_text = label(&r.state, if r.buzzing { pill_text.tabular() } else { pill_text });
        let pill_low = if r.risk > 0. { 10. } else { 4. };
        let alert = r.alert.as_ref().map(|a| {
            let small = if self.compact() { 10. } else { 11. };
            let at = label(&a.location, Type::new(small, 400.).line(small * 1.45));
            let far = label(&a.distance, Type::new(small, 700.).line(small * 1.45));
            let lines = wrapped(&a.notice, Type::new(13., 700.).line(13. * 1.45), room - 20., false);
            let wide = lines.iter().map(|l| l.width).fold(at.width + 12. + far.width, f32::max);
            (a, at, far, lines, wide)
        });
        let short = s.height <= 345. || !s.landscape() && s.height <= 690.;
        let score_type = Type::new(13., 400.);
        let score_type = if short { score_type.line(13. * 1.1) } else { score_type };
        let score = score.map(|v| {
            let sign = if v.error >= 0. { "+" } else { "" };
            let mut row = Vec::new();
            if s.width > 670. {
                row.push(item(&format!("{}　정차", v.name), Type { weight: 700., ..score_type }, WHITE));
            }
            row.push(item(&format!("{sign}{} m", super::reading::fixed(v.error, 2)), score_type, WHITE));
            row.push(item(&format!("{} 점", v.score), Type { weight: 700., ..score_type }, AMBER));
            row
        });

        // Stacked upwards: measure first.
        let mut heights = Vec::new();
        if let Some(row) = &score {
            heights.push(row.iter().map(|r| r.label.height).fold(0., f32::max));
        }
        if pill {
            heights.push(pill_text.height + 4. + pill_low);
        }
        if let Some((_, at, _, lines, _)) = &alert {
            heights.push(10. + at.height + 2. + lines.iter().map(|l| l.height).sum::<f32>());
        }
        if !hint.is_empty() {
            heights.push(hint.iter().map(|l| l.height).sum());
        }
        if seats {
            heights.push(44.);
        }
        // The button of the automatic operation takes at least two fifths of
        // the row, which may send it to a row of its own.
        let all = keys.iter().map(|k| k.width() + 8.).sum::<f32>() - 8.;
        let room = room.min(all.max(0.));
        for b in keys.iter_mut().flat_map(|k| &mut k.buttons).filter(|b| b.part == Part::Ato) {
            b.least = b.least.max(room * 0.4);
            // Before departure its text may use up the padding.
            b.tight = b.on == Some(false);
        }
        let key_rows = self.rows(&keys, room);
        if !keys.is_empty() {
            heights.push(key_rows.iter().map(|r| r.1).sum::<f32>() + 8. * (key_rows.len() - 1) as f32);
        }
        let total = heights.iter().sum::<f32>() + 6. * heights.len().saturating_sub(1) as f32;
        let mut heights = heights.into_iter();
        let mut y = bottom - total;
        let mut advance = |y: &mut f32| *y += heights.next().unwrap_or(0.) + 6.;

        if let Some(row) = score {
            let wide = row.iter().map(|r| r.label.width).sum::<f32>() + 8. * (row.len() - 1) as f32;
            let tall = row.iter().map(|r| r.label.height).fold(0., f32::max);
            let mut x = middle - wide / 2.;
            for r in row {
                let (w, top) = (r.label.width, y + (tall - r.label.height) / 2.);
                self.text(r.label, x, top, r.color, true);
                x += w + 8.;
            }
            advance(&mut y);
        }
        if pill {
            let gap = if r.buzzing { 4. } else { 7. };
            let wide = 20. + 6. + gap + pill_text.width;
            let at = Area::new(middle - wide / 2., y, wide, pill_text.height + 4. + pill_low);
            let (back, text) = if r.risk > 0. {
                (rgba(0x51181af5), rgb(0xfff2db))
            } else if r.buzzing || r.slip {
                (PILL, rgb(0xffda8e))
            } else if r.alarm {
                (PILL, rgb(0xff976d))
            } else {
                (PILL, WHITE)
            };
            let (dot, blur, glow) = if r.buzzing || r.slip {
                (rgb(0xffbc44), 8., rgb(0xffbc44))
            } else if r.alarm {
                (rgb(0xff7749), 9., rgb(0xff825f))
            } else {
                (rgb(0x58e0a8), 8., rgba(0x58e0a88c))
            };
            self.draw(Draw::Fill(at, if r.risk > 0. { 10. } else { 20. }, back));
            let lamp = Area::new(at.x + 10., y + 4. + (pill_text.height - 6.) / 2., 6., 6.);
            self.draw(Draw::Shadow(lamp, 3., [0., blur, 0.], glow));
            self.draw(Draw::Fill(lamp, 3., dot));
            self.text(pill_text, at.x + 16. + gap, y + 4., text, false);
            if r.risk > 0. {
                let bar = Area::new(at.x + 9., at.bottom() - 8., wide - 18., 4.);
                let part = (r.risk as f32 * 100.).ceil() / 100.;
                self.draw(Draw::Clip(bar, 2.));
                self.draw(Draw::Fill(Area { w: bar.w * part, ..bar }, 0., rgb(0xff9971)));
                let rest = Area::new(bar.x + bar.w * part, bar.y, bar.w * (1. - part), 4.);
                self.draw(Draw::Fill(rest, 0., rgba(0xffffff38)));
                self.draw(Draw::Pop);
            }
            advance(&mut y);
        }
        if let Some((a, place, far, lines, wide)) = alert {
            let (tall, rows) = (place.height, lines.iter().map(|l| l.height).sum::<f32>());
            let at = Area::new(middle - wide / 2. - 10., y, wide + 20., 12. + tall + rows);
            self.draw(Draw::Fill(at, 12., PILL));
            let tone = rgb(0xc5d5e7);
            self.text(place, at.x + 10., y + 5., tone, false);
            let x = at.right() - 10. - far.width;
            self.text(far, x, y + 5., tone, false);
            let mut top = y + 7. + tall;
            for l in lines {
                let (x, h) = (middle - l.width / 2., l.height);
                self.text(l, x, top, if a.blocked { rgb(0xff967f) } else { rgb(0xffcc71) }, false);
                top += h;
            }
            advance(&mut y);
        }
        if !hint.is_empty() {
            let mut top = y;
            for l in hint {
                let (x, h) = (middle - l.width / 2., l.height);
                self.text(l, x, top, rgb(0xffe1a7), true);
                top += h;
            }
            advance(&mut y);
        }
        if seats {
            self.seats(middle, y);
            advance(&mut y);
        }
        for (range, tall, wide) in key_rows {
            let mut x = middle - wide / 2.;
            for key in &keys[range] {
                let top = y + (tall - key.height()) / 2.;
                x += self.key(key, x, top) + 8.;
            }
            y += tall + 8.;
        }
    }

    fn seats(&mut self, middle: f32, y: f32) {
        let narrow = self.screen.width <= 665.;
        let number = label(&format!("{}호차", self.scene.car + 1), Type::new(13., 580.).tabular());
        let seat = if self.scene.seated { "일어서기" } else { "앉기" };
        let sit = label(seat, Type::new(13., 680.));
        let car = number.width.max(if narrow { 33. } else { 40. });
        let last = (sit.width + 12.).max(44.);
        let mut x = middle - (88. + car + last) / 2.;
        self.spot(Part::Panel, Area::new(x, y, 88. + car + last, 44.), false, "");
        // The drawing keeps its height when its width is cut.
        let size = if narrow { 14. } else { 20. };
        let count = self.journey.line.cars;
        for (part, icon, name, enabled, before) in [
            (Part::PreviousCar, "ChevronLeft", "앞 차량", self.scene.car > 0, true),
            (Part::NextCar, "ChevronRight", "뒤 차량", self.scene.car + 1 < count, false),
        ] {
            if !before {
                let at = Area::new(x, y, car, 44.).middle(number.width, number.height);
                self.text(number.clone(), at.x, at.y, WHITE, true);
                x += car;
            }
            let at = Area::new(x, y, 44., 44.);
            let pressed = self.begin(part, at);
            if !enabled {
                self.fade(0.44);
            }
            self.icon(icon, at.middle(size, 20.), WHITE, Edge::Icon);
            if !enabled {
                self.draw(Draw::Pop);
            }
            self.end(pressed);
            self.spot(part, at, enabled, name);
            x += 44.;
        }
        let at = Area::new(x, y, last, 44.);
        let pressed = self.begin(Part::Seat, at);
        let inner = at.middle(sit.width, sit.height);
        self.text(sit, inner.x, inner.y, rgb(0xffd08a), true);
        self.end(pressed);
        self.spot(Part::Seat, at, true, seat);
    }

    /// Buttons by the thumb, without their positions.
    fn context(&self) -> Vec<Key> {
        let (r, t) = (self.read, self.trip);
        let tablet = self.screen.tablet();
        let (tall, size) = if tablet { (42., 15.) } else { (36., 13.) };
        let text = Type::new(size, 720.);
        let button = |part, words: Vec<(Label, Color)>, name: &str| Button {
            part,
            words,
            name: name.to_owned(),
            icon: None,
            gap: 5.,
            side: 14.,
            least: if tablet { 104. } else { 72. },
            tight: false,
            tall,
            margin: 4.,
            back: AMBER,
            enabled: true,
            on: None,
            alpha: 1.,
        };
        let mut out = Vec::new();
        for cue in &self.pose.cues {
            let mut list = Vec::new();
            match cue {
                Cue::Reverser => {
                    for (way, name) in [(1, "전진"), (0, "중립"), (-1, "후진")] {
                        let on = t.reverser == way;
                        let color = if on {
                            ON_TEXT
                        } else {
                            KEY_TEXT
                        };
                        list.push(Button {
                            side: 10.,
                            least: 52.,
                            back: if on { ON } else { rgba(0x263241e6) },
                            enabled: !r.direction_locked,
                            on: Some(on),
                            alpha: if r.direction_locked && !on { 0.44 } else { 1. },
                            ..button(Part::Reverser(way), vec![(label(name, text), color)], name)
                        });
                    }
                }
                Cue::Changeover => {
                    let c = t.changeover.as_ref().unwrap();
                    for (part, word, value, enabled) in [
                        (Part::SwitchPower, "전원", &c.power, c.can_switch_power),
                        (Part::SwitchSignal, "신호", &c.signal, c.can_switch_signal),
                    ] {
                        if enabled {
                            let t = Type::new(14., 720.);
                            let color = rgb(0x201807);
                            let words = vec![
                                (label(word, t), color),
                                (label(value, Type { weight: 900., ..t }.tabular()), color),
                                (label("전환", t), color),
                            ];
                            let name = format!("{word} {value} 전환");
                            list.push(Button { side: 10., least: 52., gap: self.tight(), ..button(part, words, &name) });
                        }
                    }
                }
                Cue::Door => list.push(Button {
                    icon: Some(r.door_icon),
                    back: if r.door_enabled { AMBER } else { rgb(0x434f5d) },
                    enabled: r.door_enabled,
                    alpha: if r.door_enabled { 1. } else { 0.78 },
                    ..button(Part::Door, vec![(label(r.door, text), ON_AMBER)], r.door)
                }),
                Cue::Ato if t.ato => list.push(Button {
                    side: 11.,
                    least: 0.,
                    tall: 30.,
                    margin: 7.,
                    back: rgba(0x0f2d26bf),
                    on: Some(true),
                    ..button(Part::Ato, vec![(label("ATO 해제", Type::new(12., 720.)), rgb(0x8ff3d5))], "ATO 해제")
                }),
                Cue::Wiper => {
                    let w = self.scene.wiper;
                    let (back, color) = if w.on() { (rgba(0x16344fcc), rgb(0x9fd6ff)) } else { (rgba(0x263241cc), KEY_TEXT) };
                    list.push(Button {
                        icon: Some("Wiper"),
                        side: 11.,
                        least: 0.,
                        tall: 30.,
                        margin: 7.,
                        back,
                        on: Some(w.on()),
                        ..button(Part::Wiper, vec![(label(w.name(), Type::new(12., 720.)), color)], w.name())
                    });
                }
                Cue::Answer => list.push(Button {
                    back: rgb(0x8fd0ff),
                    ..button(Part::Answer, vec![(label("복창", text), rgb(0x0b1f30))], "무전 복창")
                }),
                Cue::Ato => {
                    let (back, color) = if r.ato_enabled {
                        (rgb(0x15362e), rgb(0x7be9c9))
                    } else {
                        (rgb(0x26333e), rgb(0xaebcbf))
                    };
                    list.push(Button {
                        back,
                        enabled: r.ato_enabled,
                        on: Some(false),
                        alpha: if r.ato_enabled { 1. } else { 0.78 },
                        ..button(Part::Ato, vec![(label("ATO 출발", text), color)], "ATO 출발")
                    });
                }
            }
            // The rule for the dial of a large window applies here as well: a
            // grid of two columns, whether both buttons are shown or not.
            let pair = matches!(cue, Cue::Changeover).then(|| self.tight());
            out.push(Key { buttons: list, pair });
        }
        out
    }
    /// Space inside the changeover buttons.
    fn tight(&self) -> f32 {
        if self.screen.width <= 1080. || self.screen.height <= 570. { 3. } else { 5. }
    }
    /// Break the buttons into rows: their range, height and width.
    fn rows(&self, keys: &[Key], room: f32) -> Vec<(std::ops::Range<usize>, f32, f32)> {
        let mut rows: Vec<(std::ops::Range<usize>, f32, f32)> = Vec::new();
        for (i, k) in keys.iter().enumerate() {
            match rows.last_mut() {
                Some(r) if r.2 + 8. + k.width() <= room => {
                    *r = (r.0.start..i + 1, r.1.max(k.height()), r.2 + 8. + k.width());
                }
                _ => rows.push((i..i + 1, k.height(), k.width())),
            }
        }
        rows
    }
    fn key(&mut self, key: &Key, x: f32, y: f32) -> f32 {
        let mut at = x;
        for b in &key.buttons {
            let wide = if key.pair.is_some() { key.column() } else { b.width() };
            let area = Area::new(at, y + b.margin, wide, b.tall);
            let pressed = self.begin(b.part, area);
            self.face(b, area, 18.);
            self.end(pressed);
            let spot = self.spot(b.part, area.grow(0., b.margin), b.enabled, &b.name);
            spot.on = b.on;
            at += wide + key.pair.unwrap_or(6.);
        }
        key.width()
    }
    /// Background and centred content of a button.
    fn face(&mut self, b: &Button, area: Area, radius: f32) {
        if b.alpha < 1. {
            self.fade(b.alpha);
        }
        self.draw(Draw::Fill(area, radius, b.back));
        if matches!(b.part, Part::Reverser(_)) && b.on == Some(true) {
            self.draw(Draw::Ring(area, radius, 1., rgba(0x7aefc844)));
        }
        let mut x = area.x + (area.w - b.content()) / 2.;
        if let Some(icon) = b.icon {
            self.icon(icon, Area::new(x, area.y + (area.h - 16.) / 2., 16., 16.), b.words[0].1, Edge::None);
            x += 16. + b.gap;
        }
        for (l, color) in &b.words {
            self.text(l.clone(), x, area.y + (area.h - l.height) / 2., *color, false);
            x += l.width + b.gap;
        }
        if b.alpha < 1. {
            self.draw(Draw::Pop);
        }
    }

    fn lever(&mut self) {
        let (s, r, l) = (self.screen, self.read, self.lever);
        let (all, step, wide) = (l.area, l.step, l.wide);
        let Area { x, y, w, .. } = all;
        let [power, neutral, brake, last] = l.parts();
        self.spot(Part::Lever, all, true, "주간제어기");

        // Lines of the notches, from a whole pixel.
        let first = (l.at(5.).min(l.at(-8.)) * s.grid() + 0.5).floor() / s.grid();
        let ticks = (0..14)
            .map(|i| (Area::new(x + 25. * wide, first + step * i as f32, 16. * wide, 1.5), rgba(0xffffffd9)))
            .collect();
        self.draw(Draw::Bars(ticks, Edge::Ticks));

        let arrows = !(s.landscape() && s.height <= 480.);
        let off = |b: &mut Self, enabled: bool| {
            if !enabled {
                b.fade(0.4);
            }
        };
        let done = |b: &mut Self, enabled: bool| {
            if !enabled {
                b.draw(Draw::Pop);
            }
        };
        let arrow = 20. * l.knob;
        let [up, down] = if l.pull_power { ["ChevronDown", "ChevronUp"] } else { ["ChevronUp", "ChevronDown"] };
        if arrows {
            off(self, r.power_enabled);
            self.icon(up, Area::new(x + 5. * wide, l.turned(y + 6., arrow), arrow, arrow), rgb(0x7dffd9), Edge::Icon);
            done(self, r.power_enabled);
            off(self, r.lever_enabled);
            let at = Area::new(x + 5. * wide, l.turned(y + power + neutral + brake - 6. - arrow, arrow), arrow, arrow);
            self.icon(down, at, rgb(0xffb98f), Edge::Icon);
            done(self, r.lever_enabled);
        }
        off(self, r.lever_enabled);
        if r.control != Control::Coast {
            let n = label("N", Type::new(12. * l.knob, 750.));
            let top = l.turned(y + power, neutral) + (neutral - n.height) / 2.;
            self.text(n, x + 11. * wide, top, WHITE, true);
        }
        let tall = 26. * last / 44.;
        let key = Area::new(x + 13. * wide, l.turned(all.bottom() - last, last) + (last - tall) / 2., 40. * wide, tall);
        let dark = rgba(0x3a0e11c4);
        match self.pose.arming {
            Some(p) => {
                self.draw(Draw::Clip(key, tall / 2.));
                self.draw(Draw::Fill(Area { w: key.w * p, ..key }, 0., rgb(0xe1352f)));
                self.draw(Draw::Fill(Area::new(key.x + key.w * p, key.y, key.w * (1. - p), tall), 0., dark));
                self.draw(Draw::Pop);
            }
            None => self.draw(Draw::Fill(key, tall / 2., dark)),
        }
        self.draw(Draw::Ring(key, tall / 2., s.border(1.5), rgb(0xff8f85)));
        let color = if self.pose.arming.is_some() { WHITE } else { rgb(0xffd0cb) };
        self.centred("비상", Type::new(12. * wide.min(tall / 26.), 760.), key, color);
        done(self, r.lever_enabled);

        let size = if s.tablet() { 34. } else { 30. } * l.knob;
        let knob = Area::new(x + 13. * wide, l.at(self.pose.knob) - size / 2., 40. * wide, size);
        if self.pose.gripped {
            self.draw(Draw::Shadow(knob, 9., [0., 0., 3.], rgba(0xffffff55)));
        } else {
            self.draw(Draw::Shadow(knob, 9., [1., 5., 0.], rgba(0x050a1180)));
        }
        self.out.knob = Some(self.out.draws.len());
        self.draw(Draw::Fill(knob, 9., handle(r.control)));
        let border = if self.pose.gripped { WHITE } else { rgba(0xffffffd0) };
        self.draw(Draw::Ring(knob, 9., s.border(1.5), border));
        let letters = 14. * l.knob;
        self.centred(&r.notch, Type::new(letters, 780.).line(letters), knob, WHITE);

        let mut top = y;
        for (press, h, enabled, name) in [
            (Press::Power, power, r.power_enabled, "역행 쪽으로 한 단계"),
            (Press::Neutral, neutral, r.lever_enabled, "노치 N 타행"),
            (Press::Brake, brake, r.lever_enabled, "제동 쪽으로 한 단계"),
            (Press::Emergency, last, r.lever_enabled, "비상제동 · 길게 누르기"),
        ] {
            if press == Press::Emergency {
                top = all.bottom() - last;
            }
            let part = if enabled { Part::Handle(press) } else { Part::Lever };
            self.spot(part, Area::new(x, l.turned(top, h), w, h), enabled, name);
            top += h;
        }
    }
    /// The notch in large letters beside the hand which has the lever, on the
    /// side of the scene.
    fn grasp(&mut self) {
        let (l, r) = (self.lever, self.read);
        let size = [76., 48.];
        let x = if self.scene.lefty { l.area.right() + 8. } else { l.area.x - 8. - size[0] };
        let y = l.at(self.pose.knob) - size[1] / 2.;
        let at = Area::new(x, y.clamp(self.top, self.screen.height - self.low - size[1]), size[0], size[1]);
        self.draw(Draw::Shadow(at, 14., [1., 6., 0.], rgba(0x050a1180)));
        self.draw(Draw::Fill(at, 14., handle(r.control)));
        self.draw(Draw::Ring(at, 14., self.screen.border(1.5), rgba(0xffffffd0)));
        self.centred(&r.notch, Type::new(30., 800.).line(30.).tabular(), at, WHITE);
    }

    fn branches(&mut self) {
        let s = self.screen;
        let names = &self.scene.branches;
        if names.is_empty() {
            return;
        }
        let mut y0 = self.top + if s.tablet() { 128. } else { 112. };
        if self.read.times.is_some() {
            y0 = y0.max(self.free);
        }
        let (left, most) = self.upper();
        let text = Type::new(13., 600.).line(16.9);
        let (mut x, mut y, mut line) = (left, y0, 0f32);
        for (i, name) in names.iter().enumerate() {
            let lines = wrapped(name, text, most - 26., false);
            let wide = lines.iter().map(|l| l.width).fold(0., f32::max) + 26.;
            let tall = (lines.iter().map(|l| l.height).sum::<f32>() + 2.).max(36.);
            if i > 0 && (!s.landscape() || x + wide > left + most) {
                (x, y) = (left, y + line + 14.);
                line = 0.;
            }
            line = line.max(tall);
            let at = Area::new(x, y + 4., wide, tall);
            let pressed = self.begin(Part::Branch(i), at);
            self.draw(Draw::Fill(at, 10., rgba(0x131f30c9)));
            self.draw(Draw::Ring(at, 10., 1., rgba(0xb6d6ff55)));
            let mut top = at.y + (tall - lines.iter().map(|l| l.height).sum::<f32>()) / 2.;
            for l in lines {
                let (h, dx) = (l.height, (wide - l.width) / 2.);
                self.text(l, x + dx, top, rgb(0xe2f4ff), false);
                top += h;
            }
            self.end(pressed);
            self.spot(Part::Branch(i), at.grow(0., 4.), true, name);
            x += wide + 6.;
        }
        self.free = self.free.max(y + line + 14.);
    }
    /// Width of the lever.
    fn beam(&self) -> f32 {
        self.lever.area.w
    }
    /// Left edge of the next stop, which makes room for a left hand on a
    /// short screen.
    fn head(&self) -> f32 {
        let beside = self.scene.lefty && self.screen.landscape() && self.lever.area.y < self.top + 112.;
        if beside { self.left + self.beam() + 8. } else { self.left }
    }
    /// Left edge and width of what lies below the next stop. The pad for
    /// flying reaches up beside it on a short screen, and a large lever on
    /// others, too.
    fn upper(&self) -> (f32, f32) {
        let s = self.screen;
        let short = s.landscape() && s.height <= 500.;
        self.beside(short && (self.scene.view.flying() || self.scene.view.riding()))
    }
    /// The same beside the lever, and beside the pad if it is there.
    fn beside(&self, pad: bool) -> (f32, f32) {
        let s = self.screen;
        let rows = if s.landscape() { 1. } else { self.scene.branches.len() as f32 };
        let high = self.lever.area.y < self.top + 150. + 50. * rows;
        let lead = match (high && self.scene.lefty, pad) {
            (true, _) => self.beam() + 12.,
            (_, true) => 184_f32.max(self.pad + 12.),
            _ => 0.,
        };
        // The buttons to climb reach up to there as well.
        let side = if pad && self.climb < self.top + 162. + 50. * self.scene.branches.len().saturating_sub(1) as f32 { self.jump + 8. } else { 0. };
        let lead = lead + if self.scene.lefty { side } else { 0. };
        let mut most = s.width - 90. - if high && self.scene.lefty { lead } else { 0. };
        if pad {
            most = s.width - self.left - self.right - 196_f32.max(self.pad + 24.) - self.beam() - side;
        } else if high && !self.scene.lefty {
            most = most.min(s.width - self.left - self.right - self.beam() - 4.);
        }
        (self.left + lead, most)
    }

    /// Readings for developers, below the frame counter and the branches.
    /// They take no touch. The last ones go where something else begins, as
    /// an open sheet.
    fn debug(&mut self) {
        let s = self.screen;
        let size = if s.tablet() { 11. } else { 9. };
        let t = Type::new(size, 600.).line(size * 1.4).tabular();
        let (left, most) = self.upper();
        let most = most.min(s.width - self.right - 72. - left) - 12.;
        let mut lines: Vec<Label> = Vec::new();
        for text in &self.scene.debug {
            // A low screen has room beside a line, not below it.
            if let Some(last) = lines.last_mut().filter(|_| s.landscape() && s.height <= 500.) {
                let both = label(&format!("{} · {text}", last.text), t);
                if both.width <= most {
                    *last = both;
                    continue;
                }
            }
            lines.extend(wrapped(text, t, most, false));
        }
        let taken: Vec<Area> = self.out.spots.iter().map(|p| p.area).chain(self.out.draws.iter().filter_map(Draw::line)).collect();
        let plate = |lines: &[Label]| {
            let wide = lines.iter().map(|l| l.width).fold(0., f32::max) + 12.;
            Area::new(left, self.free, wide, lines.iter().map(|l| l.height).sum::<f32>() + 8.)
        };
        while !lines.is_empty() && taken.iter().any(|a| a.meets(plate(&lines))) {
            lines.pop();
        }
        if lines.is_empty() {
            return;
        }
        let plate = plate(&lines);
        self.draw(Draw::Fill(plate, 6., rgba(0x08111cb8)));
        let mut y = plate.y + 4.;
        for l in lines {
            let h = l.height;
            self.text(l, left + 6., y, rgb(0x86ebc7), false);
            y += h;
        }
    }

    /// Columns and extra height of the six cab switches. Measure the same
    /// room on either side of the lever, inside the sheet's two 9 pt margins.
    fn cab_switches(&self) -> (usize, f32) {
        let s = self.screen;
        let buttons = if s.short() { 96. + self.third() } else { 0. };
        let room = s.width - self.left - self.right - self.beam() - 4. - buttons - 18.;
        if room >= 6. * 44. + 5. * 4. { (6, 0.) } else { (3, 54. + 4.) }
    }

    /// Frame of a sheet beside the lever. `content` is its height without
    /// padding and border. Returns the area inside.
    fn sheet(&mut self, kind: Sheet, content: f32) -> Area {
        let s = self.screen;
        let (beside, tall) = (self.right + self.beam() + 4., content + 18.);
        let lefty = self.scene.lefty;
        let area = if kind == Sheet::Menu {
            let room = s.width - self.left - beside;
            let w = if s.short() { 330f32.min(s.width - 190.) } else { 226f32.min(room) };
            let y = self.top + if s.short() { 0. } else { 48. };
            // A left hand has its lever on the other side.
            let beside = if !lefty { beside } else { self.right + if s.short() { 52. } else { 0. } };
            Area::new(s.width - beside - w, y, w, tall)
        } else if s.short() {
            let (x0, x1) = if lefty {
                (self.left + self.beam() + 4., s.width - self.right - 96. - self.third())
            } else {
                (self.left + 96. + self.third(), s.width - beside)
            };
            let w = (x1 - x0).min(if kind == Sheet::Radio { 340. } else { 420. });
            let tall = tall.min(s.height - self.top - self.low);
            // The radio opens beside its button.
            let left = lefty != (kind == Sheet::Radio);
            Area::new(if left { x0 } else { x1 - w }, s.height - self.low - tall, w, tall)
        } else {
            let (x0, x1) = if lefty {
                (self.left + self.beam() + 4., s.width - self.right)
            } else {
                (self.left, s.width - beside)
            };
            let w = (x1 - x0).min(if kind == Sheet::Radio { 256. } else if s.tablet() { 400. } else { 340. });
            let tall = tall.min(s.height - self.top - self.low - 180.);
            // The web keeps the room of its old button row below this one.
            let under = match (kind, self.trip.mode) {
                // Let a second switch row grow down into that space.
                (Sheet::Cab, Mode::Drive) if !s.landscape() && s.width <= 665. => 102. - self.cab_switches().1,
                (Sheet::Cab, Mode::Ride) if !s.landscape() && s.width <= 665. => 60.,
                _ => 0.,
            };
            let low = self.low + under + if s.tablet() { 150. } else { 122. };
            Area::new(if lefty { x1 - w } else { x0 }, s.height - low - tall, w, tall)
        };
        let most = if s.short() { self.top + self.low } else { self.top + self.low + 180. };
        let area = Area { h: area.h.min(s.height - most), ..area };
        self.draw(Draw::Shadow(area, 18., [6., 26., 0.], rgba(0x00000077)));
        self.draw(Draw::Fill(area, 18., rgba(0x0d141ef2)));
        self.draw(Draw::Ring(area, 18., 1., rgba(0xcddff02b)));
        self.spot(Part::Panel, area, false, "");
        self.draw(Draw::Clip(area.grow(-1., -1.), 17.));
        self.within = Some(area);
        self.out.overflow = (content + 18. - area.h).max(0.);
        self.out.tall = area.h - 2.;
        // Lists stop at pixels.
        let scroll = (self.pose.scroll * s.scale).round() / s.scale;
        Area::new(area.x + 9., area.y + 9. - scroll, area.w - 18., content)
    }
    fn close(&mut self) {
        if let Some(area) = self.within.filter(|_| self.pose.bar > 0. && self.out.overflow > 0.) {
            let [top, long] = pan::bar(self.pose.scroll, self.out.room());
            let Color([r, g, b, a]) = pan::BAR_SHADE;
            let at = Area::new(area.x + area.w - 1. - 2. * pan::BAR, area.y + 1. + top, pan::BAR, long);
            self.draw(Draw::Fill(at, pan::BAR / 2., Color([r, g, b, a * self.pose.bar])));
        }
        self.draw(Draw::Pop);
        self.within = None;
    }
    fn tile(&mut self, t: Tile, at: Area) {
        let on = t.on == Some(true);
        let (back, color) = if on { (rgb(0x544321), rgb(0xffe29d)) } else { (FAINT, rgb(0xe6eef7)) };
        let pressed = self.begin(t.part, at);
        self.draw(Draw::Fill(at, 12., back));
        if on && t.part == Part::AutoDoors {
            self.draw(Draw::Ring(at, 12., 1., rgba(0x7aefc844)));
        }
        let name = label(t.name, Type::new(11., 620.));
        let word = (t.icon.is_empty()).then(|| label(&format!("{}×", self.scene.rate), Type::new(14., 700.)));
        let tall = word.as_ref().map_or(t.size.1, |w| w.height);
        let mut y = at.y + (at.h - tall - 4. - name.height) / 2.;
        match word {
            Some(w) => {
                let x = at.x + (at.w - w.width) / 2.;
                self.text(w, x, y, color, false);
            }
            None => {
                let area = Area::new(at.x + (at.w - t.size.0) / 2., y, t.size.0, t.size.1);
                let tint = if on && matches!(t.part, Part::View(_)) { rgb(0xffbd59) } else { color };
                self.icon(t.icon, area, tint, Edge::None);
            }
        }
        y += tall + 4.;
        let x = at.x + (at.w - name.width) / 2.;
        self.text(name, x, y, color, false);
        self.end(pressed);
        self.spot(t.part, at, true, t.name).on = t.on;
    }
    /// Tiles of one width in rows.
    fn tiles(&mut self, list: Vec<Tile>, columns: usize, gap: f32, area: Area) {
        let w = (area.w - gap * (columns - 1) as f32) / columns as f32;
        for (i, t) in list.into_iter().enumerate() {
            let (c, r) = ((i % columns) as f32, (i / columns) as f32);
            self.tile(t, Area::new(area.x + c * (w + gap), area.y + r * (54. + gap), w, 54.));
        }
    }
    fn views(&mut self) {
        let s = self.screen;
        let size = if !s.landscape() && s.width <= 665. {
            (14., 18.)
        } else if self.compact() {
            (18., 18.)
        } else {
            (20., 20.)
        };
        let tile = |part, icon, name, on| Tile { part, icon, name, on, size };
        let view = |v, icon, name| tile(Part::View(v), icon, name, Some(v == self.scene.view && !(v == View::Cab && self.scene.dispatch)));
        let mut list = vec![
            view(View::Cab, "Gauge", "운전실"),
            view(View::Passenger, "Armchair", "객실"),
            view(View::Window, "Eye", "창가"),
            view(View::Exterior, "TrainFront", "외부"),
            view(View::Front, "Route", "전방"),
        ];
        if self.journey.board() {
            list.push(tile(Part::Dispatch, "LocateFixed", "관제 시점", Some(self.scene.dispatch)));
        }
        list.extend([
            view(View::Drone, "Drone", "드론"),
            view(View::Free, "Move", "걷기"),
            view(View::Glide, "Navigation", "날기"),
        ]);
        let area = self.sheet(Sheet::Views, 112.);
        self.tiles(list, 5, 4., area);
        self.close();
    }
    fn menu(&mut self) {
        let tile = |part, icon, name| Tile { part, icon, name, on: None, size: (20., 20.) };
        let sound = if self.scene.muted { "VolumeOff" } else { "Volume2" };
        let mut list = vec![
            tile(Part::Pause, "Pause", "일시 정지"),
            tile(Part::Rate, "", "배속"),
            Tile { size: (19., 19.), ..tile(Part::Sound, sound, "소리") },
            tile(Part::Map, "Map", "지도"),
            tile(Part::Stops, "Route", "정차역"),
            tile(Part::Settings, "Settings", "설정"),
            tile(Part::Help, "CircleHelp", "도움말"),
        ];
        if self.scene.fullscreen {
            list.push(tile(Part::Fullscreen, "Fullscreen", "전체 화면"));
        }
        if self.scene.turns {
            let lying = self.screen.width > self.screen.height;
            list.push(if lying { tile(Part::Hold(true), "Upright", "세로 고정") } else { tile(Part::Hold(false), "Lying", "가로 고정") });
        }
        list.push(tile(Part::HideInstruments, "EyeOff", "계기 숨김"));
        let columns = if self.screen.short() { 5 } else { 3 };
        let rows = list.len().div_ceil(columns) as f32;
        let area = self.sheet(Sheet::Menu, rows * 58. - 4.);
        self.tiles(list, columns, 4., area);
        self.close();
    }

    fn cab(&mut self) {
        let (s, r, t) = (self.screen, self.read, self.trip);
        let ride = t.mode == Mode::Ride;
        let lift = if self.compact() { 6. } else { 10. };
        let (switches, extra) = self.cab_switches();
        // Blocks with their heights. Wide ones span both columns.
        let mut blocks = vec![(Block::Swap, 44., true)];
        if !ride {
            blocks.push((Block::Reverser, 44., false));
            blocks.push((Block::Departure, 44., false));
            blocks.push((Block::Switches, 54. + extra, true));
        }
        blocks.push((Block::Brakes, lift + if ride { 34.8 } else { 44. }, false));
        if t.changeover.is_some() {
            blocks.push((Block::Changeover, 44., false));
        }
        if ride {
            blocks.push((Block::Info, 44., false));
        }
        let columns = if s.short() { 2 } else { 1 };
        let mut placed = Vec::new();
        let (mut y, mut column, mut row) = (0f32, 0, 0f32);
        for (block, tall, wide) in blocks {
            let wide = wide || columns == 1;
            if column == 1 && wide {
                (column, y, row) = (0, y + row + 7., 0.);
            }
            placed.push((block, y, column, wide));
            row = row.max(tall);
            let end = placed.len();
            if wide || column == 1 {
                (column, y, row) = (0, y + row + 7., 0.);
            } else {
                column = 1;
            }
            debug_assert!(end > 0);
        }
        let content = if column == 1 { y + row } else { y - 7. };
        let area = self.sheet(Sheet::Cab, content);
        let half = (area.w - 7.) / 2.;
        // Cells of one row share its height.
        let height = |at: f32| {
            let below = placed.iter().map(|p| p.1).find(|&y| y > at);
            below.map_or(content, |y| y - 7.) - at
        };
        for &(block, y, column, wide) in &placed {
            let at = Area::new(
                area.x + if column == 1 { half + 7. } else { 0. },
                area.y + y,
                if wide { area.w } else { half },
                height(y),
            );
            match block {
                Block::Swap => self.swap(at),
                Block::Reverser => {
                    let w = (at.w - 10.) / 3.;
                    for (i, (way, name)) in [(1, "전진"), (0, "중립"), (-1, "후진")].into_iter().enumerate() {
                        let on = t.reverser == way;
                        let (back, color) = match (on, r.direction_locked) {
                            (true, _) => (ON, ON_TEXT),
                            (_, true) => (FAINT, rgb(0xa9b8c9)),
                            _ => (KEY, KEY_TEXT),
                        };
                        let cell = Area { x: at.x + i as f32 * (w + 5.), w, ..at };
                        let b = Button { on: Some(on), ..self.slab(Part::Reverser(way), name, back, color) };
                        self.plate(&Button { enabled: !r.direction_locked, ..b }, cell, None);
                    }
                }
                Block::Departure => {
                    let n = if t.ato_available { 2. } else { 1. };
                    let w = (at.w - 5. * (n - 1.)) / n;
                    let bare = t.ato_available && (s.width <= 690. || s.height <= 600.);
                    let (back, color) = if r.door_enabled { (AMBER, ON_AMBER) } else { (KEY, KEY_TEXT) };
                    let door = Button {
                        icon: (!bare).then_some(r.door_icon),
                        gap: 6.,
                        enabled: r.door_enabled,
                        alpha: if r.door_enabled { 1. } else { 0.78 },
                        ..self.slab(Part::Door, r.door, back, color)
                    };
                    self.plate(&door, Area { w, ..at }, Some(rgba(0xffffff1b)));
                    if t.ato_available {
                        let name = if t.ato { "ATO 해제" } else { "ATO 출발" };
                        let edge = if r.ato_enabled { rgb(0x388675) } else { rgb(0x425060) };
                        let ato = Button {
                            enabled: r.ato_enabled,
                            on: Some(t.ato),
                            alpha: if r.ato_enabled { 1. } else { 0.78 },
                            ..self.slab(Part::Ato, name, KEY, KEY_TEXT)
                        };
                        self.plate(&ato, Area { x: at.x + w + 5., w, ..at }, Some(edge));
                    }
                }
                Block::Switches => {
                    let wiper = self.scene.wiper;
                    let tile = |part, icon, name, on| Tile { part, icon, name, on: Some(on), size: (20., 20.) };
                    let list = vec![
                        tile(Part::AutoDoors, "DoorOpen", "자동문", t.auto_doors),
                        tile(Part::Headlight, "Sun", "전조등", t.headlight),
                        tile(Part::Foglight, "CloudFog", "안개등", t.foglight),
                        tile(Part::CabLamp, "Lamp", "실내등", t.cab_lamp),
                        tile(Part::Wiper, "Wiper", if at.w < 290. { wiper.short() } else { wiper.name() }, wiper.on()),
                        tile(Part::Assist, "CircleCheck", "제동 보조", t.driver_assist),
                    ];
                    self.tiles(list, switches, 4., at);
                }
                Block::Brakes => self.brakes(Area { y: at.y + lift, h: at.h - lift, ..at }, ride),
                Block::Changeover => {
                    let c = t.changeover.as_ref().unwrap();
                    let gap = self.tight();
                    let w = (at.w - gap) / 2.;
                    for (i, (part, word, value, enabled)) in [
                        (Part::SwitchPower, "전원", &c.power, c.can_switch_power),
                        (Part::SwitchSignal, "신호", &c.signal, c.can_switch_signal),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let (back, color, bold) = if enabled {
                            (KEY, KEY_TEXT, KEY_TEXT)
                        } else {
                            (FAINT, rgb(0xa9b8c9), rgb(0xeff6ff))
                        };
                        let mut b = Button { gap, enabled, ..self.slab(part, word, back, color) };
                        b.name = format!("{word} {value}");
                        b.words.push((label(value, Type::new(13., 900.).tabular()), bold));
                        self.plate(&b, Area { x: at.x + i as f32 * (w + gap), w, h: 44., ..at }, None);
                    }
                }
                Block::Info => self.ride_info(at),
            }
        }
        self.close();
    }
    fn slab(&self, part: Part, name: &str, back: Color, color: Color) -> Button {
        Button {
            part,
            words: vec![(label(name, Type::new(13., 680.)), color)],
            name: name.to_owned(),
            icon: None,
            gap: 0.,
            side: 0.,
            least: 0.,
            tight: false,
            tall: 44.,
            margin: 0.,
            back,
            enabled: true,
            on: None,
            alpha: 1.,
        }
    }
    /// A button of a sheet.
    fn plate(&mut self, b: &Button, at: Area, border: Option<Color>) {
        let pressed = self.begin(b.part, at);
        if let Some(c) = border {
            if b.alpha < 1. {
                self.fade(b.alpha);
            }
            self.face(&Button { alpha: 1., ..b.clone() }, at, 12.);
            self.draw(Draw::Ring(at, 12., 1., c));
            if b.alpha < 1. {
                self.draw(Draw::Pop);
            }
        } else {
            self.face(b, at, 12.);
        }
        self.end(pressed);
        self.spot(b.part, at, b.enabled, &b.name).on = b.on;
    }
    fn swap(&mut self, at: Area) {
        let ride = self.trip.mode == Mode::Ride;
        let (icon, name, other) =
            if ride { ("Armchair", "자동 운전", "운전하기") } else { ("Gauge", "직접 운전", "승객 모드") };
        let compact = self.compact();
        let gap = if compact { 5. } else { 8. };
        let tone = rgb(0xd8e0eb);
        let warm = rgb(0xffbd54);
        let pressed = self.begin(Part::SwapMode, at);
        self.draw(Draw::Fill(at, 12., FAINT));
        let mut x = at.x + 10.;
        if !compact {
            self.icon(icon, Area::new(x, at.y + 13.5, 17., 17.), tone, Edge::None);
            x += 17. + gap;
        }
        let l = label(name, Type::new(13., 600.));
        let (w, y) = (l.width, at.y + (at.h - l.height) / 2.);
        self.text(l, x, y, tone, false);
        x += w + gap;
        let l = label(if self.journey.line.twin { "투핸들" } else { "원핸들" }, Type::new(11.7, 600.));
        let y = at.y + (at.h - l.height) / 2.;
        self.text(l, x, y, rgb(0xadc3da), false);
        let mut right = at.right() - 10.;
        if self.screen.width > 355. {
            right -= 14.;
            self.icon("ArrowRight", Area::new(right, at.y + 15., 14., 14.), warm, Edge::None);
            right -= gap;
        }
        let l = label(other, Type::new(if compact { 10. } else { 11.5 }, 570.));
        let y = at.y + (at.h - l.height) / 2.;
        let x = right - l.width;
        self.text(l, x, y, warm, false);
        self.end(pressed);
        self.spot(Part::SwapMode, at, true, other);
    }
    fn brakes(&mut self, at: Area, ride: bool) {
        let r = self.read;
        let gap = if self.compact() { 5. } else { 10. };
        let text = Type::new(12., 400.).line(17.4).tabular();
        let bold = Type { weight: 620., ..text };
        let tone = rgb(0xb9c7d8);
        let tint = match r.regen_state {
            "작동" => rgb(0x70e6c5),
            "개방" => rgb(0xffc06a),
            _ => tone,
        };
        let mut right = at.right();
        if !ride {
            let t = Type::new(13., 680.).line(18.85).tabular();
            let words = if self.trip.brakes.cut_out { "복귀" } else { "개방" };
            let words = vec![(label("회생", t), KEY_TEXT), (label(words, t), KEY_TEXT)];
            let name = format!("회생 {}", words[1].0.text);
            let inner = if self.compact() { 4. } else { 6. };
            let mut b = Button { words, gap: inner, side: 14., ..self.slab(Part::Regen, &name, KEY, KEY_TEXT) };
            b.least = if self.compact() { 53. } else { 70. };
            let w = b.width();
            right -= w;
            self.plate(&b, Area { x: right, w, ..at }, None);
            right -= gap;
        }
        let row = at.h / 2.;
        for (i, (name, value, color)) in [
            (format!("회생 {}", r.regen_state), &r.regen_level, tint),
            ("공기 제동".to_owned(), &r.air_level, tone),
        ]
        .into_iter()
        .enumerate()
        {
            let y = at.y + row * i as f32;
            let l = label(&name, text);
            let top = y + (row - l.height) / 2.;
            self.text(l, at.x + 6., top, color, false);
            let l = label(value, bold);
            let x = right - l.width;
            self.text(l, x, top, color, false);
        }
    }
    fn ride_info(&mut self, at: Area) {
        let tone = rgb(0xc6d2df);
        let pressed = self.begin(Part::Stops, at);
        self.draw(Draw::Fill(at, 12., FAINT));
        let mid = at.y + at.h / 2.;
        self.icon("Route", Area::new(at.x + 10., mid - 7.5, 15., 15.), tone, Edge::None);
        self.icon("ChevronRight", Area::new(at.right() - 24., mid - 7., 14., 14.), tone, Edge::None);
        let l = label(&self.read.ride_info, Type::new(if self.compact() { 11. } else { 12. }, 400.));
        // Free space is shared between the three.
        let free = at.w - 20. - 29. - l.width;
        let (x, y) = (at.x + 25. + free / 2., mid - l.height / 2.);
        self.text(l, x, y, tone, false);
        self.end(pressed);
        self.spot(Part::Stops, at, true, &self.read.ride_info.clone());
    }
}

#[derive(Clone, Copy)]
enum Block {
    Swap,
    Reverser,
    Departure,
    Switches,
    Brakes,
    Changeover,
    Info,
}
struct Tile {
    part: Part,
    /// Empty for the speed-up of time, which is a number.
    icon: &'static str,
    name: &'static str,
    on: Option<bool>,
    size: (f32, f32),
}
#[derive(Clone)]
struct Button {
    part: Part,
    words: Vec<(Label, Color)>,
    name: String,
    icon: Option<&'static str>,
    gap: f32,
    side: f32,
    least: f32,
    /// As wide as `least`, whatever the content needs.
    tight: bool,
    tall: f32,
    margin: f32,
    back: Color,
    enabled: bool,
    on: Option<bool>,
    alpha: f32,
}
impl Button {
    fn content(&self) -> f32 {
        let n = self.words.len() + usize::from(self.icon.is_some());
        self.words.iter().map(|w| w.0.width).sum::<f32>()
            + self.icon.map_or(0., |_| 16.)
            + self.gap * (n - 1) as f32
    }
    fn width(&self) -> f32 {
        if self.tight { self.least } else { (self.content() + 2. * self.side).max(self.least) }
    }
}
/// Buttons which belong together.
struct Key {
    buttons: Vec<Button>,
    /// Two columns of one width with this gap, taken also by one button.
    pair: Option<f32>,
}
impl Key {
    fn column(&self) -> f32 {
        self.buttons.iter().map(Button::width).fold(0., f32::max)
    }
    fn width(&self) -> f32 {
        if let Some(gap) = self.pair {
            return 2. * self.column() + gap;
        }
        let n = self.buttons.len().saturating_sub(1) as f32;
        self.buttons.iter().map(Button::width).sum::<f32>() + 6. * n
    }
    fn height(&self) -> f32 {
        self.buttons.iter().map(|b| b.tall + 2. * b.margin).fold(0., f32::max)
    }
}

fn extent(row: &[Row]) -> (f32, f32) {
    let ascent = row.iter().map(|r| r.label.ascent).fold(0., f32::max);
    let below = row.iter().map(|r| r.label.height - r.label.ascent).fold(0., f32::max);
    (ascent, ascent + below)
}
/// Cut with an ellipsis.
fn shortened(text: &str, t: Type, room: f32) -> Label {
    let whole = label(text, t);
    if whole.width <= room + 0.5 {
        return whole;
    }
    let mut cut = text.to_owned();
    loop {
        let l = label(&format!("{cut}…"), t);
        if l.width <= room || cut.pop().is_none() {
            return l;
        }
    }
}
fn lower(d: &mut Draw, by: f32) {
    match d {
        Draw::Fill(a, ..) | Draw::Ring(a, ..) | Draw::Shadow(a, ..) | Draw::Clip(a, _) => a.y += by,
        Draw::Icon { area, .. } => area.y += by,
        Draw::Text { y, .. } => *y += by,
        Draw::Bars(list, _) => list.iter_mut().for_each(|b| b.0.y += by),
        Draw::Fade(_) | Draw::Zoom(..) | Draw::Pop => (),
    }
}
