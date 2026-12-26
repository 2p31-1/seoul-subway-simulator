//! Two city bodies in the fleet frame. +Z is forward, +X the driver.
//! Street references 27083, 28910 and 26479 show a separate cab window,
//! a deep destination blind, roof pods and kerb doors. The two layouts
//! are composites. Keep the legacy traffic footprint and brake anchors.
use super::*;

const END: f64 = 5.43;
const BELT: f64 = 1.19;
const SEAL: i32 = 0x101920;
const SCREEN: i32 = 0x101817;
const PANE: i32 = 0xbed0d3;
const AMBER: i32 = 0xf3a333;

struct Shell {
    green: bool,
    paint: i32,
    half: f64,
    axles: [f64; 2],
    radius: f64,
    sill: f64,
    eave: f64,
    rake: f64,
    roof: f64,
    height: f64,
    // Seven bays from rear to front. On the kerb, 3 and 6 become doors.
    bays: [[f64; 2]; 7],
}

const BLUE: Shell = Shell {
    green: false,
    paint: 0x185ec1,
    half: 1.245,
    axles: [-2.91, 2.49],
    radius: 0.478,
    sill: 1.32,
    eave: 2.86,
    rake: 0.128,
    roof: 3.065,
    height: 3.4,
    bays: [[-5.16, -3.97], [-3.88, -2.29], [-2.20, -0.72], [-0.63, 0.75], [0.84, 2.18], [2.27, 3.72], [3.81, 5.125]],
};
const GREEN: Shell = Shell {
    green: true,
    paint: 0x5eb430,
    half: 1.233,
    axles: [-2.94, 2.58],
    radius: 0.479,
    sill: 1.398,
    eave: 2.79,
    rake: 0.069,
    roof: 3.00,
    height: 3.23,
    bays: [[-5.10, -3.79], [-3.72, -2.37], [-2.30, -1.04], [-0.94, 0.36], [0.46, 2.19], [2.27, 3.84], [3.94, 5.16]],
};

pub(super) fn build(k: &RoadKit, green: bool, distant: bool, route: Option<&str>) {
    let c = if green { &GREEN } else { &BLUE };
    let route = route.filter(|s| matches!(s.len(), 3 | 4) && s.bytes().all(|b| b.is_ascii_digit()));
    let w = c.half;
    let [rear, front] = c.axles;
    let outer = w - 0.014;
    let r = c.radius;
    // 275 mm section, 20 mm between rear tyres and 24 mm to the liner.
    common::arched_body(
        k,
        distant,
        c.paint,
        &[[0.305, w, -5.36, 5.354, 0.18, 0.11], [r, w, -END, END, 0.16, 0.08], [BELT, w, -END, END, 0.16, 0.08]],
        &[[rear, r, outer - 0.594], [front, r, outer - 0.299]],
    );
    running::axle(k, distant, rear, r, outer, 0.275, wheels::WheelKind::Dual);
    running::axle(k, distant, front, r, outer, 0.275, wheels::WheelKind::Steel);
    common::body(
        k,
        distant,
        TRIM,
        &[[BELT - 0.006, w - 0.001, -END + 0.001, END - 0.001, 0.16, 0.08], [c.eave, w, -END, END - c.rake, 0.16, 0.11]],
    );
    roof(k, c, distant);
    for s in [-1., 1.] {
        flank(k, c, s, distant, route);
    }
    windscreen(k, c, distant);
    ends(k, c, distant, route);
}

