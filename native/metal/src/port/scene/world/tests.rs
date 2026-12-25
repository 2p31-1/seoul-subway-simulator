//! The eye, the light, the weather and streaming against world.ts and the
//! modules it calls, on fifteen real courses.
use super::lighting::{Backdrop, Lamps, Point, Reflection, Spot, lights, portals};
use super::stream::Stream;
use super::view::{Body, Mode, Motion, View};
use crate::course::Course;
use crate::geom::{Color, Vector3, Vector4, v3};
use crate::oracle::{Value, check, course};
use crate::scene::adaptive::ResolutionPolicy;
use crate::scene::derailment::{Pose, Surroundings, Wreck, mains};
use crate::scene::derailment::tests::incident;
use crate::scene::wreck_view::{Look, Site, WreckMode, wreck_eye};
use super::disaster::darken;
use std::sync::Arc;
use crate::scene::exterior::exterior;
use crate::scene::flight::{Flight, FlightMode};
use crate::scene::person::{Controls, Terrain};
use crate::scene::solids::Shell;
use crate::scene::materials::LightMode;
use crate::scene::weather::{Cover, WeatherEffects, WeatherFrame, bridge_cover, weather_opening};
use crate::seoul::environment::{Preferences, Weather, environmental_start};
use crate::train::saloon_profile::passenger_seat;

#[test]
fn same_as_web() {
    check("scene/world", |case, input| match case.split(' ').next().unwrap() {
        "world" => world(input),
        "flight" => flight(input),
        "lens" => lens(input),
        "cover" => cover(input),
        "stream" => stream(input),
        "resolution" => resolution(input),
        "starts" => starts(input),
        _ => panic!("{case}"),
    });
}

/// The same made-up heights as in the case file.
struct Land;
impl Terrain for Land {
    fn bed(&self, x: f64, z: f64) -> f64 {
        if (x % 3000.).abs() > 2900. {
            f64::INFINITY
        } else if (z % 3000.).abs() > 2900. {
            f64::NAN
        } else {
            x * 0.013 % 7. + z * 0.017 % 5. + 6.
        }
    }
    fn ground(&self, x: f64, z: f64) -> f64 {
        let (bed, water) = (self.bed(x, z), if (z % 800.).abs() < 250. { 14. } else { f64::NEG_INFINITY });
        if bed.is_nan() { bed } else { bed.max(water) }
    }
    fn open(&self, x: f64, z: f64) -> bool {
        (x % 90.).abs() < 20. && (z % 70.).abs() < 25.
    }
    fn ready(&self, _: f64, _: f64, _: f64) -> bool {
        true
    }
    fn stamp(&self) -> u64 {
        0
    }
    fn shells(&self, _: f64, _: f64, _: f64, _: &mut dyn FnMut(&Shell)) {}
}

impl Surroundings for Land {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.bed(x, z)
    }
    fn roof(&self, x: f64, z: f64) -> f64 {
        if (x % 90.).abs() < 20. && (z % 70.).abs() < 25. { 38. } else { f64::NEG_INFINITY }
    }
}

