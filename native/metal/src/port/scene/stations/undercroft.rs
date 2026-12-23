//! `src/scene/stations/undercroft.ts`.
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3};

// Where the concourse of Haengsin crosses the platforms the canopy gives way
// to a ribbed slab on square tiled piers (photographs 29995, 18815 and 26583).
// The length is an estimate.
pub fn undercroft(c: &Course, st: &Platform) -> f64 {
    if c.line.code.starts_with("Kc") && st.stop.code == "K320" { 21. } else { 0. }
}
const UNDER: f64 = 5.02;
const DECK: f64 = 6.46;
const TILE: u32 = 0xd8d0c2;
const JOINT: u32 = 0xb9b1a4;

pub fn croft_bay(b: &Batch, from: f64, to: f64, left: f64, right: f64, f: f64) {
    let (mid, w) = ((left + right) / 2., (right - left) / 2. + 0.5);
    b.sweep(Mat::BASE, from, to, &[P3(mid + w, UNDER + 0.42, 1.2), P3(mid - w, UNDER + 0.42, 1.2)], 0x9b968c, 2., 3.2);
    b.sweep(Mat::BASE, from, to, &[P(mid - w, UNDER), P(mid - w, DECK), P(mid + w, DECK), P(mid + w, UNDER)], 0xb8b3a8, 2., 3.2);
    let ribs = js::round(2. * w / 1.5);
    let step = 2. * w / ribs;
    for i in js::range_to(0., ribs) {
        let x = mid - w + i * step;
        let rib = [P3(x + 0.13, UNDER + 0.44, 0.8), P3(x + 0.13, UNDER, 0.9), P3(x - 0.13, UNDER, 0.9), P3(x - 0.13, UNDER + 0.44, 0.8)];
        b.sweep(Mat::BASE, from, to, &rib, 0xd9d4c8, 2., 3.2);
    }
    let n = js::round((to - from) / 1.5);
    let pitch = (to - from) / n;
    for i in js::range_to(0., n) {
        b.box_(Mat::BASE, from + i * pitch, mid, UNDER + 0.22, 2. * w, 0.44, 0.26, 0xd9d4c8);
    }
    let piers = js::max(1., js::round((to - from) / 8.));
    for i in js::range(0., piers) {
        let d = from + (i + 0.5) * (to - from) / piers;
        // Two rows, clear of the doors.
        for x in [mid - 1.75, mid + 1.75] {
            b.box_(Mat::BASE, d, x, (UNDER + f) / 2., 0.9, UNDER - f, 0.9, TILE);
            b.box_(Mat::RUBBER, d, x, f + 0.09, 0.92, 0.18, 0.92, 0x2e2c2b);
            for y in js::upto(f + 0.75, UNDER - 0.2, 0.75) {
                b.box_(Mat::BASE, d, x, y, 0.906, 0.012, 0.906, JOINT);
            }
        }
    }
    for s in [-1., 1.] {
        let x = mid + s * w * 0.62;
        b.sweep(Mat::LAMP, from + 0.3, to - 0.3, &[P(x + 0.06, UNDER - 0.05), P(x - 0.06, UNDER - 0.05)], 0xfff4de, 1., 3.2);
    }
}

/// Concourse on either side of the common 14 m bridge.
pub fn croft_hall(b: &Batch, d: f64, left: f64, right: f64, reach: f64) {
    let (x, span, length) = ((left + right) / 2., right - left + 2.6, reach - 7.1);
    for s in [-1., 1.] {
        let (at, end) = (d + s * (7.1 + length / 2.), d + s * reach);
        b.box_(Mat::CEMENT, at, x, 7.04, span, 1.16, length, 0x8b8984);
        b.box_(Mat::BASE, at, x, 11.86, span + 0.4, 0.22, length + 0.3, 0xaeb3b3);
        // Glazed long walls and gables over a pale sill.
        for k in [-1., 1.] {
            let q = x + k * (span / 2. - 0.25);
            b.box_(Mat::BASE, at, q, 8.1, 0.24, 0.96, length, 0xc9c8c1);
            b.box_(Mat::GLASS, at, q, 10.1, 0.06, 3.1, length, 0x9fb8bd);
            let n = js::round(length / 2.3);
            for i in js::range_to(0., n) {
                b.box_(Mat::PAINT, at + (i / n - 0.5) * length, q, 10.1, 0.16, 3.3, 0.14, 0xd5d8d6);
            }
        }
        b.box_(Mat::BASE, end, x, 8.1, span - 0.4, 0.96, 0.24, 0xc9c8c1);
        b.box_(Mat::GLASS, end, x, 10.1, span - 0.5, 3.1, 0.06, 0x9fb8bd);
        let n = js::round(span / 2.3);
        for i in js::range_to(0., n) {
            b.box_(Mat::PAINT, end, x + (i / n - 0.5) * (span - 0.5), 10.1, 0.14, 3.3, 0.16, 0xd5d8d6);
        }
    }
}
