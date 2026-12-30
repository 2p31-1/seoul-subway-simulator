//! 368000호대의 차창과 기자재 덮개. 판 맞댐·곡률은 정면과 위에서 내려다본 사선 사진으로 추정했다.
use super::*;

// C12, D4, G5. 위·아래 외판을 잇는 얕은 턱의 밝은 변과 어두운 변.
// 복층 중앙은 윗창과 도색을 가르지 않고 두 끝판에서 보이는 구간만 그린다.
pub(super) fn body_joins(m: &CoachMesh, car: Coach, s: f64) {
    let [front, rear] = car.doors();
    let gap = DOOR / 2. + 0.046;
    let run = |a: f64, b: f64| {
        let [lo, hi] = if s > 0. { [b, a] } else { [a, b] };
        for y in [1.756, 3.086] {
            let edge = |x: f64, h| [[x * s, h, lo], [x * s, h, hi]];
            let rim = edge(HALF + 0.003, y);
            m.loft(finish(0.46, 0.43, 0., 0.), rgb(0x9ca09f), &edge(HALF, y - 0.006), &rim, false);
            m.loft(finish(0.29, 0.51, 0., 0.), PEARL, &rim, &edge(HALF, y + 0.009), false);
        }
    };
    run(if car.cab() { -6.28 } else { car.start() + 0.026 }, front - gap);
    if car.double() {
        run(front + gap, -4.30);
        run(4.30, rear - gap);
    } else {
        run(front + gap, rear - gap);
    }
    run(rear + gap, car.end() - 0.026);
}

// C11·12의 열린 문에서도 짙은 회색과 밝은 은색의 경계는 문짝과 함께 움직인다.
// G5에서 비치는 녹색은 고정 도장인지 불확실해 색띠를 연장하지 않는다.
pub(super) fn leaf_header(m: &CoachMesh, s: f64, x: f64, w: f64) {
    let panel = side_at(s * (x + 0.0015));
    let edge = s * (w * 0.5 - 0.014);
    m.sheet(finish(0.38, 0.46, 0., 0.), rgb(0x939897), &panel, edge, 2.779, -edge, 2.900, None);
    m.sheet(
        finish(0.25, 0.50, 0., 0.),
        PEARL,
        &panel,
        edge,
        2.900,
        -edge,
        3.077,
        Some(&[0.93, 0.93, 1.10, 1.10]),
    );
    m.sheet(finish(0.33, 0.47, 0., 0.), SILVER, &panel, edge, 3.077, -edge, 3.135, None);
}

// 368902 측면과 368005/905의 사선. 후단을 고정하고 위로 갈수록 앞 모서리를 뒤로 물린다.
// 실제 창을 사다리꼴로 뚫어 두고 측벽과 천장 내장판도 같은 개구에 접는다.
pub(super) const QUARTER: Pane = [-7.322, 2.549, 0.616, 0.688];
fn quarter_z(z: f64, y: f64) -> f64 {
    let [center, mid, width, height] = QUARTER;
    let h = ((y - mid) / height + 0.5).clamp(0., 1.);
    z + 0.121 * h * (0.5 - (z - center) / width).clamp(0., 1.)
}
pub(super) fn quarter(sh: &Shell, s: f64) {
    let [z, y, w, h] = QUARTER;
    let side = |depth: f64| move |u, v| [s * (HALF + depth), v, quarter_z(z - s * u, v)];
    let outer = |depth: f64| move |u, v| [s * (HALF + depth), v, z - s * u];
    let m = &sh.body;
    if sh.near() {
        m.ring_with(
            PAINT,
            SILVER,
            &outer(0.0005),
            0.,
            y,
            w + 0.006,
            h + 0.006,
            0.002,
            0.012,
            &side(0.0005),
            0.093,
            5.,
        );
        m.ring_with(
            RUBBERY,
            EDGE,
            &side(0.0005),
            0.,
            y,
            w - 0.018,
            h - 0.018,
            0.093,
            0.018,
            &side(0.006),
            0.077,
            5.,
        );
        m.ring_with(
            RUBBERY,
            MASK,
            &side(0.006),
            0.,
            y,
            w - 0.054,
            h - 0.054,
            0.077,
            0.018,
            &side(-0.032),
            0.060,
            5.,
        );
        m.ring_with(
            indoor(0.37),
            LINER,
            &outer(-0.071),
            0.,
            y,
            w + 0.003,
            h + 0.003,
            0.002,
            0.047,
            &side(-0.032),
            0.060,
            5.,
        );
        sh.glass.round(GLASS, TINT, &side(-0.032), 0., y, w - 0.09, h - 0.09, 0.06, 5.);
    } else {
        let n = if sh.view == View::Mid { 3. } else { 1. };
        m.round(RUBBERY, EDGE, &side(0.006), 0., y, w - 0.018, h - 0.018, 0.093, n);
        m.round(DOOR_GLASS, TINT, &side(0.011), 0., y, w - 0.090, h - 0.090, 0.060, n);
    }
}

