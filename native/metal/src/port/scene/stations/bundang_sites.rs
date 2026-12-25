//! What sets the underground stations of the Bundang line in Seoul apart:
//! stone, tiles and pictures on the walls of the ticket halls, the dark
//! ceiling of Hanti and the walls beyond the tracks of Dogok. Colours and the
//! order of the parts are read off the photographs named at each piece. Places
//! and sizes are estimates, and the pictures are our own.
use super::hall_fittings::print;
use super::line2_halls::{Picture, Upper};
use crate::canvas::css;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, RISER};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Kd"
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let hall = upper.hall;
    if !ours(b) || hall.doors || hall.windows.is_some() {
        return;
    }
    // Pictures on the back wall need the floor behind the stairs.
    let back = hall.rear.is_none() && hall.right - hall.left > 8.;
    match id {
        "K211" => {
            uprights(b, upper);
            if back {
                waves(b, upper);
            }
        }
        "K212" => courses(b, hall),
        "K216" => leaves(b, upper),
        "K218" => {
            loose_tiles(b, hall);
            escape_strip(b, hall);
            round_bench(b, upper);
            if back {
                bay(b, upper);
            }
        }
        "K219" => {
            ribbed_joints(b, upper);
            if back {
                terrace(b, hall);
            }
        }
        "K220" => {
            marble_foot(b, hall);
            tiled_exits(b, hall);
            if back {
                mountains(b, upper);
                tiers(b, hall);
            }
        }
        _ => {}
    }
}

/// Both side walls: the face, the direction into the hall and the number that
/// `Upper::bare` takes.
fn sides(hall: &Hall) -> [(f64, f64, usize); 2] {
    [(hall.left, 1., 0), (hall.right, -1., 1)]
}
/// A course along a wall from `low` to `high` above the floor.
fn course(b: &Batch, hall: &Hall, [x, s]: [f64; 2], out: f64, [low, high]: [f64; 2], color: u32) {
    let line = [P(x + s * out, hall.y + low), P(x + s * out, hall.y + high)];
    b.sweep(Mat::PAINT, hall.a, hall.z, &line, color, 1., 3.2);
}

/// Narrow charcoal slabs on end in the pale stone of Seoul Forest (37160,
/// 37161, 34860).
fn uprights(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    for (x, s, side) in sides(hall) {
        for d in js::upto(hall.a + 1.8, hall.z - 0.6, 3.6) {
            if (upper.bare)(d, 0.2, side) {
                let wall = Picture { b, at: &|u, h| b.coord(d + u, x + s * 0.01, hall.y + h) };
                wall.rect([-0.15, 0.15], [0.72, 2.5], 0x55585c);
            }
        }
    }
}
/// White tiles with bundles of coloured lines that rise and fall, in a beige
/// frame (46034, 37166). The course of the lines is our own.
fn waves(b: &Batch, upper: &Upper) {
    let &Hall { a, y, left, right, .. } = upper.hall;
    finish_materials(&b.kit);
    let half = js::min(5.4, (right - left) / 2. - 0.6);
    let mid = (left + right) / 2.;
    let (low, high) = (0.3, js::min(2.7, upper.top - y - 0.15));
    let layer = |out: f64| move |u: f64, h: f64| b.coord(a + out, mid + u, y + h);
    let (ground, face) = (layer(0.02), layer(0.03));
    Picture { b, at: &ground }.rect([-half - 0.12, half + 0.12], [low - 0.12, high + 0.12], 0xb7a78f);
    let [p, q, r, s] = [[-half, low], [half, low], [half, high], [-half, high]].map(|[u, h]| b.coord(a + 0.025, mid + u, y + h));
    let tile = Wall::Square;
    b.quad(tile.material(), p, q, r, s, 0xe9e9e4, tile.pitch());
    b.quad(tile.material(), q, p, s, r, 0xe9e9e4, tile.pitch());
    let picture = Picture { b, at: &face };
    // Middle height, swing, phase and colour of each line.
    const BLUE: u32 = 0x4f79b8;
    const GOLD: u32 = 0xd6a23c;
    const GREEN: u32 = 0x86a83f;
    const DARK: u32 = 0x3c4048;
    for (from, swing, phase, colors) in [(1.0, 0.42, 0., [BLUE, BLUE, 0x8fb0d8, BLUE]), (1.55, 0.36, 2.1, [GOLD, DARK, GOLD, GREEN]), (0.62, 0.2, 4., [GREEN, GREEN, GOLD, GREEN])] {
        for (k, color) in colors.into_iter().enumerate() {
            let k = k as f64;
            let at = |i: f64| {
                let t = i / 30.;
                let h = from + k * 0.11 + swing * (1. - k * 0.12) * js::sin(phase + t * PI * 3.2) * (0.5 + t * 0.5);
                [-half + 0.05 + t * (2. * half - 0.1), js::max(low + 0.05, js::min(high - 0.1, h))]
            };
            for i in js::range(0., 30.) {
                let ([u, g], [v, h]) = (at(i), at(i + 1.));
                picture.quad([[u, g], [v, h], [v, h + 0.055], [u, g + 0.055]], color, 1.);
            }
        }
    }
}

