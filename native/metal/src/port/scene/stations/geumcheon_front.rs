//! Station house of Geumcheon-gu Office (P144) on its square in the east,
//! photographs 18591, 19471 and 20582: two storeys of red brick between pale
//! pillars under a broad pale parapet, a green roof with a pale room and two
//! louvred boards that carry the name, and to the north a sloping sheet on
//! columns before the glazed stairs with their blue roof, dark glass lift
//! towers and a small pale house. A low brick building follows in the south.
//!
//! The back wall, its length and the parts in the north are OSM 315014332. The
//! outline draws the southern part only 7.5 m deep. The photographs from above
//! show one roof of even depth, so the street wall follows the line of the
//! northern part all the way. Heights follow the hall of the app. The low
//! building and the round bed on the square are estimates.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const BRICK: u32 = 0x8c4434;
const COURSE: u32 = 0x73382c;
const PALE: u32 = 0xdcd9d0;
const SHADE: u32 = 0xb4b1a8;
const GREEN: u32 = 0x3f9c80;
const BLUE: u32 = 0x4b93c4;
const PANE: u32 = 0x46555a;
const DARK: u32 = 0x23383a;
const FRAME: u32 = 0xe8e8e3;
/// Half the length of the house, and its back wall.
const HALF: f64 = 20.75;
const BACK: f64 = -16.4;
const BAYS: f64 = 5.;

