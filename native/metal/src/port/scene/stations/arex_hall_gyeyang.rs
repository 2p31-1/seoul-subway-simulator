//! src/scene/stations/arex-hall-gyeyang.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, sheet, title};
use super::gyeyang_yard::gyeyang_yard;
use super::arex_parts::{Point, Shed, across, along, turn_of};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::other_lines::{Beyond, Slab, Track, axis, beyond, other_roads, rise};

// Gyeyang headhouse on the plaza south of the tracks. The Incheon Line 1
// platforms lie between it and the airport railway under a second roof of
// the same height. Two drum towers with green glass heads frame a white
// curved fascia. Sizes are read from the front photographs.
const PALE: u32 = 0xe2e4e3;
const SILVER: u32 = 0xc3c9cc;
const GLASS: u32 = 0x6f9f9c;
const MIDDLE: f64 = -26.6;
const SPAN: f64 = 11.6;
const FACE: f64 = -44.;
/// The two platforms of Incheon Line 1 at one end of the station: their
/// outer edges, those along the track, and the height of its rails over ours.
/// Without that line on the map the places are estimates.
struct Pair {
    slabs: Option<[Slab; 2]>,
    lift: f64,
    middle: f64,
}
impl Pair {
    fn new(s: &Shed) -> Self {
        let c = &*s.b.course;
        let side = |left, right| beyond(c, &s.st.stop.name, &Beyond { line: "Ka", left, right }, 0.);
        let slabs = side(None, Some(Track::Down)).zip(side(Some(Track::Up), None)).map(|(p, q)| {
            // The lines run opposite ways, so either platform may be the left one.
            if p.at(s.st.d)[0] < q.at(s.st.d)[0] { [p, q] } else { [q, p] }
        });
        let near = |x: f64| {
            let roads = other_roads(c).filter(|(_, [a, z])| (*a..=*z).contains(&s.st.d)).map(|(i, _)| i);
            roads.min_by(|&i, &j| js::abs(axis(c, i, s.st.d) - x).total_cmp(&js::abs(axis(c, j, s.st.d) - x)))
        };
        let lift = slabs.as_ref().and_then(|[p, _]| near(p.at(s.st.d)[1])).map_or(0., |i| rise(c, i, s.st.d));
        Pair { slabs, lift, middle: across(s, MIDDLE) }
    }
    fn at(&self, d: f64) -> [[f64; 2]; 2] {
        let m = self.middle;
        self.slabs.as_ref().map_or([[m - SPAN, m - 3.], [m + 3., m + SPAN]], |pair| [0, 1].map(|i| pair[i].at(d)))
    }
}
/// Roof, side walls and floors of the Incheon Line 1 platforms under it.
fn incheon_platforms(s: &Shed) {
    let b = s.b;
    let pair = Pair::new(s);
    // OSM 94974929 puts the building 36 m behind and 150 m ahead of the centre
    // of this station, which is where those platforms end too.
    let (u, v) = (along(s, -36.), along(s, 150.));
    let (a, z) = (js::min(u, v), js::max(u, v));
    let f = s.f + pair.lift;
    let mid = (a + z) / 2.;
    let middle = |d: f64| {
        let [p, q] = pair.at(d);
        (p[0] + q[1]) / 2.
    };
    let span = {
        let [p, q] = pair.at(mid);
        (q[1] - p[0]) / 2.
    };
    let run = |key: Mat, points: &[Point], color: u32, tile: f64, shift: &dyn Fn(f64) -> f64| {
        let p: Vec<_> = points.iter().map(|&[x, y]| P(x, y)).collect();
        b.sweep_with(key, a, z, &p, color, tile, 3.2, Sweep { shift: Some(shift), ..Default::default() });
    };
    let arch: [Point; 13] = std::array::from_fn(|i| {
        let q = -span + 2. * span * i as f64 / 12.;
        [q, f + 3.72 + 3.35 * (1. - js::pow(q / span, 2.))]
    });
    run(Mat::BASE, &arch, SILVER, 1., &middle);
    for end in [a, z] {
        for pair in arch.windows(2) {
            let [p, q] = [pair[0], pair[1]].map(|[q, y]| b.coord(end, middle(end) + q, y));
            b.rod(Mat::PAINT, p, q, 0.16, PALE, 0.);
        }
    }
    for (i, k) in [(0, -1.), (1, 1.)] {
        let wall = |d: f64| middle(d) + k * span;
        // From the edge along the track to the wall.
        let edge = |d: f64| pair.at(d)[i][1 - i];
        let deep = |d: f64| js::abs(wall(d) - edge(d)) - 0.1;
        run(Mat::BASE, &[[0., pair.lift - 1.3], [0., f + 1.1]], PALE, 1., &wall);
        run(Mat::GLASS, &[[0., f + 1.1], [0., f + 3.2]], 0x9fcfc4, 1., &wall);
        run(Mat::BASE, &[[0., f + 3.2], [0., f + 3.8]], PALE, 1., &wall);
        for y in [1.1, 2.1, 3.2] {
            run(Mat::PAINT, &[[k * 0.06, f + y - 0.04], [k * 0.06, f + y + 0.04]], PALE, 1., &wall);
        }
        let n = js::round((z - a) / 2.9);
        for j in js::range_to(0., n) {
            let d = a + (z - a) * j / n;
            b.box_(Mat::PAINT, d, wall(d), f + 2.15, 0.13, 2.1, 0.1, PALE);
        }
        // The building runs on past the end of the platform.
        let (from, to) = pair.slabs.as_ref().map_or((a, z), |p| {
            let [u, v] = p[i].ends();
            (js::max(a, u), js::min(z, v))
        });
        let floor = [P(0., pair.lift - 0.45), P(0., f), P(k, f), P(k, pair.lift - 1.3)];
        b.sweep_with(Mat::CEMENT, from, to, &floor, 0xc5c6c2, 2., 3.2, Sweep { shift: Some(&edge), stretch: Some(&deep), ..Default::default() });
    }
}
pub fn gyeyang_hall(s: &Shed) {
    let &Shed { b, f, .. } = s;
    let x = |q: f64| across(s, q);
    let run = |key: Mat, u: f64, v: f64, points: &[Point], color: u32, tile: f64| {
        let mut p: Vec<_> = points.iter().map(|&[q, y]| P(x(q), y)).collect();
        if turn_of(s) < 0. {
            p.reverse();
        }
        b.sweep(key, u, v, &p, color, tile, 3.2);
    };
    let between = |u: f64, v: f64| {
        let (u, v) = (along(s, u), along(s, v));
        (js::min(u, v), js::max(u, v))
    };
    // The model of Incheon Line 1 brings its own platforms.
    if s.seat.is_none() {
        incheon_platforms(s);
    }
    // Lower storey under both platforms, flush with the plaza.
    let y0 = ground(s, 0., FACE - 6.);
    let deck = y0 + 4.75;
    let wing = |u: f64, v: f64| {
        let (p, q) = between(u, v);
        run(Mat::BASE, p, q, &[[FACE + 1.4, y0 - 0.6], [FACE + 1.4, deck]], 0xd6d8d6, 1.);
        run(Mat::BASE, p, q, &[[FACE + 1.4, deck + 0.02], [MIDDLE - SPAN, deck + 0.02]], 0xc3c5c3, 1.);
        for t in js::upto(u + 3., v - 1., 6.4) {
            mass(s, Mat::BASE, t, FACE + 1.36, y0 + 1.9, 0.08, 1.5, 3.1, 0x3d5559);
            for o in [-1.55, 0., 1.55] {
                mass(s, Mat::PAINT, t + o, FACE + 1.32, y0 + 1.9, 0.08, 1.5, 0.08, PALE);
            }
        }
    };
    wing(-36., -10.6);
    wing(10.6, 36.);
    // Rounded aluminium canopy along the whole front.
    let lip = [
        [FACE + 1.6, deck + 0.35],
        [FACE - 4.6, deck + 0.35],
        [FACE - 5.2, deck + 0.24],
        [FACE - 5.45, deck - 0.05],
        [FACE - 5.2, deck - 0.34],
        [FACE - 4.6, deck - 0.45],
        [FACE + 1.6, deck - 0.45],
    ];
    let (near, far) = between(-36.5, 36.5);
    run(Mat::BASE, near, far, &lip, SILVER, 1.);
    for t in [-36.5, 36.5] {
        panel(
            s,
            Mat::BASE,
            [t, lip[0][0], deck + 0.35],
            [t, FACE - 4.9, deck + 0.3],
            [t, FACE - 4.9, deck - 0.4],
            [t, lip[0][0], deck - 0.45],
            SILVER,
        );
    }
    // Doors between broad round columns.
    front(s, -10.4, 10.4, FACE + 2.6, y0, deck - 0.45, 1.3, 0x587876, 0x6d7577);
    for t in [-10.5, 10.5] {
        panel(s, Mat::BASE, [t, FACE + 2.6, y0], [t, FACE - 0.8, y0], [t, FACE - 0.8, deck - 0.4], [t, FACE + 2.6, deck - 0.4], 0xd6d8d6);
    }
    for t in [-4., 4.] {
        pillar(s, Mat::PAINT, t, FACE - 2.4, y0 - 0.2, deck - 0.4, 0.72, PALE);
    }
    mass(s, Mat::BASE, 0., FACE - 1.8, y0 - 0.13, 9.4, 0.3, 40., 0xb4b1aa);
    // Glass front with a shallow curve, then the hanging white fascia.
    let crown = f + 9.1;
    let drop = |t: f64| f + 5.4 - 1.5 * (1. - js::pow(t / 15., 2.));
    let bow = |t: f64| FACE - 1.7 * (1. - js::pow(t / 15., 2.));
    let n = 10.;
    for i in js::range(0., n) {
        let t = -15. + 3. * i;
        let u = t + 3.;
        panel(s, Mat::GLASS, [t, FACE, deck + 0.35], [u, FACE, deck + 0.35], [u, FACE, f + 5.5], [t, FACE, f + 5.5], GLASS);
        mass(s, Mat::PAINT, t, FACE - 0.04, (deck + f + 5.5) / 2., 0.12, f + 5.1 - deck, 0.09, 0xd2dad9);
        let at = |t: f64, y: f64| [t, bow(t), y];
        panel(s, Mat::BASE, at(t, drop(t)), at(u, drop(u)), at(u, crown), at(t, crown), PALE);
        panel(s, Mat::BASE, at(t, drop(t)), at(u, drop(u)), [u, FACE + 0.3, drop(u)], [t, FACE + 0.3, drop(t)], 0xb9bebf);
        for j in (0..4).map(f64::from) {
            let o = t + j * 0.75;
            bar(s, [o, bow(o) - 0.02, drop(o)], [o, bow(o) - 0.02, crown], 0.022, 0xb8bec0);
        }
    }
    for y in js::upto(deck + 1.6, f + 4.6, 1.25) {
        mass(s, Mat::PAINT, 0., FACE - 0.04, y, 0.12, 0.07, 30., 0xd2dad9);
    }
    // Flat roof of the hall over the Incheon platforms.
    sheet(
        s,
        Mat::BASE,
        n,
        2.,
        |i, j| {
            let t = -15. + 3. * i;
            [t, if j > 0. { if j > 1. { MIDDLE + 3. } else { FACE + 3. } } else { bow(t) }, crown + 0.05]
        },
        0xb7bdbf,
    );
    for t in [-15., 15.] {
        panel(s, Mat::BASE, [t, FACE, f + 3.], [t, MIDDLE + 3., f + 6.], [t, MIDDLE + 3., crown], [t, FACE, crown], 0xd3d6d6);
    }
    panel(
        s,
        Mat::BASE,
        [-15., MIDDLE + 3., f + 6.],
        [15., MIDDLE + 3., f + 6.],
        [15., MIDDLE + 3., crown],
        [-15., MIDDLE + 3., crown],
        0xd3d6d6,
    );
    // Glass pyramid over the middle of the hall.
    let tip = [0., FACE + 7., crown + 2.6];
    let q0 = FACE + 2.4;
    let q1 = FACE + 11.6;
    for [[a, b], [c, d]] in [[[-5., q0], [5., q0]], [[5., q0], [5., q1]], [[5., q1], [-5., q1]], [[-5., q1], [-5., q0]]] {
        panel(s, Mat::GLASS, [a, b, crown], [c, d, crown], tip, tip, 0x7fb0a8);
        bar(s, [a, b, crown], tip, 0.07, PALE);
    }
    for k in [-1., 1.] {
        let t = k * 17.6;
        let q = FACE - 0.6;
        pillar(s, Mat::PAINT, t, q, deck + 0.2, f + 5.2, 2.45, 0xdadddd);
        for y in [deck + 2.6, f + 1., f + 3.2, f + 5.1] {
            pillar(s, Mat::PAINT, t, q, y, y + 0.06, 2.47, 0x9aa1a3);
        }
        pillar(s, Mat::PAINT, t, q, f + 5.2, f + 10.2, 2.2, 0x5d9d92);
        for y in [5.2, 6.45, 7.7, 8.95, 10.2] {
            pillar(s, Mat::PAINT, t, q, f + y - 0.06, f + y + 0.06, 2.26, 0xd6e2df);
        }
        for i in (0..12).map(f64::from) {
            let w = i * PI / 6.;
            mass(s, Mat::PAINT, t + js::sin(w) * 2.22, q + js::cos(w) * 2.22, f + 7.7, 0.09, 5., 0.09, 0xd6e2df);
        }
        // Upswept wing outside each tower.
        panel(
            s,
            Mat::BASE,
            [k * 19.6, FACE, f + 7.2],
            [k * 25.4, FACE - 0.6, f + 9.4],
            [k * 25.4, FACE + 7., f + 9.4],
            [k * 19.6, FACE + 8., f + 7.2],
            0xb9bfc1,
        );
        panel(
            s,
            Mat::BASE,
            [k * 19.6, FACE, f + 9.2],
            [k * 25.4, FACE - 0.6, f + 9.7],
            [k * 25.4, FACE + 7., f + 9.7],
            [k * 19.6, FACE + 8., f + 9.2],
            SILVER,
        );
        panel(
            s,
            Mat::BASE,
            [k * 19.6, FACE, f + 7.2],
            [k * 25.4, FACE - 0.6, f + 9.4],
            [k * 25.4, FACE - 0.6, f + 9.7],
            [k * 19.6, FACE, f + 9.2],
            PALE,
        );
        mass(s, Mat::BASE, k * 21.4, FACE + 4., f + 5., 7., 5.4, 3.6, 0xd6d8d6);
        // Fat silver tube above the ribbon windows of the platform wall.
        let u = k * 20.;
        let v = if k < 0. { -36. } else if s.seat.is_some() { 36.5 } else { 150. };
        let (p, q) = between(u, v);
        b.pipe(Mat::BASE, p, q, x(MIDDLE - SPAN - 0.35), f + 3.65, 0.62, SILVER);
    }
    gyeyang_yard(s, y0 + 0.02);
    if s.seat.is_none() {
        title(s, 0., bow(0.) - 0.05, f + 7.05, 12.5, -1.);
    }
}
