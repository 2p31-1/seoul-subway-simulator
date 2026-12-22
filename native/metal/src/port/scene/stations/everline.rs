//! src/scene/stations/everline.ts
//!
//! Yongin EverLine. One hall covers both tracks at every stop between
//! Gangnam Univ. and Jeondae·Everland. Sources are linked station by station
//! in docs/seoul-everline.md. Heights and bays are estimated from the people,
//! doors and vehicle in the photographs, in metres.
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, stairs};
use crate::scene::platform_access::underpass_steps;
use crate::scene::platform_details::platform_details;
use crate::scene::rail_ground::rail_foot;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::turnout::platform_end;

fn shed(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y112" | "Y113" | "Y114" | "Y115" | "Y116" | "Y121" | "Y122")
}
fn vault(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y117" | "Y118" | "Y119" | "Y120" | "Y123")
}
fn under(st: &Platform) -> bool {
    matches!(&*st.stop.code, "Y111" | "Y124")
}
/// Platforms above the ticket hall. The stairs lead down.
pub fn everline_upper(st: &Platform) -> bool {
    shed(st) || vault(st)
}
pub fn everline(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kk" && (everline_upper(st) || under(st))
}

const PALE: u32 = 0xc9c6bd;
const CLAD: u32 = 0xa79d8f;
const JOINT: u32 = 0x857d72;
const RAIL: u32 = 0xb9bcba;
const PANE: u32 = 0x9fc4c0;
pub fn everline_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    let a = platform_end(&b.course, st, -1.);
    let z = platform_end(&b.course, st, 1.);
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    b.sweep(Mat::CEMENT, a, z, &[P(lo, -1.36), P(lo, -0.42), P(hi, -0.42), P(hi, -1.36)], 0x8d8b85, 2.2, 3.2);
    if under(st) {
        lower_hall(b, st, aprons, labels, f, a, z, lo, hi);
    } else {
        train_hall(b, st, aprons, labels, f, gap / 2., a, z, lo, hi);
    }
}

struct Tone {
    beam: Option<u32>,
    ceiling: Option<u32>,
    post: Option<u32>,
}
fn paint(b: &Batch, st: &Platform) -> Tone {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let details = platform_details(&b.course.line.code, &st.stop.code, 0.);
    Tone { beam: details.beam.or(survey.beam), ceiling: details.ceiling.or(survey.ceiling), post: details.post_color.or(survey.post_color) }
}

