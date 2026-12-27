//! What sets the stations of Line 6 round the Eungam loop apart: second names
//! in brackets on every kind of name sign, the tiled block on the island of
//! Eungam, ceilings that step down over the stairs on drums, the round arch
//! over exit 1 of Dokbawi and handrails on the ramps of two exits. Colours and
//! kinds of things are read off the photographs named at each piece. Where a
//! piece stands and how large it is are estimates.
use super::exit_form::{PANE, Site};
use super::line2_halls::Upper;
use super::line34_props::Block;
use super::platform_charts::wall_chart;
use crate::canvas::{Pen, hex};
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::signs::Signs;
use crate::scene::station_plaques::text;
use crate::scene::subway_entrances::Entrance;

/// Names in brackets on wall plaques, column sheets and door heads, Korean and
/// English. The walls of Eungam carry none (902, 3655, 4011).
pub fn second_name(route: &str, code: &str) -> Option<(&'static str, &'static str)> {
    if WEB_LOOK || route != "K6" {
        return None;
    }
    Some(match code {
        // 885, 25001, 26494, 2445
        "616" => ("신사", "Sinsa"),
        // 909, 2442, 26478
        "617" => ("명지대앞", "Myongji Univ."),
        // 3869, 3916
        "619" => ("성산", "Seongsan"),
        // 1208, 33291
        "622" => ("세아타워", "SeAH Tower"),
        // 1210, 3903
        "624" => ("서강", "Seogang"),
        // 1215, 28909
        "625" => ("서강대앞", "Sogang Univ."),
        // 1059, 2812, 2817, 3229, 3322
        "629" => ("용산구청", "Yongsan-gu Office"),
        // 3991, 3992
        "639" => ("고대병원앞", "Korea Univ. Hospital"),
        // 3872
        "640" => ("종암", "Jongam"),
        // 551, 18473, 20744
        "641" => ("동덕여대", "Dongduk Women's Univ."),
        // 3446, 18474, 23576
        "642" => ("한국과학기술연구원", "KIST"),
        // 887, 3871
        "646" => ("서울여대입구", "Seoul Women's Univ."),
        // 334, 4012, 20898
        "647" => ("서울의료원", "Seoul Medical Center"),
        _ => return None,
    })
}
/// The door heads of Eungam have a second name as well (5977, 5978).
pub fn head_name(route: &str, code: &str) -> Option<(&'static str, &'static str)> {
    if !WEB_LOOK && (route, code) == ("K6", "610") {
        return Some(("서울기독대학교", "Seoul Christian Univ."));
    }
    second_name(route, code)
}
/// English name on a door head, with the second one behind it.
pub fn head_english(route: &str, code: &str, name: &str) -> String {
    head_name(route, code).map_or_else(|| name.to_owned(), |(_, en)| format!("{name} ({en})"))
}
/// Both names on the orange column sheet, 384 px wide (1215, 2445, 20898).
/// False where the stop has one name only.
pub fn pillar_names(p: &Pen, stop: &Stop) -> bool {
    let Some((second, en)) = second_name("K6", &stop.code) else { return false };
    let white = hex(0xfafaf7);
    let row = |main: &str, rest: &str, y: f64, [big, small]: [f64; 2], [near, far]: [f64; 2]| {
        // Hangul fills its square, Latin letters about half of it.
        let first = js::length(main) as f64 * big * near;
        let last = js::length(rest) as f64 * small * far;
        let fit = js::min(1., 340. / (first + 10. + last));
        let left = 192. - (first + 10. + last) * fit / 2.;
        text(p, main, left + first * fit / 2., y, big * js::max(fit, 0.7), first * fit, white, 600, false);
        text(p, rest, left + (first + 10. + last / 2.) * fit, y + big * 0.08, small * js::max(fit, 0.7), last * fit, white, 600, false);
    };
    row(&stop.name, &format!("({second})"), 164., [72., 36.], [0.96, 0.9]);
    row(&stop.en, &format!("({en})"), 226., [38., 24.], [0.56, 0.52]);
    true
}

