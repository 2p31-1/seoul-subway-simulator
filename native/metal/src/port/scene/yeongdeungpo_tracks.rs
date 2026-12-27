//! Where the tracks of Yeongdeungpo lie: the nine platform roads through both
//! throats and the sidings on the south side.
use crate::js;
use std::sync::LazyLock;

// Yard tracks of OpenStreetMap (ODbL), cut every ten metres at right angles to
// platform road 1. Distances are metres from the middle of the platforms, +
// towards Sindorim, and to the side of the middle between roads 1 and 2, +
// towards the plaza. Along the high platforms the roads keep the straight
// lines of the station model. Singil side: 5 runs into 6 at 77 m, 6 into 7 at
// 188 m. Sindorim side: 5 is OSM 311725613 and 6 is 315166260; 315166254
// between 4 and 5 ends at a buffer stop.
// An estimate: roads 8 and 9 are moved by up to 0.9 m where the map has them,
// at 2.9 m the closest and too near for two trains to pass, less than
// four metres from their neighbour. The sidings beside them towards Sindorim
// are moved south by up to 0.6 m: 3.3 m apart on the map, trains could not pass.
// `road` and `along` (the metres on that road itself) hold one number for
// each ten metres from -480 on, `wired` and `plain` the ends of a siding and
// evenly spaced numbers between them.
const FIRST: f64 = -480.;
const STEP: f64 = 10.;

pub struct Siding {
    /// Has an overhead line.
    pub wired: bool,
    pub from: f64,
    pub to: f64,
    /// `side`의 첫 값이 있는 자리.
    start: f64,
    side: Vec<f64>,
}
/// 막힌 끝이 아니라 9번에서 갈라지는 측선의 첫 자리. 지도의 분기기를 10 m마다 잰 표라 9번에서 0.6 m 벌어진 데서 시작한다.
const BRANCH: f64 = -218.4;
/// 거기서 9번에 닿기까지. 벌어지는 비탈(1/16)로 셈했다.
const LEAD: f64 = 10.;
impl Siding {
    pub fn side(&self, s: f64) -> f64 {
        // 다른 측선은 시작보다 조금 앞에서 물어도 제 첫 자리에 있다. 토막의 끝은 1 m쯤 어긋난다.
        if self.from < self.start && s < self.start {
            let off = self.side[0] - road(8, self.start);
            return road(8, s) + off * js::max(0., (s - self.from) / (self.start - self.from));
        }
        between(&self.side, (s - self.start) / (self.to - self.start) * (self.side.len() as f64 - 1.))
    }
    pub fn reaches(&self, s: f64) -> bool {
        s >= self.from && s <= self.to
    }
}
#[derive(Default)]
struct Tracks {
    roads: Vec<Vec<f64>>,
    along: Vec<Vec<f64>>,
    sidings: Vec<Siding>,
}
static TRACKS: LazyLock<Tracks> = LazyLock::new(|| {
    let mut out = Tracks::default();
    for row in include_str!("yeongdeungpo_tracks.txt").lines() {
        let mut parts = row.split(' ');
        let kind = parts.next().unwrap();
        let mut n: Vec<f64> = parts.map(|p| p.parse().unwrap()).collect();
        match kind {
            "road" => out.roads.push(n.split_off(1)),
            "along" => out.along.push(n.split_off(1)),
            _ => {
                let side = n.split_off(2);
                let from = if n[0] == BRANCH { n[0] - LEAD } else { n[0] };
                out.sidings.push(Siding { wired: kind == "wired", from, to: n[1], start: n[0], side });
            }
        }
    }
    out
});

