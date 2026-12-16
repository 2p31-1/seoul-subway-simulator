use super::{GLOSS, Mesh, SIDES, TAU, Vec3, WHITE, tube, v};

const INOX: u32 = GLOSS | 0x818c96;
const COLLAR: u32 = GLOSS | 0x555e69;

fn grip_color(code: &str, side: f32) -> u32 {
    match code {
        "K2" | "K2S" if side < 0. => 0xa22f3b,
        "K2" | "K2S" => 0x32a756,
        "K2D" | "K3" | "K4" => 0x999d99,
        "K5" => 0xececea,
        "K6" => 0xd4d4ce,
        "K7" | "K8" => 0xe5e3d9,
        "K9" | "K9X" => 0xeebe12,
        "Ka" => 0xd7d8cd,
        "Kb" => 0x1e88aa,
        "Kc" => 0x6e2630,
        "Kd" => 0x8a3538,
        "Ke" => 0x285da6,
        "Kf" => 0x1b5b87,
        "Kg" => 0xdadbd6,
        "Kh" => 0xd1d1cf,
        "Ki" => 0xb4d849,
        "Kl" => 0xcad945,
        "Km" => 0xe0dfd3,
        "Kn" => 0xf3efeb,
        "Kp" => 0x283c64,
        _ => 0xc8cdcc,
    }
}

