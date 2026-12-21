//! src/scene/gwangmyeong.ts
use super::station_survey::{station_survey, Survey};
use crate::canvas::{canvas_map, css, Font, Pen, Stack};
use crate::course::Platform;
use crate::js;
use crate::material::{mat, Mat};
use crate::scene::geometry::{Batch, Sweep, HALF, P, PI, WHITE as NO_TINT};
use crate::scene::open_station::{Apron, Bench};
use crate::scene::signs::Signs;
use crate::scene::turnout::rail_centre;
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
const APPLE: Stack = &["Apple SD Gothic Neo", "sans-serif"];

// OSM ways 167713999, 167719091, 168404940 and 168405060. The shuttle
// stop_position nodes are 121.6 m apart along the line. Both fall on the
// outside roads, with the KTX islands and the two through roads in between.
// Fixed east-to-west order: 5, 2, 4, through pair, 3, 1, 6.
const AXES: [f64; 8] = [0., 3.8, 21.4, 27.1, 32.4, 39.6, 58., 61.7];
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub center: f64,
    pub tracks: [f64; 8],
    pub start: f64,
    pub end: f64,
}
pub fn gwangmyeong_layout(d: f64, dir: f64) -> Layout {
    let center = d + (if dir == 1. { -65. } else { -56.6 });
    let tracks = AXES.map(|x| if dir == 1. { x } else { 61.7 - x });
    Layout { center, tracks, start: center - 222.5, end: center + 222.5 }
}

const WHITE: u32 = 0xdce0df;
const GREEN: u32 = 0x378a7c;
const NAVY: u32 = 0x1e477a;
fn track_hall(b: &Batch, &Layout { start, end, center, tracks }: &Layout) {
    let gauge = rail_centre(1.435);
    b.sweep(Mat::CEMENT, start, end, &[P(-14., -0.47), P(76., -0.47)], 0x74767a, 2.8, 3.2);
    // The outer two running tracks continue through the ordinary way batches.
    for &x in &tracks[1..7] {
        b.sweep(
            Mat::STONE,
            start,
            end,
            &[P(x - 1.79, -0.38), P(x - 1.32, -0.261), P(x + 1.32, -0.261), P(x + 1.79, -0.38)],
            0x89888a,
            1.4,
            3.2,
        );
        let near = x < 5.;
        for d in js::upto(start + 0.3, end, 0.625) {
            b.box_(Mat::SLEEPER, d, x, -0.212, 2.47, 0.124, 0.248, 0x888580);
            if near {
                for q in [x - gauge, x + gauge] {
                    b.box_(Mat::RUBBER, d, q, -0.147, 0.302, 0.024, 0.187, 0x312f2e);
                    for s in [-1., 1.] {
                        b.box_(Mat::GRIME, d, q + s * 0.093, -0.112, 0.047, 0.053, 0.112, 0x875f42);
                    }
                }
            }
        }
        for q in [x - gauge, x + gauge] {
            b.sweep(
                Mat::GRIME,
                start,
                end,
                &[
                    P(q - 0.064, -0.15),
                    P(q - 0.013, -0.11),
                    P(q - 0.013, -0.02),
                    P(q + 0.013, -0.02),
                    P(q + 0.013, -0.11),
                    P(q + 0.064, -0.15),
                ],
                0x80503a,
                1.,
                3.2,
            );
            b.sweep(
                Mat::CHROME,
                start,
                end,
                &[P(q - 0.0335, -0.024), P(q - 0.032, 0.), P(q + 0.032, 0.), P(q + 0.0335, -0.024)],
                0xd8d7cf,
                1.,
                3.2,
            );
        }
    }
    // The through pair is isolated from the platform roads by concrete
    // parapets capped with blue acoustic panels.
    for i in [2., 4.] {
        let x = (tracks[i as usize] + tracks[(i + 1.) as usize]) / 2.;
        b.sweep(
            Mat::CEMENT,
            start,
            end,
            &[P(x - 0.16, -0.47), P(x - 0.16, 1.62), P(x + 0.16, 1.62), P(x + 0.16, -0.47)],
            0x96958b,
            2.,
            3.2,
        );
        b.sweep(
            Mat::PAINT,
            start,
            end,
            &[P(x - 0.085, 1.62), P(x - 0.085, 2.15), P(x + 0.085, 2.15), P(x + 0.085, 1.62)],
            NAVY,
            1.,
            3.2,
        );
        for d in js::upto(start, end, 4.2) {
            b.box_(Mat::STEEL, d, x, 1.895, 0.2, 0.57, 0.074, 0x969698);
        }
    }
    hall_wires(b, &Layout { start, end, center, tracks });
}

