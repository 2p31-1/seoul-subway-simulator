//! The signal corridor is not a visibility boundary. Keep following the road of
//! each bogie when the local diverges. No timetable calls or signal blocks are
//! created by these projections.
use super::*;
use crate::scene::other_lines::lines_beside;

struct ArcLengths([Option<f64>; 2]);

fn main_length(track: &Main, from: f64, to: f64) -> Option<f64> {
    let mut low = 0.;
    let mut high = 1.5 * (to - from);
    if track.along(from, high)? < to {
        return None;
    }
    for _ in 0..24 {
        let mid = (low + high) * 0.5;
        if track.along(from, mid)? < to { low = mid } else { high = mid }
    }
    Some(high)
}

/// A metre along the player's viaduct need not be a metre along the main below.
/// Use the main's own distance between two fixed time anchors. The carriage
/// pitches already use Main::along. Re-projecting only those pitches left the
/// formation centre jumping at the changes of curvature of the local road.
pub(super) fn centre(c: &Course, path: &Path, d: f64) -> f64 {
    if !c.line.shared || !c.line.code.starts_with("K1") {
        return d;
    }
    let i = usize::from(path.forward * c.dir < 0.);
    let span = |tracks: &[Main; 2], a: f64, b: f64, guro: bool| {
        let from = a.min(b);
        let to = a.max(b);
        if !(from..to).contains(&d) {
            return None;
        }
        // The course memo uses the type as its key. Keep both junctions separate.
        struct Guro(ArcLengths);
        struct Dujeong(ArcLengths);
        let build = || ArcLengths(tracks.each_ref().map(|m| main_length(m, from, to)));
        let lengths = if guro { &c.memo.peek(|| Guro(build())).0 } else { &c.memo.peek(|| Dujeong(build())).0 };
        tracks[i].along(from, (d - from) / (to - from) * lengths.0[i]?)
    };
    if let Some(pair) = guro_mains(c) && let Some(j) = guro_bounds(c)
        && let Some(at) = span(pair, j.a, j.b, true)
    {
        return at;
    }
    if let Some(pair) = mains(c)
        && !path.via_gm && !to_janghang(c, path)
        && let Some(dujeong) = c.stations.iter().find(|s| s.stop.code == "P168")
        && let Some(cheonan) = c.stations.iter().find(|s| s.stop.code == "P169")
        && let Some(at) = span(pair, dujeong.d + 400. * c.dir, cheonan.d, false)
    {
        return at;
    }
    d
}

/// Return the actual crossing of the neighbouring road with this cross section.
/// Between Jungnang and Sangbong the two railways can be 92 m apart. Do not
/// extend one on the player's centreline or assume the higher road has y=0.
fn beside(c: &Course, path: &Path, d: f64, key: &str, anchor: &str) -> Option<[f64; 2]> {
    let other = lines_beside(c).iter().find(|o| o.line.code == key)?;
    let origin = |line: &Course| line.stations.iter().find(|s| s.stop.code == anchor).map(|s| s.d);
    let mut q = origin(other)? + (d - origin(c)?) * c.dir;
    let down = path.forward * c.dir > 0.;
    let f = c.frame(d);
    let point = |q: f64| {
        let (x, y) = if key == "K1S" {
            let [x, y] = open_roads(other, q)?[2 + usize::from(!down)];
            (x, y)
        } else {
            (if down { 0. } else { gap_at(other, q) }, if down { 0. } else { other.beside(q) })
        };
        Some(other.place(q, x * other.layout_sign(q), y))
    };
    for _ in 0..3 {
        let p = point(q)?;
        let gap = (p.x - f.x) * f.dx + (p.z - f.z) * f.dz;
        if gap.abs() < 0.01 {
            break;
        }
        q -= gap * c.dir;
    }
    let p = point(q)?;
    let side = (p.z - f.z) * f.dx - (p.x - f.x) * f.dz;
    Some([f.flat(side) * c.layout_sign(d), p.y - f.y])
}

