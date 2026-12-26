//! 고가와 다리의 구조물이 60 m 토막이나 지간의 경계에서 끊기거나 어긋나지 않는지
//! 본다. 모형의 선형 검사이고 구조 계산이 아니다. 토막은 clearance.rs가 만든 것을 쓴다.
//! - seam: 경계 앞뒤에서 상판, 둑, 벽 밑동, 난간의 자리가 0.025 m 넘게 어긋난다
//! - span: 다리에서 달리는 선로 밑을 끝까지 잇는 부재가 없거나 부재에 틈이 있다
//! - bearing: 철교 옆 도로 상판의 밑이 교각 머리에 닿지 않는다
use super::clearance::{extent, Stretch};
use super::Runs;
use seoul_port::course::Course;
use seoul_port::material::Mat;
use seoul_port::scene::ballast::SHOULDER;
use seoul_port::scene::bridges::spans;
use seoul_port::scene::guro_yard::guro_layout;
use seoul_port::scene::han::on_han;
use seoul_port::scene::turnout::platform_end;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::yeongjong::yeongjong_span;

/// Pieces are cut this far from a joint: boxes reach 4.5 cm past their ends.
const BESIDE: f64 = 0.06;
/// Lines along the bridge every 10 cm, this many on each side of a road.
const LINES: usize = 24;
const APART: f64 = 0.1;
/// A part this far from the end of the one before does not continue it.
const ANOTHER: f64 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Deck,
    Bank,
    Screen,
    Rail,
}
/// A connected shape in a cross-section.
#[derive(Clone, Copy, Debug)]
struct Outline {
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
}
impl Outline {
    fn touches(&self, o: &Self) -> bool {
        const NEAR: f64 = 0.005;
        self.left <= o.right + NEAR && o.left <= self.right + NEAR && self.bottom <= o.top + NEAR && o.bottom <= self.top + NEAR
    }
    fn part(&self, material: Mat) -> Option<Part> {
        let (width, bottom, top) = (self.right - self.left, self.bottom, self.top);
        match material {
            Mat::CEMENT if width > 2. && bottom < -0.5 && top < 0. => Some(Part::Deck),
            Mat::STONE | SHOULDER if bottom < -2. => Some(Part::Bank),
            Mat::CEMENT if width < 0.36 && bottom < -1. && top > -0.5 && top < 0.7 => Some(Part::Screen),
            Mat::STEEL if width < 0.13 && top > 0.25 => Some(Part::Rail),
            _ => None,
        }
    }
}
/// Join the cuts of triangles which touch each other.
fn outlines(cuts: &[[[f64; 2]; 2]]) -> Vec<Outline> {
    let mut out: Vec<Outline> = vec![];
    for [l, r] in cuts {
        let mut all = Outline { left: l[0], right: r[0], bottom: l[1].min(r[1]), top: l[1].max(r[1]) };
        while let Some(i) = out.iter().position(|o| o.touches(&all)) {
            let o = out.swap_remove(i);
            all = Outline {
                left: all.left.min(o.left),
                right: all.right.max(o.right),
                bottom: all.bottom.min(o.bottom),
                top: all.top.max(o.top),
            };
        }
        out.push(all);
    }
    out
}
fn parts(track: &Stretch, d: f64) -> Vec<(Part, Outline)> {
    let of = |m: Mat| outlines(&track.across(d, |o| o == m)).into_iter().filter_map(move |o| Some((o.part(m)?, o)));
    [Mat::CEMENT, Mat::STONE, SHOULDER, Mat::STEEL].into_iter().flat_map(of).collect()
}
/// How far the parts on both sides of a joint miss each other.
fn offset(before: &[(Part, Outline)], after: &[(Part, Outline)]) -> f64 {
    before.iter().fold(0., |worst: f64, (part, o)| {
        let same = after.iter().filter(|(p, q)| p == part && (q.left < 0.) == (o.left < 0.) && (q.top - o.top).abs() < 0.001);
        let least = same.map(|(_, q)| (o.left - q.right).max(q.left - o.right)).fold(f64::INFINITY, f64::min);
        // Without a match the shape changes on purpose, as at a portal. One farther away is
        // another part: the fence of a yard that begins here, or one over the next road.
        if least < ANOTHER {
            // A wall that crosses at a slant moves over between the two cuts. It is far away.
            worst.max(least - 0.002 * o.left.abs())
        } else {
            worst
        }
    })
}

/// Which metres of a bridge are filled along one line.
type Line = Vec<[f64; 2]>;
/// The holes left between two places.
fn holes(line: &mut Line, a: f64, b: f64) -> Vec<[f64; 2]> {
    line.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let (mut out, mut to) = (vec![], a);
    for [from, end] in line.iter().copied().chain([[b, b]]) {
        if from.min(b) - to > 0.015 {
            out.push([to, from.min(b)]);
        }
        to = to.max(end);
    }
    out
}
struct Bridge {
    a: f64,
    b: f64,
    /// Beneath the road driven and the one beside it.
    lines: [Vec<Line>; 2],
}

