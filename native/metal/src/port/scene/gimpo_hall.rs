//! Around the platforms of Gimpo Airport: the way to Line 5 at the west end of
//! B3, the ticket hall over the platforms, and the boards that point there.
//!
//! Plan A-102 has gates at the west end of B3 and behind them a hall that ends
//! at two escalators and a stair up to Line 5 (photographs 24831 and 31365).
//! No plan of B2 was found. Its room is only as large as the escalators that
//! arrive there need, and what is behind its ends is not modelled: Line 5, the
//! Gimpo Goldline and the Seohae Line are pointed at, not reached.
use super::geometry::*;
use super::gimpo_banks::{BANKS, HALF_WELL, LEVEL, Place, between, escalators, run};
use super::gimpo_transfer::gimpo_layout;
use super::platform_finish::{PAVING, PAVING_PITCH};
use super::signs::Signs;
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, mat};
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
/// Half the width of the hall at the end of B3.
pub const PASSAGE: f64 = 7.2;
/// Height of its ceiling. An estimate from the gates in photograph 31365.
pub const CEILING: f64 = 3.4;
const GATES: f64 = -86.5;
/// Where the escalators to Line 5 start, and the end of what is modelled.
const FOOT: f64 = -138.;
const END: f64 = -172.;
/// The ticket hall on B2.
const HALL: [f64; 2] = [-52., 42.];
const HALL_HALF: f64 = 8.9;
const HALL_CEILING: f64 = 3.;

const FIVE: (&str, &str) = ("5", "#8a55b5");
const NINE: (&str, &str) = ("9", "#b49a5e");
const AREX: (&str, &str) = ("공항", "#1b8fd6");
const GOLD: (&str, &str) = ("골드", "#a5834a");
const SEOHAE: (&str, &str) = ("서해", "#7fb53c");

