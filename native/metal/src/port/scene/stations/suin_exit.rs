//! Street exits of the Suin-Bundang Line, only in this version.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::exit_shape::{Board, panes, prism};
use crate::scene::geometry::Batch;
use crate::scene::stations::exit_form::{PANE, Site, stone_posts};
use crate::scene::subway_entrances::Entrance;

/// Aluminium panels of the frames that Suwon and Incheon share (4552, 47062).
pub const PANEL: u32 = 0xbdc1c4;
pub const RIM: u32 = 0xb0b5b8;
pub const TOP: u32 = 0x9ca1a4;

/// Exits whose blue board carries the yellow dot of the line.
pub fn suin(e: &Entrance) -> bool {
    matches!(
        e.station,
        "신갈"
            | "청명"
            | "영통"
            | "망포"
            | "수원시청"
            | "매탄권선"
            | "매교"
            | "오목천"
            | "인하대"
            | "숭의"
            | "신포"
            | "보정"
            | "오리"
            | "이매"
            | "야탑"
            | "태평"
            | "가천대"
            | "구성"
            | "상갈"
    )
}
/// Board of the exits under glass.
pub fn glass_board(e: &Entrance) -> Option<Board> {
    if !suin(e) || matches!(e.roof, "open" | "wall") {
        return None;
    }
    let front = -e.length / 2.;
    // On the edge of the roof (2033, 23945), small below the second beam (3742,
    // 30461), or across the mouth (2548, 25725).
    let (h, v, width) = match e.station {
        "오리" | "이매" => (3.06, front - 0.1, js::min(e.width * 0.92, 2.9)),
        "가천대" | "태평" => (2.36, front + 1.3, 1.5),
        _ => (2.5, front + 0.12, js::min(e.width * 0.9, 2.9)),
    };
    Some(Board { h, v, width, height: width / 8., size: [512., 64.], back: true, blue: true })
}
/// What stands before the mouth: engraved posts and the raised glass.
pub fn front_parts(b: &Batch, e: &Entrance, s: &Site) {
    if matches!(e.station, "상갈" | "이매" | "태평" | "가천대") {
        stone_posts(b, e, s);
    }
    if matches!(e.station, "상갈" | "구성") {
        eaves(b, e, s);
    }
}
/// Glass that rises towards the street and past both sides (2548, 30149, 25725).
fn eaves(b: &Batch, e: &Entrance, s: &Site) {
    let point = s.point;
    let front = -e.length / 2.;
    let over = js::min(0.45, js::min(e.apron[0], e.apron[1]));
    let u = e.width / 2. + over;
    let (tip, rear) = (front - js::min(1.1, e.apron[2]), front + 1.5);
    let h = |v: f64| 3.04 + 0.42 * (rear - v) / (rear - tip);
    let (glass, color) = s.pane(s.glaze.map(|g| g.roof), PANE);
    let n = 3.;
    for i in js::range(0., n) {
        let (a, z) = (-u + 2. * u * i / n + 0.012, -u + 2. * u * (i + 1.) / n - 0.012);
        b.quad(glass, point(a, h(tip), tip), point(z, h(tip), tip), point(z, h(rear), rear), point(a, h(rear), rear), color, 1.);
    }
    for v in [front - 0.35, front + 0.75] {
        b.rod(Mat::PAINT, point(-u + 0.12, 2.9, v), point(u - 0.12, 2.9, v), 0.06, 0xc3c7c9, 0.12);
        for i in js::range_to(0., n) {
            let u = (u - 0.2) * (2. * i / n - 1.);
            b.rod(Mat::STEEL, point(u, 2.93, v), point(u, h(v) - 0.01, v), 0.016, 0x8b9093, 0.);
        }
    }
    for side in [-1., 1.] {
        let q = side * (e.width / 2. - 0.13);
        b.rod(Mat::PAINT, point(q, 2.86, front - 0.42), point(q, 2.86, rear), 0.055, 0xc3c7c9, 0.12);
    }
}
/// White slab that bends down with the stairs over green glass (23945, 30169).
pub fn sheet(b: &Batch, e: &Entrance, s: &Site) {
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let tip = front - js::min(0.5, e.apron[2]);
    let u = w / 2. + js::min_of([0.16, e.apron[0], e.apron[1]]);
    let under = |v: f64| 2.84 - 1.7 * js::pow(js::max(0., (v - front - 0.6) / (back - front - 0.6)), 1.9);
    let n = 9.;
    for i in js::range(0., n) {
        let ring = |i: f64| {
            let v = tip + (back - tip) * i / n;
            let (h, k) = (under(v), under(v) + 0.3 - 0.1 * i / n);
            [[-u, h, v], [u, h, v], [u, k, v], [-u, k, v]]
        };
        prism(b, s, Mat::PAINT, ring(i), ring(i + 1.), 0xdfe0dd);
    }
    for side in [-1., 1.] {
        panes(b, s, side * (w / 2. - 0.13), front + 0.35, back, &under, 0x4c5356);
        let q = side * (w / 2. - 0.6);
        for k in 0..3 {
            let v = front + 0.5 + 1.4 * k as f64;
            let h = under(v + 0.4);
            if h > 1.9 {
                b.rod(Mat::LAMP, (s.point)(q, under(v) - 0.012, v), (s.point)(q, h - 0.012, v + 0.4), 0.05, 0xf3f4e6, 0.02);
            }
        }
    }
}
