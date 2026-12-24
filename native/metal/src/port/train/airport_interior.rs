//! src/train/airport-interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::cushion_data::{BACK, PAN};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::metropolitan_seats::Bench;
use crate::train::printing::{AIRPORT_PLACARD, PLACARD, SCREEN};
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Series 2000 fourth batch. The seat width is published. Heights, bay
// margins, materials and luggage racks are estimates from photographs.
// https://www.kric.go.kr/jsp/board/portal/sub01/railNewsDetail.jsp?p_id1=M01060101&p_id2=640482&p_id3=2025.06.23
// https://v.daum.net/v/20250913075616281
// https://www.fnnews.com/news/202509120831124939
// https://wmiraew.tistory.com/374
pub const AIRPORT_BENCH: Bench = Bench { count: 6., pitch: 0.48 };

const WHITE: f64 = rgb(0xeff0f1);
const STEEL: f64 = rgb(0xc9ccca);
const BLUE: f64 = rgb(0x285da6);
const SKIRT: f64 = rgb(0x6784a4);
const CLOTH: f64 = rgb(0x7793ab);

const TRAVEL: Rect = SCREEN.travel;

// The door display, two door telltales and gangway LED share one live texture.
const ROUTE: Rect = [TRAVEL[0], TRAVEL[1], TRAVEL[2], TRAVEL[3] * 0.826];

const GANGWAY: Rect =
    [TRAVEL[0] + TRAVEL[2] * 0.054, TRAVEL[1] + TRAVEL[3] * 0.847, TRAVEL[2] * 0.892, TRAVEL[3] * 0.15];

fn lamp(s: f64) -> Rect {
    let [u, v, w, h] = TRAVEL;
    [u + w * (if s < 0. { 0.009 } else { 0.967 }), v + h * 0.9, w * 0.024, h * 0.06]
}

fn divider(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    let at = |d: f64, y: f64| [s * (f.width / 2. - d), f.floor + y, z];
    let outline = [[0.132, 0.172], [0.644, 0.172], [0.644, 0.485], [0.132, 0.641]];
    let profile = outline.iter().copied().map(|[x, y]| at(x, y)).collect::<Vec<_>>();
    m.loft(LINING, SKIRT, &profile, &profile.iter().copied().map(|[x, y, z]| [x, y, z + 0.023]).collect::<Vec<_>>(), true);
    for a in [0., 0.023] {
        m.fill(LINING, SKIRT, &(|d: f64, h: f64| [s * (f.width / 2. - d), f.floor + h, z + a]), &outline);
    }
    m.quad(PANE, rgb(0xbed8db), at(0.139, 0.598), at(0.632, 0.465), at(0.632, 1.508), at(0.139, 1.841), None, None, None);
    m.rod(RAIL, STEEL, at(0.111, 1.849), at(0.637, 1.503), 0.023, 7., 0.023, true);
    m.tube(
        RAIL,
        STEEL,
        &[at(0.635, 0.178), at(0.635, 1.548), at(0.656, 1.615), at(0.846, 1.811), at(0.864, 1.868), at(0.864, 2.265)],
        0.017,
        8.,
        false,
    );
    // Frosted stripes break around a plane silhouette on the clear partition.
    let frost = |x: f64, y: f64| [s * (f.width / 2. - 0.389 - x), f.floor + 0.905 + y, z + 0.002];
    for k in js::range_to(-11., 11.) {
        let x = k * 0.019;
        let low = -0.316 - 0.28 * x;
        let high = 0.32 - js::abs(x) * 0.34;
        if js::abs(x) > 0.128 {
            m.sheet(LINING, WHITE, &frost, x - 0.002, low, x + 0.002, high, None);
        } else {
            m.sheet(LINING, WHITE, &frost, x - 0.002, low, x + 0.002, -0.14, None);
            m.sheet(LINING, WHITE, &frost, x - 0.002, 0.113, x + 0.002, high, None);
        }
    }
    for q in SIDES {
        m.quad(LINING, WHITE, frost(0., 0.), frost(0.122 * q, -0.076), frost(0.122 * q, -0.043), frost(0., 0.042), None, None, None);
        m.quad(LINING, WHITE, frost(0., -0.089), frost(0.054 * q, -0.118), frost(0.054 * q, -0.095), frost(0., -0.065), None, None, None);
    }
    m.round(LINING, WHITE, &frost, 0., -0.012, 0.035, 0.195, 0.016, 2.);
}

