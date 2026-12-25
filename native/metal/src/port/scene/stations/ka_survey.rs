//! What still differed from the photographs at the Airport Railroad stations
//! from Seoul to Geomam: machines, shops and boards along the walls of the
//! ticket halls, name plates bent round the poles of Gyeyang and Geomam, what
//! stands before the windows of Gyeyang, and the flat black roofs over exits
//! 3 to 5 of Magongnaru. Colours and kinds of things are read off the
//! photographs named at each piece. Where a piece stands and how large it is
//! are estimates. The words and pictures are our own.
use super::canopies::vendors;
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k9_survey::stand;
use super::line2_halls::Upper;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ke"
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "A01" => seoul,
        "A02" => gongdeok,
        "A03" => hongik,
        "A04" => digital_media_city,
        "A042" => magongnaru,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    if id == "A042" {
        // The wall of blue tiles (own_halls.rs).
        room.reserve(Right, [4.5, 60.]);
        // A black crate for rubbish at the foot of a column (27507, 43713, 43725).
        let gate = upper.hall.gate;
        if let Some(&[d, x, r, _]) = upper.posts.iter().filter(|p| p[0] > gate + 1.).min_by(|p, q| p[0].total_cmp(&q[0])) {
            crate_bin(b, [d + r + 0.5, x], upper.hall.y);
        }
    } else {
        // Machines, maps and lit pictures (arex_city_sites.rs).
        room.reserve(Left, [12.05, 16.95]);
        room.reserve(Right, [16.25, 16.95]);
    }
    build(&mut room);
}
/// A shop in the wall: its board, what it sells and the frame.
fn shop(room: &mut Room, face: Face, near: f64, wide: f64, board: &str, text: &str, frame: u32) {
    if let Some(s) = room.slot(face, near, wide) {
        s.shop(wide, board, text, frame);
    }
}
fn seoul(room: &mut Room) {
    // 18628, 47398.
    stand(room, End, 0., 3.3, passport_control);
    // 47397.
    stand(room, Right, 2.7, 2.4, check_in);
}
fn gongdeok(room: &mut Room) {
    // 24301, 24305.
    stand(room, End, 0., 3.2, wide_screen);
    // 24304.
    shop(room, Right, 2.7, 3., "#2a6fae", "편의점", 0x9da3a6);
}
fn hongik(room: &mut Room) {
    // 36551.
    stand(room, Left, -1.65, 0.9, orange_adjuster);
    // 53895.
    stand(room, Left, 1.6, 0.8, |s| s.touch_plan());
    // 36554, 36553.
    stand(room, End, 0.7, 2.6, exchange_booth);
    stand(room, End, -1.7, 0.92, tourist_screen);
    // 31205, 36551.
    shop(room, Right, 2.7, 3., "#3f8a57", "편의점", 0x9da3a6);
}
fn digital_media_city(room: &mut Room) {
    // 41547, 43074.
    stand(room, End, 0., 2.6, tall_picture);
    // 43077.
    shop(room, Right, 2.7, 2.6, "#26211e", "도넛 · 커피", 0x3a3532);
}
fn magongnaru(room: &mut Room) {
    // 43714.
    stand(room, Left, -1.65, 0.86, dark_adjuster);
    // 39345.
    stand(room, Left, 1.6, 0.8, |s| s.cabinet(0x9a9ea1, "#d9a441", "환전 Money Exchange"));
    // 39344.
    room.vending(Left, 13.2, &[0x22272d, 0x1d6b3c]);
    // 39346.
    stand(room, Left, 16.2, 2.2, dark_portal);
    // 35223, 43723.
    stand(room, End, 0., 2.7, waiting_seats);
    // 43720.
    stand(room, Right, 2.6, 3., help_desk);
}

