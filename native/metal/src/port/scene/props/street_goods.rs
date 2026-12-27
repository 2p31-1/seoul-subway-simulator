//! 플라스틱 의자, 상자, 종이 상자, 비. Poly Haven의 모형(CC0)을 `native/flora`가 줄여 구운 것이다.
//!
//! 공사장과 가게 뒤, 노점에만 둔다. 역 안과 깨끗이 치우는 보도에는 두지 않는다.
use crate::geom::{Matrix4, Vector3};
use crate::material::{Mat, Material, mat};
use crate::model::{Model, Range};
use crate::scene::flora::{Plant, grey, unpack};
use crate::scene::geometry::Batch;
use crate::texture::Texture;
use std::sync::{Arc, OnceLock};

pub const GOODS: Mat = mat("Street goods");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Good {
    /// 흰 플라스틱 팔걸이의자. 높이 0.88 m.
    Chair,
    /// 회색 플라스틱 상자. 0.51 × 0.41 m, 높이 0.25 m.
    Crate,
    /// 테이프로 봉한 종이 상자. 0.39 × 0.52 m, 높이 0.34 m.
    Carton,
    /// 자루가 긴 밀대 비. 높이 1.2 m.
    Broom,
}
impl Good {
    pub const ALL: [Self; 4] = [Self::Chair, Self::Crate, Self::Carton, Self::Broom];
}
fn shapes() -> &'static [(String, Plant)] {
    static ALL: OnceLock<Vec<(String, Plant)>> = OnceLock::new();
    ALL.get_or_init(|| unpack(include_bytes!("../../data/street-goods.bin")))
}
/// 물건 하나를 바닥에 놓는다. `yaw`는 위에서 본 방향이다.
pub fn put(b: &Batch, good: Good, at: Vector3, yaw: f64) {
    if !b.kit.has(GOODS) {
        let mut map = Texture::file("art/street-goods.png");
        (map.srgb, map.flip_y, map.anisotropy) = (true, false, 4.);
        b.kit.set("Street goods", Material { map: Some(Arc::new(map)), vertex_colors: true, roughness: 0.7, ..Material::standard() });
    }
    let mut m = Matrix4::new();
    m.make_rotation_y(yaw);
    m.set_position(at.x, at.y, at.z);
    b.add(&shapes()[good as usize].1.shape, GOODS, &m, grey(1.));
}
/// 60 m보다 멀면 그리지 않는다. 묶음을 끝낸 뒤에 부른다.
pub fn trim(model: &mut Model) {
    for draw in model.draws.iter_mut().filter(|d| d.material == GOODS) {
        draw.range = draw.sphere.map(|s| Range { center: s.center, near: 0., far: s.radius + 60., hysteresis: 0.1 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_stand_on_the_ground_at_their_real_size() {
        assert_eq!(shapes().len(), Good::ALL.len());
        for (good, tall) in Good::ALL.into_iter().zip([0.88, 0.25, 0.34, 1.2]) {
            let p = &shapes()[good as usize].1;
            assert!((p.tall / tall - 1.).abs() < 0.12, "{good:?} {}", p.tall);
            assert!(p.shape.indices.len() / 3 <= 6000);
            let low = p.shape.vertices.iter().map(|v| v.position[1]).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.02, "{good:?} {low}");
        }
    }
}
