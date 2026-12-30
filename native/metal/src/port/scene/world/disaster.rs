//! A derailment in the scene: how the train goes, its damaged cars, sparks
//! and dust, the emergency services, and the cameras that watch it. The
//! methods `crash`, `callHelp`, `restore` and `lookOut` of `RailWorld` in
//! src/scene/world.ts, and src/scene/wreck-train.ts.
use super::build::Builder;
use super::lighting::Lighting;
use super::view::Mode;
use crate::course::Course;
use crate::geom::{Vector3, color, v3};
use crate::js;
use crate::lines::mix;
use crate::material::Surfaces;
use crate::model::{Draw, Model, ModelId, SceneSink, Shape as Solid};
use crate::scene::derailment::{Blow, Incident, Impact, Surroundings, Wreck, battery, mains};
use crate::scene::emergency::{Emergency, Responder, Site as Around, responders};
use crate::scene::wreck_body::{Crumple, Part, Shape, wreck_geometry};
use crate::scene::wreck_effects::WreckEffects;
use crate::scene::wreck_view::{Look, Site, WreckEye, WreckMode, scene_angle, wreck_eye};
use crate::train::coatings::Coatings;
use crate::train::fleet::TrainSpec;
use crate::train::index::Wardrobe;
use std::sync::Arc;

/// 구급차가 나타나기 전에 그 자리의 차가 빠져나갈 시간(초), 어림. 탈선은 3.6초보다 짧지 않다.
const ROOM: f64 = 3.;

/// A damaged car takes the place of the intact one when it is hit.
struct Body {
    car: usize,
    at: f64,
    model: ModelId,
    /// The whole car, or its front and rear.
    parts: usize,
    shown: bool,
}
struct Job {
    car: usize,
    at: f64,
}
/// Places in the world of trains that stand or run nearby.
pub struct Beside<'a, A: Surroundings + ?Sized> {
    pub around: &'a A,
    pub course: &'a Course,
    pub others: Vec<Vector3>,
}
impl<A: Surroundings + ?Sized> Surroundings for Beside<'_, A> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.around.ground(x, z)
    }
    fn roof(&self, x: f64, z: f64) -> f64 {
        self.around.roof(x, z)
    }
    fn siding(&self, x: f64, z: f64) -> bool {
        self.around.siding(x, z)
    }
    fn beside(&self, d: f64, side: f64) -> Option<f64> {
        let p = self.course.frame(d);
        let mut room = f64::INFINITY;
        for q in &self.others {
            let (x, z) = (q.x - p.x, q.z - p.z);
            if (x * p.dx + z * p.dz).abs() > 26. {
                continue;
            }
            let lateral = p.flat(z * p.dx - x * p.dz) * side;
            if lateral > 1. {
                room = js::min(room, lateral - 3.3);
            }
        }
        Some(room)
    }
}

/// The blows that are heard: the hardest, in the order they fall.
pub const HEARD: usize = 32;
pub fn heard(list: &[Impact]) -> Vec<Impact> {
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by(|a, b| list[*b].force.total_cmp(&list[*a].force));
    order.truncate(HEARD);
    order.sort_unstable();
    order.into_iter().map(|i| list[i]).collect()
}

/// Where the emergency vehicles will stand and how they are seen, then with
/// their model.
enum Plan {
    Places(Vec<Responder>),
    Model(Emergency, Model),
}