/// Glass doors between frosted panes below a blue board (18628, 47398).
fn passport_control(s: &Spot) {
    let title = print(s.b, "Airport line passport control", 1024., 124., 1.08, |p| {
        rect(p, "#3f97dc", 0., 0., 1024., 124.);
        rect(p, "#eef6fb", 120., 26., 72., 72.);
        rect(p, "#3f97dc", 140., 38., 32., 48.);
        write(p, "출 국 심 사", 430., 64., 78., 420., "#fff", 700);
        write(p, "Immigration", 810., 66., 50., 300., "#fff", 500);
    });
    s.block(Mat::LIGHT, [0., 1.12, 0.01], [3.1, 2.2, 0.01], 0xe9ecea);
    s.block(Mat::PAINT, [0., 2.41, 0.], [3.3, 0.42, 0.3], 0x3f97dc);
    s.face(title, [0., 2.41, 0.306], [3.24, 0.39]);
    for u in [-1.6, -0.72, 0.72, 1.6] {
        s.block(Mat::STEEL, [u, 1.1, 0.16], [0.08, 2.2, 0.08], 0xb9bdbf);
    }
    for k in [-1., 1.] {
        s.block(Mat::PAINT, [k * 1.16, 0.95, 0.18], [0.8, 1.7, 0.02], 0xc9d9d2);
        s.block(Mat::GLASS, [k * 1.16, 1.98, 0.18], [0.8, 0.36, 0.012], 0xdfeaec);
        // The sliding leaves.
        s.block(Mat::GLASS, [k * 0.35, 1.1, 0.13], [0.66, 2.14, 0.012], 0xdfeaec);
        s.block(Mat::STEEL, [k * 0.06, 1.05, 0.142], [0.03, 0.5, 0.03], 0xb4b9bb);
        s.block(Mat::PAINT, [k * 0.35, 1.2, 0.143], [0.6, 0.1, 0.004], 0x3f6fae);
    }
    s.block(Mat::STEEL, [0., 0.02, 0.1], [3.28, 0.04, 0.16], 0xa9adaf);
}
/// A pale counter with a screen over it (47397).
fn check_in(s: &Spot) {
    let title = print(s.b, "Airport line check-in", 1024., 208., 1.08, |p| {
        rect(p, "#34306e", 0., 0., 1024., 208.);
        rect(p, "#c0326f", 720., 0., 304., 208.);
        write(p, "탑승수속", 360., 78., 88., 640., "#fff", 700);
        write(p, "Check-in", 360., 164., 48., 640., "#dfe3f2", 500);
        write(p, "2", 872., 108., 130., 200., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.35, 0.], [2.4, 2.7, 0.03], 0xe4e6e5);
    s.block(Mat::PAINT, [0., 0.5, 0.5], [1.5, 1., 0.5], 0xeceeed);
    s.block(Mat::PAINT, [0., 1.02, 0.46], [1.6, 0.05, 0.6], 0xc6cacb);
    s.block(Mat::RUBBER, [-0.4, 1.22, 0.6], [0.44, 0.32, 0.05], 0x24282b);
    s.block(Mat::RUBBER, [0., 2.32, 0.03], [2.1, 0.46, 0.08], 0x24282b);
    s.face(title, [0., 2.32, 0.116], [2.04, 0.415]);
    // The scale for the bags.
    s.block(Mat::STEEL, [0.98, 0.18, 0.4], [0.4, 0.36, 0.7], 0x8d9396);
}
/// Letters on a wall of light, longer than high (24301, 24305).
fn wide_screen(s: &Spot) {
    let key = print(s.b, "Airport line wide screen", 1024., 512., 1.12, |p| {
        for i in 0..16usize {
            rect(p, ["#5a3f9c", "#6a48ab", "#8154b8", "#a064c0"][i / 4], i as f64 * 64., 0., 65., 512.);
        }
        for i in 0..9 {
            let k = f64::from(i);
            rect(p, ["#f0b45a", "#e58bb4", "#79c4e8"][i as usize % 3], 40. + k * 108., 470. - 60. * (1. + js::sin(k * 1.7)), 84., 70. + 60. * js::sin(k * 1.7));
        }
        write(p, "공항까지 한 번에", 512., 170., 104., 940., "#fff", 700);
        write(p, "공항철도로 떠나는 여행", 512., 290., 54., 900., "#f4e8ff", 500);
    });
    lit(s, key, [3.1, 1.55], 1.55);
}
/// A second lit picture beside the ways out (41547, 43074).
fn tall_picture(s: &Spot) {
    let key = print(s.b, "Airport line lit picture", 800., 680., 1.12, |p| {
        rect(p, "#e9d9c7", 0., 0., 800., 680.);
        rect(p, "#c86a5a", 0., 500., 800., 180.);
        p.set_fill_style(css("#f6efe4"));
        p.begin_path();
        p.arc(560., 280., 150., 0., PI * 2.);
        p.fill();
        write(p, "오늘도 좋은 하루", 330., 150., 66., 560., "#54302a", 700);
        write(p, "광고 문의", 400., 596., 72., 600., "#fff", 700);
    });
    lit(s, key, [2.5, 2.125], 1.4);
}
fn lit(s: &Spot, key: Mat, [wide, high]: [f64; 2], h: f64) {
    s.block(Mat::PAINT, [0., h, 0.], [wide + 0.1, high + 0.1, 0.12], 0x2a2d30);
    s.face(key, [0., h, 0.126], [wide, high]);
}
/// A steel machine below an orange head (36551).
fn orange_adjuster(s: &Spot) {
    let key = print(s.b, "Airport line orange adjuster", 400., 860., 1., |p| {
        rect(p, "#b5b3ae", 0., 0., 400., 860.);
        rect(p, "#e8772e", 0., 0., 400., 110.);
        write(p, "승차권 정산기", 200., 36., 38., 380., "#fff", 700);
        write(p, "교통카드 충전기", 200., 82., 38., 380., "#fff", 700);
        rect(p, "#6b6c6b", 46., 134., 308., 440.);
        rect(p, "#dfe7ea", 70., 150., 260., 70.);
        rect(p, "#4f83b8", 70., 172., 260., 26.);
        rect(p, "#24282b", 62., 250., 160., 130.);
        rect(p, "#7da6c4", 74., 262., 136., 98.);
        rect(p, "#e9ecea", 240., 250., 96., 70.);
        rect(p, "#e8b630", 240., 334., 96., 40.);
        rect(p, "#e8b630", 80., 420., 78., 110.);
        rect(p, "#24282b", 172., 420., 70., 76.);
        rect(p, "#e8b630", 180., 428., 54., 26.);
        rect(p, "#8b8f90", 256., 420., 80., 120.);
        rect(p, "#8e8c87", 0., 610., 400., 4.);
        rect(p, "#77766f", 318., 640., 12., 90.);
    });
    s.block(Mat::STEEL, [0., 0.97, 0.], [0.88, 1.94, 0.56], 0xb5b3ae);
    s.face(key, [0., 0.97, 0.566], [0.86, 1.85]);
}
/// Dark all over with a violet head (43714).
fn dark_adjuster(s: &Spot) {
    let key = print(s.b, "Airport line dark adjuster", 400., 860., 1., |p| {
        rect(p, "#55504e", 0., 0., 400., 860.);
        rect(p, "#4a3fa0", 40., 18., 320., 78.);
        write(p, "교통카드 정산 · 충전", 200., 58., 32., 300., "#fff", 700);
        rect(p, "#2a2827", 50., 120., 300., 330.);
        rect(p, "#e4e8e9", 146., 140., 108., 60.);
        rect(p, "#b43a30", 164., 156., 72., 28.);
        rect(p, "#8fb2c8", 76., 226., 150., 110.);
        rect(p, "#d8b04a", 250., 240., 74., 44.);
        rect(p, "#16181a", 76., 370., 248., 46.);
        rect(p, "#3c3937", 30., 480., 340., 4.);
    });
    s.block(Mat::PAINT, [0., 0.97, 0.], [0.84, 1.94, 0.56], 0x55504e);
    s.face(key, [0., 0.97, 0.566], [0.82, 1.76]);
}
/// A screen for tourists in a navy case with a pale crest (36553).
fn tourist_screen(s: &Spot) {
    let key = print(s.b, "Airport line tourist screen", 440., 1000., 1.06, |p| {
        rect(p, "#1f2d63", 0., 0., 440., 1000.);
        rect(p, "#b9c4dc", 0., 0., 440., 120.);
        disc(p, [66., 60.], 40., "#1f2d63");
        write(p, "i", 66., 62., 58., 40., "#fff", 700);
        write(p, "관광 안내", 270., 44., 48., 300., "#1f2d63", 700);
        write(p, "Tourist Information", 270., 92., 28., 300., "#1f2d63", 500);
        rect(p, "#e6e8ea", 40., 150., 360., 610.);
        rect(p, "#2b2550", 58., 168., 324., 500.);
        rect(p, "#c77ad0", 58., 210., 324., 150.);
        for i in 0..5 {
            disc(p, [96. + f64::from(i) * 62., 440.], 20., ["#e8609a", "#6fc0e4", "#7bd08a", "#f0b84e", "#b78be0"][i as usize]);
        }
        rect(p, "#4a4484", 76., 500., 130., 70.);
        rect(p, "#4a4484", 232., 500., 130., 70.);
        rect(p, "#24282b", 70., 690., 130., 50.);
        rect(p, "#24282b", 240., 690., 130., 50.);
        write(p, "TOURIST INFORMATION", 220., 810., 30., 380., "#e9c63c", 700);
        disc(p, [220., 910.], 62., "#e9c63c");
        write(p, "i", 220., 912., 90., 60., "#1f2d63", 700);
    });
    s.block(Mat::PAINT, [0., 1., 0.], [0.9, 2., 0.42], 0x1f2d63);
    s.face(key, [0., 1., 0.426], [0.88, 2.]);
}
fn disc(p: &Pen, [x, y]: [f64; 2], r: f64, color: &str) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// A yellow booth with round ends, a black crest and a screen (36554).
fn exchange_booth(s: &Spot) {
    const YELLOW: u32 = 0xe9a21c;
    const DEEP: f64 = 0.9;
    let title = print(s.b, "Airport line exchange crest", 1024., 160., 1.08, |p| {
        rect(p, "#1c1b1a", 0., 0., 1024., 160.);
        for (i, sign) in ["€", "¥", "$", "₩"].into_iter().enumerate() {
            let x = 70. + i as f64 * 84.;
            disc(p, [x, 80.], 34., "#f4f1ea");
            write(p, sign, x, 83., 46., 50., "#1c1b1a", 700);
        }
        write(p, "무인 환전", 560., 56., 60., 380., "#fff", 700);
        write(p, "Currency Exchange", 560., 120., 38., 400., "#fff", 500);
        write(p, "24h", 900., 84., 70., 180., "#f0b83a", 700);
    });
    let film = print(s.b, "Airport line exchange film", 640., 380., 1.1, |p| {
        rect(p, "#b9d2de", 0., 0., 640., 380.);
        rect(p, "#e9dfce", 0., 250., 640., 130.);
        rect(p, "#c9824a", 60., 90., 130., 200.);
        rect(p, "#5b8f6a", 430., 60., 150., 230.);
        rect(p, "#c23a34", 0., 326., 640., 54.);
        write(p, "쉽고 빠른 환전", 320., 354., 38., 600., "#fff", 700);
    });
    let mid = DEEP / 2. + 0.02;
    for (h, high, color, grow) in [(1., 2., YELLOW, 0.), (0.05, 0.1, 0x3a3128, 0.01), (2.24, 0.44, 0x1c1b1a, 0.)] {
        s.block(Mat::PAINT, [0., h, 0.02 - grow], [2.6 - DEEP, high, DEEP + grow * 2.], color);
        for k in [-1., 1.] {
            let [d, x] = s.place(k * (1.3 - DEEP / 2.), mid);
            s.b.pole(Mat::PAINT, d, x, s.y + h, DEEP / 2. + grow, high, color);
        }
    }
    let out = DEEP + 0.02;
    s.face(title, [0., 2.24, out + 0.006], [1.68, 0.2625]);
    s.block(Mat::RUBBER, [-0.32, 1.35, out], [1.02, 0.64, 0.02], 0x1c1b1a);
    s.face(film, [-0.32, 1.35, out + 0.026], [0.96, 0.57]);
    // The machine beside the screen.
    s.block(Mat::STEEL, [0.52, 1.1, out], [0.5, 1.5, 0.02], 0xa9aaa6);
    s.block(Mat::LIGHT, [0.52, 1.42, out + 0.02], [0.36, 0.26, 0.004], 0xcfdde2);
    s.block(Mat::RUBBER, [0.52, 0.96, out + 0.02], [0.32, 0.14, 0.01], 0x24282b);
}
/// The way to the toilets in a black frame (39346).
fn dark_portal(s: &Spot) {
    let title = print(s.b, "Airport line toilets", 640., 128., 1.08, |p| {
        rect(p, "#1f2124", 0., 0., 640., 128.);
        for (x, color) in [(66., "#d8453a"), (150., "#3a83d0")] {
            disc(p, [x, 34.], 14., color);
            rect(p, color, x - 16., 52., 32., 54.);
        }
        write(p, "화장실", 340., 66., 72., 260., "#fff", 700);
        write(p, "Toilet", 546., 72., 38., 140., "#dfe3e5", 500);
    });
    let black = 0x1d1e20;
    s.block(Mat::LIGHT, [0., 1.1, 0.01], [1.3, 2.2, 0.01], 0xf1e6d2);
    // The floor and the far door of the passage.
    s.block(Mat::PAINT, [0., 0.14, 0.02], [1.3, 0.28, 0.006], 0xb9ae9c);
    s.block(Mat::PAINT, [0.18, 1.02, 0.02], [0.44, 1.5, 0.006], 0xd2c6b2);
    for k in [-1., 1.] {
        s.block(Mat::PAINT, [k * 0.87, 1.25, 0.], [0.44, 2.5, 0.3], black);
        s.block(Mat::STEEL, [k * 0.64, 1.1, 0.02], [0.02, 2.2, 0.29], 0x8d9193);
    }
    s.block(Mat::PAINT, [0., 2.35, 0.], [1.3, 0.3, 0.3], black);
    s.block(Mat::PAINT, [-0.87, 1.5, 0.3], [0.26, 0.4, 0.006], 0x2f62a8);
    s.block(Mat::RUBBER, [0., 2.35, 0.3], [1.18, 0.25, 0.05], 0x1f2124);
    s.face(title, [0., 2.35, 0.356], [1.15, 0.23]);
}
/// Charcoal seats of pierced metal on bent legs, a timber shelf at each end
/// (35223, 43723).
fn waiting_seats(s: &Spot) {
    const DARK: u32 = 0x4a4746;
    const METAL: u32 = 0xa8acae;
    s.block(Mat::STEEL, [0., 0.34, 0.42], [2.5, 0.06, 0.08], METAL);
    for i in 0..3 {
        let u = (f64::from(i) - 1.) * 0.58;
        s.block(Mat::PAINT, [u, 0.42, 0.22], [0.54, 0.05, 0.46], DARK);
        let at = |k: f64, h: f64, out: f64| s.point(u + k * 0.27, h, out);
        for shift in [0., 0.03] {
            let panel = [at(-1., 0.44, 0.24 + shift), at(1., 0.44, 0.24 + shift), at(1., 0.92, 0.1 + shift), at(-1., 0.92, 0.1 + shift)];
            super::k7_survey::both(s.b, Mat::PAINT, panel, DARK);
        }
    }
    for i in 0..4 {
        let u = (f64::from(i) - 1.5) * 0.58;
        s.b.rod(Mat::STEEL, s.point(u, 0.6, 0.24), s.point(u, 0.62, 0.66), 0.018, METAL, 0.05);
        s.b.rod(Mat::STEEL, s.point(u, 0.62, 0.66), s.point(u, 0.4, 0.62), 0.018, METAL, 0.05);
    }
    for k in [-1., 1.] {
        s.block(Mat::PAINT, [k * 1.1, 0.44, 0.2], [0.42, 0.04, 0.48], 0xd8b076);
        for out in [0.16, 0.7] {
            s.b.rod(Mat::STEEL, s.point(k * 0.98, 0.34, 0.45), s.point(k * 0.98, 0.02, out), 0.022, METAL, 0.05);
        }
    }
}
/// White letters over an opening in grey panels, a counter below it and a
/// frosted door beside it (43720).
fn help_desk(s: &Spot) {
    let title = print(s.b, "Airport line help desk", 1024., 176., 1.08, |p| {
        rect(p, "#4a4b4f", 0., 0., 1024., 176.);
        disc(p, [96., 88.], 60., "#fff");
        write(p, "i", 96., 92., 92., 60., "#d0466e", 700);
        write(p, "고객안내센터", 590., 92., 120., 800., "#fff", 700);
    });
    let inside = print(s.b, "Airport line help desk room", 512., 460., 1.02, |p| {
        rect(p, "#eef0ee", 0., 0., 512., 460.);
        rect(p, "#c9ccca", 330., 70., 130., 390.);
        rect(p, "#8f7a66", 60., 90., 150., 370.);
        rect(p, "#f3f1ea", 76., 110., 118., 90.);
        rect(p, "#24282b", 40., 330., 130., 130.);
        rect(p, "#7aa5c0", 220., 320., 110., 140.);
    });
    s.block(Mat::PAINT, [0., 1.35, 0.], [3., 2.7, 0.03], 0xa9aaab);
    for h in [0.5, 1.3, 2.1] {
        s.block(Mat::PAINT, [0., h, 0.03], [3., 0.008, 0.002], 0x7b7d7f);
    }
    s.block(Mat::PAINT, [0., 2.42, 0.03], [3., 0.44, 0.04], 0x4a4b4f);
    s.face(title, [-0.35, 2.42, 0.076], [2.2, 0.378]);
    s.face(inside, [-0.35, 1.48, 0.036], [1.3, 1.17]);
    for k in [-1., 1.] {
        s.block(Mat::STEEL, [-0.35 + k * 0.68, 1.48, 0.03], [0.06, 1.24, 0.06], 0xb9bdbf);
    }
    s.block(Mat::STEEL, [-0.35, 2.1, 0.03], [1.42, 0.06, 0.06], 0xb9bdbf);
    s.block(Mat::GRANITE, [-0.35, 0.84, 0.03], [1.7, 0.1, 0.34], 0xa5a3a0);
    s.block(Mat::PAINT, [1.02, 1.06, 0.03], [0.86, 2.12, 0.02], 0xd3dad9);
    s.block(Mat::STEEL, [0.7, 1.05, 0.05], [0.03, 0.9, 0.04], 0xb4b9bb);
    s.block(Mat::RUBBER, [-1.3, 0.75, 0.03], [0.34, 1.3, 0.22], 0x2a2d30);
}
/// A low basket of black wire.
fn crate_bin(b: &Batch, [d, x]: [f64; 2], y: f64) {
    const WIRE: u32 = 0x232527;
    let (long, half, high) = (0.42, 0.24, 0.62);
    b.box_(Mat::RUBBER, d, x, y + 0.3, half * 2. - 0.08, 0.5, long * 2. - 0.08, 0x55595b);
    for h in [0.06, 0.25, 0.44, high] {
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + k * half, y + h, 0.02, 0.02, long * 2., WIRE);
            b.box_(Mat::STEEL, d + k * long, x, y + h, half * 2., 0.02, 0.02, WIRE);
        }
    }
    for k in [-1., 1.] {
        for i in js::range(0., 7.) {
            b.box_(Mat::STEEL, d + (i / 3. - 1.) * long, x + k * half, y + high / 2., 0.016, high, 0.016, WIRE);
        }
        for i in js::range(1., 4.) {
            b.box_(Mat::STEEL, d + k * long, x + (i / 2. - 1.) * half, y + high / 2., 0.016, high, 0.016, WIRE);
        }
    }
}

