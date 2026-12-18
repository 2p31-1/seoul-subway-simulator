//! The coach interiors, cabs and seat plans against the web modules.
//! `coach.json` holds digests written by scripts/port/coach.mjs.
use seoul_port::train::{
    cab::*, crew_window::*, fleet::*, geometry::*, gtx_interior::*, handle_layout::*, interior::passenger_space,
    light_rail_interior::*, metro_desk::{Panel, fascia}, saloon_profile::*, seated_load::*, seoul_saloon::individual_end_bay, shell::car_space,
};
use serde_json::{Map, Value, json};

fn digest(words: impl IntoIterator<Item = u32>) -> String {
    let (mut a, mut b) = (0x9747b28cu32, 0x3c6ef372u32);
    for x in words {
        a = (a ^ x).rotate_left(13).wrapping_mul(0x9e3779b1);
        b = (b ^ x).rotate_left(17).wrapping_mul(0x85ebca77).wrapping_add(1);
    }
    format!("{a:08x}{b:08x}")
}
fn bits(list: &[f64]) -> impl Iterator<Item = u32> {
    list.iter().flat_map(|x| [x.to_bits() as u32, (x.to_bits() >> 32) as u32])
}
struct Report {
    expected: Map<String, Value>,
    seen: usize,
    wrong: Vec<String>,
    dump: Option<(String, String)>,
}
impl Report {
    fn check(&mut self, id: &str, value: Value, data: impl FnOnce() -> Value) {
        if let Some((only, file)) = &self.dump
            && only == id
        {
            std::fs::write(file, data().to_string()).unwrap()
        }
        self.seen += 1;
        let want = self.expected.get(id).unwrap_or(&Value::Null);
        if *want != value {
            self.wrong.push(format!("{id}\n  web  {want}\n  rust {value}"))
        }
    }
    fn numbers(&mut self, id: &str, list: &[f64]) {
        self.check(id, json!([list.len(), digest(bits(list))]), || json!({ "list": list }))
    }
    fn mesh(&mut self, id: &str, m: &CoachMesh) {
        let parts = m.take().parts();
        let mut entry = Map::new();
        for (kind, g) in KINDS.iter().zip(&parts) {
            if g.indices.is_empty() {
                continue;
            }
            let v = &g.vertices;
            let s = &g.sphere;
            entry.insert(
                kind.to_string(),
                json!([
                    v.len(),
                    g.indices.len(),
                    digest(v.iter().flat_map(|v| v.position.map(f32::to_bits))),
                    digest(v.iter().flat_map(|v| [v.normal[0], v.normal[1], v.normal[2]].map(|n| n as i32 as u32))),
                    digest(v.iter().flat_map(|v| [v.color[0], v.color[1], v.color[2]].map(u32::from))),
                    digest(v.iter().flat_map(|v| v.finish.map(u32::from))),
                    digest(v.iter().flat_map(|v| v.slide.map(|n| n as i32 as u32))),
                    digest(v.iter().flat_map(|v| v.uv.map(f32::to_bits))),
                    digest(g.indices.iter().copied()),
                    digest(bits(&[s.center.x, s.center.y, s.center.z, s.radius])),
                ]),
            );
        }
        self.check(id, Value::Object(entry), || {
            let part = |g: &seoul_port::model::CoachGeometry| {
                let v = &g.vertices;
                json!({
                    "position": v.iter().flat_map(|v| v.position).collect::<Vec<_>>(),
                    "normal": v.iter().flat_map(|v| [v.normal[0], v.normal[1], v.normal[2]]).collect::<Vec<_>>(),
                    "color": v.iter().flat_map(|v| [v.color[0], v.color[1], v.color[2]]).collect::<Vec<_>>(),
                    "railFinish": v.iter().flat_map(|v| v.finish).collect::<Vec<_>>(),
                    "railSlide": v.iter().flat_map(|v| v.slide).collect::<Vec<_>>(),
                    "uv": v.iter().flat_map(|v| v.uv).collect::<Vec<_>>(),
                    "index": g.indices,
                })
            };
            Value::Object(KINDS.iter().zip(&parts).filter(|(_, g)| !g.indices.is_empty()).map(|(k, g)| (k.to_string(), part(g))).collect())
        });
    }
}

