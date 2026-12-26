//! What sets the four airport railway stations in the city apart: Seoul
//! Station, Gongdeok, Hongik Univ. and Digital Media City. The common finish is
//! in arex_underground.rs, the shafts and stone strips of the halls in
//! own_halls.rs. Colours and kinds of things are read off the photographs named
//! at each piece. Where a piece stands and how large it is are estimates, and
//! the pictures on the walls are our own.
use super::hall_fittings::{platform_fittings, print};
use super::line2_halls::{Upper, striped};
use super::own_halls::Post;
use super::platform_form::{Vents, air_outlet};
use crate::canvas::{Align, Baseline, Font, css};
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, RISER};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::open_station::Apron;

/// The inside of a platform hall as fitout.rs builds it.
pub struct Deck<'a> {
    /// Foot, direction and length of every flight.
    pub flights: &'a [[f64; 3]],
    pub ends: [f64; 2],
    pub floor: f64,
    pub roof: f64,
}
impl Deck<'_> {
    fn in_well(&self, d: f64, margin: f64) -> bool {
        self.flights.iter().any(|&[q, e, l]| (d - q) * e > -margin && (d - q) * e < l + margin)
    }
    /// The same places as `marks` in fitout.rs.
    fn marks(&self, mid: f64, pitch: f64, offset: f64) -> Vec<f64> {
        let [a, z] = self.ends;
        js::upto(mid + offset + js::ceil((a + 0.4 - mid - offset) / pitch) * pitch, z - 0.4, pitch).collect()
    }
    fn holds(&self, d: f64, half: f64) -> bool {
        d - half > self.ends[0] + 0.4 && d + half < self.ends[1] - 0.4
    }
}

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ke"
}

/// A flat picture. `at` turns metres along it, up it and off it into the world.
/// Both sides are drawn, as the reader may come from either.
struct Sheet<'a> {
    b: &'a Batch,
    at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    key: Mat,
    light: f64,
}
impl Sheet<'_> {
    fn quad(&self, p: [[f64; 2]; 4], out: f64, color: u32) {
        let [q, r, s, t] = p.map(|[u, h]| (self.at)(u, h, out));
        let tone = tint(color, self.light);
        self.b.quad(self.key, q, r, s, t, tone, 1.);
        self.b.quad(self.key, t, s, r, q, tone, 1.);
    }
    fn rect(&self, [l, r]: [f64; 2], [low, high]: [f64; 2], out: f64, color: u32) {
        self.quad([[l, low], [r, low], [r, high], [l, high]], out, color);
    }
    /// A bar that tapers from the width `w0` to `w1`.
    fn limb(&self, p: [f64; 2], q: [f64; 2], [w0, w1]: [f64; 2], out: f64, color: u32) {
        let (u, h) = (q[0] - p[0], q[1] - p[1]);
        let l = u.hypot(h);
        let n = [-h / l, u / l];
        let e = |o: [f64; 2], w: f64| [o[0] + n[0] * w / 2., o[1] + n[1] * w / 2.];
        self.quad([e(p, w0), e(p, -w0), e(q, -w1), e(q, w1)], out, color);
    }
    fn disc(&self, [u, h]: [f64; 2], r: f64, out: f64, color: u32) {
        // Opposite pairs of the rim close the round.
        for i in js::range(0., 6.) {
            let at = |k: f64, s: f64| [u + js::cos(k * PI / 6.) * r, h + s * js::sin(k * PI / 6.) * r];
            self.quad([at(i, 1.), at(i + 1., 1.), at(i + 1., -1.), at(i, -1.)], out, color);
        }
    }
}