pub fn hall_wires(b: &Batch, &Layout { start, end, center, tracks }: &Layout) {
    // Twin cantilevers spring from the island edges and the centre barriers.
    let shuttle = |x: f64| x == tracks[0] || x == tracks[7];
    let height = |x: f64| if shuttle(x) { b.course.line.train.wire } else { 5.08 };
    for x in tracks {
        let h = height(x);
        // The outer commuter roads meet the banked approach wire at both
        // ends. The six intercity roads retain their higher contact line.
        b.sweep_with(
            Mat::STEEL,
            start,
            end,
            &[P(-0.013, h + 0.021), P(0., h), P(0.013, h + 0.021)],
            0x564c45,
            1.,
            2.,
            Sweep { shift: Some(&|_| x), banked: shuttle(x), ..Default::default() },
        );
        b.sweep(Mat::STEEL, start, end, &[P(x - 0.013, 6.18), P(x, 6.201), P(x + 0.013, 6.18)], 0x564c45, 1., 3.2);
        for j in (-37..=37).map(f64::from) {
            let d = center + j * 6.;
            let roll = if shuttle(x) { b.frame(d).roll * b.course.layout_sign(d) } else { 0. };
            b.rod(
                Mat::STEEL,
                b.coord(d, x - h * js::sin(roll), h * js::cos(roll) + 0.011),
                b.coord(d, x, 6.19),
                0.007,
                0x575854,
                0.,
            );
        }
    }
    for i in js::upto(0., 8., 2.) {
        let x = tracks[i as usize];
        let y = tracks[(i + 1.) as usize];
        let side = js::sign(y - x);
        let q = if i == 0. {
            y + side * 3.39
        } else {
            if i == 6. {
                x - side * 3.39
            } else {
                (x + y) / 2.
            }
        };
        for j in (-7..=7).map(f64::from) {
            let d = center + j * 30.;
            b.pole(Mat::BASE, d, q, 3.25, 0.105, 6.94, 0x919495);
            for a in [x, y] {
                b.rod(Mat::STEEL, b.coord(d, q, 6.48), b.coord(d, a, 6.48), 0.054, 0x858483, 0.095);
                let h = height(a);
                let roll = if shuttle(a) { b.frame(d).roll * b.course.layout_sign(d) } else { 0. };
                b.rod(
                    Mat::STEEL,
                    b.coord(d, q, 5.9),
                    b.coord(d, a - h * js::sin(roll), h * js::cos(roll) + 0.011),
                    0.026,
                    0x888688,
                    0.,
                );
                b.box_(Mat::RUBBER, d, a, 6.345, 0.11, 0.32, 0.115, 0x6c5948);
            }
        }
    }
}

