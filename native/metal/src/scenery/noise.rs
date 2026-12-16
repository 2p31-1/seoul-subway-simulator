//! Profiles and station-relative spans come from src/seoul/noise.ts. The
//! outer rail is measured from the driving road, not the midpoint of a deck.
use super::{Frame, Land, Mesh, Route, Vec3, block, shade, solan};
use crate::{mesh::GLASS, route::NoiseRun};
use serde_json::Value;
use std::{collections::HashMap, sync::LazyLock};

struct Section {
    strips: Vec<(String, u32, Vec<[f32; 3]>)>,
    ribs: Vec<[f32; 4]>,
    post: u32,
    pitch: f32,
    foot: f32,
    knee: f32,
    top: f32,
    bend: f32,
    setback: f32,
    cast: bool,
}

static SECTIONS: LazyLock<HashMap<String, Section>> = LazyLock::new(|| {
    let data: HashMap<String, Value> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/noise.json"))).unwrap();
    data.into_iter()
        .map(|(key, v)| {
            let n = |field: &str| v[field].as_f64().unwrap() as f32;
            (
                key,
                Section {
                    strips: serde_json::from_value(v["strips"].clone()).unwrap(),
                    ribs: serde_json::from_value(v["ribs"].clone()).unwrap(),
                    post: v["post"].as_u64().unwrap() as u32,
                    pitch: n("pitch"),
                    foot: n("foot"),
                    knee: n("knee"),
                    top: n("top"),
                    bend: n("bend"),
                    setback: n("setback"),
                    cast: v["cast"].as_bool().unwrap(),
                },
            )
        })
        .collect()
});

// Anchor both grids at the run origin. The last post belongs to the final
// slice, all other 5 m boundaries are half open.
fn joints(run: &NoiseRun, lo: f32, hi: f32, pitch: f32, mut draw: impl FnMut(f32)) {
    let count = ((run.last - run.first) / pitch).ceil() as usize;
    let step = (run.last - run.first) / count as f32;
    for i in ((lo - run.first) / step).floor() as usize..=count {
        let d = if i == count {
            run.last
        } else {
            run.first + step * i as f32
        };
        if d > hi || (d == hi && hi < run.last) {
            break;
        }
        if d >= lo {
            draw(d)
        }
    }
}

fn slice(m: &mut Mesh, route: &Route, run: &NoiseRun, lo: f32, hi: f32) {
    let section = &SECTIONS[&run.style];
    let s = run.side;
    let frame = |d: f32| {
        let mut f = route.sample(d);
        // Plumb posts even where the running rails are canted.
        f.up = Vec3::Y;
        f.r = f.f.cross(f.up).normalize();
        f.f = f.up.cross(f.r);
        let x = (d - run.first) / (run.last - run.first) * (run.edge.len() - 1) as f32;
        let i = (x as usize).min(run.edge.len() - 2);
        let edge = run.edge[i] + (run.edge[i + 1] - run.edge[i]) * (x - i as f32);
        f.p += f.r * s * (edge + section.setback);
        f
    };
    let (a, b) = (frame(lo), frame(hi));
    let (foot, knee, top, post) = (section.foot, section.knee, section.top, section.post);
    let mut profile = |points: &[[f32; 3]], color: u32, flag: u32| {
        for pair in points.windows(2) {
            let [x, y, k] = pair[0];
            let [u, v, l] = pair[1];
            let (c, e) = (flag | shade(color, k), flag | shade(color, l));
            m.tinted_quad(
                [
                    a.at(s * x, y, 0.),
                    b.at(s * x, y, 0.),
                    b.at(s * u, v, 0.),
                    a.at(s * u, v, 0.),
                ],
                [c, c, e, e],
            )
        }
    };
    profile(
        &[
            [-0.17, -1.58, 0.28],
            [-0.17, foot, 0.82],
            [0.17, foot, 1.],
            [0.17, -1.58, 0.28],
        ],
        0xa49c8f,
        0,
    );
    profile(
        &[[2.6 - section.setback, -0.51, 1.], [-0.17, -0.51, 1.]],
        0x96948b,
        0,
    );
    for (key, color, points) in &section.strips {
        profile(points, *color, if key == "acrylic" { GLASS } else { 0 });
    }
    if !section.ribs.is_empty() {
        joints(run, lo, hi, 0.2, |d| {
            let f = frame(d);
            for &[y, h, u, v] in &section.ribs {
                let (p, q) = (f.at(s * (u - 0.036), y, 0.), f.at(s * (v - 0.036), h, 0.));
                let dz = f.f * 0.028;
                m.quad(p, p + dz, q + dz, q, post)
            }
        })
    }
    joints(run, lo, hi, section.pitch, |d| {
        let f = frame(d);
        if section.cast {
            return block(m, f, [0., 1.18, 0.], [0.316, 1.87, 0.029], 0x767778);
        }
        // H profile: two flanges and a darker web, without hidden end faces.
        let leg = |m: &mut Mesh, y, z, inset| {
            let base = f.at(0., y, 0.);
            let head = f.at(-s * inset, z, 0.);
            let dx = f.r * 0.087;
            let dz = f.f * 0.076;
            m.quad(
                base - dx,
                base + dx,
                head + dx,
                head - dx,
                shade(post, 0.64),
            );
            for shift in [-dx, dx] {
                m.quad(
                    base + shift - dz,
                    base + shift + dz,
                    head + shift + dz,
                    head + shift - dz,
                    post,
                )
            }
        };
        leg(m, foot, knee, 0.);
        if section.bend > 0. {
            leg(m, knee, top, section.bend)
        }
        block(m, f, [0., foot + 0.04, 0.], [0.255, 0.09, 0.26], 0x605e57);
    });
}

pub(super) fn screen(m: &mut Mesh, route: &Route, land: &Land, a: Frame, b: Frame, d: f32) {
    for side in [-1., 1.] {
        if route.code == "K1" && solan::screen(m, land, a, b, side) {
            continue;
        }
        for run in &route.noise {
            if run.side == side && run.first < d + 5. && run.last > d {
                slice(m, route, run, d.max(run.first), (d + 5.).min(run.last));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_noise_runs_are_outside_stops_and_use_glazing() {
        let mut seen = 0;
        for route in Route::catalog() {
            for run in &route.noise {
                assert!(run.first < run.last && run.side.abs() == 1.);
                assert!(run.edge.len() >= 2 && run.edge.iter().all(|x| x.is_finite()));
                assert!(route.stops.iter().all(|s| {
                    run.last < s.d - s.length / 2. || run.first > s.d + s.length / 2.
                }));
                let profile = &SECTIONS[&run.style];
                assert!(profile.setback - profile.bend > 2.9);
                let mut mesh = Mesh::default();
                slice(
                    &mut mesh,
                    &route,
                    run,
                    run.first,
                    run.last.min(run.first + 5.),
                );
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|v| v.position.iter().all(|x| x.is_finite()))
                );
                assert_eq!(
                    !mesh.glazing.is_empty(),
                    profile.strips.iter().any(|(key, _, _)| key == "acrylic")
                );
                if run.style == "clear" && matches!(route.code.as_str(), "Kf" | "KfG") {
                    assert_eq!(run.side, route.dir as f32);
                    assert_eq!(mesh.glazing.len(), 4 * 6);
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, 4);
    }
}
