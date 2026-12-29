//! 가게와 이름 있는 건물, 여의도 탑의 불빛을 낮에서 밤까지 잇는다.
//!
//! 도시의 칸은 낮, 저녁, 밤이 바뀔 때 뒤에서 다시 지어져 하나씩 늦게 들어온다. 그래서 세 때의 재질이 언제나 같은
//! 밝기를 갖게 하면 새 칸이 들어와도 튀지 않는다. 여기서는 재질의 값만 바꾼다. 때마다의 밝기는 그 재질을 만드는
//! 곳에 있고, 그 사이를 잇는 때와 저녁의 중간값은 추정이다.
use super::evening_lights::Lit;
use super::korean_cafes::{cafe_light, cafe_pool, shut_cafe_light};
use super::materials::{LightMode, Turn, by_sun};
use super::shopfronts::{shut_sign_light, sign_light};
use super::storefronts::{entrance_pool, store_light};
use crate::geom::{Color, color, rgb};
use crate::lines::mix;
use crate::material::{Mat, Material, Surfaces, WEB_LOOK};
use std::sync::{Arc, Mutex};

/// 재질이 무엇의 불빛인지. 값을 정하는 식이 저마다 다르다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Glow {
    /// 편의점의 안과 간판.
    Store,
    /// 가게 간판과 그 위의 돋은 글자.
    Sign,
    /// 카페와 빵집의 안과 간판. 조명을 받지 않는다.
    Cafe,
    /// 영업이 끝난 가게의 간판과 카페. 낮에는 연 가게와 같고 저녁에 꺼진다.
    ShutSign,
    ShutCafe,
    /// 편의점과 카페 문 앞 바닥의 불빛.
    StorePool,
    CafePool,
    /// 낮에도 켜져 있는 띠등. 낮의 색이 밤의 색의 몇 배인지를 갖는다.
    Strip([f64; 3]),
    /// 켜지지 않는 창. `Strip`과 같되 조명을 받고, 벽처럼 색이 정점에 있다.
    Pane([f64; 3]),
    /// 낮에는 꺼진 창과 등. 저녁의 창과 함께 밝아진다.
    Lamp,
}

/// 이 순간의 밝기. 같으면 아무것도 쓰지 않는다.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Levels {
    store: f64,
    sign: f64,
    cafe: f64,
    /// 영업이 끝난 간판과 카페.
    shut: [f64; 2],
    pools: [f64; 2],
    strip: f64,
    lamp: f64,
}
impl Levels {
    fn at(lit: Lit, turn: Option<Turn>, day: LightMode, left: f64) -> Self {
        // 칸마다 제 간판을 가지므로 넘어가는 동안 프레임마다 쓰지 않게 계단으로 준다. 한 계단은 1초쯤이다.
        let turn = steps(turn);
        let level = |value: fn(LightMode) -> f64| by_sun(turn, day, left, value);
        Self {
            store: level(store_light),
            sign: level(sign_light),
            cafe: level(cafe_light),
            shut: [level(shut_sign_light), level(shut_cafe_light)],
            pools: [level(entrance_pool), level(cafe_pool)],
            strip: level(|mode| if mode == LightMode::Day { 0. } else { 1. }),
            lamp: (lit.windows * 512.).round() / 512.,
        }
    }
    fn write(&self, kit: &Surfaces, key: Mat, glow: Glow) {
        let shine = |copy: bool, v: f64| {
            let now = if copy { kit.vertex_material(key) } else { kit.material(key) };
            if now.emissive_intensity != v {
                kit.edit(key, copy, |m| m.emissive_intensity = v);
            }
        };
        let paint = |copy: bool, c: Color| {
            let now = if copy { kit.vertex_material(key) } else { kit.material(key) };
            if now.color != c {
                kit.edit(key, copy, |m| m.color = c);
            }
        };
        let between = |day: [f64; 3]| {
            let [r, g, b] = day.map(|v| mix(v, 1., self.strip));
            rgb(r, g, b)
        };
        let spread = |v: f64| {
            if kit.material(key).opacity != v {
                kit.edit(key, false, |m| m.opacity = v);
            }
        };
        match glow {
            Glow::Store => shine(false, self.store),
            Glow::Sign => shine(false, self.sign),
            Glow::Cafe => paint(false, rgb(self.cafe, self.cafe, self.cafe)),
            Glow::ShutSign => shine(false, self.shut[0]),
            Glow::ShutCafe => paint(false, rgb(self.shut[1], self.shut[1], self.shut[1])),
            Glow::StorePool => spread(self.pools[0]),
            Glow::CafePool => spread(self.pools[1]),
            Glow::Strip(day) => paint(false, between(day)),
            Glow::Pane(day) => [false, true].into_iter().for_each(|copy| paint(copy, between(day))),
            // 벽의 창은 정점에, 상자로 세운 등은 인스턴스에 색이 있다.
            Glow::Lamp => [false, true].into_iter().for_each(|copy| shine(copy, self.lamp)),
        }
    }
}
/// 넘어가는 몫을 256계단으로 나눈다. 두 끝은 그대로다.
pub(super) fn steps(turn: Option<Turn>) -> Option<Turn> {
    turn.map(|t| Turn { share: (t.share * 256.).round() / 256., ..t })
}

