//! What photographs of Line 4 between Daeyami and Oido show beyond the shared
//! parts: shapes and bands on the ceilings of the halls, loose coloured tiles low
//! on their walls, seats round the columns, machines, booths before the fronts and
//! the roof over exit 2 of Oido. From Hanyang University at Ansan on, the
//! Suin-Bundang Line calls at the same stations and shows the same. The kit is
//! that of k1n_survey.rs. Colours and kinds of things are read off the photographs
//! named at each piece. Places and sizes are estimates. Words and pictures are our
//! own.
use super::ansan_line::station_key;
use super::canopies::vendors;
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::k4_south::blue_board;
use super::k4_survey::photo_booth;
use super::line2_halls::Upper;
use super::station_yard::Yard;
use crate::geom::color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{CEILING, CEILING_PITCH};
use crate::scene::subway_entrances::Entrance;

/// Number of the station on Line 4, whichever of its two lines the train is of.
fn station<'a>(route: &'a str, id: &'a str) -> Option<&'a str> {
    let (line, id) = station_key(route.get(..2).unwrap_or(route), id);
    (!WEB_LOOK && line == "K4").then_some(id)
}

/// Whether pressed panels with a round dish in each cover the ceiling (41527,
/// 46568; 38605, 38610; 26170, 46500; 26117; 27540, 18720, 46504; 42985, 42987).
pub fn dished(route: &str, id: &str) -> bool {
    station(route, id).is_some_and(|id| matches!(id, "446" | "448" | "450" | "451" | "452" | "453"))
}

/// The entrance by the plaza of Oido, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "오이도" && e.exit == "2"
}
/// A broad gate with a deep box for a roof. It was white (46314, 46315, 46321),
/// now dark ribbed sheets cover the box (32255, 39019).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 3.;
    const HIGH: f64 = 1.5;
    const DARK: u32 = 0x5b6067;
    let block = s.block;
    let room = js::max(0., js::min(0.5, js::min(e.apron[0], e.apron[1]) - 0.3));
    let half = e.width / 2. + room;
    let front = -e.length / 2. - js::max(0., js::min(0.9, e.apron[2] - 0.4));
    let back = e.length / 2. - 0.05;
    let (mid, deep) = ((front + back) / 2., back - front);
    for side in [-1., 1.] {
        let u = side * (half - 0.22);
        block(Mat::BASE, u, LOW / 2., -e.length / 2. + 0.25, 0.44, LOW, 0.5, 0xdcdeda);
        for h in [0.75, 1.5, 2.25] {
            block(Mat::RUBBER, u, h, -e.length / 2. + 0.25, 0.446, 0.012, 0.506, 0x9a9d9b);
        }
    }
    block(Mat::PAINT, 0., LOW + 0.03, mid, half * 2., 0.06, deep, 0x2f3236);
    block(Mat::PAINT, 0., LOW + 0.06 + HIGH / 2., mid, half * 2., HIGH, deep, DARK);
    let ribs = js::round(half * 2. / 0.4);
    for i in js::range_to(0., ribs) {
        let u = (i / ribs - 0.5) * (half * 2. - 0.05);
        block(Mat::PAINT, u, LOW + 0.72 + HIGH / 2., front - 0.02, 0.04, HIGH - 0.62, 0.05, 0x4a4f55);
    }
    for side in [-1., 1.] {
        for i in 0..4 {
            let v = front + (f64::from(i) + 0.5) * deep / 4.;
            block(Mat::PAINT, side * (half + 0.02), LOW + 0.06 + HIGH / 2., v, 0.05, HIGH, 0.04, 0x4a4f55);
        }
    }
    block(Mat::LAMP, 0., LOW - 0.01, mid, 0.5, 0.02, 0.3, 0xfaf8ee);
    blue_board(b, e, s, [LOW + 0.3, front - 0.05], js::min(2.6, half * 2. - 0.1));
}

