use super::{GLOSS, LIGHT, METAL, Mesh, Plane, SIDES, STEEL, TRIM, Vec3, WHITE, tube, v};

// Aisle half-width, vinyl, outer border and the matching ceiling inlay.
fn finishes(code: &str) -> (f32, u32, u32, u32) {
    match code {
        c if c.starts_with("K1") => (0.582, 0x7e8d9c, 0x91a0a9, 0x2d537a),
        "K2" | "K2S" => (0.548, 0x81aa98, 0xa5a9a8, 0x508c60),
        "K2D" => (0.562, 0xc4c4bf, 0x878c91, 0x368451),
        "K3" => (0.562, 0xc1c6c8, 0x909798, 0xea762f),
        "K4" => (0.562, 0x83b9f3, 0x9ba0a2, 0x328ccd),
        "K6" => (0.805, 0x8698a2, 0x68767d, 0xa5714c),
        "K7" => (0.805, 0x8698a2, 0x68767d, 0x708444),
        "K8" => (0.805, 0x8698a2, 0x68767d, 0xba4560),
        "K9" | "K9X" => (0.548, 0x80817e, 0x757673, 0xa99865),
        "Ka" => (0.718, 0x77a9c6, 0xb8bcbc, 0x5094a9),
        "Kb" => (0.626, 0x909d9d, 0x757f84, 0x6c8582),
        "Kc" => (0.52, 0x405176, 0xb4b7b2, 0x616776),
        "Kd" => (0.473, 0xa9aeae, 0x8b929b, 0xd5ac22),
        "Kf" => (0.52, 0xa4aba6, 0x737978, 0x849b8f),
        "Kg" => (0.719, 0x32679f, 0x316198, 0x464a50),
        "Kh" => (0.52, 0xc0b6a8, 0x5d5b63, 0x9ba09d),
        "Ki" => (0.551, 0xcccac8, 0x8c8f94, 0x469b7b),
        "Ko" => (0.851, 0x989599, 0x454346, 0xb42c78),
        _ => (0.56, 0xaaaead, 0x828b92, 0x707e88),
    }
}

