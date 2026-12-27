//! The fronts of nine tunnels of the hills, where the frames of the cab films show more
//! than the narrow ring of stones: flat headwalls, funnels that open towards the train
//! and one low, wide arch. They stand before the ring and are tied into the earth
//! behind it. The bore, its lining, the tracks and the ground stay as they are.
//!
//! Films: xd6NO3G6Lh8 441, 846, 1056, 1086, 1602 and 1860 s, y1SC3C0GhiI 1821 s,
//! yHWBW80aEOk 621 s and w82nya1_t0c 30 s. All sizes are estimates from the share of the
//! opening in those frames, whose height is taken to be that of the vault here.
use super::railing_parts::POSTS;
use super::verge::ranged;
use super::*;
use crate::course::Course;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::scene::catenary::supports_on;
use crate::scene::geometry::tint;
use crate::scene::mountain_tunnel::vault_point;
use crate::scene::open_concrete::cement;
use crate::scene::season::turf;
use crate::scene::verge::verge_land;
use crate::scene::way::gap_at;

/// Turns all of them off, and the rings are back.
const ON: bool = true;
/// Metres from the camera to the plain form.
const PLAIN: f64 = 300.;
const FAR: f64 = 6000.;
/// How far a mouth may be from the place in the table.
const NEAR: f64 = 80.;
/// The front of a headwall before the mouth, and its thickness.
const OUT: f64 = 0.85;
const THICK: f64 = 0.5;
/// From the middle of a mast to a headwall behind it.
const MAST: f64 = 0.22;
/// Corners of the vault are counted from 0 to this.
const CORNERS: usize = 28;
/// The earth over the bore reaches higher than this from `DEEP` metres in.
const COVER: f64 = 7.4;
const DEEP: f64 = 16.;
const GRASS: u32 = 0x5e9073;

enum Form {
    /// Upper edge to the left and to the right of a driver who enters, from the middle
    /// outwards: metres beyond the side of the opening, and height above the rail.
    Flat { left: &'static [[f64; 2]], right: &'static [[f64; 2]], rail: bool },
    /// How much wider the funnel is at its foot, and how far that reaches to the train.
    /// The plates along the crown are blue and white, or all grey.
    Funnel { wide: f64, long: f64, blue: bool },
    /// Half the width, the height and the length of a wide arch before the mouth.
    Arch { half: f64, high: f64, long: f64 },
}
struct Face {
    line: &'static str,
    /// The mouth lies `at` metres past `from` on the way to `to`.
    from: &'static str,
    to: &'static str,
    at: f64,
    tone: u32,
    form: Form,
}
static FACES: [Face; 9] = [
    // The high wall on the left hides that end of it.
    Face {
        line: "Kh",
        from: "K416",
        to: "K417",
        at: 1849.,
        tone: 0xb0ada3,
        form: Form::Flat { left: &[[2.5, 10.85]], right: &[[3.8, 10.85]], rail: false },
    },
    Face {
        line: "K3",
        from: "316",
        to: "317",
        at: 747.,
        tone: 0xd8ccb0,
        form: Form::Flat { left: &[[3., 10.15]], right: &[[3., 10.15]], rail: false },
    },
    // Hardly wider than the opening, with a low wing on the right.
    Face {
        line: "K4",
        from: "447",
        to: "448",
        at: 3028.,
        tone: 0xf0eee6,
        form: Form::Flat { left: &[[0.9, 8.75]], right: &[[0.9, 8.75], [0.95, 5.], [3.4, 2.5]], rail: false },
    },
    // The right edge leans. The left one is lost in the sun, and taken to be upright.
    Face {
        line: "Kf",
        from: "P133",
        to: "P134",
        at: 5765.,
        tone: 0xa29f97,
        form: Form::Flat { left: &[[1.5, 9.35]], right: &[[-0.4, 9.35], [1.4, 0.5]], rail: true },
    },
    // The left shoulder is lost in the sun, and taken to be like the right one.
    Face {
        line: "Kf",
        from: "P130",
        to: "P131",
        at: 6053.,
        tone: 0xb8b5ab,
        form: Form::Flat { left: &[[-2.8, 9.05], [3., 4.9]], right: &[[-2.8, 9.05], [3., 4.9]], rail: false },
    },
    Face { line: "Kf", from: "P134", to: "P135", at: 4472., tone: 0xaaa79f, form: Form::Funnel { wide: 4.5, long: 7., blue: false } },
    Face { line: "Kf", from: "P128", to: "P129", at: 3741., tone: 0xc4bba8, form: Form::Funnel { wide: 3.2, long: 4.5, blue: true } },
    Face { line: "Kf", from: "P137", to: "P138", at: 6098., tone: 0xa8a59d, form: Form::Funnel { wide: 3.2, long: 4.5, blue: false } },
    Face { line: "Kf", from: "P133", to: "P134", at: 6636., tone: 0x9d9a90, form: Form::Arch { half: 9., high: 8., long: 6. } },
];

