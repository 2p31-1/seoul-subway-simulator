//! More of the underground stations of Line 1 between Seoul Station and
//! Cheongnyangni, beside line1_jongno_sites.rs and line1_east_sites.rs. Colours
//! and parts are read off the photographs named at each piece. Places and sizes
//! are estimates, and what the prints show is our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::line2_halls::{Side, Upper};
use crate::canvas::{Pen, hex};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};
use crate::scene::station_plaques::{INK, WHITE as PALE, pill, text};
use crate::scene::subway_entrances::Entrance;

/// Bays of the platform walls in station.rs.
const BAY: f64 = 4.7;
/// Washed grit without joints.
const GRIT: Mat = mat("post-stone");

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

/// Jongno 3-ga: a flat pillar of washed grit in the brick, with a square name
/// board on it and a steel pipe on either side (41364). It takes the bay that
/// station.rs leaves empty, away from the stairs.
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) || id != "130" {
        return;
    }
    let &Side { a, z, x, sign, floor, ceiling, centre, half, .. } = side;
    let end = js::floor((half - 3.) / BAY) as i32;
    let empty = |n: &i32| (n + end) % 10 == 7 && (n + end) % 3 != 1 && !(-4..=2).contains(n);
    let top = floor + ceiling;
    for n in (-end..=end).filter(empty) {
        let d = centre + f64::from(n) * BAY;
        if d - 2. < a || d + 2. > z {
            continue;
        }
        finish_materials(&b.kit);
        b.box_(GRIT, d, x + sign * 0.03, (floor + top) / 2., 0.06, top - floor, 1.04, 0xb9a98f);
        for o in [-0.62, 0.62] {
            b.box_(Mat::STEEL, d + o, x + sign * 0.045, (floor + top) / 2., 0.07, top - floor, 0.07, 0xa9adae);
        }
        let key = square_board(b, id, sign > 0.);
        b.box_(Mat::STEEL, d, x + sign * 0.075, 2.49, 0.03, 0.68, 1.02, 0x31407f);
        b.face(key, d, x + sign * 0.092, 2.49, 0.99, 0.65, sign * HALF, WHITE, 0.);
    }
}
/// `ahead` on the wall to the left of the trains of this course. Whoever faces
/// the wall has the next station on the right.
fn square_board(b: &Batch, id: &str, ahead: bool) -> Mat {
    let stations = &b.course.stations;
    let at = stations.iter().position(|s| s.stop.code == id);
    let near = |step: usize, on: bool| at.and_then(|i| if on { i.checked_add(step) } else { i.checked_sub(step) }).and_then(|i| stations.get(i));
    let (last, next) = (near(1, !ahead), near(1, ahead));
    let name = format!("Jongno pillar board {}", next.map_or("", |s| &s.stop.code));
    print(b, &name, 512., 336., 0.95, |p| {
        let navy = hex(0x2b4a8f);
        p.set_fill_style(hex(0xf1f1ee));
        p.fill_rect(0., 0., 512., 336.);
        if let Some(own) = at.and_then(|i| stations.get(i)) {
            pill(p, 104., 28., 60., 60., 30., navy);
            text(p, &own.stop.code, 134., 59., 27., 52., PALE, 600, false);
            text(p, &own.stop.name, 292., 60., 58., 230., INK, 700, false);
            text(p, &own.stop.en, 256., 118., 25., 300., INK, 600, false);
        }
        p.set_fill_style(navy);
        p.fill_rect(40., 191., 424., 3.);
        p.begin_path();
        p.move_to(480., 192.5);
        p.line_to(460., 182.);
        p.line_to(460., 203.);
        p.fill();
        for x in [128., 256., 384.] {
            pill(p, x - 7., 185., 14., 14., 7., navy);
        }
        for (x, stop) in [(128., last), (384., next)] {
            if let Some(s) = stop {
                text(p, &s.stop.name, x, 244., 36., 200., INK, 600, false);
                text(p, &s.stop.en, x, 286., 18., 200., INK, 500, false);
            }
        }
    })
}

