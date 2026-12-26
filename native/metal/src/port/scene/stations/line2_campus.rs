//! src/scene/stations/line2-campus.ts
use super::line2_elevated::{guide, machine, tidy};
use super::line2_finish::{Tile, finish};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, Material, Side, mat};
use crate::scene::board_sizes::hang_board;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::open_station::Apron;
use crate::scene::signs::Signs;
use std::sync::Arc;

const PALE: u32 = 0xe9e8e3;
const DARK: u32 = 0x2a2826;
const BRICK: u32 = if crate::material::WEB_LOOK { 0xfff0cb } else { 0xffffff };

/// Daylight behind the windows of the road side. A camera set for the lamps
/// sees them burnt out, with the street faint behind. Only its inner face
/// shows. The world sets the colour with the hour.
pub const WINDOW_GLARE: Mat = mat("campus-window-glare");

/// Hanyang University. A white panel ceiling hangs over both platforms and
/// beige brick covers the walls. Only the road side has windows.
/// x(u) runs inwards from the wall. See docs/seoul-elevated-platforms.md.
pub fn campus_platforms(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, access: f64) {
    let a = st.d - st.half;
    let z = st.d + st.half;
    let c = f + 3.02;
    let pitch = 5.;
    let tile = if crate::material::WEB_LOOK { finish(&b.kit, Tile::Glazed) } else { super::survey_rest::campus_bricks(b) };
    let panel = finish(&b.kit, Tile::Panels);
    if !b.kit.has(WINDOW_GLARE) {
        let light = b.kit.material(Mat::LIGHT).plain_copy();
        b.kit.set("campus-window-glare", Material { transparent: true, opacity: 0.6, depth_write: false, ..light });
        b.kit.edit(WINDOW_GLARE, false, |m| m.side = Side::Front);
    }
    let from = access - 6.2;
    let to = access + 7.;
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let w = right - left;
        let mid = w / 2.;
        let front = w - 0.12;
        let x = |u: f64| wall - s * u;
        let road = s * b.course.dir < 0.;
        let face = |p: f64, q: f64, low: f64, high: f64| {
            b.sweep(tile, p, q, &[P(x(0.16), low), P(x(0.16), high)], BRICK, Tile::Glazed.repeat(), 3.2)
        };
        b.sweep(Mat::RUBBER, a, z, &[P(x(0.18), f), P(x(0.18), f + 0.1)], DARK, 1., 3.2);
        if road {
            face(a, z, f + 0.1, f + 1.04);
            face(a, z, f + 2.18, c);
            b.sweep(Mat::BASE, a, z, &[P(x(0.18), f + 1.02), P(x(0.18), f + 1.07), P(x(0.), f + 1.07)], 0x3b3733, 1., 3.2);
            b.sweep(Mat::BASE, a, z, &[P(x(0.18), f + 2.2), P(x(0.18), f + 2.13), P(x(0.), f + 2.13)], 0x3b3733, 1., 3.2);
            b.sweep(Mat::BASE, a, z, &[P(x(0.09), f + 1.5), P(x(0.09), f + 1.57)], 0x3b3733, 1., 3.2);
        } else {
            face(a, z, f + 0.1, c);
        }
        // The ceiling opens over the flight that climbs to the ticket hall.
        let ceiling = |p: f64, q: f64, l: f64, r: f64| b.sweep(panel, p, q, &[P(x(l), c), P(x(r), c)], PALE, Tile::Panels.repeat(), 3.2);
        ceiling(a, from, 0.1, front);
        ceiling(to, z, 0.1, front);
        ceiling(from, to, 0.1, mid - 1.17);
        ceiling(from, to, mid + 1.17, front);
        for u in [mid - 1.17, mid + 1.17] {
            b.sweep(Mat::BASE, from, to, &[P(x(u), c), P(x(u), 6.57)], 0xdcdad2, 1., 3.2);
        }
        b.box_(Mat::BASE, from, x(mid), (c + 6.57) / 2., 2.34, 6.57 - c, 0.08, 0xdcdad2);
        b.sweep(Mat::BASE, a, z, &[P(x(front), c), P(x(front), c + 0.42)], 0x53534f, 1., 3.2);
        // Brick cheeks under the flight, cut off by the ceiling.
        let base = st.d - 7.8;
        let slope = (7.62 - f) / 14.4;
        let knee = base + (c - f) / slope;
        let end = base + 14.4;
        for u in [mid - 1.13, mid + 1.13] {
            let p = |d: f64, y: f64| b.coord(d, x(u), y);
            b.quad(tile, p(base, f), p(base, f + 0.02), p(knee, c), p(knee, f), BRICK, Tile::Glazed.repeat());
            b.quad(tile, p(knee, f), p(knee, c), p(end, c), p(end, f), BRICK, Tile::Glazed.repeat());
        }
        b.box_(Mat::BASE, end + 0.05, x(mid), (f + c) / 2., 2.34, c - f, 0.1, 0xd8c7a8);
        let n = js::round((z - a) / pitch);
        for i in js::range_to(0., n) {
            let d = a + i * pitch;
            let near = js::abs(d - access);
            if road {
                // Stone pilasters divide the windows of the road side.
                b.box_(Mat::BASE, d, x(0.2), (f + c) / 2., 0.16, c - f, 0.62, 0xdad8d1);
                b.box_(Mat::RUBBER, d, x(0.21), f + 0.06, 0.16, 0.12, 0.64, DARK);
            }
            if near > 11. && near < 48. && i % 2. == 0. {
                b.pole(Mat::PAINT, d, x(1.55), (f + c) / 2., 0.41, c - f, 0xe9ebe7);
                for k in (0..6).map(|k| f64::from(k) * js::PI / 3. + 0.26) {
                    b.box_(Mat::STEEL, d + js::cos(k) * 0.408, x(1.55 + js::sin(k) * 0.408), (f + c) / 2., 0.012, c - f, 0.012, 0xa9b1af);
                }
                for y in [0.75, 1.5, 2.25] {
                    b.pole(Mat::STEEL, d, x(1.55), f + y, 0.413, 0.012, 0x9ba5a3);
                }
                b.pole(Mat::CHROME, d, x(1.55), f + 0.08, 0.425, 0.16, 0xb9bcb8);
                b.face(Mat::SHADOW, d, x(1.55), f + 0.03, 1.7, 1.7, 0., WHITE, -HALF);
            }
            if i == n {
                continue;
            }
            let m = d + pitch / 2.;
            let clear = js::abs(m - access) > 9.;
            if road {
                b.face(WINDOW_GLARE, m, x(0.03), f + 1.6, pitch, 1.06, -s * HALF, WHITE, 0.);
                for j in (1..4).map(f64::from) {
                    b.box_(Mat::BASE, d + j * pitch / 4., x(0.1), f + 1.6, 0.1, 1.08, if j == 2. { 0.1 } else { 0.07 }, 0x3b3733);
                }
            }
            // A row of lamps runs beside the door heads, one every 2.5 m.
            // Half as many lie across the platform. Both spacings were worked
            // out from blog photograph 222833612899-18.
            let lamp = |d: f64, u: f64, across: bool| {
                let size = |w: f64, l: f64| if across { (l, w) } else { (w, l) };
                let (w, l) = size(0.28, 1.2);
                b.box_(Mat::LAMP, d, x(u), c - 0.012, w, 0.03, l, 0xeef3f4);
                let (w, l) = size(0.35, 1.28);
                b.box_(Mat::STEEL, d, x(u), c - 0.006, w, 0.016, l, 0xc5c6c2);
            };
            if clear || front - 0.72 > mid + 1.4 {
                lamp(m - pitch / 4., front - 0.72, false);
                lamp(m + pitch / 4., front - 0.72, false);
            }
            if clear {
                lamp(m + pitch / 2., mid - 0.25, true);
            }
            if clear {
                // Round air vents, and a loudspeaker high on the tiles.
                let u = if i % 2. == 0. { mid + 0.55 } else { 0.95 };
                for (r, drop, color) in [(0.23, 0.012, 0xd3d1ca), (0.18, 0.02, 0x6d6b67), (0.13, 0.027, 0xcfcdc6), (0.07, 0.033, 0x5c5a57)] {
                    b.pole(Mat::BASE, m + 0.6, x(u), c - drop / 2., r, drop, color);
                }
                if i % 4. == 0. {
                    b.box_(Mat::RUBBER, m, x(0.28), c - 0.3, 0.2, 0.27, 0.2, 0x2f2e2c);
                    b.box_(Mat::STEEL, m, x(0.19), c - 0.3, 0.06, 0.08, 0.05, 0x8d8f8c);
                }
            }
            if !clear {
                continue;
            }
            // A hydrant cabinet and an extinguisher stand just past each name board.
            if i % 4. == 2. {
                tidy(b, m - 1.2, &|u| x(u + 0.08), f, 1.);
            }
            if i % 4. == 1. {
                name_wall(b, labels, m, &x, s, f, s != st.side);
            } else if i % 8. == 2. {
                hang_board(b, st, labels.led, m, x(3.6), f - 0.12, c - 0.1, 0.);
            } else if i % 8. == 6. {
                guide(b, labels, m, &x, &|_| c, f - 0.12);
            } else if i % 8. == 7. {
                machine(b, m, &|u| x(u + 0.1), f, 1.);
            }
        }
    }
}

