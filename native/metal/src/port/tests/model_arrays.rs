//! CPU-side array census, one direction and one RailWorld at a time. Use
//! port-test --exact --single, model_arrays@all_stations and optionally route
//! codes (PLACES). Do not set LANES: that changes the tracks. Each revision
//! takes the same test file. No app, capture, GPU, save or test-owned files.
//!
//! One row per station occurrence, in travel order, including pass-throughs.
//! This is a streamed visit at the stop marker, not a cold start per station.
//! An ARR STOP row is a completed checkpoint. After interruption select ONE
//! route and e.g. model_arrays@forward::from_17 for zero-based visits 17..end
//! of that direction only. A resumed suffix starts with a fresh world. Include
//! reverse::from_00 separately if it has not yet run. Never append a repeated
//! (route, direction, visit) row when combining reports.
//!
//! ARR MODEL/LIVE use only the strict vertex + index + instance lengths.
//! ARR STORAGE is supplemental: full Vec capacities and tunnelFrame, per
//! model at insertion. Neither renderer residency nor process RSS is inferred.
#![cfg(feature = "oracle")]

use seoul_port::game::Game;
use seoul_port::geom::{ExtraData, Geometry, Matrix4};
use seoul_port::material::{WEB_LOOK, mat};
use seoul_port::model::{Instance, Model, ModelId, SceneSink, Shape};
use seoul_port::scene::world::{RailWorld, view::Mode as View};
use seoul_port::seoul::{city, environment::Preferences, network::boardable};
use seoul_port::session::{Pick, Railway};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Instant;

const MB100: usize = 100_000_000;
const MIB100: usize = 100 * 1024 * 1024;
const WALL: f64 = 1_798_484_672_000.;
const ROUTES: usize = 38;
const VISITS: usize = 2086;
const LONGEST: usize = 80;
static ONE: Mutex<()> = Mutex::new(());

// The public runner buffers libtest's captured output until the test ends.
// Keep complete rows in its existing stderr stream, even if it times out.
macro_rules! row {
    ($($arg:tt)*) => {{
        let mut out = std::io::stderr().lock();
        writeln!(out, $($arg)*).expect("write array census");
        out.flush().expect("flush array census");
    }};
}

#[derive(Clone, Copy, Default, Debug)]
struct Size {
    vertex: usize,
    index: usize,
    instance: usize,
    deferred: usize, // included in vertex + index
}
impl Size {
    fn bytes(self) -> usize {
        self.vertex + self.index + self.instance
    }
}

// Capacities are Vec element slots in bytes, excluding allocator overhead.
// The instance vector belongs to its draw, all other buffers to the Arc.
#[derive(Clone, Copy, Default, Debug)]
struct Storage {
    vertex: usize,
    index: usize,
    instance: usize,
    frame: usize,
    frame_cap: usize,
}
fn capacity<T>(v: &Vec<T>) -> usize {
    v.capacity() * std::mem::size_of::<T>()
}
impl Storage {
    fn allocated(self) -> usize {
        self.vertex + self.index + self.instance + self.frame_cap
    }
    fn add(&mut self, g: &Geometry) {
        self.vertex += capacity(&g.vertices);
        self.index += capacity(&g.indices);
        for a in g.extra.iter().filter(|a| a.name == "tunnelFrame") {
            self.frame += a.bytes().len();
            self.frame_cap += match &a.data {
                ExtraData::F32(v) => capacity(v),
                ExtraData::I16(v) => capacity(v),
                ExtraData::U8(v) => capacity(v),
            };
        }
    }
    fn accumulate(&mut self, other: Self) {
        self.vertex += other.vertex;
        self.index += other.index;
        self.instance += other.instance;
        self.frame += other.frame;
        self.frame_cap += other.frame_cap;
    }
}

