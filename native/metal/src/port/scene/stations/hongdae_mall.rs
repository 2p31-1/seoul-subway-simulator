//! 홍대입구역 위의 복합역사 두 채. 남동쪽은 기둥 위에 뜬 유리 상가이고 7번 출구가 그 앞에 있다.
//! 북서쪽은 흰 판을 두른 상가 위에 호텔이 선 건물로, 남서쪽 아래로 길게 트인 통로가 지난다.
//!
//! 자리는 seoul-buildings.bin의 두 윤곽(82 x 29 m, 110 x 33 m), 모양은 624(남쪽 상공), 19464(북서쪽
//! 상공), 19481(남동쪽 상공), 1402(남동쪽 길), 26934(7번 출구 앞), 1398(북서쪽), 1400·1401·21422
//! (건물 밑)에서 읽었다. 통로 바닥의 옛 선로 무늬는 1400과 21422를 보고 어림했다.
//! 층 높이와 꺾인 자리는 사람과 기둥으로 어림했다. 가게 이름과 광고는 그리지 않는다.
use super::town_parts::{Block, Pen, Spot, length, sides, turn};
use crate::js;
use crate::material::Mat;
use crate::scene::materials::LightMode;

/// Centres of the two footprints, as in the common data.
const EAST: Spot = [-4473., 990.];
const WEST: Spot = [-4553., 911.];
const EAST_TOP: f64 = 28.6;
const WEST_TOP: f64 = 65.6;
/// Undersides of the parts that stand on columns.
const EAST_LOW: f64 = 7.6;
const WEST_LOW: f64 = 6.8;
/// Top of the shops below the hotel.
const SHOPS: f64 = 27.;

const GLASS: u32 = 0x6d97a3;
const SPANDREL: u32 = 0x93a9b0;
const MULLION: u32 = 0x4f5f66;
const WHITE: u32 = 0xdcdfde;
const PANEL: u32 = 0xc3c8cb;
const MINT: u32 = 0xa7bbb0;
const SEAM: u32 = 0x9aa1a4;
const SOFFIT: u32 = 0x8a8b8a;
const COLUMN: u32 = 0xcfccc3;
const DARK: u32 = 0x3b4247;

