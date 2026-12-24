//! src/scene/arex-west.ts
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::scene::catenary::{aerial, support, supports};
use crate::scene::geometry::*;
use crate::scene::rail_ground::{PierSite, rail_abutment, rail_crosshead, rail_foot, rail_pier_site};
use crate::scene::turnout::rail_centre;
use crate::scene::yard_joins::join_openings;
use crate::seoul::track_spacing::spacing;

// Distances and offsets projected onto the airport-bound OSM alignment from
// A04. Map the same observations onto the two slightly different running lengths.
#[derive(Clone, Copy)]
struct Section {
    dmc: f64,
    scale: f64,
}
impl Section {
    fn at(&self, t: f64) -> f64 {
        self.dmc + t * self.scale
    }
    fn metres(&self, d: f64) -> f64 {
        (d - self.dmc) / self.scale
    }
}
fn section(c: &Course) -> Option<Section> {
    if c.line.code != "Ke" {
        return None;
    }
    let stop = |i: usize| c.stations.get(if c.dir == 1. { i } else { c.stations.len().checked_sub(1 + i)? });
    let (dmc, magok) = (stop(3)?, stop(4)?);
    (dmc.stop.code == "A04").then(|| Section { dmc: dmc.d, scale: (magok.d - dmc.d) / 8546. })
}

// Susaek connector. The two bores surface separately, flanking the running
// tracks. OSM ways 786503037/8/41–44, 330317137/180. Offsets are relative
// to the nearest through rail centre, measured outwards.
type Row = &'static [[f64; 2]];
static SOUTH: Row = &[
    [2896., 10.3],
    [2932., 12.],
    [2967., 12.8],
    [3037., 12.1],
    [3077., 11.3],
    [3119., 10.],
    [3163., 8.5],
    [3176., 8.5],
    [3210., 7.1],
    [3247., 5.5],
    [3295., 4.],
    [3345., 1.],
    [3372., 0.],
];

static NORTH: Row = &[
    [2849., 14.],
    [2876., 11.5],
    [2910., 10.3],
    [2991., 10.4],
    [3035., 10.6],
    [3078., 10.1],
    [3119., 9.2],
    [3176., 7.9],
    [3210., 6.9],
    [3247., 4.6],
    [3295., 1.4],
    [3345., 0.5],
    [3371., 0.],
];

fn offset(row: Row, t: f64) -> f64 {
    if t <= row[0][0] {
        return row[0][1];
    }
    for &[[a, x], [z, y]] in row.array_windows() {
        if t <= z {
            return mix(x, y, (t - a) / (z - a));
        }
    }
    0.
}

fn axis(c: &Course, d: f64, t: f64, row: Row) -> f64 {
    let side = if std::ptr::eq(row, SOUTH) { -c.dir } else { c.dir };
    (if side > 0. { spacing(c, d) } else { 0. }) + side * offset(row, t)
}

pub fn susaek_rails(c: &Course, d: f64) -> Vec<f64> {
    let Some(t) = section(c).map(|s| s.metres(d)) else { return vec![] };
    if t < 2849. || t > 3372. {
        return vec![];
    }
    let mut out = vec![];
    for row in [SOUTH, NORTH] {
        if t >= row[0][0] && t <= row[row.len() - 1][0] {
            out.push(axis(c, d, t, row));
        }
    }
    out
}

