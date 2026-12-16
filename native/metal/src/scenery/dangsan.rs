//! Rebuilt Dangsan railway bridge. JoongAng 3840196 gives 1,360 m and
//! 21 piers; span spacing and section dimensions are visual estimates from
//! Commons: Dangsan_Railway_Bridge_Han_River.jpg.
use super::{CONCRETE, Frame, Land, Mesh, Route, STEEL, axis, block, offset, strip, width};

const PANELS: i32 = 1360 / 5;
const SPANS: i32 = 22;

// Number the shared 5 m scenery panels from the north end of Dangsan
// platform, not from the moving window or the first wet terrain sample.
fn panel(route: &Route, d: f32) -> Option<i32> {
    if route.code != "K2" {
        return None;
    }
    let station = route.stops.iter().find(|s| s.code == "237")?;
    let distance = (d + 2.5 - station.d) * route.dir as f32 - station.length * 0.5;
    let index = (distance / 5.).floor() as i32;
    (0..PANELS).contains(&index).then_some(index)
}

// Snap bearings to panel boundaries so adjoining webs meet exactly.
fn section(i: i32) -> (f32, bool) {
    let span = (i * SPANS + PANELS / 2) / PANELS;
    let bearing = (span * PANELS + SPANS / 2) / SPANS;
    let haunch = (1. - (i - bearing).abs() as f32 / 6.).max(0.);
    (-2.65 - 1.45 * haunch * haunch, i == bearing)
}

fn support(m: &mut Mesh, f: Frame, land: &Land, abutment: bool) {
    let mid = offset(f) * 0.5;
    let p = axis(f);
    let depth = (p.y - land.ground(p.x, p.z)).max(5.) + 0.8;
    if abutment {
        let w = width(f) - 0.55;
        m.quad(
            f.at(mid - w, -1.03, 0.),
            f.at(mid + w, -1.03, 0.),
            f.at(mid + w, -4.1, 0.),
            f.at(mid - w, -4.1, 0.),
            0xcacfcc,
        );
        block(
            m,
            f,
            [mid, -(depth + 4.1) * 0.5, 0.],
            [2. * width(f), depth - 4.1, 3.4],
            CONCRETE,
        );
        return;
    }
    block(m, f, [mid, -4.26, 0.], [6.6, 0.32, 2.6], 0x505354);
    block(m, f, [mid, -4.68, 0.], [7.8, 0.52, 3.3], 0xb5b6b2);
    let y = -(depth + 4.94) * 0.5;
    let h = depth - 4.94;
    block(m, f, [mid, y, 0.], [5.4, h, 2.2], 0xbfc2c2);
    for x in [-2.45, -1.55, 1.55, 2.45] {
        block(m, f, [mid + x, y, 0.], [0.48, h, 2.58], 0xd5d7d6);
    }
    block(m, f, [mid, -depth + 0.6, 0.], [9.2, 1.2, 4.6], 0x797970);
}

