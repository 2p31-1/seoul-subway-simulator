//! 해가 지며 켜지는 창과 가로등. 해의 높이만으로 정하므로 같은 시각에는 언제나 같은 것이 켜져 있다.
//!
//! 여기서는 재질의 값만 바꾼다. 창과 등마다 조금씩 다른 때는 셰이더가 제자리에서 셈하므로
//! (`render/web/shaders/look.rs`) 장면을 다시 짓지 않는다. 켜지는 높이와 폭은 모두 추정이다.
//! 하늘은 -12도까지 더 천천히 어두워지므로(`materials::sky_turn`) 등의 밝기는 그것을 따르지 않는다.
use super::cheongdam::cheongdam_lighting;
use super::distant_city::BLOCKS;
use super::evening_glow;
use super::korean_stalls::COUNTERS;
use super::materials::{LightMode, Turn, by_light, by_sun};
use super::seoul_facades::{EVENING_FACADES, tower63_tone, window_light};
use super::seoul_icons::{ICONS, icon_night};
use super::stair_pit::{self, stairwell_level, stairwell_lighting};
use super::street_finish::{HEADLAMPS, LED, PANELS, POOLS, lamp_level, lamp_off, pool_level, sign_glow};
use crate::geom::rgb;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Param, Surfaces, WEB_LOOK};

/// 첫 창과 마지막 창이 켜지는 해의 높이(도). 서울에서 50분에서 한 시간이 걸린다. 벽이 저녁의 재질로 바뀌는 6도에는
/// 모두 꺼져 있고, 밤의 재질로 다 넘어가는 -5.5도에는 모두 켜져 있어야 한다.
const WINDOWS: [f64; 2] = [4., -5.5];
/// 첫 가로등과 마지막 가로등이 켜지는 높이(도). 해가 지고 몇 분 뒤의 1분 남짓이다.
const LAMPS: [f64; 2] = [-1.4, -1.6];
/// 몫을 이만큼의 계단으로 나눈다. 재질을 프레임마다 고치지 않기 위해서다. 창의 한 계단은 1초가 안 된다.
const STEPS: f64 = 4096.;

/// 켜진 몫. 0이면 모두 꺼졌고 1이면 모두 켜졌다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub windows: f64,
    pub lamps: f64,
}
impl Lit {
    pub fn at(sun: f64) -> Self {
        let step = |v: f64| (v * STEPS).round() / STEPS;
        let [first, last] = LAMPS;
        Self {
            windows: step(1. - smoothstep(WINDOWS[1], WINDOWS[0], sun)),
            lamps: step(((first - sun) / (first - last)).clamp(0., 1.)),
        }
    }
    /// 때를 직접 고르면 해의 높이가 없다. 전처럼 낮이 아니면 모두 켠다.
    pub fn chosen(day: LightMode) -> Self {
        let on = if day == LightMode::Day { 0. } else { 1. };
        Self { windows: on, lamps: on }
    }
}

fn set(kit: &Surfaces, key: Mat, name: &'static str, value: impl Into<Param>) {
    let value = value.into();
    if kit.has(key) && !kit.material(key).params.iter().any(|p| p.0 == name && p.1 == value) {
        kit.edit(key, false, |m| m.set_param(name, value));
    }
}