/// 짓는 쪽에서 적어 두는 재질들.
#[derive(Default)]
struct Book {
    list: Vec<(Mat, Glow)>,
    /// 마지막으로 쓴 뒤에 새 재질이 왔다.
    fresh: bool,
    last: Option<Levels>,
}
#[derive(Default)]
struct Books(Mutex<Book>);
fn books(kit: &Surfaces) -> Arc<Books> {
    kit.memo.get(Books::default)
}

/// 재질을 `kit`에 넣은 다음에 부른다. 이때부터 `light`가 밝기를 정한다.
pub fn follow(kit: &Surfaces, key: Mat, glow: Glow) -> Mat {
    let books = books(kit);
    let mut book = books.0.lock().unwrap_or_else(|e| e.into_inner());
    if !book.list.iter().any(|b| b.0 == key) {
        book.list.push((key, glow));
    }
    book.fresh = true;
    key
}
/// 프레임마다 그리기 전에 부른다. 밝기가 달라졌거나 새 재질이 왔을 때만 쓴다.
pub fn light(kit: &Surfaces, lit: Lit, turn: Option<Turn>, day: LightMode, left: f64) {
    let now = Levels::at(lit, turn, day, left);
    let books = books(kit);
    let mut book = books.0.lock().unwrap_or_else(|e| e.into_inner());
    if !book.fresh && book.last == Some(now) {
        return;
    }
    // 칸이 사라지면 그 간판의 재질도 없어진다.
    book.list.retain(|&(key, glow)| {
        let here = kit.has(key);
        if here {
            now.write(kit, key, glow);
        }
        here
    });
    (book.fresh, book.last) = (false, Some(now));
}

