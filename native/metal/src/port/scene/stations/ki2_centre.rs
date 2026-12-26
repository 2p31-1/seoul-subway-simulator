//! What sets the ticket halls of Incheon Line 2 between Seo-gu Office and Juan
//! apart. The walls of k1n_survey.rs say where there is room, the machines and
//! benches are those of ki2_survey.rs. Colours and kinds of things are read off
//! the photographs named at each piece. Where a piece stands and how large it is
//! are estimates. The words and pictures are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::ki2_survey::{bench, bin, column_sheets, drinks, fare_machine, fare_machines, lit_map, ours, sand_box, screen, touch_plan};
use super::line2_halls::Upper;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "I210" | "I211" | "I212" | "I213" | "I214" | "I215" | "I216" | "I217" | "I218") {
        return;
    }
    let mut room = Room::new(b, upper);
    // The office of concourse.rs stands beside the gates, and the stairs come
    // up along both walls.
    room.reserve(Right, [-2., 2.3]);
    let landing = upper.hall.moving.map_or(upper.hall.well[1], |m| m[1]) + 0.3 - room.gate;
    for face in [Left, Right] {
        room.reserve(face, [-99., landing]);
    }
    if matches!(id, "I212" | "I216") {
        // The bed of hall_garden.rs and the extinguisher beyond it.
        room.reserve(Left, [7., 15.5]);
    }
    match id {
        "I210" => office(&mut room, upper),
        "I211" => gajeong(&mut room, upper),
        "I212" => market(&mut room, upper),
        "I213" => seongnam(&mut room),
        "I214" => women(&mut room),
        "I215" => gajwa(&mut room),
        "I216" => gajaeul(&mut room, upper),
        "I217" => complex(&mut room, upper),
        _ => juan(&mut room),
    }
}