pub struct Structures {
    /// Joints within the 60 m sections.
    joints: Vec<f64>,
    bridges: Vec<Bridge>,
    /// Road slabs on the bridges of the older lines rest on their own piers.
    slabs: bool,
    before: Vec<(Part, Outline)>,
    pub runs: Runs,
    pub seam: usize,
    pub span: f64,
    pub bearing: usize,
}
impl Structures {
    pub fn new(c: &Course) -> Self {
        let sea = yeongjong_span(c).map(|s| [s.a, s.b]);
        let water: Vec<[f64; 2]> = spans(c).iter().map(|s| [s.a, s.b]).collect();
        let mut joints: Vec<f64> = c.track.zones.iter().map(|z| z[0]).collect();
        joints.extend(c.stations.iter().flat_map(|s| [-1., 1.].map(|side| platform_end(c, s, side))));
        joints.extend(water.iter().flatten());
        let ordinary = |[a, b]: &[f64; 2]| {
            let mid = (a + b) / 2.;
            !on_han(c, mid) && !sea.is_some_and(|[p, q]| p <= mid && mid <= q)
        };
        let lines = || [(); 2].map(|()| vec![vec![]; 2 * LINES + 1]);
        let bridges = water.into_iter().filter(ordinary).map(|[a, b]| Bridge { a, b, lines: lines() }).collect();
        Self {
            joints,
            bridges,
            slabs: c.track.han.is_none() && !["K7", "Ke", "Kc"].contains(&&*c.line.code),
            before: vec![],
            runs: Runs::default(),
            seam: 0,
            span: 0.,
            bearing: 0,
        }
    }
    /// Places with a drawing of their own, looked at elsewhere.
    fn apart(c: &Course, d: f64) -> bool {
        let st = c.nearest(d);
        let sea = yeongjong_span(c).is_some_and(|s| s.a <= d && d <= s.b);
        let platform = platform_end(c, st, -1.) <= d && d <= platform_end(c, st, 1.);
        sea || platform || c.tunnel(d) || on_han(c, d) || guro_layout(c, d).is_some()
    }
    /// The next section of the line.
    pub fn look(&mut self, c: &Course, track: &Stretch, a: f64, z: f64) {
        let mut joint = |d: f64, before: &[(Part, Outline)], after: &[(Part, Outline)]| {
            if Self::apart(c, d - BESIDE) || Self::apart(c, d + BESIDE) {
                return;
            }
            let off = offset(before, after);
            if off > 0.025 {
                self.seam += 1;
                if std::env::var_os("SHOW").is_some() {
                    println!("    {d:.1} before {before:.2?}\n    after {after:.2?}");
                }
                self.runs.note("seam", d, off, 0.);
            }
        };
        if a > 0. {
            joint(a, &self.before, &parts(track, a + BESIDE));
        }
        for d in self.joints.iter().copied().filter(|d| *d > a + 2. * BESIDE && *d < z - 2. * BESIDE) {
            joint(d, &parts(track, d - BESIDE), &parts(track, d + BESIDE));
        }
        self.before = parts(track, z - BESIDE);
        for i in 0..self.bridges.len() {
            let (from, to) = (self.bridges[i].a.max(a), self.bridges[i].b.min(z));
            if from >= to {
                continue;
            }
            self.fill(c, track, i);
            if self.slabs {
                self.piers(track, from, to);
            }
        }
    }
    fn fill(&mut self, c: &Course, track: &Stretch, bridge: usize) {
        let bridge = &mut self.bridges[bridge];
        for piece in &track.pieces {
            let (along, height) = (extent(&piece.at, 0), extent(&piece.at, 2));
            let outside = along.1 < bridge.a || along.0 > bridge.b || height.1 > -0.3 || height.0 < -6.;
            if outside || piece.material == Mat::CHROME || piece.material == Mat::RAIL_WEB {
                continue;
            }
            for (road, lines) in bridge.lines.iter_mut().enumerate() {
                let at = piece.at.map(|p| [p[0], p[1] - if road == 0 { 0. } else { gap_at(c, p[0]) }]);
                for (i, line) in lines.iter_mut().enumerate() {
                    // Off the round figures at which members have their edges.
                    let x = (i as f64 - LINES as f64) * APART + 0.013;
                    let mut ends = vec![];
                    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                        let (a, b): ([f64; 2], [f64; 2]) = (at[a], at[b]);
                        if (a[1] > x) != (b[1] > x) {
                            ends.push(a[0] + (b[0] - a[0]) * (x - a[1]) / (b[1] - a[1]));
                        }
                    }
                    if let [a, b] = ends[..] {
                        line.push([a.min(b), a.max(b)]);
                    }
                }
            }
        }
    }
    /// The road beside the rails lies on the bearings of every pier.
    fn piers(&mut self, track: &Stretch, from: f64, to: f64) {
        let size = |at: &[[f64; 3]; 3]| [0, 1, 2].map(|k| extent(at, k));
        // The tops of the caps, 4 m wide and more.
        let mut caps: Vec<[f64; 4]> = vec![];
        for piece in track.pieces.iter().filter(|p| p.material == Mat::CEMENT) {
            let [d, x, y] = size(&piece.at);
            if x.1 - x.0 < 4. || y.1 - y.0 > 0.05 || !(-3. ..-0.75).contains(&y.1) {
                continue;
            }
            match caps.iter_mut().find(|o| d.0 <= o[1] && d.1 >= o[0] && x.0 <= o[3] && x.1 >= o[2]) {
                Some(o) => *o = [o[0].min(d.0), o[1].max(d.1), o[2].min(x.0), o[3].max(x.1)],
                None => caps.push([d.0, d.1, x.0, x.1]),
            }
        }
        for [a, z, l, r] in caps {
            let d = (a + z) / 2.;
            if d < from - 0.01 || d >= to {
                continue;
            }
            let beam = outlines(&track.across(d.clamp(from + BESIDE, to - BESIDE), |m| m == Mat::BASE));
            // Caps of the railway itself carry girders.
            let beam = beam.iter().find(|o| o.right - o.left > 4. && o.top - o.bottom > 1. && ((o.left + o.right) - (l + r)).abs() < 0.1);
            let Some(beam) = beam else { continue };
            let under = track.pieces.iter().filter(|p| p.material != Mat::BASE).map(|p| size(&p.at));
            let under = under.filter(|[o, x, y]| o.0 >= a - 0.01 && o.1 <= z + 0.01 && x.0 >= l && x.1 <= r && y.1 <= beam.bottom + 0.05);
            let high = under.map(|[_, _, y]| y.1).fold(-9., f64::max);
            if beam.bottom - high > 0.01 {
                self.bearing += 1;
                self.runs.note("bearing", d, beam.bottom - high, 0.);
            }
        }
    }
    /// All sections have been looked at.
    pub fn close(&mut self) {
        for bridge in &mut self.bridges {
            let (a, b) = (bridge.a, bridge.b);
            for lines in &mut bridge.lines {
                let left: Vec<Vec<[f64; 2]>> = lines.iter_mut().map(|line| holes(line, a, b)).collect();
                let length = |holes: &[[f64; 2]]| holes.iter().map(|h| h[1] - h[0]).sum::<f64>();
                let least = left.iter().map(|h| length(h)).fold(b - a, f64::min);
                if least > 0. {
                    self.span += least;
                    self.runs.note("span", a, least, 0.);
                }
                // A member that runs on but for a slit. Its edges wander over
                // a line on a bend, so the lines beside have to show it too.
                for near in left.windows(3).filter(|w| w.iter().all(|h| length(h) < (b - a) * 0.1)) {
                    for h in &near[1] {
                        let shared = |other: &[[f64; 2]]| other.iter().any(|o| o[0] < h[1] && o[1] > h[0]);
                        if least == 0. && shared(&near[0]) && shared(&near[2]) {
                            self.span += h[1] - h[0];
                            self.runs.note("span", h[0], h[1] - h[0], 1.);
                        }
                    }
                }
            }
        }
    }
}

