//! src/scene/tunnel-links.ts
//!
//! Crossovers inside the tunnels of the Goldline and Line 9, and one in the
//! open at Gyeyang.
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::incheon2_track::{link_bed, slab_line, switch_rail};
use crate::scene::nine_loop::{loop_axes, loop_bearer};
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::turnout::{junction, rail_centre};
use crate::scene::way::gap_at;

/// A road between two others, along `axis` from `start` to `end`.
pub struct TunnelLink<'a> {
    pub start: f64,
    pub end: f64,
    pub main: Box<dyn Fn(f64) -> f64 + 'a>,
    pub other: Box<dyn Fn(f64) -> f64 + 'a>,
    pub axis: Box<dyn Fn(f64) -> f64 + 'a>,
    pub low: f64,
    pub high: f64,
}
/// A crossover between the two running roads. `road` is the direction of
/// travel of the road it leaves at `start`; it joins the other one at `end`.
pub fn tunnel_link(c: &Course, start: f64, end: f64, road: f64) -> TunnelLink<'_> {
    let main = move |d: f64| if c.dir == road { 0. } else { gap_at(c, d) };
    let other = move |d: f64| gap_at(c, d) - main(d);
    let axis = move |d: f64| {
        let t = js::min(1., js::max(0., (d - start) / (end - start)));
        main(d) + (other(d) - main(d)) * t * t * (3. - 2. * t)
    };
    TunnelLink {
        start,
        end,
        main: Box::new(main),
        other: Box::new(other),
        axis: Box::new(axis),
        low: js::min(start, end),
        high: js::max(start, end),
    }
}
/// Timber bearers on a slab.
pub const TIMBER: u32 = 0x6d5a49;
/// Rails, blades and bearers of a road that joins `main` to `other`. A stub
/// has blades at its start only.
pub fn draw_link(b: &Batch, a: f64, z: f64, link: &TunnelLink, stub: bool, bearer: u32) {
    let &TunnelLink { start, end, ref main, ref other, ref axis, low, high } = link;
    let w = rail_centre(b.course.line.train.gauge);
    if start >= a && start < z {
        junction(b, start, end, main, axis);
    }
    if !stub && end >= a && end < z {
        junction(b, end, start, other, axis);
    }
    // The blades take over where the heads would run into the main rails.
    let from = js::max(a, low + 4.);
    let to = js::min(z, high - 4.);
    if to > from {
        for x in [-w, w] {
            b.sweep_with(
                Mat::STEEL,
                from,
                to,
                &[
                    P(x - 0.061, -0.157),
                    P(x - 0.031, -0.09),
                    P(x - 0.031, -0.02),
                    P(x + 0.031, -0.02),
                    P(x + 0.031, -0.09),
                    P(x + 0.061, -0.157),
                ],
                0x86563b,
                1.,
                1.,
                Sweep { shift: Some(axis), banked: true, ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                from,
                to,
                &[P(x - 0.034, -0.02), P(x - 0.033, -0.002), P(x + 0.033, -0.002), P(x + 0.034, -0.02)],
                0xb5aca0,
                1.,
                1.,
                Sweep { shift: Some(axis), banked: true, ..Default::default() },
            );
        }
    }
    if slab_line(b.course.as_ref()) {
        return link_bed(b, js::max(a, low), js::min(z, high), axis);
    }
    // Long bearers lie across the bed under the whole link.
    for d in js::upto(js::ceil(js::max(a, low) / 0.625) * 0.625, js::min(z, high), 0.625) {
        let x = axis(d);
        let near = if js::abs(x - main(d)) < js::abs(x - other(d)) { main(d) } else { other(d) };
        b.box_(Mat::SLEEPER, d, (x + near) / 2., -0.263, js::abs(x - near) + 2.4, 0.23, 0.24, bearer);
    }
}
// Line 9, rear view of WzyIQzoJ_NM. At 5:42 a crossover leaves the road for
// Gaehwa just east of Eonju; at 0:33 and 0:36 the point machines of both roads
// lie at both ends of the pair west of Sports Complex. Metres run from the
// station towards VHS Medical Center, timed against the platforms.
// OSM ways 379091161 and 650568201 give the ones west of Sinnonhyeon and of
// VHS Medical Center, between the points of the third road there.
const NINE: [(&str, f64, f64); 5] =
    [("925", -167., -205.), ("926", 105., 155.), ("930", -205., -255.), ("930", -255., -205.), ("938", -316., -373.)];
pub fn line_nine_links(c: &Course) -> Vec<TunnelLink<'_>> {
    if !c.line.code.starts_with("K9") {
        return vec![];
    }
    let link = |&(code, start, end): &(&str, f64, f64)| {
        let s = c.stations.iter().find(|v| v.stop.code == code)?;
        Some(tunnel_link(c, s.d + c.dir * start, s.d + c.dir * end, -1.))
    };
    NINE.iter().filter_map(link).collect()
}
/// Whether the long bearers of a turnout of Line 9 already carry the road at
/// `x`, between `a` and `z`.
pub fn nine_bearers(c: &Course, a: f64, z: f64) -> impl Fn(f64, f64) -> bool + '_ {
    let mut links = if WEB_LOOK { vec![] } else { line_nine_links(c) };
    links.retain(|l| l.high > a && l.low < z);
    let loops = !WEB_LOOK && c.line.code.starts_with("K9");
    move |d, x| {
        let under = |l: &TunnelLink| {
            let (axis, main, other) = ((l.axis)(d), (l.main)(d), (l.other)(d));
            let near = if js::abs(axis - main) < js::abs(axis - other) { main } else { other };
            d >= l.low && d <= l.high && js::abs(near - x) < 0.01
        };
        links.iter().any(under) || loops && loop_bearer(c, d, x)
    }
}
// Gyeyang on the airport railway. In Commons photos 54219624992 and
// 54219624927 (2024-04-07) a crossover leaves the airport-bound road just off
// the platform and joins the Seoul-bound one, whose train comes in with its
// headlights lit. Distances are estimated from the length of the train.
// The others are OSM ways 717933089 and 1212198787 at Seoul Station, 226245406
// at Gyeyang, 227332891 beyond Geomam, 627050955 at Yeongjong, 627050966,
// 627050967, 627050972 and 627050973 at Terminal 1 and 627050981 before
// Terminal 2. The pair at Seoul is drawn longer than mapped, and the one at
// Yeongjong lies just clear of the points of the passing loops. Metres run
// from the station towards Terminal 2.
const AREX: [(&str, f64, f64, f64); 11] = [
    ("A01", 210., 250., 1.),
    ("A01", 252., 292., -1.),
    ("A06", -116., -195., 1.),
    ("A06", 81., 131., 1.),
    ("A07", 1010., 1065., -1.),
    ("A072", -228., -277., -1.),
    ("A10", -228., -178., 1.),
    ("A10", -228., -178., -1.),
    ("A10", 246., 293., 1.),
    ("A10", 246., 293., -1.),
    ("A11", -399., -486., -1.),
];
// Incheon Line 2. The one before Incheon Grand Park is OSM way 1054178852 and shows at
// D0nF5q4J4-s 2970-2973 s. The one outside Geomdan Oryu is not on the map: the same film
// has it at 90-93 s, leaving the road for Wanggil about 10 m past the roof (read against
// the rail gauge, est.) and joining the other one. Its length is that of the mapped one.
// Neither is the one before Unyeon: at 3108-3117 s it leaves the road for Unyeon some 23 m before
// the bore, read against the gauge and the width of the mouth, and joins the other one inside.
// Its end is an estimate.
// Metres run from the station towards Unyeon.
const INCHEON2: [(&str, f64, f64, f64); 3] = [("I201", 35., 82., 1.), ("I226", -148., -101., 1.), ("I227", -171., -111., 1.)];
pub fn open_links(c: &Course) -> Vec<TunnelLink<'_>> {
    let rows = match c.line.code.as_str() {
        "Ke" => &AREX[..],
        "Kb" if !WEB_LOOK => &INCHEON2[..],
        _ => return vec![],
    };
    let link = |&(code, start, end, road): &(&str, f64, f64, f64)| {
        let s = c.stations.iter().find(|v| v.stop.code == code)?;
        Some(tunnel_link(c, s.d + c.dir * start, s.d + c.dir * end, road))
    };
    rows.iter().filter_map(link).collect()
}
pub fn draw_open_links(b: &Batch, a: f64, z: f64) {
    if slab_line(b.course.as_ref()) && !WEB_LOOK {
        switch_rail(b, a, z);
    }
    for l in open_links(&b.course).iter().filter(|l| l.high > a && l.low < z) {
        draw_link(b, a, z, l, false, if b.course.tunnel(l.low) { TIMBER } else { 0x9a9287 });
    }
}
/// Offsets of the links at `d`, for the sound of the points.
pub fn link_axes(c: &Course, d: f64) -> Vec<f64> {
    let on = |l: &&TunnelLink| d >= l.low && d <= l.high;
    let mut axes: Vec<f64> = line_nine_links(c).iter().chain(&open_links(c)).filter(on).map(|l| (l.axis)(d)).collect();
    axes.extend(loop_axes(c, d));
    axes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::Database;

    /// The crossovers of Incheon Line 2 lie clear of the platforms, lead from one road to the
    /// other without a kink and are the same in both directions.
    #[test]
    fn the_crossovers_of_incheon_2_join_the_two_roads() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = vec![];
        for c in data.trunk("Kb") {
            let links = open_links(&c);
            assert_eq!(links.len(), 3, "{:+}", c.dir);
            for l in &links {
                let st = c.nearest(l.low);
                assert!([l.low, l.high].iter().all(|d| js::abs(d - st.d) > st.half + 7.), "{}: on the platform", st.stop.name);
                let covered = [l.start, l.end].map(|d| c.tunnel(d));
                assert_eq!(covered, [false, st.stop.code == "I227"], "{}: in a tunnel", st.stop.name);
                assert!(js::abs((l.axis)(l.start) - (l.main)(l.start)) < 0.001 && js::abs((l.axis)(l.end) - (l.other)(l.end)) < 0.001);
                for d in js::through(l.low + 1., l.high, 1.) {
                    assert!(js::abs((l.axis)(d) - (l.axis)(d - 1.)) < 0.2, "{} {d}", st.stop.name);
                }
                let p = c.place(l.start, (l.main)(l.start) * c.layout_sign(l.start), 0.);
                seen.push((st.stop.code.clone(), p));
            }
        }
        for (code, p) in &seen {
            for (_, q) in seen.iter().filter(|s| s.0 == *code) {
                assert!((p.x - q.x).hypot(p.z - q.z) < 0.5, "{code}: {p:?} {q:?}");
            }
        }
    }
}