pub struct Disaster {
    pub wreck: Arc<Wreck>,
    site: Site,
    /// Of the train, and seconds since it came to rest.
    elapsed: f64,
    after: f64,
    pub outlook: Option<WreckEye>,
    bodies: Vec<Body>,
    works: Builder<usize, Job, (Model, f64)>,
    effects: WreckEffects,
    dust: ModelId,
    plan: Option<Plan>,
    help: Option<(Emergency, ModelId)>,
    /// The place and the angle of the report before they apply.
    view: Option<(Vector3, f64)>,
    place: Option<Vector3>,
    angle: f64,
}
impl Disaster {
    pub fn new(c: &Course, kit: &Surfaces, sink: &mut dyn SceneSink, incident: &Incident, around: &dyn Surroundings, spec: &TrainSpec, coatings: &Coatings) -> Self {
        let wreck = Arc::new(Wreck::new(c, incident, around));
        let (own, spec, coatings) = (wreck.clone(), spec.clone(), coatings.clone());
        let wardrobe = Wardrobe::default();
        let mut works = Builder::new(2, move |car, job: Job| (bend(&own, &spec, &coatings, &wardrobe, car), job.at));
        for (car, damage) in wreck.damage.iter().enumerate() {
            let torn = wreck.broken == Some(car);
            if damage.force <= 0.16 && !torn {
                continue;
            }
            let first = |test: &dyn Fn(&Impact) -> bool| wreck.impacts.iter().find(|k| k.car == car && test(k)).map(|k| k.at);
            let at = if torn {
                wreck.breaks
            } else {
                first(&|k| k.kind == Blow::Crash).or_else(|| first(&|k| k.at > 0.2)).unwrap_or(0.4)
            };
            // The one needed first is made first.
            works.request(car, js::min(at * 20., 250.) as u8, Job { car, at });
        }
        let train = &c.line.train;
        Self {
            site: Site { start: incident.position, side: incident.side, car: incident.car },
            elapsed: 0.,
            after: 0.,
            outlook: None,
            bodies: vec![],
            works,
            effects: WreckEffects::new(&wreck, train.length, train.width),
            dust: sink.insert(WreckEffects::model(kit)),
            plan: None,
            help: None,
            view: None,
            place: None,
            angle: 0.,
            wreck,
        }
    }
    /// Seconds since the train left the rails.
    pub fn moment(&self) -> f64 {
        self.elapsed + self.after
    }
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }
    /// The eye is above the ground although the track is not.
    pub fn surfaced(&self) -> Option<&WreckEye> {
        self.outlook.as_ref().filter(|o| o.sky && self.wreck.closed)
    }
    /// Shares of the lights on the mains and on the battery.
    pub fn power(&self) -> [f64; 2] {
        [mains(self.moment()), battery(self.moment())]
    }
    pub fn needs_help(&self, ended: bool) -> bool {
        ended && self.help.is_none()
    }
    /// The report appears in the frame in which the train stops. Work out
    /// before, one step in a frame, what else comes with it. Gives the places
    /// once, `ROOM` before, so that the cars there can drive off.
    pub fn expect_help(&mut self, c: &Course, kit: &Surfaces, elapsed: f64, around: &dyn Around) -> Option<Vec<Responder>> {
        if self.help.is_some() || elapsed < self.wreck.duration - ROOM {
            return None;
        }
        let mut found = None;
        self.plan = match self.plan.take() {
            None => {
                let places = self.places(c, around);
                found = Some(places.clone());
                Some(Plan::Places(places))
            }
            Some(Plan::Places(places)) => {
                let (help, model) = Emergency::new(kit, places);
                Some(Plan::Model(help, model))
            }
            ready => ready,
        };
        found
    }
    /// Fire engines, ambulances and police cars, once the train has stopped.
    /// Gives their places, which the traffic keeps clear of.
    pub fn call_help(&mut self, c: &Course, kit: &Surfaces, sink: &mut dyn SceneSink, around: &dyn Around) -> Vec<Responder> {
        let (help, model) = match self.plan.take() {
            Some(Plan::Model(help, model)) => (help, model),
            Some(Plan::Places(places)) => Emergency::new(kit, places),
            None => Emergency::new(kit, self.places(c, around)),
        };
        let places = help.places.clone();
        if let Some((place, angle)) = self.view {
            (self.place, self.angle) = (Some(place), angle);
        }
        self.help = Some((help, sink.insert(model.under_roof())));
        places
    }
    fn places(&mut self, c: &Course, around: &dyn Around) -> Vec<Responder> {
        let d = c.car(self.site.start, self.site.car as f64 + 0.5);
        let places = responders(c, d, &self.wreck, c.line.train.width, around);
        let near = &places[..places.len().min(3)];
        if !near.is_empty() {
            let spots: Vec<Vector3> = near.iter().map(|p| v3(p.x, p.y + 1.4, p.z)).collect();
            let mut sum = Vector3::default();
            for &p in &spots {
                sum.add(p);
            }
            let place = *sum.divide_scalar(near.len() as f64);
            self.view = Some((place, scene_angle(c, &self.wreck, self.site, place, around, &spots)));
        }
        places
    }
    /// `lookOut`: from outside, the cameras follow the wreck.
    pub fn look_out(&mut self, c: &Course, mode: Mode, turn: [f64; 2], aspect: f64, elapsed: f64, after: f64, around: &dyn Surroundings) {
        (self.elapsed, self.after) = (elapsed, after);
        let mode = match mode {
            Mode::Exterior => WreckMode::Exterior,
            Mode::Side => WreckMode::Side,
            Mode::Top => WreckMode::Top,
            Mode::Scene if self.place.is_none() => WreckMode::Exterior,
            Mode::Scene => WreckMode::Scene,
            _ => return self.outlook = None,
        };
        let look = Look { turn: turn[0], tilt: turn[1], small: js::max(0., 1.28 - aspect), place: self.place, angle: self.angle };
        self.outlook = Some(wreck_eye(mode, c, &self.wreck, self.site, elapsed, after, look, around));
    }
    /// Show the damaged cars that have been hit. `inside`: the car whose
    /// intact interior the viewer is in. Calls `hide` with the cars whose
    /// intact body changes. `whole` waits for every car that is due.
    pub fn show(&mut self, sink: &mut dyn SceneSink, inside: Option<usize>, whole: bool, mut hide: impl FnMut(&mut dyn SceneSink, usize, bool)) {
        while let Some((car, (model, at))) = if whole { self.works.wait() } else { self.works.poll() } {
            let parts = if self.wreck.broken == Some(car) { 2 } else { 1 };
            let model = sink.insert(model.under_roof());
            (0..parts).for_each(|i| sink.set_node_visible(model, i + 1, false));
            self.bodies.push(Body { car, at, model, parts, shown: false });
        }
        let width = self.wreck.width;
        for body in &mut self.bodies {
            let shown = self.elapsed >= body.at && inside != Some(body.car);
            if shown != body.shown {
                body.shown = shown;
                hide(sink, body.car, shown);
                (0..body.parts).for_each(|i| sink.set_node_visible(body.model, i + 1, shown));
            }
            if shown {
                for i in 0..body.parts {
                    let pose = self.wreck.pose(if i == 1 { self.wreck.cars } else { body.car }, self.elapsed, width);
                    sink.set_transform(body.model, i + 1, &pose.matrix());
                }
            }
        }
    }
    /// What the dark train, the work lamps and the beacons do to the light.
    pub fn light(&self, light: &mut Lighting) {
        darken(light, self.power()[0], self.outlook.filter(|o| self.wreck.closed && !o.sky));
        // Out of doors the tunnel lamps are free. They carry the beacons.
        if let Some((help, _)) = self.help.as_ref().filter(|_| light.outside > 0.5) {
            for (i, dot) in light.dots.iter_mut().enumerate() {
                match help.light(i, self.moment()) {
                    None => dot.intensity = 0.,
                    Some(glare) => {
                        (dot.position, dot.color, dot.intensity) = (glare.position, glare.color, glare.intensity);
                    }
                }
            }
        }
    }
    /// Sparks, dust and beacons. `day`: the brightness out of doors.
    pub fn animate(&mut self, sink: &mut dyn SceneSink, eye: Vector3, outside: f64, day: f64) {
        let t = self.moment();
        self.effects.update(sink, self.dust, t, eye, mix(0.10, day, outside));
        if let Some((help, id)) = &mut self.help {
            help.update(sink, *id, t);
        }
    }
    pub fn dispose(self, sink: &mut dyn SceneSink) {
        self.bodies.iter().for_each(|b| sink.remove(b.model));
        sink.remove(self.dust);
        if let Some((_, id)) = self.help {
            sink.remove(id);
        }
    }
    pub fn responders(&self) -> usize {
        self.help.as_ref().map_or(0, |h| h.0.places.len())
    }
    /// The cars that are shown damaged.
    pub fn replaced(&self) -> impl Iterator<Item = usize> {
        self.bodies.iter().filter(|b| b.shown).map(|b| b.car)
    }
}

