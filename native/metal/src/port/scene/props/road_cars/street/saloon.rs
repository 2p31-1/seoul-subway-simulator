//! Four-door street models. +Z points forward. Dimensions retain the traffic
//! wheel centres and the brake-light overlay. The high rear belt, short boot
//! and separate taxi lights are estimates from the Gangnam and Songnae views
//! (21403, 23859, 24862), not a particular maker's styling or livery.
use super::*;

type Row = [f64; 6];
const AXLES: [[f64; 2]; 2] = [[-1.420, 1.440], [-1.415, 1.460]];
const TYRE: f64 = 0.334;
const WIDTH: f64 = 0.226;
const OUTER: f64 = 0.930;
const BRAKE: [f64; 5] = [0.644, 0.621, -2.383, 0.455, 0.051];
const POST: f64 = -0.205;
const SEAM: i32 = 0x393f44;

// Heights, half widths, tail and nose stations, then corner radii.
// The shoulders roll under the glass. The rear sill is at the plate,
// not at the outer face of the two wrap-around lamps.
fn shell(taxi: bool) -> [Row; 9] {
    let n = if taxi { 2.401 } else { 2.418 };
    [
        [0.138, 0.855, -2.205, n - 0.146, 0.215, 0.201],
        [0.228, 0.892, -2.299, n - 0.041, 0.204, 0.202],
        [TYRE, 0.915, -2.350, n, 0.192, 0.175],
        [0.510, 0.926, -2.362, n, 0.170, 0.144],
        [0.640, OUTER, -2.362, n - 0.011, 0.127, 0.123],
        [0.731, 0.924, -2.341, n - 0.116, 0.158, 0.133],
        [0.808, 0.916, -2.320, n - 0.372, 0.171, 0.157],
        [0.887, 0.903, if taxi { -2.253 } else { -2.277 }, n - 0.677, 0.162, 0.158],
        // The flanks still split at both axle planes above the wheel openings.
        [0.942, 0.874, if taxi { -2.102 } else { -2.157 }, 1.602, 0.116, 0.138],
    ]
}

// Additional sections at the waist and cantrail round the two corners
// of the rear quarter glass. Keep the taxi roof fuller over the seats.
fn glass(taxi: bool) -> [Row; 7] {
    if taxi {
        [
            [0.942, 0.855, -1.822, 1.114, -1.265, 0.908],
            [0.995, 0.846, -1.763, 1.059, -1.395, 0.858],
            [1.083, 0.825, -1.653, 0.942, -1.375, 0.725],
            [1.224, 0.781, -1.448, 0.734, -1.222, 0.514],
            [1.337, 0.734, -1.206, 0.525, -1.016, 0.311],
            [1.389, 0.692, -1.026, 0.366, -0.820, 0.131],
            [1.445, 0.555, -0.811, 0.127, 0., 0.],
        ]
    } else {
        [
            [0.942, 0.855, -1.928, 1.104, -1.272, 0.922],
            [0.996, 0.844, -1.845, 1.029, -1.386, 0.845],
            [1.078, 0.825, -1.706, 0.905, -1.421, 0.705],
            [1.213, 0.781, -1.438, 0.678, -1.233, 0.462],
            [1.325, 0.731, -1.171, 0.452, -0.957, 0.243],
            [1.386, 0.676, -0.932, 0.273, -0.720, 0.072],
            [1.452, 0.546, -0.694, 0.044, 0., 0.],
        ]
    }
}