/// Name plate round a pole at `d`, `x` with radius `r`, seen from the side that
/// `facing` turns to. Dark ones hang at Gyeyang (4348, 33164, 35965, 41287),
/// slate ones at Geomam (27828, 42409, 42420, 42428).
pub fn bent_plate(b: &Batch, code: &str, [d, x]: [f64; 2], r: f64, y: f64, high: f64, facing: f64) {
    const STRIPS: i32 = 6;
    const TURN: f64 = 28. * PI / 180.;
    const PART: f64 = 64.;
    let (ground, names) = match code {
        "A06" => ("#2f3336", ["계", "양", "Gyeyang", "桂陽", "桂阳"]),
        _ => ("#465360", ["검", "암", "Geomam", "黔岩", "黔岩"]),
    };
    let out = r + 0.012;
    let wide = 2. * out * js::sin(TURN / 2.) / js::cos(TURN / 2.);
    let tall = js::round(PART * high / wide);
    for i in 0..STRIPS {
        let i = f64::from(i);
        let key = print(b, &format!("Airport line pole {code} {i}"), PART, tall, 1., |p| {
            p.save();
            p.translate(-i * PART, 0.);
            let all = PART * f64::from(STRIPS);
            let mid = all / 2.;
            rect(p, ground, 0., 0., all, tall);
            // The words keep to the part that is seen from in front.
            let k = tall / 100.;
            let size = |s: f64| s * k;
            disc(p, [mid, size(12.)], js::min(size(9.), all * 0.24), "#2f8fd6");
            rect(p, "#fff", mid - size(3.6), size(7.4), size(7.2), size(7.6));
            rect(p, "#2f8fd6", mid - size(2.6), size(8.6), size(5.2), size(2.8));
            rect(p, "#fff", mid - size(4.6), size(16.4), size(9.2), size(0.8));
            write(p, names[0], mid, size(33.), size(17.), all * 0.7, "#fff", 700);
            write(p, names[1], mid, size(53.), size(17.), all * 0.7, "#fff", 700);
            write(p, names[2], mid, size(70.), size(8.), all * 0.72, "#fff", 700);
            write(p, names[3], mid, size(81.), size(7.), all * 0.6, "#fff", 500);
            write(p, names[4], mid, size(91.), size(7.), all * 0.6, "#fff", 500);
            p.restore();
        });
        let yaw = facing + (i - f64::from(STRIPS - 1) / 2.) * TURN;
        b.face(key, d - js::cos(yaw) * out, x + js::sin(yaw) * out, y, wide + 0.001, high, yaw, WHITE, 0.);
    }
}

