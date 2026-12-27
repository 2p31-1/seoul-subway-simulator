//! src/scene/stations/street-lifts.ts
//!
//! Glass lift towers on the pavement above stations of lines 3, 4 and 9 and of
//! the Gimpo Goldline. Shape and colours are read from the photographs in
//! docs/seoul-subway-entrances.md. Of those in `LIFTS` only Hanyang University
//! at Ansan has a mapped position. The others stand beside an exit where the
//! model leaves room, so their place is an estimate. `street-lifts.json` adds
//! the lifts of the other stations: most are in the city's open records
//! (OA-21212) or on OpenStreetMap, moved off roads and houses, and the rest are
//! estimates beside an exit.
use crate::scene::props::Lod;
use crate::scene::props::priority_models_kr::entry_b::{triple_collar_lift, vented_glass_lift};
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Material, mat};
use super::exit_form::studs;
use crate::scene::geometry::{Batch, OnStreet, PI};
use crate::scene::land::Land;
use crate::scene::subway_entrances::{entrances_near, exit_floor};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, PartialEq)]
enum Band {
    Blue,
    White,
    Dark,
}
/// A shell of its own around the car.
#[derive(Clone, Copy, PartialEq)]
enum Shell {
    Square,
    /// A drum with three metal collars.
    Round,
    /// Clear panes held at points, vents along the head and a flat brow.
    Vented,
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
    /// What is said of the panes above is for the square ones.
    shell: Shell,
}
#[derive(Deserialize)]
struct Row {
    x: f64,
    z: f64,
    yaw: f64,
    look: String,
    /// How far the ramp between its rails reaches in front of the door.
    ramp: f64,
}
/// Colours and trim of towers seen on photographs. Which station has which is
/// only known for those in `LIFTS`; the others share these.
#[rustfmt::skip]
fn look(name: &str) -> Lift {
    let own = Lift { x: 0., z: 0., yaw: 0., glass: 0x3f8f84, frame: 0xa9adae, base: 0.95, band: Some(Band::Blue), tall: None, curb: false, shell: Shell::Square };
    match name {
        // 42165, 23517.
        "green" => own,
        // 42019, 19865.
        "deep" => Lift { glass: 0x1f5450, frame: 0x59625f, base: 0.6, ..own },
        // 42389, 23918.
        "bare" => Lift { glass: 0x4f9f86, frame: 0x7f9a90, base: 0., band: None, ..own },
        // Lines 5 to 8: 23800, 45873, 29015, 41977, 42662.
        "white" => Lift { glass: 0x6fae98, frame: 0xaeb4b2, base: 0.45, band: Some(Band::White), ..own },
        // 43139, 45384.
        "clear" => Lift { glass: 0x9aa79c, frame: 0x3c403c, base: 0.5, band: Some(Band::White), ..own },
        // 1393, 44623.
        "nine" => Lift { glass: 0x9dbdb2, frame: 0x8b9a94, base: 0.3, band: Some(Band::Dark), tall: Some(5.4), ..own },
        // 43599, 43676, 44551.
        "black" => Lift { glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), ..own },
        // 43694.
        "pale" => Lift { glass: 0x9fb0ad, frame: 0xb4b9ba, base: 0.3, band: None, tall: Some(5.), ..own },
        // A glass drum with three metal collars (42534, 44865).
        "round" => Lift { glass: 0x9fb0ad, frame: 0x8a8d88, base: 0.95, band: None, shell: Shell::Round, ..own },
        // Seoul Regional Office of Military Manpower (23537).
        "vented" => Lift { glass: 0x9ac1bb, frame: 0x758884, base: 0., band: None, shell: Shell::Vented, ..own },
        _ => panic!("lift look {name}"),
    }
}
#[rustfmt::skip]
const LIFTS: [Lift; 10] = [
    // 정발산
    Lift { x: -18095.69, z: -10345.67, yaw: -1.13544, glass: 0x5fae93, frame: 0x8fa39c, base: 0., band: None, tall: None, curb: false, shell: Shell::Square },
    // 마두
    Lift { x: -17694.9, z: -9486.38, yaw: 0.47647, glass: 0x2e4a52, frame: 0x8d9290, base: 1.0, band: Some(Band::Blue), tall: None, curb: false, shell: Shell::Square },
    // 오남
    Lift { x: 18895.01, z: -15459.12, yaw: 2.52134, glass: 0x8d9896, frame: 0x3f4444, base: 1.2, band: None, tall: None, curb: false, shell: Shell::Square },
    // 경마공원
    Lift { x: 2632.32, z: 13480.34, yaw: 1.98321, glass: 0x7cbcab, frame: 0x9aa8a2, base: 1.0, band: Some(Band::Blue), tall: None, curb: false, shell: Shell::Square },
    // 과천
    Lift { x: 1742.35, z: 14716., yaw: 2.03444, glass: 0x2f7f86, frame: 0xa9adae, base: 0.95, band: Some(Band::Blue), tall: None, curb: false, shell: Shell::Square },
    // 한대앞
    Lift { x: -10968., z: 28420., yaw: 0.6813, glass: 0x557f78, frame: 0x4a4f50, base: 0., band: None, tall: None, curb: false, shell: Shell::Square },
    // 걸포북변
    Lift { x: -24044.09, z: -7315.66, yaw: -1.44644, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false, shell: Shell::Square },
    // 고촌
    Lift { x: -18387.93, z: -3994.48, yaw: -2.55359, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: true, shell: Shell::Square },
    // 고촌
    Lift { x: -18367.2, z: -3883.38, yaw: 0.60229, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false, shell: Shell::Square },
    // 풍무
    Lift { x: -21701.35, z: -5176.98, yaw: 0.97334, glass: 0x8ea09f, frame: 0x2f3437, base: 0.45, band: Some(Band::White), tall: Some(5.2), curb: false, shell: Shell::Square },
];
const SIZE: f64 = 3.;

