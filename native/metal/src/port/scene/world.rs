//! src/scene/world.ts. `RailWorld` puts the parts of the scene together
//! and runs one frame; what it shows goes to a `SceneSink`, and what the
//! renderer needs besides is in its public fields.
pub mod boarding;
pub mod build;
pub mod cabin;
#[cfg(test)]
mod circle;
pub mod controls;
pub mod disaster;
pub mod floor_plane;
pub mod footing;
pub mod ground;
#[cfg(test)]
mod express;
#[cfg(test)]
mod late;
pub mod lighting;
pub mod pieces;
pub mod player;
pub mod seam;
pub mod shelter;
#[cfg(any(test, feature = "oracle"))]
pub mod stage;
pub mod state;
pub mod stream;
pub mod stroll;
#[cfg(test)]
mod tests;
pub mod trains;
#[cfg(test)]
mod viaduct;
pub mod view;
pub mod work;

use self::boarding::{ABOARD, CROSSING, Doorway};
use self::build::Builder;
use self::disaster::{Beside, Disaster, heard};
use self::footing::Footing;
use self::ground::{GroundStream, GroundView, Grounds};
use self::lighting::{Lamps as Switches, Lighting, Portal, SkySwap, lights, portals};
use self::pieces::Shown;
use self::player::Player;
use self::seam::{Seam, Viewer};
use self::shelter::Shelter;
use self::stream::{Change, SECTION, Stream, urgent};
use self::stroll::{HURRY, PACE};
use self::trains::OtherTrains;
use self::view::{Mode, Post, View};
use self::work::{Job, Key, Piece, Queue, Rank, Section, Workshop};
use crate::stages::{self, Stage as Step};
use super::adaptive::ResolutionPolicy;
use super::airport_stations::airport_light;
use super::bridges::spans;
use super::cityscape::{self, Blocks, City, Skyline, near_daylight};
use super::clearance::Clearance;
use super::concourse::Upstairs;
use super::crossing_line;
use super::cut_sides::own_sides;
use super::far_bridges::{BridgeLight, FarBridges};
use super::derailment::Surroundings;
use super::emergency::{Site, Street as Way};
use super::flight::{FlightMode, Stand};
use super::passages::Passages;
use super::person::{Controls, Terrain};
use super::solids::Shell;
use super::gyeongwon_river::CrossingMotion;
use super::points::{self, TongueMotion};
use super::land::{Land, Surface};
use super::distant_city;
use super::evening_glow::steps;
use super::evening_lights::{self, Lit};
use super::far_corridor::{CORRIDOR, corridor_level, corridor_light};
use super::materials::{LightMode, Turn, by_light, by_sun, darkness, daylight_left, lighting_mode, sky_turn, sun_height, turning};
use super::riverbus::{self, RiverBus};
use super::platform_finish::CANOPY_LAMP;
use super::shop_hours::{Trade, trade};
use super::rail_signals::places;
use super::stations::line2_campus::WINDOW_GLARE;
use super::rivers::{self, Reflection, Rivers, WATER, water_material};
use super::road_rail::crossing_poses;
use super::road_traffic::park;
use super::seoul_land::SeoulLand;
use super::signal_traffic::Estimates;
use super::station::Station;
use super::town::Town;
use super::gimpo_trains::Across;
use super::traffic::free_timetable;
use super::street_finish::{SignSheet, road_sky, street_lighting, street_materials, wet_roads};
use super::street_walkers::Parade;
use super::train_contact::Contact;
use super::way::{Gap, flatten};
use super::wayside::{Lamps, Sight};
use super::weather::{Cover, GroundCover, WeatherEffects, WeatherFrame, bridge_cover};
use super::windscreen::{Drops, Shower, Windscreen};
use crate::course::{Course, Platform};
use crate::js;
use crate::scene::lane_station::prepare;
use crate::drive::wiper::Speed;
use crate::geom::{Color, Vector3, v3};
use crate::lines::{Network, smoothstep};
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};
use crate::model::{ModelId, SceneSink};
use crate::seoul::city::read;
use crate::seoul::dispatch::Dispatch;
use crate::seoul::environment::{Preferences, Quality, Weather};
use crate::seoul::service::{read_runs, runs_file};
use crate::texture::Texture;
use crate::simulation::{self, Phase, Simulation};
use crate::train::player::FeedShots;
use crate::train::saloon_profile::passenger_seat;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const GLAZING: Mat = mat("gwangmyeong-glazing");

type Picture = Box<dyn FnOnce() -> Texture + Send>;
struct Track {
    shown: Shown,
    lamps: Option<Lamps>,
    crossing: Option<CrossingMotion>,
    tongues: Option<TongueMotion>,
}
struct Stop {
    station: Box<Station>,
    /// Drawn in this order: the doors for the other trains, the lining of
    /// the stairs, the body, then the three sets of sliding parts.
    rows: Vec<[ModelId; 2]>,
    shaft: Option<Shown>,
    body: Shown,
    slides: [ModelId; 3],
    /// The ticket hall takes the place of the lining while `open`.
    hall: Option<Shown>,
    open: bool,
}
/// The land and the roofs as a flight sees them, and what a person walks on.
struct Air(Arc<City>, Arc<SeoulLand>, Footing);
impl Terrain for Air {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.bed(x, z).max(self.1.data.water.river_surface(x, z)).max(self.1.surface.streams.level(x, z))
    }
    fn bed(&self, x: f64, z: f64) -> f64 {
        self.1.ground(x, z)
    }
    fn open(&self, x: f64, z: f64) -> bool {
        self.1.surface.open(x, z)
    }
    fn ready(&self, d: f64, x: f64, z: f64) -> bool {
        self.2.ready(d, x, z)
    }
    fn stamp(&self) -> u64 {
        self.2.stamp()
    }
    fn shells(&self, d: f64, x: f64, z: f64, each: &mut dyn FnMut(&Shell)) {
        self.2.shells(d, x, z, each)
    }
}

impl Surroundings for Air {
    fn woods(&self, x: f64, z: f64) -> bool {
        self.1.class(x, z) == 2
    }
    fn yard(&self, x: f64, z: f64) -> bool {
        self.1.yard(x, z)
    }
    fn siding(&self, x: f64, z: f64) -> bool {
        self.1.on_track(x, z, 1.5, 1.5, 0.)
    }
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.bed(x, z)
    }
    fn roof(&self, x: f64, z: f64) -> f64 {
        self.0.roof(x, z)
    }
}
impl Site for Air {
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, yaw: f64) -> bool {
        self.1.on_track(x, z, w, l, yaw)
    }
    fn water(&self, x: f64, z: f64) -> bool {
        self.1.class(x, z) == 1
    }
    fn overpass(&self, x: f64, z: f64) -> bool {
        self.1.overpass(x, z)
    }
    fn street(&self, x: f64, z: f64) -> Option<Way> {
        self.1.street(x, z)
    }
}

/// The scene of one trip on a line of Seoul.
pub struct RailWorld {
    pub course: Arc<Course>,
    pub kit: Arc<Surfaces>,
    pub view: View,
    pub player: Player,
    pub others: OtherTrains,
    /// For the renderer, after `render`.
    pub lighting: Lighting,
    /// What falls into the cab from outside, its lamp, and when.
    cab_light: [f64; 3],
    pub weather: WeatherEffects,
    pub reflection: Reflection,
    /// The saloon cameras to draw before the scene.
    pub feed: Option<FeedShots>,
    pub resolution: ResolutionPolicy,
    /// The device is too slow: take the pictures of the river and of the
    /// saloon cameras less often.
    pub sparing: bool,
    /// Goes up when the reflections of the station have to be taken again.
    pub settings: u32,
    pub day: LightMode,
    /// 가게의 영업시간. `day`와 함께 1분마다 본다.
    trade: Option<Trade>,
    /// 해의 높이(도).
    sun: f64,
    /// 낮과 저녁, 저녁과 밤 사이를 넘어가는 동안만 있다. 켜지는 창과 등이 따른다.
    turn: Option<Turn>,
    /// 하늘과 거기서 오는 빛의 것. 저녁과 밤 사이가 더 길다.
    sky: Option<Turn>,
    /// 켜진 창과 가로등의 몫.
    lit: Lit,
    /// 먼 시가지에 지난번 쓴 밝기가 넘어가는 동안이나 낮이 남은 저녁의 것이다.
    turned: bool,
    disaster: Option<Disaster>,
    net: Arc<Network>,
    air: Air,
    passages: Passages,
    stream: Stream,
    seam: Seam,
    work: Queue,
    /// Pictures of the departure boards on their way, by material.
    boards: Builder<Mat, Picture, Texture>,
    track: HashMap<i64, Track>,
    /// Fences on the ground.
    gaps: Vec<Gap>,
    stations: HashMap<usize, Stop>,
    bridges: HashMap<usize, Option<Shown>>,
    /// 엇갈려 지나는 다른 노선의 고가. 짓는 동안에는 속이 비어 있다.
    viaduct: Option<Option<Shown>>,
    ground: GroundStream,
    skyline: Skyline,
    far_bridges: FarBridges,
    rivers: Rivers,
    water: ModelId,
    planes: Vec<bool>,
    river_bus: RiverBus,
    parade: Parade,
    portals: Vec<Portal>,
    estimates: Estimates,
    signs: Arc<SignSheet>,
    minute: Option<f64>,
    street_light: Option<(LightMode, f64)>,
    cover: Option<GroundCover>,
    windscreen: Option<Windscreen>,
    /// Of this frame, while the glass is wet.
    drops: Option<Arc<Drops>>,
    /// `Simulation::elapsed` and the place of the train when the glass was
    /// last looked at.
    wiped: Option<[f64; 2]>,
    /// How far the doors to the next cars are open, in front and at the back.
    ends: [f64; 2],
    /// The time of that, and the car.
    slid: Option<(f64, usize)>,
    pace: f64,
    /// The side on which the doors are open at a platform, 1 on the right.
    door: Option<f64>,
    /// Where the eye was before somebody got on or off, and since when it
    /// moves on.
    crossing: Option<(Vector3, Option<f64>)>,
    /// The car next to the passenger's that shows its interior too.
    beside: Option<usize>,
    /// Since the last frame.
    strolled: bool,
    loaded: bool,
    /// Stations up to here along the way have been prepared, by the thread that may still be at it.
    prepared: (f64, Option<std::thread::JoinHandle<()>>),
    /// 이 선로의 신호기 자리를 미리 셈하는 스레드.
    heads: Option<std::thread::JoinHandle<()>>,
}

