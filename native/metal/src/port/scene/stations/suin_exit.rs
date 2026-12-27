//! Street exits of the Suin-Bundang Line, only in this version.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::exit_shape::{Board, frame_roof, panes, prism};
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
            | "인천"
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
            | "정자"
    )
}
/// Board of the exits under glass.
pub fn glass_board(e: &Entrance) -> Option<Board> {
    if !suin(e) || matches!(e.roof, "open" | "wall") {
        return None;
    }
    let front = -e.length / 2.;
    // On the edge of the roof (2033, 23945), small below the second beam (3742,
    // 30461 and 41711), or across the mouth (2548, 25725).
    let (h, v, width) = match e.station {
        "오리" | "이매" => (3.06, front - 0.1, js::min(e.width * 0.92, 2.9)),
        "가천대" | "태평" => (2.36, front + 1.3, 1.5),
        "정자" => (2.4, front + 0.8, e.width * 0.62),
        _ => (2.5, front + 0.12, js::min(e.width * 0.9, 2.9)),
    };
    Some(Board { h, v, width, height: width / 8., size: [512., 64.], back: true, blue: true, square: false })
}
/// What stands before the mouth: engraved posts and the raised glass.
pub fn front_parts(b: &Batch, e: &Entrance, s: &Site) {
    if matches!(e.station, "상갈" | "이매" | "태평" | "가천대" | "정자") {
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

/// Panelled gates of the Suin and Bundang sections.
#[derive(Clone, Copy, PartialEq)]
pub enum Panel {
    /// The lintel leans out over the steps, glass slopes down behind it
    /// (4627, 19067, 20085 and 25050).
    Visor,
    /// Solid roof with the name on the edge of the lintel (4615, 30117, 4612).
    Lintel,
}
pub fn panel(e: &Entrance) -> Option<Panel> {
    match e.station {
        "신갈" | "보정" => Some(Panel::Visor),
        "인하대" | "숭의" | "신포" => Some(Panel::Lintel),
        _ => None,
    }
}
pub fn panel_board(e: &Entrance, kind: Panel) -> Board {
    let front = -e.length / 2.;
    let (h, v, width, height) = match kind {
        Panel::Visor => (2.36, front + 0.3, e.width * 0.72, 0.34),
        Panel::Lintel => (2.93, front - 0.17, e.width * 0.86, 0.44),
    };
    Board { h, v, width, height, size: [512., 64.], back: true, blue: true, square: false }
}
pub fn panel_gate(b: &Batch, e: &Entrance, s: &Site, kind: Panel) {
    let u = e.width / 2.;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let rect = |a: f64, z: f64, v: [f64; 2], h: f64| [[a, h, v[0]], [z, h, v[0]], [z, h, v[1]], [a, h, v[1]]];
    let color = match (kind, e.station) {
        (Panel::Visor, _) => 0xb5a797,
        (_, "신포") => 0xa3a7ab,
        _ => 0xb7b3af,
    };
    let lean = js::min(0.4, e.apron[2]);
    // Piers lean out towards the street; those of Sinpo stand straight (4612).
    let step = if e.station == "신포" { 0. } else { lean };
    for side in [-1., 1.] {
        let (a, z) = (side * (u + 0.1), side * (u - 0.4));
        let (a, z) = (js::min(a, z), js::max(a, z));
        let low = rect(a, z, [front + 0.25, front + 1.05], 0.02);
        prism(b, s, Mat::PAINT, low, rect(a, z, [front + 0.25 - step, front + 1.05 - step * 0.6], 2.62), color);
        for h in [0.9, 1.75] {
            let v = front + 0.245 - step * h / 2.62;
            (s.block)(Mat::STEEL, (a + z) / 2., h, v, z - a, 0.02, 0.012, 0x8d8882);
        }
    }
    match kind {
        Panel::Visor => {
            let tip = front - js::min(1., e.apron[2]);
            let low = rect(-u - 0.1, u + 0.1, [front - lean, front + 0.5], 2.56);
            prism(b, s, Mat::PAINT, low, rect(-u - 0.1, u + 0.1, [tip, tip + 0.3], 3.62), color);
            let at = |q: f64, k: f64| (s.point)(q, 2.56 + 1.06 * k, front - lean + (tip - front + lean) * k - 0.006);
            let n = js::round(e.width / 1.1);
            for i in js::range(1., n) {
                let q = (u + 0.1) * (2. * i / n - 1.);
                b.rod(Mat::STEEL, at(q, 0.), at(q, 1.), 0.007, 0x8d8175, 0.);
            }
            let fall = |v: f64| 2.9 - 1.5 * js::pow(js::max(0., (v - front - 0.5) / (back - front - 0.5)), 1.3);
            frame_roof(b, e, s, &fall, front + 0.5, 0xc9c6bf);
        }
        Panel::Lintel => {
            let v = [front + 0.25 - step - 0.02, back];
            prism(b, s, Mat::PAINT, rect(-u - 0.1, u + 0.1, v, 2.62), rect(-u - 0.1, u + 0.1, v, 3.16), color);
            for side in [-1., 1.] {
                panes(b, s, side * (u - 0.13), front + 1., back, &|_| 2.62, 0x9da2a5);
            }
            for v in [front + 1.6, front + 3.6, front + 5.6] {
                for side in [-1., 1.] {
                    (s.block)(Mat::LAMP, side * u * 0.55, 2.6, v, 0.36, 0.03, 0.36, 0xf3f4e6);
                }
            }
        }
    }
}
