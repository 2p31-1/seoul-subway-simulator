//! 2호선 신정지선과 3·4호선 새 전동차의 객실 부품: 좌석 끝 옆판, 손잡이 봉, 천장.
//! 손잡이 봉과 천장의 긴 살은 6~9호선과 신분당선도 함께 쓴다.
//!
//! 모양은 2호선 209편성(2023년 4월, https://transphoto.org/photo/1871767/)과 3호선
//! 316편성(2022년 2월, https://transphoto.org/photo/1871748/)의 객실 사진을 보고 만들었다.
//! 치수는 문 너비 1.3 m와 좌석 너비를 자로 삼아 사진에서 어림한 값이다. 4호선은 객실
//! 사진을 찾지 못해 같은 모양을 쓴다.
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::saloon_profile::{Saloon, Trim};
use crate::train::straps::Strap;
use crate::train::util::*;

const STEEL: f64 = rgb(0xcad1d6);
const WHITE: f64 = rgb(0xe6e6e2);
const RAIL_HEIGHT: f64 = 1.91;
const RAIL_X: f64 = 0.726;

/// 좌석 끝. 바닥 쪽에서 돌아 올라 벽으로 들어가는 봉에 유리를 물리고, 유리 아래쪽은 반투명하다.
/// `q`는 문 쪽을 향한 방향, `d`는 벽에서 잰 거리.
pub fn side_screen(m: &CoachMesh, f: &TrainSpec, side: f64, z: f64, q: f64) {
    let at = |u: f64| move |d: f64, h: f64| [side * (f.width / 2. - d), f.floor + h, z + q * u];
    let bar = |points: &[UV], r: f64| {
        m.tube(RAIL, STEEL, &points.iter().map(|[d, h]| at(0.)(*d, *h)).collect::<Vec<_>>(), r, 10., false);
    };
    bar(
        &[
            [0.12, 0.18],
            [0.52, 0.18],
            [0.601, 0.214],
            [0.655, 0.306],
            [0.69, 0.46],
            [0.7, 0.62],
            [0.69, 0.81],
            [0.655, 1.1],
            [0.602, 1.42],
            [0.556, 1.62],
            [0.508, 1.719],
            [0.43, 1.765],
            [0.12, 1.777],
        ],
        0.017,
    );
    bar(&[[0.12, 1.245], [0.633, 1.222]], 0.015);
    let clear = [[0.13, 0.215], [0.5, 0.215], [0.59, 0.27], [0.642, 0.43], [0.652, 0.62], [0.618, 0.92], [0.55, 1.04], [0.45, 1.09], [0.13, 1.1]];
    m.fill(PANE, rgb(0x94aeb5), &at(0.), &clear);
    let frosted =
        [[0.13, 0.215], [0.5, 0.215], [0.59, 0.27], [0.642, 0.43], [0.65, 0.55], [0.628, 0.68], [0.56, 0.79], [0.44, 0.85], [0.13, 0.9]];
    m.fill(FROST, rgb(if f.code == "K2" { 0xa3a8a4 } else { 0xdbe5e3 }), &at(0.004), &frosted);
    for [d, h] in [[0.648, 0.345], [0.667, 0.74], [0.636, 1.03]] {
        m.box_(RAIL, STEEL, at(0.)(d - 0.012, h), [0.074, 0.046, 0.026]);
    }
    m.box_(RAIL, STEEL, at(0.)(0.36, 0.197), [0.09, 0.024, 0.026]);
}

/// 손잡이 봉은 문마다 끊긴다. 천장에서 굽어 내려온 흰 팔이 둥근 끝으로 봉을 문다.
/// 돌려주는 값은 봉 하나하나의 시작과 끝이다.
pub fn rails(f: &TrainSpec, a: f64, b: f64) -> Vec<[f64; 2]> {
    let jamb = f.door_width / 2. + 0.05;
    let starts = std::iter::once(a + 0.12).chain(f.doors.iter().map(|d| d + jamb));
    let ends = f.doors.iter().map(|d| d - jamb).chain(std::iter::once(b - 0.12));
    // 신분당선 맨 앞의 장 위에는 손잡이가 없다(1870809).
    let skip = usize::from(f.code == "Kg" && a > 0.6 - f.length / 2.);
    starts.zip(ends).skip(skip).map(|(a, b)| [a, b]).filter(|[a, b]| b - a > 0.6).collect()
}

/// 봉 양 끝을 무엇이 잡는가.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// 천장에서 굽어 내려온 흰 팔.
    Arms,
    /// 천장까지 선 강철 봉. 두 줄 사이를 가로대가 잇고 가로대에도 손잡이가 둘 달린다.
    Posts,
}