/// Local axes: u to the south-east along the old railway, v to the south-west.
struct Place<'a> {
    d: &'a Pen<'a>,
    mid: Spot,
    /// Cosine and sine of the turn on the map.
    turn: [f64; 2],
}
impl<'a> Place<'a> {
    fn new(d: &'a Pen<'a>, mid: Spot, angle: f64) -> Self {
        Self { d, mid, turn: [js::cos(angle), js::sin(angle)] }
    }
    fn at(&self, [u, v]: Spot) -> Spot {
        let [c, s] = self.turn;
        [self.mid[0] + c * u - s * v, self.mid[1] + s * u + c * v]
    }
    /// A solid whose walls are dressed by `dress` from their ends in local axes.
    fn mass(&self, plan: &[Spot], [low, high]: [f64; 2], [wall, roof]: [u32; 2], dress: impl Fn(Spot, Spot, [Spot; 2])) {
        // The axes keep their hand, so the order holds on the map as well.
        let plan = turn(plan.to_vec());
        let map: Vec<_> = plan.iter().map(|&p| self.at(p)).collect();
        self.d.prism(&map, low, high, wall, roof);
        for (_, p, q) in sides(&plan) {
            dress(p, q, [self.at(p), self.at(q)]);
        }
    }
    fn block(&self, [u, v, w, l]: [f64; 4], tall: [f64; 2], color: u32) {
        let (w, l) = (w / 2., l / 2.);
        self.mass(&[[u - w, v - l], [u + w, v - l], [u + w, v + l], [u - w, v + l]], tall, [color; 2], |_, _, _| {});
    }
    /// The ceiling below a raised part, with the joints and lamps of 1401.
    fn soffit(&self, plan: &[Spot], y: f64, color: u32) {
        let map: Vec<_> = turn(plan.to_vec()).iter().map(|&p| self.at(p)).collect();
        self.d.lid(&map, color, true, |_| y);
    }
    fn lamp(&self, u: f64, v: f64, y: f64) {
        let lit = self.d.mode != LightMode::Day;
        let (key, color) = if lit { (Mat::LIGHT, 0xffe9c4) } else { (Mat::PAINT, 0xf2efe6) };
        let r = 0.16;
        let [a, b, c, e] = [[-r, -r], [r, -r], [r, r], [-r, r]].map(|[i, j]| self.d.at(self.at([u + i, v + j]), y - 0.02));
        self.d.b.quad(key, a, b, c, e, color, 1.);
    }
    /// Round column.
    fn column(&self, u: f64, v: f64, r: f64, high: f64, color: u32) {
        let ring: Vec<_> = (0..14)
            .map(|i| {
                let t = js::PI * i as f64 / 7.;
                self.at([u + r * js::cos(t), v + r * js::sin(t)])
            })
            .collect();
        for (_, p, q) in sides(&turn(ring)) {
            self.d.wall(p, q, -3., high, color, 0.);
        }
    }
}
/// Part of a wall between two distances from its first end.
fn cut([a, z]: [Spot; 2], from: f64, to: f64) -> [Spot; 2] {
    let l = length(a, z);
    [from, to].map(|t| [a[0] + (z[0] - a[0]) * t / l, a[1] + (z[1] - a[1]) * t / l])
}
/// Upright strips over a wall, `pitch` metres apart.
fn uprights(d: &Pen, side: [Spot; 2], tall: [f64; 2], pitch: f64, wide: f64, color: u32, out: f64) {
    let l = length(side[0], side[1]);
    let n = js::max(1., js::round(l / pitch));
    for i in js::range_to(0., n) {
        let t = js::max(wide / 2., js::min(l - wide / 2., l * i / n));
        d.sheet(Mat::BASE, cut(side, t - wide / 2., t + wide / 2.), tall, color, out);
    }
}
fn lines(d: &Pen, side: [Spot; 2], [low, high]: [f64; 2], step: f64, color: u32, out: f64) {
    for y in js::upto(low + step, high - 0.1, step) {
        d.sheet(Mat::BASE, side, [y - 0.03, y + 0.03], color, out);
    }
}
/// Glass from edge to edge: a clear band and a paler one at every floor.
fn curtain(d: &Pen, side: [Spot; 2], [low, high]: [f64; 2], floors: f64, glass: u32, seed: f64) {
    let l = length(side[0], side[1]);
    if l < 0.4 {
        return;
    }
    let storey = (high - low) / floors;
    let suites = js::max(1., js::round(l / 7.));
    for f in js::range(0., floors) {
        let y = low + storey * f;
        for j in js::range(0., suites) {
            d.pane_out(side, [j / suites, (j + 1.) / suites], [y + storey * 0.3, y + storey], glass, seed * 31. + f * 7. + j, 0.05);
        }
        d.sheet(Mat::PAINT, side, [y, y + storey * 0.3], SPANDREL, 0.05);
        for h in [y, y + storey * 0.3, y + storey * 0.65] {
            d.sheet(Mat::BASE, side, [h, h + 0.07], MULLION, 0.08);
        }
    }
    uprights(d, side, [low, high], 1.5, 0.07, MULLION, 0.09);
}
/// Metal panels with their joints.
fn panels(d: &Pen, side: [Spot; 2], tall: [f64; 2], color: u32) {
    d.sheet(Mat::BASE, side, tall, color, 0.04);
    lines(d, side, tall, 2.2, SEAM, 0.06);
    uprights(d, side, tall, 3.4, 0.05, SEAM, 0.06);
}
fn rail(d: &Pen, side: [Spot; 2], y: f64) {
    for h in [0.5, 1.1] {
        for ends in [side, [side[1], side[0]]] {
            d.sheet(Mat::BASE, ends, [y + h, y + h + 0.05], 0xb9bfc1, 0.);
        }
    }
    uprights(d, side, [y, y + 1.1], 2.4, 0.05, 0xb9bfc1, 0.);
    uprights(d, [side[1], side[0]], [y, y + 1.1], 2.4, 0.05, 0xb9bfc1, 0.);
}

