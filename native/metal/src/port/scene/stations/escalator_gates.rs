//! What stands and lies before the escalators of a station: white posts with a
//! lamp that is red for a lane that comes towards one, bright railings from
//! them back to the handrails, a strip of yellow studs and round prints on the
//! floor. The measures are read off photograph 227 (Gimpo Airport), where the
//! lanes are 1.8 m apart: posts 0.16 m wide and 1 m high, prints 0.48 m across.
//! 4160 and 41320 show the railings from the other side.
use super::floor_print::PRINT;
use super::moving_stairs::{Climb, NEWEL, REACH, Rig, facing};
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

/// Escalators side by side with what stands before them.
pub struct Gates<'a> {
    pub climb: Climb<'a>,
    /// Middle of every lane and whether it leads up.
    pub lanes: &'a [(f64, bool)],
    /// From the middle of a lane to its handrails.
    pub half: f64,
    /// From the middle of the lanes at either side to the posts beyond them.
    pub outer: f64,
    /// From the first riser to the posts, and from the last at the head.
    pub before: [f64; 2],
    /// How the floor lies over that of the steps.
    pub lift: f64,
    pub studs: bool,
}
/// Which lanes lead up: people keep to the right, as in 227.
pub fn keep_right(climb: &Climb, lanes: &[f64]) -> Vec<(f64, bool)> {
    let right = climb.way * climb.b.layout_sign(climb.d);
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
fn front(b: &Batch) -> Mat {
    sheet(b, "Escalator post front", [64., 256.], 0.55, |p, w, h| {
        p.set_fill_style(css("#e9e8e2"));
        p.fill_rect(0., 0., w, h);
        for i in 0..4 {
            let y = 92. + 34. * i as f64;
            dot(p, 32., y, 12., "#3c4144");
            dot(p, 32., y, 9.5, "#f2f1ec");
            dot(p, 32., y - 4., 2.6, "#3c4144");
            p.set_fill_style(css("#3c4144"));
            p.fill_rect(29.5, y - 1., 5., 7.);
        }
        p.set_fill_style(css("#6d7376"));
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
            stroke(p, "#24282a", 17., &[&[[130., 90.], [122., 136.], [96., 186.]], &[[122., 136.], [150., 158.], [158., 190.]], &[[92., 122.], [128., 96.], [164., 122.]]]);
            stroke(p, "#cf2b30", 20., &[&[[60., 60.], [196., 196.]]]);
        }
    })
}

impl Gates<'_> {
    /// Both ends, each seen by those who come to it.
    pub fn draw(&self, foot: bool, head: bool) {
        if foot {
            self.end(&self.climb, self.lanes, self.before[0]);
        }
        if head {
            let c = &self.climb;
            let end = c.steps * c.run;
            let turned = Climb { d: c.d + c.way * end, way: -c.way, f: c.f + c.steps * c.rise, drift: -c.drift, ..*c };
            let lanes: Vec<_> = self.lanes.iter().map(|(q, up)| (q + c.drift * end, !up)).collect();
            self.end(&turned, &lanes, self.before[1]);
        }
    }
    fn end(&self, c: &Climb, lanes: &[(f64, bool)], before: f64) {
        let mut lanes = lanes.to_vec();
        lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
        c.rig(|r| {
            for (i, &(q, enter)) in lanes.iter().enumerate() {
                let next = |j: usize| lanes.get(j).map(|n| js::abs(n.0 - q));
                let sides = [(-1., i.checked_sub(1).and_then(next)), (1., next(i + 1))];
                for (k, gap) in sides {
                    // Two posts between lanes that lie apart, else one for both.
                    let room = gap.map_or(1., |g| g / 2. - self.half);
                    let near = room < POST / 2. + 0.02;
                    if near && gap.is_some() && k > 0. {
                        continue;
                    }
                    let u = if gap.is_some() && !near { q + k * (self.half + room - POST / 2. - 0.02) } else { q + k * if gap.is_none() { self.outer } else { self.half } };
                    self.post(r, u, -before, !enter);
                    if near || gap.is_none() {
                        self.railing(r, u, before, gap.is_none().then_some(k));
                    } else if k > 0. {
                        self.railing(r, u + 0.02 + POST / 2., before, None);
                    }
                }
                let y = self.lift + PRINT + 0.0025;
                self.disc(r, print(c.b, enter, i % 4 == 2), q, -before - 0.62, y);
                if enter && before > 2. {
                    r.b.rod(SLIM, (r.at)(-1.6, q, 0.), (r.at)(-1.6, q, 0.92), 0.038, 0xb7bcbd, 0.);
                }
            }
            if self.studs {
                let (l, z) = (lanes[0].0 - self.outer - 0.1, lanes[lanes.len() - 1].0 + self.outer + 0.1);
                let mid = (l + z) / 2.;
                let parts = if lanes.len() > 2 { vec![[l, mid - 0.3], [mid + 0.3, z]] } else { vec![[l, z]] };
                for [a, z] in parts {
                    r.b.box_(Mat::BUMPS, c.d - c.way * (before + 0.24), (a + z) / 2., c.f + self.lift + 0.004, z - a, 0.008, 0.3, WHITE);
                }
            }
        });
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
        block(Mat::PAINT, half, [0.2, 0.86], 0xe9e8e2);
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
        let right = self.right(r);
        let picture = |key: Mat, w: f64, a: [f64; 2], z: [f64; 2], eye: Vector3| {
            let at = |s: f64, [i, h]: [f64; 2], v: f64| ((r.at)(t + i, q + s * right * w, h), [(s + 1.) / 2., v]);
            b.quad_uv(key, facing([at(-1., a, 0.), at(1., a, 0.), at(1., z, 1.), at(-1., z, 1.)], eye), WHITE);
        };
        picture(lamp(b, stop), half, [-half - 0.001, brow + 0.001], [half, top + 0.001], (r.at)(t - 1., q, 3.));
        picture(front(b), half - 0.01, [-half - 0.003, 0.22], [-half - 0.003, 0.84], (r.at)(t - 9., q, 0.5));
    }
    /// 1 where `q` grows to the right of who comes to the steps.
    fn right(&self, r: &Rig) -> f64 {
        let (o, t, q) = ((r.at)(0., 0., 0.), (r.at)(1., 0., 0.), (r.at)(0., 1., 0.));
        let ([ax, az], [bx, bz]) = ([t.x - o.x, t.z - o.z], [q.x - o.x, q.z - o.z]);
        // Right of a walk along (x, z) is (−z, x).
        js::sign(bx * -az + bz * ax)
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
            let along = -k * self.right(r);
            let at = |s: f64, h: f64, v: f64| ((r.at)(mid + s * along * w, u, h), [(s + 1.) / 2., v]);
            let corners = [at(-1., 0.4, 0.), at(1., 0.4, 0.), at(1., 0.82, 1.), at(-1., 0.82, 1.)];
            r.b.quad_uv(rules(r.b), facing(corners, (r.at)(mid, u + k, 0.6)), WHITE);
            let away = (r.at)(mid, u - k * 0.004, 0.);
            let base = (r.at)(mid, u, 0.);
            let back = corners.map(|c| crate::geom::v3(c.0.x + away.x - base.x, c.0.y, c.0.z + away.z - base.z));
            r.quad_to(Mat::PAINT, back, (r.at)(mid, u - k, 0.6), 0xd9dad6);
        }
    }
    /// A round print flat on the floor.
    fn disc(&self, r: &Rig, key: Mat, q: f64, t: f64, y: f64) {
        const R: f64 = 0.24;
        let right = self.right(r);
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
}
