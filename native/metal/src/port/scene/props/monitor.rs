//! Driver's view of the platform under the stop indicator.
use super::*;
use crate::canvas::{Pen, canvas_map, hex};
use crate::material::{Surfaces, mat};
use crate::texture::Texture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    Single,
    Dual,
    Quad,
    /// One active channel and three unused blue inputs.
    Spare,
    /// Two rows of five door-monitoring cells for a ten-car formation.
    Cars,
}

fn phase(open: f64) -> u8 {
    // Preserve a visible gap for partially open doors, even near closure.
    if open >= 0.999 {
        4
    } else if open > 0.0001 {
        1 + (open * 3.) as u8
    } else {
        0
    }
}

fn screen_name(seed: u32, split: Split) -> String {
    format!("platform-monitor-{seed}-{split:?}")
}

/// A sketch in camera coordinates. Door leaves slide into the fixed panes.
/// The floor lines, overhead light strip and mullions share a vanishing point.
fn camera(p: &Pen, channel: usize, open: f64) {
    let polygon = |color: u32, points: &[(f64, f64)]| {
        p.set_fill_style(hex(color));
        p.begin_path();
        p.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            p.line_to(x, y);
        }
        p.close_path();
        p.fill();
    };
    p.save();
    p.begin_path();
    p.rect(0., 0., 160., 120.);
    p.clip();
    if channel % 2 == 1 {
        p.translate(160., 0.);
        p.scale(-1., 1.);
    }
    p.set_fill_style(hex(0x76858a));
    p.fill_rect(0., 0., 160., 120.);
    let eye = if channel < 2 { (102., 40.) } else { (85., 32.) };
    let scale = |x: f64, y: f64, t: f64| (eye.0 + (x - eye.0) * t, eye.1 + (y - eye.1) * t);
    polygon(0x36434d, &[(0., 0.), (160., 0.), (160., 12.), eye, (0., 7.)]);
    polygon(0xb2b9b6, &[(0., 120.), (160., 120.), (160., 84.), eye, (0., 77.)]);
    polygon(0xe3e7d9, &[(26., 0.), (47., 0.), eye]);
    polygon(0x535e61, &[(0., 72.), eye, (0., 79.)]);
    polygon(0xe3be56, &[(0., 88.), eye, (0., 103.)]);
    polygon(0x4c595a, &[(30., 120.), eye, (33., 120.)]);
    for i in (0..6).rev() {
        let t = 1. / (1. + i as f64 * 0.92);
        let next = t / (1. + t * 0.92);
        // Perspective along the glazing, from the nearest post to the next.
        let strip = |a: f64, b: f64, lo: f64, hi: f64, c: u32| {
            let u = |offset| t + (next - t) * offset;
            polygon(
                c,
                &[
                    scale(-9., lo, u(a)),
                    scale(-9., lo, u(b)),
                    scale(-9., hi, u(b)),
                    scale(-9., hi, u(a)),
                ],
            );
        };
        strip(0., 1., -5., 80., 0x263643);
        strip(0., 1., 0., 10., 0xc0cccd);
        strip(0., 1., 10., 13., 0x598581);
        strip(0.08, 0.92, 14., 78., 0x16242c);
        for sign in [-1., 1.] {
            let a = 0.5 + sign * open * 0.39;
            let b = a + sign * 0.39;
            strip(a, b, 14., 78., 0x87a4a9);
            strip(a + sign * 0.038, b - sign * 0.038, 18., 62., 0x405d67);
            strip(a, b, 49., 52., 0xaec2c2);
            strip(a, a + sign * 0.032, 14., 78., 0xd4d5cb);
        }
        strip(0., 0.055, -5., 80., 0xe2e2d7);
        strip(0.39, 0.57, 6., 9., if open > 0. { 0xfcb94f } else { 0xb0cfbc });
        polygon(
            0x788485,
            &[
                scale(-9., 105., t),
                scale(159., 120., t),
                scale(159., 121., t),
                scale(-9., 106., t),
            ],
        );
        polygon(
            0x39444e,
            &[
                scale(150., -4., t),
                scale(158., -4., t),
                scale(158., 83., t),
                scale(150., 83., t),
            ],
        );
        polygon(
            0xd5ded9,
            &[
                scale(151., -4., t),
                scale(155., -4., t),
                scale(155., 83., t),
                scale(151., 83., t),
            ],
        );
    }
    p.restore();
    // Camera identifiers are strokes so no text shaping or font loading occurs.
    p.set_fill_style(hex(0x122027));
    p.fill_rect(3., 4., 19., 10.);
    p.set_fill_style(hex(0xe6f5e8));
    for n in 0..=channel {
        p.fill_rect(6. + 4. * n as f64, 6., 2., 6.);
    }
}

