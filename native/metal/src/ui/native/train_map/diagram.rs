//! Time–distance diagram of a paused game. Keep the plan, recorded trip
//! and current positions separate, including when the player runs late.
use super::data::{Call, Snapshot, Source, Train};
use crate::{
    canvas::{
        color::{Color, css},
        pen::{Align, Baseline, Font, Pen},
        surface::Image,
    },
    start::catalog::{Catalog, Route},
};

type Point = [f64; 2];
const DAY: f64 = 86_400.;
const OPEN: f64 = 3. * 3600.;
const HOUR: f64 = 3600.;
const LOCAL: Color = css("#56d3c6");
const EXPRESS: Color = css("#ffa766");
const LIMITED: Color = css("#cb9cff");
const MINE: Color = css("#ffdf74");
const ACTUAL: Color = css("#f7fbff");
const NOW: Color = css("#b3ef65");
const ESTIMATE: Color = css("#98d7ff");
const LABEL: Color = css("#c3d3e5");
const BG: Color = css("#0b1724");

/// Time in service seconds, vertical distance as a fraction of the branch.
/// A rotation changes only the projection, not the visible time or distance.
#[derive(Clone, Copy, Debug)]
struct Window {
    start: f64,
    span: f64,
    /// Part of the initial half-hour on either side outside the service day.
    /// Negative at the opening edge and positive at the closing edge.
    overscan: f64,
    top: f64,
    depth: f64,
}

impl Window {
    fn hour(now: f64) -> Self {
        if !now.is_finite() {
            return Self::day();
        }
        let start = now - HOUR / 2.;
        let overscan = start - start.clamp(OPEN, OPEN + DAY - HOUR);
        Self { start, span: HOUR, overscan, top: 0., depth: 1. }
    }
    fn day() -> Self {
        Self { start: OPEN, span: DAY, overscan: 0., top: 0., depth: 1. }
    }
    fn restrict(&mut self) {
        // The first drag (even a vertical one) must not jump by nearly
        // half an hour at 03:00. Remove the margin as we zoom out to a day.
        let margin = self.overscan * ((DAY - self.span) / (DAY - HOUR)).min(1.);
        self.start = self.start.clamp(OPEN + margin.min(0.), OPEN + DAY - self.span + margin.max(0.));
        self.top = self.top.clamp(0., 1. - self.depth);
    }
    fn zoom(&mut self, factor: f64, anchor: Point) {
        if !factor.is_finite() || factor <= 0. {
            return;
        }
        let span = (self.span / factor).clamp(60., DAY);
        let depth = (self.depth / factor).clamp(1. / 60., 1.);
        self.start += anchor[0] * (self.span - span);
        self.top += anchor[1] * (self.depth - depth);
        self.span = span;
        self.depth = depth;
        self.restrict();
    }
}

