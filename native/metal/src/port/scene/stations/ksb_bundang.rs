//! The Suin-Bundang Line from Gaepo-dong to Seohyeon: what stands in the ticket
//! halls, and four exits of Gaepo-dong and Daemosan. The walls of k1n_survey.rs
//! say where there is room. Colours and kinds of things are read off the
//! photographs named at each piece. Where a piece stands and how large it is
//! are estimates. The words and pictures are our own.
use super::exit_form::{Site, TINTED, stone_posts};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::{photo_booth, salt_bin};
use super::line2_halls::Upper;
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
        "K219" => gaepo,
        "K220" => daemosan,
        "K223" => gachon,
        "K224" => taepyeong,
        "K226" => yatap,
        "K227" => imae,
        "K228" => seohyeon,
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
fn gaepo(room: &mut Room) {
    // 40040, 40041.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // 40042.
    stand(room, Right, 3.2, 1.95, stories);
    // 40037.
    room.vending(Left, 13., &[0x5c6064, YELLOW]);
    // 35357.
    stand(room, End, 0., 2.1, |s| chairs(s, 4));
}
fn daemosan(room: &mut Room) {
    // 40033.
    room.adjuster(Left, -1.65);
    // 40029, 40032.
    room.vending(Left, 13., &[0x9a9d9f, 0x9a9d9f]);
    // 40031.
    stand(room, Left, 15.6, 1.95, stories);
    // Two telephones, on a pillar in 40028.
    stand(room, End, 0., 1.1, phones);
}
fn gachon(room: &mut Room) {
    // 40024, 40020.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // The yellow case stands left of the posters (40022).
    room.vending(Left, 12.6, &[YELLOW]);
    stand(room, Left, 14.6, 1.95, stories);
    // One telephone in a steel recess (40023).
    stand(room, End, 0., 0.7, |s| {
        s.block(Mat::STEEL, [0., 1.36, 0.], [0.6, 0.96, 0.05], 0xaeb3b5);
        s.phone(0., 0x4a4d50);
    });
}
fn taepyeong(room: &mut Room) {
    // 40016, 40015.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // 40012.
    stand(room, Right, 3.2, 1.95, stories);
    // 40013.
    room.vending(Left, 13.4, &[YELLOW, YELLOW, 0x9a9d9f]);
    // 40009.
    stand(room, Left, 16.4, 1.5, photo_booth);
    // The shop in grey boards (35350).
    stand(room, End, 0., 2.4, |s| s.shop(2.4, "#3d4146", "편의점", 0x5d6166));
    // Two telephones and the yellow box for salt side by side (40010).
    stand(room, End, 2., 1.1, phones);
    stand(room, End, 3.4, 1.2, salt_bin);
    // 54032.
    stand(room, End, -2., 0.9, blue_plan);
}
fn yatap(room: &mut Room) {
    // The sides are teal on the one machine, yellow on the other (40004, 40001).
    stand(room, Left, -1.65, 0.86, |s| {
        s.adjuster();
        cheeks(s, 0.5, 0x3f9c86);
    });
    stand(room, Right, 1.2, 0.86, |s| {
        refund(s);
        cheeks(s, 0.56, 0xe0a92c);
    });
    // 39997.
    stand(room, Left, 12.7, 2.3, white_lockers);
    // A machine for drinks and the booth beside it (40003).
    stand(room, Left, 15., 1.5, photo_booth);
    room.vending(Left, 16.6, &[0xb4b7b9]);
    // 35349.
    stand(room, End, 0., 2.6, |s| s.shop(2.6, "#1d1f22", "편의점", 0x2a2d31));
    // 39998.
    stand(room, End, 2.4, 1.1, phones);
    // 32715.
    stand(room, End, -2.4, 0.9, |s| s.timetable("#dfeee4"));
}
fn imae(room: &mut Room) {
    // 39110, 39109.
    room.adjuster(Left, -1.65);
    stand(room, Right, 1.2, 0.84, refund);
    // 39111.
    stand(room, Right, 3.2, 1.6, twin_board);
    // 6054, 46746.
    stand(room, End, 0., 2.9, bright_wall);
    // 35177, 46745: there they lean on pillars.
    stand(room, Left, 13., 1.7, |s| s.bench(1.6));
}
fn seohyeon(room: &mut Room) {
    // 39992.
    room.adjuster(Left, -1.65);
    // 39989, 39991, and the lit case beside them.
    stand(room, Left, 12.8, 2.3, white_lockers);
    stand(room, Left, 14.5, 0.9, |s| s.timetable("#eef3f6"));
    // 39992, 39996.
    stand(room, Right, 2.7, 1.1, painting);
    // 39990.
    stand(room, End, 1.4, 1.1, phones);
    // 39993.
    stand(room, End, 0., 2.9, bright_wall);
}

fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
fn refund(s: &Spot) {
    s.cabinet(0x9a9d9f, "#24509a", "보증금 환급기");
}
/// Coloured sheets on both sides of a machine `deep` metres deep.
fn cheeks(s: &Spot, deep: f64, color: u32) {
    for u in [-0.394, 0.394] {
        s.block(Mat::PAINT, [u, 0.96, 0.05], [0.008, 1.5, deep - 0.1], color);
    }
}
fn phones(s: &Spot) {
    for u in [-0.27, 0.27] {
        s.phone(u, 0xb9bfc2);
    }
}
/// Five posters in steel under a dark head (40012, 40022, 40042).
fn stories(s: &Spot) {
    let key = print(s.b, "Bundang stories", 1024., 480., 1.05, |p| {
        rect(p, "#b9bdbf", 0., 0., 1024., 480.);
        rect(p, "#454b52", 0., 0., 1024., 84.);
        write(p, "철도 이야기", 850., 44., 44., 300., "#fff", 700);
        for i in 0..5 {
            let x = 14. + f64::from(i) * 201.;
            rect(p, ["#dfe8ef", "#2f5f9f", "#f0eee6", "#3f97b4", "#4a4f9a"][i as usize], x, 98., 192., 370.);
            rect(p, "#f5f6f5", x + 18., 236., 156., 150.);
            for j in 0..5 {
                rect(p, "#7d868c", x + 30., 252. + f64::from(j) * 25., 128. - f64::from((i * 2 + j) % 3) * 24., 8.);
            }
            rect(p, "#e2b43c", x + 24., 124., 110. + f64::from(i % 3) * 16., 28.);
            rect(p, "#c9d3da", x + 24., 168., 90., 12.);
        }
    });
    s.block(Mat::STEEL, [0., 1.52, 0.], [1.86, 0.92, 0.06], 0xaeb3b5);
    s.face(key, [0., 1.52, 0.066], [1.8, 0.844]);
}
/// Shells of reddish wood on one beam.
fn chairs(s: &Spot, count: u32) {
    let long = f64::from(count) * 0.5;
    s.block(Mat::STEEL, [0., 0.32, 0.32], [long - 0.04, 0.06, 0.06], 0x6f7578);
    for k in [-1., 1.] {
        s.block(Mat::STEEL, [k * (long / 2. - 0.25), 0.16, 0.2], [0.06, 0.32, 0.3], 0x6f7578);
    }
    for i in 0..count {
        let u = (f64::from(i) + 0.5) * 0.5 - long / 2.;
        s.block(Mat::PAINT, [u, 0.42, 0.14], [0.44, 0.04, 0.42], 0xa9502c);
        s.block(Mat::PAINT, [u, 0.66, 0.1], [0.42, 0.44, 0.04], 0xb0552f);
    }
}
/// White doors of several heights with dark slots, the screen in a grey column
/// between them.
fn white_lockers(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.98, 0.], [2.2, 1.96, 0.56], 0x7c8084);
    s.block(Mat::RUBBER, [-0.3, 1.42, 0.56], [0.3, 0.36, 0.008], 0x1a1d20);
    s.block(Mat::LIGHT, [-0.3, 1.43, 0.568], [0.24, 0.26, 0.004], 0xcfdde2);
    s.block(Mat::RUBBER, [-0.3, 1.02, 0.56], [0.18, 0.1, 0.008], 0x24282b);
    for (col, u) in [-0.78, 0.18, 0.56, 0.9].into_iter().enumerate() {
        let wide = [0.58, 0.36, 0.36, 0.28][col];
        let rows: &[f64] = if col == 3 { &[0.9, 0.5, 0.5] } else { &[0.58, 0.34, 0.33, 0.33, 0.32] };
        let mut h = 0.04;
        for high in rows {
            s.block(Mat::PAINT, [u, h + high / 2., 0.56], [wide - 0.02, high - 0.02, 0.014], 0xe4e6e5);
            s.block(Mat::RUBBER, [u + wide * 0.3, h + high / 2., 0.574], [0.035, high * 0.6, 0.004], 0x24282b);
            h += high;
        }
    }
}
/// Two grey boards in blue frames on a curved steel foot.
fn twin_board(s: &Spot) {
    let key = print(s.b, "Imae twin board", 700., 820., 1., |p| {
        rect(p, "#2860ae", 0., 0., 700., 820.);
        for (i, x) in [22., 361.].into_iter().enumerate() {
            rect(p, "#5a6066", x, 96., 317., 620.);
            write(p, "안내 말씀", x + 158., 50., 44., 280., "#fff", 700);
            rect(p, ["#f2f4f3", "#f0d9cf"][i], x + 60., 180., 190., 270.);
            for j in 0..6 {
                rect(p, "#7d868c", x + 78., 216. + f64::from(j) * 34., 150. - f64::from(j % 3) * 28., 9.);
            }
        }
    });
    s.block(Mat::STEEL, [0., 0.03, 0.04], [1.5, 0.06, 0.62], 0xb9bec0);
    s.block(Mat::STEEL, [0., 0.09, 0.14], [1.46, 0.08, 0.36], 0xb9bec0);
    s.block(Mat::PAINT, [0., 1.02, 0.26], [1.5, 1.78, 0.07], 0x2860ae);
    s.face(key, [0., 1.02, 0.336], [1.48, 1.734]);
}
/// A wide lit advertisement in a thin frame.
fn bright_wall(s: &Spot) {
    let key = print(s.b, "Bundang bright wall", 1024., 512., 1.2, |p| {
        rect(p, "#f4f7f8", 0., 0., 1024., 512.);
        for i in 0..14 {
            let t = f64::from(i);
            let color = ["#2f6fb0", "#e0a92c", "#4f9a6a", "#30353a"][i as usize % 4];
            rect(p, color, 40. + t * 34., 150. - t * 7., 18., 26.);
            rect(p, color, 960. - t * 34., 400. - t * 5., 18., 26.);
        }
        write(p, "광고 자리", 660., 236., 64., 420., "#30353a", 700);
        write(p, "문의는 고객지원실로", 660., 306., 32., 420., "#6a7278", 700);
    });
    s.block(Mat::PAINT, [0., 1.45, 0.], [2.84, 1.46, 0.1], 0x9da3a6);
    s.face(key, [0., 1.45, 0.106], [2.76, 1.38]);
}
/// Ink on white paper in a dark frame.
fn painting(s: &Spot) {
    let key = print(s.b, "Seohyeon ink painting", 512., 400., 0.95, |p| {
        rect(p, "#eceae2", 0., 0., 512., 400.);
        for i in 0..18 {
            let t = f64::from(i);
            let color = ["#4a4d50", "#7d8486", "#a9b0ae", "#6f8a72"][i as usize % 4];
            rect(p, color, 90. + t * 17., 250. - t * 6. - f64::from(i * 7 % 5) * 14., 34. - f64::from(i % 3) * 8., 12. + f64::from(i * 5 % 4) * 14.);
        }
        rect(p, "#b5483a", 420., 330., 16., 16.);
    });
    s.block(Mat::PAINT, [0., 1.6, 0.], [1., 0.8, 0.04], 0x2b2826);
    s.face(key, [0., 1.6, 0.046], [0.9, 0.703]);
}
/// White lines on blue under a dark head (54032).
fn blue_plan(s: &Spot) {
    let key = print(s.b, "Taepyeong blue plan", 640., 560., 1., |p| {
        rect(p, "#2c4d95", 0., 0., 640., 560.);
        rect(p, "#3c4046", 0., 0., 640., 130.);
        write(p, "종합안내판", 170., 66., 52., 300., "#fff", 700);
        for i in 0..5 {
            let y = 200. + f64::from(i) * 66.;
            rect(p, "#dfe6ee", 130. + f64::from(i % 2) * 40., y, 400. - f64::from(i % 3) * 70., 5.);
            rect(p, "#dfe6ee", 170. + f64::from(i) * 80., 200., 5., 270.);
            rect(p, "#e2b43c", 160. + f64::from(i) * 80., y - 8., 20., 20.);
            rect(p, "#dfe6ee", 30., y, 60., 8.);
        }
    });
    s.block(Mat::STEEL, [0., 1.5, 0.], [0.84, 0.74, 0.04], 0xc3c8ca);
    s.face(key, [0., 1.5, 0.046], [0.8, 0.7]);
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && matches!((e.station, e.exit), ("개포동", "5" | "8") | ("대모산입구", "2" | "6"))
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    if e.station == "개포동" { fan_windows(b, e, s) } else { flared(b, e, s) }
}
/// Tiles and stone on the walls of the stairs.
pub fn lining(e: &Entrance) -> Option<u32> {
    Some(match (e.station, e.exit) {
        // White tiles (20792, 32727; 32723).
        ("대모산입구", "2" | "6") => 0xdfded8,
        ("가천대", "4") => 0xe2e3e2,
        // Pale granite (32719), red brick (1156, 3697).
        ("태평", "1") => 0xcdccc8,
        ("태평", "6") => 0x9a5a48,
        // Blue tiles with cream ones (1148).
        ("모란", "1") => 0xa9b8c4,
        // 32714
        ("야탑", "1") => 0xd6d2c6,
        _ => return None,
    })
}
/// Gaepo-dong: a broad flat hood whose roof sweeps down to the low arch of the
/// side walls. A window like an open fan fills each arch (28461, 20793).
fn fan_windows(b: &Batch, e: &Entrance, s: &Site) {
    const FOOT: f64 = 1.03;
    const RISE: f64 = 1.5;
    const TOP: f64 = 3.1;
    const STONE: u32 = 0xc3bfb6;
    const METAL: u32 = 0x8e8f8e;
    const PARTS: f64 = 14.;
    const HALF_WALL: f64 = 0.09;
    let point = s.point;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let start = front + 0.6;
    let (mid, half) = ((start + back) / 2., (back - start) / 2.);
    // The arch, `k` times its size about the middle of its foot.
    let arch = |i: f64, k: f64| {
        let t = PI * i / PARTS;
        [FOOT + RISE * k * js::sin(t), mid - half * k * js::cos(t)]
    };
    let over = |v: f64| {
        let t = (v - mid) / half;
        FOOT + RISE * js::sqrt(js::max(0., 1. - t * t))
    };
    // Where the roof comes down on the arch.
    let meet = mid + 0.3 * half;
    let roof = |v: f64| {
        if v >= meet {
            return over(v) + 0.1;
        }
        let k = 1. - (v - front) / (meet - front);
        let low = over(meet) + 0.1;
        low + (TOP - low) * k * k
    };
    stone_posts(b, e, s);
    let pane = 0x7f9da0;
    for side in [-1., 1.] {
        let x = side * line;
        for i in js::range(0., PARTS) {
            let ring = |u: f64| {
                let [a, z, c, d] = [arch(i, 0.84), arch(i, 1.), arch(i + 1., 1.), arch(i + 1., 0.84)];
                [a, z, c, d].map(|[h, v]| [u, h, v])
            };
            prism(b, s, Mat::BASE, ring(x - HALF_WALL), ring(x + HALF_WALL), STONE);
            let at = |i: f64, k: f64| {
                let [h, v] = arch(i, k);
                point(x, h, v)
            };
            both(b, TINTED, [at(i, 0.2), at(i, 0.84), at(i + 1., 0.84), at(i + 1., 0.2)], pane);
            b.rod(Mat::PAINT, at(i, 0.56), at(i + 1., 0.56), 0.022, STONE, 0.);
            let hub = |u: f64| [[u, FOOT, mid], [u, arch(i, 0.2)[0], arch(i, 0.2)[1]], [u, arch(i + 1., 0.2)[0], arch(i + 1., 0.2)[1]], [u, FOOT, mid]];
            prism(b, s, Mat::BASE, hub(x - 0.05), hub(x + 0.05), STONE);
            if i > 0. && i % 2. == 0. {
                b.rod(Mat::PAINT, at(i, 0.2), at(i, 0.84), 0.028, STONE, 0.);
            }
        }
        // Panes between the arch and the roof.
        let n = 6.;
        let step = (meet - front - 0.2) / n;
        let low = |v: f64| if v <= start { FOOT } else { over(v) };
        for i in js::range(0., n) {
            let (v, w) = (front + 0.2 + step * i, front + 0.2 + step * (i + 1.));
            both(b, TINTED, [point(x, low(v), v), point(x, roof(v), v), point(x, roof(w), w), point(x, low(w), w)], pane);
            b.rod(Mat::PAINT, point(x, low(v), v), point(x, roof(v), v), if i == 0. { 0.08 } else { 0.03 }, METAL, 0.);
        }
    }
    // The roof, dark from below.
    let u = e.width / 2. + 0.06;
    let n = 14.;
    for i in js::range(0., n) {
        let (v, w) = (front + e.length * i / n, front + e.length * (i + 1.) / n);
        let cut = |v: f64| [[-u, roof(v), v], [u, roof(v), v], [u, roof(v) + 0.1, v], [-u, roof(v) + 0.1, v]];
        prism(b, s, Mat::PAINT, cut(v), cut(w), METAL);
        let sky = |u: f64, v: f64| point(u, roof(v) - 0.006, v);
        both(b, Mat::PAINT, [sky(-line, v), sky(line, v), sky(line, w), sky(-line, w)], 0x5c5758);
    }
    let tip = front - js::max(0.2, js::min(1.2, e.apron[2] - 0.3));
    (s.block)(Mat::PAINT, 0., TOP + 0.05, (tip + front) / 2., 2. * u + 0.2, 0.16, front - tip, METAL);
    (s.block)(Mat::PAINT, 0., TOP - 0.036, (tip + front) / 2., 2. * u, 0.012, front - tip - 0.1, 0x5c5758);
    b.rod(Mat::PAINT, point(-u - 0.1, TOP + 0.06, tip), point(u + 0.1, TOP + 0.06, tip), 0.12, METAL, 0.);
}
/// Daemosan: a tall plain fascia that leans out over the mouth and widens as it
/// rises, on posts that lean with it, dark boards behind it (20791, 30464).
fn flared(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 2.45;
    const HIGH: f64 = 3.4;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let from = front + 0.3;
    let (long, mid) = (back - from, (from + back) / 2.);
    let metal = if e.exit == "2" { e.tint } else { 0x9c998e };
    stone_posts(b, e, s);
    let lean = js::min(0.35, e.apron[2]);
    // Half the width and the place of the outer face by height.
    let edge = |h: f64| {
        let t = (h - 1.4) / (HIGH - 1.4);
        [line - 0.06 + 0.3 * t, front + 0.22 - lean * t]
    };
    let ring = |h: f64| {
        let [u, v] = edge(h);
        [[-u, h, v], [u, h, v], [u, h, from + 0.16], [-u, h, from + 0.16]]
    };
    prism(b, s, Mat::PAINT, ring(LOW), ring(HIGH), metal);
    for side in [-1., 1.] {
        let foot = |h: f64| {
            let [u, v] = edge(h);
            let (p, q) = (side * u, side * (u - 0.2));
            [[p, h, v], [q, h, v], [q, h, from + 0.16], [p, h, from + 0.16]]
        };
        prism(b, s, Mat::PAINT, foot(1.4), foot(LOW), metal);
        let x = side * line;
        let n = js::max(3., js::round(long / 0.8));
        for i in js::range(0., n) {
            let (v, w) = (from + long * i / n, from + long * (i + 1.) / n);
            both(b, TINTED, [point(x, 1.03, v), point(x, LOW, v), point(x, LOW, w), point(x, 1.03, w)], 0x9fb5b8);
            block(Mat::PAINT, x, (1.03 + LOW) / 2., w - 0.03, 0.09, LOW - 1.03, 0.06, metal);
        }
    }
    block(Mat::PAINT, 0., LOW + 0.14, mid, e.width, 0.28, long, metal);
    block(Mat::PAINT, 0., LOW - 0.008, mid, 2. * line - 0.1, 0.012, long, 0x4b4947);
    for i in js::range(0., 3.) {
        block(Mat::LAMP, 0., LOW - 0.02, from + long * (i + 0.5) / 3., 0.24, 0.02, 0.24, 0xf4f1e6);
    }
}