/// How far ahead `prepare` looks: some minutes, so that no station has to wait for it.
const PREPARED: f64 = 6000.;

/// Threads that build. The rest of the machine draws and plays.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 6))
}

/// 뒤에서 기다릴 값을 미리 셈하는 스레드. 만들지 못하면 그 값은 묻는 쪽이 셈한다.
fn early<'s>(s: &'s std::thread::Scope<'s, '_>, work: impl FnOnce() + Send + 's) {
    let _ = std::thread::Builder::new().name("early".into()).stack_size(8 << 20).spawn_scoped(s, work);
}

impl RailWorld {
    /// Everything of the line that takes reading files or long sums. It may
    /// run on any thread, before the first `render`.
    pub fn open(sim: &Simulation, net: &Arc<Network>, mode: Mode, aspect: f64, sink: &mut dyn SceneSink) -> Result<Self, String> {
        let course = sim.course.clone();
        let (c, map) = (&*course, crate::seoul::trunk::scenery(&course).course);
        assert!(c.line.code.starts_with('K'), "only the lines of Seoul are ported");
        let kit = Surfaces::open();
        sink.begin(&kit);
        street_materials(&kit);
        water_material(&kit);
        super::ballast::ballast_of(&kit, c);
        let signs = SignSheet::of(&kit);
        // None of these waits for another. The trains make materials in no
        // fixed order there, so they get their places when they are shown.
        kit.order_by_draws(true);
        let (own, other, dispatch, blocks, ground, timetable, across) = std::thread::scope(|s| {
            let own = s.spawn(|| stages::time(Step::Train, || Player::assemble(c, &kit, sim, net)));
            let other = s.spawn(|| stages::time(Step::Train, || OtherTrains::assemble(c, &kit)));
            let metro = matches!(c.line.code.as_bytes(), [b'K', b'2'..=b'8', ..]);
            let dispatch = s.spawn(move || metro.then(|| dispatch(sim, net)));
            let blocks = s.spawn(|| {
                let blocks = stages::time(Step::Read, Blocks::load);
                // 땅을 셈한 뒤에 여는 스레드가 혼자 그리던 것. 그동안 다른 스레드는 모두 이것을 기다렸다.
                stages::time(Step::Terrain, super::road_models::warm);
                blocks
            });
            let timetable = s.spawn(|| free_timetable(&sim.plan, c, net, |f| read(&format!("data/{f}")).ok()));
            let across = s.spawn(|| Across::open(c, net, |f| read(&format!("data/{f}")).ok()));
            // 옆 노선과 갈라지는 노선의 선형은 간격 검사와 땅이 차례로 찾는다. 기다리지 않게 함께 만들기 시작한다.
            for beside in [&map.track.others, &map.track.fork, &map.track.crossed, &map.track.beneath, &map.track.line_one].into_iter().flatten() {
                s.spawn(|| stages::time(Step::Track, || beside.courses().len()));
            }
            // 땅을 깎고, 첫 화면의 신호기를 세우며 차례로 기다리던 것. 땅을 묻지 않는 값이라 옆
            // 노선을 기다리는 동안 셈한다.
            early(s, || {
                stages::time(Step::Terrain, || own_sides(&map, 0.));
            });
            early(s, || stages::time(Step::Track, || places::warm(&map)));
            // 열차를 놓을 때 이 스레드가 혼자 만들며 기다리던 것.
            early(s, || stages::time(Step::Train, super::passengers::warm));
            let envelope = s.spawn(|| stages::time(Step::Track, || Arc::new(Clearance::new(&map))));
            fn done<T>(thread: std::thread::ScopedJoinHandle<T>) -> T {
                thread.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
            }
            let ground = stages::time(Step::Read, Grounds::load_files).map(|(data, hills, power)| {
                let envelope = done(envelope);
                (stages::time(Step::Terrain, || SeoulLand::new(&map, &data, &envelope)), data, hills, power)
            });
            (done(own), done(other), done(dispatch), done(blocks), ground, done(timetable), done(across))
        });
        kit.order_by_draws(false);
        let span = stages::during(Step::Terrain);
        let ((land, data, hills, power), blocks) = (ground?, blocks?);
        land.attach_verges();
        land.attach_to(&course);
        // 탈선한 열차를 되돌리지 않고 떠났으면, 함께 쓰는 줄기에 그때 쓰러진 울타리가 적혀 있다.
        flatten(&course, vec![]);
        // 첫 구간들을 짓는 스레드가 모두 이 값을 기다린다. 땅이 붙은 뒤로는 바뀌지 않으므로 열차를 만드는 동안 셈한다.
        let heads = places::korail(&course).then(|| {
            let (course, land) = (course.clone(), land.clone());
            let work = move || {
                places::placed(&course);
                // 선로는 땅을 붙잡지 않는다. 셈하는 동안 사라지면 구내의 선로를 놓친다.
                drop(land);
            };
            std::thread::Builder::new().name("early".into()).stack_size(8 << 20).spawn(work).ok()
        });
        let grounds = Grounds::new(&land, &kit, hills, power);
        let (floor, sky) = (grounds.clearance(), grounds.clone());
        drop(span);
        let city = City::new(
            map,
            kit.clone(),
            land.clone(),
            Box::new(move |x, z, w, l, yaw| floor(x, z, w, l, yaw)),
            land.roads.clone(),
            blocks,
            Box::new(move |b, x, z, tower| sky.skyline(b, x, z, tower)),
            park,
        )
        .with_town(stages::time(Step::Read, Town::open));
        let city = Arc::new(city);
        let roofs = Arc::downgrade(&city);
        land.set_roofs(move |x, z| roofs.upgrade().map_or(f64::NEG_INFINITY, |city| city.roof(x, z)));
        let covers = Arc::downgrade(&city);
        land.set_covers(move |x, z| covers.upgrade().map_or(f64::NEG_INFINITY, |city| city.covering(x, z)));
        let (rivers, model) = Rivers::new(c, &data.water);
        let planes = model.draws.iter().take(model.draws.len() - 2).map(|d| d.visible).collect();
        let water = sink.insert(model);

        let mut player = stages::time(Step::Train, || Player::new(own, &kit, sink, dispatch));
        stages::time(Step::Train, || player.prepare());
        let windscreen = player.windscreen();
        // The threads of the workshop make materials in any order.
        kit.order_by_draws(true);
        let workshop = Arc::new(Workshop { course: course.clone(), kit: kit.clone(), net: net.clone(), grounds: grounds.clone(), city: city.clone() });
        let mut out = Self {
            view: View::new(c, mode, aspect),
            others: stages::time(Step::Train, || OtherTrains::new(other, c, &kit, sink, [sim.position, sim.elapsed], timetable)),
            player,
            lighting: Lighting::default(),
            cab_light: [0.; 3],
            weather: WeatherEffects::default(),
            reflection: Reflection::default(),
            feed: None,
            resolution: ResolutionPolicy::new(),
            sparing: false,
            settings: 0,
            day: LightMode::Day,
            trade: None,
            sun: 90.,
            turn: None,
            sky: None,
            lit: Lit::chosen(LightMode::Day),
            turned: false,
            disaster: None,
            net: net.clone(),
            air: Air(city.clone(), land.clone(), Footing::new(workshop.clone())),
            passages: Passages::default(),
            stream: Stream::default(),
            seam: Seam::default(),
            work: workshop.open(threads()),
            boards: Builder::new(1, |_, draw: Picture| draw()),
            track: HashMap::new(),
            gaps: vec![],
            stations: HashMap::new(),
            bridges: HashMap::new(),
            viaduct: None,
            ground: GroundStream::new(&grounds),
            skyline: Skyline::new(city, &data.towers),
            far_bridges: FarBridges::new(&kit, c),
            rivers,
            water,
            planes,
            river_bus: RiverBus::default(),
            parade: Parade::default(),
            portals: portals(c),
            estimates: Estimates::default(),
            signs,
            minute: None,
            street_light: None,
            cover: None,
            windscreen,
            drops: None,
            wiped: None,
            ends: [0.; 2],
            slid: None,
            pace: 0.,
            door: None,
            crossing: None,
            strolled: false,
            beside: None,
            loaded: false,
            prepared: (f64::NEG_INFINITY, None),
            heads: heads.flatten(),
            course,
            kit,
        };
        out.others.across = across;
        out.switch_to(sim, mode, sink);
        Ok(out)
    }
    /// Memory has run short: let go of what is out of sight, and keep less of it from now on.
    pub fn spare(&mut self) {
        self.stream.shorten();
        self.others.spare();
    }
    pub fn switch_to(&mut self, sim: &Simulation, mode: Mode, sink: &mut dyn SceneSink) {
        if mode.flight().is_some() || self.view.flying() {
            self.stream.refresh();
        }
        self.view.switch_to(&self.course, &self.air, &state::motion(sim), mode);
        self.player.set_car(&self.kit, sink, self.view.listener_car());
    }
    /// Put the eye in place for a capture, after `switch_to`. Angles are
    /// radians to the right and up, `fov` in degrees.
    pub fn stand(&mut self, sim: &Simulation, stand: Option<Stand>, turn: f64, tilt: f64, fov: Option<f64>) {
        match self.view.mode.flight() {
            Some(mode) => self.view.flight.stand(&self.course, &self.air, mode, sim.position, stand, turn, tilt),
            None => self.view.aim(-turn, tilt),
        }
        if let Some(fov) = fov {
            self.view.set_fov(&self.course, fov);
        }
        self.stream.refresh();
    }
    pub fn passenger_choice(&mut self, sim: &Simulation, index: usize, sitting: bool, sink: &mut dyn SceneSink) {
        self.view.passenger_choice(&self.course, &self.air, &state::motion(sim), &self.player.body, index, sitting);
        self.player.set_car(&self.kit, sink, self.view.car);
    }
    pub fn reset(&mut self, sim: &Simulation) {
        self.view.reset(&self.course, &self.air, &state::motion(sim));
    }
    pub fn move_flight(&mut self, dt: f64, held: Controls) {
        self.view.move_flight(&self.course, &self.air, dt, held);
        if !self.on_foot() {
            return;
        }
        let person = &mut self.view.flight.person;
        let to = self.passages.through(&self.course, &*self.air.1, &self.air, person, |i| self.stations.contains_key(&i));
        if let Some(to) = to {
            self.view.flight.arrive(to);
            self.view.mode = Mode::Free;
            self.stream.refresh();
        }
    }
    /// Somebody who has walked up to an open door of the train gets on. Call
    /// this after `move_flight`.
    pub fn board(&mut self, sink: &mut dyn SceneSink) {
        let Some(side) = self.door.filter(|_| self.view.mode == Mode::Free) else { return };
        let (person, body) = (&self.view.flight.person, &self.player.body);
        let found = self.view.coaches.iter().enumerate().find_map(|(car, coach)| {
            let back = *coach.rotation.clone().invert();
            let mut p = v3(person.eye.x, person.feet, person.eye.z);
            p.sub(coach.position).apply_quaternion(back);
            let way = *v3(person.wish.0, 0., person.wish.1).apply_quaternion(back);
            let doors = Doorway { side, half: body.width / 2., doors: &self.player.spec().ways_in(car) };
            let level = (p.y - body.floor).abs() < 0.6;
            doors.enter([p.x, p.z], [way.x, way.z]).filter(|_| level).map(|z| (car, z))
        });
        let Some((car, z)) = found else { return };
        let x = side * (body.width / 2. - ABOARD);
        self.crossing = Some((self.view.eye.position, None));
        self.view.board(car);
        self.stream.refresh();
        self.player.set_car(&self.kit, sink, car);
        self.put([x, z]);
    }
    /// Somebody in the saloon who walks out of an open door gets off. False
    /// if there is none that way.
    fn alight(&mut self, way: [f64; 2], sink: &mut dyn SceneSink) -> bool {
        let Some(side) = self.door.filter(|_| self.view.mode.riding() && !self.view.sitting) else { return false };
        let body = &self.player.body;
        let doors = Doorway { side, half: body.width / 2., doors: &self.player.spec().ways_in(self.view.listener_car()) };
        if self.view.whereabouts().and_then(|at| doors.leave(at, way)).is_none() {
            return false;
        }
        let (c, d) = (&*self.course, self.view.eye_distance);
        let edge = c.nearest(d).edge;
        let spot = |[far, along]: [f64; 2]| {
            let p = c.place(d + along, side * (edge + far), body.floor);
            v3(p.x, p.y, p.z)
        };
        let spots = boarding::spots().map(spot).collect();
        self.crossing = Some((self.view.eye.position, None));
        self.view.alight(spots, d);
        self.stream.refresh();
        self.player.set_car(&self.kit, sink, self.view.listener_car());
        true
    }
    /// Set a person down on the platform where the train stands, beside its
    /// first cars or farther back, wherever there is room.
    pub fn land(&mut self, sim: &Simulation) {
        let c = &*self.course;
        let st = sim.current_platform();
        let (side, floor) = (c.door_side(st), self.player.body.floor);
        let ahead = st.berth + (c.half_train - 14.).min(st.half - 4.).max(0.);
        let row = |i: u32| ahead - f64::from(i) * 0.7;
        let spots: Vec<Vector3> = (0..).map(row).take_while(|d| *d > st.berth.min(st.d) - st.half + 4.)
            .flat_map(|d| [1.6, 1.2, 2.2].map(|far| c.place(d, side * (st.edge + far), floor)))
            .map(|p| v3(p.x, p.y, p.z))
            .collect();
        if !spots.is_empty() {
            self.view.flight.step_out(spots, ahead, c.frame(ahead).yaw + side * 0.5, -0.06);
            self.stream.refresh();
        }
    }
    /// The way of the eye between the two floors. `now` is in ms.
    fn cross(&mut self, now: f64) {
        let Some((from, since)) = &mut self.crossing else { return };
        let left = 1. - smoothstep(0., CROSSING, (now - *since.get_or_insert(now)) / 1000.);
        let to = &mut self.view.eye.position;
        // Farther than a step is no step: nothing was free by the door.
        if left <= 0. || from.distance_to_squared(*to) > 16. {
            self.crossing = None;
        } else {
            to.lerp(*from, left);
        }
    }
    /// The viewer is a person, walking or in the air.
    fn on_foot(&self) -> bool {
        self.view.mode.flight().is_some_and(|mode| mode.person())
    }
    /// The next movement of a person will not be held up by building.
    #[cfg(any(test, feature = "oracle"))]
    pub fn surrounded(&self) -> bool {
        let f = &self.view.flight;
        self.loaded && self.air.ready(f.distance, f.person.eye.x, f.person.eye.z)
    }
    #[cfg(any(test, feature = "oracle"))]
    pub fn arrive(&mut self, to: super::passages::Arrival) {
        self.view.flight.arrive(to);
        self.view.mode = Mode::Free;
        self.stream.refresh();
    }
    /// Both ends of the way through every exit of a station: the street in
    /// front of it, and the stairs to the platforms. One without exits only
    /// has the platforms.
    #[cfg(any(test, feature = "oracle"))]
    pub fn ways(&self, station: usize) -> Vec<super::passages::Arrival> {
        let (c, st, land) = (&*self.course, &self.course.stations[station], &*self.air.1);
        let p = c.frame(st.d);
        let near = |e: &&super::subway_entrances::Entry| e.station == st.stop.name && (p.x - e.x).hypot(p.z - e.z) < 500.;
        let ways = super::subway_entrances::entrances().filter(near);
        let mut out: Vec<_> = ways.flat_map(|e| [Passages::street(e, st.d, land), Passages::inside(c, land, st, Some(e))]).collect();
        if out.is_empty() {
            out.push(Passages::inside(c, land, st, None));
        }
        out
    }
    /// `move_flight`, and where the frame after it finds the person.
    #[cfg(any(test, feature = "oracle"))]
    pub fn step_flight(&mut self, sim: &Simulation, dt: f64, held: Controls) {
        self.move_flight(dt, held);
        if let Some(mode) = self.view.mode.flight() {
            self.view.flight.update(&self.course, &self.air, mode, sim.position);
        }
    }
    /// Puts a model in the way of a person, or takes it away again.
    #[cfg(any(test, feature = "oracle"))]
    pub fn block(&mut self, model: Option<&crate::model::Model>) {
        self.air.2.block(model);
    }
    /// The screen doors of the station nearest to the eye.
    pub fn screens(&self) -> Option<&crate::around::Screens> {
        let d = if self.view.flying() { self.view.flight.distance } else { self.view.eye_distance };
        let stop = self.stations.get(&self.course.nearest(d).index)?;
        Some(&stop.station.screens)
    }
    /// How fast a person is, and how high above the ground.
    pub fn in_air(&self) -> [f64; 2] {
        let person = &self.view.flight.person;
        [person.speed(), person.height(&self.air)]
    }
    pub fn move_cab(&mut self, metres: f64) {
        if self.view.in_cab() && self.view.post().at.is_some() {
            self.pace_cab([0., metres]);
        } else {
            self.view.move_cab(&self.player.body, metres);
        }
    }
    /// Walk by metres in the space of the car.
    fn pace_cab(&mut self, by: [f64; 2]) -> f64 {
        let Some(plan) = self.player.cab() else { return 0. };
        self.view.pace(&plan, &self.player.company(), &self.player.body, by)
    }
    /// Walk about in the cab for `dt` seconds. Each way is from -1 to 1.
    pub fn pace_about(&mut self, dt: f64, forward: f64, right: f64, fast: bool) {
        self.view.settle_down(dt);
        if forward == 0. && right == 0. || !self.view.in_cab() {
            return;
        }
        let v = PACE * if fast { HURRY } else { 1. } / forward.hypot(right).max(1.);
        let far = self.pace_cab(self.view.bearing(forward * v * dt, right * v * dt));
        self.pace = if dt > 0. { far / dt } else { 0. };
        self.strolled = true;
    }
    pub fn sit_down(&mut self) {
        self.view.sit_down(&self.player.body);
    }
    pub fn sit_anew(&mut self) -> bool {
        self.view.sit_anew(&self.player.body)
    }
    pub fn take_post(&mut self, post: Post) {
        self.view.take_post(self.player.cab().as_deref(), &self.player.body, post);
    }
    pub fn zoom(&mut self, amount: f64) {
        self.view.zoom(&self.course, amount);
    }
    /// Lines 2 to 8 have a dispatch screen on the desk.
    pub fn focus_dispatch(&mut self) {
        if self.player.has_dispatch() {
            self.view.focus_dispatch(&self.course);
        }
    }
    pub fn walk(&mut self, forward: f64, across: f64) {
        self.view.walk(&self.player.body, forward, across);
    }
    /// Walk through the train for `dt` seconds. Each way is from -1 to 1.
    pub fn stroll(&mut self, dt: f64, forward: f64, right: f64, fast: bool, sink: &mut dyn SceneSink) {
        let Some(plan) = self.player.plan(self.view.car).filter(|_| self.disaster.is_none()) else { return };
        let long = forward.hypot(right).max(1.) / if fast { HURRY } else { 1. };
        let [forward, right] = [forward, right].map(|v| v / long * PACE * dt);
        if self.alight(self.view.bearing(forward, right), sink) {
            return;
        }
        let (far, changed) = self.view.stroll(&plan, &self.player.company(), &self.player.body, forward, right);
        self.pace = if dt > 0. { far / dt } else { 0. };
        self.strolled = true;
        if changed {
            self.player.set_car(&self.kit, sink, self.view.car);
        }
    }
    /// Sit down nearby or stand up. False if no empty seat is in reach.
    pub fn settle(&mut self) -> bool {
        let Some(plan) = self.player.plan(self.view.car).filter(|_| self.view.mode.riding()) else { return false };
        self.view.settle(&plan, &self.player.company(), &self.player.body)
    }
    /// Metres per second a passenger walks over the floor of the car.
    pub fn pace(&self) -> f64 {
        self.pace
    }
    /// How far the doors to the next cars are open, in front and at the back.
    pub fn end_doors(&self) -> [f64; 2] {
        self.ends
    }
    /// Back to where the passenger was when the trip was kept.
    pub fn put(&mut self, at: [f64; 2]) {
        if let Some(plan) = self.player.plan(self.view.car) {
            let sitting = std::mem::take(&mut self.view.sitting);
            self.view.put(plan.stand(at));
            if sitting && !self.view.settle(&plan, &self.player.company(), &self.player.body) {
                self.view.sitting = true;
            }
        }
    }
    /// Work out how the derailment goes. Its length depends on it.
    pub fn crash(&mut self, sim: &mut Simulation, sink: &mut dyn SceneSink) {
        let Some(incident) = &mut sim.derailment else { return };
        if self.disaster.is_some() {
            return;
        }
        let course = self.course.clone();
        let around = Beside { around: &self.air, course: &course, others: self.others.places().collect() };
        let (spec, coatings) = (self.player.spec(), self.player.coatings());
        let disaster = Disaster::new(&course, &self.kit, sink, &incident.incident(), &around, spec, coatings);
        incident.duration = disaster.wreck.duration;
        incident.impacts = Default::default();
        for (slot, blow) in incident.impacts.iter_mut().zip(heard(&disaster.wreck.impacts)) {
            *slot = Some(blow);
        }
        self.run_down(disaster.wreck.trampled(&course, incident.position, disaster.wreck.width));
        self.view.leave_post();
        self.view.wreck = Some(disaster.wreck.clone());
        self.disaster = Some(disaster);
    }
    /// Build the sections again whose fences fall or stand up. The old ones
    /// stay until then.
    fn run_down(&mut self, list: Vec<Gap>) {
        let touched = |i: &i64| self.gaps.iter().chain(&list).any(|g| g.a < (i + 1) as f64 * SECTION && g.z > *i as f64 * SECTION);
        let stale: Vec<i64> = self.track.keys().copied().filter(touched).collect();
        flatten(&self.course, list.clone());
        self.gaps = list;
        for i in stale {
            self.work.cancel(Key::Section(i));
            self.work.request(Key::Section(i), Rank::Track as u8, Job::Beside(self.ground.streets_now()));
        }
    }
    /// Back to the intact train, a while before the derailment.
    pub fn restore(&mut self, sink: &mut dyn SceneSink) {
        (self.view.wreck, self.view.outlook) = (None, None);
        if let Some(disaster) = self.disaster.take() {
            for car in disaster.replaced() {
                self.player.show_car(sink, car, true);
            }
            disaster.dispose(sink);
            self.ground.close(&[], true);
            self.run_down(vec![]);
        }
    }
    /// How many emergency vehicles have come.
    pub fn responders(&self) -> usize {
        self.disaster.as_ref().map_or(0, Disaster::responders)
    }
    /// `updateSettings`, after a change of the preferences.
    pub fn update_settings(&mut self) {
        self.minute = None;
        self.settings += 1;
        self.resolution.reset();
    }
    /// `audioMode`
    pub fn audio_mode(&self) -> Mode {
        if self.view.flying() || self.view.mode.outside() { Mode::Exterior } else { self.view.mode }
    }
    /// New names on the signs: the stations are built again.
    pub fn refresh_signs(&mut self, sink: &mut dyn SceneSink) {
        self.settings += 1;
        self.forget_seam();
        for i in self.stream.rebuild_stations() {
            self.drop_station(i, sink);
        }
    }