/// What stands before the windows of Gyeyang in bay `i`, at the tube `d`. `k`
/// points to the wall at `wall`. The seats keep the even bays.
pub fn gyeyang_wall(b: &Batch, i: f64, d: f64, wall: f64, k: f64, f: f64) {
    if WEB_LOOK {
        return;
    }
    let face = if k < 0. { Left } else { Right };
    // Clear of the rails along the wall.
    let line = wall - k * 0.32;
    let spot = |at: f64| Spot { b, y: f, face, at, line };
    match (i as i32).rem_euclid(6) {
        // 24696, 41289, 41290, 41292.
        1 => area_maps(&spot(d - 1.9)),
        3 => {
            // 24731, 35964.
            let at = d + 1.4;
            vendors(b, at + 0.62, line - k * 0.41, f, -k, &[0xe9ecee], false);
            let case = spot(at + 1.1);
            case.block(Mat::PAINT, [0., 0.9, 0.06], [0.92, 1.8, 0.6], 0x224f9f);
            case.block(Mat::PAINT, [0., 0.95, 0.66], [0.006, 1.66, 0.002], 0x16356e);
            case.block(Mat::STEEL, [0.08, 0.95, 0.66], [0.03, 0.16, 0.03], 0xb4b9bb);
        }
        // 24696, 35965.
        5 => notices(&spot(d + 1.9)),
        _ => {}
    }
}
/// Three maps side by side in a dark frame on two legs.
fn area_maps(s: &Spot) {
    let key = print(s.b, "Gyeyang area maps", 1024., 560., 1.02, |p| {
        rect(p, "#4b4a49", 0., 0., 1024., 560.);
        write(p, "안내도", 470., 36., 46., 300., "#fff", 700);
        write(p, "Information", 650., 38., 26., 200., "#fff", 500);
        rect(p, "#dcd9e6", 16., 76., 296., 330.);
        rect(p, "#b7a9cc", 16., 210., 296., 22.);
        rect(p, "#8fb7dc", 16., 250., 296., 34.);
        rect(p, "#f4f3ee", 60., 120., 84., 62.);
        rect(p, "#f4f3ee", 200., 310., 84., 62.);
        rect(p, "#2a2a2b", 16., 416., 296., 128.);
        for i in 0..3usize {
            rect(p, ["#a9793f", "#6f8c4a", "#4f7a9c"][i], 104. + i as f64 * 68., 436., 58., 74.);
        }
        rect(p, "#f7f7f4", 322., 76., 380., 468.);
        write(p, "역 이용 안내도", 512., 108., 30., 340., "#30353a", 700);
        // The station from above, tilted.
        for i in 0..4 {
            let i = f64::from(i);
            p.set_fill_style(css(if i as i32 % 2 == 0 { "#5f8fc4" } else { "#9fb4cc" }));
            p.begin_path();
            p.move_to(360., 200. + i * 32.);
            p.line_to(400., 182. + i * 32.);
            p.line_to(664., 296. + i * 32.);
            p.line_to(624., 316. + i * 32.);
            p.fill();
        }
        rect(p, "#dfe0d8", 344., 460., 336., 66.);
        rect(p, "#d9e6c8", 712., 76., 296., 468.);
        rect(p, "#a9d3ea", 712., 76., 104., 468.);
        rect(p, "#a9d3ea", 800., 330., 74., 120.);
        for (y, color) in [(180., "#3a77b8"), (300., "#d07a3c"), (400., "#5c9a52")] {
            rect(p, color, 820., y, 180., 7.);
        }
    });
    s.block(Mat::PAINT, [0., 1.42, 0.04], [2.2, 1.22, 0.12], 0x4b4a49);
    s.face(key, [0., 1.42, 0.166], [2.14, 1.17]);
    for u in [-0.9, 0.9] {
        s.block(Mat::PAINT, [u, 0.41, 0.06], [0.08, 0.82, 0.08], 0x4b4a49);
        s.block(Mat::PAINT, [u, 0.02, 0.], [0.1, 0.04, 0.44], 0x4b4a49);
    }
}
/// Two posters below a light blue head, on pale legs.
fn notices(s: &Spot) {
    let key = print(s.b, "Gyeyang notices", 900., 560., 1., |p| {
        rect(p, "#6fb4d6", 0., 0., 900., 560.);
        write(p, "알려 드립니다", 450., 40., 40., 500., "#fff", 700);
        for (x, ink, title) in [(90., "#d2603c", "안전한 승강장"), (500., "#c79a2c", "바른 이용 안내")] {
            rect(p, "#f5f1e6", x, 84., 310., 440.);
            write(p, title, x + 155., 150., 40., 280., "#30353a", 700);
            rect(p, ink, x + 24., 210., 262., 130.);
            for i in 0..4 {
                rect(p, "#8f8a80", x + 24., 370. + f64::from(i) * 34., 250. - f64::from(i % 2) * 60., 12.);
            }
        }
    });
    let wood = 0xb3a88c;
    s.block(Mat::PAINT, [0., 1.32, 0.16], [1.8, 1.14, 0.06], 0x6fb4d6);
    s.face(key, [0., 1.32, 0.226], [1.76, 1.095]);
    for u in [-0.94, 0.94] {
        s.block(Mat::PAINT, [u, 0.95, 0.15], [0.08, 1.9, 0.08], wood);
        s.block(Mat::PAINT, [u, 0.04, 0.], [0.09, 0.08, 0.5], wood);
    }
    s.block(Mat::PAINT, [0., 0.7, 0.16], [1.8, 0.08, 0.06], wood);
    s.block(Mat::PAINT, [0., 0.16, 0.17], [1.8, 0.06, 0.05], wood);
}

