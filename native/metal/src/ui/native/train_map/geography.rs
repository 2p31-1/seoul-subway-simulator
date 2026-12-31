//! The same projected metres as the start screen, without moving that screen.
use super::{Role, Snapshot, Train, kind, name, tr};
use crate::{
    canvas::{color::{Color, css}, pen::{Baseline, Font, Pen}, surface::Image},
    start::{catalog::{Catalog, Route}, map::{Map, place}},
};

type Point = [f64; 2];

#[cfg(feature = "map-test")]
thread_local! {
    static PAINT: std::cell::Cell<[u64; 10]> = const { std::cell::Cell::new([0; 10]) };
}

/// Read and reset the current test thread only. No images or identifiers.
#[cfg(feature = "map-test")]
pub fn take_first_paint() -> [u64; 10] {
    PAINT.with(|a| a.take())
}

#[derive(Default)]
pub(super) struct Geography {
    size: Point,
    center: Point,
    scale: f64,
    minimum: f64,
    follow: Option<Point>,
    whole: bool,
    marks: Vec<(usize, Point)>,
    // A board owns one frozen snapshot. The ground direction of a train never
    // changes when panning the map, rotating the screen or changing tabs.
    headings: Vec<Option<Point>>,
}

impl Geography {
    pub(super) fn reset(&mut self) {
        self.whole = true;
        self.follow = None;
    }

    pub(super) fn near(&mut self, pos: Option<Point>) {
        self.follow = pos;
        self.whole = false;
    }

    pub(super) fn pan(&mut self, dx: f64, dy: f64) {
        if self.scale <= 0. { return; }
        self.center[0] -= dx / self.scale;
        self.center[1] -= dy / self.scale;
        self.whole = false;
    }

    pub(super) fn zoom(&mut self, factor: f64, at: Point) {
        if self.scale <= 0. || !factor.is_finite() || factor <= 0. { return; }
        let next = (self.scale * factor).clamp(self.minimum, 1.);
        for (i, p) in at.into_iter().enumerate() {
            self.center[i] += (p - self.size[i] * 0.5) * (self.scale.recip() - next.recip());
        }
        self.scale = next;
        self.whole = false;
    }

    fn frame(&mut self, size: Point, data: &Snapshot, catalog: &Catalog) {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let paths = data.routes.iter().flat_map(|&r| {
            let route = &catalog.routes[r];
            route.path.iter().copied().chain(route.stops.iter().map(|s| [s.x, s.y]))
        });
        for pos in paths.chain(data.trains.iter().filter_map(|t| t.pos)) {
            for i in 0..2 {
                lo[i] = lo[i].min(pos[i]);
                hi[i] = hi[i].max(pos[i]);
            }
        }
        if !lo[0].is_finite() { lo = [0.; 2]; hi = [0.; 2]; }
        // Reserve a clear strip for the permanent map credit.
        self.minimum = ((size[0] - 36.).max(1.) / (hi[0] - lo[0]).max(1.))
            .min((size[1] - 72.).max(1.) / (hi[1] - lo[1]).max(1.)).min(0.25);
        if self.whole || self.scale <= 0. {
            self.whole = true;
            self.center = [(hi[0] + lo[0]) / 2., (hi[1] + lo[1]) / 2. + 9. / self.minimum];
            self.scale = self.minimum;
        }
        self.size = size;
        if let Some(center) = self.follow.take() {
            self.center = center;
            self.scale = self.minimum.max(size[0].min(size[1]) / 3500.);
            self.whole = false;
        }
    }

    fn point(&self, [x, y]: Point) -> Point {
        [(x - self.center[0]) * self.scale + self.size[0] * 0.5,
         (y - self.center[1]) * self.scale + self.size[1] * 0.5]
    }

    pub(super) fn hit(&self, [x, y]: Point) -> Vec<usize> {
        let mut hits: Vec<_> = self.marks.iter().filter_map(|&(i, [u, v])| {
            let distance = (x - u).hypot(y - v);
            (distance <= 22.).then_some((distance, i))
        }).collect();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let cutoff = hits.first().map_or(0., |h| h.0 + 7.);
        hits.into_iter().take_while(|h| h.0 <= cutoff).map(|h| h.1).collect()
    }