    fn update_day(&mut self, sim: &Simulation, prefs: &Preferences) {
        let clock = sim.environment_start + sim.elapsed * 1000.;
        let minute = (clock / 60000.).floor();
        let choice = prefs.light.filter(|_| prefs.time.is_empty());
        self.sun = if choice.is_some() { lighting::CHOSEN_SUN } else { sun_height(clock) };
        self.turn = turning(choice, clock);
        self.sky = sky_turn(choice, clock);
        if self.minute != Some(minute) {
            self.minute = Some(minute);
            self.ground.set_clock(state::clock(sim));
            self.day = lighting_mode(choice, clock);
            self.trade = trade(choice, clock);
        }
        self.lit = if choice.is_some() { Lit::chosen(self.day) } else { Lit::at(self.sun) };
        // A station ahead may add the daylit surface at any moment.
        airport_light(&self.kit, self.day, self.sky, daylight_left(self.sun), prefs.weather);
    }
    /// 조명을 받지 않아 제 밝기를 갖는 먼 건물과 길, 젖은 길에 비친 하늘. 넘어가는 동안과 낮이 `left`만큼
    /// 남은 저녁, 그 바로 뒤에만 쓴다.
    fn turn_far(&mut self, rain: f64, left: f64) {
        let before = std::mem::replace(&mut self.turned, self.sky.is_some() || left > 0.);
        if !before && !self.turned {
            return;
        }
        let level = |value: fn(LightMode) -> f64| by_sun(self.sky, self.day, left, value);
        distant_city::dim(&self.kit, level(distant_city::evening));
        if self.kit.has(CORRIDOR) {
            corridor_light(&self.kit, level(corridor_level));
        }
        // 먼 마을의 불빛은 창과 함께 켜진다.
        ground::town_light(&self.kit, by_sun(self.turn, self.day, left, ground::town_level) * self.lit.windows);
        if rain > 0. {
            wet_roads(&self.kit, rain, level(road_sky));
        }
    }
    fn drop_station(&mut self, i: usize, sink: &mut dyn SceneSink) {
        if self.work.cancel(Key::Station(i)) {
            return;
        }
        // The hall is painted with the signs of its station, which go now.
        while self.work.waits_for(Key::Hall(i)) {
            let Some((key, piece)) = self.work.wait() else { break };
            self.accept(key, piece, sink);
        }
        if let Some(stop) = self.stations.remove(&i) {
            self.air.2.drop_station(i);
            [stop.shaft, stop.hall].into_iter().flatten().chain([stop.body]).for_each(|shown| shown.remove(&self.kit, sink));
            stop.slides.into_iter().chain(stop.rows.into_iter().flatten()).for_each(|id| sink.remove(id));
            stop.station.labels.dispose();
        }
    }
    fn accept(&mut self, key: Key, piece: Piece, sink: &mut dyn SceneSink) {
        if self.seam.holds(&key) {
            return self.seam.keep(key, piece);
        }
        match (key, piece) {
            (Key::Section(i), Piece::Section(Section { mut model, shells, mut lamps, crossing, tongues })) => {
                self.air.2.section(i, Some(shells));
                if let Some(lamps) = &mut lamps {
                    lamps.add_far(&mut model);
                    if let Some(old) = self.track.get(&i).and_then(|t| t.lamps.as_ref()) {
                        lamps.replace(old);
                    }
                }
                if let Some(old) = self.track.insert(i, Track { shown: Shown::new(model, sink), lamps, crossing, tongues }) {
                    old.shown.remove(&self.kit, sink);
                }
            }
            (Key::Station(i), Piece::Station(built)) => {
                let (mut station, [body, shaft]) = *built;
                self.air.2.station(i, body, shaft, station.shaft.is_none());
                let rows = station.rows.iter().map(|r| r.leaves.each_ref().map(|l| sink.insert(l.model.clone().under_roof()))).collect();
                let shaft = station.shaft.take().map(|m| Shown::new(m.under_roof(), sink));
                let body = Shown::new(std::mem::take(&mut station.model).under_roof(), sink);
                let slides = [&station.slide_a, &station.slide_b, &station.steps].map(|s| sink.insert(s.model.clone().under_roof()));
                self.stations.insert(i, Stop { station: Box::new(station), rows, shaft, body, slides, hall: None, open: false });
            }
            (Key::Hall(i), Piece::Hall(hall)) => {
                let (mut model, shells) = *hall;
                let stop = self.stations.get_mut(&i).expect("a hall outlives its station");
                // `visit` shows it.
                model.nodes[0].visible = false;
                stop.hall = Some(Shown::new(model.under_roof(), sink));
                self.air.2.hall(i, shells);
            }
            (Key::Bridge(i), Piece::Bridge(model)) => {
                self.bridges.insert(i, Some(Shown::new(model, sink)));
            }
            (Key::Viaduct, Piece::Viaduct(built)) => {
                let (model, shells) = *built;
                self.air.2.viaduct(shells);
                self.viaduct = Some(Some(Shown::new(model, sink)));
            }
            (Key::Plot(plot), Piece::Plot(built)) => self.ground.accept(plot, built, sink),
            (Key::Town(job), Piece::Town(piece)) => self.skyline.accept(sink, job, piece),
            _ => unreachable!("a piece of another kind"),
        }
    }
    /// Somebody on foot near a station finds its ticket hall there. It is
    /// built when first needed.
    fn visit(&mut self, until: Option<Rank>, sink: &mut dyn SceneSink) {
        let at = self.on_foot().then_some(self.view.flight.distance);
        let (c, land) = (self.course.clone(), self.air.1.clone());
        let buried = |upstairs: &Upstairs| upstairs.hall.buried(&c, |x, z| land.ground(x, z));
        let near = |st: &Platform| at.is_some_and(|d| st.away(d) < 60.);
        let mut asked = false;
        for (&i, stop) in &self.stations {
            let Some(upstairs) = &stop.station.upstairs else { continue };
            if stop.hall.is_none() && near(&c.stations[i]) && buried(upstairs) {
                self.work.request(Key::Hall(i), Rank::Station as u8, Job::Hall(upstairs.clone()));
                asked = true;
            }
        }
        if asked {
            self.collect(until, sink);
        }
        for (&i, stop) in &mut self.stations {
            let Some(upstairs) = stop.station.upstairs.as_ref().filter(|_| at.is_some() || stop.open) else { continue };
            let deep = buried(upstairs);
            let open = near(&c.stations[i]) && deep && stop.hall.is_some();
            if open != stop.open {
                stop.open = open;
                stop.hall.iter().for_each(|hall| sink.set_node_visible(hall.id, 0, open));
                stop.shaft.iter().for_each(|shaft| sink.set_node_visible(shaft.id, 0, !open));
            }
            self.air.2.visit(i, open, open || !deep);
        }
    }
    /// Put what has been built on screen. `until` waits for all pieces up to
    /// that rank.
    fn collect(&mut self, until: Option<Rank>, sink: &mut dyn SceneSink) {
        loop {
            let wait = until.is_some_and(|rank| self.work.owes(rank as u8));
            let Some((key, piece)) = (if wait { self.work.wait() } else { self.work.poll() }) else { break };
            self.accept(key, piece, sink);
        }
        for piece in self.work.take_discarded() {
            piece.discard(&self.kit);
        }
    }

