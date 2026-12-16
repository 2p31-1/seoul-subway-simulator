//! Gangbyeon–Jamsillaru. The blue plate girders are below the deck:
//! https://commons.wikimedia.org/wiki/File:Jamsil_Railway_Bridge1.jpg
use super::*;

pub(super) fn contains(code: &str, a: Frame, b: Frame) -> bool {
    // The K2 eastern span from src/scene/bridges.ts, measured on the
    // shared track axis so reversing the service keeps the same banks.
    if code != "K2" {
        return false;
    }
    let p = (axis(a) + axis(b)) * 0.5;
    (10450.0..10980.).contains(&p.x) && (3710.6..4692.).contains(&p.z)
}

pub(super) fn bridge(m: &mut Mesh, a: Frame, b: Frame, index: i32) {
    for side in [-1., 1.] {
        // The west (Sincheon-bound) lane is now a cycleway. The road
        // and path widths follow src/scene/seoul-bridges.ts.
        let cycle = side * a.r.x < 0.;
        let edge = |f: Frame| offset(f) * 0.5 + side * width(f);
        let (x, u) = (edge(a), edge(b));
        let mut band = |dx: f32, y, w: f32, h, color| {
            let lateral = side * dx;
            strip(m, a, b, x + lateral, u + lateral, y, y, side * w, h, color);
        };
        let surface = if cycle { 0x985f54 } else { ASPHALT | 0x626367 };
        band(0., 0.64, 4.8, 0., surface);
        band(0., -0.42, 0., 1.06, CONCRETE);
        band(0., -1.53, 4.8, 0., 0x455a62);
        band(4.8, -1.53, 0., 1.76, 0x357ca7);
        band(4.8, 0.23, 0., 1.05, CONCRETE);
        band(4.58, 1.28, 0.22, 0., 0xbab9ae);
        if cycle {
            band(1.95, 0.66, 0.09, 0., 0xe8d8ac);
        } else {
            for dx in [0.55, 4.15] {
                band(dx, 0.66, 0.11, 0., 0xe1dfce);
            }
        }
        // Low white rails leave the river visible above the adjacent decks.
        for y in [0.94, 1.31, 1.67] {
            band(0.14, y, 0., 0.075, 0xe6e6dc);
        }
        band(4.68, 1.63, 0., 0.08, 0xdadcd8);
        for dx in [0.14, 4.68] {
            let p = a.at(x + side * dx, 1.18, 0.);
            let q = b.at(u + side * dx, 1.18, 0.);
            for centre in [p, (p + q) * 0.5] {
                let half = a.up * 0.54;
                m.beam(centre - half, centre + half, 0.08, 0.08, 0xdadcd8);
            }
        }
        // Extend the standard paired pier cap under the outboard girders.
        if index.rem_euclid(8) == 0 {
            let cap = [x + side * 2.2, -2.04, 0.];
            block(m, a, cap, [4.4, 1.21, 2.73], 0x96948b);
            let pole = x + side * 4.65;
            block(m, a, [pole, 5.04, 0.], [0.13, 7.6, 0.13], STEEL);
            let tip = pole - side * 1.65;
            m.beam(a.at(pole, 8.78, 0.), a.at(tip, 9.28, 0.), 0.1, 0.1, STEEL);
            block(m, a, [tip, 9.25, 0.], [0.76, 0.14, 0.29], LIT | 0xffefd7);
        }
    }
}
