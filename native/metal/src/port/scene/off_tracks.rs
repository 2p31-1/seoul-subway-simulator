//! Keeps the walls and fences along the line off the side tracks that the land draws from the
//! map. Such a track is drawn as far as some 5.8 m from a running road, and `yard_joins.rs` leads
//! it on from there. The openings for that lead begin at the last drawn piece, while a wall 3.2 m
//! or a fence 4 m from the road already stands in the way of a train on it.
use super::siding_forks::Road;
use crate::course::Course;
use crate::material::WEB_LOOK;
use std::sync::RwLock;

/// Half a train and the room beside it, from the middle of a track.
pub const ROOM: f64 = 2.35;
/// A side track this far above or below the rail passes over the wall or lies below its foot.
const LEVEL: f64 = 4.;

/// Whether a side track is drawn within `ROOM` of a point of the map, between two levels.
pub type Sidings = Box<dyn Fn([f64; 2], [f64; 2]) -> bool + Send + Sync>;
#[derive(Default)]
struct Drawn(RwLock<Option<Sidings>>);
/// Like `set_verge_land`, for the sections built from now on.
pub fn set_sidings(c: &Course, on: Sidings) {
    *c.memo.get(Drawn::default).0.write().unwrap() = Some(on);
}
/// 지도의 한 점에서 어느 거리 안에 그려지는 측선들. 분기기에서 침목이 겹치지 않게 이음이 묻는다.
pub type Tracks = Box<dyn Fn([f64; 2], f64) -> Vec<Road> + Send + Sync>;
#[derive(Default)]
struct Laid(RwLock<Option<Tracks>>);
/// `set_sidings`와 같다.
pub fn set_tracks(c: &Course, about: Tracks) {
    *c.memo.get(Laid::default).0.write().unwrap() = Some(about);
}
/// 선형의 `d`에서 `x`만큼 옆의 점에서 `reach` 안에 그려지는 측선들. 땅이 없으면 비어 있다.
pub fn tracks_about(c: &Course, d: f64, x: f64, reach: f64) -> Vec<Road> {
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let known = c.memo.peek(Laid::default).0.read().unwrap();
    known.as_ref().map_or_else(Vec::new, |about| about([p.x, p.z], reach))
}
#[cfg(test)]
thread_local! {
    /// Leaves the side tracks out, for a look at what stands on them without the cuts.
    pub(super) static BLIND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Whether something at `d`, `x` to the right of the course, stands on such a track.
pub fn on_siding(c: &Course, d: f64, x: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    #[cfg(test)]
    if BLIND.get() {
        return false;
    }
    let known = c.memo.peek(Drawn::default).0.read().unwrap();
    let Some(on) = known.as_ref() else { return false };
    let p = c.place(d, x * c.layout_sign(d), 0.);
    let rail = c.frame(d).y;
    on([p.x, p.z], [rail - LEVEL, rail + LEVEL])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::js;
    use crate::scene::stations::neighbour::beside_neighbours;
    use crate::scene::way::FENCE;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// A track that crosses the fence at the level of the rails opens it on both sides, and one
    /// on a bridge leaves it as it is.
    #[test]
    fn the_fence_opens_for_a_side_track() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kf").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kf", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            // On the way from Toegyewon to Sareung.
            let [p, q] = ["퇴계원", "사릉"].map(|name| c.stations.iter().find(|s| s.stop.name == name).unwrap().d);
            let a: f64 = (p + q) / 2.0_f64;
            let line = |_: f64| -FENCE;
            let whole = |parts: &[(f64, f64)]| parts.iter().map(|(u, v)| v - u).sum::<f64>();
            let before: f64 = whole(&beside_neighbours(&c, a, a + 60.0_f64, line));
            let mid = c.place(a + 30.0_f64, -FENCE * c.layout_sign(a + 30.0_f64), 0.0_f64);
            for (high, least, most) in [(0.5_f64, 4.0_f64, 9.0_f64), (6.0_f64, 0.0_f64, 0.0_f64)] {
                let (u, v, rail) = (mid.x, mid.z, c.frame(a + 30.0_f64).y + high);
                set_sidings(&c, Box::new(move |[x, z], [low, top]| js::hypot(&[x - u, z - v]) < ROOM && (low..top).contains(&rail)));
                let cut: f64 = before - whole(&beside_neighbours(&c, a, a + 60.0_f64, line));
                assert!((least..=most).contains(&cut), "{dir:+} {high}: {cut:.1} of {before:.1} m");
            }
        }
    }
}
