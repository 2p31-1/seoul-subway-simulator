//! Port of `src/scene/wayside.ts`.
use super::rail_signals::{self, plan_head};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use super::geometry::{BESIDE, Batch, HALF, PI};
use super::arex_west::susaek_rails;
use super::guil::{guil_axis, guil_limits, off_masts};
use super::guro_junction::{guro_beside, guro_bounds, guro_roads, railed};
use super::guro_yard::guro_layout;
use super::gyeongin_station::gaebong_at;
use super::gyeongwon_yard::{gyeongwon_extra, spur_axes, tail_axis};
use super::han::{han_layout, han_siding, on_han};
use super::incheon_terminal::incheon_spur;
use super::lane_station::drawn_reach;
use super::nine_loop::loop_roads;
use super::off_tracks::aside;
use super::stations::neighbour::neighbour_roads;
use super::stations::yeoju_yard::yeoju_roads;
use super::signal_traffic::{aspect_on, gyeongin_road, Aspect, Road, SignalState};
use super::turnout::rail_centre;
use super::red_footbridge::red_footbridge;
use super::banwol_crossings::banwol_crossings;
use super::way::{gap_at, is_tube, side_roads, siding_at};
use super::wayside_boards::{identifier, kilopost, lens, marker};
use super::wayside_plan::{Beacon, BeaconKind, Control, Marker, MarkerKind, Signal, SignalRole, WaysidePlan, WaysideSite};
use super::yard_joins::{join_axes, joins_beside};
use super::yeongdeungpo::{yeongdeungpo_layout, yeongdeungpo_sidings};
use super::yongsan_north_yard::yongsan_north_axes;
use crate::seoul::map::l1::{calling_road, crossovers, open_roads, shuttle_axes, trunk_pair, yard_links};
use crate::course::Course;
use crate::geom::{color, rgb, v3, CircleGeometry, Color, CylinderGeometry, Geometry, Vector3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::model::{Draw, Instance, Model, ModelId, SceneSink, Shape};
use crate::seoul::seongsu::seongsu_axes;
use crate::seoul::track_spacing::shared_route;

// One colour buffer per track batch. Only its small lens collection changes
// when a train moves into another block; the heads and their hoods are static.
struct Shapes {
    aperture: Arc<Geometry>,
    barrel: Arc<Geometry>,
    visor: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| Shapes {
    aperture: Arc::new(CircleGeometry(&[0.5, 24.]).bound()),
    barrel: Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 32.]).bound()),
    visor: Arc::new(CylinderGeometry(&[0.5, 0.61, 1., 24., 1., 1., -HALF, PI]).bound()),
});
fn inactive() -> Color {
    color(0x1c2427)
}
const AMBER: Color = rgb(3.45, 1.3, 0.036);
const GREEN: Color = rgb(0.014, 2.75, 0.29);
const RED: Color = rgb(3.54, 0.037, 0.012);
const WHITE: Color = rgb(2.25, 2.45, 2.53);
// KORAIL cab view ljT6kYDY1Q4 15:01.
// Relative tints for readability, not measured lamp chromaticities.
fn proceed(road: Road) -> Color {
    match road {
        Road::Local => rgb(0.012, 2.82, 0.53),
        Road::Express => rgb(0.008, 2.4, 2.1),
    }
}
struct Lamp {
    signal: Signal,
    index: usize,
    count: usize,
    aspect: Option<Aspect>,
    road: Option<Road>,
    adjacent: bool,
    /// Of two lamps, red is the lower one.
    low_red: bool,
    /// Always at danger: for a road or a way whose trains are not known.
    rest: bool,
}
/// A head of `rail_signals` and its lamps, from `index` on.
struct Beside {
    site: rail_signals::Site,
    bulbs: Vec<rail_signals::Bulb>,
    index: usize,
    shown: Option<rail_signals::Display>,
}
/// The lamps of one chunk. `instances` mirrors the lens draw of its model.
#[derive(Default)]
pub struct Lamps {
    heads: Vec<Lamp>,
    beside: Vec<Beside>,
    count: usize,
    /// Index of the lens draw in the model.
    pub draw: usize,
    pub instances: Vec<Instance>,
    groups: Vec<Group>,
    far: Option<Far>,
}

/// Seen from afar a glass is smaller than a pixel and falls between its samples. A disc
/// before every lit glass then keeps this share of the distance across, 1.6 of 1080
/// lines at the angle of view of the cab. It takes over at the distance where the glass
/// itself has that size, so nothing jumps there.
const SPOT: f64 = 0.002;
/// Beyond 800 m a disc grows no more.
const WIDEST: f64 = 1.6;
/// At least this far before the glass, clear of the longest hood.
const BEFORE: f64 = 0.25;
/// Times the square of the distance: three steps of the depth buffer there.
const STEP: f64 = 5e-6;
/// Between the middles of two lit lamps of one head, in discs, so that a gap stays.
const ASUNDER: f64 = 1.5;
/// Seconds in which the discs of a new section grow.
const DAWN: f64 = 0.8;

/// Lamps of one head that are told apart from afar.
struct Group {
    lamps: Range<usize>,
    /// Two lit lamps move apart so that both are seen. The white lamps of an indicator
    /// stay where they are and only grow until they touch.
    apart: bool,
    /// To the nearest head on another post.
    room: f64,
    /// Height of the uppermost disc of a route indicator on the same post. The discs
    /// of the signal over it stay above.
    floor: Option<f64>,
}
impl Group {
    /// `own` are the lamps of this group and `under` those of a route indicator, which
    /// counts if it hangs below them on the same post and looks the same way.
    fn keep_above(&mut self, own: &[Instance], under: &[Instance]) {
        let (Some(a), Some(b)) = (own.first(), under.first()) else { return };
        let (p, q) = (place(a), place(b));
        let along: f32 = a.columns[2].iter().zip(b.columns[2]).map(|(u, v)| u * v).sum();
        let top = under.iter().map(|i| place(i).y).fold(f64::NEG_INFINITY, js::max);
        let foot = own.iter().map(|i| place(i).y).fold(f64::INFINITY, js::min);
        if js::hypot(&[p.x - q.x, p.z - q.z]) > 0.5 || along <= 0. || top >= foot {
            return;
        }
        // Its own discs grow until they touch. One with letters is a single lamp.
        let pairs = under.iter().enumerate().flat_map(|(k, a)| under[..k].iter().map(move |b| place(a).distance_to(place(b))));
        let widest = pairs.filter(|r| *r > 1e-3).fold(f64::INFINITY, js::min);
        let widest = if widest.is_finite() { widest } else { width(b) };
        let edge = top + widest / 2.;
        self.floor = Some(self.floor.map_or(edge, |floor| js::max(floor, edge)));
    }
}
/// The draw of the discs.
struct Far {
    draw: usize,
    /// When it was first seen, in milliseconds.
    since: Option<f64>,
    /// What the renderer has.
    shown: Option<Vec<Instance>>,
}
/// Who looks at the lamps.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub eye: Vector3,
    /// The angle of view against that of the cab, as the ratio of the tangents.
    pub zoom: f64,
    /// How much of its growth a disc pays for with its light: 0 by day, 1 in the dark.
    pub dim: f64,
}
impl Sight {
    /// `fov` in degrees. `night` from 0 to 1, `outside` 0 in a tunnel.
    pub fn new(eye: Vector3, fov: f64, night: f64, outside: f64) -> Self {
        let half = |fov: f64| js::tan(fov.to_radians() / 2.);
        Self { eye, zoom: half(fov) / half(68.), dim: mix(1., night, outside) }
    }
}
fn place(i: &Instance) -> Vector3 {
    let [x, y, z] = i.columns[3].map(|v| v as f64);
    v3(x, y, z)
}
/// The width of a lens: its shape is a circle of diameter 1.
fn width(i: &Instance) -> f64 {
    js::hypot(&i.columns[0].map(|v| v as f64))
}
/// The discs before the lit ones of `lamps`, which belong to one head. `grown` is 1
/// except while they appear.
fn discs(lamps: &[Instance], group: &Group, seen: &Sight, grown: f64, out: &mut Vec<Instance>) {
    let dark = inactive();
    let dark = [dark.r as f32, dark.g as f32, dark.b as f32];
    let lit: Vec<&Instance> = lamps.iter().filter(|i| i.color != dark).collect();
    let Some(first) = lit.first() else { return };
    let glass = width(first);
    let mut middle = Vector3::default();
    lit.iter().for_each(|i| {
        middle.add_scaled_vector(place(i), 1. / lit.len() as f64);
    });
    let way = *Vector3::default().sub_vectors(seen.eye, middle);
    let d = js::max(way.length(), 1e-3);
    // Nobody sees a lamp from behind, and its hood hides it from the side.
    let [x, y, z] = first.columns[2].map(|v| v as f64);
    let facing = v3(x, y, z).dot(way) / d;
    let gap = lit
        .iter()
        .enumerate()
        .flat_map(|(k, a)| lit[..k].iter().map(move |b| place(a).distance_to(place(b))))
        .fold(f64::INFINITY, js::min);
    let mut full = js::min(js::min(WIDEST, group.room), SPOT * d * seen.zoom);
    if !group.apart {
        // Far from the middle of the map a place is good to 4 mm only, so they do not
        // quite touch.
        full = js::min(full, gap * 0.96);
    }
    let size = mix(glass, full, smoothstep(0.35, 0.7, facing) * grown);
    if size <= glass {
        return;
    }
    let spread = if group.apart { js::max(1., ASUNDER * size / gap) } else { 1. };
    let lowest = lit.iter().map(|i| middle.y + (place(i).y - middle.y) * spread - size / 2.).fold(f64::INFINITY, js::min);
    let lift = group.floor.map_or(0., |floor| js::max(0., floor - lowest));
    // Along the line of sight, so that a disc covers its glass wherever the eye is.
    let ahead = js::max(BEFORE, STEP * js::pow(js::min(d, 800.), 2.)) / (d * facing);
    let share = js::pow(glass / size, seen.dim);
    let scale = size / glass * (1. - ahead);
    for i in lit {
        let mut at = place(i);
        at.sub(middle).multiply_scalar(spread).add(middle);
        at.y += lift;
        at.lerp(seen.eye, ahead);
        let mut disc = *i;
        for column in &mut disc.columns[..2] {
            *column = column.map(|v| (v as f64 * scale) as f32);
        }
        disc.columns[3] = [at.x as f32, at.y as f32, at.z as f32];
        disc.color = disc.color.map(|v| (v as f64 * share) as f32);
        out.push(disc);
    }
}