// Count actual slice lengths as in tests/gyeyang.rs, before GPU packing.
// Never clone a Model or call Stage::whole. The digest distinguishes repeated
// data at the same placement. It is only a grouping aid: count every ID too.
#[derive(Clone, Copy, Debug)]
struct Measured {
    size: Size,
    resident: Storage,
    resident_len: usize,
    temporary: Storage,
    largest_temp_cap: usize,
    digest: u64,
    largest: usize,
    draw: usize,
    shapes: usize,
}
fn measure(model: &Model) -> Measured {
    let mut seen = HashSet::new();
    let mut h = DefaultHasher::new();
    let mut size = Size::default();
    let mut resident = Storage::default();
    let mut resident_len = 0;
    let mut temporary = Storage::default();
    let mut largest_temp_cap = 0;
    let (mut largest, mut draw) = (0, 0);
    for n in &model.nodes {
        n.parent.hash(&mut h);
        h.write(bytemuck::cast_slice(&n.local.elements));
    }
    for (i, d) in model.draws.iter().enumerate() {
        let before = size.bytes();
        (d.node, d.material.0, d.group).hash(&mut h);
        let instances = bytemuck::cast_slice(&d.instances);
        size.instance += instances.len();
        resident.instance += capacity(&d.instances);
        resident_len += instances.len();
        h.write_usize(instances.len());
        h.write(instances);
        let mut add = |vertices: &[u8], indices: &[u32], later: bool| {
            let indices = bytemuck::cast_slice(indices);
            size.vertex += vertices.len();
            size.index += indices.len();
            if later {
                size.deferred += vertices.len() + indices.len();
            }
            h.write_usize(vertices.len());
            h.write(vertices);
            h.write_usize(indices.len());
            h.write(indices);
        };
        match &d.shape {
            Shape::Standard(g) if seen.insert(Arc::as_ptr(g).cast::<()>()) => {
                resident.add(g);
                resident_len += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                // Only this one shape is unfolded. Drop the Cow before advancing.
                let data = g.whole();
                if g.later.is_some() {
                    let mut single = Storage::default();
                    single.add(&data);
                    temporary.accumulate(single);
                    largest_temp_cap = largest_temp_cap.max(single.allocated());
                }
                add(bytemuck::cast_slice(&data.vertices), &data.indices, g.later.is_some());
            }
            Shape::Coach(g) if seen.insert(Arc::as_ptr(g).cast::<()>()) => {
                resident.vertex += capacity(&g.vertices);
                resident.index += capacity(&g.indices);
                resident_len += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                add(bytemuck::cast_slice(&g.vertices), &g.indices, false);
            }
            _ => {}
        }
        let added = size.bytes() - before;
        if added > largest {
            (largest, draw) = (added, i);
        }
    }
    Measured {
        size, resident, resident_len: resident_len + resident.frame, temporary,
        largest_temp_cap, digest: h.finish(), largest, draw, shapes: seen.len(),
    }
}

fn cell(x: f64, z: f64, side: f64) -> String {
    format!("{},{}", (x / side).floor() as i32, (z / side).floor() as i32)
}
fn detail(at: &str, id: u64, model: &Model, m: Measured) {
    let s = m.size;
    let d = &model.draws[m.draw];
    let shape = match &d.shape {
        Shape::Standard(g) => g.sphere,
        Shape::Coach(g) => Some(g.sphere),
    };
    // Representative centre of the biggest contribution, in model placement
    // coordinates. This grid is a location hint, not a guessed job/tile ID.
    let sphere = d.sphere.or_else(|| d.instances.is_empty().then_some(shape).flatten());
    let centre = sphere.map(|s| {
        let mut p = s.center;
        p.apply_matrix4(model.world(d.node));
        format!("x={:.2} z={:.2} grid250={} grid4096={}", p.x, p.z, cell(p.x, p.z, 250.), cell(p.x, p.z, 4096.))
    }).unwrap_or_else(|| "grid250=? grid4096=?".to_string());
    let terrain = model.draws.iter().find(|d| d.material == mat("Seoul ground support")).map(|support| {
        let e = model.world(support.node).elements;
        cell(e[12], e[14], 4096.)
    }).unwrap_or_else(|| "-".to_owned());
    let strict = s.bytes() > MB100;
    if strict {
        row!("ARR MODEL {at} id={id} sig={:016x} bytes={} MB={:.6} MiB={:.6} over100MiB={} vertex={} index={} instance={} deferred={} shapes={} draws={} largest_draw={} draw_bytes={} mat={:016x} terrain_cell={terrain} {centre}",
            m.digest, s.bytes(), s.bytes() as f64 / 1e6, s.bytes() as f64 / 1048576., s.bytes() > MIB100,
            s.vertex, s.index, s.instance, s.deferred, m.shapes, model.draws.len(), m.draw, m.largest, d.material.0);
    }
    let (r, t) = (m.resident, m.temporary);
    let temp_len = s.deferred + t.frame;
    // Cumulative temp_*_sum_B across calls to whole() is NOT a peak.
    row!("ARR STORAGE {at} id={id} sig={:016x} strict={strict} strict_B={} terrain_cell={terrain} {centre} resident_B={} resident_cap_B={} resident_spare_B={} resident_over={} vertex_cap_B={} index_cap_B={} instance_cap_B={} tunnelFrame_B={} tunnelFrame_cap_B={} tunnelFrame_spare_B={} temp_sum_B={temp_len} temp_cap_sum_B={} temp_spare_sum_B={} temp_vertex_cap_sum_B={} temp_index_cap_sum_B={} temp_tunnelFrame_sum_B={} temp_tunnelFrame_cap_sum_B={} temp_largest_cap_B={}",
        m.digest, s.bytes(), m.resident_len, r.allocated(), r.allocated() - m.resident_len, m.resident_len > MB100,
        r.vertex, r.index, r.instance, r.frame, r.frame_cap, r.frame_cap - r.frame,
        t.allocated(), t.allocated() - temp_len, t.vertex, t.index, t.frame, t.frame_cap, m.largest_temp_cap);
}

