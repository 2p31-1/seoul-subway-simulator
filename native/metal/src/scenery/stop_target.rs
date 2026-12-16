//! Driver's stopping reference, not a passenger boarding mark. The numbered
//! diamond and approach chevrons are a schematic fluorescent PSD installation.
use super::{Frame, LIT, Mesh, Route, Stop, Vec3, block, inscription_at_scale, platform_side};
use crate::Drive;

const BLACK: u32 = 0x131c24;
const YELLOW: u32 = LIT | 0xffcb25;
const WHITE: u32 = LIT | 0xf5f6e8;
const FACE: f32 = 1.65;
const HEIGHT: f32 = 2.62;
const APPROACH: f32 = 2.65;

// Align the index with the normal driver's seat, not the car centre or
// windscreen. Sample the platform locally, then intersect the cab's transverse
// plane with it: on curves the rigid leading car isn't tangent at the eye.
fn alignment(route: &Route, stop: &Stop, side: f32) -> (Frame, f32) {
    let drive = Drive::new(stop);
    let lead = drive.lead(route);
    let cab = route.sample(lead);
    let eye = drive.camera(route).0;
    let d = lead + (eye - cab.p).dot(cab.f);
    let f = route.sample(d);
    let centre = f.at(side * FACE, HEIGHT, 0.);
    let aligned = centre + f.f * ((eye - centre).dot(cab.f) / f.f.dot(cab.f));
    // On tight bends allow for cab overhang as well as the track clearance.
    // Keep the whole plate parallel to the car, including its leading edge.
    let clearance = (aligned - cab.p).dot(cab.r) * side;
    let p = aligned - cab.up * HEIGHT - cab.r * side * FACE.min(clearance);
    (Frame { p, ..cab }, d)
}

fn hanger(m: &mut Mesh, f: Frame, side: f32, panel: Frame) {
    block(m, f, [side * 1.675, 3., 0.], [0.04, 1.08, 0.082], 0x434b51);
    let bracket = f.at(side * 1.675, 3.52, 0.);
    let screen = panel.at(side * 1.77, 3.52, 0.);
    m.beam(
        bracket,
        screen + panel.f * (bracket - screen).dot(panel.f),
        0.11,
        0.07,
        0x778087,
    );
}

pub(super) fn build(m: &mut Mesh, route: &Route, stop: &Stop) {
    if !stop.serve {
        return;
    }
    let side = platform_side(route.sample(stop.d), stop);
    let (f, d) = alignment(route, stop, side);
    let right = -side * f.f;
    let front = -side * f.r;
    let centre = f.at(side * FACE, HEIGHT, 0.);
    hanger(m, f, side, route.sample(d));
    let diagonal = (right + f.up).normalize();
    let across = (f.up - right).normalize();
    for (depth, size, color) in [
        (0., 0.48, BLACK),
        (0.009, 0.436, YELLOW),
        (0.018, 0.36, BLACK),
    ] {
        m.cuboid(
            centre + front * depth,
            diagonal,
            across,
            front,
            Vec3::new(size, size, 0.012),
            color,
        );
    }
    inscription_at_scale(
        m,
        &route.cars.to_string(),
        centre + front * 0.03,
        right,
        f.up,
        0.238,
        0.19,
        WHITE,
        2.,
    );
    block(m, f, [side * FACE, 3.045, 0.], [0.035, 0.16, 0.52], BLACK);
    inscription_at_scale(
        m,
        "정차위치",
        f.at(side * 1.625, 3.045, 0.),
        right,
        f.up,
        0.43,
        0.106,
        WHITE,
        1.5,
    );

    // The index passes behind the cab pillar during the final metres.
    // A short run of chevrons seen through the windscreen points back to it.
    let a = route.sample(d + APPROACH);
    hanger(m, a, side, a);
    block(m, a, [side * FACE, 2.48, 0.], [0.036, 0.32, 1.24], BLACK);
    inscription_at_scale(
        m,
        "정차",
        a.at(side * 1.625, 2.48, 0.32),
        -side * a.f,
        a.up,
        0.52,
        0.22,
        WHITE,
        1.5,
    );
    for z in [-0.44, -0.15] {
        for sign in [-1., 1.] {
            let p = |y: f32, dz: f32| a.at(side * 1.625, 2.48 + sign * y, z + dz);
            m.quad(
                p(0., -0.123),
                p(0., 0.012),
                p(0.124, 0.123),
                p(0.124, -0.012),
                YELLOW,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_is_abeam_of_the_stopped_driver_across_the_catalog() {
        for route in Route::catalog() {
            for stop in &route.stops {
                if !stop.serve {
                    let mut mesh = Mesh::default();
                    build(&mut mesh, &route, stop);
                    assert!(mesh.vertices.is_empty());
                    continue;
                }
                let side = platform_side(route.sample(stop.d), stop);
                let (f, d) = alignment(&route, stop, side);
                let drive = Drive::new(stop);
                let eye = drive.camera(&route).0;
                let cab = route.sample(drive.lead(&route));
                let index = f.at(side * FACE, HEIGHT, 0.);
                let nose = stop.d + route.cars as f32 * route.car_length * 0.5;
                assert!((d - (nose - 1.55)).abs() < 0.02);
                assert!((index - eye).dot(cab.f).abs() < 0.015);
                assert!((index - cab.p).dot(cab.r) * side > 1.64);
                // Even at the shortest rounded platform, stay inside the
                // service gate and its last upright (0.68 m from the end).
                let end = ((stop.d + stop.length * 0.5) / 5.).round() * 5.;
                assert!(d + APPROACH + 0.62 < end - 0.72);
            }
        }
    }

    #[test]
    fn apgujeong_right_window_crosses_the_index_at_zero() {
        for r in Route::catalog().iter().filter(|r| r.code == "K3") {
            let s = r.stops.iter().find(|s| s.code == "336").unwrap();
            let side = platform_side(r.sample(s.d), s);
            assert_eq!(side, 1.);
            let (f, _) = alignment(r, s, side);
            let index = f.at(FACE, HEIGHT, 0.);
            let mut drive = Drive::new(s);
            drive.look(std::f32::consts::FRAC_PI_2, 0.);
            for offset in [-1.5, 0., 1.5] {
                drive.position = s.d as f64 + offset;
                let (eye, look, up) = drive.camera(r);
                let right = look.cross(up).normalize();
                assert!(((index - eye).dot(right) - offset as f32).abs() < 0.1);
                assert_eq!(drive.nearby(r).is_some(), offset == 0.);
            }
        }
    }
}
