//! Steel steps from the ends of elevated Line 2 platforms down to the level of the
//! track. The viaduct ends 2.7 m from the track, where no steps fit beside the
//! masts. For the length of the steps its wall is left out here, and a piece of deck
//! with a wall of its own goes round them. The pictures show the steps and a deck
//! that is wider there than behind. All metres are estimates.
use super::*;

struct Deck {
    stop: &'static str,
    /// At the end towards the last stop of the line, or towards the first.
    last: bool,
    /// On the platform of the inner circle, whose numbers rise, or of the outer.
    inner: bool,
}
/// The steps are where the trains of the platform come in. Gangbyeon: from the window of
/// a train of the inner circle and from its platform the other one (#8320, #8031), and
/// towards Guui (#54515). Jamsillaru: towards Gangbyeon (#54495) and Jamsil (#8323).
/// Daerim: towards Guro Digital Complex (#54453).
static DECKS: [Deck; 5] = [
    Deck { stop: "214", last: true, inner: false },
    Deck { stop: "214", last: false, inner: true },
    Deck { stop: "215", last: true, inner: false },
    Deck { stop: "215", last: false, inner: true },
    Deck { stop: "233", last: false, inner: true },
];
/// Along the track, from the end of the platform. At Daerim the deck goes on to where the
/// cast wall of the tables begins (`seoul/noise.rs`), as the wall round the steps runs on
/// into it in the picture. A shorter one would leave a piece of the low wall between them,
/// which the wall back from the deck misses by a third of a metre.
fn long(stop: &str) -> f64 {
    if stop == "233" { 6. } else { 3.6 }
}
/// From the track to the middle of the steps. Their near side is 2.83 m from it, behind
/// the footings of the masts, which reach 2.77 m.
const STEPS: f64 = 3.3;
/// The slab of the viaduct and its wall, from the track.
const SLAB: f64 = 2.73;
const WALL: f64 = 2.48;
const EDGE: f64 = 4.15;
const THICK: f64 = 0.23;
/// Above the rail, as the slab and the wall of the viaduct (`way.rs`).
const TOP: f64 = -0.35;
const HIGH: f64 = 0.83;
const CONCRETE: u32 = 0xdadbd7;
const RAIL: u32 = 0xbec6c6;
/// The cast wall towards Guro Digital Complex, `cableCast` of `seoul/noise.rs`: the inner
/// face of its plinth from the track, which is nearer than its slab and its coping, its
/// height and colour.
const CAST: (f64, f64, u32) = (2.99, 1.76, 0xa89d8c);

/// `false` leaves the wall of the viaduct closed at Daerim, without the steps.
const DAERIM: bool = true;
fn found(c: &Course, stop: &str, way: f64, inner: bool) -> bool {
    if !DAERIM && stop == "233" {
        return false;
    }
    !bare() && !WEB_LOOK && c.line.code == "K2" && DECKS.iter().any(|p| p.stop == stop && p.last == (way * c.dir > 0.) && p.inner == inner)
}
/// The parts of the edge from `a` to `z` where the wall of the viaduct stands. `side` is
/// that of the pair of tracks, as in `way.rs`.
pub(crate) fn opened(c: &Course, side: f64, [a, z]: [f64; 2]) -> Vec<[f64; 2]> {
    let mut parts = vec![[a, z]];
    if WEB_LOOK || c.line.code != "K2" {
        return parts;
    }
    for st in &c.stations {
        for way in [-1., 1.] {
            // The track of the course itself is the one away from the other.
            let own = side * gap_at(c, st.d) < 0.;
            if !found(c, &st.stop.code, way, own == (c.dir > 0.)) {
                continue;
            }
            let end = st.d + way * st.half;
            let (from, to) = (js::min(end, end + way * long(&st.stop.code)), js::max(end, end + way * long(&st.stop.code)));
            parts = parts.into_iter().flat_map(|[u, v]| [[u, js::min(v, from)], [js::max(u, to), v]]).filter(|[u, v]| v - u > 1e-6).collect();
        }
    }
    parts
}
/// Draws the deck at the end `way` of a platform and gives the middle of the steps.
pub(super) fn deck(b: &Batch, stop: &str, d: f64, way: f64, [left, right]: [f64; 2]) -> Option<f64> {
    let c = &b.course;
    let (gap, middle) = (gap_at(c, d), (left + right) / 2.);
    let own = js::abs(middle) < js::abs(middle - gap);
    if !found(c, stop, way, own == (c.dir > 0.)) {
        return None;
    }
    let near = if own { 0. } else { gap };
    let out = js::sign(middle - near);
    // Metres from the track, and beyond the platform.
    let x = |u: f64| near + out * u;
    let at = |t: f64| d + way * t;
    let [_, steel] = sky(b);
    let reach = long(stop);
    placed("deck", at(reach / 2.), x((SLAB + EDGE) / 2.));
    // Behind the wall that closes the platform.
    let (from, long) = (0.08, reach - 0.08);
    b.box_(Mat::CEMENT, at(from + long / 2.), x((SLAB + EDGE) / 2.), TOP - 0.2, EDGE - SLAB, 0.4, long, 0xb7b6af);
    for t in [0.7, reach - 0.7] {
        b.box_(Mat::CEMENT, at(t), x((SLAB + EDGE) / 2. - 0.1), TOP - 0.6, EDGE - SLAB - 0.2, 0.4, 0.35, 0xb7b6af);
    }
    // The wall goes round the steps and back to that of the viaduct.
    let (side, back) = (EDGE - THICK / 2., reach - THICK / 2.);
    let cast = stop == "233";
    let (wall, high, color) = if cast { CAST } else { (WALL, HIGH, CONCRETE) };
    let (tall, mid) = (high - TOP, (high + TOP) / 2.);
    b.box_(Mat::CEMENT, at(from + long / 2.), x(side), mid, THICK, tall, long, color);
    let inner = EDGE - THICK;
    b.box_(Mat::CEMENT, at(back), x((wall + inner) / 2.), mid, inner - wall, tall, THICK, color);
    if cast {
        return Some(x(STEPS));
    }
    for y in [1.02, 1.23] {
        b.rod(steel, b.coord(at(from), x(side), y), b.coord(at(back), x(side), y), 0.025, RAIL, 0.);
        b.rod(steel, b.coord(at(back), x(side), y), b.coord(at(back), x(WALL + 0.03), y), 0.025, RAIL, 0.);
    }
    for (t, u) in [(0.2, side), (1.9, side), (back, side), (back, WALL + 0.03)] {
        b.pole(steel, at(t), x(u), 1.03, 0.025, 0.42, 0x6b7073);
    }
    Some(x(STEPS))
}

