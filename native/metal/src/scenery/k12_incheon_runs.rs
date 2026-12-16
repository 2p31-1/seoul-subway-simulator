//! Gyeongin cuttings and road crossings. Times refer to the Incheon → Guro
//! cab view in docs/photo-audit/k12-incheon-runs.md. Dimensions are visual fits.
use super::*;

// Metres from the named stop towards Guro, except for the terminal curve:
// measure that from Dongincheon towards Incheon (different terminal tracks).
// Side is always as seen towards Guro. Leave the exported noise runs intact.
#[derive(Clone, Copy)]
enum Edge {
    Green,
    Dark,
    Concrete,
    Trees,
}

pub(super) fn draw(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    if route.code != "K1" {
        return;
    }
    let dir = route.dir as f32;
    for stop in &route.stops {
        let (code, origin) = (stop.code.as_str(), stop.d);
        if origin < lo - 1450. || origin > hi + 1450. {
            continue;
        }
        let mut edge = |from: i32, to: i32, side: f32, kind: Edge| {
            let frame = |t: i32| {
                let mut f = route.sample(origin - dir * t as f32);
                f.up = Vec3::Y;
                f.r = f.f.cross(f.up).normalize();
                f.f = f.up.cross(f.r);
                // Measure from the outer running rail, not the cab.
                let s = -dir * side;
                let setback = if matches!(kind, Edge::Trees) {
                    5.8
                } else {
                    3.6
                };
                f.p += f.r * (offset(f) * 0.5 + s * (f.gap * 0.5 + setback));
                f
            };
            // Keep the bay grid and vegetation fixed when streaming chunks.
            for t in (from..to).step_by(5) {
                let d = origin - dir * (t as f32 + 2.5);
                if !(lo..hi).contains(&d) {
                    continue;
                }
                let (a, b) = (frame(t), frame(t + 5));
                if a.tunnel || b.tunnel {
                    continue;
                }
                let seed = hash(t, side as i32);
                if matches!(kind, Edge::Trees) {
                    tree(
                        m,
                        a.p - Vec3::Y,
                        5.4 + (seed % 32) as f32 * 0.12,
                        seed,
                        true,
                    );
                } else {
                    wall(m, a, b, kind, seed);
                }
            }
        };
        match code {
            "160" => {
                // 01:50–02:50: dark panels on the right, green on the
                // inside of the bend. End before the existing grey screen.
                edge(-1360, -925, 1., Edge::Dark);
                edge(-1280, -715, -1., Edge::Green);
                edge(-905, -695, 1., Edge::Trees);
                // 05:10, approach to the Dowon cutting.
                edge(480, 855, 1., Edge::Trees);
            }
            "159" => {
                // 07:10: bare retaining face opposite the sand screen.
                edge(425, 865, 1., Edge::Concrete);
            }
            "154" => edge(340, 905, -1., Edge::Trees), // 18:10
            "153" => edge(290, 915, -1., Edge::Concrete), // 20:30
            "147" => edge(235, 645, -1., Edge::Trees), // 35:20
            "157" | "151" => {
                // Paired carriageways in seoul-streets.bin. The generic
                // road mesh clips steep approaches at the rail clearance.
                // x,z = intersection with the railway midpoint; dx,dz =
                // mapped road tangent. Keep both directions on the same piers.
                let (distance, roads) = if code == "157" {
                    // Dohwa → Juan, 10:40
                    (
                        452.,
                        [
                            (-26907., 11139., -7., 43., 10.),
                            (-26892., 11141., -6., 41., 10.),
                        ],
                    )
                } else {
                    // Bugae → Songnae, 25:40
                    (
                        554.,
                        [
                            (-20430., 8653., 8., 34., 14.),
                            (-20411., 8654., 11., 43., 14.),
                        ],
                    )
                };
                let d = origin - dir * distance;
                if (lo..hi).contains(&d) {
                    let rail = route.sample(d);
                    for (x, z, dx, dz, width) in roads {
                        let centre = Vec3::new(x, rail.p.y, z);
                        crossing(m, centre, Vec3::new(dx, 0., dz).normalize(), width);
                    }
                }
            }
            _ => {}
        }
    }
}

fn wall(m: &mut Mesh, a: Frame, b: Frame, kind: Edge, seed: u32) {
    let (top, paint) = match kind {
        Edge::Green => (3.25, 0x507965),
        Edge::Dark => (3.25, 0x606663),
        Edge::Concrete => (4.45, 0x99988d),
        Edge::Trees => return,
    };
    let colour = shade(paint, 0.94 + (seed % 7) as f32 * 0.01);
    let mut band = |y: f32, h, c| m.beam(a.p + Vec3::Y * y, b.p + Vec3::Y * y, 0.24, h, c);
    band(-0.43, 1.86, 0x827f76);
    band((top + 0.5) * 0.5, top - 0.5, colour);
    band(top + 0.07, 0.14, 0xb0b3a6);
    if !matches!(kind, Edge::Concrete) {
        for y in [1.05, 1.6, 2.15, 2.7] {
            m.beam(
                a.p + Vec3::Y * y,
                b.p + Vec3::Y * y,
                0.27,
                0.045,
                shade(paint, 0.68),
            );
        }
        block(m, a, [0., 1.88, 0.], [0.34, 2.85, 0.13], 0x808e83);
    } else {
        block(m, a, [0., 2.46, 0.], [0.26, 3.94, 0.055], 0x6c6c66);
    }
}

fn crossing(m: &mut Mesh, centre: Vec3, along: Vec3, width: f32) {
    let across = along.cross(Vec3::Y);
    let span = |m: &mut Mesh, x: f32, y: f32, w, h, colour| {
        let p = centre + across * x + Vec3::Y * y;
        m.beam(p - along * 36., p + along * 36., w, h, colour);
    };
    // Bottom of the ribs clears the 7.93 m portal posts, including cant.
    span(m, 0., 9.65, width, 0.58, 0x97988f);
    for i in 0..5 {
        span(m, (i as f32 - 2.) * width / 5., 8.98, 0.72, 0.79, 0x686f6c);
    }
    for sign in [-1., 1.] {
        let x = sign * (width * 0.5 - 0.18);
        span(m, x, 10.35, 0.36, 0.84, 0xa7aba2);
        span(m, x, 10.84, 0.4, 0.14, 0x787f7a);
        for z in [18., 33.] {
            let p = centre + along * (sign * z);
            let cap = p + Vec3::Y * 8.15;
            m.beam(
                cap - across * width * 0.46,
                cap + across * width * 0.46,
                2.,
                0.92,
                0x91938b,
            );
            for side in [-1., 1.] {
                let foot = p + across * (side * width * 0.26);
                m.cuboid(
                    foot + Vec3::Y * 2.85,
                    across,
                    Vec3::Y,
                    along,
                    Vec3::new(1.65, 9.8, 1.65),
                    0x96968e,
                );
            }
        }
    }
}
