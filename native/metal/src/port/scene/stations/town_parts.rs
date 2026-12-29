//! `src/scene/stations/town-parts.ts`.
//!
//! Walls, windows and roofs for named buildings beside the line. Plans are in
//! metres of the common map, heights above the local ground. A window costs
//! two triangles.
use super::super::evening_glow::{self, kindled};
use super::super::geometry::Batch;
use super::super::materials::LightMode;
use crate::geom::{Vector2, Vector3, triangulate_shape};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};

/// `[x, z]` on the map.
pub type Spot = [f64; 2];
const ROOF: u32 = 0x8d908f;

#[derive(Clone, Copy)]
pub struct Grid {
    pub h: f64,
    pub floors: f64,
    pub bay: f64,
    pub base: f64,
    /// Window size as a share of the bay and of the storey.
    pub open: [f64; 2],
    pub wall: u32,
    pub pane: u32,
    pub foot: Option<u32>,
}
#[derive(Clone, Copy)]
pub struct Bands {
    pub h: f64,
    pub floors: f64,
    pub base: f64,
    pub wall: u32,
    pub pane: u32,
    pub share: f64,
}
#[derive(Clone, Copy)]
pub enum Form {
    Grid(Grid),
    Bands(Bands),
}
#[derive(Clone, Copy, Default)]
pub struct Block {
    pub height: f64,
    /// Replaces the outline in the common data.
    pub plan: Option<&'static [Spot]>,
    pub form: Option<Form>,
    pub draw: Option<fn(&Pen, &[Spot])>,
}

pub fn hash(n: [f64; 3]) -> f64 {
    let v = n.into_iter().fold(17u32, |v, k| (v ^ js::round(k * 8.) as i64 as u32).wrapping_mul(0x45d9f3b) ^ (v >> 15));
    v as f64 / 4294967296.
}
pub fn length(a: Spot, z: Spot) -> f64 {
    js::hypot(&[z[0] - a[0], z[1] - a[1]])
}
/// Neighbouring corners of an outline, with the number of the first.
pub fn sides(plan: &[Spot]) -> impl Iterator<Item = (f64, Spot, Spot)> {
    plan.iter().enumerate().map(|(i, &a)| (i as f64, a, plan[(i + 1) % plan.len()]))
}
pub fn round(x: f64, z: f64, r: f64, n: usize) -> Vec<Spot> {
    let turn = |i| -2. * PI * i as f64 / n as f64;
    (0..n).map(|i| [x + r * js::cos(turn(i)), z + r * js::sin(turn(i))]).collect()
}
/// Corners in the order that puts the outside on the right hand.
pub fn turn(mut plan: Vec<Spot>) -> Vec<Spot> {
    if sides(&plan).fold(0., |area, (_, p, q)| area + (p[0] * q[1] - q[0] * p[1])) > 0. {
        plan.reverse();
    }
    plan
}

pub struct Pen<'a> {
    pub b: &'a Batch,
    pub y: f64,
    pub mode: LightMode,
}
impl Pen<'_> {
    pub fn at(&self, p: Spot, y: f64) -> Vector3 {
        Vector3::new(p[0], self.y + y, p[1])
    }
    pub fn wall(&self, a: Spot, z: Spot, low: f64, high: f64, color: u32, out: f64) {
        self.sheet(Mat::BASE, [a, z], [low, high], color, out);
    }
    pub fn sheet(&self, key: Mat, [a, z]: [Spot; 2], [low, high]: [f64; 2], color: u32, out: f64) {
        let l = length(a, z);
        if l < 0.05 || high - low < 0.02 {
            return;
        }
        let (x, y) = (-(z[1] - a[1]) / l * out, (z[0] - a[0]) / l * out);
        let (p, q) = ([a[0] + x, a[1] + y], [z[0] + x, z[1] + y]);
        self.b.quad(key, self.at(p, low), self.at(q, low), self.at(q, high), self.at(p, high), color, 6.);
    }
    pub fn lid(&self, plan: &[Spot], color: u32, down: bool, height: impl Fn(usize) -> f64) {
        let mut flat = plan.iter().map(|p| Vector2::new(p[0], p[1])).collect();
        for [i, mut j, mut k] in triangulate_shape(&mut flat, &mut []) {
            let cross = (plan[j][0] - plan[i][0]) * (plan[k][1] - plan[i][1]) - (plan[k][0] - plan[i][0]) * (plan[j][1] - plan[i][1]);
            if (cross > 0.) != down {
                (j, k) = (k, j);
            }
            let [a, b, c] = [i, j, k].map(|n| self.at(plan[n], height(n)));
            self.b.quad(Mat::BASE, a, b, c, c, color, 6.);
        }
    }
    /// A solid with a flat roof.
    pub fn prism(&self, plan: &[Spot], low: f64, high: f64, color: u32, roof: u32) {
        for (_, p, q) in sides(plan) {
            self.wall(p, q, low, high, color, 0.);
        }
        self.lid(plan, roof, false, |_| high);
    }
    pub fn pane(&self, side: [Spot; 2], span: [f64; 2], tall: [f64; 2], color: u32, seed: f64) {
        self.pane_out(side, span, tall, color, seed, 0.12);
    }
    /// A window over a share of the wall, `out` metres in front of it. Some
    /// are lit when it is not day.
    pub fn pane_out(&self, [a, z]: [Spot; 2], [from, to]: [f64; 2], tall: [f64; 2], color: u32, seed: f64, out: f64) {
        let on = |u: f64| [a[0] + (z[0] - a[0]) * u, a[1] + (z[1] - a[1]) * u];
        let off = (Mat::PAINT, color);
        let lit = self.wakes(from, tall[0], seed);
        let (key, color) = if lit { kindled(&self.b.kit, self.mode, off, (Mat::LIGHT, 0xffdca6)) } else { off };
        self.sheet(key, [on(from), on(to)], tall, color, out);
    }
    /// 낮에는 없고 저녁부터 유리 앞에 서는 창. 저녁에는 뒤의 유리 `glass`와 같은 색에서 시작하므로 갑자기 나타나지
    /// 않는다. 밤에는 `pane`과 같다.
    pub fn pane_over(&self, side: [Spot; 2], [from, to]: [f64; 2], tall: [f64; 2], [glass, color]: [u32; 2], seed: f64) {
        if self.mode != LightMode::Dusk || WEB_LOOK {
            return self.pane(side, [from, to], tall, color, seed);
        }
        if self.wakes(from, tall[0], seed) {
            return self.pane(side, [from, to], tall, glass, seed);
        }
        let [a, z] = side;
        let on = |u: f64| [a[0] + (z[0] - a[0]) * u, a[1] + (z[1] - a[1]) * u];
        let (key, color) = evening_glow::pane(&self.b.kit, self.mode, glass, color);
        self.sheet(key, [on(from), on(to)], tall, color, 0.12);
    }
    /// 저녁에 켜질 창은 밤에 켜져 있는 창과 같다. 켜지는 때는 재질이 정한다.
    fn wakes(&self, from: f64, low: f64, seed: f64) -> bool {
        let share = if WEB_LOOK && self.mode == LightMode::Dusk { 0.22 } else { 0.34 };
        self.mode != LightMode::Day && hash([from, low, seed]) < share
    }
}

