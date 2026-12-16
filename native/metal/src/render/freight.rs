//! Scenic opposing traffic, not a reconstruction of a freight timetable.
use super::{Drive, Mat4, Mesh, Route, Shape, Vec3, g, model};
use glam::vec3 as v;

pub(super) const CARS: usize = 15;
const PITCH: f32 = 19.8;
const SPEED: f64 = 17.;
const PERIOD: f64 = 1200.;

enum Wagon {
    Cement(u32),
    // Container centre, length and paint. No loads leaves the frame exposed.
    Flat(&'static [(f32, f32, u32)]),
}

const CEMENT: &[Wagon] = &[Wagon::Cement(0xaaa9a4), Wagon::Cement(0x918f89)];
const INTERMODAL: &[Wagon] = &[
    Wagon::Flat(&[(-3.05, 12.15, 0x963f32), (6.1, 6.01, 0xd2cfc4)]),
    Wagon::Flat(&[(3.05, 12.15, 0x28567a)]),
    Wagon::Flat(&[]),
    Wagon::Flat(&[(-6.1, 6.01, 0x416856), (6.1, 6.01, 0xb48736)]),
    Wagon::Flat(&[(-6.1, 6.01, 0x28567a), (3.05, 12.15, 0x773949)]),
    Wagon::Flat(&[(0., 12.15, 0xbebdb5)]),
];

struct Corridor {
    start: f32,
    end: f32,
    anchor: f32,
    wagons: &'static [Wagon],
}

impl Corridor {
    fn for_route(r: &Route) -> Option<Self> {
        let (a, b, anchor, wagons) = match r.code.as_str() {
            "Kc" => ("망우", "지평", "덕소", CEMENT),
            "K1S" => ("구로", "천안", "의왕", INTERMODAL),
            "K1D" => ("구로", "병점", "의왕", INTERMODAL),
            _ => return None,
        };
        let at = |name: &str| r.stops.iter().find(|s| s.name == name).map(|s| s.d);
        let (a, b) = (at(a)?, at(b)?);
        Some(Self {
            start: a.min(b),
            end: a.max(b),
            anchor: at(anchor)?,
            wagons,
        })
    }

    fn head(&self, clock: f64, position: f32) -> f32 {
        // Select the nearest service, not a new train tied to the player's speed.
        let spacing = PERIOD * SPEED;
        let x = f64::from(self.anchor) + 220. - clock * SPEED;
        (x + ((f64::from(position) - x) / spacing).round() * spacing) as f32
    }
}

pub(super) struct Freight {
    corridor: Corridor,
    engine: Shape,
    wagons: Vec<Shape>,
    instances: Vec<(usize, u32)>,
}

impl Freight {
    pub fn new(device: &g::Device, r: &Route) -> Option<Self> {
        let corridor = Corridor::for_route(r)?;
        let wagons = corridor
            .wagons
            .iter()
            .map(|wagon| Shape::upload(device, vehicle(Some(wagon))))
            .collect();
        Some(Self {
            corridor,
            engine: Shape::upload(device, vehicle(None)),
            wagons,
            instances: Vec::with_capacity(CARS),
        })
    }

