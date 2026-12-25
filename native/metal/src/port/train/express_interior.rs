//! The saloon of the airport express: pairs of high-backed seats on either side
//! of an aisle, those in front of the middle of the car facing one end and those
//! behind it the other.
//
// Read from 61a-51008.jpg to 61a-51018.jpg at https://2427junction.com/ (car 1403
// and the last car of set 03, 1803). The sizes are estimates from these photographs.
// The last car gives about two thirds of its room to luggage. No photograph shows
// that room from the inside, so it is bare here.
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::partition::cab_wall;
use crate::train::printing::SCREEN;
use crate::train::shell::CarSpace;
use crate::train::util::*;
use std::ops::Range;

const WHITE: f64 = rgb(0xe9ebeb);
const GREY: f64 = rgb(0xb9bdc0);
const STEEL: f64 = rgb(0xdadddd);
const NAVY: f64 = rgb(0x1f2c4c);
const COVER: f64 = rgb(0xe8edf1);
const CARPET: f64 = rgb(0x6d6663);
const BRONZE: f64 = rgb(0x7d7060);
const DARK: f64 = rgb(0x1e2226);

/// From the middle of the car to the hips in the first row, and from row to row.
const FIRST: f64 = 0.45;
const PITCH: f64 = 0.95;
pub const ROWS: usize = 6;
/// The middle of the seats of a pair, from the middle of the car.
pub const PLACES: [f64; 2] = [0.6, 1.12];
/// The partitions between the seats and the doorways.
const SCREENS: f64 = 5.93;
/// From the lining to the middle of the car.
const WALL: f64 = 1.443;

/// The wall before the luggage in the last car, which has four rows behind it. They
/// all face the way out. https://2427junction.com/61a-51018.jpg
const LUGGAGE: f64 = 1.86;

/// The rows on either side of the middle of the car that are really there.
pub fn rows(end: f64, last: bool) -> Range<usize> {
    match (last, end > 0.) {
        (false, _) => 0..ROWS,
        (true, true) => 2..ROWS,
        (true, false) => 0..0,
    }
}
/// Hips along the car of a row, which faces the end it is counted towards.
pub fn row(end: f64, k: usize) -> f64 {
    end * (FIRST + PITCH * k as f64)
}

/// A stuffed body along `path`, which gives the middle of its section and half of
/// its width and depth. `ahead` is the direction of the depth at the start.
fn pad(m: &CoachMesh, f: Finish, c: f64, path: &dyn Fn(f64) -> (V, f64, f64), dir: f64, upright: bool, [nu, nv]: UV) {
    // The section is a rectangle with round corners.
    let soft = |v: f64, p: f64| js::sign(v) * js::pow(js::abs(v), p);
    let point = |u: f64, v: f64| {
        let (at, w, t) = path(v);
        let a = u * js::PI * 2.;
        // Both ends are rounded as well.
        let end = js::min(1., js::sqrt(js::max(0.02, 1. - js::pow(js::abs(2. * v - 1.), 9.))));
        let across = w * (0.86 + 0.14 * end) * soft(js::cos(a), 0.42);
        let deep = t * end * soft(js::sin(a), 0.6);
        if upright {
            // Up, with the depth towards `dir`.
            [at[0] - dir * across, at[1], at[2] + dir * deep]
        } else {
            [at[0] + dir * across, at[1] + deep, at[2]]
        }
    };
    m.patch(f, c, &point, nu, nv);
}

