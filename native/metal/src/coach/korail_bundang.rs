//! 351x17 in passenger service and the Dawonsys 391x17. See
//! docs/photo-audit/korail-side-bundang.md for the reference frames.
use super::livery::{INOX, VINYL};
use super::{
    BLACK, GLOSS, METAL, Mesh, Plane, SIDES, TRIM, WHITE, door_centres, side_glass, surround,
};

const GRAPHITE: u32 = VINYL | 0x555864;
const LIME: u32 = VINYL | 0x94d52f;
const YELLOW: u32 = VINYL | 0xffdb20;
const BLUE: u32 = VINYL | 0x184ab6;
const STAINLESS: u32 = INOX | 0xb9bec0;

pub(super) fn door_window(code: &str) -> (f32, f32, f32) {
    if code == "Kd" {
        (0.434, 0.804, 2.444)
    } else {
        (0.374, 0.958, 2.426)
    }
}

// Paint belongs to the moving leaf. Cut exactly the same hole as the
// interior reveal; the two sides of the glazing share door_window().
pub(super) fn leaf(m: &mut Mesh, door: Plane, _t: f32, _z: f32, code: &str) {
    let (w, h, y) = door_window(code);
    let (bottom, paint) = if code == "Kd" {
        door.rect(m, 0., 1.48, 0.004, 0.63, 0.64, BLUE);
        (1.8, YELLOW)
    } else {
        door.rect(m, 0., 1.37, 0.004, 0.63, 0.42, STAINLESS);
        door.rect(m, 0., 1.66, 0.004, 0.63, 0.16, GRAPHITE);
        (1.74, LIME)
    };
    surround(
        m,
        door,
        0.,
        y,
        w,
        h,
        0.004,
        [-0.315, 0.315, bottom, 3.2],
        paint,
    );
}

// Fixed panels stop at the jamb, including the flutes.
pub(super) fn belt(m: &mut Mesh, p: Plane, code: &str, _band: u32, x: f32, width: f32) {
    if code == "Kd" {
        for y in [1.166, 1.44, 1.668, 1.897] {
            p.block(m, x, y, 0.005, width, 0.023, 0.014, STAINLESS);
        }
    } else {
        p.rect(m, x, 1.755, 0.003, width, 0.35, GRAPHITE);
        p.rect(m, x, 2.98, 0.003, width, 0.08, GRAPHITE);
        p.rect(m, x, 3.11, 0.003, width, 0.18, VINYL | 0x46546d);
    }
}

fn light(
    m: &mut Mesh,
    p: Plane,
    inner: Plane,
    x: f32,
    bounds: [f32; 4],
    width: f32,
    skin: u32,
    lining: u32,
    code: &str,
) {
    let face = if code == "Kd" { skin } else { GRAPHITE };
    for (plane, color) in [(p, face), (inner, lining)] {
        surround(m, plane, x, 2.427, width, 0.916, 0., bounds, color);
    }
    side_glass(m, p, x, 2.427, width, 0.916);
    if code == "Kd" {
        // Top vent sash, not a reflection in the lower fixed pane.
        p.block(m, x, 2.674, -0.027, width, 0.036, 0.072, TRIM);
        p.rect(m, x, 2.674, 0.011, width, 0.017, STAINLESS);
    } else {
        for sign in SIDES {
            p.rect(
                m,
                x + sign * (width / 2. + 0.019),
                2.427,
                0.016,
                0.026,
                0.772,
                METAL,
            );
            p.rect(
                m,
                x,
                2.427 + sign * 0.477,
                0.016,
                width - 0.144,
                0.026,
                METAL,
            );
        }
    }
}

pub(super) fn bay(
    m: &mut Mesh,
    p: Plane,
    inner: Plane,
    x: f32,
    span: f32,
    skin: u32,
    lining: u32,
    code: &str,
) {
    let half = span / 2.;
    if code == "Kd" {
        // Two separate frames with a steel post between them.
        for sign in SIDES {
            let edge = x + sign * half;
            let bounds = [x.min(edge), x.max(edge), 1.93, 2.94];
            light(
                m,
                p,
                inner,
                x + sign * 0.514,
                bounds,
                0.884,
                skin,
                lining,
                code,
            );
        }
    } else {
        light(
            m,
            p,
            inner,
            x,
            [x - half, x + half, 1.93, 2.94],
            2.014,
            skin,
            lining,
            code,
        );
    }
}

pub(super) fn end_window(
    m: &mut Mesh,
    p: Plane,
    inner: Plane,
    x: f32,
    span: f32,
    skin: u32,
    lining: u32,
    code: &str,
) {
    // Shift away from the last door's pocket, towards the gangway.
    let bounds = [x - span / 2., x + span / 2., 1.93, 2.94];
    let width = if code == "Kd" { 0.824 } else { 0.932 };
    light(
        m,
        p,
        inner,
        x + x.signum() * 0.16,
        bounds,
        width,
        skin,
        lining,
        code,
    );
}

