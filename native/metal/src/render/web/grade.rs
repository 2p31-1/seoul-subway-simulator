//! 그리는 비용을 줄이는 단계. 앱이 느려질 때 차례로 내려간다. 0단계는 모든 효과를 다 그린다.
//!
//! 새 효과는 [`Grade`]의 값을 읽어 줄이거나 끈다. 셰이더의 변형을 바꾸면 단계가 바뀔 때 새 셰이더를
//! 기다려야 하므로 유니폼이나 패스의 수로 줄인다.

/// 효과마다 얼마나 줄이는지. 0은 줄이지 않는다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grade {
    /// 1이면 강 반사와 객실 화면을 덜 자주 찍는다.
    pub reflections: u8,
    /// 1이면 그림자 지도의 가로세로를 반으로 줄인다.
    pub shadows: u8,
    /// 1과 2는 화면에서 아주 작은 물체를 뺀다.
    pub far: u8,
    /// 1이면 틈의 그늘을 그리지 않는다. 설정에서 끈 때다.
    pub shade: u8,
    /// 1이면 해의 그림자가 거리에 따라 흐려지지 않는다. 화질 보통이거나 설정에서 끈 때다.
    pub soft: u8,
}

impl Grade {
    /// 설정이 끈 효과도 뺀다. 차례는 틈의 그늘, 흐려지는 그림자다.
    pub fn only(self, [shade, soft]: [bool; 2]) -> Self {
        Self { shade: self.shade.max((!shade).into()), soft: self.soft.max((!soft).into()), ..self }
    }
    /// 반지름이 이 화소 수에 못 미치는 물체는 그리지 않는다.
    pub fn least(self) -> f64 {
        [0., 0.75, 1.5][usize::from(self.far.min(2))]
    }
    /// 그림자 지도의 한 변.
    pub fn shadow(self, size: u32) -> u32 {
        size >> self.shadows.min(1)
    }
}

/// 단계 하나. `scale`은 그리는 화소의 가로세로 배율이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub scale: f64,
    pub grade: Grade,
}

const fn step(scale: f64, reflections: u8, shadows: u8, far: u8) -> Step {
    Step { scale, grade: Grade { reflections, shadows, far, shade: 0, soft: 0 } }
}

/// 해상도, 반사, 그림자, 먼 물체의 순서로 내려간다. 효과를 줄이는 것만으로는 장면에 따라 빨라지지 않으므로
/// 단계마다 해상도도 함께 낮춘다. 한 번에 가로세로 6%까지만 바뀐다.
pub const LADDER: [Step; 8] = [
    step(1., 0, 0, 0),
    step(0.94, 0, 0, 0),
    step(0.88, 0, 0, 0),
    step(0.82, 0, 0, 0),
    step(0.77, 1, 0, 0),
    step(0.72, 1, 1, 0),
    step(0.67, 1, 1, 1),
    step(0.62, 1, 1, 2),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_costs_less_than_the_one_before() {
        assert_eq!(LADDER[0], Step { scale: 1., grade: Grade::default() });
        for pair in LADDER.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let parts = |s: Step| [s.grade.reflections, s.grade.shadows, s.grade.far];
            assert!(b.scale < a.scale && a.scale - b.scale < 0.061);
            assert!(parts(a).iter().zip(parts(b)).all(|(a, b)| *a <= b));
        }
        assert_eq!(LADDER.last().unwrap().grade.shadow(2048), 1024);
        assert_eq!(Grade::default().least(), 0.);
        assert_eq!(Grade::default().only([true; 2]), Grade::default());
        let off = LADDER[5].grade.only([true, false]);
        assert_eq!((off.shadows, off.shade, off.soft), (1, 0, 1));
    }
}
