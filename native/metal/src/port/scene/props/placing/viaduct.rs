//! Shapes under the viaduct of Line 2 from Ttukseom to Guui: heads that
//! taper from the column, portal beams over Achasan-ro west of Seongsu, and the
//! yellow and black feet beside the carriageway. The hosts keep the places of
//! the piers and only call in here. Seen from the shuttle (#10656, #10658,
//! #10660), from the street (#13290, #13310, #13338, #13350, #12125, #13910)
//! and at Konkuk (#1488, #21306). The same heads and feet stand south of
//! Dangsan (#10475, #41174), and arches carry the lower deck of the Cheongdam
//! bridge beside Jayang (#18603, #18429). Line 4 stands on grey round columns
//! on both sides of Sanggye (#1384, #1385, #1428, #1430, #53496). Sizes are
//! estimates.
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::*;
use crate::course::{Course, Platform};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{UNITS, WHITE};
use crate::scene::stations::line2_finish::{Tile, finish};
use crate::scene::verge::{VergeLand, verge_land};
use crate::seoul::seongsu::{Junction, Row};

/// The stretches whose photographs show the heads and the feet.
const SEEN: [[u32; 2]; 4] = [[210, 211], [211, 212], [212, 213], [236, 237]];
const SEEN_4: [[u32; 2]; 2] = [[409, 410], [410, 411]];
/// Pale blue of the round columns east of Ttukseom (#13306, #13310).
const BLUE: u32 = 0xa3b9c4;
/// Bare concrete of those at Sanggye.
const GREY: u32 = 0xaaa79e;
/// Radius of a round column, and half the front of a square one.
pub(crate) const ROUND: f64 = 1.;
const SQUARE: [f64; 2] = [1.16, 0.96];
/// Half the side of a column west of Seongsu.
const PORTAL: f64 = 0.85;
/// How far from its column a head tapers, and an arch.
const RUN: f64 = 3.;
const CHAMFER: f64 = 1.;
/// From the middle of an arch to its legs, and half the front and side of one.
const LEG: [f64; 3] = [3., 0.73, 0.95];
/// Room for the traffic below, as for `rail_crosshead`.
const HEADROOM: f64 = 4.8;
/// A foot is painted where a carriageway comes this near to its middle.
const NEAR: f64 = 3.5;
/// Bottom and top of the paint above the ground, and how far off it is drawn.
const PAINT: [f64; 2] = [0.4, 2.3];
const FAR: f64 = 160.;
/// From the first row of the junction on, the portals reach over the street
/// up to this row. Further west the roads part.
const PORTALS: usize = 54;

/// The stretch of `SEEN` or `SEEN_4` around `d`.
fn seen(c: &Course, d: f64) -> Option<[u32; 2]> {
    let list = match &*c.line.code {
        "K2" => &SEEN[..],
        "K4" => &SEEN_4[..],
        _ => return None,
    };
    let p = c.before(d);
    let q = c.stations.get(p.index + 1)?;
    let (p, q) = (p.stop.code.parse::<u32>().ok()?, q.stop.code.parse::<u32>().ok()?);
    list.iter().copied().find(|s| *s == [p, q] || *s == [q, p])
}
/// The piers next to Seongsu, between its platforms and the junction, are square and bare
/// (#10657-10660).
fn round(c: &Course, d: f64) -> bool {
    seen(c, d).is_some_and(|s| SEEN_4.contains(&s) || s == [210, 211] && &*c.nearest(d).stop.code == "210")
}
/// Whether the column at `d` is round. All of the EverLine follows the stretch at Bopyeong
/// (46588, 46589). The other stretches are an estimate.
pub(crate) fn round_pier(c: &Course, d: f64) -> bool {
    !WEB_LOOK && (round(c, d) || c.line.code == "Kk")
}
pub(crate) fn round_color(c: &Course) -> u32 {
    match &*c.line.code {
        "K4" => GREY,
        "Kk" => 0xb7b3a9,
        _ => BLUE,
    }
}

