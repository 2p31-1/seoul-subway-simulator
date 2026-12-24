//! Canopies of the exits opened since 2021 on Line 7 west of Bupyeong-gu
//! Office and on the Byeollae extension of Line 8. Every station has its own.
//! The numbers are those of the photographs in the study of both lines, the
//! sizes are estimates from them.
use super::exit_form::{Site, TINTED};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, PartialEq)]
pub enum Lean {
    /// Dark metal folded over square piers, with struts in a V behind them
    /// (Sangok 29895, 44414, 44420, Seongnam 43533, 43538, 43541).
    Fold,
    /// Zinc roof with round shoulders on pale struts that lean out (141, 29288).
    Crest,
    /// White roof that widens towards the street, on dark piers (29285, 18672).
    Flare,
    /// Glass on a grid of pale beams, open on one side (24678, 47069).
    Net,
    /// Blue glass in a deep pale frame (18685, 29297).
    Lake,
    /// Level roof on stone-coloured piers, a dark strip in its rim (18689, 29300).
    Park,
}
pub fn lean(e: &Entrance) -> Option<Lean> {
    Some(match (e.station, e.exit) {
        ("산곡", _) => Lean::Fold,
        // The other two are the arches of Incheon Line 2.
        ("석남", "2" | "3" | "4" | "5" | "6" | "7") => Lean::Fold,
        ("동구릉", _) => Lean::Crest,
        ("다산", _) => Lean::Flare,
        ("별내", "4") => Lean::Net,
        ("장자호수공원", _) => Lean::Lake,
        ("암사역사공원", _) => Lean::Park,
        _ => return None,
    })
}
impl Lean {
    /// Height, position, width and height of the board that hangs in the mouth.
    pub fn board(self, e: &Entrance) -> Option<[f64; 4]> {
        let front = -e.length / 2.;
        match self {
            Lean::Net | Lean::Lake => Some([2.5, front + 0.7, js::min(e.width * 0.8, 2.8), 0.27]),
            Lean::Park => Some([2.44, front - 0.55, 0.42, 0.5]),
            _ => None,
        }
    }
}

