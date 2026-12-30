//! 돌의 모형과 바닥 셰이더가 같은 빛에서 같은 밝기인지 화면 없이 견준다. 레일 위 2.6 m의 눈에서 10, 30, 60, 100 m를 보는
//! 침목 한 칸을 작은 격자에 그려, 보이는 돌의 평균과 돌이 없는 바닥의 평균을 잰다. 바닥은 사진의 평균색과
//! 평평한 노멀로 셈한다.
//! 침목은 가리기만 하고 평균에는 넣지 않는다.
use super::*;

const WIDE: usize = 100;
const TALL: usize = 24;
/// 가로 한 칸(m).
const CELL: f64 = 0.04;
/// 눈에서 자갈까지의 높이.
const EYE: f64 = 2.8;
const DISTANCES: [f64; 4] = [10., 30., 60., 100.];
/// `gravel_floor_02_Diffuse.jpg`의 선형 평균.
const PHOTO: [f64; 3] = [0.4211, 0.4036, 0.3444];

/// `look.rs`의 `stone_light`와 같은 값.
const LEAN: f64 = 0.728;
const LOOSE: [f64; 2] = [0.508, 0.85];
/// 곧은 빛의 몫과, 빛이 높을수록 줄어드는 몫.
const DIRECT: [f64; 2] = [0.75, 0.46];
const SHEEN: f64 = 0.095;
/// 가운데와 어깨의 밝기, 비스듬히 볼 때 더하는 몫.
const SHARE: [f64; 2] = [0.91, 0.86];
const SKIM: [f64; 2] = [0.131, 0.245];

