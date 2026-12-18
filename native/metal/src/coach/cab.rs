//! Driver's desk, its gauges and screens, and the moving controls.
use super::{
    AMBER, BLACK, BrakeState, CYAN, GLOSS, GREEN, LIGHT, METAL, Mesh, PI, Plane, Route, SIDES,
    STEEL, TAU, TRIM, Vec3, WHITE, brakes, driverless, motor, tube, v,
};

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
pub(super) fn gauge_angle(speed: f32) -> f32 {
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
pub(super) fn destination(route: &Route) -> &str {
    match (route.code.as_str(), route.dir) {
        ("K2", 1) => "내선순환",
        ("K2", _) => "외선순환",
        _ => route.stops.last().map_or("", |s| s.name.as_str()),
    }
}

// Station indices run in route order in both directions. A folded strip
// preserves every intermediate stop without inventing a loop on radial routes.
pub(super) fn station_point(route: &Route, i: usize) -> (f32, f32) {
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

pub(super) fn cab_windows(m: &mut Mesh) {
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

pub(super) fn cab_hardware(m: &mut Mesh, code: &str, number: &str, route: &Route) {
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
pub(super) fn lever_arm(notch: i32) -> Vec3 {
    let (sin, cos) = (notch.clamp(-9, 5) as f32 * 0.069).sin_cos();
    v(0., 0.119 * cos, 0.119 * sin)
}