    /// Drop and ask for pieces of the track and stations.
    fn change(&mut self, change: &Change, sink: &mut dyn SceneSink) {
        for &i in &change.drop_sections {
            self.work.cancel(Key::Section(i));
            self.air.2.section(i, None);
            if let Some(track) = self.track.remove(&i) {
                track.shown.remove(&self.kit, sink);
            }
        }
        for &i in &change.drop_stations {
            self.drop_station(i, sink);
        }
        for key in seam::added(change) {
            let rank = if matches!(key, Key::Station(_)) { Rank::Station } else { Rank::Track };
            let there = match key {
                Key::Section(i) => self.track.contains_key(&i),
                Key::Station(i) => self.stations.contains_key(&i),
                _ => false,
            };
            if !there {
                self.work.request(key, rank as u8, Job::Beside(self.ground.streets_now()));
            }
        }
    }
    /// The same place under its other distances: what has been built for it
    /// comes on screen in this frame, before the rest goes.
    fn close_circle(&mut self, change: &Change, sink: &mut dyn SceneSink) {
        let (keys, pieces) = self.seam.take();
        let wanted: HashSet<Key> = seam::added(change).collect();
        for (key, piece) in pieces {
            if wanted.contains(&key) {
                self.accept(key, piece, sink);
            } else {
                piece.discard(&self.kit);
            }
        }
        for key in keys.difference(&wanted) {
            self.work.cancel(*key);
        }
        for &key in &wanted {
            if !keys.contains(&key) {
                let rank = if matches!(key, Key::Station(_)) { Rank::Station } else { Rank::Track };
                self.work.request(key, rank as u8, Job::Beside(self.ground.streets_now()));
            }
        }
        while wanted.iter().any(|key| self.work.waits_for(*key)) {
            let Some((key, piece)) = self.work.wait() else { break };
            self.accept(key, piece, sink);
        }
    }
    /// The viewer went elsewhere than round the circle.
    fn forget_seam(&mut self) {
        let (keys, pieces) = self.seam.take();
        keys.iter().for_each(|key| {
            self.work.cancel(*key);
        });
        pieces.iter().for_each(|(_, piece)| piece.discard(&self.kit));
    }

