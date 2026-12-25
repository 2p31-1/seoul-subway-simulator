//! Line 3 from Wonheung to Muakjae, read station by station from the photographs
//! named at each piece: the glass roofs of Wonheung and Samsong, the house over
//! exit 7 of Yeonsinnae, tiles beside the stairs of three stations, a mural and
//! benches in the halls. Sizes and places are estimates. Pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k3_survey::sheet;
use super::line2_halls::Upper;
use super::nine_ceiling::Room;
use crate::canvas::{Pen, hex};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::station_plaques::text;
use crate::scene::subway_entrances::Entrance;

// ---- Halls ----

/// Called by k3_survey.rs for halls without windows and doors on the lines `K3`.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    match id {
        "323" => mural(b, upper),
        "325" => benches(b, upper, room),
        _ => super::k3_centre::hall(b, id, upper, room),
    }
}
/// Yeonsinnae: grey stone round the foot of the white columns (24335).
pub fn shaft(b: &Batch, id: &str, [d, x, y]: [f64; 3], r: f64) {
    super::k3_centre::shaft(b, id, [d, x, y], r);
    if id == "321" {
        b.pole(Mat::BASE, d, x, y + 0.44, r + 0.014, 0.6, 0x9b9994);
    }
}
/// Nokbeon: broken tiles in brick red and pink beside the gates (39458, 39462).
fn mural(b: &Batch, upper: &Upper) {
    let &Hall { a, y, gate, left, .. } = upper.hall;
    let half = 2.;
    let d = gate - 9.4;
    if d - half < a + 0.3 || !(upper.bare)(d, half, 0) {
        return;
    }
    let high = upper.top - y - 0.6;
    let key = print(b, "Nokbeon mural", 800., 460., 0.85, |p| shards(p, 800., 460.));
    b.face(key, d, left + 0.014, y + 0.15 + high / 2., half * 2., high, HALF, WHITE, 0.);
}
fn shards(p: &Pen, w: f64, h: f64) {
    const N: usize = 40;
    const M: usize = 14;
    let rng = random(323.);
    p.set_fill_style(hex(0x6e5a50));
    p.fill_rect(0., 0., w, h);
    let (u, v) = (w / N as f64, h / M as f64);
    for i in 0..N {
        for j in 0..M {
            let (s, t) = (i as f64 / N as f64, j as f64 / M as f64);
            // Two ridges of red across a pink ground, with ragged edges.
            let wave = 0.5 + 0.22 * js::sin(s * 11.) + 0.1 * js::sin(s * 27. + 1.);
            let ragged = (rng.next() - 0.5) * 0.16;
            let red = js::abs(t + ragged - wave) < 0.13 || t + ragged > wave + 0.36;
            let tone = rng.next();
            let color = match red {
                true if tone < 0.5 => 0xa9614a,
                true => 0x9b5440,
                false if tone < 0.12 => 0xe6dcc4,
                false if tone < 0.55 => 0xcfa898,
                false => 0xc49a8b,
            };
            p.set_fill_style(hex(color));
            p.fill_rect(i as f64 * u + 1., j as f64 * v + 1., u - 2., v - 2.);
        }
    }
}
/// Muakjae: eight-sided benches with a wooden back in the middle, by the left
/// wall (35244, 39468).
fn benches(b: &Batch, upper: &Upper, room: &Room) {
    const SIDE: f64 = 0.92;
    let &Room { left, gate, z, y, lane, .. } = room;
    let x = left + 1.9;
    for d in [gate + 9.4, gate + 13.4] {
        let clear = upper.posts.iter().all(|&[p, q, r, _]| js::hypot(&[p - d, q - x]) > r + SIDE + 0.35);
        if d + SIDE > z - 4. || js::abs(lane - x) < SIDE + 0.6 || !clear {
            continue;
        }
        b.octagon(Mat::BASE, d, x, y + 0.17, 0.62, 0.34, 0xb5b0a6);
        b.octagon(Mat::PAINT, d, x, y + 0.39, SIDE, 0.1, 0x74402c);
        b.octagon(Mat::BASE, d, x, y + 0.443, SIDE - 0.1, 0.012, 0xc6b8a2);
        for (r, low) in [(0.4, 0.45), (0.36, 0.58), (0.32, 0.71)] {
            b.octagon(Mat::PAINT, d, x, y + low + 0.065, r, 0.13, 0x67331f);
        }
        b.face(Mat::SHADOW, d, x, y + 0.016, 2.3, 2.3, 0., WHITE, -HALF);
    }
}