// Wayfinding reconstructed from the blue overhead blades in the station
// photographs. Keep these specific to this hall and release them with it.
const BLADE: &str = "gwangmyeong-platform-";
fn blade(b: &Batch, n: usize) -> Mat {
    let name = format!("{BLADE}{n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(640., 104., |g, w, h| paint_blade(g, w, h, n))), 0.92);
    }
    b.own_sign(key);
    key
}
fn paint_blade(g: &Pen, w: f64, h: f64, n: usize) {
    let text = [
        "",
        "서울 · 용산 방면",
        "부산 · 광주 · 목포 방면",
        "서울 · 용산 방면",
        "부산 · 광주 · 목포 방면",
        "광명행 전철 내리는 곳",
        "영등포행 셔틀전철",
    ];
    g.set_fill_style(css("#123e7c"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#ffdc52"));
    g.set_font(Font::new(SANS, 700, 82.));
    g.fill_text(&n.to_string(), 24., 81., None);
    g.set_fill_style(css("#fff"));
    g.fill_rect(90., 10., 3., h - 20.);
    g.set_font(Font::new(APPLE, 700, 48.));
    g.fill_text(text[n], 115., 70., 505.);
}

fn platform(b: &Batch, hall: &Layout, l: f64, r: f64, h: f64, numbers: &[f64], labels: &Signs, bench: Bench, survey: Survey) {
    let &Layout { start, end, center, .. } = hall;
    let x = (l + r) / 2.;
    let shuttle = numbers.len() == 1;
    b.sweep(Mat::CEMENT, start, end, &[P(l, -0.46), P(l, h - 0.16), P(r, h - 0.16), P(r, -0.46)], 0xaaa99f, 2.3, 3.2);
    b.sweep(Mat::GRANITE, start, end, &[P(l, h - 0.17), P(l, h), P(r, h), P(r, h - 0.17)], if shuttle { survey.floor.unwrap_or(0xe7e4df) } else { 0xe7e4df }, 2., 3.2);
    for d in [start, end] {
        b.box_(Mat::CEMENT, d, x, h * 0.5 - 0.24, r - l, h + 0.48, 0.11, 0x9f9e98);
    }
    let edges = if shuttle { vec![if x < 0. { 1. } else { -1. }] } else { vec![-1., 1.] };
    for (i, &s) in edges.iter().enumerate() {
        let i = i as f64;
        let edge = if s < 0. { l } else { r };
        let sign = blade(b, numbers[i as usize] as usize);
        let q = edge - s * 0.52;
        b.sweep(Mat::BUMPS, start, end, &[P(q - 0.143, h + 0.013), P(q + 0.143, h + 0.013)], 0xffdf72, 0.28, 3.2);
        b.sweep(Mat::PAINT, start, end, &[P(edge - s * 0.03, h + 0.008), P(edge - s * 0.18, h + 0.008)], 0xdedcd6, 1., 3.2);
        b.sweep(Mat::REFLECTION, start, end, &[P(edge - s * 1.4, h + 0.018), P(edge - s * 2.8, h + 0.018)], 0xbdd4e4, 1.7, 3.2);
        for j in (-4..=4).map(f64::from) {
            let d = center + j * 44. + 8.;
            let a = edge - s * 2.48;
            b.pole(Mat::STEEL, d, a, h + 1.51, 0.063, 3., 0x606872);
            b.box_(Mat::PAINT, d, a, h + 3., 3.2, 0.554, 0.139, NAVY);
            for k in [-1., 1.] {
                b.face(sign, d - k * 0.071, a, h + 3., 3.14, 0.512, if k == 1. { 0. } else { PI }, NO_TINT, 0.);
            }
        }
    }
    for j in (-36..=36).map(f64::from) {
        let d = center + j * 6.;
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d, x + k * 1.66, h + 0.005, 1.13, 0.008, 1.13, 0x838881);
        }
    }
    if !shuttle {
        return;
    }
    let side = if x < 0. { 1. } else { -1. };
    let wall = if side > 0. { l } else { r };
    b.sweep(Mat::TILE, start, end, &[P(wall, h), P(wall, 7.83)], survey.tile.unwrap_or(0xdddcd6), 1.6, 3.2);
    b.sweep(Mat::PAINT, start, end, &[P(wall + side * 0.04, h + 2.32), P(wall + side * 0.04, h + 2.49)], NAVY, 1., 3.2);
    for j in (-5..=5).map(f64::from) {
        let d = center + j * 36.;
        let post = wall + side * 0.083;
        b.box_(Mat::STEEL, d, post, h + 1.79, 0.135, 0.91, 4.18, 0x545965);
        b.face(labels.name_for(side < 0.), d, post + side * 0.071, h + 1.79, 4.1, 0.84, side * HALF, NO_TINT, 0.);
        if js::abs(j) <= 2. {
            bench(d + 9., wall + side * 1.65, side);
        }
        let map = j % 2. == 0.;
        let w = if map { 2.2 } else { 1.42 };
        b.box_(Mat::PAINT, d + 14., post, h + 1.72, 0.14, 1.45, w + 0.08, 0x555859);
        b.face(
            if map { labels.map } else { labels.ads[(js::abs(j) % 4.) as usize] },
            d + 14.,
            post + side * 0.073,
            h + 1.72,
            w,
            1.34,
            side * HALF,
            NO_TINT,
            0.,
        );
        if js::abs(j) <= 3. {
            b.pole(Mat::STEEL, d - 6., wall + side * 1.02, h + 0.41, 0.248, 0.82, 0xd3d4d1);
            b.pole(Mat::RUBBER, d - 6., wall + side * 1.02, h + 0.823, 0.192, 0.016, 0x292c32);
        }
    }
}

