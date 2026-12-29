//! What photographs of Line 4 between Dongdaemun History & Culture Park and
//! Sinyongsan show beyond the shared parts: two kinds of roof and things along
//! the walls of the halls. The kit is that of k1n_survey.rs, some pieces come
//! from k4_survey.rs and k4_north.rs. Colours and kinds of things are read off
//! the photographs named at each piece. Places and sizes are estimates. Words,
//! posters and patterns are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::hall_walls::lift;
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::k4_north::{charger, notices, office, relief};
use super::k4_survey::{board, photo_booth};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    /// Exits 2 and 4 of Myeong-dong.
    Curl,
    /// Exits 1 and 2 of Sookmyung Women's University.
    Fan,
}
fn roof_of(station: &str, exit: &str) -> Option<Roof> {
    Some(match (station, exit) {
        ("명동", "2" | "4") => Roof::Curl,
        ("숙대입구", "1" | "2") => Roof::Fan,
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && roof_of(e.station, e.exit).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e.station, e.exit) {
        Some(Roof::Curl) => curl(b, e, s),
        Some(Roof::Fan) => fan(b, e, s),
        None => {}
    }
}

/// Glass between pale ribs that curls down towards the far end, with a thick
/// dark tube along the front and granite jambs (4484, 31439, 20720).
fn curl(b: &Batch, e: &Entrance, s: &Site) {
    const RIB: u32 = 0xb9bcbb;
    const TUBE: u32 = 0x4a4c50;
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let edge = e.width / 2. - 0.13;
    let tip = front - js::max(0., js::min(0.35, e.apron[2] - 0.3));
    let end = e.length / 2. - 0.1;
    let n = 8.;
    let h = |t: f64| 1.3 + 1.7 * js::cos(js::pow(t, 1.3) * PI / 2.);
    let at = |u: f64, i: f64, up: f64| point(u, h(i / n) + up, tip + (end - tip) * i / n);
    for i in js::range(0., n) {
        super::k7_survey::both(b, TINTED, [at(-edge, i, 0.05), at(-edge, i + 1., 0.05), at(edge, i + 1., 0.05), at(edge, i, 0.05)], 0xd3dcda);
        for u in [-edge, 0., edge] {
            b.rod(Mat::PAINT, at(u, i, 0.), at(u, i + 1., 0.), if u == 0. { 0.03 } else { 0.06 }, RIB, 0.);
        }
        b.rod(Mat::PAINT, at(-edge, i + 1., 0.), at(edge, i + 1., 0.), 0.035, RIB, 0.);
    }
    let half = e.width / 2.;
    b.rod(Mat::PAINT, point(-half, 3.02, tip), point(half, 3.02, tip), 0.16, TUBE, 0.);
    let key = print(b, &format!("Line 4 jamb {}", e.exit), 64., 192., 0.8, |p| {
        rect(p, "#b7b1a6", 0., 0., 64., 192.);
        write(p, e.exit, 32., 40., 34., 44., "#3a3833", 700);
        for (i, t) in ["번", "출", "구"].into_iter().enumerate() {
            write(p, t, 32., 78. + i as f64 * 36., 30., 44., "#3a3833", 700);
        }
    });
    for side in [-1., 1.] {
        for t in [0.12, 0.4, 0.68] {
            let v = tip + (end - tip) * t;
            block(Mat::PAINT, side * edge, (1.03 + h(t)) / 2., v, 0.1, h(t) - 1.03, 0.1, RIB);
        }
        let u = side * (half - 0.2);
        block(Mat::BASE, u, 0.55, front + 0.3, 0.4, 1.1, 0.7, 0xb7b1a6);
        block(Mat::BASE, u, 1.14, front + 0.34, 0.4, 0.09, 0.52, 0xb7b1a6);
        block(key, u, 0.62, front - 0.056, 0.3, 0.9, 0.008, 0xffffff);
    }
    board(b, e, s, [2.68, tip + 0.12], e.width - 0.5);
}

/// Green panes on bent ribs that spread towards the street, on thin posts
/// (28547, 20822).
fn fan(b: &Batch, e: &Entrance, s: &Site) {
    const RIB: u32 = 0x858d90;
    const GREEN: u32 = 0x4db3a2;
    let (point, block) = (s.point, s.block);
    let front = -e.length / 2.;
    let edge = e.width / 2. - 0.13;
    let tip = front - js::max(0., js::min(0.7, e.apron[2] - 0.3));
    let end = e.length / 2.;
    let (n, m) = (7., 8.);
    // It keeps clear of whatever stands close beside the exit.
    let reach = |room: f64, i: f64| edge + 0.12 + js::max(0., js::min(0.85, room - 0.2)) * (1. - i / n);
    let at = |q: f64, i: f64, up: f64| {
        let side = reach(if q < 0. { e.apron[0] } else { e.apron[1] }, i);
        point(q * side, 2.5 + 0.42 * (1. - q * q) + up, tip + (end - tip) * i / n)
    };
    for i in js::range(0., n + 1.) {
        for k in js::range(0., m) {
            let (q, r) = (2. * k / m - 1., 2. * (k + 1.) / m - 1.);
            b.rod(Mat::PAINT, at(q, i, 0.), at(r, i, 0.), 0.028, RIB, 0.);
            if i < n {
                super::k7_survey::both(b, TINTED, [at(q, i, 0.04), at(q, i + 1., 0.04), at(r, i + 1., 0.04), at(r, i, 0.04)], GREEN);
            }
        }
    }
    for i in js::range(0., n) {
        for q in [-1., -0.5, 0., 0.5, 1.] {
            b.rod(Mat::PAINT, at(q, i, 0.), at(q, i + 1., 0.), 0.025, RIB, 0.);
        }
    }
    for side in [-1., 1.] {
        for i in [1., 3., 5., 7.] {
            let v = tip + (end - tip) * i / n - if i == n { 0.12 } else { 0. };
            let u = side * edge;
            block(Mat::PAINT, u, (1.03 + 2.3) / 2., v, 0.09, 1.27, 0.09, RIB);
            b.rod(Mat::PAINT, point(u, 2.28, v), at(side, i, -0.02), 0.03, RIB, 0.);
        }
    }
    board(b, e, s, [2.1, front + 2.4], e.width - 0.7);
}

/// Tiles on the side walls. `runs` holds the free lengths of the left and of the
/// right wall, without shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, runs: &[Vec<[f64; 2]>; 2]) {
    if !WEB_LOOK && b.course.line.code.starts_with("K4") && id == "425" && hall.windows.is_none() && !hall.doors {
        lilac(b, hall, top, &runs[0]);
    }
}
/// 충무로 대합실의 왼쪽 벽에서 개찰구 바로 안쪽에 서는 승강기의 가운데. 개찰구에서 잰다. 안쪽 대합실의 표지(29207)에 4호선과
/// 3호선의 승강기가 따로 적혀 있고, 이 역의 승강기는 초록 유리와 스테인리스 틀의 상자로 개찰구 줄의 끝에 붙어 있다(34630).
/// 34630이 개찰구의 어느 쪽인지, 어느 노선의 것인지는 사진으로 가리지 못했다. 벽과 거리는 추정이다.
pub fn inner_lift(code: &str, id: &str) -> Option<f64> {
    (!WEB_LOOK && (code, id) == ("K4", "423")).then_some(-2.4)
}
/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") || !matches!(id, "423" | "424" | "425" | "427" | "428" | "429") {
        return;
    }
    if upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        "423" => {
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.6) {
                films(b, &s);
            }
            // 35928, 35929.
            for near in [12.6, 13.6] {
                if let Some(s) = walls.slot(Face::Left, near, 0.96) {
                    relief(b, &s);
                }
            }
            // 34629.
            if let Some(s) = walls.slot(Face::Left, 14.7, 0.84) {
                s.cabinet(0x2f86d8, "#1f5fb0", "현금 인출기");
            }
            if let Some(s) = walls.slot(Face::Left, 16., 1.6) {
                photo_booth(b, &s);
            }
            // 35922.
            if let Some(s) = walls.slot(Face::Right, -9., 3.) {
                office(b, &s);
            }
            // 29207, 34630. 깊이는 추정이다.
            if let Some(at) = inner_lift(&b.course.line.code, id) {
                let hall = upper.hall;
                lift(b, hall.gate + at, hall.left, 1., hall.y, [1.4, js::min(upper.top - hall.y, 3.)]);
            }
        }
        "424" => {
            // 37028.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                office(b, &s);
            }
            // 37026.
            if let Some(s) = walls.slot(Face::Left, 1.6, 1.6) {
                photo_booth(b, &s);
            }
            atm(walls.slot(Face::Left, 12.5, 0.84));
            // 37031.
            for near in [13.9, 15.8] {
                if let Some(s) = walls.slot(Face::Left, near, 1.8) {
                    s.lockers(0xc3c9d2);
                }
            }
            // 37030.
            if let Some(s) = walls.slot(Face::End, 0., 0.9) {
                s.phone(-0.22, 0xa9afb1);
                s.phone(0.22, 0xa9afb1);
            }
        }
        "425" => {
            // The views of woods hang here, see `forests` in line34_halls.rs.
            walls.reserve(Face::Right, [4.5, 11.]);
            walls.reserve(Face::Left, [12.2, 16.4]);
            // 40192.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                office(b, &s);
            }
            // 40195.
            if let Some(s) = walls.slot(Face::Left, 1.6, 1.) {
                relief(b, &s);
            }
            // 40191.
            atm(walls.slot(Face::Left, 17., 0.84));
            // 40188.
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
        }
        "427" => {
            // 39908.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                office(b, &s);
            }
            // 39907.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.8) {
                s.lockers(0xdfe4ea);
            }
            if let Some(s) = walls.slot(Face::Left, 14.7, 1.6) {
                photo_booth(b, &s);
            }
            // 39912.
            atm(walls.slot(Face::Left, 1.6, 0.84));
            // 39916.
            walls.vending(Face::Right, -9., &[0x2f7d4b, 0xe6e9ea]);
            // 39911.
            if let Some(s) = walls.hang(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            if let Some(s) = walls.slot(Face::End, 0., 1.9) {
                folds(b, &s);
                s.phone(0.72, 0xa9afb1);
            }
        }
        "428" => {
            // 36009.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.) {
                office(b, &s);
            }
            // 36006.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.8) {
                s.lockers(0xe9ebec);
            }
            // 36004.
            atm(walls.slot(Face::Left, 14.3, 0.84));
            // 36012.
            if let Some(s) = walls.slot(Face::Left, 1.6, 0.7) {
                charger(b, &s);
            }
            if let Some(s) = walls.hang(Face::Left, -9., 2.8) {
                panels(&s);
            }
            // 34653.
            if let Some(s) = free(upper, &mut walls, 16., 1.6) {
                seat(b, &s, 0.);
            }
        }
        _ => {
            // 38311.
            if let Some(s) = walls.slot(Face::Right, -8.5, 1.2) {
                s.doorway(0x35b3c0, "고객 안내");
            }
            // 38308. Clear of the blue steps in the tiles by the gates.
            atm(walls.slot(Face::Left, 12.4, 0.84));
            if let Some(s) = walls.slot(Face::Right, -10.5, 1.8) {
                s.lockers(0xb9bfc9);
            }
            // 38310.
            if let Some(s) = walls.hang(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            if let Some(s) = free(upper, &mut walls, 14.4, 4.) {
                bed(b, &s);
                seat(b, &s, 1.2);
            }
            // 38307.
            if let Some(s) = walls.slot(Face::End, 0., 0.9) {
                s.phone(-0.24, 0xa9afb1);
                s.phone(0.24, 0xa9afb1);
            }
        }
    }
}
fn atm(slot: Option<Spot>) {
    if let Some(s) = slot {
        s.cabinet(0x1f4fa8, "#17346f", "현금 인출기");
    }
}
/// A place on the left wall for things that stand out into the hall, with no
/// column before it and clear of the way out in the end wall.
fn free<'a>(upper: &Upper, walls: &mut Walls<'a>, near: f64, wide: f64) -> Option<Spot<'a>> {
    const DEEP: f64 = 1.7;
    let hall = upper.hall;
    let s = walls.slot(Face::Left, near, wide)?;
    let blocked = |p: &[f64; 4]| js::abs(p[0] - s.at) < wide / 2. + p[2] + 0.1 && p[1] - p[2] < hall.left + DEEP;
    // The way out only matters where it lies close to this wall.
    let way = hall.mouths[0] - MOUTH_WIDTH / 2. > hall.left + DEEP + 0.1 || s.at + wide / 2. < hall.z - 2.2;
    (s.at > hall.gate + 11.9 && way && !upper.posts.iter().any(blocked)).then_some(s)
}

