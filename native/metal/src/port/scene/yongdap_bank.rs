//! The earth behind the stained retaining wall between Yongdap and Sindap, on the side of
//! the depot (0bzcHL8UghU 117-123 s): grass and a thin rail along the top, the trains of the
//! depot behind it, and a grass slope in place of the wall at 126 s.
//!
//! The wall itself is the "yardWall" of `noise_again.rs`. Its height is read against the eye
//! of someone who stands in the train. Where it ends towards Yongdap is an estimate: the
//! film has it some 120 m longer, but there the map has a side track 3.6 m from the line. The
//! tracks of the depot lie lower here than in the film, so the earth falls to them behind the crest.
use super::geometry::{Batch, P, P3, Sweep, random};
use super::open_concrete::cement;
use super::props::placing::{THIN, thinned};
use super::season::turf;
use super::verge::{grass_clump, route_barriers};
use super::way::outer_axis;
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::seoul::noise::{NoiseRun, SECTIONS};

/// `false` leaves the wall without its earth, rail, stains and grass.
const ON: bool = true;
/// Metres from the end of a section to the camera up to which the stains show, est.
const STAINS: f64 = 240.;
pub(super) const STYLE: &str = "yardWall";
/// The wall slopes down over this length at the end towards Yongdap, est.
const WING: f64 = 12.;
/// Top of the slope at its foot.
const LOW: f64 = -0.45;
/// How deep the earth goes, below the ground between the tracks.
const DEEP: f64 = -2.6;
/// Metres from the end towards Yongdap and the width of the earth. It keeps 2 m from the
/// middle of every side track of the map, three of which end right behind the wall.
#[rustfmt::skip]
const WIDTH: [[f64; 2]; 14] = [
    [-12., 1.6], [-6., 2.4], [2., 4.8], [14., 4.], [28., 5.], [40., 2.6], [48., 1.9],
    [56., 2.6], [64., 5.], [82., 2.5], [90., 1.7], [98., 2.5], [104., 4.], [118., 1.6],
];
/// The colour of the wall in its section.
const FACE: u32 = 0x857b70;
const WEEDS: u32 = 0x4c6a2c;

struct Wall {
    run: NoiseRun,
    setback: f64,
    top: f64,
}
fn wall(c: &Course) -> Option<Wall> {
    if c.line.code != "K2S" {
        return None;
    }
    let run = route_barriers(c).into_iter().find(|r| r.style == STYLE)?;
    let section = &SECTIONS.iter().find(|s| s.0 == STYLE)?.1;
    Some(Wall { run, setback: section.setback, top: section.top })
}
impl Wall {
    /// Metres from the end towards Yongdap, below 0 beside the slope.
    fn along(&self, c: &Course, d: f64) -> f64 {
        if c.dir > 0. { d - self.run.first } else { self.run.last - d }
    }
    /// The distance `u` metres from that end.
    fn at(&self, c: &Course, u: f64) -> f64 {
        if c.dir > 0. { self.run.first + u } else { self.run.last - u }
    }
    fn reach(&self, c: &Course) -> [f64; 2] {
        if c.dir > 0. { [self.run.first - WING, self.run.last] } else { [self.run.first, self.run.last + WING] }
    }
    fn line(&self, c: &Course, d: f64) -> f64 {
        outer_axis(c, d, self.run.side) + self.run.side * self.setback
    }
    fn level(&self, c: &Course, d: f64) -> f64 {
        self.top + (LOW - self.top) * js::max(0., js::min(1., -self.along(c, d) / WING))
    }
    fn width(&self, c: &Course, d: f64) -> f64 {
        let u = self.along(c, d);
        let i = WIDTH.partition_point(|p| p[0] < u).clamp(1, WIDTH.len() - 1);
        let ([a, p], [z, q]) = (WIDTH[i - 1], WIDTH[i]);
        p + (q - p) * js::max(0., js::min(1., (u - a) / (z - a)))
    }
}

