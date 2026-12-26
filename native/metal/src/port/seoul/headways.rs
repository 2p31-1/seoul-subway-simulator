//! 시각표를 싣지 않은 노선의 배차 간격. 열차는 이 간격으로 맞은편 끝 역을 떠난다.
//!
//! | 노선 | 값 | 자료 |
//! |---|---|---|
//! | 김포골드라인 | 김포공항역의 시간대별 편수 | 운영사의 역별 시각표(gimpogoldline.com/?page_id=484). 합이 김포시가 적은 평일 518회, 휴일 348회의 절반과 같다 |
//! | 신림선 | 샛강역의 시간대별 편수 | 운영사의 역별 시각표(sillimlrt.com) |
//! | 용인 에버라인 | 시간대별 간격 | 운영사의 운행시간 안내(ever-line.co.kr) |
//! | 의정부경전철 | 평일 첨두 4분, 그 밖 5.5분 | 2026-01-02 조정 기사(v.daum.net/v/20251204144414339). 이른 아침과 늦은 밤, 휴일은 추정 |
//! | 우이신설선 | 첨두 3분, 그 밖 4~12분, 휴일 낮 4분 | 서울시 안내(mediahub.seoul.go.kr/archives/1108478, love.seoul.go.kr/articles/4922). 시간대로 나눈 것은 추정 |
//! | 인천공항 자기부상 | 10시~17시에 35분, 월요일은 쉼 | 2025-10 기사(khan.co.kr/article/202510191006001) |

/// 시간대마다 떠나는 편수. 5시부터 24시까지.
type Hours = [f64; 20];
#[rustfmt::skip]
const GIMPO: [Hours; 2] = [
    [4., 12., 23., 24., 14., 10., 10., 10., 10., 10., 10., 10., 18., 23., 22., 19., 10., 9., 8., 3.],
    [3., 9., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 8., 4., 0.],
];
#[rustfmt::skip]
const SILLIM: [Hours; 2] = [
    [3., 7., 12., 15., 12., 7., 8., 7., 8., 7., 9., 8., 14., 15., 14., 9., 9., 7., 6., 5.],
    [3., 6., 8., 9., 8., 9., 8., 8., 8., 9., 8., 8., 9., 8., 9., 8., 9., 8., 5., 0.],
];
// 60분을 간격으로 나눈 것. 운행하지 않는 반 시간은 뺀다.
#[rustfmt::skip]
const YONGIN: [Hours; 2] = [
    [3., 6., 20., 20., 10., 10., 10., 10., 10., 10., 10., 10., 15., 15., 15., 10., 10., 6., 4., 0.],
    [3., 6., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 6., 6., 4., 0.],
];
#[rustfmt::skip]
const UIJEONGBU: [Hours; 2] = [
    [6., 13., 15., 15., 13., 11., 11., 11., 11., 11., 11., 11., 13., 15., 15., 11., 11., 8., 6., 2.],
    [6., 8., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 8., 6., 2.],
];
#[rustfmt::skip]
const UI: [Hours; 2] = [
    [4., 10., 20., 20., 12., 10., 10., 10., 10., 10., 10., 12., 15., 20., 20., 12., 10., 8., 6., 4.],
    [4., 6., 8., 10., 12., 15., 15., 15., 15., 15., 15., 12., 10., 10., 10., 10., 8., 8., 5., 0.],
];

/// 운행 구역의 요일. 0은 평일, 1은 휴일. `now`는 그 운행일의 자정부터 센 초다.
/// 그 시각에 열차가 다니지 않으면 `None`.
pub fn headway(key: &str, day: usize, monday: bool, now: f64) -> Option<f64> {
    let table = match key {
        "Km" => &GIMPO,
        "Kn" => &SILLIM,
        "Kk" => &YONGIN,
        "Kj" | "KjD" => &UIJEONGBU,
        "Kl" => &UI,
        "Kp" => return (!monday && (36000. ..61200.).contains(&now)).then_some(2100.),
        // 자료를 모으지 않은 노선.
        _ => return Some(360.),
    };
    let hour = (now / 3600.).floor() - 5.;
    let trains = if hour < 0. { 0. } else { *table[day].get(hour as usize)? };
    (trains > 0.).then(|| 3600. / trains)
}
/// 끝 역을 떠나는 시각들. `from`부터 `to`까지, 운행일의 자정부터 센 초다.
pub fn departures(key: &str, day: usize, monday: bool, from: f64, to: f64) -> Vec<f64> {
    // 하루의 첫 열차부터 이어 세어, 언제 타든 같은 열차가 다닌다.
    let first = match key {
        "Kp" => 36000.,
        "Kk" => 19800.,
        _ => 18000. + headway(key, day, monday, 18000.).unwrap_or(1800.) / 2.,
    };
    let mut out = vec![];
    let mut t = first;
    while t <= to {
        let Some(gap) = headway(key, day, monday, t) else {
            t += 600.;
            if t > 90000. {
                break;
            }
            continue;
        };
        if t >= from {
            out.push(t);
        }
        t += gap;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn as_many_trains_leave_as_the_operators_publish() {
        let count = |key, day, monday| departures(key, day, monday, 0., 90000.).len() as f64;
        for (key, day, published) in [("Km", 0, 259.), ("Km", 1, 174.), ("Kn", 0, 182.), ("Kn", 1, 148.)] {
            assert!(
                (count(key, day, false) - published).abs() <= 6.,
                "{key} {day}: {}",
                count(key, day, false)
            );
        }
        // 두 방향을 합쳐 하루 24회.
        assert_eq!(count("Kp", 0, false), 12.);
        assert_eq!(count("Kp", 0, true), 0.);
        for key in ["Km", "Kn", "Kk", "Kj", "KjD", "Kl", "Kp"] {
            assert!(departures(key, 0, false, 0., 90000.).windows(2).all(|w| w[1] > w[0]), "{key}");
            assert_eq!(headway(key, 0, false, 3. * 3600.), None, "{key}");
        }
    }
}