/// One seat. `dir` is where it faces along the car.
fn seat(m: &CoachMesh, x: f64, floor: f64, z: f64, dir: f64) {
    let at = |s: f64, y: f64| [x, floor + y, z + dir * s];
    // The middle of the backrest leans back.
    let back = |y: f64| -0.19 - (y - 0.44) * 0.22;
    if !m.detailed {
        m.box_(UPHOLSTERY, NAVY, at(0.11, 0.4), [0.46, 0.12, 0.52]);
        m.quad(UPHOLSTERY, NAVY, [x - 0.23, floor + 0.42, z + dir * -0.13], [x + 0.23, floor + 0.42, z + dir * -0.13], [x + 0.2, floor + 1.15, z + dir * -0.29], [x - 0.2, floor + 1.15, z + dir * -0.29], None, None, None);
        m.quad(UPHOLSTERY, NAVY, [x + 0.23, floor + 0.3, z + dir * -0.25], [x - 0.23, floor + 0.3, z + dir * -0.25], [x - 0.2, floor + 1.15, z + dir * -0.4], [x + 0.2, floor + 1.15, z + dir * -0.4], None, None, None);
        m.quad(UPHOLSTERY, NAVY, [x - 0.2, floor + 1.15, z + dir * -0.29], [x + 0.2, floor + 1.15, z + dir * -0.29], [x + 0.2, floor + 1.15, z + dir * -0.4], [x - 0.2, floor + 1.15, z + dir * -0.4], None, None, None);
        m.box_(LINING, COVER, at(-0.34, 1.05), [0.25, 0.22, 0.14]);
        return;
    }
    pad(m, UPHOLSTERY, NAVY, &|v| {
        let y = 0.36 + 0.8 * v;
        // Narrower from the shoulders up, and thicker again at the head.
        let w = 0.232 - 0.034 * js::max(0., v - 0.55) / 0.45;
        (at(back(y), y), w, 0.056 + 0.016 * js::pow(js::sin(js::PI * v), 2.))
    }, dir, true, [20., 9.]);
    pad(m, UPHOLSTERY, NAVY, &|v| (at(-0.17 + 0.55 * v, 0.395 + 0.018 * v), 0.232, 0.062), dir, false, [20., 6.]);
    // The white cloth over the head goes on down the back a little.
    for (side, low) in [(1., 0.9), (-1., 1.03)] {
        let face = |u: f64, v: f64| {
            let y = low + (1.165 - low) * v;
            let bulge = 0.0585 * js::sqrt(js::max(0., 1. - js::pow(js::max(0., v - 0.8) / 0.2, 2.) * 0.95));
            [x + side * dir * (u - 0.5) * 0.27, floor + y, z + dir * (back(y) + side * (bulge + 0.014))]
        };
        m.patch(LINING, COVER, &face, 4., 8.);
    }
    // A net for magazines on the back, with a wire around it.
    let rear = |u: f64, v: f64| {
        let y = 0.72 + v;
        [x + u, floor + y, z + dir * (back(y) - 0.077)]
    };
    m.sheet(LINING, rgb(0x161d33), &rear, -0.15, -0.16, 0.15, 0.12, None);
    m.ring(RAIL, STEEL, &rear, 0., -0.02, 0.31, 0.29, 0.03, 0.007);
    for k in js::range_to(-2., 2.) {
        for q in SIDES {
            let a = k * 0.045;
            m.sheet(RUBBER, rgb(0x55607c), &|u: f64, v: f64| rear(u + q * (v + 0.02) * 0.36, v), a - 0.0015, -0.15, a + 0.0015, 0.11, None);
        }
    }
}

/// A thin plate across the car, from its outline along the car and up.
fn plate(m: &CoachMesh, f: Finish, c: f64, x: f64, thick: f64, s: impl Fn(f64, f64) -> [f64; 2], outline: &[UV]) {
    let at = |dx: f64| outline.iter().map(|[a, y]| { let [z, y] = s(*a, *y); [x + dx, y, z] }).collect::<Vec<_>>();
    let (a, b) = (at(-thick / 2.), at(thick / 2.));
    m.loft(f, c, &a, &b, true);
    for list in [a, b] {
        for i in 1..list.len() - 1 {
            m.tri(f, c, list[0], list[i], list[i + 1]);
        }
    }
}

