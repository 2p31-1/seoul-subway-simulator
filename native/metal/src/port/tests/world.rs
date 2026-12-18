//! world, weather, flight, glide, exterior, adaptive and environment against
//! the web modules. `PORT_ORACLE` names the folder with the JSON written by
//! scripts/port/cases/world.mjs.
use seoul_port::course::{Course, HanCrossing, Track, TrackStop};
use seoul_port::geom::{Color, Vector3, Vector4, v3};
use seoul_port::lines::{Line, Stop};
use seoul_port::scene::derailment::{Cause, Derailment, Pose};
use seoul_port::scene::flight::{Flight, FlightMode};
use seoul_port::scene::glide::{Controls, Terrain};
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::weather::{Cover, WeatherEffects, WeatherFrame, bridge_cover, weather_opening};
use seoul_port::scene::world::lighting::{Backdrop, Lamps, Point, Reflection, Spot, lights, portals};
use seoul_port::scene::world::stream::Stream;
use seoul_port::scene::world::view::{Body, Mode, Motion, View};
use seoul_port::scene::{adaptive::ResolutionPolicy, exterior::exterior};
use seoul_port::seoul::environment::{Preferences, Weather, environmental_start};
use seoul_port::seoul::track_spacing::RunningSection;
use seoul_port::train::fleet::TrainSpec;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

fn read(name: &str) -> Option<Vec<Value>> {
    let dir = PathBuf::from(std::env::var_os("PORT_ORACLE")?);
    let text = std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap();
    Some(serde_json::from_str(&text).unwrap())
}
/// Numbers JSON cannot hold are written as strings.
fn num(v: &Value) -> f64 {
    match v {
        Value::Null => 0.,
        Value::Bool(b) => f64::from(*b),
        Value::String(s) => match s.as_str() {
            "-0" => -0.,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        _ => v.as_f64().unwrap(),
    }
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(num).collect()).unwrap_or_default()
}
fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
fn maybe(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| num(v))
}
fn row<const N: usize>(v: &Value) -> [f64; N] {
    let mut out = [0.; N];
    for (slot, x) in out.iter_mut().zip(nums(v)) {
        *slot = x;
    }
    out
}

struct Route {
    course: Course,
    body: Body,
}
fn route(v: &Value) -> ((String, i64), Route) {
    let (l, t) = (&v["line"], &v["line"]["train"]);
    let line = Arc::new(Line {
        code: text(&l["code"]),
        max: num(&l["max"]),
        accel: num(&l["accel"]),
        brake: num(&l["brake"]),
        train: TrainSpec {
            code: text(&t["code"]),
            series: text(&t["series"]),
            number: text(&t["number"]),
            count: num(&t["count"]),
            length: num(&t["length"]),
            width: num(&t["width"]),
            height: num(&t["height"]),
            floor: num(&t["floor"]),
            gauge: num(&t["gauge"]),
            wire: num(&t["wire"]),
            doors: nums(&t["doors"]),
            door_width: num(&t["doorWidth"]),
            ..TrainSpec::default()
        },
        stops: l["stops"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| Stop { name: text(&s["name"]), code: text(&s["code"]), d: num(&s["d"]), ..Stop::default() })
            .collect(),
        path: l["path"].as_array().unwrap().iter().map(row).collect(),
        ..Line::default()
    });
    let tracks = [0, 1].map(|i| {
        let t = &v["tracks"][i];
        let rows = |k: &str| t[k].as_array().map(|a| a.iter().map(row::<3>).collect::<Vec<_>>()).unwrap_or_default();
        let opt = |v: &Value| v.as_str().map(String::from);
        Arc::new(Track {
            sections: t["sections"].as_array().map(|a| {
                a.iter()
                    .map(|s| RunningSection { metres: num(&s["metres"]), single: s["single"].is_array().then(|| row(&s["single"])) })
                    .collect()
            }),
            han: t["han"].is_object().then(|| HanCrossing {
                north: num(&t["han"]["north"]),
                south: num(&t["han"]["south"]),
                yongsan: num(&t["han"]["yongsan"]),
                noryangjin: num(&t["han"]["noryangjin"]),
                road: text(&t["han"]["road"]),
            }),
            service: None,
            opposite: maybe(&t["opposite"]),
            change_at: maybe(&t["changeAt"]),
            path: rows("path"),
            stops: t["stops"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| TrackStop {
                    d: num(&s["d"]),
                    i: num(&s["i"]) as usize,
                    side: num(&s["side"]),
                    src: num(&s["src"]),
                    span: maybe(&s["span"]),
                    platform_length: maybe(&s["platformLength"]),
                    width: maybe(&s["width"]),
                    level: opt(&s["level"]),
                    layout: opt(&s["layout"]),
                    platform: opt(&s["platform"]),
                    siding: opt(&s["siding"]),
                    parallel: num(&s["parallel"]) != 0.,
                    ground: maybe(&s["ground"]),
                    rail_z: maybe(&s["railZ"]),
                    platform_depth: maybe(&s["platformDepth"]),
                    elevation_source: opt(&s["elevationSource"]),
                })
                .collect(),
            zones: rows("zones"),
            profile: rows("profile"),
            water: t["water"].as_array().map(|a| a.iter().map(row).collect()),
        })
    });
    let dir = num(&v["dir"]);
    let course = Course::new(&line, dir, &HashMap::from([(line.code.clone(), tracks)]));
    let f = &line.train;
    let last = *f.doors.last().unwrap();
    let cab = row::<3>(&v["cab"]);
    let nose = -f.length / 2.;
    let back = (f.doors[0] - f.door_width / 2. - 0.135).min(nose + if f.code == "K4" { 1.91 } else { 2.21 });
    let body = Body {
        cars: f.count as usize,
        length: f.length,
        width: f.width,
        height: f.height,
        floor: f.floor,
        cab: v3(cab[0], cab[1], cab[2]),
        passenger: v3(-0.038, f.floor + 1.48, last + 0.055),
        last_door: last,
        reach: [if f.code == "Ke" { -0.35 } else { -0.42 }, (back - cab[2] - 0.07).clamp(0., 0.3)],
    };
    ((line.code.clone(), dir as i64), Route { course, body })
}
static ROUTES: LazyLock<HashMap<(String, i64), Route>> = LazyLock::new(|| read("lines").unwrap().iter().map(route).collect());
fn route_of(v: &Value) -> &'static Route {
    &ROUTES[&(text(&v["code"]), num(&v["dir"]) as i64)]
}