/// 낮에는 꺼져 있고 밤에는 켜져 있는 것의 재질과 색. 낮과 밤은 `off`와 `on` 그대로다. 저녁에는 꺼진 모습에 켜진 색의
/// 빛을 더한 재질을 써서, 6도에는 낮과 같고 -5도에는 밤과 거의 같다.
pub fn kindled(kit: &Surfaces, mode: LightMode, off: (Mat, u32), on: (Mat, u32)) -> (Mat, u32) {
    match mode {
        LightMode::Day => return off,
        LightMode::Dusk if !WEB_LOOK => {}
        _ => return on,
    }
    let base = kit.material(off.0);
    let name = format!("Evening {} {:06x}", base.name, on.1);
    let key = crate::material::mat(&name);
    if !kit.has(key) {
        kit.set(&name, Material { emissive: color(on.1), emissive_intensity: 1., ..(*base).clone() });
        follow(kit, key, Glow::Lamp);
    }
    (key, off.1)
}
/// 낮에도 켜져 있지만 저녁부터 더 밝은 띠등의 재질과 색. 낮의 색과 밤의 색을 받는다.
pub fn strip(kit: &Surfaces, mode: LightMode, day: u32, night: u32) -> (Mat, u32) {
    shifting(kit, mode, Mat::LIGHT, Glow::Strip, day, night)
}
/// 켜지지 않는 창의 재질과 색. 저녁에 `day`에서 `night`로 간다.
pub fn pane(kit: &Surfaces, mode: LightMode, day: u32, night: u32) -> (Mat, u32) {
    shifting(kit, mode, Mat::PAINT, Glow::Pane, day, night)
}
fn shifting(kit: &Surfaces, mode: LightMode, base: Mat, glow: fn([f64; 3]) -> Glow, day: u32, night: u32) -> (Mat, u32) {
    match mode {
        LightMode::Day => return (base, day),
        LightMode::Dusk if !WEB_LOOK => {}
        _ => return (base, night),
    }
    let base = kit.material(base);
    let name = format!("Evening {} {day:06x} {night:06x}", base.name);
    let key = crate::material::mat(&name);
    if !kit.has(key) {
        kit.set(&name, (*base).clone());
        let (a, b) = (color(day).to_array(), color(night).to_array());
        follow(kit, key, glow(std::array::from_fn(|i| a[i] / b[i])));
    }
    (key, night)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::js;
    use crate::scene::materials::{daylight_left, lighting_mode, sun_height, turning};

    const MODES: [LightMode; 3] = [LightMode::Day, LightMode::Dusk, LightMode::Night];
    /// 2026년 3월 20일 0시(한국 표준시).
    const MIDNIGHT: f64 = 1773932400000.;

    fn near(a: f64, b: f64) -> bool {
        js::abs(a - b) < 1e-9
    }
    fn at(time: f64) -> Levels {
        let sun = sun_height(time);
        Levels::at(Lit::at(sun), turning(None, time), lighting_mode(None, time), daylight_left(sun))
    }
    fn list(l: Levels) -> [f64; 7] {
        [l.store, l.sign, l.cafe, l.pools[0], l.pools[1], l.strip, l.lamp]
    }

    /// 정오와 한밤은 정한 값 그대로이고, 그 사이는 밝아지기만 하며 10초에 100분의 5를 넘게 뛰지 않는다.
    #[test]
    fn shops_brighten_without_a_jump() {
        if WEB_LOOK {
            return;
        }
        let (noon, night) = (list(at(MIDNIGHT + 43200e3)), list(at(MIDNIGHT + 86000e3)));
        let want = |mode| [store_light(mode), sign_light(mode), cafe_light(mode), entrance_pool(mode), cafe_pool(mode)];
        for (now, mode) in [(noon, LightMode::Day), (night, LightMode::Night)] {
            assert!(want(mode).iter().zip(now).all(|(a, b)| near(*a, b)), "{mode:?}: {now:?}");
        }
        assert!(near(noon[5], 0.) && near(noon[6], 0.) && near(night[5], 1.) && near(night[6], 1.));
        let mut last = noon;
        for i in 1..=4280 {
            let now = list(at(MIDNIGHT + 43200e3 + f64::from(i) * 10e3));
            for ((a, b), (from, to)) in last.iter().zip(now).zip(noon.iter().zip(night)) {
                let step = (b - a) / (to - from);
                assert!((-1e-9..0.05).contains(&step), "{i}: {step}");
            }
            last = now;
        }
    }

    /// 닫힌 가게는 낮에 연 가게와 같은 밝기로 시작해 어두워지기만 하고, 밤에는 연 가게보다 훨씬 어둡다.
    #[test]
    fn shut_shops_go_dark_with_the_sun() {
        if WEB_LOOK {
            return;
        }
        let noon = at(MIDNIGHT + 43200e3);
        assert!(near(noon.shut[0], noon.sign) && near(noon.shut[1], noon.cafe));
        let mut last = noon.shut;
        for i in 1..=4280 {
            let now = at(MIDNIGHT + 43200e3 + f64::from(i) * 10e3).shut;
            assert!(last.iter().zip(now).all(|(a, b)| b <= a + 1e-9 && a - b < 0.05), "{i}: {last:?} {now:?}");
            last = now;
        }
        let night = at(MIDNIGHT + 86000e3);
        assert!(near(last[0], 0.) && night.shut[1] < night.cafe * 0.1);
    }

    /// 어느 때에 지은 칸이든 같은 순간에는 같은 밝기이고, 바뀐 것이 없으면 쓰지 않는다.
    #[test]
    fn tiles_of_every_mode_agree() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        // 앞선 때의 값으로 만들어진 재질이 섞여 있다.
        let signs = MODES.map(|m| {
            let key = kit.set(&format!("sign {m:?}"), Material { emissive_intensity: sign_light(m), ..Material::standard() });
            follow(&kit, key, Glow::Sign)
        });
        light(&kit, Lit::at(1.), None, LightMode::Dusk, 0.25);
        let want = mix(sign_light(LightMode::Dusk), sign_light(LightMode::Day), 0.25);
        assert!(signs.iter().all(|k| near(kit.material(*k).emissive_intensity, want)));
        let seen = kit.changed(0).1;
        light(&kit, Lit::at(1.), None, LightMode::Dusk, 0.25);
        assert!(kit.changed(seen).0.is_empty());
        // 나중에 온 칸도 바로 맞춘다. 사라진 칸은 잊는다.
        kit.remove(&signs[..1]);
        let late = kit.set("late", Material { emissive_intensity: 9., ..Material::standard() });
        follow(&kit, late, Glow::Sign);
        light(&kit, Lit::at(1.), None, LightMode::Dusk, 0.25);
        assert!(near(kit.material(late).emissive_intensity, want) && !kit.has(signs[0]));
    }

    /// 낮과 밤은 전과 같은 재질이고, 저녁의 창은 꺼진 모습에서 시작한다.
    #[test]
    fn windows_of_named_buildings_start_dark() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let (off, on) = ((Mat::PAINT, 0x86a2a8), (Mat::LIGHT, 0xffdca6));
        let [day, dusk, night] = MODES.map(|m| kindled(&kit, m, off, on));
        assert!(day == off && night == on && dusk.1 == off.1 && dusk.0 != off.0);
        let paint = kit.material(Mat::PAINT);
        for (sun, want) in [(6., 0.), (-5.5, 1.)] {
            light(&kit, Lit::at(sun), None, LightMode::Dusk, 0.);
            for m in [kit.material(dusk.0), kit.vertex_material(dusk.0)] {
                assert!(near(m.emissive_intensity, want));
                assert!(near(m.roughness, paint.roughness) && near(m.metalness, paint.metalness) && near(m.polish, paint.polish));
            }
        }
        // 띠등은 낮의 색에서 밤의 색으로 간다.
        let [day, dusk, night] = MODES.map(|m| strip(&kit, m, 0xb8b8ae, 0xffeec5));
        for (left, want) in [(1., day.1), (0., night.1)] {
            light(&kit, Lit::at(3.), None, LightMode::Dusk, left);
            let mut shown = kit.material(dusk.0).color;
            let shown = shown.multiply(color(dusk.1)).to_array();
            assert!(shown.iter().zip(color(want).to_array()).all(|(a, b)| near(*a, b)));
        }
    }

    /// 켜지지 않는 창도 낮의 색에서 밤의 색으로 가고, 벽과 상자의 재질이 같은 색이다.
    #[test]
    fn unlit_panes_start_in_the_colour_of_the_day() {
        if WEB_LOOK {
            return;
        }
        let kit = Surfaces::open();
        let (glass, dark) = (0x2a3b46, 0x4a4d48);
        let [day, dusk, night] = MODES.map(|m| pane(&kit, m, glass, dark));
        assert!(day == (Mat::PAINT, glass) && night == (Mat::PAINT, dark) && dusk.1 == dark && dusk.0 != Mat::PAINT);
        for (left, want) in [(1., glass), (0., dark)] {
            light(&kit, Lit::at(3.), None, LightMode::Dusk, left);
            for m in [kit.material(dusk.0), kit.vertex_material(dusk.0)] {
                let mut shown = m.color;
                let shown = shown.multiply(color(dusk.1)).to_array();
                assert!(shown.iter().zip(color(want).to_array()).all(|(a, b)| near(*a, b)));
            }
        }
    }
}