pub(super) fn saloon(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    let passenger_front = cab && super::open_front(code);
    let front = if cab && !passenger_front {
        -7.96
    } else {
        -9.66
    };
    let rear = 9.66;
    let mid = (front + rear) * 0.5;
    let len = rear - front;
    let (width, aisle, border, stripe) = finishes(code);
    let floor = Plane::new(v(0., 1.15, mid), Vec3::X, -Vec3::Z);
    floor.rect(m, 0., 0., 0., width * 2., len, GLOSS | aisle);
    // Slightly duller and warmer than the surrounding vinyl.
    let weld = border - ((border & 0xf8f8f8) >> 3) + 0x030200;
    let jamb = if code == "Ko" { 0.875 } else { 0.82 };
    for s in SIDES {
        let x = s * (1.48 + width) * 0.5;
        floor.rect(m, x, 0., 0., 1.48 - width, len, GLOSS | border);
        floor.rect(m, s * width, 0., 0.002, 0.004, len, weld);
        let wall = Plane::new(v(s * 1.48, 1.15, 0.), s * Vec3::Z, Vec3::Y);
        let mut start = front + 0.006;
        for bay in 0..=doors.len() {
            let end = doors.get(bay).map_or(rear - 0.006, |z| z - jamb);
            if end > start {
                skirting(m, wall, s * (start + end) * 0.5, end - start, border, weld);
            }
            start = end + 2. * jamb;
        }
        for &z in doors {
            for edge in SIDES {
                floor.rect(
                    m,
                    x,
                    mid - z + edge * 0.72,
                    0.002,
                    1.48 - width,
                    0.004,
                    weld,
                );
            }
        }
    }

    let ceiling = Plane::new(v(0., 3.30, mid), Vec3::X, Vec3::Z);
    ceiling.rect(m, 0., 0., 0., 2.96, len, WHITE);
    let steel = matches!(code, "K6" | "K7" | "K8");
    let paired = matches!(code, "K2" | "K2S");
    let bays = match code {
        "K9" | "K9X" => 13,
        _ if steel => 12,
        _ => 10,
    };
    let pitch = len / bays as f32;
    let lamp = if code == "Ko" { 0.949 } else { 0.565 };
    for s in SIDES {
        ceiling.block(m, s * 0.409, 0., 0.012, 0.046, len, 0.024, stripe);
        ceiling.rect(m, s * 0.391, 0., 0.025, 0.009, len, TRIM);
        ceiling.block(m, s * lamp, 0., 0.012, 0.19, len, 0.024, 0xc4c7c5);
        ceiling.rect(m, s * lamp, 0., 0.025, 0.16, len, STEEL);
        for edge in SIDES {
            ceiling.block(
                m,
                s * lamp + edge * 0.083,
                0.,
                0.035,
                0.014,
                len,
                0.022,
                0xdcdedc,
            );
        }

        // Inclined outer panels return into the side lining above the racks.
        let inner = v(s * 1.16, 3.30, front);
        let outer = v(s * 1.48, 3.13, front);
        let span = Vec3::Z * len;
        m.quad(inner, outer, outer + span, inner + span, 0xdedfd9);
    }
    for i in 0..bays {
        let z = (i as f32 + 0.5) * pitch - len * 0.5;
        if i > 0 {
            ceiling.rect(m, 0., z - pitch * 0.5, 0.003, 2.32, 0.014, METAL);
        }
        for s in SIDES {
            let x = s * lamp;
            if paired {
                let half = pitch * 0.5 - 0.047;
                for edge in SIDES {
                    let at = |dz| ceiling.at(x + edge * 0.034, z + dz, 0.045);
                    tube(m, at(-half), at(half), 0.016, LIGHT | 0xfffcf2, 8);
                    ceiling.block(
                        m,
                        x,
                        z + edge * (half + 0.015),
                        0.044,
                        0.14,
                        0.034,
                        0.04,
                        0xc5c7c3,
                    );
                }
            } else {
                let gap = if steel || bays == 13 { 0.195 } else { 0.048 };
                ceiling.rect(m, x, z, 0.034, 0.14, pitch - gap, LIGHT | 0xf7fbff);
            }
        }
    }

    // Return-air panels have their own spacing independent of the lamp runs.
    let pitch = len / 12.;
    let vent = pitch
        * match code {
            "K2D" | "K3" | "K4" => 0.19,
            _ if steel => 0.39,
            _ => 0.91,
        };
    ceiling.rect(m, 0., 0., 0.005, 0.69, len, STEEL);
    for i in 0..12 {
        let z = (i as f32 + 0.5) * pitch - len * 0.5;
        ceiling.block(m, 0., z, 0.019, 0.68, pitch - 0.01, 0.038, 0xd5d6d1);
        ceiling.rect(m, 0., z, 0.039, 0.35, vent + 0.026, METAL);
        ceiling.rect(m, 0., z, 0.041, 0.32, vent, TRIM);
        for j in -6..=6 {
            ceiling.block(
                m,
                j as f32 * 0.024,
                z,
                0.048,
                0.01,
                vent - 0.01,
                0.014,
                METAL,
            );
        }
        if i % 3 == 1 {
            tube(
                m,
                ceiling.at(0.25, z, 0.038),
                ceiling.at(0.25, z, 0.066),
                0.056,
                WHITE,
                12,
            );
            ceiling.disc(m, 0.25, z, 0.067, 0.042, METAL, 12);
        }
    }

    if passenger_front {
        let end = Plane::new(v(0., 0., front), Vec3::X, Vec3::Y);
        end.block(m, 0., 1.54, 0.08, 2.96, 0.78, 0.16, WHITE);
        end.block(m, 0., 1.94, 0.10, 2.96, 0.055, 0.22, TRIM);
        end.block(m, 0., 3.16, 0.05, 2.96, 0.3, 0.10, WHITE);
        for s in SIDES {
            end.block(m, s * 1.35, 2.49, 0.04, 0.28, 1.08, 0.08, TRIM);
            end.block(m, s * 0.44, 1.54, 0.17, 0.018, 0.78, 0.025, STEEL);
        }
        tube(
            m,
            v(-1.42, 1.89, front + 0.33),
            v(1.42, 1.89, front + 0.33),
            0.026,
            METAL,
            12,
        );
    } else {
        partition(m, front, 1., cab, steel || code == "Ka");
    }
    partition(m, rear, -1., false, steel || code == "Ka");
}

fn skirting(m: &mut Mesh, wall: Plane, x: f32, len: f32, border: u32, weld: u32) {
    // Matte rubber with a rubbed top lip and a 3 mm reveal against the lining.
    wall.block(m, x, 0.0435, 0.005, len, 0.087, 0.01, 0x626663);
    wall.rect(m, x, 0.085, 0.011, len, 0.004, 0x777973);
    wall.rect(m, x, 0.0885, 0.002, len, 0.003, 0x393c39);

    // A narrow trace of dust where a mop misses the return at each end.
    let reach = (len * 0.4).min(0.115);
    for side in SIDES {
        let at = |along, depth| wall.at(x + side * (len * 0.5 - along), 0.001, depth);
        let mut points = [
            at(0., 0.01),
            at(reach, 0.01),
            at(reach, 0.012),
            at(0., 0.032),
        ];
        if side < 0. {
            points.swap(1, 3);
        }
        m.tinted_quad(points, [weld, border, border, border].map(|c| GLOSS | c));
    }
}

