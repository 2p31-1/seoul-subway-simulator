//! Screens, sheets and input of the whole application. The host feeds
//! events and the state of the trip, and carries out the requests.
mod access;
pub use access::Element;

use crate::{
    act::{Act, Bar, Choice, Named, Word},
    ahead::Ahead,
    canvas::surface::{Image, Surface},
    core::{
        Glass, Hands, Painter, Pan, Patch, Room, Shade, Trace, Tree, Ui,
        layout::Content,
        pan::{self, pulls},
        paint::{behind, bounds, veiled},
        style::{Auto, BLOCK, Overflow, Px, Style},
    },
    desk::{self, Layer, Show, Window},
    edit::{Clock, Edit, Key, Line, Part},
    names::{self, Ask, Names},
    prefs::{LIGHTS, MANUAL, NO_HDR, NO_INTERPOLATION, NO_TEMPORAL, NO_UPSCALE, NOTCH_WAYS, Prefs, QUALITIES, TEMPORAL, TURNS, UPSCALES, WEATHERS, valid_time, NO_RAYS},
    sheet::{self, stations::{self, Place}, NamesSheet, Popup, Search, Settings, Sheet, Table, chart_size},
    start::{
        self, Space, Start,
        catalog::{self, Catalog, LINE_ONE_CARS, Pick},
        map::Map,
    },
    touch::{
        self, TouchHud,
        trip::{Journey, Scene, Trip},
    },
    trains::{Booking, Day, Kind, Trains},
    train_map::{Board, Control as Traffic, data::Snapshot},
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Points from the top left corner. `id` tells fingers apart.
    Point { phase: Phase, id: u64, x: f32, y: f32, touch: bool },
    /// The pointer left the window.
    Leave,
    /// Positive values move the content up and to the left.
    Wheel { x: f32, y: f32, dx: f32, dy: f32 },
    Key(Key),
    Text(String),
    /// Marked text, or a key together with shift, option or command.
    Edit(Edit),
    /// A syllable which is still being composed.
    Compose(String),
    /// What the keyboard of a phone made of the whole field.
    Replace(String),
    /// Leave the field.
    Blur,
}

/// What the host has to do.
#[derive(Clone, Debug)]
pub enum Request {
    Depart { ride: bool, pick: Pick, car: &'static str, booking: Option<Booking> },
    /// From the map back to the trip.
    Return,
    /// Go on with the trip that was cut short, or forget it.
    GoOn,
    Forget,
    /// Straight to the station with this number, see [`Place::index`].
    GoTo(usize),
    CancelLoading,
    /// A control of the trip goes down and up. `Tap` comes between them when
    /// the pointer is still there.
    Press(Act),
    Tap(Act),
    Release(Act),
    /// From the controls of small windows and touch screens.
    Touch(touch::Command),
    /// Read a timetable and answer with `timetable`.
    Trains { pick: Pick, holiday: bool },
    /// The settings changed: save and apply them.
    Prefs,
    /// The time at which free trips start changed. Save it, but leave the trip
    /// which waits behind the map as it is.
    StartTime,
    Fullscreen,
    /// Sources and licences.
    Sources,
    /// What the app keeps and sends.
    Privacy,
    /// Tell of a problem or a difference, in the browser.
    Report(crate::report::Kind),
    MapCredit,
    /// From the sheet for names and marks. Answered with `names`.
    Names(Ask),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypingKind {
    Query,
    /// "14:05"
    Time,
    /// A name of the user's own.
    Name,
}
/// The field which takes the keyboard.
#[derive(Clone, Debug, PartialEq)]
pub struct Typing {
    pub kind: TypingKind,
    pub value: String,
    /// Left, top, width and height in points.
    pub rect: [f32; 4],
}

#[derive(Clone, Debug, PartialEq)]
enum Screen {
    Start,
    Loading { title: String, note: String },
    Trip,
}
enum Open {
    Search { line: Line, found: Vec<(usize, usize)> },
    Stations(Box<Move>),
    Settings(Scenery),
    Names(Box<names::Sheet>),
    Help,
    Trains(Box<Trains>),
    TrainMap(Box<Board>),
}
/// Where a passenger can go, and what the sheet for it shows.
struct Move {
    places: Vec<Place>,
    about: String,
    color: String,
    line: Line,
    found: Vec<usize>,
    chosen: Option<usize>,
}
/// What the two fields for the time of the scenery show. They keep it while
/// the sheet is open, also where the settings could not follow.
struct Scenery {
    /// As [`Clock::shown`].
    time: String,
    /// In [`LIGHTS`].
    light: usize,
}
/// The field which takes the keyboard.
#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Query,
    Word(Word),
    Clock(Act, Clock),
}
/// The button which shows the instruments again, when it has gone. It lies
/// behind them all and before the menu, and is another one than that which
/// puts them away.
const RETURN: (Act, usize) = (Act::Hide, usize::MAX);
/// The number of a row of the list in a sheet.
fn row_of(act: Act) -> Option<usize> {
    match act {
        Act::Train(i) | Act::Result(i) => Some(i.into()),
        _ => None,
    }
}
/// Takes text, and has its own mark instead of the ring.
fn field(act: Act) -> bool {
    matches!(act, Act::Query | Act::Word(_) | Act::StartTime | Act::SceneTime | Act::TrainTime)
}
/// A button of the trip whose text changes when it is pressed. A browser
/// remembers the place of the keyboard by what is inside of a button, and then
/// takes the place to be behind its beginning.
fn renews(act: Act) -> bool {
    matches!(act, Act::Sound | Act::Rate | Act::Swap | Act::Ato | Act::Door | Act::Seat)
}
impl Focus {
    fn act(&self) -> Act {
        match self {
            Self::Query => Act::Query,
            Self::Word(word) => Act::Word(*word),
            Self::Clock(act, _) => *act,
        }
    }
}
struct List {
    choice: Choice,
    names: Vec<String>,
    closed: Vec<bool>,
    at: usize,
    scroll: f32,
}
/// The state of the trip for one frame.
pub struct View<'a> {
    pub journey: &'a Journey,
    pub trip: &'a Trip,
    pub scene: &'a Scene,
    pub layer: Option<Layer>,
}

/// Milliseconds after which a control explains itself.
const TIP_AFTER: f64 = 700.;
/// Points a finger may wander on a button. In a list which does not move,
/// Safari still clicks after 40.
const WANDER: f32 = 45.;

/// The controls of small windows and touch screens, on a picture of their
/// own below everything else.
struct Small {
    hud: TouchHud,
    surface: Surface,
    /// The same behind the frosted panels of a menu.
    veiled: Option<(Surface, Vec<Option<Arc<Shade>>>)>,
    /// What the fingers act on.
    trip: Option<Trip>,
    shown: bool,
}

pub struct Interface {
    window: Window,
    space: Space,
    /// The map in the window.
    place: [f32; 4],
    /// Last time at which a gesture has moved the map.
    map_moved: f64,
    catalog: Catalog,
    map: Map,
    pick: Pick,
    car: usize,
    booking: Option<Booking>,
    pub prefs: Prefs,
    /// Version of the app, for its settings and the debug mode. Empty if unknown.
    pub app: String,
    /// Where memory ran out in an earlier run, for the settings. Mostly empty.
    pub low_memory: String,
    /// Why lights cannot be brighter than white here. Empty if they can.
    pub no_hdr: &'static str,
    /// Why pictures cannot be enlarged here. Empty if they can.
    pub no_upscale: &'static str,
    /// Why they cannot be put together from several ones. Empty if they can.
    pub no_temporal: &'static str,
    /// Why no pictures can be put between the drawn ones. Empty if they can.
    pub no_interpolation: &'static str,
    /// It has turned out to take longer than there is time for.
    pub slow_interpolation: bool,
    /// The same for rays.
    pub no_rays: &'static str,
    /// Announcements can be heard, as far as is known.
    pub voiced: bool,
    /// Rain or snow of so many percent in words, for its slider.
    pub falling: fn(&str, f32) -> String,
    /// The trip that was cut short.
    pub saved: Option<start::Saved>,
    screen: Screen,
    /// A trip waits behind the start screen.
    waiting: bool,
    open: Option<Open>,
    /// A sheet was opened and has not been shown. Its button to close it has
    /// to be seen.
    opened: bool,
    list: Option<List>,
    /// What was typed at the control which offers a list, as long as it has
    /// the keyboard.
    ahead: Option<(Choice, Ahead)>,
    focus: Option<Focus>,
    /// The control which has the keyboard, by the Tab key or a click.
    ring: Option<Act>,
    /// The ring came without a key, after a click: it works, unseen.
    unseen: bool,
    /// Of several controls which do the same, the number of that one.
    twin: usize,
    /// The control from which the Tab key goes on without a ring, and its
    /// number.
    from: Option<(Act, usize)>,
    /// Backwards the Tab key returns to `from` itself, see `renews`.
    pressed: bool,
    /// What came before `ring` or `from`, when that was last seen.
    before: Option<(Act, usize)>,
    /// `ring`, `from` and `twin` before a sheet was opened.
    opener: (Option<Act>, usize, Option<(Act, usize)>),
    /// `from` of the trip which waits behind the map.
    behind: Option<(Act, usize)>,
    /// The list in which the last click was. Keys scroll it while no control
    /// has the keyboard.
    clicked: Option<Act>,
    /// The last input came from the keyboard, or there was none.
    keyed: bool,
    /// The report of an accident is shown.
    report: bool,
    /// The stops of the trip are shown.
    stops: bool,
    /// Where the pointer of a mouse is.
    mouse: Option<[f32; 2]>,
    /// What it entered last.
    entered: Option<Act>,
    /// The rows of the timetable are new and the pointer has not moved since.
    unpointed: bool,
    /// What the pointer rests on, since when and where.
    rest: Option<(Act, f64, [f32; 2])>,
    toast: Option<(String, f64)>,
    /// Until when an example shows the height of subtitles.
    sample: f64,
    /// The same for the lever while its size changes.
    lever_sample: f64,
    /// And for the buttons to walk and fly.
    pad_sample: f64,
    /// The list for the control room is open in a large window, with the
    /// reports or without.
    talk: Option<bool>,
    /// The last click into the field: when, which one in a row, and where.
    clicks: (f64, u32, f32),
    /// The shift key is held.
    shift: bool,
    /// Offsets of everything which scrolls.
    scrolls: HashMap<Act, f32>,
    hands: Hands<Act>,
    /// Fingers and buttons which are down, and what they went down on.
    held: Vec<Finger>,
    /// A list which still moves, in points per millisecond.
    pan: Option<Moving>,
    /// The list which moved last, and when: its scroll bar shows a little longer.
    bar: Option<(Act, f64)>,
    art: HashMap<String, Option<Image>>,
    /// Folder of the pictures of the trains.
    pictures: PathBuf,
    small: Option<Small>,
    /// A menu lies over the instruments.
    layered: bool,
    /// The instruments are put away.
    bare: bool,
    /// The pointer is over a button of the small controls.
    over_controls: bool,
    tree: Tree<Act>,
    painter: Painter,
    /// The report on this accident is prepared.
    prepared: bool,
    surface: Surface,
    sent: Vec<Glass>,
    /// The keyboard came or went: show the field again.
    uncover: bool,
    /// How much it covers now. The layout follows when no finger is down:
    /// a finger which closes the keyboard still has to find its button there.
    covered: f32,
    /// The start screen moves up by this, as a browser does it.
    lift: f32,
    /// Milliseconds of a clock which never runs back.
    now: f64,
    /// When the next event happened, on any clock.
    moment: Option<f64>,
    /// Time of day in seconds.
    clock: f64,
    /// The trains of today are those of a weekend or a holiday.
    pub holiday: bool,
    blink: f64,
    pub requests: Vec<Request>,
}
struct Finger {
    id: u64,
    act: Option<Act>,
    x: f32,
    y: f32,
    way: f32,
    touch: bool,
    /// Where it went down.
    from: [f32; 2],
    /// It no longer presses anything.
    far: bool,
    /// Moves the knob of a bar. A finger has to go across first, else it may
    /// be about to pull the sheet along.
    slides: bool,
    /// Has the list which moves, and whether it already pulls that along.
    holds: bool,
    pulls: bool,
    trace: Trace,
}
/// A list which a finger moves, or has thrown.
struct Moving {
    list: Act,
    pan: Pan,
    /// The offset it has given to the list. Another one came from elsewhere.
    shown: f32,
}

impl Interface {
    /// `ground` is data/seoul-map.json, `pictures` the folder art/seoul.
    pub fn new(catalog: Catalog, ground: &[Vec<Vec<[f64; 2]>>], pictures: PathBuf, prefs: Prefs, window: Window) -> Self {
        let pick = catalog.choose(catalog.find("K1").unwrap_or(0), None, 1);
        let map = Map::new(&catalog, ground, pick);
        let mut hands = Hands::default();
        hands.animate(true);
        let mut s = Self {
            window,
            space: Space { width: 0., height: 0., touch: false, insets: [0.; 4], keyboard: 0. },
            place: [0.; 4],
            map_moved: f64::NEG_INFINITY,
            catalog,
            map,
            pick,
            car: 0,
            booking: None,
            prefs,
            app: String::new(),
            low_memory: String::new(),
            no_hdr: NO_HDR,
            no_upscale: NO_UPSCALE,
            no_temporal: NO_TEMPORAL,
            no_interpolation: NO_INTERPOLATION,
            slow_interpolation: false,
            no_rays: NO_RAYS,
            voiced: true,
            falling: |_, percent| format!("{percent:.0}%"),
            saved: None,
            screen: Screen::Start,
            waiting: false,
            open: None,
            list: None,
            ahead: None,
            focus: None,
            ring: None,
            unseen: false,
            from: None,
            twin: 0,
            pressed: false,
            before: None,
            opener: Default::default(),
            behind: None,
            keyed: true,
            report: false,
            stops: false,
            mouse: None,
            entered: None,
            unpointed: false,
            rest: None,
            toast: None,
            sample: 0.,
            lever_sample: 0.,
            pad_sample: 0.,
            talk: None,
            clicks: (f64::NEG_INFINITY, 0, 0.),
            shift: false,
            clicked: None,
            opened: false,
            scrolls: HashMap::new(),
            hands,
            held: Vec::new(),
            pan: None,
            bar: None,
            art: HashMap::new(),
            pictures,
            small: None,
            layered: false,
            bare: false,
            over_controls: false,
            tree: Tree::new(BLOCK),
            painter: Painter::default(),
            prepared: false,
            surface: Surface::new(1, 1),
            sent: Vec::new(),
            uncover: false,
            covered: 0.,
            lift: 0.,
            now: 0.,
            moment: None,
            clock: 0.,
            holiday: false,
            blink: 0.,
            requests: Vec::new(),
        };
        s.resize(window, false, [0.; 4]);
        s
    }
    /// `insets` are the parts which the case or the system covers: top,
    /// right, bottom and left.
    pub fn resize(&mut self, window: Window, touch: bool, insets: [f32; 4]) {
        self.release();
        self.window = window;
        self.space = Space { width: window.width, height: window.height, touch, insets, keyboard: self.space.keyboard };
        self.uncover = true;
        let px = |v: f32| (v * window.scale).round().max(1.) as usize;
        self.surface = Surface::new(px(window.width), px(window.height));
        self.painter.reset();
        let Window { width, height, scale } = window;
        // A phone which is turned keeps its open sheet and shows no names anew.
        let (screen, now, known) = (touch::Screen::new(width, height, scale, insets), self.now, self.small.take());
        // With a mouse small windows have the instruments of large ones, in
        // a compact form.
        self.small = touch.then(|| {
            let mut hud = known.map_or_else(|| TouchHud::new(screen, now), |s| s.hud);
            hud.resize(screen);
            let surface = Surface::new(self.surface.width, self.surface.height);
            Small { hud, surface, veiled: None, trip: None, shown: false }
        });
    }
    /// The system keyboard covers this much of the window from below.
    /// What is typed in stays in sight above it.
    pub fn cover(&mut self, height: f32) {
        self.covered = height;
    }
    /// A key went to the trip and not through `event`.
    pub fn key_used(&mut self) {
        (self.keyed, self.unseen) = (true, false);
    }
    /// Colours change at once, for people who asked the system for that.
    pub fn still(&mut self, on: bool) {
        self.hands.animate(!on);
        if let Some(s) = &mut self.small {
            s.hud.still = on;
        }
    }
    /// Wait for the ground of the map instead of showing an older one until
    /// the new one is drawn. For tests and replays, whose pictures must not
    /// depend on the speed of the computer.
    pub fn patient(&mut self, on: bool) {
        self.map.patient = on;
    }
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    pub fn pick(&self) -> Pick {
        self.pick
    }

