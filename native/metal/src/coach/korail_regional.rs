//! 321×17, 361×04 and 371×12. See docs/photo-audit/korail-side-regional.md.
//! Dimensions of film and glazing are visual estimates, not shop drawings.
use super::livery::{self, INOX, VINYL};
use super::{BLACK, GLOSS, LIGHT, Mesh, Plane, STEEL, WHITE, door_centres, side_glass, surround};

const RED: u32 = VINYL | 0xec4536;
const BLUE: u32 = VINYL | 0x183880;
const GYEONGCHUN: u32 = VINYL | 0x3267bd;
const GYEONGGANG: u32 = VINYL | 0x224ca0;
const WAIST: f32 = 1.688;
const BAND_HEIGHT: f32 = 0.11;

pub(super) fn window(code: &str) -> Option<(f32, f32)> {
    match code {
        "Kc" => Some((1.734, 0.916)),
        "Kf" => Some((1.80, 0.916)),
        "Kh" => Some((1.82, 0.916)),
        _ => None,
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
    // The door pocket stays solid. Shift the short light towards the gangway.
    let bounds = [x - span * 0.5, x + span * 0.5, 1.93, 2.94];
    let x = x + x.signum() * 0.21;
    let width = if code == "Kc" { 0.79 } else { 0.86 };
    for (plane, color) in [(p, skin), (inner, lining)] {
        surround(m, plane, x, 2.427, width, 0.916, 0., bounds, color);
    }
    side_glass(m, p, x, 2.427, width, 0.916);
}

// Wall segments are already clipped to the jambs by sides(). Never run a
// corrugation over a moving leaf or across an open doorway.
pub(super) fn belt(m: &mut Mesh, p: Plane, code: &str, band: u32, x: f32, width: f32) {
    if code == "Kf" {
        p.rect(m, x, WAIST, 0.004, width, BAND_HEIGHT, VINYL | band);
        return;
    }
    for y in [1.265, 1.463, 1.661] {
        p.rect(m, x, y, 0.004, width, 0.022, STEEL);
        p.rect(m, x, y + 0.01, 0.006, width, 0.009, INOX | 0xd3d7d9);
    }
}

pub(super) fn leaf(m: &mut Mesh, door: Plane, t: f32, _z: f32, code: &str) {
    if code == "Kf" {
        door.rect(m, 0., WAIST, 0.004, 0.63, BAND_HEIGHT, GYEONGCHUN);
        return;
    }
    // Leave the outer margin bare. The two colours meet just below the
    // glazing; both parts translate with the same leaf, not with the shell.
    let (upper, lower) = if code == "Kc" {
        (RED, BLUE)
    } else {
        (GYEONGGANG, GYEONGGANG)
    };
    let (w, h, y) = livery::window(code);
    let split = 1.817;
    let inset = 0.045;
    let centre = -t * inset * 0.5;
    let width = 0.65 - inset;
    surround(
        m,
        door,
        0.,
        y,
        w,
        h,
        0.004,
        [centre - width * 0.5, centre + width * 0.5, split, 3.2],
        upper,
    );
    door.rect(
        m,
        centre,
        (1.18 + split) * 0.5,
        0.004,
        width,
        split - 1.18,
        lower,
    );
}

// Sangbong 00:17.4: three curved ribbons fan out above the first light.
// Measure towards the cab from the window centre, mirrored on the other side.
// Only paint the fixed panel: the moving leaves are shared with trailers.
fn waves(m: &mut Mesh, p: Plane, s: f32, first: f32) {
    for (start, end, width) in [(0.02, 1.29, 0.29), (0.43, 1.87, 0.34), (1.05, 2.42, 0.36)] {
        // Split exactly at the top of the gasket, otherwise a diagonal
        // triangle of film projects onto the transparent pane.
        for (top, bottom, left, steps) in [(3.156, 2.92, 0., 8), (2.92, 1.636, 0.95, 24)] {
            let edge = |i: usize| {
                let y = top - (top - bottom) * i as f32 / steps as f32;
                let x = start + (end - start) * ((3.156 - y) / 1.52).sqrt();
                let point = |u: f32| p.at(s * (first + u.clamp(left, 1.68)), y, 0.007);
                (point(x), point(x + width))
            };
            for i in 0..steps {
                let (a, b) = edge(i);
                let (c, d) = edge(i + 1);
                if a != b || c != d {
                    if s > 0. {
                        m.quad(a, c, d, b, GYEONGCHUN);
                    } else {
                        m.quad(a, b, d, c, GYEONGCHUN);
                    }
                }
            }
        }
    }
    for (x, y, radius) in [
        (0.18, 1.843, 0.026),
        (0.33, 1.79, 0.04),
        (0.56, 1.84, 0.063),
    ] {
        p.disc(m, s * (first + x), y, 0.008, radius, GYEONGCHUN, 10);
    }
}

pub(super) fn markings(m: &mut Mesh, p: Plane, s: f32, cab: bool, code: &str) {
    let doors = door_centres(code);
    let first = -(doors[0] + doors[1]) * 0.5;
    let front = if cab { -9.18 } else { -9.773 };
    let length = 9.773 - front;
    let centre = -s * (9.773 + front) * 0.5;
    if code == "Kf" {
        p.rect(m, centre, 3.243, 0.009, length, 0.136, GYEONGCHUN);
        if cab {
            waves(m, p, s, first);
        }
    } else {
        let film = if code == "Kc" { RED } else { GYEONGGANG };
        for &z in doors {
            p.rect(m, -s * z, 3.259, 0.009, 1.21, 0.118, film);
        }
    }
    let x = s * first;
    p.text(m, x - 0.186, 1.449, 0.011, 0.154, "KORAIL", 0x234587);
    p.text(m, x + 0.385, 1.465, 0.011, 0.081, "코레일", BLACK);
    p.plate(m, x, 3.067, 0.011, 0.64, 0.197, 0.036, BLACK);
    p.plate(m, x, 3.067, 0.013, 0.592, 0.156, 0.024, GLOSS | 0x222e30);
    // Cheongnyangni 00:04 and Sangbong 00:17.25. Reproduce only the light
    // behind the diffuser: these meshes are reused across destinations.
    let (core, edge) = match code {
        "Kc" => (0xffdb38, 0x985923),
        "Kf" => (0x9eb298, 0x4c6254),
        _ => return,
    };
    for offset in [-0.091, 0.091] {
        let point = |dx, dy| p.at(x + offset + dx, 3.067 + dy, 0.015);
        for row in 0..6 {
            let y = (row as f32 - 2.5) * 0.018 - 0.007;
            let tint = if row == 0 || row == 5 { edge } else { core };
            for (a, b, left, right) in [(-0.074, 0., edge, tint), (0., 0.074, tint, edge)] {
                m.tinted_quad(
                    [
                        point(a, y),
                        point(b, y),
                        point(b, y + 0.014),
                        point(a, y + 0.014),
                    ],
                    [left, right, right, left].map(|c| LIGHT | c),
                );
            }
        }
    }
}

pub(super) fn numbers(m: &mut Mesh, p: Plane, s: f32, cab: bool, number: &str, code: &str) {
    let doors = door_centres(code);
    let digit = match number.as_bytes().get(3) {
        Some(b'9') if code == "Kh" => 4,
        Some(b'9') => 8,
        Some(d @ b'0'..=b'6') => d - b'0' + 1,
        _ => return,
    };
    // Driver's end: position at the crew door, serial on the passenger side.
    let door = -s * doors[0];
    let x = door - s * 1.023;
    if code == "Kf" {
        p.rect(m, x, 2.995, 0.012, 0.496, 0.144, GYEONGCHUN);
        p.rect(m, x, 2.995, 0.014, 0.476, 0.124, WHITE);
    }
    p.text(m, x, 2.995, 0.016, 0.084, number, BLACK);
    let pos = door + s * if cab { 0.885 } else { 0.94 };
    p.rect(m, pos, 2.966, 0.018, 0.164, 0.232, STEEL);
    p.rect(m, pos, 2.966, 0.020, 0.149, 0.217, WHITE);
    p.text(m, pos, 2.966, 0.022, 0.159, &digit.to_string(), 0x203354);
}