pub(super) fn build(k: &RoadKit, taxi: bool, distant: bool) {
    let body = shell(taxi);
    let top = glass(taxi);
    let axles = AXLES[usize::from(taxi)];
    let openings = axles.map(|z| [z, TYRE, OUTER - WIDTH - 0.024]);
    let simple = [body[0], body[2], body[4], body[5], body[8]];
    common::arched_body(k, distant, PAINT, if distant { &simple[..] } else { &body[..] }, &openings);
    finish::cabin(k, distant, &top, &[POST]);
    for z in axles {
        let wheel = if taxi { wheels::WheelKind::Steel } else { wheels::WheelKind::Alloy };
        running::axle(k, distant, z, TYRE, OUTER, WIDTH, wheel);
    }
    fascia(k, taxi, distant, &body);
    quarters(k, &top, distant);
    if !distant {
        flank(k, &body);
        decks(k, &body, &top);
    }
    if taxi {
        roof_light(k, &top, distant);
    }
}

// Both copies of an open press line face outwards after reflection.
fn pair(k: &RoadKit, paint: i32, face: [Point; 4], normal: Point) {
    for s in [-1., 1.] {
        let mirror = |[x, y, z]: Point| [s * x, y, z];
        common::quad(k, paint, face.map(mirror), mirror(normal));
    }
}

fn fascia(k: &RoadKit, taxi: bool, distant: bool, body: &[Row; 9]) {
    let n = body[2][3];
    let [tx, ty, tz, tw, th] = BRAKE;
    let [hx, hy, hw, hh] = if taxi { [0.676, 0.594, 0.303, 0.086] } else { [0.655, 0.613, 0.338, 0.062] };
    let tile = if taxi { 13. } else { 11. };
    for side in [-1., 1.] {
        if !distant {
            // Deep sockets fill the gap over the rounded bumper corners.
            common::bevel(k, false, TRIM, [side * hx, hy, n - 0.040], [hw + 0.022, hh + 0.022, 0.080], 0.009);
            common::bevel(k, false, 0x591e29, [side * tx, ty, tz + 0.060], [tw + 0.020, th + 0.028, 0.102], 0.009);
        }
        finish::head(k, distant, [hx * side, hy, n + 0.007], hw, hh);
        finish::tail(k, distant, [tx * side, ty, tz], tw, th);
        parts::mirror(k, distant, [side * 0.962, 1.024, 0.748], [0.190, 0.108, 0.158]);
    }
    finish::plate(k, distant, [0., 0.411, n + 0.020], tile, 0.520, 0.110);
    finish::plate(k, distant, [0., 0.488, -2.375], tile, 0.520, 0.110);
    let (a, b) = if taxi { (0.339, 0.485) } else { (0.461, 0.432) };
    k.panel([-a, 0.295, n + 0.005], [a, 0.295, n + 0.005], [b, 0.594, n + 0.002], [-b, 0.594, n + 0.002], 0xc6ccd0, 0., 18., 0.97, 0.03);
    if distant {
        return;
    }

    // The upper grille drops towards the commercial plate. Small lamps
    // below the main beams sit inside separate, swept-back recesses.
    for (tint, f) in [(CHROME, 0.952), (EDGE, 0.814), (EDGE, 0.714), (EDGE, 0.095)] {
        let w = a + (b - a) * f;
        k.end(n + 0.009 - 0.003 * f, 0., 0.295 + 0.299 * f, w * 1.96, 0.009, tint, 0., 0.);
    }
    let front = [0., 0., 1.];
    pair(k, TRIM, [[0.498, 0.253, n - 0.026], [0.725, 0.269, n - 0.024], [0.792, 0.417, n + 0.004], [0.601, 0.367, n + 0.005]], front);
    for s in [-1., 1.] {
        k.end(n + 0.006, 0.647 * s, 0.309, 0.126, 0.025, 0xddedf3, if taxi { 0.85 } else { 0.42 }, 0.);
    }
    k.end(n - 0.010, 0., 0.272, 0.958, 0.014, TRIM, 0., 0.);
    // A small registration recess and reflectors in the rear valance.
    common::bevel(k, false, SEAM, [0., 0.488, -2.356], [0.551, 0.127, 0.022], 0.008);
    k.end(-2.368, 0., 0.572, 0.778, 0.016, CHROME, 0., 0.);
    for side in [-1., 1.] {
        k.end(-2.337, 0.696 * side, 0.274, 0.189, 0.030, 0xa73532, 0.26, 0.);
    }
    common::quad(
        k,
        TRIM,
        [[-0.581, 0.183, -2.268], [0.581, 0.183, -2.268], [0.672, 0.280, -2.332], [-0.672, 0.280, -2.332]],
        [0., -1., -1.],
    );
    // Turn the rear lamps around the corners, outside the brake overlay.
    pair(
        k,
        0x70222b,
        [[0.851, 0.590, tz + 0.009], [0.926, 0.611, -2.270], [0.930, 0.689, -2.258], [0.858, 0.660, tz + 0.009]],
        [1., 0., -1.],
    );
    pair(k, 0xa12630, [[0.926, 0.611, -2.270], [0.934, 0.665, -1.966], [0.930, 0.692, -1.970], [0.930, 0.689, -2.258]], [1., 0., 0.]);
}

