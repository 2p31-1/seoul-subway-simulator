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
pub use car_numbers::{car_number, place, plates};
mod car_numbers;
pub use brakes::BrakeState;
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
mod passenger_signs;
mod racks;
mod saloon;
mod seats;
pub(crate) use seats::benches;
mod sill;
mod transverse;
mod underfloor;
mod vestibule;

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

// Local orthonormal panel. Axes follow the rake of the desk, not the camera.
#[derive(Clone, Copy)]
struct Plane {
    o: Vec3,
    r: Vec3,
    u: Vec3,
    n: Vec3,
}
impl Plane {
    fn new(o: Vec3, r: Vec3, u: Vec3) -> Self {
        Self {
            o,
            r,
            u,
            n: r.cross(u),
        }
    }
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.r * x + self.u * y + self.n * z
    }
    fn rect(self, m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, c: u32) {
        let o = self.at(x, y, z);
        let a = self.r * w * 0.5;
        let b = self.u * h * 0.5;
        m.quad(o - a - b, o + a - b, o + a + b, o - a + b, c)
    }
    fn block(self, m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, t: f32, c: u32) {
        m.cuboid(self.at(x, y, z), self.r, self.u, self.n, v(w, h, t), c)
    }
    fn disc(self, m: &mut Mesh, x: f32, y: f32, z: f32, r: f32, c: u32, facets: usize) {
        let o = self.at(x, y, z);
        let edge = |i: usize| {
            let (s, b) = (TAU * i as f32 / facets as f32).sin_cos();
            o + self.r * (r * b) + self.u * (r * s)
        };
        for i in (0..facets).step_by(2) {
            m.quad(o, edge(i), edge(i + 1), edge(i + 2), c)
        }
    }
    // Join two concentric edges (radius, depth), leaving the centre open.
    fn ring(
        self,
        m: &mut Mesh,
        x: f32,
        y: f32,
        outer: (f32, f32),
        inner: (f32, f32),
        c: u32,
        facets: usize,
    ) {
        let o = self.at(x, y, 0.);
        let edge = |i: usize| {
            let (s, t) = (TAU * i as f32 / facets as f32).sin_cos();
            let radial = self.r * t + self.u * s;
            let point = |(r, z)| o + radial * r + self.n * z;
            (point(outer), point(inner))
        };
        let mut prev = edge(0);
        for i in 1..=facets {
            let next = edge(i);
            m.quad(prev.0, next.0, next.1, prev.1, c);
            prev = next;
        }
    }
    // Filled rounded rectangle with circular corners in the panel plane.
    fn plate(self, m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, r: f32, c: u32) {
        let rw = w * 0.5 - r;
        let rh = h * 0.5 - r;
        self.rect(m, x, y, z, w, rh * 2., c);
        for sy in SIDES {
            self.rect(m, x, y + sy * (rh + r * 0.5), z, 2. * rw, r, c);
            for sx in SIDES {
                let o = self.at(x + sx * rw, y + sy * rh, z);
                let edge = |i: i32| {
                    let (s, b) = (FRAC_PI_2 * i as f32 / 4.).sin_cos();
                    o + self.r * (b * r * sx) + self.u * (s * r * sy)
                };
                for i in [0, 2] {
                    m.quad(o, edge(i), edge(i + 1), edge(i + 2), c)
                }
            }
        }
    }
    fn text(self, m: &mut Mesh, x: f32, y: f32, z: f32, h: f32, s: &str, c: u32) {
        let width = s
            .chars()
            .map(|ch| if ch.is_ascii() { 0.85 } else { 1.14 })
            .sum::<f32>()
            * h;
        crate::fonts::lettering(
            m,
            crate::fonts::Weight::Bold.face(),
            s,
            self.at(x, y, z),
            self.r,
            self.u,
            width,
            h,
            c,
            24.,
        );
    }
}

fn tube(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: u32, n: usize) {
    let axis = (b - a).normalize();
    let right = axis.any_orthonormal_vector();
    let up = axis.cross(right);
    let edge = |i: usize| {
        let (s, t) = (i as f32 * TAU / n as f32).sin_cos();
        r * (t * right + s * up)
    };
    for i in 0..n {
        let u = edge(i);
        let w = edge(i + 1);
        m.quad(a + u, a + w, b + w, b + u, c)
    }
    for i in (0..n).step_by(2) {
        let (u, w, z) = (edge(i), edge(i + 1), edge(i + 2));
        m.quad(a, a + z, a + w, a + u, c);
        m.quad(b, b + u, b + w, b + z, c);
    }
}

// Driver's eye (-0.56, 2.64, -8.45). Raked console modules are positioned
// in cab space so both the rim and the wiper parallax survive a view change.
const GAUGE_X: f32 = -0.582;
const TGIS_X: f32 = -0.132;
const AIR_X: f32 = -0.963;
const PANEL_Y: f32 = 2.089;
const PANEL_Z: f32 = -9.537;
const PANEL_H: f32 = 0.344;
const DIAL_X: f32 = -0.036;
fn panel(x: f32) -> Plane {
    let (s, c) = 0.343f32.sin_cos();
    Plane::new(v(x, PANEL_Y, PANEL_Z), Vec3::X, v(0., c, -s))
}
fn gauge_angle(speed: f32) -> f32 {
    (222. - speed * 2.2).to_radians()
}
fn dial_point(p: Plane, x: f32, y: f32, d: f32, r: f32, a: f32) -> Vec3 {
    p.at(x + r * a.cos(), y + r * a.sin(), d)
}
// Printed graduations lie flush with the face, not on individual raised bars.
fn tick(m: &mut Mesh, p: Plane, x: f32, y: f32, a: f32, inner: f32, outer: f32, w: f32, c: u32) {
    let u = dial_point(p, x, y, 0.003, inner, a);
    let v = dial_point(p, x, y, 0.003, outer, a);
    let half = (p.u * a.cos() - p.r * a.sin()) * (w * 0.5);
    m.quad(u - half, v - half, v + half, u + half, c);
}
fn pointer(m: &mut Mesh, p: Plane, x: f32, y: f32, z: f32, a: f32, r: f32, color: u32) {
    let n = dial_point(p, x, y, z, r, a);
    let s = dial_point(p, x, y, z, -r * 0.18, a);
    m.beam(s, n, r * 0.033, 0.002, color);
    p.disc(m, x, y, z + 0.0016, r * 0.097, BLACK, 16);
    p.disc(m, x, y, z + 0.002, r * 0.05, METAL, 12);
}