/// Replaces base, pier and generic bridge only. The shared running rails,
/// ballast, sleepers and catenary remain on their original alignments.
pub(super) fn draw(m: &mut Mesh, route: &Route, d: f32, a: Frame, b: Frame, land: &Land) -> bool {
    let Some(i) = panel(route, d) else {
        return false;
    };
    let (a, b) = if route.dir > 0 { (a, b) } else { (b, a) };
    let (y, bearing) = section(i);
    let (z, _) = section(i + 1);
    if bearing {
        support(m, a, land, i == 0);
    }
    if i + 1 == PANELS {
        support(m, b, land, true);
    }

    let edge = |f: Frame, s: f32| offset(f) * 0.5 + s * width(f);
    for (inset, ya, yb, color) in [(0., -0.65, -0.65, CONCRETE), (0.55, y, z, 0xa5acad)] {
        m.quad(
            a.at(edge(a, -1.) + inset, ya, 0.),
            b.at(edge(b, -1.) + inset, yb, 0.),
            b.at(edge(b, 1.) - inset, yb, 0.),
            a.at(edge(a, 1.) - inset, ya, 0.),
            color,
        );
    }
    for s in [-1., 1.] {
        let (x, u) = (edge(a, s), edge(b, s));
        strip(m, a, b, x, u, -0.65, -0.65, 0., -0.38, 0x938b7c);
        strip(m, a, b, x, u, -1.03, -1.03, -0.55 * s, 0., CONCRETE);
        let (l, r) = (x - 0.55 * s, u - 0.55 * s);
        m.quad(
            a.at(l, -1.03, 0.),
            b.at(r, -1.03, 0.),
            b.at(r, z, 0.),
            a.at(l, y, 0.),
            0xe8e9e5,
        );
        strip(m, a, b, l, r, y, z, 0.08 * s, 0., 0xcacfcc);

        // Low open balustrade along the inspection walk, outside the masts.
        strip(m, a, b, x, u, -0.48, -0.48, -0.84 * s, 0., CONCRETE);
        let inner = 0.84 * s;
        strip(m, a, b, x - inner, u - inner, -0.65, -0.65, 0., 0.17, STEEL);
        strip(m, a, b, x, u, -0.65, -0.65, 0., 0.33, 0x958a78);
        for h in [-0.26, 0.64] {
            strip(m, a, b, x, u, h, h, 0., 0.065, 0xaba69b);
        }
        for j in 0..10 {
            let t = j as f32 / 10.;
            let foot = a.at(x, -0.32, 0.).lerp(b.at(u, -0.32, 0.), t);
            let head = a.at(x, 0.7, 0.).lerp(b.at(u, 0.7, 0.), t);
            let half = a.f * if j % 5 == 0 { 0.04 } else { 0.017 };
            m.quad(foot - half, foot + half, head + half, head - half, STEEL);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_has_two_abutments_and_twenty_one_intermediate_bearings() {
        let bearings: Vec<_> = (0..=PANELS).filter(|&i| section(i).1).collect();
        assert_eq!(bearings.len(), 23);
        assert_eq!(bearings[0], 0);
        assert_eq!(bearings[22], PANELS);
        for pair in bearings.windows(2) {
            assert!(section(pair[0]).0 < section((pair[0] + pair[1]) / 2).0);
        }
    }

    #[test]
    fn only_dangsan_panels_in_both_directions() {
        let atlas = super::super::Atlas::default();
        let mut directions = 0;
        for r in Route::catalog().iter().filter(|r| r.code == "K2") {
            directions += 1;
            let mut seen = [false; PANELS as usize];
            for k in 0..(r.length / 5.) as i32 {
                let d = k as f32 * 5.;
                let Some(i) = panel(r, d) else { continue };
                assert!(!seen[i as usize]);
                seen[i as usize] = true;
                let (a, b) = (r.sample(d), r.sample(d + 5.));
                assert!(!a.tunnel && (-6650.0..-5800.).contains(&a.p.x));
                let land = Land {
                    atlas: &atlas,
                    samples: vec![a, b],
                    campus: None,
                    konkuk: None,
                };
                let mut mesh = Mesh::default();
                assert!(draw(&mut mesh, r, d, a, b, &land));
                assert!(!mesh.indices.is_empty());
                for vertex in &mesh.vertices {
                    let xyz = bytemuck::cast_slice::<_, f32>(std::slice::from_ref(vertex));
                    assert!(xyz[..3].iter().all(|v| v.is_finite()));
                    // Measure against the canted deck, not world vertical.
                    let p = glam::Vec3::from_slice(xyz);
                    let height = |f: Frame| (p - f.p).dot(f.up);
                    assert!(height(a).min(height(b)) < 0.72);
                }
            }
            assert!(seen.into_iter().all(|v| v));
        }
        assert_eq!(directions, 2);
    }
}
