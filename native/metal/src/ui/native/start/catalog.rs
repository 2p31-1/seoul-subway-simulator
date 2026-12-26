//! Lines, stations and what can be chosen on the start screen.

/// A station of a route.
#[derive(Clone, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct Stop {
    pub name: String,
    pub en: String,
    pub code: String,
    /// Metres east and south of the centre of the map.
    pub x: f64,
    pub y: f64,
    /// Distance from the first stop.
    pub d: f64,
    /// Express trains do not call everywhere.
    pub boardable: bool,
}
/// A pattern of service, such as a branch or the express of a line.
#[derive(Clone, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct Route {
    pub code: String,
    pub name: String,
    /// What tells it from the other routes of its line.
    pub title: String,
    pub color: String,
    pub operator: String,
    pub model: String,
    pub cars: u32,
    pub length: f64,
    /// Stop which is chosen at first.
    pub home: usize,
    pub stops: Vec<Stop>,
    pub path: Vec<[f64; 2]>,
}
impl Route {
    /// "K1" of "K1S".
    pub fn group(&self) -> &str {
        &self.code[..2]
    }
    fn numbered(&self) -> bool {
        self.code.len() == 2 && self.code.as_bytes()[1].is_ascii_digit()
    }
    fn regional(&self) -> bool {
        self.code.len() == 2 && self.code.as_bytes()[1].is_ascii_lowercase()
    }
    pub fn circular(&self) -> bool {
        self.code == "K2"
    }
    /// Trains with a published timetable.
    pub fn timetable(&self) -> bool {
        matches!(self.code.as_bytes()[1], b'1'..=b'9' | b'a'..=b'i') && self.code != "KcD"
    }
}

/// All routes, in the order in which they are listed.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub routes: Vec<Route>,
}
/// Where a trip would start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    pub route: usize,
    pub stop: usize,
    /// 1 or -1 in the order of the stops.
    pub way: i8,
}
/// One of the two directions.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub name: String,
    pub note: String,
    pub open: bool,
}

impl Catalog {
    pub fn new(mut routes: Vec<Route>) -> Self {
        // Wide gaps in the titles would look like a mistake here.
        for r in &mut routes {
            r.title = r.title.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
        }
        Self { routes }
    }
    pub fn find(&self, code: &str) -> Option<usize> {
        self.routes.iter().position(|r| r.code == code)
    }
    /// Lines 1 to 9 for the round buttons.
    pub fn numbered(&self) -> impl Iterator<Item = (usize, &Route)> {
        self.routes.iter().enumerate().filter(|(_, r)| r.numbered())
    }
    /// The other lines, which the first list offers.
    pub fn regional(&self) -> impl Iterator<Item = (usize, &Route)> {
        self.routes.iter().enumerate().filter(|(_, r)| r.regional())
    }
    /// Routes of the same line.
    pub fn related(&self, route: usize) -> impl Iterator<Item = (usize, &Route)> {
        let line = self.routes[route].code.as_bytes()[1];
        self.routes.iter().enumerate().filter(move |(_, r)| r.code.as_bytes()[1] == line)
    }
    /// Stops where a trip can begin. The circle ends where it starts.
    pub fn stations(&self, route: usize) -> impl Iterator<Item = (usize, &Stop)> {
        let r = &self.routes[route];
        let last = if r.circular() { r.stops.len() - 1 } else { r.stops.len() };
        r.stops[..last].iter().enumerate().filter(|(_, s)| s.boardable)
    }
    fn open(&self, p: Pick, way: i8) -> bool {
        let r = &self.routes[p.route];
        let next = p.stop as isize + isize::from(way);
        r.circular() || if r.code == "K6" && p.stop <= 6 { way == 1 } else { next >= 0 && next < r.stops.len() as isize }
    }
    /// The nearest choice which exists: directions turn at a terminus.
    pub fn choose(&self, route: usize, stop: Option<usize>, way: i8) -> Pick {
        let r = &self.routes[route];
        let mut stop = stop.unwrap_or(r.home);
        if r.circular() {
            stop %= r.stops.len() - 1;
        }
        let p = Pick { route, stop, way };
        if self.open(p, way) { p } else { Pick { way: -way, ..p } }
    }
    /// Another route from the same station, if it calls there.
    pub fn change_route(&self, p: Pick, route: usize) -> Pick {
        let name = &self.routes[p.route].stops[p.stop].name;
        match self.routes[route].stops.iter().position(|s| s.name == *name && s.boardable) {
            Some(i) => self.choose(route, Some(i), p.way),
            None => self.choose(route, None, 1),
        }
    }
    /// A station from the map or the search. The direction stays on the
    /// same line.
    pub fn jump(&self, p: Pick, route: usize, stop: usize) -> Pick {
        let same = self.routes[route].code.as_bytes()[1] == self.routes[p.route].code.as_bytes()[1];
        self.choose(route, Some(stop), if same { p.way } else { 1 })
    }

