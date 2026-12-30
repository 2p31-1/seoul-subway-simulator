//! 원거리 이음·청룡. 몸과 유리, 등을 한 벌의 불투명 모형에 담는다.
//! 세 단계 모두 시각표의 차간 피치와 같은 차체 기준점을 쓴다.
//! 전체 치수 https://info.korail.com/info/contents.do?key=1505 및 같은 안내의 key=2731.
//! 앞머리는 이음 525호와 청룡 601호 측면 사진의 원근을 풀어 읽은 근사값이다.
use crate::js;
use crate::operators::{Operator, Slot, paint};
use crate::train::geometry::*;
use crate::train::intercity::{CarModel, DIM_SALOON, IntercityCar};
use crate::train::util::rgb;
use dimensions::*;

/// 가까운 두 단계와 원경이 같이 쓰는 치수. 앞이 -z이며 높이는 레일면 기준 m.
pub(super) mod dimensions {
    use crate::js;
    use crate::seoul::intercity_schedule::IntercityKind;
    use crate::train::geometry::UV;
    use crate::train::util::rgb;

    pub const fn schedule(dragon: bool) -> IntercityKind {
        if dragon { IntercityKind::Cheongryong } else { IntercityKind::Eum }
    }

    pub const fn half(dragon: bool, cab: bool) -> f64 {
        schedule(dragon).lengths()[if cab { 0 } else { 1 }] / 2.
    }

    /// 제어차 배정에는 뒤 연결막 0.325 m가 포함된다. 코끝에서 외피 끝까지는 25.925 m.
    /// 제어차 26.25 m, 중간차 외피 23.50 m는 현대로템 고속전철 제원에 맞춘 값이다.
    /// 한국철도공사 편성 길이에서 차체를 빼고 5/7곳에 똑같이 나누면 차간 0.80 m지만
    /// 연결면 기준을 알 수 없다. 등간격을 가정하지 않고 시간표와 원거리 모형의 중심을 쓴다.
    pub const CAB_HALF: f64 = half(false, true);
    pub const CAB_END: f64 = CAB_HALF - 0.325;
    pub const MID_END: f64 = 23.50 / 2.;
    /// 대차 중심: 제어차는 앞이 코끝에서 5.90 m, 모두 간격 17.15 m.
    pub const CAB_BOGIES: [f64; 2] = [5.90 - CAB_HALF, 5.90 + 17.15 - CAB_HALF];
    pub const MID_BOGIES: [f64; 2] = [-8.575, 8.575];
    pub const AXLES: f64 = 2.5;
    pub const WHEEL: f64 = 0.43;

    pub const WIDE: f64 = 1.575;
    pub const TOP: f64 = 4.0;
    /// 객실 창과 승강문은 가운데 높이, 반너비, 반높이, 모서리 반경.
    pub const SALOON_PANE: [f64; 4] = [2.345, 0.265, 0.285, 0.115];
    pub const DOOR: [f64; 4] = [2.325, 0.55, 1.085, 0.17];
    pub const DOOR_WINDOW: [f64; 4] = [2.43, 0.30, 0.435, 0.30];
    pub const NIGHT: f64 = rgb(0x101216);
    pub const GOLD: f64 = rgb(0xd9bd97);
    pub const ROOFING: f64 = rgb(0x4b525c);
    /// 앞머리와 곧은 몸이 만나는 자리.
    pub const WALL: f64 = 9.24 - 0.53;
    pub const FIRST_WINDOW: f64 = 9.24 - CAB_HALF;
    /// 집전장치의 바탕틀과 관절 사이 길이.
    pub const COLLECTOR: f64 = -7.6;
    pub const ARMS: [f64; 2] = [1.30, 1.18];
    pub const PANTO_ROOT: [f64; 3] = [0., TOP + 0.27, COLLECTOR + 0.62];
    /// 접은 각도와 올릴 때 움직이는 각도(라디안).
    pub const PANTO_TURNS: [[f64; 2]; 3] = [[-0.012, 0.164], [-0.023, -0.177], [0.035, 0.013]];
    pub const ARCH: [f64; 3] = [1.18, 1.78, 0.965];

