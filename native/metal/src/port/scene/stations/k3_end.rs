//! Line 3 from Maebong to Ogeum, read station by station from the photographs
//! named at each piece: telephones, photograph booths, sand boxes and benches of
//! the halls, the water mill of Hangnyeoul, tiles beside the stairs, the white
//! gatehouse of Hangnyeoul and the dark glass houses of the last section. Sizes
//! and places are estimates. Words and pictures are our own.
use super::exit_form::Site;
use super::hall_fittings::print;
use super::k3_north::Kerb;
use super::k3_south::by_the_wall;
use super::k3_survey::sheet;
use super::k7_survey::{Face::*, Room as Walls, Spot};
use super::line2_halls::Upper;
use super::nine_ceiling::Room;
use crate::canvas::{Pen, canvas_map, hex};
use crate::js::{self, PI};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

// ---- Halls ----

/// Called by k3_south.rs for halls without windows and doors on the lines `K3`.
pub fn hall(b: &Batch, id: &str, upper: &Upper, room: &Room) {
    if !matches!(id, "343" | "344" | "345" | "346" | "347" | "348" | "351" | "352") {
        return;
    }
    if id == "346"
        && let Some(d) = by_the_wall(upper, room, 12.4, MILL)
    {
        mill(b, d, upper, room);
    }
    let mut walls = Walls::new(b, upper);
    // Telephones beside each other: 39515, 39506, 39497, 38591, 38597, 39769.
    let phones: &[f64] = match id {
        "343" | "345" => &[0.],
        "346" | "348" => &[-0.42, 0., 0.42],
        "351" | "352" => &[-0.32, 0.32],
        _ => &[],
    };
    if !phones.is_empty()
        && let Some(s) = walls.slot(End, 0., phones.len() as f64 * 0.42 + 0.1)
    {
        phones.iter().for_each(|&u| s.phone(u));
    }
    // Photograph booths: 40052, 39504, 36570, 35078. 도곡, 대청, 일원은 개찰구 안쪽의 벽이 계단이라 개찰구 곁에
    // 둔다. 자리는 추정이다.
    if matches!(id, "344" | "345" | "347" | "348")
        && let Some(s) = walls.slot(Left, -1.65, 1.66)
    {
        s.photo_booth(0xe9ebec, "#2f7fc0");
    }
    match id {
        // 35367.
        "344" => walls.round_seat(),
        // 39492, 35251.
        "346" => {
            if let Some(s) = walls.slot(Right, -8.5, 1.4) {
                steel_box(&s);
            }
            if let Some(s) = walls.slot(Left, -9., SEAT) {
                red_bench(&s);
            }
        }
        // 36569.
        "347" => {
            if let Some(s) = walls.slot(Left, -9., 1.4) {
                steel_box(&s);
            }
        }
        // 38595, 39770.
        "351" | "352" => {
            if let Some(s) = walls.slot(Left, -9., 1.3) {
                blue_box(&s);
            }
        }
        _ => {}
    }
}
/// A steel chest of sand for a fire.
fn steel_box(s: &Spot) {
    let name = print(s.b, "K3 steel sand box", 512., 80., 0.8, |p| {
        rect(p, "#b9bcbb", 0., 0., 512., 80.);
        write(p, "모 래 함", 170., 42., 52., 280., "#2a2c2e", 700);
        write(p, "비상용", 410., 42., 44., 160., "#c4452f", 700);
    });
    s.block(Mat::STEEL, [0., 0.45, 0.05], [1.3, 0.82, 0.62], 0xaeb1b1);
    s.block(Mat::STEEL, [0., 0.875, 0.04], [1.34, 0.03, 0.65], 0xbfc2c1);
    s.face(name, [0., 0.76, 0.676], [1., 0.156]);
}
/// A blue plastic one with a lid that rises in the middle.
fn blue_box(s: &Spot) {
    let name = print(s.b, "K3 blue sand box", 384., 128., 0.8, |p| {
        rect(p, "#2b7fc9", 0., 0., 384., 128.);
        write(p, "모 래 함", 192., 68., 78., 350., "#f3f6f8", 700);
    });
    s.block(Mat::PAINT, [0., 0.36, 0.1], [1.04, 0.72, 0.54], 0x2b7fc9);
    s.block(Mat::PAINT, [0., 0.76, 0.05], [1.2, 0.08, 0.64], 0x3a91da);
    s.block(Mat::PAINT, [0., 0.83, 0.17], [1.02, 0.08, 0.4], 0x3a91da);
    s.face(name, [0., 0.44, 0.646], [0.6, 0.2]);
}
/// Length of the red bench.
const SEAT: f64 = 1.9;
/// Hangnyeoul: a red bench for both sides with the back in the middle (35251).
fn red_bench(s: &Spot) {
    const RED: u32 = 0xa8322a;
    for k in 0..6 {
        s.block(Mat::PAINT, [0., 0.42, 0.14 + f64::from(k) * 0.125], [SEAT, 0.04, 0.11], RED);
    }
    for u in [-0.62, 0.62] {
        s.block(Mat::RUBBER, [u, 0.2, 0.22], [0.08, 0.4, 0.58], 0x2a2b2d);
        s.block(Mat::PAINT, [u, 0.6, 0.47], [0.08, 0.34, 0.06], RED);
    }
    s.block(Mat::PAINT, [0., 0.76, 0.45], [SEAT - 0.1, 0.16, 0.1], RED);
}
/// Half the length of the planter with the mill.
const MILL: f64 = 1.2;
/// Hangnyeoul: a wooden water wheel in a planter of boards before a picture of
/// hills in autumn (39495).
fn mill(b: &Batch, d: f64, upper: &Upper, room: &Room) {
    const DEEP: f64 = 1.15;
    const BOARD: u32 = 0xc39a68;
    const WHEEL: u32 = 0xc2864a;
    const RIM: f64 = 0.56;
    let &Room { left, y, lane, .. } = room;
    let free = upper.posts.iter().all(|&[p, q, r, _]| js::abs(p - d) > MILL + r + 0.3 || q - r - left > DEEP + 0.8);
    if lane - left < DEEP + 1.2 || !free {
        return;
    }
    let key = print(b, "Hangnyeoul hills", 768., 480., 0.9, autumn);
    b.face(key, d, left + 0.014, y + 1.75, MILL * 2., 1.5, HALF, WHITE, 0.);
    b.box_(Mat::BASE, d, left + DEEP / 2., y + 0.2, DEEP - 0.04, 0.4, MILL * 2. - 0.04, 0x5b4a38);
    b.box_(Mat::PAINT, d, left + DEEP, y + 0.24, 0.05, 0.48, MILL * 2., BOARD);
    for h in [0.16, 0.32] {
        b.box_(Mat::RUBBER, d, left + DEEP + 0.026, y + h, 0.004, 0.012, MILL * 2., 0x6e5235);
    }
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * (MILL - 0.025), left + DEEP / 2., y + 0.24, DEEP, 0.48, 0.05, BOARD);
    }
    // The wheel turns beside the wall, its axle stands on two posts.
    let (mid, x, h) = (d + 0.25, left + 0.6, y + 1.04);
    let at = |turn: f64, r: f64, o: f64| b.coord(mid + js::cos(turn) * r, x + o, h + js::sin(turn) * r);
    for i in js::range(0., 16.) {
        let (t, u) = (i * PI / 8., (i + 1.) * PI / 8.);
        for o in [-0.13, 0.13] {
            b.rod(Mat::PAINT, at(t, RIM, o), at(u, RIM, o), 0.035, WHEEL, 0.);
            if i % 2. == 0. {
                b.rod(Mat::PAINT, at(t, 0., o), at(t, RIM, o), 0.022, WHEEL, 0.);
            }
        }
        b.rod(Mat::PAINT, at(t, RIM, -0.13), at(t, RIM, 0.13), 0.03, 0xa9713b, 0.);
    }
    b.rod(Mat::PAINT, at(0., 0., -0.3), at(0., 0., 0.3), 0.05, 0x8a5a2e, 0.);
    for o in [-0.26, 0.26] {
        b.box_(Mat::PAINT, mid, x + o, y + 0.72, 0.07, 0.66, 0.1, WHEEL);
    }
    // The channel that brings the water.
    b.box_(Mat::PAINT, mid - 0.6, x, y + 1.68, 0.24, 0.08, 1.1, 0xa9713b);
    b.box_(Mat::PAINT, mid - 1.05, x, y + 1.02, 0.1, 1.24, 0.1, WHEEL);
    for (o, x, r) in [(-0.6, 0.85, 0.2), (0.95, 0.85, 0.17), (-0.15, 0.95, 0.13)] {
        b.octagon(Mat::PAINT, d + o, left + x, y + 0.4 + r * 0.7, r, r * 1.4, 0x4f7a3e);
    }
}
/// Hills in red, gold and green under a blue sky, water in front.
fn autumn(p: &Pen) {
    const W: f64 = 768.;
    rect(p, "#6fa6d6", 0., 0., W, 480.);
    let rng = random(346.);
    let tones = [0x4f7f86, 0x6c8a4c, 0xc98a34, 0xb4502c, 0xd9a53c, 0x3f6a3c];
    for row in 0..6 {
        for _ in 0..26 {
            p.set_fill_style(hex(tones[(f64::from(row) * 0.8 + rng.next() * 1.9) as usize]));
            p.begin_path();
            p.arc(rng.next() * W, 170. + f64::from(row) * 42. + rng.next() * 40., 26. + rng.next() * 26., 0., PI * 2.);
            p.fill();
        }
    }
    rect(p, "#4d83a0", 0., 400., W, 80.);
    for _ in 0..40 {
        rect(p, "#9cc3d2", rng.next() * W, 404. + rng.next() * 70., 30. + rng.next() * 60., 3.);
    }
}

