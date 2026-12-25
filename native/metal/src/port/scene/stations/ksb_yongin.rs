//! The Suin-Bundang Line from Sunae to Sanggal: what stands in the ticket halls,
//! and the exits of Sunae, Jeongja, Migeum and Giheung. The walls of
//! k1n_survey.rs say where there is room. Colours and kinds of things are read
//! off the photographs named at each piece. Where a piece stands and how large
//! it is are estimates. The words and pictures are our own.
use super::exit_form::{Site, TINTED, stone_posts};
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
use crate::scene::exit_shape::prism;
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "Kd" || upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let build = match id {
        "K229" => sunae,
        "K230" => jeongja,
        "K231" => migeum,
        "K232" => ori,
        "K233" => jukjeon,
        "K234" => bojeong,
        "K235" => guseong,
        "K236" => singal,
        "K237" => giheung,
        "K238" => sanggal,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    build(&mut room);
}
const YELLOW: u32 = 0xe2d88e;
const GREY: u32 = 0x9a9d9f;
fn sunae(room: &mut Room) {
    // 39983.
    room.adjuster(Left, -1.65);
    // 39981.
    stand(room, Right, 3.2, 1.95, stories);
    // 39980.
    room.vending(Left, 13., &[0x6b4a36, YELLOW]);
    stand(room, Left, 15.4, 1.5, photo_booth);
    // 46735.
    stand(room, End, 0., 2.6, |s| s.shop(2.6, "#6a7076", "편의점", 0x7d8387));
    // 35346.
    stand(room, End, 2.6, 1.9, |s| s.bench(1.8));
}
fn jeongja(room: &mut Room) {
    // 39100.
    room.adjuster(Left, -1.65);
    // The red pavilion in the tiles (6056, 32283, 41742).
    stand(room, End, 0., 3.1, pavilion);
    // 6056.
    stand(room, Right, 2.7, 2.9, bright_wall);
    // 39096.
    stand(room, Left, 13., 1.5, photo_booth);
    room.vending(Left, 14.6, &[YELLOW]);
    // 54009.
    stand(room, Left, 16., 0.9, blue_plan);
    // 54008.
    stand(room, End, 2.2, 0.5, |s| s.phone(0., 0xb9bfc2));
}
fn migeum(room: &mut Room) {
    // 36709, 42222.
    room.adjuster(Left, -1.65);
    // 36703.
    stand(room, Right, 1.2, 0.84, |s| s.cabinet(0x3f78b8, "#24509a", "휴대폰 충전"));
    room.vending(Left, 13., &[GREY]);
    // 36708.
    stand(room, Left, 14.8, 1.5, photo_booth);
    // 29429, 31285.
    stand(room, End, 0., 2.9, bright_wall);
    // 34793.
    stand(room, Right, 3.4, 2.3, |s| s.shop(2.3, "#6a7076", "편의점", 0x7d8387));
    // One telephone, on a pillar in 36704.
    stand(room, End, 2.2, 0.5, |s| s.phone(0., 0xb9bfc2));
}
fn ori(room: &mut Room) {
    // 39976.
    room.adjuster(Left, -1.65);
    // Three telephones and the booth between the dark pipes (39971).
    stand(room, Left, 13.8, 3.5, |s| {
        pipes(s, 3.5);
        for u in [-1.5, -0.85, -0.35] {
            s.phone(u, 0xb9bfc2);
        }
        photo_booth(&Spot { at: s.at + 1., ..*s });
    });
    // 39973. The grey one beside it finds no room.
    room.vending(Left, 16.4, &[YELLOW]);
    // 39970, 23408.
    stand(room, Right, 1.2, 0.84, |s| s.cabinet(0xe4e6e5, "#2f3f9a", "무인민원발급기"));
    // 39972.
    stand(room, Right, 3.2, 1.95, stories);
    // 32704.
    stand(room, End, 0., 2.9, bright_wall);
    // 35345.
    stand(room, End, 2.6, 1.7, |s| s.bench(1.6));
}
fn jukjeon(room: &mut Room) {
    // 39963.
    room.adjuster(Left, -1.65);
    // 39966.
    stand(room, Right, 3.2, 1.95, stories);
    // 35343.
    room.vending(Left, 13., &[YELLOW]);
    // The pink door and the bamboo in the tiles beside it (39961).
    stand(room, Left, 14.6, 1.2, |s| s.doorway(0xd58fa6, "수유방"));
    stand(room, Left, 16.2, 1.7, bamboo);
    // 34493, 30447.
    stand(room, End, 0., 2.9, bright_wall);
}
fn bojeong(room: &mut Room) {
    // 39094.
    room.adjuster(Left, -1.65);
    // 39087, 39088; 39091.
    stand(room, Right, 2.7, 1.95, pinboard);
    stand(room, Left, 15., 1.95, stories);
    // 39090.
    stand(room, Left, 13., 1.2, |s| s.doorway(0x39504b, "수유방"));
    // 35173.
    stand(room, End, 0., 1.7, |s| s.bench(1.6));
}
fn guseong(room: &mut Room) {
    // 39083.
    room.adjuster(Left, -1.65);
    // 39076, with the nursing room beside it (39079); 39085.
    stand(room, Right, 1.8, 1.95, pinboard);
    stand(room, Right, 3.6, 1.2, |s| s.doorway(0xb9bdbd, "수유방"));
    stand(room, End, -1.9, 1.95, stories);
    // 39080, and the yellow case of 39078 and 39082.
    room.vending(Left, 13., &[0xb4b7b9, 0xb4b7b9, 0x5c6064]);
    room.vending(Left, 15.8, &[YELLOW]);
    // 39081.
    stand(room, End, 0., 1.6, |s| boards(s, 2));
    // 35170.
    stand(room, End, 2., 1.7, |s| s.bench(1.6));
}
fn singal(room: &mut Room) {
    // 39072.
    room.adjuster(Left, -1.65);
    // 39067.
    stand(room, Right, 2.7, 1.95, pinboard);
    // 39069, 39070.
    room.vending(Left, 13., &[YELLOW]);
    stand(room, Left, 14.4, 1.2, |s| s.doorway(0x39504b, "수유방"));
    // The steel doors of the hydrant and the switches (39069, 52971).
    stand(room, Left, 16., 1.5, steel_case);
    // 35167.
    stand(room, End, 0., 1.7, |s| s.bench(1.6));
}
fn giheung(room: &mut Room) {
    // 53918, 50270.
    stand(room, Right, 2.7, 1.95, pinboard);
    // 50269.
    room.vending(Left, 13., &[0xe4e6e5, 0xb5382e]);
    // 53745.
    stand(room, End, 0., 2.6, |s| s.shop(2.6, "#1d1f22", "편의점", 0x2a2d31));
    // 53746.
    stand(room, Left, 15.4, 1.7, |s| {
        s.block(Mat::PAINT, [0., 0.18, 0.12], [1.5, 0.32, 0.34], 0x5f6365);
        s.block(Mat::PAINT, [0., 0.38, 0.09], [1.6, 0.08, 0.4], 0xdfe1e0);
        s.block(Mat::PAINT, [0., 0.44, 0.09], [1.6, 0.04, 0.4], 0xb98a52);
    });
}
fn sanggal(room: &mut Room) {
    // 39063.
    room.adjuster(Left, -1.65);
    // 39061, with the nursing room beside it.
    stand(room, Right, 1.7, 1.95, stories);
    stand(room, Right, 3.4, 1.2, |s| s.doorway(0x5fb2d6, "수유방"));
    // 39058, 39065.
    room.vending(Left, 13.8, &[YELLOW, 0x5c6064, GREY]);
    // 39062.
    stand(room, End, 0., 0.9, |s| boards(s, 1));
}

fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
/// Five posters in steel under a dark head (39061, 39085, 39091).
fn stories(s: &Spot) {
    let key = print(s.b, "Yongin stories", 1024., 480., 1.05, |p| {
        rect(p, "#b9bdbf", 0., 0., 1024., 480.);
        rect(p, "#454b52", 0., 0., 1024., 84.);
        write(p, "철도 이야기", 850., 44., 44., 300., "#fff", 700);
        for i in 0..5 {
            let x = 14. + f64::from(i) * 201.;
            rect(p, ["#e8e4dc", "#5f9f8a", "#2f5f9f", "#d98f8f", "#efe9da"][i as usize], x, 98., 192., 370.);
            rect(p, "#f5f6f5", x + 18., 256., 156., 140.);
            for j in 0..5 {
                rect(p, "#7d868c", x + 30., 270. + f64::from(j) * 24., 128. - f64::from((i + 2 * j) % 3) * 24., 8.);
            }
            rect(p, "#3f6fae", x + 24., 124., 104. + f64::from(i % 3) * 18., 26.);
            rect(p, "#c9d3da", x + 24., 168., 90., 60.);
        }
    });
    s.block(Mat::STEEL, [0., 1.52, 0.], [1.86, 0.92, 0.06], 0xaeb3b5);
    s.face(key, [0., 1.52, 0.066], [1.8, 0.844]);
}
/// Sheets pinned to dark felt in a blue frame (39067, 39076, 39087, 53918).
fn pinboard(s: &Spot) {
    let key = print(s.b, "Yongin pinboard", 1024., 600., 1., |p| {
        rect(p, "#2456a6", 0., 0., 1024., 600.);
        rect(p, "#596066", 26., 84., 972., 490.);
        write(p, "알림판", 100., 44., 42., 160., "#fff", 700);
        for i in 0..5 {
            let x = 56. + f64::from(i) * 188.;
            let high = 290. - f64::from(i * 3 % 4) * 22.;
            rect(p, ["#e9dfe0", "#dfe9f2", "#f4f4f0", "#e9c79a", "#3f6fb8"][i as usize], x, 116., 162., high);
            for j in 0..6 {
                rect(p, "#8a949b", x + 18., 150. + f64::from(j) * 34., 124. - f64::from((i + j) % 3) * 26., 9.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [1.88, 1.12, 0.05], 0x2456a6);
    s.face(key, [0., 1.5, 0.056], [1.84, 1.078]);
}
/// Boards in blue frames on a curved steel foot, one (39062) or two (39081).
fn boards(s: &Spot, count: u32) {
    let key = print(s.b, "Yongin standing board", 350., 820., 1., |p| {
        rect(p, "#2860ae", 0., 0., 350., 820.);
        rect(p, "#5a6066", 20., 96., 310., 620.);
        write(p, "알림판", 110., 50., 44., 180., "#fff", 700);
        rect(p, "#f2f0ec", 80., 180., 190., 280.);
        rect(p, "#d98f9f", 80., 180., 190., 90.);
        for j in 0..5 {
            rect(p, "#7d868c", 98., 296. + f64::from(j) * 30., 150. - f64::from(j % 3) * 28., 9.);
        }
    });
    let wide = 0.75 * f64::from(count);
    s.block(Mat::STEEL, [0., 0.03, 0.04], [wide, 0.06, 0.62], 0xb9bec0);
    s.block(Mat::STEEL, [0., 0.09, 0.14], [wide - 0.04, 0.08, 0.36], 0xb9bec0);
    s.block(Mat::PAINT, [0., 1.02, 0.26], [wide, 1.78, 0.07], 0x2860ae);
    for i in 0..count {
        let u = (f64::from(i) + 0.5) * 0.75 - wide / 2.;
        s.face(key, [u, 1.02, 0.336], [0.73, 1.71]);
    }
}
/// A wide lit advertisement in a thin frame (6056, 29429, 32704).
fn bright_wall(s: &Spot) {
    let key = print(s.b, "Yongin bright wall", 1024., 512., 1.2, |p| {
        rect(p, "#f4f8fb", 0., 0., 1024., 512.);
        for i in 0..16 {
            let t = f64::from(i) / 15. * PI;
            let color = ["#c94b3f", "#2f6fb0", "#e0a92c", "#30353a"][i as usize % 4];
            rect(p, color, 300. - 220. * js::sin(t), 256. - 190. * js::cos(t), 24., 18.);
        }
        write(p, "광고 자리", 660., 236., 64., 420., "#30353a", 700);
        write(p, "문의는 고객지원실로", 660., 306., 32., 420., "#6a7278", 700);
    });
    s.block(Mat::PAINT, [0., 1.45, 0.], [2.84, 1.46, 0.1], 0x9da3a6);
    s.face(key, [0., 1.45, 0.106], [2.76, 1.38]);
}
/// White lines on blue under a dark head (54009).
fn blue_plan(s: &Spot) {
    let key = print(s.b, "Yongin blue plan", 640., 560., 1., |p| {
        rect(p, "#2c4d95", 0., 0., 640., 560.);
        rect(p, "#3c4046", 0., 0., 640., 110.);
        write(p, "종합안내판", 170., 56., 50., 300., "#fff", 700);
        for i in 0..4 {
            let y = 190. + f64::from(i) * 84.;
            rect(p, "#dfe6ee", 60., y, 520. - f64::from(i % 2) * 90., 5.);
            rect(p, "#dfe6ee", 120. + f64::from(i) * 110., 190., 5., 252.);
            rect(p, "#e2b43c", 110. + f64::from(i) * 110., y - 8., 20., 20.);
        }
    });
    s.block(Mat::STEEL, [0., 1.5, 0.], [0.84, 0.74, 0.04], 0xc3c8ca);
    s.face(key, [0., 1.5, 0.046], [0.8, 0.7]);
}
/// A pavilion on red posts beside a blue stream, laid in the tiles of the wall.
fn pavilion(s: &Spot) {
    // Columns and rows of tiles, 32 pixels wide and 16 high.
    const RED: &str = "#c23a22";
    const BLUE: &str = "#4b7486";
    let key = print(s.b, "Jeongja tile pavilion", 960., 736., 0.95, |p| {
        rect(p, "#e9e6da", 0., 0., 960., 736.);
        let tile = |color: &str, x: f64, y: f64, w: f64, h: f64| rect(p, color, x * 32., y * 16., w * 32., h * 16.);
        for i in 0..6 {
            let t = f64::from(i);
            tile("#c3d3a4", 0., 4. + t, 9. - t * 1.5, 1.);
        }
        // The stream comes in at the top and falls beside the pavilion.
        for i in 0..7 {
            let t = f64::from(i);
            tile(BLUE, 11. - t, 2. + t, 6., 1.);
        }
        tile(BLUE, 5., 9., 3., 37.);
        // The roof, wider with each row, its lowest rows turned up at the ends.
        for (row, half) in [1., 2., 4., 5., 6., 6., 7., 7.5, 6., 5.].into_iter().enumerate() {
            tile(RED, 21.5 - half, 7. + 1.5 * row as f64, 2. * half, 1.5);
        }
        for x in [17., 24.5] {
            tile(RED, x, 22., 1.5, 22.);
            tile(RED, x - 0.5, 43., 2.5, 2.);
        }
        tile(RED, 15.5, 38., 12., 2.);
        for i in 0..=30 {
            rect(p, "#8f8f86", f64::from(i) * 32. - 1., 0., 2., 736.);
        }
        for i in 0..=46 {
            rect(p, "#8f8f86", 0., f64::from(i) * 16. - 1., 960., 2.);
        }
    });
    s.face(key, [0., 1.25, 0.012], [3., 2.3]);
}
/// Dark canes on tiles in orange brown (39961).
fn bamboo(s: &Spot) {
    let key = print(s.b, "Jukjeon tile bamboo", 640., 800., 0.95, |p| {
        rect(p, "#c58a5e", 0., 0., 640., 800.);
        for i in 0..6 {
            let x = 40. + f64::from(i) * 102.;
            let wide = 26. + f64::from(i * 5 % 3) * 12.;
            rect(p, ["#2f4a38", "#1f2c25", "#3f6148"][i as usize % 3], x, 0., wide, 800.);
            for j in 0..6 {
                let y = 60. + f64::from(j) * 130. + f64::from(i * 37 % 60);
                rect(p, "#141b17", x, y, wide, 7.);
                let side = if (i + j) % 2 == 0 { wide } else { -52. };
                rect(p, "#26382c", x + side, y - 14., 52., 12.);
            }
        }
        for i in 0..=16 {
            rect(p, "#9a6a48", 0., f64::from(i) * 50. - 1., 640., 2.);
        }
        for i in 0..=8 {
            rect(p, "#9a6a48", f64::from(i) * 80. - 1., 0., 2., 800.);
        }
    });
    s.face(key, [0., 1.15, 0.012], [1.6, 2.]);
}
/// Dark pipes that stand on the wall and fork below the ceiling (23408, 39971,
/// 39975).
fn pipes(s: &Spot, wide: f64) {
    const FORK: f64 = 1.95;
    const TOP: f64 = 2.45;
    let n = js::max(1., js::round(wide / 1.3));
    let step = wide / n;
    for i in js::range(0., n) {
        let u = (i + 0.5) * step - wide / 2.;
        s.b.rod(Mat::PAINT, s.point(u, 0.1, 0.04), s.point(u, FORK, 0.04), 0.03, 0x2f3134, 0.);
        for side in [-1., 1.] {
            s.b.rod(Mat::PAINT, s.point(u, FORK, 0.04), s.point(u + side * step / 2., TOP, 0.04), 0.03, 0x2f3134, 0.);
        }
    }
}
/// A wide steel case with three doors.
fn steel_case(s: &Spot) {
    s.block(Mat::STEEL, [0., 0.85, 0.], [1.4, 1.5, 0.14], 0xa9aeb0);
    for u in [-0.46, 0., 0.46] {
        s.block(Mat::STEEL, [u, 0.85, 0.14], [0.44, 1.42, 0.012], 0xb9bec0);
        s.block(Mat::RUBBER, [u + 0.15, 0.9, 0.152], [0.03, 0.12, 0.01], 0x2a2d30);
    }
    s.block(Mat::PAINT, [-0.46, 1.4, 0.152], [0.14, 0.14, 0.03], 0xb5302a);
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && matches!((e.station, e.exit), ("수내" | "기흥", "3") | ("정자" | "미금", "1"))
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match e.station {
        "수내" => porch(b, e, s),
        "정자" => falling_glass(b, e, s),
        "미금" => tunnel(b, e, s),
        _ => raised_glass(b, e, s),
    }
}
/// Tiles and stone on the walls of the stairs.
pub fn lining(e: &Entrance) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    Some(match (e.station, e.exit) {
        // Cream tiles (41712, 41728).
        ("정자", "1") => 0xdfd9c6,
        // White tiles with a breath of green (31284, 42212).
        ("미금", "1") => 0xcfdcd6,
        // 46639
        ("기흥", "3") => 0xdfe3de,
        _ => return None,
    })
}
/// The blue board with the dot of the line, seen from the street.
fn name_board(b: &Batch, e: &Entrance, s: &Site, [h, v]: [f64; 2], wide: f64) {
    let key = print(b, &format!("Yongin exit board {}", e.node), 768., 96., 0.95, |p| {
        rect(p, "#2560b4", 0., 0., 768., 96.);
        p.set_fill_style(css("#f5b81c"));
        p.begin_path();
        p.arc(60., 48., 30., 0., PI * 2.);
        p.fill();
        write(p, e.station, 230., 50., 58., 250., "#f8f7ee", 700);
        write(p, e.en, 470., 52., 28., 190., "#f8f7ee", 700);
        write(p, e.exit, 700., 50., 58., 60., "#f8f7ee", 700);
    });
    let high = wide / 8.;
    (s.block)(Mat::RUBBER, 0., h, v, wide + 0.05, high + 0.05, 0.1, 0x303133);
    (s.block)(key, 0., h, v - 0.054, wide, high, 0.008, 0xffffff);
}
/// Pale granite over the low glass of the common side walls, tiles inside.
fn low_walls(e: &Entrance, s: &Site, stone: u32) {
    let edge = e.width / 2. - 0.13;
    let tiles = lining(e).unwrap_or(stone);
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * edge, 0.495, 0., 0.225, 0.99, e.length - 0.04, stone);
        (s.block)(Mat::BASE, side * (edge - 0.118), 0.5, 0.28, 0.012, 0.94, e.length - 0.96, tiles);
    }
}
/// Sunae: a broad flat porch with a purple brown edge and a white ceiling on
/// square posts of dark stone (30453, 32706).
fn porch(b: &Batch, e: &Entrance, s: &Site) {
    const UNDER: f64 = 2.9;
    const EDGE: u32 = 0x634a50;
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let u = e.width / 2. + js::max(0., js::min(0.7, js::min(e.apron[0], e.apron[1]) - 0.1));
    let tip = front - js::max(0., js::min(1.1, e.apron[2] - 0.3));
    let end = back + js::min(0.3, e.apron[3]);
    let (long, mid) = (end - tip, (tip + end) / 2.);
    block(Mat::PAINT, 0., UNDER + 0.2, mid, 2. * u, 0.4, long, EDGE);
    block(Mat::PAINT, 0., UNDER - 0.008, mid, 2. * u - 0.12, 0.012, long - 0.12, 0xdddcd8);
    // A lighter line along the upper rim.
    block(Mat::PAINT, 0., UNDER + 0.42, mid, 2. * u + 0.06, 0.05, long + 0.06, 0x8a6f72);
    for side in [-1., 1.] {
        for v in [front + 0.25, back - 0.3] {
            block(Mat::BASE, side * line, UNDER / 2., v, 0.4, UNDER, 0.4, 0x5b5653);
        }
        for i in js::range(0., 4.) {
            block(Mat::LAMP, side * u * 0.45, UNDER - 0.02, tip + long * (i + 0.5) / 4., 0.18, 0.02, 0.18, 0xf4f1e6);
        }
    }
    name_board(b, e, s, [UNDER - 0.22, tip + 0.35], js::min(2.6, 1.6 * line));
}
/// Jeongja: a tall frame of blue grey panels, its box lintel wider than the
/// legs. Green glass falls behind it in a curve, an arch in each side (26084,
/// 30164, 32282, 41711, 41723, 41724).
fn falling_glass(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 3.75;
    const LOW: f64 = 1.03;
    const METAL: u32 = 0xa3b0b6;
    const RIB: u32 = 0x5f7f80;
    const PANE: u32 = 0x9cc9bb;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let from = front + 0.55;
    let long = back - from;
    let roof = |v: f64| {
        let t = js::max(0., js::min(1., (v - from) / long));
        LOW + 0.1 + (TOP - LOW - 0.15) * js::sqrt(1. - t * t)
    };
    // The frame.
    let out = js::max(0., js::min(0.4, js::min(e.apron[0], e.apron[1]) - 0.1));
    let tip = front - js::max(0., js::min(0.45, e.apron[2] - 0.3));
    for side in [-1., 1.] {
        block(Mat::PAINT, side * (line - 0.04), (TOP + 0.02) / 2., front + 0.28, 0.42, TOP + 0.02, 0.56, METAL);
        for h in [1.25, 2.5] {
            block(Mat::PAINT, side * (line - 0.04), h, front - 0.002, 0.42, 0.016, 0.01, 0x7f8b90);
        }
    }
    let u = e.width / 2. + out;
    block(Mat::PAINT, 0., TOP + 0.21, (tip + from) / 2., 2. * u, 0.42, from - tip, METAL);
    // The curve in equal turns, so that its steep end stays smooth.
    let n = 12.;
    let at = |i: f64| {
        let v = from + long * js::sin(PI / 2. * i / n);
        [v, roof(v)]
    };
    for i in js::range(0., n) {
        let ([v, h], [w, k]) = (at(i), at(i + 1.));
        both(b, TINTED, [point(-line, h, v), point(line, h, v), point(line, k, w), point(-line, k, w)], PANE);
        for side in [-1., 1.] {
            let x = side * line;
            both(b, TINTED, [point(x, LOW, v), point(x, h, v), point(x, k, w), point(x, LOW, w)], PANE);
            b.rod(Mat::PAINT, point(x, h, v), point(x, k, w), 0.09, METAL, 0.);
        }
        for q in [-line / 3., line / 3.] {
            b.rod(Mat::PAINT, point(q, h, v), point(q, k, w), 0.025, RIB, 0.);
        }
        if i > 0. && i % 2. == 0. {
            b.rod(Mat::PAINT, point(-line, h, v), point(line, h, v), 0.04, RIB, 0.);
        }
    }
    // An arch stands behind the glass of each side.
    let (mid, half) = (from + long * 0.42, long * 0.34);
    let bend = |i: f64| {
        let t = PI * i / 10.;
        [mid - half * js::cos(t), LOW + 1.35 * js::sin(t)]
    };
    for side in [-1., 1.] {
        let x = side * (line - 0.05);
        for i in js::range(0., 10.) {
            let ([v, h], [w, k]) = (bend(i), bend(i + 1.));
            b.rod(Mat::PAINT, point(x, h, v), point(x, k, w), 0.06, METAL, 0.);
        }
    }
    let v = front + 0.8;
    let wide = e.width * 0.62;
    for k in [-1., 1.] {
        b.rod(Mat::STEEL, point(k * wide * 0.4, 2.55, v), point(k * wide * 0.4, roof(v), v), 0.012, 0xc9ced0, 0.);
    }
    // The posts of stone come from `front_parts` in suin_exit.rs.
    name_board(b, e, s, [2.4, v], wide);
}
/// Migeum: a half round tunnel. A broad black hoop stands on the pavement,
/// close black ribs carry milky glass, a window like a wheel closes the far end
/// (29428, 42202, 42208, 42213, 42215).
fn tunnel(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 1.03;
    const RISE: f64 = 1.6;
    const PARTS: f64 = 16.;
    const BLACK: u32 = 0x24282f;
    const PANE: u32 = 0xc3d6cc;
    let point = s.point;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let end = back - 0.11;
    let arch = |i: f64, out: f64| {
        let t = PI * i / PARTS;
        [-(line + out) * js::cos(t), LOW + (RISE + out) * js::sin(t)]
    };
    low_walls(e, s, 0xb9b6ae);
    // The hoop, down to the ground on both sides.
    let (near, far) = (front - js::min(0.12, e.apron[2]), front + 0.3);
    let thick = js::min(0.3, 0.13 + js::min(e.apron[0], e.apron[1]));
    let hoop = |v: f64, [p, q, r, t]: [[f64; 2]; 4]| [p, q, r, t].map(|[u, h]| [u, h, v]);
    for i in js::range(0., PARTS) {
        let cut = [arch(i, -0.04), arch(i, thick), arch(i + 1., thick), arch(i + 1., -0.04)];
        prism(b, s, Mat::PAINT, hoop(near, cut), hoop(far, cut), BLACK);
    }
    for side in [-1., 1.] {
        let (p, q) = (side * (line - 0.04), side * (line + thick));
        let cut = [[p, 0.], [q, 0.], [q, LOW], [p, LOW]];
        prism(b, s, Mat::PAINT, hoop(near, cut), hoop(far, cut), BLACK);
    }
    // Glass and ribs.
    let rows = js::max(4., js::round((end - far) / 0.48));
    let step = (end - far) / rows;
    for i in js::range(0., PARTS) {
        let ([u, h], [w, k]) = (arch(i, 0.), arch(i + 1., 0.));
        both(b, TINTED, [point(u, h, far), point(u, h, end), point(w, k, end), point(w, k, far)], PANE);
        for j in js::range_to(1., rows) {
            let v = far + step * j;
            b.rod(Mat::PAINT, point(u, h, v), point(w, k, v), if j == rows { 0.05 } else { 0.026 }, BLACK, 0.);
        }
    }
    for i in [4., 8., 12.] {
        let [u, h] = arch(i, -0.02);
        b.rod(Mat::PAINT, point(u, h, far), point(u, h, end), if i == 8. { 0.045 } else { 0.025 }, BLACK, 0.);
    }
    // The wheel at the far end.
    let hub = point(0., LOW, end);
    let part = |i: f64, k: f64| {
        let [u, h] = arch(i, 0.);
        point(u * k, LOW + (h - LOW) * k, end)
    };
    for i in js::range(0., PARTS) {
        both(b, TINTED, [hub, part(i, 1.), part(i + 1., 1.), hub], PANE);
        b.rod(Mat::PAINT, part(i, 0.35), part(i + 1., 0.35), 0.022, BLACK, 0.);
        if i > 0. && i % 2. == 0. {
            b.rod(Mat::PAINT, hub, part(i, 1.), 0.025, BLACK, 0.);
        }
    }
    b.rod(Mat::PAINT, part(0., 1.), part(PARTS, 1.), 0.045, BLACK, 0.);
}
/// Giheung: panes on dark arms rise over the steps and past both sides. Behind
/// them a glass roof falls with the stairs on round pale posts (29501, 31340,
/// 46639, exit 2 in 26285 and 28810).
fn raised_glass(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 1.03;
    const PALE: u32 = 0xc3c8ca;
    const DARK: u32 = 0x5d6568;
    const PANE: u32 = 0x9cc4b8;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    stone_posts(b, e, s);
    low_walls(e, s, 0xc4bfb6);
    let out = js::max(0., js::min(0.5, js::min(e.apron[0], e.apron[1]) - 0.1));
    let tip = front - js::max(0., js::min(1.2, e.apron[2] - 0.3));
    let start = front + 0.3;
    let roof = |v: f64| if v < start { 3.0 + 0.3 * (start - v) } else { 3.0 - 0.95 * (v - start) / (back - start) };
    // The panes of the front, held above their arms.
    let u = e.width / 2. + out;
    for i in js::range(0., 3.) {
        let (p, q) = (-u + 2. * u * i / 3. + 0.012, -u + 2. * u * (i + 1.) / 3. - 0.012);
        both(b, TINTED, [point(p, roof(tip) + 0.12, tip), point(q, roof(tip) + 0.12, tip), point(q, roof(start) + 0.12, start), point(p, roof(start) + 0.12, start)], PANE);
    }
    for i in js::range(0., 4.) {
        let q = (u - 0.25) * (2. * i / 3. - 1.);
        b.rod(Mat::PAINT, point(q, roof(tip + 0.15) + 0.03, tip + 0.15), point(q, roof(start), start), 0.035, DARK, 0.);
    }
    // Posts, beams across and the panes between them.
    let n = js::max(3., js::round((back - start) / 1.5));
    let row = |i: f64| js::min(back - 0.1, start + (back - start) * i / n);
    for i in js::range_to(0., n) {
        let (v, h) = (row(i), roof(row(i)));
        for side in [-1., 1.] {
            b.rod(Mat::PAINT, point(side * line, LOW, v), point(side * line, h - 0.1, v), if i == 0. { 0.11 } else { 0.075 }, PALE, 0.);
        }
        block(Mat::PAINT, 0., h - 0.1, v, 2. * line + 0.16, 0.16, 0.08, PALE);
        if i == n {
            continue;
        }
        let (w, k) = (row(i + 1.), roof(row(i + 1.)));
        both(b, TINTED, [point(-line, h, v), point(line, h, v), point(line, k, w), point(-line, k, w)], PANE);
        for side in [-1., 1.] {
            let x = side * line;
            both(b, TINTED, [point(x, LOW, v), point(x, h, v), point(x, k, w), point(x, LOW, w)], PANE);
        }
    }
    name_board(b, e, s, [roof(start) - 0.12, start - 0.16], js::min(2.6, 1.8 * line));
}