    pub const CREW_DOOR: [f64; 4] = [2.24, 0.32, 0.965, 0.13];
    pub const SALOON_WINDOWS: usize = 20;
    pub const FRONT_WINDOWS: usize = 12;
    pub const REAR_WINDOWS: usize = 13;

    pub const fn door(cab: bool) -> f64 {
        if cab { CAB_END - 0.90 } else { -MID_END + 0.90 }
    }

    pub const fn window_pitch(superior: bool) -> f64 {
        if superior { 1.06 } else { 0.98 }
    }

    pub fn first_window(cab: bool, superior: bool, rows: usize) -> f64 {
        if cab { FIRST_WINDOW } else { 10.72 - window_pitch(superior) * (rows - 1) as f64 }
    }

    pub type Knots = &'static [UV];
    pub struct Nose {
        pub blue: f64,
        pub skirt: f64,
        pub top: Knots,
        pub crease: Knots,
        pub black: [Knots; 2],
        pub wave: Knots,
        pub hood: f64,
        pub screen: [f64; 2],
        pub brow: f64,
        pub crew: f64,
        pub quarter: [Knots; 2],
        pub hatches: [[f64; 4]; 2],
    }

    pub const EUM_NOSE: Nose = Nose {
        blue: rgb(0x95aac2),
        skirt: rgb(0x8fa3bb),
        top: &[
            [0., 1.05], [0.003, 1.08], [0.012, 1.105], [0.04, 1.14], [0.11, 1.212], [0.24, 1.346], [0.38, 1.467], [0.52, 1.588], [0.65, 1.696], [0.73, 1.745], [0.92, 1.765], [1.05, 1.79], [1.32, 1.965], [1.59, 2.154],
            [1.82, 2.329], [2.17, 2.55], [2.67, 2.83], [3.21, 3.12], [3.52, 3.285], [3.88, 3.47], [4.24, 3.625], [4.69, 3.77], [5.22, 3.90], [5.76, 3.98], [6.3, TOP],
        ],
        crease: &[
            [0., 1.02], [0.003, 1.03], [0.012, 1.045], [0.04, 1.06], [0.1, 1.08], [0.35, 1.12], [0.72, 1.195], [0.86, 1.234], [1.18, 1.368], [1.55, 1.572], [1.8, 1.70], [2.29, 1.985], [2.38, 2.036], [2.77, 2.262],
            [3.15, 2.487], [3.6, 2.718], [4.19, 2.958], [4.77, 3.121], [5.36, 3.167], [5.9, CREASE],
        ],
        black: [
            &[[2.2, 1.925], [2.38, 2.022], [2.77, 2.245], [3.15, 2.466], [3.6, 2.689], [4.19, 2.91], [4.77, 3.05], [5.36, 3.103], [6.5, 3.107]],
            &[[2.2, 1.92], [2.38, 2.018], [3.01, 2.102], [3.6, 2.207], [3.96, 2.276], [4.43, 2.392], [4.78, 2.45], [7.11, 2.449], [7.34, 2.426], [7.57, 2.321], [7.8, 2.204], [8.04, 2.087], [8.27, 1.994], [8.44, 1.948]],
        ],
        wave: &[[0., 0.], [1., 0.]],
        quarter: [
            &[[3.10, 2.405], [3.25, 2.348], [3.43, 2.277], [3.66, 2.242], [3.82, 2.241], [4.13, 2.311], [4.45, 2.392]],
            &[[3.10, 2.420], [3.36, 2.54], [3.72, 2.68], [4.07, 2.81], [4.45, 2.92]],
        ],
        hood: 1.18,
        screen: [2.09, 3.54],
        brow: 4.82,
        crew: 7.88,
        hatches: [[1.95, 1.313, 0.54, 0.35], [1.545, 0.755, 0.53, 0.42]],
    };
    pub const DRAGON_NOSE: Nose = Nose {
        blue: rgb(0x6d9ac3),
        skirt: rgb(0x6792b9),
        top: &[
            [0., 1.09], [0.003, 1.11], [0.012, 1.13], [0.05, 1.16], [0.15, 1.225], [0.26, 1.334], [0.36, 1.439], [0.47, 1.531], [0.57, 1.622], [0.68, 1.70], [0.79, 1.78], [0.89, 1.857], [0.95, 1.89], [1.10, 1.91],
            [1.31, 1.955], [1.49, 2.079], [1.70, 2.213], [1.98, 2.35], [2.83, 2.82], [3.25, 3.03], [3.74, 3.27], [4.09, 3.41], [4.65, 3.62], [5.22, 3.78], [5.78, 3.90], [6.34, 3.97], [7.04, 4.0],
        ],
        crease: &[
            [0., 1.06], [0.003, 1.07], [0.012, 1.08], [0.04, 1.09], [0.1, 1.10], [0.35, 1.13], [0.73, 1.186], [1.07, 1.306], [1.4, 1.447], [1.72, 1.593], [2.11, 1.815], [2.49, 2.015], [2.63, 2.075], [2.93, 2.242],
            [3.31, 2.441], [3.56, 2.56], [4.06, 2.804], [4.56, 2.972], [5.06, 3.085], [5.44, 3.135], [5.81, 3.145],
        ],
        black: [
            &[[2.2, 2.05], [5.81, 3.145]],
            &[
                [2.2, 2.05], [2.63, 2.058], [3.18, 2.097], [3.56, 2.128], [4.06, 2.183], [4.56, 2.258], [5.06, 2.339], [5.55, 2.401], [6.05, 2.425], [6.43, 2.432], [6.80, 2.413], [7.17, 2.357], [7.42, 2.307], [7.67, 2.238],
                [8.2, 1.98], [8.7, 1.66], [8.95, 1.53], [9.2, 1.48],
            ],
        ],
        wave: &[[2.2, 0.], [2.63, 0.], [3.18, 0.032], [3.56, 0.034], [4.06, 0.066], [4.56, 0.075], [5.06, 0.088], [5.55, 0.106], [6.05, 0.118], [6.43, 0.125], [6.80, 0.143], [7.17, 0.156], [7.67, 0.174], [8.9, 0.225]],
        quarter: [
            &[[3.46, 2.44], [3.62, 2.366], [3.81, 2.296], [3.97, 2.271], [4.18, 2.271], [4.43, 2.314], [4.90, 2.414]],
            &[[3.46, 2.455], [3.69, 2.565], [4.06, 2.73], [4.43, 2.855], [4.90, 2.97]],
        ],
        hood: 1.25,
        screen: [2.27, 3.78],
        brow: 5.13,
        crew: 8.16,
        hatches: [[2.18, 1.311, 0.62, 0.376], [1.70, 0.705, 0.62, 0.456]],
    };
    pub const CREASE: f64 = 3.18;
    /// 점 사이를 넘치지 않게 부드럽게 잇는다.
    pub fn flow(knots: &[[f64; 2]], d: f64) -> f64 {
        let n = knots.len();
        if d <= knots[0][0] {
            return knots[0][1];
        }
        if d >= knots[n - 1][0] {
            return knots[n - 1][1];
        }
        let i = knots.partition_point(|k| k[0] <= d) - 1;
        let slope = |i: usize| (knots[i + 1][1] - knots[i][1]) / (knots[i + 1][0] - knots[i][0]);
        let tangent = |i: usize| {
            if i == 0 {
                return slope(0);
            }
            if i == n - 1 {
                return slope(n - 2);
            }
            let (a, b) = (slope(i - 1), slope(i));
            if a * b <= 0. { 0. } else { 2. * a * b / (a + b) }
        };
        let h = knots[i + 1][0] - knots[i][0];
        let t = (d - knots[i][0]) / h;
        let (p, q) = (tangent(i) * h, tangent(i + 1) * h);
        let (t2, t3) = (t * t, t * t * t);
        knots[i][1] * (2. * t3 - 3. * t2 + 1.) + p * (t3 - 2. * t2 + t) + knots[i + 1][1] * (3. * t2 - 2. * t3) + q * (t3 - t2)
    }
    /// 겉면의 반너비. 앞면은 위에서 보아 활처럼 굽고 덮개의 옆 이음(d 0.74)에서 옆면으로 돈다.
    pub const HALF: Knots = &[
        [0., 0.05], [0.003, 0.10], [0.012, 0.19], [0.04, 0.33], [0.1, 0.50], [0.2, 0.685], [0.3, 0.82], [0.42, 0.96], [0.55, 1.08], [0.66, 1.165], [0.76, 1.215], [0.9, 1.26], [1.1, 1.29], [1.6, 1.37],
        [2.3, 1.46], [3.2, 1.545], [4.5, 1.57], [6.0, WIDE],
    ];
    /// 치마의 아래 끝. 대차 자리에서 올라간다.
    pub const CHIN: Knots = &[[0., 0.62], [0.012, 0.54], [0.04, 0.49], [0.1, 0.455], [0.2, 0.42], [0.38, 0.39], [0.8, 0.35], [2., 0.33]];
}

