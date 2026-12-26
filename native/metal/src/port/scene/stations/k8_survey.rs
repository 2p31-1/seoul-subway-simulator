//! What sets the first stations of Line 8 apart, from Byeollae to Amsa: the
//! safe zones on the platforms of the extension, dark frames under two sets of
//! benches, and what stands along the walls of the ticket halls. The walls of
//! k1n_survey.rs say where there is room. Colours and kinds of things are read
//! off the photographs named at each piece. Where a piece stands and how large
//! it is are estimates. The words and pictures are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::line2_halls::{Side, Upper};
use crate::canvas::{Pen, css};
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;

const MAGENTA: u32 = 0xa3245c;
const PALE: u32 = 0xf4eef1;
/// Frames of the benches: brushed steel, and the dark ones of Byeollae and
/// Amsa History Park.
const STEEL: u32 = 0xb4b7b7;
const DARK: u32 = 0x46423e;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "K8"
}

/// Dark frames under the benches of the platforms at Byeollae (6611, 6612,
/// 34703) and Amsa History Park (18692, 18693, 34714).
pub fn bench(b: &Batch, id: &str, at: [f64; 3]) -> bool {
    let dark = ours(b) && matches!(id, "804" | "809");
    if dark {
        timber(b, at, DARK);
    }
    dark
}
/// A timber seat between two frames that rise to the arms, with two low grips.
/// `at` is the place along the track, the place across it and the floor.
fn timber(b: &Batch, [d, x, f]: [f64; 3], frame: u32) {
    b.box_(Mat::PAINT, d, x, f + 0.43, 0.44, 0.045, 1.76, 0x9a5a35);
    for o in [-1., 1.] {
        for q in [-0.2, 0.2] {
            b.box_(Mat::PAINT, d + o * 0.9, x + q, f + 0.31, 0.04, 0.62, 0.06, frame);
        }
        b.box_(Mat::PAINT, d + o * 0.9, x, f + 0.62, 0.44, 0.03, 0.06, frame);
        b.box_(Mat::PAINT, d + o * 0.9, x, f + 0.395, 0.4, 0.03, 0.05, frame);
        b.box_(Mat::PAINT, d + o * 0.29, x, f + 0.51, 0.3, 0.02, 0.03, frame);
        for q in [-0.14, 0.14] {
            b.box_(Mat::PAINT, d + o * 0.29, x + q, f + 0.48, 0.02, 0.06, 0.03, frame);
        }
        b.box_(Mat::PAINT, d, x + o * 0.16, f + 0.395, 0.04, 0.03, 1.76, frame);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3., 0., 0xffffff, -HALF);
}

/// The safe zone on the wall of every platform from Byeollae to Amsa History
/// Park. Which stretch of the wall it takes is an estimate.
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) || !matches!(id, "804" | "805" | "806" | "807" | "808" | "809") {
        return;
    }
    let &Side { x, sign, floor, ceiling, centre, .. } = side;
    let half = if id == "809" { 3.5 } else { 3. };
    let Some(at) = free_place(id, side, half) else { return };
    let s = Spot { b, y: floor, face: if sign > 0. { Left } else { Right }, at, line: x };
    // The post stands at the end towards the middle of the platform.
    let inward = if (centre > at) == (sign * b.layout_sign(at) > 0.) { 1. } else { -1. };
    if id == "809" { ember_zone(&s, ceiling) } else { magenta_zone(&s, id, ceiling, inward) }
}
/// The place nearest to the stairs with nothing on the wall for `half` metres
/// to either side: no name board and what hangs beside every other one
/// (wall_safety.rs), no bench, and not the lift of Donggureung.
fn free_place(id: &str, side: &Side, half: f64) -> Option<f64> {
    let &Side { a, z, centre, boards, .. } = side;
    let first = js::min_of(boards.iter().copied());
    let taken = |d: f64| {
        let o = js::abs(d - centre);
        let board = |&at: &f64| {
            let lamps = at == centre || js::round((at - first) / 14.1) % 2. == 0.;
            js::abs(d - at) < half + if lamps { 3.6 } else { 0.7 }
        };
        o < 20. + half
            || [18.8, 37.6].iter().any(|bench| js::abs(o - bench) < half + 1.1)
            || id == "806" && js::abs(o - 25.85) < half + 1.4
            || boards.iter().any(board)
    };
    let mut best: Option<f64> = None;
    for d in js::upto(a + half + 0.4, z - half - 0.4, 0.1) {
        if !taken(d) && best.is_none_or(|o| js::abs(d - centre) < js::abs(o - centre)) {
            best = Some(d);
        }
    }
    best
}