/// One rib of a roof: position, height of the soffit and half its width.
type Rib = [f64; 3];
/// Height of the soffit at `v`.
fn soffit(ribs: &[Rib], v: f64) -> f64 {
    for p in ribs.windows(2) {
        if v <= p[1][0] {
            let k = js::max(0., (v - p[0][0]) / (p[1][0] - p[0][0]));
            return p[0][1] + (p[1][1] - p[0][1]) * k;
        }
    }
    ribs[ribs.len() - 1][1]
}
struct Skin {
    mat: Mat,
    rim: u32,
    under: u32,
    /// Depth of the rim at the street and at the far end.
    deep: [f64; 2],
    /// Round shoulders above the rim.
    crown: f64,
}
/// A solid roof along its ribs.
fn sheet(b: &Batch, s: &Site, ribs: &[Rib], skin: &Skin) {
    let point = s.point;
    let (from, to) = (ribs[0][0], ribs[ribs.len() - 1][0]);
    let deep = |v: f64| skin.deep[0] + (skin.deep[1] - skin.deep[0]) * (v - from) / (to - from);
    let Skin { mat, rim, under, crown, .. } = *skin;
    let inset = crown * 1.5;
    // Outline of one rib from the soffit up over the shoulder.
    let half = |r: &Rib, side: f64| {
        let [v, h, u] = *r;
        let top = h + deep(v);
        [
            point(side * u, h, v),
            point(side * u, top, v),
            point(side * (u - inset * 0.3), top + crown * 0.7, v),
            point(side * (u - inset), top + crown, v),
        ]
    };
    for p in ribs.windows(2) {
        let [a, z] = [half(&p[0], -1.), half(&p[1], -1.)];
        let [c, d] = [half(&p[0], 1.), half(&p[1], 1.)];
        b.quad(Mat::BASE, a[0], c[0], d[0], z[0], under, 1.2);
        b.quad(mat, a[3], c[3], d[3], z[3], rim, 1.2);
        for (near, far) in [(a, z), (c, d)] {
            for i in 0..if crown > 0. { 3 } else { 1 } {
                b.quad(mat, near[i], far[i], far[i + 1], near[i + 1], rim, 1.2);
            }
        }
    }
    for r in [&ribs[0], &ribs[ribs.len() - 1]] {
        let [a, c] = [half(r, -1.), half(r, 1.)];
        for i in 0..if crown > 0. { 3 } else { 1 } {
            b.quad(mat, a[i], c[i], c[i + 1], a[i + 1], rim, 1.2);
        }
    }
}
/// Tall panes from the low wall up to the roof.
fn glazing(b: &Batch, s: &Site, u: f64, [from, to]: [f64; 2], top: &dyn Fn(f64) -> f64, tone: u32, post: u32) {
    let n = js::max(1., js::round((to - from) / 1.15));
    let step = (to - from) / n;
    let at = |v: f64, h: f64| (s.point)(u, h, v);
    for i in js::range_to(0., n) {
        let v = from + i * step;
        let h = js::max(1.06, top(v));
        if h > 1.15 {
            (s.block)(Mat::PAINT, u, (1.03 + h) / 2., v, 0.06, h - 1.03, 0.08, post);
        }
        if i < n {
            b.quad(TINTED, at(v, 1.05), at(v + step, 1.05), at(v + step, js::max(1.06, top(v + step))), at(v, h), tone, 1.);
        }
    }
}
/// Square lamps let into a soffit.
fn lamps(b: &Batch, s: &Site, ribs: &[Rib], u: f64, rows: &[f64], [wide, long]: [f64; 2]) {
    for &v in rows {
        for q in [-u, u] {
            let at = |u: f64, v: f64| (s.point)(u, soffit(ribs, v) - 0.012, v);
            let [a, z] = [v - long / 2., v + long / 2.];
            b.quad(Mat::LAMP, at(q - wide / 2., a), at(q + wide / 2., a), at(q + wide / 2., z), at(q - wide / 2., z), 0xf6f5ec, 1.);
        }
    }
}
/// Granite cheeks that go down with the steps on both sides, with a rail of
/// bent stainless tube on them.
fn cheeks(b: &Batch, e: &Entrance, s: &Site, railed: bool) {
    let front = -e.length / 2.;
    let [left, right, ahead, _] = e.apron;
    let reach = js::min(ahead - 0.5, 1.9);
    if reach < 0.6 {
        return;
    }
    for (side, room) in [(-1., left), (1., right)] {
        if room < 0.5 {
            continue;
        }
        let u = side * (e.width / 2. + 0.12);
        let end = front - reach;
        let ground = |v: f64| js::min(0., (s.ground)(u, v));
        // Top of the wall: level by the piers, then down to the pavement.
        let line = [(front + 0.2, 0.42), (front - 0.45, 0.42), (end, ground(end) + 0.4)];
        let at = |q: f64, h: f64, v: f64| (s.point)(u + q, h, v);
        let (q, stone) = (0.17, 0xb5b2ab);
        for p in line.windows(2) {
            let ((v0, h0), (v1, h1)) = (p[0], p[1]);
            let (g0, g1) = (ground(v0) - 0.3, ground(v1) - 0.3);
            b.quad(Mat::BASE, at(-q, h0, v0), at(q, h0, v0), at(q, h1, v1), at(-q, h1, v1), 0xc8c5be, 1.2);
            for q in [-q, q] {
                b.quad(Mat::BASE, at(q, g0, v0), at(q, g1, v1), at(q, h1, v1), at(q, h0, v0), stone, 1.2);
            }
        }
        let (v, h) = line[2];
        b.quad(Mat::BASE, at(-q, ground(v) - 0.3, v), at(q, ground(v) - 0.3, v), at(q, h, v), at(-q, h, v), stone, 1.2);
        if !railed {
            continue;
        }
        let steel = 0xb9bcbc;
        let end = (line[2].0 + 0.12, line[2].1);
        let run = [line[1], end];
        for lift in [0.42, 0.78] {
            b.rod(Mat::STEEL, at(0., 0.42 + lift, front + 0.1), at(0., 0.42 + lift, line[1].0), 0.022, steel, 0.);
            b.rod(Mat::STEEL, at(0., run[0].1 + lift, run[0].0), at(0., run[1].1 + lift, run[1].0), 0.022, steel, 0.);
        }
        for (v, h) in [(front + 0.1, 0.42), run[0], ((run[0].0 + end.0) / 2., (run[0].1 + end.1) / 2.), end] {
            b.rod(Mat::STEEL, at(0., h, v), at(0., h + 0.78, v), 0.022, steel, 0.);
        }
    }
}