// The sign of zero makes no difference to the picture.
fn num(v: f64) -> Value {
    (v + 0.).into()
}
fn list(parts: &[&[f64]]) -> Value {
    Value::F64(parts.concat().into_iter().map(|v| v + 0.).collect())
}
fn c3(c: Color) -> [f64; 3] {
    [c.r, c.g, c.b]
}
fn p3(p: Vector3) -> [f64; 3] {
    [p.x, p.y, p.z]
}
fn v4(v: Vector4) -> [f64; 4] {
    [v.x, v.y, v.z, v.w]
}
fn pose(p: &Pose) -> [f64; 7] {
    let (p, r) = (p.position, p.rotation);
    [p.x, p.y, p.z, r.x, r.y, r.z, r.w]
}
fn poses(list: &[Pose]) -> Value {
    Value::F64(list.iter().flat_map(pose).map(|v| v + 0.).collect())
}
fn spot(s: &Spot) -> Value {
    list(&[&c3(s.color), &[s.intensity], &p3(s.position), &p3(s.target), &[s.distance, s.angle]])
}
fn point(p: &Point) -> [f64; 7] {
    let (c, at) = (p.color, p.position);
    [c.r, c.g, c.b, p.intensity, at.x, at.y, at.z]
}
fn pair(v: &Value) -> [f64; 2] {
    [v[0].num(), v[1].num()]
}
fn day(v: &Value) -> Option<LightMode> {
    match v.text() {
        "day" => Some(LightMode::Day),
        "dusk" => Some(LightMode::Dusk),
        "night" => Some(LightMode::Night),
        _ => None,
    }
}
fn flight_mode(v: &Value) -> FlightMode {
    match v.text() {
        "drone" => FlightMode::Drone,
        "free" => FlightMode::Free,
        _ => FlightMode::Glide,
    }
}

fn body(c: &Course, cab: Vector3) -> Body {
    let f = &c.line.train;
    let nose = -f.length / 2.;
    // `crewLimits`
    let back = (f.doors[0] - f.door_width / 2. - 0.135).min(nose + if f.code == "K4" { 1.91 } else { 2.21 });
    let last = *f.doors.last().unwrap();
    Body {
        cars: f.count as usize,
        length: f.length,
        width: f.width,
        height: f.height,
        floor: f.floor,
        cab,
        passenger: v3(-0.038, f.floor + 1.48, last + 0.055),
        last_door: last,
        reach: [if f.code == "Ke" { -0.35 } else { -0.42 }, (back - cab.z - 0.07).clamp(0., 0.3)],
    }
}
fn motion(r: &Value) -> Motion {
    let position = r["position"].num();
    Motion {
        position,
        speed: r["speed"].num(),
        accel: r["accel"].num(),
        elapsed: r["elapsed"].num(),
        stopped: r["stopped"].bool(),
        progress: r["progress"].num(),
        current: r["current"].num() as usize,
        target: r["target"].num() as usize,
        incident: r["incident"].some().map(|i| i["elapsed"].num()),
    }
}

