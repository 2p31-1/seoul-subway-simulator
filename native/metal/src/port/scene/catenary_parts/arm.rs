//! 가동 브래킷과 드로퍼. 접촉선과 조가선 위치는 해당 지점의 선형을 그대로 쓴다.
use super::*;

const FOOT: f64 = -0.17;
const PIN: f64 = 0.08;
const EAR: f64 = 0.059;
const BRONZE: u32 = 0x99704d;

#[derive(Clone, Copy)]
pub enum Bow {
    Silver,
    /// 여주와 부발의 흰 활과 붉은 끝. 도장 길이는 추정.
    WhiteRed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bracket {
    Standard,
    Seated,
    HighSpeed,
}

// 단면 좌표의 원점은 전차선 아랫면. 옆으로는 기둥 쪽이 +여서 반대편 팔에도 같은 계산을 쓴다.
struct Arm {
    side: f64,
    reach: f64,
    upper: f64,
    mount: f64,
    join: f64,
    tip: f64,
    level: f64,
    from: f64,
    heel: f64,
    end: f64,
    fast: bool,
}

impl Arm {
    fn plan([x, y, top]: [f64; 3], root: f64, ceiling: f64, pulled: f64, glaze: Glaze, kind: Bracket) -> Option<Self> {
        if ![x, y, top, root, ceiling, pulled].iter().all(|v| v.is_finite())
            || ![-1., 0., 1.].contains(&pulled)
            || matches!(glaze, Glaze::Polymer)
            || (glaze == Glaze::Fast && kind != Bracket::HighSpeed)
        {
            return None;
        }
        let side = (root - x).signum();
        let reach = (root - x).abs();
        let gap = top - y;
        let fast = kind == Bracket::HighSpeed;
        // 용답에서는 조가선이 위 관에 얹힌다. 다른 곳에서는 아래에 매단 것으로 추정했다.
        let upper = if kind == Bracket::Seated { gap - 0.08 } else { gap + 0.06 };
        let upper = upper.min(ceiling - y - glaze.radius() - 0.005);
        if !(1.10..=5.).contains(&reach) || !(0.18 - 1e-6..=2.1).contains(&gap) || ceiling < top + 0.03 || upper < 0.19 {
            return None;
        }
        if fast && (glaze.dc() || upper < 0.80) {
            return None;
        }
        // 보산에서 한 하수강의 왼팔은 기둥 쪽으로 당기고 오른팔은 길게 뻗어 되당긴다.
        let inside = pulled == 0. || pulled == side;
        // 고속용에서는 조가점에서 두 관이 끝난다. 기둥 쪽 기울기는 도면 비율로 추정했다.
        let (join, tip, mount) = if fast {
            let lift = reach * if inside { 0.06 } else { 0.015 };
            (0., 0., (upper + lift).min(ceiling - y - glaze.radius() - 0.005))
        } else {
            (-0.12, -0.50, upper)
        };
        // 수원·신도림의 당김관은 전차선보다 약 40 cm 높다. 상판 밑은 경사관에 맞춰 낮춘다.
        let diagonal = (reach - join).hypot(upper - FOOT);
        let after_glaze = (PIN + glaze.length(true) + 0.05) / diagonal;
        let level = if fast {
            0.60
        } else {
            let nominal = (0.40 * gap + 0.02).clamp(0.107, 0.40);
            nominal.max(FOOT + after_glaze * (upper - FOOT)).min(upper - 0.083)
        };
        let along = (level - FOOT) / (upper - FOOT);
        let from = reach + along * (join - reach);
        // 경사관의 장간애자 위에 당김관을 걸지 않는다.
        if along < after_glaze - 1e-6 || from < 0.15 {
            return None;
        }
        // 공칭 900/1200 mm 활을 정면으로 투영한 너비. 고속용 I형이 들어가지 않으면
        // 장치를 줄이거나 당김 방향을 뒤집지 말고 기존 받침을 남긴다.
        let width = if fast { 1.16 } else { 0.86 };
        if fast && inside && from < width + 0.055 {
            return None;
        }
        let heel = if inside { (from - 0.015).min(width) } else { -width };
        let end = match (fast, inside) {
            (true, true) => 0.,
            (true, false) => heel - 0.12,
            (false, true) => -0.34,
            (false, false) => heel - 0.22,
        };
        Some(Self { side, reach, upper, mount, join, tip, level, from, heel, end, fast })
    }