// Six transverse links, steel stringers and green-tinted glass balustrades.
// Ramp pitch and column bays are estimates from the interior photographs.
fn links(b: &Batch, center: f64, platforms: &[[f64; 3]], labels: &Signs, survey: Survey) {
    let deck = 8.64;
    for j in [-5., -3., -1., 1., 3., 5.] {
        let d = center + j * 25.;
        b.box_(Mat::CEMENT, d, 30.85, deck - 0.44, 90., 0.88, 6.25, 0xcccdcb);
        for s in [-1., 1.] {
            let a = d + s * 3.13;
            let stairs = js::abs(j) > 1. && s == -js::sign(j);
            let lift = js::abs(j) == 1. && s == 1.;
            let openings: Vec<f64> =
                if stairs || lift { platforms.iter().map(|[l, r, _]| (l + r) / 2.).collect() } else { vec![] };
            let hw = if lift { 1.62 } else { 1.36 };
            let mut l = -14.;
            for end in openings.into_iter().chain([75.9 + hw]) {
                let r = end - hw;
                let w = r - l;
                let x = (l + r) / 2.;
                b.box_(Mat::GLASS, a, x, deck + 0.65, w, 1.29, 0.08, 0x54b49e);
                b.box_(Mat::BASE, a, x, deck + 1.29, w, 0.089, 0.09, GREEN);
                b.box_(Mat::PAINT, a, x, deck + 0.94, w, 0.076, 0.092, 0xf6ce47);
                let count = js::ceil(w / 2.24);
                for k in js::range_to(0., count) {
                    b.box_(Mat::BASE, a, l + w * k / count, deck + 0.6, 0.061, 1.41, 0.113, GREEN);
                }
                l = end + hw;
            }
            b.box_(Mat::STEEL, a, 30.85, deck - 0.48, 90., 0.15, 0.128, 0x8d9494);
        }
        for &[l, r, h] in platforms {
            let x = (l + r) / 2.;
            for side in [-1., 1.] {
                let q = x + side * 2.8;
                b.pole(Mat::BASE, d, q, (h + deck) / 2., 0.355, deck - h, if h > 0.57 { survey.post_color.unwrap_or(WHITE) } else { WHITE });
                b.pole(Mat::STEEL, d, q, h + 0.162, 0.399, 0.324, 0xa0a3a4);
            }
            if js::abs(j) == 1. {
                b.box_(Mat::GLASS, d + 6., x, h + 5.45, 3.31, 10.9, 5.75, 0x95bdb6);
                for a in [-1., 1.] {
                    for k in [-1., 1.] {
                        b.box_(Mat::STEEL, d + 6. + a * 2.83, x + k * 1.62, h + 5.45, 0.178, 10.9, 0.172, 0x9a9d9d);
                    }
                }
                for y in [h + 0.31, h + 2.52, deck, deck + 2.52] {
                    b.box_(Mat::STEEL, d + 6., x, y, 3.38, 0.175, 5.77, 0x92999b);
                }
                b.box_(Mat::STEEL, d + 8.89, x, h + 1.13, 1.72, 2.25, 0.12, 0xb2b8b4);
                b.box_(Mat::RUBBER, d + 8.96, x, h + 1.13, 0.031, 2.25, 0.03, 0x424444);
                continue;
            }
            let sign = js::sign(j);
            let foot = d - sign * 18.1;
            let top = d - sign * 3.15;
            let count = 46.;
            for k in js::range(0., count) {
                let a = foot + (top - foot) * (k + 0.5) / count;
                let y = h + (deck - h) * (k + 1.) / count;
                b.box_(Mat::BASE, a, x, y - 0.139, 2.69, 0.276, 0.346, 0x9da1a2);
                b.box_(Mat::STEEL, a - sign * 0.14, x, y, 2.68, 0.018, 0.043, WHITE);
            }
            for s in [-1., 1.] {
                let q = x + s * 1.36;
                for (y, width, key, color) in
                    [(-0.234, 0.355, Mat::BASE, WHITE), (0.56, 0.533, Mat::GLASS, 0x5bb3a8), (1.14, 0.058, Mat::RUBBER, 0x33383c)]
                {
                    b.rod(key, b.coord(foot, q, h + y), b.coord(top, q, deck + y), width, color, 0.133);
                }
            }
            b.box_(Mat::PAINT, foot - sign * 0.78, x, h + 2.61, 2.87, 0.596, 0.12, 0x172a3f);
            b.face(labels.exit, foot - sign * 0.85, x, h + 2.61, 2.76, 0.548, if sign > 0. { 0. } else { PI }, NO_TINT, 0.);
            for k in [-1., 1.] {
                b.pole(Mat::STEEL, foot - sign * 0.78, x + k * 1.36, h + 1.21, 0.044, 2.42, 0x536071);
            }
        }
    }
}