#[derive(Default, Clone, Copy, Debug)]
struct Plot {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Plot {
    fn new([w, h]: Point, en: bool) -> Self {
        let margin = if en { 0.30 } else { 0.24 };
        let left = (w * margin).clamp(62., if en { 146. } else { 114. }).min(w * 0.42);
        Self { left, top: 42., width: (w - left - 10.).max(1.), height: (h - 74.).max(1.) }
    }
    fn fraction(&self, [x, y]: Point) -> Point {
        [((x - self.left) / self.width).clamp(0., 1.), ((y - self.top) / self.height).clamp(0., 1.)]
    }
    fn contains(&self, [x, y]: Point) -> bool {
        x >= self.left && x <= self.left + self.width && y >= self.top && y <= self.top + self.height
    }
}

/// Coordinate pair before projection is [service second, distance in metres].
#[derive(Clone, Copy)]
struct Axes {
    area: Plot,
    view: Window,
    length: f64,
    circular: bool,
}

impl Axes {
    fn x(&self, t: f64) -> f64 {
        self.area.left + (t - self.view.start) / self.view.span * self.area.width
    }
    fn y(&self, d: f64) -> f64 {
        self.area.top + (d / self.length - self.view.top) / self.view.depth * self.area.height
    }
    fn visible(&self, t: f64) -> bool {
        t >= self.view.start && t < self.view.start + self.view.span
    }
    fn estimated_pass(&self, road: &Projection, call: &Call) -> Option<Point> {
        let time = call.dep?;
        if !call.pass || !call.estimated || !self.visible(time) {
            return None;
        }
        let point = [self.x(time), self.y(road.stop(call.stop, call.d)?)];
        self.area.contains(point).then_some(point)
    }
    fn add(&self, out: &mut Vec<Section>, train: usize, a: Point, b: Point) {
        if a[0] > b[0] || b[0] < self.view.start || a[0] >= self.view.start + self.view.span {
            return;
        }
        let mut segment = |a: Point, b: Point| {
            let from = [self.x(a[0]), self.y(a[1])];
            let to = [self.x(b[0]), self.y(b[1])];
            if let Some((from, to)) = clip(self.area, from, to) {
                out.push(Section { train, from, to });
            }
        };
        // The last stop of Line 2 is the first one. Draw a crossing up to
        // the seam, then continue at the other end at exactly the same time.
        if self.circular && (b[1] - a[1]).abs() > self.length / 2. {
            let (end, start) = if a[1] > b[1] { (self.length, 0.) } else { (0., self.length) };
            let first = (end - a[1]).abs();
            let length = first + (b[1] - start).abs();
            if length == 0. {
                segment(a, [b[0], end]);
                return;
            }
            let crossing = a[0] + (b[0] - a[0]) * first / length;
            segment(a, [crossing, end]);
            segment([crossing, start], b);
        } else {
            segment(a, b);
        }
    }
}

/// Limit both drawing and hit-testing to the visible part of a segment.
fn clip(area: Plot, a: Point, b: Point) -> Option<(Point, Point)> {
    if !a.into_iter().chain(b).all(f64::is_finite) || a == b {
        return None;
    }
    let (mut lo, mut hi) = (0_f64, 1_f64);
    for (i, min, max) in [(0, area.left, area.left + area.width), (1, area.top, area.top + area.height)] {
        let delta = b[i] - a[i];
        if delta == 0. {
            if a[i] < min || a[i] > max {
                return None;
            }
        } else {
            let (start, end) = ((min - a[i]) / delta, (max - a[i]) / delta);
            lo = lo.max(start.min(end));
            hi = hi.min(start.max(end));
        }
    }
    let at = |u: f64| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
    (hi > lo).then(|| (at(lo), at(hi)))
}

#[derive(Debug)]
struct Section {
    train: usize,
    from: Point,
    to: Point,
}

impl Section {
    fn height_at(&self, x: f64) -> Option<f64> {
        let dx = self.to[0] - self.from[0];
        if dx <= 0. || x < self.from[0] || x >= self.to[0] {
            return None;
        }
        Some(self.from[1] + (x - self.from[0]) / dx * (self.to[1] - self.from[1]))
    }
    fn distance(&self, [x, y]: Point) -> f64 {
        let [u, v] = self.from;
        let (dx, dy) = (self.to[0] - u, self.to[1] - v);
        let length = dx * dx + dy * dy;
        let t = if length > 0. { (((x - u) * dx + (y - v) * dy) / length).clamp(0., 1.) } else { 0. };
        (x - u - dx * t).hypot(y - v - dy * t)
    }
}

/// Map the shared stretch of a branch onto the chosen station axis. A
/// common interchange alone does not make two different roads coincide.
enum Projection {
    Same,
    Shared(Vec<Option<f64>>),
    Other,
}

impl Projection {
    fn new(source: &Route, axis: &Route) -> Self {
        if source.code == axis.code {
            return Self::Same;
        }
        if source.code.get(..2) != axis.code.get(..2) {
            return Self::Other;
        }
        let indices: Vec<_> = source.stops.iter().map(|s| axis.stops.iter().position(|t| !s.code.is_empty() && t.code == s.code)).collect();
        let mut shared = vec![None; indices.len()];
        for (i, pair) in indices.windows(2).enumerate() {
            if let [Some(a), Some(b)] = pair
                && a.abs_diff(*b) == 1
            {
                shared[i] = Some(axis.stops[*a].d);
                shared[i + 1] = Some(axis.stops[*b].d);
            }
        }
        if shared.iter().any(Option::is_some) { Self::Shared(shared) } else { Self::Other }
    }
    fn stop(&self, stop: usize, d: f64) -> Option<f64> {
        match self {
            Self::Same => d.is_finite().then_some(d),
            Self::Shared(v) => v.get(stop).copied().flatten(),
            Self::Other => None,
        }
    }
    /// Two branches can share a road while a particular trip stays
    /// entirely beyond the junction. Inspect the actual visits as well.
    fn serves(&self, route: &Route, train: &Train) -> bool {
        match self {
            Self::Same => true,
            Self::Other => false,
            Self::Shared(_) => {
                train.pos.is_some() && self.position(route, train.d).is_some()
                    || train.calls.iter().any(|call| self.stop(call.stop, call.d).is_some())
            }
        }
    }
    fn position(&self, route: &Route, d: f64) -> Option<f64> {
        if !d.is_finite() {
            return None;
        }
        let Self::Shared(v) = self else { return self.stop(0, d) };
        let i = route.stops.partition_point(|s| s.d < d);
        let next = route.stops.get(i)?.d;
        if next == d {
            return v[i];
        }
        let prev = route.stops.get(i.checked_sub(1)?)?.d;
        let a = v[i - 1]?;
        let b = v[i]?;
        (next > prev).then(|| a + (b - a) * (d - prev) / (next - prev))
    }
}

#[derive(Debug, Default)]
pub(super) struct Diagram {
    window: Option<Window>,
    branch: Option<usize>,
    area: Plot,
    sections: Vec<Section>,
}

impl Diagram {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
    pub(super) fn day(&mut self) {
        self.window = Some(Window::day());
    }
    pub(super) fn pan(&mut self, dx: f64, dy: f64) {
        if let Some(v) = &mut self.window
            && dx.is_finite()
            && dy.is_finite()
        {
            v.start -= dx * v.span / self.area.width.max(1.);
            v.top -= dy * v.depth / self.area.height.max(1.);
            v.restrict();
        }
    }
    pub(super) fn zoom(&mut self, factor: f64, point: Point) {
        if let Some(v) = &mut self.window
            && point.iter().all(|x| x.is_finite())
        {
            v.zoom(factor, self.area.fraction(point));
        }
    }
    pub(super) fn hit(&self, point: Point) -> Option<usize> {
        if !self.area.contains(point) {
            return None;
        }
        // Later layers win a tie, so a point on top of its own plan is
        // selected even where a different service crosses it.
        let mut picked = None;
        let mut best = 15.;
        for s in self.sections.iter().rev() {
            let distance = s.distance(point);
            if distance < best {
                best = distance;
                picked = Some(s.train);
                if distance < 0.01 {
                    break;
                }
            }
        }
        picked
    }
    pub(super) fn draw(&mut self, size: Point, data: &Snapshot, catalog: &Catalog, selected: usize, branch: usize, en: bool) -> Image {
        let [w, h] = size.map(|s| s.round().max(1.));
        let p = Pen::screen(w * 2., h * 2., 0.);
        p.scale(2., 2.);
        p.set_fill_style(BG);
        p.fill_rect(0., 0., w, h);
        p.set_font(Font::new(&["sans-serif"], 400, 12.));
        p.set_text_baseline(Baseline::Middle);
        self.sections.clear();
        self.area = Plot::new([w, h], en);
        let Some(route) = catalog.routes.get(branch) else { return p.image() };
        let window = self.window.get_or_insert_with(|| Window::hour(data.now));
        if self.branch != Some(branch) {
            window.top = 0.;
            window.depth = 1.;
            self.branch = Some(branch);
        }
        let axes = Axes { area: self.area, view: *window, length: route.length.max(1.), circular: route.circular() };
        grid(&p, axes, route, data.now, en);
        legend(&p, w, h, en);
        let roads: Vec<_> = catalog.routes.iter().map(|from| Projection::new(from, route)).collect();
        let trains = &data.trains;
        let mine = data.player;
        let order = || {
            (0..trains.len())
                .filter(move |&i| i != mine && i != selected)
                .chain((selected != mine && selected < trains.len()).then_some(selected))
                .chain((mine < trains.len()).then_some(mine))
        };
        let frame = self.area;
        p.save();
        p.begin_path();
        p.rect(frame.left - 2., frame.top - 3., frame.width + 4., frame.height + 6.);
        p.clip();
        let mut any_plan = false;
        let mut selected_visible = false;
        let mut planned = None;
        for i in order() {
            let train = &trains[i];
            let Some(road) = roads.get(train.route) else { continue };
            if matches!(road, Projection::Other) || train.calls.is_empty() {
                continue;
            }
            let start = self.sections.len();
            append_plan(&mut self.sections, axes, i, train, road, route.code == "K6");
            let path = &self.sections[start..];
            if path.is_empty() {
                continue;
            }
            any_plan = true;
            if i == selected {
                selected_visible = true;
                planned = path.iter().find_map(|s| s.height_at(axes.x(data.now)));
            }
            let (color, dash) = service(&train.kind);
            let prominent = i == selected || i == mine;
            if prominent {
                stroke(&p, path, if i == mine { MINE } else { ACTUAL }, 4., &[]);
            }
            let thin = if axes.view.span > 14_400. { 0.65 } else { 1.1 };
            stroke(&p, path, if prominent { color } else { color.alpha(0.78) }, if prominent { 2. } else { thin }, dash);
        }
        if let Some(train) = trains.get(mine)
            && let Some(road) = roads.get(train.route)
        {
            let start = self.sections.len();
            append_history(&mut self.sections, axes, mine, train, road, &catalog.routes[train.route], data.now);
            let path = &self.sections[start..];
            stroke(&p, path, BG, 4., &[]);
            stroke(&p, path, ACTUAL, 2.2, &[]);
        }
        let mut estimates = false;
        if let Some(train) = trains.get(selected)
            && let Some(road) = roads.get(train.route)
        {
            for call in &train.calls {
                if let Some(point) = axes.estimated_pass(road, call) {
                    estimates = true;
                    triangle(&p, point);
                }
            }
        }
        if axes.visible(data.now) {
            let x = axes.x(data.now);
            p.set_fill_style(NOW);
            p.fill_rect(x - 0.8, frame.top - 3., 1.6, frame.height + 6.);
            // Use the same frozen distance as the map, even when the
            // plan crosses the current-time line somewhere else.
            for i in order() {
                let train = &trains[i];
                let Some(road) = roads.get(train.route) else { continue };
                if train.pos.is_none() {
                    continue;
                }
                let Some(d) = road.position(&catalog.routes[train.route], train.d) else { continue };
                let point = [x, axes.y(d)];
                if !frame.contains(point) {
                    continue;
                }
                selected_visible |= i == selected;
                if i == selected
                    && let Some(plan) = planned
                    && (plan - point[1]).abs() > 9.
                    && !matches!(train.source, Source::Timetable | Source::Interval)
                {
                    // A hollow square marks the selected train's planned
                    // crossing, without displacing its actual position.
                    p.set_fill_style(BG);
                    p.fill_rect(x - 3., plan - 3., 6., 6.);
                    p.set_stroke_style(if i == mine { MINE } else { ACTUAL });
                    p.set_line_width(1.6);
                    p.stroke_rect(x - 3., plan - 3., 6., 6.);
                }
                marker(&p, point, train, i == mine, i == selected);
                self.sections.push(Section { train: i, from: point, to: point });
            }
        }
        p.restore();
        if estimates {
            triangle(&p, [10., 28.]);
            p.set_fill_style(ESTIMATE);
            p.fill_text(if en { "Estimated" } else { "추정" }, 18., 28., (frame.left - 21.).max(1.));
        }
        if let Some(train) = trains.get(selected)
            && let Some(road) = roads.get(train.route)
        {
            let outside = !road.serves(&catalog.routes[train.route], train);
            let notice = match (outside, train.calls.is_empty(), any_plan, en) {
                (true, _, _, true) => Some("Not on this branch"),
                (true, _, _, false) => Some("선택 열차는 다른 갈래입니다"),
                (_, true, _, true) if data.timetable_missing => Some("Timetable unavailable"),
                (_, true, _, false) if data.timetable_missing => Some("시각표를 읽을 수 없습니다"),
                (_, true, _, true) => Some("No plan for this train"),
                (_, true, _, false) => Some("선택 열차의 운행 계획 없음"),
                (_, _, false, true) => Some("No trips in this view"),
                (_, _, false, false) => Some("현재 범위에 운행 계획 없음"),
                (_, _, _, true) if !selected_visible => Some("Selected train outside view"),
                (_, _, _, false) if !selected_visible => Some("선택 열차는 화면 밖에 있습니다"),
                _ => None,
            };
            if let Some(text) = notice {
                tag(&p, text, [frame.left + frame.width / 2., frame.top + 10.], frame.width, LABEL);
            } else {
                labels(&p, axes, train, road);
            }
        }
        p.image()
    }
}

fn append_plan(out: &mut Vec<Section>, axes: Axes, id: usize, train: &Train, road: &Projection, eungam: bool) {
    let mut previous = None;
    for c in &train.calls {
        let Some(d) = road.stop(c.stop, c.d) else {
            previous = None;
            continue;
        };
        let arrival = if c.pass { c.dep } else { c.arr };
        if let (Some((point, stop)), Some(t)) = (previous, arrival) {
            // A through service at Eungam can reverse its direction and
            // change from the second visit to the first at the same place.
            if !(eungam && matches!((stop, c.stop), (6, 0) | (0, 6))) {
                axes.add(out, id, point, [t, d]);
            }
        }
        if let (Some(arr), Some(dep)) = (arrival, c.dep)
            && dep > arr
        {
            axes.add(out, id, [arr, d], [dep, d]);
        }
        previous = c.dep.map(|time| ([time, d], c.stop));
    }
}

fn append_history(out: &mut Vec<Section>, axes: Axes, id: usize, train: &Train, road: &Projection, route: &Route, now: f64) {
    let mut previous = None;
    for &[t, d] in &train.history {
        let current = road.position(route, d).filter(|_| t.is_finite() && t <= now).map(|m| [t, m]);
        if let (Some(a), Some(b)) = (previous, current) {
            axes.add(out, id, a, b);
        }
        previous = current;
    }
}

fn service(kind: &str) -> (Color, &'static [f64]) {
    if kind.contains("특급") {
        (LIMITED, &[6., 2., 1.5, 2.])
    } else if kind.contains("급행") || kind.contains("직통") {
        (EXPRESS, &[5., 2.])
    } else {
        (LOCAL, &[])
    }
}

fn stroke(p: &Pen, sections: &[Section], color: Color, width: f64, dash: &[f64]) {
    if sections.is_empty() {
        return;
    }
    p.set_stroke_style(color);
    p.set_line_width(width);
    p.set_line_dash(dash);
    p.begin_path();
    let mut last = None;
    for s in sections {
        if last != Some(s.from) {
            p.move_to(s.from[0], s.from[1]);
        }
        p.line_to(s.to[0], s.to[1]);
        last = Some(s.to);
    }
    p.stroke();
    p.set_line_dash(&[]);
}

fn triangle(p: &Pen, [x, y]: Point) {
    p.set_fill_style(BG);
    p.set_stroke_style(ESTIMATE);
    p.set_line_width(1.4);
    p.begin_path();
    p.move_to(x - 3., y - 3.5);
    p.line_to(x + 4., y);
    p.line_to(x - 3., y + 3.5);
    p.close_path();
    p.fill();
    p.stroke();
}

fn marker(p: &Pen, [x, y]: Point, train: &Train, mine: bool, selected: bool) {
    let color = if mine { MINE } else { service(&train.kind).0 };
    if selected {
        p.set_line_width(1.5);
        p.set_stroke_style(ACTUAL);
        p.begin_path();
        p.arc(x, y, 7., 0., std::f64::consts::TAU);
        p.stroke();
    }
    p.set_line_width(1.5);
    p.begin_path();
    if mine {
        p.move_to(x, y - 5.);
        p.line_to(x + 5., y);
        p.line_to(x, y + 5.);
        p.line_to(x - 5., y);
        p.close_path();
    } else {
        p.arc(x, y, 3., 0., std::f64::consts::TAU);
    }
    let estimate = matches!(train.source, Source::Timetable | Source::Interval);
    p.set_fill_style(if estimate { BG } else { color });
    p.set_stroke_style(if estimate { color } else { BG });
    p.fill();
    p.stroke();
}

fn clock(t: f64, seconds: bool) -> String {
    let n = t.floor() as i64;
    let extra = match n.div_euclid(DAY as i64) {
        1 => "+1 ",
        -1 => "−1 ",
        _ => "",
    };
    let n = n.rem_euclid(DAY as i64);
    let (h, m, s) = (n / 3600, n / 60 % 60, n % 60);
    if seconds { format!("{extra}{h:02}:{m:02}:{s:02}") } else { format!("{extra}{h:02}:{m:02}") }
}

/// Pick whole-minute or whole-second ticks, never fractions of a minute
/// labelled as if they were whole minutes.
fn step(view: Window, width: f64) -> f64 {
    let required = view.span / width.max(1.) * if view.span <= 600. { 81. } else { 62. };
    [1., 2., 5., 10., 15., 30., 60., 120., 300., 600., 900., 1800., 3600., 7200., 10800., 21600., 43200.]
        .into_iter()
        .find(|&s| s >= required)
        .unwrap_or(DAY)
}

fn ticks(view: Window, interval: f64) -> impl Iterator<Item = f64> {
    let first = (view.start / interval).ceil() * interval;
    (0..=(view.span / interval).ceil() as usize).map(move |i| first + interval * i as f64).take_while(move |&t| t <= view.start + view.span)
}

fn now_label(axes: Axes, now: f64, en: bool) -> String {
    let label = if en { "Now" } else { "지금" };
    let time = clock(now, axes.view.span <= 600.);
    if now < axes.view.start {
        format!("← {label} {time}")
    } else if !axes.visible(now) {
        format!("{label} {time} →")
    } else {
        format!("{label} {time}")
    }
}

fn grid(p: &Pen, axes: Axes, route: &Route, now: f64, en: bool) {
    let frame = axes.area;
    let view = axes.view;
    let right = frame.left + frame.width;
    let bottom = frame.top + frame.height;
    p.set_fill_style(css("#122438"));
    p.fill_rect(frame.left, frame.top, frame.width, frame.height);
    let tick = step(view, frame.width);
    // Keep midnight legible even when it lies at the right edge and the
    // preceding tick could take the space needed by the next-day label.
    let center_at = |t, half: f64| axes.x(t).max(frame.left + half).min(right - half);
    let midnight = if view.start <= DAY && DAY <= view.start + view.span {
        let half = p.measure_text(&clock(DAY, tick < 60.)).width / 2.;
        center_at(DAY, half) - half
    } else {
        f64::INFINITY
    };
    let mut last_label = -100.;
    p.set_text_align(Align::Center);
    for t in ticks(view, tick) {
        let x = axes.x(t);
        p.set_fill_style(if t == DAY { css("#587c9d") } else { css("#2b4053") });
        p.fill_rect(x, frame.top, if t == DAY { 1.5 } else { 0.7 }, frame.height);
        let value = clock(t, tick < 60.);
        let half = p.measure_text(&value).width / 2.;
        let center = center_at(t, half);
        if t < DAY && center + half + 5. >= midnight {
            continue;
        }
        if half * 2. <= frame.width && center - half > last_label + 5. {
            p.set_fill_style(if t == DAY { ACTUAL } else { LABEL });
            p.fill_text(&value, center, 11., None);
            last_label = center + half;
        }
    }
    p.set_fill_style(LABEL);
    p.set_text_align(Align::Left);
    p.fill_text(if en { "Station" } else { "역" }, 6., 11., frame.left - 12.);
    if now.is_finite() {
        let value = now_label(axes, now, en);
        let half = (p.measure_text(&value).width / 2. + 3.).min(frame.width / 2.);
        p.set_fill_style(if axes.visible(now) { NOW } else { LABEL });
        p.set_text_align(Align::Center);
        p.fill_text(&value, center_at(now, half), 29., 2. * half);
    }
    let mut previous = frame.top - 20.;
    p.set_text_align(Align::Right);
    for (i, s) in route.stops.iter().enumerate() {
        let y = axes.y(s.d);
        if y < frame.top - 0.01 || y > bottom + 0.01 {
            continue;
        }
        let edge = i == 0 || i + 1 == route.stops.len();
        if y - previous < 16. || (!edge && bottom - y < 16. && axes.y(axes.length) <= bottom + 0.01) {
            continue;
        }
        p.set_fill_style(if edge { css("#476179") } else { css("#30465c") });
        p.fill_rect(frame.left - 3., y, frame.width + 3., 0.75);
        p.set_fill_style(if edge { ACTUAL } else { LABEL });
        let name = if en && !s.en.is_empty() { &s.en } else { &s.name };
        let label = if edge && route.circular() {
            format!("{name} ↻")
        } else if route.code == "K6" && i == 6 {
            format!("{name} ②")
        } else {
            name.clone()
        };
        let width = (frame.left - 12.).max(1.);
        p.fill_text(&fit(p, &label, width), frame.left - 8., y, width);
        previous = y;
    }
    p.set_text_align(Align::Left);
}

fn fit(p: &Pen, s: &str, width: f64) -> String {
    if p.measure_text(s).width <= width {
        return s.to_owned();
    }
    let mut text = String::new();
    let max = width - p.measure_text("…").width;
    for c in s.chars() {
        text.push(c);
        if p.measure_text(&text).width > max {
            text.pop();
            break;
        }
    }
    text.push('…');
    text
}

fn legend(p: &Pen, w: f64, h: f64, en: bool) {
    let keys = if en { ["Local", "Express", "Limited", "My plan", "Actual"] } else { ["완행", "급행", "특급", "내 계획", "실제"] };
    let step = (w - 8.).max(5.) / keys.len() as f64;
    p.set_text_align(Align::Center);
    for (i, (color, name)) in [LOCAL, EXPRESS, LIMITED, MINE, ACTUAL].into_iter().zip(keys).enumerate() {
        let x = 4. + step * (i as f64 + 0.5);
        let half = (step / 4.).min(14.);
        p.begin_path();
        p.set_stroke_style(color);
        p.set_line_width(if i == 3 { 3. } else { 1.5 });
        p.set_line_dash(match i {
            1 => service("급행").1,
            2 => service("특급").1,
            _ => &[],
        });
        p.move_to(x - half, h - 21.);
        p.line_to(x + half, h - 21.);
        p.stroke();
        p.set_line_dash(&[]);
        p.set_fill_style(color);
        p.fill_text(name, x, h - 11., (step - 4.).max(1.));
    }
    p.set_text_align(Align::Left);
}

fn tag(p: &Pen, text: &str, [x, y]: Point, limit: f64, color: Color) {
    let w = (p.measure_text(text).width + 10.).min(limit);
    p.set_fill_style(BG.alpha(0.93));
    p.fill_rect(x - w / 2., y - 8., w, 16.);
    p.set_text_align(Align::Center);
    p.set_fill_style(color);
    p.fill_text(text, x, y, (w - 6.).max(1.));
    p.set_text_align(Align::Left);
}

fn labels(p: &Pen, axes: Axes, train: &Train, road: &Projection) {
    let a = axes.area;
    let mut previous = None;
    let mut last_tag = None;
    let mut last_lap = f64::NEG_INFINITY;
    for c in &train.calls {
        let Some(d) = road.stop(c.stop, c.d) else {
            previous = None;
            continue;
        };
        let arrival = if c.pass { c.dep } else { c.arr };
        if axes.circular
            && let (Some((t0, d0)), Some(t1)) = (previous, arrival)
        {
            let diff: f64 = d - d0;
            if diff.abs() > axes.length / 2. && !train.number.is_empty() {
                let remaining: f64 = if diff > 0. { d0 } else { axes.length - d0 };
                let length = axes.length - diff.abs();
                let time = if length > 0. { t0 + (t1 - t0) * remaining / length } else { t1 };
                let x = axes.x(time).max(a.left + 32.).min(a.left + a.width - 32.);
                if axes.visible(time) && x - last_lap >= 66. {
                    last_lap = x;
                    let text = format!("↻ {}", train.number);
                    for y in [axes.y(0.) + 10., axes.y(axes.length) - 10.] {
                        if a.contains([x, y]) {
                            tag(p, &text, [x, y], 64., ACTUAL);
                        }
                    }
                }
            }
        }
        previous = c.dep.map(|t| (t, d));
        if let (Some(other), Some(arr), Some(dep)) = (&c.other, arrival, c.dep) {
            let time = (arr + dep) / 2.;
            let mut x = axes.x(time) + 32.;
            if x + 29. > a.left + a.width {
                x -= 64.;
            }
            let y = axes.y(d) - 11.;
            if axes.visible(time) && a.contains([x, y]) && last_tag.is_none_or(|[u, v]: Point| (x - u).abs() > 62. || (y - v).abs() > 18.) {
                tag(p, &format!("↗ {other}"), [x, y], 58., EXPRESS);
                last_tag = Some([x, y]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::start::catalog::Stop;

    fn axes() -> Axes {
        Axes {
            area: Plot { left: 0., top: 0., width: 100., height: 100. },
            view: Window { start: 0., span: 100., overscan: 0., top: 0., depth: 1. },
            length: 100.,
            circular: false,
        }
    }
    fn route(code: &str, stops: &[(&str, f64)]) -> Route {
        Route {
            code: code.into(),
            length: stops.last().unwrap().1,
            stops: stops
                .iter()
                .map(|&(code, d)| Stop { code: code.into(), name: format!("{code}역"), en: format!("Station {code}"), d, ..Stop::default() })
                .collect(),
            ..Route::default()
        }
    }
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} != {b}");
    }
    fn close_point(a: Point, b: Point) {
        close(a[0], b[0]);
        close(a[1], b[1]);
    }

    #[test]
    fn hour_and_service_day_include_the_next_calendar_date() {
        let mut chart = Diagram { window: Some(Window::hour(DAY - 120.)), area: axes().area, ..Diagram::default() };
        let initial = chart.window.unwrap();
        assert_eq!((initial.start, initial.span), (DAY - 1920., 3600.));
        chart.zoom(3., [25., 75.]);
        let zoomed = chart.window.unwrap();
        close(zoomed.start + 0.25 * zoomed.span, initial.start + 900.);
        close(zoomed.top + 0.75 * zoomed.depth, 0.75);
        chart.pan(-10_000., 10_000.);
        let panned = chart.window.unwrap();
        close(panned.start + panned.span, OPEN + DAY);
        close(panned.top, 0.);
        chart.zoom(100., [50., 50.]);
        assert_eq!(chart.window.unwrap().span, 60.);
        chart.day();
        assert_eq!(chart.window.unwrap().start, OPEN);
        assert_eq!(chart.window.unwrap().span, DAY);
        assert_eq!(clock(DAY - 1., true), "23:59:59");
        assert_eq!(clock(DAY + 21., true), "+1 00:00:21");
        assert_eq!(clock(DAY + 7200., false), "+1 02:00");
        chart.reset();
        assert!(chart.window.is_none());
    }

    #[test]
    fn zoom_and_vertical_drag_preserve_the_frozen_second_near_three_am() {
        for now in [OPEN, OPEN + 10.25, OPEN + DAY - 10.25, OPEN + DAY - 0.01] {
            let mut chart = Diagram { window: Some(Window::hour(now)), area: axes().area, ..Diagram::default() };
            chart.pan(0., -1.);
            close(chart.window.unwrap().start, now - 1800.);
            chart.zoom(1.5, [50., 50.]);
            let zoomed = chart.window.unwrap();
            close(zoomed.start + zoomed.span / 2., now);
            chart.zoom(1. / 1.5, [50., 50.]);
            close(chart.window.unwrap().start, now - 1800.);
            chart.zoom(0.001, [50., 50.]);
            let day = chart.window.unwrap();
            close(day.start, OPEN);
            close(day.span, DAY);
        }
    }

    #[test]
    fn midnight_is_one_tick_and_panning_points_back_to_the_frozen_second() {
        let mut axis = Axes { view: Window::hour(DAY - 0.125), ..axes() };
        for width in [210., 338., 712., 1080.] {
            let interval = step(axis.view, width);
            assert_eq!(ticks(axis.view, interval).filter(|&t| t == DAY).count(), 1);
        }
        axis.view.zoom(10., [0.5, 0.5]);
        assert_eq!(now_label(axis, DAY - 0.125, true), "Now 23:59:59");
        assert_eq!(now_label(axis, DAY, false), "지금 +1 00:00:00");
        assert_eq!(now_label(axis, DAY - 300., false), "← 지금 23:55:00");
        assert_eq!(now_label(axis, DAY + 300., true), "Now +1 00:05:00 →");
    }

    #[test]
    fn a_lap_crossing_midnight_keeps_a_single_selection_and_never_cuts_across_the_diagram() {
        let axis = Axes { view: Window::hour(DAY), circular: true, ..axes() };
        let mut drawn = Vec::new();
        axis.add(&mut drawn, 12, [DAY - 30., 98.], [DAY + 30., 2.]);
        assert_eq!(drawn.len(), 2);
        close_point(drawn[0].to, [50., 100.]);
        close_point(drawn[1].from, [50., 0.]);
        let graph = Diagram { area: axis.area, sections: drawn, ..Diagram::default() };
        assert_eq!(graph.hit([50., 100.]), Some(12));
        assert_eq!(graph.hit([50., 0.]), Some(12));
        assert_eq!(graph.hit([50., 50.]), None);
    }

    #[test]
    fn mark_only_visible_estimated_passages_on_the_selected_road() {
        let axis = axes();
        let mut call = Call { pass: true, estimated: true, dep: Some(55.), d: 41., ..Call::default() };
        close_point(axis.estimated_pass(&Projection::Same, &call).unwrap(), [55., 41.]);
        assert_eq!(axis.estimated_pass(&Projection::Other, &call), None);
        call.estimated = false;
        assert_eq!(axis.estimated_pass(&Projection::Same, &call), None);
        call.estimated = true;
        call.pass = false;
        assert_eq!(axis.estimated_pass(&Projection::Same, &call), None);
        call.pass = true;
        for dep in [None, Some(-1.), Some(100.), Some(f64::NAN)] {
            call.dep = dep;
            assert_eq!(axis.estimated_pass(&Projection::Same, &call), None);
        }
    }

    #[test]
    fn a_trip_after_the_junction_does_not_serve_the_other_branch() {
        let main = route("K1", &[("140", 0.), ("141", 120.), ("142", 300.)]);
        let fork = route("K1S", &[("140", 0.), ("141", 120.), ("P142", 240.), ("P143", 455.)]);
        let road = Projection::new(&fork, &main);
        let mut train =
            Train { calls: vec![Call { stop: 2, d: 240., ..Call::default() }, Call { stop: 3, d: 455., ..Call::default() }], ..Train::default() };
        assert!(!road.serves(&fork, &train));
        train.calls[0].stop = 1;
        train.calls[0].d = 120.;
        assert!(road.serves(&fork, &train));
        train.calls.clear();
        train.pos = Some([0., 0.]);
        train.d = 80.;
        assert!(road.serves(&fork, &train));
        train.d = 180.;
        assert!(!road.serves(&fork, &train));
    }

    #[test]
    fn crossings_of_the_circle_resume_at_the_same_second_in_either_direction() {
        let axis = Axes { circular: true, ..axes() };
        for (start, end, seam, other) in [(90., 10., 100., 0.), (10., 90., 0., 100.)] {
            let mut drawn = vec![];
            axis.add(&mut drawn, 4, [10., start], [80., end]);
            assert_eq!(drawn.len(), 2);
            close_point(drawn[0].to, [45., seam]);
            close_point(drawn[1].from, [45., other]);
            assert!(drawn.iter().all(|line| line.train == 4));
            let chart = Diagram { area: axis.area, sections: drawn, ..Diagram::default() };
            assert_eq!(chart.hit([45., 50.]), None);
            assert_eq!(chart.hit([45., seam]), Some(4));
            assert_eq!(chart.hit([45., other]), Some(4));
        }
    }

    #[test]
    fn service_crossing_both_edges_is_visible_only_in_the_window() {
        let mut drawn = vec![];
        let axis = axes();
        axis.add(&mut drawn, 0, [-10., 0.], [110., 60.]);
        axis.add(&mut drawn, 1, [100., 70.], [107., 80.]);
        axis.add(&mut drawn, 2, [-5., 20.], [0., 30.]);
        assert_eq!(drawn.len(), 1);
        close_point(drawn[0].from, [0., 5.]);
        close_point(drawn[0].to, [100., 55.]);
        assert!(!axis.visible(100.));
        assert!(axis.visible(0.));
    }

    #[test]
    fn arrival_departure_gives_a_dwell_and_a_pass_does_not() {
        let trip = Train {
            calls: vec![
                Call { stop: 0, d: 0., dep: Some(10.), ..Call::default() },
                Call { stop: 1, d: 30., dep: Some(40.), pass: true, ..Call::default() },
                Call { stop: 2, d: 75., arr: Some(70.), dep: Some(78.), ..Call::default() },
                Call { stop: 3, d: 100., arr: Some(90.), ..Call::default() },
            ],
            ..Train::default()
        };
        let mut drawn = vec![];
        append_plan(&mut drawn, axes(), 8, &trip, &Projection::Same, false);
        assert_eq!(drawn.len(), 4);
        close_point(drawn[0].to, [40., 30.]);
        assert_eq!(drawn[1].from, drawn[0].to);
        close_point(drawn[2].from, [70., 75.]);
        close_point(drawn[2].to, [78., 75.]);
        close(drawn[2].height_at(74.).unwrap(), 75.);
        assert_eq!(drawn[2].height_at(drawn[2].to[0]), None);
        close(drawn[3].height_at(84.).unwrap(), 87.5);
        assert_eq!(drawn[3].from, drawn[2].to);
    }

    #[test]
    fn eungam_turn_does_not_connect_the_two_visits_diagonally() {
        let trip = Train {
            calls: vec![
                Call { stop: 6, d: 90., dep: Some(10.), ..Call::default() },
                Call { stop: 0, d: 0., arr: Some(15.), dep: Some(17.), ..Call::default() },
                Call { stop: 1, d: 25., arr: Some(50.), ..Call::default() },
            ],
            ..Train::default()
        };
        let mut drawn = vec![];
        append_plan(&mut drawn, axes(), 0, &trip, &Projection::Same, true);
        assert_eq!(drawn.len(), 2);
        close_point(drawn[0].from, [15., 0.]);
        close_point(drawn[1].to, [50., 25.]);
    }

    #[test]
    fn branches_share_only_segments_with_matching_stations() {
        let main = route("K1", &[("100", 0.), ("101", 100.), ("102", 300.), ("103", 460.)]);
        let fork = route("K1S", &[("101", 0.), ("102", 400.), ("P103", 500.)]);
        let projection = Projection::new(&fork, &main);
        assert_eq!(projection.position(&fork, 0.), Some(100.));
        assert_eq!(projection.position(&fork, 200.), Some(200.));
        assert_eq!(projection.position(&fork, 400.), Some(300.));
        assert_eq!(projection.position(&fork, 401.), None);
        assert_eq!(projection.stop(2, 500.), None);
        let apart = route("K1D", &[("101", 0.), ("D102", 400.)]);
        assert!(matches!(Projection::new(&apart, &main), Projection::Other));
    }

    #[test]
    fn a_gap_in_recorded_travel_is_never_filled_in_from_the_timetable() {
        let route = route("K1", &[("100", 0.), ("101", 100.)]);
        let train = Train { history: vec![[0., 0.], [5., 8.], [f64::NAN; 2], [25., 30.], [40., 44.], [99., 97.]], ..Train::default() };
        let mut drawn = vec![];
        append_history(&mut drawn, axes(), 0, &train, &Projection::Same, &route, 55.);
        assert_eq!(drawn.len(), 2);
        close_point(drawn[0].to, [5., 8.]);
        close_point(drawn[1].from, [25., 30.]);
        close_point(drawn[1].to, [40., 44.]);
    }

    #[test]
    fn the_small_view_keeps_the_measured_point_even_when_it_is_behind_schedule() {
        let catalog = Catalog::new(vec![route("K1", &[("100", 0.), ("101", 1000.)])]);
        let now = 13. * 3600.;
        let data = Snapshot {
            now,
            trains: vec![Train {
                route: 0,
                source: Source::Player,
                pos: Some([0., 0.]),
                d: 250.,
                calls: vec![
                    Call { stop: 0, d: 0., dep: Some(now - 300.), ..Call::default() },
                    Call { stop: 1, d: 1000., arr: Some(now + 300.), ..Call::default() },
                ],
                ..Train::default()
            }],
            ..Snapshot::default()
        };
        let mut diagram = Diagram::default();
        for (w, h, en) in [(320., 352., false), (320., 352., true), (368., 272., true)] {
            let image = diagram.draw([w, h], &data, &catalog, 0, 0, en);
            assert_eq!([image.width(), image.height()], [(w * 2.) as usize, (h * 2.) as usize]);
            let a = diagram.area;
            let here = [a.left + a.width / 2., a.top + a.height * 0.25];
            assert_eq!(diagram.hit(here), Some(0));
            close_point(diagram.sections.last().unwrap().from, here);
            assert_eq!(diagram.hit([1., here[1]]), None);
        }
    }
}
