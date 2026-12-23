//! src/scene/stations/ui-tunnel.ts
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js::{self, PI};
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::catenary_types::number;
use crate::scene::geometry::*;
use crate::scene::goldline_tunnel::spill_skin;
use crate::scene::tunnel_links::{TIMBER, TunnelLink, draw_link};
use crate::scene::way::{Proportions, gap_at, proportions};
use std::sync::{Arc, OnceLock};

// Ui-Sinseol Line running tunnels, from a full cab ride listed in
// docs/seoul-station-survey.md. Two shield bores run from Sinseol-dong to a
// point just past the middle of Samyang–Hwagye. North of it, and around the
// stations and ventilation shafts, the line is a box with close wall piers.
// Fractions come from the running time between stations. Sizes are estimates
// against the 2.65 m wide cars.
/// Fractions of the shafts, and of the end of the bores where they stop
/// between the stations. The key is the lower number of the pair.
fn pair(code: f64) -> Option<(&'static [f64], Option<f64>)> {
    Some(match code as i32 {
        114 => (&[], Some(0.55)),
        115 => (&[0.45], None),
        116 => (&[0.35], None),
        118 => (&[0.6], None),
        117 | 119..=121 => (&[], None),
        _ => return None,
    })
}
const THROAT: f64 = 60.;
const SEPARATION: f64 = 7.2;
const SHAFT: f64 = 14.;
/// Halls without piers, in metres past the platform end. `south` is the end
/// towards Sinseol-dong. A crossover fills each of the three long ones: it
/// leaves the Bukhansan Ui road at its far end and meets the other road next to
/// the platform (cab frames at 39, 1278 and 1383 s). Sinseol-dong opens into
/// one vault over both roads, up to the bores. North of Solbat Park a short
/// stub ends at a wall on the right (1329 to 1335 s).
struct Hall {
    code: f64,
    south: bool,
    end: f64,
    /// Near and far end of the crossover.
    link: Option<[f64; 2]>,
    vault: Option<f64>,
    /// Toe and end wall.
    stub: Option<[f64; 2]>,
}
const HALLS: [Hall; 4] = [
    Hall { code: 122., south: false, end: 90., link: Some([4., 42.]), vault: Some(12.), stub: None },
    Hall { code: 111., south: true, end: 155., link: Some([112., 150.]), vault: None, stub: None },
    Hall { code: 111., south: false, end: 22., link: None, vault: None, stub: Some([4., 36.]) },
    Hall { code: 110., south: true, end: 42., link: Some([4., 38.]), vault: None, stub: None },
];
const RECESS: f64 = 3.3;
const SPRING: f64 = 2.4;
const RISE: f64 = 2.9;
fn code(s: &Platform) -> f64 {
    number(&s.stop.code[1..])
}
struct Room {
    a: f64,
    z: f64,
    /// Station centre, half length of its platform and direction out of it.
    from: [f64; 3],
    hall: &'static Hall,
}
impl Room {
    fn at(&self, u: f64) -> f64 {
        let [d, half, way] = self.from;
        d + way * (half + u)
    }
}
struct Rooms(Vec<Room>);
fn rooms(c: &Course) -> &[Room] {
    let find = || {
        if c.line.code != "Kl" {
            return Rooms(vec![]);
        }
        let rising = code(&c.stations[c.stations.len() - 1]) > code(&c.stations[0]);
        let room = |hall: &'static Hall| {
            let st = c.stations.iter().find(|s| code(s) == hall.code)?;
            let mut room = Room { a: 0., z: 0., from: [st.d, st.half, if hall.south == rising { 1. } else { -1. }], hall };
            let (p, q) = (room.at(0.), room.at(hall.end));
            (room.a, room.z) = (js::min(p, q), js::max(p, q));
            Some(room)
        };
        Rooms(HALLS.iter().filter_map(room).collect())
    };
    &c.memo.peek(find).0
}
/// The Bukhansan Ui road, and the side of it that faces the wall.
fn up_road(c: &Course, d: f64) -> f64 {
    if c.dir < 0. { 0. } else { gap_at(c, d) }
}
fn up_wall(c: &Course) -> f64 {
    if c.dir < 0. { -1. } else { 1. }
}
fn between(d: f64, p: f64, q: f64) -> bool {
    d >= js::min(p, q) && d < js::max(p, q)
}
fn vaulted(c: &Course, d: f64) -> bool {
    rooms(c).iter().any(|r| r.hall.vault.is_some_and(|u| between(d, r.at(u), r.at(r.hall.end))))
}
fn recessed(c: &Course, d: f64) -> bool {
    rooms(c).iter().any(|r| r.hall.stub.is_some_and(|[_, wall]| between(d, r.at(0.), r.at(wall))))
}
/// Places where the lining changes, apart from the mouths of the bores.
fn steps(c: &Course) -> impl Iterator<Item = f64> {
    rooms(c).iter().flat_map(|r| [r.hall.vault, r.hall.stub.map(|s| s[1])].into_iter().flatten().map(|u| r.at(u)))
}

