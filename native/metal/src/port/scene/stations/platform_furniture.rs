//! `src/scene/stations/platform-furniture.ts`.
use crate::js::PI;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

/// Machines on the open platforms: Dongam (#20331, #20334), Dongincheon
/// (#35744), Jung-dong (#35846), Bugae (#35817) and Gunpo (#18857).
pub fn vending_stop(code: &str) -> bool {
    matches!(code, "P150" | "149" | "151" | "154" | "160")
}
/// Green litter baskets beside the posts: Yeokgok (#29194), Jung-dong
/// (#35846), Bugae (#4329), Anyang (#29739), Gunpo (#29879), Dangjeong (#5961),
/// Geumcheon-gu Office (#279), Sungkyunkwan Univ. (#283), Songtan (#29654) and
/// Seojeong-ri (#29652).
pub fn basket_stop(code: &str) -> bool {
    matches!(code, "146" | "P144" | "P153" | "P162" | "149" | "151" | "P147" | "P150" | "P151" | "P163")
}
/// Snack and drink machines side by side along the platform, facing side s.
pub fn vending_pair(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let front = x + s * 0.4;
    b.box_(Mat::PAINT, d - 0.58, x, f + 0.96, 0.8, 1.84, 1.12, 0x33363a);
    b.box_(Mat::PAINT, d + 0.55, x, f + 0.96, 0.8, 1.84, 1.08, 0xd9dad8);
    for o in [-0.58, 0.55] {
        b.box_(Mat::RUBBER, d + o, x, f + 0.03, 0.76, 0.06, 1.06, 0x24272a);
    }
    // Snack machine: dark glass over four shelves, with a narrow keypad.
    b.box_(Mat::RUBBER, d - 0.7, front, f + 1.13, 0.03, 1.36, 0.8, 0x16191c);
    for j in 0..4 {
        let y = j as f64 * 0.32;
        b.box_(Mat::STEEL, d - 0.7, front + s * 0.02, f + 0.56 + y, 0.03, 0.025, 0.78, 0x9a9da0);
        for i in 0..5 {
            let tone = [0xb4502e, 0xd2a53c, 0x3f6f9e, 0x5c8a4d, 0x9b9186][(i + j * 2) % 5];
            b.box_(Mat::PAINT, d - 1.02 + i as f64 * 0.16, front + s * 0.02, f + 0.66 + y, 0.03, 0.17, 0.11, tone);
        }
    }
    b.box_(Mat::STEEL, d - 0.14, front + s * 0.01, f + 1.2, 0.03, 0.5, 0.16, 0x8f9396);
    b.box_(Mat::LIGHT, d - 0.14, front + s * 0.03, f + 1.36, 0.012, 0.09, 0.11, 0x90d486);
    // Drink machine: a lit case of cans above a plain front.
    b.box_(Mat::LIGHT, d + 0.55, front, f + 1.42, 0.03, 0.82, 0.98, 0xcfd8e2);
    for j in 0..3 {
        let y = j as f64 * 0.26;
        b.box_(Mat::PAINT, d + 0.55, front + s * 0.02, f + 1.04 + y, 0.035, 0.045, 0.98, 0x3f86b4);
        for i in 0..8 {
            let tone = [0x3f8f4a, 0xb23a2a, 0x3a5f96, 0xe0b250, 0x7d5136, 0xc6d2e2][(i * 2 + j) % 6];
            b.pole(Mat::LIGHT, d + 0.16 + i as f64 * 0.111, front + s * 0.022, f + 1.14 + y, 0.031, 0.14, tone);
        }
    }
    b.box_(Mat::STEEL, d + 0.8, front + s * 0.01, f + 0.82, 0.025, 0.26, 0.34, 0x595d61);
    for o in [-0.58, 0.55] {
        b.box_(Mat::RUBBER, d + o, front + s * 0.005, f + 0.3, 0.025, 0.2, 0.78, 0x202326);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.6, 3.2, 0., WHITE, -HALF);
}
/// Plastic drum with a clear liner over the rim.
pub fn litter_basket(b: &Batch, d: f64, x: f64, f: f64) {
    b.pole(Mat::PAINT, d, x, f + 0.31, 0.25, 0.6, 0x5a9d52);
    b.pole(Mat::GLASS, d, x, f + 0.66, 0.27, 0.12, 0xe4ece6);
    b.box_(Mat::PAINT, d, x + 0.24, f + 0.42, 0.02, 0.17, 0.24, 0xe9ebe8);
    b.box_(Mat::PAINT, d, x - 0.24, f + 0.42, 0.02, 0.17, 0.24, 0xe9ebe8);
}

