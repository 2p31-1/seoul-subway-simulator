//! Round clipped shrubs between the tracks, only where a film showed them:
//! - Sangnoksu, both sides towards Banwol: a strip of grass between the running
//!   track and the refuge track with a row of low mounds (w82nya1_t0c 0 and 3 s).
//! - Geumcheon-gu Office from Gwangmyeong (7IZCumA9B_c 84 s) and Sindorim towards
//!   Yeongdeungpo (291 s): two or three just beside the track to Yeongdeungpo.
//! - Oido towards Jeongwang, beside both outer tracks: a strip of grass with a loose row of
//!   them (photos 26463 and 28901 beside the track to Seoul, 25681 beside the other).
//! The films tell the gap between the tracks and the station; metres along the
//! track, numbers and sizes are estimates. The leaves stay on in winter, when the
//! second film was made.
use super::super::form::{Form, MATTE, Made};
use super::*;
use crate::course::{Course, Platform};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::avenue_trees::shrub;
use crate::scene::catenary::from_mast;
use crate::scene::clipped_leaves::NEEDLES;
use crate::scene::flora::Shrub;
use crate::scene::geometry::{P, Sweep};
use crate::scene::loop_bed::bed_at;
use crate::scene::mapped_roads::mapped_levels;
use crate::scene::rail_ground::rail_decks;
use crate::scene::rail_signals::places::rails;
use crate::scene::season::turf;
use crate::scene::turnout::platform_reach;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::scene::wayside::cross_section;
use crate::seoul::map::l1::fast;
use std::sync::{Arc, LazyLock};

/// Radius and height.
const SIZES: [[f64; 2]; 3] = [[0.6, 0.85], [0.8, 1.1], [1.25, 1.35]];
/// How much lower than that some of them are, est.
const LOWER: f64 = 0.16;
/// A green with as much blue as red keeps its leaves in `season.rs`.
const GREEN: u32 = 0x4a604a;
const RED: u32 = 0x5c3f38;
/// From a track centre to the leaves.
pub(super) const CLEAR: f64 = 2.45;
/// Below the rail: the grass laid here, and the gravel of `way.rs` and `mapped_roads.rs`.
const GRASS: f64 = -0.40;
const GRAVEL: f64 = -0.46;
/// The top of the bank between the four tracks of Line 1 (`rail_bank`).
const BANK: f64 = -0.56;

/// The mound on its own foot, which goes a little into the ground.
pub(super) fn mound([r, h]: [f64; 2], tone: u32) -> Made {
    const SIDES: usize = 16;
    let ring = |&[part, up]: &[f64; 2]| {
        (0..SIDES)
            .map(|i| {
                let a = i as f64 / SIDES as f64 * js::PI * 2.;
                let bump = 1. + 0.05 * js::sin(3. * a + 5. * up) + 0.04 * js::sin(7. * a - 9. * up);
                let (s, c) = js::sin_cos(a);
                [s * r * part * bump / 1.09, h * up, c * r * part * bump / 1.09]
            })
            .collect::<Vec<_>>()
    };
    let rings = [[0.84, -0.1], [1., 0.2], [0.99, 0.5], [0.86, 0.76], [0.56, 0.94], [0.2, 1.]];
    let mut f = Form::default();
    f.loft(MATTE, tone, &rings.iter().map(ring).collect::<Vec<_>>(), [false, true]);
    f.done()
}
pub(super) fn models() -> &'static [[Arc<Made>; 3]; 2] {
    static MADE: LazyLock<[[Arc<Made>; 3]; 2]> = LazyLock::new(|| [GREEN, RED].map(|tone| SIZES.map(|size| Arc::new(mound(size, tone)))));
    &MADE
}

#[derive(Clone, Copy, Debug)]
struct Bush {
    d: f64,
    x: f64,
    y: f64,
    size: usize,
    red: bool,
}
/// The grass between a running track and its refuge track from `a` to `z`.
#[derive(Clone, Copy)]
struct Strip {
    a: f64,
    z: f64,
    up: bool,
    /// With the white strip beside the running track.
    kerb: bool,
}
struct Plan {
    bushes: Vec<Bush>,
    strips: Vec<Strip>,
    /// Shrubs that stand between two beds with nothing laid there.
    bare: Vec<Bush>,
}
impl Plan {
    fn new() -> Self {
        Self { bushes: vec![], strips: vec![], bare: vec![] }
    }
}

