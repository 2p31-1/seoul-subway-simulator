use super::{DEG2RAD, Kind, Matrix4, Object3D};
use crate::js;
use std::cell::Cell;

/// The projection of `T.PerspectiveCamera`; the object around it holds
/// position and rotation.
pub struct PerspectiveCamera {
    pub fov: Cell<f64>,
    pub aspect: Cell<f64>,
    pub near: Cell<f64>,
    pub far: Cell<f64>,
    pub zoom: Cell<f64>,
    pub projection_matrix: Cell<Matrix4>,
    pub projection_matrix_inverse: Cell<Matrix4>,
    pub matrix_world_inverse: Cell<Matrix4>,
}
/// `new T.PerspectiveCamera(fov, aspect, near, far)`.
#[allow(non_snake_case)]
pub fn PerspectiveCamera(fov: f64, aspect: f64, near: f64, far: f64) -> Object3D {
    let camera = PerspectiveCamera {
        fov: Cell::new(fov),
        aspect: Cell::new(aspect),
        near: Cell::new(near),
        far: Cell::new(far),
        zoom: Cell::new(1.),
        projection_matrix: Cell::default(),
        projection_matrix_inverse: Cell::default(),
        matrix_world_inverse: Cell::default(),
    };
    camera.update_projection_matrix();
    Object3D::new(Kind::Camera(camera))
}
impl PerspectiveCamera {
    pub fn update_projection_matrix(&self) {
        let near = self.near.get();
        let top = near * js::tan(DEG2RAD * 0.5 * self.fov.get()) / self.zoom.get();
        let height = 2. * top;
        let width = self.aspect.get() * height;
        let left = -0.5 * width;
        let m = *Matrix4::new().make_perspective(left, left + width, top, top - height, near, self.far.get());
        self.projection_matrix.set(m);
        self.projection_matrix_inverse.set(*m.clone().invert());
    }
    /// The view matrix: the inverse of the world matrix without its scale.
    pub(super) fn view(&self, world: Matrix4) -> Matrix4 {
        let (position, q, scale) = world.decompose();
        if scale.x == 1. && scale.y == 1. && scale.z == 1. {
            return *world.clone().invert();
        }
        *Matrix4::new().compose(position, q, super::v3(1., 1., 1.)).invert()
    }
}
