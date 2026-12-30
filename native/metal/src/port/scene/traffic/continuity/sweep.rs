//! Opt-in route sweep. Runs one CPU course at a time and never creates a
//! 3D world. A missing sample is a coverage gap, not a clean observation.
use super::*;
use crate::scene::{
    turnout::{crossing_turnouts, line_forks, turnouts},
    uline_depot::depot_ends,
    way::depot_lead,
};
use crate::seoul::{branches::branch_options, turnouts::turnouts_between};
use std::collections::BTreeMap;
use crate::seoul::service::{Run, Runs};

const MORNING: f64 = 8. * 3600.;
const TUESDAY: f64 = MONDAY + 86400.;

#[derive(Default)]
struct Sites(BTreeMap<i64, Site>);
struct Site {
    d: f64,
    tags: BTreeSet<&'static str>,
    cuts: [Option<(String, f64)>; 2],
}
impl Sites {
    fn add(&mut self, d: f64, tag: &'static str) -> &mut Site {
        // Both roads can describe the same tip. Keep all its reasons.
        let site = self.0.entry((d * 100.).round() as i64).or_insert_with(|| Site {
            d,
            tags: BTreeSet::new(),
            cuts: [None, None],
        });
        site.tags.insert(tag);
        site
    }
    fn railway(c: &Course, net: &Network) -> Self {
        let mut sites = Self::default();
        for d in [0., c.length] {
            sites.add(d, if c.closed_circuit() { "lap" } else { "end" });
        }
        for t in turnouts(c) {
            sites.add(t.start, "switch");
        }
        for t in crossing_turnouts(c) {
            sites.add(t.start, "cross");
        }
        for t in line_forks(c) {
            sites.add(t.start, "fork");
        }
        // Includes running-rail crossings outside station turnouts.
        // No terrain tiles are built. Keep this limitation in every log.
        for t in turnouts_between(c, 0., c.length) {
            sites.add(t.toe, "blade");
        }
        for s in c.stations.iter() {
            for junction in branch_options(net, &c.line.code, &s.stop.name, c.dir) {
                if let Some(p) = c.stations.iter().find(|st| st.stop.name == junction.junction) {
                    sites.add(p.d, "branch");
                }
            }
        }
        for d in depot_ends(c) {
            sites.add(d, "depot");
        }
        if c.line.code == "K9" && c.dir > 0. {
            let mut was = false;
            for i in 0..=1000 {
                let d = f64::from(i);
                let on = depot_lead(c, d).is_some();
                if was != on {
                    sites.add(d, "depot");
                }
                was = on;
            }
        }
        sites
    }
    fn add_cuts(&mut self, trains: &[SignalTrain], reverse: bool) {
        for train in trains {
            let Some(last) = train.calls.last() else { continue };
            let time = last.arr.max(last.dep);
            let tag = if train.onward {
                "handover"
            } else if last.arr == 0. || last.dep != 0. {
                "projection"
            } else {
                "last"
            };
            let entry = &mut self.add(last.station, tag).cuts[usize::from(reverse)];
            if entry.as_ref().is_none_or(|(_, old)| (time - MORNING).abs() < (*old - MORNING).abs()) {
                *entry = Some((train.number.clone(), time));
            }
        }
    }
}

/// The crossing of a specific physical marker according to adjacent raw
/// service rows. This chooses a time only. All poses come from Traffic.
fn crossing(c: &Course, train: &SignalTrain, d: f64) -> Option<f64> {
    let dir = if train.reverse { -1. } else { 1. };
    let i = train.calls.partition_point(|q| (q.station - d) * dir < 0.);
    let b = train.calls.get(i)?;
    if b.station == d {
        return Some(if b.arr > 0. { b.arr } else { b.dep });
    }
    let a = train.calls.get(i.checked_sub(1)?)?;
    let lo = a.dep.max(a.arr);
    let hi = if b.arr > 0. { b.arr } else { b.dep };
    if hi <= lo || (b.station - a.station) * dir <= 0. {
        return None;
    }
    let left = c.on_the_way(a.station, train.reverse);
    let right = c.on_the_way(b.station, train.reverse);
    if (right - left) * dir <= 0. {
        return None;
    }
    Some(lo + (hi - lo) * ((d - left) / (right - left)).clamp(0., 1.))
}