/// The mast is on the outside of the active road. On a shared single
/// track both directions use axis zero, with heads on opposite sides.
fn running_axis(c: &Course, d: f64, reverse: bool) -> Option<f64> {
    if !reverse || shared_route(c, d, 0.) {
        return Some(0.);
    }
    if c.tunnel(d) && is_tube(c, d) {
        return None;
    }
    let gap = gap_at(c, d);
    (!(gap < 3.65)).then_some(gap)
}
// Every road beside the player's in this cross section, whichever model
// draws it. A mast has to stand clear of all of them.
pub fn road_axes(c: &Course, d: f64, joins: bool) -> Vec<f64> {
    if let Some(yard) = modelled_axes(c, d) {
        return yard;
    }
    let mut out = vec![0., gap_at(c, d)];
    out.extend(side_roads(c, d));
    out.extend(open_roads(c, d).into_iter().flatten().map(|[x, _]| x));
    out.extend(calling_road(c, d));
    out.extend(yard_links(c, d).into_iter().flatten());
    out.extend(crossovers(c, d).into_iter().flatten());
    out.extend(crate::seoul::map::balgok_cross(c, d));
    out.extend(gyeongwon_extra(c, d));
    out.extend(susaek_rails(c, d));
    out.extend(incheon_spur(c, d));
    out.extend(yeoju_roads(c, d));
    if joins {
        out.extend(join_axes(c, d));
        out.extend(yard_axes(c, d));
        out.extend(spur_axes(c, d));
        out.extend(tail_axis(c, d));
        // Trains on the mains, the express roads and the link of Yeongdeungpo pass the two roads
        // of the locals, which are neither their own pair nor in `open_roads`.
        if c.line.shared && c.line.code.starts_with("K1") {
            for [x, up] in trunk_pair(c, d) {
                if js::abs(up) < 4. && out.iter().all(|axis| (axis - x).abs() > 0.5) {
                    out.push(x);
                }
            }
        }
    }
    out
}
/// `road_axes(c, d, false)`에 `x`에서 `near` 안인 선로가 있는가. 거의 언제나 앞의 두 선로이므로, 찾으면 나머지는 재지 않는다.
pub fn has_axis(c: &Course, d: f64, x: f64, near: f64) -> bool {
    any_axis(c, d, |axis| js::abs(axis - x) < near)
}
/// `road_axes(c, d, false)`에 `here`인 선로가 있는가.
pub fn any_axis(c: &Course, d: f64, here: impl Fn(f64) -> bool + Copy) -> bool {
    if let Some(yard) = modelled_axes(c, d) {
        return yard.into_iter().any(here);
    }
    here(0.)
        || here(gap_at(c, d))
        || side_roads(c, d).any(here)
        || open_roads(c, d).into_iter().flatten().any(|[x, _]| here(x))
        || calling_road(c, d).is_some_and(here)
        || yard_links(c, d).into_iter().flatten().any(here)
        || crossovers(c, d).into_iter().flatten().any(here)
        || crate::seoul::map::balgok_cross(c, d).is_some_and(here)
        || gyeongwon_extra(c, d).into_iter().any(here)
        || susaek_rails(c, d).into_iter().any(here)
        || incheon_spur(c, d).is_some_and(here)
        || yeoju_roads(c, d).is_some_and(here)
}
/// The roads where the model of a yard or a fork lays them all.
fn modelled_axes(c: &Course, d: f64) -> Option<Vec<f64>> {
    if let Some(han) = han_layout(c, d) {
        return Some(han.positions.iter().copied().chain(han_siding(c, d)).collect());
    }
    if let Some(north) = yongsan_north_axes(c, d) {
        return Some(north);
    }
    let st = c.nearest(d);
    if st.stop.code == "139" && c.line.code.starts_with("K1") && (d - st.d).abs() < 475. {
        return Some(yeongdeungpo_layout(c, st, d).into_iter().chain(yeongdeungpo_sidings(c, st, d)).collect());
    }
    if let Some(guro) = guro_layout(c, d) {
        return Some(guro.positions.to_vec());
    }
    if let Some(fork) = gaebong_at(c, d) {
        let roads = (0..4).map(|i| fork.road(c, i, d));
        return Some(std::iter::once(0.).chain(roads).chain((0..2).map(|i| fork.link(c, i, d))).collect());
    }
    None
}
/// The roads on either side of Seongsu apart from the two of the course itself, which that
/// drawing may lay a few centimetres away from `gap_at`.
fn yard_axes(c: &Course, d: f64) -> impl Iterator<Item = f64> + use<> {
    let gap = gap_at(c, d);
    seongsu_axes(c, d).into_iter().filter(move |x| x.abs() > 0.3 && (x - gap).abs() > 0.3)
}
/// Whether a mast at world coordinates would stand on a road.
pub fn on_road(c: &Course, x: f64, z: f64, near: f64) -> bool {
    let (d, q) = cross_section(c, x, z, near);
    road_axes(c, d, true).iter().any(|a| (a - q).abs() < 1.85)
}
/// Distance and offset of world coordinates close to a known distance.
pub fn cross_section(c: &Course, x: f64, z: f64, near: f64) -> (f64, f64) {
    let mut d = near;
    for _ in 0..3 {
        let p = c.frame(d);
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
    }
    let p = c.frame(d);
    (d, p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d))
}
/// Roads that the models of the fork south of Guro and of Guil lay themselves and
/// `road_axes` does not know. Not those that pass over or under a post.
pub(super) fn drawn_beside(c: &Course, d: f64) -> Vec<f64> {
    drawn_roads(c, d, 0.).into_iter().map(|q| q[0]).collect()
}
/// The same with the height of their rails above those of this road, for a post beside
/// rails at the height `from`.
pub(super) fn drawn_roads(c: &Course, d: f64, from: f64) -> Vec<[f64; 2]> {
    let level = |y: f64| (-5. ..7.).contains(&(y - from));
    all_drawn_roads(c, d).into_iter().filter(|q| level(q[1])).collect()
}
/// Every one of those roads, at whatever height.
pub(super) fn all_drawn_roads(c: &Course, d: f64) -> Vec<[f64; 2]> {
    let guil = guil_limits(c).filter(|g| d > g.a && d < g.b);
    let guil = guil.iter().flat_map(|g| [0., 1., 2., 3.].map(|i| guil_axis(c, g, d, i))).map(|q| [q.x, q.y]);
    guro_beside(c, d).into_iter().chain(guil).collect()
}
/// Where these models lay the road of the trains the other way (`reverse`), or the `second`
/// road of the Gyeongin Line for the same way, and the height of its rails above those of
/// this one. `gap_at` leads past that road here: the roads part and cross one another, and
/// around Guil three of them run 8.8 m below the one to Incheon. `None` elsewhere, for this
/// road itself, and on the shared map, whose gaps are those of the models.
pub(super) fn laid_road(c: &Course, d: f64, reverse: bool, second: bool) -> Option<[f64; 2]> {
    let fork = guro_bounds(c).filter(|_| !c.line.shared)?;
    let mut id = fork.player;
    if reverse {
        id = match id {
            0. => 2.,
            1. => 3.,
            2. => 0.,
            3. => 1.,
            4. => 8.,
            5. => 7.,
            7. => 5.,
            8. => 4.,
            9. => 10.,
            10. => 9.,
            _ => return None,
        };
    }
    if second {
        id = match id {
            1. => 5.,
            3. => 7.,
            5. => 1.,
            7. => 3.,
            _ => return None,
        };
    }
    if id == fork.player {
        return None;
    }
    if let Some(guil) = guil_limits(c).filter(|g| d > g.a && d < g.b) {
        // Its roads from the one to Incheon on.
        let i = [3., 7., 5., 1.].iter().position(|r| *r == id)?;
        let q = guil_axis(c, &guil, d, i as f64);
        return Some([q.x, q.y]);
    }
    guro_roads(c, d).into_iter().find(|r| r.0 == id).map(|r| r.1)
}
/// The height of the road that a post at `x` stands beside, where the models of the fork
/// and of Guil draw one within reach of the post and closer than this road. The rails there
/// do not lie level with these.
pub(super) fn drawn_level(c: &Course, d: f64, x: f64) -> Option<f64> {
    const REACH: f64 = 2.6;
    let near = drawn_roads(c, d, 0.).into_iter().map(|q| ((q[0] - x).abs(), q[1]));
    near.filter(|q| q.0 < REACH && q.0 < x.abs()).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
}
/// Whether the posts for the trains one way stand by the wall that the bore of the branch from
/// Sindorim shares with that of the loop, closer to the road than any other.
fn at_party_wall(c: &Course, d: f64, reverse: bool) -> bool {
    let (down, at, back) = match &c.track.lane {
        Some(lane) => (&*lane.course, lane.reference(d), !reverse),
        None => (c, d, reverse),
    };
    crate::seoul::map::party(down, at).is_some_and(|(side, _)| (side > 0.) == back)
}
/// 구일과 구로 갈림의 고가에서 이 열차의 표지가 서는 거리와 자리: 왼쪽 난간의 바로 뒤, 바닥판의 가장자리다. 가장 넓은 판의 안쪽
/// 끝이 선로에서 2.38 m로 열차의 자리(`off_tracks::ROOM`) 밖이다. 난간이 없거나 옛 자리에 남은 곳은 None이다. 추정이다.
pub fn deck_post(c: &Course, d: f64) -> Option<[f64; 2]> {
    const BEHIND: f64 = 2.73;
    if WEB_LOOK {
        return None;
    }
    if let Some(g) = guil_limits(c).filter(|g| d > g.a && d < g.b) {
        // 바깥의 두 선로에만 바깥쪽에 난간이 있다.
        let left = g.active == 0. && c.dir > 0. || g.active == 3. && c.dir < 0.;
        return (left && js::abs(d - g.st.d) > g.st.half).then(|| [off_masts(&g, d), -BEHIND]);
    }
    railed(c, d, -1.).then_some([d, -BEHIND])
}
pub fn post_position(c: &Course, d: f64, reverse: bool, margin: f64, height: f64, adjacent: bool) -> Option<f64> {
    post_beside(c, d, reverse, margin, height, adjacent, &[])
}
/// `post_position` that also keeps clear of the roads `drawn`. A post that does so anyway
/// stays where it is.
pub(super) fn post_beside(c: &Course, d: f64, reverse: bool, margin: f64, height: f64, adjacent: bool, drawn: &[f64]) -> Option<f64> {
    let mut axis = running_axis(c, d, reverse)?;
    let s = if reverse { 1. } else { -1. };
    let extra = siding_at(c, d);
    if adjacent {
        axis -= s * extra;
    }
    // The models can draw the road back up to 3.8 m beside the one the gap gives.
    let near = drawn.iter().filter(|x| (reverse || adjacent) && (*x - axis).abs() < 4.);
    let laid = near.min_by(|a, b| (*a - axis).abs().total_cmp(&(*b - axis).abs())).copied().unwrap_or(axis);
    let mut rails = road_axes(c, d, true);
    if !drawn.is_empty() {
        // The same road is in both lists.
        rails.retain(|x| (x - axis).abs() >= 1. && (x - laid).abs() >= 1.);
        rails.extend(drawn);
    }
    // The third road of Sinnonhyeon and VHS Medical Center and its stub,
    // between the points and the platforms, and the outer roads of Seongsu.
    let mut loops = loop_roads(c, d);
    loops.extend(yard_axes(c, d));
    rails.extend(&loops);
    // The roads of other lines on the shared map.
    if c.line.shared {
        rails.extend(neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| r.axis(c, d)));
        rails.extend(joins_beside(c, d));
        rails.extend(shuttle_axes(c, d));
        // Those of the fork south of Guro that pass near the level of the rails this post is
        // for. The other direction runs many metres below the express flyover there.
        let level = if reverse { c.beside(d) } else { 0. };
        let near = |[x, up]: &[f64; 2]| js::abs(up - level) < 5. && js::abs(x - axis) > 0.5;
        rails.extend(guro_beside(c, d).into_iter().filter(near).map(|[x, _]| x));
    }
    // Allow for the tilt of the coach at the top of the board or signal
    // and its end overhang on a curve. The U Line has a narrow guideway.
    let train = &c.line.train;
    let val = train.code == "Kj";
    let lean = -height * js::sin(c.frame(d).roll) * c.layout_sign(d);
    let overhang = c.curvature(d).abs() * js::pow(train.length, 2.) * 0.066;
    let clearance = |side: f64| {
        js::max(
            if val { 1.2 } else { 1.7 },
            train.width * 0.5 + js::max(0., lean * side) + overhang + 0.045,
        )
    };
    // 배치에서는 두 선로의 사이에 들어가도, 땅에서는 선로마다 제 중심선으로 옮겨져(warp.rs) 열차에 닿는 자리가 있다.
    let (frame, sign) = (c.frame(d), c.layout_sign(d));
    let ground = |x: f64| frame.onto(x * sign) * sign;
    let free_on_the_ground = |x: f64, rails: &[f64], clearance: &dyn Fn(f64) -> f64| {
        let at = ground(x);
        rails.iter().chain([&axis]).map(|road| at - ground(*road)).all(|apart| js::abs(apart) >= clearance(js::sign(apart)) + 0.05)
    };
    if !drawn.is_empty() {
        let usual = post_position(c, d, reverse, margin, height, adjacent);
        let free = |x: f64| drawn.iter().all(|road| (x - road).abs() >= clearance(js::sign(x - road)) + margin - 1e-9);
        if usual.is_some_and(free) {
            return usual;
        }
    }
    let edge = if val {
        1.77
    } else if at_party_wall(c, d, reverse) {
        crate::seoul::map::PARTY_WALL - 0.12
    } else if c.tunnel(d) {
        2.36
    } else {
        2.26
    };
    // The land draws side tracks of its own beside these.
    let known: Vec<f64> = rails.iter().copied().chain([axis, laid]).collect();
    let kept = |x: f64| Some(aside(c, d, x, &known, margin, height));
    // Outside the rails first, and between the roads only where nothing else is left.
    for (axis, f) in [(laid, s), (axis, s), (axis, -s)] {
        if f != s && c.tunnel(d) && !is_tube(c, d) && !js::truthy(extra) {
            continue;
        }
        let mut nearest = f64::INFINITY;
        for x in &rails {
            if (x - axis) * f > 0.04 {
                nearest = js::min(nearest, (x - axis) * f);
            }
        }
        let min = clearance(f) + margin;
        let max = js::min(edge, nearest - clearance(-f) - margin);
        if min <= max {
            let x = axis + f * js::min(max, js::max(2.168, min));
            if free_on_the_ground(x, &rails, &clearance) {
                return kept(x);
            }
            // 선로 너머에도 자리가 없으면 배치의 자리에 그대로 둔다. 신호기가 없어지지는 않게 한다.
            let past = axis + f * (nearest + js::max(2.168, min));
            return kept(if nearest.is_finite() && free_on_the_ground(past, &rails, &clearance) { past } else { x });
        }
        // Near its points the third road leaves no room beside this one. The
        // wall steps out with it, so the post stands as far beyond it and its stub.
        let beyond = loops.iter().map(|x| (x - axis) * f).filter(|x| *x > 0.04).fold(0., js::max);
        if beyond > 0. && min <= edge {
            return kept(axis + f * (beyond + js::max(2.168, min)));
        }
    }
    None
}
// SR 도시철도 시스템 일반, §6 (p. 6-17). Model urban ATS as four
// aspects, with YG outdoors and YY in tunnels. Mainline heads use five.
pub fn lens_count(h: &Signal, tunnel: bool) -> usize {
    let urban = matches!(h.control, Control::Mixed | Control::MetroAts);
    if h.role == SignalRole::Route {
        2
    } else if urban && !tunnel {
        3
    } else {
        4
    }
}
/// Door of the relay case and its size. It looks along the track 3 m beside it, where
/// smooth steel goes white in the headlamps.
const CASE_DOOR: (Mat, [f64; 3]) = (if WEB_LOOK { Mat::STEEL } else { Mat::BASE }, [0.259, 0.596, 0.021]);
fn housing(b: &Batch, h: &Signal, x: f64, cluster: &mut Lamps, road: Option<Road>, adjacent: bool) {
    let d = h.d;
    let dir = if h.reverse { -1. } else { 1. };
    let yaw = if dir < 0. { PI } else { 0. };
    let tunnel = b.course.tunnel(d);
    let cab = h.role == SignalRole::Route;
    let base = if tunnel {
        0.253
    } else if b.course.line.train.code == "Kj" {
        0.19
    } else {
        -0.27
    };
    let short = tunnel || h.control == Control::Mixed;
    let y = if h.role == SignalRole::Circuit {
        1.73
    } else if short || cab {
        2.21
    } else {
        3.19
    };
    let pitch = if short { 0.226 } else { 0.267 };
    let r = if short { 0.178 } else { 0.205 };
    let metal = 0x858b8b;
    let pole_x = x + dir * if tunnel { -0.091 } else { 0.053 };
    // The railway hangs its signals on the wall of a tunnel.
    let wall = if adjacent { None } else { rail_signals::places::wall::holds(&b.course, h, y) };
    if wall.is_none() {
        b.box_(Mat::CEMENT, d, pole_x, (base - 0.39) / 2., 0.33, base + 0.39, 0.385, 0x858581);
        b.box_(Mat::STEEL, d, pole_x, base + 0.039, 0.262, 0.078, 0.29, 0x585d60);
        b.pole(
            Mat::STEEL,
            d,
            pole_x,
            (y + base) / 2.,
            if short { 0.063 } else { 0.08 },
            y - base,
            metal,
        );
    }
    if h.role != SignalRole::Circuit && wall.is_none() {
        for i in 0..4 {
            let col = if i % 2 != 0 { 0x232729 } else { 0xd3a739 };
            b.pole(
                Mat::PAINT,
                d,
                pole_x,
                base + 0.166 + i as f64 * 0.095,
                if short { 0.066 } else { 0.084 },
                0.094,
                col,
            );
        }
    }
    if h.role == SignalRole::Circuit {
        identifier(b, h, x, 1.73);
        b.pole(Mat::PAINT, d, pole_x, 1.22, 0.073, 0.07, 0x5a5b64);
        return;
    }
    if !short {
        // Galvanised access ladder and a small service platform.
        for o in [-1., 1.] {
            let lx = x + o * 0.147;
            b.pole(Mat::STEEL, d + dir * 0.346, lx, y * 0.52, 0.016, y * 0.94, metal);
            b.box_(Mat::STEEL, d + dir * 0.224, lx, y - 0.889, 0.031, 0.049, 0.48, metal);
        }
        for j in 0..10 {
            b.box_(Mat::STEEL, d + dir * 0.346, x, 0.26 + j as f64 * 0.305, 0.315, 0.025, 0.027, metal);
        }
        b.box_(Mat::STEEL, d + dir * 0.27, x, y - 0.846, 0.418, 0.04, 0.35, 0x61666a);
        for v in [0.23, 0.72, 1.54] {
            b.pole(Mat::STEEL, d, pole_x, v, 0.093, 0.061, 0xa4a7a3);
        }
    }
    let count = if road.is_some() { 3 } else { lens_count(h, tunnel) };
    let span = (count - 1) as f64 * pitch;
    let at = |dist: f64| d - dir * dist;
    let Shapes { aperture, barrel, visor } = &*SHAPES;
    let disc = |key: Mat, yy: f64, a: f64, z: f64, radius: f64, col: u32| {
        b.place_r(
            barrel,
            key,
            at((a + z) / 2.),
            x,
            yy,
            radius * 2.,
            z - a,
            radius * 2.,
            col,
            yaw,
            HALF,
            0.,
        );
    };
    let mid = at(0.151);
    b.box_(Mat::RUBBER, mid, x, y, 2. * r, span, 0.155, 0x191d20);
    // Rounded black backing, housings and separately rolled half-cylinder shades.
    for v in [-1., 1.] {
        disc(Mat::RUBBER, y + v * span / 2., 0.073, 0.228, r, 0x191d20);
        b.box_(Mat::STEEL, d, pole_x, y + v * span * 0.38, 0.15, 0.063, 0.271, 0x74797b);
    }
    if let Some(wall) = wall {
        // Two arms, the plate they end on, and a flat down to the name. Est.
        let (top, low) = (y + span * 0.38, y - span * 0.5 - r - 0.249);
        for v in [-1., 1.] {
            b.box_(Mat::STEEL, d, (pole_x + wall) / 2., y + v * span * 0.38, (wall - pole_x).abs() + 0.05, 0.05, 0.04, metal);
        }
        b.box_(Mat::STEEL, d, pole_x, (top + low) / 2., 0.06, top - low + 0.05, 0.05, metal);
        b.box_(Mat::STEEL, d, wall, y, 0.03, span * 0.76 + 0.16, 0.16, metal);
    }
    cluster.heads.push(Lamp {
        signal: *h,
        index: cluster.count,
        count,
        aspect: None,
        road,
        adjacent,
        low_red: false,
        rest: false,
    });
    cluster.count += count;
    let glass = lens(b);
    for i in 0..count {
        let yy = y + span / 2. - i as f64 * pitch;
        let radius = pitch * 0.435;
        disc(Mat::STEEL, yy, -0.065, 0.09, radius * 1.08, 0x41474b);
        disc(Mat::PAINT, yy, 0.213, 0.249, radius, 0x383e40);
        disc(Mat::RUBBER, yy, 0.245, 0.263, radius * 0.88, 0x0c1012);
        b.place_r(
            visor,
            Mat::RUBBER,
            at(0.363),
            x,
            yy,
            radius * 2.,
            0.229,
            radius * 2.,
            0x121719,
            yaw,
            -HALF,
            0.,
        );
        b.place_r(
            aperture,
            glass,
            at(0.268),
            x,
            yy,
            radius * 1.55,
            radius * 1.55,
            1.,
            inactive(),
            yaw,
            0.,
            0.,
        );
    }
    identifier(b, h, pole_x, y - span * 0.5 - r - 0.249);
    if h.role == SignalRole::Departure || h.role == SignalRole::Home {
        // Relay enclosure on the mast with a folded lid, hinge and latch.
        let bx = d + dir * 0.61;
        b.box_(Mat::BASE, bx, pole_x, base + 0.413, 0.317, 0.71, 0.286, 0x8e9592);
        b.box_(Mat::STEEL, bx, pole_x, base + 0.78, 0.355, 0.037, 0.323, 0xb0b6b4);
        let (door, [w, tall, l]) = CASE_DOOR;
        b.box_(door, bx + dir * 0.15, pole_x, base + 0.395, w, tall, l, 0xbfc2bc);
        b.box_(
            Mat::RUBBER,
            bx + dir * 0.171,
            pole_x + 0.08,
            base + 0.41,
            0.026,
            0.11,
            0.028,
            0x40454c,
        );
        if wall.is_some() {
            // Without the post the case has a foot of its own.
            b.box_(Mat::CEMENT, bx, pole_x, (base - 0.33) / 2., 0.33, base + 0.45, 0.30, 0x858581);
        } else {
            b.box_(Mat::RUBBER, d + dir * 0.28, pole_x, base + 0.095, 0.081, 0.093, 0.544, 0x303539);
        }
    }
}