/// A magenta band with a flag at each end, screens under it, lit letters and a
/// bench (6623, 53680, 34247, 18678, 18682, 36233).
fn magenta_zone(s: &Spot, id: &str, high: f64, inward: f64) {
    const OUT: f64 = 0.02;
    s.block(Mat::PAINT, [0., high - 0.2, 0.], [5.6, 0.34, OUT], MAGENTA);
    for (u, long) in [(-2.62 * inward, 1.5), (2.62 * inward, 0.8)] {
        let foot = high - 0.37 - long;
        s.block(Mat::PAINT, [u, high - 0.37 - long / 2., 0.], [0.36, long, OUT], MAGENTA);
        both(s, [[u - 0.18, foot], [u + 0.18, foot], [u + 0.01, foot - 0.18], [u - 0.01, foot - 0.18]], OUT, MAGENTA);
        for h in js::upto(foot + 0.06, high - 0.42, 0.11) {
            s.block(Mat::PAINT, [u + 0.15, h, OUT], [0.045, 0.055, 0.003], PALE);
        }
        camera(s, [u - 0.03, high - 0.52], OUT);
        if long > 1. { extinguisher(s, [u - 0.02, foot + 0.12], OUT) } else { receiver(s, [u - 0.02, foot + 0.12], OUT) }
    }
    screens(s, &[-0.54, 0.54], high);
    let letters = print(s.b, "Safe zone letters", 768., 320., 0.95, |p| {
        rect(p, "#dedddb", 0., 0., 768., 320.);
        write(p, "안심역사", 384., 92., 150., 700., "#c92d7c", 700);
        write(p, "Safe Zone", 384., 206., 78., 420., "#b0306c", 600);
        write(p, "이용객의 안전을 위해 늘 켜져 있습니다", 384., 282., 28., 560., "#77717a", 500);
    });
    let head = lit_head(s.b, "Safe zone post head", "#c51f3c");
    let name = post_name(s.b, "안심역사");
    let u = 2.05 * inward;
    if id == "807" {
        // The seat of Guri is a recess lined with granite. Here the lining lies
        // on the wall, with a ledge before it (18682).
        s.block(Mat::GRANITE, [0., 1.24, 0.], [2.3, 1.64, 0.03], 0xb9b5b2);
        s.block(Mat::GRANITE, [0., 0.4, 0.], [2.3, 0.06, 0.42], 0xc4c1bd);
        s.block(Mat::GRANITE, [0., 0.185, 0.], [2.3, 0.37, 0.38], 0xa9a6a3);
        s.face(letters, [0., 1.62, 0.036], [1.08, 0.45]);
    } else {
        s.face(letters, [0., 1.84, 0.006], [1.2, 0.5]);
        let [d, x] = s.place(0., 0.4);
        timber(s.b, [d, x, s.y], if id == "804" { DARK } else { STEEL });
    }
    post(s, u, head, name);
    // Telephone in a yellow case (18682, 36233).
    if !matches!(id, "804" | "805") {
        s.phone(1.55 * inward, 0xd9a92e);
    }
    // Red case with two extinguishers under the long flag (6623, 53680).
    if id == "804" {
        let u = -2.62 * inward;
        s.block(Mat::PAINT, [u, 0.2, 0.], [0.44, 0.4, 0.24], 0xb8262c);
        s.block(Mat::PAINT, [u, 0.78, 0.], [0.44, 0.76, 0.24], 0xe9e7e5);
        s.block(Mat::RUBBER, [u, 0.8, 0.24], [0.34, 0.56, 0.006], 0x2a2628);
        for k in [-0.08, 0.08] {
            s.block(Mat::PAINT, [u + k, 0.72, 0.246], [0.1, 0.24, 0.01], 0xb8262c);
        }
    }
    flag_light(s, -2.95 * inward, high);
}
/// Amsa History Park has no band: one screen, two mirrors, a notice and two
/// benches on the brick-red panels (18693, 36243).
fn ember_zone(s: &Spot, high: f64) {
    screens(s, &[0.], high);
    for u in [-1.75, 1.75] {
        s.block(Mat::STEEL, [u, 1.62, 0.], [0.86, 0.64, 0.015], 0xc3c7c8);
        s.block(Mat::CHROME, [u, 1.62, 0.015], [0.83, 0.61, 0.006], 0xdfe6e8);
        let [d, x] = s.place(u * 0.6, 0.4);
        timber(s.b, [d, x, s.y], DARK);
    }
    let notice = print(s.b, "Safe zone notice", 512., 192., 0.92, |p| {
        rect(p, "#e9dfc6", 0., 0., 512., 192.);
        write(p, "안전구역 이용 안내", 256., 40., 34., 440., "#4a4038", 700);
        for i in 0..5 {
            rect(p, "#a3957e", 40., 78. + f64::from(i) * 20., 430. - f64::from(i % 3) * 50., 7.);
        }
    });
    s.face(notice, [0., 1.42, 0.012], [0.92, 0.345]);
    s.block(Mat::PAINT, [0.95, 1.2, 0.], [0.26, 0.24, 0.05], 0xb8262c);
    s.block(Mat::RUBBER, [0.95, 1.18, 0.05], [0.18, 0.12, 0.006], 0x3a2224);
    let head = lit_head(s.b, "Safe area post head", "#e2491f");
    post(s, 2.4, head, post_name(s.b, "안전구역"));
    // Hydrant behind a door in the colour of the wall.
    s.block(Mat::PAINT, [3., 0.86, 0.], [0.78, 1.4, 0.03], 0xa8492a);
    for (h, high) in [(1.56, 0.012), (1.2, 0.012), (0.16, 0.012)] {
        s.block(Mat::RUBBER, [3., h, 0.03], [0.78, high, 0.003], 0x5b2a1c);
    }
    s.block(Mat::PAINT, [2.85, 1.38, 0.03], [0.13, 0.13, 0.03], 0xc3262b);
    s.block(Mat::LAMP, [3.08, 1.42, 0.03], [0.07, 0.05, 0.03], 0xd8352c);
    s.block(Mat::STEEL, [3.28, 0.9, 0.03], [0.05, 0.18, 0.02], 0x3b3d3d);
}
/// Pictures of the cameras, hung from the ceiling before the wall.
fn screens(s: &Spot, places: &[f64], high: f64) {
    let grid = print(s.b, "Safe zone cameras", 512., 288., 0.85, |p| {
        rect(p, "#14181d", 0., 0., 512., 288.);
        for i in 0..16 {
            let (col, row) = (f64::from(i % 4), f64::from(i / 4));
            let color = ["#46525c", "#59656c", "#39454f", "#6c7478"][(i * 7 / 3) as usize % 4];
            rect(p, color, 4. + col * 127., 4. + row * 71., 122., 66.);
            rect(p, "#8f979a", 14. + col * 127., 44. + row * 71., 70. - row * 8., 10.);
        }
    });
    let view = print(s.b, "Safe zone view", 512., 288., 0.95, |p| {
        rect(p, "#8f989b", 0., 0., 512., 288.);
        rect(p, "#c6cbca", 0., 0., 512., 84.);
        rect(p, "#5f6a70", 0., 84., 150., 120.);
        rect(p, "#d7dad8", 190., 40., 120., 12.);
        rect(p, "#7a5a40", 330., 150., 130., 20.);
    });
    for (i, &u) in places.iter().enumerate() {
        let h = high - 0.72;
        s.block(Mat::RUBBER, [u, h, 0.24], [1.02, 0.6, 0.06], 0x1b1e21);
        s.face(if i == 0 { view } else { grid }, [u, h, 0.306], [0.97, 0.545]);
        s.b.rod(Mat::STEEL, s.point(u, high, 0.22), s.point(u, h, 0.22), 0.02, 0x3b3e41, 0.);
    }
}
/// A dark post with a lit head, 1.9 m high. The head reads from three sides.
fn post(s: &Spot, u: f64, head: Mat, name: Mat) {
    const OUT: f64 = 0.24;
    const WIDE: f64 = 0.17;
    s.block(Mat::PAINT, [u, 0.8, OUT], [WIDE, 1.6, WIDE], 0x36333a);
    s.block(Mat::PAINT, [u, 1.73, OUT], [WIDE, 0.26, WIDE], 0xb0243a);
    for (key, h, high) in [(head, 1.73, 0.26), (name, 1.02, 0.68)] {
        s.face(key, [u, h, OUT + WIDE + 0.004], [WIDE, high]);
        for k in [-1., 1.] {
            flank(s, key, [u + k * (WIDE / 2. + 0.004), s.y + h, OUT + WIDE / 2.], [WIDE, high], k);
        }
    }
}
/// A print square to the wall, for whoever comes along it. `k` is the side of
/// the piece, to the right or left of somebody who looks at the wall.
fn flank(s: &Spot, key: Mat, [u, y, out]: [f64; 3], [wide, high]: [f64; 2], k: f64) {
    let [d, x] = s.place(u, out);
    let ahead = (if s.face == Right { -k } else { k }) * s.b.layout_sign(d);
    s.b.face(key, d, x, y, wide, high, if ahead > 0. { PI } else { 0. }, WHITE, 0.);
}
fn lit_head(b: &Batch, name: &str, color: &str) -> Mat {
    print(b, name, 128., 196., 1.25, |p| {
        rect(p, color, 0., 0., 128., 196.);
        handset(p, 64., 96., 1.);
    })
}
fn post_name(b: &Batch, text: &str) -> Mat {
    print(b, &format!("Safe zone post {text}"), 128., 512., 0.9, |p| {
        rect(p, "#36333a", 0., 0., 128., 512.);
        for (i, letter) in text.chars().enumerate() {
            write(p, &letter.to_string(), 64., 70. + i as f64 * 122., 86., 100., "#e9e6ec", 600);
        }
    })
}
/// The receiver of a telephone, 100 pixels high at `k` = 1.
fn handset(p: &Pen, x: f64, y: f64, k: f64) {
    p.set_stroke_style(css("#fff"));
    p.set_line_width(16. * k);
    p.begin_path();
    p.arc(x + 34. * k, y, 46. * k, PI * 0.72, PI * 1.28);
    p.stroke();
    rect(p, "#fff", x - 8. * k, y - 48. * k, 28. * k, 24. * k);
    rect(p, "#fff", x - 8. * k, y + 24. * k, 28. * k, 24. * k);
}
/// A small sign that stands out from the wall at the end of the zone
/// (18678, 18682, 34247).
fn flag_light(s: &Spot, u: f64, high: f64) {
    let key = print(s.b, "Safe zone flag", 256., 192., 1.1, |p| {
        rect(p, "#2a272d", 0., 0., 256., 192.);
        rect(p, "#cf2438", 0., 0., 256., 100.);
        handset(p, 60., 50., 0.7);
        rect(p, "#fff", 140., 34., 70., 36.);
        write(p, "안심역사", 128., 128., 42., 220., "#fff", 700);
        write(p, "Safe Zone", 128., 168., 26., 200., "#fff", 500);
    });
    let h = high - 0.72;
    s.block(Mat::PAINT, [u, h, 0.06], [0.06, 0.3, 0.4], 0x2a272d);
    s.block(Mat::STEEL, [u, h, 0.], [0.03, 0.05, 0.06], 0x8f9394);
    for k in [-1., 1.] {
        flank(s, key, [u + k * 0.034, s.y + h, 0.26], [0.39, 0.29], k);
    }
}
/// White pictograms made of small plates.
fn camera(s: &Spot, [u, h]: [f64; 2], out: f64) {
    s.block(Mat::PAINT, [u, h, out], [0.15, 0.065, 0.003], PALE);
    s.block(Mat::PAINT, [u + 0.05, h - 0.055, out], [0.025, 0.05, 0.003], PALE);
    s.block(Mat::PAINT, [u + 0.065, h - 0.085, out], [0.07, 0.018, 0.003], PALE);
}
fn extinguisher(s: &Spot, [u, h]: [f64; 2], out: f64) {
    s.block(Mat::PAINT, [u, h, out], [0.09, 0.19, 0.003], PALE);
    s.block(Mat::PAINT, [u, h + 0.115, out], [0.035, 0.05, 0.003], PALE);
    s.block(Mat::PAINT, [u - 0.045, h + 0.14, out], [0.12, 0.018, 0.003], PALE);
}
fn receiver(s: &Spot, [u, h]: [f64; 2], out: f64) {
    s.block(Mat::PAINT, [u - 0.035, h, out], [0.03, 0.16, 0.003], PALE);
    for k in [-0.065, 0.065] {
        s.block(Mat::PAINT, [u, h + k, out], [0.05, 0.05, 0.003], PALE);
    }
}
/// A flat piece `out` before the wall, seen from either side.
fn both(s: &Spot, corners: [[f64; 2]; 4], out: f64, color: u32) {
    let [p, q, r, t] = corners.map(|[u, h]| s.point(u, h, out));
    s.b.quad(Mat::PAINT, p, q, r, t, color, 1.);
    s.b.quad(Mat::PAINT, t, r, q, p, color, 1.);
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "804" => byeollae,
        "805" => dasan,
        "806" => donggureung,
        "807" => guri,
        "808" => jangja,
        "809" => amsa_park,
        "810" => amsa,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // The round desk beside the gates, and the way down with its guide panels.
    room.reserve(Right, [-2., 2.3]);
    for face in [Left, Right] {
        room.reserve(face, [-30., -7.6]);
    }
    build(&mut room);
}
/// Small magenta shields with a camera, high on the walls (18671, 24677, 31049,
/// 31055, 31058, 44296, 44304).
fn badges(room: &Room) {
    let &Room { b, y, gate, left, right, .. } = room;
    for (face, line, o) in [(Left, left, 2.1), (Left, left, 11.7), (Right, right, 3.5), (Right, right, -7.)] {
        let s = Spot { b, y, face, at: gate + o, line };
        s.block(Mat::PAINT, [0., 2.72, 0.], [0.28, 0.2, 0.012], 0xc0246c);
        both(&s, [[-0.14, 2.62], [0.14, 2.62], [0.01, 2.54], [-0.01, 2.54]], 0.012, 0xc0246c);
        camera(&s, [-0.01, 2.75], 0.012);
    }
}
fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
fn byeollae(room: &mut Room) {
    badges(room);
    // 36186.
    room.adjuster(Left, -1.65);
    // 44312.
    if let Some(s) = room.slot(Right, 3.5, 2.3) {
        s.shop(2.3, "#4c3f7a", "편의점", 0xc3c7c8);
    }
    // 36189, 44304, 44305.
    stand(room, Left, 16.2, 1.76, seat);
    // 36189.
    stand(room, End, 0., 2.06, toilets);
    // 36185, 53863, 53862.
    stand(room, Left, -7.2, 0.5, red_stand);
    stand(room, Right, -7.15, 0.76, flood_bin);
    stand(room, End, 1.4, 0.8, finger_plan);
}
fn dasan(room: &mut Room) {
    badges(room);
    // A line of light on the wall towards the stairs (31045, 31046).
    let &mut Room { b, y, gate, left, .. } = room;
    b.box_(Mat::LAMP, gate - 3.6, left + 0.012, y + 2.5, 0.024, 0.13, 5.4, 0xf4f6ff);
    // 36200.
    room.adjuster(Left, -1.65);
    // 36197, 36198.
    stand(room, Left, 13., 2.06, toilets);
    stand(room, Left, 15.4, 1.3, nursery);
    // 36202.
    stand(room, Right, 3.4, 1.34, relief);
}
fn donggureung(room: &mut Room) {
    badges(room);
    // 36207.
    room.adjuster(Left, -1.65);
    // 36209, 36210.
    stand(room, Left, 13., 2.06, toilets);
    stand(room, Left, 15.4, 1.3, nursery);
    stand(room, Left, 16.4, 0.5, red_stand);
    // 36204, 53866.
    stand(room, Right, 3.4, 0.8, flood_bin);
    stand(room, End, 0., 0.8, finger_plan);
}
fn guri(room: &mut Room) {
    badges(room);
    // Benches in a row along the windows (18681).
    stand(room, Left, 13.2, 1.92, steel_seat);
    stand(room, Left, 15.4, 1.92, steel_seat);
}
fn jangja(room: &mut Room) {
    badges(room);
    // 36230.
    room.adjuster(Left, -1.65);
    // 36228, 36229.
    stand(room, Right, 3.4, 2.06, toilets);
    stand(room, Left, 16.2, 1.3, nursery);
    // 36225, 36232, 36226, 36224.
    stand(room, End, 0., 1.34, relief);
    stand(room, End, 1.2, 0.8, finger_plan);
    stand(room, Right, -7.15, 0.76, flood_bin);
}
fn amsa_park(room: &mut Room) {
    // 36241.
    room.adjuster(Left, -1.65);
    // 18691, 18694, 29301, 36239.
    stand(room, End, 0., 5., lattice);
    // 18691, 18694, 29301.
    stand(room, Right, 3.5, 2.3, discs);
    // 18694, 36239 and 53868.
    stand(room, Left, 12.4, 0.8, |s| s.plant());
    stand(room, Left, 13.6, 0.8, finger_plan);
}
fn amsa(room: &mut Room) {
    // 36244, 36249, 36250, 36252.
    stand(room, Right, 2.5, 0.44, sos_pillar);
    // 36250.
    stand(room, Right, 3.4, 1.2, photo_booth);
    // 36247.
    if let Some(s) = room.slot(End, -1., 0.84) {
        s.cabinet(0x8d9396, "#3557a0", "무인 민원 발급");
    }
    // 36245.
    stand(room, End, 0.3, 1.2, sand_box);
    // 36249.
    if let Some(s) = room.slot(End, 1.4, 0.4) {
        s.phone(0., 0xb9bfc2);
    }
}

