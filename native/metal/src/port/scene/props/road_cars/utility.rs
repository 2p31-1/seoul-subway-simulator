//! Generic two-row crossover and long-wheelbase sliding-door van.
//! The axles, tyres and lamp centres retain the traffic fleet's dimensions.
//! The pressings and window outlines are estimates. +Z is forward, in metres.
//! Reference proportions and details, without manufacturer badges or imagery:
//! https://data.si.re.kr/photo/06F03404Dd70000
//! https://mediahub.seoul.go.kr/archives/2012136
//! https://www.hyundai.com/kr/ko/brand/brandstory/heritage/2021-staria
use super::common::{arched_body, bevel, cabin, quad};
use super::*;

struct Profile {
    // Height, half width, rear, front, front corner radius, rear corner radius.
    body: [[f64; 6]; 9],
    // Above the waist, the last two columns bound the side glazing.
    glass: [[f64; 6]; 5],
    pillars: [f64; 2],
    axles: [f64; 2],
    radius: f64,
    tread: f64,
}

const SUV: Profile = Profile {
    body: [
        [0.175, 0.872, -2.235, 2.215, 0.230, 0.212],
        [0.298, 0.923, -2.340, 2.332, 0.185, 0.142],
        [0.422, 0.935, -2.356, 2.358, 0.139, 0.094],
        [0.636, 0.925, -2.356, 2.358, 0.104, 0.077],
        [0.774, 0.940, -2.348, 2.358, 0.125, 0.101],
        [0.832, 0.941, -2.324, 2.337, 0.159, 0.121],
        [0.906, 0.938, -2.297, 2.275, 0.202, 0.137],
        [0.966, 0.922, -2.264, 2.037, 0.239, 0.158],
        [1.034, 0.899, -2.218, 1.291, 0.189, 0.122],
    ],
    glass: [
        [1.034, 0.876, -2.180, 1.105, -1.998, 0.945],
        [1.249, 0.843, -2.100, 0.912, -1.926, 0.748],
        [1.463, 0.800, -1.990, 0.678, -1.786, 0.506],
        [1.616, 0.753, -1.887, 0.477, -1.614, 0.312],
        [1.715, 0.656, -1.764, 0.308, 0., 0.],
    ],
    pillars: [-1.210, -0.098],
    axles: [-1.46, 1.44],
    radius: 0.38,
    tread: 0.245,
};

const VAN: Profile = Profile {
    body: [
        [0.142, 0.912, -2.529, 2.529, 0.208, 0.189],
        [0.291, 0.973, -2.598, 2.584, 0.160, 0.137],
        [0.404, 0.989, -2.604, 2.608, 0.121, 0.107],
        [0.640, 0.985, -2.604, 2.608, 0.118, 0.087],
        [0.774, 0.994, -2.604, 2.608, 0.146, 0.085],
        [0.830, 0.9975, -2.602, 2.589, 0.179, 0.087],
        [0.911, 0.996, -2.598, 2.522, 0.192, 0.092],
        [0.978, 0.990, -2.589, 2.421, 0.186, 0.104],
        [1.038, 0.979, -2.579, 2.273, 0.156, 0.110],
    ],
    glass: [
        [1.038, 0.963, -2.553, 2.196, -2.346, 1.932],
        [1.325, 0.947, -2.534, 1.973, -2.331, 1.732],
        [1.660, 0.908, -2.485, 1.678, -2.283, 1.447],
        [1.857, 0.868, -2.427, 1.428, -2.219, 1.214],
        [1.9835, 0.749, -2.307, 1.241, 0., 0.],
    ],
    pillars: [-1.065, 0.454],
    axles: [-1.6375, 1.6375],
    radius: 0.364,
    tread: 0.225,
};

pub(super) fn build(kit: &RoadKit, van: bool, distant: bool) {
    let p = if van { &VAN } else { &SUV };
    let outer = p.body[5][1] - 0.010;
    let arches = p.axles.map(|z| [z, p.radius, outer - p.tread - 0.024]);
    let short = [p.body[0], p.body[2], p.body[4], p.body[8]];
    arched_body(kit, distant, PAINT, if distant { &short } else { &p.body }, &arches);
    cabin(kit, distant, PAINT, &p.glass, &p.pillars);
    for z in p.axles {
        let kind = if van { wheels::WheelKind::Van } else { wheels::WheelKind::Suv };
        wheels::axle(kit, distant, z, p.radius, outer, p.tread, kind);
    }
    fascia(kit, p, van, distant);
    if distant {
        return;
    }
    for s in [-1., 1.] {
        doors(kit, p, van, s);
    }
    hatch(kit, p, van);
    wipers(kit, p);
    if !van {
        fuel_door(kit, p);
    }
}