// Array lengths are fixed at insertion. Later instance writes, visibility and
// draw-count limits do not resize these slices. Removal ends membership.
#[derive(Default)]
struct Probe {
    at: String,
    live: BTreeMap<u64, (usize, u64)>,
    // Only large resident capacities. Do not carry transient bytes to the next stop.
    storage: BTreeMap<u64, (usize, usize)>,
    next: u64,
    watermark: u64,
    inserted_max: usize,
    inserted_over: usize,
    inserted_keys: BTreeSet<(usize, u64)>,
    removed: usize,
}
impl Probe {
    fn begin_stop(&mut self, at: String) {
        self.at = at;
        self.watermark = self.next;
        self.inserted_max = 0;
        self.inserted_over = 0;
        self.inserted_keys.clear();
        self.removed = 0;
    }
    // Membership in the scene, including hidden draws, not screen visibility.
    fn active(&self) -> impl Iterator<Item = (u64, usize, u64)> + '_ {
        self.live.iter().filter_map(|(&id, &(n, sig))| (n > MB100).then_some((id, n, sig)))
    }
}
impl SceneSink for Probe {
    fn insert(&mut self, model: Model) -> ModelId {
        self.next += 1;
        let m = measure(&model);
        let bytes = m.size.bytes();
        self.inserted_max = self.inserted_max.max(bytes);
        if bytes > MB100 {
            self.inserted_over += 1;
            self.inserted_keys.insert((bytes, m.digest));
        }
        let cap = m.resident.allocated();
        if cap > MB100 {
            self.storage.insert(self.next, (m.resident_len, cap));
        }
        if bytes > MB100 || cap + m.largest_temp_cap > MB100 {
            detail(&self.at, self.next, &model, m);
        }
        self.live.insert(self.next, (bytes, m.digest));
        ModelId(self.next)
    }
    fn remove(&mut self, id: ModelId) {
        let (bytes, sig) = self.live.remove(&id.0).expect("unknown or already removed model");
        self.removed += 1;
        self.storage.remove(&id.0);
        if bytes > MB100 {
            row!("ARR DROP {} id={} sig={sig:016x} bytes={bytes}", self.at, id.0);
        }
    }
    fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_shadow(&mut self, _: ModelId, _: usize, _: bool, _: bool) {}
    fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
}

#[derive(Clone, Copy)]
enum Scope {
    All,
    Sample,
    Resume(i8, usize),
}

