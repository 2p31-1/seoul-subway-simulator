//! 산천 16호기와 SRT 303호기의 전두부, 집전기, 차간·출입문 접합.
use super::*;

// TFV-01·05에서 보이는 16호의 단일 와이퍼. 사진과 앞창 곡률에서 추정한 회전각이다.
pub(super) const SWEEP: f64 = 0.52;
pub(super) fn blade(s: f64, root: V, lift: f64) -> [V; 9] {
    let clearance = [0.007, 0.011, 0.014, 0.016, 0.016, 0.016, 0.016, 0.016, 0.016];
    std::array::from_fn(|i| {
        let p = off(s * 0.612, mix(2.49, 3.13, i as f64 / 8.), clearance[i] + lift);
        std::array::from_fn(|k| p[k] - root[k])
    })
}

/// 완전히 평평하게 접으면 보조봉과 가로틀·회전축이 겹친다. 접힘 한계는 실측 전 보수적인 자세 추정이다.
/// 세 관절을 같은 비율로 접어 습판을 수평에 둔다. 주행 상태의 양단 전개는 현재 가정이다.
pub(super) fn joint(p: V, angle: f64) -> (Matrix4, Motion) {
    let rotate = |angle| Motion::Turn([1., 0., 0.], angle);
    (rotate(angle * 0.55).at(still(p), 1.), rotate(angle * 0.45))
}

const SLOT: f64 = 0.48;
const SLOT_TOP: f64 = 0.53;
const INSIDE: f64 = 1.07;
/// 발판 위아래를 따로 만들어 겉판에 실제 틈을 둔다. 중·원경은 발판을 꺼내지 않는다.
pub(super) fn skirt(m: &CoachMesh, part: Finish, s: f64, stop: f64, door: f64) {
    let sides = [door - SLOT, door + SLOT];
    for span in [[-stop, sides[0]], [sides[1], stop]] {
        flank(m, part, s, [0.30, 3.48], &span, 0.);
    }
    for span in [[0.30, 0.48], [SLOT_TOP, 3.48]] {
        flank(m, part, s, span, &sides, 0.);
    }
    let border = |y: f64| {
        let a = s * width(y);
        let b = s * INSIDE;
        [[a, y, sides[0]], [b, y, sides[0]], [b, y, sides[1]], [a, y, sides[1]]]
    };
    let lo = border(0.48);
    let hi = border(SLOT_TOP);
    let shade = rgb(0x222327);
    // 양옆, 위아래에 접힌 판. 장비 상자가 막은 안쪽 끝은 두 번 덮지 않는다.
    for i in [0, 2] {
        let e = if s > 0. { i + 1 } else { i };
        let f = if s > 0. { i } else { i + 1 };
        // 양쪽의 장비함이 1.18m까지 막으므로 그 끝에서만 잇는다.
        let outer = |[x, y, z]: V| [s * x.abs().max(1.18), y, z];
        m.quad(IRON, shade, outer(lo[e]), outer(lo[f]), outer(hi[f]), outer(hi[e]), None, None, None);
    }
    let [a, b, c, d] = if s > 0. { lo } else { hi };
    m.quad(IRON, shade, a, b, c, d, None, None, None);
    let [a, b, c, d] = if s > 0. { hi } else { lo };
    m.quad(IRON, shade, d, c, b, a, None, None, None);
}

pub(super) fn equipment(m: &CoachMesh, a: f64, b: f64, door: f64) {
    // 수납 시 안끝 x=1.08보다 10mm 안쪽까지 후퇴시킨다.
    let box_at = |p: f64, q: f64, w: f64| m.box_(IRON, rgb(0x2b2c2d), [0., 0.58, (p + q) * 0.5], [w * 2., 0.52, q - p]);
    box_at(a, door - SLOT, 1.18);
    box_at(door - SLOT, door + SLOT, INSIDE);
    box_at(door + SLOT, b, 1.18);
}

