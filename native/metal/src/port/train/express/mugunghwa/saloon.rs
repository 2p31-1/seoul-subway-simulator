//! 장대형 일반실. M18·19의 끝문과 창 사이 고리, M27·28의 짐과 발받침을 참조했다.
//! 통로를 위해 문은 벽 쪽에 열어 둔다. 수납 방향, 인방과 안내기 높이는 모형에 맞춘 값이다.
use super::*;
use crate::train::geometry::rounded;

const ENDS: [f64; 2] = [-7.716, 10.430];
const PANEL: f64 = rgb(0xe3dcc8);
const SHELF: f64 = 2.823;
const TIE: f64 = 2.251;
const LEAF: f64 = 0.8235;
const GLASS_Y: f64 = 2.544;

pub(super) fn detail(m: &CoachMesh, window: &CoachMesh, information: bool) {
    for end in ENDS {
        division(m, window, end, information);
    }
    for s in SIDES {
        for k in 0..9 {
            let z = FIRST + k as f64 * PITCH;
            curtains(m, s, z, k);
            if k < 8 {
                hook(m, s, z + PITCH / 2.);
            }
            // 두 자리마다 달린 선반 테의 작은 무지 표찰.
            for d in SIDES {
                let u = z + d * SEAT_PITCH / 2.;
                m.sheet(indoor(0.34), CAST, &side_at(s * 0.851), u - s * 0.073, 2.818, u + s * 0.073, 2.844, None);
            }
        }
        for row in 0..18 {
            seat_trim(m, s, FIRST - SEAT_PITCH / 2. + row as f64 * SEAT_PITCH);
        }
    }
}