// 실차의 전면창 아래는 양끝이 등 상단까지 말려 올라가고, 창 중앙에는 분할대가 없다.
pub(super) fn brow(sh: &Shell, s: f64) {
    let segments = if sh.near() { 16 } else { 6 };
    let row = |upper: bool| {
        (0..=segments)
            .map(|k| {
                let p = k as f64 / segments as f64;
                let y = if upper { 1.970 } else { 1.935 + 0.033 * p.powi(5) };
                nose(s * p * 0.389, y, 0.005)
            })
            .collect::<Vec<_>>()
    };
    skin(&sh.body, PAINT, MASK, &[row(false), row(true)], |p| [0., p[1], JOINT]);
}

// 지붕을 향해 좁아지는 전면 표시창. 유리와 알루미늄 테가 모두 이 곡면을 따른다.
pub(super) fn sign(u: f64, y: f64, r: f64) -> V {
    let taper = 1.058 - 0.116 * ((y - 3.113) / 0.316).clamp(0., 1.);
    nose(u * taper, y, r)
}

// 상단 전조등의 반사통, 중앙 비점등 렌즈와 아래의 얕은 각형 표지를 구분한다.
// 외피에서 점차 멀어질수록 원의 지름이 줄어드는 단면. 두 쪽 모두 유리 법선은 바깥을 향한다.
pub(super) fn optic(sh: &Shell, s: f64, y: f64, upper: bool) {
    let lens = |r: f64| move |x: f64, h: f64| nose(s * 0.474 - x / 1.965, y + h, r);
    let m = &sh.body;
    let (f, c) = if upper && sh.lights.front {
        (FRONT, rgb(0xfff5d9))
    } else {
        (GLASS, rgb(0x39434c))
    };
    if !sh.near() {
        m.round(IRON, STEEL_GREY, &lens(0.036), 0., 0., 0.305, 0.304, 0.151, 2.);
        m.round(f, c, &lens(0.051), 0., 0., 0.21, 0.21, 0.104, 2.);
        return;
    }
    let rim = if upper { SILVER } else { STEEL_GREY };
    m.ring_with(RUBBERY, EDGE, &lens(0.016), 0., 0., 0.318, 0.318, 0.158, 0.013, &lens(0.052), 0.145, 5.);
    m.ring_with(STEEL, rim, &lens(0.052), 0., 0., 0.292, 0.292, 0.145, 0.014, &lens(0.055), 0.131, 5.);
    m.ring_with(IRON, MASK, &lens(0.055), 0., 0., 0.264, 0.264, 0.131, 0.018, &lens(0.042), 0.113, 5.);
    m.ring_with(STEEL, rim, &lens(0.042), 0., 0., 0.228, 0.228, 0.113, 0.021, &lens(0.027), 0.092, 5.);
    m.round(f, c, &lens(0.027), 0., 0., 0.186, 0.186, 0.092, 5.);
    let cover = if upper { rgb(0xb9c9d5) } else { rgb(0x424b51) };
    let g = &sh.glass;
    g.ring_with(GLASS, cover, &lens(0.056), 0., 0., 0.274, 0.274, 0.136, 0.059, &lens(0.066), 0.077, 5.);
    g.round(GLASS, cover, &lens(0.066), 0., 0., 0.156, 0.156, 0.077, 5.);
}

pub(super) fn coupler(sh: &Shell) {
    let m = &sh.body;
    let center = [0., 0.84, -10.377];
    if sh.view == View::Far {
        m.box_(IRON, DIRT, center, [0.424, 0.377, 0.153]);
        return;
    }
    m.housing(IRON, DIRT, center, [0.424, 0.377, 0.153], 0.042, 'z', 3.);
    // 정면의 위쪽 턱과 두 갈래 주강 고정구. 연결면은 z=-10.5를 넘지 않는다.
    for s in SIDES {
        m.box_(IRON, MASK, [s * 0.147, 1.029, -10.328], [0.051, 0.052, 0.218]);
        m.rod(
            IRON,
            DIRT,
            [s * 0.165, 1.001, -10.264],
            [s * 0.176, 0.911, -10.045],
            0.03,
            6.,
            0.025,
            true,
        );
        if sh.near() {
            m.rod(
                STEEL,
                STEEL_GREY,
                [s * 0.087, 1.026, -10.39],
                [s * 0.087, 1.051, -10.39],
                0.021,
                6.,
                0.021,
                true,
            );
            m.box_(IRON, STEEL_GREY, [s * 0.123, 0.651, -10.32], [0.05, 0.031, 0.181]);
        }
    }
}

