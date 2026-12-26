//! src/scene/stations/jangam-hall.ts
use crate::course::Platform;
use super::lot::door_board;
use super::tiles::tiles;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

const PINK: u32 = 0xdcc9c6;
const TRIM: u32 = 0x9b7a66;
const FRAME: u32 = 0x2c4642;
const PANE: u32 = 0x1f4b45;
const GREEN: u32 = 0x3f9a83;
const RAIL: u32 = 0xc9cec9;
const PANEL: u32 = 0xa9adb0;
const PALE: u32 = 0xbfc3c5;
/// Range of the platform fence left open for the hall, along the platform.
pub const JANGAM_HALL_SPAN: [f64; 2] = [-29.5, -5.5];
pub const JANGAM_EXIT: [f64; 2] = [-26.8, -20.4];
/// From the stop of today to that of the old platform, towards Dobongsan and away from the depot
/// (seoul/map/jangam.rs).
pub const JANGAM_MOVED: [f64; 2] = [10., 13.1];
// t runs towards Dobongsan and x away from the running road, behind the
// platform, to the left when facing Dobongsan. The mapped siding passes
// 19 to 26 m behind the track, between the pink-tiled hall on the platform and the mapped 28 by 15 m building.
// Commons JangAm-station-building and the October 2026 visit show the hall
// entrance facing away from Dobongsan, a stair up to a green-glass footbridge
// and the lift beside the front of the gabled building. Hall size and all heights are estimated.
pub fn jangam_hall(b: &Batch, st: &Platform, back: f64, f: f64, ground: f64, moved: bool) {
    // The hall stayed where it was when the platform moved.
    let [along, aside] = if moved { JANGAM_MOVED } else { [0., 0.] };
    let s = b.course.dir;
    let at = |t: f64| st.d + (t + along) * s;
    let part = |key: Mat, t0: f64, t1: f64, x0: f64, x1: f64, y0: f64, y1: f64, color: u32| {
        b.box_(key, at((t0 + t1) / 2.), s * ((x0 + x1) / 2. + aside), (y0 + y1) / 2., x1 - x0, y1 - y0, t1 - t0, color)
    };
    let p = &|t: f64, x: f64, y: f64| b.coord(at(t), s * (x + aside), y);
    let [near, far] = JANGAM_HALL_SPAN;
    let inner = js::abs(back) + 0.16;
    let outer = 15.4;
    let top = f + 5.5;
    let upper = 10.9;
    let facing = if s > 0. { 0. } else { PI };
    // Distance out from the entrance front, which looks away from Dobongsan.
    let out = |v: f64| near - v;
    // Single-storey hall with a parapet and the set-back office above it.
    // The wall is split at the platform opening.
    let wall = inner + 0.3;
    part(Mat::BASE, near, far, wall, outer, ground - 0.4, top, PINK);
    for (u, v) in [(near, JANGAM_EXIT[0]), (JANGAM_EXIT[1], far)] {
        part(Mat::BASE, u, v, inner, wall, ground - 0.4, top, PINK);
    }
    part(Mat::BASE, JANGAM_EXIT[0], JANGAM_EXIT[1], inner, wall, f + 2.75, top, PINK);
    part(Mat::BASE, JANGAM_EXIT[0], JANGAM_EXIT[1], wall - 0.06, wall - 0.02, f, f + 2.75, 0x343d3d);
    part(Mat::BASE, near - 0.1, far + 0.1, inner - 0.02, outer + 0.1, top - 0.02, top + 0.3, TRIM);
    part(Mat::BASE, near + 0.25, far - 0.25, upper, outer - 0.25, top + 0.28, top + 0.34, 0xa7aaa4);
    part(Mat::BASE, near + 1.6, far - 1.2, inner + 0.35, upper, top + 0.2, top + 3.5, PINK);
    part(Mat::BASE, near + 1.5, far - 1.1, inner + 0.25, upper + 0.1, top + 3.48, top + 3.72, TRIM);
    let plane = |t: f64| move |u: f64, y: f64| p(t, u, y);
    let side = |x: f64| move |u: f64, y: f64| p(u, x, y);
    tiles(b, plane(near - 0.004), inner, outer, f, top);
    tiles(b, plane(near + 1.596), inner + 0.35, upper, top + 0.3, top + 3.5);
    tiles(b, plane(far + 0.004), inner, outer, f, top);
    for x in [inner + 2.2, inner + 5.6] {
        part(Mat::BASE, far - 0.02, far + 0.03, x - 1., x + 1., f + 0.9, f + 2.7, TRIM);
        part(Mat::PAINT, far - 0.02, far + 0.05, x - 0.86, x + 0.86, f + 1.04, f + 2.56, PANE);
        part(Mat::BASE, far - 0.02, far + 0.08, x - 0.03, x + 0.03, f + 1.04, f + 2.56, FRAME);
    }
    tiles(b, side(outer + 0.004), near, far, f, top);
    tiles(b, side(upper + 0.004), near + 1.6, far - 1.2, top + 0.3, top + 3.5);
    tiles(b, side(inner - 0.004), JANGAM_EXIT[1], far, f, f + 3.7);
    tiles(b, side(inner - 0.004), near, JANGAM_EXIT[0], f, f + 3.7);
    let window = |end: bool, c: f64, w: f64, low: f64, high: f64, plane: f64| {
        let put = |key: Mat, a: f64, z: f64, y0: f64, y1: f64, proud: f64, color: u32| {
            if end {
                part(key, plane - proud, plane + 0.02, a, z, y0, y1, color)
            } else {
                part(key, a, z, plane - 0.02, plane + proud, y0, y1, color)
            }
        };
        put(Mat::BASE, c - w / 2. - 0.16, c + w / 2. + 0.16, low - 0.12, high + 0.16, 0.03, TRIM);
        put(Mat::PAINT, c - w / 2., c + w / 2., low, high, 0.05, PANE);
        for k in [-1., 0., 1.] {
            put(Mat::BASE, c + k * (w / 2. - 0.03) - 0.03, c + k * (w / 2. - 0.03) + 0.03, low, high, 0.08, FRAME);
        }
        for y in js::through(low, high + 0.01, (high - low) / 3.) {
            put(Mat::BASE, c - w / 2., c + w / 2., y - 0.025, y + 0.025, 0.08, FRAME);
        }
    };
    for x in [upper - 4.6, upper - 1.7] {
        window(true, x, 1.6, top + 0.95, top + 2.8, near + 1.6);
    }
    for t in [near + 3., near + 4.7, near + 6.4, far - 4.] {
        window(false, t, 0.8, top + 0.95, top + 2.8, upper);
    }
    for i in (0..9).map(f64::from) {
        window(false, near + 1.7 + i * 2.55, 0.82, f + 0.75, f + 3.35, outer);
    }
    for x in [inner + 1.7, inner + 4.8] {
        window(true, x, 1.6, f + 0.6, f + 3.1, near);
    }
    // Recessed glass doors and the green name board on the side of the siding.
    let door = outer - 2.65;
    part(Mat::BASE, out(0.08), out(-0.02), door - 2., door + 2., f, f + 3.2, FRAME);
    part(Mat::PAINT, out(0.1), out(0.06), door - 1.9, door + 1.9, f + 0.06, f + 3.1, PANE);
    for i in (0..=4).map(f64::from) {
        part(Mat::STEEL, out(0.14), out(0.09), door - 1.93 + i * 0.94, door - 1.87 + i * 0.94, f, f + 3.1, RAIL);
    }
    part(Mat::STEEL, out(0.14), out(0.09), door - 1.9, door + 1.9, f + 2.26, f + 2.35, RAIL);
    part(Mat::CEMENT, out(0.62), out(-0.02), door - 2.35, door + 2.35, f + 3.2, f + 4.15, 0xb9b2a8);
    let board = |exit: &str| door_board(b, &st.stop.name, &st.stop.en, exit, "#747f28");
    b.face(board(""), at(out(0.65)), s * (door + aside), f + 3.67, 4.5, 0.3, facing, WHITE, 0.);
    // Entrance landing and the stair up to the footbridge.
    let plaza = out(5.6);
    let foot = out(17.2);
    let x0 = door - 1.9;
    let x1 = door + 1.9;
    let deck = 7.35;
    part(Mat::CEMENT, plaza, near, inner + 1.2, outer, ground - 0.4, f, 0xa9a89f);
    for y in [0.45, 1.05] {
        part(Mat::STEEL, plaza, near, inner + 1.2, inner + 1.25, f + y, f + y + 0.05, RAIL);
    }
    let steps = 34.;
    let rise = |t: f64| f + (deck - f) * (t - plaza) / (foot - plaza);
    for i in js::range(0., steps) {
        let t = plaza + (i + 0.5) * (foot - plaza) / steps;
        b.box_(Mat::CEMENT, at(t), s * (door + aside), rise(t) - 0.09, x1 - x0 - 0.1, 0.18, (plaza - foot) / steps + 0.03, 0xc3c1b8);
    }
    flight(b, p, plaza, foot, x0, x1, &rise);
    let land = foot - 3.4;
    // The covered walk to exit 1 passes between this stair and the road (44952, 44979, 44990).
    let cross = if moved { 23.9 } else { 30.2 };
    gallery(&part, x0, cross, land, foot, deck);
    // Clear the siding, whose centre is 16 to 17 m from the running road here.
    for x in [x0 + 0.6, js::min(22., cross - 1.9), cross - 0.6] {
        part(Mat::CEMENT, foot - 2.1, foot - 1.3, x - 0.4, x + 0.4, ground - 0.5, deck - 0.4, 0xb4b3aa);
    }
    // Lift shaft and the stair down to the road beside the gabled building.
    // It stands on the side of the building where the walk leaves no room beyond the gallery.
    let [from, side] = if moved { [foot + 3., cross - 2.8] } else { [foot, cross] };
    let lift = side + 1.35;
    part(Mat::GLASS, from - 2.9, from - 0.2, side, side + 2.7, ground, deck + 3.9, GREEN);
    for x in [side, side + 2.7] {
        for t in [from - 2.9, from - 0.2] {
            part(Mat::BASE, t - 0.08, t + 0.08, x - 0.08, x + 0.08, ground, deck + 4., RAIL);
        }
    }
    for y in js::upto(ground + 1.7, deck + 4., 1.9) {
        for t in [from - 2.9, from - 0.2] {
            part(Mat::BASE, t - 0.04, t + 0.04, side, side + 2.7, y - 0.05, y + 0.05, RAIL);
        }
    }
    part(Mat::BASE, from - 3.1, from, side - 0.2, side + 2.9, deck + 3.9, deck + 4.12, 0x8d9694);
    part(Mat::PAINT, from - 2.96, from - 2.89, lift - 0.7, lift + 0.7, ground + 0.1, ground + 2.2, 0x9fa5a5);
    let end = land - 12.4;
    let down = |t: f64| deck - (deck - ground) * (t - land) / (end - land);
    let l = cross - 3.4;
    let r = cross;
    for i in (0..40).map(f64::from) {
        let t = land + (i + 0.5) * (end - land) / 40.;
        b.box_(Mat::CEMENT, at(t), s * ((l + r) / 2. + aside), down(t) - 0.09, r - l - 0.1, 0.18, (land - end) / 40. + 0.03, 0xc3c1b8);
    }
    flight(b, p, land, end, l, r, &down);
    if !moved {
        gabled(b, &part, p, ground, board("1"), at(-38. - 2.4), s * 37., facing);
    }
}