fn division(m: &CoachMesh, window: &CoachMesh, end: f64, information: bool) {
    let f = -end.signum();
    let at = |x: f64, h: f64, d: f64| [x * f, h, end + f * d];
    let face = |d: f64| move |x, h| at(x, h, d);
    for s in SIDES {
        // 화장실 앞은 측벽 끝까지, 뒤쪽은 승강대의 가로 통로를 비워 둔다.
        let far = if f > 0. { -0.055 } else { -0.029 };
        m.box_(indoor(0.43), PANEL, at(s * 0.974, 2.151, (0.029 + far) / 2.), [1.139, 1.914, 0.029 - far]);
        m.box_(STEEL, GREY, at(s * 0.404, 2.145, 0.028), [0.020, 1.900, 0.035]);
    }
    m.box_(STEEL, GREY, at(0.405, 3.102, 0.060), [1.650, 0.012, 0.107]);
    m.box_(STEEL, CAST, at(LEAF, 3.084, 0.073), [0.288, 0.032, 0.034]);

    // 강판을 유리까지 덮지 않는다. 양쪽 금속면을 검은 고무와 둥근 유리 구멍까지 이었다.
    let profile = |y, w, h, r, d| {
        rounded(0., y, w, h, r, 3.)
            .into_iter()
            .map(|[x, h]| at(LEAF + x, h, d))
            .collect::<Vec<_>>()
    };
    let mut sections = Vec::new();
    for s in SIDES {
        let z = 0.070 + s * 0.018;
        let edge = profile(2.140, 0.807, 1.868, 0.009, z);
        let outer = profile(GLASS_Y, 0.555, 0.768, 0.115, z);
        let bead = profile(GLASS_Y, 0.543, 0.756, 0.109, z + s * 0.005);
        let bore = profile(GLASS_Y, 0.485, 0.698, 0.080, z);
        let join = |finish, color, a: &[V], b: &[V]| {
            if s > 0. {
                m.loft(finish, color, a, b, true)
            } else {
                m.loft(finish, color, b, a, true)
            }
        };
        join(indoor(0.40), GREY, &edge, &outer);
        join(STEEL, IVORY, &outer, &bead);
        join(RUBBERY, DARK, &bead, &bore);
        sections.push((edge, bore));
    }
    m.loft(STEEL, GREY, &sections[0].0, &sections[1].0, true);
    m.loft(RUBBERY, DARK, &sections[1].1, &sections[0].1, true);
    window.round(COATED, rgb(0x8e9eaa), &face(0.070), LEAF, GLASS_Y, 0.485, 0.698, 0.080, 3.);

    // 은색 손잡이와 상단의 짧은 여닫이 장치. 닫힌 자세의 그림을 그대로 쓰지 않는다.
    m.box_(STEEL, CAST, at(0.488, 2.101, 0.092), [0.047, 0.097, 0.016]);
    m.tube(
        STEEL,
        GREY,
        &[at(0.488, 2.101, 0.096), at(0.488, 2.101, 0.147), at(0.577, 2.101, 0.147)],
        0.015,
        6.,
        false,
    );
    m.rod(STEEL, GREY, at(0.574, 2.101, 0.147), at(0.613, 2.101, 0.147), 0.016, 6., 0.014, true);
    m.box_(STEEL, GREY, at(0.715, 3.021, 0.102), [0.209, 0.051, 0.035]);
    m.tube(
        STEEL,
        CAST,
        &[at(0.756, 3.034, 0.110), at(0.894, 3.063, 0.132), at(0.963, 3.086, 0.081)],
        0.008,
        5.,
        false,
    );

    // 중앙 보행 높이를 유지하도록 송풍구와 기존 노선 표시는 비어 있는 쪽 벽에 둔다.
    m.box_(indoor(0.34), CAST, at(-0.803, 2.954, 0.033), [0.618, 0.135, 0.018]);
    for i in 0..6 {
        let h = 2.904 + i as f64 * 0.019;
        m.sheet(indoor(0.22), DARK, &face(0.043), -1.090, h, -0.516, h + 0.011, None);
    }
    m.box_(indoor(0.29), DARK, at(-0.803, 2.654, 0.067), [0.596, 0.184, 0.081]);
    let sign = if information { finish(0.35, 0., 1.14, 4.) } else { RUBBERY };
    m.sheet(
        sign,
        if information { rgb(0x183f51) } else { DARK },
        &face(0.110),
        -1.075,
        2.580,
        -0.531,
        2.728,
        None,
    );
    m.sheet(
        sign,
        if information { rgb(0x8fc8dc) } else { DARK },
        &face(0.112),
        -1.026,
        2.648,
        -0.582,
        2.659,
        None,
    );
    for k in 0..7 {
        let x = -0.803 + (k as f64 - 3.) * 0.074;
        let c = if !information {
            DARK
        } else if k == 2 {
            rgb(0xfab148)
        } else {
            IVORY
        };
        let p = face(0.114);
        m.quad(
            sign,
            c,
            p(x - 0.018, 2.654),
            p(x, 2.636),
            p(x + 0.018, 2.654),
            p(x, 2.672),
            None,
            None,
            None,
        );
    }
}

fn curtains(m: &CoachMesh, s: f64, z: f64, k: usize) {
    for d in SIDES {
        let j = (k + (d > 0.) as usize + 2 * (s < 0.) as usize) % 4;
        let section = |h: f64, w: f64, offset: f64, base: f64| {
            [
                (-0.50, 0.048),
                (-0.49, 0.004),
                (-0.25, 0.024),
                (0., 0.),
                (0.25, 0.022),
                (0.49, 0.004),
                (0.50, 0.048),
            ]
            .map(|(u, x)| [s * (base + x), h, z + d * offset + s * w * u])
        };
        let top = section(2.777, 0.155 + j as f64 * 0.016, 0.759, 1.410);
        let mid = section(TIE, 0.057, 0.800, 1.416);
        let bottom = section(1.971, 0.114 + j as f64 * 0.010, 0.776, 1.439);
        let c = [rgb(0xb7a98e), rgb(0xb2aa93), rgb(0xb9b298), rgb(0xb4a889)][j];
        m.loft(indoor(0.43), c, &bottom, &mid, true);
        m.loft(indoor(0.43), c, &mid, &top, true);
    }
}

fn hook(m: &CoachMesh, s: f64, z: f64) {
    // 창 사이 270mm 기둥의 실내 면과 옷걸이. 외측 고무틀에는 닿지 않는다.
    m.box_(indoor(0.43), PANEL, [1.468 * s, 2.374, z], [0.056, 0.800, 0.270]);
    m.box_(STEEL, GREY, [1.433 * s, 2.535, z], [0.019, 0.106, 0.026]);
    m.tube(
        STEEL,
        GREY,
        &[[1.430 * s, 2.511, z], [1.387 * s, 2.511, z], [1.373 * s, 2.525, z], [1.373 * s, 2.547, z]],
        0.008,
        5.,
        false,
    );
}