/// The same made-up heights as in world.mjs.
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
    fn roof(&self, x: f64, z: f64) -> f64 {
        if (x % 90.).abs() < 20. && (z % 70.).abs() < 25. { 38. } else { f64::NEG_INFINITY }
    }
}

/// Collects differences instead of stopping at the first.
#[derive(Default)]
struct Check {
    total: usize,
    bad: usize,
    by: HashMap<String, (usize, f64, String)>,
}
impl Check {
    fn same(&mut self, what: &str, at: impl Fn() -> String, got: &[f64], want: &[f64]) {
        self.total += got.len().max(want.len());
        if got.len() != want.len() {
            self.bad += 1;
            self.by.entry(what.into()).or_insert((0, f64::INFINITY, format!("{}: {got:?} {want:?}", at()))).0 += 1;
            return;
        }
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            // Signed zeros draw the same.
            if g != w && !(g.is_nan() && w.is_nan()) {
                self.bad += 1;
                let e = self.by.entry(what.into()).or_insert((0, 0., String::new()));
                e.0 += 1;
                let d = (g - w).abs();
                if d > e.1 || d.is_nan() || e.2.is_empty() {
                    *e = (e.0, d, format!("{} [{i}] {g} {w}", at()));
                }
            }
        }
    }
    fn finish(self, name: &str) {
        println!("{name}: {} numbers, {} differ", self.total, self.bad);
        for (k, v) in &self.by {
            println!("  {k}: {} up to {:e}; {}", v.0, v.1, v.2);
        }
        assert!(self.total > 0 && self.bad == 0, "{name} differs from the web");
    }
}
fn c3(c: Color) -> [f64; 3] {
    [c.r, c.g, c.b]
}
fn p3(p: Vector3) -> [f64; 3] {
    [p.x, p.y, p.z]
}
fn pose(p: &Pose) -> Vec<f64> {
    let r = p.rotation;
    [&p3(p.position)[..], &[r.x, r.y, r.z, r.w]].concat()
}
fn spot(s: &Spot) -> Vec<f64> {
    [&c3(s.color)[..], &[s.intensity], &p3(s.position), &p3(s.target), &[s.distance, s.angle]].concat()
}
fn point(p: &Point) -> Vec<f64> {
    [&c3(p.color)[..], &[p.intensity], &p3(p.position)].concat()
}
fn v4(v: Vector4) -> [f64; 4] {
    [v.x, v.y, v.z, v.w]
}

