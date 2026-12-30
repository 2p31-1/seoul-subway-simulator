//! How dry the grass is and how the trees stand on a day of the year.
//!
//! Read off dated photographs of stations: straw grass and bare woods with
//! dark pines from December to March (#19570, #28786, #55514, #26386), pale
//! new leaves in April (#24476, #643), full green in July (#19574, #36500),
//! the first colours in late October (#28355) and bare trees again on
//! 6 December (#689). The days between are estimates.
use super::avenue_trees::{LEAVES, NEEDLES, TWIGS, WOOD};
use super::seoul_facades::FOLIAGE;
use crate::js;
use super::geometry::Batch;
use crate::material::{Mat, Material, Param, Program, Surfaces, WEB_LOOK, mat};

/// Dry grass, fallen leaves, autumn colour and new leaves, each 0 to 1.
pub type Season = [f64; 4];

pub fn season((month, day): (u32, u32)) -> Season {
    let now = f64::from(month - 1) * 30.4 + f64::from(day);
    let on = |month: f64, day: f64| (month - 1.) * 30.4 + day;
    let from = |a: f64, b: f64| js::max(0., js::min(1., (now - a) / (b - a)));
    let dry = 1. - from(on(3., 28.), on(4., 30.)) + from(on(10., 8.), on(12., 1.));
    let bare = 1. - from(on(4., 1.), on(4., 24.)) + from(on(11., 8.), on(12., 4.));
    let turned = from(on(10., 12.), on(11., 8.));
    let fresh = from(on(4., 1.), on(4., 18.)) * (1. - from(on(4., 26.), on(5., 28.)));
    [dry, bare, turned, fresh]
}

/// Grass and weeds painted on a material that bare ground, stone or concrete
/// use too. The copies follow the season.
pub const TURF: [(Mat, Mat, &str); 5] = [
    (Mat::STONE, mat("turf-stone"), "turf-stone"),
    (Mat::RUBBER, mat("turf-rubber"), "turf-rubber"),
    (Mat::BASE, mat("turf-base"), "turf-base"),
    (Mat::BED, mat("turf-bed"), "turf-bed"),
    (Mat::CEMENT, mat("turf-cement"), "turf-cement"),
];
/// Plants with a material of their own.
const PLANTS: [Mat; 7] = [super::flora::WEEDS, mat("Town lawn"), mat("blade"), mat("creeper"), mat("Gyeongwon ivy"), mat("depot grass"), mat("rail-bank")];

/// A material of plants that dry up in winter.
pub fn grass(m: Material) -> Material {
    if WEB_LOOK { m } else { m.with_program(Program("seoul-grass"), vec![("season", vec![0.; 4].into())]) }
}
pub fn load(kit: &Surfaces) {
    if WEB_LOOK {
        return;
    }
    for (base, key, name) in TURF {
        // 자갈 사진의 거칠기(평균 0.51)를 그대로 쓰면 굴 어귀의 둔덕에서 해를 되비추는 비탈이 하얗게 뜬다.
        // 풀은 번들거리지 않으므로 둑의 풀(`rail-bank`)처럼 거칠기를 1로 둔다.
        let matte = Material { roughness: 1., metalness: 0., roughness_map: None, ..kit.material(base).plain_copy() };
        kit.set(name, grass(matte));
        // The copy with vertex colours leaves the shader out.
        kit.edit(key, true, |m| *m = grass(m.clone()));
    }
}
/// The material to paint grass with in place of a plain one.
pub fn turf(b: &Batch, base: Mat) -> Mat {
    TURF.iter().find(|t| t.0 == base && b.kit.has(t.1)).map_or(base, |t| t.1)
}

/// Give the leaves and the ground the season where they have another.
pub fn dress(kit: &Surfaces, skins: impl Iterator<Item = Mat>, now: Season) {
    super::clipped_leaves::dress(kit, now);
    let plain = skins.chain([FOLIAGE, LEAVES, NEEDLES]).chain(PLANTS).chain(TURF.map(|t| t.1)).map(|key| (key, false));
    let swept = [mat("creeper"), mat("Gyeongwon ivy"), mat("rail-bank")];
    for (key, copy) in plain.chain(swept.into_iter().chain(TURF.map(|t| t.1)).map(|key| (key, true))) {
        if !kit.has(key) {
            continue;
        }
        let want = Param::from(now.to_vec());
        let old = if copy { kit.vertex_material(key) } else { kit.material(key) };
        // Plain stand-ins have no leaves to change.
        if old.program.is_some() && !old.params.iter().any(|p| p.0 == "season" && p.1 == want) {
            kit.edit(key, copy, |m| m.set_param("season", want));
        }
    }
    // The settings hide all plants together. Fallen leaves are not drawn, so
    // that they cast no shadow either.
    if kit.has(FOLIAGE) {
        let shown = kit.material(FOLIAGE).visible;
        for (key, want) in [(LEAVES, shown && now[1] < 1.), (NEEDLES, shown), (WOOD, shown), (TWIGS, shown && now[1] > 0.)] {
            if kit.has(key) && kit.material(key).visible != want {
                kit.edit(key, false, |m| m.visible = want);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TURF, load, season};
    use crate::material::{Surfaces, WEB_LOOK};

    /// 풀을 칠한 돌과 흙은 햇빛을 되비추지 않는다. 꼭짓점 색을 쓰는 사본도 같다.
    #[test]
    fn grass_on_stone_does_not_shine() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        load(&kit);
        for (base, key, name) in TURF {
            for m in [kit.material(key), kit.vertex_material(key)] {
                assert!(m.roughness == 1. && m.metalness == 0. && m.roughness_map.is_none(), "{name}");
                assert!(m.map.is_some() == kit.material(base).map.is_some(), "{name}");
            }
        }
    }

    #[test]
    fn the_year_turns() {
        assert_eq!(season((7, 15)), [0.; 4]);
        for day in [(12, 24), (1, 1), (1, 31), (2, 15), (3, 20)] {
            let [dry, bare, _, fresh] = season(day);
            assert_eq!((dry, bare, fresh), (1., 1., 0.), "{day:?}");
        }
        let [dry, bare, _, fresh] = season((4, 20));
        assert!(fresh > 0.9 && bare < 0.3 && dry < 0.5);
        let [_, bare, turned, _] = season((11, 6));
        assert!(turned > 0.8 && bare == 0.);
        // No jump from one day to the next, New Year's Eve included.
        let days: Vec<_> = (1..=12).flat_map(|m| (1..=30).map(move |d| (m, d))).filter(|d| *d != (2, 29) && *d != (2, 30)).collect();
        for (a, b) in days.iter().zip(days.iter().cycle().skip(1)) {
            for (n, (x, y)) in season(*a).into_iter().zip(season(*b)).enumerate() {
                // Under bare trees nobody sees the autumn colour end.
                assert!((0. ..=1.).contains(&x) && ((x - y).abs() < 0.16 || n == 2 && season(*b)[1] == 1.), "{a:?} {b:?} {n}: {x} {y}");
            }
        }
    }
}