/// 자세한 모형(express/eum.rs)의 SMOKE, PAINTED, GLOSS와 같은 값. 모형이 바뀔 때 차체의 색이 달라지지 않는다.
const GLAZING: f64 = rgb(0x1a2329);
const PAINTED: Finish = Finish::new([0.22, 0.36, 0., 0.]);
const GLOSS: Finish = Finish::new([0.10, 0.04, 0., 0.]);
const GILT: Finish = Finish::new([0.23, 0.45, 0., 0.]);
const SEAL: f64 = rgb(0x252a31);
const FRAME: f64 = rgb(0x5b6166);
const TYRE: f64 = rgb(0x484849);

/// 원경의 앞머리는 같은 곡선표를 듬성듬성 읽는다. 단면의 맨 위와 모서리를 구분한다.
fn side_width(d: f64, y: f64) -> f64 {
    let width = flow(HALF, d);
    if y < 1. {
        width * (1. - 0.135 * ((1. - y) / 0.67).powi(2))
    } else {
        width * (1. - 0.05 * ((y - 1.5).max(0.) / 1.79).powi(2))
    }
}

fn crown(nose: &Nose, d: f64, x: f64, lift: f64) -> V {
    let shoulder = flow(nose.crease, d);
    let u = (x.abs() / side_width(d, shoulder)).min(1.);
    let power = mix(2.6, 4.5, clamp((d - 2.6) / 3.4, 0., 1.));
    let h = mix(flow(nose.top, d), shoulder, js::pow(u, power));
    [x, h + lift, d - CAB_HALF]
}