    // What the host reports.

    pub fn loading(&mut self, title: &str, note: &str) {
        self.screen = Screen::Loading { title: title.into(), note: note.into() };
        if let Some(s) = &mut self.small {
            s.hud.renew(self.now);
        }
        self.behind = None;
        self.leave();
        self.forget();
    }
    /// The scene needs the memory which the pictures of the start screen take.
    fn forget(&mut self) {
        self.map.rest();
        self.art = HashMap::new();
    }
    pub fn trip(&mut self) {
        self.forget();
        (self.screen, self.waiting) = (Screen::Trip, false);
        let untouched = self.ring.is_none() && self.from.is_none();
        self.leave();
        self.from = self.behind.take().filter(|_| untouched);
        self.pressed = false;
    }
    /// The start screen, after a trip or while one waits at this place.
    pub fn start(&mut self, waits_at: Option<[f64; 2]>) {
        self.screen = Screen::Start;
        self.waiting = waits_at.is_some();
        self.behind = self.start_of_tab().filter(|_| self.waiting);
        self.map.select(&self.catalog, self.pick, true, waits_at);
        self.leave();
    }
    /// Which page of the list for the control room is open: that of the
    /// reports, or not.
    pub fn talking(&self) -> Option<bool> {
        self.small.as_ref().map_or(self.talk, |s| s.hud.talking())
    }
    /// Open or close it.
    pub fn talk(&mut self) {
        match &mut self.small {
            Some(small) => small.hud.tap(touch::Part::Toggle(touch::Sheet::Radio), self.now),
            None => self.talk = if self.talk.is_some() { None } else { Some(false) },
        }
    }
    pub fn turn_talk(&mut self) {
        match &mut self.small {
            Some(small) => small.hud.turn(self.now),
            None => self.talk = self.talk.map(|reports| !reports),
        }
    }
    /// The window belongs to a device which is held in the hands.
    pub fn handheld(&self) -> bool {
        self.space.touch
    }
    /// No app can turn the screen of a tablet, which keeps the chosen way only
    /// once it was turned by hand. Tell so, if that is to be done.
    pub fn ask_to_turn(&mut self) -> bool {
        let Space { width, height, .. } = self.space;
        let text = match &*self.prefs.turn {
            "landscape" if width <= height => "기기를 가로로 돌리면 고정됩니다.",
            "portrait" if width > height => "기기를 세로로 돌리면 고정됩니다.",
            _ => return false,
        };
        let tablet = self.space.touch && width.min(height) >= 600.;
        if tablet {
            self.toast(text, 4000.);
        }
        tablet
    }
    pub fn toast(&mut self, text: &str, ms: f64) {
        self.toast = Some((text.into(), self.now + ms));
    }
    pub fn timetable(&mut self, pick: Pick, holiday: bool, day: Option<Arc<Day>>) {
        if let Some(Open::Trains(t)) = &mut self.open
            && (t.pick, t.holiday) == (pick, holiday)
        {
            (t.failed, t.day) = (day.is_none(), day);
            t.refresh(&self.catalog);
            self.new_rows();
        }
    }
    /// The car of line 1 with this number leads, if there is one.
    pub fn lead(&mut self, car: &str) {
        self.car = LINE_ONE_CARS.iter().position(|c| *c == car).unwrap_or(self.car);
    }
    /// Choose a trip, as the buttons do.
    pub fn choose(&mut self, pick: Pick, center: bool) {
        self.pick = pick;
        self.booking = None;
        self.map.select(&self.catalog, pick, center, None);
    }
    /// The train of the timetable for the chosen trip.
    pub fn book(&mut self, train: Booking) {
        self.booking = Some(train);
    }
    pub fn settings(&mut self) {
        let time = self.prefs.fixed_time().map_or_else(|| self.today(), str::to_owned);
        self.sheet(Open::Settings(Scenery { time, light: self.light() }));
    }
    /// Offer the stations of the line to a passenger, with the one that has
    /// this number already chosen. `about` is the line and where the train goes.
    pub fn stations(&mut self, places: Vec<Place>, about: String, color: String, to: Option<usize>) {
        let chosen = to.and_then(|to| places.iter().position(|p| p.index == to)).filter(|&i| !places[i].here);
        let middle = chosen.or_else(|| places.iter().position(|p| p.here));
        let row = stations::row(self.space.small());
        let (seen, all) = (stations::visible(&self.space), row * places.len() as f32);
        let found = (0..places.len()).collect();
        self.sheet(Open::Stations(Box::new(Move { places, about, color, line: Line::default(), found, chosen })));
        let top = middle.map_or(0., |i| (i as f32 + 0.5) * row - seen / 2.);
        self.scrolls.insert(Act::Results, top.clamp(0., (all - seen).max(0.)).round());
    }
    /// Open the sheet for names and marks, or bring the open one up to date.
    pub fn show_names(&mut self) {
        if !matches!(self.open, Some(Open::Names(_))) {
            self.sheet(Open::Names(Box::default()));
            self.scrolls.remove(&Act::Sheet);
        }
        self.requests.push(Request::Names(Ask::Open));
    }
    /// What the sheet for names and marks shows now.
    pub fn names(&mut self, names: Names) {
        let typed = match self.focus {
            Some(Focus::Word(word)) => Some(word),
            _ => None,
        };
        if let Some(Open::Names(sheet)) = &mut self.open {
            sheet.show(names, typed);
        }
    }
    /// Names of the operators have changed, and with them those of some lines.
    pub fn operators(&mut self, names: impl Fn(&str) -> [String; 2]) {
        for route in &mut self.catalog.routes {
            [route.name, route.operator] = names(&route.code);
        }
    }
    pub fn help(&mut self) {
        self.sheet(Open::Help);
    }
    /// Inspect a frozen simulation. The departure, camera and booking on the
    /// start screen have their own state and must not follow this selection.
    pub fn train_map(&mut self, snapshot: Snapshot) {
        if snapshot.player >= snapshot.trains.len() || snapshot.routes.is_empty() {
            self.toast("열차 위치를 불러오지 못했습니다.", 3000.);
            return;
        }
        self.release();
        self.pan = None;
        self.scrolls.retain(|a, _| !matches!(a, Act::Traffic(_)));
        self.sheet(Open::TrainMap(Box::new(Board::new(snapshot))));
        self.opener = (Some(Act::TrainMap), 0, None);
    }

    /// Open a sheet. Its first control takes the keyboard.
    fn sheet(&mut self, sheet: Open) {
        if self.open.is_none() {
            self.opener = (self.ring, self.twin, self.from);
        }
        (self.open, self.focus, self.opened) = (Some(sheet), None, true);
        // The page has one panel for all of its sheets, and a browser on a
        // computer keeps how far that was scrolled. That of the timetable is
        // low until the trains are there.
        if self.space.touch || matches!(self.open, Some(Open::Trains(_))) {
            self.scrolls.remove(&Act::Sheet);
        }
        // The button of the sheet shows the ring if that which opened it did.
        // Those of a trip have lost theirs by now.
        self.unseen &= self.ring.is_some() || !self.keyed;
        (self.ring, self.twin) = (Some(Act::CloseSheet), 0);
    }
    /// Close it. The control which had opened it has the keyboard again.
    fn shut(&mut self) {
        if matches!(self.open, Some(Open::TrainMap(_))) {
            self.release();
            self.pan = None;
            self.scrolls.retain(|a, _| !matches!(a, Act::Traffic(_)));
        }
        if matches!(self.open, Some(Open::Names(_))) {
            self.requests.push(Request::Names(Ask::Close));
        }
        (self.open, self.list, self.focus) = (None, None, None);
        (self.ring, self.twin, self.from) = std::mem::take(&mut self.opener);
        // A button of the trip does not get the keyboard back. The sheet is the
        // end of the page, so that the Tab key begins anew.
        if self.screen == Screen::Trip && self.ring.is_none() {
            (self.from, self.before, self.pressed) = (None, None, false);
        }
        self.release();
    }
    /// Another screen takes the place of this one.
    fn leave(&mut self) {
        self.opener = Default::default();
        self.shut();
    }
    fn release(&mut self) {
        for f in std::mem::take(&mut self.held) {
            if f.holds {
                self.pan(|pan, room| {
                    pan.throw(0., room);
                    true
                });
            }
            self.let_go(f.act);
        }
        self.hands.held = None;
        if let Some(s) = self.small.as_mut().filter(|s| s.trip.is_some()) {
            s.hud.cancel();
            self.requests.extend(std::mem::take(&mut s.hud.commands).into_iter().map(Request::Touch));
        }
    }
    fn let_go(&mut self, act: Option<Act>) {
        if let Some(act) = act.filter(|_| self.screen == Screen::Trip && self.open.is_none()) {
            self.requests.push(Request::Release(act));
        }
    }

    // What a frame shows.

    /// The focused field, for the keyboard of a phone.
    pub fn typing(&self) -> Option<Typing> {
        let (kind, act, value) = match self.focus? {
            Focus::Query => (TypingKind::Query, Act::Query, self.query()),
            Focus::Word(word) => (TypingKind::Name, Act::Word(word), self.line()?.shown()),
            Focus::Clock(act, c) => (TypingKind::Time, act, c.time()),
        };
        let field = self.tree.nodes.iter().find(|n| n.action == Some(act));
        Some(Typing { kind, value, rect: field.map_or([0.; 4], |n| n.area()) })
    }
    /// The keyboard belongs to a sheet, not to the trip.
    pub fn takes_keys(&self) -> bool {
        self.open.is_some() || self.list.is_some() || self.focus.is_some()
    }
    /// Letters go to a control which offers a list.
    pub fn looks_up(&self) -> bool {
        self.list.is_none() && self.focus.is_none() && matches!(self.ring, Some(Act::Choose(_)))
    }
    /// A hand shows that something can be pressed.
    pub fn points(&self) -> bool {
        self.over_controls || self.hands.over.is_some_and(|a| !matches!(a, Act::Plan | Act::Aside | Act::Shade | Act::Board | Act::Foot | Act::Around | Act::NameOf(_) | Act::Sheet | Act::Results | Act::Trains | Act::Stops | Act::Brakes | Act::Cars))
    }
    /// The touch controls now in use, e.g. to keep their labels for a screen
    /// reader.
    pub fn small(&mut self) -> Option<&mut TouchHud> {
        self.small.as_mut().map(|s| &mut s.hud)
    }
    /// The same if they are shown, for comparisons.
    pub fn fingers(&self) -> Option<&TouchHud> {
        self.small.as_ref().filter(|s| s.shown).map(|s| &s.hud)
    }
    pub fn tree(&self) -> &Tree<Act> {
        &self.tree
    }
    /// The picture of the small controls as it lies below the rest.
    pub fn controls_picture(&self) -> Option<&Surface> {
        self.small.as_ref().map(|s| s.veiled.as_ref().map_or(&s.surface, |v| &v.0))
    }
    pub fn surface(&self) -> &Surface {
        &self.surface
    }
    /// The line of text which takes the keyboard.
    fn line(&self) -> Option<&Line> {
        match (self.focus?, self.open.as_ref()?) {
            (Focus::Query, Open::Search { line, .. }) => Some(line),
            (Focus::Query, Open::Stations(m)) => Some(&m.line),
            (Focus::Word(word), Open::Names(sheet)) => Some(sheet.line(word)),
            _ => None,
        }
    }
    fn line_mut(&mut self) -> Option<&mut Line> {
        match (self.focus?, self.open.as_mut()?) {
            (Focus::Query, Open::Search { line, .. }) => Some(line),
            (Focus::Query, Open::Stations(m)) => Some(&mut m.line),
            (Focus::Word(word), Open::Names(sheet)) => Some(sheet.line_mut(word)),
            _ => None,
        }
    }
    /// Change that line. Returns whether there is one.
    fn write<T>(&mut self, change: impl FnOnce(&mut Line) -> T) -> Option<T> {
        let line = self.line_mut()?;
        let before = line.shown();
        let out = change(line);
        let now = line.shown();
        if now != before {
            match (self.focus, &mut self.open) {
                (Some(Focus::Query), Some(Open::Search { found, .. })) => {
                    *found = self.catalog.search(&now);
                    self.scrolls.remove(&Act::Results);
                }
                (Some(Focus::Query), Some(Open::Stations(m))) => {
                    m.found = stations::find(&m.places, &now);
                    // Whoever types a whole name has chosen it.
                    let only = if let [one] = m.found[..] { Some(one) } else { None };
                    m.chosen = only.filter(|&i| !m.places[i].here).or(m.chosen.filter(|i| m.found.contains(i)));
                    self.scrolls.remove(&Act::Results);
                }
                (Some(Focus::Word(word)), _) => self.requests.push(Request::Names(Ask::Word(word, now))),
                _ => (),
            }
        }
        Some(out)
    }
    fn query(&self) -> String {
        match &self.open {
            Some(Open::Search { line, .. }) => line.shown(),
            Some(Open::Stations(m)) => m.line.shown(),
            _ => String::new(),
        }
    }
    fn picture(&mut self) -> Option<(Image, u64)> {
        let kind = self.booking.as_ref().map(|b| b.day.runs[b.run].kind.clone());
        let name = catalog::art(&self.catalog.routes[self.pick.route], LINE_ONE_CARS[self.car], kind.as_deref());
        let folder = &self.pictures;
        let image = self.art.entry(name.clone()).or_insert_with(|| {
            let data = std::fs::read(folder.join(name.clone() + ".webp")).ok()?;
            Image::decode(&data)
        });
        let version = name.bytes().fold(7u64, |h, b| h * 31 + u64::from(b));
        image.clone().map(|i| (i, version))
    }