#[cfg(test)]
mod tests {
    use super::super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::scene::verge::{Barrier, bare_edges, route_barriers, stands_at};
    use crate::seoul::network::{Database, seoul_network};
    use crate::seoul::noise::NoiseRun;

    /// Trains of both directions see the steps at the same ends, behind the masts, and
    /// the wall of the viaduct is open there and nowhere else.
    #[test]
    fn the_wall_is_open_beside_the_steps() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        for (code, many) in [("214", 2_usize), ("215", 2_usize), ("233", 1_usize), ("232", 0_usize)] {
            let mut seen: Vec<Vec<[f64; 2]>> = vec![];
            for dir in [1_f64, -1_f64] {
                let c = courses(&db, "K2", dir)[0].clone();
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st) = (&model.c, &model.st);
                let list = |name: &str| model.things.iter().filter(|p| p.0 == name).map(|p| [p.1, p.2]).collect::<Vec<_>>();
                let (steps, decks) = (list("steps"), list("deck"));
                if steps.len() != many || decks.len() != many {
                    wrong.push(format!("{code} {dir:+}: {} steps and {} decks", steps.len(), decks.len()));
                }
                for &[d, x] in &steps {
                    let track = js::min(js::abs(x), js::abs(x - gap_at(c, d)));
                    if track - 0.47_f64 < 2.77_f64 || track + 0.47_f64 > EDGE - THICK {
                        wrong.push(format!("{code} {dir:+}: steps {track:.2} m from the track"));
                    }
                }
                // The wall on both sides, for 10 m from both ends of the platform.
                for way in [-1_f64, 1_f64] {
                    let end = st.d + way * st.half;
                    let edge = [js::min(end, end + way * 10_f64), js::max(end, end + way * 10_f64)];
                    for side in [-1_f64, 1_f64] {
                        let left: f64 = opened(c, side, edge).iter().map(|[u, v]| v - u).sum();
                        let beside = |p: &&[f64; 2]| (p[0] - st.d) * way > 0_f64 && (p[1] - gap_at(c, p[0]) / 2_f64) * side > 0_f64;
                        let want = if steps.iter().filter(beside).count() == 1 { 10_f64 - long(code) } else { 10_f64 };
                        if js::abs(left - want) > 0.001_f64 {
                            wrong.push(format!("{code} {dir:+} {way:+} {side:+}: {left:.2} m of wall, not {want:.2}"));
                        }
                    }
                }
                // What the wall of the deck comes back to: the low wall of the viaduct, or the
                // cast one where the deck of Daerim ends. No gap of 5 cm between them.
                for &[d, x] in &decks {
                    let way = js::sign(d - st.d);
                    let side = js::sign(x - gap_at(c, d) / 2_f64);
                    let end = st.d + way * (st.half + long(code));
                    let next = [js::min(end, end + way), js::max(end, end + way)];
                    let low: f64 = bare_edges(c, next[0], next[1], side).iter().map(|[u, v]| v - u).sum();
                    if code != "233" {
                        if js::abs(low - 1_f64) > 0.05_f64 {
                            wrong.push(format!("{code} {dir:+} {way:+}: {low:.2} m of the low wall behind the deck"));
                        }
                        continue;
                    }
                    let edge = |r: &NoiseRun| if way > 0_f64 { r.first } else { r.last };
                    let runs = route_barriers(c);
                    let near = |r: &&NoiseRun| (r.side == 0_f64 || r.side == side) && js::abs(edge(r) - end) < 0.05_f64;
                    let Some(r) = runs.iter().find(near) else {
                        wrong.push(format!("{code} {dir:+}: no wall begins where the deck ends"));
                        continue;
                    };
                    let wall = Barrier { first: r.first, last: r.last, side, style: r.style, a: r.first, z: r.last };
                    let (line, [_, top]) = stands_at(c, &wall, side, end);
                    let track = js::min(js::abs(line), js::abs(line - gap_at(c, end)));
                    if js::abs(track - 0.17_f64 - CAST.0) > 0.05_f64 || js::abs(top - CAST.1) > 0.05_f64 {
                        wrong.push(format!("{code} {dir:+}: {} {track:.2} m from the track and {top:.2} m high", r.style));
                    }
                }
                let ground = |[d, x]: &[f64; 2]| {
                    let p = c.place(*d, x * c.layout_sign(*d), 0_f64);
                    [p.x, p.z]
                };
                seen.push(steps.iter().map(ground).collect());
            }
            // The two tracks are surveyed apart, as in `ends_more`.
            for (one, two) in [(0, 1), (1, 0)] {
                let near = |p: &[f64; 2]| seen[two].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, js::min);
                if seen[one].iter().any(|p| near(p) > 3.5_f64) {
                    wrong.push(format!("{code}: the steps move with the direction"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