/// Two courses of beige stone between the grey ones of Apgujeong Rodeo, here
/// and there a dark slab in them (40076, 32755, 40078). The door in 40076
/// serves as the measure of their heights.
fn courses(b: &Batch, hall: &Hall) {
    for (x, s, _) in sides(hall) {
        for (i, [low, high]) in [[1.25, 1.55], [2.2, 2.5]].into_iter().enumerate() {
            course(b, hall, [x, s], 0.008, [low, high], 0xb9a996);
            for d in js::upto(hall.a + 2. + i as f64 * 1.2, hall.z - 1.4, 9.6) {
                b.sweep(Mat::PAINT, d, d + 1.2, &[P(x + s * 0.011, hall.y + low), P(x + s * 0.011, hall.y + high)], 0x5b5f62, 1., 3.2);
            }
        }
    }
}

/// The dark ceiling of Hanti outside the gates: metal leaves hang under it
/// between two strips of lit coloured glass (23451, 23452).
fn leaves(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, z, left, right, .. } = upper.hall;
    let top = upper.top;
    // From behind the board half way to the exits to the exit light.
    let (u, v) = (gate + 7.4, z - 4.2);
    let wide = right - left;
    if v - u < 3. || wide < 12. || top - y > 3.2 {
        return;
    }
    // The strips keep clear of the rows of lamps in concourse.rs.
    let lamps = js::max(3., js::round(wide / 3.4));
    let step = wide / lamps;
    let strips = [left + step * 1.28, right - step * 1.28];
    let sky = Picture { b, at: &|d, x| b.coord(d, x, top - 0.006) };
    sky.quad([[u, strips[0] - 0.45], [v, strips[0] - 0.45], [v, strips[1] + 0.45], [u, strips[1] + 0.45]], 0x1d1d1f, 1.);
    let glass = print(b, "Hanti coloured glass", 256., 512., 1.05, |p| {
        const TONES: [&str; 9] = ["#e8c33a", "#3f8fd0", "#d8433a", "#f1ece0", "#5aa65a", "#e88a34", "#74c3cf", "#f3dd8a", "#33579c"];
        p.set_fill_style(css("#2a2a2c"));
        p.fill_rect(0., 0., 256., 512.);
        let rng = random(216.);
        for i in 0..20 {
            for j in 0..40 {
                p.set_fill_style(css(TONES[(rng.next() * 9.) as usize % 9]));
                p.fill_rect(4. + f64::from(i) * 12.4, 6. + f64::from(j) * 12.5, 11., 11.);
            }
        }
    });
    let panes = js::max(1., js::round((v - u) / 1.2));
    let long = (v - u) / panes;
    for x in strips {
        for i in js::range(0., panes) {
            b.face(glass, u + (i + 0.5) * long, x, top - 0.012, 0.6, long - 0.03, 0., WHITE, HALF);
        }
    }
    let rng = random(23452.);
    for i in 0..90 {
        let (d, x) = (u + 0.3 + rng.next() * (v - u - 0.6), strips[0] + 0.55 + rng.next() * (strips[1] - strips[0] - 1.1));
        let (turn, drop) = (rng.next() * PI * 2., 0.09 + rng.next() * 0.16);
        let lamp = left + (js::floor((x - left) / step) + 0.5) * step;
        let row = gate + js::round((d - gate) / 3.) * 3.;
        let lit = js::abs(x - lamp) < 0.6 && js::abs(d - row) < 0.6;
        if lit || upper.posts.iter().any(|p| (p[0] - d).hypot(p[1] - x) < p[2] + 0.28) {
            continue;
        }
        let (c, s) = (js::cos(turn), js::sin(turn));
        let at = |along: f64, side: f64| b.coord(d + c * along - s * side, x + s * along + c * side, top - drop - along * 0.12);
        let color = if i % 7 == 0 { 0xd3d4d0 } else { [0xa8693f, 0xb87c4c, 0x8f5633][i % 3] };
        let [tip, l, end, r] = [at(0.18, 0.), at(-0.03, 0.07), at(-0.18, 0.), at(-0.03, -0.07)];
        b.quad(Mat::PAINT, tip, l, end, r, tint(color, 1.4), 1.);
        b.quad(Mat::PAINT, r, end, l, tip, tint(color, 1.4), 1.);
    }
}