/// A mouth of the course that has a front. Places are given as metres to the right of its
/// middle, seen by a driver who enters, height above the rail and metres into the bore.
struct Mouth<'a> {
    face: &'static Face,
    c: &'a Course,
    d: f64,
    into: f64,
    gap: f64,
    /// Half the width of the opening.
    half: f64,
    /// Metres from the front to the mouth.
    out: f64,
}
fn mouths(c: &Course) -> impl Iterator<Item = Mouth<'_>> {
    FACES.iter().filter_map(move |face| mouth(c, face))
}
/// The mouth of the course that `face` stands before: its place, and 1 where the bore begins, -1 where it ends.
fn site(c: &Course, face: &Face) -> Option<(f64, f64)> {
    // The express trains of the Gyeongchun Line have a code of their own.
    if !c.line.code.starts_with(face.line) {
        return None;
    }
    let place = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    let (from, to) = (place(face.from)?, place(face.to)?);
    let at = from + js::sign(to - from) * face.at;
    let off = |d: f64| js::abs(d - at);
    let zone = c.track.zones.iter().filter(|z| off(z[0]) < NEAR).min_by(|p, q| off(p[0]).total_cmp(&off(q[0])))?;
    Some((zone[0], if js::truthy(zone[1]) { 1. } else { -1. }))
}
/// How far a funnel or an arch reaches out from the mouth at `d`. A mast has to stand beyond it: under
/// the crown it would go through the concrete. It asks no mast, so that `wire_spans.rs` can place them by it.
pub(crate) fn front_reach(c: &Course, d: f64) -> f64 {
    if WEB_LOOK || !ON {
        return 0.;
    }
    let here = FACES.iter().find(|face| site(c, face).is_some_and(|(at, _)| js::abs(at - d) < 0.5));
    here.map_or(0., |face| match face.form {
        Form::Flat { .. } => 0.,
        Form::Funnel { long, .. } | Form::Arch { long, .. } => OUT + long,
    })
}
fn mouth<'a>(c: &'a Course, face: &'static Face) -> Option<Mouth<'a>> {
    let (d, into) = site(c, face)?;
    let gap = gap_at(c, d);
    let half = gap / 2. - vault_point(gap, 0.).x;
    let mut out = OUT;
    // Behind a mast that stands in the mouth, as beyond Wondang.
    supports_on(c, d - 2., d + 2., |at, _| {
        let before = (d - at) * into;
        if before > 0. && before < OUT + MAST {
            out = js::max(0., before - MAST);
        }
    });
    Some(Mouth { face, c, d, into, gap, half, out })
}
/// Whether the mouth at `d` has a front here, in place of the ring of stones.
pub(crate) fn portal_faced(c: &Course, d: f64) -> bool {
    !WEB_LOOK && ON && mouths(c).any(|m| js::abs(m.d - d) < 0.5)
}
/// How far a front reaches out over the track before the mouth at `d`.
pub(crate) fn mouth_shelter(c: &Course, d: f64) -> f64 {
    if WEB_LOOK || !ON {
        return 0.;
    }
    mouths(c).find(|m| js::abs(m.d - d) < 0.5).map_or(0., |m| match m.face.form {
        Form::Flat { .. } => m.out,
        Form::Funnel { long, .. } => long,
        Form::Arch { long, .. } => m.out + long,
    })
}
/// The fronts of the mouths between `a` and `z`.
pub(crate) fn portal_faces(b: &Batch, a: f64, z: f64) {
    if WEB_LOOK || !ON {
        return;
    }
    for m in mouths(&b.course).filter(|m| m.d >= a && m.d < z) {
        let middle = b.coord(m.d, m.gap / 2., 4.);
        ranged(b, middle, "Tunnel front", [0., PLAIN], |b| {
            m.build(b, true);
        });
        ranged(b, middle, "Tunnel front", [PLAIN, FAR], |b| {
            m.build(b, false);
        });
        ranged(b, middle, "Tunnel front fittings", [0., POSTS], |b| m.fittings(b));
    }
}