fn shell(m: &CoachMesh, nose: &Nose, cab: bool, dragon: bool) {
    let bogies = if cab { CAB_BOGIES } else { MID_BOGIES };
    let mut sections = if cab {
        [0., 0.04, 0.20, 0.52, 0.74, 1.1, 1.5, 1.85, 2.2, 2.75, 3.22,
         3.65, 4.6, 5.55, 6.6, 7.2, 7.7, 8.2, WALL]
            .map(|d| d - CAB_HALF)
            .to_vec()
    } else {
        vec![-MID_END]
    };
    // 가려진 바퀴가 단계 전환 때 갑자기 나타나지 않게 대차마다 치마를 걷어 올린다.
    let [a, b, high] = ARCH;
    for z in bogies {
        sections.extend([z - b, z - a, z + a, z + b]);
    }
    sections.push(if cab { CAB_END } else { MID_END });
    sections.sort_by(f64::total_cmp);
    let outline = |z: f64, side: f64| {
        // 곧은 벽은 금띠의 끝 높이를 유지한다. 뒤 대차까지 비스듬히 이어지지 않는다.
        let d = if cab && z + CAB_HALF < WALL - 1e-6 { z + CAB_HALF } else { 20. };
        let top = flow(nose.top, d);
        let shoulder = flow(nose.crease, d);
        let to_axle = (z - bogies[0]).abs().min((z - bogies[1]).abs());
        let floor = if to_axle < b - 1e-6 {
            if cab && z < 0. { 0.77 } else { high }
        } else {
            flow(CHIN, d)
        };
        let low = flow(nose.black[1], d).min(shoulder);
        let rim = flow(nose.black[0], d).min(shoulder);
        let base = (floor + (shoulder - floor) * 0.25).min(1.);
        let above = |f: f64| mix(base, shoulder, f);
        let [stripe, dark, edge] = if d < 2.2 - 1e-6 {
            [above(0.25), above(0.5), above(0.75)]
        } else {
            [low - flow(nose.wave, d), low, rim]
        };
        let at = |y| [side * side_width(d, y), y, z];
        let roof = |u: f64| {
            let x = side * side_width(d, shoulder) * u;
            let [_, y, _] = crown(nose, d, x, 0.);
            [x, y, z]
        };
        [[0., floor, z], at(floor), at(base), at(stripe), at(dark), at(edge), at(shoulder),
         roof(0.86), roof(0.62), [0., top, z]]
    };
    let colors = [nose.skirt, nose.skirt, nose.blue, GOLD, NIGHT, if dragon { NIGHT } else { GOLD },
                  nose.blue, nose.blue, ROOFING];
    for side in SIDES {
        let mut p = outline(sections[0], side);
        for span in sections.windows(2) {
            let q = outline(span[1], side);
            for (j, &color) in colors.iter().enumerate() {
                if p[j] == p[j + 1] && q[j] == q[j + 1] {
                    continue;
                }
                let d = span[0] + CAB_HALF;
                let color = if cab && ((j >= 3 && d < 2.2 - 1e-6) || (j == 8 && d < 6.6)) { nose.blue } else { color };
                let finish = if color == NIGHT { GLOSS } else if dragon && color == GOLD { GILT } else { PAINTED };
                let [a, b, c, d] = if side > 0. {
                    [p[j], p[j + 1], q[j + 1], q[j]]
                } else {
                    [q[j], q[j + 1], p[j + 1], p[j]]
                };
                if a == b {
                    m.tri(finish, color, a, c, d);
                } else if c == d {
                    m.tri(finish, color, a, b, c);
                } else {
                    m.quad(finish, color, a, b, c, d, None, None, None);
                }
            }
            p = q;
        }
        for (start, z) in [(true, sections[0]), (false, *sections.last().unwrap())] {
            let mut end = outline(z, side);
            let center = [0., (end[0][1] + end[9][1]) * 0.5, z];
            if start == (side > 0.) {
                end.reverse();
            }
            for edge in end.windows(2) {
                if edge[0] != edge[1] {
                    m.tri(PAINTED, if start && cab { nose.blue } else { SEAL }, edge[0], edge[1], center);
                }
            }
        }
    }
}

