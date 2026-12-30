//! src/scene/stations/over-halls.ts
use super::house_mouths::{Bay, goksan_two};
use super::roof_tops::flat_top;
use crate::course::{Course, Platform};
use crate::geom::{Vector3, color};
use crate::js;
use crate::canvas::{Align, Font, Pen, canvas_map, css};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::off_tracks::on_siding;
use crate::scene::other_lines::one_hall;
use crate::scene::props::Lod;
use crate::scene::props::station_fronts_kr::donong;
use crate::scene::rail_ground::rail_foot;
use crate::scene::way::{gap_at, siding_at};
use std::sync::Arc;

// Cladding of the ticket halls carried over the tracks, from street and
// platform photographs in docs/seoul-station-survey.md. The size of the span
// stays with the common bridge.
#[derive(Clone, Copy)]
pub struct HallLook {
    pub wall: u32,
    pub glass: u32,
    pub trim: u32,
    pub frame: Option<u32>,
    pub vault: Option<u32>,
    pub gable: Option<u32>,
}
fn gyeongui(c: &Course) -> bool {
    matches!(&*c.line.code, "Kc" | "KcS")
}
#[rustfmt::skip]
pub fn hall_look(c: &Course, st: &Platform) -> Option<HallLook> {
    Some(match &*st.stop.code {
        _ if !matches!(&*c.line.code, "Kc" | "KcS" | "K4" | "K4S") => return None,
        "K335" => HallLook { wall: 0xe6e8e6, glass: 0x31485a, trim: 0xf1f2f0, frame: None, vault: None, gable: None },
        "K330" => HallLook { wall: 0xc9cccb, glass: 0x7f9ca2, trim: 0xdfe1df, frame: None, vault: None, gable: None },
        "K329" => HallLook { wall: 0xe3e7e7, glass: 0x3d9680, trim: 0xeef0ef, frame: None, vault: Some(0xd3dadb), gable: None },
        "K328" => HallLook { wall: 0xe4e7e6, glass: 0x23877b, trim: 0xeceeed, frame: Some(0x7fb3aa), vault: None, gable: None },
        "K327" => HallLook { wall: 0xa2a6a7, glass: 0x3f8079, trim: 0xc6c9c9, frame: None, vault: None, gable: None },
        "K326" => HallLook { wall: 0xd9dcdb, glass: 0x8fb6c0, trim: 0xe9ebea, frame: None, vault: None, gable: None },
        "K325" => HallLook { wall: 0x978d80, glass: 0x86bcbd, trim: 0x8b8175, frame: Some(0xe3e8e6), vault: None, gable: None },
        "K324" => HallLook { wall: 0xe4e6e3, glass: 0x35897c, trim: 0xf0f1ef, frame: None, vault: None, gable: None },
        "K323" => HallLook { wall: 0xd8d2c2, glass: 0x7d9f74, trim: 0xe3dece, frame: Some(0xb09a55), vault: None, gable: None },
        "K321" => HallLook { wall: 0xc4c8cc, glass: 0x5d7f92, trim: 0xdadddf, frame: None, vault: None, gable: None },
        "K317" => HallLook { wall: 0xd6cfc6, glass: 0x5c9486, trim: 0xe3ddd4, frame: None, vault: Some(0x6db4d3), gable: None },
        "K122" => HallLook { wall: 0xdcdcd3, glass: 0x4c6f72, trim: 0xe6e6de, frame: None, vault: None, gable: Some(0x8d7c6d) },
        "K124" => HallLook { wall: 0xd9d4c4, glass: 0x47777f, trim: 0xe6e2d6, frame: None, vault: None, gable: None },
        // Surisan, exits 1 and 3 (44222, 44229, 44241): white panels and green glass.
        "445" => HallLook { wall: 0xdfe0db, glass: 0x4f8276, trim: 0xe6e7e3, frame: Some(0x6f9f92), vault: None, gable: None },
        "K126" => HallLook { wall: 0xb9bdbb, glass: 0x2f7268, trim: 0xd3d6d4, frame: None, vault: None, gable: None },
        _ => return None,
    })
}
/// Barrel roof laid across the tracks, over the flat top of the bridge.
pub fn hall_vault(b: &Batch, d: f64, x: f64, span: f64, color: u32) {
    let n = 10.;
    let half = 7.5;
    let rise = 3.6;
    let y = |t: f64| 12.1 + rise * (1. - t * t);
    for i in js::range(0., n) {
        let p = 2. * i / n - 1.;
        let q = 2. * (i + 1.) / n - 1.;
        let l = x - span / 2.;
        let r = x + span / 2.;
        let at = |t: f64, u: f64| b.coord(d + half * t, u, y(t));
        b.quad(Mat::BASE, at(p, l), at(p, r), at(q, r), at(q, l), color, 2.);
        b.quad(Mat::BASE, at(q, l), at(q, r), at(p, r), at(p, l), color, 2.);
        // Glazed gables towards the streets.
        for u in [l + 0.3, r - 0.3] {
            let f = |t: f64| b.coord(d + half * t, u, 12.);
            b.quad(Mat::GLASS, f(p), f(q), at(q, u), at(p, u), 0x5fa596, 1.);
            b.quad(Mat::GLASS, at(p, u), at(q, u), f(q), f(p), 0x5fa596, 1.);
        }
    }
}
/// Yangwon: a glazed gable above the tracks at both ends of the hall.
pub fn hall_gable(b: &Batch, d: f64, x: f64, look: &HallLook, half: f64) {
    let (wide, inner, foot, top) = (8.2, 6., 12.1, 17.5);
    let peak = top - 1.2;
    let (glass, gable) = (look.glass, look.gable.unwrap_or(look.wall));
    const BAR: u32 = 0xc3cac7;
    let p = |e: f64, u: f64, y: f64| b.coord(d + e, x + u, y);
    let both = |key: Mat, q: [Vector3; 4], c: u32| {
        b.quad(key, q[0], q[1], q[2], q[3], c, 2.);
        b.quad(key, q[3], q[2], q[1], q[0], c, 2.);
    };
    for k in [-1., 1.] {
        both(Mat::BASE, [p(-half, 0., top), p(-half, k * wide, foot), p(half, k * wide, foot), p(half, 0., top)], gable);
        for s in [-1., 1.] {
            let e = s * (half + 0.12);
            let g = s * (half - 0.05);
            let (side, end) = (k * inner / 2., k * inner);
            both(Mat::BASE, [p(e, 0., top), p(e, 0., peak), p(e, end, foot), p(e, k * wide, foot)], gable);
            both(Mat::PAINT, [p(g, 0., peak), p(g, 0., foot), p(g, side, foot), p(g, side, (peak + foot) / 2.)], glass);
            both(Mat::PAINT, [p(g, side, (peak + foot) / 2.), p(g, side, foot), p(g, end, foot), p(g, end, foot)], glass);
            // Small paired windows either side of the glass.
            for u in [5., 8.2] {
                b.box_(Mat::PAINT, d + s * (half - 0.45), x + k * u, 9.3, 2.1, 1.1, 0.12, glass);
            }
        }
    }
    for s in [-1., 1.] {
        // The glass narrows in steps down the wall.
        for i in js::range(0., 4.) {
            b.box_(Mat::PAINT, d + s * (half - 0.22), x, foot - (i + 0.5) * 0.8, 2. * (inner - i * 1.35), 0.8, 0.64, glass);
        }
        for i in js::range(0., 9.) {
            let y = foot - 3.2 + i * 0.8;
            let w = if y < foot { inner - (foot - y) / 0.8 * 1.35 + 1.35 } else { inner * (peak - y) / (peak - foot) };
            if w > 0.3 {
                b.box_(Mat::PAINT, d + s * (half + 0.12), x, y, 2. * js::min(w, inner), 0.07, 0.06, BAR);
            }
        }
        for i in js::range_to(-4., 4.) {
            let u = i * 1.35;
            let hi = foot + (peak - foot) * (1. - js::abs(u) / inner);
            let lo = foot - 0.8 * js::min(4., js::floor((inner - js::abs(u)) / 1.35) + 1.);
            b.box_(Mat::PAINT, d + s * (half + 0.12), x + u, (lo + hi) / 2., 0.07, hi - lo, 0.06, BAR);
        }
    }
}
// Street buildings on either side of the tracks which carry those halls.
// Limits come from the OpenStreetMap footprints in seoul-buildings.bin, which
// the town leaves out because they lie across the rails: distance along the
// line towards Jipyeong, then across it from the outbound road. Roof heights
// above the rail are counted in storeys on the photographs. The last number is
// the side (outbound road left -1, right 1) where a front from houses.rs
// stands against the wing, or 0. Wings stop short of those fronts.
#[rustfmt::skip]
fn wing(c: &Course, st: &Platform) -> Option<[f64; 6]> {
    let south = c.line.code == "KcS";
    Some(match &*st.stop.code {
        _ if !gyeongui(c) => return None,
        // Trains for Seoul Station keep to another pair of tracks here.
        "K320" if south => [-46., 16., -21.8, 26.2, 11.8, 0.],
        "K319" if south => [47., 120., -56.2, 25.8, 11., 0.],
        // 수색의 상자는 역사(houses_north.rs)의 뒷벽에서 승강장까지 5 m 남짓한 틈뿐이다. 11.6 m 높이로 116 m를
        // 채우면 역사의 문산 쪽 비낀 유리 끝(19028, 27024)을 가린다. 두 계통의 간격이 0.3 m 달라 한쪽에서만 섰다.
        "K317" if one_hall(c, &st.stop.name) => return None,
        "K317" if south => [-67., 49., -13.5, 38.5, 11.6, -1.],
        "K335" => [-144., -87., -20., 47., 14.5, 1.],
        "K330" => [-57., 21., -15., 24., 11.6, 0.],
        "K328" => [-64., 18., -51., 15., 12.4, 0.],
        "K327" => [-35., 7., -14., 29., 12.6, 0.],
        "K326" => [-61., -13., -30., 42.4, 14., 1.],
        "K325" => [-43., 39., -38., 13., 10.8, 0.],
        "K324" => [-136., -41., -24., 18., 12.6, 0.],
        "K323" => [-11., 19., -29., 22., 12., 1.],
        "K321" => [-23., 58., -38., 43., 14.6, -1.],
        "K320" => [-47., 15., -9., 39., 11.8, 0.],
        "K319" => [48., 121., -43., 39., 11., 0.],
        "K317" => [-87., 29., -41., 11., 11.6, -1.],
        "K122" => [-55., 29., -18., 26., 11.4, 0.],
        // The south wing alone in its own width (404546060).
        "K124" if !WEB_LOOK => [-15.6, 29.4, -38., 33.3, 12.2, 0.],
        "K124" => [-33., 29., -38., 36., 12.2, 0.],
        "K126" => [-40., 30., -39., 32., 13.6, 0.],
        "K135" => [-75., 9., -12., 68., 13., 0.],
        "K136" => [22., 77., -8., 40., 9.6, 0.],
        _ => return None,
    })
}
const PLAIN: HallLook = HallLook {
    wall: 0xd3d6d5,
    glass: 0x6d8b93,
    trim: 0xe3e5e3,
    frame: None,
    vault: None,
    gable: None,
};
/// Exit 1 of Yangpyeong (31763): a blue band with the name over the way in, a canopy of blue
/// glass on steel arms and dark blades above it. Sizes are estimates. The band leaves out the
/// marks of the trains.
fn yangpyeong_porch(b: &Batch, d: f64, face: f64, s: f64, ground: f64, bay: f64) {
    let key = mat("yangpyeong-exit");
    if !b.kit.has(key) {
        let paint = |g: &Pen, w: f64, h: f64| {
            g.set_fill_style(css("#1f66cf"));
            g.fill_rect(0., 0., w, h);
            g.set_fill_style(css("#fff"));
            g.set_text_align(Align::Center);
            g.set_font(Font::new(&["sans-serif"], 700, 72.));
            g.fill_text("양평", 330., 88., None);
            g.set_font(Font::new(&["sans-serif"], 500, 34.));
            g.fill_text("Yangpyeong", 510., 56., None);
            g.set_font(Font::new(&["sans-serif"], 400, 27.));
            g.fill_text("楊平  ヤンピョン", 510., 98., None);
            g.set_font(Font::new(&["sans-serif"], 500, 27.));
            g.fill_text("출입구", 1130., 56., None);
            g.fill_text("Entrance", 1130., 96., None);
            g.set_font(Font::new(&["sans-serif"], 700, 84.));
            g.fill_text("1", 1220., 94., None);
        };
        b.kit.sign("yangpyeong-exit", &Arc::new(canvas_map(1344., 128., paint)), 0.92);
    }
    b.own_sign(key);
    let wide = bay + 0.6;
    b.box_(Mat::BASE, d, face + s * 0.3, ground + 3.65, 0.4, 0.84, wide, 0x1f66cf);
    b.face(key, d, face + s * 0.52, ground + 3.65, wide - 0.2, (wide - 0.2) * 128. / 1344., s * HALF, WHITE, 0.);
    // From the wall out and a little up.
    let glass = |t: f64, u: f64| b.coord(d + (t - 0.5) * (wide + 0.8), face + s * u, ground + 4.5 + 0.12 * u);
    let sheet = [glass(0., 0.), glass(1., 0.), glass(1., 3.), glass(0., 3.)];
    let [p, q, r, o] = sheet;
    b.quad(Mat::GLASS, p, q, r, o, 0x2f7fd6, 1.);
    b.quad(Mat::GLASS, o, r, q, p, 0x2f7fd6, 1.);
    let arms = 7;
    for i in 0..arms {
        let t = 0.03 + 0.94 * f64::from(i) / f64::from(arms - 1);
        b.rod(Mat::STEEL, glass(t, 0.), glass(t, 3.), 0.07, 0x8e9498, 0.14);
    }
    b.rod(Mat::STEEL, glass(0., 2.95), glass(1., 2.95), 0.05, 0xb4b9bc, 0.);
    for i in js::range(0., 5.) {
        b.box_(Mat::STEEL, d, face + s * 0.3, ground + 5.6 + 0.62 * i, 0.56, 0.09, wide, 0x4b5359);
    }
}
/// Donong. Middle of the modelled front along the line from the stop, so that the covered way
/// down lies on the steps of the map, and how deep the front is.
const DONONG: [f64; 2] = [2.4, 3.25];
/// Two rows of windows over the car park and a glazed way down beside them (19511). `face` is
/// the outer line of the wing. The steps are an estimate: only the cover is on the photograph.
fn donong_front(b: &Batch, d: f64, face: f64, s: f64, top: f64, look: &HallLook) {
    const HIGH: f64 = 12.2;
    const FLIGHT: [f64; 2] = [11.94, 5.];
    let ground = rail_foot(&b.course, d, face + s, -2.8, 0., 0.) + 0.8;
    let foot = js::min(ground, top - HIGH);
    let [p, o] = [b.coord(d, face, foot), b.coord(d, face + s, foot)];
    donong::front(b, p, js::atan2(o.x - p.x, o.z - p.z), Lod::Near);
    let deep = DONONG[1];
    let above = top - foot - HIGH;
    if above > 0.02 {
        b.box_(Mat::BASE, d, face - s * deep / 2., foot + HIGH + above / 2., deep, above, 36., 0xd7d3ca);
    }
    // Someone facing the front has d growing to the right when s is 1.
    let [u, half] = FLIGHT;
    let mid = d + s * u;
    let low = rail_foot(&b.course, mid, face + s * 14., -2.8, 0., 0.) + 0.8;
    let floor = foot + 5.95;
    let n = js::max(8., js::round((floor - low) / 0.165));
    let run = 14.4;
    for i in js::range(0., n) {
        let h = low + (floor - low) * (i + 1.) / n;
        let x = face + s * run * (1. - (i + 0.5) / n);
        b.box_(Mat::CEMENT, mid, x, (h + low - 0.3) / 2., run / n + 0.01, h - low + 0.3, 2. * half, 0xb4b2aa);
        b.box_(Mat::PAINT, mid, x + s * run / n / 2., h - 0.02, 0.03, 0.045, 2. * half, 0x8b8881);
    }
    b.box_(Mat::CEMENT, mid, face - s * deep / 2., floor - 0.15, deep, 0.3, 2. * half + 0.8, 0xb4b2aa);
    // The doors at the head of the steps.
    let back = face - s * (deep - 0.05);
    b.box_(Mat::PAINT, mid, back, floor + 1.25, 0.06, 2.5, 7., look.glass);
    for i in js::range_to(0., 4.) {
        b.box_(Mat::STEEL, mid + 7. * (i / 4. - 0.5), back + s * 0.05, floor + 1.25, 0.08, 2.5, 0.08, 0xc1c6c1);
    }
    for o in [-half + 0.25, 0., half - 0.25] {
        let at = |t: f64, h: f64| b.coord(mid + o, face + s * run * (1. - t), low + (floor - low) * t + h);
        b.rod(Mat::STEEL, at(0.02, 0.9), at(1., 0.9), 0.03, 0xb9bdbd, 0.);
        for t in js::range_to(0., 6.) {
            let t = 0.02 + 0.98 * t / 6.;
            b.rod(Mat::STEEL, at(t, 0.), at(t, 0.9), 0.022, 0xb9bdbd, 0.);
        }
    }
}
/// 건물 아래로 측선이 지나는 자리의 천장. 전차선과 조가선 위에 여유를 둔 추정이다.
const PASSAGE: f64 = 6.5;
/// `x`에서 `y`까지의 건물에서 측선이 지나지 않아 땅까지 벽이 서는 부분들. 거리 `a`에서 `z`까지를 본다.
fn standing(c: &Course, [a, z]: [f64; 2], [x, y]: [f64; 2]) -> Vec<[f64; 2]> {
    const PIECE: f64 = 0.4;
    let n = js::ceil((y - x) / PIECE);
    let at = |i: f64| x + (y - x) * i / n;
    let free = |i: f64| js::range_to(0., 4.).all(|k| !on_siding(c, a + (z - a) * k / 4., at(i)));
    let mut out: Vec<[f64; 2]> = vec![];
    let mut last = false;
    for i in js::range_to(0., n) {
        let now = free(i);
        match out.last_mut() {
            Some(part) if now && last => part[1] = at(i),
            _ if now => out.push([at(i), at(i)]),
            _ => {}
        }
        last = now;
    }
    out.retain(|[p, q]| q - p > 0.7);
    out
}
pub fn hall_wings(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &b.course;
    let Some([from, to, left, right, top, front]) = wing(c, st) else { return };
    let gap = gap_at(c, st.d);
    let dir = c.dir;
    let look = hall_look(c, st).unwrap_or(PLAIN);
    let [q, r] = if dir > 0. { [left, right] } else { [gap - right, gap - left] };
    let outer = js::max(0., -siding_at(c, st.d)) - gap / 2.;
    // Clear of the platforms and of the loops outside them.
    // At Pungsan the stone walls of the cutting pass below the building
    // (#46864): it stands behind them and reaches over the empty bed.
    let over = if &*st.stop.code == "K325" { 5.3 } else { 1.4 };
    let near = js::min(lo - over, -outer - 4.2);
    let far = js::max(hi + over, gap + outer + 4.2);
    if over > 2. {
        for (x, s) in [(lo, -1.), (hi, 1.)] {
            let q = x + s * (over + 0.7) / 2.;
            let d = st.d + dir * (from + to) / 2.;
            b.box_(Mat::BASE, d, q, (6.5 + top) / 2., over - 0.7, top - 6.5, to - from, 0xd9dad6);
            b.box_(Mat::BASE, d, q, top + 0.16, over - 0.4, 0.34, to - from, look.trim);
        }
    }
    let n = js::max(2., js::round((to - from) / 9.5));
    let bay = (to - from) / n;
    for (x, y, s) in [(q, near, -1.), (far, r, 1.)] {
        let deep = y - x;
        if deep < 5. {
            continue;
        }
        let mid = (x + y) / 2.;
        let face = if s < 0. { x } else { y };
        let door = js::floor(n / 2.);
        let mut open = false;
        let donong = !WEB_LOOK && &*st.stop.code == "K124" && s * dir > 0.;
        if donong {
            donong_front(b, st.d + dir * DONONG[0], face, s, top, &look);
        }
        for i in js::range(0., n) {
            let d = st.d + dir * (from + (i + 0.5) * bay);
            // The modelled front fills these bays up to the line of the wing.
            let modelled = donong && i < n - 1.;
            let lid = [mid, deep];
            let [x, y, deep, mid] = if modelled {
                let cut = |u: f64| if u == face { u - s * DONONG[1] } else { u };
                let [x, y] = [cut(x), cut(y)];
                [x, y, y - x, (x + y) / 2.]
            } else {
                [x, y, deep, mid]
            };
            let ground = rail_foot(c, d, face, -2., 2., bay);
            let foot = js::min(ground, -1.) - 0.6;
            let floors = js::max(2., js::round((top - ground) / 4.1));
            let rise = (top - ground) / floors;
            // 지도의 측선이 건물 아래로 지나는 칸은 아래층을 튼다.
            let parts = standing(c, [d - bay / 2., d + bay / 2.], [x, y]);
            let whole = parts.len() == 1 && parts[0][1] - parts[0][0] > deep - 0.01;
            // 바깥쪽과 선로 쪽의 벽이 서는 가장 낮은 높이.
            let low = |u: f64| if parts.iter().any(|p| p.iter().any(|q| js::abs(q - u) < 0.01)) { f64::NEG_INFINITY } else { PASSAGE };
            let mouth = whole && i == door && goksan_two(b, st, &Bay { d, wide: bay, face, side: s, deep, foot, top, wall: look.wall });
            if whole && !mouth {
                b.box_(Mat::BASE, d, mid, (foot + top) / 2., deep, top - foot, bay + 0.04, look.wall);
            } else if !whole {
                b.box_(Mat::BASE, d, mid, (PASSAGE + top) / 2., deep, top - PASSAGE, bay + 0.04, look.wall);
                for [p, q] in &parts {
                    b.box_(Mat::BASE, d, (p + q) / 2., (foot + PASSAGE) / 2., q - p, PASSAGE - foot, bay + 0.04, look.wall);
                }
                open = true;
            }
            b.box_(Mat::BASE, d, lid[0], top + 0.16, lid[1] + 0.5, 0.34, bay + 0.04, look.trim);
            for (u, k) in [(face, s), (if s < 0. { y } else { x }, -s)] {
                if k == s && (s * dir == front || modelled) {
                    continue;
                }
                for j in js::range(0., floors) {
                    let h = ground + (j + 0.56) * rise;
                    // Storeys below the platforms are hidden from the tracks, and
                    // those behind the cutting walls of Pungsan too.
                    if k != s && h < if over > 2. { 7. } else { 2.9 } {
                        continue;
                    }
                    if k == s && j == 0. && i == door {
                        continue;
                    }
                    let tall = if k == s && j == floors - 1. { rise * 0.62 } else { rise * 0.42 };
                    if h - tall / 2. < low(u) + 0.2 {
                        continue;
                    }
                    b.box_(Mat::PAINT, d, u + k * 0.03, h, 0.08, tall, bay - 1.5, look.glass);
                    for m in js::range_to(0., 2.) {
                        b.box_(
                            Mat::PAINT,
                            d + (m / 2. - 0.5) * (bay - 1.5),
                            u + k * 0.07,
                            h,
                            0.1,
                            tall,
                            0.09,
                            look.frame.unwrap_or(0xd9dddb),
                        );
                    }
                    b.box_(Mat::PAINT, d, u + k * 0.06, h - tall / 2., 0.16, 0.1, bay - 1.3, look.trim);
                }
            }
            // Joints of the wall panels behind the platform (30742). Their pitch
            // is an estimate from the waiting hall of the same building.
            if over < 2. {
                let u = if s < 0. { y } else { x } - s * 0.004;
                let joint = *color(look.wall).multiply_scalar(0.62);
                let low = js::max(0.6, low(if s < 0. { y } else { x }));
                for v in js::upto(1.9, top - 0.2, 1.25).filter(|v| *v > low) {
                    b.box_(Mat::BASE, d, u, v, 0.02, 0.03, bay, joint);
                }
                for m in js::range(0., 4.) {
                    b.box_(Mat::BASE, d + (m / 4. - 0.5) * bay, u, (low + top) / 2., 0.02, top - low, 0.03, joint);
                }
            }
            if i != door || donong || mouth || s * dir == front || low(face) > 0. {
                continue;
            }
            b.box_(Mat::RUBBER, d, face + s * 0.03, ground + 1.55, 0.1, 3.1, bay - 2., 0x232c30);
            for m in js::range_to(0., 5.) {
                b.box_(
                    Mat::STEEL,
                    d + (m / 5. - 0.5) * (bay - 2.),
                    face + s * 0.1,
                    ground + 1.55,
                    0.1,
                    3.1,
                    0.09,
                    0xbfc5c4,
                );
            }
            if &*st.stop.code == "K135" && s * dir > 0. {
                yangpyeong_porch(b, d, face, s, ground, bay);
                continue;
            }
            b.box_(Mat::BASE, d, face + s * 1.7, ground + 3.5, 3.6, 0.32, bay + 1., look.trim);
            b.box_(Mat::PAINT, d, face + s * 3.52, ground + 3.52, 0.08, 0.66, bay * 0.8, 0x2357a5);
            for m in [-1., 1.] {
                b.box_(Mat::BASE, d + m * (bay / 2. - 0.4), face + s * 3., ground + 1.6, 0.4, 3.6, 0.4, look.trim);
            }
        }
        let d = st.d + dir * (from + to) / 2.;
        flat_top(b, d, mid, top + 0.33, deep + 0.5, js::abs(to - from), -s, &[]);
        // Gable windows at both ends.
        for e in [from, to] {
            let d = st.d + dir * e;
            let k = (if e == to { 1. } else { -1. }) * dir;
            let mut y = top - 2.;
            while y > if open { PASSAGE + 1. } else { 1. } {
                b.box_(Mat::PAINT, d + k * 0.03, mid, y, deep - 2.4, 1.5, 0.08, look.glass);
                y -= 4.1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::scene::clearance::Clearance;
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// 수색의 역사 뒤에는 어느 계통의 열차에서도 옆 건물이 서지 않는다. 승강장 바깥쪽 면을 0.1 m씩 옮겨 본다.
    #[test]
    fn no_wing_stands_behind_the_house_at_susaek() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for line in ["Kc", "KcS"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == "K317").expect("수색");
                assert!(one_hall(&c, &st.stop.name), "{line} {dir:+}");
                let gap = gap_at(&c, st.d);
                for i in js::range(0., 20.) {
                    let b = Batch::new(&c, &Surfaces::open(), "");
                    hall_wings(&b, st, js::min(0., gap) - 6.5 - i * 0.1, js::max(0., gap) + 6.5 + i * 0.1);
                    assert!(b.finish().draws.is_empty(), "{line} {dir:+} {i}");
                }
            }
        }
    }
    /// 역사의 옆 건물이 그 아래로 지나는 지도의 측선을 막지 않는지 그려진 벽으로 본다.
    #[test]
    fn side_tracks_pass_below_the_wings() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let (mut wrong, mut passed) = (vec![], 0);
        for line in ["Kc", "KcS"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                for st in &c.stations {
                    let Some([from, to, left, right, ..]) = wing(&c, st) else { continue };
                    let kit = Surfaces::open();
                    let b = Batch::new(&c, &kit, "");
                    let gap = gap_at(&c, st.d);
                    hall_wings(&b, st, js::min(0., gap) - 7., js::max(0., gap) + 7.);
                    let model = b.finish();
                    let frame = Batch::new(&c, &kit, "");
                    let walls: Vec<_> = model.draws.iter().filter(|d| d.material == Mat::BASE).flat_map(|d| &d.instances).collect();
                    let mut through = 0;
                    for d in js::through(st.d + js::min(dir * from, dir * to) + 0.5, st.d + js::max(dir * from, dir * to) - 0.5, 2.) {
                        for x in js::through(js::min(left, gap - right) - 1., js::max(right, gap - left) + 1., 0.5) {
                            if !on_siding(&c, d, x) {
                                continue;
                            }
                            through += 1;
                            let p = frame.coord(d, x, 2.);
                            let inside = walls.iter().any(|i| {
                                let m = i.columns.map(|c| c.map(f64::from));
                                let v = [p.x - m[3][0], p.y - m[3][1], p.z - m[3][2]];
                                (0..3).all(|k| {
                                    let (dot, long) = (0..3).fold((0., 0.), |(a, l), n| (a + v[n] * m[k][n], l + m[k][n] * m[k][n]));
                                    js::abs(dot / long) < 0.499
                                })
                            });
                            if inside {
                                wrong.push(format!("{line} {dir:+} {} {:+.0} m, {x:.1} m", st.stop.name, d - st.d));
                            }
                        }
                    }
                    if through > 0 {
                        println!("{line} {dir:+} {}: 측선이 지나는 점 {through}", st.stop.name);
                    }
                    passed += through;
                }
            }
        }
        assert!(passed > 0, "건물 아래로 지나는 측선이 하나도 없음");
        assert!(wrong.is_empty(), "{} {:?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }
}