// TFV-05의 문은 겉판보다 폭이 넓은 플러그도어다. 바깥 가장자리만 문틀을 덮고 두꺼운 부분은 개구 안에 둔다.
// 유리 670×1040mm는 3m 축거에서 환산한 사진 오차 범위에 들어가므로 기존 창과 이동량을 유지한다.
const PLUG: f64 = 0.55;
const LINING: f64 = 0.049;
const GLASS: f64 = 0.335;
fn opening(y: f64) -> f64 {
    let h = ((y - 2.08).abs() - (0.52 - 0.325)).max(0.);
    GLASS - 0.325 + js::sqrt((0.325 * 0.325 - h * h).max(0.))
}

pub(super) fn lining(m: &CoachMesh, s: f64, inside: f64) {
    let mid = Kind::Middle.door();
    let at = |y: f64, z: f64, out: f64| [s * (width(y) + out), y, mid + z];
    let face = |f, c, mut p: [V; 4]| {
        if s < 0. {
            p.reverse();
        }
        let [a, b, c1, d] = p;
        m.quad(f, c, a, b, c1, d, None, None, None);
    };
    let seal = rgb(0x242528);
    let plate = indoor(0.34);
    let rim = indoor(0.22);
    let mut ys = vec![0.70, 0.76, 1.56, 1.885, 2.275, 2.60, 3.155, 3.215];
    ys.extend(SECTION.iter().map(|p| p[0]).filter(|y| *y > 0.70 && *y < 3.215));
    for i in 1..=5 {
        let v = 0.325 * js::cos(i as f64 * js::PI / 12.);
        ys.extend([1.885 - v, 2.275 + v]);
    }
    ys.sort_by(f64::total_cmp);
    for pair in ys.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let plug = a >= 0.76 && b <= 3.155;
        let hole = a >= 1.56 && b <= 2.60;
        for d in SIDES {
            let edge = d * 0.62;
            let lateral = d * PLUG;
            let along = |f, c, u, t, v, r| {
                let mut p = [at(a, u, t), at(a, v, r), at(b, v, r), at(b, u, t)];
                if d < 0. {
                    p.reverse();
                }
                face(f, c, p);
            };
            along(RUBBERY, seal, edge, 0.002, edge, 0.006);
            along(RUBBERY, seal, lateral, 0.002, edge, 0.002);
            if plug {
                along(RUBBERY, seal, lateral, -LINING, lateral, 0.002);
            }
            if hole {
                let (u, v) = (opening(a) * d, opening(b) * d);
                let mut p = [at(a, u, -LINING), at(a, lateral, -LINING), at(b, lateral, -LINING), at(b, v, -LINING)];
                let mut q = [at(a, u, -0.008), at(a, u, -LINING), at(b, v, -LINING), at(b, v, -0.008)];
                if d < 0. {
                    p.reverse();
                    q.reverse();
                }
                face(plate, inside, p);
                face(rim, rgb(0x9da1a4), q);
            }
        }
        if !hole {
            let (out, f, c) = if plug { (-LINING, plate, inside) } else { (0.002, RUBBERY, seal) };
            face(f, c, [at(a, -PLUG, out), at(a, PLUG, out), at(b, PLUG, out), at(b, -PLUG, out)]);
        }
    }
    // 둥근 모서리 사이에도 남는 20mm 직선 창턱.
    for (y, w) in [(1.56, -0.010), (2.60, 0.010)] {
        face(rim, GREY, [at(y, -w, -0.008), at(y, w, -0.008), at(y, w, -LINING), at(y, -w, -LINING)]);
    }
    for (y, w, t, u) in [
        (0.70, 0.62, 0.002, 0.006),
        (3.215, -0.62, 0.002, 0.006),
        (0.76, PLUG, -LINING, 0.002),
        (3.155, -PLUG, -LINING, 0.002),
    ] {
        face(RUBBERY, seal, [at(y, -w, u), at(y, w, u), at(y, w, t), at(y, -w, t)]);
    }
}

