//! src/scene/gyeongin-station.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::scene::ballast::ballast;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::turnout::{Axis, junction, rail_centre};
use crate::scene::way::{far_siding_at, gap_at, running_rail, siding_at};
use crate::seoul::track_spacing::spacing;

// The two running lines on each side bracket one island. From the local
// road the express is inside, from the express the local is outside.
// Use the same measured island width on either route. The transition
// length outside the platform is a visual estimate.
pub fn gyeongin_siding(st: &Platform, d: f64, base: f64) -> f64 {
    let reach = 1. - smoothstep(st.half, st.half + 135., (d - st.d).abs());
    let spread = base + (st.width.unwrap_or(9.) + 2. * st.edge - 4.15) * reach;
    if st.siding.as_deref() == Some("inner") { -spread } else { spread }
}

// K1 weekday and weekend timetables. There is a rail fence on the
// non-boarding express face (Jungdong, Yonhap AKR20260213146100065).
// A train skipping a regular express stop still passes its screen doors.
pub(crate) const EXPRESS_STOPS: [&str; 9] = ["143", "146", "148", "150", "152", "154", "156", "158", "160"];

pub fn gyeongin_aprons(st: &Platform, gap: f64, siding: f64) -> [Apron; 2] {
    // Sosa (#274, #4413): both faces have screen doors, although expresses pass.
    let fence = if EXPRESS_STOPS.contains(&&*st.stop.code) || st.stop.code == "147" { 0. } else { 1. };
    let left = js::min(0., siding);
    let right = js::max(0., siding);
    [
        Apron { left: left + st.edge, right: right - st.edge, fence },
        Apron { left: gap - right + st.edge, right: gap - left - st.edge, fence: if fence != 0. { -1. } else { 0. } },
    ]
}

// Jungdong platform photo, https://www.fnnews.com/news/202602140727297882
// The through-track rail stands on the slab behind the lip. Leave the
// tactile strip exposed and put the warning wraps on the upper posts.
pub fn express_fence(b: &Batch, a: f64, z: f64, edge: f64, out: f64, f: f64) {
    let x = edge - out * 0.24;
    let steel = 0xa9aaa5;
    let n = ((z - a) / 2.15).ceil();
    let pitch = (z - a) / n;
    for h in [0.28, 0.69, 1.14] {
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[
                P(x - 0.024, f + h - 0.019),
                P(x - 0.024, f + h + 0.014),
                P(x, f + h + 0.025),
                P(x + 0.024, f + h + 0.014),
                P(x + 0.024, f + h - 0.019),
            ],
            steel,
            1.,
            1.8,
        );
    }
    for i in js::range(0., n) {
        let d = a + i * pitch;
        for j in js::range(1., 12.) {
            b.box_(Mat::STEEL, d + j * pitch / 12., x, f + 0.485, 0.017, 0.406, 0.017, steel);
        }
        if i == 0. {
            continue;
        }
        b.box_(Mat::STEEL, d, x, f + 0.034, 0.15, 0.035, 0.15, 0x858781);
        b.pole(Mat::STEEL, d, x, f + 0.58, 0.029, 1.15, steel);
        b.pole(Mat::RUBBER, d, x, f + 0.909, 0.043, 0.392, 0x212126);
        for h in [0.81, 0.97] {
            b.box_r(Mat::PAINT, d, x, f + h, 0.092, 0.074, 0.093, 0xf3c332, 0., 0.47, 0.);
        }
    }
}

/// Gaebong's crossover between the through roads. Both pairs stay in place.
#[derive(Clone, Copy, Debug)]
pub struct Gaebong {
    pub a: f64,
    pub z: f64,
    pub start: f64,
    pub end: f64,
    inner: bool,
    cross: bool,
    /// Whether the line lies on the shared map.
    shared: bool,
}
impl Gaebong {
    /// How far a train on the crossover has moved over, from 0 on the inner road to 1 on the outer.
    pub fn turn(&self, d: f64) -> f64 {
        smoothstep(0., 1., (d - self.start) / (self.end - self.start))
    }
    fn offset(&self, d: f64) -> f64 {
        match (self.inner, self.cross) {
            (true, true) => 4.15 * (1. - self.turn(d)),
            (true, false) => 4.15,
            _ => 0.,
        }
    }
    pub fn left(&self, d: f64) -> f64 {
        -self.offset(d)
    }
    /// The own spacing of the plan, before the survey is laid over it.
    fn far(&self, c: &Course, d: f64) -> f64 {
        spacing(c, d) + 8.3 - self.offset(d)
    }
    /// The surveyed roads of the shared map. A train that crosses over there sees those of its trunk.
    fn mapped(&self) -> bool {
        !self.inner && self.shared
    }
    pub fn right(&self, c: &Course, d: f64) -> f64 {
        if self.mapped() { gap_at(c, d) } else { self.far(c, d) }
    }
    /// The four through roads from left to right.
    pub fn road(&self, c: &Course, i: usize, d: f64) -> f64 {
        if self.mapped() {
            return match i {
                0 => 0.,
                1 => siding_at(c, d),
                2 => far_siding_at(c, d),
                _ => gap_at(c, d),
            };
        }
        match i {
            0 => self.left(d),
            1 => self.left(d) + 4.15,
            2 => self.right(c, d) - 4.15,
            _ => self.right(c, d),
        }
    }
    pub fn link(&self, c: &Course, i: usize, d: f64) -> f64 {
        if self.mapped() {
            let [outer, inner] = if i == 0 { [0, 1] } else { [3, 2] };
            return mix(self.road(c, inner, d), self.road(c, outer, d), self.turn(d));
        }
        if i == 0 { self.left(d) + 4.15 * (1. - self.turn(d)) } else { self.right(c, d) - 4.15 * (1. - self.turn(d)) }
    }
    pub fn gap(&self, c: &Course, d: f64) -> f64 {
        self.far(c, d) + self.left(d)
    }
    pub fn siding(&self, d: f64) -> f64 {
        4.15 - 2. * self.offset(d)
    }
}
struct Junction(Option<Gaebong>);

