//! The train the player rides, `buildTrain` of src/scene/world.ts: an
//! articulated set with its prints, the displays of the cab, the route
//! monitor and the feed of the saloon cameras.
use super::cctv::{LENS, SaloonMonitor, Shot};
use super::coatings::{Canvases, has_route_monitor};
use super::fleet::TrainSpec;
use super::index::{Role, Train, make_train, train_spec};
use super::metro_desk::{ROUTE_CANVAS, RouteMonitor};
use super::printing::{PrintState, Prints, RunLabels, StopLabel, printing};
use crate::canvas::{Bitmap, Pen, guarded};
use crate::geom::{Matrix4, clamp};
use crate::js;
use crate::lines::{Line, Network};
use crate::material::{Mat, Material, Side, Surfaces};
use crate::model::{Draw, LateTextures, Model, ModelId, SceneSink};
use crate::seoul::{brake_blend::BrakeBlend, changeover::ChangeoverState, dispatch::CabDisplay};
use crate::texture::{Filter, Image, Texture};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Name of the texture the saloon cameras draw into.
pub const SALOON_FEED: &str = "saloon-monitor";

/// The run as its labels show it.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub destination: String,
    /// Number and kind of the booked train.
    pub number: Option<String>,
    pub type_: Option<String>,
    pub calls: Arc<[StopLabel]>,
    pub network: Option<Arc<Network>>,
    /// Seconds of the day at the start.
    pub clock: Option<f64>,
}