type Part<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32);
/// Point at a distance along, away from the running road and up.
type Point<'a> = &'a dyn Fn(f64, f64, f64) -> Vector3;
/// Green-glass sides and a flat roof over one straight flight.
#[allow(clippy::too_many_arguments)]
fn flight(b: &Batch, p: Point, from: f64, to: f64, x0: f64, x1: f64, y: &dyn Fn(f64) -> f64) {
    let strip = |key: Mat, x: f64, low: f64, high: f64, color: u32| {
        b.quad(key, p(from, x, y(from) + low), p(to, x, y(to) + low), p(to, x, y(to) + high), p(from, x, y(from) + high), color, 1.)
    };
    for x in [x0, x1] {
        strip(Mat::BASE, x, -0.55, 0.18, 0xc7c8b4);
        strip(Mat::GLASS, x, 0.18, 2.55, GREEN);
        for h in [0.95, 1.75, 2.55] {
            b.rod(Mat::BASE, p(from, x, y(from) + h), p(to, x, y(to) + h), 0.045, RAIL, 0.09);
        }
        for i in (0..=6).map(f64::from) {
            let t = from + (to - from) * i / 6.;
            b.rod(Mat::BASE, p(t, x, y(t) - 0.1), p(t, x, y(t) + 2.6), 0.045, RAIL, 0.09);
        }
    }
    for (h, color) in [(-0.55, 0x8f918a), (2.62, 0xb6bcb8)] {
        b.quad(Mat::BASE, p(from, x0, y(from) + h), p(to, x0, y(to) + h), p(to, x1, y(to) + h), p(from, x1, y(from) + h), color, 1.);
    }
}