fn seats(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, priority: bool) {
    let count = if priority { 3. } else { AIRPORT_BENCH.count };
    let pitch = AIRPORT_BENCH.pitch;
    let a = mid - count * pitch / 2.;
    let b = mid + count * pitch / 2.;
    let at = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    m.box_(LINING, SKIRT, at(0.134, 0.322, mid), [0.042, 0.574, b - a]);
    m.box_(RAIL, STEEL, at(0.356, 0.333, mid), [0.442, 0.071, b - a]);
    if !m.detailed {
        m.box_(UPHOLSTERY, CLOTH, at(0.382, 0.411, mid), [0.461, 0.087, b - a]);
        m.box_(UPHOLSTERY, CLOTH, at(0.19, 0.612, mid), [0.121, 0.367, b - a]);
        return;
    }
    for k in js::range(0., count) {
        let start = a + pitch * k;
        let reserved = !priority && js::abs(mid) > 2. && s * mid > 0. && k == (if s < 0. { 0. } else { count - 1. });
        let color = if reserved { rgb(0xb41c54) } else { CLOTH };
        for pad in [PAN, BACK] {
            m.upholstered_pad(pad, color, s, f.width / 2., f.floor, start, start + pitch);
        }
        if reserved {
            m.sheet(VINYL, rgb(0xc52e5d), &top_at(f.floor + 0.006), s * 0.28, start, s * 0.91, start + pitch, None);
            m.sticker(
                STICKER,
                PLACARD.maternity_floor,
                &(|u: f64, v: f64| [s * (0.591 - v), f.floor + 0.008, start + pitch / 2. - s * u]),
                0.,
                0.,
                0.45,
                0.45,
            );
        }
    }
    for z in [a - 0.027, b + 0.005] {
        divider(m, f, s, z);
    }
    if priority {
        m.sticker(STICKER, AIRPORT_PLACARD.priority_floor, &top_at(f.floor + 0.008), s * 0.599, mid, 0.343, -0.998);
    }
    if !priority {
        m.tube(
            RAIL,
            STEEL,
            &[
                at(0.41, 0.318, mid),
                at(0.584, 0.312, mid),
                at(0.628, 0.327, mid),
                at(0.655, 0.363, mid),
                at(0.657, 1.494, mid),
                at(0.674, 1.556, mid),
                at(0.844, 1.779, mid),
                at(0.86, 1.846, mid),
                at(0.86, 2.265, mid),
            ],
            0.016,
            8.,
            false,
        );
    }
}

