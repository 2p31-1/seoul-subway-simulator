//! `src/scene/sangbong-villas.ts`.
use super::geometry::{Batch, random};
use super::gwangun_verge::Place;
use super::other_lines::{axis, other_roads};
use super::props::facade_sites::Villa;
use super::verge::verge_land;
use crate::js;
use crate::material::Mat;

// Low brick houses and walk-up flats close behind the lattice screen short of
// Sangbong, from the window view DRWXtPhUCZU 324-390 s. The map has hardly any
// building here. Kinds follow the order in the view, positions are estimates.
#[derive(PartialEq)]
enum Top {
    Flat,
    Tiles,
    /// Flat, with a glazed stairwell at the front.
    Stairs,
}
struct House {
    u: f64,
    floors: usize,
    along: f64,
    deep: f64,
    color: u32,
    top: Top,
}
const fn house(u: f64, floors: usize, along: f64, deep: f64, color: u32, top: Top) -> House {
    House { u, floors, along, deep, color, top }
}
const BRICK: u32 = 0x8d6353;
const DARK: u32 = 0x5f514b;
const GREY: u32 = 0xaeb0a9;
const PALE: u32 = 0xc3c0b3;
const HOUSES: [House; 46] = [
    house(3098., 2, 11., 8., BRICK, Top::Flat),
    house(3112., 1, 10., 8., DARK, Top::Tiles),
    house(3127., 3, 11., 9., DARK, Top::Flat),
    house(3141., 1, 9., 8., BRICK, Top::Tiles),
    house(3156., 2, 10., 8., BRICK, Top::Flat),
    house(3170., 3, 11., 9., DARK, Top::Flat),
    house(3184., 1, 9., 8., BRICK, Top::Tiles),
    house(3199., 3, 11., 9., GREY, Top::Flat),
    house(3215., 2, 10., 8., BRICK, Top::Flat),
    house(3230., 3, 12., 9., DARK, Top::Flat),
    house(3246., 1, 10., 8., DARK, Top::Tiles),
    house(3262., 2, 10., 8., BRICK, Top::Flat),
    house(3278., 3, 11., 9., GREY, Top::Flat),
    house(3294., 1, 10., 8., BRICK, Top::Tiles),
    house(3310., 3, 11., 9., GREY, Top::Flat),
    house(3326., 1, 10., 8., DARK, Top::Tiles),
    house(3342., 2, 10., 8., BRICK, Top::Flat),
    house(3358., 1, 11., 8., DARK, Top::Tiles),
    house(3374., 3, 10., 9., GREY, Top::Flat),
    house(3390., 2, 10., 8., BRICK, Top::Flat),
    house(3406., 4, 11., 9., PALE, Top::Flat),
    house(3422., 1, 10., 8., DARK, Top::Tiles),
    house(3438., 3, 11., 9., GREY, Top::Flat),
    house(3454., 2, 10., 8., BRICK, Top::Flat),
    house(3470., 4, 11., 9., GREY, Top::Flat),
    house(3486., 1, 10., 8., BRICK, Top::Tiles),
    house(3502., 4, 11., 9., PALE, Top::Flat),
    house(3518., 2, 10., 8., DARK, Top::Flat),
    house(3534., 4, 11., 9., GREY, Top::Flat),
    house(3560., 1, 10., 8., BRICK, Top::Tiles),
    house(3576., 3, 11., 9., PALE, Top::Flat),
    house(3592., 2, 10., 8., BRICK, Top::Flat),
    house(3609., 5, 12., 9., GREY, Top::Flat),
    house(3625., 1, 10., 8., DARK, Top::Tiles),
    house(3641., 5, 11., 9., GREY, Top::Flat),
    house(3658., 2, 10., 8., BRICK, Top::Flat),
    house(3675., 5, 12., 9., PALE, Top::Flat),
    house(3692., 4, 11., 9., GREY, Top::Flat),
    house(3709., 2, 10., 8., BRICK, Top::Flat),
    house(3726., 5, 12., 9., GREY, Top::Flat),
    house(3743., 3, 11., 9., BRICK, Top::Flat),
    // The long brick block fills the window at 390 s.
    house(3768., 5, 24., 10., 0xa26a54, Top::Stairs),
    house(3793., 4, 11., 9., GREY, Top::Flat),
    house(3810., 2, 10., 8., BRICK, Top::Flat),
    house(3827., 5, 12., 9., PALE, Top::Flat),
    house(3844., 3, 11., 9., GREY, Top::Flat),
];
const STOREY: f64 = 2.8;