    /// What a finger held for long enough has come to ask for, with the time
    /// when it did. Call this before the trip moves on, which a timer of the
    /// browser does not miss either.
    pub fn held(&mut self, now: f64) -> Option<f64> {
        let s = self.small.as_mut().filter(|s| s.shown)?;
        let at = s.hud.elapse(now)?;
        self.requests.extend(std::mem::take(&mut s.hud.commands).into_iter().map(Request::Touch));
        // A finger may have waited since before the last frame.
        Some(at.max(self.now))
    }
    /// Draw a frame. `now` in milliseconds of a clock which never runs back,
    /// `clock` the time of day in seconds. Returns the parts of the picture
    /// which changed.
    pub fn frame(&mut self, now: f64, clock: f64, view: Option<&View>) -> Vec<Patch> {
        let ms = (now - self.now).clamp(0., 100.);
        let dt = (ms / 1000.) as f32;
        (self.now, self.clock) = (now, clock);
        self.hands.step(dt);
        if let Some(m) = &self.pan {
            self.bar = Some((m.list, now));
        }
        self.pan(|pan, room| pan.step(ms, room));
        if self.toast.as_ref().is_some_and(|t| t.1 <= now) {
            self.toast = None;
        }
        if view.is_none_or(|v| v.trip.talk.is_none()) {
            self.talk = None;
        }
        if now - self.map_moved > 150. {
            self.map.settle();
        }
        self.layered = view.is_some_and(|v| v.layer.is_some());
        let report = view.is_some_and(|v| v.layer == Some(Layer::Incident));
        if std::mem::replace(&mut self.report, report) != report {
            // The way on from an accident is ready for the return key.
            (self.ring, self.twin) = (report.then_some(Act::Rewind), 0);
            self.unseen = !self.keyed;
        }
        if self.held.is_empty() && self.space.keyboard != self.covered {
            self.space.keyboard = self.covered;
            self.uncover = true;
        }
        // What precedes the control with the keyboard, in case it goes away.
        let start = self.start_of_tab().and_then(|f| self.node_of(f));
        let before: Vec<Act> = start.map_or(vec![], |at| {
            let nodes = self.tree.nodes.iter().enumerate().filter_map(|(i, n)| Some((self.order(i), n.action?)));
            let mut list: Vec<(usize, Act)> = nodes.filter(|n| !n.1.silent() && n.0 < self.order(at)).collect();
            list.sort_by_key(|n| n.0);
            list.into_iter().map(|n| n.1).collect()
        });
        self.forget_letters();
        // Subtitles need the menu as it is *now*, even on the first frame
        // after opening, turning or closing it. Update the touch layout once.
        let menu = !self.layered && self.open.is_none() && self.screen == Screen::Trip
            && self.small.as_ref().is_some_and(|s| s.hud.sheet() == Some(touch::Sheet::Menu)
                || s.hud.spots().iter().any(|p| p.part == touch::Part::Toggle(touch::Sheet::Menu) && p.on == Some(true)));
        if menu && let Some(v) = view.filter(|v| v.trip.fault.is_none()) && let Some(small) = &mut self.small {
            small.hud.fit(self.prefs.lever(), self.prefs.pad_size / 100.);
            small.hud.update(v.journey, v.trip, v.scene, now);
        }
        self.build(clock, view);
        let bare = view.is_some_and(|v| v.scene.hidden);
        if std::mem::replace(&mut self.bare, bare) != bare
            && let Some(act) = self.ring.take()
        {
            self.from = Some(if bare || act != Act::Hide { (act, self.twin) } else { RETURN });
            self.pressed = false;
        } else if !bare && start.is_some() && self.start_of_tab().is_some_and(|f| row_of(f.0).is_none() && !self.there(f)) {
            // It may come back, as the choice of the car does.
            (self.from, self.ring) = (self.start_of_tab(), None);
            let numbered = |i: usize| (before[i], before[..i].iter().filter(|a| **a == before[i]).count());
            self.before = (0..before.len()).rev().map(numbered).find(|&f| self.there(f));
            // The button of a passenger for the stops lies behind all of the
            // driver's, which come when it goes.
            if let Some((Act::Line, 1..)) = self.from {
                let last = [Act::Wiper, Act::Assist, Act::Emergency, Act::Power].map(|act| (act, 0));
                self.before = last.into_iter().find(|&f| self.there(f)).or(self.before);
            }
        }
        let stops = view.is_some_and(|v| v.layer == Some(Layer::Stops));
        if std::mem::replace(&mut self.stops, stops) != stops {
            if stops {
                // The list was moved to the next stop, and the Tab key goes
                // on from there.
                (self.from, self.pressed) = (Some((Act::Stops, 0)), false);
            } else if self.start_of_tab().is_some_and(|f| !self.there(f)) {
                // It is the end of the page, so that the key begins anew.
                (self.ring, self.from, self.before, self.pressed) = (None, None, None, false);
            }
        }
        if self.ring.is_some_and(|act| row_of(act).is_none() && !self.reachable().iter().any(|r| (r.1, r.2) == (act, self.twin))) {
            (self.from, self.ring) = (self.start_of_tab(), None);
            self.build(clock, view);
        }
        if std::mem::take(&mut self.opened) && self.open.is_some() {
            self.bring_control(Act::CloseSheet, 0);
            self.build(clock, view);
        }
        // The size of the map follows from the rest of the screen.
        if self.measure_map() {
            self.build(clock, view);
        }
        if std::mem::take(&mut self.uncover) {
            let field = self.focus.map(|f| f.act());
            if let Some(field) = field {
                self.reveal(field);
                self.build(clock, view);
            }
            let lift = field.filter(|_| self.open.is_none()).map_or(0., |f| self.hidden_part(f));
            if std::mem::replace(&mut self.lift, lift) != lift {
                self.build(clock, view);
            }
        }
        self.expect(view);
        let mut dirty = self.painter.paint(&self.tree, f64::from(self.window.scale), &mut self.surface);
        if self.follow_mouse() {
            self.build(clock, view);
            dirty.extend(self.painter.paint(&self.tree, f64::from(self.window.scale), &mut self.surface));
        }
        if let Some(small) = &mut self.small {
            match view.filter(|v| self.screen == Screen::Trip && v.trip.fault.is_none()) {
                Some(v) => {
                    if !menu {
                        small.hud.fit(self.prefs.lever(), self.prefs.pad_size / 100.);
                        if self.layered || self.open.is_some() {
                            small.hud.halt();
                        }
                        small.hud.update(v.journey, v.trip, v.scene, now);
                    }
                    self.requests.extend(std::mem::take(&mut small.hud.commands).into_iter().map(Request::Touch));
                    small.trip = Some(v.trip.clone());
                    small.shown = true;
                }
                None => {
                    small.hud.halt();
                    if std::mem::take(&mut small.shown) {
                        small.hud.blank();
                    }
                    small.trip = None;
                }
            }
            let parts = small.hud.paint(&mut small.surface);
            let glass = self.painter.glass();
            let full = [0, 0, small.surface.width as i32, small.surface.height as i32];
            let seen = |g: &Glass| {
                let b = bounds(g);
                [b[0].max(full[0]), b[1].max(full[1]), b[2].min(full[2]), b[3].min(full[3])]
            };
            if !small.shown || glass.is_empty() {
                if small.veiled.take().is_some() {
                    dirty.push(full);
                }
            } else if !parts.is_empty() || small.veiled.is_none() || self.sent != glass {
                small.veiled = Some(veiled(&small.surface, glass));
                dirty.extend(self.sent.iter().chain(glass).map(seen).filter(|b| b[0] < b[2] && b[1] < b[3]));
            }
            dirty.extend(parts);
        }
        self.patches(crate::core::paint::joined(dirty))
    }
    /// The report follows a derailment within seconds. Prepare it meanwhile.
    fn expect(&mut self, view: Option<&View>) {
        let Some(v) = view.filter(|v| self.screen == Screen::Trip && v.trip.fault.is_some()) else {
            return self.prepared = false;
        };
        if v.layer.is_some() || std::mem::replace(&mut self.prepared, true) {
            return;
        }
        let Window { width, height, scale } = self.window;
        let mut hands = Hands::default();
        let mut ui = Ui::new(BLOCK.width(width).height(height), &mut hands, scale);
        if self.space.touch {
            ui.tree.grid = 1.;
        }
        let show = Show { journey: v.journey, trip: v.trip, scene: v.scene, bare: self.small.is_some(), layer: Some(Layer::Incident), scroll: None, board: 0., touch: self.space.touch, insets: self.space.insets, message: 0., mute_radio: true, sample: false, talk: None, lever: None };
        let mut tree = desk::build(ui, self.window, &show).0.tree;
        tree.place(width, height);
        self.painter.prepare(&tree, f64::from(scale), [self.surface.width as i32, self.surface.height as i32]);
    }
    fn patches(&mut self, parts: Vec<[i32; 4]>) -> Vec<Patch> {
        let size = (self.surface.width as u32, self.surface.height as u32);
        let mut glass = self.painter.glass().to_vec();
        let same = self.sent == glass;
        self.sent.clone_from(&glass);
        // On small screens the controls on their own picture hide the scene.
        if let Some((_, shades)) = self.small.as_ref().and_then(|s| s.veiled.as_ref()) {
            for (g, shade) in glass.iter_mut().zip(shades) {
                if shade.is_some() {
                    g.shade.clone_from(shade);
                }
            }
        }
        if parts.is_empty() && !same {
            return vec![Patch { size, rect: [0; 4], pixels: Vec::new(), glass }];
        }
        let row = self.surface.width * 4;
        let cut = |rect: [i32; 4]| {
            let (from, to) = (rect[0] as usize * 4, rect[2] as usize * 4);
            let rows = rect[1] as usize..rect[3] as usize;
            let mut pixels = Vec::with_capacity((to - from) * rows.len());
            for y in rows {
                pixels.extend_from_slice(&self.surface.pixels()[y * row + from..y * row + to]);
            }
            if let Some(small) = self.small.as_ref().filter(|s| s.shown) {
                behind(small.veiled.as_ref().map_or(&small.surface, |v| &v.0), rect, &mut pixels);
            }
            Patch { size, rect, pixels, glass: glass.clone() }
        };
        parts.into_iter().map(cut).collect()
    }
    /// The touch controls, while nothing lies over them.
    fn controls(&mut self) -> Option<(&mut TouchHud, &Trip)> {
        if self.screen != Screen::Trip || self.layered || self.open.is_some() || self.list.is_some() {
            return None;
        }
        let s = self.small.as_mut()?;
        Some((&mut s.hud, s.trip.as_ref()?))
    }

    /// Where the lever and the buttons to walk are, or would be in a trip.
    fn thumbs(&self) -> Option<(touch::Lever, touch::pad::Sample)> {
        let Window { width, height, scale } = self.window;
        let (lever, pad, lefty) = (self.prefs.lever(), self.prefs.pad_size / 100., self.prefs.lefty);
        let screen = touch::Screen { lever, pad, ..touch::Screen::new(width, height, scale, self.space.insets) };
        self.space.touch.then(|| (touch::Lever::new(&screen, lefty), touch::pad::Sample::new(&screen, lefty)))
    }