// All dimensions on a sign are in an observer's left-to-right frame.
// Use a single glyph sequence for both ends and sides. Endpoint rows are
// present only for named routes, and only on the front of the near body.
fn lettering(
    route: Option<&str>,
    front: bool,
    distant: bool,
    w: f64,
    h: f64,
    mut cell: impl FnMut(f64, f64, f64, f64, i32, f64, f64),
) {
    if distant {
        let long = w > 1.2;
        cell(if long { -0.31 * w } else { 0. }, 1.30 * h, 0.19 * h, 0.62 * h, 0x9aa95f, 0.55, 0.);
        if long {
            cell(0.18 * w, 0.49 * w, 0.28 * h, 0.44 * h, 0x897c42, 0.42, 0.);
        }
        return;
    }
    let mut draw = |x, b, tile, light| cell(x, b, 0., h, 0xffffff, light, tile);
    let Some(route) = route else {
        draw(0., w, 2., 0.61);
        return;
    };
    let row = if front { endpoint(route) } else { None };
    let step = (0.72 * h).min(w / route.len() as f64);
    let span = step * route.len() as f64;
    let left = -0.5 * if row.is_some() { w } else { span };
    for (i, digit) in route.bytes().enumerate() {
        draw(left + (i as f64 + 0.5) * step, step, 32. + f64::from(digit - b'0'), 1.34);
    }
    if let Some(i) = row {
        draw(0.5 * span, w - span, 42. + i, 0.93);
    }
}

impl Shell {
    fn nose(&self, y: f64) -> f64 {
        END - self.rake * ((y - BELT) / (self.eave - BELT)).clamp(0., 1.)
    }

    fn glass(&self, x: f64, t: f64, offset: f64) -> Point {
        let y = 1.199 + t * (self.eave - 0.419 - 1.199);
        let rise = if self.green { 0.025 } else { 0.042 };
        [x, y, self.nose(y) + 0.012 + rise * 4. * t * (1. - t) + offset]
    }
}

fn windscreen(k: &RoadKit, c: &Shell, distant: bool) {
    kit_macros!(k);
    let n = if distant { 1 } else { 8 };
    let half = if c.green { 0.965 } else { 0.987 };
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        // Keep the driver and fascia on one atlas tile through the bend.
        let uv = |u| 0.97 - 0.94 * u;
        let p = |x, t| c.glass(x, t, 0.);
        panel!(p(-half, a), p(half, a), p(half, b), p(-half, b), 0xffffff, 0., 8., uv(a), uv(b));
        if distant {
            continue;
        }
        // The vertical centre seal and two narrow curved side returns have
        // their own normals. Do not stamp the driver's silhouette again.
        panel!(c.glass(-0.010, a, 0.004), c.glass(0.010, a, 0.004), c.glass(0.010, b, 0.004), c.glass(-0.010, b, 0.004), SEAL);
        for s in [-1., 1.] {
            let edge = |t: f64, u: f64| {
                let round = if t == 0. || t == 1. { 0.048 } else { 0. };
                let [x, y, z] = p(s * (half + (0.135 - round) * u), t);
                // The black lip returns into the moulded A pillar.
                [x, y, z - (z - c.nose(y)) * u * u - if u == 1. { 0.009 } else { 0. }]
            };
            for (l, r, col, light) in [(0., 0.58, 0x304652, -1.), (0.58, 0.85, 0x20323f, -1.), (0.85, 1., SEAL, 0.)] {
                let (l, r) = if s > 0. { (l, r) } else { (r, l) };
                panel!(edge(a, l), edge(a, r), edge(b, r), edge(b, l), col, light);
            }
        }
    }
    if distant {
        return;
    }
    for (t, lift) in [(0., -0.014), (1., 0.014)] {
        let seal = |x, outside| {
            let [_, y, z] = c.glass(x, t, 0.);
            if outside { [x, y + lift, c.nose(y + lift) - 0.003] } else { [x, y, z] }
        };
        common::quad(k, SEAL, [seal(-half, false), seal(half, false), seal(half, true), seal(-half, true)], [0., lift, 1.]);
    }
    // Two parked pantograph wipers follow the curved pane. Split long strokes
    // so the centre of a straight segment never sinks through the screen.
    for s in [-1., 1.] {
        let stroke = |x: f64, t: f64, end: f64, u: f64, width: f64, depth: f64, color: i32| {
            let point = |f: f64, delta: f64| c.glass(s * (x + (end - x) * f + delta), t + (u - t) * f, depth);
            for i in 0..6 {
                let a = i as f64 / 6.;
                let b = (i + 1) as f64 / 6.;
                common::quad(k, color, [point(a, -width), point(a, width), point(b, width), point(b, -width)], [0., 0., 1.]);
            }
        };
        for dx in [0., 0.038] {
            stroke(0.81 + dx, 0., 0.258 + dx, 0.54, 0.009, 0.012, RUBBER);
        }
        stroke(0.475, 0.255, 0.064, 0.844, 0.014, 0.018, SEAL);
        end!(END + 0.025, s * 0.83, 1.164, 0.118, 0.043, TRIM);
    }
}

