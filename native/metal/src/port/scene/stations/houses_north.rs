//! src/scene/stations/houses-north.ts
//!
//! Susaek on the Gyeongui Line, and the three stations beyond Munsan. Fronts
//! follow the photographs in docs/seoul-station-survey.md. Heights are counted
//! in storeys and read off doors, so they are estimates, as are the depths.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;
use crate::scene::stations::house_parts::{Site, Spot, WHITE, glazed, joints};
use crate::scene::stations::houses_plaza::doors;
use crate::scene::stations::mixed_brick::brick_block;

const BLUE: u32 = 0x2357a5;
fn both(s: &Site, color: u32, color2: u32, lo: &[Spot], hi: &[Spot]) {
    for i in js::range(1., lo.len() as f64) {
        s.quad(
            if i % 2. != 0. { color } else { color2 },
            &[lo[(i - 1.) as usize], lo[(i) as usize], hi[(i) as usize], hi[(i - 1.) as usize]],
        );
    }
}
/// Paint of the flat roofs of Susaek.
const SUSAEK_ROOF: u32 = 0x8fcbe2;
/// Susaek: a long panelled hall with a raised glass storey, cut open at the
///  Munsan end by slanting glass over a wing-shaped porch (19028, 27024).
pub fn susaek(s: &Site, labels: &Signs) {
    let front = 7.;
    let panel = 0xd6cfc6;
    let glass = 0x5c9486;
    let end = -58.;
    s.box_(Mat::BASE, 7., -0.5, 3.7, 102., 13., 8.6, panel);
    joints(s, 7., front - 0.98, 102., 0.4, 7.8, 1.15);
    for u in js::upto(-42., 58., 2.4) {
        s.box_(Mat::BASE, u, front - 0.98, 3.9, 0.035, 0.03, 7.8, 0xb2aba3);
    }
    s.box_(Mat::BASE, 7., -0.5, 8.1, 102.6, 13.6, 0.28, 0xe3ddd4);
    // Small square windows in white surrounds.
    for u in js::upto(-34., 56., 4.8) {
        for y in [1.6, 5.6] {
            if y < 2. && u < -22. {
                continue;
            }
            s.box_(Mat::BASE, u, front - 0.94, y, 1.5, 0.12, 1.5, 0xe9ebea);
            s.box_(Mat::PAINT, u, front - 0.88, y, 1.05, 0.1, 1.05, 0x47585c);
        }
    }
    // Dark passage under the first floor, and the open stair beside it.
    s.box_(Mat::PAINT, -33., front - 0.92, 1.5, 7., 0.12, 3.2, 0x5d5a56);
    s.quad(0xa98f6d, &[[-36.4, front - 0.84, 3.], [-30.4, front - 0.84, 3.], [-30.4, front - 0.84, 1.5], [-36.4, front - 0.84, -0.1]]);
    // Glass storey set back under louvres.
    glazed(s, -3., front - 3., 66., 8.2, 11.2, 2.2, glass);
    s.box_(Mat::BASE, -3., -1., 9.6, 66., 9.8, 2.8, 0xb9c2bf);
    for i in js::range(0., 4.) {
        s.box_(Mat::BASE, -3., front - 2.7, 11.4 + 0.22 * i, 66.4, 0.5, 0.12, 0xc4c2bd);
    }
    s.box_(Mat::BASE, -3., -1., 12.3, 68., 12.4, 0.24, 0xaaa9a5);
    for u in [-26., -6.] {
        s.rod([u, 0., 12.3], [u, 0., 17.2], 0.1, 0xe4e6e5);
        for w in [-5., 5.] {
            for v in [-4., 4.] {
                s.rod([u, 0., 17.1], [u + w, v, 12.4], 0.03, 0xdadddc);
            }
        }
    }
    // Panelled nose with the slanting window, over the glass porch.
    let nose = |v: f64| {
        s.quad(panel, &[[-44., v, 4.], [-52.5, v, 4.], [-46.5, v, 8.6], [-44., v, 8.6]]);
        s.quad(glass, &[[-52.5, v + 0.02, 4.], [end, v + 0.02, 4.], [end - 2., v + 0.02, 8.6], [-46.5, v + 0.02, 8.6]]);
        for i in js::range(1., 6.) {
            s.rod([-52.5 + (end + 52.5) * i / 6., v + 0.06, 4.], [-46.5 + (end + 44.5) * i / 6., v + 0.06, 8.6], 0.05, 0xdfe8e5);
        }
        for t in [0.33, 0.67] {
            s.rod([-52.5 + 6. * t, v + 0.06, 4. + 4.6 * t], [end - 2. * t, v + 0.06, 4. + 4.6 * t], 0.05, 0xdfe8e5);
        }
    };
    nose(front - 1.);
    nose(-7.);
    s.quad(glass, &[[end, -7., 4.], [end, front - 1., 4.], [end - 2., front - 1., 8.6], [end - 2., -7., 8.6]]);
    s.quad(0xd9d3ca, &[[-44., -7.4, 8.7], [-44., front - 0.6, 8.7], [end - 2.6, front - 0.6, 8.9], [end - 2.6, -7.4, 8.9]]);
    // The flat roofs lie light blue inside their parapets (19351, 20087).
    s.quad(SUSAEK_ROOF, &[[-45., -6.4, 8.76], [-45., front - 1.6, 8.76], [end - 1.6, front - 1.6, 8.93], [end - 1.6, -6.4, 8.93]]);
    s.quad(SUSAEK_ROOF, &[[-3., -6.2, 12.46], [-3., 4.2, 12.46], [-36., 4.2, 12.46], [-36., -6.2, 12.46]]);
    s.box_(Mat::BASE, -51., -0.5, 3.85, 15., 13.4, 0.5, panel);
    glazed(s, -49., front - 0.9, 10., 0.2, 3.6, 1.6, 0x3f6f63);
    s.box_(Mat::PAINT, end + 4.1, -0.5, 1.8, 0.12, 12., 3.4, 0x3f6f63);
    let fin = |v: f64| s.quad(0xd9d3ca, &[[end + 4., v, 3.6], [end + 4., v, 4.1], [end - 13., v, 5.6], [end - 13., v, 5.3]]);
    fin(front + 1.4);
    fin(-6.);
    for (y, z, c) in [(4.1, 5.6, 0xe0dad1), (3.6, 5.3, 0xb7b0a8)] {
        s.quad(c, &[[end + 4., -6., y], [end + 4., front + 1.4, y], [end - 13., front + 1.4, z], [end - 13., -6., z]]);
    }
    s.quad(SUSAEK_ROOF, &[[end + 3., -5., 4.21], [end + 3., front + 0.4, 4.21], [end - 1., front + 0.4, 4.57], [end - 1., -5., 4.57]]);
    s.quad(0xd9d3ca, &[[end - 13., -6., 5.3], [end - 13., front + 1.4, 5.3], [end - 13., front + 1.4, 5.6], [end - 13., -6., 5.6]]);
    for v in [front - 0.6, -4.] {
        s.rod([end + 3., v, -0.4], [end - 8., v, 4.8], 0.17, 0xd9dcda);
    }
    doors(s, -49., front - 0.72, 5., 2.6, 4.);
    // Blue board on a grey stand at the corner of the roof.
    s.box_(Mat::BASE, -42.4, front - 1.5, 10.6, 10.6, 0.6, 4.6, 0x9ba19f);
    s.sign(labels.exterior, -42.8, front - 1.14, 10.7, 18., 3.6);
}
/// Imjingang: a low glazed wing under a rounded eave, with a flared roof
///  over the middle (20284, 25466, 46837; tracks 19092).
pub fn imjingang(s: &Site, labels: &Signs) {
    let half = 26.;
    let front = 6.;
    let silver = 0xb9bdbf;
    if !super::gyeongui_rooms::imjingang(s) {
        s.box_(Mat::BASE, 0., 0., 1.6, 2. * half, 2. * front - 0.4, 4.6, 0xc6c9c9);
    }
    s.box_(Mat::BASE, 0., 0., 4., 2. * half + 1.4, 2. * front + 1.2, 0.3, 0x9da2a4);
    for v in [front + 0.7, -front - 0.7] {
        s.rod([-half - 0.7, v, 4.05], [half + 0.7, v, 4.05], 0.3, silver);
    }
    for o in [-1., 1.] {
        glazed(s, o * 14.6, front - 0.16, 20., 0.4, 3.4, 1.5, if o < 0. { 0x46565b } else { 0x8f9c9f });
        s.rod([o * (half + 0.7), front + 0.7, 4.05], [o * (half + 0.7), -front - 0.7, 4.05], 0.3, silver);
    }
    // White gate with the blue strip.
    if crate::material::WEB_LOOK {
        s.box_(Mat::BASE, 0., front + 0.3, 1.7, 8.6, 1.4, 4.6, 0xdfe1e0);
        doors(s, 0., front + 1.02, 6.6, 3., 6.);
    }
    s.band(0., front + 1.06, 3.55, 8.4, 0.12, 0.72, BLUE);
    // Track side: panels, a barred window and the way out under a yellow strip.
    joints(s, 0., -front + 0.18, 2. * half, 0.2, 3.6, 1.1);
    if crate::material::WEB_LOOK {
        s.box_(Mat::PAINT, 7., -front + 0.16, 1.45, 8., 0.1, 2.9, 0x35444a);
    }
    for i in js::range_to(0., 5.) {
        s.box_(Mat::STEEL, 3. + 1.6 * i, -front + 0.1, 1.45, 0.09, 0.1, 2.9, 0xc7cbcb);
    }
    s.box_(Mat::PAINT, 7., -front + 0.1, 3.2, 8., 0.12, 0.5, 0xe0b321);
    s.box_(Mat::PAINT, -2.4, -front + 0.16, 1.8, 4.6, 0.1, 1.7, 0x566469);
    for i in js::range_to(0., 12.) {
        s.box_(Mat::STEEL, -4.6 + 0.37 * i, -front + 0.08, 1.8, 0.04, 0.06, 1.8, 0xe3e6e6);
    }
    // Glazed lantern under a roof that widens upwards on every side.
    s.box_(Mat::BASE, 0., -0.4, 5.3, 15., 8.4, 2.4, 0x8e999d);
    for v in [3.86, -4.66] {
        glazed(s, 0., v, 15., 4.3, 6.5, 1.7, 0x37606f);
    }
    let inner = [[-7.8, 4., 6.3], [7.8, 4., 6.3], [7.8, -4.8, 6.3], [-7.8, -4.8, 6.3], [-7.8, 4., 6.3]];
    let eave = [[-12., 9.4, 9.2], [12., 9.4, 9.2], [11., -8.2, 8.2], [-11., -8.2, 8.2], [-12., 9.4, 9.2]];
    let lift = |p: Spot, h: f64| [p[0], p[1], p[2] + h];
    both(s, 0x8d8983, 0x837f7a, &inner, &eave);
    both(s, 0xc3c6c6, 0xb3b7b8, &eave, &eave.map(|p| lift(p, 1.)));
    s.quad(0xa4a9ab, &eave.map(|p| lift(p, 1.))[..4]);
    for i in js::range(1., eave.len() as f64) {
        s.rod(lift(eave[(i - 1.) as usize], 1.), lift(eave[(i) as usize], 1.), 0.2, silver);
    }
    s.box_(Mat::BASE, 0., front - 1.2, 6.1, 5.6, 0.3, 2.5, 0xb4babd);
    s.sign(labels.exterior, 0., front - 1., 6.3, 9.4, 1.88);
    s.box_(Mat::BASE, 0., -front - 0.2, 11., 7., 0.3, 2.9, 0xb4babd);
    for u in [-2.6, 2.6] {
        s.rod([u, -front - 0.1, 8.8], [u, -front - 0.1, 10.], 0.12, 0x9da2a4);
    }
    s.sign_back(labels.exterior, 0., -front - 0.4, 11.2, 12., 2.4);
}
/// Dorasan: glass under one long arched roof that sweeps down to a low tail,
///  with the name on louvres at the tall corner (23519, 25740, 26021).
pub fn dorasan(s: &Site, labels: &Signs) {
    let front = 12.;
    let back = -14.;
    let n = 20.;
    let low = -32.;
    let high = 42.;
    let glass = 0x6d9c9d;
    let metal = 0xa89f95;
    let top = |u: f64| 7.4 + 7.6 * js::sin((u - low) / (high - low) * PI * 0.56);
    let at = |i: f64| low + (high - low) * i / n;
    let over = front + 6.5;
    for i in js::range(0., n) {
        let u = at(i);
        let w = at(i + 1.);
        let y = top(u);
        let z = top(w);
        s.quad(
            if i % 2. != 0. { metal } else { 0xa1988e },
            &[[u, over, y], [w, over, z], [w, back - 3., z - 1.6], [u, back - 3., y - 1.6]],
        );
        s.quad(0x5c605f, &[[u, over, y - 1.5], [w, over, z - 1.5], [w, back - 3., z - 2.6], [u, back - 3., y - 2.6]]);
        s.quad(
            if i % 2. != 0. { 0x94877b } else { 0x8c8075 },
            &[[u, over + 0.7, y - 0.1], [w, over + 0.7, z - 0.1], [w, over, z - 1.6], [u, over, y - 1.6]],
        );
        s.quad(0x8f8a84, &[[u, back - 3., y - 2.6], [w, back - 3., z - 2.6], [w, back - 3., z - 1.6], [u, back - 3., y - 1.6]]);
        s.rod([u, over + 0.7, y], [w, over + 0.7, z], 0.22, 0xc0bcb6);
        for v in [front, back] {
            s.quad(
                if i % 3. != 0. { glass } else { 0x5f8d90 },
                &[[u, v, -0.6], [w, v, -0.6], [w, v, z - (if v > 0. { 1.8 } else { 2.5 })], [u, v, y - (if v > 0. { 1.8 } else { 2.5 })]],
            );
        }
        for v in [front + 0.05, back - 0.05] {
            s.rod([u, v, -0.6], [u, v, y - (if v > 0. { 1.8 } else { 2.5 })], 0.06, 0xc9cfcd);
        }
    }
    for y in js::upto(2., 11., 1.9) {
        let from = if y > 5.4 {
            low + (high - low) * js::asin(if (y - 5.6 + 0.01) / 7.6 > 1. { 1. } else { js::max(0., (y - 5.6) / 7.6) }) / (PI * 0.56)
        } else {
            low
        };
        for v in [front + 0.06, back - 0.06] {
            s.box_(Mat::STEEL, (from + high) / 2., v, y, high - from, 0.08, 0.07, 0xc9cfcd);
        }
    }
    // Tall gable, with the roof edge carried round it.
    s.quad(glass, &[[high, back, -0.6], [high, front, -0.6], [high, front, top(high) - 1.8], [high, back, top(high) - 2.5]]);
    s.quad(
        0x94877b,
        &[
            [high + 0.1, over + 0.7, top(high) - 1.6],
            [high + 0.1, back - 3., top(high) - 2.7],
            [high + 0.1, back - 3., top(high) - 1.5],
            [high + 0.1, over + 0.7, top(high)],
        ],
    );
    for v in js::through(back, front, 3.2) {
        s.rod([high + 0.06, v, -0.6], [high + 0.06, v, top(high) - 2.2], 0.06, 0xc9cfcd);
    }
    // Low tail with an upturned edge.
    let tail = [[-32., 6.6], [-38., 5.5], [-44., 5.2], [-49., 5.7], [-52., 6.6]];
    for i in js::range(1., tail.len() as f64) {
        let [u, y] = tail[(i - 1.) as usize];
        let [w, z] = tail[(i) as usize];
        s.quad(metal, &[[u, over - 1., y], [w, over - 1., z], [w, back, z], [u, back, y]]);
        s.quad(0x5c605f, &[[u, over - 1., y - 0.6], [w, over - 1., z - 0.6], [w, back, z - 0.6], [u, back, y - 0.6]]);
        for v in [over - 1., back] {
            s.quad(0x94877b, &[[u, v, y], [w, v, z], [w, v, z - 0.6], [u, v, y - 0.6]]);
        }
    }
    s.box_(Mat::PAINT, -39., -1.5, 2.2, 14., 23., 5.6, 0x6d9c9d);
    for u in js::through(-46., -32., 2.8) {
        for v in [front - 1.94, back + 0.94] {
            s.box_(Mat::STEEL, u, v, 2.2, 0.1, 0.1, 5.6, 0xc9cfcd);
        }
    }
    // Slanting props from the wall to the eave.
    for u in js::upto(-22., high, 11.5) {
        for k in [-1., 1.] {
            s.rod(
                [u, front + 0.2, js::min(6., top(u) - 3.)],
                [u + 4.4 * k, over - 0.6, top(js::min(high, js::max(low, u + 4.4 * k))) - 1.6],
                0.17,
                0xd3d5d2,
            );
        }
    }
    // Louvred corner that carries the name.
    s.box_(Mat::PAINT, 29., front + 1.2, 3.9, 25., 2.2, 9., 0x33474b);
    s.box_(Mat::PAINT, high - 0.2, front - 5., 3.9, 2.4, 14., 9., 0x33474b);
    for y in js::upto(0.1, 8.4, 0.46) {
        s.box_(Mat::STEEL, 29.2, front + 2.6, y, 26.6, 0.16, 0.2, 0xb3aeaa);
        s.box_(Mat::STEEL, high + 1.3, front - 4.6, y, 0.16, 14.6, 0.2, 0xb3aeaa);
    }
    for u in [16., 22.4, 28.8, 35.2, 42.4] {
        s.box_(Mat::STEEL, u, front + 2.45, 3.9, 0.2, 0.2, 9., 0x9d9996);
    }
    s.sign(labels.exterior, 28., front + 2.76, 6.4, 15., 3.);
    // Porch on pairs of slanting posts.
    let roof = |i: f64| 4.6 + 0.9 * js::sin(PI * i / 8.);
    for i in js::range(0., 8.) {
        let u = -30. + 5. * i;
        let w = u + 5.;
        let y = roof(i);
        let z = roof(i + 1.);
        s.quad(0xb4aca3, &[[u, front, y + 0.2], [w, front, z + 0.2], [w, front + 10., z], [u, front + 10., y]]);
        s.quad(0xd6d3cc, &[[u, front, y - 0.3], [w, front, z - 0.3], [w, front + 10., z - 0.5], [u, front + 10., y - 0.5]]);
        s.quad(0x94877b, &[[u, front + 10., y], [w, front + 10., z], [w, front + 10., z - 0.6], [u, front + 10., y - 0.6]]);
    }
    for u in [-24., -14., -4., 6.] {
        for k in [-1., 1.] {
            s.rod([u, front + 7., -0.4], [u + 2.7 * k, front + 8.4, 4.4], 0.16, 0xe1e3e0);
        }
    }
    doors(s, -10., front + 0.12, 22., 3., 12.);
    // Row of lamp pillars with red and blue rings along the kerb.
    for u in js::through(-44., 28., 9.) {
        s.rod([u, front + 19., -0.6], [u, front + 19., 3.5], 0.38, 0xa9a9a5);
        s.rod([u, front + 19., 2.6], [u, front + 19., 2.78], 0.4, 0xb23a3a);
        s.rod([u, front + 19., 2.82], [u, front + 19., 3.], 0.4, 0x33539b);
        s.box_(Mat::BASE, u, front + 19., 3.75, 1.3, 1.3, 0.14, 0xd8cfc0);
    }
    // Stone block of the platform side.
    s.box_(Mat::BASE, 2., back - 2.4, 1.7, 58., 4.6, 4.6, 0xd8d4ca);
    joints(s, 2., back - 4.72, 58., 0.2, 3.8, 0.9);
    s.box_(Mat::BASE, 2., back - 4.8, 4.3, 58.4, 0.3, 1.3, 0xb9c1c6);
    for u in [-20., -6., 10., 24.] {
        doors(s, u, back - 4.8, 4.4, 2.6, 2.);
    }
    s.box_(Mat::PAINT, -6., back - 5., 3.1, 5., 0.12, 0.5, 0xe0b321);
}
/// Sangcheon: cream panels beside green glass, under a porch of glazed
///  squares (31513, 37231). Only the entrance is pictured.
pub fn sangcheon(s: &Site, labels: &Signs) {
    let front = 7.4;
    let cream = 0xdcd7c6;
    let mint = 0x8fbcb1;
    s.box_(Mat::BASE, 0., 0., 3.4, 34., 2. * front, 8., cream);
    joints(s, 0., front + 0.02, 34., 0.4, 7.2, 1.);
    s.box_(Mat::BASE, 0., 0., 7.5, 34.6, 2. * front + 0.6, 0.3, 0xb9bab2);
    glazed(s, -8.6, front + 0.06, 8., 0.2, 6.6, 1.6, mint);
    glazed(s, 10.4, front + 0.06, 9., 3.8, 6.6, 1.6, mint);
    doors(s, 0.6, front + 0.1, 6.8, 2.9, 4.);
    s.band(0.6, front + 0.34, 3.5, 7.6, 0.3, 0.8, BLUE);
    for i in js::range_to(0., 5.) {
        s.rod([-7.4 + 3.2 * i, front, 5.3], [-7.4 + 3.2 * i, front + 6.4, 5.9], 0.13, 0xcfdcd3);
    }
    for j in js::range_to(0., 4.) {
        s.rod([-7.4, front + 1.6 * j, 5.3 + 0.15 * j], [8.6, front + 1.6 * j, 5.3 + 0.15 * j], 0.13, 0xcfdcd3);
    }
    s.quad(0xa9cdc6, &[[-7.4, front, 5.46], [8.6, front, 5.46], [8.6, front + 6.4, 6.06], [-7.4, front + 6.4, 6.06]]);
    for u in [-6.6, 7.8] {
        s.rod([u, front + 5.6, -0.4], [u, front + 5.6, 5.8], 0.2, WHITE);
    }
    s.sign(labels.exterior, -1., front + 0.3, 8.4, 6.4, 1.28);
}
/// Uncheon: one storey of ochre brick with an open passage, and a glazed
///  entrance under a deep folded eave (31405, 34831, 36947).
pub fn uncheon(s: &Site, labels: &Signs) {
    let front = 4.5;
    let half = 18.;
    let grey = 0x8d8c92;
    let post = 0x5d6066;
    let wall = |from: f64, to: f64| {
        let u = (from + to) / 2.;
        let along = to - from;
        brick_block(s, [from, to], [-front, front], [-0.6, 4.]);
        s.box_(Mat::BASE, u, 0., 4.08, along + 0.2, 2. * front + 0.2, 0.16, 0xd8d3c8);
    };
    wall(-half, -13.);
    wall(-10., -6.);
    wall(6.5, half);
    // Passage to the lavatories, open from front to back.
    brick_block(s, [-13., -10.], [-front, front], [3.1, 4.]);
    s.box_(Mat::BASE, -11.5, 0., 4.08, 3., 2. * front + 0.2, 0.16, 0xd8d3c8);
    s.box_(Mat::PAINT, -11.5, front + 0.1, 2.85, 1.9, 0.1, 0.34, 0xe3e6e6);
    // Hall in dark frames, the glass set just behind the brick. The gates open
    // on the platform behind it and are drawn with the platform.
    if crate::material::WEB_LOOK {
        s.box_(Mat::BASE, 0.25, 1.3, 1.7, 12.5, 2. * front - 4.4, 4.6, 0x7f8a8c);
    }
    glazed(s, 0.25, front - 0.8, 12.5, 0.1, 2.7, 2.5, 0x5f7f7b);
    for i in js::range_to(0., 5.) {
        s.box_(Mat::STEEL, -6. + 2.5 * i, front - 0.72, 1.6, 0.16, 0.16, 3.2, post);
    }
    doors(s, 0.25, front - 0.66, 4.8, 2.5, 2.);
    s.band(0.25, front - 0.5, 3.05, 9.6, 0.24, 0.66, BLUE);
    // The eave: a slanting fascia over a soffit that rises outwards.
    let lip = front + 2.4;
    for i in js::range(0., 10.) {
        let u = -6.4 + 1.33 * i;
        let w = u + 1.33;
        s.quad(if i % 2. != 0. { grey } else { 0x86858b }, &[[u, lip, 3.7], [w, lip, 3.7], [w, lip - 0.7, 5.2], [u, lip - 0.7, 5.2]]);
        s.quad(0x9b9aa0, &[[u, front - 1., 3.45], [w, front - 1., 3.45], [w, lip, 3.7], [u, lip, 3.7]]);
    }
    s.quad(0xa5a4a8, &[[-6.4, lip - 0.7, 5.2], [6.9, lip - 0.7, 5.2], [6.9, -front, 4.6], [-6.4, -front, 4.6]]);
    for u in [-6.4, 6.9] {
        s.quad(grey, &[[u, -front, 3.45], [u, lip, 3.7], [u, lip - 0.7, 5.2], [u, -front, 4.6]]);
    }
    // Bent rails before the doors.
    for u in [-4.6, -2.9, 3.4, 5.1] {
        for o in [-0.6, 0.6] {
            s.rod([u + o, front + 1.1, -0.4], [u + o, front + 1.1, 0.7], 0.05, 0xc9cdce);
        }
        s.rod([u - 0.6, front + 1.1, 0.7], [u + 0.6, front + 1.1, 0.7], 0.05, 0xc9cdce);
    }
    s.box_(Mat::PAINT, 14.6, front + 0.03, 3.1, 1., 0.06, 0.4, 0xcfd2d0);
    s.sign(labels.exterior, -0.6, front - 0.36, 3.05, 2.9, 0.58);
}
