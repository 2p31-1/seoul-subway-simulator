//! Frames of Korean shop signs and the closed shutter, without lettering:
//! every call returns the places where the caller draws a (made-up) name.
//! Metres; p is on the wall face, +Z points to the street. p.y is the lower
//! edge of the sign, or the pavement for the shutter. Sizes marked "est." are
//! estimates by eye.
//!
//! Limits of the Seoul ordinance for shops: panel signs 80 cm high, letters
//! 45 cm, both 30 cm out from the wall and 80 % of the shop's width (10 m).
//! Projecting signs: 30 cm from the wall, outer end within 1 m, 30 cm thick,
//! 3.5 m high, lower edge 3 m over a pavement (4 m without one).
//! https://www.easylaw.go.kr/CSA/template/hwp/ordin/1152/1-2-1-2/parsed/content.view.html
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::platform_korail::TextFace;
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Frontage {
    /// Flat panel in an aluminium frame lit by arm lamps, 0.12 m deep est.
    Plate,
    /// Light box with a flexible face in a rounded case, 0.25 m deep est.
    LightBox,
    /// Metal raceway that carries single channel letters 0.08 m deep est.
    Channel,
    /// Double-faced box on two arms, across the wall.
    Projecting,
    /// Round projecting sign of a cafe on one arm.
    Disc,
    /// Sloping fabric over a folding-arm frame with a scalloped valance.
    Awning,
    /// Closed rolling shutter of galvanised slats with its box and rails.
    Shutter,
}
use Frontage::*;

impl Frontage {
    pub const ALL: [Self; 7] = [Plate, LightBox, Channel, Projecting, Disc, Awning, Shutter];
    /// Usual width along the wall and height, est. For the two projecting
    /// kinds the width is that of the face, away from the wall.
    pub fn usual(self) -> [f64; 2] {
        match self {
            Plate => [3.6, 0.80],
            LightBox => [4.2, 0.80],
            Channel => [3.2, 0.45],
            Projecting => [0.70, 0.90],
            Disc => [0.55, 0.55],
            Awning => [3.4, 0.75],
            Shutter => [2.8, 2.6],
        }
    }
}

/// Gap between the wall and a projecting face.
const ARM: f64 = 0.18;
/// The fabric reaches this far over the pavement, est.
const REACH: f64 = 1.10;
const VALANCE: f64 = 0.20;

/// `size` is rounded to 5 cm, so that similar shops share their meshes.
/// `paint` colours the panel, the case, the fabric or the slats. The lamps of
/// an `open` shop burn with the street lamps, those of a closed one are dark.
#[expect(clippy::too_many_arguments)]
pub fn model(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Frontage, size: [f64; 2], paint: u32, open: bool) -> Vec<TextFace> {
    let steps = size.map(|v| js::max(4., js::round(v / 0.05)) as u32);
    let [w, h] = steps.map(|v| v as f64 * 0.05);
    let [body, fittings] = &*meshes(kind, lod, steps);
    body.scaled(b, p, yaw, v3(1., 1., 1.), paint);
    if kind == Plate && open {
        fittings.lit(b, p, yaw, GLASS);
    } else {
        fittings.put(b, p, yaw);
    }
    let f = Frame::new(b, p, yaw);
    let front = |y, z, width, height| vec![TextFace { center: f.at(0., y, z), yaw, width, height }];
    // Both sides of a sign across the wall, readable from left and right.
    let sides = |x: f64, z, width, height| {
        [1., -1.]
            .map(|s| TextFace { center: f.at(s * x, h / 2., z), yaw: yaw + s * js::PI / 2., width, height })
            .to_vec()
    };
    match kind {
        Plate => front(h / 2., 0.123, w - 0.14, h - 0.14),
        LightBox => front(h / 2., 0.253, w - 0.16, h - 0.16),
        // The letters stand on this plane; the caller may repeat them behind
        // it down to 0.06 to give them sides.
        Channel => front(h / 2., 0.14, w - 0.04, h - 0.02),
        Projecting => sides(0.093, ARM + w / 2., w - 0.08, h - 0.08),
        Disc => sides(0.053, ARM + w / 2., w * 0.68, w * 0.68),
        Awning => front(VALANCE / 2. + 0.01, REACH + 0.006, w - 0.2, VALANCE * 0.6),
        Shutter => front(h * 0.55, 0.075, w * 0.6, h * 0.25),
    }
}