fn world(input: &Value) -> Value {
    let c = course(input);
    let body = body(&c, input["cab"].vec3());
    let portals = portals(&c);
    let mut view = View::new(&c, Mode::Cab, 16. / 9.);
    let mut weather = WeatherEffects::default();
    let rows = input["rows"].list().iter();
    rows.map(|r| {
        let sim = motion(r);
        let mode = match r["mode"].text() {
            "passenger" => Mode::Passenger,
            "cab" => Mode::Cab,
            "window" => Mode::Window,
            "exterior" => Mode::Exterior,
            "front" => Mode::Front,
            "drone" => Mode::Drone,
            "free" => Mode::Free,
            "side" => Mode::Side,
            "top" => Mode::Top,
            _ => Mode::Glide,
        };
        view.eye.aspect = r["aspect"].num();
        view.switch_to(&c, &Land, &sim, mode);
        if r["choose"].bool() {
            view.passenger_choice(&c, &Land, &sim, &body, r["car"].num() as usize, r["sitting"].bool());
        } else {
            view.car = 0;
        }
        view.zoom(&c, r["zoom"].num());
        let [x, y] = pair(&r["look"]);
        view.look(x, y);
        let [x, y] = pair(&r["walk"]);
        view.walk(&body, x, y);
        let [x, y] = pair(&r["head"]);
        view.turn_head(x, y);
        view.move_cab(&body, r["move"].num());
        let [x, y] = pair(&r["mouse"]);
        view.follow_mouse(x, y);
        view.track_mouse(r["dt"].num(), sim.incident.is_none());
        if let Some(flight) = mode.flight() {
            view.flight.update(&c, &Land, flight, sim.position);
        }
        (view.wreck, view.outlook) = (None, None);
        let mut power = 1.;
        if let Some(i) = r["incident"].some() {
            let start = incident(i);
            let wreck = Arc::new(Wreck::new(&c, &start, &Land));
            let mode = match mode {
                Mode::Exterior => Some(WreckMode::Exterior),
                Mode::Side => Some(WreckMode::Side),
                Mode::Top => Some(WreckMode::Top),
                _ => None,
            };
            let [turn, tilt] = view.turned();
            let look = Look { turn, tilt, small: (1.28 - view.eye.aspect).max(0.), ..Default::default() };
            let site = Site { start: start.position, side: start.side, car: start.car };
            let (elapsed, after) = (i["elapsed"].num(), r["after"].num());
            power = mains(elapsed + after);
            view.outlook = mode.map(|m| wreck_eye(m, &c, &wreck, site, elapsed, after, look, &Land));
            view.wreck = Some(wreck);
        }
        view.locate(&c, &Land, &body, &sim, r["shake"].bool(), |car, side| {
            let s = passenger_seat(&c.line.train, car as f64, side);
            (s.side, s.z)
        });
        let day = day(&r["day"]).unwrap();
        let lit = power > 0.5;
        let lamps = Lamps { headlight: r["headlight"].bool() && lit, foglight: r["foglight"].bool() && lit };
        let mut light = lights(&c, &portals, &view, &sim, lamps, body.floor, day);
        if let Some(wreck) = &view.wreck {
            darken(&mut light, power, view.outlook.filter(|o| wreck.closed && !o.sky));
        }
        let sky = Weather::parse(r["weather"].text()).unwrap();
        let frame =
            WeatherFrame { course: &c, view: &view, body: &body, speed: sim.speed, doors: r["doors"].num(), weather: sky, fall: 40., day };
        weather.update(&frame, &mut light);
        light.reflect_station(&c, &view);

        let (e, q, s) = (&view.eye, view.eye.rotation, &light.sun);
        let cover = weather.cover;
        let (reflection, blend) = match light.reflection {
            Reflection::Hall => ("hall", None),
            Reflection::Day => ("day", None),
            // At full weight the web hands over the probe itself.
            Reflection::Probe { index, weight, yaw } => ("probe", Some(list(&[&[weight, yaw, index as f64]]))),
        };
        Value::object([
            (
                "eye",
                list(&[&p3(e.position), &[q.x, q.y, q.z, q.w, e.fov, e.near, view.eye_distance, view.audibility()]]),
            ),
            ("coaches", poses(&view.coaches)),
            ("contacts", poses(&view.contacts)),
            ("ambient", num(light.ambient.intensity)),
            (
                "sun",
                list(&[&c3(s.color), &[s.intensity], &p3(s.position), &p3(s.target), &[s.extent, s.far, s.bias, s.radius]]),
            ),
            ("lamp", spot(&light.lamp)),
            ("fill", spot(&light.fill)),
            ("dots", list(&light.dots.each_ref().map(point).each_ref().map(|d| &d[..]))),
            ("bounce", list(&[&point(&light.bounce)])),
            ("fog", list(&[&c3(light.fog.color), &[light.fog.density]])),
            (
                "backdrop",
                match light.backdrop {
                    Backdrop::None => "none",
                    Backdrop::Day => "day",
                    Backdrop::Dark => "dark",
                }
                .into(),
            ),
            ("backdropIntensity", num(light.backdrop_intensity)),
            ("reflection", reflection.into()),
            ("blend", blend.into()),
            ("reflectionIntensity", num(light.reflection_intensity)),
            ("reflectionYaw", num(light.reflection_yaw)),
            ("exposure", num(light.exposure)),
            ("daylight", num(light.daylight)),
            ("clouds", weather.clouds.map(|w| list(&[&c3(w.horizon), &[w.cover, w.texture]])).into()),
            (
                "field",
                weather
                    .field
                    .map(|f| {
                        list(&[
                            &c3(f.color),
                            &[f64::from(f.snow), f.amount, f.speed, f.roof_y],
                            &f.track,
                            &f.opening,
                            &f.platform,
                            &f.half_coach,
                            &[f.car_count as f64],
                            &v4(cover.deck),
                            &v4(cover.road),
                            &v4(cover.plane),
                        ])
                    })
                    .into(),
            ),
            ("particles", weather.field.map_or(0, |f| f.count()).into()),
            (
                "shelters",
                weather.field.map(|f| list(&f.coaches.each_ref().map(|v| &v[..])[..f.car_count])).into(),
            ),
            ("ground", list(&[&weather.ground])),
            (
                "beads",
                weather
                    .beads
                    .map(|b| {
                        let q = b.rotation;
                        list(&[&p3(b.position), &[q.x, q.y, q.z, q.w], &b.size, &[b.amount]])
                    })
                    .into(),
            ),
        ])
    })
    .collect::<Vec<_>>()
    .into()
}

