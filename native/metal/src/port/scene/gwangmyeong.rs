//! src/scene/gwangmyeong.ts
use super::station_survey::{station_survey, Survey};
use crate::canvas::{canvas_map, css, Font, Pen, Stack};
use crate::course::Platform;
use crate::js;
use crate::lines::mix;
use crate::material::{mat, Mat};
use crate::scene::geometry::{Batch, Sweep, HALF, P, PI, WHITE as NO_TINT};
use crate::scene::open_station::{Apron, Bench};
use crate::scene::ballast::ballast;
use crate::scene::gwangmyeong_shell as shell;
use crate::scene::gwangmyeong_yard::{CENTRE, MESSENGER, MOUTHS, PLACES, WIDTH, WIRE, axis, headwall, sides, terminal, zigzag};
use crate::scene::signs::Signs;
use crate::scene::turnout::rail_centre;
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
const APPLE: Stack = &["Apple SD Gothic Neo", "sans-serif"];

// OSM ways 167713999, 167719091, 168404940 and 168405060. The shuttle
// stop_position nodes are 121.6 m apart along the line. Both fall on the
// outside roads, with the KTX islands and the two through roads in between.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub center: f64,
    pub tracks: [f64; 8],
    pub start: f64,
    pub end: f64,
}
pub fn gwangmyeong_layout(d: f64, dir: f64) -> Layout {
    let center = d + (if dir == 1. { -65. } else { -56.6 });
    let tracks = PLACES.map(|x| if dir == 1. { x } else { WIDTH - x });
    Layout { center, tracks, start: center - 222.5, end: center + 222.5 }
}