type Pair = Arc<[Made; 2]>;
pub(super) fn meshes(kind: Frontage, lod: Lod, steps: [u32; 2]) -> Pair {
    type Key = (Frontage, bool, [u32; 2]);
    static CACHE: LazyLock<Mutex<HashMap<Key, Pair>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let [w, h] = steps.map(|v| v as f64 * 0.05);
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near, steps))
        .or_insert_with(|| {
            let (mut body, mut rest) = (Form::default(), Form::default());
            match kind {
                Plate => plate(&mut body, &mut rest, near, w, h),
                LightBox => light_box(&mut body, &mut rest, near, w, h),
                Channel => channel(&mut body, &mut rest, near, w, h),
                Projecting => projecting(&mut body, &mut rest, near, w, h),
                Disc => disc(&mut body, &mut rest, near, w),
                Awning => awning(&mut body, &mut rest, near, w, h),
                Shutter => shutter(&mut body, &mut rest, near, w, h),
            }
            Arc::new([body.done(), rest.done()])
        })
        .clone()
}

const WHITE: u32 = 0xffffff;
const ALUMINIUM: u32 = 0xb9bdbd;
const DARK: u32 = 0x2b2e30;
const GLASS: u32 = 0xf4f1e4;

/// Evenly spread positions, `gap` apart at most, inside a width.
fn spread(w: f64, gap: f64, inset: f64) -> impl Iterator<Item = f64> {
    let span = w - 2. * inset;
    let n = js::max(1., js::ceil(span / gap)) as usize;
    (0..=n).map(move |i| span * (i as f64 / n as f64 - 0.5))
}
/// Four bars around a face in the XY plane, their front at `z`.
fn surround(f: &mut Form, w: f64, h: f64, bar: f64, z: f64, depth: f64) {
    for s in [-1., 1.] {
        f.block(METAL, ALUMINIUM, [s * (w - bar) / 2., h / 2., z - depth / 2.], [bar, h, depth], 0.006);
        f.block(METAL, ALUMINIUM, [0., h / 2. + s * (h - bar) / 2., z - depth / 2.], [w - 2. * bar, bar, depth], 0.006);
    }
}

fn plate(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    body.block(GLOSSY, WHITE, [0., h / 2., 0.075], [w - 0.04, h - 0.04, 0.09], 0.);
    surround(f, w, h, 0.04, 0.13, 0.11);
    // Lamps on bent arms wash the panel from above.
    for x in spread(w, 1.1, 0.45) {
        let sides = if near { 8 } else { 4 };
        let arm = [[x, h - 0.02, 0.05], [x, h + 0.16, 0.10], [x, h + 0.24, 0.26], [x, h + 0.22, 0.46]];
        f.tube(METAL, DARK, &arm, [0.011; 2], sides);
        f.moved(
            |[a, y, z]| {
                // Tilt the head back toward the panel.
                let (s, c) = js::sin_cos(0.6);
                [a, h + 0.20 + c * y - s * z, 0.47 + s * y + c * z]
            },
            |f| {
                f.block(METAL, DARK, [x, 0., 0.], [0.17, 0.045, 0.11], 0.01);
                f.block(LENS, GLASS, [x, -0.024, 0.], [0.14, 0.006, 0.08], 0.);
            },
        );
    }
}

fn light_box(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    body.block(MATTE, WHITE, [0., h / 2., 0.14], [w - 0.09, h - 0.09, 0.22], 0.);
    surround(f, w, h, 0.05, 0.26, 0.22);
    if near {
        // Hinge covers, drain holes and the feed from the wall.
        for x in spread(w, 1.2, 0.3) {
            f.block(METAL, 0x8f9494, [x, h + 0.006, 0.20], [0.09, 0.014, 0.05], 0.004);
        }
        f.tube(MATTE, DARK, &[[w / 2. - 0.2, 0.02, 0.10], [w / 2. - 0.2, -0.07, 0.07], [w / 2. - 0.12, -0.10, 0.015]], [0.008; 2], 6);
    }
    for x in spread(w, 1.6, 0.25) {
        f.block(METAL, 0x8f9494, [x, h / 2., 0.02], [0.04, h * 0.9, 0.04], 0.);
    }
}

