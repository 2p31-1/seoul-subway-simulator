//! Attachments for the KfG houses seen through the acoustic screen.
//! Reuse the existing window, outdoor unit, stairhead and tank boxes.
use super::{Batch, Frame, Lod, Mat, Material, Surfaces, Villa, cable, canvas_map, css, drum};
use crate::js;
use crate::scene::geometry::random;
use std::sync::Arc;

const FRAME: u32 = 0xd1d2c7;
const METAL: u32 = 0x7e837e;
const DARK: u32 = 0x484d49;
const PIPE: u32 = 0x7e5542;

// Match sangbong_villas.rs without consuming a single host RNG value.
// Height is the generated floor count × 2.8 m plus the raised ground floor.
// Only these two houses draw a tank colour before choosing their AC sites.
fn equipment(v: &Villa) -> bool {
    matches!(v.metres, 3230 | 3768)
}

pub(super) fn outdoor_units(v: &Villa, mut visit: impl FnMut(f64, f64)) {
    let rng = random(f64::from(v.metres) * 7919.);
    rng.next();
    if equipment(v) {
        rng.next();
    }
    for floor in 0..((v.height - 0.4) / 2.8).round() as usize {
        if rng.next() < 0.4 {
            visit((rng.next() - 0.5) * v.width * 0.6, 0.9 + floor as f64 * 2.8);
        }
    }
}

pub(super) fn details(v: &Villa, b: &Batch, lod: Lod) {
    outdoor_units(v, |u, y| {
        let at = v.point(b, u, y, 0.);
        condenser(&Frame::new(b, at, v.yaw), lod);
    });
    if equipment(v) {
        let cap = v.point(b, -0.25 * v.width, v.height, 0.6 * v.depth);
        tank(&Frame::new(b, cap, v.yaw), lod);
        let entry = v.point(b, 0.22 * v.width, v.height, 0.62 * v.depth - 1.5);
        stairhead(&Frame::new(b, entry, v.yaw), lod);
    }
    // Dark vertical runs in the two outer piers, DRWXtPhUCZU at 390 s.
    // Positions centre the runs between bays. Pipe type is inferred.
    if v.metres == 3768 {
        for side in [-1., 1.] {
            let foot = v.point(b, side * 8.22, 0., 0.);
            downpipe(&Frame::new(b, foot, v.yaw), lod, v.height);
        }
    }
}

struct Grille(Mat);
fn fan(kit: &Surfaces) -> Mat {
    kit.memo
        .peek(|| {
            // A single opaque panel across all houses. The thin rings sit in
            // front of the shaded blades and merge into grey at lower mip levels.
            let map = canvas_map(192., 192., |p, w, h| {
                p.set_fill_style(css("#e9e9df"));
                p.fill_rect(0., 0., w, h);
                p.translate(w / 2., h / 2.);
                let disc = |r, tint| {
                    p.set_fill_style(css(tint));
                    p.begin_path();
                    p.arc(0., 0., r, 0., 2. * js::PI);
                    p.fill();
                };
                disc(94., "#a7aaa2");
                disc(89., "#313839");
                for _ in 0..3 {
                    p.set_fill_style(css("#5d6866"));
                    p.begin_path();
                    p.move_to(0., 0.);
                    p.line_to(23., -58.);
                    p.line_to(62., -57.);
                    p.line_to(79., -22.);
                    p.line_to(21., -7.);
                    p.close_path();
                    p.fill();
                    p.rotate(2. * js::PI / 3.);
                }
                p.set_line_width(1.8);
                p.set_stroke_style(css("#b7bcb5"));
                for r in 2..13 {
                    p.begin_path();
                    p.arc(0., 0., r as f64 * 7., 0., 2. * js::PI);
                    p.stroke();
                }
                for _ in 0..12 {
                    p.begin_path();
                    p.move_to(0., 0.);
                    p.line_to(0., 89.);
                    p.stroke();
                    p.rotate(js::PI / 6.);
                }
                disc(19., "#797f7a");
                disc(15., "#d8dbcf");
            });
            Grille(kit.set(
                "alley-condenser-grille",
                Material {
                    map: Some(Arc::new(map)),
                    roughness: 0.68,
                    ..Material::standard()
                },
            ))
        })
        .0
}

