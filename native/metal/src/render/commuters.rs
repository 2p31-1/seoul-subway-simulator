use super::{Drive, Mat4, Mesh, Route, Shape, Vec3, Vertex, View, g, street_walkers};
use std::ops::Range;

const OUTFITS: usize = 10;
const SLOTS: usize = 80;
// Renderer instance budget: each person needs a body and a gaze transform.
pub(super) const MAX_RIDERS: usize = 2 * SLOTS;
pub(super) struct Crowd {
    models: [Shape; OUTFITS],
    splits: [u32; OUTFITS],
    ranges: [Range<u32>; OUTFITS * 2],
}

fn splits() -> [u32; OUTFITS] {
    serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/commuter-splits.json"
    )))
    .unwrap()
}

fn models() -> [Mesh; OUTFITS] {
    let mut data = &include_bytes!(concat!(env!("OUT_DIR"), "/commuters.bin"))[..];
    let mesh = std::array::from_fn(|_| {
        let counts: [u32; 2] = bytemuck::pod_read_unaligned(data.split_off(..8).unwrap());
        let vertices = data
            .split_off(..counts[0] as usize * size_of::<Vertex>())
            .unwrap();
        let indices = data.split_off(..counts[1] as usize * 4).unwrap();
        Mesh {
            vertices: vertices
                .chunks_exact(size_of::<Vertex>())
                .map(bytemuck::pod_read_unaligned)
                .collect(),
            indices: indices
                .chunks_exact(4)
                .map(bytemuck::pod_read_unaligned)
                .collect(),
            ..Default::default()
        }
    });
    assert!(data.is_empty());
    mesh
}

