//! src/scene/mountain-tunnel.ts
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep, coord, random};
use super::seoul_facades::tree;
use super::verge::verge_land;
use super::way::{Proportions, gap_at, proportions};
use crate::course::{Course, Frame};
use crate::material::{Mat, WEB_LOOK};
use crate::js::{self, PI};
use crate::lines::{mix, smoothstep};
use crate::geom::{Vector2, Vector3, v2};
use std::cell::Cell;

/// KORAIL cab views xd6NO3G6Lh8 and y1SC3C0GhiI. These are scenery profiles
/// inferred from the footage, not surveyed dimensions of individual bores.
pub fn mountain_section(c: &Course, d: f64) -> bool {
    let segment = c.before(d);
    let pair = [&segment.stop, &c.stations[segment.index + 1].stop];
    let code = &*c.line.code;
    if code == "K3" {
        return hill_bore(c).is_some_and(|[a, z]| d >= a && d < z);
    }
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if code.starts_with("K1") {
        return pair.iter().any(|s| s.name == "청산");
    }
    if code.starts_with("Kf") {
        // 신내와 망우 사이도 기둥 없는 둥근 굴 하나다(xd6NO3G6Lh8 2718~2745초). 망우는 중앙선의 번호를 쓴다.
        if ["신내", "망우"].iter().all(|name| pair.iter().any(|s| s.name == *name)) {
            return true;
        }
        // /^P1[23]\d$/
        return pair.iter().all(|s| s.code.len() == 4 && (s.code.starts_with("P12") || s.code.starts_with("P13")) && digits(&s.code[3..]));
    }
    if code.starts_with("Kc") {
        // /^K1[2-9]\d$/
        return pair.iter().all(|s| {
            s.code.len() == 4 && s.code.starts_with("K1") && digits(&s.code[2..]) && s.code[2..].parse::<u32>().unwrap() >= 22
        });
    }
    if code == "Kh" {
        return pair.iter().all(|s| !["판교", "성남"].contains(&&*s.name));
    }
    code == "K4" && pair.iter().any(|s| s.name == "대야미" || s.name == "반월")
}

/// One horseshoe mouth takes both roads into the hill between Wondang and
/// Wonheung (yHWBW80aEOk 10:21, frame 54616). The video stops at the mouth. The
/// vault is assumed to run on until the cover thins out before Wonheung.
pub fn hill_bore(c: &Course) -> Option<[f64; 2]> {
    let p = c.stations.iter().find(|s| s.stop.code == "316").filter(|_| c.line.code == "K3")?;
    let back = c.stations.iter().any(|s| s.stop.code == "317" && s.d < p.d);
    let way = if back { -1. } else { 1. };
    let (near, far) = (p.d + way * 600., p.d + way * 2350.);
    Some([js::min(near, far), js::max(near, far)])
}

const SPRING: f64 = 2.12;
const RISE: f64 = 5.03;
/// 바깥 선로의 중심에서 벽까지.
pub const EDGE: f64 = 3.45;
const JOINTS: i32 = 28;
pub fn vault_point(gap: f64, i: f64) -> Vector2 {
    let theta = f64::from(i) * PI / f64::from(JOINTS);
    v2(gap / 2. - (EDGE + gap / 2.) * js::cos(theta), SPRING + RISE * js::sin(theta))
}

/// How far the lining is outside of either running road at the height `y`.
pub fn vault_reach(gap: f64, y: f64) -> f64 {
    let up = js::max(0., y - SPRING) / RISE;
    (EDGE + gap / 2.) * js::sqrt(js::max(0., 1. - up * up)) - gap / 2.
}

/// The mountain bores of the main lines have no lit wall lamps, only small
/// escape signs (y1SC3C0GhiI 702 s, xd6NO3G6Lh8 474 s). The Jungang and Gyeongwon
/// Lines are taken to be the same. Size and spacing of the signs are estimates.
fn unlit(c: &Course) -> bool {
    !WEB_LOOK && c.line.code != "K3" && c.line.code != "K4"
}
/// Whether no lamp on the wall lights the track at `d`.
pub fn without_lamps(c: &Course, d: f64) -> bool {
    unlit(c) && c.stations.last().is_some_and(|s| d < s.d) && mountain_section(c, d)
}