/// Seo-gu Office.
fn office(room: &mut Room, upper: &Upper) {
    // A grey collar round every column, light above and below it (19332).
    let &mut Room { b, y, .. } = room;
    for &[d, x, r, h] in upper.posts.iter().filter(|p| p[2] > 0. && p[3] > 2.6) {
        b.pole(Mat::PAINT, d, x, y + 2.2, r + 0.13, 0.12, 0x8b8f92);
        b.pole(Mat::LAMP, d, x, y + 2.13, r + 0.08, 0.02, 0xffe6bb);
        b.pole(Mat::LAMP, d, x, y + h - 0.12, r + 0.05, 0.05, 0xf4f6ff);
    }
    // 19332.
    if let Some(s) = room.slot(Left, -7.6, 0.8) {
        s.plant();
    }
    // 45055, 45056.
    if let Some(s) = room.slot(End, 0., 3.7) {
        tiles(&s);
    }
    // 45057.
    if let Some(s) = room.slot(Right, 3.5, 2.3) {
        library(&s);
    }
    // 45051.
    if let Some(s) = room.slot(Left, 1.6, 1.2) {
        trail(&s);
    }
}
/// Gajeong.
fn gajeong(room: &mut Room, upper: &Upper) {
    // 33052, 45044.
    column_sheets(room, upper);
    // 23689, 40673.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    // 40672; 40670; 45044.
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 6864, 1976, 23688; 40671.
    screen(room, &[(Right, 2.3)]);
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0x9a9fa1, "화장실");
    }
    // 45046; 35506.
    if let Some(s) = room.slot(End, -1.2, 1.4) {
        both_ways(&s);
    }
    bench(room, &[(End, 0.9)]);
}
/// Gajeong Jungang Market.
fn market(room: &mut Room, upper: &Upper) {
    // 41267.
    column_sheets(room, upper);
    // Crooked bars of light from the floor to the ceiling on the wall behind
    // the stairs (33049, 33050, 35503, 40665).
    let &mut Room { b, y, top, a, left, right, .. } = room;
    let s = Spot { b, y, face: Start, at: (left + right) / 2., line: a };
    let high = top - y;
    for k in [-1., 1.] {
        for (u, lean) in [(1.1, 0.34), (1.6, -0.2), (2.15, 0.26), (2.75, 0.42), (3.3, -0.16), (3.85, 0.3)] {
            b.rod(Mat::LAMP, s.point(k * u, 0.14, 0.05), s.point(k * (u + lean), high - 0.03, 0.05), 0.05, 0xf2f5ff, 0.);
        }
    }
    // 40665; 19323, 54075.
    fare_machines(room);
    touch_plan(room, &[(Left, 1.6)]);
    // 40664; 40663.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xe0b437, "화장실");
    }
    // 35502.
    if let Some(s) = room.slot(End, -1.2, 1.5) {
        lit_map(&s);
    }
    bench(room, &[(End, 0.9)]);
}
/// Seongnam.
fn seongnam(room: &mut Room) {
    // 38261.
    fare_machines(room);
    // The tall blue box with a telephone (38258).
    if let Some(s) = room.slot(Left, -7.6, 0.9) {
        call_box(&s);
    }
    // 29890, 38256.
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe8eaec, "#24509a", "무인 민원발급기");
    }
    // Coffee under a black board (38260, 43552).
    if let Some(s) = room.slot(Right, 3.5, 2.3) {
        s.shop(2.3, "#202326", "커피 · 음료", 0x24282a);
    }
    // 38257; 38258, 53788.
    if let Some(s) = room.slot(End, -1.1, 1.6) {
        notices(&s, 1.6);
    }
    bench(room, &[(End, 0.9)]);
    // Yellow for the way out, green for the other line (43554).
    if let Some(s) = room.slot(Left, 13.2, 1.7) {
        ways(&s);
    }
}
/// Seobu Women's Center.
fn women(room: &mut Room) {
    // 40658.
    fare_machines(room);
    // The bench before the yellow wall behind the stairs (43871, 53827).
    let &mut Room { b, y, a, left, right, .. } = room;
    Spot { b, y, face: Start, at: (left + right) / 2., line: a + 0.1 }.bench(1.9);
    // 43878, 54074; 43878, 43883.
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    // 43872, 43874, 43877.
    if let Some(s) = room.slot(Right, 3.5, 2.2) {
        poster(&s, 2.2);
    }
    if let Some(s) = room.slot(End, -0.7, 2.2) {
        poster(&s, 2.2);
    }
    // 43878; 40656.
    if let Some(s) = room.slot(End, 1.3, 1.2) {
        exit_map(&s);
    }
    if let Some(s) = room.slot(Left, 13.2, 1.2) {
        s.doorway(0xa9b4b4, "화장실");
    }
}
/// Incheon Gajwa. Its oval ceiling is in concourse.rs.
fn gajwa(room: &mut Room) {
    // 40649.
    fare_machines(room);
    // 40649, 40654.
    bin(room, &[(Left, -6.8)]);
    bin(room, &[(Left, -7.4)]);
    // 33043, 54073.
    touch_plan(room, &[(Left, 1.6)]);
    // 19333; 40648.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xa9b4b4, "화장실");
    }
    // 40654.
    bench(room, &[(End, 0.)]);
}
/// Gajaeul.
fn gajaeul(room: &mut Room, upper: &Upper) {
    // 30695, 33040, 35497, 46094.
    column_sheets(room, upper);
    // 40644; 30694, 40642; 40640, 46098.
    fare_machines(room);
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    // 46088, 46089.
    if let Some(s) = room.slot(Right, -7.5, 1.3) {
        poster(&s, 1.3);
    }
    // 46091, 46095; 40643, 46095.
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        drinks(&s, 0., 0xe9e2b6);
    }
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xe0b437, "화장실");
    }
    // 46095, 46098; 35498.
    if let Some(s) = room.slot(End, -1.2, 1.2) {
        exit_map(&s);
    }
    bench(room, &[(End, 0.8)]);
}
/// Juan National Industrial Complex.
fn complex(room: &mut Room, upper: &Upper) {
    // 30691, 35493, 35494.
    column_sheets(room, upper);
    // 33037, 40636.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    // 19325, 33037; 30690, 40633, 40634; 40634.
    touch_plan(room, &[(Left, 1.6)]);
    sand_box(room, &[(Left, -8.3)]);
    bin(room, &[(Left, -6.8)]);
    // 40635.
    if let Some(s) = room.slot(Right, -7.5, 0.5) {
        s.phone(0., 0xb9bfc2);
    }
    if let Some(s) = room.slot(Right, 2.3, 1.) {
        notices(&s, 1.);
    }
    // 40634.
    if let Some(s) = room.slot(Right, 4.7, 1.2) {
        s.doorway(0xe0b437, "화장실");
    }
    // 33038; 35495.
    if let Some(s) = room.slot(End, -1.1, 1.6) {
        poster(&s, 1.6);
    }
    bench(room, &[(End, 0.9)]);
}
/// Juan.
fn juan(room: &mut Room) {
    // 35783; 35779.
    if let Some(s) = room.slot(Left, -1.65, 0.84) {
        fare_machine(&s, 0.);
    }
    touch_plan(room, &[(Left, 1.6)]);
    // 35780.
    if let Some(s) = room.slot(Right, 3.5, 2.3) {
        s.shop(2.3, "#3b6f8f", "편의점", 0x8f9698);
    }
    // A pale machine beside a blue cabinet (35779, 35780).
    if let Some(s) = room.slot(End, -0.9, 2.) {
        drinks(&s, -0.5, 0xe6e4e2);
        s.block(Mat::PAINT, [0.5, 0.94, 0.], [0.9, 1.88, 0.7], 0x1f5fae);
    }
    // 35779, 35784.
    if let Some(s) = room.slot(End, 1.1, 1.6) {
        notices(&s, 1.6);
    }
    // 30858, 30859.
    screen(room, &[(Left, -7.6)]);
    // 35779.
    if let Some(s) = room.slot(Left, 12.7, 1.2) {
        s.doorway(0xdd7430, "화장실");
    }
    // 29163.
    bench(room, &[(Left, 15.5)]);
}