fn flank(k: &RoadKit, c: &Shell, s: f64, distant: bool, route: Option<&str>) {
    kit_macros!(k);
    let x = |d| s * (c.half + d);
    let top = c.eave - 0.112;
    let tint = if c.green { 0xbad7c9 } else { PANE };
    side!(x(0.002), -0.045, 1.079, 10.33, c.sill - 1.117, c.paint);
    side!(x(0.002), -0.060, c.eave - 0.045, 10.18, 0.078, if c.green { 0xd8e7df } else { CHROME });
    for (i, [a, b]) in c.bays.into_iter().enumerate() {
        if s < 0. && matches!(i, 3 | 6) {
            door(k, c, i, distant);
            continue;
        }
        let (span, z) = (b - a, 0.5 * (a + b));
        let driver = i == 6;
        let sill = if driver { 1.238 } else { c.sill };
        let tile = if driver { 10. } else { 9. };
        if distant {
            side!(x(0.015), z, sill, span, top - sill, tint, 0., tile);
            continue;
        }
        // Proud glazing over the continuous, dark pillar band. The top
        // quarter turns inward above the rail of the sliding vent.
        let split = top - if c.green { 0.414 } else { 0.349 };
        let p = |d, y, sign| [x(d), y, z + s * sign * span * 0.5];
        let uv = 0.97 - 0.94 * (split - sill) / (top - sill);
        panel!(p(0.007, sill, 1.), p(0.007, sill, -1.), p(0.012, split, -1.), p(0.012, split, 1.), tint, 0., tile, 0.97, uv);
        panel!(p(0.012, split, 1.), p(0.012, split, -1.), p(0.004, top, -1.), p(0.004, top, 1.), tint, 0., tile, uv, 0.03);
        for (edge, sign) in [(a, -1.), (b, 1.)] {
            let q = |d, y, o| [x(d), y, edge + o * sign];
            common::quad(
                k,
                SEAL,
                [q(0.007, sill, 0.), q(-0.002, sill, 0.021), q(-0.002, top, 0.021), q(0.004, top, 0.)],
                [s, 0., 0.],
            );
            side!(x(0.014), edge, sill, 0.017, top - sill, SEAL);
        }
        side!(x(0.011), z, sill - 0.032, span + 0.016, 0.034, SEAL);
        side!(x(0.016), z, split - 0.016, span, 0.036, SEAL);
        side!(x(0.014), z, split + 0.020, 0.038, top - split - 0.020, TRIM);
        side!(x(0.019), z + 0.078, split - 0.005, 0.116, 0.011, CHROME);
        if driver {
            side!(x(0.015), z - 0.24, sill, 0.044, split - sill, SEAL);
        }
    }
    // A dark visor above the steer axle carries the route on both sides.
    let [lo, hi] = c.bays[5];
    let z = 0.5 * (lo + hi);
    let face = if distant { 0.041 } else { 0.024 };
    side!(x(face), z, top - 0.416, 1.11, 0.414, SCREEN);
    lettering(route, false, distant, 1.052, 0.339, |u, w, v, h, paint, lamp, tile| {
        k.side(x(face + if distant { 0.018 } else { 0.004 }), z - s * u, top - 0.379 + v, w, h, paint, lamp, tile);
    });
    if distant {
        return;
    }
    let [rear, front] = c.axles;
    let [a, b] = c.bays[3];
    // Keep the rubbing strips, amber markers and service hatches out of
    // both door leaves and both arch returns.
    for (l, r) in [(-5.22, rear - 0.58), (rear + 0.58, a - 0.06), (b + 0.06, front - 0.58), (front + 0.58, c.bays[6][0] - 0.06)] {
        side!(x(0.008), 0.5 * (l + r), 0.341, r - l, 0.056, TRIM);
        side!(x(0.015), l + 0.072, 0.572, 0.11, 0.047, AMBER, 0.57);
    }
    for (l, r) in [(rear + 0.64, a - 0.125), (b + 0.108, front - 0.631)] {
        let mid = (l + r) * 0.5;
        side!(x(0.003), mid, 0.443, r - l, 0.579, 0x263846);
        side!(x(0.006), mid, 0.455, r - l - 0.025, 0.555, c.paint);
        side!(x(0.010), mid, 0.935, 0.131, 0.042, TRIM);
        side!(x(0.012), mid, 0.959, 0.103, 0.012, CHROME);
    }
    // Rear air intakes and a stepped, brand-free waist stripe.
    for z in [-4.876, -4.217] {
        side!(x(0.004), z, 0.448, 0.584, 0.536, SEAL);
        for j in 0..7 {
            side!(x(0.011), z, 0.48 + 0.071 * j as f64, 0.559, 0.026, 0x485b63);
        }
    }
    side!(x(0.012), -3.245, 1.051, 2.59, 0.202, 0xffffff, 0., if c.green { 4. } else { 3. });
    let base = if c.green { 1.32 } else { 1.25 };
    let color = if c.green { 0xdaf094 } else { 0x8bdae9 };
    for (l, r) in [(-1.91, a - 0.06), (b + 0.06, c.bays[6][0] - 0.055)] {
        common::quad(
            k,
            color,
            [[x(0.008), base - 0.112, l], [x(0.008), base - 0.072, r], [x(0.008), base - 0.033, r], [x(0.008), base - 0.073, l]],
            [s, 0., 0.],
        );
    }
}

