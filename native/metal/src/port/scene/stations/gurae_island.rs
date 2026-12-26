//! What hangs and stands on the island of Gurae (G101): the joints of the
//! ceiling panels, round air outlets, cameras and detectors, the lights across
//! the platform, the bright oval, the board with maps between the benches, and
//! the emergency telephone, signs and extinguisher on the charcoal totems.
//!
//! Kinds and shapes follow photographs 18463, 19298, 23496, 30561 and 6365.
//! Sizes are read against the panels and the doors, and how far apart the small
//! things hang is an estimate. The maps on the board are our own.
use super::ceiling_cameras::{Eye, hang};
use super::metro_kit::extinguisher;
use super::nine_desk::sign;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::{Batch, HALF, P, WHITE, tint};
use crate::scene::nine_signs::NETWORK;

pub struct Island<'a> {
    pub b: &'a Batch,
    /// The platform along the track and its middle.
    pub ends: [f64; 2],
    pub mid: f64,
    pub centre: f64,
    /// Half the width, and how far the low ceilings stay from the doors.
    pub half: f64,
    pub lip: f64,
    pub floor: f64,
    /// The low ceilings, and the raised one between them.
    pub roof: f64,
    pub high: f64,
    pub ceiling: u32,
    pub wall: u32,
}
/// The oval: across and along the platform.
const OVAL: [f64; 2] = [1.7, 3.1];
/// The totems stand this far from the middle, and are this long.
const TOTEM: [f64; 2] = [6.2, 1.5];
const PANEL: f64 = 0.6;
/// The loop at either end of the raised ceiling: from the end of the island to
/// its tip, and how long the bend is.
const LOOP: [f64; 2] = [2.4, 1.9];