fn train_hall(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, mid: f64, a: f64, z: f64, lo: f64, hi: f64) {
    let dir = b.course.dir;
    let tone = paint(b, st);
    let arched = vault(st);
    let beam = tone.beam.unwrap_or(0xa39d91);
    let ceiling = tint(tone.ceiling.unwrap_or(0x766f67), 1.9);
    let post = tone.post.unwrap_or(0xbeb8b0);
    let over = if arched { 0.95 } else { 1.25 };
    let l = lo - over;
    let r = hi + over;
    let half = (r - l) / 2.;
    let slit = 2.05;
    // The plain roofs rise towards Everland, steeply at first and then
    // almost level. The vaults keep one section along the whole platform.
    let crown = |d: f64| {
        if arched { f + 6.5 } else { f + 6.45 - 2. * js::pow((1. - js::max(-1., js::min(1., (d - st.d) * dir / (z - st.d)))) / 2., 1.7) }
    };
    let drop = |x: f64| if arched { -3.25 * js::pow(js::abs((x - mid) / half), 2.5) } else { 0. };
    let top = |d: f64, x: f64| crown(d) + drop(x);
    let follow = |d: f64, x: f64, h: f64| top(d, x) + h;
    let strip = |key: Mat, points: &[ProfilePoint], color: Shade| {
        let o = Sweep { height: Some(&follow), ..Default::default() };
        b.sweep_with(key, a - 1.1, z + 1.1, points, color, 1.4, if arched { 20. } else { 3.4 }, o);
    };
    let cuts: &[f64] = if arched { &[half, half * 0.86, half * 0.7, half * 0.52, half * 0.34, slit] } else { &[half, slit] };
    for s in [-1., 1.] {
        let row: Vec<f64> = cuts.iter().map(|q| mid + s * q).collect();
        strip(Mat::BASE, &row.iter().map(|&x| P(x, 0.31)).collect::<Vec<_>>(), 0xa9a79f.into());
        strip(Mat::BASE, &row.iter().map(|&x| P(x, 0.)).collect::<Vec<_>>(), ceiling.into());
        // Folded steel decking and its purlins.
        for q in js::upto(slit + 0.42, half - 0.2, 0.62) {
            strip(Mat::BASE, &[P(mid + s * q, -0.004), P(mid + s * (q + 0.08), -0.05), P(mid + s * (q + 0.16), -0.004)], ceiling.into());
        }
        for q in [slit, half * 0.45, half * 0.66, half * 0.85] {
            let x = mid + s * q;
            strip(Mat::PAINT, &[P(x - 0.055, 0.), P(x - 0.055, -0.17), P(x + 0.055, -0.17), P(x + 0.055, 0.)], beam.into());
        }
        let e = mid + s * half;
        strip(Mat::PAINT, &[P(e - s * 0.12, -0.1), P(e, -0.1), P(e, 0.38), P(e - s * 0.12, 0.38)], PALE.into());
        strip(
            Mat::PAINT,
            &[P(mid + s * slit, 0.28), P(mid + s * slit, 0.47), P(mid + s * (slit + 0.12), 0.47), P(mid + s * (slit + 0.12), 0.3)],
            PALE.into(),
        );
    }
    strip(Mat::GLASS, &[P(mid - slit, 0.4), P(mid, 0.4), P(mid + slit, 0.4)], 0xe4eff0.into());
    strip(Mat::PAINT, &[P(mid - 0.05, 0.41), P(mid - 0.05, 0.28), P(mid + 0.05, 0.28), P(mid + 0.05, 0.41)], beam.into());
    let segments: &[f64] = if arched { &[-1., -0.86, -0.7, -0.52, -0.34, -0.15, 0.15, 0.34, 0.52, 0.7, 0.86, 1.] } else { &[-1., 1.] };
    for d in [a - 1.1, z + 1.1] {
        for pair in segments.windows(2) {
            let [u, v] = [pair[0], pair[1]].map(|q| mid + q * half);
            b.rod(Mat::PAINT, b.coord(d, u, top(d, u) + 0.13), b.coord(d, v, top(d, v) + 0.13), 0.09, PALE, 0.56);
        }
    }
    let bays = js::round((z - a) / 5.);
    let pitch = (z - a) / bays;
    for i in js::range_to(0., bays) {
        let d = if i == 0. { a + 0.2 } else { if i == bays { z - 0.2 } else { a + i * pitch } };
        for pair in segments.windows(2) {
            let [u, v] = [pair[0], pair[1]].map(|q| mid + q * half);
            b.rod(Mat::PAINT, b.coord(d, u, top(d, u) - 0.24), b.coord(d, v, top(d, v) - 0.24), 0.1, beam, 0.4);
        }
        for s in [-1., 1.] {
            let wall = if s < 0. { lo } else { hi };
            let x = wall - s * 0.42;
            let y = top(d, x) - 0.35;
            if arched {
                b.box_(Mat::PAINT, d, x, (f + y) / 2., 0.34, y - f, 0.24, post);
            } else {
                b.pole(Mat::PAINT, d, x, (f + y) / 2., 0.19, y - f, post);
                b.box_(Mat::CEMENT, d, x, f + 0.2, 0.62, 0.4, 0.62, 0xa9a498);
            }
            // Floodlight on a short bracket and the hanging lamp over the aisle.
            b.box_(Mat::STEEL, d, x - s * 0.42, f + 2.96, 0.5, 0.045, 0.05, 0x8f908d);
            b.box_(Mat::PAINT, d, x - s * 0.72, f + 3.02, 0.34, 0.09, 0.3, 0xa9aaa5);
            if i == bays {
                continue;
            }
            let e = d + pitch / 2.;
            let q = mid + s * (slit + 1.7);
            let h = top(e, q);
            b.pole(Mat::STEEL, e, q, h - 0.31, 0.016, 0.5, 0x8d8e8b);
            b.pole(Mat::STEEL, e, q, h - 0.58, 0.17, 0.1, 0xa9aaa7);
            b.pole(Mat::LAMP, e, q, h - 0.64, 0.13, 0.03, 0xfff3df);
            for k in (1..4).map(f64::from) {
                let g = d + pitch * k / 4.;
                if s < 0. {
                    b.box_(Mat::PAINT, g, mid, top(g, mid) + 0.37, 2. * slit, 0.07, 0.06, beam);
                }
            }
        }
    }
    // Flat bracing below the glass at either end of the hall.
    for [u, v] in [[a + 0.2, a + pitch], [z - pitch, z - 0.2]] {
        for s in [-1., 1.] {
            b.rod(
                Mat::PAINT,
                b.coord(u, mid - s * slit, top(u, mid) - 0.12),
                b.coord(v, mid + s * slit, top(v, mid) - 0.12),
                0.045,
                beam,
                0.,
            );
        }
    }
    for s in [-1., 1.] {
        let wall = if s < 0. { lo } else { hi };
        glazing(b, a, z, wall, s, f, |d| top(d, wall) - (if arched { 0.12 } else { 0.06 }), arched);
        if arched {
            ribs(b, a, z, wall, s, f, top(st.d, wall + s * over));
        }
        end_screens(b, a, z, wall, s, f, top, (if s < 0. { aprons[0].right } else { aprons[aprons.len() - 1].left }) + s * 0.55);
    }
    for p in aprons.iter() {
        let s = js::or(p.fence, if p.left < mid { -1. } else { 1. });
        let wall = if s < 0. { p.left } else { p.right };
        opening(b, st, (p.left + p.right) / 2., f, labels, |d| top(d, (p.left + p.right) / 2.));
        lift(b, if dir * s < 0. { z - 2.6 } else { a + 2.6 }, (p.left + p.right) / 2., f);
        furniture(b, st, labels, wall, s, f, |d| top(d, wall), a, z, mid);
    }
    body(b, st, a, z, lo, hi, mid, labels);
}

