//! src/scene/stations/yangchon.ts
use crate::scene::props::Lod;
use crate::scene::props::priority_models_kr::hall_b::bronze_lane;
use super::arex_parts::{Shed, cross_board, doorways};
use super::goldline::door_marks;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::ROOF_DECK;
use crate::scene::props::placing::platform::ends_light;

// Yangchon (G100), the only surface stop of the Gimpo Goldline. A low metal
// house stands over each platform and leaves the two tracks open to the sky.
// One half has a window wall with a view of the bank, the other half plain
// panels around the fare gates. Photos 518, 7076 to 7084, 45543 to 45576 and
// 46774. Every length is estimated from the doors and the panel joints.
const PALE: u32 = 0xe9e8e4;
const METAL: u32 = 0xb6bcc0;
const FRAME: u32 = 0x8d9295;
const GOLD: u32 = 0xa58534;
const CEILING: f64 = 4.25;
const HEAD: f64 = 3.2;
pub fn yangchon_station(s: &Shed) {
    let &Shed { b, st, aprons, labels, a, z, f, .. } = s;
    let dir = b.course.dir;
    let roof = f + 4.95;
    let doors = doorways(&b.course, st);
    for &Apron { left, right, fence } in aprons {
        let k = js::or(fence, 1.);
        let wall = if k < 0. { left } else { right };
        let track = if k < 0. { right } else { left };
        let m = (left + right) / 2.;
        let at = |u: f64| track + k * u;
        let w = js::abs(wall - track);
        // The same marks as below ground: photo 40250.
        for &d in &doors {
            door_marks(b, d, &at, f);
        }
        // Skin on the track side above the doors, roof and outer parapet.
        b.sweep(
            Mat::BASE,
            a - 0.2,
            z + 0.2,
            &[P(at(-0.02), f + 2.94), P(at(-0.02), roof), P(wall + k * 0.12, roof), P(wall + k * 0.12, f + HEAD)],
            METAL,
            1.,
            3.2,
        );
        b.sweep(
            Mat::STEEL,
            a - 0.2,
            z + 0.2,
            &[P(at(-0.08), roof - 0.02), P(at(-0.08), roof + 0.07), P(wall + k * 0.18, roof + 0.07), P(wall + k * 0.18, roof - 0.02)],
            0x8f969a,
            1.,
            3.2,
        );
        for d in js::upto(a + 1.6, z, 1.6) {
            b.box_(Mat::BASE, d, at(-0.028), f + 3.95, 0.012, 2., 0.022, 0x8e9599);
        }
        // Ribbed strip and white panels lean from the door heads to the deck.
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P3(at(0.32), f + 2.94, 1.25), P3(at(0.34), f + 3.16, 1.25), P3(at(0.62), f + CEILING, 1.5)],
            PALE,
            1.,
            3.2,
        );
        for h in js::upto(2.97, 3.15, 0.035) {
            b.sweep(Mat::BASE, a, z, &[P(at(0.335), f + h), P(at(0.335), f + h + 0.014)], 0x9a9c9b, 1., 3.2);
        }
        for d in js::upto(a + 1.55, z, 1.55) {
            b.rod(Mat::BASE, b.coord(d, at(0.345), f + 3.17), b.coord(d, at(0.612), f + CEILING), 0.008, 0x777a7b, 0.02);
        }
        // Folded steel deck with cable trays, white beams and tubes of light.
        b.sweep_with(
            ROOF_DECK,
            a,
            z,
            &[P(at(0.5), f + CEILING + 0.32), P(wall, f + CEILING + 0.32)],
            0xa9aaa8,
            0.8,
            3.2,
            Sweep { lum: Some(&|_, _, _| 2.6), ..Default::default() },
        );
        let bays = js::round((z - a) / 3.1);
        let pitch = (z - a) / bays;
        for i in js::range_to(0., bays) {
            let d = js::min(z - 0.12, js::max(a + 0.12, a + i * pitch));
            b.box_(Mat::BASE, d, m, f + CEILING + 0.05, w - 0.7, 0.3, 0.2, tint(0xd9d8d3, 1.7));
            if i == bays {
                continue;
            }
            for u in [1.15, 3.1] {
                b.box_(Mat::STEEL, d + pitch / 2., at(u), f + 3.93, 0.09, 0.07, 1.28, 0xd8dbdc);
                b.box_(Mat::STRIP, d + pitch / 2., at(u), f + 3.885, 0.07, 0.03, 1.24, 0xf8fbfc);
                for o in [-0.5, 0.5] {
                    b.box_(Mat::STEEL, d + pitch / 2. + o, at(u), f + 4.25, 0.012, 0.6, 0.012, 0x6c7174);
                }
            }
        }
        for [u, h] in [[2.1, 4.32], [2.45, 4.32], [4.1, 4.36]] {
            b.sweep(Mat::STEEL, a, z, &[P(at(u), f + h), P(at(u + 0.05), f + h - 0.05), P(at(u + 0.1), f + h)], 0x5c6063, 1., 3.2);
        }
        // The gates open sideways in the middle of the plain half.
        let between = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
        let plain = between(st.d - dir * (st.half - 0.1), st.d - dir * 0.6);
        let glazed = between(st.d - dir * 0.6, st.d + dir * (st.half - 0.1));
        let gate = st.d - dir * 9.6;
        let opening = 2.3;
        let inner = wall - k * 0.06;
        b.sweep(Mat::CEMENT, a, z, &[P(wall + k * 0.1, -1.3), P(wall + k * 0.1, f + 0.12)], 0xa9aaa6, 2., 3.2);
        let solid = |from: f64, to: f64, low: f64| {
            if to - from < 0.05 {
                return;
            }
            b.box_(
                Mat::BASE,
                (from + to) / 2.,
                wall,
                (low + f + CEILING + 0.35) / 2.,
                0.12,
                f + CEILING + 0.35 - low,
                to - from,
                tint(PALE, 1.35),
            );
            for h in js::upto(0.95, 4.2, 0.95) {
                if f + h > low {
                    b.box_(Mat::BASE, (from + to) / 2., inner - k * 0.006, f + h, 0.012, 0.014, to - from, 0x6f7273);
                }
            }
            for d in js::upto(from + 1.5, to - 0.3, 1.5) {
                b.box_(Mat::BASE, d, inner - k * 0.006, (low + f + CEILING) / 2., 0.012, f + CEILING - low, 0.014, 0x6f7273);
            }
        };
        solid(plain[0], gate - opening, f);
        solid(gate + opening, plain[1], f);
        solid(gate - opening, gate + opening, f + 2.75);
        // Windows from the skirting to the panel under the deck.
        solid(glazed[0], glazed[1], f + HEAD);
        b.sweep(Mat::GLASS, glazed[0], glazed[1], &[P(wall, f + 0.12), P(wall, f + HEAD)], 0xa9cdc9, 1., 3.2);
        for h in [0.14, 1., 1.72, HEAD - 0.03] {
            b.sweep(
                Mat::STEEL,
                glazed[0],
                glazed[1],
                &[P(wall + k * 0.05, f + h - 0.04), P(wall + k * 0.05, f + h + 0.04), P(inner, f + h + 0.04), P(inner, f + h - 0.04)],
                FRAME,
                1.,
                3.2,
            );
        }
        let n = js::round((glazed[1] - glazed[0]) / 1.55);
        let step = (glazed[1] - glazed[0]) / n;
        for i in js::range_to(0., n) {
            let d = glazed[0] + i * step;
            b.box_(Mat::STEEL, d, wall, f + (HEAD + 0.12) / 2., 0.13, HEAD - 0.12, 0.075, FRAME);
            // Every second bay has a small opening sash at sill height.
            if i < n && i % 2. != 0. {
                for h in [1.04, 1.68] {
                    b.box_(Mat::RUBBER, d + step / 2., inner, f + h, 0.08, 0.07, step - 0.12, 0x4b4645);
                }
            }
        }
        // Glazed ends look along the line, with small sashes near the top.
        for [end, e] in [[a, -1.], [z, 1.]] {
            let x = at(0.45 + (w - 0.45) / 2.);
            let span = w - 0.45;
            b.box_(Mat::GLASS, end + e * 0.05, x, f + 1.62, span, 3.2, 0.024, 0xb4ccc9);
            for h in [0.06, 1.95, 2.55, HEAD] {
                b.box_(Mat::STEEL, end + e * 0.05, x, f + h, span, 0.09, 0.1, FRAME);
            }
            for i in (0..=4).map(f64::from) {
                // Two wide panes below, four small sashes across above them.
                let (y, high) = if i % 2. != 0. && ends_light::wide_panes() { (2.585, 1.27) } else { (1.62, 3.2) };
                b.box_(Mat::STEEL, end + e * 0.05, x + (i / 4. - 0.5) * span, f + y, 0.08, high, 0.1, FRAME);
            }
            b.box_(Mat::BASE, end + e * 0.05, x, (f + HEAD + roof) / 2., span, roof - f - HEAD, 0.12, METAL);
            b.box_(Mat::CEMENT, end + e * 0.06, m, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
        }
        // Fare gates in an entrance room with green glass outside the wall.
        let deep = 5.2;
        let room = |u: f64| wall + k * u;
        b.box_(Mat::GRANITE, gate, room(deep / 2.), f - 0.06, deep, 0.12, 2. * opening, 0x8b8b89);
        b.box_(Mat::CEMENT, gate, room(deep / 2.), (f - 1.4) / 2., deep - 0.1, f + 1.2, 2. * opening - 0.1, 0xa3a4a0);
        b.box_(Mat::BASE, gate, room(deep / 2.), f + 3.15, deep + 0.5, 0.34, 2. * opening + 0.6, METAL);
        b.box_(Mat::BASE, gate, room(deep / 2.), f + 2.955, deep, 0.03, 2. * opening, tint(0xc9cac7, 2.4));
        b.box_(Mat::STRIP, gate, room(deep / 2.), f + 2.93, 1.3, 0.02, 0.3, 0xf8fbfc);
        for o in [-1., 1.] {
            b.box_(Mat::GLASS, gate + o * opening, room(deep / 2.), f + 1.45, deep, 2.9, 0.03, 0x4f9c8b);
            for i in (0..=3).map(f64::from) {
                b.box_(Mat::STEEL, gate + o * opening, room(i * deep / 3. + 0.04), f + 1.45, 0.08, 2.9, 0.09, FRAME);
            }
            b.box_(Mat::STEEL, gate + o * opening, room(deep / 2.), f + 1.05, deep, 0.05, 0.07, 0xc9a53a);
        }
        b.box_(Mat::STEEL, gate, room(deep), f + 2.65, 0.09, 0.5, 2. * opening, FRAME);
        for o in [-1., 1.] {
            b.box_(Mat::GLASS, gate + o * 1.62, room(deep), f + 1.2, 0.03, 2.4, 1.3, 0x8fbab0);
        }
        for i in (0..4).map(f64::from) {
            // The two in the middle are one broad lane with bronze ends (32854, 45577).
            if !WEB_LOOK && (i == 1. || i == 2.) {
                continue;
            }
            let d = gate - 1.7 + i * 1.13;
            b.box_(Mat::STEEL, d, room(1.5), f + 0.5, 1.35, 1., 0.2, 0xb9bdbf);
            b.box_(Mat::RUBBER, d, room(1.5), f + 1.02, 1.37, 0.05, 0.21, 0x26292c);
            b.box_(Mat::LIGHT, d, room(0.81), f + 0.82, 0.02, 0.1, 0.1, if i % 2. != 0. { 0x3fae66 } else { 0xc64336 });
        }
        if !WEB_LOOK {
            bronze_lane(b, b.coord(gate, room(1.5), f), b.frame(gate).yaw + k * HALF * b.layout_sign(gate), Lod::Near);
        }
        b.face(labels.exterior, gate, room(deep + 0.26), f + 3.15, 3.1, 0.3, k * HALF, WHITE, 0.);
        // Square posts in white panels, with hazard stripes at the foot.
        for t in [-3.4, 3.2, 10.] {
            let d = st.d + dir * t;
            let x = at(w - 1.05);
            b.box_(Mat::BASE, d, x, f + (CEILING + 0.2) / 2., 0.46, CEILING + 0.2, 0.46, tint(PALE, 1.35));
            for h in [0.95, 1.9, 2.85] {
                b.box_(Mat::BASE, d, x, f + h, 0.468, 0.014, 0.468, 0x6f7273);
            }
            for j in (0..4).map(f64::from) {
                b.box_(Mat::PAINT, d, x, f + 0.2 + j * 0.15, 0.475, 0.075, 0.475, if j % 2. != 0. { 0x26282a } else { 0xe3b32c });
            }
        }
        // Name cases in a deep golden frame, hung in front of the wall.
        for t in [-14.6, -4.9, 1.6, 8.2, 14.8] {
            let d = st.d + dir * t;
            let x = wall - k * 0.42;
            b.box_(Mat::PAINT, d, x, f + 2.42, 0.17, 0.72, 1.42, GOLD);
            b.face(labels.name_for(k != st.side), d, x - k * 0.09, f + 2.42, 1.32, 0.64, -k * HALF, WHITE, 0.);
            for o in [-0.55, 0.55] {
                b.box_(Mat::RUBBER, d + o, x, f + 3.45, 0.03, 1.4, 0.03, 0x2b2d2f);
            }
        }
        for t in [-2.2, 5.6, 12.4] {
            let d = st.d + dir * t;
            let x = wall - k * 0.5;
            for o in [-1., 1.] {
                b.box_(Mat::RUBBER, d + o * 0.86, x, f + 0.23, 0.47, 0.46, 0.09, 0x26282c);
            }
            b.box_(Mat::PAINT, d, x, f + 0.435, 0.44, 0.05, 1.64, 0xa87443);
            b.box_(Mat::RUBBER, d, x, f + 0.18, 0.3, 0.06, 1.64, 0x26282c);
            b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, 2.2, 0., 0xffffff, -HALF);
        }
        super::kw_gimpo::yangchon(b, gate + opening, wall, k, f);
        // Information cases beside the gates.
        for o in [-1., 1.] {
            let d = gate + o * (opening + 1.05);
            b.box_(Mat::PAINT, d, inner - k * 0.05, f + 1.3, 0.08, 2.3, 1.5, 0x3a3e44);
            for j in [-0.36, 0.36] {
                b.box_(Mat::LIGHT, d + j, inner - k * 0.095, f + 1.45, 0.012, 1.1, 0.62, 0xb4babc);
            }
        }
        cross_board(b, labels.led, st.d + dir * 2.2, at(w * 0.45), f + 2.72, 2.1, 0.59, f + CEILING);
        cross_board(b, labels.platform, st.d - dir * 3.9, at(w * 0.45), f + 2.72, 2.3, 0.46, f + CEILING);
        b.box_(Mat::RUBBER, gate, wall - k * 0.3, f + 2.72, 0.14, 0.48, 2.3, 0x202226);
        b.face(labels.exit, gate, wall - k * 0.375, f + 2.72, 2.2, 0.4, -k * HALF, WHITE, 0.);
        b.face(Mat::SHADOW, st.d, m, f + 0.02, w - 0.4, z - a, 0., 0xffffff, -HALF);
    }
}