/// The two lamps of `rail_signals::gyeyang` on a thin post, with the wide dark box under
/// them and a round case below that. What the box and the case are for is not known.
fn two_lamps(b: &Batch, head: &rail_signals::gyeyang::Head, cluster: &mut Lamps) {
    use rail_signals::gyeyang::{BOX, LOW, PITCH};
    let (h, x) = (&head.signal, head.x);
    let dir = if h.reverse { -1. } else { 1. };
    let yaw = if dir < 0. { PI } else { 0. };
    let at = |dist: f64| h.d - dir * dist;
    let (base, y) = (head.up - 0.27, head.up + LOW);
    let (black, steel) = (0x191d20, 0x74797b);
    let Shapes { aperture, barrel, visor } = &*SHAPES;
    let disc = |key: Mat, yy: f64, a: f64, z: f64, radius: f64, col: u32| {
        b.place_r(barrel, key, at((a + z) / 2.), x, yy, radius * 2., z - a, radius * 2., col, yaw, HALF, 0.);
    };
    b.box_(Mat::CEMENT, h.d, x, base - 0.05, 0.42, 0.44, 0.40, 0x858581);
    b.box_(Mat::STEEL, h.d, x, base + 0.25, 0.20, 0.16, 0.16, steel);
    b.pole(Mat::STEEL, h.d, x, (base + y) / 2., 0.045, y - base, steel);
    b.box_(Mat::STEEL, h.d, x, y - 1.50, 0.34, 0.04, 0.10, steel);
    disc(Mat::RUBBER, y - 1.18, -0.06, 0.09, 0.10, black);
    b.box_(Mat::RUBBER, h.d, x, y - 0.95, 0.15, 0.16, 0.14, black);
    b.box_(Mat::RUBBER, at(0.04), x, y - 0.65, BOX, 0.33, 0.22, black);
    b.box_(Mat::RUBBER, h.d, x, y - 0.35, 0.15, 0.28, 0.14, black);
    b.box_(Mat::RUBBER, at(0.10), x, y + PITCH / 2., 0.23, PITCH + 0.28, 0.16, black);
    let glass = lens(b);
    cluster.heads.push(Lamp {
        signal: head.start,
        index: cluster.count,
        count: 2,
        aspect: None,
        road: None,
        adjacent: false,
        low_red: true,
        rest: head.rest,
    });
    cluster.count += 2;
    for yy in [y + PITCH, y] {
        disc(Mat::RUBBER, yy, 0.17, 0.194, 0.078, 0x0c1012);
        b.place_r(visor, Mat::RUBBER, at(0.30), x, yy, 0.17, 0.25, 0.17, 0x121719, yaw, -HALF, 0.);
        b.place_r(aperture, glass, at(0.20), x, yy, 0.13, 0.13, 1., inactive(), yaw, 0., 0.);
    }
}

