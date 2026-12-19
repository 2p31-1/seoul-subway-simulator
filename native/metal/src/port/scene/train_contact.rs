//! Port of `src/scene/train-contact.ts`.
use crate::geom::{Matrix3, Matrix4, Vector3, v3};
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub car: usize,
    pub side: f64,
}
/// Smallest and largest corner of a bodyshell, in its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Vector3,
    pub max: Vector3,
}
impl Bounds {
    /// Whether an opaque part this big is the shell of a coach, and not a
    /// collector, a plate or part of the interior. Decided once, when the
    /// coach is built; the first such part is its shell.
    pub fn is_shell(&self, length: f64) -> bool {
        self.max.z - self.min.z > length * 0.65 && self.max.x - self.min.x > 1.5 && self.max.y - self.min.y > 1.5
    }
}
/// One coach as drawn in this frame.
#[derive(Clone, Copy, Debug)]
pub struct Coach {
    /// The coach and everything that contains it are shown.
    pub visible: bool,
    /// World transform of the coach at rail height, forward along -Z.
    pub anchor: Matrix4,
    /// World transform of the shell. The trailing cab is reversed.
    pub body: Matrix4,
    /// `None` when the coach has no opaque shell.
    pub shell: Option<Bounds>,
}
/// The train being driven.
#[derive(Clone, Copy)]
pub struct Player<'a> {
    pub cars: &'a [Coach],
    pub length: f64,
    pub width: f64,
    pub height: f64,
}
/// An intercity train: its coaches differ in length.
#[derive(Clone, Copy)]
pub struct Formation<'a> {
    pub cars: &'a [Coach],
    pub lengths: &'a [f64],
}

/// An oriented box, tested like `three/addons/math/OBB.js`.
#[derive(Clone, Copy)]
struct Obb {
    center: Vector3,
    half: Vector3,
    rotation: Matrix3,
}
impl Obb {
    /// A box of the body frame placed by `m`.
    fn new(center: Vector3, half: Vector3, m: Matrix4) -> Self {
        let e = m.elements;
        let mut sx = v3(e[0], e[1], e[2]).length();
        let sy = v3(e[4], e[5], e[6]).length();
        let sz = v3(e[8], e[9], e[10]).length();
        if m.determinant() < 0. {
            sx = -sx;
        }
        let mut r = *Matrix3::default().set_from_matrix4(m);
        for (i, inverse) in [1. / sx, 1. / sy, 1. / sz].into_iter().enumerate() {
            for j in 0..3 {
                r.elements[i * 3 + j] *= inverse;
            }
        }
        // Adding +0 turns -0 into 0, as multiplying by the identity did.
        let rotation = Matrix3 {
            elements: r.elements.map(|x| x + 0.),
        };
        let half = v3(half.x * sx.abs(), half.y * sy, half.z * sz);
        Self {
            center: *center.clone().apply_matrix4(m),
            half,
            rotation,
        }
    }
    fn basis(&self) -> [Vector3; 3] {
        [0, 3, 6].map(|i| *Vector3::default().from_array(&self.rotation.elements, i))
    }
    fn intersects(&self, other: &Self) -> bool {
        let (au, bu) = (self.basis(), other.basis());
        let ae = [self.half.x, self.half.y, self.half.z];
        let be = [other.half.x, other.half.y, other.half.z];
        let r = au.map(|a| bu.map(|b| a.dot(b)));
        let v = *Vector3::default().sub_vectors(other.center, self.center);
        let t = au.map(|a| v.dot(a));
        let abs = r.map(|row| row.map(|x| x.abs() + js::EPSILON));
        for i in 0..3 {
            if t[i].abs() > ae[i] + (be[0] * abs[i][0] + be[1] * abs[i][1] + be[2] * abs[i][2]) {
                return false;
            }
        }
        for i in 0..3 {
            let ra = ae[0] * abs[0][i] + ae[1] * abs[1][i] + ae[2] * abs[2][i];
            if (t[0] * r[0][i] + t[1] * r[1][i] + t[2] * r[2][i]).abs() > ra + be[i] {
                return false;
            }
        }
        // Cross products of the edges, in the order of the original.
        for i in 0..3 {
            let (p, q) = [(1, 2), (0, 2), (0, 1)][i];
            // The signs of the two terms alternate with the axis.
            let (m, n) = [(2, 1), (0, 2), (1, 0)][i];
            for j in 0..3 {
                let (u, w) = [(1, 2), (0, 2), (0, 1)][j];
                let ra = ae[p] * abs[q][j] + ae[q] * abs[p][j];
                let rb = be[u] * abs[i][w] + be[w] * abs[i][u];
                if (t[m] * r[n][j] - t[n] * r[m][j]).abs() > ra + rb {
                    return false;
                }
            }
        }
        true
    }
}

