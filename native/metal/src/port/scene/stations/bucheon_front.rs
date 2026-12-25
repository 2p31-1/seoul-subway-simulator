//! Bucheon (148): the shopping mall over the tracks, seen from both squares.
//!
//! North side, photograph 28796 (night, 2025): a tiled block with an arched
//! crown, a recess of glass and white bars with a half-round window, a wing of
//! windows on the right and a low row of shops along the whole front. South
//! side, 30895 (undated): a space frame on round posts over the way in. The
//! outline is OSM 191947328. Heights follow the eight storeys on the map; the
//! place of the space frame along the south wall is an estimate.
use super::street_face::{StreetFace, board, cut_letters, drum_post, panels, poster, write};
use crate::canvas::css;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const TILE: u32 = 0xd3d3ce;
const JOINT: u32 = 0x9d9e9a;
const PALE: u32 = 0xe3e4e0;
const DARK: u32 = 0x35444c;
const CREAM: u32 = 0xd2c59c;

/// `half` the length of the hall, `top` its roof above the square.
pub fn bucheon_north(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -1.5;
    let deep = 3.2;
    f.slab(PANEL, [-half, half], [-0.4, 0.05], [low, top - 6.], 0xb9bab6);
    // Tower at the left end.
    let left = [-half, -half + 12.6];
    f.slab(PANEL, left, [0., deep - 0.4], [low, top - 3.4], TILE);
    panels(f, left, deep, [8., top - 3.4], [3., 1.5], TILE, JOINT);
    let tall = poster(b, "bucheon-tall", [256., 1024.], "#23303a", "#e9ecec", &[("부", 0.16, 0.1), ("천", 0.29, 0.1), ("역", 0.42, 0.1), ("쇼", 0.6, 0.1), ("핑", 0.73, 0.1), ("몰", 0.86, 0.1)]);
    f.slab(Mat::STEEL, [left[0] + 3.6, left[0] + 8.4], [deep, deep + 0.3], [12., 29.4], 0x6b7376);
    f.sign(tall, left[0] + 6., deep + 0.32, 20.7, 4.5, 17.);
    // Main block with its flat arch.
    let main = [-half + 12.6, -half + 49.];
    let out = deep + 1.4;
    f.slab(PANEL, main, [0., out - 0.4], [low, top - 2.], TILE);
    panels(f, main, out, [8., top - 2.], [3., 1.5], TILE, JOINT);
    let mid = (main[0] + main[1]) / 2.;
    let wide = (main[1] - main[0]) / 2.;
    let n = 24.;
    let crown = |a: f64| top - 2. + 4.6 * (1. - js::pow((a - mid) / wide, 2.));
    for i in js::range(0., n) {
        let (p, q) = (main[0] + 2. * wide * i / n, main[0] + 2. * wide * (i + 1.) / n);
        f.quad(PANEL, [[p, out, top - 2.], [q, out, top - 2.], [q, out, crown(q)], [p, out, crown(p)]], TILE, 2.4);
        f.quad(PANEL, [[p, -3., crown(p)], [q, -3., crown(q)], [q, out + 0.4, crown(q)], [p, out + 0.4, crown(p)]], PALE, 2.4);
        f.quad(PANEL, [[p, out + 0.4, crown(p) - 0.7], [q, out + 0.4, crown(q) - 0.7], [q, out + 0.4, crown(q)], [p, out + 0.4, crown(p)]], PALE, 2.4);
        f.quad(PANEL, [[p, -3., top - 2.], [q, -3., top - 2.], [q, -3., crown(q)], [p, -3., crown(p)]], TILE, 2.4);
    }
    let name = cut_letters(b, "bucheon-mall", [1024., 160.], &[("부천역사쇼핑몰", 0.52, 0.8, 0.02, 0xf3f5f5)]);
    f.letters(name, mid + 1., out + 0.65, top - 0.4, 17., 2.65, 0.1);
    // Dark trunking behind the white letters keeps them legible by day.
    let edge = cut_letters(b, "bucheon-mall-edge", [1024., 160.], &[("부천역사쇼핑몰", 0.52, 0.8, 0.02, 0x3f4a50)]);
    f.letters(edge, mid + 1.09, out + 0.53, top - 0.49, 17., 2.65, 0.1);
    // Small round heads in a row, windows below them, two columns of bays.
    for i in js::range(0., 5.) {
        let a = mid + (i - 2.) * 4.;
        for j in js::range(0., 8.) {
            let (t, u) = (PI * j / 8., PI * (j + 1.) / 8.);
            let at = |t: f64| [a + 1.2 * js::cos(t), out + 0.03, top - 5.6 + 1.2 * js::sin(t)];
            f.quad(Mat::STEEL, [[a, out + 0.03, top - 5.6], at(t), at(u), [a, out + 0.03, top - 5.6]], DARK, 1.);
        }
    }
    for i in js::range(0., 9.) {
        let a = main[0] + 2.6 + i * (2. * wide - 5.2) / 8.;
        f.slab(Mat::STEEL, [a - 1.3, a + 1.3], [out, out + 0.03], [top - 9., top - 7.4], DARK);
    }
    for a in [main[0] + 6.4, main[1] - 7.4] {
        for i in js::range(0., 4.) {
            let y = 11.6 + i * 4.1;
            f.slab(Mat::STEEL, [a - 1.6, a + 1.6], [out - 0.1, out + 0.45], [y, y + 2.7], 0x8fa1a2);
            f.slab(PANEL, [a - 1.8, a + 1.8], [out - 0.1, out + 0.62], [y + 2.7, y + 3.05], PALE);
            f.slab(Mat::DIM, [a - 1.4, a + 1.4], [out + 0.45, out + 0.46], [y + 2.2, y + 2.5], 0xf3ead2);
            for k in [-0.55, 0.55] {
                f.slab(Mat::STEEL, [a + k - 0.04, a + k + 0.04], [out + 0.45, out + 0.5], [y, y + 2.7], 0xc9d0d0);
            }
        }
    }
    let picture = poster(b, "bucheon-picture", [512., 512.], "#c9c4b6", "#3b3f45", &[("겨울 나들이", 0.3, 0.13), ("따뜻하게", 0.5, 0.13), ("5층 행사장", 0.74, 0.08)]);
    f.slab(Mat::STEEL, [mid - 6.4, mid + 6.4], [out, out + 0.35], [13.6, 24.8], 0x767d80);
    f.sign(picture, mid, out + 0.37, 19.2, 12.4, 10.8);
    // Arched head over the main doors.
    let arch = |a: f64| 7.4 + 2.2 * (1. - js::pow((a - mid) / 7.6, 2.));
    for i in js::range(0., 14.) {
        let (p, q) = (mid - 7.6 + 15.2 * i / 14., mid - 7.6 + 15.2 * (i + 1.) / 14.);
        let v = out + 1.6;
        f.quad(PANEL, [[p, v, arch(p) - 1.7], [q, v, arch(q) - 1.7], [q, v, arch(q)], [p, v, arch(p)]], 0x6d655c, 2.);
        f.quad(PANEL, [[p, out, arch(p)], [q, out, arch(q)], [q, v, arch(q)], [p, v, arch(p)]], 0x8b8379, 2.);
        f.quad(PANEL, [[p, out, arch(p) - 1.7], [q, out, arch(q) - 1.7], [q, v, arch(q) - 1.7], [p, v, arch(p) - 1.7]], 0x8b8379, 2.);
    }
    let over = cut_letters(b, "bucheon-over-doors", [768., 128.], &[("북부역  만남의 문", 0.52, 0.7, 0.04, 0xf4f1e6)]);
    f.letters(over, mid, out + 1.68, 8.3, 8., 1.33, 0.06);
    // Pier between the block and the recess.
    let pier = [main[1], main[1] + 9.4];
    f.slab(PANEL, pier, [0., deep - 0.4], [low, top - 1.], TILE);
    panels(f, pier, deep, [8., top - 1.], [3.1, 1.5], TILE, JOINT);
    let hang = poster(b, "bucheon-hanging", [256., 640.], "#dfe3e6", "#31506a", &[("부천시", 0.2, 0.1), ("문화", 0.45, 0.14), ("축제", 0.62, 0.14), ("10월", 0.85, 0.08)]);
    f.sign(hang, (pier[0] + pier[1]) / 2., deep + 0.05, 20.6, 4.8, 12.);
    // Recess: glass behind white bars, the half-round window and its gable.
    let bay = [pier[1], half - 22.4];
    let centre = (bay[0] + bay[1]) / 2.;
    let head = top - 6.4;
    f.slab(Mat::STEEL, bay, [0.05, 0.3], [8., head], 0x2f4148);
    for y in js::upto(9.4, head, 1.75) {
        f.slab(Mat::PAINT, bay, [0.3, 0.62], [y, y + 0.22], PALE);
    }
    for i in js::range_to(0., 9.) {
        let a = bay[0] + (bay[1] - bay[0]) * i / 9.;
        f.slab(Mat::STEEL, [a - 0.05, a + 0.05], [0.3, 0.42], [8., head], 0x9ca6a8);
    }
    let r = 5.6;
    let m = 18.;
    let ring = |t: f64, r: f64, v: f64| [centre + r * js::cos(t), v, 9.4 + r * js::sin(t)];
    for i in js::range(0., m) {
        let (t, u) = (PI * i / m, PI * (i + 1.) / m);
        f.quad(Mat::STEEL, [[centre, 1., 9.4], ring(t, r, 1.), ring(u, r, 1.), [centre, 1., 9.4]], 0x4d6a75, 1.);
        f.quad(PANEL, [ring(t, r, 1.4), ring(u, r, 1.4), ring(u, r + 1.1, 1.4), ring(t, r + 1.1, 1.4)], PALE, 1.);
        f.quad(PANEL, [ring(t, r + 1.1, 0.3), ring(u, r + 1.1, 0.3), ring(u, r + 1.1, 1.4), ring(t, r + 1.1, 1.4)], PALE, 1.);
        f.rod(ring(t, 2.4, 1.05), ring(u, 2.4, 1.05), 0.07, PALE);
        if i % 3. == 0. && i > 0. {
            f.rod([centre, 1.05, 9.4], ring(t, r, 1.05), 0.07, PALE);
        }
    }
    // Crown with a drum of glass and the name of the station.
    f.slab(PANEL, [centre - 8.6, centre + 8.6], [0.1, 1.], [head, head + 1.4], PALE);
    for i in js::range(0., m) {
        let (t, u) = (PI * i / m, PI * (i + 1.) / m);
        let at = |t: f64, r: f64, v: f64| [centre + r * js::cos(t), v, head + 1.4 + r * js::sin(t) * 0.9];
        f.quad(Mat::STEEL, [at(t, 4.6, 0.6), at(u, 4.6, 0.6), at(u, 4.6, -6.), at(t, 4.6, -6.)], 0x55717b, 1.);
        f.quad(Mat::STEEL, [[centre, 0.6, head + 1.4], at(t, 4.6, 0.6), at(u, 4.6, 0.6), [centre, 0.6, head + 1.4]], 0x4d6a75, 1.);
        f.quad(PANEL, [at(t, 4.6, 0.8), at(u, 4.6, 0.8), at(u, 5.3, 0.8), at(t, 5.3, 0.8)], PALE, 1.);
    }
    let station = cut_letters(b, "bucheon-station", [768., 320.], &[("부천역", 0.34, 0.6, 0.12, 0xf3f5f5), ("Bucheon Station 富川驛", 0.84, 0.22, 0., 0xf3f5f5)]);
    f.letters(station, centre, 1.12, head + 3.3, 8.6, 3.6, 0.2);
    // Right wing: pale frame, a column of glass at the corner.
    let right = [half - 22.4, half];
    f.slab(PANEL, right, [0., deep - 0.4], [low, top - 3.4], TILE);
    panels(f, right, deep, [8., top - 3.4], [3.2, 1.5], TILE, JOINT);
    f.slab(PANEL, right, [deep - 0.6, deep + 0.4], [top - 3.4, top - 2.7], PALE);
    for i in js::range(0., 6.) {
        let y = 9.6 + i * 3.75;
        if y + 2.6 > top - 3.8 {
            break;
        }
        f.slab(Mat::STEEL, [right[0] + 9.6, right[0] + 18.], [deep, deep + 0.04], [y, y + 2.5], DARK);
        for a in js::through(right[0] + 9.6, right[0] + 18., 2.1) {
            f.slab(Mat::PAINT, [a - 0.05, a + 0.05], [deep, deep + 0.12], [y, y + 2.5], 0xc6cccb);
        }
        f.slab(Mat::STEEL, [right[0] + 1.6, right[0] + 6.4], [deep, deep + 0.04], [y, y + 2.5], 0x46575f);
    }
    f.glazing([right[1] - 3.4, right[1] - 0.2], deep + 0.12, [8., top - 4.], [1.6, 3.75], 0x55717b, 0xc6cccb);
    // Low row of shops with a white eave and a brown band.
    let shops = [pier[0] - 1., half];
    let v = 8.4;
    f.slab(PANEL, shops, [deep, v + 1.4], [7.4, 8.], PALE);
    f.slab(PANEL, shops, [deep, v], [6.4, 7.4], 0xc8c8c2);
    f.slab(PANEL, shops, [deep, v + 0.4], [4.7, 6.4], 0x6b5b4e);
    let signs: [(&str, &str, &str); 6] = [
        ("빵 굽는 집", "#b5472f", "#fff3dc"), ("부천 안경", "#2b5a4c", "#f4f4ea"), ("여행 가방", "#30435f", "#f0f3f6"),
        ("국수 한 그릇", "#c98a2c", "#2d241a"), ("꽃과 화분", "#6b7f3a", "#f7f7ec"), ("커피 볶는 날", "#3d2f28", "#f1dfc4"),
    ];
    let every = (shops[1] - shops[0]) / 12.;
    for i in js::range_to(0., 12.) {
        let a = shops[0] + i * every;
        f.slab(PANEL, [a - 0.45, a + 0.45], [v - 0.5, v + 0.2], [low, 4.7], 0xb9b4a9);
        if i == 12. {
            break;
        }
        let m = a + every / 2.;
        f.slab(Mat::STEEL, [a + 0.45, a + every - 0.45], [v - 1., v - 0.9], [low, 4.7], 0x40494c);
        f.slab(Mat::DIM, [m - every * 0.36, m + every * 0.36], [v - 0.9, v - 0.88], [0.7, 3.4], 0xf0dfba);
        for k in [-0.18, 0.18] {
            f.slab(Mat::STEEL, [m + every * k - 0.04, m + every * k + 0.04], [v - 0.9, v - 0.8], [0., 4.7], 0xaeb5b5);
        }
        if i % 2. == 0. {
            let (text, ground, ink) = signs[(i / 2.) as usize];
            let key = poster(b, &format!("bucheon-shop-{i}"), [768., 160.], ground, ink, &[(text, 0.53, 0.6)]);
            f.sign(key, m + every / 2., v + 0.43, 5.55, 6., 1.25);
        }
    }
    for a in [mid - 5., mid, mid + 5.] {
        f.doorway([a - 2.1, a + 2.1], out + 0.05, 3., 0xb7bdbe);
    }
    f.glazing([mid - 7.4, mid + 7.4], out + 0.04, [3.1, 6.2], [1.85, 1.5], DARK, 0xaeb5b5);
    square(f, half, v);
}

