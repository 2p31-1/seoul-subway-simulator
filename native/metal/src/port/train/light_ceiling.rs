//! 경전철 여섯 노선의 객실 천장과 손잡이 봉. 등의 모양과 자리, 환기 살, 천장 색을 노선마다 달리한다.
//! 치수는 사진의 비례에서 어림했다.
//! 우이신설 https://2427junction.com/61a-8ui05.jpg, 김포 61a-8gp13.jpg, 의정부 61a-8u105.jpg,
//! 용인 61a-8y109.jpg, 신림 61a-8sl08.jpg, 자기부상 61a-8i110.jpg
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::util::rgb;

const STEEL: f64 = rgb(0xc3c8ca);
const DARK: f64 = rgb(0x484b4e);

/// 길게 이어지는 등. 가운데의 가로 자리와 너비, 한 토막의 길이와 토막 사이, 벽 쪽으로 처지는 기울기.
struct Lamp {
    x: f64,
    w: f64,
    long: f64,
    gap: f64,
    tilt: f64,
    color: f64,
}
struct Ceiling {
    tone: f64,
    /// 가운데 판의 반 너비.
    half: f64,
    lamp: Option<Lamp>,
    /// 판을 따라 난 검은 홈들의 가로 자리.
    grooves: &'static [f64],
}

fn plan(code: &str) -> Option<Ceiling> {
    let lamp = |x, w, long, gap, tilt, color| Some(Lamp { x, w, long, gap, tilt, color });
    Some(match code {
        "Kl" => Ceiling {
            tone: rgb(0xbbbec1),
            half: 0.49,
            lamp: lamp(0.6, 0.19, 1.06, 0.035, 0., rgb(0xf8fbff)),
            grooves: &[0.255, 0.3, 0.345, 0.43],
        },
        "Km" => Ceiling {
            tone: rgb(0xd2cdc2),
            half: 0.45,
            lamp: lamp(0.56, 0.2, 1.5, 0.2, 0., rgb(0xf6faff)),
            grooves: &[0.31, 0.39],
        },
        "Kj" => Ceiling {
            tone: rgb(0xb9b4aa),
            half: 0.53,
            lamp: lamp(0.66, 0.26, 1., 0.05, 0.5, rgb(0xffe4b4)),
            grooves: &[],
        },
        "Kk" => Ceiling {
            tone: rgb(0xa3a5a7),
            half: 1.07,
            lamp: lamp(1.2, 0.23, 1.5, 0.04, 0.6, rgb(0xfff4df)),
            grooves: &[],
        },
        "Kn" => Ceiling {
            tone: rgb(0xe3e5e9),
            half: 0.5,
            lamp: lamp(0.57, 0.09, 2.3, 0.02, 0., rgb(0xf8fbff)),
            grooves: &[],
        },
        "Kp" => Ceiling { tone: rgb(0xbdbabf), half: 0.8, lamp: None, grooves: &[0.6, 0.66, 0.72] },
        _ => return None,
    })
}

/// 문과 문 사이에만 있는 손잡이 봉인가. 나머지 노선은 끝에서 끝까지 이어진다.
fn split(code: &str) -> bool {
    matches!(code, "Kl" | "Km" | "Kn")
}
/// 문 가운데에서 봉이 시작하는 자리까지.
fn door_gap(f: &TrainSpec) -> f64 {
    f.door_width / 2. + 0.14
}
/// 손잡이 봉이 있는 구간들.
pub fn rail_spans(f: &TrainSpec, [lead, end]: UV) -> Vec<UV> {
    if !split(&f.code) {
        return vec![[lead, end]];
    }
    let gap = door_gap(f);
    let from = std::iter::once(lead).chain(f.doors.iter().map(|z| z + gap));
    let to = f.doors.iter().map(|z| z - gap).chain([end]);
    from.zip(to).map(|(a, b)| [a, b]).filter(|[a, b]| b - a > 0.6).collect()
}
/// 문 둘레에서 손잡이를 비워 둘 거리.
pub fn strap_clearance(f: &TrainSpec) -> f64 {
    if split(&f.code) { door_gap(f) + 0.06 } else { 0.545 }
}

