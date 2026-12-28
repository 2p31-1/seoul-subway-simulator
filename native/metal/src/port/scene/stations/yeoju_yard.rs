//! src/scene/stations/yeoju-yard.ts
//!
//! Yeoju has one island. A siding runs beside the northern road and a second
//! one 10 m further out, both on the same broad bank. Offsets in metres from
//! the northern road follow the surface tracks of OSM, measured across the
//! line from the middle of the platform. Positive chainage points past the terminus.
use crate::course::Course;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::ballast::ballast;
use crate::scene::geometry::{Batch, P, Sweep, WHITE};
use crate::scene::rail_ground::bank_surface;
use crate::scene::turnout::platform_access;
use crate::scene::way::gap_at;

const NEAR: [[f64; 2]; 8] = [[-404., 0.], [-324., 2.9], [-274., 4.9], [-224., 4.7], [-174., 4.2], [256., 4.1], [356., 3.2], [456., 0.]];
const FAR: [[f64; 2]; 9] =
    [[-304., 9.9], [-274., 12.], [-224., 14.9], [-174., 15.5], [-124., 14.5], [-74., 13.7], [126., 14.], [176., 12.1], [226., 9.3]];
// Mapped distance between the two main roads. The simulator closes them up
// sooner beyond the platform, so trains from Yeoju see the northern road
// nearer than the mapped yard behind it.
const PAIR: [[f64; 2]; 7] = [[-374., 5.], [-274., 9.6], [-224., 10.4], [-174., 11.2], [-124., 12.], [-74., 12.8], [26., 13.]];
fn read(rows: &[[f64; 2]], t: f64) -> f64 {
    if t <= rows[0][0] {
        return rows[0][1];
    }
    for pair in rows.windows(2) {
        let [[p, x], [q, y]] = [pair[0], pair[1]];
        if t <= q {
            return x + (y - x) * smoothstep(p, q, t);
        }
    }
    rows[rows.len() - 1][1]
}
// The two directions stop at opposite ends, 51 m apart, so chainage counts
// from the stairs in the middle.
fn middle(c: &Course) -> Option<f64> {
    if c.line.code != "Kh" {
        return None;
    }
    c.stations.iter().find(|s| s.stop.code == "K420").map(|st| platform_access(c, st))
}
/// Extra width of the bank beside one road.
pub fn yeoju_side(c: &Course, d: f64, side: f64) -> f64 {
    middle(c).filter(|_| side * c.dir < 0.).map_or(0., |m| read(&NEAR, (d - m) * c.dir))
}
/// Axis of the siding, for signs and masts that must stand clear of it.
pub fn yeoju_roads(c: &Course, d: f64) -> Option<f64> {
    let w = yeoju_side(c, d, -c.dir);
    (w > 0.).then(|| if c.dir > 0. { -w } else { gap_at(c, d) + w })
}
/// The mapped copy of the siding, which the model above replaces.
pub fn yeoju_mapped(c: &Course, x: f64, z: f64) -> bool {
    let Some(m) = middle(c) else { return false };
    let mut d = m;
    for i in 0..3 {
        let p = c.frame(d);
        let along = (x - p.x) * p.dx + (z - p.z) * p.dz;
        if i == 0 && js::abs(along) > 460. {
            return false;
        }
        d += along;
    }
    let p = c.frame(d);
    let side = -c.dir;
    let q = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d);
    let w = yeoju_side(c, d, side);
    let t = (d - m) * c.dir;
    if side < 0. {
        return w > 0. && js::abs(q + w) < 1.9;
    }
    // From Yeoju, drop the mapped northern road as well.
    let road = read(&PAIR, t);
    w > 0. && (js::abs(q - road) < 1.9 || js::abs(q - road - w) < 1.9 || js::abs(q - gap_at(c, d) - w) < 1.9)
}
pub fn yeoju_yard(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(mid) = middle(c) else { return };
    let at = |t: f64| mid + c.dir * t;
    let side = -c.dir;
    let clip = |p: f64, q: f64| [js::max(a, js::min(at(p), at(q))), js::min(z, js::max(at(p), at(q)))];
    let road = |d: f64| if side < 0. { 0. } else { gap_at(c, d) };
    let axis = |d: f64| road(d) + side * yeoju_side(c, d, side);
    let [u, v] = clip(NEAR[0][0], NEAR[7][0]);
    if v - u > 0.1 {
        b.sweep_with(
            // 본선과 같은 자갈이다. 전의 그림은 주황빛이 돌았다.
            ballast(&b.kit),
            u,
            v,
            &[P(-1.98, -0.56), P(-1.49, -0.254), P(1.49, -0.254), P(1.98, -0.56)],
            0xb9b2a4,
            1.48,
            2.5,
            Sweep { shift: Some(&axis), ..Default::default() },
        );
        for s in [-1., 1.] {
            let q = s * 0.751;
            b.sweep_with(
                Mat::STEEL,
                u,
                v,
                &[P(q - 0.044, -0.18), P(q - 0.033, -0.014), P(q + 0.033, -0.014), P(q + 0.044, -0.18)],
                0x77503a,
                1.,
                2.5,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
            b.sweep_with(
                Mat::CHROME,
                u,
                v,
                &[P(q - 0.034, -0.014), P(q - 0.034, 0.), P(q + 0.034, 0.), P(q + 0.034, -0.014)],
                0xa89c8c,
                1.,
                2.5,
                Sweep { shift: Some(&axis), ..Default::default() },
            );
        }
        for d in js::upto(js::ceil(u / 0.625) * 0.625, v, 0.625) {
            let shift = yeoju_side(c, d, side);
            if shift < 0.18 {
                continue;
            }
            let width = js::min(2.46, shift);
            b.box_(Mat::SLEEPER, d, axis(d) + side * (2.46 - width) / 2., -0.216, width, 0.122, 0.23, 0x948e83);
        }
    }
    // Level grass between the two sidings (cab view 8629).
    let [m, n] = clip(-300., 200.);
    if n - m < 0.1 {
        return;
    }
    let strip = |d: f64| {
        let t = (d - mid) * c.dir;
        read(&FAR, t) + (if side < 0. { 0. } else { read(&PAIR, t) - gap_at(c, d) }) - yeoju_side(c, d, side) - 4.6
    };
    let profile = if side < 0. { [P(-1., -0.72), P(-0.5, -0.62), P(0., -0.7)] } else { [P(0., -0.7), P(0.5, -0.62), P(1., -0.72)] };
    b.sweep_with(
        bank_surface(b),
        m,
        n,
        &profile,
        WHITE,
        5.,
        5.,
        Sweep { shift: Some(&|d: f64| axis(d) + side * 2.5), stretch: Some(&strip), ..Default::default() },
    );
}