// The index into the original menu is independent of direction. On Line 6
// the trip to Eungam reverses the first seven entries, visiting 610 twice.
// A full circle on Line 2 ends on its first stop; omit only that final copy.
fn menu_index(key: &str, dir: i8, i: usize, count: usize) -> usize {
    match key {
        "K2" => i % count,
        "K6" if dir < 0 && i <= 6 => 6 - i,
        _ => i,
    }
}
fn status(key: &str, dir: i8, at: usize, last: usize, stops: bool, absent: bool) -> (&'static str, &'static str) {
    let role = if !stops { "pass" } else if key == "K2" { "loop" } else if at == last { "terminal" } else { "stop" };
    // Same availability as ui/native/start/catalog.rs. A trip continuing
    // round Eungam can visit a place the menu won't start in that direction.
    let start = if !stops {
        "pass"
    } else if absent {
        "absent"
    } else if role == "terminal" {
        "terminal"
    } else if key == "K6" && dir < 0 && at + 6 >= last {
        "one_way"
    } else {
        "yes"
    };
    (role, start)
}

// Jump to a marker as in every_place.rs. For a stop, show the stationary
// train with doors open. At express pass-throughs keep the previous call.
fn locate(s: &mut Simulation, at: usize, stops: bool) {
    let next = s.calls.partition_point(|&i| i <= at);
    s.current = s.calls[next - 1];
    s.target = s.calls.get(next).copied().unwrap_or(s.last);
    s.position = s.course.stations[at].berth;
    assert!(s.position.is_finite());
    s.elapsed = at as f64 * 3.;
    (s.phase, s.speed, s.doors) = if !stops {
        (Phase::Driving, 12., 0.)
    } else if at == s.last {
        (Phase::End, 0., 1.)
    } else {
        (Phase::Open, 0., 1.)
    };
    (s.notch, s.accel, s.buzzer, s.stage) = (0, 0., 0., 1.);
    if let Some(change) = &mut s.changeover {
        change.update(s.position, true);
    }
    s.update_brakes(0.);
}

#[derive(Default)]
struct Census {
    expected: BTreeSet<(String, i8, usize)>,
    done: BTreeSet<(String, i8, usize)>,
    inserted_keys: BTreeSet<(usize, u64)>,
    inserted_over: usize,
    active_over: usize,
    affected: usize,
    passes: usize,
    outside: usize,
    cannot_start: usize,
}