// 코의 허리 아래는 위쪽과 다른 지수로 눌린 곡면이다. 치마의 뿌리와 개폐판의 아래 이음을 이 곡면에 맞춘다.
fn underside(x: f64, d: f64) -> f64 {
    let n = mix(2.2, 6., clamp(d / 3.2, 0., 1.));
    BELT + (curve(&LOW, d) - BELT) * js::pow((1. - js::pow(x.abs() / curve(&HALF, d), n)).max(0.), 1. / n)
}

fn panel(x: f64, y: f64) -> V {
    let d = if y >= BELT {
        depth(x, y)
    } else {
        let (mut a, mut b) = (0., 4.);
        for _ in 0..30 {
            let d = (a + b) * 0.5;
            if underside(x, d) > y {
                a = d;
            } else {
                b = d;
            }
        }
        b
    };
    [x, y, TIP + d - 0.003]
}

fn apron(m: &CoachMesh) {
    // 검은 고무 날 윗면과 외판 사이. 양쪽 끝의 높이가 달라 동일 단면을 밀어 내면 바깥이 뜬다.
    let edge = |back| {
        let row: Vec<_> = (-9..=9).map(|k| lip(k, 0.185, back)).collect();
        let upper: Vec<_> = row.iter().map(|&[x, _, z]| [x, underside(x, z - TIP) + 0.025, z]).collect();
        (row, upper)
    };
    let (a, b) = edge(0.02);
    let (c, d) = edge(0.12);
    m.loft(RUBBERY, DARK, &b, &a, false);
    m.loft(RUBBERY, DARK, &c, &d, false);
    m.quad(RUBBERY, DARK, a[0], c[0], d[0], b[0], None, None, None);
    m.quad(RUBBERY, DARK, c[18], a[18], b[18], d[18], None, None, None);
    for k in [-9, 9] {
        let mut cap = [lip(k, 0.185, 0.02), lip(k, 0.090, 0.05), lip(k, 0.085, 0.09), lip(k, 0.185, 0.12)];
        if k > 0 {
            cap.reverse();
        }
        let [a, b, c, d] = cap;
        m.quad(RUBBERY, DARK, a, b, c, d, None, None, None);
    }
    // 첫 단면은 반지름 20mm이다. 허리의 작은 면도 막는다.
    for s in SIDES {
        for pair in half_ring(0., s, 0., 12).windows(2) {
            let i = usize::from(s > 0.);
            m.tri(COATED, GREY, [0., BELT, TIP], pair[i], pair[1 - i]);
        }
    }
}

// TFV-01의 회색 연결기 덮개. 색이 바뀌는 선 위에 고무 이음과 양옆의 점검구를 따로 둔다.
fn cover(m: &CoachMesh) {
    let mut edge = Vec::new();
    for s in SIDES {
        for i in 0..20 {
            let y = 0.85 - s * 0.51 * js::cos(js::PI * i as f64 / 20.);
            let k = clamp((y - 0.75) / 0.20, 0., 1.);
            let r = mix(0.50, 0.40, k * k * (3. - 2. * k));
            let h = ((y - 0.85).abs() - (0.51 - r)).max(0.);
            let w = 0.86 - r + js::sqrt((r * r - h * h).max(0.));
            edge.push(panel(s * w, y));
        }
        let w = if s > 0. { 0.46 } else { 0.36 };
        for j in 0..12 {
            edge.push(panel(s * w * (1. - j as f64 / 6.), 0.85 + s * 0.51));
        }
        let hatch = [[1.36, 0.46], [1.86, 0.44], [1.85, 0.76], [1.50, 0.87]];
        let side = |d: f64, y: f64| {
            let n = mix(2.2, 6., clamp(d / 3.2, 0., 1.));
            let frac = (BELT - y) / (BELT - curve(&LOW, d));
            let x = curve(&HALF, d) * js::pow((1. - js::pow(frac, n)).max(0.), 1. / n);
            [s * (x + 0.003), y, TIP + d]
        };
        let seam = outline(&hatch, 5, side);
        m.tube(RUBBERY, FRAME, &seam, 0.005, 5., false);
        m.rod(STEEL, FRAME, side(1.73, 0.68), side(1.80, 0.68), 0.012, 6., 0.012, true);
    }
    edge.push(edge[0]);
    m.tube(RUBBERY, rgb(0x464749), &edge, 0.006, 5., false);
}