/// The train without its mains, and the work lamps of a camera between the
/// walls of a tunnel.
pub(super) fn darken(light: &mut Lighting, power: f64, between: Option<WreckEye>) {
    if let Some(o) = between {
        // Nothing lights a tunnel once the train is dark. Work lamps by the
        // lens.
        let fill = &mut light.fill;
        fill.position = v3(o.eye.x, o.eye.y + 0.4, o.eye.z);
        fill.target = o.focus;
        fill.color = color(0xfff0d8);
        (fill.angle, fill.distance) = (1.04, 78.);
        fill.intensity = mix(150., 20., power);
    }
    light.bounce.intensity *= 0.12 + 0.88 * power;
    if power < 0.5 {
        light.bounce.color = color(0xff9a4a);
    }
}

/// `WreckedTrain.build`: a car with everything fixed to it, bent and torn.
fn bend(wreck: &Wreck, spec: &TrainSpec, coatings: &Coatings, wardrobe: &Wardrobe, car: usize) -> Model {
    let torn = wreck.broken == Some(car);
    let shape = Shape { length: spec.length, width: spec.width, height: spec.height };
    let crumple = Crumple::new(shape, wreck.damage[car], car, torn);
    let mut out = Model::default();
    let parts = if torn { &[Part::Front, Part::Rear][..] } else { &[Part::Whole] };
    for _ in parts {
        out.node(0, crate::geom::Matrix4::new());
    }
    for (i, part) in parts.iter().enumerate() {
        for f in wardrobe.fixtures(spec, car) {
            let Some(shape) = wreck_geometry(&f.shape, &crumple, *part, f.turned, f.kind == 1) else { continue };
            let node = if f.turned { out.node(i + 1, crate::train::index::about()) } else { i + 1 };
            let mut draw = Draw::new(Solid::Coach(Arc::new(shape)), coatings.keys[f.kind]);
            draw.depth = f.depth.then_some(coatings.depth);
            draw.node = node;
            draw.cast_shadow = if f.own { f.kind == 0 } else { f.kind != 1 };
            draw.receive_shadow = !f.own || f.kind == 0;
            out.push(draw);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hardest_blows_are_heard_in_their_order() {
        let blow = |i: usize| Impact { at: i as f64, force: (i * 37 % 50) as f64 / 50., car: 0, kind: Blow::Crash };
        let list: Vec<Impact> = (0..50).map(blow).collect();
        let got = heard(&list);
        assert_eq!(got.len(), HEARD);
        assert!(got.windows(2).all(|w| w[0].at < w[1].at));
        let least = got.iter().map(|k| k.force).fold(1., f64::min);
        assert_eq!(list.iter().filter(|k| k.force >= least).count(), HEARD);
        assert_eq!(heard(&list[..5]).len(), 5);
    }
}