pub fn platform(b: &Batch, st: &Platform, deck: &Deck, aprons: &[Apron]) {
    let id = &*st.stop.code;
    if !ours(b) || !matches!(id, "A01" | "A02" | "A03" | "A04") {
        return;
    }
    let &Deck { ends, floor, .. } = deck;
    for &Apron { left, right, fence } in aprons {
        let width = right - left;
        // Green plates in the floor beside the pads at the doors (24980, 26714,
        // 19371, 25801, 525).
        let lit = |x: f64| platform_fittings(b, ends, x, floor, None, None, &|_| true);
        if fence == 0. {
            lit(left + 1.45);
            lit(right - 1.45);
            island(b, st, id, deck, [left, right]);
            continue;
        }
        let edge = if fence > 0. { left } else { right };
        lit(edge + fence * 1.45);
        // The wall at the back of the platform for the airport or for Seoul.
        let airport = if fence < 0. { b.course.dir > 0. } else { b.course.dir < 0. };
        aisle(b, st, id, deck, &|u| edge + fence * u, fence, width, airport);
    }
}
fn island(b: &Batch, st: &Platform, id: &str, deck: &Deck, [left, right]: [f64; 2]) {
    let (mid, f, centre) = (st.d, deck.floor, (left + right) / 2.);
    // Louvres between the crosswise lamps (24980, 26714, 24642).
    let (u, pitch) = if id == "A01" { (2.7, 14.4) } else { (2.2, 13.5) };
    for d in deck.marks(mid, pitch, 0.) {
        if !deck.in_well(d, 0.6) {
            for x in [left + u, right - u] {
                air_outlet(b, Vents::Square, d, x, deck.roof);
            }
        }
    }
    // Radius and pitch of the columns in arex_underground.rs. Stone seats stand
    // at every second one, starting with the first.
    match id {
        "A01" => {
            let (r, pitch) = (1.12, 8.4);
            for (i, c) in deck.marks(mid, pitch, pitch / 2.).into_iter().enumerate() {
                let d = c + r + 0.42;
                if i % 2 > 0 && js::abs(c - mid) < 36. && !deck.in_well(c, r + 0.5) && !deck.in_well(d, 0.9) && deck.holds(d, 0.5) {
                    louvred_case(b, d, centre, f);
                }
            }
        }
        "A04" => {
            // Next to the red machine of fitout.rs.
            let pitch = 9.6;
            let free = |(i, c): &(usize, f64)| i % 2 > 0 && *c > mid - 2. * pitch && !deck.in_well(*c, 4.);
            if let Some((_, c)) = deck.marks(mid, pitch, pitch / 2.).into_iter().enumerate().find(free) {
                let d = c + 3.3;
                if !deck.in_well(d, 1.2) && deck.holds(d, 1.) {
                    map_board(b, d, centre, f);
                }
            }
        }
        _ => {}
    }
}
/// White cabinet with slots, as high as the doors, beside a column (26714).
fn louvred_case(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::PAINT, d, x, f + 1., 0.92, 1.92, 0.5, tint(0xd9dad8, 1.5));
    b.box_(Mat::BASE, d, x, f + 0.03, 0.84, 0.06, 0.44, 0x303236);
    for s in [-1., 1.] {
        for k in js::range(0., 13.) {
            b.box_(Mat::BASE, d, x + s * 0.462, f + 0.3 + k * 0.12, 0.006, 0.022, 0.36, 0x8d9192);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.026, 1.7, 1.2, 0., WHITE, -HALF);
}
/// Lit map on two posts between the columns (24642).
fn map_board(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::PAINT, d, x, f + 1.38, 0.16, 1.84, 1.8, 0x4c5054);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, d + o, x, f + 0.23, 0.1, 0.46, 0.08, 0x8f9496);
        b.box_(Mat::STEEL, d + o, x, f + 0.012, 0.42, 0.024, 0.16, 0x8f9496);
    }
    for s in [-1., 1.] {
        let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, x + s * (0.084 + out), f + h), key: Mat::LIGHT, light: 1. };
        sheet.rect([-0.82, 0.82], [0.54, 2.22], 0., 0xd9dfda);
        for (p, q, w, color) in [
            ([-0.75, 0.9], [0.75, 1.35], 0.09, 0x9fc3d6),
            ([-0.6, 1.95], [-0.1, 0.62], 0.045, 0xe8d9a4),
            ([-0.75, 1.62], [0.75, 1.78], 0.05, 0xe8d9a4),
            ([0.3, 2.1], [0.42, 0.62], 0.04, 0xf3f2ea),
        ] {
            sheet.limb(p, q, [w, w], 0.003, color);
        }
        sheet.rect([-0.5, -0.24], [1.1, 1.36], 0.004, 0xb7d0a0);
        sheet.rect([0.5, 0.74], [1.86, 2.08], 0.004, 0xb7d0a0);
        sheet.disc([0.02, 1.52], 0.05, 0.006, 0xc53a33);
    }
}

