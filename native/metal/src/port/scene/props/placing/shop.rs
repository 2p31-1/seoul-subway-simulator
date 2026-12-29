//! Sign frames, awnings and shutters on the shops with a name. The host
//! (`Shopfronts::shop`) keeps the glazing and the lettering sheet.
//! How often each frame is used is an estimate, not a survey.
use super::super::platform_korail::TextFace;
use super::super::shop_frames_kr::{Frontage, model};
use super::super::{Frame, Mat};
use super::*;
use crate::model::Range;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::shop_hours::{Trade, after_hours};
use crate::scene::shop_map::ShopKind;
use crate::scene::shopfronts::{Front, palette};
use std::cell::RefCell;

/// What the host knows about the wall. `high` counts on the ground floor only.
pub(crate) struct Wall<'a> {
    pub high: f64,
    pub ceiling: f64,
    /// `ceiling` before a tall ground floor was cut to 4.1 m.
    pub raw: f64,
    pub pitch: f64,
    /// The pavement is free to 1.52 m from the wall.
    pub wide: bool,
    /// Panel, accent and window frame.
    pub tones: [u32; 3],
    pub mode: LightMode,
    /// None when the light was chosen without a time.
    pub trade: Option<Trade>,
    pub land: &'a dyn Land,
}
pub(crate) struct Dressed {
    /// Height of the sign. The glazing ends below it.
    pub h: f64,
    pub awning: bool,
    pub closed: bool,
    /// 영업시간이 있을 때 닫힌 가게의 간판은 저녁부터 꺼진다.
    pub dark: bool,
}
/// `panel` of the host: u, v, y, width, height, cell of the sheet, turn.
type Letter<'a> = &'a mut dyn FnMut(f64, f64, f64, f64, f64, [f64; 4], f64);

/// Cladding behind the signs. They hang on its face.
const BACKING: f64 = 0.04;
/// The city asks for 3 m under a projecting sign.
const UNDER: f64 = 3.02;
/// Under the valance of an awning, est.
const HEAD: f64 = 2.05;
/// The roll of an awning hangs in front of the glass, which stands at 0.28.
const ROLL: f64 = 0.36;
/// Keeps the letters off the body of the sign, still behind its rim.
const PROUD: f64 = 0.004;

/// Down to the 5 cm in which the frames share their meshes.
fn step(v: f64) -> f64 {
    js::floor(v / 0.05 + 1e-6) * 0.05
}
/// 0..100, apart from the remainders the host takes from the same seed.
fn roll(s: &Front, salt: u32) -> u32 {
    let n = (s.seed as u32 ^ salt.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x7feb_352d);
    (n ^ (n >> 16)).wrapping_mul(0x2c1b_3c6d) % 9973 % 100
}
fn plates(k: ShopKind) -> u32 {
    match k {
        ShopKind::Restaurant | ShopKind::Bar | ShopKind::Fashion | ShopKind::Beauty => 40,
        _ => 15,
    }
}
fn discs(k: ShopKind) -> u32 {
    match k {
        ShopKind::Restaurant => 25,
        ShopKind::Pharmacy | ShopKind::Clinic => 35,
        _ => 0,
    }
}
fn awnings(k: ShopKind) -> u32 {
    match k {
        ShopKind::Market => 60,
        ShopKind::Fastfood | ShopKind::Bakery => 35,
        ShopKind::Restaurant => 25,
        _ => 10,
    }
}
/// Without a time of day. With one, `after_hours` knows, and the few closed by
/// day have their day off.
/// Night does not tell the evening from the small hours, so it stays low.
fn shut(k: ShopKind, mode: LightMode) -> u32 {
    match (mode, k) {
        (_, ShopKind::Bar) => 0,
        (LightMode::Day, _) => 3,
        (LightMode::Dusk, _) => 5,
        (_, ShopKind::Bank) => 60,
        (_, ShopKind::Estate) => 40,
        (_, ShopKind::Laundry | ShopKind::Pharmacy | ShopKind::Clinic) => 20,
        _ => 10,
    }
}

/// Whether neither a house nor a way into a station stands before a shop, as
/// far out as an awning reaches. `at` takes metres along the wall and from it.
pub(crate) fn open_front(land: &dyn Land, width: f64, at: &dyn Fn(f64, f64) -> [f64; 2]) -> bool {
    let [x, z] = at(0., 0.);
    !covered(v3(x, 0., z))
        || [-0.5, 0., 0.5].iter().all(|u| {
            [0.6, ROLL + 1.1].iter().all(|v| {
                let [x, z] = at(u * width, *v);
                !at_entrance(x, z, 0.) && land.roof_at(x, z) == f64::NEG_INFINITY
            })
        })
}