// ---- Exits ----

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    /// Colour of the steel, height at the far end and whether a board hangs in
    /// the mouth.
    Lean {
        steel: u32,
        low: f64,
        board: bool,
    },
    House,
}
fn roof_of(e: &Entrance) -> Option<Roof> {
    if WEB_LOOK {
        return None;
    }
    Some(match (e.station, e.exit) {
        // 4383, 18981, 25660, 25530, 25783, 25782. The fifth is another one (25531),
        // the eighth was not photographed.
        ("원흥", "1" | "2" | "3" | "4" | "6" | "7") => Roof::Lean { steel: 0xe2e3dd, low: 1.75, board: false },
        // 4381, 28195.
        ("삼송", "1" | "3") => Roof::Lean { steel: 0xcfc7b6, low: 1.4, board: true },
        // 23792.
        ("연신내", "7") => Roof::House,
        _ => return None,
    })
}
/// Whether an exit has a roof of this file. It brings its own posts and panes.
pub fn own_roof(e: &Entrance) -> bool {
    roof_of(e).is_some() || super::k3_centre::own_roof(e)
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e) {
        Some(Roof::Lean { steel, low, board }) => lean_glass(b, e, s, steel, low, board),
        Some(Roof::House) => house(b, e, s),
        None => super::k3_centre::roof(b, e, s),
    }
}
/// Height of the glass at the part `t` from the eaves over the mouth to the far
/// end, which lies at `low`.
fn slope(t: f64, low: f64) -> f64 {
    const HIGH: f64 = 3.4;
    const KNEE: f64 = 0.45;
    let level = HIGH - 0.35 * js::min(1., t / KNEE);
    level - (HIGH - 0.35 - low) * js::pow(js::max(0., (t - KNEE) / (1. - KNEE)), 1.5)
}
/// Glass that is high over the mouth and comes down behind it, on struts that
/// spread in pairs from the walls beside the stairs.
fn lean_glass(b: &Batch, e: &Entrance, s: &Site, steel: u32, low: f64, board: bool) {
    const N: usize = 9;
    const CLEAR: u32 = 0xc3d8d3;
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.13;
    let [left, right, ahead, _] = e.apron;
    // The eaves stay over the paving of the exit.
    let out = edge + 0.13 + js::max(0., js::min(0.3, js::min(left, right)));
    let tip = front - js::max(0., js::min(0.9, ahead - 0.3));
    let part = |v: f64| (v - tip) / (back - tip);
    let half = |v: f64| out + (edge - out) * part(v);
    let top = |u: f64, v: f64| (s.point)(u * half(v), slope(part(v), low), v);
    let at = |i: usize| tip + (back - tip) * i as f64 / N as f64;
    for i in 0..N {
        let (v, q) = (at(i), at(i + 1));
        sheet(b, Mat::GLASS, [top(-1., v), top(1., v), top(1., q), top(-1., q)], CLEAR, 1.);
        for u in [-1., -0.33, 0.33, 1.] {
            let thick = if js::abs(u) == 1. { 0.06 } else { 0.03 };
            b.rod(Mat::STEEL, top(u, v), top(u, q), thick, steel, 0.);
        }
        // Panes down to the coping, from the mouth on.
        let (v, q) = (js::max(front, v), js::max(front, q));
        if q - v > 0.02 {
            for side in [-1., 1.] {
                let foot = |v: f64| (s.point)(side * edge, 1.07, v);
                sheet(b, Mat::GLASS, [foot(v), foot(q), top(side, q), top(side, v)], CLEAR, 1.);
            }
        }
    }
    for i in 0..=N {
        b.rod(Mat::STEEL, top(-1., at(i)), top(1., at(i)), 0.045, steel, 0.);
    }
    for side in [-1., 1.] {
        for k in [0.05, 0.36, 0.67] {
            let foot = front + e.length * k;
            for lean in [-0.75, 0.75] {
                let v = js::max(tip + 0.12, js::min(back - 0.1, foot + lean));
                b.rod(Mat::STEEL, (s.point)(side * (edge + 0.03), 1.05, foot), top(side, v), 0.07, steel, 0.);
            }
        }
        // Granite at the ends of both walls.
        (s.block)(Mat::BASE, side * edge, 0.58, front + 0.22, 0.34, 1.16, 0.46, 0xc3c0b8);
    }
    let foot = |u: f64| (s.point)(u * edge, 1., back - 0.03);
    sheet(b, Mat::GLASS, [foot(-1.), foot(1.), top(1., back - 0.03), top(-1., back - 0.03)], CLEAR, 1.);
    if board {
        plate(b, e, s, [2.72, front - 0.05], 1.9);
        for u in [-0.8, 0.8] {
            (s.block)(Mat::STEEL, u, 3., front - 0.05, 0.03, 0.4, 0.03, 0x5b5e62);
        }
    }
}
/// Name and number on a dark board, at a height and a distance.
pub(super) fn plate(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2], wide: f64) {
    let key = print(b, &format!("K3 north exit {} {}", e.station, e.exit), 640., 88., 1., |p| {
        p.set_fill_style(hex(0x26282b));
        p.fill_rect(0., 0., 640., 88.);
        p.set_fill_style(hex(0xe8862f));
        p.begin_path();
        p.arc(56., 44., 24., 0., js::PI * 2.);
        p.fill();
        text(p, "3", 56., 46., 32., 40., hex(0x26282b), 700, false);
        text(p, e.station, 210., 46., 52., 210., hex(0xf8f7ee), 700, false);
        text(p, e.en, 410., 48., 26., 170., hex(0xf8f7ee), 500, false);
        text(p, e.exit, 584., 46., 58., 60., hex(0xffca34), 700, false);
    });
    let high = wide * 88. / 640.;
    (s.block)(Mat::RUBBER, 0., h, v, wide + 0.05, high + 0.05, 0.1, 0x26282b);
    (s.block)(key, 0., h, v - 0.056, wide, high, 0.008, 0xffffff);
}
/// Yeonsinnae: a closed house of blue-grey sheets with glass doors (23792).
fn house(b: &Batch, e: &Entrance, s: &Site) {
    const SHEET: u32 = 0x9fb0b9;
    const JOINT: u32 = 0x6f7d85;
    let (w, l, front, back) = (e.width, e.length, -e.length / 2., e.length / 2.);
    let (eaves, top) = (2.62, 3.5);
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * (w / 2. + 0.01), eaves / 2., 0., 0.1, eaves, l, SHEET);
        for v in [-0.25, 0.25] {
            (s.block)(Mat::BASE, side * (w / 2. + 0.01), eaves / 2., v * l, 0.106, eaves, 0.014, JOINT);
        }
        (s.block)(Mat::BASE, side * (w / 2. + 0.01), 1.3, 0., 0.106, 0.014, l, JOINT);
        // Piers beside the mouth.
        (s.block)(Mat::BASE, side * (w / 2. - 0.2), eaves / 2., front + 0.12, 0.4, eaves, 0.3, SHEET);
        (s.block)(Mat::BASE, side * (w / 2. - 0.2), 1.3, front + 0.12, 0.406, 0.014, 0.306, JOINT);
    }
    (s.block)(Mat::BASE, 0., eaves / 2., back - 0.03, w, eaves, 0.1, SHEET);
    (s.block)(Mat::BASE, 0., (eaves + top) / 2., 0., w + 0.16, top - eaves, l + 0.16, SHEET);
    (s.block)(Mat::BASE, 0., eaves + 0.44, 0., w + 0.166, 0.014, l + 0.166, JOINT);
    // One leaf stands open behind the other.
    let mouth = w - 0.8;
    let v = front + 0.24;
    (s.block)(Mat::STEEL, 0., 2.2, v, mouth, 0.08, 0.1, 0x8f979b);
    (s.block)(Mat::GLASS, 0., 2.42, v, mouth, 0.36, 0.03, 0x9fb9c0);
    for (u, v) in [(-0.34, v), (-0.3, v + 0.07), (0.34, v), (0.3, v + 0.07)] {
        (s.block)(Mat::GLASS, u * mouth, 1.08, v, mouth * 0.3, 2.14, 0.03, 0x9fb9c0);
        for k in [-0.15, 0.15] {
            (s.block)(Mat::STEEL, (u + k) * mouth, 1.08, v, 0.04, 2.16, 0.05, 0xb4b9bb);
        }
    }
    plate(b, e, s, [2.42, front - 0.1], mouth);
}

