//! Line 5: ceilings, bands and pictures that single ticket halls have. The
//! tools are those of k5_survey.rs and k5_west.rs.
//! What the parts are is read off the photographs named at each of them. Sizes,
//! places and the drawing inside the pictures are estimates.
use super::hall_fittings::print;
use super::k5_survey::belt;
use super::k5_west::{between_rows, gate_bay, octagon};
use super::line2_halls::Upper;
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::station_plaques::text;

/// Below the trays of the common lamps, as in k5_west.rs.
const LID: f64 = 0.075;

/// Called when the common hall stands, before the other pieces of the line.
pub(super) fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK {
        return;
    }
    let hall = upper.hall;
    match id {
        "513" => pleats(b, upper),
        "514" => {
            light_well(b, upper);
            back_picture(b, upper, "Magok leaves", [8., 2.2], leaves);
        }
        "516" => {
            // 33576, 38097. How far apart the bands lie is an estimate.
            for k in js::range(-2., 3.) {
                lattice(b, upper, [hall.gate + 1.8 + k * 3.6, 0.6], 0x2f2721, 0x7a6353);
            }
        }
        "517" => downlit_lattice(b, upper),
        "519" => {
            coves(b, upper);
            let x = back_picture(b, upper, "Sinjeong village", [4., 2.3], village);
            octagon(b, hall.a + 2.4, x, hall.y);
        }
        // 32450, 39389.
        "521" => side_picture(b, upper, "Omokgyo mosaic", [5., 2.2], mosaic),
        "522" => tall_wall(b, upper),
        // 24630 and 41013 to 41016.
        "526" => side_picture(b, upper, "Yeouido flock", [10., 2.4], flock),
        // 24297, 24298. Of the two below 29704, 53966 and 32833.
        "529" => belt(b, upper, [1.4, 1.6], 0xd58a4a),
        "531" => belt(b, upper, [1.45, 1.65], 0x2f9a5f),
        "535" => belt(b, upper, [1.95, 2.15], 0x2f9a5f),
        "538" => squares(b, upper),
        // 19150. Older photographs show another ceiling.
        "547" => truss(b, upper, 0x7d7468, Some(0x24201d)),
        // 26499, 32631, 33943.
        "552" => truss(b, upper, 0xb8bab8, None),
        "554" => keels(b, upper),
        "558" => corners(b, upper),
        _ => {}
    }
}
/// Cream pleats across the ceiling at the gates of Songjeong, with short lamps
/// along both edges in a dark frame (31849, 38129).
fn pleats(b: &Batch, upper: &Upper) {
    const PITCH: f64 = 0.6;
    const DEEP: f64 = 0.22;
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    let (mid, wide) = ((left + right) / 2., right - left);
    let lid = upper.top - LID;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0x9a9068, 1., 3.2);
    let count = js::floor((v - u) / PITCH);
    let (slope, long) = (js::atan2(DEEP, PITCH / 2.), js::hypot(&[DEEP, PITCH / 2.]));
    for k in js::range(0., count) {
        for o in [-1., 1.] {
            b.box_r(Mat::BASE, u + (k + 0.5) * PITCH + o * PITCH / 4., mid, lid - DEEP / 2., wide - 0.7, 0.016, long, 0xcfc49a, 0., o * slope, 0.);
        }
    }
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.box_(Mat::PAINT, (u + v) / 2., x + s * 0.05, lid - 0.12, 0.1, 0.24, v - u, 0x2b2e30);
        for d in js::upto(u + 0.6, v - 0.4, 1.2) {
            b.box_(Mat::LAMP, d, x + s * 0.24, lid - 0.1, 0.1, 0.05, 0.6, 0xf4f3ea);
        }
    }
}
/// A long bright field over the hall inside the gates of Magok (27818, 28766,
/// 31844). The hall has no room above, so that it is flush here and not sunk.
fn light_well(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let (u, v) = (hall.a + 1., hall.gate - 2.);
    if hall.tall.is_some() || hall.high.is_some() || v - u < 3. {
        return;
    }
    let Some([left, right]) = between_rows(upper) else { return };
    let (mid, half) = ((left + right) / 2., js::min(1.75, (right - left) / 2. - 0.2));
    let lid = upper.top - LID;
    b.sweep(Mat::LAMP, u, v, &[P(mid - half, lid), P(mid + half, lid)], 0xedf2eb, 1., 3.2);
    for s in [-1., 1.] {
        b.box_(Mat::BASE, (u + v) / 2., mid + s * half, lid - 0.06, 0.1, 0.2, v - u, 0xdfe3da);
        b.box_(Mat::BASE, (u + v) / 2. + s * (v - u) / 2., mid, lid - 0.06, half * 2. + 0.1, 0.2, 0.1, 0xdfe3da);
    }
    for d in js::upto(u + 0.6, v - 0.3, 0.6) {
        b.box_(Mat::BASE, d, mid, lid - 0.03, half * 2., 0.06, 0.03, 0xd2d6cd);
    }
}
/// Open cells across the whole ceiling round `d`, `wide` along the hall.
fn lattice(b: &Batch, upper: &Upper, [d, wide]: [f64; 2], ground: u32, rib: u32) {
    const CELL: f64 = 0.2;
    let hall = upper.hall;
    if hall.tall.is_some() || hall.high.is_some() || d - wide < hall.a || d + wide > hall.z - 1. {
        return;
    }
    let (u, v, left, right) = (d - wide / 2., d + wide / 2., hall.left, hall.right);
    let lid = upper.top - LID;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], ground, 1., 3.2);
    let (rows, columns) = (js::round(wide / CELL), js::round((right - left) / CELL));
    for k in js::range(0., rows + 1.) {
        b.box_(Mat::PAINT, u + wide * k / rows, (left + right) / 2., lid - 0.03, right - left, 0.06, 0.018, rib);
    }
    for i in js::range(1., columns) {
        b.box_(Mat::PAINT, d, left + (right - left) * i / columns, lid - 0.03, 0.018, 0.06, wide, rib);
    }
}
/// The same at the gates of Hwagok, with round lamps in it (31832, 33574).
fn downlit_lattice(b: &Batch, upper: &Upper) {
    if gate_bay(upper).is_none() {
        return;
    }
    let hall = upper.hall;
    let d = hall.gate + 0.3;
    lattice(b, upper, [d, 1.8], 0x2c3436, 0x6d7a76);
    for x in js::upto(hall.left + 0.8, hall.right - 0.5, 1.3) {
        b.pole(Mat::STEEL, d, x, upper.top - LID - 0.05, 0.14, 0.05, 0xc9cccb);
        b.pole(Mat::LAMP, d, x, upper.top - LID - 0.078, 0.115, 0.012, 0xfdf6e6);
    }
}
/// Two broad grooves with warm light along the hall and small round lamps
/// beside them at the gates of Sinjeong (32458).
fn coves(b: &Batch, upper: &Upper) {
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    let (mid, wide, lid) = ((left + right) / 2., right - left, upper.top - LID);
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0xd9d0b4, 1., 3.2);
    for s in [-1., 1.] {
        let x = mid + s * wide * 0.25;
        b.box_(Mat::LAMP, (u + v) / 2., x, lid - 0.006, 0.7, 0.01, v - u - 0.6, 0xfff3d6);
        for o in [-0.37, 0.37] {
            b.box_(Mat::BASE, (u + v) / 2., x + o, lid - 0.05, 0.06, 0.1, v - u - 0.5, 0xe4dcc4);
        }
    }
    for d in js::upto(u + 0.8, v - 0.5, 1.5) {
        for x in [left + 0.4, mid, right - 0.4] {
            b.pole(Mat::LAMP, d, x, lid - 0.008, 0.08, 0.016, 0xfff8ea);
        }
    }
}
/// Dark joints between the square sheets of the ceiling of Singeumho (26803,
/// 31663, 31664).
fn squares(b: &Batch, upper: &Upper) {
    const SHEET: f64 = 0.6;
    const JOINT: u32 = 0x6e5a4c;
    let hall = upper.hall;
    if hall.tall.is_some() || hall.high.is_some() {
        return;
    }
    let (u, v, left, right) = (hall.a + 0.1, hall.z - 0.1, hall.left + 0.05, hall.right - 0.05);
    let y = upper.top - 0.004;
    for d in js::upto(u + SHEET, v, SHEET) {
        b.box_(Mat::BASE, d, (left + right) / 2., y, right - left, 0.008, 0.02, JOINT);
    }
    for x in js::upto(left + SHEET, right, SHEET) {
        b.box_(Mat::BASE, (u + v) / 2., x, y, 0.02, 0.008, v - u, JOINT);
    }
}
/// Steel tubes in two square nets with slanting ones between them, over the
/// gates. `ground` is the dark above it where the ceiling is taken away.
fn truss(b: &Batch, upper: &Upper, steel: u32, ground: Option<u32>) {
    const DEEP: f64 = 0.42;
    const TUBE: f64 = 0.03;
    let Some([u, v]) = gate_bay(upper) else { return };
    let Some([left, right]) = between_rows(upper) else { return };
    // Outside the boards and the display of the gates, which hang as low as the rods.
    let (u, v) = (js::max(u, upper.hall.gate + 1.5), js::min(v, upper.hall.gate + 6.));
    if v - u < 2.4 {
        return;
    }
    let lid = upper.top - LID;
    if let Some(ground) = ground {
        b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], ground, 1., 3.2);
    }
    let (rows, columns) = (js::max(2., js::round((v - u) / 1.2)), js::max(2., js::round((right - left) / 1.2)));
    let (long, wide) = ((v - u) / rows, (right - left) / columns);
    let (high, low) = (lid - 0.05, lid - 0.05 - DEEP);
    let rod = |[d0, x0, y0]: [f64; 3], [d1, x1, y1]: [f64; 3]| b.rod(Mat::STEEL, b.coord(d0, x0, y0), b.coord(d1, x1, y1), TUBE, steel, 0.);
    for k in js::range(0., rows + 1.) {
        let d = u + k * long;
        rod([d, left, high], [d, right, high]);
        if k < rows {
            rod([d + long / 2., left + wide / 2., low], [d + long / 2., right - wide / 2., low]);
        }
    }
    for i in js::range(0., columns + 1.) {
        let x = left + i * wide;
        rod([u, x, high], [v, x, high]);
        if i < columns {
            rod([u + long / 2., x + wide / 2., low], [v - long / 2., x + wide / 2., low]);
        }
    }
    for k in js::range(0., rows) {
        for i in js::range(0., columns) {
            let (d, x) = (u + (k + 0.5) * long, left + (i + 0.5) * wide);
            for (p, q) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                rod([d, x, low], [d + p * long, x + q * wide, high]);
            }
        }
    }
}
/// White beams that taper downwards lie aslant between the columns of Gangil,
/// with violet light in the gaps (42777, 42825, 42884).
fn keels(b: &Batch, upper: &Upper) {
    const PALE: u32 = 0xe4e3de;
    let hall = upper.hall;
    if hall.tall.is_some() || hall.high.is_some() {
        return;
    }
    let Some([left, right]) = between_rows(upper) else { return };
    let (u, v) = (js::max(hall.a + 1., hall.gate - 8.), hall.z - 3.);
    let (mid, wide, lid) = ((left + right) / 2., right - left - 0.3, upper.top - LID);
    // How far the ends of a beam lie before and behind its middle.
    let lean = wide / 2. * js::sin(0.3);
    for (i, d) in js::upto(u + 1., v - 1., 1.8).enumerate() {
        // Keep clear of the boards over the gates and of the long one beyond them.
        if js::abs(d - hall.gate) < 1.5 + lean || js::abs(d - hall.gate - 6.5) < 0.3 + lean {
            continue;
        }
        for (k, thick) in [0.34, 0.24, 0.14, 0.06].into_iter().enumerate() {
            b.box_r(Mat::BASE, d, mid, lid - 0.045 - 0.09 * k as f64, wide, 0.09, thick, PALE, 0.3, 0., 0.);
        }
        if i % 2 == 0 {
            b.box_r(Mat::LAMP, d + 0.32, mid, lid - 0.01, wide * 0.6, 0.02, 0.1, 0x5a509a, 0.3, 0., 0.);
        }
    }
}
/// Yellow and blue panels from floor to ceiling where the hall of Hanam
/// Geomdansan turns to the exits (45724, 45734, 45737).
fn corners(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let tall = upper.top - hall.y - 0.14;
    for (x, s, color) in [(hall.left, 1., 0xd9a520), (hall.right, -1., 0x2f7fb0)] {
        b.box_(Mat::PAINT, hall.z - 0.5, x + s * 0.012, hall.y + 0.13 + tall / 2., 0.024, tall, 0.96, color);
    }
}
/// Lemon and pale blue panels between teal stripes face the stairs of
/// Yangpyeong, with a picture of blue whirls (29826, 35005).
fn tall_wall(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let (mid, wide) = ((hall.left + hall.right) / 2., js::min(9., hall.right - hall.left - 1.));
    let (y, tall) = (hall.y + 0.2, upper.top - hall.y - 0.4);
    let count = js::round(wide / 1.8);
    let step = wide / count;
    for i in js::range(0., count) {
        let x = mid - wide / 2. + (i + 0.5) * step;
        b.box_(Mat::BASE, hall.a + 0.012, x, y + tall / 2., step, tall, 0.024, if i % 2. == 0. { 0xd5dcc4 } else { 0xb9d3d3 });
        if i > 0. {
            b.box_(Mat::PAINT, hall.a + 0.016, x - step / 2., y + tall / 2., 0.25, tall, 0.032, 0x2f9fae);
        }
    }
    let key = print(b, "Yangpyeong whirls", 1024., 192., 0.9, whirls);
    b.face(key, hall.a + 0.04, mid, y + tall * 0.6, 4.8, 0.9, PI, 0xffffff, 0.);
}
/// Hang a picture on the wall behind the stairs, which faces the gates. It keeps its
/// proportions where there is less room. Gives back its middle.
fn back_picture(b: &Batch, upper: &Upper, name: &str, [w, h]: [f64; 2], draw: fn(&Pen)) -> f64 {
    let hall = upper.hall;
    let k = js::min(1., (hall.right - hall.left - 1.) / w);
    let x = (hall.left + hall.right) / 2.;
    let key = print(b, name, 1024., js::round(1024. * h / w), 0.9, draw);
    b.box_(Mat::STEEL, hall.a + 0.012, x, hall.y + 1.55, w * k + 0.08, h * k + 0.08, 0.024, 0x6d7072);
    b.face(key, hall.a + 0.03, x, hall.y + 1.55, w * k, h * k, PI, 0xffffff, 0.);
    x
}
/// Hang a picture on the first bare stretch of a side wall, inside the gates if there is
/// room. Machines and maps, which `bare` does not know, fill the first metres outside.
fn side_picture(b: &Batch, upper: &Upper, name: &str, [w, h]: [f64; 2], draw: fn(&Pen)) {
    let hall = upper.hall;
    for k in [1., 0.75, 0.5] {
        let half = w * k / 2.;
        for o in [-7., -9., 12.2, -3.2, 3.2] {
            for (i, x, s) in [(0, hall.left, 1.), (1, hall.right, -1.)] {
                let d = hall.gate + o + js::sign(o) * half;
                if d - half < hall.a + 0.3 || d + half > hall.z - 0.3 || !(upper.bare)(d, half, i) {
                    continue;
                }
                let key = print(b, name, 1024., js::round(1024. * h / w), 0.9, draw);
                b.face(key, d, x + s * 0.02, hall.y + 0.25 + h * k / 2., w * k, h * k, s * PI / 2., 0xffffff, 0.);
                return;
            }
        }
    }
}