// OSM 311725653/643. Keep the two pairs of through roads in place even
// when the camera follows a Guro local diagonally across the sleepers.
// The reference frame switch begins before the nearest-station boundary.
pub fn get_gaebong(c: &Course) -> Option<Gaebong> {
    if c.line.code != "K1" {
        return None;
    }
    c.memo.peek(|| Junction(plan(c))).0
}
fn plan(c: &Course) -> Option<Gaebong> {
    // Both directions see the crossover of the reference course.
    if let Some(lane) = &c.track.lane {
        let g = get_gaebong(&lane.course)?;
        let [a, z, start, end] = [g.z, g.a, g.start, g.end].map(|d| lane.course.length - d);
        return Some(Gaebong { a, z, start, end, ..g });
    }
    let st = c.stations.iter().find(|p| p.stop.code == "143")?;
    let next = c.stations.get((st.index as f64 + c.dir) as usize)?;
    if st.layout.as_deref() != Some("twin") || next.stop.code != "144" {
        return None;
    }
    let inner = st.siding.as_deref() == Some("inner");
    let cross = inner && next.siding.as_deref() == Some("outer");
    let from = |m: f64| st.d + c.dir * m;
    let start = from(match (c.dir > 0., cross) {
        (true, true) => 878.86,
        (true, false) => 877.07,
        (false, true) => 880.84,
        (false, false) => 882.96,
    });
    let end = from(match (c.dir > 0., cross) {
        (true, true) => 931.09,
        (true, false) => 929.08,
        (false, true) => 934.49,
        (false, false) => 936.47,
    });
    Some(Gaebong { a: js::min(from(540.), from(990.)), z: js::max(from(540.), from(990.)), start, end, inner, cross, shared: c.line.shared })
}

pub fn gaebong_at(c: &Course, d: f64) -> Option<Gaebong> {
    get_gaebong(c).filter(|plan| d >= plan.a && d <= plan.z)
}

/// Lays one rail: `way::running_rail`, or a stand-in in comparisons.
type RunningRail<'a> = &'a dyn Fn(&Batch, f64, f64, f64, Axis, bool, bool);
pub fn gaebong_junction(b: &Batch, a: f64, z: f64, plan: &Gaebong) {
    lay_junction(b, a, z, plan, &running_rail);
}
fn lay_junction(b: &Batch, a: f64, z: f64, plan: &Gaebong, rail: RunningRail) {
    let Gaebong { start, end, .. } = *plan;
    let c = &b.course;
    let lo = js::max(a, js::min(start, end));
    let hi = js::min(z, js::max(start, end));
    if hi <= lo {
        return;
    }
    let g = rail_centre(b.course.line.train.gauge);
    for i in 0..2 {
        let link = |d: f64| plan.link(c, i, d);
        let outer = |d: f64| plan.road(c, if i != 0 { 3 } else { 0 }, d);
        let inner = |d: f64| plan.road(c, if i != 0 { 2 } else { 1 }, d);
        if start >= lo && start <= hi {
            junction(b, start, end, &inner, &link);
        }
        if end >= lo && end <= hi {
            junction(b, end, start, &outer, &link);
        }
        // Trim the rail head where the blade meets the parent stock rail.
        let p = js::max(lo, js::min(start, end) + 2.1);
        let q = js::min(hi, js::max(start, end) - 2.1);
        if q > p {
            for x in [-g, g] {
                rail(b, p, q, x, &link, true, true);
            }
        }
        let mut j = (lo / 0.625).ceil();
        while j * 0.625 < hi {
            'next: {
                let d = j * 0.625;
                let centre = link(d);
                let out = outer(d);
                let inside = inner(d);
                let near = if (centre - out).abs() < (centre - inside).abs() { out } else { inside };
                let width = js::min(1.68, (centre - near).abs());
                if width < 0.12 {
                    break 'next;
                }
                // Fill only the space between standard sleepers. The main roads
                // already own the pads, crushed stone and both outer tie ends.
                let mid = near + js::sign(centre - near) * (1.235 + width * 0.5);
                b.box_(Mat::SLEEPER, d, mid, -0.251, width, 0.18, 0.26, 0x887f73);
                for x in [centre - g, centre + g] {
                    if (x - mid).abs() < width / 2. - 0.085 {
                        b.box_(Mat::RUBBER, d, x, -0.155, 0.169, 0.012, 0.193, 0x382e26);
                    }
                }
            }
            j += 1.;
        }
        for h in [4.6, 5.58] {
            b.sweep_with(
                Mat::STEEL,
                lo,
                hi,
                &[P(-0.007, h - 0.007), P(0., h + 0.007), P(0.007, h - 0.007)],
                0x574b42,
                1.,
                1.,
                Sweep { shift: Some(&link), ..Sweep::default() },
            );
        }
    }
}