#[derive(Default)]
struct Audit {
    front: Counts,
    rear: Counts,
    // The counters above retain the original service-number comparison.
    handed: usize,
    verified_views: BTreeSet<(bool, bool)>,
    unaccounted: usize,
    physical_failures: BTreeSet<usize>,
    candidates: usize,
    skipped: usize,
    overlap: usize,
    spanning: usize,
    split: usize,
    car_spacing: usize,
    ends: usize,
    projected: usize,
    switched: usize,
    runs: BTreeSet<String>,
}

/// Capture proof from the very same two frames as the number comparison.
/// Absence of any one field keeps this an unexplained loss.
struct Transfer<'a> {
    from: &'a Run,
    to: &'a Run,
    stop: usize,
    active: [usize; 2],
    successor: Option<Body>,
}

impl<'a> Transfer<'a> {
    fn at(c: &Course, net: &Network, runs: &'a Runs, site: &Site, target: &str, reverse: bool, pass: f64) -> Option<Self> {
        if c.line.code != "K2" || !site.tags.contains("handover") || c.nearest(site.d).stop.code != "211" {
            return None;
        }
        let stop = net.iter().find(|line| line.code == "K2")?.stops.iter().position(|s| s.code == "211")?;
        let direction = if reverse { -c.dir } else { c.dir };
        let mut source = runs.iter().filter(|r| r.key == "K2" && r.dir == direction && r.number == target);
        let from = source.next()?;
        let next = from.next.as_ref()?;
        let mut successors = runs.iter().filter(|r| r.key == from.key && r.dir == direction && &r.number == next);
        let to = successors.next()?;
        if source.next().is_some() || successors.next().is_some() || to.calls.first()?.dep != pass {
            return None;
        }
        Some(Self { from, to, stop, active: [0; 2], successor: None })
    }

    fn observe(&mut self, traffic: &Traffic, d: f64, reverse: bool, tick: i32) {
        if !matches!(tick, -1 | 0) { return; }
        let which = usize::from(tick == 0);
        let expected = if tick == 0 { &self.to.number } else { &self.from.number };
        let involved = |n: &str| n == self.from.number || n == self.to.number;
        let mut active = traffic.scene_runs().filter(|(number, back, ..)| *back == reverse && number.is_some_and(|n| involved(n)));
        let Some((Some(current), ..)) = active.next() else { return };
        if current != expected.as_str() || active.next().is_some() { return; }
        // Confirm the actual selected slot as well as the timetable row.
        let shown = if reverse {
            traffic.visible_other.and_then(|i| traffic.timetable.as_ref()?[i % 2].against.get(i / 2))
                .is_some_and(|t| t.number == *expected && traffic.other.updated && !traffic.other.cars.is_empty())
        } else {
            let mut cars = traffic.same.iter().filter_map(|(id, s)| {
                let row = traffic.free_train(*id)?;
                (involved(&row.number) && s.updated && !s.cars.is_empty()).then_some(&row.number)
            });
            cars.next() == Some(expected) && cars.next().is_none()
        };
        if !shown { return; }
        self.active[which] = 1;
        if tick == 0 {
            self.successor = Body::sample(traffic, d, reverse, expected);
        }
    }

    fn verified(&self, pass: f64, old: &Body) -> bool {
        self.successor.as_ref().is_some_and(|new| seongsu_continuation(self.from, self.to, self.stop, pass, old, new, self.active))
    }
}

impl Audit {
    fn layout(&mut self, c: &Course, site: &Site, s: &Body, reverse: bool) {
        let half = c.half_train - 0.5 * c.length_of_car;
        if (s.at - site.d).abs() > half {
            return;
        }
        // The centre of each car must follow its own part of the route.
        // Count complete formations spanning the toe separately from a
        // partial train. End cars can be in different tunnels.
        let (Some(first), Some(last)) = (s.cars.first(), s.cars.last()) else { return };
        if first.car != 0 || last.car + 1 != c.line.train.count as usize {
            return;
        }
        self.spanning += 1;
        let mut gap = false;
        let mut spread = false;
        let mut offsets = vec![];
        for p in &s.cars {
            let d = if reverse {
                s.at - c.half_train + c.length_of_car * (p.car as f64 + 0.5)
            } else {
                c.car(s.at, p.car as f64)
            };
            let f = c.frame(if c.closed_circuit() { d.rem_euclid(c.length) } else { d });
            offsets.push(((p.position[2] - f.z) * f.dx - (p.position[0] - f.x) * f.dz) * c.layout_sign(d));
        }
        for w in s.cars.windows(2) {
            if w[1].car != w[0].car + 1 {
                continue;
            }
            let chord = separation(w[0].position, w[1].position);
            if (chord - c.length_of_car).abs() > 0.75 {
                gap = true;
            }
        }
        if let (Some(a), Some(b)) = (offsets.first(), offsets.last()) {
            spread = (a - b).abs() > 0.5;
        }
        self.split += usize::from(spread);
        self.car_spacing += usize::from(gap);
    }

