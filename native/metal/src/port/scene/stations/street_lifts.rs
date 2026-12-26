//! src/scene/stations/street-lifts.ts
//!
//! Glass lift towers on the pavement above stations of lines 3, 4 and 9 and of
//! the Gimpo Goldline. Shape and colours are read from the photographs in
//! docs/seoul-subway-entrances.md. Only Suseo, Hanyang University at Ansan,
//! Government Complex Gwacheon, Yangcheon Hyanggyo, Samseong Jungang and Sports
//! Complex have mapped positions. The others stand beside an exit where the
//! model leaves room, so their place is an estimate.
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::v3;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Band {
    Blue,
    White,
    Dark,
}
struct Lift {
    x: f64,
    z: f64,
    yaw: f64,
    glass: u32,
    frame: u32,
    /// Height of the stone plinth below the glazing.
    base: f64,
    band: Option<Band>,
    /// Height of the glass, where it is not 4.7 m.
    tall: Option<f64>,
    /// Stands on a raised kerb.
    curb: bool,
}
#[rustfmt::skip]
const LIFTS: [Lift; 20] = [
    // 정발산
    Lift { x: -18095.69, z: -10345.67, yaw: -1.13544, glass: 0x5fae93, frame: 0x8fa39c, base: 0., band: None, tall: None, curb: false },
    // 마두
    Lift { x: -17694.9, z: -9486.38, yaw: 0.47647, glass: 0x2e4a52, frame: 0x8d9290, base: 1.0, band: Some(Band::Blue), tall: None, curb: false },
    // 수서
    Lift { x: 10980., z: 8743., yaw: 2.33056, glass: 0x2c5a50, frame: 0x2c3634, base: 0.35, band: None, tall: None, curb: false },
    // 오남
    Lift { x: 18895.01, z: -15459.12, yaw: 2.52134, glass: 0x8d9896, frame: 0x3f4444, base: 1.2, band: None, tall: None, curb: false },
    // 총신대입구
    Lift { x: 409.72, z: 8628.11, yaw: 3.14159, glass: 0x9aa79c, frame: 0x3c403c, base: 0.5, band: Some(Band::White), tall: None, curb: false },
    // 경마공원
    Lift { x: 2632.32, z: 13480.34, yaw: 1.98321, glass: 0x7cbcab, frame: 0x9aa8a2, base: 1.0, band: Some(Band::Blue), tall: None, curb: false },
    // 과천
    Lift { x: 1742.35, z: 14716., yaw: 2.03444, glass: 0x2f7f86, frame: 0xa9adae, base: 0.95, band: Some(Band::Blue), tall: None, curb: false },
    // 정부과천청사
    Lift { x: 1025., z: 15607., yaw: 0.83127, glass: 0x3f8f84, frame: 0xc3c7c6, base: 0.95, band: Some(Band::Blue), tall: None, curb: false },
    // 정부과천청사
    Lift { x: 994., z: 15514., yaw: 2.47429, glass: 0x3f8f84, frame: 0xc3c7c6, base: 0.95, band: Some(Band::Blue), tall: None, curb: false },
    // 한대앞
    Lift { x: -10968., z: 28420., yaw: 0.6813, glass: 0x557f78, frame: 0x4a4f50, base: 0., band: None, tall: None, curb: false },
    // 석촌고분
    Lift { x: 10529.36, z: 7082.14, yaw: 1.57849, glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), curb: false },
    // 송파나루
    Lift { x: 11904.72, z: 6172.5, yaw: -2.16556, glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), curb: false },
    // 석촌
    Lift { x: 11415.7, z: 6790.66, yaw: 0.588, glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), curb: false },
    // 걸포북변
    Lift { x: -24044.09, z: -7315.66, yaw: -1.44644, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false },
    // 고촌
    Lift { x: -18387.93, z: -3994.48, yaw: -2.55359, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: true },
    // 고촌
    Lift { x: -18367.2, z: -3883.38, yaw: 0.60229, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false },
    // 풍무
    Lift { x: -21701.35, z: -5176.98, yaw: 0.97334, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false },
    // 양천향교
    Lift { x: -12066.5, z: -292.0, yaw: -0.16515, glass: 0x9fb0ad, frame: 0x5f5a55, base: 0.3, band: None, tall: Some(5.2), curb: false },
    // 삼성중앙
    Lift { x: 6667.7, z: 5856.4, yaw: 0.41619, glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), curb: true },
    // 종합운동장
    Lift { x: 8770.1, z: 6089.7, yaw: -1.3423, glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), curb: false },
];
const SIZE: f64 = 3.;
/// Whether a post of this radius stands in or against a lift.
pub fn at_street_lift(x: f64, z: f64, radius: f64) -> bool {
    LIFTS.iter().any(|e| js::hypot(&[x - e.x, z - e.z]) < 2.4 + radius)
}

