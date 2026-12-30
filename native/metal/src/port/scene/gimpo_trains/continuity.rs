//! Test the actual car list given to Consist, before frustum culling.
//! A sight line here is a candidate, not a captured or rasterised frame.
use super::{Across, CarPose, Course, Road, Vector3, Visit, gimpo_layout};
use crate::scene::gimpo_hall::PASSAGE;
use crate::seoul::network::{Database, departure, seoul_network};
use std::collections::BTreeSet;

const DT: f64 = 0.1;
const RANGE: f64 = 120.;
const FORWARD: f64 = 0.8660254037844386; // cos(30°)

struct Observer {
    eye: Vector3,
    forward: [f64; 2],
    name: &'static str,
}
impl Observer {
    fn at(c: &Course, road: &Road, platform: bool) -> Self {
        let st = &road.station;
        if platform {
            // Stand beside the guest road, at the height of the correct island.
            let offset = (road.x + road.side * (st.edge + 0.75)) * c.layout_sign(st.d);
            let p = c.place(st.d + road.way * st.half * 0.6, offset, road.rise + c.line.train.floor + 1.65);
            return Self {
                eye: Vector3 { x: p.x, y: p.y, z: p.z },
                forward: [p.dx * road.way, p.dz * road.way],
                name: "island",
            };
        }
        // Front camera at rest, from the leading coach (world/view.rs).
        let p = c.coach(c.car(st.berth, 0.));
        let nose = c.length_of_car / 2. + 0.22;
        Self {
            eye: Vector3 { x: p.x + nose * p.dx, y: p.y + c.line.train.floor + 1.36, z: p.z + nose * p.dz },
            forward: [p.dx, p.dz],
            name: "front",
        }
    }

    fn range(&self, road: &Road, car: &CarPose) -> (f64, bool) {
        let [x, y, z] = car.position;
        let (dx, dz) = (x - self.eye.x, z - self.eye.z);
        let distance = dx.hypot(dz);
        let front = dx * self.forward[0] + dz * self.forward[1] >= FORWARD * distance;
        (distance.hypot(y + road.line.train.height * 0.5 - self.eye.y), front)
    }

    // Both ends of a guest tunnel are capped by an opaque 4.2 x 5.5 x 0.18 m
    // slab (gimpo_transfer::stub). The concrete at the island end is separate.
    // The full oriented coach must be beyond one wall and all eight rays must
    // pass through the same solid rectangle. A nose crossing is not enough.
    fn blocked(&self, c: &Course, road: &Road, car: &CarPose, stub: bool) -> bool {
        if road.branch.is_some() {
            return false;
        }
        let st = &road.station;
        let t = &road.line.train;
        let own = gimpo_layout(st, c.dir);
        let layout = if road.rise == 0. { own } else { own.other() };
        let middle = 0.5 * (layout.airport_track + layout.nine_track);
        let half = 0.5 * (layout.airport_track - layout.nine_track).abs() - st.edge;
        let [x, y, z] = car.position;
        let [pitch, yaw, _] = car.rotation;
        let (sp, cp) = pitch.sin_cos();
        let (sy, cy) = yaw.sin_cos();
        'ends: for side in [-1., 1.] {
            let (length, offset, depth, low, high) = if stub {
                (st.half + super::STUB, road.x, 0.09, -0.45, 5.05)
            } else {
                (st.half, middle, 0.125, 0., 5.82)
            };
            let wall = c.place(st.d + side * length, offset * c.layout_sign(st.d), road.rise);
            let along = |x: f64, z: f64| side * ((x - wall.x) * wall.dx + (z - wall.z) * wall.dz);
            let eye = along(self.eye.x, self.eye.z);
            if eye >= -depth || along(x, z) <= depth {
                continue;
            }
            let mut left = if stub { -2.1 } else { -half };
            let mut right = -left;
            if !stub && layout.upper && side * own.ahead < 0. {
                // Two distinct piers with an open passage in between.
                if (z - wall.z) * wall.dx - (x - wall.x) * wall.dz < 0. {
                    right = -PASSAGE;
                } else {
                    left = PASSAGE;
                }
            }
            for u in [-0.5 * t.length, 0.5 * t.length] {
                for v in [-0.5 * t.width, 0.5 * t.width] {
                    for h in [0., t.height] {
                        let f = u * cp + h * sp;
                        let (px, py, pz) = (x + v * cy + f * sy, y + h * cp - u * sp, z - v * sy + f * cy);
                        let at = along(px, pz);
                        if at <= depth {
                            continue 'ends;
                        }
                        let r = -eye / (at - eye);
                        let dx = self.eye.x + r * (px - self.eye.x) - wall.x;
                        let dz = self.eye.z + r * (pz - self.eye.z) - wall.z;
                        let height = self.eye.y + r * (py - self.eye.y) - wall.y;
                        if !(left..=right).contains(&(dz * wall.dx - dx * wall.dz)) || !(low..=high).contains(&height) {
                            continue 'ends;
                        }
                    }
                }
            }
            return true;
        }
        false
    }
}