    /// Returns whether the map needs another picture.
    fn measure_map(&mut self) -> bool {
        let Some((area, controls)) = start::map_place(&self.tree) else { return false };
        self.place = area;
        self.map.resize(&self.catalog, f64::from(area[2]), f64::from(area[3]), f64::from(self.window.scale), f64::from(self.tree.grid), &controls)
    }
    fn build(&mut self, clock: f64, view: Option<&View>) {
        let Window { width, height, scale } = self.window;
        let art = (self.screen == Screen::Start).then(|| self.picture()).flatten();
        let chart = match &mut self.open {
            Some(Open::Trains(t)) => t.chart(&self.catalog, chart_size(&self.space), if self.space.touch { 1. } else { scale }).map(|(d, v)| (d.image.clone(), v)),
            _ => None,
        };
        let map = (self.screen == Screen::Start).then(|| self.map.image(&self.catalog)).flatten();
        let hours = crate::touch::reading::clock(clock);
        let time = self.prefs.fixed_time().unwrap_or(&hours[..5]).to_owned();
        let booked = self.booking.as_ref().map(|b| b.describe(&self.catalog, self.pick.route));
        let query = self.query();
        let field = self.focus.map(|f| f.act());
        self.hands.focus = field.or(self.ring.filter(|_| !self.unseen));
        (self.hands.twins, self.hands.seen) = (if field.is_some() { 0 } else { self.twin }, 0);
        let focus = self.focus;
        let part = |act: Act| match focus {
            Some(Focus::Clock(a, c)) if a == act => Some(c.part as usize),
            _ => None,
        };
        let bar = self.scroll_bar();
        let offset = |act: Act| self.scrolls.get(&act).copied().unwrap_or(0.);

        let message_top = self.space.insets[0].max(6.) + 54.;
        let message = self.toast.as_ref().filter(|_| self.small.is_some()).map_or(0., |(text, _)| {
            let mut hands = Hands::default();
            let mut ui = Ui::new(BLOCK.width(width).height(height), &mut hands, scale);
            sheet::toast(&mut ui, text, width, Some(message_top));
            let mut tree = ui.tree;
            tree.place(width, height);
            tree.nodes.last().map_or(0., |n| n.area()[1] + n.area()[3])
        });

        // An upright menu can have three or four rows. The last panel is
        // the sheet itself, after any groups of controls underneath.
        let menu_bottom = self.small.as_ref()
            .filter(|s| height >= width && width < 700. && !self.layered && self.open.is_none() && s.hud.sheet() == Some(touch::Sheet::Menu))
            .and_then(|s| s.hud.spots().iter().rfind(|p| p.part == touch::Part::Panel))
            .map_or(0., |p| p.area.bottom());
        let message = message.max(menu_bottom);
        let (lever, pad) = self.thumbs().unzip();
        let mut ui = Ui::new(BLOCK.width(width).height(height), &mut self.hands, scale);
        if self.space.touch {
            ui.tree.grid = 1.;
        }
        let (mut center, mut spoken) = (None, None);
        match (&self.screen, view) {
            (Screen::Trip, Some(v)) => {
                let bare = self.small.is_some();
                // Below the menu the text can reach the lever. Reserve its
                // column for captions only, without moving the control.
                let beside = lever.map(|l| {
                    let mut area = l.area;
                    if menu_bottom > 0. {
                        area.h = area.bottom();
                        area.y = 0.;
                    }
                    area
                });
                let show = Show { journey: v.journey, trip: v.trip, scene: v.scene, bare, layer: v.layer, scroll: self.scrolls.get(&Act::Stops).copied(), board: offset(Act::Board), touch: self.space.touch, insets: self.space.insets, message, mute_radio: !self.prefs.radio_captions, sample: self.now < self.sample, talk: self.talk, lever: beside };
                let (next, list, said) = desk::build(ui, self.window, &show);
                (ui, center, spoken) = (next, list.filter(|_| show.scroll.is_none()), said);
            }
            (Screen::Trip, None) => (),
            _ => {
                let shown = match self.focus {
                    Some(Focus::Clock(Act::StartTime, c)) => c.shown(),
                    _ => time.clone(),
                };
                let show = Start {
                    catalog: &self.catalog,
                    pick: self.pick,
                    car: self.car,
                    booked: booked.as_ref(),
                    time: &shown,
                    typed: part(Act::StartTime),
                    fixed: self.prefs.fixed_time().is_some(),
                    clock: &hours,
                    muted: self.prefs.muted,
                    waiting: self.waiting,
                    saved: self.saved.as_ref().filter(|_| !self.waiting),
                    map,
                    moving: self.map.moving(),
                    art,
                    scroll: offset(Act::Aside),
                };
                if self.lift > 0. {
                    let page = ui.tree.enter(start::lifted(self.lift));
                    start::screen(&mut ui, &show, &self.space);
                    ui.tree.leave(page);
                } else {
                    start::screen(&mut ui, &show, &self.space);
                }
            }
        }
        if let Screen::Loading { title, note } = &self.screen {
            let turn = (self.now / 1150. % 2.) as f32;
            sheet::loading(&mut ui, title, note, if turn > 1. { 2. - turn } else { turn });
        }
        if let Some(Open::TrainMap(board)) = &mut self.open {
            let rows = if board.picking() { Traffic::Picker } else { Traffic::Rows };
            center = board.show(&mut ui, &self.catalog, &self.map, &self.space, offset(Act::Traffic(rows)), offset(Act::Traffic(Traffic::Info)));
        } else if let Some(open) = &self.open {
            let lit = (self.now - self.blink) % 1000. < 500.;
            let focus = self.focus == Some(Focus::Query);
            let (on, route);
            let (settings, table);
            let typed = |act: Act, else_is: &str| match self.focus {
                Some(Focus::Clock(a, c)) if a == act => c.shown(),
                _ => else_is.to_owned(),
            };
            let train_time;
            let sheet = match open {
                Open::TrainMap(_) => unreachable!(),
                Open::Search { line, found } => Sheet::Search(Search {
                    catalog: &self.catalog,
                    text: &query,
                    caret: focus.then(|| (line.caret(), lit)),
                    marked: line.marked().filter(|_| focus),
                    focus,
                    found,
                    scroll: offset(Act::Results),
                }),
                Open::Stations(m) => Sheet::Stations(stations::Stations {
                    places: &m.places,
                    found: &m.found,
                    about: &m.about,
                    color: &m.color,
                    text: &query,
                    caret: focus.then(|| (m.line.caret(), lit)),
                    marked: m.line.marked().filter(|_| focus),
                    focus,
                    chosen: m.chosen,
                    scroll: offset(Act::Results),
                }),
                Open::Settings(scenery) => {
                    on = self.prefs.on(self.voiced);
                    settings = Settings {
                        app: &self.app,
                        low_memory: &self.low_memory,
                        no_hdr: self.no_hdr,
                        no_upscale: self.no_upscale,
                        no_temporal: self.no_temporal,
                        no_interpolation: self.no_interpolation,
                        slow_interpolation: self.slow_interpolation,
                        no_rays: self.no_rays,
                        upscale: UPSCALES.iter().find(|q| q.0 == self.prefs.upscale).map_or("", |q| q.1),
                        light: LIGHTS[scenery.light].1,
                        time: &scenery.time,
                        typed: part(Act::SceneTime),
                        weather: WEATHERS.iter().position(|w| *w == self.prefs.weather).unwrap_or(0),
                        on: &on,
                        quality: QUALITIES.iter().find(|q| q.0 == self.prefs.quality).map_or("", |q| q.1),
                        turn: self.space.touch.then(|| TURNS.iter().find(|t| t.0 == self.prefs.turn).map_or("", |t| t.1)),
                        notch: NOTCH_WAYS[usize::from(self.prefs.pull_power)],
                        volume: self.prefs.volume,
                        fall: self.prefs.falls().then(|| (self.prefs.bar(Bar::Fall), (self.falling)(&self.prefs.weather, self.prefs.fall))),
                        radio: self.prefs.loud(),
                        lift: self.prefs.caption_lift,
                        look: (self.prefs.bar(Bar::Look), format!("{}%", self.prefs.look_speed)),
                        lever: lever.map(|l| {
                            let size = self.prefs.lever_size;
                            let words = if l.cut { format!("{size}% · 화면에 맞춤") } else { format!("{size}%") };
                            ([self.prefs.bar(Bar::Lever), self.prefs.bar(Bar::LeverPlace)], words)
                        }),
                        pad: pad.as_ref().map(|p| {
                            let size = self.prefs.pad_size;
                            let words = if p.cut { format!("{size}% · 화면에 맞춤") } else { format!("{size}%") };
                            (self.prefs.bar(Bar::Pad), words)
                        }),
                    };
                    Sheet::Settings(&settings)
                }
                Open::Names(names) => {
                    let typed = match self.focus {
                        Some(Focus::Word(word)) => Some((word, lit)),
                        _ => None,
                    };
                    Sheet::Names(NamesSheet { names, typed })
                }
                Open::Help => Sheet::Help { touch: self.space.touch, pull_power: self.prefs.pull_power },
                Open::Trains(t) => {
                    route = &self.catalog.routes[t.pick.route];
                    let way = self.catalog.way(t.pick, t.pick.way);
                    let way = if route.circular() { way.name } else { way.name.trim_end_matches('행').trim_end_matches("순환").to_owned() + " 방면" };
                    train_time = typed(Act::TrainTime, &t.time);
                    let message = match (&t.day, t.rows.is_empty()) {
                        _ if t.failed => Some("시간표를 불러오지 못했습니다. 자유 운행은 할 수 있습니다."),
                        (None, _) => Some("열차를 찾고 있습니다."),
                        (_, true) => Some("이 방향에 해당하는 열차가 없습니다."),
                        _ => None,
                    };
                    table = (way, message);
                    let t = Table {
                        station: &route.stops[t.pick.stop].name,
                        way: &table.0,
                        holiday: t.holiday,
                        kind: t.kind.name(),
                        time: &train_time,
                        typed: part(Act::TrainTime),
                        other: match &*route.code {
                            "K5" => Some("마천 지선"),
                            "K5M" => Some("하남 본선"),
                            _ => None,
                        },
                        chart,
                        rows: &t.rows,
                        active: t.active,
                        over: t.over,
                        message: table.1,
                        touch: self.space.touch,
                        scroll: offset(Act::Trains),
                    };
                    sheet::sheet(&mut ui, &Sheet::Timetable(&t), &self.space, offset(Act::Sheet));
                    Sheet::Help { touch: false, pull_power: false }
                }
            };
            if !matches!(open, Open::Trains(_)) {
                sheet::sheet(&mut ui, &sheet, &self.space, offset(Act::Sheet));
            }
        }
        if let Some((text, _)) = &self.toast {
            let controls = self.screen == Screen::Trip && self.small.is_some();
            sheet::toast(&mut ui, text, width, controls.then_some(message_top));
        }
        if let Some(l) = &self.list {
            // The field is where the last frame had it.
            let popup = Popup { field: l.choice, names: &l.names, closed: &l.closed, at: l.at, scroll: l.scroll, touch: self.space.touch };
            popup.show(&mut ui, &self.tree, (width, height));
        }
        if let Some((act, since, [x, y])) = self.rest.filter(|_| self.held.is_empty() && !self.space.touch)
            && self.now - since >= TIP_AFTER
            && let Some(text) = act.tip(self.prefs.pull_power)
        {
            sheet::tip(&mut ui, text, x, y, (width, height));
        }
        if let Some(bar) = bar {
            ui.add(bar, |_| ());
        }
        if let Some(l) = lever.filter(|_| self.now < self.lever_sample && self.open.is_some()) {
            sheet::lever(&mut ui, &l);
        }
        if let Some(p) = pad.filter(|_| self.now < self.pad_sample && self.open.is_some()) {
            sheet::pad(&mut ui, &p);
        }
        let mut tree = ui.tree;
        self.hands.tint(&mut tree);
        tree.place(width, height);
        if let Some(words) = spoken {
            let mut others: Vec<_> = self.small.iter().flat_map(|s| s.hud.taken()).map(|a| [a.x, a.y, a.w, a.h]).collect();
            if message > 0. {
                others.push([0., 0., width, message]);
            }
            desk::raise(&mut tree, &words, self.prefs.caption_lift, &others, self.space.insets[0].max(6.));
        }
        if let Some((list, row)) = center {
            desk::bring_to_middle(&mut tree, list, row);
        }
        // A list which is drawn beyond its end.
        if let Some(m) = &self.pan {
            let over = self.whole(m.pan.at()) - m.shown;
            if over != 0. && let Some(n) = tree.nodes.iter_mut().find(|n| n.action == Some(m.list) && n.style.overflow == Overflow::Scroll) {
                n.over = over;
                tree.settle();
            }
        }
        // Offsets which went too far come back.
        for n in &tree.nodes {
            if let Some(act) = n.action.filter(|_| n.style.overflow == Overflow::Scroll) {
                match self.scrolls.get_mut(&act) {
                    Some(v) => *v = n.scroll,
                    None if n.scroll != 0. && act != Act::Options => {
                        self.scrolls.insert(act, n.scroll);
                    }
                    None => (),
                }
            }
        }
        for list in [Act::Stops, Act::Board] {
            if !tree.nodes.iter().any(|n| n.action == Some(list)) {
                self.scrolls.remove(&list);
            }
        }
        self.tree = tree;
    }
    fn light(&self) -> usize {
        if !self.prefs.time.is_empty() {
            return MANUAL;
        }
        LIGHTS.iter().position(|l| l.0 == self.prefs.light).unwrap_or(0)
    }

    /// The time of day now.
    fn today(&self) -> String {
        crate::touch::reading::clock(self.clock)[..5].to_owned()
    }
    /// The next event of a finger is of this time, on the clock of the frames.
    /// Without it they are of the last frame, which may be long ago when the
    /// picture stood still.
    pub fn moment(&mut self, ms: f64) {
        self.moment = Some(ms);
    }

    // Input.