/// An arm rest at `x`, with a leg below where the seats stand on the floor.
fn arm(m: &CoachMesh, x: f64, floor: f64, z: f64, dir: f64, leg: bool) {
    let place = |s: f64, y: f64| [z + dir * s, floor + y];
    plate(m, GEL, GREY, x, 0.042, place, &[[-0.24, 0.64], [0.2, 0.612], [0.2, 0.555], [-0.05, 0.535], [-0.2, 0.55]]);
    m.box_(UPHOLSTERY, NAVY, [x, floor + 0.638, z + dir * 0.01], [0.05, 0.034, 0.36]);
    if leg {
        plate(m, GEL, GREY, x, 0.032, place, &[[-0.24, 0.62], [-0.15, 0.58], [-0.1, 0.4], [0.05, 0.31], [0.17, 0.], [0.03, 0.], [-0.13, 0.27], [-0.2, 0.4]]);
    }
}

/// Two seats beside each other on the side `s`.
fn pair(m: &CoachMesh, s: f64, floor: f64, z: f64, dir: f64) {
    for x in PLACES {
        seat(m, s * x, floor, z, dir);
    }
    for (x, leg) in [(0.342, true), (0.86, false), (1.378, false)] {
        arm(m, s * x, floor, z, dir, leg);
    }
    m.box_(TRIM, rgb(0x858a8e), [s * 0.86, floor + 0.31, z + dir * 0.05], [1.02, 0.05, 0.3]);
}

/// The wall of glass and the screens on either side of the aisle, under an arch.
/// On the side `plain` there is nothing to read.
fn screens(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, plain: Option<f64>) {
    let b = f.floor;
    let arch = |x: f64| b + 2.02 - 0.16 * js::pow(js::min(1., js::abs(x) / 1.1), 2.);
    let steps = if m.detailed { 16. } else { 6. };
    let depth = 0.05;
    for i in js::range(0., steps) {
        let (l, r) = (mix(-WALL, WALL, i / steps), mix(-WALL, WALL, (i + 1.) / steps));
        for d in SIDES {
            let at = z + d * depth;
            m.quad(LINING, WHITE, [l, arch(l), at], [r, arch(r), at], [r, g.ceiling, at], [l, g.ceiling, at], None, None, None);
        }
        m.quad(LINING, WHITE, [l, arch(l), z - depth], [r, arch(r), z - depth], [r, arch(r), z + depth], [l, arch(l), z + depth], None, None, None);
    }
    let lit = || SIDES.into_iter().filter(move |d| Some(*d) != plain);
    for d in lit() {
        m.box_(RUBBER, DARK, [0., b + 2.135, z + d * (depth + 0.004)], [0.62, 0.115, 0.01]);
    }
    for s in SIDES {
        // The white case of the screens, one for either way.
        m.housing(LINING, WHITE, [s * 1.045, b + 1.665, z], [0.79, 0.45, 0.11], 0.022, 'z', 3.);
        for d in lit() {
            let face = flat_at(z + d * 0.058);
            m.round(RUBBER, DARK, &face, s * 1.02, b + 1.69, 0.5, 0.3, 0.012, 2.);
            if m.detailed {
                m.sticker(MONITOR, SCREEN.travel, &flat_at(z + d * 0.061), s * 1.02, b + 1.69, d * 0.485, 0.142);
            }
        }
        // Tinted glass down to the floor, its edge along the pole.
        let edge = |y: f64| s * (0.49 + 0.12 * y);
        for d in SIDES {
            let at = z + d * 0.006;
            m.quad(WINDOW, rgb(0x5a4c3e), [edge(0.5), b + 0.5, at], [s * WALL, b + 0.5, at], [s * WALL, b + 1.44, at], [edge(1.44), b + 1.44, at], None, None, None);
        }
        m.quad(LINING, BRONZE, [edge(0.03), b + 0.03, z], [s * WALL, b + 0.03, z], [s * WALL, b + 0.5, z], [edge(0.5), b + 0.5, z], None, None, None);
        m.box_(RAIL, STEEL, [s * 0.97, b + 0.018, z], [0.96, 0.035, 0.03]);
        let pole = |y: f64| [s * (0.445 + 0.12 * y), b + y, z];
        m.rod(RAIL, STEEL, pole(0.), pole(arch(s * 0.68) - b + 0.01), 0.021, 12., 0.021, true);
        for y in [0.4, 1.4] {
            m.rod(RAIL, STEEL, pole(y), [edge(y) + s * 0.1, b + y, z], 0.013, 8., 0.013, true);
        }
    }
}