/// The yellow case with rescue gear between the columns of the lower platform
/// at Gimpo Airport (41324). `s` points to whoever looks at it.
pub fn rescue_case(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    if WEB_LOOK {
        return;
    }
    let spot = Spot { b, y: f, face: if s > 0. { Left } else { Right }, at: d, line: x - s * 0.2 };
    let key = print(b, "Airport line rescue case", 420., 900., 1., |p| {
        rect(p, "#e6ab1e", 0., 0., 420., 900.);
        rect(p, "#4b4a44", 30., 80., 220., 700.);
        for i in 0..4 {
            let y = 100. + f64::from(i) * 170.;
            rect(p, "#c9cbc4", 46., y, 188., 128.);
            for j in 0..3 {
                rect(p, ["#d8862c", "#f2f0e8", "#5a7f9c"][(i + j) as usize % 3], 56. + f64::from(j) * 58., y + 40., 48., 88.);
            }
        }
        rect(p, "#f6f4ea", 290., 90., 96., 660.);
        disc(p, [338., 140.], 32., "#2f8fd6");
        for (i, t) in ["승", "객", "구", "호", "장", "비", "함"].into_iter().enumerate() {
            write(p, t, 338., 220. + i as f64 * 74., 60., 84., "#28345c", 700);
        }
    });
    spot.block(Mat::PAINT, [0., 0.96, 0.], [0.9, 1.92, 0.4], 0xe6ab1e);
    spot.face(key, [0., 0.96, 0.406], [0.88, 1.88]);
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
/// Exits 1 and 2 have brown frames instead (25821), exit 6 is not in a photo.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "마곡나루" && matches!(e.exit, "3" | "4" | "5")
}
/// A flat black slab far beyond the broad black piers and the glass sides, with
/// the name and two yellow numbers on its edge (6167, 43686, 43687, 43688,
/// 43698, 43704, 43705).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 3.42;
    const THICK: f64 = 0.36;
    const UNDER: f64 = TOP - THICK;
    const BLACK: u32 = 0x2b2b2d;
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    // It keeps clear of whatever stands close beside the exit.
    let v0 = front - js::max(0., js::min(1.1, e.apron[2] - 0.4));
    let v1 = back + js::max(0., js::min(0.3, e.apron[3] - 0.1));
    let out = |room: f64| e.width / 2. + js::max(0., js::min(0.75, room - 0.3));
    let (u0, u1) = (-out(e.apron[0]), out(e.apron[1]));
    let (u, v) = ((u0 + u1) / 2., (v0 + v1) / 2.);
    let long = u1 - u0;
    block(Mat::PAINT, u, TOP - THICK / 2., v, long, THICK, v1 - v0, BLACK);
    block(Mat::PAINT, u, UNDER - 0.006, v, long - 0.3, 0.012, v1 - v0 - 0.3, 0x6d7073);
    for side in [-1., 1.] {
        let x = side * line;
        block(Mat::PAINT, x, UNDER / 2., front + 0.42, 0.26, UNDER, 0.84, BLACK);
        block(Mat::PAINT, x, UNDER / 2., back - 0.14, 0.2, UNDER, 0.24, BLACK);
        panes(b, s, x, front + 0.84, back - 0.26, &|_| UNDER, 0x4a4d50);
        // Four short lamps one behind the other on either side.
        for i in 0..4 {
            block(Mat::LAMP, side * e.width * 0.24, UNDER - 0.026, front + 0.15 + f64::from(i) * 0.75, e.width * 0.26, 0.03, 0.1, 0xf4f7fa);
        }
    }
    let high = THICK - 0.04;
    let key = print(b, &format!("Seoul exit board {}", e.node), 2048., js::round(2048. * high / (long - 0.04)), 0.92, |p| {
        let mid = 1024. * high / (long - 0.04);
        rect(p, "#2b2b2d", 0., 0., 2048., mid * 2.);
        for x in [330., 1718.] {
            rect(p, "#f2b62a", x - 30., mid - 38., 60., 76.);
            write(p, e.exit, x, mid + 2., 62., 52., "#26282b", 700);
        }
        for (x, color, name) in [(770., "#2f8fd6", "공항"), (846., "#b69c58", "9")] {
            disc(p, [x, mid], 33., color);
            write(p, name, x, mid + 2., if name == "9" { 46. } else { 26. }, 56., "#fff", 700);
        }
        write(p, e.station, 1010., mid, 66., 240., "#f8f7ee", 700);
        write(p, e.en, 1240., mid, 32., 200., "#f8f7ee", 500);
    });
    block(key, u, TOP - THICK / 2., v0 - 0.006, long - 0.04, high, 0.008, 0xffffff);
    pillar(b, e, s, front);
}
/// The black pillar before the roof: a train, the line, the name from top to
/// bottom, the number at the height of the eyes. Right of the exit at 3 and 5
/// (43686, 43687, 43704), left of it at 4 (43698). Someone who walks in has the
/// local +u on the left.
fn pillar(b: &Batch, e: &Entrance, s: &Site, front: f64) {
    const TALL: f64 = 4.5;
    const FOOT: f64 = 1.65;
    let side = if e.exit == "4" { 1. } else { -1. };
    let (u, v) = (side * (e.width / 2. + 1.2), front - 2.4);
    let y = (s.ground)(u, v);
    if !y.is_finite() {
        return;
    }
    let key = print(b, &format!("Seoul exit pole {}", e.node), 128., 900., 0.92, |p| {
        rect(p, "#25252a", 0., 0., 128., 900.);
        rect(p, "#f2b62a", 26., 22., 76., 76.);
        rect(p, "#26272a", 44., 38., 40., 38.);
        rect(p, "#f2b62a", 49., 44., 30., 14.);
        rect(p, "#26272a", 40., 80., 48., 5.);
        disc(p, [64., 146.], 38., "#2f8fd6");
        write(p, "공항철도", 64., 148., 19., 70., "#fff", 700);
        for (i, t) in e.station.chars().enumerate() {
            write(p, &t.to_string(), 64., 246. + i as f64 * 74., 66., 100., "#f5f4ee", 700);
        }
        write(p, e.en, 64., 540., 21., 116., "#f5f4ee", 500);
        disc(p, [64., 668.], 17., "#2f8fd6");
        disc(p, [64., 716.], 17., "#b69c58");
        write(p, "9", 64., 718., 24., 24., "#fff", 700);
        rect(p, "#f2b62a", 28., 780., 72., 84.);
        write(p, e.exit, 64., 825., 70., 60., "#26282b", 700);
    });
    let block = s.block;
    block(Mat::PAINT, u, y + TALL / 2., v, 0.42, TALL, 0.42, 0x34363a);
    block(key, u, y + (FOOT + TALL) / 2., v, 0.435, TALL - FOOT, 0.435, 0xffffff);
    block(Mat::PAINT, u, y + TALL + 0.02, v, 0.45, 0.05, 0.45, 0x25252a);
}
