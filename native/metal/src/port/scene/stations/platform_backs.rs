//! src/scene/stations/platform-backs.ts
use super::uline::reversed;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, HALF, P, P3, ProfilePoint, Sweep, WHITE};
use crate::scene::platform_finish::open_paving;
use crate::scene::way::gap_at;

const ROOF_DECK: Mat = mat("roof-deck");
const WAVE_TILE: Mat = mat("wave-tile");
const WALL_SQUARE: Mat = mat("wall-square");

// Rear edges of the Gyeongbu and Janghang side platforms, where photographs
// show a wall instead of the plain rail. Heights are read against a 1.96 m
// name board and the 2.1 m doors, colours from the same photographs. `x` is
// the outer edge and `s` points away from the track.
struct Paned {
    dado: f64,
    mid: f64,
    top: f64,
    colour: u32,
    /// Height of a row of tiles, or 0.
    joints: f64,
    frame: u32,
    post: u32,
    bay: f64,
    panes: f64,
}
fn paned(id: &str) -> Option<Paned> {
    Some(match id {
        // Osan College (#20506, #993, #33455): white tiles and square panes.
        "P159" => {
            Paned { dado: 1.36, mid: 1.76, top: 2.66, colour: 0xe2dfd9, joints: 0.2, frame: 0xe3e3e0, post: 0xe4e4df, bay: 6.4, panes: 6. }
        }
        // Jinwi (#33449, #33448) and Pyeongtaek Jije (#285, #2778): polished stone
        // below, green posts, a low row of vents and tall windows up to the roof.
        "P161" => {
            Paned { dado: 1.22, mid: 1.52, top: 2.95, colour: 0xc4c8c5, joints: 0., frame: 0xdcdddb, post: 0x4aa07a, bay: 4.8, panes: 4. }
        }
        "P164" => {
            Paned { dado: 1.24, mid: 1.56, top: 2.95, colour: 0xb7b5ae, joints: 0., frame: 0xd6d7d3, post: 0x4f8a66, bay: 4.8, panes: 4. }
        }
        _ => return None,
    })
}

// Ribbed cream sheets in a green frame. Banghak (#785) has windows all along,
// Nokcheon (#786, #29600, #33392) a small one in every fourth bay.
struct Ribbed {
    sheet: u32,
    paint: u32,
    rails: [f64; 3],
    window: [f64; 2],
    every: f64,
}
fn ribbed(id: &str) -> Option<Ribbed> {
    match id {
        "115" => Some(Ribbed { sheet: 0xe2dfcf, paint: 0x7f9a86, rails: [0.14, 1.04, 2.22], window: [1.08, 2.18], every: 1. }),
        "117" => Some(Ribbed { sheet: 0xe6e4d6, paint: 0x7f9e86, rails: [0.14, 1.16, 2.14], window: [1.2, 2.1], every: 4. }),
        _ => None,
    }
}

/// Running direction served by the side platform at `x`: 1 away from the head of the line.
pub fn bound(c: &Course, d: f64, x: f64) -> f64 {
    let gap = gap_at(c, d);
    if js::sign(gap / 2. - x) == js::sign(gap) { c.dir } else { -c.dir }
}