#[derive(Default)]
struct Counts {
    pairs: usize,
    loss: usize,
    jump: usize,
    cut: usize,
    terminal: usize,
    hidden: usize,
    stub_hidden: usize,
    stub_loss: usize,
    far: usize,
    side: usize,
    cars: usize,
    sample: Option<(f64, usize, f64, f64)>,
}

#[derive(Default)]
struct Totals {
    sites: BTreeSet<String>,
    runs: BTreeSet<(usize, String, String)>,
    failed_sites: BTreeSet<String>,
    failed_runs: BTreeSet<(usize, String, String)>,
    front: Counts,
    island: Counts,
    missed: usize,
}

impl Counts {
    fn add(&mut self, c: &Self) {
        self.pairs += c.pairs;
        self.loss += c.loss;
        self.jump += c.jump;
        self.cut += c.cut;
        self.terminal += c.terminal;
        self.hidden += c.hidden;
        self.stub_hidden += c.stub_hidden;
        self.stub_loss += c.stub_loss;
        self.far += c.far;
        self.side += c.side;
        self.cars += c.cars;
    }
}

fn cases(road: &Road, day: usize) -> Vec<(&'static str, String, f64, f64)> {
    // One real train per behaviour, road, direction and service day. Keep
    // the whole day's other entries in Across for the closest-run decision.
    let mut kinds = BTreeSet::new();
    road.visits[day].iter().filter_map(|entry| {
        let (kind, a, b) = match entry.visit {
            Visit::Stop([a, b]) => (if entry.first { "origin" } else if entry.last { "terminal" } else { "stop" }, a, b),
            Visit::Pass(t) => ("pass", t, t),
            Visit::Through { time, .. } => ("through", time, time),
        };
        kinds.insert(kind).then(|| (kind, entry.run.number.clone(), a, b))
    }).collect()
}

/// Follow the same timetable identity across the update. A different train
/// taking the road cannot inherit the previous car's number or coordinates.
fn scan(c: &Course, across: &mut Across, i: usize, day: usize, view: &Observer, case: &(&str, String, f64, f64)) -> Counts {
    let (kind, number, start, end) = case;
    let d = across.roads[i].station.berth;
    let mut out = Counts::default();
    let mut previous = Vec::<CarPose>::new();
    let mut speed = 0_f64;
    // 60 s covers the 700 m approach, braking and half a formation.
    let lo = ((start - 60.) / DT).floor() as i64;
    let hi = ((end + 60.) / DT).ceil() as i64;
    for tick in lo..=hi {
        let now = tick as f64 * DT;
        across.update(c, d, day, now, view.eye);
        let road = &across.roads[i];
        let present = road.current().is_some_and(|r| r.number == *number);
        let cars = if present { road.shown.cars.as_slice() } else { &[] };
        let next_speed = if present { road.shown.motion.speed / 3.6 } else { 0. };
        let limit = DT * speed.max(next_speed) + 0.5 * 1.6 * DT * DT + 0.10;
        if !previous.is_empty() {
            out.pairs += 1;
            let (mut lost, mut jump, mut hidden, mut far, mut side) = (false, false, false, false, false);
            let (mut stub_hidden, mut stub_loss) = (false, false);
            for car in &previous {
                let after = cars.iter().find(|p| p.car == car.car);
                let distance = after.map(|p| {
                    let [x, y, z] = p.position;
                    (x - car.position[0]).hypot(y - car.position[1]).hypot(z - car.position[2])
                });
                if distance.is_some_and(|d| d <= limit) {
                    continue;
                }
                let (away, front) = view.range(road, car);
                if !front {
                    side |= away <= RANGE;
                } else if away > RANGE {
                    far |= away <= 355.;
                } else if view.blocked(c, road, car, true) {
                    hidden = true;
                    stub_hidden = true;
                } else if view.blocked(c, road, car, false) {
                    hidden = true;
                } else {
                    lost |= after.is_none();
                    if after.is_none() && road.branch.is_none() {
                        let p = c.frame(road.station.d);
                        let [x, _, z] = car.position;
                        stub_loss |= ((x - p.x) * p.dx + (z - p.z) * p.dz).abs() >= road.station.half;
                    }
                    jump |= after.is_some();
                    out.cars += 1;
                    out.sample.get_or_insert((now - DT, car.car, away, distance.unwrap_or(-1.)));
                }
            }
            out.loss += usize::from(lost);
            out.jump += usize::from(jump);
            out.hidden += usize::from(hidden && !lost && !jump);
            out.stub_hidden += usize::from(stub_hidden && !lost && !jump);
            out.stub_loss += usize::from(stub_loss);
            out.far += usize::from(far);
            out.side += usize::from(side);
            // A disappearing terminal is still counted. Separating this
            // boundary from a moving car cut keeps it reproducible.
            let terminal = *kind == "terminal" && now > *end;
            out.terminal += usize::from(lost && terminal);
            out.cut += usize::from(lost && (terminal || present || road.current().is_none()));
        }
        previous.clear();
        previous.extend_from_slice(cars);
        speed = next_speed;
    }
    out
}

