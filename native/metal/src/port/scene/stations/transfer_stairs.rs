//! `src/scene/stations/transfer-stairs.ts`.
use super::platform_form::Form;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3, WHITE, tint};
use crate::scene::platform_finish::Wall;

// Stairs that lead from the middle of an island down to another line, as at
// Bokjeong. Position and length are estimates, see docs/seoul-platform-form.md.
const RUN: f64 = 0.292;
const RISE: f64 = 0.157;
const COUNT: f64 = 26.;
const LANDING: f64 = 1.7;
const DROP: f64 = COUNT * RISE;
const LENGTH: f64 = COUNT * RUN + LANDING;
/// Start of the flight, end of the opening and the sense of the descent.
#[derive(Clone, Copy, Debug)]
pub struct Pit {
    pub top: f64,
    pub end: f64,
    pub sign: f64,
    pub from: f64,
    pub to: f64,
    /// Half the width.
    pub half: f64,
    /// Lateral offset of its middle.
    pub x: f64,
}
/// The far end of the station lies the other way for the reverse train.
pub fn transfer_opening(form: Option<&Form>, d: f64, dir: f64, x: f64) -> Option<Pit> {
    Some(opening_at(d + dir * form?.down?, dir, 2.2, x))
}
/// Stairs down beside the wall at x of a side platform. `place` tells the
/// direction of that platform, the first step and the sense of the descent.
pub fn pit_at(place: Option<[f64; 3]>, d: f64, x: f64, sign: f64, dir: f64) -> Option<Pit> {
    let [platform, top, sense] = place?;
    if (if platform == dir { 1. } else { -1. }) != sign {
        return None;
    }
    let o = opening_at(d + dir * top, dir * sense, 2.4, 0.);
    Some(Pit { x: x + sign * (o.half + 0.1), ..o })
}
pub fn opening_at(top: f64, sign: f64, width: f64, x: f64) -> Pit {
    let end = top + sign * LENGTH;
    Pit { top, end, sign, from: js::min(top, end), to: js::max(top, end), half: width / 2., x }
}
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub wall: Mat,
    pub tile: f64,
    pub color: u32,
    /// Panes below the handrail.
    pub glass: Option<u32>,
    /// The side without a balustrade, against the wall.
    pub bare: f64,
}
impl Look {
    pub fn white() -> Self {
        Self { wall: Wall::Square.material(), tile: Wall::Square.pitch(), color: 0xe9e7e1, glass: None, bare: 0. }
    }
}
/// `board` hangs above the first step, where the ceiling is at `y`.
pub fn transfer_stairs(b: &Batch, pit: &Pit, f: f64, y: f64, board: Option<Mat>, look: Look) {
    let &Pit { end, sign, from, to, half, x, .. } = pit;
    let width = half * 2.;
    let base = f - DROP;
    let at = |t: f64| pit.top + sign * t;
    for j in js::range(0., COUNT) {
        let h = f - j * RISE - RISE;
        b.box_(Mat::BASE, at((j + 0.5) * RUN), x, h - 0.2, width, 0.4, RUN + 0.002, 0xaaa49c);
        b.box_(Mat::STEEL, at(j * RUN + 0.03), x, h + 0.004, width, 0.012, 0.05, 0xc0b9aa);
    }
    b.box_(Mat::GRANITE, at(COUNT * RUN + LANDING / 2.), x, base - 0.1, width, 0.2, LANDING, 0xb9b4aa);
    // The wall finish lines the shaft up to a kerb around the opening.
    let Look { wall, tile, color, glass, bare } = look;
    let mid = (from + to) / 2.;
    for o in [-1., 1.] {
        let side = x + o * half;
        b.sweep(wall, from, to, &[P3(side, base - 0.3, 0.5), P3(side, f - 1.6, 0.72), P(side, f + 0.14)], color, tile, 3.2);
        let kerb = x + o * (half + 0.05);
        b.box_(Mat::GRANITE, mid, kerb, f + 0.07, 0.12, 0.16, LENGTH, 0xb9b4aa);
        let hand = x + o * (half - 0.08);
        b.rod(Mat::STEEL, b.coord(at(0.1), hand, f + 0.72), b.coord(at(COUNT * RUN), hand, base + 0.86), 0.024, 0xc4c6c4, 0.);
        b.box_(Mat::LAMP, at(COUNT * RUN * 0.62), x + o * (half - 0.02), f - 1.05, 0.04, 0.1, 1.2, 0xf2f3ea);
        if o == bare {
            continue;
        }
        // Rails of the balustrade along the open sides.
        let rails: &[f64] = if glass.is_some() { &[1.05] } else { &[0.42, 0.72, 1.02] };
        for h in rails {
            b.box_(Mat::STEEL, mid, kerb, f + h, 0.045, 0.045, LENGTH, 0xb4b7b8);
        }
        if let Some(glass) = glass {
            b.box_(Mat::GLASS, mid, kerb, f + 0.58, 0.02, 0.82, LENGTH, glass);
        }
        for t in js::range_to(0., 6.) {
            b.box_(Mat::STEEL, at(LENGTH * t / 6.), kerb, f + 0.58, 0.05, 0.92, 0.05, 0x9da1a2);
        }
    }
    let back = |lo: f64, hi: f64, k: f64| {
        let p = |o: f64, h: f64| b.coord(end, x + o, h);
        b.quad(wall, p(-half, hi), p(-half, lo), p(half, lo), p(half, hi), tint(color, k), tile);
    };
    back(base - 0.1, f - 1.6, 0.72);
    back(f - 1.6, if board.is_none() { f + 0.14 } else { y - 0.04 }, 0.98);
    if board.is_none() {
        // The platform stays open beyond, behind a rail.
        b.box_(Mat::GRANITE, end, x, f + 0.07, width + 0.2, 0.16, 0.12, 0xb9b4aa);
        if let Some(glass) = glass {
            b.box_(Mat::GLASS, end, x, f + 0.58, width, 0.82, 0.02, glass);
        }
        b.box_(Mat::STEEL, end, x, f + 1.05, width + 0.1, 0.045, 0.045, 0xb4b7b8);
    } else {
        b.box_(Mat::BASE, end + sign * 0.09, x, (f + y) / 2., width + 0.2, y - f, 0.16, tint(color, 0.95));
    }
    // Warning studs before the first step and the board above it.
    let (u, v) = (at(-0.75), at(-0.45));
    b.sweep(Mat::BUMPS, js::min(u, v), js::max(u, v), &[P(x - half, f + 0.0105), P(x + half, f + 0.0105)], 0xffffff, 0.304, 2.);
    let Some(board) = board else { return };
    b.box_(Mat::RUBBER, at(-0.3), x, f + 2.62, 2.96, 0.52, 0.14, 0x22252a);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, at(-0.3), x + k * 1.2, f + 3.05, 0.03, 0.36, 0.03, 0x55595c);
    }
    b.plate(board, at(-0.3), x, f + 2.62, 2.88, 0.48, if sign > 0. { 0. } else { PI }, 0.076, WHITE);
}