    pub(super) fn draw(&mut self, size: Point, data: &Snapshot, catalog: &Catalog, map: &Map, selected: usize, branch: usize, en: bool) -> Image {
        #[cfg(feature = "map-test")]
        let start = std::time::Instant::now();
        self.frame(size, data, catalog);
        let [w, h] = size;
        let p = Pen::screen(w * 2., h * 2., 0.);
        p.scale(2., 2.);
        #[cfg(feature = "map-test")]
        let ground = std::time::Instant::now();
        map.train_background(&p, catalog, &data.routes, branch, self.center, self.scale, size);
        #[cfg(feature = "map-test")]
        let stations = std::time::Instant::now();
        p.set_text_baseline(Baseline::Middle);
        let visible = |[x, y]: Point| (0. ..=w).contains(&x) && (0. ..=h).contains(&y);
        let mut stops = Vec::new();
        for &i in &data.routes {
            let r = &catalog.routes[i];
            for (j, s) in r.stops.iter().enumerate() {
                let at = self.point([s.x, s.y]);
                if !visible(at) || r.circular() && j + 1 == r.stops.len() { continue; }
                let terminal = j == 0 || j + 1 == r.stops.len();
                let priority = if terminal { 0 } else if i == branch && j % 4 == 0 { 1 } else if i == branch { 2 } else { 3 };
                stops.push((priority, at, name(r, j, en)));
                p.begin_path();
                p.arc(at[0], at[1], if terminal { 4. } else { 2.8 }, 0., std::f64::consts::TAU);
                p.set_fill_style(css("#eff6fe"));
                p.fill();
                p.set_line_width(1.);
                p.set_stroke_style(css("#0d253e"));
                p.stroke();
            }
        }
        #[cfg(feature = "map-test")]
        let trains = std::time::Instant::now();
        self.marks.clear();
        self.headings.resize(data.trains.len(), None);
        for (i, t) in data.trains.iter().enumerate() {
            if let Some(at) = t.pos.map(|pos| self.point(pos)).filter(|&pos| visible(pos)) {
                self.marks.push((i, at));
            }
        }
        let rank = |i: usize| if i == data.player { 0 } else if i == selected { 1 } else {
            match data.trains[i].role {
                Role::Ahead | Role::Behind => 2,
                Role::Meeting | Role::Passing => 3,
                _ => 4,
            }
        };
        self.marks.sort_by_key(|&(i, _)| rank(i));
        let mut occupied = vec![[w - 202., h - 21., w, h]];
        for &(i, [x, y]) in self.marks.iter().rev() {
            let t = &data.trains[i];
            let ink = color(t);
            let mine = i == data.player;
            let size = if mine { 9. } else if i == selected { 8. } else { 5.5 };
            let [a, b] = *self.headings[i].get_or_insert_with(|| heading(&catalog.routes[t.route], t));
            if i == selected {
                p.begin_path();
                p.arc(x, y, size + 3., 0., std::f64::consts::TAU);
                p.set_stroke_style(css("#ffffff"));
                p.set_line_width(2.);
                p.stroke();
            }
            let point = |u: f64, v: f64| [x + size * (u * a - v * b), y + size * (u * b + v * a)];
            p.begin_path();
            let [u, v] = point(1.3, 0.);
            p.move_to(u, v);
            for [u, v] in [point(-0.8, -0.85), point(if mine { -1.2 } else { -0.4 }, 0.), point(-0.8, 0.85)] {
                p.line_to(u, v);
            }
            p.close_path();
            p.set_fill_style(ink);
            p.fill();
            p.set_line_width(if mine { 2. } else { 1. });
            p.set_stroke_style(css(if mine { "#ffffff" } else { "#101925" }));
            p.stroke();
            occupied.push([x - size, y - size, x + size, y + size]);
        }
        #[cfg(feature = "map-test")]
        let text = std::time::Instant::now();
        let mut label = |[x, y]: Point, text: &str, color: Color, important: bool| {
            p.set_font(Font::new(&["sans-serif"], if important { 700 } else { 500 }, if important { 13. } else { 12. }));
            let width = p.measure_text(text).width;
            let middle = (x - width * 0.5).clamp(3., (w - width - 3.).max(3.));
            let places = [[x + 14., y - 9.], [x - 14. - width, y - 9.], [middle, y - 32.], [middle, y + 13.]];
            if let Some([u, v]) = place(&places, width, size, &occupied, &[], false) {
                occupied.push([u, v, u + width, v + 19.]);
                p.set_line_width(3.);
                p.set_stroke_style(css("#0d1829"));
                p.stroke_text(text, u, v + 9., None);
                p.set_fill_style(color);
                p.fill_text(text, u, v + 9., None);
                true
            } else {
                false
            }
        };
        for &(i, at) in &self.marks {
            let t = &data.trains[i];
            let role = match t.role {
                Role::Player => tr(en, "내 열차", "Mine"),
                Role::Ahead => tr(en, "앞", "Ahead"),
                Role::Behind => tr(en, "뒤", "Behind"),
                Role::Meeting => tr(en, "맞은편", "Oncoming"),
                Role::Passing => tr(en, "추월", "Overtaking"),
                _ => "",
            };
            if matches!(t.role, Role::Ahead | Role::Behind)
                && let Some(text) = spacing(t, role, en)
                && label(at, &text, color(t), true)
            {
                continue;
            }
            let text = if self.scale > 0.03 || i == selected {
                super::title(t, catalog, en)
            } else if role.is_empty() {
                format!("{} {}", t.number, kind(t, en))
            } else { role.into() };
            if !label(at, &text, color(t), rank(i) <= 2) && !role.is_empty() && text != role {
                label(at, role, color(t), true);
            }
        }
        stops.sort_by_key(|s| s.0);
        let mut names = Vec::new();
        for (priority, [x, y], text) in stops {
            if names.iter().any(|&(s, u, v): &(&str, f64, f64)| s == text && (x - u).hypot(y - v) < 10.) { continue; }
            label([x, y], text, css("#d7e4f4"), priority == 0);
            names.push((text, x, y));
        }
        p.set_fill_style(css("#0a1526e6"));
        p.fill_rect(w - 197., h - 20., 197., 20.);
        p.set_font(Font::new(&["sans-serif"], 500, 11.));
        p.set_fill_style(css("#d6e3ef"));
        p.fill_text("© OpenStreetMap contributors", w - 187., h - 10., 183.);
        #[cfg(feature = "map-test")]
        let finish = std::time::Instant::now();
        let result = p.image();
        #[cfg(feature = "map-test")]
        {
            let times = [start, ground, stations, trains, text, finish, std::time::Instant::now()];
            PAINT.with(|a| {
                let mut values = a.get();
                values[0] += 1;
                for (i, two) in times.windows(2).enumerate() {
                    values[i + 1] += two[1].duration_since(two[0]).as_micros() as u64;
                }
                values[7] += self.marks.len() as u64;
                a.set(values);
            });
        }
        result
    }
}