fn fascia(k: &RoadKit, p: &Profile, van: bool, distant: bool) {
    kit_macros!(k);
    let front = p.body[2][3];
    let rear = p.body[2][2];
    for s in [-1., 1.] {
        if van {
            parts::head(k, distant, [s * 0.720, 0.619, front + 0.017], 0.273, 0.167);
            parts::tail(k, distant, [s * 0.876, 1.105, -2.630], 0.096, 0.420);
            parts::mirror(k, distant, [s * 1.018, 1.165, 1.736], [0.214, 0.165, 0.152]);
            // Raised corner housing spans the step from the rear panel to the quarter glass.
            bevel(k, distant, TRIM, [s * 0.876, 1.084, -2.477], [0.135, 0.574, 0.276], 0.027);
        } else {
            parts::head(k, distant, [s * 0.681, 0.681, front + 0.017], 0.324, 0.123);
            parts::tail(k, distant, [s * 0.650, 0.620, -2.373], 0.460, 0.095);
            parts::mirror(k, distant, [s * 0.984, 1.121, 0.827], [0.164, 0.126, 0.132]);
            if !distant {
                quarter_lamp(k, s);
            }
        }
    }
    parts::plate(k, distant, [0., 0.479, front + 0.0095], 11.);
    parts::plate(k, distant, [0., if van { 0.653 } else { 0.489 }, rear - 0.0095], 11.);
    // Keep the grille, lamps and plate on the flat belt between rows 2 and 4.
    let width = if van { 1.113 } else { 0.982 };
    let tall = if van { 0.195 } else { 0.216 };
    if distant {
        end!(front + 0.004, 0., 0.541, width, tall, 0xffffff, 0., 18.);
        return;
    }
    // Slats with depth: a dark throat, and bars tilted to catch the sky.
    end!(front + 0.003, 0., 0.541, width, tall, 0x0c0e10);
    let count = 5;
    for i in 1..count {
        let y = 0.541 + tall * i as f64 / count as f64;
        let bar = |x: f64, dy: f64, out: f64| [x * (width * 0.5 - 0.02), y + dy, front + 0.004 + out];
        quad(k, CHROME, [bar(-1., -0.006, 0.010), bar(1., -0.006, 0.010), bar(1., 0.006, 0.002), bar(-1., 0.006, 0.002)], [0., 0.5, 1.]);
        quad(k, TRIM, [bar(-1., -0.012, 0.002), bar(1., -0.012, 0.002), bar(1., -0.006, 0.010), bar(-1., -0.006, 0.010)], [0., -0.5, 1.]);
    }
    let bottom = p.body[1];
    let belt = p.body[2];
    for end in [2, 3] {
        let d = if end == 2 { -1. } else { 1. };
        // Tapered valance follows the bumper, including the sloped lower lip.
        let point = |r: [f64; 6], x: f64| [x, r[0], r[end] + d * 0.004];
        quad(k, TRIM, [point(bottom, -0.784), point(bottom, 0.784), point(belt, 0.713), point(belt, -0.713)], [0., 0., d]);
        end!(bottom[end] + d * 0.011, 0., bottom[0], 1.19, 0.022, 0x818a94);
    }
    for s in [-1., 1.] {
        end!(front + 0.006, s * (0.5 * width - 0.008), 0.541, 0.016, tall, CHROME);
        end!(rear - 0.007, s * 0.652, 0.431, 0.192, 0.027, 0x9c2527);
        // The shut lines of the bonnet run aft into the scuttle.
        for rows in p.body[5..].windows(2) {
            let edge = |r: [f64; 6], dx: f64| [s * (0.57 + 0.23 * (r[0] - 0.83) + dx), r[0] + 0.002, r[3] + 0.002];
            quad(k, 0x15191c, [edge(rows[0], 0.), edge(rows[0], 0.005), edge(rows[1], 0.005), edge(rows[1], 0.)], [0., 1., 1.]);
        }
    }
    end!(front + 0.007, 0., 0.541, width, 0.012, CHROME);
    end!(rear - 0.005, 0., if van { 0.740 } else { 0.588 }, 0.793, 0.032, TRIM);
    end!(rear - 0.009, 0., if van { 0.754 } else { 0.602 }, 0.740, 0.011, CHROME);
}