fn ceiling(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let a = g.cab_back + 0.04;
    let b = g.back - 0.05;
    let mid = (a + b) / 2.;
    let len = b - a;
    let t = g.ceiling;
    for s in SIDES {
        m.box_(LINING, WHITE, [s * 0.934, t - 0.059, mid], [0.246, 0.101, len]);
        m.box_(LIGHT, rgb(0xfffcf4), [s * 0.945, t - 0.116, mid], [0.19, 0.021, len - 0.02]);
        m.box_(RAIL, STEEL, [s * 0.824, t - 0.115, mid], [0.014, 0.026, len]);
        m.box_(RUBBER, rgb(0x585c61), [s * 0.335, t - 0.017, mid], [0.022, 0.018, len]);
        if !m.detailed {
            continue;
        }
        // The wide network map sits on the canted panel above the centre seats.
        let panel = |depth: f64| move |u: f64, v: f64| [s * (g.half - 0.247 - depth - v * 0.59), t - 0.286 + v, u];
        m.ring(LINING, WHITE, &panel(0.), 0., 0., 1.31, 0.388, 0.052, 0.025);
        m.sticker(STICKER, PLACARD.airport_map, &panel(0.004), 0., 0., s * 1.237, 0.361);
        let x = s * 0.696;
        let y = f.floor + 1.917;
        m.rod(RAIL, STEEL, [x, y, a], [x, y, b], 0.017, 10., 0.017, true);
        for k in js::range_to(0., 11.) {
            let z = mix(a + 0.036, b - 0.036, k / 11.);
            m.rod(RAIL, STEEL, [x, y, z], [x, t, z], 0.014, 7., 0.014, true);
            m.rod(RAIL, STEEL, [x, y, z - 0.033], [x, y, z + 0.033], 0.023, 8., 0.023, true);
        }
        for k in js::range(0., 50.) {
            let z = mix(a, b, (k + 0.5) / 50.);
            if f.doors.iter().copied().any(|d| js::abs(z - d) < 0.47) {
                continue;
            }
            let base = y - (if k % 2. == 0. { 0.127 } else { 0.18 });
            m.rod(RAIL, STEEL, [x, y, z - 0.026], [x, y, z + 0.026], 0.027, 8., 0.027, true);
            m.rod(STRAP, rgb(0x92979a), [x, y, z], [x, base, z], 0.012, 5., 0.012, true);
            let triangular = js::abs(z) < 7.7;
            let shape: Vec<UV> = if triangular {
                vec![
                    [0., 0.],
                    [0.021, -0.01],
                    [0.067, -0.086],
                    [0.066, -0.109],
                    [0.052, -0.122],
                    [-0.052, -0.122],
                    [-0.066, -0.109],
                    [-0.067, -0.086],
                    [-0.021, -0.01],
                ]
            } else {
                js::range(0., 12.).map(|j| [0.065 * js::sin(j * js::PI / 6.), 0.065 * (js::cos(j * js::PI / 6.) - 1.)]).collect::<Vec<_>>()
            };
            m.tube(LOOP, BLUE, &shape.iter().map(|[dx, dy]| [x + dx * 0.94, base + dy, z + dx * 0.34]).collect::<Vec<_>>(), 0.012, 7., true);
        }
    }
    if !m.detailed {
        return;
    }
    for j in js::range(0., 12.) {
        let z = mix(a, b, (j + 0.5) / 12.);
        m.box_(LINING, rgb(0xdddfe0), [0., t - 0.017, z], [0.585, 0.033, len / 12. - 0.01]);
        m.box_(RUBBER, rgb(0x373f48), [0., t - 0.037, z], [0.236, 0.015, len / 12. - 0.24]);
        for k in js::range_to(-5., 5.) {
            m.box_(LINING, WHITE, [k * 0.022, t - 0.051, z], [0.012, 0.02, len / 12. - 0.246]);
        }
        if j % 3. == 0. {
            m.rod(LINING, WHITE, [0., t - 0.053, z], [0., t - 0.086, z], 0.079, 10., 0.079, true);
            m.rod(RUBBER, rgb(0x272a2e), [0., t - 0.083, z], [0., t - 0.104, z], 0.044, 10., 0.044, true);
        }
    }
}

fn door(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    let y = f.floor + 2.041;
    let x = s * (f.width / 2. - 0.252);
    // Sloped enclosure over the door pocket, with corner indicators below.
    let face = |off: f64| move |u: f64, v: f64| [x - s * (0.48 * v + off), y + v, z + u];
    let profile = |dz: f64| vec![face(0.)(dz, -0.16), face(0.)(dz, 0.16), face(-0.166)(dz, 0.16), face(-0.056)(dz, -0.16)];
    let left = profile(-0.696);
    let right = profile(0.696);
    m.loft(LINING, rgb(0xc6cbd4), &left, &right, true);
    for p in [left, right] {
        m.quad(LINING, WHITE, p[0], p[1], p[2], p[3], None, None, None);
    }
    m.sheet(RUBBER, rgb(0x222837), &face(0.002), -0.512, -0.127, 0.512, 0.127, None);
    if !m.detailed {
        return;
    }
    m.sticker(MONITOR, ROUTE, &face(0.004), 0., 0., s * 1.009, 0.244);
    for sign in SIDES {
        let at = |u: f64, v: f64| [s * (f.width / 2. - 0.159), y - 0.176 + v, z + sign * (f.door_width * 0.5 + 0.016 + u)];
        m.box_(LINING, WHITE, [s * (f.width / 2. - 0.136), y - 0.231, z + sign * (f.door_width * 0.5 + 0.07)], [0.041, 0.146, 0.126]);
        m.box_(RAIL, STEEL, [s * (f.width / 2. - 0.138), y - 0.101, z + sign * (f.door_width * 0.5 + 0.07)], [0.039, 0.127, 0.126]);
        let a = at(0., 0.);
        let b = at(0.109, 0.);
        let c = at(0., -0.109);
        m.card_tri(MONITOR, lamp(s), a, b, c);
    }
}

