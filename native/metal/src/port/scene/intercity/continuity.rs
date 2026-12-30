//! Headless continuity probes for the intercity scene. Follow a real service through the
//! junction with all the other trains present. These are placement samples, before any
//! renderer, section or bounding-box culling.
use super::*;
use crate::seoul::intercity_schedule::tests::{plan, state};
use crate::seoul::network::{Database, departure};

const DT: f64 = 0.1;
const MONDAY: f64 = 1_798_383_600.; // 2026-12-28, 00:00 KST.

#[derive(Default)]
struct Counts {
    pairs: usize,
    cars: usize,
    loss: usize,
    jump: usize,
    cut: usize,
    hidden: usize,
    far_loss: usize,
}

#[derive(Clone, Copy)]
enum Group {
    Main,
    Link,
    Itx,
    Fast,
    Through,
}

impl Group {
    fn accepts(self, path: &Path, roads: &Roads) -> bool {
        match self {
            Self::Main => !path.via_gm,
            Self::Link => path.via_gm,
            Self::Itx => path.kind == IntercityKind::Cheongchun,
            Self::Fast => path.kind != IntercityKind::Cheongchun,
            Self::Through => !roads.calls_at_dongtan(path),
        }
    }
}

struct Site {
    label: &'static str,
    at: f64,
    group: Group,
}

fn sites(c: &Course) -> Vec<Site> {
    use Group::*;
    let mut out = vec![];
    let mut add = |label: &'static str, at: f64, group: Group| out.push(Site { label, at, group });
    let stop = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
    let along = |name: &str, delta: f64| stop(name) + c.dir * delta;
    match c.line.code.as_str() {
        "K1" | "K1D" | "K1S" => {
            add("구로-구내", stop("구로"), Main);
            if let Some(j) = guro_bounds(c) {
                add("구로-갈림", if c.dir > 0. { j.a } else { j.b }, Main);
                add("구로-고가", if c.dir > 0. { j.b } else { j.a }, Main);
            }
            if c.line.code != "K1" {
                add("금천구청-분기", along("금천구청", 400.), Link);
                add("금천구청-굴입구", along("금천구청", 844.), Link);
                add("수원-건넘선", along("수원", -760.), Main);
                add("병점-분기", along("병점", 350.), Main);
            }
            if c.line.code == "K1S" {
                add("두정-고가", along("두정", 650.), Main);
                add("천안-분리", along("천안", -600.), Main);
            }
        }
        "K1G" => add("광명-북쪽", gwangmyeong(c).unwrap() - c.dir * 400., Link),
        "Kc" => {
            add("용산-이촌", city(c).unwrap() * c.dir, Itx);
            add("청량리-북쪽", jungang(c).unwrap().west * c.dir, Fast);
            add("중랑-경춘분기", chuncheon(c).unwrap() * c.dir, Itx);
        }
        "Kf" => add("중랑-중앙분기", jungang(c).unwrap().east * c.dir, Fast),
        "KfG" => add("망우-직결", jungang(c).unwrap().west * c.dir, Itx),
        "Kh" => {
            let limits = jungang(c).unwrap();
            add("판교-합류", limits.west * c.dir, Fast);
            add("부발-갈림", limits.east * c.dir, Fast);
        }
        "KoS" => {
            let limits = suseo(c).unwrap();
            add("수서-합류", limits.west * c.dir, Fast);
            add("성남-본선", stop("성남"), Fast);
            add("구성-본선", stop("구성"), Fast);
            add("동탄-분리", limits.east * c.dir, Through);
        }
        _ => unreachable!(),
    }
    out
}

// Find a scheduled crossing using the same dwell and acceleration as the scene.
// Only the choice of the sample time uses this search. We never inject a pose.
fn crossing(path: &Path, target: f64) -> Option<f64> {
    let mut lo = path.calls.first()?.time - 80.;
    let mut hi = path.calls.last()?.time + 80.;
    let signed = |t| intercity_position(&path.calls, path.forward, t).map(|x| (x - target) * path.forward);
    if signed(lo)? > 0. || signed(hi)? < 0. {
        return None;
    }
    for _ in 0..24 {
        let t = (lo + hi) * 0.5;
        if signed(t)? < 0. { lo = t } else { hi = t }
    }
    Some((hi * 10.).round() / 10.)
}

fn planned(path: &Path, t: f64) -> Option<f64> {
    let clock = clock_of(Some(Some(0.)), t);
    position_on_day(&path.calls, path.forward, path.days, clock)
}