fn direction(rail: &Railway, key: &str, dir: i8, scope: Scope, census: &mut Census) {
    let line = rail.line(key).unwrap();
    let len = line.stops.len();
    let count = len - usize::from(key == "K2");
    assert!((2..=LONGEST).contains(&count), "update resume filters: {key} {count}");
    let pick = Pick {
        key: key.to_owned(),
        index: if key == "K2" || dir > 0 { 0 } else { len - 1 },
        dir: f64::from(dir),
        booking: None,
        vehicle: "312025".into(),
    };
    let prefs = Preferences { muted: true, ..Preferences::default() };
    let before = Instant::now();
    let mut game = rail.depart(&pick, Mode::Drive, prefs, WALL, None).unwrap_or_else(|_| panic!("{key} {dir}: no through trip"));
    let s = &mut game.sim;
    let c = s.course.clone();
    assert_eq!(c.line.code, key);
    assert_eq!(c.dir, pick.dir);
    assert_eq!(c.stations.len(), len);
    assert_eq!(s.calls.first().copied(), Some(0));
    assert_eq!(s.last, len - 1);
    if key == "K2" {
        assert_eq!(c.stations[0].stop.code, c.stations[count].stop.code);
    }
    let visits = match scope {
        Scope::All => 0..count,
        Scope::Resume(_, first) => {
            assert!(first < count, "invalid resume {key} {dir} {first}/{count}");
            first..count
        }
        Scope::Sample => {
            let first = c.stations.iter().position(|p| p.stop.code == if dir > 0 { "I110" } else { "I111" }).unwrap();
            assert_eq!(c.stations[first + 1].stop.code, if dir > 0 { "I111" } else { "I110" });
            first..first + 2
        }
    };
    let mut menu = HashSet::new();
    for (at, p) in c.stations[..count].iter().enumerate() {
        let i = menu_index(key, dir, p.i, count);
        assert!(menu.insert(i), "duplicate {key} {dir} menu index {i}");
        assert_eq!(line.stops[i].code, p.stop.code, "{key} {dir} {at}");
        assert_eq!(line.stops[i].name, p.stop.name, "{key} {dir} {at}");
        assert_eq!(s.calls.contains(&at), boardable(key, &p.stop.name), "{key} {dir} {at}");
        if visits.contains(&at) {
            assert!(census.expected.insert((key.to_owned(), dir, i)));
        }
    }
    assert_eq!(menu.len(), count);
    let mut sink = Probe::default();
    let mut scene = None;
    row!("ARR START key={key} dir={dir:+} from={} until={} count={count} shared={}", visits.start, visits.end, c.line.shared);
    for at in visits {
        let step = Instant::now();
        let p = &c.stations[at];
        let i = menu_index(key, dir, p.i, count);
        let stops = s.calls.contains(&at);
        let (role, start) = status(key, dir, at, s.last, stops, p.absent);
        let label = format!("key={key} dir={dir:+} visit={at} menu={i} code={}", p.stop.code);
        sink.begin_stop(label.clone());
        row!("ARR BEGIN {label}");
        locate(s, at, stops);
        let pos = c.frame(s.position);
        assert!(pos.x.is_finite() && pos.z.is_finite());
        let fresh = scene.is_none();
        let world = scene.get_or_insert_with(|| {
            RailWorld::open(s, &rail.network, Game::first_view(Mode::Drive), 932. / 430., &mut sink).unwrap()
        });
        world.render(s, &game.preferences, 1e6 + at as f64 * 250., 0., true, &mut sink);
        assert_eq!(world.pending(), 0, "{label}: incomplete");
        assert_eq!(world.view.mode, View::Cab);
        let eye = world.view.eye.position;
        assert!([eye.x, eye.y, eye.z].into_iter().all(f64::is_finite));
        let peak = sink.live.values().map(|v| v.0).max().expect("empty scene");
        let mut keys = BTreeSet::new();
        let (mut active, mut mib) = (0, 0);
        for (id, n, sig) in sink.active() {
            active += 1;
            mib += usize::from(n > MIB100);
            let duplicate = !keys.insert((n, sig));
            row!("ARR LIVE {label} id={id} sig={sig:016x} bytes={n} new={} duplicate={duplicate}", id > sink.watermark);
        }
        for (&id, &(used, cap)) in &sink.storage {
            let (bytes, sig) = sink.live[&id];
            row!("ARR RESIDENT {label} id={id} sig={sig:016x} strict={} used_B={used} cap_B={cap} used_over={}", bytes > MB100, used > MB100);
        }
        census.inserted_keys.extend(&sink.inserted_keys);
        census.inserted_over += sink.inserted_over;
        census.active_over += active;
        census.affected += usize::from(active > 0);
        census.passes += usize::from(!stops);
        census.outside += usize::from(p.outside);
        census.cannot_start += usize::from(start != "yes");
        assert!(census.done.insert((key.to_owned(), dir, i)));
        row!("ARR STOP {label} name={} role={role} start={start} absent={} outside={} tunnel={} cell250={} tile4096={} fresh={fresh} added={} removed={} inserted_max_B={} new_over={} live={} live_max_B={peak} live_over={} live_over100MiB={mib} distinct={} ms={}",
            p.stop.name, p.absent, p.outside, c.tunnel(s.position), cell(pos.x, pos.z, 250.), cell(pos.x, pos.z, 4096.),
            sink.next - sink.watermark, sink.removed, sink.inserted_max, sink.inserted_over, sink.live.len(), active, keys.len(), step.elapsed().as_millis());
    }
    sink.at = format!("key={key} dir={dir:+} dispose");
    scene.expect("no stations selected").dispose(&mut sink);
    row!("ARR END key={key} dir={dir:+} ms={} remaining_handles={}", before.elapsed().as_millis(), sink.live.len());
}