fn outline(p: &[UV], n: usize, at: impl Fn(f64, f64) -> V) -> Vec<V> {
    let mut out = Vec::with_capacity(n * p.len() + 1);
    for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
        for i in 0..n {
            let k = i as f64 / n as f64;
            out.push(at(mix(a[0], b[0], k), mix(a[1], b[1], k)));
        }
    }
    out.push(out[0]);
    out
}

pub(super) fn fittings(m: &CoachMesh, near: bool) {
    apron(m);
    if near {
        cover(m);
        for s in SIDES {
            intake(m, s);
            let pane = [[3.80, 2.49], [4.13, 2.55], [4.13, 2.98], [3.62, 2.76]];
            let seam = outline(&pane, 5, |d, y| flank_at(s, d, y, 0.004));
            m.tube(RUBBERY, DARK, &seam, 0.012, 6., false);
            let inner = outline(&pane, 5, |d, y| flank_at(s, d, y, -0.047));
            m.loft(RUBBERY, FRAME, &seam, &inner, false);
        }
        // 유리 윗단의 밝은 금속 물끊기. 실내에서는 전방 시야에 들지 않도록 패킹 위에만 둔다.
        let bead: Vec<_> = (0..=24)
            .map(|i| {
                let x = mix(-0.70, 0.70, i as f64 / 24.);
                off(x, 3.32 - 0.08 * x * x, 0.010)
            })
            .collect();
        m.tube(STEEL, SILVER, &bead, 0.004, 5., false);
    }
}

// 옆 흡기구 열 칸의 칸막이를 지붕의 곡면에 붙인다. 촘촘한 가로 살과 전두부의 원형 통풍구는
// 기존 도장 셰이더가 시야 거리별로 거르므로 같은 위치에 겹쳐 그리지 않는다.
fn intake(m: &CoachMesh, s: f64) {
    let at = |z: f64, y: f64, out: f64| flank_at(s, z, y, out);
    for i in 0..=10 {
        let d = 8.20 + 1.105 * i as f64;
        let row = |z: f64, out: f64| (0..=6).map(|k| at(z, 3.31 + 0.52 * k as f64 / 6., out)).collect::<Vec<_>>();
        let (a, b) = (d - s * 0.021, d + s * 0.021);
        let (lo, hi) = (row(a, 0.012), row(b, 0.012));
        m.loft(COATED, FRAME, &lo, &hi, false);
        m.loft(IRON, DARK, &row(a, -0.008), &lo, false);
        m.loft(IRON, DARK, &hi, &row(b, -0.008), false);
    }
    for y in [3.31, 3.83] {
        m.rod(STEEL, FRAME, at(8.18, y, 0.005), at(19.27, y, 0.005), 0.013, 6., 0.013, true);
    }
}