#[test]
fn eye_and_light() {
    let Some(rows) = read("world") else { return };
    let mut check = Check::default();
    let mut seen = String::new();
    let mut state: Option<(View, WeatherEffects)> = None;
    for (n, r) in rows.iter().enumerate() {
        let Route { course: c, body } = route_of(r);
        let key = format!("{}{}", r["code"], r["dir"]);
        if key != seen {
            seen = key.clone();
            let mut weather = WeatherEffects::default();
            weather.cover.plane = Vector4::new(0., 0., 0., 1.);
            state = Some((View::new(c, Mode::Cab, 16. / 9.), weather));
        }
        let (view, weather) = state.as_mut().unwrap();
        let mode = match r["mode"].as_str().unwrap() {
            "passenger" => Mode::Passenger,
            "cab" => Mode::Cab,
            "window" => Mode::Window,
            "exterior" => Mode::Exterior,
            "front" => Mode::Front,
            "drone" => Mode::Drone,
            "free" => Mode::Free,
            _ => Mode::Glide,
        };
        let incident = r["incident"].is_object().then(|| {
            let i = &r["incident"];
            let cause = match i["cause"].as_str().unwrap() {
                "overspeed" => Cause::Overspeed,
                "collision" => Cause::Collision,
                _ => Cause::Buffer,
            };
            let d = Derailment {
                cause,
                speed: num(&i["speed"]),
                limit: num(&i["limit"]),
                side: num(&i["side"]),
                elapsed: num(&i["elapsed"]),
                duration: num(&i["duration"]),
                car: num(&i["car"]),
            };
            (d, num(&r["position"]) - 3.)
        });
        let sim = Motion {
            position: num(&r["position"]),
            speed: num(&r["speed"]),
            accel: num(&r["accel"]),
            elapsed: num(&r["elapsed"]),
            stopped: num(&r["stopped"]) != 0.,
            progress: num(&r["progress"]),
            current: num(&r["current"]) as usize,
            target: num(&r["target"]) as usize,
            incident,
        };
        view.eye.aspect = num(&r["aspect"]);
        view.switch_to(c, &Land, &sim, mode);
        if num(&r["choose"]) != 0. {
            view.passenger_choice(c, &Land, &sim, body, num(&r["car"]) as usize, num(&r["sitting"]) != 0.);
        } else {
            view.car = 0;
        }
        let pair = |k: &str| row::<2>(&r[k]);
        view.zoom(c, num(&r["zoom"]));
        let [x, y] = pair("look");
        view.look(x, y);
        let [x, y] = pair("walk");
        view.walk(body, x, y);
        let [x, y] = pair("head");
        view.turn_head(x, y);
        view.move_cab(body, num(&r["move"]));
        let [x, y] = pair("mouse");
        view.follow_mouse(x, y);
        view.track_mouse(num(&r["dt"]), sim.incident.is_none());
        if let Some(flight) = mode.flight() {
            view.flight.update(c, &Land, flight, sim.position);
        }
        let seats = |car: usize, side: f64| seat(&c.line.train, car, side);
        view.locate(c, &Land, body, &sim, num(&r["shake"]) != 0., seats);
        let day = match r["day"].as_str().unwrap() {
            "day" => LightMode::Day,
            "dusk" => LightMode::Dusk,
            _ => LightMode::Night,
        };
        let lamps = Lamps { headlight: num(&r["headlight"]) != 0., foglight: num(&r["foglight"]) != 0. };
        let mut light = lights(c, &portals(c), view, &sim, lamps, body.floor, day);
        let kind = Weather::parse(r["weather"].as_str().unwrap()).unwrap();
        weather.update(&WeatherFrame { course: c, view, body, speed: sim.speed, doors: num(&r["doors"]), weather: kind, day }, &mut light);
        light.reflect_station(c, view);

        let out = &r["out"];
        let at = || format!("{n} {key} {mode:?} {day:?} {kind:?} {:?}", sim.incident.map(|i| i.0.cause));
        let mut same = |what: &str, got: &[f64], want: &Value| {
            check.same(what, at, got, &if want.is_array() { nums(want) } else if want.is_null() { vec![] } else { vec![num(want)] })
        };
        let e = &view.eye;
        let q = e.rotation;
        same("eye", &[&p3(e.position)[..], &[q.x, q.y, q.z, q.w, e.fov, e.near, view.eye_distance, view.audibility()]].concat(), &out["eye"]);
        for (i, (a, b)) in view.coaches.iter().zip(&view.contacts).enumerate() {
            same("coach", &pose(a), &out["coaches"][i]);
            same("contact", &pose(b), &out["contacts"][i]);
        }
        same("ambient", &[light.ambient.intensity], &out["ambient"]);
        let s = &light.sun;
        let sun = [&c3(s.color)[..], &[s.intensity], &p3(s.position), &p3(s.target), &[s.extent, s.far, s.bias, s.radius]].concat();
        same("sun", &sun, &out["sun"]);
        same("lamp", &spot(&light.lamp), &out["lamp"]);
        same("fill", &spot(&light.fill), &out["fill"]);
        for (i, d) in light.dots.iter().enumerate() {
            same("dot", &point(d), &out["dots"][i]);
        }
        same("bounce", &point(&light.bounce), &out["bounce"]);
        same("fog", &[&c3(light.fog.color)[..], &[light.fog.density]].concat(), &out["fog"]);
        same("backdrop", &[light.backdrop_intensity], &out["backdropIntensity"]);
        same("reflection", &[light.reflection_intensity], &out["reflectionIntensity"]);
        same("yaw", &[light.reflection_yaw], &out["reflectionYaw"]);
        same("exposure", &[light.exposure], &out["exposure"]);
        same("daylight", &[light.daylight], &out["daylight"]);
        same("ground", &weather.ground, &out["ground"]);
        let clouds = weather.clouds.map(|w| [&c3(w.horizon)[..], &[w.cover, w.texture]].concat());
        same("clouds", &clouds.unwrap_or_default(), &out["clouds"]);
        let field = weather.field.map(|f| {
            [
                &c3(f.color)[..],
                &[f64::from(f.snow), f.amount, f.speed, f.roof_y],
                &f.track,
                &f.opening,
                &f.platform,
                &f.half_coach,
                &[f.car_count as f64],
                &v4(weather.cover.deck),
                &v4(weather.cover.road),
                &v4(weather.cover.plane),
            ]
            .concat()
        });
        same("field", &field.unwrap_or_default(), &out["field"]);
        if let Some(f) = &weather.field {
            for (i, v) in f.coaches.iter().enumerate().take(f.car_count) {
                same("shelter", v, &out["shelters"][i]);
            }
        }
        let beads = weather.beads.map(|b| {
            let q = b.rotation;
            [&p3(b.position)[..], &[q.x, q.y, q.z, q.w], &b.size, &[b.amount]].concat()
        });
        same("beads", &beads.unwrap_or_default(), &out["beads"]);
        let backdrop = match light.backdrop {
            Backdrop::None => "none",
            Backdrop::Day => "day",
            Backdrop::Dark => "dark",
        };
        assert_eq!(backdrop, out["backdrop"].as_str().unwrap(), "{}", at());
        match light.reflection {
            Reflection::Probe { index, weight, yaw } => {
                same("blend", &[weight, yaw], &out["blend"]);
                same("probe", &[index as f64], &out["probe"]);
            }
            other => {
                assert!(out["blend"].is_null(), "{}", at());
                assert_eq!(out["reflection"].as_str().unwrap(), if other == Reflection::Day { "day" } else { "hall" }, "{}", at());
            }
        }
    }
    check.finish("eye and light");
}
fn seat(f: &TrainSpec, car: usize, side: f64) -> (f64, f64) {
    let s = seoul_port::train::saloon_profile::passenger_seat(f, car as f64, side);
    (s.side, s.z)
}