/// Street wall, from south to north.
fn street(t: f64) -> Frame {
    chord([-7379.3, 12264.3], [-7393.1, 12225.1], t)
}
/// Back wall, seen from the platforms: from north to south.
fn back(t: f64) -> Frame {
    chord([-7408.57, 12230.55], [-7394.77, 12269.75], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn geumcheon_front(b: &Batch, floor: f64) {
    b.on_axis(street, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        wall(&f, high, "geumcheon-roof-east", true);
        body(&f, high);
        entrance(&f, high);
        house(&f, high);
        annex(&f);
        square(&f);
    });
    b.on_axis(back, || {
        if let Some(f) = StreetFace::on_map(b) {
            wall(&f, floor - f.level, "geumcheon-roof-west", false);
        }
    });
}
/// Top of the parapet above the floor of the hall.
const TOP: f64 = 4.2;

fn low(f: &StreetFace, [a, z]: [f64; 2], v: f64) -> f64 {
    js::min_of([a, (a + z) / 2., z].map(|a| f.ground(a, v))) - 0.6
}
/// Brick between pillars with rows of windows, `v` = 0 its plane.
fn wall(f: &StreetFace, high: f64, id: &str, shops: bool) {
    let top = high + TOP;
    let (sill, head) = (top - 4.9, top - 2.1);
    let foot = low(f, [-HALF, HALF], 0.);
    f.slab(PANEL, [-HALF - 0.12, HALF + 0.12], [-0.4, 0.14], [head, top], PALE);
    f.slab(PANEL, [-HALF - 0.12, HALF + 0.12], [-0.4, 0.2], [top - 0.12, top], SHADE);
    let shelf = 3.7;
    f.slab(PANEL, [-HALF, HALF], [-0.3, 0.], [if shops { shelf } else { foot }, sill], BRICK);
    for y in js::upto(js::max(shelf, foot) + 0.35, sill - 0.1, 0.35) {
        f.slab(Mat::BASE, [-HALF, HALF], [0., 0.006], [y - 0.012, y + 0.012], COURSE);
    }
    let bay = 2. * HALF / BAYS;
    for i in js::range(0., BAYS) {
        let (a, z) = (-HALF + i * bay + 0.35, -HALF + (i + 1.) * bay - 0.35);
        // Five lights with a rail near the top.
        f.slab(f.glass(), [a, z], [-0.2, -0.12], [sill, head], PANE);
        for k in js::range_to(0., 5.) {
            let x = a + (z - a) * k / 5.;
            f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [-0.14, -0.04], [sill, head], FRAME);
        }
        for y in [sill + 0.05, sill + 1.9, head - 0.05] {
            f.slab(Mat::PAINT, [a, z], [-0.14, -0.05], [y - 0.05, y + 0.05], FRAME);
        }
        f.slab(PANEL, [a, z], [-0.2, 0.08], [sill - 0.12, sill], PALE);
        if shops {
            // Shops and rooms in the shade behind the pillars.
            f.slab(PANEL, [a, z], [-0.3, 0.12], [shelf - 0.25, shelf + 0.05], PALE);
            f.slab(PANEL, [a, z], [-1.7, -1.5], [foot, shelf], 0x6b3c32);
            f.slab(f.glass(), [a + 0.8, z - 0.8], [-1.5, -1.46], [0.7, 2.7], DARK);
            f.slab(Mat::PAINT, [a + 0.8, z - 0.8], [-1.48, -1.4], [2.7, 2.8], FRAME);
        } else {
            f.slab(f.glass(), [a + 2.4, z - 2.4], [0., 0.02], [sill - 3.6, sill - 2.2], PANE);
            f.slab(Mat::PAINT, [a + 2.3, z - 2.3], [0., 0.06], [sill - 3.7, sill - 3.6], FRAME);
        }
    }
    for i in js::range_to(0., BAYS) {
        let a = -HALF + i * bay;
        f.slab(PANEL, [a - 0.35, a + 0.35], [-0.4, 0.16], [foot, head], PALE);
    }
    name(f, top, id, if shops { [-7.5, 6.5] } else { [-2.5, 11.5] });
}
/// White louvres on a frame with the name in blue.
fn name(f: &StreetFace, top: f64, id: &str, [a, z]: [f64; 2]) {
    let (low, high, v) = (top + 0.5, top + 3.9, -0.7);
    for y in js::upto(low, high, 0.24) {
        f.slab(Mat::PAINT, [a, z], [v - 0.03, v], [y, y + 0.12], 0xe9ebe9);
    }
    for x in js::upto(a, z + 0.01, (z - a) / 7.) {
        f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [v - 0.14, v - 0.04], [top - 0.2, high], 0xb8bcbb);
        f.rod([x, v - 0.1, high - 0.3], [x, v - 2.1, top - 0.4], 0.04, 0xa9adac);
    }
    let key = cut_letters(f.b, id, [2048., 480.], &[("금천구청역", 0.38, 0.52, 0.06, 0x2b3f98), ("Geumcheon-gu Office Station  衿川區廳驛", 0.84, 0.17, 0.02, 0x2b3f98)]);
    let w = (z - a) * 0.96;
    f.sign(key, (a + z) / 2., v + 0.04, (low + high) / 2., w, js::min(w * 480. / 2048., high - low));
}
/// Ends, roof and the room on it.
fn body(f: &StreetFace, high: f64) {
    let top = high + TOP;
    for (a, z) in [(-HALF, -HALF + 0.3), (HALF - 0.3, HALF)] {
        let foot = js::min(f.ground(a, 0.), f.ground(a, BACK)) - 0.6;
        f.slab(PANEL, [a, z], [BACK + 0.3, -0.3], [foot, top - 2.1], BRICK);
        f.slab(PANEL, [a - 0.12, z + 0.12], [BACK, 0.], [top - 2.1, top], PALE);
    }
    f.slab(PANEL, [-HALF + 0.3, HALF - 0.3], [BACK + 0.3, -0.3], [top - 0.9, top - 0.7], GREEN);
    let (room, up) = ([7.2, 15.2], top + 2.7);
    f.slab(PANEL, room, [-12.6, -6.2], [top - 0.7, up], PALE);
    f.slab(PANEL, [room[0] + 0.2, room[1] - 0.2], [-12.4, -6.4], [up, up + 0.03], GREEN);
    for o in [-0.05, 0.02] {
        f.slab(f.glass(), [10.2, 11.8], if o < 0. { [-12.63, -12.6] } else { [-6.2, -6.17] }, [top + 0.7, top + 1.6], PANE);
    }
    for (a, v) in [(-17., -4.), (-12.5, -12.8), (3., -13.4), (17.6, -4.4)] {
        f.box_(PANEL, a, v, top - 0.35, 1.1, 0.7, 0.8, 0xc6c8c4);
    }
}
/// Dark glass between green posts, a lift behind it.
fn tower(f: &StreetFace, [a, z]: [f64; 2], [u, v]: [f64; 2], top: f64) {
    let foot = js::min(f.ground(a, v), f.ground(z, v)) - 0.6;
    f.slab(f.glass(), [a, z], [u, v], [foot, top], DARK);
    for y in js::upto(foot + 0.6, top, 2.2) {
        f.slab(Mat::PAINT, [a - 0.03, z + 0.03], [u - 0.03, v + 0.03], [y - 0.05, y + 0.05], 0x3d5452);
    }
    for x in [a, z] {
        for w in [u, v] {
            f.box_(Mat::PAINT, x, w, (foot + top) / 2., 0.16, top - foot, 0.16, 0x3d5452);
        }
    }
    f.slab(PANEL, [a - 0.15, z + 0.15], [u - 0.15, v + 0.15], [top, top + 0.35], 0x8f9a97);
}
/// Sloping sheet on columns, the glazed stairs behind it and way in 1.
fn entrance(f: &StreetFace, high: f64) {
    let ends = [HALF + 0.4, 35.];
    let (near, far) = (0.6, -11.6);
    let sheet = |v: f64| 5.9 + 0.9 * (v - far) / (near - far);
    for (o, color) in [(0., 0x7f968d), (-0.3, 0xc9ccc6)] {
        let (p, q) = (sheet(near) + o, sheet(far) + o);
        f.quad(PANEL, [[ends[0], near, p], [ends[1], near, p], [ends[1], far, q], [ends[0], far, q]], color, 2.4);
    }
    f.slab(PANEL, ends, [near - 0.05, near + 0.05], [sheet(near) - 0.45, sheet(near) + 0.06], PALE);
    for a in ends {
        f.quad(PANEL, [[a, near, sheet(near) - 0.45], [a, far, sheet(far) - 0.45], [a, far, sheet(far) + 0.06], [a, near, sheet(near) + 0.06]], PALE, 2.4);
    }
    for a in js::upto(ends[0] + 1.2, ends[1], 1.2) {
        f.rod([a, near, sheet(near) + 0.02], [a, far, sheet(far) + 0.02], 0.03, 0x9fb0a8);
    }
    for v in [-0.4, -5.8] {
        for a in [ends[0] + 0.8, (ends[0] + ends[1]) / 2., ends[1] - 0.8] {
            f.pole(PANEL, a, v, [f.ground(a, v) - 0.2, sheet(v) - 0.28], 0.22, PALE);
        }
    }
    // Stairs behind glass, up to the hall over the tracks.
    let (wall, rear) = (far - 0.2, -16.2);
    let roof = high + 3.3;
    let stairs = [HALF + 0.4, 37.4];
    let foot = low(f, stairs, wall);
    f.slab(f.glass(), stairs, [rear, wall], [3.4, roof], DARK);
    f.slab(PANEL, stairs, [rear, wall + 0.02], [foot, 0.5], SHADE);
    f.slab(PANEL, stairs, [rear, wall + 0.03], [3.2, 3.6], PALE);
    f.slab(PANEL, stairs, [rear, wall + 0.03], [high - 0.6, high], PALE);
    f.slab(PANEL, [stairs[0], stairs[1] + 0.2], [rear - 0.2, wall + 0.35], [roof, roof + 0.4], PALE);
    f.slab(PANEL, [stairs[0], stairs[1]], [rear, wall + 0.15], [roof + 0.4, roof + 0.5], BLUE);
    for a in js::upto(stairs[0], stairs[1] + 0.1, 1.7) {
        f.slab(Mat::PAINT, [a - 0.05, a + 0.05], [wall, wall + 0.08], [0.5, roof], 0x55706c);
    }
    let door = [24.2, 29.8];
    f.slab(PANEL, [stairs[0], door[0]], [wall - 0.2, wall], [0., 3.2], PALE);
    f.slab(f.glass(), [door[1], stairs[1]], [wall - 0.1, wall], [0.5, 3.2], PANE);
    f.doorway(door, wall + 0.05, 3., 0xb9bfc0);
    f.box_(Mat::LAMP, 27., -5.6, sheet(-5.6) - 0.36, 1.2, 0.05, 0.14, 0xeef2f4);
    let sign = entrance_board(f.b, "geumcheon-way-in-1", &[("P144", "#2a62b8")], ["금천구청", "Geumcheon-gu Office", "衿川區廳"], "1");
    let (w, h) = (6., 6. * 176. / 1536.);
    let a = (ends[0] + ends[1]) / 2.;
    f.box_(Mat::PAINT, a, near + 0.1, sheet(near) - 0.1, w + 0.08, h + 0.08, 0.1, 0x1d4f9e);
    f.sign(sign, a, near + 0.17, sheet(near) - 0.1, w, h);
    tower(f, [17.4, 20.], [0.2, 2.3], high + 2.4);
    tower(f, [HALF + 0.5, HALF + 3.1], [wall + 0.1, wall + 2.4], roof + 1.4);
}
/// Small house of two storeys with an outside gallery.
fn house(f: &StreetFace, high: f64) {
    let ([a, z], [u, v]) = ([37.8, 47.], [-6.2, -0.6]);
    let top = js::min(6.6, high);
    let foot = low(f, [a, z], v);
    f.slab(PANEL, [a, z], [u, v], [foot, top], PALE);
    f.slab(PANEL, [a - 0.3, z + 0.2], [u - 0.2, v + 1.3], [top, top + 0.25], 0x5c5a54);
    f.slab(PANEL, [a, z], [v, v + 1.2], [3.2, 3.4], SHADE);
    for y in [3.8, 4.3] {
        f.rod([a, v + 1.15, y], [z, v + 1.15, y], 0.03, 0xb9bdbd);
    }
    for x in js::upto(a, z + 0.1, (z - a) / 4.) {
        f.pole(Mat::PAINT, x, v + 1.15, [f.ground(x, v + 1.15) - 0.1, top], 0.05, 0xb9bdbd);
    }
    for x in [a + 1.3, a + 3.6, a + 5.9, a + 8.] {
        f.slab(f.glass(), [x - 0.7, x + 0.7], [v, v + 0.03], [4.2, 5.7], PANE);
        f.slab(f.glass(), [x - 0.8, x + 0.8], [v, v + 0.03], [0.4, 2.5], DARK);
    }
    f.slab(f.glass(), [z, z + 0.03], [-4.6, -2.8], [4.2, 5.4], PANE);
}
/// Low brick building in the south, further from the tracks than the house.
fn annex(f: &StreetFace) {
    let ([a, z], [u, v]) = ([-56., -28.], [-12.6, -5.]);
    let top = 3.7;
    let foot = js::min(low(f, [a, z], u), low(f, [a, z], v));
    f.slab(PANEL, [a, z], [u, v], [foot, top], BRICK);
    f.slab(PANEL, [a - 0.2, z + 0.2], [u - 0.2, v + 0.2], [top, top + 0.35], 0xa9a59b);
    for x in js::upto(a + 2.6, z - 1.5, 4.4) {
        for w in [[u - 0.02, u], [v, v + 0.02]] {
            f.slab(f.glass(), [x - 0.8, x + 0.8], w, [1.3, 2.7], PANE);
        }
    }
}
/// Paving, and the round bed with a pale rim before the northern bays.
fn square(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [-HALF, 47.], [-1.4, 13.], 0xa9a69f, 1.6, 0.01);
    f.pave(worn, [HALF, 37.], [-11.6, -1.4], 0xa9a69f, 1.6, 0.01);
    let (a, v, n) = (12., 9., 28.);
    if !f.free(a, v, 4.6) {
        return;
    }
    let y = f.ground(a, v);
    let ring = |r: f64, i: f64| {
        let (s, c) = js::sin_cos(2. * PI * i / n);
        [a + r * c, v + r * s]
    };
    for i in js::range(0., n) {
        for (r, q, h, g, color) in [(3.9, 3.9, 0., 0.45, 0xc9c5ba), (3.9, 3.4, 0.45, 0.45, 0xd6d2c7), (3.4, 0., 0.42, 0.42, 0x8a7a62)] {
            let ([a0, v0], [a1, v1], [a2, v2], [a3, v3]) = (ring(r, i), ring(r, i + 1.), ring(q, i + 1.), ring(q, i));
            f.quad(PANEL, [[a0, v0, y + h - if h == 0. { 0.3 } else { 0. }], [a1, v1, y + h - if h == 0. { 0.3 } else { 0. }], [a2, v2, y + g], [a3, v3, y + g]], color, 2.4);
        }
    }
}