#[allow(clippy::too_many_arguments)]
fn aisle(b: &Batch, st: &Platform, id: &str, deck: &Deck, at: &dyn Fn(f64) -> f64, s: f64, width: f64, airport: bool) {
    let (mid, f, roof) = (st.d, deck.floor, deck.roof);
    let wall = at(width);
    // Between the two rows of lamps, and between two lamps along them (19371,
    // 28474, 3072, 4415).
    let (u, pitch) = if id == "A02" { (2.38, 14.4) } else { (2.7, 13.5) };
    for d in deck.marks(mid, pitch, 0.) {
        air_outlet(b, Vents::Square, d, at(u), roof);
    }
    if id == "A02" {
        // The columns of arex_underground.rs stand this far from the doors.
        let (row, r, pitch) = (at(3.9), 1., 9.6);
        for g in deck.marks(mid, pitch, 0.) {
            if deck.in_well(g, 1.6) || !deck.holds(g, 1.6) {
                continue;
            }
            if js::round((g - mid) / pitch) % 2. == 0. {
                // Three stone seats in a row (25801).
                for o in [-0.85, 0., 0.85] {
                    b.box_(Mat::PAINT, g + o, row, f + 0.2, 0.46, 0.4, 0.46, tint(0xb9b9b5, 1.32));
                    b.box_(Mat::PAINT, g + o, row, f + 0.425, 0.48, 0.05, 0.48, tint(0x7c4436, 0.9));
                }
            } else {
                light_board(b, g, row, f);
            }
        }
        for c in deck.marks(mid, pitch, pitch / 2.) {
            if deck.in_well(c, 1.6) || !deck.holds(c, 1.8) {
                continue;
            }
            if js::floor((c - mid) / pitch) % 2. == 0. {
                basket(b, c + r + 0.36, row, f);
            } else {
                // Green (28474).
                aed_stand(b, c - r - 0.3, row, -s, f, 0x2f9e58);
            }
        }
        // Between a name board and the seats on the wall (28474).
        let d = mid + 6.1;
        if !deck.in_well(d, 1.2) && deck.holds(d, 1.1) {
            drinks(b, d - 0.52, wall, -s, f, 0x2456b8);
            drinks(b, d + 0.52, wall, -s, f, 0xd9dcdd);
        }
    }
    if id == "A03" {
        mixed_slabs(b, deck, at, width, mid);
        // Clear of the name board eight metres from the middle and of the cases
        // in the middle.
        let d = mid - 4.;
        if !deck.in_well(d, 2.8) && deck.holds(d, 2.8) {
            let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, wall - s * (0.03 + out), f + h), key: Mat::PAINT, light: 1.6 };
            // The photographs show the green one towards Seoul (3072). The side
            // of the other (24916) is not known.
            if airport { dancers(&sheet, 2.7, roof - f) } else { ridges(&sheet, 2.7, roof - f) }
        }
        // Between the cases at 32 m and the name board at 40 m.
        let d = mid + 36.3;
        if !deck.in_well(d, 1.4) && deck.holds(d, 1.4) {
            glass_lift(b, d, wall, -s, [f, roof]);
        }
    }
}
/// White lit sheets in a dark frame that stands on the floor (19371).
fn light_board(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::PAINT, d, x, f + 1.13, 0.26, 2.26, 2.4, 0x2d3034);
    for s in [-1., 1.] {
        let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, x + s * (0.134 + out), f + h), key: Mat::LIGHT, light: 1.05 };
        sheet.rect([-1.1, 1.1], [0.62, 2.16], 0., 0xe4e9ea);
        // A sheet of our own: two fields and three lines.
        sheet.rect([-0.96, -0.1], [0.82, 1.98], 0.004, 0x9cc0d2);
        for k in 0..3 {
            let h = 1.72 - f64::from(k) * 0.3;
            sheet.rect([0.08, 0.92 - f64::from(k) * 0.16], [h, h + 0.09], 0.004, 0x5e6a72);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 3., 0., WHITE, -HALF);
}
/// Wire basket with a dark bag (19371, 28474).
pub(super) fn basket(b: &Batch, d: f64, x: f64, f: f64) {
    const WIRE: u32 = 0x3a3d40;
    let half = 0.2;
    b.box_(Mat::RUBBER, d, x, f + 0.4, 0.32, 0.62, 0.32, 0x55595b);
    for h in [0.08, 0.36, 0.62, 0.9] {
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + s * half, f + h, 0.014, 0.02, half * 2., WIRE);
            b.box_(Mat::STEEL, d + s * half, x, f + h, half * 2., 0.02, 0.014, WIRE);
        }
    }
    for s in [-1., 1.] {
        for k in [-1., -0.5, 0., 0.5, 1.] {
            b.box_(Mat::STEEL, d + k * half, x + s * half, f + 0.47, 0.012, 0.9, 0.012, WIRE);
            b.box_(Mat::STEEL, d + s * half, x + k * half, f + 0.47, 0.012, 0.9, 0.012, WIRE);
        }
    }
}
/// Slim stand with a heart starter, `s` points to the reader.
fn aed_stand(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let sign = print(b, "Airport line heart starter", 256., 256., 1., |p| {
        p.set_fill_style(css("#f4f4f1"));
        p.fill_rect(0., 0., 256., 256.);
        p.set_fill_style(css("#c8322b"));
        for x in [97., 159.] {
            p.begin_path();
            p.arc(x, 138., 38., 0., PI * 2.);
            p.fill();
        }
        p.begin_path();
        p.move_to(66., 160.);
        p.line_to(128., 232.);
        p.line_to(190., 160.);
        p.line_to(128., 118.);
        p.fill();
        p.set_font(Font::new(station_font(false, "AED"), 700, 74.));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text("AED", 128., 54., 220.);
    });
    b.box_(Mat::PAINT, d, x, f + 0.03, 0.42, 0.06, 0.46, color);
    b.box_(Mat::PAINT, d, x, f + 0.88, 0.28, 1.64, 0.36, color);
    b.face(sign, d, x + s * 0.144, f + 1.46, 0.3, 0.3, s * HALF, WHITE, 0.);
    b.box_(Mat::GLASS, d, x + s * 0.144, f + 1.02, 0.008, 0.42, 0.28, 0xdfe6e4);
    b.box_(Mat::RED, d, x + s * 0.146, f + 1.02, 0.006, 0.2, 0.2, 0xffffff);
}
/// A drinks machine, 0.72 m deep, on the wall. No maker's mark is copied.
fn drinks(b: &Batch, d: f64, x: f64, s: f64, f: f64, color: u32) {
    let front = x + s * 0.74;
    b.box_(Mat::PAINT, d, x + s * 0.38, f + 0.95, 0.72, 1.84, 0.98, color);
    b.box_(Mat::BASE, d, x + s * 0.36, f + 0.02, 0.64, 0.04, 0.92, 0x26282a);
    b.box_(Mat::RUBBER, d - 0.1, front, f + 1.24, 0.012, 0.96, 0.68, 0x1b2126);
    let cans = [0xb03b32, 0x2f6e9c, 0xd6b13c, 0x3b8a57, 0xe3e3de];
    for row in 0..3 {
        let h = f + 0.86 + f64::from(row) * 0.3;
        b.box_(Mat::LIGHT, d - 0.1, front + s * 0.008, h, 0.012, 0.018, 0.66, 0xe8edf0);
        for k in 0..5 {
            b.box_(Mat::PAINT, d - 0.1 + f64::from(k - 2) * 0.126, front + s * 0.01, h + 0.11, 0.012, 0.16, 0.07, cans[((k * 2 + row * 3) % 5) as usize]);
        }
    }
    b.box_(Mat::STEEL, d + 0.37, front, f + 1.16, 0.014, 0.4, 0.14, 0x9a9fa3);
    b.box_(Mat::RUBBER, d - 0.1, front, f + 0.42, 0.014, 0.2, 0.6, 0x1b1d1f);
    b.face(Mat::SHADOW, d, x + s * 0.5, f + 0.026, 1.6, 1.3, 0., WHITE, -HALF);
}
/// Single slabs a little paler or darker than the rest (3072). Their order is
/// an estimate.
fn mixed_slabs(b: &Batch, deck: &Deck, at: &dyn Fn(f64) -> f64, width: f64, mid: f64) {
    let files = js::floor((width - 2.6) / 0.6) as usize;
    for (i, d) in deck.marks(mid, 1.2, 0.6).into_iter().enumerate() {
        for j in 0..files {
            let u = 2.1 + 0.6 * j as f64;
            let turn = (i * 37 + j * 59 + i * j * 5) % 9;
            if turn > 2 || d + 1. > deck.ends[1] || u > width - 3.2 && deck.in_well(d, 0.8) {
                continue;
            }
            let color = [0x827d76, 0x77726b, 0x57534e][turn];
            b.box_(Mat::GRANITE, d + if j % 2 > 0 { 0.6 } else { 0. }, at(u), deck.floor + 0.004, 0.3, 0.007, 0.59, color);
        }
    }
}
/// Height of a range of hills `k` along a picture.
fn ridge(u: f64, k: f64) -> f64 {
    0.5 + 0.26 * js::sin(u * 1.3 + k * 2.1) + 0.15 * js::sin(u * 3.1 + k) + 0.06 * js::sin(u * 8.3 + k * 4.)
}
/// Hills in greens under a pale range (3072). The hills are our own.
fn ridges(sheet: &Sheet, half: f64, high: f64) {
    let (low, top) = (0.12, high - 0.12);
    sheet.rect([-half, half], [low, top], 0., 0x2d5a35);
    let tall = top - low;
    let n = js::round(half * 2. / 0.15);
    for (i, (base, reach, color)) in [(0.5, 0.3, 0xc4ccc4), (0.4, 0.28, 0x4c7f4a), (0.18, 0.3, 0x234a2d)].into_iter().enumerate() {
        let k = i as f64;
        let edge = |u: f64| low + tall * (base + reach * ridge(u, k));
        let foot = if i == 0 { low + tall * 0.42 } else { low };
        for j in js::range(0., n) {
            let (u, v) = (-half + 2. * half * j / n, -half + 2. * half * (j + 1.) / n);
            sheet.quad([[u, foot], [v, foot], [v, edge(v)], [u, edge(u)]], 0.006 * (k + 1.), color);
        }
    }
}

