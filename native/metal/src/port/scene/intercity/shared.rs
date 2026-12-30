//! A shared railway is not always occupied. Keep the static clearance checks in
//! Roads intact. On these two sections the scene can also prove that the actual
//! trains leave enough room, before committing a complete formation.
use super::*;
use crate::scene::traffic::Traffic;
use crate::scene::wayside::cross_section;

#[derive(Clone, Copy)]
pub(super) struct Section {
    ends: [f64; 2],
    measured: bool,
    sample: fn(&Roads, &Course, &Path, f64) -> Option<[f64; 2]>,
}

impl Section {
    pub(super) fn at(c: &Course, path: &Path, centre: f64, half: f64) -> Option<Self> {
        if c.line.code != "K1S" || path.via_gm || !centre.is_finite() {
            return None;
        }
        let near = |[a, b]: &[f64; 2]| *a <= centre + half + BEFORE + BRAKE && centre - half - BEFORE - BRAKE <= *b;
        if let Some(ends) = dujeong::limits(c, path).filter(near) {
            return Some(Self { ends, measured: true, sample: dujeong::point });
        }
        let ends = tangjeong::limits(c, path).filter(near)?;
        Some(Self { ends, measured: false, sample: tangjeong::point })
    }

    pub(super) fn touches(&self, centre: f64, reach: f64) -> bool {
        self.ends[0] <= centre + reach && centre - reach <= self.ends[1]
    }

    // On either side of the section, the original road must support each bogie.
    pub(super) fn point(&self, roads: &Roads, c: &Course, path: &Path, d: f64) -> Option<[f64; 2]> {
        if (self.ends[0]..=self.ends[1]).contains(&d) {
            (self.sample)(roads, c, path, d)
        } else {
            roads.axis(c, path, d).map(|x| [x, roads.level(c, path, d)])
        }
    }
}

pub(super) fn stopped(last: Fellow) -> Fellow {
    Fellow { at: last.at, least: None, late: Some(Late { v: 0., waits: true }) }
}

/// Allowed interval for the centre, in metres increasing along the guest's
/// direction. A stopped train keeps its side of each occupied interval.
struct Room {
    from: f64,
    to: f64,
    prev: Option<f64>,
    centre: f64,
    half: f64,
    initial: Vec<[f64; 2]>,
}

impl Room {
    fn new(centre: f64, prev: Option<f64>, half: f64) -> Self {
        Self { from: f64::NEG_INFINITY, to: f64::INFINITY, prev, centre, half, initial: Vec::new() }
    }
    fn reserve(&mut self, rear: f64, front: f64) {
        let before = rear - self.half - BEFORE;
        let after = front + self.half + BEFORE;
        let Some(last) = self.prev else {
            self.initial.push([before, after]);
            return;
        };
        if last > (front + rear) * 0.5 {
            self.from = self.from.max(after);
        } else {
            self.to = self.to.min(before);
        }
    }
}

// A car on the switch reserves part of a train. Aggregate all such parts
// before choosing the side on which to wait, including on the first frame.
#[derive(Default)]
struct Span(Option<[f64; 2]>);

impl Span {
    fn include(&mut self, point: f64) {
        let [start, end] = self.0.get_or_insert([point; 2]);
        *start = start.min(point);
        *end = end.max(point);
    }

    fn apply(self, room: &mut Room, c: &Course, path: &Path) {
        if let Some([lo, hi]) = self.0 {
            // 양쪽 차단점에서 실제 레일을 따라 반편성과 안전 간격만큼 물러난다.
            // 시각표 진도는 공통 축으로 관리하며 기존 축의 간격도 줄이지 않는다.
            let sign = path.forward;
            let keep = room.half + BEFORE;
            let end = |x, delta| {
                let limit = dujeong::along(c, path, sign * x, sign * delta);
                sign * dujeong::clock(c, path, limit) - delta
            };
            room.reserve(lo.min(end(lo, -keep)), hi.max(end(hi, keep)));
        }
    }
}

