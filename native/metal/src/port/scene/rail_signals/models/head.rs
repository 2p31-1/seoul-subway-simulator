//! Bodies, hoods and bezels of the heads, one mesh for each kind and one for afar.
use super::super::{Bulb, Kind, Mount};
use super::layout::{ARROW, BOX, Body, CASE, DRUM, LETTER, Lamp, PAIR, PANEL, PILL, ROUND, UNDER, layout};
use crate::js;
use crate::material::Mat;
use crate::scene::props::form::{Form, GLOSSY, MATTE, METAL, Made, P};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// The back of every body lies this far ahead of the axis of the post.
pub const BACK: f64 = 0.12;
const BLACK: u32 = 0x191d20;
const HOLE: u32 = 0x0c1012;
const BEZEL: u32 = 0x383e40;
const PALE: u32 = 0xc9ccc8;
/// The dark pane of the box under a shunting signal.
const PANE: u32 = 0x596063;
/// The face of a letter indicator that is out, paler than its case.
const MESH: u32 = 0x3e3c3e;
/// An arrow that is out, and how far the hood over the two reaches. Est.
const ARROW_OUT: u32 = 0xa9aca4;
const HOOD: f64 = 0.15;

/// How far ahead of the axis the glass lies: the middle of `Lens`.
pub fn glass(body: Body) -> f64 {
    front(body) + if matches!(body, Body::Letter | Body::Arrows { .. }) { 0.004 } else { 0.029 }
}
/// The front of the case that carries the lamps.
fn front(body: Body) -> f64 {
    BACK + match body {
        Body::Plate { .. } => 0.10,
        Body::Narrow { .. } => 0.15,
        Body::Round { .. } => 0.06,
        Body::Pill { .. } | Body::Shunt { .. } => 0.10,
        Body::Letter | Body::Arrows { .. } => 0.12,
    }
}
/// The outline of a pill, counter-clockwise, with `n` steps round each end.
fn pill(a: [f64; 2], b: [f64; 2], radius: f64, n: usize) -> Vec<[f64; 2]> {
    let along = js::atan2(b[1] - a[1], b[0] - a[0]);
    let mut out = vec![];
    for (end, start) in [(b, along - js::PI / 2.), (a, along + js::PI / 2.)] {
        for i in 0..=n {
            let (s, c) = js::sin_cos(start + js::PI * i as f64 / n as f64);
            out.push([end[0] + c * radius, end[1] + s * radius]);
        }
    }
    out
}
fn circle(middle: [f64; 2], radius: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let (s, c) = js::sin_cos(js::PI * 2. * i as f64 / n as f64);
            [middle[0] + c * radius, middle[1] + s * radius]
        })
        .collect()
}
/// A collar round the glass, its bezel and a deep hood. The glass itself comes
/// from the caller and lies 4 mm before the dark disc.
fn lamp(f: &mut Form, l: &Lamp, z: f64, n: usize) {
    let r = l.radius + 0.018;
    let at = |k: usize, r: f64, z: f64| -> P {
        let (s, c) = js::sin_cos(js::PI * 2. * k as f64 / n as f64);
        [l.at[0] + c * r, l.at[1] + s * r, z]
    };
    let (hole, face) = (l.radius + 0.002, z + 0.025);
    for k in 0..n {
        f.quad(MATTE, BLACK, [at(k, r, z), at(k + 1, r, z), at(k + 1, r, face), at(k, r, face)]);
        f.quad(GLOSSY, BEZEL, [at(k, r, face), at(k + 1, r, face), at(k + 1, hole, face), at(k, hole, face)]);
        f.triangle(MATTE, HOLE, [[l.at[0], l.at[1], face], at(k, hole, face), at(k + 1, hole, face)]);
    }
    // Longest at the crown. The sides come down below the middle of the lamp and
    // the mouth dips a little. Length est. from one photograph.
    let n = if l.radius > 0.05 { 14 } else { 10 };
    let rim = |k: usize, inner: bool, mouth: bool| -> P {
        let t = js::PI * (-0.2 + 1.4 * k as f64 / n as f64);
        let (s, c) = js::sin_cos(t);
        let out = (if mouth { r * 1.07 } else { r + 0.002 }) - if inner { 0.003 } else { 0. };
        let long = l.radius * 2. * (0.35 + 0.65 * js::max(0., (s + 0.6) / 1.6));
        let [dip, z] = if mouth { [r * 0.1, face + long] } else { [0., face - 0.002] };
        [l.at[0] + c * out, l.at[1] + s * out - dip, z]
    };
    for k in 0..n {
        let j = k + 1;
        f.quad(MATTE, BLACK, [rim(k, false, false), rim(j, false, false), rim(j, false, true), rim(k, false, true)]);
        f.quad(MATTE, HOLE, [rim(k, true, true), rim(j, true, true), rim(j, true, false), rim(k, true, false)]);
        f.quad(MATTE, BLACK, [rim(k, false, true), rim(j, false, true), rim(j, true, true), rim(k, true, true)]);
    }
}
/// A thin plate, black in front and pale behind.
fn sheet(f: &mut Form, outline: &[[f64; 2]]) {
    f.slab(MATTE, BLACK, outline, BACK + 0.022, 0.014);
    f.slab(GLOSSY, PALE, outline, BACK + 0.008, 0.008);
}
/// On a round back one flat case for each row.
fn rows(f: &mut Form, kind: Kind, middle: f64) {
    f.block(MATTE, BLACK, [0., middle, BACK + 0.04], [0.50, 0.13, 0.04], 0.);
    f.block(MATTE, BLACK, [0., middle, BACK + 0.0395], [0.13, 0.50, 0.041], 0.);
    if kind == Kind::Repeater {
        let (s, c) = js::sin_cos(js::PI / 4.);
        f.moved(
            |[x, y, z]| [c * x - s * y, middle + s * x + c * y, z],
            |f| f.block(MATTE, BLACK, [0., 0., BACK + 0.0385], [0.50, 0.13, 0.041], 0.),
        );
    }
}
/// The shapes of both arrows, a grid of pale lines in the photograph.
fn arrows(f: &mut Form, lamps: &[Lamp], z: f64) {
    let p = ARROW * 2. / 7.;
    for l in lamps {
        let s = if l.bulb == Bulb::Row(2) { p } else { -p };
        let at = |x: f64, y: f64| -> P { [l.at[0] + s * x, l.at[1] + s * y, z] };
        f.quad(MATTE, ARROW_OUT, [at(-8., -1.5), at(4., -1.5), at(4., 1.5), at(-8., 1.5)]);
        f.triangle(MATTE, ARROW_OUT, [at(4., -3.7), at(8., 0.), at(4., 3.7)]);
    }
}
fn draw(f: &mut Form, kind: Kind, mount: Mount) {
    let shape = layout(kind, mount);
    let z = front(shape.body);
    let case = |f: &mut Form, w: f64, low: f64, high: f64, back: f64| {
        f.block(MATTE, BLACK, [0., (low + high) / 2., (back + z) / 2.], [w, high - low, z - back], 0.012);
    };
    match shape.body {
        Body::Plate { span } => {
            let ends = [[0., 0.], [0., span]];
            sheet(f, &pill(ends[0], ends[1], PILL, 12));
            case(f, 0.18, -0.09, span + 0.09, BACK + 0.02);
            // Small bright screws round the edge.
            for p in pill(ends[0], ends[1], PILL - 0.02, 5) {
                f.block(METAL, 0xb4b8b8, [p[0], p[1], BACK + 0.022], [0.01, 0.01, 0.008], 0.);
            }
            // The case shows behind the plate between two ribs.
            f.block(GLOSSY, PALE, [0., span / 2., BACK - 0.012], [0.15, span + 0.12, 0.03], 0.006);
        }
        Body::Narrow { span } => case(f, 0.18, -0.105, span + 0.105, BACK),
        Body::Round { middle } => {
            sheet(f, &circle([0., middle], ROUND, 32));
            rows(f, kind, middle);
        }
        Body::Pill { a, b, radius } => f.slab(MATTE, BLACK, &pill(a, b, radius, 10), z, z - BACK),
        Body::Shunt { top, route, boxed } => {
            let foot = if boxed { UNDER } else { 0. };
            f.block(MATTE, BLACK, [0., (foot + top) / 2., BACK + 0.03], [0.05, top - foot, 0.05], 0.);
            if route {
                f.slab(MATTE, BLACK, &pill([0., top - PAIR], [0., top], DRUM, 10), z, z - BACK);
            }
            for l in shape.lamps.iter().skip(if route { 2 } else { 0 }) {
                let [x, y] = l.at;
                f.rod(MATTE, BLACK, [x, y, BACK], [x, y, z], DRUM, 16);
            }
            // A pane between a visor and two cheeks. It is dark in every photograph.
            if boxed {
                let [w, h] = BOX;
                f.block(MATTE, BLACK, [0., UNDER, (BACK + z) / 2.], [w, h, z - BACK], 0.);
                f.block(GLOSSY, PANE, [0., UNDER, z + 0.002], [w * 0.74, h * 0.66, 0.008], 0.);
                f.block(MATTE, BLACK, [0., UNDER + h / 2. - 0.006, z + 0.03], [w, 0.012, 0.064], 0.);
                for s in [-1., 1.] {
                    f.block(MATTE, BLACK, [s * (w / 2. - 0.006), UNDER, z + 0.02], [0.012, h - 0.002, 0.044], 0.);
                }
            }
        }
        Body::Letter => {
            case(f, CASE * 2., -CASE, CASE, BACK);
            let a = LETTER;
            f.quad(MATTE, MESH, [[-a, -a, z + 0.001], [a, -a, z + 0.001], [a, a, z + 0.001], [-a, a, z + 0.001]]);
            // A frame round the lit face. It has no hood.
            let mid = (LETTER + CASE) / 2.;
            for s in [-1., 1.] {
                f.block(GLOSSY, BEZEL, [s * mid, 0., z + 0.006], [CASE - LETTER - 0.02, CASE * 2. - 0.02, 0.016], 0.004);
                f.block(GLOSSY, BEZEL, [0., s * mid, z + 0.006], [LETTER * 2., CASE - LETTER - 0.02, 0.016], 0.004);
            }
            return;
        }
        Body::Arrows { middle } => {
            let [a, h] = PANEL;
            case(f, a * 2., middle - h / 2., middle + h / 2., BACK);
            arrows(f, &shape.lamps, z + 0.002);
            // Over the box and down both sides, open below.
            f.block(MATTE, BLACK, [0., middle + h / 2. - 0.007, z + HOOD / 2.], [a * 2., 0.014, HOOD], 0.003);
            for s in [-1., 1.] {
                f.block(MATTE, BLACK, [s * (a - 0.007), middle, z + HOOD / 2.], [0.014, h - 0.002, HOOD], 0.003);
            }
            return;
        }
    }
    for l in &shape.lamps {
        lamp(f, l, z, if l.radius > 0.05 { 18 } else { 12 });
    }
}
/// The head from a distance: the same outline and colours without screws, bevels
/// and collars. `cap` is that of the post, its height over the lowest lamp and the
/// radius of the post.
fn draw_plain(f: &mut Form, kind: Kind, mount: Mount, cap: Option<[f64; 2]>) {
    let shape = layout(kind, mount);
    let z = front(shape.body);
    let case = |f: &mut Form, w: f64, low: f64, high: f64, back: f64| {
        f.block(MATTE, BLACK, [0., (low + high) / 2., (back + z) / 2.], [w, high - low, z - back], 0.);
    };
    // One sheet, black but for its pale back.
    let sheet = |f: &mut Form, outline: &[[f64; 2]]| {
        let ring = |z: f64| outline.iter().map(|&[x, y]| [x, y, z]).collect::<Vec<P>>();
        let back = ring(BACK);
        for i in 1..back.len() - 1 {
            f.triangle(GLOSSY, PALE, [back[0], back[i + 1], back[i]]);
        }
        f.loft(MATTE, BLACK, &[back, ring(BACK + 0.022)], [false, true]);
    };
    // Square to the line and facing the driver.
    let pane = |f: &mut Form, finish: Mat, tint: u32, [x, y]: [f64; 2], [w, h]: [f64; 2], z: f64| {
        let (a, b) = (w / 2., h / 2.);
        f.quad(finish, tint, [[x - a, y - b, z], [x + a, y - b, z], [x + a, y + b, z], [x - a, y + b, z]]);
    };
    match shape.body {
        Body::Plate { span } => {
            sheet(f, &pill([0., 0.], [0., span], PILL, 4));
            case(f, 0.18, -0.09, span + 0.09, BACK + 0.02);
            f.block(GLOSSY, PALE, [0., span / 2., BACK - 0.012], [0.15, span + 0.12, 0.03], 0.);
        }
        Body::Narrow { span } => case(f, 0.18, -0.105, span + 0.105, BACK),
        Body::Round { middle } => {
            sheet(f, &circle([0., middle], ROUND, 12));
            rows(f, kind, middle);
        }
        Body::Pill { a, b, radius } => f.slab(MATTE, BLACK, &pill(a, b, radius, 3), z, z - BACK),
        Body::Shunt { top, route, boxed } => {
            let foot = if boxed { UNDER } else { 0. };
            f.block(MATTE, BLACK, [0., (foot + top) / 2., BACK + 0.03], [0.05, top - foot, 0.05], 0.);
            if route {
                f.slab(MATTE, BLACK, &pill([0., top - PAIR], [0., top], DRUM, 4), z, z - BACK);
            }
            for l in shape.lamps.iter().skip(if route { 2 } else { 0 }) {
                let [x, y] = l.at;
                f.rod(MATTE, BLACK, [x, y, BACK], [x, y, z], DRUM, 8);
            }
            if boxed {
                let [w, h] = BOX;
                f.block(MATTE, BLACK, [0., UNDER, (BACK + z) / 2.], [w, h, z - BACK], 0.);
                pane(f, GLOSSY, PANE, [0., UNDER], [w * 0.74, h * 0.66], z + 0.006);
                // The visor, seen from above and from below.
                let (a, y, far) = (w / 2., UNDER + h / 2., z + 0.062);
                f.quad(MATTE, BLACK, [[-a, y, far], [a, y, far], [a, y, z], [-a, y, z]]);
                f.quad(MATTE, BLACK, [[-a, y, z], [a, y, z], [a, y, far], [-a, y, far]]);
            }
        }
        Body::Letter => {
            // Its front lies further back than in `draw`, or the lit figure would flicker.
            f.block(MATTE, BLACK, [0., 0., (BACK + z - 0.04) / 2.], [CASE * 2., CASE * 2., z - 0.04 - BACK], 0.);
            pane(f, MATTE, MESH, [0., 0.], [LETTER * 2., LETTER * 2.], z - 0.02);
            let (mid, wide) = ((LETTER + CASE) / 2., CASE - LETTER - 0.02);
            for s in [-1., 1.] {
                pane(f, GLOSSY, BEZEL, [s * mid, 0.], [wide, CASE * 2. - 0.02], z + 0.014);
                pane(f, GLOSSY, BEZEL, [0., s * mid], [LETTER * 2., wide], z + 0.014);
            }
        }
        Body::Arrows { middle } => {
            // Further back than in `draw` for the same reason. Of the hood the top from both
            // sides and the outside of the cheeks.
            let ([a, h], back, far) = (PANEL, z - 0.03, z + HOOD);
            let (low, y) = (middle - h / 2., middle + h / 2.);
            f.block(MATTE, BLACK, [0., middle, (BACK + back) / 2.], [a * 2., h, back - BACK], 0.);
            arrows(f, &shape.lamps, z - 0.015);
            f.quad(MATTE, BLACK, [[-a, y, far], [a, y, far], [a, y, back], [-a, y, back]]);
            f.quad(MATTE, BLACK, [[-a, y, back], [a, y, back], [a, y, far], [-a, y, far]]);
            f.quad(MATTE, BLACK, [[a, low, far], [a, low, back], [a, y, back], [a, y, far]]);
            f.quad(MATTE, BLACK, [[-a, low, back], [-a, low, far], [-a, y, far], [-a, y, back]]);
        }
    }
    if !matches!(shape.body, Body::Letter | Body::Arrows { .. }) {
        for l in &shape.lamps {
            hood(f, l, z);
        }
    }
    if let Some([foot, r]) = cap {
        f.turned(MATTE, super::mount::TIP, [0., foot, 0.], &super::mount::CONE.map(|(w, y)| (w * r, y * r)), 4);
    }
}
/// The outside of the hood of `lamp`, which does not show its inside from afar. The
/// glass of the caller lies free in it, 29 mm before the case.
fn hood(f: &mut Form, l: &Lamp, z: f64) {
    const N: usize = 4;
    let r = l.radius + 0.018;
    let rim = |k: usize, mouth: bool| -> P {
        let (s, c) = js::sin_cos(js::PI * (-0.2 + 1.4 * k as f64 / N as f64));
        if !mouth {
            return [l.at[0] + c * r, l.at[1] + s * r, z];
        }
        let long = l.radius * 2. * (0.35 + 0.65 * js::max(0., (s + 0.6) / 1.6));
        [l.at[0] + c * r * 1.07, l.at[1] + s * r * 1.07 - r * 0.1, z + 0.025 + long]
    };
    for k in 0..N {
        f.quad(MATTE, BLACK, [rim(k, false), rim(k + 1, false), rim(k + 1, true), rim(k, true)]);
    }
}
/// `mesh` for the eye beyond `NEAR`, with the cap of its post.
pub fn plain(kind: Kind, mount: Mount, cap: Option<[f64; 2]>) -> Arc<Made> {
    type Key = (Kind, bool, Option<[u64; 2]>);
    static CACHE: LazyLock<Mutex<HashMap<Key, Arc<Made>>>> = LazyLock::new(Default::default);
    let kind = if let Kind::Shunt { route, low } = kind { Kind::Shunt { low: low && route, route } } else { kind };
    let ground = mount == Mount::Ground;
    // To the millimetre, as the height comes from a difference.
    let cap = cap.map(|c| c.map(|v| js::round(v * 1000.) / 1000.));
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, ground, cap.map(|c| c.map(f64::to_bits))))
        .or_insert_with(|| {
            let mut f = Form::default();
            draw_plain(&mut f, kind, if ground { Mount::Ground } else { Mount::Post }, cap);
            Arc::new(f.done())
        })
        .clone()
}
/// Its origin is the axis of the post at the height of the lowest lamp.
pub fn mesh(kind: Kind, mount: Mount) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Kind, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    // `low` changes the mount, and the head only of three lamps.
    let kind = if let Kind::Shunt { route, low } = kind { Kind::Shunt { low: low && route, route } } else { kind };
    let ground = mount == Mount::Ground;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, ground))
        .or_insert_with(|| {
            let mut f = Form::default();
            draw(&mut f, kind, if ground { Mount::Ground } else { Mount::Post });
            Arc::new(f.done())
        })
        .clone()
}