/// One field of a board: an arrow in quarter turns from "up" to the right,
/// the lines, and two rows of words.
struct Field {
    arrow: Option<f64>,
    lines: &'static [(&'static str, &'static str)],
    ko: &'static str,
    en: &'static str,
    /// Yellow is the way out.
    out: bool,
}
const fn field(arrow: f64, lines: &'static [(&'static str, &'static str)], ko: &'static str, en: &'static str) -> Field {
    Field { arrow: Some(arrow), lines, ko, en, out: false }
}
/// Boards by where the reader walks: photographs 227, 4160, 29522 and 41320.
#[derive(Clone, Copy, PartialEq)]
pub enum Board {
    /// To the west on B3, towards the escalators up.
    Up3,
    /// To the east on B3, towards those down.
    Down3,
    /// To the west on B4.
    Up4,
    /// To the east on B4.
    East4,
    /// At the gates and the stairs to Line 5.
    LineFive,
    /// Back from there.
    Back,
    Hall,
}
fn fields(board: Board) -> [Field; 4] {
    let out = |arrow: f64, ko, en| Field { arrow: Some(arrow), lines: &[], ko, en, out: true };
    match board {
        Board::Up3 => [
            field(-1., &[AREX], "서울역 방면", "for Seoul Station"),
            field(0., &[FIVE, GOLD, SEOHAE], "갈아타는 곳", "Transfer"),
            out(0., "나가는 곳", "Way Out"),
            field(1., &[NINE], "중앙보훈병원 방면", "for VHS Medical Center"),
        ],
        Board::Down3 => [
            field(-1., &[NINE], "중앙보훈병원 방면", "for VHS Medical Center"),
            field(2., &[NINE], "개화 방면 B4", "for Gaehwa"),
            field(2., &[AREX], "인천공항 방면 B4", "for Incheon Airport"),
            field(1., &[AREX], "서울역 방면", "for Seoul Station"),
        ],
        Board::Up4 => [
            field(-1., &[AREX], "인천공항 방면", "for Incheon Airport"),
            field(0., &[NINE, AREX], "타는 곳 B3", "Platforms"),
            field(0., &[FIVE, GOLD, SEOHAE], "갈아타는 곳", "Transfer"),
            field(1., &[NINE], "개화 방면", "for Gaehwa"),
        ],
        Board::East4 => [
            field(-1., &[NINE], "개화 방면", "for Gaehwa"),
            field(0., &[], "승강기 · 타는 곳", "Lift · Platforms"),
            out(0., "나가는 곳", "Way Out"),
            field(1., &[AREX], "인천공항 방면", "for Incheon Airport"),
        ],
        Board::LineFive => [
            field(0., &[FIVE], "방화 방면", "for Banghwa"),
            field(0., &[FIVE], "하남검단산·마천 방면", "for Hanam · Macheon"),
            field(0., &[GOLD, SEOHAE], "갈아타는 곳", "Transfer"),
            out(0., "나가는 곳", "Way Out"),
        ],
        Board::Back => [
            field(0., &[NINE], "중앙보훈병원 방면", "for VHS Medical Center"),
            field(0., &[NINE], "개화 방면 B4", "for Gaehwa"),
            field(0., &[AREX], "서울역 방면", "for Seoul Station"),
            field(0., &[AREX], "인천공항 방면 B4", "for Incheon Airport"),
        ],
        Board::Hall => [
            Field { arrow: None, lines: &[FIVE], ko: "갈아타는 곳", en: "Transfer · Line 5", out: false },
            Field { arrow: None, lines: &[GOLD, SEOHAE], ko: "갈아타는 곳", en: "Goldline · Seohae Line", out: false },
            field(2., &[NINE, AREX], "타는 곳 B3 · B4", "Platforms"),
            Field { arrow: None, lines: &[], ko: "나가는 곳", en: "Way Out", out: true },
        ],
    }
}
fn arrow(ctx: &Pen, x: f64, y: f64, turn: f64) {
    let (s, c) = (js::sin(turn * HALF), js::cos(turn * HALF));
    let at = |u: f64, v: f64| (x + u * c - v * s, y + u * s + v * c);
    ctx.begin_path();
    for (i, (u, v)) in [(0., 40.), (0., -38.), (-30., -8.), (0., -38.), (30., -8.)].into_iter().enumerate() {
        let (x, y) = at(u, v);
        if i == 0 || i == 2 { ctx.move_to(x, y) } else { ctx.line_to(x, y) }
    }
    ctx.stroke();
}
fn draw(ctx: &Pen, w: f64, h: f64, board: Board) {
    ctx.set_fill_style(css("#191b20"));
    ctx.fill_rect(0., 0., w, h);
    let fields = fields(board);
    // Every field takes the width that its words need.
    let need = |f: &Field| {
        let words = f.ko.chars().map(|c| if c.is_ascii() { 32. } else { 57. }).sum::<f64>();
        let en = f.en.chars().count() as f64 * 18.;
        js::max(words, en) + 100. * f.lines.len() as f64 + if f.arrow.is_some() { 160. } else { 60. }
    };
    let share = w / fields.iter().map(need).sum::<f64>();
    let mut start = 0.;
    for (i, f) in fields.iter().enumerate() {
        let (left, wide) = (start, need(f) * share);
        start += wide;
        let ink = css(if f.out { "#f3c21b" } else { "#ffffff" });
        ctx.set_stroke_style(ink);
        ctx.set_fill_style(ink);
        ctx.set_line_width(13.);
        // An arrow to the right ends the field, any other begins it.
        let last = f.arrow == Some(1.);
        let mut x = left + 26.;
        let mut end = left + wide - 22.;
        if let Some(turn) = f.arrow {
            arrow(ctx, if last { end - 44. } else { x + 44. }, h / 2., turn);
            if last { end -= 104. } else { x += 104. }
        }
        for (name, color) in f.lines {
            ctx.set_fill_style(css(color));
            ctx.begin_path();
            ctx.arc(x + 46., h / 2., 45., 0., PI * 2.);
            ctx.fill();
            ctx.set_fill_style(css("#ffffff"));
            ctx.set_text_align(Align::Center);
            ctx.set_text_baseline(Baseline::Middle);
            ctx.set_font(Font::new(SANS, 700, if name.chars().count() > 1 { 38. } else { 68. }));
            ctx.fill_text(name, x + 46., h / 2. + 3., 80.);
            x += 100.;
        }
        ctx.set_fill_style(ink);
        ctx.set_text_align(Align::Left);
        ctx.set_text_baseline(Baseline::Middle);
        ctx.set_font(Font::new(SANS, 700, 60.));
        ctx.fill_text(f.ko, x + 8., 66., end - x - 8.);
        ctx.set_font(Font::new(SANS, 400, 34.));
        ctx.fill_text(f.en, x + 8., 130., end - x - 8.);
        if i > 0 {
            ctx.set_fill_style(css("#5a5e66"));
            ctx.fill_rect(left - 2., 30., 4., h - 60.);
        }
    }
}
fn print(b: &Batch, board: Board) -> Mat {
    let name = format!("gimpo-guide-{}", board as u8);
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(2560., 180., |g, w, h| draw(g, w, h, board))), 1.02);
    }
    b.own_sign(key);
    key
}
/// A lit board across the way. `east` and `west` are for those who walk there.
pub fn hang(p: &Place, at: f64, u: f64, y: f64, ceiling: f64, west: Option<Board>, east: Option<Board>) {
    let (w, h) = (6.6, 0.464);
    p.block(Mat::RUBBER, [at - 0.09, at + 0.09], u, w + 0.08, [y - h / 2. - 0.03, y + h / 2. + 0.03], 0x22252a);
    for o in [-2.6, 0., 2.6] {
        p.block(Mat::STEEL, [at - 0.02, at + 0.02], u + o, 0.04, [y + h / 2., ceiling], 0x8c9194);
    }
    // Who walks west reads the side to the east.
    for (board, side) in [(west, 1.), (east, -1.)] {
        let Some(board) = board else { continue };
        let yaw = if side * p.ahead > 0. { PI } else { 0. };
        p.b.face(print(p.b, board), p.at(at + side * 0.096), (p.x)(p.mid + u), p.floor + y, w, h, yaw, WHITE, 0.);
    }
}
/// The boards of a platform.
pub fn guides(p: &Place, upper: bool, ceiling: f64) {
    let y = if upper { 2.92 } else { 2.72 };
    for bank in &BANKS {
        if let Some(foot) = bank.foot(upper) {
            hang(p, foot + 0.9, 0., y, ceiling, Some(if upper { Board::Up3 } else { Board::Up4 }), None);
        }
        if let Some(head) = bank.head().filter(|_| upper) {
            hang(p, head - 0.9, 0., y, ceiling, None, Some(Board::Down3));
        }
        if let Some([west, _]) = bank.taken(false).filter(|_| !upper) {
            hang(p, west - 2.6, 0., y, ceiling, None, Some(Board::East4));
        }
    }
    if upper {
        hang(p, -71., 0., y, ceiling, Some(Board::LineFive), Some(Board::Down3));
    }
}

