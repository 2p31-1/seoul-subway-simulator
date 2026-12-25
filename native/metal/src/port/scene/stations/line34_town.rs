//! `src/scene/stations/line34-town.ts`. Landmarks a few steps from the exits of
//! Lines 3 and 4. Places and outlines of the first two follow the common
//! footprints. Shapes are read from the photographs named below, heights and
//! the smaller sizes are estimates.
use super::design_plaza::{CENTRE, design_plaza};
use super::line34_gates::{gate_block, has_lost, lost_buildings};
use super::line34_giants::giant_block;
use super::line34_greenhouses::greenhouse;
use super::line34_greens::{greens, has_greens};
use super::line34_squares::{has_square, squares};
use super::line78_town::tile_of;
use super::town_parts::{Block, Form, Grid, Pen, Spot, round, sides, turn};
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use std::sync::LazyLock;

const STONE: u32 = 0xa9a399;
const PALE: u32 = 0xbab4a8;
const TILES: u32 = 0x43484b;
const TIMBER: u32 = 0x55302a;
const GREEN: u32 = 0x3f5f52;
const PLASTER: u32 = 0xcdcac2;
const GRANITE: u32 = 0xa59f93;
const MOULDING: u32 = 0xb9b3a6;
const EAVES: u32 = 0x6d706e;
const SIDES: [f64; 2] = [-1., 1.];

