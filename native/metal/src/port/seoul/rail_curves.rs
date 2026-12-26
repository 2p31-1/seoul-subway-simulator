//! src/seoul/rail-curves.ts
use crate::course::{Track, TrackStop};
use crate::js;
use crate::lines::{Line, mix, smoothstep};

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

// OSM vertices sit on the rail, but the straight chords between them make
// every bend a polygon. Bend a stiff rail through the vertices instead:
// among all roads within a tolerance of the map, take the one whose
// curvature changes least along its length. A bend becomes one arc whose
// curvature rises and falls gradually at either end like a transition curve,
// and digitising noise of the same size cannot make an S-bend.
//
// Each axis minimises sum(w*(p-q)^2)+sum(third difference^2). The weight is
// stationary at w=stiffness*(error/tolerance)^4/tolerance^2, a sixth-power
// well that leaves small errors free and stops short of twice the tolerance.
// The normal equations are banded and are factored as LDL' once per pass.
const STIFFNESS: f64 = 1e-7;
const PASSES: usize = 10;

/// One row of the factored equations: pivot, the three columns of L to its
/// left, then the shift along x and z.
#[derive(Clone, Copy, Default)]
struct Row {
    pivot: f64,
    a: f64,
    b: f64,
    c: f64,
    u: f64,
    v: f64,
}

pub fn fair_rails(x: &mut [f64], z: &mut [f64], tolerance: &mut [f64], tightest: Option<&[f64]>) {
    let n = x.len();
    if n < 8 {
        return;
    }
    // Solve for the shift p-q rather than p. With weights this small, the
    // rounding of coordinates tens of kilometres from the origin shows.
    let mut right = vec![[0f64; 2]; n];
    for i in 0..n - 3 {
        for (axis, q) in [&*x, &*z].into_iter().enumerate() {
            let k = 3. * (q[i + 1] - q[i + 2]) + (q[i + 3] - q[i]);
            right[i][axis] += k;
            right[i + 1][axis] -= 3. * k;
            right[i + 2][axis] += 3. * k;
            right[i + 3][axis] -= k;
        }
    }
    let mut w = vec![STIFFNESS; n];
    let mut rows = vec![Row::default(); n];
    let last = if tightest.is_some() { PASSES + 8 } else { PASSES };
    for pass in 0..last {
        // The three rows above, nearest first.
        let [mut r1, mut r2, mut r3] = [Row::default(); 3];
        for i in 0..n {
            // Rows of D'D for the third difference, short at either end.
            let below = n - 1 - i;
            let diagonal = match i.min(below) {
                0 => 1.,
                1 => 10.,
                2 => 19.,
                _ => 20.,
            };
            let mut r = Row { pivot: diagonal + w[i], u: right[i][0], v: right[i][1], ..Row::default() };
            if i > 2 {
                r.c = -1. / r3.pivot;
                r.pivot -= r.c * r.c * r3.pivot;
                r.u -= r.c * r3.u;
                r.v -= r.c * r3.v;
            }
            if i > 1 {
                let second = if (i - 2).min(below) == 0 { 3. } else { 6. };
                r.b = (second - if i > 2 { r.c * r3.pivot * r2.a } else { 0. }) / r2.pivot;
                r.pivot -= r.b * r.b * r2.pivot;
                r.u -= r.b * r2.u;
                r.v -= r.b * r2.v;
            }
            if i > 0 {
                let first = match (i - 1).min(below) {
                    0 => -3.,
                    1 => -12.,
                    _ => -15.,
                };
                let far = if i > 1 { r.b * r2.pivot * r1.a } else { 0. };
                let further = if i > 2 { r.c * r3.pivot * r1.b } else { 0. };
                r.a = (first - far - further) / r1.pivot;
                r.pivot -= r.a * r.a * r1.pivot;
                r.u -= r.a * r1.u;
                r.v -= r.a * r1.v;
            }
            rows[i] = r;
            (r1, r2, r3) = (r, r1, r2);
        }
        let [mut r1, mut r2, mut r3] = [Row::default(); 3];
        for r in rows.iter_mut().rev() {
            r.u = r.u / r.pivot - r1.a * r1.u - r2.b * r2.u - r3.c * r3.u;
            r.v = r.v / r.pivot - r1.a * r1.v - r2.b * r2.v - r3.c * r3.v;
            (r1, r2, r3) = (*r, r1, r2);
        }
        if pass == last - 1 {
            break;
        }
        if let Some(tightest) = tightest {
            relax(x, z, &rows, tolerance, tightest);
        }
        for i in 0..n {
            let t = tolerance[i] * tolerance[i];
            let r = (rows[i].u * rows[i].u + rows[i].v * rows[i].v) / t;
            w[i] = js::max(1e-12, js::min(1., js::cbrt(w[i] * w[i] * STIFFNESS * r * r / t)));
        }
    }
    for i in 0..n {
        x[i] += rows[i].u;
        z[i] += rows[i].v;
    }
}

