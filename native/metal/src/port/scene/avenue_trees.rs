//! 큰길 가로수에 `props/trees_kr.rs`의 모형을 세운다. 자리와 크기는 `street_trees.rs`가 정한다.
//!
//! 수종은 역 사진에서 확인한 길만 그대로 쓰고 나머지 길은 서울에 흔한 수종에서 고른 추정이다.
//! 메타세쿼이아는 모형이 없어 `street_trees.rs`의 그림판을 쓴다.
use super::geometry::Batch;
use super::props::trees_kr::{Species, model};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Instance, Range};

/// 겨울에 지는 잎. 다 지면 그리지 않는다.
pub const LEAVES: Mat = mat("Street tree leaves");
/// 겨울에도 남는 솔잎.
pub const NEEDLES: Mat = mat("Street tree needles");
pub const WOOD: Mat = mat("Street tree wood");

/// 가까운 모형을 쓰는 거리와 한 묶음의 길이(m).
const NEAR: f64 = 62.;
const CLUMP: f64 = 38.;

pub fn load(kit: &Surfaces) {
    if WEB_LOOK {
        return;
    }
    let plain = Material { vertex_colors: true, roughness: 1., ..Material::standard() };
    for name in ["Street tree leaves", "Street tree needles"] {
        let season = vec![("season", vec![0.; 4].into())];
        kit.set(name, plain.clone().with_program(Program("seoul-canopy"), season));
    }
    kit.set("Street tree wood", plain);
}

/// 수종을 모르는 길. 가까운 길은 같은 나무가 줄지어 서도록 700 m 칸마다 하나를 고른다.
pub fn usual(p: Vector3, school: bool) -> Species {
    let cell = |v: f64| js::floor(v / 700.) as i64;
    let pick = (cell(p.x) * 7 + cell(p.z) * 13).rem_euclid(if school { 2 } else { 7 });
    if school {
        [Species::Cherry, Species::Zelkova][pick as usize]
    } else {
        // 서울 가로수는 은행나무와 양버즘나무가 가장 많다.
        [Species::Ginkgo, Species::Plane, Species::Zelkova, Species::Ginkgo, Species::Cherry, Species::Plane, Species::Ginkgo][pick as usize]
    }
}

struct Stand {
    species: Species,
    /// 길을 따라 잰 자리로 나눈 묶음.
    clump: i64,
    at: Vector3,
    instance: Instance,
}
/// 길 한쪽에 선 나무들.
#[derive(Default)]
pub struct Row(Vec<Stand>);

impl Row {
    /// `chance`는 0에서 1까지의 수 둘로, 방향과 밝기를 정한다.
    pub fn stand(&mut self, species: Species, d: f64, p: Vector3, [width, height, depth]: [f64; 3], chance: [f64; 2]) {
        let height = if species == Species::Cherry { height * 0.8 } else { height };
        let mut m = Matrix4::new();
        m.make_rotation_y(chance[0] * 2. * PI);
        m.scale(v3(width, height, width * depth));
        // 밑동을 흙에 조금 묻는다.
        m.set_position(p.x, p.y - 0.03, p.z);
        let light = 0.86 + 0.2 * chance[1];
        self.0.push(Stand { species, clump: js::floor(d / CLUMP) as i64, at: p, instance: Instance::new(&m, [light; 3]) });
    }

    pub fn plant(self, b: &Batch) {
        let mut rest = self.0;
        while let Some(first) = rest.first() {
            let key = (first.species, first.clump);
            let (here, others): (Vec<_>, Vec<_>) = rest.into_iter().partition(|s| (s.species, s.clump) == key);
            rest = others;
            let mut center = Vector3::default();
            for s in &here {
                center.add_scaled_vector(s.at, 1. / here.len() as f64);
            }
            for (distant, near, far) in [(false, 0., NEAR), (true, NEAR, 1e6)] {
                let tree = model(key.0, true, distant);
                let green = if key.0 == Species::Pine { NEEDLES } else { LEAVES };
                for (shape, material) in std::iter::once((&tree.wood, WOOD)).chain(tree.leaves.as_ref().map(|g| (g, green))) {
                    let mut draw = Draw::instanced(shape, material, here.iter().map(|s| s.instance.clone()).collect());
                    draw.receive_shadow = true;
                    draw.cast_shadow = true;
                    b.push_within(draw, Range { center, near, far, hysteresis: 0. });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_match_and_every_common_tree_is_used() {
        let mut seen = vec![];
        for i in 0..20 {
            let p = v3(700. * i as f64 + 10., 0., 350.);
            let kind = usual(p, false);
            assert_eq!(kind, usual(v3(p.x + 600., 0., 600.), false));
            if !seen.contains(&kind) {
                seen.push(kind);
            }
        }
        assert_eq!(seen.len(), 4);
    }
}