// Transoms at 1 m, 1.45 m and 2.7 m. The lowest row holds the small vents.
fn glazing(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, top: impl Fn(f64) -> f64, arched: bool) {
    let frame = 0xa9a69c;
    let sill = if arched { f + 1.02 } else { f + 0.12 };
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(x, f - 0.5), P(x, sill), P(x - s * 0.12, sill), P(x - s * 0.12, f)],
        if arched { 0xb7b2a9 } else { 0xb0aca2 },
        1.2,
        3.2,
    );
    b.sweep_with(
        Mat::GLASS,
        a,
        z,
        &[P(x, 0.), P(x, 1.)],
        PANE,
        1.,
        3.4,
        Sweep { height: Some(&|d, _, h| if h != 0. { top(d) } else { sill }), ..Default::default() },
    );
    let bars: &[f64] = if arched { &[1.02, 1.5, 2.45] } else { &[0.12, 1., 1.42, 2.72] };
    for h in bars {
        b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.07, f + h), P(x - s * 0.07, f + h + 0.075), P(x + s * 0.05, f + h + 0.075)], frame, 1., 4.);
    }
    if !arched {
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(x - s * 0.07, -0.4), P(x - s * 0.07, -0.31), P(x + s * 0.05, -0.31)],
            frame,
            1.,
            3.4,
            Sweep { height: Some(&|d, _, h| top(d) + h), ..Default::default() },
        );
    }
    let n = js::round((z - a) / 1.66);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        let h = top(d);
        b.box_(Mat::PAINT, d, x, (h + sill) / 2., 0.13, h - sill, 0.075, frame);
    }
}

// Curved outer ribs with horizontal sun louvers, from the eaves to below
// the platform. The same section shows from both ends at Gimnyangjang.
fn ribs(b: &Batch, a: f64, z: f64, wall: f64, s: f64, f: f64, eave: f64) {
    let at = |t: f64| [wall + s * (0.12 + 1.05 * (1. - js::pow(t, 2.3)) + 0.5 * js::sin(PI * t)), eave - (eave - f + 1.75) * t];
    let n = js::round((z - a) / 2.5);
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        for j in (0..7).map(f64::from) {
            let [x, y] = at(j / 7.);
            let [u, v] = at((j + 1.) / 7.);
            b.rod(Mat::PAINT, b.coord(d, x, y), b.coord(d, u, v), 0.055, PALE, 0.2);
        }
    }
    for j in (1..11).map(f64::from) {
        let [x, y] = at(j / 12.);
        b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.09, y - 0.05), P(x + s * 0.09, y + 0.05)], PALE, 1., 20.);
    }
}