fn seat(s: &Spot) {
    let [d, x] = s.place(0., 0.4);
    // The seat lies along the side walls.
    timber(s.b, [d, x, s.y], DARK);
}
fn steel_seat(s: &Spot) {
    let [d, x] = s.place(0., 0.4);
    timber(s.b, [d, x, s.y], STEEL);
}
/// The way into the toilets between a red and a blue panel.
fn toilets(s: &Spot) {
    s.block(Mat::PAINT, [0., 1.12, 0.], [1.2, 2.24, 0.03], 0xb4b8b9);
    s.block(Mat::PAINT, [0., 1.08, 0.03], [1.08, 2.16, 0.004], 0x6d7274);
    s.block(Mat::LAMP, [0., 2.08, 0.034], [0.6, 0.05, 0.004], 0xf2f4f6);
    for (k, color, text) in [(-1., "#b3283c", "여자화장실"), (1., "#4584c4", "남자화장실")] {
        let key = print(s.b, &format!("Line 8 {text}"), 128., 960., 0.95, |p| {
            rect(p, color, 0., 0., 128., 960.);
            p.set_fill_style(css("#fff"));
            p.begin_path();
            p.arc(64., 262., 15., 0., PI * 2.);
            p.fill();
            let (top, foot) = if k < 0. { (12., 32.) } else { (24., 18.) };
            p.begin_path();
            p.move_to(64. - top, 284.);
            p.line_to(64. + top, 284.);
            p.line_to(64. + foot, 348.);
            p.line_to(64. - foot, 348.);
            p.fill();
            rect(p, "#fff", 50., 346., 11., 38.);
            rect(p, "#fff", 67., 346., 11., 38.);
            write(p, text, 64., 420., 22., 112., "#fff", 700);
        });
        s.face(key, [k * 0.84, 1.28, 0.012], [0.34, 2.54]);
    }
    let title = print(s.b, "Line 8 toilets", 512., 96., 1.05, |p| {
        rect(p, "#24262a", 0., 0., 512., 96.);
        write(p, "화장실  Toilet", 256., 50., 50., 470., "#fff", 600);
    });
    s.block(Mat::PAINT, [0., 2.4, 0.], [1.2, 0.24, 0.1], 0x24262a);
    s.face(title, [0., 2.4, 0.104], [1.18, 0.221]);
}
/// A green glass door under a black board, a plate beside it.
fn nursery(s: &Spot) {
    let title = print(s.b, "Line 8 nursery", 512., 128., 1.05, |p| {
        rect(p, "#24262a", 0., 0., 512., 128.);
        write(p, "수유실", 256., 50., 58., 300., "#fff", 700);
        write(p, "Nursing Room", 256., 100., 28., 300., "#fff", 500);
    });
    s.block(Mat::STEEL, [-0.12, 1.1, 0.], [1., 2.2, 0.04], 0xb4b8b9);
    s.block(Mat::PAINT, [-0.12, 1.06, 0.04], [0.86, 2.04, 0.006], 0x53776c);
    s.block(Mat::GLASS, [-0.12, 1.06, 0.05], [0.84, 2.02, 0.006], 0x9dbcb2);
    s.block(Mat::STEEL, [0.2, 1.1, 0.06], [0.03, 1.5, 0.04], 0xc3c8ca);
    s.block(Mat::PAINT, [-0.12, 2.36, 0.], [0.96, 0.26, 0.1], 0x24262a);
    s.face(title, [-0.12, 2.36, 0.104], [0.92, 0.23]);
    s.block(Mat::PAINT, [0.52, 1.6, 0.], [0.2, 0.26, 0.015], 0x3f3645);
}
/// The orange box with things against a flood.
fn flood_bin(s: &Spot) {
    s.block(Mat::RUBBER, [0., 0.04, 0.1], [0.66, 0.08, 0.4], 0x8a4a17);
    s.block(Mat::PAINT, [0., 0.33, 0.06], [0.72, 0.5, 0.5], 0xe8791f);
    s.block(Mat::PAINT, [0., 0.6, 0.02], [0.8, 0.07, 0.58], 0xf08a2a);
    s.block(Mat::PAINT, [0., 0.66, 0.1], [0.7, 0.06, 0.42], 0xe58126);
    s.block(Mat::PAINT, [0., 0.4, 0.56], [0.34, 0.1, 0.004], 0xe2c04a);
}
/// A red stand with an extinguisher and a sheet that says how to use it.
fn red_stand(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.03, 0.04], [0.46, 0.06, 0.32], 0xb8202a);
    s.block(Mat::PAINT, [0., 0.66, 0.12], [0.36, 1.2, 0.14], 0xc2242e);
    s.block(Mat::RUBBER, [0., 1.05, 0.26], [0.25, 0.22, 0.004], 0x26282b);
    s.block(Mat::PAINT, [0., 0.52, 0.26], [0.28, 0.66, 0.004], 0xefe9e6);
    for i in 0..5 {
        s.block(Mat::PAINT, [-0.07, 0.3 + f64::from(i) * 0.11, 0.264], [0.08, 0.05, 0.002], 0xc2242e);
    }
}
/// A black plan for the fingers on a grey post.
fn finger_plan(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.02, 0.1], [0.4, 0.04, 0.34], 0x9a9ea1);
    s.block(Mat::PAINT, [0., 0.52, 0.22], [0.13, 1., 0.09], 0xa9adb0);
    let sheet = |[l, r]: [f64; 2], [near, far]: [f64; 2], up: f64, color: u32| {
        let at = |u: f64, out: f64| s.point(u, 1.36 - out * 0.72 + up, out);
        let [p, q, o, t]: [Vector3; 4] = [at(l, far), at(r, far), at(r, near), at(l, near)];
        s.b.quad(Mat::PAINT, p, q, o, t, color, 1.);
        s.b.quad(Mat::PAINT, t, o, q, p, color, 1.);
    };
    sheet([-0.38, 0.38], [0.02, 0.6], 0., 0xb4b8ba);
    sheet([-0.35, 0.35], [0.045, 0.575], 0.006, 0x24222a);
    for [l, r, near, far] in [[-0.3, 0.08, 0.1, 0.112], [-0.3, 0.08, 0.5, 0.512], [-0.3, -0.29, 0.1, 0.51], [0.07, 0.08, 0.1, 0.51], [-0.2, 0.02, 0.3, 0.31]] {
        sheet([l, r], [near, far], 0.011, 0xe6e4e2);
    }
    for k in 0..5 {
        let v = 0.16 + f64::from(k) * 0.07;
        sheet([0.13, 0.3 - f64::from(k % 2) * 0.05], [v, v + 0.012], 0.011, 0xcfcccd);
    }
}
/// An ivory case with masks and water let into the wall.
fn relief(s: &Spot) {
    let title = print(s.b, "Line 8 relief case", 512., 96., 0.95, |p| {
        rect(p, "#e4e2da", 0., 0., 512., 96.);
        write(p, "인명구조기구", 256., 50., 58., 480., "#2f3f8f", 700);
    });
    s.block(Mat::PAINT, [0., 0.98, 0.], [1.3, 1.56, 0.05], 0xe4e2da);
    s.face(title, [0.22, 1.6, 0.054], [0.72, 0.135]);
    s.block(Mat::PAINT, [-0.42, 1.5, 0.05], [0.2, 0.3, 0.004], 0x2c8a55);
    s.block(Mat::RUBBER, [-0.42, 0.86, 0.05], [0.16, 0.6, 0.004], 0x3a3436);
    s.block(Mat::PAINT, [0.22, 0.88, 0.05], [0.68, 1.1, 0.004], 0xcfc4a8);
    for i in 0..12 {
        let (col, row) = (f64::from(i % 4), f64::from(i / 4));
        let color = if i / 4 == 2 { 0xb8332f } else { 0xd9d8d6 };
        s.block(Mat::PAINT, [-0.02 + col * 0.16, 0.5 + row * 0.36, 0.054], [0.13, 0.22, 0.006], color);
    }
}