#[test]
fn adjacent_cars_stay_together_at_branches_and_platforms() {
    let read = |name: &str| crate::seoul::city::read(&format!("data/{name}")).ok();
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let mut total = Totals::default();
    let mut roads = 0;
    for (line, station) in [
        ("K1", "구로"), ("K2", "성수"), ("Kc", "대곡"),
        ("K9", "김포공항"), ("K9X", "김포공항"), ("Ke", "김포공항"),
    ] {
        let stops = &net.iter().find(|l| l.code == line).unwrap().stops;
        for dir in [1., -1.] {
            let index = if dir < 0. && line == "K9X" {
                stops.len() - 1
            } else {
                stops.iter().position(|s| s.name == station).unwrap()
            };
            let (plan, tracks) = departure(&db, line, index, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let mut across = Across::open(&c, &net, read).expect("scheduled guest platforms");
            roads += across.roads.len();
            for i in 0..across.roads.len() {
                let road = &across.roads[i];
                let site = road.station.stop.name.clone();
                let guest = road.line.code.clone();
                let way = road.dir;
                let rise = road.rise;
                let island = road.branch.is_none();
                total.sites.insert(site.clone());
                for day in 0..2 {
                    for case in cases(&across.roads[i], day) {
                        let (kind, number, start, _) = &case;
                        let key = (day, guest.clone(), number.clone());
                        total.runs.insert(key.clone());
                        for platform in [false, true] {
                            // The cab cannot see through the slab to the other basement.
                            if platform && !island || !platform && rise != 0. {
                                continue;
                            }
                            let view = Observer::at(&c, &across.roads[i], platform);
                            let row = scan(&c, &mut across, i, day, &view, &case);
                            let tally = if platform { &mut total.island } else { &mut total.front };
                            tally.add(&row);
                            total.missed += usize::from(row.pairs == 0);
                            if row.loss + row.jump > 0 {
                                total.failed_sites.insert(site.clone());
                                total.failed_runs.insert(key.clone());
                            }
                            let (time, car, away, step) = row.sample.unwrap_or((*start, 0, 0., 0.));
                            println!(
                                "VANISH kind=across line={line} dir={dir} site={site} time={time:.1} run={number} pairs={} loss={} jump={} cut={} box=na hidden={} guest={guest} way={way} day={day} view={} call={kind} terminal={} cars={} far={} side={} car={car} range={away:.2} step={step:.3} stub_hidden={} stub_loss={}",
                                row.pairs, row.loss, row.jump, row.cut, row.hidden, view.name, row.terminal, row.cars, row.far, row.side, row.stub_hidden, row.stub_loss,
                            );
                        }
                    }
                }
            }
        }
    }
    let mut failures = 0;
    for (name, count) in [("front", &total.front), ("island", &total.island)] {
        failures += count.loss + count.jump;
        println!(
            "VANISH_TOTAL kind=across view={name} pairs={} loss={} jump={} cut={} box=na hidden={} terminal={} cars={} far={} side={} stub_hidden={} stub_loss={}",
            count.pairs, count.loss, count.jump, count.cut, count.hidden, count.terminal, count.cars, count.far, count.side, count.stub_hidden, count.stub_loss,
        );
    }
    println!(
        "VANISH_COVERAGE kind=across roads={roads} sites={} runs={} affected_sites={} affected_runs={} missing={}",
        total.sites.len(), total.runs.len(), total.failed_sites.len(), total.failed_runs.len(), total.missed,
    );
    assert_eq!(total.sites.len(), 6, "성수·신도림·구로·용산·대곡·김포공항");
    assert_eq!(roads, 36, "guest directions in both directions of each host");
    assert_eq!(total.missed, 0, "a missing service must not count as a pass");
    assert_eq!(failures, 0, "adjacent train disappeared or jumped inside the sight cone");
}