/// 긴 살이 나란한 환기구.
fn ribs(m: &CoachMesh, t: f64, half: f64, step: f64, from: f64, to: f64, base: f64, color: f64) {
    let [mid, long] = [(from + to) / 2., to - from];
    m.box_(RUBBER, base, [0., t - 0.013, mid], [2. * half, 0.004, long]);
    if !m.detailed {
        return;
    }
    let count = js::floor(half / step);
    for k in js::range_to(-count, count) {
        m.box_(RAIL, color, [k * step, t - 0.02, mid], [step * 0.42, 0.012, long]);
    }
}

/// `t`는 가운데 판의 높이, `ends`는 등이 있는 앞뒤 끝이다.
pub fn light_ceiling(m: &CoachMesh, f: &TrainSpec, t: f64, half: f64, ends: UV, mid: f64, len: f64) {
    let Some(v) = plan(&f.code) else { return };
    let [from, to] = ends;
    let long = to - from;
    m.box_(LINING, v.tone, [0., t, mid], [2. * v.half, 0.024, len - 0.1]);
    for s in SIDES {
        if let Some(l) = &v.lamp {
            let count = js::max(1., js::round((long + l.gap) / (l.long + l.gap)));
            let pitch = (long + l.gap) / count;
            let at = |u: f64, z: f64| [s * (l.x + u), t - 0.026 - l.tilt * (u + l.w / 2.), z];
            for k in js::range(0., count) {
                let a = from + k * pitch;
                let b = a + pitch - l.gap;
                m.sheet(LIGHT, l.color, &at, -l.w / 2., a, l.w / 2., b, None);
                if m.detailed {
                    for z in [a - 0.008, b + 0.008] {
                        m.rod(RAIL, STEEL, at(-l.w / 2., z), at(l.w / 2., z), 0.008, 6., 0.008, true);
                    }
                }
            }
            for u in SIDES {
                let edge = at(u * (l.w / 2. + 0.007), 0.);
                m.box_(RAIL, rgb(0xb0b4b6), [edge[0], edge[1] + 0.008, (from + to) / 2.], [0.014, 0.034, long]);
            }
        }
        for x in v.grooves {
            m.box_(RUBBER, DARK, [s * x, t - 0.012, mid], [0.007, 0.006, len - 0.13]);
        }
    }
    match &*f.code {
        // 가로 살이 든 검은 환기구가 토막토막 이어진다.
        "Kl" => {
            let count = js::max(1., js::round(long / 1.5));
            for k in js::range(0., count) {
                let z = mix(from, to, (k + 0.5) / count);
                m.box_(RUBBER, rgb(0x2f3235), [0., t - 0.013, z], [0.36, 0.006, 1.02]);
                if m.detailed {
                    for j in js::range(0., 26.) {
                        m.box_(RAIL, rgb(0x777b7e), [0., t - 0.02, z - 0.49 + j * 0.0392], [0.36, 0.012, 0.012]);
                    }
                }
            }
        }
        "Km" => ribs(m, t, 0.17, 0.034, from, to, rgb(0x8f8a80), v.tone),
        "Kj" => ribs(m, t, 0.2, 0.03, from, to, rgb(0x55524d), rgb(0xa9a59c)),
        "Kk" => {
            // 큰 환기구 둘과, 그 옆으로 세 줄씩 난 가는 틈.
            for z in [-0.27, 0.27].map(|k| k * long) {
                m.box_(RUBBER, rgb(0x3a3c3e), [0., t - 0.013, z], [0.66, 0.006, 1.4]);
                if m.detailed {
                    for j in js::range_to(-12., 12.) {
                        m.box_(RAIL, rgb(0x707376), [j * 0.026, t - 0.019, z], [0.009, 0.012, 1.4]);
                    }
                }
            }
            for s in SIDES {
                for z in [-0.4, -0.13, 0.13, 0.4].map(|k| k * long) {
                    for j in js::range(0., 3.) {
                        m.box_(RUBBER, DARK, [s * (0.63 + j * 0.05), t - 0.012, z], [0.016, 0.006, 1.3]);
                    }
                }
            }
        }
        "Kn" => {
            // 가운데를 따라 이어지는 푸른 판. https://2427junction.com/61a-8sl08.jpg
            m.box_(PAINT, rgb(0x2c4f8f), [0., t - 0.006, mid], [0.56, 0.026, len - 0.1]);
            let count = js::max(1., js::round(long / 2.2));
            for k in js::range(0., count) {
                let z = mix(from, to, (k + 0.5) / count);
                m.box_(RUBBER, rgb(0x1e2f55), [0., t - 0.02, z], [0.26, 0.006, 0.3]);
                if m.detailed {
                    for j in js::range(0., 8.) {
                        m.box_(RAIL, rgb(0x3f61a0), [0., t - 0.026, z - 0.13 + j * 0.037], [0.26, 0.01, 0.014]);
                    }
                }
            }
        }
        "Kp" => {
            // 두 줄로 박힌 둥근 등과, 옆창 위의 짧은 등.
            let count = js::max(1., js::round(long / 0.62));
            let head = half - 0.3;
            for s in SIDES {
                for k in js::range(0., count) {
                    let at = |y: f64| [s * 0.3, t - y, mix(from, to, (k + 0.5) / count)];
                    m.rod(RAIL, STEEL, at(0.017), at(0.01), 0.068, 16., 0.068, true);
                    m.rod(LIGHT, rgb(0xfffdf8), at(0.02), at(0.016), 0.054, 16., 0.054, true);
                }
                let count = js::max(1., js::round(long / 1.6));
                for k in js::range(0., count) {
                    m.box_(LIGHT, rgb(0xf6faff), [s * head, t - 0.035, mix(from, to, (k + 0.5) / count)], [0.07, 0.02, long / count - 0.25]);
                }
            }
        }
        _ => {}
    }
    if !m.detailed {
        return;
    }
    // 연기 감지기.
    let x = if f.code == "Kp" || f.code == "Kk" { 0.45 } else { 0. };
    let count = js::max(1., js::round(long / 4.4));
    for k in js::range(0., count) {
        let at = |y: f64| [x, t - y, mix(from, to, (k + 0.25) / count)];
        m.rod(LINING, rgb(0xe3e4e2), at(0.06), at(0.014), 0.062, 14., 0.066, true);
        m.rod(RUBBER, rgb(0x272d30), at(0.082), at(0.058), 0.032, 12., 0.045, true);
    }
}