fn doors(k: &RoadKit, p: &Profile, van: bool, s: f64) {
    kit_macros!(k);
    let out = [s, 0., 0.];
    let [c, b] = p.pillars;
    let [_, sill, belt, ..] = p.body;
    let end = if van { 1.184 } else { 0.978 };
    let start = if van { -1.193 } else { -0.996 };
    let panel = |r: [f64; 6], z: f64| [s * (r[1] + 0.003), r[0], z];
    quad(k, TRIM, [panel(sill, start), panel(sill, end), panel(belt, end), panel(belt, start)], out);
    // A deep sliding-door step on the van, a narrow protector on the crossover.
    if van {
        bevel(k, false, RUBBER, [s * 0.97, 0.292, -0.155], [0.119, 0.059, 1.990], 0.043);
        side!(s * 1.031, -0.155, 0.302, 1.860, 0.011, CHROME);
    } else {
        side!(s * 0.936, 0., 0.372, 1.812, 0.019, 0x717f88);
    }
    // The rear shut line kicks forward around the SUV wheel opening.
    // The van slider stays parallel to the B-pillar right down to its step.
    let rear = if van { [c; 7] } else { [-0.965, -1.008, -1.145, c, c, c, c] };
    let seam = |rows: &[[f64; 6]], path: &[f64]| {
        for (r, z) in rows.windows(2).zip(path.windows(2)) {
            let pair = |i: usize, dz| panel(r[i], z[i] + dz);
            quad(k, 0x35404b, [pair(0, -0.004), pair(0, 0.004), pair(1, 0.004), pair(1, -0.004)], out);
        }
    };
    seam(&p.body[2..], &rear);
    seam(&p.body[2..], &[b; 7]);
    if van {
        seam(&p.body[5..], &[1.923, 1.945, 1.961, 1.972]);
        // Slide rail under the fixed rear quarter light, above the arch.
        bevel(k, false, TRIM, [s * 0.995, 0.852, -1.683], [0.018, 0.041, 1.214], 0.007);
        side!(s * 1.006, -1.679, 0.855, 1.149, 0.010, 0x72828a);
    } else {
        seam(&p.body[2..], &[0.950, 0.960, 0.969, 0.975, 0.979, 0.987, 0.992]);
    }
    let handles = if van { [b - 0.188, b + 0.188] } else { [c + 0.202, b + 0.203] };
    let x = p.body[6][1];
    let y = p.body[6][0];
    for z in handles {
        bevel(k, false, TRIM, [s * (x + 0.001), y, z], [0.018, 0.049, 0.184], 0.006);
        bevel(k, false, PAINT, [s * (x + 0.013), y + 0.006, z], [0.026, 0.028, 0.166], 0.010);
        side!(s * (x + 0.027), z, y + 0.009, 0.135, 0.006, CHROME);
    }
    // A satin lower glass surround.
    let [base, top] = [p.glass[0], p.glass[1]];
    let edge = |i: usize, t: f64| {
        [s * (base[1] + (top[1] - base[1]) * t + 0.006), base[0] + (top[0] - base[0]) * t, base[i] + (top[i] - base[i]) * t]
    };
    let t = 0.012 / (top[0] - base[0]);
    quad(k, CHROME, [edge(4, 0.), edge(5, 0.), edge(5, t), edge(4, t)], out);
}

fn hatch(k: &RoadKit, p: &Profile, van: bool) {
    kit_macros!(k);
    let [_, _, _, header, roof] = p.glass;
    let width = if van { 1.572 } else { 1.372 };
    let lip = header[2] - if van { 0.048 } else { 0.131 };
    bevel(k, false, PAINT, [0., header[0] + 0.013, lip + 0.119], [width, 0.056, 0.238], 0.053);
    end!(lip - 0.003, 0., header[0] + 0.001, 0.475, 0.021, 0xb12228, 0.48);
    for s in [-1., 1.] {
        // Follow each crease up the convex tailgate skin to the rear glass.
        for rows in p.body[2..].windows(2) {
            let point = |r: [f64; 6], dx: f64| {
                let width = if van { 0.760 } else { 0.618 + 0.15 * (r[0] - 0.422) };
                [s * (width + dx), r[0], r[2] - 0.003]
            };
            quad(k, TRIM, [point(rows[0], 0.), point(rows[0], 0.007), point(rows[1], 0.007), point(rows[1], 0.)], [0., 0., -1.]);
        }
        if van {
            // Stamped longitudinal roof ribs, all inside the flat crown.
            for x in [0.193, 0.482] {
                bevel(k, false, PAINT, [s * x, roof[0] - 0.002, -0.554], [0.087, 0.017, 3.037], 0.033);
            }
        } else {
            for z in [-1.471, 0.048] {
                bevel(k, false, TRIM, [s * 0.509, roof[0] + 0.007, z], [0.069, 0.024, 0.197], 0.025);
            }
            bevel(k, false, 0x7a838b, [s * 0.509, roof[0] + 0.028, -0.704], [0.058, 0.026, 1.737], 0.022);
        }
    }
    if !van {
        // Short tapered roof aerial with an aft-leaning tip.
        let y = roof[0];
        let root = |s: f64, z| [s * 0.027, y - 0.002, z];
        let tip = |s: f64, z| [s * 0.007, y + 0.066, z];
        for s in [-1., 1.] {
            quad(k, TRIM, [root(s, -1.380), root(s, -1.213), tip(s, -1.348), tip(s, -1.385)], [s, 0., 0.]);
        }
        for (a, b, d) in [(-1.380, -1.385, -1.), (-1.213, -1.348, 1.)] {
            quad(k, TRIM, [root(-1., a), root(1., a), tip(1., b), tip(-1., b)], [0., 0., d]);
        }
        quad(k, TRIM, [tip(-1., -1.385), tip(1., -1.385), tip(1., -1.348), tip(-1., -1.348)], [0., 1., 0.]);
        quad(k, TRIM, [root(-1., -1.380), root(1., -1.380), root(1., -1.213), root(-1., -1.213)], [0., -1., 0.]);
    }
}

