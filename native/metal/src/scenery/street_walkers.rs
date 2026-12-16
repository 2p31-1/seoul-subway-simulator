//! Sidewalk runs are owned by the streamed landscape, not the train or stop.
use super::{Land, Mesh, TILE, Vec3, hanyang, seongsu_blocks, street_trees};
use glam::{Mat4, Quat, Vec3Swizzles};
use std::f32::consts::PI;

pub(crate) const LIMIT: usize = 96;
pub(super) const RADIUS: f32 = 166.;

#[derive(Clone, Copy)]
pub(crate) struct Walker {
    a: Vec3,
    b: Vec3,
    yaw: f32,
    length: f32,
    phase: f32,
    speed: f32,
    rank: f32,
    height: f32,
    outfit: f32,
}

fn density(clock: f64) -> f32 {
    let h = (clock / 3600.).rem_euclid(24.) as f32;
    let rush = 0f32
        .max(1. - (h - 8.25).abs() / 1.8)
        .max(1. - (h - 18.25).abs() / 2.1);
    let active = ((h - 5.).min(24. - h) * 0.5).clamp(0., 1.);
    0.08 + active * 0.5 + rush * 0.42
}

pub(super) fn paths(
    mesh: &mut Mesh,
    land: &Land,
    row: &[f32; 16],
    a: Vec3,
    b: Vec3,
    local: bool,
    boulevard: bool,
) {
    let [
        x,
        z,
        u,
        _,
        width,
        bridge,
        _,
        back,
        freeway,
        _,
        _,
        crossing,
        ..,
    ] = *row;
    let len = a.xz().distance(b.xz());
    // Smaller streets have power poles and no continuous native footway.
    if bridge != 0.
        || freeway != 0.
        || width < 7.
        || len < 9.
        || (a.y - b.y).abs() >= len * 0.1
        || (!local && crossing != 0.)
    {
        return;
    }
    let (from, to, cross) = if local {
        land.atlas.seongsu.bounds(row, len)
    } else {
        (0., len, 0.)
    };
    if to - from < 9. || (crossing != 0. && cross < from + 2.5) {
        return;
    }
    let along = (b - a) / len;
    let right = along.cross(Vec3::Y).normalize();
    let activity =
        0.15 + if x.hypot(z - 4400.) < 14800. {
            0.28
        } else {
            0.
        } + if width >= 10. { 0.29 } else { 0. };
    for sign in [1., -1.] {
        if sign < 0. && (boulevard || back == 0.) {
            continue;
        }
        let mut seed =
            (x as f64 * 3917. + z as f64 * 16753. + u as f64 * 617. + sign as f64 * 84673.).round()
                as i32 as u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        let occupied = random() <= activity;
        if !occupied && (local || boulevard) {
            continue;
        }
        // Native trees are set farther back than web tree pits. Stay between
        // the guard at 0.38 m and the tactile strip at 1.61 m.
        let lateral = right * sign;
        let edge = a + lateral * (width * 0.5);
        let offset = 1.18 + random() * 0.09;
        let base = edge + lateral * offset + Vec3::Y * if boulevard { 0.17 } else { 0.135 };
        let mut start = None;
        let mut paving = None;
        // Half the web sample pitch: the 0.88 m inflated obstacle leaves
        // at least 0.55 m for a moving foot even between adjacent samples.
        const STEP: f32 = 0.65;
        let mut t = from + 0.35;
        loop {
            let end = t >= to;
            let p = base + along * t;
            let clear = !end
                && !(land.campus.is_some() && hanyang::patch(p.x, p.z))
                && street_trees::clear(land, p, 0.88)
                && (!local || land.atlas.seongsu.clear(p, 0.88))
                && !seongsu_blocks::WORKSHOPS
                    .iter()
                    .any(|r| street_trees::building_hit(p, 1.28, r));
            let rise = if clear {
                p.y - street_trees::surface(land, p)
            } else {
                f32::INFINITY
            };
            // Outside the two surveyed sidewalks, continue the slab through
            // lamp and waiting gaps, regardless of the population roll.
            if !local && !boulevard {
                if rise < 1.9 {
                    paving.get_or_insert(t);
                } else if let Some(lo) = paving.take() {
                    let hi = t - STEP;
                    if hi - lo >= 5. {
                        let mut strip = |offset, y, w, h, color| {
                            let centre = edge + lateral * offset + Vec3::Y * y;
                            mesh.beam(
                                centre + along * (lo - 0.55),
                                centre + along * (hi + 0.55).min(to),
                                w,
                                h,
                                color,
                            );
                        };
                        let side = if width >= 10. { 2.56 } else { 1.64 };
                        strip(0.1 + side * 0.5, -0.865, side, 2., TILE | 0xbab3a6);
                        strip(0.075, 0.07, 0.198, 0.236, 0xc6c4bd);
                        if side > 2. {
                            strip(1.61, 0.14, 0.27, 0.016, 0xd4a545);
                        }
                    }
                }
            }
            if (0.015..0.78).contains(&rise)
                && occupied
                && t >= from + 1.6
                && t < to - 1.5
                && !(sign > 0. && len > 16. && (t - len * 0.5).abs() < 1.5)
                && !(crossing != 0. && (t - cross).abs() < 3.12)
            {
                start.get_or_insert(t);
            } else if let Some(lo) = start.take() {
                let hi = t - STEP;
                if hi - lo >= 5. {
                    let a = base + along * lo;
                    let b = base + along * hi;
                    mesh.walkers.push(Walker {
                        a,
                        b,
                        yaw: along.x.atan2(along.z),
                        length: hi - lo,
                        phase: random() * 2.,
                        speed: 1.04 + random() * 0.48,
                        rank: random(),
                        height: 0.91 + random() * 0.16,
                        outfit: random(),
                    });
                }
            }
            if end {
                break;
            }
            t += STEP;
        }
    }
}