const WHITE: u32 = 0xdce0df;
const GREEN: u32 = 0x378a7c;
const NAVY: u32 = 0x1e477a;
fn track_hall(b: &Batch, &Layout { start, end, center, tracks }: &Layout) {
    let gauge = rail_centre(1.435);
    b.sweep(Mat::CEMENT, start, end, &[P(-14., -0.47), P(WIDTH + 14., -0.47)], 0x74767a, 2.8, 3.2);
    // The outer two running tracks continue through the ordinary way batches.
    // The through pair lies in ballast between its parapets, the platform
    // roads on raised concrete with a grated gutter beside them.
    let pair = [(tracks[2] + tracks[3]) / 2. + 0.16, (tracks[4] + tracks[5]) / 2. - 0.16];
    let stones = [P(pair[0], -0.3), P(tracks[3] - 1.4, -0.262), P(tracks[4] + 1.4, -0.262), P(pair[1], -0.3)];
    b.sweep(ballast(&b.kit), start, end, &stones, 0xd2d6d6, 1.48, 3.2);
    for &x in &tracks[1..7] {
        if x != tracks[3] && x != tracks[4] {
            let slab = [P(x - 1.6, -0.47), P(x - 1.6, -0.27), P(x + 1.6, -0.27), P(x + 1.6, -0.47)];
            b.sweep(Mat::CEMENT, start, end, &slab, 0x9a968c, 2.6, 3.2);
        }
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
    let height = |x: f64| if shuttle(x) { b.course.line.train.wire } else { WIRE };
    // 고속선의 전선은 기둥마다 좌우로 비켜 걸리고 그 사이를 곧게 지난다. 홀의 두 끝에서는 터널의
    // 전선과 가운데에서 만난다. 셔틀의 전선은 본선의 것을 그대로 잇는다.
    let west = if tracks[0] < tracks[7] { 1. } else { -1. };
    let held = |x: f64, j: f64| if shuttle(x) { x } else { x + west * zigzag(j) };
    for x in tracks {
        let h = height(x);
        // The outer commuter roads meet the banked approach wire at both
        // ends. The six intercity roads retain their higher contact line.
        let mut nodes: Vec<[f64; 2]> = (-7..=7).map(|j| [center + j as f64 * 30., held(x, j as f64)]).collect();
        nodes.insert(0, [start, x]);
        nodes.push([end, x]);
        for w in nodes.windows(2) {
            let [[p, u], [q, v]] = [w[0], w[1]];
            let off = |d: f64| mix(u, v, (d - p) / (q - p));
            // 조가선은 기둥에서 가장 높고, 고속선에서는 어귀를 지나며 터널의 높이로 내려간다.
            let low = if shuttle(x) { 0. } else { 6.19 - h - MESSENGER };
            let ends = [p, q].map(|d| if d == start || d == end { low } else { 0. });
            let sag = |d: f64| 4. * (d - p) * (q - d) / (30. * 30.) * 0.32 + mix(ends[0], ends[1], (d - p) / (q - p));
            b.sweep_with(
                Mat::STEEL,
                p,
                q,
                &[P(-0.013, h + 0.021), P(0., h), P(0.013, h + 0.021)],
                0x564c45,
                1.,
                2.,
                Sweep { shift: Some(&off), banked: shuttle(x), ..Default::default() },
            );
            let high = |d: f64, _: f64, y: f64| y - sag(d);
            let upper = Sweep { shift: Some(&off), height: Some(&high), ..Default::default() };
            b.sweep_with(Mat::STEEL, p, q, &[P(-0.013, 6.18), P(0., 6.201), P(0.013, 6.18)], 0x564c45, 1., 3.2, upper);
            for d in js::upto(p + if p == start { 6.5 } else { 0. }, q, 6.) {
                let (x, roll) = (off(d), if shuttle(x) { b.frame(d).roll * b.course.layout_sign(d) } else { 0. });
                b.rod(
                    Mat::STEEL,
                    b.coord(d, x - h * js::sin(roll), h * js::cos(roll) + 0.011),
                    b.coord(d, x, 6.19 - sag(d)),
                    0.007,
                    0x575854,
                    0.,
                );
            }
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
                let (h, a) = (height(a), held(a, j));
                b.rod(Mat::STEEL, b.coord(d, q, 6.48), b.coord(d, a, 6.48), 0.054, 0x858483, 0.095);
                let roll = if a == tracks[0] || a == tracks[7] { b.frame(d).roll * b.course.layout_sign(d) } else { 0. };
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

fn platform(b: &Batch, hall: &Layout, l: f64, r: f64, h: f64, numbers: &[f64], labels: &Signs, up: bool, bench: Bench) {
    let &Layout { start, end, center, .. } = hall;
    let x = (l + r) / 2.;
    let shuttle = numbers.len() == 1;
    b.sweep(Mat::CEMENT, start, end, &[P(l, -0.46), P(l, h - 0.16), P(r, h - 0.16), P(r, -0.46)], 0xaaa99f, 2.3, 3.2);
    b.sweep(shell::floor(b, true), start, end, &[P(l, h - 0.17), P(l, h), P(r, h), P(r, h - 0.17)], 0xf2f1ee, shell::SLABS, 3.2);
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
    shell::wall(b, [start, end], wall, side, h, 7.83);
    for j in (-5..=5).map(f64::from) {
        let d = center + j * 36.;
        let post = wall + side * 0.083;
        b.box_(Mat::STEEL, d, post, h + 1.79, 0.135, 0.876, 2.48, 0x545965);
        b.face(labels.name_for((side < 0.) != up), d, post + side * 0.071, h + 1.79, 2.4, 0.8, side * HALF, NO_TINT, 0.);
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
        b.box_(Mat::CEMENT, d, WIDTH / 2., deck - 0.44, WIDTH + 28., 0.88, 6.25, 0xcccdcb);
        for s in [-1., 1.] {
            let a = d + s * 3.13;
            let stairs = js::abs(j) > 1. && s == -js::sign(j);
            let lift = js::abs(j) == 1. && s == 1.;
            let openings: Vec<f64> =
                if stairs || lift { platforms.iter().map(|[l, r, _]| (l + r) / 2.).collect() } else { vec![] };
            let hw = if lift { 1.62 } else { 1.36 };
            let mut l = -14.;
            for end in openings.into_iter().chain([WIDTH + 14. + hw]) {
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
            b.box_(Mat::STEEL, a, WIDTH / 2., deck - 0.48, WIDTH + 28., 0.15, 0.128, 0x8d9494);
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
fn atrium(b: &Batch, &Layout { center, .. }: &Layout) {
    let a = center - 153.5;
    let z = center + 153.5;
    let axis = WIDTH / 2.;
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
        shell::curtain(b, if s < 0. { a } else { z }, s, 8.8, &y);
    }
    for x in [-13.8, WIDTH + 13.8] {
        b.sweep(Mat::CEMENT, a, z, &[P(x, -0.48), P(x, 8.76)], 0xc1bdb9, 2.2, 3.2);
        let s = js::sign(axis - x) * 0.16;
        b.sweep(Mat::STRIP, a, z, &[P(x + s, 6.14), P(x + s, 6.31)], 0xbfc8cf, 1., 6.);
    }
    sides(b, [a, z]);
    shell::eaves(b, [a, z]);
}

/// Between the glass front of the hall and the headwalls the station lies under
/// the open sky. Canopies cover the middle of the islands, and stairs lead up
/// from their ends. After File:Gwangmyeong_Station-Platform.JPG and
/// File:Busan-bound_KTX_emerging_from_Gwangmyeong_Station's_northern_tunnel.JPG
/// on Wikimedia Commons. Dimensions are read off the pictures.
fn open_ends(b: &Batch, &Layout { center, .. }: &Layout, platforms: &[[f64; 3]]) {
    for s in [-1., 1.] {
        let hall = center + s * 153.5;
        let mouth = center + s * 222.5;
        for (i, &[l, r, h]) in platforms.iter().enumerate() {
            let island = i == 1 || i == 2;
            let x = (l + r) / 2.;
            let far = mouth - s * if island { 24. } else { 4. };
            let (p, q) = (js::min(hall, far), js::max(hall, far));
            let (west, east) = (r - 0.9, l + 0.9);
            // Steel decking falls from both eaves to a gutter over the columns.
            let roof = [P(east, h + 4.45), P(x, h + 4.05), P(west, h + 4.45)];
            b.sweep(Mat::PAINT, p, q, &roof, 0x9ea2a5, 1., 3.);
            b.sweep(Mat::BASE, p, q, &roof.map(|[u, y, k]| [u, y + 0.13, k]), 0x868b8d, 1., 3.);
            for d in js::upto(p + 0.5, q, 1.) {
                for (from, to) in [(east, x), (x, west)] {
                    let y = |u: f64| h + if u == x { 4.21 } else { 4.61 };
                    b.rod(Mat::BASE, b.coord(d, from, y(from)), b.coord(d, to, y(to)), 0.03, 0x9ba0a2, 0.12);
                }
            }
            for u in [east, west] {
                let eave = [P(u - 0.09, h + 4.38), P(u - 0.09, h + 4.66), P(u + 0.09, h + 4.66), P(u + 0.09, h + 4.38)];
                b.sweep(Mat::BASE, p, q, &eave, 0xc9cccd, 1., 3.);
            }
            for d in js::upto(p + 4.5, q, 9.) {
                for u in [x - 2.3, x + 2.3] {
                    b.pole(Mat::BASE, d, u, h + 2.05, 0.2, 4.1, 0xb9bdc0);
                    b.pole(Mat::STEEL, d, u, h + 0.35, 0.215, 0.7, 0x8f9497);
                }
                for (from, to) in [(east, x), (x, west)] {
                    let y = |u: f64| h + if u == x { 3.86 } else { 4.28 };
                    b.rod(Mat::BASE, b.coord(d, from, y(from)), b.coord(d, to, y(to)), 0.24, 0xb4b8ba, 0.14);
                }
                b.box_(Mat::STRIP, d + 4.5, x, h + 3.98, 0.14, 0.08, 1.3, 0xf2efe0);
            }
            for d in js::upto(p + 1.5, q, 1.5) {
                for u in [east + 0.05, west - 0.05] {
                    b.box_(Mat::STEEL, d, u, h + 4.52, 0.26, 0.2, 0.16, 0x8f9496);
                }
            }
            if island {
                tower(b, mouth - s * 6.6, x, h, s);
                // The end of the platform, with a green railing and its gate.
                let end = mouth - s * 2.6;
                for y in [0.35, 0.72, 1.1] {
                    b.box_(Mat::BASE, end, x, h + y, r - l - 0.5, 0.05, 0.05, GREEN);
                }
                let count = js::ceil((r - l) / 1.8);
                for k in js::range_to(0., count) {
                    b.box_(Mat::BASE, end, l + 0.25 + (r - l - 0.5) * k / count, h + 0.55, 0.055, 1.1, 0.055, GREEN);
                }
            }
        }
    }
}
/// Emergency stairs in three flights between four round columns.
fn tower(b: &Batch, d: f64, x: f64, h: f64, s: f64) {
    let top = 10.9;
    for a in [-1., 1.] {
        for k in [-1., 1.] {
            b.pole(Mat::CEMENT, d + a * 3.6, x + k * 1.9, (h + top + 2.6) / 2., 0.29, top + 2.6 - h, 0xb7b4aa);
        }
    }
    let flights = 4.;
    let rise = (top - h) / flights;
    for k in js::range_to(0., flights - 1.) {
        let back = if k % 2. == 0. { 1. } else { -1. };
        let (from, to) = (d - s * back * 2.5, d + s * back * 2.5);
        let (low, high) = (h + rise * k, h + rise * (k + 1.));
        let u = x + back * 0.8;
        for i in js::range(0., 15.) {
            let t = (i + 0.5) / 15.;
            b.box_(Mat::CEMENT, mix(from, to, t), u, mix(low, high, t) - 0.02, 1.36, 0.17, 0.36, 0xaeaba2);
        }
        for q in [-0.7, 0.7] {
            b.rod(Mat::CEMENT, b.coord(from, u + q, low - 0.12), b.coord(to, u + q, high - 0.12), 0.3, 0xa7a49b, 0.1);
            for y in [0.5, 1.05] {
                b.rod(Mat::BASE, b.coord(from, u + q, low + y), b.coord(to, u + q, high + y), 0.045, GREEN, 0.);
            }
        }
        let landing = d + s * back * 3.1;
        b.box_(Mat::CEMENT, landing, x, high - 0.11, 3.5, 0.22, 1.3, 0xb2afa6);
        for y in [0.5, 1.05] {
            b.box_(Mat::BASE, landing + s * back * 0.62, x, high + y, 3.4, 0.05, 0.05, GREEN);
        }
    }
    // The blue barrel roof.
    let bend = |u: f64| top + 3.15 - 0.17 * u * u;
    for i in (-3..3).map(f64::from) {
        let (u, v) = (i * 0.85, (i + 1.) * 0.85);
        b.sweep(Mat::PAINT, d - 4.3, d + 4.3, &[P(x + u, bend(u)), P(x + v, bend(v))], 0x3f6fb5, 1., 4.);
    }
    for a in [-1., 1.] {
        b.box_(Mat::PAINT, d + a * 3.6, x, top + 2.45, 4.2, 0.2, 0.2, 0x35609f);
        b.box_(Mat::PAINT, d, x + a * 1.9, top + 2.45, 0.2, 0.2, 7.4, 0x35609f);
    }
}

pub fn gwangmyeong_station(b: &Batch, st: &Platform, _aprons: &[Apron], labels: &Signs, f: f64, _gap: f64, bench: Bench) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    // The hall is a place of the map: the same one for a train of either
    // direction. Distances run south, offsets west from road 5.
    let up = b.course.dir != 1.;
    let own = gwangmyeong_layout(st.d, b.course.dir);
    let line = |d: f64, x: f64| if up { (own.center + CENTRE - d, WIDTH - x) } else { (own.center - CENTRE + d, x) };
    let seat = |d: f64, x: f64, side: f64| {
        let (d, x) = line(d, x);
        b.on_line(|| bench(d, x, if up { -side } else { side }));
    };
    let before = b.boxes.borrow().as_ref().map_or(0, Vec::len);
    let hall = Layout { center: CENTRE, tracks: PLACES, start: MOUTHS[0], end: MOUTHS[1] };
    let t = PLACES;
    let platforms =
        [[-13.65, -st.edge, f], [t[1] + 1.72, t[2] - 1.72, 0.57], [t[5] + 1.72, t[6] - 1.72, 0.57], [t[7] + st.edge, WIDTH + 13.65, f]];
    let numbers: [&[f64]; 4] = [&[5.], &[2., 4.], &[3., 1.], &[6.]];
    b.on_axis(axis, || {
        track_hall(b, &hall);
        for (i, &[l, r, h]) in platforms.iter().enumerate() {
            // The islands stop short of the headwalls.
            let cut = if numbers[i].len() == 2 { 2.5 } else { 0. };
            let part = Layout { start: hall.start + cut, end: hall.end - cut, ..hall };
            platform(b, &part, l, r, h, numbers[i], labels, up, &seat);
        }
        links(b, hall.center, &platforms, labels, survey);
        atrium(b, &hall);
        open_ends(b, &hall, &platforms);
        headwall(b, 0);
        headwall(b, 1);
        terminal(b);
    });
    // The boxes are kept for whoever walks the platforms, by the line.
    for part in b.boxes.borrow_mut().iter_mut().flat_map(|list| &mut list[before..]) {
        (part.d, part.x) = line(part.d, part.x);
        if up {
            (part.rx, part.rz) = (-part.rx, -part.rz);
        }
    }
}
