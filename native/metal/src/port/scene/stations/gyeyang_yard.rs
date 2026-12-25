//! What stands in front of the headhouse of Gyeyang: a name pillar by the
//! road (#35945, #47002), bicycles along the wall and under a curved shelter
//! (#53678), vending machines (#35946) and boxes of grit by the doors (#35947).
//! The photographs give the order of these things; distances are estimates.
use super::arex_hall_parts::{Spot, bar, bar_in, ground, mass, panel, spot};
use super::arex_parts::{Shed, across, along, turn_of};
use super::incheon1_guide::seoul;
use crate::canvas::{Align, Baseline, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use std::sync::Arc;

/// Line of the doors and of the lower walls beside them.
const FACE: f64 = -44.;

fn pillar_print(b: &Batch) -> Mat {
    const NAME: &str = "Gyeyang name pillar";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(160., 1280., |p, w, h| {
            p.set_fill_style(css("#6d737a"));
            p.fill_rect(0., 0., w, h);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            let print = |text: &str, y: f64, size: f64, color: &str| {
                p.set_font(seoul(700, size));
                p.set_fill_style(css(color));
                p.fill_text(text, w / 2., y, Some(w - 18.));
            };
            print("계", 380., 112., "#f3f4f4");
            print("양", 520., 112., "#f3f4f4");
            print("Gyeyang", 650., 38., "#e9a63a");
            print("桂陽", 696., 36., "#e9a63a");
            print("Gyeyang", 940., 36., "#f3f4f4");
            print("桂陽·桂阳", 984., 30., "#f3f4f4");
            // A train in a blue square and the number of the airport railway.
            p.set_fill_style(css("#3f93c4"));
            p.fill_rect(38., 196., 84., 96.);
            p.begin_path();
            p.arc(w / 2., 816., 50., 0., PI * 2.);
            p.fill();
            p.set_fill_style(css("#f3f4f4"));
            p.fill_rect(56., 212., 48., 50.);
            p.fill_rect(50., 270., 60., 6.);
            p.set_font(seoul(700, 40.));
            p.fill_text("A06", w / 2., 818., Some(88.));
            p.set_fill_style(css("#3f93c4"));
            p.fill_rect(63., 220., 34., 18.);
            // Joints between the plates.
            p.set_fill_style(css("#4d5257"));
            for y in [130., 310., 450., 590., 740., 890., 1040., 1160.] {
                p.fill_rect(0., y, w, 5.);
            }
        });
        b.kit.sign(NAME, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

fn name_pillar(s: &Shed) {
    // West of the forecourt, on the first free ground towards the road.
    let t = -31.;
    let free = |q: &f64| {
        let p = spot(s, [t, *q, 0.]);
        !s.b.on_street(p.x, p.z, 1.6)
    };
    let Some(q) = js::upto(20., 34., 2.).map(|k| FACE - k).filter(free).last() else { return };
    let y = ground(s, t, q);
    let (high, wide) = (7.6, 0.95);
    mass(s, Mat::CEMENT, t, q, y, 0.9, 0.36, 1.5, 0xa7a59f);
    mass(s, Mat::PAINT, t, q, y + high / 2., 0.34, high, wide, 0x6d737a);
    let key = pillar_print(s.b);
    // Read from the road and from the doors.
    for k in [-1., 1.] {
        s.b.face(key, along(s, t), across(s, q + k * 0.176), y + high / 2., wide, high, k * turn_of(s) * HALF, WHITE, 0.);
    }
}

/// One plain bicycle, its wheels in the plane across the wall.
fn bicycle(s: &Shed, t: f64, q: f64, y: f64, lean: f64, color: u32) {
    let at = |v: f64, h: f64| -> Spot { [t + lean * h, q + v, y + h] };
    for v in [-0.52, 0.52] {
        for i in js::range(0., 10.) {
            let p = |i: f64| at(v + 0.33 * js::cos(i * PI / 5.), 0.34 + 0.33 * js::sin(i * PI / 5.));
            bar(s, p(i), p(i + 1.), 0.018, 0x26292b);
        }
        bar(s, at(v - 0.3, 0.34), at(v + 0.3, 0.34), 0.006, 0x8f9496);
        bar(s, at(v, 0.04), at(v, 0.64), 0.006, 0x8f9496);
    }
    for (p, q) in [
        (at(-0.52, 0.34), at(-0.2, 0.78)),
        (at(-0.52, 0.34), at(-0.05, 0.32)),
        (at(-0.05, 0.32), at(-0.2, 0.86)),
        (at(-0.05, 0.32), at(0.38, 0.8)),
        (at(-0.2, 0.76), at(0.38, 0.84)),
        (at(0.52, 0.34), at(0.36, 0.96)),
    ] {
        bar(s, p, q, 0.02, color);
    }
    mass(s, Mat::RUBBER, t + lean * 0.9, q - 0.21, y + 0.9, 0.26, 0.06, 0.15, 0x2a2c2e);
    mass(s, Mat::RUBBER, t + lean, q + 0.36, y + 0.98, 0.05, 0.04, 0.52, 0x2f3234);
    // A basket on some of them.
    if color & 3 == 1 {
        mass(s, Mat::PAINT, t + lean * 0.8, q + 0.6, y + 0.82, 0.3, 0.22, 0.34, 0x55595b);
    }
}

fn bicycles(s: &Shed) {
    const FRAMES: [u32; 7] = [0x2b4f9a, 0xb23a35, 0x3f4447, 0xd7d9d8, 0x2f8f7f, 0x8c8f91, 0x3b3f55];
    let rng = random(110.);
    // A row with its front wheels at the wall, and another below the shelter.
    let row = |from: f64, to: f64, q: f64| {
        let rail = ground(s, (from + to) / 2., q);
        bar_in(s, Mat::STEEL, [from, q + 0.62, rail + 0.4], [to, q + 0.62, rail + 0.4], 0.025, 0xb6babb);
        for t in js::upto(from + 0.3, to, 0.56) {
            if rng.next() < 0.14 {
                continue;
            }
            let color = FRAMES[(rng.next() * 7.) as usize];
            bicycle(s, t + rng.next() * 0.1, q + rng.next() * 0.12, ground(s, t, q), (rng.next() - 0.5) * 0.16, color);
        }
    };
    row(-34.6, -21.6, FACE - 0.1);
    let (a, z, q) = (-34.4, -23.2, FACE - 8.2);
    row(a + 0.3, z - 0.3, q);
    // Smoked sheets on steel hoops, open towards the wall.
    let y = ground(s, (a + z) / 2., q);
    let arc = |i: f64| {
        let turn = -HALF + PI * i / 8.;
        [q - 0.35 - 0.95 * js::cos(turn), y + 1.2 + 1.12 * js::sin(turn)]
    };
    let bays = 7.;
    for j in js::range_to(0., bays) {
        let t = a + (z - a) * j / bays;
        for i in js::range(0., 8.) {
            let ([p, g], [r, h]) = (arc(i), arc(i + 1.));
            bar_in(s, Mat::STEEL, [t, p, g], [t, r, h], 0.035, 0xb9bdbf);
        }
        let [p, h] = arc(8.);
        bar_in(s, Mat::STEEL, [t, p, h], [t, q + 0.75, h - 0.04], 0.035, 0xb9bdbf);
        let [p, h] = arc(0.);
        bar_in(s, Mat::STEEL, [t, p, h], [t, q + 0.75, h], 0.035, 0xb9bdbf);
    }
    for i in js::range(3., 8.) {
        let ([p, g], [r, h]) = (arc(i), arc(i + 1.));
        panel(s, Mat::GLASS, [a, p, g], [z, p, g], [z, r, h], [a, r, h], 0x4f6f68);
    }
    let [p, h] = arc(8.);
    panel(s, Mat::GLASS, [a, p, h], [z, p, h], [z, q + 0.75, h - 0.04], [a, q + 0.75, h - 0.04], 0x4f6f68);
}

/// Cabinets along the return of the wall, right of the doors as one comes in.
/// They keep their colours but show no trade name.
fn machines(s: &Shed, floor: f64) {
    let t = -10.02;
    for (i, (color, glass)) in [(0xe9ebea, true), (0x2f86ad, false), (0xe7b32e, true), (0x2a5fb4, false)].into_iter().enumerate() {
        let q = FACE - 0.3 + i as f64 * 0.8;
        mass(s, Mat::PAINT, t, q, floor + 0.96, 0.76, 1.84, 0.72, color);
        mass(s, Mat::RUBBER, t, q, floor + 0.03, 0.7, 0.06, 0.66, 0x2a2c2d);
        if glass {
            mass(s, Mat::LIGHT, t + 0.366, q, floor + 1.34, 0.58, 0.82, 0.012, 0xc4d6de);
            for h in [1.08, 1.34, 1.6] {
                mass(s, Mat::PAINT, t + 0.374, q, floor + h, 0.56, 0.1, 0.012, 0x7a5a48);
            }
            mass(s, Mat::RUBBER, t + 0.366, q, floor + 0.36, 0.5, 0.2, 0.012, 0x24272a);
        }
    }
}

/// A yellow and a pale orange bin with sloping lids.
fn grit(s: &Shed, floor: f64) {
    for (t, color) in [(6.3, 0xd9ab1e), (7.6, 0xe6ae84)] {
        let q = FACE + 2.1;
        let at = |u: f64, v: f64, h: f64| -> Spot { [t + u, q + v, floor + h] };
        let ring = |w: f64, d: f64, h: f64| [at(-w, -d, h), at(w, -d, h), at(w, d, h), at(-w, d, h)];
        for (low, high) in [
            (ring(0.4, 0.24, 0.), ring(0.48, 0.32, 0.55)),
            (ring(0.51, 0.35, 0.55), ring(0.51, 0.35, 0.62)),
            (ring(0.51, 0.35, 0.62), ring(0.4, 0.16, 0.82)),
        ] {
            for i in 0..4 {
                panel(s, Mat::PAINT, low[i], low[(i + 1) % 4], high[(i + 1) % 4], high[i], color);
            }
        }
        let [a, b, c, d] = ring(0.4, 0.16, 0.82);
        panel(s, Mat::PAINT, a, b, c, d, color);
    }
}

/// `floor` is the level of the paving before the doors.
pub fn gyeyang_yard(s: &Shed, floor: f64) {
    name_pillar(s);
    bicycles(s);
    machines(s, floor);
    grit(s, floor);
}
