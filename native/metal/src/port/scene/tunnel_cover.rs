//! `src/scene/tunnel-cover.ts`.
use super::geometry::{Batch, P, ProfilePoint, Sweep, coord};
use super::verge::verge_land;
use super::way::proportions;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;

// Shallow bores behind their mouths, and wherever the elevation grid lies
// below the estimated rail level. Earth is banked over the roof with a slope
// down to the ground. A retaining wall holds it where a road or water leaves
// no room, and where the ground falls away the bore runs on in a concrete
// box on piers. None of this is surveyed.
const STEP: f64 = 3.;
const FALL: f64 = 1.6;
const WIDEST: f64 = 26.;
const UNDERSIDE: f64 = -1.9;
// Profiles are about as wide as what they draw, to keep the texture's scale.
const SPAN: f64 = 12.;
const LID: [ProfilePoint; 5] = [P(-SPAN / 2., 0.), P(-0.5 * SPAN / 2., 0.), P(0., 0.), P(0.5 * SPAN / 2., 0.), P(SPAN / 2., 0.)];
const GRASS: u32 = 0x86a48c;

/// The section across the bore at one of the fixed distances.
#[derive(Clone, Copy)]
struct Row {
    left: f64,
    right: f64,
    /// Lowest ground over the bore, from the rails.
    low: f64,
}
#[derive(Clone, Copy)]
struct Site {
    row: Row,
    crest: f64,
    /// Of the bank on either side.
    width: [f64; 2],
}

