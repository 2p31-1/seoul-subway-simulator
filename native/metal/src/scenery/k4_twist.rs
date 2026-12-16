//! K4 Namtaeryeong (434) to Seonbawi (435). The right-hand Seoul Metro
//! double track and Korail's left-hand double track meet by a grade-
//! separated crossing, not a level side swap. The alignment, the dip of
//! the lower (northbound) bore and the chamber ends come from
//! src/seoul/namtaeryeong-twist.ts through the route samples. Here each
//! bifurcation chamber ends at a pillar nose: the cab bore continues as a
//! round single-track tube and the opposite road leaves into its own bore.
//! Dimensions other than the OSM plan are estimates
//! (docs/photo-audit/k4-namtaeryeong-twist.md).
use super::{CAST, shade, strip, track};
use crate::mesh::Mesh;
use crate::route::{Frame, Route};
use std::f32::consts::PI;

/// Centre spacing at the pillar nose, TWIST_ESTIMATE.nose in the TS module.
const NOSE: f32 = 7.2;
/// Single-bore half width and springing, matching scenery::tunnel(round).
const HALF: f32 = 2.65 + 0.44;
const SPRING: f32 = 3.8;
const RISE: f32 = 3.88;
/// Ceiling of the double-track box (scenery::tunnel, not round).
const BOX: f32 = 6.83;
const STUB: f32 = 80.;
const LINING: u32 = CAST | 0xb5b2ad;

/// The cab road runs in its own single-track bore between the noses.
pub fn bore(route: &Route, d: f32) -> bool {
    route.twist.is_some_and(|t| d >= t.nose && d < t.tail)
}

/// No opposite road shares the bore. Decide per 5 m segment so the
/// spacing never tapers across a nose between two 4 m samples.
pub fn segment(route: &Route, d: f32, mut a: Frame, mut b: Frame) -> (Frame, Frame) {
    if bore(route, d) {
        a.gap = 0.;
        b.gap = 0.;
    }
    (a, b)
}

fn arch(c: f32, k: f32) -> (f32, f32) {
    let t = PI * k / 10.;
    (c + HALF * t.cos(), SPRING + RISE * t.sin())
}

// Close the end of the wide box above both bore openings and between them.
fn headwall(m: &mut Mesh, f: Frame, s: f32) {
    let wall = CAST | 0xa8a49d;
    let rect = |m: &mut Mesh, l: f32, r: f32, lo: f32, hi: f32| {
        m.quad(
            f.at(l, lo, 0.),
            f.at(r, lo, 0.),
            f.at(r, hi, 0.),
            f.at(l, hi, 0.),
            wall,
        )
    };
    // Pillar between the two bores, then the spandrels above each arch.
    rect(m, s * HALF, s * (NOSE - HALF), -0.74, BOX);
    for c in [0., s * NOSE] {
        for k in 0..10 {
            let (x0, y0) = arch(c, k as f32);
            let (x1, y1) = arch(c, k as f32 + 1.);
            let (y0, y1) = (y0.min(BOX), y1.min(BOX));
            m.quad(
                f.at(x0, y0, 0.),
                f.at(x1, y1, 0.),
                f.at(x1, BOX, 0.),
                f.at(x0, BOX, 0.),
                wall,
            );
        }
    }
    // Nose edge protection on the pillar face.
    for x in [s * HALF, s * (NOSE - HALF)] {
        m.quad(
            f.at(x, 0.9, 0.),
            f.at(x, 0.9, 0.) + f.f * 0.02,
            f.at(x, 1.05, 0.) + f.f * 0.02,
            f.at(x, 1.05, 0.),
            0xd8b23a,
        );
    }
}

