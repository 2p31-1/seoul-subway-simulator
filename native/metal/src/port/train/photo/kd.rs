//! src/train/photo/Kd.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// 351017, first generation. Apertures and equipment positions are photo
// estimates relative to the 3.12 m shell. Local +X is left in a head-on view.
// https://file.alphawiki.org/fb/fb22e14d162b20d20c7e0f44d525685328379b5e9748313f848b42f00d3a6516.webp
// https://2427junction.com/61a-1bu03.jpg (opposite cab 351907, lamps on)
// https://2427junction.com/61a-1bu05.jpg (two-colour doors and fluted stainless steel)
// https://www.krri.re.kr/cubedata/COMMON/editor/attach/20230831100220_okpnqbcx.png
// 351117 shows the spacing of the ribs. Its experimental grilles are omitted.
const BLUE: f64 = rgb(0x184ab6);
const YELLOW: f64 = rgb(0xffdb20);
const SEAL: f64 = rgb(0x14181b);
const STEEL: f64 = rgb(0xb9bec0);

const BRUSHED: Finish = Finish::new([0.37, 0.49, 0.11, 2.]);

// type Mould=(depth?:number)=>Surface

fn headlamp<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R, s: f64, rear: bool) {
    let x = s * 1.046;
    let y = 1.224;
    m.round(RUBBER, SEAL, &S(0.026), x, y, 0.54, 0.303, 0.018, 5.);
    m.ring_with(TRIM, rgb(0x4a4b4b), &S(0.03), x, y, 0.491, 0.252, 0.017, 0.019, &S(0.041), js::max(0.001, 0.017 - 0.019), 5.);
    m.round(BRUSHED, rgb(0xe4e1d8), &S(0.041), x, y, 0.457, 0.218, 0.011, 5.);
    for outer in SIDES {
        let u = x + s * outer * 0.111;
        let tail = outer == 1.;
        let on = tail == rear;
        let beam = if tail { rgb(0xff160b) } else { rgb(0xfff6dd) };
        m.round(RUBBER, SEAL, &S(0.047), u, y, 0.202, 0.153, 0.033, 5.);
        m.round(PAINT, if tail { if on { rgb(0xe21d13) } else { rgb(0x65101b) } } else { rgb(0xa3acac) }, &S(0.052), u, y, 0.179, 0.126, 0.023, 5.);
        if on {
            m.sticker(
                PANE,
                [if tail { 4. } else { 2. }, 0., 1., 1.],
                &S(0.084),
                u,
                y,
                if tail { 0.44 } else { 0.58 },
                if tail { 0.44 } else { 0.58 },
            );
        }
        if m.distant {
            if on {
                m.round(LED, beam, &S(0.056), u, y, 0.159, 0.106, 0.018, 5.);
            }
        } else {
            for i in js::range_to(-2., 2.) {
                for j in js::range_to(-1., 1.) {
                    let a = u + i * 0.032;
                    let b = y + j * 0.038;
                    m.rod(
                        if on { LED } else { TRIM },
                        if on {
                            beam
                        } else if tail {
                            rgb(0x94222c)
                        } else {
                            rgb(0x7e8588)
                        },
                        S(0.053)(a, b),
                        S(0.058)(a, b),
                        0.012,
                        6.,
                        0.012,
                        true,
                    );
                }
            }
        }
    }
    if m.detailed {
        for e in SIDES {
            for q in SIDES {
                let a = x + e * 0.206;
                let b = y + q * 0.093;
                m.rod(CHROME, STEEL, S(0.04)(a, b), S(0.048)(a, b), 0.007, 6., 0.007, true);
            }
        }
    }
}

