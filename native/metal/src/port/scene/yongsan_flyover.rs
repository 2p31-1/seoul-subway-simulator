//! src/scene/yongsan-flyover.ts
use crate::scene::ballast::ballast;
use super::geometry::{Batch, random};
use super::han::{han_layout, han_siding};
use super::other_lines::{YONGSAN_FAN, apart, line_one, partners};
use super::way::gap_at;
use crate::seoul::map::l1::trunk_of;
use super::wayside::{cross_section, on_road, road_axes};
use super::yongsan_north_yard::yongsan_north_axes;
use super::yongsan_scissors::{CROSSOVER, Roads, bare_ties, gap, long_ties, on_long_ties, straights, works};
use super::yongsan_tracks::{Junction, YongsanPoint, YongsanTrack, yongsan_tracks};
use crate::material::Mat;
use crate::js;
use crate::course::Course;
use crate::geom::{BoxGeometry, Geometry, IcosahedronGeometry, Matrix4, Vector3, v3};
use std::sync::{Arc, LazyLock};

// Yongsan Bridge, OSM 308993307/311 and 380059536/578. The upper
// tracks cross the lower yard at a shallow angle. The two openings over
// Line 1 have ribbed green plate girders and deep concrete wall piers.
// Colours, number of intermediate spans and sizes estimated from
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=4077s and Esri imagery.
const STEEL: u32 = 0x44695d;
const FLANGE: u32 = 0x36574d;
const CEMENT: u32 = 0xbab9b0;
const IRON: u32 = 0x757878;
static LEAVES: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(IcosahedronGeometry(0.5, 0).bound()));
static UNIT: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
struct Part<'a> {
    b: &'a Batch,
    lo: f64,
    hi: f64,
}

fn offset(p: &YongsanPoint, x: f64, h: f64) -> Vector3 {
    v3(p.x - p.dz * x, p.y + h, p.z + p.dx * x)
}
#[allow(clippy::too_many_arguments)]
fn block(b: &Batch, p: &YongsanPoint, key: Mat, x: f64, h: f64, w: f64, rise: f64, len: f64, color: u32) {
    b.block(key, p.x - p.dz * x, p.y + h, p.z + p.dx * x, w, rise, len, color, p.yaw);
}

// All long pieces share a chord and grade. Adjacent batches may cut
// through a span, but always use the same XYZ at their common boundary.
fn chord(b: &Batch, a: YongsanPoint, z: YongsanPoint) -> impl Fn(Mat, f64, f64, f64, f64, u32) {
    let (dx, dy, dz) = (z.x - a.x, z.y - a.y, z.z - a.z);
    let len = js::hypot(&[dx, dy, dz]);
    let mut rot = *Matrix4::new().make_rotation_y(js::atan2(-dx, -dz));
    rot.multiply(*Matrix4::new().make_rotation_x(js::asin(dy / len)));
    move |key, x, h, w, rise, color| {
        let mut m = rot;
        m.scale(v3(w, rise, len + 0.045));
        m.set_position(
            (a.x + z.x) / 2. + rot.elements[0] * x,
            (a.y + z.y) / 2. + h,
            (a.z + z.z) / 2. + rot.elements[2] * x,
        );
        b.add(&UNIT, key, &m, color);
    }
}