/// The running track and the refuge track for trains to Banwol, or the other two.
fn pair(c: &Course, d: f64, up: bool) -> [f64; 2] {
    let pairs = [[0., siding_at(c, d)], [gap_at(c, d), far_siding_at(c, d)]];
    // The up road lies on the right of someone who looks towards Oido.
    let right = |p: &[f64; 2]| (p[0] - gap_at(c, d) / 2.) * c.layout_sign(d) * c.dir > 0.;
    pairs.into_iter().find(|p| width(*p) > 0.01 && right(p) == up).unwrap_or([0.; 2])
}
fn width([main, side]: [f64; 2]) -> f64 {
    js::abs(side - main)
}
/// Metres past a station in the down direction. Trains back look them up on the
/// reference course, so that both find the same place on a curve.
pub(super) fn past(c: &Course, st: &Platform, t: f64) -> f64 {
    let mut d = st.d + c.dir * t;
    let Some(lane) = &c.track.lane else { return d };
    let home = &lane.course;
    let Some(there) = home.stations.iter().find(|s| s.stop.code == st.stop.code) else { return d };
    for _ in 0..4 {
        d += (there.d + home.dir * t - lane.reference(d)) * home.dir * c.dir;
    }
    d
}
/// The shuttle to Gwangmyeong as Line 1 sees it, or the other way round.
fn beside_line<'a>(c: &'a Course, code: &str) -> Option<&'a Arc<Course>> {
    let home = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    home.track.others.as_ref()?.courses().iter().find(|o| o.line.code == code)
}
/// The same shrub as another line past Geumcheon-gu Office finds it.
fn seen_from(o: &Course, c: &Course, b: &Bush) -> Option<Bush> {
    let st = o.stations.iter().find(|s| s.stop.code == "P144")?;
    let p = c.place(b.d, b.x * c.layout_sign(b.d), 0.);
    let (d, x) = cross_section(o, p.x, p.z, past(o, st, 185.));
    // The gravel between its roads (`loop_bed.rs`) lies higher than the bank.
    Some(Bush { d, x, y: bed_at(o, d, x).unwrap_or(BANK), ..*b })
}
/// Clear on every line that passes it.
fn free(c: &Course, b: &Bush) -> bool {
    let also = if c.line.code == "K1G" { beside_line(c, "K1S") } else { None };
    clear(c, b) && also.is_none_or(|o| seen_from(o, c, b).is_none_or(|b| clear(o, &b)))
}
fn clear(c: &Course, b: &Bush) -> bool {
    room(c, b.d, b.x, SIZES[b.size][0])
}
/// Clear of the masts, which each direction counts from its own start, of bridges
/// and of every train.
/// 한 지도에서는 두 방향 모두 기준 선형의 전주를 본다. 전주는 거기서 세우고, 경간 안에 더하는 받침은 선형마다 제 칸의 굽이로
/// 정하므로 상행이 제 것을 보면 오이도에서 관목이 1 m 다른 자리에 선다.
pub(super) fn room(c: &Course, d: f64, x: f64, r: f64) -> bool {
    let (home, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    let mast = |d: f64| from_mast(home, d);
    mast(at) > r + 0.5
        && mast(home.length - at) > r + 0.5
        && !c.tunnel(d)
        && !rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.)
        && [-r, 0., r].iter().all(|o| rails(c, d + o).into_iter().all(|q| js::abs(q - x) > CLEAR - 0.05 + r))
}
/// The group a little further along where a mast is in the way of one of them.
fn shifted(c: &Course, at: impl Fn(f64) -> Option<Vec<Bush>>) -> Vec<Bush> {
    // Two rows of masts, one for each direction, can close the first 6 m either way.
    let tries = [0., 1., -1., 2., -2., 3., -3., 4.5, -4.5, 6., -6., 7.5, -7.5, 9., -9.].into_iter().filter_map(at);
    tries.into_iter().find(|list| list.iter().all(|b| free(c, b))).unwrap_or_default()
}