/// City Hall: a slab of grey granite on two upright ones, by the wall (28633,
/// 35387). `d` and `x` are its middle.
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    if !ours(b) || id != "132" {
        return false;
    }
    finish_materials(&b.kit);
    let stone = 0x9d9a97;
    b.box_(GRIT, d, x, f + 0.41, 0.4, 0.08, 1.7, stone);
    for o in [-0.81, 0.81] {
        b.box_(GRIT, d + o, x, f + 0.185, 0.4, 0.37, 0.08, stone);
    }
    // The yellow sticker.
    b.box_(Mat::PAINT, d, x, f + 0.452, 0.07, 0.004, 0.34, 0xdcb92e);
    b.face(Mat::SHADOW, d, x, f + 0.03, 1., 2.3, 0., 0xffffff, -HALF);
    true
}

/// Seoul Station: a dark case with yellow corners all round a column, a screen
/// in its front and its back (791). Called for the clear columns of the middle
/// row, as `island` in line1_jongno_sites.rs, whose coolers begin at the
/// seventh.
pub fn island(b: &Batch, id: &str, [i, count]: [f64; 2], [d, x, f]: [f64; 3]) {
    if !ours(b) || id != "133" {
        return;
    }
    // Benches, machines and maps stand after other columns than these.
    let taken = |i: f64| i % 3. == 1. || i % 5. == 0. || i % 4. == 2.;
    let way = if i < count { -1. } else { 1. };
    if js::range(3., 7.).map(|k| count + way * k).find(|i| !taken(*i)) != Some(i) {
        return;
    }
    const TALL: f64 = 2.2;
    // Half of the case and of its flat sides.
    const OUT: f64 = 0.76;
    const FLAT: f64 = 0.54;
    let body = 0x4b4b50;
    b.box_(Mat::PAINT, d, x, f + TALL / 2., OUT * 2., TALL, FLAT * 2., body);
    b.box_(Mat::PAINT, d, x, f + TALL / 2. - 0.003, FLAT * 2., TALL - 0.006, OUT * 2., body);
    // A small square post, turned by half a right angle, bevels each corner.
    let q = (OUT - FLAT) * js::sqrt(2.);
    for u in [-FLAT, FLAT] {
        for v in [-FLAT, FLAT] {
            b.box_r(Mat::PAINT, d + u, x + v, f + 0.985, q, 1.97, q, 0x5c5a5e, PI / 4., 0., 0.);
            b.box_r(Mat::PAINT, d + u, x + v, f + 2.09, q + 0.012, 0.236, q + 0.012, 0xe0b21e, PI / 4., 0., 0.);
        }
    }
    let screen = print(b, "Seoul Station case screen", 320., 640., 1.1, case_screen);
    let head = print(b, "Seoul Station case head", 128., 128., 0.9, |p| {
        p.set_fill_style(hex(0x4b4b50));
        p.fill_rect(0., 0., 128., 128.);
        p.set_stroke_style(PALE);
        p.set_line_width(7.);
        p.begin_path();
        p.arc(64., 64., 48., 0., PI * 2.);
        p.stroke();
        text(p, "i", 64., 66., 76., 60., PALE, 700, false);
    });
    for (s, yaw) in [(-1., 0.), (1., PI)] {
        b.box_(Mat::RUBBER, d + s * OUT, x, f + 1.04, 0.92, 1.72, 0.02, 0x141518);
        b.face(screen, d + s * (OUT + 0.012), x, f + 1.02, 0.72, 1.44, yaw, WHITE, 0.);
        b.face(head, d + s * (OUT + 0.003), x, f + 2.05, 0.23, 0.23, yaw, WHITE, 0.);
    }
    b.face(Mat::SHADOW, d, x, f + 0.028, 2.2, 2.2, 0., 0xffffff, -HALF);
}
fn case_screen(p: &Pen) {
    for i in js::range(0., 32.) {
        p.set_fill_style(hex(0x8fd0ea + (i as u32 / 4) * 0x050301));
        p.fill_rect(0., i * 20., 320., 21.);
    }
    text(p, "역 안내", 160., 70., 54., 260., INK, 700, false);
    text(p, "Station guide", 160., 120., 26., 240., INK, 500, false);
    // Lines of the plan of a station.
    for (i, color) in [0x2b4a8f, 0x3a93c9, 0xe0b21e].into_iter().enumerate() {
        let y = 180. + i as f64 * 110.;
        pill(p, 28., y, 264., 88., 14., PALE);
        pill(p, 44., y + 20., 48., 48., 24., hex(color));
        p.set_fill_style(hex(0x8a9298));
        p.fill_rect(112., y + 24., 156., 10.);
        p.fill_rect(112., y + 50., 104., 10.);
    }
    p.set_fill_style(hex(0x4f9fc6));
    p.fill_rect(0., 560., 320., 80.);
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    match id {
        "125" => herb_wall(b, upper),
        "127" => frames(b, upper),
        "128" => bronze(b, upper),
        "131" => show_cases(b, upper),
        _ => {}
    }
}
/// Jegidong: a yellow-green wall with notices below an orange canopy with
/// lamps and the ends of its beams (40129). It stands before the bay of posters
/// that hall_plans.json keeps free on the right wall, and covers them.
fn herb_wall(b: &Batch, upper: &Upper) {
    let (y, wall) = (upper.hall.y, upper.hall.right);
    // Middle of that bay, after the shutter.
    let d = upper.hall.gate + 10.35;
    let half = 1.45;
    if (upper.bare)(d, 0.1, 1) || d + half > upper.hall.z - 5.2 || upper.top - y < 2.7 {
        return;
    }
    let near = upper.posts.iter().filter(|p| js::abs(p[0] - d) < half + p[2] + 0.1).map(|p| wall - p[1] - p[2] - 0.08);
    let deep = near.fold(1.1, js::min);
    if deep < 0.4 {
        return;
    }
    b.box_(Mat::BASE, d, wall - 0.07, y + 1.27, 0.14, 2.54, half * 2., 0xa9b13a);
    b.box_(Mat::BASE, d, wall - 0.075, y + 0.07, 0.15, 0.14, half * 2. + 0.01, 0x3b3a38);
    // The canopy, pale below, and the beams that look out under it.
    b.box_(Mat::BASE, d, wall - deep / 2., y + 2.61, deep, 0.13, half * 2. + 0.12, 0xd97a2b);
    b.box_(Mat::BASE, d, wall - deep / 2., y + 2.54, deep - 0.12, 0.012, half * 2., 0xefe4cf);
    let n = 9.;
    for i in js::range(0., n) {
        let at = d + (i - (n - 1.) / 2.) * (half * 2. - 0.2) / (n - 1.);
        b.box_(Mat::BASE, at, wall - 0.23, y + 2.47, 0.18, 0.12, 0.11, 0xb8561f);
    }
    if deep > 0.7 {
        for i in js::range(0., 4.) {
            b.box_(Mat::LAMP, d + (i - 1.5) * 0.68, wall - deep + 0.28, y + 2.532, 0.13, 0.012, 0.13, 0xfff1d2);
        }
    }
    let title = print(b, "Jegidong notice title", 640., 64., 0.9, |p| {
        p.set_fill_style(hex(0xa9b13a));
        p.fill_rect(0., 0., 640., 64.);
        text(p, "우리 동네 건강 이야기", 320., 34., 44., 600., hex(0x5b3a1e), 700, false);
    });
    b.face(title, d, wall - 0.143, y + 2.24, 2., 0.2, -HALF, WHITE, 0.);
    for i in 0..4 {
        let key = print(b, &format!("Jegidong notice {i}"), 180., 256., 0.95, |p| notice(p, i));
        let at = d + (f64::from(i) - 1.5) * 0.66;
        b.box_(Mat::STEEL, at, wall - 0.15, y + 1.62, 0.02, 0.78, 0.56, 0xc3c6c4);
        b.face(key, at, wall - 0.163, y + 1.62, 0.52, 0.74, -HALF, WHITE, 0.);
    }
}
fn notice(p: &Pen, i: i32) {
    let tone = [0xe48a9c, 0xe9a4b4, 0xc9b3d6, 0xe6b566][i as usize % 4];
    p.set_fill_style(hex(0xf6efe6));
    p.fill_rect(0., 0., 180., 256.);
    p.set_fill_style(hex(tone));
    p.fill_rect(0., 0., 180., 46.);
    p.fill_rect(16., 208., 148., 30.);
    p.begin_path();
    p.arc(90., 104., 34., 0., PI * 2.);
    p.fill();
    p.set_fill_style(hex(0x9a938b));
    for k in js::range(0., 4.) {
        p.fill_rect(24., 152. + k * 13., 132. - k * 18., 5.);
    }
}
/// Dongmyo: a row of framed sheets over a low facing of brown marble (26918).
fn frames(b: &Batch, upper: &Upper) {
    let (y, wall) = (upper.hall.y, upper.hall.left);
    let half = 1.7;
    // Past the map of the network.
    let d = upper.hall.gate + 13.75;
    if d + half > upper.hall.z - 0.4 || !(upper.bare)(d, half, 0) {
        return;
    }
    finish_materials(&b.kit);
    let stone = Wall::Marble;
    let high = y + 0.95;
    b.box_(Mat::BASE, d, wall + 0.025, (y + high) / 2., 0.05, high - y - 0.01, half * 2. - 0.01, 0x6d584e);
    let face = [P(wall + 0.06, y), P(wall + 0.06, high), P(wall, high)];
    b.sweep(stone.material(), d - half, d + half, &face, 0x9c8072, stone.pitch(), 3.2);
    for i in 0..3 {
        let key = print(b, &format!("Dongmyo framed sheet {i}"), 256., 256., 0.95, |p| framed_sheet(p, i));
        let at = d + (f64::from(i) - 1.) * 1.1;
        b.box_(Mat::STEEL, at, wall + 0.03, y + 1.6, 0.06, 1.02, 1.02, 0xb4b8ba);
        b.face(key, at, wall + 0.064, y + 1.6, 0.94, 0.94, HALF, WHITE, 0.);
    }
}
fn framed_sheet(p: &Pen, i: i32) {
    p.set_fill_style(hex(0xdbe6d8));
    p.fill_rect(0., 0., 256., 256.);
    // Blocks between the streets of a plan.
    let rng = random(26918. + f64::from(i));
    for u in 0..5 {
        for v in 0..5 {
            p.set_fill_style(hex([0xb9cfb4, 0xc7d8c0, 0xa9c4ab, 0xd9d8c2][(rng.next() * 4.) as usize % 4]));
            p.fill_rect(10. + f64::from(u) * 48., 10. + f64::from(v) * 48., 32. + rng.next() * 10., 32. + rng.next() * 10.);
        }
    }
    p.set_fill_style(hex(0xc0482f));
    p.fill_rect(118., 118., 14., 14.);
}
/// Dongdaemun: sheets of brown metal on the wall beside the stairs down to the
/// platforms (21111, 32803). The dark panel at their end is the `guide` of
/// concourse.json.
fn bronze(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let [from, to] = [hall.well[0] + 0.1, hall.well[1] + 0.28];
    let (low, top) = (hall.y + 0.13, upper.top - 0.02);
    if to - from < 1.5 {
        return;
    }
    // The wall nearer to each flight, as for that panel.
    for (wall, s) in [(hall.left, 1.), (hall.right, -1.)] {
        if !hall.flights.iter().any(|f| (f.x - hall.left < hall.right - f.x) == (s > 0.)) {
            continue;
        }
        let x = wall + s * 0.02;
        b.sweep(Mat::STEEL, from, to, &[P(x, low), P(x, top)], 0x93705a, 1., 3.2);
        let n = js::max(1., js::round((to - from) / 1.6));
        for i in js::range_to(0., n) {
            b.box_(Mat::BASE, from + (to - from) * i / n, x, (low + top) / 2., 0.006, top - low, 0.012, 0x4c382c);
        }
        for h in [0.95, 1.85] {
            b.box_(Mat::BASE, (from + to) / 2., x, hall.y + h, 0.006, 0.012, to - from, 0x4c382c);
        }
    }
}
/// Jonggak: two show cases in steel frames with a strip of stone relief between
/// them and two small doors beside (38925). They are on the wall behind the
/// stairs.
fn show_cases(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    if hall.rear.is_some() || hall.right - hall.left < 8. {
        return;
    }
    let (y, mid) = (hall.y, (hall.left + hall.right) / 2.);
    let part = |key: Mat, [u, h, out]: [f64; 3], [wide, high, deep]: [f64; 3], color: u32| {
        b.box_(key, hall.a + out + deep / 2., mid + u, y + h, wide, high, deep, color);
    };
    // Seen from the gates, the narrow case is on the left: x runs to its left.
    for (u, wide) in [(1.02, 1.), (-0.72, 1.5)] {
        part(Mat::STEEL, [u, 1.32, 0.], [wide, 2., 0.09], 0xb1ada2);
        part(Mat::BASE, [u, 1.32, 0.09], [wide - 0.16, 1.84, 0.008], 0x39423d);
        part(Mat::GLASS, [u, 1.32, 0.11], [wide - 0.16, 1.84, 0.01], 0x8fa39a);
        part(Mat::LAMP, [u, 2.2, 0.098], [wide - 0.3, 0.03, 0.012], 0xf4f1de);
    }
    // A yellow sheet inside the narrow one.
    part(Mat::BASE, [0.86, 1.2, 0.099], [0.4, 1., 0.006], 0xd2b42c);
    let rng = random(38925.);
    for i in js::range(0., 9.) {
        let color = [0x8f9695, 0xa58d80, 0x76838a][(rng.next() * 3.) as usize % 3];
        part(Mat::BASE, [0.275, 0.42 + i * 0.225, 0.], [0.44, 0.215, 0.03 + rng.next() * 0.04], color);
    }
    part(Mat::STEEL, [-2.15, 1.55, 0.], [0.66, 0.82, 0.04], 0xb7babb);
    part(Mat::STEEL, [-2.15, 0.62, 0.], [0.46, 0.32, 0.04], 0xb7babb);
    part(Mat::RUBBER, [-1.9, 1.5, 0.04], [0.03, 0.09, 0.01], 0x2b2d2f);
}

pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK {
        return;
    }
    match (e.station, e.exit) {
        ("서울역", "1") => oval_roof(b, s),
        ("종각", "6") => dark_posts(b, e, s),
        _ => {}
    }
}
/// Exit 6 of Jonggak: square posts of dark granite at the ends of both walls
/// and a grey plate for the wheelchair lift on one of them (27096).
fn dark_posts(b: &Batch, e: &Entrance, s: &Site) {
    let front = -e.length / 2.;
    for side in [-1., 1.] {
        let u = side * (e.width / 2. - 0.13);
        (s.block)(Mat::BASE, u, 0.54, front + 0.2, 0.42, 1.08, 0.46, 0x3a3c3e);
        (s.block)(Mat::BASE, u, 1.095, front + 0.2, 0.45, 0.04, 0.49, 0x4d5052);
    }
    let key = print(b, "Jonggak wheelchair plate", 128., 320., 0.9, |p| {
        p.set_fill_style(hex(0x74808a));
        p.fill_rect(0., 0., 128., 320.);
        p.set_stroke_style(PALE);
        p.set_line_width(9.);
        p.begin_path();
        p.arc(58., 118., 28., 0.3, PI * 1.35);
        p.stroke();
        p.begin_path();
        p.move_to(54., 60.);
        p.line_to(58., 104.);
        p.line_to(86., 104.);
        p.line_to(96., 136.);
        p.stroke();
        text(p, "휠체어", 64., 208., 32., 112., PALE, 700, false);
        text(p, "리프트", 64., 246., 32., 112., PALE, 700, false);
    });
    // On the right of somebody walking in.
    (s.block)(key, -(e.width / 2. - 0.13), 0.62, front - 0.038, 0.32, 0.8, 0.012, 0xffffff);
}