fn spacing(t: &Train, role: &str, en: bool) -> Option<String> {
    let distance = t.gap.map(|d| format!(" {d:.0} m"));
    let time = t.headway.map(|s| format!(" · {} {s:.0}{}", tr(en, "계획", "Sched."), tr(en, "초", "s")));
    if distance.is_none() && time.is_none() { return None; }
    Some(format!("{role}{}{}", distance.unwrap_or_default(), time.unwrap_or_default()))
}

fn color(t: &Train) -> Color {
    if t.role == Role::Player { return css("#ffdf74"); }
    if t.kind.contains("특급") { css("#cb9cff") }
    else if t.kind.contains("급행") || t.kind.contains("직통") { css("#ffa766") }
    else { css("#56d3c6") }
}

/// Use the local tangent of the actual route, including bends between calls.
fn heading(r: &Route, t: &Train) -> Point {
    closest::<true>(r, t)
}

fn closest<const PRUNE: bool>(r: &Route, t: &Train) -> Point {
    let mut best = f64::INFINITY;
    let mut dir = [1., 0.];
    let Some([x, y]) = t.pos else { return dir; };
    #[cfg(feature = "map-test")]
    let mut solved = 0;
    for pair in r.path.windows(2) {
        let [u, v] = pair[0];
        // If both endpoints lie outside the same edge of the square
        // enclosing the current best radius, so does the whole segment.
        // Keep ties and a micrometre of rounding margin in the full search.
        let reach = best + 1e-6;
        if PRUNE && ((u > x + reach && pair[1][0] > x + reach)
            || (u < x - reach && pair[1][0] < x - reach)
            || (v > y + reach && pair[1][1] > y + reach)
            || (v < y - reach && pair[1][1] < y - reach))
        {
            continue;
        }
        #[cfg(feature = "map-test")]
        { solved += 1; }
        let (a, b) = (pair[1][0] - u, pair[1][1] - v);
        let len = a.hypot(b);
        if len < 1e-6 { continue; }
        let along = (((x - u) * a + (y - v) * b) / (len * len)).clamp(0., 1.);
        let dist = (x - u - along * a).hypot(y - v - along * b);
        if dist < best {
            best = dist;
            dir = [a / len, b / len];
        }
    }
    #[cfg(feature = "map-test")]
    if PRUNE {
        PAINT.with(|a| {
            let mut values = a.get();
            values[8] += r.path.len().saturating_sub(1) as u64;
            values[9] += solved;
            a.set(values);
        });
    }
    if t.dir < 0 { dir.map(|x| -x) } else { dir }
}