fn tint(color: u32, target: u32, amount: f32) -> u32 {
    let channel = |shift: u32| {
        let a = ((color >> shift) & 255) as f32;
        let b = ((target >> shift) & 255) as f32;
        (a + (b - a) * amount).round() as u32
    };
    (color & 0xff000000) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

// Sweep a diamond section around the grip, sharing the bend sections rather
// than capping each short segment.
fn strap(m: &mut Mesh, rail: Vec3, drop: f32, belt: u32, grip: u32, round: bool, yaw: f32) {
    // Anchor fading to the fitting, independent of mesh generation order.
    let wear = 0.5 + 0.5 * (rail.z * 17.3 + rail.x * 5.1).sin();
    let belt = tint(belt, 0x948878, 0.04 + 0.13 * wear);
    let collar = tint(COLLAR, 0xb8b6ac, 0.09 * wear);
    let top = rail - Vec3::Y * drop;
    let sleeve = Vec3::Z * 0.024;
    tube(m, rail - sleeve, rail + sleeve, 0.029, collar, 6);
    m.box_at((rail + top) * 0.5, v(0.021, drop, 0.032), belt);
    // Transverse stitch line across both broad faces of the folded webbing.
    let thread = tint(belt, 0x39352e, 0.23);
    for side in SIDES {
        let p = top + v(side * 0.011, 0.041, 0.);
        let w = Vec3::Z * (side * 0.014);
        let h = Vec3::Y * 0.001;
        m.quad(p - h - w, p + h - w, p + h + w, p - h + w, thread);
    }
    let across = v(yaw.cos(), 0., yaw.sin());
    let normal = across.cross(Vec3::Y);
    m.cuboid(
        top + Vec3::Y * 0.008,
        across,
        Vec3::Y,
        normal,
        v(0.042, 0.035, 0.034),
        grip,
    );
    let depth = normal * 0.014;
    let mut path = [
        (0., 0.),
        (0.022, -0.011),
        (0.059, -0.075),
        (0.061, -0.096),
        (0.045, -0.109),
        (-0.045, -0.109),
        (-0.061, -0.096),
        (-0.059, -0.075),
        (-0.022, -0.011),
    ];
    if round {
        for (i, point) in path.iter_mut().enumerate() {
            let (s, c) = (TAU * i as f32 / 9.).sin_cos();
            *point = (0.065 * s, 0.065 * (c - 1.));
        }
    }
    let points = path.map(|(x, y)| top + across * x + Vec3::Y * y);
    let sections: [_; 9] = std::array::from_fn(|i| {
        let p = points[i];
        let tangent = (p - points[(i + 8) % 9]).normalize() + (points[(i + 1) % 9] - p).normalize();
        let radial = depth.cross(tangent.normalize());
        [p + radial, p + depth, p - radial, p - depth]
    });
    // Both profiles put the palm between sections 4 and 5. Fade the rub
    // into the bends, but keep the polished finish on the contact span.
    let rubbed = tint(grip, 0xb3a998, 0.08 + 0.12 * wear);
    for i in 0..9 {
        let a = sections[i];
        let b = sections[(i + 1) % 9];
        let finish = if i == 4 { GLOSS } else { 0 };
        let start = finish | if matches!(i, 4 | 5) { rubbed } else { grip };
        let end = finish | if matches!(i, 3 | 4) { rubbed } else { grip };
        for j in 0..4 {
            let k = (j + 1) % 4;
            m.tinted_quad([a[j], a[k], b[k], b[j]], [start, start, end, end]);
        }
    }
}

// The upright rolls toward the aisle above the seat partition. Share rings
// through the bend; the foot and overhead sockets cover the ends.
fn upright(m: &mut Mesh, foot: Vec3, head: Vec3, rotem: bool) {
    let shoulder = v(foot.x, 2.58, foot.z);
    let rise = head - shoulder;
    let path = [
        foot,
        shoulder - Vec3::Y * 0.08,
        shoulder + rise * 0.05 - Vec3::Y * 0.02,
        shoulder + rise * 0.20,
        head,
    ];
    let rings = path.map(|center| {
        std::array::from_fn::<_, 8, _>(|i| {
            let (s, c) = (TAU * i as f32 / 8.).sin_cos();
            center + v(c, 0., s) * 0.021
        })
    });
    for (segment, pair) in rings.windows(2).enumerate() {
        for i in 0..8 {
            // A narrow bright reflection keeps the steel legible against white panels.
            let finish = match i {
                _ if rotem && segment == 0 => 0xe6bb36,
                0 | 4 => GLOSS | 0xdce3e6,
                2 | 6 => COLLAR,
                _ => INOX,
            };
            let j = (i + 1) % 8;
            m.quad(pair[0][i], pair[1][i], pair[1][j], pair[0][j], finish);
        }
    }
}

pub(super) fn handholds(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    if matches!(code, "Ko" | "KeX") {
        return;
    }
    let front = if cab { -7.90 } else { -9.60 };
    let back = 9.60;
    let compact = matches!(code, "K5" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp");
    let nine = matches!(code, "K9" | "K9X");
    let steel = matches!(code, "K6" | "K7" | "K8");
    let rotem = matches!(code, "K2" | "K2S");
    let x = match code {
        "Ke" => 0.696,
        _ if compact => 0.55,
        _ => 0.726,
    };
    let height = if compact { 3.04 } else { 3.06 };
    for side in SIDES {
        let rail = |z| v(side * x, height, z);
        let grip = grip_color(code, side);
        let belt = match code {
            "Kb" | "Kc" | "Ki" | "K9" | "K9X" => grip,
            "Ke" => 0x92979a,
            _ if compact || rotem => 0xe2daca,
            _ => 0xbfc1bc,
        };
        tube(m, rail(front), rail(back), 0.020, INOX, 8);
        let hanger = |m: &mut Mesh, z| {
            let offset = if steel || code == "Ke" { 0. } else { 0.16 };
            let cap = v(side * (x + offset), 3.30, z);
            if nine || rotem || matches!(code, "Kc" | "Ki") {
                tube(m, rail(z), cap, 0.026, WHITE, 6);
            } else {
                tube(m, rail(z), cap, 0.015, INOX, 6);
            }
        };
        hanger(m, front);
        hanger(m, back);

        // Keep the entire door aperture clear, including the belt rows.
        for bay in 0..=doors.len() {
            let start = if bay == 0 {
                front
            } else {
                doors[bay - 1] + 0.84
            };
            let end = doors.get(bay).map_or(back, |z| z - 0.84);
            let span = end - start;
            let outer = bay == 0 || bay == doors.len();
            if span <= 0.40 {
                continue;
            }
            for z in [start, end] {
                if z == front || z == back {
                    continue;
                }
                let foot = v(side * 0.925, 1.86, z);
                tube(m, v(side * 1.48, 1.86, z), foot, 0.016, INOX, 6);
                m.box_at(foot + Vec3::Y * 0.010, v(0.049, 0.050, 0.049), COLLAR);
                upright(m, foot, rail(z), rotem);
                tube(m, rail(z - 0.036), rail(z + 0.036), 0.034, COLLAR, 6);
                hanger(m, z);
                if steel && side > 0. {
                    tube(m, v(-x, height, z), rail(z), 0.014, INOX, 6);
                }
            }
            let mid = (start + end) * 0.5;
            if span > 4. || (nine && !outer) {
                hanger(m, mid);
                if nine || code == "Kk" {
                    let pole = if nine { side * 0.89 } else { 0. };
                    let bend = v(pole, 2.70, mid);
                    tube(m, bend, rail(mid), 0.017, INOX, 6);
                    if nine || side > 0. {
                        tube(m, v(pole, 1.15, mid), bend, 0.017, INOX, 6);
                    }
                }
            }
            let count = match code {
                "Kj" | "Kk" => 0,
                "Kb" if outer => 0,
                "Kb" => 8,
                _ if nine && outer => 2,
                // Leave a gap for the mid-span support on long benches.
                _ if span > 4. => 2 * (span / 1.12) as usize,
                _ => (span / if compact { 0.56 } else { 0.50 }) as usize,
            };
            for i in 0..count {
                let z = start + span * (i as f32 + 0.5) / count as f32;
                // Stagger the low grips across the aisle and reverse at each door.
                let low = (i + bay + usize::from(side > 0.)) % 2 == 1;
                let drop = match code {
                    "Kb" if i == 0 || i == count - 1 => 0.261,
                    "Ke" if !low => 0.127,
                    "Ke" => 0.195,
                    _ if outer && !compact && low => 0.256,
                    _ if compact && low => 0.214,
                    _ if low => 0.232,
                    _ => 0.151,
                };
                let yaw = side * [0.12, -0.36, 0.26, -0.08][(i + bay) % 4];
                strap(m, rail(z), drop, belt, grip, code == "Ke" && outer, yaw);
            }
        }
    }
}