/// The player and the local trains already have their own motions and signals.
/// The following calculation only changes the displayed guest's position.
pub(super) struct Scene<'a> {
    pub roads: &'a Roads,
    pub locals: Option<&'a Traffic>,
    pub opposing: &'a [[f64; 2]],
    pub signals: Option<&'a Signals>,
    pub placed: &'a [TrainId],
    pub trains: &'a [Train],
}

impl Scene<'_> {
    pub(super) fn place(
        &self, section: Section, sim: &DriveState, path: &Path, half: f64, planned: f64, was: Option<Fellow>, dt: f64,
    ) -> Option<Fellow> {
        let c = sim.course;
        let sign = path.forward;
        let prev = was.map(|f| f.at * sign);
        let mut room = Room::new(planned * sign, prev, half);
        let here = dujeong::rail(c, path, prev.unwrap_or(room.centre) * sign);
        let [l, r] = section.ends;
        let reach = half + BRAKE + BEFORE + 100.;
        let sample = |span: &mut Span, at: f64, length: f64, axis: &dyn Fn(f64) -> [f64; 2]| {
            // Measure on the occupied part only. At a switch the centre can
            // already be clear while a trailing bogie is still foul.
            // 두정의 곡선을 따르는 대차와 곧은 차체의 양 끝은 일치하지 않는다.
            // 서로 마주 보는 두 차체에 각각 5 cm 여유를 더 잡아 실제 간격을 보수적으로 추정한다.
            let length = if section.measured { length + 0.1 } else { length };
            let low = (at - length).min(dujeong::along(c, path, at, -length)).max(l).max(here - reach);
            let high = (at + length).max(dujeong::along(c, path, at, length)).min(r).min(here + reach);
            if low > high {
                return;
            }
            let n = ((high - low) / 4.).ceil().max(1.) as usize;
            for i in 0..=n {
                let d = mix(low, high, i as f64 / n as f64);
                let Some([x, y]) = section.point(self.roads, c, path, d) else { continue };
                let [u, v] = axis(d);
                if (v - y).abs() >= 4.5 {
                    continue;
                }
                let f = c.frame(d);
                let side = |a: f64| f.onto(a * c.layout_sign(d));
                if (side(x) - side(u)).abs() < self.roads.room || (x - u).abs() < ABREAST {
                    span.include(d * sign);
                }
            }
        };
        let mut train = |at, half, axis: &dyn Fn(f64) -> [f64; 2]| {
            let mut span = Span::default();
            sample(&mut span, at, half, axis);
            if section.measured && span.0.is_some() {
                // 건넘선 안에서 완행과 진로를 공유하면 실제 편성의 양 끝을
                // 모두 비운다. 두 선로가 떨어져 있으면 점유를 만들지 않는다.
                span.include((at - half) * sign);
                span.include((at + half) * sign);
            }
            span.apply(&mut room, c, path);
        };
        train(sim.position, c.half_train, &|_| [0., 0.]);
        // The actual signalled centre takes precedence over the nominal time.
        // Do not occupy the running line for a local parked in a refuge.
        if let Some(signals) = self.signals {
            for other in signals.trains(sim.service_time()) {
                train(other.at, c.half_train, &|d| {
                    let x = if other.aside {
                        crate::seoul::map::l1::passed_at(c, d).unwrap_or_else(|| siding_at(c, d))
                    } else {
                        0.
                    };
                    [x, 0.]
                });
            }
        }
        if let Some(locals) = self.locals {
            // Counterparts have a 480 m drawing window, shorter than the
            // braking distance. Use the same clock's scheduled positions ahead
            // of it and behind it. Cars present in full supply their own axes.
            let complete = |t: &crate::scene::traffic::Shown, at: f64| {
                if (t.cars.len() as f64 * c.length_of_car - 2. * c.half_train).abs() > 0.01 {
                    return false;
                }
                t.cars.first().is_some_and(|end| {
                    let [x, _, z] = end.position;
                    (cross_section(c, x, z, sim.position).0 - at).abs() <= c.half_train + 1.
                })
            };
            for (_, reverse, d, _, estimated) in locals.scene_runs() {
                if estimated || d + c.half_train < l || d - c.half_train > r || (d - here).abs() > reach + c.half_train {
                    continue;
                }
                if if reverse { complete(&locals.other, d) } else { locals.same.iter().any(|(_, t)| complete(t, d)) } {
                    continue;
                }
                train(d, c.half_train, &|s| {
                    if reverse { [gap_at(c, s), 0.] } else { [0., 0.] }
                });
            }
            for shown in locals.same.iter().map(|(_, t)| t).chain([&locals.passing, &locals.other]) {
                let mut span = Span::default();
                for car in &shown.cars {
                    let [x, y, z] = car.position;
                    let (d, side) = cross_section(c, x, z, sim.position);
                    let height = y - c.frame(d).y;
                    sample(&mut span, d, c.length_of_car / 2., &|_| [side, height]);
                }
                span.apply(&mut room, c, path);
            }
        } else {
            let mut span = Span::default();
            for &[x, z] in self.opposing {
                let (d, side) = cross_section(c, x, z, sim.position);
                sample(&mut span, d, c.length_of_car / 2., &|s| [side, c.beside(s)]);
            }
            span.apply(&mut room, c, path);
        }
        // Only trains placed during this step count. The backing store also
        // contains models retained from the preceding frame.
        for t in self.trains.iter().filter(|t| self.placed.contains(&t.id)) {
            let mut span = Span::default();
            for car in &t.cars {
                let [x, y, z] = car.position;
                let (d, side) = cross_section(c, x, z, sim.position);
                let height = y - c.frame(d).y;
                sample(&mut span, d, t.kind.lengths()[car.car] / 2., &|_| [side, height]);
            }
            span.apply(&mut room, c, path);
        }
        let speed = || {
            let clock = intercity_clock(sim);
            let next = IntercityClock { time: clock.time + 0.1, ..clock };
            position_on_day(&path.calls, sign, path.days, next)
                .map_or(PACE, |q| ((q - planned) * sign * 10.).max(0.))
        };
        room.follow(sign, was.and_then(|f| f.late), speed, dt)
    }
}