/// Screen doors of the campus platforms, from blog photograph 222833612899-18:
/// dark panes without a rail, one line of advice with three round notices, and
/// pale stone with black triangles in front of each doorway.
pub fn campus_pane(b: &Batch, d: f64, x: f64, s: f64, f: f64, length: f64) {
    if length > 0.95 {
        b.face(advice(b), d, x + s * 0.0145, f + 1.1, 0.92, 0.115, s * HALF, WHITE, 0.);
    }
}
/// Poster on the upper half of a fixed pane.
pub fn campus_poster(b: &Batch, print: Mat, d: f64, x: f64, s: f64, f: f64) {
    b.box_(Mat::STEEL, d, x, f + 1.66, 0.04, 1.02, 1.02, 0xc3c7c7);
    b.face(print, d, x + s * 0.0215, f + 1.66, 0.96, 0.96, s * HALF, WHITE, 0.);
}
/// Red disc by the edge of a leaf, at the height of a hand.
pub fn campus_leaf(leaf: &Batch, d: f64, x: f64, s: f64, f: f64) {
    leaf.face(stay_clear(leaf), d, x + s * 0.0165, f + 1.24, 0.115, 0.115, s * HALF, WHITE, 0.);
}
/// Rounded notice on the leaves of the raised stations of Line 2 (Seongsu,
/// photographed in 2022).
pub fn gap_pill(leaf: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let pill = print(leaf, "gap-pill", 512., 152., |p, w, h| {
        p.set_fill_style(css("#2a2730"));
        p.begin_path();
        p.round_rect(0., 0., w, h, 72.);
        p.fill();
        p.set_fill_style(css("#f3c332"));
        p.begin_path();
        p.move_to(84., 28.);
        p.line_to(138., 120.);
        p.line_to(30., 120.);
        p.close_path();
        p.fill();
        p.set_fill_style(css("#24272c"));
        p.fill_rect(79., 58., 10., 32.);
        p.fill_rect(79., 97., 10., 10.);
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_fill_style(css("#f3c332"));
        for (text, y, size) in [("발빠짐 주의!", 60., 58.), ("Mind the gap", 112., 28.)] {
            p.set_font(Font::new(station_font(false, text), 700, size));
            p.fill_text(text, 322., y, 320.);
        }
    });
    leaf.face(pill, d, x + s * 0.0165, f + 1.4, 0.6, 0.178, s * HALF, WHITE, 0.);
}
pub fn campus_doorway(b: &Batch, d: f64, edge: f64, s: f64, f: f64, width: f64) {
    // The tactile strip ends 0.94 m from the edge.
    let (near, far) = (edge + s * 0.94, edge + s * 1.24);
    let half = width / 2. + 0.2;
    b.sweep(finish(&b.kit, Tile::Campus), d - half, d + half, &[P(near, f + 0.004), P(far, f + 0.004)], 0xb9bcbe, Tile::Campus.repeat(), 2.);
    let arrow = |at: f64, base: f64, tip: f64| {
        let p = |v: f64, x: f64| b.coord(at + v, x, f + 0.007);
        b.quad(Mat::BASE, p(-0.14, base), p(-0.004, tip), p(0.004, tip), p(0.14, base), 0x34343a, 1.);
    };
    for o in [-1., 1.] {
        arrow(d + o * (half - 0.16), far - s * 0.03, near + s * 0.03);
    }
    arrow(d, near + s * 0.03, far - s * 0.03);
}
/// Transparent print, drawn when the first door asks for it.
pub fn print(b: &Batch, name: &'static str, w: f64, h: f64, draw: fn(&Pen, f64, f64)) -> Mat {
    if !b.kit.has(mat(name)) {
        let map = Some(Arc::new(canvas_map(w, h, draw)));
        b.kit.set(name, Material { map, roughness: 0.5, transparent: true, depth_write: false, ..Material::standard() });
    }
    mat(name)
}
fn advice(b: &Batch) -> Mat {
    print(b, "campus-advice", 1024., 128., |p, _, h| {
        p.set_text_align(Align::Left);
        p.set_text_baseline(Baseline::Middle);
        p.set_fill_style(css("#e9ecec"));
        let text = "무리하게 타지 마세요. 다칠 수 있습니다.";
        p.set_font(Font::new(station_font(false, text), 600, 40.));
        p.fill_text(text, 12., h / 2., 640.);
        for x in [724., 834.] {
            forbid(p, x, h / 2., 44.);
        }
        p.set_fill_style(css("#f2c521"));
        p.begin_path();
        p.move_to(950., 20.);
        p.line_to(1004., 108.);
        p.line_to(896., 108.);
        p.close_path();
        p.fill();
        p.set_fill_style(css("#24272c"));
        p.fill_rect(945., 48., 10., 32.);
        p.fill_rect(945., 87., 10., 10.);
    })
}
fn stay_clear(b: &Batch) -> Mat {
    print(b, "campus-stay-clear", 128., 128., |p, w, h| forbid(p, w / 2., h / 2., 58.))
}
/// White disc, red ring and bar over a hand.
fn forbid(p: &Pen, x: f64, y: f64, r: f64) {
    let disc = |r: f64, color: &str| {
        p.set_fill_style(css(color));
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        p.fill();
    };
    disc(r, "#f4f4f2");
    disc(r * 0.94, "#cf2f3b");
    disc(r * 0.7, "#f4f4f2");
    p.set_fill_style(css("#2b2d30"));
    p.fill_rect(x - r * 0.24, y - r * 0.08, r * 0.48, r * 0.46);
    for i in 0..4 {
        p.fill_rect(x - r * 0.24 + r * 0.128 * i as f64, y - r * 0.46, r * 0.096, r * 0.42);
    }
    p.set_stroke_style(css("#cf2f3b"));
    p.set_line_width(r * 0.17);
    p.begin_path();
    p.move_to(x - r * 0.56, y - r * 0.56);
    p.line_to(x + r * 0.56, y + r * 0.56);
    p.stroke();
}