#[test]
fn coaches_match_the_web() {
    let mut r = Report {
        expected: serde_json::from_str(include_str!("coach.json")).unwrap(),
        seen: 0,
        wrong: vec![],
        // COACH_DUMP=<case>=<file>, to compare with `coach.mjs --dump`.
        dump: std::env::var("COACH_DUMP").ok().and_then(|s| s.split_once('=').map(|(a, b)| (a.into(), b.into()))),
    };
    let tokyo = "G M Mb H T C Y F Z N A I S E";
    let seoul = "K1 K2 K2S K2D K3 K4 K5 K6 K7 K8 K9 Ka Kb Kc Kd Ke KeX Kf Kg Kh Ki Kj Kk Kl Km Kn Ko Kp";
    let trains = tokyo.split(' ').chain(seoul.split(' ')).map(|c| (c, None)).chain([
        ("K1", Some("311047")), ("K1", Some("5111")), ("K1", Some("312014")), ("K5", Some("5001")),
    ]);
    for (code, vehicle) in trains {
        let f = &get_train_spec(code, vehicle);
        let id = vehicle.map_or(code.to_string(), |v| format!("{code}-{v}"));
        let k = code.starts_with('K');
        let g = car_space(f, true);
        for unoccupied in [false, true] {
            let m = CoachMesh::new(!unoccupied, false, false);
            driver_cab(&m, f, &g, unoccupied);
            r.mesh(&format!("cab/{id}/{unoccupied}"), &m);
        }
        for cab in [false, true] {
            for (detailed, distant, name) in [(true, false, "detailed"), (false, false, "plain"), (false, true, "distant")] {
                let m = CoachMesh::new(detailed, distant, cab && !detailed);
                passenger_space(&m, f, &car_space(f, cab), cab);
                r.mesh(&format!("saloon/{id}/{}/{name}", if cab { "cab" } else { "coach" }), &m);
            }
        }
        let mut values = vec![];
        for p in [cab_position(f), master_position(f), rotary_position(f, false), rotary_position(f, true)] {
            values.extend([p.x, p.y, p.z])
        }
        if k {
            let l = crew_limits(f);
            let w = crew_window(f, l);
            values.extend([l.front, l.cab_back, w.size, w.dc, w.left, w.right, w.fixed_width, w.single as u8 as f64, w.z, w.y]);
        }
        let plan = saloon_profile(f);
        let rail = light_rail_profile(&f.code);
        if let Some(p) = plan {
            values.extend([p.count, p.pitch, p.seat, p.priority, p.strap, p.aisle, p.border, p.stripe, p.width])
        }
        if let Some(p) = rail {
            values.extend([p.count, p.pitch, p.seat, p.strap, p.deck])
        }
        values.extend([door_monitor(f) as u8 as f64, (handle_layout(&f.code, Some(&f.number)) == HandleLayout::Twin) as u8 as f64]);
        for side in SIDES {
            for mid in [-4.6, -0.005, 0., 4.6] {
                for i in 0..7 {
                    for priority in [false, true] {
                        values.push(seat_kind(f, side, mid, i as f64, priority) as u8 as f64)
                    }
                    if plan.is_some() {
                        let s = moulded_seat(f, side, mid, i as f64, i == 2);
                        values.extend([s.z, s.pitch, s.pink as u8 as f64])
                    }
                }
            }
            for car in [0., 1., f.count - 1.] {
                let s = passenger_seat(f, car, side);
                values.extend([s.side, s.z])
            }
        }
        r.numbers(&format!("values/{id}"), &values);
        let stock = Stock { code: &f.code, number: &f.number };
        let mut riders = vec![];
        for car in [0., 3.] {
            for density in [0.1, 0.45, 0.9] {
                for count in [6., 7.] {
                    let mut seats = seat_plan(car, density, count, 6., k.then_some(stock));
                    let mut reserved = priority_plan(car, density, 3., 4., (k && code != "K3").then_some(stock));
                    let mut add = |p: Option<Person>| riders.extend(p.map_or([-1., -1.], |p| [p.style, p.height]));
                    for i in 0..count as usize * 6 + 2 {
                        add(seats.next(i % 11 != 5))
                    }
                    for _ in 0..12 {
                        add(reserved.next(true))
                    }
                    riders.extend([
                        occupied_seats(car, density, 42., Some(stock), None),
                        occupied_seats(car, density, 48., None, None),
                        seat_tier(car, density, count, 6., stock),
                    ])
                }
            }
        }
        r.numbers(&format!("riders/{id}"), &riders);
        if rail.is_some() || code == "Ko" {
            for s in SIDES {
                let m = CoachMesh::new(true, false, false);
                if rail.is_some() {
                    light_rail_door(&m, f, s, 1.25);
                    light_rail_ends(&m, f, &car_space(f, false), s > 0.)
                }
                if code == "Ko" {
                    for over in [false, true] {
                        gtx_display(&m, f, s, -0.4, over)
                    }
                    for i in 0..3 {
                        gtx_vestibule(&m, f, s, f.doors[i], i as f64)
                    }
                }
                r.mesh(&format!("door/{id}/{s}"), &m);
            }
        }
        if code == "K3" || code == "Ko" {
            for car in 0..f.count as usize {
                let m = CoachMesh::new(true, false, false);
                individual_end_bay(&m, f, &car_space(f, car > 0 && (car as f64) < f.count - 1.), car as f64);
                r.mesh(&format!("bay/{id}/{car}"), &m);
            }
        }
    }
    for brake in [false, true] {
        let m = CoachMesh::new(true, false, false);
        rotary_handle(&m, brake);
        r.mesh(&format!("handle/rotary/{brake}"), &m);
    }
    for k in [false, true] {
        for two in [false, true] {
            let m = CoachMesh::new(true, false, false);
            master_handle(&m, k, two);
            r.mesh(&format!("handle/master/{k}/{two}"), &m);
        }
    }
    let mut list = vec![];
    let mut hour = -2.;
    while hour < 27. {
        for (place, transfers) in [("", 0.), ("강남", 2.), ("청산", 0.), ("구로", 5.)] {
            list.push(seat_density(hour, place, transfers))
        }
        hour += 0.37;
    }
    for layout in [HandleLayout::Single, HandleLayout::Twin] {
        for brake in [false, true] {
            list.extend((-10..7).map(|n| handle_angle(layout, n as f64, brake)))
        }
    }
    for (code, vehicle) in [
        ("K1", None), ("K1", Some("5011")), ("K1", Some("311082")), ("K1", Some("311983")), ("K1", Some("311900")), ("Kc", Some("321914")),
        ("Kc", Some("321015")), ("Kd", None), ("Kd", Some("351928")), ("Kd", Some("351129")), ("K2", Some("2017")),
    ] {
        list.push((handle_layout(code, vehicle) == HandleLayout::Twin) as u8 as f64)
    }
    for six in [false, true] {
        for two in [false, true] {
            use Panel::*;
            for key in [Cctv, Pressure, Speed, Lamps, Consist, Map, Sheet] {
                list.extend(fascia(-0.4, 1.15, -9.8, key, 0.025, six, two)(0.07, -0.11))
            }
        }
    }
    r.numbers("common", &list);
    for w in r.wrong.iter().take(12) {
        println!("{w}")
    }
    assert!(r.wrong.is_empty(), "{} of {} cases differ:\n{}", r.wrong.len(), r.seen, r.wrong.iter().map(|w| w.lines().next().unwrap()).collect::<Vec<_>>().join(" "));
    assert_eq!(r.seen, r.expected.len());
}

/// `cargo test --release --test coach -- --ignored --nocapture`
#[test]
#[ignore = "measures time"]
fn time_to_build() {
    for code in ["K2", "K4", "Ke", "G"] {
        let f = &get_train_spec(code, None);
        let g = car_space(f, true);
        let mut times = vec![];
        let mut size = [0; 2];
        for _ in 0..30 {
            let start = std::time::Instant::now();
            let m = CoachMesh::new(true, false, false);
            passenger_space(&m, f, &g, true);
            driver_cab(&m, f, &g, false);
            let parts = m.take().parts();
            times.push(start.elapsed().as_secs_f64() * 1000.);
            size = [parts.iter().map(|p| p.vertices.len()).sum(), parts.iter().map(|p| p.indices.len()).sum()];
        }
        times.sort_by(f64::total_cmp);
        println!("{code}: {:.2} ms (median of 30), {size:?} vertices and indices", times[15]);
    }
}