impl Island<'_> {
    /// Half the width of the raised ceiling at its lower edge. It ends in a
    /// round loop over the gates (43557, 43559).
    pub fn wave(&self, d: f64) -> f64 {
        let past = js::abs(d - self.mid) - (self.ends[1] - self.mid - LOOP[0] - LOOP[1]);
        let round = js::max(0., 1. - js::max(0., past / LOOP[1]).powi(2)).sqrt();
        self.half * (0.4 + 0.13 * js::cos((d - self.mid) * PI / 9.3)) * round
    }
    /// Half the flat part of the raised ceiling.
    pub fn flat(&self, d: f64) -> f64 {
        js::max(0., self.wave(d) - 0.5)
    }
    pub fn ceiling(&self) {
        self.joints();
        self.lights();
        self.oval();
        self.small();
    }

    /// Shadow lines between the panels.
    fn joints(&self) {
        let &Self { b, ends: [a, z], mid, centre, half, lip, roof, high, ceiling, .. } = self;
        let ink = tint(ceiling, 0.42);
        let first = mid + js::ceil((a - mid) / PANEL) * PANEL;
        for d in js::upto(first, z - 0.01, PANEL) {
            let (inner, outer) = (self.wave(d) + 0.01, half - lip);
            if self.flat(d) > 0.05 {
                b.box_(Mat::BASE, d, centre, high, self.flat(d) * 2., 0.006, 0.012, ink);
            }
            for s in [-1., 1.] {
                b.box_(Mat::BASE, d, centre + s * (inner + outer) / 2., roof, outer - inner, 0.006, 0.012, ink);
            }
        }
        for s in [-1., 1.] {
            for (x, y) in [(0.6, high), (half - 1.98, roof)] {
                b.sweep(Mat::BASE, a, z, &[P(centre + s * x + 0.006, y - 0.003), P(centre + s * x - 0.006, y - 0.003)], ink, 1., 3.);
            }
        }
    }
    /// Lamps lie across the platform, longer ones in the middle.
    fn lights(&self) {
        let &Self { b, ends: [a, z], mid, centre, half, roof, high, .. } = self;
        for s in [-1., 1.] {
            for d in js::upto(mid + 1.5 - 3. * js::floor((mid + 0.6 - a) / 3.), z - 0.6, 3.) {
                b.box_(Mat::STRIP, d, centre + s * (half - 1.55), roof - 0.01, 0.88, 0.014, 0.28, 0xfafcfa);
            }
            for d in [4.5, 7.5, 10.5, 13.5].map(|k| mid + s * k) {
                if self.flat(d) > 0.4 {
                    b.box_(Mat::STRIP, d, centre, high - 0.01, js::min(1.3, self.flat(d) * 2. - 0.1), 0.014, 0.13, 0xfafcfa);
                }
            }
        }
    }
    /// A shallow drum with a lit underside, and small round lamps about it.
    fn oval(&self) {
        let &Self { b, mid, centre, roof, high, ceiling, .. } = self;
        let low = roof + 0.2;
        let at = |k: f64, r: f64, y: f64| b.coord(mid + OVAL[1] * r * js::cos(k * PI / 20.), centre + OVAL[0] * r * js::sin(k * PI / 20.), y);
        for i in (0..40).map(f64::from) {
            let j = i + 1.;
            b.quad(Mat::LIGHT, at(i, 1., low), at(j, 1., low), at(j, 0.965, low), at(i, 0.965, low), tint(ceiling, 1.02), 1.);
            b.quad(Mat::STRIP, at(i, 0.965, low), at(j, 0.965, low), at(j, 0.02, low), at(i, 0.02, low), 0xf8f4e8, 1.);
            b.quad(Mat::LIGHT, at(i, 1., high), at(j, 1., high), at(j, 1., low), at(i, 1., low), tint(ceiling, 0.94), 1.);
            b.quad(Mat::LIGHT, at(j, 1., high), at(i, 1., high), at(i, 1., low), at(j, 1., low), tint(ceiling, 0.94), 1.);
        }
        for i in (0..8).map(f64::from) {
            let turn = (i + 0.5) * PI / 4.;
            let [d, x] = [mid + OVAL[1] * 1.1 * js::cos(turn), centre + OVAL[0] * 1.1 * js::sin(turn)];
            b.pole(Mat::STEEL, d, x, high - 0.004, 0.075, 0.008, 0xd9dad8);
            b.pole(Mat::STRIP, d, x, high - 0.01, 0.052, 0.008, 0xfffaf0);
        }
    }
    /// Outlets, cameras and detectors, the same from both ends.
    fn small(&self) {
        let &Self { b, ends: [a, z], mid, centre, half, roof, high, .. } = self;
        let on = |d: f64| d > a + 0.6 && d < z - 0.6;
        let raised = |d: f64| self.flat(d) > 0.8;
        for e in [-1., 1.] {
            for d in [6., 12.].map(|k| mid + e * k).into_iter().filter(|&d| raised(d)) {
                for s in [-1., 1.] {
                    outlet(b, d, centre + s * (self.flat(d) - 0.38), high, 0.3);
                }
            }
            for (k, x) in [(4.95, 0.3), (9., -0.3)] {
                if raised(mid + e * k) {
                    detector(b, mid + e * k, centre + e * x, high);
                }
            }
            if raised(mid + e * 9.9) {
                hang(b, Eye::Dome(0.), [mid + e * 9.9, centre + e * 0.35], high, e);
            }
            for s in [-1., 1.] {
                let x = centre + s * (half - 1.5);
                for k in [3., 9.] {
                    if on(mid + e * k) {
                        outlet(b, mid + e * k, x, roof, 0.3);
                    }
                }
                if on(mid + e * 6.) {
                    detector(b, mid + e * 6., x, roof);
                }
                // One on either side, at opposite ends.
                if on(mid + e * 11.7) && s == e {
                    hang(b, Eye::Dome(0.), [mid + e * 11.7, x], roof, e);
                }
            }
        }
    }
    /// The outer end of a totem, towards the gates at `e`: telephone, signs that
    /// stand out to both sides, and an extinguisher on the floor.
    pub fn call(&self, e: f64) {
        let &Self { b, mid, centre, floor: f, .. } = self;
        let front = mid + e * (TOTEM[0] + TOTEM[1] / 2.);
        let facing = if e > 0. { PI } else { 0. };
        let call = sign(b, "Gurae emergency call", 192., 720., 0.55, telephone);
        b.face(call, front + e * 0.006, centre, f + 1.31, 0.4, 1.5, facing, WHITE, 0.);
        b.box_(Mat::STEEL, front + e * 0.012, centre, f + 1.262, 0.3, 0.26, 0.02, 0x85898b);
        b.pole(Mat::PAINT, front + e * 0.03, centre, f + 1.262, 0.022, 0.04, 0xc8302a);
        for (s, name, draw) in [(e, "Gurae sign telephone", phone_sign as fn(&Pen)), (-e, "Gurae sign extinguisher", bottle_sign)] {
            let key = sign(b, name, 256., 256., 0.35, draw);
            let (d, x, y) = (front - e * 0.12, centre + s * 0.4, f + 2.38);
            b.box_(Mat::PAINT, d, x, y, 0.36, 0.36, 0.03, 0xa8262a);
            for o in [-1., 1.] {
                b.face(key, d + o * 0.018, x, y, 0.35, 0.35, if o < 0. { 0. } else { PI }, WHITE, 0.);
            }
        }
        let [d, x] = [front + e * 0.2, centre - e * 0.34];
        b.box_(Mat::PAINT, d, x, f + 0.05, 0.3, 0.1, 0.3, 0xb3272a);
        extinguisher(b, d, x, f + 0.06);
    }
    /// The board with three lit maps on both faces, in the middle of the island.
    pub fn board(&self) {
        let &Self { b, mid, centre, floor: f, .. } = self;
        b.box_(Mat::PAINT, mid, centre, f + 1.28, 0.3, 2.56, 2.3, 0x4b4e54);
        let maps = sign(b, "Gurae maps", 1024., 720., 0.55, maps);
        for o in [-1., 1.] {
            b.box_(Mat::PAINT, mid, centre + o * 0.154, f + 0.72, 0.012, 0.2, 2.1, 0xb8432a);
            b.face(maps, mid, centre + o * 0.158, f + 1.6, 2.1, 1.476, o * HALF, WHITE, 0.);
        }
        b.face(Mat::SHADOW, mid, centre, f + 0.026, 1.1, 3., 0., WHITE, -HALF);
    }
}

