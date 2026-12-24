//! src/scene/hanyang-yard.ts
use super::geometry::*;
use super::way::{gap_at, siding_at};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use std::cell::Cell;

// Hanyang Univ. at Ansan, local chainage increasing towards Jungang.
// OSM 833822498 / 833822500 are the two outside loops. 833822499 is
// the short yard spur beyond the western ladder. Keep the mapped switch
// limits but register the offsets to the game's direction-specific roads.
const LEFT: [f64; 4] = [-214.4, -164.5, 196., 246.5];
const RIGHT: [f64; 4] = [-238.5, -175., 191., 249.];
const SPUR: [f64; 4] = [285.5, 342., 378.2, 394.];
fn extent(t: f64, [a, b, c, d]: [f64; 4]) -> f64 {
    smoothstep(a, b, t) * (1. - smoothstep(c, d, t))
}
fn road(t: f64, side: f64) -> f64 {
    4.05 * extent(t, if side < 0. { LEFT } else { RIGHT })
}
fn route(c: &Course) -> bool {
    c.line.code == "K4" || c.line.code == "Kd"
}
/// Outermost of the four station roads on the left of the course. Line 4
/// runs between the islands, Suin-Bundang trains on their outer faces.
pub fn hanyang_outer(c: &Course, d: f64) -> f64 {
    js::min(0., siding_at(c, d))
}
pub fn hanyang_side(c: &Course, d: f64, side: f64) -> f64 {
    if !route(c) {
        return 0.;
    }
    let st = c.nearest(d);
    if st.stop.name != "한대앞" {
        return 0.;
    }
    let t = (d - st.d) * c.dir;
    return road(t, side * c.dir) + (if side * c.dir < 0. { 6.8 * extent(t, SPUR) } else { 0. });
}
// The generic overlay contains the actual four through roads as well.
// Their returns (700350356, 833822496, 833822501 and 226702979) merge at
// 373–374 m. The simulator closes the ladder earlier. Suppress the raw
// copies inside this fan so they cannot reappear as isolated wall stubs.
fn along(x: f64, z: f64) -> f64 {
    -0.61171 * (x + 10996.5) - 0.79108 * (z - 28445.2)
}
/// What to do with a mapped track segment of the generic surface railway.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Overlay {
    Keep,
    /// The segment duplicates a track drawn here.
    Remove,
    /// Other ends, with the rail levels at both.
    Lead {
        row: [f64; 4],
        y: f64,
        h: f64,
    },
}
pub fn hanyang_overlay(c: &Course, row: [f64; 4], level: &dyn Fn(f64, f64) -> f64) -> Overlay {
    if !route(c) {
        return Overlay::Keep;
    }
    let [x, z, u, v] = row;
    let a = (x + u) / 2.;
    let b = (z + v) / 2.;
    let t = along(a, b);
    let q = 0.79108 * (a + 10996.5) - 0.61171 * (b - 28445.2);
    if t < -970. || t > 382. {
        return Overlay::Keep;
    }
    // In the Suin course the two long returns run right back to the
    // tunnel mouths (OSM 833822495/700350356). The Ansan tracks become
    // bridges at -490 m and are absent from the generic surface data.
    if c.line.code == "Kd" && t < -650. {
        if js::abs(q - 0.39 * (t + 650.)) < 46. {
            return Overlay::Remove;
        }
        return Overlay::Keep;
    }
    if js::abs(q) > 24. {
        return Overlay::Keep;
    }
    if !crate::seoul::map::on(&c.line.code) {
        return own_overlay(c, row, level, t, q);
    }
    // Keep the other line's two roads, which do not join these. Ease them onto
    // the station roads where way.rs stops drawing those, 164 m past the
    // platforms, over the same 200 m as the Suin trains (seoul/trunk.rs).
    let Some(station) = c.stations.iter().find(|s| s.stop.name == "한대앞") else {
        return Overlay::Keep;
    };
    let toe = -station.half - 164.;
    let inner = (-3. ..=8.).contains(&q);
    if t >= -570. && t < toe && inner == (c.line.code == "Kd") {
        let point = |x: f64, z: f64| {
            let s = along(x, z);
            let d = station.d + s * c.dir;
            let p = c.frame(d);
            // The mapped roads lie 11 m left and 15 m right of Line 4, and 0 and 4.5 m.
            let road = siding_at(c, station.d);
            let first = (q - 2.2) * c.dir < 0.;
            let offset = (if first { road } else { gap_at(c, station.d) - road }) * c.layout_sign(d);
            let f = smoothstep(toe - 200., toe, s);
            return [
                mix(x, p.x - p.dz * offset, f),
                mix(z, p.z + p.dx * offset, f),
                mix(level(x, z), p.y - 0.593, smoothstep(-550., -310., s)),
            ];
        };
        let [ax, az, y] = point(x, z);
        let [bx, bz, h] = point(u, v);
        return Overlay::Lead { row: [ax, az, bx, bz], y, h };
    }
    if t >= toe || c.line.code == "Kd" {
        return Overlay::Remove;
    }
    Overlay::Keep
}
/// The same for a line that is not on the shared map.
fn own_overlay(c: &Course, [x, z, u, v]: [f64; 4], level: &dyn Fn(f64, f64) -> f64, t: f64, q: f64) -> Overlay {
    if c.line.code == "Kd" {
        return Overlay::Remove;
    }
    // Ease the Suin approaches onto the station's outer roads before the loop
    // switches. The local frame differs by direction, so interpolate plan and
    // height separately.
    let toe = if q < -3. {
        LEFT[0]
    } else if q > 13. {
        RIGHT[0]
    } else {
        f64::NAN
    };
    if t >= -570. && t < toe {
        let Some(station) = c.stations.iter().find(|s| s.stop.name == "한대앞") else {
            return Overlay::Keep;
        };
        let point = |x: f64, z: f64| {
            let s = along(x, z);
            let d = station.d + s * c.dir;
            let p = c.frame(d);
            let outer = hanyang_outer(c, d);
            let offset = (if q * c.dir < 0. { outer } else { gap_at(c, d) - outer }) * c.layout_sign(d);
            let f = smoothstep(-550., toe, s);
            return [
                mix(x, p.x - p.dz * offset, f),
                mix(z, p.z + p.dx * offset, f),
                mix(level(x, z), p.y - 0.593, smoothstep(-550., -310., s)),
            ];
        };
        let [ax, az, y] = point(x, z);
        let [bx, bz, h] = point(u, v);
        return Overlay::Lead { row: [ax, az, bx, bz], y, h };
    }
    if t >= -245. {
        return Overlay::Remove;
    }
    Overlay::Keep
}
pub fn hanyang_yard(b: &Batch, st: &Platform) {
    let c = &*b.course;
    if !route(c) || st.stop.name != "한대앞" {
        return;
    }
    for limits in [LEFT, RIGHT, SPUR] {
        let side = if limits == RIGHT { c.dir } else { -c.dir };
        let at = |t: f64| st.d + c.dir * t;
        let start = at(limits[0]);
        let end = at(if limits == SPUR { limits[2] } else { limits[3] });
        let a = js::min(start, end);
        let z = js::max(start, end);
        let axis = |d: f64| (if side < 0. { hanyang_outer(c, d) } else { gap_at(c, d) - hanyang_outer(c, d) }) + side * hanyang_side(c, d, side);
        // Continue onto the common railhead at each toe. Leave the sleepers
        // to the through road where the two track beds still overlap.
        b.sweep_with(
            Mat::STONE,
            a,
            z,
            &[P(-1.98, -0.56), P(-1.49, -0.254), P(1.49, -0.254), P(1.98, -0.56)],
            0xada192,
            1.6,
            1.25,
            Sweep { shift: Some(&axis), ..Default::default() },
        );
        // The four rail sweeps stop at the same places, 1 m apart.
        let parts = js::ceil(z - a);
        let axes: Vec<_> = js::range_to(0., parts).map(|i| axis(a + (z - a) * i / parts)).collect();
        let next = Cell::new(0);
        let rail = |_: f64| {
            let i = next.get();
            next.set((i + 1) % axes.len());
            axes[i]
        };
        for s in [-1., 1.] {
            let q = s * 0.751;
            b.sweep_with(
                Mat::STEEL,
                a,
                z,
                &[P(q - 0.044, -0.18), P(q - 0.033, -0.014), P(q + 0.033, -0.014), P(q + 0.044, -0.18)],
                0x77503a,
                1.,
                1.,
                Sweep { shift: Some(&rail), ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                a,
                z,
                &[P(q - 0.034, -0.014), P(q - 0.034, 0.), P(q + 0.034, 0.), P(q + 0.034, -0.014)],
                0xc8c4b9,
                1.,
                1.,
                Sweep { shift: Some(&rail), ..Default::default() },
            );
        }
        for d in js::upto(js::ceil(a / 0.625) * 0.625, z, 0.625) {
            let shift = hanyang_side(c, d, side);
            if shift < 0.18 {
                continue;
            }
            let width = js::min(2.46, shift);
            b.box_(Mat::SLEEPER, d, axis(d) + side * (2.46 - width) / 2., -0.216, width, 0.122, 0.23, 0x948e83);
        }
        if limits == SPUR {
            b.box_(Mat::STEEL, end, axis(end), 0.49, 2.1, 1.04, 0.29, 0x594a3b);
            b.box_(Mat::PAINT, end, axis(end), 0.87, 2.28, 0.24, 0.34, 0xc34e2f);
            continue;
        }
        let h = c.line.train.wire;
        for y in [h, h + 0.82] {
            b.sweep_with(
                Mat::STEEL,
                a,
                z,
                &[P(-0.018, y - 0.018), P(-0.018, y + 0.018), P(0.018, y + 0.018), P(0.018, y - 0.018)],
                0x463f38,
                1.,
                1.5,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for d in js::upto(a + 2., z, 5.) {
            b.box_(Mat::STEEL, d, axis(d), h + 0.41, 0.027, 0.82, 0.027, 0x554d40);
        }
    }
}