fn passage(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, z: f64, side: f64) {
    let y = f.floor;
    let w = g.half - 0.111;
    for s in SIDES {
        m.sheet(LINING, WHITE, &flat_at(z), s * 0.618, y, s * w, g.ceiling, None);
        m.box_(RUBBER, rgb(0x35404e), [s * 0.588, y + 1.01, z], [0.061, 2.02, 0.206]);
        m.box_(LINING, SKIRT, [s * 0.731, y + 1.014, z + side * 0.03], [0.225, 2.027, 0.057]);
        if !m.detailed {
            continue;
        }
        let x = s * 0.734;
        m.tube(
            RAIL,
            STEEL,
            &[[x, y + 0.234, z], [x, y + 0.289, z + side * 0.098], [x, y + 1.731, z + side * 0.098], [x, y + 1.787, z]],
            0.018,
            8.,
            false,
        );
        let wall = flat_at(z + side * 0.009);
        if side != s {
            m.ring(RAIL, STEEL, &wall, s * 1.144, y + 1.503, 0.43, 0.715, 0.009, 0.005);
            m.sticker(STICKER, AIRPORT_PLACARD.panto, &wall, s * 0.991, y + 1.067, side * 0.114, 0.04);
            continue;
        }
        // Set 223: the map, CCTV notice, intercom and car number share the
        // right cabinet. They don't repeat on the opposite inspection hatch.
        m.ring(RAIL, STEEL, &wall, s * 1.13, y + 1.041, 0.523, 1.659, 0.009, 0.004);
        m.sticker(STICKER, AIRPORT_PLACARD.maker, &wall, s * 0.996, y + 2.072, side * 0.171, 0.092);
        m.sticker(MONITOR, if side > 0. { SCREEN.car_label } else { SCREEN.hotline }, &wall, s * 1.047, y + 1.952, side * 0.284, 0.074);
        m.sticker(STICKER, AIRPORT_PLACARD.cctv, &wall, s * 1.021, y + 1.78, side * 0.166, 0.104);
        m.sticker(STICKER, AIRPORT_PLACARD.controller, &wall, s * 1.294, y + 1.801, side * 0.14, 0.068);
        m.sticker(STICKER, PLACARD.airport_chart, &wall, s * 1.143, y + 1.577, side * 0.428, 0.223);
        m.sticker(STICKER, AIRPORT_PLACARD.intercom, &wall, s * 1.117, y + 1.209, side * 0.204, 0.162);
        m.sticker(STICKER, AIRPORT_PLACARD.extinguisher, &wall, s * 1.001, y + 0.943, side * 0.188, 0.138);
        m.box_(RAIL, STEEL, [s * 0.944, y + 1.22, z + side * 0.009], [0.114, 0.19, 0.016]);
        m.rod(RAIL, rgb(0x2c343b), [s * 0.944, y + 1.23, z + side * 0.018], [s * 0.944, y + 1.23, z + side * 0.026], 0.012, 9., 0.012, true);
        for h in [1.169, 1.281] {
            for k in [-1., 0., 1.] {
                m.rod(
                    RUBBER,
                    rgb(0x24272b),
                    [s * (0.944 + k * 0.012), y + h, z + side * 0.018],
                    [s * (0.944 + k * 0.012), y + h, z + side * 0.02],
                    0.003,
                    5.,
                    0.003,
                    true,
                );
            }
        }
    }
    m.sheet(LINING, WHITE, &flat_at(z), -0.618, y + 2.008, 0.618, g.ceiling, None);
    m.box_(RAIL, STEEL, [0., y + 0.012, z], [1.186, 0.024, 0.203]);
    m.box_(RUBBER, rgb(0x171c22), [0., y + 2.131, z], [0.889, 0.095, 0.044]);
    if m.detailed {
        m.sticker(MONITOR, GANGWAY, &flat_at(z + side * 0.024), 0., y + 2.131, side * 0.877, 0.079);
    }
}