fn flight(input: &Value) -> Value {
    let c = course(input);
    let start = input["start"].num();
    let mut out = vec![];
    for run in input["runs"].list() {
        let mut mode = flight_mode(&run["mode"]);
        let mut f = Flight::default();
        f.reset(&c, &Land, mode, start, None);
        for (i, s) in run["steps"].list().iter().enumerate() {
            let held = |k: &str| s["held"].list().iter().any(|h| h.text() == k);
            let [forward, back, left, right] = ["forward", "back", "left", "right"].map(held);
            let [up, down, fast, crouch] = ["up", "down", "fast", "crouch"].map(held);
            let keys = Controls { forward, back, left, right, up, down, fast, crouch };
            let [x, y] = pair(&s["look"]);
            f.look(mode, x, y);
            f.zoom(s["zoom"].num());
            mode = f.advance(&c, &Land, mode, s["dt"].num(), keys);
            f.update(&c, &Land, mode, start + i as f64);
            let (q, g) = (f.rotation(mode), &f.person);
            let height = if mode == FlightMode::Drone { 0. } else { g.height(&Land) };
            let on = [f64::from(f.sky), g.speed(), height, g.stuck, f64::from(g.grounded), f64::from(g.flying)];
            let rest = [&[q.x, q.y, q.z, q.w, f.distance][..], &on].concat();
            out.push(list(&[&p3(f.position), &rest]));
        }
    }
    out.into()
}

fn lens(input: &Value) -> Value {
    let c = course(input);
    let rows = input["rows"].list().iter().map(Value::nums);
    rows.map(|r| {
        let e = exterior(&c, r[0], r[1], r[2], r[3], r[4]);
        list(&[&[e.d, e.x, e.height]])
    })
    .collect::<Vec<_>>()
    .into()
}

fn cover(input: &Value) -> Value {
    let c = course(input);
    let mut cover = Cover::default();
    let decks = input["along"].nums().into_iter().map(|d| {
        let p = c.frame(d);
        bridge_cover(&c, d, p.y, p.pitch, &mut cover);
        list(&[&v4(cover.deck), &v4(cover.road), &v4(cover.plane)])
    });
    let decks: Vec<_> = decks.collect();
    let openings: Vec<_> = input["at"].nums().into_iter().map(|d| list(&[&weather_opening(&c, d)])).collect();
    Value::object([("openings", openings.into()), ("decks", decks.into())])
}

fn resolution(input: &Value) -> Value {
    let mut policy = ResolutionPolicy::new();
    Value::F64(input.nums().into_iter().flat_map(|now| [f64::from(policy.sample(now)), policy.scale]).collect())
}