/// Timber deck, planters and lamps before the shops.
fn square(f: &StreetFace, half: f64, from: f64) {
    let worn = f.worn();
    f.pave(worn, [-half, half], [3., from + 9.], 0xb5b1a8, 3., 0.);
    f.pave(worn, [-34., 44.], [from + 9., 92.], 0x86725f, 3., 0.);
    for a in js::through(-34., 44., 1.95) {
        f.pave(Mat::BASE, [a, a + 0.06], [from + 9., 92.], 0x4d4238, 2., 0.01);
    }
    for (a, v) in [(-20., 30.), (6., 34.), (30., 30.), (-12., 62.), (22., 64.)] {
        if !f.free(a, v, 2.) {
            continue;
        }
        let y = f.ground(a, v);
        f.slab(PANEL, [a - 1.5, a + 1.5], [v - 0.75, v + 0.75], [y - 0.2, y + 0.8], 0xd8d6cd);
        super::hall_garden::planting(f.b, 148. + a, 40, 0.8, 0., |p, q| f.at(a - 1.35 + 2.7 * p, v - 0.6 + 1.2 * q, y + 0.78));
        f.pole(Mat::STEEL, a + 4., v, [y, y + 6.4], 0.11, 0x5f86a6);
        for s in [-1., 1.] {
            f.rod([a + 4., v, y + 6.2], [a + 4. + s * 1.5, v, y + 6.7], 0.05, 0xd7dbdb);
            f.box_(Mat::STEEL, a + 4. + s * 1.75, v, y + 6.72, 0.8, 0.14, 0.34, 0xd7dbdb);
            f.box_(Mat::LAMP, a + 4. + s * 1.75, v, y + 6.64, 0.6, 0.03, 0.26, 0xfff2d8);
        }
    }
}