    /// `advance`: what stands around the viewer.
    fn advance(&mut self, sim: &Simulation, prefs: &Preferences, until: Option<Rank>, sink: &mut dyn SceneSink) {
        self.update_day(sim, prefs);
        let course = self.course.clone();
        let c = &*course;
        let flight = self.view.mode.flight();
        if let Some(mode) = flight {
            self.view.flight.update(c, &self.air, mode, sim.position);
        }
        let d = if flight.is_some() { self.view.flight.distance } else { sim.position };
        let viewer = match flight {
            Some(FlightMode::Glide) => Viewer::Air,
            Some(mode) if mode.person() => Viewer::Foot,
            _ => Viewer::Train { flying: flight.is_some() },
        };
        let passed = self.seam.passed(c, d);
        if let Some(change) = self.stream.update(c, d, flight.is_some()) {
            if passed {
                self.close_circle(&change, sink);
            }
            self.change(&change, sink);
        }
        let ahead = Seam::ahead(c, d, viewer).filter(|_| sim.goes_round() || !matches!(viewer, Viewer::Train { .. }));
        match ahead {
            Some(to) => {
                if self.seam.expects().is_some_and(|old| old != to) {
                    self.forget_seam();
                }
                for key in self.seam.expect(c, to, flight.is_some()) {
                    self.work.request(key, Rank::Town as u8, Job::Beside(self.ground.streets_now()));
                }
            }
            None => self.forget_seam(),
        }
        let high = self.disaster.as_ref().and_then(|w| w.surfaced()).map(|o| o.eye);
        let eye = high.unwrap_or(self.view.flight.position);
        let above = flight.is_some() && self.view.flight.sky || high.is_some();
        let (x, z) = if above { (eye.x, eye.z) } else { (c.frame(d).x, c.frame(d).z) };
        let active = above || near_daylight(c, d);
        // 운전실이나 맨 뒤 차가 어귀에서 50 m 안이면 바깥의 거리가 보이는 것으로 친다(어림). `d`는 열차의 가운데다.
        let end = c.half_train;
        let hidden = !above && [-end - 50., -end, 0., end, end + 50.].iter().all(|k| c.tunnel(c.shift(d, *k)));
        // The land is built on the course of `scenery`, so the track that exists is told in its distances.
        let scenery = crate::seoul::trunk::scenery(&course);
        let on_map = |d: f64| scenery.reference(d);
        let [p, q] = self.stream.extent().map(on_map);
        let extent = [p.min(q), p.max(q)];
        let ground = GroundView { x, z, active, hidden, time: sim.elapsed, mode: self.day, extent, distance: on_map(d) };
        self.ground.update(&ground, prefs, &mut self.work, sink);
        super::season::dress(&self.kit, self.ground.skins(), super::season::season(crate::seoul::environment::month_day(sim.environment_start + sim.elapsed * 1000.)));
        let rain = super::weather::rain(prefs);
        if self.street_light != Some((self.day, rain)) {
            self.street_light = Some((self.day, rain));
            street_lighting(&self.kit, self.day, rain);
        }
        let view = cityscape::View {
            x,
            z,
            active,
            mode: self.day,
            trade: self.trade,
            clear: prefs.weather == Weather::Clear,
            low: prefs.quality == Quality::Low,
            terrain: prefs.terrain,
            roads: prefs.roads,
            cars: prefs.cars,
        };
        for job in self.skyline.update(sink, view) {
            let rank = if matches!(job, cityscape::Job::Tile(..)) { Rank::Town } else { Rank::Distant };
            self.work.request(Key::Town(job), rank as u8, Job::Plain);
        }
        let light = BridgeLight::at(self.lit, self.turn, self.sky, self.day, daylight_left(self.sun));
        self.far_bridges.update(sink, x, z, light, active && prefs.roads, Some((c, d)));

        // `Rivers.update`, after the streets have moved on.
        for (i, q) in spans(c).iter().enumerate() {
            let shown = c.within([q.a, q.b], d, 2160.);
            if shown && !self.bridges.contains_key(&i) {
                self.bridges.insert(i, None);
                self.work.request(Key::Bridge(i), Rank::Terrain as u8, Job::Beside(self.ground.streets_now()));
            } else if !shown && let Some(old) = self.bridges.remove(&i) {
                self.work.cancel(Key::Bridge(i));
                if let Some(old) = old {
                    old.remove(&self.kit, sink);
                }
            }
        }
        // 엇갈려 지나는 고가는 선로의 토막에 매지 않는다. 건너는 토막은 열차가 지난 지 얼마 안 되어 사라지고, 노선이 굽어 돌아오는 데서는
        // 고가가 눈앞에 있어도 아직 지어지지 않는다.
        let hall = |code: &str| self.stream.stations().iter().any(|&i| c.stations[i].stop.code == code);
        let shown = active && crossing_line::in_sight(&scenery.course, x, z) && crossing_line::hall(c).is_none_or(hall);
        if shown && self.viaduct.is_none() {
            self.viaduct = Some(None);
            self.work.request(Key::Viaduct, Rank::Terrain as u8, Job::Beside(self.ground.streets_now()));
        } else if !shown && let Some(old) = self.viaduct.take() {
            self.work.cancel(Key::Viaduct);
            self.air.2.viaduct(vec![]);
            if let Some(old) = old {
                old.remove(&self.kit, sink);
            }
        }
        for (i, (old, now)) in self.planes.iter_mut().zip(self.rivers.visible(c, d)).enumerate() {
            if *old != now {
                *old = now;
                sink.set_draw_visible(self.water, i, now);
            }
        }

        // The first station with trains of another line takes seconds to work out.
        if self.loaded && d + PREPARED / 2. > self.prepared.0 && self.prepared.1.as_ref().is_none_or(|t| t.is_finished()) {
            let from = js::max(self.prepared.0, d);
            let near = move |st: &&Platform| st.d > from && st.d <= d + PREPARED;
            let list: Vec<Platform> = c.stations.iter().filter(near).cloned().collect();
            let course = course.clone();
            self.prepared = (d + PREPARED, Some(std::thread::spawn(move || list.iter().for_each(|st| prepare(&course, st)))));
        }
        // A station must be there when the train is about to enter it.
        let late = self.stream.stations().iter().any(|&i| self.work.waits_for(Key::Station(i)) && urgent(&c.stations[i], d, true));
        self.collect(until.or(late.then_some(Rank::Station)), sink);
        self.visit(until, sink);
        if self.on_foot() {
            let at = self.view.flight.position;
            self.air.2.follow(d, at.x, at.z, active, until.is_some(), &self.ground);
        } else {
            self.air.2.leave();
        }
        let crossings = crossing_poses(c, sim.position, sim.elapsed, || self.others.cars());
        self.ground.shut(crossings.iter().map(|p| p.blink >= 0.));
        self.ground.raise(&crossings, sink);
        self.ground.drive(&ground, prefs, sink);
        self.signs.upload(sink);

        let active = if sim.stopped() { sim.current } else { sim.target };
        let board = state::board(sim);
        for (&i, stop) in &mut self.stations {
            let s = &mut stop.station;
            let open = if c.same_station(i, sim.current) { sim.doors } else { 0. };
            s.labels.update_guide(if i == active { sim.position } else { f64::INFINITY }, open, sim.elapsed);
            for (led, draw) in s.board_pictures(&board) {
                // Only the latest picture matters.
                self.boards.cancel(led);
                self.boards.request(led, 0, Box::new(draw));
            }
        }
        while let Some((led, map)) = if until.is_some() { self.boards.wait() } else { self.boards.poll() } {
            if self.kit.has(led) {
                self.kit.edit(led, false, |m| m.map = Some(Arc::new(map)));
            }
        }
        self.boards.take_discarded();
        let signals = state::signals(sim, &self.estimates);
        let cars = if self.track.values().any(|t| t.tongues.is_some()) { self.others.cars() } else { vec![] };
        let trains = points::Trains { course: c, position: sim.position, half: c.half_train, signals: sim.signals.as_ref(), time: signals.service_time, cars: &cars };
        for track in self.track.values_mut() {
            if let Some(lamps) = &mut track.lamps
                && let Some(range) = lamps.update(&signals)
            {
                sink.write_instances(track.shown.id, lamps.draw, range.start, &lamps.instances[range.clone()]);
            }
            if let Some(crossing) = &mut track.crossing {
                crossing.update(crossings[crossing.site], track.shown.id, sink);
            }
            if let Some(tongues) = &mut track.tongues {
                tongues.update(&trains, track.shown.id, sink);
            }
        }
    }

