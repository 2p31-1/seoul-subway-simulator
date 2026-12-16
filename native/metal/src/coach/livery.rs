//! Heights in railhead metres. Cut the belt at each jamb and repeat its
//! profile on the recessed leaf rather than painting across the opening.
use super::{Mesh, Model, Plane};

pub(super) const INOX: u32 = 84 << 24;
pub(super) const VINYL: u32 = 85 << 24;

// The purple panel rises at both ends of the fixed light and stops at
// the stainless door jamb. Follow the contour without painting the glass.
pub(super) fn woojin(m: &mut Mesh, p: Plane, x: f32, span: f32, glass: f32, color: u32) {
    for sign in [-1., 1.] {
        let at = |i: usize, upper: bool| {
            let d = i as f32 * span / 48.;
            let u = ((d - glass * 0.5 - 0.025) / 0.26).clamp(0., 1.);
            let rise = u * u * (3. - 2. * u);
            let y = if upper {
                1.938 + 0.447 * rise
            } else {
                1.829 + 0.282 * rise
            };
            p.at(x + sign * d, y, 0.007)
        };
        for i in 0..24 {
            m.quad(
                at(i, false),
                at(i + 1, false),
                at(i + 1, true),
                at(i, true),
                VINYL | color,
            );
        }
    }
}
pub(super) fn skin(code: &str, f: &Model) -> u32 {
    match code {
        "K2" | "K2S" | "K6" | "K7" | "K8" | "K9" | "K9X" | "Kc" | "Kd" | "Kf" | "Kh" | "Ke" => {
            INOX | f.body
        }
        _ => f.body,
    }
}

pub(super) fn window(code: &str) -> (f32, f32, f32) {
    match code {
        "Kd" | "Ki" => super::korail_bundang::door_window(code),
        "K4" | "K5" => (0.417, 0.946, 2.40),
        "K9" | "K9X" => (0.32, 0.73, 2.395),
        "Kn" => (0.37, 0.859, 2.437),
        "Kj" => (0.358, 1.185, 2.4),
        "KeX" => (0.395, 0.75, 2.345),
        _ => (0.50, 0.946, 2.4),
    }
}

pub(super) fn finish(code: &str, f: &Model) -> u32 {
    match code {
        c if c.starts_with("K1") => 0x23488a,
        "K2" | "K2S" => INOX | 0xbcbab5,
        "K2D" => INOX | 0x969592,
        "K3" => INOX | 0xbab9b3,
        "K4" | "K5" => INOX | 0x969c9e,
        "Ke" => 0x171e26,
        _ => skin(code, f),
    }
}

pub(super) fn belt(m: &mut Mesh, p: Plane, code: &str, f: &Model, x: f32, width: f32, leaf: f32) {
    let door = leaf != 0.;
    let mut band = |bottom: f32, height: f32, color| {
        p.rect(
            m,
            x,
            bottom + height * 0.5,
            0.004,
            width,
            height,
            VINYL | color,
        );
    };
    match code {
        "K2" | "K2S" => {
            band(1.60, 0.207, 0x70d5ac);
            band(1.854, 0.036, 0x207854);
            if !door {
                band(1.555, 0.009, 0x929491);
                band(1.837, 0.009, 0x929491);
            }
        }
        "K2D" => band(1.656, 0.221, 0x0ca467),
        "K3" => band(1.429, 0.144, f.band),
        "K4" if !door => {
            band(1.396, 0.246, 0x244995);
            band(1.694, 0.056, 0xce3338);
        }
        "K4" | "K5" => (),
        "K6" | "K7" | "K8" => {
            let (y, h, gap, color) = match code {
                "K6" => (1.434, 0.142, 0.042, 0xe18b48),
                "K7" => (1.450, 0.152, 0.036, 0x59652c),
                _ => (1.415, 0.143, 0.035, f.band),
            };
            band(y, h, color);
            band(y + h, gap, 0xedece1);
            band(y + h + gap, h, color);
        }
        "K9" | "K9X" => {
            for i in 0..5 {
                let cut = if door && i % 2 == 1 { 0.122 } else { 0. };
                p.rect(
                    m,
                    x - leaf * cut * 0.5,
                    1.432 + (i as f32 + 0.5) * 0.077,
                    0.004,
                    width - cut,
                    0.077,
                    0xba904d,
                );
            }
        }
        c if c.starts_with("K1") => {
            if door {
                band(1.163, 0.599, 0xadb3b7);
                band(1.762, 0.08, 0xd4574c);
            }
        }
        "Ke" => {
            for i in 0..3 {
                band(
                    1.166 + i as f32 * 0.188,
                    0.082,
                    if i == 2 { f.accent } else { f.band },
                );
            }
        }
        "Kj" => {
            band(1.018, 0.071, 0x17489f);
            band(1.19, 0.071, 0x6cb449);
        }
        "Kc" | "Kf" => band(1.686, 0.035, f.band),
        "Ko" => band(1.625, 0.15, f.band),
        _ => {
            band(1.625, 0.152, f.band);
            band(1.576, 0.032, f.accent);
        }
    }
}