/// Beige tiles strewn among the white ones of Guryong (40044, 32737, 35363).
/// They lie on the grid of the 0.2 m tiles. Which ones is an estimate.
fn loose_tiles(b: &Batch, hall: &Hall) {
    let rng = random(218.);
    for (x, s, _) in sides(hall) {
        let wall = Picture { b, at: &|d, h| b.coord(d, x + s * 0.006, hall.y + h) };
        for i in js::range(js::ceil(hall.a / 0.2), js::floor(hall.z / 0.2)) {
            for j in js::range(2., 9.) {
                if rng.next() < 0.24 {
                    wall.rect([i * 0.2 + 0.008, i * 0.2 + 0.192], [j * 0.2 + 0.008, j * 0.2 + 0.192], 0xd2c3a6);
                }
            }
        }
    }
}
/// The pale strip with green arrows over the skirting, as on the platforms
/// (40045, 40048, 35363). The arrows point to the exits.
fn escape_strip(b: &Batch, hall: &Hall) {
    for (x, s, _) in sides(hall) {
        course(b, hall, [x, s], 0.014, [0.13, 0.21], 0xe3da9c);
        for d in js::upto(hall.a + 0.8, hall.z - 0.4, 1.2) {
            let mark = Picture { b, at: &|u, h| b.coord(d + u, x + s * 0.017, hall.y + 0.17 + h) };
            mark.rect([-0.07, 0.03], [-0.007, 0.007], 0x1d5a34);
            mark.quad([[0.02, -0.026], [0.07, 0.], [0.07, 0.], [0.02, 0.026]], 0x1d5a34, 1.);
        }
    }
}
/// A bench with eight sides round a wooden cone (35363).
fn round_bench(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, z, right, .. } = upper.hall;
    let x = right - 1.75;
    let clear = |d: f64| upper.posts.iter().all(|p| (p[0] - d).hypot(p[1] - x) > p[2] + 1.6);
    let Some(d) = js::upto(gate + 7.8, z - 5., 0.4).find(|&d| clear(d)) else { return };
    const WOOD: u32 = 0x7d2f22;
    const CREAM: u32 = 0xe6d3a2;
    for (r, low, high, color) in [
        (0.64, 0., 0.06, WOOD),
        (0.62, 0.06, 0.34, CREAM),
        (0.92, 0.34, 0.41, WOOD),
        (0.88, 0.41, 0.425, CREAM),
        (0.38, 0.425, 0.56, WOOD),
        (0.35, 0.56, 0.69, WOOD),
        (0.32, 0.69, 0.82, WOOD),
        (0.31, 0.82, 0.835, CREAM),
    ] {
        b.octagon(Mat::PAINT, d, x, y + (low + high) / 2., r, high - low, color);
    }
}
/// Boats on a sandy shore, on the wall behind the stairs of Guryong (33985).
/// The real picture shows people at work. This one is our own.
fn bay(b: &Batch, upper: &Upper) {
    let &Hall { a, y, left, right, .. } = upper.hall;
    let half = js::min(5., (right - left) / 2. - 0.6);
    let mid = (left + right) / 2.;
    let high = js::min(2.75, upper.top - y - 0.1);
    let layer = |k: f64| move |u: f64, h: f64| b.coord(a + 0.018 + k * 0.004, mid + u, y + h);
    let (ground, hills, front) = (layer(0.), layer(1.), layer(2.));
    let [ground, hills, front] = [&ground as &dyn Fn(f64, f64) -> Vector3, &hills, &front].map(|at| Picture { b, at });
    ground.rect([-half, half], [2.05, high], 0xc3cbc9);
    ground.rect([-half, half], [1.62, 2.05], 0x7fa9ad);
    ground.rect([-half, half], [0.95, 1.62], 0xd2b98e);
    for (u, wide, tall, color) in [(-0.7, 0.24, 0.26, 0x6f9a86), (-0.42, 0.3, 0.17, 0x87ab93), (0.55, 0.36, 0.22, 0x6f9a86)] {
        let at = |k: f64| [half * (u + wide * (k / 6. - 1.)), 2.03 + tall * js::sin(k * PI / 12.)];
        for k in js::range(0., 12.) {
            let (p, q) = (at(k), at(k + 1.));
            hills.quad([[p[0], 2.03], [q[0], 2.03], q, p], color, 1.);
        }
    }
    // Foam where the sea ends.
    for i in js::range(0., 12.) {
        let at = |k: f64| [half * (k / 6. - 1.), 1.6 + 0.045 * js::sin(k * 1.9)];
        let (p, q) = (at(i), at(i + 1.));
        hills.quad([p, q, [q[0], q[1] + 0.05], [p[0], p[1] + 0.05]], 0xe9ece6, 1.);
    }
    for (u, h, size, color) in [(-0.62, 1.2, 1.15, 0x8f3f2c), (0.08, 1.42, 0.8, 0x6b4a34), (0.64, 1.12, 1.25, 0x3f6d86)] {
        let u = half * u;
        front.quad([[u - size * 0.62, h], [u + size * 0.5, h], [u + size * 0.86, h + size * 0.3], [u - size * 0.8, h + size * 0.24]], color, 1.);
        front.quad([[u - size * 0.8, h + size * 0.24], [u + size * 0.86, h + size * 0.3], [u + size * 0.86, h + size * 0.35], [u - size * 0.8, h + size * 0.29]], 0xe2d5b8, 1.);
        front.limb([u, h + size * 0.27], [u + 0.03, h + size * 0.95], 0.045, 0.03, 0x5b4636);
    }
}