/// Golden beams in triangles over the red wall, a lamp at every joint. The
/// real ones rise through two storeys round a skylight.
fn lattice(s: &Spot) {
    const PITCH: f64 = 0.7;
    const RISE: f64 = 0.68;
    const OUT: f64 = 0.14;
    const GOLD: u32 = 0xc08d35;
    let node = |i: i32, j: i32| {
        let u = (f64::from(i) + f64::from(j % 2) / 2.) * PITCH;
        (js::abs(u) < 2.48).then(|| s.point(u, 0.1 + f64::from(j) * RISE, OUT))
    };
    for j in 0..5 {
        for i in -4..=4 {
            let Some(here) = node(i, j) else { continue };
            let lean = j % 2;
            for next in [node(i + lean, j + 1), node(i + lean - 1, j + 1)] {
                if let Some(next) = next.filter(|_| j < 4) {
                    s.b.rod(Mat::PAINT, here, next, 0.035, GOLD, 0.);
                }
            }
            if j > 0
                && let Some(next) = node(i + 1, j)
            {
                s.b.rod(Mat::PAINT, here, next, 0.018, 0x7d5a22, 0.);
            }
            if (1..4).contains(&j) {
                let u = (f64::from(i) + f64::from(lean) / 2.) * PITCH;
                s.block(Mat::LAMP, [u, 0.1 + f64::from(j) * RISE, OUT + 0.036], [0.055, 0.055, 0.02], 0xf1f4ff);
            }
        }
    }
}
/// Rows of discs behind glass that run from green over cream to wine red. The
/// order of the colours is that of the wall, the pattern is our own.
fn discs(s: &Spot) {
    const RAMP: [&str; 8] = ["#3f5a50", "#6d8a72", "#a9b890", "#d8d0a6", "#d9b36c", "#c98a8c", "#a35a72", "#6f2f3f"];
    let key = print(s.b, "Amsa disc wall", 1152., 832., 0.92, |p| {
        rect(p, "#e4dfd2", 0., 0., 1152., 832.);
        for col in 0..18 {
            for row in 0..13 {
                let step = (col + (row * 5 + col * 3) % 4) * 8 / 21;
                p.set_fill_style(css(RAMP[(step as usize).min(7)]));
                p.begin_path();
                p.arc(32. + f64::from(col) * 64., 32. + f64::from(row) * 64., 29. - f64::from((col + row) % 3) * 3., 0., PI * 2.);
                p.fill();
            }
        }
    });
    s.block(Mat::STEEL, [0., 1.4, 0.], [2.28, 1.66, 0.03], 0xd9dbda);
    s.face(key, [0., 1.4, 0.034], [2.2, 1.589]);
}