fn seat_trim(m: &CoachMesh, s: f64, z: f64) {
    // 팔걸이 앞에서 갈색 상판이 아래로 감긴다.
    for u in [0.291, 0.8355, 1.381] {
        let edge = |a: f64| [(-0.252, 0.640), (-0.265, 0.636), (-0.266, 0.581), (-0.254, 0.578)].map(|(d, h)| [s * u + a, FLOOR + h, z + d]);
        let l = edge(-0.026);
        let r = edge(0.026);
        m.loft(indoor(0.42), CAST, &r, &l, false);
        m.quad(indoor(0.42), CAST, l[0], l[1], l[2], l[3], None, None, None);
        m.quad(indoor(0.42), CAST, r[3], r[2], r[1], r[0], None, None, None);
    }
    for u in SEAT_X {
        let x = s * u;
        for d in SIDES {
            let p = |w: f64, h: f64, t: f64| [x + w * d, FLOOR + h, z + 0.17 + (h - 0.4) * 0.27 + t];
            let mut clip = [
                p(0.163, 0.598, 0.081),
                p(0.183, 0.600, 0.080),
                p(0.183, 0.621, 0.080),
                p(0.163, 0.616, 0.081),
            ];
            if d < 0. {
                clip.reverse();
            }
            m.quad(STEEL, GREY, clip[0], clip[1], clip[2], clip[3], None, None, None);
        }
        // M28 발받침의 검은 고무에 얕은 가로 골. 기존 9각 봉 윗면의 두 모서리를 따른다.
        for i in 0..8 {
            let px = x + (i as f64 - 3.5) * 0.036;
            let rib = |a: f64, j: f64| {
                let t = j * js::PI * 2. / 9.;
                [px + a, FLOOR + 0.214 - 0.022 * t.sin(), z + 0.33 + 0.022 * t.cos()]
            };
            m.quad(
                indoor(0.41),
                CAST,
                rib(-0.003, 7.),
                rib(-0.003, 8.),
                rib(0.003, 8.),
                rib(0.003, 7.),
                None,
                None,
                None,
            );
        }
    }
}