// The central barrel vault spans the tracks. The two lower side galleries
// sit over the outside platforms, behind the steel lattice on each side.
// OSM building 371375388, 307 m. Steel and glazing proportions follow
// commons.wikimedia.org/wiki/File:Korail_Gwangmyeong_Station-Interior.JPG
// and File:Two_KTX_trains_and_two_metro_trains_in_Gwangmyeong_Station.JPG.
fn atrium(b: &Batch, &Layout { start, end, center, .. }: &Layout) {
    let a = center - 153.5;
    let z = center + 153.5;
    let axis = 30.85;
    let sky = mat("gwangmyeong-glazing");
    if !b.kit.has(sky) {
        b.kit.set("gwangmyeong-glazing", b.kit.material(Mat::LIGHT).plain_copy());
    }
    let y = |u: f64| 34.8 - 0.00845 * u * u;
    for i in (-8..8).map(f64::from) {
        let u = i * 5.;
        let v = u + 5.;
        let key = if js::abs(u + 2.5) < 21. { sky } else { Mat::PAINT };
        b.sweep(key, a, z, &[P(axis + u, y(u)), P(axis + v, y(v))], if key == sky { 0xeffaff } else { 0x91999c }, 1., 6.);
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(axis + u - 0.09, y(u)), P(axis + u - 0.09, y(u) - 0.43), P(axis + u + 0.09, y(u) - 0.43)],
            WHITE,
            1.,
            6.,
        );
        if key == sky {
            let h = (y(u) + y(v)) / 2.;
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(axis + u + 2.5, h), P(axis + u + 2.5, h - 0.2), P(axis + u + 2.6, h - 0.2)],
                0xa3a6a4,
                1.,
                6.,
            );
            for k in (1..80).map(f64::from) {
                if k % 4. != 0. {
                    b.rod(
                        Mat::BASE,
                        b.coord(a + k * 307. / 80., axis + u, y(u) - 0.1),
                        b.coord(a + k * 307. / 80., axis + v, y(v) - 0.1),
                        0.059,
                        0x95999b,
                        0.109,
                    );
                }
            }
        }
    }
    for j in (-10..=10).map(f64::from) {
        let d = center + j * 15.35;
        for i in (-8..8).map(f64::from) {
            let u = i * 5.;
            let v = u + 5.;
            let p = b.coord(d, axis + u, y(u) - 0.31);
            let q = b.coord(d, axis + v, y(v) - 0.31);
            let w = b.coord(d, axis + u + 2.5, y(u + 2.5) - 1.96);
            b.rod(Mat::BASE, p, q, 0.163, WHITE, 0.);
            b.rod(Mat::BASE, b.coord(d, axis + u, y(u) - 1.95), b.coord(d, axis + v, y(v) - 1.95), 0.118, WHITE, 0.);
            b.rod(Mat::BASE, p, w, 0.079, WHITE, 0.);
            b.rod(Mat::BASE, w, q, 0.079, WHITE, 0.);
        }
        for s in [-1., 1.] {
            // Rows of columns stay behind the escalator handrails. A short
            // corbel carries the arch foot inboard of the lower gallery.
            let q = axis + s * 41.65;
            b.pole(Mat::BASE, d, q, 11.6, 0.44, 22.2, WHITE);
            b.pole(Mat::STEEL, d, q, 1.36, 0.5, 0.61, 0xa2a4a4);
            b.rod(Mat::BASE, b.coord(d, q, 17.86), b.coord(d, axis + s * 40., y(40.) - 0.14), 0.234, WHITE, 0.);
            for t in [-1., 1.] {
                b.rod(Mat::BASE, b.coord(d, q, 13.27), b.coord(d, q + t * 3.44, 19.81), 0.25, WHITE, 0.);
            }
            b.box_(Mat::BASE, d, q - s * 1.36, 7.34, 2.72, 0.123, 0.344, 0x656e77);
            b.box_(Mat::STRIP, d, q - s * 1.86, 7.22, 1.67, 0.143, 0.298, 0xfffce4);
            if j < 10. {
                for t in [-1., 1.] {
                    b.rod(Mat::BASE, b.coord(d, q, 17.62 + t * 3.29), b.coord(d + 15.35, q, 17.62 - t * 3.29), 0.126, WHITE, 0.);
                }
            }
        }
    }
    for s in [-1., 1.] {
        let q = axis + s * 40.;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(q - s * 0.38, 13.3), P(q - s * 0.38, 14.2), P(q + s * 8., 14.2), P(q + s * 8., 21.7), P(q, 21.7)],
            WHITE,
            1.,
            6.,
        );
        b.sweep(Mat::PAINT, a, z, &[P(q - s * 0.396, 13.48), P(q - s * 0.396, 14.17)], NAVY, 1., 6.);
        b.sweep(Mat::GLASS, a, z, &[P(q + s * 3., 8.51), P(q + s * 3., 13.3)], 0xbadae3, 1., 6.);
        b.sweep(sky, a, z, &[P(q + s * 7., 8.5), P(q + s * 7., 13.3)], 0xa9c6d1, 1., 6.);
        b.sweep(Mat::STEEL, a, z, &[P(q + s * 1.65 - 0.15, 17.45), P(q + s * 1.65 + 0.12, 17.69)], 0xbbbbbb, 1., 6.);
        for d in js::through(a, z, 4.) {
            b.box_(Mat::BASE, d, q + s * 3., 10.94, 0.25, 4.85, 0.22, WHITE);
        }
        let face = if s < 0. { a } else { z };
        // The platform continues under the low concrete end decks. The curtain
        // wall closes only the space above them, keeping the track mouths open.
        b.box_(Mat::CEMENT, face + s * (222.5 - 153.5) / 2., axis, 8.18, 90., 1.24, 69., 0xb6b6af);
        for k in (-10..=10).map(f64::from) {
            let h = y(k * 4.) - 8.8;
            b.box_(sky, face + s * 0.2, axis + k * 4., 8.8 + h / 2., 4.01, h, 0.15, 0xc2d5dd);
            b.box_(Mat::BASE, face, axis + k * 4., 8.8 + h / 2., 0.14, h, 0.19, 0x838d91);
        }
        for k in (0..=12).map(f64::from) {
            let h = 9.5 + k * 2.;
            let w = js::sqrt((34.8 - h) / 0.00845);
            b.box_(Mat::BASE, face, axis, h, js::min(85., w * 2.), 0.115, 0.183, 0x979c9e);
        }
        for i in (0..5).map(f64::from) {
            let d = face + s * (7. + i * 13.7);
            b.box_(Mat::BASE, d, axis, 7.23, 90., 0.66, 0.77, WHITE);
            for x in [-7., 12.6, 48.8, 68.7] {
                b.pole(Mat::CEMENT, d, x, 4.12, 0.46, 6.64, 0xc9c8c1);
                b.box_(Mat::STRIP, d, x + 2.6, 6.89, 2.2, 0.086, 0.29, 0xebe8d8);
            }
        }
    }
    for x in [-13.8, 75.5] {
        b.sweep(Mat::CEMENT, start, end, &[P(x, -0.48), P(x, 8.76)], 0xc1bdb9, 2.2, 3.2);
        b.sweep(Mat::STRIP, start, end, &[P(x + 0.16, 6.14), P(x + 0.16, 6.31)], 0xbfc8cf, 1., 6.);
    }
}

