//! src/scene/stations/arex-halls.ts
use super::arex_hall_cheongna::cheongna_hall;
use super::arex_hall_geomam::geomam_hall;
use super::arex_hall_gyeyang::gyeyang_hall;
use super::arex_hall_unseo::unseo_hall;
use super::arex_hall_yeongjong::yeongjong_hall;
use super::arex_parts::Shed;
use super::arex_ramp::yeongjong_ramp;
use super::arex_unseo_plaza::unseo_plaza;
use crate::course::Course;
use crate::js;
use crate::scene::way::gap_at;

/// Station buildings outside the platforms. Offsets are for the airport-bound course.
pub fn hall(s: &Shed, lo: f64, hi: f64) {
    match &*s.st.stop.code {
        "A06" => gyeyang_hall(s),
        "A07" => geomam_hall(s),
        "A071" => cheongna_hall(&Shed { anchor: Some(13.6), ..*s }, lo),
        "A08" => {
            unseo_hall(s, hi);
            unseo_plaza(s);
        }
        // The headhouse stands apart from the tracks at its surveyed position.
        "A072" => {
            let site = Shed { anchor: Some(3.4), ..*s };
            yeongjong_hall(&site);
            yeongjong_ramp(&site);
        }
        _ => {}
    }
}

/// Off the shared map the played course is on an outer platform track, and only
/// the far one of the map falls outside the drawn station.
/// The station draws its own loops round the outside of both islands, so those
/// of the map would repeat them a few metres away.
pub fn arex_mapped_siding(c: &Course, x: f64, z: f64) -> bool {
    if c.line.code != "Ke" {
        return false;
    }
    c.stations.iter().filter(|s| matches!(&*s.stop.code, "A07" | "A072")).any(|s| {
        let p = c.frame(s.d);
        let u = x - p.x;
        let v = z - p.z;
        if js::abs(u) > 400. || js::abs(v) > 400. {
            return false;
        }
        let t = u * p.dx + v * p.dz;
        if js::abs(t) > 330. {
            return false;
        }
        let q = c.frame(s.d + t);
        let side = (q.dx * (z - q.z) - q.dz * (x - q.x)) * c.layout_sign(s.d + t);
        if !crate::seoul::map::on("Ke") {
            return s.siding.as_deref() == Some("outer") && side < -2.6 && side > -16.;
        }
        let beyond = js::max(-side, side - gap_at(c, s.d + t));
        beyond > 2.6 && beyond < 16.
    })
}