#[allow(clippy::too_many_arguments)]
fn name_wall(b: &Batch, labels: &Signs, d: f64, x: &dyn Fn(f64) -> f64, s: f64, f: f64, far: bool) {
    let (width, height) = labels.plaque.as_ref().map_or((3.4, 0.68), |p| (p.width, p.height));
    b.box_(Mat::PAINT, d, x(0.21), f + 1.62, 0.05, 0.2, width + 0.04, 0x1d6f46);
    b.face(labels.name_for(far), d, x(0.245), f + 1.62, width, height, -s * HALF, WHITE, 0.);
    // Stainless benches: square posts, a rail under the seat and brushed
    // panels set back between them. A taller locker for the escape ladder
    // stands at one end. Yellow tape marks its corners.
    let framed = |mid: f64, length: f64, depth: f64, height: f64, bays: usize| {
        let (front, bay) = (0.2 + depth, length / bays as f64);
        for i in 0..=bays {
            let post = mid - length / 2. + i as f64 * bay;
            for u in [0.23, front - 0.02] {
                b.box_(Mat::STEEL, post, x(u), f + height / 2., 0.045, height, 0.045, 0xe3e6e6);
            }
        }
        for h in [0.09, height - 0.07] {
            b.box_(Mat::STEEL, mid, x(front - 0.02), f + h, 0.035, 0.035, length, 0xdfe2e2);
        }
        for i in 0..bays {
            let at = mid - length / 2. + (i as f64 + 0.5) * bay;
            b.box_(Mat::BASE, at, x(front - 0.05), f + height / 2., 0.012, height - 0.2, bay - 0.05, 0x9da19f);
        }
        b.box_(Mat::STEEL, mid, x(0.21 + depth / 2.), f + height - 0.012, depth + 0.05, 0.024, length + 0.06, 0xf0f2f2);
    };
    framed(d + 0.3, 2.3, 0.46, 0.45, 3);
    framed(d - 1.24, 0.72, 0.52, 0.61, 1);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d - 1.24 + k * 0.34, x(0.757), f + 0.6, 0.006, 0.05, 0.09, 0xe4c524);
    }
    b.box_(Mat::PAINT, d - 1.24, x(0.743), f + 0.42, 0.005, 0.13, 0.5, 0xeeeeea);
    b.box_(Mat::PAINT, d - 1.24, x(0.747), f + 0.42, 0.004, 0.06, 0.42, 0xb8322a);
    b.face(Mat::SHADOW, d - 0.1, x(0.55), f + 0.026, 1.1, 3.6, 0., WHITE, -HALF);
}