fn volume(car: &Coach, length: f64, spec: Option<&Player>) -> Option<Obb> {
    let Bounds { min, max } = car.shell?;
    // Stay inside the rigid body. Leave the bottom gear, roof equipment,
    // projecting trim and the space between coupled cars out of contact.
    let floor = js::max(min.y, 0.82);
    let roof = js::min(max.y, spec.map_or(3.72, |s| s.height)) - 0.2;
    let width = js::min(js::min(max.x, -min.x), spec.map_or(3.2, |s| s.width) / 2.) - 0.16;
    let end = js::min(js::min(length / 2., max.z), -min.z) - 0.28;
    if !(width > 0. && end > 0. && roof > floor) {
        return None;
    }
    let out = Obb::new(v3(0., (roof + floor) / 2., 0.), v3(width, (roof - floor) / 2., end), car.body);
    (out.center.length_sq().is_finite() && out.half.x > 0. && out.half.y > 0. && out.half.z > 0.).then_some(out)
}

fn position(car: &Coach) -> Vector3 {
    let e = car.anchor.elements;
    v3(e[12], e[13], e[14])
}
fn check(player: &Player, cars: &[Coach], lengths: Option<&[f64]>) -> Option<Contact> {
    for (j, other) in cars.iter().enumerate() {
        if !other.visible {
            continue;
        }
        let length = lengths.and_then(|l| l.get(j).copied()).unwrap_or(player.length);
        let reach = (length + player.length) * 0.5 + 3.;
        let mut ready = None;
        for (i, car) in player.cars.iter().enumerate() {
            if !car.visible {
                continue;
            }
            let (a, b) = (position(car), position(other));
            if a.distance_to_squared(b) > reach * reach {
                continue;
            }
            if ready.is_none() {
                ready = volume(other, length, if lengths.is_some() { None } else { Some(player) });
            }
            let Some(theirs) = &ready else { break };
            let Some(ours) = volume(car, player.length, Some(player)) else {
                continue;
            };
            // A chord across a tight bend can put the tip of a counter-service
            // coach inside the adjacent car's corner. Require the body centres
            // to share a lateral corridor as well as intersecting in 3D.
            // The trailing cab mesh is reversed. Use the anchor's right axis.
            let right = *Vector3::default().set_from_matrix_column(car.anchor, 0).normalize();
            let x = right.dot(*Vector3::default().sub_vectors(theirs.center, ours.center));
            if x.abs() >= ours.half.x + theirs.half.x || !ours.intersects(theirs) {
                continue;
            }
            return Some(Contact {
                car: i,
                side: if x < -1e-6 { -1. } else { 1. },
            });
        }
    }
    None
}