fn connection(b: &Batch, a: f64, z: f64, s: Section, row: Row) {
    let c = &b.course;
    let from = s.at(row[0][0]);
    let to = s.at(row[row.len() - 1][0]);
    let start = js::max(a, js::min(from, to));
    let end = js::min(z, js::max(from, to));
    if start >= end {
        return;
    }
    let x = |d: f64| axis(c, d, s.metres(d), row);
    // Short, recessed mouths beside the main line. The dark lining lies
    // behind the portal, clear of the parallel main line in either direction.
    if from >= a && from < z {
        let q = x(from);
        let back = from - c.dir * 3.;
        b.box_(Mat::RUBBER, back, q, 2.75, 5.38, 7., 0.16, 0x111518);
        for sign in [-1., 1.] {
            b.box_(Mat::CEMENT, from - c.dir * 1.5, q + sign * 2.81, 2.54, 0.54, 7.6, 3.4, 0xb1b2ad);
            b.box_(Mat::PAINT, from + c.dir * 0.24, q + sign * 2.8, 2.2, 0.37, 0.47, 0.1, 0xe4c444);
        }
        b.box_(Mat::CEMENT, from - c.dir * 1.5, q, 6.45, 6.16, 0.74, 3.4, 0xbebeb4);
        b.box_(Mat::BASE, from - c.dir * 1.5, q, -0.29, 5.36, 0.48, 3.4, 0x4c4844);
    }
    // Sink the shoulder under the adjoining ballast at the switch. Existing
    // sleepers and clips serve both alignments in the last part of the merge.
    b.sweep_with(
        Mat::STONE,
        start,
        end,
        &[P(-1.83, -0.46), P(-1.32, -0.28), P(1.32, -0.28), P(1.83, -0.46)],
        0x9d9588,
        1.7,
        2.,
        Sweep { shift: Some(&x), ..Sweep::default() },
    );
    let g = rail_centre(c.line.train.gauge);
    for q in [-g, g] {
        b.sweep_with(
            Mat::STEEL,
            start,
            end,
            &[P(q - 0.058, -0.15), P(q - 0.032, -0.02), P(q + 0.032, -0.02), P(q + 0.058, -0.15)],
            0x795542,
            1.,
            1.8,
            Sweep { shift: Some(&x), banked: true, ..Sweep::default() },
        );
        b.sweep_with(
            Mat::CHROME,
            start,
            end,
            &[P(q - 0.0335, -0.013), P(q - 0.032, 0.), P(q + 0.032, 0.), P(q + 0.0335, -0.013)],
            0xc9cdce,
            1.,
            1.8,
            Sweep { shift: Some(&x), banked: true, ..Sweep::default() },
        );
    }
    for d in js::upto((start / 0.625).ceil() * 0.625, end, 0.625) {
        let dist = offset(row, s.metres(d));
        if dist < 0.14 {
            continue;
        }
        let width = js::min(2.47, dist);
        let side = if std::ptr::eq(row, SOUTH) { -c.dir } else { c.dir };
        b.box_r(
            Mat::SLEEPER,
            d,
            x(d) + side * (2.47 - width) * 0.5,
            -0.214,
            width,
            0.12,
            0.241,
            0x908e86,
            0.,
            0.,
            b.frame(d).roll * c.layout_sign(d),
        );
    }
    aerial(b, start, end, &x);
}

// Open track and the short underpass are separated by OSM 484938579/566.
// OSM bridge ways 1078962699/703, 484938587/561/538/518/499, 484898234.
// The two Susaek spans end on opposite sides of the short formation
// shared with the connectors (1011917964, 1011917965).
static DECKS: Row =
    &[[2051., 2093.], [2202., 2226.], [2268., 2575.], [2732., 3110.], [3137., 3390.], [3487., 3678.], [3879., 4060.], [4210., 4397.]];

fn deck_at(t: f64) -> Option<[f64; 2]> {
    DECKS.iter().copied().find(|[u, v]| t >= *u && t < *v)
}

pub fn arex_west_cuts(c: &Course) -> Vec<f64> {
    section(c).map_or(vec![], |s| DECKS.iter().flatten().map(|t| s.at(*t)).collect())
}

// This stretch lies open on low decks, without the retaining walls of way.rs.
pub fn arex_west_at(c: &Course, d: f64) -> bool {
    section(c).is_some_and(|s| (1600. ..=7600.).contains(&s.metres(d)))
}