fn run(scope: Scope) {
    let _guard = ONE.lock().expect("previous census interrupted");
    assert!(!WEB_LOOK && cfg!(feature = "app-look"), "use the app-look build");
    assert!(std::env::var_os("LANES").is_none() && std::env::var_os("SHARED").is_none(), "use the revision's own tracks");
    let started = Instant::now();
    city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    let rail = Railway::open().unwrap();
    let keys = rail.network.iter().map(|line| line.code.as_str()).collect::<BTreeSet<_>>();
    assert_eq!((keys.len(), rail.network.len()), (ROUTES, ROUTES));
    let all: usize = rail.network.iter().map(|l| 2 * (l.stops.len() - usize::from(l.code == "K2"))).sum();
    assert_eq!(all, VISITS, "update coverage inventory for changed network");
    let requested = std::env::var_os("PLACES").map(|s| s.into_string().expect("route codes must be UTF-8"));
    let mut selected = BTreeSet::new();
    if let Some(list) = &requested {
        for name in list.split(',') {
            assert!(keys.contains(name) && selected.insert(name), "unknown or repeated route: {name}");
        }
    } else if matches!(scope, Scope::Sample) {
        selected.insert("Ka");
    } else if matches!(scope, Scope::All) {
        selected.extend(keys.iter().copied());
    }
    match scope {
        Scope::Sample => assert_eq!(selected, BTreeSet::from(["Ka"])),
        Scope::Resume(..) => assert_eq!(selected.len(), 1, "resume needs one route in PLACES"),
        Scope::All => assert!(!selected.is_empty()),
    }
    let mut result = Census::default();
    let mut planned = 0;
    row!("ARR PLAN routes={selected:?} network={ROUTES} visits={all} limit_B={MB100} limit_MiB_B={MIB100}");
    for key in &selected {
        let count = rail.line(key).unwrap().stops.len() - usize::from(*key == "K2");
        planned += match scope {
            Scope::All => 2 * count,
            Scope::Sample => 4,
            Scope::Resume(_, from) => count.checked_sub(from).expect("resume out of range"),
        };
        for dir in [1, -1] {
            if matches!(scope, Scope::Resume(d, _) if d != dir) {
                continue;
            }
            direction(&rail, key, dir, scope, &mut result);
        }
    }
    assert_eq!(result.expected, result.done);
    assert_eq!(result.done.len(), planned);
    assert!(planned > 0);
    let full = planned == VISITS;
    if full {
        assert_eq!(selected, keys);
        assert_eq!(result.passes, 42); // 9 express: 37 stations, 16 calls per direction
    }
    row!("ARR DONE full={full} routes={} visits={planned} stops={} passes={} outside={} inside={} cannot_start={} affected={} live_occurrences={} oversized_inserts={} distinct_insert_signatures={} ms={}",
        selected.len(), planned - result.passes, result.passes, result.outside, planned - result.outside, result.cannot_start,
        result.affected, result.active_over, result.inserted_over, result.inserted_keys.len(), started.elapsed().as_millis());
}

#[test]
#[ignore = "long, one direction at a time; partition by PLACES on the shared runner"]
fn all_stations() {
    run(Scope::All);
}

#[test]
#[ignore = "two adjacent markers in each direction, timing and lifetime check"]
fn gyeyang_sample() {
    run(Scope::Sample);
}

// The public port-test runner accepts exact ignored test names and PLACES,
// not arbitrary arguments or a checkpoint file. No state crosses revisions.
macro_rules! resume {
    ($module:ident, $dir:expr, $($name:ident),+) => {
        mod $module {
            $(
                #[test]
                #[ignore = "only the missing suffix of one route and one direction"]
                fn $name() {
                    let from = stringify!($name).strip_prefix("from_").unwrap().parse().unwrap();
                    super::run(super::Scope::Resume($dir, from));
                }
            )+
        }
    };
}
macro_rules! both {
    ($($name:ident),+) => {
        resume!(forward, 1, $($name),+);
        resume!(reverse, -1, $($name),+);
    };
}
both!(
    from_00, from_01, from_02, from_03, from_04, from_05, from_06, from_07, from_08, from_09,
    from_10, from_11, from_12, from_13, from_14, from_15, from_16, from_17, from_18, from_19,
    from_20, from_21, from_22, from_23, from_24, from_25, from_26, from_27, from_28, from_29,
    from_30, from_31, from_32, from_33, from_34, from_35, from_36, from_37, from_38, from_39,
    from_40, from_41, from_42, from_43, from_44, from_45, from_46, from_47, from_48, from_49,
    from_50, from_51, from_52, from_53, from_54, from_55, from_56, from_57, from_58, from_59,
    from_60, from_61, from_62, from_63, from_64, from_65, from_66, from_67, from_68, from_69,
    from_70, from_71, from_72, from_73, from_74, from_75, from_76, from_77, from_78, from_79
);