// Existing 850 × 600 × 340 mm body. The fan occupies the left two thirds.
// DRWXtPhUCZU 375 s and Singil O2w-twbAeRQ 504 s. Diameter estimated.
pub(super) fn condenser(f: &Frame<'_>, lod: Lod) {
    f.panel(fan(&f.batch.kit), -0.122, 0., 0.394, 0.513, 0.513, 0xe9eae2);
    for x in [-0.306, 0.306] {
        f.block(x, -0.319, 0.206, 0.046, 0.039, 0.412, METAL);
        if lod == Lod::Near {
            f.block(x, -0.256, 0.026, 0.052, 0.548, 0.04, METAL);
            cable(f, &[[x, -0.514, 0.033], [x, -0.333, 0.318]], 0.024, METAL);
        }
    }
    if lod == Lod::Mid {
        return;
    }
    f.block(0., 0.297, 0.217, 0.864, 0.021, 0.375, FRAME);
    // Shallow tray below the casing, draining inside the right bracket.
    f.block(0., -0.304, 0.22, 0.859, 0.012, 0.357, 0x939c96);
    f.block(0., -0.291, 0.399, 0.859, 0.034, 0.012, 0xb9bbb1);
    cable(
        f,
        &[[0.23, -0.307, 0.297], [0.23, -0.365, 0.297], [0.23, -0.526, 0.019]],
        0.021,
        0xaaa795,
    );
    f.face(0.174, 0., 0.393, 0.007, 0.565, METAL);
    for i in 0..8 {
        f.face(0.288, -0.184 + 0.024 * i as f64, 0.393, 0.14, 0.009, DARK);
    }
    for y in [-0.174, -0.093] {
        cable(
            f,
            &[
                [0.411, y, 0.215],
                [0.49, y, 0.215],
                [0.532, y + 0.047, 0.167],
                [0.532, y + 0.047, 0.013],
            ],
            0.028,
            0xb2aa94,
        );
    }
    f.block(0.532, -0.084, 0.016, 0.089, 0.17, 0.028, FRAME);
}

pub(super) fn downpipe(f: &Frame<'_>, lod: Lod, height: f64) {
    // Short stand-offs bridge the edge of the 90 mm floor band.
    drum(f, 0., height / 2., 0.15, 0.083, height - 0.3, PIPE);
    cable(
        f,
        &[[0., height - 0.15, 0.15], [0., height, 0.087], [0., height, -0.04]],
        0.077,
        PIPE,
    );
    if lod == Lod::Near {
        f.block(0., height - 0.159, 0.144, 0.152, 0.122, 0.135, 0x72574b);
        f.block(0., height - 0.102, 0.144, 0.172, 0.021, 0.156, 0x8d7364);
        for floor in 0..((height - 0.4) / 2.8).round() as usize {
            let y = 1.05 + floor as f64 * 2.8;
            drum(f, 0., y, 0.15, 0.102, 0.049, 0x5c443c);
            f.block(0., y, 0.063, 0.041, 0.03, 0.121, METAL);
        }
        cable(f, &[[0., 0.17, 0.15], [0., 0.084, 0.222], [0., 0.084, 0.29]], 0.075, PIPE);
    }
}

// Existing rectangular rooftop enclosure, not an extra round tank. The
// inspection cap, bands and supply run are estimates. No brand markings.
pub(super) fn tank(f: &Frame<'_>, lod: Lod) {
    f.block(0., 1.716, 0., 1.652, 0.038, 1.652, 0x858e88);
    drum(f, -0.206, 1.76, 0.143, 0.39, 0.064, 0x626b64);
    for x in [-0.59, 0.59] {
        f.block(x, 0.127, 0., 0.146, 0.155, 1.68, 0x797b78);
    }
    if lod == Lod::Near {
        for y in [0.41, 0.94, 1.47] {
            f.block(0., y, 0.803, 1.61, 0.026, 0.018, METAL);
            for x in [-0.803, 0.803] {
                f.block(x, y, 0., 0.019, 0.026, 1.61, METAL);
            }
        }
        cable(
            f,
            &[
                [0.468, 1.55, 0.79],
                [0.468, 1.55, 0.932],
                [0.468, 1.463, 1.006],
                [0.468, 0.051, 1.006],
            ],
            0.047,
            0xe0dcc8,
        );
        f.block(-0.207, 1.806, 0.142, 0.135, 0.031, 0.031, DARK);
    }
}

pub(super) fn stairhead(f: &Frame<'_>, lod: Lod) {
    // Front of the 3 m stairhead, not the 3 m square roof opening.
    f.block(0., 2.437, -1.5, 3.22, 0.087, 3.22, 0x9d9e92);
    f.block(-0.43, 1.071, 0.038, 0.914, 2.026, 0.068, DARK);
    f.face(-0.43, 1.071, 0.075, 0.83, 1.96, 0x778a81);
    f.block(-0.43, 2.178, 0.197, 1.2, 0.052, 0.48, METAL);
    if lod == Lod::Near {
        f.block(-0.124, 1.09, 0.107, 0.087, 0.19, 0.051, FRAME);
        f.block(0.753, 1.827, 0.036, 0.57, 0.46, 0.07, METAL);
        for i in 0..7 {
            f.face(0.753, 1.673 + i as f64 * 0.052, 0.074, 0.492, 0.027, DARK);
        }
        f.block(-0.43, 0.10, 0.145, 1.024, 0.102, 0.303, 0x9d998e);
    }
}
