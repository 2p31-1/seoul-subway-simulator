//! The map of all lines, as src/seoul/map.ts draws it.
use super::catalog::{Catalog, Pick, Route};
use crate::canvas::{
    color::{Color, css},
    pen::{Cap, Font, Join, Outline, Pen, Stack},
    surface::{Image, Surface},
};
use std::{collections::HashMap, sync::{Arc, Mutex, mpsc}, thread};

const SANS: Stack = &["sans-serif"];
/// Lines 1 to 9.
const COLORS: [&str; 10] = ["", "#438aff", "#18c56a", "#ff8c36", "#34c4f1", "#aa83ef", "#d98243", "#a4b63d", "#fc578b", "#d6b477"];
fn color(r: &Route) -> Color {
    let digit = (r.code.as_bytes()[1] as char).to_digit(10);
    digit.map_or_else(|| Color::parse(&r.color).unwrap_or(Color::WHITE), |d| css(COLORS[d as usize]))
}

/// A station marker which can be pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub route: usize,
    pub stop: usize,
    pub x: f64,
    pub y: f64,
}
type Box4 = [f64; 4];

/// The first place in the window for a name of this width which is free of what
/// is `occupied` and covers no marker of the `others`. One which `must` be seen
/// may cover such a marker when there is no better place.
pub(crate) fn place(places: &[[f64; 2]], width: f64, window: [f64; 2], occupied: &[Box4], others: &[[f64; 2]], must: bool) -> Option<[f64; 2]> {
    let mut second = None;
    for &[left, top] in places {
        let (right, below) = (left + width, top + 19.);
        if left < 2. || top < 0. || right > window[0] - 2. || below > window[1] {
            continue;
        }
        if occupied.iter().any(|b| left < b[2] + 3. && right > b[0] - 3. && top < b[3] && below > b[1]) {
            continue;
        }
        if !others.iter().any(|&[x, y]| left < x + 5. && right > x - 5. && top < y + 4. && below > y - 4.) {
            return Some([left, top]);
        }
        second = second.or(Some([left, top]));
    }
    second.filter(|_| must)
}

