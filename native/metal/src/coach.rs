//! Seoul rolling stock. All coach coordinates are metres from railhead,
//! measured at the centre of the car. Negative Z is the leading end.
//! Fleet numbers, the 4.72 m door pitch and colours follow src/train/fleet.ts
//! and src/seoul/stock.ts. Cab furnishings and nose radii are visual estimates.
use crate::{Mesh, Route};
use glam::{Vec3, vec3 as v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod accessibility;
mod bogies;
mod brakes;
mod cab;
mod car_numbers;
mod collector;
mod door_trim;
mod eaves;
mod end_display;
#[cfg(test)]
#[path = "coach/tests.rs"]
mod fleet_tests;
mod gangway;
mod gtx_doors;
mod handholds;
mod korail_312;
mod korail_bundang;
mod korail_regional;
pub(crate) mod leaves;
mod livery;
mod maglev;
mod nose;
mod passenger_signs;
mod plane;
mod racks;
mod saloon;
mod seats;
mod shell;
mod sill;
mod transverse;
mod underfloor;
mod vestibule;

pub use brakes::BrakeState;
pub use cab::instruments;
use cab::{cab_hardware, cab_windows, destination};
pub use car_numbers::{car_number, place, plates};
pub use collector::pantograph;
use nose::{FrontWindows, front_windows, nose, nose_badge};
use plane::{Plane, tube};
pub(crate) use seats::benches;
use shell::{exterior, side_glass, surround};

const LIGHT: u32 = 0x01000000;
const GLOSS: u32 = 0x02000000;
const BLACK: u32 = 0x14181e;
const TRIM: u32 = 0x303840;
const METAL: u32 = 0x9ba3a9;
const STEEL: u32 = 0x788186;
const WHITE: u32 = 0xebece6;
const CYAN: u32 = LIGHT | 0x94e7ff;
const GREEN: u32 = LIGHT | 0x5adca5;
const AMBER: u32 = LIGHT | 0xffc34b;
const SIDES: [f32; 2] = [-1., 1.];

struct Model {
    body: u32,
    band: u32,
    accent: u32,
    number: &'static str,
}
// Branches share the main line fleet, with the formation length supplied by Route.
fn family(code: &str) -> &str {
    match code {
        "K5M" => "K5",
        "KcS" | "KcN" | "KcD" => "Kc",
        "KoS" => "Ko",
        "KjD" => "Kj",
        "KfG" => "Kf",
        _ => code,
    }
}
fn model(code: &str, color: u32) -> Model {
    let (body, band, accent, number) = match code {
        c if c.starts_with("K1") => (0xe7e6e2, 0x074ca8, 0xd73f42, "312025"),
        "K2S" => (0xc5c1b8, 0x009754, 0x84ce42, "2058"),
        "K2D" => (0xeeeeef, 0x009754, 0x84ce42, "2045"),
        "K2" => (0xc5c1b8, 0x009754, 0x84ce42, "2017"),
        "K3" => (0xe1e4e4, 0xf56917, 0x854231, "3016"),
        "K4" => (0xf5f4f0, 0x168fcb, 0x60d5ef, "4058"),
        "K5" => (0xf3f3ef, 0xa34499, 0xc27bb2, "5101"),
        "K6" => (0xc7cdd2, 0xab592a, 0xf3ad42, "6017"),
        "K7" => (0xd2d9dd, 0x697421, 0xaec248, "7062"),
        "K8" => (0xd4dadd, 0xd73369, 0xf695b5, "8017"),
        "K9" | "K9X" => (0xc6cdd1, 0xb19862, 0x373840, "9017"),
        "Ka" => (0xe9eff4, 0x769ed0, 0x304362, "1017"),
        "Kb" => (0xe9eff4, 0xf6a947, 0x304362, "2017"),
        "Kc" => (0xc6cdd3, 0x183880, 0xec4536, "321017"),
        "Kd" => (0xc6cdd3, 0xe6b112, 0xec4536, "351017"),
        "Ke" => (0xa4aab1, 0x126cc1, 0x67afe1, "2823"),
        "KeX" => (0xe6eef2, 0xe98231, 0x305380, "1101"),
        "Kf" => (0xe5ebed, 0x3267bd, 0x47cde0, "361004"),
        "Kg" => (0xe9eff4, 0xd42a3e, 0x304362, "D017"),
        "Kh" => (0xbcc1c4, 0x2c6ab2, 0xd5e4e4, "371012"),
        "Ki" => (0xf2f3f3, 0x7dbb43, 0x394f5c, "391017"),
        "Kj" => (0xe9eff4, color, 0x304362, "A10"),
        "Kk" => (0xe9eff4, color, 0x294064, "105"),
        "Kl" => (0xdad919, color, 0x324209, "UL114"),
        "Km" => (0xbb925d, 0xbb9145, 0x304362, "1117"),
        "Kn" => (0xe9eff4, color, 0x304362, "SL308"),
        "Ko" => (0xf2f2f1, 0x165fb5, 0x81d3f0, "A017"),
        "Kp" => (0xf8ae1d, 0xe79b1a, 0x343546, "1001A"),
        _ => (0xc8cecf, color, 0x3a5064, ""),
    };
    Model {
        body,
        band,
        accent,
        number,
    }
}

/// VAL, EverLine and Sillim trains run with an open front lounge.
fn driverless(code: &str) -> bool {
    matches!(family(code), "Kj" | "Kk" | "Kn")
}

// Simplified motor placement for the per-car brake blend indicators.
pub fn motor(code: &str, cars: usize, j: usize) -> bool {
    match cars {
        10 if code == "K4" => matches!(j, 1 | 2 | 4 | 5 | 7 | 8),
        10 => matches!(j, 1 | 2 | 4 | 7 | 8),
        8 => matches!(j, 1 | 2 | 5 | 6),
        6 => matches!(j, 1 | 2 | 4),
        4 => matches!(j, 1 | 2),
        _ => true,
    }
}
pub fn build(mesh: &mut Mesh, code: &str, color: u32, cab: bool, route: &Route) {
    let code = family(code);
    let f = model(code, color);
    if cab {
        // The desk plate and TGIS name the car the driver sits in.
        let lead = car_number(code, route, 0).unwrap_or_default();
        cab_windows(mesh);
        if !driverless(code) {
            cab_hardware(mesh, code, &lead, route)
        }
    } else {
        let end = Some((route, false));
        exterior(mesh, code, &f, end, motor(code, route.cars, 0));
    }
}
/// The trailing cab. It shares the leading shell, shows red markers and
/// leaves its headlamps dark.
pub fn rear(mesh: &mut Mesh, code: &str, color: u32, route: &Route) {
    let powered = motor(family(code), route.cars, route.cars - 1);
    let code = family(code);
    exterior(
        mesh,
        code,
        &model(code, color),
        Some((route, true)),
        powered,
    )
}
pub fn trailer(mesh: &mut Mesh, code: &str, color: u32, powered: bool) {
    let code = family(code);
    exterior(mesh, code, &model(code, color), None, powered)
}

pub fn body_scale(code: &str) -> Vec3 {
    shell_scale(family(code))
}

// Width and roof height exclude mirrors and rooftop equipment. Instance Z
// scaling already accounts for car length in the renderer.
fn shell_scale(code: &str) -> Vec3 {
    let (width, height) = match code {
        "Ka" => (2.8, 3.75),
        "Kb" => (2.65, 3.6),
        "Kj" => (2.076, 3.483),
        "Kk" => (3.2, 3.602),
        "Kn" => (2.4, 3.5),
        "Kl" | "Km" | "Kp" => (2.65, 3.51),
        "Ko" => (3.12, 3.7),
        _ => (3.12, 3.75),
    };
    v(width / 3.12, height / 3.75, 1.)
}

pub fn door_centres(code: &str) -> &'static [f32] {
    match family(code) {
        "KeX" => &[-6.72, 6.72],
        "Ko" => &[-6.2, 0., 6.2],
        "Kb" => &[-5.407, 0., 5.407],
        "Kj" => &[-6.044, 0., 6.044],
        "Kk" => &[-5.356, 5.356],
        "Kn" => &[-5.374, 5.374],
        "Ka" => &[-7.033, -2.344, 2.344, 7.033],
        "Kl" | "Km" | "Kp" => &[-3.809, 3.809],
        _ => &[-7.08, -2.36, 2.36, 7.08],
    }
}