/// The south-eastern building.
fn east(d: &Pen, _: &[Spot]) {
    let s = Place::new(d, EAST, 0.646);
    // The blind block at the street between the two: mint below, and above it
    // white fins over dark slots (624, 1402).
    let (from, bend) = (-41., -9.);
    let top = EAST_TOP + 2.2;
    let blind = [[from, -14.], [bend, -14.], [bend, 13.8], [from, 13.8]];
    s.mass(&blind, [-3., top], [PANEL, 0xb9bcbc], |p, q, side| {
        let l = length(p, q);
        if p[1] < -13. && q[1] < -13. {
            return panels(d, side, [0.4, top - 0.2], WHITE);
        }
        let waist = 14.6;
        panels(d, side, [0.4, waist], MINT);
        d.sheet(Mat::BASE, side, [waist, top], WHITE, 0.04);
        d.sheet(Mat::PAINT, side, [waist + 4.4, waist + 5.6], 0x9aa3a8, 0.05);
        uprights(d, cut(side, 1., l - 1.), [waist + 0.3, top - 0.5], 2.7, 0.95, DARK, 0.07);
    });

    // The glazed part on columns. Its front draws back beside the blind block,
    // behind the canopy of exit 7, and folds twice towards the end (26934, 1402).
    let glazed = [[bend, -14.], [30., -14.], [30., -8.], [37., -8.], [37., -3.], [41., -3.], [41., 10.], [34., 14.4], [17., 14.2], [bend, 6.4]];
    s.mass(&glazed, [EAST_LOW, EAST_TOP], [PANEL, 0xa9adad], |p, q, side| {
        // White panels face the lane in the north-east and step down (19481).
        if p[1] < -2.9 && q[1] < -2.9 {
            return panels(d, side, [EAST_LOW, EAST_TOP], WHITE);
        }
        if js::abs(p[0] - q[0]) < 0.1 && js::abs(p[0] - bend) < 0.1 {
            return;
        }
        curtain(d, side, [EAST_LOW + 0.3, EAST_TOP], 5., GLASS, p[0]);
        rail(d, side, EAST_TOP);
    });
    s.soffit(&glazed, EAST_LOW, SOFFIT);
    // Lower wing along the lane, one step out and two floors down.
    s.mass(&[[30., -14.], [38.5, -14.], [38.5, -8.], [30., -8.]], [EAST_LOW, 21.], [PANEL, 0xa9adad], |p, q, side| {
        if p[1].max(q[1]) < -7.9 || p[0].min(q[0]) > 38. {
            panels(d, side, [EAST_LOW, 21.], WHITE);
        }
    });
    s.soffit(&[[30., -14.], [38.5, -14.], [38.5, -8.], [30., -8.]], EAST_LOW, SOFFIT);
    for u in [19., 28., 37.] {
        s.column(u, 10.8, 0.62, EAST_LOW, COLUMN);
    }
    for u in [10., 19., 28., 36.] {
        s.column(u, -1.4, 0.62, EAST_LOW, COLUMN);
    }
    for u in [2., 11., 20., 29.] {
        s.column(u, -12.2, 0.62, EAST_LOW, COLUMN);
    }
    // Panelled stair cores below the ceiling (1401).
    for plan in [[-1., -6.6, 8., 8.], [25., -7.6, 6.4, 5.6]] {
        let [u, v, w, l] = plan;
        let core = [[u - w / 2., v - l / 2.], [u + w / 2., v - l / 2.], [u + w / 2., v + l / 2.], [u - w / 2., v + l / 2.]];
        s.mass(&core, [-3., EAST_LOW], [0x9c9ea3, 0x9c9ea3], |_, _, side| panels(d, side, [0.2, EAST_LOW], 0x9c9ea3));
    }
    for u in js::upto(4., 38., 5.6) {
        for v in [-10., -4.4, 1.6, 7.4] {
            s.lamp(u, v, EAST_LOW);
        }
    }
    // Rows of solar panels on the roof (624).
    for v in [-5., -1., 3., 7.] {
        s.block([22., v, 27., 2.7], [EAST_TOP + 0.5, EAST_TOP + 0.62], 0x2c3542);
        for u in [10., 22., 34.] {
            s.block([u, v, 0.12, 2.2], [EAST_TOP - 0.1, EAST_TOP + 0.5], 0x8d9293);
        }
    }
    s.block([-25., 0., 12., 9.], [top - 0.1, top + 1.4], 0xc6c9c8);
}