#[test]
fn array_accounting() {
    use seoul_port::geom::{BoxGeometry, Extra, Later};
    use seoul_port::material::Mat;
    use seoul_port::model::{CoachVertex, Draw};
    use std::sync::atomic::{AtomicUsize, Ordering};
    assert_eq!(std::mem::size_of::<CoachVertex>(), 40);
    let made = Arc::new(AtomicUsize::new(0));
    let times = made.clone();
    let later = Later {
        make: Arc::new(move || {
            times.fetch_add(1, Ordering::Relaxed);
            BoxGeometry(&[])
        }),
        triangles: 12,
    };
    let g = Arc::new(Geometry { later: Some(later), ..Geometry::default() });
    let mut m = Model::default();
    for n in [2, 1] {
        let mut draw = Draw::new(g.clone(), Mat::BASE);
        draw.instances = vec![Instance::new(&Matrix4::new(), [1.; 3]); n];
        m.push(draw);
    }
    let hit = measure(&m);
    assert_eq!((made.load(Ordering::Relaxed), hit.shapes), (1, 1));
    assert_eq!(hit.size.deferred, 24 * 44 + 36 * 4);
    assert_eq!(hit.size.bytes(), 24 * 44 + 36 * 4 + 3 * 60);
    assert_eq!(hit.resident_len, 3 * 60);
    assert_eq!(hit.temporary.allocated(), hit.largest_temp_cap);
    assert!(hit.largest_temp_cap >= hit.size.deferred);
    // One terrain geometry and frame shared by two materials, with spare slots.
    let mut source = BoxGeometry(&[]);
    let mut frame = Vec::with_capacity(96);
    frame.resize(72, 0.);
    let frame_cap = capacity(&frame);
    source.extra.push(Extra::f32("tunnelFrame", 3, frame));
    let shared = Arc::new(source);
    let mut tile = Model::default();
    tile.push(Draw::new(shared.clone(), Mat::BASE));
    tile.push(Draw::new(shared.clone(), mat("Seoul ground support")));
    let hit = measure(&tile);
    assert_eq!((hit.shapes, hit.size.bytes()), (1, 24 * 44 + 36 * 4));
    assert_eq!(hit.resident_len, hit.size.bytes() + 72 * 4);
    assert_eq!((hit.resident.frame, hit.resident.frame_cap), (72 * 4, frame_cap));
    assert_eq!(hit.resident.allocated(), capacity(&shared.vertices) + capacity(&shared.indices) + frame_cap);
    assert_eq!((hit.temporary.allocated(), hit.largest_temp_cap), (0, 0));
    let mut sink = Probe::default();
    sink.live.insert(1, (MB100, 1));
    sink.live.insert(2, (MB100 + 1, 2));
    sink.live.insert(3, (MIB100 + 1, 2));
    sink.storage.insert(3, (MIB100 + 1, MIB100 + 2));
    assert_eq!(sink.active().count(), 2);
    sink.begin_stop("synthetic".into());
    sink.remove(ModelId(3));
    assert!(sink.storage.is_empty());
    assert_eq!(sink.active().collect::<Vec<_>>(), [(2, MB100 + 1, 2)]);
    assert_eq!(sink.inserted_max, 0);
    assert_eq!(menu_index("K2", -1, 43, 43), 0);
    assert_eq!(menu_index("K6", -1, 1, 40), 5);
    assert_eq!(status("K6", -1, 33, 39, true, false), ("stop", "one_way"));
    assert_eq!(status("K9X", -1, 2, 36, false, true), ("pass", "pass"));
    assert_eq!(status("Ka", 1, 32, 32, true, false), ("terminal", "terminal"));
}