/// Offsets from the middle of the station. The block starts beyond the benches.
pub fn block_at(route: &str, id: &str) -> Option<Block> {
    (!WEB_LOOK && (route, id) == ("K6", "610")).then_some(Block { from: 40., to: 74., half: 0.9 })
}
/// Distance between the granite pilasters.
const BAY: f64 = 5.;
/// Eungam: part of the island is filled by a block of pinkish square tiles with
/// grey granite pilasters over a black foot. Name plaques on an orange band,
/// boards and machines line both faces (862, 902, 3655, 4011, 35568). Both
/// faces have the next stop on their right (862, 3655, 4011).
/// False for any other station.
pub fn tiled_block(b: &Batch, id: &str, [a, z]: [f64; 2], [x, half]: [f64; 2], [f, top]: [f64; 2], labels: &Signs) -> bool {
    if block_at(&b.course.line.code, id).is_none() {
        return false;
    }
    finish_materials(&b.kit);
    let (tile, black, granite) = (0xdbd0c4, 0x2a2829, 0x9b9a98);
    let (key, pitch) = (Wall::Square.material(), Wall::Square.pitch());
    let (stone, slab) = (Wall::Granite.material(), Wall::Granite.pitch());
    let foot = f + 0.12;
    for s in [-1., 1.] {
        let face = x + s * half;
        b.sweep(Mat::BASE, a, z, &[P3(face + s * 0.004, f, 0.5), P(face + s * 0.004, foot)], black, 1.6, 3.2);
        b.sweep(key, a, z, &[P3(face, foot, 0.95), P3(face, f + 1.8, 1.04), P3(face, top, 0.88)], tile, pitch, 3.2);
        for d in js::upto(a + BAY / 2., z - 0.3, BAY) {
            b.sweep(stone, d - 0.22, d + 0.22, &[P(face, foot), P(face + s * 0.018, foot), P(face + s * 0.018, top)], granite, slab, 3.2);
        }
        if let Some(plaque) = &labels.plaque {
            for &(y, size, tone) in &plaque.bands {
                let band = [P3(face + s * 0.024, y - size / 2., 0.647), P3(face + s * 0.024, y + size / 2., 0.647)];
                b.sweep(Mat::STRIP, a, z, &band, tone, 1., 3.2);
            }
            // The near face serves this train, the far one the train back.
            let name = labels.name_inside(s > 0., true);
            for d in [a + BAY * 2., a + BAY * 5.] {
                b.face(name, d, face + s * 0.05, plaque.at, plaque.width, plaque.height, s * HALF, WHITE, 0.);
            }
        }
        if let Some(charts) = &labels.charts {
            for d in [a + BAY * 3., a + BAY * 6.] {
                wall_chart(b, charts, d, face, s, f, true, None);
            }
        }
        machines(b, a + BAY, face, s, f);
        // White air purifier with louvres (902).
        let d = a + BAY * 4. - 1.4;
        b.box_(Mat::PAINT, d, face + s * 0.22, f + 0.95, 0.42, 1.9, 0.6, 0xe9ebea);
        for i in js::range(0., 7.) {
            b.box_(Mat::RUBBER, d, face + s * 0.432, f + 0.25 + i * 0.09, 0.006, 0.02, 0.48, 0x7d8183);
        }
    }
    for d in [a + 0.04, z - 0.04] {
        b.box_(Mat::BASE, d, x, (f + foot) / 2., half * 2. - 0.004, foot - f, 0.08, black);
        b.box_(Mat::BASE, d, x, (foot + top) / 2., half * 2. - 0.004, top - foot, 0.08, tile);
    }
    true
}
/// Drinks, a blue cabinet and coffee side by side (35568), without brands.
fn machines(b: &Batch, d: f64, face: f64, s: f64, f: f64) {
    let at = |out: f64| face + s * out;
    let mut from = d - 1.25;
    for (kind, wide, tall, deep, body) in [(0, 1.05, 1.83, 0.75, 0xe9ebec), (1, 0.7, 1.8, 0.6, 0x1f3f95), (2, 0.62, 1.8, 0.55, 0xe5bb36)] {
        let m = from + wide / 2.;
        from += wide + 0.03;
        b.box_(Mat::PAINT, m, at(deep / 2.), f + 0.05 + tall / 2., deep, tall, wide, body);
        let front = at(deep + 0.006);
        match kind {
            0 => {
                b.box_(Mat::LIGHT, m, front, f + 1.36, 0.012, 0.86, wide - 0.22, 0xdfe8ea);
                for (j, tone) in [0x3f79c0, 0x3a2c28, 0xb8473a].into_iter().enumerate() {
                    b.box_(Mat::PAINT, m, at(deep + 0.018), f + 1.08 + j as f64 * 0.27, 0.014, 0.13, wide - 0.32, tone);
                }
                b.box_(Mat::RUBBER, m, front, f + 0.42, 0.012, 0.17, wide - 0.4, 0x23262a);
            }
            1 => b.box_(Mat::STEEL, m - wide * 0.38, front, f + 1.05, 0.012, 0.16, 0.04, 0xb9bdbf),
            _ => {
                b.box_(Mat::LIGHT, m, front, f + 1.42, 0.012, 0.62, wide - 0.16, 0x9a6a45);
                b.box_(Mat::RUBBER, m, front, f + 0.95, 0.012, 0.22, 0.2, 0x23262a);
            }
        }
    }
}