    /// Returns whether the interface uses the event. All others belong to
    /// the scene.
    pub fn event(&mut self, e: Event) -> bool {
        self.forget_letters();
        match e {
            Event::Point { phase, id, x, y, touch } => self.point(phase, id, x, y, touch),
            Event::Leave => {
                (self.hands.over, self.rest, self.mouse) = (None, None, None);
                false
            }
            Event::Wheel { x, y, dx, dy } => self.wheel(x, y, dx, dy),
            Event::Key(key) => {
                self.key_used();
                self.key(key)
            }
            Event::Text(text) => self.typed(|l| l.insert(&text), |c| c.insert(&text)) || self.look_up(&text),
            Event::Edit(edit) => self.typed(|l| match edit {
                Edit::All => l.mark_all(),
                Edit::Cut => _ = l.erase(),
                Edit::Go(back, reach, act) => l.go(back, reach, act),
            }, |_| ()),
            Event::Compose(text) => self.typed(|l| l.compose(&text), |_| ()),
            Event::Replace(text) => {
                let value = text.clone();
                self.typed(|l| l.replace(&text), |c| {
                    if valid_time(&value) {
                        *c = Clock::new(&value, c.part);
                    }
                })
            }
            Event::Blur => {
                self.blur();
                self.release();
                if let Some(small) = &mut self.small {
                    small.hud.halt();
                }
                (self.hands.over, self.mouse) = (None, None);
                false
            }
        }
    }
    /// The letters typed at a list are gone once the keyboard is elsewhere.
    fn forget_letters(&mut self) {
        let here = |c| self.focus.is_none() && self.ring == Some(Act::Choose(c));
        if self.ahead.as_ref().is_some_and(|a| !here(a.0)) {
            self.ahead = None;
        }
    }
    fn typed(&mut self, line: impl FnOnce(&mut Line), clock: impl FnOnce(&mut Clock)) -> bool {
        self.blink = self.now;
        match &mut self.focus {
            Some(Focus::Query | Focus::Word(_)) => {
                self.write(line);
                true
            }
            Some(Focus::Clock(act, c)) => {
                let before = *c;
                clock(c);
                let (act, c) = (*act, *c);
                if c.shown() != before.shown() {
                    self.retime(act, c);
                }
                // The last digit of a part goes on to the next.
                if c.part != before.part {
                    self.bring_part(act);
                }
                true
            }
            None => false,
        }
    }
    /// The second click marks a word, the third one everything.
    fn clicked(&mut self, x: f32, word: usize) {
        let (then, n, at) = self.clicks;
        let n = if self.now - then < 500. && (x - at).abs() < 4. { n + 1 } else { 1 };
        self.clicks = (self.now, n, x);
        if let Some(line) = self.line_mut() {
            match n {
                2 => line.mark_word(word),
                3 => line.mark_all(),
                _ => (),
            }
        }
    }
    /// With the shift key a click marks the text up to it.
    pub fn shift(&mut self, held: bool) {
        self.shift = held;
    }
    /// The marked text of the field, for the clipboard.
    pub fn marked(&self) -> Option<String> {
        self.line()?.marked_text()
    }
    fn blur(&mut self) {
        if let Some(line) = self.line_mut() {
            line.settle();
        }
        let word = matches!(self.focus, Some(Focus::Word(_)));
        self.focus = None;
        // What counts now, in case the line was left empty.
        if let Some(Open::Names(sheet)) = self.open.as_mut().filter(|_| word) {
            let names = sheet.names.clone();
            sheet.show(names, None);
        }
    }
    /// A field of time was changed with the keyboard.
    fn retime(&mut self, act: Act, c: Clock) {
        let time = c.time();
        if let (Act::SceneTime, Some(Open::Settings(scenery))) = (act, &mut self.open) {
            scenery.time = c.shown();
            if !time.is_empty() {
                scenery.light = MANUAL;
            }
        }
        match act {
            Act::TrainTime => self.set_time(act, c.shown()),
            // Without a time, the trip begins now.
            Act::StartTime if time.is_empty() => {
                let now = self.today();
                self.focus = Some(Focus::Clock(act, Clock::new(&now, c.part)));
                self.set_time(act, time);
            }
            _ if time.is_empty() => (),
            _ => self.set_time(act, time),
        }
    }
    fn set_time(&mut self, act: Act, time: String) {
        if act == Act::TrainTime {
            if let Some(Open::Trains(t)) = &mut self.open
                && t.time != time
            {
                t.time = time;
                t.refresh(&self.catalog);
                self.new_rows();
                self.scrolls.remove(&Act::Trains);
            }
        } else if self.prefs.time != time {
            (self.prefs.time, self.prefs.light) = (time, "real".into());
            self.requests.push(if act == Act::StartTime { Request::StartTime } else { Request::Prefs });
        }
    }
    fn at(&self, x: f32, y: f32) -> Option<(Act, bool, usize)> {
        let i = self.painter.hit(&self.tree, x, y)?;
        let n = &self.tree.nodes[i];
        n.action.map(|a| (a, n.enabled, i))
    }
    /// A finger next to the small cross of a sheet means it. Browsers on
    /// touch screens look around a finger for something to press, too.
    fn beside_close(&self, x: f32, y: f32) -> bool {
        self.place(Act::CloseSheet).is_some_and(|i| {
            let [l, t, w, h] = self.tree.nodes[i].area();
            (x - l - w / 2.).abs() <= 22_f32.max(w / 2.) && (y - t - h / 2.).abs() <= 22_f32.max(h / 2.)
        })
    }
    /// Whether the map of the start screen is under a point.
    pub fn map_at(&self, x: f32, y: f32) -> bool {
        self.at(x, y).is_some_and(|u| matches!(u.0, Act::Plan | Act::Traffic(Traffic::Canvas)))
    }
    /// Lists under a point, the nearest first.
    fn lists(&self, x: f32, y: f32) -> Vec<Act> {
        let Some(mut i) = self.painter.hit(&self.tree, x, y) else { return Vec::new() };
        let mut lists = Vec::new();
        loop {
            let n = &self.tree.nodes[i];
            lists.extend(n.action.filter(|_| n.style.overflow == Overflow::Scroll));
            if i == 0 {
                return lists;
            }
            i = n.parent;
        }
    }
    /// The nearest list under a point which can move that way.
    fn scroller(&self, x: f32, y: f32, dy: f32) -> Option<Act> {
        self.lists(x, y).into_iter().find(|&l| self.room(l).is_some_and(|(at, room)| if dy > 0. { room.range - at } else { at } > 0.5))
    }
    /// The same for a finger, which can also pull a list beyond its end.
    fn pannable(&self, x: f32, y: f32, dy: f32) -> Option<Act> {
        self.scroller(x, y, dy).or_else(|| self.lists(x, y).into_iter().find(|&l| self.room(l).is_some_and(|r| r.1.range > 0.5)))
    }
    fn scroll(&mut self, act: Act, by: f32) {
        if let Some(l) = self.list.as_mut().filter(|_| act == Act::Options) {
            l.scroll += by;
        } else {
            let now = self.tree.nodes.iter().find(|n| n.action == Some(act)).map_or(0., |n| n.scroll);
            *self.scrolls.entry(act).or_insert(now) = (now + by).max(0.);
        }
    }
    /// Offset of a list, and how far it could go.
    fn room(&self, list: Act) -> Option<(f32, Room)> {
        let n = self.tree.nodes.iter().find(|n| n.action == Some(list) && n.style.overflow == Overflow::Scroll)?;
        let b = n.layout.border;
        // The last frame does not know what has moved it since.
        let at = match &self.list {
            Some(l) if list == Act::Options => l.scroll,
            _ => self.scrolls.get(&list).copied().unwrap_or(n.scroll),
        };
        Some((at, Room { range: n.scroll_range(self.tree.grid), tall: n.size().1 - b.top - b.bottom }))
    }
    /// A finger takes a list, wherever that is on its way.
    fn take(&mut self, list: Act) {
        let Some((at, room)) = self.room(list) else { return };
        match self.pan.as_mut().filter(|m| m.list == list && (m.shown - at).abs() <= 0.01) {
            Some(m) if m.pan.held() => (),
            Some(m) => m.pan.catch(room),
            None => self.pan = Some(Moving { list, pan: Pan::hold(at, room), shown: at }),
        }
    }
    /// Change the list which moves, and show it there. It stays as it is when
    /// something else has moved it meanwhile.
    fn pan(&mut self, change: impl FnOnce(&mut Pan, Room) -> bool) {
        let Some(mut m) = self.pan.take() else { return };
        let Some((at, room)) = self.room(m.list) else { return };
        if (at - m.shown).abs() > 0.01 {
            return;
        }
        let goes_on = change(&mut m.pan, room);
        m.shown = room.end(self.whole(m.pan.at()));
        match self.list.as_mut().filter(|_| m.list == Act::Options) {
            Some(l) => l.scroll = m.shown,
            None => _ = self.scrolls.insert(m.list, m.shown),
        }
        self.pan = Some(m).filter(|_| goes_on);
    }
    /// The bar of the list which moves or has just done so, where the last
    /// frame had that list.
    fn scroll_bar(&mut self) -> Option<Style> {
        let (list, since) = self.bar?;
        let shows = pan::bar_fades(self.now - since);
        let n = self.tree.nodes.iter().find(|n| n.action == Some(list) && n.style.overflow == Overflow::Scroll);
        let Some((n, (at, room))) = n.zip(self.room(list)).filter(|_| shows > 0.) else {
            self.bar = None;
            return None;
        };
        let ([x, y, w, _], edge) = (n.area(), n.layout.border);
        let [top, long] = pan::bar(self.pan.as_ref().map_or(at, |m| m.pan.at()), room);
        let style = BLOCK.width(pan::BAR).height(long).round(pan::BAR / 2.).fill(pan::BAR_SHADE);
        let place = [Px(y + edge.top + top), Auto, Auto, Px(x + w - edge.right - 2. * pan::BAR)];
        (room.range > 0.).then(|| Style { z: 100, opacity: shows, ..style.absolute_at(place) })
    }
    /// Lists stop at pixels.
    fn whole(&self, y: f32) -> f32 {
        (y * self.window.scale).round() / self.window.scale
    }
    fn wheel(&mut self, x: f32, y: f32, dx: f32, dy: f32) -> bool {
        let Some((act, _, i)) = self.at(x, y) else { return false };
        if act == Act::Traffic(Traffic::Canvas) {
            let [l, t, ..] = self.tree.nodes[i].area();
            if let Some(Open::TrainMap(board)) = &mut self.open {
                board.zoom(f64::from(-dy * 0.002).exp(), [(x - l).into(), (y - t).into()]);
            }
            return true;
        }
        if act == Act::Plan {
            let [l, t, ..] = self.place;
            // A browser tells the place of the wheel in whole points.
            self.map.scale_at(f64::from(-dy * 0.002).exp(), f64::from((x - l).round()), f64::from((y - t).round()));
            self.map_moved = self.now;
            return true;
        }
        let _ = dx;
        if let Some(list) = self.scroller(x, y, dy) {
            self.unpointed = false;
            self.scroll(list, dy);
        }
        // The camera has the wheel only where the scene itself is.
        true
    }

    fn point(&mut self, phase: Phase, id: u64, x: f32, y: f32, touch: bool) -> bool {
        let now = self.now;
        let time = self.moment.take().unwrap_or(now);
        let mouse = (!touch && phase != Phase::Cancel).then_some([x, y]);
        self.unpointed &= mouse.is_none() || mouse == self.mouse;
        self.mouse = mouse;
        // A finger which went down on a menu stays there.
        let held = self.held.iter().any(|f| f.id == id);
        if let Some((hud, trip)) = self.controls().filter(|_| !held) {
            let kind = match phase {
                Phase::Down => touch::Kind::Down,
                Phase::Move => touch::Kind::Move,
                Phase::Up => touch::Kind::Up,
                Phase::Cancel => touch::Kind::Cancel,
            };
            let used = hud.pointer(&touch::Pointer { kind, id, x, y, time }, trip);
            let under = hud.at(x, y);
            let over = under.is_some_and(|s| s.enabled && s.part != touch::Part::Panel);
            // A mouse is above them without a button, too.
            let used = used || !touch && phase == Phase::Move && under.is_some();
            let commands = std::mem::take(&mut hud.commands);
            self.over_controls = over && !touch;
            self.requests.extend(commands.into_iter().map(Request::Touch));
            return used;
        }
        self.over_controls = false;
        let under = self.at(x, y);
        let act = under.filter(|u| u.1).map(|u| u.0);
        let beside = touch && self.list.is_none() && act.is_none_or(Act::silent) && self.beside_close(x, y);
        let act = if beside { Some(Act::CloseSheet) } else { act };
        match phase {
            Phase::Down => {
                // Menus of the trip lie over the controls for fingers, sheets
                // beside them.
                if self.screen == Screen::Trip && self.open.is_none() && !matches!(act, Some(Act::Branch(_)))
                    && let Some(small) = &mut self.small
                {
                    small.hud.touched(now);
                }
                (self.rest, self.keyed) = (None, false);
                if self.list.is_none() {
                    let before = self.ring;
                    self.touch_ring(under, [x, y], touch);
                    if let (Some(Act::Train(i)), Some(Open::Trains(t))) = (self.ring, &mut self.open)
                        && !touch
                        && before != self.ring
                    {
                        t.mark(i.into(), false);
                    }
                }
                self.hands.over = act;
                self.held.retain(|f| f.id != id);
                if self.focus.is_some() && !matches!(act, Some(Act::Query | Act::Word(_) | Act::StartTime | Act::TrainTime | Act::SceneTime)) {
                    self.blur();
                }
                let Some((any, ..)) = under else { return false };
                // Two fingers on the map never pick a station, even if one
                // is let go at once. It does not know a third one.
                let others = self.held.iter_mut().filter(|f| matches!(f.act, Some(Act::Plan | Act::Traffic(Traffic::Canvas)))).map(|f| f.way = f32::INFINITY).count();
                let (act, way) = match act {
                    Some(Act::Plan | Act::Traffic(Traffic::Canvas)) if others > 1 => (None, 0.),
                    Some(Act::Plan | Act::Traffic(Traffic::Canvas)) if others == 1 => (act, f32::INFINITY),
                    _ => (act, 0.),
                };
                // Touching a list which moves stops it and presses nothing.
                let stops = touch && self.pan.as_ref().is_some_and(|m| self.lists(x, y).contains(&m.list));
                if let Some(list) = self.pan.as_ref().map(|m| m.list).filter(|_| stops) {
                    self.take(list);
                }
                self.held.push(Finger { id, act, x, y, way, touch, from: [x, y], far: stops, slides: !touch, holds: stops, pulls: false, trace: Trace::new(time, y) });
                self.hands.held = act.filter(|_| !stops);
                match act {
                    // The knob follows the pointer once that moves.
                    Some(Act::Slide(b)) if touch || self.on_knob(b, x, y) => (),
                    Some(Act::Slide(b)) => self.slide(b, x),
                    Some(Act::Query | Act::Word(_)) => self.focus_on(any, [x, y], false),
                    Some(time @ (Act::StartTime | Act::TrainTime | Act::SceneTime)) => {
                        let beside = !touch && self.place(time).is_some_and(|i| crate::core::write::time_part(&self.tree, i, &self.shown_time(time), [x, y]).is_none());
                        self.focus_on(any, [x, y], false);
                        // A browser hands the keyboard to a part when the click
                        // was beside them, and only then shows all of it.
                        if beside {
                            self.bring_part(time);
                        }
                    }
                    Some(a) if self.screen == Screen::Trip && self.open.is_none() => self.requests.push(Request::Press(a)),
                    _ => (),
                }
                true
            }
            Phase::Move => {
                let Some(i) = self.held.iter().position(|f| f.id == id) else {
                    if !touch {
                        self.hands.over = act;
                        if let (Some(Act::Option(i)), Some(l)) = (act, &mut self.list) {
                            l.at = i.into();
                        }
                        if !self.unpointed {
                            self.enter(act);
                        }
                        let same = self.rest.filter(|r| Some(r.0) == act);
                        self.rest = act.map(|a| same.map_or((a, self.now, [x, y]), |r| (a, r.1, if self.now - r.1 < TIP_AFTER { [x, y] } else { r.2 })));
                    }
                    return under.is_some();
                };
                self.hands.over = act;
                let (dx, dy) = (x - self.held[i].x, y - self.held[i].y);
                let f = &mut self.held[i];
                (f.x, f.y) = (x, y);
                f.way += dx.hypot(dy);
                f.trace.add(time, y);
                match f.act {
                    Some(Act::Slide(b)) if f.slides => self.slide(b, x),
                    Some(line @ (Act::Query | Act::Word(_))) if !f.touch && self.clicks.1 < 2 => self.focus_on(line, [x, y], true),
                    Some(Act::Plan | Act::Traffic(Traffic::Canvas)) => self.drag_map(i, dx, dy),
                    _ if f.touch && f.pulls => self.pan(|pan, room| {
                        pan.drag(-dy, room);
                        true
                    }),
                    _ if f.touch => {
                        let (across, along) = (x - f.from[0], y - f.from[1]);
                        if let Some(Act::Slide(b)) = f.act.filter(|_| !f.far && across.abs() >= 6. && across.abs() > along.abs()) {
                            f.slides = true;
                            self.slide(b, x);
                            return true;
                        }
                        f.far |= across.hypot(along) >= WANDER;
                        if let Some(by) = pulls(across, along)
                            && let Some(list) = self.pannable(x, y, -along)
                        {
                            self.take(list);
                            self.pan(|pan, room| {
                                pan.drag(-by, room);
                                true
                            });
                            self.held[i].far = true;
                            self.held.iter_mut().for_each(|f| (f.holds, f.pulls) = (f.id == id, f.id == id));
                        }
                        if self.held[i].far {
                            self.hands.held = None;
                        }
                    }
                    _ => (),
                }
                true
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.held.iter().position(|f| f.id == id) else { return false };
                let f = self.held.remove(i);
                self.hands.held = None;
                if touch {
                    self.hands.over = None;
                }
                if f.holds {
                    let speed = if phase == Phase::Up && f.pulls { f.trace.speed() } else { 0. };
                    self.pan(|pan, room| {
                        pan.throw(speed, room);
                        true
                    });
                }
                let trip = self.screen == Screen::Trip && self.open.is_none();
                if trip && matches!(f.act, Some(Act::Brake | Act::Power)) {
                    // These hold the pointer, so that it is a click wherever it
                    // is let go.
                    self.ring = None;
                }
                if phase == Phase::Up && !f.far {
                    // A tap beside the knob brings it there.
                    if let Some(Act::Slide(b)) = f.act.filter(|_| !f.slides && (x - f.from[0]).hypot(y - f.from[1]) < 10.)
                        && !self.on_knob(b, f.from[0], f.from[1])
                    {
                        self.slide(b, x);
                    }
                    if f.act == Some(Act::Plan) {
                        self.press_map(&f, x, y);
                    } else if f.act == Some(Act::Traffic(Traffic::Canvas)) {
                        if act == f.act && f.way < if touch { 10. } else { 6. } {
                            self.tap(Act::Traffic(Traffic::Canvas), x, y);
                        }
                    } else if let Some(a) = f.act.filter(|_| f.act == act) {
                        if trip && self.list.is_none() {
                            // The page takes the keyboard from a button which
                            // was clicked, but not if it was only pressed.
                            self.ring = None;
                            self.requests.push(Request::Tap(a));
                        } else {
                            self.tap(a, x, y);
                        }
                    }
                }
                if trip {
                    self.let_go(f.act);
                }
                true
            }
        }
    }
    /// The pointer is over something. A train is chosen when the pointer comes
    /// to it, but not while it stays there. Returns whether it was another one.
    fn enter(&mut self, act: Option<Act>) -> bool {
        if std::mem::replace(&mut self.entered, act) == act {
            return false;
        }
        match (act, &mut self.open, &self.list) {
            (Some(Act::Train(i)), Some(Open::Trains(t)), None) => t.mark(i.into(), false),
            _ => false,
        }
    }
    /// The timetable has other rows. The first one is marked until the mouse
    /// goes to another or the list is scrolled.
    fn new_rows(&mut self) {
        (self.entered, self.unpointed) = (None, true);
    }
    /// What the last frame has moved under the pointer of a mouse is under it
    /// as well as if the pointer had come there.
    fn follow_mouse(&mut self) -> bool {
        let Some([x, y]) = self.mouse.filter(|_| self.controls().is_none()) else { return false };
        let act = self.at(x, y).filter(|u| u.1).map(|u| u.0);
        self.hands.over = act;
        !self.unpointed && self.enter(act)
    }
    fn drag_map(&mut self, i: usize, dx: f32, dy: f32) {
        self.map_moved = self.now;
        let traffic = self.held[i].act == Some(Act::Traffic(Traffic::Canvas));
        let [l, t, ..] = if traffic {
            let Some(at) = self.place(Act::Traffic(Traffic::Canvas)) else { return };
            self.tree.nodes[at].area()
        } else { self.place };
        let f = (self.held[i].x, self.held[i].y);
        let other = self.held.iter().enumerate().find(|(k, o)| *k != i && o.act == self.held[i].act).map(|(_, o)| (o.x, o.y));
        let share = if other.is_some() { 2. } else { 1. };
        // Pan by the movement of the midpoint, then scale around its new
        // position.
        let (u, v) = (f64::from(dx / share), f64::from(dy / share));
        if let Some(Open::TrainMap(board)) = &mut self.open {
            board.pan(u, v);
        } else {
            self.map.pan(u, v);
        }
        if let Some(o) = other {
            let before = (f.0 - dx - o.0).hypot(f.1 - dy - o.1);
            let after = (f.0 - o.0).hypot(f.1 - o.1);
            if before > 0. && after > 0. {
                let middle = ((f.0 + o.0) / 2. - l, (f.1 + o.1) / 2. - t);
                if let Some(Open::TrainMap(board)) = &mut self.open {
                    board.zoom(f64::from(after / before), [middle.0.into(), middle.1.into()]);
                } else {
                    self.map.scale_at(f64::from(after / before), middle.0.into(), middle.1.into());
                }
            }
            // Two fingers never pick a station.
            self.held.iter_mut().for_each(|f| f.way = f32::INFINITY);
        }
    }
    fn press_map(&mut self, f: &Finger, x: f32, y: f32) {
        let [l, t, ..] = self.place;
        if f.way < if f.touch { 10. } else { 6. }
            && let Some(hit) = self.map.at(f64::from(x - l), f64::from(y - t), f.touch)
        {
            self.choose(self.catalog.jump(self.pick, hit.route, hit.stop), true);
        }
    }
    /// `drag`: the pointer went there with its button down.
    fn focus_on(&mut self, act: Act, [x, y]: [f32; 2], drag: bool) {
        self.blink = self.now;
        let Some(index) = self.place(act) else { return };
        let n = &self.tree.nodes[index];
        let [left, _, wide_field, _] = n.content_area();
        let text = match act {
            Act::Query => Some(Focus::Query),
            Act::Word(word) => Some(Focus::Word(word)),
            _ => None,
        };
        if let Some(text) = text {
            let (x, spec, gap) = (x - n.area()[0] - left, n.style.text.spec(), n.style.text.spacing);
            let drag = drag || self.shift && self.focus == Some(text);
            if self.focus != Some(text) {
                self.blur();
            }
            self.focus = Some(text);
            if let Some(line) = self.line_mut() {
                let shape = crate::canvas::font::shape(&spec, &line.shown());
                let at = |k: usize| shape.pen[k] + gap * k as f32;
                let n = shape.pen.len() - 1;
                // A long text is moved so that its caret is in sight.
                let x = x + (at(line.caret()) + 1. - wide_field).max(0.);
                let word = (0..n).find(|&k| x < at(k + 1)).unwrap_or(n);
                line.place((0..n).find(|&k| x < (at(k) + at(k + 1)) / 2.).unwrap_or(n), drag);
                if !drag {
                    self.clicked(x, word);
                }
            }
            return;
        }
        // Beside its parts a click leaves the one in use, or else takes the
        // first.
        let on = crate::core::write::time_part(&self.tree, index, &self.shown_time(act), [x, y]);
        let part = match (on, self.focus) {
            (Some(0), _) => Part::Noon,
            (Some(1), _) => Part::Hour,
            (Some(_), _) => Part::Minute,
            (None, Some(Focus::Clock(now, c))) if now == act => c.part,
            (None, _) => Part::Noon,
        };
        let time = match (&self.open, act) {
            (Some(Open::Trains(t)), Act::TrainTime) => t.time.clone(),
            (Some(Open::Settings(scenery)), Act::SceneTime) => scenery.time.clone(),
            _ => match self.prefs.fixed_time() {
                Some(t) => t.to_owned(),
                None => self.shown_time(act),
            },
        };
        // Another click on the part in use does not begin a new number, one
        // beside the parts does.
        let clock = match self.focus {
            Some(Focus::Clock(now, c)) if on.is_some() && now == act && c.part == part && c.shown() == time => c,
            _ => Clock::new(&time, part),
        };
        self.focus = Some(Focus::Clock(act, clock));
    }
    /// What a field of time shows in the last frame.
    fn shown_time(&self, act: Act) -> String {
        let field = self.tree.nodes.iter().find(|n| n.action == Some(act)).map(|n| &n.content);
        match field {
            Some(crate::core::layout::Content::Field(crate::core::Field::Time(t, _))) => t.clone(),
            _ => "12:00".into(),
        }
    }
    fn on_knob(&self, bar: Bar, x: f32, y: f32) -> bool {
        self.place(Act::Slide(bar)).is_some_and(|i| {
            let n = &self.tree.nodes[i];
            let ([l, t, _, h], [left, _, w, _]) = (n.area(), n.content_area());
            let (across, down) = (l + left + (w - 16.) * self.prefs.bar(bar), t + h / 2. - 8.);
            crate::core::paint::under([across, down, 16., 16.], x, y)
        })
    }
    fn slide(&mut self, bar: Bar, x: f32) {
        let Some(n) = self.tree.nodes.iter().find(|n| n.action == Some(Act::Slide(bar))) else { return };
        let [left, _, w, _] = n.content_area();
        let v = (x - n.area()[0] - left - 8.) / (w - 16.);
        self.slide_to(bar, v * 100.);
    }
    fn slide_to(&mut self, bar: Bar, percent: f32) {
        if self.prefs.slide(bar, percent) {
            self.requests.push(Request::Prefs);
            match bar {
                Bar::Captions => self.sample = self.now + 2500.,
                // Together they would hide the bars.
                Bar::Lever | Bar::LeverPlace => (self.lever_sample, self.pad_sample) = (self.now + 2500., 0.),
                Bar::Pad => (self.pad_sample, self.lever_sample) = (self.now + 2500., 0.),
                _ => (),
            }
        }
    }