/// The section of the ceiling beside the lamps, from the lamp to the wall.
fn cove(m: &CoachMesh, z: UV, c: f64, s: f64, line: &[UV]) {
    let n = line.len() - 1;
    let (mid, len) = ((z[0] + z[1]) / 2., z[1] - z[0]);
    let face = |u: f64, v: f64| {
        // A smooth curve through the points.
        let k = (v * n as f64).floor().min(n as f64 - 1.) as usize;
        let t = v * n as f64 - k as f64;
        let p = |i: i64| line[i.clamp(0, n as i64) as usize];
        let k = k as i64;
        let [a, b, c, d] = [p(k - 1), p(k), p(k + 1), p(k + 2)];
        let at = |j: usize| {
            0.5 * (2. * b[j] + (c[j] - a[j]) * t + (2. * a[j] - 5. * b[j] + 4. * c[j] - d[j]) * t * t + (3. * b[j] - a[j] - 3. * c[j] + d[j]) * t * t * t)
        };
        [s * at(0), at(1), mid - s * (u - 0.5) * len]
    };
    m.patch(LINING, c, &face, 1., if m.detailed { 14. } else { 5. });
}

fn ceiling(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let (a, v) = (g.cab_back + 0.01, g.back - 0.03);
    let (mid, len) = ((a + v) / 2., v - a);
    let t = g.ceiling;
    let b = f.floor;
    m.sheet(LINING, rgb(0xc3c7c9), &top_at(t - 0.012), -0.43, a, 0.43, v, None);
    for s in SIDES {
        // A dark slot with ribs, and the lamp beside it.
        m.box_(RUBBER, rgb(0x35393c), [s * 0.475, t - 0.006, mid], [0.09, 0.012, len]);
        for x in [0.445, 0.475, 0.505] {
            m.box_(RAIL, rgb(0x8d9295), [s * x, t - 0.016, mid], [0.007, 0.012, len]);
        }
        m.box_(LIGHT, rgb(0xfffdf6), [s * 0.593, t - 0.02, mid], [0.13, 0.016, len]);
        let [top, base] = [t - 0.022, b];
        cove(m, [-SCREENS, SCREENS], WHITE, s, &[[0.66, top], [0.9, top - 0.018], [1.16, top - 0.075], [1.36, top - 0.2], [WALL, base + 1.84]]);
        // Lockers over the doorways hang lower.
        for [from, to] in [[a, -SCREENS], [SCREENS, v]] {
            cove(m, [from, to], WHITE, s, &[[0.66, top], [0.82, top - 0.03], [0.95, top - 0.14], [1.04, base + 1.95], [1.16, base + 1.895], [WALL, base + 1.885]]);
        }
        // Racks of frosted glass behind a thick round edge.
        let (x, y) = (s * 1.01, b + 1.775);
        // They stop just short of the cases of the screens.
        let reach = SCREENS - 0.075;
        let from = if m.reversed { LUGGAGE } else { -reach };
        m.rod(TRIM, rgb(0xaab0b4), [x, y, from], [x, y, reach], 0.032, 12., 0.032, true);
        m.box_(FROST, rgb(0xb5dccd), [s * 1.23, y - 0.004, (from + reach) / 2.], [0.4, 0.012, reach - from]);
        if m.detailed {
            let bars = js::round((reach - from) / 0.97);
            for k in js::range_to(0., bars) {
                let z = mix(from + 0.015, reach - 0.015, k / bars);
                m.box_(TRIM, rgb(0xaab0b4), [s * 1.225, y - 0.012, z], [0.44, 0.022, 0.03]);
            }
        }
    }
    if !m.detailed {
        return;
    }
    let count = js::round(len / 1.9);
    for k in js::range(0., count) {
        let z = mix(a, v, (k + 0.5) / count);
        for s in SIDES {
            m.rod(RAIL, STEEL, [s * 0.3, t - 0.02, z], [s * 0.3, t - 0.01, z], 0.038, 12., 0.038, true);
            m.rod(LIGHT, rgb(0xe4edff), [s * 0.3, t - 0.023, z], [s * 0.3, t - 0.019, z], 0.026, 12., 0.026, true);
        }
        if k % 2. == 1. {
            m.box_(RUBBER, rgb(0x4d5154), [0., t - 0.015, z + 0.45], [0.3, 0.008, 0.2]);
            for j in js::range_to(-6., 6.) {
                m.box_(LINING, rgb(0xaeb3b5), [j * 0.023, t - 0.021, z + 0.45], [0.008, 0.008, 0.2]);
            }
        } else if k % 4. == 0. {
            m.rod(LINING, WHITE, [0., t - 0.05, z + 0.45], [0., t - 0.012, z + 0.45], 0.05, 12., 0.065, true);
        }
    }
}