/// A beam on one or two columns whose underside falls towards each of them.
#[derive(Clone, Debug)]
struct Head {
    /// Middle of its top over the first column.
    at: Vector3,
    /// The way it runs, in the plan.
    across: [f64; 2],
    /// Columns and ends, along `across`, and half the width of a column.
    posts: Vec<f64>,
    ends: [f64; 2],
    wide: f64,
    /// Height at the tip and what is added at a column.
    depth: f64,
    drop: f64,
    /// Half its width along the track.
    half: f64,
    /// How far from its columns it tapers.
    run: f64,
}
impl Head {
    fn point(&self, r: f64, y: f64, t: f64) -> Vector3 {
        let [x, z] = self.across;
        v3(self.at.x + x * r - z * t, self.at.y + y, self.at.z + z * r + x * t)
    }
    fn low(&self) -> f64 {
        self.at.y - self.depth - self.drop
    }
    /// Places along the beam and its height there.
    fn profile(&self) -> Vec<[f64; 2]> {
        let [lo, hi] = self.ends;
        let height = |u: f64| self.depth + self.drop * js::max(0., 1. - u / self.run);
        let mut out = vec![];
        for (i, &post) in self.posts.iter().enumerate() {
            let [left, right] = [js::max(lo, post - self.wide), js::min(hi, post + self.wide)];
            // Two tapers meet half way between the columns.
            let from = if i == 0 { lo } else { (self.posts[i - 1] + post) / 2. };
            let to = self.posts.get(i + 1).map_or(hi, |next| (post + next) / 2.);
            let before = js::max(0., left - from);
            let after = js::max(0., to - right);
            if before > self.run {
                out.push([from, self.depth]);
            }
            let (u, v) = (js::min(before, self.run), js::min(after, self.run));
            out.extend([[left - u, height(u)], [left, height(0.)], [right, height(0.)], [right + v, height(v)]]);
            if after > self.run {
                out.push([to, self.depth]);
            }
        }
        out
    }
    /// Whether lorries pass below it.
    fn roomy(&self, land: Option<&VergeLand>) -> bool {
        let Some(ground) = land.and_then(|l| l.ground.as_ref()) else { return true };
        let [lo, hi] = self.ends;
        [lo, (lo + hi) / 2., hi].iter().all(|r| {
            let p = self.point(*r, 0., 0.);
            self.low() - ground(p.x, p.z) >= HEADROOM
        })
    }
    /// Whether a lower road of the junction passes too close below it.
    fn blocked(&self, row: &Row) -> bool {
        let [lo, hi] = self.ends;
        // The top lies 1.5 m below the rail of its own road.
        row.iter().filter(|q| q[1] < self.at.y + 1.).any(|q| {
            let r = (q[0] - self.at.x) * self.across[0] + (q[2] - self.at.z) * self.across[1];
            r > lo - 1.9 && r < hi + 1.9 && self.low() < q[1] + 6.8
        })
    }
    fn draw(&self, b: &Batch, color: u32) {
        let line = self.profile();
        let [x, z] = self.across;
        let h = self.half;
        for w in line.windows(2) {
            let [[r, p], [s, q]] = [w[0], w[1]];
            if s - r < 0.01 {
                continue;
            }
            for way in [-1., 1.] {
                let t = way * h;
                face(b, [self.point(r, 0., t), self.point(s, 0., t), self.point(s, -q, t), self.point(r, -p, t)], v3(-z * way, 0., x * way), color);
            }
            face(b, [self.point(r, -p, -h), self.point(s, -q, -h), self.point(s, -q, h), self.point(r, -p, h)], v3(0., -1., 0.), color);
        }
        let [lo, hi] = [line[0], line[line.len() - 1]];
        for ([r, y], way) in [(lo, -1.), (hi, 1.)] {
            face(b, [self.point(r, 0., -h), self.point(r, 0., h), self.point(r, -y, h), self.point(r, -y, -h)], v3(x * way, 0., z * way), color);
        }
        face(b, [self.point(lo[0], 0., -h), self.point(hi[0], 0., -h), self.point(hi[0], 0., h), self.point(lo[0], 0., h)], v3(0., 1., 0.), color);
    }
}
/// A quad that is seen from the side of `out`.
fn face(b: &Batch, [p, q, r, s]: [Vector3; 4], out: Vector3, color: u32) {
    let (u, v) = ([r.x - p.x, r.y - p.y, r.z - p.z], [s.x - q.x, s.y - q.y, s.z - q.z]);
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    if n[0] * out.x + n[1] * out.y + n[2] * out.z < 0. {
        b.quad(Mat::CEMENT, p, s, r, q, color, 2.);
    } else {
        b.quad(Mat::CEMENT, p, q, r, s, color, 2.);
    }
}

/// Paint around the foot of a column at `x`, `z`, if traffic passes beside it.
/// `half` is half its size across and along the track, `None` a round one, and
/// `top` the height where it ends.
fn paint(b: &Batch, x: f64, z: f64, top: f64, across: [f64; 2], half: Option<[f64; 2]>) {
    if !WITH_STREETS {
        return;
    }
    let Some(land) = verge_land(&b.course) else { return };
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    if clear(x, z, NEAR) || land.water.as_ref().is_some_and(|wet| wet(x, z)) {
        return;
    }
    // Its heights count from the pavement, where one lies around the column.
    let y = ground(x, z);
    let y = y + super::pier_walk::over_walk(&b.course, x, z, y);
    let [low, high] = PAINT;
    if top < y + high + 0.3 {
        return;
    }
    ranged(b, v3(x, y, z), "Pier paint", [0., FAR], |b| {
        let key = finish(&b.kit, Tile::Hazard);
        let Some([wide, deep]) = half else {
            let size = 2. * ROUND + 0.05;
            b.solid(&UNITS.pillar, key, x, y + (low + high) / 2., z, size, high - low, size, WHITE, 0.);
            return;
        };
        let [ax, az] = across;
        for (n, out, side) in [([ax, az], wide, deep), ([-ax, -az], wide, deep), ([-az, ax], deep, wide), ([az, -ax], deep, wide)] {
            // To the right along the face, as seen from outside.
            let u = [n[1], -n[0]];
            let corner = |s: f64, h: f64| {
                let p = v3(x + n[0] * (out + 0.02) + u[0] * s, y + h, z + n[1] * (out + 0.02) + u[1] * s);
                // Four stripes to a picture, which rise by one in its height.
                (p, [s / 3.2, h / 0.8])
            };
            b.quad_uv(key, [corner(-side, low), corner(side, low), corner(side, high), corner(-side, high)], WHITE);
        }
    });
}

/// Under the crosshead that `rail_viaduct` has laid at `d` from `ends[0]` to
/// `ends[1]` of the line `x`. `platform` is the station above.
pub(crate) fn pier(b: &Batch, d: f64, x: f64, posts: &[f64], ends: [f64; 2], soffit: f64, platform: Option<&Platform>) {
    if !WEB_LOOK {
        under(b, d, x, posts, ends, soffit, platform);
    }
}
fn under(b: &Batch, d: f64, x: f64, posts: &[f64], ends: [f64; 2], soffit: f64, platform: Option<&Platform>) {
    let c = &*b.course;
    // The paint goes on below the platforms of Dangsan (#41174) and past Guui.
    let beyond = platform.is_none() && super::pier_feet::beyond_guui(c, d);
    if seen(c, d).is_none() && !beyond && platform.is_none_or(|p| &*p.stop.code != "237") {
        return;
    }
    // 배치를 옮기는 곳(warp.rs)에서는 배치의 1 m가 땅 위의 1 m가 아니다. 가운데에서 1 m를 재어 곱하면 차도 건너에 선
    // 기둥에서 1 m 넘게 밀려, 띠가 기둥을 벗어나거나 차도에서 멀다고 빠진다. 기둥처럼 저마다의 자리를 땅에서 잰다.
    let (f, side) = (b.frame(d), b.layout_sign(d));
    let out = |r: f64| (f.onto((x + r) * side) - f.onto(x * side)) * side;
    let p = b.coord(d, x, soffit);
    let across = [-f.dz * side, f.dx * side];
    // Below a platform the columns stay square.
    let round = platform.is_none() && round(c, d);
    if platform.is_none() && !beyond {
        let wide = if round { ROUND } else { SQUARE[0] };
        let at = v3(p.x, p.y + 0.02, p.z);
        let head = Head { at, across, posts: posts.iter().map(|r| out(*r)).collect(), ends: ends.map(out), wide, depth: 0.05, drop: 0.92, half: 1.06, run: RUN };
        if head.roomy(verge_land(c).as_deref()) {
            head.draw(b, 0xbdb9b2);
        }
    }
    // Seongsu has paint of its own, and none was seen below Buramsan.
    if platform.is_none_or(|p| !matches!(&*p.stop.code, "211" | "409")) {
        for r in posts.iter().map(|r| out(*r)) {
            paint(b, p.x + across[0] * r, p.z + across[1] * r, p.y, across, (!round).then_some(SQUARE));
        }
    }
}