    pub fn update(&mut self, r: &Route, d: &Drive, matrices: &mut Vec<Mat4>) {
        self.instances.clear();
        let head = self.corridor.head(d.clock, d.position as f32);
        for car in 0..CARS {
            let at = head + car as f32 * PITCH;
            if at < self.corridor.start
                || at > self.corridor.end
                || (at - d.position as f32).abs() > 1600.
            {
                continue;
            }
            let mut f = r.sample(at);
            if f.gap < 3.4 {
                continue;
            }
            let rail = |s| {
                let p = r.sample(s);
                p.at(p.side * p.gap, 0., 0.)
            };
            let a = rail(at - 6.5);
            let b = rail(at + 6.5);
            f.p = (a + b) * 0.5;
            f.f = (a - b).normalize_or(-f.f);
            f.r = f.f.cross(f.up).normalize_or(-f.r);
            f.up = f.r.cross(f.f);
            self.instances.push((car, matrices.len() as u32));
            matrices.push(model(f, 1.));
        }
    }
    pub fn draw(&self, pass: &mut g::RenderPass) {
        for &(car, index) in &self.instances {
            let shape = if car == 0 {
                &self.engine
            } else {
                &self.wagons[(car - 1) % self.wagons.len()]
            };
            shape.draw(pass, index);
        }
    }
}

fn vehicle(wagon: Option<&Wagon>) -> Mesh {
    let mut m = Mesh::default();
    let steel = 0x393735;
    if wagon.is_none() {
        m.box_at(v(0., 1., 0.), v(2.75, 0.28, 19.2), steel);
    } else {
        for x in [-1.26, 1.26] {
            m.box_at(v(x, 0.97, 0.), v(0.19, 0.34, 19.2), steel);
        }
        for i in -6..=6 {
            m.box_at(v(0., 1., i as f32 * 1.55), v(2.4, 0.26, 0.24), steel);
        }
        m.box_at(v(0., 1.06, 0.), v(0.66, 0.16, 19.2), 0x555453);
    }
    m.box_at(v(0., 0.81, 0.), v(0.42, 0.34, PITCH), 0x282727);
    for s in [-1., 1.] {
        let z = s * 6.5;
        m.box_at(v(0., 0.61, z), v(2.15, 0.46, 3.56), 0x292a2c);
        for x in [-0.77, 0.77] {
            for dz in [-1.18, 1.18] {
                let center = v(x, 0.44, z + dz);
                let rim = |i: i32| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
                    center + v(0., cos * 0.44, sin * 0.44)
                };
                let width = Vec3::X * x.signum() * 0.13;
                for i in 0..12 {
                    let (a, b) = (rim(i), rim(i + 1));
                    m.quad(a, b, b + width, a + width, 0x686460);
                    m.quad(center + width, a + width, b + width, center + width, steel);
                }
            }
        }
    }
    if let Some(Wagon::Cement(paint)) = wagon {
        cement(&mut m, *paint);
    } else if let Some(Wagon::Flat(loads)) = wagon {
        for &(z, len, paint) in *loads {
            m.box_at(v(0., 2.44, z), v(2.43, 2.59, len), paint);
            for s in [-1., 1.] {
                for j in 0..(len / 0.31) as i32 {
                    m.box_at(
                        v(s * 1.22, 2.44, z - len * 0.5 + 0.18 + j as f32 * 0.31),
                        v(0.038, 2.39, 0.104),
                        paint,
                    );
                }
                for y in [1.21, 3.68] {
                    m.box_at(v(s * 1.22, y, z), v(0.07, 0.12, len), paint);
                }
                for x in [-0.94, -0.22, 0.22, 0.94] {
                    m.box_at(
                        v(x, 2.44, z + s * (len * 0.5 + 0.02)),
                        v(0.035, 2.46, 0.045),
                        0x858078,
                    );
                }
            }
        }
    } else {
        m.box_at(v(0., 2.44, 0.), v(3., 2.67, 18.96), 0xdddcd5);
        m.box_at(v(0., 3.87, 0.), v(2.72, 0.24, 18.76), 0x65686a);
        for s in [-1., 1.] {
            m.box_at(v(0., 1.56, s * 8.58), v(3.04, 0.88, 1.86), 0xb83c35);
            m.box_at(v(0., 2.97, s * 9.5), v(2.84, 1.04, 0.11), 0x192632);
            m.box_at(v(0., 2.97, s * 9.57), v(0.09, 1.06, 0.07), 0x68717b);
            m.box_at(v(s * 1.51, 2.27, 0.), v(0.05, 0.46, 19.), 0x1a4780);
            for end in [-1., 1.] {
                m.box_at(v(s * 1.52, 3., end * 8.36), v(0.05, 0.91, 1.68), 0x263644);
                m.box_at(
                    v(s * 1.08, 1.71, end * 9.53),
                    v(0.31, 0.19, 0.08),
                    if end < 0. { 0x1fffbd0 } else { 0x562322 },
                );
            }
            for j in 0..9 {
                m.box_at(
                    v(s * 1.515, 2.64 + j as f32 * 0.104, 0.),
                    v(0.05, 0.066, 11.54),
                    0x505864,
                );
            }
            let knee = v(0., 4.64, s * 6.3);
            m.beam(v(0., 3.99, s * 4.55), knee, 0.08, 0.08, steel);
            m.beam(knee, v(0., 5.19, s * 4.8), 0.058, 0.06, steel);
            m.box_at(v(0., 5.22, s * 4.8), v(1.74, 0.058, 0.13), steel);
        }
    }
    m
}