    /// The middle of each platform edge where another train than the player's
    /// has its doors and the screen doors open, and how far, for the sound.
    pub fn open_edges(&self) -> Vec<([f64; 3], f64)> {
        let rows = self.stations.values().flat_map(|stop| &stop.station.rows);
        rows.filter(|r| r.open > 0.).filter_map(|r| Some((r.edge.middle()?, r.open))).collect()
    }
    /// The screen doors move with the doors of the trains that stand at them.
    fn open_screens(&mut self, sim: &Simulation, sink: &mut dyn SceneSink) {
        let mut trains = self.others.traffic.doors();
        trains.extend(self.others.guests().iter().filter_map(|t| t.opened()));
        trains.extend(self.others.across_doors(&self.course));
        let course = self.course.clone();
        for (&i, stop) in &mut self.stations {
            let s = &mut stop.station;
            let moved = s.update(if course.same_station(i, sim.current) { sim.screen_doors() } else { 0. }, &trains);
            if moved.rows {
                for (row, ids) in s.rows.iter().zip(&stop.rows) {
                    for (leaf, id) in row.leaves.iter().zip(ids) {
                        leaf.instances().for_each(|(n, list)| sink.write_instances(*id, n, 0, list));
                    }
                }
            }
            if moved.doors {
                for (slide, id) in [&s.slide_a, &s.slide_b, &s.steps].into_iter().zip(stop.slides) {
                    slide.instances().for_each(|(n, list)| sink.write_instances(id, n, 0, list));
                }
            }
        }
    }