impl Form {
    pub fn draw(&self, d: &Pen, plan: &[Spot]) {
        match self {
            Form::Grid(g) => g.draw(d, plan),
            Form::Bands(g) => g.draw(d, plan),
        }
    }
}
// The walls go a little below the ground.
impl Grid {
    fn draw(&self, d: &Pen, plan: &[Spot]) {
        d.prism(plan, -3., self.h, self.wall, ROOF);
        let storey = (self.h - self.base - 1.2) / self.floors;
        for (i, a, z) in sides(plan) {
            let l = length(a, z);
            let n = js::floor(l / self.bay);
            if let Some(foot) = self.foot.filter(|_| l > 2.) {
                d.pane([a, z], [0.03, 0.97], [0.5, self.base - 0.7], foot, i);
            }
            for f in js::range(0., self.floors) {
                for j in js::range(0., n) {
                    let low = self.base + storey * (f + (1. - self.open[1]) * 0.6);
                    let (c, w) = ((j + 0.5) / n, self.open[0] / n / 2.);
                    d.pane([a, z], [c - w, c + w], [low, low + storey * self.open[1]], self.pane, i * 31. + j);
                }
            }
        }
    }
}
impl Bands {
    fn draw(&self, d: &Pen, plan: &[Spot]) {
        d.prism(plan, -3., self.h, self.wall, ROOF);
        let storey = (self.h - self.base - 0.8) / self.floors;
        for (i, a, z) in sides(plan) {
            if length(a, z) < 0.6 {
                continue;
            }
            for f in js::range(0., self.floors) {
                let low = self.base + storey * f + storey * (1. - self.share);
                // Long fronts are cut into suites, so that evening light is uneven.
                let n = js::max(1., js::round(length(a, z) / 9.));
                for j in js::range(0., n) {
                    d.pane([a, z], [j / n, (j + 1.) / n], [low, low + storey * self.share], self.pane, i * 31. + j);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;
    use std::collections::HashSet;

    /// 저녁에 새로 서는 창은 켜질 것이든 아니든 낮의 유리에서 시작하는 재질을 쓰고, 밤에는 전과 같은 두 재질이다.
    #[test]
    fn panes_before_glass_come_in_unseen() {
        if WEB_LOOK {
            return;
        }
        let keys = |mode: LightMode| {
            let b = batch();
            let d = Pen { b: &b, y: 0., mode };
            for i in 0..40 {
                let i = f64::from(i);
                d.pane_over([[0., 0.], [100., 0.]], [i / 40., (i + 0.8) / 40.], [14.5, 18.], [0x2a3b46, 0x4a4d48], i);
            }
            b.finish().draws.iter().map(|d| d.material).collect::<HashSet<Mat>>()
        };
        let plain = HashSet::from([Mat::PAINT, Mat::LIGHT]);
        assert_eq!(keys(LightMode::Night), plain);
        let dusk = keys(LightMode::Dusk);
        assert!(dusk.len() == 2 && dusk.is_disjoint(&plain));
    }
}