/// Joints of the ribbed clay slabs of Gaepo-dong, 0.6 by 0.33 m (40042, 35356).
fn ribbed_joints(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let tall = upper.top - hall.y;
    for (x, s, side) in sides(hall) {
        for h in js::upto(0.46, tall - 0.05, 0.33) {
            course(b, hall, [x, s], 0.006, [h - 0.006, h + 0.006], 0x857c6e);
        }
        let wall = Picture { b, at: &|d, h| b.coord(d, x + s * 0.007, hall.y + h) };
        for d in js::upto(hall.a + 0.6, hall.z - 0.1, 0.6) {
            if (upper.bare)(d, 0.02, side) {
                wall.rect([d - 0.005, d + 0.005], [0.13, tall], 0x857c6e);
            }
        }
    }
}
/// Granite steps with dark bowls in the corner behind the stairs (34503).
fn terrace(b: &Batch, hall: &Hall) {
    let &Hall { a, y, right, .. } = hall;
    const DEEP: f64 = 1.1;
    let mut x = right;
    for (wide, tall, bowl) in [(0.9, 1.15, 0.), (1.2, 0.72, 0.24), (1.3, 0.36, 0.3)] {
        let mid = x - wide / 2.;
        b.box_(Mat::GRANITE, a + DEEP / 2. + 0.02, mid, y + tall / 2., wide, tall, DEEP, 0xc9c9c5);
        b.box_(Mat::PAINT, a + DEEP / 2. + 0.02, mid, y + 0.05, wide + 0.02, 0.1, DEEP + 0.03, 0x2a2829);
        if bowl > 0. {
            let foot = y + tall;
            const IRON: u32 = 0x3d3a37;
            b.pole(Mat::PAINT, a + 0.6, mid, foot + 0.02, 0.13, 0.04, IRON);
            b.pole(Mat::PAINT, a + 0.6, mid, foot + 0.17, 0.035, 0.28, IRON);
            for (k, r) in [0.55, 0.82, 1.].into_iter().enumerate() {
                b.pole(Mat::PAINT, a + 0.6, mid, foot + 0.33 + k as f64 * 0.05, bowl * r, 0.05, IRON);
            }
        }
        x -= wide;
    }
}