fn channel(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    // One rail behind the letters, on brackets.
    body.block(METAL, WHITE, [0., h / 2., 0.045], [w, js::min(0.14, h * 0.35), 0.05], 0.006);
    if near {
        for x in spread(w, 0.9, 0.12) {
            f.block(METAL, 0x7f8485, [x, h / 2., 0.012], [0.05, js::min(0.2, h * 0.5), 0.022], 0.003);
        }
        f.tube(MATTE, DARK, &[[w / 2. - 0.05, h / 2., 0.03], [w / 2. + 0.05, h / 2. - 0.03, 0.03], [w / 2. + 0.07, h / 2. - 0.16, 0.012]], [0.007; 2], 6);
    }
}

fn projecting(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    let z = ARM + w / 2.;
    body.block(MATTE, WHITE, [0., h / 2., z], [0.18, h - 0.05, w - 0.05], 0.);
    // The case stands 3 mm proud of the two faces.
    for s in [-1., 1.] {
        f.block(METAL, ALUMINIUM, [0., h / 2. + s * (h / 2. - 0.0175), z], [0.186, 0.035, w], 0.005);
        f.block(METAL, ALUMINIUM, [0., h / 2., z + s * (w / 2. - 0.0175)], [0.186, h - 0.07, 0.035], 0.005);
    }
    for y in [h * 0.18, h * 0.82] {
        f.block(METAL, 0x7f8485, [0., y, ARM / 2.], [0.04, 0.04, ARM], 0.);
        f.block(METAL, 0x7f8485, [0., y, 0.005], [0.12, 0.12, 0.01], 0.);
        if near {
            for (x, d) in [(-0.04, -0.04), (0.04, -0.04), (-0.04, 0.04), (0.04, 0.04)] {
                f.rod(METAL, 0x9a9e9e, [x, y + d, 0.01], [x, y + d, 0.02], 0.007, 6);
            }
        }
    }
    if near {
        f.tube(MATTE, DARK, &[[0.03, h * 0.82, ARM], [0.03, h * 0.74, 0.10], [0.03, h * 0.70, 0.01]], [0.007; 2], 6);
    }
}

fn disc(body: &mut Form, f: &mut Form, near: bool, w: f64) {
    let (y, z, r) = (w / 2., ARM + w / 2., w / 2.);
    let sides = if near { 40 } else { 20 };
    body.rod(MATTE, WHITE, [-0.05, y, z], [0.05, y, z], r - 0.012, sides);
    // A rim made of short bars.
    let at = |i: usize, r: f64| {
        let (s, c) = js::sin_cos(i as f64 / sides as f64 * js::PI * 2.);
        [y + s * r, z + c * r]
    };
    for i in 0..sides {
        let [a, b] = [at(i, r), at(i + 1, r)];
        let [c, d] = [at(i, r - 0.014), at(i + 1, r - 0.014)];
        let on = |s: f64, q: [f64; 2]| [s * 0.056, q[0], q[1]];
        f.quad(METAL, DARK, [on(1., a), on(-1., a), on(-1., b), on(1., b)]);
        f.quad(METAL, DARK, [on(1., a), on(1., b), on(1., d), on(1., c)]);
        f.quad(METAL, DARK, [on(-1., b), on(-1., a), on(-1., c), on(-1., d)]);
    }
    f.rod(METAL, DARK, [0., w + 0.03, 0.], [0., w + 0.03, z + r * 0.5], 0.012, if near { 10 } else { 5 });
    for q in [-0.45, 0.45] {
        f.rod(METAL, DARK, [0., w * 0.93, z + q * r], [0., w + 0.03, z + q * r], 0.005, 5);
    }
    f.block(METAL, DARK, [0., w + 0.03, 0.005], [0.07, 0.14, 0.01], 0.);
}