fn fill(p: &Pen, color: u32, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(hex(color));
    p.fill_rect(x, y, w, h);
}
fn disc(p: &Pen, color: u32, x: f64, y: f64, r: f64) {
    p.set_fill_style(hex(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// A pointed leaf from `x`, `y` in the direction `turn`.
fn leaf(p: &Pen, color: u32, [x, y]: [f64; 2], long: f64, turn: f64) {
    p.set_fill_style(hex(color));
    p.begin_path();
    p.move_to(x, y);
    for (u, v) in [(0.25, 0.16), (0.5, 0.2), (0.75, 0.13), (1., 0.), (0.75, -0.13), (0.5, -0.2), (0.25, -0.16)] {
        let (u, v) = (u * long, v * long);
        p.line_to(x + js::cos(turn) * u - js::sin(turn) * v, y + js::sin(turn) * u + js::cos(turn) * v);
    }
    p.fill();
}
/// A hill whose ridge follows a wave.
fn hill(p: &Pen, color: u32, base: f64, high: f64, turns: f64, phase: f64) {
    p.set_fill_style(hex(color));
    p.begin_path();
    p.move_to(0., 2000.);
    for i in js::range(0., 65.) {
        let u = i / 64.;
        p.line_to(u * 1024., base - high * (0.5 + 0.5 * js::sin(u * PI * 2. * turns + phase)));
    }
    p.line_to(1024., 2000.);
    p.fill();
}
/// 31844.
fn leaves(p: &Pen) {
    fill(p, 0x3f7a45, 0., 0., 1024., 282.);
    for i in js::range(0., 46.) {
        let color = [0x8fae4a, 0x5f9450, 0x2f6239, 0xb5563f, 0x8fae4a][i as usize % 5];
        leaf(p, color, [(i * 197.) % 1024., (i * 83.) % 282.], 90. + (i * 31.) % 70., i * 2.4);
    }
}
/// The old village in black and white over a green line (32458, 39408).
fn village(p: &Pen) {
    fill(p, 0xc4c5c1, 0., 0., 1024., 589.);
    hill(p, 0x8f918d, 389., 90., 1.5, 0.6);
    hill(p, 0x6f716d, 439., 50., 2.3, 2.);
    fill(p, 0xa3a49f, 0., 441., 1024., 148.);
    for i in js::range(0., 34.) {
        let (x, y) = ((i * 173.) % 1000., 429. + (i * 47.) % 104.);
        fill(p, 0xd9d9d4, x, y + 12., 44., 16.);
        fill(p, 0x474946, x - 4., y, 52., 13.);
    }
    fill(p, 0x7fae5a, 0., 575., 1024., 14.);
    // The letter in brackets is not sharp in the photograph.
    text(p, "은행정(옛) 전경", 620., 60., 52., 420., hex(0x4a4c4b), 500, false);
}
/// Brown hills of pebbles under a sky of white splinters, with red discs.
fn mosaic(p: &Pen) {
    fill(p, 0xd9d8d2, 0., 0., 1024., 451.);
    p.set_stroke_style(hex(0xb9b7af));
    p.set_line_width(2.);
    for i in js::range(0., 60.) {
        let (x, y) = ((i * 211.) % 1024., (i * 97.) % 260.);
        p.begin_path();
        p.move_to(x, y);
        p.line_to(x + 46. * js::cos(i * 1.7), y + 46. * js::sin(i * 1.7));
        p.stroke();
    }
    hill(p, 0x9a8a5e, 330., 130., 1.2, 0.4);
    hill(p, 0x6f4a38, 420., 120., 1.7, 2.6);
    for i in js::range(0., 150.) {
        disc(p, if i % 2. == 0. { 0x84765a } else { 0x7d5a45 }, (i * 137.) % 1024., 370. + (i * 53.) % 80., 5.);
    }
    for (x, y) in [(220., 120.), (520., 80.), (560., 170.), (820., 130.)] {
        disc(p, 0x9a3b34, x, y, 30.);
    }
}
/// White whirls on blue.
fn whirls(p: &Pen) {
    fill(p, 0x3b4f9e, 0., 0., 1024., 192.);
    p.set_stroke_style(hex(0xdfe4f2));
    p.set_line_width(4.);
    for i in js::range(0., 10.) {
        let (x, y) = (50. + i * 103., if i % 2. == 0. { 70. } else { 122. });
        p.begin_path();
        for k in js::range(0., 73.) {
            let (turn, r) = (k * PI / 12., 6. + k * 0.95);
            let (u, v) = (x + js::cos(turn) * r, y + js::sin(turn) * r);
            if k == 0. { p.move_to(u, v) } else { p.line_to(u, v) }
        }
        p.stroke();
    }
}
/// Grazing horses of several colours and a flock of sheep on a teal field, on white
/// tiles, with distant hills above them.
fn flock(p: &Pen) {
    const COAT: u32 = 0x4a2620;
    fill(p, 0xe9e7e0, 0., 0., 1024., 246.);
    fill(p, 0xb9a9cf, 270., 14., 260., 30.);
    fill(p, 0x8fb4dc, 530., 26., 200., 10.);
    fill(p, 0xc9783f, 700., 22., 90., 14.);
    // One teal field, pointed at its left end.
    p.set_fill_style(hex(0x1f7f6c));
    p.begin_path();
    p.move_to(450., 116.);
    for (x, y) in [(480., 74.), (540., 48.), (640., 40.), (1024., 40.), (1024., 222.), (700., 222.), (560., 200.), (490., 160.)] {
        p.line_to(x, y);
    }
    p.fill();
    for i in js::range(0., 16.) {
        let (x, y) = (560. + (i * 71.) % 430., 118. + (i * 29.) % 56.);
        disc(p, 0xf3f2ec, x, y, 10.);
        disc(p, 0xf3f2ec, x + 11., y + 1., 9.);
        disc(p, 0x3b3733, x + 21., y - 3., 4.);
    }
    // Horses that graze towards the left, those behind first.
    for (color, x, y, k) in [(0xc2703a, 20., 40., 0.5), (0xb59a4e, 80., 30., 0.7), (0x2a8a78, 150., 48., 0.75), (0x6b4a36, 240., 36., 0.9), (COAT, 250., 92., 1.2)] {
        let part = |u: f64, v: f64, w: f64, h: f64| fill(p, color, x + u * k, y + v * k, w * k, h * k);
        part(30., 0., 90., 40.);
        part(12., 8., 26., 34.);
        part(0., 32., 20., 36.);
        part(118., 6., 9., 62.);
        for u in [36., 52., 98., 112.] {
            part(u, 36., 9., 50.);
        }
    }
    p.set_stroke_style(hex(0xd3d0c7));
    p.set_line_width(1.);
    for i in js::range(1., 100.) {
        p.begin_path();
        p.move_to(i * 10.24, 28.);
        p.line_to(i * 10.24, 246.);
        p.stroke();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_can_be_drawn() {
        for draw in [leaves, village, mosaic, whirls, flock] as [fn(&Pen); 5] {
            draw(&Pen::new(1024., 460.));
        }
    }
}