/// Half axes of the glass roof over exit 1 of Seoul Station, across the stairs
/// and along them.
const OVAL: [f64; 2] = [6., 8.4];
/// Its posts stand on the paving beside the entrance.
const POSTS: [[f64; 2]; 6] = [[-3.1, -4.6], [3.1, -4.6], [-3.3, 0.], [3.3, 0.], [-3.1, 4.6], [3.1, 4.6]];
/// Whether something of this radius would stand below that roof.
pub fn under_oval(e: &Entrance, u: f64, v: f64, radius: f64) -> bool {
    !WEB_LOOK && e.station == "서울역" && e.exit == "1" && js::hypot(&[u / (OVAL[0] + radius), v / (OVAL[1] + radius)]) < 1.
}
/// A flat oval dish of glass on a deep net of pale tubes, carried by round posts
/// that branch into it (26306, 26710, 28277). Seats round the posts are steel
/// hoops on concrete.
fn oval_roof(b: &Batch, s: &Site) {
    const PARTS: usize = 20;
    const TUBE: u32 = 0xc3cabd;
    let turn = |i: f64| i * 2. * PI / PARTS as f64;
    // The glass, a little higher in the middle, and the lower layer of the net.
    let upper = |r: f64, i: f64| (s.point)(OVAL[0] * r * js::cos(turn(i)), 4.95 - 0.3 * r * r, OVAL[1] * r * js::sin(turn(i)));
    let low = |r: f64| 3.75 + 0.55 * r * r;
    let lower = |r: f64, i: f64| (s.point)(OVAL[0] * r * js::cos(turn(i)), low(r), OVAL[1] * r * js::sin(turn(i)));
    let rings = [0.05, 0.36, 0.68, 1.];
    let deep = [0.2, 0.52, 0.84];
    for i in js::range(0., PARTS as f64) {
        for pair in rings.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            b.quad(Mat::GLASS, upper(p, i), upper(q, i), upper(q, i + 1.), upper(p, i + 1.), 0x9dbfb0, 1.);
            b.rod(Mat::PAINT, upper(p, i), upper(q, i), 0.04, TUBE, 0.);
        }
        for r in &rings[1..] {
            b.rod(Mat::PAINT, upper(*r, i), upper(*r, i + 1.), if *r == 1. { 0.08 } else { 0.04 }, TUBE, 0.);
        }
        for (k, &r) in deep.iter().enumerate() {
            // Each lower corner lies between four of the upper ones.
            let foot = lower(r, i + 0.5);
            b.rod(Mat::PAINT, foot, lower(r, i + 1.5), 0.04, TUBE, 0.);
            b.rod(Mat::PAINT, foot, upper(rings[k + 1], i), 0.032, TUBE, 0.);
            b.rod(Mat::PAINT, foot, upper(rings[k + 1], i + 1.), 0.032, TUBE, 0.);
            if k > 0 {
                b.rod(Mat::PAINT, foot, upper(rings[k], i), 0.032, TUBE, 0.);
                b.rod(Mat::PAINT, foot, upper(rings[k], i + 1.), 0.032, TUBE, 0.);
            }
        }
    }
    for [u, v] in POSTS {
        let foot = (s.ground)(u, v);
        let head = 2.75;
        b.rod(Mat::PAINT, (s.point)(u, foot - 0.3, v), (s.point)(u, head, v), 0.16, 0xd3d5cf, 0.);
        b.rod(Mat::CEMENT, (s.point)(u, foot - 0.3, v), (s.point)(u, foot + 0.28, v), 0.4, 0xa39e97, 0.);
        for [p, q] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
            // One hoop on each side of the post.
            let at = |out: f64, along: f64, h: f64| (s.point)(u + p * out + q * along, foot + h, v + q * out + p * along);
            for along in [-0.2, 0.2] {
                b.rod(Mat::STEEL, at(0.3, along, 0.26), at(0.36, along, 0.58), 0.022, 0xb9bdbe, 0.);
            }
            b.rod(Mat::STEEL, at(0.36, -0.2, 0.58), at(0.36, 0.2, 0.58), 0.022, 0xb9bdbe, 0.);
            let (x, z) = (u + (p + q) * 1.05, v + (p - q) * 1.05);
            let r = js::min(1., js::hypot(&[x / OVAL[0], z / OVAL[1]]));
            b.rod(Mat::PAINT, (s.point)(u, head - 0.1, v), (s.point)(x, low(r), z), 0.055, 0xd3d5cf, 0.);
        }
    }
}