/// The shifted springlines follow the two running roads even where their
/// spacing changes. A single shared crown avoids seams between mesh batches.
pub fn mountain_lining(b: &Batch, a: f64, z: f64, gap: &dyn Fn(f64) -> f64) {
    let dark = unlit(&b.course);
    let pool = if dark { 0. } else { 0.18 };
    let light = |d: f64, _: f64, _: f64| 0.67 + 0.11 * js::cos(d * 0.23) + pool * js::cos(d * PI / 20.);
    let mut profile = vec![P3(-EDGE, -0.4, 0.44)];
    for i in 0..=JOINTS {
        let p = vault_point(0., i as f64);
        profile.push(P3(p.x, p.y, 0.77 + 0.23 * js::cos(i as f64 * 0.42)));
    }
    profile.push(P3(EDGE, -0.4, 0.42));
    let center = |d: f64| gap(d) / 2.;
    let width = |d: f64| 1. + center(d) / EDGE;
    let lit = Sweep { shift: Some(&center), lum: Some(&light), stretch: Some(&width), ..Default::default() };
    b.sweep_with(Mat::LINER, a, z, &profile, 0xafa99c, 3.3, 2.1, lit);
    let plain = Sweep { shift: Some(&center), stretch: Some(&width), ..Default::default() };
    b.sweep_with(Mat::BED, a, z, &[P(-EDGE, -0.38), P(EDGE, -0.38)], 0x494747, 2.3, 2.1, plain);
    let mut i = (a / 10.).ceil();
    while i * 10. < z {
        let d = i * 10.;
        let w = gap(d);
        for k in 0..JOINTS {
            let (p, q) = (vault_point(w, k as f64), vault_point(w, (k + 1) as f64));
            b.rod(Mat::RUBBER, b.coord(d, p.x, p.y), b.coord(d, q.x, q.y), 0.012, 0x433b35, 0.);
        }
        i += 1.;
    }
    for side in [-1., 1.] {
        let wall = |d: f64| if side < 0. { -EDGE } else { gap(d) + EDGE };
        let x: f64 = -side;
        let sweep = |key: Mat, points: &[ProfilePoint], color: u32, tile: f64| {
            b.sweep_with(key, a, z, points, color, tile, 2.1, Sweep { shift: Some(&wall), ..Default::default() });
        };
        sweep(Mat::CEMENT, &[P(0., 0.17), P(x * 0.87, 0.17), P(x * 0.87, -0.4)], 0x908981, 2.);
        sweep(Mat::PAINT, &[P(x * 0.72, 0.174), P(x * 0.81, 0.174)], 0xbdac7d, 1.);
        for y in [0.36, 1.16, 1.21, 2.69] {
            sweep(Mat::RUBBER, &[P(x * 0.06, y), P(x * 0.14, y), P(x * 0.14, y + 0.039), P(x * 0.06, y + 0.039)], 0x403839, 1.);
        }
        let mut i = (a / 5.).ceil();
        while i * 5. < z {
            let d = i * 5.;
            b.box_(Mat::STEEL, d, wall(d) + x * 0.066, 1.15, 0.09, 0.27, 0.055, 0x646459);
            if i % 8. == if side == 1. { 4. } else { 0. } {
                if dark {
                    b.box_(Mat::STEEL, d, wall(d) + x * 0.1, 1.56, 0.1, 0.36, 0.26, 0x444848);
                    b.box_(Mat::LAMP, d, wall(d) + x * 0.155, 1.63, 0.012, 0.15, 0.22, 0xd8e6ff);
                    b.box_(Mat::LAMP, d, wall(d) + x * 0.155, 1.47, 0.012, 0.13, 0.22, 0x3f78d8);
                } else {
                    b.box_(Mat::STEEL, d, wall(d) + x * 0.13, 1.56, 0.19, 0.22, 1.72, 0x444848);
                    b.box_(Mat::LAMP, d, wall(d) + x * 0.235, 1.56, 0.052, 0.103, 1.49, 0xd4edee);
                }
                b.box_(Mat::DIM, d, wall(d) + x * 0.73, 0.215, 0.088, 0.074, 0.31, 0xffd379);
            }
            i += 1.;
        }
    }
}