/// Machines on the platforms. A dark case with orange strips stands at Hanyang
/// University at Ansan (42795, 43020), Ansan (6183, 42993, 54102) and Jeongwang
/// (6181, 42914, 42979), a white drink machine at Choji (24868, 42999, 46503). `i`
/// counts the bays, `at` is the middle of this one, of the platform and its floor.
/// Whether they stand here.
pub fn machines(b: &Batch, (route, id): (&str, &str), [i, bays]: [f64; 2], at: [f64; 3], fence: f64, wide: f64) -> bool {
    // A bay with no board or seat of its own, once near the far end.
    let here = i % 6. == 5. && bays - i > 2. && bays - i <= 8.;
    let Some(id) = station(route, id).filter(|id| here && matches!(*id, "449" | "452" | "453" | "455")) else {
        return false;
    };
    let [d, center, floor] = at;
    let (x, s) = if fence == 0. { (center, 1.) } else { (center + fence * (wide * 0.5 - 0.6), -fence) };
    if id == "452" {
        // One alone stands half a step before the place it is given.
        vendors(b, d + 0.62, x, floor, s, &[0xe6e9ea], false);
    } else {
        kiosk(b, d - 0.32, x, floor, s);
    }
    true
}
/// Two machines in a dark case and a door with an orange strip beside them. The
/// case takes 1.3 m before `d` and 1.95 m behind it.
fn kiosk(b: &Batch, d: f64, x: f64, f: f64, s: f64) {
    const CASE: u32 = 0x4d5359;
    const ORANGE: u32 = 0xe8791f;
    vendors(b, d, x, f, s, &[0x33373b, 0xc3c8ca], false);
    b.box_(Mat::PAINT, d + 0.325, x, f + 1.98, 0.86, 0.2, 3.25, CASE);
    b.box_(Mat::PAINT, d - 1.27, x, f + 0.94, 0.86, 1.88, 0.06, CASE);
    b.box_(Mat::PAINT, d + 1.6, x, f + 0.94, 0.86, 1.88, 0.7, CASE);
    b.box_(Mat::PAINT, d + 1.68, x + s * 0.435, f + 1.04, 0.012, 2.06, 0.24, ORANGE);
    for (end, o) in [(d - 1.3, -1.), (d + 1.95, 1.)] {
        b.box_(Mat::PAINT, end + o * 0.006, x, f + 1.04, 0.42, 2.06, 0.012, ORANGE);
    }
}