fn end_screens(b: &Batch, a: f64, z: f64, wall: f64, s: f64, f: f64, top: impl Fn(f64, f64) -> f64, edge: f64) {
    let w = js::abs(edge - wall);
    let frame = 0xa9a69c;
    for d in [a + 0.06, z - 0.06] {
        let n = 4.;
        for i in js::range(0., n) {
            let u = wall + (edge - wall) * i / n;
            let v = wall + (edge - wall) * (i + 1.) / n;
            b.quad(
                Mat::GLASS,
                b.coord(d, u, f + 0.1),
                b.coord(d, v, f + 0.1),
                b.coord(d, v, top(d, v) - 0.4),
                b.coord(d, u, top(d, u) - 0.4),
                PANE,
                1.,
            );
            b.box_(Mat::PAINT, d, v, (f + top(d, v) - 0.4) / 2., if i == n - 1. { 0.16 } else { 0.07 }, top(d, v) - 0.4 - f, 0.1, frame);
        }
        for h in [0.1, 1.02, 2.7, 3.75] {
            if f + h < top(d, wall) - 0.4 {
                b.box_(Mat::PAINT, d, (wall + edge) / 2., f + h, w, 0.075, 0.09, frame);
            }
        }
        // Stainless cabinet where the platform barrier meets the end ladder.
        let q = edge - s * 0.1;
        let out = if d < (a + z) / 2. { 1. } else { -1. };
        b.box_(Mat::STEEL, d + out * 0.42, q, f + 0.62, 0.42, 1.24, 0.5, 0x9c9f9e);
        b.box_(Mat::PAINT, d + out * 0.42, q - s * 0.216, f + 0.92, 0.012, 0.3, 0.36, 0xe6c62e);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d - out * 0.16, edge - s * 0.02 + k * 0.2, f + 2.1, 0.035, 4.2, 0.035, frame);
        }
        for j in (0..13).map(f64::from) {
            b.box_(Mat::STEEL, d - out * 0.16, edge - s * 0.02, f + 0.2 + j * 0.31, 0.4, 0.025, 0.025, frame);
        }
    }
}

fn opening(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs, top: impl Fn(f64) -> f64) {
    let d = st.d;
    underpass_steps(b, d, x, f);
    b.box_(Mat::BUMPS, d - 7.32, x, f + 0.013, 2.18, 0.025, 0.4, WHITE);
    // Green glass balustrade with a steel top rail around the stairwell.
    for s in [-1., 1.] {
        let q = x + s * 1.13;
        b.box_(Mat::GRANITE, d, q, f + 0.05, 0.13, 0.1, 14., 0xb6b7b6);
        b.box_(Mat::GLASS, d, q, f + 0.6, 0.02, 0.86, 13.9, 0x5fa79b);
        b.pipe(Mat::STEEL, d - 7., d + 7., q, f + 1.12, 0.03, RAIL);
        for i in (0..=8).map(f64::from) {
            b.box_(Mat::STEEL, d - 7. + i * 1.75, q, f + 0.58, 0.05, 1.08, 0.05, RAIL);
        }
    }
    b.box_(Mat::GLASS, d + 7., x, f + 0.6, 2.2, 0.86, 0.02, 0x5fa79b);
    b.box_(Mat::STEEL, d + 7., x, f + 1.12, 2.26, 0.06, 0.06, RAIL);
    let h = f + 2.95;
    let at = d - 7.5;
    let roof = top(at);
    b.box_(Mat::RUBBER, at, x, h, 2.35, 0.5, 0.14, 0x222b30);
    b.face(labels.exit, at - 0.075, x, h, 2.28, 0.46, 0., WHITE, 0.);
    b.face(labels.exit, at + 0.075, x, h, 2.28, 0.46, PI, WHITE, 0.);
    for s in [-1., 1.] {
        b.pole(Mat::STEEL, at, x + s * 0.8, (roof + h) / 2., 0.022, roof - h, 0x8b8d8b);
    }
}