// 여섯 객차가 공통 의자 메시를 쓰므로 짐과 결박 띠만 세 벌로 나눈다.
pub(super) fn variation(m: &CoachMesh, variant: usize) {
    for s in SIDES {
        for i in 0..9 {
            let z = FIRST + PITCH * i as f64;
            for d in SIDES {
                let c = [GREY, rgb(0x938773), rgb(0xb4b6a3)][(i + variant + (d * s > 0.) as usize) % 3];
                m.box_(indoor(0.37), c, [s * 1.439, TIE, z + d * 0.8], [0.055, 0.030, 0.075]);
            }
        }
        for i in 0..2 {
            let k = (i * 4 + variant * 2 + if s > 0. { 1 } else { 0 }) % 9;
            let z = FIRST + k as f64 * PITCH;
            let height = 0.176 + 0.016 * ((k + variant) % 3) as f64;
            let c = [rgb(0x55483f), rgb(0x324469), rgb(0x454744), rgb(0x745345)][(k + i) % 4];
            let y = SHELF - 0.001;
            m.housing(indoor(0.30), c, [1.123 * s, y + height / 2., z], [0.364, height, 0.535], 0.028, 'z', 1.);
            let strap = rounded(1.123 * s, y + height / 2., 0.368, height + 0.004, 0.030, 1.);
            let band = |d: f64| strap.iter().map(|&[x, h]| [x, h, z + d]).collect::<Vec<_>>();
            m.loft(indoor(0.35), DARK, &band(0.138), &band(0.168), true);
            let p = |x: f64, t: f64| [x * s, y + 0.109, z + t];
            m.tube(
                STEEL,
                DARK,
                &[p(0.947, -0.079), p(0.904, -0.079), p(0.904, 0.079), p(0.947, 0.079)],
                0.010,
                5.,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parked_doors_leave_the_centre_open_with_a_real_glass_aperture() {
        for end in ENDS {
            let sh = Shell::new(true);
            division(&sh.body, &sh.window, end, true);
            let g = sh.pack();
            for tri in g.body.indices.chunks_exact(3) {
                let p = [0, 1, 2].map(|i| g.body.vertices[tri[i] as usize].position.map(f64::from));
                assert!(
                    p.iter().all(|v| v[0] > 0.393) || p.iter().all(|v| v[0] < -0.393) || p.iter().all(|v| v[1] >= FLOOR + 1.900),
                    "통로 침범 {p:?}"
                );
            }
            assert_eq!(g.glass.indices.len() / 3, 14);
            let mut extent = [0_f64; 2];
            for v in &g.glass.vertices {
                let [x, y, z] = v.position.map(f64::from);
                let dx = (x.abs() - LEAF).abs();
                let dy = (y - GLASS_Y).abs();
                extent = [extent[0].max(dx), extent[1].max(dy)];
                assert!((z - end + 0.070 * end.signum()).abs() < 1e-5);
                // 개구 둘레마다 강판의 앞뒷면을 연결하는 고무틀이 붙어 있어야 한다.
                for d in [0.052, 0.088] {
                    assert!(g.body.vertices.iter().any(|p| {
                        let [u, h, t] = p.position.map(f64::from);
                        (u - x).abs() < 1e-5 && (h - y).abs() < 1e-5 && (t - end + d * end.signum()).abs() < 1e-5
                    }));
                }
            }
            assert!((extent[0] * 2. - 0.485).abs() < 1e-5 && (extent[1] * 2. - 0.698).abs() < 1e-5);
        }
    }

    #[test]
    fn luggage_stays_on_the_shelf_and_ties_match_the_nine_windows() {
        let mut seen = Vec::new();
        for variant in 0..3 {
            let sh = Shell::new(true);
            variation(&sh.body, variant);
            let g = sh.pack().body;
            assert!(g.indices.len() / 3 <= 1000);
            let mut ties = [false; 36];
            let mut bags = [false; 18];
            let mut contact = [false; 18];
            for v in &g.vertices {
                let [x, h, z] = v.position.map(f64::from);
                let k = ((z - FIRST) / PITCH).round() as usize;
                let dz = z - FIRST - k as f64 * PITCH;
                let cell = 2 * k + (x > 0.) as usize;
                if h < 2.6 {
                    assert!((h - TIE).abs() < 0.016 && (dz.abs() - 0.800).abs() < 0.038);
                    assert!((1.40..1.48).contains(&x.abs()));
                    ties[2 * cell + (dz > 0.) as usize] = true;
                } else {
                    assert!((0.889..1.311).contains(&x.abs()) && (SHELF - 0.004..3.045).contains(&h));
                    assert!(dz.abs() < 0.270);
                    bags[cell] = true;
                    contact[cell] |= h < SHELF;
                }
            }
            assert!(ties.into_iter().all(|v| v));
            assert_eq!(bags.iter().filter(|&&v| v).count(), 4);
            assert_eq!(bags, contact);
            assert!(!seen.contains(&bags));
            seen.push(bags);
        }
    }

    #[test]
    fn trim_clears_the_aisle_and_each_rows_neighbours() {
        for s in SIDES {
            let sh = Shell::new(true);
            seat_trim(&sh.body, s, 0.);
            let g = sh.pack().body;
            assert_eq!(g.indices.len() / 3, 70);
            for v in &g.vertices {
                let [x, y, z] = v.position.map(f64::from);
                assert!((0.258..1.435).contains(&(x * s)));
                assert!((0.18..0.65).contains(&(y - FLOOR)) && z.abs() < SEAT_PITCH / 2.);
            }
        }
    }

    #[test]
    fn room_information_has_an_independent_switch_and_a_fixed_budget() {
        for on in [true, false] {
            let sh = Shell::new(true);
            detail(&sh.body, &sh.window, on);
            let g = sh.pack();
            assert!((g.body.indices.len() + g.glass.indices.len()) / 3 < 6000);
            let lit = g.body.vertices.iter().filter(|v| v.finish[3] == 4 && v.finish[2] > 0).count();
            assert_eq!(lit, if on { 72 } else { 0 });
        }
    }
}
