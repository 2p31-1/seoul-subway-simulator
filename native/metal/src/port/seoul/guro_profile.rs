//! src/seoul/guro-profile.ts
use super::network::{Legs, Route};
use super::map::SHUTTLE_STOP;
use super::map::l1::{SOUTH_TURN, SOUTH_TURN_FAST};
use super::service::Booking;
use crate::course::TrackStop;
use crate::lines::{Dir, Line};

/// In the K1 timetable index 44 is Guro. Include only locals working
/// to/from the west. A Yongsan shuttle also has Guro as its terminus.
pub fn guro_local(booking: Option<&Booking>) -> bool {
    let Some(run) = booking.map(|b| &b.run) else { return false };
    let end = if run.dir == 1. { run.calls.first() } else { run.calls.last() };
    run.key == "K1" && run.type_ == "일반" && end.is_some_and(|c| c.station == 44.)
}

/// The centre pair runs through both Guil and Gaebong without a crossover
/// between them. Join the local routes at the Oryu-dong end of Gaebong
/// using the two diagonals of OSM 311725643 and 311725653.
/// The forward and the return legs.
pub fn guro_alignment(base: &Route) -> [Legs; 2] {
    let gaebong = base.stops.iter().position(|s| s.code == "143").expect("no Gaebong");
    let merge = |legs: &Legs, back: bool| {
        let (first, fast) = &base.fast.as_ref().expect("no express roads")[back as usize];
        let first = *first;
        let j = if back { legs.len() - gaebong - 1 } else { gaebong };
        let local = legs[j].iter().copied().filter(|p| p[0] < -11377.);
        let express = fast[j - first].iter().copied().filter(|p| p[0] > -11377.);
        let mut result = legs.clone();
        if back {
            result[j] = local.chain([[-11377.2, 7832.1]]).chain(express).collect();
            result.splice(j + 1..first + fast.len(), fast[j - first + 1..].iter().cloned());
        } else {
            result[j] = express.chain([[-11374.7, 7840.2]]).chain(local).collect();
            result.splice(first..j, fast[..j - first].iter().cloned());
        }
        result
    };
    [merge(&base.forward, false), merge(&base.back, true)]
}

// OSM layer tags establish the order of the crossings. Deck elevations,
// vertical curves and approach lengths are estimates in game coordinates.
const LOW: f64 = 17.5;
const HIGH: f64 = 26.3;
pub fn fit_guro_profile(line: &Line, dir: Dir, stops: &mut [TrackStop], profile: &mut Vec<[f64; 3]>, fast: bool, kind: Option<&str>) {
    let at = |stops: &[TrackStop], code: &str| stops.iter().position(|s| line.stops[s.i].code == code);
    let Some(guro) = at(stops, "141") else { return };
    let guil = at(stops, "142");
    let shuttle = line.code == "K1G";
    // Those of the Gyeongbu line that begin or end here have the platforms and
    // the roads of the shuttle, from the stop of the long trains.
    let turn = matches!(kind, Some(SOUTH_TURN | SOUTH_TURN_FAST));
    let main = kind == Some("서울 급행");
    let inner = matches!(kind, Some("일반·급행선" | "구로 착발")) || guil.is_some() && fast;
    let down = dir == 1.;
    let pick = |a: u32, b: u32| if down { a } else { b };
    // OSM 311747051/052/054/055/057. The four-car Gwangmyeong markers
    // sit closer to the south end than the long-formation stop positions.
    let face = if shuttle || turn {
        pick(9, 5)
    } else if inner {
        pick(8, 6)
    } else if guil.is_some() {
        pick(4, 2)
    } else {
        pick(3, 1)
    };
    let guro = &mut stops[guro];
    guro.platform = (!main).then(|| face.to_string());
    guro.side = if face % 2 == 1 { dir } else { -dir };
    guro.layout = Some(if face == 1 { "side" } else { "island" }.into());
    guro.width = Some(if face == 1 { 5.8 } else { 7.2 });
    if shuttle {
        guro.reach = Some([168., 42.]);
    }
    let origin = guro.d;
    fn set(profile: &mut [[f64; 3]], d: f64, y: f64) {
        profile.iter_mut().find(|p| p[0] == d).expect("no level at the station")[1] = y;
    }
    set(profile, origin, 21.9);
    let ahead = if turn { SHUTTLE_STOP } else { 0. };
    let mut points = |list: &[(f64, f64)]| profile.extend(list.iter().map(|(u, y)| [origin + dir * u, *y, 0.]));
    // Every road is level along the platforms and as far as the yard is laid.
    if line.shared {
        points(&[(145., 21.9)]);
    }
    if let Some(guil) = guil {
        // On the Anyangcheon crossing only the Incheon-bound local climbs
        // from way 314992663 onto 311725617. The three lower tracks use
        // 311725670, 311725620 and 311725621. Heights are shared both ways.
        let upper = down && !inner;
        let guil = &mut stops[guil];
        guil.platform = Some(if inner { pick(3, 2) } else { pick(4, 1) }.to_string());
        guil.side = if inner { 1. } else { -1. };
        guil.siding = Some(if inner { "bypass" } else { "through" }.into());
        guil.layout = Some(if inner { "island" } else { "side" }.into());
        let deck = if upper { HIGH } else { LOW };
        points(&[(345., LOW)]);
        if upper {
            points(&[(620., LOW), (1000., HIGH)]);
        }
        set(profile, guil.d, deck);
        profile.push([guil.d + dir * 500., deck, 0.]);
    } else if main {
        // The through mains cross under both outbound viaducts.
        points(&[(400., LOW), (970., LOW), (1450., 20.5)]);
    } else if inner {
        // Yongsan–Guro short workings share the inner Gyeongin lead right
        // through the station, even when listed under K1S and K1D.
        points(&[(345., LOW), (620., LOW)]);
    } else if down {
        // 311725666 spans both Gyeongin pairs. The Gwangmyeong road
        // 311747037 joins it south of the flyover, from a different marker.
        if shuttle || turn {
            points(&[(447. + ahead, 20.5), (745. + ahead, HIGH), (1353. + ahead, HIGH)]);
        } else {
            points(&[(345., HIGH), (550., HIGH), (780., 28.), (835., 28.), (1462., HIGH)]);
        }
        let next = at(stops, "P142").expect("no Gasan Digital Complex");
        profile.push([stops[next].d - dir * 400., 20.5, 0.]);
    } else {
        // 311725637 descends after crossing the Gyeongin express pair to
        // pass underneath 311725666, while 311725639 stays up much longer.
        if shuttle || turn {
            points(&[(300. + ahead, HIGH), (410. + ahead, HIGH), (710. + ahead, 19.2), (755. + ahead, 19.2), (1060. + ahead, 20.5)]);
        } else {
            points(&[(345., HIGH), (865., HIGH), (1148., 20.5)]);
        }
    }
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