pub fn receiver(b: &Batch, site: &Beacon) {
    let &Beacon { kind, d, reverse } = site;
    let c = &b.course;
    let Some(axis) = running_axis(c, d, reverse) else { return };
    let ats = kind == BeaconKind::Ats;
    let etcs = kind == BeaconKind::Balise;
    let tag = kind == BeaconKind::Tag;
    let pick = |lim: Option<f64>, a: f64, e: f64, t: f64, rest: f64| {
        lim.unwrap_or(if ats {
            a
        } else if etcs {
            e
        } else if tag {
            t
        } else {
            rest
        })
    };
    let right = if reverse { -1. } else { 1. } * c.layout_sign(d);
    let lim = c.line.train.code == "Kk";
    let guard = on_han(c, d);
    // The LIM reaction rail occupies the middle 480 mm of the track.
    // Leave the inspection cable and both mounting clips in the same channel.
    let shift = right
        * if lim {
            0.427
        } else if ats {
            if guard {
                0.302
            } else {
                0.365
            }
        } else {
            0.
        };
    let w = pick(lim.then_some(0.2), 0.214, 0.457, 0.268, 0.302);
    let l = pick(None, 0.635, 0.383, 0.308, 0.412);
    let tint = if ats {
        0xe5cfaa
    } else if etcs {
        0xf3b824
    } else if tag {
        0xebdc9c
    } else {
        0xcab56f
    };
    let strap = w + if lim { 0.072 } else { 0.112 };
    // Keep the diverging rail out of the coil and the transverse straps.
    let rail = rail_centre(c.line.train.gauge);
    for at in [d - l / 2., d, d + l / 2.] {
        for x in [0., gap_at(c, at)].into_iter().chain(side_roads(c, at)) {
            if ((axis + shift - x).abs() - rail).abs() < strap * 0.5 + 0.08 {
                return;
            }
        }
    }
    // Use the same crossfall as the rails, including right-running layouts.
    let roll = b.frame(d).roll * c.layout_sign(d);
    // The national railway has cases of its own at the same places.
    if super::props::placing::gear(b, site, axis, shift, roll) {
        return;
    }
    let (cos, sin) = (js::cos(roll), js::sin(roll));
    let part = |key: Mat, along: f64, across: f64, y: f64, width: f64, height: f64, length: f64, col: u32| {
        let x = shift + across;
        b.box_r(
            key,
            d + along,
            axis + x * cos - y * sin,
            y * cos + x * sin,
            width,
            height,
            length,
            col,
            0.,
            0.,
            roll,
        );
    };
    part(Mat::RUBBER, 0., 0., -0.112, w + 0.045, 0.044, l + 0.035, 0x282d32);
    part(Mat::PAINT, 0., 0., -0.064, w, 0.059, l, tint);
    part(Mat::PAINT, 0., 0., -0.031, w * 0.77, 0.009, l * 0.77, tint);
    for v in [-1., 1.] {
        part(Mat::STEEL, v * l * 0.33, 0., -0.145, strap, 0.035, 0.061, 0x737774);
        for u in [-1., 1.] {
            part(Mat::STEEL, v * l * 0.413, u * w * 0.403, -0.03, 0.018, 0.013, 0.018, 0xb1aaa1);
        }
    }
    if ats {
        // ATS case centre mark, SR figure 6-33.
        part(Mat::PAINT, 0., 0., -0.025, 0.105, 0.002, 0.009, 0x765945);
        part(Mat::PAINT, 0., 0., -0.025, 0.009, 0.002, 0.109, 0x765945);
    }
    if !tag {
        let point = |along: f64, x: f64, y: f64| b.coord(d + along, axis + x * cos - y * sin, y * cos + x * sin);
        let start = point(l * 0.46, shift, -0.086);
        let bend = point(l * 0.5 + 0.227, shift, -0.129);
        b.rod(Mat::RUBBER, start, bend, 0.017, 0x27272b, 0.);
        b.rod(
            Mat::RUBBER,
            bend,
            point(l * 0.5 + 0.286, if guard { 0.424 } else { 0.552 } * right, -0.161),
            0.017,
            0x383a3e,
            0.,
        );
    }
}