/// Contact with another rendered train, in the player's consist order.
/// `traffic` lists its cars, then the passing cars when it has any. A train
/// never includes the coaches of the player.
pub fn train_contact(player: &Player, traffic: &[&[Coach]], intercity: &[Formation]) -> Option<Contact> {
    traffic
        .iter()
        .find_map(|cars| check(player, cars, None))
        .or_else(|| intercity.iter().find_map(|train| check(player, train.cars, Some(train.lengths))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;

    #[test]
    fn the_same_coaches_touch_as_on_the_web() {
        crate::oracle::check("scene/train_contact", |_, input| {
            let touch = |row: &Value| {
                let far = row["far"].bool();
                let coach = |(i, c): (usize, &Value)| {
                    let mut world = Matrix4::new();
                    world.elements.copy_from_slice(&c["world"].nums());
                    let shell = Some(Bounds {
                        min: c["min"].vec3(),
                        max: c["max"].vec3(),
                    });
                    let shell = shell.filter(|b| b.is_shell(if far && i == 3 { 24.5 } else { 20. }));
                    Coach {
                        visible: c["visible"].bool(),
                        anchor: world,
                        body: world,
                        shell,
                    }
                };
                let cars: Vec<Coach> = row["cars"].list().iter().enumerate().map(coach).collect();
                let player = Player {
                    cars: &cars[..2],
                    length: 20.,
                    width: 3.1,
                    height: 3.8,
                };
                let others = &cars[2..];
                let contact = if far {
                    train_contact(
                        &player,
                        &[],
                        &[Formation {
                            cars: others,
                            lengths: &[20., 24.5],
                        }],
                    )
                } else {
                    train_contact(&player, &[others], &[])
                };
                contact.map(|c| [c.car as f64, c.side]).into()
            };
            Value::List(input.list().iter().map(touch).collect())
        });
    }

    /// Two real trains, moved apart until they no longer touch. The distances
    /// show which part of a coach was taken for its shell, and its size.
    #[test]
    fn real_trains_touch_where_they_do_on_the_web() {
        use crate::geom::{Euler, Order, Quaternion};
        use crate::material::Surfaces;
        use crate::scene::world::trains::shells;
        use crate::texture::{Format, Texture};
        use crate::train::coatings::Canvases;
        use crate::train::index::{make_train, train_spec};
        use crate::train::intercity::{IntercityKind::*, make_intercity};
        use crate::train::printing::{RunLabels, StopLabel};
        use std::sync::Arc;

        let blank = || Arc::new(Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8));
        let canvases = Canvases { atlas: blank(), display: blank(), route: Some(blank()) };
        let place = |p: Vector3, r: [f64; 3]| {
            let turn = *Quaternion::default().set_from_euler(Euler::ordered(r[0], r[1], r[2], Order::YXZ));
            *Matrix4::new().compose(p, turn, v3(1., 1., 1.))
        };
        let set = |car: &mut Coach, turn: &Matrix4, world: Matrix4| {
            car.anchor = world;
            car.body = *Matrix4::new().multiply_matrices(world, *turn);
        };
        let coach = |shell| Coach { visible: true, anchor: Matrix4::new(), body: Matrix4::new(), shell };
        crate::oracle::check("scene/contact_trains", |_, input| {
            let kit = Surfaces::default();
            let stops: Vec<StopLabel> = [("가", "10"), ("나", "11"), ("다", "12")]
                .map(|(name, code)| StopLabel { name: name.into(), code: code.into(), ..StopLabel::default() })
                .into();
            let (code, destination) = (input["code"].text(), input["destination"].text());
            let mut calls = stops.clone();
            if destination == "가" {
                calls.reverse();
            }
            let vehicle = input["vehicle"].some().map(|v| v.text().to_string());
            let run = RunLabels { vehicle, calls: Some(calls.into()), ..RunLabels::default() };
            let spec = train_spec(code, destination, &stops, &run);
            let (length, width, height) = (spec.length, spec.width, spec.height);
            let metro = |distant| -> (Vec<Coach>, Vec<Matrix4>) {
                let train = make_train(&kit, "x", code, spec.clone(), &canvases, distant);
                let part = |(turn, size): (Matrix4, crate::geom::Box3)| {
                    let size = Bounds { min: size.min, max: size.max };
                    (coach(Some(size).filter(|b| b.is_shell(length))), turn)
                };
                train.bodies().into_iter().map(part).unzip()
            };
            let (mut cars, turns) = metro(false);
            let (mut others, their_turns, lengths) = match input["kind"].some() {
                None => {
                    let (cars, turns) = metro(true);
                    (cars, turns, None)
                }
                Some(kind) => {
                    let kind = [Ktx, Sancheon, Eum, Cheongryong, Mugunghwa, Itx]
                        .into_iter()
                        .find(|k| format!("{k:?}").to_lowercase() == kind.text());
                    let (model, lengths) = make_intercity(&kit, kind.unwrap());
                    let shells = shells(&model, &lengths);
                    let (cars, turns) = shells.iter().map(|s| (coach(s.bounds), s.turn)).unzip();
                    (cars, turns, Some(lengths))
                }
            };
            let at = |i: usize| v3(i as f64 * 1000., 1., 0.);
            for (i, car) in cars.iter_mut().enumerate() {
                set(car, &turns[i], place(at(i), [0.01, 0.02, 0.03]));
            }
            let away = |j: usize| place(v3(j as f64 * 1000., 5000., 0.), [-0.01, 0.05, 0.]);
            for (j, car) in others.iter_mut().enumerate() {
                set(car, &their_turns[j], away(j));
            }
            let player = Player { cars: &cars, length, width, height };
            let mut out = vec![];
            let ends = |n: usize| (0..n).filter(move |i| *i < 2 || *i == n - 1);
            for i in ends(cars.len()) {
                for j in ends(others.len()) {
                    for (x, y, z) in [(1., 0., 0.), (-1., 0., 0.), (0., 1., 0.), (0., -1., 0.), (0., 0., 1.), (0., 0., -1.)] {
                        let mut touch = |m: f64| {
                            let p = at(i);
                            let world = place(v3(p.x + x * m, p.y + y * m, z * m), [-0.01, 0.05, 0.]);
                            set(&mut others[j], &their_turns[j], world);
                            match &lengths {
                                None => train_contact(&player, &[&others], &[]),
                                Some(lengths) => train_contact(&player, &[], &[Formation { cars: &others, lengths }]),
                            }
                        };
                        let (mut near, mut far) = (0., 40.);
                        for _ in 0..30 {
                            let m = (near + far) / 2.;
                            *(if touch(m).is_some() { &mut near } else { &mut far }) = m;
                        }
                        let hit = touch(near);
                        out.push(Value::List(vec![
                            near.into(),
                            hit.map_or(-1., |h| h.car as f64).into(),
                            hit.map_or(0., |h| h.side).into(),
                        ]));
                        set(&mut others[j], &their_turns[j], away(j));
                    }
                }
            }
            // On the web the car that shows its interior has another mesh.
            let rounds = if lengths.is_some() { 1 } else { 2 };
            Value::List(vec![Value::List(out); rounds])
        });
    }
}