pub(super) fn draw_yongdap_bank(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(wall) = wall(c).filter(|_| ON) else { return };
    let s = wall.run.side;
    let [from, to] = wall.reach(c);
    let (from, to) = (js::max(a, from), js::min(z, to));
    if to <= from {
        return;
    }
    let line = |d: f64| wall.line(c, d);
    let wide = |d: f64| wall.width(c, d);
    // Nothing of it stands higher than the wall before it.
    let under = |d: f64, _: f64, y: f64| js::min(y, js::max(DEEP, wall.level(c, d) - (wall.top - y) * 0.2));
    b.sweep_with(
        turf(b, Mat::STONE),
        from,
        to,
        &[P3(0., wall.top - 0.08, 0.7), P3(s * 0.2, wall.top, 0.9), P(s * 0.45, wall.top - 0.1), P(s * 0.98, -0.9), P3(s * 1., DEEP, 0.7)],
        WEEDS,
        4.,
        2.,
        Sweep { shift: Some(&line), stretch: Some(&wide), height: Some(&under), ..Sweep::default() },
    );
    let (lo, hi) = (js::max(a, wall.run.first), js::min(z, wall.run.last));
    let (u, v) = if c.dir > 0. { (from, js::min(to, wall.run.first)) } else { (js::max(from, wall.run.last), to) };
    if v > u {
        let top = |d: f64, _: f64, y: f64| js::min(y, wall.level(c, d));
        let face = [P3(-s * 0.06, -1.58, 0.6), P(-s * 0.06, wall.top), P(s * 0.14, wall.top), P(s * 0.14, -1.58)];
        b.sweep_with(cement(b), u, v, &face, FACE, 2.6, 1., Sweep { shift: Some(&line), height: Some(&top), ..Sweep::default() });
    }
    // Everything below is counted from the end towards Yongdap, for the trains of both directions.
    let places = |step: f64| {
        let ends = [wall.along(c, from), wall.along(c, to)];
        let (p, q) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
        js::range(js::ceil(p / step), js::ceil(q / step)).map(move |i| (i, i * step))
    };
    // The wall turns back at the end towards Sindap and closes the earth there (117 s).
    let corner = wall.at(c, wall.run.last - wall.run.first);
    if (a..=z).contains(&corner) {
        let (w, h) = (wide(corner) + 0.2, wall.top + 1.58);
        b.box_(cement(b), corner, line(corner) + s * (w / 2. - 0.1), h / 2. - 1.58, w, h, 0.28, FACE);
    }
    if hi > lo {
        let rail = [P(-s * 0.02, wall.top + 0.26), P(-s * 0.02, wall.top + 0.3), P(s * 0.02, wall.top + 0.3), P(s * 0.02, wall.top + 0.26)];
        b.sweep_with(Mat::STEEL, lo, hi, &rail, 0x5d6365, 2., 3., Sweep { shift: Some(&line), ..Sweep::default() });
        thinned(b, [lo, hi], &line, THIN, |b| {
            for (_, u) in places(3.).filter(|p| p.1 >= 0.) {
                let d = wall.at(c, u);
                b.box_(Mat::STEEL, d, line(d), wall.top + 0.14, 0.04, 0.3, 0.04, 0x5d6365);
            }
        });
        // Lime and rust that ran down the face. The places are not those of the film.
        thinned(b, [lo, hi], &line, STAINS, |b| {
            for (i, u) in places(5.5).filter(|p| p.1 >= 1.) {
                let rng = random(i * 977. + 41.);
                let d = wall.at(c, u + rng.next() * 3.);
                if d <= lo + 0.6 || d >= hi - 0.6 {
                    continue;
                }
                let (half, long) = (0.12 + rng.next() * 0.28, 1.4 + rng.next() * 1.5);
                let tone: u32 = if rng.next() < 0.35 { 0x9a7a5c } else { 0xa89d8c };
                for (k, (part, tall)) in [(1., 0.8), (0.55, 1.)].into_iter().enumerate() {
                    let high = long * tall;
                    let x = line(d) - s * (0.064 + 0.004 * k as f64);
                    let shade: u32 = if k == 0 { 0x91867a } else { tone };
                    b.box_(cement(b), d, x, wall.top - 0.12 - high / 2., 0.008, high, 2. * half * part, shade);
                }
            }
        });
    }
    for (i, u) in places(0.35) {
        let rng = random(i * 613. + 7.);
        let (d, t, high) = (wall.at(c, u), rng.next(), 0.25 + rng.next() * 0.5);
        grass_clump(b, d, line(d) + s * (0.2 + t * 0.4 * wide(d)), wall.level(c, d) - 0.08, high, &rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::{Barrier, barriers, nearest_face, stands_at};
    use crate::seoul::network::{Database, departure};
    use crate::seoul::{city, pack};
    use std::sync::Arc;

    /// The tall wall, its earth and the sheets after it stand at one place for the trains of both
    /// directions and clear of the tracks of the depot, and one follows the other.
    #[test]
    fn the_wall_of_the_depot_has_its_earth_and_leaves_the_tracks_free() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let yards = pack::yards();
        let mut wrong: Vec<String> = vec![];
        let ends = [1.0_f64, -1.0_f64].map(|dir| {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K2S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K2S", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let on = |d: f64, x: f64| {
                let p = c.place(d, x * c.layout_sign(d), 0.0_f64);
                [p.x, p.z]
            };
            // From the middle of the nearest side track of the map.
            let clear = |[x, z]: [f64; 2]| {
                let off = |&[a, b, u, v]: &[f64; 4]| {
                    let (dx, dz) = (u - a, v - b);
                    let t: f64 = (((x - a) * dx + (z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9_f64)).clamp(0.0_f64, 1.0_f64);
                    js::hypot(&[x - a - dx * t, z - b - dz * t])
                };
                yards.values().flatten().map(off).fold(f64::INFINITY, f64::min)
            };
            let all = barriers(&c, 0.0_f64, c.length);
            let one = |style: &str| -> Barrier {
                let found: Vec<&Barrier> = all.iter().filter(|r| r.style == style).collect();
                assert_eq!(found.len(), 1, "{dir:+} {style}");
                *found[0]
            };
            let (tall, sheets, curb) = (one(STYLE), one("greyTall"), one("curb"));
            for run in [tall, sheets, curb] {
                for d in js::through(run.first, run.last, 3.0_f64) {
                    let x: f64 = stands_at(&c, &run, run.side, d).0;
                    let track: f64 = clear(on(d, x));
                    if track < 2.35_f64 {
                        wrong.push(format!("{dir:+} {} {d:.0}: {track:.2} m from a side track", run.style));
                    }
                    let face: f64 = nearest_face(&c, &run, run.side, d);
                    if rails(&c, d).into_iter().any(|axis| (axis - face).abs() < 2.35_f64) {
                        wrong.push(format!("{dir:+} {} {d:.0}: {face:.2} m, beside a train", run.style));
                    }
                }
            }
            let bank = wall(&c).unwrap();
            let [from, to] = bank.reach(&c);
            for d in js::through(from, to, 2.0_f64) {
                let (x, wide) = (bank.line(&c, d), bank.width(&c, d));
                for part in [0.0_f64, 0.5_f64, 1.0_f64] {
                    let track: f64 = clear(on(d, x + bank.run.side * wide * part));
                    if track < 1.9_f64 {
                        wrong.push(format!("{dir:+} earth {d:.0}: {track:.2} m from a side track"));
                    }
                }
                let foot: f64 = stands_at(&c, &tall, tall.side, d).0;
                if d > tall.first && d < tall.last && (foot - x).abs() > 0.05_f64 {
                    wrong.push(format!("{dir:+} earth {d:.0}: {foot:.2} m and {x:.2} m"));
                }
            }
            // The sheets begin where the wall stops, and the kerb runs on beyond the slope.
            let apart: f64 = if dir > 0.0_f64 { sheets.first - tall.last } else { tall.first - sheets.last };
            if apart.abs() > 3.0_f64 {
                wrong.push(format!("{dir:+}: {apart:.1} m between the wall and the sheets"));
            }
            let b = Batch::new(&c, &Surfaces::open(), "");
            draw_yongdap_bank(&b, from - 5.0_f64, to + 5.0_f64);
            if b.finish().draws.is_empty() {
                wrong.push(format!("{dir:+}: no earth"));
            }
            let mut ends = [tall.first, tall.last].map(|d| on(d, stands_at(&c, &tall, tall.side, d).0));
            if dir < 0.0_f64 {
                ends.reverse();
            }
            println!("{dir:+} {ends:.1?} {:.0} m", tall.last - tall.first);
            ends
        });
        for i in 0..2_usize {
            let off: f64 = (ends[0][i][0] - ends[1][i][0]).hypot(ends[0][i][1] - ends[1][i][1]);
            if off > 2.5_f64 {
                wrong.push(format!("end {i}: {off:.1} m apart"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
