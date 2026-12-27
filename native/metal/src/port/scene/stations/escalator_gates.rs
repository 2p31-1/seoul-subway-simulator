//! What stands and lies before the escalators of a station: white posts with a
//! lamp that is red for a lane that comes towards one, bright railings from
//! them back to the handrails, a strip of yellow studs and round prints on the
//! floor. The measures are read off photograph 227 (Gimpo Airport), where the
//! lanes are 1.8 m apart: posts 0.16 m wide and 1 m high, prints 0.48 m across.
//! 4160 and 41320 show the railings from the other side.
use super::floor_print::{PRINT, SHEET};
use super::moving_stairs::{NEWEL, REACH, Rig, Steps, facing};
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];
const POST: f64 = 0.16;
/// Of the slim posts in the way of luggage carts. One walks past them, so they
/// have the material that does not block.
const SLIM: Mat = mat("gate-arm");

#[derive(Clone, Copy, PartialEq)]
pub enum Posts {
    /// 227 and 18687.
    White,
    /// With white pictures: Unjeong (20626) and Sindundoyechon (19707).
    Dark,
    /// The station has its own, only the floor is printed.
    Own,
}
/// Escalators side by side with what stands before them.
pub struct Gates<'a> {
    pub posts: Posts,
    /// Middle of every lane and whether it leads up.
    pub lanes: &'a [(f64, bool)],
    /// From the middle of a lane to its handrails.
    pub half: f64,
    /// From the middle of the lanes at either side to the posts beyond them.
    pub outer: f64,
    /// From the first riser to the posts, and from the last at the head.
    pub before: [f64; 2],
    /// From the posts out to the middle of the round prints, less than 0 behind them.
    pub print: f64,
    /// How the floor lies over that of the steps.
    pub lift: f64,
    pub studs: bool,
}
/// Which lanes lead up: people keep to the right, as in 227, 20626 and 28783.
pub fn keep_right(r: &Rig, lanes: &[f64]) -> Vec<(f64, bool)> {
    let right = right(r);
    let mut order = lanes.to_vec();
    order.sort_by(|a, b| (a * right).total_cmp(&(b * right)));
    let n = order.len();
    order.into_iter().enumerate().map(|(i, q)| (q, (n - i) % 2 == 1)).collect()
}

