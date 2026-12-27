//! Boards of the Jichuk platform: long capsules at the head of the columns, the
//! orange strip with three names between them, and floodlights over the capsules.
//! Photographs 4687, 33871, 25155, 55356 and 18755. Sizes are estimates against
//! the columns and the doors.
use crate::canvas::{Pen, hex};
use crate::js::PI;
use crate::lines::Stop;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::korean_signs::same;
use crate::scene::sign_readings::reading;
use crate::scene::signs::Signs;
use crate::scene::station_plaques::{INK, Panel, WHITE, arrow, pill, spread, text};

const HALF: f64 = PI / 2.;
const YELLOW: u32 = 0xd9a11f;
const CAPSULE: [f64; 2] = [2.1, 0.55];
/// Above the rails. The strip begins about where the capsule ends.
const CAPSULE_AT: f64 = 3.86;
const STRIP: f64 = 0.32;
const STRIP_AT: f64 = 4.17;
const NAMES: f64 = 3.6;

/// The capsule on both sides of a column (#33871, #55356).
pub fn capsule(stop: &Stop) -> Panel {
    rimmed(stop, YELLOW, 0x8a6a1c)
}
/// Wondang has the same shape with an orange rim on the tiles under the windows
/// (#26468, taken when its number was still 317). It gives no neighbours.
pub fn wall_capsule(stop: &Stop) -> Panel {
    rimmed(stop, ORANGE, 0xa85428)
}
const ORANGE: u32 = 0xe8713a;
/// On the wall behind the platform at `mid`. The height follows the tiles.
pub fn on_wall(b: &Batch, labels: &Signs, mid: f64, wall: f64, fence: f64, f: f64, side: f64) {
    let [w, h] = CAPSULE;
    let (x, y) = (wall - fence * 0.14, f + 0.98);
    b.box_(Mat::PAINT, mid, x, y, 0.05, h - 0.04, w - h, ORANGE);
    b.face(labels.name_for(fence != side), mid, x - fence * 0.032, y, w, h, -fence * HALF, WHITE_PAINT, 0.);
}
fn rimmed(stop: &Stop, rim: u32, seam: u32) -> Panel {
    let stop = stop.clone();
    Panel::new(CAPSULE[0], CAPSULE[1], 1024., 268., move |p: &Pen, _, _, _| {
        pill(p, 0., 0., 1024., 268., 134., hex(rim));
        pill(p, 22., 22., 980., 224., 112., hex(seam));
        pill(p, 26., 26., 972., 216., 108., hex(0xf4f4f1));
        pill(p, 46., 62., 144., 144., 72., hex(0xe8713a));
        text(p, &stop.code, 118., 137., 70., 118., hex(0x4a3a34), 700, false);
        text(p, &spread(&stop.name, "    "), 530., 98., 92., 480., INK, 700, false);
        text(p, &stop.en, 400., 194., 48., 260., INK, 600, false);
        text(p, reading(&stop.name), 676., 194., 38., 270., INK, 500, false);
    })
}

/// The part of the strip with the names of three stations (#18755, #4687).
pub fn names(stop: &Stop) -> Panel {
    let stop = stop.clone();
    Panel::new(NAMES, STRIP, 2048., 182., move |p: &Pen, side, prev, next| {
        p.set_fill_style(hex(0xe0743a));
        p.fill_rect(0., 0., 2048., 182.);
        let one = |s: &Stop, x: f64, size: f64| {
            pill(p, x - 250., 91. - size * 0.62, size * 1.24, size * 1.24, size * 0.62, WHITE);
            text(p, &s.code, x - 250. + size * 0.62, 95., size * 0.56, size, hex(0xc9582a), 700, false);
            text(p, &spread(&s.name, " "), x - 20., 93., size, 250., WHITE, 700, false);
            text(p, &s.en, x + 190., 66., size * 0.42, 170., WHITE, 500, false);
            text(p, reading(&s.name), x + 190., 118., size * 0.34, 170., WHITE, 500, false);
        };
        one(&stop, 1024., 100.);
        for (other, o) in [(prev, -side), (next, side)] {
            if let Some(other) = other {
                one(other, 1024. + o * 620., 74.);
                if same(other, next) {
                    arrow(p, 1024. + o * 960., 91., o, 76., WHITE);
                }
            }
        }
    })
}

/// A capsule on either side of the column at `d`, and the floodlights over it.
pub fn hang_capsules(b: &Batch, labels: &Signs, d: f64, x: f64, r: f64, lift: f64) {
    let [w, h] = CAPSULE;
    let deep = 0.11;
    for o in [-1., 1.] {
        let q = x + o * (r + 0.03 + deep / 2.);
        b.box_(Mat::PAINT, d, q, CAPSULE_AT, deep, h, w - h, YELLOW);
        for k in [-1., 1.] {
            let at = d + k * (w - h) / 2.;
            b.rod(Mat::PAINT, b.coord(at, q - deep / 2., CAPSULE_AT), b.coord(at, q + deep / 2., CAPSULE_AT), h / 2., YELLOW, 0.);
        }
        b.face(labels.pole_at(o < 0.), d, q + o * (deep / 2. + 0.006 + lift), CAPSULE_AT, w, h, o * HALF, WHITE_PAINT, 0.);
        // One light looks at the platform.
        let y = CAPSULE_AT + h / 2. + 0.24;
        b.box_(Mat::STEEL, d, q, y - 0.2, 0.04, 0.12, 0.04, 0x4c5052);
        b.box_r(Mat::STEEL, d, q, y, 0.17, 0.32, 0.3, 0x6d7274, 0., 0., -o * 0.35);
        b.box_r(Mat::STEEL, d, q + o * 0.08, y - 0.03, 0.02, 0.26, 0.24, 0xcfd4d2, 0., 0., -o * 0.35);
    }
    // Two more look along it.
    for k in [-1., 1.] {
        let (at, y) = (d + k * 0.42, CAPSULE_AT + h / 2. + 0.2);
        b.box_(Mat::STEEL, d + k * 0.28, x, y, 0.04, 0.04, 0.3, 0x4c5052);
        b.box_(Mat::STEEL, at, x, y, 0.3, 0.3, 0.16, 0x6d7274);
        b.box_(Mat::STEEL, at + k * 0.085, x, y, 0.24, 0.24, 0.012, 0xcfd4d2);
    }
}
const WHITE_PAINT: u32 = 0xffffff;

/// The strip between two columns `pitch` apart.
pub fn strip(b: &Batch, labels: &Signs, mid: f64, x: f64, pitch: f64, named: bool, side: f64, lift: f64) {
    let long = pitch - 0.7;
    b.box_(Mat::PAINT, mid, x, STRIP_AT, 0.12, STRIP, long, 0xe39c2f);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, mid, x, STRIP_AT + s * (STRIP / 2. + 0.02), 0.15, 0.04, long, 0x33363a);
        if named {
            let w = NAMES.min(long);
            b.face(labels.name_for(s == side), mid, x + s * (0.066 + lift), STRIP_AT, w, STRIP * w / NAMES, s * HALF, WHITE_PAINT, 0.);
        }
        b.box_(Mat::STEEL, mid + s * long * 0.36, x, STRIP_AT + 0.35, 0.04, 0.36, 0.04, 0x6f7474);
    }
}
