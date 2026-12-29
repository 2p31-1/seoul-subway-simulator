//! src/scene/oryu-yard.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{KeyMap, Mat, WEB_LOOK};
use crate::scene::ballast::{ballast, beside};
use crate::model::Range;
use crate::scene::catenary::{support, supports_on};
use crate::scene::geometry::{Batch, Sweep, P, P3};
use crate::scene::gyeongin_station::gaebong_at;
use crate::scene::props::{Lod, yard_kr};
use crate::scene::rail_signals::places::rails;
use crate::scene::turnout::{junction, platform_reach, rail_centre};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use std::cell::RefCell;

fn oryu(c: &Course) -> Option<&Platform> {
    c.stations.iter().find(|s| &*s.stop.code == "144" && &*s.stop.name == "오류동")
}

const FROM: f64 = -560.;
const TO: f64 = 366.;
/// 온수 쪽에서 상행 완행 선로를 떠나 구내로 드는 분기기.
const LEAD: f64 = 258.;
/// 오류동에 드는 상행 완행이 만나는 그 첨단.
pub fn oryu_entry(c: &Course) -> Option<f64> {
    oryu(c).map(|st| st.d + c.dir * LEAD)
}
pub fn oryu_limits(c: &Course) -> Vec<f64> {
    let Some(st) = oryu(c) else { return vec![] };
    vec![st.d + c.dir * FROM, st.d + c.dir * TO]
}

pub fn oryu_section(c: &Course, d: f64) -> bool {
    let Some(st) = oryu(c) else { return false };
    let u = (d - st.d) * c.dir;
    u >= FROM && u <= TO
}

// Exclude the low-detail OSM fragments only inside the hand-connected
// yard. Use the same survey origin as the sections below.
pub fn oryu_mapped_yard(c: &Course, x: f64, z: f64) -> bool {
    let dx = x + 11792.;
    let dz = z - 7951.;
    let u = -0.963 * dx + 0.269 * dz;
    let v = -0.269 * dx - 0.963 * dz;
    u >= FROM && u <= TO && v >= -38. && v <= 47. && oryu(c).is_some()
}