/// Things before a station front. `t` runs along it, `wanted` is its side for
/// rising numbers and `recess` the place of the wall at street level. Which exit
/// some of them stand at is an estimate.
pub fn yard(y: &Yard, (route, id): (&str, &str), wanted: f64, recess: f64) {
    let Some(id) = station(route, id) else { return };
    let near = recess + 0.75;
    // Clear of the road and of the side tracks.
    let free = |t: f64, o: f64| y.reach(t, 0.6, o + 1.) > o + 0.9;
    match (id, wanted < 0.) {
        // 38614, 46570.
        ("447", true) if free(0.4, near) => booth(y, 0.4, near, 1.3, "무인 민원 발급"),
        ("448", side) => {
            // 38604.
            if side && free(-37.4, near) {
                booth(y, -37.4, near, 1.6, "무인 민원 발급");
            }
            // 42730.
            if side && free(12.6, 11.5) {
                pillar(y, 12.6, 11.5);
            }
        }
        ("450", true) => {
            // 28419.
            if free(-14.4, near) {
                booth(y, -14.4, near, 2.4, "365 현금 코너");
            }
            // 43008.
            for t in [12.6, 13.55] {
                if free(t, 8.4) {
                    phone_box(y, t, 8.4);
                }
            }
        }
        // 25983, 26061.
        ("451", true) if free(11., 14.4) && free(25., 14.4) => bicycles(y, [11., 25.], 14.4),
        // 46321, 53699.
        ("456", true) if free(8.6, 2.6) => kiosk(y.b, y.d + 8.6 * y.dir, y.x + y.s * 2.6, y.ground(8.6, 2.6), y.s),
        _ => {}
    }
}
/// A block before the front: along it, out from it and above the paving there.
fn stand(y: &Yard, key: Mat, [t, o, h]: [f64; 3], [along, tall, deep]: [f64; 3], foot: f64, tone: u32) {
    y.b.box_(key, y.d + t * y.dir, y.x + y.s * o, foot + h, deep, tall, along, tone);
}
/// A blue cabin with dark panes that people step into.
fn booth(y: &Yard, t: f64, o: f64, wide: f64, text: &str) {
    const BLUE: u32 = 0x2f73c4;
    let foot = y.ground(t, o);
    let part = |key: Mat, u: f64, out: f64, h: f64, size: [f64; 3], tone: u32| stand(y, key, [t + u, o + out, h], size, foot, tone);
    part(Mat::PAINT, 0., 0., 0.06, [wide, 0.12, 1.2], 0xb9bcbb);
    part(Mat::PAINT, 0., 0., 2.12, [wide, 0.36, 1.2], BLUE);
    part(Mat::PAINT, 0., -0.57, 1., [wide, 1.9, 0.06], 0xe3e6e6);
    for k in [-1., 1.] {
        part(Mat::PAINT, k * (wide / 2. - 0.05), 0.54, 1.03, [0.1, 1.84, 0.12], BLUE);
        part(Mat::GLASS, k * (wide / 2. - 0.03), 0., 1.03, [0.03, 1.82, 1.], 0x3a4650);
    }
    part(Mat::GLASS, 0., 0.55, 1.03, [wide - 0.2, 1.82, 0.02], 0x55636c);
    part(Mat::STEEL, 0., 0.56, 1.03, [0.05, 1.82, 0.04], 0xb4babc);
    part(Mat::PAINT, 0., 0.562, 1.06, [wide - 0.2, 0.2, 0.01], 0xe9ecec);
    part(Mat::PAINT, 0., -0.3, 0.72, [0.6, 1.2, 0.4], 0xc3c8ca);
    let key = print(y.b, &format!("Ansan booth {text}"), 768., 128., 1., |p| {
        rect(p, "#2f73c4", 0., 0., 768., 128.);
        write(p, text, 384., 66., 78., 700., "#fff", 700);
    });
    let width = js::min(1.5, wide - 0.1);
    y.b.face(key, y.d + t * y.dir, y.x + y.s * (o + 0.606), foot + 2.12, width, width / 6., y.s * HALF, WHITE, 0.);
}
/// Sangnoksu: a dark upright plate with a map of the square.
fn pillar(y: &Yard, t: f64, o: f64) {
    let foot = y.ground(t, o);
    stand(y, Mat::PAINT, [t, o, 1.25], [1., 2.5, 0.16], foot, 0x34383b);
    let key = print(y.b, "Sangnoksu square plan", 320., 768., 0.95, |p| {
        rect(p, "#34383b", 0., 0., 320., 768.);
        write(p, "상록수역 광장", 160., 150., 40., 290., "#f2f3f1", 700);
        for i in 0..4 {
            let (x, y) = (24. + f64::from(i % 2) * 140., 226. + f64::from(i / 2) * 56.);
            rect(p, "#c4473f", x, y, 34., 34.);
            rect(p, "#c9cccb", x + 44., y + 12., 78., 9.);
        }
        rect(p, "#dfe5d8", 24., 366., 272., 150.);
        rect(p, "#8fb37a", 40., 392., 96., 100.);
        rect(p, "#b9c4cc", 156., 392., 124., 40.);
        rect(p, "#d8b06a", 156., 446., 124., 46.);
        for i in 0..6 {
            rect(p, "#9da1a1", 24., 556. + f64::from(i) * 26., 230. - f64::from(i % 3) * 30., 8.);
        }
    });
    for k in [-1., 1.] {
        y.b.face(key, y.d + t * y.dir, y.x + y.s * (o + k * 0.085), foot + 1.28, 0.94, 2.26, k * y.s * HALF, WHITE, 0.);
    }
}
/// Jungang: an open telephone box in teal.
fn phone_box(y: &Yard, t: f64, o: f64) {
    const TEAL: u32 = 0x74bdb4;
    let foot = y.ground(t, o);
    stand(y, Mat::PAINT, [t, o, 0.03], [0.9, 0.06, 0.9], foot, 0x7d4a40);
    stand(y, Mat::PAINT, [t, o, 2.14], [0.9, 0.28, 0.9], foot, 0xd3dcda);
    for (u, v) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
        stand(y, Mat::PAINT, [t + u, o + v, 1.03], [0.06, 1.95, 0.06], foot, TEAL);
    }
    for k in [-1., 1.] {
        stand(y, Mat::GLASS, [t + k * 0.42, o, 1.25], [0.02, 1.4, 0.78], foot, 0xc4d6d6);
        stand(y, Mat::PAINT, [t + k * 0.42, o, 0.5], [0.04, 0.06, 0.78], foot, TEAL);
    }
    stand(y, Mat::STEEL, [t, o - 0.36, 0.6], [0.3, 1.2, 0.12], foot, 0xb4babc);
    stand(y, Mat::PAINT, [t, o - 0.3, 1.4], [0.34, 0.5, 0.2], foot, 0x9ba3a5);
    stand(y, Mat::RUBBER, [t - 0.1, o - 0.18, 1.42], [0.07, 0.26, 0.05], foot, 0x22262a);
}
/// Gojan: a curved shelter on bent posts with a row of bicycles below it.
fn bicycles(y: &Yard, [from, to]: [f64; 2], o: f64) {
    let b = y.b;
    let bays = js::max(1., js::round((to - from) / 3.5));
    let line = |i: f64| from + (to - from) * i / bays;
    let at = |t: f64, out: f64, h: f64| b.coord(y.d + t * y.dir, y.x + y.s * (o + out), y.ground(t, o) + h);
    const ARC: [[f64; 2]; 5] = [[1.1, 0.], [1.12, 1.5], [0.85, 2.15], [0.2, 2.42], [-1., 2.3]];
    for i in js::range_to(0., bays) {
        for pair in ARC.windows(2) {
            b.rod(Mat::PAINT, at(line(i), pair[0][0], pair[0][1]), at(line(i), pair[1][0], pair[1][1]), 0.04, 0x9ba19f, 0.);
        }
    }
    for i in js::range(0., bays) {
        for pair in ARC[2..].windows(2) {
            let corner = |t: f64, k: usize| at(t, pair[k][0], pair[k][1] + 0.05);
            super::k7_survey::both(
                b,
                Mat::PAINT,
                [corner(line(i), 0), corner(line(i + 1.), 0), corner(line(i + 1.), 1), corner(line(i), 1)],
                0x6f7a7c,
            );
        }
        b.rod(Mat::PAINT, at(line(i), 0.5, 0.4), at(line(i + 1.), 0.5, 0.4), 0.03, 0x9ba19f, 0.);
    }
    const R: f64 = 0.31;
    const PARTS: usize = 10;
    let count = js::floor((to - from - 0.6) / 0.62);
    for i in js::range(0., count) {
        let k = i as usize;
        // Some places are free.
        if k % 7 == 3 {
            continue;
        }
        let t = from + 0.5 + i * 0.62;
        let tone = [0x3f6fa8, 0xb9443a, 0x2e3236, 0xc9a23a, 0xb9bfc0, 0x4f8a5a][k * 5 % 6];
        for hub in [-0.55, 0.5] {
            let rim = |j: usize| {
                let (sin, cos) = js::sin_cos(PI * 2. * j as f64 / PARTS as f64);
                at(t, hub + cos * R, R + 0.02 + sin * R)
            };
            for j in 0..PARTS {
                b.rod(Mat::RUBBER, rim(j), rim(j + 1), 0.018, 0x26292c, 0.);
            }
        }
        for (p, q) in [
            ([0.5, 0.33], [0.24, 0.78]),
            ([0.24, 0.78], [-0.42, 0.82]),
            ([0.05, 0.3], [0.24, 0.78]),
            ([0.05, 0.3], [-0.42, 0.82]),
            ([0.05, 0.3], [0.5, 0.33]),
            ([-0.55, 0.33], [-0.4, 0.98]),
        ] {
            b.rod(Mat::PAINT, at(t, p[0], p[1]), at(t, q[0], q[1]), 0.018, tone, 0.);
        }
        b.rod(Mat::RUBBER, at(t, 0.1, 0.9), at(t, 0.36, 0.9), 0.05, 0x26292c, 0.);
        b.rod(Mat::STEEL, at(t - 0.24, -0.38, 1.), at(t + 0.24, -0.38, 1.), 0.014, 0xaab0b2, 0.);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let Some(id) = station(&b.course.line.code, id).and_then(|id| id.parse::<u32>().ok()) else { return };
    if upper.hall.tall.is_some() || !(447..=456).contains(&id) {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        447 => {
            holes(b, upper);
            // 38616.
            if let Some(s) = walls.slot(Face::Right, 1.6, 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 38617.
            if let Some(s) = walls.slot(Face::Left, 12.6, 1.2) {
                s.doorway(0x8f9a9c, "화장실");
            }
            if let Some(s) = walls.slot(Face::Left, 14.4, 1.8) {
                s.bench(1.7);
            }
            // 38615.
            by_post(b, upper, 0, &[0xb9bdc0]);
        }
        448 => {
            // 30009, 32079, 38605, 38608, 38609.
            for (x, s) in [(walls.left, 1.), (walls.right, -1.)] {
                let q = x + s * 0.03;
                b.sweep(Mat::PAINT, walls.a, walls.z, &[P(x, walls.top - 0.24), P(q, walls.top - 0.24), P(q, walls.top - 0.01)], 0x63b083, 1., 3.2);
            }
            // 38610.
            walls.adjuster(Face::Left, 1.6);
            // 38608.
            if let Some(s) = walls.slot(Face::Right, 1.4, 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 30009.
            if let Some(s) = walls.slot(Face::Right, 3.4, 2.6) {
                s.shop(2.6, "#3a3e43", "편의점", 0xb9bfc0);
            }
            // 38605.
            walls.vending(Face::Left, 13.2, &[0xa9afb2, 0xe6e9ea]);
            // 38609.
            if let Some(s) = walls.slot(Face::End, 0., 1.2) {
                s.doorway(0x8f9a9c, "화장실");
            }
        }
        450 => {
            // 43010, 43011.
            walls.adjuster(Face::Left, 1.6);
            // 42924.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                s.shop(3., "#23262a", "편의점", 0x2b2e32);
            }
            // 54116.
            if let Some(s) = walls.slot(Face::Left, 13., 1.6) {
                photo_booth(b, &s);
            }
            // 43012.
            if let Some(s) = walls.slot(Face::End, 0., 1.2) {
                s.doorway(0x4a4f52, "화장실");
            }
            // 43009; 26170.
            by_post(b, upper, 0, &[0xc3c8ca, 0xaab0b3]);
            by_post(b, upper, 1, &[0xe6d84a]);
        }
        451 => {
            // 26117, 42789, 42922.
            settles(b, upper, 0xd9d3c6, 0xa86a35);
            // 43002.
            walls.adjuster(Face::Left, 1.6);
            // 42789, 42921.
            if let Some(s) = walls.slot(Face::Right, 3.3, 2.6) {
                s.shop(2.6, "#1f2326", "편의점", 0x9fc4cc);
            }
            // 43001, 43003, 43004.
            if let Some(s) = walls.slot(Face::Right, 1.4, 1.2) {
                s.doorway(0x7fb0c8, "고객 지원실");
            }
            walls.vending(Face::Left, 13.2, &[0xe6dc6a, 0xe3d9b4]);
        }
        453 => {
            // 42990.
            if let Some(s) = walls.slot(Face::End, 0., 1.6) {
                photo_booth(b, &s);
            }
            // 42985; 42991.
            if let Some(s) = before_post(b, upper, 0) {
                s.cabinet(0x2b2f33, "#3f9fd8", "현금 인출기");
            }
            if let Some(s) = before_post(b, upper, 1) {
                s.adjuster();
            }
        }
        454 => {
            // 25797, 28802, 44470, 44472.
            for i in 0..6 {
                let d = upper.hall.a + 1.8 + f64::from(i) * 4.8;
                band(b, upper, [d, d + 1.2], [0., 1.], [0xc99aa6, 0x9d95b8][i as usize % 2]);
            }
            for (k, tone) in [(0.24, 0x9d95b8), (0.76, 0xc99aa6)] {
                for i in -1..6 {
                    let d = upper.hall.a + 3. + f64::from(i) * 4.8;
                    band(b, upper, [d, d + 3.6], [k - 0.06, k + 0.06], tone);
                }
            }
            // 28397, 42834, 42980, 42981, 44472.
            loose_tiles(b, upper, &[0.26, 0.47, 0.68], 0.42, &[0x7f9fd0, 0xd8a08c, 0x8fa9d6]);
            // 42982, 42983.
            walls.adjuster(Face::Left, 1.6);
            // 42980.
            walls.vending(Face::Left, 13.2, &[0xb4b9bc, 0x33373b]);
            // 42781, 42915.
            drum_seat(b, upper);
        }
        455 => {
            diamonds(b, upper);
            // 42779.
            settles(b, upper, 0xcfc8b4, 0x8a5a34);
            walls.adjuster(Face::Left, 1.6);
            // 42971, 42973.
            if let Some(s) = walls.slot(Face::Right, 1.4, 1.2) {
                s.doorway(0x7d3f4e, "고객 지원실");
            }
            // 42779, 42913.
            if let Some(s) = walls.slot(Face::Right, 3.4, 2.6) {
                s.shop(2.6, "#2b2e32", "편의점", 0x2b2e32);
            }
            // 42972.
            if let Some(s) = walls.slot(Face::Left, 13., 2.4) {
                library(b, &s);
            }
            if let Some(s) = walls.slot(Face::Left, 14.9, 0.84) {
                s.cabinet(0x6a2230, "#6a2230", "무인 민원 발급");
            }
        }
        456 => {
            // 33755, 46305, 46309, 46311, 46312.
            for i in 0..7 {
                let d = upper.hall.a + 0.6 + f64::from(i) * 4.2;
                for side in [[0., 0.42], [0.58, 1.]] {
                    band(b, upper, [d, d + 2.4], side, 0xc9949c);
                }
                band(b, upper, [d + 2.4, d + 4.2], [0.2, 0.3], 0xc9949c);
                band(b, upper, [d + 2.4, d + 4.2], [0.7, 0.8], 0xc9949c);
            }
            // 32256, 46302, 46311, 54006.
            loose_tiles(b, upper, &[0.26, 0.47, 0.68], 0.62, &[0x8fa9a9, 0xd9a4a0, 0x7f9a9d]);
            // 39022, 46305, 46309.
            if let Some(s) = walls.slot(Face::End, 0., 3.) {
                red_mural(b, &s);
            }
            // 39022.
            if let Some(s) = before_post(b, upper, 0) {
                s.adjuster();
            }
            // 39021.
            drum_seat(b, upper);
            if let Some(&[d, x, r, _]) = posts(upper).get(1) {
                let s = if x > (walls.left + walls.right) / 2. { 1. } else { -1. };
                kiosk(b, d - 0.32, x + s * (r + 0.46), walls.y, s);
            }
        }
        _ => {}
    }
}

/// Columns outside the gates, nearest first.
fn posts(upper: &Upper) -> Vec<[f64; 4]> {
    let hall = upper.hall;
    let mut posts: Vec<_> = upper.posts.iter().filter(|p| p[0] > hall.gate + 3. && p[0] < hall.z - 3.).copied().collect();
    js::sort_by(&mut posts, |p, q| p[0] - q[0]);
    posts
}
/// Before column `n`, on the side of the gates.
fn before_post<'a>(b: &'a Batch, upper: &Upper, n: usize) -> Option<Spot<'a>> {
    let &[d, x, r, _] = posts(upper).get(n)?;
    Some(Spot { b, y: upper.hall.y, face: Face::End, at: x, line: d - r })
}
/// Drink machines at the side of column `n` that looks to the nearer wall.
fn by_post(b: &Batch, upper: &Upper, n: usize, paint: &[u32]) {
    let hall = upper.hall;
    if let Some(&[d, x, r, _]) = posts(upper).get(n) {
        let s = if x > (hall.left + hall.right) / 2. { 1. } else { -1. };
        let shift = if paint.len() == 1 { 0.62 } else { 0. };
        vendors(b, d + shift, x + s * (r + 0.41), hall.y, s, paint, false);
    }
}
/// Panels of another colour from `u` to `v` along the hall and over a share of
/// its width, as bright as those of concourse.rs around them.
fn band(b: &Batch, upper: &Upper, [u, v]: [f64; 2], [l, r]: [f64; 2], tone: u32) {
    let hall = upper.hall;
    let (u, v) = (js::max(u, hall.a + 0.05), js::min(v, hall.z - 0.05));
    if v - u < 0.1 {
        return;
    }
    let at = |k: f64| P(hall.left + (hall.right - hall.left) * k, upper.top - 0.004);
    let glow = |d: f64, _: f64, _: f64| GLOW + 0.12 * js::cos((d - hall.gate) * PI / 1.5);
    let lit = Sweep { lum: Some(&glow), ..Sweep::default() };
    b.sweep_with(CEILING, u, v, &[at(l), at(r)], tone, CEILING_PITCH, 1.5, lit);
}
/// See `bright` in concourse.rs.
const GLOW: f64 = 2.2;
/// Banwol: broad round holes in the ceiling with rough brown sides (19377, 32082,
/// 41534). The ceiling is whole here, so the depth of a hole is only drawn.
fn holes(b: &Batch, upper: &Upper) {
    const R: f64 = 0.95;
    const PARTS: usize = 28;
    let hall = upper.hall;
    let key = print(b, "Banwol ceiling hole", 256., 256., 1., |p| {
        rect(p, "#b79a86", 0., 0., 256., 256.);
        // Rough plaster, darker towards one side.
        for i in 0..900_usize {
            let (x, y) = ((i * 97 % 256) as f64, (i * 61 % 251) as f64);
            rect(p, ["#a58672", "#c9b09e", "#94755f", "#bfa28e"][i * 7 % 4], x, y, 5., 4.);
        }
        for i in 0..9 {
            rect(p, "#5a42362a", 0., 0., 256., 16. + f64::from(i) * 12.);
        }
    });
    let top = upper.top - 0.006;
    let wide = hall.right - hall.left;
    // Lamps hang every 3 m from the gates on, see concourse.rs. The holes lie between.
    for d in js::upto(hall.gate + 1.5, hall.z - R - 0.3, 3.) {
        for k in [1., 3., 5.] {
            let x = hall.left + wide * k / 6.;
            let point = |j: usize, r: f64, h: f64| {
                let (sin, cos) = js::sin_cos(PI * 2. * j as f64 / PARTS as f64);
                (b.coord(d + cos * r, x + sin * r, h), [0.5 + cos * 0.5, 0.5 + sin * 0.5])
            };
            let middle = (b.coord(d, x, top), [0.5, 0.5]);
            for j in 0..PARTS {
                let (p, q) = (point(j, R, top), point(j + 1, R, top));
                b.quad_uv(key, [middle, p, q, middle], WHITE);
                b.quad_uv(key, [middle, q, p, middle], WHITE);
                b.rod(Mat::PAINT, p.0, q.0, 0.014, 0x8d7566, 0.);
            }
        }
    }
}
/// Jeongwang: blue squares on their corners, one ring within another, on the
/// ochre ceiling (42779, 42829, 42886).
fn diamonds(b: &Batch, upper: &Upper) {
    const SIDE: f64 = 0.42;
    let hall = upper.hall;
    let mut tone = color(0x4a6488);
    tone.multiply_scalar(GLOW);
    let mid = (hall.left + hall.right) / 2.;
    let k = SIDE * js::sqrt(0.5);
    for d in js::upto(hall.gate + 4.5, hall.z - 2.4, 6.) {
        for i in -3..=3_i32 {
            for j in -3..=3_i32 {
                if i.abs().max(j.abs()) % 2 == 0 {
                    continue;
                }
                let at = |u: f64, v: f64| {
                    let (u, v) = (f64::from(i) + u, f64::from(j) + v);
                    b.coord(d + (u + v) * k, mid + (u - v) * k, upper.top - 0.004)
                };
                let [p, q, r, s] = [at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5)];
                b.quad(CEILING, p, q, r, s, tone, 1.);
                b.quad(CEILING, s, r, q, p, tone, 1.);
            }
        }
    }
}
/// Single upright tiles in other colours, strewn over rows low on both walls.
/// `share` of the places are taken. The order is our own.
fn loose_tiles(b: &Batch, upper: &Upper, rows: &[f64], share: f64, tones: &[u32]) {
    let hall = upper.hall;
    let rng = random(454.);
    for (side, (x, s)) in [(hall.left, 1.), (hall.right, -1.)].into_iter().enumerate() {
        for d in js::upto(hall.a + 0.3, hall.z - 0.3, 0.22) {
            for &row in rows {
                let (free, tone) = (rng.next() < share, tones[(rng.next() * tones.len() as f64) as usize]);
                if free && (upper.bare)(d, 0.12, side) {
                    let q = x + s * 0.01;
                    b.sweep(Mat::PAINT, d - 0.05, d + 0.05, &[P(q, hall.y + row - 0.1), P(q, hall.y + row + 0.1)], tone, 1., 3.2);
                }
            }
        }
    }
}
/// Tiled plinths with a wooden top round the square columns.
fn settles(b: &Batch, upper: &Upper, tile: u32, wood: u32) {
    let y = upper.hall.y;
    for [d, x, r, _] in posts(upper).into_iter().take(2) {
        let side = r * 1.6 + 0.9;
        b.box_(Mat::RUBBER, d, x, y + 0.03, side - 0.08, 0.06, side - 0.08, 0x33363a);
        b.box_(Mat::BASE, d, x, y + 0.22, side - 0.06, 0.34, side - 0.06, tile);
        // Joints of the tiles.
        for k in [-1., 1.] {
            let n = js::round(side / 0.2);
            for i in js::range(1., n) {
                let o = (i / n - 0.5) * (side - 0.06);
                b.box_(Mat::RUBBER, d + o, x + k * (side / 2. - 0.03), y + 0.22, 0.006, 0.34, 0.008, 0x8f8b82);
                b.box_(Mat::RUBBER, d + k * (side / 2. - 0.03), x + o, y + 0.22, 0.008, 0.34, 0.006, 0x8f8b82);
            }
        }
        b.box_(Mat::PAINT, d, x, y + 0.42, side, 0.06, side, wood);
    }
}
/// A wooden seat with eight sides round a core that tapers (39021, 42781,
/// 42915), half way between two columns.
fn drum_seat(b: &Batch, upper: &Upper) {
    const WOOD: u32 = 0xb0702f;
    let (hall, posts) = (upper.hall, posts(upper));
    let Some(&[d, x, r, _]) = posts.first() else { return };
    let next = posts.iter().find(|p| p[0] > d + 1. && js::abs(p[1] - x) < 0.5);
    let at = next.map_or(d + r + 1.9, |p| (d + p[0]) / 2.);
    if at + 1.1 > hall.z - 0.9 {
        return;
    }
    b.octagon(Mat::PAINT, at, x, hall.y + 0.2, 0.88, 0.4, 0x9a5f28);
    b.octagon(Mat::PAINT, at, x, hall.y + 0.43, 0.95, 0.07, WOOD);
    for (i, r) in [0.42, 0.39, 0.36].into_iter().enumerate() {
        b.octagon(Mat::PAINT, at, x, hall.y + 0.56 + i as f64 * 0.19, r, 0.2, 0xa8682c);
    }
}
/// Jeongwang: a machine that lends books, in white and green (42972).
fn library(b: &Batch, s: &Spot) {
    const HIGH: f64 = 2.3;
    let key = print(b, "Jeongwang book machine", 1024., 980., 1., |p| {
        rect(p, "#6fb43f", 0., 0., 1024., 980.);
        rect(p, "#eef0ec", 16., 16., 992., 964.);
        write(p, "스마트 도서관", 512., 74., 72., 800., "#2b3034", 700);
        rect(p, "#6fb43f", 20., 150., 984., 14.);
        // The screen and the slot.
        rect(p, "#dfe3df", 60., 190., 380., 760.);
        rect(p, "#1f2a38", 110., 240., 240., 330.);
        for i in 0..12 {
            let tone = ["#c98a4a", "#6f9f6a", "#4f86a8", "#d9cfb0"][(i * 5 % 4) as usize];
            rect(p, tone, 124. + f64::from(i % 4) * 54., 258. + f64::from(i / 4) * 100., 44., 78.);
        }
        rect(p, "#2b3034", 120., 620., 220., 40.);
        for row in 0..5_i32 {
            let y = 190. + f64::from(row) * 152.;
            rect(p, "#23402f", 500., y, 470., 132.);
            for i in 0..26_i32 {
                let tone = ["#d9d4c6", "#8fb0a0", "#c7826a", "#5f7f9a", "#e3d9a9"][((i * 7 + row * 3) % 5) as usize];
                let high = 84. + f64::from((i * 5 + row) % 7) * 5.;
                rect(p, tone, 508. + f64::from(i) * 17.6, y + 126. - high, 14., high);
            }
        }
    });
    s.block(Mat::PAINT, [0., HIGH / 2., 0.], [2.4, HIGH, 0.7], 0xe3e6e2);
    s.face(key, [0., HIGH / 2., 0.706], [2.4, HIGH]);
}
/// Oido: a large red picture on the wall. The design is our own.
fn red_mural(b: &Batch, s: &Spot) {
    let key = print(b, "Oido red picture", 1024., 576., 0.95, |p| {
        rect(p, "#a93a2e", 0., 0., 1024., 576.);
        for i in 0..14 {
            let x = f64::from(i) * 78.;
            rect(p, ["#8f2c25", "#c0503a", "#b5452f"][(i % 3) as usize], x, 300. + f64::from(i * 5 % 7) * 22., 70., 300.);
        }
        for i in 0..5 {
            rect(p, "#d8a05a", 90. + f64::from(i) * 190., 120. + f64::from(i % 2) * 60., 90., 16.);
        }
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [3., 1.72, 0.04], 0x5a2a24);
    s.face(key, [0., 1.5, 0.046], [2.9, 1.63]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn both_lines_show_the_same() {
        assert_eq!(station("K4", "453"), station("Kd", "K255"));
        assert_eq!(station("Kd", "K250"), None);
        assert!(dished("Kd", "K252") && dished("K4", "446") && !dished("K4", "447"));
    }

    #[test]
    fn the_gate_belongs_to_an_exit_of_the_file() {
        assert_eq!(entrances().filter(|e| own(e)).count(), 1);
    }
}
