//! K1S southbound cab: https://youtu.be/S9hQu2RW5nw (seconds below).
//! See docs/photo-audit/k12-south-runs.md. Distances are from the named
//! station towards Sinchang, including when rendering the return run.
use super::*;
use crate::mesh::GLASS;

#[derive(Clone, Copy)]
enum Profile {
    Songtan,
    Tangjeong,
    Gallery,
    Onyang,
    West,
}

pub(super) fn draw(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    if route.code != "K1S" {
        return;
    }
    let dir = route.dir as f32;
    // Conservative extents between mapped crossings in seoul-streets.bin.
    // P162: cream panels after the green fence, ending before the next
    // overpass (5890–5930 s; crossings at z=55038 and z=56080).
    // P173: blue/glazed pair around the skew motorway at x=8120 (8960–8980).
    // P174: open-sided gallery between the two road bridges at x=4128
    // and x=3590 (9220–9250); blue screens beyond the bend (9280–9300).
    // P176: asymmetric green glazing before the fields (9330–9370).
    for (code, first, last, profile) in [
        ("P162", 980., 1630., Profile::Songtan),
        ("P173", 1050., 1550., Profile::Tangjeong),
        ("P174", 2860., 3300., Profile::Gallery),
        ("P174", 4080., 4600., Profile::Onyang),
        ("P176", 200., 850., Profile::West),
    ] {
        let Some(stop) = route.stops.iter().find(|s| s.code == code) else {
            continue;
        };
        let origin = stop.d + dir * first;
        let local = |d: f32| ((d - origin) * dir).clamp(0., last - first);
        let (u, v) = (local(lo), local(hi));
        if u == v {
            continue;
        }
        // Keep bays on the same grid when the moving scene window changes.
        let frame = |t| {
            let mut f = route.sample(origin + t * dir);
            f.p = axis(f);
            f.up = Vec3::Y;
            f.r = f.f.cross(f.up).normalize() * dir;
            f.f = f.up.cross(f.r);
            if matches!(profile, Profile::Songtan) {
                // Four roads here, but the exported gap spans only two.
                // Follow the east edge surveyed on the down local instead
                // of putting the wall between the two pairs on the return.
                let z = f.p.z;
                let x = if z < 55735. {
                    6736.4 - (z - 55336.5) * 0.0805
                } else {
                    6704.3 - (z - 55735.) * 0.092
                };
                f.p = Vec3::new(x, f.p.y, z);
            }
            f
        };
        let start = u.min(v);
        let end = u.max(v);
        for i in (start / 5.).floor() as i32..(end / 5.).ceil() as i32 {
            let t = i as f32 * 5.;
            let (a, b) = (frame(t.max(start)), frame((t + 5.).min(end)));
            let post = (t >= start).then_some(a);
            let last_post = (t + 5. == last - first && end == last - first).then_some(b);
            let joints = post.into_iter().chain(last_post);
            if matches!(profile, Profile::Gallery) {
                gallery(m, a, b, joints);
                continue;
            }
            for side in [-1., 1.] {
                let (x, sill, top, trim, pane) = match profile {
                    Profile::Songtan if side > 0. => continue,
                    Profile::Songtan => (0., 1.45, 4.2, 0xc7b7a5, CAST | 0x666f52),
                    Profile::Tangjeong => (side * 5.2, 2.65, 3.7, 0x527fa3, GLASS | 0x94b4ab),
                    Profile::Onyang | Profile::West => (
                        side * 5.35,
                        if side < 0. { 2.65 } else { 2.05 },
                        if side < 0. { 4.05 } else { 2.55 },
                        if matches!(profile, Profile::West) {
                            0x799597
                        } else {
                            0x6599be
                        },
                        GLASS | 0x87aba5,
                    ),
                    Profile::Gallery => unreachable!(),
                };
                let band = |m: &mut Mesh, y, h, color| strip(m, a, b, x, x, y, y, 0., h, color);
                let foot = if matches!(profile, Profile::Songtan) {
                    -3.4
                } else {
                    -1.45
                };
                band(m, foot, 0.53 - foot, GRANITE | 0x999993);
                band(m, 0.53, sill - 0.53, pane);
                band(m, sill, top - sill, CAST | trim);
                // Tie the cantilevered sill back to the common ballast deck.
                if matches!(profile, Profile::Songtan) {
                    if dir > 0. {
                        strip(m, a, b, x, x, -0.52, -0.52, 3.2, 0., CONCRETE);
                    }
                } else {
                    strip(m, a, b, x, x, -0.52, -0.52, -side * 1.1, 0., CONCRETE);
                }
                for y in [0.53, sill, top] {
                    m.beam(a.at(x, y, 0.), b.at(x, y, 0.), 0.11, 0.09, STEEL);
                }
                if matches!(profile, Profile::Songtan) {
                    for row in 1..6 {
                        let y = sill + (top - sill) * row as f32 / 6.;
                        strip(m, a, b, 0.018, 0.018, y, y, 0., 0.035, 0x958b80);
                    }
                }
                for f in joints.clone() {
                    block(m, f, [x, top * 0.5, 0.], [0.16, top, 0.15], STEEL);
                }
            }
        }
    }
}

// P174: solid left wall; the daylight slots are on the right, not a
// second tunnel bore. The open-air catenary portals reach 7.93 m.
fn gallery(m: &mut Mesh, a: Frame, b: Frame, joints: impl Iterator<Item = Frame>) {
    const WALL: f32 = 5.65;
    const LINING: u32 = CAST | 0x817c73;
    level(m, a, b, -WALL, WALL, 8.85, 0x585855);
    level(m, a, b, -WALL, WALL, 9.25, CONCRETE);
    strip(m, a, b, -WALL, -WALL, -1.65, -1.65, 0., 10.9, LINING);
    strip(m, a, b, WALL, WALL, -1.65, -1.65, 0., 2.85, LINING);
    strip(m, a, b, WALL, WALL, 7.85, 7.85, 0., 1.4, LINING);
    for side in [-1., 1.] {
        let x = side * WALL;
        strip(m, a, b, x, x, -0.5, -0.5, -side * 1.2, 0., CONCRETE);
        let x = side * 2.8;
        m.beam(a.at(x, 8.7, 0.), b.at(x, 8.7, 0.), 0.34, 0.32, 0x77756e);
    }
    for f in joints {
        block(m, f, [-WALL, 4., 0.], [0.6, 9., 0.82], LINING);
        block(m, f, [WALL, 4.55, 0.], [0.65, 6.9, 0.92], LINING);
        block(m, f, [0., 8.5, 0.], [2. * WALL, 0.7, 0.45], 0x6e6c66);
    }
}