pub(super) fn markings(m: &mut Mesh, p: Plane, s: f32, cab: bool, code: &str) {
    let doors = door_centres(code);
    for &z in doors {
        let x = -s * z;
        if code == "Ki" {
            for sign in SIDES {
                p.rect(m, x + sign * 0.7625, 2.435, 0.003, 0.225, 1.01, GRAPHITE);
            }
        } else {
            p.rect(m, x, 3.256, 0.003, 1.3, 0.112, YELLOW);
        }
    }
    if code == "Ki" {
        let start = if cab { -9.18 } else { -9.773 };
        let length = 9.773 - start;
        p.rect(
            m,
            -s * (start + length / 2.),
            3.259,
            0.004,
            length,
            0.118,
            VINYL | 0x46546d,
        );
        if cab {
            p.rect(m, s * 8.5675, 2.435, 0.003, 1.225, 1.01, GRAPHITE);
        }
        // Daegok 00:27–31: display over the right window, grille and
        // separate vertical lenses over the middle window. The green flash
        // at Jeongwang stays fixed in the image as the train passes.
        let x = (doors[2] + doors[3]) / 2.;
        p.plate(m, x, 3.116, 0.009, 0.617, 0.204, 0.033, TRIM);
        p.rect(m, x, 3.116, 0.012, 0.551, 0.153, GLOSS | BLACK);
        p.rect(m, -0.27, 3.117, 0.012, 0.29, 0.18, METAL);
        for row in -2..=2 {
            p.rect(
                m,
                -0.27,
                3.117 + row as f32 * 0.032,
                0.014,
                0.265,
                0.012,
                TRIM,
            );
        }
        p.block(m, 0.235, 3.117, 0.022, 0.091, 0.298, 0.046, METAL);
        for (y, lens) in [(3.209, 0xd5d5be), (3.117, 0x953631), (3.025, 0x93402b)] {
            p.disc(m, 0.235, y, 0.046, 0.032, GLOSS | lens, 10);
        }
    } else {
        // Dujeong 00:22–25: the intermediate car's mark is under the
        // viewer's right end light, not under the central window pair.
        let first_bay = -s * (doors[0] + doors[1]) / 2.;
        let logo = if cab { first_bay } else { 9.024 };
        p.text(m, logo, 1.335, 0.015, 0.174, "KORAIL", 0x164598);
        for end in SIDES {
            let x = end * first_bay;
            p.plate(m, x, 3.078, 0.008, 0.91, 0.191, 0.028, TRIM);
            p.rect(m, x, 3.078, 0.011, 0.856, 0.149, BLACK);
        }
    }
}

/// Car label (호차) on the side plates, from the fourth digit. Both sets
/// count from the zero end: Bundang 1 (351017) to 6 (351917), with 351417 = 5;
/// Seohae 1 (391017) to 4 (391917).
pub(super) fn car_label(code: &str, place: u8) -> Option<u8> {
    match (code, place) {
        ("Kd", 9) => Some(6),
        ("Kd", 0..=4) => Some(place + 1),
        ("Ki", 9) => Some(4),
        ("Ki", 0..=2) => Some(place + 1),
        _ => None,
    }
}

pub(super) fn numbers(m: &mut Mesh, p: Plane, s: f32, cab: bool, number: &str, code: &str) {
    // Side plates, not platform door positions: 351917 carries 6 and
    // 391017 carries 1 (https://youtu.be/CqVY8sTqmkI?t=26 and
    // https://youtu.be/UHSn_NMgGgQ?t=32).
    let Some(car) = car_label(code, number.as_bytes()[3] - b'0') else {
        return;
    };
    let digit = car.to_string();
    let ink = if code == "Kd" { BLACK } else { 0x628c36 };
    for end in SIDES {
        let offset = if cab && end < 0. && code == "Kd" {
            7.9
        } else {
            7.956
        };
        let x = -s * end * offset;
        p.rect(m, x, 2.702, 0.009, 0.233, 0.237, WHITE);
        p.text(m, x, 2.702, 0.012, 0.169, &digit, ink);
        if code == "Ki" {
            let plate = -s * end * 6.074;
            p.rect(m, plate, 2.783, 0.009, 0.603, 0.175, WHITE);
            p.text(m, plate, 2.783, 0.012, 0.108, number, ink);
        }
    }
    let x = s * 4.72;
    if code == "Kd" {
        p.rect(m, x + s * 0.98, 3.076, 0.01, 0.667, 0.154, WHITE);
        p.text(m, x + s * 0.98, 3.076, 0.013, 0.105, number, BLACK);
        p.text(m, 0., 1.31, 0.014, 0.098, number, TRIM);
    } else {
        p.text(m, x, 1.373, 0.012, 0.111, number, TRIM);
    }
}