/// The hotel over its shops.
fn west(d: &Pen, _: &[Spot]) {
    let s = Place::new(d, WEST, 0.7176);
    // The shops widen towards the south-east, where the corner is glass (624).
    let podium = [[-55., -16.], [55., -16.], [55., 11.], [47., 16.2], [32., 15.8], [2., 8.6], [-55., 7.6]];
    s.mass(&podium, [WEST_LOW, SHOPS], [PANEL, 0xa98f7c], |p, q, side| {
        let (u, v) = ((p[0] + q[0]) / 2., (p[1] + q[1]) / 2.);
        let l = length(p, q);
        if v < -15. {
            panels(d, side, [WEST_LOW, SHOPS], PANEL);
        } else if u < -54. {
            // The street front: a white frame round one great window (1398).
            panels(d, side, [WEST_LOW, SHOPS], WHITE);
            let inner = cut(side, 5.4, l - 3.2);
            d.sheet(Mat::BASE, inner, [WEST_LOW + 5.4, SHOPS - 4.2], 0xb59a82, 0.08);
            curtain(d, cut(side, 6.6, l - 4.4), [WEST_LOW + 6.2, SHOPS - 5.2], 3., 0x53626a, 3.);
        } else if u > 54. {
            panels(d, side, [WEST_LOW, SHOPS], MINT);
        } else if u > 30. {
            curtain(d, side, [WEST_LOW + 1., SHOPS - 3.6], 4., 0x4f6f70, u);
        } else {
            let color = if u > 2. { MINT } else { 0xb3b0b6 };
            panels(d, side, [WEST_LOW, SHOPS], color);
            // Slanted window high in the wall, above the way below.
            if u < 2. {
                curtain(d, cut(side, l * 0.1, l * 0.34), [WEST_LOW + 5., WEST_LOW + 12.], 2., 0x4a565c, 5.);
            }
        }
        // White edge round the terrace.
        d.sheet(Mat::BASE, side, [SHOPS - 1.7, SHOPS + 0.4], 0xe9ebe9, 0.14);
        rail(d, side, SHOPS + 0.2);
    });
    s.soffit(&podium, WEST_LOW, 0xb9bbb9);
    // Shops at the ground behind the open way, glass over a low granite kerb (1400).
    s.mass(&[[-46., -15.4], [51., -15.4], [51., -0.4], [-46., -0.4]], [-3., WEST_LOW], [0x74797b; 2], |p, q, side| {
        if p[1].max(q[1]) < -15. {
            return panels(d, side, [0.2, WEST_LOW], 0xa9acad);
        }
        let l = length(p, q);
        let n = js::max(1., js::round(l / 2.));
        for j in js::range(0., n) {
            let span = [j / n + 0.02 / n, (j + 0.98) / n];
            d.pane_out(side, span, [0.5, 3.2], 0x86a5a8, j, 0.06);
            d.pane_out(side, span, [3.26, 4.9], if j % 5. < 3. { 0xc7b291 } else { 0x86a5a8 }, j + 90., 0.06);
            d.pane_out(side, span, [4.96, WEST_LOW - 0.2], 0x7f9da2, j + 180., 0.06);
        }
        d.sheet(Mat::BASE, side, [-1., 0.5], 0xb7b5af, 0.1);
        uprights(d, side, [0.5, WEST_LOW], 2., 0.06, 0x24282b, 0.09);
    });
    // Oval metal piers with dark rings along the outer side (1400, 21422).
    let edge = |u: f64| match u {
        ..2. => 7.6 + (u + 55.) / 57.,
        ..32. => 8.6 + (u - 2.) * 0.24,
        _ => 15.8 + (u - 32.) * 0.026,
    };
    for u in js::upto(-49., 46., 10.4) {
        let v = edge(u) - 1.7;
        for k in [-0.7, 0., 0.7] {
            s.column(u + k, v, 0.9, WEST_LOW, 0xc9cccd);
        }
        for y in [1.3, 3., 4.7] {
            for k in [-0.7, 0.7] {
                s.column_ring(u + k, v, 0.915, y);
            }
        }
    }
    s.arcade(edge);
    // Perforated ceiling: pale strips lit from behind, ribs across (1400).
    let lit = d.mode != LightMode::Day;
    for u in js::upto(-53., 50., 5.2) {
        let wide = edge(u) - 3.4;
        for k in [0.2, 0.62] {
            let (key, color) = if lit { (Mat::LIGHT, 0xe9ede8) } else { (Mat::PAINT, 0xe3e6e2) };
            let v = 0.4 + (wide - 0.4) * k;
            let w = (wide - 0.4) * 0.34;
            let [a, b, c, e] =
                [[u, v], [u + 4.6, v], [u + 4.6, v + w], [u, v + w]].map(|p| d.at(s.at(p), WEST_LOW - 0.03));
            d.b.quad(key, a, b, c, e, color, 1.);
        }
    }

    // The hotel. Its western third is glass with dark bands, the rest stone with
    // a grid of windows, below a dark glass floor (624, 19464, 1398).
    let base = SHOPS;
    let crown = WEST_TOP - 5.4;
    let split = -14.;
    let floors = 10.;
    s.mass(&[[-53.4, -9.], [split, -9.], [split, 7.], [-53.4, 7.]], [base, WEST_TOP - 3.6], [PANEL, 0xa2a4a3], |p, q, side| {
        if p[1].max(q[1]) < -8. {
            return panels(d, side, [base, WEST_TOP - 3.6], 0xb7aca2);
        }
        let l = length(p, q);
        let end = p[0].max(q[0]) < -53.;
        let glass = if end { cut(side, 3.4, l - 0.8) } else { side };
        let span = length(glass[0], glass[1]);
        d.sheet(Mat::BASE, side, [base, WEST_TOP - 3.6], WHITE, 0.03);
        let storey = (WEST_TOP - 4.4 - base) / floors;
        let n = js::max(1., js::round(span / 5.));
        for f in js::range(0., floors) {
            let y = base + storey * f;
            for j in js::range(0., n) {
                d.pane_out(glass, [j / n, (j + 1.) / n], [y + 0.9, y + storey], 0x86a2a8, f * 11. + j, 0.05);
            }
            d.sheet(Mat::BASE, glass, [y + 0.1, y + 0.9], 0x4b5054, 0.06);
            d.sheet(Mat::BASE, glass, [y + 2., y + 2.07], 0xb9c4c6, 0.07);
        }
        uprights(d, glass, [base, WEST_TOP - 4.4], 1.7, 0.06, 0x7c8c91, 0.08);
    });
    s.mass(&[[split, -13.4], [37., -13.4], [37., 6.4], [split, 6.4]], [base, crown], [0x918f8c, 0xa2a4a3], |p, q, side| {
        if p[1].max(q[1]) < -13. {
            return panels(d, side, [base, crown], 0x9c948c);
        }
        let l = length(p, q);
        let n = js::round(l / 3.1);
        let storey = (crown - base - 1.6) / floors;
        for f in js::range(0., floors) {
            for j in js::range(0., n) {
                let y = base + 1.2 + storey * f;
                let c = (j + 0.5) / n;
                let w = 0.33 / n;
                d.sheet(Mat::BASE, cut(side, (c - w) * l - 0.12, (c + w) * l + 0.12), [y + 0.45, y + 2.75], 0xd9dad6, 0.04);
                d.pane_out(side, [c - w, c + w], [y + 0.6, y + 2.6], 0x33504e, f * 37. + j + l, 0.07);
            }
        }
        // Dark lines between every pair of bays.
        uprights(d, side, [base, crown], 6.2, 0.14, 0x66686a, 0.05);
    });
    s.mass(&[[split, -12.4], [36., -12.4], [36., 5.6], [split, 5.6]], [crown, WEST_TOP], [0x4b5a5e, 0x8f9292], |p, _, side| {
        curtain(d, side, [crown + 0.2, WEST_TOP - 0.8], 1., 0x4a6468, p[0] + p[1]);
        d.sheet(Mat::BASE, side, [WEST_TOP - 0.8, WEST_TOP + 0.3], 0xb9bdbc, 0.12);
    });
    // The blind core with the lifts stands behind, a little higher (19464).
    let core = [[-47., -15.4], [8., -15.4], [8., -8.8], [-47., -8.8]];
    s.mass(&core, [base, WEST_TOP + 2.6], [0xa89d93, 0x9b9d9c], |_, _, side| panels(d, side, [base, WEST_TOP + 2.6], 0xa89d93));
    for (i, u) in [-38., -26., -14., -2.].into_iter().enumerate() {
        s.block([u, -15.46, 3., 0.12], [base + 3., WEST_TOP - 2.], 0x4a4d50);
        for f in js::range(0., 5.) {
            let y = base + 5. + f * 6.6 + i as f64 % 2. * 1.6;
            s.block([u, -15.5, 3.2, 0.16], [y, y + 2.2], 0xb5aaa0);
        }
    }
    for [u, v, w, l, h] in [[-34., -1., 16., 9., 2.2], [2., -4., 22., 10., 1.6], [26., -5., 9., 8., 2.4]] {
        let foot = if u < split { WEST_TOP - 3.7 } else { WEST_TOP - 0.1 };
        s.block([u, v, w, l], [foot, foot + h], 0xb1b4b3);
    }
}
impl Place<'_> {
    /// Ground between two lines that run along the building, seen from above.
    fn ribbon(&self, key: Mat, [a, z]: [f64; 2], [near, far]: [[f64; 2]; 2], [ya, yz]: [f64; 2], color: u32) {
        let on = |u: f64, v: f64, y: f64| self.d.at(self.at([u, v]), y);
        self.d.b.quad(key, on(a, near[0], ya), on(a, near[1], ya), on(z, far[1], yz), on(z, far[0], yz), color, 1.);
    }
    /// A flat strip from one point to another, `half` metres to either side.
    fn strip(&self, key: Mat, [a, z]: [Spot; 2], half: f64, y: f64, color: u32) {
        let l = length(a, z);
        let n = [-(z[1] - a[1]) / l * half, (z[0] - a[0]) / l * half];
        let on = |p: Spot, k: f64| self.d.at(self.at([p[0] + n[0] * k, p[1] + n[1] * k]), y);
        self.d.b.quad(key, on(a, 1.), on(z, 1.), on(z, -1.), on(a, -1.), color, 1.);
    }
    /// Floor of the open way: pale stone with the lines of the old sidings, a
    /// guiding strip, and the planted bed the piers stand in (1400, 21422).
    fn arcade(&self, edge: impl Fn(f64) -> f64) {
        const TOP: f64 = 0.24;
        const STONE: u32 = 0xb4b1aa;
        const TRACK: u32 = 0x5a5b5b;
        let (from, to) = (-54., 48.);
        let kerb = |u: f64| edge(u) - 3.2;
        let step = 3.;
        for u in js::range(0., (to - from) / step) {
            let (a, z) = (from + u * step, from + (u + 1.) * step);
            let (ka, kz) = (kerb(a), kerb(z));
            let flat = |key, [va, vz]: [f64; 2], wide: f64, y: f64, color| {
                self.ribbon(key, [a, z], [[va, va + wide], [vz, vz + wide]], [TOP + y; 2], color);
            };
            self.ribbon(Mat::PAINT, [a, z], [[-0.4, ka], [-0.4, kz]], [TOP; 2], STONE);
            // Joint across, guiding strip, kerb and bed.
            self.strip(Mat::BASE, [[a, -0.3], [a, ka]], 0.012, TOP + 0.006, 0x8f8d88);
            flat(Mat::PAINT, [ka - 1.25, kz - 1.25], 0.3, 0.01, 0xd9a92f);
            flat(Mat::PAINT, [ka, kz], 0.2, 0.1, 0xd2d0ca);
            flat(Mat::BASE, [ka + 0.2, kz + 0.2], 2.6, 0.04, 0x7d6a4c);
            let face = [([z, kz], 0.), ([a, ka], 0.), ([a, ka], 0.1), ([z, kz], 0.1)].map(|(p, y)| self.d.at(self.at(p), TOP + y));
            let [p, q, r, t] = face;
            self.d.b.quad(Mat::PAINT, p, q, r, t, 0xc2c0ba, 1.);
        }
        // Both ends run down to the pavement.
        for (ends, y) in [([from - 1.6, from], [-0.15, TOP]), ([to, to + 1.6], [TOP, -0.15])] {
            let k = if ends[0] < from { kerb(from) } else { kerb(to) };
            self.ribbon(Mat::PAINT, ends, [[-0.4, k]; 2], y, STONE);
        }
        // Two pairs of rails in dark stone. One swings over to the other and back.
        let ease = |t: f64| {
            let t = js::max(0., js::min(1., t));
            t * t * (3. - 2. * t)
        };
        let swing = |u: f64| 1.5 * (ease((u + 40.) / 16.) - ease((u + 8.) / 16.) + ease((u - 18.) / 16.));
        for (base, share) in [(1.0, 0.), (1.9, 0.), (1.0, 1.), (1.9, 1.)] {
            for i in js::range(0., (to - from) / 1.5) {
                let (a, z) = (from + i * 1.5, from + (i + 1.) * 1.5);
                self.strip(Mat::BASE, [[a, base + share * swing(a)], [z, base + share * swing(z)]], 0.05, TOP + 0.012, TRACK);
            }
        }
        // Slanted grey bars between the tracks and the shops.
        for u in js::upto(from + 6., to - 12., 21.) {
            for k in js::range(0., 6.) {
                let u = u + k * 0.75;
                self.strip(Mat::BASE, [[u, -0.1], [u + 4., 0.8]], 0.045, TOP + 0.008, 0x8b8b89);
            }
        }
    }
    /// Dark joint round a pier.
    fn column_ring(&self, u: f64, v: f64, r: f64, y: f64) {
        let ring: Vec<_> = (0..14)
            .map(|i| {
                let t = js::PI * i as f64 / 7.;
                self.at([u + r * js::cos(t), v + r * js::sin(t)])
            })
            .collect();
        for (_, p, q) in sides(&turn(ring)) {
            self.d.wall(p, q, y, y + 0.05, 0x3a3e41, 0.);
        }
    }
}

pub fn hongdae_block(x: f64, z: f64) -> Option<Block> {
    match [x, z] {
        EAST => Some(Block { height: EAST_TOP, draw: Some(east), ..Block::default() }),
        WEST => Some(Block { height: WEST_TOP, draw: Some(west), ..Block::default() }),
        _ => None,
    }
}