impl Room {
    fn follow(self, sign: f64, old: Option<Late>, speed: impl FnOnce() -> f64, dt: f64) -> Option<Fellow> {
        let mut room = self;
        let prev = room.prev;
        if prev.is_none() {
            // 처음 화면을 열었을 때 두 전철 사이에 일곱 칸이 들어갈 자리가
            // 없으면 그보다 앞서지 않는 마지막 빈 구간을 택한다. 이미 보인
            // 열차는 이 선택을 반복하거나 상대편을 건너뛰지 않는다.
            room.initial.sort_unstable_by(|a, b| b[1].total_cmp(&a[1]));
            for &[before, after] in &room.initial {
                if room.centre.min(room.to) >= after {
                    room.from = after;
                    break;
                }
                room.to = room.to.min(before);
            }
        }
        if room.from > room.to {
            return None;
        }
        let target = room.centre.clamp(room.from, room.to);
        let pace = speed();
        let v = old.map_or(pace, |f| f.v);
        let at = prev.unwrap_or(target);
        if let Some(last) = prev {
            // No reverse jumps and no overtaking a newly occupied interval.
            // A normal step can only advance as far as the acceleration permits.
            if last > room.to + 1e-6 || last + (v + PULL * dt / 2.) * dt + 1e-6 < room.from {
                return None;
            }
        }
        let free = (room.to - at).max(0.);
        let braking = free <= v * v / 1.2 + v * dt;
        if old.is_none() && target == room.centre && !braking {
            return Some(Fellow { at: room.centre * sign, least: None, late: None });
        }
        // For a constant deceleration of 0.6 m/s² the next speed w must
        // satisfy (v + w) dt / 2 + w² / 1.2 <= free, even on the last step.
        let slow = 0.3 * dt;
        let allowed = (1.2 * free - 2. * slow * v + slow * slow).max(0.).sqrt() - slow;
        let mut approach = (v + PULL * dt).min(PACE.max(v)).min(allowed.max(0.));
        if old.is_none() {
            approach = approach.min(v);
        } else if room.centre >= at && room.centre.is_finite() {
            // Close up to the timetable smoothly. The speed difference,
            // not the full speed, must fit in the distance still to catch up.
            let extra = (1.2 * (room.centre - at - pace * dt).max(0.) - 2. * slow * (v - pace) + slow * slow)
                .max(0.).sqrt() - slow;
            approach = approach.min(pace + extra.max(0.));
        }
        let run = ((v + approach) * 0.5 * dt).min(free);
        let moved = if prev.is_some() { (at + run).min(target.max(at)) } else { target };
        // A following player may advance on the same road. Do not back into
        // that player when the published train is still behind its shown one.
        let now = moved.clamp(room.from, room.to);
        let again = now == room.centre && !braking;
        let v = if prev.is_none() || now == moved && target > at {
            approach
        } else if dt > 0. {
            ((now - at) / dt).clamp(0., PACE)
        } else {
            v
        };
        let late = (!again).then_some(Late { v, waits: room.to <= room.centre });
        Some(Fellow { at: now * sign, least: None, late })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_view_uses_the_last_clear_interval_and_never_overtakes_a_stop() {
        // The first sample can legitimately be behind the interpolated timetable.
        // Once a train was actually displayed on one side, that choice is fixed.
        for sign in [1., -1.] {
            for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0], [2, 1, 0]] {
                let occupied = [[-100., 100.], [251., 451.], [-451., -251.]];
                let place = |target, prev, late| {
                    let mut room = Room::new(target, prev, 80.);
                    for i in order {
                        let [a, b] = occupied[i];
                        room.reserve(a, b);
                    }
                    room.follow(sign, late, || 20., 0.1)
                };
                let queued = place(212., None, None).unwrap();
                assert_eq!(queued.at * sign, -551.);
                let held = place(1000., Some(-551.), queued.late).unwrap();
                assert_eq!(held.at, queued.at);
                assert_eq!(held.late.unwrap().v, 0.);
                assert!(place(212., Some(212.), None).is_none());
                assert_eq!(place(605., None, None).unwrap().at * sign, 605.);
                let mut wide = Room::new(215., None, 80.);
                wide.reserve(-100., 100.);
                wide.reserve(330., 530.);
                assert_eq!(wide.follow(sign, None, || 20., 0.1).unwrap().at * sign, 215.);
            }
        }
    }

    #[test]
    fn an_empty_road_does_not_move_the_time_sample() {
        for sign in [-1., 1.] {
            let old = 301.25;
            let room = Room::new(303.25, Some(old), 80.);
            let f = room.follow(sign, None, || 20., 0.1).unwrap();
            assert_eq!(f.at, sign * 303.25);
            assert!(f.late.is_none());
        }
    }

    #[test]
    fn an_occupied_road_has_two_ends_and_a_braking_distance() {
        for sign in [-1., 1.] {
            let mut prior: Option<Fellow> = None;
            let mut minimum = f64::INFINITY;
            let mut stops = 0;
            let mut first = None;
            let dt = 0.1;
            for i in 0..=510 {
                let prev = prior.map(|f| f.at * sign);
                let mut room = Room::new(-438. + i as f64 * 21. * dt, prev, 80.);
                // A player behind the guest must not be interpreted as a stop ahead.
                room.reserve(-980., -780.);
                if i < 470 {
                    room.reserve(-100., 100.);
                }
                let old = prior.and_then(|f| f.late);
                let f = room.follow(sign, old, || 21., dt).unwrap();
                let at = f.at * sign;
                if i < 470 {
                    minimum = minimum.min(-at - 180.);
                }
                let v = f.late.unwrap().v;
                if let Some(p) = prev {
                    let dv = v - old.unwrap().v;
                    let step = at - p;
                    assert!((-0.06 - 1e-6..=0.05 + 1e-6).contains(&dv), "{i} dv={dv}");
                    assert!((-1e-7..=(v + old.unwrap().v) * dt / 2. + 1e-7).contains(&step));
                    if i < 470 && step < 1e-7 {
                        stops += 1;
                    } else if i >= 470 && step > 1e-7 {
                        first.get_or_insert(step);
                    }
                }
                prior = Some(f);
            }
            assert!(stops > 10 && (minimum - BEFORE).abs() < 1e-6);
            assert!((first.unwrap() - 0.0025).abs() < 1e-6);
        }
    }

    #[test]
    fn a_sudden_conflict_is_not_a_visible_or_a_teleported_train() {
        for sign in [-1., 1.] {
            let last = Fellow { at: 400. * sign, least: None, late: None };
            let mut occupied = Room::new(402., Some(400.), 80.);
            occupied.reserve(300., 500.);
            assert!(occupied.follow(sign, None, || 20., 0.1).is_none());
            let held = stopped(last);
            let resumed = Room::new(406., Some(400.), 80.).follow(sign, held.late, || 20., 0.1).unwrap();
            assert!((resumed.at * sign - 400.0025).abs() < 1e-7);
        }
    }

    #[test]
    fn a_released_train_recovers_the_clock_without_a_speed_step() {
        for sign in [-1., 1.] {
            let mut prior = Fellow { at: 0., least: None, late: Some(Late { v: 0., waits: true }) };
            let mut v = 0.;
            let mut caught = false;
            for i in 1..=3200 {
                let plan = 160. + 2. * i as f64;
                let prev = prior.at * sign;
                let room = Room::new(plan, Some(prev), 80.);
                let f = room.follow(sign, prior.late, || 20., 0.1).unwrap();
                let step = f.at * sign - prev;
                let next = f.late.map_or(20., |t| t.v);
                assert!(f.at * sign <= plan && step >= 0.);
                assert!((-0.06 - 1e-6..=0.05 + 1e-6).contains(&(next - v)), "{i} {v} {next}");
                assert!(step <= 0.1 * v.max(next) + 0.001);
                if f.late.is_none() {
                    caught = true;
                    break;
                }
                prior = f;
                v = next;
            }
            assert!(caught);
        }
    }

    #[test]
    fn a_real_overlap_is_reported_then_a_new_view_uses_a_fresh_sample() {
        use crate::scene::traffic::{CarPose as LocalCar, Shown};
        use crate::seoul::intercity_schedule::tests::state;
        use crate::seoul::network::{Database, departure_course};

        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (journey, c) = departure_course(&data, "K1S", 0, 1., None, None);
        let centre = c.stations.iter().find(|s| s.stop.code == "P173").unwrap().d;
        let eye = centre - 425.;
        let mut guest = IntercityTraffic::new(&c).unwrap();
        let index = guest.paths().iter().position(|p| p.number == "1271").unwrap();
        let path = guest.paths()[index].clone();
        let id = TrainId::Road(index);
        let (mut a, mut b) = (24900., 25470.);
        for _ in 0..40 {
            let mid = (a + b) * 0.5;
            if intercity_position(&path.calls, path.forward, mid).unwrap() < centre {
                a = mid;
            } else {
                b = mid;
            }
        }
        let sample = |dt, position| DriveState {
            environment_start: (1_798_383_600. + b) * 1000.,
            ..state(&c, &journey, dt, position)
        };
        let mut local = Traffic::new(&c, eye, 0., None);
        guest.update_with_locals(&sample(0., eye), &local, None);
        let last = guest.run(id).unwrap().1;
        assert!((last - centre).abs() < 0.01);
        let mut blocker = Shown::default();
        for car in 0..10 {
            let p = c.frame(c.car(centre, car as f64));
            blocker.cars.push(LocalCar { car, wire: 0., position: [p.x, p.y, p.z], rotation: [0., p.yaw, 0.] });
        }
        // Deliberate discontinuity. The ten cars now occupy the seven cars'
        // previous position. No collision-free continuous frame exists.
        local.same.push((0, blocker));
        guest.update_with_locals(&sample(0.1, eye), &local, None);
        assert!(guest.conflicts.contains(&index));
        assert!(guest.run(id).is_none() && guest.trains().iter().all(|t| t.id != id));
        let hold = guest.fellows.iter().find(|f| f.0 == index).unwrap().1;
        assert_eq!((hold.at, hold.late.unwrap().v), (last, 0.));
        local.same.clear();
        guest.update_with_locals(&sample(0.2, eye), &local, None);
        assert!(!guest.conflicts.contains(&index));
        assert!((guest.run(id).unwrap().1 - last - 0.0025).abs() < 1e-6);
        let moved = sample(0.3, eye - 225.);
        guest.update_with_locals(&moved, &local, None);
        let mut fresh = IntercityTraffic::new(&c).unwrap();
        fresh.update_with_locals(&moved, &local, None);
        assert_eq!(guest.run(id).unwrap().1, fresh.run(id).unwrap().1);
        let cars = |t: &IntercityTraffic| t.trains().iter().find(|t| t.id == id).unwrap().cars.clone();
        assert_eq!(cars(&guest).len(), 7);
        assert_eq!(cars(&guest), cars(&fresh));
        println!("탕정 1271 가상 강제 점유 1틱은 연속 표시 불가, 차체 겹침 없이 대기, 해제 뒤 0.0025 m, 새 관찰 위치의 7량 일치");
    }

    #[test]
    fn a_held_train_brakes_before_the_back_window_opens() {
        use crate::seoul::intercity_schedule::tests::state;
        use crate::seoul::network::{Database, departure_course};

        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (journey, c) = departure_course(&data, "K1S", 0, 1., None, None);
        let mut guest = IntercityTraffic::new(&c).unwrap();
        let index = guest.paths().iter().position(|p| p.number == "1271").unwrap();
        let path = guest.paths()[index].clone();
        let id = TrainId::Road(index);
        let player = c.stations.iter().find(|s| s.stop.code == "P173").unwrap().d;
        let (mut a, mut b) = (24900., 25470.);
        for _ in 0..40 {
            let mid = (a + b) * 0.5;
            if intercity_position(&path.calls, path.forward, mid).unwrap() < player - 650. {
                a = mid;
            } else {
                b = mid;
            }
        }
        let mut first = None::<(f64, f64)>;
        let mut previous = None::<(f64, f64)>;
        let mut braking = 0;
        for k in 0..=200 {
            let sim = DriveState {
                environment_start: (1_798_383_600. + b) * 1000.,
                ..state(&c, &journey, f64::from(k) * 0.1, player)
            };
            guest.update(&sim, &[], None);
            assert!(!guest.conflicts.contains(&index));
            let slowed = guest.fellows.iter().find(|p| p.0 == index).and_then(|p| Some((p.1.at, p.1.late?.v)));
            if let Some((at, v)) = slowed {
                if let Some((last, prior)) = previous {
                    assert!((-0.060001..=0.050001).contains(&(v - prior)));
                    assert!(at >= last && at - last <= (v + prior) * 0.05 + 1e-6);
                }
                previous = Some((at, v));
                if at < player - 440. {
                    assert!(guest.run(id).is_none());
                    braking += 1;
                } else {
                    assert_eq!(guest.run(id).unwrap().1, at);
                    first.get_or_insert((at, v));
                }
            }
        }
        let (at, speed) = first.expect("braked train never reached the rear window");
        assert!(braking > 0 && at - player < -437.);
        println!("탕정 1271 뒤쪽 440 m 밖 {braking}틱 감속, 진입 {:.3} m에서 {:.3} m/s", at - player, speed);
    }
}
