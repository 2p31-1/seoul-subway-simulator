//! The Suin-Bundang Line from Cheongmyeong to Sari: what stands in the ticket
//! halls, and the roof over the stairs of Gosaek. The walls of k1n_survey.rs say
//! where there is room. Colours and kinds of things are read off the photographs
//! named at each piece. Where a piece stands and how large it is are estimates.
//! The words and pictures are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::photo_booth;
use super::line2_halls::Upper;
use crate::canvas::css;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "Kd" || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "K239" => cheongmyeong,
        "K240" => yeongtong,
        "K241" => mangpo,
        "K242" => maetan,
        "K243" => city_hall,
        "K244" => maegyo,
        "K245" => suwon,
        "K246" => gosaek,
        "K247" => omokcheon,
        "K248" => eocheon,
        "K250" => sari,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
const GREY: u32 = 0x9a9d9f;
const ORANGE: u32 = 0xd8901f;
fn cheongmyeong(room: &mut Room) {
    // 39055, 39054.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // 39057.
    room.vending(Left, 13.6, &[GREY, 0x8b8f92, 0x8b8f92]);
    // 39047.
    stand(room, Left, 16.2, 0.9, bus_screen);
    // Posters above a bench (39051).
    stand(room, End, 0., 1.95, |s| {
        stories(s);
        s.bench(1.7);
    });
    // 35161, 47063.
    stand(room, End, -2.2, 2.2, |s| s.shop(2.2, "#e2672a", "무인 편의점", 0xc9ccce));
    // 39050.
    stand(room, End, 1.8, 1.2, |s| picture_door(s, 0xe2c23c));
}
fn yeongtong(room: &mut Room) {
    // 39044.
    room.adjuster(Left, -1.65);
    // 39038.
    stand(room, Right, 1.2, 0.84, |s| s.cabinet(0x2f55a8, "#f2ece6", "무인민원발급기"));
    // 39043.
    stand(room, Right, 3.2, 1.95, stories);
    // 39046.
    room.vending(Left, 12.9, &[0xb4b7b9]);
    // 39041.
    stand(room, Left, 16.2, 1.2, |s| picture_door(s, 0x5fb2d6));
    // 39039.
    stand(room, End, -1.1, 1.9, returns);
    // 35160.
    stand(room, End, 1.2, 1.7, |s| s.bench(1.6));
}
fn mangpo(room: &mut Room) {
    // 39034.
    room.adjuster(Left, -1.65);
    // 39026.
    stand(room, Right, 1.2, 0.84, |s| s.cabinet(0xc23350, "#2f7a5c", "무인민원발급기"));
    // 39037.
    stand(room, Right, 3.2, 1.95, stories);
    // 39029, 39030.
    stand(room, Left, 13.6, 3., |s| library(s, 0x69ae3c));
    // 39028.
    stand(room, Left, 16., 0.9, bus_screen);
    // 35157.
    stand(room, End, 0., 2.6, |s| s.shop(2.6, "#3a3d42", "편의점", 0x4a4e53));
    // 39033.
    stand(room, End, 2., 0.9, blue_board);
}
fn maetan(room: &mut Room) {
    // 38254.
    room.adjuster(Left, -1.65);
    // 38248, 38252.
    stand(room, Right, 2.7, 1.95, stories);
    // 38245, 38252.
    room.vending(Left, 13., &[0xb4b7b9, 0x8b8f92]);
    // 38251.
    stand(room, Left, 15., 1.2, |s| picture_door(s, 0x2f5a8c));
    // 38246.
    stand(room, Left, 16.2, 0.9, bus_screen);
    // 38253.
    stand(room, End, 0., 0.9, blue_board);
    // 38249.
    stand(room, End, 1.4, 1.5, |s| {
        s.block(Mat::STEEL, [0., 1.2, 0.], [1.4, 1.5, 0.05], 0xb4b9bb);
        s.block(Mat::RUBBER, [0., 1.2, 0.05], [0.012, 1.44, 0.004], 0x6f7578);
    });
}
fn city_hall(room: &mut Room) {
    // 38242.
    room.adjuster(Left, -1.65);
    // 38241.
    stand(room, Right, 1.6, 1.5, photo_booth);
    // 38240.
    stand(room, Right, 2.9, 0.9, bus_screen);
    // 38244.
    room.vending(Right, 4.6, &[0xb4b7b9]);
    // 38239, 47151.
    stand(room, Left, 13.6, 3., |s| library(s, 0x4a4d50));
    // 38238.
    stand(room, Left, 16., 1.2, |s| picture_door(s, 0xd77fb0));
    // 35043.
    stand(room, End, 0., 2.6, |s| s.shop(2.6, "#1d1f22", "편의점", 0x2a2d31));
}
fn maegyo(room: &mut Room) {
    // 38232.
    room.adjuster(Left, -1.65);
    // 38231, 38228.
    stand(room, Right, 2.7, 1.95, stories);
    // 38234.
    room.vending(Left, 13., &[0xb4b7b9, 0x8b8f92]);
    // 29882, 38230.
    stand(room, Left, 15.2, 1.2, |s| picture_door(s, 0x58b4dc));
    // 33599, 47143.
    stand(room, End, -0.7, 3.1, green_hall);
    // 35041.
    stand(room, End, 1.7, 1.3, |s| s.bench(1.2));
}
fn suwon(room: &mut Room) {
    // 38390.
    stand(room, Right, 1.2, 0.9, bus_screen);
    // 33638, 53801: on the platform and below the stairs.
    stand(room, Right, 3.2, 1.7, |s| s.bench(1.6));
    // 38393.
    room.vending(Left, 13., &[0xe6b4bd, 0x8b8f92, GREY]);
    // 42472.
    stand(room, End, 0., 3.1, old_scroll);
}
fn gosaek(room: &mut Room) {
    // 43052.
    room.adjuster(Left, -1.65);
    // 43047, 43050, 43054.
    stand(room, Right, 2.7, 1.95, stories);
    // 43048, 42806.
    room.vending(Left, 13., &[GREY, ORANGE]);
    // 43049, 43051.
    stand(room, Left, 15.4, 2.1, |s| grey_boards(s, 4));
    // 42557, 42558.
    stand(room, End, 0., 3.1, copper_wave);
}
fn omokcheon(room: &mut Room) {
    // 43044, 43043.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // 43038.
    stand(room, Right, 3.2, 1.95, stories);
    // 43039.
    room.vending(Left, 12.9, &[ORANGE]);
    // 43040, 43042.
    stand(room, End, 1.1, 2.1, |s| grey_boards(s, 4));
    stand(room, End, -1.2, 1.5, gold_scales);
}
fn eocheon(room: &mut Room) {
    // 43035.
    room.adjuster(Left, -1.65);
    // The hills in pale blue run along the walls (42868, 43033, 43034, 52865).
    stand(room, Right, 2.7, 1.9, hills);
    stand(room, Left, 13., 1.9, hills);
    // 43034, 52865.
    stand(room, End, -1.2, 1.1, |s| grey_boards(s, 2));
    stand(room, End, 1.2, 1.1, |s| grey_boards(s, 2));
}
fn sari(room: &mut Room) {
    // 43023, 43022.
    room.adjuster(Left, -1.65);
    room.vending(Left, 13., &[0xb4b7b9, 0xb4b7b9]);
}

fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
fn refund(s: &Spot) {
    s.cabinet(GREY, "#24509a", "보증금 환급기");
}
/// Five posters in steel under a dark head (38231, 39043, 43038).
fn stories(s: &Spot) {
    let key = print(s.b, "Suwon stories", 1024., 480., 1.05, |p| {
        rect(p, "#b9bdbf", 0., 0., 1024., 480.);
        rect(p, "#454b52", 0., 0., 1024., 84.);
        write(p, "철도 이야기", 850., 44., 44., 300., "#fff", 700);
        for i in 0..5 {
            let x = 14. + f64::from(i) * 201.;
            rect(p, ["#e08a3c", "#e6d3da", "#e9e4d0", "#dfe8ef", "#6f86b8"][i as usize], x, 98., 192., 370.);
            rect(p, "#f5f6f5", x + 18., 210., 156., 180.);
            for j in 0..6 {
                rect(p, "#7d868c", x + 30., 228. + f64::from(j) * 26., 128. - f64::from((2 * i + j) % 4) * 18., 8.);
            }
            rect(p, "#34548c", x + 24., 126., 120. - f64::from(i % 3) * 18., 28.);
            rect(p, "#c9d3da", x + 24., 168., 90., 12.);
        }
    });
    s.block(Mat::STEEL, [0., 1.52, 0.], [1.86, 0.92, 0.06], 0xaeb3b5);
    s.face(key, [0., 1.52, 0.066], [1.8, 0.844]);
}
/// A board in a blue frame on a curved steel foot (38253, 39033).
fn blue_board(s: &Spot) {
    let key = print(s.b, "Suwon blue board", 350., 820., 1., |p| {
        rect(p, "#2f6fc0", 0., 0., 350., 820.);
        rect(p, "#7d858c", 20., 96., 310., 620.);
        write(p, "알림판", 110., 50., 44., 180., "#fff", 700);
        for i in 0..6 {
            let (x, y) = (44. + f64::from(i % 2) * 138., 130. + f64::from(i / 2) * 190.);
            rect(p, "#eef1f2", x, y, 122., 164.);
            rect(p, ["#d9a83c", "#5f8fb8", "#7aa86f"][i as usize % 3], x + 12., y + 12., 98., 40.);
            for j in 0..4 {
                rect(p, "#8a949b", x + 12., y + 68. + f64::from(j) * 22., 90. - f64::from((i + j) % 3) * 16., 8.);
            }
        }
    });
    s.block(Mat::STEEL, [0., 0.03, 0.04], [0.78, 0.06, 0.62], 0xb9bec0);
    s.block(Mat::PAINT, [0., 1.02, 0.26], [0.76, 1.84, 0.07], 0x2f6fc0);
    s.face(key, [0., 1.02, 0.336], [0.74, 1.734]);
}
/// Tall dark grey boards side by side on one foot (43034, 43042, 43049).
fn grey_boards(s: &Spot, count: u32) {
    let key = print(s.b, "Suwon grey board", 256., 1000., 0.95, |p| {
        rect(p, "#5c6167", 0., 0., 256., 1000.);
        rect(p, "#868b91", 16., 84., 224., 690.);
        write(p, "알림판", 74., 44., 34., 120., "#fff", 700);
        for i in 0..28 {
            rect(p, "#7f848a", 22. + f64::from(i) * 8., 84., 2., 690.);
        }
    });
    let wide = 0.5 * f64::from(count);
    s.block(Mat::STEEL, [0., 0.03, 0.04], [wide + 0.04, 0.06, 0.6], 0x7a7f84);
    s.block(Mat::PAINT, [0., 1.02, 0.2], [wide, 1.92, 0.09], 0x5c6167);
    for i in 0..count {
        s.face(key, [(f64::from(i) + 0.5) * 0.5 - wide / 2., 1.02, 0.296], [0.48, 1.875]);
    }
}
/// The black upright screen with the buses outside (38246, 38390, 39028, 39047).
fn bus_screen(s: &Spot) {
    let key = print(s.b, "Suwon bus screen", 448., 960., 1.15, |p| {
        rect(p, "#e9eef4", 0., 0., 448., 960.);
        rect(p, "#2c49a8", 0., 0., 448., 96.);
        write(p, "버스 도착 정보", 224., 50., 46., 400., "#fff", 700);
        rect(p, "#3f9a86", 0., 96., 448., 34.);
        for i in 0..9 {
            let y = 160. + f64::from(i) * 44.;
            rect(p, "#5f7fb8", 24., y, 60., 22.);
            rect(p, "#8d9aa8", 104., y + 4., 180. - f64::from(i % 3) * 30., 12.);
            rect(p, "#c2703c", 340., y + 4., 80., 12.);
        }
        rect(p, "#b83248", 0., 566., 448., 62.);
        for i in 0..6 {
            rect(p, "#f4dfe2", 30. + f64::from(i) * 68., 582., 36., 28.);
            rect(p, "#bcd3dc", 20., 660. + f64::from(i) * 48., 408., 5.);
            rect(p, "#d9c27a", 48. + f64::from(i) * 66., 640., 6., 300.);
        }
    });
    s.block(Mat::STEEL, [0., 0.03, 0.02], [0.84, 0.06, 0.46], 0x3a3d40);
    s.block(Mat::PAINT, [0., 1.06, 0.1], [0.78, 2.02, 0.16], 0x17191c);
    s.face(key, [0., 1.26, 0.266], [0.67, 1.436]);
    s.block(Mat::PAINT, [0., 0.28, 0.26], [0.14, 0.14, 0.006], 0xe9ebec);
}
/// Lockers with books to lend, the desk between them, two boxes to give them
/// back, and a name above (38239, 39029, 47151).
fn library(s: &Spot, accent: u32) {
    let name = print(s.b, "Suwon small library", 1024., 144., 1., |p| {
        rect(p, "#3f4347", 0., 0., 1024., 144.);
        write(p, "작은 도서관", 512., 74., 84., 960., "#f0e6bf", 700);
    });
    s.block(Mat::PAINT, [0., 2.3, 0.1], [2., 0.3, 0.06], 0x3f4347);
    s.face(name, [0., 2.3, 0.166], [1.92, 0.27]);
    s.block(Mat::PAINT, [-0.75, 0.95, 0.], [1.4, 1.9, 0.5], 0xe4e6e5);
    for col in 0..3 {
        let u = -1.2 + 0.45 * f64::from(col);
        s.block(Mat::PAINT, [u, 0.98, 0.5], [0.4, 1.74, 0.012], accent);
        for row in 0..9 {
            s.block(Mat::RUBBER, [u, 0.21 + 0.19 * f64::from(row), 0.512], [0.35, 0.155, 0.012], 0x202327);
            s.block(Mat::STEEL, [u, 0.16 + 0.19 * f64::from(row), 0.524], [0.1, 0.018, 0.006], 0xd7dadb);
        }
    }
    s.block(Mat::PAINT, [0.2, 0.95, 0.], [0.42, 1.9, 0.52], 0x24272b);
    s.block(Mat::LIGHT, [0.2, 1.42, 0.52], [0.3, 0.42, 0.006], 0xdfe8ea);
    s.block(Mat::STEEL, [0.2, 1.02, 0.52], [0.26, 0.08, 0.02], 0xb4b9bb);
    return_box(s, 0.72);
    return_box(s, 1.24);
}
/// A grey box with a slot and a notice.
fn return_box(s: &Spot, u: f64) {
    s.block(Mat::PAINT, [u, 0.74, 0.], [0.5, 1.48, 0.5], 0x9aa1a8);
    s.block(Mat::RUBBER, [u, 1.24, 0.5], [0.26, 0.06, 0.008], 0x1d2023);
    s.block(Mat::PAINT, [u, 0.62, 0.5], [0.34, 0.3, 0.008], 0xe6e8e9);
    s.block(Mat::PAINT, [u, 0.74, 0.508], [0.34, 0.06, 0.004], 0xb84438);
}
/// Boxes to give books back on both sides of a black post (39039).
fn returns(s: &Spot) {
    return_box(s, -0.52);
    return_box(s, 0.52);
    s.block(Mat::PAINT, [0., 0.92, 0.], [0.44, 1.84, 0.52], 0x24272b);
    s.block(Mat::LIGHT, [0., 1.56, 0.52], [0.26, 0.26, 0.006], 0xe9ddd0);
    s.block(Mat::PAINT, [0., 0.6, 0.52], [0.3, 0.6, 0.006], 0xe9ebec);
}
/// The door of the nursing room, a steel frame round a painted meadow.
fn picture_door(s: &Spot, sky: u32) {
    let title = print(s.b, "Suwon nursing room", 512., 144., 1.05, |p| {
        rect(p, "#24509a", 0., 0., 512., 144.);
        write(p, "수유방", 256., 74., 80., 460., "#fff", 700);
    });
    let key = print(s.b, &format!("Suwon meadow {sky:06x}"), 400., 960., 1., |p| {
        rect(p, &format!("#{sky:06x}"), 0., 0., 400., 960.);
        for i in 0..5 {
            let t = f64::from(i);
            rect(p, "#f6f7f2", 30. + t * 71. % 260., 70. + t * 74., 110., 26.);
            rect(p, "#f6f7f2", 52. + t * 71. % 260., 52. + t * 74., 62., 22.);
        }
        rect(p, "#7cb85a", 0., 640., 400., 320.);
        rect(p, "#5f9f48", 0., 800., 400., 160.);
        for i in 0..14 {
            let t = f64::from(i);
            let (x, y) = (16. + t * 97. % 360., 680. + t * 53. % 240.);
            rect(p, "#3f7f3c", x + 6., y, 5., 34.);
            rect(p, ["#f2d24a", "#ee8fa6", "#fbfbf4"][i as usize % 3], x, y - 14., 17., 17.);
        }
        // Two children, a round head on a coat.
        for (x, coat) in [(120., "#d8553f"), (236., "#3f6fb8")] {
            rect(p, coat, x, 560., 64., 120.);
            rect(p, "#4a3a30", x + 10., 680., 16., 50.);
            rect(p, "#4a3a30", x + 38., 680., 16., 50.);
            p.set_fill_style(css("#f0cfa8"));
            p.begin_path();
            p.arc(x + 32., 520., 40., 0., PI * 2.);
            p.fill();
        }
    });
    s.block(Mat::STEEL, [0., 1.07, 0.], [1.06, 2.14, 0.05], 0xb4b9bb);
    s.face(key, [0., 1.02, 0.056], [0.84, 2.016]);
    s.block(Mat::STEEL, [0.36, 1.02, 0.056], [0.03, 0.3, 0.04], 0xd2d6d7);
    s.block(Mat::RUBBER, [0., 2.32, 0.02], [0.9, 0.26, 0.06], 0x24282b);
    s.face(title, [0., 2.32, 0.086], [0.86, 0.242]);
}
/// A tiled roof over open columns, green and white tiles (33599, 47143).
fn green_hall(s: &Spot) {
    let key = print(s.b, "Maegyo tile hall", 960., 736., 0.95, |p| {
        rect(p, "#a9c0b0", 0., 0., 960., 736.);
        for i in 0..40 {
            let (x, y) = (f64::from(i * 7 % 30) * 32., f64::from(i * 11 % 23) * 32.);
            rect(p, ["#93ae9d", "#bccdbf"][i as usize % 2], x, y, 32., 32.);
        }
        // Each row of the roof reaches farther out, the lowest one turns up.
        for i in 0..9 {
            let t = f64::from(i);
            let half = 210. + t * 24.;
            rect(p, "#2f6a40", 540. - half, 150. + t * 26., 2. * half, 26.);
            for j in 0..18 {
                rect(p, "#dfe6da", 540. - half + (f64::from(j) + 0.3) * half / 9., 152. + t * 26., 7., 22.);
            }
        }
        rect(p, "#dfe6da", 330., 128., 420., 20.);
        for x in [138., 910.] {
            rect(p, "#2f6a40", x, 330., 32., 26.);
        }
        rect(p, "#24502f", 180., 384., 720., 40.);
        rect(p, "#2f6a40", 200., 424., 680., 250.);
        for i in 0..9 {
            let x = 212. + f64::from(i) * 80.;
            rect(p, "#e6ebe0", x, 424., 14., 250.);
            rect(p, "#e6ebe0", x + 22., 560., 44., 10.);
            rect(p, "#e6ebe0", x + 22., 600., 44., 74.);
        }
        rect(p, "#dfe6da", 150., 674., 780., 24.);
        for i in 0..=30 {
            rect(p, "#7f948a", f64::from(i) * 32. - 1., 0., 2., 736.);
        }
        for i in 0..=23 {
            rect(p, "#7f948a", 0., f64::from(i) * 32. - 1., 960., 2.);
        }
    });
    s.face(key, [0., 1.25, 0.012], [3., 2.3]);
}
/// Eight brown sheets of an old scroll between slate tiles (42472).
fn old_scroll(s: &Spot) {
    let key = print(s.b, "Suwon old scroll", 1200., 900., 0.95, |p| {
        rect(p, "#6b7276", 0., 0., 1200., 900.);
        for i in 0..15 {
            for j in 0..12 {
                if (i * 5 + j * 3) % 4 == 0 {
                    rect(p, "#7a8286", f64::from(i) * 80., f64::from(j) * 75., 80., 75.);
                }
            }
        }
        for i in 0..8 {
            let x = 60. + f64::from(i) * 136.;
            rect(p, ["#a58a5e", "#957a50"][i as usize % 2], x, 190., 128., 500.);
            // Roofs above each other, wide and narrow, and people as short strokes.
            for j in 0..5 {
                let y = 230. + f64::from(j) * 88. + f64::from(i * 3 % 4) * 9.;
                let wide = 96. - f64::from((i + 2 * j) % 3) * 22.;
                rect(p, "#5f4a30", x + 64. - wide / 2., y, wide, 9.);
                rect(p, "#7a603c", x + 64. - wide * 0.38, y + 9., wide * 0.76, 24.);
                for k in 0..7 {
                    rect(p, "#4f3d28", x + 12. + f64::from(k) * 15., y + 46. + f64::from((i + j + k) % 3) * 6., 5., 11.);
                }
            }
        }
        for i in 0..=15 {
            rect(p, "#565c60", f64::from(i) * 80. - 1., 0., 2., 900.);
        }
        for i in 0..=12 {
            rect(p, "#565c60", 0., f64::from(i) * 75. - 1., 1200., 2.);
        }
    });
    s.face(key, [0., 1.22, 0.012], [3., 2.25]);
}
/// Steel fins with a waving plate of brass across them (42557, 42558).
fn copper_wave(s: &Spot) {
    s.block(Mat::PAINT, [0., 1.25, 0.], [3., 2.3, 0.02], 0x4a3a30);
    for i in 0..30 {
        let u = (f64::from(i) + 0.5) * 0.1 - 1.5;
        s.block(Mat::STEEL, [u, 1.25, 0.02], [0.055, 2.3, 0.06], 0xa89a8e);
    }
    for i in 0..24 {
        let u = (f64::from(i) + 0.5) * 0.075 - 0.9;
        let h = 1.5 + 0.09 * js::sin(u * 3.4);
        s.block(Mat::PAINT, [u, h, 0.08], [0.076, 0.66, 0.03], 0x6a3f2a);
        s.block(Mat::STEEL, [u, h, 0.11], [0.076, 0.46, 0.012], 0xc9a457);
    }
}
/// Small brass scales in the shape of an egg on dark wood (43040, 43042).
fn gold_scales(s: &Spot) {
    let key = print(s.b, "Omokcheon brass scales", 560., 960., 1., |p| {
        rect(p, "#5b4030", 0., 0., 560., 960.);
        for row in 0..34 {
            for col in 0..14 {
                let x = 30. + f64::from(col) * 36. + f64::from(row % 2) * 18.;
                let y = 60. + f64::from(row) * 25.;
                let (a, c) = ((x + 13. - 280.) / 235., (y + 7. - 480.) / 420.);
                if a * a + c * c < 1. {
                    rect(p, ["#c79a4a", "#a87c36", "#dcb566"][((row * 3 + col * 5) % 3) as usize], x, y, 27., 14.);
                }
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.25, 0.], [1.4, 2.4, 0.05], 0x4a3326);
    s.face(key, [0., 1.25, 0.056], [1.38, 2.366]);
}
/// A pale blue band with a peak in it, painted on the wall (43033, 52865).
fn hills(s: &Spot) {
    const BLUE: u32 = 0x9cc9dc;
    for i in 0..9 {
        let t = f64::from(i);
        s.block(Mat::PAINT, [0., 1.4 + 0.03 * t, 0.], [0.9 - 0.1 * t, 0.03, 0.006], BLUE);
    }
    s.block(Mat::PAINT, [0., 1.24, 0.], [1.8, 0.3, 0.006], BLUE);
    for (u, high) in [(-0.7, 0.07), (0.62, 0.1)] {
        s.block(Mat::PAINT, [u, 1.39 + high / 2., 0.], [0.3, high, 0.006], BLUE);
    }
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
/// The map gives this one no number.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "고색" && e.exit.is_empty()
}
/// Gosaek: a thick flat roof of grey metal on two broad piers, clear glass on
/// pale stone, rows of small lights, the blue board on the front edge (exit 1 in
/// 42564, exit 3 in 24419, 42805 and 42874).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const UNDER: f64 = 2.86;
    const LOW: f64 = 1.03;
    const METAL: u32 = 0xa9abac;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let u = e.width / 2. + js::max(0., js::min(0.2, js::min(e.apron[0], e.apron[1]) - 0.1));
    let tip = front - js::max(0., js::min(0.8, e.apron[2] - 0.3));
    let end = back + js::min(0.12, e.apron[3]);
    let (long, mid) = (end - tip, (tip + end) / 2.);
    block(Mat::PAINT, 0., UNDER + 0.24, mid, 2. * u, 0.48, long, METAL);
    block(Mat::PAINT, 0., UNDER - 0.008, mid, 2. * u - 0.1, 0.012, long - 0.1, 0x8d9092);
    for i in js::range(0., 5.) {
        for q in [-0.6, 0., 0.6] {
            block(Mat::LAMP, q * line, UNDER - 0.02, tip + long * (i + 0.5) / 5., 0.3, 0.02, 0.14, 0xf4f1e6);
        }
    }
    let from = front + 0.7;
    let n = js::max(3., js::round((back - from) / 1.4));
    let step = (back - from) / n;
    for side in [-1., 1.] {
        let x = side * line;
        block(Mat::BASE, x, 0.495, 0., 0.225, 0.99, e.length - 0.04, 0xc6c1b7);
        block(Mat::BASE, side * (line - 0.03), UNDER / 2., front + 0.36, 0.4, UNDER, 0.68, 0xb9b8b4);
        for h in [0.95, 1.9] {
            block(Mat::BASE, side * (line - 0.03), h, front + 0.016, 0.4, 0.014, 0.01, 0x8f8e8a);
        }
        for i in js::range(0., n) {
            let (v, w) = (from + step * i, from + step * (i + 1.));
            both(b, TINTED, [point(x, LOW, v), point(x, UNDER, v), point(x, UNDER, w), point(x, LOW, w)], 0xb9c8c8);
            block(Mat::PAINT, x, (LOW + UNDER) / 2., js::min(back - 0.08, w), 0.14, UNDER - LOW, 0.14, METAL);
        }
    }
    let v = back - 0.11;
    both(b, TINTED, [point(-line, LOW, v), point(-line, UNDER, v), point(line, UNDER, v), point(line, LOW, v)], 0xb9c8c8);
    let key = print(b, "Gosaek exit board", 768., 96., 0.95, |p| {
        rect(p, "#2456a8", 0., 0., 768., 96.);
        p.set_fill_style(css("#f5b81c"));
        p.begin_path();
        p.arc(60., 48., 30., 0., PI * 2.);
        p.fill();
        write(p, e.station, 340., 50., 56., 220., "#f8f7ee", 700);
        write(p, e.en, 500., 54., 26., 150., "#f8f7ee", 700);
    });
    let wide = js::min(2.8, 1.8 * line);
    let high = wide / 8.;
    block(Mat::RUBBER, 0., UNDER + 0.24, tip - 0.03, wide + 0.05, high + 0.05, 0.1, 0x303133);
    block(key, 0., UNDER + 0.24, tip - 0.084, wide, high, 0.008, 0xffffff);
}