/// The wall at the back of a side platform, where one is known.
#[allow(clippy::too_many_arguments)]
pub fn platform_back(b: &Batch, id: &str, x: f64, s: f64, a: f64, z: f64, f: f64, roof: f64, tile: Option<u32>) -> bool {
    // Only the Seoul-bound wall of these two has been seen (#5961, #2023, #993).
    if matches!(id, "P151" | "P159") && s != b.course.dir {
        return false;
    }
    if let Some(wall) = paned(id) {
        let q = x - s * 0.16;
        let low = f + wall.dado;
        let mid = f + wall.mid;
        let top = js::min(f + wall.top, roof - 0.12);
        b.sweep(Mat::BASE, a, z, &[P(x, -1.3), P(x, low), P(q, low), P(q, f)], tile.unwrap_or(wall.colour), 1., 3.2);
        b.sweep(Mat::RUBBER, a, z, &[P(q - s * 0.012, f), P(q - s * 0.012, f + 0.12), P(q, f + 0.12)], 0x2b2d2f, 1., 3.2);
        b.sweep(Mat::CEMENT, a, z, &[P(q - s * 0.03, low - 0.05), P(q - s * 0.03, low), P(q, low)], 0xa3a5a2, 1., 3.2);
        if wall.joints != 0. {
            for h in js::upto(0.33, wall.dado - 0.06, wall.joints) {
                b.sweep(Mat::BASE, a, z, &[P(q - s * 0.004, f + h), P(q - s * 0.004, f + h + 0.01)], 0xb3b0a9, 1., 3.2);
            }
        }
        b.sweep(Mat::BASE, a, z, &[P(x, top), P(x, roof), P(q, roof), P(q, top)], 0xe0e0dc, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x - s * 0.06, low), P(x - s * 0.06, top)], 0x9fb7bd, 1., 3.2);
        for h in [low + 0.035, mid, (mid + top) / 2., top] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x - s * 0.02, h - 0.035), P(x - s * 0.12, h - 0.035), P(x - s * 0.12, h + 0.035), P(x - s * 0.02, h + 0.035)],
                wall.frame,
                1.,
                3.2,
            );
        }
        let n = js::round((z - a) / wall.bay);
        let pitch = (z - a) / n;
        for i in js::range_to(0., n) {
            b.box_(
                Mat::PAINT,
                js::min(z - 0.14, js::max(a + 0.14, a + i * pitch)),
                x - s * 0.11,
                (low + roof) / 2.,
                0.24,
                roof - low,
                0.28,
                wall.post,
            );
            if i < n {
                for j in js::range(1., wall.panes) {
                    b.box_(Mat::STEEL, a + (i + j / wall.panes) * pitch, x - s * 0.07, (low + top) / 2., 0.1, top - low, 0.055, wall.frame);
                }
            }
        }
        return true;
    }
    if id == "P151" {
        // Dangjeong (#33596, #5961, #2023): brick dado, dark timber slats and a
        // green glazed band which leans in under the roof.
        let q = x - s * 0.2;
        let low = f + 1.06;
        let high = f + 2.24;
        let top = f + 2.86;
        let eave = js::max(top + 0.1, roof - 0.16);
        let green = 0x2f8f74;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P3(x, -1.3, 0.6), P(x, top), P(x - s * 0.04, top), P(x - s * 0.04, low), P(q, low), P3(q, f, 0.8)],
            tile.unwrap_or(0x8a5a4c),
            1.,
            3.2,
        );
        for h in js::upto(0.14, 1., 0.15) {
            b.sweep(Mat::BASE, a, z, &[P(q - s * 0.004, f + h), P(q - s * 0.004, f + h + 0.012)], 0xa58c80, 1., 3.2);
        }
        b.sweep(Mat::CEMENT, a, z, &[P(q - s * 0.03, low - 0.07), P(q - s * 0.03, low), P(x - s * 0.04, low)], 0x86807a, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(x - s * 0.046, low), P(x - s * 0.046, high)], 0x1d1815, 1., 3.2);
        for h in js::upto(low + 0.05, high - 0.04, 0.115) {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x - s * 0.05, h), P(x - s * 0.1, h), P(x - s * 0.1, h + 0.062), P(x - s * 0.05, h + 0.062)],
                0x5b4438,
                1.,
                3.2,
            );
        }
        b.sweep(Mat::GLASS, a, z, &[P(x - s * 0.06, high), P(x - s * 0.06, top), P(x - s * 0.62, eave)], 0x8fc4aa, 1., 3.2);
        for h in [high, top] {
            b.sweep(Mat::STEEL, a, z, &[P(x - s * 0.07, h - 0.03), P(x - s * 0.12, h - 0.03), P(x - s * 0.12, h + 0.03)], green, 1., 3.2);
        }
        for d in js::through(a + 0.05, z, 2.1) {
            b.box_(Mat::BASE, d, x - s * 0.09, (low + high) / 2., 0.09, high - low, 0.09, 0x49362c);
            b.box_(Mat::STEEL, d, x - s * 0.09, (high + top) / 2., 0.07, top - high, 0.06, green);
            b.rod(Mat::STEEL, b.coord(d, x - s * 0.09, top), b.coord(d, x - s * 0.62, eave), 0.03, green, 0.);
        }
        return true;
    }
    if id == "118" && bound(&b.course, (a + z) / 2., x) == 1. {
        // Wolgye platform 2 (#787): ivory panels with dark joints, and a wire
        // fence on top which leans in over the platform.
        let top = f + 2.22;
        let q = x - s * 0.16;
        let n = js::round((z - a) / 1.9);
        let pitch = (z - a) / n;
        b.sweep(Mat::BASE, a, z, &[P3(x, -1.3, 0.6), P(x, top), P(q, top), P3(q, f, 0.8)], 0xe3dfd2, 2., 3.2);
        b.sweep(Mat::CEMENT, a, z, &[P(q - s * 0.02, f), P(q - s * 0.02, f + 0.12), P(q, f + 0.12)], 0x8d8a82, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(q - s * 0.004, f + 1.12), P(q - s * 0.004, f + 1.135)], 0x8f8b80, 1., 3.2);
        let lean = |t: f64| (x - s * (0.08 + 0.5 * t), top + 0.72 * t);
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            let (u, h) = lean(t);
            b.sweep(Mat::STEEL, a, z, &[P(u, h - 0.012), P(u - s * 0.012, h + 0.012)], 0x7f8683, 1., 3.2);
        }
        let (foot, head) = (lean(0.), lean(1.));
        for i in js::range_to(0., n) {
            let d = js::min(z - 0.05, js::max(a + 0.05, a + i * pitch));
            b.box_(Mat::BASE, d, q - s * 0.004, f + 1.15, 0.012, 2.1, 0.035, 0x7c7970);
            b.rod(Mat::STEEL, b.coord(d, foot.0, foot.1), b.coord(d, head.0, head.1), 0.022, 0x6d7472, 0.);
        }
        return true;
    }
    if id == "118" {
        // Wolgye platform 1 (#27805, #3469; which side #27805 shows is assumed): ribbed
        // white sheets between green rails, with a small window in every other bay.
        let top = js::min(f + 2.62, roof - 0.1);
        let q = x - s * 0.07;
        let green = 0x5f9f7e;
        let n = js::round((z - a) / 4.8);
        let pitch = (z - a) / n;
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.16), P(x - s * 0.2, f + 0.16), P(x - s * 0.2, f)], 0x9b9c98, 2., 3.2);
        b.sweep(ROOF_DECK, a, z, &[P(x - s * 0.02, f + 0.16), P(x - s * 0.02, top)], 0xe6e8e4, 0.8, 6.);
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.02, top), P(x + s * 0.02, f + 0.16)], 0xd9dbd6, 1., 3.2);
        for h in [0.2, 1.06, 1.92, top - f] {
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(x - s * 0.02, f + h - 0.04), P(x - s * 0.1, f + h - 0.04), P(x - s * 0.1, f + h + 0.04), P(x - s * 0.02, f + h + 0.04)],
                green,
                1.,
                3.2,
            );
        }
        for i in js::range_to(0., 2. * n) {
            b.box_(
                Mat::PAINT,
                js::min(z - 0.05, js::max(a + 0.05, a + i * pitch / 2.)),
                q,
                (f + 0.16 + top) / 2.,
                0.08,
                top - f - 0.16,
                0.1,
                green,
            );
        }
        for i in js::upto(0., n, 2.) {
            let d = a + (i + 0.25) * pitch;
            // Along the wall. The web has them across the platform.
            let pane = |key: Mat, out: f64, high: f64, wide: f64, deep: f64, color: u32| {
                let (w, l) = if WEB_LOOK { (wide, deep) } else { (deep, wide) };
                b.box_(key, d, x - s * out, f + 1.49, w, high, l, color);
            };
            pane(Mat::STEEL, 0.045, 0.8, 1.16, 0.05, 0x2e3332);
            pane(Mat::GLASS, 0.075, 0.68, 1.04, 0.02, 0x9fb9b4);
        }
        return true;
    }
    if let Some(ribs) = ribbed(id) {
        let top = roof - 0.06;
        let q = x - s * 0.09;
        let n = js::round((z - a) / 1.24);
        let pitch = (z - a) / n;
        let foot = [P3(x, -1.3, 0.5), P(x, f + 0.08), P(x - s * 0.2, f + 0.08), P(x - s * 0.2, f)];
        b.sweep(Mat::CEMENT, a, z, &foot, 0x9b9c98, 2., 3.2);
        let [low, high] = ribs.window;
        let open = ribs.every == 1.;
        let sheets = if open { vec![[0.08, low], [high, top - f]] } else { vec![[0.08, top - f]] };
        for [u, v] in sheets {
            b.sweep(ROOF_DECK, a, z, &[P(x - s * 0.02, f + u), P(x - s * 0.02, f + v)], ribs.sheet, 0.8, 6.);
            b.sweep(Mat::BASE, a, z, &[P(x + s * 0.02, f + v), P(x + s * 0.02, f + u)], ribs.sheet, 1., 3.2);
        }
        let rail = |near: f64, far: f64, h: f64, r: f64| {
            [P(x - s * near, f + h - r), P(x - s * far, f + h - r), P(x - s * far, f + h + r), P(x - s * near, f + h + r)]
        };
        for h in ribs.rails {
            b.sweep(Mat::PAINT, a, z, &rail(0.02, 0.1, h, 0.035), ribs.paint, 1., 3.2);
        }
        for i in js::range_to(0., n) {
            let d = js::min(z - 0.05, js::max(a + 0.05, a + i * pitch));
            b.box_(Mat::PAINT, d, q, (f + 0.08 + top) / 2., 0.06, top - f - 0.08, 0.075, ribs.paint);
        }
        let (mid, tall) = (f + (low + high) / 2., high - low);
        if open {
            b.sweep(Mat::GLASS, a, z, &[P(x - s * 0.02, f + low), P(x - s * 0.02, f + high)], 0xb8cdd0, 1., 3.2);
            for h in [low + 0.03, high - 0.03] {
                b.sweep(Mat::STEEL, a, z, &rail(0.03, 0.08, h, 0.03), 0xe3e4e0, 1., 3.2);
            }
            for i in js::range(0., n) {
                b.box_(Mat::STEEL, a + (i + 0.5) * pitch, x - s * 0.055, mid, 0.05, tall, 0.05, 0xe3e4e0);
            }
        } else {
            for i in js::upto(1., n, ribs.every) {
                b.box_(Mat::STEEL, a + (i + 0.5) * pitch, x - s * 0.045, mid, 0.05, tall, pitch - 0.14, 0x2e3332);
                b.box_(Mat::GLASS, a + (i + 0.5) * pitch, x - s * 0.075, mid, 0.02, tall - 0.12, pitch - 0.26, 0x9fb9b4);
            }
        }
        return true;
    }
    if id == "P170" {
        // Bongmyeong (#33432, #34889): translucent blue sheets in a steel frame.
        let top = f + 2.02;
        let sheet = 0x2f8fd0;
        let head = 2.02;
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.12), P(x - s * 0.16, f + 0.12), P(x - s * 0.16, f)], 0x9b9c98, 2., 3.2);
        for [u, v] in [[0.05, 0.07], [0.07, 0.05]] {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &if u < v { [P(x - s * u, f + 0.12), P(x - s * u, top)] } else { [P(x - s * u, top), P(x - s * u, f + 0.12)] },
                sheet,
                1.,
                3.2,
            );
        }
        for h in [0.18, head * 0.67, head] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[
                    P(x - s * 0.02, f + h - 0.025),
                    P(x - s * 0.12, f + h - 0.025),
                    P(x - s * 0.12, f + h + 0.025),
                    P(x - s * 0.02, f + h + 0.025),
                ],
                0xb4bcbf,
                1.,
                3.2,
            );
        }
        for d in js::through(a + 0.05, z, 1.55) {
            b.box_(Mat::STEEL, d, x - s * 0.07, f + 0.12 + (head - 0.12) / 2., 0.1, head - 0.12, 0.05, 0xb4bcbf);
        }
        return true;
    }
    if id == "119" {
        // Platform 1 of Kwangwoon University (#20627, #21434): white posts on a
        // pink rendered parapet with blind arches, and two steel rails on top.
        let top = f + 0.98;
        let q = x - s * 0.24;
        let n = js::max(1., js::round((z - a) / 5.6));
        let pitch = (z - a) / n;
        b.sweep(Mat::BASE, a, z, &[P3(x, -1.3, 0.6), P(x, top), P(q, top), P3(q, f, 0.8)], 0xd3a99a, 2., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(q - s * 0.02, f), P(q - s * 0.02, f + 0.14), P(q, f + 0.14)], 0x6d6864, 1., 3.2);
        for h in [0.16, 0.34] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[
                    P(x - s * 0.1, top + h - 0.02),
                    P(x - s * 0.14, top + h - 0.02),
                    P(x - s * 0.14, top + h + 0.02),
                    P(x - s * 0.1, top + h + 0.02),
                ],
                0xaeb4b5,
                1.,
                3.2,
            );
        }
        for i in js::range_to(0., n) {
            let d = js::min(z - 0.2, js::max(a + 0.2, a + i * pitch));
            b.box_(Mat::BASE, d, x - s * 0.12, (f + roof) / 2., 0.36, roof - f, 0.36, 0xe4e2dc);
            if i == n {
                break;
            }
            for j in js::range(0., 4.) {
                let m = a + (i + (j + 0.75) / 4.5) * pitch;
                let w = 0.27;
                for o in [-w, w] {
                    b.box_(Mat::BASE, m + o, q - s * 0.012, f + 0.42, 0.025, 0.4, 0.045, 0xb98d7f);
                }
                for k in js::range(0., 4.) {
                    let at = |t: f64| b.coord(m + w * js::cos(t * PI / 4.), q - s * 0.012, f + 0.62 + w * js::sin(t * PI / 4.));
                    b.rod(Mat::BASE, at(k), at(k + 1.), 0.0225, 0xb98d7f, 0.);
                }
            }
        }
        return true;
    }
    if id == "122" {
        // Hankuk University of Foreign Studies (#790, #23749): an unbroken fence
        // of dark pickets, a little higher than the hoops at the train side.
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.05), P(x - s * 0.2, f + 0.05), P(x - s * 0.2, f)], 0x9b9c98, 2., 3.2);
        for h in [0.16, 1.34] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[
                    P(x - s * 0.08, f + h - 0.025),
                    P(x - s * 0.13, f + h - 0.025),
                    P(x - s * 0.13, f + h + 0.025),
                    P(x - s * 0.08, f + h + 0.025),
                ],
                0x777069,
                1.,
                3.2,
            );
        }
        for d in js::upto(a + 0.07, z, 0.14) {
            b.box_(Mat::STEEL, d, x - s * 0.105, f + 0.75, 0.024, 1.16, 0.024, 0x777069);
        }
        return true;
    }
    if id == "P156" || id == "P174" || id == "P177" {
        // Seryu (#799, #28778), Baebang (#18862, #34883) and Sinchang (#26724,
        // #31533): separate hoops along the edge of the open side.
        b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.02), P(x - s * 0.3, f + 0.02)], 0x9b9c98, 2., 3.2);
        passing_rails(b, x - s * 0.72, s, a, z, f, false);
        return true;
    }
    false
}
/// Steel hoops with pickets, 2.4 m long, inside the edge of a through road.
pub fn passing_rails(b: &Batch, edge: f64, s: f64, a: f64, z: f64, f: f64, marked: bool) {
    let x = edge + s * 0.62;
    let n = js::max(1., js::floor((z - a - 0.6) / 2.65));
    let pitch = (z - a - 0.6) / n;
    let half = pitch / 2. - 0.12;
    for i in js::range(0., n) {
        let d = a + 0.3 + (i + 0.5) * pitch;
        for [h, r] in [[1.1, 0.05], [0.94, 0.032], [0.2, 0.032]] {
            b.box_(Mat::STEEL, d, x, f + h, r, r, 2. * half, 0xa9adac);
        }
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + o * half, x, f + 0.55, 0.05, 1.1, 0.05, 0xa9adac);
            if marked {
                b.box_(Mat::PAINT, d + o * half, x, f + 0.98, 0.062, 0.16, 0.062, 0xd9a72c);
            }
        }
        for j in js::range(1., 14.) {
            b.box_(Mat::STEEL, d - half + j * half / 7., x, f + 0.57, 0.016, 0.74, 0.016, 0x9a9e9d);
        }
        if marked && i % 8. == 3. {
            b.box_(Mat::STEEL, d, x + s * 0.045, f + 0.66, 0.02, 0.64, 0.86, 0xb8bbb9);
            b.face(mat("caution-plate"), d, x + s * (0.058 + b.print_gap(d)), f + 0.66, 0.84, 0.62, s * HALF, WHITE, 0.);
        }
    }
}
/// Green squares in the tiled ceiling under Jemulpo station hall (#2041).
pub fn jemulpo_ceiling(b: &Batch, left: f64, right: f64, a: f64, z: f64, y: f64) {
    let m = (left + right) / 2.;
    let q = js::min(1.9, (right - left) / 2. - 1.2);
    let n = js::floor((z - a) / 8.4);
    let mid = (a + z) / 2.;
    let green = 0x6fa58c;
    let strip = |p: f64, r: f64, l: f64, t: f64| b.sweep(Mat::BASE, p, r, &[P(l, y - 0.009), P(t, y - 0.009)], green, 1., 8.);
    for i in js::range(0., n) {
        let d = mid + (i - (n - 1.) / 2.) * 8.4;
        for o in [-1., 1.] {
            strip(d + o * 1.95 - 0.45, d + o * 1.95 + 0.45, m - q, m + q);
            strip(d - 1.5, d + 1.5, m + o * (q - 0.45) - 0.45, m + o * (q - 0.45) + 0.45);
        }
    }
}
/// Dobong (#784, #4168): pale stone slabs below the windows of
/// station-glazing.json, a steel ledge, and ribbed white sheets above them.
pub fn stone_dado(b: &Batch, x: f64, s: f64, a: f64, z: f64, f: f64, roof: f64) {
    let (q, top, head) = (x - s * 0.1, f + 1.28, f + 2.86);
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 3.2);
    sweep(Mat::BASE, &[P(x - s * 0.05, top), P(q, top), P(q, f)], 0xc3c3bc);
    sweep(Mat::RUBBER, &[P(q - s * 0.01, f), P(q - s * 0.01, f + 0.1), P(q, f + 0.1)], 0x2b2d2f);
    sweep(Mat::BASE, &[P(q - s * 0.004, f + 0.68), P(q - s * 0.004, f + 0.692)], 0x77776f);
    let ledge = [P(x - s * 0.05, top + 0.07), P(q - s * 0.05, top + 0.05), P(q - s * 0.05, top - 0.03), P(q, top - 0.03)];
    sweep(Mat::STEEL, &ledge, 0x9ca1a3);
    for d in js::upto(a + 0.6, z, 1.2) {
        b.box_(Mat::BASE, d, q - s * 0.003, f + 0.69, 0.008, 1.17, 0.012, 0x77776f);
    }
    b.sweep(ROOF_DECK, a, z, &[P(x - s * 0.075, head + 0.05), P(x - s * 0.075, roof)], 0xe3e4e0, 0.8, 6.);
}
/// Patterned paving, laid just above the plain floor of a platform.
#[allow(clippy::too_many_arguments)]
pub fn paving_pattern(b: &Batch, id: &str, left: f64, right: f64, a: f64, z: f64, f: f64, steps: f64) {
    let stone = open_paving(&b.course.line.code, id);
    if id == "120" {
        // Seokgye (#268, #26743): grey bands along the platform, 0.6 m apart.
        let l = left + 1.25;
        let r = right - 1.25;
        let n = js::max(1., js::round((r - l) / 1.2));
        let w = (r - l) / n;
        for i in js::range(0., n) {
            let u = l + (i + 0.25) * w;
            let v = u + w / 2.;
            let band = |p: f64, q: f64| b.sweep(stone, p, q, &[P(u, f + 0.005), P(v, f + 0.005)], 0x85827c, 2.12, 3.2);
            // The bands beside the steps go on past their opening.
            if v > (l + r) / 2. - 1.1 && u < (l + r) / 2. + 1.1 {
                band(a + 0.3, steps - 7.);
                band(steps + 7., z - 0.3);
            } else {
                band(a + 0.3, z - 0.3);
            }
        }
    } else if id == "P142" || id == "P154" {
        // Gasan (#543) and Hwaseo (#797): plain grey slabs along the doors, waved
        // tiles behind, green at Gasan.
        let [l, r] = if left > 0. { [left + 1.9, right - 0.35] } else { [left + 0.35, right - 1.9] };
        let color = if id == "P142" { 0x73887a } else { 0x74776f };
        b.sweep(WAVE_TILE, a + 0.3, z - 0.3, &[P(l, f + 0.005), P(r, f + 0.005)], color, 0.8, 3.2);
    } else if id == "158" {
        // Jemulpo (#2041): thin pale strips across the dark stone. The photograph
        // shows one clearly; their spacing is an estimate.
        for d in js::upto(a + 4.2, z - 0.4, 8.4) {
            b.sweep(stone, d - 0.05, d + 0.05, &[P(left + 1.25, f + 0.0045), P(right - 1.25, f + 0.0045)], 0xa5a199, 2.12, 3.2);
        }
    } else if id == "148" {
        // Bucheon (#275, #27779): single black stones in a pale polished floor.
        let m = (left + right) / 2.;
        let o = js::min(1.7, (right - left) / 2. - 1.5);
        for (i, d) in js::upto(a + 1.6, z - 1., 2.1).enumerate() {
            for k in if i % 2 != 0 { [-0.1, 0.62] } else { [-1., 1.] } {
                let x = m + k * o;
                b.sweep(stone, d - 0.15, d + 0.15, &[P(x - 0.3, f + 0.005), P(x + 0.3, f + 0.005)], 0x3a3634, 2.12, 3.2);
            }
        }
    } else if id == "P157" || id == "P172" {
        // Byeongjeom (#800) and Asan (#290): darker slabs in patches among the
        // plain ones.
        let dark = if id == "P157" { 0x8a7567 } else { 0x6e6761 };
        let l = left + 1.3;
        let n = js::floor((right - left - 2.6) / 0.6);
        for (i, d) in js::upto(a + 0.8, z - 2., 1.8).enumerate() {
            let h = (i as f64 * 7919. + 13.) % 23.;
            if h > 13. {
                continue;
            }
            let j = h * 5. % js::max(1., n - 1.);
            let w = if h % 3. != 0. { 1.2 } else { 0.6 };
            let slab = [P(l + j * 0.6, f + 0.005), P(l + j * 0.6 + w, f + 0.005)];
            b.sweep(stone, d, d + if h % 2. != 0. { 1.8 } else { 1.2 }, &slab, dark, 2.12, 3.2);
        }
    } else if id == "P157-1" {
        // Seodongtan (#30609, #803): a dark strip along the middle, under the posts.
        let m = (left + right) / 2.;
        b.sweep(stone, a + 0.3, z - 0.3, &[P(m - 0.38, f + 0.005), P(m + 0.38, f + 0.005)], 0x4a4b4e, 2.12, 3.2);
    } else if id == "P171" {
        // Ssangyong (#289): dark square frames in a row behind the posts. Their
        // spacing along the platform is an estimate.
        let [l, r] = if left > 0. { [right - 3.5, right - 1.1] } else { [left + 1.1, left + 3.5] };
        let slab = |p: f64, q: f64, u: f64, v: f64, color: u32| b.sweep(stone, p, q, &[P(u, f + 0.005), P(v, f + 0.005)], color, 2.12, 3.2);
        for d in js::upto(a + 4., z - 4., 7.2) {
            for o in [-1., 1.] {
                slab(d + o * 0.9 - 0.3, d + o * 0.9 + 0.3, l, r, 0x55565a);
            }
            for [u, v] in [[l, l + 0.6], [r - 0.6, r]] {
                slab(d - 0.6, d + 0.6, u, v, 0x55565a);
            }
            slab(d - 0.6, d + 0.6, l + 0.6, r - 0.6, 0x9b8a7b);
        }
    } else if id == "121" {
        // Sinimun (#789, #26742): grey strips cross every 0.9 m both ways.
        let l = left + (if left > 0. { 1.25 } else { 0.5 });
        let r = right - (if left > 0. { 0.5 } else { 1.25 });
        let n = js::max(1., js::round((r - l) / 0.9));
        let w = (r - l) / n;
        for i in js::range(0., n) {
            b.sweep(
                stone,
                a + 0.3,
                z - 0.3,
                &[P(l + (i + 0.34) * w, f + 0.005), P(l + (i + 0.66) * w, f + 0.005)],
                0x85837f,
                2.12,
                3.2,
            );
        }
        for d in js::upto(a + 0.8, z - 0.6, 0.9) {
            b.sweep(stone, d - 0.15, d + 0.15, &[P(l, f + 0.0045), P(r, f + 0.0045)], 0x85837f, 2.12, 3.2);
        }
    }
}
/// Baebang (#19100, #31538): white panelled vaults in a row beside the bank,
/// the one over the entrance higher. The limits along the track are those of
/// the mapped building. It stands clear of the mapped sidings, so its depth
/// and height are estimates.
pub fn baebang_hall(b: &Batch, st: &Platform, ground: f64, band: Option<Mat>, name: Option<Mat>) {
    let s = b.course.dir;
    let near = s * (24.4 + gap_at(&b.course, st.d) / 2.);
    let deep = 11.;
    let floor = ground - 0.6;
    let at = |t: f64| st.d + s * t;
    const PANEL: u32 = 0xd9dcdb;
    const JOINT: u32 = 0x8d9496;
    const STONE: u32 = 0xb4b5b1;
    const TEAL: u32 = 0x4d9c99;
    const SHADED: u32 = 0xc3c8c8;
    let front = mat("front-panel");
    let out = |o: f64| near + s * o;
    let slab = |key: Mat, p: f64, q: f64, o: f64, low: f64, high: f64, thick: f64, color: u32| {
        b.box_(key, at((p + q) / 2.), out(o), (low + high) / 2., thick, high - low, q - p, color);
    };
    // Seven pods seen from the square, left to right: width and height.
    let pods = [[6.2, 9.4], [6.2, 9.4], [6.2, 9.4], [6.2, 9.4], [7., 11.4], [9.4, 13.4], [7., 11.4]];
    let gap = (58. - pods.iter().fold(0., |v, p| v + p[0])) / 6.;
    let mut from = -45.;
    for (i, [wide, tall]) in pods.into_iter().enumerate() {
        let (p, q) = (from, from + wide);
        let (main, last) = (i == 5, i == 6);
        let (a, z) = (js::min(at(p), at(q)), js::max(at(p), at(q)));
        from = q + gap;
        let h = ground + tall;
        let y0 = if last { floor } else { ground + if main { 3.7 } else { 2.9 } };
        let belly = ground + tall * 0.42;
        // The front bulges below the middle and leans back towards the top.
        let face = |y: f64| {
            deep - if y > belly {
                2.7 * js::pow((y - belly) / (h - belly), 2.)
            } else {
                1.1 * js::pow((belly - y) / (belly - ground), 2.)
            }
        };
        const ROWS: usize = 8;
        let line: [ProfilePoint; ROWS + 1] = std::array::from_fn(|j| {
            let y = h + (y0 - h) * j as f64 / ROWS as f64;
            P(out(face(y)), y)
        });
        let mut ring = vec![P(near, y0), P(near, h)];
        ring.extend(line);
        b.sweep(Mat::BASE, a, z, &if s > 0. { ring.clone() } else { reversed(&ring) }, PANEL, 3., 6.);
        for d in [a, z] {
            for pair in line.windows(2) {
                let ([u, y, _], [v, w, _]) = (pair[0], pair[1]);
                b.quad(Mat::BASE, b.coord(d, near, w), b.coord(d, v, w), b.coord(d, u, y), b.coord(d, near, y), SHADED, 3.);
                b.quad(Mat::BASE, b.coord(d, near, y), b.coord(d, u, y), b.coord(d, v, w), b.coord(d, near, w), SHADED, 3.);
            }
        }
        // Joints of the square panels.
        for [x, y, _] in &line[1..ROWS] {
            b.box_(Mat::STEEL, (a + z) / 2., x + s * 0.01, *y, 0.05, 0.05, wide, JOINT);
        }
        let cols = if main { 7 } else { 5 };
        for k in 0..=cols {
            for j in 1..line.len() {
                let d = a + 0.03 + (z - a - 0.06) * k as f64 / cols as f64;
                let rib = main && k > 0 && k < cols && j < 5;
                let shift = s * if rib { 0.12 } else { 0. };
                let ([u, y, _], [v, w, _]) = (line[j - 1], line[j]);
                let (r, color, width) = if rib { (0.07, 0x9ba1a2, 0.34) } else { (0.025, JOINT, 0.05) };
                b.rod(Mat::STEEL, b.coord(d, u + shift, y), b.coord(d, v + shift, w), r, color, width);
            }
        }
        if !main && !last {
            // Banded stone below the pods.
            let p = p - if i != 0 { gap } else { 0. };
            slab(front, p, q, (deep - 1.4) / 2., floor, y0, deep - 1.4, STONE);
            slab(Mat::STEEL, p, q, deep - 1.38, ground + 1.5, ground + 1.56, 0.06, 0x8c8d89);
        }
        if i < 6 {
            slab(Mat::STEEL, q, q + gap, (deep - 2.4) / 2., floor, ground + if i < 4 { 8. } else { 9.6 }, deep - 2.4, TEAL);
            for y in js::upto(ground + 3.4, ground + if i < 4 { 7.8 } else { 9.4 }, 1.1) {
                slab(Mat::BASE, q, q + gap, deep - 2.38, y, y + 0.07, 0.06, 0x86bdb8);
            }
        }
        if !main {
            continue;
        }
        // Doors behind two round columns, under a wide canopy.
        let m = (p + q) / 2.;
        slab(front, p - gap, q + gap, (deep - 3.) / 2., floor, y0, deep - 3., 0xc9ccca);
        slab(Mat::STEEL, m - 4.2, m + 4.2, deep - 2.95, ground + 0.05, ground + 3.1, 0.1, 0x2f3f45);
        for k in js::range_to(0., 6.) {
            let t = m - 4.2 + k * 1.4;
            slab(Mat::STEEL, t - 0.04, t + 0.04, deep - 2.87, ground + 0.05, ground + 3.1, 0.08, 0xaab0b1);
        }
        for o in [-3.7, 3.7] {
            b.pole(Mat::BASE, at(m + o), out(deep + 0.6), (floor + ground + 3.4) / 2., 0.62, ground + 3.4 - floor, 0xd2d4d1);
        }
        slab(Mat::BASE, m - 7., m + 7., deep - 0.2, ground + 3.4, ground + 4.1, 6., 0xe1e3e1);
        slab(Mat::PAINT, m - 4.3, m + 4.3, deep + 2.83, ground + 3.44, ground + 4.06, 0.06, 0x2459a8);
        if let Some(band) = band {
            b.face(band, at(m), out(deep + 2.875), ground + 3.75, 4.8, 0.56, s * HALF, WHITE, 0.);
        }
        // Blank panel which carries the letters.
        slab(Mat::BASE, m - 2.7, m + 2.7, deep - 0.35, ground + 4.1, ground + 8.6, 1.1, 0xe0e2df);
        if let Some(name) = name {
            b.face(name, at(m), out(deep + 0.215), ground + 7.6, 4.9, 1.84, s * HALF, WHITE, 0.);
        }
    }
}
/// Bucheon (#24944, #27779, #4335): a tiled wall behind the tracks under the
/// station building. The picture repeats every 48 tiles and is symmetrical.
/// Each run is [first column, last column, bottom row, top row, colour], read
/// from the flower outwards. Tiles are taken as 0.2 m, an estimate.
const RED: u32 = 0xb5483c;
const BROWN: u32 = 0x45332f;
const WINE: u32 = 0x7d3a3c;
const TEAL: u32 = 0x74868a;
const NAVY: u32 = 0x2d4a78;
type Run = ([f64; 4], u32);
#[rustfmt::skip]
const MURAL: [Run; 39] = [
    ([2., 2., 2., 4.], RED),
    ([3., 3., 1., 2.], RED),
    ([4., 8., 1., 1.], RED),
    ([9., 11., 1., 2.], RED),
    ([10., 10., 3., 3.], RED),
    ([12., 13., 0., 1.], RED),
    ([14., 18., 0., 0.], RED),
    ([19., 20., 0., 1.], RED),
    ([21., 24., 2., 2.], RED),
    ([0., 7., 0., 0.], BROWN),
    ([7., 7., -2., -1.], BROWN),
    ([8., 11., -2., -2.], BROWN),
    ([12., 12., -2., -1.], BROWN),
    ([13., 20., -1., -1.], BROWN),
    ([21., 21., -1., 0.], BROWN),
    ([22., 24., 0., 0.], BROWN),
    ([0., 0., 1., 7.], BROWN),
    ([1., 1., 1., 1.], BROWN),
    ([0., 0., 10., 10.], TEAL),
    ([0., 2., 9., 9.], TEAL),
    ([1., 3., 8., 8.], TEAL),
    ([3., 4., 7., 7.], TEAL),
    ([4., 5., 6., 6.], TEAL),
    ([0., 0., 8., 8.], WINE),
    ([1., 1., 7., 7.], WINE),
    ([2., 2., 6., 6.], WINE),
    ([3., 3., 5., 5.], WINE),
    ([10., 10., 5., 5.], WINE),
    ([0., 4., -2., -2.], NAVY),
    ([0., 1., -3., -3.], NAVY),
    ([0., 0., -4., -4.], NAVY),
    ([0., 0., -6., -6.], WINE),
    ([1., 1., -7., -7.], WINE),
    ([0., 0., -8., -8.], WINE),
    ([7., 7., -6., -6.], WINE),
    ([8., 8., -7., -7.], WINE),
    ([9., 9., -8., -8.], WINE),
    ([10., 10., -7., -7.], WINE),
    ([11., 11., -6., -6.], WINE),
];
pub fn bucheon_tiles(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, axis: &dyn Fn(f64) -> f64) {
    let tile = 0.2;
    let base = f + 2.;
    let n = js::max(1., js::floor((z - a) / (48. * tile)));
    let mid = (a + z) / 2.;
    b.sweep_with(
        WALL_SQUARE,
        a,
        z,
        &[P(x - s * 0.03, -1.2), P(x - s * 0.03, f + 4.4)],
        0xd3d2ca,
        0.8,
        8.,
        Sweep { shift: Some(axis), ..Sweep::default() },
    );
    for i in js::range(0., n) {
        let centre = mid + (i - (n - 1.) / 2.) * 48. * tile;
        for ([from, to, low, high], colour) in MURAL {
            for &k in if from == 0. { &[1.][..] } else { &[1., -1.] } {
                let u = if from == 0. { -to } else { from };
                let p = centre + k * (u - 0.5) * tile;
                let q = centre + k * (to + 0.5) * tile;
                b.sweep_with(
                    Mat::BASE,
                    js::min(p, q),
                    js::max(p, q),
                    &[P(x - s * 0.036, base + low * tile), P(x - s * 0.036, base + (high + 1.) * tile)],
                    colour,
                    1.,
                    12.,
                    Sweep { shift: Some(axis), ..Sweep::default() },
                );
            }
        }
    }
}