/// 봉이 문마다 끊기는 차종. 6호선 628편성(1871369), 7호선 736편성(1871209), 8호선 804편성
/// (1871197), 9호선 940편성(1871028), 신분당선 D20편성(1870810)의 사진에서 보았다. 괄호 안은
/// https://transphoto.org/photo/ 뒤의 번호다. 경강선은 371211호의 2026년 7월 사진
/// (https://commons.wikimedia.org/wiki/File:20260707_37111편성_내부.jpg)이다.
fn hold(code: &str, trim: Trim) -> Option<Hold> {
    match trim {
        _ if code == "Kh" => Some(Hold::Arms),
        Trim::Moulded | Trim::Nine | Trim::Dx => Some(Hold::Arms),
        Trim::Stainless => Some(Hold::Posts),
        _ => None,
    }
}
pub fn broken_rails(code: &str, trim: Trim) -> bool {
    hold(code, trim).is_some()
}

/// 끊긴 봉에 손잡이가 달린 자리.
pub fn broken_straps(f: &TrainSpec, a: f64, b: f64) -> Vec<Strap> {
    let hung = rails(f, a, b).into_iter().flat_map(|[start, end]| {
        let count = js::floor((end - start - 0.26) / 0.33);
        js::range(0., count).map(move |i| (i, mix(start + 0.14, end - 0.14, (i + 0.5) / count)))
    });
    hung.map(|(i, z)| Strap { z, low: stem_foot(f, z, i), bar: 0.111 }).collect()
}
/// 손잡이 대의 아래 끝. 칸의 끝에서는 낮고, 하나 걸러 하나가 조금 길다.
pub fn stem_foot(f: &TrainSpec, z: f64, i: f64) -> f64 {
    f.floor + RAIL_HEIGHT - (if js::abs(z) > 7.75 { 0.261 } else { 0.165 }) - (if i % 2. == 1. { 0.054 } else { 0. })
}

pub fn hand_rails(m: &CoachMesh, f: &TrainSpec, plan: &Saloon, ceiling: f64, a: f64, b: f64) {
    let Some(hold) = hold(&f.code, plan.trim) else { return };
    let h = f.floor + RAIL_HEIGHT;
    let grip = plan.strap;
    let list = rails(f, a, b);
    for side in SIDES {
        let r = side * RAIL_X;
        for [start, end] in list.iter().copied() {
            m.rod(RAIL, STEEL, [r, h, start], [r, h, end], 0.017, 10., 0.017, false);
            for (z, q) in [(start, 1.), (end, -1.)] {
                match hold {
                    Hold::Arms => arm(m, side, h, ceiling, z, q),
                    Hold::Posts => {
                        m.rod(RAIL, STEEL, [r, h - 0.017, z], [r, ceiling, z], 0.017, 9., 0.017, false);
                        m.box_(RAIL, STEEL, [r, ceiling - 0.005, z], [0.08, 0.01, 0.08]);
                    }
                }
            }
            let middle = (start + end) / 2.;
            m.rod(RAIL, STEEL, [r, h, middle], [r, ceiling, middle], 0.012, 8., 0.012, false);
            m.box_(RAIL, STEEL, [r, ceiling - 0.005, middle], [0.07, 0.01, 0.07]);
        }
    }
    for side in SIDES {
        for Strap { z, low, .. } in broken_straps(f, a, b) {
            handle(m, f, side * RAIL_X, z, low, grip, grip);
        }
    }
    if hold == Hold::Posts {
        let bar = ceiling - 0.154;
        for z in list.iter().flatten().copied() {
            m.rod(RAIL, STEEL, [-RAIL_X, bar, z], [RAIL_X, bar, z], 0.016, 9., 0.016, false);
            for x in [-0.21, 0.21] {
                cross_handle(m, x, bar, z, grip);
            }
        }
    }
}

/// 굽은 팔과, 봉 끝을 감싸는 둥근 마개. `q`는 봉이 뻗는 방향.
fn arm(m: &CoachMesh, side: f64, h: f64, ceiling: f64, z: f64, q: f64) {
    let white = rgb(0xe3e4e2);
    let root = z + q * 0.03;
    m.box_(LINING, white, [side * 1.02, ceiling - 0.012, root], [0.13, 0.024, 0.12]);
    let path = [
        [1.02, ceiling],
        [1.018, h + 0.21],
        [0.995, h + 0.145],
        [0.945, h + 0.095],
        [0.88, h + 0.068],
        [0.82, h + 0.045],
        [0.77, h + 0.014],
        [RAIL_X, h],
    ];
    m.tube(LINING, white, &path.map(|[x, y]| [side * x, y, root]), 0.033, 9., false);
    let cap = [[-0.042, 0.004], [-0.035, 0.024], [-0.018, 0.038], [0., 0.042], [0.03, 0.036], [0.062, 0.019]];
    for [[u, thin], [v, thick]] in cap.iter().zip(&cap[1..]).map(|(a, b)| [*a, *b]) {
        let (from, to) = ([side * RAIL_X, h, root + q * u], [side * RAIL_X, h, root + q * v]);
        m.rod(LINING, white, from, to, thin, 10., thick, false);
    }
}

