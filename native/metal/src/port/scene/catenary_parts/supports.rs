//! 빔에서 내린 하수강과 급전선 받침. 형태는 설치하는 곳에서 고르고, 급전선 좌표는 전선을 그린 값 그대로 쓴다.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Post {
    Straight, // 수원, 회기, 보산
    Forked,   // 영등포, 신도림
    Braced,   // 양수, 팔당
    Slotted,  // 용답
    Lattice,  // 도원, 부개
}

// 빔 아래에서 두 갈래로 벌어지는 구간. 낮은 천장에서는 팔이 붙는 곧은 부분을 먼저 확보한다.
fn fork_depth(height: f64) -> f64 {
    let depth = (height - 1.30).min(0.55);
    if depth > 0.20 { depth } else { 0. }
}

/// 하수강의 위는 빔 아랫면 `level`, 아래 끝은 `foot`. 폭과 살 간격은 사진에서 어림한 값이다.
pub fn drop_post(s: &Site<'_>, x: f64, level: f64, foot: f64, kind: Post) -> bool {
    let h = level - foot;
    if !s.d.is_finite() || !x.is_finite() || !h.is_finite() || h < 0.20 {
        return false;
    }
    let fork = matches!(kind, Post::Forked | Post::Lattice);
    let neck = level - if fork { fork_depth(h) } else { 0. };
    let cap = if fork { 0.48 } else { 0.34 };
    s.block([x, level - 0.023], [cap, 0.046, 0.44], SHADE);
    if neck < level {
        for side in [-1., 1.] {
            s.tube([x + side * 0.185, level - 0.02], [x + side * 0.065, neck], 0.034, ZINC);
        }
        s.block([x, neck], [0.22, 0.074, 0.19], SHADE);
    }
    if matches!(kind, Post::Slotted | Post::Lattice) {
        // 용답은 두 세로재 사이 네모 구멍, 경인선은 빗살. 원경에서도 두 기둥 사이로 하늘이 보인다.
        let slotted = kind == Post::Slotted;
        let (offset, width) = if slotted { (0.105, 0.073) } else { (0.081, 0.041) };
        let length = neck - foot;
        for side in [-1., 1.] {
            s.block([x + side * offset, foot + length / 2.], [width, length, 0.15], ZINC);
        }
        let n = (length / 0.32).round().clamp(1., 16.) as usize;
        let step = length / n as f64;
        for i in 0..n {
            let y = foot + i as f64 * step;
            if slotted {
                if i > 0 {
                    s.block([x, y], [2. * offset, 0.123, 0.12], SHADE);
                }
            } else {
                let shift = if i % 2 == 0 { offset } else { -offset };
                s.tube([x - shift, y + 0.015], [x + shift, y + step - 0.015], 0.014, SHADE);
            }
        }
    } else {
        let radius = if kind == Post::Straight { 0.095 } else { 0.08 };
        s.tube([x, foot + 0.01], [x, neck - 0.012], radius, ZINC);
        if kind == Post::Braced && h > 0.55 {
            let joint = level - (h * 0.46).min(0.8);
            s.block([x, joint], [0.194, 0.078, 0.188], SHADE);
            for side in [-1., 1.] {
                let to = x + side * 0.75;
                s.tube([x + side * 0.08, joint], [to, level - 0.015], 0.022, ZINC);
                if s.near() {
                    s.block([to, level - 0.02], [0.113, 0.047, 0.22], SHADE);
                }
            }
        }
    }
    let toe = if kind == Post::Slotted { 0.30 } else { 0.218 };
    s.block([x, foot + 0.019], [toe, 0.038, 0.197], SHADE);
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Feeder {
    Ac,      // 회기, 가능, 창동의 짙은 원반 넷
    Airport, // 계양의 붉은 갈색 원반 넷
    Dc,      // 직류의 밝은 원반 세 장으로 추정
    DcTwin,  // 강변처럼 급전선 두 가닥을 한 줄의 애자로 받침
    Polymer, // 여주의 긴 막대와 잔갓. 재질은 추정
}

impl Feeder {
    fn length(self) -> f64 {
        match self {
            Self::Ac | Self::Airport => 4. * PITCH,
            Self::Dc | Self::DcTwin => 3. * PITCH,
            Self::Polymer => Glaze::Polymer.length(false),
        }
    }

    // 아래 물림쇠에서 애자까지 40 mm, 위 연결쇠 최소 25 mm. 남은 칸은 연결봉이 메운다.
    fn fits(self, [x, y]: [f64; 2], anchor: f64) -> bool {
        let room = anchor - y;
        x.is_finite() && room.is_finite() && room + 1e-8 >= self.length() + 0.065
    }

    fn hang(self, s: &Site<'_>, [x, y]: [f64; 2], anchor: f64) {
        let bottom = [x, y + 0.04];
        let top = [x, bottom[1] + self.length()];
        match self {
            Self::Ac => s.discs(bottom, top, 4, 0x534e4a),
            Self::Airport => s.discs(bottom, top, 4, 0x704737),
            Self::Dc | Self::DcTwin => s.discs(bottom, top, 3, 0xe4e1d2),
            Self::Polymer => s.insulator(bottom, top, Glaze::Polymer),
        };
        s.tube(top, [x, anchor], 0.012, SHADE);
        let twin = self == Self::DcTwin;
        let width = if twin { 0.174 } else { 0.084 };
        s.block([x, y + 0.018], [width, 0.047, 0.122], ZINC);
        if s.near() {
            // 두 가닥 간격은 선로 모듈의 100 mm와 맞춘다.
            let ears: &[f64] = if twin { &[-0.05, 0.05] } else { &[0.] };
            for &dx in ears {
                s.block([x + dx, y - 0.008], [0.053, 0.038, 0.145], SHADE);
            }
            s.block([x, anchor - 0.01], [0.072, 0.037, 0.07], STEEL);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Square,   // 가평의 틀 둘, 회기의 두 줄 한 틀
    Round,    // 양수, 팔당, 영종의 위 모서리가 둥근 관
    ThirdLeg, // 여주와 금천구청의 가운데 다리
    Narrow,   // 좁은 직류용 틀
}

impl Frame {
    // 사진에서 읽은 틀의 폭. 전선의 위치와 선로 방향이 바뀌어도 가장자리 여유는 그대로 둔다.
    fn bounds(self, wires: &[[f64; 2]]) -> [f64; 2] {
        let x = wires[0][0];
        if wires.len() == 1 {
            let half = match self {
                Self::Round => 0.95,
                Self::Narrow => 0.80,
                _ => 1.20,
            };
            [x - half, x + half]
        } else {
            let spare = match self {
                Self::Narrow => 0.27,
                Self::ThirdLeg => 1.12,
                _ => 1.02,
            };
            let other = wires[1][0];
            [x.min(other) - spare, x.max(other) + spare]
        }
    }

    fn draw(self, s: &Site<'_>, wires: &[[f64; 2]], chord: f64, kind: Feeder) {
        let [left, right] = self.bounds(wires);
        let highest = wires.iter().fold(chord, |h, wire| h.max(wire[1]));
        let top = highest + kind.length() + 0.157;
        let rounded = self == Self::Round;
        let bend = if rounded { 0.215 } else { 0. };
        let leg = |x: f64| {
            s.block([x, chord + 0.024], [0.181, 0.056, 0.46], SHADE);
            if rounded {
                s.tube([x, chord], [x, top - bend], 0.033, STEEL);
            } else {
                s.block([x, (chord + top) / 2.], [0.068, top - chord, 0.069], STEEL);
            }
            if s.near() {
                // 여주에서 옆으로 보이는 발판의 두 빗대.
                let joint = chord + ((top - chord) * 0.46).min(0.52);
                for side in [-1., 1.] {
                    s.rod([s.d + side * 0.18, x, chord + 0.04], [s.d, x, joint], 0.013, SHADE);
                }
            }
        };
        leg(left);
        leg(right);
        if self == Self::ThirdLeg && wires.len() == 2 {
            leg((left + right) / 2.);
        }
        if rounded {
            for (x, side) in [(left, 1.), (right, -1.)] {
                let mut prev = [x, top - bend];
                for [dx, dy] in [[0.134, 0.5], [0.5, 0.866], [1., 1.]] {
                    let next = [x + side * bend * dx, top - bend * (1. - dy)];
                    s.tube(prev, next, 0.033, STEEL);
                    prev = next;
                }
            }
            s.tube([left + bend, top], [right - bend, top], 0.033, STEEL);
        } else {
            s.block([(left + right) / 2., top], [right - left + 0.078, 0.068, 0.073], STEEL);
        }
        for &wire in wires {
            kind.hang(s, wire, top - 0.029);
        }
    }
}

// 발판 윗면 +52 mm, 물림쇠 최하단 −27 mm. 틀 전체가 들어가는지 확인한 다음에만 그린다.
fn per_frame(d: f64, wires: &[[f64; 2]], chord: f64) -> Option<usize> {
    if !d.is_finite() || !chord.is_finite() || !(1..=2).contains(&wires.len()) {
        return None;
    }
    if wires.iter().any(|&[x, y]| !x.is_finite() || !(y - chord).is_finite() || y - chord + 1e-8 < 0.09) {
        return None;
    }
    if let [a, b] = wires {
        let separation = (a[0] - b[0]).abs();
        if !separation.is_finite() || separation + 1e-8 < 0.35 {
            return None;
        }
        if separation <= 2.6 + 1e-8 {
            return Some(2);
        }
    }
    Some(1)
}

/// 높이를 보정하지 않는 구간의 한두 선로. 낮은 상판 아래에서는 `feeder_frame_at`에 보정한 값을 준다.
pub fn feeder_frame(s: &Site<'_>, axes: &[f64], chord: f64, frame: Frame, kind: Feeder) -> bool {
    if !chord.is_finite() || !(1..=2).contains(&axes.len()) || !s.d.is_finite() {
        return false;
    }
    let mut pair = [[0.; 2]; 2];
    for (wire, &axis) in pair.iter_mut().zip(axes) {
        if !axis.is_finite() {
            return false;
        }
        let p = overhead(&s.b.course, s.d, axis);
        *wire = [p.feed, p.height];
    }
    feeder_frame_at(s, &pair[..axes.len()], chord, frame, kind)
}

/// 빔 윗면 `chord`에 한두 급전선의 틀을 건다. `wires`는 선을 그릴 때 최종 보정한 `[feed, height]`이다.
/// 실제 두 급전선 사이가 2.6 m를 넘으면 틀을 나눈다. 한 가닥이라도 빔과 겹치면 둘 다 그리지 않는다.
pub fn feeder_frame_at(s: &Site<'_>, wires: &[[f64; 2]], chord: f64, frame: Frame, kind: Feeder) -> bool {
    let Some(count) = per_frame(s.d, wires, chord) else {
        return false;
    };
    for group in wires.chunks(count) {
        frame.draw(s, group, chord, kind);
    }
    true
}

/// 창동처럼 빔 아래에 매다는 경우. 애자와 고정부의 자리가 부족하면 모형을 생략하고 false를 돌려준다.
pub fn underslung_feeder(s: &Site<'_>, p: &Overhead, top: f64, kind: Feeder) -> bool {
    let wire = [p.feed, p.height];
    let anchor = top - 0.045;
    if !s.d.is_finite() || !kind.fits(wire, anchor) {
        return false;
    }
    s.block([p.feed, top - 0.022], [0.164, 0.05, 0.435], STEEL);
    kind.hang(s, wire, anchor);
    true
}

/// 외기둥의 급전선 팔. 강변의 안팎 두 팔은 같은 `post`에 두 급전선의 좌표를 한 번씩 준다.
pub fn mast_feeder(s: &Site<'_>, p: &Overhead, post: f64, high: f64, kind: Feeder) -> bool {
    let wire = [p.feed, p.height];
    let anchor = high - 0.10;
    let reach = p.feed - post;
    // 폭 0.453 m의 전주 띠와 원반 반지름 0.125 m를 함께 피한다.
    if !s.d.is_finite() || !reach.is_finite() || reach.abs() < 0.36 || !kind.fits(wire, anchor) {
        return false;
    }
    let span = reach.abs() + 0.12;
    let x = post + reach.signum() * span / 2.;
    let center = anchor + 0.0375;
    s.block([x, center], [span, 0.075, 0.075], ZINC);
    if s.near() {
        for dy in [-0.032, 0.032] {
            s.block([x, center + dy], [span, 0.014, 0.112], STEEL);
        }
    }
    kind.hang(s, wire, anchor);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_soffit_keeps_the_arm_seat() {
        assert_eq!(fork_depth(1.33), 0.);
        assert_eq!(fork_depth(2.7), 0.55);
        assert!((1.76 - fork_depth(1.76) - 1.30).abs() < 1e-9);
    }

    #[test]
    fn wire_gap_drives_the_span_and_reverse_order_changes_nothing() {
        let pair = [[-0.1, 8.6], [2.3, 8.4]];
        let [a, b] = Frame::ThirdLeg.bounds(&pair);
        assert!((b - a - 4.64).abs() < 1e-9);
        assert_eq!(Frame::ThirdLeg.bounds(&[pair[1], pair[0]]), [a, b]);
        assert_eq!(Frame::ThirdLeg.bounds(&[[-2.3, 8.4], [0.1, 8.6]]), [-b, -a]);
        assert_eq!(Frame::Round.bounds(&[[0., 7.48]]), [-0.95, 0.95]);
    }

    #[test]
    fn paired_feeders_require_clearance_before_either_frame_is_built() {
        let groups = |x, y| per_frame(30., &[[0., 8.4], [x, y]], 7.7);
        assert_eq!(groups(-2.6, 8.4), Some(2));
        assert_eq!(groups(3.4, 8.4), Some(1));
        assert_eq!(groups(0.35, 7.8), Some(2));
        assert_eq!(groups(0.35, 7.79), Some(2));
        assert_eq!(groups(0.35, 7.72), None);
        assert_eq!(groups(-0.3, 8.4), None);
        assert_eq!(groups(4., f64::NAN), None);
    }

    #[test]
    fn corrected_frame_rejects_incomplete_or_invalid_coordinates() {
        let valid = [[1.2, 7.9]];
        assert_eq!(per_frame(30., &valid, 7.7), Some(1));
        assert_eq!(per_frame(30., &[], 7.7), None);
        assert_eq!(per_frame(30., &[valid[0]; 3], 7.7), None);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(per_frame(bad, &valid, 7.7), None);
            assert_eq!(per_frame(30., &valid, bad), None);
            assert_eq!(per_frame(30., &[[bad, 7.9]], 7.7), None);
            assert_eq!(per_frame(30., &[[1.2, bad]], 7.7), None);
        }
    }

    #[test]
    fn suspension_does_not_scale_or_shed_discs_to_fit() {
        let wire = [1.2, 6.02];
        assert!(!Feeder::Ac.fits(wire, 6.36 - 0.045));
        assert!(Feeder::Airport.fits(wire, 6.69));
        assert!(Feeder::DcTwin.fits(wire, 6.55));
        assert!(!Feeder::Ac.fits(wire, 6.55));
        assert!(!Feeder::Polymer.fits(wire, 6.89));
        assert!(Feeder::Polymer.fits(wire, 6.99));
        assert!(!Feeder::Ac.fits([f64::NAN, 6.], 7.));
    }
}
