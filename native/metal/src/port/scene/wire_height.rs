//! 레일 윗면에서 전차선 아랫면까지의 높이. 전선, 받침, 강체, 구내의 전선이 모두 여기서 읽는다.
//!
//! 철도전철전력설비시설지침 제123조의 고속선 기준 5.08 m를 적용한다. 수서고속선의 실제 높이와
//! 두 연결부의 경사 위치는 확인하지 못했다. 일반선은 기존 차량과 구조물에 맞춘 모형의 높이를 유지한다.
use super::gwangmyeong_yard::WIRE;
use super::intercity::{SUSEO_JOIN, gwangmyeong};
use crate::course::Course;
use crate::lines::{mix, smoothstep};
use crate::train::collector::{shoe_offset, variable};

/// 경부선 분기와 광명 구내의 첫 분기 사이, 수서 전용 굴과 공용 구간 사이에 둔 모형 경사.
/// 받침을 만드는 도중에도 부르므로 선로 좌표만 쓴다. 거리는 남쪽으로 갈수록 늘어난다.
fn approach(c: &Course) -> Option<(f64, [f64; 2], f64)> {
    match c.line.code.as_str() {
        "K1G" => Some((gwangmyeong(c)?, [-2400., -1600.], c.line.train.wire)),
        "KoS" => {
            let suseo = c.stations.iter().find(|s| s.stop.name == "수서")?.d;
            // 합류 100 m 전에는 고속선 높이에 닿는다. 전용 굴의 4.75 m는 규정 하한으로 추정했다.
            Some((suseo, [SUSEO_JOIN - 700., SUSEO_JOIN - 100.], 4.75))
        }
        _ => None,
    }
}

/// 거리 `d`에서의 높이. 전차선이 없는 노선은 0이다. 선로의 두 끝 밖에서도 값을 준다.
pub fn wire_height(c: &Course, d: f64) -> f64 {
    let Some((origin, [a, z], low)) = approach(c) else { return c.line.train.wire };
    mix(low, WIRE, smoothstep(a, z, (d - origin) * c.dir))
}
/// 옆으로 `x`에 있는 선로의 전선 높이. `x`는 `gap_at`, `siding_at`과 같은 옆 거리이고 `layout_sign`을 곱하기 전이다.
/// 같은 단면의 대피선도 본선과 같은 높이로 두어 분기에서 단차가 생기지 않는다.
pub fn wire_beside(c: &Course, d: f64, _x: f64) -> f64 {
    wire_height(c, d)
}

/// 전동차 한 량의 중심을 기준으로 앞쪽 습판 두 장 사이의 전선 높이. 맞은편 차는 반대로 옮긴다.
pub fn at_shoe(c: &Course, center: f64, forward: bool) -> f64 {
    if !variable(&c.line.code) {
        return c.line.train.wire;
    }
    let offset = shoe_offset(c.length_of_car);
    wire_height(c, if forward { c.shift(center, offset) } else { c.shift_beside(center, -offset) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::gwangmyeong_yard;
    use crate::seoul::network::Database;

    #[test]
    fn both_approaches_rise_in_the_tunnel_and_stay_level_across_the_join() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for code in ["K1G", "KoS"] {
            for c in db.trunk(code) {
                let (origin, [a, z], low) = approach(&c).unwrap();
                let at = |t: f64| origin + t * c.dir;
                let h = |t: f64| wire_height(&c, at(t));
                assert_eq!(h(a - 1.), low);
                assert_eq!(h(z + 1.), WIRE);
                assert!((h((a + z) / 2.) - (low + WIRE) / 2.).abs() < 1e-8);
                for i in -1..=((z - a) as i32 + 1) {
                    let t = a + f64::from(i);
                    assert!(c.tunnel(at(t)), "{code} {} at {t}", c.dir);
                    assert!((-1e-10..=0.001).contains(&(h(t + 1.) - h(t))), "{code} {t}");
                    assert_eq!(wire_beside(&c, at(t), 5.), h(t));
                }
                let m = at((a + z) / 2.);
                assert!((at_shoe(&c, m, true) - h((a + z) / 2.)) * c.dir > 0.);
                assert!((at_shoe(&c, m, false) - h((a + z) / 2.)) * c.dir < 0.);
                if code == "K1G" {
                    let ends = gwangmyeong_yard::yard(&c).unwrap();
                    for d in ends {
                        assert_eq!(wire_height(&c, d), WIRE);
                    }
                    assert_eq!(h(0.), WIRE);
                } else {
                    assert_eq!(h(0.), 4.75);
                    assert_eq!(h(SUSEO_JOIN), WIRE);
                    for s in c.stations.iter().filter(|s| (s.d - origin) * c.dir > SUSEO_JOIN) {
                        assert_eq!(wire_height(&c, s.d), WIRE);
                    }
                }
            }
        }
        for code in ["K1", "Ko"] {
            for c in db.trunk(code) {
                for s in &c.stations {
                    assert_eq!(wire_height(&c, s.d), c.line.train.wire);
                }
            }
        }
    }
}
