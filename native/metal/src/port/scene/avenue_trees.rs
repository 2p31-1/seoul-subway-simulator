//! 큰길 가로수에 `props/trees_kr.rs`의 모형을 세운다. 자리와 크기는 `street_trees.rs`가 정한다.
//!
//! 수종은 역 사진에서 확인한 길만 그대로 쓰고 나머지 길은 서울에 흔한 수종에서 고른 추정이다.
//! 메타세쿼이아는 모형이 없어 `street_trees.rs`의 그림판을 쓴다.
use super::geometry::Batch;
use super::props::trees_kr::{Species, model};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{Mat, Material, Program, Side, Surfaces, WEB_LOOK, mat};
use crate::model::{Draw, Instance, Model, Range};
use std::collections::BTreeMap;

/// 겨울에 지는 잎. 다 지면 그리지 않는다.
pub const LEAVES: Mat = mat("Street tree leaves");
/// 겨울에도 남는 솔잎.
pub const NEEDLES: Mat = mat("Street tree needles");
pub const WOOD: Mat = mat("Street tree wood");
/// 잎이 진 자리에 남는 잔가지. 잎과 같은 모양에 그리고 그림자는 없다.
pub const TWIGS: Mat = mat("Street tree twigs");

/// 가까운 모형을 쓰는 거리와 함께 그리는 묶음의 한 변(m).
const NEAR: f64 = 70.;
const CLUMP: f64 = 48.;
fn clump(p: Vector3) -> [i64; 2] {
    [p.x, p.z].map(|v| js::floor(v / CLUMP) as i64)
}

pub fn load(kit: &Surfaces) {
    if WEB_LOOK {
        return;
    }
    let plain = Material { vertex_colors: true, roughness: 1., ..Material::standard() };
    let cards = Material { map: Some(super::leafy::map()), alpha_test: 0.5, side: Side::Double, ..plain.clone() };
    for name in ["Street tree leaves", "Street tree needles"] {
        let season = vec![("season", vec![0.; 4].into())];
        kit.set(name, cards.clone().with_program(Program("seoul-leaves"), season));
    }
    kit.set("Street tree wood", plain.clone().with_program(Program("seoul-bark"), vec![]));
    kit.set("Street tree twigs", Material { visible: false, ..cards }.with_program(Program("seoul-twigs"), vec![]));
}

/// 수종을 모르는 길. 가까운 길은 같은 나무가 줄지어 서도록 700 m 칸마다 하나를 고른다.
pub fn usual(p: Vector3, school: bool) -> Species {
    let cell = |v: f64| js::floor(v / 700.) as i64;
    let pick = (cell(p.x) * 3 + cell(p.z) * 5).rem_euclid(if school { 2 } else { 7 });
    if school {
        [Species::Cherry, Species::Zelkova][pick as usize]
    } else {
        // 서울 가로수는 은행나무와 양버즘나무가 가장 많다.
        [Species::Ginkgo, Species::Plane, Species::Zelkova, Species::Ginkgo, Species::Cherry, Species::Plane, Species::Ginkgo][pick as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Plant {
    Tree(u8),
    /// 늘푸른 덤불인가.
    Bush(bool),
}
pub struct Stand {
    plant: Plant,
    species: Species,
    at: Vector3,
    instance: Instance,
}

/// 한 그루를 `Batch`에 적어 둔다. `Batch::finish`가 묶어 그린다.
/// `chance`는 0에서 1까지의 수 둘로, 방향과 밝기를 정한다.
pub fn stand(b: &Batch, species: Species, p: Vector3, [width, height, depth]: [f64; 3], chance: [f64; 2]) {
    let height = if species == Species::Cherry { height * 0.8 } else { height };
    let mut m = Matrix4::new();
    m.make_rotation_y(chance[0] * 2. * PI);
    m.scale(v3(width, height, width * depth));
    // 밑동을 흙에 조금 묻는다.
    m.set_position(p.x, p.y - 0.03, p.z);
    let light = 0.86 + 0.2 * chance[1];
    b.stands.borrow_mut().push(Stand { plant: Plant::Tree(species as u8), species, at: p, instance: Instance::new(&m, [light; 3]) });
}
/// 줄기 없이 땅에서 갈라지는 덤불 하나.
pub fn bush(b: &Batch, evergreen: bool, p: Vector3, [width, height]: [f64; 2], chance: [f64; 2]) {
    let mut m = Matrix4::new();
    m.make_rotation_y(chance[0] * 2. * PI);
    m.scale(v3(width, height, width));
    m.set_position(p.x, p.y - 0.05, p.z);
    let light = 0.78 + 0.34 * chance[1];
    b.stands.borrow_mut().push(Stand { plant: Plant::Bush(evergreen), species: Species::Zelkova, at: p, instance: Instance::new(&m, [light; 3]) });
}
/// 길가와 단지, 학교의 나무 한 그루(`seoul_facades::tree`). 수종은 추정이고, 그리는 횟수를 줄이려고
/// 한 묶음에는 소나무 말고 한 수종만 세운다.
pub fn mixed(p: Vector3, evergreen: bool) -> Species {
    if evergreen {
        return Species::Pine;
    }
    let [x, z] = clump(p);
    let common = [Species::Zelkova, Species::Cherry, Species::Ginkgo, Species::Zelkova, Species::Plane];
    common[(x * 2 + z * 3).rem_euclid(5) as usize]
}

/// 묶음마다 가까운 모형과 먼 모형을 하나씩 그린다.
pub fn plant(stands: Vec<Stand>, out: &mut Model) {
    let mut groups: BTreeMap<(Plant, [i64; 2]), Vec<Stand>> = BTreeMap::new();
    for s in stands {
        groups.entry((s.plant, clump(s.at))).or_default().push(s);
    }
    for here in groups.into_values() {
        let (plant, species) = (here[0].plant, here[0].species);
        let mut center = Vector3::default();
        for s in &here {
            center.add_scaled_vector(s.at, 1. / here.len() as f64);
        }
        for (distant, near, far) in [(false, 0., NEAR), (true, NEAR, 1e6)] {
            let (wood, crown, evergreen) = match plant {
                Plant::Tree(_) => (Some(&model(species, false, distant).wood), super::leafy::crown(species, distant), species == Species::Pine),
                Plant::Bush(evergreen) => (None, super::leafy::bush(evergreen, distant), evergreen),
            };
            let green = if evergreen { NEEDLES } else { LEAVES };
            let twigs = (!evergreen).then_some((&crown.twigs, TWIGS));
            for (shape, material) in wood.map(|w| (w, WOOD)).into_iter().chain([(&crown.leaves, green)]).chain(twigs) {
                let mut draw = Draw::instanced(shape, material, here.iter().map(|s| s.instance.clone()).collect());
                draw.receive_shadow = true;
                draw.cast_shadow = material != TWIGS;
                draw.range = Some(Range { center, near, far, hysteresis: 0. });
                out.push(draw);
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