const EDGE: i32 = 0x47515b;

// Door edges track each section. The rear line sweeps above the wheel
// before reaching the foot of the quarter light. Coordinates are Z.
const REAR: [f64; 8] = [-0.931, -0.950, -1.004, -1.103, -1.173, -1.227, -1.262, -1.273];
const FRONT: [f64; 8] = [0.908, 0.923, 0.947, 0.962, 0.961, 0.947, 0.928, 0.913];

fn flank(k: &RoadKit, body: &[Row; 9]) {
    let outward = [1., 0., 0.];
    for (i, q) in body[1..].windows(2).enumerate() {
        let at = |r: Row, z| [r[1] + 0.003, r[0], z];
        for line in [&REAR, &[POST; 8], &FRONT] {
            let (p, r) = (line[i], line[i + 1]);
            pair(k, SEAM, [at(q[0], p + 0.005), at(q[0], p - 0.005), at(q[1], r - 0.005), at(q[1], r + 0.005)], outward);
        }
    }
    // A pinched fold below each door handle picks up a narrow reflection.
    for (start, stop) in [(-1.023, POST - 0.018), (POST + 0.018, 0.873)] {
        pair(k, 0x859299, [[0.929, 0.691, stop], [0.929, 0.691, start], [0.929, 0.703, start], [0.929, 0.703, stop]], outward);
    }
    pair(k, TRIM, [[0.879, 0.176, 0.948], [0.879, 0.176, -0.969], [0.895, 0.228, -0.951], [0.895, 0.228, 0.927]], outward);
    for sign in [-1., 1.] {
        for z in [-1.031, -0.036] {
            // The inboard part intersects the door behind the finger pull.
            common::bevel(k, false, SEAM, [sign * 0.921, 0.768, z], [0.013, 0.042, 0.181], 0.005);
            common::bevel(k, false, CHROME, [sign * 0.930, 0.775, z], [0.021, 0.022, 0.155], 0.008);
        }
    }
    // Recessed indicator alongside the front wheel and a fuel flap on the
    // driver's rear wing. No names, fleet numbers or door advertisements.
    for s in [-1., 1.] {
        k.side(s * 0.929, 1.129, 0.731, 0.090, 0.020, 0xc9944a, 0., 0.);
    }
    let fill = |y: f64, z| {
        let a = body[5];
        let b = body[6];
        [a[1] + (b[1] - a[1]) * (y - a[0]) / (b[0] - a[0]) + 0.003, y, z]
    };
    let strip = |l, r, a, b| common::quad(k, SEAM, [fill(a, l), fill(a, r), fill(b, r), fill(b, l)], outward);
    for z in [-1.929, -1.765] {
        strip(z - 0.003, z + 0.003, 0.738, 0.795);
    }
    for y in [0.732, 0.795] {
        strip(-1.932, -1.762, y, y + 0.006);
    }
}