/// The outside of a bore between two distances in the same tunnel.
pub fn tunnel_cover(b: &Batch, a: f64, z: f64, narrow: bool, left: &dyn Fn(f64) -> f64, right: &dyn Fn(f64) -> f64) {
    let c = &b.course;
    let Some(land) = verge_land(c) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    let dim = proportions(c);
    let wall = if narrow { dim.tube_r } else { dim.side } + 0.6;
    let lining = if narrow { dim.tube_r + dim.cy } else { dim.roof };
    let level = |d: f64, x: f64| {
        let frame = b.frame(d);
        let p = coord(&frame, x * c.layout_sign(d), 0.);
        ground(p.x, p.z) - frame.y
    };
    let free = |d: f64, x: f64| {
        let p = b.coord(d, x, 0.);
        (land.planting_clear)(p.x, p.z, 1.)
    };
    // Everything is found at fixed distances, so neighbouring sections meet.
    let first = (a / STEP).floor();
    let count = ((z / STEP).ceil() - first) as usize;
    let node = |i: f64| js::min(c.length, (first + i) * STEP);
    let across = |d: f64| {
        let (l, r) = (left(d) - wall, right(d) + wall);
        Row { left: l, right: r, low: js::min_of([level(d, l), level(d, (l + r) / 2.), level(d, r)]) }
    };
    let rows: Vec<Row> = (0..=count).map(|i| across(node(i as f64))).collect();
    // As high as the front of the portal. The ground is cut out below this.
    let top = lining + 1.45;
    if rows.iter().all(|r| r.low >= top) {
        return;
    }
    // Round off the line of the wall round a corner of a road.
    let room: Vec<[f64; 2]> = (0..count + 13)
        .map(|j| {
            let i = j as f64 - 6.;
            let d = js::max(0., node(i));
            let r = if i >= 0. && i <= count as f64 { rows[i as usize] } else { across(d) };
            let firm = smoothstep(-4.2, -2.4, r.low);
            [-1., 1.].map(|s| {
                if firm == 0. {
                    return 0.;
                }
                let edge = if s < 0. { r.left } else { r.right };
                let mut q = 0.;
                while q < WIDEST && free(d, edge + s * (q + 1.5)) {
                    q += 1.5;
                }
                q * firm
            })
        })
        .collect();
    let sites: Vec<Site> = rows
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let d = node(i as f64);
            let width = [0, 1].map(|k| {
                let (s, edge) = if k == 1 { (1., r.right) } else { (-1., r.left) };
                let mut limit = 0.;
                for j in 3..=9 {
                    limit += js::min_of(room[i + j - 3..i + j + 4].iter().map(|v| v[k])) / 7.;
                }
                if limit < 3. {
                    return 0.;
                }
                let mut q = 0.;
                while q < limit && top - q / FALL > level(d, edge + s * q) {
                    q += 1.5;
                }
                js::min(q, limit)
            });
            // Leave only the structure under a road over the bore, or in a river.
            let mid = (r.left + r.right) / 2.;
            let p = b.coord(d, mid, 0.);
            let bare = !free(d, mid) && (r.low > lining || land.rail_pier_clear.as_ref().is_some_and(|f| f(p.x, p.z, 1.)));
            let crest = if bare { js::max(lining + 0.35, js::min(top, level(d, mid) - 0.1)) } else { top };
            Site { row: r, crest, width }
        })
        .collect();
    let blend = |d: f64, pick: &dyn Fn(&Site) -> f64| {
        let u = d / STEP - first;
        let i = js::max(0., js::min(count as f64 - 1., u.floor()));
        let t = u - i;
        pick(&sites[i as usize]) * (1. - t) + pick(&sites[i as usize + 1]) * t
    };
    let crest = |d: f64| blend(d, &|s| s.crest);
    let earth = |d: f64, x: f64, _: f64| 0.92 + 0.1 * js::cos(x * 0.41 + d * 0.23) + 0.07 * js::sin(d * 0.11 - x * 0.3);
    // Runs of cells which look the same.
    let runs = |test: &dyn Fn(usize) -> bool, draw: &dyn Fn(f64, f64)| {
        let mut i = 0;
        while i < count {
            if !test(i) {
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < count && test(j) {
                j += 1;
            }
            let from = js::max(a, (first + i as f64) * STEP);
            let to = js::min(z, (first + j as f64) * STEP);
            if to > from + 0.001 {
                draw(from, to);
            }
            i = j;
        }
    };
    let shown = |i: usize| js::min(sites[i].row.low - sites[i].crest, sites[i + 1].row.low - sites[i + 1].crest) < 0.05;
    let aloft = |i: usize| js::min(sites[i].row.low, sites[i + 1].row.low) < -3.2;
    let l = |d: f64| blend(d, &|s| s.row.left);
    let r = |d: f64| blend(d, &|s| s.row.right);
    let middle = |d: f64| (l(d) + r(d)) / 2.;
    let half = |d: f64| (r(d) - l(d)) / SPAN;
    let roof = |d: f64, _: f64, _: f64| crest(d);
    runs(&|i| shown(i) && !aloft(i), &|from, to| {
        let o = Sweep { shift: Some(&middle), lum: Some(&earth), stretch: Some(&half), height: Some(&roof), ..Default::default() };
        b.sweep_with(super::season::turf(b, Mat::STONE), from, to, &LID, GRASS, 4., STEP, o);
    });
    runs(&|i| shown(i) && aloft(i), &|from, to| {
        let o = Sweep { shift: Some(&middle), stretch: Some(&half), height: Some(&roof), ..Default::default() };
        b.sweep_with(Mat::CEMENT, from, to, &LID, 0xaeaca4, 3., STEP, o);
        let under = [P(-SPAN / 2., UNDERSIDE), P(SPAN / 2., UNDERSIDE)];
        let o = Sweep { shift: Some(&middle), stretch: Some(&half), ..Default::default() };
        b.sweep_with(Mat::CEMENT, from, to, &under, 0x6d6b65, 3., STEP, o);
        let mut k = (from / 6.).ceil();
        while k * 6. < to {
            let d = k * 6.;
            let h = crest(d) - UNDERSIDE;
            for x in [l(d), r(d)] {
                b.box_(Mat::CEMENT, d, x, UNDERSIDE + h / 2., 0.24, h + 0.12, 0.5, 0xb2afa6);
            }
            k += 1.;
        }
        let mut k = (from / 24.).ceil();
        while k * 24. < to {
            let d = k * 24.;
            k += 1.;
            let x = middle(d);
            let foot = level(d, x);
            let p = b.coord(d, x, 0.);
            if foot > -4.4 || !land.rail_pier_clear.as_ref().is_some_and(|f| f(p.x, p.z, 2.2)) {
                continue;
            }
            b.box_(Mat::COLUMN, d, x, (foot - 1. + UNDERSIDE - 0.9) / 2., 2.5, UNDERSIDE - 0.9 - foot + 1., 1.7, 0x969086);
            b.box_(Mat::CEMENT, d, x, UNDERSIDE - 0.5, half(d) * SPAN - 0.7, 1., 2.1, 0x969086);
        }
    });
    for (k, s) in [-1., 1.].into_iter().enumerate() {
        let edge = |d: f64| if s < 0. { l(d) } else { r(d) };
        let width = |d: f64| blend(d, &|o| o.width[k]);
        let shape = [0., 0.25, 0.5, 0.75, 1.].map(|u| P(u * s * SPAN, 0.));
        let scale = |d: f64| width(d) / SPAN;
        let slope = |d: f64, u: f64| {
            let w = width(d);
            let y = crest(d) - u * w / FALL;
            if u < 1. {
                return y;
            }
            let g = level(d, edge(d) + s * w);
            if y - g < 1. { js::min(y, g - 0.4) } else { y }
        };
        let bank = |d: f64, x: f64, _: f64| slope(d, x * s / SPAN);
        runs(&|i| shown(i) && sites[i].width[k] + sites[i + 1].width[k] > 0., &|from, to| {
            let o = Sweep { shift: Some(&edge), lum: Some(&earth), stretch: Some(&scale), height: Some(&bank), ..Default::default() };
            b.sweep_with(super::season::turf(b, Mat::STONE), from, to, &shape, GRASS, 4., STEP, o);
        });
        // The wall stands at the foot of the slope, or right beside the bore.
        let toe = |d: f64| edge(d) + s * width(d);
        let foot = |d: f64| {
            let g = level(d, toe(d));
            if g > -3.2 { g - 1. } else { UNDERSIDE }
        };
        let face = |d: f64, _: f64, y: f64| {
            let f = foot(d);
            if y != 0. { js::max(f, slope(d, 1.)) } else { f }
        };
        runs(&shown, &|from, to| {
            let o = Sweep { shift: Some(&toe), height: Some(&face), ..Default::default() };
            b.sweep_with(Mat::CEMENT, from, to, &[P(0., 1.), P(0., 0.)], 0xbfbcb2, 3., STEP, o);
        });
        let tall: Vec<bool> = (0..=count)
            .map(|i| {
                let d = (first + i as f64) * STEP;
                slope(d, 1.) - level(d, toe(d)) > 1.2
            })
            .collect();
        let coping = |d: f64, _: f64, y: f64| slope(d, 1.) + y;
        runs(&|i| shown(i) && tall[i] && tall[i + 1], &|from, to| {
            let o = Sweep { shift: Some(&toe), height: Some(&coping), ..Default::default() };
            let points = [P(-0.16, -0.2), P(-0.16, 0.34), P(0.16, 0.34), P(0.16, -0.2)];
            b.sweep_with(Mat::CEMENT, from, to, &points, 0xb9b6ab, 2., STEP, o);
        });
        // A wing wall closes the end of the bank beside the mouth.
        for &[d, ..] in &c.track.zones {
            if js::abs(d - a) > 0.001 && js::abs(d - z) > 0.001 || width(d) < 0.1 {
                continue;
            }
            for i in 0..4 {
                let x = |u: f64| edge(d) + s * u * width(d);
                let (u, v) = (i as f64 / 4., (i + 1) as f64 / 4.);
                let base = |u: f64| js::min(level(d, x(u)) - 1., slope(d, u));
                b.quad(
                    Mat::CEMENT,
                    b.coord(d, x(u), base(u)),
                    b.coord(d, x(v), base(v)),
                    b.coord(d, x(v), slope(d, v) + 0.12),
                    b.coord(d, x(u), slope(d, u) + 0.12),
                    0x9f9c92,
                    3.,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};
    use crate::scene::verge::{VergeLand, set_verge_land};

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        check("scene/tunnel-cover", |_, input| {
            let c = &course(input);
            let part = |q: Vec<f64>| {
                let [a, z, narrow, gap, lift] = q[..] else { panic!("five numbers") };
                let base = c.frame(a).y + lift;
                set_verge_land(c, VergeLand {
                    roof_at: None,
                    street: None,
                    yard: None,
                    ground: Some(Box::new(move |x, z| base + 4. * js::sin(x * 0.031 + z * 0.017))),
                    planting_clear: Box::new(|x, z, w| js::sin(x * 0.05) * js::cos(z * 0.07) * 20. + 14. > w),
                    rail_pier_clear: Some(Box::new(|x, _, w| js::sin(x * 0.02) * 9. + 6. > w)),
                    water: None,
                    joins: None,
                });
                let b = Batch::new(c, &kit, "");
                tunnel_cover(&b, a, z, narrow != 0., &|_| 0., &|d| gap + 0.3 * js::sin(d * 0.01));
                model(&b.finish(), &kit)
            };
            Value::object([("parts", input["parts"].list().iter().map(Value::nums).map(part).collect::<Vec<_>>().into())])
        });
    }

    /// `cargo test -p seoul-port --release --lib -- --ignored --nocapture cost_of_a_cover`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_cover() {
        let web = crate::oracle::web("scene/tunnel-cover");
        let kit = Surfaces::open();
        let mut times = vec![];
        for (_, value) in web.entries() {
            let c = &course(&value["input"]);
            for q in value["input"]["parts"].list().iter().map(Value::nums) {
                let [a, z, narrow, gap, lift] = q[..] else { panic!("five numbers") };
                let base = c.frame(a).y + lift;
                set_verge_land(c, VergeLand {
                    roof_at: None,
                    street: None,
                    yard: None,
                    ground: Some(Box::new(move |x, z| base + 4. * js::sin(x * 0.031 + z * 0.017))),
                    planting_clear: Box::new(|_, _, _| true),
                    rail_pier_clear: Some(Box::new(|_, _, _| true)),
                    water: None,
                    joins: None,
                });
                let build = || {
                    let start = std::time::Instant::now();
                    let b = Batch::new(c, &kit, "");
                    tunnel_cover(&b, a, z, narrow != 0., &|_| 0., &|_| gap);
                    std::hint::black_box(b.finish());
                    start.elapsed().as_secs_f64() * 1000.
                };
                times.push((0..20).map(|_| build()).fold(f64::INFINITY, f64::min));
            }
        }
        times.sort_by(f64::total_cmp);
        let n = times.len();
        println!("{n} covers: median {:.2}, 95% {:.2}, worst {:.2} ms", times[n / 2], times[n * 95 / 100], times[n - 1]);
    }

    /// The same over the real ground and roads of three lines.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_on_real_ground() {
        use crate::scene::clearance::Clearance;
        use crate::scene::mountain_tunnel::mountain_section;
        use crate::scene::seoul_land::{LandData, SeoulLand};
        use crate::scene::way::{gap_at, is_tube};
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        let data = LandData::load().unwrap();
        let kit = Surfaces::open();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["K1", "Kd", "K4"] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            let c = Arc::new(crate::course::Course::new(&plan.line, plan.dir, &tracks));
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            land.attach_verges();
            let mut times = vec![];
            for a in js::upto(0., c.length, 60.) {
                let z = js::min(c.length, a + 60.);
                let mouths = c.track.zones.iter().map(|q| q[0]).filter(|m| *m > a && *m < z);
                let cuts: Vec<f64> = [a].into_iter().chain(mouths).chain([z]).collect();
                for w in cuts.windows(2) {
                    let mid = (w[0] + w[1]) / 2.;
                    if !c.tunnel(mid) || mountain_section(&c, mid) {
                        continue;
                    }
                    let mut drawn = false;
                    let mut build = || {
                        let start = std::time::Instant::now();
                        let b = Batch::new(&c, &kit, "");
                        tunnel_cover(&b, w[0], w[1], is_tube(&c, mid), &|_| 0., &|d| gap_at(&c, d));
                        drawn = !std::hint::black_box(b.finish()).draws.is_empty();
                        start.elapsed().as_secs_f64() * 1000.
                    };
                    let best = (0..10).map(|_| build()).fold(f64::INFINITY, f64::min);
                    if drawn {
                        times.push((best, w[0]));
                    }
                }
            }
            times.sort_by(|p, q| p.0.total_cmp(&q.0));
            let n = times.len();
            println!("{key}, {n} covers: median {:.2}, 95% {:.2}, worst {:.2} ms at {:.0} m", times[n / 2].0, times[n * 95 / 100].0, times[n - 1].0, times[n - 1].1);
        }
    }
}