fn lift(b: &Batch, d: f64, x: f64, f: f64) {
    let h = 2.85;
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * 1.02, f + h / 2., 0.03, h, 2.1, PANE);
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * 1.05, x + s * 1.02, f + h / 2., 0.15, h, 0.15, 0xa5a59f);
        }
        b.box_(Mat::GLASS, d + s * 1.05, x, f + h / 2., 1.9, h, 0.03, PANE);
        b.box_(Mat::STEEL, d + s * 1.07, x, f + 1.08, 1.02, 2.16, 0.05, 0x8b9190);
        b.box_(Mat::RUBBER, d + s * 1.1, x, f + 1.08, 0.02, 2.1, 0.03, 0x33383a);
    }
    b.box_(Mat::BASE, d, x, f + h + 0.12, 2.3, 0.26, 2.3, 0x9e9d97);
}

fn furniture(b: &Batch, st: &Platform, labels: &Signs, wall: f64, s: f64, f: f64, top: impl Fn(f64) -> f64, a: f64, z: f64, mid: f64) {
    let x = wall - s * 0.62;
    let dir = b.course.dir;
    // Timber seats on concrete feet below the windows.
    for off in [-12.5, 12.5] {
        let d = st.d + off * dir;
        for k in [-1., 1.] {
            b.box_(Mat::CEMENT, d + k * 0.92, x, f + 0.2, 0.42, 0.4, 0.26, 0xaaa69d);
        }
        b.box_(Mat::PAINT, d, x, f + 0.44, 0.48, 0.09, 2.5, 0xb98a56);
    }
    for off in [-12.5, -2.5, 12.5] {
        let d = st.d + off * dir;
        if d < a + 1.6 || d > z - 1.6 {
            continue;
        }
        let q = wall - s * 0.86;
        let y = f + 2.36;
        let h = top(d) - 0.35;
        b.box_(Mat::RUBBER, d, q, y, 0.09, 0.58, 2.9, 0x30333f);
        // The far face of the board is behind the glass.
        b.face(labels.name_for(-s == st.side), d, q - s * 0.05, y, 2.84, 0.54, -s * HALF, WHITE, 0.);
        for k in [-1., 1.] {
            b.pole(Mat::STEEL, d + k * 0.95, q, (h + y) / 2., 0.018, h - y, 0x8b8d8b);
        }
    }
    // Fire cabinet with the station plan, extinguisher and drinks machine.
    let c = st.d - 7.5 * dir;
    b.box_(Mat::STEEL, c, x, f + 0.98, 0.36, 1.96, 1.05, 0xa8abaa);
    b.box_(Mat::RUBBER, c - 0.26, x - s * 0.186, f + 1.45, 0.014, 0.5, 0.4, 0x25282b);
    b.box_(Mat::PAINT, c - 0.26, x - s * 0.197, f + 1.36, 0.01, 0.2, 0.2, 0xc42c31);
    b.box_(Mat::RED, c + 0.3, x - s * 0.19, f + 1.1, 0.03, 0.13, 0.13, 0xb42a29);
    b.box_(Mat::RED, c + 0.78, x, f + 0.27, 0.16, 0.5, 0.16, 0xb42a29);
    let v = st.d + 7.5 * dir;
    b.box_(Mat::PAINT, v, x, f + 0.93, 0.72, 1.84, 1.02, 0x2a7f4a);
    b.box_(Mat::LAMP, v, x - s * 0.366, f + 1.32, 0.012, 0.86, 0.82, 0x6f8693);
    b.box_(Mat::RUBBER, v, x - s * 0.37, f + 0.45, 0.014, 0.2, 0.7, 0x1b2422);
    // Double sided indicator above the edge of the platform.
    let near = (wall + mid) / 2. - s * 0.95;
    let d = st.d - 9.2 * dir;
    let h = f + 3.12;
    let roof = top(d);
    b.box_(Mat::RUBBER, d, near, h, 1.5, 0.42, 0.2, 0x262b2f);
    for k in [-1., 1.] {
        b.face(labels.led, d + k * 0.105, near, h, 1.42, 0.36, if k > 0. { PI } else { 0. }, WHITE, 0.);
        b.pole(Mat::STEEL, d, near + k * 0.5, (roof + h) / 2. + 0.6, 0.018, js::max(0.1, roof - h + 1.2), 0x8b8d8b);
    }
}