fn gallery(part: Part, x0: f64, x1: f64, t0: f64, t1: f64, y: f64) {
    part(Mat::CEMENT, t0, t1, x0, x1, y - 0.5, y, 0xb8b8ac);
    part(Mat::BASE, t0 - 0.15, t1 + 0.15, x0 - 0.15, x1 + 0.15, y + 2.62, y + 2.78, 0xb6bcb8);
    // The two stairs join the gallery on opposite sides.
    for (t, l, r) in [(t1, x0 + 3.8, x1), (t0, x0, x1 - 3.4)] {
        part(Mat::GLASS, t - 0.02, t + 0.02, l, r, y + 0.15, y + 2.62, GREEN);
        for h in [0.1, 0.95, 1.75] {
            part(Mat::BASE, t - 0.05, t + 0.05, l, r, y + h, y + h + 0.09, RAIL);
        }
        let n = js::round((r - l) / 1.9);
        for i in js::range_to(0., n) {
            part(Mat::BASE, t - 0.05, t + 0.05, l + (r - l) * i / n - 0.045, l + (r - l) * i / n + 0.045, y, y + 2.62, RAIL);
        }
    }
    part(Mat::GLASS, t0, t1, x0 - 0.02, x0 + 0.02, y + 0.15, y + 2.62, GREEN);
}