// ---- Exits ----

/// White tiles beside the stairs of Daechi (1121, 1149, 32497, 47132), only up to
/// the glass where there is some.
static DAECHI: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.95, 0xe4e5df)], slant: None };
static DAECHI_LOW: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.27, 0xe4e5df)], slant: None };
/// Cream ones at Daecheong (34270) and at exit 2 of Ogeum (24616).
static CREAM: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.95, 0xded4c0)], slant: None };
static CREAM_LOW: Kerb = Kerb { wall: Wall::Square, courses: &[(0.03, 0.27, 0xded4c0)], slant: None };
/// Tiles on the inner faces of the walls round the stairs, drawn by k3_north.rs.
pub(super) fn kerb(e: &Entrance) -> Option<&'static Kerb> {
    match (e.station, e.exit) {
        ("대치", _) if e.wall == "glass" => Some(&DAECHI_LOW),
        ("대치", _) => Some(&DAECHI),
        // 41436.
        ("경찰병원", "4") => Some(&DAECHI_LOW),
        ("대청", "2") => Some(&CREAM),
        ("오금", "2") => Some(&CREAM_LOW),
        _ => None,
    }
}
fn dark(e: &Entrance) -> bool {
    matches!((e.station, e.exit), ("가락시장", "1" | "2" | "7") | ("경찰병원", "1" | "2") | ("오금", "1"))
}
/// Whether an exit has a roof of this file. It brings its own posts and panes.
pub fn own_roof(e: &Entrance) -> bool {
    !WEB_LOOK && (dark(e) || e.station == "학여울")
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if dark(e) { dark_house(b, e, s) } else { gatehouse(b, e, s) }
}
/// The exits of the section opened in 2010: a flat dark roof on slim dark posts
/// with lamps across, glass on both sides, low stones beside the mouth (28466,
/// 28467, 24604 and 1177, 20821, 24827, 24615).
fn dark_house(b: &Batch, e: &Entrance, s: &Site) {
    const FRAME: u32 = 0x3c4043;
    const HEAD: f64 = 2.84;
    let (w, l, front, back) = (e.width, e.length, -e.length / 2., e.length / 2.);
    let edge = w / 2. - 0.13;
    let [left, right, ahead, rear] = e.apron;
    let over = |room: f64, most: f64| js::max(0., js::min(most, room - 0.2));
    let out = w / 2. + over(js::min(left, right), 0.25);
    let (tip, tail) = (front - over(ahead, 0.7), back + over(rear, 0.2));
    (s.block)(Mat::PAINT, 0., HEAD + 0.09, (tip + tail) / 2., out * 2., 0.18, tail - tip, FRAME);
    let n = js::round(l / 1.25);
    let step = (l - 0.2) / n;
    for i in js::range_to(0., n) {
        let v = front + 0.1 + i * step;
        (s.block)(Mat::PAINT, 0., HEAD - 0.06, v, w - 0.1, 0.12, 0.09, FRAME);
        let thick = if i == 0. { 0.17 } else { 0.09 };
        for side in [-1., 1.] {
            (s.block)(Mat::PAINT, side * edge, (1.05 + HEAD) / 2., v, thick, HEAD - 1.05, thick, FRAME);
        }
        if i < n {
            (s.block)(Mat::LAMP, 0., HEAD - 0.05, v + step / 2., w * 0.55, 0.03, 0.07, 0xf3f4e6);
        }
    }
    for side in [-1., 1.] {
        (s.block)(Mat::PAINT, side * edge, HEAD - 0.06, 0., 0.09, 0.12, l - 0.1, FRAME);
        (s.block)(Mat::GLASS, side * edge, (1.07 + HEAD) / 2., 0.06, 0.03, HEAD - 1.19, l - 0.3, 0xa9c4c4);
        (s.block)(Mat::BASE, side * (edge + 0.02), 0.48, front + 0.22, 0.38, 0.96, 0.5, 0x96948e);
    }
    let pane = |u: f64, h: f64| (s.point)(u * edge, h, back - 0.05);
    sheet(b, Mat::GLASS, [pane(-1., 0.97), pane(1., 0.97), pane(1., HEAD - 0.1), pane(-1., HEAD - 0.1)], 0xa9c2c6, 1.);
}
/// Hangnyeoul: a white box with dark round holes stands high on white piers before
/// the stairs, under a dark cap, and a light roof of steel and glass runs back from
/// it (35248, 41358, 46538). The real one is several times as wide and has two more
/// piers in the middle.
fn gatehouse(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 2.75;
    const HIGH: f64 = 5.15;
    const DEEP: f64 = 1.1;
    const PIER: f64 = 0.5;
    const PALE: u32 = 0xe6e8e5;
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let [left, right, ahead, _] = e.apron;
    let out = w / 2. + js::max(0., js::min(1., js::min(left, right) - 0.1));
    let mid = front - js::max(0., js::min(0.75, ahead - DEEP / 2. - 0.4));
    let (beam, tall) = (out - PIER / 2., HIGH - LOW);
    for side in [-1., 1.] {
        for v in [mid, back - PIER / 2.] {
            (s.block)(Mat::BASE, side * beam, LOW / 2. - 0.15, v, PIER, LOW + 0.3, PIER, PALE);
        }
        (s.block)(Mat::PAINT, side * beam, LOW - 0.08, (mid + back) / 2., 0.1, 0.16, back - mid, 0xd8dbd8);
    }
    (s.block)(Mat::BASE, 0., (LOW + HIGH) / 2., mid, out * 2., tall, DEEP, PALE);
    (s.block)(Mat::BASE, 0., HIGH + 0.1, mid, out * 2. + 0.16, 0.2, DEEP + 0.16, 0x33363b);
    let name = "Hangnyeoul panels";
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 480., |p, _, _| holes(p));
        b.kit.set(name, Material { map: Some(Arc::new(map)), roughness: 0.8, ..Material::standard() });
    }
    for side in [-1., 1.] {
        let v = mid + side * (DEEP / 2. + 0.006);
        (s.block)(key, 0., (LOW + HIGH) / 2., v, out * 2. - 0.04, tall - 0.04, 0.012, 0xffffff);
        // Channels from top to bottom.
        (s.block)(Mat::PAINT, side * out * 0.6, (LOW + HIGH) / 2., mid - DEEP / 2. - 0.04, 0.07, tall, 0.06, 0xd3d8d9);
    }
    let from = mid + DEEP / 2.;
    let at = |u: f64, v: f64| (s.point)(u * out, LOW + 0.03, v);
    sheet(b, Mat::GLASS, [at(-1., from), at(1., from), at(1., back), at(-1., back)], 0xd5dcc8, 1.);
    let n = js::round((back - from) / 0.8);
    for i in js::range_to(1., n) {
        let v = from + (back - from) * i / n - 0.04;
        (s.block)(Mat::PAINT, 0., LOW - 0.04, v, beam * 2., 0.08, 0.06, 0xd8dbd8);
    }
    (s.block)(Mat::LAMP, 0., LOW - 0.12, 0., 0.07, 0.04, e.length * 0.6, 0xf3f4e6);
}
/// White panels in thin joints, dotted with dark round holes.
fn holes(p: &Pen) {
    const W: f64 = 1024.;
    const H: f64 = 480.;
    rect(p, "#e9ebe8", 0., 0., W, H);
    for i in 1..8 {
        rect(p, "#c3c7c5", f64::from(i) * W / 8., 0., 2., H);
    }
    for i in 1..5 {
        rect(p, "#c3c7c5", 0., f64::from(i) * H / 5., W, 2.);
    }
    let rng = random(346.);
    for i in 0..110 {
        let r = if i % 12 == 0 { 15. + rng.next() * 9. } else { 3. + rng.next() * 7. };
        p.set_fill_style(hex(0x3f444d));
        p.begin_path();
        p.arc(r + rng.next() * (W - 2. * r), r + rng.next() * (H - 2. * r), r, 0., PI * 2.);
        p.fill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::wall_patterns::wall_pattern;

    #[test]
    fn rows_of_the_halls_can_be_read() {
        for id in ["343", "344", "346", "347", "352"] {
            assert!(wall_pattern("K3 hall", id, 0.).is_some(), "{id}");
        }
    }
    #[test]
    fn pictures_can_be_painted() {
        autumn(&Pen::new(768., 480.));
        holes(&Pen::new(1024., 480.));
    }
}