/// Dresses one shop. None leaves it to the host as it was.
pub(crate) fn front(b: &Batch, s: &Front, wall: &Wall<'_>, blades: &mut Vec<(Vector3, f64)>, letter: Letter<'_>) -> Option<Dressed> {
    let foot = v3(s.x, wall.ceiling, s.z);
    if !covered(foot) {
        return None;
    }
    let (yaw, w, ground) = (-s.angle, s.width, s.floor == 1.);
    let [tone, accent, trim] = wall.tones;
    let wide = wall.wide;
    let f = Frame::new(b, v3(s.x, 0., s.z), yaw);
    let closed = ground
        && match wall.trade {
            Some(now) => roll(s, 1) < shut(s.kind, LightMode::Day) || after_hours(s.kind, s.seed, now),
            None => roll(s, 1) < shut(s.kind, wall.mode),
        };
    // 낮의 간판은 스스로 빛나는 것이 거의 없어 나누지 않는다.
    let dark = closed && wall.trade.is_some() && wall.mode != LightMode::Day;

    // The sign over the window.
    let clear = wall.ceiling - wall.high;
    let wants = ground && wide && !closed && roll(s, 2) < awnings(s.kind);
    let cloth = |h: f64| step(js::min(0.75, clear - h - 0.082 - 0.275 - HEAD));
    let awning = wants && cloth(0.6) >= 0.25;
    let h = if ground {
        step(js::min(if awning { 0.6 } else { 0.8 }, clear * 0.25))
    } else {
        step(js::min(0.8, wall.pitch * 0.31))
    };
    let main = if ground && wide && roll(s, 3) < plates(s.kind) { Frontage::Plate } else { Frontage::LightBox };
    // No wider than the letters bear, 80 % of the shop and 10 m.
    let long = step(js::min(js::min(w * 0.8, 10.), (h - 0.16) * 8.2 + 0.16));
    let head = wall.ceiling - h;
    f.block(0., head + h / 2., BACKING / 2., w, h, BACKING, trim);
    // Seen beyond 80 m. Wholly inside the frame before that.
    let core = if main == Frontage::Plate { 0.10 } else { 0.20 };
    f.block(0., head + h / 2., BACKING + core / 2., long - 0.14, h - 0.14, core, tone);

    // Everything that has two levels of detail, in one cluster.
    let mut parts = vec![(main, f.at(0., head, BACKING), [long, h], tone)];
    if let Some((kind, p, size)) = blade(b, s, wall, &f, head, blades) {
        parts.push((kind, p, size, if kind == Frontage::Disc { accent } else { tone }));
    }
    if awning {
        let drop = cloth(h);
        let long = step(js::min(w - 0.2, 6.));
        let y = head - 0.082 - 0.275 - drop;
        let paint = if roll(s, 4) < 35 { accent } else { tone };
        parts.push((Frontage::Awning, f.at(0., y, ROLL), [long, drop], paint));
        beyond(b, f.at(0., y, ROLL), |b| {
            let f = Frame::new(b, v3(s.x, 0., s.z), yaw);
            let edge = |x: f64, y: f64, z: f64| f.at(x * long / 2., y, ROLL + z);
            let top = y + 0.2 + drop;
            b.quad(Mat::BASE, edge(-1., y + 0.2, 1.1), edge(1., y + 0.2, 1.1), edge(1., top, 0.1), edge(-1., top, 0.1), paint, 1.);
            f.block(0., y + 0.12, ROLL + 1.1, long, 0.16, 0.01, paint);
        });
    }
    if closed {
        let tall = head - 0.072 - wall.high;
        let slats = [0xb9bdbb, 0x9da5a6, 0xc6c2b4, 0x7f8f8c][roll(s, 5) as usize % 4];
        // One curtain is 3.6 m wide at most, est. The switch box beside it
        // reaches 0.165 m further.
        let span = w - 0.34;
        let n = js::ceil(span / 3.6);
        for i in 0..n as usize {
            let x = span * ((i as f64 + 0.5) / n - 0.5);
            parts.push((Frontage::Shutter, f.at(x, wall.high, BACKING), [step(span / n), step(tall)], slats));
        }
        f.block(0., wall.high + tall / 2., 0.03, w, tall, 0.06, slats);
    }
    let faces = RefCell::new(vec![]);
    add_detail(b, foot, "Shop frames", |b, lod| {
        // Both levels have the same faces.
        *faces.borrow_mut() = parts
            .iter()
            .map(|(kind, p, size, paint)| {
                let list = model(b, *p, yaw, lod, *kind, *size, *paint, !closed);
                if lod == Lod::Near && *kind == Frontage::Plate {
                    list.iter().for_each(|face| channel::raise(b, s, face, palette(s)[1], wall.mode, dark));
                }
                (*kind, list)
            })
            .collect();
    });
    for (kind, list) in faces.into_inner() {
        let Some(cell) = cell(s, kind) else { continue };
        for face in list {
            write(s, &face, cell, &mut *letter);
        }
    }
    Some(Dressed { h, awning, closed, dark })
}