    pub fn way(&self, p: Pick, way: i8) -> Way {
        let r = &self.routes[p.route];
        let n = r.stops.len();
        let end = if way == 1 { n - 1 } else { 0 };
        let name = if r.circular() {
            if way == 1 { "내선순환" } else { "외선순환" }.into()
        } else {
            let tail = if r.code == "K6" && way == -1 { "순환" } else { "행" };
            r.stops[end].name.clone() + tail
        };
        let open = self.open(p, way);
        let note = if open { self.next(p, way).to_owned() + " 방면" } else { "선택 불가".into() };
        Way { name, note, open }
    }
    fn next(&self, p: Pick, way: i8) -> &str {
        let r = &self.routes[p.route];
        let turn = r.stops.len() as isize - 1;
        let mut at = p.stop as isize;
        loop {
            at += isize::from(way);
            if r.circular() {
                at = at.rem_euclid(turn);
            }
            match usize::try_from(at).ok().and_then(|i| r.stops.get(i)) {
                Some(s) if s.boardable => return &s.name,
                Some(_) => (),
                None => return "",
            }
        }
    }
    /// Number of legs to the terminus and the distance in metres.
    pub fn length(&self, p: Pick) -> (usize, f64) {
        let r = &self.routes[p.route];
        let n = r.stops.len();
        if r.circular() {
            return (n - 1, r.length);
        }
        let ahead = |i: usize| (i as isize - p.stop as isize) * isize::from(p.way) > 0;
        let calls = r.stops.iter().enumerate().filter(|(i, s)| ahead(*i) && s.boardable).count();
        let end = if p.way == 1 { n - 1 } else { 0 };
        (calls, (r.stops[end].d - r.stops[p.stop].d).abs())
    }
    /// What the list of stations calls a stop.
    pub fn label(&self, route: usize, stop: usize) -> String {
        let r = &self.routes[route];
        let s = &r.stops[stop];
        let more = match stop {
            _ if r.code != "K6" || s.name != "응암" => "",
            0 => " · 순환 진입",
            _ => " · 새절 방면",
        };
        format!("{}　{}{more}", s.code, s.name)
    }
    /// Stations whose name or number contains the text.
    pub fn search(&self, text: &str) -> Vec<(usize, usize)> {
        let text = text.trim().to_lowercase();
        let hit = |s: &str| s.to_lowercase().contains(&text);
        let all = (0..self.routes.len()).flat_map(|r| self.stations(r).map(move |(i, s)| (r, i, s)));
        // The names are shortened as on the signs. Find them written out as well.
        let full = |s: &str| s.replace("Univ.", "University").replace("Nat'l", "National").replace("Int'l", "International");
        all.filter(|(.., s)| hit(&s.name) || hit(&s.en) || hit(&full(&s.en)) || hit(&s.code)).map(|(r, i, _)| (r, i)).collect()
    }
}

/// Leading cars of the trains of line 1.
pub const LINE_ONE_CARS: [&str; 4] = ["312025", "311047", "5111", "312014"];
pub fn car_label(number: &str) -> String {
    let series = if number == "5111" { "5" } else { &number[..3] };
    format!("{series}000호대 · {number}")
}
/// File name of the picture of a train.
pub fn art(route: &Route, car: &str, booked: Option<&str>) -> String {
    let code = &route.code;
    if code.starts_with("K1") {
        let car = if car == LINE_ONE_CARS[0] { "1" } else { car };
        return if code == "K1G" { format!("1G-{car}") } else { car.into() };
    }
    match (&**code, booked) {
        ("Ke", Some("직통")) => "eX".into(),
        ("K9X", _) | ("K9", Some("급행")) => "9X".into(),
        ("K2S" | "K2D", _) => code[1..].into(),
        _ => code[1..2].into(),
    }
}