/// Turnouts, the stub and the walls that close the halls.
pub fn ui_points(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kl" {
        return;
    }
    let up = |d: f64| up_road(c, d);
    let down = |d: f64| gap_at(c, d) - up_road(c, d);
    let wall = up_wall(c);
    let Proportions { roof, side, .. } = proportions(c);
    let ease = |d: f64, start: f64, end: f64| smoothstep(0., 1., js::min(1., js::max(0., (d - start) / (end - start))));
    for room in rooms(c) {
        if let Some(link) = room.hall.link {
            let [end, start] = link.map(|u| room.at(u));
            let link = TunnelLink {
                start,
                end,
                main: Box::new(up),
                other: Box::new(down),
                axis: Box::new(move |d| up(d) + (down(d) - up(d)) * ease(d, start, end)),
                low: js::min(start, end),
                high: js::max(start, end),
            };
            draw_link(b, a, z, &link, false, TIMBER);
        }
        if let Some(stub) = room.hall.stub {
            let [start, stop] = stub.map(|u| room.at(u));
            let way = js::sign(stop - start);
            let end = start + way * 24.;
            let other = move |d: f64| up(d) + wall * RECESS;
            let tail = stop + way * 1.5;
            let link = TunnelLink {
                start,
                end,
                main: Box::new(up),
                other: Box::new(other),
                axis: Box::new(move |d| up(d) + wall * RECESS * ease(d, start, end)),
                low: js::min(start, tail),
                high: js::max(start, tail),
            };
            draw_link(b, a, z, &link, true, TIMBER);
            if stop >= a && stop < z {
                let x = other(stop);
                b.box_(Mat::CEMENT, stop + way * 0.15, x + wall * (side - RECESS / 2.), roof / 2. - 0.2, RECESS, roof + 0.4, 0.3, 0x9b9992);
                for q in [-0.72, 0.72] {
                    b.box_(Mat::STEEL, stop - way * 1.1, x + q, 0.2, 0.16, 1.1, 0.2, 0x55585a);
                }
                b.box_(Mat::STEEL, stop - way * 1.25, x, 0.66, 2.1, 0.3, 0.16, 0xb4302a);
            }
        }
        let Some(d) = room.hall.vault.map(|u| room.at(u)).filter(|&d| d >= a && d < z) else { continue };
        let half = gap_at(c, d) / 2. + side;
        let mut face = Shape::new();
        face.move_to(-half, roof);
        face.line_to(half, roof);
        face.line_to(half, SPRING + RISE + 0.3);
        face.line_to(-half, SPRING + RISE + 0.3);
        face.close_path();
        let face = ExtrudeGeometry(&face, Extrude { depth: 0.3, bevel_enabled: false, ..Default::default() }).translate(0., 0., -0.15);
        b.place(&Arc::new(face), Mat::CEMENT, d, gap_at(c, d) / 2., 0., 1., 1., 1., 0x8d8b85);
    }
}
struct Bore {
    from: f64,
    to: f64,
    bores: Vec<[f64; 2]>,
}
struct Plan(Vec<Bore>);
fn plan(c: &Course) -> &[Bore] {
    &c.memo.peek(|| Plan(if c.line.code == "Kl" { c.stations.windows(2).filter_map(|w| bore(&w[0], &w[1])).collect() } else { vec![] })).0
}
fn bore(p: &Platform, q: &Platform) -> Option<Bore> {
    let (shafts, end) = pair(js::min(code(p), code(q)))?;
    // Fractions are measured from the southern station of the pair.
    let south = code(p) > code(q);
    let vault = |s: &Platform| {
        let hall = HALLS.iter().find(|h| h.vault.is_some() && h.code == code(s));
        s.half + hall.map_or(0., |hall| hall.end - THROAT)
    };
    let from = p.d + vault(p);
    let to = q.d - vault(q);
    let at = |t: f64| if south { p.d + (q.d - p.d) * t } else { q.d - (q.d - p.d) * t };
    let mut a = from + THROAT;
    let mut z = to - THROAT;
    if let Some(end) = end {
        if south {
            z = js::min(z, at(end));
        } else {
            a = js::max(a, at(end));
        }
    }
    if z - a < 40. {
        return None;
    }
    let mut bores = vec![];
    let mut start = a;
    // No pair has two shafts, so their order needs no sorting.
    for &t in shafts {
        let d = at(t);
        bores.push([start, d - SHAFT]);
        start = d + SHAFT;
    }
    bores.push([start, z]);
    Some(Bore { from: a - THROAT, to: z + THROAT, bores })
}
pub fn ui_bore(c: &Course, d: f64) -> bool {
    plan(c).iter().any(|p| p.bores.iter().any(|&[a, z]| d >= a && d < z))
}
/// Every mouth of a bore, with the direction that leads into it.
pub fn ui_mouths(c: &Course) -> impl Iterator<Item = (f64, f64)> {
    plan(c).iter().flat_map(|p| p.bores.iter().flat_map(|&[a, z]| [(a, 1.), (z, -1.)]))
}
/// The tracks part before the bores, which need ground between them.
pub fn ui_spacing(c: &Course, d: f64, base: f64) -> f64 {
    let Some(p) = plan(c).iter().find(|v| v.from < d && d < v.to) else { return base };
    base + (SEPARATION - base) * smoothstep(p.from, p.from + THROAT, d) * (1. - smoothstep(p.to - THROAT, p.to, d))
}