// 복층차 지붕과 끝 덮개는 같은 다섯 꼭짓점을 쓴다. 폭·끝선은 5호차 측면,
// 곡면의 두 줄 슬롯과 가운데 점검판은 4·5호차 위의 사선 사진을 참고했다.
// 높이는 계단실 최대 높이와 이웃 차의 연결막을 유지한 추정값이다.
const CROWN: [[f64; 2]; 7] = [
    [5.68, DOME],
    [5.92, 4.406],
    [6.25, 4.379],
    [6.63, 4.343],
    [8.94, 4.343],
    [9.43, 4.321],
    [9.75, 4.245],
];
fn roof_point(s: f64, end: f64, z: f64, top: f64, k: usize) -> V {
    let [y, x, _] = NOSE[10 + k];
    [s * x, top + (y - ROOF), end * z]
}
pub(super) fn double_ends(sh: &Shell, car: Coach) {
    let m = &sh.body;
    for end in SIDES {
        let ends = CROWN.map(|[z, top]| {
            let mut row = Vec::with_capacity(10);
            for k in 0..5 {
                row.push(roof_point(-1., end, z, top, k));
            }
            for k in (0..5).rev() {
                row.push(roof_point(1., end, z, top, k));
            }
            row
        });
        skin(m, PAINT, SILVER, &ends, |p| [0., 3.31, p[2]]);
        let [z, top] = CROWN[CROWN.len() - 1];
        debug_assert!((z - car.end()).abs() < 1e-6);
        let wall = flat_at(end * z);
        let mut h = BAND_Y[0];
        let mut x = HALF;
        for k in 0..5 {
            let [w, y, _] = roof_point(1., end, z, top, k);
            m.quad(
                PAINT,
                SILVER,
                wall(-end * x, h),
                wall(end * x, h),
                wall(end * w, y),
                wall(-end * w, y),
                None,
                None,
                None,
            );
            h = y;
            x = w;
        }
        for s in SIDES {
            let strip = CROWN.map(|[z, top]| vec![[s * HALF, BAND_Y[0], end * z], roof_point(s, end, z, top, 0)]);
            skin(m, PAINT, SILVER, &strip, |p| [0., p[1], p[2]]);
            // 위에서 두 번째 곡면의 접선 방향으로 휜 통풍구.
            let vent = |d: f64, v: f64| {
                let [x, y, z] = roof_point(s, end, d, 4.343, 0);
                [x - s * 0.042 * v + s * 0.004, y + 0.12 * v + 0.001, z]
            };
            let slots = if sh.near() { 9 } else { 1 };
            for j in 0..slots {
                let p = 6.98 + j as f64 * 1.625 / slots as f64;
                let l = 1.625 / slots as f64 - 0.024;
                for v in [0.155, 0.55] {
                    m.sheet(
                        IRON,
                        MASK,
                        &vent,
                        p + l * 0.5 * (1. + s * end),
                        v,
                        p + l * 0.5 * (1. - s * end),
                        v + 0.205,
                        None,
                    );
                }
            }
        }
        if sh.view == View::Far {
            continue;
        }
        // 평탄 중앙부에 배수 이음과 얕은 점검판을 놓는다. 하부에 별개 함체를 겹치지 않는다.
        let surface = |x, z| [end * x, 4.347, -end * z];
        for s in SIDES {
            m.ring(IRON, STEEL_GREY, &surface, 0., -7.782 - s * 0.55, 1.491, 1.041, 0.064, 0.018);
            if sh.near() {
                let d = 7.782 + s * 0.55;
                for x in [-0.643, 0.643] {
                    m.box_(STEEL, STEEL_GREY, [x, 4.355, end * d], [0.058, 0.03, 0.138]);
                }
                for x in [-0.23, 0.23] {
                    m.rod(STEEL, STEEL_GREY, [x, 4.341, end * d], [x, 4.354, end * d], 0.137, 12., 0.119, true);
                }
            }
        }
        if sh.near() {
            for &j in &[1, 3, 4, 5] {
                let line = ends[j].iter().map(|[x, y, z]| [*x, *y + 0.005, *z]).collect::<Vec<_>>();
                m.tube(STEEL, STEEL_GREY, &line, 0.009, 5., false);
            }
            // 양끝 중앙의 적갈색 애자와 연결 케이블 뿌리. 인접 차체와 겹치지 않도록 여기서 끊는다.
            m.rod(IRON, RUST, [0., 4.29, end * 9.46], [0., 4.403, end * 9.46], 0.064, 8., 0.038, true);
            m.tube(
                RUBBERY,
                DIRT,
                &[[0., 4.386, end * 9.46], [0., 4.389, end * 9.583], [0., 4.325, end * 9.726]],
                0.017,
                6.,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silver_joins_stop_before_both_doors_and_all_window_cutouts() {
        for n in 1..=8 {
            let car = Coach(n);
            for s in SIDES {
                let sh = Shell::new(View::Near, RUNNING);
                body_joins(&sh.body, car, s);
                let g = sh.pack().body;
                assert_eq!(g.indices.len() / 3, if car.double() { 32 } else { 24 });
                let panes = windows(car, s);
                for q in g.vertices.chunks_exact(4) {
                    let lo = |i: usize| q.iter().map(|v| f64::from(v.position[i])).fold(f64::INFINITY, f64::min);
                    let hi = |i: usize| q.iter().map(|v| f64::from(v.position[i])).fold(f64::NEG_INFINITY, f64::max);
                    for door in car.doors() {
                        assert!(hi(2) < door - 0.514 || lo(2) > door + 0.514);
                    }
                    for &[z, y, w, h] in &panes {
                        assert!(hi(1) < y - h / 2. || lo(1) > y + h / 2. || hi(2) < z - w / 2. || lo(2) > z + w / 2.);
                    }
                    for v in q {
                        assert!(f64::from(v.normal[0]) * s > 0.);
                        assert!(f64::from(v.position[0]) * s < 1.568);
                    }
                }
            }
        }
        for s in SIDES {
            let sh = Shell::new(View::Near, RUNNING);
            leaf_header(&sh.body, s, 1.573, DOOR - 0.012);
            let g = sh.pack().body;
            assert_eq!(g.indices.len() / 3, 6);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!((1.573..1.575).contains(&(s * x)) && z.abs() < 0.462);
                assert!(y > 2.7135 && y < 3.15 && f64::from(v.normal[0]) * s > 0.);
            }
        }
    }

    #[test]
    fn double_crown_joins_the_central_arch_at_every_distance() {
        for p in CROWN.windows(2) {
            let [[a, y], [b, h]] = [p[0], p[1]];
            assert!(a < b && y >= h && y - h < (b - a) * 0.25);
        }
        for number in [4, 5] {
            for view in [View::Near, View::Mid, View::Far] {
                let sh = Shell::new(view, RUNNING);
                let car = Coach(number);
                double_ends(&sh, car);
                let g = sh.pack().body;
                let has = |p: V| g.vertices.iter().any(|v| (0..3).all(|k| (f64::from(v.position[k]) - p[k]).abs() < 1e-6));
                for end in SIDES {
                    for s in SIDES {
                        for &[y, x, _] in &NOSE[10..] {
                            assert!(has([s * x, y + DOME - ROOF, end * 5.68]));
                        }
                        assert!(has([s * HALF, BAND_Y[0], end * car.end()]));
                        assert!(has([s * 0.86, 4.245, end * car.end()]));
                    }
                }
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(x.abs() < 1.58 && y > 3.47 && y < 4.427);
                    assert!(z.abs() > 5.67 && z.abs() <= car.end());
                }
                assert!(g.indices.len() / 3 <= if view == View::Near { 2000 } else { 500 });
            }
        }
    }

    #[test]
    fn tapered_side_window_and_sign_keep_the_rear_edge() {
        let [z, y, w, h] = QUARTER;
        let (front, back) = (z - w * 0.5, z + w * 0.5);
        let (top, bottom) = (y + h * 0.5, y - h * 0.5);
        assert!((quarter_z(front, top) - quarter_z(front, bottom) - 0.121).abs() < 1e-9);
        assert!((quarter_z(back, top) - back).abs() < 1e-9);
        assert!(sign(0.24, 3.38, 0.041)[0] < sign(0.24, 3.15, 0.041)[0]);
        for s in SIDES {
            let sh = Shell::new(View::Near, RUNNING);
            quarter(&sh, s);
            let g = sh.pack().glass;
            assert!(!g.vertices.is_empty());
            for v in &g.vertices {
                let [x, h, d] = v.position.map(f64::from);
                assert!(f64::from(v.normal[0]) * s > 0.);
                assert!((x * s - HALF + 0.032).abs() < 1e-6);
                assert!(h > bottom && h < top && d > quarter_z(front, h) && d < back);
            }
        }
    }
}
