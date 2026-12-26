//! src/scene/stations/seohae-underground.ts
//!
//! The underground stations of the Seohae Line share one fit-out: white enamel
//! panels on a black skirting, a smooth hood that ends in an unbroken light
//! band, round downlights and diffusers in a white ceiling and dark stone bands
//! across the floor. Gimpo Airport and Bucheon Stadium, finished five years
//! later, have grey panels and single ceiling lights instead of the band.
//! Wall photographs from Sosa to Wonsi show no advert frames (389, 3351, 7102).
//! Wonjong has two islands and its own fit-out. Dimensions are estimates.
use super::fit_out::*;
use super::wonjong::wonjong_interior;
use crate::course::{Course, Platform};
use crate::material::WEB_LOOK;
use crate::scene::geometry::Batch;
use crate::scene::open_station::Apron;
use crate::scene::signs::Signs;

#[derive(Clone, Copy)]
pub enum Interior {
    Usual(Plan),
    Wonjong,
}
const USUAL: Plan = Plan {
    color: Some(0xe1ded9),
    lamps: &[(Lamp::Disc, 2.05, 2.1), (Lamp::Disc, 2.85, 2.8), (Lamp::Disc, 4.7, 2.1)],
    floor: Some(Floor::Bands),
    ..PLAN
};
/// Guide line past the stairs (6632, 6633; 6628, 7160, 7175; 7092, 29470, 45615).
const GUIDE: Option<f64> = if WEB_LOOK { None } else { Some(1.75) };
const GREY: Plan = Plan {
    // Round air outlets (5779, 6638, 4369, 7458, 46555, 46556, 46557, 46558).
    cowls: !WEB_LOOK,
    color: Some(0x9c9c99),
    lamps: &[(Lamp::Long, 1.7, 2.8), (Lamp::Disc, 2.7, 2.8), (Lamp::Long, 4.5, 2.8)],
    ..USUAL
};
pub fn seohae_underground(c: &Course, st: &Platform) -> Option<Interior> {
    if c.line.code != "Ki" || st.outside {
        return None;
    }
    let code = &*st.stop.code;
    if code == "S14" {
        return Some(Interior::Wonjong);
    }
    if st.layout.as_deref() != Some("side") {
        return None;
    }
    let enamel = |color, base| Some(Post { base: Some(base), ..Post::new(Kind::Enamel, color) });
    Some(Interior::Usual(match code {
        "S13" => Plan { stripes: if WEB_LOOK { &[] } else { &[(0.13, 0.75, 0xdad8d3)] }, posts: enamel(0x989a99, 0xaaadad), ..GREY },
        // Only the lowest row of panels is white (#2894, #5778).
        "S15" => Plan { color: Some(0xa9a9a6), stripes: &[(0.13, 0.75, 0xdad8d3)], posts: Some(Post::new(Kind::Panel, if WEB_LOOK { 0xdcd7d2 } else { 0xa9a9a6 })), lane: GUIDE, ..GREY },
        "S16" => Plan { dado: Some((0.78, 0x5a5b5e)), lane: GUIDE, ..USUAL },
        "S20" => Plan { posts: Some(Post::new(Kind::Panel, 0xdfdcd9)), ..USUAL },
        "S22" => Plan { posts: enamel(0xe4e3e1, 0xb4b7b6), ..USUAL },
        "S24" => Plan { posts: enamel(0xe2e1de, 0xb4b7b6), ..USUAL },
        "S26" => Plan { dado: Some((0.78, 0xb4b2af)), lane: Some(1.75), strip: if WEB_LOOK { None } else { Some(0xe0a51c) }, ..USUAL },
        "S17" | "S25" => Plan { atlas: true, ..USUAL },
        "S27" => Plan { atlas: true, strip: Some(0xd18a2c), ..USUAL },
        // Broad white columns stand near the stairs only (7094, 513), none along the
        // rest of the platform (7092, 7098). Which end they are at is not known.
        "S19" => Plan {
            lane: GUIDE,
            posts: if WEB_LOOK { None } else { Some(Post { base: Some(0xb4b7b6), few: true, ..Post::new(Kind::Enamel, 0xe4e3e1) }) },
            ..USUAL
        },
        // Two or three of them near the stairs here as well (7129, 7120), none
        // farther along (515).
        "S23" if !WEB_LOOK => Plan { posts: Some(Post { base: Some(0xb4b7b6), few: true, ..Post::new(Kind::Enamel, 0xe4e3e1) }), ..USUAL },
        "S18" | "S23" | "S28" => USUAL,
        _ => return None,
    }))
}

/// Distance of both banks of stairs from the centre of the platform.
pub const SEOHAE_BANK: f64 = 25.;
/// Free width beside the stairs. From Sosa to Wonsi one end of a bank has two
/// escalators (6041, 6042, 211, 6044, 6046) and the other wide stairs with one
/// escalator along the wall (955, 19295, 45628, 212, 6045).
pub fn seohae_lane(code: &str) -> f64 {
    if matches!(code, "S13" | "S15") { FLAT.lane } else { COVE.lane }
}
const COVE: Style = Style {
    hood: Hood::Cove,
    bank: SEOHAE_BANK,
    lane: 2.75,
    mixed: true,
    partition: true,
    plaque: Plaque { at: &[-40.4, -8.4, 8.4, 40.4], w: 4.4, h: 0.66, y: 1.9, back: None, tall: false },
    maps: &[0.],
    seats: &[-40.4, -8.4, 5.4, 8.4, 40.4],
    ads: &[],
    fire: &[-11.7, 11.7],
    vend: &[],
    doors: &[-43.6, 43.6],
    signs: Boards {
        platform: &[-39., -5.6, 5.6, 39.],
        exit: &[-11.2, 11.2],
        led: &[-41.5, -2., 2.4, 41.5],
        dark: 0x1c2550,
        width: 2.3,
        tall: 2.3 * 0.192,
        deep: 0.15,
    },
};
const FLAT: Style = Style { ads: &[-3.1, 3.1], hood: Hood::Flat, lane: 3.5, mixed: false, partition: false, ..COVE };
#[allow(clippy::too_many_arguments)]
pub fn seohae_interior(
    b: &Batch, st: &Platform, interior: &Interior, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, y: f64,
) {
    match interior {
        Interior::Wonjong => wonjong_interior(b, st, aprons, labels, a, z, f, y),
        Interior::Usual(plan) => {
            let flat = seohae_lane(&st.stop.code) == FLAT.lane;
            fit_out(b, st, aprons, labels, a, z, f, y, plan, if flat { &FLAT } else { &COVE });
        }
    }
}