/// 가로대의 손잡이는 넓은 띠에 달리고 고리가 차 길이 방향을 본다.
fn cross_handle(m: &CoachMesh, x: f64, bar: f64, z: f64, grip: f64) {
    m.box_(STRAP, rgb(0xbfbdb0), [x, bar - 0.052, z], [0.03, 0.136, 0.014]);
    m.box_(LOOP, grip, [x, bar - 0.158, z], [0.036, 0.08, 0.026]);
    let loop_ = [[-0.013, -0.196], [0.013, -0.196], [0.058, -0.274], [0.052, -0.302], [-0.052, -0.302], [-0.058, -0.274]];
    m.tube(LOOP, grip, &loop_.map(|[u, v]| [x, bar + v, z + u]), 0.0105, 8., true);
}

/// 줄 두 가닥이 봉에 걸리고, 긴 플라스틱 대 아래에 세모 손잡이가 달린다.
pub fn handle(m: &CoachMesh, f: &TrainSpec, r: f64, z: f64, low: f64, grip: f64, stem: f64) {
    let h = f.floor + RAIL_HEIGHT;
    let shape = [
        [-0.014, 0.004],
        [0.014, 0.004],
        [0.055, -0.061],
        [0.062, -0.086],
        [0.057, -0.103],
        [0.041, -0.111],
        [-0.041, -0.111],
        [-0.057, -0.103],
        [-0.062, -0.086],
        [-0.055, -0.061],
    ];
    m.tube(LOOP, grip, &shape.map(|[u, v]| [r + 0.98 * u, low + v, z + 0.19 * u]), 0.0108, 8., true);
    let top = low + js::min(0.115, (h - low) * 0.55);
    m.rod(LOOP, stem, [r, low - 0.004, z], [r, top, z], 0.0165, 9., 0.0145, true);
    let cord = [[-0.004, top - 0.005], [-0.02, h - 0.012], [-0.017, h + 0.012], [0., h + 0.021], [0.017, h + 0.012], [0.02, h - 0.012], [0.004, top - 0.005]];
    m.tube(STRAP, rgb(0xbfc1bc), &cord.map(|[x, y]| [r + x, y, z]), 0.004, 5., false);
}

/// 가운데의 긴 살과 그 뒤의 통풍구.
pub fn ceiling_grille(m: &CoachMesh, t: f64, a: f64, b: f64) {
    let (mid, l) = ((a + b) / 2., b - a);
    m.box_(LINING, rgb(0xe1e1dc), [0., t - 0.026, mid], [0.68, 0.052, l]);
    m.box_(RAIL, rgb(0x8f9393), [0., t - 0.056, mid], [0.32, 0.01, l]);
    let bays = 12.;
    for n in js::range(0., bays) {
        let z = mix(a, b, (n + 0.5) / bays);
        m.box_(RUBBER, rgb(0x26292c), [0., t - 0.06, z], [0.29, 0.01, l / bays * 0.52]);
        // Cross ribs over the dark opening.
        for k in js::range(0., 5.) {
            m.box_(RAIL, rgb(0xacaeac), [0., t - 0.067, z + (k - 2.) * l / bays * 0.12], [0.3, 0.01, 0.008]);
        }
        if n % 3. == 1. {
            m.rod(LINING, rgb(0xededec), [0.246, t - 0.05, z], [0.246, t - 0.08, z], 0.062, 14., 0.055, true);
        }
    }
    for j in js::range_to(-6., 6.) {
        m.box_(RAIL, rgb(0xacaeac), [j * 0.024, t - 0.072, mid], [0.007, 0.018, l]);
    }
    for side in SIDES {
        m.box_(RAIL, rgb(0x777d7e), [side * 0.174, t - 0.054, mid], [0.009, 0.009, l]);
    }
}

/// 이어진 등판의 이음과, 문 위 양옆의 환기 살.
pub fn lamp_seams_and_vents(m: &CoachMesh, f: &TrainSpec, t: f64, a: f64, b: f64) {
    let panels = js::round((b - a) / 1.15);
    for side in SIDES {
        for k in js::range(1., panels) {
            m.box_(LINING, rgb(0x9b9ea0), [side * 0.565, t - 0.105, mix(a, b, k / panels)], [0.166, 0.004, 0.009]);
        }
        for z in f.doors.iter().copied().filter(|z| *z > a + 0.4 && *z < b - 0.4) {
            m.box_(RUBBER, rgb(0x2b2e31), [side * 0.83, t - 0.006, z], [0.23, 0.012, 0.46]);
            for k in js::range(0., 12.) {
                m.box_(LINING, WHITE, [side * 0.83, t - 0.013, z + (k - 5.5) * 0.038], [0.23, 0.008, 0.012]);
            }
            for x in [0.755, 0.905] {
                m.box_(LINING, WHITE, [side * x, t - 0.014, z], [0.01, 0.009, 0.46]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    #[test]
    fn rails_stop_at_every_door() {
        for code in ["K3", "K4", "K6", "K7", "K8", "K9", "Kg", "Kh"] {
            let f = get_train_spec(code, None);
            let list = rails(&f, -f.length / 2. + 2.3, f.length / 2. - 0.4);
            assert!(list.len() >= f.doors.len(), "{code}: {list:?}");
            for [a, b] in &list {
                for d in &f.doors {
                    assert!(*b < d - f.door_width / 2. || *a > d + f.door_width / 2., "{code}: {a}..{b} crosses the door at {d}");
                }
            }
        }
    }
}