fn awning(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    // p.y is the lower edge of the valance; the roll is at the wall.
    let top = VALANCE + h;
    let strips = if near { js::max(4., js::round(w / 0.22)) as usize } else { 1 };
    let runs = if near { 5 } else { 1 };
    // The cloth hangs a little between the bars.
    let cloth = |x: f64, t: f64, under: f64| {
        let sag = 0.035 * (1. - js::pow(2. * t - 1., 2.)) * (1. - 0.4 * js::pow(2. * x / w, 2.));
        [x, top + (VALANCE - top) * t - sag - under, 0.10 + (REACH - 0.10) * t]
    };
    for i in 0..strips {
        let [a, b] = [i, i + 1].map(|i| w * (i as f64 / strips as f64 - 0.5));
        for k in 0..runs {
            let [s, t] = [k, k + 1].map(|k| k as f64 / runs as f64);
            body.quad(MATTE, WHITE, [cloth(a, s, 0.), cloth(a, t, 0.), cloth(b, t, 0.), cloth(b, s, 0.)]);
            body.quad(MATTE, 0xc8c8c8, [cloth(b, s, 0.004), cloth(b, t, 0.004), cloth(a, t, 0.004), cloth(a, s, 0.004)]);
        }
        // Valance with rounded scallops, seen from both sides.
        let mut edge = vec![[a, VALANCE], [a, 0.045]];
        if near {
            for q in 1..6 {
                let u = q as f64 / 6.;
                edge.push([a + (b - a) * u, 0.045 * (1. - js::sin(js::PI * u))]);
            }
        }
        edge.extend([[b, 0.045], [b, VALANCE]]);
        body.slab(MATTE, 0xf2f2f2, &edge, REACH + 0.004, 0.004);
    }
    f.block(METAL, ALUMINIUM, [0., top + 0.01, 0.07], [w + 0.06, 0.13, 0.13], 0.03);
    f.block(METAL, ALUMINIUM, [0., VALANCE + 0.004, REACH - 0.02], [w, 0.035, 0.035], 0.005);
    // Folding arms, elbow outwards.
    let sides = if near { 8 } else { 4 };
    for s in [-1., 1.] {
        let x = s * (w / 2. - 0.25);
        let path = [[x, top - 0.10, 0.08], [x - s * 0.34, (top + VALANCE) / 2. - 0.12, 0.58], [x, VALANCE - 0.01, REACH - 0.03]];
        f.rod(METAL, 0xd5d8d8, path[0], path[1], 0.02, sides);
        f.rod(METAL, 0xd5d8d8, path[1], path[2], 0.016, sides);
        f.block(METAL, 0x8f9494, [x, top - 0.08, 0.03], [0.08, 0.14, 0.06], 0.);
    }
}