/// Grey ribbed building with the gable over exit 1, 28 by 15 m on the map.
#[allow(clippy::too_many_arguments)]
fn gabled(b: &Batch, part: Part, p: Point, ground: f64, board: Mat, front: f64, centre: f64, facing: f64) {
    let t0 = -38.;
    let t1 = -10.;
    let x0 = 29.5;
    let x1 = 44.5;
    let mid = (x0 + x1) / 2.;
    let eave = ground + 8.6;
    let ridge = ground + 12.7;
    let low = ground - 0.5;
    part(Mat::BASE, t0, t1, x0, x1, low, eave, PANEL);
    for t in [t0, t1] {
        b.quad(Mat::BASE, p(t, x0, eave), p(t, x1, eave), p(t, mid, ridge), p(t, mid, ridge), PANEL, 1.);
    }
    for (a, color) in [(x0 - 0.35, 0x8e9396), (x1 + 0.35, 0x8e9396)] {
        let drop = 0.35 * (ridge - eave) / (mid - x0);
        b.quad(
            Mat::BASE,
            p(t0 - 0.3, a, eave - drop + 0.1),
            p(t1 + 0.3, a, eave - drop + 0.1),
            p(t1 + 0.3, mid, ridge + 0.1),
            p(t0 - 0.3, mid, ridge + 0.1),
            color,
            1.,
        );
        part(Mat::BASE, t0 - 0.3, t1 + 0.3, a - 0.09, a + 0.09, eave - drop - 0.12, eave - drop + 0.12, 0x73797c);
    }
    // Paler horizontal bands on the front and both long sides.
    for i in (0..11).map(f64::from) {
        let y = ground + 0.95 + i * 1.08;
        let cut = if y > eave { (y + 0.4 - eave) / (ridge - eave) * (mid - x0) } else { 0. };
        if cut > mid - x0 - 0.5 {
            break;
        }
        part(Mat::BASE, t0 - 0.02, t0 + 0.02, x0 + cut, x1 - cut, y, y + 0.4, PALE);
        if y < eave - 0.5 {
            for x in [x0, x1] {
                part(Mat::BASE, t0, t1, x - 0.02, x + 0.02, y, y + 0.4, PALE);
            }
        }
    }
    let glass = |l: f64, r: f64, y0: f64, y1: f64, n: f64| {
        part(Mat::PAINT, t0 - 0.05, t0, l, r, ground + y0, ground + y1, 0x2b3134);
        for i in js::range_to(0., n) {
            part(Mat::BASE, t0 - 0.08, t0, l + (r - l) * i / n - 0.03, l + (r - l) * i / n + 0.03, ground + y0, ground + y1, 0x565d60);
        }
        for y in [y0, y1] {
            part(Mat::BASE, t0 - 0.08, t0, l, r, ground + y - 0.03, ground + y + 0.03, 0x565d60);
        }
    };
    // Seen from the front, the tall window is beside the lift and the siding.
    glass(mid - 2.4, mid + 2.2, 5.85, 7.5, 4.);
    glass(x0 + 1.7, x0 + 2.8, 0.9, 7.5, 1.);
    glass(mid - 2.8, mid + 2.8, 0.05, 3.3, 5.);
    part(Mat::BASE, t0 - 2.3, t0, mid - 3.9, mid + 3.9, ground + 3.3, ground + 4.75, 0x9da2a4);
    for x in [mid - 3.1, mid + 3.1] {
        part(Mat::STEEL, t0 - 2.1, t0, x - 0.18, x + 0.18, ground, ground + 3.3, 0xb6b6ab);
    }
    part(Mat::PAINT, t0 - 2.38, t0 - 2.3, mid - 3.8, mid + 3.8, ground + 3.98, ground + 4.5, 0x4b4744);
    b.face(board, front, centre, ground + 4.24, 7.5, 0.5, facing, WHITE, 0.);
    // Small paired windows above and below on the road side.
    for i in (0..8).map(f64::from) {
        for y in [1.2, 5.4] {
            let t = t0 + 3. + i * 2.9;
            part(Mat::PAINT, t - 0.42, t + 0.42, x1, x1 + 0.05, ground + y, ground + y + 1.05, 0x2b3134);
        }
    }
}