    /// 애자 양쪽에 끊어 놓은 관. 팔 길이나 기울기가 달라도 갓 사이를 관이 관통하지 않는다.
    fn breaks(&self, steep: bool, length: f64) -> [[f64; 2]; 4] {
        let (start, end) = if steep { (FOOT, self.join) } else { (self.mount, self.tip) };
        let (dx, dy) = (end - self.reach, self.upper - start);
        let span = dx.hypot(dy);
        let at = |t: f64| [self.reach + t * dx / span, start + t * dy / span];
        [[self.reach, start], at(PIN), at(PIN + length), [end, self.upper]]
    }

    fn brace(&self, hinge: f64) -> [[f64; 2]; 2] {
        if self.fast {
            // I형은 세로 버팀, O형은 경사관에서 아래 관 바깥쪽으로 비스듬한 버팀.
            let offset = if self.heel > 0. { 0.20 } else { 0.23 };
            let y = self.upper - offset * (self.upper - FOOT) / self.reach;
            return [[offset, y], [if self.heel > 0. { offset } else { self.heel + 0.24 }, self.level]];
        }
        let middle = (self.from + self.end) * 0.5;
        let lug = if self.heel > 0. { middle.min(hinge - 0.11) } else { middle };
        [[0.40 * self.reach - 0.30, self.upper], [lug, self.level]]
    }