fn band_sign(b: &Batch, band: Band) -> Mat {
    let (name, ground, letters) = match band {
        Band::Blue => ("Seoul lift blue", "#1f5fc0", "#f4f6fa"),
        Band::White => ("Seoul lift white", "#d8d6cc", "#2b4f8c"),
        Band::Dark => ("Seoul lift dark", "#3a3d3f", "#f4f6fa"),
    };
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(512., 64., |c, w, h| {
            c.set_fill_style(css(ground));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css(letters));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, 40.));
            c.fill_text("엘리베이터", w * 0.4, h / 2. + 2., None);
            c.set_font(Font::new(&["Seoul", "sans-serif"], 600, 22.));
            c.fill_text("Elevator", w * 0.72, h / 2. + 4., None);
            if band == Band::Dark {
                // Plain front view of a train on a yellow square.
                c.set_fill_style(css("#f0b51e"));
                c.fill_rect(28., 4., 56., 56.);
                c.set_fill_style(css("#26272a"));
                c.fill_rect(42., 12., 28., 30.);
                c.fill_rect(38., 48., 36., 4.);
                c.set_fill_style(css("#f0b51e"));
                c.fill_rect(46., 18., 20., 10.);
            }
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

/// Panes whose green or blue is seen against the shaft (23918, 23517). The usual
/// glass shows next to nothing of its colour.
fn deep_glass(b: &Batch) -> Mat {
    let name = "lift-deep-glass";
    if !b.kit.has(mat(name)) {
        b.kit.set(name, Material { transparent: true, opacity: 0.46, depth_write: false, roughness: 0.1, metalness: 0.15, ..Material::standard() });
    }
    mat(name)
}