fn cement(m: &mut Mesh, paint: u32) {
    // Revolve the tank profile about the wagon axis, including the dished ends.
    let profile = [
        (-8.52, 0.),
        (-8.46, 0.68),
        (-8.28, 1.17),
        (-8., 1.4),
        (8., 1.4),
        (8.28, 1.17),
        (8.46, 0.68),
        (8.52, 0.),
    ];
    let steel = 0x605f5b;
    for i in 0..32 {
        let radial = |j: i32| {
            let (s, c) = (j as f32 * std::f32::consts::TAU / 32.).sin_cos();
            v(c, s, 0.)
        };
        let (a, b) = (radial(i), radial(i + 1));
        let point = |dir: Vec3, (z, radius): (f32, f32)| v(0., 2.53, z) + dir * radius;
        for pair in profile.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let mut face = [point(a, p), point(b, p), point(b, q), point(a, q)];
            // Keep the first three vertices distinct for the normal at each pole.
            if p.1 == 0. {
                face.rotate_left(1);
            }
            m.tinted_quad(face, [paint; 4]);
        }
        for z in [-7.8, -3.9, 0., 3.9, 7.8] {
            let p = (z - 0.05, 1.416);
            let q = (z + 0.05, 1.416);
            m.quad(point(a, p), point(b, p), point(b, q), point(a, q), 0x797975);
        }
    }
    for z in [-6.5, 6.5] {
        m.box_at(v(0., 1.36, z), v(2.38, 0.48, 1.14), steel);
        m.box_at(v(0., 1.12, z.signum() * 9.), v(2.7, 0.09, 1.1), steel);
    }
    for z in [-5., 0., 5.] {
        m.box_at(v(0., 3.99, z), v(0.73, 0.18, 0.73), steel);
    }
    for side in [-1., 1.] {
        let x = side * 1.04;
        m.box_at(v(x, 3.76, 0.), v(0.66, 0.09, 15.6), paint);
        m.box_at(v(x, 4.23, 0.), v(0.045, 0.045, 15.6), steel);
        for j in -3..=3 {
            m.box_at(v(x, 4., j as f32 * 2.58), v(0.045, 0.5, 0.045), steel);
        }
        for z in [-0.26, 0.26] {
            m.beam(
                v(side * 1.46, 1., z),
                v(side * 1.46, 3.76, z),
                0.05,
                0.05,
                steel,
            );
            m.beam(v(side * 1.46, 3.76, z), v(x, 4.23, z), 0.05, 0.05, steel);
        }
        for j in 0..10 {
            m.box_at(
                v(side * 1.46, 1.24 + j as f32 * 0.26, 0.),
                v(0.05, 0.05, 0.55),
                steel,
            );
        }
        m.box_at(v(side * 1.405, 2.75, 2.1), v(0.08, 0.45, 1.48), 0x383a39);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scheduled_meets_on_both_directions_only() {
        let mut count = 0;
        for r in Route::catalog().iter() {
            if let Some(c) = Corridor::for_route(r) {
                if r.code == "Kc" {
                    assert!(c.wagons.iter().all(|w| matches!(w, Wagon::Cement(_))));
                } else {
                    assert!(c.wagons.iter().any(|w| matches!(w, Wagon::Flat([]))));
                    assert!(c.wagons.iter().any(|w| matches!(w, Wagon::Flat([_]))));
                    assert!(c.wagons.iter().any(|w| matches!(w, Wagon::Flat([_, _]))));
                }
                count += 1;
                assert!(c.start < c.anchor && c.anchor < c.end);
                let head = c.head(43200., c.anchor);
                assert_eq!(head, c.head(43200. + PERIOD, c.anchor));
                assert!((head - c.head(43201., c.anchor) - 17.).abs() < 0.01);
                assert!(r.sample(head).gap >= 3.4);
            }
        }
        assert_eq!(count, 6);
    }
}
