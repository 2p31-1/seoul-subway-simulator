//! src/seoul/rail-curves.ts
use crate::course::{Track, TrackStop};
use crate::js;
use crate::lines::Line;

pub type XY = [f64; 2];

// scripts/seoul/metro.py projects stations onto the express path, then
// replaces its first point with a local stop marker. At Dongducheon,
// Kwangwoon Univ., Yongsan, Dongincheon and Gosaek this short link doubles
// back or jumps across the yard. Use the preceding and following bearings
// as cubic Hermite tangents. Preserve the stop marker and rejoin the mapped
// express rail before the next station. This lead is an approximation.
pub fn join_express_leg(legs: &[Vec<XY>], first: usize) -> Vec<Vec<XY>> {
    let same = || legs.to_vec();
    if first == 0 || legs[first].len() < 4 {
        return same();
    }
    let [a, b, c] = [legs[first][0], legs[first][1], legs[first][2]];
    let before = &legs[first - 1];
    let Some(previous) = before.len().checked_sub(2).map(|i| before[i]) else { return same() };
    let (vx, vz) = (a[0] - previous[0], a[1] - previous[1]);
    let entry = js::hypot(&[vx, vz]);
    let (bx, bz) = (b[0] - a[0], b[1] - a[1]);
    let jump = js::hypot(&[bx, bz]);
    let (cx, cz) = (c[0] - b[0], c[1] - b[1]);
    let after = js::hypot(&[cx, cz]);
    // A short connector turns over 35 degrees, while the tracks to either
    // side continue within ten degrees of the same direction.
    if entry == 0.
        || after == 0.
        || jump > 35.
        || bx * vx + bz * vz >= jump * entry * js::cos(35. * js::PI / 180.)
        || vx * cx + vz * cz < entry * after * js::cos(js::PI / 18.)
    {
        return same();
    }
    let link = &legs[first];
    let Some(i) = link.iter().position(|p| js::hypot(&[p[0] - a[0], p[1] - a[1]]) >= 200.) else { return same() };
    if i < 2 || i + 1 >= link.len() {
        return same();
    }
    let [x, z] = link[i];
    let (dx, dz) = (link[i + 1][0] - x, link[i + 1][1] - z);
    let exit = js::hypot(&[dx, dz]);
    if exit == 0. {
        return same();
    }
    let length = js::hypot(&[x - a[0], z - a[1]]);
    let mut lead = vec![a];
    for j in 1..24 {
        let t = j as f64 / 24.;
        let f = t * t * (3. - 2. * t);
        let u = t * ((1. - t) * (1. - t)) * length / entry;
        let v = t * t * (1. - t) * length / exit;
        lead.push([a[0] + f * (x - a[0]) + u * vx - v * dx, a[1] + f * (z - a[1]) + u * vz - v * dz]);
    }
    let mut result = same();
    lead.extend(&link[i..]);
    result[first] = lead;
    result
}

// The two-metre grid is already continuous. Look for a turn concentrated
// in just a few map vertices, not an ordinary circular arc. The second
// difference on a short chord estimates the local curvature vector. The
// wider chord estimates the sustained turn through the same point.
pub fn smooth_rail_curves(
    x: &mut [f64], z: &mut [f64], tunnels: &[u8], line: &Line, track: &Track, half_platform: &dyn Fn(&TrackStop) -> f64, step: f64,
    margin: f64,
) {
    let n = x.len();
    let (short, long) = ((6. / step) as usize, (42. / step) as usize);
    let mut blend = vec![0f32; n];
    let (sharp, contrast) = (1. / 225., 1. / 750.);
    let mut detected = false;
    for i in long..n.saturating_sub(long) {
        let dx = (x[i - short] + x[i + short] - 2. * x[i]) / 36.;
        let dz = (z[i - short] + z[i + short] - 2. * z[i]) / 36.;
        if dx * dx + dz * dz < sharp * sharp {
            continue;
        }
        let ex = dx - (x[i - long] + x[i + long] - 2. * x[i]) / 1764.;
        let ez = dz - (z[i - long] + z[i + long] - 2. * z[i]) / 1764.;
        if ex * ex + ez * ez < contrast * contrast {
            continue;
        }
        detected = true;
        blend[i - 18..(i + 19).min(n)].fill(1.);
    }
    if !detected {
        return;
    }

    // Leave the full vehicle sweep, station limits, switches, water spans
    // and individually surveyed structures untouched. Reserve the support
    // of the blend kernel as well, so its tails cannot enter an anchor.
    let taper = 11usize;
    let mut protect = |a: f64, b: f64| {
        let extra = 3. * taper as f64 * step;
        let from = js::max(0., ((a + margin - extra) / step).floor());
        let to = js::max(0., ((b + margin + extra) / step).ceil() + 1.);
        let (from, to) = ((from as usize).min(n), (to as usize).min(n));
        if from < to {
            blend[from..to].fill(0.);
        }
    };
    for s in &track.stops {
        let half = half_platform(s) + if s.siding.is_some() { 170. } else { 24. };
        protect(s.d - half, s.d + half);
        let station = &line.stops[s.i];
        if station.name == "용산" {
            protect(s.d - 2000., s.d + 2000.);
        }
        if line.code.starts_with("K1") && station.name == "구로" {
            protect(s.d - 3300., s.d + 3300.);
        }
        if station.code == "K119" {
            protect(s.d - 700., s.d + 700.);
        }
    }
    if let Some(han) = &track.han {
        protect(js::min(han.yongsan, han.noryangjin) - 700., js::max(han.yongsan, han.noryangjin) + 700.);
    }
    for [a, b] in track.water.iter().flatten() {
        protect(a - 70., b + 70.);
    }
    for section in track.sections.iter().flatten() {
        for d in section.single.iter().flatten() {
            protect(d - 100., d + 100.);
        }
    }

    // A gentler correction on the surface keeps fixed overhead structures
    // and nearby buildings in place. Blend through the portals too.
    for i in 0..n {
        if tunnels[i] == 0 {
            blend[i] = (blend[i] as f64 * 0.45) as f32;
        }
    }

    // Three symmetric box filters give a quadratic spline ramp at each
    // edge. No discontinuous switch between the fitted and untouched road.
    let mut work = vec![0f32; n];
    for _ in 0..3 {
        let mut sum = 0.;
        for i in 0..n {
            let entering = blend.get(i + taper).map_or(0., |v| *v as f64);
            let leaving = i.checked_sub(taper + 1).map_or(0., |k| blend[k] as f64);
            sum += entering - leaving;
            work[i] = (sum / (2 * taper + 1) as f64) as f32;
        }
        blend.copy_from_slice(&work);
    }

    // Two cubic B-spline knot averages on the control polygon (1:4:1).
    // Keep the original chainage and elevation for every sample.
    let h = (14. / step) as usize;
    for axis in [x, z] {
        let original = axis.to_vec();
        for i in h * 2..n.saturating_sub(h * 2) {
            let weight = blend[i] as f64;
            if weight <= 0. {
                continue;
            }
            let offset = original[i - h * 2] + original[i + h * 2] + 8. * (original[i - h] + original[i + h]) - 18. * original[i];
            axis[i] += weight * offset / 36.;
        }
    }
}
