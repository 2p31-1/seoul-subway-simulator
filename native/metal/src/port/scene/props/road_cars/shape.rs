//! Turns the panels of a near body into pressed sheet metal: long panels are
//! divided and bowed, and the normals run on over every bend. Seams, handles
//! and lamps move with the panel under them, since all of it is a function
//! of the place alone. The bow depths are estimates. Wheels, plates and the
//! faces under the brake overlay stay where the traffic code expects them.
use super::*;
use crate::geom::{Extra, ExtraData, Vertex, color};
use crate::scene::props::form::soften;
use std::collections::HashMap;

/// What the bows of one body refer to.
#[derive(Clone, Copy)]
struct Bow {
    /// Half width at the waist, height of the waist and of the roof.
    side: f64,
    waist: f64,
    roof: f64,
    /// Middle and half length of the roof.
    top: [f64; 2],
    /// Rise of the bonnet and of the roof.
    crown: [f64; 2],
    nose: f64,
    axles: [f64; 2],
    screen: f64,
    /// Depth of the flank, and of the rear window against the front one.
    flank: f64,
    back: f64,
}

fn bow(kind: RoadVehicle) -> Option<Bow> {
    use RoadVehicle::*;
    let car = Bow {
        side: 0.93,
        waist: 0.94,
        roof: 1.44,
        top: [-0.32, 0.50],
        crown: [0.028, 0.034],
        nose: 2.41,
        axles: [-1.42, 1.44],
        screen: 0.070,
        flank: 0.020,
        back: 0.6,
    };
    Some(match kind {
        Sedan | Taxi => car,
        Kia => Bow { nose: 2.23, axles: [-1.455, 1.285], roof: 1.42, top: [-0.38, 0.44], ..car },
        Suv => Bow { waist: 1.03, roof: 1.70, top: [-0.72, 1.1], crown: [0.026, 0.026], nose: 2.36, axles: [-1.46, 1.44], ..car },
        Van => Bow {
            side: 0.99,
            waist: 1.04,
            roof: 1.97,
            top: [-0.53, 1.8],
            crown: [0.022, 0.024],
            nose: 2.61,
            axles: [-1.6375, 1.6375],
            screen: 0.085,
            ..car
        },
        // The cab only. The bed and its boards are flat.
        Truck => Bow {
            side: 0.87,
            waist: 1.121,
            roof: 1.95,
            top: [1.20, 0.42],
            crown: [0., 0.018],
            nose: 2.564,
            axles: [1.388, -1.252],
            screen: 0.075,
            flank: 0.,
            back: 0.,
        },
        Blue | Green => return None,
    })
}