/// Shelves for large bags on the side `s` of the end `e`.
fn luggage(m: &CoachMesh, b: f64, s: f64, e: f64) {
    let [near, far] = [e * 8.18, e * 9.62];
    for z in [near, far] {
        let hoop = [[0.74, 0.], [0.74, 0.98], [0.77, 1.18], [0.87, 1.37], [1.03, 1.5], [1.22, 1.56], [WALL, 1.575]];
        m.tube(RAIL, STEEL, &hoop.map(|[x, y]| [s * x, b + y, z]), 0.019, 10., false);
    }
    for y in [0.27, 0.93] {
        for x in [0.75, 0.93, 1.1, 1.27, 1.42] {
            m.rod(RAIL, STEEL, [s * x, b + y, near], [s * x, b + y, far], 0.013, 8., 0.013, true);
        }
        for z in [near, far] {
            m.rod(RAIL, STEEL, [s * 0.74, b + y, z], [s * WALL, b + y, z], 0.015, 8., 0.015, true);
        }
        m.rod(RAIL, STEEL, [s * 0.74, b + y + 0.1, near], [s * 0.74, b + y + 0.1, far], 0.011, 8., 0.011, true);
    }
    m.quad(PANE, rgb(0xc9dcd8), [s * 0.77, b + 0.08, near], [s * 1.42, b + 0.08, near], [s * 1.42, b + 0.9, near], [s * 0.77, b + 0.9, near], None, None, None);
}