    fn pairs(&mut self, c: &Course, site: &Site, index: usize, d: f64, side: f64, reverse: bool, now: f64, frames: &[Option<Body>], target: &str, cut: bool, transfer: Option<&Transfer<'_>>) {
        let eye = Eye::on(c, d, side);
        let label = format!("{:.2}:{:?}", site.d, site.tags);
        let mut any = false;
        for (i, pair) in frames.windows(2).enumerate() {
            let Some(old) = &pair[0] else { continue };
            if old.id != target {
                self.overlap += 1;
                continue;
            }
            let row = if side > 0. { &mut self.front } else { &mut self.rear };
            let pairs = row.pairs;
            let loss = row.loss;
            let jumps = row.jump;
            let lost_cars = row.missing_cars;
            compare(
                row,
                c,
                &eye,
                index,
                &label,
                now + (i as f64 - 2.) * DT,
                old,
                pair[1].as_ref(),
                reverse,
                cut && (i == 1 || i == 2),
            );
            if row.pairs == pairs {
                continue;
            }
            if row.jump > jumps {
                self.physical_failures.insert(index);
            }
            if row.loss > loss {
                let proof = transfer.filter(|proof| {
                    cut && i == 1 && row.jump == jumps && proof.verified(now, old)
                });
                if let Some(proof) = proof {
                    self.handed += 1;
                    self.verified_views.insert((reverse, side > 0.));
                    eprintln!("VANISH_TRANSFER line={} dir={} reverse={reverse} side={side} station={} time={now:.1} old={} new={} raw_loss=1 near_lost={} confirmed=1 checked_cars=10 active={:?}",
                        c.line.code, c.dir, c.nearest(site.d).stop.name, old.id, proof.to.number, row.missing_cars - lost_cars, proof.active);
                } else {
                    self.unaccounted += 1;
                    self.physical_failures.insert(index);
                }
                if cut && (site.tags.contains("projection") || site.tags.contains("handover")) {
                    self.projected += 1;
                } else if cut {
                    self.ends += 1;
                } else if pair[1].as_ref().is_some_and(|p| p.id != old.id) {
                    self.switched += 1;
                }
            }
            any = true;
            self.runs.insert(old.id.clone());
            self.layout(c, site, old, reverse);
        }
        self.candidates += 1;
        self.skipped += usize::from(!any);
    }
}

fn camera(c: &Course, at: f64, side: f64) -> Option<f64> {
    let d = at - side * (2. * c.half_train + 32.);
    if c.closed_circuit() {
        return Some(d.rem_euclid(c.length));
    }
    (0. ..=c.length).contains(&d).then_some(d)
}

