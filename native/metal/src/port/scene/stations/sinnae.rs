//! src/scene/stations/sinnae.ts
use crate::scene::wire_height::wire_height;
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::catenary::supports_on;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::{OPEN_PAVING, PAVING_PITCH};
use crate::scene::signs::Signs;
use super::platform_charts::wall_chart;
use super::sinnae_lobby::{FOOT, Lobby, RIB, ROOF, WIDE};

// Pale panels with bright seams over a light stone skirting (#30556).
const PANEL: u32 = if WEB_LOOK { 0xa9aaab } else { 0xe4e3e2 };
const JOINT: u32 = if WEB_LOOK { 0x8f9193 } else { 0xf4f4f3 };
const SKIRTING: u32 = if WEB_LOOK { 0x7d7a75 } else { 0xa8a49e };
const DARK: u32 = 0x2d2f31;
const DUCT: u32 = 0x8b8e8f;
const TRAY: u32 = 0x6d6f70;
/// Taupe panels and their paler eaves on the outside (#45526).
const SHELL: u32 = if WEB_LOOK { 0xb9b7b0 } else { 0xc8bcae };
const EAVES: u32 = 0xc0b3a7;
const SEAM: u32 = 0x8f857a;

/// Sinnae on Line 6 is one road and one platform inside a hall at ground
/// level beside the depot. Seen in the photographs of the platform: the panel
/// wall with its high strip window, square piers, bare dark ceiling with ducts
/// and trays, light strip over the doors, benches, boards and the end door.
/// The track side is open to the depot: woods, a mast and rusty rails show
/// through the windows of a standing train (#7063, #7070). The kerb and the
/// columns on that side were not in any photograph. They are plain estimates.
/// The outside follows #45526, which shows one end of it beside the lobby.
/// Sources are listed in docs/seoul-underground-platforms.md.
pub fn sinnae_station(b: &Batch, st: &Platform, apron: &Apron, labels: &Signs, f: f64, ground: f64) {
    let s = st.side;
    let (a, z, e) = (st.d - st.half, st.d + st.half, st.edge);
    let ahead = b.course.dir > 0.;
    let back = if s > 0. { apron.right } else { -apron.left };
    let far = -2.86;
    let roof = f + 5.72;
    // Everything below is laid out across the track, positive to the platform.
    let run = |key: Mat, [lo, hi]: [f64; 2], points: &[[f64; 2]], color: u32| {
        let points: Vec<_> = points.iter().map(|&[x, y]| P(s * x, y)).collect();
        b.sweep(key, lo, hi, &points, color, 2., 3.2);
    };
    // The wide end lies towards Bonghwasan. Seen towards it the train stands on
    // the right (#7060), and the platform is south of the track. It meets the
    // lobby beside the Korail house, which the map puts at that end.
    let way = -b.course.dir;
    let end = st.d + way * st.half;
    let lobby = end - way * WIDE;
    let (lo, hi) = if ahead { (lobby, z) } else { (a, lobby) };
    let (u, v) = if ahead { (a, lobby) } else { (lobby, z) };
    // The stairs of the lobby take the outer part of it.
    let foot = end - way * FOOT;
    let flat = if WEB_LOOK { [u, v] } else { [js::min(lobby, foot), js::max(lobby, foot)] };
    let deep = back + 5.4;
    let (whole, walled, wide) = ([a, z], [lo, hi], [u, v]);

    // Platform wall: flush panels, a stone skirting and the strip window.
    let (sill, head) = (f + 3.36, f + 4.18);
    run(Mat::BASE, walled, &[[back, f], [back, sill]], PANEL);
    run(Mat::BASE, walled, &[[back - 0.02, f], [back - 0.02, f + 0.17]], SKIRTING);
    for y in [1.02, 2.34] {
        run(Mat::BASE, walled, &[[back - 0.004, f + y], [back - 0.004, f + y + 0.016]], JOINT);
    }
    for d in js::upto(1.2, hi - lo, 2.4).map(|t| lobby - way * t) {
        b.box_(Mat::BASE, d, s * (back - 0.002), (f + sill) / 2. + 0.09, 0.008, sill - f - 0.18, 0.016, JOINT);
    }
    run(Mat::LIGHT, walled, &[[back + 0.09, sill], [back + 0.09, head]], 0xc3cbd0);
    run(Mat::BASE, walled, &[[back, sill], [back + 0.14, sill]], PANEL);
    run(Mat::BASE, walled, &[[back, head], [back, roof]], DARK);
    for d in js::through(lo, hi, 1.2) {
        b.box_(Mat::STEEL, d, s * (back + 0.06), (sill + head) / 2., 0.06, head - sill, 0.055, 0x57595a);
    }
    // Square piers carry the roof, one to every third panel joint.
    let piers: Vec<f64> = js::upto(4.6, hi - lo - 1., 9.6).map(|t| lobby - way * t).collect();
    for &d in &piers {
        b.box_(Mat::BASE, d, s * (back - 0.44), (f + roof) / 2., 0.92, roof - f, 1.3, PANEL);
        b.box_(Mat::BASE, d, s * (back - 0.44), f + 0.085, 0.95, 0.17, 1.33, SKIRTING);
    }
    // The lobby is deeper. Two free piers and dark walls frame it.
    b.sweep(OPEN_PAVING, u, v, &[P(s * back, f), P(s * deep, f)], 0xa7a198, PAVING_PITCH, 3.2);
    if WEB_LOOK {
        run(Mat::BASE, wide, &[[deep, f], [deep, f + 3.]], DARK);
        run(Mat::GLASS, wide, &[[deep, f + 3.], [deep, roof]], 0x9fb0b4);
    }
    for t in [0.3, 0.76] {
        b.box_(Mat::BASE, lobby + way * WIDE * t, s * (back + 0.1), (f + roof) / 2., 1.1, roof - f, 1.1, PANEL);
    }
    b.box_(Mat::BASE, lobby, s * (back + deep) / 2., (f + roof) / 2., deep - back, roof - f, 0.2, PANEL);

    // Dark slab and joists above the services.
    run(Mat::BASE, whole, &[[far, roof], [back + 0.1, roof]], DARK);
    run(Mat::BASE, flat, &[[back, roof], [deep, roof]], DARK);
    for d in js::upto(a + 2.4, z, 4.8) {
        b.box_(Mat::BASE, d, s * (far + back) / 2., roof - 0.17, back - far, 0.34, 0.24, 0x242628);
    }
    // Sheet-metal duct over the middle, trays and pipes either side.
    let middle = (e + back) / 2.;
    let inside = [a + 1., z - 1.];
    let duct = [
        [middle - 0.36, roof - 0.62],
        [middle - 0.36, roof - 1.02],
        [middle + 0.36, roof - 1.02],
        [middle + 0.36, roof - 0.62],
        [middle - 0.36, roof - 0.62],
    ];
    run(Mat::STEEL, inside, &duct, DUCT);
    for d in js::upto(a + 2.6, z - 1., 2.4) {
        b.box_(Mat::STEEL, d, s * middle, roof - 0.82, 0.79, 0.45, 0.045, 0x9b9e9f);
    }
    for (x, w) in [(middle + 0.86, 0.36), (middle + 1.36, 0.3)] {
        let tray = [[x - w / 2., roof - 0.78], [x - w / 2., roof - 0.88], [x + w / 2., roof - 0.88], [x + w / 2., roof - 0.78]];
        run(Mat::STEEL, inside, &tray, TRAY);
    }
    for (x, y, r) in [(middle - 0.66, 0.74, 0.055), (middle - 0.86, 0.94, 0.04), (back - 0.2, 1.12, 0.05)] {
        for d in js::upto(a + 1., z - 1., 12.) {
            b.pipe(Mat::PAINT, d, js::min(d + 12., z - 1.), s * x, roof - y, r, 0xa6a8a7);
        }
    }
    for d in js::upto(a + 2.4, z - 1., 4.8) {
        for x in [middle - 0.5, middle + 0.5, middle + 1.6] {
            b.box_(Mat::STEEL, d, s * x, roof - 0.5, 0.022, 0.76, 0.022, 0x77797a);
        }
    }

    // A continuous bright strip hangs over the screen doors.
    let (lamp, low) = (e + 0.62, f + 3.52);
    let strip = [a + 0.5, z - 0.5];
    run(Mat::LAMP, strip, &[[lamp - 0.31, low], [lamp + 0.31, low]], 0xf4f8ff);
    let case = [[lamp - 0.33, low + 0.01], [lamp - 0.33, low + 0.1], [lamp + 0.33, low + 0.1], [lamp + 0.33, low + 0.01]];
    run(Mat::STEEL, strip, &case, 0xb9bcbd);
    for d in js::upto(a + 2., z, 4.8) {
        for x in [-0.25, 0.25] {
            b.box_(Mat::STEEL, d, s * (lamp + x), (low + 0.1 + roof) / 2., 0.02, roof - low - 0.1, 0.02, 0x77797a);
        }
    }

    // Benches of reddish brown slats on grey frames, and framed name boards.
    let plaque = labels.plaque.as_ref().unwrap();
    for (i, d) in piers.iter().map(|d| d - way * 4.8).enumerate() {
        if js::abs(d - lobby) > hi - lo - 2. {
            continue;
        }
        if i % 2 == 0 {
            let edge = plaque.edge.unwrap_or(0xa8522b);
            b.box_(Mat::BASE, d, s * (back - 0.02), f + 1.83, 0.04, plaque.height, plaque.width, edge);
            let (w, h) = (plaque.width - 0.09, plaque.height - 0.09);
            b.face(labels.name_for(false), d, s * (back - 0.045), f + 1.83, w, h, -s * HALF, WHITE, 0.);
        }
        if i % 4 != 3 {
            let places: &[f64] = if i % 2 != 0 { &[0.] } else { &[-1.02, 1.02] };
            for o in places {
                seat(b, d + o, s * (back - 0.42), f);
            }
        }
        // A framed row of maps with an extinguisher beside it fills a free bay
        // (7066, 7069, 45498). Which bays is an estimate.
        if !WEB_LOOK && i % 8 == 3 {
            if let Some(charts) = &labels.charts {
                wall_chart(b, charts, d, s * back, -s, f, true, None);
                b.box_(Mat::PAINT, d + 1.75, s * (back - 0.14), f + 0.28, 0.13, 0.44, 0.13, 0xb8231c);
                b.box_(Mat::RUBBER, d + 1.75, s * (back - 0.14), f + 0.54, 0.09, 0.08, 0.05, 0x1c1e20);
            }
        }
    }
    // Dark hanging signs across the platform, one in three bays.
    for d in piers.iter().skip(1).step_by(3).map(|d| d - way * 2.2) {
        let (x, w) = (s * (middle + 0.1), 2.6);
        b.box_(Mat::RUBBER, d, x, f + 3.06, w, 0.42, 0.14, 0x232527);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + k * w * 0.42, (f + 3.27 + roof) / 2., 0.036, roof - f - 3.27, 0.036, 0x494b4c);
        }
        b.face(labels.platform, d - 0.075, x, f + 3.06, w - 0.12, 0.4, 0., WHITE, 0.);
        b.face(labels.platform, d + 0.075, x, f + 3.06, w - 0.12, 0.4, PI, WHITE, 0.);
    }

    // Both ends close the platform with a dark wall and a glazed door.
    for d in [a, z] {
        let wide = if d == if ahead { a } else { z } { if WEB_LOOK { deep } else { back + 0.1 } } else { back };
        let door = e + 1.25;
        let slab = |x0: f64, x1: f64, y0: f64, y1: f64| {
            b.box_(Mat::BASE, d, s * (x0 + x1) / 2., (y0 + y1) / 2., x1 - x0, y1 - y0, 0.16, DARK);
        };
        slab(e + 0.2, door - 0.5, f, f + 2.25);
        slab(door + 0.5, wide, f, f + 2.25);
        slab(e + 0.2, wide, f + 2.25, f + 3.1);
        b.box_(Mat::GLASS, d, s * door, f + 1.1, 0.9, 2.06, 0.05, 0xb6c4c8);
        for k in [-0.47, 0.47] {
            b.box_(Mat::STEEL, d, s * (door + k), f + 1.11, 0.06, 2.22, 0.1, 0x55585a);
        }
        b.box_(Mat::LIGHT, d, s * (e + wide) / 2., (f + 3.1 + roof) / 2., wide - e, roof - f - 3.1, 0.06, 0xaeb7bb);
        for x in js::upto(e + 0.6, wide, 1.2) {
            b.box_(Mat::STEEL, d, s * x, (f + 3.1 + roof) / 2., 0.06, roof - f - 3.1, 0.1, 0x55585a);
        }
    }

    if WEB_LOOK {
        run(Mat::BASE, whole, &[[far, ground], [far, roof]], 0x77797a);
        run(Mat::BASE, whole, &[[far - 0.2, ground], [far - 0.2, roof + 0.5]], SHELL);
    } else {
        open_side(b, whole, s, far, [ground, f, roof]);
        shell_trim(b, walled, s, back + 0.3, ground, [sill, head, roof + 0.5]);
        Lobby { b, end, way, side: s, back, deep, floor: f, ground, roof }.draw();
    }
    // Estimated plain shell: the outer faces.
    run(Mat::BASE, walled, &[[back + 0.3, ground], [back + 0.3, sill]], SHELL);
    run(Mat::BASE, walled, &[[back + 0.3, head], [back + 0.3, roof + 0.5]], SHELL);
    if WEB_LOOK {
        run(Mat::BASE, wide, &[[deep + 0.2, ground], [deep + 0.2, f + 3.]], SHELL);
        run(Mat::BASE, wide, &[[back + 0.5, roof + 0.36], [deep + 0.45, roof + 0.3]], 0x6e7274);
    }
    let (hill, eave) = ([far - 0.45, roof + 0.5], [back + 0.55, roof + 0.36]);
    run(Mat::BASE, whole, &[hill, eave], if WEB_LOOK { 0x6e7274 } else { ROOF });
    if !WEB_LOOK {
        // Ribs of the metal roof (#45537).
        for d in js::upto(a + 0.6, z, 0.6) {
            let [e, g] = [hill, eave].map(|[x, y]| b.coord(d, s * x, y + 0.01));
            b.rod(Mat::BASE, e, g, 0.02, RIB, 0.);
        }
    }
    for d in [a, z] {
        b.box_(Mat::BASE, d, s * (far + back) / 2., roof + 0.2, back - far + 0.6, 0.5, 0.2, SHELL);
    }
    // The contact wire hangs straight from the slab inside the hall.
    let wire = wire_height(&b.course, (a + z) / 2.);
    if wire != 0. {
        supports_on(&b.course, a + 2., z - 2., |d, _| {
            b.box_(Mat::STEEL, d, 0., (wire + 0.24 + roof) / 2., 0.07, roof - wire - 0.24, 0.07, 0x7e8283);
            b.pole(Mat::BASE, d, 0., wire + 0.42, 0.07, 0.26, 0x9a5b41);
        });
    }
}