/// Column, head and portal of road `k` at row `i` west of Seongsu, in place of
/// the plain ones. `stands` tells which roads have a column in this row. False
/// where the plain ones stay.
pub(crate) fn junction_bent(b: &Batch, junction: &Junction, k: usize, i: usize, stands: &dyn Fn(usize) -> bool) -> bool {
    if WEB_LOOK || junction.yard.is_some() {
        return false;
    }
    bent(b, junction, k, i, stands);
    true
}
fn bent(b: &Batch, junction: &Junction, k: usize, i: usize, stands: &dyn Fn(usize) -> bool) {
    let land = verge_land(&b.course);
    let [x, y, z, _] = junction.rows[i][k];
    let across = right(&junction.rows, k, i);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let foot = ground.map_or_else(|| b.course.surface_level(junction.start + junction.sign * i as f64 * 5.), |g| g(x, z)) - 1.;
    let top = y - 1.6;
    b.block(Mat::SEOUL_PIER, x, (top + foot) / 2., z, 2. * PORTAL, top - foot, 2. * PORTAL, 0xa6a399, js::atan2(-across[1], across[0]));
    paint(b, x, z, top, across, Some([PORTAL; 2]));
    for mut head in heads(&junction.rows, k, i, stands) {
        if !head.roomy(land.as_deref()) {
            if head.posts.len() > 1 && k % 3 == 0 {
                continue;
            }
            head.drop = 0.;
        }
        head.draw(b, 0xada99f);
    }
}
/// Unit vector across road `k` at row `i`.
fn right(rows: &[Row], k: usize, i: usize) -> [f64; 2] {
    let (p, q) = (rows[i.saturating_sub(1)][k], rows[(i + 1).min(rows.len() - 1)][k]);
    unit([p[2] - q[2], q[0] - p[0]])
}
fn unit([x, z]: [f64; 2]) -> [f64; 2] {
    let n = js::hypot(&[x, z]);
    [x / n, z / n]
}
/// What rests on the column of road `k`: its head, which the two main roads
/// share, and the beam from a branch to the column of the main road beside it.
fn heads(rows: &[Row], k: usize, i: usize, stands: &dyn Fn(usize) -> bool) -> Vec<Head> {
    let row = &rows[i];
    let at = |down: f64| v3(row[k][0], row[k][1] - down, row[k][2]);
    let to = |j: usize| [row[j][0] - row[k][0], row[j][2] - row[k][2]];
    let gap = |j: usize| js::hypot(&to(j));
    let mut out = vec![];
    let single = Head { at: at(1.5), across: right(rows, k, i), posts: vec![0.], ends: [-2.32, 2.32], wide: PORTAL, depth: 0.9, drop: 0.7, half: 1., run: RUN };
    let twin = if k == 1 { 2 } else { 1 };
    let shared = (k == 1 || k == 2) && js::abs(row[1][1] - row[2][1]) < 0.3 && gap(twin) > 2. && gap(twin) < 6.;
    if !shared {
        out.push(single);
    } else if k == 1 {
        out.push(Head { across: unit(to(2)), posts: vec![0., gap(2)], ends: [-2.32, gap(2) + 2.32], ..single });
    }
    if k == 0 || k == 3 {
        let main = if k == 0 { 1 } else { 2 };
        let (rise, long) = (row[main][1] - row[k][1], gap(main));
        // Where the main road is already higher, its column goes on up from
        // the beam (#13338).
        if i < PORTALS && stands(main) && rise > -0.3 && rise < 3. && long > 4. && long < 13. {
            let ends = [-PORTAL - 0.1, long + PORTAL + 0.1];
            out.push(Head { at: at(1.52), across: unit(to(main)), posts: vec![0., long], ends, wide: PORTAL, depth: 1., drop: 0.8, half: 0.92, run: RUN });
        }
    }
    for head in &mut out {
        if head.blocked(row) {
            head.drop = 0.;
        }
    }
    out
}

