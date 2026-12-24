//! Outer walls of Ttukseom, Guui and Konkuk University as seen from the
//! street, and the glazed walkway to exit 1 of Konkuk University. Sizes are
//! estimates in metres from the rail; the photographs are named in
//! docs/seoul-line2-streets.md.
use super::line2_finish::LINE_TWO_HALL;
use super::line2_houses::BESIDE_PLATFORM;
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::rail_street;
use crate::scene::verge::verge_land;

const JOINT: u32 = 0x77746c;

/// Guui (#19872): tall concrete panels under the windows, with a lip along
/// the lower edge over the open beams.
pub fn apron(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, f: f64, sill: f64) {
    const PANEL: u32 = 0xaaa79e;
    let (a, z) = (st.d - st.half, st.d + st.half);
    let (top, low) = (f + sill - 0.05, -2.25);
    let line = [
        P(x(-0.1), low - 0.02),
        P(x(-0.56), low - 0.02),
        P(x(-0.56), low + 0.2),
        P(x(-0.42), low + 0.28),
        P(x(-0.42), top - 0.2),
        P(x(-0.52), top - 0.2),
        P(x(-0.52), top),
        P(x(-0.12), top + 0.03),
    ];
    b.sweep(Mat::BASE, a, z, &line, PANEL, 2.4, 3.2);
    // A pour line half way up and the darker streaks under it.
    b.sweep(Mat::BASE, a, z, &[P(x(-0.424), -0.42), P(x(-0.424), -0.39)], JOINT, 1., 3.2);
    let n = js::round((z - a) / 3.1);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        b.box_(Mat::BASE, d, x(-0.424), (top + low) / 2., 0.012, top - low - 0.5, 0.035, JOINT);
    }
}

/// Ttukseom (#20695 and #29767): a strip of stained concrete under the
/// windows, below it a storey of grey blocks between two ledges, open only
/// where the ticket hall has its windows.
pub fn block_wall(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, f: f64, sill: f64, s: f64) {
    const CONCRETE: u32 = 0xa5a097;
    const BLOCK: u32 = 0x928b81;
    const BEAM: u32 = 0x9f978b;
    let (a, z) = (st.d - st.half, st.d + st.half);
    let top = f + sill - 0.05;
    b.sweep(Mat::BASE, a, z, &[P(x(-0.1), -1.02), P(x(-0.36), -1.02), P(x(-0.36), top), P(x(-0.12), top + 0.03)], CONCRETE, 2.4, 3.2);
    let n = js::round((z - a) / 4.3);
    for i in js::range_to(0., n) {
        b.box_(Mat::BASE, a + (z - a) * i / n, x(-0.364), (top - 1.02) / 2., 0.012, top + 0.9, 0.035, JOINT);
    }
    let (from, to) = (st.d - LINE_TWO_HALL, st.d + LINE_TWO_HALL);
    let open = station_hall(&b.course, st).filter(|hall| hall.windows.is_some()).map_or([to, to], |hall| [hall.a, hall.z]);
    for y in [-1.12, -4.86] {
        b.sweep(
            Mat::BASE,
            from,
            to,
            &[P(x(0.2), y - 0.12), P(x(-0.5), y - 0.12), P(x(-0.5), y + 0.12), P(x(0.2), y + 0.12)],
            CONCRETE,
            2.4,
            3.2,
        );
    }
    for (p, q) in [(from, js::max(from, open[0])), (js::min(to, open[1]), to)] {
        if q - p < 0.5 {
            continue;
        }
        b.sweep(Wall::Brick.material(), p, q, &[P(x(-0.2), -4.74), P(x(-0.2), -1.24)], BLOCK, Wall::Brick.pitch(), 3.2);
        // Small windows of the rooms behind it.
        for d in js::upto(p + 3.2, q - 2., 6.4) {
            b.box_(Mat::BASE, d, x(-0.21), -2.2, 0.05, 0.95, 1.9, 0x33414a);
            b.box_(Mat::GLASS, d, x(-0.245), -2.2, 0.02, 0.95, 1.9, 0x8fa6ad);
            for (u, along, tall) in [(0., 0.06, 0.95), (0.95, 0.06, 0.95), (-0.95, 0.06, 0.95)] {
                b.box_(Mat::STEEL, d + u, x(-0.26), -2.2, 0.06, tall, along, 0xa3a7a4);
            }
        }
    }
    // Edge beam of the hall floor and a pipe that follows the upper ledge.
    b.sweep(Mat::BASE, from, to, &[P(x(1.2), -5.9), P(x(-0.42), -5.9), P(x(-0.42), -4.98), P(x(0.2), -4.98)], BEAM, 2.4, 3.2);
    b.pipe(Mat::PAINT, from, to, x(-0.42), -1.42, 0.06, 0x6f6a62);
    // Green edge of the roof.
    let eave = f + 4.2;
    b.box_r(Mat::PAINT, st.d, x(-0.66), eave - 0.2, 0.05, 0.3, 2. * st.half, 0x5fa04e, 0., 0., s * 0.05);
}

