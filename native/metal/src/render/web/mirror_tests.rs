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

/// 셰이더의 배열과 표가 여기의 수와 같다.
#[test]
fn the_shader_agrees_on_the_sizes() {
    let text = seoul_shaders::mirror();
    for part in [format!("array<vec4f, {}>", 2 * LAMPS), format!("array<Car, {CARS}>"), format!("const REACH: f32 = {FAR}.;"), format!("slot % {SIDE}u")] {
        assert!(text.contains(&part), "{part}");
    }
    assert!(BYTES < 300_000);
}