/// The wall with the glass doors to the next car. `side` is where the saloon is.
fn end(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    let b = f.floor;
    let wall = flat_at(z);
    let near = |d: f64| flat_at(z + side * d);
    let [w, top] = [0.4, 1.9];
    m.sheet(LINING, WHITE, &wall, -WALL, b, -w, g.ceiling, None);
    m.sheet(LINING, WHITE, &wall, w, b, WALL, g.ceiling, None);
    m.sheet(LINING, WHITE, &wall, -w, b + top, w, g.ceiling, None);
    m.round(WINDOW, rgb(0x34424a), &wall, 0., b + top / 2., w * 2., top, 0.01, 1.);
    m.ring(TRIM, rgb(0x4e5458), &near(0.006), 0., b + top / 2., w * 2. + 0.05, top + 0.05, 0.02, 0.045);
    m.box_(RUBBER, DARK, [0., b + top / 2., z + side * 0.006], [0.014, top, 0.012]);
    for s in SIDES {
        m.box_(RAIL, STEEL, [s * 0.03, b + top / 2., z + side * 0.006], [0.03, top - 0.04, 0.012]);
        m.box_(RAIL, STEEL, [s * 0.2, b + 0.06, z + side * 0.006], [0.36, 0.09, 0.012]);
        m.box_(LINING, rgb(0x9a9fa1), [s * 0.92, b + 0.05, z + side * 0.006], [1.02, 0.1, 0.012]);
    }
    if !m.detailed {
        return;
    }
    // A case over the doors with the number of the car on a green plate.
    m.housing(LINING, rgb(0xd5d8d8), [0., b + 2.01, z + side * 0.03], [0.86, 0.15, 0.06], 0.015, 'z', 3.);
    m.sticker(MONITOR, SCREEN.car_label, &near(0.064), 0., b + 2.01, side * 0.27, 0.1);
    for s in SIDES {
        let x = s * 0.5;
        m.tube(RAIL, STEEL, &[[x, b + 0.8, z], [x, b + 0.84, z + side * 0.06], [x, b + 1.42, z + side * 0.06], [x, b + 1.46, z]], 0.015, 8., false);
    }
    // One of the screens, with the other notices across the doors from it.
    let s = side;
    m.round(LINING, rgb(0xdadddd), &near(0.004), s * 0.8, b + 1.84, 0.46, 0.32, 0.02, 3.);
    m.round(RUBBER, DARK, &near(0.007), s * 0.8, b + 1.84, 0.4, 0.25, 0.01, 2.);
    m.sticker(MONITOR, SCREEN.travel, &near(0.01), s * 0.8, b + 1.84, side * 0.39, 0.115);
    let x = -s * 0.63;
    m.sheet(LINING, rgb(0xf0e8c8), &near(0.006), x - 0.09, b + 1.68, x, b + 1.82, None);
    m.sheet(LINING, rgb(0xb8342c), &near(0.006), x, b + 1.68, x + 0.09, b + 1.82, None);
    m.round(LINING, rgb(0xd2d5d5), &near(0.004), x, b + 1.42, 0.19, 0.28, 0.02, 3.);
    m.round(RUBBER, rgb(0x5b2f2b), &near(0.009), x, b + 1.42, 0.1, 0.14, 0.02, 3.);
    m.sheet(LINING, rgb(0xd9a53a), &near(0.006), x - 0.09, b + 0.93, x + 0.09, b + 1.01, None);
    // Hand extinguisher on its ledge.
    let at = |y: f64| [x, b + y, z + side * 0.09];
    m.box_(LINING, WHITE, at(0.12), [0.25, 0.24, 0.18]);
    m.rod(GEL, rgb(0xbb1f1c), at(0.24), at(0.64), 0.064, 14., 0.064, true);
    m.rod(GEL, rgb(0xbb1f1c), at(0.64), at(0.7), 0.064, 14., 0.022, true);
    m.box_(RUBBER, rgb(0x24282a), at(0.73), [0.1, 0.05, 0.03]);
}

/// The wall before the luggage, seen from the seats, with one plain hinged door.
fn luggage_wall(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let b = f.floor;
    let wall = flat_at(LUGGAGE);
    m.sheet(LINING, WHITE, &wall, -WALL, b, WALL, g.ceiling, None);
    if m.distant {
        return;
    }
    for d in SIDES {
        let near = |out: f64| flat_at(LUGGAGE + d * out);
        m.ring(RUBBER, rgb(0x5d6265), &near(0.004), 0., b + 0.94, 0.63, 1.87, 0.02, 0.008);
        m.round(RUBBER, rgb(0x14181a), &near(0.005), 0., b + 1.46, 0.23, 0.64, 0.1, 6.);
        m.ring(RUBBER, rgb(0x2b3033), &near(0.008), 0., b + 1.46, 0.26, 0.67, 0.115, 0.022);
        let grip = [-0.25, b + 0.98, LUGGAGE + d * 0.012];
        m.box_(RAIL, STEEL, grip, [0.05, 0.13, 0.016]);
        let out = LUGGAGE + d * 0.055;
        m.rod(RAIL, STEEL, grip, [grip[0], grip[1], out], 0.01, 8., 0.01, true);
        m.rod(RAIL, STEEL, [grip[0], grip[1], out], [grip[0] + 0.11, grip[1], out], 0.01, 8., 0.01, true);
    }
    if !m.detailed {
        return;
    }
    let near = |out: f64| flat_at(LUGGAGE + out);
    m.sticker(MONITOR, SCREEN.car_label, &near(0.006), 0., b + 2.03, 0.27, 0.1);
    let x = -0.47;
    m.sheet(LINING, rgb(0xf0e8c8), &near(0.006), x - 0.11, b + 1.75, x, b + 1.91, None);
    m.sheet(LINING, rgb(0xb8342c), &near(0.006), x, b + 1.75, x + 0.11, b + 1.91, None);
    m.round(LINING, rgb(0xd2d5d5), &near(0.004), x, b + 1.45, 0.19, 0.28, 0.02, 3.);
    m.round(RUBBER, rgb(0x5b2f2b), &near(0.009), x, b + 1.45, 0.1, 0.14, 0.02, 3.);
}