/// Off a road on the side `way`, clear of it along the whole bush: a road that comes
/// nearer reaches it before its middle does.
fn off(road: impl Fn(f64) -> f64, d: f64, r: f64, way: f64) -> f64 {
    way * (js::max_of([-r, 0., r].map(|o| road(d + o) * way)) + CLEAR + r)
}
fn sangnoksu(c: &Course, plan: &mut Plan) {
    /// The two slabs meet the grass here.
    const LEAST: f64 = 5.4;
    /// Metres past the platform, and size.
    const LEFT: [(f64, usize); 6] = [(8., 1), (14., 0), (23., 1), (30., 0), (37., 1), (46., 0)];
    const RIGHT: [(f64, usize); 3] = [(10., 1), (22., 0), (35., 1)];
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "448" && !s.absent) else { return };
    let reach = platform_reach(c, st, -c.dir);
    let end = past(c, st, -reach);
    for (up, list) in [(true, &LEFT[..]), (false, &RIGHT[..])] {
        let at = |t: f64| past(c, st, -reach - t);
        let long = js::range(0., 90.).take_while(|t| width(pair(c, at(*t), up)) > LEAST).last().unwrap_or(0.);
        if long < 5. {
            continue;
        }
        plan.strips.push(Strip { a: js::min(end, at(long)), z: js::max(end, at(long)), up, kerb: up });
        for &(t, size) in list {
            plan.bushes.extend(shifted(c, |by| {
                let d = at(t + by);
                let [main, side] = pair(c, d, up);
                let r = SIZES[size][0];
                // Nearer to the refuge track, and behind the kerb.
                let x = off(|d| pair(c, d, up)[1], d, r, js::sign(main - side));
                // Not as far as its neighbours.
                (js::abs(by) < 3.5 && js::abs(x - main) - r > KERB + 0.2).then(|| vec![Bush { d, x, y: GRASS, size, red: false }])
            }));
        }
    }
}
/// The trains stop at the outer roads of the two islands here. The grass lies on the inner
/// side of both, with the shrubs near the ballast.
fn oido(c: &Course, plan: &mut Plan) {
    const LEAST: f64 = 5.4;
    /// Metres past the platform, and size. To Seoul, and from there.
    const UP: [(f64, usize); 5] = [(5., 1), (9., 1), (13., 0), (19., 1), (26., 0)];
    const DOWN: [(f64, usize); 3] = [(7., 1), (12., 0), (18., 1)];
    /// Between the leaves and the room of the trains.
    const SPARE: f64 = 0.35;
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "456" && !s.absent) else { return };
    let reach = platform_reach(c, st, -c.dir);
    let at = |t: f64| past(c, st, -reach - t);
    for (up, list) in [(true, &UP[..]), (false, &DOWN[..])] {
        let long = js::range(0., 90.).take_while(|t| width(pair(c, at(*t), up)) > LEAST).last().unwrap_or(0.);
        if long < 5. {
            continue;
        }
        plan.strips.push(Strip { a: js::min(at(0.), at(long)), z: js::max(at(0.), at(long)), up, kerb: false });
        for &(t, size) in list.iter().filter(|p| p.0 < long) {
            plan.bushes.extend(shifted(c, |by| {
                let d = at(t + by);
                let [main, side] = pair(c, d, up);
                let way = js::sign(side - main);
                let x = off(|d| pair(c, d, up)[0], d, SIZES[size][0], way) + way * SPARE;
                (js::abs(by) < 2.5).then(|| vec![Bush { d, x, y: GRASS, size, red: false }])
            }));
        }
    }
}
/// Beside the track to Yeongdeungpo at `near`, on the side of `other`, at the given
/// places, sizes and colours.
fn beside(c: &Course, list: &[(f64, usize, bool)], at: impl Fn(f64) -> f64, tracks: impl Fn(f64) -> Option<[f64; 3]>) -> Vec<Bush> {
    shifted(c, |by| {
        let bush = |&(t, size, red): &(f64, usize, bool)| {
            let d = at(t + by);
            let [near, other, y] = tracks(d)?;
            let road = |d: f64| tracks(d).map_or(near, |t| t[0]);
            Some(Bush { d, x: off(road, d, SIZES[size][0], js::sign(other - near)), y, size, red })
        };
        list.iter().map(bush).collect()
    })
}
fn sindorim(c: &Course, plan: &mut Plan) {
    // From the middle of the platforms towards Yeongdeungpo.
    const SEEN: [(f64, usize, bool); 3] = [(139.6, 1, true), (142.4, 1, false), (145.4, 2, true)];
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "신도림" && !s.absent) else { return };
    // The express pair in the yard of Guro, which begins north of here and is level.
    let tracks = |d| {
        let [down, up] = fast(c, d);
        Some([up, down, GRAVEL])
    };
    plan.bushes.extend(beside(c, &SEEN, |t| past(c, st, -t), tracks));
}
fn geumcheon(c: &Course, plan: &mut Plan) {
    // A train back on the shared map finds those of the course that it shares.
    if let Some(lane) = &c.track.lane {
        let mut theirs = Plan::new();
        geumcheon(&lane.course, &mut theirs);
        plan.bushes.extend(theirs.bushes.iter().filter_map(|b| Some(Bush { y: b.y, ..seen_from(c, &lane.course, b)? })));
        return;
    }
    // Towards Gwangmyeong. From here on `mapped_roads.rs` fills the whole width.
    const SEEN: [(f64, usize, bool); 2] = [(183., 2, false), (186.6, 1, false)];
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "P144") else { return };
    let tracks = |d: f64| {
        let gap = gap_at(c, d);
        // The up roads lie on the right of someone who looks towards Gwangmyeong.
        let s = c.layout_sign(d) * c.dir;
        // Line 1 leaves the shuttle's own up road here, a little further out.
        let axes: Vec<f64> = mapped_levels(c, d).into_iter().map(|[x, _]| x * s).chain([0., gap * s]).collect();
        let out = axes.iter().copied().fold(f64::NEG_INFINITY, js::max);
        let near = axes.iter().copied().filter(|x| *x > out - 2.).fold(out, js::min);
        let other = axes.iter().copied().filter(|x| *x < out - 2.).fold(f64::NEG_INFINITY, js::max);
        (axes.len() > 2 && other.is_finite()).then_some([near * s, other * s, GRAVEL])
    };
    plan.bushes.extend(beside(c, &SEEN, |t| past(c, st, t), tracks));
}
/// Line 1 runs past the same shrubs. They are those of the shuttle, on the map.
fn geumcheon_beside(c: &Course, plan: &mut Plan) {
    let Some(o) = beside_line(c, "K1G") else { return };
    let mut theirs = Plan::new();
    geumcheon(o, &mut theirs);
    let seen: Vec<Bush> = theirs.bushes.iter().filter_map(|b| seen_from(c, o, b)).collect();
    plan.bare.extend(seen.iter().filter(|b| bed_at(c, b.d, b.x).is_none()));
    plan.bushes.extend(seen);
}
/// The space between the beds of the tracks on either side of `x`.
fn between_beds(c: &Course, d: f64, x: f64) -> [f64; 2] {
    /// Under the edge of a slab, and the most that is laid where no track follows.
    const EDGE: f64 = 2.4;
    const MOST: f64 = 3.;
    let axes = rails(c, d);
    let left = axes.iter().copied().filter(|q| *q < x).fold(x - MOST - EDGE, js::max);
    let right = axes.iter().copied().filter(|q| *q > x).fold(x + MOST + EDGE, js::min);
    [left + EDGE, right - EDGE]
}
/// Gravel under the shrubs that would stand on nothing, 3 m beyond both ends of the group (est.).
fn gravel(b: &Batch, bare: &[Bush], a: f64, z: f64) {
    const BEYOND: f64 = 3.;
    let (Some(p), Some(q)) = (bare.iter().min_by(|p, q| p.d.total_cmp(&q.d)), bare.iter().max_by(|p, q| p.d.total_cmp(&q.d))) else { return };
    let (from, to) = (js::max(a, p.d - BEYOND), js::min(z, q.d + BEYOND));
    if to - from < 0.05 {
        return;
    }
    let c = &*b.course;
    // The line through the shrubs.
    let x = |d: f64| p.x + (q.x - p.x) * (d - p.d) / js::max(q.d - p.d, 0.01);
    let middle = |d: f64| between_beds(c, d, x(d)).iter().sum::<f64>() / 2.;
    let half = |d: f64| {
        let [left, right] = between_beds(c, d, x(d));
        js::max(0.01, (right - left) / 2.)
    };
    let along = Sweep { shift: Some(&middle), stretch: Some(&half), ..Sweep::default() };
    let (stone, tone) = crate::scene::ballast::shoulder_stone(&b.kit, 0x847e71);
    b.sweep_with(stone, from, to, &[P(-1., BANK), P(1., BANK)], tone, 2., 2.5, along);
}
fn plan(c: &Course) -> Plan {
    let mut out = Plan::new();
    match &*c.line.code {
        "K4" => {
            sangnoksu(c, &mut out);
            oido(c, &mut out);
        }
        "K1G" => geumcheon(c, &mut out),
        // The trains to Seodongtan run on the course of this line there.
        "K1S" => geumcheon_beside(c, &mut out),
        "K1" => sindorim(c, &mut out),
        _ => {}
    }
    // On the shared map the course of Line 1 has these for all its trains.
    if !c.line.shared && matches!(&*c.line.code, "K1S" | "K1D" | "K1G") {
        sindorim(c, &mut out);
    }
    out
}