fn module(m: &mut Mesh, p: Plane, w: f32, screen: bool) {
    p.block(m, 0., 0., -0.056, w, PANEL_H, 0.086, 0x191b20);
    p.plate(
        m,
        0.,
        0.,
        -0.012,
        w - 0.004,
        PANEL_H - 0.004,
        0.013,
        0x535862,
    );
    p.plate(
        m,
        0.,
        0.,
        -0.011,
        w - 0.008,
        PANEL_H - 0.008,
        0.011,
        0x242632,
    );
    if screen {
        // Moulded shoulder, narrow satin lip and a recessed LCD. Keep the
        // reveal outside the active area, including the upper TGIS header.
        let corners = |inset: f32, z: f32| {
            let x = w * 0.5 - inset;
            let y = 0.151 - inset;
            [
                p.at(-x, -y, z),
                p.at(x, -y, z),
                p.at(x, y, z),
                p.at(-x, y, z),
            ]
        };
        let mut edge = corners(0.010, -0.011);
        for (inset, z, color) in [
            (0.015, 0.005, 0x393f49),
            (0.019, 0.005, 0x50555c),
            (0.022, 0., 0x090d14),
        ] {
            let next = corners(inset, z);
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.quad(edge[i], edge[j], next[j], next[i], color);
            }
            edge = next;
        }
        p.rect(m, 0., 0., 0., w - 0.044, 0.258, LIGHT | 0x101826);
        for j in -4..=4 {
            let x = j as f32 * 0.028;
            p.block(
                m,
                x,
                -0.155,
                -0.007,
                0.021,
                0.010,
                0.009,
                if j == 4 { 0x636768 } else { 0x171b22 },
            );
            p.rect(m, x, -0.155, -0.002, 0.009, 0.0013, WHITE)
        }
        p.disc(m, w * 0.5 - 0.036, 0.154, -0.007, 0.0023, GREEN, 10);
    }
    for sx in SIDES {
        for sy in SIDES {
            let x = sx * (w * 0.5 - 0.011);
            let y = sy * 0.16;
            p.disc(m, x, y, -0.009, 0.0042, 0x969699, 10);
            p.rect(m, x, y, -0.008, 0.005, 0.001, BLACK);
        }
    }
}
fn speed_face(m: &mut Mesh, light: bool) {
    let p = panel(GAUGE_X);
    module(m, p, 0.406, true);
    let ink = if light {
        LIGHT | 0x2d3a49
    } else {
        LIGHT | 0xeeeef1
    };
    let x = DIAL_X;
    p.disc(m, x, 0., 0.001, 0.126, LIGHT | 0x48515d, 84);
    p.disc(
        m,
        x,
        0.,
        0.002,
        0.121,
        if light {
            LIGHT | 0xe6ebec
        } else {
            LIGHT | 0x172338
        },
        84,
    );
    for s in (0..=120).step_by(2) {
        let a = gauge_angle(s as f32);
        let major = s % 10 == 0;
        let b = if major { 0.097 } else { 0.106 };
        let c = if s >= 110 { LIGHT | 0xe54a3d } else { ink };
        tick(
            m,
            p,
            x,
            0.,
            a,
            b,
            0.114,
            if major { 0.0022 } else { 0.0011 },
            c,
        );
        if major {
            p.text(
                m,
                x + 0.083 * a.cos(),
                0.083 * a.sin(),
                0.003,
                0.011,
                &s.to_string(),
                ink,
            )
        }
    }
    p.text(m, x, 0.029, 0.003, 0.009, "KM/H", ink);
    p.plate(m, x, -0.048, 0.004, 0.079, 0.039, 0.005, 0x101823);
    p.rect(m, 0.134, 0., 0.001, 0.081, 0.244, LIGHT | 0x253348);
    p.text(m, 0.134, 0.105, 0.002, 0.014, "운전", WHITE | LIGHT);
    p.text(m, 0.134, -0.106, 0.002, 0.014, "제동", WHITE | LIGHT);
    p.plate(m, x, -0.089, 0.004, 0.082, 0.032, 0.006, LIGHT | 0x24324a);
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
fn train_monitor(m: &mut Mesh, number: &str, route: &Route) {
    let cars = route.cars;
    let p = panel(TGIS_X);
    module(m, p, 0.414, true);
    p.rect(m, 0., 0.111, 0.001, 0.363, 0.029, LIGHT | 0x214568);
    p.text(m, -0.144, 0.112, 0.002, 0.013, "TGIS", CYAN);
    p.text(m, -0.053, 0.112, 0.002, 0.015, "차량 상태", WHITE | LIGHT);
    p.text(m, 0.123, 0.112, 0.002, 0.013, number, CYAN);
    let step = 0.324 / cars as f32;
    for j in 0..cars {
        let x = -0.162 + step * (j as f32 + 0.5);
        let w = step.min(0.046) - 0.003;
        p.rect(
            m,
            x,
            0.045,
            0.001,
            w,
            0.033,
            LIGHT | if j == 0 { 0x79e8eb } else { 0xc6d4da },
        );
        p.text(m, x, 0.045, 0.002, 0.012, &(j + 1).to_string(), BLACK);
        for s in SIDES {
            p.rect(m, x + s * w * 0.3, 0.022, 0.002, 0.006, 0.006, STEEL);
            p.rect(
                m,
                x + s * w * 0.3,
                0.065,
                0.002,
                0.008,
                0.004,
                LIGHT | 0xa85238,
            )
        }
        p.rect(m, x, -0.036, 0.001, w, 0.052, LIGHT | 0x1d3041);
        p.rect(m, x, -0.073, 0.001, w, 0.013, LIGHT | 0x293648);
    }
    p.text(m, -0.172, -0.027, 0.002, 0.009, "BC", CYAN);
    p.text(m, -0.172, -0.073, 0.002, 0.009, "RG", CYAN);
    for j in 0..6 {
        let x = (j as f32 - 2.5) * 0.06;
        p.rect(
            m,
            x,
            -0.106,
            0.001,
            0.056,
            0.032,
            LIGHT | if j == 0 { 0x116e9b } else { 0x30435d },
        );
        p.text(
            m,
            x,
            -0.107,
            0.002,
            0.012,
            ["차량", "기기", "제동", "출입문", "운전", "상태"][j],
            WHITE | LIGHT,
        );
    }
}
fn pressure_face(m: &mut Mesh) {
    let p = panel(AIR_X);
    module(m, p, 0.277, false);
    for y in [-0.061, 0.070] {
        let x = -0.044;
        // Crimped steel rim and black inner seal around the inset dial.
        p.ring(m, x, y, (0.064, -0.011), (0.063, 0.007), TRIM, 48);
        p.ring(m, x, y, (0.063, 0.007), (0.060, 0.010), GLOSS | METAL, 48);
        p.ring(m, x, y, (0.060, 0.010), (0.055, 0.002), BLACK, 48);
        p.disc(m, x, y, 0.002, 0.055, LIGHT | 0xd9dccf, 48);
        for i in 0..=30 {
            let a = gauge_angle(i as f32 * 4.);
            let major = i % 5 == 0;
            tick(
                m,
                p,
                x,
                y,
                a,
                if major { 0.04 } else { 0.045 },
                0.051,
                0.001,
                0x384249,
            );
            if major {
                p.text(
                    m,
                    x + 0.034 * a.cos(),
                    y + 0.034 * a.sin(),
                    0.004,
                    0.006,
                    &(if y > 0. { i / 5 * 2 } else { i / 5 }).to_string(),
                    0x303a45,
                )
            }
        }
        p.text(
            m,
            x,
            y - 0.022,
            0.004,
            0.007,
            if y > 0. { "MR" } else { "BC" },
            BLACK,
        );
    }
    for j in -1..=1 {
        let y = j as f32 * 0.087;
        p.block(m, 0.068, y, -0.003, 0.089, 0.055, 0.012, 0x0c141c);
        p.text(
            m,
            0.068,
            y + 0.038,
            0.003,
            0.008,
            ["BAT V", "M A", "DC V"][(j + 1) as usize],
            WHITE,
        );
    }
}

// One switch profile for both mounting planes. The steel collar seats
// against the panel; the coloured cap stands proud of its rubber boot.
fn pushbutton(m: &mut Mesh, p: Plane, x: f32, y: f32, r: f32, color: u32) {
    let collar = (r, r * 0.56);
    let lip = (r * 0.88, r * 0.68);
    let boot = (r * 0.74, r * 0.68);
    let cap = (r * 0.69, r);
    p.ring(m, x, y, (r, 0.), collar, STEEL, 12);
    p.ring(m, x, y, collar, lip, GLOSS | 0xbcbdb9, 12);
    p.ring(m, x, y, lip, boot, BLACK, 12);
    p.ring(m, x, y, boot, cap, GLOSS | (color & !LIGHT), 12);
    p.disc(m, x, y, cap.1, cap.0, color, 12);
}

fn selector(m: &mut Mesh, x: f32) {
    let p = panel(x);
    module(m, p, 0.17, false);
    let face = Plane::new(p.at(0., 0., -0.011), p.r, p.u);
    for j in 0..4 {
        for k in 0..3 {
            let y = 0.113 - j as f32 * 0.07;
            let x = (k as f32 - 1.) * 0.049;
            let c = [0xbe3036, 0x209978, 0xcbac46, 0x565961, 0x4a505a][(k + j * 2) % 5];
            pushbutton(m, face, x, y, 0.018, if j == 0 { c | LIGHT } else { c });
            face.rect(m, x, y - 0.024, 0.001, 0.029, 0.007, 0xb8b9b5);
            for t in -2..=2 {
                face.rect(
                    m,
                    x + 0.004 * t as f32,
                    y - 0.024,
                    0.002,
                    0.002,
                    0.0025,
                    BLACK,
                )
            }
        }
    }
}
fn destination(route: &Route) -> &str {
    match (route.code.as_str(), route.dir) {
        ("K2", 1) => "내선순환",
        ("K2", _) => "외선순환",
        _ => route.stops.last().map_or("", |s| s.name.as_str()),
    }
}

// Station indices run in route order in both directions. A folded strip
// preserves every intermediate stop without inventing a loop on radial routes.
fn station_point(route: &Route, i: usize) -> (f32, f32) {
    let count = route.stops.len();
    if count < 2 {
        return (0., 0.);
    }
    if route.code == "K2" {
        let phase = i as f32 / (count - 1) as f32 * TAU * route.dir as f32;
        let (s, c) = (phase - 0.87).sin_cos();
        let square = |v: f32| v * (1.45 - 0.45 * v * v);
        return (0.147 * square(s), 0.063 * square(c) + 0.009);
    }
    let rows = count.div_ceil(22);
    let cols = count.div_ceil(rows);
    let row = i / cols;
    let mut t = (i % cols) as f32 / cols.saturating_sub(1).max(1) as f32;
    if row % 2 == 1 {
        t = 1. - t;
    }
    let y = if rows == 1 {
        0.009
    } else {
        0.069 - 0.12 * row as f32 / (rows - 1) as f32
    };
    (0.298 * (t - 0.5), y)
}

const LINE_X: f32 = 0.519;
fn line_screen(m: &mut Mesh, route: &Route) {
    let p = panel(LINE_X);
    module(m, p, 0.395, true);
    p.rect(m, 0., 0.11, 0.001, 0.343, 0.029, LIGHT | 0x2c4969);
    p.text(m, -0.097, 0.11, 0.002, 0.014, "열차위치", CYAN);
    p.text(
        m,
        0.076,
        0.11,
        0.002,
        0.012,
        destination(route),
        WHITE | LIGHT,
    );
    for (i, st) in route.stops.iter().enumerate() {
        let (x, y) = station_point(route, i);
        if i > 0 {
            let (a, b) = station_point(route, i - 1);
            m.beam(
                p.at(x, y, 0.002),
                p.at(a, b, 0.002),
                0.004,
                0.001,
                route.color | LIGHT,
            );
        }
        p.disc(
            m,
            x,
            y,
            0.004,
            if st.serve { 0.0038 } else { 0.0026 },
            if st.serve { WHITE | LIGHT } else { STEEL },
            8,
        );
    }
    p.rect(m, 0., -0.102, 0.001, 0.343, 0.038, LIGHT | 0x1f314e);
    p.text(m, -0.109, -0.103, 0.002, 0.012, "다음 정차", CYAN);
    p.text(m, 0.124, -0.103, 0.002, 0.011, "M", CYAN);
}

fn position_marker(m: &mut Mesh, route: &Route, distance: f32) {
    if route.stops.is_empty() {
        return;
    }
    let p = panel(LINE_X);
    let next = route.stops.partition_point(|s| s.d < distance);
    let end = next.min(route.stops.len() - 1);
    let start = end.saturating_sub(1);
    let d = route.stops[start].d;
    let t = ((distance - d) / (route.stops[end].d - d).max(0.01)).clamp(0., 1.);
    let (x, y) = station_point(route, start);
    let (a, b) = station_point(route, end);
    let x = x + (a - x) * t;
    let y = y + (b - y) * t;
    p.disc(m, x, y, 0.006, 0.011, AMBER, 14);
    p.disc(m, x, y, 0.007, 0.006, LIGHT | 0xff5335, 12);
    if let Some(stop) = route.stops[next..]
        .iter()
        .find(|s| s.serve && s.d > distance + 1.)
    {
        p.text(m, -0.019, -0.103, 0.003, 0.012, &stop.code, WHITE | LIGHT);
        let meters = (stop.d - distance).round() as i32;
        p.text(m, 0.076, -0.103, 0.003, 0.015, &meters.to_string(), AMBER)
    }
}
// The native route feed supplies station distances and service flags.
// Print actual mileage for a sampling of served stations on the clipped sheet.
fn route_card(m: &mut Mesh, route: &Route) {
    let p = panel(0.959);
    module(m, p, 0.4, false);
    p.rect(m, 0., 0., 0., 0.341, 0.291, 0xe8e6db);
    p.text(m, 0., 0.123, 0.001, 0.014, "주요역 거리표", 0x1e2532);
    let stops: Vec<_> = route.stops.iter().filter(|s| s.serve).collect();
    let rows = stops.len().min(15);
    for x in [-0.157, -0.078, 0.069, 0.157] {
        p.rect(m, x, -0.013, 0.0007, 0.001, 0.245, 0x3c464a)
    }
    for j in 0..=15 {
        let y = 0.108 - j as f32 * 0.016;
        p.rect(
            m,
            0.,
            y,
            0.001,
            0.314,
            0.0009,
            if j % 5 == 0 { 0x963841 } else { 0x828e95 },
        );
        if j >= rows {
            continue;
        }
        let stop = stops[j * (stops.len() - 1) / rows.saturating_sub(1).max(1)];
        let ink = if j == 0 || j + 1 == rows {
            0x903138
        } else {
            0x1d2434
        };
        p.text(m, -0.117, y - 0.008, 0.002, 0.008, &stop.code, ink);
        p.text(m, -0.004, y - 0.008, 0.002, 0.009, &stop.name, ink);
        p.text(
            m,
            0.115,
            y - 0.008,
            0.002,
            0.008,
            &format!("{:.1} KM", stop.d / 1000.),
            ink,
        );
    }
    for x in [-0.126, 0.126] {
        p.block(m, x, 0.141, 0.002, 0.044, 0.028, 0.017, BLACK);
        p.rect(m, x, 0.148, 0.011, 0.04, 0.004, METAL)
    }
}

fn cab_windows(m: &mut Mesh) {
    // A single pane in the transparent pass; it must never write depth
    // over distant signals, sunlight or the train's own headlights.
    m.quad(
        v(-1.29, 2.23, -9.80),
        v(1.29, 2.23, -9.80),
        v(1.29, 3.43, -9.80),
        v(-1.29, 3.43, -9.80),
        crate::mesh::GLASS | 0xd2d9d9,
    );
    for s in SIDES {
        m.box_at(v(1.455 * s, 2.43, -9.653), v(0.195, 2.4, 0.30), 0xc9c8bc);
        m.box_at(v(1.336 * s, 2.83, -9.769), v(0.073, 1.20, 0.085), 0x3a414a);
        m.box_at(v(1.292 * s, 2.83, -9.806), v(0.032, 1.20, 0.063), BLACK);
        let post = Plane::new(v(1.407 * s, 2.607, -9.493), Vec3::X, Vec3::Y);
        post.plate(m, 0., 0., 0., 0.101, 0.115, 0.009, 0xb3b3a7);
        post.rect(m, 0., 0., 0.001, 0.093, 0.106, 0xe7e8db);
        post.rect(m, 0., 0.034, 0.003, 0.089, 0.032, 0xc94439);
        post.text(m, 0., 0.034, 0.005, 0.018, "주의", WHITE);
        post.text(m, 0., -0.005, 0.005, 0.013, "선로 확인", BLACK);
        post.text(m, 0., -0.03, 0.005, 0.013, "신호 확인", BLACK);
        for h in [2.361, 2.818, 3.152] {
            post.disc(m, -0.051, h - 2.607, 0., 0.008, STEEL, 12);
            post.rect(m, -0.051, h - 2.607, 0.002, 0.009, 0.002, BLACK)
        }
        m.box_at(v(1.484 * s, 1.69, -8.60), v(0.104, 1.19, 2.08), 0xbbbcb7);
        m.box_at(v(1.451 * s, 2.254, -8.6), v(0.116, 0.087, 2.15), TRIM);
        m.box_at(v(1.459 * s, 3.46, -8.60), v(0.13, 0.223, 2.18), WHITE);
        for z in [-9.43, -8.89, -7.66] {
            m.box_at(v(1.47 * s, 2.8, z), v(0.12, 1.15, 0.081), 0x43494b);
            m.box_at(v(1.401 * s, 2.8, z), v(0.021, 1.15, 0.025), 0x7a8384)
        }
        for j in [2.377, 2.682] {
            m.box_at(v(1.377 * s, j, -8.955), v(0.126, 0.037, 0.071), 0x61686b)
        }
        tube(
            m,
            v(1.328 * s, 2.351, -8.955),
            v(1.328 * s, 2.714, -8.955),
            0.016,
            STEEL,
            12,
        );
        tube(
            m,
            v(1.328 * s, 2.403, -8.955),
            v(1.328 * s, 2.65, -8.955),
            0.021,
            BLACK,
            12,
        );
        for t in SIDES {
            for i in 0..6 {
                let point = |k: usize| {
                    let a = k as f32 * PI / 12.;
                    v(
                        s * (1.135 + 0.145 * a.cos()),
                        if t > 0. {
                            3.172 + 0.145 * a.sin()
                        } else {
                            2.43 - 0.145 * a.sin()
                        },
                        -9.795,
                    )
                };
                let a = point(i);
                let b = point(i + 1);
                m.quad(a, b, v(s * 1.33, b.y, a.z), v(s * 1.33, a.y, a.z), 0x34383c);
                m.beam(a, b, 0.027, 0.037, BLACK);
            }
        }
        // A pair of parked pantograph wipers. Narrow blades follow
        // the glass, and the crank stays below the forward sightline.
        let a = v(s * 0.14, 2.286, -9.785);
        let b = v(s * 0.74, 2.484, -9.823);
        m.beam(a, b, 0.014, 0.011, 0x25272a);
        m.beam(
            a + v(0.03 * s, 0., 0.),
            b + v(0.018 * s, -0.008, 0.),
            0.009,
            0.009,
            TRIM,
        );
        m.beam(
            v(s * 0.365, 2.318, -9.84),
            v(s * 1.072, 2.627, -9.84),
            0.016,
            0.01,
            BLACK,
        );
        tube(m, a - Vec3::Z * 0.021, a + Vec3::Z * 0.021, 0.027, TRIM, 12);
    }
    m.box_at(v(0., 3.442, -9.69), v(2.78, 0.249, 0.29), 0xbabdb9);
    m.box_at(v(0., 3.35, -9.784), v(2.78, 0.105, 0.089), 0x252b31);
    m.box_at(v(0., 2.255, -9.751), v(2.78, 0.080, 0.173), BLACK);
    m.box_at(v(0., 1.756, -9.746), v(2.83, 0.934, 0.21), TRIM);
    m.box_at(v(0., 3.59, -8.69), v(2.96, 0.13, 2.12), 0xb7b3a3);
    m.box_at(v(-0.56, 3.279, -9.615), v(1.32, 0.114, 0.018), 0x383c39);
    tube(
        m,
        v(-1.21, 3.23, -9.59),
        v(0.09, 3.23, -9.59),
        0.018,
        BLACK,
        16,
    );
    for x in [-1.18, 0.055] {
        m.box_at(v(x, 3.322, -9.57), v(0.033, 0.185, 0.105), TRIM)
    }
    m.box_at(v(0., 1.102, -8.671), v(2.94, 0.096, 2.05), 0x696d70);
}

fn cab_hardware(m: &mut Mesh, code: &str, number: &str, route: &Route) {
    let metro = matches!(
        code,
        "K2" | "K2S" | "K2D" | "K3" | "K4" | "K5" | "K6" | "K7" | "K8"
    );
    // A continuous rolled sill with separate black modules mounted on it.
    m.box_at(v(0., 1.507, -9.36), v(2.82, 0.724, 0.43), 0x272a32);
    m.box_at(v(0., 1.866, -9.376), v(2.882, 0.095, 0.724), 0x353944);
    m.box_at(v(0., 1.784, -9.292), v(2.76, 0.091, 0.54), 0x15191f);
    let p = panel(0.);
    p.block(m, 0., 0., -0.128, 2.87, 0.377, 0.15, 0x292d33);
    p.block(m, 0., 0.177, -0.056, 2.89, 0.051, 0.23, 0x1d2027);
    tube(
        m,
        p.at(-1.435, 0.18, 0.055),
        p.at(1.435, 0.18, 0.055),
        0.022,
        0x373b41,
        14,
    );
    p.block(m, 0., -0.17, -0.021, 2.84, 0.011, 0.064, 0x999c9c);
    speed_face(m, metro);
    train_monitor(m, number, route);
    pressure_face(m);
    selector(m, -1.22);
    selector(m, 0.208);
    line_screen(m, route);
    route_card(m, route);
    for (i, x) in [-1.298, -0.996, -0.66, -0.285, 0.077, 0.379]
        .iter()
        .enumerate()
    {
        let desk = Plane::new(v(*x, 1.9325, -9.214), Vec3::X, Vec3::NEG_Z);
        let finish = match i {
            2 => 0x20242a,
            3 => 0x292e36,
            _ => 0x171c22,
        };
        m.box_at(v(*x, 1.923, -9.214), v(0.294, 0.019, 0.31), finish);
        for s in SIDES {
            desk.rect(m, s * 0.145, 0., 0.0005, 0.0025, 0.306, TRIM);
            desk.rect(m, 0., s * 0.152, 0.0005, 0.287, 0.003, TRIM);
            for t in SIDES {
                desk.disc(m, s * 0.133, t * 0.136, 0.001, 0.004, METAL, 10);
                desk.rect(m, s * 0.133, t * 0.136, 0.002, 0.005, 0.001, BLACK);
            }
        }
        if i == 1 {
            desk.plate(m, 0., -0.121, 0.001, 0.154, 0.037, 0.004, 0xd7d5c7);
            desk.text(m, 0., -0.121, 0.002, 0.021, number, BLACK);
        }
        if i == 2 {
            for k in 0..15 {
                m.box_at(
                    v(*x + 0.097, 1.935, -9.31 + k as f32 * 0.014),
                    v(0.012, 0.003, 0.002),
                    if k == 5 { AMBER } else { METAL },
                );
            }
            m.box_at(
                v(*x + 0.042, 1.95, -9.216),
                v(0.079, 0.035, 0.246),
                0x454850,
            );
            m.box_at(v(*x + 0.042, 1.971, -9.216), v(0.025, 0.009, 0.23), BLACK);
        } else if i == 3 {
            m.box_at(v(*x, 1.944, -9.24), v(0.243, 0.025, 0.159), 0x3d444b);
            for r in 0..2 {
                for k in 0..6 {
                    let u = *x - 0.097 + k as f32 * 0.039;
                    let tint = if k == 5 {
                        0xdc4538
                    } else if r == 0 {
                        GREEN
                    } else {
                        0x546e66
                    };
                    m.box_at(
                        v(u, 1.964, -9.25 + r as f32 * 0.045),
                        v(0.029, 0.013, 0.032),
                        tint,
                    )
                }
            }
        } else {
            for k in 0..3 {
                let u = (k as f32 - 1.) * 0.084;
                for j in 0..2 {
                    let y = 0.064 - j as f32 * 0.114;
                    let c = [0xe2443b, 0xe9c42b, 0x22ad77, 0x252931][(i + j + k) % 4];
                    pushbutton(m, desk, u, y, 0.029, c);
                    desk.block(m, u, y - 0.039, 0.002, 0.045, 0.013, 0.004, 0xd3d2c7);
                }
            }
        }
    }
    // Flexible microphone neck bent out of the view of the speedometer.
    let neck = [
        v(0.004, 1.931, -9.192),
        v(0.004, 2.081, -9.192),
        v(-0.017, 2.215, -9.167),
        v(-0.049, 2.295, -9.131),
        v(-0.094, 2.361, -9.078),
    ];
    tube(m, neck[0], v(0.004, 2.003, -9.192), 0.03, TRIM, 16);
    for w in neck.windows(2) {
        tube(m, w[0], w[1], 0.009, BLACK, 10);
        for k in 0..8 {
            let p = w[0].lerp(w[1], k as f32 / 8.);
            tube(
                m,
                p,
                p + (w[1] - w[0]).normalize() * 0.002,
                0.0097,
                0x39434a,
                8,
            )
        }
    }
    let end = neck[4];
    let d = (end - neck[3]).normalize();
    tube(m, end, end + 0.07 * d, 0.022, 0x34373f, 20);
    for i in [0.011, 0.063] {
        tube(m, end + i * d, end + (i + 0.005) * d, 0.023, METAL, 20)
    }
    tube(m, end + 0.07 * d, end + 0.081 * d, 0.021, BLACK, 20);
    // Anti-fatigue pedal and a driver's seat behind the eye plane.
    m.box_at(v(-0.55, 1.169, -8.87), v(0.91, 0.043, 0.56), 0x696d70);
    m.box_at(v(-0.55, 1.24, -8.99), v(0.21, 0.108, 0.159), BLACK);
    for j in -3..=3 {
        m.box_at(
            v(-0.55 + j as f32 * 0.026, 1.295, -8.99),
            v(0.011, 0.008, 0.143),
            STEEL,
        )
    }
    tube(
        m,
        v(-0.56, 1.15, -8.308),
        v(-0.56, 1.72, -8.308),
        0.083,
        BLACK,
        20,
    );
    m.box_at(v(-0.56, 1.72, -8.308), v(0.546, 0.139, 0.553), 0x254566);
    m.box_at(v(-0.56, 2.168, -8.046), v(0.528, 0.82, 0.103), 0x2a5072);
    m.box_at(v(0., 2.371, -7.751), v(2.945, 2.44, 0.104), 0xbebcb5);
    m.box_at(v(0.473, 2.212, -7.827), v(0.894, 2.19, 0.055), STEEL);
    m.box_at(
        v(0.473, 2.615, -7.862),
        v(0.692, 0.782, 0.032),
        GLOSS | 0x283b46,
    );
}

/// Only the moving faces and controls are uploaded each frame. The handle
/// shows the command; pressure, blend and current show the measured response.
pub fn instruments(
    m: &mut Mesh,
    speed: f32,
    notch: i32,
    doors: bool,
    code: &str,
    distance: f32,
    route: &Route,
    brakes: BrakeState,
) {
    if driverless(code) {
        return;
    }
    let cars = route.cars;
    let speed = if speed.is_finite() {
        speed.abs().min(999.)
    } else {
        0.
    };
    let notch = notch.clamp(-9, 5);
    position_marker(m, route, distance);
    let p = panel(GAUGE_X);
    pointer(
        m,
        p,
        DIAL_X,
        0.,
        0.007,
        gauge_angle(speed.min(120.)),
        0.095,
        LIGHT | 0xf0ae39,
    );
    p.text(
        m,
        DIAL_X,
        -0.048,
        0.009,
        0.024,
        &format!("{speed:.0}"),
        WHITE | LIGHT,
    );
    let limit = route.sample(distance).limit;
    let tint = if speed > limit + 0.5 {
        LIGHT | 0xff5457
    } else {
        CYAN
    };
    p.text(
        m,
        DIAL_X,
        -0.089,
        0.008,
        0.014,
        &format!("{limit:.0}"),
        tint,
    );
    let label = match notch {
        0 => "N".to_owned(),
        -9 => "EB".to_owned(),
        1..=5 => format!("P{notch}"),
        _ => format!("B{}", -notch),
    };
    let tint = if notch < 0 { AMBER } else { GREEN };
    p.text(m, 0.134, 0.075, 0.003, 0.022, &label, tint);
    for j in 0..15 {
        let k = 5 - j;
        let on = k == 0 || k > 0 && notch >= k || k < 0 && notch <= k;
        let color = if !on {
            LIGHT | 0x394b67
        } else if k == 0 {
            WHITE | LIGHT
        } else {
            tint
        };
        p.rect(
            m,
            0.134,
            0.046 - j as f32 * 0.0092,
            0.003,
            0.047,
            0.006,
            color,
        );
    }
    let p = panel(TGIS_X);
    let step = 0.324 / cars as f32;
    for j in 0..cars {
        let x = -0.162 + step * (j as f32 + 0.5);
        let w = step.min(0.046) - 0.003;
        for s in SIDES {
            for k in 0..4 {
                p.rect(
                    m,
                    x + w * ((k as f32 + 0.5) / 4. - 0.5),
                    0.045 + s * 0.036,
                    0.004,
                    w * 0.189,
                    0.009,
                    if doors { AMBER } else { GREEN },
                );
            }
        }
        let powered = motor(code, cars, j);
        let h = 0.002 + (brakes.car_kpa(powered) / brakes::EMERGENCY) as f32 * 0.047;
        p.rect(m, x, -0.059 + h * 0.5, 0.003, w * 0.67, h, AMBER);
        if powered {
            p.rect(
                m,
                x,
                -0.073,
                0.003,
                w - 0.002,
                0.011,
                if brakes.regen > 0.001 {
                    GREEN
                } else {
                    LIGHT | 0x506273
                },
            );
        }
    }
    let p = panel(AIR_X);
    // MR spans 0–12 and BC 0–6 in units of 100 kPa.
    pointer(
        m,
        p,
        -0.044,
        0.07,
        0.006,
        gauge_angle(brakes.reservoir_kpa as f32 / 10.),
        0.047,
        0xc32928,
    );
    pointer(
        m,
        p,
        -0.044,
        -0.061,
        0.006,
        gauge_angle(brakes.cylinder_kpa as f32 / 5.),
        0.047,
        BLACK,
    );
    p.text(m, 0.068, 0.087, 0.004, 0.022, "1500", LIGHT | 0xfd513a);
    p.text(
        m,
        0.068,
        0.,
        0.004,
        0.022,
        &brakes.amps().to_string(),
        LIGHT | 0xfd513a,
    );
    p.text(m, 0.068, -0.087, 0.004, 0.022, "100", LIGHT | 0xfd513a);
    let base = v(-0.618, 1.973, -9.215);
    let lever = base + lever_arm(notch);
    tube(m, base, lever, 0.012, STEEL, 12);
    tube(m, base, base.lerp(lever, 0.58), 0.018, BLACK, 12);
    tube(
        m,
        lever - 0.081 * Vec3::X,
        lever + 0.081 * Vec3::X,
        0.026,
        0x1a1a20,
        20,
    );
    for s in SIDES {
        let q = lever + s * 0.065 * Vec3::X;
        tube(m, q, q + s * 0.006 * Vec3::X, 0.027, 0x979995, 16)
    }
}

// Same sense and step as the web desk (train/handle-layout.ts:handleAngle).
// The cab faces -Z, so power draws the grip back towards the driver.
fn lever_arm(notch: i32) -> Vec3 {
    let (sin, cos) = (notch.clamp(-9, 5) as f32 * 0.069).sin_cos();
    v(0., 0.119 * cos, 0.119 * sin)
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

// The glass and paint follow the same curved sheet as the end wall.
// Face coordinates increase to the right when looking at the train.
#[derive(Clone, Copy)]
struct Nose {
    curve: f32,
    rake: f32,
    width: f32,
}
impl Nose {
    fn at(self, x: f32, y: f32, lift: f32) -> Vec3 {
        let u = x / self.width;
        let z = -9.884
            + self.curve * (0.49 * u * u + 0.51 * u.powi(6))
            + self.rake * ((y - 1.86) / 1.85).max(0.).powi(2)
            - lift;
        v(-x, y, z)
    }
    fn tangent(self, x: f32, y: f32, offset: f32) -> Plane {
        let axis = (self.at(x + 0.01, y, 0.) - self.at(x - 0.01, y, 0.)).normalize();
        Plane::new(self.at(x, y, offset), axis, Vec3::Y)
    }
    fn strip(
        self,
        m: &mut Mesh,
        x0: f32,
        x1: f32,
        base: impl Fn(f32) -> f32,
        top: impl Fn(f32) -> f32,
        offset: f32,
        c: u32,
    ) {
        let n = ((x1 - x0) * 12.).ceil().max(1.) as usize;
        // Sample densely along both shoulder curves and along the rake.
        let edge = |i: usize| x0 + (x1 - x0) * (0.5 - 0.5 * (i as f32 * PI / n as f32).cos());
        let rows = ((top((x0 + x1) * 0.5) - base((x0 + x1) * 0.5)).abs() / 0.36)
            .ceil()
            .max(1.) as usize;
        let at = |x: f32, k: usize| {
            self.at(
                x,
                base(x) + (top(x) - base(x)) * k as f32 / rows as f32,
                offset,
            )
        };
        for i in 0..n {
            let a = edge(i);
            let b = edge(i + 1);
            for j in 0..rows {
                m.quad(at(a, j), at(b, j), at(b, j + 1), at(a, j + 1), c);
            }
        }
    }
    fn panel(self, m: &mut Mesh, y: f32, w: f32, h: f32, r: f32, lift: f32, c: u32) {
        let arch = |x: f32| r - (r * r - (x.abs() - w + r).max(0.).powi(2)).max(0.).sqrt();
        self.strip(m, -w, w, |x| y + arch(x), |x| y + h - arch(x), lift, c);
    }
    fn line(self, m: &mut Mesh, x0: f32, x1: f32, y: f32, h: f32, lift: f32, c: u32) {
        self.strip(m, x0, x1, |_| y, |_| y + h, lift, c);
    }
}
// Clear apertures in unscaled body coordinates, shared by nose and saloon.
#[derive(Clone, Copy)]
struct FrontWindows {
    centre: f32,
    inner: f32,
    outer: f32,
    sill: f32,
    top: f32,
}

fn front_windows(code: &str) -> Option<FrontWindows> {
    match code {
        "Kg" => Some(FrontWindows {
            centre: 0.33,
            inner: 0.65,
            outer: 1.23,
            sill: 1.94,
            top: 2.92,
        }),
        "Kl" => Some(FrontWindows {
            centre: 0.29,
            inner: 0.54,
            outer: 1.17,
            sill: 2.19,
            top: 3.01,
        }),
        _ => None,
    }
}

// Front classes shared by the nose and the per-car number badge.
fn nose_shape(code: &str) -> Nose {
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let (curve, rake) = match code {
        _ if white => (0.18, 0.093),
        _ if two => (0.273, 0.224),
        "K3" => (0.124, 0.046),
        "K4" => (0.218, 0.125),
        "K5" => (0.153, 0.13),
        _ if smrt => (0.16, 0.085),
        _ if nine => (0.246, 0.174),
        _ if round => (0.37, 0.15),
        _ => (0.264, 0.18),
    };
    Nose {
        curve,
        rake,
        width: 1.56,
    }
}
/// Plane, letter height and ink of the fleet number on the front.
fn nose_badge(code: &str) -> Option<(Plane, f32, u32)> {
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let (x, y, h, ink) = match code {
        _ if white => (0., 1.588, 0.142, WHITE),
        _ if two => (0., 1.311, 0.097, WHITE),
        "K3" => (0., 1.144, 0.096, WHITE),
        "K4" | "K5" => (-0.81, 1.803, 0.089, WHITE),
        _ if smrt => (-0.805, 1.374, 0.102, BLACK),
        _ if nine => (-1., 1.856, 0.09, WHITE),
        _ if round => (
            0.,
            1.302,
            0.101,
            if code == "Kc" { 0x542325 } else { WHITE },
        ),
        _ => (0., 1.513, 0.098, WHITE),
    };
    Some((nose_shape(code).tangent(x, y, 0.081), h, ink))
}
fn nose(m: &mut Mesh, code: &str, f: &Model, route: &Route, rear: bool) {
    // Headlamps burn only at the leading end and red markers at the trailing
    // end. Fronts drawn with a single cluster change its colour instead.
    let beam = |c: u32| if rear { 0x6e7880 } else { LIGHT | c };
    let marker = |c: u32| if rear { LIGHT | 0xff2418 } else { c };
    let cluster = |c: u32| LIGHT | if rear { 0xff2418 } else { c };
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let q = nose_shape(code);
    let enamel = match code {
        _ if white || two || code == "K4" => 0xf9faf5,
        "Ke" => 0x1889c5,
        _ => f.body,
    };
    // Rounded crown, lower apron and shoulders, joined to the extrusion.
    let windows = front_windows(code);
    let mut edges: Vec<_> = (0..=28).map(|i| -1.56 + i as f32 * 3.12 / 28.).collect();
    if let Some(w) = windows {
        edges.extend([-w.outer, -w.inner, -w.centre, w.centre, w.inner, w.outer]);
        edges.sort_by(f32::total_cmp);
    }
    for pair in edges.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let crown = |x: f32| 3.751 - 0.11 * (x / 1.56).powi(2) - 0.20 * (x / 1.56).powi(10);
        let low = |x: f32| 0.89 + 0.12 * (x / 1.56).powi(10);
        let a = q.at(x0, crown(x0), 0.);
        let b = q.at(x1, crown(x1), 0.);
        let p = q.at(x0, low(x0), 0.);
        let r = q.at(x1, low(x1), 0.);
        // The end is divided vertically to preserve the windscreen rake.
        if let Some(w) = windows {
            let span = |y| [q.at(x0, y, 0.), q.at(x1, y, 0.)];
            let [l, rim] = span(w.sill);
            let [u, t] = span(w.top);
            let x = ((x0 + x1) * 0.5).abs();
            let finish = if x < w.centre || (w.inner..w.outer).contains(&x) {
                crate::mesh::TRAIN_GLASS | 0x304952
            } else if x < 1.45 {
                BLACK
            } else {
                enamel
            };
            m.quad(p, r, rim, l, enamel);
            m.quad(u, t, b, a, enamel);
            m.quad(l, rim, t, u, finish);
        } else {
            for j in 0..9 {
                let pt = |x: f32, k: i32| q.at(x, low(x) + (crown(x) - low(x)) * k as f32 / 9., 0.);
                m.quad(pt(x0, j), pt(x1, j), pt(x1, j + 1), pt(x0, j + 1), enamel)
            }
        }
        m.quad(a, b, v(b.x, b.y, -9.18), v(a.x, a.y, -9.18), enamel);
        m.quad(p, r, v(r.x, r.y, -9.18), v(p.x, p.y, -9.18), 0x848686);
    }
    for s in SIDES {
        for i in 0..10 {
            let y = 1.01 + 0.243 * i as f32;
            let b = q.at(s * 1.56, y, 0.);
            let t = q.at(s * 1.56, y + 0.243, 0.);
            m.quad(b, t, v(t.x, t.y, -9.18), v(b.x, b.y, -9.18), enamel)
        }
    }
    if white {
        q.panel(m, 1.305, 1.482, 2.269, 0.245, 0.019, f.band);
        q.panel(m, 1.391, 1.359, 2.159, 0.181, 0.026, 0x171d2b);
        q.panel(m, 1.433, 1.321, 2.069, 0.155, 0.034, 0x252c3c);
        q.line(m, -1.308, 0.867, 1.81, 0.063, 0.048, 0xe24647);
        q.strip(
            m,
            0.867,
            0.949,
            |x| 1.81 + (x - 0.867) * 0.72,
            |_| 1.873,
            0.048,
            0xe24647,
        );
    } else if round {
        // Korail 321000 / 361000 and AREX. The wrap-around coloured lip
        // rises steeply towards the outboard pair of circular lamps.
        let blue = if code == "Ke" { 0x73cced } else { f.band };
        q.panel(m, 1.481, 1.442, 2.028, 0.365, 0.019, blue);
        q.panel(m, 1.732, 1.321, 1.804, 0.286, 0.029, BLACK);
        let lip = |x: f32| 1.202 + 0.925 * (x / 1.375).powi(4);
        let upper = |x: f32| 1.777 + 0.677 * (x / 1.375).powi(4);
        q.strip(m, -1.375, 1.375, lip, upper, 0.045, blue);
        let accent = match code {
            "Kc" => 0xd2333c,
            "Ke" => 0xd6e3e9,
            _ => f.band,
        };
        q.strip(m, -1.375, 1.375, lip, |x| lip(x) + 0.237, 0.054, accent);
        if code == "Ke" {
            q.line(m, -1.535, 1.535, 1.22, 0.058, 0.057, WHITE)
        }
    } else if two {
        // Line 2 has white pillars and a low, angular green bib.
        let chin = |x: f32| 1.201 + 0.591 * ((x.abs() - 0.84) / 0.48).clamp(0., 1.);
        q.panel(m, 1.668, 1.308, 1.881, 0.211, 0.017, 0x232c37);
        q.strip(
            m,
            -1.289,
            1.289,
            |x| chin(x) + 0.271,
            |_| 2.272,
            0.025,
            0x23303b,
        );
        q.strip(m, -1.549, 1.549, chin, |x| chin(x) + 0.217, 0.034, f.band);
    } else if code == "K3" {
        let rise = |x: f32| 1.225 + 0.313 * (x.abs() / 1.5).powi(4);
        q.panel(m, 1.213, 1.401, 2.336, 0.197, 0.021, 0x1d2734);
        q.strip(m, -1.531, 1.531, |_| 1.057, rise, 0.037, f.band);
        q.line(m, -0.626, 0.626, 1.058, 0.164, 0.046, 0x20262a);
    } else if code == "K4" {
        q.panel(m, 1.455, 1.125, 2.032, 0.127, 0.024, BLACK);
        q.line(m, -1.491, 1.491, 1.387, 0.079, 0.031, BLACK);
        for s in SIDES {
            let r = q.tangent(s * 1.247, 2.862, 0.044);
            r.disc(m, 0., 0., 0., 0.077, 0x184583, 18);
            r.text(m, 0., 0., 0.002, 0.079, "S", WHITE);
            for (i, ch) in "서울교통공사".chars().enumerate() {
                r.text(
                    m,
                    0.,
                    -0.139 - i as f32 * 0.097,
                    0.003,
                    0.083,
                    &ch.to_string(),
                    0x184583,
                )
            }
        }
    } else if code == "K5" {
        q.panel(m, 1.431, 1.483, 2.083, 0.195, 0.027, 0x1c2127);
        q.line(m, -1.311, 1.311, 1.872, 0.024, 0.033, 0x4d5660);
    } else if smrt {
        // Early SMRT fleet, stainless-steel front with two sweeping ribbons.
        q.panel(m, 2.071, 1.491, 1.441, 0.126, 0.023, 0x242c36);
        let tint = if code == "K7" { 0x565751 } else { f.band };
        let rise = |x: f32| 1.112 + 0.477 * ((x + 0.44) / 0.843).clamp(0., 1.).sqrt();
        for offset in [0., 0.152] {
            q.strip(
                m,
                -0.439,
                1.514,
                |x| rise(x) + offset,
                |x| rise(x) + offset + 0.094,
                0.023,
                tint,
            );
            q.line(m, -1.514, -0.39, 1.586 + offset, 0.095, 0.023, tint);
        }
        q.line(m, -1.487, 1.487, 1.027, 0.03, 0.031, BLACK);
    } else if nine {
        q.panel(m, 1.202, 1.441, 2.326, 0.149, 0.024, 0xb88f51);
        q.panel(m, 2.059, 1.435, 1.471, 0.124, 0.031, 0x222831);
        q.line(m, -1.118, 1.118, 1.558, 0.096, 0.042, BLACK);
        q.line(m, 0.633, 0.658, 1.218, 2.219, 0.051, BLACK);
    } else if matches!(code, "Kd" | "Ki" | "Kj" | "Kb" | "Kk") {
        q.panel(m, 1.245, 1.41, 2.259, 0.183, 0.019, 0x1d2835);
        q.line(
            m,
            -1.398,
            1.398,
            1.108,
            0.142,
            0.026,
            if code == "Kj" { 0x73b445 } else { f.band },
        );
        for s in SIDES {
            q.strip(
                m,
                s * 1.39 - 0.116,
                s * 1.39 + 0.116,
                |_| 1.208,
                |x| 3.525 - 0.12 * (x / 1.56).powi(10),
                0.034,
                f.band,
            )
        }
    } else {
        if let Some(w) = windows {
            q.line(m, -1.444, 1.444, w.top, 3.447 - w.top, 0.023, 0x242c36);
            q.line(m, -1.444, 1.444, 1.81, w.sill - 1.81, 0.023, BLACK);
        } else {
            q.panel(m, 1.483, 1.444, 2.018, 0.246, 0.023, 0x242c36);
        }
        let rise = |x: f32| 1.175 + 0.42 * (x / 1.444).abs();
        q.strip(m, -1.426, 1.426, rise, |_| 1.82, 0.034, f.band);
        q.strip(m, -1.426, 1.426, |x| rise(x) - 0.079, rise, 0.035, f.accent);
    }
    let w = match code {
        "K4" => 1.04,
        "K3" | "Kd" | "Ki" => 1.23,
        _ if smrt || nine => 1.408,
        _ if round || two => 1.242,
        _ if white => 1.296,
        _ => 1.353,
    };
    let sill = match code {
        _ if smrt || nine => 2.154,
        _ if round => 2.02,
        _ => 1.94,
    };
    if windows.is_none() {
        q.panel(m, sill - 0.026, w, 3.103 - sill, 0.122, 0.055, 0x0d1720);
        q.panel(
            m,
            sill,
            w - 0.031,
            3.017 - sill,
            0.095,
            0.063,
            GLOSS | 0x273b4e,
        );
        // Muted sky band, sun blinds and a fine glimpse of the driver's desk.
        q.line(
            m,
            -w + 0.082,
            w - 0.082,
            2.805,
            0.152,
            0.073,
            GLOSS | 0x19405a,
        );
        q.line(m, -w + 0.075, w - 0.075, 2.783, 0.018, 0.077, 0x41718a);
        q.line(
            m,
            -w + 0.112,
            w - 0.112,
            sill + 0.028,
            0.11,
            0.074,
            0x263240,
        );
        q.line(
            m,
            -w + 0.103,
            w - 0.103,
            sill + 0.137,
            0.009,
            0.075,
            0x4a5660,
        );
        for s in SIDES {
            let origin = q.at(s * 0.089, sill - 0.015, 0.094);
            m.beam(origin, q.at(s * 0.657, 2.336, 0.092), 0.023, 0.024, BLACK);
            m.beam(
                q.at(s * 0.36, sill + 0.179, 0.092),
                q.at(s * 1.056, 2.553, 0.092),
                0.021,
                0.025,
                0x101820,
            );
            tube(m, origin, origin + Vec3::Z * 0.031, 0.039, BLACK, 10)
        }
        let seam = match code {
            "K1" | "K1G" | "K1D" | "K1S" | "K2" | "K2D" | "K2S" | "K4" | "K5" | "Kd" => None,
            "K3" | "Ke" | "Kc" | "Kf" | "Kh" => Some(-0.671),
            _ => Some(0.651),
        };
        if let Some(x) = seam {
            q.line(m, x - 0.021, x + 0.021, sill, 3.127 - sill, 0.085, 0x20242c);
        }
    }
    q.panel(m, 3.124, 1.111, 0.294, 0.063, 0.053, 0x10161c);
    let service = if route.code.ends_with('X') {
        "급행"
    } else {
        "일반"
    };
    for (x, w, name) in [(-0.668, 0.387, service), (0.591, 0.741, destination(route))] {
        q.line(m, x - w * 0.5, x + w * 0.5, 3.177, 0.166, 0.064, 0x172321);
        let h = (w / (name.chars().count() as f32 * 1.18)).min(0.121);
        let left = x - (name.chars().count().saturating_sub(1)) as f32 * h * 0.58;
        for (k, ch) in name.chars().enumerate() {
            let u = left + h * 1.16 * k as f32;
            let face = q.tangent(u, 3.26, 0.087);
            face.text(m, 0., 0., 0., h, &ch.to_string(), LIGHT | 0xb4e4ae)
        }
    }
    let logo = Plane::new(q.at(0., 3.27, 0.079), Vec3::NEG_X, Vec3::Y);
    logo.disc(m, 0., 0., 0., 0.065, f.band | LIGHT, 20);
    if let Some(ch) = code.chars().nth(1).filter(|ch| ch.is_ascii_digit()) {
        logo.text(m, 0., 0., 0.003, 0.081, &ch.to_string(), WHITE | LIGHT)
    }
    for s in SIDES {
        let (x, y) = match code {
            _ if white => (1.066, 1.614),
            _ if two => (0.687, 1.737),
            "K3" => (1.053, 1.463),
            "K4" => (0.651, 1.568),
            "K5" => (0.98, 1.119),
            _ if nine => (0.935, 1.606),
            _ if round => (1.071, 1.892),
            _ if smrt => (0.928, 1.713),
            _ => (1.061, 1.654),
        };
        let panel = q.tangent(s * x, y, 0.081);
        if white {
            panel.plate(m, 0., 0., 0., 0.232, 0.302, 0.039, BLACK);
            panel.plate(m, 0., 0., 0.007, 0.197, 0.279, 0.024, 0x80888c);
            panel.rect(m, 0., 0.041, 0.013, 0.151, 0.139, beam(0xfff9e5));
            panel.rect(m, 0., -0.073, 0.014, 0.155, 0.073, marker(GLOSS | 0x9f2435));
            for j in -2..=2 {
                panel.rect(m, j as f32 * 0.032, 0.042, 0.015, 0.003, 0.138, 0xe5e8e9);
            }
        } else if round {
            for (i, r) in [0.112, 0.079].iter().enumerate() {
                let u = s * (i as f32 - 0.5) * 0.142;
                let y = (i as f32 - 0.5) * 0.185;
                panel.disc(m, u, y, 0.005, *r + 0.021, METAL, 20);
                panel.disc(m, u, y, 0.009, *r, BLACK, 20);
                panel.disc(
                    m,
                    u,
                    y,
                    0.014,
                    *r - 0.024,
                    if i == 1 {
                        marker(0x962935)
                    } else {
                        beam(0xfff4d7)
                    },
                    20,
                );
            }
        } else if two {
            let a = panel.at(s * 0.343, 0.143, 0.);
            let b = panel.at(s * 0.208, -0.131, 0.);
            let c = panel.at(-s * 0.328, -0.131, 0.);
            let d = panel.at(-s * 0.207, 0.143, 0.);
            m.quad(a, b, c, d, BLACK);
            for j in -1..=1 {
                for k in -2..=2 {
                    let x = k as f32 * 0.084 + j as f32 * s * 0.028;
                    panel.disc(m, x, j as f32 * 0.054, 0.007, 0.017, cluster(0xf4f7e5), 8);
                }
            }
        } else if smrt {
            panel.plate(m, 0., 0., 0., 0.458, 0.201, 0.039, 0x39393b);
            for t in SIDES {
                panel.disc(m, t * 0.093, 0., 0.007, 0.084, 0xa3a5a0, 18);
                panel.disc(m, t * 0.093, 0., 0.009, 0.067, BLACK, 18);
                panel.disc(
                    m,
                    t * 0.093,
                    0.,
                    0.012,
                    0.048,
                    if s == t {
                        beam(0xfff2d1)
                    } else {
                        marker(0x913b35)
                    },
                    18,
                )
            }
        } else if nine || code == "K4" {
            panel.plate(m, 0., 0., 0., 0.381, 0.121, 0.027, BLACK);
            panel.rect(m, 0., 0., 0.007, 0.311, 0.068, cluster(0xfff5ce));
        } else {
            panel.plate(m, 0., 0., 0., 0.341, 0.228, 0.074, BLACK);
            panel.plate(m, 0., 0.026, 0.013, 0.274, 0.086, 0.036, beam(0xfff6e9));
            panel.rect(m, 0., -0.061, 0.014, 0.221, 0.035, marker(GLOSS | 0xbd3042))
        }
    }
    // The front number is drawn per car by car_numbers::plates.
    if white {
        q.tangent(1.097, 1.847, 0.082)
            .text(m, 0., 0., 0., 0.057, "KORAIL", WHITE)
    } else if nine || two || smrt {
        let mark = q.tangent(
            0.,
            if nine {
                1.616
            } else if two {
                1.747
            } else {
                1.958
            },
            0.082,
        );
        mark.disc(
            m,
            0.,
            0.,
            0.,
            0.131,
            if nine { WHITE } else { 0x264990 },
            24,
        );
        mark.text(
            m,
            0.,
            0.,
            0.002,
            0.141,
            if nine { "9" } else { "S" },
            if nine { BLACK } else { WHITE },
        );
    } else if code == "K3" {
        q.tangent(0., 1.452, 0.082)
            .text(m, 0., 0., 0., 0.114, "서울교통공사", 0xe3a951)
    } else if matches!(code, "Kc" | "Kd" | "Kf" | "Kh" | "Ki" | "Ke") {
        let y = if round { 1.575 } else { 1.695 };
        q.tangent(0., y, 0.082).text(
            m,
            0.,
            0.,
            0.,
            0.113,
            if code == "Ke" { "AREX" } else { "KORAIL" },
            WHITE,
        )
    }
    let enclosed = smrt || nine || round;
    if enclosed {
        // Metal apron fills both cheeks around the coupler recess.
        let p = Plane::new(v(0., 0., -9.867), Vec3::NEG_X, Vec3::Y);
        p.rect(m, 0., 0.341, 0.011, 1.206, 0.117, enamel);
        for s in SIDES {
            let inner = if round { 0.606 } else { 0.554 };
            m.quad(
                p.at(s * inner, 1.107, 0.003),
                p.at(s * 1.494, 1.107, -0.165),
                p.at(s * 1.244, 0.309, -0.107),
                p.at(s * (inner - 0.134), 0.309, 0.009),
                enamel,
            );
        }
    }
    // Recessed anti-climber, working clearance around the central coupler.
    if enclosed {
        m.box_at(v(0., 0.731, -9.766), v(1.273, 0.68, 0.114), BLACK);
    } else {
        m.box_at(v(0., 0.87, -9.824), v(2.34, 0.407, 0.131), BLACK);
        m.box_at(v(0., 0.356, -9.509), v(2.429, 0.226, 0.202), 0x292e32);
    }
    for s in SIDES {
        m.box_at(v(1.315 * s, 0.805, -9.564), v(0.292, 0.44, 0.417), enamel);
        if !enclosed {
            m.box_at(v(0.83 * s, 0.827, -9.884), v(0.301, 0.263, 0.087), TRIM);
            for k in 0..4 {
                m.box_at(
                    v(0.83 * s, 0.734 + k as f32 * 0.065, -9.941),
                    v(0.29, 0.029, 0.084),
                    0x4c4e51,
                )
            }
        }
        for j in 0..7 {
            let line = |i: i32| {
                v(
                    s * (0.267 + 0.444 * i as f32 / 7.),
                    0.805 - 0.321 * (i as f32 * PI / 7.).sin(),
                    -9.937,
                )
            };
            if !enclosed {
                tube(m, line(j), line(j + 1), 0.021, 0x191c21, 6)
            }
        }
    }
    m.box_at(v(0., 0.763, -9.847), v(0.466, 0.29, 0.246), 0x343739);
    m.box_at(v(0., 0.764, -9.969), v(0.306, 0.185, 0.053), 0x494c4e);
    m.box_at(v(0., 0.762, -9.994), v(0.125, 0.096, 0.011), BLACK);
}

// Build the skin around the actual clear opening. A solid backing plate
// would hide the cabin even when the pane is drawn in the glass pass.
fn surround(
    m: &mut Mesh,
    p: Plane,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    depth: f32,
    bounds: [f32; 4],
    color: u32,
) {
    let [left, right, low, high] = bounds;
    let mut fill = |l: f32, r: f32, b: f32, t: f32| {
        if r > l && t > b {
            p.rect(m, (l + r) * 0.5, (b + t) * 0.5, depth, r - l, t - b, color);
        }
    };
    let (a, b) = (x - w * 0.5, x + w * 0.5);
    fill(left, a, low, high);
    fill(b, right, low, high);
    fill(a, b, low, y - h * 0.5);
    fill(a, b, y + h * 0.5, high);
}

fn side_glass(m: &mut Mesh, p: Plane, x: f32, y: f32, w: f32, h: f32) {
    let radius = if w < 0.8 { 0.09 } else { 0.072 };
    for sign in SIDES {
        p.block(
            m,
            x + sign * (w * 0.5 + 0.013),
            y,
            -0.035,
            0.026,
            h - 2. * radius,
            0.098,
            TRIM,
        );
        p.block(
            m,
            x,
            y + sign * (h * 0.5 + 0.013),
            -0.035,
            w - 2. * radius,
            0.026,
            0.098,
            TRIM,
        );
        p.rect(
            m,
            x,
            y + sign * (h * 0.5 + 0.024),
            0.015,
            w - 2. * radius,
            0.008,
            METAL,
        );
    }
    p.rect(m, x, y, -0.025, w, h, crate::mesh::TRAIN_GLASS | 0x6e8b94);
    // Roll the outside of the gasket as well as its inside. Fill the
    // exposed triangular pocket behind the curved section with sheet metal.
    for sx in SIDES {
        for sy in SIDES {
            let corner = p.at(x + sx * w * 0.5, y + sy * h * 0.5, 0.);
            let edge = |i: i32, r: f32, depth: f32| {
                let (s, c) = (i as f32 * FRAC_PI_2 / 6.).sin_cos();
                corner + p.r * sx * (r * c - radius) + p.u * sy * (r * s - radius) + p.n * depth
            };
            for i in 0..6 {
                let a = edge(i, radius, 0.014);
                let b = edge(i + 1, radius, 0.014);
                m.quad(
                    a,
                    b,
                    edge(i + 1, radius + 0.026, 0.014),
                    edge(i, radius + 0.026, 0.014),
                    TRIM,
                );
                m.quad(
                    a,
                    b,
                    edge(i + 1, radius, -0.084),
                    edge(i, radius, -0.084),
                    BLACK,
                );
            }
            for i in [0, 2, 4] {
                m.quad(
                    corner,
                    edge(i, radius, 0.),
                    edge(i + 1, radius, 0.),
                    edge(i + 2, radius, 0.),
                    0xbabbb7,
                );
            }
        }
    }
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

fn sides(m: &mut Mesh, f: &Model, code: &str, cab: bool) {
    let short = code == "KeX";
    let one = code.starts_with("K1");
    // Korail Kc/Kf/Kh flanks are drawn by korail_regional.
    let regional = matches!(code, "Kc" | "Kf" | "Kh");
    // Kd/Ki flanks are drawn by korail_bundang.
    let bundang = matches!(code, "Kd" | "Ki");
    let doors = door_centres(code);
    let skin = livery::skin(code, f);
    if code == "Ko" {
        gtx_doors::gtx_doors(m, doors, f.body);
    } else {
        door_trim::door_trim(m, code, doors);
    }
    eaves::eaves(m, code, cab, doors);
    sill::sill(m, code, cab, doors);
    let interior = m.vertices.len();
    saloon::saloon(m, code, cab, doors);
    if code != "Ko" {
        vestibule::vestibule(m, doors);
    }
    passenger_signs::passenger_signs(m, code, cab, doors, f.band);
    racks::racks(m, code, cab, doors);
    seats::seats(m, code, cab);
    handholds::handholds(m, code, cab, doors);
    transverse::transverse(m, code, cab, doors);
    accessibility::accessibility(m, code, cab, doors);
    end_display::end_display(m, code, cab, f.band);
    m.interior_from(interior);
    for s in SIDES {
        let p = Plane::new(v(s * 1.56, 0., 0.), -s * Vec3::Z, Vec3::Y);
        let z0 = if cab { -9.18 } else { -9.773 };
        let len = 9.773 - z0;
        let center = -s * (9.773 + z0) * 0.5;
        // Both skins must stop at the pocket of each recessed door.
        p.rect(m, center, 1.0675, 0., len, 0.115, skin);
        p.rect(m, center, 3.32, 0., len, 0.24, skin);
        let inner = Plane {
            o: p.at(0., 0., -0.08),
            ..p
        };
        let lining = crate::mesh::INTERIOR | 0xeae8df;
        inner.rect(m, center, 3.235, 0., len, 0.13, lining);
        let mut from = z0;
        for end in doors.iter().map(|z| z - 0.65).chain([9.773]) {
            let x = -s * (from + end) * 0.5;
            let width = end - from;
            p.rect(m, x, 1.5275, 0., width, 0.805, skin);
            p.rect(m, x, 3.07, 0., width, 0.26, skin);
            inner.rect(m, x, 1.54, 0., width, 0.78, lining);
            inner.rect(m, x, 3.055, 0., width, 0.23, lining);
            if regional {
                korail_regional::belt(m, p, code, f.band, x, width);
            } else if bundang {
                korail_bundang::belt(m, p, code, f.band, x, width);
            } else if !(cab && from == z0 && matches!(code, "K2" | "K2S")) {
                livery::belt(m, p, code, f, x, width, 0.);
            }
            from = end + 1.3;
        }
        p.rect(m, center, 1.072, 0.005, len, 0.086, 0x81898e);
        p.rect(m, center, 3.364, 0.007, len, 0.045, 0x9b9fa0);
        if matches!(code, "K2" | "K2S" | "K2D") {
            let start = if cab { doors[0] - 0.65 } else { z0 };
            p.rect(
                m,
                -s * (start + 9.773) * 0.5,
                3.281,
                0.006,
                9.773 - start,
                0.072,
                livery::VINYL | if code == "K2D" { 0x0ca467 } else { 0x89b9a3 },
            );
        }
        if !regional && (code == "Kc" || code == "Kf") {
            p.rect(m, center, 3.25, 0.009, len, 0.126, f.band);
            for i in 0..5 {
                p.rect(
                    m,
                    center,
                    1.284 + i as f32 * 0.063,
                    0.004,
                    len,
                    0.015,
                    0xafb5b9,
                );
            }
        }
        for &z in doors {
            if code == "Ko" {
                continue;
            }
            let x = -s * z;
            for t in SIDES {
                p.rect(m, x + t * 0.7625, 2.435, 0., 0.225, 1.01, skin);
                inner.rect(m, x + t * 0.7625, 2.435, 0., 0.225, 1.01, lining);
                p.block(
                    m,
                    x + t * 0.655,
                    2.16,
                    -0.018,
                    0.018,
                    2.077,
                    0.044,
                    0x424849,
                );
            }
            p.rect(m, x, 1.142, 0.013, 1.38, 0.042, 0xd1d4ce);
            p.rect(m, x, 3.214, 0.013, 1.374, 0.027, METAL);
            // Regional number panels sit beside the doors instead. Ki shows
            // no generic per-door lamps (korail_bundang draws its own).
            if one || regional || matches!(code, "K2" | "K2S" | "K2D" | "Ki") {
                continue;
            }
            let lamp_height_mm = 3141.;
            p.rect(
                m,
                x + 0.823,
                lamp_height_mm / 1000.,
                0.014,
                0.132,
                0.107,
                BLACK,
            );
            p.rect(m, x + 0.823, 3.146, 0.016, 0.089, 0.027, 0xb6c0bc);
            p.rect(m, x - 0.789, 2.952, 0.014, 0.067, 0.159, 0xa54834);
        }
        for wall in doors.windows(2) {
            let span = wall[1] - wall[0] - 1.75;
            if bundang {
                let x = -s * (wall[0] + wall[1]) * 0.5;
                korail_bundang::bay(m, p, inner, x, span, skin, lining, code);
                continue;
            }
            // Leave a solid pocket behind both open sliding leaves.
            // A wide fixed light is not two narrow windows with a post.
            if matches!(
                code,
                "K1" | "K1G"
                    | "K1S"
                    | "K1D"
                    | "K2"
                    | "K2S"
                    | "K2D"
                    | "K3"
                    | "K4"
                    | "K5"
                    | "K7"
                    | "K8"
                    | "K9"
                    | "K9X"
                    | "Kc"
            ) || regional
            {
                let x = -s * (wall[0] + wall[1]) * 0.5;
                let (width, height) = korail_regional::window(code).unwrap_or((
                    (wall[1] - wall[0] - 2.706).min(match code {
                        "K3" => 1.84,
                        "K5" => 1.993,
                        "K9" | "K9X" => 2.,
                        c if c.starts_with("K1") || c == "Kc" => 1.734,
                        _ => 2.34,
                    }),
                    0.916,
                ));
                let bounds = [x - span * 0.5, x + span * 0.5, 1.93, 2.94];
                surround(m, p, x, 2.427, width, height, 0., bounds, skin);
                surround(m, inner, x, 2.427, width, height, 0., bounds, lining);
                side_glass(m, p, x, 2.427, width, height);
                if code == "K5" {
                    livery::woojin(m, p, x, span + 0.45, width, f.band);
                }
                continue;
            }
            let count = if code == "Ko" {
                2
            } else if short {
                7
            } else {
                (span / 1.58).ceil() as i32
            };
            for k in 0..count {
                let x = -s * (wall[0] + 0.875 + span * (k as f32 + 0.5) / count as f32);
                let bay = span / count as f32;
                for t in SIDES {
                    let post = x + t * (bay * 0.5 - 0.033);
                    p.rect(
                        m,
                        post,
                        2.435,
                        0.,
                        0.066,
                        1.01,
                        if code == "Ke" { TRIM } else { skin },
                    );
                    inner.rect(m, post, 2.435, 0., 0.066, 1.01, lining);
                }
                p.rect(m, x, 2.91625, 0., bay - 0.132, 0.0475, skin);
                inner.rect(m, x, 2.91625, 0., bay - 0.132, 0.0475, lining);
                side_glass(m, p, x, 2.411, bay - 0.132, 0.963);
            }
        }
        let mark = -s * ((doors[0] + doors[1]) * 0.5);
        if matches!(code, "K2" | "K2S" | "K2D") {
            // The fleet number is drawn per car by car_numbers::plates.
        } else if regional {
            korail_regional::markings(m, p, s, cab, code);
        } else if one {
            korail_312::markings(m, p, s, cab);
        } else if bundang {
            korail_bundang::markings(m, p, s, cab, code);
        } else {
            let brand = match code {
                "Ko" => "GTX-A",
                "Ke" | "KeX" => "AREX",
                "Kj" => "U LINE",
                "Kk" => "EVERLINE",
                "Kp" => "MAGLEV",
                _ => "METRO",
            };
            p.disc(m, mark, 1.427, 0.014, 0.113, f.band, 20);
            p.text(m, mark + 0.526, 1.429, 0.014, 0.106, brand, 0x394748);
        }
        for t in SIDES {
            if t < 0. && cab {
                let x = s * 8.537;
                let length = 9.18 + doors[0] - 0.875;
                p.rect(
                    m,
                    s * (9.18 - length * 0.5),
                    2.435,
                    0.,
                    length,
                    1.01,
                    f.body,
                );
                p.rect(m, x, 2.15, 0.012, 0.882, 2.11, 0x41484b);
                p.rect(m, x, 2.15, 0.014, 0.841, 2.073, f.body);
                // The separate driver compartment is only modelled in cab view.
                p.plate(m, x, 2.624, 0.022, 0.64, 0.95, 0.08, TRIM);
                p.plate(m, x, 2.624, 0.026, 0.585, 0.898, 0.065, GLOSS | 0x374c57);
                for k in SIDES {
                    p.block(m, x + k * 0.414, 1.926, 0.04, 0.024, 0.815, 0.031, METAL);
                    for h in [1.54, 2.316] {
                        p.block(m, x + k * 0.414, h, 0.022, 0.037, 0.035, 0.063, 0x6e767b)
                    }
                }
            } else {
                let edge = doors.last().copied().unwrap_or(7.08) + 0.875;
                let span = 9.773 - edge;
                let x = -s * t * (edge + span * 0.5);
                if regional {
                    korail_regional::end_window(m, p, inner, x, span, skin, lining, code);
                    continue;
                }
                if one {
                    korail_312::end_window(m, p, inner, x, span, skin, lining);
                    continue;
                }
                if bundang {
                    korail_bundang::end_window(m, p, inner, x, span, skin, lining, code);
                    continue;
                }
                let count = (span / 1.93).ceil() as usize;
                for j in 0..count {
                    let w = span / count as f32;
                    let x = -s * t * (edge + (j as f32 + 0.5) * w);
                    p.rect(m, x, 2.91625, 0., w - 0.207, 0.0475, skin);
                    inner.rect(m, x, 2.91625, 0., w - 0.207, 0.0475, lining);
                    for sign in SIDES {
                        let post = x + sign * (w * 0.5 - 0.05175);
                        p.rect(m, post, 2.435, 0., 0.1035, 1.01, skin);
                        inner.rect(m, post, 2.435, 0., 0.1035, 1.01, lining);
                    }
                    side_glass(m, p, x, 2.411, w - 0.207, 0.963)
                }
            }
        }
    }
}

fn roof(m: &mut Mesh, z0: f32, cab: bool) {
    let crown = |x: f32| 3.751 - 0.11 * (x / 1.56).powi(2) - 0.20 * (x / 1.56).powi(10);
    for i in 0..28 {
        let a = -1.56 + 3.12 * i as f32 / 28.;
        let b = a + 3.12 / 28.;
        m.quad(
            v(a, crown(a), z0),
            v(a, crown(a), 9.773),
            v(b, crown(b), 9.773),
            v(b, crown(b), z0),
            0xa9adb0,
        );
        for s in SIDES {
            if cab && s < 0. {
                continue;
            }
            let z = s * 9.773;
            m.quad(
                v(a, crown(a), z),
                v(b, crown(b), z),
                v(b, 3.442, z),
                v(a, 3.442, z),
                0x848b8e,
            )
        }
    }
    for s in SIDES {
        for x in [1.25, 1.423] {
            m.box_at(
                v(s * x, crown(x) + 0.024, (9.773 + z0) / 2.),
                v(0.048, 0.064, 9.773 - z0),
                0x919395,
            );
        }
    }
    for z in [-6.434, 6.434] {
        // Pressed curved air-conditioning shrouds. Gaps between covers
        // expose dark condenser fins on the upper and lateral surfaces.
        m.box_at(v(0., 3.789, z), v(2.16, 0.195, 3.825), 0x616368);
        for k in -1..=1 {
            let z = z + k as f32 * 1.269;
            m.box_at(v(0., 3.942, z), v(1.896, 0.28, 1.221), 0xa3a7a9);
            m.box_at(v(0., 4.11, z), v(1.326, 0.107, 1.214), 0xb7babe);
            for s in SIDES {
                m.beam(
                    v(s * 0.654, 4.112, z),
                    v(s * 0.946, 4.012, z),
                    1.221,
                    0.109,
                    0xb2b4b8,
                );
                for j in 0..9 {
                    m.box_at(
                        v(s * 0.95, 3.925, z - 0.476 + j as f32 * 0.118),
                        v(0.018, 0.182, 0.071),
                        0x4a5156,
                    );
                }
            }
            if k == 0 {
                for j in 0..8 {
                    m.box_at(
                        v(0., 4.172, z - 0.494 + j as f32 * 0.141),
                        v(1.074, 0.021, 0.073),
                        0x545659,
                    );
                }
            }
        }
    }
    if cab {
        tube(
            m,
            v(0., 3.729, -8.77),
            v(0., 3.903, -8.77),
            0.051,
            0x6c7174,
            12,
        );
        m.box_at(v(0., 3.91, -8.77), v(0.177, 0.032, 0.123), STEEL);
    } else {
        for s in SIDES {
            let x = s * 0.756;
            m.box_at(v(x, 3.841, 0.), v(0.078, 0.169, 8.16), 0x666768);
            for j in 0..7 {
                m.box_at(
                    v(x, 3.809, -3.72 + j as f32 * 1.24),
                    v(0.124, 0.208, 0.133),
                    0x4f5257,
                )
            }
        }
    }
}

fn exterior(m: &mut Mesh, code: &str, f: &Model, end: Option<(&Route, bool)>, powered: bool) {
    let cab = end.is_some();
    let start = m.vertices.len();
    let z0 = if cab { -9.18 } else { -9.773 };
    let len = 9.773 - z0;
    m.box_at(v(0., 0.979, z0 + len / 2.), v(3.073, 0.11, len), 0x666c6f);
    sides(m, f, code, cab);
    roof(m, z0, cab);
    if let Some((route, rear)) = end {
        nose(m, code, f, route, rear)
    }
    gangway::gangway(m, code, cab);
    if code == "Kp" {
        maglev::skirt(m, f.band);
    }
    let scale = shell_scale(code);
    if scale != Vec3::ONE {
        m.scale_from(start, scale);
    }
    // Axle and tread coordinates remain in rail gauge space on narrow cars.
    if code != "Kp" {
        bogies::bogies(m, code);
        underfloor::underfloor(m, code, powered);
    }
}

/// Single-arm collector, fitted only on selected motor coaches by the renderer.
/// The head follows wire height. Keep the elbow folded on a short tunnel span.
pub fn pantograph(m: &mut Mesh, code: &str, wire: f32) {
    if !wire.is_finite()
        || wire < 4.3
        || matches!(family(code), "Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp")
    {
        return;
    }
    let base = v(0., 4.134, -0.911);
    let head = v(0., wire - 0.094, -0.36);
    let rise = (head.y - base.y).max(0.);
    let elbow = v(
        0.,
        base.y + rise * 0.43,
        base.z + (1.72f32.powi(2) - (rise * 0.43).powi(2)).max(0.1).sqrt(),
    );
    for s in SIDES {
        let x = s * 0.466;
        for z in [-1.025, 0.855] {
            tube(m, v(x, 3.69, z), v(x, 4.027, z), 0.067, 0x453833, 10);
            for j in 0..4 {
                let y = 3.779 + j as f32 * 0.057;
                tube(m, v(x, y, z), v(x, y + 0.042, z), 0.114, 0x6e5144, 10);
            }
        }
        m.box_at(v(x, 4.038, -0.104), v(0.099, 0.096, 2.248), 0x414446);
        m.beam(
            elbow + Vec3::X * s * 0.093,
            head + Vec3::X * s * 0.395,
            0.042,
            0.052,
            0x474947,
        );
        m.beam(
            base + Vec3::X * s * 0.168 - Vec3::Z * 0.206,
            elbow + Vec3::X * s * 0.093 - Vec3::Z * 0.16,
            0.027,
            0.024,
            0x454749,
        );
        let p = head + Vec3::Z * s * 0.137;
        m.box_at(p + Vec3::Y * 0.043, v(1.748, 0.067, 0.052), STEEL);
        m.box_at(p + Vec3::Y * 0.085, v(1.387, 0.018, 0.055), BLACK);
        for t in SIDES {
            m.beam(
                p + v(t * 0.849, 0.044, 0.),
                p + v(t * 1.032, -0.119, 0.),
                0.046,
                0.047,
                STEEL,
            );
        }
        m.box_at(head + Vec3::X * s * 0.391, v(0.071, 0.093, 0.342), BLACK)
    }
    for (p, width) in [(base, 1.019), (elbow, 0.328)] {
        let dx = Vec3::X * width / 2.;
        tube(m, p - dx, p + dx, 0.081, TRIM, 12);
    }
    m.beam(base, elbow, 0.121, 0.085, 0x34383b);
}

#[cfg(test)]
mod tests {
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