fn front(m: &CoachMesh, nose: &Nose, turned: bool) {
    let [a, b] = nose.screen;
    let panel = |first: f64, last: f64, left: f64, right: f64, lift: f64, bow: f64| {
        move |u: f64, v: f64| {
            let t = v * 2. - 1.;
            let d = mix(first + bow * js::pow(t.abs(), 3.2), last, u);
            crown(nose, d, t * mix(left, right, u), lift)
        }
    };
    m.patch(GLOSS, NIGHT, &panel(nose.hood, 6.6, 1.065, 1.01, 0.028, 0.35), 12., 6.);
    m.patch(RUBBER, SEAL, &panel(a - 0.05, b + 0.05, 0.91, 0.965, 0.045, 0.22), 5., 4.);
    m.patch(GLOSS, GLAZING, &panel(a, b, 0.87, 0.94, 0.061, 0.22), 5., 4.);
    if !turned {
        m.patch(LED, rgb(0xf4f8ff), &panel(nose.brow - 0.095, nose.brow + 0.095, 0.12, 0.155, 0.056, 0.), 1., 2.);
    }
    for side in SIDES {
        let lens = |u: f64, v: f64, lift: f64| {
            let v = if side > 0. { v } else { 1. - v };
            let x = mix(mix(0.90, 0.83, u), mix(1.065, 1.095, u), v);
            let d = nose.hood + 0.19 + 0.78 * u * 0.76 + 0.9 * (x - 0.87);
            crown(nose, d, side * x, lift)
        };
        m.patch(GLOSS, GLAZING, &|u, v| lens(u, v, 0.049), 3., 1.);
        // 뒤에서는 이마등과 흰 등 네 개를 끄고 등집의 앞쪽만 붉게 비춘다.
        if turned {
            m.patch(LED, rgb(0xff2418), &|u, v| lens(0.08 + 0.40 * u, 0.10 + 0.80 * v, 0.061), 2., 1.);
        } else {
            for u in [0.63, 0.78] {
                for v in [0.34, 0.69] {
                    let cell = |x, y| lens(u + (x - 0.5) * 0.11, v + (y - 0.5) * 0.24, 0.061);
                    m.patch(LED, rgb(0xf4f8ff), &cell, 1., 1.);
                }
            }
        }
        let arm = [(a - 0.07, 0.25), (a + 0.42, 0.70), (a + 0.86, 0.81)]
            .map(|(d, x)| crown(nose, d, side * x, 0.086));
        m.tube(RUBBER, SEAL, &arm, 0.015, 4., false);
        let flank = |u: f64, y| {
            let d = -side * u;
            [side * (side_width(d, y) + 0.012), y, d - CAB_HALF]
        };
        for [d, y, w, h] in nose.hatches {
            m.ring_with(RUBBER, FRAME, &flank, -side * d, y, w, h, 0.045, 0.018, &flank, 0.027, 1.);
        }
        // 운전실 옆창
        let quarter = |u: f64, v: f64| {
            let table = nose.quarter[0];
            let d = mix(table[0][0], table.last().unwrap()[0], if side > 0. { 1. - u } else { u });
            let y = mix(flow(table, d), flow(nose.quarter[1], d), v);
            flank(-side * d, y)
        };
        m.patch(GLOSS, GLAZING, &quarter, 6., 1.);
    }
    // 앞 덮개 중앙 이음과 견인구.
    m.patch(RUBBER, SEAL, &|u, v| crown(nose, 0.51 * u, (v - 0.5) * 0.018, 0.008), 6., 1.);
    m.sheet(RUBBER, SEAL, &flat_at(-CAB_HALF - 0.003), -0.007, 0.72, 0.007, nose.top[0][1], None);
    m.round(RUBBER, SEAL, &flat_at(-CAB_HALF - 0.006), -0.10, 0.74, 0.20, 0.13, 0.05, 2.);
}