#[derive(Clone, Copy)]
enum Seen {
    Nothing,
    Stone([f64; 3], [f64; 3]),
    Bed([f64; 3]),
    Tie,
}
#[derive(Clone, Copy)]
struct Light {
    toward: [f64; 3],
    /// 해나 등, 하늘빛, 환경맵의 고른 몫과 해 쪽의 몫. 모두 π로 나누기 앞이다.
    sun: f64,
    sky: f64,
    around: f64,
    lobe: f64,
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let long = dot(a, a).sqrt();
    a.map(|v| v / long)
}
fn blend(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn linear(hex: u32) -> [f64; 3] {
    let c = color(hex);
    [c.r, c.g, c.b]
}

/// 한 칸을 되풀이해 그린 격자.
struct Grid {
    seen: Vec<Seen>,
    depth: Vec<f64>,
    down: [f64; 2],
}
impl Grid {
    fn new(distance: f64) -> Self {
        let long = EYE.hypot(distance);
        Self { seen: vec![Seen::Nothing; WIDE * TALL], depth: vec![f64::INFINITY; WIDE * TALL], down: [EYE / long, distance / long] }
    }
    fn view(&self) -> [f64; 3] {
        [0., self.down[0], -self.down[1]]
    }
    fn face(&mut self, p: [[f64; 3]; 3], what: impl Fn([f64; 3]) -> Seen) {
        let [sin, cos] = self.down;
        let row = TIE_PITCH * sin / TALL as f64;
        let q = p.map(|a| [(a[0] + 2.) / CELL, (a[1] * cos + a[2] * sin) / row, a[2] * cos - a[1] * sin]);
        let turn = |a: [f64; 3], b: [f64; 3], x: f64, y: f64| (b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1]);
        let area = turn(q[0], q[1], q[2][0], q[2][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let least = |k: usize| (q.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min) - 0.5).ceil() as i64;
        let most = |k: usize| (q.iter().map(|v| v[k]).fold(f64::NEG_INFINITY, f64::max) - 0.5).floor() as i64;
        for x in least(0).max(0)..=most(0).min(WIDE as i64 - 1) {
            for y in least(1)..=most(1) {
                let (u, v) = (x as f64 + 0.5, y as f64 + 0.5);
                let c = turn(q[0], q[1], u, v) / area;
                let b = turn(q[2], q[0], u, v) / area;
                let part = [1. - b - c, b, c];
                if part.iter().any(|v| *v < 0.) {
                    continue;
                }
                let (tile, y) = (y.div_euclid(TALL as i64), y.rem_euclid(TALL as i64));
                let far = dot(part, [q[0][2], q[1][2], q[2][2]]) - tile as f64 * TIE_PITCH * cos;
                let at = y as usize * WIDE + x as usize;
                if far < self.depth[at] {
                    (self.depth[at], self.seen[at]) = (far, what(part));
                }
            }
        }
    }
    fn stones(&mut self, shape: &Geometry, side: f64) {
        for t in shape.vertices.chunks_exact(3) {
            let turned = |[x, y, z]: [f32; 3]| [f64::from(x) * side, f64::from(y), f64::from(z) * side];
            let colors = [0, 1, 2].map(|k| t[k].color.map(f64::from));
            let normal = turned(t[0].normal);
            self.face([0, 1, 2].map(|k| turned(t[k].position)), |part| {
                Seen::Stone(normal, std::array::from_fn(|c| dot(part, [colors[0][c], colors[1][c], colors[2][c]])))
            });
        }
    }
    fn bed(&mut self) {
        let mut line = vec![0., 0.36, 0.59, 0.75, 0.89, 1.08];
        line.extend(HEAP_PROFILE[..6].iter().map(|p| p[0]));
        let high = |x: f64| heap_height(x, 1., Form::Mound);
        let half = TIE_PITCH / 2.;
        for w in line.windows(2) {
            for [a, b] in [[w[0], w[1]], [-w[1], -w[0]]] {
                let (u, v) = (high(a), high(b));
                let normal = unit([u - v, b - a, 0.]);
                self.face([[a, u, -half], [b, v, -half], [b, v, half]], |_| Seen::Bed(normal));
                self.face([[a, u, -half], [b, v, half], [a, u, half]], |_| Seen::Bed(normal));
            }
        }
        let ends = [-1.228, -0.993, -0.538, -0.296, 0.296, 0.538, 0.993, 1.228];
        for w in ends.windows(2) {
            let ([a, b], [u, v]) = ([w[0], w[1]], [tie_top(w[0]), tie_top(w[1])]);
            for side in [-1., 1.] {
                let (edge, foot, middle) = (side * (half - 0.108), side * (half - 0.13), side * half);
                self.face([[a, u, edge], [b, v, edge], [b, v, middle]], |_| Seen::Tie);
                self.face([[a, u, edge], [b, v, middle], [a, u, middle]], |_| Seen::Tie);
                self.face([[a, u, edge], [b, v, edge], [b, -0.34, foot]], |_| Seen::Tie);
                self.face([[a, u, edge], [b, -0.34, foot], [a, -0.34, foot]], |_| Seen::Tie);
            }
        }
    }
    /// 침목 사이나 어깨에서 보이는 자갈의 평균 밝기.
    fn mean(&self, light: &Light, shoulder: bool) -> f64 {
        let view = self.view();
        let (mut sum, mut count) = (0., 0);
        for (i, seen) in self.seen.iter().enumerate() {
            let x = (((i % WIDE) as f64 + 0.5) * CELL - 2.).abs();
            let inside = if shoulder { (1.26..=1.98).contains(&x) } else { x <= 1.2 && (x - RAIL).abs() >= 0.075 };
            let (normal, base, floor) = match *seen {
                Seen::Stone(n, c) if inside => (n, std::array::from_fn(|k| c[k] * PICTURE[k]), false),
                Seen::Bed(n) if inside => (unit([n[0], n[1], n[2] + LEAN * view[2]]), bed_colour(x, view[1]), true),
                _ => continue,
            };
            sum += shine(light, view, normal, base, floor);
            count += 1;
        }
        assert!(count > 40, "보이는 자갈이 너무 적음: {count}");
        sum / f64::from(count)
    }
}
/// `seoul-ballast`의 색. 사진은 평균색이고 침목 옆의 그늘은 돌로 채운 자리를 보므로 뺀다.
fn bed_colour(x: f64, up: f64) -> [f64; 3] {
    let outer = smooth((x - 1.) / 0.28);
    let rail = (x - RAIL).abs();
    let stain = 1. - smooth((rail + 0.14 * (PHOTO[1] - 0.3) - 0.035) / 0.305);
    let foot = 1. - 0.32 * (1. - smooth((rail - 0.026) / 0.104));
    let i = BED_PROFILE.iter().position(|p| p[0] >= x).unwrap_or(BED_PROFILE.len() - 1);
    let ([a, _, p], [b, _, q]) = (BED_PROFILE[i - 1], BED_PROFILE[i]);
    let shade = if x >= HEAP_PROFILE[0][0] { mound_light(x) } else { blend(p, q, (x - a) / (b - a)) };
    let gain = blend(SHARE[0], SHARE[1], outer) * (1. + blend(SKIM[0], SKIM[1], outer) * (-20. * up).exp2());
    std::array::from_fn(|k| {
        let tint = blend(blend(INNER[k], OUTER[k], outer), [0.96, 0.67, 0.50][k], stain);
        (PHOTO[k] * 0.98 + 0.011) * tint * 0.99 * foot * shade * gain
    })
}
/// three.js의 식을 옮긴 밝기에 π를 곱한 값.
fn shine(light: &Light, view: [f64; 3], normal: [f64; 3], base: [f64; 3], floor: bool) -> f64 {
    let Light { toward, sun, sky, around, lobe } = *light;
    let facing = dot(normal, toward);
    let direct = if floor {
        let loose = LOOSE[0] * (1. + LOOSE[1] * toward[1]);
        0.5 * (facing + (facing * facing + loose * loose).sqrt())
    } else {
        facing.max(0.)
    };
    let half = unit(std::array::from_fn(|k| toward[k] + view[k]));
    let edge = 0.04 + 0.96 * (1. - dot(view, half)).powi(5);
    let rough = 0.95f64.powi(4);
    let (nv, nl, nh) = (dot(normal, view).max(0.001), facing.max(0.), dot(normal, half));
    let spread = nh * nh * (rough - 1.) + 1.;
    let slip = |a: f64, b: f64| a * (rough + (1. - rough) * b * b).sqrt();
    let mut gloss = if nl > 0. { edge * rough / (spread * spread) * 0.5 * nl / (slip(nl, nv) + slip(nv, nl)) } else { 0. };
    if floor {
        gloss += PI * SHEEN * edge * direct;
    }
    let up = 0.5 + 0.5 * normal[1];
    let env = around * up + lobe * 0.5 * (facing + (facing * facing + 0.04).sqrt());
    let (warm, blue, soil, tone) = (linear(0xfff4e5), linear(0xe1edff), linear(0x887568), linear(BROWNISH));
    // 겉에서 되비친 만큼은 속으로 들지 않는다.
    let share = (1. - edge) * if floor { DIRECT[0] * (1. - DIRECT[1] * toward[1]) } else { 1. };
    let each = |k: usize| {
        let given = sun * warm[k] * direct * share + sky * blend(soil[k], blue[k], up) + env;
        base[k] * tone[k] * given + sun * warm[k] * gloss + 0.04 * env
    };
    0.2126 * each(0) + 0.7152 * each(1) + 0.0722 * each(2)
}

/// 해의 높이와 방향, 흐린 날, 전조등마다 돌과 바닥의 밝기가 평균 10% 안에서 같다. 한 거리에서만 보면 돌이 놓인 꼴에 따라
/// 20%까지 벌어진다. 바닥의 값은 화면에서 잰 비로 고친 것이라 이 셈과는 어긋난다. 셈의 돌은 낮의 화면보다 밝고, 그 까닭은
/// 다 찾지 못했다. 크게 틀어지는 것만 잡는다. 빛의 세기는 `lighting.rs`의 낮과 저녁에서, 환경맵의 몫은 하늘 그림에서 셈했다.
#[test]
fn stones_and_their_floor_are_equally_bright() {
    let scenes = DISTANCES.map(|distance| {
        let mut stones = Grid::new(distance);
        stones.stones(&AWAY.crib, 1.);
        stones.stones(&AWAY.shoulder, 1.);
        stones.stones(&AWAY.shoulder, -1.);
        let mut floor = Grid::new(distance);
        stones.bed();
        floor.bed();
        (stones, floor)
    });
    let day = Light { toward: [0., 1., 0.], sun: 2.515, sky: 1.84, around: 0.32, lobe: 1.565 };
    let dusk = Light { sun: 0.85, sky: 0.77, around: 0.29, lobe: 0.1, ..day };
    let cloudy = Light { sun: 0.93, sky: 2.43, around: 0.53, lobe: 0., ..day };
    let lamp = Light { sun: 6., sky: 0.1, around: 0.06, lobe: 0., ..day };
    // 0도는 해를 등지고, 180도는 마주 본다.
    let from = |high: f64, turn: f64| {
        let ((sin, cos), (aside, ahead)) = ((high * PI / 180.).sin_cos(), (turn * PI / 180.).sin_cos());
        [cos * aside, sin, -cos * ahead]
    };
    let mut skies = vec![("흐린 날", Light { toward: from(38., 180.), ..cloudy })];
    for (high, name, light) in [(60., "낮 60도", day), (38., "낮 38도", day), (15., "저녁 15도", dusk), (10., "저녁 10도", dusk)] {
        skies.extend([0., 45., 90., 135., 180.].map(|turn| (name, Light { toward: from(high, turn), ..light })));
    }
    let check = |name: &str, light: &dyn Fn(f64) -> Light| {
        let mut all = vec![];
        for shoulder in [false, true] {
            for (distance, (stones, floor)) in DISTANCES.iter().zip(&scenes) {
                let light = light(*distance);
                let ratio = stones.mean(&light, shoulder) / floor.mean(&light, shoulder);
                assert!((ratio - 1.).abs() < 0.2, "{name} {:?} {distance} m 어깨 {shoulder}: {ratio:.3}", light.toward);
                all.push(ratio);
            }
        }
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        assert!((mean - 1.).abs() < 0.1, "{name} {:?}: {mean:.3}", light(30.).toward);
    };
    for (name, light) in &skies {
        check(name, &|_| *light);
    }
    // 눈의 2.5 m 앞, 레일 위 4.6 m에서 비추는 등.
    check("전조등", &|distance| Light { toward: unit([0., 4.6, 2.5 - distance]), ..lamp });
}

/// 위의 셈이 셰이더와 같은 값을 쓴다.
#[test]
fn the_shader_uses_the_same_numbers() {
    let text = include_str!("../../../../render/web/shaders/look.rs");
    for part in [
        "normal+.728*(seen-skyward",
        "loose=.508*(1.+.85*high)",
        "taken=max(.75*(1.-.46*high)*lit+",
        "directSpecular+=.095*turned*",
        "mix(.91,.86,outer)",
        "mix(.131,.245,outer)*skim",
        "exp2(-20.*max(",
    ] {
        assert_eq!(text.matches(part).count(), 1, "{part}");
    }
}