/// The ceiling over the stairs of Eungam (34541) and Yeonsinnae (24599) comes
/// down in steps, and each step ends in a beige drum.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K6") || !matches!(id, "610" | "614") {
        return;
    }
    const STEP: f64 = 1.1;
    /// A little steeper than the stairs, which begin 2.9 m under the ceiling
    /// where the opening does. More than 2.2 m stay free over every tread.
    const RISE: f64 = 0.6;
    const DRUM: f64 = 0.26;
    let hall = upper.hall;
    if hall.open.is_some() || hall.doors || hall.moving.is_some() {
        return;
    }
    let (beige, drum) = (0xcbb9a6, 0xc3b4a4);
    let [w0, w1] = hall.well;
    for [l, r] in hall.holes() {
        let (l, r) = (l + 0.01, r - 0.01);
        for i in js::range(0., 5.) {
            let (from, to) = (w0 + STEP * i, w0 + STEP * (i + 1.));
            let low = hall.y - 0.5 + RISE * i;
            if to > w1 - 0.8 || low > upper.top - 0.5 {
                break;
            }
            b.box_(Mat::BASE, (from + to) / 2., (l + r) / 2., (low + upper.top) / 2., r - l, upper.top - low, STEP, beige);
            let y = low + DRUM - 0.02;
            b.rod(Mat::BASE, b.coord(to, l, y), b.coord(to, r, y), DRUM, drum, 0.);
        }
    }
}