/// Seats against the rear wall, with the distance of their middle from the edge:
/// Deokgye (#24516), in front of the deep sill, and Nokcheon (#29600).
pub fn wall_seats(code: &str) -> Option<f64> {
    match code {
        "106" => Some(0.84),
        "117" => Some(0.46),
        _ => None,
    }
}
/// Emergency telephones on the posts: Nokcheon (#29600), Sosa (#274) and
/// Pyeongtaek Jije (#285).
pub fn phone_stop(code: &str) -> bool {
    matches!(code, "117" | "147" | "P164")
}
/// Telephone on a post at x, with its red plate standing out towards side s.
pub fn post_phone(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let q = x + s * 0.4;
    b.box_(Mat::PAINT, d, x + s * 0.24, f + 1.42, 0.16, 0.42, 0.26, 0xd9dcdb);
    b.box_(Mat::RUBBER, d, x + s * 0.33, f + 1.44, 0.04, 0.24, 0.08, 0x2a2d30);
    b.box_(Mat::PAINT, d, q, f + 2.52, 0.36, 0.36, 0.03, 0xb52534);
    b.face(mat("phone-plate"), d + 0.024, q, f + 2.52, 0.35, 0.35, PI, WHITE, 0.);
    b.face(mat("phone-plate"), d - 0.024, q, f + 2.52, 0.35, 0.35, 0., WHITE, 0.);
}

pub struct Shop {
    fascia: u32,
    frame: u32,
    panel: u32,
    open: bool,
}
/// Convenience shops on the islands, without their lettering: Deokjeong
/// (#266) with shutters down, Seokgye (#26743), Yeokgok (#503) with glass
/// walls and shelves, and Songnae (#19354).
pub fn shop_of(code: &str) -> Option<Shop> {
    let (fascia, frame, panel, open) = match code {
        "105" => (0xb02c30, 0xa22a2e, 0xc3c8ca, false),
        "120" => (0x8f999d, 0x9ea7a9, 0xe2e6e5, false),
        "146" => (0xe07a35, 0xb9bfc1, 0xd8dcdb, true),
        "150" => (0xdb6a34, 0x2f7d52, 0xd9824d, true),
        _ => return None,
    };
    Some(Shop { fascia, frame, panel, open })
}
pub fn platform_shop(b: &Batch, d: f64, x: f64, f: f64, &Shop { fascia, frame, panel, open }: &Shop) {
    let (long, wide, high) = (3.4, 2., 2.36);
    let front = mat("front-panel");
    let sill = if open { panel } else { frame };
    b.box_(Mat::PAINT, d, x, f + 0.07, wide, 0.14, long, 0x5b5f61);
    b.box_(Mat::PAINT, d, x, f + high, wide + 0.12, 0.42, long + 0.12, fascia);
    b.box_(Mat::LIGHT, d, x, f + high - 0.225, wide - 0.1, 0.02, long - 0.1, 0xe8eef2);
    for p in [-1., 1.] {
        for q in [-1., 1.] {
            b.box_(Mat::PAINT, d + p * (long / 2. - 0.05), x + q * (wide / 2. - 0.05), f + 1.1, 0.1, 2.1, 0.1, frame);
        }
    }
    for s in [-1., 1.] {
        let u = x + s * (wide / 2. - 0.04);
        for o in [-0.57, 0.57] {
            b.box_(Mat::PAINT, d + o, u, f + 1.1, 0.07, 2.1, 0.06, frame);
        }
        b.box_(Mat::PAINT, d, u, f + 0.34, 0.06, 0.42, long - 0.2, sill);
        if open {
            b.box_(Mat::GLASS, d, u, f + 1.34, 0.03, 1.6, long - 0.2, 0xdbe6e6);
        } else {
            b.box_(front, d, u, f + 1.34, 0.03, 1.6, long - 0.2, panel);
        }
        let e = d + s * (long / 2. - 0.04);
        b.box_(Mat::PAINT, e, x, f + 0.34, wide - 0.2, 0.42, 0.06, sill);
        if open {
            b.box_(Mat::GLASS, e, x, f + 1.34, wide - 0.2, 1.6, 0.03, 0xdbe6e6);
        } else {
            b.box_(front, e, x, f + 1.34, wide - 0.2, 1.6, 0.03, panel);
        }
    }
    if open {
        for j in 0..4 {
            let y = f + 0.5 + j as f64 * 0.42;
            b.box_(Mat::PAINT, d, x, y, 0.5, 0.04, long - 0.7, 0xd6d6d2);
            for i in 0..9 {
                let tone = [0xc9543a, 0xe0b04a, 0x4b79a8, 0x67945a, 0xe5ddcc, 0x8b5a78][(i * 3 + j) % 6];
                b.box_(Mat::PAINT, d - 1.2 + i as f64 * 0.3, x, y + 0.13, 0.44, 0.22, 0.2, tone);
            }
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 3., 4.6, 0., WHITE, -HALF);
}