// Panelled ticket hall below the tracks. It meets the plaza at Dongbaek and
// Chodang and stands on the viaduct columns above a road or stream elsewhere.
fn body(b: &Batch, st: &Platform, a: f64, z: f64, lo: f64, hi: f64, axis: f64, labels: &Signs) {
    let c = &b.course;
    let l = lo - 0.16;
    let r = hi + 0.16;
    let mid = (l + r) / 2.;
    let u = a - 0.4;
    let v = z + 0.4;
    let foot = js::min(
        js::min(rail_foot(c, a, mid, -30., r - l, 1.), rail_foot(c, z, mid, -30., r - l, 1.)),
        rail_foot(c, st.d, mid, -30., r - l, 1.),
    );
    let bottom = if foot > -9.4 { js::min(-6.2, foot) } else { -6.2 };
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        b.sweep(Mat::BASE, u, v, &[P(x, bottom), P(x, 0.5), P(x - s * 0.3, 0.5)], CLAD, 1.6, 5.);
        for y in std::iter::successors(Some(-0.55), |y| Some(y - 1.12)).take_while(|&y| y > -6.) {
            b.sweep(Mat::BASE, u, v, &[P(x + s * 0.006, y), P(x + s * 0.006, y + 0.024)], JOINT, 1., 5.);
        }
        let n = js::round((v - u) / 1.9);
        for i in js::range(1., n) {
            b.box_(Mat::BASE, u + (v - u) * i / n, x + s * 0.004, (-6.2 + 0.5) / 2., 0.016, 6.7, 0.024, JOINT);
        }
        // Ticket hall window, vents and the louvred plant floor.
        let w = st.d - c.dir * (z - a) * 0.27;
        b.box_(Mat::GLASS, w, x + s * 0.03, -3.6, 0.04, 2.1, 9.6, 0x4d6f72);
        b.box_(Mat::RUBBER, w, x + s * 0.008, -3.6, 0.02, 2.1, 9.6, 0x33444a);
        for i in (0..=6).map(f64::from) {
            b.box_(Mat::PAINT, w - 4.8 + i * 1.6, x + s * 0.05, -3.6, 0.07, 2.16, 0.08, PALE);
        }
        for i in (0..4).map(f64::from) {
            b.box_(Mat::RUBBER, st.d + c.dir * (3. + i * 3.4), x + s * 0.02, -2.9, 0.03, 0.34, 0.62, 0x3a3f41);
        }
        b.box_(Mat::BASE, st.d, x + s * 0.03, -5.78, 0.05, 0.62, v - u, 0x918a80);
        for i in (0..4).map(f64::from) {
            b.box_(Mat::RUBBER, st.d, x + s * 0.06, -5.98 + i * 0.14, 0.02, 0.03, v - u, 0x5b5853);
        }
        b.face(labels.exterior, st.d + c.dir * (z - a) * 0.3, x + s * 0.05, -1.35, 6.4, 1.28, s * HALF, WHITE, 0.);
    }
    for d in [u, v] {
        b.box_(Mat::BASE, d, mid, (bottom - 1.3) / 2., r - l, -1.3 - bottom, 0.12, CLAD);
        for s in [-1., 1.] {
            let wall = if s < 0. { l } else { r };
            let edge = axis + s * (axis + st.edge + 0.17);
            b.box_(Mat::BASE, d, (wall + edge) / 2., -0.4, js::abs(wall - edge), 1.8, 0.12, CLAD);
        }
    }
    if bottom == -6.2 {
        b.sweep(Mat::CEMENT, u, v, &[P(l, bottom), P(r, bottom)], 0x9d9a92, 2.4, 5.);
    }
}

