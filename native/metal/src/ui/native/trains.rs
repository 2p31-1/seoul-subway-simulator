//! The timetable sheet: which trains it lists and what is chosen.
use crate::{
    sheet::{
        Row,
        diagram::{Diagram, Run, draw, shift},
    },
    start::{
        Booked,
        catalog::{Catalog, Pick},
    },
    touch::reading::clock,
};
use std::sync::Arc;

/// Trains of a day on a route.
#[derive(Clone, Debug, Default)]
pub struct Day {
    /// Shared by the stations of the route.
    pub runs: Arc<Vec<Run>>,
    /// Those which stop at the chosen station, by departure: the run and the
    /// position of the station among its calls.
    pub departures: Vec<(usize, usize)>,
}
/// The train of a booked trip.
#[derive(Clone, Debug)]
pub struct Booking {
    pub day: Arc<Day>,
    pub holiday: bool,
    pub run: usize,
    pub at: usize,
}
impl Booking {
    fn run(&self) -> &Run {
        &self.day.runs[self.run]
    }
    pub fn departure(&self) -> f64 {
        self.run().calls[self.at].depart
    }
    /// What the start screen says about it.
    pub fn describe(&self, catalog: &Catalog, route: usize) -> Booked {
        let r = &catalog.routes[route];
        let run = self.run();
        let calls = &run.calls[self.at..];
        let last = &calls[calls.len() - 1];
        let stops = calls.iter().filter(|c| c.arrive != 0.).count() - usize::from(calls[0].arrive != 0.);
        Booked {
            label: format!("{} · {} {} · {}", clock(self.departure()), run.number, run.kind, run.bound(&r.stops[last.stop - shift(r)].name)),
            summary: format!("{stops}개 구간 · {} 도착 예정", clock(last.arrive)),
            kind: run.kind.clone(),
        }
    }
}

/// Which trains are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    All,
    Local,
    Fast,
    /// Trains which are overtaken.
    Waits,
}
impl Kind {
    pub const LIST: [(Self, &str); 4] = [(Self::All, "전체"), (Self::Local, "일반"), (Self::Fast, "급행·직통"), (Self::Waits, "대피편")];
    pub fn name(self) -> &'static str {
        Self::LIST[self as usize].1
    }
    fn accepts(self, run: &Run, at: usize) -> bool {
        match self {
            Self::All => true,
            Self::Local => run.local(),
            Self::Fast => !run.local(),
            Self::Waits => run.calls[at..].iter().any(|c| c.other.is_some()),
        }
    }
}

