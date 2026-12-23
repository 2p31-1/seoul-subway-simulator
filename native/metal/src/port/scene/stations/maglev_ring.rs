//! src/scene/stations/maglev-ring.ts
//!
//! Long Term Parking: a covered gallery runs round the end of the station that
//! faces Terminal 1, under the guideway, and a covered footbridge leaves it on
//! the right, where q is negative. Photos 19373, 44112 and 55573. The radius,
//! the length of the bridge and its lift are estimates. The deck is lower than
//! the real one, as the guideway of the scene stands closer to the ground.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::tint;
use crate::scene::stations::arex_hall_parts::{bar, bar_in, ground, mass, panel, pillar};
use crate::scene::stations::arex_parts::Shed;

const PALE: u32 = 0xe4e7e6;
const RAIL: u32 = 0xc3c8ca;
const GLASS: u32 = 0x5f95a0;
pub const RING_DECK: f64 = -4.6;
const EAVES: f64 = -2.5;
const CAP: f64 = -2.1;
/// A strip of covered deck between two lines of points in plan.
fn gallery(s: &Shed, outer: &[[f64; 2]], inner: &[[f64; 2]], posts: &dyn Fn(f64) -> bool, open: &dyn Fn(f64, f64) -> bool) {
    let p = |[t, q]: [f64; 2], y: f64| [t, q, y];
    let lining = tint(0xb9ccdc, 1.9);
    for i in 0..outer.len() - 1 {
        let (a, b, c, d) = (outer[i], outer[i + 1], inner[i + 1], inner[i]);
        panel(s, Mat::CEMENT, p(a, RING_DECK), p(b, RING_DECK), p(c, RING_DECK), p(d, RING_DECK), 0xa9aaa6);
        panel(s, Mat::BASE, p(a, RING_DECK - 0.5), p(b, RING_DECK - 0.5), p(c, RING_DECK - 0.5), p(d, RING_DECK - 0.5), 0x9a9c99);
        panel(s, Mat::PAINT, p(a, EAVES), p(b, EAVES), p(c, EAVES), p(d, EAVES), lining);
        panel(s, Mat::BASE, p(a, CAP), p(b, CAP), p(c, CAP), p(d, CAP), 0xc9cdcd);
        for (side, (u, v)) in [(a, b), (d, c)].into_iter().enumerate() {
            let way = side == 0 && open((u[0] + v[0]) / 2., (u[1] + v[1]) / 2.);
            let curb = RING_DECK + (if way { 0. } else { 0.16 });
            panel(s, Mat::BASE, p(u, RING_DECK - 0.5), p(v, RING_DECK - 0.5), p(v, curb), p(u, curb), PALE);
            panel(s, Mat::BASE, p(u, EAVES - 0.06), p(v, EAVES - 0.06), p(v, CAP), p(u, CAP), PALE);
            // Joints of the cladding panels.
            bar_in(s, Mat::STEEL, p(u, RING_DECK - 0.5), p(u, RING_DECK + 0.16), 0.012, 0x9da3a5);
            bar_in(s, Mat::STEEL, p(u, EAVES - 0.06), p(u, CAP), 0.012, 0x9da3a5);
            if way {
                continue;
            }
            panel(s, Mat::GLASS, p(u, RING_DECK + 0.2), p(v, RING_DECK + 0.2), p(v, RING_DECK + 0.88), p(u, RING_DECK + 0.88), GLASS);
            for y in [0.92, 1.12] {
                bar_in(s, Mat::STEEL, p(u, RING_DECK + y), p(v, RING_DECK + y), 0.03, RAIL);
            }
            bar_in(s, Mat::STEEL, p(u, RING_DECK + 0.1), p(u, RING_DECK + 1.12), 0.025, RAIL);
        }
        if posts(i as f64) {
            pillar(s, Mat::PAINT, a[0] + (d[0] - a[0]) * 0.07, a[1] + (d[1] - a[1]) * 0.07, RING_DECK, EAVES, 0.085, 0xeceeec);
        }
    }
}
pub fn parking_ring(s: &Shed, from: f64, to: f64, w: f64) {
    let c = s.gap / 2.;
    let n = 26.;
    let reach = 9.5;
    let wide = 4.2;
    let t0 = from - 6.6;
    let t1 = t0 + 3.4;
    let arc = |r: f64, l: f64| {
        js::range_to(0., n)
            .map(|i| {
                let e = i / n * PI;
                [from - l * js::sin(e), c - r * js::cos(e)]
            })
            .collect::<Vec<_>>()
    };
    let outer = arc(w + 0.1, reach);
    let inner = arc(w - wide, reach - wide);
    gallery(s, &outer, &inner, &|i| i % 3. == 1., &|t, q| q < c && t > t0 && t < t1);
    // The end walls of the hall under the guideway, with the way in on this side.
    for t in [from, to] {
        panel(s, Mat::BASE, [t, c - w, RING_DECK], [t, c + w, RING_DECK], [t, c + w, CAP], [t, c - w, CAP], PALE);
    }
    for q in js::upto(c - w + 1.5, c + w, 1.5) {
        mass(s, Mat::STEEL, from - 0.02, q, (RING_DECK + CAP) / 2., 0.02, CAP - RING_DECK, 0.02, 0xa9afb1);
    }
    mass(s, Mat::BASE, from - 0.04, c, RING_DECK + 1.1, 5.6, 2.2, 0.06, 0x22292e);
    for o in [-2.8, -1.4, 0., 1.4, 2.8] {
        mass(s, Mat::PAINT, from - 0.08, c + o, RING_DECK + 1.1, 0.07, 2.2, 0.06, 0xc9cecf);
    }
    mass(s, Mat::PAINT, from - 0.12, c, RING_DECK + 2., 5.6, 0.34, 0.08, 0x2459a6);
    // White steel steps from the glazed rooms down beside the girders.
    for k in [-1., 1.] {
        let t = from - 0.75;
        let high = s.f;
        let q = |o: f64| c + k * o;
        let steps = 11.;
        let rise = 0.19;
        let run = 0.27;
        let a = w - 3.;
        mass(s, Mat::BASE, t, q(a + 0.9), high - 0.08, 1.8, 0.14, 1.3, PALE);
        for i in js::range(0., steps) {
            mass(s, Mat::BASE, t, q(a - (i + 0.5) * run), high - (i + 1.) * rise, run, 0.06, 1.1, 0xcfd4d5);
        }
        let l = steps * run;
        let y = high - steps * rise;
        for u in [t - 0.62, t + 0.6] {
            bar_in(s, Mat::BASE, [u, q(a), high - 0.12], [u, q(a - l), y - 0.12], 0.09, PALE);
            if u > t {
                continue;
            }
            for h in [0.55, 1.05] {
                bar(s, [u, q(a + 1.8), high + h], [u, q(a), high + h], 0.03, 0xe8ebeb);
                bar(s, [u, q(a), high + h], [u, q(a - l), y + h], 0.03, 0xe8ebeb);
            }
            for [o, v] in [[a + 1.8, high], [a + 0.9, high], [a, high], [a - l / 2., (high + y) / 2.], [a - l, y]] {
                bar(s, [u, q(o), v - 0.1], [u, q(o), v + 1.05], 0.03, 0xe8ebeb);
            }
        }
    }
    // Straight across the road to the car park: a glazed lift stands at the far end.
    let q1 = c - 25.;
    let m = 9.;
    let line = |t: f64| {
        let q0 = c - w * js::sqrt(1. - js::pow(((from - t) / reach), 2.));
        js::range_to(0., m).map(|i| [t, q0 + (q1 - q0) * i / m]).collect::<Vec<_>>()
    };
    gallery(s, &line(t0), &line(t1), &|i| i % 2. == 1., &|_, _| false);
    let foot = |t: f64, q: f64| ground(s, t, q) - 1.;
    let lift = q1 - 1.25;
    let mid = (t0 + t1) / 2.;
    let low = foot(mid, lift);
    let top = CAP + 0.9;
    mass(s, Mat::GLASS, mid, lift, (low + top) / 2., 2.4, top - low, 2.4, 0x86a9a4);
    for u in [-1.2, 1.2] {
        for v in [-1.2, 1.2] {
            mass(s, Mat::PAINT, mid + u, lift + v, (low + top) / 2., 0.14, top - low, 0.14, 0xdfe2e2);
        }
    }
    for y in [RING_DECK, CAP] {
        mass(s, Mat::PAINT, mid, lift, y, 2.5, 0.16, 2.5, 0xdfe2e2);
    }
    mass(s, Mat::BASE, mid, lift, top + 0.1, 2.8, 0.24, 2.8, 0xb8bdbf);
    // Broad square piers under the ring, slimmer ones under the bridge.
    for o in [-0.55, 0.55] {
        let t = from - reach * 0.72;
        let q = c + o * w;
        let y = foot(t, q);
        mass(s, Mat::CEMENT, t, q, (y + RING_DECK - 0.5) / 2., 1.5, RING_DECK - 0.5 - y, 1.5, 0xb3b4b0);
    }
    for q in [c - w - 4., q1 + 1.4] {
        for u in [t0 + 0.7, t1 - 0.7] {
            let y = foot(u, q);
            mass(s, Mat::CEMENT, u, q, (y + RING_DECK - 0.5) / 2., 0.6, RING_DECK - 0.5 - y, 0.6, 0xb3b4b0);
        }
    }
}
