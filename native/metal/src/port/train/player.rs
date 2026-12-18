//! The train the player rides, `buildTrain` of src/scene/world.ts: an
//! articulated set with its prints, the displays of the cab, the route
//! monitor and the feed of the saloon cameras.
use super::cctv::{LENS, SaloonMonitor, Shot};
use super::coatings::{Canvases, has_route_monitor};
use super::fleet::TrainSpec;
use super::index::{Role, Train, make_train, train_spec};
use super::metro_desk::{ROUTE_CANVAS, RouteMonitor, route_canvas};
use super::printing::{PrintState, Prints, Repaint, RunLabels, StopLabel, printing};
use crate::canvas::{Bitmap, Pen};
use crate::geom::{Matrix4, clamp};
use crate::js;
use crate::lines::{Line, Network};
use crate::material::{Mat, Material, Side, Surfaces};
use crate::model::{Draw, Model, ModelId, SceneSink};
use crate::texture::{Image, Texture};
use std::sync::Arc;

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
    texture: Arc<Texture>,
    pen: Pen,
    monitor: RouteMonitor,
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
    /// The code of the route, such as K2S.
    code: String,
    prints: Prints,
    route: Option<RoutePainter>,
    feed: Option<Feed>,
    /// Drawn before the textures were handed over.
    early: Vec<Repaint>,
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
            RoutePainter { texture, pen: Pen::new(w, h), monitor: RouteMonitor::default() }
        });
        let canvases = Canvases {
            atlas: prints.atlas.clone(),
            display: prints.display.clone(),
            route: route.as_ref().map(|r| r.texture.clone()),
        };
        let feed = has_feed(&line.train, &line.code).then(|| {
            let cab = super::cab::cab_position(&spec);
            let monitor = SaloonMonitor::new(cab, spec.floor, spec.length, line.train.code != "K1");
            let map = Texture { flip_y: false, mipmaps: false, ..Texture::new(Image::Target(SALOON_FEED)) };
            let map = Texture { min: crate::texture::Filter::Linear, ..map };
            let screen = Material { map: Some(Arc::new(map)), tone_mapped: false, ..Material::basic() };
            let material = kit.set(&format!("Rolling stock {id} / cameras"), screen);
            kit.edit(material, false, |m| m.side = Side::Front);
            Feed { monitor, material, model: None }
        });
        let mut train = make_train(kit, id, code, spec, &canvases, false);
        train.shade_all(kit);
        let early = prints.set_car(0.);
        Self { train, code: code.into(), prints, route, feed, early }
    }
    /// Hand everything to the renderer, with the lead car open.
    pub fn show(&mut self, sink: &mut dyn SceneSink) {
        self.train.show(sink);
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
    /// Move a car. The matrix puts the local rail-level frame in the world.
    pub fn place(&mut self, sink: &mut dyn SceneSink, car: usize, world: Matrix4) {
        self.train.place(sink, car, world);
        if car == 0
            && let Some(id) = self.feed.as_ref().and_then(|f| f.model)
        {
            sink.set_transform(id, 1, &world);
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
        self.train.prepare_saloon(index as usize);
        self.train.shade_saloon(index as usize, kit);
        self.train.set_interior_car(sink, index);
        upload(self.prints.set_car(index), sink);
    }
    /// Once a frame, with the numbers of the simulation as they are.
    pub fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, s: &PrintState) {
        let (left, right) = (clamp(s.left, 0., 1.), clamp(s.right, 0., 1.));
        self.train.update(kit, sink, s.speed, s.notch, left, right, s.time);
        let shown = PrintState { notch: js::round(s.notch), left, right, line_speed: js::round(s.line_speed), ..*s };
        upload(self.prints.update(&shown), sink);
        // A slow-changing screen: nothing is drawn while its data stay.
        if self.train.selected == Some(0)
            && let (Some(route), Some(data)) = (&mut self.route, s.display)
            && route.monitor.due(data, s.next)
        {
            route_canvas(&route.pen, &self.code, data, s.next);
            let [w, h] = ROUTE_CANVAS.map(|n| n as usize);
            sink.write_texture(route.texture.id, [0, 0, w as u32, h as u32], &route.pen.bitmap(0, 0, w, h).pixels);
        }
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
fn upload(list: Vec<Repaint>, sink: &mut dyn SceneSink) {
    for r in list {
        sink.write_texture(r.texture.id, [r.x, r.y, r.bitmap.width as u32, r.bitmap.height as u32], &r.bitmap.pixels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Instance, Shape};
    use crate::oracle::{Value, check, course};
    use crate::seoul::dispatch::{CabDisplay, Neighbour};
    use std::collections::HashMap;

    /// Keeps what the renderer would keep.
    #[derive(Default)]
    struct Stage {
        models: Vec<Model>,
        hidden: Vec<(usize, usize)>,
        written: HashMap<u64, usize>,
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
        let route = player.route.as_ref().filter(|_| player.train.selected == Some(0));
        // The web counts the blank canvas as the first version.
        let route = route.map_or(0, |r| 1 + stage.written.get(&r.texture.id).copied().unwrap_or(0));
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
        let call = |v: &Value| line.stops.iter().find(|s| s.name == v["name"].text()).unwrap().clone();
        Run {
            destination: input["destination"].text().into(),
            number: word("number"),
            type_: word("type"),
            calls: input["calls"].list().iter().map(call).collect(),
            network: None,
            clock: None,
        }
    }

    #[test]
    fn same_as_web() {
        check("train/player", |_, input| {
            let (course, kit, mut stage) = (course(input), Surfaces::default(), Stage::default());
            let mut player = PlayerTrain::new(&kit, "player", &course.line, &run(input, &course.line));
            player.show(&mut stage);
            for i in 0..player.train.cars() {
                player.place(&mut stage, i, *Matrix4::new().make_translation(i as f64 * 0.25, 1., i as f64 * 20.));
            }
            let mut looks = vec![look(&player, &stage, &kit)];
            for s in input["steps"].list() {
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
                        display: display.as_ref(),
                        changeover: None,
                        brakes: None,
                    };
                    player.update(&kit, &mut stage, &state);
                }
                looks.push(look(&player, &stage, &kit));
            }
            let feed = player.feed(0., false);
            assert_eq!(feed.as_ref().map(|f| f.shots.len()), player.feed.as_ref().map(|f| if f.monitor.size[0] == 336 { 4 } else { 1 }));
            assert!(player.feed(100., false).is_none());
            let out = Value::object([("looks", looks.into()), ("feed", feed.is_some().into())]);
            player.dispose(&kit, &mut stage);
            assert!(stage.models.iter().all(|m| m.draws.is_empty()));
            out
        });
    }

    /// `cargo test --release -p seoul-port player_costs -- --ignored --nocapture`
    #[test]
    #[ignore = "measures time"]
    fn player_costs() {
        let cases = crate::oracle::web("train/player");
        let ms = |from: std::time::Instant| from.elapsed().as_secs_f64() * 1000.;
        for (case, value) in cases.entries() {
            let input = &value["input"];
            let (course, kit, mut stage) = (course(input), Surfaces::default(), Stage::default());
            let at = std::time::Instant::now();
            let mut player = PlayerTrain::new(&kit, "player", &course.line, &run(input, &course.line));
            let made = ms(at);
            player.show(&mut stage);
            let shown = input["steps"].list().iter().find_map(|s| display(&s["display"]));
            let (mut still, mut moving) = (vec![], vec![]);
            for i in 0..120 {
                // Every other frame shows the numbers of the one before.
                let t = f64::from(i / 2);
                let state = PrintState {
                    speed: t,
                    notch: 3.,
                    line_speed: 80.,
                    time: 10. + t * 0.1,
                    remaining: 900.,
                    display: shown.as_ref(),
                    ..PrintState::standing(&course.line.stops[1].name)
                };
                let at = std::time::Instant::now();
                player.update(&kit, &mut stage, &state);
                if i % 2 == 0 { moving.push(ms(at)) } else { still.push(ms(at)) }
            }
            let middle = |v: &mut Vec<f64>| {
                v.sort_by(f64::total_cmp);
                (v[v.len() / 2], v[v.len() - 1])
            };
            let ((a, b), (c, d)) = (middle(&mut moving), middle(&mut still));
            println!("{case}: made in {made:.0} ms; update {a:.2} ms (worst {b:.2}) with new numbers, {c:.3} ({d:.3}) without");
        }
    }
}