fn mouths(b: &Batch, &Layout { start, end, tracks, .. }: &Layout) {
    let mut sorted = tracks;
    js::sort_by(&mut sorted, |a, b| a - b);
    for [d, dir] in [[start, -1.], [end, 1.]] {
        b.box_(Mat::CEMENT, d, 30.85, 7.45, 90., 1.51, 0.52, 0x949692);
        for i in (0..=8).map(f64::from) {
            let l = if i != 0. { sorted[(i - 1.) as usize] + 1.81 } else { -14. };
            let r = if i < 8. { sorted[i as usize] - 1.81 } else { 76. };
            b.box_(Mat::CEMENT, d, (l + r) / 2., 3.13, r - l, 7.2, 0.49, 0xa8a59d);
        }
        for x in sorted {
            // Keep the player's route open on the approach side. All other
            // shafts recede into darkness beyond the end wall.
            if x == 0. && dir == -b.course.dir {
                b.box_(Mat::CEMENT, d + dir * 5., x, 6.85, 4.4, 0.35, 10., 0x59585b);
                continue;
            }
            let outer = d + dir * 14.;
            b.box_(Mat::GLOOM, outer, x, 3.1, 3.7, 7.41, 0.26, NO_TINT);
            b.box_(Mat::CEMENT, d + dir * 7., x, 6.55, 3.65, 0.44, 14., 0x545658);
            for s in [-1., 1.] {
                b.box_(Mat::CEMENT, d + dir * 7., x + s * 1.84, 3.18, 0.065, 7.21, 14., 0x474849);
            }
            b.box_(Mat::BED, d + dir * 7., x, -0.37, 3.67, 0.2, 14., 0x4a4948);
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, d + dir * 7., x + s * rail_centre(1.435), -0.074, 0.075, 0.15, 14., 0x87847a);
            }
        }
    }
}

