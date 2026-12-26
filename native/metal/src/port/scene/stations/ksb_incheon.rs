//! The Suin-Bundang Line from Darwol to Incheon: what stands in the ticket
//! halls. The walls of k1n_survey.rs say where there is room. Colours and kinds
//! of things are read off the photographs named at each piece. Where a piece
//! stands and how large it is are estimates. The words and pictures are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::line2_halls::Upper;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::Batch;

/// Called when the common hall stands, under the viaducts too.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "Kd" {
        return;
    }
    let build = match id {
        "K259" => darwol,
        "K260" => wolgot,
        "K261" => soraepogu,
        "K262" => nonhyeon,
        "K263" => hogupo,
        "K264" => namdong,
        "K265" => woninjae,
        "K267" => songdo,
        "K269" => inha,
        "K270" => sungui,
        "K271" => sinpo,
        "K272" => incheon,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    // Nothing stands before the windows of Songdo.
    if let Some(panes) = upper.hall.windows {
        for (face, [from, to]) in [Left, Right].into_iter().zip(panes) {
            room.reserve(face, [from - room.gate, to - room.gate]);
        }
    }
    build(&mut room);
}
const GREY: u32 = 0x9a9d9f;
const PALE: u32 = 0xb4b7b9;
const DARK: u32 = 0x8b8f92;
fn darwol(room: &mut Room) {
    // 39016.
    stand(room, Right, 1.2, 0.9, |s| lit_case(s, "#5fae4a"));
}
fn wolgot(room: &mut Room) {
    // 39012.
    room.adjuster(Left, -1.65);
    // 30134.
    stand(room, Right, 1.2, 0.84, |s| s.cabinet(GREY, "#24509a", "보증금 환급기"));
    // 39009.
    stand(room, Right, 2.3, 0.84, |s| s.cabinet(0xe6e6e8, "#c22f5f", "무인민원발급기"));
    // 35152.
    stand(room, Left, 13.6, 2.6, |s| s.shop(2.6, "#2c2e38", "무인 편의점", 0x3a3c46));
}
fn soraepogu(room: &mut Room) {
    // 39002.
    room.adjuster(Left, -1.65);
    // 27176, 39000.
    stand(room, Left, 13., 1.7, |s| glass_door(s, 1.6, 0x7fb48a, "역무실"));
    stand(room, Left, 14.8, 0.9, |s| lit_case(s, "#6a4fb0"));
    // 39001.
    stand(room, End, -1.2, 1.2, |s| s.doorway(0xc3c6c4, "수유방"));
    // 27176.
    stand(room, End, 1., 1.9, |s| s.bench(1.8));
}
fn nonhyeon(room: &mut Room) {
    // 38996.
    room.adjuster(Left, -1.65);
    // 38992, 38994.
    stand(room, Right, 2.7, 1.95, |s| stories(s, 5));
    // 35148.
    stand(room, Left, 13.6, 3., |s| s.shop(3., "#22252b", "편의점", 0x33363c));
    // 38995.
    stand(room, End, -1.7, 1.2, |s| s.doorway(0xdcdad4, "수유방"));
    // 38991.
    stand(room, End, -0.4, 0.8, lectern);
    // 30130.
    stand(room, End, 0.7, 0.9, |s| lit_case(s, "#4a9fc4"));
}
fn hogupo(room: &mut Room) {
    // 35146, 38986.
    stand(room, Right, 2.7, 1.95, notices);
    stand(room, Left, 13.6, 2.6, |s| s.shop(2.6, "#2f3038", "무인 편의점", 0x4a4b54));
    // 38988.
    stand(room, End, -1.6, 1.4, |s| glass_door(s, 1.3, 0xb9d3c8, "수유방"));
    // 38985.
    stand(room, End, -0.2, 0.8, lectern);
    // 32238.
    stand(room, End, 0.9, 0.9, |s| lit_case(s, "#8fa9b8"));
}
fn namdong(room: &mut Room) {
    // 38980.
    stand(room, Right, 2.7, 1.95, notices);
    // 35144, 38977.
    stand(room, Left, 13.2, 2.4, |s| s.shop(2.4, "#dd6a28", "편의점", 0xdd6a28));
    stand(room, Left, 15., 0.8, cream_case);
    // 38979.
    stand(room, End, -1.4, 1.2, |s| glass_door(s, 1.1, 0x86a898, "수유방"));
    // 38976.
    stand(room, End, 0.4, 0.8, lectern);
}
fn woninjae(room: &mut Room) {
    // 29121.
    stand(room, Right, 1.2, 0.9, |s| lit_case(s, "#3a86a0"));
    stand(room, Right, 2.4, 0.9, |s| lit_case(s, "#b58ab8"));
    // 18912.
    stand(room, End, 0., 1.9, |s| s.bench(1.8));
}
fn songdo(room: &mut Room) {
    // 38963.
    room.adjuster(Left, -1.65);
    // 38959.
    stand(room, Right, 1.8, 1.95, notices);
    // 30121, 35141.
    stand(room, End, 0.3, 2.2, |s| s.shop(2.2, "#8d9498", "편의점", 0xa3a9ac));
    // 38961.
    stand(room, End, -1.9, 1.2, |s| glass_door(s, 1.1, 0xcfdad8, "수유방"));
    stand(room, End, 1.7, 0.8, lectern);
}
fn inha(room: &mut Room) {
    // 38953.
    room.adjuster(Left, -1.65);
    // 38955.
    stand(room, Right, 1.6, 1.3, |s| stories(s, 3));
    // 38947.
    stand(room, Right, 3.2, 0.8, steel_desk);
    // 38956.
    room.vending(Left, 13., &[PALE, DARK]);
    // 38950.
    stand(room, Left, 15.2, 1.2, |s| glass_door(s, 1., 0x3f5a50, "직원 전용"));
    // 38949.
    stand(room, End, 0., 2.6, books);
}
fn sungui(room: &mut Room) {
    // 38944.
    room.adjuster(Left, -1.65);
    // 38940.
    stand(room, Right, 2.7, 1.95, |s| stories(s, 5));
    // 38939.
    room.vending(Left, 13.6, &[0xc8662c, PALE, GREY]);
    // 38943.
    stand(room, Left, 16.2, 1.2, |s| glass_door(s, 1., 0x5f7f74, "수유방"));
    // 38942.
    stand(room, End, -0.5, 3.1, striped);
    // 38943.
    stand(room, End, 2.1, 0.8, steel_desk);
}
fn sinpo(room: &mut Room) {
    // 38934.
    room.adjuster(Left, -1.65);
    // 38930, 38936.
    stand(room, Right, 2.7, 1.95, |s| stories(s, 5));
    // 38932.
    stand(room, Left, 13., 1.2, |s| glass_door(s, 1., 0x3a4a48, "수유방"));
    // 38931.
    stand(room, Left, 15., 1.9, |s| {
        s.block(Mat::PAINT, [0., 1.3, 0.], [1.84, 2.6, 0.02], 0x6fb9c4);
        s.block(Mat::PAINT, [-0.5, 2.36, 0.02], [0.3, 0.48, 0.006], 0x3f9fb4);
        glass_door(s, 1.4, 0x5f9fa8, "엘리베이터");
    });
    // 38929.
    stand(room, End, -1., 0.8, steel_desk);
    // 35138.
    stand(room, End, 0.8, 1.7, |s| s.bench(1.6));
}
fn incheon(room: &mut Room) {
    // 53846.
    stand(room, Left, -1.65, 0.7, old_tale);
    // 43985.
    stand(room, Right, 2.7, 3.7, harbour);
    // 42232, 43990, 43998, 44000.
    stand(room, Left, 13.6, 3.1, brick_arch);
    // 35977.
    stand(room, Left, 16.2, 1.1, red_corner);
    // 43982.
    stand(room, End, -0.8, 3.1, painted_gate);
    // 53847.
    stand(room, End, 2.2, 1.3, |s| stories(s, 3));
}

fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
/// Posters side by side in dark steel (38940, 38955, 38992, 53847).
fn stories(s: &Spot, count: u32) {
    let n = f64::from(count);
    let wide = 0.36 * n + 0.04;
    let px = 200. * n + 24.;
    let key = print(s.b, &format!("Suin west stories {count}"), px, 480., 1.05, |p| {
        rect(p, "#6b7075", 0., 0., px, 480.);
        write(p, "철도 이야기", px - 150., 44., 40., 260., "#fff", 700);
        for i in 0..count {
            let x = 16. + f64::from(i) * 200.;
            rect(p, "#f1f3f3", x, 90., 192., 374.);
            rect(p, ["#c9564a", "#4a78b8", "#e29a48", "#5f9f8a", "#d98aa6"][i as usize % 5], x + 14., 106., 164., 90.);
            for j in 0..8 {
                rect(p, "#8a949b", x + 16., 222. + f64::from(j) * 28., 150. - f64::from((3 * i + j) % 4) * 20., 8.);
            }
        }
    });
    s.block(Mat::STEEL, [0., 1.52, 0.], [wide + 0.05, 0.9, 0.05], 0x5f656a);
    s.face(key, [0., 1.52, 0.056], [wide, wide * 480. / px]);
}
/// Sheets under a blue head that slopes (38959, 38969, 38980, 38986).
fn notices(s: &Spot) {
    let key = print(s.b, "Suin west notices", 1024., 540., 1.05, |p| {
        rect(p, "#c3c8cb", 0., 0., 1024., 540.);
        p.set_fill_style(css("#2a5cb0"));
        p.begin_path();
        p.move_to(0., 70.);
        p.line_to(1024., 0.);
        p.line_to(1024., 104.);
        p.line_to(0., 126.);
        p.close_path();
        p.fill();
        write(p, "알림판", 480., 74., 54., 260., "#fff", 700);
        for i in 0..5 {
            let x = 14. + f64::from(i) * 201.;
            rect(p, ["#e8ecee", "#4f86c4", "#f0b064", "#e8ecee", "#f0c9d2"][i as usize], x, 140., 192., 386.);
            rect(p, "#2a5cb0", x, 140., 192., 50.);
            for j in 0..7 {
                rect(p, "#7d8890", x + 18., 226. + f64::from(j) * 38., 150. - f64::from((2 * i + j) % 4) * 22., 10.);
            }
        }
    });
    s.block(Mat::STEEL, [0., 1.5, 0.], [1.86, 0.98, 0.04], 0xc3c8cb);
    s.face(key, [0., 1.5, 0.046], [1.8, 0.949]);
}
/// A black upright case with a lit picture, bright hills and a sun.
fn lit_case(s: &Spot, color: &str) {
    let key = print(s.b, &format!("Suin west lit case {color}"), 400., 720., 1.4, |p| {
        rect(p, "#f4f6f3", 0., 0., 400., 720.);
        rect(p, color, 20., 20., 360., 680.);
        rect(p, "#f7f2df", 50., 60., 300., 300.);
        p.set_fill_style(css("#e8b04a"));
        p.begin_path();
        p.arc(250., 170., 54., 0., PI * 2.);
        p.fill();
        rect(p, "#7fae8a", 50., 290., 300., 70.);
        write(p, "광고 문의", 200., 460., 60., 300., "#fff", 700);
        rect(p, "#fff", 80., 530., 240., 12.);
        rect(p, "#fff", 80., 570., 180., 12.);
    });
    s.block(Mat::PAINT, [0., 1.05, 0.], [0.86, 2.1, 0.3], 0x1d2023);
    s.face(key, [0., 1.24, 0.306], [0.76, 1.368]);
}
/// Doors of tinted glass in steel under a small blue sign.
fn glass_door(s: &Spot, wide: f64, glass: u32, text: &str) {
    let title = print(s.b, &format!("Suin west door {text}"), 512., 128., 1.05, |p| {
        rect(p, "#2453a4", 0., 0., 512., 128.);
        write(p, text, 256., 66., 66., 470., "#fff", 700);
    });
    s.block(Mat::STEEL, [0., 1.08, 0.02], [wide, 2.16, 0.05], 0xb4b9bb);
    let leaves = if wide > 1.25 { 2 } else { 1 };
    let each = (wide - 0.1) / f64::from(leaves);
    for i in 0..leaves {
        let u = (f64::from(i) + 0.5) * each - (wide - 0.1) / 2.;
        s.block(Mat::PAINT, [u, 1.06, 0.07], [each - 0.03, 2.02, 0.012], glass);
        let grip = if leaves == 2 && i == 0 { each / 2. - 0.1 } else { 0.1 - each / 2. };
        s.block(Mat::STEEL, [u + grip, 1.1, 0.082], [0.03, 0.7, 0.05], 0xd2d6d7);
    }
    s.block(Mat::RUBBER, [0., 2.34, 0.02], [0.84, 0.23, 0.05], 0x24282b);
    s.face(title, [0., 2.34, 0.076], [0.8, 0.2]);
}
/// The plan for the fingers on `half` of its width, sloping towards the reader.
fn plan(s: &Spot, half: f64, [near, far]: [f64; 2], [low, high]: [f64; 2]) {
    let sheet = |inset: f64, up: f64, color: u32| {
        let at = |u: f64, k: f64| s.point(u, high - (high - low) * k + up, near + (far - near) * k);
        let (l, r) = (inset - half, half - inset);
        both(s.b, Mat::PAINT, [at(l, 1. - inset), at(r, 1. - inset), at(r, inset), at(l, inset)], color);
    };
    sheet(0., 0., 0xb9bec1);
    sheet(0.04, 0.006, 0x1f3a5c);
    let line = |u: f64, k: f64, wide: f64| {
        let at = |u: f64, k: f64| s.point(u, high - (high - low) * k + 0.012, near + (far - near) * k);
        both(s.b, Mat::PAINT, [at(u - wide, k + 0.03), at(u + wide, k + 0.03), at(u + wide, k), at(u - wide, k)], 0xdfe6ea);
    };
    for (u, k, wide) in [(-0.12, 0.2, 0.08), (0.08, 0.34, 0.13), (-0.04, 0.5, 0.18), (0.1, 0.66, 0.1), (-0.14, 0.78, 0.06)] {
        line(u, k, wide);
    }
}
/// On one steel post (38961, 38976, 38985, 38991).
fn lectern(s: &Spot) {
    s.block(Mat::STEEL, [0., 0.02, 0.1], [0.5, 0.04, 0.4], 0xb4b9bb);
    s.block(Mat::STEEL, [0., 0.5, 0.22], [0.16, 0.94, 0.14], 0xb9bec1);
    plan(s, 0.36, [0.06, 0.52], [0.9, 1.16]);
}
/// On a steel body with a hollow front (38929, 38943, 38947).
fn steel_desk(s: &Spot) {
    for i in 0..12 {
        let t = (f64::from(i) + 0.5) / 12.;
        let deep = 0.34 + 0.72 * (t - 0.5) * (t - 0.5);
        s.block(Mat::PAINT, [0., t * 0.95, 0.04], [0.62, 0.95 / 12. + 0.002, deep], 0x9fa5a9);
    }
    // The cheeks close the wedge under the plan.
    for u in [-0.31, 0.31] {
        both(s.b, Mat::PAINT, [s.point(u, 0.94, 0.04), s.point(u, 0.94, 0.56), s.point(u, 0.96, 0.56), s.point(u, 1.2, 0.04)], 0x9fa5a9);
    }
    s.block(Mat::PAINT, [0., 1.06, 0.02], [0.62, 0.28, 0.02], 0x9fa5a9);
    plan(s, 0.31, [0.04, 0.56], [0.965, 1.205]);
}
/// A cream case with two thin arcs below a picture (38962, 38977).
fn cream_case(s: &Spot) {
    let key = print(s.b, "Suin west cream case", 360., 860., 1., |p| {
        rect(p, "#e6dca6", 0., 0., 360., 860.);
        rect(p, "#7fa3ad", 16., 40., 328., 250.);
        rect(p, "#dfe8ea", 16., 40., 328., 90.);
        rect(p, "#5f8a5a", 16., 230., 328., 60.);
        for (color, x, y, r) in [("#7f9f4a", 130., 640., 150.), ("#d9b24a", 330., 620., 190.)] {
            p.set_stroke_style(css(color));
            p.set_line_width(9.);
            p.begin_path();
            p.arc(x, y, r, PI * 0.85, PI * 1.75);
            p.stroke();
        }
        rect(p, "#6b6a5c", 20., 330., 12., 60.);
    });
    s.block(Mat::PAINT, [0., 0.92, 0.], [0.76, 1.84, 0.62], 0xe6dca6);
    s.face(key, [0., 0.92, 0.626], [0.74, 1.768]);
}
/// Black glass with orange stripes and the door of the lift in it (38942).
fn striped(s: &Spot) {
    s.block(Mat::PAINT, [0., 1.35, 0.], [3., 2.7, 0.04], 0x17181a);
    for (u, wide) in [(-1.42, 0.08), (-1.12, 0.1), (0.12, 0.1), (0.56, 0.12), (1.04, 0.14)] {
        s.block(Mat::PAINT, [u, 1.35, 0.04], [wide, 2.7, 0.004], 0xc9702f);
    }
    s.block(Mat::STEEL, [0., 0.08, 0.044], [3., 0.16, 0.006], 0xa9aeb0);
    s.block(Mat::STEEL, [-0.6, 1.06, 0.044], [0.84, 2.12, 0.03], 0x8f9496);
    s.block(Mat::RUBBER, [-0.6, 1.04, 0.074], [0.74, 2.04, 0.004], 0x23262a);
    s.block(Mat::STEEL, [-0.6, 1.04, 0.078], [0.012, 2.04, 0.004], 0x9da3a5);
    let title = print(s.b, "Suin west lift", 512., 128., 1.05, |p| {
        rect(p, "#2453a4", 0., 0., 512., 128.);
        write(p, "엘리베이터", 256., 66., 64., 470., "#fff", 700);
    });
    s.block(Mat::RUBBER, [-0.6, 2.32, 0.044], [0.84, 0.23, 0.05], 0x24282b);
    s.face(title, [-0.6, 2.32, 0.1], [0.8, 0.2]);
}
/// Shelves over and beside a dark opening (38949).
fn books(s: &Spot) {
    let shelf = |u: f64, h: f64, wide: f64, rows: u32, seed: u32| {
        let high = 0.36 * f64::from(rows);
        s.block(Mat::PAINT, [u, h, 0.], [wide, high, 0.02], 0x4a3a2e);
        for r in 0..=rows {
            s.block(Mat::PAINT, [u, h - high / 2. + 0.36 * f64::from(r), 0.], [wide, 0.03, 0.26], 0x8a6a4a);
        }
        for k in [-1., 1.] {
            s.block(Mat::PAINT, [u + k * (wide / 2. - 0.015), h, 0.], [0.03, high, 0.26], 0x8a6a4a);
        }
        let n = ((wide - 0.1) / 0.075) as u32;
        for r in 0..rows {
            for i in 0..n {
                let k = (i * 5 + r * 3 + seed) % 7;
                if k == 6 {
                    continue;
                }
                let tall = 0.21 + 0.015 * f64::from(k);
                let foot = h - high / 2. + 0.36 * f64::from(r) + 0.015;
                let x = u - wide / 2. + 0.05 + (f64::from(i) + 0.5) * 0.075;
                let color = [0x6f7f8f, 0xb98f5f, 0x8f4f42, 0xd6cfbf, 0x4f6a5a, 0x3f4a5c][k as usize];
                s.block(Mat::PAINT, [x, foot + tall / 2., 0.03], [0.06, tall, 0.17], color);
            }
        }
    };
    s.block(Mat::PAINT, [0.4, 0.9, 0.], [1.7, 1.8, 0.03], 0x1b1d20);
    shelf(-0.86, 0.9, 0.8, 5, 1);
    shelf(0., 2.2, 2.5, 2, 4);
}
/// Bricks in rows on a sheet, some darker than others.
fn bricks(p: &Pen, wide: f64, high: f64) {
    rect(p, "#8d8780", 0., 0., wide, high);
    let (l, h) = (52., 20.);
    let rows = (high / h) as u32 + 1;
    let count = (wide / l) as u32 + 2;
    for r in 0..rows {
        for i in 0..count {
            let color = ["#5f5552", "#6f6460", "#4f4745", "#7d726c", "#655049"][((i * 7 + r * 5 + i * r) % 5) as usize];
            rect(p, color, (f64::from(i) - 0.5 * f64::from(r % 2)) * l + 1.5, f64::from(r) * h + 1.5, l - 3., h - 3.);
        }
    }
}
/// Dark brick with an arch in orange brick round glass doors (43990, 43998).
fn brick_arch(s: &Spot) {
    let key = print(s.b, "Suin west brick arch", 960., 832., 0.95, |p| {
        bricks(p, 960., 832.);
        // The ring of the arch, then what lies behind it.
        p.set_fill_style(css("#b4623a"));
        for i in 0..27 {
            let t = PI * (1. + (f64::from(i) + 0.5) / 27.);
            let (c, d) = (js::cos(t), js::sin(t));
            let side = 13.;
            let at = |r: f64, k: f64| (480. + c * r * 1.3 - d * k * side, 400. + d * r * 0.72 + c * k * side);
            p.begin_path();
            for (j, (x, y)) in [at(236., -1.), at(290., -1.), at(290., 1.), at(236., 1.)].into_iter().enumerate() {
                if j == 0 {
                    p.move_to(x, y);
                } else {
                    p.line_to(x, y);
                }
            }
            p.close_path();
            p.fill();
        }
        for i in 0..21 {
            for x in [106., 788.] {
                rect(p, ["#b4623a", "#a3542f"][i as usize % 2], x, 402. + f64::from(i) * 20.5, 66., 18.);
            }
        }
        p.set_fill_style(css("#b9c6c8"));
        p.begin_path();
        p.move_to(172., 832.);
        for i in 0..=24 {
            let t = PI * (1. + f64::from(i) / 24.);
            p.line_to(480. + js::cos(t) * 308., 400. + js::sin(t) * 170.);
        }
        p.line_to(788., 832.);
        p.close_path();
        p.fill();
        for x in [172., 320., 474., 628., 776.] {
            rect(p, "#7f878a", x, 400., 12., 432.);
        }
        rect(p, "#7f878a", 172., 396., 616., 12.);
        rect(p, "#3f78c0", 184., 610., 592., 8.);
    });
    s.block(Mat::PAINT, [0., 1.3, 0.], [3.02, 2.6, 0.02], 0x5f5552);
    s.face(key, [0., 1.3, 0.026], [3., 2.6]);
}
/// Lines between tiles.
fn tiles(p: &Pen, wide: f64, high: f64, step: f64, color: &str) {
    for i in 0..=(wide / step) as u32 {
        rect(p, color, f64::from(i) * step - 1., 0., 2., high);
    }
    for i in 0..=(high / step) as u32 {
        rect(p, color, 0., f64::from(i) * step - 1., wide, 2.);
    }
}
/// An old harbour in black and pale yellow tiles (43985).
fn harbour(s: &Spot) {
    let key = print(s.b, "Suin west harbour", 1080., 640., 0.95, |p| {
        rect(p, "#aebccb", 0., 0., 1080., 640.);
        rect(p, "#8fa5ba", 0., 130., 1080., 90.);
        // Hills, one behind the other.
        for (color, base, high, shift) in [("#c9c69a", 250., 90., 0.), ("#a9a878", 330., 70., 1.4), ("#6f7058", 470., 60., 2.6)] {
            for i in 0..54 {
                let t = f64::from(i);
                let top = base - high * (0.5 + 0.5 * js::sin(t * 0.13 + shift));
                rect(p, color, t * 20., top, 21., 640. - top);
            }
        }
        for i in 0..7 {
            let (x, y) = (180. + f64::from(i * 5 % 7) * 74., 300. + f64::from(i * 3 % 4) * 34.);
            rect(p, "#e6e4cf", x, y, 62., 24.);
            rect(p, "#3a3c3a", x - 5., y - 13., 72., 14.);
        }
        // A pier on piles runs out to the right.
        rect(p, "#24272a", 640., 400., 440., 20.);
        for i in 0..14 {
            rect(p, "#24272a", 650. + f64::from(i) * 32., 300., 5., 230.);
        }
        for i in 0..150 {
            let (x, y) = (f64::from(i * 37 % 54) * 20., 480. + f64::from(i * 11 % 8) * 20.);
            rect(p, ["#2a2d2c", "#47493f"][i as usize % 2], x, y, 20., 20.);
        }
        tiles(p, 1080., 640., 20., "#8f9698");
    });
    s.block(Mat::PAINT, [0., 1.3, 0.], [3.66, 2.18, 0.012], 0xb9a878);
    s.face(key, [0., 1.3, 0.018], [3.6, 2.133]);
}
/// A gate with red roofs before a blue sky and two red paper lions (43982).
fn painted_gate(s: &Spot) {
    let key = print(s.b, "Suin west painted gate", 1080., 720., 1., |p| {
        rect(p, "#5f9fd6", 0., 0., 1080., 720.);
        for i in 0..9 {
            let (x, y) = (f64::from(i * 5 % 9) * 124., 60. + f64::from(i * 7 % 6) * 60.);
            rect(p, "#dfe9f2", x, y, 170., 34.);
            rect(p, "#eef3f7", x + 34., y - 20., 96., 24.);
        }
        for (x, y, wide) in [(60., 130., 420.), (0., 290., 540.)] {
            rect(p, "#8f2f24", x, y, wide, 34.);
            rect(p, "#d9a23c", x + 16., y + 34., wide - 32., 12.);
            rect(p, "#2f6f7f", x + 36., y + 46., wide - 72., 44.);
            for i in 0..(wide / 30.) as u32 {
                rect(p, "#c24a34", x + f64::from(i) * 30. + 4., y + 4., 9., 26.);
            }
        }
        rect(p, "#2a4a9f", 200., 190., 130., 74.);
        for x in [40., 180., 340., 480.] {
            rect(p, "#a5382a", x, 380., 34., 340.);
        }
        rect(p, "#6f7a80", 0., 650., 1080., 70.);
        for x in [700., 920.] {
            for (dx, dy, r) in [(0., 0., 74.), (-34., 120., 70.), (36., 120., 78.), (0., 190., 84.)] {
                p.set_fill_style(css("#a8241f"));
                p.begin_path();
                p.arc(x + dx, 420. + dy, r, 0., PI * 2.);
                p.fill();
            }
            rect(p, "#e8c04a", x - 44., 404., 30., 18.);
            rect(p, "#e8c04a", x + 14., 404., 30., 18.);
            rect(p, "#f4efe2", x - 34., 456., 68., 14.);
        }
    });
    s.block(Mat::STEEL, [0., 1.36, 0.], [3.06, 2.06, 0.03], 0xc3b78a);
    s.face(key, [0., 1.36, 0.036], [3., 2.]);
}
/// Red from the floor to the head round the hydrant and the bottle (35977).
fn red_corner(s: &Spot) {
    s.block(Mat::PAINT, [0.12, 1.35, 0.], [0.7, 2.7, 0.02], 0xc4282c);
    s.block(Mat::PAINT, [-0.4, 1.35, 0.], [0.24, 2.7, 0.02], 0xc4282c);
    s.block(Mat::PAINT, [0.12, 0.95, 0.02], [0.58, 1.3, 0.02], 0xe9ebeb);
    s.block(Mat::PAINT, [0.02, 1.44, 0.04], [0.12, 0.12, 0.02], 0xc4282c);
    s.block(Mat::STEEL, [0.3, 0.95, 0.04], [0.03, 0.14, 0.02], 0x8f9496);
    s.block(Mat::PAINT, [0.02, 0.006, 0.02], [1., 0.012, 0.5], 0xb82a2c);
    s.block(Mat::PAINT, [-0.4, 0.27, 0.08], [0.16, 0.5, 0.16], 0xc4282c);
    s.block(Mat::RUBBER, [-0.4, 0.56, 0.1], [0.08, 0.08, 0.1], 0x202326);
    let title = print(s.b, "Suin west fire corner", 384., 256., 1., |p| {
        rect(p, "#c4282c", 0., 0., 384., 256.);
        rect(p, "#fff", 142., 20., 100., 116.);
        rect(p, "#c4282c", 172., 50., 40., 74.);
        write(p, "방재시설물", 192., 196., 54., 350., "#fff", 700);
    });
    s.face(title, [0.12, 2.1, 0.026], [0.6, 0.4]);
}
/// A white sheet in a brown frame about the first days of the station (53846).
fn old_tale(s: &Spot) {
    let key = print(s.b, "Suin west old tale", 400., 640., 1., |p| {
        rect(p, "#4a3d38", 0., 0., 400., 640.);
        rect(p, "#f1f0ea", 50., 24., 330., 580.);
        rect(p, "#7f9fb8", 250., 40., 110., 80.);
        rect(p, "#8a5a44", 262., 80., 86., 40.);
        write(p, "역 이야기", 150., 90., 40., 180., "#3a322e", 700);
        for i in 0..22 {
            rect(p, "#9a9690", 72., 160. + f64::from(i) * 18. + if i > 10 { 20. } else { 0. }, 286. - f64::from(i * 7 % 5) * 14., 6.);
        }
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [0.64, 1.02, 0.03], 0x4a3d38);
    s.face(key, [0., 1.5, 0.036], [0.62, 0.992]);
}