pub fn lean_roof(b: &Batch, e: &Entrance, s: &Site, kind: Lean) {
    let (w, l) = (e.width, e.length);
    let (point, block) = (s.point, s.block);
    let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
    let out = |most: f64| js::min(most, e.apron[2] + 0.3);
    let side = |most: f64| w / 2. + js::min_of([most, e.apron[0], e.apron[1]]);
    match kind {
        Lean::Fold => {
            let ribs = [
                [front - out(1.35), 3.02, side(0.55)],
                [front + 0.9, 2.78, side(0.2)],
                [front + l * 0.62, 2.45, side(0.12)],
                [back + 0.05, 1.06, side(0.1)],
            ];
            sheet(b, s, &ribs, &Skin { mat: Mat::PAINT, rim: 0x85898e, under: 0x74787d, deep: [0.46, 0.24], crown: 0. });
            let top = |v: f64| soffit(&ribs, v);
            for q in [-1., 1.] {
                block(Mat::PAINT, q * (w / 2. - 0.2), 1.4, front + 0.42, 0.36, 2.8, 0.52, 0x7f8388);
                glazing(b, s, q * edge, [front + 0.75, back - 0.05], &top, 0x9fc0bb, 0x6f7378);
                let foot = point(q * (edge - 0.12), 0.95, front + 2.35);
                for v in [front + 1.15, front + 3.7] {
                    b.rod(Mat::PAINT, foot, point(q * (edge - 0.12), top(v), v), 0.1, 0x63676c, 0.2);
                }
            }
            cheeks(b, e, s, true);
        }
        Lean::Crest => {
            let ribs = [[front - out(1.5), 3.3, side(0.2)], [front + 0.4, 2.95, side(0.16)], [back + 0.05, 1.45, side(0.1)]];
            sheet(b, s, &ribs, &Skin { mat: Mat::PAINT, rim: 0x8c989a, under: 0xdedfd9, deep: [0.24, 0.14], crown: 0.2 });
            let top = |v: f64| soffit(&ribs, v);
            // Joints of the panels.
            for i in 1..7 {
                let v = front - 1. + f64::from(i) * 1.15;
                let at = |u: f64, v: f64| point(u, top(v) - 0.006, v);
                b.quad(Mat::PAINT, at(-w / 2., v), at(w / 2., v), at(w / 2., v + 0.02), at(-w / 2., v + 0.02), 0xa4a6a2, 1.);
            }
            lamps(b, s, &ribs, w * 0.2, &[front - 0.35, front + 1.9, front + 4.2], [0.42, 0.42]);
            for q in [-1., 1.] {
                glazing(b, s, q * edge, [front + 0.7, back - 0.05], &top, 0x86b8b4, 0xd9dad6);
                for v in [front + 0.35, front + 0.8] {
                    let head = js::max(ribs[0][0] + 0.25, v - 1.15);
                    b.rod(Mat::PAINT, point(q * edge, 0.35, v), point(q * (w / 2. + 0.02), top(head), head), 0.085, 0xe4e4df, 0.13);
                }
            }
            cheeks(b, e, s, false);
        }
        Lean::Flare => {
            let ribs = [
                [front - out(1.6), 3.45, side(0.75)],
                [front + 0.8, 2.95, side(0.25)],
                [back - 1.4, 2.35, side(0.1)],
                [back + 0.05, 1.04, side(0.08)],
            ];
            sheet(b, s, &ribs, &Skin { mat: Mat::PAINT, rim: 0xeceeec, under: 0xe6e8e6, deep: [0.17, 0.24], crown: 0. });
            let top = |v: f64| soffit(&ribs, v);
            lamps(b, s, &ribs, w * 0.27, &[front - 0.3, front + 2.3], [0.1, 1.3]);
            for q in [-1., 1.] {
                block(Mat::PAINT, q * (w / 2. - 0.16), 1.48, front + 0.5, 0.34, 2.96, 0.62, 0x35363b);
                let v = front + l * 0.5;
                block(Mat::PAINT, q * (edge - 0.1), top(v) / 2., v, 0.16, top(v), 0.16, 0x3a3b40);
                glazing(b, s, q * edge, [front + 0.85, back - 0.05], &top, 0x4f9d90, 0x7ba7a0);
            }
            cheeks(b, e, s, false);
        }
        Lean::Net | Lean::Lake => {
            let lake = kind == Lean::Lake;
            let (frame, pane) = if lake { (0xdad7cf, 0x4a9fd0) } else { (0xd3d7d7, 0xa9d3cb) };
            let ribs = [
                [front - out(if lake { 1.1 } else { 0.7 }), if lake { 3.0 } else { 3.25 }, side(0.2)],
                [front + l * 0.5, 2.72, side(0.14)],
                [back + 0.05, 1.05, side(0.1)],
            ];
            let top = |v: f64| soffit(&ribs, v);
            let (v0, v1) = (ribs[0][0], ribs[2][0]);
            let (deep, beam) = if lake { (0.42, 0.5) } else { (0.16, 0.14) };
            let u = w / 2. + 0.05;
            for p in ribs.windows(2) {
                let at = |u: f64, r: &Rib| point(u, r[1] + 0.1, r[0]);
                b.quad(TINTED, at(-u, &p[0]), at(u, &p[0]), at(u, &p[1]), at(-u, &p[1]), pane, 1.);
                // Bands along both sides, and the purlins between them.
                for q in [-1., 1.] {
                    let [a, z] = [q * (u + 0.06), q * (u + 0.06 - beam * 0.55)];
                    let [near, far] = [&p[0], &p[1]].map(|r| {
                        [point(a, r[1], r[0]), point(a, r[1] + deep, r[0]), point(z, r[1] + deep, r[0]), point(z, r[1], r[0])]
                    });
                    for i in 0..4 {
                        let j = (i + 1) % 4;
                        b.quad(Mat::PAINT, near[i], far[i], far[j], near[j], frame, 1.2);
                    }
                    let k = q * w * 0.18;
                    b.rod(Mat::PAINT, point(k, p[0][1] + 0.04, p[0][0]), point(k, p[1][1] + 0.04, p[1][0]), 0.045, frame, 0.);
                }
            }
            block(Mat::PAINT, 0., ribs[0][1] + deep / 2., v0 + beam / 2., 2. * u + 0.12, deep, beam, frame);
            let n = js::round((v1 - v0) / 0.85);
            for i in js::range(1., n) {
                let v = v0 + (v1 - v0) * i / n;
                b.rod(Mat::PAINT, point(-u, top(v) + 0.05, v), point(u, top(v) + 0.05, v), 0.04, frame, 0.);
            }
            lamps(b, s, &ribs, w * 0.34, &[front + 0.6, front + 2.6], [0.07, 1.2]);
            for q in [-1., 1.] {
                // Byeollae keeps the side to the square open above the rail.
                if lake || q < 0. {
                    glazing(b, s, q * edge, [front + 0.2, back - 0.05], &top, if lake { 0xa5c9d2 } else { 0x9fcac2 }, frame);
                }
                for v in [front + 0.2, front + l * 0.3, front + l * 0.58] {
                    let foot = if v < front + 0.5 { 0. } else { 1.03 };
                    b.rod(Mat::PAINT, point(q * (edge - 0.08), foot, v), point(q * (edge - 0.08), top(v) + 0.02, v), 0.075, 0xc2c6c6, 0.);
                }
            }
            for q in [-0.32, 0.32] {
                let v = front + 0.7;
                b.rod(Mat::STEEL, point(q * w, 2.6, v), point(q * w, top(v) + 0.04, v), 0.014, 0x55595a, 0.);
            }
            cheeks(b, e, s, lake);
        }
        Lean::Park => {
            let ribs = [
                [front - out(1.7), 2.86, side(0.3)],
                [front + 0.9, 2.78, side(0.26)],
                [back - 1.6, 2.5, side(0.14)],
                [back + 0.05, 1.05, side(0.1)],
            ];
            sheet(b, s, &ribs, &Skin { mat: Mat::PAINT, rim: 0xb9b4ab, under: 0xb3aea6, deep: [0.44, 0.26], crown: 0. });
            let top = |v: f64| soffit(&ribs, v);
            block(Mat::PAINT, 0., 3.08, ribs[0][0] - 0.01, w * 0.94, 0.2, 0.04, 0x33363a);
            lamps(b, s, &ribs, w * 0.3, &[front - 0.4, front + 2.4], [0.09, 1.2]);
            for q in [-1., 1.] {
                block(Mat::PAINT, q * (w / 2. - 0.15), 1.4, front + 0.4, 0.42, 2.8, 0.5, 0xb4afa6);
                glazing(b, s, q * edge, [front + 0.7, back - 0.05], &top, 0x8fb5ae, 0x5d6163);
                b.rod(Mat::STEEL, point(q * 0.08, 2.68, front - 0.5), point(q * 0.08, 2.84, front - 0.5), 0.012, 0x55595a, 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::soffit;

    #[test]
    fn soffit_follows_the_ribs() {
        let ribs = [[-2., 3., 1.], [0., 2., 1.], [4., 1., 1.]];
        for (v, h) in [(-3., 3.), (-2., 3.), (-1., 2.5), (0., 2.), (2., 1.5), (9., 1.)] {
            assert!((soffit(&ribs, v) - h).abs() < 1e-9, "{v}");
        }
    }
}
