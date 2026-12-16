//! Missing lineside screens in K1/m1 038, 039, 047 and 057.
//! Northbound cab stills: https://youtu.be/vVKWyFbRGKY (seconds below).
//! The limits and panel heights are visual estimates, not survey dimensions.
use super::*;
use crate::mesh::GLASS;

// Panel tops above rail and their finishes, from the concrete footing up.
const HOEGI: &[(f32, u32)] = &[
    (2.62, 0x767567),
    (3.42, GLASS | 0x94a59a),
    (4.22, GLASS | 0x94a59a),
];
const IMUN: &[(f32, u32)] = &[(1.54, 0x908979), (2.82, 0x837c6e), (3.98, 0x756f61)];
const DOBONG: &[(f32, u32)] = &[
    (1.18, 0x729957),
    (2.20, 0x93b873),
    (3.16, 0xacc99a),
    (3.94, GLASS | 0xa3b4a6),
];
const JIHAENG: &[(f32, u32)] = &[
    (1.32, 0x99bc72),
    (2.37, 0xa9a497),
    (3.43, 0x989487),
    (4.27, 0x848479),
];

pub(super) fn draw(m: &mut Mesh, route: &Route, lo: f32, hi: f32) {
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
        return;
    }
    for pair in route.stops.windows(2) {
        if pair[1].d <= lo || pair[0].d >= hi {
            continue;
        }
        let (south, north) = if route.dir < 0 {
            (&pair[0], &pair[1])
        } else {
            (&pair[1], &pair[0])
        };
        // Fractions run south to north on each track. Keep the walls off the
        // station fans and the mapped sidings at both ends of the Imun curve.
        let mut wall = |from: f32, to: f32, side: f32, panels: &[(f32, u32)]| {
            let at = |t: f32| south.d + (north.d - south.d) * t;
            let (a, b) = (at(from), at(to));
            let first = a.min(b);
            let last = a.max(b);
            if last <= lo || first >= hi {
                return;
            }
            let s = -side * route.dir as f32;
            screen(m, route, lo..hi, first..last, s, panels);
        };
        match (south.code.as_str(), north.code.as_str()) {
            // 4460–4480: dark lower panels, two exposed upper bays.
            ("123", "122") => {
                wall(0.36, 0.77, -1., HOEGI);
                wall(0.36, 0.73, 1., HOEGI);
            }
            // 4560–4590: solid wall on the right, not across the left verge.
            ("122", "121") => wall(0.35, 0.78, 1., IMUN),
            // 5670–5690: green left wall ends before the wooded bank.
            ("114", "113") => {
                // Leave the mapped cross street at 42% clear.
                wall(0.19, 0.40, -1., DOBONG);
                wall(0.44, 0.57, -1., DOBONG);
            }
            // 7480–7520: green lower band on both sides of the straight.
            ("104", "103") => {
                wall(0.26, 0.68, -1., JIHAENG);
                wall(0.26, 0.68, 1., JIHAENG);
            }
            _ => {}
        }
    }
}

fn screen(
    m: &mut Mesh,
    route: &Route,
    window: std::ops::Range<f32>,
    run: std::ops::Range<f32>,
    s: f32,
    panels: &[(f32, u32)],
) {
    let frame = |d| {
        let mut f = route.sample(d);
        // Outside base()'s 2.65 m parapet and overhead()'s 2.27 m mast
        // line. Follow the deck cant at the foot only.
        f.p = f.at(offset(f) * 0.5 + s * (width(f) + 0.76), 0., 0.);
        f.up = Vec3::Y;
        f.r = f.f.cross(f.up).normalize();
        f.f = f.up.cross(f.r);
        f
    };
    // Anchor posts to the run, never to the moving window.
    let count = ((run.end - run.start) / 2.5).ceil() as usize;
    let step = (run.end - run.start) / count as f32;
    let at = |i| run.start + step * i as f32;
    let top = panels.last().unwrap().0;
    for i in ((window.start - run.start) / step).floor() as usize..=count {
        let d = at(i);
        if d >= window.end {
            break;
        }
        if window.contains(&d) {
            let f = frame(d);
            block(m, f, [0., top * 0.5, 0.], [0.17, top + 0.12, 0.10], STEEL);
            block(m, f, [0., 0.24, 0.], [0.30, 0.09, 0.27], 0x656762);
        }
        if i == count || at(i + 1) <= window.start {
            continue;
        }
        let a = frame(d.max(window.start));
        let b = frame(at(i + 1).min(window.end));
        let face = |m: &mut Mesh, x, y, w, h, c| strip(m, a, b, x, x, y, y, w, h, c);
        // Extend the maintenance ledge out to the screen on viaducts.
        face(m, -s * 0.93, -0.55, s * 1.1, 0., CAST | 0x96948c);
        face(m, 0., -0.87, 0., 1.11, CAST | 0x918f85);
        let mut bottom = 0.24;
        for &(y, color) in panels {
            face(m, 0., bottom, 0., y - bottom, color);
            face(m, -s * 0.045, y - 0.055, 0., 0.055, 0x565e59);
            bottom = y;
        }
    }
}
