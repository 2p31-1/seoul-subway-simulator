//! Body sides, roof and the assembly of one car.
use super::{
    BLACK, FRAC_PI_2, GLOSS, METAL, Mesh, Model, Plane, Route, SIDES, STEEL, TRIM, Vec3,
    accessibility, bogies, door_centres, door_trim, eaves, end_display, gangway, gtx_doors,
    handholds, korail_312, korail_bundang, korail_regional, livery, maglev, nose, passenger_signs,
    racks, saloon, seats, shell_scale, sill, transverse, tube, underfloor, v, vestibule,
};

// Build the skin around the actual clear opening. A solid backing plate
// would hide the cabin even when the pane is drawn in the glass pass.
pub(super) fn surround(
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

pub(super) fn side_glass(m: &mut Mesh, p: Plane, x: f32, y: f32, w: f32, h: f32) {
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

pub(super) fn sides(m: &mut Mesh, f: &Model, code: &str, cab: bool) {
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

pub(super) fn roof(m: &mut Mesh, z0: f32, cab: bool) {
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

pub(super) fn exterior(
    m: &mut Mesh,
    code: &str,
    f: &Model,
    end: Option<(&Route, bool)>,
    powered: bool,
) {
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
