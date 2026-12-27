//! src/scene/spare-cars.ts
use super::geometry::Batch;
use super::korean_signs::address;
use super::open_station::Apron;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;

/// Centres of the two cars missing from today's six-car trains on the
/// eight-car platforms of Line 9. Gimpo Airport has its own gate banks.
pub fn spare_cars(c: &Course, st: &Platform) -> Vec<f64> {
    let train = &c.line.train;
    if !c.line.code.starts_with("K9") || train.count != 6. {
        return vec![];
    }
    let code = address(&st.stop.code);
    let first = c.half_train + train.length / 2.;
    if code == 901. {
        return vec![st.d + c.dir * first, st.d + c.dir * (first + train.length)];
    }
    if (903. ..=930.).contains(&code) {
        vec![st.d - first, st.d + first]
    } else {
        vec![]
    }
}
pub fn car_centres(c: &Course, st: &Platform) -> Vec<f64> {
    let train = &c.line.train;
    js::range(0., train.count).map(|i| c.car(st.berth, i)).chain(spare_cars(c, st)).collect()
}
/// The middle of every door along the platform, also those of the missing cars.
pub fn door_centres(c: &Course, st: &Platform) -> Vec<f64> {
    let train = &c.line.train;
    let doors = |car: f64, i: usize| train.doors_of(i).map(move |off| car - off).collect::<Vec<_>>();
    let own = js::range(0., train.count).flat_map(|i| doors(c.car(st.berth, i), i as usize));
    own.chain(spare_cars(c, st).into_iter().flat_map(|car| doors(car, 0))).collect()
}

// The unused ends are closed off with chains (Namuwiki, "서울 지하철 9호선",
// 2026-12-20). Posts and colours are estimates without a photograph. The
// stairs at Gayang are at the platform ends, so the way stays open there.
pub fn chains(b: &Batch, st: &Platform, apron: &Apron, f: f64) {
    let &Apron { left, right, fence } = apron;
    let c = &b.course;
    // A fence of bars closes the island of Gaehwa.
    if st.stop.code == "907" || super::props::placing::platform::ends_gaehwa::screens(c, st).is_some() {
        return;
    }
    let spare = spare_cars(c, st);
    for dir in [-1., 1.] {
        if !spare.iter().any(|d| (d - st.d) * dir > 0.) {
            continue;
        }
        // From behind the screen doors to the wall, or across an island.
        let d = st.d + dir * (c.half_train + 1.3);
        let from = left + if fence < 0. { 0.2 } else { 0.5 };
        let to = right - if fence > 0. { 0.2 } else { 0.5 };
        // Ignore sub-nanometre cancellation in the far platform offsets.
        // A 5.10 m opening takes exactly three 1.70 m spans.
        let spans = js::max(1., js::ceil((to - from - 1e-9) / 1.7));
        let pitch = (to - from) / spans;
        for i in js::range(0., spans + 1.) {
            let x = from + i * pitch;
            b.pole(Mat::BASE, d, x, f + 0.018, 0.15, 0.036, 0x3a3d40);
            b.pole(Mat::STEEL, d, x, f + 0.48, 0.026, 0.93, 0xc3c6c8);
            b.pole(Mat::STEEL, d, x, f + 0.955, 0.036, 0.03, 0xc3c6c8);
            if i == spans {
                continue;
            }
            for h in [0.86, 0.5] {
                let y = |u: f64| f + h - 0.4 * u * (1. - u);
                for j in js::range(0., 8.) {
                    b.rod(
                        Mat::PAINT,
                        b.coord(d, x + pitch * j / 8., y(j / 8.)),
                        b.coord(d, x + pitch * (j + 1.) / 8., y((j + 1.) / 8.)),
                        0.016,
                        if j % 2. != 0. { 0xe7e4da } else { 0xd9a51f },
                        0.,
                    );
                }
            }
        }
    }
}