// Gangnam Univ. and Jeondae·Everland have the ticket hall over the tracks.
fn lower_hall(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, a: f64, z: f64, lo: f64, hi: f64) {
    let tone = paint(b, st);
    let mid = (lo + hi) / 2.;
    let dir = b.course.dir;
    let y = f + 3.62;
    let ceiling = tint(tone.ceiling.unwrap_or(0xa38e76), 1.9);
    let access = st.d;
    let panel = |u: f64, v: f64, l: f64, r: f64| {
        b.sweep(Mat::PAINT, u, v, &[P(l, y), P(r, y)], ceiling, 1.2, 20.);
    };
    let cx = |p: &Apron| (p.left + p.right) / 2.;
    let mut wells: Vec<f64> = aprons.iter().map(cx).collect();
    js::sort_by(&mut wells, |p, q| p - q);
    panel(a, access - 6., lo, hi);
    panel(access + 6., z, lo, hi);
    let mut from = lo;
    for x in &wells {
        panel(access - 6., access + 6., from, x - 1.17);
        from = x + 1.17;
    }
    panel(access - 6., access + 6., from, hi);
    let clear = |x: f64, d: f64| js::abs(d - access) > 6.1 || wells.iter().all(|q| js::abs(x - q) > 1.2);
    for x in js::upto(lo + 0.6, hi, 1.2) {
        if wells.iter().all(|q| js::abs(x - q) > 1.2) {
            b.sweep(Mat::BASE, a, z, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], JOINT, 1., 20.);
        } else {
            for [u, v] in [[a, access - 6.], [access + 6., z]] {
                b.sweep(Mat::BASE, u, v, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], JOINT, 1., 20.);
            }
        }
    }
    for d in js::upto(a + 0.6, z, 0.6) {
        if js::abs(d - access) > 6. {
            b.box_(Mat::BASE, d, mid, y - 0.004, hi - lo, 0.006, 0.02, JOINT);
        }
    }
    for p in aprons.iter() {
        let s = js::or(p.fence, if p.left < mid { -1. } else { 1. });
        let wall = if s < 0. { p.left } else { p.right };
        let edge = if s < 0. { p.right } else { p.left };
        let row = edge + s * 0.95;
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(row - 0.1, y - 0.01), P(row - 0.1, y - 0.07), P(row + 0.1, y - 0.07), P(row + 0.1, y - 0.01)],
            0xd6d6d0,
            1.,
            20.,
        );
        b.sweep(Mat::LAMP, a, z, &[P(row - 0.062, y - 0.074), P(row + 0.062, y - 0.074)], 0xeef2f4, 1., 20.);
        for d in js::upto(a + 2.4, z - 1., 2.4) {
            for q in [cx(p) - 1.55, cx(p) + 1.55] {
                if clear(q, d) {
                    b.box_(Mat::LAMP, d, q, y - 0.01, 0.6, 0.02, 1.18, 0xcfd8dc);
                    for j in (-2..=2).map(f64::from) {
                        b.box_(Mat::STEEL, d + j * 0.2, q, y - 0.026, 0.6, 0.02, 0.016, 0xd7d9d7);
                    }
                }
            }
        }
        // White mosaic columns with a flared metal head.
        for off in [-15.6, 10.2] {
            let d = st.d + off * dir;
            let x = cx(p);
            b.pole(Mat::TILE, d, x, (f + y - 0.72) / 2., 0.52, y - 0.72 - f, tone.post.unwrap_or(0xdcdcd8));
            b.pole(Mat::STEEL, d, x, f + 0.07, 0.54, 0.14, 0xb7b4ac);
            b.pole(Mat::STEEL, d, x, y - 0.76, 0.535, 0.09, 0xb7b4ac);
            for j in (0..4).map(f64::from) {
                b.pole(Mat::PAINT, d, x, y - 0.64 + j * 0.18, 0.58 + j * 0.075, 0.18, 0xa9a49a);
            }
        }
        stairs(b, st, cx(p), f, labels, false, y, access);
        glazing(b, a, z, wall, s, f, |_| y, false);
        end_screens(b, a, z, wall, s, f, |_, _| y + 0.4, edge + s * 0.55);
        furniture(b, st, labels, wall, s, f, |_| y, a, z, mid);
        for d in [a - 1.3, z + 1.3] {
            tower(b, d, wall - s * 1.55, f);
        }
    }
    // Glazed upper storey, light spandrel over the tracks and a turned-down roof.
    let top = f + 9.1;
    let u = a - 0.5;
    let v = z + 0.5;
    let l = lo - 0.3;
    let r = hi + 0.3;
    for s in [-1., 1.] {
        let x = if s < 0. { l } else { r };
        b.sweep(Mat::BASE, u, v, &[P(x, y - 0.1), P(x, y + 1.25)], CLAD, 1.6, 20.);
        b.sweep(Mat::STEEL, u, v, &[P(x, y + 1.25), P(x, top - 0.6)], 0x587478, 1., 20.);
        b.sweep(Mat::BASE, u, v, &[P(x, top - 0.6), P(x - s * 0.2, top - 0.18), P(x - s * 0.8, top)], 0xb4b2aa, 1., 20.);
        for h in [2.3, 3.35, 4.4] {
            b.sweep(Mat::PAINT, u, v, &[P(x + s * 0.05, y + h), P(x + s * 0.05, y + h + 0.07)], PALE, 1., 20.);
        }
        let n = js::round((v - u) / 1.6);
        for i in js::range_to(0., n) {
            b.box_(Mat::PAINT, u + (v - u) * i / n, x + s * 0.03, (y + 1.25 + top - 0.6) / 2., 0.09, top - y - 1.85, 0.07, PALE);
        }
        b.face(labels.exterior, st.d, x + s * 0.1, top - 1.35, 6.4, 1.28, s * HALF, WHITE, 0.);
    }
    b.sweep(Mat::BASE, u, v, &[P(l + 0.8, top), P(mid, top + 0.12), P(r - 0.8, top)], 0xa5a49e, 2., 20.);
    for d in [u, v] {
        let s = if d == u { -1. } else { 1. };
        b.box_(Mat::BASE, d, mid, y + 0.6, r - l, 1.4, 0.16, 0xaeaaa2);
        b.box_(Mat::STEEL, d, mid, (y + 1.3 + top - 0.4) / 2., r - l, top - y - 1.7, 0.1, 0x587478);
        b.box_(Mat::BASE, d, mid, top - 0.2, r - l - 0.7, 0.4, 0.3, 0xb4b2aa);
        for h in [2.3, 3.35, 4.4] {
            b.box_(Mat::PAINT, d + s * 0.06, mid, y + h, r - l, 0.07, 0.06, PALE);
        }
        for i in (0..=11).map(f64::from) {
            b.box_(Mat::PAINT, d + s * 0.06, l + (r - l) * i / 11., (y + 1.3 + top - 0.4) / 2., 0.07, top - y - 1.7, 0.06, PALE);
        }
    }
}