fn scheduled(c: &Course, net: &Network, plan: &Journey, origin: usize, sites: &mut Sites, report: &mut Audit) {
    let table = free_timetable(plan, c, net, read).expect("route with timetable");
    let runs = read_runs(&read(&runs_file(&c.line.code, 0.)).unwrap(), &c.line.code).unwrap();
    let rows = [false, true].map(|rev| free_trains(&runs, &c.line, c.dir, origin, &c.track, rev));
    for (i, list) in rows.iter().enumerate() {
        sites.add_cuts(list, i == 1);
    }
    let mut traffic = Traffic::new(c, 0., 0., Some(table));
    for (index, site) in sites.0.values().enumerate() {
        for (i, list) in rows.iter().enumerate() {
            let reverse = i == 1;
            let pass = list
                .iter()
                .filter_map(|t| Some((&t.number, crossing(c, t, site.d)?)))
                .min_by(|a, b| (a.1 - MORNING).abs().total_cmp(&(b.1 - MORNING).abs()));
            let cut = site.cuts[i].as_ref().map(|(n, t)| (n, *t));
            for (target, now, edge) in cut
                .map(|(name, t)| (name, t, true))
                .into_iter()
                .chain(pass.filter(|p| Some(*p) != cut).map(|(n, t)| (n, t, false)))
            {
                for side in [1., -1.] {
                    let Some(d) = camera(c, site.d, side) else { continue };
                    // Separate stationary observations, reusing only the
                    // immutable daily schedules, never the previous poses.
                    let tables = traffic.timetable.take();
                    traffic = Traffic::new(c, d, 0., tables);
                    let mut frames = vec![];
                    let mut transfer = if edge { Transfer::at(c, net, &runs, site, target, reverse, now) } else { None };
                    for tick in -2..=2 {
                        let time = MONDAY + now + f64::from(tick) * DT;
                        traffic.update(c, None, d, f64::from(tick + 2) * DT, Some(time), None);
                        frames.push(Body::sample(&traffic, d, reverse, target));
                        if let Some(proof) = &mut transfer {
                            proof.observe(&traffic, d, reverse, tick);
                        }
                    }
                    report.pairs(c, site, index, d, side, reverse, now, &frames, target, edge, transfer.as_ref());
                }
            }
        }
    }
}

/// The interval model has no same-direction service. Find one actual
/// departure from the headway data and use its own integrator solely to
/// select observation times. Recreate Traffic for each camera at that time.
fn interval(c: &Course, sites: &Sites, report: &mut Audit) {
    let Some(first) = headways::departures(&c.line.code, 0, false, MORNING, 15. * 3600.).first().copied() else {
        return;
    };
    // Use Tuesday: the airport maglev has no Monday service.
    let start = first.floor();
    let seed = set_out(c, 0., TUESDAY + start);
    let Some(mut projected) = seed.iter().filter(|t| t.at == c.length).min_by(|a, b| a.dwell.total_cmp(&b.dwell)).copied() else {
        return;
    };
    let target = format!("#{}", projected.id);
    let mut elapsed = 0_f64;
    for (index, site) in sites.0.values().enumerate().rev() {
        while projected.at > site.d && projected.target.is_some() && elapsed < 3. * 3600. {
            projected.step(c, 0.2);
            elapsed += 0.2;
        }
        if (projected.at - site.d).abs() > 10. {
            continue;
        }
        let sec = elapsed.max(2. * DT);
        for side in [1., -1.] {
            let Some(d) = camera(c, site.d, side) else { continue };
            let mut scene = Traffic::new(c, 0., 0., None);
            scene.update(c, None, 0., 0., Some(TUESDAY + start), None);
            let mut frames = vec![];
            for tick in -2..=2 {
                let t = sec + f64::from(tick) * DT;
                scene.update(c, None, d, t, Some(TUESDAY + start + t), None);
                frames.push(Body::sample(&scene, d, true, &target));
            }
            report.pairs(c, site, index, d, side, true, start + sec, &frames, &target, false, None);
        }
    }
}