fn starts(input: &Value) -> Value {
    let rows = input.list().iter();
    rows.map(|r| {
        let p = Preferences { time: r["time"].text().into(), light: day(&r["light"]), ..Preferences::default() };
        environmental_start(&p, r["elapsed"].num(), r["now"].num(), r["service"].some().map(Value::num))
    })
    .collect::<Vec<_>>()
    .into()
}

fn stream(input: &Value) -> Value {
    let c = course(input);
    let mut stream = Stream::default();
    let rows = input["steps"].list().iter();
    let out = rows.map(|s| {
        if s["refresh"].bool() {
            stream.refresh();
        }
        let change = stream.update(&c, s["at"].num(), s["flying"].bool()).unwrap_or_default();
        let sections = |list: &[i64]| Value::F64(list.iter().map(|i| *i as f64).collect());
        // The web lists stations in the order they were built.
        let stations = |list: &[usize]| {
            let mut list: Vec<f64> = list.iter().map(|i| *i as f64).collect();
            list.sort_by(f64::total_cmp);
            Value::F64(list)
        };
        Value::object([
            ("dropped", sections(&change.drop_sections)),
            ("added", sections(&change.add_sections)),
            ("gone", stations(&change.drop_stations)),
            ("made", stations(&change.add_stations)),
            ("extent", list(&[&stream.extent()])),
        ])
    });
    let out = out.collect::<Vec<_>>().into();
    // With other signs the same stations are built again, and no track.
    let here = input["steps"].list().last().unwrap()["at"].num();
    let mut kept = stream.stations().to_vec();
    assert_eq!(stream.rebuild_stations(), kept);
    stream.update(&c, here, true);
    kept = stream.rebuild_stations();
    kept.sort();
    let again = stream.update(&c, here, true).unwrap();
    assert_eq!(again.add_stations, kept);
    assert!(again.add_sections.is_empty() && again.drop_sections.is_empty());
    out
}

/// The halls of Line 9 reach back over the flights at the rear of the platform.
/// Where the street does not lie over that part, the whole hall would be left out.
#[test]
fn rear_stairs_do_not_lose_the_hall() {
    use super::ground::Grounds;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::SeoulLand;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (data, ..) = Grounds::load_files().unwrap();
    let line = net.iter().find(|l| l.code == "K9").unwrap();
    let (mut lost, mut seen) = (vec![], 0);
    for dir in [1., -1.] {
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, &line.code, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        let kit = Surfaces::open();
        for st in &c.stations {
            let station = Station::new(&c, &kit, st, &net);
            let Some(up) = &station.upstairs else { continue };
            let hall = &up.hall;
            if hall.rear.is_none() {
                continue;
            }
            let ground = |x: f64, z: f64| land.ground(x, z);
            let [ahead, both] = [hall.ahead_only().climb_with(&c, None, ground), hall.climb_with(&c, None, ground)];
            seen += 1;
            println!("{} {} {dir}: climb {ahead} -> {both}", st.stop.code, st.stop.name);
            if ahead >= 0. && both < 0. {
                lost.push(format!("{} {} {dir}", st.stop.code, st.stop.name));
            }
        }
    }
    assert!(lost.is_empty(), "{seen} halls, lost: {lost:#?}");
    // Without the look of the app no hall reaches back.
    assert!(seen > 0 || crate::material::WEB_LOOK, "no hall reaches back");
}