#[test]
fn flights() {
    let Some(rows) = read("flights") else { return };
    let mut check = Check::default();
    for r in &rows {
        let c = &route_of(r).course;
        let mode = match r["mode"].as_str().unwrap() {
            "drone" => FlightMode::Drone,
            "free" => FlightMode::Free,
            _ => FlightMode::Glide,
        };
        let start = num(&r["start"]);
        let mut f = Flight::default();
        f.reset(c, &Land, mode, start, None);
        for (i, s) in r["steps"].as_array().unwrap().iter().enumerate() {
            let held = |k: &str| f64::from(s["held"].as_array().unwrap().iter().any(|h| h == k));
            let keys = Controls {
                forward: held("forward") - held("back"),
                lateral: held("right") - held("left"),
                lift: held("up") - held("down"),
                fast: held("fast") != 0.,
            };
            let [x, y] = row::<2>(&s["look"]);
            f.look(mode, x, y);
            f.zoom(num(&s["zoom"]));
            f.advance(&Land, mode, num(&s["dt"]), keys);
            f.update(c, &Land, mode, start + i as f64);
            let q = f.rotation(mode);
            let g = &f.glide;
            let got = [
                &p3(f.position)[..],
                &[q.x, q.y, q.z, q.w, f.distance, f64::from(f.sky), g.speed, g.height, g.boost, f64::from(g.boosting)],
            ]
            .concat();
            check.same(&format!("{mode:?}"), || format!("{} {i}", r["code"]), &got, &nums(&s["out"]));
        }
    }
    check.finish("flights");
}