fn ramp(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Bow {
    fn bend(&self, [x, y, z]: Point) -> Point {
        let across = |w: f64| 1. - (x / w).powi(2).min(1.);
        // The flank swells between the axles and never under a wheel arch.
        let clear = self.axles.iter().map(|a| ramp(0.36, 0.72, js::hypot(&[z - a, y - 0.34]))).fold(1., f64::min);
        let level = (1. - ((y - self.waist * 0.60) / (self.waist * 0.40)).powi(2)).max(0.);
        let swell = self.flank * level * clear * (1. - (z / 2.2).powi(2)).max(0.) * ramp(0.6, 1., x.abs() / self.side);
        // Bonnet, forward of the scuttle and above the lamps.
        let bonnet = self.crown[0] * across(self.side * 0.92) * ramp(0.95, 1.5, z) * ramp(self.waist - 0.30, self.waist - 0.10, y)
            * (1. - ramp(self.waist + 0.02, self.waist + 0.16, y));
        let on_roof = ramp(self.roof - 0.13, self.roof - 0.01, y);
        let [middle, half] = self.top;
        let along = 1. - ((z - middle) / (half * 1.5)).powi(2).min(1.);
        let roof = self.crown[1] * on_roof * (0.72 * across(self.side * 0.70) + 0.28 * along);
        // Both screens bulge in plan, the front one more.
        let glass = ramp(self.waist - 0.01, self.waist + 0.10, y) * (1. - on_roof);
        let screen = self.screen * glass * across(self.side * 0.90) * (ramp(middle + half * 0.6, middle + half + 0.55, z) - self.back * ramp(-middle + half * 0.6, -middle + half + 0.55, -z));
        // The bumper is drawn back towards its corners.
        let nose = -0.042 * (1. - across(self.side)) * ramp(self.nose - 0.75, self.nose - 0.05, z) * (1. - glass);
        [x + x.signum() * swell, y + bonnet + roof, z + screen + nose]
    }
}

/// Everything known about one corner before the panels are divided.
#[derive(Clone, Copy)]
struct Corner {
    p: Point,
    uv: [f64; 2],
    tint: [f32; 3],
    finish: [f32; 2],
}
impl Corner {
    fn mix(a: &Self, b: &Self, t: f64) -> Self {
        Self {
            p: std::array::from_fn(|i| a.p[i] + (b.p[i] - a.p[i]) * t),
            uv: std::array::from_fn(|i| a.uv[i] + (b.uv[i] - a.uv[i]) * t),
            ..*a
        }
    }
}

/// Powers of two, so that a coarse edge has every other point of a fine one.
fn pieces(length: f64, step: f64) -> usize {
    ((length / step).ceil().max(1.) as usize).next_power_of_two().min(16)
}

/// `g` has four vertices for each panel, as `RoadKit::panel` writes them.
pub(super) fn pressed(g: Geometry, kind: RoadVehicle) -> Geometry {
    finished(g, bow(kind), false)
}
/// The same finish for a body of flat sheets.
pub(super) fn pressed_flat(g: Geometry) -> Geometry {
    finished(g, None, false)
}
/// The finish of a distant body. Its panels stay whole. On a car the light
/// runs over the folds a little, so that a bonnet does not flash as one sheet.
pub(super) fn far(g: Geometry, kind: RoadVehicle) -> Geometry {
    finished(g, None, bow(kind).is_some())
}
fn finished(g: Geometry, bow: Option<Bow>, round: bool) -> Geometry {
    let ExtraData::F32(finish) = &g.extra[0].data else { panic!("finish of the fleet") };
    let single = |hex: i32| color(hex).to_array().map(|c| c as f32);
    let liveries = [0x185ec1, 0x5eb430, 0xc73443].map(single);
    let coated = [0xf2f2ed, 0xe4eceb, 0xedeee9].map(single);
    let chrome = single(CHROME);
    let cloth = street::CLOTH.map(single);
    let near = |a: [f32; 3], b: [f32; 3], k: f32| (0..3).all(|i| (a[i] - b[i] * k).abs() < 2e-4);
    let mut out: Vec<Vertex> = vec![];
    let mut marks: Vec<[f32; 2]> = vec![];
    let mut groups: Vec<u64> = vec![];
    for (i, panel) in g.vertices.chunks_exact(4).enumerate() {
        let mut corners: [Corner; 4] = std::array::from_fn(|j| {
            let (v, k) = (&panel[j], 2 * (4 * i + j));
            let mut tint = v.color;
            // The kit darkens the foot of every single panel, which shows as
            // a stripe along each fold. Take it back.
            if finish[k] == 1. {
                tint = [1.; 3];
            } else if let Some(paint) = liveries.iter().find(|c| near(tint, **c, 0.83)) {
                tint = *paint;
            }
            let plain = finish[k] == 0. && finish[k + 1] == 0.;
            let coat = if plain && (liveries.contains(&tint) || coated.contains(&tint)) {
                0.002
            } else if plain && near(tint, chrome, 1.) {
                0.005
            } else if plain && cloth.contains(&tint) {
                0.0002
            } else {
                finish[k + 1]
            };
            Corner { p: v.position.map(f64::from), uv: v.uv.map(f64::from), tint, finish: [finish[k], coat] }
        });
        // Every other pane of a city bus shows the riders the other way round.
        if corners[0].finish[1] == -2. {
            let middle = corners.iter().map(|q| q.p[2]).sum::<f64>() / 4.;
            if (middle / 1.3).floor().rem_euclid(2.) == 1. {
                corners.iter_mut().for_each(|q| q.uv[0] = 1. - q.uv[0]);
            }
        }
        let [a, b, c, d] = &corners;
        let far = |a: &Corner, b: &Corner| js::hypot(&[a.p[0] - b.p[0], a.p[1] - b.p[1], a.p[2] - b.p[2]]);
        let (across, up) = (js::max(far(a, b), far(d, c)), js::max(far(a, d), far(b, c)));
        // Sheet metal and glass, and trim long enough to sink into the bow.
        let skin = js::min(across, up) > 0.03 && (a.finish[0] == 1. || a.finish[1] == -1.);
        // A panel out of reach of every bow stays whole.
        let bends = |bow: Bow| {
            (0..25).any(|i| {
                let (s, t) = ((i % 5) as f64 / 4., (i / 5) as f64 / 4.);
                let p = Corner::mix(&Corner::mix(a, b, s), &Corner::mix(d, c, s), t).p;
                bow.bend(p) != p
            })
        };
        let large = (skin || js::max(across, up) > 0.5) && bow.is_some_and(bends);
        let (n, m) = if large {
            (pieces(across, 0.34), pieces(up, 0.34))
        } else {
            (1, 1)
        };
        let bent = |q: &Corner| Corner { p: bow.map_or(q.p, |bow| bow.bend(q.p)), ..*q };
        // A point on an edge. The neighbour may be divided more finely, so
        // the number of bends depends on the edge alone, and points between
        // them lie on the straight line: no gaps and no steps.
        let along = |a: &Corner, b: &Corner, t: f64| {
            let n = pieces(far(a, b), 0.34) as f64;
            let i = js::min((t * n).floor(), n - 1.);
            Corner::mix(&bent(&Corner::mix(a, b, i / n)), &bent(&Corner::mix(a, b, (i + 1.) / n)), t * n - i)
        };
        let mut hash = 0_u64;
        for v in a.tint.iter().chain(&a.finish) {
            hash = hash.wrapping_mul(0x100_0000_01b3) ^ v.to_bits() as u64;
        }
        for row in 0..m {
            for col in 0..n {
                let at = |i: usize, j: usize| {
                    // Whole panels keep the exact numbers they came with.
                    match (n * m, i, j) {
                        (1, 0, 0) => return bent(a),
                        (1, 1, 0) => return bent(b),
                        (1, 1, 1) => return bent(c),
                        (1, 0, 1) => return bent(d),
                        _ => {}
                    }
                    let (s, t) = (i as f64 / n as f64, j as f64 / m as f64);
                    if j == 0 {
                        along(a, b, s)
                    } else if j == m {
                        along(d, c, s)
                    } else if i == 0 {
                        along(a, d, t)
                    } else if i == n {
                        along(b, c, t)
                    } else {
                        bent(&Corner::mix(&Corner::mix(a, b, s), &Corner::mix(d, c, s), t))
                    }
                };
                let q = [at(col, row), at(col + 1, row), at(col + 1, row + 1), at(col, row + 1)];
                for j in [0, 1, 2, 0, 2, 3] {
                    let (tint, finish) = (q[j].tint, q[j].finish);
                    out.push(Vertex::at(q[j].p, q[j].uv).with_color(tint.map(f64::from)));
                    marks.push(finish);
                    groups.push(hash);
                }
            }
        }
    }
    // Pressings turn by up to 60° in one fold of this mesh.
    let rounded = round.then(|| {
        let mut all = out.clone();
        // Glass turns with the metal around it.
        soften(&mut all, -0.3, |_| 0);
        all
    });
    soften(&mut out, 0.48, |i| groups[i]);
    for (v, r) in out.iter_mut().zip(rounded.iter().flatten()) {
        let n: [f32; 3] = std::array::from_fn(|i| v.normal[i] + 0.35 * r.normal[i]);
        let l = n.iter().map(|c| c * c).sum::<f32>().sqrt();
        v.normal = n.map(|c| c / l);
    }
    for (v, mark) in out.iter_mut().zip(&marks) {
        // Sills and valances see the road instead of the sky.
        if mark[0] == 1. {
            let shade = 0.66 + 0.34 * ramp(0.12, 0.62, v.position[1] as f64) as f32;
            v.color = v.color.map(|c| c * shade);
        }
    }
    join(out, marks, g.has)
}

/// Share the vertices that agree in everything.
fn join(list: Vec<Vertex>, marks: Vec<[f32; 2]>, has: crate::geom::Has) -> Geometry {
    let mut seen: HashMap<[u32; 13], u32> = HashMap::new();
    let (mut vertices, mut indices, mut finish) = (vec![], vec![], vec![]);
    for (v, mark) in list.into_iter().zip(marks) {
        let mut key = [0; 13];
        let numbers = v.position.iter().chain(&v.uv).chain(&v.normal).chain(&v.color).chain(&mark);
        key.iter_mut().zip(numbers).for_each(|(k, n)| *k = (n + 0.).to_bits());
        indices.push(*seen.entry(key).or_insert_with(|| {
            vertices.push(v);
            finish.extend(mark);
            vertices.len() as u32 - 1
        }));
    }
    Geometry { vertices, indices, has, extra: vec![Extra::f32("finish", 2, finish)], ..Geometry::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The overlay of the brake lamps, the plates and the mirrors.
    #[test]
    fn fixed_places_do_not_move() {
        for kind in [RoadVehicle::Sedan, RoadVehicle::Taxi, RoadVehicle::Kia, RoadVehicle::Suv, RoadVehicle::Van, RoadVehicle::Truck] {
            let bow = bow(kind).unwrap();
            for p in [[0.644, 0.621, -2.383], [0., 0.415, bow.nose], [0.876, 0.9, -2.64], [0.9, 0., bow.axles[0]]] {
                let q = bow.bend(p);
                assert!((0..3).all(|i| (q[i] - p[i]).abs() < 0.0005), "{kind:?} {p:?} {q:?}");
            }
        }
    }
    #[test]
    fn a_whole_side_of_a_car_has_no_stripes() {
        let g = pressed(sedan_mesh(), RoadVehicle::Sedan);
        let ExtraData::F32(finish) = &g.extra[0].data else { panic!() };
        for (i, v) in g.vertices.iter().enumerate() {
            if finish[2 * i] == 1. && v.position[1] > 0.63 {
                assert!(v.color.iter().all(|c| *c > 0.99));
            }
        }
    }
    /// Neighbouring panels have the same points on the edge they share.
    #[test]
    fn panels_meet_without_steps() {
        let g = pressed(sedan_mesh(), RoadVehicle::Sedan);
        let ExtraData::F32(finish) = &g.extra[0].data else { panic!() };
        // On the flank between the axles, below the waist.
        let flank = |i: u32| {
            let [x, y, z] = g.vertices[i as usize].position;
            finish[2 * i as usize] == 1. && x > 0.8 && (0.36..0.93).contains(&y) && (-0.9..0.9).contains(&z)
        };
        let paint: Vec<&[u32]> = g.indices.chunks_exact(3).filter(|t| t.iter().all(|i| flank(*i))).collect();
        assert!(paint.len() > 60, "{}", paint.len());
        for t in &paint {
            for k in 0..3 {
                let [a, b] = [t[k], t[(k + 1) % 3]].map(|i| g.vertices[i as usize].position.map(f64::from));
                let long = js::hypot(&[b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
                for v in paint.iter().flat_map(|t| t.iter()) {
                    let p = g.vertices[*v as usize].position.map(f64::from);
                    let s = (0..3).map(|i| (p[i] - a[i]) * (b[i] - a[i])).sum::<f64>() / long / long;
                    let off: [f64; 3] = std::array::from_fn(|i| p[i] - a[i] - (b[i] - a[i]) * s);
                    // Close to the edge in side view, so on it in depth too.
                    if (0.02..0.98).contains(&s) && js::hypot(&[off[1], off[2]]) < 1e-5 {
                        assert!(off[0].abs() < 2e-4, "{a:?} {b:?} {p:?}");
                    }
                }
            }
        }
    }
    fn sedan_mesh() -> Geometry {
        let kit = road_kit(false, false);
        sedan::build(&kit, false, false);
        kit.complete()
    }
}