fn sheet(b: &Batch, name: &str, size: [f64; 2], glow: f64, draw: impl Fn(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(size[0], size[1], draw)), glow);
    }
    b.own_sign(key);
    key
}
fn dot(p: &Pen, x: f64, y: f64, r: f64, color: &str) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
fn stroke(p: &Pen, color: &str, wide: f64, lines: &[&[[f64; 2]]]) {
    p.set_stroke_style(css(color));
    p.set_line_width(wide);
    for line in lines {
        p.begin_path();
        p.move_to(line[0][0], line[0][1]);
        for q in &line[1..] {
            p.line_to(q[0], q[1]);
        }
        p.stroke();
    }
}
/// The lamp in the sloping head of a post.
fn lamp(b: &Batch, stop: bool) -> Mat {
    sheet(b, if stop { "Escalator post stop" } else { "Escalator post go" }, [64., 64.], if stop { 1.3 } else { 0.7 }, |p, w, h| {
        p.set_fill_style(css("#141618"));
        p.fill_rect(0., 0., w, h);
        dot(p, 32., 32., 25., "#4a4e50");
        dot(p, 32., 32., 21., if stop { "#e0232e" } else { "#24292b" });
        if stop {
            p.set_fill_style(css("#ffe9e6"));
            p.fill_rect(19., 28., 26., 8.);
        } else {
            stroke(p, "#3f7f5c", 5., &[&[[32., 45.], [32., 20.]], &[[22., 30.], [32., 20.], [42., 30.]]]);
        }
    })
}
/// Front of a post: white, with a column of small pictures.
fn front(b: &Batch, dark: bool) -> Mat {
    let (name, ground, ink) = if dark { ("Escalator post dark", "#24272a", "#e6e6e2") } else { ("Escalator post front", "#e9e8e2", "#3c4144") };
    sheet(b, name, [64., 256.], 0.55, |p, w, h| {
        p.set_fill_style(css(ground));
        p.fill_rect(0., 0., w, h);
        for i in 0..4 {
            let y = 92. + 34. * i as f64;
            dot(p, 32., y, 12., ink);
            dot(p, 32., y, 9.5, ground);
            dot(p, 32., y - 4., 2.6, ink);
            p.set_fill_style(css(ink));
            p.fill_rect(29.5, y - 1., 5., 7.);
        }
        p.set_fill_style(css(if dark { "#b9bcbd" } else { "#6d7376" }));
        for y in [30., 37., 44.] {
            p.fill_rect(16., y, 32., 3.);
        }
    })
}
/// A sheet of rules on a railing (227, 41320).
fn rules(b: &Batch) -> Mat {
    sheet(b, "Escalator rules", [160., 200.], 0.6, |p, w, h| {
        p.set_fill_style(css("#eeeeea"));
        p.fill_rect(0., 0., w, h);
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_fill_style(css("#23282b"));
        p.set_font(Font::new(SANS, 700, 25.));
        p.fill_text("이용 안내", w / 2., 26., 140.);
        p.set_fill_style(css("#6f7577"));
        for i in 0..9 {
            p.fill_rect(16., 52. + 15. * i as f64, if i % 3 == 2 { 80. } else { 128. }, 5.);
        }
    })
}
/// The round prints, `up` in the picture is away from the reader (227).
fn print(b: &Batch, enter: bool, bar: bool) -> Mat {
    let name = match (enter, bar) {
        (true, _) => "Escalator floor enter",
        (false, false) => "Escalator floor walker",
        _ => "Escalator floor stop",
    };
    sheet(b, name, [256., 256.], 0.62, |p, w, h| {
        p.set_fill_style(css("#f0f0ec"));
        p.fill_rect(0., 0., w, h);
        let white = "#f0f0ec";
        if enter {
            dot(p, 128., 128., 121., "#2c5b9c");
            dot(p, 128., 128., 100., white);
            stroke(p, "#2c5b9c", 24., &[&[[128., 192.], [128., 74.]], &[[78., 118.], [128., 66.], [178., 118.]]]);
        } else if bar {
            dot(p, 128., 128., 121., "#cf2b30");
            p.set_fill_style(css(white));
            p.fill_rect(24., 92., 208., 72.);
            p.set_fill_style(css("#cf2b30"));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(Font::new(SANS, 700, 50.));
            p.fill_text("진입금지", 128., 130., 196.);
        } else {
            dot(p, 128., 128., 121., "#cf2b30");
            dot(p, 128., 128., 98., white);
            dot(p, 134., 68., 14., "#24282a");
            stroke(
                p,
                "#24282a",
                17.,
                &[&[[130., 90.], [122., 136.], [96., 186.]], &[[122., 136.], [150., 158.], [158., 190.]], &[[92., 122.], [128., 96.], [164., 122.]]],
            );
            stroke(p, "#cf2b30", 20., &[&[[60., 60.], [196., 196.]]]);
        }
    })
}

/// Only the round prints, `before` metres from the first riser to their middle.
pub fn prints(r: &Rig, lanes: &[f64], before: f64) {
    let mut lanes = keep_right(r, lanes);
    lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Over courses of stone that stand a little proud.
    for (i, (q, enter)) in lanes.into_iter().enumerate() {
        disc(r, print(r.b, enter, i % 4 == 2), q, -before, SHEET);
    }
}
/// The usual gate before escalators whose steps begin at `d` and rise with the
/// distance: 3350, 18687 and 25268. Where the posts stand is an estimate.
pub fn usual(b: &Batch, d: f64, f: f64, lanes: &[f64], half: f64) {
    if lanes.is_empty() {
        return;
    }
    let r = Rig { b, at: &|t, q, h| b.coord(d + t, q, f + h) };
    let lanes = keep_right(&r, lanes);
    Gates { posts: Posts::White, lanes: &lanes, half, outer: half, before: [1.75, 0.], print: 0.5, lift: SHEET - PRINT, studs: false }.foot(&r);
}
/// 1 where `q` grows to the right of who comes to the steps.
fn right(r: &Rig) -> f64 {
    let (o, t, q) = ((r.at)(0., 0., 0.), (r.at)(1., 0., 0.), (r.at)(0., 1., 0.));
    let ([ax, az], [bx, bz]) = ([t.x - o.x, t.z - o.z], [q.x - o.x, q.z - o.z]);
    // Right of a walk along (x, z) is (−z, x).
    js::sign(bx * -az + bz * ax)
}