/// The nearest depth behind the screen that is clear of streets, water and
/// mapped roofs. None where the land leaves no room.
fn villa_depth(b: &Batch, place: Place, h: &House) -> Option<f64> {
    let land = verge_land(&b.course)?;
    land.ground.as_ref()?;
    // The Gyeongchun Line comes in beside the branch before Sangbong.
    let on_rails = |front: f64| {
        js::through(-0.5, 0.5, 0.25).into_iter().any(|u| {
            let (d, near) = place(h.u + u * h.along, front);
            let far = place(h.u, front + h.deep).1;
            let (lo, hi) = (js::min(near, far) - 2.4, js::max(near, far) + 2.4);
            other_roads(&b.course).any(|(i, [a, z])| (a..=z).contains(&d) && (lo..=hi).contains(&axis(&b.course, i, d)))
        })
    };
    js::through(6.5, 13., 1.3).find(|front| {
        !on_rails(*front) && [-0.5, 0., 0.5].iter().all(|u| {
            [0., 0.5, 1.].iter().all(|v| {
                let (d, x) = place(h.u + u * h.along, front + v * h.deep);
                let p = b.coord(d, x, 0.);
                !b.on_street(p.x, p.z, 0.6)
                    && (land.planting_clear)(p.x, p.z, 1.)
                    && land.roof_at.as_ref().is_none_or(|at| at(p.x, p.z) == f64::NEG_INFINITY)
            })
        })
    })
}

