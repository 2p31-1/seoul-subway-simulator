//! Ceilings of single halls on Line 1: a low fold or arc of slats between the
//! columns at Oryu-dong and Gaebong, pressed panels in two colours at Baegun,
//! long bands round a disc of light at Bugae, coloured frames at Uiwang, fields
//! of rings at Geumjeong, coloured panels among white ones at Osan and Seojeong-ri,
//! brown boards at Cheongsan, red and ochre panels between green bars at Dongam, hanging discs at Sungkyunkwan University, slats
//! between lines of light at Tangjeong and a lit frame at Jeongok.
//! Read from photographs. Rises, pitches and the places of the bands are estimates.
use super::nine_ceiling::Room;
use crate::geom::Color;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::platform_finish::{CEILING, CEILING_PITCH};

/// Slats from the columns up to a ridge along the hall.
#[derive(Clone, Copy, Debug)]
pub struct Canopy {
    /// Bent slats instead of two straight slopes.
    arc: bool,
    /// The ends above the flat ceiling, and a band along the feet.
    fascia: u32,
    /// Rows of lamps, as shares of the half width.
    rows: &'static [f64],
    rise: f64,
}
/// Gaebong: 30905, 28900. Oryu-dong: 30902, 35871, 26901.
pub fn canopy(line: &str, id: &str) -> Option<Canopy> {
    match id {
        _ if !line.starts_with("K1") => None,
        "143" => Some(Canopy { arc: true, fascia: 0x3f86c0, rows: &[-0.46, 0.46], rise: 0.95 }),
        "144" => Some(Canopy { arc: false, fascia: 0x6f7c7c, rows: &[-0.72, -0.34, 0.34, 0.72], rise: 1.15 }),
        _ => None,
    }
}
impl Canopy {
    /// Height above the flat ceiling at `x`.
    pub fn over(&self, [l, r]: [f64; 2], x: f64) -> f64 {
        let t = js::min(1., js::abs(x - (l + r) / 2.) / ((r - l) / 2.));
        self.rise * if self.arc { 1. - t * t } else { 1. - t }
    }
    /// How far the slats go on over the gates and behind them.
    pub fn from(&self, a: f64, gate: f64) -> f64 {
        js::max(a + 0.6, gate - 7.)
    }
    pub fn draw(&self, b: &Batch, [u, v]: [f64; 2], span: [f64; 2], top: f64, color: Color, lum: f64) {
        const SLAT: f64 = 0.3;
        const LAMP: f64 = 1.25;
        let [l, r] = span;
        let n = if self.arc { 12. } else { 2. };
        let at = |x: f64| top + self.over(span, x);
        let xs: Vec<f64> = js::range_to(0., n).map(|i| l + (r - l) * i / n).collect();
        let bright = move |_: f64, _: f64, _: f64| lum;
        for w in xs.windows(2) {
            b.sweep_with(CEILING, u, v, &[P(w[0], at(w[0])), P(w[1], at(w[1]))], color, CEILING_PITCH, 1.5, Sweep { lum: Some(&bright), ..Sweep::default() });
        }
        // Dark joints between the slats, which climb to the ridge.
        let line: Vec<_> = xs.iter().map(|&x| P(x, at(x) - 0.015)).collect();
        for d in js::upto(u + SLAT, v - 0.1, SLAT) {
            b.sweep(Mat::BASE, d - 0.01, d + 0.01, &line, 0x5d6463, 1., 3.2);
        }
        for d in [u, v] {
            for w in xs.windows(2) {
                b.quad(Mat::PAINT, b.coord(d, w[0], top - 0.02), b.coord(d, w[1], top - 0.02), b.coord(d, w[1], at(w[1])), b.coord(d, w[0], at(w[0])), self.fascia, 1.);
            }
        }
        for [p, q] in [[l - 0.3, l], [r, r + 0.3]] {
            b.sweep(Mat::PAINT, u, v, &[P(p, top - 0.02), P(q, top - 0.02)], self.fascia, 1., 3.2);
        }
        let channel = |x: f64, w: f64, c: u32| {
            let h = js::min(at(x - w), at(x + w));
            b.sweep(Mat::PAINT, u + 0.05, v - 0.05, &[P(x - w, h), P(x - w, h - 0.05), P(x + w, h - 0.05), P(x + w, h)], c, 1., 3.2);
            h
        };
        let mid = (l + r) / 2.;
        channel(mid, 0.12, 0xa9adab);
        for share in self.rows {
            let x = mid + share * (r - l) / 2.;
            let h = channel(x, 0.15, 0xc6c9c8);
            for d in js::upto(u + 1.2, v - 1., LAMP * 1.8) {
                b.box_(Mat::LAMP, d, x, h - 0.06, 0.22, 0.03, LAMP, 0xe8f0ff);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deck {
    /// Baegun: 30873, 34606.
    Pressed,
    /// Bugae: 30884.
    Bands,
    /// Uiwang: 38204, 31885, 29873.
    Frames,
    /// Geumjeong: 32090.
    Rings,
    /// Osan: 31588, 29657.
    Motley,
    /// Seojeong-ri: 31577, 29651.
    Clay,
    /// Cheongsan: 31249.
    Boards,
    /// Sungkyunkwan University: 29870.
    Discs,
    /// Tangjeong: 31543, 29634.
    Slats,
    /// Jeongok: 29404, 31245.
    Cove,
    /// Dongam: 33134, 30868, 35798, 29169.
    Quilt,
}
/// Side of a panel, plain or pressed.
pub const PANEL: f64 = 0.6;
pub fn deck(line: &str, id: &str) -> Option<Deck> {
    match id {
        _ if !line.starts_with("K1") => None,
        "153" => Some(Deck::Pressed),
        "151" => Some(Deck::Bands),
        "P152" => Some(Deck::Frames),
        "P149" => Some(Deck::Rings),
        "P160" => Some(Deck::Motley),
        "P163" => Some(Deck::Clay),
        "100-1" => Some(Deck::Boards),
        "P153" => Some(Deck::Discs),
        "P173" => Some(Deck::Slats),
        "100-2" => Some(Deck::Cove),
        "154" if !crate::material::WEB_LOOK => Some(Deck::Quilt),
        _ => None,
    }
}
/// Radius of the disc of light at Bugae and how far before the gates it lies.
const DISC: [f64; 2] = [1.5, 5.];
fn disc(&Room { left, right, z, gate, .. }: &Room) -> [f64; 2] {
    [js::min(gate + DISC[1], z - 3.), (left + right) / 2.]
}
/// The ordinary lamps keep clear of the disc, and leave the slats alone.
pub fn dark(deck: Deck, room: &Room) -> impl Fn(f64, f64) -> bool + use<> {
    let [d0, x0] = disc(room);
    move |d, x| deck == Deck::Slats || deck == Deck::Bands && js::hypot(&[d - d0, x - x0]) < DISC[0] + 0.6
}
type Lay<'a> = &'a dyn Fn([f64; 2], [f64; 2], u32, bool);
/// Rows of panels along the hall. `kind` tells the colour of the panel at a
/// place across and along, and whether it is pressed.
fn cells(&Room { left, right, a, z, .. }: &Room, lay: Lay, kind: &dyn Fn(f64, f64) -> (u32, bool)) {
    // A sliver at the end goes to the panel before it.
    let count = |long: f64| js::max(1., js::ceil(long / PANEL - 0.05));
    let (n, m) = (count(right - left), count(z - a));
    for i in js::range(0., n) {
        let side = [left + i * PANEL, if i == n - 1. { right } else { left + (i + 1.) * PANEL }];
        let mut from = 0.;
        for j in js::range_to(1., m) {
            if j == m || kind(i, j) != kind(i, from) {
                let (color, pressed) = kind(i, from);
                lay([a + from * PANEL, if j == m { z } else { a + j * PANEL }], side, color, pressed);
                from = j;
            }
        }
    }
}
/// `lay` draws one flat field between two places along the hall and two to the
/// side, in a colour, of plain panels or, with `true`, of pressed ones.
pub fn fields(kind: Deck, room: &Room, lay: Lay) {
    let &Room { left, right, a, z, .. } = room;
    match kind {
        Deck::Pressed => {
            const BLUE: u32 = 0x7f9fb0;
            const CREAM: u32 = 0xcfcab4;
            // Whole rows of blue between fields where every other pair is blue.
            let blue = |i: f64, j: f64| i % 6. == 5. || i % 6. < 2. && js::floor(j / 2.) % 2. == 0.;
            cells(room, lay, &|i, j| (if blue(i, j) { BLUE } else { CREAM }, true));
        }
        Deck::Rings => cells(room, lay, &|i, _| (0xdcd8cc, i % 9. >= 5.)),
        Deck::Motley => {
            // Long teal panels and broader pink ones, scattered.
            let odd = |i: f64, j: f64, n: f64| (i * 7. + j * 11. + js::floor(i / 3.) * 5.) % n;
            cells(room, lay, &|i, j| {
                let (p, q) = (js::floor(i / 2.), js::floor(j / 4.));
                if i % 2. == 0. && odd(p, js::floor(j / 6.), 6.) == 1. {
                    (0x4f9aa8, false)
                } else if odd(p, q, 9.) == 4. {
                    (0xc48fa4, false)
                } else {
                    (0xdedcd4, false)
                }
            });
        }
        Deck::Clay => cells(room, lay, &|i, j| (if i % 8. < 2. && (j + js::floor(i / 8.) * 4.) % 8. < 2. { 0xb56a48 } else { 0xdad6cb }, true)),
        Deck::Boards => cells(room, lay, &|i, _| (if i % 14. < 11. { 0xaa8a70 } else { 0xe2e2de }, false)),
        Deck::Quilt => {
            // Green bars both ways, red and ochre panels in twos between them. How many
            // panels lie between two bars is an estimate.
            const EVERY: f64 = 5.;
            cells(room, lay, &|i, j| {
                let (p, q) = (i % EVERY, j % EVERY);
                if p == EVERY - 1. || q == EVERY - 1. {
                    (0x3f9a6e, false)
                } else {
                    let turn = js::floor(i / EVERY) + js::floor(j / EVERY);
                    (if (js::floor(p / 2.) + js::floor(q / 2.) + turn) % 2. == 0. { 0xc4523c } else { 0xd3a35e }, true)
                }
            });
        }
        Deck::Discs | Deck::Cove => lay([a, z], [left, right], 0xeeeeea, false),
        Deck::Slats => lay([a, z], [left, right], 0x141516, false),
        Deck::Bands => lay([a, z], [left, right], 0x93bcb7, false),
        Deck::Frames => {
            const WHITE: u32 = 0xd9dad6;
            const BLUE: u32 = 0x5a82b4;
            const SALMON: u32 = 0xd59c86;
            // Fields of white panels inside a salmon frame inside a blue one,
            // with a margin of white. Widths in panels of 0.6 m.
            let ring = |[u, v]: [f64; 2], [l, r]: [f64; 2], c: u32| {
                lay([u, u + PANEL], [l, r], c, false);
                lay([v - PANEL, v], [l, r], c, false);
                lay([u + PANEL, v - PANEL], [l, l + PANEL], c, false);
                lay([u + PANEL, v - PANEL], [r - PANEL, r], c, false);
            };
            let bays = js::max(1., js::round((z - a) / 12.));
            for i in js::range(0., bays) {
                let end = |k: f64| if k == bays { z } else { a + js::round((z - a) * k / bays / PANEL) * PANEL };
                let (mut d, mut x) = ([end(i), end(i + 1.)], [left, right]);
                for c in [WHITE, BLUE, SALMON] {
                    if d[1] - d[0] < PANEL * 4. || x[1] - x[0] < PANEL * 4. {
                        break;
                    }
                    ring(d, x, c);
                    d = [d[0] + PANEL, d[1] - PANEL];
                    x = [x[0] + PANEL, x[1] - PANEL];
                }
                lay(d, x, WHITE, false);
            }
        }
    }
}
/// What hangs below the panels.
pub fn below(b: &Batch, kind: Deck, room: &Room) {
    match kind {
        Deck::Bands => bands(b, room),
        Deck::Discs => discs(b, room),
        Deck::Slats => slats(b, room),
        Deck::Cove => cove(b, room),
        _ => {}
    }
}
/// Pale slats along the hall over a dark void. Every twelfth is a line of light.
fn slats(b: &Batch, &Room { left, right, a, z, top, .. }: &Room) {
    const STEP: f64 = 0.16;
    let n = js::floor((right - left) / STEP);
    for i in js::range(0., n) {
        let x = left + (i + 0.5) * (right - left) / n;
        let (key, w, color) = if i % 12. == 6. { (Mat::LAMP, 0.045, 0xf4f6ff) } else { (Mat::PAINT, 0.03, 0xdcdad4) };
        b.sweep(key, a + 0.05, z - 0.05, &[P(x - w, top - 0.03), P(x - w, top - 0.1), P(x + w, top - 0.1), P(x + w, top - 0.03)], color, 1., 3.2);
    }
}
/// A shallow frame well inside the walls that shines on the ceiling round it.
fn cove(b: &Batch, &Room { left, right, a, z, top, .. }: &Room) {
    const IN: f64 = 2.;
    let ([u, v], [l, r]) = ([a + IN, z - IN], [left + IN, right - IN]);
    if v - u < 3. || r - l < 3. {
        return;
    }
    for (key, out, low, high, color) in [(Mat::PAINT, 0., 0.13, 0.1, 0xecece8), (Mat::LAMP, 0.02, 0.09, 0.05, 0xf4f6ff)] {
        let (wide, deep, h) = (0.3 - out * 2., low - high, top - (low + high) / 2.);
        for d in [u, v] {
            b.box_(key, d, (l + r) / 2., h, r - l + wide, deep, wide, color);
        }
        for x in [l, r] {
            b.sweep(key, u + wide / 2., v - wide / 2., &[P(x - wide / 2., h + deep / 2.), P(x - wide / 2., h - deep / 2.), P(x + wide / 2., h - deep / 2.), P(x + wide / 2., h + deep / 2.)], color, 1., 3.2);
        }
    }
}
/// White discs of two sizes on short rods, clear of the boards at the gates.
fn discs(b: &Batch, &Room { left, right, a, z, gate, top, .. }: &Room) {
    const STEP: f64 = 3.1;
    for (j, d) in js::upto(a + 1.8, z - 1.6, STEP).enumerate() {
        if js::abs(d - gate) < 3.2 {
            continue;
        }
        for (i, x) in js::upto(left + 1.6 + (j % 2) as f64 * STEP / 2., right - 1.4, STEP).enumerate() {
            let r = if (i + j) % 3 == 0 { 0.85 } else { 1.2 };
            let drop = if (i * 2 + j) % 3 == 1 { 0.3 } else { 0.2 };
            b.pole(Mat::PAINT, d, x, top - drop, r, 0.09, 0xf0f0ec);
            b.pole(Mat::STEEL, d, x, top - drop / 2., 0.02, drop, 0xc3c8c9);
        }
    }
}
/// Long bands of another colour below the panels, and the disc they stop at.
fn bands(b: &Batch, room: &Room) {
    const BAND: u32 = 0xe3b39a;
    const HALF: f64 = 0.17;
    const APART: f64 = 2.4;
    let &Room { left, right, a, z, top, .. } = room;
    let [d0, x0] = disc(room);
    let far = DISC[0] + 0.35;
    let strip = |u: f64, v: f64, x: f64| {
        if v > u {
            b.sweep(Mat::PAINT, u, v, &[P(x - HALF, top - 0.015), P(x + HALF, top - 0.015)], BAND, 1., 3.2);
        }
    };
    for x in js::upto(x0 - js::floor((x0 - left - 0.6) / APART) * APART, right - 0.5, APART) {
        if js::abs(x - x0) < far {
            strip(a + 0.4, d0 - far, x);
            strip(d0 + far, z - 0.4, x);
        } else {
            strip(a + 0.4, z - 0.4, x);
        }
    }
    b.pole(Mat::PAINT, d0, x0, top - 0.02, DISC[0] + 0.12, 0.04, 0xe9e9e6);
    b.pole(Mat::LAMP, d0, x0, top - 0.05, DISC[0], 0.03, 0xf4f6ff);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slats_meet_the_flat_ceiling_at_the_columns() {
        for id in ["143", "144"] {
            let c = canopy("K1", id).unwrap();
            assert_eq!([c.over([-4., 6.], -4.), c.over([-4., 6.], 6.)], [0., 0.]);
            assert_eq!(c.over([-4., 6.], 1.), c.rise);
        }
        assert!(canopy("K2", "143").is_none() && deck("K2", "151").is_none());
    }
    /// No hole and no field twice, whatever the size of the hall.
    #[test]
    fn fields_cover_the_ceiling_once() {
        for kind in [Deck::Pressed, Deck::Bands, Deck::Frames, Deck::Rings, Deck::Motley, Deck::Clay, Deck::Boards, Deck::Discs, Deck::Slats, Deck::Cove, Deck::Quilt] {
            for [w, long] in [[14.2, 31.3], [23.9, 47.], [9., 8.2]] {
                let room = Room { left: -3., right: w - 3., a: 100., z: 100. + long, gate: 112., y: 0., top: 3., lane: 2. };
                let area = std::cell::Cell::new(0.);
                let lay = |[u, v]: [f64; 2], [l, r]: [f64; 2], _: u32, _: bool| {
                    assert!(v > u && r > l && u >= room.a - 1e-9 && v <= room.z + 1e-9 && l >= room.left - 1e-9 && r <= room.right + 1e-9);
                    area.set(area.get() + (v - u) * (r - l));
                };
                fields(kind, &room, &lay);
                assert!(js::abs(area.get() - w * long) < 1e-6, "{kind:?} {w} {long}");
            }
        }
    }
}
