//! U Line from Balgok to Tapseok: parts found by comparing the stations with
//! their photographs. Numbers are photographs in the ledger. Places and sizes
//! that no photograph fixes are marked as estimates.
use super::hall_fittings::{exit_light, print};
use super::idle_edge::door_rails;
use super::line2_halls::Upper;
use crate::canvas::{Pen, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::CANOPY_LAMP;

const AMBER: &str = "#e39a21";
const SLATE: &str = "#35322f";
const INK: &str = "#26252a";
/// Lattice on the door glass.
const FRET: u32 = 0xb18a35;

pub fn here(line: &str) -> bool {
    !WEB_LOOK && line.starts_with("Kj")
}

fn disc(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}

/// Wheelchair in white, for a sheet of 208 by 256.
pub fn chair(p: &Pen) {
    disc(p, "#fff", 92., 44., 17.);
    p.set_stroke_style(css("#fff"));
    p.set_line_width(17.);
    p.begin_path();
    p.move_to(92., 70.);
    p.line_to(98., 140.);
    p.line_to(146., 140.);
    p.line_to(166., 200.);
    p.stroke();
    p.begin_path();
    p.move_to(94., 104.);
    p.line_to(140., 104.);
    p.stroke();
    p.set_line_width(13.);
    p.begin_path();
    p.arc(98., 172., 50., -0.1, PI * 1.35);
    p.stroke();
}

/// Thin gold lines round a pane with a fret in each corner (447, 6462, 6768,
/// 31123, 36427, 36433, 36441, 44729). The spacing of the lines is an estimate.
fn fret(k: &Batch, d: f64, x: f64, low: f64, high: f64, half: f64) {
    const T: f64 = 0.007;
    let up = |o: f64, y0: f64, y1: f64| k.box_(Mat::PAINT, d + o, x, (y0 + y1) / 2., 0.034, y1 - y0, T, FRET);
    let across = |o: f64, y: f64, l: f64| k.box_(Mat::PAINT, d + o, x, y, 0.034, T, l, FRET);
    for i in [0., 0.045] {
        for s in [-1., 1.] {
            up(s * (half - i), low + 0.13, high - 0.13);
        }
        across(0., low + i, 2. * half - 0.26);
        across(0., high - i, 2. * half - 0.26);
    }
    for s in [-1., 1.] {
        for (foot, t) in [(low, 1.), (high, -1.)] {
            for i in [0., 0.045, 0.09, 0.135] {
                let y = foot + t * 0.0675;
                up(s * (half - i), y - 0.071, y + 0.071);
                across(s * (half - 0.0675), foot + t * i, 0.142);
            }
        }
    }
}
/// A moving leaf: a broad black border and the lattice, without any band or
/// number (447, 31123, 43855, 44729).
pub fn leaf(k: &Batch, d: f64, x: f64, f: f64, span: f64) {
    for s in [-1., 1.] {
        k.box_(Mat::RUBBER, d + s * (span / 2. - 0.05), x, f + 1.17, 0.044, 2.06, 0.1, 0x1d2022);
    }
    fret(k, d, x, f + 0.3, f + 2.02, span / 2. - 0.13);
}
/// A fixed pane, with the lattice and the small yellow and white notice in the
/// upper corner (31123, 43855, 44729).
pub fn pane(b: &Batch, d: f64, x: f64, s: f64, f: f64, l: f64) {
    if l < 0.6 {
        return;
    }
    fret(b, d, x, f + 0.34, f + 2.04, l / 2. - 0.16);
    let at = d + l / 2. - 0.17;
    b.box_(Mat::PAINT, at, x + s * 0.02, f + 1.94, 0.008, 0.13, 0.11, 0xe9ebe8);
    b.box_(Mat::PAINT, at, x + s * 0.022, f + 1.985, 0.008, 0.04, 0.11, 0xe8c12c);
}
/// What stands between two doors. `x` is the middle of the door frames and
/// `gap` runs from `lo` to `hi`.
#[allow(clippy::too_many_arguments)]
pub fn between(b: &Batch, id: &str, i: usize, count: usize, [lo, hi]: [f64; 2], x: f64, s: f64, f: f64) {
    let gap = hi - lo;
    if gap < 1.2 {
        return;
    }
    let panes = js::ceil(gap / 1.68);
    let post = lo + gap / panes * js::max(1., js::floor(panes / 2.));
    if i == count / 2 {
        // White cabinet with a red head, the telephone and an extinguisher
        // behind a red door (450, 456, 457, 6463, 29211, 31140). One to a
        // platform, its place an estimate.
        let d = if panes > 1. { post } else { (lo + hi) / 2. };
        b.box_(Mat::PAINT, d, x + s * 0.07, f + 1.13, 0.16, 2.26, 0.36, 0xe6e8e7);
        b.box_(Mat::PAINT, d, x + s * 0.16, f + 2.07, 0.06, 0.24, 0.36, 0xc0262c);
        b.box_(Mat::RUBBER, d, x + s * 0.155, f + 1.42, 0.012, 0.36, 0.2, 0x3c4246);
        b.box_(Mat::PAINT, d, x + s * 0.155, f + 0.5, 0.014, 0.66, 0.3, 0xb8262b);
        b.box_(Mat::BASE, d, x + s * 0.164, f + 0.62, 0.008, 0.06, 0.2, 0xeceae6);
        return;
    }
    // List of the stations on a black strip, white dots and one lit yellow
    // (447, 44729, 29211).
    if panes > 1. {
        let own = id.strip_prefix("U1").and_then(|n| n.parse::<f64>().ok()).unwrap_or(10.) - 10.;
        let own = if own > 6. { own - 1. } else { own };
        b.box_(Mat::RUBBER, post, x + s * 0.026, f + 1.13, 0.02, 2.2, 0.085, 0x17191a);
        for k in js::range(0., 15.) {
            let y = f + 1.72 - k * 0.062;
            b.box_(Mat::PAINT, post - 0.026, x + s * 0.038, y, 0.006, 0.014, 0.014, if k == own { 0xf0c92e } else { 0xe9ebea });
            b.box_(Mat::PAINT, post + 0.01, x + s * 0.038, y, 0.005, 0.013, 0.038, 0xd2d5d5);
        }
    }
    // Blue wheelchair mark on the pane beside one door (29211, 29339, 29345,
    // 29349, 29353, 29355, 29357). Which door is an estimate.
    if i == 1 {
        let key = print(b, "Uijeongbu wheelchair mark", 208., 256., 0.92, |p| {
            rect(p, "#1f6fc0", 0., 0., 208., 256.);
            chair(p);
        });
        b.face(key, hi - gap / panes / 2., x - s * 0.02, f + 0.86, 0.32, 0.4, s * HALF, WHITE, 0.);
    }
}
/// A single row of tubes over the door heads (8931, 8958, 8971, 8985, 29369).
/// Height and pitch are estimates.
pub fn tubes(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64) {
    let (q, y) = (x + s * 0.1, f + 3.42);
    b.box_(Mat::STEEL, (a + z) / 2., q, y + 0.045, 0.06, 0.04, z - a - 0.6, 0xa7adb0);
    let n = js::max(1., js::floor((z - a - 0.6) / 1.5));
    for i in js::range(0., n) {
        let d = a + (z - a) * (i + 0.5) / n;
        b.box_(CANOPY_LAMP, d, q, y, 0.05, 0.05, 1.2, 0xf4f7ff);
        b.box_(Mat::STEEL, d, q, (y + 0.05 + f + 2.93) / 2., 0.025, y + 0.05 - f - 2.93, 0.025, 0xa7adb0);
    }
}

/// Cream emergency lamp with a green plate beside the exit board over the
/// stairs (4397, 4398, 4404, 4406, 40502, 44711, 45991).
pub fn exit_lamp(b: &Batch, d: f64, x: f64, f: f64, roof: f64) {
    let y = f + 2.64;
    b.box_(Mat::PAINT, d, x, y, 0.62, 0.14, 0.12, 0xe4dcc3);
    for s in [-1., 1.] {
        for o in [-0.22, 0.22] {
            b.box_(Mat::RUBBER, d + s * 0.062, x + o, y, 0.085, 0.085, 0.006, if o < 0. { 0x8b8371 } else { 0xf3f1e6 });
        }
        b.box_(Mat::STEEL, d, x + s * 0.2, (y + 0.07 + roof) / 2., 0.022, roof - y - 0.07, 0.022, 0x3a3f43);
    }
    exit_light(b, d, x, y - 0.25, 0.);
}
/// Two steel stands with clear bags beside the drink machine (36424, 36428,
/// 36434, 36438, 36442, 36448, 36453, 36457, 36462, 36467, 36471, 20234).
pub fn bins(b: &Batch, d: f64, x: f64, f: f64) {
    for o in [-0.23, 0.23] {
        b.box_(Mat::GLASS, d + o, x, f + 0.42, 0.38, 0.72, 0.38, 0xe6eaea);
        b.box_(Mat::RUBBER, d + o, x, f + 0.18, 0.3, 0.2, 0.3, if o < 0. { 0x8c7a62 } else { 0xc9cbc8 });
        for h in [0.04, 0.82] {
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, d + o + s * 0.2, x, f + h, 0.42, 0.03, 0.02, 0xbfc4c6);
                b.box_(Mat::STEEL, d + o, x + s * 0.2, f + h, 0.02, 0.03, 0.42, 0xbfc4c6);
            }
        }
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                b.box_(Mat::STEEL, d + o + s * 0.2, x + t * 0.2, f + 0.42, 0.018, 0.82, 0.018, 0xbfc4c6);
            }
        }
    }
}
/// Black and yellow edges on the column by the escalator (20233, 31131, 33231,
/// 33237, 33241). `x` is the face of the column and `s` its way out. `off` is
/// the distance from the head of the stairs, so the column is an estimate.
pub fn post_edges(b: &Batch, id: &str, off: f64, d: f64, x: f64, s: f64, f: f64) {
    if WEB_LOOK || !matches!(id, "U114" | "U118" | "U120") || js::abs(off) > 3.65 {
        return;
    }
    let key = print(b, "Uijeongbu column edge", 32., 512., 0.92, |p| {
        rect(p, "#e6bd2b", 0., 0., 32., 512.);
        p.set_fill_style(css("#1d1d1c"));
        for i in 0..10 {
            let y = f64::from(i) * 56. - 20.;
            p.begin_path();
            p.move_to(0., y + 30.);
            p.line_to(32., y);
            p.line_to(32., y + 28.);
            p.line_to(0., y + 58.);
            p.fill();
        }
    });
    for o in [-0.209, 0.209] {
        b.face(key, d + o, x + s * 0.006, f + 1.02, 0.07, 1.3, s * HALF, WHITE, 0.);
    }
}