// 유리와 같은 투영면에 반사경을 파 넣는다. 중·원경에서는 불투명한 93번 암판보다 앞에 렌즈만 남긴다.
fn lens(m: &CoachMesh, near: bool, f: Finish, c: f64, at: impl Fn(f64, f64, f64) -> V) {
    let n = if near { 20 } else { 10 };
    let ring = |k: f64, out: f64| {
        (0..n)
            .map(|i| {
                let a = -2. * js::PI * i as f64 / n as f64;
                at(k * js::cos(a), k * js::sin(a), out)
            })
            .collect::<Vec<_>>()
    };
    let light = ring(0.81, if near { -0.075 } else { 0.017 });
    if near {
        let silver = ring(1., -0.057);
        m.loft(IRON, rgb(0x252628), &ring(1.13, -0.064), &silver, true);
        m.loft(finish(0.16, 0.9, 0., 0.), rgb(0xd8dade), &silver, &light, true);
    } else {
        m.loft(STEEL, SILVER, &ring(1., 0.014), &light, true);
    }
    let hub = at(0., 0., if near { -0.060 } else { 0.023 });
    for i in 0..n {
        m.tri(f, c, hub, light[i], light[(i + 1) % n]);
    }
}

const EYE: [UV; 4] = [[0.385, 1.40], [0.675, 1.385], [0.825, 1.955], [0.605, 1.800]];
pub(super) fn optics(m: &CoachMesh, near: bool, srt: bool) {
    let mut eye = EYE;
    if srt {
        eye[3][1] = 1.925;
    }
    for s in SIDES {
        if near {
            // 16호는 위로 갈수록 뾰족하고 303호는 윗변이 거의 수평이다.
            let edge = outline(&eye, 7, |x, y| panel(s * x, y));
            m.tube(RUBBERY, DARK, &edge, 0.008, 5., false);
            let back = outline(&eye, 7, |x, y| [s * x, y, TIP + depth(x, y) + 0.137]);
            let seal = outline(&eye, 7, |x, y| [s * x, y, TIP + depth(x, y) + 0.026]);
            m.loft(IRON, DARK, &seal, &back, false);
            let rows: Vec<Vec<_>> = (0..=7)
                .map(|i| {
                    let t = i as f64 / 7.;
                    (0..=7)
                        .map(|j| {
                            let u = j as f64 / 7.;
                            let uv = |k: usize| mix(mix(eye[0][k], eye[3][k], t), mix(eye[1][k], eye[2][k], t), u);
                            [s * uv(0), uv(1), TIP + depth(uv(0), uv(1)) + 0.137]
                        })
                        .collect()
                })
                .collect();
            skin(m, IRON, rgb(0x26292e), &rows, axis);
        }
        for (x, y, r, f, c) in [(0.592, 1.545, 0.088, FRONT, rgb(0xfff6e4)), (0.705, 1.795, 0.064, TAIL, rgb(0xff2416))] {
            lens(m, near, f, c, |u, v, out| {
                let (x, y) = (s * x + r * u, y + 0.80 * r * v);
                [x, y, TIP + depth(x, y) - out]
            });
        }
    }
    let crown = |u: f64, v: f64, out: f64| {
        let (x, d) = (u * 0.145, 3.70 + v * 0.235);
        [x, roof_at(x, d) + out, TIP + d]
    };
    // 이마등은 내벽(45번)이 유리 바로 뒤까지 올라오므로 옆 등보다 얕은 반사경을 쓴다.
    let lift = if near { 0.037 } else { 0. };
    lens(m, near, FRONT, rgb(0xfff6e4), |u, v, out| crown(u, v, out + lift));
    if near {
        let collar = |out: f64| {
            (0..24)
                .map(|i| {
                    let a = js::PI * i as f64 / 12.;
                    crown(1.14 * js::cos(a), 1.14 * js::sin(a), out)
                })
                .collect::<Vec<_>>()
        };
        m.loft(IRON, FRAME, &collar(-0.018), &collar(-0.045), true);
    }
}