// Divide the fixed pane at the back of the side glass. Match the section
// selection in finish::cabin so that the strip sits on both LODs.
fn quarters(k: &RoadKit, top: &[Row; 7], distant: bool) {
    let stop = top.len() - 2;
    let low = [0, stop / 2, stop];
    let rows = if distant { &low[..] } else { &[0, 1, 2, 3, 4, 5][..] };
    for q in rows.windows(2) {
        let divider = |i: usize, frac: f64| {
            let r = top[i];
            let z = r[4] + 0.20 * (POST - r[4]);
            [r[1] + 0.004, r[0], z + frac]
        };
        pair(k, TRIM, [divider(q[0], 0.016), divider(q[0], -0.016), divider(q[1], -0.016), divider(q[1], 0.016)], [1., 0., 0.]);
    }
}

// Pressing and seams are deformed together by the existing fleet finish.
// Each bonnet line stops at the scuttle. The boot lip remains below the
// rear screen, with a narrow separation between the two rear lamp groups.
fn decks(k: &RoadKit, b: &[Row; 9], top: &[Row; 7]) {
    for end in [2, 3] {
        let sign = if end == 2 { -1. } else { 1. };
        for pair_rows in b[5..].windows(2) {
            let p = |row: Row, dx: f64| {
                let inset = if end == 2 { 0.276 } else { 0.217 };
                [row[1] - inset + dx, row[0] + 0.004, row[end] + sign * 0.002]
            };
            pair(
                k,
                SEAM,
                [p(pair_rows[0], -0.004), p(pair_rows[0], 0.004), p(pair_rows[1], 0.004), p(pair_rows[1], -0.004)],
                [0., 1., sign],
            );
        }
    }
    let cap = b[8][0] + 0.004;
    for (lo, hi, x, dx) in [(b[8][2], top[0][2], 0.594, 0.093), (top[0][3], b[8][3], 0.688, -0.035)] {
        pair(k, SEAM, [[x, cap, lo], [x + 0.009, cap, lo], [x + dx + 0.009, cap, hi], [x + dx, cap, hi]], [0., 1., 0.]);
    }
    k.end(-2.364, 0., 0.662, 0.752, 0.007, SEAM, 0., 0.);
    // Brake repeater behind the rear glass. It uses the fleet's ordinary
    // red lens material and does not invent a second brake overlay.
    let rear = |x, t| [x, top[0][0] + t * (top[1][0] - top[0][0]), top[0][2] + t * (top[1][2] - top[0][2]) - 0.008];
    common::quad(k, 0x892b32, [rear(0.163, 0.33), rear(-0.163, 0.33), rear(-0.163, 0.72), rear(0.163, 0.72)], [0., 0., -1.]);
}

const MARK: f64 = -0.340;

