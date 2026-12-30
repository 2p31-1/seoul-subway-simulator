//! Pose continuity before camera/frustum, model or GPU culling.
//! Sample the same Traffic::update and car placements as the running game.
//! An empty Shown is not inferred from a timetable, or counted as a box cull.
use super::*;
use crate::seoul::{
    city,
    network::{Database, departure_course, seoul_network},
};
use std::collections::BTreeSet;

mod sweep;

const MONDAY: f64 = 1_798_383_600.; // 2026-12-28, midnight KST.
const DT: f64 = 0.1;
const NEAR: f64 = 120.;
const EPS: f64 = 0.10;
const MAX_ACCEL: f64 = 1.6;

fn read(file: &str) -> Option<Vec<u8>> {
    city::read(&format!("data/{file}")).ok()
}

fn separation(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

struct Eye {
    at: [f64; 3],
    along: [f64; 2],
}

impl Eye {
    fn on(c: &Course, d: f64, side: f64) -> Self {
        let p = c.frame(c.shift(d, side * (c.half_train - 1.5)));
        Self {
            at: [p.x, p.y + 3.1, p.z],
            along: [p.dx * side, p.dz * side],
        }
    }
    fn near(&self, p: [f64; 3]) -> bool {
        let distance = separation(p, self.at);
        let ahead = (p[0] - self.at[0]) * self.along[0] + (p[2] - self.at[2]) * self.along[1];
        distance <= NEAR && ahead > distance * (30_f64.to_radians()).cos()
    }
}

/// One formation as placed in the scene. Numbers are used when they are
/// present. The game can hand over a physical consist to a new number.
struct Body {
    id: String,
    at: f64,
    speed: f64,
    cars: Vec<CarPose>,
}

impl Body {
    fn sample(t: &Traffic, player: f64, reverse: bool, name: &str) -> Option<Self> {
        if reverse {
            if t.other.cars.is_empty() {
                return None;
            }
            let (id, _, at, _, interval) = t
                .scene_runs()
                .filter(|(_, back, d, _, _)| *back && ((d - player).abs() - t.distance).abs() < 0.001)
                .min_by(|a, b| ((a.3 * 3.6 - t.other.motion.speed).abs()).total_cmp(&(b.3 * 3.6 - t.other.motion.speed).abs()))?;
            let id = if interval { format!("#{:?}", t.trajectory?) } else { id?.to_owned() };
            return Some(Self {
                id,
                at,
                speed: t.other.motion.speed / 3.6,
                cars: t.other.cars.clone(),
            });
        }
        let shown = t
            .same
            .iter()
            .find_map(|(i, s)| (t.free_train(*i)?.number == name && !s.cars.is_empty()).then_some(s))?;
        let at = t.scene_runs().find(|(n, b, _, _, _)| !b && *n == Some(name))?.2;
        Some(Self {
            id: name.to_owned(),
            at,
            speed: shown.motion.speed / 3.6,
            cars: shown.cars.clone(),
        })
    }
}

#[derive(Default)]
struct Counts {
    pairs: usize,
    cars: usize,
    loss: usize,
    jump: usize,
    cut: usize,
    hidden: usize,
    missing_cars: usize,
    jumped_cars: usize,
    farther: usize,
    changed: usize,
    tested: BTreeSet<usize>,
    failed: BTreeSet<usize>,
}

/// Compare in world metres. Keep timing cuts and the modeled wall of a
/// separate bore distinct. A changed nearest-train slot is not a car ID.
fn compare(counts: &mut Counts, c: &Course, eye: &Eye, site: usize, label: &str, time: f64, before: &Body, after: Option<&Body>, reverse: bool, cut: bool) {
    let mut loss = 0;
    let mut jump = 0;
    let mut visible = 0;
    let mut hidden = false;
    let mut reason = String::new();
    let same = after.filter(|b| b.id == before.id);
    let v = before.speed.max(same.map_or(0., |b| b.speed));
    let permitted = v * DT + 0.5 * MAX_ACCEL * DT * DT + EPS;
    for car in &before.cars {
        let next = same.and_then(|b| b.cars.iter().find(|p| p.car == car.car));
        if !eye.near(car.position) {
            if next.is_none() {
                counts.farther += 1;
            }
            continue;
        }
        visible += 1;
        if let Some(p) = next {
            let travel = separation(car.position, p.position);
            if travel > permitted || !travel.is_finite() {
                jump += 1;
                if reason.is_empty() {
                    reason = format!("car={} travel={travel:.3} bound={permitted:.3}", car.car);
                }
            }
            continue;
        }
        if reverse {
            let d = same.map_or(before.at - before.speed * DT, |s| s.at) - c.half_train + c.length_of_car * (car.car as f64 + 0.5);
            let station = c.nearest(d);
            let away = station.layout.as_deref() == Some("stacked") || (d - station.d).abs().min((d - station.meets).abs()) > station.half + 3.;
            if c.tunnel(d) && is_tube(c, d) && away {
                hidden = true;
                continue;
            }
        }
        loss += 1;
        if reason.is_empty() {
            reason = format!("car={} xyz={:.2?}", car.car, car.position);
        }
    }
    if visible == 0 {
        return;
    }
    counts.pairs += 1;
    counts.cars += visible;
    counts.tested.insert(site);
    counts.hidden += usize::from(hidden);
    counts.changed += usize::from(after.is_some_and(|b| b.id != before.id));
    counts.loss += usize::from(loss != 0);
    counts.cut += usize::from(loss != 0 && cut);
    counts.jump += usize::from(jump != 0);
    counts.missing_cars += loss;
    counts.jumped_cars += jump;
    if (loss > 0 || jump > 0) && counts.failed.insert(site) && counts.failed.len() <= 8 {
        eprintln!(
            "VANISH kind=metro line={} dir={} site={} station={} at={:.2} time={time:.2} run={} reverse={reverse} loss_cars={loss} jump_cars={jump} cut={cut} replacement={:?} {reason}",
            c.line.code,
            c.dir,
            label,
            c.nearest(before.at).stop.name,
            before.at,
            before.id,
            after.map(|b| &b.id)
        );
    }
}

impl Counts {
    fn summary(&self, c: &Course, kind: &str, sites: usize) {
        eprintln!(
            "VANISH kind={kind} line={} dir={} sites={sites} sampled={} missing={} failed={} pairs={} cars={} loss={} jump={} cut={} box=na hidden={} lost_cars={} jumped_cars={} changed={} farther_cars={}",
            c.line.code,
            c.dir,
            self.tested.len(),
            sites - self.tested.len(),
            self.failed.len(),
            self.pairs,
            self.cars,
            self.loss,
            self.jump,
            self.cut,
            self.hidden,
            self.missing_cars,
            self.jumped_cars,
            self.changed,
            self.farther
        );
    }
}

/// The through express has a real next call on KcS. Its projected service
/// on Kc ends at Neunggok. The tail still occupies the common track there.
#[test]
fn neunggok_tail_must_clear_the_common_road() {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let (main, branch) = (db.route("Kc"), db.route("KcS"));
    let end = main.stops.iter().position(|s| s.code == "K321").unwrap();
    let original = read_runs(&read(&runs_file("Kc", 0.)).unwrap(), "KcS").unwrap();
    let run = original.iter().find(|r| r.key == "KcS" && r.number == "K2505").unwrap();
    let at = run.calls.iter().position(|call| call.station == end as f64).unwrap();
    let pass = run.calls[at].dep;
    assert!(run.calls[at].arr == 0. && run.calls[at + 1].arr > pass);
    let a = &main.forward[end];
    let b = &branch.forward[end];
    let shared = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let shared_metres = a[..shared].windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
    let (plan, c) = departure_course(&db, "Kc", end + 1, -1., None, None);
    assert!(shared_metres > c.half_train && a != b);
    let st = c.stations.iter().find(|s| s.stop.code == "K321").unwrap();
    let d = st.meets - 2. * c.half_train - 20.;
    let eye = Eye::on(&c, d, 1.);
    let table = free_timetable(&plan, &c, &net, read).unwrap();
    let mut traffic = Traffic::new(&c, d, 0., Some(table));
    let mut counts = Counts::default();
    let mut previous = None;
    for tick in -2..=2 {
        let now = pass + f64::from(tick) * DT;
        traffic.update(&c, None, d, f64::from(tick + 2) * DT, Some(MONDAY + now), None);
        let sample = Body::sample(&traffic, d, true, "K2505");
        let visible = traffic.other.cars.iter().filter(|p| eye.near(p.position)).count();
        eprintln!(
            "VANISH kind=K321 line=Kc dir=-1 player={d:.3} time={now:.1} shared={shared_metres:.2} id={:?} cars={} near={visible} speed={:.2} box=na",
            sample.as_ref().map(|s| &s.id),
            traffic.other.cars.len(),
            traffic.other.motion.speed / 3.6
        );
        if tick == -1 {
            assert_eq!(sample.as_ref().map(|s| s.id.as_str()), Some("K2505"));
            assert!(visible > 0, "no near car before the projected cut");
        }
        if let Some(old) = &previous {
            compare(&mut counts, &c, &eye, 0, "K321", now - DT, old, sample.as_ref(), true, tick == 0);
        }
        previous = sample;
    }
    counts.summary(&c, "K321", 1);
    assert!(counts.pairs >= 2);
    assert_eq!(
        (counts.loss, counts.jump),
        (0, 0),
        "K2505 disappeared or jumped before the rear cleared the junction"
    );
}