fn picture(seed: u32, split: Split, step: u8) -> Arc<Texture> {
    let (cols, rows) = match split {
        // Samseong outer platform, 3240 and 3246 s. The colour pattern
        // follows the simulated doors. No operating status codes are inferred.
        Split::Cars => {
            return Arc::new(canvas_map(320., 220., |p, _, _| {
                p.set_fill_style(hex(0xf1edda));
                p.fill_rect(0., 0., 320., 220.);
                p.set_fill_style(hex(0x282c34));
                p.fill_rect(206., 8., 103., 25.);
                p.set_fill_style(hex(if step > 0 { 0xe04a36 } else { 0x245798 }));
                p.fill_rect(8., 8., 192., 25.);
                for n in 0..10 {
                    let x = 10. + (n % 5) as f64 * 61.;
                    let y = 45. + (n / 5) as f64 * 83.;
                    p.set_fill_style(hex(0x77d95c));
                    p.fill_rect(x, y, 55., 70.);
                    p.set_fill_style(hex(0xe04332));
                    p.fill_rect(x, y, 55., 8. * step as f64);
                    p.set_fill_style(hex(0x3d894a));
                    for j in 0..4 {
                        p.fill_rect(x + 4. + 13. * j as f64, y + 50., 8., 12.);
                    }
                }
            }));
        }
        Split::Single => (1, 1),
        Split::Dual => (2, 1),
        Split::Quad | Split::Spare => (2, 2),
    };
    Arc::new(canvas_map(320., 240., |p, w, h| {
        p.set_fill_style(hex(0x0e1418));
        p.fill_rect(0., 0., w, h);
        let dx = w / cols as f64;
        let dy = h / rows as f64;
        for i in 0..cols * rows {
            if split == Split::Spare && i != 0 {
                p.set_fill_style(hex(0x114be3));
                p.fill_rect((i % cols) as f64 * dx + 1., (i / cols) as f64 * dy + 1., dx - 2., dy - 2.);
                continue;
            }
            p.save();
            p.translate((i % cols) as f64 * dx + 1., (i / cols) as f64 * dy + 1.);
            p.scale((dx - 2.) / 160., (dy - 2.) / 120.);
            camera(p, (i + (seed & 1) as usize * 2) % 4, step as f64 / 4.);
            p.restore();
        }
    }))
}

/// Call with the two consecutive door fractions for this physical monitor.
/// Only the screen texture changes. A remote, unloaded station owns no image.
pub fn update_cctv(kit: &Surfaces, seed: u32, split: Split, previous_open: f64, open: f64) -> bool {
    let step = phase(open);
    if phase(previous_open) == step {
        return false;
    }
    let key = mat(&screen_name(seed, split));
    if !kit.has(key) {
        return false;
    }
    let map = picture(seed, split, step);
    kit.edit(key, false, |m| m.map = Some(map));
    true
}

/// Centre p of a compact case, facing +Z. Use a stable seed unique to the
/// station, track and screen so two platforms can show different door states.
/// Local extents x ±.26, y ±.18, z -.17 to +.09. No supporting pole included.
///
/// Seoul Line 6 communications design, p.16, documents pairs of 20-inch
/// monitors and four-way splitters. The 4:3 picture is 406 × 305 mm.
/// https://www.codil.or.kr/filebank/construction/SP/CIGCSP510201/CIGCSP510201.pdf#page=16
/// The flat replacement case, sunshade, clamp and wiring are estimates.
/// This is not the 42-inch wall/ceiling installation on later routes.
pub fn cctv(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, split: Split, open: f64) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let case = if seed & 1 == 0 { 0x393e40 } else { 0x474e54 };
    let screen = feed(b, seed, split, open);
    f.block(0., 0., 0., 0.492, 0.344, 0.084, case);
    f.block(0., 0., -0.103, 0.075, 0.104, 0.124, 0x535b5f);
    f.block(0., 0.175, 0.019, 0.52, 0.010, 0.142, 0x252a2d);
    f.face(0., 0., 0.043, 0.47, 0.331, 0x121619);
    f.panel(screen, 0., 0.003, 0.044, 0.406, 0.305, 0xffffff);
    for side in [-1., 1.] {
        f.block(side * 0.249, 0.029, 0.016, 0.009, 0.288, 0.131, 0x262c30);
    }
    if lod == Lod::Near {
        // Bent-metal frame, controls, hinges and fasteners.
        f.block(0., -0.172, 0.005, 0.503, 0.012, 0.091, 0x373e42);
        f.block(0., 0.166, 0.086, 0.516, 0.009, 0.007, 0x181c20);
        f.block(0., 0., -0.052, 0.219, 0.21, 0.023, 0x2c3235);
        f.block(0., 0., -0.161, 0.112, 0.148, 0.015, 0x707879);
        for s in [-1., 1.] {
            for h in [-0.139, 0.139] {
                f.face(s * 0.227, h, 0.0445, 0.008, 0.008, 0x858988);
                f.face(s * 0.227, h, 0.045, 0.005, 0.0015, 0x202325);
            }
            f.block(s * 0.13, 0., -0.049, 0.016, 0.225, 0.014, 0x767c7d);
            f.block(s * 0.238, -0.137, 0.044, 0.009, 0.03, 0.007, 0x868d91);
            f.block(s * 0.137, -0.166, 0.043, 0.044, 0.012, 0.008, 0x626669);
            for n in 0..5 {
                f.face(s * 0.218, 0.039 - n as f64 * 0.016, 0.0445, 0.014, 0.004, 0x404a4d);
            }
        }
        f.panel(Mat::LIGHT, 0.206, -0.155, 0.045, 0.005, 0.003, 0x93ed85);
        // Short hanging service loop, led back to the rear clamp.
        f.block(0.175, -0.086, -0.052, 0.027, 0.022, 0.026, 0x23262a);
        let cable = [
            f.at(0.175, -0.086, -0.062),
            f.at(0.164, -0.134, -0.086),
            f.at(0.125, -0.152, -0.106),
            f.at(0.077, -0.137, -0.13),
            f.at(0.034, -0.04, -0.145),
        ];
        for pair in cable.windows(2) {
            b.rod(Mat::BASE, pair[0], pair[1], 0.005, 0x181b1f, 0.);
        }
    }
    v3(0.52, 0.36, 0.26)
}

pub(super) fn feed(b: &Batch, seed: u32, split: Split, open: f64) -> Mat {
    let name = screen_name(seed, split);
    let screen = mat(&name);
    if !b.kit.has(screen) {
        b.kit.sign(&name, &picture(seed, split, phase(open)), 0.96);
    }
    b.own_sign(screen);

    screen
}