/// Children's tiles with an arena in dark violet across them, a steel plate at
/// their side. The pictures on the tiles are plain colours here.
fn tiles(s: &Spot) {
    let key = print(s.b, "Seo-gu Office tiles", 1024., 640., 0.95, |p| {
        rect(p, "#e9edf0", 0., 0., 1024., 640.);
        const INKS: [&str; 9] = ["#c9dbe8", "#7fa3c4", "#f4f4ef", "#a9c7b4", "#e4d7a8", "#dfe6ea", "#4f78a8", "#d9b3a8", "#f1efe6"];
        for i in 0..32_usize {
            for j in 0..20_usize {
                let (x, y) = (i as f64 * 32., j as f64 * 32.);
                rect(p, INKS[(i * 7 + j * 5 + i * j) % 9], x + 1., y + 1., 30., 30.);
                rect(p, INKS[(i * 5 + j * 11 + 3) % 9], x + 8., y + 9., 15., 12.);
            }
        }
        // Rows of seats rise on both sides of the field.
        const VIOLET: &str = "#514f8c";
        for ring in 0..4 {
            let r = 90. + f64::from(ring) * 62.;
            for k in 0..64 {
                let t = f64::from(k) * PI / 32.;
                rect(p, VIOLET, 330. + js::cos(t) * r - 11., 330. + js::sin(t) * r * 0.72 - 11., 22., 22.);
            }
        }
    });
    s.block(Mat::PAINT, [-0.2, 1.42, 0.], [3.24, 2.06, 0.03], 0xd4d7d6);
    s.face(key, [-0.2, 1.42, 0.036], [3.2, 2.]);
    s.block(Mat::STEEL, [1.6, 1.45, 0.], [0.32, 0.46, 0.02], 0xb7babb);
}
/// The library machine: two dark doors with books behind glass, a pale desk
/// with a screen, a white board above.
fn library(s: &Spot) {
    let head = print(s.b, "Seo-gu Office library", 1024., 96., 1.05, |p| {
        rect(p, "#eef1ef", 0., 0., 1024., 96.);
        write(p, "언제나 책 빌리는 곳", 512., 50., 58., 900., "#3f8f6a", 700);
    });
    let books = print(s.b, "Seo-gu Office library books", 256., 448., 1.05, |p| {
        rect(p, "#e9f0f2", 0., 0., 256., 448.);
        for i in 0..12_usize {
            let ink = ["#c94b3f", "#4a83b8", "#e2b13c", "#5c9a63", "#8a6aa8"][i * 3 % 5];
            rect(p, ink, 20. + (i % 3) as f64 * 76., 24. + (i / 3) as f64 * 104., 62., 84.);
        }
    });
    s.block(Mat::PAINT, [-0.36, 0.9, 0.], [1.5, 1.8, 0.7], 0x2e3134);
    s.block(Mat::PAINT, [0.74, 0.9, 0.], [0.7, 1.8, 0.7], 0xc3c7c9);
    s.block(Mat::PAINT, [0., 1.92, 0.05], [2.2, 0.24, 0.6], 0xe6e9e8);
    s.face(head, [0., 1.92, 0.656], [2.1, 0.2]);
    s.face(books, [-0.76, 1.02, 0.706], [0.56, 0.98]);
    s.block(Mat::GLASS, [-0.02, 1.02, 0.7], [0.3, 1.1, 0.01], 0x9fb0b6);
    s.block(Mat::RUBBER, [0.74, 1.26, 0.7], [0.5, 0.42, 0.012], 0x1b1f22);
    s.block(Mat::LIGHT, [0.74, 1.28, 0.712], [0.4, 0.28, 0.004], 0xcfdde2);
    s.block(Mat::RUBBER, [0.74, 0.8, 0.7], [0.4, 0.2, 0.01], 0x24282b);
}
/// The brown board with the paths over the hills.
fn trail(s: &Spot) {
    let key = print(s.b, "Seo-gu Office trail", 512., 640., 0.95, |p| {
        rect(p, "#6b4a30", 0., 0., 512., 640.);
        write(p, "등산로 안내", 256., 50., 48., 440., "#f4ead8", 700);
        rect(p, "#dfe3c4", 28., 96., 456., 400.);
        for (x, y, w, h) in [(70., 150., 150., 120.), (190., 230., 190., 160.), (330., 130., 120., 130.)] {
            rect(p, "#9fbf7a", x, y, w, h);
        }
        for i in 0..9 {
            let k = f64::from(i);
            rect(p, "#c4502f", 60. + k * 42., 420. - k * 28., 46., 8.);
            rect(p, "#c4502f", 98. + k * 42., 392. - k * 28., 8., 36.);
        }
        for i in 0..4 {
            rect(p, "#d9c8a8", 40., 524. + f64::from(i) * 24., 400. - f64::from(i % 3) * 70., 10.);
        }
    });
    s.block(Mat::PAINT, [0., 1.45, 0.], [1.16, 1.44, 0.06], 0x5a3d28);
    s.face(key, [0., 1.45, 0.066], [1.1, 1.375]);
}
/// A wide orange board with an arrow to the trains on either side.
fn both_ways(s: &Spot) {
    let key = print(s.b, "Incheon 2 both ways", 768., 256., 1.05, |p| {
        rect(p, "#d9652a", 0., 0., 768., 256.);
        write(p, "←", 84., 128., 120., 130., "#fff", 700);
        write(p, "→", 684., 128., 120., 130., "#fff", 700);
        write(p, "타는 곳", 384., 104., 96., 420., "#fff", 700);
        write(p, "Tracks", 384., 196., 48., 300., "#fff", 500);
    });
    s.block(Mat::PAINT, [0., 1.7, 0.], [1.38, 0.48, 0.04], 0xb9bcbc);
    s.face(key, [0., 1.7, 0.046], [1.32, 0.44]);
}
/// Pale green sheets in a black frame.
pub(super) fn notices(s: &Spot, wide: f64) {
    let name = print(s.b, "Incheon 2 notices", 320., 64., 1., |p| {
        rect(p, "#1d2022", 0., 0., 320., 64.);
        write(p, "게시판", 160., 34., 44., 280., "#fff", 700);
    });
    s.block(Mat::RUBBER, [0., 1.55, 0.], [wide, 0.86, 0.05], 0x1d2022);
    s.face(name, [0., 1.91, 0.056], [0.5, 0.1]);
    let n: i32 = if wide > 1.3 { 5 } else { 3 };
    let pitch = (wide - 0.08) / f64::from(n);
    for i in 0..n {
        let u = (f64::from(i) - f64::from(n - 1) / 2.) * pitch;
        s.block(Mat::PAINT, [u, 1.49, 0.05], [pitch - 0.03, 0.66, 0.006], [0xb5d3cb, 0xe6ebe8, 0x9cc4bb][i as usize % 3]);
    }
}
/// A dark blue case as high as a door, open in front under a hood.
fn call_box(s: &Spot) {
    const BLUE: u32 = 0x24389c;
    s.block(Mat::PAINT, [0., 0.5, 0.], [0.8, 1., 0.4], BLUE);
    s.block(Mat::PAINT, [0., 1.5, 0.], [0.8, 1., 0.12], BLUE);
    s.block(Mat::PAINT, [0., 2.02, 0.], [0.8, 0.16, 0.62], BLUE);
    for k in [-1., 1.] {
        s.block(Mat::PAINT, [k * 0.38, 1.5, 0.], [0.04, 1., 0.5], BLUE);
    }
    s.block(Mat::STEEL, [0., 1.36, 0.12], [0.44, 0.5, 0.12], 0x3a3f44);
    s.block(Mat::RUBBER, [-0.12, 1.38, 0.24], [0.07, 0.26, 0.05], 0x15181a);
    s.block(Mat::LIGHT, [0.08, 1.5, 0.24], [0.16, 0.1, 0.006], 0xcfdde2);
}
/// A white lit sheet in a slim steel frame, nearly as high as the wall.
pub(super) fn poster(s: &Spot, wide: f64) {
    s.block(Mat::STEEL, [0., 1.4, 0.], [wide, 1.9, 0.12], 0xa9adaf);
    s.block(Mat::LIGHT, [0., 1.4, 0.12], [wide - 0.1, 1.8, 0.004], 0xeef1ef);
    s.block(Mat::PAINT, [0., 1.02, 0.124], [wide * 0.6, 0.05, 0.003], 0xb5bcc0);
    s.block(Mat::PAINT, [0., 0.9, 0.124], [wide * 0.4, 0.04, 0.003], 0xb5bcc0);
}
/// The streets round the exits under an orange and yellow head.
pub(super) fn exit_map(s: &Spot) {
    let key = print(s.b, "Incheon 2 exit map", 512., 768., 1.05, |p| {
        rect(p, "#eef0ec", 0., 0., 512., 768.);
        rect(p, "#d9652a", 0., 0., 512., 120.);
        rect(p, "#f0bd1e", 0., 120., 512., 26.);
        write(p, "나가는 곳", 256., 62., 72., 460., "#fff", 700);
        for (color, x, y, w, h) in [
            ("#cfe0b8", 24., 170., 200., 150.),
            ("#e6dcc4", 262., 170., 226., 150.),
            ("#e6dcc4", 24., 360., 200., 190.),
            ("#d9e3ea", 262., 360., 226., 190.),
            ("#f0954a", 150., 328., 190., 24.),
        ] {
            rect(p, color, x, y, w, h);
        }
        for i in 0..6 {
            rect(p, "#8d9698", 30., 584. + f64::from(i) * 28., 430. - f64::from(i % 3) * 80., 10.);
        }
    });
    s.block(Mat::PAINT, [0., 1.4, 0.], [1.16, 1.72, 0.06], 0xb9bcbc);
    s.face(key, [0., 1.4, 0.066], [1.1, 1.65]);
}
/// Yellow for the way out beside green for the line to Seoul.
fn ways(s: &Spot) {
    let key = print(s.b, "Seongnam ways", 1024., 256., 1.05, |p| {
        rect(p, "#f0bd1e", 0., 0., 512., 256.);
        rect(p, "#6b7a2a", 512., 0., 512., 256.);
        write(p, "나가는 곳", 256., 104., 84., 460., "#22262a", 700);
        write(p, "Exit", 256., 196., 48., 300., "#22262a", 500);
        write(p, "7호선 갈아타는 곳", 768., 104., 62., 470., "#fff", 700);
        write(p, "Transfer to Line 7", 768., 196., 42., 440., "#fff", 500);
    });
    s.block(Mat::PAINT, [0., 1.75, 0.], [1.66, 0.46, 0.04], 0x2c2a2b);
    s.face(key, [0., 1.75, 0.046], [1.6, 0.4]);
}