pub fn sangbong_villas(b: &Batch, near: f64, far: f64, place: Place, dir: f64) {
    let land = verge_land(&b.course);
    for h in &HOUSES {
        if h.u < near || h.u >= far {
            continue;
        }
        let Some(front) = villa_depth(b, place, h) else { continue };
        let (d, x) = place(h.u, front + h.deep / 2.);
        let face = place(h.u, front).1;
        let s = js::sign(x - face);
        let p = b.coord(d, x, 0.);
        let base = land.as_ref().and_then(|l| l.ground.as_ref()).unwrap()(p.x, p.z) - p.y;
        let rng = random(h.u * 7919.);
        // The line runs on a viaduct here, so the listed storeys are the ones seen
        // above the parapet: low roofs end at the window and flats rise past it.
        let crown = [2.6, 3.4, 4.8, 6.6, 8.][h.floors - 1] + rng.next() * 0.7;
        let floors = js::max(1., js::round((crown - base - 0.4) / STOREY));
        let top = base + floors * STOREY + 0.4;
        // Brick colour is inferred only for the KfG row visible at 324–390 s.
        // The centre of each host box, rather than a fresh sample of the
        // curved track at each bay, fixes all four sides to one foundation.
        // Approximate matches at 324, 330, 336, 339, 345 and 390 seconds.
        // Leave the intervening houses where only roofs were visible alone.
        let villa = matches!(h.u, 3098. | 3156. | 3230. | 3262. | 3294. | 3768.).then(|| Villa {
            foot: b.coord(d, face, base),
            yaw: b.frame(d).yaw - dir * js::PI / 2.,
            width: h.along,
            height: top - base,
            depth: h.deep,
            metres: h.u as u32,
        });
        #[cfg(test)]
        let villa = villa.filter(|_| !super::props::BARE.get());
        let mut reveals = Vec::new();
        let box_ = |key: Mat, u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64, color: u32| {
            if let Some(villa) = &villa {
                let q = villa.point(b, u, y - base, v);
                b.block(key, q.x, q.y, q.z, along, high, deep, color, villa.yaw);
            } else {
                b.box_(key, d + dir * u, face + s * v, y, deep, high, along, color);
            }
        };
        box_(Mat::BASE, 0., h.deep / 2., (base - 1. + top) / 2., h.along, h.deep, top - base + 1., h.color);
        if h.top == Top::Tiles {
            box_(Mat::BASE, 0., h.deep / 2., top + 0.12, h.along + 1., h.deep + 1., 0.24, 0x8b4a40);
            box_(Mat::BASE, 0., h.deep / 2., top + 0.5, h.along * 0.72, h.deep * 0.66, 0.55, 0x93503f);
            box_(Mat::BASE, 0., h.deep / 2., top + 0.95, h.along * 0.5, h.deep * 0.24, 0.4, 0x7f4338);
        } else {
            // Parapet, green roof coat, stair head and water tank.
            box_(Mat::BASE, 0., h.deep / 2., top + 0.03, h.along - 0.4, h.deep - 0.4, 0.06, 0x5d7f6c);
            for v in [0.1, h.deep - 0.1] {
                box_(Mat::BASE, 0., v, top + 0.4, h.along + 0.16, 0.2, 0.8, 0xb9b9b1);
            }
            for u in [-1., 1.] {
                box_(Mat::BASE, u * (h.along / 2. - 0.02), h.deep / 2., top + 0.4, 0.2, h.deep, 0.8, 0xb9b9b1);
            }
            if h.floors > 2 {
                box_(Mat::BASE, h.along * 0.22, h.deep * 0.62, top + 1.2, 3., 3., 2.4, h.color);
                let tank = if rng.next() < 0.5 { 0x9fb0b8 } else { 0xcfc9a6 };
                box_(Mat::BASE, -h.along * 0.25, h.deep * 0.6, top + 0.95, 1.6, 1.6, 1.5, tank);
            }
        }
        let stairs = h.top == Top::Stairs;
        let bays = if stairs { 6. } else if h.along > 10.5 { 3. } else { 2. };
        for f in js::range(0., floors) {
            let y = base + 0.4 + f * STOREY + 1.55;
            box_(Mat::BASE, 0., -0.04, base + 0.4 + f * STOREY, h.along, 0.1, 0.16, if f != 0. { 0xa9a69c } else { 0x77736c });
            for k in js::range(0., bays) {
                let u = ((k + 0.5) / bays - 0.5) * h.along * 0.94 + if stairs { js::sign(k - 2.5) * 0.7 } else { 0. };
                let small = (k + f * if stairs { 0. } else { 1. }) % 3. == 1.;
                let (w, t) = if small { (1.1, 0.5) } else { (1.9, 1.25) };
                let y1 = y + if small { 0.3 } else { 0. };
                if villa.is_some() {
                    reveals.push([u, y1 - base, w, t]);
                }
                box_(Mat::PAINT, u, -0.05, y1, w + 0.16, 0.1, t + 0.16, 0xdadbd6);
                box_(Mat::BASE, u, -0.09, y1, w, 0.06, t, 0x3e4a4e);
                if !small {
                    box_(Mat::PAINT, u, -0.13, y, 0.07, 0.04, t, 0xdadbd6);
                }
            }
            // Side windows, seen before and after passing the house.
            for e in [-1., 1.] {
                box_(Mat::BASE, e * (h.along / 2. + 0.02), h.deep * 0.45, y, 0.08, 1.5, 1.1, 0x46535a);
            }
            if rng.next() < 0.4 {
                let u = (rng.next() - 0.5) * h.along * 0.6;
                box_(Mat::BASE, u, -0.22, y - 1.05, 0.85, 0.34, 0.6, 0xd2d3cc);
            }
        }
        if stairs {
            box_(Mat::BASE, 0., -0.06, (base + 1. + top) / 2., 2.2, 0.12, top - base - 1.2, 0x9fb4b8);
        }
        if let Some(villa) = &villa {
            villa.walls(b, &reveals);
        }
    }
}