/// Veined marble along the foot of the granite walls of Daemosan (40031,
/// 40029, 40033).
fn marble_foot(b: &Batch, hall: &Hall) {
    finish_materials(&b.kit);
    let marble = Wall::Marble;
    for (x, s, _) in sides(hall) {
        let line = [P(x + s * 0.008, hall.y + 0.13), P(x + s * 0.008, hall.y + 0.72)];
        b.sweep(marble.material(), hall.a, hall.z, &line, 0xc3c6c8, marble.pitch(), 3.2);
    }
}
/// Small white tiles line the stairs to the street there, where the hall has
/// stone (32727, 20792).
fn tiled_exits(b: &Batch, hall: &Hall) {
    if hall.climb() < 1. {
        return;
    }
    finish_materials(&b.kit);
    let up = hall.y + hall.climb() * RISER;
    let tile = Wall::Square;
    for mouth in hall.mouths {
        for s in [-1., 1.] {
            let x = mouth - s * (MOUTH_WIDTH / 2. - 0.01);
            let line = [P(x, hall.y), P(x, up + 2.46)];
            b.sweep(tile.material(), hall.z + 0.02, hall.z + hall.mouth_run() - 0.02, &line, 0xe6e2dd, tile.pitch(), 3.2);
        }
    }
}
/// Round hills under a golden sky with a red sun, over the seats behind the
/// stairs (25724, 30466). The real one hangs over the way in. Outlines are our
/// own.
fn mountains(b: &Batch, upper: &Upper) {
    let &Hall { a, y, left, right, .. } = upper.hall;
    let half = js::min(5.5, (right - left) / 2. - 0.6);
    let mid = (left + right) / 2.;
    let (low, high) = (1.3, js::min(2.8, upper.top - y - 0.1));
    let put = |k: f64| move |u: f64, h: f64| b.coord(a + 0.016 + k * 0.003, mid + u, y + h);
    let sky = put(0.);
    let sky = Picture { b, at: &sky };
    sky.rect([-half, half], [low, high], 0xd2aa55);
    // Wavy lines of cloud.
    let cloud = put(1.);
    let cloud = Picture { b, at: &cloud };
    for (k, color) in [0xe3cf96, 0xb9c0a0, 0xe3cf96].into_iter().enumerate() {
        let at = |i: f64| [half * (i / 9. - 1.), high - 0.18 - k as f64 * 0.24 + 0.05 * js::sin(i * 0.9 + k as f64 * 2.)];
        for i in js::range(0., 18.) {
            let (p, q) = (at(i), at(i + 1.));
            cloud.quad([p, q, [q[0], q[1] + 0.06], [p[0], p[1] + 0.06]], color, 1.);
        }
    }
    let dome = |k: f64, [u, foot]: [f64; 2], [wide, tall]: [f64; 2], color: u32| {
        let at = put(k);
        let picture = Picture { b, at: &at };
        let p = |i: f64| [js::max(-half, js::min(half, u - wide * js::cos(i * PI / 12.))), foot + tall * js::sin(i * PI / 12.)];
        for i in js::range(0., 12.) {
            let (q, r) = (p(i), p(i + 1.));
            picture.quad([[q[0], foot], [r[0], foot], r, q], color, 1.);
        }
    };
    let sun = [half * 0.52, high - 0.36];
    dome(2., sun, [0.25, 0.25], 0xb8472f);
    dome(2., sun, [0.25, -0.25], 0xb8472f);
    // Each hill is a nest of domes in paler and paler bands.
    for (i, (u, wide, tall)) in [(-0.7, 0.9, 0.55), (-0.3, 1.2, 0.86), (0.18, 1., 0.68), (0.5, 1.3, 0.8), (0.86, 0.9, 0.52)].into_iter().enumerate() {
        let bands = if i % 2 == 0 { [0x4f7a5c, 0x8fae7f, 0x5d8f76] } else { [0x3d6488, 0x86a9bf, 0x4f7f9c] };
        for (j, color) in bands.into_iter().enumerate() {
            let k = 1. - j as f64 * 0.27;
            dome(3. + (i * 3 + j) as f64, [half * u, low], [wide * k, tall * k], color);
        }
    }
}
/// Two rows of timber seats on stone under the picture (40027). The real ones
/// follow a curved wall.
fn tiers(b: &Batch, hall: &Hall) {
    let &Hall { a, y, left, right, .. } = hall;
    let long = js::min(8., right - left - 2.);
    let mid = (left + right) / 2.;
    for (out, tall) in [(0.32, 0.8), (0.87, 0.42)] {
        b.box_(Mat::GRANITE, a + out, mid, y + tall / 2. - 0.03, long, tall - 0.06, 0.55, 0xb9bab8);
        b.box_(Mat::PAINT, a + out, mid, y + tall - 0.03, long + 0.02, 0.06, 0.57, 0x7a4a32);
    }
}