fn wall(p: &Place, run: [f64; 2], u: f64, s: f64, [low, high]: [f64; 2]) {
    p.block(Mat::BASE, run, u + s * 0.1, 0.2, [low, high], 0xe2e4e3);
    // Joints of the white panels, and a dark skirting.
    let face = u - s * 0.004;
    p.block(Mat::BASE, run, u - s * 0.01, 0.02, [low, low + 0.15], 0x3a3e41);
    for k in js::range(1., js::ceil((high - low) / 1.1)) {
        p.block(Mat::BASE, run, face, 0.008, [low + k * 1.1, low + k * 1.1 + 0.012], 0xb2b6b6);
    }
    for east in js::upto(run[0] + 1.5, run[1], 1.5) {
        p.block(Mat::BASE, [east - 0.006, east + 0.006], face, 0.008, [low, high], 0xb2b6b6);
    }
}
fn lamps(p: &Place, run: [f64; 2], rows: &[f64], y: f64) {
    for east in js::upto(run[0] + 2., run[1] - 1.5, 3.75) {
        for &u in rows {
            p.block(Mat::LIGHT, [east - 1.3, east + 1.3], u, 0.34, [y - 0.05, y], 0x9a9e9f);
            p.block(Mat::STRIP, [east - 1.24, east + 1.24], u, 0.26, [y - 0.064, y - 0.05], 0xfcfdf8);
        }
    }
}
fn columns(p: &Place, run: [f64; 2], y: [f64; 2]) {
    let first = js::ceil(run[0] / 7.5) * 7.5;
    for east in js::upto(first, run[1], 7.5) {
        for o in [-4.5, 4.5] {
            let (d, x) = (p.at(east), (p.x)(p.mid + o));
            p.b.pole(Mat::PAINT, d, x, p.floor + (y[0] + y[1]) / 2., 0.62, y[1] - y[0], 0xb0b3b4);
            p.b.pole(Mat::RUBBER, d, x, p.floor + y[0] + 0.09, 0.635, 0.18, 0x33363a);
        }
    }
}