/// Separate from the timed opening. Match the original full search exactly.
#[cfg(feature = "map-test")]
pub fn compare_headings(catalog: &Catalog, data: &Snapshot) -> (usize, u128, u128) {
    let rows = data.trains.iter().filter(|t| t.pos.is_some());
    let start = std::time::Instant::now();
    let reference: Vec<_> = rows.clone().map(|t| closest::<false>(&catalog.routes[t.route], t)).collect();
    let middle = std::time::Instant::now();
    let current: Vec<_> = rows.map(|t| closest::<true>(&catalog.routes[t.route], t)).collect();
    let end = std::time::Instant::now();
    assert_eq!(current, reference);
    (current.len(), middle.duration_since(start).as_micros(), end.duration_since(middle).as_micros())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tangent_keeps_ties_turns_and_degenerate_sections() {
        let r = Route { path: vec![
            [0., 0.], [0., 0.], [20., 0.], [30., 10.],
            [500., 900.], [1., 1.], [0., 1.], [0., 0.],
        ], ..Route::default() };
        for dir in [-1, 1] {
            for pos in [[0., 0.], [0.5, 0.5], [20., 0.], [130., 213.], [1e-8, 1e-9]] {
                let train = Train { pos: Some(pos), dir, ..Train::default() };
                assert_eq!(heading(&r, &train), closest::<false>(&r, &train));
            }
        }
    }
    #[test]
    fn zoom_keeps_the_ground_under_the_finger() {
        let mut g = Geography { center: [100., 200.], size: [320., 400.], scale: 0.01, minimum: 0.001, ..Default::default() };
        let at = [3400., -2500.];
        let before = g.point(at);
        g.zoom(1.7, before);
        let after = g.point(at);
        assert!((before[0] - after[0]).hypot(before[1] - after[1]) < 1e-9);
        g.pan(18., -9.);
        assert!((g.point(at)[0] - before[0] - 18.).abs() < 1e-9);
    }
    #[test]
    fn nearby_markers_are_all_available_without_moving_them() {
        let g = Geography { marks: vec![(4,[20., 30.]), (5,[21., 30.]), (1,[60., 30.])], ..Default::default() };
        assert_eq!(g.hit([20., 30.]), vec![4, 5]);
        assert!(g.hit([90., 30.]).is_empty());
    }
    #[test]
    fn spacing_labels_never_turn_a_distance_into_a_time() {
        let mut t = Train::default();
        assert_eq!(spacing(&t, "뒤", false), None);
        t.gap = Some(476.);
        assert_eq!(spacing(&t, "뒤", false).as_deref(), Some("뒤 476 m"));
        t.headway = Some(90.);
        assert_eq!(spacing(&t, "Ahead", true).as_deref(), Some("Ahead 476 m · Sched. 90s"));
    }
}