pub fn express_interior(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let b = f.floor;
    let (a, v) = (g.cab_back, g.back - 0.027);
    if m.distant {
        for s in SIDES {
            for e in SIDES {
                let rows = rows(e, m.reversed);
                if rows.is_empty() {
                    continue;
                }
                let mid = (row(e, rows.start) + row(e, rows.end - 1)) / 2.;
                m.box_(UPHOLSTERY, NAVY, [s * 0.86, b + 0.4, mid], [1.04, 0.12, PITCH * rows.len() as f64]);
                for k in rows {
                    m.box_(UPHOLSTERY, NAVY, [s * 0.86, b + 0.78, row(e, k) - e * 0.27], [1.0, 0.76, 0.12]);
                }
            }
            m.box_(LIGHT, rgb(0xfffdf6), [s * 0.593, g.ceiling - 0.03, (a + v) / 2.], [0.13, 0.03, v - a]);
        }
        for z in [a, v] {
            m.sheet(LINING, WHITE, &flat_at(z), -WALL, b, WALL, g.ceiling, None);
        }
        if m.reversed {
            luggage_wall(m, f, g);
        }
        return;
    }
    let from = if m.reversed { LUGGAGE } else { a };
    m.sheet(VINYL, CARPET, &top_at(b + 0.002), -WALL, from, WALL, v, None);
    if m.detailed {
        // Woven lines across the car.
        let count = ((v - from) / 0.09).floor();
        for k in js::range(0., count) {
            let z = from + (k + 0.5) * 0.09;
            m.sheet(VINYL, tint(CARPET, 0.86), &top_at(b + 0.0035), -WALL, z, WALL, z + 0.03, None);
        }
    }
    for s in SIDES {
        for e in SIDES {
            for k in rows(e, m.reversed) {
                pair(m, s, b, row(e, k), e);
            }
        }
    }
    screens(m, f, g, SCREENS, m.reversed.then_some(1.));
    if m.reversed {
        luggage_wall(m, f, g);
    } else {
        screens(m, f, g, -SCREENS, None);
    }
    ceiling(m, f, g);
    for e in SIDES {
        // The driver has this end.
        if cab && e < 0. {
            continue;
        }
        // Racks on the left of somebody who walks up to the end, and across from
        // them one seat towards the door with a low wall along the aisle.
        luggage(m, b, e, e);
        let z = e * 9.2;
        seat(m, -e * 1.13, b, z, -e);
        for x in [0.876, 1.384] {
            arm(m, -e * x, b, z, -e, false);
        }
        m.box_(TRIM, rgb(0x858a8e), [-e * 1.13, b + 0.17, z], [0.4, 0.34, 0.34]);
        let low = [[8.72, 0.], [9.72, 0.], [9.72, 1.27], [9.1, 1.27], [8.72, 0.82]];
        plate(m, LINING, WHITE, -e * 0.82, 0.05, |a, y| [e * a, b + y], &low);
    }
    end(m, f, g, v, -1.);
    if cab {
        cab_wall(m, f, g);
    } else {
        end(m, f, g, a, 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    #[test]
    fn seats_stand_clear_of_each_other_and_of_the_doorways() {
        let f = get_train_spec("KeX", None);
        // Knees and the back of the seat behind the hips.
        let (knees, back) = (0.42, 0.42);
        assert!(FIRST >= back);
        assert!(PITCH >= knees + back);
        assert!(row(1., ROWS - 1) + knees < SCREENS);
        assert!(row(1., rows(1., true).start) - back > LUGGAGE + 0.05);
        assert!(SCREENS + 0.06 < f.doors[1] - f.door_width / 2.);
        // An aisle of at least half a metre, and a pair within the wall.
        assert!(PLACES[0] - 0.28 > 0.25 && PLACES[1] + 0.28 < WALL);
    }
}