/// Off the middle of the running track, on the ballast side of the grass.
const KERB: f64 = 2.74;
/// The shrubs between the tracks from `a` to `z`, with the grass under them where
/// nothing else fills the space.
pub(crate) fn clipped_shrubs(b: &Batch, a: f64, z: f64) {
    if !WEB_LOOK && !b.part {
        build(b, a, z);
        super::four_roads::between_roads(b, a, z);
        super::seobinggo::beside_yard(b, a, z);
    }
}
fn build(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let plan = c.memo.get(|| plan(c));
    for strip in &plan.strips {
        let (from, to) = (js::max(a, strip.a), js::min(z, strip.z));
        if to - from < 0.05 {
            continue;
        }
        let middle = |d: f64| pair(c, d, strip.up).iter().sum::<f64>() / 2.;
        let half = |d: f64| js::max(0.01, width(pair(c, d, strip.up)) / 2. - 2.38);
        let w = js::max(half(from), half(to));
        let along = Sweep { shift: Some(&middle), stretch: Some(&|d| half(d) / w), ..Sweep::default() };
        b.sweep_with(turf(b, Mat::STONE), from, to, &[P(-w, GRASS), P(w, GRASS)], 0x86a48c, 4., 3., along);
        // The film has the white strip only beside the track to Banwol.
        if strip.kerb {
            let line = |d: f64| {
                let [main, side] = pair(c, d, true);
                main + js::sign(side - main) * KERB
            };
            super::pale_kerb::lay(b, from, to, &line);
        }
    }
    gravel(b, &plan.bare, a, z);
    for (i, bush) in plan.bushes.iter().enumerate().filter(|(_, p)| p.d >= a && p.d < z) {
        let green = if b.kit.has(NEEDLES) { NEEDLES } else { MATTE };
        let made = &models()[usize::from(bush.red)][bush.size];
        let own = super::unlike::mixed(0x2c93, i as f64);
        // Clipped by hand: no two in the film are as high or as dark. Never wider than planned.
        let tall = 1. - LOWER * share(own, 83);
        made.clad_as(b, b.coord(bush.d, bush.x, bush.y), i as f64 * 1.9, if bush.red { MATTE } else { green }, tall, super::unlike::tone(own));
        if !bush.red {
            leafed(b, b.coord(bush.d, bush.x, bush.y), i as f64 * 1.9, SIZES[bush.size], tall, own);
        }
    }
}
/// The leaves over a mound, which stays as the dark inside of the shrub.
pub(super) fn leafed(b: &Batch, p: Vector3, yaw: f64, [r, h]: [f64; 2], tall: f64, seed: u32) {
    shrub(b, Shrub::Mound, p, yaw, [2. * r, h * tall * 1.03, 2. * r], 0.86 + 0.2 * share(seed, 84));
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::super::form::volume;
    use super::super::shared_ground::courses;
    use super::*;
    use crate::material::Surfaces;
    use crate::model::{Instance, Model, Shape};
    use crate::scene::way::track_section;
    use crate::seoul::city;
    use crate::seoul::network::Database;

    /// Highest surface along the track that is drawn at a place, up to `top`.
    pub(in super::super) fn ground(models: &[Model], [x, z]: [f64; 2], top: f64) -> f64 {
        let mut y = f64::NEG_INFINITY;
        for draw in models.iter().flat_map(|m| &m.draws).filter(|d| d.instances.is_empty()) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            for t in shape.indices.chunks_exact(3) {
                let [p, q, r] = [0, 1, 2].map(|i| shape.vertices[t[i] as usize].position.map(f64::from));
                let area = (q[0] - p[0]) * (r[2] - p[2]) - (r[0] - p[0]) * (q[2] - p[2]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let v = ((x - p[0]) * (r[2] - p[2]) - (r[0] - p[0]) * (z - p[2])) / area;
                let w = ((q[0] - p[0]) * (z - p[2]) - (x - p[0]) * (q[2] - p[2])) / area;
                let at = p[1] + v * (q[1] - p[1]) + w * (r[1] - p[1]);
                if v >= 0. && w >= 0. && v + w <= 1. && at < top {
                    y = y.max(at);
                }
            }
        }
        y
    }

    /// No shrub is as high and as dark as its neighbours, and both directions see the same.
    #[test]
    fn shrubs_are_not_all_alike() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let ways = [1.0_f64, -1.0_f64].map(|dir| {
            let c = courses(&data, "K4", dir).pop().unwrap();
            let mut all: Vec<[f32; 4]> = vec![];
            for bush in &plan(&c).bushes {
                let b = Batch::new(&c, &kit, "");
                build(&b, bush.d - 0.01_f64, bush.d + 0.01_f64);
                let made = &models()[usize::from(bush.red)][bush.size];
                let model = b.finish();
                let found = model.draws.iter().filter(|d| matches!(&d.shape, Shape::Standard(shape) if made.first(shape)));
                // Two of them can stand abreast, beside the two tracks.
                let [x, _, z] = b_at(&c, bush);
                let off = |i: &Instance| (f64::from(i.columns[3][0]) - x).hypot(f64::from(i.columns[3][2]) - z);
                let i = found.flat_map(|d| &d.instances).min_by(|p, q| off(p).total_cmp(&off(q))).expect("a shrub");
                all.push([i.columns[3][0], i.columns[3][2], i.columns[1][1], i.color[0]]);
            }
            all
        });
        assert!(ways[0].len() >= 9 && ways[0].len() == ways[1].len());
        for (n, p) in ways[0].iter().enumerate() {
            assert!((1.0 - LOWER as f32 - 0.001..=1.0).contains(&p[2]), "{p:?}");
            assert!(ways[0][..n].iter().all(|q| q[2] != p[2]), "{p:?}");
            let same = ways[1].iter().find(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.5);
            assert!(same.is_some_and(|q| q[2..] == p[2..]), "{p:?} {same:?}");
        }
    }
    /// The shrubs stand on ground that is drawn, clear of every train. Where both
    /// directions have one map, a train the other way finds them at the same places.
    #[test]
    fn shrubs_stand_on_the_ground_between_the_tracks() {
        for (tones, tone) in models().iter().zip([GREEN, RED]) {
            for (made, [r, h]) in tones.iter().zip(SIZES) {
                let [low, high] = made.bounds();
                assert!(volume(made) > 0. && made.triangles() < 200, "{tone:x}");
                assert!(low[1] < 0. && (high[1] - h).abs() < 1e-3 && high[0].max(high[2]).max(-low[0]).max(-low[2]) <= r + 1e-6);
            }
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong = vec![];
        // At least so many as the line runs now, and on the shared map.
        for (line, least) in [("K4", [9_usize, 9]), ("K1", [3, 3]), ("K1G", [5, 2]), ("K1S", [3, 2]), ("K1D", [3, 0])] {
            let [there, back] = [1., -1.].map(|dir| courses(&data, line, dir));
            for pair in there.iter().zip(&back) {
                let shared = pair.0.line.shared;
                let rows = [pair.0, pair.1].map(|c| {
                    let mut all = vec![];
                    for bush in &plan(c).bushes {
                        let r = SIZES[bush.size][0];
                        let near = rails(c, bush.d).into_iter().map(|x| (x - bush.x).abs() - r).fold(f64::INFINITY, f64::min);
                        let p = b_at(c, bush);
                        // The section as the world builds it, and what is laid here.
                        let mut drawn = vec![track_section(c, &kit, bush.d - 5., bush.d + 5.).model];
                        let b = Batch::new(c, &kit, "");
                        build(&b, bush.d - 5., bush.d + 5.);
                        drawn.push(b.finish());
                        let [_, y, _] = p;
                        let air = y - ground(&drawn, [p[0], p[2]], y + 0.3);
                        println!("{line} {} shared {shared} {bush:?}: {near:.2} m from a track, {air:.2} m of air", c.dir);
                        if near < 2.35 || !(-0.15..0.08).contains(&air) {
                            wrong.push(format!("{line} {} shared {shared} {bush:?}: {near:.2} {air:.2}", c.dir));
                        }
                        all.push([p[0], p[2]]);
                    }
                    all
                });
                if rows[0].len() < least[usize::from(shared)] || rows[0].len() != rows[1].len() {
                    wrong.push(format!("{line} shared {shared}: {} and {} shrubs", rows[0].len(), rows[1].len()));
                }
                for p in &rows[0] {
                    let far = rows[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
                    println!("{line} shared {shared} {p:.1?}: {far:.2} m from the one of the other direction");
                    // Without the shared map the rails themselves differ between the directions.
                    if shared && far >= 1.5 {
                        wrong.push(format!("{line} {p:.1?}: {far:.2} m from the one of the other direction"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// Beside both outer tracks at Oido, between them, for the trains of both directions.
    #[test]
    fn shrubs_line_both_tracks_at_oido() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for c in [1.0_f64, -1.0_f64].into_iter().flat_map(|dir| courses(&data, "K4", dir)) {
            let at: f64 = c.stations.iter().find(|s| s.stop.code == "456").unwrap().d;
            let plan = plan(&c);
            let near: Vec<&Bush> = plan.bushes.iter().filter(|b| (b.d - at).abs() < 250.0_f64).collect();
            let half = |b: &&&Bush| b.x > gap_at(&c, b.d) / 2.0_f64;
            let sides: [usize; 2] = [near.iter().filter(half).count(), near.iter().filter(|b| !half(b)).count()];
            println!("{} shared {}: {sides:?}", c.dir, c.line.shared);
            if sides[0] < 2_usize || sides[1] < 2_usize {
                wrong.push(format!("{} shared {}: {sides:?} shrubs", c.dir, c.line.shared));
            }
            for b in near {
                if (b.d - at) * c.dir > 0.0_f64 || b.x < 0.0_f64 || b.x > gap_at(&c, b.d) {
                    wrong.push(format!("{} shared {}: {b:?}", c.dir, c.line.shared));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    fn b_at(c: &Arc<Course>, bush: &Bush) -> [f64; 3] {
        let p = Batch::new(c, &Surfaces::open(), "").coord(bush.d, bush.x, bush.y);
        [p.x, p.y, p.z]
    }
}