pub(super) fn distant_fittings(m: &CoachMesh, wire: Option<f64>, srt: bool) {
    chin(m);
    fittings(m, false);
    optics(m, false, srt);
    if srt {
        sr_shell::nose(m, false);
    }
    let z = (REAR - TIP) * 0.5;
    for (y, w, h) in [(2.21, 2.32, 2.31), (3.59, 2.07, 0.58), (0.81, 0.43, 0.29)] {
        m.box_(RUBBERY, DARK, [0., y, z], [w, h, -TIP - REAR]);
    }
    // 중경의 세 움직이는 팔은 근경과 동일한 마디를 쓴다. 여기서는 애자와 고정틀만 만든다.
    let y = CROWN + 0.21;
    for s in SIDES {
        for d in SIDES {
            m.box_(COATED, rgb(0x6b3527), [s * 0.44, CROWN + 0.100, PANTO + d * 0.62], [0.096, 0.22, 0.096]);
        }
        m.box_(STEEL, FRAME, [s * 0.44, y, PANTO], [0.054, 0.054, 1.56]);
        m.box_(STEEL, FRAME, [0., y, PANTO + s * 0.62], [0.88, 0.054, 0.054]);
        m.box_(STEEL, FRAME, [s * 0.156, HINGE - 0.025, PANTO - 0.42], [0.058, 0.090, 0.132]);
    }
    m.box_(STEEL, FRAME, [0., HINGE - 0.066, PANTO - 0.42], [0.91, 0.055, 0.108]);
    let Some(wire) = wire else { return };
    // 원경의 한 장짜리 동력차에는 정지 자세를 구워 넣어 그리기 횟수를 유지한다.
    let base = [0., HINGE, PANTO - 0.42];
    let knee = [0., HINGE + KNEE, base[2] + js::sqrt(LOW_ARM * LOW_ARM - KNEE * KNEE)];
    let climb = HEAD - knee[1];
    let z = knee[2] - js::sqrt(HIGH_ARM * HIGH_ARM - climb * climb);
    let head = wire - 0.10;
    let [_, knee, _] = crate::train::collector::raised([base, knee, [0., HEAD, z]], head);
    let rod = |a, b, r| m.rod(STEEL, FRAME, a, b, r, 5., r, false);
    rod(base, knee, 0.045);
    for (cy, cz, w, r) in [(HINGE, base[2], 0.20, 0.045), (knee[1], knee[2], 0.09, 0.04), (head, z, 0.32, 0.017)] {
        rod([-w, cy, cz], [w, cy, cz], r);
    }
    for s in SIDES {
        rod([s * 0.05, knee[1], knee[2]], [s * 0.25, head, z], 0.022);
        let cz = z + s * 0.19;
        m.box_(STEEL, rgb(0x2e2d2c), [0., head + 0.082, cz], [1.04, 0.036, 0.036]);
        rod([s * 0.30, head + 0.012, z - 0.19], [s * 0.30, head + 0.012, z + 0.19], 0.013);
        for x in SIDES {
            rod([x * 0.30, head + 0.012, cz], [x * 0.30, head + 0.08, cz], 0.012);
            let q = |w, h| [x * w, head + h, cz];
            m.tube(
                STEEL,
                GREY,
                &[q(0.52, 0.082), q(0.68, 0.065), q(0.79, 0.), q(0.84, -0.1)],
                0.015,
                4.,
                false,
            );
        }
    }
    let start = if srt { sr_shell::PIVOT } else { 0.02 };
    for s in SIDES {
        if !srt && s < 0. {
            continue;
        }
        let w = blade(s, [0.; 3], 0.);
        m.tube(RUBBERY, DARK, &w, 0.010, 4., false);
        let root = front(if srt { s * start } else { 0. }, 2.25).0;
        let arm: Vec<_> = (0..=6)
            .map(|i| {
                if srt && i == 0 {
                    let axis = sr_shell::axis(s);
                    return std::array::from_fn(|j| root[j] + 0.048 * axis[j]);
                }
                let t = i as f64 / 6.;
                off(
                    s * (start + (0.60 - start) * t),
                    2.25 + 0.56 * t - 0.10 * js::sin(js::PI * t),
                    mix(0.050, 0.038, t),
                )
            })
            .collect();
        m.tube(IRON, DARK, &arm, 0.012, 4., false);
        rod(root, arm[0], 0.025);
        rod(arm[6], w[4], 0.014);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forehead_light_is_between_the_glass_and_the_cab_ceiling() {
        let m = mesh();
        optics(&m, true, false);
        let mut count = 0;
        for vertex in &m.take().body.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            if vertex.finish[3] == 2 && y > 3.20 {
                let inset = roof_at(x, z - TIP) - y;
                assert!((0.016..0.040).contains(&inset), "{inset}");
                count += 1;
            }
        }
        assert!(count >= 20);
    }

    #[test]
    fn blade_stays_above_the_outer_profile_and_inside_the_frame() {
        let (root, normal, _) = wiper(1., false);
        let wipe = Motion::Turn(normal, -SWEEP);
        let edge = blade(1., root, 0.);
        for i in 0..=32 {
            let e = wipe.at(still(root), i as f64 / 32.).elements;
            for pair in edge.windows(2) {
                for j in 0..=4 {
                    let [a, b, c] = along(pair[0], pair[1], j as f64 / 4.);
                    let [x, y, z]: V = std::array::from_fn(|k| a * e[k] + b * e[k + 4] + c * e[k + 8] + e[k + 12]);
                    let (p, n) = front(x, y);
                    // 기준은 바깥 곡면에 대한 날 중심이다. 실제 유리는 이보다 12~14 mm 안쪽이다.
                    let gap = (p[2] - z) * (-n[2]);
                    assert!((0.002..0.030).contains(&gap), "{i} {gap}");
                    assert!(x.abs() + 0.060 < 0.825 - 0.045 * (y - 2.20));
                    assert!(y > 2.36 + 0.02 * x * x && y < 3.26 - 0.08 * x * x);
                }
            }
        }
    }

    #[test]
    fn lower_skirt_and_cover_follow_both_halves_of_the_nose() {
        for k in -9..=9 {
            for back in [0.02, 0.12] {
                let [x, y, z] = lip(k, 0.185, back);
                assert!(underside(x, z - TIP) + 0.025 > y);
            }
        }
        for x in [-0.86, -0.40, 0., 0.40, 0.86] {
            for y in [0.34, 0.6, 0.85] {
                let d = panel(x, y)[2] - TIP + 0.003;
                assert!((underside(x, d) - y).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn plug_fits_the_corner_and_sill_on_both_series() {
        let r = 0.075;
        let corner = js::hypot(&[PLUG - (0.59 - r), 0.725 + r - 0.76]);
        assert!(r - corner > 0.020);
        assert!(width(0.76) - LINING > 1.407);
        assert!(width(3.01) - LINING > 1.365);
        assert!(width(3.155) - LINING > 1.28);
        assert!((opening(1.56) - 0.010).abs() < 1e-7);
        assert!((opening(2.08) - GLASS).abs() < 1e-7);
        for i in 1..=8 {
            for k in 0..2 {
                assert_eq!(RIG.rooms[i].floors[k + 4].x[k].abs(), 1.40);
                assert_eq!(ROOMS[i].floors[k + 4].x[k].abs(), 1.40);
                assert!(RIG.rooms[i].floors[k + 4].z[1] - RIG.rooms[i].floors[k + 4].z[0] > 2. * SLOT);
            }
        }
    }

    #[test]
    fn both_distant_power_car_variants_fit_the_middle_budget() {
        let n = |shape: &Shapes| shape.body.indices.len() / 3;
        let arms: usize = arms().iter().map(n).sum();
        let blade = n(&wiper(1., false).2);
        let middle = n(&power_mid(&LOOK)) + arms + blade;
        let far = n(&power_lod(&LOOK, true));
        assert!(middle < 9000 && far < middle, "{middle} {far}");
        assert_eq!(n(&step(1.)), 84);
    }
}
