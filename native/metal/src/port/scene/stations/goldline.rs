//! src/scene/stations/goldline.ts
use super::fitout::{FIT, Fit, Form, Inlay, Lamp, Queue};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

// Gimpo Goldline platforms below ground, photographed between 2019 and 2026.
// docs/seoul-goldline.md lists the pictures behind each row.
pub fn goldline(code: &str) -> Option<Fit> {
    Some(match code {
        // Gurae: one island, fare gates at both ends, a wavy light well.
        "G101" => Fit {
            floor: 0xa89c8e,
            inlay: Some((Inlay::Long, 0x55585b)),
            wall: 0xe9e8e4,
            panel: [1.2, 0.9],
            bond: true,
            skirt: 0.13,
            roof: 3.42,
            ceiling: 0xdadcdd,
            form: Some(Form::Cove),
            lights: &[],
            stairs: -1.,
            ..FIT
        },
        // Masan: tall narrow panels with double joints and square lights.
        "G102" => Fit {
            queue: Some((Queue::Mat, 0x3f8fcb)),
            purifier: true,
            floor: 0xa99f90,
            pads: true,
            inlay: Some((Inlay::Bars, 0x4b4d50)),
            wall: 0xe6e4df,
            panel: [0.62, 3.4],
            skirt: 0.15,
            roof: 3.3,
            ceiling: 0xd6d8d8,
            lights: &[(2.5, Lamp::Panel, 3.), (4.3, Lamp::Panel, 3.)],
            stairs: -1.,
            ..FIT
        },
        // Janggi: a lit trough and a folded paper-like wall top.
        "G103" => Fit {
            queue: Some((Queue::Mat, 0x3f8fcb)),
            purifier: true,
            floor: 0xa79c8d,
            pads: true,
            inlay: Some((Inlay::Bars, 0x494b4e)),
            wall: 0xe9e7e2,
            panel: [1.6, 3.4],
            skirt: 0.15,
            roof: 3.3,
            ceiling: 0xdcdedf,
            form: Some(Form::Fold),
            lights: &[(2.4, Lamp::Cross, 1.9)],
            stairs: -1.,
            ..FIT
        },
        // Unyang: a barrel vault, with dark ribbed uprights along the wall.
        "G104" => Fit {
            queue: Some((Queue::Mat, 0x9fb9cc)),
            purifier: true,
            floor: 0xa59b8b,
            pads: true,
            inlay: Some((Inlay::Bars, 0x54565a)),
            wall: 0xe9e8e4,
            panel: [1.5, 0.98],
            skirt: 0.14,
            roof: 3.2,
            ceiling: 0xdee0e0,
            form: Some(Form::Vault),
            strips: Some([0.62, 4.7]),
            lights: &[(1.5, Lamp::Panel, 2.8), (-0.6, Lamp::Panel, 2.8)],
            stairs: -1.,
            ..FIT
        },
        // Geolpo Bukbyeon: dark slats with cross lights in front of the doors.
        "G105" => Fit {
            purifier: true,
            floor: 0xa99f90,
            pads: true,
            wall: 0xe8e7e2,
            panel: [1.5, 0.75],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xdadcdc,
            form: Some(Form::Slats),
            lights: &[(1.15, Lamp::Spot, 1.6), (2.05, Lamp::Cross, 1.5), (-1.25, Lamp::Cross, 3.6)],
            niche: true,
            stairs: 1.,
            ..FIT
        },
        // Sau: one unbroken line of light, downlights over the doors, timber recesses.
        "G106" => Fit {
            floor: 0xa99e8f,
            wall: 0xe9e8e3,
            panel: [1.3, 0.9],
            bond: true,
            skirt: 0.13,
            roof: 3.3,
            ceiling: 0xd7d9da,
            lights: &[(1.3, Lamp::Spot, 1.5), (2.6, Lamp::Line, 1.), (-1.1, Lamp::Panel, 4.2)],
            niche: true,
            stairs: -1.,
            ..FIT
        },
        // Pungmu: indirect light along the doors, pale battens on the wall side.
        "G107" => Fit {
            queue: Some((Queue::Line, 0x33477f)),
            floor: 0xa89d8e,
            pads: true,
            inlay: Some((Inlay::Squares, 0x5a5b5e)),
            wall: 0xe5e2da,
            panel: [1.4, 1.1],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xc9cbcd,
            form: Some(Form::Battens),
            lights: &[(2.7, Lamp::Panel, 3.4), (-1.3, Lamp::Cross, 4.6)],
            glow_door: true,
            stairs: -1.,
            ..FIT
        },
        // Gochon: square lights down the middle, dark cross bands on the floor.
        "G108" => Fit {
            floor: 0xa49a8a,
            pads: true,
            inlay: Some((Inlay::Bands, 0x6a6a6b)),
            wall: 0xe6e5e0,
            panel: [1.5, 0.8],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xd2d4d4,
            lights: &[(1.3, Lamp::Spot, 2.), (2.9, Lamp::Panel, 4.), (-0.7, Lamp::Spot, 2.)],
            glow_wall: true,
            stairs: 1.,
            ..FIT
        },
        // Gimpo Int'l Airport: like Gochon, with a warmer floor.
        "G109" => Fit {
            floor: 0x9f9383,
            pads: true,
            inlay: Some((Inlay::Bands, 0x66625e)),
            wall: 0xe5e4df,
            panel: [1.5, 0.8],
            bond: true,
            skirt: 0.14,
            roof: 3.3,
            ceiling: 0xd2d4d4,
            lights: &[(1.3, Lamp::Spot, 2.), (2.9, Lamp::Panel, 4.), (-0.7, Lamp::Spot, 2.)],
            glow_wall: true,
            stairs: -1.,
            ..FIT
        },
        _ => return None,
    })
}

