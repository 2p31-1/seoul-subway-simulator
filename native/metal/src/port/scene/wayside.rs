//! Port of `src/scene/wayside.ts`.
use super::rail_signals::{self, plan_head};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use super::geometry::{Batch, HALF, PI};
use super::arex_west::susaek_rails;
use super::guro_yard::guro_layout;
use super::gyeongin_station::gaebong_at;
use super::gyeongwon_yard::gyeongwon_extra;
use super::han::{han_layout, han_siding, on_han};
use super::incheon_terminal::incheon_spur;
use super::nine_loop::loop_roads;
use super::stations::neighbour::neighbour_roads;
use super::stations::yeoju_yard::yeoju_roads;
use super::signal_traffic::{aspect_on, gyeongin_road, Aspect, Road, SignalState};
use super::turnout::{platform_reach, rail_centre};
use super::red_footbridge::red_footbridge;
use super::way::{gap_at, is_tube, side_roads, siding_at};
use super::wayside_boards::{identifier, lens, marker};
use super::wayside_plan::{Beacon, BeaconKind, Control, MarkerKind, Signal, SignalRole, WaysidePlan, WaysideSite};
use super::yard_joins::{join_axes, joins_beside};
use super::yeongdeungpo::{yeongdeungpo_layout, yeongdeungpo_sidings};
use super::yongsan_north_yard::yongsan_north_axes;
use crate::seoul::map::l1::open_roads;
use crate::course::Course;
use crate::geom::{color, rgb, CircleGeometry, Color, CylinderGeometry, Geometry};
use crate::js;
use crate::material::Mat;
use crate::model::{Instance, Model, Shape};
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
// KORAIL cab views vVKWyFbRGKY 20:51, ljT6kYDY1Q4 15:01.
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
    if let Some(han) = han_layout(c, d) {
        return han.positions.iter().copied().chain(han_siding(c, d)).collect();
    }
    if let Some(north) = yongsan_north_axes(c, d) {
        return north;
    }
    let st = c.nearest(d);
    if st.stop.code == "139" && c.line.code.starts_with("K1") && (d - st.d).abs() < 475. {
        return yeongdeungpo_layout(c, st, d).into_iter().chain(yeongdeungpo_sidings(c, st, d)).collect();
    }
    if let Some(guro) = guro_layout(c, d) {
        return guro.positions.to_vec();
    }
    if let Some(fork) = gaebong_at(c, d) {
        let roads = (0..4).map(|i| fork.road(c, i, d));
        return std::iter::once(0.).chain(roads).chain((0..2).map(|i| fork.link(c, i, d))).collect();
    }
    let mut out = vec![0., gap_at(c, d)];
    out.extend(side_roads(c, d));
    out.extend(open_roads(c, d).into_iter().flatten().map(|[x, _]| x));
    out.extend(gyeongwon_extra(c, d));
    out.extend(susaek_rails(c, d));
    out.extend(incheon_spur(c, d));
    out.extend(yeoju_roads(c, d));
    if joins {
        out.extend(join_axes(c, d));
    }
    out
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
    (d, ((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d))
}
pub fn post_position(c: &Course, d: f64, reverse: bool, margin: f64, height: f64, adjacent: bool) -> Option<f64> {
    let mut axis = running_axis(c, d, reverse)?;
    let s = if reverse { 1. } else { -1. };
    let extra = siding_at(c, d);
    if adjacent {
        axis -= s * extra;
    }
    let mut rails = road_axes(c, d, true);
    // The third road of Sinnonhyeon and VHS Medical Center and its stub,
    // between the points and the platforms.
    let loops = loop_roads(c, d);
    rails.extend(&loops);
    // The roads of other lines on the shared map.
    if c.line.shared {
        rails.extend(neighbour_roads(c, d - 0.1, d + 0.1).iter().map(|r| r.axis(c, d)));
        rails.extend(joins_beside(c, d));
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
    let edge = if val {
        1.77
    } else if c.tunnel(d) {
        2.36
    } else {
        2.26
    };
    for f in [s, -s] {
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
            return Some(axis + f * js::min(max, js::max(2.168, min)));
        }
        // Near its points the third road leaves no room beside this one. The
        // wall steps out with it, so the post stands as far beyond it and its stub.
        let beyond = loops.iter().map(|x| (x - axis) * f).filter(|x| *x > 0.04).fold(0., js::max);
        if beyond > 0. && min <= edge {
            return Some(axis + f * (beyond + js::max(2.168, min)));
        }
    }
    None
}
// SR 도시철도 시스템 일반, §6 (p. 6-17). Model urban ATS as four
// aspects, with YG outdoors and YY in tunnels. Mainline heads use five.
fn lens_count(h: &Signal, tunnel: bool) -> usize {
    let urban = matches!(h.control, Control::Mixed | Control::MetroAts);
    if h.role == SignalRole::Route {
        2
    } else if urban && !tunnel {
        3
    } else {
        4
    }
}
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
    if h.role != SignalRole::Circuit {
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
    cluster.heads.push(Lamp {
        signal: *h,
        index: cluster.count,
        count,
        aspect: None,
        road,
        adjacent,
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
        b.box_(Mat::STEEL, bx + dir * 0.15, pole_x, base + 0.395, 0.259, 0.596, 0.021, 0xbfc2bc);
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
        b.box_(Mat::RUBBER, d + dir * 0.28, pole_x, base + 0.095, 0.081, 0.093, 0.544, 0x303539);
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
        }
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
            let aspect = aspect_on(&lamp.signal, sim, lamp.adjacent, lamp.road);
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
                set(i, stop, RED);
                set(i + 1, !stop, WHITE);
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
/// Fills the batch and returns its lamps, if it has any.
pub fn wayside(b: &Batch, a: f64, z: f64) -> Option<Lamps> {
    let c = &b.course;
    if !c.line.code.starts_with('K') || c.line.code == "Kp" {
        return None;
    }
    red_footbridge(b, a, z, gap_at(c, (a + z) / 2.) / 2.);
    let mut cluster = Lamps::default();
    // Every head of the section is in the same two draws of each material.
    let stages = rail_signals::models::Stages::new(b, a, z);
    for site in WaysidePlan::of(c).sites_in(a, z) {
        let d = match site {
            WaysideSite::Beacon(beacon) => {
                receiver(b, beacon);
                continue;
            }
            WaysideSite::Signal(h) => h.d,
            WaysideSite::Marker(m) => m.post.unwrap_or(m.d),
        };
        let st = c.nearest(d);
        if (st.d - d).abs() < platform_reach(c, st, d - st.d) + 1.2 {
            continue;
        }
        match site {
            WaysideSite::Signal(h) if plan_head::applies(c, h) => {
                let first = plan_head::place(c, h, false);
                // The two central tracks of the four-track part have heads of their own.
                let paired = gyeongin_road(c, d, false).is_some() && siding_at(c, d).abs() >= 4.14 && gyeongin_road(c, d, true).is_some();
                let second = plan_head::place(c, h, true).filter(|o| paired && first.is_none_or(|p| (o.x - p.x).abs() > 0.6));
                for (at, adjacent) in [(first, false), (second, true)] {
                    let Some(at) = at else { continue };
                    let road = gyeongin_road(c, d, adjacent);
                    let count = if road.is_some() { 3 } else { lens_count(h, false) };
                    let dir = if h.reverse { -1. } else { 1. };
                    // What hangs lowest on the same post.
                    let under = rail_signals::places::sites(c, d - 0.01, d + 0.01)
                        .into_iter()
                        // Those of the other roads show nothing, and have posts of their own.
                        .filter(|s| !adjacent && s.mount == rail_signals::Mount::Shared && s.dir == dir && s.control != rail_signals::Watch::Rest)
                        .min_by(|a, b| a.low.total_cmp(&b.low))
                        .map(|s| (s.kind, s.low));
                    cluster.heads.push(Lamp { signal: *h, index: cluster.count, count, aspect: None, road, adjacent });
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
                    housing(b, h, x, &mut cluster, road, false);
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
    use crate::oracle::{check, course, model, Value};
    use crate::scene::signal_traffic::Estimates;

    #[test]
    fn chunks_and_lamps_equal_the_web() {
        let kit = Surfaces::open();
        check("scene/wayside", |_, input| {
            let c = course(input);
            let chunk = |row: &Value| {
                let b = Batch::new(&c, &kit, "");
                let lamps = wayside(&b, row["a"].num(), row["z"].num());
                let built = b.finish();
                let mut colours = vec![];
                if let Some(mut lamps) = lamps {
                    lamps.attach(&built);
                    let estimates = Estimates::default();
                    for position in row["positions"].nums() {
                        let last = input["last"].num() as usize;
                        lamps.update(&SignalState {
                            course: &c,
                            service: None,
                            service_time: 0.,
                            position,
                            last,
                            current: 0,
                            stopped: false,
                            closed: false,
                            departure_time: None,
                            estimates: &estimates,
                            signals: None,
                        });
                        colours.push(Value::F32(lamps.instances.iter().flat_map(|i| i.color).collect()));
                    }
                }
                Value::object([("group", model(&built, &kit)), ("colours", Value::List(colours))])
            };
            let chunks = input["chunks"].list().iter().map(chunk).collect();
            let mut posts: Vec<Value> = vec![];
            let mut d = 0.;
            while d < c.length {
                for (reverse, adjacent) in [(false, false), (false, true), (true, false), (true, true)] {
                    posts.push(post_position(&c, d, reverse, 0.231, 2.74, adjacent).into());
                }
                d += c.length / 150.;
            }
            Value::object([("chunks", Value::List(chunks)), ("posts", Value::List(posts))])
        });
    }

    /// A booked train runs, and every lamp of the line changes when and as it
    /// does on the web. Only the instances `update` names are written.
    #[test]
    fn lamps_follow_a_run() {
        use crate::scene::world::state::signals;
        use crate::seoul::service::{Call, SignalTrain};
        use crate::simulation::{Mode, Phase, Simulation, tests::journey};
        let kit = Surfaces::open();
        check("scene/signal_run", |_, input| {
            let calls = |v: &Value| -> Vec<Call> {
                v.list().iter().map(Value::nums).map(|c| Call::new(c[0], c[1], c[2])).collect()
            };
            let (c, plan) = journey(input);
            let mut plan = (*plan).clone();
            let mut service = (**plan.service.as_ref().unwrap()).clone();
            service.opposing = input["opposing"].list().iter().map(calls).collect();
            service.signal_trains = input["signal"].some().map(|l| {
                let train = |t: &Value| SignalTrain {
                    number: String::new(),
                    calls: calls(&t["calls"]),
                    reverse: t["reverse"].bool(),
                    express: t["express"].bool(),
                };
                l.list().iter().map(train).collect()
            });
            plan.service = Some(service.into());
            let mut sim = Simulation::new(c.clone(), plan.into(), Mode::Ride).unwrap();
            let b = Batch::new(&c, &kit, "");
            let mut lamps = wayside(&b, -180., c.length + 180.).unwrap();
            lamps.attach(&b.finish());
            let mut written = lamps.instances.clone();
            let mut shown = vec![[-1f32; 3]; written.len()];
            let (estimates, mut changes) = (Estimates::default(), vec![]);
            for tick in 0..4800 {
                if sim.phase == Phase::End {
                    break;
                }
                if let Some(range) = lamps.update(&signals(&sim, &estimates)) {
                    written[range.clone()].copy_from_slice(&lamps.instances[range]);
                }
                for (i, lens) in written.iter().enumerate() {
                    if shown[i] != lens.color {
                        shown[i] = lens.color;
                        changes.extend([tick as f32, i as f32]);
                        changes.extend(lens.color);
                    }
                }
                sim.step(0.25);
            }
            Value::object([("changes", Value::F32(changes)), ("position", sim.position.into())])
        });
    }

    /// Milliseconds this thread has run, which other work on the machine
    /// disturbs less than the clock on the wall.
    fn cpu() -> f64 {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        const THREAD_CPUTIME: u32 = 16;
        unsafe { clock_gettime_nsec_np(THREAD_CPUTIME) as f64 / 1e6 }
    }

    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_chunk() {
        let web = crate::oracle::web("scene/wayside");
        let kit = Surfaces::open();
        for route in ["K1+", "K2+", "K9+"] {
            let c = course(&web[route]["input"]);
            let start = cpu();
            let plan = WaysidePlan::of(&c);
            println!("{route}: plan {:.2} ms for {} sites", cpu() - start, plan.sites.len());
            // Round 0 also paints the faces, round 2 does so on a new thread.
            for round in 0..3 {
                let kit = if round == 2 { Surfaces::open() } else { kit.clone() };
                let run = || {
                    let (mut times, mut walls) = (vec![], vec![]);
                    let mut a = 0.;
                    while a < c.length {
                        let (start, clock) = (cpu(), std::time::Instant::now());
                        let b = Batch::new(&c, &kit, "");
                        let lamps = wayside(&b, a, a + 60.);
                        let model = b.finish();
                        if let Some(mut l) = lamps {
                            l.attach(&model);
                        }
                        times.push((cpu() - start, a));
                        walls.push((clock.elapsed().as_secs_f64() * 1e3, a));
                        a += 60.;
                    }
                    [times, walls]
                };
                let both = if round == 2 { std::thread::scope(|s| s.spawn(run).join().unwrap()) } else { run() };
                for (kind, mut times) in ["cpu", "wall"].into_iter().zip(both) {
                    times.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize].0;
                    let worst: Vec<_> = times.iter().rev().take(4).map(|t| format!("{:.2} at {}", t.0, t.1)).collect();
                    println!(
                        "{route} round {round} {kind}: median {:.3} p95 {:.3} ms, worst {}",
                        at(0.5),
                        at(0.95),
                        worst.join(", ")
                    );
                }
            }
        }
    }
}