fn random(seed: u32, channel: u32) -> f32 {
    let h = (seed + 1).wrapping_mul(0x9e3779b9) ^ channel.wrapping_mul(0x7f4a7c15);
    let h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    ((h ^ (h >> 13)) >> 8) as f32 / 16777216.
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Ease to a new target, then hold it. Integer events per day allow the
// last target to flow into the first even when the simulation clock wraps.
fn shift(seed: u32, clock: f64, events: u32, duration: f32) -> f32 {
    let phase = clock * events as f64 / 86400. + random(seed, 0) as f64;
    let n = phase as u32;
    let target = |i| random(seed, 1 + i % events) * 2. - 1.;
    let t = phase.fract() as f32 * (86400. / events as f32) / duration;
    target(n) + (target(n + 1) - target(n)) * ease(t)
}

fn density(clock: f64) -> f32 {
    // Spread changes across an hour instead of replacing the crowd on the hour.
    let h = (clock / 3600.) as f32;
    let window = |a: f32, b: f32| ease(h - a + 0.5) - ease(h - b + 0.5);
    0.3 + 0.3 * window(6., 22.) + 0.4 * (window(7., 10.) + window(17., 20.))
}

struct Seat {
    bank: u32,
    place: usize,
    gap: usize,
    tie: u32,
    outfit: usize,
    pose: Mat4,
}

// Web draws style, height and tie for every place, including reserved ones.
fn seat_draw(mut state: u32) -> impl FnMut() -> (usize, u32) {
    let mut next = move || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    move || {
        let style = (next() >> 29) as usize;
        next();
        (style, next())
    }
}

// Match seated-load.ts for car 0 (the only rendered saloon). Density
// selects a prefix, never a new draw of seats or outfits.
fn fill(mut seats: Vec<Seat>, density: f32, mut add: impl FnMut(Seat)) {
    let d = density.clamp(0., 1.);
    let bias = 2.39_f32.sin() * 0.115;
    let count = (seats.len() as f32 * (d + bias * 4. * d * (1. - d))).round() as usize;
    // Seats arrive in physical order, after removing inaccessible places.
    // Only the two usable ends can start a previously empty bank.
    for i in 1..seats.len().saturating_sub(1) {
        if seats[i - 1].bank == seats[i].bank && seats[i + 1].bank == seats[i].bank {
            seats[i].gap -= 1;
        }
    }
    for _ in 0..count {
        let best = (0..seats.len())
            .max_by_key(|&i| (seats[i].gap, seats[i].tie))
            .unwrap();
        let chosen = seats.swap_remove(best);
        for seat in &mut seats {
            if seat.bank == chosen.bank {
                seat.gap = seat.gap.min(seat.place.abs_diff(chosen.place));
            }
        }
        add(chosen);
    }
}

// Use the same local frame and shell scale as the first car, including
// through curves. Don't stretch riders lengthwise with the coach.
pub(super) fn saloon(route: &Route, drive: &Drive, mut add: impl FnMut(usize, Mat4)) {
    if drive.view != View::Saloon {
        return;
    }
    let shell = crate::coach::body_scale(&route.code);
    let car = super::model(route.sample(drive.lead(route)), 1.);
    let length = route.car_length / 20.;
    let load = density(drive.clock);
    let mut ordinary = seat_draw(341);
    let mut mixed = seat_draw(341 + 5719);
    let mut short = seat_draw(341 + 5719);
    let mut regular = Vec::new();
    let mut priority = Vec::new();
    let mut ends = Vec::new();
    let mut benches = Vec::new();
    crate::coach::benches(&route.code, true, |bench| benches.push(bench));
    // Web traverses each side in increasing local Z, not bay by bay.
    benches.sort_unstable_by(|a, b| a.side.total_cmp(&b.side).then(a.mid.total_cmp(&b.mid)));
    for (bank, bench) in benches.into_iter().enumerate() {
        let side = bench.side;
        let pitch = bench.pitch * length;
        // On short cars skip alternate places instead of narrowing bodies.
        let step = (0.39 / pitch).ceil() as usize;
        let yaw = Mat4::from_rotation_y(-side * std::f32::consts::FRAC_PI_2);
        for i in 0..bench.count {
            let (pool, outfit, tie) = if bench.end {
                let (style, tie) = short();
                (&mut ends, 8 + style % 2, tie)
            } else {
                let (style, tie) = ordinary();
                let (senior, priority_tie) = mixed();
                if bench.priority(i) {
                    (&mut priority, 8 + senior % 2, priority_tie)
                } else {
                    let outfit = (style + 2 * usize::from(side > 0.) + i) % 8;
                    (&mut regular, outfit, tie)
                }
            };
            let z = bench.z(i);
            if bench.maternity(i)
                || (step > 1 && (i % step != 1 || i + 1 == bench.count))
                || (matches!(route.code.as_str(), "K9" | "K9X") && (z - bench.mid).abs() < 0.24)
            {
                continue;
            }
            let pos = Vec3::new(side * 1.17 * shell.x, 1.15 * shell.y, z * length);
            // Shared platform models sit at 46 cm; here the seat pan
            // is 43 cm above the floor. Keep the sole on the floor.
            let stature = shell.y * (0.43 / 0.46);
            let width = (pitch * step as f32 / 0.46).min(0.98);
            let body = Mat4::from_scale(Vec3::new(width, stature, shell.x.max(0.9)));
            pool.push(Seat {
                bank: bank as u32,
                place: i,
                gap: usize::MAX,
                tie,
                outfit,
                pose: Mat4::from_translation(pos) * yaw * body,
            });
        }
    }
    let mut rider = |seat: Seat| add(seat.outfit, car * seat.pose);
    fill(regular, load, &mut rider);
    fill(priority, load * 0.53, &mut rider);
    fill(ends, load * 0.53, rider);
}

// Flatten the door grid so the last door and the next car's first door
// bound a bay just like any two doors within a car.
fn spots(route: &Route, station: u32) -> impl Iterator<Item = (usize, f32, f32)> {
    let doors = crate::coach::door_centres(&route.code);
    let door = move |i: usize| {
        let car = (i / doors.len()) as f32 - (route.cars - 1) as f32 * 0.5;
        route.car_length * (car + doors[i % doors.len()] / 20.)
    };
    // Keep the peak population even on stock with fewer, wider bays.
    let per_car = doors.len().max(if route.car_length >= 19. { 4 } else { 3 });
    let slots = (route.cars * per_car).saturating_sub(1);
    let bays = (route.cars * doors.len()).saturating_sub(1);
    (0..SLOTS.min(2 * slots)).filter_map(move |i| {
        let seed = station + i as u32;
        let slot = i / 2;
        let mut bay = slot * bays / slots;
        // Occasionally pair up in the preceding bay, but only if both
        // riders fit on opposite halves of that same safe interval.
        let pair = bays == slots
            && bay % 2 == 1
            && random(seed, 2) < 0.55
            && door(bay) - door(bay - 1) >= 3.81;
        if pair {
            bay -= 1;
        }
        let (a, b) = (door(bay), door(bay + 1));
        let room = ((b - a) * 0.5 - 1.4).min(1.05);
        if room < 0. {
            return None;
        }
        let offset = if bays < slots {
            // Invert the slot-to-bay mapping. Even the widest express
            // bays can have three riders; jitter the group as a unit.
            let first = (bay * slots).div_ceil(bays);
            let end = ((bay + 1) * slots).div_ceil(bays);
            let half = (end - first - 1) as f32 * 0.5;
            if room < half {
                return None;
            }
            let jitter = random(station + (2 * first + i % 2) as u32, 1) * 2. - 1.;
            (slot - first) as f32 - half + jitter * (room - half)
        } else if room < 0.5 {
            (random(seed, 1) * 2. - 1.) * room
        } else {
            let distance = 0.47 + random(seed, 1) * (room - 0.47);
            if pair { distance } else { -distance }
        };
        // Between the PSD at 1.77 m and the column line at 4.98 m.
        Some((i, (a + b) * 0.5 + offset, 2.75 + random(seed, 3) * 0.8))
    })
}

fn waiting(route: &Route, drive: &Drive) -> [Vec<Mat4>; OUTFITS * 2] {
    let mut groups = std::array::from_fn(|_| Vec::new());
    let eye = drive.lead(route);
    // Only the nearest station can spend the instance budget.
    let Some(stop) = route
        .stops
        .iter()
        .filter(|s| (s.d - eye).abs() < s.length * 0.5 + 125.)
        .min_by(|a, b| (a.d - eye).abs().total_cmp(&(b.d - eye).abs()))
    else {
        return groups;
    };
    // Match scenery::station's two-track side platforms and door grid.
    let centre = route.sample(stop.d);
    if !stop.serve || centre.gap < 2. || (stop.side == centre.side && centre.gap >= 6.) {
        return groups;
    }
    let floor = if route.car_length < 17. { 1.03 } else { 1.13 };
    let camera = matches!(drive.view, View::Platform | View::Drone).then(|| drive.camera(route).0);
    let campus = route.code == "K2" && stop.code == "209";
    let station = route
        .code
        .bytes()
        .chain(stop.code.bytes())
        .fold(0u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
        & 0x7fff_ffff;
    let density = density(drive.clock) * (0.74 + random(station, 10) * 0.26);
    for (i, along, depth) in spots(route, station) {
        let seed = station + i as u32;
        if random(seed, 4) >= density {
            continue;
        }
        if (campus && along.abs() < 10.)
            || along.abs() > stop.length * 0.5 - 3.
            || (stop.d + along - eye).abs() > 125.
        {
            continue;
        }
        let f = route.sample(stop.d + along);
        let side = if i % 2 == 0 {
            -centre.side
        } else {
            centre.side
        };
        let rail = if i % 2 == 0 { 0. } else { f.side * f.gap };
        let x = rail + side * depth;
        // At multi-road yards the far running road may board on its
        // inside. Don't put the customary outside queue on another track.
        if !stop.aprons.is_empty() && !stop.aprons.iter().any(|&[l, r, _]| l < x && x < r) {
            continue;
        }
        let turn = random(seed, 5) * 1.2 - 0.6;
        let forward = -side * f.r * turn.cos() + f.f * turn.sin();
        let right = f.up.cross(forward);
        let height = 0.93 + random(seed, 6) * 0.145;
        let pos = f.at(x, floor, 0.);
        // Keep the foreground clear in platform views and fixed photo captures.
        if camera.is_some_and(|eye| (pos - eye).with_y(0.).length_squared() < 8. * 8.) {
            continue;
        }
        let basis = Mat4::from_cols(
            right.extend(0.),
            f.up.extend(0.),
            forward.extend(0.),
            pos.extend(1.),
        );
        let outfit = (random(seed, 7) * OUTFITS as f32) as usize;
        let weight = shift(
            seed + 100,
            drive.clock,
            6000 + (random(seed, 8) * 5000.) as u32,
            1.6,
        );
        let gaze = shift(
            seed + 200,
            drive.clock,
            9000 + (random(seed, 9) * 10000.) as u32,
            0.63,
        );
        // Shear above the soles so changing weight never lifts a foot.
        let mut stance = Mat4::from_scale(Vec3::splat(height));
        stance.y_axis.x = weight * 0.017;
        let body = basis * stance;
        let phone = matches!(outfit, 1 | 2 | 3 | 6 | 7);
        let neck = Vec3::new(0., 1.43, if outfit >= 8 { 0.12 } else { 0.02 });
        let head = body
            * Mat4::from_translation(neck)
            * Mat4::from_rotation_y(gaze * if phone { 0.075 } else { 0.24 })
            * Mat4::from_rotation_x(-gaze.abs() * 0.045)
            * Mat4::from_translation(-neck);
        groups[2 * outfit].push(body);
        groups[2 * outfit + 1].push(head);
    }
    groups
}

impl Crowd {
    pub(super) fn visible(&self) -> bool {
        self.ranges.iter().any(|range| !range.is_empty())
    }

    pub(super) fn new(device: &g::Device) -> Self {
        Self {
            models: models().map(|mesh| Shape::upload(device, mesh)),
            splits: splits(),
            ranges: std::array::from_fn(|_| 0..0),
        }
    }
    pub(super) fn update(
        &mut self,
        route: &Route,
        drive: &Drive,
        walkers: &[street_walkers::Walker],
        eye: Vec3,
        matrices: &mut Vec<Mat4>,
    ) {
        let mut groups = waiting(route, drive);
        street_walkers::append(walkers, eye, drive.clock, drive.elapsed, &mut groups);
        for (range, group) in self.ranges.iter_mut().zip(groups) {
            let start = matrices.len() as u32;
            matrices.extend(group);
            *range = start..matrices.len() as u32;
        }
    }
    pub(super) fn draw(&self, pass: &mut g::RenderPass) {
        for (i, model) in self.models.iter().enumerate() {
            let body = &self.ranges[2 * i];
            if body.is_empty() {
                continue;
            }
            pass.set_vertex_buffer(0, model.v.slice(..));
            pass.set_index_buffer(model.i.slice(..), g::IndexFormat::Uint32);
            pass.draw_indexed(0..self.splits[i], 0, body.clone());
            pass.draw_indexed(self.splits[i]..model.n, 0, self.ranges[2 * i + 1].clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door_clearance(route: &Route, along: f32) -> f32 {
        let mut clearance = f32::INFINITY;
        for car in 0..route.cars {
            let centre = (car as f32 + 0.5 - route.cars as f32 * 0.5) * route.car_length;
            for z in crate::coach::door_centres(&route.code) {
                let door = centre + z * route.car_length / 20.;
                clearance = clearance.min((along - door).abs());
            }
        }
        clearance
    }

    #[test]
    fn saloon_starts_each_bank_at_a_usable_end_then_maximises_distance() {
        let mut seats = Vec::new();
        for (bank, places) in [(0, &[1, 2, 3, 4, 5][..]), (1, &[0, 1, 2, 4, 5, 6][..])] {
            for &place in places {
                seats.push(Seat {
                    bank,
                    place,
                    gap: usize::MAX,
                    tie: random(bank * 7 + place as u32, 20).to_bits(),
                    outfit: 0,
                    pose: Mat4::IDENTITY,
                });
            }
        }
        let mut order = Vec::new();
        fill(seats, 1., |s| order.push((s.bank, s.place)));
        assert_eq!(order.len(), 11);
        assert_ne!(order[0].0, order[1].0);
        let mut ends = order[..4].to_vec();
        ends.sort();
        assert_eq!(ends, [(0, 1), (0, 5), (1, 0), (1, 6)]);
        for i in 4..order.len() {
            let gap = |(bank, place): (u32, usize)| {
                order[..i]
                    .iter()
                    .filter(|(b, _)| *b == bank)
                    .map(|(_, p)| p.abs_diff(place))
                    .min()
                    .unwrap()
            };
            assert_eq!(
                gap(order[i]),
                order[i..].iter().copied().map(gap).max().unwrap()
            );
        }
    }

    #[test]
    fn kg_seat_positions_and_outfits_match_web_even_when_paused() {
        let routes = Route::catalog();
        let r = routes.iter().find(|r| r.code == "Kg").unwrap();
        let mut d = Drive::new(&r.stops[r.default_stop]);
        d.view(View::Saloon);
        // Side-major: six long banks, then the two short banks.
        let mut places = Vec::new();
        crate::coach::benches("Kg", true, |b| {
            for i in 0..b.count {
                places.push((b.end, b.side, b.z(i)));
            }
        });
        places.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(places.len(), 48);
        let snapshot = |d: &Drive| {
            let frame = r.sample(d.lead(r));
            let mut seats = vec![b'-'; places.len()];
            saloon(r, d, |id, t| {
                let p = t.w_axis.truncate() - frame.p;
                let z = -p.dot(frame.f) * 20. / r.car_length;
                let side = p.dot(frame.r).signum();
                let i = places
                    .iter()
                    .position(|&(_, s, at)| s == side && (at - z).abs() < 0.02)
                    .unwrap();
                assert_eq!(seats[i], b'-');
                seats[i] = b'0' + id as u8;
            });
            String::from_utf8(seats).unwrap()
        };
        let expected = include_str!("../../../../tests/kg-seating.txt");
        for (hour, plan) in [5, 8].into_iter().zip(expected.lines()) {
            d.start_time(hour * 60);
            assert_eq!(snapshot(&d), plan);
            d.paused = true;
            let clock = d.clock;
            d.advance(r, 60.);
            assert_eq!(d.clock, clock);
            assert_eq!(snapshot(&d), plan);
            d.paused = false;
        }
    }

    #[test]
    fn peak_saloon_fills_regular_places_and_keeps_priority_load_separate() {
        let routes = Route::catalog();
        for (code, expected) in [("K2", [40, 4]), ("Kg", [30, 10])] {
            let r = routes.iter().find(|r| r.code == code).unwrap();
            let mut d = Drive::new(&r.stops[r.default_stop]);
            d.start_time(8 * 60);
            d.view(View::Saloon);
            let mut riders = [0; 2];
            saloon(r, &d, |id, _| riders[usize::from(id >= 8)] += 1);
            assert_eq!(riders, expected, "{code}");
        }
    }

    #[test]
    fn rising_saloon_load_keeps_each_rider_in_place() {
        let routes = Route::catalog();
        for code in ["K2", "Kg"] {
            let r = routes.iter().find(|r| r.code == code).unwrap();
            let mut d = Drive::new(&r.stops[r.default_stop]);
            d.view(View::Saloon);
            let mut previous = Vec::new();
            for minute in (5 * 60..=8 * 60).step_by(5) {
                d.start_time(minute);
                let mut now = Vec::new();
                saloon(r, &d, |id, t| now.push((id, t)));
                assert!(previous.iter().all(|rider| now.contains(rider)), "{code}");
                previous = now;
            }
        }
    }

    #[test]
    fn seated_riders_follow_real_pans_and_clear_reserved_places() {
        let mut seniors = 0;
        for r in Route::catalog() {
            let mut d = Drive::new(&r.stops[r.default_stop]);
            d.start_time(8 * 60);
            d.view(View::Cab);
            saloon(&r, &d, |_, _| panic!("unexpected cabin passenger"));
            d.view(View::Saloon);
            let f = r.sample(d.lead(&r));
            let shell = crate::coach::body_scale(&r.code);
            let mut positions = Vec::new();
            saloon(&r, &d, |id, t| {
                let sole = t.w_axis.truncate() - f.p;
                let thigh = t.transform_point3(Vec3::Y * 0.46) - f.p;
                assert!((sole.dot(f.up) - 1.15 * shell.y).abs() < 0.005);
                assert!((thigh.dot(f.up) - 1.58 * shell.y).abs() < 0.005);
                let z = -sole.dot(f.f) * 20. / r.car_length;
                let side = sole.dot(f.r).signum();
                assert!(t.z_axis.truncate().dot(f.r) * side < -0.85);
                let mut matches = 0;
                crate::coach::benches(&r.code, true, |b| {
                    for i in 0..b.count {
                        if side == b.side && (b.z(i) - z).abs() < 0.02 {
                            assert!(!b.maternity(i));
                            assert_eq!(id >= 8, b.priority(i));
                            assert!(id < OUTFITS);
                            seniors += usize::from(b.end);
                            matches += 1;
                        }
                    }
                });
                assert_eq!(matches, 1, "{} {z}", r.code);
                assert!(
                    crate::coach::door_centres(&r.code)
                        .iter()
                        .all(|door| (door - z).abs() > 0.99)
                );
                for &other in &positions {
                    assert!(sole.distance(other) > 0.38);
                }
                positions.push(sole);
            });
            assert!(positions.len() <= super::super::seated::CAPACITY);
            if matches!(r.code.as_str(), "Ko" | "KoS" | "KeX") {
                assert!(positions.is_empty());
            } else {
                assert!(!positions.is_empty(), "{}", r.code);
            }
        }
        assert!(seniors > 0);
    }

    #[test]
    fn slots_leave_room_for_people_doors_and_columns() {
        let mut pairs = 0;
        for route in Route::catalog() {
            let slots: Vec<_> = spots(&route, 0).collect();
            let per_car = if route.car_length >= 19. { 4 } else { 3 };
            assert!(
                slots.len() >= SLOTS.min(2 * (route.cars * per_car - 1)),
                "{}",
                route.code
            );
            for (n, &(i, along, depth)) in slots.iter().enumerate() {
                assert!(along.abs() < route.cars as f32 * route.car_length * 0.5);
                assert!(door_clearance(&route, along) > 1.399);
                assert!(depth - 1.77 > 0.9 && 4.98 - depth > 1.3);
                for &(j, other, _) in &slots[..n] {
                    if i % 2 == j % 2 {
                        let gap = (along - other).abs();
                        assert!(gap > 0.9);
                        pairs += usize::from(gap < 2.);
                    }
                }
            }
        }
        assert!(pairs > 5);
    }

    #[test]
    fn served_side_platforms_across_the_catalog() {
        let mut covered = 0;
        let mut excluded = [0; 3];
        for route in Route::catalog() {
            for stop in &route.stops {
                let mut drive = Drive::new(stop);
                drive.start_time(8 * 60);
                let groups = waiting(&route, &drive);
                let count = groups.iter().map(Vec::len).sum::<usize>();
                let centre = route.sample(stop.d);
                let reason = if !stop.serve {
                    Some(0)
                } else if centre.gap < 2. {
                    Some(1)
                } else if centre.gap >= 6. && stop.side == centre.side {
                    Some(2)
                } else {
                    None
                };
                if let Some(reason) = reason {
                    assert_eq!(count, 0);
                    excluded[reason] += 1;
                    continue;
                }
                assert!(
                    (2..=MAX_RIDERS).contains(&count),
                    "{} {}",
                    route.code,
                    stop.code
                );
                covered += 1;
                let floor = if route.car_length < 17. { 1.03 } else { 1.13 };
                drive.view(View::Platform);
                let eye = drive.camera(&route).0;
                for body in waiting(&route, &drive).iter().step_by(2).flatten() {
                    assert!((body.w_axis.truncate() - eye).with_y(0.).length() >= 8.);
                }
                for body in groups.iter().step_by(2).flatten() {
                    let p = body.w_axis.truncate();
                    // Recover longitudinal position on curved platforms.
                    let mut d = stop.d;
                    for _ in 0..5 {
                        let f = route.sample(d);
                        d += (p - f.p).dot(f.f);
                    }
                    let f = route.sample(d);
                    let x = (p - f.p).dot(f.r) * centre.side;
                    let depth = if x < 0. { -x } else { x - f.gap };
                    assert!(
                        (2.7..3.6).contains(&depth),
                        "{} {} {depth}",
                        route.code,
                        stop.code
                    );
                    assert!(((p - f.p).dot(f.up) - floor).abs() < 0.03);
                    assert!((d - stop.d).abs() < stop.length * 0.5 - 2.5);
                    let door_gap = door_clearance(&route, d - stop.d);
                    assert!(door_gap > 1.3, "{} {} {door_gap}", route.code, stop.code);
                }
            }
        }
        assert!(covered > 1000);
        assert!(excluded.iter().all(|&n| n > 0));
    }

    #[test]
    fn motion_holds_and_flows_across_clock_boundaries() {
        let pose = |t| shift(217, t, 13231, 0.63);
        let mut held = 0;
        for i in 0..600 {
            let t = i as f64 / 10.;
            held += usize::from(pose(t) == pose(t + 0.1));
        }
        assert!((400..580).contains(&held));
        for hour in 1..=24 {
            let t = hour as f64 * 3600.;
            let next = t % 86400.;
            assert!((pose(t - 0.001) - pose(next)).abs() < 0.005);
            assert!((density(t - 0.001) - density(next)).abs() < 0.00001);
        }
    }

    #[test]
    fn outfits_and_waiting_positions_are_bounded() {
        for (m, split) in models().into_iter().zip(splits()) {
            assert!(split > 0 && (split as usize) < m.indices.len() && split % 3 == 0);
            let (body, head) = m.indices.split_at(split as usize);
            let body: std::collections::HashSet<_> = body.iter().copied().collect();
            assert!(head.iter().all(|i| !body.contains(i)));
            assert!(
                !m.indices.is_empty() && m.indices.iter().all(|&i| (i as usize) < m.vertices.len())
            );
        }
        for r in Route::catalog().iter().filter(|r| r.code == "K2") {
            let s = r.stops.iter().find(|s| s.code == "209").unwrap();
            let mut d = Drive::new(s);
            d.start_time(8 * 60);
            let peak = waiting(r, &d);
            assert_eq!(peak, waiting(r, &d));
            for pair in peak.chunks_exact(2) {
                assert_eq!(pair[0].len(), pair[1].len());
            }
            let count = peak.iter().map(Vec::len).sum::<usize>();
            assert!((40..=MAX_RIDERS).contains(&count));
            assert!(peak.iter().flatten().all(Mat4::is_finite));
            for transform in peak.iter().step_by(2).flatten() {
                let p = transform.w_axis.truncate();
                let f = r.sample(s.d);
                let x = (p - f.p).dot(f.r);
                assert!(x.abs().min((x - f.gap * f.side).abs()) > 2.1);
            }
            d.start_time(23 * 60);
            assert!(waiting(r, &d).iter().map(Vec::len).sum::<usize>() < count);
        }
    }
}