fn door(k: &RoadKit, c: &Shell, i: usize, distant: bool) {
    kit_macros!(k);
    let front = i == 6;
    let single = c.green && !front;
    let [a, b] = c.bays[i];
    let z = (a + b) * 0.5;
    let width = b - a;
    let top = c.eave - 0.044;
    let x = |d| -c.half - 0.018 - d;
    side!(x(0.), z, 0.317, width, top - 0.317, SEAL);
    if single {
        side!(x(0.004), z, 0.361, width - 0.084, top - 0.423, c.paint);
        side!(x(0.008), z, 1.33, width - 0.201, top - 1.527, TRIM);
        side!(x(0.012), z, 1.373, width - 0.284, top - 1.612, 0xb2c9cf, 0., 10.);
        if !distant {
            side!(x(0.015), z, 0.514, width - 0.241, 0.049, 0x3b7938);
            side!(x(0.012), b - 0.077, 0.901, 0.032, 0.26, TRIM);
        }
    } else {
        for sign in [-1., 1.] {
            let mid = z + 0.234 * width * sign;
            let w = 0.422 * width;
            side!(x(0.004), mid, 0.519, w, top - 0.736, WINDOW);
            if !distant {
                side!(x(0.009), mid, 1.511, w, 0.054, RUBBER);
                side!(x(0.011), mid + sign * 0.126, 0.646, 0.027, 0.95, 0xf8bf53);
                side!(x(0.012), mid - sign * 0.133, 1.495, 0.105, 0.078, 0x899aa4);
                side!(x(0.006), z + sign * 0.016, 0.433, 0.01, top - 0.658, 0x586369);
            }
        }
    }
    if distant {
        return;
    }
    for edge in [a + 0.036, b - 0.036] {
        // Narrow painted reveals fall back onto the side of the body.
        let left = edge < z;
        let outside = if left { a } else { b };
        let dz = if left { -0.012 } else { 0.012 };
        let return_at = |offset, y| [x(offset), y, outside + if offset < 0. { dz } else { 0. }];
        common::quad(
            k,
            RUBBER,
            [return_at(-0.020, 0.32), return_at(0., 0.32), return_at(0., top), return_at(-0.020, top)],
            [-1., 0., dz * 100.],
        );
        side!(x(0.014), edge, 0.436, 0.015, top - 0.475, 0x5a6671);
    }
    side!(x(0.015), z, 0.347, width - 0.082, 0.049, CHROME);
    side!(x(0.016), z, 0.397, width - 0.113, 0.035, 0xe8ae2c);
    side!(x(0.018), z, top - 0.18, 0.510, 0.108, 0xffffff, 0.11, if front { 23. } else { 6. });
}