/// 좌석 끝에서 머리 위 봉까지 휘어 오르는 기둥. 벽에서 잰 깊이와 바닥에서 잰 높이다.
pub fn end_pole(from: UV, to: UV) -> Vec<UV> {
    js::range_to(0., 12.).map(|i| [mix(from[0], to[0], js::pow(i / 12., 2.2)), mix(from[1], to[1], i / 12.)]).collect()
}

/// 김포와 신림의 흰 좌석 옆판. 벽에서 잰 깊이와 바닥에서 잰 높이다.
pub const SEAT_END: [UV; 13] = [
    [0.12, 0.15],
    [0.34, 0.155],
    [0.48, 0.19],
    [0.58, 0.27],
    [0.63, 0.38],
    [0.645, 0.5],
    [0.625, 0.575],
    [0.57, 0.615],
    [0.45, 0.635],
    [0.32, 0.655],
    [0.23, 0.7],
    [0.17, 0.77],
    [0.12, 0.8],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;

    #[test]
    fn rails_leave_the_doors_free() {
        for code in ["Kl", "Km", "Kn"] {
            let f = get_train_spec(code, None);
            let ends = [1.1 - f.length / 2., f.length / 2. - 0.3];
            let spans = rail_spans(&f, ends);
            assert!(spans.len() >= f.doors.len() - 1, "{code}: {spans:?}");
            for [a, b] in spans {
                assert!(a >= ends[0] && b <= ends[1] && a < b);
                assert!(f.doors.iter().all(|z| b <= z - f.door_width / 2. || a >= z + f.door_width / 2.), "{code}: {a}..{b}");
            }
        }
        let f = get_train_spec("Kp", None);
        assert_eq!(rail_spans(&f, [-5., 5.]), [[-5., 5.]]);
    }
}