#[test]
fn exteriors() {
    let Some(rows) = read("exteriors") else { return };
    let mut check = Check::default();
    for r in &rows {
        let [front, face, turn, tilt, small] = row(&r["input"]);
        let e = exterior(&route_of(r).course, front, face, turn, tilt, small);
        check.same("exterior", || format!("{} {front}", r["code"]), &[e.d, e.x, e.height], &nums(&r["out"]));
    }
    check.finish("exteriors");
}

#[test]
fn covers() {
    let Some(rows) = read("covers") else { return };
    let mut check = Check::default();
    for r in &rows {
        let c = &route_of(r).course;
        for o in r["openings"].as_array().unwrap() {
            let [d, a, b] = row(o);
            check.same("opening", || format!("{} {d}", r["code"]), &weather_opening(c, d), &[a, b]);
        }
        let mut cover = Cover { plane: Vector4::new(0., 0., 0., 1.), ..Cover::default() };
        for o in r["decks"].as_array().unwrap() {
            let want = nums(o);
            let p = c.frame(want[0]);
            bridge_cover(c, want[0], p.y, p.pitch, &mut cover);
            let got = [v4(cover.deck), v4(cover.road), v4(cover.plane)].concat();
            check.same("deck", || format!("{} {}", r["code"], want[0]), &got, &want[1..]);
        }
    }
    check.finish("covers");
}

#[test]
fn resolution() {
    let Some(rows) = read("resolution") else { return };
    let mut check = Check::default();
    let mut policy = ResolutionPolicy::new();
    let mut want = rows.iter().map(row::<4>).peekable();
    // The same frame times as in world.mjs.
    let (mut state, mut now) = (5i32, 0.);
    let mut random = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state as u32 as f64 / 4294967296.
    };
    for i in 0..60000 {
        let base = [16.7, 24., 34., 45., 9.][i / 700 % 5];
        now += if random() < 0.001 { 400. } else { base * (0.8 + 0.4 * random()) };
        let changed = policy.sample(now);
        if changed || i % 97 == 0 {
            check.same("resolution", || i.to_string(), &[i as f64, now, f64::from(changed), policy.scale], &want.next().unwrap());
        }
    }
    assert!(want.next().is_none());
    check.finish("resolution");
}

#[test]
fn starts() {
    let Some(rows) = read("starts") else { return };
    let mut check = Check::default();
    for r in &rows {
        let light = match r["light"].as_str().unwrap() {
            "day" => Some(LightMode::Day),
            "dusk" => Some(LightMode::Dusk),
            "night" => Some(LightMode::Night),
            _ => None,
        };
        let p = Preferences { time: text(&r["time"]), light, ..Preferences::default() };
        let got = environmental_start(&p, num(&r["elapsed"]), num(&r["now"]), maybe(&r["service"]));
        check.same("start", || r.to_string(), &[got], &[num(&r["out"])]);
    }
    check.finish("starts");
}

#[test]
fn streams() {
    let Some(rows) = read("streams") else { return };
    let mut check = Check::default();
    for r in &rows {
        let c = &route_of(r).course;
        let mut stream = Stream::default();
        for (i, s) in r["steps"].as_array().unwrap().iter().enumerate() {
            if num(&s["refresh"]) != 0. {
                stream.refresh();
            }
            let change = stream.update(c, num(&s["at"]), num(&s["flying"]) != 0.).unwrap_or_default();
            // The web lists them in the order of its maps.
            let sorted = |list: Vec<f64>| {
                let mut list = list;
                list.sort_by(f64::total_cmp);
                list
            };
            let whole = |list: &[i64]| list.iter().map(|&i| i as f64).collect();
            let index = |list: &[usize]| list.iter().map(|&i| i as f64).collect();
            for (what, got) in [
                ("dropped", whole(&change.drop_sections)),
                ("added", whole(&change.add_sections)),
                ("gone", index(&change.drop_stations)),
                ("made", index(&change.add_stations)),
                ("extent", stream.extent().to_vec()),
            ] {
                check.same(what, || format!("{}{} {i}", r["code"], r["dir"]), &sorted(got), &sorted(nums(&s[what])));
            }
        }
    }
    check.finish("streams");
    let c = &ROUTES[&("K3".into(), 1)].course;
    let mut stream = Stream::default();
    let first = stream.update(c, 5000., false).unwrap().add_stations;
    assert!(!first.is_empty() && stream.update(c, 5010., false).is_none());
    assert_eq!(stream.rebuild_stations(), first);
    let again = stream.update(c, 5010., false).unwrap();
    assert_eq!(again.add_stations, first);
    assert!(again.add_sections.is_empty());
}