/// A wide ring round a shallow white dish.
fn outlet(b: &Batch, d: f64, x: f64, h: f64, r: f64) {
    b.pole(Mat::BASE, d, x, h - 0.01, r, 0.02, 0xb9bab8);
    b.pole(Mat::BASE, d, x, h - 0.016, r * 0.84, 0.02, 0x4c4e4e);
    b.pole(Mat::BASE, d, x, h - 0.022, r * 0.74, 0.024, 0xd4d5d2);
}
fn detector(b: &Batch, d: f64, x: f64, h: f64) {
    b.pole(Mat::BASE, d, x, h - 0.012, 0.055, 0.024, 0xe2e0da);
    b.pole(Mat::BASE, d, x, h - 0.034, 0.032, 0.024, 0xcfcdc7);
}

/// A handset leaning to the right, `tall` high about its middle.
fn handset(p: &Pen, [x, y]: [f64; 2], tall: f64, ink: &str) {
    let k = tall / 132.;
    p.set_fill_style(css(ink));
    p.save();
    p.translate(x, y);
    p.rotate(-0.42);
    p.fill_rect(-30. * k, -66. * k, 24. * k, 132. * k);
    for top in [-68., 28.] {
        p.fill_rect(-30. * k, top * k, 58. * k, 40. * k);
    }
    p.restore();
}
fn telephone(p: &Pen) {
    const ORANGE: &str = "#ff7a3a";
    rect(p, "#4b4e54", 0., 0., 192., 720.);
    handset(p, [96., 120.], 190., ORANGE);
    write(p, "SOS", 96., 268., 70., 176., ORANGE, 800);
    // Round the case with the button.
    rect(p, "#74787a", 18., 312., 156., 142.);
    rect(p, "#b03028", 14., 462., 164., 38.);
    rect(p, "#e4e1da", 40., 470., 112., 22.);
    write(p, "비상전화", 96., 481., 17., 100., "#2b2e31", 700);
    rect(p, "#efe9d2", 50., 600., 92., 92.);
    rect(p, "#b03028", 55., 605., 82., 82.);
    write(p, "소화기", 96., 628., 23., 74., "#f6f4f0", 700);
    rect(p, "#f6f4f0", 90., 642., 12., 24.);
    rect(p, "#f6f4f0", 80., 660., 32., 8.);
    rect(p, "#f6f4f0", 88., 668., 16., 8.);
}
fn phone_sign(p: &Pen) {
    plate(p);
    handset(p, [134., 100.], 118., "#f6f4f0");
    write(p, "SOS", 128., 208., 56., 180., "#f6f4f0", 800);
}
fn bottle_sign(p: &Pen) {
    plate(p);
    let white = "#f6f4f0";
    rect(p, white, 100., 88., 62., 134.);
    rect(p, white, 118., 62., 26., 30.);
    rect(p, white, 92., 48., 74., 14.);
    rect(p, white, 72., 56., 14., 74.);
    rect(p, white, 72., 48., 30., 12.);
}
fn plate(p: &Pen) {
    rect(p, "#b3272a", 0., 0., 256., 256.);
    for [x, y, w, h] in [[14., 14., 228., 6.], [14., 236., 228., 6.], [14., 14., 6., 228.], [236., 14., 6., 228.]] {
        rect(p, "#f0ded8", x, y, w, h);
    }
}
/// Lines of the network, the streets about the station, and its floors.
fn maps(p: &Pen) {
    rect(p, "#3a3d42", 0., 0., 1024., 720.);
    for (i, head) in ["수도권 노선도", "역 주변 안내", "역 안내도"].into_iter().enumerate() {
        let x = 10. + i as f64 * 338.;
        rect(p, "#f3f5f5", x, 10., 328., 700.);
        rect(p, "#2c3238", x, 10., 328., 62.);
        write(p, head, x + 164., 42., 32., 290., "#f4f6f6", 700);
        match i {
            0 => {
                // The pattern of the maps on the doors, stood upright.
                let at = |[u, v]: [f64; 2]| (x + 14. + u * 0.586, 60. + v * 1.42);
                rect(p, "#cfe3ee", x + 14., 374., 300., 26.);
                p.set_line_width(5.);
                for (color, stops) in NETWORK {
                    let ink = format!("#{color:06x}");
                    p.set_stroke_style(css(&ink));
                    p.begin_path();
                    for (k, q) in stops.iter().enumerate() {
                        let (u, v) = at(*q);
                        if k == 0 { p.move_to(u, v) } else { p.line_to(u, v) }
                    }
                    p.stroke();
                    for pair in stops.windows(2) {
                        let ((a, b), (c, d)) = (at(pair[0]), at(pair[1]));
                        for k in 0..4 {
                            let t = f64::from(k) / 4.;
                            rect(p, "#ffffff", a + (c - a) * t - 2., b + (d - b) * t - 2., 4., 4.);
                        }
                    }
                }
            }
            1 => {
                rect(p, "#e3ead8", x + 16., 90., 296., 480.);
                for k in 0..5 {
                    let t = f64::from(k);
                    rect(p, "#ffffff", x + 16., 130. + t * 96., 296., 16.);
                    rect(p, "#ffffff", x + 50. + t * 58., 90., 12., 480.);
                    rect(p, "#c9cdc6", x + 66. + t * 40., 156. + t * 90., 38., 50.);
                }
                rect(p, "#b8973a", x + 16., 318., 296., 12.);
                rect(p, "#c8302a", x + 150., 312., 24., 24.);
            }
            _ => {
                for (k, ink) in ["#d8dde0", "#e8dcc0"].into_iter().enumerate() {
                    let y = 130. + k as f64 * 220.;
                    rect(p, ink, x + 24., y, 280., 140.);
                    rect(p, "#8d9498", x + 24., y + 62., 280., 5.);
                    for n in 0..6 {
                        rect(p, "#5b6166", x + 40. + f64::from(n) * 44., y + 22., 20., 20.);
                    }
                }
            }
        }
        for k in 0..4 {
            rect(p, "#9aa0a4", x + 24., 606. + f64::from(k) * 24., 270. - f64::from(k % 3) * 46., 7.);
        }
    }
}
