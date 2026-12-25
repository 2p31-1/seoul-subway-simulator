//! 길가 표지의 크기. 단위 m.
//! - 도로명판: 주소정보시설규칙(도로명주소안내시설규칙) 별표 1의 "앞쪽 방향용". 폭은 글자 수에 따라 세 가지다.
//!   https://law.go.kr/flDownload.do?flSeq=30732525
//! - 도로명표지: 도로표지규칙 별표 4의 440-2(3방향 현수식 450×140 cm).
//!   https://www.law.go.kr/flDownload.do?flSeq=44290465

/// 표지판 하나: 폭, 높이, 밑단까지의 높이.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Board {
    pub width: f64,
    pub height: f64,
    pub foot: f64,
}
impl Board {
    pub fn middle(&self) -> f64 {
        self.foot + self.height / 2.
    }
}
/// 차도 위에 매다는 도로명표지. 밑단 높이는 큰 차의 지붕 4 m에 여유를 둔 어림이다.
pub const OVERHEAD: Board = Board { width: 4.5, height: 1.4, foot: 5. };
/// 최고속도 제한 표지의 지름과 밑단의 높이.
pub const SPEED: Board = Board { width: 0.6, height: 0.6, foot: 2.1 };

/// 이 도로의 이름을 적은 판. 좁은 길에는 보행자용을, 넓은 길에는 차량용을 단다.
/// 밑단의 높이는 차량용 4.5~5 m, 보행자용 2.5~3 m로 정해져 있다.
pub fn name_plate(name: &str, latin: &str, road: f64) -> Board {
    // 숫자가 든 "~길"도 "길"의 규격을 쓴다.
    let step = |n: usize, limits: [usize; 2]| limits.iter().filter(|l| n > **l).count();
    let lane = name.ends_with('길');
    let (letters, roman) = match (road < 12., lane) {
        (true, _) => ([4, 6], [14, 19]),
        (_, true) => ([3, 5], [13, 18]),
        _ => ([4, 6], [14, 18]),
    };
    let n = step(name.chars().count(), letters).max(step(latin.chars().count(), roman));
    let (widths, height, foot) = match (road < 12., lane) {
        (true, _) => ([0.655, 0.855, 1.005], 0.26, 2.5),
        (_, true) => ([0.84, 1.14, 1.39], 0.35, 4.5),
        _ => ([1.17, 1.57, 1.92], 0.45, 4.5),
    };
    Board { width: widths[n], height, foot }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plates_follow_the_rule() {
        let size = |name, latin, road| {
            let b = name_plate(name, latin, road);
            [b.width, b.height]
        };
        assert_eq!(size("충무로", "Chungmu-ro", 20.), [1.17, 0.45]);
        assert_eq!(size("강변북로", "Gangbyeonbuk-ro", 20.), [1.57, 0.45]);
        assert_eq!(size("토정길", "Tojeong-gil", 14.), [0.84, 0.35]);
        assert_eq!(size("방배길", "Bangbae-gil", 7.), [0.655, 0.26]);
        for (road, low, high) in [(7., 2.5, 3.), (20., 4.5, 5.)] {
            let b = name_plate("독서당로11길", "Dokseodang-ro 11-gil", road);
            assert!((low..=high).contains(&b.foot) && b.width < 2.);
        }
    }
}