// Plans of a bored tunnel can cut a corner into a few short chords. Where
// the fitted bend is tighter than trains of this line can take, let the rail
// leave the map further on both sides, up to eight metres. Zero in tightest
// keeps the tolerance as it is.
fn relax(x: &[f64], z: &[f64], rows: &[Row], tolerance: &mut [f64], tightest: &[f64]) {
    let (n, reach) = (x.len(), 40);
    let mut done = 0;
    for i in 7..n.saturating_sub(7) {
        let limit = tightest[i];
        if limit == 0. {
            continue;
        }
        let (p, q) = (i - 7, i + 7);
        let dx = x[p] + rows[p].u + x[q] + rows[q].u - 2. * (x[i] + rows[i].u);
        let dz = z[p] + rows[p].v + z[q] + rows[q].v - 2. * (z[i] + rows[i].v);
        // Second difference over 14 m, on the two-metre grid.
        if (dx * dx + dz * dz) * limit * limit <= 196. * 196. {
            continue;
        }
        let end = (n - 1).min(i + reach);
        for j in done.max(i.saturating_sub(reach))..=end {
            if tightest[j] != 0. {
                tolerance[j] = js::min(8., tolerance[j] * 1.3);
            }
        }
        done = end + 1;
    }
}

/// OSM의 꺾인 점 `q`를 둥글린 곳. 지도는 분기기를 한 점의 꺾임으로 적지만 실제 레일은 곡선으로 돈다.
/// 꺾인 각에서 번호를 얻고(1/N = 2 tan(각/2)), 반지름은 리드 곡선의 기하인 2·궤간·N²로 둔다. 곡선은
/// 양옆 변의 절반을 넘지 못하므로, 점이 촘촘한 보통 곡선은 거의 움직이지 않는다.
pub fn rounded([p, q, r]: [[f64; 2]; 3]) -> [f64; 2] {
    const GAUGE: f64 = 1.435;
    let leg = |to: [f64; 2]| {
        let (x, z) = (to[0] - q[0], to[1] - q[1]);
        let far = js::hypot(&[x, z]);
        ([x / far, z / far], far)
    };
    let ((a, m), (b, n)) = (leg(p), leg(r));
    let half = (js::PI - (a[0] * b[0] + a[1] * b[1]).clamp(-1., 1.).acos()) / 2.;
    if !half.is_finite() || half < 1e-4 {
        return q;
    }
    let number = 0.5 / half.tan();
    let tangent = (2. * GAUGE * number * number * half.tan()).min(m / 2.).min(n / 2.);
    // 원호의 가운데는 꺾인 점에서 두 변의 가운데 쪽으로 이만큼 들어온다.
    let inward = tangent * (half / 2.).tan();
    let (x, z) = (a[0] + b[0], a[1] + b[1]);
    let size = js::hypot(&[x, z]);
    [q[0] + x / size * inward, q[1] + z / size * inward]
}
/// 1호선의 줄기가 지상에서 지도의 점을 이보다 멀리 지나면 그 둘레만 여유를 줄여 다시 맞춘다. 줄기 전체의 여유를
/// 줄이면 곧은 곳까지 지도의 잔떨림을 따라간다.
const FARTHEST: f64 = 0.47;
struct Fit<'a> {
    x: &'a mut [f64],
    z: &'a mut [f64],
    /// 맞추기 전의 점과 여유.
    from: [Vec<f64>; 2],
    tolerance: Vec<f64>,
    tightest: Vec<f64>,
}
impl Fit<'_> {
    /// 맞춘 레일에서 `at` 둘레의 점 `p`까지.
    fn away(&self, at: usize, p: XY) -> f64 {
        let near = at.saturating_sub(10)..(at + 10).min(self.x.len() - 1);
        let to = near.map(|i| {
            let (a, b) = (self.x[i], self.z[i]);
            let (dx, dz) = (self.x[i + 1] - a, self.z[i + 1] - b);
            let t = js::max(0., js::min(1., ((p[0] - a) * dx + (p[1] - b) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[a + t * dx - p[0], b + t * dz - p[1]])
        });
        to.fold(f64::INFINITY, js::min)
    }
    /// 앞뒤 600 m를 다시 풀고, 양 끝 200 m에서 먼저 맞춘 레일로 잇는다.
    fn again(&mut self, at: usize) {
        const REACH: usize = 300;
        const TIGHT: f64 = 40.;
        const SEAM: f64 = 100.;
        let (a, b) = (at.saturating_sub(REACH), (at + REACH).min(self.x.len()));
        for i in a..b {
            self.tolerance[i] *= 0.75 + 0.25 * js::min(1., i.abs_diff(at) as f64 / TIGHT);
        }
        let [mut x, mut z] = [0, 1].map(|k| self.from[k][a..b].to_vec());
        fair_rails(&mut x, &mut z, &mut self.tolerance[a..b].to_vec(), Some(&self.tightest[a..b]));
        for i in a..b {
            let inside = |far: usize, end: bool| if end { 1. } else { smoothstep(0., SEAM, far as f64) };
            let w = js::min(inside(i - a, a == 0), inside(b - 1 - i, b == self.x.len()));
            self.x[i] = mix(self.x[i], x[i - a], w);
            self.z[i] = mix(self.z[i], z[i - a], w);
        }
    }
}
/// What the map allows at one point of the two-metre grid.
#[derive(Clone, Copy, Default)]
struct Room {
    tolerance: f64,
    slack: f64,
    dx: f64,
    dz: f64,
}

// How far the fitted rail may leave the map, in metres. Aerial photographs
// place an open track within about half a metre, while an underground
// alignment is drawn from plans. Surveyed yards carry structures at fixed
// coordinates, so stay close to the mapped rail there.
pub const YARD_TOLERANCE: f64 = 0.2;
pub fn ease_rail_curves(
    x: &mut [f64], z: &mut [f64], tunnels: &[u8], line: &Line, track: &Track, half_platform: &dyn Fn(&TrackStop) -> f64, step: f64,
    margin: f64,
) {
    let (n, path) = (x.len(), &track.path);
    // Curvature of the circle through each vertex and its neighbours.
    let mut bends = vec![0f64; path.len()];
    for (i, w) in path.windows(3).enumerate() {
        let [[u, v, s], [a, b, _], [p, q, e]] = [w[0], w[1], w[2]];
        let (dx, dz, ex, ez) = (a - u, b - v, p - a, q - b);
        bends[i + 1] = 2. * js::atan2(dx * ez - dz * ex, dx * ex + dz * ez) / (e - s);
    }
    // Line 1 on the shared map keeps within half a metre of every mapped point.
    // The fit stops short of twice the tolerance, plus the slack of a chord.
    let open = if line.code.starts_with("K1") && track.rise.is_some() { 0.15 } else { 0.45 };
    let mut room = vec![Room::default(); n];
    let mut j = 0;
    for (i, r) in room.iter_mut().enumerate() {
        let d = i as f64 * step - margin;
        while j + 2 < path.len() && path[j + 1][2] < d {
            j += 1;
        }
        let ([a, b, s], [u, v, e]) = (path[j], path[j + 1]);
        let length = e - s;
        let f = (d - s) / length;
        r.tolerance = if tunnels[i] != 0 { 2. } else { open };
        if f <= 0. || f >= 1. {
            continue;
        }
        // Put the chord of a steady bend back on its arc. Where only one end
        // turns, the map cannot tell a straight from a bend: allow for both.
        // Bends are drawn with closer points, so a long chord is a straight.
        let (p, q) = (bends[j], bends[j + 1]);
        let rise = f * (1. - f) * js::min(length * length, 150f64.powi(4) / (length * length)) / 2.;
        let steady = if p * q > 0. { js::sign(p) * js::min(1.5, rise * js::min(p.abs(), q.abs())) } else { 0. };
        r.dx = steady * (v - b) / length;
        r.dz = -steady * (u - a) / length;
        r.slack = js::min(1., rise * js::max(p.abs(), q.abs()) - steady.abs());
    }
    let mut hold = |a: f64, b: f64, limit: f64, exact: bool| {
        let from = js::max(0., ((a + margin) / step).floor());
        let to = js::min((n - 1) as f64, ((b + margin) / step).ceil());
        for d in js::through(from, to, 1.) {
            let r = &mut room[d as usize];
            r.tolerance = js::min(r.tolerance, limit);
            if exact {
                (r.slack, r.dx, r.dz) = (0., 0., 0.);
            }
        }
    };
    for s in &track.stops {
        let half = half_platform(s) + 24.;
        let station = &line.stops[s.i];
        hold(s.d - half, s.d + half, 1., false);
        // Rails shared with the model of a yard or of another service.
        if line.code.starts_with("K1") && station.name == "구로" {
            hold(s.d - 1500., s.d + 1500., YARD_TOLERANCE, false);
        }
        if line.code == "K1" && station.name == "구일" {
            hold(s.d - 500., s.d + 500., YARD_TOLERANCE, true);
        }
        // The rebuilt terminal at Incheon stands on straight parallel tracks.
        if line.code == "K1" && station.code == "161" {
            hold(s.d - half - 120., s.d + half + 120., 0.01, true);
        }
        if station.code == "K119" {
            hold(s.d - 700., s.d + 700., YARD_TOLERANCE, true);
            // The points of the loops are smooth already, and the mains are measured from them.
            if line.shared {
                hold(s.d - 215., s.d + 265., 0.03, true);
            }
        }
        // The points of these loops are made together with the distance to the through roads.
        if let Some(reach) = super::map::through::reach(line, &station.code) {
            hold(s.d - reach, s.d + reach, 0.03, true);
        }
        // 마천지선은 강동에서 5호선의 선로 그대로 갈라진다.
        if line.shared && line.code == "K5M" && station.name == "강동" {
            let [from, to] = super::map::LAID_FROM_GANGDONG;
            hold(s.d + from, s.d + to, 0.03, true);
        }
        // 청량리에서는 경춘선과 수인분당선이 한 섬의 두 쪽에 선다. 승강장은 곧고, 그 앞의 굽은
        // 선로에 맞추느라 섬이 옆 선로 쪽으로 밀리지 않아야 한다.
        if line.shared && matches!(&*line.code, "Kf" | "Kd") && station.name == "청량리" {
            hold(s.d - 200., s.d + 200., YARD_TOLERANCE, true);
            // 두 선로가 저마다 허용 값까지 휘면 열차와 섬의 가장자리가 0.1 m 가까이 어긋난다.
            hold(s.d - 85., s.d + 85., 0.02, true);
        }
    }
    let at = |name: &str| track.stops.iter().find(|s| line.stops[s.i].name == name).map(|s| s.d);
    if let (Some(from), Some(to)) = (at("효창공원앞"), at("용산")) {
        hold(js::min(from, to), js::max(from, to), YARD_TOLERANCE, true);
    }
    if let Some(han) = &track.han {
        let (yongsan, noryangjin) = (han.yongsan, han.noryangjin);
        hold(js::min(yongsan, noryangjin) - 700., js::max(yongsan, noryangjin) + 700., YARD_TOLERANCE, false);
        // North of Yongsan the scenery has its own copy of both Line 1 tracks.
        let north = yongsan + js::sign(yongsan - noryangjin) * 1500.;
        hold(js::min(yongsan, north), js::max(yongsan, north), YARD_TOLERANCE, true);
    }
    // The crossover beyond Gaebong (guro_alignment). Four fixed roads are drawn
    // relative to this diagonal, so it keeps its length.
    let diagonal = path.iter().find(|p| p[0] == -11377.2 || p[0] == -11374.7);
    if let Some(p) = diagonal.filter(|_| line.code == "K1") {
        hold(p[2] - 90., p[2] + 90., 0.05, true);
    }
    // Roads of the map are smooth already.
    if let Some(rails) = &track.rails {
        hold(rails.from, rails.to, 0.01, true);
    }
    let slope = 0.01 * step;
    let mut tolerance: Vec<f64> = room.iter().map(|r| r.tolerance).collect();
    for i in 1..n {
        tolerance[i] = js::min(tolerance[i], tolerance[i - 1] + slope);
    }
    for i in (0..n - 1).rev() {
        tolerance[i] = js::min(tolerance[i], tolerance[i + 1] + slope);
    }
    for (i, r) in room.iter().enumerate() {
        tolerance[i] += r.slack;
        x[i] += r.dx;
        z[i] += r.dz;
    }
    // Assumed design minima: the oldest downtown bends, later metros, light rail.
    // The map of the GTX turns 12 to 15 degrees at single points between straights of 400 to 700 m,
    // which no train at 180 km/h could follow. 900 m is the least for 150 km/h on a slab
    // (철도의 건설기준에 관한 규정 제6조); how it was really built was not found.
    let radius = match line.code.as_bytes().get(1) {
        _ if line.code == "Ko" => 900.,
        Some(b'1' | b'2') => 140.,
        Some(b'b' | b'j' | b'k' | b'l' | b'm' | b'n' | b'p') => 60.,
        _ => 180.,
    };
    let mut tightest: Vec<f64> = tunnels.iter().map(|t| if *t != 0 { radius } else { 0. }).collect();
    for s in &track.stops {
        let half = half_platform(s);
        let from = js::max(0., ((s.d - half + margin) / step).floor()) as usize;
        let to = (((s.d + half + margin) / step).ceil() as usize + 1).min(n);
        if from < to {
            tightest[from..to].fill(0.);
        }
    }
    let from = [x.to_vec(), z.to_vec()];
    fair_rails(x, z, &mut tolerance, Some(&tightest));
    if !(line.code.starts_with("K1") && track.rise.is_some()) {
        return;
    }
    let mut fit = Fit { x, z, from, tolerance, tightest };
    for w in path.windows(3) {
        let at = js::round((w[1][2] + margin) / step);
        if at < 0. || at >= n as f64 || tunnels[at as usize] != 0 {
            continue;
        }
        let p = rounded([w[0], w[1], w[2]].map(|p| [p[0], p[1]]));
        for _ in 0..4 {
            if fit.away(at as usize, p) < FARTHEST {
                break;
            }
            fit.again(at as usize);
        }
    }
}