/// The temporary platform in the depot has steel railings that leave the doors
/// free instead of screens, and two black stones at each door (23744, 41525).
#[allow(clippy::too_many_arguments)]
pub fn depot_edge(b: &Batch, id: &str, doors: &[f64], edge: f64, s: f64, f: f64, width: f64, [a, z]: [f64; 2]) -> bool {
    if WEB_LOOK || b.course.line.code != "KjD" || id != "임시" {
        return false;
    }
    door_rails(b, doors, edge + s * 0.3, f, width, a, z);
    for &d in doors {
        for o in [-1., 1.] {
            let p = |u: f64, x: f64| b.coord(d + o * u, edge + s * x, f + super::floor_print::SHEET);
            b.quad(Mat::BASE, p(0.44, 0.76), p(0.59, 0.6), p(0.6, 0.6), p(0.75, 0.76), 0x2c2d2f, 1.);
        }
    }
    true
}

/// The hall below the platforms.
pub fn hall(b: &Batch, st: &Platform, upper: &Upper) {
    let hall = upper.hall;
    if !here(&b.course.line.code) || !hall.under || hall.flights.is_empty() {
        return;
    }
    over_ring(b, st, upper);
    machines(b, upper);
    notices(b, upper);
}
/// One board in the ring of the ceiling: both neighbours and the way to the
/// trains over a dark strip (31117, 31121, 31126, 31130, 31134, 31138, 31142,
/// 31146, 32993, 43839, 43868, 44710, 44757). What the side towards the trains
/// says is an estimate.
fn over_ring(b: &Batch, st: &Platform, upper: &Upper) {
    let hall = upper.hall;
    let c = &b.course;
    let name = |i: Option<usize>| i.and_then(|i| c.stations.get(i)).map(|s| (s.stop.name.replacen("경전철", "", 1), s.stop.en.clone()));
    // The platform of the course's own track is the one nearest to it.
    let xs = || hall.flights.iter().map(|w| w.x);
    let own = xs().min_by(|p, q| js::abs(*p).total_cmp(&js::abs(*q))).unwrap_or(0.);
    let right = own < xs().sum::<f64>() / hall.flights.len() as f64;
    let (next, last) = (name(Some(st.index + 1)), name(st.index.checked_sub(1)));
    let ways = if right { [last, next] } else { [next, last] };
    let foot = |p: &Pen, words: &[(&str, f64)]| {
        rect(p, AMBER, 0., 0., 1024., 180.);
        rect(p, SLATE, 0., 180., 1024., 76.);
        for &(t, x) in words {
            write(p, t, x, 220., 28., 210., "#fff", 600);
        }
    };
    let field = |p: &Pen, x: f64, turn: f64| {
        rect(p, INK, x - 48., 42., 96., 96.);
        rect(p, "#fff", x - 44., 46., 88., 88.);
        arrow(p, x, 90., 30., turn, INK);
    };
    let id = format!("Uijeongbu hall {} {}", st.stop.code, js::string(c.dir));
    let tracks = print(b, &format!("{id} tracks"), 1024., 256., 0.95, |p| {
        foot(p, &[("엘리베이터", 130.), ("승차권 자동발매기", 385.), ("화장실", 640.), ("엘리베이터", 890.)]);
        for (way, s) in ways.iter().zip([-1., 1.]) {
            let Some((ko, en)) = way else { continue };
            field(p, 512. + s * 446., s * PI / 4.);
            write(p, ko, 512. + s * 300., 76., 50., 176., INK, 700);
            write(p, en, 512. + s * 300., 128., 24., 176., INK, 500);
        }
        disc(p, "#f3dca6", 395., 90., 50.);
        disc(p, AMBER, 395., 90., 45.);
        write(p, "의정부", 395., 76., 25., 74., INK, 700);
        write(p, "경전철", 395., 104., 25., 74., INK, 700);
        write(p, "타는 곳", 566., 72., 62., 205., INK, 700);
        write(p, "Track | 乘車", 566., 130., 28., 200., INK, 500);
    });
    let out = print(b, "Uijeongbu hall way out", 1024., 256., 0.95, |p| {
        foot(p, &[("엘리베이터  Elevator", 290.), ("화장실  Toilet", 750.)]);
        field(p, 306., 0.);
        write(p, "나가는 곳", 590., 72., 78., 370., INK, 700);
        write(p, "Exit | 出口", 520., 138., 36., 240., INK, 500);
    });
    let (d, x) = ((hall.a + hall.gate) / 2., (hall.left + hall.right) / 2.);
    let (w, h, y) = (2.6, 0.65, hall.y + 2.5);
    b.box_(Mat::STEEL, d, x, y + h / 2. + 0.03, w + 0.04, 0.07, 0.13, 0x9a9da0);
    b.box_(Mat::RUBBER, d, x, y, w + 0.02, h + 0.02, 0.1, 0x3a3734);
    b.face(tracks, d + 0.056, x, y, w, h, PI, WHITE, 0.);
    b.face(out, d - 0.056, x, y, w, h, 0., WHITE, 0.);
    let top = js::max(upper.top, y + h / 2. + 0.1);
    for o in [-0.95, 0.95] {
        b.box_(Mat::STEEL, d, x + o, (y + h / 2. + 0.06 + top) / 2., 0.03, top - y - h / 2. - 0.06, 0.03, 0x8d9295);
    }
}
/// Two machines in one steel frame in the wall under the network map, a bill
/// changer on one side and the tall machine that returns deposits by the gates
/// (30924, 31138, 35938, 36517, 43840, 43869, 44755, 45995, 45996). The wall is
/// taken from the shared plan of the halls, sizes are estimates.
fn machines(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let (x, y) = (hall.left, hall.y);
    let fits = |d: f64, half: f64| d + half < hall.z - 0.05 && (upper.bare)(d, half, 0);
    let pair = hall.gate + 3.3;
    if fits(pair, 0.9) {
        let front = print(b, "Uijeongbu ticket machines", 512., 432., 1., |p| {
            rect(p, "#8f9293", 0., 0., 512., 432.);
            for x in [8., 260.] {
                rect(p, "#b9bcbc", x, 6., 244., 420.);
                rect(p, "#16305f", x + 10., 14., 224., 46.);
                write(p, "승차권 발매·교통카드 충전기", x + 122., 37., 20., 210., "#fff", 700);
                rect(p, "#1b1e20", x + 10., 76., 172., 142.);
                rect(p, "#9fc4c6", x + 26., 92., 140., 104.);
                for (k, ink) in ["#d8643c", "#d9b23a", "#5a9d52", "#4a7fb5"].into_iter().enumerate() {
                    rect(p, ink, x + 34. + k as f64 * 32., 128., 27., 27.);
                }
                rect(p, "#23479c", x + 194., 76., 40., 60.);
                for (u, v, w, h, ink) in [
                    (12., 236., 70., 24., "#23479c"),
                    (12., 268., 70., 34., "#202326"),
                    (12., 312., 70., 24., "#23479c"),
                    (12., 344., 70., 50., "#202326"),
                    (92., 236., 62., 70., "#202326"),
                    (92., 320., 62., 74., "#2a2d30"),
                    (164., 236., 70., 92., "#2f5fc0"),
                    (164., 340., 70., 40., "#202326"),
                ] {
                    rect(p, ink, x + u, v, w, h);
                }
                rect(p, "#d9c02e", x + 12., 406., 222., 8.);
            }
        });
        b.box_(Mat::STEEL, pair, x + 0.04, y + 1.17, 0.08, 1.5, 1.74, 0xa9adae);
        b.face(front, pair, x + 0.084, y + 1.17, 1.66, 1.4, HALF, WHITE, 0.);
        b.box_(Mat::STEEL, pair, x + 0.07, y + 0.4, 0.14, 0.05, 1.76, 0xc3c6c7);
        let map = print(b, "Uijeongbu hall network map", 640., 480., 0.92, |p| {
            rect(p, "#e08a22", 0., 0., 640., 480.);
            rect(p, "#f4f5f2", 12., 12., 616., 356.);
            let lines: [(&str, &[[f64; 2]]); 7] = [
                ("#2456a6", &[[250., 30.], [300., 110.], [300., 210.], [190., 300.], [60., 330.]]),
                ("#3f9b52", &[[210., 160.], [390., 160.], [420., 200.], [390., 250.], [210., 250.], [180., 205.], [210., 160.]]),
                ("#e0772c", &[[110., 60.], [240., 140.], [330., 230.], [470., 320.]]),
                ("#3b8fc7", &[[420., 40.], [340., 130.], [310., 260.], [240., 350.]]),
                ("#7a4da0", &[[60., 190.], [230., 200.], [440., 180.], [590., 130.]]),
                ("#b0833c", &[[90., 110.], [250., 120.], [360., 180.], [520., 170.]]),
                ("#58b4a0", &[[80., 40.], [280., 190.], [470., 140.], [600., 70.]]),
            ];
            p.set_line_width(4.);
            for (ink, points) in lines {
                p.set_stroke_style(css(ink));
                p.begin_path();
                p.move_to(points[0][0], points[0][1]);
                for q in &points[1..] {
                    p.line_to(q[0], q[1]);
                }
                p.stroke();
            }
            rect(p, "#fff", 40., 420., 560., 4.);
            for i in 0..15 {
                disc(p, "#fff", 40. + f64::from(i) * 40., 422., 11.);
            }
        });
        // Its head stays below the ceiling.
        let high = js::min(1., upper.top - y - 2.1);
        if high > 0.5 {
            b.box_(Mat::STEEL, pair, x + 0.02, y + 2. + high / 2., 0.04, high + 0.03, 1.46, 0xcfd2d2);
            b.face(map, pair, x + 0.044, y + 2. + high / 2., 1.42, high, HALF, WHITE, 0.);
        }
    }
    let changer = hall.gate + 4.72;
    if fits(changer, 0.26) {
        b.box_(Mat::PAINT, changer, x + 0.22, y + 0.66, 0.42, 1.32, 0.48, 0xdcdfdc);
        b.box_(Mat::PAINT, changer, x + 0.434, y + 1.2, 0.012, 0.2, 0.44, 0x8d9496);
        b.box_(Mat::PAINT, changer, x + 0.434, y + 0.98, 0.012, 0.045, 0.2, 0xdcc23a);
        b.box_(Mat::RUBBER, changer, x + 0.434, y + 0.72, 0.014, 0.09, 0.24, 0x24282a);
        b.box_(Mat::STEEL, changer, x + 0.434, y + 0.56, 0.008, 0.008, 0.46, 0x9a9f9f);
    }
    let back = hall.gate + 1.95;
    if fits(back, 0.32) {
        b.box_(Mat::PAINT, back, x + 0.28, y + 0.95, 0.54, 1.9, 0.6, 0x263f86);
        b.box_(Mat::STEEL, back, x + 0.555, y + 0.95, 0.02, 1.88, 0.58, 0xc0c2c0);
        b.box_(Mat::PAINT, back, x + 0.568, y + 1.76, 0.01, 0.13, 0.4, 0x16305f);
        b.box_(Mat::PAINT, back + 0.17, x + 0.568, y + 0.6, 0.01, 1., 0.16, 0x2a66bd);
        b.box_(Mat::RUBBER, back - 0.02, x + 0.568, y + 1.5, 0.012, 0.12, 0.2, 0x23282a);
        b.box_(Mat::RUBBER, back + 0.05, x + 0.568, y + 1.2, 0.012, 0.13, 0.13, 0x23282a);
        b.box_(Mat::RUBBER, back - 0.14, x + 0.568, y + 0.95, 0.012, 0.13, 0.17, 0x23282a);
    }
}
/// Notice board with a dark head, a yellow wave and four frames (35937, 40500,
/// 53878, 53880, 53884, 54056). It hangs on the walls outside; here it stands
/// between the two ways out, an estimate. The operator's mark is left out.
fn notices(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let mid = (hall.mouths[0] + hall.mouths[1]) / 2.;
    if js::abs(hall.mouths[1] - hall.mouths[0]) < 2.8 + 2.3 {
        return;
    }
    let key = print(b, "Uijeongbu notice board", 760., 520., 0.92, |p| {
        rect(p, "#48474a", 0., 0., 760., 520.);
        p.set_fill_style(css("#e9b52b"));
        p.begin_path();
        p.move_to(0., 104.);
        p.line_to(760., 104.);
        p.line_to(760., 122.);
        p.line_to(560., 116.);
        p.line_to(330., 146.);
        p.line_to(150., 172.);
        p.line_to(0., 168.);
        p.fill();
        write(p, "INFORMATION", 330., 54., 58., 420., "#f1f1ef", 700);
        p.set_stroke_style(css("#c9c9c7"));
        p.set_line_width(2.);
        for i in 0..5 {
            p.stroke_rect(12. + f64::from(i) * 149., 122., 138., 134.);
        }
        for (i, ink) in ["#d07a35", "#3b78b0", "#8d9194", "#6a4a94"].into_iter().enumerate() {
            let x = 10. + i as f64 * 187.;
            rect(p, "#b9bcbd", x, 276., 178., 236.);
            rect(p, "#f3f3ef", x + 7., 283., 164., 222.);
            rect(p, ink, x + 18., 296., 142., 26.);
            for k in 0..7 {
                rect(p, "#aeb2b3", x + 18., 340. + f64::from(k) * 21., 142. - f64::from(k % 3) * 22., 7.);
            }
        }
    });
    b.box_(Mat::STEEL, hall.z - 0.03, mid, hall.y + 1.55, 2.04, 1.42, 0.05, 0x4d4d50);
    b.face(key, hall.z - 0.058, mid, hall.y + 1.55, 2., 1.37, 0., WHITE, 0.);
}