fn cab_partition(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let y = f.floor;
    let z = g.cab_back;
    let w = g.half - 0.111;
    let wall = flat_at(z);
    for s in SIDES {
        m.sheet(LINING, WHITE, &wall, s * 0.133, y, s * w, g.ceiling, None);
    }
    m.sheet(LINING, WHITE, &wall, -0.133, y, 0.133, y + 1.015, None);
    m.sheet(LINING, WHITE, &wall, -0.133, y + 1.73, 0.133, g.ceiling, None);
    m.ring(RAIL, STEEL, &flat_at(z + 0.003), 0., y + 1.013, 0.631, 2.023, 0.035, 0.018);
    m.ring(RUBBER, rgb(0x252a30), &flat_at(z + 0.006), 0., y + 1.371, 0.318, 0.768, 0.096, 0.028);
    m.round(PANE, rgb(0x405464), &flat_at(z + 0.004), 0., y + 1.371, 0.276, 0.722, 0.075, 3.);
    m.box_(RAIL, STEEL, [-0.239, y + 0.929, z + 0.015], [0.029, 0.152, 0.026]);
    if !m.detailed {
        return;
    }
    m.sticker(MONITOR, GANGWAY, &flat_at(z + 0.007), -0.864, y + 2.115, 0.88, 0.083);
    m.sticker(MONITOR, SCREEN.car_label, &flat_at(z + 0.008), 0., y + 1.867, 0.312, 0.098);
    m.sticker(STICKER, PLACARD.call, &flat_at(z + 0.009), 0.912, y + 1.382, 0.127, 0.182);
    m.sticker(STICKER, PLACARD.staff, &flat_at(z + 0.007), 0., y + 0.839, 0.181, 0.072);
    m.ring(RAIL, STEEL, &flat_at(z + 0.004), -0.866, y + 1.487, 0.916, 0.778, 0.018, 0.006);
    m.box_(RAIL, STEEL, [0.979, y + 0.535, z + 0.057], [0.235, 0.627, 0.112]);
    m.rod(GEL, rgb(0xc1212c), [0.979, y + 0.227, z + 0.143], [0.979, y + 0.642, z + 0.143], 0.072, 12., 0.072, true);
    m.box_(RUBBER, rgb(0x24262b), [0.979, y + 0.675, z + 0.143], [0.111, 0.042, 0.058]);
    for h in [0.736, 0.89] {
        m.rod(RAIL, STEEL, [-1.259, y + h, z + 0.058], [-0.419, y + h, z + 0.058], 0.014, 8., 0.014, true);
    }
}

fn baggage(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64) {
    let point = |d: f64, h: f64, z: f64| [s * (f.width / 2. - d), f.floor + h, mid + z];
    for dz in [-0.55, 0.55] {
        m.box_(LINING, SKIRT, point(0.393, 0.72, dz), [0.544, 1.43, 0.038]);
        m.tube(RAIL, STEEL, &[point(0.164, 1.423, dz), point(0.182, 1.51, dz), point(0.609, 1.51, dz), point(0.651, 1.423, dz)], 0.018, 6., false);
    }
    for y in [0.1, 0.81, 1.4] {
        m.box_(RAIL, STEEL, point(0.394, y, 0.), [0.537, 0.038, 1.09]);
        m.rod(RAIL, STEEL, point(0.653, y + 0.04, -0.536), point(0.653, y + 0.04, 0.536), 0.018, 7., 0.018, true);
    }
}

pub fn airport_interior(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let floor = top_at(f.floor + 0.002);
    let w = g.half - 0.11;
    m.sheet(VINYL, rgb(0xa9b6c1), &floor, -0.643, g.cab_back, 0.643, g.back, None);
    for s in SIDES {
        m.sheet(VINYL, rgb(0x485b71), &floor, s * 0.643, g.cab_back, s * w, g.back, None);
        for z in f.doors.iter().copied() {
            door(m, f, s, z);
        }
        for i in js::range(1., f.doors.len() as f64) {
            seats(m, f, s, (f.doors[(i - 1.) as usize] + f.doors[i as usize]) / 2., false);
        }
        if !cab {
            baggage(m, f, s, s * 8.728);
            seats(m, f, s, -s * 8.735, true);
        } else if s > 0. {
            seats(m, f, s, 8.735, true);
        } else {
            for h in [0.7, 0.89] {
                m.rod(RAIL, STEEL, [s * 1.372, f.floor + h, 8.045], [s * 1.372, f.floor + h, 9.435], 0.017, 8., 0.017, true);
            }
        }
    }
    ceiling(m, f, g);
    passage(m, f, g, g.back - 0.029, -1.);
    if cab {
        cab_partition(m, f, g);
    } else {
        passage(m, f, g, g.cab_back, 1.);
    }
}