fn run_group(group: &[&str]) {
    let db = Database::read(&read("seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    assert_eq!(net.len(), 38);
    let start = std::time::Instant::now();
    let (mut tested, mut pairs, mut failures, mut loss, mut jump, mut cut) = (0, 0, 0, 0, 0, 0);
    let (mut handed, mut unexplained, mut physical) = (0, 0, 0);
    let mut views = BTreeSet::new();
    for key in group {
        let line = net.iter().find(|l| l.code == *key).unwrap();
        for dir in [1., -1.] {
            let origin = if dir > 0. || *key == "K2" { 0 } else { line.stops.len() - 1 };
            let (plan, c) = departure_course(&db, key, origin, dir, None, None);
            let mut sites = Sites::railway(&c, &net);
            let mut report = Audit::default();
            if available(key) {
                scheduled(&c, &net, &plan, origin, &mut sites, &mut report);
            } else {
                interval(&c, &sites, &mut report);
            }
            let mut tags = BTreeMap::new();
            for (index, site) in sites.0.values().enumerate() {
                let sampled = report.front.tested.contains(&index) || report.rear.tested.contains(&index);
                let lost = report.front.failed.contains(&index) || report.rear.failed.contains(&index);
                if !sampled {
                    let st = c.nearest(site.d);
                    eprintln!(
                        "VANISH_UNSEEN line={key} dir={dir} d={:.2} tags={:?} station={} outside={} tube={} block={} camera_forward={} camera_back={}",
                        site.d, site.tags, st.stop.name, !(0. ..=c.length).contains(&site.d),
                        c.tunnel(site.d) && is_tube(&c, site.d), shared_route(&c, site.d, c.half_train + 96.),
                        camera(&c, site.d, 1.).is_some(), camera(&c, site.d, -1.).is_some()
                    );
                }
                for tag in &site.tags {
                    let part = tags.entry(*tag).or_insert([0_usize; 3]);
                    part[0] += 1;
                    part[1] += usize::from(sampled);
                    part[2] += usize::from(lost);
                }
            }
            let all = report.front.tested.union(&report.rear.tested).count();
            let bad = report.front.failed.union(&report.rear.failed).count();
            report.front.summary(&c, "front", sites.0.len());
            report.rear.summary(&c, "rear", sites.0.len());
            eprintln!(
                "VANISH_COVERAGE line={key} dir={dir} sites={} tested={all} failed={bad} runs={} candidates={} skipped={} other_in_slot={} spanning={} offset_change={} spacing_check={} terminal={} projected={} nearest_change={} tags_all_seen_failed={tags:?} terrain_tiles=no elapsed={:.2}s",
                sites.0.len(),
                report.runs.len(),
                report.candidates,
                report.skipped,
                report.overlap,
                report.spanning,
                report.split,
                report.car_spacing,
                report.ends,
                report.projected,
                report.switched,
                start.elapsed().as_secs_f64()
            );
            tested += all;
            failures += bad;
            handed += report.handed;
            for &(reverse, front) in &report.verified_views {
                views.insert((dir > 0., reverse, front));
            }
            unexplained += report.unaccounted;
            physical += report.physical_failures.len();
            for v in [&report.front, &report.rear] {
                pairs += v.pairs;
                loss += v.loss;
                jump += v.jump;
                cut += v.cut;
            }
        }
    }
    eprintln!(
        "VANISH_TOTAL kind=metro routes={} directions={} tested={tested} failed={failures} pairs={pairs} loss={loss} jump={jump} cut={cut} box=na elapsed={:.2}s",
        group.len(),
        2 * group.len(),
        start.elapsed().as_secs_f64()
    );
    eprintln!("VANISH_CLASSIFIED routes={} directions={} raw_failed={failures} raw_loss={loss} confirmed={handed} unexplained={unexplained} physical_failed={physical} jump={jump}", group.len(), 2 * group.len());
    assert!(pairs > 0, "no scene samples for {group:?}");
    assert_eq!(loss, handed + unexplained, "unclassified service number change");
    if group.contains(&"K2") {
        for down in [false, true] {
            for reverse in [false, true] {
                for front in [false, true] {
                    assert!(views.contains(&(down, reverse, front)), "no verified Seongsu transfer down={down} reverse={reverse} front={front}");
                }
            }
        }
    }
    assert_eq!((unexplained, jump, physical), (0, 0, 0), "nearby trains disappeared or jumped in {group:?}");
}

// Individual groups can be run successively by the official runner. Never
// use the absence of a failed test as a substitute for the coverage count.
#[test]
fn metro_01_gyeongui() {
    run_group(&["Kc"]);
}
#[test]
fn metro_02_line_one() {
    run_group(&["K1", "K1S", "K1D", "K1G"]);
}
#[test]
fn metro_03_circle() {
    run_group(&["K2", "K2S", "K2D"]);
}
#[test]
fn metro_04_numbered() {
    run_group(&["K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "K9X"]);
}
#[test]
fn metro_05_suburban() {
    run_group(&["Ka", "Kb", "KcS", "KcN", "Kd", "Ke", "Kf", "KfG"]);
}
#[test]
fn metro_06_regional() {
    run_group(&["Kg", "Kh", "Ki", "Kl", "Kn", "Ko", "KoS"]);
}
#[test]
fn metro_07_intervals() {
    run_group(&["KcD", "Kj", "KjD", "Kk", "Km", "Kp"]);
}