// The departing opposite bore, seen through the chamber, then darkness.
fn opposite_bore(m: &mut Mesh, route: &Route, from: f32, step: f32, seed: u32) {
    let frame = |d: f32| {
        let mut f = route.sample(d);
        f.gap = NOSE;
        f
    };
    let n = (STUB / 5.) as i32;
    for i in 0..n {
        let (a, b) = (
            frame(from + step * i as f32 * 5.),
            frame(from + step * (i + 1) as f32 * 5.),
        );
        let c = a.side * NOSE;
        let shade_k = 1. - i as f32 / n as f32 * 0.55;
        let lining = shade(LINING, shade_k) | CAST;
        for s in [-1., 1.] {
            strip(
                m,
                a,
                b,
                c + s * HALF,
                c + s * HALF,
                -0.74,
                -0.74,
                0.,
                SPRING + 0.74,
                lining,
            );
        }
        for k in 0..10 {
            let (x0, y0) = arch(c, k as f32);
            let (x1, y1) = arch(c, k as f32 + 1.);
            m.quad(
                a.at(x0, y0, 0.),
                b.at(x0, y0, 0.),
                b.at(x1, y1, 0.),
                a.at(x1, y1, 0.),
                lining,
            );
        }
        track(m, a, b, 1., true, seed.wrapping_add(i as u32));
    }
    let f = frame(from + step * STUB);
    let c = f.side * NOSE;
    m.quad(
        f.at(c - HALF, -0.74, 0.),
        f.at(c + HALF, -0.74, 0.),
        f.at(c + HALF, SPRING + RISE, 0.),
        f.at(c - HALF, SPRING + RISE, 0.),
        0x08090a,
    );
}