/// A curve through evenly spaced values, level beyond both ends.
fn between(v: &[f64], u: f64) -> f64 {
    let last = v.len() - 1;
    let u = js::max(0., js::min(last as f64, u));
    let i = (u as usize).min(last - 1);
    let f = u - i as f64;
    let (a, b) = (v[i], v[i + 1]);
    let before = if i > 0 { v[i - 1] } else { 2. * a - b };
    let after = if i + 2 <= last { v[i + 2] } else { 2. * b - a };
    let (p, q) = ((b - before) / 2., (after - a) / 2.);
    // Without overshoot where a turnout starts.
    let hold = |m: f64| if (b - a) * m <= 0. { 0. } else { m.signum() * js::min(m.abs(), 3. * (b - a).abs()) };
    let (p, q) = (hold(p), hold(q));
    let (g, h) = (f * f * (3. - 2. * f), f * (1. - f));
    a + (b - a) * g + h * ((1. - f) * p - f * q)
}
/// Metres along road 1 at `t` metres along another road.
pub fn station_metre(road: usize, t: f64) -> f64 {
    let v = &TRACKS.along[road];
    let i = v.partition_point(|x| *x <= t).clamp(1, v.len() - 1);
    FIRST + STEP * (i as f64 - 1. + (t - v[i - 1]) / (v[i] - v[i - 1]))
}
pub fn road(i: usize, s: f64) -> f64 {
    let own = between(&TRACKS.roads[i], (s - FIRST) / STEP);
    // 5 runs into 6 and 6 into 7. Just before they part, their curves would
    // cross by a centimetre: there they lie on the same rails.
    if i == 4 || i == 5 { js::max(own, road(i + 1, s)) } else { own }
}
pub fn sidings() -> &'static [Siding] {
    &TRACKS.sidings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roads_keep_apart_or_share_their_rails() {
        for s in -480..=480 {
            let s = s as f64;
            let at: Vec<f64> = (0..9).map(|i| road(i, s)).collect();
            for (i, p) in at.windows(2).enumerate() {
                let gap = p[0] - p[1];
                // The roads that run together: 5 into 6 and 6 into 7.
                let joins = s < 0. && (i == 4 || i == 5) || s > 440. && i == 0;
                assert!(gap > if joins { -0.01 } else { 3.9 }, "roads {} and {} at {s}: {gap:.2}", i + 1, i + 2);
            }
        }
    }
    /// 9번에서 갈라지는 측선만 9번에서 시작한다. 나머지는 시작 앞에서도 제자리다.
    #[test]
    fn only_the_branch_starts_on_road_nine() {
        let mut led = 0;
        for t in sidings() {
            let first = t.side(t.from);
            if t.from < t.start {
                led += 1;
                assert!(js::abs(first - road(8, t.from)) < 1e-9, "{} m: {first:.2}", t.from);
                assert!(js::abs(t.side(t.start) - t.side[0]) < 1e-9);
            } else {
                assert!(js::abs(first - t.side[0]) < 1e-9);
            }
            for back in [0.2, 0.5, 1.] {
                assert!(js::abs(t.side(t.from - back) - first) < 0.3, "{} m의 {back} m 앞: {:.2}, {first:.2}", t.from, t.side(t.from - back));
            }
        }
        assert_eq!(led, 1);
    }
    #[test]
    fn platform_roads_are_straight_along_the_trains() {
        // Roads 5 to 9 turn away sooner on the Singil side.
        let from = [-130, -130, -130, -130, -20, -40, -70, -70, -70];
        for (i, x) in [2.15, -2.15, -15., -19.3, -30.8, -35.3, -47., -52.1, -64.1].into_iter().enumerate() {
            for s in from[i]..=130 {
                let off = road(i, s as f64) - x;
                assert!(off.abs() < 0.15, "road {} at {s}: {off:.2}", i + 1);
            }
        }
    }
    #[test]
    fn roads_are_measured_along_the_curve() {
        // Road 1 bends 0.0202 rad to the south over the 90 m towards Sindorim
        // on the map and lies straight over the 90 m towards Singil, so a road
        // further south is shorter by its distance times that angle.
        let across = |s: f64, i: usize| road(0, s) - road(i, s);
        for i in 0..9 {
            assert!(station_metre(i, 0.).abs() < 1e-9);
            for (s, bend) in [(90., 0.0202), (-90., 0.)] {
                let own = s - bend * across(s, i);
                let off = station_metre(i, own) - s;
                assert!(off.abs() < 0.15, "road {} at {s}: {off:.2}", i + 1);
            }
        }
    }
    #[test]
    fn sidings_stay_south_of_the_platform_roads() {
        let south = sidings().iter().filter(|t| t.side(t.from) < -45. && t.to - t.from > 200.);
        let south: Vec<_> = south.collect();
        assert_eq!(south.len(), 5);
        for t in &south {
            for s in -60..=60 {
                let s = s as f64;
                if t.reaches(s) {
                    assert!(road(8, s) - t.side(s) > 3.9, "{s}: {}", t.side(s));
                }
            }
        }
        assert!(sidings().iter().any(|t| t.wired));
        // Clear of the points at both ends.
        for s in 0..=400 {
            let s = s as f64;
            let mut at = vec![road(8, s)];
            at.extend(south.iter().filter(|t| t.reaches(s)).map(|t| t.side(s)).take(3));
            for p in at.windows(2) {
                assert!(p[0] - p[1] > 3.6, "{s}: {:.2}", p[0] - p[1]);
            }
        }
    }
}
