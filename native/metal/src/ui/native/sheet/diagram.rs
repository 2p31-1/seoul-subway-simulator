//! The train diagram of an hour around a station: trains of a day by time
//! and place. src/seoul/diagram.ts draws the same.
use crate::{
    canvas::{
        color::css,
        pen::{Baseline, Font, Pen},
        surface::Image,
    },
    start::catalog::Route,
};
use std::collections::HashMap;

/// A call of a train. Zero arrival means that it passes, except at first.
#[derive(Clone, Debug, Default)]
pub struct Call {
    /// Number of the station in the timetable.
    pub stop: usize,
    /// Seconds since midnight of the service day.
    pub arrive: f64,
    pub depart: f64,
    /// The train which overtakes here.
    pub other: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub number: String,
    /// 일반, 급행, ...
    pub kind: String,
    /// Route of the timetable file.
    pub corridor: String,
    pub way: i8,
    pub calls: Vec<Call>,
    /// It goes on after the last call, round Line 2 or the loop at Eungam.
    pub round: bool,
}
impl Run {
    /// Where it goes, `last` being the name of the last station.
    pub fn bound(&self, last: &str) -> String {
        match (self.round, self.way) {
            // It goes back to Sinnae after the loop.
            (true, _) if self.corridor == "K6" => "응암순환".into(),
            (true, 1) => "내선순환".into(),
            (true, _) => "외선순환".into(),
            _ => format!("{last}행"),
        }
    }
    pub fn local(&self) -> bool {
        self.kind.starts_with("일반")
    }
}
/// Stations of the express are numbered like those of its line.
pub fn shift(route: &Route) -> usize {
    usize::from(route.code == "K9X")
}
fn corridor(code: &str) -> &str {
    if code == "K9X" { "K9" } else { code }
}

/// Part of a drawn train between two points.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// Index of the run. The chosen train comes after the others.
    pub run: usize,
    pub from: [f64; 2],
    pub to: [f64; 2],
}
pub struct Diagram {
    pub image: Image,
    pub sections: Vec<Section>,
    /// Time at the left edge in seconds.
    pub start: f64,
}
impl Diagram {
    /// The nearest train to a press, if `known` accepts it.
    pub fn at(&self, x: f64, y: f64, known: impl Fn(usize) -> Option<usize>) -> Option<usize> {
        if x < 85. {
            return None;
        }
        let mut best = None;
        let mut least = 15.;
        for s in &self.sections {
            let (dx, dy) = (s.to[0] - s.from[0], s.to[1] - s.from[1]);
            let (px, py) = (x - s.from[0], y - s.from[1]);
            let long = dx * dx + dy * dy;
            let u = ((px * dx + py * dy) / if long == 0. { 1. } else { long }).clamp(0., 1.);
            let d = (px - u * dx).hypot(py - u * dy);
            if d < least {
                (least, best) = (d, known(s.run));
            }
        }
        best
    }
}

/// `time` in seconds near the left edge, `chosen` an index of `runs`.
pub fn draw(size: [f64; 2], route: &Route, index: usize, way: i8, runs: &[Run], time: f64, chosen: Option<usize>, grid: f32) -> Diagram {
    // The browser reports whole points.
    let [w, h] = size.map(f64::round);
    let p = Pen::screen(w * 2., h * 2., 0.08 * f64::from(grid));
    p.scale(2., 2.);
    let shift = shift(route);
    // Timetable numbers wrap at City Hall. Keep consecutive stations on
    // consecutive rows across that seam in both directions.
    let circle = route.circular();
    let min = if route.code == "K6" && way < 0 { 6 } else { 0 };
    let n = (route.stops.len() - usize::from(circle)) as isize;
    let at = index as isize;
    let first = if circle { at - 3 } else { (at - 3).min(n - 8).max(min) };
    let mut rows: Vec<usize> = (0..(n - min).min(8)).map(|i| ((first + i + n) % n) as usize).collect();
    if way < 0 {
        rows.reverse();
    }
    let start = ((time - 600.) / 600.).floor() * 600.;
    let x = |t: f64| 86. + (t - start) * (w - 101.) / 3600.;
    let y = |i: usize| 30. + i as f64 * (h - 46.) / (rows.len() - 1) as f64;
    p.set_font(Font::new(&["sans-serif"], 400, 11.));
    p.set_text_baseline(Baseline::Middle);
    for i in 0..=6 {
        let t = start + 600. * f64::from(i);
        p.set_fill_style(css("#304151"));
        p.fill_rect(x(t), 25., 1., h - 36.);
        p.set_fill_style(css("#a1b3c4"));
        if w > 500. || t % 1200. == 0. {
            p.fill_text(&crate::touch::reading::clock(t)[..5], x(t) - 14., 11., None);
        }
    }
    let mut places: HashMap<usize, f64> = HashMap::new();
    for (row, &i) in rows.iter().enumerate() {
        let here = i == index;
        places.insert(i + shift, y(row));
        p.set_fill_style(css(if here { "#6c8551" } else { "#334353" }));
        p.fill_rect(84., y(row), w - 90., 1.);
        p.set_fill_style(css(if here { "#dbff77" } else { "#adc1d7" }));
        let label = match (&*route.code, i) {
            ("K6", 0) => "응암 · 순환",
            ("K6", 6) if way > 0 => "응암 · 새절 방면",
            _ => &route.stops[i].name,
        };
        p.fill_text(label, 4., y(row), 77.);
    }
    p.begin_path();
    p.rect(85., 22., w - 85., h - 26.);
    p.clip();
    let mut sections = Vec::new();
    for run in (0..runs.len()).chain(chosen) {
        let r = &runs[run];
        let (Some(from), Some(to)) = (r.calls.first(), r.calls.last()) else { continue };
        let end = if to.depart != 0. { to.depart } else { to.arrive };
        if r.way != way || from.depart > start + 3600. || end < start {
            continue;
        }
        let other = r.corridor != corridor(&route.code);
        let on = chosen == Some(run);
        p.set_stroke_style(css(match () {
            _ if on => "#d9fc65",
            _ if other => "#bb9de3",
            _ if r.local() => "#66c4f3",
            _ => "#ff9265",
        }));
        p.set_line_dash(if other { &[4., 3.] } else { &[] });
        p.set_line_width(if on { 2.8 } else { 1.2 });
        p.begin_path();
        let mut last: Option<[f64; 2]> = None;
        for c in &r.calls {
            let Some(&py) = places.get(&c.stop) else {
                last = None;
                continue;
            };
            let px = x(if c.arrive != 0. { c.arrive } else { c.depart });
            match last {
                Some(from) => {
                    p.line_to(px, py);
                    sections.push(Section { run, from, to: [px, py] });
                }
                None => p.move_to(px, py),
            }
            if c.depart != 0. {
                p.line_to(x(c.depart), py);
                if c.arrive != 0. {
                    sections.push(Section { run, from: [px, py], to: [x(c.depart), py] });
                }
            }
            last = Some([x(if c.depart != 0. { c.depart } else { c.arrive }), py]);
        }
        p.stroke();
    }
    Diagram { image: p.image(), sections, start }
}