fn partition(m: &mut Mesh, z: f32, inward: f32, cab: bool, steel: bool) {
    let wall = Plane::new(v(0., 1.15, z + inward * 0.002), Vec3::X * inward, Vec3::Y);
    wall.rect(m, 0., 1.075, 0., 2.96, 2.15, 0xe0e1dc);
    wall.rect(m, 0., 0.052, 0.004, 2.96, 0.104, STEEL);
    let x = if cab { 0.473 } else { 0. };
    wall.block(m, x, 2.054, 0.023, 0.97, 0.108, 0.046, WHITE);
    let label = if cab {
        "운전실"
    } else if steel {
        "통로문"
    } else {
        "자동문"
    };
    wall.text(m, x, 2.05, 0.048, 0.052, label, TRIM);
    for s in SIDES {
        wall.block(m, x + s * 0.465, 1., 0.024, 0.036, 2., 0.048, METAL);
        if cab && s > 0. {
            continue;
        }
        let x = s * 0.99;
        wall.block(m, x, 0.71, 0.008, 0.49, 0.37, 0.016, METAL);
        wall.rect(m, x, 0.71, 0.017, 0.465, 0.345, WHITE);
        wall.block(m, x, 0.85, 0.023, 0.075, 0.014, 0.012, STEEL);
        wall.rect(m, s * 1.36, 1.12, 0.003, 0.009, 2.01, METAL);

        // Hinged equipment cupboard with a vented top and priority-seat sign.
        wall.block(m, x, 1.39, 0.009, 0.55, 0.61, 0.018, METAL);
        wall.rect(m, x, 1.39, 0.019, 0.526, 0.59, WHITE);
        for j in 0..5 {
            wall.rect(m, x, 1.58 + j as f32 * 0.016, 0.021, 0.39, 0.007, STEEL);
        }
        wall.rect(m, x, 1.24, 0.021, 0.52, 0.098, TRIM);
        wall.text(m, x, 1.24, 0.023, 0.047, "교통약자석", WHITE);
        wall.disc(m, x - s * 0.21, 1.42, 0.021, 0.017, STEEL, 8);
    }
    emergency_panel(m, wall, if cab { -0.29 } else { 0.6 });
    wall.block(m, x, 1., 0.009, 0.92, 2., 0.018, STEEL);
    wall.rect(m, x, 1., 0.021, 0.85, 1.95, TRIM);
    wall.block(m, x, 0.009, 0.063, 0.92, 0.018, 0.126, METAL);
    if steel || cab {
        wall.rect(m, x, 1., 0.024, 0.816, 1.911, 0xc8cbca);
        wall.rect(m, x, 0.145, 0.027, 0.816, 0.19, METAL);
        if cab {
            wall.rect(m, x, 1.4, 0.029, 0.46, 0.116, WHITE);
            wall.text(m, x, 1.4, 0.032, 0.046, "관계자 외 출입금지", 0x923732);
        } else {
            wall.plate(m, x, 1.28, 0.028, 0.535, 0.891, 0.078, TRIM);
            wall.plate(m, x, 1.28, 0.032, 0.472, 0.826, 0.05, GLOSS | 0x374e57);
        }
        for y in [0.76, 1.12] {
            wall.block(m, x - 0.32, y, 0.055, 0.03, 0.03, 0.062, STEEL);
        }
        wall.block(m, x - 0.32, 0.94, 0.086, 0.026, 0.39, 0.026, METAL);
    } else {
        wall.plate(m, 0., 1., 0.026, 0.79, 1.88, 0.03, GLOSS | 0x587579);
        wall.rect(m, 0., 1., 0.028, 0.026, 1.88, TRIM);
        wall.rect(m, 0., 0.689, 0.03, 0.79, 0.094, 0x9fafa9);
        wall.rect(m, 0., 1.182, 0.03, 0.79, 0.028, 0xcbd3ce);
        wall.block(m, 0.407, 1., 0.042, 0.085, 0.16, 0.048, METAL);
        wall.disc(m, 0.407, 1., 0.069, 0.024, 0x459d77, 10);
    }
}

fn emergency_panel(m: &mut Mesh, wall: Plane, x: f32) {
    wall.block(m, x, 1.255, 0.022, 0.154, 0.226, 0.044, STEEL);
    wall.rect(m, x, 1.255, 0.045, 0.144, 0.216, 0xcacdc9);
    for j in 0..4 {
        wall.rect(m, x, 1.283 + j as f32 * 0.014, 0.047, 0.094, 0.006, TRIM);
    }
    wall.disc(m, x, 1.21, 0.048, 0.038, TRIM, 12);
    wall.disc(m, x, 1.21, 0.05, 0.028, 0xc63b30, 12);

    // Wall cradle, cylinder and retaining strap.
    wall.block(m, x, 0.49, 0.026, 0.204, 0.576, 0.052, METAL);
    let at = |y| wall.at(x, y, 0.125);
    tube(m, at(0.245), at(0.64), 0.073, 0xb62125, 12);
    tube(m, at(0.64), at(0.68), 0.036, 0x912125, 10);
    tube(m, at(0.36), at(0.404), 0.076, STEEL, 12);
    wall.block(m, x, 0.69, 0.125, 0.135, 0.033, 0.052, TRIM);
    wall.rect(m, x, 0.52, 0.199, 0.071, 0.107, WHITE);
}