/// Two square legs and the beam with cut corners between them, in place of the
/// round columns under the lower deck north of the river. `base` is the foot
/// below the rail. False where the round ones stay.
pub(crate) fn arch(b: &Batch, d: f64, middle: f64, base: f64) -> bool {
    !WEB_LOOK && arched(b, d, middle, base)
}
fn arched(b: &Batch, d: f64, middle: f64, base: f64) -> bool {
    let [reach, wide, deep] = LEG;
    // The crosshead above ends at -3.22 m.
    // `under`처럼 다리와 보의 끝을 저마다 땅에서 잰다. 가운데의 1 m를 곱하면 보의 끝이 다리에서 많게는 0.3~0.4 m 밀린다(셈).
    let (f, side) = (b.frame(d), b.layout_sign(d));
    let out = |r: f64| (f.onto((middle + r) * side) - f.onto(middle * side)) * side;
    let at = b.coord(d, middle, -3.2);
    let across = [-f.dz * side, f.dx * side];
    let (posts, ends) = (vec![out(-reach), out(reach)], [-reach - wide, reach + wide].map(out));
    let head = Head { at, across, posts, ends, wide, depth: 0.45, drop: 0.85, half: deep, run: CHAMFER };
    if !head.roomy(verge_land(&b.course).as_deref()) {
        return false;
    }
    for x in [-reach, reach] {
        b.box_(Mat::COLUMN, d, middle + x, (base - 3.) / 2., 2. * wide, -base - 3., 2. * deep, 0xa5a196);
    }
    head.draw(b, 0xa5a196);
    true
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::seongsu::{junction_piers, stands};
    use crate::scene::verge::set_verge_land;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::seongsu::seongsu_cell;
    use std::sync::{Arc, LazyLock};

    /// The lines ask it again for the roads of others, so it stays.
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());

    pub(in super::super) fn courses(line: &str) -> [Arc<Course>; 2] {
        let db = &*DATA;
        [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(db, line, start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }
    /// Level ground with a carriageway `gap` metres off.
    pub(in super::super) fn flat(level: f64, gap: f64) -> VergeLand {
        VergeLand {
            planting_clear: Box::new(|_, _, _| true),
            ground: Some(Box::new(move |_, _| level)),
            bores: None,
            under: None,
            rail_pier_clear: Some(Box::new(move |_, _, r| r < gap)),
            water: None,
            roof_at: None,
            street: None,
            yard: None,
            joins: None,
        }
    }
    /// The middle of the stretch between two stations.
    fn between(c: &Course, codes: [&str; 2]) -> f64 {
        let pair = c.stations.windows(2).find(|w| codes.iter().all(|k| w.iter().any(|s| s.stop.code == *k)));
        pair.map(|w| (w[0].d + w[1].d) / 2.).unwrap()
    }

    /// Every head rests on piers that were there before, a portal spans the
    /// street, and nothing that hangs lower than before reaches a train.
    #[test]
    fn heads_rest_on_the_piers_and_clear_the_trains() {
        for c in ["K2", "K2S"].into_iter().flat_map(courses) {
            let junction = seongsu_cell(&c, 0., c.length).unwrap();
            let feet = junction_piers(&c, 0., c.length);
            let mut portals = 0;
            for (i, row) in junction.rows.iter().enumerate().take(junction.rows.len() - 1) {
                for k in (0..4).filter(|k| stands(&junction, *k, i)) {
                    for head in heads(&junction.rows, k, i, &|k| stands(&junction, k, i)) {
                        for r in &head.posts {
                            let p = head.point(*r, 0., 0.);
                            assert!(feet.iter().any(|f| js::hypot(&[f[0] - p.x, f[1] - p.z]) < 0.01), "{} {i} {k}", c.line.code);
                        }
                        portals += usize::from(k % 3 == 0 && head.posts.len() == 2);
                        for [r, y] in head.profile().into_iter().filter(|_| head.drop > 0.) {
                            let p = head.point(r, -y, 0.);
                            let near = row.iter().filter(|q| js::hypot(&[q[0] - p.x, q[2] - p.z]) < 1.9);
                            assert!(near.into_iter().all(|q| p.y < q[1] - 0.3 || p.y > q[1] + 6.), "{} {i} {k}", c.line.code);
                        }
                    }
                }
            }
            assert!(portals >= 2, "{} {} {portals}", c.line.code, c.dir);
        }
    }
    /// 두 방향의 열차가 고가 밑에서 같은 교각을 본다. 차도의 자리는 땅의 좌표로 꾸민 것이라 두 방향에 같다.
    #[test]
    fn piers_stand_at_one_place_for_both_directions() {
        use crate::scene::rail_ground::{grid_start, rail_decks, rail_pier_site};
        use crate::scene::way::gap_at;
        if WEB_LOOK {
            return;
        }
        let (mut seen, mut moved, mut wrong) = (0, 0, vec![]);
        for line in ["K2", "K7"] {
            let [down, up] = courses(line);
            if up.track.lane.is_none() {
                continue;
            }
            // 역마다 앞뒤 `reach`까지의 기둥을 땅의 좌표로.
            let feet = |c: &Arc<Course>, code: &str, reach: f64| {
                let street = |x: f64, z: f64, _: f64| js::sin(x / 17.) * js::cos(z / 23.) > -0.3;
                set_verge_land(c, VergeLand { rail_pier_clear: Some(Box::new(street)), ..flat(0., 9.) });
                let st = c.stations.iter().find(|s| &*s.stop.code == code)?;
                let centre = |d: f64| gap_at(c, d) / 2.;
                let deck = rail_decks(c).iter().find(|p| st.d >= p.a && st.d < p.z).copied();
                let pitch = deck.map_or(27., |p| (p.z - p.a) / js::max(1., js::round((p.z - p.a) / 27.)));
                let origin = deck.map_or_else(|| grid_start(c, pitch), |p| p.a + pitch / 2.);
                let mut out = vec![];
                let mut i = js::ceil((st.d - reach - origin) / pitch);
                while origin + i * pitch < st.d + reach {
                    let at = origin + i * pitch;
                    i += 1.;
                    let Some(site) = rail_pier_site(c, at, &centre, &[0.]) else { continue };
                    for x in &site.posts {
                        let p = c.place(site.d, (centre(site.d) + x) * c.layout_sign(site.d), 0.);
                        out.push(([p.x, p.z], js::abs(site.d - at) > 1. || *x != 0.));
                    }
                }
                Some(out)
            };
            for st in down.stations.iter().filter(|s| s.outside) {
                let (Some(one), Some(other)) = (feet(&down, &st.stop.code, 100.), feet(&up, &st.stop.code, 180.)) else { continue };
                for (p, shifted) in one {
                    seen += 1;
                    moved += usize::from(shifted);
                    if !other.iter().any(|(q, _)| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.3) {
                        wrong.push(format!("{line} {} {:.1} {:.1}", st.stop.name, p[0], p[1]));
                    }
                }
            }
        }
        println!("기둥 {seen}, 차도를 피한 것 {moved}, 어긋난 것 {wrong:?}");
        assert!(seen > 50 && moved > 10, "{seen} {moved}");
        // 꾸민 차도의 가장자리에 몇 cm로 걸린 자리는 두 방향의 표본 차이로 갈릴 수 있다.
        assert!(wrong.len() * 50 <= seen, "{} of {seen}: {wrong:?}", wrong.len());
    }
    /// 순환선의 거리는 열차를 탄 역에서 시작하므로 그 역이 다리의 한가운데를 자를 수 있다. 어느 역에서 어느 쪽으로
    /// 타든 역의 교각은 실제 차도 사이의 한 자리에 선다. 시청은 굴 안이라, 거기서 탄 하행이 잣대다.
    #[test]
    fn a_station_keeps_its_piers_wherever_the_train_was_boarded() {
        use crate::scene::rail_ground::{pier_sites, rail_decks};
        use crate::scene::seoul_land::{LandData, rail_pier_clear};
        use crate::scene::way::gap_at;
        if WEB_LOOK {
            return;
        }
        const NEAR: f64 = 130.;
        let maps = LandData::load().unwrap();
        let stops: Vec<String> = DATA.route("K2").stops.iter().map(|s| s.code.to_string()).collect();
        let ride = |start: usize, dir: f64| {
            let (plan, tracks) = departure(&DATA, "K2", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            assert!(dir > 0. || c.track.lane.is_some(), "상행이 하행의 선형을 달리지 않는다");
            c
        };
        // 이 선형에서 보는 역 `code`의 가운데와 교각들.
        let feet = |code: &str, c: Arc<Course>| {
            let streets = maps.clone();
            let clear = move |x: f64, z: f64, r: f64| rail_pier_clear(&streets.streets, &streets.yards, x, z, r, false);
            set_verge_land(&c, VergeLand { rail_pier_clear: Some(Box::new(clear)), ..flat(0., 9.) });
            let at = c.stations.iter().find(|s| &*s.stop.code == code).unwrap().d;
            let centre = |d: f64| gap_at(&c, d) / 2.;
            let place = |d: f64, x: f64| {
                let p = c.place(d, (centre(d) + x) * c.layout_sign(d), 0.);
                [p.x, p.z]
            };
            let mut out = vec![];
            for i in -9..9 {
                let (a, z) = (at + 20. * f64::from(i), at + 20. * f64::from(i + 1));
                let Some(deck) = rail_decks(&c).iter().find(|p| (p.a..p.z).contains(&((a + z) / 2.))).copied() else { continue };
                let sites = pier_sites(&c, Some(deck), [a, z], &centre);
                for site in sites.iter().filter(|s| s.d >= a && s.d < z && s.d >= deck.a + 2. && s.d < deck.z - 2.) {
                    out.extend(site.posts.iter().map(|x| place(site.d, *x)));
                }
            }
            (place(at, 0.), out)
        };
        let far = |p: &[f64; 2], q: &[f64; 2]| js::hypot(&[p[0] - q[0], p[1] - q[1]]);
        for code in ["209", "210", "212", "213"] {
            let at = stops.iter().position(|s| s == code).unwrap();
            let (middle, base) = feet(code, ride(0, 1.));
            let count = base.iter().filter(|p| far(p, &middle) < NEAR).count();
            assert!(count >= 5, "{code}: {count}");
            // 시청에서 탄 상행, 앞 역과 뒤 역에서 이 역으로 오는 열차, 이 역에서 탄 열차.
            for (start, dir) in [(0, -1.), (at - 1, 1.), (at + 1, -1.), (at, 1.), (at, -1.)] {
                let c = ride(start, dir);
                let (_, other) = feet(code, c.clone());
                let lone = |a: &[[f64; 2]], b: &[[f64; 2]], reach: f64| -> Vec<[f64; 2]> {
                    let near = |p: &[f64; 2]| far(p, &middle) < NEAR;
                    a.iter().filter(|p| near(p) && !b.iter().any(|q| far(p, q) < reach)).copied().collect()
                };
                let apart = |b: &[[f64; 2]], reach: f64| [lone(&other, b, reach), lone(b, &other, reach)].concat();
                // 상행과 그 상행이 달리는 하행의 선형은 표본까지 같다.
                if dir < 0. {
                    let (_, down) = feet(code, c.map());
                    let wrong = apart(&down, 0.3);
                    assert!(wrong.is_empty(), "{code} {}에서 탄 상행: {wrong:.1?}", stops[start]);
                }
                // 탄 역이 다르면 표본이 몇 cm 달라, 차도나 계단에 그만큼으로 걸린 교각은 다음 자리(옆 1 m, 앞뒤 3 m)에 설
                // 수 있다. 네 역에서 셈한 그런 자리는 많아야 셋이다.
                let (wrong, lost) = (apart(&base, 0.3), apart(&base, 3.5));
                println!("{code} {}에서 {dir:+}: 기둥 {count}, 어긋난 것 {wrong:.1?}", stops[start]);
                assert!(wrong.len() * 2 <= count && lost.is_empty(), "{code} {} {dir}: {wrong:.1?} {lost:.1?}", stops[start]);
            }
        }
    }
    /// 의정부 경전철, 자기부상, 공항철도와 옆 노선의 고가도 그렇다. 그린 기둥을 그대로 견준다.
    #[test]
    fn piers_of_the_other_viaducts_stand_at_one_place_too() {
        use crate::scene::arex_west::arex_west_at;
        use crate::scene::other_lines::{line_code, other_roads, rise};
        use crate::scene::stations::neighbour::neighbour_roads;
        use crate::scene::way::viaduct;
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let own = |b: &Batch, a: f64, z: f64| viaduct(b, a, z);
        let beside = |b: &Batch, a: f64, z: f64| {
            for road in neighbour_roads(&b.course, a, z).into_iter().filter(|r| !r.self_drawn(&b.course, (a + z) / 2.)) {
                if let Some(lift) = road.lift() {
                    b.raised(lift, || road.bank(b));
                }
            }
        };
        let mut faults = vec![];
        // 노선, 토막의 길이, 있어야 할 기둥과 차도를 피한 기둥의 수.
        for (line, long, least, aside) in [("Kj", 40., 200, 20), ("Kp", 40., 100, 10), ("Ke", 40., 25, 3), ("Kd", 20., 6, 1)] {
            let [down, up] = courses(line);
            let lane = up.track.lane.as_ref().expect("the up trains share the course");
            let high = |d: f64| {
                let over = |i: usize| line_code(&down, i) == Some("K4") && rise(&down, i, d) > 3.2;
                other_roads(&down).any(|(i, [a, z])| (a..=z).contains(&d) && over(i))
            };
            let here = |mid: f64| match line {
                "Ke" => arex_west_at(&down, mid) && !down.tunnel(mid),
                "Kd" => high(mid),
                _ => true,
            };
            // 토막의 끝이 기둥의 자리와 겹치지 않게 어중간한 데서 시작한다.
            let parts: Vec<[f64; 2]> = js::upto(1.3, down.length - long, long).map(|a| [a, a + long]).filter(|[a, z]| here((a + z) / 2.)).collect();
            let feet = |c: &Arc<Course>, parts: &[[f64; 2]], open: bool| {
                let street = move |x: f64, z: f64, _: f64| open || js::sin(x / 17.) * js::cos(z / 23.) > -0.3;
                set_verge_land(c, VergeLand { rail_pier_clear: Some(Box::new(street)), ..flat(0., 9.) });
                let mut out: Vec<[f64; 2]> = vec![];
                for &[a, z] in parts {
                    let b = Batch::new(c, &kit, "piers");
                    if line == "Kd" { beside(&b, a, z) } else { own(&b, a, z) }
                    let draws = b.finish().draws;
                    // `Batch::add`는 굵은 `COLUMN`을 `SEOUL_PIER`로 바꾸어 담는다.
                    let key = if line == "Kd" { Mat::CEMENT } else { Mat::SEOUL_PIER };
                    for i in draws.iter().filter(|r| r.material == key).flat_map(|r| &r.instances) {
                        let [w, h, l] = [0, 1, 2].map(|k| js::hypot(&i.columns[k].map(f64::from)));
                        let shaft = if line == "Kd" { js::abs(w - 2.) < 0.01 && js::abs(l - 1.9) < 0.01 } else { js::min(w, l) > 1.4 };
                        if shaft && h > 0.5 {
                            out.push([f64::from(i.columns[3][0]), f64::from(i.columns[3][2])]);
                        }
                    }
                }
                out
            };
            let back: Vec<[f64; 2]> = parts.iter().map(|[a, z]| [lane.reference(*z), lane.reference(*a)]).collect();
            let (one, other, plain) = (feet(&down, &parts, false), feet(&up, &back, false), feet(&down, &parts, true));
            let lone = |p: &[f64; 2], all: &[[f64; 2]]| !all.iter().any(|q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.3);
            let moved = one.iter().filter(|p| lone(p, &plain)).count();
            let wrong: Vec<_> = one.iter().filter(|p| lone(p, &other)).chain(other.iter().filter(|p| lone(p, &one))).collect();
            println!("{line}: 기둥 {}와 {}, 차도를 피한 것 {moved}, 어긋난 것 {wrong:.1?}", one.len(), other.len());
            if one.len() < least || other.len() < least || moved < aside {
                faults.push(format!("{line}: 기둥 {}와 {}, 피한 것 {moved}", one.len(), other.len()));
            }
            // 꾸민 차도의 가장자리에 몇 cm로 걸린 자리는 갈릴 수 있다. 한 기둥이 갈리면 양쪽에서 하나씩 센다.
            if wrong.len() > 2 + one.len() / 25 {
                faults.push(format!("{line}: {} of {}: {wrong:.1?}", wrong.len(), one.len()));
            }
        }
        // 한 노선이 틀려도 나머지를 마저 본다.
        assert!(faults.is_empty(), "{faults:#?}");
    }
    /// The row of piers between the platforms of Seongsu and its junction stands under the same
    /// four roads as the first row of the junction, and at one place for the trains either way.
    #[test]
    fn the_bay_west_of_seongsu_stands_under_its_roads() {
        use crate::seoul::seongsu::west_bay;
        let feet = courses("K2").map(|c| {
            let bay = west_bay(&c).unwrap();
            assert!(bay.span[0] < bay.row && bay.row < bay.span[1], "{:?} {}", bay.span, bay.row);
            let feet = bay.roads.map(|x| c.place(bay.row, x * c.layout_sign(bay.row), 0.));
            let row = seongsu_cell(&c, 0., c.length).unwrap().rows[0];
            for p in &feet {
                // 30 m apart along the line.
                let gap = row.iter().map(|q| js::hypot(&[q[0] - p.x, q[2] - p.z])).fold(f64::INFINITY, js::min);
                assert!((28. ..32.).contains(&gap), "{} {gap}", c.dir);
            }
            feet
        });
        for p in &feet[0] {
            let gap = feet[1].iter().map(|q| js::hypot(&[q.x - p.x, q.z - p.z])).fold(f64::INFINITY, js::min);
            println!("{gap:.2} m between the two ways");
            assert!(gap < 1.5, "{gap}");
        }
    }
    #[test]
    fn a_head_is_deepest_at_its_columns() {
        let head = Head { at: v3(0., 20., 0.), across: [1., 0.], posts: vec![0., 9.], ends: [-1.7, 13.], wide: 1., depth: 0.9, drop: 0.7, half: 1., run: RUN };
        let line = head.profile();
        assert!(line.windows(2).all(|w| w[1][0] >= w[0][0] - 1e-9), "{line:?}");
        assert!(js::abs(line[0][0] - head.ends[0]) < 1e-9 && js::abs(line[line.len() - 1][0] - head.ends[1]) < 1e-9);
        let deepest = line.iter().map(|p| p[1]).fold(0., js::max);
        for [r, y] in line {
            assert!((js::abs(y - deepest) < 1e-9) == head.posts.iter().any(|p| js::abs(js::abs(r - p) - 1.) < 1e-9), "{r} {y}");
        }
    }
    #[test]
    fn only_the_stretches_that_were_seen_change() {
        for c in courses("K2") {
            let at = |code: &str| c.stations.iter().find(|s| &*s.stop.code == code).unwrap().d;
            for (share, want) in [(0.2, true), (0.45, true), (0.55, false), (0.85, false)] {
                assert_eq!(round(&c, at("210") + (at("211") - at("210")) * share), want, "{share}");
            }
            for codes in [["211", "212"], ["212", "213"], ["236", "237"]] {
                let d = between(&c, codes);
                assert!(seen(&c, d).is_some() && !round(&c, d));
            }
            assert!(seen(&c, between(&c, ["237", "238"])).is_none() && seen(&c, between(&c, ["213", "214"])).is_none());
        }
        for c in courses("K4") {
            for codes in [["409", "410"], ["410", "411"]] {
                let d = between(&c, codes);
                assert!(seen(&c, d).is_some() && round(&c, d) && round_color(&c) != BLUE);
            }
            assert!(seen(&c, between(&c, ["411", "412"])).is_none());
        }
        for c in ["K2S", "K7"].into_iter().flat_map(courses) {
            assert!(js::range(0., c.length / 500.).all(|i| seen(&c, i * 500.).is_none()));
        }
    }
    /// What the viaduct lays: round columns past Ttukseom and square ones before Seongsu.
    #[test]
    fn the_piers_beside_seongsu_are_square() {
        use crate::model::Shape;
        use crate::scene::rail_ground::rail_viaduct;
        use crate::scene::way::gap_at;
        if WEB_LOOK {
            return;
        }
        for c in courses("K2") {
            let at = |code: &str| c.stations.iter().find(|s| &*s.stop.code == code).unwrap().d;
            for (from, to, round) in [("210", "211", true), ("211", "210", false)] {
                let way = js::sign(at(to) - at(from));
                let (mut columns, mut wrong) = (0, 0);
                for i in 0..9 {
                    let [p, q] = [i, i + 1].map(|i| at(from) + way * (110. + 30. * f64::from(i)));
                    set_verge_land(&c, flat(c.frame(p).y - 12., 9.));
                    let b = Batch::new(&c, &Surfaces::open(), "viaduct");
                    rail_viaduct(&b, js::min(p, q), js::max(p, q), &|_| 0., &|d| gap_at(&c, d), false, None);
                    // `Batch::add` gives a wide column of these lines the finish of a pier.
                    for draw in b.finish().draws.iter().filter(|d| d.material == Mat::SEOUL_PIER) {
                        let Shape::Standard(g) = &draw.shape else { continue };
                        columns += draw.instances.len();
                        // A box has four corners to each of its six faces.
                        if (g.vertices.len() > 24) != round {
                            wrong += draw.instances.len();
                        }
                    }
                }
                assert!(columns >= 5 && wrong == 0, "{from} {:+}: {wrong} of {columns}", c.dir);
            }
        }
    }
    /// The paint keeps its height over a pavement around the column.
    #[test]
    fn paint_counts_from_the_pavement() {
        if WEB_LOOK || !WITH_STREETS {
            return;
        }
        let [c, _] = courses("K2");
        let d = between(&c, ["212", "213"]);
        let level = c.frame(d).y - 12_f64;
        set_verge_land(&c, flat(level, 2_f64));
        let middle = || {
            let b = Batch::new(&c, &Surfaces::open(), "viaduct");
            let p = b.coord(d, 0_f64, 0_f64);
            paint(&b, p.x, p.z, p.y, [1_f64, 0_f64], None);
            let draws = b.finish().draws;
            let all: Vec<_> = draws.iter().flat_map(|r| &r.instances).map(|i| f64::from(i.columns[3][1])).collect();
            assert_eq!(all.len(), 1);
            all[0]
        };
        let bare = middle();
        super::super::pier_walk::set_walk(&c, move |_, _| level + 0.5_f64);
        assert!((middle() - bare - 0.5_f64).abs() < 0.001_f64);
    }
    /// A foot is painted beside a carriageway alone, in one draw that ends.
    #[test]
    fn paint_needs_a_road_beside_it() {
        for (gap, painted) in [(2., usize::from(WITH_STREETS)), (9., 0)] {
            let [c, _] = courses("K2");
            let d = between(&c, ["212", "213"]);
            let level = c.frame(d).y - 12.;
            set_verge_land(&c, flat(level, gap));
            let b = Batch::new(&c, &Surfaces::open(), "viaduct");
            under(&b, d, 0., &[0.], [-4.5, 4.5], -2.45, None);
            let draws = b.finish().draws;
            assert_eq!(draws.iter().filter(|d| d.range.is_none()).count(), 1);
            assert_eq!(draws.iter().filter(|d| d.range.as_ref().is_some_and(|r| r.far <= FAR)).count(), painted);
        }
    }
    /// 두 선로를 저마다의 중심선으로 옮기는 곳에서도 차도 건너 기둥의 띠가 기둥을 감싼다. 예전에는 가운데에서 잰 1 m를
    /// 곱해, 건대입구 동쪽에서 띠가 옆으로 밀리거나 빠졌다.
    #[test]
    fn paint_stays_on_the_far_columns() {
        use crate::model::Shape;
        use crate::scene::way::gap_at;
        if WEB_LOOK || !WITH_STREETS {
            return;
        }
        let mut pushed = 0;
        for c in courses("K2") {
            let at = |code: &str| c.stations.iter().find(|s| &*s.stop.code == code).unwrap().d;
            let way = js::sign(at("213") - at("212"));
            for i in 0..20 {
                let d = at("212") + way * (150. + 30. * f64::from(i));
                set_verge_land(&c, flat(c.frame(d).y - 12., 2.));
                for x in [-0.5, 0.5].map(|k| k * gap_at(&c, d)) {
                    let b = Batch::new(&c, &Surfaces::open(), "viaduct");
                    let (p, q) = (b.coord(d, x, 0.), b.coord(d, x + 1., 0.));
                    let posts = [-15., 15.];
                    let places = posts.map(|r| b.coord(d, x + r, 0.));
                    pushed += usize::from(posts.iter().zip(&places).any(|(r, s)| js::hypot(&[p.x + (q.x - p.x) * r - s.x, p.z + (q.z - p.z) * r - s.z]) > 0.5));
                    under(&b, d, x, &posts, [-16.7, 16.7], -2.45, None);
                    let draws = b.finish().draws;
                    let spots: Vec<[f64; 2]> = draws
                        .iter()
                        .filter(|d| d.range.is_some())
                        .filter_map(|d| if let Shape::Standard(g) = &d.shape { Some(g) } else { None })
                        .flat_map(|g| g.vertices.iter().map(|v| [f64::from(v.position[0]), f64::from(v.position[2])]))
                        .collect();
                    for s in places {
                        let near: Vec<_> = spots.iter().filter(|p| js::hypot(&[p[0] - s.x, p[1] - s.z]) < 4.).collect();
                        // 네 면에 꼭짓점이 넷씩이다.
                        assert_eq!(near.len(), 16, "{} {d} {x}", c.dir);
                        let middle = [0, 1].map(|k| near.iter().map(|p| p[k]).sum::<f64>() / 16.);
                        assert!(js::hypot(&[middle[0] - s.x, middle[1] - s.z]) < 0.01, "{} {d} {x}: {middle:?}", c.dir);
                    }
                }
            }
        }
        // 예전의 셈이 크게 어긋나는 자리가 이 가운데 있다.
        assert!(pushed > 0);
    }
    /// The legs of an arch stand where the round columns did, and its beam
    /// stays between them, below the crosshead. A low deck keeps the columns.
    #[test]
    fn an_arch_keeps_the_places_of_the_columns() {
        let [c, _] = courses("K7");
        let d = between(&c, ["728", "729"]);
        let b = Batch::new(&c, &Surfaces::open(), "arch");
        assert!(arched(&b, d, 1.93, -12.));
        let places = [1.93 - 3., 1.93 + 3.].map(|x| b.coord(d, x, 0.));
        let draws = b.finish().draws;
        let legs: Vec<_> = draws.iter().filter(|d| d.material == Mat::SEOUL_PIER).flat_map(|d| &d.instances).collect();
        assert_eq!(legs.len(), 2);
        for (leg, p) in legs.into_iter().zip(places) {
            assert!(js::hypot(&[f64::from(leg.columns[3][0]) - p.x, f64::from(leg.columns[3][2]) - p.z]) < 0.05);
        }
        for (height, stands) in [(20., true), (6., false)] {
            set_verge_land(&c, flat(c.frame(d).y - height, 9.));
            assert_eq!(arched(&Batch::new(&c, &Surfaces::open(), "arch"), d, 1.93, -12.), stands);
        }
    }
    /// 청담대교 북쪽의 문형 교각에서 보의 두 끝이 다리의 바깥 면에 놓인다. 예전에는 가운데에서 잰 1 m를 곱해, 상행을 제
    /// 중심선으로 옮기는 이 구간에서 보가 옆으로 밀렸다.
    #[test]
    fn the_beam_of_an_arch_ends_over_its_legs() {
        use crate::model::Shape;
        use crate::scene::bridges::spans;
        const MIDDLE: f64 = 1.93;
        let mut pushed = 0;
        for c in courses("K7") {
            let d = between(&c, ["728", "729"]);
            let bridges = spans(&c);
            let bridge = bridges.iter().min_by(|a, b| js::abs(a.mid - d).total_cmp(&js::abs(b.mid - d))).unwrap();
            let north = if c.dir > 0. { bridge.a } else { bridge.b };
            // cheongdam.rs의 `NORTH`.
            for m in [0., 21., 59.] {
                let d = north + c.dir * m;
                set_verge_land(&c, flat(c.frame(d).y - 20., 9.));
                let b = Batch::new(&c, &Surfaces::open(), "arch");
                let (p, q) = (b.coord(d, MIDDLE, 0.), b.coord(d, MIDDLE + 1., 0.));
                let places = [-1., 1.].map(|s| (s * (LEG[0] + LEG[1]), b.coord(d, MIDDLE + s * (LEG[0] + LEG[1]), 0.)));
                pushed += usize::from(places.iter().any(|(r, s)| js::hypot(&[p.x + (q.x - p.x) * r - s.x, p.z + (q.z - p.z) * r - s.z]) > 0.05));
                assert!(arched(&b, d, MIDDLE, -12.));
                let draws = b.finish().draws;
                let spots: Vec<[f64; 2]> = draws
                    .iter()
                    .filter(|d| d.instances.is_empty())
                    .filter_map(|d| if let Shape::Standard(g) = &d.shape { Some(g) } else { None })
                    .flat_map(|g| g.vertices.iter().map(|v| [f64::from(v.position[0]), f64::from(v.position[2])]))
                    .collect();
                for (_, s) in places {
                    // 끝의 꼭짓점은 보의 두 옆면에 같은 수로 있고, 다리의 안쪽 면은 1.7 m 넘게 떨어져 있다.
                    let near: Vec<_> = spots.iter().filter(|p| js::hypot(&[p[0] - s.x, p[1] - s.z]) < 1.4).collect();
                    assert!(!near.is_empty(), "{} {m}", c.dir);
                    let middle = [0, 1].map(|k| near.iter().map(|p| p[k]).sum::<f64>() / near.len() as f64);
                    assert!(js::hypot(&[middle[0] - s.x, middle[1] - s.z]) < 0.01, "{} {m}: {middle:?}", c.dir);
                }
            }
        }
        // 예전의 셈이 5 cm 넘게 어긋나는 자리가 이 가운데 있다.
        assert!(pushed > 0);
    }
}