// A passive return around the rear corner. Keep the powered lens on the
// rear face so the brake overlay still covers its entire lit area.
fn quarter_lamp(k: &RoadKit, s: f64) {
    let rings =
        [[0.879, -2.368, 0.577, 0.663], [0.922, -2.332, 0.592, 0.678], [0.940, -2.263, 0.618, 0.693], [0.945, -1.994, 0.718, 0.742]].map(
            |[x, z, base, top]| {
                let p = |y, t| [s * (x - 0.041 * t), y, z + 0.041 * t];
                [p(base, 0.), p(base, 1.), p(top, 1.), p(top, 0.)]
            },
        );
    for pair in rings.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        quad(k, 0xb3252f, [a[0], b[0], b[3], a[3]], [s, 0., -1.]);
        quad(k, TRIM, [a[1], b[1], b[2], a[2]], [-s, 0., 1.]);
        quad(k, 0x601f24, [a[3], b[3], b[2], a[2]], [0., 1., 0.]);
        quad(k, TRIM, [a[0], b[0], b[1], a[1]], [0., -1., 0.]);
    }
    quad(k, TRIM, rings[0], [-s, 0., -1.]);
    quad(k, 0x601f24, rings[3], [s, 0., 1.]);
}

fn fuel_door(k: &RoadKit, p: &Profile) {
    // The driver-side outline follows the change in shoulder slope.
    let edge = |i: i32, radius: f64| {
        let (a, b) = js::sin_cos(f64::from(i) * js::PI / 8.);
        let y = 0.899 + radius * a;
        let j = if y < p.body[6][0] { 5 } else { 6 };
        let [lo, hi] = [p.body[j], p.body[j + 1]];
        let x = lo[1] + (hi[1] - lo[1]) * (y - lo[0]) / (hi[0] - lo[0]);
        [x + 0.003, y, -1.673 + radius * b]
    };
    for i in 0..16 {
        quad(k, 0x4d535b, [edge(i, 0.064), edge(i + 1, 0.064), edge(i + 1, 0.059), edge(i, 0.059)], [1., 0., 0.]);
    }
}

// Parked blades and arms are projected onto the actual lower pane slope.
fn wipers(k: &RoadKit, p: &Profile) {
    let [lo, hi, ..] = p.glass;
    for (end, d) in [(2, -1.), (3, 1.)] {
        let slope = (hi[end] - lo[end]) / (hi[0] - lo[0]);
        let line = |[x, a]: [f64; 2], [z, b]: [f64; 2], width: f64, offset: f64| {
            let at = |u, v| [u, lo[0] + v, lo[end] + v * slope + d * offset];
            quad(k, RUBBER, [at(x, a), at(z, b), at(z, b + width), at(x, a + width)], [0., 0., d]);
        };
        if end == 2 {
            line([-0.133, 0.055], [0.413, 0.082], 0.017, 0.009);
            line([-0.057, 0.013], [0.147, 0.065], 0.022, 0.014);
        } else {
            for x in [-0.365, 0.308] {
                line([x - 0.292, 0.070], [x + 0.292, 0.041], 0.013, 0.009);
                line([x + 0.194, 0.010], [x, 0.054], 0.015, 0.014);
            }
        }
    }
}