/// Konkuk University (#4716, #24002 and #7603): grey panels with a green
/// line, the blue edge of the roof, a clad stair tower at the outbound end
/// and the walkway in turquoise glass to the building at exit 1.
pub fn konkuk_street(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    const PANEL: u32 = 0xb5b2a6;
    const GREEN: u32 = 0x4b8f63;
    const BLUE: u32 = 0x2f5f8f;
    let (a, z) = (st.d - st.half, st.d + st.half);
    let turn = b.course.dir * b.layout_sign(st.d);
    let at = |t: f64| st.d + t * b.course.dir;
    for (wall, s) in [(lo, -1.), (hi, 1.)] {
        let x = |out: f64| wall + s * out;
        let top = f + 0.98;
        b.sweep(Mat::BASE, a, z, &[P(x(0.02), -1.5), P(x(0.2), -1.5), P(x(0.2), top), P(x(0.04), top + 0.02)], PANEL, 2., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(x(0.206), f - 0.1), P(x(0.206), f + 0.22)], GREEN, 1., 3.2);
        let n = js::round((z - a) / 1.5);
        for i in js::range_to(0., n) {
            b.box_(Mat::BASE, a + (z - a) * i / n, x(0.206), (top - 1.5) / 2., 0.01, top + 1.46, 0.025, 0x8b887e);
        }
        b.sweep(Mat::BASE, a, z, &[P(x(0.206), 0.03), P(x(0.206), 0.06)], 0x8b887e, 1., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(x(0.3), 5.52), P(x(0.3), 5.9), P(x(-0.1), 5.98)], BLUE, 1., 3.2);
        // Tower beside the last bay.
        let map = s * turn;
        if map < 0. && BESIDE_PLATFORM {
            let (t0, t1) = (st.half - 7.6, st.half - 0.4);
            let (mid, l) = ((t0 + t1) / 2., t1 - t0);
            let (near, far) = (0.24, 3.9);
            let deep = far - near;
            // It stands on the pavement; over the road only the bay beside
            // the platform is left, on brackets.
            let c = &b.course;
            let land = verge_land(c);
            let stands = [t0, mid, t1].iter().all(|t| {
                [near, far].iter().all(|out| {
                    let p = b.coord(at(*t), x(*out), 0.);
                    land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 0.2))
                })
            });
            let street = rail_street(c, at(mid), x(far), st.ground.unwrap_or(0.) - c.frame(st.d).y);
            let (low, high) = (if stands { street - 0.8 } else { -1.5 }, 5.7);
            if stands {
                b.box_(Mat::GRANITE, at(mid), x((near + far) / 2.), street + 0.1, deep + 0.08, 1.8, l + 0.08, 0x85827b);
            } else {
                for t in [t0 + 0.6, mid, t1 - 0.6] {
                    b.rod(Mat::BASE, b.coord(at(t), x(0.1), -3.4), b.coord(at(t), x(far - 0.4), -1.6), 0.4, 0x9c9a92, 0.4);
                }
            }
            for (lower, upper, color) in [(low, 0.2, PANEL), (0.2, 0.62, GREEN), (0.62, 1.7, PANEL), (3.5, 3.9, GREEN), (3.9, high, PANEL)]
            {
                b.box_(Mat::BASE, at(mid), x((near + far) / 2.), (lower + upper) / 2., deep, upper - lower, l, color);
            }
            b.box_(Mat::GLASS, at(mid), x((near + far) / 2.), 2.6, deep - 0.08, 1.8, l - 0.08, 0x6d8587);
            for i in js::range_to(0., 5.) {
                b.box_(Mat::STEEL, at(t0 + l * i / 5.), x(far), 2.6, 0.08, 1.8, 0.08, 0x7f8583);
                b.box_(Mat::BASE, at(t0 + l * i / 5.), x(far + 0.004), (low + 0.2) / 2., 0.01, 0.2 - low, 0.03, 0x8b887e);
            }
            for y in js::upto(low + 1.2, 0., 1.2) {
                b.box_(Mat::BASE, at(mid), x((near + far) / 2.), y, deep + 0.012, 0.03, l + 0.012, 0x8b887e);
            }
            // Its roof carries the slope of the large one on outwards.
            b.box_r(Mat::PAINT, at(mid), x((near + far) / 2. + 0.2), high + 0.16, deep + 1.1, 0.2, l + 0.9, BLUE, 0., 0., -s * 0.14);
            walkway(b, st, &x, &at, f - UNDERPASS_DROP);
        }
    }
}