/// Free half-width of a bore at a height above the rails.
pub fn ui_reach(y: f64) -> f64 {
    let (r, cy) = (2.85, 2.1);
    js::sqrt(js::max(0., r * r - js::pow(y - cy, 2.)))
}
fn ring(tube_r: f64, cy: f64) -> &'static Arc<Geometry> {
    static RING: OnceLock<Arc<Geometry>> = OnceLock::new();
    RING.get_or_init(|| {
        let half = SEPARATION / 2.;
        let q = js::acos((cy + 0.45) / tube_r);
        let mut face = Shape::new();
        face.move_to(-half, -0.45);
        face.absarc(0., cy, tube_r, -PI / 2. - q, -PI / 2. + q, true);
        face.line_to(half, -0.45);
        face.line_to(half, 5.6);
        face.line_to(-half, 5.6);
        face.close_path();
        let options = Extrude { depth: 0.5, curve_segments: 24, bevel_enabled: false, ..Default::default() };
        Arc::new(ExtrudeGeometry(&face, options).translate(0., 0., -0.25).bound())
    })
}
pub fn ui_mouth(b: &Batch, d: f64, into: f64) {
    let Proportions { tube_r, cy, .. } = proportions(&b.course);
    let ring = ring(tube_r, cy);
    for x in [0., SEPARATION] {
        b.place(ring, Mat::CEMENT, d, x, 0., 1., 1., 1., 0x89897f);
    }
    b.box_(Mat::RUBBER, d + into * 0.5, SEPARATION, cy, tube_r * 2., tube_r * 2., 0.1, 0x08090a);
    // Steps from the box floor up to the walkway.
    for i in js::range(0., 4.) {
        b.box_(Mat::STEEL, d - into * (0.42 + 0.28 * (3. - i)), 2.1, 0.02 + 0.2 * i, 0.62, 0.05, 0.28, 0x8d9191);
    }
}
fn repeat(a: f64, z: f64, pitch: f64, offset: f64, draw: impl Fn(f64)) {
    for i in js::upto(js::ceil((a - offset) / pitch), f64::INFINITY, 1.).take_while(|i| i * pitch + offset < z - 1e-5) {
        draw(i * pitch + offset);
    }
}
pub fn ui_tunnel(b: &Batch, a: f64, z: f64, tube: bool) {
    let mut cuts = vec![a];
    cuts.extend(steps(&b.course).filter(|&d| d > a && d < z));
    js::sort_by(&mut cuts, |p, q| p - q);
    cuts.push(z);
    for pair in cuts.windows(2) {
        stretch(b, pair[0], pair[1], tube);
    }
}
fn stretch(b: &Batch, a: f64, z: f64, tube: bool) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let vault = !tube && vaulted(c, mid);
    // The wall steps back beside the stub.
    let back = if !tube && recessed(c, mid) { RECESS } else { 0. };
    let wide = |s: f64| if s == up_wall(c) { back } else { 0. };
    let Proportions { roof, side, tube_r, cy, .. } = proportions(c);
    let gap = |d: f64| gap_at(c, d);
    let glow = |d: f64, _x: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / 12.);
        (1.05 + 1.5 * pool * pool) * (0.62 + 0.38 * js::min(1., js::max(0., y) / 1.5))
    };
    // Lamps every 12 m on both walls light the lining all the way ahead.
    let shine = |d: f64, _x: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (d - 1.25) / 12.);
        (0.08 + 0.2 * pool * pool) * (0.4 + 0.6 * js::min(1., js::max(0., y) / 2.4))
    };
    let skin = |line: &[ProfilePoint], y0: f64| -> Vec<ProfilePoint> {
        line.iter().map(|&[x, y, _]| P(x * 0.982, if y > y0 { y0 + (y - y0) * 0.982 } else { y })).collect()
    };
    let bench = -1.86;
    let shelf = 1.;
    if tube {
        let profile: Vec<_> = js::range_to(0., 24.)
            .map(|i| {
                let t = PI * (1.32 - 1.64 * i / 24.);
                P(tube_r * js::cos(t), cy + tube_r * js::sin(t))
            })
            .collect();
        b.sweep_with(Mat::LINER, a, z, &profile, 0xb8b6b0, 4.8, 1.5, Sweep { lum: Some(&glow), ..Sweep::default() });
        b.sweep_with(spill_skin(b), a, z, &skin(&profile, cy), 0xd8dcd8, 4.8, 3., Sweep { lum: Some(&shine), ..Sweep::default() });
        b.sweep(Mat::BED, a, z, &[P(-2., -0.38), P(2., -0.38)], 0x4a4a4c, 3., 1.5);
        // Segment rings catch the lamps all the way down the bore.
        let joint = profile.iter().map(|&[x, y, _]| P(x * 0.995, cy + (y - cy) * 0.995)).collect::<Vec<_>>();
        repeat(a, z - 0.04, 1.5, 0., |d| b.sweep(Mat::BASE, d, d + 0.035, &joint, 0x6f6f6c, 1., 1.5));
        // Walkway towards the other bore, with a galvanised railing.
        let edge = 1.76;
        let deck = 0.8;
        let walk = [P(edge, -0.4), P(edge, deck), P(js::sqrt(js::pow(tube_r, 2.) - js::pow(deck - cy, 2.)), deck)];
        b.sweep_with(Mat::CEMENT, a, z, &walk, 0x8f8e8a, 3., 1.5, Sweep { lum: Some(&glow), ..Sweep::default() });
        // Flat pale balusters under one handrail (cab frames at 174 and 318 s).
        let rail = [P(edge + 0.01, 1.81), P(edge + 0.01, 1.86), P(edge + 0.1, 1.86), P(edge + 0.1, 1.81)];
        b.sweep(Mat::STEEL, a, z, &rail, 0xe4e6e5, 1., 1.5);
        repeat(a, z, 1., 0.5, |d| b.box_(Mat::STEEL, d, edge + 0.055, (deck + 1.82) / 2., 0.09, 1.82 - deck, 0.03, 0xe4e6e5));
    } else {
        let middle = |d: f64| gap(d) / 2. + up_wall(c) * back / 2.;
        let span = |d: f64| (gap(d) / 2. + back / 2. + side) / side;
        let foot = |x: f64| P3(x, -0.4, 0.55);
        let (key, color, line) = if vault {
            let mut arch = vec![foot(-side)];
            arch.extend(js::range_to(0., 20.).map(|i| P(-side * js::cos(PI * i / 20.), SPRING + RISE * js::sin(PI * i / 20.))));
            arch.push(foot(side));
            (Mat::LINER, 0xb8b6b0, arch)
        } else {
            let line = vec![
                foot(-side),
                P(-side, 1.),
                P(-side, roof - 0.55),
                P3(-side + 0.41, roof, 0.8),
                P3(side - 0.41, roof, 0.8),
                P(side, roof - 0.55),
                P(side, 1.),
                foot(side),
            ];
            (Mat::CEMENT, 0xb3b1ab, line)
        };
        let along = || Sweep { shift: Some(&middle), stretch: Some(&span), ..Sweep::default() };
        b.sweep_with(key, a, z, &line, color, 4.8, 1.5, Sweep { lum: Some(&glow), ..along() });
        b.sweep_with(spill_skin(b), a, z, &skin(&line, 1.), 0xd8dcd8, 4.8, 3., Sweep { lum: Some(&shine), ..along() });
        b.sweep_with(Mat::BED, a, z, &[P(-side, -0.38), P(side, -0.38)], 0x4a4a4c, 3., 1.5, along());
        // Narrow piers stand close to both tracks. They part with the tracks.
        repeat(a, z, 3., 1.5, |d| {
            if rooms(c).iter().any(|r| d >= r.a && d < r.z) {
                return;
            }
            let m = gap(d) / 2.;
            let pair = if m > 2.35 { [Some(1.95), Some(2. * m - 1.95)] } else { [Some(m), None] };
            for x in pair.into_iter().flatten() {
                b.box_(Mat::COLUMN, d, x, (roof - 0.38) / 2., 0.3, roof + 0.38, 0.82, 0xa5a39d);
            }
        });
    }
    for &s in if tube { &[-1.][..] } else { &[-1., 1.] } {
        // Concrete bench with the power cables lying on it.
        let axis = |d: f64| (if s < 0. { 0. } else { gap(d) }) + s * wide(s);
        let along = || Sweep { shift: Some(&axis), ..Sweep::default() };
        let wall = if tube { js::sqrt(js::pow(tube_r, 2.) - js::pow(shelf - cy, 2.)) } else { side };
        let seat = [P(s * wall, shelf), P(-s * bench, shelf), P(-s * bench, -0.4)];
        b.sweep_with(Mat::CEMENT, a, z, &seat, 0xa09f9a, 3., 1.5, Sweep { lum: Some(&glow), ..along() });
        for [q, y, r] in [[2.05, 1.08, 0.07], [2.24, 1.08, 0.07], [2.43, 1.07, 0.055], [2.56, 1.42, 0.03]] {
            let cable = [P(s * q - r, y - r * 0.6), P(s * q - r * 0.6, y + r), P(s * q + r * 0.6, y + r), P(s * q + r, y - r * 0.6)];
            b.sweep_with(Mat::RUBBER, a, z, &cable, 0x2c2d2f, 1., 3., along());
        }
        repeat(a, z, 24., 7., |d| b.box_(Mat::LAMP, d, axis(d) + s * 1.845, 0.62, 0.04, 0.24, 0.12, 0xdfe9e2));
    }
    let y = if tube { 2.95 } else { 2.9 };
    let reach = if tube { js::sqrt(js::pow(tube_r, 2.) - js::pow(y - cy, 2.)) } else { side };
    repeat(a, z, 12., 1.25, |d| {
        for s in [-1., 1.] {
            let x = (if s < 0. || tube { 0. } else { gap(d) }) + s * (wide(s) + reach - 0.12);
            b.box_(Mat::STEEL, d, x, y, 0.14, 0.2, 1.3, 0x5a5c5e);
            b.box_(Mat::LAMP, d, x - s * 0.09, y, 0.06, 0.11, 1.2, 0xe6f0f5);
        }
    });
}