/// Korail hangs an arrival board over every track. Prints where they are.
#[test]
fn every_korail_platform_has_arrival_boards() {
    use crate::material::Surfaces;
    use crate::scene::board_sizes::HUNG;
    use crate::scene::korean_signs::is_korail;
    use crate::scene::lane_station::on_map;
    use crate::scene::station::Station;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure, seoul_network};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut seen, mut bad) = (std::collections::HashSet::new(), vec![]);
    for line in net.iter() {
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, 0, 1., None, None)));
        let Ok((plan, tracks)) = made else { continue };
        let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let kit = Surfaces::open();
        for st in c.stations.iter().filter(|st| st.outside && is_korail(&c.line, &st.stop.code, true)) {
            if !seen.insert((line.code.clone(), st.stop.code.clone())) {
                continue;
            }
            HUNG.lock().unwrap().clear();
            drop(Station::new(&c, &kit, st, &net));
            // A train beside another line sees the station of that one, under its number.
            let stand = on_map(&c, st);
            let (home, at) = stand.as_ref().map_or((&c, st), |s| (&s.home.course, &s.st));
            let mut hung: Vec<_> = HUNG.lock().unwrap().iter().filter(|h| h.0 == at.stop.code).map(|h| (h.1, h.2)).collect();
            hung.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
            let layout = st.layout.as_deref().unwrap_or("-");
            let list: Vec<_> = hung.iter().map(|(d, x)| format!("{d:.0}/{x:.1}")).collect();
            println!("{} {} {} {layout}: {} [{}]", line.code, st.stop.code, st.stop.name, hung.len(), list.join(" "));
            // Two of them side by side on an island.
            let pairs = hung.windows(2).filter(|w| (w[0].0 - w[1].0).abs() < 0.1).count();
            // Platforms 1 and 2 of these serve one track each.
            let single = matches!(&*st.stop.code, "122" | "140");
            // And some over the platform of the trains back.
            let gap = gap_at(home, at.d);
            let (out, back): (Vec<_>, Vec<_>) = hung.iter().partition(|h| h.1.abs() <= (h.1 - gap).abs());
            if out.is_empty() || back.is_empty() || layout == "island" && !single && pairs == 0 {
                let (out, back) = (out.len(), back.len());
                bad.push(format!("{} {} {}: {out} boards out, {back} back, {pairs} pairs", line.code, st.stop.code, st.stop.name));
            }
        }
    }
    assert!(seen.len() > 100, "{} stations", seen.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Shops make some ticket halls longer. The street must still lie over them,
/// or the whole hall is left out. `PLACES=K5,K7` picks lines.
#[test]
#[ignore = "reads the land of every line"]
fn long_halls_stay_under_the_street() {
    use super::ground::Grounds;
    use crate::material::Surfaces;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::seoul_land::SeoulLand;
    use crate::scene::station::Station;
    use crate::scene::stations::hall_stands::{hall_plan, plain};
    use crate::seoul::network::{Database, departure, seoul_network};
    plain::set(false);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (data, ..) = Grounds::load_files().unwrap();
    let wanted = std::env::var("PLACES").ok();
    let (mut lost, mut seen) = (vec![], 0);
    for line in net.iter().filter(|l| wanted.as_ref().is_none_or(|w| w.split(',').any(|w| w == l.code))) {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, start, dir, None, None)));
            let Ok((plan, tracks)) = made else {
                println!("{} {dir}: no trip from the end", line.code);
                continue;
            };
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            if !c.stations.iter().any(|st| hall_plan(&c.line.code, &st.stop.code).is_some()) {
                continue;
            }
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            let kit = Surfaces::open();
            for st in &c.stations {
                let Some(plan) = hall_plan(&c.line.code, &st.stop.code) else { continue };
                let name = format!("{} {} {} {dir}", c.line.code, st.stop.code, st.stop.name);
                let station = Station::new(&c, &kit, st, &net);
                let Some(up) = &station.upstairs else {
                    println!("{name}: no hall");
                    continue;
                };
                let hall = &up.hall;
                let ground = |x: f64, z: f64| land.ground(x, z);
                let [short, long] = [Some(17.5), None].map(|free| hall.climb_with(&c, free, ground));
                seen += 1;
                println!("{name}: {:.1} m, climb {short} -> {long}, {plan:?}", hall.z - hall.gate);
                if short >= 0. && long < 0. {
                    lost.push(name);
                }
            }
        }
    }
    assert!(seen > 0 && lost.is_empty(), "{seen} halls, broken: {lost:#?}");
}