/// A part of a dancer: its ends, its widths and the number of its colour.
type Part = ([f64; 2], [f64; 2], [f64; 2], usize);
/// Poses of our own, not those of the picture: trousers, coat, sleeves.
const LEAP: [Part; 7] = [
    ([-0.03, 0.82], [-0.34, 0.5], [0.2, 0.15], 0),
    ([-0.34, 0.5], [-0.42, 0.14], [0.15, 0.08], 0),
    ([0.05, 0.82], [0.52, 0.74], [0.2, 0.1], 0),
    ([0., 0.72], [0.02, 1.36], [0.42, 0.26], 1),
    ([-0.08, 1.3], [-0.5, 1.5], [0.13, 0.12], 2),
    ([-0.5, 1.5], [-0.74, 1.86], [0.12, 0.2], 3),
    ([0.1, 1.3], [0.56, 1.22], [0.13, 0.2], 2),
];
const SWAY: [Part; 7] = [
    ([-0.06, 0.8], [-0.2, 0.12], [0.2, 0.11], 0),
    ([0.06, 0.8], [0.3, 0.46], [0.2, 0.14], 0),
    ([0.3, 0.46], [0.22, 0.12], [0.14, 0.09], 0),
    ([0.02, 0.7], [-0.02, 1.36], [0.46, 0.25], 1),
    ([-0.1, 1.3], [-0.52, 1.12], [0.13, 0.12], 2),
    ([-0.52, 1.12], [-0.8, 1.3], [0.12, 0.22], 3),
    ([0.08, 1.3], [0.42, 1.68], [0.13, 0.2], 3),
];
/// Masked dancers on pale stone panels (24916).
fn dancers(sheet: &Sheet, half: f64, high: f64) {
    let (low, top) = (0.12, high - 0.1);
    sheet.rect([-half, half], [low, top], 0., 0xb9b9b3);
    // Joints of the panels, and the ring of the ground they dance on.
    for i in js::range(1., 6.) {
        let u = -half + half * i / 3.;
        sheet.rect([u - 0.005, u + 0.005], [low, top], 0.004, 0x85857f);
    }
    for i in js::range(1., 4.) {
        let h = low + (top - low) * i / 4.;
        sheet.rect([-half, half], [h - 0.005, h + 0.005], 0.004, 0x85857f);
    }
    for k in js::range(0., 14.) {
        let bow = |k: f64| [(k / 7. - 1.) * (half - 0.25), 0.62 - 0.34 * js::sin(PI * k / 14.)];
        sheet.limb(bow(k), bow(k + 1.), [0.1, 0.1], 0.006, 0xb59a6c);
    }
    let dress = [
        ([0xe4e4de, 0xb98a2c, 0x3f6b45, 0xe9e9e4], 0x9a6a44),
        ([0xd9dad5, 0x2f5f3d, 0xa8342c, 0xe9e9e4], 0xa3302a),
        ([0xe4e4de, 0x5d7f9a, 0xd5c36a, 0xe9e9e4], 0x8d8a84),
        ([0xe7e7e2, 0x24262b, 0x2f4a86, 0xc9402f], 0xb8752f),
    ];
    let step = 2. * (half - 0.72) / 3.;
    for (i, (coat, mask)) in dress.into_iter().enumerate() {
        let u = -half + 0.72 + step * i as f64;
        let foot = 0.2 + if i % 2 > 0 { 0.34 } else { 0.1 };
        let size = if i == 3 { 1.12 } else { 0.86 };
        let flip = if i % 2 > 0 { -1. } else { 1. };
        let at = |[x, h]: [f64; 2]| [u + flip * x * size, foot + h * size];
        for &(p, q, w, c) in if i % 2 > 0 { &LEAP } else { &SWAY } {
            sheet.limb(at(p), at(q), w.map(|w| w * size), 0.01 + 0.003 * c as f64, coat[c]);
        }
        sheet.disc(at([0., 1.6]), 0.17 * size, 0.022, 0x1f1f22);
        sheet.disc(at([0., 1.55]), 0.14 * size, 0.026, mask);
        for x in [-0.055, 0.055] {
            sheet.disc(at([x, 1.58]), 0.022 * size, 0.03, 0xf0efe8);
        }
    }
}
/// Lift behind glass on the wall (3072). `s` points from the wall to the tracks.
fn glass_lift(b: &Batch, d: f64, x: f64, s: f64, [f, roof]: [f64; 2]) {
    const FRAME: u32 = 0x6d7376;
    let (half, deep, high) = (1.15, 2., roof - f);
    let front = x + s * deep;
    for o in [-half, half] {
        b.box_(Mat::STEEL, d + o, front, f + high / 2., 0.12, high, 0.12, FRAME);
        b.box_(Mat::GLASS, d + o, x + s * deep / 2., f + high / 2., deep - 0.12, high - 0.1, 0.02, 0xa9bab8);
        b.box_(Mat::STEEL, d + o, x + s * deep / 2., f + 2.3, deep, 0.08, 0.08, FRAME);
        b.box_(Mat::STEEL, d + o, x + s * deep / 2., f + 0.05, deep, 0.1, 0.08, 0x3a3e40);
        // Beside the doors.
        b.box_(Mat::GLASS, d + o * 0.76, front, f + 1.16, 0.02, 2.2, half * 0.42, 0xa9bab8);
    }
    b.box_(Mat::STEEL, d, front, f + 2.36, 0.16, 0.2, half * 2., FRAME);
    b.box_(Mat::GLASS, d, front, f + (2.46 + high) / 2., 0.02, high - 2.46, half * 2. - 0.12, 0xa9bab8);
    for o in [-0.24, 0.24] {
        b.box_(Mat::STEEL, d + o, front - s * 0.05, f + 1.13, 0.04, 2.26, 0.47, 0xaeb3b5);
    }
    // The dark shaft behind.
    b.box_(Mat::PAINT, d, x + s * 0.06, f + high / 2., 0.04, high, half * 2. - 0.1, 0x34383a);
    b.box_(Mat::STEEL, d + 0.82, front + s * 0.03, f + 1.1, 0.04, 0.26, 0.11, 0xc8cccd);
    b.box_(Mat::LIGHT, d + 0.82, front + s * 0.053, f + 1.13, 0.006, 0.03, 0.03, 0xe07a3a);
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) {
        return;
    }
    let &Upper { hall, bare, posts, .. } = upper;
    let &Hall { y, gate, z, left, right, .. } = hall;
    // Free on the left wall between the network map and the way out.
    let middle = gate + 14.5;
    let room = middle + 2.4 < z && bare(middle, 2.4, 0);
    // On the right wall between the staff door and the way out.
    let corner = (gate + 16.6 < z - 0.5 && bare(gate + 16.6, 0.3, 1)).then_some(gate + 16.6);
    let first = left_post(posts, gate + 2., left, right);
    let second = left_post(posts, gate + 8., left, right);
    match id {
        "A01" => {
            // Rows of light along the columns (25303).
            coves(b, upper);
            // One smooth orange shaft near the express gates (27434), a red one
            // further out (18627).
            let far = posts.iter().find(|p| p[0] > gate + 8. && p[1] > (left + right) / 2.);
            for (post, color) in [(first, 0xd9622a), (far, 0xa3222a)] {
                if let Some(&[d, x, r, h]) = post {
                    b.pole(Mat::PAINT, d, x, y + (0.14 + h - 0.08) / 2., r + 0.014, h - 0.22, color);
                }
            }
            if let Some(&[d, x, r, _]) = second {
                screens(b, d + r + 1.15, x, y);
            }
            if room {
                for k in [-1., 0., 1.] {
                    express_machine(b, middle + k * 1.2, left, y);
                }
            }
            if let Some(d) = corner {
                aed_stand(b, d, right - 0.24, -1., y, 0xc4442c);
            }
        }
        "A02" => {
            strips(b, upper);
            // Rails run along the striped walls (24302, 24306, 24631).
            let [w0, _] = hall.well;
            for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
                wall_rail(b, [hall.a + 0.3, w0 - 0.4], x, s, y);
                if i == 0 && room {
                    wall_rail(b, [middle - 2.4, z - 0.4], x, s, y);
                }
            }
            if room {
                route_panel(b, middle, left, y);
            }
        }
        "A03" => {
            // Polished sleeves on the lower half of the shafts (29382).
            for &[d, x, r, _] in posts.iter().filter(|p| p[0] > gate) {
                b.pole(Mat::STEEL, d, x, y + 1.04, r + 0.02, 1.8, 0xc3c7c9);
                for h in [0.17, 1.9] {
                    b.pole(Mat::STEEL, d, x, y + h, r + 0.034, 0.06, 0xdfe2e2);
                }
            }
            if room {
                counter(b, middle, left, y);
            }
            stair_lamps(b, hall);
        }
        "A04" => {
            coves(b, upper);
            if let Some(&[d, x, r, _]) = second {
                wrapped(b, [d, x, y], r);
            }
            if room {
                light_box(b, middle, left, y);
            }
            if let Some(d) = corner {
                // White, with a green foot (43074, 43075).
                aed_stand(b, d, right - 0.24, -1., y, 0xdfe5e1);
                b.box_(Mat::PAINT, d, right - 0.24, y + 0.18, 0.29, 0.3, 0.37, 0x2f9e58);
            }
        }
        _ => {}
    }
}
/// The first column past `from` in the row on the left, away from the tactile
/// path.
fn left_post(posts: &[Post], from: f64, left: f64, right: f64) -> Option<&Post> {
    posts.iter().filter(|p| p[0] > from && p[1] < (left + right) / 2.).min_by(|p, q| p[0].total_cmp(&q[0]))
}