pub struct Trains {
    pub pick: Pick,
    pub holiday: bool,
    pub kind: Kind,
    /// "07:00"
    pub time: String,
    pub day: Option<Arc<Day>>,
    /// The timetable could not be read.
    pub failed: bool,
    /// Indices of `Day::departures` which are listed.
    listed: Vec<usize>,
    pub rows: Vec<Row>,
    pub active: usize,
    pub over: bool,
    /// Time of the left part of the diagram.
    anchor: f64,
    chart: Option<(Diagram, u64, [f32; 3])>,
    version: u64,
}
impl Trains {
    /// Starts with the booked train, or at a time of a kind of day.
    pub fn new(pick: Pick, booking: Option<&Booking>, holiday: bool, time: &str) -> Self {
        Self {
            pick,
            holiday: booking.map_or(holiday, |b| b.holiday),
            kind: Kind::All,
            time: booking.map_or_else(|| time.to_owned(), |b| clock(b.departure())[..5].to_owned()),
            day: None,
            failed: false,
            listed: Vec::new(),
            rows: Vec::new(),
            active: 0,
            over: false,
            anchor: 0.,
            chart: None,
            version: 0,
        }
    }
    /// Choices of the list of kinds which have no train.
    pub fn closed(&self) -> Vec<bool> {
        Kind::LIST.iter().map(|&(k, _)| k != Kind::All && !self.any(k)).collect()
    }
    fn any(&self, kind: Kind) -> bool {
        self.day.as_ref().is_some_and(|d| d.departures.iter().any(|&(r, at)| kind.accepts(&d.runs[r], at)))
    }
    /// List the trains again after a choice, or with new trains.
    pub fn refresh(&mut self, catalog: &Catalog) {
        (self.listed, self.rows) = (Vec::new(), Vec::new());
        (self.chart, self.active) = (None, 0);
        let Some(day) = self.day.clone() else { return };
        if !self.any(self.kind) {
            self.kind = Kind::All;
        }
        // Midnight while a part of the time is blank.
        let (h, m) = self.time.split_once(':').filter(|_| crate::edit::parts(&self.time).is_none()).unwrap_or(("0", "0"));
        let number = |s: &str| s.parse::<f64>().unwrap_or(0.);
        let mut t = number(h) * 3600. + number(m) * 60.;
        // The service day ends at three in the morning.
        if t < 10800. {
            t += 86400.;
        }
        let depart = |i: usize| {
            let (r, at) = day.departures[i];
            day.runs[r].calls[at].depart
        };
        let fit: Vec<usize> = (0..day.departures.len())
            .filter(|&i| {
                let (r, at) = day.departures[i];
                self.kind.accepts(&day.runs[r], at)
            })
            .collect();
        let next = fit.iter().position(|&i| depart(i) >= t);
        self.over = next.is_none() && !fit.is_empty();
        self.listed = fit[next.unwrap_or(fit.len().saturating_sub(12))..].to_vec();
        self.anchor = self.listed.first().map_or(t, |&i| depart(i));
        let route = &catalog.routes[self.pick.route];
        let name = |stop: usize| &*route.stops[stop - shift(route)].name;
        self.rows = self
            .listed
            .iter()
            .map(|&i| {
                let (r, at) = day.departures[i];
                let run = &day.runs[r];
                let waits: Vec<&str> = run.calls[at..].iter().filter(|c| c.other.is_some()).map(|c| name(c.stop)).collect();
                let waits = if waits.is_empty() { String::new() } else { format!(" · {} 대피", waits.join("·")) };
                Row {
                    time: clock(depart(i)),
                    kind: run.kind.clone(),
                    local: run.local(),
                    text: run.bound(name(run.calls[run.calls.len() - 1].stop)) + &waits,
                    number: run.number.clone(),
                }
            })
            .collect();
    }
    /// Mark a train. The diagram moves to it unless it was chosen there.
    /// Returns whether that changed the picture.
    pub fn mark(&mut self, row: usize, keep: bool) -> bool {
        let chosen = self.day.as_ref().zip(self.listed.get(row)).filter(|_| !keep);
        let anchor = chosen.map_or(self.anchor, |(day, &i)| {
            let (r, at) = day.departures[i];
            day.runs[r].calls[at].depart
        });
        if (row, anchor) == (self.active, self.anchor) && self.chart.is_some() {
            return false;
        }
        (self.active, self.anchor, self.chart) = (row, anchor, None);
        true
    }
    /// The marked row and the time at the left edge of the diagram.
    pub fn marked(&self) -> Option<(usize, f64)> {
        self.chart.as_ref().filter(|_| !self.rows.is_empty()).map(|c| (self.active, c.0.start))
    }
    pub fn booking(&self, row: usize) -> Option<Booking> {
        let day = self.day.as_ref()?;
        let (run, at) = day.departures[*self.listed.get(row)?];
        Some(Booking { day: day.clone(), holiday: self.holiday, run, at })
    }
    /// The diagram in this size, with the version of its picture.
    pub fn chart(&mut self, catalog: &Catalog, size: [f32; 2], grid: f32) -> Option<(&Diagram, u64)> {
        let day = self.day.as_ref()?;
        if self.chart.as_ref().is_none_or(|c| c.2 != [size[0], size[1], grid]) {
            let chosen = self.listed.get(self.active).map(|&i| day.departures[i].0);
            self.version += 1;
            let p = self.pick;
            let d = draw(size.map(f64::from), &catalog.routes[p.route], p.stop, p.way, &day.runs, self.anchor, chosen, grid);
            self.chart = Some((d, self.version, [size[0], size[1], grid]));
        }
        self.chart.as_ref().map(|c| (&c.0, c.1))
    }
    /// Row of the train at a point of the diagram.
    pub fn press(&self, x: f32, y: f32) -> Option<usize> {
        let (day, chart) = (self.day.as_ref()?, self.chart.as_ref()?);
        let row = |run: usize| self.listed.iter().position(|&i| day.departures[i].0 == run);
        chart.0.at(f64::from(x), f64::from(y), row)
    }
}
