//! src/scene/stations/arex.ts
use super::arex_cheongna::{cheongna_bars, cheongna_roof};
use super::arex_fences::outer_fences;
use super::arex_geomam::{geomam_height, geomam_roof};
use super::arex_gyeyang::{gyeyang_height, gyeyang_roof};
use super::arex_halls::hall;
use super::arex_parts::{Shed, ends, paving};
use super::arex_unseo::{unseo_height, unseo_roof};
use super::arex_yeongjong::yeongjong_roof;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::open_station::{lay_deck, well_centre};
use crate::scene::catenary::{FLIGHT_ROOM, support, support_beside, supports_on, suspension};
use crate::scene::geometry::*;
use crate::scene::props::placing::platform::arex::furnish;
use crate::scene::way::{gap_at, siding_at};

/// The five surface stations of the airport railway have their own sheds.
pub fn arex_surface(c: &Course, st: &Platform) -> bool {
    c.line.code == "Ke" && matches!(&*st.stop.code, "A06" | "A07" | "A071" | "A072" | "A08")
}

pub fn arex_station(site: &Shed, mut stairs: impl FnMut(f64, f64)) {
    // With sidings the station hands over the width of one island and its two
    // tracks. The roofs span all four tracks, so take the full distance.
    let c = &site.b.course;
    let gap = gap_at(c, site.st.d);
    let s = &Shed { gap, ..*site };
    let &Shed { b, st, aprons, a, z, .. } = s;
    let code = &*st.stop.code;
    let siding = if st.siding.is_some() { siding_at(c, st.d) } else { 0. };
    let mut roads = vec![0., gap];
    if js::truthy(siding) {
        roads.extend([siding, gap - siding]);
    }
    let lo = js::min_of(roads.iter().map(|x| x - 2.36).chain(aprons.iter().map(|p| p.left)));
    let hi = gap - lo;
    ends(s);
    let barred = code == "A071" && !WEB_LOOK;
    if barred {
        cheongna_bars(s);
    }
    paving(s, if barred { 0. } else if code == "A072" { 26. } else { 8.6 }, if code == "A07" { 0x55575a } else if code == "A08" { 0x3c4044 } else { 0x6b6c6c });
    lay_deck(b, st, aprons, a, z, lo + 0.06, hi - 0.06, 0x767771);
    // Opening for the stairs up to the concourse above the tracks.
    let hole = if c.dir > 0. { [st.d - 5.6, st.d + 12.] } else { [st.d - 12., st.d + 5.6] };
    match code {
        "A06" => gyeyang_roof(s),
        "A07" => geomam_roof(s),
        "A08" => unseo_roof(s),
        "A071" => aprons.iter().for_each(|p| cheongna_roof(s, p, hole)),
        _ => aprons.iter().for_each(|p| yeongjong_roof(s, p, hole)),
    }
    let platforms: Vec<_> = aprons.iter().map(|p| [p.left, p.right, p.fence]).collect();
    furnish(b, st, [a, z], &platforms, s.f);
    let top = match code {
        "A07" => 4.8,
        "A071" | "A072" => 5.4,
        _ => 6.6,
    };
    for p in aprons {
        stairs(well_centre(c, st, p.left, p.right), top);
    }
    hall(s, lo, hi);
    outer_fences(b, st, [lo, hi], [a, z]);
    // Underside of the arched roofs above a rail, for the wire supports.
    let roof: Option<fn(&Shed, f64) -> f64> = match code {
        "A06" => Some(gyeyang_height),
        "A07" => Some(geomam_height),
        "A08" => Some(unseo_height),
        _ => None,
    };
    supports_on(&b.course, a, z, |d, _| {
        let Some(roof) = roof else {
            // The beam would cross the flight at the height of a head. There the
            // roads on either side of an island get a portal of their own.
            if !WEB_LOOK && d > hole[0] && d < hole[1] {
                let mids: Vec<_> = aprons.iter().map(|p| (p.left + p.right) / 2.).collect();
                let free = js::min_of(aprons.iter().map(|p| js::max(FLIGHT_ROOM, js::min(2.7, (p.right - p.left) / 2. - 1.5))));
                return support_beside(b, d, &roads, lo - 2.61, hi + 2.61, &mids, free);
            }
            return support(b, d, &roads, lo - 2.61, hi + 2.61);
        };
        // Drop tubes hang from a channel fixed to the ribs of the roof.
        let top = 6.32;
        let span = js::max_of(roads.iter().copied()) - js::min_of(roads.iter().copied()) + 3.4;
        b.box_(Mat::STEEL, d, (roads[0] + gap) / 2., top, span, 0.123, 0.24, 0xa9aeae);
        for &x in &roads {
            let y = roof(s, x) - 0.15;
            b.box_(Mat::STEEL, d, x, (top + y) / 2., 0.09, y - top, 0.11, 0xb4b9b8);
            suspension(b, d, x, if x < gap / 2. { -1. } else { 1. }, top, None);
        }
    });
}