fn roof(k: &RoadKit, c: &Shell, distant: bool) {
    kit_macros!(k);
    let nose = END - c.rake;
    let (w, y) = (c.half, c.roof);
    common::body(
        k,
        distant,
        c.paint,
        &[
            [c.eave - 0.007, w - 0.006, -END + 0.008, nose - 0.009, 0.161, 0.112],
            [y - 0.066, w - 0.026, -END + 0.064, nose - 0.084, 0.19, 0.15],
            [y, w - 0.121, -END + 0.155, nose - 0.181, 0.21, 0.183],
        ],
    );
    // Leave visible roof between the fan pack and electrical cabinet.
    // The green body has the short, forward-mounted pack.
    let (start, end, width, count) = if c.green { (-1.38, 2.17, 0.904, 3) } else { (-1.24, 3.98, 1.038, 4) };
    let back = if c.green { -3.28 } else { -4.82 };
    let top = c.height - if distant { 0. } else { 0.005 };
    let deck = top - if c.green { 0.071 } else { 0.034 };
    for (a, b, h, tint) in [(back, start - 0.14, deck, 0xc5d1d7), (start, end, top, 0xe4eceb)] {
        common::body(
            k,
            distant,
            tint,
            &[[y - 0.012, width, a, b, 0.14, 0.14], [h, width - 0.056, a + 0.121, b - 0.158, 0.175, 0.17]],
        );
        for s in [-1., 1.] {
            let point =
                |u: f64, v: f64, delta: f64| [s * (width - 0.056 * v + delta), y - 0.012 + (h - y + 0.012) * v, a + (b - a) * u];
            let slit = |l, r, color, delta| {
                common::quad(
                    k,
                    color,
                    [point(l, 0.21, delta), point(r, 0.21, delta), point(r, 0.71, delta), point(l, 0.71, delta)],
                    [s, 0., 0.],
                );
            };
            if distant {
                slit(0.22, 0.78, 0x57636b, 0.018);
            } else {
                for (u, v) in [(0.18, 0.475), (0.525, 0.82)] {
                    slit(u, v, 0x384851, 0.004);
                    for j in 0..8 {
                        let m = u + 0.024 + 0.035 * j as f64;
                        slit(m, m + 0.009, CHROME, 0.008);
                    }
                }
            }
        }
    }
    if distant {
        return;
    }
    for i in 0..count {
        let z = (start + end) * 0.5 + (i as f64 - 0.5 * (count - 1) as f64) * 0.567;
        let p = |j: usize, r: f64| {
            let a = std::f64::consts::TAU * j as f64 / 16.;
            [r * a.cos(), c.height, z + r * a.sin()]
        };
        for j in 0..16 {
            // Clockwise in XZ as seen from below. The normal points up.
            panel!(p(j, 0.214), p(j + 1, 0.214), p(j + 1, 0.236), p(j, 0.236), CHROME);
            panel!(p(j, 0.042), p(j + 1, 0.042), p(j + 1, 0.214), p(j, 0.214), if j % 2 == 0 { TRIM } else { 0x4e6068 });
        }
        let at = |x, d| [x, c.height - 0.002, z + d];
        panel!(at(-0.043, -0.043), at(-0.043, 0.043), at(0.043, 0.043), at(0.043, -0.043), 0x7d8e94);
    }
    for j in 0..3 {
        let z = back + 0.34 + (start - back - 0.87) * j as f64 * 0.5;
        let at = |x, d| [x, deck + 0.003, z + d];
        panel!(at(-0.66, 0.), at(-0.66, 0.021), at(0.66, 0.021), at(0.66, 0.), 0x809299);
    }
}