/// How far beside a row of columns at `x` a strip of light passes the lamps and
/// outlets, which hang in `n` files across the hall.
fn beside(x: f64, r: f64, [left, right]: [f64; 2], n: f64) -> Option<f64> {
    let wide = right - left;
    let inward = if x < (left + right) / 2. { 1. } else { -1. };
    let clear = |at: f64| {
        js::range(0., n).all(|i| js::abs(at - left - wide * (i + 0.5) / n) > 0.46)
            && js::range(1., n).all(|i| js::abs(at - left - wide * i / n) > 0.42)
            && at > left + 0.3
            && at < right - 0.3
    };
    js::range(0., 20.).flat_map(|k| [inward, -inward].map(|s| x + s * (r + 0.24 + k * 0.05))).find(|&at| clear(at))
}
/// Lines of light in the ceiling along both rows of columns (25303, 25000).
fn coves(b: &Batch, &Upper { hall, top, posts, .. }: &Upper) {
    let &Hall { a, z, left, right, .. } = hall;
    // Files of lamps as in `build_hall`.
    let n = js::max(3., js::round((right - left) / 3.4));
    let mid = (left + right) / 2.;
    for side in [-1., 1.] {
        let Some(&[_, x, r, _]) = posts.iter().find(|p| (p[1] - mid) * side > 0.) else { continue };
        let Some(at) = beside(x, r, [left, right], n) else { continue };
        b.sweep(Mat::STEEL, a + 0.5, z - 0.5, &[P(at - 0.13, top - 0.006), P(at + 0.13, top - 0.006)], 0xb9bbb9, 1., 3.2);
        b.sweep(Mat::STRIP, a + 0.55, z - 0.55, &[P(at - 0.08, top - 0.014), P(at + 0.08, top - 0.014)], 0xf7f8f4, 1., 3.2);
    }
}
/// Two lit panels in a dark case beside a column (25303).
fn screens(b: &Batch, d: f64, x: f64, y: f64) {
    b.box_(Mat::PAINT, d, x, y + 1.02, 0.24, 2.04, 1.8, 0x1f2226);
    for s in [-1., 1.] {
        let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, x + s * (0.124 + out), y + h), key: Mat::LIGHT, light: 1. };
        for (k, ground) in [(-0.44, 0xe1e8ea), (0.44, 0xd4e2ea)] {
            sheet.rect([k - 0.4, k + 0.4], [0.62, 1.94], 0., ground);
            sheet.limb([k - 0.32, 0.86], [k + 0.32, 1.5], [0.05, 0.05], 0.003, 0x4d8fbe);
            sheet.limb([k - 0.3, 1.42], [k + 0.3, 1.1], [0.04, 0.04], 0.004, 0xcf8a3a);
            sheet.rect([k - 0.34, k + 0.34], [1.74, 1.86], 0.003, 0x35506e);
        }
    }
}
/// Ticket machine of the express trains on the left wall: a black front, a
/// steel foot and an orange head (47396).
fn express_machine(b: &Batch, d: f64, left: f64, y: f64) {
    let x = |out: f64| left + out;
    b.box_(Mat::STEEL, d, x(0.31), y + 0.36, 0.6, 0.72, 0.94, 0xa3a8aa);
    b.box_(Mat::PAINT, d, x(0.31), y + 1.21, 0.6, 0.98, 0.98, 0x222529);
    b.box_(Mat::PAINT, d, x(0.33), y + 1.79, 0.66, 0.18, 1., 0xcf7f2e);
    b.box_(Mat::PAINT, d, x(0.08), y + 2.2, 0.12, 0.46, 1.08, 0x23446f);
    let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, left + 0.614 + out, y + h), key: Mat::LIGHT, light: 1. };
    sheet.rect([-0.32, 0.32], [1.24, 1.62], 0., 0xc9d8e6);
    sheet.rect([-0.28, 0.02], [1.3, 1.5], 0.003, 0x5b86b4);
    sheet.rect([0.06, 0.28], [1.3, 1.5], 0.003, 0xd99a4a);
    let head = Sheet { b, at: &|u, h, out| b.coord(d + u, left + 0.144 + out, y + h), key: Mat::LIGHT, light: 0.95 };
    head.rect([-0.5, 0.5], [2.02, 2.38], 0., 0x9fc0dc);
    for k in 0..3 {
        let h = 2.08 + f64::from(k) * 0.1;
        head.rect([-0.44, 0.44], [h, h + 0.045], 0.003, 0xe8eef2);
    }
    // Card slot, tray and notes.
    for (o, h, wide, tall, color) in [(-0.3, 1.02, 0.18, 0.16, 0xd9b53a), (0.02, 1., 0.22, 0.12, 0x8f9598), (0.32, 1.02, 0.16, 0.18, 0xd9b53a), (0., 0.82, 0.5, 0.1, 0x0f1113)] {
        b.box_(Mat::PAINT, d + o, x(0.616), y + h, 0.012, tall, wide, color);
    }
}
/// Sloping desk in an orange frame, two windows and a door (36552). No mark is
/// copied.
fn counter(b: &Batch, d: f64, left: f64, y: f64) {
    const ORANGE: u32 = 0xd77a2c;
    let x = |out: f64| left + out;
    b.box_(Mat::PAINT, d, x(0.03), y + 1.34, 0.06, 2.68, 4.1, 0x3b3e42);
    for o in [-2.15, 2.15] {
        b.box_(Mat::PAINT, d + o, x(0.1), y + 1.4, 0.2, 2.8, 0.3, ORANGE);
    }
    b.box_(Mat::PAINT, d, x(0.1), y + 2.66, 0.2, 0.28, 4.1, ORANGE);
    // Pale lozenges run up the frame.
    let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, left + 0.204 + out, y + h), key: Mat::PAINT, light: 1. };
    for o in [-2.15, 2.15] {
        for k in 0..12 {
            let h = 0.24 + f64::from(k) * 0.21;
            sheet.quad([[o - 0.07, h], [o, h - 0.08], [o + 0.07, h], [o, h + 0.08]], 0., 0xe8d2b4);
        }
    }
    // Windows over the desk.
    for o in [-1.32, -0.12] {
        b.box_(Mat::LIGHT, d + o, x(0.066), y + 1.6, 0.012, 1., 1.1, 0x8fb0aa);
        b.box_(Mat::STEEL, d + o, x(0.08), y + 2.13, 0.04, 0.05, 1.16, 0x2a2d30);
        b.box_(Mat::PAINT, d + o, x(0.09), y + 1.2, 0.02, 0.18, 0.3, tint(0xe6e8e6, 1.2));
    }
    b.box_(Mat::STEEL, d - 0.72, x(0.08), y + 1.6, 0.05, 1.06, 0.07, 0x2a2d30);
    b.box_(Mat::PAINT, d - 0.72, x(0.17), y + 0.52, 0.28, 1.04, 2.5, 0x17191b);
    b.box_(Mat::PAINT, d - 0.72, x(0.22), y + 1.07, 0.4, 0.05, 2.54, 0x2c2f33);
    // Rail for the feet before the desk.
    b.rod(Mat::STEEL, b.coord(d - 1.9, x(0.44), y + 0.3), b.coord(d + 0.46, x(0.44), y + 0.3), 0.028, 0xc6cacb, 0.);
    for o in [-1.86, 0.42] {
        b.rod(Mat::STEEL, b.coord(d + o, x(0.44), y + 0.3), b.coord(d + o, x(0.3), y + 0.3), 0.024, 0xc6cacb, 0.);
    }
    // Door at the end.
    b.box_(Mat::LIGHT, d + 1.36, x(0.066), y + 1.08, 0.012, 2.12, 0.86, 0x86a8a2);
    b.box_(Mat::STEEL, d + 1.02, x(0.1), y + 1.08, 0.05, 0.34, 0.03, 0xc6cacb);
    for o in [-1.5, -0.5, 0.5, 1.5] {
        b.pole(Mat::LAMP, d + o, x(0.3), y + 2.925, 0.07, 0.02, 0xfff0d8);
    }
}
/// Strips of dark stone where own_halls.rs has none: along the paid side, on
/// both ends and up the stairs to the street (24631, 47393, 46859).
fn strips(b: &Batch, &Upper { hall, top, .. }: &Upper) {
    const WIDE: f64 = 0.62;
    let &Hall { y, a, z, gate, left, right, mouths, .. } = hall;
    let stone = |p: [Vector3; 4]| {
        let [q, r, s, t] = p;
        b.quad(Mat::GRANITE, q, r, s, t, 0x4b4f53, 1.2);
        b.quad(Mat::GRANITE, t, s, r, q, 0x4b4f53, 1.2);
    };
    for (x, s) in [(left, 1.), (right, -1.)] {
        // Those outside begin with a pale one six metres before the gates.
        for [u, v] in dark_strips(gate - 6., a, WIDE) {
            b.sweep(Mat::GRANITE, u, v, &[P(x + s * 0.01, y + 0.13), P(x + s * 0.01, top)], 0x4b4f53, 1.2, 3.2);
        }
    }
    let half = MOUTH_WIDTH / 2.;
    let ends: [(f64, Vec<[f64; 2]>); 2] = [
        (a + 0.014, vec![[left, right]]),
        (z - 0.014, vec![[left, mouths[0] - half], [mouths[0] + half, mouths[1] - half], [mouths[1] + half, right]]),
    ];
    for (d, walls) in ends {
        for [l, r] in walls {
            for x in js::upto(l + WIDE, r - 0.05, WIDE * 2.) {
                let e = js::min(r, x + WIDE);
                stone([b.coord(d, x, y + 0.13), b.coord(d, e, y + 0.13), b.coord(d, e, top), b.coord(d, x, top)]);
            }
        }
    }
    let end = z + hall.mouth_run();
    for x in mouths {
        for s in [-1., 1.] {
            let side = x + s * (half - 0.008);
            for d in js::upto(z + WIDE, end, WIDE * 2.) {
                let e = js::min(end, d + WIDE);
                let head = |d: f64| y + stair_head(hall, d);
                stone([b.coord(d, side, y), b.coord(e, side, y), b.coord(e, side, head(e)), b.coord(d, side, head(d))]);
            }
        }
    }
}
/// Every second strip of `wide` metres from `from` back to `a`, the nearest dark.
fn dark_strips(from: f64, a: f64, wide: f64) -> Vec<[f64; 2]> {
    js::range(0., 200.).map(|i| from - wide * (2. * i + 1.)).take_while(|u| u + wide > a + 0.02).map(|u| [js::max(a, u), u + wide]).collect()
}
/// Ceiling over the stairs to the street above the floor of the hall, as
/// `exits` in concourse.rs lays it.
fn stair_head(hall: &Hall, d: f64) -> f64 {
    let n = hall.climb();
    2.46 + n * RISER * js::min(1., js::max(0., (d - hall.z - 0.6) / js::max(0.3, n * 0.3)))
}
/// Lamps in threes across the sloping ceiling of the stairs (26295, 24698).
fn stair_lamps(b: &Batch, hall: &Hall) {
    let &Hall { y, z, mouths, .. } = hall;
    let last = z + 0.6 + hall.climb() * 0.3 - 0.3;
    for x in mouths {
        for d in js::upto(z + 0.9, last, 1.2) {
            for o in [-0.92, 0., 0.92] {
                let p = |k: f64, l: f64, low: f64| b.coord(d + k, x + o + l, y + stair_head(hall, d + k) - low);
                for (key, color, k, l, low) in [(Mat::LIGHT, 0x9fa3a5, 0.13, 0.36, 0.01), (Mat::STRIP, 0xf6f8f4, 0.09, 0.32, 0.016)] {
                    let [q, r, s, t] = [p(-k, -l, low), p(k, -l, low), p(k, l, low), p(-k, l, low)];
                    b.quad(key, q, r, s, t, color, 1.);
                    b.quad(key, t, s, r, q, color, 1.);
                }
            }
        }
    }
}
/// Steel handrail on brackets.
fn wall_rail(b: &Batch, [u, v]: [f64; 2], x: f64, s: f64, y: f64) {
    if v - u < 1. {
        return;
    }
    let n = js::ceil((v - u) / 1.5);
    let at = |i: f64| u + (v - u) * i / n;
    for i in js::range(0., n) {
        b.pipe(Mat::STEEL, at(i), at(i + 1.), x + s * 0.1, y + 0.86, 0.024, 0xc6cacb);
    }
    for i in js::range_to(0., n) {
        let d = js::min(v - 0.05, js::max(u + 0.05, at(i)));
        b.box_(Mat::STEEL, d, x + s * 0.05, y + 0.84, 0.1, 0.022, 0.022, 0xaeb3b5);
    }
}
/// Blue board with the line and three lit windows over the rail (24299, 24306).
/// The outline is our own.
fn route_panel(b: &Batch, d: f64, left: f64, y: f64) {
    let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, left + 0.04 + out, y + h), key: Mat::PAINT, light: 1. };
    const BLUE: u32 = 0x2268b4;
    let half = 2.2;
    sheet.rect([-half, half], [1.12, 2.1], 0., BLUE);
    for (l, r) in [(-1.9, -0.7), (-0.4, 0.8), (1.1, 1.9)] {
        sheet.quad([[l, 2.1], [r, 2.1], [r - 0.12, 2.28], [l + 0.12, 2.28]], 0., BLUE);
    }
    // The edge shows its thickness.
    b.box_(Mat::PAINT, d, left + 0.02, y + 1.61, 0.036, 0.98, half * 2., 0x1b4f8a);
    sheet.rect([-half + 0.12, half - 0.12], [1.34, 1.365], 0.004, 0xf0d070);
    for k in 0..8 {
        sheet.disc([-half + 0.3 + f64::from(k) * 0.54, 1.352], 0.035, 0.007, 0xf3f4f1);
    }
    let lit = Sheet { key: Mat::LIGHT, ..sheet };
    for u in [-1.3, 0.2, 1.45] {
        let wide = 0.36;
        lit.quad([[u - wide, 1.5], [u + wide, 1.5], [u + wide, 1.96], [u - wide, 1.96]], 0.006, 0xffd24a);
        lit.quad([[u - 0.2, 1.58], [u + 0.2, 1.58], [u + 0.12, 1.74], [u - 0.12, 1.74]], 0.01, 0xfff1c0);
    }
}
/// A column in a printed sheet between two steel rings (41547). The picture is
/// our own.
fn wrapped(b: &Batch, at: [f64; 3], r: f64) {
    let [d, x, y] = at;
    let r = r + 0.012;
    striped(b, at, r, [0.36, 2.24], 24., &|_| 0x2f86bd);
    striped(b, at, r + 0.004, [0.36, 0.72], 24., &|_| 0x35506e);
    striped(b, at, r + 0.004, [0.72, 1.2], 24., &|i| if i % 6 < 4 { 0xa8503c } else { 0x2f86bd });
    striped(b, at, r + 0.004, [1.2, 1.5], 24., &|i| if i % 6 == 1 || i % 6 == 2 { 0xc9775c } else { 0x2f86bd });
    for h in [0.32, 2.28] {
        b.pole(Mat::STEEL, d, x, y + h, r + 0.03, 0.09, 0xc6cacb);
    }
}
/// Large lit picture on the left wall (43074, 41547). The picture is our own.
fn light_box(b: &Batch, d: f64, left: f64, y: f64) {
    b.box_(Mat::STEEL, d, left + 0.06, y + 1.62, 0.12, 1.96, 4.1, 0x7b8083);
    let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, left + 0.124 + out, y + h), key: Mat::LIGHT, light: 1. };
    sheet.rect([-1.98, 1.98], [0.71, 2.53], 0., 0xdfe9ee);
    sheet.rect([-1.86, 1.86], [0.83, 2.41], 0.003, 0xe6c3cb);
    for (u, h, r, color) in [(-1.1, 1.62, 0.52, 0xd98a9a), (-0.75, 1.36, 0.34, 0xf0d9c0), (1.3, 1.2, 0.26, 0xd98a9a)] {
        sheet.disc([u, h], r, 0.006 + 0.002 * r, color);
    }
    for k in 0..3 {
        let h = 1.98 - f64::from(k) * 0.24;
        sheet.rect([0.1, 1.5 - f64::from(k) * 0.3], [h, h + 0.09], 0.006, 0x8d4a5c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_go_on_from_those_outside() {
        let list = dark_strips(10., 0., 0.62);
        assert!((list[0][0] - 9.38).abs() < 1e-9 && (list[0][1] - 10.).abs() < 1e-9);
        assert!(list.iter().all(|[u, v]| *u >= 0. && u < v));
        assert!(list.windows(2).all(|w| w[1][1] < w[0][0]));
    }
    #[test]
    fn lines_of_light_pass_the_lamps() {
        for wide in [12., 14.6, 18., 22., 26.] {
            let n = js::max(3., js::round(wide / 3.4));
            for x in [wide * 0.27, wide * 0.34, wide * 0.66] {
                if let Some(at) = beside(x, 0.68, [0., wide], n) {
                    assert!((at - x).abs() > 0.9);
                    assert!((0..n as usize).all(|i| (at - wide * (i as f64 + 0.5) / n).abs() > 0.46));
                }
            }
        }
    }
    #[test]
    fn hills_stay_on_the_sheet() {
        assert!((-30..30).all(|i| (0. ..=1.).contains(&ridge(f64::from(i) * 0.1, 1.))));
    }
}