/// Band of tiles beside the stairs: from, to and colour.
type Course = (f64, f64, u32);
pub(super) struct Kerb {
    pub(super) wall: Wall,
    pub(super) courses: &'static [Course],
    /// Slanting bands that lean one way and the other in turn.
    pub(super) slant: Option<u32>,
}
/// Muakjae: pairs of olive lines on pale tiles (20244, 28342, 30290).
static MUAKJAE: Kerb = Kerb {
    wall: Wall::Square,
    courses: &[(0.03, 0.95, 0xdcdac4), (0.2, 0.25, 0x8a9468), (0.33, 0.38, 0x8a9468), (0.62, 0.67, 0x8a9468), (0.75, 0.8, 0x8a9468)],
    slant: None,
};
/// Hongje: rows in white, tan and brown (31420, 4481, 1113, 1116).
static HONGJE: Kerb =
    Kerb { wall: Wall::Upright, courses: &[(0.03, 0.2, 0xcba877), (0.2, 0.4, 0xe9e4d6), (0.4, 0.6, 0xcba877), (0.6, 0.8, 0xa5633c), (0.8, 0.95, 0xe9e4d6)], slant: None };
/// Gupabal: brown figures in cream brick (28355, 29547).
static GUPABAL: Kerb = Kerb { wall: Wall::Brick, courses: &[(0.03, 0.95, 0xcfc2a4)], slant: Some(0x93694f) };