/// The centre line of a road.
#[derive(Clone, Copy)]
enum Axis {
    /// The outermost running roads.
    North,
    South,
    /// Index in `Plan::roads`.
    Yard(usize),
}
/// A fixed offset, or a joint with another road.
enum Place {
    At(f64),
    On(Axis),
}
use Axis::{North, South, Yard};
use Place::{At, On};
struct Road {
    start: f64,
    end: f64,
    /// Metres from the station and the offset there.
    nodes: Vec<[f64; 2]>,
    stop: bool,
    ties: bool,
}
struct Switch {
    toe: f64,
    heel: f64,
    main: Axis,
    branch: Axis,
}
struct Plan {
    /// Distance of the station.
    origin: f64,
    roads: Vec<Road>,
    points: Vec<Switch>,
    fan: Axis,
    equipment: Axis,
}
/// The running roads at one distance.
#[derive(Clone, Copy)]
struct Section {
    live: [f64; 4],
    centre: f64,
}
/// Every road of the yard asks for the same few distances of a chunk, and
/// the running roads take long to find. Keeps each section found.
struct Sections<'a> {
    course: &'a Course,
    found: RefCell<KeyMap<u64, Section>>,
}
impl<'a> Sections<'a> {
    fn new(course: &'a Course) -> Self {
        Self { course, found: RefCell::default() }
    }
    fn at(&self, d: f64) -> Section {
        *self.found.borrow_mut().entry(d.to_bits()).or_insert_with(|| section(self.course, d))
    }
}
impl Plan {
    fn axis(&self, sections: &Sections, axis: Axis, q: f64) -> f64 {
        let c = sections.course;
        let Section { live, centre } = sections.at(q);
        match axis {
            North => {
                if c.dir > 0. {
                    js::max_of(live)
                } else {
                    js::min_of(live)
                }
            }
            South => 2. * centre - self.axis(sections, North, q),
            Yard(i) => {
                let v = (q - self.origin) * c.dir;
                let nodes = &self.roads[i].nodes;
                let mut k = 1;
                while k < nodes.len() - 1 && nodes[k][0] < v {
                    k += 1;
                }
                let ([a, x], [z, y]) = (nodes[k - 1], nodes[k]);
                let t = js::min(1., js::max(0., (v - a) / (z - a)));
                centre + c.dir * (x + (y - x) * t)
            }
        }
    }
    fn add(&mut self, sections: &Sections, path: &[(f64, Place)], stop: bool, ties: bool) -> Axis {
        let (c, origin) = (sections.course, self.origin);
        let d = |u: f64| origin + u * c.dir;
        let nodes = path
            .iter()
            .map(|(v, x)| match x {
                At(x) => [*v, *x],
                On(x) => [*v, c.dir * (self.axis(sections, *x, d(*v)) - sections.at(d(*v)).centre)],
            })
            .collect();
        let axis = Yard(self.roads.len());
        let (first, last) = (&path[0], &path[path.len() - 1]);
        let (start, end) = (d(first.0), d(last.0));
        self.roads.push(Road { start: js::min(start, end), end: js::max(start, end), nodes, stop, ties });
        for (sign, (v, parent)) in [(1., first), (-1., last)] {
            let On(parent) = *parent else { continue };
            // Stop searching at this turnout, before the next ladder crossing.
            let mut r = 5.;
            while r <= 56. && r <= js::abs(end - start) {
                let heel = d(v + sign * r);
                if js::abs(self.axis(sections, axis, heel) - self.axis(sections, parent, heel)) >= 1.8 {
                    self.points.push(Switch { toe: d(*v), heel, main: parent, branch: axis });
                    break;
                }
                r += 1.;
            }
        }
        axis
    }
    /// Staging strip in the wide gap before the north ladder forks.
    fn staging(&self, sections: &Sections, q: f64) -> f64 {
        (self.axis(sections, self.fan, q) + self.axis(sections, self.equipment, q)) * 0.5
    }
}

fn section(c: &Course, d: f64) -> Section {
    // The Guro local changes roads on the Gaebong crossover. Keep the
    // yard tied to the outer pair while the player's frame moves across it.
    if let Some(plan) = gaebong_at(c, d) {
        return Section { live: std::array::from_fn(|i| plan.road(c, i, d)), centre: (plan.right(c, d) + plan.left(d)) * 0.5 };
    }
    let gap = gap_at(c, d);
    let sid = siding_at(c, d);
    Section { live: [0., gap, sid, gap - sid], centre: gap * 0.5 }
}