fn speed(path: &Path, t: f64) -> f64 {
    // Independent longitudinal estimate. The displacement being tested is never
    // used to raise its own limit.
    let Some(at) = planned(path, t) else { return 0. };
    let a = planned(path, t - DT);
    let b = planned(path, t + DT);
    ((b.unwrap_or(at) - a.unwrap_or(at)) / if a.is_some() && b.is_some() { 2. * DT } else { DT }).abs()
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    js::hypot(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

fn in_front(eye: &Frame, p: [f64; 3], reach: f64) -> bool {
    let (x, z) = (p[0] - eye.x, p[2] - eye.z);
    let ahead = x * eye.dx + z * eye.dz;
    let range = distance([eye.x, eye.y + 3.1, eye.z], p);
    range <= reach && ahead > range * 30_f64.to_radians().cos()
}

// Do not treat a missing axis as proof of occlusion. Only an actual wall, or the
// measured portal of the Siheung link, explains a hidden car in this probe.
fn cause(c: &Course, roads: &Roads, path: &Path, t: f64, car: usize) -> &'static str {
    let Some(center) = planned(path, t) else { return "timetable" };
    let pitch = path.kind.lengths();
    let offset = (pitch.iter().sum::<f64>() - pitch[car]) / 2. - pitch[..car].iter().sum::<f64>();
    let d = center + path.forward * offset;
    let road = usize::from(path.forward * c.dir < 0.);
    if path.via_gm && let Some((trunk, at)) = past_branch(c, d, road)
        && let Some(link) = branch(trunk) && at >= link.ends[road][1]
    {
        return "portal";
    }
    if roads.axis(c, path, d).is_some_and(|x| roads.walled_off(c, d, x)) {
        return "wall";
    }
    let half = pitch.iter().sum::<f64>() / 2.;
    if roads.corridor(c, path).is_some_and(|(a, b)| center - half < a || center + half > b)
        || roads.axis(c, path, d).is_none()
    {
        return "projection";
    }
    "placement"
}

fn watch(c: &Course, traffic: &mut IntercityTraffic, site: &Site, index: usize, time: f64) -> Counts {
    let id = TrainId::Road(index);
    let journey = plan(c, None);
    let player = (site.at - c.half_train - 75.).clamp(0., c.length);
    let eye = c.frame(c.shift(player, c.half_train - 1.5));
    let mut counts = Counts::default();
    let mut last = Vec::<CarPose>::new();
    let mut first_loss = true;
    let mut first_jump = true;
    let run = traffic.paths()[index].number;
    let label = format!("kind=intercity line={} dir={:+} site={} time={time:.1} run={run} player={player:.1}", c.line.code, c.dir, site.label);
    // Allow the whole set to cross the junction, even if it is the 388 m KTX.
    for tick in -140..=140 {
        let now = time + tick as f64 * DT;
        let sim = DriveState { environment_start: MONDAY * 1000., ..state(c, &journey, now, player) };
        traffic.update(&sim, &[], None);
        let path = &traffic.paths()[index];
        let current = traffic.trains().iter().find(|train| train.id == id).map_or(&[][..], |train| train.cars.as_slice());
        let mut compared = false;
        let mut loss = false;
        let mut jump = false;
        let mut cut = false;
        let mut hidden = false;
        let mut far_loss = false;
        for old in &last {
            let next = current.iter().find(|q| q.car == old.car);
            if !in_front(&eye, old.position, 120.) {
                far_loss |= next.is_none() && in_front(&eye, old.position, 300.);
                continue;
            }
            compared = true;
            counts.cars += 1;
            let why = || cause(c, &traffic.roads, path, now, old.car);
            let Some(new) = next else {
                let reason = why();
                if matches!(reason, "portal" | "wall") {
                    hidden = true;
                    continue;
                }
                loss = true;
                cut |= matches!(reason, "projection" | "timetable");
                if first_loss {
                    println!("VANISH_LOSS {label} from={:.1} to={now:.1} car={} xyz={:.2?} cause={reason} after={}",
                        now - DT, old.car, old.position, current.len());
                    first_loss = false;
                }
                continue;
            };
            let v = speed(path, now - DT).max(speed(path, now));
            let allowed = DT * v + 0.5 * 1.6 * DT * DT + 0.10;
            let step = distance(old.position, new.position);
            if !step.is_finite() || step > allowed {
                jump = true;
                if first_jump {
                    println!("VANISH_JUMP {label} from={:.1} to={now:.1} car={} xyz={:.2?} next={:.2?} speed={v:.2} moved={step:.3} max={allowed:.3}",
                        now - DT, old.car, old.position, new.position);
                    first_jump = false;
                }
            }
        }
        counts.pairs += usize::from(compared);
        counts.loss += usize::from(loss);
        counts.jump += usize::from(jump);
        counts.cut += usize::from(cut);
        counts.hidden += usize::from(hidden);
        counts.far_loss += usize::from(far_loss);
        last.clear();
        last.extend_from_slice(current);
    }
    println!("VANISH {label} pairs={} loss={} jump={} cut={} box=na hidden={} cars={} far_loss={}",
        counts.pairs, counts.loss, counts.jump, counts.cut, counts.hidden, counts.cars, counts.far_loss);
    counts
}

#[test]
fn trains_cross_mainline_junctions_without_vanishing() {
    let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let (mut sites_seen, mut pairs, mut lost, mut jumps) = (0, 0, 0, 0);
    let mut runs = std::collections::BTreeSet::new();
    for key in ["K1S", "K1", "K1D", "K1G", "Kc", "Kf", "KfG", "Kh", "KoS"] {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (journey, tracks) = departure(&data, key, start, dir, None, None);
            let c = Course::new(&journey.line, dir, &tracks);
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            for site in sites(&c) {
                let mut sampled = false;
                for forward in [-1., 1.] {
                    let candidates = traffic.paths().iter().enumerate().filter_map(|(i, path)| {
                        if path.forward != forward || path.days.0 & (1 << 1) == 0 || !site.group.accepts(path, &traffic.roads) {
                            return None;
                        }
                        Some((i, crossing(path, site.at)?))
                    });
                    let score = |t: f64| (t - 8. * 3600.).abs();
                    let Some((index, t)) = candidates.min_by(|a, b| score(a.1).total_cmp(&score(b.1))) else {
                        println!("VANISH_EMPTY line={key} dir={dir:+} site={} way={forward:+} no_schedule", site.label);
                        continue;
                    };
                    let result = watch(&c, &mut traffic, &site, index, t);
                    if result.pairs > 0 {
                        sampled = true;
                        runs.insert(traffic.paths()[index].number);
                    }
                    pairs += result.pairs;
                    lost += result.loss;
                    jumps += result.jump;
                }
                sites_seen += usize::from(sampled);
            }
        }
    }
    println!("VANISH_TOTAL kind=intercity site_directions={sites_seen} runs={} pairs={pairs} loss={lost} jump={jumps} box=na", runs.len());
    assert!(pairs > 0, "no visible intercity car pairs");
    assert_eq!((lost, jumps), (0, 0), "nearby intercity discontinuities");
}