    fn bow(&self, t: f64) -> [f64; 2] {
        let slope = if self.fast { 0.13 } else { 0.194 };
        // 낮은 상판 밑에서도 아래 관의 물림쇠(반높이 32 mm)와 활(반경 12 mm)이 맞닿지 않게 한다.
        let h = (EAR + self.heel.abs() * slope).min(self.level - 0.048);
        let crown = (0.10 * self.heel.abs()).min(self.level - h - 0.046);
        [self.heel * (1. - t), h + (EAR - h) * t + 4. * crown * t * (1. - t)]
    }
}

/// 평행 구간에서 두 번째 팔을 받칠 가로대의 높이. 기둥 면의 아래, 위 물림쇠 순서다.
pub fn mounting_heights(p: &Overhead, root: f64, ceiling: f64, pulled: f64, glaze: Glaze, kind: Bracket) -> Option<[f64; 2]> {
    let a = Arm::plan([p.x, p.y, p.top], root, ceiling, pulled, glaze, kind)?;
    Some([p.y + FOOT, p.y + a.mount])
}

/// 전주 면부터 전차선까지 1.2~2.9 m 기준. 당김 방향은 선로 좌표의 -1, 1 또는 기둥 쪽인 0.
/// 높이나 옆 간격이 부족하면 아무것도 그리지 않고 false를 돌려준다.
pub fn cantilever(s: &Site<'_>, p: &Overhead, root: f64, ceiling: f64, pulled: f64, glaze: Glaze) -> bool {
    cantilever_with_bow(s, p, root, ceiling, pulled, glaze, Bow::Silver)
}

pub fn cantilever_with_bow(s: &Site<'_>, p: &Overhead, root: f64, ceiling: f64, pulled: f64, glaze: Glaze, bow: Bow) -> bool {
    let Some(a) = Arm::plan([p.x, p.y, p.top], root, ceiling, pulled, glaze, Bracket::Standard) else { return false };
    draw(s, p, &a, glaze, bow)
}

/// 조가선이 위 관에 얹힌 지지점. 애자의 빛깔과 별개로 고른다.
pub fn seated(s: &Site<'_>, p: &Overhead, root: f64, ceiling: f64, pulled: f64, glaze: Glaze) -> bool {
    let Some(a) = Arm::plan([p.x, p.y, p.top], root, ceiling, pulled, glaze, Bracket::Seated) else { return false };
    draw(s, p, &a, glaze, Bow::Silver)
}

/// 고속용 I/O형. 선형 쪽에서 종류를 확인한 경우에만 호출한다.
/// 관과 버팀의 형태, 활 길이는 시설 연구보고서 OTKCRK230858 그림 2.9·2.10을 참고했다.
pub fn high_speed(s: &Site<'_>, p: &Overhead, root: f64, ceiling: f64, pulled: f64, glaze: Glaze) -> bool {
    let Some(a) = Arm::plan([p.x, p.y, p.top], root, ceiling, pulled, glaze, Bracket::HighSpeed) else { return false };
    draw(s, p, &a, glaze, Bow::Silver)
}

fn draw(s: &Site<'_>, p: &Overhead, a: &Arm, glaze: Glaze, bow: Bow) -> bool {
    if !s.d.is_finite() {
        return false;
    }
    let at = |x: f64, y: f64| [p.x + a.side * x, p.y + y];
    // 고속용 관 지름은 경부 시험선 자료(OTMCRK500700 표 5.4.19~20)를 참고한 추정이다.
    let (flat, slope, lower, stem) = if a.fast { (0.014, 0.0245, 0.019, 0.0245) } else { (0.024, 0.030, 0.017, 0.017) };
    for (steep, radius) in [(false, flat), (true, slope)] {
        let [foot, start, end, tip] = a.breaks(steep, glaze.length(steep)).map(|[x, y]| at(x, y));
        // 전주나 하수강 쪽으로 85 mm 물린다. 선로 방향으로 늘인 이중 팔의 가로대는 별도다.
        s.block([foot[0] + a.side * 0.025, foot[1]], [0.120, 0.090, 0.100], SHADE);
        s.tube(foot, start, radius, SHADE);
        s.insulator(start, end, glaze);
        s.tube(end, tip, radius, ZINC);
    }

    // 조가선 받침 목과 전선 물림쇠. 양쪽 중심을 잇는 목만 높이 차만큼 바뀐다.
    let top = p.y + a.upper;
    s.block([p.x, (top + p.top) / 2.], [0.055, (top - p.top).abs() + 0.035, 0.072], SHADE);
    if s.near() {
        s.block([p.x, p.top], [0.085, 0.047, 0.146], STEEL);
        s.block(at(a.join, a.upper), [0.088, 0.081, 0.082], SHADE);
        s.block(at(a.from, a.level), [0.085, 0.066, 0.079], SHADE);
    }

    s.tube(at(a.from, a.level), at(a.end, a.level), lower, ZINC);
    let hinge = if a.fast { a.heel } else { a.heel - 0.128 * a.heel.signum() };
    let brace = a.brace(hinge).map(|[x, y]| at(x, y));
    if s.near() {
        // 버팀관과 경사관은 정면에서 교차한다. 물림쇠의 옆면까지 비켜 세워 두 관을 분리한다.
        for q in brace {
            s.block(q, [0.065, 0.064, 0.137], SHADE);
        }
        let [u, v] = brace.map(|[x, y]| [s.d + a.side * 0.054, x, y]);
        s.rod(u, v, lower, ZINC);
    } else {
        s.tube(brace[0], brace[1], lower, ZINC);
    }
    if !a.fast && a.heel < 0. {
        // 신도림과 보산에 보이는, 내민 아래 관을 드는 가는 줄.
        s.tube(at(a.tip, a.upper), at(a.end, a.level), 0.006, SHADE);
    }

    let point = |t: f64| {
        let [x, y] = a.bow(t);
        at(x, y)
    };
    let (metal, paint) = match bow {
        Bow::Silver => (0xcbd0c7, SHADE),
        Bow::WhiteRed => (0xe5e4db, 0xaa4436),
    };
    s.tube(at(hinge, a.level), point(0.), stem, metal);
    if s.near() {
        s.block(at(hinge, a.level), [0.062, 0.057, 0.072], SHADE);
        let mut last = point(0.);
        for t in [0.08, 0.29, 0.5, 0.72, 0.92, 1.] {
            let next = point(t);
            s.tube(last, next, 0.012, if (0.1..=0.9).contains(&t) { metal } else { paint });
            last = next;
        }
    } else {
        s.tube(point(0.), point(0.4), 0.012, metal);
        s.tube(point(0.4), point(1.), 0.012, metal);
    }
    s.block(at(0., 0.036), [0.041, 0.058, 0.104], BRONZE);
    true
}

/// 접촉선 중심은 기존 선형의 y + 13 mm. 드로퍼를 거는 간격과 경간 이음 중복 제거는 선형 쪽에서 맡는다.
pub fn dropper(s: &Site<'_>, x: f64, y: f64, top: f64) -> bool {
    if ![s.d, x, y, top].iter().all(|v| v.is_finite()) || !(0.085..=2.1).contains(&(top - y)) {
        return false;
    }
    if !s.near() {
        s.tube([x, y + 0.013], [x, top], 0.005, SHADE);
        return true;
    }
    s.block([x, top - 0.01], [0.036, 0.039, 0.076], STEEL);
    s.block([x, y + 0.025], [0.033, 0.036, 0.071], BRONZE);
    // 계양·김유정의 하단 고리. 선로를 따라 길게 놓여 옆에서 구멍이 보인다. 반경은 어림.
    let bottom = if top - y >= 0.18 - 1e-6 {
        let eye = |d: f64, h: f64| [s.d + d, x, y + h];
        for side in [-1., 1.] {
            let side = side * 0.022;
            s.rod(eye(0., 0.037), eye(side, 0.052), 0.005, SHADE);
            s.rod(eye(side, 0.052), eye(side, 0.079), 0.005, SHADE);
            s.rod(eye(side, 0.079), eye(0., 0.112), 0.005, SHADE);
        }
        y + 0.112
    } else {
        y + 0.037
    };
    s.tube([x, bottom], [x, top - 0.022], 0.005, SHADE);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    fn distance([x, y]: [f64; 2], [u, v]: [f64; 2]) -> f64 {
        (u - x).hypot(v - y)
    }

    #[test]
    fn moving_the_mast_does_not_compress_the_rods_or_disconnect_the_pull_off() {
        for glaze in [Glaze::Ac, Glaze::Airport, Glaze::Dc, Glaze::Light, Glaze::Brown, Glaze::Ivory] {
            for reach in [1.2, 1.7, 2.9] {
                for (y, gap) in [(5., 0.2), (5.2, 0.71), (5.2, 0.96), (5.08, 1.4)] {
                    for side in [-1., 1.] {
                        for pull in [-1., 0., 1.] {
                            let top = y + gap;
                            let a = Arm::plan([0., y, top], side * reach, top + 0.1, pull, glaze, Bracket::Standard).unwrap();
                            assert_eq!(a.heel > 0., pull == side || pull == 0.);
                            assert!(y + a.mount + glaze.radius() <= top + 0.1);
                            for steep in [false, true] {
                                let length = glaze.length(steep);
                                let [root, first, last, end] = a.breaks(steep, length);
                                assert!((distance(first, last) - length).abs() < 1e-10);
                                assert!((distance(root, first) - PIN).abs() < 1e-10);
                                if steep {
                                    let joint = [a.from, a.level];
                                    let span = distance(root, joint) + distance(joint, end);
                                    assert!((span - distance(root, end)).abs() < 1e-10);
                                    assert!(distance(root, joint) >= PIN + length + 0.049);
                                }
                            }
                            assert!(distance(a.bow(1.), [0., EAR]) < 1e-10);
                            for t in 0..=20 {
                                let [_, h] = a.bow(f64::from(t) / 20.);
                                assert!(h > 0.05 && h < a.level - 0.045);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn saddle_orientation_is_independent_of_glaze_color() {
        for glaze in [Glaze::Ivory, Glaze::Dc] {
            let make = |kind| Arm::plan([1.5, 5.2, 6.16], 3.5, 7., 0., glaze, kind).unwrap();
            assert!((make(Bracket::Seated).upper - 0.88).abs() < 1e-10);
            assert!((make(Bracket::Standard).upper - 1.02).abs() < 1e-10);
        }
    }

    #[test]
    fn high_speed_ends_at_the_saddle_and_uses_distinct_stays() {
        for side in [-1., 1.] {
            for pull in [-side, side] {
                let a = Arm::plan([0., 5.08, 6.48], 2.9 * side, 7., pull, Glaze::Ac, Bracket::HighSpeed).unwrap();
                assert_eq!((a.tip, a.join, a.level), (0., 0., 0.6));
                let [u, v] = a.brace(a.heel);
                assert_eq!(u[0] == v[0], side == pull);
                assert!(v[0] >= a.end && v[0] <= a.from);
                let length: f64 = (0..50)
                    .map(|i| {
                        let t = f64::from(i) / 50.;
                        distance(a.bow(t), a.bow(t + 0.02))
                    })
                    .sum();
                assert!((length - 1.20).abs() < 0.01);
            }
        }
    }

    #[test]
    fn short_high_speed_insulators_are_opt_in_and_keep_both_pins() {
        let p = [-0.21, 5.10, 6.50];
        assert!(Arm::plan(p, 2.49, 7.2, 0., Glaze::Fast, Bracket::Standard).is_none());
        let a = Arm::plan(p, 2.49, 7.2, 0., Glaze::Fast, Bracket::HighSpeed).unwrap();
        for steep in [false, true] {
            let [_, start, end, _] = a.breaks(steep, Glaze::Fast.length(steep));
            assert!((distance(start, end) - 0.625).abs() < 1e-10);
        }
    }

    #[test]
    fn insufficient_room_does_not_emit_a_partial_assembly() {
        let b = batch();
        let s = Site { b: &b, d: 320., lod: Lod::Near };
        let mut p = overhead(&b.course, s.d, 0.);
        p.x = 0.;
        p.y = 5.08;
        p.top = 6.48;
        assert!(!high_speed(&s, &p, 1.2, 7.2, 0., Glaze::Ac));
        assert!(!cantilever(&s, &p, 2., 6.48, 1., Glaze::Ac));
        assert!(!cantilever(&s, &p, 2., 7., f64::NAN, Glaze::Dc));
        assert!(!cantilever(&s, &p, 2., 7., 0., Glaze::Polymer));
        assert!(!dropper(&s, 0., p.y, p.y + 0.05));
        assert!(!b.uses(Mat::BASE));
        assert!(dropper(&s, p.x, p.y, p.top));
        assert!(b.uses(Mat::BASE));
    }
}
