//! The landing beyond the platforms at Gwanggyo, on the side of the yard.
//! Behind the screen doors a narrow deck with a railing towards the track goes
//! on to the steel steps, on both platforms. Seen from the cab in #8923, #54790
//! and #54791. Metres are estimates against the steps and the platform.
use super::*;
use crate::scene::catenary::supports;
use crate::scene::open_concrete::cement;

const LONG: f64 = 3.;
const HALF: f64 = 0.45;
const HIGH: f64 = 1.1;
const TUBE: u32 = 0x9aa0a2;
/// The masts beyond the platform stand 2.41 m from the track. Their footing reaches
/// this far from the track, and this far to both sides along it.
const FOOTING: f64 = 2.77;
const BASE: f64 = 0.4;
/// Between a mast and what is before or behind it.
const KEEP: f64 = 0.2;
/// A landing shorter than this is none.
const SHORT: f64 = 0.6;

/// The length of a landing whose steps take `run` metres more, and whether it has to be
/// narrow to pass a mast `mast` metres beyond the platform. The steps end before the mast
/// as in the pictures, or begin behind it where there is no room for that.
fn fit(mast: Option<f64>, run: f64) -> (f64, bool) {
    // The last posts of the steps stand a little beyond their run.
    let steps = run + 0.15;
    match mast {
        Some(t) if t < LONG + steps + BASE + KEEP => {
            let before = t - BASE - KEEP - steps;
            if before >= SHORT { (before, false) } else { (js::max(LONG, t + BASE + KEEP), true) }
        }
        _ => (LONG, false),
    }
}
/// Metres from the end `way` of a platform to the first mast that stands beyond it.
fn mast(d: f64, way: f64) -> Option<f64> {
    let (from, to) = (d - way * (BASE + KEEP), d + way * 10.);
    let mut first: Option<f64> = None;
    supports(js::min(from, to), js::max(from, to), |at, _| {
        let t = (at - d) * way;
        first = Some(first.map_or(t, |u| js::min(u, t)));
    });
    first
}

/// Draws the landing at the end `way` of a platform and gives the distance at
/// which the steps begin, the end itself at other stations. `x` is the middle
/// of the steps and `run` their length.
pub(super) fn landing(b: &Batch, stop: &str, d: f64, way: f64, x: f64, floor: f64, run: f64) -> f64 {
    if bare() || WEB_LOOK || stop != "D19" {
        return d;
    }
    let [flat, steel] = sky(b);
    let gap = gap_at(&b.course, d);
    // From the landing to the nearer track.
    let near = if js::abs(x) < js::abs(x - gap) { 0. } else { gap };
    let (long, narrow) = fit(mast(d, way), run);
    let (out, middle) = (js::sign(x - near), js::abs(x - near));
    // Metres from the track to both sides of the landing.
    let (low, high) = (if narrow { js::max(middle - HALF, FOOTING + 0.03) } else { middle - HALF }, middle + HALF);
    let at = |u: f64| near + out * u;
    let rail = at(low + 0.03);
    let end = d + way * long;
    placed("landing", d + way * long / 2., at((low + high) / 2.));
    b.box_(cement(b), d + way * (0.09 + long / 2.), at((low + high) / 2.), floor - 0.06, high - low, 0.12, long - 0.16, 0xb1b2ac);
    for t in [js::min(1., long / 2.), long - 0.15] {
        for u in [low + 0.08, high - 0.08] {
            b.box_(flat, d + way * t, at(u), (floor - 0.57) / 2., 0.09, floor + 0.33, 0.09, TUBE);
        }
    }
    for (y, r) in [(HIGH, 0.024), (0.6, 0.016)] {
        b.rod(steel, b.coord(d + way * 0.1, rail, floor + y), b.coord(end, rail, floor + y), r, TUBE, 0.);
    }
    for i in 0..5 {
        let at = d + way * (0.12 + (long - 0.15) * f64::from(i) / 4.);
        b.pole(steel, at, rail, floor + HIGH / 2., 0.02, HIGH, TUBE);
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::open_concrete::OPEN;
    use crate::scene::props::placing::shared_ground::courses;
    use crate::scene::weather::WeatherEffects;
    use crate::seoul::network::Database;

    /// The landing lies beyond the roof, so the snow lies on it as on the platform.
    #[test]
    fn snow_lies_on_the_landing() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1_f64, -1_f64] {
            let c = courses(&db, "Kg", dir)[0].clone();
            let st = c.stations.iter().find(|st| &*st.stop.code == "D19").unwrap();
            let kit = Surfaces::open();
            crate::scene::seoul_facades::load_seoul_trees(&kit);
            let b = Batch::new(&c, &kit, "landing");
            landing(&b, "D19", st.d + c.dir * st.half, c.dir, -3.3_f64, 1.1_f64, 1.76_f64);
            WeatherEffects { ground: [0_f64, 1_f64], ..WeatherEffects::default() }.cover_ground(&kit, std::iter::empty(), None);
            let model = b.finish();
            let slab: Vec<_> = model.draws.iter().filter(|d| d.material == OPEN).collect();
            assert!(!slab.is_empty(), "{dir:+}");
            for draw in slab {
                let m = if draw.vertex_colors { kit.vertex_material(OPEN) } else { kit.material(OPEN) };
                assert!(m.weather.is_some(), "{dir:+} {}", draw.vertex_colors);
            }
        }
    }

    /// Wherever the mast stands, neither the landing nor the steps touch its footing.
    #[test]
    fn the_landing_passes_the_mast() {
        for i in 0..300 {
            let (t, run) = (f64::from(i) * 0.1 - 0.6, 1.76_f64);
            let (long, narrow) = fit(Some(t), run);
            let clear = |a: f64, z: f64| z <= t - BASE || a >= t + BASE;
            assert!(clear(long, long + run + 0.1_f64), "steps at {long}, mast at {t}");
            assert!(narrow || clear(0_f64, long), "landing of {long}, mast at {t}");
            assert!((SHORT..5_f64).contains(&long), "{long}");
        }
        assert_eq!(fit(None, 1.76_f64), (LONG, false));
        // The masts stand every 30 m, 2 m beyond the round numbers.
        assert_eq!(mast(28_f64, 1_f64), Some(4_f64));
        assert_eq!(mast(36_f64, -1_f64), Some(4_f64));
        assert_eq!(mast(33_f64, 1_f64), None);
    }
}