struct RoutePainter {
    /// The code of the route, such as K2S.
    code: String,
    texture: Arc<Texture>,
    pen: Pen,
    monitor: RouteMonitor,
}
/// A part of a texture on its way to the renderer.
struct Write {
    texture: u64,
    rect: [u32; 4],
    pixels: Vec<u8>,
}
fn upload(list: Vec<Write>, sink: &mut dyn SceneSink) {
    for w in list {
        sink.write_texture(w.texture, w.rect, &w.pixels);
    }
}
/// `PrintState` on its way to the painter.
struct Frame {
    numbers: PrintState<'static>,
    next: String,
    display: Option<CabDisplay>,
    changeover: Option<ChangeoverState>,
    brakes: Option<BrakeBlend>,
    /// The player can see the route monitor.
    desk: bool,
}
impl Frame {
    fn new(s: &PrintState, desk: bool) -> Self {
        Self {
            numbers: PrintState { next: "", display: None, changeover: None, brakes: None, ..*s },
            next: s.next.into(),
            display: s.display.cloned(),
            changeover: s.changeover.cloned(),
            brakes: s.brakes.cloned(),
            desk,
        }
    }
    fn state(&self) -> PrintState<'_> {
        PrintState {
            next: &self.next,
            display: self.display.as_ref(),
            changeover: self.changeover.as_ref(),
            brakes: self.brakes.as_ref(),
            ..self.numbers
        }
    }
}
/// What the painter has not been told yet.
#[derive(Default)]
struct Job {
    car: Option<f64>,
    frame: Option<Arc<Frame>>,
}
fn rect(x: u32, y: u32, b: &Bitmap) -> [u32; 4] {
    [x, y, b.width as u32, b.height as u32]
}
/// What draws the screens of one thread.
trait Screens: Send + 'static {
    fn paint(&mut self, job: &Job) -> Vec<Write>;
}
impl Screens for Prints {
    fn paint(&mut self, job: &Job) -> Vec<Write> {
        let mut list = job.car.map_or(vec![], |car| self.set_car(car));
        if let Some(frame) = &job.frame {
            list.extend(self.update(&frame.state()))
        }
        list.into_iter().map(|r| Write { texture: r.texture.id, rect: rect(r.x, r.y, &r.bitmap), pixels: r.bitmap.pixels }).collect()
    }
}
impl Screens for RoutePainter {
    /// A slow-changing screen: nothing is drawn while its data stay.
    fn paint(&mut self, job: &Job) -> Vec<Write> {
        let Some(frame) = job.frame.as_ref().filter(|f| f.desk) else {
            return vec![];
        };
        let Some(data) = frame.display.as_ref().filter(|data| self.monitor.due(data, &frame.next)) else {
            return vec![];
        };
        let mut width = 0.;
        guarded(|| width = self.monitor.draw(&self.pen, &self.code, data, &frame.next));
        if width == 0. {
            return vec![];
        }
        let new = self.pen.bitmap(0, 0, width as usize, ROUTE_CANVAS[1] as usize);
        vec![Write { texture: self.texture.id, rect: rect(0, 0, &new), pixels: new.pixels }]
    }
}
/// How long a frame waits for its screens once all the rest is ready. What
/// takes longer, such as the first use of a typeface, turns up in a later one.
const PATIENCE: Duration = Duration::from_millis(33);
/// What the painter has to do and what it has done.
#[derive(Default)]
struct Desk {
    job: Option<Job>,
    busy: bool,
    done: Vec<Write>,
    /// The train is gone.
    closed: bool,
    /// The painter is gone, though the train is not.
    broken: bool,
}
#[derive(Default)]
struct Shared {
    desk: Mutex<Desk>,
    news: Condvar,
}
impl Shared {
    fn desk(&self) -> MutexGuard<'_, Desk> {
        self.desk.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// The painter's thread.
    fn work(&self, mut screens: impl Screens) {
        struct Leaving<'a>(&'a Shared);
        impl Drop for Leaving<'_> {
            fn drop(&mut self) {
                self.0.desk().broken = std::thread::panicking();
                self.0.news.notify_all();
            }
        }
        let _leaving = Leaving(self);
        loop {
            let mut desk = self.news.wait_while(self.desk(), |d| d.job.is_none() && !d.closed).unwrap_or_else(PoisonError::into_inner);
            let Some(job) = desk.job.take().filter(|_| !desk.closed) else {
                return;
            };
            desk.busy = true;
            drop(desk);
            let list = screens.paint(&job);
            let mut desk = self.desk();
            desk.done.extend(list);
            desk.busy = false;
            self.news.notify_all();
        }
    }
    /// Wait until all it has been told is drawn, or until `end`. Also
    /// whether that is all.
    fn take(&self, end: Option<Instant>) -> (Vec<Write>, bool) {
        let under_way = |d: &mut Desk| (d.busy || d.job.is_some()) && !d.closed && !d.broken;
        let mut desk = match end {
            None => self.news.wait_while(self.desk(), under_way).unwrap_or_else(PoisonError::into_inner),
            Some(end) => {
                let time = end.saturating_duration_since(Instant::now());
                self.news.wait_timeout_while(self.desk(), time, under_way).unwrap_or_else(PoisonError::into_inner).0
            }
        };
        assert!(!desk.broken, "the train screens are gone");
        (std::mem::take(&mut desk.done), !under_way(&mut desk))
    }
}
/// The instruments, and the route monitor of the trains which have one.
struct Late(Vec<Arc<Shared>>);
impl LateTextures for Late {
    fn finish(&self, write: &mut dyn FnMut(u64, [u32; 4], &[u8])) -> bool {
        let end = Instant::now() + PATIENCE;
        self.0.iter().fold(true, |all, shared| {
            let (list, whole) = shared.take(Some(end));
            list.iter().for_each(|w| write(w.texture, w.rect, &w.pixels));
            all && whole
        })
    }
}
/// The screens on threads of their own, which draw them while the rest of
/// the frame is worked out. While one is busy only the latest state is kept.
struct Painter(Arc<Late>);
impl Painter {
    fn new(prints: Prints, route: Option<RoutePainter>) -> Self {
        let mut all = vec![Self::begin(prints)];
        all.extend(route.map(Self::begin));
        Self(Arc::new(Late(all)))
    }
    fn begin(screens: impl Screens) -> Arc<Shared> {
        let shared = Arc::new(Shared::default());
        let own = shared.clone();
        let run = move || {
            hurry();
            own.work(screens)
        };
        std::thread::Builder::new().name("train-screens".into()).spawn(run).expect("could not start a thread");
        shared
    }
    fn tell(&self, car: Option<f64>, frame: Option<Frame>) {
        let frame = frame.map(Arc::new);
        for shared in &self.0.0 {
            let mut desk = shared.desk();
            let job = desk.job.get_or_insert_default();
            job.car = car.or(job.car);
            job.frame = frame.clone().or(job.frame.take());
            shared.news.notify_all();
        }
    }
    fn settle(&self, sink: &mut dyn SceneSink, patience: Option<Duration>) {
        let end = patience.map(|time| Instant::now() + time);
        self.0.0.iter().for_each(|shared| upload(shared.take(end).0, sink))
    }
}
impl Drop for Painter {
    fn drop(&mut self) {
        for shared in &self.0.0 {
            shared.desk().closed = true;
            shared.news.notify_all();
        }
    }
}
/// The thread of the window waits for this one, so it must not rank lower.
fn hurry() {
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
    }
    const USER_INTERACTIVE: u32 = 0x21;
    // SAFETY: changes nothing but the priority of the calling thread.
    unsafe { pthread_set_qos_class_self_np(USER_INTERACTIVE, 0) };
}
struct Feed {
    monitor: SaloonMonitor,
    material: Mat,
    model: Option<ModelId>,
}
/// What the renderer has to draw into `SALOON_FEED` now. The shadow maps
/// stay as they are, and `hidden` is left out.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedShots {
    pub hidden: ModelId,
    /// Pixels of the texture.
    pub size: [u32; 2],
    /// Vertical field of view in degrees, aspect, near and far.
    pub lens: [f64; 4],
    /// Cameras in the world.
    pub shots: Vec<Shot>,
}