// Open steel lift tower outside each corner of the over-track building.
fn tower(b: &Batch, d: f64, x: f64, f: f64) {
    let h = f + 8.3;
    let base = -1.2;
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            b.box_(Mat::PAINT, d + k * 0.95, x + s * 1.05, (h + base) / 2., 0.2, h - base, 0.2, 0xaaa9a3);
        }
    }
    for y in [f + 0.1, f + 2.7, f + 5.4, h] {
        for s in [-1., 1.] {
            b.box_(Mat::PAINT, d, x + s * 1.05, y, 0.18, 0.2, 1.9, 0xaaa9a3);
            b.box_(Mat::PAINT, d + s * 0.95, x, y, 2.1, 0.2, 0.18, 0xaaa9a3);
        }
    }
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * 1.02, (h + f) / 2., 0.03, h - f, 1.8, PANE);
        b.box_(Mat::GLASS, d + s * 0.92, x, (h + f) / 2., 2., h - f, 0.03, PANE);
        for y in [f + 0.1, f + 2.7] {
            b.rod(Mat::PAINT, b.coord(d + s * 0.98, x - 1., y), b.coord(d + s * 0.98, x + 1., y + 2.6), 0.05, 0xaaa9a3, 0.);
        }
    }
    b.box_(Mat::BASE, d, x, h + 0.12, 2.4, 0.16, 2.2, 0xa5a49e);
}
