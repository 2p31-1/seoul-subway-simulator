//! Fare gates of the airport railway in town (27389, 24154, 24863, 43714): long
//! steel housings that swell in the middle, with sloping heads, two rows of
//! slots along either side, a card held up over the entry and tall glass
//! wings with black edges. Sizes are estimates, taking a metre for the front.
use super::hall_stands::write;
use super::rail_halls::sign;
use crate::canvas::css;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::*;

/// Words over the entry and down the front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Notes {
    name: &'static str,
    ground: &'static str,
    ink: &'static str,
    card: [&'static str; 2],
    /// Down the front below the arrow.
    front: Option<[&'static str; 2]>,
}
const ENTRANCE: Notes = Notes { name: "yellow", ground: "#e8d33a", ink: "#1d1f22", card: ["타는 곳", "Entrance"], front: None };
const TRANSFER: Notes = Notes { name: "transfer", ground: "#eceeee", ink: "#26406f", card: ["환승게이트", "Transfer Gate"], front: None };
const FREE: Notes = Notes { name: "free", ground: "#eceeee", ink: "#26304a", card: ["추가운임", "없음"], front: Some(["환승", "공항철도"]) };
const BLUE: Notes = Notes { name: "blue", ground: "#2b5fb0", ink: "#f4f6f8", card: ["타는 곳", "Entrance"], front: Some(["타는곳", "공항철도"]) };
/// What the gates of a station say, or `None` where they look different.
pub fn notes(id: &str) -> Option<Notes> {
    Some(match id {
        "A01" | "A03" | "A09" => ENTRANCE,
        "A02" => TRANSFER,
        "A04" => FREE,
        "A042" | "A05" | "A11" => BLUE,
        _ => return None,
    })
}

/// Half the length.
const LONG: f64 = 0.8;
/// Where the head begins to slope.
const HEAD: f64 = 0.44;
const CROWN: f64 = 1.13;
const FRONT: f64 = 0.97;
/// Half the width at `u` from the middle.
fn half(u: f64) -> f64 {
    0.078 + 0.066 * (1. - (u / LONG).powi(2))
}
fn top(u: f64) -> f64 {
    CROWN - (CROWN - FRONT) * js::max(0., js::abs(u) - HEAD) / (LONG - HEAD)
}

/// One housing. `open` tells which end shows the green arrow, `wings` whether a
/// lane lies towards the lower and the higher `x`.
pub fn bowed_gate(b: &Batch, d: f64, x: f64, y: f64, notes: Notes, wings: [bool; 2], open: impl Fn(f64) -> bool) {
    const STEEL: u32 = 0xb0b4b4;
    let at = |u: f64, o: f64, h: f64| b.coord(d + u, x + o, y + h);
    let heart = at(0., 0., 0.55);
    let outward = |key: Mat, mut p: [Vector3; 4], c: u32| {
        let mut normal = p[1] - p[0];
        normal.cross(p[3] - p[0]);
        if normal.dot(p[0] - heart) < 0. {
            p.reverse();
        }
        b.quad(key, p[0], p[1], p[2], p[3], c, 1.);
    };
    // Bends of the head come at the ends of pieces.
    let cuts = [-LONG, -0.62, -HEAD, -0.22, 0., 0.22, HEAD, 0.62, LONG];
    for w in cuts.windows(2) {
        let [u, v] = [w[0], w[1]];
        for o in [-1., 1.] {
            outward(Mat::STEEL, [at(u, o * half(u), 0.05), at(v, o * half(v), 0.05), at(v, o * half(v), top(v)), at(u, o * half(u), top(u))], STEEL);
            outward(Mat::RUBBER, [at(u, o * (half(u) - 0.012), 0.), at(v, o * (half(v) - 0.012), 0.), at(v, o * (half(v) - 0.012), 0.05), at(u, o * (half(u) - 0.012), 0.05)], 0x33373a);
        }
        outward(Mat::STEEL, [at(u, -half(u), top(u)), at(v, -half(v), top(v)), at(v, half(v), top(v)), at(u, half(u), top(u))], 0xc6caca);
    }
    for o in [-1., 1.] {
        for m in [-0.6, -0.43, -0.26, -0.09, 0.09, 0.26, 0.43, 0.6] {
            for h in [0.42, 0.8] {
                let p = |e: f64, k: f64| at(m + e * 0.048, o * (half(m + e * 0.048) + 0.003), h + k * 0.016);
                outward(Mat::RUBBER, [p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], 0x1d2023);
            }
        }
    }
    let card = sign(b, &format!("Bowed gate card {}", notes.name), 256., 176., &|p| {
        p.set_fill_style(css(notes.ground));
        p.fill_rect(0., 0., 256., 176.);
        let [big, small] = notes.card;
        write(p, big, 128., 66., 58., 232., notes.ink);
        write(p, small, 128., 130., if notes.name == "free" { 58. } else { 34. }, 220., notes.ink);
    });
    for s in [-1., 1.] {
        let face = LONG * s;
        let yaw = if s > 0. { PI } else { 0. };
        let wide = half(LONG);
        outward(Mat::STEEL, [at(face, -wide, 0.05), at(face, wide, 0.05), at(face, wide, FRONT), at(face, -wide, FRONT)], 0xbfc3c3);
        // Window with the arrow or the disc, as on the turnstiles.
        b.box_(Mat::RUBBER, d + face, x, y + 0.8, 0.11, 0.12, 0.012, 0x121417);
        let lit = face + s * 0.009;
        if open(s) {
            const GREEN: u32 = 0x35e070;
            b.box_(Mat::LIGHT, d + lit, x + s * 0.026, y + 0.79, 0.015, 0.06, 0.006, GREEN);
            b.box_(Mat::LIGHT, d + lit, x + s * 0.004, y + 0.767, 0.06, 0.015, 0.006, GREEN);
            b.rod(Mat::LIGHT, at(lit, s * 0.02, 0.773), at(lit, -s * 0.03, 0.823), 0.008, GREEN, 0.);
        } else {
            b.rod(Mat::RED, at(lit - 0.003, 0., 0.8), at(lit + 0.003, 0., 0.8), 0.042, 0xffffff, 0.);
            b.box_(Mat::LIGHT, d + lit + s * 0.005, x, y + 0.8, 0.05, 0.013, 0.004, 0xffe9e4);
        }
        b.box_(Mat::STEEL, d + face, x, y + 0.915, 0.07, 0.03, 0.006, 0x7f8587);
        if let Some([big, small]) = notes.front {
            let print = sign(b, &format!("Bowed gate front {}", notes.name), 112., 512., &|p| {
                p.set_fill_style(css("#f3f5f6"));
                p.fill_rect(0., 0., 112., 512.);
                p.set_fill_style(css(if notes.name == "blue" { notes.ground } else { "#f3f5f6" }));
                p.fill_rect(5., 5., 102., 502.);
                let n = big.chars().count() as f64;
                for (i, c) in big.chars().enumerate() {
                    write(p, &c.to_string(), 56., 60. + 264. * (i as f64 + 0.5) / n, 78., 92., notes.ink);
                }
                for (i, c) in [small.chars().take(2).collect::<String>(), small.chars().skip(2).collect()].iter().enumerate() {
                    write(p, c, 56., 372. + 46. * i as f64, 40., 92., notes.ink);
                }
                write(p, "Airport", 56., 464., 22., 92., notes.ink);
            });
            b.box_(Mat::PAINT, d + face, x, y + 0.455, 0.126, 0.53, 0.008, 0x1f3f7c);
            b.face(print, d + face + s * 0.007, x, y + 0.455, 0.114, 0.518, yaw, WHITE, 0.);
        }
        // Reader on the slope, dark in a pale ring.
        let seat = |u: f64, lift: f64| {
            let k = (CROWN - FRONT) / (LONG - HEAD);
            at(s * (u + lift * k), 0., top(u) + lift)
        };
        b.rod(Mat::PAINT, seat(0.62, -0.004), seat(0.62, 0.007), 0.062, 0xd9dddc, 0.);
        b.rod(Mat::RUBBER, seat(0.62, 0.), seat(0.62, 0.01), 0.046, 0x252c38, 0.);
        // Card over the entry.
        b.box_(Mat::PAINT, d + s * 0.42, x, y + CROWN + 0.095, 0.21, 0.15, 0.01, 0xd9dcdc);
        b.box_(Mat::STEEL, d + s * 0.42, x, y + CROWN + 0.01, 0.12, 0.02, 0.03, 0x8d9294);
        b.face(card, d + s * 0.428, x, y + CROWN + 0.095, 0.204, 0.144, yaw, WHITE, 0.);
    }
    b.box_(Mat::GLASS, d, x, y + CROWN + 0.115, 0.012, 0.23, 0.7, 0xdfeae8);
    // Wings drawn back, so that the lanes are free.
    for (o, _) in [-1., 1.].into_iter().zip(wings).filter(|w| w.1) {
        let (near, edge) = (half(0.), 0.235);
        b.box_(Mat::GLASS, d, x + o * (near + edge) / 2., y + 0.79, edge - near, 1.12, 0.012, 0xdfeae8);
        b.rod(Mat::RUBBER, at(0., o * edge, 0.2), at(0., o * edge, 1.37), 0.012, 0x17191b, 0.);
        b.rod(Mat::PAINT, at(0., o * edge, 1.27), at(0., o * edge, 1.35), 0.014, 0xe2c21f, 0.);
        b.box_(Mat::RUBBER, d, x + o * (edge - 0.012), y + 0.2, 0.05, 0.022, 0.03, 0x17191b);
    }
}