fn roof_light(k: &RoadKit, rows: &[Row; 7], distant: bool) {
    let roof = rows[6][0];
    // Low trapezoidal lamp, seated inside the crown of the sheet metal.
    let rim = |s: f64, end: f64, upper: bool| {
        if upper { [s * 0.181, roof + 0.133, MARK + end * 0.071] } else { [s * 0.226, roof + 0.020, MARK + end * 0.096] }
    };
    for end in [-1., 1.] {
        let (a, b, c, d) = (rim(-end, end, false), rim(end, end, false), rim(end, end, true), rim(-end, end, true));
        k.panel(a, b, c, d, 0xffffff, 0.67, 5., 0.97, 0.03);
        common::quad(k, 0xc8d2d5, [rim(end, 1., false), rim(end, -1., false), rim(end, -1., true), rim(end, 1., true)], [end, 0., 0.]);
    }
    for upper in [false, true] {
        let at = |x, z| rim(x, z, upper);
        common::quad(
            k,
            if upper { 0xeee9d6 } else { RUBBER },
            [at(-1., 1.), at(1., 1.), at(1., -1.), at(-1., -1.)],
            [0., if upper { 1. } else { -1. }, 0.],
        );
    }
    common::bevel(k, distant, TRIM, [0., roof + 0.007, MARK], [0.465, 0.032, 0.205], 0.022);
    // A separate red status panel on the passenger half of the windscreen.
    // Its face follows the glass rather than crossing the A pillar.
    let (a, b, lo, hi) = if distant { (rows[2], rows[5], 0.52, 0.73) } else { (rows[3], rows[4], 0.16, 0.72) };
    let at = |x, t| [x, a[0] + t * (b[0] - a[0]), a[3] + t * (b[3] - a[3]) + 0.009];
    k.panel(at(-0.323, lo), at(-0.127, lo), at(-0.127, hi), at(-0.323, hi), 0xffffff, 1.04, 7., 0.97, 0.03);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saloon_seams_stay_off_the_wheel_sweeps() {
        for taxi in [false, true] {
            let body = shell(taxi);
            let [rear, front] = AXLES[usize::from(taxi)];
            for (i, &[_, _, tail, nose, front_r, rear_r]) in body.iter().enumerate() {
                // Include the first row above the openings so that interpolated
                // trim and the complete well stay on the straight flank.
                let margin = if i == 0 || body[i - 1][0] < 2. * TYRE + 0.045 { TYRE + 0.045 + 0.015 } else { 0. };
                assert!(tail + rear_r < rear - margin && front + margin < nose - front_r, "{taxi} row {i}");
            }
            for (i, span) in body[1..].windows(2).enumerate() {
                for line in [REAR, FRONT] {
                    // Closest point on this segment to either wheel centre.
                    let (y0, z0) = (span[0][0] - TYRE, line[i]);
                    let (dy, dz) = (span[1][0] - span[0][0], line[i + 1] - z0);
                    for axle in AXLES[usize::from(taxi)] {
                        let offset = z0 - axle;
                        let t = (-(dy * y0 + dz * offset) / (dy * dy + dz * dz)).clamp(0., 1.);
                        let clear = (y0 + dy * t).hypot(offset + dz * t) - TYRE;
                        assert!(clear > 0.045 + 0.015 + 0.005, "{taxi} {i} {axle}: {clear}");
                    }
                }
            }
        }
    }

    #[test]
    fn both_saloons_hold_their_traffic_anchors() {
        for (taxi, kind) in [(false, RoadVehicle::Sedan), (true, RoadVehicle::Taxi)] {
            let s = super::super::spec(kind);
            assert_eq!(s.axles, AXLES[usize::from(taxi)].map(|z| [z, TYRE]));
            assert_eq!(s.lamp, BRAKE);
            let top = glass(taxi);
            assert_eq!(top[0][0], shell(taxi)[8][0]);
            for row in &top[..6] {
                assert!(row[2] < row[4] && row[4] < POST - 0.041 && POST + 0.041 < row[5] && row[5] < row[3]);
                let quarter = (POST - row[4]) * 0.20;
                assert!(quarter > 0.016 && POST - row[4] - quarter > 0.041 + 0.016);
            }
        }
    }

    #[test]
    fn taxi_sign_is_separate_from_the_red_status_panel() {
        let rows = glass(true);
        for distant in [false, true] {
            let k = road_kit(distant, false);
            roof_light(&k, &rows, distant);
            let g = k.complete();
            assert_eq!(g.indices.len() / 3, if distant { 26 } else { 42 });
            let mut status = 0;
            for v in &g.vertices {
                let p = v.p();
                if p.y < rows[6][0] - 0.05 {
                    assert!(p.z > 0.48 && p.x < 0. && p.y > 1.22);
                    status += 1;
                } else {
                    assert!(p.z < 0. && p.x.abs() <= 0.233);
                }
            }
            assert_eq!(status, 4);
            // Both long faces of the roof marker must point outwards.
            for sign in [-1., 1.] {
                assert!(g.vertices.iter().any(|v| v.p().y > rows[6][0] + 0.12 && v.n().z * sign > 0.9));
            }
        }
    }
}