/// Exit 1 of Dokbawi stands under a half barrel of glass on many thin hoops.
/// Spokes fan out over its closed end (20252).
pub fn arched(e: &Entrance) -> bool {
    // Exit 1 of Seoul Grand Park is seen in 25917. Exits 2 and 3 are taken to be like it.
    !WEB_LOOK && matches!((e.station, e.exit), ("독바위", "1") | ("대공원", "1" | "2" | "3"))
}
pub(super) fn both(b: &Batch, key: Mat, [p, q, r, s]: [Vector3; 4], color: u32) {
    b.quad(key, p, q, r, s, color, 1.);
    b.quad(key, s, r, q, p, color, 1.);
}
/// Draws that arch. False for any other exit.
/// Samgakji: a pale green vault, level in the middle and round at both sides, behind a thick
/// grey band (18949 for exit 6, 29229 for exit 2). The other arches there are taken to be
/// alike. All sizes are estimates.
fn vault(b: &Batch, e: &Entrance, s: &Site) -> bool {
    if WEB_LOOK || e.station != "삼각지" || e.roof != "arch" {
        return false;
    }
    const BEND: f64 = 0.85;
    const OUT: f64 = 0.3;
    const FOOT: f64 = 2.78;
    let wide = e.width / 2. + OUT;
    let (front, back) = (-e.length / 2. - 0.45, e.length / 2.);
    let bend = js::min(BEND, wide - 0.3);
    // Round the profile from the left foot to the right one, `lift` outside the panes.
    let mut round = vec![];
    for side in [-1., 1.] {
        for i in 0..=4 {
            let turn = f64::from(if side < 0. { i } else { 4 - i }) / 4. * PI / 2.;
            round.push((side, turn));
        }
    }
    let on = |(side, turn): (f64, f64), lift: f64, v: f64| {
        let (sin, cos) = js::sin_cos(turn);
        (s.point)(side * (wide - bend + (bend + lift) * cos), FOOT + (bend + lift) * sin, v)
    };
    let (glass, tone) = s.pane(Some(0xa9d3c8), PANE);
    let hoops = js::round((back - front) / 0.62);
    for pair in round.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        b.quad(glass, on(p, 0., front), on(p, 0., back), on(q, 0., back), on(q, 0., front), tone, 1.);
        for k in js::range_to(1., hoops) {
            let v = front + (back - front) * k / hoops;
            b.rod(Mat::STEEL, on(p, 0., v), on(q, 0., v), 0.03, 0x7f8588, 0.);
        }
        let (inside, outside, near, far) = (-0.12, 0.16, front - 0.06, front + 0.5);
        for v in [near, far] {
            both(b, Mat::PAINT, [on(p, inside, v), on(p, outside, v), on(q, outside, v), on(q, inside, v)], 0x8b9094);
        }
        for r in [inside, outside] {
            both(b, Mat::PAINT, [on(p, r, near), on(p, r, far), on(q, r, far), on(q, r, near)], 0x8b9094);
        }
    }
    // Eaves over the posts.
    for side in [-1., 1.] {
        (s.block)(Mat::STEEL, side * (wide - OUT / 2.), FOOT - 0.03, (front + back) / 2., OUT + 0.12, 0.1, back - front, 0x7f8588);
    }
    true
}
pub fn arch(b: &Batch, e: &Entrance, s: &Site) -> bool {
    if !arched(e) {
        return vault(b, e, s);
    }
    const PARTS: f64 = 12.;
    let park = e.station == "대공원";
    let (pale, green) = if park { (0xc9788a, 0x3c4446) } else { (0xaeb2b5, 0xb4bfae) };
    let radius = e.width / 2. - 0.13;
    let (front, back) = (-e.length / 2., e.length / 2. - 0.1);
    let on = |r: f64, i: f64, v: f64| {
        let (sin, cos) = js::sin_cos(PI * i / PARTS);
        (s.point)(-r * cos, 1.07 + r * sin, v)
    };
    let (glass, tone) = s.pane(None, PANE);
    let hoops = js::round((back - front) / 0.42);
    for i in js::range(0., PARTS) {
        b.quad(glass, on(radius, i, front), on(radius, i, back), on(radius, i + 1., back), on(radius, i + 1., front), tone, 1.);
        for k in js::range_to(1., hoops) {
            let v = front + (back - front) * k / hoops;
            b.rod(Mat::STEEL, on(radius, i, v), on(radius, i + 1., v), 0.025, green, 0.);
        }
        // Broad pale band round the mouth.
        let (rim, wide) = (radius - 0.03, radius + 0.2);
        for v in [front - 0.12, front + 0.12] {
            both(b, Mat::PAINT, [on(rim, i, v), on(wide, i, v), on(wide, i + 1., v), on(rim, i + 1., v)], pale);
        }
        for r in [rim, wide] {
            both(b, Mat::PAINT, [on(r, i, front - 0.12), on(r, i, front + 0.12), on(r, i + 1., front + 0.12), on(r, i + 1., front - 0.12)], pale);
        }
        // Closed end: a small half ring and spokes to the last hoop.
        let hub = radius * 0.26;
        b.quad(glass, on(0., i, back), on(radius, i, back), on(radius, i + 0.5, back), on(radius, i + 1., back), tone, 1.);
        b.rod(Mat::STEEL, on(hub, i, back), on(hub, i + 1., back), 0.025, green, 0.);
        if i > 0. && i % 2. == 0. {
            b.rod(Mat::STEEL, on(hub, i, back), on(radius, i, back), 0.022, green, 0.);
        }
    }
    b.rod(Mat::STEEL, on(radius, 0., back), on(radius, PARTS, back), 0.03, green, 0.);
    for i in [0., 2., 4., 6., 8., 10., PARTS] {
        b.rod(Mat::STEEL, on(radius, i, front), on(radius, i, back), 0.025, green, 0.);
    }
    if park {
        // The pink band goes on down to the ground.
        for side in [-1., 1.] {
            (s.block)(Mat::PAINT, side * (radius + 0.085), 0.535, front, 0.23, 1.07, 0.24, pale);
        }
        return true;
    }
    // Bell lamp under the crown.
    let v = front + 0.9;
    let crown = 1.07 + radius;
    b.rod(Mat::STEEL, (s.point)(0., crown, v), (s.point)(0., crown - 0.3, v), 0.015, 0x6d7274, 0.);
    b.rod(Mat::STEEL, (s.point)(0., crown - 0.28, v), (s.point)(0., crown - 0.42, v), 0.13, 0x8f9496, 0.);
    b.rod(Mat::LAMP, (s.point)(0., crown - 0.42, v), (s.point)(0., crown - 0.44, v), 0.11, 0xfff4dc, 0.);
    true
}