/// 대차 중심과 윤축을 구분한다. 일반 원경 대차의 2.1 m 축거를 이 차종에는 쓰지 않는다.
fn bogie(m: &CoachMesh, z: f64) {
    m.box_(TRIM, FRAME, [0., 0.61, z], [2.24, 0.32, 2.86]);
    for side in SIDES {
        m.box_(RUBBER, SEAL, [side * 1.02, 0.82, z], [0.55, 0.28, 0.68]);
        m.box_(ALLOY, FRAME, [side * 1.21, 0.55, z + 0.16], [0.13, 0.12, 1.22]);
        for d in SIDES {
            let axle = z + d * AXLES / 2.;
            m.rod(ALLOY, TYRE, [side * 0.685, WHEEL, axle], [side * 0.812, WHEEL, axle], WHEEL, 8., WHEEL, true);
            m.box_(TRIM, FRAME, [side * 1.03, WHEEL, axle], [0.29, 0.28, 0.34]);
        }
    }
}

fn doors_and_windows(m: &CoachMesh, nose: &Nose, dragon: bool, cab: bool, turned: bool) {
    let superior = cab && !turned;
    let count = if !cab { SALOON_WINDOWS } else if superior { FRONT_WINDOWS } else { REAR_WINDOWS };
    let first = first_window(cab, superior, count);
    let [y, w, h, r] = SALOON_PANE;
    for side in SIDES {
        // 창과 문은 같은 벽에 각기 한 장씩 붙인다. 유리 전체가 객실의 빛을 비춘다.
        let shoulder = flow(nose.crease, 20.);
        let w_top = side_width(20., shoulder);
        let edge = crown(nose, 20., w_top * 0.86, 0.)[1];
        let u = |z: f64| -side * z;
        let face = |z, y| {
            let x = if y <= shoulder { side_width(20., y) } else {
                mix(w_top, w_top * 0.86, (y - shoulder) / (edge - shoulder))
            };
            [side * (x + 0.010), y, u(z)]
        };
        let pane = |z, y| [side * (side_width(20., y) + 0.016), y, u(z)];
        let rim = |z, [y, w, h, r]: Rect| {
            // 문 위 모서리와 문설주를 따로 잇는다. 긴 직선 하나는 둥근 어깨 속에 잠긴다.
            let outline = |inset| rounded(z, y, 2. * (w - inset), 2. * (h - inset), r - inset, 2.);
            let a = outline(0.);
            let b = outline(0.036);
            for i in 0..a.len() {
                let j = (i + 1) % a.len();
                let [x, p] = a[i];
                let [u, q] = a[j];
                let [v, r] = b[i];
                let [t, s] = b[j];
                if (x - u).abs() < 1e-6 && (p - q).abs() > 1. {
                    let lower = p.min(q);
                    let upper = p.max(q);
                    let cuts = [lower, 1.75, 2.45, shoulder.min(upper), upper];
                    for pair in cuts.windows(2).filter(|pair| pair[1] > pair[0]) {
                        m.sheet(RUBBER, SEAL, &face, x.min(v), pair[0], x.max(v), pair[1], None);
                    }
                } else {
                    m.quad(RUBBER, SEAL, face(x, p), face(u, q), face(t, s), face(v, r), None, None, None);
                }
            }
        };
        if cab {
            let z = u(nose.crew - CAB_HALF);
            rim(z, CREW_DOOR);
            for end in SIDES {
                let at = z + end * 0.477;
                for pair in [1.21, 1.55, 2.10, 2.71].windows(2) {
                    m.sheet(TRIM, FRAME, &face, at - 0.020, pair[0], at + 0.020, pair[1], None);
                }
            }
            let who = if dragon { Operator::HighSpeedDragon } else { Operator::HighSpeedEmu };
            paint(m, who, Slot::Word, &pane, z - u(1.31), 2.09, 1.46, 0.33);
        }
        let z = u(door(cab));
        rim(z, DOOR);
        let [cy, cw, ch, cr] = DOOR_WINDOW;
        let mut oval = rounded(z, cy, 2. * cw, 2. * ch, cr, 2.);
        oval.dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-8);
        m.fill(DIM_SALOON, GLAZING, &pane, &oval);
        let button = z + u(if cab { 0.735 } else { -0.735 });
        m.sheet(RUBBER, SEAL, &face, button - 0.05, 1.77, button + 0.05, 2.11, None);
        for i in 0..count {
            let z = u(first + window_pitch(superior) * i as f64);
            m.round(DIM_SALOON, GLAZING, &face, z, y, 2. * w, 2. * h, r, 1.);
        }
    }
}