/// Local axes: u along the width, v to the side that faces outwards.
pub(super) fn axes(x: f64, z: f64, yaw: f64) -> impl Fn(f64, f64) -> Spot + Copy {
    move |u, v| [x + js::cos(yaw) * u + js::sin(yaw) * v, z - js::sin(yaw) * u + js::cos(yaw) * v]
}
/// Solids set out on local axes.
#[derive(Clone, Copy)]
pub(super) struct Site<'a, A> {
    pub d: &'a Pen<'a>,
    pub at: A,
}
/// Middle and size of a plan on the local axes.
pub(super) type Plan = [f64; 4];
impl<A: Fn(f64, f64) -> Spot> Site<'_, A> {
    pub fn capped(&self, [u, v, w, l]: Plan, low: f64, high: f64, color: u32, roof: u32) {
        let at = &self.at;
        let plan =
            turn(vec![at(u - w / 2., v - l / 2.), at(u + w / 2., v - l / 2.), at(u + w / 2., v + l / 2.), at(u - w / 2., v + l / 2.)]);
        self.d.prism(&plan, low, high, color, roof);
    }
    pub fn block(&self, plan: Plan, low: f64, high: f64, color: u32) {
        self.capped(plan, low, high, color, color);
    }
    /// Tiled roof whose slopes sag and whose corners turn up.
    pub fn hip(&self, cv: f64, half: [f64; 2], eave: f64, rise: f64, top: f64) {
        self.hip_in(cv, half, eave, rise, top, [TILES, GREEN, EAVES]);
    }
    /// The same in other colours: tiles, painted rafters and the edge.
    pub fn hip_in(&self, cv: f64, [half_u, half_v]: [f64; 2], eave: f64, rise: f64, top: f64, [tiles, rafters, edge]: [u32; 3]) {
        let (n, m) = (20., 10.);
        let height = |u: f64, v: f64| {
            let t = js::min(1., js::min((half_u - js::abs(u)) / (half_v * 1.05), (half_v - js::abs(v)) / half_v) / top);
            eave + rise * js::pow(t, 1.4) + 1.1 * js::pow(js::abs(u) / half_u, 6.) * js::pow(js::abs(v) / half_v, 4.)
        };
        let place = |i: f64, j: f64| (half_u * (2. * i / n - 1.), half_v * (2. * j / m - 1.));
        let p = |i: f64, j: f64| {
            let (u, v) = place(i, j);
            self.d.at((self.at)(u, cv + v), height(u, v))
        };
        let under = |i: f64, j: f64| {
            let (u, v) = place(i, j);
            self.d.at((self.at)(u, cv + v), eave - 0.35 + (height(u, v) - eave) * 0.25)
        };
        let b = self.d.b;
        for i in js::range(0., n) {
            for j in js::range(0., m) {
                b.quad(Mat::BASE, p(i, j), p(i + 1., j), p(i + 1., j + 1.), p(i, j + 1.), tiles, 2.);
                // Painted rafters below the overhang.
                if i < 3. || i >= n - 3. || j < 2. || j >= m - 2. {
                    b.quad(Mat::PAINT, under(i, j), under(i + 1., j), under(i + 1., j + 1.), under(i, j + 1.), rafters, 1.);
                }
            }
        }
        for j in [0., m] {
            for i in js::range(0., n) {
                b.quad(Mat::PAINT, p(i, j), p(i + 1., j), under(i + 1., j), under(i, j), edge, 1.);
            }
        }
        for i in [0., n] {
            for j in js::range(0., m) {
                b.quad(Mat::PAINT, p(i, j), p(i, j + 1.), under(i, j + 1.), under(i, j), edge, 1.);
            }
        }
    }
    /// Painted beam seen from both sides.
    fn beam(&self, a: Spot, z: Spot, low: f64, high: f64) {
        for ends in [[a, z], [z, a]] {
            self.d.sheet(Mat::PAINT, ends, [low, high], GREEN, 0.02);
        }
    }
    /// Dark timber storey: red columns, brackets and shutters.
    pub fn storey(&self, cv: f64, w: f64, l: f64, low: f64, high: f64, bays: f64) {
        self.block([0., cv, w - 0.5, l - 0.5], low, high, 0x3a2a26);
        let beam = high - 0.9;
        let at = &self.at;
        for s in SIDES {
            self.beam(at(-w / 2., cv + s * l / 2.), at(w / 2., cv + s * l / 2.), beam, high);
            for i in js::range_to(0., bays) {
                self.block([(i / bays - 0.5) * w, cv + s * l / 2., 0.55, 0.55], low, beam + 0.2, TIMBER);
            }
        }
        for s in SIDES {
            self.beam(at(s * w / 2., cv - l / 2.), at(s * w / 2., cv + l / 2.), beam, high);
            self.block([s * w / 2., cv, 0.55, 0.55], low, beam + 0.2, TIMBER);
        }
    }
    /// Opening with a round head, drawn on a wall that faces `s`.
    pub fn arch(&self, v: f64, s: f64, w: f64, spring: f64, color: u32, ring: u32) {
        let n = 12.;
        let r = w / 2.;
        let e = |i: f64, k: f64| [-js::cos(PI * i / n) * r * k, spring + js::sin(PI * i / n) * r * k];
        let point = |[u, y]: [f64; 2], out: f64| self.d.at((self.at)(u, v + out), y);
        let p = |u: f64, y: f64| point([u, y], s * 0.05);
        let b = self.d.b;
        b.quad(Mat::PAINT, p(-r, 0.), p(r, 0.), p(r, spring), p(-r, spring), color, 1.);
        for i in js::range(0., n) {
            let (a, z) = (e(i, 1.), e(i + 1., 1.));
            let (f, g) = (e(i, 1.2), e(i + 1., 1.2));
            b.quad(Mat::PAINT, p(0., spring), p(a[0], a[1]), p((a[0] + z[0]) / 2., (a[1] + z[1]) / 2.), p(z[0], z[1]), color, 1.);
            let o = s * 0.09;
            let tone = if i % 2. != 0. { ring } else { ring - 0x0c0c0c };
            b.quad(Mat::BASE, point(a, o), point(z, o), point(g, o), point(f, o), tone, 2.);
        }
    }
}