/// 이 모형의 네 선로. 한 지도에서는 두 노선의 실제 차선을 그대로 따라, 어느 노선에서 보아도 같은 자리다.
pub fn junction(c: &Course) -> Option<Junction> {
    struct Laid(Option<Junction>);
    if !apart(c, "Kc", "K1", "용산") {
        return yongsan_tracks(c);
    }
    c.memo.peek(|| Laid(yongsan_tracks(c).map(|hub| on_lanes(c, &hub)))).0.clone()
}
fn on_lanes(c: &Course, hub: &Junction) -> Junction {
    let (one, commuter) = if c.line.code == "Kc" {
        (line_one(c).map(|line| &**line), Some(c.track.lane.as_ref().map_or(c, |lane| &*lane.course)))
    } else {
        let one = trunk_of(c);
        let other = one.and_then(|one| partners(one, "용산").into_iter().find(|(o, _)| o.line.code == "Kc"));
        (one, other.map(|(o, _)| &**o))
    };
    let lay = |r: &YongsanTrack, line: Option<&Course>, up: bool| {
        let Some((line, hall)) = line.and_then(|line| Some((line, line.stations.iter().find(|s| s.stop.name == "용산")?.d))) else {
            return r.clone();
        };
        r.on_lane(|p| {
            let mut d = hall + p.s * line.dir;
            let mut x = 0.;
            for _ in 0..12 {
                let side = if up { gap_at(line, d) * line.layout_sign(d) } else { 0. };
                let q = line.place(d, side, 0.);
                let along = (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
                x = (q.z - p.z) * p.dx - (q.x - p.x) * p.dz;
                d -= along * line.dir;
                if js::abs(along) < 1e-4 {
                    break;
                }
            }
            x
        })
    };
    Junction {
        down: lay(&hub.down, commuter, false),
        up: lay(&hub.up, commuter, true),
        one_down: lay(&hub.one_down, one, false),
        one_up: lay(&hub.one_up, one, true),
        ..hub.clone()
    }
}

/// 두 노선은 비스듬히 달려, 역에서 잰 거리가 몇 미터 다르다. 끝을 넘어 이만큼까지는 이 모형의 선로가 남을 수 있다.
const SKEW: f64 = 20.;
/// 기준 선형과 거기서의 용산.
fn fan(c: &Course) -> Option<(&Course, f64)> {
    let h = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    Some((h, h.stations.iter().find(|s| s.stop.name == "용산")?.d))
}
/// 옆 노선의 선로를 아직 이 모형이 그리는 자리인가. 그 뒤는 옆 선로로 그린다(other_lines.rs의 `drawn`).
fn before_the_fan(c: &Course, d: f64) -> bool {
    let at = c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
    fan(c).is_some_and(|(h, hall)| (at - hall) * h.dir < YONGSAN_FAN)
}
/// 옆 노선의 선로를 장면의 노선에서 잰 그 자리에서 끝낸다. 옆 노선의 거리로 자르면 그 사이에 선로가 비거나 겹친다.
fn to_the_fan(c: &Course, r: &YongsanTrack) -> YongsanTrack {
    let Some((h, hall)) = fan(c) else { return r.until(YONGSAN_FAN) };
    let to = hall + YONGSAN_FAN * h.dir;
    let mut s = YONGSAN_FAN;
    for _ in 0..8 {
        let p = r.point(s);
        s += (to - cross_section(h, p.x, p.z, to).0) * h.dir;
    }
    r.until(s)
}

// The station fan in Line 1 is centred on the chosen running pair. Join
// its easternmost two faces exactly at the split in way.ts. Keep the
// original survey alignment all the way to the last possible KTX car.
fn approaches(part: &Part, hub: &Junction) -> (YongsanTrack, YongsanTrack, YongsanTrack) {
    let c = &part.b.course;
    // 한 지도에서는 두 선로가 이미 제 차선에 있다. 연결선은 그 상행에 합친다.
    if apart(c, "Kc", "K1", "용산") {
        let end = |r: &YongsanTrack| if c.line.code == "Kc" { r.clone() } else { to_the_fan(c, r) };
        let survey = yongsan_tracks(c).map_or_else(|| hub.up.clone(), |raw| raw.up);
        return (end(&hub.down), end(&hub.up), hub.ktx.ladder(CROSSOVER, &survey, &hub.up));
    }
    if part.hi <= -310. {
        return (hub.down.clone(), hub.up.clone(), hub.ktx.clone());
    }
    let approach = |r: &YongsanTrack, index: usize| {
        let Some(station) = &c.track.han else { return r.clone() };
        let end = -180.;
        let d = station.yongsan + c.dir * end;
        let (f, p) = (c.frame(d), r.point(end));
        let mut roads = han_layout(c, d).expect("the approach lies on the Han layout").positions.to_vec();
        let siding = han_siding(c, d);
        roads.extend(&siding[..siding.len().saturating_sub(2)]);
        js::sort_by(&mut roads, |a, b| (a - b) * c.dir);
        let x = roads[index] * c.layout_sign(d);
        r.approach(end, f.x - f.dz * f.onto(x) - p.x, f.y - p.y, f.z + f.dx * f.onto(x) - p.z)
    };
    let (down, up) = (approach(&hub.down, 0), approach(&hub.up, 1));
    // At the ladder the connector crosses the down road and then merges
    // with the up road. Its final turnout is scenery only.
    let ktx = hub.ktx.ladder(CROSSOVER, &hub.up, &up);
    (down, up, ktx)
}

// The Seoul express runs beside these tracks, down to four metres away and
// up to two metres lower. Width of the deck on one side which leaves it room.
fn deck_reach(b: &Batch, p: &YongsanPoint, s: f64, k: f64) -> f64 {
    let c = &b.course;
    let Some(han) = &c.track.han else { return 2.9 };
    let near = han.yongsan + c.dir * s;
    let (d, q) = cross_section(c, p.x, p.z, near);
    let (_, edge) = cross_section(c, p.x - p.dz * k, p.z + p.dx * k, near);
    let mut reach = 2.9;
    for a in road_axes(c, d, true) {
        let apart = (a - q) * js::sign(edge - q);
        // A road which is any closer is about to join this one, at its level.
        if apart > 3.2 {
            reach = js::min(reach, apart - 1.75);
        }
    }
    reach
}

/// 빔 사이의 거리. 고가의 반지름 200 m쯤에서 33 m를 곧게 걸면 전선이 집전판을 벗어난다. 간격은 추정이다.
const HIGH_SPAN: f64 = 24.;
const LOW_SPAN: f64 = 42.;
/// 빔에서 전선을 선로의 가운데에서 비켜 잡는 거리. 굽은 곳에서는 바깥쪽이다.
fn pulled(r: &YongsanTrack, s: f64) -> f64 {
    let (p, half) = (r.point(s), 12.);
    let [a, z] = [r.point(js::max(r.start, s - half)), r.point(js::min(r.end, s + half))];
    let bow = ((z.z + a.z) / 2. - p.z) * p.dx - ((z.x + a.x) / 2. - p.x) * p.dz;
    if js::abs(bow) > half * half / 3200. {
        return -0.2 * js::sign(bow);
    }
    if js::round(s / HIGH_SPAN) % 2. == 0. { 0.2 } else { -0.2 }
}
/// `r`의 빔에서 옆 선로 `pair`를 바라본 자리의 거리.
fn across(p: &YongsanPoint, pair: &YongsanTrack, s: f64) -> f64 {
    let q = pair.point(s);
    s - (q.x - p.x) * p.dx - (q.z - p.z) * p.dz
}
fn beams(from: f64, to: f64, spacing: f64) -> impl Iterator<Item = f64> {
    js::upto(from, to, spacing)
}
/// 전선을 잡는 자리들. 빔이 없는 긴 틈은 고르게 나눈다.
fn held(r: &YongsanTrack, spacing: f64, beams: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut at: Vec<f64> = beams.into_iter().filter(|s| *s > r.start && *s < r.end).chain([r.start, r.end]).collect();
    js::sort_by(&mut at, |a, b| a - b);
    let mut out = vec![at[0]];
    for w in at.windows(2) {
        let count = js::max(1., js::ceil((w[1] - w[0]) / (spacing * 1.3)));
        out.extend(js::range_to(1., count).map(|k| w[0] + (w[1] - w[0]) * k / count));
    }
    out
}
/// 잡은 자리 사이를 곧게 지나는 전선의 점.
fn strung(r: &YongsanTrack, held: &[f64], s: f64, h: f64) -> Vector3 {
    let i = held.partition_point(|m| *m <= s).clamp(1, held.len() - 1);
    let (u, v) = (held[i - 1], held[i]);
    let [p, q] = [u, v].map(|m| offset(&r.point(m), pulled(r, m), h));
    let t = if v - u > 0.01 { (s - u) / (v - u) } else { 0. };
    *p.clone().lerp(q, t)
}

/// `laid`: 침목이 먼저 놓인 선로들. 거기 덮이는 침목은 자른다.
fn tracks(part: &Part, r: &YongsanTrack, side: i32, active: bool, branch: bool, held: &[f64], laid: &[&YongsanTrack]) {
    let Part { b, lo, hi } = *part;
    let (start, end) = (js::max(lo, r.start), js::min(hi, r.end));
    if end - start < 0.001 {
        return;
    }
    let upper = side != 0;
    // The skewed southern abutment clears the Line 1 down road last on
    // the west edge. Split at the bearing line, not at a batch midpoint.
    let bearing = r.bridge_end + if branch { 2. } else { 5. };
    let mut steps = vec![start, end];
    let step = if upper { 5. } else { 7. };
    let mut d = (start / step).ceil() * step;
    while d < end {
        if d > start {
            steps.push(d);
        }
        d += step;
    }
    if upper {
        steps.extend([r.bridge_start, bearing].into_iter().filter(|d| *d > start && *d < end));
    }
    js::sort_by(&mut steps, |u, v| u - v);
    for j in 1..steps.len() {
        let (a, z) = (steps[j - 1], steps[j]);
        if z - a < 0.001 {
            continue;
        }
        let m = (a + z) / 2.;
        let p = &r.point(m);
        let bar = chord(b, r.point(a), r.point(z));
        let bridge = upper && m >= r.bridge_start && m < bearing;
        let single = branch && side == -1 && m < -777.;
        let edge = if branch {
            if side < 0 { m < -306. } else { m < -418. }
        } else {
            side > 0 || m < -418. || m > -268.
        };
        if !active {
            // Beside and across the pair of the Gyeongui–Jungang Line it lies in their ballast.
            // 한 지도에서는 나란한 본선과 같은 자갈이다.
            let shared = b.course.line.shared || branch && m > -430. && b.course.line.code == "Kc";
            let (stone, color) = if shared { (ballast(&b.kit), 0xc2bbb0) } else { (Mat::STONE, if upper { 0xb0a495 } else { 0x877966 }) };
            bar(stone, 0., -0.45, 3.9, 0.36, color);
            for sign in [-1., 1.] {
                bar(Mat::BASE, sign * 0.751, -0.115, 0.114, 0.16, 0x684941);
                bar(Mat::STEEL, sign * 0.751, -0.019, 0.078, 0.042, 0xb2b4ad);
            }
            // 묶음의 끝에서 잘려도 같은 직선 위에 있고, 칸 안의 빔에서만 꺾인다.
            let mut knots = vec![a];
            knots.extend(held.iter().copied().filter(|m| *m > a && *m < z));
            knots.push(z);
            for w in knots.windows(2) {
                for (h, color) in [(5.19, 0x574b39), (6.02, 0x4b4335)] {
                    b.rod(Mat::BASE, strung(r, held, w[0], h), strung(r, held, w[1], h), 0.015, color, 0.03);
                }
            }
            b.rod(Mat::STEEL, strung(r, held, m, 5.19), strung(r, held, m, 6.02), 0.011, 0x554839, 0.022);
        }
        if !upper {
            bar(Mat::STONE, 0., -2.93, 4.55, 4.64, 0x827965);
            continue;
        }
        let (left, right) = (deck_reach(b, p, m, -1.), deck_reach(b, p, m, 1.));
        let (mid, width) = ((right - left) / 2., left + right);
        bar(Mat::BASE, mid, -0.74, width, 0.46, 0x98988e);
        if bridge {
            bar(Mat::BASE, 0., -1.04, 5.45, 0.26, 0x565853);
            for k in [-1., 1.] {
                bar(Mat::PAINT, k * 1.94, -1.88, 0.23, 1.73, STEEL);
                bar(Mat::PAINT, k * 1.94, -2.71, 0.72, 0.16, FLANGE);
            }
            block(b, p, Mat::PAINT, 0., -1.76, 4.04, 1.18, 0.19, 0x38574f);
        } else {
            // Retaining walls follow the rising tracks from the turnout and
            // the Hyochang tunnel. Only the crossing itself is open underneath.
            let depth = js::max(2., p.y - 14.);
            bar(Mat::CEMENT, mid, -0.92 - depth / 2., width - 0.46, depth, CEMENT);
            block(b, p, Mat::BASE, mid, -0.9 - depth / 2., width - 0.3, depth, 0.24, 0x999b96);
        }
        let walls = if single {
            vec![-1., 1.]
        } else if edge {
            vec![side as f64]
        } else {
            vec![]
        };
        for k in walls {
            let c = &b.course;
            let fouls = |yongsan: f64, s: f64| {
                let (p, x) = (r.point(s), k * 2.76);
                on_road(c, p.x - p.dz * x, p.z + p.dx * x, yongsan + c.dir * s)
            };
            if c.track.han.as_ref().is_some_and(|h| [a, m, z].iter().any(|&s| fouls(h.yongsan, s))) {
                continue;
            }
            bar(Mat::BASE, k * 2.73, -0.41, 0.46, 0.65, CEMENT);
            bar(Mat::BASE, k * 2.76, -0.07, 0.52, 0.11, 0x979a90);
            for h in [0.28, 0.65, 1.04] {
                bar(Mat::STEEL, k * 2.78, h, 0.062, 0.058, IRON);
            }
            for d in [a, (a + z) / 2.] {
                let post = &r.point(d);
                block(b, post, Mat::BASE, k * 2.78, 0.49, 0.083, 1.18, 0.09, IRON);
                if bridge {
                    block(b, post, Mat::PAINT, k * 2.1, -1.89, 0.34, 1.53, 0.125, 0x628779);
                    block(b, post, Mat::STEEL, k * 2.64, -0.73, 0.17, 0.14, 0.22, 0x575751);
                }
            }
        }
    }
    if !active {
        let pitch = if upper { 0.676 } else { 0.81 };
        let mut i = (start / pitch).ceil();
        while i * pitch < end {
            let s = i * pitch;
            i += 1.;
            // 엇갈리는 곳의 침목은 `long_ties`가 여러 선로에 걸쳐 놓는다.
            if (branch || side < 0) && on_long_ties(r, laid.first().copied().unwrap_or(r), s) {
                continue;
            }
            // Once the rails overlap at a turnout, expose a single set of ties.
            for [u, v] in bare_ties(r, s, laid, 1.185) {
                block(b, &r.point(s), Mat::BASE, (u + v) / 2., if branch { -0.225 } else { -0.211 }, v - u, 0.123, 0.238, 0x918a7d);
            }
        }
    }
}

// Portal frames have the same contact height as the lower wires. The
// heads on the two pairs are independent until their approaches converge.
/// `beyond`: 왼쪽 기둥이 비켜 서야 할 바깥 선로.
fn portals(part: &Part, r: &YongsanTrack, from: f64, to: f64, pair: Option<&YongsanTrack>, ground: bool, beyond: Option<&YongsanTrack>) {
    let Part { b, lo, hi } = *part;
    for s in beams(from, to, if ground { LOW_SPAN } else { HIGH_SPAN }) {
        if s < lo || s >= hi || ground && s > -651. && s < -474. {
            continue;
        }
        let p = &r.point(s);
        // The two OSM polylines have different lengths. Project onto the
        // other centreline rather than imposing a constant track spacing.
        let mut width = 0.;
        let mut pulls = vec![pulled(r, s)];
        if let Some(pair) = pair {
            let s = across(p, pair, s);
            let other = pair.point(s);
            width = (other.z - p.z) * p.dx - (other.x - p.x) * p.dz;
            pulls.push(pulled(pair, s));
        }
        let place = |x: f64, h: f64, w: f64, height: f64, l: f64, c: u32| block(b, p, Mat::BASE, x, h, w, height, l, c);
        let left = js::min(0., beyond.and_then(|other| gap(r, other, s)).unwrap_or(0.)) - 2.57;
        for x in [left, width + 2.57] {
            // The Seoul express runs close to this approach. Hang the frame from
            // the other leg where one would stand on its track.
            let c = &b.course;
            let near = |yongsan: f64| on_road(c, p.x - p.dz * x, p.z + p.dx * x, yongsan + c.dir * s);
            if c.track.han.as_ref().is_some_and(|h| near(h.yongsan)) {
                continue;
            }
            place(x, 3.48, 0.23, 7.72, 0.23, 0x808582);
            place(x, 0.12, 0.48, 0.54, 0.48, CEMENT);
            place(x, 7.28, 0.28, 0.16, 0.28, FLANGE);
            for y in [2.12, 5.43, 6.19] {
                place(x, y, 0.273, 0.081, 0.274, 0x485051);
            }
        }
        for y in [6.61, 7.12] {
            place((left + width + 2.57) / 2., y, width + 2.71 - left, 0.09, 0.18, IRON);
        }
        let n = if pair.is_some() { 10 } else { 6 };
        for j in 0..n {
            let bay = (width + 2.57 - left) / n as f64;
            let x = left + j as f64 * bay;
            let (y0, y1) = if j % 2 != 0 { (7.12, 6.61) } else { (6.61, 7.12) };
            b.rod(Mat::STEEL, offset(p, x, y0), offset(p, x + bay, y1), 0.028, IRON, 0.058);
        }
        for (x, pull) in [0., width].into_iter().zip(pulls) {
            place(x, 6.31, 0.048, 0.64, 0.048, IRON);
            let k = if x > 0. { 1. } else { -1. };
            for j in 0..4 {
                place(x, 6.26 + j as f64 * 0.075, 0.21, 0.046, 0.21, 0x574535);
            }
            let (toe, root) = (x + pull, x + k * 1.04);
            place((toe + root) / 2., 5.26, js::abs(root - toe), 0.07, 0.07, IRON);
            // 조가선은 애자에서 비켜난 전선 위까지 짧은 팔로 잡는다.
            place(x + pull / 2., 6.03, js::abs(pull) + 0.05, 0.05, 0.05, IRON);
            b.rod(Mat::STEEL, offset(p, x + k, 5.27), offset(p, x + k * 2.53, 6.21), 0.045, IRON, 0.);
        }
    }
}

// The abutments and the walls dividing spans are parallel to the
// tracks BELOW. A normal pier across either upper pair would foul them.
// Distance along Line 1, offset to its right, length and the height of the top.
#[rustfmt::skip]
const WALLS: [[f64; 4]; 8] = [
    [-640., 48., 16., 29.94], [-609., 55., 18., 29.72],
    [-596., 24., 19., 30.69], [-571., 24., 20., 30.68],
    [-571., 7.76, 20., 30.77], [-541., 7.76, 22., 30.69],
    [-553., -4.2, 20., 30.63], [-524., -4.2, 22., 30.53],
];
const WALL: f64 = 1.16;
/// `d`에서 노선에 직각인 선이 고가를 받치는 벽을 지나는 곳들. 벽의 두 옆면까지의 거리이고 왼쪽부터 준다.
pub fn walls_across(c: &Course, d: f64) -> Vec<[f64; 2]> {
    let Some(hub) = junction(c) else { return vec![] };
    let own = c.frame(d);
    let mut out: Vec<[f64; 2]> = WALLS
        .into_iter()
        .filter_map(|[s, x, length, _]| {
            let p = hub.one_down.point(s);
            let at = offset(&p, x, 0.);
            let along = p.dx * own.dx + p.dz * own.dz;
            let t = ((own.x - at.x) * own.dx + (own.z - at.z) * own.dz) / along;
            // 벽머리의 기둥과 갓돌이 조금 더 나온다.
            if js::abs(t) > length / 2. + 0.3 {
                return None;
            }
            let (x, z) = (at.x + p.dx * t, at.z + p.dz * t);
            let q = own.flat((z - own.z) * own.dx - (x - own.x) * own.dz) * c.layout_sign(d);
            let half = WALL / 2. / js::abs(along);
            Some([q - half, q + half])
        })
        .collect();
    js::sort_by(&mut out, |a, b| a[0] - b[0]);
    out
}

fn supports(part: &Part, hub: &Junction) {
    let Part { b, lo, hi } = *part;
    for [s, x, length, top] in WALLS {
        if s < lo || s >= hi {
            continue;
        }
        let p = &hub.one_down.point(s);
        let h = top - p.y;
        block(b, p, Mat::CEMENT, x, (h - 6.) / 2., WALL, h + 6., length, 0xb5b1a6);
        block(b, p, Mat::BASE, x, h - 0.51, 1.54, 0.92, length + 0.23, 0x9d9c93);
        block(b, p, Mat::BASE, x, h - 0.12, 1.67, 0.24, length + 0.29, 0xd0cec3);
        let mut j = -length / 2. + 1.;
        while j < length / 2. {
            let q = &hub.one_down.point(s + j);
            block(b, q, Mat::CEMENT, x, (h - 2.) / 2., 1.44, h, 0.62, 0xaba99e);
            block(b, q, Mat::BASE, x, h - 1.17, 1.59, 0.62, 0.75, 0x999990);
            j += 2.75;
        }
    }
    // Short straight bays at the northern end of the Yongsan Line deck.
    for s in [-735., -709., -682., -655., -628.] {
        if s < lo || s >= hi {
            continue;
        }
        let p = &hub.down.point(s);
        let height = p.y - 16.;
        block(b, p, Mat::CEMENT, 2.12, -2.96, 9.76, 1.37, 1.78, CEMENT);
        for x in [-0.78, 5.02] {
            block(b, p, Mat::CEMENT, x, -3.38 - height / 2., 1.42, height, 1.62, 0xb8b8ac);
            block(b, p, Mat::BASE, x, -3.96, 2.04, 0.89, 1.74, 0x999c8e);
        }
    }
}

// Cable drums beside the northbound view and ivy on the outside of the
// east retaining wall. Dimensions and positions estimated from the cab.
fn equipment(part: &Part, hub: &Junction) {
    let Part { b, lo, hi } = *part;
    for s in [-483., -480.9, -478.8] {
        if s < lo || s >= hi {
            continue;
        }
        let p = &hub.one_down.point(s);
        let at = |x: f64| offset(p, x, 0.19);
        block(b, p, Mat::CEMENT, -7.75, -0.86, 2.24, 0.43, 2.13, 0x918d81);
        b.rod(Mat::BASE, at(-8.36), at(-7.14), 0.71, 0x385990, 0.);
        for x in [-8.4, -7.1] {
            b.rod(Mat::PAINT, at(x - 0.06), at(x + 0.06), 0.85, 0xc8a12a, 0.);
            b.rod(Mat::BASE, at(x - 0.09), at(x + 0.09), 0.22, 0xa37e2b, 0.);
            b.rod(Mat::BASE, at(x - 0.10), at(x + 0.10), 0.091, 0x574b37, 0.);
        }
    }
    for s in [-488., -471., -443., -414., -392., -364.] {
        if s < lo || s >= hi {
            continue;
        }
        let rng = random(-s * 137.);
        let roll = || rng.next();
        let spread = 2. + roll() * 4.;
        let mut j = -spread;
        while j <= spread {
            let p = hub.up.point(s + j);
            let depth = (p.y - 24.) * (0.21 + 0.73 * roll()) * (1. - 0.53 * j.abs() / spread);
            let mut k = 0.;
            while k < depth {
                let q = hub.up.point(s + j + roll() * 0.4);
                let side = 2.66 + roll() * 0.07;
                let centre = offset(&q, side, -0.96 - k - roll() * 0.36);
                let mut shape = *Matrix4::new().make_rotation_y(q.yaw + roll() * 0.5);
                let (w, h, l) = (0.37 + roll() * 0.39, 1.08 + roll() * 0.64, 0.64 + roll() * 0.48);
                shape.scale(v3(w, h, l)).set_position(centre.x, centre.y, centre.z);
                let color = [0x4e613b, 0x415333, 0x626e3c, 0x617646][(4. * roll()).floor() as usize];
                b.add(&LEAVES, super::season::turf(b, Mat::BASE), &shape, color);
                k += 0.72;
            }
            j += 0.49;
        }
    }
}

pub fn yongsan_flyover(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(hub) = &junction(c) else { return };
    if a >= hub.to || z <= hub.from {
        return;
    }
    let lo = ((if c.dir > 0. { a } else { z }) - hub.yongsan) * c.dir;
    let hi = lo + z - a;
    let part = &Part { b, lo, hi };
    let commuter = c.line.code == "Kc";
    // On the shared map either line lays its own way south of here, in both scenes.
    let ends = apart(c, "Kc", "K1", "용산");
    let past = lo >= YONGSAN_FAN + SKEW;
    if ends && !commuter && past {
        return;
    }
    if lo >= if commuter { -140. } else { -180. } || hi <= hub.ktx.start {
        return;
    }
    let (down, up, ktx) = &approaches(part, hub);
    let beside = |r: &YongsanTrack, pair: &YongsanTrack, from: f64, to: f64, spacing: f64| -> Vec<f64> {
        beams(from, to, spacing).map(|s| across(&r.point(s), pair, s)).collect()
    };
    let high = |from: f64, to: f64| beams(from, to, HIGH_SPAN);
    let downs = held(down, HIGH_SPAN, high(-951., -426.).chain(high(-261., -209.)));
    let ups = [beside(&hub.down, up, -951., -426., HIGH_SPAN), beside(ktx, up, -393., -284., HIGH_SPAN), beside(down, up, -261., -209., HIGH_SPAN)];
    let ups = held(up, HIGH_SPAN, ups.concat());
    let links = held(ktx, HIGH_SPAN, high(-1820., -772.).chain(high(-723., -425.)).chain(high(-393., -284.)));
    let spurs = held(&hub.spur, HIGH_SPAN, beside(&hub.ktx, &hub.spur, -723., -425., HIGH_SPAN));
    tracks(part, down, -1, commuter, false, &downs, &[]);
    tracks(part, up, 1, commuter, false, &ups, &[]);
    tracks(part, ktx, -1, false, true, &links, &[down, up]);
    tracks(part, &hub.spur, 1, false, true, &spurs, &[down, ktx]);
    let extra = straights(down, ktx);
    let [north, south, middle] = &extra;
    for (r, laid) in [(north, &[down, up, ktx][..]), (south, &[down, ktx, north][..]), (middle, &[down, up, ktx][..])] {
        tracks(part, r, 1, false, true, &held(r, HIGH_SPAN, beside(&hub.ktx, r, -393., -284., HIGH_SPAN)), laid);
    }
    let roads = &Roads { down, up, ktx, spur: &hub.spur, straights: &extra };
    works(b, lo, hi, roads);
    long_ties(b, [lo, hi], hub.yongsan, commuter, roads);
    if commuter && !(ends && past) {
        let end = |r: &YongsanTrack| if ends { to_the_fan(c, r) } else { r.clone() };
        let to = if ends { YONGSAN_FAN } else { -160. };
        let (first, second) = (end(&hub.one_down), end(&hub.one_up));
        tracks(part, &first, 0, false, false, &held(&first, LOW_SPAN, beams(-1279., to, LOW_SPAN)), &[]);
        tracks(part, &second, 0, false, false, &held(&second, LOW_SPAN, beside(&hub.one_down, &second, -1279., to, LOW_SPAN)), &[]);
        portals(part, &hub.one_down, -1279., to, Some(&hub.one_up), true, None);
    }
    portals(part, &hub.down, -951., -426., Some(&hub.up), false, None);
    portals(part, &hub.ktx, -1820., -772., None, false, None);
    portals(part, &hub.ktx, -723., -425., Some(&hub.spur), false, None);
    portals(part, ktx, -393., -284., Some(up), false, Some(south));
    portals(part, down, -261., -209., Some(up), false, None);
    supports(part, hub);
    equipment(part, hub);
}

/// The roads of the other line that this model and `yongsan_yard_beside` draw at `d`:
/// distance to the right of the player's rails and height over them.
pub fn flyover_roads(c: &Course, d: f64) -> Vec<[f64; 2]> {
    let Some(hub) = junction(c).filter(|_| apart(c, "Kc", "K1", "용산")) else { return vec![] };
    let s = (d - hub.yongsan) * c.dir;
    if s < -1000. || !before_the_fan(c, d) {
        return vec![];
    }
    let own = c.frame(d);
    let seen = |x: f64, y: f64, z: f64| [cross_section(c, x, z, d).1, y - own.y];
    let commuter = c.line.code == "Kc";
    let pair = if commuter { [&hub.one_down, &hub.one_up] } else { [&hub.down, &hub.up] };
    let mut out: Vec<[f64; 2]> = pair
        .into_iter()
        .map(|r| {
            let mut s = s;
            for _ in 0..4 {
                let p = r.point(s);
                s += (d - cross_section(c, p.x, p.z, d).0) * c.dir;
            }
            let p = r.point(s);
            seen(p.x, p.y, p.z)
        })
        .collect();
    if let Some((line, han)) = line_one(c).and_then(|line| Some((line, line.track.han.as_ref()?))) {
        let near = han.yongsan + s * line.dir;
        let (u, _) = cross_section(line, own.x, own.z, near);
        out.extend(yongsan_north_axes(line, u).into_iter().flatten().map(|x| {
            let p = line.place(u, x * line.layout_sign(u), 0.);
            seen(p.x, line.frame(u).y, p.z)
        }));
    }
    out
}