/// The wall beyond each track of Dogok: grey panels under a yellow band
/// (25667, 25668, 25537, 32746). `x` is its face, `s` points from it to the
/// platform, `f` and `y` are the heights of the platform and of the slab.
/// `board` is the name board and its size.
pub fn beyond(b: &Batch, id: &str, [a, z]: [f64; 2], [x, s]: [f64; 2], [f, y]: [f64; 2], centre: f64, (board, w, h): (Mat, f64, f64)) {
    if !ours(b) || id != "K217" {
        return;
    }
    let at = |out: f64| x + s * out;
    let face = [P3(at(0.006), f - 0.1, 0.5), P3(at(0.006), f + 0.6, 0.8), P3(at(0.006), f + 2.4, 0.95), P3(at(0.006), y, 0.5)];
    b.sweep(Mat::PAINT, a, z, &face, tint(0xa7a9a8, 1.4), 1., 3.2);
    for h in js::upto(f + 0.72, y - 0.1, 0.72) {
        b.sweep(Mat::PAINT, a, z, &[P(at(0.012), h - 0.008), P(at(0.012), h + 0.008)], 0x4c4e4f, 1., 3.2);
    }
    for d in js::upto(a + 0.7, z - 0.1, 1.4) {
        b.box_(Mat::PAINT, d, at(0.008), (f - 0.1 + y) / 2., 0.006, y - f + 0.1, 0.016, 0x4c4e4f);
    }
    b.sweep(Mat::PAINT, a, z, &[P(at(0.016), f + 1.7), P(at(0.016), f + 2.06)], tint(0xe3a22b, 1.6), 1., 3.2);
    // Boards every 16 m, as on the walls of the other stations.
    let first = centre + 8. + js::ceil((a + w - centre - 8.) / 16.) * 16.;
    for d in js::upto(first, z - w, 16.) {
        b.face(board, d, at(0.03), f + 1.88, w, h, s * HALF, WHITE, 0.);
    }
}
