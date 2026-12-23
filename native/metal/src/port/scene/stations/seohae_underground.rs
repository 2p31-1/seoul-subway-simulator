//! src/scene/stations/seohae-underground.ts
//!
//! The underground stations of the Seohae Line share one fit-out: white enamel
//! panels on a black skirting, a smooth hood that ends in an unbroken light
//! band, round downlights and diffusers in a white ceiling and dark stone bands
//! across the floor. Gimpo Airport and Bucheon Stadium, finished five years
//! later, have grey panels and single ceiling lights instead of the band.
//! Wonjong has two islands and its own fit-out. Dimensions are estimates.
use super::fit_out::*;
use super::wonjong::wonjong_interior;
use crate::course::{Course, Platform};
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
const GREY: Plan = Plan {
    color: Some(0x9c9c99),
    lamps: &[(Lamp::Long, 1.7, 2.8), (Lamp::Disc, 2.7, 2.8), (Lamp::Long, 4.5, 2.8)],
    ..USUAL
};
pub fn seohae_underground(c: &Course, st: &Platform) -> Option<Interior> {
    if c.line.code != "Ki" || st.outside {
        return None;
    }
    let code = &*st.stop.code;
    if st.layout.as_deref() != Some("side") {
        return (code == "S14").then_some(Interior::Wonjong);
    }
    let enamel = |color, base| Some(Post { base: Some(base), ..Post::new(Kind::Enamel, color) });
    Some(Interior::Usual(match code {
        "S13" => Plan { posts: enamel(0x989a99, 0x8f9191), ..GREY },
        "S15" => Plan { posts: Some(Post::new(Kind::Panel, 0xdcd7d2)), ..GREY },
        "S16" => Plan { dado: Some((0.78, 0x5a5b5e)), ..USUAL },
        "S20" => Plan { posts: Some(Post::new(Kind::Panel, 0xdfdcd9)), ..USUAL },
        "S22" => Plan { posts: enamel(0xe4e3e1, 0x969792), ..USUAL },
        "S24" => Plan { posts: enamel(0xe2e1de, 0x969792), ..USUAL },
        "S26" => Plan { dado: Some((0.78, 0xb4b2af)), lane: Some(1.75), ..USUAL },
        "S17" | "S18" | "S19" | "S23" | "S25" | "S27" | "S28" => USUAL,
        _ => return None,
    }))
}

/// Distance of both banks of stairs from the centre of the platform.
pub const SEOHAE_BANK: f64 = 25.;
const COVE: Style = Style {
    hood: Hood::Cove,
    bank: SEOHAE_BANK,
    partition: true,
    plaque: Plaque { at: &[-40.4, -8.4, 8.4, 40.4], w: 4.4, h: 0.66, y: 1.9, back: None, tall: false },
    maps: &[0.],
    seats: &[-40.4, -8.4, 5.4, 8.4, 40.4],
    ads: &[-3.1, 3.1],
    fire: &[-11.7, 11.7],
    vend: &[],
    doors: &[-43.6, 43.6],
    signs: Boards {
        platform: &[-39., -5.6, 5.6, 39.],
        exit: &[-11.2, 11.2],
        led: &[-41.5, -2., 2.4, 41.5],
        dark: 0x1c2550,
        width: 2.3,
    },
};
const FLAT: Style = Style { hood: Hood::Flat, partition: false, ..COVE };
#[allow(clippy::too_many_arguments)]
pub fn seohae_interior(
    b: &Batch, st: &Platform, interior: &Interior, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, y: f64,
) {
    match interior {
        Interior::Wonjong => wonjong_interior(b, st, aprons, labels, a, z, f, y),
        Interior::Usual(plan) => {
            let flat = matches!(&*st.stop.code, "S13" | "S15");
            fit_out(b, st, aprons, labels, a, z, f, y, plan, if flat { &FLAT } else { &COVE });
        }
    }
}
