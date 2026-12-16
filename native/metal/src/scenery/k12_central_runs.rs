//! Singil → Daebang, north edge of the local pair (KORAIL cab view
//! https://youtu.be/gpNHWPGDwVA?t=550). Checkerboard windows give way
//! to a high glazed screen on the bend at 09:32. Dimensions are estimates.
use super::*;
use crate::mesh::GLASS;

pub(super) fn draw(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
        return;
    }
    let Some(singil) = route.stops.iter().find(|s| s.code == "138") else {
        return;
    };
    // Number bays from Singil even on the reverse run. Use the tangent,
    // not the canted rail frame, so the posts stay vertical on the curve.
    let side = route.dir as f32;
    let distance = |i: i32| singil.d - side * (200. + i as f32 * 3.2);
    let frame = |d| {
        let mut f = route.sample(d);
        f.up = Vec3::Y;
        f.r = f.f.cross(f.up).normalize();
        f.f = f.up.cross(f.r);
        f.p += f.r * (offset(f) * 0.5 + side * (f.gap * 0.5 + 3.55));
        f
    };
    const BAYS: i32 = 142;
    const STEP: i32 = 78;
    if distance(0).max(distance(BAYS)) < lo || distance(0).min(distance(BAYS)) >= hi {
        return;
    }
    for i in 0..BAYS {
        let (start, end) = (distance(i), distance(i + 1));
        // A complete bay belongs to the window containing its midpoint.
        if !(lo..hi).contains(&((start + end) * 0.5)) {
            continue;
        }
        let (a, b) = (frame(start), frame(end));
        let high = i >= STEP;
        let top = if high { 5.95 } else { 3.35 };
        let mut band = |bottom, height, color| {
            strip(m, a, b, 0., 0., bottom, bottom, 0., height, color);
        };
        band(-3., 3.45, CAST | 0xaaa195);
        if high {
            band(0.45, 0.95, 0x3fba8c);
            band(1.4, 0.95, 0xafd28a);
            band(2.35, 3.3, GLASS | 0xb9bdc3);
            band(5.65, 0.3, 0x37886d);
            for y in [2.35, 3.45, 4.55, 5.65] {
                m.beam(a.at(0., y, 0.), b.at(0., y, 0.), 0.08, 0.055, 0x777f7d);
            }
        } else {
            band(0.45, 0.95, 0x2d9996);
            for row in 0..2 {
                let y = 1.4 + row as f32 * 0.9;
                if (i + row) % 2 == 0 {
                    band(y, 0.9, GLASS | 0x97b3af);
                } else {
                    band(y, 0.43, 0x54c9a0);
                    band(y + 0.43, 0.065, 0x91cd60);
                    band(y + 0.495, 0.405, 0x54c9a0);
                }
            }
            band(3.2, 0.15, 0x536369);
            m.beam(a.at(0., 2.3, 0.), b.at(0., 2.3, 0.), 0.07, 0.05, 0x88928f);
        }
        m.beam(a.at(0., top, 0.), b.at(0., top, 0.), 0.22, 0.12, 0x657377);
        m.beam(a.at(0., 0.45, 0.), b.at(0., 0.45, 0.), 0.32, 0.1, CONCRETE);
        let post = |m: &mut Mesh, f: Frame| {
            block(m, f, [0., top * 0.5, 0.], [0.18, top, 0.13], 0x889390);
        };
        post(m, a);
        if i == BAYS - 1 {
            post(m, b);
        }
    }
}