/// Seams, eaves and downpipes on the outside of a wall at `x`. The window lies
/// between `sill` and `head`.
fn shell_trim(b: &Batch, [a, z]: [f64; 2], s: f64, x: f64, ground: f64, [sill, head, top]: [f64; 3]) {
    for y in js::upto(ground + 1.2, top - 0.6, 1.2).filter(|y| *y < sill - 0.1 || *y > head + 0.1) {
        b.sweep(Mat::BASE, a, z, &[P(s * (x + 0.006), y), P(s * (x + 0.006), y + 0.02)], SEAM, 2., 3.2);
    }
    let (low, out) = (top - 0.46, x + 0.32);
    let eaves = [P(s * x, low), P(s * out, low), P(s * out, top + 0.02), P(s * x, top + 0.02)];
    b.sweep(Mat::BASE, a, z, &eaves, EAVES, 2., 3.2);
    let middle = (a + z) / 2.;
    let steps = js::floor(((z - a) / 2. - 0.6) / 19.2);
    for d in js::through(-steps, steps, 1.).map(|k| middle + k * 19.2) {
        b.box_(Mat::STEEL, d, s * (x + 0.09), (ground + low) / 2., 0.14, low - ground, 0.14, 0xb5afa8);
    }
}

/// Track side of the hall: a kerb below the windows of the train, columns and
/// the edge beam they carry. The columns count from the middle of the platform,
/// so they stand in the same places for both directions.
fn open_side(b: &Batch, [a, z]: [f64; 2], s: f64, far: f64, [ground, f, roof]: [f64; 3]) {
    const BAY: f64 = 9.6;
    let (inner, outer) = (far, far - 0.34);
    let strip = |key: Mat, points: &[[f64; 2]], color: u32| {
        let points: Vec<_> = points.iter().map(|&[x, y]| P(s * x, y)).collect();
        b.sweep(key, a, z, &points, color, 2., 3.2);
    };
    let kerb = f - 0.35;
    if kerb > ground {
        strip(Mat::CEMENT, &[[inner, ground], [inner, kerb], [outer, kerb], [outer, ground]], 0x8d8e8b);
    }
    let low = roof - 0.62;
    strip(Mat::BASE, &[[inner, roof], [inner, low], [outer, low]], DARK);
    strip(Mat::BASE, &[[outer, low], [outer, roof + 0.5]], SHELL);
    let (foot, middle) = (js::max(kerb, ground), (a + z) / 2.);
    let steps = ((z - a) / 2. - 0.3) / BAY;
    for d in js::through(-js::floor(steps), steps, 1.).map(|k| middle + k * BAY) {
        b.box_(Mat::BASE, d, s * (inner + outer) / 2., (foot + low) / 2., 0.3, low - foot, 0.4, PANEL);
    }
}