// Both arms park on the wide driving pane. The one beside the emergency
// door has a vertical blade, the outboard one follows the sloping corner.
fn wipers<R: Fn(f64, f64) -> V>(m: &CoachMesh, S: &impl Fn(f64) -> R) {
    for [x, low, high] in [[0.077, 0.315, 0.321], [-0.782, -0.878, -1.218]] {
        let y = 1.703;
        let u = mix(low, high, 0.48);
        let v = 2.327;
        let links = SIDES.map(|d| [S(0.081)(x + d * 0.028, y), S(0.066)(u + d * 0.012, v)]);
        m.upright_wiper(&links, [S(0.039)(low, 1.988), S(0.039)(high, 2.692)], || {
            m.rod(RUBBER, SEAL, S(0.018)(x, y), S(0.077)(x, y), 0.043, 12., 0.043, true);
            m.rod(CHROME, rgb(0x767b7c), S(0.077)(x, y), S(0.091)(x, y), 0.018, 8., 0.018, true);
            for d in SIDES {
                let a = x + d * 0.028;
                let b = u + d * 0.012;
                m.tube(TRIM, rgb(0x222628), &[S(0.081)(a, y), S(0.092)(mix(a, b, 0.28), 1.82), S(0.066)(b, v)], 0.011, 6., false);
            }
            m.rod(TRIM, rgb(0x656868), S(0.04)(u, v), S(0.088)(u, v), 0.026, 8., 0.026, true);
            m.rod(RUBBER, rgb(0x111315), S(0.039)(low, 1.988), S(0.039)(high, 2.692), 0.014, 7., 0.014, true);
            m.rod(TRIM, rgb(0x696c70), S(0.055)(low, 1.997), S(0.055)(high, 2.676), 0.007, 6., 0.007, true);
        });
    }
}

fn apron(m: &CoachMesh, z: f64) {
    let white = rgb(0xd3d7da);
    // The sill bridges the drawbar opening. A central U-shaped cut-out and
    // two smaller outer slots expose the fittings behind the folded skirt.
    m.box_(TRIM, rgb(0x525c65), [0., 0.943, z + 0.028], [3.12, 0.064, 0.18]);
    m.box_(CHROME, STEEL, [0., 0.978, z - 0.051], [3.12, 0.014, 0.021]);
    m.box_(RUBBER, rgb(0x191d21), [0., 0.664, z + 0.248], [2.58, 0.508, 0.11]);
    for s in SIDES {
        m.box_(TRIM, rgb(0x59626a), [s * 0.954, 0.86, z + 0.028], [1.21, 0.112, 0.18]);
        let skirt = |x: f64, y: f64| [s * x, y, z + 0.071 + 0.078 * (0.78 - y) + 0.123 * js::pow(x / 1.38, 6.)];
        let fold = |a: f64, b: f64, l: f64, t: f64, r: f64| {
            let points = [skirt(a, l), skirt(a, t), skirt(b, t), skirt(r, l)];
            m.quad(PAINT, white, points[0], points[1], points[2], points[3], None, None, None);
            m.loft(BRUSHED, rgb(0xa1a4a7), &points, &points.iter().copied().map(|[x, y, w]| [x, y, w + 0.046]).collect::<Vec<_>>(), true);
        };
        fold(0., 0.7, 0.143, 0.414, 0.7);
        fold(0.7, 0.82, 0.143, 0.786, 0.82);
        fold(0.82, 1.04, 0.143, 0.576, 1.04);
        fold(1.04, 1.37, 0.143, 0.786, 1.291);
        let side = |x: f64, y: f64| [s * x, y, z + 0.83];
        m.quad(PAINT, white, skirt(1.291, 0.143), skirt(1.37, 0.786), side(1.37, 0.786), side(1.291, 0.143), None, None, None);
        m.rod(TRIM, rgb(0xad967b), [s * 0.93, 0.711, z + 0.193], [s * 0.93, 0.711, z + 0.075], 0.049, 12., 0.049, true);
        m.rod(CHROME, STEEL, [s * 0.93, 0.711, z + 0.074], [s * 0.93, 0.711, z + 0.049], 0.032, 10., 0.032, true);
    }
    // Recessed automatic coupler, backing plate, latch and jumper hoses.
    m.box_(TRIM, rgb(0x383b3b), [0., 0.743, z + 0.094], [0.97, 0.166, 0.213]);
    m.housing(TRIM, rgb(0x494a4b), [0., 0.756, z - 0.043], [0.396, 0.308, 0.337], 0.034, 'z', 4.);
    m.housing(TRIM, rgb(0x666663), [0., 0.756, z - 0.221], [0.431, 0.329, 0.054], 0.042, 'z', 4.);
    m.rod(RUBBER, rgb(0x131616), [0., 0.756, z - 0.243], [0., 0.756, z - 0.252], 0.134, 16., 0.134, true);
    m.rod(TRIM, rgb(0x444644), [0.079, 0.767, z - 0.25], [0.079, 0.767, z - 0.303], 0.061, 9., 0.061, true);
    m.box_(TRIM, rgb(0x333537), [-0.127, 0.751, z - 0.269], [0.079, 0.223, 0.077]);
    m.box_(TRIM, rgb(0x454b4b), [0., 0.542, z - 0.141], [0.313, 0.095, 0.15]);
    for x in [-0.17, 0.17] {
        for y in [0.642, 0.87] {
            m.rod(CHROME, rgb(0x8d8980), [x, y, z - 0.243], [x, y, z - 0.259], 0.018, 6., 0.018, true);
        }
    }
    m.rod(TRIM, rgb(0x806e58), [-0.568, 0.667, z + 0.14], [-0.565, 0.594, z - 0.088], 0.047, 9., 0.047, true);
    m.tube(
        RUBBER,
        rgb(0x242627),
        &[
            [-0.565, 0.594, z - 0.088],
            [-0.487, 0.429, z - 0.126],
            [-0.32, 0.341, z - 0.148],
            [-0.056, 0.293, z - 0.143],
            [0.184, 0.297, z - 0.125],
            [0.246, 0.328, z - 0.061],
        ],
        0.028,
        9.,
        false,
    );
    m.rod(TRIM, rgb(0x90836f), [0.129, 0.292, z - 0.137], [0.266, 0.323, z - 0.072], 0.036, 9., 0.036, true);
    m.rod(TRIM, rgb(0x575244), [0.265, 0.323, z - 0.072], [0.265, 0.548, z + 0.09], 0.012, 8., 0.012, true);
    m.rod(RUBBER, SEAL, [1.164, 0.867, z - 0.042], [1.164, 0.766, z - 0.12], 0.054, 10., 0.054, true);
    m.tube(
        RUBBER,
        rgb(0x181b1e),
        &[
            [1.164, 0.766, z - 0.12],
            [1.239, 0.55, z - 0.119],
            [1.236, 0.427, z - 0.071],
            [1.161, 0.367, z - 0.046],
            [0.987, 0.346, z - 0.031],
            [0.932, 0.386, z - 0.003],
            [0.93, 0.71, z + 0.048],
        ],
        0.018,
        6.,
        false,
    );
}