    fn key(&mut self, key: Key) -> bool {
        if key == Key::Escape && let Some(Open::TrainMap(board)) = &mut self.open && board.back() {
            self.scrolls.remove(&Act::Traffic(Traffic::Picker));
            self.pan = None;
            return true;
        }
        if let Some(l) = &mut self.list {
            match key {
                Key::Escape | Key::Tab | Key::BackTab => self.list = None,
                Key::Enter | Key::Space => {
                    let at = l.at;
                    self.pick_from_list(at);
                }
                Key::Up | Key::Down => {
                    let n = l.names.len();
                    let open = |i: &usize| !l.closed.get(*i).copied().unwrap_or(false);
                    let next = if key == Key::Down { (l.at + 1..n).find(open) } else { (0..l.at).rev().find(open) };
                    let at = next.unwrap_or(l.at);
                    self.mark_entry(at);
                }
                _ => (),
            }
            return true;
        }
        let (mut changed, mut moved) = (false, false);
        let known = match &mut self.focus {
            Some(Focus::Query | Focus::Word(_)) => self.write(|line| line.key(key)).unwrap_or(false),
            Some(Focus::Clock(_, c)) => {
                let before = *c;
                let known = c.key(key);
                (changed, moved) = (c.shown() != before.shown(), c.part != before.part);
                known
            }
            None => false,
        };
        self.blink = self.now;
        if known {
            if let Some(Focus::Clock(act, c)) = self.focus {
                if changed {
                    self.retime(act, c);
                }
                if moved {
                    self.bring_part(act);
                }
            }
            return true;
        }
        if let Some(act) = self.ring.filter(|_| self.focus.is_none())
            && self.ring_key(act, key)
        {
            return true;
        }
        match (key, &mut self.open) {
            (Key::Escape, Some(_)) => self.shut(),
            (Key::Tab | Key::BackTab, _) => self.move_ring(key == Key::BackTab),
            // A character for the field.
            (Key::Space, _) if matches!(self.focus, Some(Focus::Query | Focus::Word(_))) => return false,
            // Fields keep the keyboard.
            (Key::Enter, _) if self.focus.is_some() => (),
            _ => return self.scroll_key(key) || self.open.is_some(),
        }
        true
    }
    /// What a key does to the control with the ring, as in a browser.
    fn ring_key(&mut self, act: Act, key: Key) -> bool {
        let press = match act {
            Act::Slide(bar) => {
                let v = (self.prefs.bar(bar) * 100.).round();
                let v = match key {
                    Key::Right | Key::Up => v + 1.,
                    Key::Left | Key::Down => v - 1.,
                    Key::PageUp => v + 10.,
                    Key::PageDown => v - 10.,
                    Key::Home => 0.,
                    Key::End => 100.,
                    _ => return false,
                };
                self.slide_to(bar, v);
                return true;
            }
            Act::Choose(c) if key == Key::Space => !self.ahead.as_ref().is_some_and(|(at, a)| *at == c && a.busy(self.now)),
            Act::Choose(_) => matches!(key, Key::Up | Key::Down),
            Act::Toggle(_) => key == Key::Space,
            Act::Credit | Act::Sources | Act::Privacy | Act::Report(_) => key == Key::Enter,
            _ => matches!(key, Key::Enter | Key::Space),
        };
        if press && self.screen == Screen::Trip && self.open.is_none() {
            // The page takes the ring from a button which was pressed.
            self.ring = None;
            if self.bare {
                self.from = Some(RETURN);
            }
            self.pressed = renews(act);
            self.requests.extend([Request::Press(act), Request::Tap(act), Request::Release(act)]);
        } else if press {
            self.tap(act, 0., 0.);
        }
        press
    }
    /// A control was pressed with the mouse or a finger. The buttons of a
    /// trip do not keep the keyboard.
    fn touch_ring(&mut self, under: Option<(Act, bool, usize)>, at: [f32; 2], touch: bool) {
        let list = self.reachable();
        let trip = self.screen == Screen::Trip && self.open.is_none();
        let before = (self.ring, self.twin);
        // The name beside a switch takes the keyboard to it by a whole click
        // only, see `tap`.
        let name = under.is_some_and(|u| matches!(u.0, Act::Toggle(_)) && !self.on_switch(u.2, at));
        self.ring = under.filter(|u| u.1 && !name && !(trip && touch) && !field(u.0) && list.iter().any(|r| r.1 == u.0)).map(|u| u.0);
        if self.open.is_some() && self.ring.is_none() {
            // The sheet itself has the keyboard, whatever was clicked in it.
            (self.unseen, self.from, self.twin, self.pressed) = (true, None, 0, false);
            return;
        }
        // Or else the last one before that place.
        let spot = under.map(|u| self.deepest(u.2, at));
        self.clicked = spot.and_then(|i| self.list_around(i));
        self.from = spot.and_then(|i| list.iter().rfind(|r| r.0 <= self.order(i))).map(|r| (r.1, r.2));
        self.twin = self.from.map_or(0, |f| f.1);
        // One which has the ring already keeps showing it.
        self.unseen = self.unseen || self.ring.is_none() || before != (self.ring, self.twin);
        // Behind that one, if it is not itself which was clicked.
        let beside = self.from.is_some_and(|f| under.is_some_and(|u| u.0 != f.0));
        // Nor if it was the text in it. The pictures do not take the pointer in
        // the page.
        // Text is hit by the middle of the pointer, which is one point wide,
        // unlike the boxes around it.
        let middle = |i: usize| {
            let n = &self.tree.nodes[i];
            let beside = matches!(n.content, Content::Text(..)) && !n.on_letters(at[0] + 0.5, at[1] + 0.5, self.tree.grid);
            if beside { n.parent } else { i }
        };
        let inside = spot.map(middle).zip(under).is_some_and(|(i, u)| i != u.2 && !matches!(self.tree.nodes[i].content, Content::Picture(_)));
        self.pressed = beside || trip && (inside || self.from.is_some_and(|f| renews(f.0)));
        if trip && self.bare {
            self.from = self.from.map(|_| RETURN);
            self.pressed = false;
        }
    }
    /// Whether a point is on the switch at the end of its row.
    fn on_switch(&self, row: usize, [x, y]: [f32; 2]) -> bool {
        self.tree.nodes[row].children.last().is_some_and(|&c| {
            crate::core::paint::under(self.tree.nodes[c].area(), x, y)
        })
    }
    /// The action of the list which contains a node.
    fn list_around(&self, mut i: usize) -> Option<Act> {
        loop {
            let n = &self.tree.nodes[i];
            if n.style.overflow == Overflow::Scroll || i == 0 {
                return n.action;
            }
            i = n.parent;
        }
    }
    /// A menu lies over the instruments, and the keys for pages scroll it.
    pub fn pages(&self) -> bool {
        self.screen == Screen::Trip && self.layered
    }
    /// The innermost box under a point which is in the box `i`.
    fn deepest(&self, mut i: usize, [x, y]: [f32; 2]) -> usize {
        loop {
            let here = |&&c: &&usize| crate::core::paint::under(self.tree.nodes[c].area(), x, y);
            match self.tree.nodes[i].children.iter().rev().find(here) {
                Some(&c) => i = c,
                None => return i,
            }
        }
    }
    /// What has the keyboard, for comparisons: its name, and whether that is
    /// shown.
    pub fn ringed(&self) -> Option<(String, bool)> {
        let act = match self.focus {
            Some(focus) => focus.act(),
            None => self.ring?,
        };
        // A row which has left the window keeps the keyboard, but not its node.
        let name = match self.place(act) {
            Some(at) => self.label(act, at),
            None => row_of(act).map(|_| String::new())?,
        };
        Some((name, self.focus.is_some() || !self.unseen))
    }
    /// The number of the row which has the keyboard, for comparisons.
    pub fn ringed_row(&self) -> Option<usize> {
        self.ring.filter(|_| self.focus.is_none()).and_then(row_of)
    }
    /// A train of the timetable is chosen.
    pub fn booked(&self) -> bool {
        self.booking.is_some()
    }
    /// The car of line 1, and in the timetable the day and the kind of
    /// trains, for comparisons.
    pub fn chosen(&self) -> (usize, Option<[usize; 2]>) {
        (self.car, match &self.open {
            Some(Open::Trains(t)) => Some([t.holiday.into(), t.kind as usize]),
            _ => None,
        })
    }
    /// The marked row of the timetable and the time at the left edge of its
    /// diagram, for comparisons.
    pub fn marked_train(&self) -> Option<(usize, f64)> {
        let Some(Open::Trains(t)) = &self.open else { return None };
        t.marked()
    }
    /// Its number in the timetable.
    pub fn train(&self) -> Option<&str> {
        self.booking.as_ref().map(|b| b.day.runs[b.run].number.as_str())
    }
    /// The choice of the time of day and the time in the settings, for
    /// comparisons. The time is empty while a part of it is blank.
    pub fn scenery(&self) -> Option<(usize, String)> {
        match &self.open {
            Some(Open::Settings(s)) => Some((s.light, Clock::new(&s.time, Part::Noon).time())),
            _ => None,
        }
    }
    /// The middle of the map and its scale, for comparisons.
    pub fn map_look(&self) -> [f64; 3] {
        let [x, y] = self.map.center();
        [x, y, self.map.zoom()]
    }
    /// How far the lists which can move have moved, for comparisons.
    pub fn scrolled(&self) -> Vec<f32> {
        // Not those which lie behind a sheet.
        let from = self.tree.nodes.iter().rposition(|n| n.action == Some(Act::Around)).unwrap_or(0);
        let lists = self.tree.nodes.iter().skip(from).filter(|n| n.style.overflow == Overflow::Scroll);
        lists.filter(|n| n.scroll_range(self.tree.grid) > 1.).map(|n| n.scroll).collect()
    }
    /// The trip which the start screen offers to go on with, for comparisons.
    pub fn offered(&self) -> Option<&str> {
        self.saved.as_ref().filter(|_| !self.waiting).map(|s| s.place.as_str())
    }
    /// The name of the open sheet, for comparisons.
    pub fn sheet_name(&self) -> &'static str {
        match self.open {
            None => "",
            Some(Open::Search { .. }) => "역 검색",
            Some(Open::Stations(_)) => "역으로 이동",
            Some(Open::Settings(_)) => "환경 설정",
            Some(Open::Names(_)) => "이름과 마크",
            Some(Open::Help) => "조작 방법",
            Some(Open::Trains(_)) => "열차 시간표",
            Some(Open::TrainMap(_)) => "열차 위치",
        }
    }

    /// Scroll the lists around a control until it can be seen.
    fn reveal(&mut self, act: Act) {
        if let Some(i) = self.tree.nodes.iter().position(|n| n.action == Some(act)) {
            // Above the keyboard there is so little room that the button at
            // the lower end would hide the field.
            self.reveal_node(i, self.space.keyboard > 0.);
        }
    }
    /// The list around a control whose lower end is hidden, and how far it
    /// can go to show it.
    fn covered(&self, act: Act) -> Option<(Act, f32)> {
        let i = self.place(act)?;
        let [_, y, _, h] = self.tree.nodes[i].area();
        let hidden = y + h - self.low(i);
        let list = self.around(i)?;
        let (at, room) = self.room(list)?;
        (hidden > 0.5 && room.range - at > 0.5).then(|| (list, (hidden + 8.).min(room.range - at)))
    }
    /// `clear`: also of the buttons which stay at the lower end.
    fn reveal_node(&mut self, i: usize, clear: bool) {
        let [_, y, _, h] = self.tree.nodes[i].area();
        let mut at = i;
        while at != 0 {
            at = self.tree.nodes[at].parent;
            let n = &self.tree.nodes[at];
            if let Some(list) = n.action.filter(|_| n.style.overflow == Overflow::Scroll) {
                let [_, top, _, tall] = n.area();
                let foot = self.foot(at, i).filter(|_| clear);
                let tall = tall - foot.map_or(0., |f| (top + tall - self.tree.nodes[f].area()[1]).max(0.) + 8.);
                let by = if y < top { y - top } else { (y + h - top - tall).clamp(0., (y - top).max(0.)) };
                if by != 0. {
                    self.scroll(list, by);
                }
            }
        }
    }
    /// How far a field of the start screen has to move up from its own place
    /// to lie above the keyboard.
    fn hidden_part(&self, act: Act) -> f32 {
        let Some(n) = self.tree.nodes.iter().find(|n| n.action == Some(act)).filter(|_| self.space.keyboard > 0.) else { return 0. };
        let [_, y, _, h] = n.area();
        (y + self.lift + h + 12. + self.space.keyboard - self.space.height).max(0.).ceil()
    }
    /// The control from which the Tab key goes on, and its number.
    fn start_of_tab(&self) -> Option<(Act, usize)> {
        self.ring.map(|act| (act, self.twin)).or(self.from)
    }
    /// That control is shown, also if it cannot be used.
    fn there(&self, control: (Act, usize)) -> bool {
        self.node_of(control).is_some()
    }
    fn node_of(&self, (act, twin): (Act, usize)) -> Option<usize> {
        self.tree.nodes.iter().enumerate().filter(|n| n.1.action == Some(act)).nth(twin).map(|n| n.0)
    }
    fn place(&self, act: Act) -> Option<usize> {
        self.tree.nodes.iter().position(|n| n.action == Some(act))
    }
    /// On to the next control or back to the one before, in reading order,
    /// and round again. The parts of a time are stops of their own.
    fn move_ring(&mut self, back: bool) {
        if let Some(Focus::Clock(act, c)) = &mut self.focus
            && c.part != if back { Part::Noon } else { Part::Minute }
        {
            c.key(if back { Key::Left } else { Key::Right });
            let act = *act;
            self.bring_part(act);
            return;
        }
        let list = self.reachable();
        let now = match self.focus {
            Some(focus) => Some((focus.act(), 0)),
            None => self.start_of_tab(),
        };
        if let Some(row) = self.next_row(&list, now.map(|f| f.0), back) {
            self.blur();
            self.go_to_row(row);
            return;
        }
        let row = now.and_then(|f| row_of(f.0));
        let gone = now.is_some_and(|f| !self.there(f));
        let pressed = gone || self.pressed && self.ring.is_none() && self.focus.is_none();
        let now = if now == Some(RETURN) {
            let menu = self.place(Act::Shade).map_or(usize::MAX, |i| self.order(i));
            list.iter().rfind(|r| r.0 < menu).map(|r| (r.1, r.2))
        } else if gone {
            self.before
        } else {
            now
        };
        let now = now.and_then(|(act, twin)| list.iter().filter(|r| r.1 == act).take(twin + 1).last().map(|r| r.0).or(self.place(act).map(|i| self.order(i))));
        let next = if row.is_some() || now.is_none() && self.open.is_some() {
            // Out of the rows at one of their ends, or from the sheet itself.
            let close = list.iter().find(|r| r.1 == Act::CloseSheet);
            if back { list.iter().rfind(|r| row_of(r.1).is_none() && r.1 != Act::CloseSheet) } else { close }
        } else if back {
            list.iter().rfind(|r| now.is_some_and(|at| r.0 < at || r.0 == at && pressed)).or(list.last())
        } else {
            list.iter().find(|r| now.is_none_or(|at| r.0 > at)).or(list.first())
        };
        let Some(&(_, act, twin)) = next else { return };
        self.twin = twin;
        self.blur();
        (self.ring, self.from, self.unseen) = (Some(act), Some((act, self.twin)), false);
        // Backwards it goes to the last part of a time, not to the field.
        if back && matches!(act, Act::StartTime | Act::TrainTime | Act::SceneTime) {
            self.bring_part(act);
        } else {
            self.bring_control(act, twin);
        }
        if let (Act::Train(i), Some(Open::Trains(t))) = (act, &mut self.open) {
            t.mark(i.into(), false);
        }
        if field(act) {
            self.ring = None;
            self.focus_on(act, [0.; 2], false);
            if let Some(Focus::Clock(_, c)) = self.focus.as_mut().filter(|_| back) {
                c.part = Part::Minute;
            }
        }
    }
    /// How many rows the list of the open sheet has.
    fn rows(&self) -> usize {
        match &self.open {
            Some(Open::Search { found, .. }) => found.len(),
            Some(Open::Stations(m)) => m.found.len(),
            Some(Open::Trains(t)) => t.rows.len(),
            _ => 0,
        }
    }
    /// The row to which the Tab key goes, if it is one. They are the end of
    /// their sheet, before the button that closes it, and the tree has only
    /// those which can be seen.
    fn next_row(&self, list: &[(usize, Act, usize)], now: Option<Act>, back: bool) -> Option<usize> {
        let end = self.rows().checked_sub(1)?;
        match (now.and_then(row_of), back) {
            (Some(i), true) => Some(i.checked_sub(1)?.min(end)),
            (Some(i), false) => (i < end).then_some(i + 1),
            (None, true) => now.is_none_or(|act| act == Act::CloseSheet).then_some(end),
            (None, false) => {
                let last = list.iter().rfind(|r| row_of(r.1).is_none() && r.1 != Act::CloseSheet)?;
                (now? == last.1).then_some(0)
            }
        }
    }
    /// Give the keyboard to a row, and scroll until it can be seen.
    fn go_to_row(&mut self, row: usize) {
        let act = match &mut self.open {
            Some(Open::Trains(t)) => {
                t.mark(row, false);
                Act::Train(row as u16)
            }
            _ => Act::Result(row as u16),
        };
        (self.ring, self.from, self.twin, self.unseen) = (Some(act), Some((act, 0)), 0, false);
        let Some(list) = self.place(Act::Trains).or(self.place(Act::Results)) else { return };
        let (small, grid) = (self.space.small(), self.tree.grid);
        let (top, tall) = match &self.open {
            Some(Open::Search { found, .. }) => sheet::result_place(&self.catalog, found, row, small, grid),
            Some(Open::Stations(_)) => (row as f32 * stations::row(small), stations::row(small)),
            _ => {
                let tall = sheet::train_row_height(small, grid);
                (self.above_trains() + row as f32 * tall, tall)
            }
        };
        let n = &self.tree.nodes[list];
        self.bring(list, n.area()[1] + top - n.scroll, tall);
    }
    fn bring_control(&mut self, act: Act, twin: usize) {
        if let Some(i) = self.node_of((act, twin)) {
            let [_, y, _, h] = self.tree.nodes[i].area();
            self.bring(self.tree.nodes[i].parent, y, h);
        }
    }
    /// The parts of a time get the keyboard one by one, and only their line
    /// is brought into view, not the field around it.
    fn bring_part(&mut self, act: Act) {
        if let Some(i) = self.place(act) {
            let [y, h] = crate::core::write::time_line(&self.tree, i, &self.shown_time(act));
            self.bring(self.tree.nodes[i].parent, y, h);
        }
    }
    /// Scroll a list and those around it as a browser does for the control to
    /// which the Tab key goes: to the middle if nothing of it can be seen, or
    /// else no further than needed.
    fn bring(&mut self, inside: usize, mut y: f32, h: f32) {
        let mut at = inside;
        loop {
            let n = &self.tree.nodes[at];
            if let Some(list) = n.action.filter(|_| n.style.overflow == Overflow::Scroll) {
                let l = &n.layout;
                let foot = match list {
                    // Buttons may stay over the lower edge.
                    Act::Aside | Act::Sheet => self.foot(at, inside).map_or(0., |f| self.tree.nodes[f].size().1),
                    _ => 0.,
                };
                let seen = l.size.height - l.border.top - l.border.bottom - foot;
                let from = y - n.area()[1] - l.border.top;
                let by = if from + h <= 0. || from >= seen {
                    from - (seen - h) / 2.
                } else if from < 0. {
                    from
                } else {
                    (from + h - seen).max(0.)
                };
                let (before, range) = (n.scroll, n.scroll_range(self.tree.grid));
                if by != 0. {
                    let now = (before + by).round().clamp(0., range);
                    self.scrolls.insert(list, now);
                    y -= now - before;
                }
            }
            if at == 0 {
                return;
            }
            at = self.tree.nodes[at].parent;
        }
    }
    /// The keys which move what can be scrolled around the control with the
    /// keyboard, as a browser has them.
    fn scroll_key(&mut self, key: Key) -> bool {
        let act = match self.focus {
            Some(Focus::Query | Focus::Word(_)) => return false,
            Some(Focus::Clock(act, _)) => act,
            None => match self.ring {
                Some(act) => act,
                None if self.open.is_some() => Act::Sheet,
                None => match self.clicked {
                    Some(list) => list,
                    None => return false,
                },
            },
        };
        let takes = match key {
            Key::Up | Key::Down => !matches!(act, Act::Choose(_) | Act::Slide(_)) && !field(act),
            Key::PageUp | Key::PageDown | Key::Home | Key::End => !matches!(act, Act::Slide(_)),
            Key::Space => matches!(act, Act::Slide(_) | Act::Sources | Act::Privacy | Act::Report(_) | Act::Credit | Act::Sheet | Act::Aside),
            _ => false,
        };
        if takes && matches!(self.open, Some(Open::TrainMap(_))) {
            let rows = Act::Traffic(Traffic::Rows);
            let picker = Act::Traffic(Traffic::Picker);
            let info = Act::Traffic(Traffic::Info);
            if let Some(i) = self.place(picker).or_else(|| self.place(rows)).or_else(|| self.place(info)) {
                let node = &self.tree.nodes[i];
                let by = match key {
                    Key::Home => -node.scroll,
                    Key::End => node.scroll_range(self.tree.grid),
                    Key::PageUp => -node.size().1 * 0.85,
                    Key::PageDown => node.size().1 * 0.85,
                    Key::Up => -44.,
                    _ => 44.,
                };
                if let Some(list) = node.action {
                    self.scroll(list, by);
                    return true;
                }
            }
        }
        let rows = || self.place(Act::Trains).or(self.place(Act::Results));
        let Some(mut at) = self.place(act).or_else(rows).filter(|_| takes) else { return false };
        let on = matches!(key, Key::Down | Key::PageDown | Key::End | Key::Space);
        loop {
            let n = &self.tree.nodes[at];
            let range = n.scroll_range(self.tree.grid);
            if let Some(list) = n.action.filter(|_| n.style.overflow == Overflow::Scroll && if on { n.scroll < range } else { n.scroll > 0. }) {
                let l = &n.layout;
                let seen = l.size.height - l.border.top - l.border.bottom;
                let by = match key {
                    Key::Up | Key::Down => 40.,
                    Key::Home | Key::End => range,
                    _ => (seen * 0.875).max(seen - 40.),
                };
                let now = (n.scroll + if on { by } else { -by }).clamp(0., range);
                self.scrolls.insert(list, now);
                return true;
            }
            if at == 0 {
                return false;
            }
            at = n.parent;
        }
    }
    fn tap(&mut self, act: Act, x: f32, y: f32) {
        match act {
            Act::Traffic(control) => {
                let origin = self.place(act).map_or([0.; 4], |i| self.tree.nodes[i].area());
                if let Some(Open::TrainMap(board)) = &mut self.open {
                    self.pan = None;
                    board.choose(control, [(x - origin[0]).into(), (y - origin[1]).into()]);
                    if matches!(control, Traffic::List | Traffic::Branch) || board.picking() && control == Traffic::Canvas {
                        self.scrolls.remove(&Act::Traffic(Traffic::Picker));
                    } else if !matches!(control, Traffic::Language | Traffic::Zoom(_)) {
                        self.scrolls.retain(|a, _| !matches!(a, Act::Traffic(_)));
                    }
                }
            }
            Act::Group(i) => self.choose(self.catalog.choose(i.into(), None, 1), true),
            Act::Way(w) => {
                self.choose(self.catalog.choose(self.pick.route, Some(self.pick.stop), w), false);
                // The page makes these buttons anew. The keyboard goes on
                // between them and the station.
                self.ring = None;
                (self.from, self.pressed) = (Some((Act::Choose(Choice::Station), 0)), true);
            }
            Act::Choose(c) => self.offer(c),
            Act::NameOf(name) => {
                let control = match name {
                    Named::List(c) => Act::Choose(c),
                    Named::StartTime => Act::StartTime,
                    Named::SceneTime => Act::SceneTime,
                    Named::Word(word) => Act::Word(word),
                };
                if field(control) {
                    self.focus_on(control, [-1.; 2], false);
                } else {
                    (self.ring, self.twin, self.unseen) = (Some(control), 0, false);
                }
                self.bring_control(control, 0);
            }
            Act::Option(i) => self.pick_from_list(i.into()),
            Act::Options => self.list = None,
            Act::StartLive => {
                let time = if self.prefs.fixed_time().is_some() { String::new() } else { self.shown_time(Act::StartTime) };
                (self.prefs.time, self.prefs.light) = (time, "real".into());
                self.requests.push(Request::StartTime);
            }
            Act::Timetable => {
                let time = self.prefs.fixed_time().map_or_else(|| self.today(), str::to_owned);
                let t = Trains::new(self.pick, self.booking.as_ref(), self.holiday, &time);
                self.requests.push(Request::Trains { pick: t.pick, holiday: t.holiday });
                self.sheet(Open::Trains(Box::new(t)));
                self.scrolls.remove(&Act::Trains);
            }
            Act::Ride | Act::Drive => {
                let request = Request::Depart { ride: act == Act::Ride, pick: self.pick, car: LINE_ONE_CARS[self.car], booking: self.booking.clone() };
                self.requests.push(request);
            }
            Act::Return => self.requests.push(Request::Return),
            Act::GoOn => self.requests.push(Request::GoOn),
            Act::Forget => self.requests.push(Request::Forget),
            Act::CancelLoading => self.requests.push(Request::CancelLoading),
            Act::Find => {
                let line = Line::default();
                self.sheet(Open::Search { found: self.catalog.search(""), line });
                (self.ring, self.focus) = (None, Some(Focus::Query));
                self.blink = self.now;
                self.scrolls.remove(&Act::Results);
            }
            Act::Result(i) => {
                if let Some(Open::Search { found, .. }) = &self.open
                    && let Some(&(route, stop)) = found.get(usize::from(i))
                {
                    self.choose(self.catalog.jump(self.pick, route, stop), true);
                    self.shut();
                } else if let Some(Open::Stations(m)) = &mut self.open
                    && let Some(&at) = m.found.get(usize::from(i))
                    && !m.places[at].here
                {
                    m.chosen = Some(at);
                }
            }
            Act::ZoomIn => self.map.scale(1.5),
            Act::ZoomOut => self.map.scale(1. / 1.5),
            Act::Fit => self.map.fit(&self.catalog),
            Act::Locate => self.map.select(&self.catalog, self.pick, true, None),
            Act::Credit => self.requests.push(Request::MapCredit),
            Act::Sound => self.sound(),
            Act::Settings => self.settings(),
            Act::Help => self.help(),
            // Back to the settings, from where it was opened.
            Act::Done if matches!(self.open, Some(Open::Names(_))) => {
                self.requests.push(Request::Names(Ask::Close));
                self.settings();
            }
            Act::PlainSizes => {
                if self.prefs.plain_sizes() {
                    self.requests.push(Request::Prefs);
                }
                (self.lever_sample, self.pad_sample) = (self.now + 2500., self.now + 2500.);
            }
            Act::Go => {
                if let Some(Open::Stations(m)) = &self.open
                    && let Some(at) = m.chosen
                {
                    let to = m.places[at].index;
                    self.shut();
                    self.requests.push(Request::GoTo(to));
                }
            }
            Act::CloseSheet | Act::Done => self.shut(),
            Act::Names => self.show_names(),
            Act::Mark(i) => self.requests.push(Request::Names(Ask::Mark(i.into()))),
            Act::NoMark(i) => self.requests.push(Request::Names(Ask::NoMark(i.into()))),
            Act::Plain => self.requests.push(Request::Names(Ask::Plain)),
            Act::Copy => self.requests.push(Request::Names(Ask::Copy)),
            Act::Import => self.requests.push(Request::Names(Ask::Import)),
            Act::Export => self.requests.push(Request::Names(Ask::Export)),
            Act::Remove => self.requests.push(Request::Names(Ask::Remove)),
            Act::Sources => self.requests.push(Request::Sources),
            Act::Privacy => self.requests.push(Request::Privacy),
            Act::Report(kind) => match self.covered(act) {
                // It says that all can read it: first show that.
                Some((list, by)) => self.scroll(list, by),
                None => self.requests.push(Request::Report(kind)),
            },
            Act::Free => {
                self.booking = None;
                self.shut();
            }
            Act::Train(i) => {
                let booking = match &self.open {
                    Some(Open::Trains(t)) => t.booking(i.into()),
                    _ => None,
                };
                if booking.is_some() {
                    self.booking = booking;
                    self.shut();
                }
            }
            Act::Chart => {
                let Some(n) = self.tree.nodes.iter().find(|n| n.action == Some(Act::Chart)) else { return };
                let [l, t, ..] = n.area();
                if let Some(Open::Trains(trains)) = &mut self.open
                    && let Some(row) = trains.press(x - l, y - t)
                {
                    trains.mark(row, true);
                    self.reveal_train(row);
                }
            }
            Act::Weather(i) => {
                self.prefs.weather = WEATHERS[usize::from(i)].into();
                self.requests.push(Request::Prefs);
            }
            Act::Toggle(t) => {
                // The name beside it was clicked, see `touch_ring`. That shows
                // all of the switch, a click on itself does not.
                if self.ring.is_none() {
                    (self.ring, self.twin, self.unseen) = (Some(act), 0, true);
                    self.bring_control(act, 0);
                }
                self.prefs.toggle(t, self.voiced);
                self.requests.push(Request::Prefs);
            }
            _ => (),
        }
    }
    /// The page makes the menu of a pause anew with every setting that is
    /// changed, and its list begins at the top again.
    pub fn renew_menu(&mut self) {
        self.scrolls.remove(&Act::Board);
        self.pan = self.pan.take().filter(|m| m.list != Act::Board);
    }
    pub fn sound(&mut self) {
        // The page makes the menu of a pause and of the results anew, so that
        // the keyboard goes on from its beginning.
        if self.screen == Screen::Trip && self.layered && !self.stops {
            let menu = self.place(Act::Shade).map_or(0, |i| self.order(i));
            if self.report {
                (self.ring, self.twin, self.unseen) = (Some(Act::Rewind), 0, !self.keyed);
            } else if self.start_of_tab().and_then(|f| self.node_of(f)).is_some_and(|i| self.order(i) > menu) {
                (self.ring, self.from, self.twin, self.pressed) = (None, Some((Act::Shade, 0)), 0, false);
            }
        }
        self.prefs.muted = !self.prefs.muted;
        self.requests.push(Request::Prefs);
    }
    /// The height of the line which may stand before the trains.
    fn above_trains(&self) -> f32 {
        match &self.open {
            Some(Open::Trains(t)) if t.over => 14. * 1.85 + 28.,
            _ => 0.,
        }
    }
    /// Bring a train which was chosen in the diagram to the middle of the list.
    fn reveal_train(&mut self, row: usize) {
        let Some(n) = self.tree.nodes.iter().find(|n| n.action == Some(Act::Trains)) else { return };
        let (seen, tall) = (n.size().1, sheet::train_row_height(self.space.small(), self.tree.grid));
        let top = self.above_trains() + row as f32 * tall;
        let at = top - (seen - tall) / 2.;
        self.scrolls.insert(Act::Trains, at.max(0.));
    }

    /// Type at the open list, or at the control with the keyboard.
    fn look_up(&mut self, text: &str) -> bool {
        let (open, choice) = match (&self.list, self.ring) {
            (Some(l), _) => (true, l.choice),
            (None, Some(Act::Choose(c))) => (false, c),
            _ => return false,
        };
        for letter in text.chars() {
            let Some((names, closed, at)) = self.entries(choice) else { break };
            let at = self.list.as_ref().map_or(at, |l| l.at);
            let found = self.ahead.get_or_insert_with(|| (choice, Ahead::default())).1.find(letter, self.now, &names, &closed, at);
            let Some(i) = found.filter(|&i| i != at) else { continue };
            if open {
                self.mark_entry(i);
            } else {
                self.pick_entry(choice, i);
            }
        }
        true
    }
    /// Go to an entry of the open list.
    fn mark_entry(&mut self, i: usize) {
        let Some(l) = &mut self.list else { return };
        l.at = i;
        let mut p = Popup { field: l.choice, names: &l.names, closed: &l.closed, at: l.at, scroll: l.scroll, touch: self.space.touch };
        p.reveal(self.window.height);
        l.scroll = p.scroll;
    }
    /// The names, which of them cannot be chosen, and the one which is.
    fn entries(&self, choice: Choice) -> Option<(Vec<String>, Vec<bool>, usize)> {
        let c = &self.catalog;
        let name = |s: &str| s.to_owned();
        let (names, at): (Vec<String>, usize) = match choice {
            Choice::Region => {
                let group = c.routes[self.pick.route].group();
                let list = std::iter::once(name("그 외 수도권 전철")).chain(c.regional().map(|(_, r)| r.name.clone()));
                (list.collect(), c.regional().position(|(_, r)| r.group() == group).map_or(0, |i| i + 1))
            }
            Choice::Car => (LINE_ONE_CARS.iter().map(|n| catalog::car_label(n)).collect(), self.car),
            Choice::Route => {
                let list: Vec<_> = c.related(self.pick.route).collect();
                (list.iter().map(|(_, r)| r.title.clone()).collect(), list.iter().position(|(i, _)| *i == self.pick.route).unwrap_or(0))
            }
            Choice::Station => {
                let list: Vec<_> = c.stations(self.pick.route).map(|(i, _)| i).collect();
                (list.iter().map(|&i| c.label(self.pick.route, i)).collect(), list.iter().position(|&i| i == self.pick.stop).unwrap_or(0))
            }
            Choice::Light => (LIGHTS.iter().map(|l| name(l.1)).collect(), match &self.open {
                Some(Open::Settings(scenery)) => scenery.light,
                _ => self.light(),
            }),
            Choice::Operator | Choice::Preset => {
                let Some(Open::Names(sheet)) = &self.open else { return None };
                let names = &sheet.names;
                if choice == Choice::Operator { (names.operators.clone(), names.operator) } else { (names.presets.clone(), names.preset) }
            }
            Choice::Upscale => (UPSCALES.iter().map(|q| name(q.1)).collect(), UPSCALES.iter().position(|q| q.0 == self.prefs.upscale).unwrap_or(0)),
            Choice::Quality => (QUALITIES.iter().map(|q| name(q.1)).collect(), QUALITIES.iter().position(|q| q.0 == self.prefs.quality).unwrap_or(0)),
            Choice::Turn => (TURNS.iter().map(|t| name(t.1)).collect(), TURNS.iter().position(|t| t.0 == self.prefs.turn).unwrap_or(0)),
            Choice::Notch => (NOTCH_WAYS.map(name).into(), self.prefs.pull_power.into()),
            Choice::Day | Choice::Kind => {
                let Some(Open::Trains(t)) = &self.open else { return None };
                if choice == Choice::Day {
                    (vec![name("평일"), name("휴일")], t.holiday.into())
                } else {
                    (Kind::LIST.iter().map(|k| name(k.1)).collect(), t.kind as usize)
                }
            }
        };
        let closed = match &self.open {
            Some(Open::Trains(t)) if choice == Choice::Kind => t.closed(),
            _ if choice == Choice::Upscale => UPSCALES.iter().map(|q| q.0 == TEMPORAL && !self.no_temporal.is_empty()).collect(),
            _ => Vec::new(),
        };
        Some((names, closed, at))
    }
    fn offer(&mut self, choice: Choice) {
        self.blur();
        let Some((names, closed, at)) = self.entries(choice) else { return };
        self.list = Some(List { choice, names, closed, at, scroll: 0. });
        self.mark_entry(at);
    }
    fn pick_from_list(&mut self, i: usize) {
        let Some(l) = self.list.take() else { return };
        if l.closed.get(i).copied().unwrap_or(false) {
            self.list = Some(l);
            return;
        }
        // The entry which is chosen already changes nothing, so that a train
        // of the timetable stays booked.
        if self.entries(l.choice).is_some_and(|(_, _, at)| at != i) {
            self.pick_entry(l.choice, i);
        }
    }
    fn pick_entry(&mut self, choice: Choice, i: usize) {
        let c = &self.catalog;
        match choice {
            Choice::Region => {
                let route = if i == 0 { c.find("K1") } else { c.regional().nth(i - 1).map(|r| r.0) };
                if let Some(route) = route {
                    self.choose(c.choose(route, None, 1), true);
                }
            }
            // The train changes, but not the trip.
            Choice::Car => self.car = i,
            Choice::Route => {
                let route = c.related(self.pick.route).nth(i).map(|r| r.0);
                if let Some(route) = route.filter(|&r| r != self.pick.route) {
                    self.choose(c.change_route(self.pick, route), true);
                }
            }
            Choice::Station => {
                let stop = c.stations(self.pick.route).nth(i).map(|s| s.0);
                self.choose(c.choose(self.pick.route, stop, self.pick.way), true);
            }
            Choice::Light => {
                let now = self.today();
                let Some(Open::Settings(scenery)) = &mut self.open else { return };
                scenery.light = i;
                if i == MANUAL {
                    let c = Clock::new(&scenery.time, Part::Noon);
                    self.focus = Some(Focus::Clock(Act::SceneTime, c));
                    self.retime(Act::SceneTime, c);
                } else {
                    (self.prefs.light, self.prefs.time) = (LIGHTS[i].0.into(), String::new());
                    scenery.time = self.prefs.fixed_time().map_or(now, str::to_owned);
                    self.requests.push(Request::Prefs);
                }
            }
            Choice::Operator => self.requests.push(Request::Names(Ask::Operator(i))),
            Choice::Preset => self.requests.push(Request::Names(Ask::Preset(i))),
            Choice::Upscale => {
                self.prefs.upscale = UPSCALES[i].0.into();
                self.requests.push(Request::Prefs);
            }
            Choice::Quality => {
                self.prefs.quality = QUALITIES[i].0.into();
                // The new quality decides anew.
                (self.prefs.shade, self.prefs.soft_shadows) = (None, None);
                self.requests.push(Request::Prefs);
            }
            Choice::Turn => {
                self.prefs.turn = TURNS[i].0.into();
                self.requests.push(Request::Prefs);
                self.ask_to_turn();
            }
            Choice::Notch => {
                self.prefs.pull_power = i == 1;
                // The lever shows its new way, as it shows a new size.
                (self.lever_sample, self.pad_sample) = (self.now + 2500., 0.);
                self.requests.push(Request::Prefs);
            }
            Choice::Day | Choice::Kind => {
                let Some(Open::Trains(t)) = &mut self.open else { return };
                self.scrolls.remove(&Act::Trains);
                (self.entered, self.unpointed) = (None, true);
                if choice == Choice::Kind {
                    t.kind = Kind::LIST[i].0;
                    t.refresh(&self.catalog);
                } else if t.holiday != (i == 1) {
                    (t.holiday, t.day) = (i == 1, None);
                    t.refresh(&self.catalog);
                    self.requests.push(Request::Trains { pick: t.pick, holiday: t.holiday });
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