/// 달라진 값만 쓴다. `street_lighting`과 도시의 재질을 만든 다음, 그리기 전에 부른다.
/// `left`는 저녁에 남은 낮의 몫이고, 큰 건물의 벽과 꺼진 등이 거리와 함께 어두워지게 한다. 큰 건물은 `sky`를 따라
/// 하늘과 함께 밤으로 간다. 63빌딩의 벽 색도 그렇다.
pub fn light(kit: &Surfaces, lit: Lit, turn: Option<Turn>, sky: Option<Turn>, day: LightMode, left: f64, rain: f64) {
    if WEB_LOOK {
        return;
    }
    let level = |value: fn(LightMode) -> f64| by_light(turn, day, value);
    let dark = 1. - lit.windows;
    // 저녁과 밤의 벽이 같은 값을 쓰므로, -5도에서 벽을 다시 짓는 동안에도 밝기가 갈리지 않는다.
    let glow = level(window_light);
    for (key, built) in EVENING_FACADES.into_iter().zip([LightMode::Dusk, LightMode::Night]) {
        set(kit, key, "windowDark", dark);
        set(kit, key, "bronzeTone", tower63_tone(built, sky, day).to_vec());
        if kit.has(key) && kit.material(key).emissive_intensity != glow {
            kit.edit(key, false, |m| m.emissive_intensity = glow);
        }
    }
    set(kit, BLOCKS, "windowDark", dark);
    set(kit, ICONS, "windowDark", dark);
    set(kit, ICONS, "iconNight", by_sun(sky, day, left, icon_night));

    evening_glow::light(kit, lit, turn, day, left);
    // 길가의 표지판과 지하 출구의 계단. 자동차 앞의 불빛은 낮의 0에서 시작한다.
    let soft = evening_glow::steps(turn);
    let plates = by_sun(soft, day, left, |mode| sign_glow(mode, false));
    if kit.has(PANELS) && kit.material(PANELS).emissive_intensity != plates {
        kit.edit(PANELS, false, |m| m.emissive_intensity = plates);
    }
    if kit.has(stair_pit::LAMPS) {
        stairwell_lighting(kit, by_sun(soft, day, left, stairwell_level));
    }
    let beams = by_sun(soft, day, left, |mode| if mode == LightMode::Day { 0. } else { pool_level(mode) }) * (1. + 0.32 * rain.min(1.));
    if kit.has(HEADLAMPS) && kit.material(HEADLAMPS).opacity != beams {
        kit.edit(HEADLAMPS, false, |m| m.opacity = beams);
    }

    // 켜지는 동안 재질의 색은 모든 등의 평균이고, 등마다의 차이는 `lampTurn`이 준다. 청담대교의 조명이 이 색을 읽는다.
    let (off, on, share) = (by_sun(turn, day, left, lamp_off), level(lamp_level), lit.lamps);
    let turning = share > 0. && share < 1.;
    let mean = if share >= 1. { on } else { mix(off, on, share) };
    if kit.has(LED) {
        set(kit, LED, "lampTurn", if turning { vec![off / mean, on / mean, share] } else { vec![1.; 3] });
        let color = rgb(mean, mean, mean);
        if kit.material(LED).color != color {
            kit.edit(LED, false, |m| m.color = color);
            cheongdam_lighting(kit);
        }
    }
    if kit.has(POOLS) {
        set(kit, POOLS, "lampTurn", if turning { vec![0., 1., share] } else { vec![1.; 3] });
        let (visible, opacity) = (share > 0., level(pool_level) * (1. + 0.32 * rain.min(1.)));
        let now = kit.material(POOLS);
        if (now.visible, now.opacity) != (visible, opacity) {
            kit.edit(POOLS, false, |m| (m.visible, m.opacity) = (visible, opacity));
        }
    }
    if kit.has(COUNTERS) {
        let (visible, color) = (share > 0., rgb(share, share, share));
        let now = kit.material(COUNTERS);
        if now.visible != visible || visible && now.color != color {
            kit.edit(COUNTERS, false, |m| (m.visible, m.color) = (visible, color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::color;
    use crate::js;
    use crate::material::Material;
    use crate::scene::materials::{lighting_mode, sun_height, turning};
    use crate::scene::seoul_facades::{TOWER63, seoul_facade};
    use crate::scene::street_finish::{street_lighting, street_materials};

    fn near(a: f64, b: f64) -> bool {
        js::abs(a - b) < 1e-9
    }
    /// 2026년 3월 20일, 6월 15일, 12월 15일 0시(한국 표준시).
    const DAYS: [f64; 3] = [1773932400000., 1781449200000., 1797260400000.];

    /// 낮에는 모두 꺼지고 밤에는 모두 켜진다. 저녁에는 늘기만 하고, 가로등은 1분 남짓에 켜진다.
    #[test]
    fn windows_come_on_one_by_one_and_lamps_nearly_together() {
        if WEB_LOOK {
            return;
        }
        for midnight in DAYS {
            let (mut last, mut windows, mut lamps) = (None::<Lit>, 0, 0);
            for second in 0..86400 {
                let time = midnight + f64::from(second) * 1000.;
                let lit = Lit::at(sun_height(time));
                assert_eq!(lit, Lit::at(sun_height(time)));
                match (lighting_mode(None, time), turning(None, time)) {
                    (LightMode::Day, _) | (_, Some(Turn { from: LightMode::Day, .. })) => assert_eq!(lit, Lit { windows: 0., lamps: 0. }),
                    (LightMode::Night, None) => assert_eq!(lit, Lit { windows: 1., lamps: 1. }),
                    _ => {}
                }
                if second >= 43200 {
                    if let Some(l) = last {
                        assert!(lit.windows >= l.windows && lit.lamps >= l.lamps, "{midnight} {second}");
                        assert!(lit.windows - l.windows < 0.002, "{midnight} {second}");
                    }
                    windows += i32::from(lit.windows > 0. && lit.windows < 1.);
                    lamps += i32::from(lit.lamps > 0. && lit.lamps < 1.);
                }
                last = Some(lit);
            }
            assert!((2400..=3900).contains(&windows), "{midnight}: {windows}");
            assert!((50..=90).contains(&lamps), "{midnight}: {lamps}");
        }
    }

    /// 켜지는 중이 아니면 재질의 값이 `street_lighting`이 정한 그대로다.
    #[test]
    fn noon_and_midnight_keep_their_values() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        street_materials(&kit);
        for (day, sun) in [(LightMode::Day, 40.), (LightMode::Night, -30.)] {
            let facade = seoul_facade(&kit, LightMode::Night);
            street_lighting(&kit, day, 1.);
            let value = || (kit.material(LED).color.r, kit.material(POOLS).opacity, kit.material(POOLS).visible, kit.material(COUNTERS).visible);
            let before = value();
            light(&kit, Lit::at(sun), None, None, day, 0., 1.);
            let after = value();
            assert!(near(before.0, after.0) && (before.2, before.3) == (after.2, after.3));
            assert!(!after.2 || near(before.1, after.1));
            for key in [LED, POOLS] {
                assert!(kit.material(key).params.contains(&("lampTurn", vec![1.; 3].into())));
            }
            assert!(near(kit.material(facade).emissive_intensity, window_light(day)));
            // 바뀐 것이 없으면 다시 쓰지 않는다.
            let seen = kit.changed(0).1;
            light(&kit, Lit::at(sun), None, None, day, 0., 1.);
            assert!(kit.changed(seen).0.is_empty());
        }
    }

    /// 63빌딩은 저녁의 칸이든 밤의 칸이든 같은 순간에 같은 색이고, 낮과 밤에는 정한 색 그대로다.
    #[test]
    fn the_gold_of_63_darkens_with_the_sky() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let walls = [LightMode::Dusk, LightMode::Night].map(|m| seoul_facade(&kit, m));
        let tone = |key: Mat| match kit.material(key).params.iter().find(|p| p.0 == "bronzeTone") {
            Some((_, Param::Numbers(v))) => [v[0], v[1], v[2]],
            _ => panic!("색이 없다"),
        };
        // 만든 그대로는 구운 색이다.
        assert!(walls.iter().all(|key| tone(*key).iter().all(|v| near(*v, 1.))));
        let [by_day, at_night] = TOWER63.map(|c| color(c).to_array());
        let sky = |share: f64| Some(Turn { from: LightMode::Dusk, to: LightMode::Night, share });
        let list = [
            (3., None, LightMode::Dusk, 0.),
            (-2., sky(0.2), LightMode::Dusk, 0.2),
            (-4.9, sky(0.6), LightMode::Dusk, 0.6),
            (-5.1, sky(0.6), LightMode::Night, 0.6),
            (-30., None, LightMode::Night, 1.),
        ];
        for (sun, sky, day, share) in list {
            light(&kit, Lit::at(sun), None, sky, day, 0., 0.);
            let [dusk, night] = walls.map(tone);
            for i in 0..3 {
                let want = mix(by_day[i], at_night[i], share);
                assert!(near(by_day[i] * dusk[i], want) && near(at_night[i] * night[i], want), "{sun}");
            }
        }
        assert!(tone(walls[1]).iter().all(|v| near(*v, 1.)));
    }

    /// 저녁과 밤의 벽은 늘 같은 밝기이고, 자동차의 불빛은 가로등을 따라가지 않는다.
    #[test]
    fn walls_agree_and_headlamps_stay_out_of_it() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        street_materials(&kit);
        let walls = [LightMode::Dusk, LightMode::Night].map(|m| seoul_facade(&kit, m));
        street_lighting(&kit, LightMode::Dusk, 0.);
        let cars = kit.material(HEADLAMPS);
        let dark = |m: &Material| m.params.iter().find(|p| p.0 == "windowDark").cloned();
        for sun in [5., 1., -1.5, -4.] {
            light(&kit, Lit::at(sun), None, None, LightMode::Dusk, 0., 0.);
            let [a, b] = walls.map(|key| kit.material(key));
            assert!(near(a.emissive_intensity, b.emissive_intensity) && dark(&a).is_some() && dark(&a) == dark(&b));
            assert_eq!(kit.material(POOLS).visible, sun < LAMPS[0]);
            let now = kit.material(HEADLAMPS);
            assert!(now.visible == cars.visible && near(now.opacity, cars.opacity));
        }
        let turn = Some(Turn { from: LightMode::Dusk, to: LightMode::Night, share: 0.5 });
        light(&kit, Lit::at(-5.), turn, None, LightMode::Night, 0., 0.);
        let half = 0.5 * (window_light(LightMode::Dusk) + window_light(LightMode::Night));
        assert!(walls.iter().all(|key| near(kit.material(*key).emissive_intensity, half)));
        // 하늘이 아직 밤이 아니어도 다 켜진 창의 밝기는 밤과 같다.
        let sky = Some(Turn { from: LightMode::Dusk, to: LightMode::Night, share: 0.7 });
        light(&kit, Lit::at(-5.5), None, sky, LightMode::Night, 0., 0.);
        assert!(walls.iter().all(|key| near(kit.material(*key).emissive_intensity, window_light(LightMode::Night))));
    }
}