// The leading air-conditioning unit sits between the roof antenna and
// the first shared pair of equipment boxes. Its cover has a shallow crown.
// https://train-directory.net/Photos/file/79636/ (351021, roof from above)
fn cab_roof(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let y = f.height;
    let z = g.front + 2.763;
    let top = |x: f64| y + 0.374 - 0.16 * js::pow(x / 0.837, 2.);
    for s in SIDES {
        let h = y - 0.021;
        m.rod(RUBBER, SEAL, [s * 0.758, h - 0.044, g.front + 0.227], [s * 0.758, h + 0.011, g.front + 0.227], 0.056, 9., 0.056, true);
        m.rod(BRUSHED, rgb(0xb5a58d), [s * 0.758, h + 0.011, g.front + 0.227], [s * 0.758, h + 0.086, g.front + 0.227], 0.052, 9., 0.03, true);
        m.patch(
            BRUSHED,
            rgb(0xa7a5a2),
            &(|u: f64, v: f64| {
                let x = (u - 0.5) * 1.674;
                [x, mix(y - 0.05, top(x), v), z + s * 1.292]
            }),
            16.,
            1.,
        );
        m.box_(TRIM, rgb(0x53585c), [s * 0.834, y + 0.083, z], [0.018, 0.261, 2.584]);
        if !m.distant {
            for j in js::range(0., 7.) {
                m.box_(BRUSHED, STEEL, [s * 0.848, y + 0.01 + j * 0.031, z], [0.02, 0.012, 2.586]);
            }
        }
    }
    m.patch(
        BRUSHED,
        rgb(0xb4b4b1),
        &(|u: f64, v: f64| {
            let x = (u - 0.5) * 1.674;
            [x, top(x), z + (v - 0.5) * 2.584]
        }),
        16.,
        1.,
    );
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let z = -f.length / 2. + 0.127;
    let base = f.floor - 0.225;
    let cap = |x: f64| g.eave + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29);
    let S = |depth: f64| {
        move |x: f64, y: f64| {
            let a = js::abs(x) / h;
            let t = js::max(0., (a - 0.914) / 0.086);
            let wrap = 0.143 * (1. - js::sqrt(js::max(0., 1. - t * t)));
            [x, y, z + 0.026 * a * a + wrap + 0.017 * js::pow((y - 1.68) / 2., 2.) - depth]
        }
    };
    let patch = |mat: Finish, color: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, depth: f64| {
        let shell = S(depth);
        m.patch(
            mat,
            color,
            &(|u: f64, v: f64| {
                let x = mix(a, b, u);
                shell(x, mix(lo(x), hi(x), v))
            }),
            js::max(4., js::ceil(js::abs(b - a) * (if m.distant { 11. } else { 19. }))),
            3.,
        );
    };
    let w = 1.407;
    let frame = 1.456;
    let top = 2.972;
    let sill = |x: f64| 1.806 + 0.129 * js::pow(js::min(1., js::abs(x) / w), 28.);
    let arch = |x: f64| cap(x) - 0.115 - 0.225 * js::pow(x / frame, 18.);
    let mast = 0.709;
    patch(BRUSHED, f.body, -h, h, &(|_: f64| base), &sill, 0.);
    // Match the roof's angular sampling so the rolled corners stay closed.
    m.patch(
        BRUSHED,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            S(0.)(x, mix(top, cap(x), v))
        }),
        54.,
        3.,
    );
    patch(PANE, rgb(0x162842), -w, w, &sill, &(|_: f64| top), 0.004);
    patch(PAINT, YELLOW, -frame, frame, &(|_: f64| 0.982), &(|_: f64| 1.65), 0.012);
    patch(PAINT, BLUE, -frame, frame, &(|_: f64| 1.65), &sill, 0.015);
    patch(RUBBER, SEAL, -frame, frame, &(|_: f64| top), &arch, 0.011);
    let brow = |x: f64| arch(x) - 0.075;
    patch(PAINT, BLUE, -1.393, 1.393, &(|_: f64| top + 0.062), &brow, 0.021);
    patch(BRUSHED, STEEL, -w, w, &(|_: f64| top), &(|_: f64| top + 0.045), 0.031);
    patch(RUBBER, SEAL, -w, w, &(|_: f64| top - 0.024), &(|_: f64| top), 0.032);
    patch(RUBBER, SEAL, -w, w, &(|x: f64| sill(x) - 0.019), &(|x: f64| sill(x) + 0.013), 0.023);
    patch(CHROME, STEEL, -w, w, &(|x: f64| sill(x) - 0.04), &(|x: f64| sill(x) - 0.019), 0.024);
    for s in SIDES {
        let edge = s * h;
        // Cab numbers belong to the two end cars only. Their enamel plates
        // sit on the first window bay beside the door frame.
        let side_plate = side_at(edge + s * 0.012);
        let position = f.doors[0] + f.door_width / 2. + 0.59;
        m.box_(TRIM, rgb(0x204383), [edge + s * 0.006, f.floor + 1.67, position], [0.008, 0.13, 0.433]);
        m.sticker(INK, if rear { PLACARD.tail_number } else { PLACARD.number }, &side_plate, position, f.floor + 1.67, -s * 0.414, 0.111);
        patch(BRUSHED, f.body, s * w, edge, &sill, &(|_: f64| top), 0.);
        patch(RUBBER, SEAL, s * w, s * frame, &sill, &(|_: f64| top), 0.02);
        m.patch(
            ALLOY,
            f.body,
            &(|u: f64, v: f64| {
                let y = mix(base, g.eave, v);
                [edge, y, mix(S(0.)(edge, y)[2], g.front, u)]
            }),
            1.,
            5.,
        );
        if m.detailed {
            m.patch(DESK, rgb(0x393e42), &(|u: f64, v: f64| S(-v * 0.102)(s * (w + 0.048 * v), mix(sill(w), top, u))), 1., 2.);
            m.patch(
                DESK,
                rgb(0x3b3c3d),
                &(|u: f64, v: f64| {
                    let x = mix(-w, w, u);
                    S(-v * 0.102)(x, if s < 0. { sill(x) - v * 0.048 } else { top + v * 0.041 })
                }),
                48.,
                2.,
            );
        }
        m.housing(RUBBER, SEAL, S(0.03)(s * 0.39 - 0.059, 1.713), [0.188, 0.04, 0.048], 0.014, 'z', 4.);
        headlamp(m, &S, s, rear);
    }
    m.patch(
        ALLOY,
        f.body,
        &(|u: f64, v: f64| {
            let x = h * js::sin((u - 0.5) * js::PI);
            let y = cap(x);
            [x, y, mix(S(0.)(x, y)[2], g.front, v)]
        }),
        54.,
        1.,
    );
    // The emergency exit is flush with the stainless fascia. Its mullion
    // divides both the glass and the illuminated upper panel.
    m.sheet(RUBBER, SEAL, &S(0.031), mast - 0.038, sill(0.), mast + 0.038, brow(mast), None);
    m.sheet(BRUSHED, rgb(0xd5d5d0), &S(0.038), mast - 0.017, sill(0.), mast + 0.017, brow(mast), None);
    m.sheet(TRIM, rgb(0x44403b), &S(0.024), mast - 0.004, 0.979, mast + 0.004, sill(0.), None);
    let label = |rect: Rect, mat: Finish, x: f64, y: f64, width: f64, height: f64, depth: f64| {
        m.sticker(mat, rect, &S(depth), x, y, -width, height);
    };
    for (x, y, w, h, rect, shrink) in [(0., 3.268, 0.665, 0.288, PLACARD.destination, 0.65), (0.977, 3.267, 0.396, 0.146, PLACARD.service, 0.81)] {
        m.round(RUBBER, SEAL, &S(0.031), x, y, w + 0.039, h + 0.033, 0.023, 5.);
        label(rect, INK, x, y, w, h * shrink, 0.042);
    }
    // The 128 px tail-number atlas row has wider margins than the lead row.
    label(if rear { PLACARD.tail_number } else { PLACARD.number }, DARK_GLYPH, 0.016, 1.288, if rear { 0.909 } else { 0.648 }, 0.157, 0.023);
    label(PLACARD.operator, DARK_GLYPH, 0.017, 1.103, 0.919, 0.217, 0.024);
    wipers(m, &S);
    apron(m, z);
    cab_roof(m, f, g);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let side = js::sign(x);
    let b = f.floor;
    let len = z1 - z0;
    let mid = (z0 + z1) / 2.;
    let sheet = side_at(x + side * 0.003);
    if js::abs(x) < f.width / 2. - 0.015 {
        // The two door leaves slide independently. Reserve the entire gasket
        // and glazed opening at 0.777–1.723 m above the floor.
        let D = f.door_width;
        let z = f.doors.iter().copied().find(|&z| js::abs(z - mid) < D / 2.);
        if z.is_none() {
            return;
        }
        let c = z.unwrap() + js::sign(mid - z.unwrap()) * D / 4.;
        let edge = js::min(0.565, D / 2. - 0.15) / 2. + 0.013;
        m.sheet(PAINT, BLUE, &sheet, z0, b + 0.015, z1, b + 0.663, None);
        m.sheet(PAINT, YELLOW, &sheet, z0, b + 0.663, z1, b + 0.759, None);
        m.sheet(PAINT, YELLOW, &sheet, z0, b + 1.74, z1, b + 1.864, None);
        for [a, u] in [[z0, c - edge], [c + edge, z1]] {
            if u > a {
                m.sheet(PAINT, YELLOW, &sheet, a, b + 0.759, u, b + 1.74, None);
            }
        }
        return;
    }
    let crew = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    let eave = f.height - 0.251;
    for z in f.doors.iter().copied() {
        if js::abs(z - z0) < f.door_width / 2. + 0.001 && z0 > z {
            m.sheet(PAINT, YELLOW, &sheet, z - f.door_width / 2., b + 1.873, z0, eave - 0.035, None);
            m.sheet(PAINT, BLUE, &sheet, z - f.door_width / 2., b - 0.131, z0, b - 0.02, None);
        }
    }
    if !crew && len > 0.08 {
        for h in [0.016, 0.29, 0.518, 0.747] {
            m.box_(BRUSHED, STEEL, [x + side * 0.006, b + h, mid], [0.016, 0.023, len]);
        }
        for y in [eave - 0.088, eave - 0.153] {
            m.box_(BRUSHED, STEEL, [x + side * 0.004, y, mid], [0.011, 0.015, len]);
        }
        if js::abs(mid) < 0.01 {
            m.sticker(DARK_GLYPH, PLACARD.operator, &side_at(x + side * 0.017), mid, b + 0.404, -side * 0.80, 0.19);
        }
    }
}