/// Chamber noses within the streamed window.
pub fn draw(m: &mut Mesh, route: &Route, start: f32, end: f32) {
    let Some(t) = route.twist else { return };
    for (at, step) in [(t.nose, 1.), (t.tail, -1.)] {
        if at + STUB < start || at - STUB > end {
            continue;
        }
        let mut f = route.sample(at);
        f.gap = NOSE;
        headwall(m, f, f.side);
        opposite_bore(m, route, at, step, 0x4b7a ^ at as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k4() -> (Route, Route) {
        let mut runs = Route::catalog().into_iter().filter(|r| r.code == "K4");
        (runs.next().unwrap(), runs.next().unwrap())
    }
    fn stop<'a>(r: &'a Route, code: &str) -> &'a crate::route::Stop {
        r.stops.iter().find(|s| s.code == code).unwrap()
    }
    fn nearest(r: &Route, x: f32, z: f32) -> f32 {
        let t = r.twist.unwrap();
        (0..((t.merge - t.split) * 4.) as i32)
            .map(|i| t.split + i as f32 * 0.25)
            .min_by(|a, b| {
                let p = |d: f32| {
                    let p = r.sample(d).p;
                    (p.x - x).powi(2) + (p.z - z).powi(2)
                };
                p(*a).total_cmp(&p(*b))
            })
            .unwrap()
    }

    #[test]
    fn stations_platforms_and_changeover_are_kept() {
        let (down, up) = k4();
        assert_eq!((down.dir, up.dir), (1, -1));
        for r in [&down, &up] {
            let t = r.twist.expect("K4 twist");
            let (a, b) = (stop(r, "434"), stop(r, "435"));
            let (first, last) = if a.d < b.d { (a, b) } else { (b, a) };
            assert!(first.serve && last.serve);
            assert!(t.split >= first.d + first.length * 0.5, "{t:?}");
            assert!(t.merge <= last.d - last.length * 0.5, "{t:?}");
            assert!(t.split < t.nose && t.nose < t.cross && t.cross < t.tail && t.tail < t.merge);
            // The DC/AC dead section stays at the midpoint of the two stops.
            assert!((t.change_at - (a.d + b.d) * 0.5).abs() < 0.5);
            assert!(t.nose + 66. < t.change_at && t.change_at + 66. < t.tail);
            // Side sense still swaps there, but no opposite road is visible.
            let (before, after) = (r.sample(t.change_at - 40.), r.sample(t.change_at + 40.));
            assert_eq!(before.side, -after.side);
            for d in [t.change_at - 40., t.change_at, t.change_at + 40.] {
                assert!(bore(r, d) && r.sample(d).gap == 0. && r.sample(d).tunnel);
            }
            // Double track up to the chamber, widening to the nose.
            assert!((r.sample(t.split).gap - 3.86).abs() < 0.05);
            assert!((r.sample(t.nose).gap - NOSE).abs() < 0.01);
            assert!((r.sample(t.tail).gap - NOSE).abs() < 0.01);
            assert!((r.sample(t.merge).gap - 3.86).abs() < 0.05);
        }
    }

    #[test]
    fn southbound_passes_over_northbound_at_the_osm_crossing() {
        let (down, up) = k4();
        let (td, tu) = (down.twist.unwrap(), up.twist.unwrap());
        assert!(td.upper && !tu.upper && td.dip == 0. && tu.dip > 8.);
        // Both directions find the same plan crossing in the OSM lines.
        let [x, z] = td.point;
        assert!((x - tu.point[0]).hypot(z - tu.point[1]) < 1.5);
        let (a, b) = (
            down.sample(nearest(&down, x, z)),
            up.sample(nearest(&up, x, z)),
        );
        assert!((a.p.x - b.p.x).hypot(a.p.z - b.p.z) < 1.5);
        let clearance = a.p.y - b.p.y;
        assert!((8.5..9.5).contains(&clearance), "{clearance}");
        // Wherever the two bores overlap in plan, they are vertically apart.
        for i in 0..((td.tail - td.nose) / 2.) as i32 {
            let f = down.sample(td.nose + i as f32 * 2.);
            let g = up.sample(nearest(&up, f.p.x, f.p.z));
            let plan = (f.p.x - g.p.x).hypot(f.p.z - g.p.z);
            if plan < 2. * HALF + 0.8 {
                assert!(
                    f.p.y - g.p.y > 2. * (SPRING + RISE) - 7.6,
                    "{plan} {}",
                    f.p.y - g.p.y
                );
            }
        }
    }

    #[test]
    fn bores_respect_the_line_four_gradient() {
        for r in [k4().0, k4().1] {
            let t = r.twist.unwrap();
            let mut d = t.split - 200.;
            while d < t.merge + 200. {
                assert!(r.sample(d).grade.abs() <= 0.030, "{} {d}", r.dir);
                d += 4.;
            }
        }
    }

    #[test]
    fn noses_are_drawn_once_per_chamber() {
        let (down, _) = k4();
        let t = down.twist.unwrap();
        let mut m = Mesh::default();
        draw(&mut m, &down, t.nose - 300., t.nose + 300.);
        let one = m.vertices.len();
        assert!(one > 0);
        draw(&mut m, &down, t.split - 2000., t.merge + 2000.);
        assert_eq!(m.vertices.len(), one * 3);
    }

    /// Coordinate sections for the audit document:
    /// cargo test --release --locked k4_twist::tests::sections -- --ignored --nocapture
    #[test]
    #[ignore]
    fn sections() {
        let (down, up) = k4();
        let (td, tu) = (down.twist.unwrap(), up.twist.unwrap());
        println!("{td:?}\n{tu:?}");
        println!("| label | down d | x | z | down rail y | gap | up d | up rail y | plan | Δy |");
        let rows = [
            ("434", stop(&down, "434").d),
            ("split", td.split),
            ("nose", td.nose),
            ("change", td.change_at),
            ("cross-100", td.cross - 100.),
            ("cross", td.cross),
            ("cross+100", td.cross + 100.),
            ("tail", td.tail),
            ("merge", td.merge),
            ("435", stop(&down, "435").d),
        ];
        for (label, d) in rows {
            let f = down.sample(d);
            let e = nearest(&up, f.p.x, f.p.z);
            let g = up.sample(e);
            println!(
                "| {label} | {d:.1} | {:.1} | {:.1} | {:.2} | {:.2} | {e:.1} | {:.2} | {:.1} | {:.2} |",
                f.p.x,
                f.p.z,
                f.p.y,
                f.gap,
                g.p.y,
                (f.p.x - g.p.x).hypot(f.p.z - g.p.z),
                f.p.y - g.p.y
            );
        }
    }
}
