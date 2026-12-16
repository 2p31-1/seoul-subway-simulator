use super::{Drive, Mat4, Mesh, Route, Shape, Vec3, Vertex, g};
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

// One slot per side between consecutive door centres. On wider bays
// some partners share the previous bay, leaving loose clusters and gaps.
fn spot(i: usize, seed: u32, doors: usize, pitch: f32) -> (f32, f32) {
    let bay = i / 2 + 1;
    let centre = (bay as f32 - doors as f32 * 0.5) * pitch;
    let room = (pitch * 0.5 - 1.4).clamp(0., 1.05);
    let along = if room < 0.5 {
        centre + (random(seed, 1) * 2. - 1.) * room
    } else {
        let offset = 0.47 + random(seed, 1) * (room - 0.47);
        if bay.is_multiple_of(2) && random(seed, 2) < 0.55 {
            centre - pitch + offset
        } else {
            centre - offset
        }
    };
    // Between the PSD at 1.77 m and the column line at 4.98 m.
    (along, 2.75 + random(seed, 3) * 0.8)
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
    let per_car = if route.car_length >= 19. { 4 } else { 3 };
    let pitch = route.car_length / per_car as f32;
    let doors = route.cars * per_car;
    let campus = route.code == "K2" && stop.code == "209";
    let station = route
        .code
        .bytes()
        .chain(stop.code.bytes())
        .fold(0u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))
        & 0x7fff_ffff;
    let density = density(drive.clock) * (0.74 + random(station, 10) * 0.26);
    for i in 0..SLOTS.min(2 * doors.saturating_sub(1)) {
        let seed = station + i as u32;
        if random(seed, 4) >= density {
            continue;
        }
        let (along, depth) = spot(i, seed, doors, pitch);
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
        let turn = random(seed, 5) * 1.2 - 0.6;
        let forward = -side * f.r * turn.cos() + f.f * turn.sin();
        let right = f.up.cross(forward);
        let height = 0.93 + random(seed, 6) * 0.145;
        let pos = f.at(x, floor, 0.);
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
    pub(super) fn update(&mut self, route: &Route, drive: &Drive, matrices: &mut Vec<Mat4>) {
        for (range, group) in self.ranges.iter_mut().zip(waiting(route, drive)) {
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

    #[test]
    fn slots_leave_room_for_people_doors_and_columns() {
        let mut pairs = 0;
        for i in 0..78 {
            let (along, depth) = spot(i, i as u32, 40, 5.);
            assert!(along.abs() < 100.);
            assert!((along.rem_euclid(5.) - 2.5).abs() > 1.4);
            assert!(depth - 1.77 > 0.9 && 4.98 - depth > 1.3);
            for j in (i % 2..i).step_by(2) {
                let gap = (along - spot(j, j as u32, 40, 5.).0).abs();
                assert!(gap > 0.9);
                pairs += usize::from(gap < 2.);
            }
        }
        assert!((5..35).contains(&pairs));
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
                let pitch = route.car_length / if route.car_length >= 19. { 4. } else { 3. };
                let half_train = route.cars as f32 * route.car_length * 0.5;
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
                    let door_gap = (d - stop.d + half_train).rem_euclid(pitch) - pitch * 0.5;
                    assert!(
                        door_gap.abs() > 1.3,
                        "{} {} {door_gap}",
                        route.code,
                        stop.code
                    );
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