/// One distance along the track, with its frame worked out once for all the
/// points across it.
struct Row {
    /// Metres into the bore.
    t: f64,
    frame: Frame,
    side: f64,
}
impl Row {
    fn place(&self, x: f64, y: f64) -> Vector3 {
        coord(&self.frame, x * self.side, y)
    }
}

/// 길이나 집 앞에서 끊긴 둔덕을 바깥에서 안쪽으로 45도까지만 오르게 낮춘다. 굴의 바로 옆 1.7 m와 굴
/// 위는 콘크리트를 덮어야 하므로 그대로 둔다.
fn rest(points: &[ProfilePoint], line: &mut [f64], mid: f64, rim: f64) {
    let outside = |j: usize, side: f64| (points[j][0] - mid) * side - rim;
    for side in [-1., 1.] {
        let mut order: Vec<usize> = (0..points.len()).filter(|&j| outside(j, side) > 1.8).collect();
        order.sort_by(|p, q| outside(*q, side).total_cmp(&outside(*p, side)));
        for pair in order.windows(2) {
            let run = outside(pair[0], side) - outside(pair[1], side);
            line[pair[1]] = js::min(line[pair[1]], line[pair[0]] + run);
        }
    }
}

/// 굴 안의 역에서 승강장과 선로가 차지하는 좌우 끝과 지붕의 높이. 어귀의 둔덕이 역 위로 이어지는
/// 곳에서(초월) 비탈이 승강장으로 내려오지 않게 한다.
fn station_box(c: &Course, d: f64) -> Option<([f64; 2], f64)> {
    /// 천장판의 두께와 그 위의 흙.
    const COVER: f64 = 0.6;
    let st = c.nearest(d);
    if !c.tunnel(st.d) || js::abs(d - st.d) > st.half + 3.5 {
        return None;
    }
    let Proportions { roof, side, .. } = proportions(c);
    let reach = if st.side > 0. { side + 0.6 } else { st.edge + js::or(st.width.unwrap_or(0.), 5.3) + 0.4 };
    let gap = gap_at(c, d);
    Some(([js::min(0., gap) - reach, js::max(0., gap) + reach], roof + COVER))
}
/// 역 위에 놓인 점과 그 바로 바깥의 점을 지붕 위로 올린다. 바깥 점까지 올려야 그 사이의 면도 역을 비킨다.
fn clear_station(points: &[ProfilePoint], line: &mut [f64], [left, right]: [f64; 2], roof: f64) {
    for j in 0..points.len() {
        let inside = |k: usize| points.get(k).is_some_and(|p| p[0] > left && p[0] < right);
        if inside(j) || inside(j + 1) || j > 0 && inside(j - 1) {
            line[j] = js::max(line[j], roof);
        }
    }
}