#[cfg(test)]
mod tests {
    use super::cab::{gauge_angle, station_point};
    use super::*;

    #[test]
    fn clipped_speed_and_per_coach_motor_pattern() {
        assert!(gauge_angle(0.) > gauge_angle(70.) && gauge_angle(70.) > gauge_angle(120.));
        assert_eq!((0..10).filter(|&j| motor("K1S", 10, j)).count(), 5);
        assert_eq!((0..4).filter(|&j| motor("K1G", 4, j)).count(), 2);
        assert!(shell_scale("Kj").x < shell_scale("Kb").x);
        assert_eq!(family("K5M"), "K5");
        assert_eq!(family("KcD"), "Kc");
    }

    #[test]
    fn collectors_match_supply_system() {
        for (code, wire, expected) in [
            ("Kc", 5.3, true),
            ("K3", 4.6, true),
            ("KjD", 5.1, false),
            ("K1", 0., false),
            ("Kp", 4.7, false),
        ] {
            let mut mesh = Mesh::default();
            pantograph(&mut mesh, code, wire);
            assert_eq!(!mesh.indices.is_empty(), expected, "{code}")
        }
    }

    // The cab font is supplied by macOS. Build every native route variant,
    // including both orientations and express services, without a GPU.
    #[cfg(target_os = "macos")]
    #[test]
    fn catalog_fits_mesh_and_monitor_bounds() {
        let mut mesh = Mesh::default();
        let routes = Route::catalog();
        assert!(!routes.is_empty());
        for r in &routes {
            let code = &r.code;
            assert!(!destination(r).is_empty());
            assert!(!model(family(code), r.color).number.is_empty(), "{code}");
            for i in 0..r.stops.len() {
                let (x, y) = station_point(r, i);
                assert!(x.abs() <= 0.16 && y.abs() < 0.08, "{code} {i}");
            }
            for cab in [true, false] {
                mesh.vertices.clear();
                mesh.indices.clear();
                mesh.glazing.clear();
                build(&mut mesh, code, r.color, cab, r);
                if cab {
                    let mut brakes = BrakeState::default();
                    brakes.step(-5, 82. / 3.6, 1.);
                    instruments(&mut mesh, 82., -5, false, code, r.length * 0.5, r, brakes);
                }
                let triangles = mesh.indices.len() / 3;
                // Exterior meshes now include a full walk-in cabin, open
                // window reveals, wheelsets and suspension, not a closed shell.
                let budget = if cab { 32000 } else { 60000 };
                let least = if cab && driverless(code) { 500 } else { 3000 };
                assert!(
                    triangles > least && triangles <= budget,
                    "{code} {cab} {triangles}"
                );
            }
            for powered in [true, false] {
                let mut trailer_mesh = Mesh::default();
                trailer(&mut trailer_mesh, code, r.color, powered);
                let triangles = trailer_mesh.indices.len() / 3;
                assert!(triangles <= 60000, "{code} trailer {triangles}");
            }
        }
    }
}