/// Side of the squares, in metres, whose roads are drawn together.
const TILE: f64 = 6000.;
/// Lines of one kind near each other.
struct Tile {
    path: Outline,
    bounds: Box4,
}
/// The same lines in squares, so that those out of sight cost nothing.
fn tiles(lines: &[Vec<[f64; 2]>]) -> Vec<Tile> {
    let mut all: HashMap<[i64; 2], Tile> = HashMap::new();
    for line in lines {
        let Some(&[x, y]) = line.first() else { continue };
        let empty = || Tile { path: Outline::default(), bounds: [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY] };
        let tile = all.entry([(x / TILE).floor() as i64, (y / TILE).floor() as i64]).or_insert_with(empty);
        for (i, &[x, y]) in line.iter().enumerate() {
            if i == 0 { tile.path.move_to(x, y) } else { tile.path.line_to(x, y) }
            let b = tile.bounds;
            tile.bounds = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
    }
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by_key(|t| t.0);
    all.into_iter().map(|t| t.1).collect()
}

/// Roads, rivers and lines of a larger area than the window shows. Dragging
/// only moves it, because drawing it takes a while.
struct Base {
    pixels: Surface,
    job: Job,
}
/// What a base shows.
struct Job {
    center: [f64; 2],
    zoom: f64,
    size: [f64; 2],
    ratio: f64,
    route: usize,
    /// Lines from back to front: which, whether related to the chosen one, color.
    order: Vec<(usize, bool, Color)>,
}
/// Roads by width, then small and large rivers, and the lines.
struct Ground {
    layers: Vec<Vec<Tile>>,
    lines: Vec<Outline>,
}
impl Ground {
    fn draw(&self, job: Job) -> Base {
        let [w, h] = job.size;
        let p = Pen::screen((w * job.ratio).round(), (h * job.ratio).round(), 0.);
        p.set_transform(job.ratio, 0., 0., job.ratio, 0., 0.);
        self.paint(&p, &job, true);
        Base { pixels: p.into_surface(), job }
    }
    fn paint(&self, p: &Pen, job: &Job, roads: bool) {
        let (z, [w, h]) = (job.zoom, job.size);
        p.set_fill_style(css("#101b28"));
        p.fill_rect(0., 0., w, h);
        p.translate(w / 2. - job.center[0] * z, h / 2. - job.center[1] * z);
        p.scale(z, z);
        p.set_line_join(Join::Round);
        p.set_line_cap(Cap::Round);
        let widths = [0.8, 1.55, (z * 68.).max(2.), (z * 810.).max(4.)];
        let layers = self.layers.iter().zip(widths).zip(["#1b2a39", "#223343", "#1d405e", "#1b435f"]);
        for ((layer, width), ink) in layers.skip(if roads { 0 } else { 2 }) {
            p.set_line_width(width / z);
            p.set_stroke_style(css(ink));
            // What can be seen, with half of the width of a line around.
            let (u, v) = ((w / 2. + width) / z, (h / 2. + width) / z);
            let [x, y] = job.center;
            for t in layer {
                let b = t.bounds;
                if b[0] < x + u && b[2] > x - u && b[1] < y + v && b[3] > y - v {
                    p.stroke_path(&t.path);
                }
            }
        }
        for &(i, near, ink) in &job.order {
            let active = i == job.route;
            p.set_stroke_style(css("#0b1623"));
            p.set_line_width(if active { 9. } else { 5. } / z);
            p.stroke_path(&self.lines[i]);
            let alpha = if active { 255. } else if near { 220. } else { 172. };
            p.set_stroke_style(ink.alpha(alpha / 255.));
            p.set_line_width(if active { 5.4 } else if near { 3.5 } else { 2.65 } / z);
            p.stroke_path(&self.lines[i]);
        }
    }
}
/// Draws bases on a thread of its own, one after the other.
struct Painter {
    ground: Arc<Mutex<Ground>>,
    jobs: mpsc::Sender<Job>,
    bases: mpsc::Receiver<Base>,
    /// Jobs whose base did not come back yet.
    open: usize,
}
impl Painter {
    fn new(ground: Ground) -> Self {
        // Both maps use the same paths. A Core Graphics path may travel
        // between threads, but is never drawn on two threads at once.
        let paths = Arc::new(Mutex::new(ground));
        let ground = Arc::clone(&paths);
        let (jobs, orders) = mpsc::channel();
        let (done, bases) = mpsc::channel();
        let work = move || {
            for job in orders {
                if done.send(ground.lock().unwrap().draw(job)).is_err() {
                    break;
                }
            }
        };
        thread::Builder::new().name("map".into()).spawn(work).expect("지도 스레드");
        Self { ground: paths, jobs, bases, open: 0 }
    }
    fn begin(&mut self, job: Job) {
        self.jobs.send(job).expect("지도 스레드");
        self.open += 1;
    }
    /// A finished base, if there is one.
    fn take(&mut self) -> Option<Base> {
        let base = self.bases.try_recv().ok()?;
        self.open -= 1;
        Some(base)
    }
    /// Draw this now. Older jobs are of no use any more.
    fn wait(&mut self, job: Job) -> Base {
        self.begin(job);
        loop {
            let base = self.bases.recv().expect("지도 스레드");
            self.open -= 1;
            if self.open == 0 {
                return base;
            }
        }
    }
}

pub struct Map {
    center: [f64; 2],
    zoom: f64,
    size: [f64; 2],
    ratio: f64,
    grid: f64,
    pick: Pick,
    /// The train, while a trip waits.
    player: Option<[f64; 2]>,
    /// Controls over the map: left, top, right, bottom.
    controls: Vec<Box4>,
    /// Nobody moved it since it was opened.
    fresh: bool,
    hits: Vec<Hit>,
    painter: Painter,
    base: Option<Base>,
    /// A drag or the wheel goes on: an older base will do for the moment.
    moving: bool,
    /// Wait for a fitting base instead of showing an older one meanwhile, so
    /// that a picture only depends on what was done before.
    pub patient: bool,
    /// The picture came from a base which does not fit exactly.
    coarse: bool,
    image: Option<(Image, u64)>,
    version: u64,
    tags: HashMap<Tag, Image>,
}
/// Route, stop, rank and the place between two pixels, in 1/64.
type Tag = (usize, usize, u8, [u8; 2]);
/// Pixels around a name for its dark edge.
const TAG: f64 = 6.;
/// Letters of other lines, of the same line and of the chosen route.
fn tag_font(rank: u8) -> Font {
    Font::new(SANS, if rank > 0 { 700 } else { 400 }, if rank == 2 { 13. } else { 12. })
}
fn tag(name: &str, rank: u8, width: f64, rest: [f64; 2], ratio: f64, spacing: f64) -> Image {
    let p = Pen::screen((width * ratio).ceil() + 2. * TAG + 2., (19. * ratio).ceil() + 2. * TAG + 2., spacing);
    p.set_transform(ratio, 0., 0., ratio, TAG + rest[0], TAG + rest[1]);
    p.set_font(tag_font(rank));
    p.set_line_width(3.);
    p.set_stroke_style(css("#111d29"));
    p.stroke_text(name, 0., 14., None);
    p.set_fill_style(css(["#b5c6d5", "#e3ecfa", "#fff"][usize::from(rank)]));
    p.fill_text(name, 0., 14., None);
    p.image()
}
/// How far a base reaches over the window on each side, in whole points.
fn margin(side: f64) -> f64 {
    (side / 4.).round()
}
/// Between letters, like the text around the map. Chromium hands it to the
/// canvas in pixels of the screen.
const SPACING: f64 = -0.35;
/// What the first map shows in the middle, in metres.
const OVERVIEW: [f64; 2] = [900., 2850.];
impl Map {
    /// Draw the paused line and its branches without changing the start
    /// screen's camera, station selection, jobs or cached pictures.
    pub(crate) fn train_background(&self, p: &Pen, catalog: &Catalog, routes: &[usize], route: usize, center: [f64; 2], zoom: f64, size: [f64; 2]) {
        let mut order: Vec<_> = routes.iter().copied().map(|i| (i, true, color(&catalog.routes[i]))).collect();
        order.sort_by_key(|&(i, ..)| i == route);
        p.save();
        self.painter.ground.lock().unwrap().paint(p, &Job { center, zoom, size, ratio: 1., route, order }, false);
        p.restore();
    }
    /// `ground` is data/seoul-map.json.
    pub fn new(catalog: &Catalog, ground: &[Vec<Vec<[f64; 2]>>], pick: Pick) -> Self {
        let outline = |points: &[[f64; 2]]| {
            let mut path = Outline::default();
            for (i, &[x, y]) in points.iter().enumerate() {
                if i == 0 { path.move_to(x, y) } else { path.line_to(x, y) }
            }
            path
        };
        Self {
            center: OVERVIEW,
            fresh: true,
            zoom: 0.049,
            size: [0.; 2],
            ratio: 1.,
            grid: 1.,
            pick,
            player: None,
            controls: Vec::new(),
            hits: Vec::new(),
            painter: Painter::new(Ground {
                layers: ground.iter().map(|layer| tiles(layer)).collect(),
                lines: catalog.routes.iter().map(|r| outline(&r.path)).collect(),
            }),
            base: None,
            moving: false,
            patient: false,
            coarse: false,
            image: None,
            version: 0,
            tags: HashMap::new(),
        }
    }
    pub fn center(&self) -> [f64; 2] {
        self.center
    }
    pub fn zoom(&self) -> f64 {
        self.zoom
    }
    /// A gesture goes on. Its pictures may be a little rough.
    pub fn moving(&self) -> bool {
        self.moving
    }
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }
    /// Size in points. Pictures have at most two pixels per point.
    /// Returns whether anything is new.
    /// `grid` is that of the layout tree.
    pub fn resize(&mut self, catalog: &Catalog, width: f64, height: f64, scale: f64, grid: f64, controls: &[Box4]) -> bool {
        let ratio = scale.min(2.);
        // Whole points, like the size which a browser reports.
        let (width, height) = (width.round(), height.round());
        let new = self.size != [width, height] || self.ratio != ratio || self.grid != grid || self.controls != controls;
        if new {
            if self.ratio != ratio || self.grid != grid {
                self.base = None;
                self.tags.clear();
            }
            self.size = [width, height];
            self.ratio = ratio;
            self.grid = grid;
            self.controls = controls.to_vec();
            self.image = None;
            if self.fresh {
                self.open(catalog);
            }
        }
        new
    }
    /// The first look: the middle of the city, or the chosen station where a
    /// small map would hide it.
    fn open(&mut self, catalog: &Catalog) {
        let stop = &catalog.routes[self.pick.route].stops[self.pick.stop];
        let at = |i: usize, v: f64| (v - OVERVIEW[i]) * self.zoom + self.size[i] / 2.;
        let (x, y, around) = (at(0, stop.x), at(1, stop.y), 24.);
        let [w, h] = self.size;
        let inside = x > around && x < w - around && y > around && y < h - around;
        let hidden = |b: &Box4| x + around > b[0] && x - around < b[2] && y + around > b[1] && y - around < b[3];
        self.center = if inside && !self.controls.iter().any(hidden) { OVERVIEW } else { [stop.x, stop.y] };
    }
    /// Keep the point under the pointer where it is. Call `settle` when the
    /// gesture is over.
    pub fn scale_at(&mut self, factor: f64, x: f64, y: f64) {
        (self.moving, self.fresh) = (true, false);
        let next = (self.zoom * factor).clamp(0.002, 0.38);
        let shift = 1. / self.zoom - 1. / next;
        self.center[0] += (x - self.size[0] / 2.) * shift;
        self.center[1] += (y - self.size[1] / 2.) * shift;
        self.zoom = next;
        self.image = None;
    }
    pub fn scale(&mut self, factor: f64) {
        self.scale_at(factor, self.size[0] / 2., self.size[1] / 2.);
        self.settle();
    }
    /// Nothing moves any more: the next picture is exact.
    pub fn settle(&mut self) {
        if std::mem::take(&mut self.moving) && self.coarse {
            self.image = None;
        }
    }
    pub fn pan(&mut self, dx: f64, dy: f64) {
        (self.moving, self.fresh) = (true, false);
        self.center[0] -= dx / self.zoom;
        self.center[1] -= dy / self.zoom;
        self.image = None;
    }
    /// Look at a place, in metres, with pixels per metre.
    pub fn look(&mut self, center: [f64; 2], zoom: f64) {
        (self.center, self.zoom, self.fresh) = (center, zoom, false);
        self.image = None;
    }
    /// Show the whole route.
    pub fn fit(&mut self, catalog: &Catalog) {
        let stops = &catalog.routes[self.pick.route].stops;
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for s in stops {
            b = [b[0].min(s.x), b[1].min(s.y), b[2].max(s.x), b[3].max(s.y)];
        }
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        self.center = [b[0] + w / 2., b[1] + h / 2.];
        self.fresh = false;
        self.zoom = (self.size[0] * 0.8 / w).min(self.size[1] * 0.72 / h).min(0.18);
        self.image = None;
    }
    pub fn select(&mut self, catalog: &Catalog, pick: Pick, recenter: bool, player: Option<[f64; 2]>) {
        (self.pick, self.player, self.fresh) = (pick, player, false);
        if recenter {
            let s = &catalog.routes[pick.route].stops[pick.stop];
            self.center = player.unwrap_or([s.x, s.y]);
            self.zoom = self.zoom.clamp(0.042, 0.092);
        }
        self.image = None;
    }
    /// The station under a tap.
    pub fn at(&self, x: f64, y: f64, touch: bool) -> Option<Hit> {
        let mut best = None;
        let mut least = if touch { 23. } else { 19. };
        for hit in &self.hits {
            let d = (hit.x - x).hypot(hit.y - y);
            if d < least {
                (least, best) = (d, Some(*hit));
            }
        }
        best
    }

    /// The current picture with its version.
    pub fn image(&mut self, catalog: &Catalog) -> Option<(Image, u64)> {
        while let Some(base) = self.painter.take() {
            let fits = base.job.route == self.pick.route && base.job.ratio == self.ratio;
            if fits && (self.exact(&base) || !self.base.as_ref().is_some_and(|b| self.exact(b))) {
                self.base = Some(base);
            }
            if self.coarse {
                self.image = None;
            }
        }
        if self.image.is_none() && self.size[0] >= 1. && self.size[1] >= 1. {
            self.version += 1;
            let image = self.draw(catalog);
            self.image = Some((image, self.version));
        }
        self.image.clone()
    }
    /// Nobody sees the map for a while: keep none of its pictures. The next
    /// one is drawn anew and looks the same.
    pub fn rest(&mut self) {
        (self.base, self.image) = (None, None);
        self.tags = HashMap::new();
    }
    /// Routes from the lowest to the topmost: the chosen one last, its line
    /// before it.
    fn order(&self, catalog: &Catalog) -> Vec<usize> {
        let chosen = self.pick.route;
        let group = catalog.routes[chosen].group();
        let mut order: Vec<usize> = (0..catalog.routes.len()).filter(|&i| i != chosen && catalog.routes[i].code != "K9X").collect();
        order.sort_by_key(|&i| catalog.routes[i].group() == group);
        order.push(chosen);
        order
    }
    /// Whole points around the window, so that nothing moves between pixels.
    fn job(&self, catalog: &Catalog) -> Job {
        let group = catalog.routes[self.pick.route].group();
        let look = |i: usize| (i, catalog.routes[i].group() == group, color(&catalog.routes[i]));
        Job {
            center: self.center,
            zoom: self.zoom,
            size: self.size.map(|v| v + 2. * margin(v)),
            ratio: self.ratio,
            route: self.pick.route,
            order: self.order(catalog).into_iter().map(look).collect(),
        }
    }
    /// Where the base lies in the window: left, top, width and height.
    fn placed(&self, b: &Base) -> Box4 {
        let b = &b.job;
        let k = self.zoom / b.zoom;
        let at = |i: usize| (b.center[i] - self.center[i]) * self.zoom + (self.size[i] - b.size[i] * k) / 2.;
        [at(0), at(1), b.size[0] * k, b.size[1] * k]
    }
    /// The least that the base reaches over an edge of the window, as a share
    /// of what a new one does. Negative when it leaves a part of it empty.
    fn reach(&self, b: &Base) -> f64 {
        let [x, y, w, h] = self.placed(b);
        let [u, v] = self.size;
        let [across, down] = self.size.map(|v| margin(v).max(1.));
        (-x / across).min((x + w - u) / across).min(-y / down).min((y + h - v) / down)
    }
    /// The base fits to the pixel and covers the window.
    fn exact(&self, b: &Base) -> bool {
        let [x, y, ..] = self.placed(b);
        let whole = |v: f64| ((v * self.ratio).round() - v * self.ratio).abs() < 0.02;
        b.job.zoom == self.zoom && whole(x) && whole(y) && self.reach(b) >= 0.
    }
    /// The base to draw on. A new one takes many frames, so it comes from the
    /// other thread while the window shows the old one, moved and scaled.
    fn ground(&mut self, catalog: &Catalog) -> Base {
        let old = self.base.take().filter(|b| b.job.route == self.pick.route);
        // Farther away the old one would leave too much of the window empty.
        let Some(b) = old.filter(|b| self.reach(b) > -1.) else {
            self.coarse = false;
            return self.painter.wait(self.job(catalog));
        };
        let reach = self.reach(&b);
        self.coarse = !self.exact(&b);
        // While it moves, only in time before the edge comes into sight.
        let wanted = if self.moving { reach < if self.patient { 0. } else { 0.5 } } else { self.coarse };
        if wanted && self.patient {
            self.coarse = false;
            return self.painter.wait(self.job(catalog));
        }
        if wanted && self.painter.open == 0 {
            self.painter.begin(self.job(catalog));
        }
        b
    }
    fn draw(&mut self, catalog: &Catalog) -> Image {
        let ([w, h], z, ratio) = (self.size, self.zoom, self.ratio);
        let chosen = self.pick.route;
        let base = self.ground(catalog);
        let p = Pen::screen((w * ratio).round(), (h * ratio).round(), SPACING * self.grid);
        p.set_transform(ratio, 0., 0., ratio, 0., 0.);
        if self.reach(&base) < 0. {
            p.set_fill_style(css("#101b28"));
            p.fill_rect(0., 0., w, h);
        }
        let [x, y, u, v] = self.placed(&base);
        // Another zoom than the one of the ground: the names need not stand
        // between pixels either, so that they can be used again.
        let rough = self.moving && base.job.zoom != z;
        p.lay(&base.pixels, [x, y, u, v].map(|v| v * ratio));
        self.base = Some(base);
        let (tx, ty) = (w / 2. - self.center[0] * z, h / 2. - self.center[1] * z);
        let group = catalog.routes[chosen].group();
        let related = |i: usize| catalog.routes[i].group() == group;
        let order = self.order(catalog);

        self.hits.clear();
        let mut occupied = self.controls.clone();
        let stop = &catalog.routes[chosen].stops[self.pick.stop];
        let pin = self.player.unwrap_or([stop.x, stop.y]);
        let (px, py) = (pin[0] * z + tx, pin[1] * z + ty);
        occupied.push([px - 13., py - 13., px + 13., py + 13.]);
        let mut names: HashMap<&str, Vec<[f64; 2]>> = HashMap::new();
        for &route in order.iter().rev() {
            for (i, s) in catalog.routes[route].stops.iter().enumerate() {
                let (x, y) = (s.x * z + tx, s.y * z + ty);
                if x < 0. || x > w || y < 0. || y > h || !s.boardable || !related(route) && z < 0.016 && i % 5 != 0 {
                    continue;
                }
                // Only merge overlapping markers. Sinchon and Yangpyeong each
                // refer to two separate stations.
                let nearby = names.entry(&s.name).or_default();
                if nearby.iter().any(|p| (p[0] - x).hypot(p[1] - y) < 10.) {
                    continue;
                }
                nearby.push([x, y]);
                self.hits.push(Hit { route, stop: i, x, y });
                if related(route) {
                    occupied.push([x - 6., y - 6., x + 6., y + 6.]);
                }
            }
        }
        // Place the callout away from adjacent junctions and their markers.
        let label = if self.player.is_some() { "열차 위치".into() } else { format!("{}  {}", stop.code, stop.name) };
        p.set_font(Font::new(SANS, 700, 15.));
        let width = p.measure_text(&label).width + 32.;
        let (mut at, mut way, mut best) = ([px - width / 2., py - 62.], [0., -1.], f64::INFINITY);
        for [u, v] in [[0., -1.], [0., 1.], [1., 0.], [-1., 0.]] {
            let (x, y) = (px - width / 2. + u * (width / 2. + 26.), py - 18. + v * 44.);
            let mut score = if x < 0. || y < 0. || x + width > w || y + 36. > h { 1000. } else { 0. };
            if self.controls.iter().any(|c| x < c[2] && x + width > c[0] && y < c[3] && y + 36. > c[1]) {
                score += 500.;
            }
            for hit in &self.hits {
                if hit.x > x - 7. && hit.x < x + width + 7. && hit.y > y - 7. && hit.y < y + 43. {
                    score += if related(hit.route) { 10. } else { 1. };
                }
            }
            if score < best {
                (best, at, way) = (score, [x, y], [u, v]);
            }
            if score == 0. {
                break;
            }
        }
        occupied.push([at[0], at[1], at[0] + width, at[1] + 36.]);
        let circle = |x: f64, y: f64, r: f64| {
            p.begin_path();
            p.arc(x, y, r, 0., std::f64::consts::TAU);
        };
        // The names of the last picture. When it only moves they fit again.
        let mut old = std::mem::take(&mut self.tags);
        let mut tags = HashMap::new();
        // All markers lie below the names, those of the chosen line on top.
        for &Hit { route, x, y, .. } in self.hits.iter().rev() {
            let r = &catalog.routes[route];
            let (active, branch) = (route == chosen, related(route));
            circle(x, y, if active { 4.8 } else if branch { 3.8 } else { 2.8 });
            p.set_fill_style(css(if active { "#fff" } else { "#172232" }));
            p.fill();
            p.set_stroke_style(color(r));
            p.set_line_width(if active { 2.3 } else { 1.5 });
            p.stroke();
        }
        // Markers which only names of the chosen line and its branches may
        // cover, if need be.
        let others: Vec<[f64; 2]> = self.hits.iter().filter(|h| !related(h.route)).map(|h| [h.x, h.y]).collect();
        for &Hit { route, stop: i, x, y } in &self.hits {
            let r = &catalog.routes[route];
            let (active, branch) = (route == chosen, related(route));
            if self.player.is_none() && active && i == self.pick.stop || z < 0.021 && !branch {
                continue;
            }
            let name = &r.stops[i].name;
            p.set_font(tag_font(if active { 2 } else { u8::from(branch) }));
            let width = p.measure_text(name).width;
            let places = [[x + 9., y - 9.], [x - 9. - width, y - 9.], [x - width / 2., y + 9.], [x - width / 2., y - 28.]];
            let place = place(&places, width, [w, h], &occupied, &others, branch);
            if let Some([left, top]) = place {
                occupied.push([left, top, left + width, top + 19.]);
                // Whole pixels, and what is left of the place between them.
                let (left, top) = if rough { ((left * ratio).round() / ratio, (top * ratio).round() / ratio) } else { (left, top) };
                let (dx, dy) = ((left * ratio + 1e-6).floor(), (top * ratio + 1e-6).floor());
                let rest = [left * ratio - dx, top * ratio - dy].map(|v| v.max(0.));
                let rank = if active { 2 } else { u8::from(branch) };
                let key = (route, i, rank, rest.map(|v| (v * 64.).round() as u8));
                let tag = old.remove(&key).or_else(|| tags.remove(&key)).unwrap_or_else(|| tag(name, rank, width, rest, ratio, SPACING * self.grid));
                let [w, h] = [tag.width() as f64, tag.height() as f64];
                p.draw_image_sized(&tag, (dx - TAG) / ratio, (dy - TAG) / ratio, w / ratio, h / ratio);
                tags.insert(key, tag);
            }
        }
        self.tags = tags;
        p.set_font(Font::new(SANS, 700, 15.));
        circle(px, py, 11.);
        p.set_fill_style(color(&catalog.routes[chosen]));
        p.fill();
        p.set_stroke_style(css("#fff"));
        p.set_line_width(3.);
        p.stroke();
        p.begin_path();
        p.round_rect(at[0], at[1], width, 36., 10.);
        p.set_fill_style(css("#fff"));
        p.fill();
        let [u, v] = way;
        p.begin_path();
        p.move_to(px + 27. * u - 7. * v, py + 27. * v + 7. * u);
        p.line_to(px + 19. * u, py + 19. * v);
        p.line_to(px + 27. * u + 7. * v, py + 27. * v - 7. * u);
        p.fill();
        p.set_fill_style(css("#142136"));
        p.fill_text(&label, at[0] + 16., at[1] + 23., None);
        p.image()
    }
}
