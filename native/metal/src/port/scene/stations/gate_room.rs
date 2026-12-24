//! The ticket halls of Guro, Noryangjin and Yeonsu, in the rooms of landing.rs. What
//! stands in them is read off photographs of them. Its place on the plan
//! and all sizes are estimates.
use super::landing::Landing;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::gate_line;
use crate::scene::geometry::Batch;
use crate::scene::platform_finish::TACTILE_TINT;
use crate::scene::signs::Signs;

const WHITE_WALL: u32 = 0xeceae4;

pub struct GateRoom {
    /// Place of the gates along the line.
    pub gate: f64,
    /// Whether the way out lies towards the end (1) or the start of the line.
    pub out: f64,
    /// Both ends of the row with its fences.
    pub x: [f64; 2],
    pub floor: f64,
    /// Narrow gates at most.
    pub lanes: f64,
    /// Blue rails and ends instead of silver housings with arms.
    pub blue: bool,
}
impl GateRoom {
    pub fn build(&self, b: &Batch, st: &Platform, labels: &Signs) {
        let &Self { gate, out, x: [left, right], floor, lanes, blue } = self;
        let lane = gate_line(b, st, labels, [gate, out], floor, [left, right], lanes, blue);
        // The path of the blind goes through the wide gate to one along the wall.
        let guide = |key: Mat, u: f64, v: f64, l: f64, r: f64| {
            b.box_(key, (u + v) / 2., (l + r) / 2., floor + 0.006, r - l, 0.012, js::abs(v - u), TACTILE_TINT);
        };
        for side in [-1., 1.] {
            guide(Mat::RIBS, gate + side * 0.9, gate + side * 3., lane - 0.15, lane + 0.15);
            guide(Mat::RIBS, gate + side * 3., gate + side * 3.3, left + 1., right - 1.);
        }
    }
}
/// Bands of rose granite in the grey floor: along the line every `along`
/// metres, and one across it at `d`.
pub fn bands(b: &Batch, room: &Landing, along: f64, d: f64) {
    const ROSE: u32 = 0xb8a08f;
    let ([a, z], [left, right], y) = (room.d, room.x, room.floor + 0.002);
    for x in js::upto(left + along / 2., right - 0.4, along) {
        b.box_(Mat::GRANITE, (a + z) / 2., x, y, 0.6, 0.004, z - a, ROSE);
    }
    b.box_(Mat::GRANITE, d, (left + right) / 2., y + 0.001, right - left, 0.004, 0.6, ROSE);
}
/// Dark slabs strewn over the pale floor, as at Yeonsu (photographs 30124 and
/// 32234). Their places are made up.
pub fn dark_slabs(b: &Batch, room: &Landing) {
    let ([a, z], [left, right], y) = (room.d, room.x, room.floor + 0.002);
    for (i, d) in js::upto(a + 1.5, z - 1., 2.4).into_iter().enumerate() {
        for (j, x) in js::upto(left + 1.2, right - 1., 1.8).into_iter().enumerate() {
            let over = d > room.open[0] - 1. && d < room.open[1] + 1.;
            if (i * 7 + j * 5) % 11 < 3 && !over {
                b.box_(Mat::GRANITE, d, x, y, 1.2, 0.004, 0.6, 0x5a5a5c);
            }
        }
    }
}
/// Square panels let into the ceiling, in rows along the line.
pub fn panels(b: &Batch, room: &Landing, ceiling: f64) {
    let ([a, z], [left, right]) = (room.d, room.x);
    for d in js::upto(a + 1.6, z - 0.7, 3.6) {
        for x in js::upto(left + 1.8, right - 0.7, 3.6) {
            b.box_(Mat::LAMP, d, x, ceiling - 0.01, 0.9, 0.03, 0.9, 0xf6f8fb);
        }
    }
}
/// A white column on a black foot, round or square.
pub fn column(b: &Batch, d: f64, x: f64, floor: f64, height: f64, round: bool) {
    let foot = 0.14;
    if round {
        b.pole(Mat::PAINT, d, x, floor + height / 2., 0.33, height, WHITE_WALL);
        b.pole(Mat::RUBBER, d, x, floor + foot / 2., 0.34, foot, 0x202225);
    } else {
        b.box_(Mat::PAINT, d, x, floor + height / 2., 0.8, height, 0.8, WHITE_WALL);
        b.box_(Mat::RUBBER, d, x, floor + foot / 2., 0.83, foot, 0.83, 0x202225);
    }
}