fn seat(b: &Batch, d: f64, x: f64, f: f64) {
    for o in [-1., 0., 1.] {
        b.box_(Mat::PAINT, d, x + o * 0.15, f + 0.43, 0.14, 0.05, 1.8, 0x7a3f2c);
    }
    for o in [-0.88, 0.88] {
        for q in [-0.21, 0.21] {
            b.box_(Mat::STEEL, d + o, x + q, f + 0.27, 0.05, 0.54, 0.05, 0x9a9d9e);
        }
        b.box_(Mat::STEEL, d + o, x, f + 0.55, 0.47, 0.05, 0.05, 0x9a9d9e);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.2, 2.6, 0., WHITE, -HALF);
}

/// Blue square with a yellow figure for wheelchair users, painted behind the
/// studs of one door (#40244). Which door carries it is an estimate.
pub fn wheelchair_mark(b: &Batch, d: f64, edge: f64, s: f64, f: f64) {
    const YELLOW: u32 = 0xc9a93c;
    const BLUE: u32 = 0x3c5590;
    // Flat on the floor, like every print there.
    let (h, mid) = (f + super::floor_print::SHEET, edge + s * 1.45);
    // u runs along the platform, v from the figure's feet up, away from the edge.
    let p = |u: f64, v: f64, lift: f64| b.coord(d + u, mid + s * v, h + lift);
    let pane = |u: f64, v: f64, w: f64, t: f64, color: u32, lift: f64| {
        let at = |i: f64, j: f64| p(u + i * w / 2., v + j * t / 2., lift);
        b.quad(Mat::BASE, at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.), color, 1.);
    };
    pane(0., 0., 0.9, 0.9, YELLOW, 0.);
    pane(0., 0., 0.9 - 0.05, 0.9 - 0.05, BLUE, 0.002);
    wheelchair_figure(b, &p, [YELLOW, BLUE]);
}
/// The figure on a square of 0.9 m. `p` takes metres to the right, up and off
/// the ground of the sign.
pub fn wheelchair_figure(b: &Batch, p: &impl Fn(f64, f64, f64) -> crate::geom::Vector3, [ink, ground]: [u32; 2]) {
    let pane = |u: f64, v: f64, w: f64, t: f64, color: u32, lift: f64| {
        let at = |i: f64, j: f64| p(u + i * w / 2., v + j * t / 2., lift);
        b.quad(Mat::BASE, at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.), color, 1.);
    };
    let disc = |u: f64, v: f64, r: f64, color: u32, lift: f64| {
        for i in [0., 1., 2., 3.] {
            let at = |k: f64| {
                let turn = k * HALF / 3. + i * HALF;
                p(u + r * js::cos(turn), v + r * js::sin(turn), lift)
            };
            b.quad(Mat::BASE, at(0.), at(1.), at(2.), at(3.), color, 1.);
            b.quad(Mat::BASE, p(u, v, lift), at(0.), at(3.), at(3.), color, 1.);
        }
    };
    disc(0.02, -0.12, 0.2, ink, 0.004);
    disc(0.02, -0.12, 0.14, ground, 0.006);
    disc(-0.06, 0.29, 0.065, ink, 0.008);
    pane(-0.05, 0.08, 0.09, 0.28, ink, 0.008);
    pane(0.05, 0.02, 0.24, 0.07, ink, 0.008);
    pane(0.17, -0.13, 0.07, 0.28, ink, 0.008);
}
