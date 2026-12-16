//! Audit admitted building footprints against densely sampled track.
use super::*;

fn land_for<'a>(atlas: &'a Atlas, route: &Route, d: f32) -> Land<'a> {
    Land {
        atlas,
        samples: (-40..=40)
            .map(|i| seongsu::outer(route, d + i as f32 * 20.))
            .collect(),
        campus: None,
        konkuk: route
            .stops
            .iter()
            .find(|s| route.code == "K2" && s.code == "212")
            .map(|s| route.sample(s.d)),
    }
}

fn report(code: &str, dir: i32, stop: &str, offset: f32) {
    let atlas = Atlas::load();
    let route = Route::catalog()
        .into_iter()
        .find(|r| r.code == code && r.dir == dir)
        .unwrap();
    let s = route.stops.iter().find(|s| s.name == stop).unwrap();
    let d0 = s.d + offset;
    let land = land_for(&atlas, &route, d0);
    let dense: Vec<Frame> = (-600..=600).map(|i| route.sample(d0 + i as f32)).collect();
    for rows in atlas.buildings.values() {
        for row in rows {
            let r = row.0;
            let (f, d) = land.nearest(r[0], r[1]);
            if d > 90. || d >= width(f) + r[2].hypot(r[3]) * 0.5 + 3. {
                continue;
            }
            let ok = footprint_clear(&land, &r);
            let (right, fwd) = building_axes(r[4]);
            let half = glam::Vec2::new(r[2] * 0.5, r[3] * 0.5);
            // True gap from the bare wall to every outer track centreline.
            let mut gap = f32::INFINITY;
            let mut at = 0.;
            for (i, t) in dense.iter().enumerate() {
                for k in [0., offset_of(*t)] {
                    let p = t.at(k, 0., 0.);
                    let l = glam::Vec2::new(
                        (p.x - r[0]) * right.x + (p.z - r[1]) * right.z,
                        (p.x - r[0]) * fwd.x + (p.z - r[1]) * fwd.z,
                    );
                    let g = (l.abs() - half).max(glam::Vec2::ZERO).length();
                    if g < gap {
                        gap = g;
                        at = i as f32 - 600.;
                    }
                }
            }
            let ground = land.ground(r[0], r[1]);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for i in -4..=4 {
                for j in -4..=4 {
                    let q = Vec3::new(r[0], 0., r[1])
                        + right * (r[2] * 0.5 * i as f32 / 4.)
                        + fwd * (r[3] * 0.5 * j as f32 / 4.);
                    let g = land.ground(q.x, q.z);
                    lo = lo.min(g);
                    hi = hi.max(g);
                }
            }

            println!(
                "{code} row {:?} admitted={ok} wall_to_rail={gap:.1}m at {at:+.0}m width={:.2} rail_y={:.1} ground={ground:.1} footprint={lo:.1}..{hi:.1} tunnel={}",
                r,
                width(f),
                f.p.y,
                f.tunnel
            );
        }
    }
}

fn offset_of(f: Frame) -> f32 {
    offset(f)
}

#[test]
#[ignore = "loads the public Seoul atlas"]
fn audit_doksan_and_jamsillaru() {
    report("K1S", -1, "독산", 919.);
    report("K2", 1, "잠실나루", 300.);
}

fn line(code: &str, dir: i32) -> Route {
    Route::catalog()
        .into_iter()
        .find(|r| r.code == code && r.dir == dir)
        .unwrap()
}

#[test]
#[ignore = "loads the public Seoul atlas"]
fn jamsillaru_block_stands_on_the_cutting_edge() {
    let atlas = Atlas::load();
    let route = line("K2", 1);
    let stop = route.stops.iter().find(|s| s.name == "잠실나루").unwrap();
    let land = land_for(&atlas, &route, stop.d + 300.);
    // OSM block (137 x 49 m) 14.9 m from the rail at the tunnel descent.
    let row = [11265., 5588., 137., 49., 2737., 47., 2., 12.];
    assert!(footprint_clear(&land, &row));
    let (right, fwd) = building_axes(row[4]);
    let base = Vec3::new(row[0], land.ground(row[0], row[1]), row[1]);
    let floor = footprint_floor(&land, base, right, fwd, row[2], row[3]);
    assert!(base.y - floor > 10., "{} {floor}", base.y);
    let mut mesh = Mesh::default();
    building(&mut mesh, &land, &row);
    let low = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!(low <= floor, "bottom {low} above terrain {floor}");
    // Roof height is unchanged.
    let high = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MIN, f32::max);
    assert!(high >= base.y + row[5] - 0.01);
}

#[test]
#[ignore = "loads the public Seoul atlas"]
fn doksan_trackside_blocks_stay_clear_of_both_tracks() {
    for code in ["K1S", "K1G", "K1D"] {
        for dir in [1, -1] {
            let route = line(code, dir);
            let Some(near) = route.stops.iter().find(|s| s.name == "독산").map(|s| s.d) else {
                continue;
            };
            for (row, gap) in [
                ([-8181., 10225., 62., 43., 2809., 82., 2., 20.], 8.4),
                ([-8166., 10272., 62., 44., -339., 72., 2., 18.], 9.9),
            ] {
                let (right, fwd) = building_axes(row[4]);
                let half = glam::Vec2::new(row[2] * 0.5, row[3] * 0.5);
                let mut best = f32::INFINITY;
                for i in -2500..=2500 {
                    let t = route.sample(near + i as f32);
                    for k in [0., offset(t)] {
                        let p = t.at(k, 0., 0.);
                        let q = glam::Vec2::new(
                            (p.x - row[0]) * right.x + (p.z - row[1]) * right.z,
                            (p.x - row[0]) * fwd.x + (p.z - row[1]) * fwd.z,
                        );
                        best = best.min((q.abs() - half).max(glam::Vec2::ZERO).length());
                    }
                }
                // Both tracks keep the 2.65 m envelope, 3 m margin and fascia.
                assert!(
                    best > 2.65 + 3. + FASCIA_REACH,
                    "{code} {dir} {row:?} {best}"
                );
                // The northbound window measures 8.4 / 9.9 m (see the audit).
                if dir == -1 {
                    assert!((best - gap).abs() < 1.5, "{code} {dir} {row:?} {best}");
                }
            }
        }
    }
}