fn shutter(body: &mut Form, f: &mut Form, near: bool, w: f64, h: f64) {
    let hood = 0.32;
    let clear = h - hood;
    // Slats 75 mm high, each a shallow curve; a flat sheet far away.
    if near {
        let n = js::round((clear - 0.07) / 0.075) as usize;
        let pitch = (clear - 0.07) / n as f64;
        let mut line = vec![];
        for i in 0..n {
            for (t, z) in [(0., 0.034), (0.12, 0.046), (0.5, 0.054), (0.88, 0.046)] {
                line.push([0.07 + (i as f64 + t) * pitch, z]);
            }
        }
        line.push([clear, 0.034]);
        for q in line.windows(2) {
            let x = w / 2. - 0.05;
            let [a, b] = [q[0], q[1]];
            body.quad(METAL, WHITE, [[-x, a[0], a[1]], [x, a[0], a[1]], [x, b[0], b[1]], [-x, b[0], b[1]]]);
        }
    } else {
        body.block(METAL, 0xededed, [0., clear / 2., 0.025], [w - 0.1, clear, 0.04], 0.);
    }
    body.block(METAL, WHITE, [0., h - hood / 2., 0.15], [w, hood, 0.30], 0.012);
    for s in [-1., 1.] {
        f.block(METAL, ALUMINIUM, [s * (w / 2. - 0.035), clear / 2., 0.045], [0.07, clear, 0.09], 0.004);
    }
    f.block(METAL, 0x9da2a2, [0., 0.035, 0.045], [w - 0.14, 0.07, 0.05], 0.006);
    if near {
        f.block(METAL, 0x5b6062, [0., 0.045, 0.074], [0.13, 0.05, 0.01], 0.004);
        f.rod(METAL, 0xc9b26a, [0., 0.045, 0.078], [0., 0.045, 0.086], 0.012, 10);
        // Key switch in its own box beside the rail.
        let at = |z| -> P { [w / 2. + 0.12, 1.25, z] };
        f.block(METAL, ALUMINIUM, at(0.02), [0.09, 0.14, 0.04], 0.006);
        f.rod(METAL, 0x6a6f70, at(0.04), at(0.046), 0.012, 10);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::{LED, street_materials};

    fn extent(kind: Frontage, lod: Lod) -> ([P; 2], usize) {
        let steps = kind.usual().map(|v| js::round(v / 0.05) as u32);
        let parts = meshes(kind, lod, steps);
        let mut out = [[f64::MAX; 3], [f64::MIN; 3]];
        for [low, high] in parts.iter().map(Made::bounds) {
            for i in 0..3 {
                out[0][i] = out[0][i].min(low[i]);
                out[1][i] = out[1][i].max(high[i]);
            }
        }
        (out, parts.iter().map(Made::triangles).sum())
    }
    #[test]
    fn frames_keep_to_the_wall_and_their_cost() {
        for (kind, near, far) in [
            (Plate, 1400, 700),
            (LightBox, 900, 400),
            (Channel, 500, 60),
            (Projecting, 900, 330),
            (Disc, 700, 350),
            (Awning, 1500, 400),
            (Shutter, 1100, 330),
        ] {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let (size, triangles) = extent(kind, lod);
                println!("{kind:?} {lod:?} {size:.3?} {triangles}");
                assert!(triangles <= most, "{kind:?} {lod:?} {triangles}");
                // Nothing sinks deep into the wall.
                assert!(size[0][2] > -0.02, "{kind:?} {size:?}");
            }
        }
    }
    /// Lamps on arms are lighting, not part of the sign.
    #[test]
    fn signs_obey_the_ordinance() {
        for (kind, tall, out) in [(Plate, 0.8, 1.), (LightBox, 0.8, 0.3), (Channel, 0.45, 0.3), (Projecting, 3.5, 1.), (Disc, 3.5, 1.)] {
            assert!(kind.usual()[1] <= tall, "{kind:?}");
            let ([_, high], _) = extent(kind, Lod::Near);
            assert!(high[2] <= out, "{kind:?} {high:?}");
        }
        assert!(ARM <= 0.30);
    }
    #[test]
    fn faces_lie_just_in_front_of_the_body() {
        let b = batch();
        for kind in Frontage::ALL {
            let faces = model(&b, v3(0., 0., 0.), 0., Lod::Near, kind, kind.usual(), 0x336699, true);
            let ([low, high], _) = extent(kind, Lod::Near);
            assert_eq!(faces.len(), if matches!(kind, Projecting | Disc) { 2 } else { 1 });
            for face in faces {
                let c = face.center;
                assert!((low[1]..=high[1]).contains(&c.y), "{kind:?}");
                assert!(face.width > 0. && face.height > 0.);
            }
        }
    }
    /// Sillim 07E01407Db10000, at night: lit lamps over the sign of an open shop.
    #[test]
    fn the_lamps_over_a_sign_burn_while_the_shop_is_open() {
        let f = batch();
        street_materials(&f.kit);
        let drawn = |open: bool| {
            let b = Batch::new(&f.course, &f.kit, "frames");
            model(&b, v3(0., 3., 0.), 0., Lod::Near, Plate, Plate.usual(), 0x336699, open);
            let glass = [LENS, LED].map(|key| b.uses(key));
            (glass, b.finish().draws.len())
        };
        let (open, closed) = (drawn(true), drawn(false));
        assert_eq!([open.0, closed.0], [[false, true], [true, false]]);
        assert_eq!(open.1, closed.1);
    }
    #[test]
    fn similar_widths_share_a_mesh() {
        let fixture = batch();
        let b = Batch::new(&fixture.course, &fixture.kit, "frames");
        for (x, w) in [(0., 3.61), (5., 3.59)] {
            model(&b, v3(x, 3., 0.), 0., Lod::Near, Plate, [w, 0.8], 0x336699, true);
        }
        assert!(b.finish().draws.iter().all(|d| d.instances.len() == 2));
    }
}