/// Tiles on the inner faces of the walls round the stairs.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK {
        return;
    }
    let kerb = match e.station {
        "무악재" => &MUAKJAE,
        "홍제" => &HONGJE,
        "구파발" if matches!(e.exit, "1" | "2") => &GUPABAL,
        _ => match super::k3_centre::kerb(e) {
            Some(kerb) => kerb,
            None => return,
        },
    };
    finish_materials(&b.kit);
    let (key, pitch) = (kerb.wall.material(), kerb.wall.pitch());
    // Just inside the lining of subway_entrances.rs.
    let edge = e.width / 2. - 0.13 - 0.128;
    let (from, to) = (-e.length / 2. + 0.77, e.length / 2. - 0.226);
    let paint = |at: &dyn Fn(f64, f64) -> Vector3, corners: [[f64; 2]; 4], color: u32| {
        let [p, q, r, t] = corners.map(|[v, h]| (at(v, h), [h / pitch, v / pitch]));
        b.quad_uv(key, [p, q, r, t], tint(color, 0.95));
        b.quad_uv(key, [t, r, q, p], tint(color, 0.95));
    };
    for side in [-1., 1.] {
        for (i, &(low, high, color)) in kerb.courses.iter().enumerate() {
            // Lines lie over the first course.
            let u = side * (edge - if i > 0 && kerb.courses[0].1 > low { 0.004 } else { 0. });
            paint(&|v, h| (s.point)(u, h, v), [[from, low], [from, high], [to, high], [to, low]], color);
        }
        let Some(color) = kerb.slant else { continue };
        let (low, high, wide) = (0.03, 0.95, 0.6);
        let rise = high - low;
        let mut v = from + 0.1;
        let mut up = true;
        while v + wide + rise < to {
            let (p, q) = if up { (v, v + rise) } else { (v + rise, v) };
            paint(&|v, h| (s.point)(side * (edge - 0.004), h, v), [[p, low], [q, high], [q + wide, high], [p + wide, low]], color);
            v += rise + if up { 0. } else { wide + 0.3 };
            up = !up;
        }
    }
    for &(low, high, color) in kerb.courses {
        let v = to - if high - low < 0.1 { 0.004 } else { 0. };
        paint(&|u, h| (s.point)(u, h, v), [[-edge, low], [-edge, high], [edge, high], [edge, low]], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::wall_patterns::wall_pattern;

    #[test]
    fn rows_of_the_halls_can_be_read() {
        for id in ["320", "322", "323", "324", "325"] {
            assert!(wall_pattern("K3 hall", id, 0.).is_some(), "{id}");
        }
    }
    #[test]
    fn roofs_come_down_behind_the_mouth() {
        for low in [1.4, 1.75] {
            let line: Vec<f64> = (0..=20).map(|i| slope(f64::from(i) / 20., low)).collect();
            assert!(line.windows(2).all(|p| p[0] > p[1]), "{line:?}");
            assert!((line[20] - low).abs() < 1e-9);
        }
    }
    #[test]
    fn the_mural_can_be_painted() {
        shards(&Pen::new(800., 460.), 800., 460.);
    }
}