/// The red pillar with two buttons and an extinguisher.
fn sos_pillar(s: &Spot) {
    let front = print(s.b, "Line 8 emergency pillar", 160., 960., 0.98, |p| {
        rect(p, "#c4212b", 0., 0., 160., 960.);
        write(p, "비상", 80., 52., 56., 140., "#fff", 700);
        rect(p, "#4a4d50", 88., 120., 48., 430.);
        for y in [190., 330., 470.] {
            rect(p, "#e9e6e0", 100., y, 24., 24.);
        }
        handset(p, 40., 230., 0.6);
        rect(p, "#fff", 62., 700., 40., 96.);
        rect(p, "#fff", 74., 676., 16., 26.);
        rect(p, "#fff", 46., 672., 44., 9.);
        write(p, "소화기", 80., 840., 34., 130., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1., 0.02], [0.34, 2., 0.2], 0xc4212b);
    s.face(front, [0., 1., 0.225], [0.33, 1.98]);
}
/// A red photograph booth with a black curtain.
fn photo_booth(s: &Spot) {
    let title = print(s.b, "Line 8 photograph booth", 512., 160., 1.02, |p| {
        rect(p, "#c4212b", 0., 0., 512., 160.);
        write(p, "즉석 사진", 256., 82., 92., 460., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1., 0.02], [1.18, 1.94, 0.74], 0xc4212b);
    s.face(title, [0., 1.8, 0.766], [0.86, 0.269]);
    s.block(Mat::RUBBER, [0.24, 1.14, 0.76], [0.6, 0.96, 0.012], 0x1d1c1f);
    for k in 0..6 {
        s.block(Mat::RUBBER, [f64::from(k) * 0.1 - 0.01, 1.14, 0.772], [0.04, 0.96, 0.012], 0x2b292d);
    }
    s.block(Mat::PAINT, [-0.32, 1.2, 0.76], [0.36, 0.7, 0.006], 0xe9e7e5);
    s.block(Mat::PAINT, [-0.32, 1.44, 0.766], [0.34, 0.16, 0.003], 0x2e4b8f);
    s.block(Mat::RUBBER, [-0.32, 0.6, 0.76], [0.16, 0.12, 0.006], 0x26282b);
}
/// The steel box with sand for icy steps.
fn sand_box(s: &Spot) {
    s.block(Mat::RUBBER, [0., 0.05, 0.06], [1.1, 0.1, 0.44], 0x5b5f61);
    s.block(Mat::STEEL, [0., 0.4, 0.02], [1.16, 0.6, 0.54], 0xb4b8b9);
    s.block(Mat::STEEL, [0., 0.72, 0.], [1.2, 0.04, 0.6], 0xc9cccd);
    s.block(Mat::PAINT, [0., 0.5, 0.56], [0.3, 0.14, 0.004], 0xe9ebec);
}
