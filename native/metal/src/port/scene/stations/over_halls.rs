//! src/scene/stations/over-halls.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::rail_ground::rail_foot;
use crate::scene::way::{gap_at, siding_at};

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
}
fn gyeongui(c: &Course) -> bool {
    matches!(&*c.line.code, "Kc" | "KcS")
}
#[rustfmt::skip]
pub fn hall_look(c: &Course, st: &Platform) -> Option<HallLook> {
    Some(match &*st.stop.code {
        _ if !gyeongui(c) => return None,
        "K335" => HallLook { wall: 0xe6e8e6, glass: 0x31485a, trim: 0xf1f2f0, frame: None, vault: None },
        "K330" => HallLook { wall: 0xc9cccb, glass: 0x7f9ca2, trim: 0xdfe1df, frame: None, vault: None },
        "K329" => HallLook { wall: 0xe3e7e7, glass: 0x3d9680, trim: 0xeef0ef, frame: None, vault: Some(0xd3dadb) },
        "K328" => HallLook { wall: 0xe4e7e6, glass: 0x23877b, trim: 0xeceeed, frame: Some(0x7fb3aa), vault: None },
        "K327" => HallLook { wall: 0xa2a6a7, glass: 0x3f8079, trim: 0xc6c9c9, frame: None, vault: None },
        "K326" => HallLook { wall: 0xd9dcdb, glass: 0x8fb6c0, trim: 0xe9ebea, frame: None, vault: None },
        "K325" => HallLook { wall: 0x978d80, glass: 0x86bcbd, trim: 0x8b8175, frame: Some(0xe3e8e6), vault: None },
        "K324" => HallLook { wall: 0xe4e6e3, glass: 0x35897c, trim: 0xf0f1ef, frame: None, vault: None },
        "K323" => HallLook { wall: 0xd8d2c2, glass: 0x7d9f74, trim: 0xe3dece, frame: Some(0xb09a55), vault: None },
        "K321" => HallLook { wall: 0xc4c8cc, glass: 0x5d7f92, trim: 0xdadddf, frame: None, vault: None },
        "K124" => HallLook { wall: 0xd9d4c4, glass: 0x47777f, trim: 0xe6e2d6, frame: None, vault: None },
        "K126" => HallLook { wall: 0xb9bdbb, glass: 0x2f7268, trim: 0xd3d6d4, frame: None, vault: None },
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
// Street buildings on either side of the tracks which carry those halls.
// Limits come from the OpenStreetMap footprints in seoul-buildings.bin, which
// the town leaves out because they lie across the rails: distance along the
// line towards Jipyeong, then across it from the outbound road. Roof heights
// above the rail are counted in storeys on the photographs. The last number is
// the side (outbound road left -1, right 1) where a front from houses_ilsan.rs
// stands against the wing, which stops short of it, or 0.
#[rustfmt::skip]
fn wing(c: &Course, st: &Platform) -> Option<[f64; 6]> {
    Some(match &*st.stop.code {
        _ if !gyeongui(c) => return None,
        "K335" => [-144., -87., -20., 47., 14.5, 1.],
        "K330" => [-57., 21., -29., 24., 11.6, 0.],
        "K328" => [-64., 18., -51., 28., 12.4, 0.],
        "K327" => [-35., 7., -28., 29., 12.6, 0.],
        "K326" => [-61., -13., -30., 42.4, 14., 1.],
        "K325" => [-43., 39., -38., 13., 10.8, 0.],
        "K324" => [-136., -41., -24., 18., 12.6, 0.],
        "K323" => [-11., 19., -29., 22., 12., 1.],
        "K321" => [-23., 58., -38., 43., 14.6, -1.],
        "K320" => [-47., 15., -24., 39., 11.8, 0.],
        "K319" => [48., 121., -43., 39., 11., 0.],
        "K317" => [-87., 29., -55., 11., 11.6, 0.],
        "K122" => [-55., 29., -18., 26., 11.4, 0.],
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
};
pub fn hall_wings(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &b.course;
    let Some([from, to, left, right, top, front]) = wing(c, st) else { return };
    let gap = gap_at(c, st.d);
    let dir = c.dir;
    let look = hall_look(c, st).unwrap_or(PLAIN);
    let [q, r] = if dir > 0. { [left, right] } else { [gap - right, gap - left] };
    let outer = js::max(0., -siding_at(c, st.d)) - gap / 2.;
    // Clear of the platforms and of the loops outside them.
    let near = js::min(lo - 1.4, -outer - 4.2);
    let far = js::max(hi + 1.4, gap + outer + 4.2);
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
        for i in js::range(0., n) {
            let d = st.d + dir * (from + (i + 0.5) * bay);
            let ground = rail_foot(c, d, face, -2., 2., bay);
            let foot = js::min(ground, -1.) - 0.6;
            let floors = js::max(2., js::round((top - ground) / 4.1));
            let rise = (top - ground) / floors;
            b.box_(Mat::BASE, d, mid, (foot + top) / 2., deep, top - foot, bay + 0.04, look.wall);
            b.box_(Mat::BASE, d, mid, top + 0.16, deep + 0.5, 0.34, bay + 0.04, look.trim);
            for (u, k) in [(face, s), (if s < 0. { y } else { x }, -s)] {
                if k == s && s * dir == front {
                    continue;
                }
                for j in js::range(0., floors) {
                    let h = ground + (j + 0.56) * rise;
                    // Only the storeys above the canopies show towards the tracks.
                    if k != s && h < 7. {
                        continue;
                    }
                    if k == s && j == 0. && i == door {
                        continue;
                    }
                    let tall = if k == s && j == floors - 1. { rise * 0.62 } else { rise * 0.42 };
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
            if i != door || s * dir == front {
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
            b.box_(Mat::BASE, d, face + s * 1.7, ground + 3.5, 3.6, 0.32, bay + 1., look.trim);
            b.box_(Mat::PAINT, d, face + s * 3.52, ground + 3.52, 0.08, 0.66, bay * 0.8, 0x2357a5);
            for m in [-1., 1.] {
                b.box_(Mat::BASE, d + m * (bay / 2. - 0.4), face + s * 3., ground + 1.6, 0.4, 3.6, 0.4, look.trim);
            }
        }
        // Gable windows at both ends.
        for e in [from, to] {
            let d = st.d + dir * e;
            let k = (if e == to { 1. } else { -1. }) * dir;
            let mut y = top - 2.;
            while y > 1. {
                b.box_(Mat::PAINT, d + k * 0.03, mid, y, deep - 2.4, 1.5, 0.08, look.glass);
                y -= 4.1;
            }
        }
    }
}