fn ends(k: &RoadKit, c: &Shell, distant: bool, route: Option<&str>) {
    kit_macros!(k);
    let deck = c.eave - 0.419;
    let sign = |x, y, lift| [x, y, c.nose(y) + lift];
    panel!(
        sign(-1.035, deck, 0.014),
        sign(1.035, deck, 0.014),
        sign(1.035, deck + 0.36, 0.014),
        sign(-1.035, deck + 0.36, 0.014),
        SCREEN
    );
    lettering(route, true, distant, 1.994, 0.306, |x, w, v, h, col, light, tile| {
        let p = |a, b| sign(a, b, if distant { 0.044 } else { 0.020 });
        let (l, r, y) = (x - w * 0.5, x + w * 0.5, deck + 0.027 + v);
        panel!(p(l, y), p(r, y), p(r, y + h), p(l, y + h), col, light, tile);
    });
    end!(-5.436, 0., 1.189, 2.22, 0.386, c.paint);
    end!(-5.438, 0., 1.575, 2.102, c.eave - 1.687, PANE, 0., 9.);
    end!(-5.443, 0., deck - 0.068, 1.58, 0.352, SCREEN);
    lettering(route, false, distant, 1.517, 0.305, |x, w, v, h, col, light, tile| {
        k.end(if distant { -5.474 } else { -5.450 }, -x, deck - 0.045 + v, w, h, col, light, tile);
    });
    if !distant {
        // Service hatch, engine grille and the centre stop lamp.
        end!(-5.435, 0., 0.476, 1.945, 0.681, SEAL);
        end!(-5.438, 0., 0.489, 1.918, 0.655, c.paint);
        end!(-5.443, 0., 0.754, 1.782, 0.354, 0xffffff, 0., 18.);
        for i in 0..5 {
            end!(-5.448, 0., 0.771 + 0.069 * i as f64, 1.78, 0.027, c.paint);
        }
        end!(-5.438, 0., c.eave - 0.094, 0.528, 0.044, 0xce2e2d, 0.72);
        end!(5.434, 0., 0.804, 1.274, 0.096, SEAL);
        end!(5.439, 0., 0.876, 1.19, 0.017, CHROME);
        end!(5.436, 0., 0.962, 0.852, 0.115, 0xffffff, 0., if c.green { 15. } else { 14. });
        end!(5.436, 0., 0.483, 1.128, 0.036, RUBBER);
    }
    for s in [-1., 1.] {
        let (y, w, h) = if c.green { (0.739, 0.239, 0.269) } else { (0.684, 0.308, 0.134) };
        if !distant {
            let p = |x, y| [s * x, y, 5.436];
            common::quad(k, SEAL, [p(0.688, 0.574), p(1.083, 0.506), p(1.072, 1.016), p(0.688, 0.901)], [0., 0., 1.]);
            end!(5.441, s * 0.863, 0.912, 0.30, 0.023, CHROME);
            end!(5.442, s * 0.982, 0.534, 0.114, 0.045, 0xfff6da, 0.68);
            end!(-5.437, s * 1.08, 1.144, 0.133, 0.047, AMBER, 0.61);
            end!(-5.441, s * 0.977, c.eave - 0.087, 0.122, 0.041, 0xd03d38, 0.74);
            let marker = c.eave - 0.051;
            end!(c.nose(marker) + 0.019, s * 0.95, marker, 0.127, 0.033, AMBER, 0.64);
        }
        finish::head(k, distant, [s * 0.887, y, 5.449], w, h);
        finish::tail(k, distant, [s * 1.08, 0.89, -5.449], 0.13, 0.49);
        let plate_z = if s > 0. { 5.439 } else { -5.446 };
        finish::plate(k, distant, [0., 0.622, plate_z], 12., 0.44, 0.20);
        let (height, z, length) = if s < 0. { (2.408, 5.071, 0.484) } else { (2.316, 4.934, 0.393) };
        parts::mirror_painted(k, distant, [s * 1.338, height, z], [0.156, length, 0.143], TRIM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn door_and_hatch_clearances() {
        for c in [BLUE, GREEN] {
            for i in [3, 6] {
                let [a, b] = c.bays[i];
                assert!(a < b && a - c.bays[i - 1][1] > 0.05);
                assert!(b < c.nose(c.eave) - 0.16);
                for axle in c.axles {
                    let clear = c.radius + 0.045 + 0.015;
                    assert!(axle + clear < a || axle - clear > b);
                }
            }
            let [a, b] = c.bays[3];
            assert!(c.axles[0] + 0.64 < a - 0.125 && b + 0.108 < c.axles[1] - 0.631);
            assert!(c.bays[5][1] - c.bays[5][0] > 1.11);
        }
    }

    #[test]
    fn curved_front_keeps_one_view_of_the_driver() {
        for c in [BLUE, GREEN] {
            let k = road_kit(false, true);
            windscreen(&k, &c, false);
            let g = k.complete();
            let mut spans = vec![];
            for face in g.vertices.chunks_exact(4) {
                let (a, b) = (face[0].p(), face[1].p());
                if a.x < -0.95 && b.x > 0.95 && face[0].uv[1] < face[3].uv[1] {
                    spans.push((face[0].uv[1], face[3].uv[1]));
                    assert!(a.z > c.nose(a.y));
                }
            }
            assert_eq!(spans.len(), 8);
            assert!(spans.windows(2).all(|pair| pair[0].1 == pair[1].0));
        }
    }

    #[test]
    fn numbers_read_from_outside_on_all_four_faces() {
        for green in [false, true] {
            let k = road_kit(false, true);
            build(&k, green, false, Some("0017"));
            let g = k.complete();
            let crate::geom::ExtraData::F32(finish) = &g.extra[0].data else { panic!("fleet finish") };
            for axis in [0, 2] {
                for side in [-1., 1.] {
                    let mut numbers = Vec::new();
                    for (face, attr) in g.vertices.chunks_exact(4).zip(finish.chunks_exact(8)) {
                        if attr[1] != 1.34 || face[0].normal[axis] * side < 0.9 {
                            continue;
                        }
                        let right = |p: [f32; 3]| if axis == 0 { -side * p[2] } else { side * p[0] };
                        assert!(right(face[1].position) > right(face[0].position));
                        numbers.push((10. * face[0].uv[0]).floor() as u8);
                    }
                    assert_eq!(numbers, [0, 0, 1, 7]);
                }
            }
            assert_eq!(finish.chunks_exact(2).filter(|v| v[1] == 0.93).count(), if endpoint("0017").is_some() { 4 } else { 0 });
        }
    }

    #[test]
    fn trip_number_fallback_and_street_budget() {
        for green in [false, true] {
            for distant in [false, true] {
                let make = |route| {
                    let k = road_kit(distant, true);
                    build(&k, green, distant, route);
                    k.complete()
                };
                let blank = make(None);
                assert!(make(Some("12A")) == blank);
                for route in ["271", "0017", "7016"] {
                    let g = make(Some(route));
                    assert_eq!(g == blank, distant);
                    assert!(g.triangles() <= if distant { 520 } else { 9000 });
                    assert!(g.vertices.iter().all(|v| {
                        let p = v.p();
                        p.x.abs() <= 1.42 && p.z.abs() <= 5.54 && p.y >= -1e-5
                    }));
                }
            }
        }
    }
}