impl Gates<'_> {
    /// Before the first riser.
    pub fn foot(&self, r: &Rig) {
        self.end(r, self.lanes, self.before[0]);
    }
    /// Beyond the last one, for those who come down.
    pub fn head(&self, r: &Rig, s: &Steps) {
        let (end, top) = (s.steps * s.run, s.steps * s.rise);
        let turned = Rig { b: r.b, at: &|t, q, h| (r.at)(end - t, q, top + h) };
        let lanes: Vec<_> = self.lanes.iter().map(|(q, up)| (*q, !up)).collect();
        self.end(&turned, &lanes, self.before[1]);
    }
    fn end(&self, r: &Rig, lanes: &[(f64, bool)], before: f64) {
        let mut lanes = lanes.to_vec();
        lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let own = self.posts == Posts::Own;
        for (i, &(q, enter)) in lanes.iter().enumerate() {
            let next = |j: usize| lanes.get(j).map(|n| js::abs(n.0 - q));
            let sides = [(-1., i.checked_sub(1).and_then(next)), (1., next(i + 1))];
            for (k, gap) in sides.into_iter().filter(|_| !own) {
                // Two posts between lanes that lie apart, else one for both.
                let room = gap.map_or(1., |g| g / 2. - self.half);
                let near = room < POST / 2. + 0.02;
                if near && gap.is_some() && k > 0. {
                    continue;
                }
                let u = if gap.is_some() && !near {
                    q + k * (self.half + room - POST / 2. - 0.02)
                } else {
                    q + k * if gap.is_none() { self.outer } else { self.half }
                };
                self.post(r, u, -before, !enter);
                if near || gap.is_none() {
                    self.railing(r, u, before, gap.is_none().then_some(k));
                } else if k > 0. {
                    self.railing(r, u + 0.02 + POST / 2., before, None);
                }
            }
            let y = self.lift + PRINT + 0.0025;
            disc(r, print(r.b, enter, i % 4 == 2), q, -before - self.print, y);
            if enter && !own && before > 1.6 {
                r.b.rod(SLIM, (r.at)(-1.25, q, 0.), (r.at)(-1.25, q, 0.92), 0.038, 0xb7bcbd, 0.);
            }
        }
        if self.studs {
            let (l, z) = (lanes[0].0 - self.outer - 0.1, lanes[lanes.len() - 1].0 + self.outer + 0.1);
            let mid = (l + z) / 2.;
            let parts = if lanes.len() > 2 { vec![[l, mid - 0.3], [mid + 0.3, z]] } else { vec![[l, z]] };
            for [a, z] in parts {
                let (n, y, t) = (js::max(1., js::round((z - a) / 0.3)), self.lift + 0.008, -before - 0.24);
                let at = |k: f64, v: f64| ((r.at)(t + (v - 0.5) * 0.3, a + (z - a) * k, y), [k * n, v]);
                r.b.quad_uv(Mat::BUMPS, facing([at(0., 0.), at(1., 0.), at(1., 1.), at(0., 1.)], (r.at)(t, a, 1000.)), WHITE);
            }
        }
    }
    /// White on a black foot, with a black head that slopes to the reader.
    fn post(&self, r: &Rig, q: f64, t: f64, stop: bool) {
        let (b, half) = (r.b, POST / 2.);
        let block = |key: Mat, w: f64, [low, top]: [f64; 2], color: u32| {
            let p = |i: f64, k: f64, h: f64| (r.at)(t + i * w, q + k * w, h);
            for (i, k) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                let edge = |s: f64, h: f64| if i != 0. { p(i, s, h) } else { p(s, k, h) };
                r.quad_to(key, [edge(-1., low), edge(1., low), edge(1., top), edge(-1., top)], p(9. * i, 9. * k, low), color);
            }
        };
        block(Mat::RUBBER, half + 0.004, [self.lift, 0.2], 0x17191a);
        let dark = self.posts == Posts::Dark;
        block(Mat::PAINT, half, [0.2, 0.86], if dark { 0x24272a } else { 0xe9e8e2 });
        // The head: low before, high behind.
        let p = |i: f64, k: f64, h: f64| (r.at)(t + i * half, q + k * half, h);
        let (low, brow, top) = (0.86, 0.885, 1.015);
        let ink = 0x17191a;
        r.quad_to(Mat::RUBBER, [p(-1., -1., low), p(-1., 1., low), p(-1., 1., brow), p(-1., -1., brow)], p(-9., 0., low), ink);
        r.quad_to(Mat::RUBBER, [p(1., -1., low), p(1., 1., low), p(1., 1., top), p(1., -1., top)], p(9., 0., low), ink);
        for k in [-1., 1.] {
            r.quad_to(Mat::RUBBER, [p(-1., k, low), p(1., k, low), p(1., k, top), p(-1., k, brow)], p(0., 9. * k, low), ink);
        }
        // Left is the lower of the two ends of the picture for who stands before.
        let right = right(r);
        let picture = |key: Mat, w: f64, a: [f64; 2], z: [f64; 2], eye: Vector3| {
            let at = |s: f64, [i, h]: [f64; 2], v: f64| ((r.at)(t + i, q + s * right * w, h), [(s + 1.) / 2., v]);
            b.quad_uv(key, facing([at(-1., a, 0.), at(1., a, 0.), at(1., z, 1.), at(-1., z, 1.)], eye), WHITE);
        };
        picture(lamp(b, stop), half, [-half - 0.001, brow + 0.001], [half, top + 0.001], (r.at)(t - 1., q, 3.));
        picture(front(b, dark), half - 0.01, [-half - 0.003, 0.22], [-half - 0.003, 0.84], (r.at)(t - 9., q, 0.5));
    }
    /// From a post back to the handrail. `out` is the side one passes it on.
    fn railing(&self, r: &Rig, q: f64, before: f64, out: Option<f64>) {
        let (from, to) = (-before + POST / 2., REACH - NEWEL - 0.04);
        if to - from < 0.25 {
            return;
        }
        let bar = |a: [f64; 2], z: [f64; 2], w: f64| r.b.rod(Mat::STEEL, (r.at)(a[0], q, a[1]), (r.at)(z[0], q, z[1]), w, 0xc6cacb, 0.);
        bar([from, 0.86], [to, 0.86], 0.02);
        bar([from, 0.17], [to, 0.17], 0.016);
        bar([to, 0.], [to, 0.87], 0.02);
        let n = js::max(1., js::round((to - from) / 0.13));
        for i in js::range(1., n) {
            let t = from + (to - from) * i / n;
            bar([t, 0.17], [t, 0.86], 0.0075);
        }
        // Rules hang on the side that people pass.
        if let Some(k) = out.filter(|_| to - from > 0.7) {
            let (mid, w, u) = ((from + to) / 2., 0.17, q + k * 0.026);
            let along = k * right(r);
            let at = |s: f64, h: f64, v: f64| ((r.at)(mid + s * along * w, u, h), [(s + 1.) / 2., v]);
            let corners = [at(-1., 0.4, 0.), at(1., 0.4, 0.), at(1., 0.82, 1.), at(-1., 0.82, 1.)];
            r.b.quad_uv(rules(r.b), facing(corners, (r.at)(mid, u + k, 0.6)), WHITE);
            let away = (r.at)(mid, u - k * 0.004, 0.);
            let base = (r.at)(mid, u, 0.);
            let back = corners.map(|c| crate::geom::v3(c.0.x + away.x - base.x, c.0.y, c.0.z + away.z - base.z));
            r.quad_to(Mat::PAINT, back, (r.at)(mid, u - k, 0.6), 0xd9dad6);
        }
    }
}
/// A round print flat on the floor.
fn disc(r: &Rig, key: Mat, q: f64, t: f64, y: f64) {
    const R: f64 = 0.24;
    let right = right(r);
    let up = (r.at)(t, q, 1000.);
    let p = |i: usize| {
        let turn = PI * i as f64 / 12.;
        let (s, c) = (js::sin(turn), js::cos(turn));
        ((r.at)(t + s * R, q + c * right * R, y), [0.5 + c * 0.47, 0.5 + s * 0.47])
    };
    for i in 0..11 {
        r.b.quad_uv(key, facing([p(i), p(i + 1), p((22 - i) % 24), p(23 - i)], up), WHITE);
    }
}