/// Queue marks on the floor in front of one door. Lengths are estimates.
pub fn queue_marks(b: &Batch, (kind, color): (Queue, u32), d: f64, at: &dyn Fn(f64) -> f64, f: f64) {
    if kind == Queue::Line {
        for o in [-0.84, -0.56, -0.28, 0.28, 0.56, 0.84] {
            b.box_(Mat::PAINT, d + o, at(2.95), f + 0.01, 1.8, 0.009, 0.06, color);
        }
        return;
    }
    // Two mats a door, with chevrons that point to the train.
    for o in [-0.42, 0.42] {
        b.box_(Mat::PAINT, d + o, at(2.95), f + 0.01, 1.8, 0.009, 0.62, color);
        let s = js::sign(at(1.) - at(0.));
        for u in [2.3, 2.55] {
            for k in [-1., 1.] {
                b.box_r(Mat::PAINT, d + o + k * 0.09, at(u), f + 0.012, 0.24, 0.009, 0.05, 0xe4e9ec, s * k * 0.8, 0., 0.);
            }
        }
    }
}

/// White air purifier against the wall: grille below, two round intakes above.
pub fn purifier(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let body = tint(0xe6e6e3, 1.4);
    let q = x + s * 0.27;
    b.box_(Mat::PAINT, d, q, f + 0.86, 0.44, 1.6, 0.62, body);
    b.box_(Mat::PAINT, d, q - s * 0.03, f + 1.72, 0.38, 0.13, 0.58, body);
    b.box_(Mat::BASE, d, q, f + 0.05, 0.4, 0.1, 0.56, 0x303337);
    b.box_(Mat::BASE, d, q + s * 0.222, f + 0.6, 0.006, 0.8, 0.46, 0x6f7579);
    for i in (1..6).map(f64::from) {
        b.box_(Mat::BASE, d, q + s * 0.227, f + 0.2 + i * 0.133, 0.006, 0.012, 0.46, 0x3b3f43);
    }
    for o in [-0.14, 0.14] {
        b.box_r(Mat::BASE, d + o, q + s * 0.224, f + 1.36, 0.01, 0.2, 0.2, 0x24282d, 0., PI / 4., 0.);
        b.box_(Mat::BASE, d + o, q + s * 0.226, f + 1.36, 0.012, 0.2, 0.2, 0x24282d);
        b.box_r(Mat::BASE, d + o, q + s * 0.234, f + 1.36, 0.01, 0.1, 0.1, 0x3465a8, 0., PI / 4., 0.);
    }
}