impl Lamps {
    /// Find the lenses in the finished chunk.
    pub fn attach(&mut self, model: &Model) {
        let lens = |shape: &Shape| matches!(shape, Shape::Standard(g) if Arc::ptr_eq(g, &SHAPES.aperture));
        if let Some(i) = model.draws.iter().position(|d| lens(&d.shape)) {
            self.draw = i;
            self.instances = model.draws[i].instances.clone();
            self.group();
        }
    }
    /// Which lamps belong together, and how far the next post is.
    fn group(&mut self) {
        use rail_signals::Kind;
        let group = |index: usize, count: usize, apart: bool| Group { lamps: index..index + count, apart, room: f64::INFINITY, floor: None };
        let mut list: Vec<Group> = self.heads.iter().map(|h| group(h.index, h.count, true)).collect();
        for head in &self.beside {
            // The figure of an indicator with letters and an arrow are dense fields already.
            if !matches!(head.site.kind, Kind::RouteText | Kind::RouteArrows) {
                let apart = matches!(head.site.kind, Kind::Main { .. } | Kind::Shunt { .. });
                list.push(group(head.index, head.bulbs.len(), apart));
            }
        }
        let feet: Vec<Vector3> = list.iter().map(|g| place(&self.instances[g.lamps.start])).collect();
        for (g, a) in list.iter_mut().zip(&feet) {
            let far = feet.iter().map(|b| js::hypot(&[a.x - b.x, a.z - b.z]));
            // Closer than this they are on the same post.
            g.room = far.filter(|r| *r > 0.5).fold(f64::INFINITY, js::min);
        }
        for head in &self.beside {
            if matches!(head.site.kind, Kind::RouteRows | Kind::RouteText | Kind::RouteArrows) {
                let lamps = &self.instances[head.index..head.index + head.bulbs.len()];
                list.iter_mut().filter(|g| g.apart).for_each(|g| g.keep_above(&self.instances[g.lamps.clone()], lamps));
            }
        }
        self.groups = list;
    }
    /// Takes the place of `old`, whose section is built again. Discs that were seen
    /// already do not grow once more.
    pub fn replace(&mut self, old: &Lamps) {
        if let (Some(far), Some(old)) = (&mut self.far, &old.far) {
            far.since = old.since;
        }
    }
    /// Adds the draw of the discs to the model whose lenses are attached. It has one
    /// place for every lamp, and none is seen before `look`.
    pub fn add_far(&mut self, model: &mut Model) {
        if self.instances.is_empty() {
            return;
        }
        let mut draw = Draw::instanced(&SHAPES.aperture, model.draws[self.draw].material, self.instances.clone());
        if let Some(sphere) = &mut draw.sphere {
            // The widest discs, moved apart and towards the eye.
            sphere.radius += 6.;
        }
        for i in &mut draw.instances {
            i.columns[0] = [0.; 3];
            i.columns[1] = [0.; 3];
        }
        self.far = Some(Far { draw: model.push(draw), since: None, shown: None });
    }
    fn far_discs(&self, seen: &Sight, grown: f64) -> Vec<Instance> {
        let mut out = vec![];
        for g in &self.groups {
            discs(&self.instances[g.lamps.clone()], g, seen, grown, &mut out);
        }
        out
    }
    /// The discs for this frame, after `update`. `now` is in milliseconds. With `settle`
    /// they have their full size at once.
    pub fn look(&mut self, seen: &Sight, now: f64, settle: bool, id: ModelId, sink: &mut dyn SceneSink) {
        let Some(far) = &self.far else { return };
        let since = far.since.unwrap_or(if settle { f64::NEG_INFINITY } else { now });
        let list = self.far_discs(seen, smoothstep(0., DAWN, (now - since) / 1000.));
        let Some(far) = &mut self.far else { return };
        far.since = Some(since);
        if far.shown.as_ref() == Some(&list) {
            return;
        }
        if !list.is_empty() {
            sink.write_instances(id, far.draw, 0, &list);
        }
        if far.shown.as_ref().map(Vec::len) != Some(list.len()) {
            sink.set_instance_count(id, far.draw, list.len());
        }
        far.shown = Some(list);
    }
    /// `updateWayside`: recolour the lamps whose aspect changed, and return
    /// the instances to write again.
    pub fn update(&mut self, sim: &SignalState) -> Option<Range<usize>> {
        let mut changed: Option<Range<usize>> = None;
        if self.instances.is_empty() {
            return None;
        }
        let dark = inactive();
        for lamp in &mut self.heads {
            let aspect = if lamp.rest { Aspect::R } else { aspect_on(&lamp.signal, sim, lamp.adjacent, lamp.road) };
            if lamp.aspect == Some(aspect) {
                continue;
            }
            lamp.aspect = Some(aspect);
            let i = lamp.index;
            let mut set = |i: usize, on: bool, col: Color| {
                let c = if on { col } else { dark };
                self.instances[i].color = [c.r as f32, c.g as f32, c.b as f32];
            };
            let stop = aspect == Aspect::R;
            if lamp.count == 2 {
                let [red, white] = if lamp.low_red { [i + 1, i] } else { [i, i + 1] };
                set(red, stop, RED);
                set(white, !stop, WHITE);
            } else {
                // From top to bottom Y R G, plus a second amber for YY.
                set(i, matches!(aspect, Aspect::Y | Aspect::YY | Aspect::YG), AMBER);
                set(i + 1, stop, RED);
                set(i + 2, matches!(aspect, Aspect::G | Aspect::YG), lamp.road.map_or(GREEN, proceed));
                if lamp.count == 4 {
                    set(i + 3, aspect == Aspect::YY, AMBER);
                }
            }
            // Heads are in order, so the range only grows at its end.
            let first = changed.map_or(i, |r| r.start);
            changed = Some(first..i + lamp.count);
        }
        // These follow the heads of the plan in the same draw.
        for head in &mut self.beside {
            // The heads of the other roads never change.
            if head.shown.is_some() && head.site.control == rail_signals::Watch::Rest {
                continue;
            }
            let shown = rail_signals::state::display(&head.site, sim);
            if head.shown == Some(shown) {
                continue;
            }
            head.shown = Some(shown);
            for (i, bulb) in head.bulbs.iter().enumerate() {
                let c = rail_signals::state::colour(*bulb, &shown).unwrap_or(dark);
                self.instances[head.index + i].color = [c.r as f32, c.g as f32, c.b as f32];
            }
            let first = changed.map_or(head.index, |r| r.start);
            changed = Some(first..head.index + head.bulbs.len());
        }
        changed
    }
}
/// Draw equipment of a direction at the level of its own rails. The opposite road
/// may climb or fall apart from the player's, and its rails are laid the same way.
fn on_own_level(b: &Batch, d: f64, reverse: bool, draw: impl FnOnce()) {
    let c = &b.course;
    if reverse && c.beside(d) != 0. && running_axis(c, d, true).is_some_and(|x| x != 0.) {
        b.raised((BESIDE, |c, _, d| c.beside(d)), draw);
    } else {
        draw();
    }
}
/// Fills the batch and returns its lamps, if it has any.
pub fn wayside(b: &Batch, a: f64, z: f64) -> Option<Lamps> {
    let c = &b.course;
    if !c.line.code.starts_with('K') || c.line.code == "Kp" {
        return None;
    }
    red_footbridge(b, a, z, gap_at(c, (a + z) / 2.) / 2.);
    banwol_crossings(b, a, z);
    for beacon in super::props::placing::starting_coils(c, a, z) {
        super::props::placing::lay(b, &beacon);
    }
    let mut cluster = Lamps::default();
    // Every head of the section is in the same two draws of each material.
    let stages = rail_signals::models::Stages::new(b, a, z);
    for site in WaysidePlan::of(c).sites_in(a, z) {
        let d = match site {
            WaysideSite::Beacon(beacon) => {
                if super::props::placing::replaced(c, beacon) {
                    continue;
                }
                on_own_level(b, beacon.d, beacon.reverse, || receiver(b, beacon));
                continue;
            }
            WaysideSite::Signal(h) => h.d,
            WaysideSite::Marker(m) => m.post.unwrap_or(m.d),
        };
        let st = c.nearest(d);
        if (st.d - d).abs() < drawn_reach(c, st, d - st.d) + 1.2 {
            continue;
        }
        match site {
            WaysideSite::Signal(h) if plan_head::applies(c, h) => {
                let first = plan_head::place(c, h, false);
                // The two central tracks of the four-track part have heads of their own.
                let paired = gyeongin_road(c, d, false).is_some() && siding_at(c, d).abs() >= 4.14 && gyeongin_road(c, d, true).is_some();
                let second = plan_head::place(c, h, true).filter(|o| paired && first.is_none_or(|p| plan_head::apart(p, *o)));
                for (at, adjacent) in [(first, false), (second, true)] {
                    let Some(at) = at else { continue };
                    let road = gyeongin_road(c, d, adjacent);
                    let count = if road.is_some() { 3 } else { rail_signals::places::lamps(c, h) };
                    let dir = if h.reverse { -1. } else { 1. };
                    // What hangs lowest on the same post.
                    let under = rail_signals::places::sites(c, d - 0.01, d + 0.01)
                        .into_iter()
                        // Those of the other roads show nothing, and have posts of their own.
                        .filter(|s| !adjacent && s.mount == rail_signals::Mount::Shared && s.dir == dir && s.control != rail_signals::Watch::Rest)
                        // The number stays over a shunting signal.
                        .filter(|s| !matches!(s.kind, rail_signals::Kind::Shunt { .. }))
                        .min_by(|a, b| a.low.total_cmp(&b.low))
                        .map(|s| (s.kind, s.low));
                    cluster.heads.push(Lamp { signal: *h, index: cluster.count, count, aspect: None, road, adjacent, low_red: false, rest: false });
                    cluster.count += count;
                    let glass = lens(b);
                    plan_head::draw(&stages, h, at, count, plan_head::MAIN, under, &mut |l| {
                        let size = l.radius * 2.;
                        b.place_r(&SHAPES.aperture, glass, l.d, l.x, l.y, size, size, 1., inactive(), l.yaw, 0., 0.);
                    });
                }
            }
            WaysideSite::Signal(h) => {
                let tunnel = c.tunnel(d);
                let low = tunnel || h.control == Control::Mixed || h.role == SignalRole::Route;
                let top = if h.role == SignalRole::Circuit {
                    1.88
                } else if low {
                    2.74
                } else {
                    3.8
                };
                // The tunnel mast is offset farther from the head than the open
                // mast. Include the projecting lid of the relay cabinet in both.
                let x = post_position(c, d, h.reverse, if tunnel { 0.27 } else { 0.231 }, top, false);
                let road = gyeongin_road(c, d, false);
                if let Some(x) = x {
                    on_own_level(b, d, h.reverse, || housing(b, h, x, &mut cluster, road, false));
                }
                // The two central tracks are present only on the four-track part
                // of the line. Fit a separate head on the left of each approach.
                if road.is_some() && siding_at(c, d).abs() >= 4.14 {
                    let paired = gyeongin_road(c, d, true);
                    let other = post_position(c, d, h.reverse, 0.231, top, true);
                    if let (Some(_), Some(other)) = (paired, other)
                        && x.is_none_or(|x| (other - x).abs() > 0.6)
                    {
                        housing(b, h, other, &mut cluster, paired, true);
                    }
                }
            }
            WaysideSite::Marker(m) => {
                // 고가에는 둑이 없다.
                if let Some([at, x]) = deck_post(c, d) {
                    marker(b, &Marker { post: Some(at), ..*m }, x);
                    continue;
                }
                // Those of the national railway stand on both banks, outside of the masts.
                let banks = if matches!(m.kind, MarkerKind::Metres { .. }) { super::props::placing::distance_places(b, d) } else { vec![] };
                for x in &banks {
                    kilopost(b, m, *x);
                }
                if banks.iter().any(|x| *x < 0.) {
                    continue;
                }
                let margin = if matches!(m.kind, MarkerKind::Metres { .. }) {
                    0.124
                } else {
                    0.345
                };
                if let Some(x) = post_position(c, d, false, margin, 2.12, false) {
                    marker(b, m, x);
                }
            }
            WaysideSite::Beacon(_) => {}
        }
    }
    for head in rail_signals::gyeyang::heads(c).iter().filter(|h| (a..z).contains(&h.signal.d)) {
        two_lamps(b, head, &mut cluster);
    }
    rail_signals::draw(&stages, &b.course, a, z, |site, lenses| {
        if lenses.is_empty() {
            return;
        }
        let glass = lens(b);
        for l in lenses {
            let size = l.radius * 2.;
            b.place_r(&SHAPES.aperture, glass, l.d, l.x, l.y, size, size, 1., inactive(), l.yaw, 0., 0.);
        }
        let bulbs: Vec<_> = lenses.iter().map(|l| l.bulb).collect();
        let index = cluster.count;
        cluster.count += bulbs.len();
        cluster.beside.push(Beside { site: site.clone(), bulbs, index, shown: None });
    });
    stages.finish();
    (cluster.count > 0).then_some(cluster)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::signal_traffic::Estimates;

    /// Red is the lower lamp of both heads at Gyeyang, and one of them never clears.
    #[test]
    fn red_is_below_at_gyeyang() {
        let kit = Surfaces::open();
        for c in rail_signals::gyeyang::courses() {
            let heads = rail_signals::gyeyang::heads(&c);
            let d = heads[0].signal.d;
            let b = Batch::new(&c, &kit, "");
            let mut lamps = wayside(&b, d - 0.5, d + 0.5).unwrap();
            lamps.attach(&b.finish());
            let estimates = Estimates::default();
            let dark = inactive().r as f32;
            // A train across the signal, then one far beyond it.
            for (position, held) in [(d, true), (if d > c.length / 2. { 200. } else { c.length - 200. }, false)] {
                lamps.update(&SignalState {
                    course: &c,
                    service: None,
                    service_time: 0.,
                    position,
                    last: c.stations.len() - 1,
                    estimates: &estimates,
                    signals: None,
                });
                let two: Vec<&Lamp> = lamps.heads.iter().filter(|l| l.low_red).collect();
                assert_eq!(two.len(), 2, "{:+}", c.dir);
                for lamp in two {
                    let [up, low] = [0, 1].map(|k| &lamps.instances[lamp.index + k]);
                    assert!(place(up).y > place(low).y + 0.1);
                    let lit = [up, low].map(|i| i.color[0] != dark);
                    // The train the other way is not told of here.
                    if lamp.rest || held && !lamp.signal.reverse {
                        assert_eq!(lit, [false, true], "{:+} at {position}", c.dir);
                        assert!(low.color[0] > 10. * low.color[1]);
                    } else {
                        assert!(lit[0] != lit[1]);
                    }
                }
            }
        }
    }

    /// Line 2 keeps the older heads. The doors of their cases are smooth steel only where
    /// they are compared with the web.
    #[test]
    fn case_doors_are_no_mirrors() {
        let (kit, c) = (Surfaces::open(), open_course("K2"));
        let mut doors: Vec<Mat> = vec![];
        for site in WaysidePlan::of(&c).sites_in(0_f64, c.length) {
            let WaysideSite::Signal(h) = site else { continue };
            let b = Batch::new(&c, &kit, "");
            drop(wayside(&b, h.d - 0.5_f64, h.d + 0.5_f64));
            for draw in b.finish().draws {
                let size = |i: &Instance| {
                    let e = i.matrix().elements;
                    [0_usize, 4, 8].map(|k| (e[k].powi(2) + e[k + 1].powi(2) + e[k + 2].powi(2)).sqrt())
                };
                let door = |i: &&Instance| size(i).iter().zip(CASE_DOOR.1).all(|(a, b)| (a - b).abs() < 1e-4_f64);
                doors.extend(draw.instances.iter().filter(door).map(|_| draw.material));
            }
        }
        println!("{} doors", doors.len());
        assert!(!doors.is_empty());
        assert!(doors.iter().all(|key| WEB_LOOK || *key != Mat::STEEL));
    }

    /// 구일과 구로 갈림의 고가에서 표지는 난간 뒤에 선다. 어느 부분도 열차의 자리에 들지 않고, 판은 난간의 윗대 위에 있다.
    #[test]
    fn boards_on_the_viaducts_stand_behind_the_railings() {
        use crate::scene::off_tracks::ROOM;
        use crate::scene::pieces::pieces;
        use crate::seoul::network::{Database, departure};
        /// 구일의 난간의 윗대.
        const TOP: f64 = 1.193;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for line in ["K1", "K1S"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let mut seen = 0;
                for site in &WaysidePlan::of(&c).sites {
                    let WaysideSite::Marker(m) = site else { continue };
                    let Some([d, x]) = deck_post(&c, m.post.unwrap_or(m.d)) else { continue };
                    seen += 1;
                    let b = Batch::new(&c, &kit, "");
                    marker(&b, &Marker { post: Some(d), ..*m }, x);
                    for p in pieces(&b.finish()).iter().flat_map(|p| &p.points) {
                        let (off, y) = (-cross_section(&c, p.x, p.z, d).1, p.y - c.frame(d).y);
                        assert!(off >= ROOM, "{line} {dir:+} {d:.0} {:?}: {off:.3}", m.kind);
                        assert!(off > 2.65 || y > TOP, "{line} {dir:+} {d:.0} {:?}: 난간에 닿음 {off:.2} {y:.2}", m.kind);
                    }
                }
                println!("{line} {dir:+}: 고가의 표지 {seen}개");
                assert!(seen > 0 || line != "K1", "{line} {dir:+}");
            }
        }
    }

    fn open_course(key: &str) -> std::sync::Arc<Course> {
        use crate::seoul::network::{departure, Database};
        // The lines ask it again for the roads of others, so it stays.
        static DATA: LazyLock<Arc<Database>> =
            LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());
        let db = &*DATA;
        let (plan, tracks) = departure(db, key, 0, 1., None, None);
        std::sync::Arc::new(Course::new(&plan.line, 1., &tracks))
    }
    /// Every section of some lines whose lamps are attached, with its course.
    fn sections() -> Vec<(std::sync::Arc<Course>, Vec<Lamps>)> {
        let kit = Surfaces::open();
        let route = |key: &str| {
            let c = open_course(key);
            let mut out = vec![];
            let mut a = 0.;
            while a < c.length {
                let b = Batch::new(&c, &kit, "");
                if let Some(mut lamps) = wayside(&b, a, a + 60.) {
                    lamps.attach(&b.finish());
                    out.push(lamps);
                }
                a += 60.;
            }
            (c, out)
        };
        ["K1", "K2", "Kf", "K9"].map(route).into()
    }
    fn state<'a>(c: &'a Course, position: f64, estimates: &'a Estimates) -> SignalState<'a> {
        SignalState {
            course: c,
            service: None,
            service_time: 0.,
            position,
            last: c.stations.len() - 1,
            estimates,
            signals: None,
        }
    }
    /// An eye `d` metres before a lamp, or behind it.
    fn before(i: &Instance, d: f64, dim: f64) -> Sight {
        let [x, y, z] = i.columns[2].map(|v| v as f64);
        Sight { eye: *place(i).add_scaled_vector(v3(x, y, z), d), zoom: 1., dim }
    }
    fn lit(lamps: &[Instance]) -> Vec<Instance> {
        let dark = inactive().to_array().map(|v| v as f32);
        lamps.iter().filter(|i| i.color != dark).copied().collect()
    }
    /// The colours follow the lamps through every state that a run brings about.
    #[test]
    fn every_lit_lamp_has_one_disc_of_its_colour() {
        let (mut seen, mut changes) = (0, 0);
        for (c, list) in &mut sections() {
            let estimates = Estimates::default();
            for lamps in list {
                for k in 0..12 {
                    let changed = lamps.update(&state(c, c.length * k as f64 / 11., &estimates)).is_some();
                    changes += (k > 0 && changed) as usize;
                    for g in &lamps.groups {
                        let all = &lamps.instances[g.lamps.clone()];
                        let lit = lit(all);
                        let look = |sight: Sight| {
                            let mut out = vec![];
                            discs(all, g, &sight, 1., &mut out);
                            out
                        };
                        for (d, dim) in [(200., 0.), (400., 1.), (600., 0.5)] {
                            let out = look(before(&all[0], d, dim));
                            assert_eq!(out.len(), lit.len(), "{d} m");
                            for (disc, lamp) in out.iter().zip(&lit) {
                                let ahead = js::max(BEFORE, STEP * d * d) / d;
                                let share = js::pow(width(lamp) * (1. - ahead) / width(disc), dim);
                                for (a, b) in disc.color.iter().zip(lamp.color) {
                                    assert!((*a as f64 - b as f64 * share).abs() < 0.03 * share + 1e-4, "{disc:?} {lamp:?}");
                                }
                                seen += 1;
                            }
                        }
                        // Close by the glass is enough, and from behind nothing shines.
                        assert!(look(before(&all[0], 30., 0.)).is_empty());
                        assert!(look(before(&all[0], -400., 0.)).is_empty());
                    }
                }
            }
        }
        assert!(seen > 1000 && changes > 20, "{seen} discs, {changes} changes");
    }
    /// From one step to the next a lamp neither jumps in size nor in light.
    #[test]
    fn lamps_grow_smoothly_on_the_screen() {
        let mut seen = 0_usize;
        for (c, list) in &mut sections() {
            let estimates = Estimates::default();
            for lamps in list {
                lamps.update(&state(c, 0., &estimates));
                for g in &lamps.groups {
                    let all = &lamps.instances[g.lamps.clone()];
                    let Some(&lamp) = lit(all).first() else { continue };
                    seen += 1;
                    for dim in [0., 1.] {
                        let mut last: Option<[f64; 2]> = None;
                        let mut d = 780.;
                        while d > 30. {
                            let mut out = vec![];
                            discs(all, g, &before(&lamp, d, dim), 1., &mut out);
                            // How wide it looks at 1 m, and its brightness.
                            let ahead = js::max(BEFORE, STEP * d * d) / d;
                            let now = out.first().map_or([width(&lamp) / d, 1.], |o| {
                                let bright = |i: &Instance| i.color.iter().map(|v| *v as f64).sum::<f64>();
                                [width(o) / (1. - ahead) / d, bright(o) / bright(&lamp)]
                            });
                            if let Some(last) = last {
                                for (a, b) in now.iter().zip(last) {
                                    assert!((a / b - 1.).abs() < 0.025, "{last:?} to {now:?} at {d} m");
                                }
                            }
                            last = Some(now);
                            d /= 1.02;
                        }
                    }
                }
            }
        }
        assert!(seen > 0, "no lamp is lit");
    }
    /// Lamps of one head stay apart and in their order, and none reaches the next post.
    #[test]
    fn discs_are_not_mistaken_for_others() {
        let mut seen = [0_usize; 2];
        for (c, list) in &mut sections() {
            let estimates = Estimates::default();
            for lamps in list {
                for k in 0..12 {
                    lamps.update(&state(c, c.length * k as f64 / 11., &estimates));
                    for g in &lamps.groups {
                        let all = &lamps.instances[g.lamps.clone()];
                        let lit = lit(all);
                        for d in [100., 200., 400., 680.] {
                            let mut out = vec![];
                            discs(all, g, &before(&all[0], d, 0.), 1., &mut out);
                            seen[0] += out.len();
                            seen[1] += out.len().saturating_sub(1);
                            for (k, a) in out.iter().enumerate() {
                                assert!(width(a) <= js::max(SPOT * d, width(&lit[k])) + 1e-6);
                                assert!(width(a) <= g.room + 1e-6);
                                for (j, b) in out[..k].iter().enumerate() {
                                    let clear = if g.apart { ASUNDER } else { 1. };
                                    assert!(place(a).distance_to(place(b)) >= clear * width(a) * 0.999 - 1e-3, "{a:?} {b:?}");
                                    if g.apart {
                                        let above = |list: &[Instance]| place(&list[j]).y > place(&list[k]).y;
                                        assert_eq!(above(&lit), above(&out));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(seen.iter().all(|n| *n > 0), "{seen:?} discs and neighbours");
    }
    /// A lamp of a head at `y`, looking along +z.
    fn lamp(y: f64, size: f64, color: Color) -> Instance {
        let s = size as f32;
        Instance {
            columns: [[s, 0., 0.], [0., s, 0.], [0., 0., 1.], [0., y as f32, 0.]],
            color: color.to_array().map(|v| v as f32),
        }
    }
    /// The discs of a signal over a route indicator rise before they reach it.
    #[test]
    fn discs_stay_above_the_indicator() {
        let head = |lit: [bool; 4]| -> Vec<Instance> {
            let tints = [AMBER, RED, GREEN, AMBER];
            (0..4).map(|i| lamp(5.94 - 0.18 * i as f64, 0.12, if lit[i] { tints[i] } else { inactive() })).collect()
        };
        let rows = [4.8, 4.61, 4.42].map(|y| lamp(y, 0.083, WHITE));
        let letter = [lamp(4.6, 0.4, AMBER)];
        for (under, edge) in [(&rows[..], 4.895), (&letter[..], 4.8)] {
            for lit in [[true, false, false, true], [true, false, true, false], [false, false, true, false]] {
                let own = head(lit);
                let mut g = Group { lamps: 0..4, apart: true, room: f64::INFINITY, floor: None };
                g.keep_above(&own, under);
                assert!((g.floor.unwrap() - edge).abs() < 1e-3, "{:?}", g.floor);
                for d in [100., 300., 450., 680.] {
                    let seen = before(&own[0], d, 0.);
                    let mut out = vec![];
                    discs(&own, &g, &seen, 1., &mut out);
                    for disc in &out {
                        // Back along the line of sight into the plane of the glass.
                        let at = place(disc);
                        let far = seen.eye.z / (seen.eye.z - at.z);
                        let bottom = seen.eye.y + (at.y - width(disc) / 2. - seen.eye.y) * far;
                        assert!(bottom > edge - 0.01, "{lit:?} at {d} m: {bottom} under {edge}");
                    }
                }
            }
        }
        // One that hangs higher, stands elsewhere or looks the other way is no floor.
        let own = head([true; 4]);
        let mut back = rows;
        back.iter_mut().for_each(|i| i.columns[2] = [0., 0., -1.]);
        let mut aside = rows;
        aside.iter_mut().for_each(|i| i.columns[3][0] = 2.);
        for other in [&back[..], &aside[..], &[lamp(6.5, 0.083, WHITE)][..]] {
            let mut g = Group { lamps: 0..4, apart: true, room: f64::INFINITY, floor: None };
            g.keep_above(&own, other);
            assert_eq!(g.floor, None);
        }
    }
    /// A section that is built again goes on from the time of the old one.
    #[test]
    fn a_new_section_goes_on_where_the_old_one_was() {
        let far = |since| Lamps { far: Some(Far { draw: 0, since, shown: None }), ..Lamps::default() };
        let mut new = far(None);
        new.replace(&far(Some(5.)));
        assert_eq!(new.far.as_ref().unwrap().since, Some(5.));
        new.replace(&Lamps::default());
        assert_eq!(new.far.unwrap().since, Some(5.));
    }
    /// The discs have a draw of their own that is empty until somebody looks.
    #[test]
    fn discs_share_one_more_draw() {
        let c = open_course("K1");
        let b = Batch::new(&c, &Surfaces::open(), "");
        let mut lamps = wayside(&b, 0., 3000.).unwrap();
        let mut model = b.finish();
        lamps.attach(&model);
        let (n, count) = (model.draws.len(), lamps.instances.len());
        lamps.add_far(&mut model);
        assert_eq!(model.draws.len(), n + 1);
        let draw = &model.draws[n];
        assert_eq!(draw.material, model.draws[lamps.draw].material);
        assert!(draw.instances.len() == count && draw.instances.iter().all(|i| width(i) == 0.));
        lamps.update(&state(&c, 0., &Estimates::default()));
        assert!(lamps.far_discs(&Sight::new(place(&lamps.instances[0]), 68., 0., 1.), 1.).len() <= count);
    }
}