fn shroud(m: &CoachMesh, a: f64, b: f64, w: f64, h: f64) {
    let contour = |w: f64, y: f64, d: f64| [[-w, y, a + d], [w, y, a + d], [w, y, b - d], [-w, y, b - d]];
    let top = contour(w - 0.10, TOP - 0.05 + h, 0.34);
    m.loft(TRIM, SEAL, &top, &contour(w, TOP - 0.05, 0.), true);
    m.quad(ALLOY, FRAME, top[3], top[2], top[1], top[0], None, None, None);
}

/// 세 관절을 정지 자세로만 계산한다. 뒤집힌 차는 접어 두며 원경에서 차체를 다시 돌리지 않는다.
fn collector(m: &CoachMesh, turned: bool, wire: Option<f64>) {
    let up = if turned { 0. } else { 1. };
    let [a, b, _] = PANTO_TURNS.map(|[home, angle]| home + up * angle);
    let [_, y, z] = PANTO_ROOT;
    let (ey, ez) = (y + ARMS[0] * js::sin(a), z - ARMS[0] * js::cos(a));
    let (hy, hz) = (ey - ARMS[1] * js::sin(a + b), ez + ARMS[1] * js::cos(a + b));
    let rest = [PANTO_ROOT, [0., ey, ez], [0., hy, hz]];
    let [_, [_, ey, ez], [_, hy, hz]] = match wire {
        Some(wire) if !turned => super::collector::raised(rest, wire - 0.093),
        _ => rest,
    };
    m.box_(TRIM, FRAME, [0., TOP + 0.005, COLLECTOR], [1.75, 0.03, 3.3]);
    m.box_(TRIM, SEAL, [0., y - 0.032, z], [1.05, 0.064, 0.14]);
    m.rod(ALLOY, FRAME, [0., y, z], [0., ey, ez], 0.05, 6., 0.038, false);
    for s in SIDES {
        m.rod(TRIM, rgb(0x603b2e), [s * 0.46, TOP, z], [s * 0.46, y - 0.03, z], 0.078, 5., 0.060, false);
        m.rod(ALLOY, FRAME, [s * 0.025, ey, ez], [s * 0.32, hy, hz], 0.024, 5., 0.018, false);
        m.box_(TRIM, FRAME, [s * 0.32, hy + 0.03, hz], [0.036, 0.084, 0.40]);
        m.box_(RAIL, TYRE, [0., hy + 0.075, hz + s * 0.19], [1.04, 0.036, 0.046]);
        for tip in SIDES {
            m.rod(ALLOY, FRAME, [tip * 0.52, hy + 0.075, hz + s * 0.19],
                  [tip * 0.84, hy - 0.105, hz + s * 0.19], 0.017, 4., 0.016, false);
        }
    }
}