impl Walker {
    fn pose(&self, elapsed: f64) -> Mat4 {
        const TURN: f32 = 0.64;
        let walk = self.length / self.speed;
        let half = walk + TURN;
        let time = (elapsed % (2. * half) as f64) as f32 + self.phase * half;
        let back = time % (2. * half) >= half;
        let part = time % half;
        let progress = (part / walk).min(1.);
        let angle = self.yaw + if back { PI } else { 0. } + PI * ((part - walk) / TURN).max(0.);
        let pos = self
            .a
            .lerp(self.b, if back { 1. - progress } else { progress });
        let mut body = Mat4::from_scale_rotation_translation(
            Vec3::splat(self.height),
            Quat::from_rotation_y(angle),
            pos,
        );
        let step = PI * progress * (self.length / 0.61).round();
        let pace = (part.min(walk - part) * 4.).clamp(0., 1.);
        // Two unused affine components carry the shared commuter morph weights.
        body.x_axis.w = step.sin() * pace;
        body.y_axis.w = step.cos() * pace;
        body
    }
}

pub(crate) fn append<const N: usize>(
    paths: &[Walker],
    eye: Vec3,
    clock: f64,
    elapsed: f64,
    groups: &mut [Vec<Mat4>; N],
) {
    let load = density(clock);
    let mut nearby = Vec::new();
    for w in paths {
        if w.rank > load || w.a.distance_squared(eye) > (RADIUS + w.length).powi(2) {
            continue;
        }
        let pose = w.pose(elapsed);
        let dist = pose.w_axis.truncate().distance_squared(eye);
        if dist < RADIUS * RADIUS {
            nearby.push((dist, pose, w.outfit));
        }
    }
    if nearby.len() > LIMIT {
        nearby.select_nth_unstable_by(LIMIT, |a, b| a.0.total_cmp(&b.0));
        nearby.truncate(LIMIT);
    }
    for (_, pose, outfit) in nearby {
        let id = (outfit * (N / 2) as f32) as usize;
        groups[2 * id].push(pose);
        groups[2 * id + 1].push(pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Drive, Route, scenery};

    #[test]
    fn konkuk_runs_clear_roads_rail_and_buildings_between_samples() {
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K2" && r.dir == 1)
            .unwrap();
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let atlas = scenery::Atlas::load();
        let land = Land {
            atlas: &atlas,
            samples: (-35..=35)
                .map(|i| route.sample(stop.d + i as f32 * 20.))
                .collect(),
            campus: None,
            konkuk: Some(route.sample(stop.d)),
        };
        let mut mesh = Mesh::default();
        for i in 31..=33 {
            for j in 10..=12 {
                for row in atlas.roads.get(&(i, j)).into_iter().flatten() {
                    scenery::road(&mut mesh, &land, &row.0);
                }
            }
        }
        assert!(mesh.walkers.len() >= 3);
        scenery::station(&mut mesh, &route, stop);
        assert!(!mesh.seated.is_empty());
        for w in &mesh.walkers {
            assert!(w.length >= 5.);
            for (_, seat) in &mesh.seated {
                let p = seat.w_axis.truncate();
                let span = w.b - w.a;
                let t = (p - w.a).dot(span) / span.length_squared();
                assert!(p.distance(w.a + span * t.clamp(0., 1.)) > 1.);
            }
            for i in 0..=100 {
                let p = w.a.lerp(w.b, i as f32 / 100.);
                assert!(street_trees::clear(&land, p, 0.51), "{p:?}");
                assert!(p.y > street_trees::surface(&land, p), "{p:?}");
            }
        }
        let mut drive = Drive::new(stop);
        let walker = mesh.walkers[0];
        let pose = walker.pose(drive.elapsed);
        drive.paused = true;
        drive.clock_step(0.5);
        assert_eq!(drive.elapsed, 0.);
        assert_eq!(walker.pose(drive.elapsed), pose);
        drive.paused = false;
        drive.clock = 86399.9;
        drive.clock_step(0.5);
        assert_eq!(drive.elapsed, 0.5);
        assert_ne!(walker.pose(drive.elapsed), pose);
        assert!(drive.clock < 1.);
        for flag in [5, 8, 11] {
            let mut row = [0.; 16];
            row[4] = 10.;
            row[flag] = 1.;
            let mut rejected = Mesh::default();
            paths(&mut rejected, &land, &row, walker.a, walker.b, false, false);
            assert!(rejected.walkers.is_empty() && rejected.vertices.is_empty());
        }
    }

    #[test]
    fn rush_hour_subset_turns_and_nearest_budget() {
        assert_eq!(density(-3600.), density(23. * 3600.));
        assert!(density(8.25 * 3600.) > density(13. * 3600.));
        assert!(density(18.25 * 3600.) > density(13. * 3600.));
        assert!(density(13. * 3600.) > density(2. * 3600.));
        let w = Walker {
            a: Vec3::ZERO,
            b: Vec3::Z * 12.,
            yaw: 0.,
            length: 12.,
            speed: 1.2,
            height: 1.,
            outfit: 0.2,
            phase: 0.,
            rank: 0.5,
        };
        assert_eq!(w.pose(0.), Mat4::IDENTITY);
        assert!(w.pose(0.25).x_axis.w.abs() > 0.9);
        assert_eq!(w.pose(10.32).w_axis.truncate(), w.b);
        assert!(w.pose(10.32).z_axis.x > 0.99);
        assert!(w.pose(11.).z_axis.z < -0.99);
        let people = (0..130)
            .rev()
            .map(|i| {
                let x = Vec3::X * i as f32;
                Walker {
                    a: x,
                    b: w.b + x,
                    ..w
                }
            })
            .collect::<Vec<_>>();
        let draw = |hour, eye| {
            let mut groups = [Vec::new(), Vec::new()];
            append(&people, eye, hour * 3600., 0., &mut groups);
            assert_eq!(groups[0], groups[1]);
            groups[0].clone()
        };
        let peak = draw(8.25, Vec3::ZERO);
        assert_eq!(peak.len(), LIMIT);
        assert!(peak.iter().all(|pose| pose.w_axis.x < LIMIT as f32));
        assert!(draw(2., Vec3::ZERO).is_empty());
        assert!(draw(8.25, Vec3::Z * 400.).is_empty());
    }
}
