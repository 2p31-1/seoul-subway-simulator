//! 거리의 나무에 `flora.rs`의 모형을 세운다. 자리와 크기는 `street_trees.rs`가 정한다.
//!
//! 수종은 역 사진에서 확인한 길만 그대로 쓰고 나머지 길은 서울에 흔한 수종에서 고른 추정이다.
use super::flora;
use super::geometry::Batch;
use super::props::trees_kr::Species;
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

/// 단계마다 모형을 쓰기 시작하는 거리와 함께 그리는 묶음의 한 변(m).
const FROM: [f64; 4] = [0., 45., 120., 1e6];
const CLUMP: f64 = 48.;
/// 보도의 나무에서 가장 낮은 잎까지의 높이(m). 여의도의 느티나무 길(#53371)에서 걷는 사람의 키로 잰 어림은
/// 2.5 m쯤이다.
const WALK: f64 = 2.6;
fn clump(p: Vector3) -> [i64; 2] {
    [p.x, p.z].map(|v| js::floor(v / CLUMP) as i64)
}

pub fn load(kit: &Surfaces) {
    if WEB_LOOK {
        return;
    }
    let plain = Material { vertex_colors: true, roughness: 1., ..Material::standard() };
    let cards = Material { map: Some(flora::twig_map()), alpha_test: 0.5, side: Side::Double, ..plain.clone() };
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
    let pick = (cell(p.x) * 3 + cell(p.z) * 5).rem_euclid(if school { 2 } else { 8 });
    if school {
        [Species::Cherry, Species::Zelkova][pick as usize]
    } else {
        // 서울 가로수는 은행나무와 양버즘나무가 가장 많고, 느티나무와 왕벚나무와 이팝나무가 뒤를 잇는다.
        use Species::*;
        [Ginkgo, Plane, Zelkova, Ginkgo, Cherry, Plane, Fringe, Ginkgo][pick as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Plant {
    /// 수종의 번호와 어린 나무인가.
    Tree(u8, bool),
    /// 늘푸른 덤불인가.
    Bush(bool),
    Shrub(flora::Shrub),
}
pub struct Stand {
    plant: Plant,
    species: Species,
    /// 개체의 번호.
    one: usize,
    at: Vector3,
    instance: Instance,
}

/// 한 그루를 `Batch`에 적어 둔다. `Batch::finish`가 묶어 그린다.
/// `chance`는 0에서 1까지의 수 둘로, 방향과 밝기를 정한다.
pub fn stand(b: &Batch, species: Species, p: Vector3, [width, height, depth]: [f64; 3], chance: [f64; 2]) {
    let kinds = flora::trees(species);
    // 부탁받은 비율에 가까운 두 개체를 섞는다. 넓은 개체를 좁은 자리에 맞추면 키가 줄어 잎이 사람 키까지 내려온다.
    let off = |i: &usize| js::abs(js::log(kinds[*i].aspect * width / height));
    let mut order: Vec<usize> = (0..kinds.len()).collect();
    order.sort_by(|a, b| off(a).total_cmp(&off(b)));
    let one = order[(js::floor(p.x * 1.7) + js::floor(p.z * 2.3) * 5.).rem_euclid(2.) as usize];
    // 수종의 생김새를 크게 일그러뜨리지 않는 만큼만 부탁받은 크기를 따른다.
    let aspect = kinds[one].aspect;
    let width = (height / aspect).clamp(width * 0.85, width * 1.2);
    let height = js::min(height, width * aspect * 1.35);
    // 작은 나무를 큰 나무의 비율대로 줄이면 수관이 사람 키까지 내려온다. 줄기의 몫이 긴 어린 나무로 바꾼다.
    let young = height * kinds[one].foot < WALK;
    let height = if young { js::max(height, js::min(WALK / flora::YOUNG_FOOT, height * if species == Species::Pine { 1.2 } else { 1.35 })) } else { height };
    let mut m = Matrix4::new();
    m.make_rotation_y(chance[0] * 2. * PI);
    m.scale(v3(width, height, width * depth));
    // 밑동을 흙에 조금 묻는다.
    m.set_position(p.x, p.y - 0.03, p.z);
    let light = 0.86 + 0.2 * chance[1];
    b.stands.borrow_mut().push(Stand { plant: Plant::Tree(species as u8, young), species, one, at: p, instance: Instance::new(&m, [light; 3]) });
}
/// 따로 만든 굵은 가지의 끝 `p`에 얹는 나무. 모형의 줄기가 가지를 이어받으므로 잎의 높이를 땅에서 재지 않고, 어린 나무로 바꾸지도 않는다.
pub fn graft(b: &Batch, species: Species, p: Vector3, [width, height]: [f64; 2], chance: [f64; 2]) {
    let one = flora::spot(p) % flora::trees(species).len();
    let mut m = Matrix4::new();
    m.make_rotation_y(chance[0] * 2. * PI);
    m.scale(v3(width, height, width));
    m.set_position(p.x, p.y - 0.03, p.z);
    let light = 0.86 + 0.2 * chance[1];
    b.stands.borrow_mut().push(Stand { plant: Plant::Tree(species as u8, false), species, one, at: p, instance: Instance::new(&m, [light; 3]) });
}
/// 거리 단계를 스스로 고르는 묶음 안에 한 그루를 바로 그린다. `level`은 `flora`의 단계다.
pub fn alone(b: &Batch, species: Species, level: usize, p: Vector3, [width, height, depth]: [f64; 3], turn: f64, seed: usize) {
    if !b.kit.has(WOOD) {
        return;
    }
    let kinds = flora::trees(species);
    let tree = &kinds[seed % kinds.len()];
    let l = &tree.shapes(height * tree.foot < WALK)[level];
    let mut m = Matrix4::new();
    m.make_rotation_y(turn);
    m.scale(v3(width, height, depth));
    m.set_position(p.x, p.y, p.z);
    b.add(&l.wood, WOOD, &m, 0xffffff);
    b.add(&l.leaves, if species == Species::Pine { NEEDLES } else { LEAVES }, &m, 0xffffff);
    if species != Species::Pine {
        b.add(&l.twigs, TWIGS, &m, 0xffffff);
    }
}
/// 줄기 없이 땅에서 갈라지는 덤불 하나.
pub fn bush(b: &Batch, evergreen: bool, p: Vector3, [width, height]: [f64; 2], chance: [f64; 2]) {
    let mut m = Matrix4::new();
    m.make_rotation_y(chance[0] * 2. * PI);
    m.scale(v3(width, height, width));
    m.set_position(p.x, p.y - 0.05, p.z);
    let light = 0.78 + 0.34 * chance[1];
    b.stands.borrow_mut().push(Stand { plant: Plant::Bush(evergreen), species: Species::Zelkova, one: 0, at: p, instance: Instance::new(&m, [light; 3]) });
}
/// 떨기 하나. `size`는 너비와 높이와 깊이(m)다. 거리에 따라 두 모형을 바꿔 그린다.
pub fn shrub(b: &Batch, kind: flora::Shrub, p: Vector3, turn: f64, size: [f64; 3], light: f64) {
    if !b.kit.has(NEEDLES) {
        return;
    }
    let one = flora::spot(p) % flora::Shrub::KINDS;
    let instance = Instance::new(&flora::pose(p, turn, size), [light; 3]);
    b.stands.borrow_mut().push(Stand { plant: Plant::Shrub(kind), species: Species::Zelkova, one, at: p, instance });
}
/// 길가와 단지, 학교의 나무 한 그루(`seoul_facades::tree`). 수종은 추정이고, 그리는 횟수를 줄이려고
/// 한 묶음에는 소나무 말고 한 수종만 세운다.
pub fn mixed(p: Vector3, evergreen: bool) -> Species {
    if evergreen {
        return Species::Pine;
    }
    let [x, z] = clump(p);
    let common = [Species::Zelkova, Species::Cherry, Species::Ginkgo, Species::Maple, Species::Zelkova, Species::Fringe, Species::Plane];
    common[(x * 2 + z * 3).rem_euclid(7) as usize]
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
        for level in 0..3 {
            // 먼 단계는 개체를 가리지 않고 한 번에 그린다. 줄기가 한두 화소다.
            let apart = !matches!(plant, Plant::Bush(_)) && level < 2;
            let kinds = if matches!(plant, Plant::Tree(..)) { flora::trees(species).len() } else { flora::Shrub::KINDS };
            for one in 0..if apart { kinds } else { 1 } {
                let some: Vec<Instance> = here.iter().filter(|s| !apart || s.one == one).map(|s| s.instance.clone()).collect();
                if some.is_empty() {
                    continue;
                }
                let (wood, leaves, twigs, evergreen) = match plant {
                    Plant::Tree(_, young) => {
                        let l = &flora::trees(species)[one].shapes(young)[level];
                        (Some(&l.wood), &l.leaves, Some(&l.twigs), species == Species::Pine)
                    }
                    Plant::Bush(evergreen) => {
                        let crown = super::leafy::bush(evergreen, level > 0);
                        (None, &crown.leaves, Some(&crown.twigs), evergreen)
                    }
                    Plant::Shrub(kind) => (None, kind.shape(one, level > 0), None, kind.evergreen()),
                };
                let green = if evergreen { NEEDLES } else { LEAVES };
                let twigs = twigs.filter(|_| !evergreen).map(|t| (t, TWIGS));
                for (shape, material) in wood.map(|w| (w, WOOD)).into_iter().chain([(leaves, green)]).chain(twigs) {
                    let mut draw = Draw::instanced(shape, material, some.clone());
                    draw.receive_shadow = true;
                    draw.cast_shadow = material != TWIGS;
                    draw.range = Some(Range { center, near: FROM[level], far: FROM[level + 1], hysteresis: 0. });
                    out.push(draw);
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
        assert_eq!(seen.len(), 5);
    }
}