pub fn mountain_portal(b: &Batch, d: f64, gap: f64, single: bool) {
    let c = &b.course;
    let into = if c.tunnel(d + 4.) { 1. } else { -1. };
    let row = |s: f64| Row { t: (s - d) * into, frame: c.frame(s), side: c.layout_sign(s) };
    let rng = random(js::round(d * 8.));
    let mid = gap / 2.;
    // Single-track cut on the northern extension uses the circular bore.
    let radius = if single { 3.06 } else { EDGE + mid };
    let (cy, ry) = if single { (2.51, 3.06) } else { (SPRING, RISE) };
    let pos = |row: &Row, i: i32, r: f64| {
        let theta = f64::from(i) * PI / f64::from(JOINTS);
        row.place(mid - (radius + r) * js::cos(theta), cy + (ry + r) * js::sin(theta))
    };
    // Flared concrete headwall and a rough, recessed earth face behind it.
    let (front, back) = (row(d + into * 0.08), row(d + into * 0.66));
    // A front of its own takes the place of the stones.
    let faced = super::props::placing::portal_faced(c, d);
    for i in 0..if faced { 0 } else { JOINTS } {
        let stone = |row: &Row, r: f64, width: f64, thickness: f64, color: u32| {
            b.rod(Mat::CEMENT, pos(row, i, r), pos(row, i + 1, r), width, color, thickness);
        };
        stone(&front, 0.28, 0.35, 0.95, if i % 3 != 0 { 0xbab4a8 } else { 0xc2beb1 });
        stone(&back, 0.55, 0.44, 0.74, 0x948f80);
    }
    let land = &verge_land(c);
    let ground = |row: &Row, x: f64| {
        let p = row.place(x, 0.);
        land.as_ref().and_then(|land| land.ground.as_ref()).map_or(-8., |ground| ground(p.x, p.z) - p.y)
    };
    let at = |t: f64| d + into * t;
    let rim = radius + 0.55;
    let portal = b.frame(d);
    let maseok = js::hypot(&[portal.x - 31167., portal.z + 10131.]) < 10.;
    // Maseok, eastern portal (37.65730, 127.33056). The road runs along
    // the north shoulder, while the opposite slope carries a wider wood.
    // https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/18/101432/223791
    // https://map.kakao.com/?panoid=1202946491&pan=105&map_attribute=ROADVIEW
    // Fit the cut to rendered terrain, including road grading. Nearby bores
    // meet midway if there isn't enough natural cover between the two mouths.
    let zones = &c.track.zones;
    let other = if into > 0. {
        zones.iter().find(|z| z[0] > d + 1. && z[1] == 0.)
    } else {
        zones.iter().rev().find(|z| z[0] < d - 1. && z[1] != 0.)
    };
    let limit = js::min(240., other.map_or(240., |z| (z[0] - d).abs() / 2. + 2.));
    let mut end = js::min(24., limit);
    let shallow = |end: f64| {
        let row = row(at(end));
        [-rim, 0., rim].into_iter().any(|x| ground(&row, mid + x) < cy + ry + 8.)
    };
    while end < limit && shallow(end) {
        end = js::min(limit, end + 6.);
    }
    let reach = js::min(end + 12., limit);
    let shoulders = [1.7, 3.5, 6., 9., 12., 15., 18., 21., 24., 28., 33., 39.];
    let mut profile = vec![];
    for offset in shoulders.into_iter().rev() {
        profile.push(P(mid - rim - offset, cy - offset * 0.48));
    }
    for i in 0..=JOINTS {
        let angle = i as f64 * PI / JOINTS as f64;
        profile.push(P(mid - rim * js::cos(angle), cy + (ry + 0.55) * js::sin(angle)));
    }
    for offset in shoulders {
        profile.push(P(mid + rim + offset, cy - offset * 0.48));
    }
    let under_road = |row: &Row, x: f64, width: f64| {
        let Some(land) = land else { return false };
        let p = row.place(x, 0.);
        !(land.planting_clear)(p.x, p.z, width)
    };
    // `level` is the ground at the same point.
    let slope = |row: &Row, x: f64, lip: f64, level: f64| {
        let t = row.t;
        let q = x - mid;
        let side = q.abs() - rim;
        let floor = level - 0.65;
        let width = 18. + 17. * smoothstep(1., 29., t) + 2. * js::sin(t * 0.18 + q * 0.12);
        let rock = js::sin(t * 0.28 + q * 0.47) * 0.36 + js::cos(q * 0.37 - t * 0.13) * 0.76;
        let crest = cy + ry + 1.7 + 6. * smoothstep(3., 48., t) + rock - 0.11 * q.abs();
        let top = mix(lip, crest, smoothstep(0.5, 14., t));
        // 노반이 땅보다 높은 곳에서도 둔덕이 절벽이 되지 않게, 높이 1에 1.9만큼 눕힌다(가장 가파른 곳이
        // 약 38도). 기울기는 추정이다.
        let width = if b.course.line.shared { js::max(width, js::min(38., 1.9 * (top - floor))) } else { width };
        let weight = 1. - smoothstep(0., width, side);
        // The lane at Maseok runs along an open field atop the bore. Grade
        // the last metres across the skew road, avoiding sawtooth shoulders
        // where a longitudinal grid would otherwise meet the edge obliquely.
        if maseok && t > 12. {
            let p = row.place(x, 0.);
            let lane = js::hypot(&[p.x - 31118.5, js::max_of([0., p.z + 10069., -10138. - p.z])]);
            if lane < 29. {
                let bank = mix(floor, top, weight * smoothstep(7., 29., lane));
                return if side <= 0.001 { js::max(cy + ry + 0.55, bank) } else { bank };
            }
        }
        // Leave only the structural cover under a road over the bore
        // (Sinnae +900 to +1090 m). Keep the crest below its deck.
        let cover = if t > 5. && side <= 8. && under_road(row, x, 17.) { 9. } else { f64::INFINITY };
        if side <= 0.001 {
            return js::min(cover, top);
        }
        if !js::truthy(weight) || side > 3. && under_road(row, x, 6.) {
            return floor;
        }
        // Feather the last row well before the edge of the carriageway.
        let verge = if side > 6. && under_road(row, x, 13.) { 0.42 } else { 1. };
        let blend = if reach < limit { 1. - smoothstep(end, reach, t) } else { 1. };
        mix(floor, js::min(cover, top), weight * verge * blend)
    };
    // Root shrubs at actual mesh vertices. A smooth equation sampled
    // between vertices can be several metres above a steep cut triangle.
    let plant = |row: &Row, x: f64, h: f64, level: f64| {
        let (t, q) = (row.t, (x - mid).abs());
        if q < rim && rng.next() > 0.115 {
            return;
        }
        if rng.next() > 0.66 || h < level + 0.55 {
            return;
        }
        let p = row.place(x, h - 0.17);
        let w = 3.8 + rng.next() * 3.5;
        // Allow for the sunk base and maximum width of the crossed cards.
        if q < rim + 0.66 * w && h < cy + ry + 1.9 {
            return;
        }
        if land.as_ref().is_some_and(|land| !(land.planting_clear)(p.x, p.z, w + 1.)) {
            return;
        }
        let height = 3.1 + rng.next() * if t < 10. { 2.4 } else { 6.2 };
        tree(b, p.x, p.y, p.z, height, &rng, w, true);
    };
    // Heights are found first, vertex by vertex, as planting draws random
    // numbers in that order. `height` takes the row, the index of the point
    // and the ground there.
    let surface = |a: f64, z: f64, points: &[ProfilePoint], height: &dyn Fn(&Row, usize, f64) -> f64, color: u32, step: f64| {
        let (lo, hi) = (js::min(at(a), at(z)), js::max(at(a), at(z)));
        if hi <= lo + 0.0001 {
            return;
        }
        let parts = ((hi - lo) / step).ceil();
        let mut heights = Vec::with_capacity((parts as usize + 1) * points.len());
        for i in 0..=parts as usize {
            let row = row(lo + (hi - lo) * i as f64 / parts);
            let levels: Vec<f64> = points.iter().map(|&[x, ..]| ground(&row, x)).collect();
            let mut line: Vec<f64> = levels.iter().enumerate().map(|(j, level)| height(&row, j, *level)).collect();
            if b.course.line.shared {
                rest(points, &mut line, mid, rim);
            }
            if row.t > 0.5
                && let Some((sides, roof)) = station_box(c, at(row.t))
            {
                clear_station(points, &mut line, sides, roof);
            }
            for (j, &[x, ..]) in points.iter().enumerate() {
                let (level, y) = (levels[j], line[j]);
                if y > -0.5 || (x - mid).abs() > rim {
                    plant(&row, x, y, level);
                }
                heights.push(y);
            }
        }
        let next = Cell::new(0);
        let height = |_: f64, _: f64, _: f64| heights[next.replace(next.get() + 1)];
        let lum = |s: f64, x: f64, _: f64| 1. + 0.19 * js::cos(x * 0.63 + s * 0.42) + 0.14 * js::sin(s * 0.3 - x * 0.4);
        b.sweep_with(super::season::turf(b, Mat::STONE), lo, hi, points, color, 4., step, Sweep { lum: Some(&lum), uv_origin: d, height: Some(&height), ..Default::default() });
    };
    surface(0.5, reach, &profile, &|row, j, level| slope(row, profile[j][0], profile[j][1], level), 0x5e9073, 3.);
    // Sink the bridge seat into the ground without drawing a face across
    // the track opening. The front of each wing flares away from the rails.
    let mouth = row(at(0.5));
    let across = [P(mid - rim, 0.), P(mid, 0.), P(mid + rim, 0.)];
    let sunk = across.map(|[x, ..]| js::min(-1., ground(&mouth, x) - 1.5));
    let seat = |row: &Row, j: usize, _: f64| mix(-0.55, sunk[j], smoothstep(-0.48, 0.5, row.t));
    surface(-0.48, 0.5, &across, &seat, 0x998877, 4.);
    let foot = row(d);
    for side in [-1., 1.] {
        let x = mid + side * (radius + 0.39);
        if !faced {
            b.box_(Mat::CEMENT, d, x, cy / 2. - 0.32, 0.79, cy + 0.78, 1.2, 0x999587);
        }
        let toe = P(mid + side * (rim - 0.19), -1.5);
        let n = shoulders.len() + 1;
        let wing = if side < 0. { [&profile[..n], &[toe]].concat() } else { [&[toe], &profile[profile.len() - n..]].concat() };
        // The edge it joins at the mouth is the same for every row.
        let joint: Vec<f64> = wing.iter().map(|&[q, h, _]| slope(&mouth, q, h, ground(&mouth, q))).collect();
        let flare = |row: &Row, j: usize, level: f64| {
            let (q, f) = (wing[j][0], level - 0.75);
            if (q - mid).abs() < rim - 0.1 || (q - mid).abs() > rim + 3. && under_road(row, q, 6.) {
                return f;
            }
            mix(f, joint[j], smoothstep(-19., 0.5, row.t))
        };
        surface(-19., 0.5, &wing, &flare, 0x70886b, 2.8);
        let base = js::min(-1., ground(&foot, x) - 1.2);
        b.box_(Mat::CEMENT, d, x, (base - 0.56) * 0.5, 0.87, -0.56 - base, 1.2, 0x88857e);
        for i in 0..if faced { 0 } else { 5 } {
            let color = if i % 2 != 0 { 0xedb638 } else { 0x333237 };
            b.box_(Mat::PAINT, d - into * 0.63, x, 0.58 + i as f64 * 0.21, 0.45, 0.21, 0.057, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mound_stays_above_a_station() {
        let points: Vec<ProfilePoint> = (-10..=10).map(|x| P(f64::from(x) * 3., 0.)).collect();
        let mut line = vec![0.; points.len()];
        clear_station(&points, &mut line, [-7.8, 12.1], 6.4);
        for x in js::upto(-7.8, 12.1, 0.1) {
            let i = points.iter().rposition(|p| p[0] <= x).unwrap();
            let t = (x - points[i][0]) / 3.;
            assert!(line[i] * (1. - t) + line[i + 1] * t > 6.39, "{x}");
        }
        assert_eq!((line[0], line[20]), (0., 0.));
    }
}