/// Exit 1 lies 24 m left of the outbound track; the walkway ends in the
/// building beside it. Its place along the station is an estimate.
fn walkway(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, at: &dyn Fn(f64) -> f64, floor: f64) {
    const GLASS: u32 = 0x45b5a8;
    const RIB: u32 = 0xc9cfcd;
    const MID: f64 = -69.8;
    const HALF_WIDTH: f64 = 2.9;
    const REACH: f64 = 15.5;
    let p = |t: f64, out: f64, y: f64| b.coord(at(MID + t), x(out), y);
    let block = |key: Mat, t: f64, out: f64, y: f64, along: f64, tall: f64, deep: f64, color: u32| {
        b.box_(key, at(MID + t), x(out), y, deep, tall, along, color);
    };
    let (from, mid) = (0.2, (REACH + 0.2) / 2.);
    let long = REACH - from;
    let wide = HALF_WIDTH * 2.;
    let head = floor + 2.7;
    block(Mat::TILE, 0., mid, floor - 0.06, wide, 0.12, long, 0xb9b7ae);
    block(Mat::BASE, 0., mid, floor - 0.42, wide - 0.1, 0.6, long, 0x8f9492);
    // Slatted soffit over the pavement, with round lamps.
    block(Mat::PAINT, 0., mid, floor - 0.76, wide + 0.3, 0.06, long, 0xd3cfbd);
    for i in js::range(0., js::floor(wide / 0.24)) {
        block(Mat::BASE, -HALF_WIDTH + 0.12 + i * 0.24, mid, floor - 0.794, 0.03, 0.01, long, 0x9c9888);
    }
    for i in js::range(0., 5.) {
        block(Mat::LAMP, 0., 1.8 + i * 3., floor - 0.8, 0.22, 0.02, 0.22, 0xf0efe4);
    }
    let bays = 6.;
    for k in [-1., 1.] {
        let u = k * HALF_WIDTH;
        block(Mat::PAINT, u + k * 0.08, mid, floor - 0.42, 0.14, 0.72, long, 0xd9dcd9);
        b.quad(Mat::GLASS, p(u, from, floor), p(u, REACH, floor), p(u, REACH, head), p(u, from, head), GLASS, 2.);
        for y in js::upto(floor + 0.2, head, 0.2) {
            block(Mat::PAINT, u, mid, y, 0.02, 0.012, long, 0x86cfc5);
        }
        for y in [floor + 0.03, floor + 1.1, head] {
            block(Mat::PAINT, u, mid, y, 0.09, 0.08, long, RIB);
        }
        for i in js::range_to(0., bays) {
            let o = from + long * i / bays;
            block(Mat::PAINT, u, o, (floor + head) / 2., 0.09, head - floor, 0.09, RIB);
            // Bowed fins stand off the glass from the edge of the floor to
            // the eaves.
            let bow = |v: f64| (u + k * (0.14 + 0.62 * js::sin(v * PI)), floor - 0.6 + v * (head - floor + 1.1));
            for j in js::range(0., 8.) {
                let ((t0, y0), (t1, y1)) = (bow(j / 8.), bow((j + 1.) / 8.));
                b.rod(Mat::PAINT, p(t0, o, y0), p(t1, o, y1), 0.24, RIB, 0.06);
            }
        }
    }
    // Low vault of the same glass on white tubes.
    let vault = |v: f64| (-(HALF_WIDTH + 0.25) * js::cos(v * PI), head + 0.95 * js::sin(v * PI));
    for j in js::range(0., 10.) {
        let ((t0, y0), (t1, y1)) = (vault(j / 10.), vault((j + 1.) / 10.));
        b.quad(Mat::GLASS, p(t0, from, y0), p(t1, from, y1), p(t1, REACH, y1), p(t0, REACH, y0), GLASS, 2.);
        for i in js::range_to(0., bays) {
            let o = from + long * i / bays;
            b.rod(Mat::PAINT, p(t0, o, y0 - 0.05), p(t1, o, y1 - 0.05), 0.05, RIB, 0.);
        }
        if j % 2. == 0. {
            b.rod(Mat::PAINT, p(t0, from, y0 - 0.05), p(t0, REACH, y0 - 0.05), 0.035, RIB, 0.);
        }
    }
    // Pairs of square columns in large tiles where the road leaves room.
    let c = &b.course;
    let land = verge_land(c);
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    for out in [6.2, 12.6] {
        for k in [-1., 1.] {
            let t = k * (HALF_WIDTH - 0.7);
            let q = p(t, out, 0.);
            if !land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(q.x, q.z, 0.6)) {
                continue;
            }
            let ground = rail_street(c, at(MID + t), x(out), street) - 0.8;
            let high = floor - 0.79;
            block(Mat::BASE, t, out, (ground + high) / 2., 0.86, high - ground, 0.86, 0xc6c4bb);
            for y in js::upto(ground + 1.4, high, 0.9) {
                block(Mat::BASE, t, out, y, 0.872, 0.02, 0.872, 0x7d7b74);
            }
            block(Mat::GRANITE, t, out, ground + 1.1, 0.9, 1.1, 0.9, 0x85827b);
        }
    }
}