// 검사가 실제로 틈과 어긋남을 잡는지 본다.
#[test]
fn a_slit_and_a_shifted_wall_are_found() {
    let mut line = vec![[8., 20.], [0., 5.], [4., 7.9]];
    assert_eq!(holes(&mut line, 0., 20.), [[7.9, 8.]]);
    assert_eq!(holes(&mut line, 0., 21.), [[7.9, 8.], [20., 21.]]);
    assert!(holes(&mut vec![[-1., 5.], [5.01, 30.]], 0., 20.).is_empty());
    let wall = |x: f64| outlines(&[[[x, -1.2], [x + 0.2, -1.2]], [[x, 0.28], [x + 0.2, 0.28]], [[x, -1.2], [x, 0.28]]]);
    let part = |x: f64| wall(x).into_iter().map(|o| (o.part(Mat::CEMENT).unwrap(), o)).collect::<Vec<_>>();
    assert_eq!(wall(2.).len(), 1);
    assert_eq!(part(2.)[0].0, Part::Screen);
    assert_eq!(offset(&part(2.), &part(2.1)), 0.);
    assert!((offset(&part(2.), &part(2.3)) - 0.1).abs() < 1e-9);
    assert_eq!(offset(&part(2.), &part(-2.)), 0.);
    assert!((offset(&part(2.), &part(3.3)) - 1.1).abs() < 1e-9);
    assert_eq!(offset(&part(2.), &part(3.5)), 0.);
}