/// Chungmuro: posters of films between two strips of film (35927, 46901,
/// 46902). The posters are made up.
fn films(b: &Batch, s: &Spot) {
    let key = print(b, "Chungmuro film strip", 1440., 520., 1.05, |p| {
        rect(p, "#e4e3dc", 0., 0., 1440., 520.);
        for y in [6., 450.] {
            rect(p, "#6d7075", 0., y, 1440., 64.);
            for i in 0..48 {
                rect(p, "#e9e9e4", 8. + f64::from(i) * 30., y + 18., 15., 28.);
            }
        }
        let rng = random(46901.);
        for i in 0..6_usize {
            let x = 14. + i as f64 * 237.;
            rect(p, "#15171a", x, 80., 226., 360.);
            rect(p, ["#d8d3c4", "#2c3f58", "#d98a35", "#7a2f38", "#4f6f63", "#33303f"][i], x + 8., 88., 210., 344.);
            let ink = ["#8d2f3a", "#d9c27a", "#24344a", "#efe6d0", "#e8d9a8", "#c9564a"][i];
            // Hills, a sun and a title.
            for k in 0..7 {
                let high = 30. + rng.next() * 110.;
                rect(p, ink, x + 8. + f64::from(k) * 30., 432. - high, 30., high);
            }
            rect(p, ink, x + 130. - rng.next() * 60., 120., 46., 46.);
            write(p, ["봄밤", "먼 항구", "여름 기차", "붉은 문", "산골 편지", "마지막 역"][i], x + 113., 220., 44., 196., "#f6f3ea", 700);
        }
    });
    let title = print(b, "Chungmuro film title", 768., 96., 1., |p| {
        rect(p, "#e9e9e4", 0., 0., 768., 96.);
        write(p, "영화의 거리", 384., 50., 78., 740., "#26282b", 700);
    });
    s.block(Mat::PAINT, [0., 1.5, 0.], [3.6, 1.34, 0.03], 0x3a3c42);
    s.face(key, [0., 1.5, 0.036], [3.54, 1.278]);
    s.face(title, [0.9, 2.34, 0.012], [1.6, 0.2]);
}
/// Hoehyeon: long white tiles with slanting bands of lilac ones along one side
/// (40188, 40195, 35390, 32816). The course of the bands is our own.
fn lilac(b: &Batch, hall: &Hall, top: f64, runs: &[[f64; 2]]) {
    let key = print(b, "Hoehyeon lilac tiles", 960., 960., 0.92, |p| {
        rect(p, "#4b4c55", 0., 0., 960., 960.);
        for row in 0..24 {
            for col in 0..10 {
                let band = (f64::from(col) * 1.2 + f64::from(row) * 0.5) % 6.;
                let tone = if band < 2. { "#8f93c4" } else { "#e4e6ea" };
                rect(p, tone, f64::from(col) * 96. + 2., f64::from(row) * 40. + 2., 92., 36.);
            }
        }
    });
    let (low, high) = (hall.y + 0.13, top);
    for &[a, z] in runs.iter().filter(|[a, z]| z - a > 0.1) {
        let n = js::max(1., js::round((z - a) / (high - low)));
        let wide = (z - a) / n;
        for i in js::range(0., n) {
            b.face(key, a + (i + 0.5) * wide, hall.left + 0.006, (low + high) / 2., wide, high - low, HALF, WHITE, 0.);
        }
    }
}
/// Sookmyung Women's University: pale squares, folded like paper, that stand out
/// of the wall (39906). The folds are our own.
fn folds(b: &Batch, s: &Spot) {
    const SIDE: f64 = 0.28;
    let rng = random(39906.);
    s.block(Mat::PAINT, [-0.36, 1.26, 0.], [1.14, 1.98, 0.02], 0xa9aaa6);
    for col in 0..4 {
        for row in 0..7 {
            let (u, h) = (-0.36 + (f64::from(col) - 1.5) * SIDE, 1.26 + (f64::from(row) - 3.) * SIDE);
            let e = SIDE / 2. - 0.004;
            let tip = s.point(u + (rng.next() - 0.5) * 0.18, h + (rng.next() - 0.5) * 0.18, 0.05 + rng.next() * 0.07);
            let ring = [[-e, -e], [e, -e], [e, e], [-e, e]].map(|[x, y]| s.point(u + x, h + y, 0.024));
            for k in 0..4 {
                let (p, q) = (ring[k], ring[(k + 1) % 4]);
                // Seen from the hall, whichever wall it is.
                b.quad(Mat::PAINT, p, q, tip, p, 0xdfdeda, 1.);
                b.quad(Mat::PAINT, q, p, tip, q, 0xdfdeda, 1.);
            }
        }
    }
}
/// Samgakji: panels in many colours over a black foot (36010).
fn panels(s: &Spot) {
    const COLORS: [u32; 8] = [0xc9502c, 0xdfe5e8, 0x3f7fc4, 0xc9a24a, 0x7a2f33, 0x3f8f5c, 0xb9c4c9, 0xd9c98a];
    s.block(Mat::GRANITE, [0., 0.56, 0.], [2.8, 1.12, 0.03], 0x2b2c2e);
    for row in 0..6 {
        let mut u = -1.4;
        let mut i = row * 3 + 1;
        while u < 1.39 {
            let long = js::min(1.4 - u, [0.7, 1., 0.45, 0.85][i % 4]);
            s.block(Mat::PAINT, [u + long / 2., 1.24 + row as f64 * 0.23, 0.], [long - 0.01, 0.22, 0.03], COLORS[(i * 3 + row) % 8]);
            u += long;
            i += 1;
        }
    }
}
/// A round bench of brown wood with a back in its middle (34653 Samgakji, 38309
/// Sinyongsan). `u` is its place along the wall.
fn seat(b: &Batch, s: &Spot, u: f64) {
    let [d, x] = s.place(u, 0.82);
    b.pole(Mat::BASE, d, x, s.y + 0.18, 0.46, 0.36, 0xc9c2b6);
    b.pole(Mat::PAINT, d, x, s.y + 0.4, 0.74, 0.08, 0x8a5535);
    b.pole(Mat::PAINT, d, x, s.y + 0.62, 0.32, 0.36, 0x65371f);
    b.pole(Mat::PAINT, d, x, s.y + 0.82, 0.27, 0.05, 0x7a4629);
}
/// Sinyongsan: a bed of plants in a case of dark planks (38309, 38312).
fn bed(b: &Batch, s: &Spot) {
    let at = -0.85;
    s.block(Mat::PAINT, [at, 0.36, 0.06], [2.3, 0.72, 0.62], 0x4a2e26);
    for h in [0.18, 0.36, 0.54] {
        s.block(Mat::PAINT, [at, h, 0.68], [2.3, 0.012, 0.004], 0x2c1a15);
    }
    s.block(Mat::BASE, [at, 0.73, 0.1], [2.2, 0.02, 0.54], 0xdedcd6);
    let rng = random(38309.);
    for _ in 0..46 {
        let (u, out) = (at + (rng.next() - 0.5) * 2., 0.16 + rng.next() * 0.42);
        let color = [0x3f6b34, 0x55823f, 0x2f5529][(rng.next() * 3.) as usize % 3];
        let tip = s.point(u + (rng.next() - 0.5) * 0.16, 0.86 + rng.next() * 0.16, out + (rng.next() - 0.5) * 0.1);
        b.rod(Mat::BASE, s.point(u, 0.73, out), tip, 0.006, color, 0.07);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roofs_belong_to_exits_of_the_file() {
        for (station, exit) in [("명동", "2"), ("명동", "4"), ("숙대입구", "1"), ("숙대입구", "2")] {
            assert!(roof_of(station, exit).is_some());
            assert!(crate::scene::subway_entrances::entrances().any(|e| e.station == station && e.exit == exit));
        }
        assert_eq!(roof_of("명동", "1"), None);
    }
}