/// Same two approaches as the front probe. The incoming set at Bubal must
/// brake *behind* the player. Its absence from a front view proves nothing.
#[test]
fn occupied_forks_keep_the_whole_waiting_train_and_let_it_leave() {
    let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    for (key, number) in [("Kf", "1671"), ("Kh", "732")] {
        let start = data.route(key).stops.len() - 1;
        let (route, tracks) = departure(&data, key, start, -1., None, None);
        let c = Course::new(&route.line, -1., &tracks);
        let journey = plan(&c, None);
        let mut traffic = IntercityTraffic::new(&c).unwrap();
        let edge = traffic.roads.jungang.unwrap().east * c.dir;
        let player = edge - c.half_train - 75.;
        let index = traffic.paths().iter().position(|p| p.number == number).unwrap();
        let id = TrainId::Road(index);
        let t = crossing(&traffic.paths()[index], edge).unwrap();
        let mut previous = None;
        let mut stopped = 0;
        for tick in -140..=140 {
            let now = t + tick as f64 * DT;
            let sim = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, now, player) };
            traffic.update(&sim, &[], None);
            if tick < -30 {
                continue;
            }
            let train = traffic.trains().iter().find(|train| train.id == id)
                .unwrap_or_else(|| panic!("{key} {number} missing at {now:.1}"));
            let (path, at) = traffic.run(id).unwrap();
            assert_eq!(train.cars.len(), path.kind.lengths().len());
            let nose = at + path.forward * path.kind.formation_length() * 0.5;
            let room = if key == "Kf" { nose - edge } else { player - c.half_train - nose };
            assert!(room >= BEFORE - 1e-6, "{key} {number} clearance {room:.3} at {now:.1}");
            if let Some(last) = previous {
                let step = (at - last) * path.forward;
                let limit = DT * speed(path, now - DT).max(speed(path, now)) + 0.108;
                assert!((0. ..=limit).contains(&step), "{key} {number} step {step:.3} at {now:.1}");
                stopped += usize::from(step == 0.);
            }
            previous = Some(at);
        }
        assert!(stopped > 0, "{key} {number} did not wait");
        // The timetable has moved on. With the branch free the first
        // movement must be from rest, not a jump to that scheduled place.
        let clear = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, t + 14.1, edge - 700.) };
        let was = traffic.fellows.iter().find(|f| f.0 == index).unwrap().1;
        let path = &traffic.paths()[index];
        let at = planned(path, t + 14.1).unwrap();
        let next = continuation::approach(&traffic.roads, &clear, path, path.kind.formation_length() / 2., at, Some(was), DT).unwrap();
        let moved = (next.at - was.at) * path.forward;
        assert!(moved > 0. && moved <= PULL * DT * DT + 1e-6, "{key} {number} release {moved:.4}");
        println!("VANISH_WAIT line={key} run={number} time={t:.1} player={player:.1} cars={} pairs=170 stopped={stopped} release={moved:.4}", path.kind.lengths().len());
    }
}