pub fn gwangmyeong_station(b: &Batch, st: &Platform, _aprons: &[Apron], labels: &Signs, f: f64, _gap: f64, bench: Bench) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let hall = gwangmyeong_layout(st.d, b.course.dir);
    let mut t = hall.tracks;
    js::sort_by(&mut t, |a, b| a - b);
    let platforms =
        [[-13.65, -st.edge, f], [t[1] + 1.72, t[2] - 1.72, 0.57], [t[5] + 1.72, t[6] - 1.72, 0.57], [t[7] + st.edge, 75.38, f]];
    let numbers: [&[f64]; 4] =
        if b.course.dir == 1. { [&[5.], &[2., 4.], &[3., 1.], &[6.]] } else { [&[6.], &[1., 3.], &[4., 2.], &[5.]] };
    track_hall(b, &hall);
    for (i, &[l, r, h]) in platforms.iter().enumerate() {
        platform(b, &hall, l, r, h, numbers[i], labels, bench, survey);
    }
    links(b, hall.center, &platforms, labels, survey);
    atrium(b, &hall);
    mouths(b, &hall);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;
    use crate::scene::guro_yard::fixture::{KIT, bench, course, drawn, labels, station};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/gwangmyeong", |_, input| {
            let (c, f) = (course(input), input["f"].num());
            let st = station(&c, "P144-1");
            let l = gwangmyeong_layout(st.d, c.dir);
            let mut row = vec![l.center, l.start, l.end];
            row.extend(l.tracks);
            let model = drawn(&c, |b| gwangmyeong_station(b, st, &[], &labels(&KIT), f, 0., &bench(b)));
            let glazing = KIT.material(mat("gwangmyeong-glazing"));
            vec![Value::from(row), model, (&*glazing).into()].into()
        });
    }

    #[test]
    fn boards_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("west");
        for key in web.names().into_iter().filter(|key| key.starts_with(BLADE)) {
            let number = key[BLADE.len()..].strip_suffix(".0").unwrap().parse().unwrap();
            web.check(key, |p, w, h| paint_blade(p, w, h, number));
        }
    }
}