pub fn street_lifts(b: &Batch, land: &dyn Land, tile: (i32, i32)) {
    let at_tile = |e: &&Lift| (js::floor(e.x / 176.) as i32, js::floor(e.z / 176.) as i32) == tile;
    for e in LIFTS.iter().filter(at_tile) {
        let (s, c) = js::sin_cos(e.yaw);
        let r = SIZE / 2.;
        let ground = |u: f64, v: f64| land.ground(e.x + c * u + s * v, e.z - s * u + c * v);
        let grades = [[0., 0.], [-r, -r], [r, -r], [-r, r], [r, r]].map(|[u, v]| ground(u, v));
        let (high, low) = (js::max_of(grades), js::min_of(grades));
        if !(high + low).is_finite() {
            continue;
        }
        let y = high + if e.curb { 0.52 } else { 0.12 };
        let height = e.tall.unwrap_or(4.7);
        let block = |mat: Mat, u: f64, h: f64, v: f64, w: f64, t: f64, l: f64, color: u32| {
            b.block(mat, e.x + c * u + s * v, y + h, e.z - s * u + c * v, w, t, l, color, e.yaw)
        };
        let at = |u: f64, h: f64, v: f64| v3(e.x + c * u + s * v, y + h, e.z - s * u + c * v);
        let skirt = y - low + 0.2;
        let &Lift { glass, frame, base, .. } = e;
        let pane = if glass >> 16 < 0x80 { deep_glass(b) } else { Mat::GLASS };
        block(Mat::GRANITE, 0., -skirt / 2. + 0.02, -0.7, SIZE, skirt, SIZE + 1.4, 0xb0aea7);
        // Three glazed sides on a stone plinth. The door side stays clear below.
        if base > 0. {
            block(Mat::GRANITE, 0., base / 2., r - 0.06, SIZE, base, 0.14, 0xbdbab2);
            for o in [-1., 1.] {
                block(Mat::GRANITE, o * (r - 0.06), base / 2., 0., 0.14, base, SIZE, 0xbdbab2);
            }
        }
        let (mid, tall) = ((base + height) / 2., height - base);
        block(pane, 0., mid, r - 0.05, SIZE - 0.1, tall, 0.04, glass);
        for o in [-1., 1.] {
            block(pane, o * (r - 0.05), mid, 0., 0.04, tall, SIZE - 0.1, glass);
        }
        block(pane, 0., (2.55 + height) / 2., -r + 0.05, SIZE - 0.1, height - 2.55, 0.04, glass);
        for o in [-1., 1.] {
            block(pane, o * 1.08, 1.28, -r + 0.05, 0.7, 2.5, 0.04, glass);
        }
        block(pane, 0., height + 0.02, 0., SIZE, 0.05, SIZE, glass);
        // Steel posts, two rails and the head frame.
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                block(Mat::STEEL, u * (r - 0.05), height / 2., v * (r - 0.05), 0.12, height, 0.12, frame);
            }
        }
        let rails = if height > 5. { &[1.3, 2.6, 3.65, 4.5, height][..] } else { &[2.6, 3.65, height] };
        for &h in rails {
            for o in [-1., 1.] {
                block(Mat::STEEL, o * (r - 0.05), h, 0., 0.08, 0.09, SIZE - 0.2, frame);
                block(Mat::STEEL, 0., h, o * (r - 0.05), SIZE - 0.2, 0.09, 0.08, frame);
            }
        }
        // The shaft with its steel doors inside the glass.
        block(Mat::STEEL, 0., 1.5, 0.35, 1.9, 3., 1.7, 0x6d7475);
        for o in [-1., 1.] {
            block(Mat::STEEL, o * 0.27, 1.08, -0.52, 0.52, 2.1, 0.03, 0xb7bcbd);
        }
        // Glass awning on two stays over the door.
        b.quad(pane, at(-1.35, 2.62, -r), at(1.35, 2.62, -r), at(1.35, 2.78, -r - 1.15), at(-1.35, 2.78, -r - 1.15), glass, 1.);
        for o in [-1., 1.] {
            b.rod(Mat::STEEL, at(o * 1.2, 3.6, -r), at(o * 1.2, 2.8, -r - 1.05), 0.022, frame, 0.);
        }
        if let Some(band) = e.band {
            let sign = band_sign(b, band);
            let h = match band {
                Band::Dark => 3.15,
                Band::White if e.tall.is_some() => 1.25,
                _ => js::max(base + 0.75, 2.1),
            };
            for o in [-1., 1.] {
                b.block(sign, e.x + c * o * (r + 0.01), y + h, e.z - s * o * (r + 0.01), 0.03, 0.32, SIZE - 0.1, 0xffffff, e.yaw);
            }
            b.block(sign, e.x + s * (r + 0.01), y + h, e.z + c * (r + 0.01), SIZE - 0.1, 0.32, 0.03, 0xffffff, e.yaw);
        }
        // Handrails beside the level approach.
        for o in [-1., 1.] {
            let foot = |v: f64| ground(o * 1.3, v) - y;
            let (a, z) = (-r - 0.15, -r - 2.1);
            for h in [0.55, 0.9] {
                b.rod(Mat::STEEL, at(o * 1.3, foot(a) + h + 0.1, a), at(o * 1.3, foot(z) + h + 0.05, z), 0.022, 0xb9bdbe, 0.);
            }
            for v in [a, z] {
                b.rod(Mat::STEEL, at(o * 1.3, foot(v) - 0.05, v), at(o * 1.3, foot(v) + 1., v), 0.026, 0xb9bdbe, 0.);
            }
        }
    }
}