/// West end of B3: gates, hall, and the way up to Line 5.
pub fn passage(p: &Place, st: &Platform, labels: &Signs) {
    let west = -st.half;
    let f = p.floor;
    let narrow = [0.9, PASSAGE + 0.1];
    let top = LEVEL + 2.9;
    let start = FOOT - 3.5;
    p.strip(PAVING, [start, west], p.mid - PASSAGE, p.mid + PASSAGE, f, 0x868683, PAVING_PITCH);
    p.strip(Mat::LIGHT, [FOOT, west], p.mid - PASSAGE, p.mid + PASSAGE, f + CEILING, 0xb9bbb8, 1.8);
    for s in [-1., 1.] {
        wall(p, [FOOT, west], s * PASSAGE, s, [0., CEILING]);
    }
    lamps(p, [FOOT, west], &[-5., -1.7, 1.7, 5.], CEILING);
    columns(p, [FOOT + 6., west - 9.], [0., CEILING]);
    let sides = [(p.x)(p.mid - PASSAGE + 0.1), (p.x)(p.mid + PASSAGE - 0.1)];
    let row = [js::min(sides[0], sides[1]), js::max(sides[0], sides[1])];
    super::concourse::gate_line(p.b, st, labels, [p.at(GATES), -p.ahead], f, row, 7., false);
    hang(p, -97., 0., 2.72, CEILING, Some(Board::LineFive), Some(Board::Back));
    hang(p, FOOT + 3., 3.6, 2.72, CEILING, Some(Board::LineFive), None);
    // The reserve room beside the escalators, and the wall over them.
    let mid = (narrow[0] - PASSAGE) / 2.;
    p.block(Mat::BASE, [FOOT - 0.2, FOOT], mid, narrow[0] + PASSAGE, [0., CEILING], 0xdfe1e0);
    let over = (narrow[0] + narrow[1]) / 2.;
    p.block(Mat::BASE, [FOOT - 0.2, FOOT], over, narrow[1] - narrow[0], [CEILING - 0.02, top], 0xdfe1e0);
    for (u, s) in [(narrow[0], -1.), (narrow[1], 1.)] {
        wall(p, [END, FOOT], u, s, [0., top]);
    }
    // Two escalators, and the stair on the side of Line 9.
    escalators(p, start, 0., &[4.75, 6.35], [3.2, 2.6]);
    let (steps, rise) = (44., LEVEL / 44.);
    let tread = 0.3;
    let foot = start - run() + steps * tread;
    for i in js::range(0., steps) {
        let east = foot - (i + 0.5) * tread;
        let y = (i + 1.) * rise;
        p.block(Mat::GRANITE, [east - tread / 2., east + tread / 2.], 2.5, 2.9, [y - 0.4, y], 0xc9c6bf);
        p.block(Mat::RUBBER, [east + tread / 2. - 0.05, east + tread / 2. - 0.01], 2.5, 2.86, [y, y + 0.004], 0x55585a);
    }
    for u in [1.12, 3.9] {
        let (low, high) = (p.b.coord(p.at(foot), (p.x)(p.mid + u), f + 0.95), p.b.coord(p.at(foot - steps * tread), (p.x)(p.mid + u), f + LEVEL + 0.95));
        p.b.rod(Mat::STEEL, low, high, 0.025, 0xc4c8c9, 0.);
    }
    let landing = [END, start - run()];
    p.strip(PAVING, landing, p.mid + narrow[0], p.mid + narrow[1], f + LEVEL, 0xa9aaa7, PAVING_PITCH);
    p.strip(Mat::LIGHT, [END, FOOT], p.mid + narrow[0], p.mid + narrow[1], f + top, 0xc4c6c3, 1.8);
    lamps(p, [END, FOOT], &[over], top);
    end_wall(p, END, 1., over, narrow[1] - narrow[0], [LEVEL, top]);
    hang(p, END + 5., over, LEVEL + 2.42, top, Some(Board::LineFive), None);
}
/// 1 for an eye in the hall between the platform of B3 and the stairs to Line
/// 5, 0 elsewhere. The lamps there light it like any hall.
pub fn within_passage(c: &Course, st: &Platform, eye: Vector3) -> f64 {
    if st.layout.as_deref() != Some("stacked") || !matches!(&*st.stop.code, "902" | "A05") {
        return 0.;
    }
    let (p, own) = (c.frame(st.d), gimpo_layout(st, c.dir));
    let [u, v] = [eye.x - p.x, eye.z - p.z];
    let ahead = if own.upper { 1. } else { -1. };
    let east = (u * p.dx + v * p.dz) * ahead;
    let up = eye.y - p.y + if own.upper { 0. } else { -LEVEL };
    if up < 0. || up > LEVEL + 5. || (v * p.dx - u * p.dz).abs() > 40. {
        return 0.;
    }
    smoothstep(END, END + 1., east) * (1. - smoothstep(-st.half - 6., -st.half + 6., east))
}
/// A closed steel shutter where the model ends.
fn end_wall(p: &Place, east: f64, s: f64, u: f64, w: f64, [low, high]: [f64; 2]) {
    let at = |a: f64, z: f64| if s > 0. { [east + a, east + z] } else { [east - z, east - a] };
    p.block(Mat::BASE, at(-0.2, 0.), u, w, [low, high], 0xdfe1e0);
    p.block(Mat::STEEL, at(0., 0.03), u, w * 0.8, [low, low + 2.4], 0x9da2a4);
    for k in js::range(1., 16.) {
        p.block(Mat::STEEL, at(0.03, 0.045), u, w * 0.8, [low + k * 0.15, low + k * 0.15 + 0.02], 0x7c8183);
    }
}