/// Heunginjimun (#21751): two roofs over a stone podium with stairs on both
/// sides, and the half round outer wall in front of it.
fn east_gate(d: &Pen, _: &[Spot]) {
    // Moved a little along its width, away from the lane at the north end.
    let place = axes(2806., -569., 1.375);
    let at = move |u: f64, v: f64| place(u - 2., v);
    let s = Site { d, at };
    let (cv, l, top) = (-14., 12., 7.);
    s.capped([0., cv, 29., l], -3., top, STONE, 0x8f8b83);
    for k in SIDES {
        // Stepped flanks of the podium.
        for i in js::range(0., 8.) {
            let tone = if i % 2. != 0. { STONE } else { PALE };
            s.capped([k * (14.5 + (i + 0.5) * 0.95), cv, 0.95, l - 2.], -3., top * (1. - (i + 1.) / 9.), tone, 0x9b968c);
        }
        s.arch(cv + k * l / 2., k, 5.2, 3.4, 0x201f1d, PALE);
        // Low brick parapet on the podium.
        let a = at(-14.3, cv + k * (l / 2. - 0.2));
        let z = at(14.3, cv + k * (l / 2. - 0.2));
        for (p, q) in [(a, z), (z, a)] {
            d.wall(p, q, top, top + 0.95, 0x8a7f74, 0.12);
        }
    }
    s.storey(cv, 23., 8.4, top, 10.5, 5.);
    s.hip(cv, [15.2, 7.4], 10.4, 3., 0.62);
    s.storey(cv, 20.6, 6.4, 12.6, 15.6, 5.);
    s.hip(cv, [14.2, 6.9], 15.5, 5., 1.);
    // Plastered ridge with an ornament at both ends.
    s.capped([0., cv, 14.6, 0.5], 20.2, 21.1, PLASTER, TILES);
    for k in SIDES {
        s.block([k * 7.4, cv, 0.7, 0.6], 20.2, 22., 0x5d6163);
    }
    // Outer wall, open at one end beside the podium.
    let n = 22.;
    let c = cv + l / 2. + 1.5;
    let r = [19.6, 23.4];
    let end = |i: f64| -0.5 * PI + PI * (0.06 + 0.94 * i / n);
    let q = |k: f64, e: f64| at(js::sin(e) * k, c + js::cos(e) * k);
    for i in js::range(1., n) {
        let (t, u) = (end(i), end(i + 1.));
        let tone = if i % 2. != 0. { STONE } else { 0xa19b91 };
        d.prism(&turn(vec![q(r[0], t), q(r[0], u), q(r[1], u), q(r[1], t)]), -3., 5.9, tone, 0x8f8b83);
        // Battlements with a gap between two of them.
        let g = (u - t) * 0.1;
        let merlon = turn(vec![q(r[1] - 0.8, t + g), q(r[1] - 0.8, u - g), q(r[1], u - g), q(r[1], t + g)]);
        d.prism(&merlon, 5.9, 7.2, 0x8a7f74, TILES);
    }
}
/// Jangchung Arena: a ribbed pale dome on a round hall (#1798, #3404).
fn arena(d: &Pen, _: &[Spot]) {
    let (x, z, n, r, wall, rings) = (2546., 869., 36., 35., 9.4, 7.);
    let plan = turn(round(x, z, r, 36));
    // The street climbs along the hall, so the foot reaches far down.
    d.prism(&plan, -8., wall, 0xc9c4b8, 0xb9b8b2);
    for (i, a, q) in sides(&plan) {
        // Dark glass on the ground floor and a strip below the eaves.
        d.pane([a, q], [0.06, 0.94], [0.4, 3.6], 0x33424a, i);
        d.pane([a, q], [0.03, 0.97], [6.2, 8.2], 0x3d5058, i + 50.);
        d.wall(a, q, 4.1, 5.3, 0xe2e0d8, 0.7);
    }
    let p = |i: f64, j: f64| {
        let t = j / rings;
        let k = (r + 1.8) * (1. - t);
        let e = 2. * PI * i / n;
        d.at([x + k * js::cos(e), z + k * js::sin(e)], wall - 0.2 + 11.5 * (1. - js::pow(1. - t, 2.)) * 0.98)
    };
    for i in js::range(0., n) {
        for j in js::range(0., rings) {
            // The last ring stops short of the crown.
            let inner = |i: f64| {
                let mut v = p(i, j + 1.);
                if j == rings - 1. {
                    v.lerp(p(i, j), 0.02);
                }
                v
            };
            let tone = if i % 2. != 0. { 0xe4e5e2 } else { 0xd6d8d6 };
            d.b.quad(Mat::BASE, p(i, j), p(i + 1., j), inner(i + 1.), inner(i), tone, 6.);
        }
        let (a, q) = (p(i, 0.), p(i + 1., 0.));
        let drop = |v: Vector3| Vector3::new(v.x, v.y - 1.1, v.z);
        d.b.quad(Mat::PAINT, drop(a), drop(q), q, a, 0xe9e9e5, 1.);
    }
    // Entrance towards the station.
    let s = Site { d, at: axes(x, z, PI - 0.3) };
    s.capped([0., r + 2.2, 17., 6.], -8., 4.6, 0xd8d5cc, 0xb9b8b2);
    s.block([0., r + 5.25, 14., 0.2], 0.1, 3.6, 0x2f3c43);
}
/// Independence Gate (#22898): a granite arch about 14 m high and 11.5 m
/// wide, with a parapet. Its way through runs square to the flyover.
fn independence(near: &Pen, _: &[Spot]) {
    // The lawn lies 3.4 m below the building that this is drawn with.
    let d = &Pen { b: near.b, y: near.y - 3.4, mode: near.mode };
    let at = axes(-1648., -668., js::atan2(-0.629, -0.777));
    let s = Site { d, at };
    let (w, l, r, spring) = (11.5, 6.2, 2.5, 5.6);
    // Two piers, and the masonry over the way through.
    for k in SIDES {
        s.block([k * (w / 2. + r) / 2., 0., w / 2. - r, l], -3., 12.4, GRANITE);
    }
    let n = 12.;
    let e = |i: f64| [-js::cos(PI * i / n) * r, spring + js::sin(PI * i / n) * r];
    for i in js::range(0., n) {
        let (a, b) = (e(i), e(i + 1.));
        for k in SIDES {
            let p = |[u, y]: [f64; 2], o: f64| d.at(at(u, k * (l / 2. + o)), y);
            d.b.quad(Mat::BASE, p(a, 0.), p(b, 0.), p([b[0], 12.4], 0.), p([a[0], 12.4], 0.), GRANITE, 2.);
            let out = |q: [f64; 2]| [q[0] * 1.24, spring + (q[1] - spring) * 1.24];
            let tone = if i % 2. != 0. { 0xbdb7aa } else { 0xaea89b };
            d.b.quad(Mat::BASE, p(a, 0.08), p(b, 0.08), p(out(b), 0.08), p(out(a), 0.08), tone, 2.);
        }
        let p = |[u, y]: [f64; 2], v: f64| d.at(at(u, v), y);
        d.b.quad(Mat::BASE, p(a, -l / 2.), p(b, -l / 2.), p(b, l / 2.), p(a, l / 2.), 0x8d877b, 2.);
    }
    // Mouldings, pilasters, name stone, parapet and the four corner posts.
    for (low, high, out) in [(5.1, 5.6, 0.25), (10.4, 10.9, 0.3), (12.4, 12.9, 0.45)] {
        for k in SIDES {
            s.block([k * (w / 2. + r + 0.2) / 2., 0., w / 2. - r + out, l + 2. * out], low, high, MOULDING);
            if low > 9. {
                s.block([0., k * (l / 2. + out / 2.), 2. * r + 1., out], low, high, MOULDING);
            }
        }
    }
    s.block([0., 0., 2. * r + 0.2, l], 12.3, 12.6, MOULDING);
    for k in SIDES {
        s.block([0., k * (l / 2. + 0.1), 3.4, 0.2], 9.1, 10.2, 0xd0cbbf);
        for j in SIDES {
            s.block([j * (w / 2. - 0.7), k * (l / 2. + 0.12), 0.9, 0.24], 0., 10.4, 0xb4aea1);
            s.block([j * (w / 2. - 0.25), k * (l / 2. - 0.25), 1., 1.], 12.9, 14.3, MOULDING);
            s.block([j * (w / 2. - 0.1), 0., 0.35, l - 1.4], 12.9, 13.8, 0xb0aa9d);
        }
        for i in js::range_to(-4., 4.) {
            s.block([i * 1.05, k * (l / 2. - 0.1), 0.55, 0.3], 12.9, 13.7, 0xb0aa9d);
        }
        s.block([0., k * (l / 2. - 0.1), w - 1.4, 0.4], 13.7, 13.95, MOULDING);
    }
}