/// The part of the tenant's cell (`lettering` in shopfronts.rs) on a face.
fn cell(s: &Front, kind: Frontage) -> Option<[f64; 4]> {
    match kind {
        Frontage::Plate | Frontage::LightBox => Some([3., 2., 234., 36.]),
        Frontage::Projecting => Some(if s.floor == 1. { [248., 2., 38., 112.] } else { [248., 1., 38., 56.] }),
        Frontage::Disc if s.kind == ShopKind::Restaurant => Some([if s.seed % 2. != 0. { 10. } else { 210. }, 10., 20., 20.]),
        Frontage::Disc => Some([13., 10., 20., 20.]),
        // Letters without a ground need a sheet of their own.
        Frontage::Channel | Frontage::Awning | Frontage::Shutter => None,
    }
}
/// From the world back to the host's distances along the wall and out of it.
fn write(s: &Front, face: &TextFace, cell: [f64; 4], letter: Letter<'_>) {
    let (sin, cos) = js::sin_cos(face.yaw);
    let (x, z) = (face.center.x + sin * PROUD - s.x, face.center.z + cos * PROUD - s.z);
    let (dz, dx) = js::sin_cos(s.angle);
    letter(dx * x + dz * z, dx * z - dz * x, face.center.y, face.width, face.height, cell, -face.yaw - s.angle);
}

/// A sign across the wall: that of a ground floor hangs on the storey above,
/// at the right end, the others in their own storey at the left end.
fn blade(b: &Batch, s: &Front, wall: &Wall<'_>, f: &Frame<'_>, head: f64, taken: &mut Vec<(Vector3, f64)>) -> Option<(Frontage, Vector3, [f64; 2])> {
    let ground = s.floor == 1.;
    let busy = s.density == 2. || s.density == 1. && s.seed % 3. != 0. || s.kind == ShopKind::Pharmacy;
    if !wall.wide || !busy || ground && s.floors < 2. {
        return None;
    }
    let u = if ground { 1. } else { -1. } * (s.width / 2. - 0.24);
    // The highest paving below it, whichever surface is drawn there.
    let walk = js::max_of([0.1, 0.55, 1.].map(|v| {
        let p = f.at(u, 0., v);
        js::max(pavement(wall.land, p.x, p.z) + 0.11, wall.land.paving(p.x, p.z))
    }));
    let low = walk + UNDER;
    let (kind, y, size, out) = if ground {
        let y = js::max(low, head + 0.15);
        // Up to the sign of the storey above and the trim below that.
        let room = wall.raw + wall.pitch - js::min(0.8, wall.pitch * 0.31) - 0.17 - y;
        if room >= 0.62 && roll(s, 6) < discs(s.kind) {
            (Frontage::Disc, y, [0.55, 0.55], 0.)
        } else {
            let h = step(js::min(1.3, room));
            (Frontage::Projecting, y, [step(js::max(0.4, js::min(0.55, h * 0.42))), h], 0.)
        }
    } else {
        let top = wall.ceiling - 0.11;
        let h = step(js::min(js::min(2.2, wall.pitch - 0.42), top - low));
        (Frontage::Projecting, top - h, [0.75, h], BACKING)
    };
    if kind == Frontage::Projecting && size[1] < 0.9 {
        return None;
    }
    let p = f.at(u, y, out);
    let tip = f.at(u, y, 1.);
    if b.on_street(tip.x, tip.z, 0.09) {
        return None;
    }
    let near = |(q, h): &(Vector3, f64)| js::hypot(&[p.x - q.x, p.z - q.z]) < 0.9 && p.y < q.y + h + 0.1 && q.y < p.y + size[1] + 0.1;
    if taken.iter().any(near) {
        return None;
    }
    taken.push((p, size[1]));
    Some((kind, p, size))
}
/// A plain stand-in from where `add_detail` ends.
fn beyond(b: &Batch, center: Vector3, build: impl FnOnce(&Batch)) {
    let plain = Batch::new(&b.course, &b.kit, "Shop awnings");
    build(&plain);
    let mut model = plain.finish();
    for draw in &mut model.draws {
        draw.range = Some(Range { center, near: 80., far: f64::INFINITY, hysteresis: 0. });
    }
    b.append(model);
}