/// Handrails along the ramp in front of exit 3 of Eungam (20784, 29079, 34191)
/// and exit 4 of Gusan (24652), and on both sides at exit 2 of Daeheung
/// (20746). Someone who walks in has the local +u on the left, where the ramp
/// of the first two lies.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK || !matches!((e.station, e.exit), ("응암", "3") | ("구산", "4") | ("대흥", "2")) {
        return;
    }
    const REACH: f64 = 2.4;
    let front = -e.length / 2.;
    let steel = 0xb7bcbe;
    let edge = e.width / 2. - 0.13;
    let near = if e.station == "대흥" { -edge } else { 0.12 };
    for u in [near, edge] {
        // The paving slopes evenly from the threshold to the pavement.
        let end = (s.ground)(u, front - e.apron[2]) + 0.05;
        if !end.is_finite() || js::abs(end) > 1.2 {
            continue;
        }
        let at = |t: f64, h: f64| (s.point)(u, h + end * REACH * t / js::max(REACH, e.apron[2]), front - 0.05 - REACH * t);
        for h in [0.5, 0.88] {
            b.rod(Mat::STEEL, at(0., h), at(1., h), 0.022, steel, 0.);
        }
        for t in [0., 0.5, 1.] {
            b.rod(Mat::STEEL, at(t, 0.), at(t, 0.88), 0.022, steel, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_line_6_has_these_second_names() {
        assert_eq!(second_name("K5", "616"), None);
        assert_eq!(second_name("K6", "610"), None);
        if !WEB_LOOK {
            assert_eq!(second_name("K6", "617").map(|n| n.0), Some("명지대앞"));
            assert_eq!(head_english("K6", "616", "Saejeol"), "Saejeol (Sinsa)");
        }
    }
}
