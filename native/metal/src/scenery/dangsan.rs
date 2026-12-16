//! Rebuilt Dangsan railway bridge. JoongAng 3840196 gives 1,360 m and
//! 21 piers; span spacing and section dimensions are visual estimates from
//! Commons: Dangsan_Railway_Bridge_Han_River.jpg.
use super::{
    CAST, CONCRETE, Frame, Land, Mesh, Route, SLAB, STEEL, axis, block, offset, strip, width,
};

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

// docs/seoul-footage.md, Hapjeong → Dangsan: high paired screens with
// crossbars (00:12), open river (00:28), opaque curve (00:53). End lengths
// are approximations, not distances inferred from video playback time.
const SCREEN: [[f32; 3]; PANELS as usize + 1] = include!(concat!(env!("OUT_DIR"), "/dangsan.rs"));
const CURB: f32 = 0.28;

fn deck_edge(f: Frame, side: f32) -> f32 {
    offset(f) * 0.5 + side * width(f)
}

fn walkway(m: &mut Mesh, a: Frame, b: Frame, s: f32, i: i32) {
    let (x, u) = (deck_edge(a, s), deck_edge(b, s));
    let band = |m: &mut Mesh, inset: f32, y, w: f32, h, color| {
        strip(m, a, b, x - s * inset, u - s * inset, y, y, s * w, h, color);
    };
    // Raised covers between the ballast shoulder and the stained curb.
    // Split the surface itself at each joint rather than overlaying decals.
    band(m, 0.97, -0.65, 0., 0.51, CAST | 0x938577);
    let at = |t, inset: f32, h| {
        a.at(x - s * inset, h, 0.)
            .lerp(b.at(u - s * inset, h, 0.), t)
    };
    for j in 0..4 {
        let start = j as f32 * 0.25;
        let seam = start + if j == 0 { 0.008 } else { 0.004 };
        let cover = [0xc3b299, 0xbcac98, 0xbfb09c, 0xc6b59f][((i + j) % 4) as usize];
        for (t, end, color) in [(start, seam, 0x524a42), (seam, start + 0.25, SLAB | cover)] {
            m.quad(
                at(t, 0.97, -0.14),
                at(end, 0.97, -0.14),
                at(end, 0.16, -0.14),
                at(t, 0.16, -0.14),
                color,
            );
        }
    }
    band(m, 0.16, -0.14, 0., CURB + 0.14, CAST | 0x99958b);
    band(m, 0.16, CURB, 0.16, 0., CAST | 0xbcb6a6);
    band(m, 0., -0.65, 0., CURB + 0.65, CAST | 0x998674);

    let [top, bend, _] = SCREEN[i as usize];
    let [end, lean, _] = SCREEN[i as usize + 1];
    if top == 0. || end == 0. {
        // Two continuous rails as in the web front view, with the fine
        // intermediate pickets visible in the Commons broadside photo.
        for y in [0.36, 0.93] {
            band(m, 0.12, y, 0., 0.06, 0x717977);
            band(m, 0.12, y + 0.06, 0.08, 0., 0xbcc0ba);
            band(m, 0.04, y, 0., 0.06, 0x95887b);
        }
        for j in 0..20 {
            let t = j as f32 / 20.;
            if j % 10 == 0 {
                m.cuboid(
                    at(t, 0.08, 0.64),
                    a.r,
                    a.up,
                    a.f,
                    [0.1, 0.72, 0.08].into(),
                    0x495354,
                );
            } else {
                let foot = at(t, 0.08, 0.4);
                let head = at(t, 0.08, 0.95);
                let half = a.f * 0.012;
                m.quad(foot - half, foot + half, head + half, head - half, STEEL);
            }
        }
        return;
    }

    let north = i > PANELS / 2;
    let rows = if north { 10 } else { 5 };
    let at = |f: Frame, x, top, bend, t: f32| {
        let inset = 0.08 + bend * ((t - 0.8).max(0.) * 5.).powi(2);
        f.at(x - s * inset, CURB + t * (top - CURB), 0.)
    };
    let p = |t| at(a, x, top, bend, t);
    let q = |t| at(b, u, end, lean, t);
    for j in 0..rows {
        let t = j as f32 / rows as f32;
        let seam = (j as f32 + 0.06) / rows as f32;
        let z = (j + 1) as f32 / rows as f32;
        let paint = if north { 0x677681 } else { 0xbec6bf };
        m.quad(p(t), q(t), q(seam), p(seam), 0x586360);
        m.quad(p(seam), q(seam), q(z), p(z), CAST | paint);
    }
    let dx = a.r * 0.08;
    m.quad(p(1.) - dx, q(1.) - dx, q(1.) + dx, p(1.) + dx, STEEL);
    let post = |m: &mut Mesh, point: &dyn Fn(f32) -> glam::Vec3| {
        for (lo, hi) in [(0., 0.8), (0.8, 0.9), (0.9, 1.)] {
            m.beam(point(lo), point(hi), 0.16, 0.14, 0x657572);
        }
    };
    post(m, &p);
    if i + 1 == PANELS || SCREEN[i as usize + 2][0] == 0. {
        post(m, &q);
    }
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

    // Keep transverse ties above the shared catenary portals.
    let [top, bend, tie] = SCREEN[i as usize];
    if tie > 0. {
        let mid = offset(a) * 0.5;
        for s in [-1., 1.] {
            block(
                m,
                a,
                [deck_edge(a, s) - s * (0.08 + bend), (tie + top) * 0.5, 0.],
                [0.16, tie - top, 0.14],
                STEEL,
            );
        }
        block(
            m,
            a,
            [mid, tie + 0.08, 0.],
            [2. * (width(a) - bend), 0.16, 0.18],
            STEEL,
        );
    }
    for (inset, ya, yb, color) in [(0., -0.65, -0.65, CONCRETE), (0.55, y, z, 0xa5acad)] {
        m.quad(
            a.at(deck_edge(a, -1.) + inset, ya, 0.),
            b.at(deck_edge(b, -1.) + inset, yb, 0.),
            b.at(deck_edge(b, 1.) - inset, yb, 0.),
            a.at(deck_edge(a, 1.) - inset, ya, 0.),
            color,
        );
    }
    for s in [-1., 1.] {
        let (x, u) = (deck_edge(a, s), deck_edge(b, s));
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

        walkway(m, a, b, s, i);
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
    fn walkway_covers_meet_at_panel_boundaries_on_both_sides() {
        let routes = Route::catalog();
        for r in routes.iter().filter(|r| r.code == "K2") {
            let d = r.stops.iter().find(|s| s.code == "237").unwrap().d + 625. * r.dir as f32;
            let (a, b) = (r.sample(d), r.sample(d + 5.));
            for side in [-1., 1.] {
                let mut mesh = Mesh::default();
                walkway(&mut mesh, a, b, side, panel(r, d).unwrap());
                let points: Vec<_> = mesh
                    .vertices
                    .iter()
                    .map(|v| {
                        let xyz = bytemuck::cast_slice::<_, f32>(std::slice::from_ref(v));
                        glam::Vec3::from_slice(xyz)
                    })
                    .collect();
                for inset in [0.16, 0.97] {
                    let edge = |f| deck_edge(f, side) - side * inset;
                    let start = a.at(edge(a), -0.14, 0.);
                    let end = b.at(edge(b), -0.14, 0.);
                    for j in 0..=4 {
                        let joint = start.lerp(end, j as f32 / 4.);
                        assert!(points.iter().any(|p| p.distance(joint) < 0.002));
                    }
                }
            }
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
                let mut top = f32::NEG_INFINITY;
                for vertex in &mesh.vertices {
                    let xyz = bytemuck::cast_slice::<_, f32>(std::slice::from_ref(vertex));
                    assert!(xyz[..3].iter().all(|v| v.is_finite()));
                    // Measure against the canted deck, not world vertical.
                    let p = glam::Vec3::from_slice(xyz);
                    let height = |f: Frame| (p - f.p).dot(f.up);
                    top = top.max(height(a).min(height(b)));
                }
                let expected = if i < 44 {
                    3.03
                } else if i < 224 {
                    1.0
                } else if i < 230 {
                    1. + (i - 223) as f32 * 4.78 / 6.
                } else if i >= 236 && i % 4 == 0 {
                    8.38
                } else {
                    5.78
                };
                assert!((top - expected).abs() < 0.1, "panel {i}: {top}");
            }
            assert!(seen.into_iter().all(|v| v));
        }
        assert_eq!(directions, 2);
    }
}
