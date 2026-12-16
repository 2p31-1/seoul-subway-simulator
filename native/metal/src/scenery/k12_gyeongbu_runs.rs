//! Cab references A 63:58–64:03 and G 04:10–04:50 in
//! docs/photo-audit/k12-gyeongbu-runs.md. Heights and pier pitch are estimates.
use super::*;

pub(super) fn draw(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    match route.code.as_str() {
        "K1S" | "K1D" => dangjeong(m, route, lo, hi),
        "K1G" => gwangmyeong(m, route, lo, hi),
        _ => {}
    }
}

// The yard lead crosses the cutting at a very shallow angle, not a tunnel.
// Esri World Imagery (126.947–126.949 E, 37.334–37.337 N) and the ends
// of seoul-yards.bin place the skew deck between z 25576 and 25694.
// Keep the same footprint for both services and both running directions.
fn dangjeong(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    let Some(stop) = route.stops.iter().find(|s| s.code == "P151") else {
        return;
    };
    let d = stop.d + route.dir as f32 * 923.;
    if !(lo..hi).contains(&d) {
        return;
    }
    let y = route.sample(d).p.y + 9.9;
    let a = Vec3::new(-2610.5, y, 25576.);
    let b = Vec3::new(-2648., y, 25694.);
    let across = (b - a).cross(Vec3::Y).normalize();
    // Leave the existing 7.93 m catenary portals and the full four-road
    // envelope clear. Do not put intermediate columns on the freight road.
    m.beam(a, b, 12., 0.56, CAST | 0x9b9990);
    for side in [-1., 1.] {
        let girder = across * (side * 4.95) - Vec3::Y * 0.59;
        m.beam(a + girder, b + girder, 0.54, 0.68, 0x656766);
        let edge = across * (side * 5.86);
        let curb = edge + Vec3::Y * 0.41;
        m.beam(a + curb, b + curb, 0.3, 0.32, 0x9b9990);
        for h in [0.92, 1.32] {
            let p = edge + Vec3::Y * h;
            m.beam(a + p, b + p, 0.1, 0.07, 0x7b8280);
        }
        for i in 0..=40 {
            let p = a.lerp(b, i as f32 / 40.) + edge;
            m.beam(p + Vec3::Y * 0.5, p + Vec3::Y * 1.34, 0.07, 0.07, 0x737b7c);
        }
    }
    // The outer rails shift a few metres west over this span. Step both
    // pier rows with them, spanning all four tracks with each crosshead.
    for i in 0..=10 {
        let t = i as f32 / 10.;
        let z = 25581. + t * 108.;
        let east = Vec3::new(-2611. - t * 2., y - 1.12, z);
        let west = Vec3::new(-2642. - t * 4., y - 1.12, z);
        m.beam(east, west, 1.05, 0.46, 0x787b76);
        for cap in [east, west] {
            m.beam(cap - Vec3::Y * 10.6, cap, 0.96, 1.04, CAST | 0x96958c);
        }
    }
}

// Each track's tunnel flag changes at a different chainage. Use the same
// 5 m slice convention as scenery::tunnel so the walls meet its portal.
fn gwangmyeong(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    let at = |code: &str| route.stops.iter().find(|s| s.code == code).map(|s| s.d);
    let (Some(north), Some(south)) = (at("P144"), at("P144-1")) else {
        return;
    };
    let sign = route.dir as f32;
    let mid = (north + south) * 0.5;
    if lo > north.max(south) || hi < north.min(south) {
        return;
    }
    // G 03:20: fit amber lenses around the existing fluorescent faces,
    // on their own 15 m grid. Stop before the widening station throat.
    let first = (lo.max(north.min(south)) / 15.).ceil() as i32;
    let last = (hi.min(north.max(south)) / 15.).ceil() as i32;
    for i in first..last {
        let at = i as f32 * 15.;
        let f = route.sample(at);
        if !f.tunnel || f.gap > 4.5 || (at - south).abs() < route.platform {
            continue;
        }
        for side in [-1., 1.] {
            let x = offset(f) * 0.5 + side * (width(f) + 0.44 - 0.38);
            block(m, f, [x, 3.01, 0.], [0.05, 0.16, 1.61], LIT | 0xff982c);
        }
    }
    if lo > mid + 400. || hi < mid - 400. {
        return;
    }
    let centre = (mid / 5.).round() as i32;
    let Some(d) = (centre - 20..=centre + 20)
        .map(|i| i as f32 * 5.)
        .find(|&d| {
            route.sample(d).tunnel == (sign > 0.) && route.sample(d - 5.).tunnel != (sign > 0.)
        })
    else {
        return;
    };
    for i in 0..60 {
        let start = d - sign * (i as f32 * 5.);
        let end = start - sign * 5.;
        if !(lo..hi).contains(&start.min(end)) {
            continue;
        }
        let (a, b) = (route.sample(start), route.sample(end));
        for side in [-1., 1.] {
            let rim = |f: Frame| offset(f) * 0.5 + side * (width(f) + 0.68);
            let (x, u) = (rim(a), rim(b));
            // The west wall (left going north) stays high longer under
            // the parallel viaduct. The east wall drops away sooner.
            let west = side == sign;
            let height = |k: i32| {
                let t = k as f32 / 60.;
                6.75 - 6. * if west { t * t } else { t }
            };
            let (h, j) = (height(i), height(i + 1));
            let p = a.at(x, h, 0.);
            let q = b.at(u, j, 0.);
            let face = CAST | if west { 0x939a9f } else { 0xada99c };
            let stain = CAST | if west { 0x606b70 } else { 0x857d68 };
            m.tinted_quad(
                [a.at(x, -1.7, 0.), b.at(u, -1.7, 0.), q, p],
                [face, face, stain, stain],
            );
            m.beam(a.at(x, -1.7, 0.), p, 0.025, 0.025, 0x65686a);
            let joint = Vec3::Y * 0.48;
            m.beam(p - joint, q - joint, 0.04, 0.04, 0x6c6e6d);
            m.beam(p, q, 0.38, 0.19, 0x7c807c);
            if west {
                let edge = Vec3::Y * 0.31;
                m.beam(p + edge, q + edge, 0.24, 0.44, 0x266251);
            }
            for lift in [0.5, 1.] {
                let v = Vec3::Y * lift;
                m.beam(p + v, q + v, 0.06, 0.06, 0x667775);
            }
            for post in [p, p.lerp(q, 0.5)] {
                m.beam(post, post + Vec3::Y, 0.08, 0.08, 0x586968);
            }
        }
    }
}
