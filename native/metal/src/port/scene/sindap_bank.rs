//! src/scene/sindap-bank.ts
//!
//! On the right of trains from Sindap to Yongdu the cutting has no wall. Weeds
//! climb from a low curb to the street, with a white rail and a green mesh
//! fence along the top and tall trees behind. Window view 0bzcHL, 556 to 648 m
//! from Yongdu. Distances come from the time in the footage and may be off by
//! 100 m, so the bank fills the whole stretch before the tunnel wall.
use crate::course::Course;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, P3, Sweep, random};
use crate::scene::season::turf;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::verge::{grass_clump, verge_land};
use crate::scene::way::outer_axis;

const START: f64 = 130.;
const END: f64 = 390.;
const CURB: f64 = 0.5;
/// Foot of the retaining walls beside the outer track, see way.ts.
const FOOT: f64 = 2.83;
pub struct Bank {
    pub a: f64,
    pub z: f64,
    pub side: f64,
}
struct Known(Option<Bank>);
pub fn sindap_bank(c: &Course) -> Option<&Bank> {
    c.memo.peek(|| Known(find(c))).0.as_ref()
}
fn find(c: &Course) -> Option<Bank> {
    if c.line.code != "K2S" || !c.stations.iter().any(|s| s.stop.name == "용두") {
        return None;
    }
    let from = c.stations.iter().find(|s| s.stop.name == "신답")?;
    let (u, v) = (from.d + c.dir * START, from.d + c.dir * END);
    Some(Bank { a: js::min(u, v), z: js::max(u, v), side: c.dir * c.layout_sign((u + v) / 2.) })
}
fn rise(c: &Course, d: f64) -> f64 {
    js::max(CURB, c.surface_level(d) - c.frame(d).y)
}
/// Width of the bank beside the line of the walls.
fn width(c: &Course, d: f64) -> f64 {
    js::min(6., (rise(c, d) - CURB) * 1.5)
}
/// True where the wall gives way to the bank.
pub fn banked(c: &Course, d: f64, side: f64) -> bool {
    sindap_bank(c).is_some_and(|bank| side == bank.side && d >= bank.a && d <= bank.z)
}
/// How much farther than the walls the ground is left out on one side. It
/// runs on past both ends, because the terrain only knows every 32 m.
pub fn bank_reach(c: &Course, d: f64, side: f64) -> f64 {
    let Some(bank) = sindap_bank(c).filter(|bank| side == bank.side) else { return 0. };
    let away = js::max(js::max(bank.a - d, d - bank.z), 0.);
    width(c, d) * (1. - smoothstep(32., 64., away))
}
/// Neighbouring seeds would otherwise draw the clumps in slanting rows.
fn scatter(i: i32) -> i32 {
    let shr = |v: i32, n: u32| ((v as u32) >> n) as i32;
    let h = (i ^ shr(i, 15)).wrapping_mul(0x2c1b3c6d);
    let h = (h ^ shr(h, 12)).wrapping_mul(0x297a2d39);
    h ^ shr(h, 15)
}
const WEEDS: u32 = 0x4c6a2c;
pub fn draw_sindap_bank(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(bank) = sindap_bank(c).filter(|bank| z > bank.a - 68. && a < bank.z + 68.) else { return };
    let s = bank.side;
    let edge = |d: f64| outer_axis(c, d, s) + s * FOOT;
    let level = |d: f64| rise(c, d);
    // Level ground closes the wider gap in the terrain behind the crest.
    let apron = |from: f64, to: f64, inner: &dyn Fn(f64) -> f64| {
        if to > from {
            b.sweep_with(
                turf(b, Mat::STONE),
                from,
                to,
                &[P(0., -0.06), P(s * 1., -0.06)],
                WEEDS,
                4.,
                4.,
                Sweep {
                    shift: Some(&|d: f64| edge(d) + s * inner(d)),
                    stretch: Some(&|d: f64| width(c, d) + 4. - inner(d)),
                    height: Some(&|d: f64, _x: f64, y: f64| y + level(d)),
                    ..Default::default()
                },
            );
        }
    };
    apron(js::max(a, bank.a - 68.), js::min(z, bank.a), &|_| 0.19);
    apron(js::max(a, bank.z), js::min(z, bank.z + 68.), &|_| 0.19);
    let from = js::max(a, bank.a);
    let to = js::min(z, bank.z);
    if to <= from {
        return;
    }
    apron(from, to, &|d| width(c, d));
    b.sweep_with(
        Mat::CEMENT,
        from,
        to,
        &[P3(-0.15, -0.9, 0.4), P3(-0.15, CURB, 0.8), P(0.15, CURB), P(0.15, -0.9)],
        0xb0a69a,
        2.,
        3.,
        Sweep { shift: Some(&edge), ..Default::default() },
    );
    // The bank swells a little below the crest.
    b.sweep_with(
        turf(b, Mat::STONE),
        from,
        to,
        &[P3(0., 0., 0.7), P3(s * 0.45, 0.56, 0.9), P(s * 0.8, 0.88), P(s * 1., 1.)],
        WEEDS,
        4.,
        4.,
        Sweep {
            shift: Some(&edge),
            stretch: Some(&|d: f64| width(c, d)),
            height: Some(&|d: f64, _x: f64, y: f64| CURB - 0.05 + y * (level(d) - CURB)),
            ..Default::default()
        },
    );
    let crest = |d: f64| edge(d) + s * (width(c, d) + 0.3);
    let on = |d: f64, _x: f64, y: f64| y + level(d);
    b.sweep_with(
        Mat::STEEL,
        from,
        to,
        &[P(-0.03, 0.86), P(-0.03, 0.93), P(0.03, 0.93), P(0.03, 0.86)],
        0xe4e4de,
        2.,
        3.,
        Sweep { shift: Some(&crest), height: Some(&on), ..Default::default() },
    );
    for y in js::upto(0.3, 1.7, 0.2) {
        b.sweep_with(
            Mat::STEEL,
            from,
            to,
            &[P(s * 0.9, y), P(s * 0.9, y + 0.03)],
            0x4f8267,
            2.,
            3.,
            Sweep { shift: Some(&crest), height: Some(&on), ..Default::default() },
        );
    }
    for i in js::range(js::ceil((from - bank.a) / 2.5), f64::INFINITY).take_while(|i| bank.a + i * 2.5 < to) {
        let d = bank.a + i * 2.5;
        let x = crest(d);
        let h = level(d);
        b.box_(Mat::STEEL, d, x, h + 0.42, 0.05, 0.9, 0.05, 0xe4e4de);
        b.box_(Mat::STEEL, d, x + s * 0.9, h + 0.85, 0.06, 1.8, 0.06, 0x466750);
    }
    for d in [bank.a, bank.z] {
        if d >= a && d <= z {
            // Wing wall across each end of the bank.
            let w = width(c, d);
            let h = level(d);
            b.box_(Mat::CEMENT, d, edge(d) + s * w / 2., h / 2. - 0.3, w + 0.38, h + 0.6, 0.3, 0x958d82);
        }
    }
    let land = verge_land(c);
    for i in js::range(js::ceil((from - bank.a) / 0.4), f64::INFINITY).take_while(|i| bank.a + i * 0.4 < to) {
        let d = bank.a + i * 0.4;
        let rng = random(scatter(i as i32) as f64);
        let t = 0.06 + rng.next() * 0.9;
        let w = width(c, d);
        if b.kit.has(FOLIAGE) && i % 19. == 8. {
            let p = b.coord(d, crest(d) + s * (1.9 + rng.next() * 1.3), level(d));
            let high = 6. + rng.next() * 4.;
            let wide = 4. + rng.next() * 2.5;
            if land.as_ref().is_none_or(|land| (land.planting_clear)(p.x, p.z, wide)) {
                tree(b, p.x, p.y, p.z, high, &rng, wide, false);
            }
        }
        // The clumps stand on the swelling profile above.
        let y = if t < 0.45 {
            t * 0.56 / 0.45
        } else if t < 0.8 {
            0.56 + (t - 0.45) * 0.32 / 0.35
        } else {
            0.88 + (t - 0.8) * 0.6
        };
        grass_clump(b, d, edge(d) + s * t * w, CURB - 0.05 + y * (level(d) - CURB), 0.4 + rng.next() * 0.6, &rng);
    }
}