fn gangway(m: &CoachMesh, from: f64, to: f64) {
    let end = |z: f64, w: f64| {
        let mut ring = [[-w, 0.66, z], [w, 0.66, z], [w, 3.18, z], [w * 0.76, 3.95, z],
                        [-w * 0.76, 3.95, z], [-w, 3.18, z]];
        if from > to {
            ring.reverse();
        }
        ring
    };
    let [a, b, c, d] = [end(from, 1.53), end(mix(from, to, 0.36), 1.47), end(mix(from, to, 0.70), 1.53), end(to, 1.48)];
    m.loft(RUBBER, FRAME, &a, &b, true);
    m.loft(RUBBER, SEAL, &b, &c, true);
    m.loft(RUBBER, FRAME, &c, &d, true);
    m.box_(RUBBER, SEAL, [0., 2.32, (from + to) * 0.5], [1.52, 2.28, (to - from).abs()]);
}

pub(super) fn car(m: &CoachMesh, dragon: bool, cab: bool, pickup: bool, turned: bool, wire: Option<f64>) {
    let nose = if dragon { &DRAGON_NOSE } else { &EUM_NOSE };
    let end = if cab { CAB_END } else { MID_END };
    let plane = half(dragon, cab);
    shell(m, nose, cab, dragon);
    if cab {
        front(m, nose, turned);
        let center = nose.crew - CAB_HALF;
        shroud(m, center - 1.18, center + 0.72, 0.86, 0.15);
    } else {
        gangway(m, -end, -plane);
        if pickup {
            shroud(m, -3.9, -0.4, 0.92, 0.17);
            collector(m, turned, wire);
        } else {
            shroud(m, -end + 0.6, -end + 4.4, 0.92, 0.17);
        }
    }
    gangway(m, end, plane);
    shroud(m, end - 4.4, end - 0.6, 0.92, 0.17);
    doors_and_windows(m, nose, dragon, cab, turned);
    let [a, b] = if cab { CAB_BOGIES } else { MID_BOGIES };
    bogie(m, a);
    bogie(m, b);
    m.box_(ALLOY, FRAME, [0., 0.70, (a + b) / 2.], [2.66, 0.62, b - a - 3.5]);
}

pub(super) fn formation(dragon: bool) -> Vec<IntercityCar> {
    let lengths = schedule(dragon).lengths();
    lengths.iter().enumerate().map(|(i, &length)| {
        let end = i.min(lengths.len() - i - 1);
        let reverse = i >= lengths.len() / 2;
        // 제어차의 창과 집전차의 수전 자세만 구분하고 일반 중간차의 버퍼는 계속 공유한다.
        let model = CarModel::Emu { dragon, cab: end == 0, pickup: end == 1, turned: reverse && end <= 1 };
        IntercityCar { length, model, reverse }
    }).collect()
}