    /// One frame. `now` is in milliseconds, `unloading` the seconds since
    /// the trip has ended. The first one waits for the surroundings, and
    /// with `whole` every one leaves nothing for later, as for a capture.
    /// The light in the cab follows its lamp and the places it runs through without a
    /// jump. The lamp shows in the windscreen where it is dark outside, and little at a lit platform.
    fn light_cab(&mut self, lamp: bool, now: f64, settle: bool) {
        let [daylight, bulb, then] = self.cab_light;
        let sky = by_sun(self.sky, self.day, self.lighting.left, |day| self.lighting.cab(day, self.view.eye.position));
        let to = [sky, f64::from(lamp)];
        let step = |tau: f64| if settle { 1. } else { 1. - (-(now - then).clamp(0., 250.) / tau).exp() };
        let daylight = daylight + (to[0] - daylight) * step(350.);
        let bulb = bulb + (to[1] - bulb) * step(90.);
        self.cab_light = [daylight, bulb, now];
        // Rounded, so that a settled cab leaves its materials alone.
        let fine = |v: f64| (v * 500.).round() / 500.;
        self.player.light_cab(&self.kit, [fine(daylight.max(bulb)), fine(bulb * (1. - daylight) * (1. - 0.8 * self.lighting.station))]);
    }
    pub fn render(&mut self, sim: &Simulation, prefs: &Preferences, now: f64, unloading: f64, whole: bool, sink: &mut dyn SceneSink) {
        let course = self.course.clone();
        let (c, low) = (&*course, prefs.quality == Quality::Low);
        let until = if whole { Some(Rank::Distant) } else { (!self.loaded).then_some(Rank::Street) };
        let motion = state::motion(sim);
        if let (Some(disaster), Some(elapsed)) = (&mut self.disaster, motion.incident) {
            if disaster.needs_help(sim.phase == Phase::End) {
                let places = disaster.call_help(c, &self.kit, sink, &self.air);
                self.ground.close(&places, true);
            } else if !whole
                && let Some(places) = disaster.expect_help(c, &self.kit, elapsed, &self.air)
            {
                self.ground.close(&places, false);
            }
            let aspect = self.view.eye.aspect;
            disaster.look_out(c, self.view.mode, self.view.turned(), aspect, elapsed, unloading, &self.air);
            self.view.outlook = disaster.outlook;
        }
        // Already resident stones and newly streamed track share this material.
        super::ballast::show_grains(&self.kit, prefs.ballast_3d);
        self.advance(sim, prefs, until, sink);
        evening_lights::light(&self.kit, self.lit, self.turn, self.sky, self.day, daylight_left(self.sun), super::weather::rain(prefs));
        if !std::mem::take(&mut self.strolled) {
            self.pace = 0.;
        }
        let settle = whole || !self.loaded;
        self.loaded = true;

        let seat = |car: usize, side: f64| {
            let seat = passenger_seat(&c.line.train, car as f64, side);
            (seat.side, seat.z)
        };
        self.view.locate(c, &self.air, &self.player.body, &motion, prefs.shake, seat);
        self.cross(now);
        let open = sim.doors > 0.95 && sim.stopped() && sim.derailment.is_none();
        self.door = open.then(|| c.door_side(sim.current_platform()));
        let mut power = [1., 0.];
        let mut aboard = prefs.passengers;
        if let Some(disaster) = &mut self.disaster {
            power = disaster.power();
            aboard &= disaster.elapsed() <= 0.8;
            let mode = self.view.mode;
            let inside = (!mode.outside() && mode.flight().is_none()).then(|| self.view.listener_car());
            let player = &self.player;
            disaster.show(sink, inside, whole, |sink, car, hidden| player.show_car(sink, car, !hidden));
        }
        self.beside = self.next_car();
        self.player.set_beside(&self.kit, sink, self.beside, settle);
        self.player.place(&self.kit, sink, sim, &self.view, power);
        // 승강장의 등이 사람을 비추는 몫. 지붕의 등(`CANOPY_LAMP`)과 같은 때에 바뀐다.
        let lit = by_sun(steps(self.turn), self.day, daylight_left(self.sun), darkness);
        let d = if self.view.flying() { self.view.flight.distance } else { self.view.eye_distance };
        let fittings = self.stations.get(&c.nearest(d).index).map(|s| &s.station.fittings).filter(|f| !f.is_empty()).map(|f| (f, lit));
        self.player.board(sink, sim, &self.view, aboard, if self.disaster.is_some() { 0. } else { unloading }, fittings);

        let lit = power[0] > 0.5;
        let lamps = Switches { headlight: sim.headlight && lit, foglight: sim.foglight && lit };
        // 여기서부터는 하늘을 따르는 것이다. 등의 밝기만 `self.turn`을 쓴다.
        let turn = self.sky;
        let day = turn.map_or(self.day, |t| t.from);
        let left = daylight_left(self.sun);
        let hour = |day| lights(c, &self.portals, &self.view, &motion, lamps, self.player.body.floor, day, left);
        // 넘어가는 동안은 두 때의 빛을 따로 정해 마지막에 섞는다.
        let mut later = turn.map(|t| (t, hour(t.to)));
        self.lighting = hour(day);
        // 굴속에서는 0이다. 밝은 굴 밖의 재질도 빛과 같은 몫을 쓴다.
        let left = later.as_ref().map_or(self.lighting.left, |(_, to)| js::max(self.lighting.left, to.left));
        self.rivers.light(&self.kit, sim.elapsed, self.day, turn, left, prefs.weather);
        self.turn_far(super::weather::rain(prefs), left);
        if let (Some(color), Some((t, to))) = (&mut self.lighting.glazing, &later)
            && let Some(last) = to.glazing
        {
            color.lerp(last, t.share);
        }
        if let Some(color) = self.lighting.glazing
            && self.kit.has(GLAZING)
        {
            for copy in [false, true] {
                self.kit.edit(GLAZING, copy, |m| m.color = color);
            }
        }
        if self.kit.has(CANOPY_LAMP) {
            let tube = by_sun(self.turn, self.day, left, |day| match day {
                LightMode::Night => 3.6,
                LightMode::Dusk => 2.4,
                LightMode::Day => 0.62,
            });
            let color = *Color::default().set_rgb(tube, tube * 0.99, tube * 0.94);
            if self.kit.vertex_material(CANOPY_LAMP).color != color {
                for copy in [false, true] {
                    self.kit.edit(CANOPY_LAMP, copy, |m| m.color = color);
                }
            }
        }
        if self.kit.has(WINDOW_GLARE) {
            let glare = by_sun(turn, self.day, left, |day| match day {
                LightMode::Night => 0.012,
                LightMode::Dusk => 0.34,
                LightMode::Day => 1.5,
            });
            let color = *Color::default().set_rgb(glare * 0.93, glare * 0.98, glare * 1.04);
            if self.kit.vertex_material(WINDOW_GLARE).color != color {
                for copy in [false, true] {
                    self.kit.edit(WINDOW_GLARE, copy, |m| m.color = color);
                }
            }
        }
        if let Some(disaster) = &mut self.disaster {
            disaster.light(&mut self.lighting);
            if let Some((_, to)) = &mut later {
                disaster.light(to);
            }
            let day = by_sun(turn, self.day, left, |day| match day {
                LightMode::Night => 0.12,
                LightMode::Dusk => 0.42,
                LightMode::Day => 1.,
            });
            disaster.animate(sink, self.view.eye.position, self.lighting.outside, day);
        }
        let frame = WeatherFrame {
            course: c,
            view: &self.view,
            body: &self.player.body,
            speed: sim.speed,
            doors: sim.doors,
            weather: prefs.weather,
            fall: prefs.fall,
            day,
        };
        let sun = self.sun;
        let finish = |weather: &mut WeatherEffects, light: &mut Lighting, day: LightMode| {
            weather.update(&WeatherFrame { day, ..frame }, light);
            if day == LightMode::Dusk && !WEB_LOOK {
                light.keep_day();
                if !low {
                    light.lower_sun(sun);
                }
            }
        };
        finish(&mut self.weather, &mut self.lighting, day);
        if let Some((t, to)) = &mut later {
            let mut weather = self.weather;
            finish(&mut weather, to, t.to);
            let swap = (t.to == LightMode::Night).then(|| SkySwap::at(sun));
            let part = swap.map_or(0., |_| self.lighting.outside);
            self.weather.turn_to(&weather, t.share, part);
            self.lighting.turn_to(to, t.share, swap, low);
        }
        let night = by_sun(turn, self.day, left, darkness);
        let sight = Sight::new(self.view.eye.position, self.view.eye.fov, night, self.lighting.outside);
        for track in self.track.values_mut() {
            if let Some(lamps) = &mut track.lamps {
                lamps.look(&sight, now, settle, track.shown.id, sink);
            }
        }
        self.wet(sim, prefs, sink);
        self.slide_ends(now, sink);
        self.cover = self.weather.cover_ground(&self.kit, self.ground.skins(), self.cover);
        if !low {
            self.lighting.reflect_station(c, &self.view);
        }

        // After a derailment the other trains stand still.
        if sim.derailment.is_none() {
            self.others.update(&self.kit, sink, &sim.state(), sim.signals.as_ref(), self.view.eye.position, prefs.detailed_trains);
        }
        let eye = &self.view.eye;
        let sight = super::passengers::others::Sight { eye: eye.position, fov: eye.fov, now: sim.elapsed, enabled: prefs.passengers && sim.derailment.is_none() };
        self.others.board(sink, c, state::clock(sim), &sight);
        self.open_screens(sim, sink);
        self.lighting.oncoming(self.others.traffic.light);
        if self.lighting.open.is_some() {
            self.shade_trains(c, sink);
        }
        self.light_cab(sim.cab_lamp(), now, settle);
        let (eye, clock) = (self.view.eye.position, state::clock(sim));
        // The people of a street are hidden with it.
        let people = prefs.passengers && prefs.roads;
        self.parade.look_through(self.view.eye.fov);
        self.parade.update(self.ground.walkers(), eye, sim.elapsed, clock, people, low, sink);
        self.river_bus.update(sink, &self.kit, [eye.x, eye.y, eye.z], clock, self.day, low);
        riverbus::evening(&self.kit, std::array::from_fn(|i| {
            // 물거품만 하늘을 따른다.
            by_sun(if i == 2 { turn } else { self.turn }, self.day, left, |day| riverbus::brightness(day)[i])
        }), self.lit.lamps);

        self.reflection = Reflection::default();
        if !low {
            let e = &self.view.eye;
            let camera = rivers::Eye { position: e.position, quaternion: e.rotation, fov: e.fov, aspect: e.aspect, far: e.far };
            let d = if self.view.flying() { self.view.eye_distance } else { sim.position };
            // 안개가 달라지면 거울을 다시 찍는다. 넘어가는 동안 프레임마다 찍지 않게 계단으로 준다.
            let haze = self.lighting.fog.density;
            let haze = if turn.is_some() { (haze * 2e4).round() / 2e4 } else { haze };
            self.reflection = self.rivers.reflect(&camera, d, self.day, haze, now, self.sparing);
        }
        let Reflection { strength, level, mirror } = self.reflection;
        self.kit.edit(WATER, false, |m| {
            m.set_param("reflection", strength);
            m.set_param("mirrorLevel", level);
            if let Some(mirror) = mirror {
                m.set_param("mirrorVP", mirror.combined.elements.to_vec());
            }
        });
        // Each of these draws the scene once more, so not both in one frame.
        let busy = mirror.is_some() && !settle;
        let watched = self.view.mode == Mode::Cab && self.disaster.is_none() && !busy;
        self.feed = if watched { self.player.feed(now, low || self.sparing) } else { None };
        self.player.finish(sink, settle);
    }
    /// 밤에 불 켜진 역과 굴에 든 차의 겉은 등의 빛에, 트인 선로의 차는 밤하늘에 둔다.
    fn shade_trains(&self, c: &Course, sink: &mut dyn SceneSink) {
        let view = &self.view;
        let shelter = Shelter::new(c, &self.portals, if view.flying() { view.flight.distance } else { view.eye_distance });
        // 타고 있는 차는 안에서만 보이므로 앞머리와 창틀까지 등의 빛 그대로 한 번에 그린다.
        let aboard = ((view.mode.riding() || view.mode == Mode::Cab) && view.outlook.is_none()).then(|| view.listener_car());
        for (i, car) in view.coaches.iter().enumerate() {
            let share = if aboard == Some(i) { 1. } else { shelter.share(&car.matrix(), self.player.body.length) };
            self.player.shade(sink, i, share);
        }
        self.others.shade(sink, &shelter);
    }
    /// The car a passenger sees through the end of their own: always where the
    /// way is open, and near the door or its window where there is one.
    fn next_car(&self) -> Option<usize> {
        const NEAR: f64 = 6.;
        /// To the side one sees neither end. Whatever was furnished stays.
        const ASIDE: f64 = 0.2;
        if !self.view.mode.riding() || self.disaster.is_some() {
            return None;
        }
        let car = self.view.car;
        let coach = self.view.coaches.get(car)?;
        let back = *coach.rotation.clone().invert();
        let ahead = self.view.eye.direction().apply_quaternion(back).z;
        if ahead.abs() < ASIDE {
            return self.beside.filter(|old| old.abs_diff(car) == 1);
        }
        let behind = ahead > 0.;
        let (way, door) = self.player.ends(car)[usize::from(behind)];
        let z = self.view.eye.position.clone().sub(coach.position).apply_quaternion(back).z;
        let near = self.player.body.length / 2. - z * ahead.signum() < NEAR;
        let next = if behind { Some(car + 1) } else { car.checked_sub(1) };
        next.filter(|next| *next < self.player.body.cars && way && (near || !door))
    }
    /// The doors between the cars open for a passenger who comes near.
    fn slide_ends(&mut self, now: f64, sink: &mut dyn SceneSink) {
        const NEAR: f64 = 1.5;
        const SECONDS: f64 = 0.7;
        let at = self.view.whereabouts().filter(|_| self.view.mode.riding() && !self.view.sitting);
        let near = [-1., 1.].map(|way| at.is_some_and(|p| p[1] * way > self.player.body.length / 2. - NEAR));
        let car = self.view.car;
        let step = match self.slid.replace((now, car)) {
            Some((then, old)) if old == car => ((now - then) / 1000. / SECONDS).clamp(0., 1.),
            // Whoever comes through finds the door open.
            _ => 1.,
        };
        for (open, near) in self.ends.iter_mut().zip(near) {
            *open = if near { (*open + step).min(1.) } else { (*open - step).max(0.) };
        }
        self.player.slide_ends(sink, self.ends);
    }
    /// The rain and snow on the front window, and the wipers of the trains.
    fn wet(&mut self, sim: &Simulation, prefs: &Preferences, sink: &mut dyn SceneSink) {
        let Some(screen) = &mut self.windscreen else { return };
        let c = &*self.course;
        let strength = if sim.derailment.is_none() { prefs.falling().strength() } else { 0. };
        let falls = strength > 0.;
        let shower = Shower {
            strength: if falls && glass_in_the_open(c, sim.position) { strength } else { 0. },
            snow: prefs.weather == Weather::Snow,
            speed: sim.speed,
            auto: prefs.wipers,
        };
        // At the start of a trip, or somewhere else at once, it has rained
        // for a while.
        match self.wiped.replace([sim.elapsed, sim.position]) {
            Some([then, there]) if (0. ..10.).contains(&(sim.elapsed - then)) && (sim.position - there).abs() < 400. => {
                screen.step((sim.elapsed - then).min(0.25), shower)
            }
            _ => screen.settle(shower),
        }
        let at = screen.wiping()[0];
        self.player.wipe(sink, at);
        // Whoever drives the other trains sees the same rain, a little out of
        // step with this one.
        let stroke = if falls { (sim.elapsed + 0.4) * 1.4 } else { 0. };
        self.others.wipe(sink, 0.5 - 0.5 * (stroke * std::f64::consts::PI).cos());
        let glass = self.player.lead().filter(|_| sim.derailment.is_none());
        self.drops = glass.and_then(|car| screen.drops(*car)).map(Arc::new);
        if self.view.mode == Mode::Cab {
            // The drops are on the glass itself now.
            self.weather.beads = None;
        }
    }
    /// The water on the front window of this frame.
    pub fn drops(&self) -> Option<Arc<Drops>> {
        self.drops.clone()
    }
    /// Where the wipers are, from 0 (parked) to 1, and how dry the glass is.
    pub fn wiping(&self) -> [f64; 2] {
        self.windscreen.as_ref().map_or([0., 1.], Windscreen::wiping)
    }
    /// The position of the wiper switch, after turning it on by one if `turn`.
    pub fn wiper(&mut self, turn: bool) -> Speed {
        let Some(screen) = &mut self.windscreen else { return Speed::Off };
        if turn { screen.wiper.turn() } else { screen.wiper.speed }
    }
    /// `checkContact`: what the player's train has run into. The caller
    /// passes it on to `Simulation::derail`.
    pub fn contact(&self, sim: &Simulation) -> Option<Contact> {
        let driven = sim.brakes.is_some() && sim.mode == simulation::Mode::Drive && sim.phase == Phase::Driving && !sim.ato;
        driven.then(|| self.others.contact(&self.player.moving())).flatten()
    }
    /// Left out while the reflections of a station are taken: the trains,
    /// the shadows beneath the player's, and those aboard. `bounce`, `fill`
    /// and `lamp` of the lighting and the beam of the other train are then
    /// at zero power.
    pub fn hidden_from_probe(&self) -> Vec<ModelId> {
        let mut out = self.player.models();
        out.extend(self.others.opposing());
        out
    }
    /// How much there is still to build.
    pub fn pending(&self) -> usize {
        self.work.pending()
    }
    /// The people on the sidewalks, tile by tile.
    #[cfg(any(test, feature = "oracle", feature = "captures"))]
    pub fn walkers(&self) -> impl Iterator<Item = &[super::street_walkers::Walker]> {
        self.ground.walkers()
    }
    pub fn network(&self) -> &Arc<Network> {
        &self.net
    }
    /// Take the whole scene out of the renderer.
    pub fn dispose(mut self, sink: &mut dyn SceneSink) {
        // 땅을 붙잡고 있으므로, 다음 장면의 땅과 겹치지 않게 끝나기를 기다린다.
        if let Some(thread) = self.heads.take() {
            let _ = thread.join();
        }
        self.restore(sink);
        self.forget_seam();
        // While one goes, another may still arrive.
        while let Some(&i) = self.stations.keys().next() {
            self.drop_station(i, sink);
        }
        let kit = &self.kit;
        self.track.drain().for_each(|(_, t)| t.shown.remove(kit, sink));
        self.bridges.drain().filter_map(|b| b.1).chain(self.viaduct.take().flatten()).for_each(|b| b.remove(kit, sink));
        self.player.dispose(kit, sink);
        self.others.dispose(kit, sink);
        self.parade.dispose(sink);
        self.river_bus.dispose(sink, kit);
        self.ground.dispose(sink);
        self.skyline.dispose(sink);
        self.far_bridges.dispose(sink);
        sink.remove(self.water);
    }
}
/// 앞유리에 비나 눈이 닿는가. 유리의 자리는 차와 같이 레일의 길이로 잰다.
fn glass_in_the_open(c: &Course, position: f64) -> bool {
    let front = c.shift(position, c.half_train);
    let st = c.nearest(front);
    if c.tunnel(front) || st.away(front) < 0. {
        return false;
    }
    let (p, mut cover) = (c.frame(front), Cover::default());
    bridge_cover(c, front, p.y, p.pitch, &mut cover);
    let under = |v: crate::geom::Vector4| v.x <= 0. && v.y >= 0. && v.z.abs() < v.w;
    !under(cover.deck) && !under(cover.road)
}
fn dispatch(sim: &Simulation, net: &Network) -> Dispatch {
    let state = sim.state();
    let line = &sim.course.line;
    let own = net.iter().find(|l| l.code == line.code).unwrap_or(line);
    let mut out = Dispatch::new(&state, own);
    let booked = sim.plan.service.as_ref().and_then(|s| s.runs.clone());
    out.load(match booked {
        Some(runs) => [Some(runs), None],
        // A missing timetable leaves the display without other trains.
        None => [0., 1.].map(|day| read_runs(&read(&format!("data/{}", runs_file(&line.code, day))).ok()?, &line.code).ok()),
    });
    out
}