/// Four corners against the clock for the one who sees the front of it.
fn skin(b: &Batch, key: Mat, [p, q, r, s]: [Vector3; 4], color: crate::geom::Color) {
    b.quad(key, p, q, r, s, color, if key == turf(b, Mat::STONE) { 4. } else { 2.5 });
}
/// The sheet between two lines from left to right, `high` above or behind `low`.
fn sheet(b: &Batch, key: Mat, low: &[Vector3], high: &[Vector3], color: crate::geom::Color) {
    for (p, q) in low.windows(2).zip(high.windows(2)) {
        skin(b, key, [p[0], p[1], q[1], q[0]], color);
    }
}

impl Mouth<'_> {
    fn at(&self, b: &Batch, [r, y, t]: [f64; 3]) -> Vector3 {
        let d = self.d + self.into * t;
        b.coord(d, self.gap / 2. + r * self.into * self.c.layout_sign(d), y)
    }
    /// The back of a headwall.
    fn back(&self) -> f64 {
        THICK - self.out
    }
    /// Ground above the rail.
    fn ground(&self, b: &Batch, r: f64, t: f64) -> f64 {
        let p = self.at(b, [r, 0., t]);
        verge_land(self.c).as_ref().and_then(|land| land.ground.as_ref()).map_or(-0.6, |ground| ground(p.x, p.z) - p.y)
    }
    /// Where something that stands there ends in the ground.
    fn foot(&self, b: &Batch, r: f64, t: f64) -> f64 {
        js::min(-1., self.ground(b, r, t) - 1.)
    }
    /// Height of the opening at `r`.
    fn arc(&self, r: f64) -> f64 {
        let (spring, crown) = (vault_point(self.gap, 0.).y, vault_point(self.gap, CORNERS as f64 / 2.).y);
        spring + (crown - spring) * js::sqrt(js::max(0., 1. - (r / self.half) * (r / self.half)))
    }
    /// A line over the opening from foot to foot, through the places that `of` gives for the
    /// angles from the left spring to the right one.
    fn line(&self, b: &Batch, step: usize, of: &dyn Fn(f64) -> [f64; 3]) -> Vec<Vector3> {
        let end = |angle: f64| {
            let [r, y, t] = of(angle);
            self.at(b, [r, js::min(y - 0.5, self.foot(b, r, t)), t])
        };
        let mut out = vec![end(0.)];
        out.extend((0..=CORNERS).step_by(step).map(|i| self.at(b, of(i as f64 * js::PI / CORNERS as f64))));
        out.push(end(js::PI));
        out
    }
    /// The edge of the opening itself.
    fn rim(&self, b: &Batch, step: usize, t: f64) -> Vec<Vector3> {
        let (spring, crown) = (self.arc(self.half), self.arc(0.));
        self.line(b, step, &|angle| [-self.half * js::cos(angle), spring + (crown - spring) * js::sin(angle), t])
    }

    /// Gives the places where its earth ends, which have to be in the ground.
    fn build(&self, b: &Batch, fine: bool) -> Vec<Vector3> {
        let step = if fine { 1 } else { 2 };
        let tone = tint(self.face.tone, 1.);
        // Back to the lining.
        sheet(b, cement(b), &self.rim(b, step, 0.1), &self.rim(b, step, -self.out), tint(self.face.tone, 0.7));
        match self.face.form {
            Form::Flat { .. } => self.flat(b, step, fine),
            Form::Funnel { wide, long, .. } => {
                let edge = |angle: f64, more: f64| self.funnel(wide, long, angle, more);
                let (inner, outer) = (self.line(b, step, &|angle| edge(angle, 0.)), self.line(b, step, &|angle| edge(angle, 0.35)));
                sheet(b, cement(b), &self.rim(b, step, -self.out), &inner, tone);
                sheet(b, cement(b), &inner, &outer, tint(self.face.tone, 1.12));
                self.kerbs(b, long);
                self.bank(b, step, &outer, &|angle| edge(angle, 0.35))
            }
            Form::Arch { half, high, long } => {
                const FOOT: f64 = 0.4;
                let edge =
                    |angle: f64, more: f64, t: f64| [-(half + more) * js::cos(angle), FOOT + (high + more - FOOT) * js::sin(angle), t];
                let front = -self.out - long;
                let [inner, outer, back] =
                    [(0., front), (0.4, front), (0., -self.out)].map(|(more, t)| self.line(b, step, &|angle| edge(angle, more, t)));
                // Black from outside: the wall around the narrower bore lies in the shade.
                sheet(b, cement(b), &self.rim(b, step, -self.out), &back, tint(self.face.tone, 0.22));
                sheet(b, cement(b), &back, &inner, tint(self.face.tone, 0.45));
                sheet(b, cement(b), &inner, &outer, tone);
                self.kerbs(b, long);
                self.bank(b, step, &outer, &|angle| edge(angle, 0.4, front))
            }
        }
    }
    /// The edge of a funnel, `more` metres outside of its face.
    fn funnel(&self, wide: f64, long: f64, angle: f64, more: f64) -> [f64; 3] {
        const FOOT: f64 = 0.8;
        const ROUND: f64 = 0.3;
        /// From the crown of the opening to the edge.
        const OVER: f64 = 0.7;
        // Without a crease at the crown, where the two halves meet.
        let across = (js::hypot(&[js::cos(angle), ROUND]) - ROUND) / (js::hypot(&[1., ROUND]) - ROUND);
        let reach = self.half + 0.35 + wide * across + more;
        [-reach * js::cos(angle), FOOT + (self.arc(0.) + OVER - FOOT + more * 0.7) * js::sin(angle), -self.out - long * across]
    }
    /// Grass from the edge `of` a front back into the hill.
    fn bank(&self, b: &Batch, step: usize, edge: &[Vector3], of: &dyn Fn(f64) -> [f64; 3]) -> Vec<Vector3> {
        const WIDE: f64 = 7.;
        let end = self.line(b, step, &|angle| {
            let ([r, _, t], up) = (of(angle), js::sin(angle));
            let r = r - WIDE * js::abs(js::cos(angle)) * js::cos(angle);
            let t = mix(t, DEEP, up);
            [r, mix(self.foot(b, r, t), COVER, smoothstep(0.45, 0.95, up)), t]
        });
        sheet(b, turf(b, Mat::STONE), edge, &end, tint(GRASS, 1.));
        end
    }
    /// Low walls before the earth beside the tracks, which is highest at the mouth.
    fn kerbs(&self, b: &Batch, long: f64) {
        const PARTS: usize = 4;
        let tone = tint(self.face.tone, 0.9);
        let top = |r: f64, t: f64| {
            let floor = js::min(js::max(-0.6, self.ground(b, r, t) - 0.75), 3.);
            mix(floor, self.arc(self.half), smoothstep(-19., 0.5, t)) + 0.15
        };
        for side in [-1., 1.] {
            let ends = [self.half + 0.2, self.half + 0.55].map(|r| r * side);
            let (l, r) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
            let row = |i: usize| -self.out - long * (1. - i as f64 / PARTS as f64);
            for i in 0..PARTS {
                let [t, u] = [row(i), row(i + 1)];
                let [low, high] = [t, u].map(|t| top(ends[0], t));
                let face = [[ends[0], -1., t], [ends[0], -1., u], [ends[0], high, u], [ends[0], low, t]];
                let mut face = face.map(|p| self.at(b, p));
                if side > 0. {
                    face.reverse();
                }
                skin(b, cement(b), face, tone);
                skin(b, cement(b), [[l, low, t], [r, low, t], [r, high, u], [l, high, u]].map(|p| self.at(b, p)), tone);
            }
            let (t, h) = (row(0), top(ends[0], row(0)));
            skin(b, cement(b), [[l, -1., t], [r, -1., t], [r, h, t], [l, h, t]].map(|p| self.at(b, p)), tone);
        }
    }

    /// The upper edge of a headwall from left to right.
    fn crest(&self) -> Vec<[f64; 2]> {
        let Form::Flat { left, right, .. } = self.face.form else { return vec![] };
        let left = left.iter().rev().map(|[out, y]| [-self.half - out, *y]);
        left.chain(right.iter().map(|[out, y]| [self.half + out, *y])).collect()
    }
    fn flat(&self, b: &Batch, step: usize, fine: bool) -> Vec<Vector3> {
        let crest = self.crest();
        let top = |r: f64| {
            let i = crest.iter().position(|p| p[0] >= r).unwrap_or(crest.len() - 1).max(1);
            let ([p, h], [q, y]) = (crest[i - 1], crest[i]);
            mix(h, y, js::min(1., js::max(0., (r - p) / (q - p))))
        };
        // Columns at the corners of the opening and of the upper edge.
        let mut columns: Vec<f64> = (0..=CORNERS).step_by(step).map(|i| -self.half * js::cos(i as f64 * js::PI / CORNERS as f64)).collect();
        columns.extend(crest.iter().map(|p| p[0]));
        columns.sort_by(f64::total_cmp);
        columns.dedup_by(|p, q| js::abs(*p - *q) < 0.0001);
        let tone = tint(self.face.tone, 1.);
        for w in columns.windows(2) {
            let (p, q) = (w[0], w[1]);
            let open = js::abs(p + q) / 2. < self.half;
            let low = |r: f64| if open { self.arc(r) } else { self.foot(b, r, -self.out) };
            let quad = |corners: [[f64; 3]; 4], tone| skin(b, cement(b), corners.map(|p| self.at(b, p)), tone);
            quad([[p, low(p), -self.out], [q, low(q), -self.out], [q, top(q), -self.out], [p, top(p), -self.out]], tone);
            if fine {
                // The part of the back that the grass leaves free.
                let sunk = |r: f64| js::max(low(r), top(r) - 1.);
                quad([[q, sunk(q), self.back()], [p, sunk(p), self.back()], [p, top(p), self.back()], [q, top(q), self.back()]], tone);
            }
        }
        // Both ends, and a coping along the top.
        let ([l, h], [r, y]) = (crest[0], crest[crest.len() - 1]);
        let (deep, foot) = ([self.foot(b, l, -self.out), self.foot(b, r, -self.out)], |p: [f64; 3]| self.at(b, p));
        skin(b, cement(b), [[l, deep[0], self.back()], [l, deep[0], -self.out], [l, h, -self.out], [l, h, self.back()]].map(foot), tone);
        skin(b, cement(b), [[r, deep[1], -self.out], [r, deep[1], self.back()], [r, y, self.back()], [r, y, -self.out]].map(foot), tone);
        let (lip, cap) = (0.22, tint(self.face.tone, 1.1));
        for w in crest.windows(2) {
            let ([p, h], [q, y]) = (w[0], w[1]);
            let (near, far) = (-self.out - 0.1, self.back() + 0.1);
            skin(b, cement(b), [[p, h, near], [q, y, near], [q, y + lip, near], [p, h + lip, near]].map(foot), cap);
            skin(b, cement(b), [[p, h + lip, near], [q, y + lip, near], [q, y + lip, far], [p, h + lip, far]].map(foot), cap);
            skin(b, cement(b), [[q, y, far], [p, h, far], [p, h + lip, far], [q, y + lip, far]].map(foot), cap);
        }
        self.fill(b, &crest)
    }
    /// Grass from the back of a headwall down to the earth over the bore, and to the ground
    /// on either side.
    fn fill(&self, b: &Batch, crest: &[[f64; 2]]) -> Vec<Vector3> {
        const PARTS: usize = 8;
        const SIDE: f64 = 6.;
        const LONG: f64 = 20.;
        let row = |i: usize| -> Vec<Vector3> {
            let part = i as f64 / PARTS as f64;
            let t = mix(self.back(), LONG, part);
            let side = |r: f64| {
                let r = r + js::sign(r) * SIDE * smoothstep(self.back(), SIDE, t);
                self.at(b, [r, self.foot(b, r, t), t])
            };
            let mut out = vec![side(crest[0][0])];
            out.extend(crest.iter().map(|[r, y]| {
                let y = y - 0.35;
                self.at(b, [*r, mix(y, js::min(y, COVER), part), t])
            }));
            out.push(side(crest[crest.len() - 1][0]));
            out
        };
        let rows: Vec<_> = (0..=PARTS).map(row).collect();
        for w in rows.windows(2) {
            sheet(b, turf(b, Mat::STONE), &w[0], &w[1], tint(GRASS, 1.));
        }
        let mut end = rows[PARTS].clone();
        end.extend(rows.iter().flat_map(|row| [row[0], row[row.len() - 1]]));
        end
    }

    /// The railing on a headwall, or the row of plates along the crown of a funnel.
    fn fittings(&self, b: &Batch) {
        match self.face.form {
            Form::Flat { rail: true, .. } => {
                let t = -(self.out - THICK / 2.);
                let tube = |p: [f64; 3], q: [f64; 3], r: f64| b.rod(Mat::PAINT, self.at(b, p), self.at(b, q), r, 0xaab0ae, 0.);
                for w in self.crest().windows(2).filter(|w| js::abs(w[0][1] - w[1][1]) < 0.01) {
                    let ([p, y], q) = (w[0], w[1][0]);
                    for up in [0.7, 1.2] {
                        tube([p, y + up, t], [q, y + up, t], 0.025);
                    }
                    let posts = js::ceil((q - p) / 1.6);
                    for i in 0..=posts as usize {
                        let r = mix(p, q, i as f64 / posts);
                        tube([r, y, t], [r, y + 1.2, t], 0.03);
                    }
                }
            }
            Form::Funnel { wide, long, blue } => {
                const PLATES: usize = 10;
                let corner = |i: f64, more: f64| {
                    let [r, y, t] = self.funnel(wide, long, js::PI * mix(0.33, 0.67, i / PLATES as f64), 0.35 + more);
                    self.at(b, [r, y, t - 0.03])
                };
                for i in 0..PLATES {
                    let (l, r) = (i as f64 + 0.08, i as f64 + 0.92);
                    let tone = if !blue {
                        0xb9bcba
                    } else if i < PLATES / 2 {
                        0x4f7fc0
                    } else {
                        0xe8ecee
                    };
                    let face = [corner(l, 0.05), corner(r, 0.05), corner(r, 0.65), corner(l, 0.65)];
                    skin(b, Mat::PAINT, face, tint(tone, 1.));
                    let [p, q, r, s] = face;
                    skin(b, Mat::PAINT, [q, p, s, r], tint(0x6f7371, 1.));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::{Draw, Shape};
    use crate::scene::geometry::coord;
    use crate::scene::mountain_tunnel::mountain_portal;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::seoul_facades::load_seoul_trees;
    use crate::scene::stations::bubal_arch::headwall_site;
    use crate::scene::verge::{VergeLand, set_verge_land};
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::{Arc, LazyLock};

    const LINES: [&str; 4] = ["Kh", "K3", "K4", "Kf"];

    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());

    /// The courses whose scenery trains out and back see.
    fn courses(line: &str) -> [Arc<Course>; 2] {
        let data = &*DATA;
        [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(data, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            c.track.lane.as_ref().map_or(c.clone(), |lane| lane.course.clone())
        })
    }
    fn name(m: &Mouth) -> String {
        format!("{} {}-{} {:.0}", m.face.line, m.face.from, m.face.to, m.face.at)
    }
    /// The three corners of everything drawn, in the world.
    fn triangles(draws: &[Draw]) -> Vec<[Vector3; 3]> {
        let mut out = vec![];
        for draw in draws {
            let Shape::Standard(g) = &draw.shape else { panic!("a coach") };
            let place = |v: &[f32; 3]| v3(f64::from(v[0]), f64::from(v[1]), f64::from(v[2]));
            let mut take = |of: &dyn Fn(Vector3) -> Vector3| {
                out.extend(g.indices.chunks(3).map(|t| [0, 1, 2].map(|k| of(place(&g.vertices[t[k] as usize].position)))));
            };
            if draw.instances.is_empty() {
                take(&|p| p);
            }
            for i in &draw.instances {
                let turn = i.matrix();
                take(&|mut p| {
                    p.apply_matrix4(turn);
                    p
                });
            }
        }
        out
    }

    /// Every mouth of the table is found on the map of either direction, at the same
    /// place on the ground, and none of them has another headwall.
    #[test]
    fn nine_fronts_at_one_place_for_both_directions() {
        let (mut count, mut wrong): (usize, Vec<String>) = (0, vec![]);
        for line in LINES {
            let [out, back] = courses(line);
            let places = |c: &Course| -> Vec<(String, Vector3, f64)> {
                mouths(c)
                    .map(|m| {
                        let p = c.frame(m.d);
                        // The middle between the tracks, whichever of them is the axis.
                        let middle = coord(&p, m.gap / 2.0_f64 * c.layout_sign(m.d), 0.0_f64);
                        (name(&m), middle, p.yaw + if m.into < 0.0_f64 { js::PI } else { 0.0_f64 })
                    })
                    .collect()
            };
            let (p, q) = (places(&out), places(&back));
            count += p.len();
            if p.len() != q.len() {
                wrong.push(format!("{line}: {} and {}", p.len(), q.len()));
            }
            for ((id, a, yaw), (_, b, turn)) in p.iter().zip(&q) {
                let (off, same) = (a.distance_to(*b), js::cos(yaw - turn));
                println!("{id}: {off:.2} m apart, {same:.3}");
                if off > 0.5_f64 || same < 0.99_f64 {
                    wrong.push(format!("{id}: {off:.2} m, {same:.3}"));
                }
            }
            for m in mouths(&out) {
                if headwall_site(&out).is_some_and(|[d, _]| js::abs(d - m.d) < 20.0_f64) {
                    wrong.push(format!("{}: two headwalls", name(&m)));
                }
                if portal_faced(&out, m.d) == WEB_LOOK {
                    wrong.push(format!("{}: ring and front", name(&m)));
                }
            }
        }
        assert!(count == FACES.len() && wrong.is_empty(), "{count} {wrong:#?}");
    }

    /// Nothing of a front stands in the opening, whether seen from near or far, nor in the
    /// way of a train on any track, nor in a mast.
    #[test]
    fn openings_and_trains_stay_free() {
        let (kit, mut wrong): (_, Vec<String>) = (Surfaces::open(), vec![]);
        let mut fronts = 0_usize;
        for c in LINES.map(|line| courses(line)[0].clone()) {
            for m in mouths(&c) {
                fronts += 1;
                // Corners of the plain form cut a little off the curve of the lining.
                for (part, room) in [("near", 0.06_f64), ("far", 0.15_f64), ("fittings", 0.0_f64)] {
                    let b = Batch::new(&c, &kit, "");
                    match part {
                        "fittings" => m.fittings(&b),
                        _ => drop(m.build(&b, part == "near")),
                    }
                    let (mut shut, mut close, mut mast) = (0.0_f64, f64::INFINITY, f64::INFINITY);
                    let corners = triangles(&b.finish().draws);
                    // Not every front has fittings.
                    if corners.is_empty() && part != "fittings" {
                        wrong.push(format!("{} {part}: nothing drawn", name(&m)));
                    }
                    for corners in corners {
                        // Metres along the course, to the side and above the rail.
                        let [p, q, r] = corners.map(|p| {
                            let (d, x) = cross_section(&c, p.x, p.z, m.d);
                            [d, x, p.y - c.frame(d).y]
                        });
                        let long = [[p, q], [q, r], [r, p]].map(|[p, q]| js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]));
                        let n = js::ceil(js::max_of(long) / 0.3_f64).max(1.0_f64) as usize;
                        for i in 0..=n {
                            for j in 0..=n - i {
                                let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                                let [d, x, y] = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * u + (r[k] - p[k]) * v);
                                let r = js::abs(x - m.gap / 2.0_f64);
                                if y > -0.3_f64 && r < m.half {
                                    let spring = m.arc(m.half);
                                    shut = js::max(shut, if y > spring { js::min(m.half - r, m.arc(r) - y) } else { m.half - r });
                                }
                                // Masts in front stand beside the tracks, within the width of the opening.
                                if y > 0.0_f64 && y < 7.7_f64 && r < m.half {
                                    supports_on(&c, d - 2.0_f64, d + 2.0_f64, |at, _| {
                                        if (at - m.d) * m.into < 0.0_f64 {
                                            mast = js::min(mast, js::abs(at - d));
                                        }
                                    });
                                }
                                if y > 0.0_f64 && y < 4.5_f64 && (i % 3 == 0 && j % 3 == 0) {
                                    close = rails(&c, d).into_iter().map(|axis| js::abs(axis - x)).fold(close, js::min);
                                }
                            }
                        }
                    }
                    println!("{} {part}: {shut:.2} m into the opening, {close:.2} m to a track, {mast:.2} m to a mast", name(&m));
                    // The widest masts are 0.36 m thick.
                    if shut > room || close < 2.35_f64 || mast < 0.18_f64 {
                        wrong.push(format!("{} {part}: {shut:.2} {close:.2} {mast:.2}", name(&m)));
                    }
                }
            }
        }
        assert!(fronts > 0 && wrong.is_empty(), "{fronts} {wrong:#?}");
    }

    /// The grass behind a front ends in the ground or under the earth that lies over the
    /// bore, on a plain, on a bank and in a cutting.
    #[test]
    fn grass_ends_in_the_ground() {
        let (kit, mut wrong): (_, Vec<String>) = (Surfaces::open(), vec![]);
        load_seoul_trees(&kit);
        for c in LINES.map(|line| courses(line)[0].clone()) {
            for m in mouths(&c) {
                for level in [-6.0_f64, -0.6_f64, 8.0_f64] {
                    let land = c.frame(m.d).y + level;
                    set_verge_land(
                        &c,
                        VergeLand {
                            roof_at: None,
                            street: None,
                            yard: None,
                            ground: Some(Box::new(move |_, _| land)),
                            planting_clear: Box::new(|_, _, _| true),
                            bores: None,
                            under: None,
                            rail_pier_clear: None,
                            water: None,
                            joins: None,
                        },
                    );
                    let hill = Batch::new(&c, &kit, "");
                    let grown = turf(&hill, Mat::STONE);
                    mountain_portal(&hill, m.d, m.gap, false);
                    let mut draws = hill.finish().draws;
                    draws.retain(|r| r.material == grown);
                    let earth = triangles(&draws);
                    // The highest earth over a place.
                    let over = |p: Vector3| {
                        let height = |t: &[Vector3; 3]| {
                            let [a, b, c] = t;
                            let area = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
                            let u = ((p.x - a.x) * (c.z - a.z) - (c.x - a.x) * (p.z - a.z)) / area;
                            let v = ((b.x - a.x) * (p.z - a.z) - (p.x - a.x) * (b.z - a.z)) / area;
                            (js::abs(area) > 0.0001_f64 && u >= 0.0_f64 && v >= 0.0_f64 && u + v <= 1.0_f64)
                                .then(|| a.y + (b.y - a.y) * u + (c.y - a.y) * v)
                        };
                        earth.iter().filter_map(height).fold(land, js::max)
                    };
                    for fine in [true, false] {
                        let ends = m.build(&Batch::new(&c, &kit, ""), fine);
                        let deep = ends.iter().map(|p| over(*p) - p.y).fold(f64::INFINITY, js::min);
                        println!("{} {level}: {deep:.2} m deep", name(&m));
                        if ends.len() < 10 || deep < 0.1_f64 {
                            wrong.push(format!("{} {level} {fine}: {deep:.2}", name(&m)));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
