//! Port of `src/scene/train-contact.ts`.
use crate::js;
use crate::three::{Material, Matrix3, Matrix4, Object3D, Vector3, v3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub car: usize,
    pub side: f64,
}
/// The part of `Train` the check reads.
pub struct Player<'a> {
    pub cars: &'a [Object3D],
    pub length: f64,
    pub width: f64,
    pub height: f64,
}
/// The part of an intercity train the check reads.
pub struct Formation<'a> {
    pub cars: &'a [Object3D],
    pub lengths: &'a [f64],
}

/// `three/addons/math/OBB.js`.
#[derive(Clone, Copy, Default)]
struct Obb {
    center: Vector3,
    half: Vector3,
    rotation: Matrix3,
}
impl Obb {
    fn apply_matrix4(&mut self, m: Matrix4) {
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
        // The rotation starts as the identity, so premultiplying keeps `r`
        // apart from the sign of its zeros.
        let (a, b) = (r.elements, self.rotation.elements);
        for i in 0..3 {
            for j in 0..3 {
                self.rotation.elements[i * 3 + j] = a[j] * b[i * 3] + a[3 + j] * b[i * 3 + 1] + a[6 + j] * b[i * 3 + 2];
            }
        }
        self.half.x *= sx.abs();
        self.half.y *= sy;
        self.half.z *= sz;
        self.center.add(v3(e[12], e[13], e[14]));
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

fn solid(m: &Material) -> bool {
    let name = m.name();
    m.visible() && !m.transparent() && m.opacity() > 0. && m.color_write() && (!name.starts_with("Rolling stock / ") || name == "Rolling stock / body")
}
fn root(node: &Object3D) -> Object3D {
    let mut node = node.clone();
    while let Some(parent) = node.parent() {
        node = parent;
    }
    node
}

/// Metro anchors may contain a collector, plates and a replaceable interior.
/// Intercity anchors have one packed mesh, sometimes facing backwards.
/// Use the cached shell bounds, never a world AABB spanning a whole train.
fn shell(node: &Object3D, length: f64) -> Option<(Object3D, Vector3, Vector3)> {
    let scale = node.scale.get();
    if !node.visible.get() || node.layers.get() == 0 || !js::truthy(scale.x) || !js::truthy(scale.y) || !js::truthy(scale.z) {
        return None;
    }
    if node.is_mesh() {
        if !node.mesh().materials.borrow().iter().any(solid) {
            return None;
        }
        let g = node.geometry();
        if g.draw_range.get().1 == Some(0) {
            return None;
        }
        let bounds = g.bounding_box.get().unwrap_or_else(|| g.compute_bounding_box());
        let (min, max) = (bounds.min, bounds.max);
        if max.z - min.z > length * 0.65 && max.x - min.x > 1.5 && max.y - min.y > 1.5 {
            return Some((node.clone(), min, max));
        }
    }
    node.children().iter().find_map(|child| shell(child, length))
}

fn volume(car: &Object3D, length: f64, spec: Option<&Player>) -> Option<Obb> {
    let mut parent = car.parent();
    while let Some(p) = parent {
        if !p.visible.get() {
            return None;
        }
        parent = p.parent();
    }
    let (body, min, max) = shell(car, length)?;
    // Stay inside the rigid body. Leave the bottom gear, roof equipment,
    // projecting trim and the space between coupled cars out of contact.
    let floor = js::max(min.y, 0.82);
    let roof = js::min(max.y, spec.map_or(3.72, |s| s.height)) - 0.2;
    let width = js::min(js::min(max.x, -min.x), spec.map_or(3.2, |s| s.width) / 2.) - 0.16;
    let end = js::min(js::min(length / 2., max.z), -min.z) - 0.28;
    if !(width > 0. && end > 0. && roof > floor) {
        return None;
    }
    // Called before rendering, when the world matrix can still be one frame old.
    body.update_world_matrix(true, false);
    let world = body.matrix_world.get();
    let mut out = Obb { half: v3(width, (roof - floor) / 2., end), ..Obb::default() };
    out.apply_matrix4(world);
    out.center = *v3(0., (roof + floor) / 2., 0.).apply_matrix4(world);
    (out.center.length_sq().is_finite() && out.half.x > 0. && out.half.y > 0. && out.half.z > 0.).then_some(out)
}

fn check(player: &Player, cars: &[Object3D], lengths: Option<&[f64]>) -> Option<Contact> {
    for (j, other) in cars.iter().enumerate() {
        if !other.visible.get() || player.cars.iter().any(|c| *c == *other) {
            continue;
        }
        let length = lengths.and_then(|l| l.get(j).copied()).unwrap_or(player.length);
        let reach = (length + player.length) * 0.5 + 3.;
        let mut ready = None;
        for (i, car) in player.cars.iter().enumerate() {
            if !car.visible.get() {
                continue;
            }
            // In the world all car anchors are siblings at rail height.
            let siblings = car.parent() == other.parent();
            if siblings {
                if car.position.get().distance_to_squared(other.position.get()) > reach * reach {
                    continue;
                }
            } else if root(car) != root(other) {
                continue;
            }
            if ready.is_none() {
                ready = volume(other, length, if lengths.is_some() { None } else { Some(player) });
            }
            let Some(theirs) = &ready else { break };
            let Some(ours) = volume(car, player.length, Some(player)) else { continue };
            // A chord across a tight bend can put the tip of a counter-service
            // coach inside the adjacent car's corner. Require the body centres
            // to share a lateral corridor as well as intersecting in 3D.
            // The trailing cab mesh is reversed. Use the anchor's right axis.
            let right = *Vector3::default().set_from_matrix_column(car.matrix_world.get(), 0).normalize();
            let x = right.dot(*Vector3::default().sub_vectors(theirs.center, ours.center));
            if x.abs() >= ours.half.x + theirs.half.x || !ours.intersects(theirs) {
                continue;
            }
            return Some(Contact { car: i, side: if x < -1e-6 { -1. } else { 1. } });
        }
    }
    None
}

/// Contact with another rendered train, in the player's consist order.
/// `traffic` lists its cars, then the passing cars when it has any.
pub fn train_contact(player: &Player, traffic: &[&[Object3D]], intercity: &[Formation]) -> Option<Contact> {
    traffic
        .iter()
        .find_map(|cars| check(player, cars, None))
        .or_else(|| intercity.iter().find_map(|train| check(player, train.cars, Some(train.lengths))))
}