// OSM metre sections about (-11792,7951), positive towards Onsu and
// northwards across the tracks. Ends that share a node follow the
// *rendered* parent road, including when a train is on the express pair.
// Cross-check: https://www.ii.re.kr/storage/report/BB0000007691.pdf#page=56
// and the survey and photograph in figs 3.18–19:
// https://www.codil.or.kr/filebank/original/RK/OTKCRK185143/OTKCRK185143.pdf#page=57
// Short curves and spacings are adjusted for the simulated island widths.
fn layout(c: &Course, st: &Platform) -> Plan {
    let mut plan = Plan { origin: st.d, roads: vec![], points: vec![], fan: North, equipment: North };
    let sections = Sections::new(c);
    let mut add = |path: &[(f64, Place)], stop: bool, ties: bool| plan.add(&sections, path, stop, ties);
    // North arrival roads. Ways 311725634/704/682, 311725638, 311725635
    // and 311725684 share a ladder at the Gaebong end.
    let lead = add(
        &[
            (-560., At(14.8)),
            (-518., At(10.9)),
            (-495., At(10.3)),
            (-434., At(10.2)),
            (-326., At(10.7)),
            (-266., At(18.8)),
            (73., At(19.1)),
            (185., At(18.6)),
            (216., At(17.3)),
            (LEAD, On(North)),
        ],
        false,
        true,
    );
    let fan = add(
        &[
            (-495., On(lead)),
            (-434., At(16.)),
            (-393., At(21.4)),
            (-354., At(26.1)),
            (-305., At(31.8)),
            (62., At(33.1)),
            (113., At(28.4)),
            (181., At(28.1)),
            (236., At(34.)),
            (257., At(34.8)),
            (275., At(33.1)),
        ],
        true,
        true,
    );
    let second = add(
        &[
            (-393., On(fan)),
            (-305., At(23.1)),
            (91., At(23.8)),
            (151., At(24.)),
            (184., At(23.6)),
            (269., At(21.1)),
            (348., At(16.2)),
        ],
        true,
        true,
    );
    add(&[(-354., On(fan)), (-305., At(27.4)), (59., At(28.3)), (91., On(second))], false, true);
    // Equipment sidings and stub roads 311725685/690/691/636.
    add(&[(62., On(fan)), (94., At(32.6)), (135., At(33.)), (218., At(36.6))], true, true);
    let storage = add(&[(181., On(fan)), (230., At(28.)), (269., At(26.4)), (348., At(20.))], true, true);
    let equipment =
        add(&[(-542., On(lead)), (-512., At(18.7)), (-383., At(30.8)), (-335., At(35.3)), (-183., At(36.5))], true, true);
    add(&[(-560., At(30.8)), (-528., At(34.1)), (-475., At(39.6)), (-421., At(40.5))], true, true);
    // 311725649, 315014317, 311725662/682/651. Both ends are connections.
    add(&[(-518., On(lead)), (-481., On(North))], false, false);
    add(&[(-366., On(North)), (-326., On(lead))], false, false);
    add(&[(73., On(lead)), (123., On(second))], false, false);
    add(&[(151., On(second)), (216., On(lead))], false, false);
    add(&[(184., On(second)), (230., On(storage))], false, false);
    // South freight and equipment roads 152975065, 311725707 and
    // 311725694. The west tail meets the Gyeonggi Chemical lead (311725672).
    let freight = add(
        &[
            (-560., At(-14.1)),
            (-458., At(-13.8)),
            (-286., At(-13.4)),
            (-259., At(-14.2)),
            (-217., At(-19.3)),
            (-122., At(-20.)),
            (185., At(-19.5)),
            (238., At(-19.7)),
            (273., At(-18.9)),
            (305., At(-16.)),
            (366., At(-11.6)),
        ],
        false,
        true,
    );
    let loop_ = add(
        &[
            (-217., On(freight)),
            (-195., At(-22.2)),
            (-171., At(-26.1)),
            (-123., At(-29.)),
            (185., At(-29.5)),
            (223., At(-28.7)),
            (278., At(-20.6)),
            (305., On(freight)),
        ],
        false,
        true,
    );
    add(
        &[(-195., On(loop_)), (-171., At(-23.9)), (-122., At(-24.5)), (185., At(-24.3)), (236., At(-24.1)), (278., On(loop_))],
        false,
        true,
    );
    add(&[(-308., On(South)), (-259., On(freight))], false, false);
    add(&[(185., On(freight)), (252., On(South))], false, false);
    add(&[(316., On(South)), (365., On(freight))], false, false);
    Plan { fan, equipment, ..plan }
}

/// The yard's own roads at d, as far as the blades of their points.
pub fn oryu_axes(c: &Course, d: f64) -> Vec<f64> {
    let Some(st) = oryu(c).filter(|_| oryu_section(c, d)) else { return vec![] };
    let plan = c.memo.get(|| layout(c, st));
    let sections = &Sections::new(c);
    let here = |(_, r): &(usize, &Road)| r.start <= d && d <= r.end;
    plan.roads.iter().enumerate().filter(here).map(|(i, _)| plan.axis(sections, Yard(i), d)).collect()
}