pub struct PlayerTrain {
    pub train: Train,
    painter: Painter,
    feed: Option<Feed>,
    /// Drawn before the textures were handed over.
    early: Vec<Write>,
}

/// Cameras watch the saloon on the sets of lines 2 to 8, and on the newest
/// of line 1.
fn has_feed(spec: &TrainSpec, code: &str) -> bool {
    spec.code == "K1" && spec.number.starts_with("312") || has_route_monitor(code)
}
fn service<'a>(line: &'a Line, run: &'a Run) -> &'a str {
    match &run.number {
        Some(number) => number,
        None if line.code.starts_with("K1") => "0107",
        None if line.code.starts_with('K') => &line.train.number,
        None => "21S",
    }
}

impl PlayerTrain {
    /// Everything but the hand-over to the renderer. Takes a while; safe to
    /// call on a worker thread. `id` tells the trains of one scene apart.
    pub fn new(kit: &Surfaces, id: &str, line: &Line, run: &Run) -> Self {
        let code = if line.train.code == "KeX" { "KeX" } else { &line.code };
        let labels = RunLabels {
            network: run.network.clone(),
            vehicle: Some(line.train.number.clone()),
            calls: Some(run.calls.clone()),
            type_: run.type_.clone(),
            low_detail: false,
            clock: run.clock,
        };
        let spec = train_spec(code, &run.destination, &line.stops, &labels);
        let mut prints = printing(&spec, &run.destination, service(line, run), &line.stops, &labels, code);
        let route = has_route_monitor(&spec.code).then(|| {
            let [w, h] = ROUTE_CANVAS;
            let blank = Bitmap { width: w as usize, height: h as usize, pixels: vec![0; (w * h) as usize * 4] };
            let texture = Arc::new(Texture { srgb: true, anisotropy: 4., ..Texture::canvas(blank) });
            RoutePainter { code: code.into(), texture, pen: Pen::new(w, h), monitor: RouteMonitor::default() }
        });
        let canvases = Canvases {
            atlas: prints.atlas.clone(),
            display: prints.display.clone(),
            route: route.as_ref().map(|r| r.texture.clone()),
        };
        let feed = has_feed(&line.train, &line.code).then(|| {
            let cab = super::cab::cab_position(&spec);
            let monitor = SaloonMonitor::new(cab, spec.floor, spec.length, line.train.code != "K1", &line.train.code);
            let map = Texture { flip_y: false, mipmaps: false, min: Filter::Linear, ..Texture::new(Image::Target(SALOON_FEED)) };
            let screen = Material { map: Some(Arc::new(map)), tone_mapped: false, ..Material::basic() };
            let material = kit.set(&format!("Rolling stock {id} / cameras"), screen);
            kit.edit(material, false, |m| m.side = Side::Front);
            Feed { monitor, material, model: None }
        });
        let train = make_train(kit, id, code, spec, &canvases, false);
        let early = prints.paint(&Job { car: Some(0.), frame: None });
        Self { train, painter: Painter::new(prints, route), feed, early }
    }
    /// Hand everything to the renderer, with the lead car open.
    pub fn show(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.train.show_own(kit, sink, 0.);
        if let Some(feed) = &mut self.feed
            && feed.model.is_none()
        {
            let mut model = Model::default();
            let car = model.node(0, *self.train.car(0));
            let node = model.node(car, feed.monitor.place);
            let mut draw = Draw::new(feed.monitor.display.clone(), feed.material);
            (draw.node, draw.cast_shadow, draw.receive_shadow) = (node, true, true);
            model.push(draw);
            feed.model = Some(sink.insert(model));
        }
        upload(std::mem::take(&mut self.early), sink);
    }
    /// What the renderer has of this train, with the screen of the cameras.
    pub fn models(&self) -> impl Iterator<Item = ModelId> {
        self.train.models().chain(self.feed.as_ref().and_then(|f| f.model))
    }
    /// Move a car. The matrix puts the local rail-level frame in the world.
    pub fn place(&mut self, sink: &mut dyn SceneSink, car: usize, world: Matrix4) {
        self.train.place(sink, car, world);
        if car == 0
            && let Some(id) = self.feed.as_ref().and_then(|f| f.model)
        {
            sink.set_transform(id, 1, &world);
        }
    }
    /// Show or hide a car with all that is in it.
    pub fn show_car(&self, sink: &mut dyn SceneSink, car: usize, visible: bool) {
        self.train.set_whole_visible(sink, car, visible);
        if car == 0
            && let Some(id) = self.feed.as_ref().and_then(|f| f.model)
        {
            sink.set_node_visible(id, 1, visible);
        }
    }
    /// Shares of the lights on the mains and on the battery.
    pub fn set_power(&mut self, kit: &Surfaces, power: [f64; 2]) {
        self.train.set_power(kit, power);
        if let Some(feed) = &self.feed {
            let mains = power[0];
            kit.edit(feed.material, false, |m| m.color = crate::geom::rgb(mains, mains, mains));
        }
    }
    /// The kind of interior to prepare on a worker thread before the player
    /// walks into a car: pass it to `index::saloon` and `Train::set_saloon`.
    pub fn needs_saloon(&self, car: usize) -> Option<Role> {
        self.train.needs_saloon(car)
    }
    /// Show the interior of the car the player is in.
    pub fn open_car(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, index: f64) {
        let index = clamp(js::trunc(index), 0., self.train.cars() as f64 - 1.);
        if !index.is_finite() || self.train.selected == Some(index as usize) {
            return;
        }
        self.train.choose_car(kit, sink, index);
        self.painter.tell(Some(index), None);
    }
    /// Once a frame, with the numbers of the simulation as they are.
    pub fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, s: &PrintState) {
        let (left, right) = (clamp(s.left, 0., 1.), clamp(s.right, 0., 1.));
        self.train.update(kit, sink, s.speed, s.notch, left, right, s.time);
        let shown = PrintState { notch: js::round(s.notch), left, right, line_speed: js::round(s.line_speed), ..*s };
        self.painter.tell(None, Some(Frame::new(&shown, self.train.selected == Some(0))));
    }
    /// The screens go with the frame of the last `update`, as on the web. The
    /// renderer waits for them at its very end.
    pub fn finish(&mut self, sink: &mut dyn SceneSink) {
        sink.write_late(self.painter.0.clone())
    }
    /// Wait until every screen shows the last `update`, for the first
    /// picture and for captures.
    pub fn settle(&mut self, sink: &mut dyn SceneSink) {
        self.painter.settle(sink, None)
    }
    /// In the cab only. `now` in milliseconds; `low` is the low quality setting.
    pub fn feed(&mut self, now: f64, low: bool) -> Option<FeedShots> {
        let feed = self.feed.as_mut()?;
        let (hidden, lead) = (feed.model?, self.train.car(0));
        let mut shots = feed.monitor.update(now, low);
        for shot in &mut shots {
            shot.camera = *Matrix4::new().multiply_matrices(*lead, shot.camera);
        }
        (!shots.is_empty()).then(|| FeedShots { hidden, size: feed.monitor.size, lens: LENS, shots })
    }
    pub fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.train.dispose(kit, sink);
        if let Some(feed) = self.feed.take() {
            if let Some(id) = feed.model {
                sink.remove(id)
            }
            kit.remove(&[feed.material]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Instance, Shape};
    use crate::oracle::{Pictures, Value, check_with, course};
    use crate::seoul::dispatch::{CabDisplay, Neighbour};
    use std::collections::HashMap;

    /// Keeps what the renderer would keep.
    #[derive(Default)]
    struct Stage {
        models: Vec<Model>,
        hidden: Vec<(usize, usize)>,
        written: HashMap<u64, usize>,
        late: Option<Arc<dyn LateTextures>>,
    }
    impl SceneSink for Stage {
        fn insert(&mut self, model: Model) -> ModelId {
            self.models.push(model);
            ModelId(self.models.len() as u64 - 1)
        }
        fn remove(&mut self, id: ModelId) {
            self.models[id.0 as usize] = Model::default()
        }
        fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
            self.models[id.0 as usize].nodes[node].local = *local
        }
        fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
            self.models[id.0 as usize].nodes[node].visible = visible
        }
        fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
            self.hidden.retain(|h| *h != (id.0 as usize, draw));
            if !visible {
                self.hidden.push((id.0 as usize, draw))
            }
        }
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, id: u64, [_, _, w, h]: [u32; 4], pixels: &[u8]) {
            assert_eq!(pixels.len(), (w * h * 4) as usize);
            *self.written.entry(id).or_default() += 1;
        }
        fn write_late(&mut self, late: Arc<dyn LateTextures>) {
            self.late = Some(late);
        }
    }

    impl Stage {
        /// How often the texture of a material has been written to.
        fn written(&self, kit: &Surfaces, key: Mat) -> usize {
            self.written.get(&kit.material(key).map.as_ref().unwrap().id).copied().unwrap_or(0)
        }
    }
    fn look(player: &PlayerTrain, stage: &Stage, kit: &Surfaces) -> Value {
        // What the web sorts by, and the entry itself.
        type Entry = ((String, usize, f64, f64, bool), Value);
        let mut cars: Vec<Vec<Entry>> = (0..player.train.cars()).map(|_| vec![]).collect();
        let feed = player.feed.as_ref().and_then(|f| f.model).map(|id| id.0 as usize);
        for (id, model) in stage.models.iter().enumerate() {
            for (index, draw) in model.draws.iter().enumerate() {
                let mut top = draw.node;
                while let Some(up) = model.nodes[top].parent.filter(|p| *p != 0) {
                    top = up
                }
                if !model.nodes[top].visible || stage.hidden.contains(&(id, index)) {
                    continue;
                }
                let car = match id {
                    0 => top - 1,
                    _ if Some(id) == feed => 0,
                    _ => player.train.selected.unwrap(),
                };
                let m = kit.material(draw.material);
                let kind = match m.program {
                    Some(p) => p.0,
                    None if m.lighting == crate::material::Lighting::Basic => "MeshBasicMaterial",
                    None => "MeshLambertMaterial",
                };
                let points = match &draw.shape {
                    Shape::Coach(g) => g.vertices.len(),
                    Shape::Standard(g) => g.vertices.len(),
                };
                let at = model.world(draw.node);
                let entry = Value::object([
                    ("at", at.into()),
                    ("points", (points as f64).into()),
                    ("cast", draw.cast_shadow.into()),
                    ("receive", draw.receive_shadow.into()),
                    ("kind", kind.into()),
                    ("front", if m.program.is_none() { (m.side == Side::Front).into() } else { Value::Null }),
                    ("toneMapped", m.tone_mapped.into()),
                ]);
                cars[car].push(((kind.into(), points, at.elements[12], at.elements[14], draw.cast_shadow), entry));
            }
        }
        let cars = cars.into_iter().map(|mut list| {
            list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            list.into_iter().map(|e| e.1).collect::<Vec<_>>()
        });
        let route = player.train.coatings.route.filter(|_| player.train.selected == Some(0));
        // The web counts the blank canvas as the first version.
        let route = route.map_or(0, |r| 1 + stage.written(kit, r[0]));
        Value::object([("cars", cars.collect::<Vec<_>>().into()), ("route", (route as f64).into())])
    }
    fn display(v: &Value) -> Option<CabDisplay> {
        let v = v.some()?;
        let names = |k: &str| v[k].list().iter().map(|s| s.text().to_owned()).collect::<Vec<_>>();
        let run = |o: &Value| crate::seoul::service::Run {
            number: o["number"].text().into(),
            type_: String::new(),
            key: String::new(),
            dir: o["dir"].num(),
            calls: vec![],
        };
        let other = |o: &Value| Neighbour { run: Arc::new(run(o)), position: o["position"].num(), stopped: o["stopped"].bool() };
        Some(CabDisplay {
            stations: names("stations"),
            position: v["position"].num(),
            dir: v["dir"].num(),
            others: v["others"].list().iter().map(other).collect(),
            calls: vec![],
            number: v["number"].text().into(),
            now: v["now"].num(),
            ato: false,
            call_index: None,
            itinerary: names("itinerary"),
            marker_dir: v["markerDir"].num(),
            stopped: false,
            delay_seconds: None,
        })
    }
    fn run(input: &Value, line: &Line) -> Run {
        let word = |k: &str| input[k].some().map(|v| v.text().to_owned());
        // Line 6 calls at Eungam twice.
        let call = |v: &Value| line.stops.iter().find(|s| s.name == v["name"].text() && s.d == v["d"].num()).unwrap().clone();
        Run {
            destination: input["destination"].text().into(),
            number: word("number"),
            type_: word("type"),
            calls: input["calls"].list().iter().map(call).collect(),
            network: Some(Arc::new(input["net"].list().iter().map(|l| Arc::new(crate::oracle::line(l))).collect())),
            clock: None,
        }
    }

    #[test]
    fn same_as_web() {
        // In a new car the web adds the notes at the doors of line 9 to its
        // sheet. Here they are pictures of their own: `train::printing`.
        check_with("train/player", Pictures::Continued(1), |_, input| {
            let (course, kit, mut stage) = (course(input), Surfaces::default(), Stage::default());
            let mut player = PlayerTrain::new(&kit, "player", &course.line, &run(input, &course.line));
            player.show(&kit, &mut stage);
            for i in 0..player.train.cars() {
                player.place(&mut stage, i, *Matrix4::new().make_translation(i as f64 * 0.25, 1., i as f64 * 20.));
            }
            let mut looks = vec![look(&player, &stage, &kit)];
            let mut drawn = vec![];
            for s in input["steps"].list() {
                let screen = player.train.coatings.keys[3];
                let before = stage.written(&kit, screen);
                if let Some(car) = s["car"].some() {
                    player.open_car(&kit, &mut stage, car.num());
                } else {
                    let (n, display) = (|k: &str| s[k].num(), display(&s["display"]));
                    let state = PrintState {
                        speed: n("speed"),
                        notch: n("notch"),
                        left: n("left"),
                        right: n("right"),
                        next: s["next"].text(),
                        at_station: s["atStation"].bool(),
                        line_speed: n("limit"),
                        time: n("time"),
                        door_side: n("side"),
                        remaining: n("remaining"),
                        clock: Some(n("clock")),
                        display: display.as_ref(),
                        changeover: None,
                        brakes: None,
                    };
                    player.update(&kit, &mut stage, &state);
                }
                player.settle(&mut stage);
                looks.push(look(&player, &stage, &kit));
                drawn.push(stage.written(&kit, screen) > before);
            }
            let feed = player.feed(0., false);
            assert_eq!(feed.as_ref().map(|f| f.shots.len()), player.feed.as_ref().map(|f| if f.monitor.size[0] == 336 { 4 } else { 1 }));
            assert!(player.feed(100., false).is_none());
            let out = Value::object([("looks", looks.into()), ("drawn", drawn.into()), ("feed", feed.is_some().into())]);
            player.dispose(&kit, &mut stage);
            assert!(stage.models.iter().all(|m| m.draws.is_empty()));
            out
        });
    }

    /// The numbers on the desk belong to the frame they are shown in.
    #[test]
    fn screens_go_with_their_frame() {
        use crate::seoul::network::{Database, departure, seoul_network};
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let (plan, _) = departure(&db, "K2", 3, 1., None, None);
        let calls: Arc<[StopLabel]> = plan.line.stops[..8].into();
        let run = Run { destination: calls[7].name.clone(), calls, network: Some(Arc::new(seoul_network(&db))), ..Run::default() };
        let (kit, mut stage) = (Surfaces::default(), Stage::default());
        let mut player = PlayerTrain::new(&kit, "player", &plan.line, &run);
        player.show(&kit, &mut stage);
        let screen = player.train.coatings.keys[3];
        let next = run.calls[1].name.clone();
        let mut frame = |speed: f64, notch: f64, end: &dyn Fn(&mut PlayerTrain, &mut Stage)| {
            let before = stage.written(&kit, screen);
            let state = PrintState { speed, notch, line_speed: 80., time: 5., remaining: 900., clock: Some(40000.), ..PrintState::standing(&next) };
            player.update(&kit, &mut stage, &state);
            end(&mut player, &mut stage);
            stage.written(&kit, screen) > before
        };
        // The first use of the typefaces may take longer than a frame has.
        for notch in -4..5 {
            frame(8., f64::from(notch), &|p, s| p.settle(s));
        }
        assert!(!frame(8., 4., &|p, s| p.settle(s)), "drawn without a change");
        let patient = |p: &mut PlayerTrain, s: &mut Stage| p.painter.settle(s, Some(Duration::from_secs(20)));
        for speed in 10..20 {
            assert!(frame(f64::from(speed), 4., &patient), "{speed} km/h came later");
        }
        // With no time to wait nothing is lost. It comes with the next frame.
        frame(30., 4., &|p, s| p.painter.settle(s, Some(Duration::ZERO)));
        frame(30., 4., &patient);
        assert!(!frame(30., 4., &patient));
        // The scene does not wait for them. The renderer does, at its end.
        assert!(!frame(31., 4., &|p, s| p.finish(s)), "the scene has waited");
        let (late, before) = (stage.late.take().unwrap(), stage.written(&kit, screen));
        while !late.finish(&mut |id, rect, pixels| stage.write_texture(id, rect, pixels)) {}
        assert!(stage.written(&kit, screen) > before);
        assert!(late.finish(&mut |_, _, _| panic!("written twice")));
    }

    /// Milliseconds this thread has worked. Other programs do not count.
    fn worked() -> f64 {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        // CLOCK_THREAD_CPUTIME_ID
        (unsafe { clock_gettime_nsec_np(16) }) as f64 / 1e6
    }
    /// `cargo test --release -p seoul-port player_costs -- --ignored --nocapture`
    #[test]
    #[ignore = "measures time"]
    fn player_costs() {
        for (case, value) in crate::oracle::web("train/player").entries() {
            let input = &value["input"];
            let (course, kit, mut stage) = (course(input), Surfaces::default(), Stage::default());
            let run = run(input, &course.line);
            let at = Instant::now();
            let mut player = PlayerTrain::new(&kit, "player", &course.line, &run);
            let made = at.elapsed().as_secs_f64() * 1000.;
            player.show(&kit, &mut stage);
            let spec = player.train.spec.clone();
            let labels = RunLabels { calls: Some(run.calls.clone()), ..RunLabels::default() };
            let at = worked();
            let mut prints = printing(&spec, &run.destination, "1234", &course.line.stops, &labels, &course.line.code);
            let printed = worked() - at;
            let shown = input["steps"].list().iter().find_map(|s| display(&s["display"]));
            let (mut frames, mut paints, mut waits, mut idle) = (vec![], vec![], vec![], vec![]);
            for i in 0..60 {
                let t = f64::from(i);
                let state = PrintState {
                    speed: t,
                    notch: 3.,
                    line_speed: 80.,
                    time: 10. + t * 0.1,
                    remaining: 900.,
                    display: shown.as_ref(),
                    ..PrintState::standing(&course.line.stops[1].name)
                };
                let at = worked();
                player.update(&kit, &mut stage, &state);
                frames.push(worked() - at);
                // At its longest: nothing else is done in the meantime.
                let at = Instant::now();
                player.painter.settle(&mut stage, None);
                waits.push(at.elapsed().as_secs_f64() * 1000.);
                player.update(&kit, &mut stage, &state);
                let at = Instant::now();
                player.painter.settle(&mut stage, None);
                idle.push(at.elapsed().as_secs_f64() * 1000.);
                let at = worked();
                prints.paint(&Job { car: None, frame: Some(Frame::new(&state, true).into()) });
                paints.push(worked() - at);
            }
            let [frame, paint, wait, idle] = [frames, paints, waits, idle].map(|mut v| {
                v.sort_by(f64::total_cmp);
                format!("{:.3} (worst {:.3})", v[v.len() / 2], v[v.len() - 1])
            });
            println!("{case}: made in {made:.0} ms, of which prints {printed:.0}; a frame {frame} ms; painting {paint} ms; waiting {wait} ms, without a change {idle} ms");
        }
    }
}