// The change from open fencing to grey noise panels beside the connector
// is estimated from https://www.youtube.com/watch?v=JE5gdh1exTA&t=35s
pub fn arex_west(b: &Batch, a: f64, z: f64) -> bool {
    let c = &b.course;
    let mid = (a + z) / 2.;
    let Some(s) = section(c) else { return false };
    if c.tunnel(mid) || !arex_west_at(c, mid) {
        return false;
    }
    if c.track.water.iter().flatten().any(|[u, v]| mid >= *u && mid < *v) {
        return false;
    }
    for row in [NORTH, SOUTH] {
        connection(b, a, z, s, row);
    }
    let edge = |d: f64, side: f64| {
        let row = if side == c.dir { NORTH } else { SOUTH };
        let t = s.metres(d);
        // The wing wall opens before the mouth of each connecting tunnel.
        let extra = offset(row, t) * smoothstep(row[0][0] - 82., row[0][0] - 8., t);
        (if side < 0. { 0. } else { spacing(c, d) }) + side * (extra + 3.18)
    };
    // Gravel in the widening space between the two pairs of tracks, with a
    // covered cable trough beside each running rail. Taper before the points.
    for side in [-1., 1.] {
        let row = if side == c.dir { NORTH } else { SOUTH };
        let origin = |d: f64| if side < 0. { 0. } else { spacing(c, d) };
        let from = s.at(row[0][0]);
        let to = s.at(if std::ptr::eq(row, SOUTH) { 3295. } else { 3250. });
        let start = js::max(a, js::min(from, to));
        let end = js::min(z, js::max(from, to));
        if start >= end {
            continue;
        }
        let width = |d: f64| js::max(0., offset(row, s.metres(d)) * 0.5 - 1.54);
        b.sweep_with(
            Mat::STONE,
            start,
            end,
            &[P(-1., -0.352), P(-0.84, -0.315), P(0.84, -0.315), P(1., -0.352)],
            0x958c7e,
            1.8,
            2.,
            Sweep { shift: Some(&|d| origin(d) + side * offset(row, s.metres(d)) * 0.5), stretch: Some(&width), ..Sweep::default() },
        );
        let line = |d: f64| origin(d) + side * 2.22;
        b.sweep_with(
            Mat::CEMENT,
            start,
            end,
            &[P(-0.22, -0.37), P(-0.22, -0.2), P(0.22, -0.2), P(0.22, -0.37)],
            0xa8a6a0,
            1.2,
            2.,
            Sweep { shift: Some(&line), ..Sweep::default() },
        );
        for d in js::upto((start / 2.).ceil() * 2., end, 2.) {
            b.box_(Mat::STEEL, d, line(d), -0.19, 0.43, 0.018, 0.046, 0x605f58);
        }
    }
    // Leave the edge open where a siding runs in.
    let openings = [-1., 1.].map(|side| join_openings(c, a, z, side));
    let n = ((z - a) / 3.).ceil();
    for i in js::range(0., n) {
        let d = a + (z - a) * (i + 0.5) / n;
        let step = (z - a) / n;
        let t = s.metres(d);
        let lo = edge(d, -1.);
        let hi = edge(d, 1.);
        let x = (lo + hi) / 2.;
        // Slab and deep web under the tracks. The earth approach is retained at
        // the two ends, leaving an open view across the Susaek yard in between.
        let mouth = js::max(1. - smoothstep(1695., 1940., t), smoothstep(7280., 7530., t));
        let height = js::max(0.76, 6.06 * mouth);
        b.box_(Mat::CEMENT, d, x, -0.91, hi - lo + 0.78, 1.09, step + 0.39, 0xa4a399);
        for side in [-1., 1.] {
            if openings[if side < 0. { 0 } else { 1 }].iter().any(|&[p, q]| d > p && d < q) {
                continue;
            }
            let at = if side < 0. { lo } else { hi };
            let delta = edge(d + step / 2., side) - edge(d - step / 2., side);
            let yaw = -js::atan2(delta, step);
            let len = js::hypot(&[delta, step]) + 0.05;
            b.box_r(Mat::CEMENT, d, at, (height - 1.34) / 2., 0.28, height + 1.34, len, 0xb8b9b1, yaw, 0., 0.);
            if deck_at(t).is_none() {
                let foot = js::min(-1.52, rail_foot(c, d, at, -10., 0.42 + delta.abs(), len + 0.12));
                b.box_r(Mat::CEMENT, d, at, (foot - 1.26) / 2., 0.42, -1.26 - foot, len + 0.12, 0xa4a399, yaw, 0., 0.);
            }
            b.box_r(Mat::STEEL, d, at, height, 0.34, 0.095, len, 0x828b87, yaw, 0., 0.);
            if t >= 2770. && t < 3490. {
                b.box_r(Mat::BASE, d, at, 1.68, 0.138, 1.84, len, 0x98a09c, yaw, 0., 0.);
                for y in [1.2, 1.65, 2.1, 2.56] {
                    b.box_r(Mat::STEEL, d, at, y, 0.179, 0.043, len, 0x767e7d, yaw, 0., 0.);
                }
                b.box_r(Mat::STEEL, d, at, 1.7, 0.21, 2.05, 0.124, 0xc0c5c0, yaw, 0., 0.);
            } else {
                b.box_(Mat::STEEL, d, at, height + 0.23, 0.074, 0.5, 0.075, 0x989d9a);
                b.box_r(Mat::STEEL, d, at, height + 0.46, 0.068, 0.063, len, 0x848d8c, yaw, 0., 0.);
            }
        }
    }
    supports(a, z, |d, _| {
        let mut rails = vec![0., spacing(c, d)];
        rails.extend(susaek_rails(c, d));
        support(b, d, &rails, js::min_of(rails.iter().copied()) - 2.54, js::max_of(rails.iter().copied()) + 2.54);
    });
    let centre = |d: f64| (edge(d, -1.) + edge(d, 1.)) * 0.5;
    if let Some(run) = deck_at(s.metres(mid)) {
        for d in [a, z] {
            if run.iter().any(|t| s.at(*t) == d) {
                rail_abutment(b, d, centre(d), edge(d, 1.) - edge(d, -1.) + 0.42, false);
            }
        }
    }
    supports(a - 12., z + 12., |at, _| {
        let Some(deck) = deck_at(s.metres(at)) else { return };
        if deck[1] - deck[0] < 30. {
            return;
        }
        let Some(PierSite { d, posts }) = rail_pier_site(c, at, &centre, &[0.]) else { return };
        if d < a || d >= z || deck_at(s.metres(d)) != Some(deck) {
            return;
        }
        let x = centre(d);
        let left = js::min(edge(d, -1.), x + posts[0] - 1.48);
        let right = js::max(edge(d, 1.), x + posts[posts.len() - 1] + 1.48);
        let top = rail_crosshead(b, d, (left + right) / 2., -1.435, right - left, 0.99, 1.61, 0xa2a29c) + 0.09;
        for offset in posts.iter().copied() {
            let foot = js::min(top - 0.52, rail_foot(c, d, x + offset, -11.865, 2.14, 1.6));
            b.box_(Mat::COLUMN, d, x + offset, (foot + top) / 2., 2.14, top - foot, 1.6, 0x95958c);
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::gyeongwon_yard::fixture::{chunks, course, sample};

    #[test]
    fn same_as_web() {
        check("scene/arex-west", |_, input| {
            let c = course(input);
            let a = c.stations.iter().find(|s| s.stop.code == "A04").unwrap().d;
            let z = a + c.dir * 7700.;
            let (lo, hi) = (js::min(a, z), js::max(a, z));
            let cuts = arex_west_cuts(&c);
            let mut flags: Vec<Value> = vec![];
            let mut d = lo;
            while d <= hi {
                chunks(&c, d, d + 0.01, 0.02, |b, a, z| flags.push(arex_west(b, a, z).into()));
                d += 60.;
            }
            let split = (0..6).map(|i| {
                if i % 2 == 1 {
                    return Value::Null;
                }
                let (d, e) = (cuts[i], cuts[i + 1]);
                chunks(&c, d, e, (e - d).abs(), |b, a, z| {
                    arex_west(b, a, z);
                })
            });
            Value::object([
                ("cuts", cuts.clone().into()),
                ("rails", sample(lo, hi, 11.3, |d| susaek_rails(&c, d).into())),
                ("flags", flags.into()),
                (
                    "track",
                    chunks(&c, lo + 1400., hi, 120., |b, a, z| {
                        arex_west(b, a, z);
                    }),
                ),
                ("split", split.collect::<Vec<_>>().into()),
            ])
        });
    }
}