/// The ticket hall on B2, where the escalators from B3 arrive.
pub fn ticket_hall(p: &Place) {
    let f = p.floor + LEVEL;
    let holes: Vec<_> = BANKS.iter().filter_map(|b| b.hatch()).collect();
    for side in [-1., 1.] {
        p.strip(PAVING, HALL, p.mid + side * HALF_WELL, p.mid + side * HALL_HALF, f, 0xc3c2bd, PAVING_PITCH);
        wall(p, HALL, side * HALL_HALF, side, [LEVEL, LEVEL + HALL_CEILING]);
    }
    for part in between(HALL[0], HALL[1], &holes) {
        p.strip(PAVING, part, p.mid - HALF_WELL, p.mid + HALF_WELL, f, 0x868683, PAVING_PITCH);
    }
    let top = LEVEL + HALL_CEILING;
    p.strip(Mat::LIGHT, HALL, p.mid - HALL_HALF, p.mid + HALL_HALF, p.floor + top, 0xb9bbb8, 1.8);
    lamps(p, HALL, &[-6.6, -2.2, 2.2, 6.6], top);
    columns(p, [HALL[0] + 3., HALL[1] - 3.], [LEVEL, top]);
    end_wall(p, HALL[0], 1., 0., 2. * HALL_HALF, [LEVEL, top]);
    end_wall(p, HALL[1], -1., 0., 2. * HALL_HALF, [LEVEL, top]);
    for [head, _] in holes {
        hang(p, head - 3.6, 0., LEVEL + 2.55, top, Some(Board::Hall), Some(Board::Hall));
    }
}