// Under the four track beds use a single foundation which follows both
// outer rails through the flares. Leave room below the canted ballast
// shoulders (-0.414 m before cant) and the individual sleeper beds.
pub fn gyeongin_bed(b: &Batch, a: f64, z: f64, lo: Axis, hi: Axis) {
    let start = |d: f64| lo(d) - 2.62;
    let width = |d: f64| hi(d) - lo(d) + 5.24;
    let span = width((a + z) / 2.);
    b.sweep_with(
        ballast(&b.kit),
        a,
        z,
        &[P3(0., -1.52, 0.46), P3(0., -0.57, 0.78), P3(span, -0.57, 0.78), P3(span, -1.52, 0.46)],
        0xe1dad0,
        1.45,
        1.65,
        Sweep { shift: Some(&start), stretch: Some(&|d| width(d) / span), ..Sweep::default() },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{course, drawn};
    use crate::scene::gyeongwon_yard::fixture::{chunks, sample};

    #[test]
    fn same_as_web() {
        check("scene/gyeongin-station", |_, input| {
            let c = course(input);
            let plan = get_gaebong(&c);
            let st = c.stations.iter().find(|s| s.stop.code == "143").unwrap();
            let probe = |d: f64| -> Value {
                let Some(g) = gaebong_at(&c, d) else { return Value::Null };
                let mut out = vec![g.left(d), g.right(&c, d), g.gap(&c, d), g.siding(d)];
                out.extend((0..4).map(|i| g.road(&c, i, d)));
                out.extend((0..2).map(|i| g.link(&c, i, d)));
                out.into()
            };
            let rail: RunningRail = &|b, a, z, x, axis, korean, banked| {
                let o = Sweep { shift: Some(axis), banked: banked && korean, ..Sweep::default() };
                b.sweep_with(Mat::CHROME, a, z, &[P(x - 0.03, 0.), P(x + 0.03, 0.)], 0xffffff, 1., 1.6, o);
            };
            let here = |s: &&Platform| matches!(s.stop.code.get(..2), Some("14" | "15" | "16")) && s.siding.is_some();
            let siding: Vec<_> = c.stations.iter().filter(here).collect();
            Value::object([
                ("plan", plan.map_or(Value::Null, |p| vec![p.a, p.z, p.start, p.end].into())),
                ("probe", sample(st.d - 1200., st.d + 1200., 37., probe)),
                (
                    "siding",
                    siding
                        .iter()
                        .map(|s| [-200., -90., 0., 60., 140.].map(|t| gyeongin_siding(s, s.d + t, 4.3)))
                        .collect::<Vec<_>>()
                        .into(),
                ),
                (
                    "aprons",
                    siding.iter().map(|s| gyeongin_aprons(s, 12.4, -3.1).map(|a| [a.left, a.right, a.fence])).collect::<Vec<_>>().into(),
                ),
                ("bed", drawn(&c, |b| gyeongin_bed(b, st.d - 40., st.d + 30., &|d| -4. - d * 0.0001, &|d| 9. + d * 0.0002))),
                (
                    "fence",
                    drawn(&c, |b| {
                        express_fence(b, st.d - 31., st.d + 20., -1.7, -1., 1.1);
                        express_fence(b, st.d - 31., st.d + 20., 5.7, 1., 1.1);
                    }),
                ),
                (
                    "junction",
                    plan.map_or(Value::Null, |p| {
                        let (a, z) = (js::min(p.start, p.end) - 30., js::max(p.start, p.end) + 30.);
                        chunks(&c, a, z, 60., |b, a, z| lay_junction(b, a, z, &p, rail))
                    }),
                ),
            ])
        });
    }
}