/// Space frame over the southern way in, `m` its middle along the wall.
pub fn bucheon_south(f: &StreetFace, m: f64) {
    let b = f.b;
    let (half, deep) = (15., 11.);
    let (low, high) = (7.2, 9.);
    let cell = 2.5;
    let (n, k) = (2. * half / cell, js::floor(deep / cell));
    let bar = |p: [f64; 3], q: [f64; 3]| f.rod(p, q, 0.045, CREAM);
    // Lower grid on whole steps, upper grid shifted by half a cell.
    let foot = |i: f64, j: f64| [m - half + i * cell, 0.4 + j * cell, low];
    let head = |i: f64, j: f64| [m - half + (i + 0.5) * cell, 0.4 + (j + 0.5) * cell, high];
    for i in js::range_to(0., n) {
        for j in js::range_to(0., k) {
            if i < n {
                bar(foot(i, j), foot(i + 1., j));
            }
            if j < k {
                bar(foot(i, j), foot(i, j + 1.));
            }
            if i < n && j < k {
                for (p, q) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
                    bar(foot(i + p, j + q), head(i, j));
                }
                if i + 1. < n {
                    bar(head(i, j), head(i + 1., j));
                }
                if j + 1. < k {
                    bar(head(i, j), head(i, j + 1.));
                }
            }
        }
    }
    let far = 0.4 + k * cell + 0.6;
    f.slab(Mat::PAINT, [m - half - 0.6, m + half + 0.6], [0., far], [high + 0.05, high + 0.15], 0xe4dcc0);
    for (u, v) in [([m - half - 0.8, m + half + 0.8], [far, far + 0.2]), ([m - half - 0.8, m - half - 0.6], [0., far]), ([m + half + 0.6, m + half + 0.8], [0., far])] {
        f.slab(Mat::PAINT, u, v, [high - 0.35, high + 0.4], 0x4c4f51);
    }
    for a in [m - half + 1.2, m, m + half - 1.2] {
        let v = far - 2.4;
        if f.free(a, v, 1.) {
            drum_post(f, a, v, [f.ground(a, v) - 0.5, low - 0.6], 0.55, 0xb9bab6);
            for (p, q) in [(-1.25, -1.25), (1.25, -1.25), (-1.25, 1.25), (1.25, 1.25)] {
                bar([a, v, low - 0.6], [a + p, v + q, low]);
            }
        }
    }
    let key = board(b, "bucheon-south-way-in", [1536., 224.], 0.8, |p, w, h| {
        p.set_fill_style(css("#2f7cba"));
        p.fill_rect(0., 0., w * 0.42, h);
        p.set_fill_style(css("#70777b"));
        p.fill_rect(w * 0.42, 0., w * 0.58, h);
        write(p, "부천역", [60., h * 0.42], h * 0.5, "#ffffff", w * 0.2);
        write(p, "Bucheon Stn. 富川驛", [62., h * 0.8], h * 0.17, "#ffffff", w * 0.24);
        write(p, "2 출입구", [w * 0.27, h * 0.42], h * 0.26, "#ffffff", w * 0.13);
        write(p, "매장 입구", [w * 0.55, h * 0.52], h * 0.52, "#f4f0e4", w * 0.36);
    });
    let (y, v) = (low - 0.75, far - 0.9);
    f.box_(Mat::PAINT, m - 1., v, y, 11.3, 1.75, 0.35, 0x33383b);
    f.sign(key, m - 1., v + 0.19, y, 11., 1.6);
    for a in [m - 5.6, m - 1., m + 3.6] {
        f.rod([a, v, low], [a, v, y + 0.8], 0.05, 0x4c4f51);
    }
    // Way in: a dark mouth between concrete piers with doors at its back.
    f.slab(Mat::STEEL, [m - 9., m + 9.], [0.05, 0.12], [-0.6, 5.6], 0x262c2f);
    for a in [m - 6., m, m + 6.] {
        f.doorway([a - 2.2, a + 2.2], 0.16, 2.9, 0xb7bdbe);
    }
    f.slab(PANEL, [m - 9.6, m + 9.6], [0., 0.7], [5.4, 7.], 0xb9bab6);
    for a in [m - 9.2, m - 3., m + 3., m + 9.2] {
        f.slab(PANEL, [a - 0.5, a + 0.5], [0., 0.8], [-0.8, 5.5], 0xb9b7af);
    }
    let worn = f.worn();
    f.pave(worn, [m - 34., m + 34.], [0.4, 40.], 0xbcb9b1, 3., 0.);
}