/// A park building of the common data in plain form. Independence Gate has no
/// footprint there, so it is drawn together with this neighbour.
static LODGE: LazyLock<[Spot; 4]> = LazyLock::new(|| {
    let at = axes(-1684., -664., 1.084);
    [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[a, b]| at(a * 16., b * 8.))
});
pub fn line34_block(x: f64, z: f64) -> Option<Block> {
    let plain = |height| Block { height, ..Block::default() };
    Some(match (x, z) {
        (2806., -569.) => Block { draw: Some(east_gate), ..plain(21.) },
        (2546., 869.) => Block { draw: Some(arena), ..plain(20.) },
        // The common data repeats the arena as a larger square.
        (2536., 865.) => plain(6.),
        (-1684., -664.) => Block {
            plan: Some(&*LODGE),
            form: Some(Form::Grid(Grid {
                h: 9.,
                floors: 2.,
                bay: 4.,
                base: 1.2,
                open: [0.6, 0.5],
                wall: 0xa67a66,
                pane: 0x3d4a50,
                foot: None,
            })),
            draw: Some(independence),
            ..plain(9.)
        },
        _ => return giant_block(x, z).or_else(|| gate_block(x, z)).or_else(|| greenhouse(x, z)),
    })
}

/// Middle of Gwanghuimun on the map (relation 10756462).
const SOUTH_GATE: Spot = [2826.3, 182.];
/// Whether a tile holds a landmark that the building records leave out.
pub fn has_line34_landmark(tile: (i32, i32)) -> bool {
    has_lost(tile)
        || has_square(tile)
        || has_greens(tile)
        || [CENTRE, SOUTH_GATE].iter().any(|p| tile == tile_of(p[0], p[1]))
}
pub fn line34_landmarks(b: &Batch, land: &dyn Land, floor: &dyn Fn(f64, f64, f64, f64, f64) -> f64, tile: (i32, i32), mode: LightMode) {
    lost_buildings(b, land, tile, mode);
    squares(b, land, tile, mode);
    greens(b, land, floor, tile, mode);
    if tile == tile_of(CENTRE[0], CENTRE[1]) {
        design_plaza(b, land);
    }
    if tile == tile_of(SOUTH_GATE[0], SOUTH_GATE[1]) {
        south_gate(&Pen { b, y: pavement(land, SOUTH_GATE[0], SOUTH_GATE[1]), mode });
    }
}
/// Gwanghuimun (21850): one tiled roof over a stone podium with an arch, and a
/// stretch of the city wall beside it. Sizes besides the plan are estimates.
fn south_gate(d: &Pen) {
    let at = axes(SOUTH_GATE[0], SOUTH_GATE[1], -1.75);
    let s = Site { d, at };
    let (l, top) = (11.5, 6.2);
    s.capped([0., 0., 18., l], -3., top, STONE, 0x8f8b83);
    for k in SIDES {
        s.arch(k * l / 2., k, 4.8, 2.6, 0x4a4540, PALE);
        let a = at(-8.8, k * (l / 2. - 0.2));
        let z = at(8.8, k * (l / 2. - 0.2));
        for (p, q) in [(a, z), (z, a)] {
            d.wall(p, q, top, top + 0.9, 0x7f766d, 0.12);
        }
    }
    s.storey(0., 11., 5.6, top, 9.5, 3.);
    s.hip(0., [7.8, 5.], 9.4, 4.4, 1.);
    s.capped([0., 0., 6.4, 0.45], 13.5, 14.3, PLASTER, TILES);
    for k in SIDES {
        s.block([k * 3.3, 0., 0.6, 0.55], 13.5, 15., 0x5d6163);
    }
    // The wall comes down in steps, with battlements on its outer side.
    for i in js::range(0., 7.) {
        let tone = if i % 2. != 0. { STONE } else { 0xa19b91 };
        let high = 5.4 - i * 0.35;
        s.capped([9. + 2. * (i + 0.5), 0., 2., 4.4], -3., high, tone, 0x8f8b83);
        s.capped([9. + 2. * (i + 0.5), 1.8, 1.7, 0.8], high, high + 1.1, 0x8a7f74, TILES);
    }
}
