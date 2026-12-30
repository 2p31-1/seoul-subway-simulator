//! 반사의 평균색을 믿을 물체와 비출 차를 고르는 규칙. 쏘는 시험은 `rays_tests.rs`에 있다.
use super::*;
use seoul_port::{
    geom::Color,
    material::{self as port, Program},
};

fn made(m: &port::Material) -> Material {
    let program = m.program.map(|_| 1);
    Material::native(m, 0, program, Default::default(), |_| 0)
}

#[test]
fn only_plain_things_have_a_mean_colour() {
    let plain = port::Material { color: Color { r: 0.5, g: 0.25, b: 1. }, ..port::Material::standard() };
    let got = Paint::of(&made(&plain), true).times([1., 2., 0.5]);
    assert_eq!((got.colour, got.known), ([0.5; 3], true));
    // 객차, 금속, 빛나는 것, 색을 스스로 정하는 것은 모른다.
    assert!(!Paint::of(&made(&plain), false).known);
    let glowing = port::Material { emissive: Color { r: 0., g: 1., b: 0. }, emissive_intensity: 1., ..plain.clone() };
    let steel = port::Material { metalness: 0.76, ..plain.clone() };
    for m in [glowing, steel, plain.clone().with_program(Program("windows"), vec![]), port::Material::basic()] {
        assert!(!Paint::of(&made(&m), true).known);
    }
    assert!(Paint::of(&made(&plain.with_program(Program("built-surface-v1"), vec![])), true).known);
}

/// 아직 올라오지 않은 그림은 새 그림이 올라온 프레임에만 다시 묻고, 답을 안 것은 사라질 때까지 묻지 않는다.
#[test]
fn a_missing_picture_is_asked_for_again_only_after_an_upload() {
    let mut patterns = Patterns::default();
    let mut frame = |landed: u64, there: bool, answer: Option<bool>| {
        let mut asked = 0;
        patterns.renew(landed, |_| there);
        // 한 프레임에 같은 그림을 쓰는 물체가 둘이다.
        let [a, b] = [(); 2].map(|()| {
            patterns.repeats(7, || {
                asked += 1;
                answer
            })
        });
        assert_eq!(a, b);
        (asked, a)
    };
    assert_eq!(frame(0, true, None), (1, false));
    assert_eq!(frame(0, true, Some(true)), (0, false));
    // 다른 그림이 올라왔다.
    assert_eq!(frame(1, true, None), (1, false));
    assert_eq!(frame(1, true, Some(true)), (0, false));
    assert_eq!(frame(3, true, Some(true)), (1, true));
    assert_eq!(frame(4, true, None), (0, true));
    // 사라진 그림은 잊는다.
    assert_eq!(frame(4, false, Some(false)), (1, false));
}

#[test]
fn points_are_spread_over_the_whole_shape() {
    assert_eq!(runs(6), [(0, 6)]);
    for count in [97, 300, 4_000_000_000] {
        let runs = runs(count);
        assert_eq!(runs.iter().map(|r| r.1).sum::<u32>(), POINTS);
        assert_eq!((runs[0].0, runs[7].0 + runs[7].1), (0, count));
    }
}

fn coach() -> Material {
    made(&port::Material::standard().with_program(Program("rail-v3-body"), vec![("railSize", vec![1.5, 1.1, 10., 3.8].into())]))
}

#[test]
fn cars_beside_the_eye_are_mirrors_once() {
    let at = |x: f64| DMat4::from_translation(DVec3::new(x, 0., 0.));
    let see = |x: f64| Car::of(&coach(), &at(x), DVec3::new(0., 2., 0.));
    assert!((see(5.).unwrap().away - 3.5).abs() < 1e-9);
    // 눈이 탄 차와 먼 차, 객차가 아닌 것은 뺀다.
    assert!(see(1.).is_none() && see(40.).is_none());
    assert!(Car::of(&made(&port::Material::standard()), &at(5.), DVec3::ZERO).is_none());
    let mut list = vec![];
    for x in [9., 5., 5.] {
        see(x).unwrap().keep(&mut list);
    }
    assert_eq!(list.len(), 2);
    let out = numbers(DVec3::new(0., 2., 0.), &[], [0.7, 0.], &mut list);
    assert_eq!((out.len(), out[0], out[1], out[2], out[4]), (NUMBERS, 2., 0., 0.7, 1.));
    // 가까운 차가 먼저다. 옆 방향과 너비의 반, 길이 방향과 길이의 반, 눈에서 본 자리와 높이.
    let first = (4 + 2 * LAMPS) * 4;
    assert_eq!(out[first..first + 12], [1., 0., 0., 1.5, 0., 0., 1., 10., 5., -2., 0., 3.8]);
}

/// 화면에 한 점이라도 드는 옆면은 남기고, 눈 뒤에 이어진 칸은 뺀다.
#[test]
fn cars_out_of_the_picture_are_left_out() {
    let eye = DVec3::new(0., 2., 0.);
    let lens = DMat4::perspective_rh_gl(1., 1.6, 0.035, 13000.);
    let whole = |turn: f64| lens * DMat4::from_rotation_y(turn) * DMat4::from_translation(-eye);
    let car = |x: f64, z: f64| Car::of(&coach(), &DMat4::from_translation(DVec3::new(x, 0., z)), eye);
    // 눈이 앞 칸의 운전실에 있을 때의 둘째 칸. 돌아보면 보인다.
    let next = car(0., 29.5).unwrap();
    assert!(!next.shown(&whole(0.)) && next.shown(&whole(std::f64::consts::PI)));
    // 옆 선로의 차는 앞쪽 끝만 보여도 남고, 먼 옆의 차는 빠진다.
    assert!(car(5., 0.).unwrap().shown(&whole(0.)) && !car(30., 0.).unwrap().shown(&whole(0.)));
    let (mut kept, mut left) = (0, 0);
    for k in 0..12 * 11 * 11 {
        let (turn, x, z) = (f64::from(k / 121) * 0.5, f64::from(k / 11 % 11) * 6. - 30., f64::from(k % 11) * 7. - 35.);
        let (Some(c), whole) = (car(x, z), whole(turn)) else { continue };
        // 셰이더가 옆면으로 치는 두께의 안팎이다.
        let seen = (0..2 * 2 * 5 * 41).any(|p| {
            let (side, thick) = (f64::from(p % 2) * 2. - 1., f64::from(p / 2 % 2) * 0.38 - 0.3);
            let (y, along) = (0.5 + f64::from(p / 4 % 5) * 0.75, f64::from(p / 20) / 2. - 10.);
            let at = whole * DVec4::new(x + side * (1.5 + thick), y, z + along, 1.);
            at.truncate().abs().max_element() <= at.w
        });
        let shown = c.shown(&whole);
        assert!(shown || !seen, "{turn} {x} {z}");
        (kept, left) = (kept + usize::from(shown), left + usize::from(!shown));
    }
    assert!(kept > 100 && left > 100, "{kept} {left}");
}

/// 셰이더의 배열과 표가 여기의 수와 같다.
#[test]
fn the_shader_agrees_on_the_sizes() {
    let text = seoul_shaders::mirror();
    for part in [format!("array<vec4f, {}>", 2 * LAMPS), format!("array<Car, {CARS}>"), format!("const REACH: f32 = {FAR}.;"), format!("slot % {SIDE}u")] {
        assert!(text.contains(&part), "{part}");
    }
    assert!(BYTES < 300_000);
}