/// The mast with a ring of lamps. Photos 47267 and 47308 look towards Onsu from
/// the station over the tracks and both have it on the left, beyond all three
/// freight roads. Its foot is hidden in both, so the place is an estimate: 105 to
/// 150 m from the station and 30 to 40 m from the middle of the running roads.
const MAST: f64 = 125.;
/// Offset from that middle, as in `layout`. The outermost freight road is at 29.5 m.
const ASIDE: f64 = -34.5;
/// From its middle to the edge of the stones, which reach out to it.
const APRON: f64 = 1.3;
/// From its middle to any track centre. A signal reaches 2.6 m from its road.
const ROOM: f64 = 3.6;
/// Distance and offset of the mast.
fn mast_place(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    let sections = &Sections::new(c);
    [0., 3., -3., 6., -6., 9., -9., 12., -12.].into_iter().find_map(|o| {
        let d = st.d + c.dir * (MAST + o);
        let x = sections.at(d).centre + c.dir * ASIDE;
        // The beam of a portal would run through the pole. The trains back find the portals on
        // the course that draws them, not on a grid of their own.
        let portal = [d - 1., d, d + 1.].into_iter().any(|q| super::rail_signals::places::mast(c, q));
        let near = |d: f64| rails(c, d).into_iter().any(|axis| js::abs(axis - x) < ROOM);
        let free = !portal && js::abs(d - st.d) > platform_reach(c, st, d - st.d) + 6. && ![d - 1., d, d + 1.].into_iter().any(near);
        free.then_some([d, x])
    })
}
/// The same for the chunks whose stones it widens.
fn mast_near(c: &Course, a: f64, z: f64, st: &Platform) -> Option<[f64; 2]> {
    #[cfg(test)]
    if super::props::BARE.get() {
        return None;
    }
    let from = st.d + c.dir * MAST;
    if from < a - 40. || from > z + 40. { None } else { mast_place(c, st) }
}
/// The full model nearby and the plain one beyond, as in `placing/yard.rs`.
fn mast(b: &Batch, [d, x]: [f64; 2]) {
    // On the stones of the common formation.
    let center = b.coord(d, x, -0.5);
    for (lod, near, far) in [(Lod::Near, 0., 40.), (Lod::Mid, 40., 1500.)] {
        let part = Batch::new(&b.course, &b.kit, "Yard equipment");
        yard_kr::put(&part, yard_kr::Yard::RingMast, lod, center, b.frame(d).yaw);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}
pub fn oryu_yard(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(st) = oryu(c) else { return };
    let left = st.d + FROM * c.dir;
    let right = st.d + TO * c.dir;
    let a = js::max(a, js::min(left, right));
    let z = js::min(z, js::max(left, right));
    if a >= z {
        return;
    }
    let plan = c.memo.get(|| layout(c, st));
    let Plan { roads, points, .. } = &*plan;
    let sections = &Sections::new(c);
    let staging = |d: f64| plan.staging(sections, d);
    let stone = ballast(&b.kit);
    let lit = mast_near(c, a, z, st);
    let g = rail_centre(c.line.train.gauge);
    let shoulder = |d: f64, sign: f64| {
        let live = sections.at(d).live;
        let mut outer = js::max_of(live.map(|x| x * sign));
        // Leave a short apron behind the buffer stop, then taper the bank
        // back to its neighbour instead of dropping its full width in one step.
        for (i, r) in roads.iter().enumerate() {
            let q = js::max(r.start, js::min(r.end, d));
            let past = (d - q) * c.dir;
            if q == d || r.stop && past > 0. && past < 35. {
                outer = js::max(outer, plan.axis(sections, Yard(i), q) * sign - js::max(0., past - 2.) * 0.8);
            }
        }
        // The level ground goes on to the foot of the mast.
        if let Some([at, x]) = lit
            && x * sign > 0.
        {
            outer = js::max(outer, x * sign + APRON - 3.2 - js::max(0., js::abs(d - at) - 3.) * 0.25);
        }
        outer + 3.2
    };
    // One formation under both ladders. Outside tracks have a weathered
    // shoulder, and a thin ballast layer avoids steps through the turnouts.
    let width = |d: f64| shoulder(d, -1.) + shoulder(d, 1.);
    let span = width((a + z) / 2.);
    b.sweep_with(
        stone,
        a,
        z,
        &[P(-3., -12.), P(0., -0.5), P(span, -0.5), P(span + 3., -12.)],
        0xa69d8b,
        1.7,
        2.,
        Sweep { shift: Some(&|d| -shoulder(d, -1.)), stretch: Some(&|d| width(d) / span), ..Default::default() },
    );
    // Short freight containers on concrete pads. Own each by its centre
    // so streaming boundaries never split a box or repeat its fittings.
    for (u, color) in [(-466., 0x904d39), (-459., 0x416368), (-445., 0x526c86), (-438., 0xb4a991), (-431., 0x904d39)] {
        let d = st.d + u * c.dir;
        if d < a || d >= z {
            continue;
        }
        let x = staging(d);
        let yaw = -js::atan((staging(d + 3.) - staging(d - 3.)) / 6.);
        b.box_r(Mat::BASE, d, x, -0.44, 3.1, 0.18, 6.65, 0x88847b, yaw, 0., 0.);
        b.box_r(Mat::PAINT, d, x, 0.94, 2.44, 2.58, 6.06, color, yaw, 0., 0.);
        b.box_r(Mat::STEEL, d, x, 2.25, 2.48, 0.08, 6.1, 0xb5b2a6, yaw, 0., 0.);
        for offset in [-2.96, -1.48, 0., 1.48, 2.96] {
            b.box_r(Mat::STEEL, d + offset * js::cos(yaw), x - offset * js::sin(yaw), 0.94, 2.51, 2.56, 0.1, color, yaw, 0., 0.);
        }
    }
    for (index, &Road { start, end, stop, ties, .. }) in roads.iter().enumerate() {
        let axis = |d: f64| plan.axis(sections, Yard(index), d);
        let lo = js::max(a, start);
        let hi = js::min(z, end);
        if lo >= hi {
            continue;
        }
        let pitch = if WEB_LOOK { 0.69 } else { 0.625 };
        let bed = if ties { -0.28 } else { -0.294 };
        if !WEB_LOOK {
            beside::along(b, lo, hi, &axis, &|_| 0., -0.5, 0xb9b2a4);
        } else {
        b.sweep_with(
            stone,
            lo,
            hi,
            &[P3(-1.94, -0.5, 0.57), P(-1.29, bed), P(1.29, bed), P3(1.94, -0.5, 0.57)],
            0xb4a692,
            1.6,
            2.,
            Sweep { shift: Some(&axis), ..Default::default() },
        );
        }
        for s in [-1., 1.] {
            let q = g * s;
            b.sweep_with(
                Mat::RAIL_WEB,
                lo,
                hi,
                &[
                    P(q - 0.071, -0.156),
                    P(q - 0.014, -0.117),
                    P(q - 0.014, -0.041),
                    P(q - 0.034, -0.03),
                    P(q + 0.034, -0.03),
                    P(q + 0.014, -0.041),
                    P(q + 0.014, -0.117),
                    P(q + 0.071, -0.156),
                ],
                0x724c36,
                1.,
                1.7,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                lo,
                hi,
                &[P(q - 0.034, -0.031), P(q - 0.033, 0.), P(q + 0.033, 0.), P(q + 0.034, -0.031)],
                0xd7c9b5,
                1.,
                1.7,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for j in js::upto(js::ceil(lo / pitch), f64::INFINITY, 1.).take_while(|&j| j * pitch < hi) {
            let d = j * pitch;
            let x = axis(d);
            // At a turnout the parent track already has a tie. Extend its
            // exposed end under the diverging rail until two full ties fit.
            let mut delta = f64::INFINITY;
            for p in sections.at(d).live {
                if js::abs(x - p) < js::abs(delta) {
                    delta = x - p;
                }
            }
            for (k, r) in roads[..index].iter().enumerate() {
                if r.start > d || r.end < d {
                    continue;
                }
                let diff = x - plan.axis(sections, Yard(k), d);
                if js::abs(diff) < js::abs(delta) {
                    delta = diff;
                }
            }
            if js::abs(delta) < 2.41 {
                if js::abs(delta) > 0.18 {
                    b.box_(
                        Mat::SLEEPER,
                        d,
                        x + js::sign(delta) * 1.205 - delta * 0.5,
                        -0.247,
                        js::abs(delta),
                        0.18,
                        0.26,
                        0x8c857a,
                    );
                }
                continue;
            }
            let yaw = -js::atan((axis(d + 0.3) - axis(d - 0.3)) / 0.6);
            b.box_r(Mat::SLEEPER, d, x, -0.247, 2.47, 0.18, 0.26, 0x8c857a, yaw, 0., 0.);
        }
        let tip = if c.dir == 1. { end } else { start };
        if stop && a <= tip && tip < z {
            let x = axis(tip);
            for side in [-1., 1.] {
                b.box_(Mat::STEEL, tip, x + side * g, 0.4, 0.16, 0.94, 0.18, 0x634939);
                b.box_r(Mat::STEEL, tip - c.dir * 0.54, x + side * g, 0.36, 0.145, 0.14, 1.32, 0x77523e, 0., c.dir * 0.57, 0.);
            }
            b.box_(Mat::BASE, tip, x, 0.81, 2.33, 0.24, 0.24, 0x45433f);
            for k in [-2., 0., 2.] {
                b.box_(Mat::PAINT, tip, x + 0.45 * k, 0.81, 0.4, 0.247, 0.253, 0xeaad36);
            }
        }
    }
    for p in points {
        if p.toe >= a && p.toe < z {
            junction(b, p.toe, p.heel, &|d| plan.axis(sections, p.main, d), &|d| plan.axis(sections, p.branch, d));
        }
    }
    supports_on(&b.course, a, z, |d, _| {
        if js::abs(d - st.d) <= st.half {
            return;
        }
        let mut live = sections.at(d).live;
        // 개봉 건넘선은 자체 순서로 네 선로를 준다. 그 밖에서는 급행 두 선로가
        // 완행에서 서로 다른 거리로 벌어진다. 상행을 하행의 거울상으로 두면
        // 온수 쪽에서 급행 사이가 넓어 보여 문형의 가운데 기둥이 상행에 걸린다.
        if gaebong_at(c, d).is_none() {
            live[3] = far_siding_at(c, d);
        }
        let tracks = roads.iter().enumerate().filter(|(_, r)| r.start <= d && d < r.end).map(|(k, _)| plan.axis(sections, Yard(k), d));
        let all: Vec<f64> = live.into_iter().chain(tracks).collect();
        support(b, d, &live, js::min_of(all.iter().copied()) - 2.56, js::max_of(all) + 2.56);
    });
    if let Some(place) = lit.filter(|p| p[0] >= a && p[0] < z) {
        mast(b, place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::props::yard_kr::FOOT;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Clear of every road, of the platforms, of the portals and of the signals,
    /// and on the same spot for trains of either direction.
    #[test]
    fn the_lamp_mast_has_room_among_the_roads() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let spots = [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K1", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = oryu(&c).unwrap();
            let [d, x] = mast_place(&c, st).expect("no room for the mast");
            // Outside of every road on its side, 5 m from the last.
            let last = rails(&c, d).into_iter().map(|axis| (axis - x) * -js::sign(x)).fold(f64::INFINITY, js::min);
            assert!((4. ..6.).contains(&last), "{last}");
            for q in [d - FOOT, d, d + FOOT] {
                assert!(oryu_section(&c, q) && !crate::scene::rail_signals::places::mast(&c, q));
                assert!(rails(&c, q).into_iter().all(|axis| (axis - x).abs() - FOOT >= 2.35));
            }
            assert!((d - st.d).abs() > platform_reach(&c, st, d - st.d) + 6.);
            for s in crate::scene::rail_signals::places::sites(&c, d - 10., d + 10.) {
                assert!((s.d - d).abs() > 1.6 || (s.x - x).abs() > FOOT + 0.5, "a signal at {} {}", s.d, s.x);
            }
            let p = c.place(d, x * c.layout_sign(d), 0.);
            [p.x, p.z]
        });
        let [p, q] = spots;
        assert!(js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 20., "{spots:?}");
    }
}