/// A continuation is available only on the branch travelled by this service.
/// Distance `t` is positive going away from the common track.
pub(super) fn branch_point(roads: &Roads, c: &Course, path: &Path, d: f64) -> Option<[f64; 2]> {
    let along = d * c.dir;
    let direct = || if path.forward > 0. { 0. } else { gap_at(c, d) };
    let main = || if path.forward > 0. { siding_at(c, d) } else { far_siding_at(c, d) };
    let (edge, sign, key, anchor) = match c.line.code.as_str() {
        "K1D" if !path.via_gm => {
            let stop = c.stations.iter().find(|s| s.stop.code == "P157")?;
            // The K1D tracks diverge 367.5 m from Byeongjeom. Both mains continue
            // on K1S, including over the ramp of the returning Seodongtan local.
            (stop.d * c.dir + 300., 1., "K1S", "P157")
        }
        "Kc" if path.kind == IntercityKind::Cheongchun => {
            let west = roads.city?;
            if along < west {
                let yongsan = c.stations.iter().find(|s| s.stop.code == "K110")?.d * c.dir;
                return (along >= yongsan).then(|| [direct(), 0.]);
            }
            (roads.chuncheon?, 1., "Kf", "K119")
        }
        "Kf" if path.kind != IntercityKind::Cheongchun => (roads.jungang?.east, 1., "Kc", "K119"),
        "KfG" if path.kind == IntercityKind::Cheongchun => (roads.jungang?.west, -1., "Kf", "K121"),
        "Kh" => {
            // The last modelled switch is 505 m beyond Bubal. The incoming set
            // must clear it car by car. Continue its approach on the tangent
            // of the dedicated branch, never the other local's platform road.
            let end = roads.jungang?.east;
            let past = along - end;
            if !(0. ..=ends::PAST).contains(&past) {
                return None;
            }
            let axis = |delta: f64| roads.axis(c, path, (end - delta) * c.dir);
            let x = axis(0.01)?;
            let slope = (x - axis(10.01)?) / 10.;
            return Some([x + slope * past, 0.]);
        }
        "KoS" => {
            // Continue on the high-speed through rails at the junction, not
            // the GTX platform road. The separate bores still occlude cars.
            let road = roads.tunnel(path)?;
            let west = road.west - along;
            let east = along - road.east;
            let through = !roads.calls_at_dongtan(path);
            return ((0. ..=ends::PAST).contains(&west)
                || through && (0. ..=SUSEO_CLEAR - 220.).contains(&east))
                .then(|| [main(), 0.]);
        }
        _ => return None,
    };
    let t = (along - edge) * sign;
    if !(0. ..=1200.).contains(&t) {
        return None;
    }
    let other = beside(c, path, d, key, anchor)?;
    if t >= 60. {
        return Some(other);
    }
    let at = if key == "K1S" { d } else { edge * c.dir };
    let x = roads.axis(c, path, at)?;
    let y = roads.level(c, path, at);
    let u = smoothstep(0., 60., t);
    Some([mix(x, other[0], u), mix(y, other[1], u)])
}

/// The two diverging routes cross at Jungnang. At Bubal only the approach
/// tangent is known past the last switch. Never send a car through the local
/// on that projection. Reserve the junction *before* clear_formation finds
/// the first overlapping bogie. This is a placement estimate, not a signal.
fn stop_before(roads: &Roads, sim: &DriveState, path: &Path, half: f64) -> Option<f64> {
    let c = sim.course;
    let edge = roads.jungang?.east * c.dir;
    let along = (sim.position - edge) * c.dir;
    let margin = c.half_train + 6.;
    let from = (along - margin).max(0.);
    let to = (along + margin).min(ends::PAST);
    if from > to {
        return None;
    }
    let down = path.forward * c.dir > 0.;
    let steps = ((to - from) / 2.).ceil().max(1.);
    for i in 0..=steps as usize {
        let u = i as f64 / steps;
        let d = edge + c.dir * if down { mix(from, to, u) } else { mix(to, from, u) };
        if let Some([x, y]) = branch_point(roads, c, path, d)
            && x.abs() < ABREAST && y.abs() < 4.5
        {
            // An outgoing train waits on the common road, an incoming
            // train on the approach behind the occupied part of the branch.
            let limit = if down { edge } else { d };
            return Some(limit - path.forward * (half + BEFORE));
        }
    }
    None
}

/// Follow the timetable until braking distance, then yield and accelerate
/// again from the actual position. Distances are signed in the train's
/// direction, which may be opposite the player's. Keep the same train ID.
pub(super) fn approach(
    roads: &Roads, sim: &DriveState, path: &Path, half: f64, planned: f64, was: Option<Fellow>, dt: f64,
) -> Option<Fellow> {
    if !matches!(&*sim.course.line.code, "Kf" | "Kh") || path.kind == IntercityKind::Cheongchun {
        return None;
    }
    let forward = path.forward;
    let last = was.map_or(planned, |w| w.at);
    let left = stop_before(roads, sim, path, half).map(|stop| (stop - last) * forward);
    if was.is_none() && left.is_none() {
        return None;
    }
    let speed = was.and_then(|w| w.late).map_or_else(|| {
        let clock = intercity_clock(sim);
        let next = IntercityClock { time: clock.time + 0.1, ..clock };
        position_on_day(&path.calls, forward, path.days, next).map_or(PACE, |at| (at - last).abs() / 0.1)
    }, |old| old.v + PULL * dt);
    if was.is_none() && !left.is_some_and(|d| (0. ..=speed * speed / 1.2 + speed * dt).contains(&d)) {
        return None;
    }
    let room = left.unwrap_or(f64::INFINITY).max(0.);
    // 0.6 m/s², as on the high-speed link. The step uses the mean
    // velocity during braking, so a short last step cannot overshoot.
    let allowed = js::sqrt(1.2 * room);
    let v = speed.min(allowed);
    let run = if speed < allowed {
        v * dt
    } else if allowed <= 0.6 * dt {
        room
    } else {
        (v - 0.3 * dt) * dt
    };
    if was.is_some() && planned.is_finite() && (planned - last) * forward <= run {
        return None;
    }
    let at = if was.is_some() { last + forward * run.min(room) } else { last };
    Some(Fellow { at, least: None, late: Some(Late { v, waits: left.is_some() }) })
}