type Tile = (i32, i32);
fn tile(x: f64, z: f64) -> Tile {
    (js::floor(x / 176.) as i32, js::floor(z / 176.) as i32)
}
/// Every tower with the reach of its ramp, if it has one.
static ALL: LazyLock<HashMap<Tile, Vec<(Lift, Option<f64>)>>> = LazyLock::new(|| {
    let rows: Vec<Row> = serde_json::from_str(include_str!("../../data/street-lifts.json")).unwrap();
    let mut out = HashMap::<Tile, Vec<(Lift, Option<f64>)>>::new();
    for e in LIFTS {
        out.entry(tile(e.x, e.z)).or_default().push((e, None));
    }
    for r in rows {
        out.entry(tile(r.x, r.z)).or_default().push((Lift { x: r.x, z: r.z, yaw: r.yaw, ..look(&r.look) }, Some(r.ramp)));
    }
    out
});
/// Whether a post of this radius stands in or against a lift.
pub fn at_street_lift(x: f64, z: f64, radius: f64) -> bool {
    let (i, j) = tile(x, z);
    (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| ALL.get(&k)).flatten().any(|(e, ramp)| {
        let (dx, dz) = (x - e.x, z - e.z);
        let (s, c) = js::sin_cos(e.yaw);
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        js::hypot(&[dx, dz]) < 2.4 + radius || ramp.is_some_and(|ramp| js::abs(u) < 1.4 + radius && v < 0. && v > -SIZE / 2. - ramp - radius)
    })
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

/// Handrail beside a way: two tubes joined by a bend at either end.
fn rail(b: &Batch, at: &dyn Fn(f64, f64) -> Vector3, a: f64, z: f64) {
    const STEEL: u32 = 0xb9bdbe;
    const LOW: f64 = 0.62;
    const HIGH: f64 = 0.9;
    for h in [LOW, HIGH] {
        b.rod(Mat::STEEL, at(h, a), at(h, z), 0.02, STEEL, 0.);
    }
    let turn = (HIGH - LOW) / 2.;
    for (end, way) in [(a, js::sign(a - z)), (z, js::sign(z - a))] {
        let bend = |i: f64| {
            let q = PI * (i / 6. - 0.5);
            at((LOW + HIGH) / 2. + turn * js::sin(q), end + way * turn * js::cos(q))
        };
        for i in js::range(0., 6.) {
            b.rod(Mat::STEEL, bend(i), bend(i + 1.), 0.02, STEEL, 0.);
        }
    }
    let n = js::max(1., js::round(js::abs(z - a) / 1.3));
    for i in js::range_to(0., n) {
        let v = a + (z - a) * i / n;
        b.rod(Mat::STEEL, at(-0.05, v), at(HIGH, v), 0.022, STEEL, 0.);
    }
}

/// 높은 길까지 올린 출구의 바닥. 그 옆의 탑도 땅이 아니라 이 바닥에서 탄다(선릉 10번).
struct Deck {
    at: [f64; 2],
    turn: (f64, f64),
    bounds: [f64; 4],
    top: f64,
}
impl Deck {
    fn over(&self, x: f64, z: f64) -> Option<f64> {
        let ((s, c), dx, dz) = (self.turn, x - self.at[0], z - self.at[1]);
        let ([u0, u1, v0, v1], u, v) = (self.bounds, dx * c - dz * s, dx * s + dz * c);
        (u > u0 && u < u1 && v > v0 && v < v1).then_some(self.top)
    }
}
/// `door`가 놓이는 바닥. 문 앞이 바닥 밖이면 탑은 땅에 선다.
fn deck_at(land: &dyn Land, x: f64, z: f64, door: [f64; 2]) -> Option<Deck> {
    entrances_near(x, z).filter(|e| !e.above && js::hypot(&[e.x - x, e.z - z]) < 14.).find_map(|e| {
        let floor = exit_floor(land, e)?;
        let deck = Deck { at: [e.x, e.z], turn: js::sin_cos(e.yaw), bounds: floor.bounds(), top: floor.apron.flat? };
        deck.over(door[0], door[1]).map(|_| deck)
    })
}

/// `roof` tells how high a house stands over a point, `road` whether cars
/// drive within a distance of one. Both know more than the records did.
pub fn street_lifts(b: &Batch, land: &dyn Land, tile: Tile, roof: &dyn Fn(f64, f64) -> f64, road: &OnStreet) {
    for (e, ramp) in ALL.get(&tile).into_iter().flatten() {
        let (s, c) = js::sin_cos(e.yaw);
        let r = SIZE / 2.;
        let spot = |u: f64, v: f64| [e.x + c * u + s * v, e.z - s * u + c * v];
        let deck = ramp.and_then(|_| deck_at(land, e.x, e.z, spot(0., -r - 0.6)));
        let ground = |u: f64, v: f64| {
            let [x, z] = spot(u, v);
            if let Some(top) = deck.as_ref().and_then(|d| d.over(x, z)) {
                return top;
            }
            if ramp.is_some() { js::max(land.ground(x, z), land.paving(x, z)) } else { land.ground(x, z) }
        };
        let corners = [[0., 0.], [-r, -r], [r, -r], [-r, r], [r, r]];
        let grades = corners.map(|[u, v]| ground(u, v));
        let (high, low) = (js::max_of(grades), js::min_of(grades));
        if !(high + low).is_finite() {
            continue;
        }
        if ramp.is_some() {
            let shut = corners.iter().any(|&[u, v]| {
                let [x, z] = spot(u, v);
                roof(x, z) > f64::NEG_INFINITY || road(x, z, 0.1)
            });
            if shut || high - low > if deck.is_some() { 4.5 } else { 1.4 } || land.on_track(e.x, e.z, SIZE, SIZE, -e.yaw) {
                continue;
            }
        }
        // The door is a little above the street, at the top of the ramp.
        let y = high + if ramp.is_some() { 0.26 } else if e.curb { 0.52 } else { 0.12 };
        let height = e.tall.unwrap_or(4.7);
        let block = |mat: Mat, u: f64, h: f64, v: f64, w: f64, t: f64, l: f64, color: u32| {
            b.block(mat, e.x + c * u + s * v, y + h, e.z - s * u + c * v, w, t, l, color, e.yaw)
        };
        let at = |u: f64, h: f64, v: f64| v3(e.x + c * u + s * v, y + h, e.z - s * u + c * v);
        let skirt = y - low + 0.2;
        let &Lift { glass, frame, base, .. } = e;
        let pane = if glass >> 16 < 0x80 { deep_glass(b) } else { Mat::GLASS };
        block(Mat::GRANITE, 0., -skirt / 2. + 0.02, -0.7, SIZE, skirt, SIZE + 1.4, 0xb0aea7);
        match e.shell {
            Shell::Square => {}
            Shell::Round => triple_collar_lift(b, at(0., 0., 0.), e.yaw, Lod::Near),
            // The model faces the approach with its own +Z.
            Shell::Vented => vented_glass_lift(b, at(0., 0., -r), e.yaw + PI, Lod::Near),
        }
        if e.shell == Shell::Square {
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
                block(pane, o * 1.22, 1.28, -r + 0.05, 0.42, 2.5, 0.04, glass);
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
            // Metal cap round the glass roof, and vents under it (43139, 42165).
            for o in [-1., 1.] {
                block(Mat::STEEL, o * r, height + 0.06, 0., 0.1, 0.13, SIZE + 0.1, frame);
                block(Mat::STEEL, 0., height + 0.06, o * r, SIZE + 0.1, 0.13, 0.1, frame);
                for v in [-0.62, 0.62] {
                    block(Mat::PAINT, o * (r - 0.02), height - 0.3, v, 0.05, 0.3, 0.62, 0xb4b3a8);
                    for i in js::range(0., 4.) {
                        block(Mat::RUBBER, o * (r + 0.007), height - 0.4 + i * 0.066, v, 0.006, 0.022, 0.56, 0x4a4c49);
                    }
                }
            }
        }
        // Behind the panes stand only the guides of the car and their beams, so
        // that one sees through the upper half (43599, 43694, 44551).
        for u in [-1., 1.] {
            for v in [-0.75, 1.05] {
                block(Mat::STEEL, u * 1.02, height / 2., v, 0.1, height - 0.1, 0.1, 0x59605f);
            }
            for h in [2.62, 3.6, height - 0.25] {
                block(Mat::STEEL, u * 1.02, h, 0.15, 0.09, 0.14, 1.8, 0x59605f);
            }
        }
        for h in [2.62, height - 0.25] {
            block(Mat::STEEL, 0., h, 1.05, 2.04, 0.14, 0.09, 0x59605f);
        }
        // The car waits at the street behind its steel doors.
        block(Mat::STEEL, 0., 1.2, 0.2, 1.84, 2.36, 1.64, 0x858c8c);
        block(Mat::PAINT, 0., 2.44, 0.2, 1.3, 0.12, 1.1, 0x3b4040);
        // Its portal: jambs, a head with the floor shown, and two leaves.
        let door = -1.12;
        block(Mat::STEEL, 0., 2.38, door, 2.02, 0.36, 0.24, 0xc2c6c6);
        block(Mat::RUBBER, 0., 2.38, door - 0.123, 0.56, 0.15, 0.01, 0x15181a);
        block(Mat::LAMP, 0., 2.38, door - 0.13, 0.12, 0.08, 0.006, 0xe9702c);
        for o in [-1., 1.] {
            block(Mat::STEEL, o * 0.78, 1.1, door, 0.46, 2.2, 0.24, 0xc2c6c6);
            block(Mat::STEEL, o * 0.275, 1.08, door + 0.04, 0.54, 2.14, 0.05, 0xa9aeae);
            // Narrow panes in the leaves (43599).
            block(Mat::RUBBER, o * 0.2, 1.42, door + 0.012, 0.15, 0.72, 0.008, 0x23302f);
        }
        block(Mat::STEEL, 0.86, 1.06, door - 0.125, 0.12, 0.3, 0.012, 0x8f9595);
        block(Mat::LAMP, 0., 2.52, -r - 0.42, 1.1, 0.03, 0.09, 0xf2f5f0);
        if e.shell != Shell::Vented {
            // Glass awning on a frame and two stays over the door.
            let brow = |v: f64| 2.62 + (-r - v) * 0.14;
            b.quad(pane, at(-1.35, brow(-r), -r), at(1.35, brow(-r), -r), at(1.35, brow(-r - 1.15), -r - 1.15), at(-1.35, brow(-r - 1.15), -r - 1.15), glass, 1.);
            for o in [-1.35, -0.45, 0.45, 1.35] {
                b.rod(Mat::STEEL, at(o, brow(-r) - 0.04, -r), at(o, brow(-r - 1.15) - 0.04, -r - 1.15), 0.024, frame, 0.);
            }
            for v in [-r - 0.6, -r - 1.15] {
                b.rod(Mat::STEEL, at(-1.35, brow(v) - 0.04, v), at(1.35, brow(v) - 0.04, v), 0.024, frame, 0.);
            }
            for o in [-1., 1.] {
                b.rod(Mat::STEEL, at(o * 1.2, 3.6, -r), at(o * 1.2, 2.8, -r - 1.05), 0.022, frame, 0.);
            }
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
        if let Some(ramp) = ramp {
            // A landing at the door, then a slope down to the street between
            // rails (42389, 42019, 44551).
            // On the floor of an exit it ends before that does.
            let level = |d: &f64| ground(0., -r - d) > high - 0.1;
            let ramp = if deck.is_some() { js::upto(1.5, *ramp, 0.1).take_while(level).fold(1.5, js::max) } else { *ramp };
            let (top, foot) = (-r - 0.32 * ramp, -r - ramp);
            let end = js::max(-1.2, js::min(0.6, js::max(ground(-1.1, foot), ground(1.1, foot)) + 0.015 - y));
            let floor = |v: f64| if v > top { 0.02 } else { 0.02 + (end - 0.02) * (top - v) / (top - foot) };
            b.quad(Mat::GRANITE, at(-1.3, floor(top), top), at(1.3, floor(top), top), at(1.3, end, foot), at(-1.3, end, foot), 0xb0aea7, 1.);
            for o in [-1., 1.] {
                // Cheeks under the slope, seen from outside.
                let (p, q) = (at(o * 1.3, floor(top), top), at(o * 1.3, end, foot));
                let (m, n) = (at(o * 1.3, if deck.is_some() { -skirt } else { end - 0.5 }, foot), at(o * 1.3, -skirt, top));
                if o > 0. {
                    b.quad(Mat::GRANITE, p, n, m, q, 0xa3a19a, 1.);
                } else {
                    b.quad(Mat::GRANITE, n, p, q, m, 0xa3a19a, 1.);
                }
                rail(b, &|h, v| at(o * 1.22, floor(v) + h, v), -r - 0.2, foot + 0.2);
            }
            studs(b, &|u, v| at(u, 0.03, v), [-0.6, 0.6], [-r - 0.68, -r - 0.38]);
        } else {
            // Handrails beside the level approach.
            for o in [-1., 1.] {
                rail(b, &|h, v| at(o * 1.3, ground(o * 1.3, v) - y + h, v), -r - 0.15, -r - 2.1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn towers_keep_clear_of_each_other_and_of_the_exits() {
        let all: Vec<&Lift> = ALL.values().flatten().map(|(e, _)| e).collect();
        assert!(all.len() > 550, "{}", all.len());
        for (i, e) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|q| js::hypot(&[e.x - q.x, e.z - q.z]) > 4.5), "{} {}", e.x, e.z);
        }
        let recorded: Vec<Row> = serde_json::from_str(include_str!("../../data/street-lifts.json")).unwrap();
        for r in &recorded {
            let inside = entrances().any(|e| {
                let (dx, dz) = (r.x - e.x, r.z - e.z);
                let (s, c) = js::sin_cos(e.yaw);
                js::abs(dx * c - dz * s) < e.width / 2. + 1. && js::abs(dx * s + dz * c) < e.length / 2. + 1.
            });
            assert!(!inside, "{} {}", r.x, r.z);
        }
    }
}
