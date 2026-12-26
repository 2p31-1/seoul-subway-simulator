//! 곧은 통과선에서 승강장 선로가 갈라지는 역: 경의중앙선의 구리, 양정, 양평, 용문과 서해선의 원종. 기준 선형은
//! 승강장 선로라서, 그 점열과 통과선까지의 거리를 한 식으로 함께 만들어 통과선이 곧게 지나게 한다.
//! 표는 scripts/seoul/gyeongui-through.py가 OSM에서 만든다. 텅레일의 자리와 번수는 OSM의 선에 가장
//! 맞는 값(0.05~0.31 m)이다. 추정. 용문 상행은 승강장 섬 옆의 부본선이고, 그 안쪽의 상행 본선은 아직 없다.
//! 원종은 굴 안이라 두 통과선 사이를 재지 않고 역 사이의 간격을 그대로 쓴다.
use super::roads::lay;
use crate::course::{Course, Platform};
use crate::lines::{Line, mix, smoothstep};
use crate::seoul::network::{Legs, XY};
use crate::seoul::track_spacing::spacing;
use std::sync::LazyLock;

/// 역에서 하행 쪽으로 잰 거리와 그 자리의 값.
type Row = Vec<[f64; 2]>;
struct Place {
    code: String,
    name: String,
    /// 승강장 선로의 점. 하행이 달리는 차례다. 상행의 것은 없을 수 있다.
    roads: [Vec<XY>; 2],
    /// 하행과 상행의 [앞, 뒤] 텅레일.
    toes: [[f64; 2]; 2],
    /// 하행과 상행의 승강장 선로가 통과선에서 떨어진 거리.
    loops: [Row; 2],
    /// 두 통과선 사이. 없으면 역 사이의 간격이다.
    mains: Option<Row>,
}
static PLACES: LazyLock<Vec<Place>> = LazyLock::new(|| {
    let text = include_str!("../../data/gyeongui-through.txt");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    let pairs = |row: &str, mark: char| -> Vec<[f64; 2]> {
        row.split(' ').map(|p| p.split_once(mark).and_then(|(u, v)| Some([u.parse().ok()?, v.parse().ok()?])).expect("two numbers")).collect()
    };
    let place = |rows: &[&str]| {
        let find = |label: &str| rows.iter().find_map(|r| r.strip_prefix(label)?.strip_prefix(' '));
        let row = |label: &str| find(label).unwrap_or_else(|| panic!("no row {label}"));
        let (code, name) = row("@").split_once(' ').expect("a code and a name");
        let toes: Vec<f64> = row("toes").split(' ').map(|t| t.parse().expect("a distance")).collect();
        Place {
            code: code.into(),
            name: name.into(),
            roads: [pairs(row("down"), ','), find("up").map_or(vec![], |r| pairs(r, ','))],
            toes: [[toes[0], toes[1]], [toes[2], toes[3]]],
            loops: ["near", "far"].map(|k| pairs(row(k), ':')),
            mains: find("mains").map(|r| pairs(r, ':')),
        }
    };
    lines.chunk_by(|_, next| !next.starts_with('@')).map(place).collect()
});
/// 이웃한 네 점을 지나는 매끄러운 곡선. 표의 바깥은 끝의 값이다.
fn at(rows: &[[f64; 2]], u: f64) -> f64 {
    let last = rows.len() - 1;
    let i = rows.partition_point(|r| r[0] <= u);
    if i == 0 || i > last {
        return rows[i.min(last)][1];
    }
    let slope = |j: usize| {
        let (p, q) = (rows[j.saturating_sub(1)], rows[(j + 1).min(last)]);
        (q[1] - p[1]) / (q[0] - p[0])
    };
    let ([a, p], [b, q]) = (rows[i - 1], rows[i]);
    let (run, t) = (b - a, (u - a) / (b - a));
    let v = 1. - t;
    v * v * (1. + 2. * t) * p + t * t * (3. - 2. * t) * q + run * t * v * (v * slope(i - 1) - t * slope(i))
}
fn of(line: &Line, code: &str) -> Option<&'static Place> {
    PLACES.iter().filter(|_| line.shared && matches!(&*line.code, "Kc" | "Ki")).find(|p| p.code == code)
}
impl Place {
    fn reach(&self) -> f64 {
        self.toes.iter().flatten().fold(0., |a: f64, b| a.max(*b))
    }
}
/// 점열을 그대로 지켜야 하는, 역에서 잰 거리.
pub fn reach(line: &Line, code: &str) -> Option<f64> {
    of(line, code).map(|p| p.reach() + 15.)
}
/// 두 선로 사이와, 그 값을 얼마나 쓰는지. 텅레일을 지나면 잰 표로 옮겨 간다. 길이는 추정.
pub fn gap(c: &Course, s: &Platform, d: f64) -> Option<[f64; 2]> {
    let p = of(&c.line, &s.stop.code)?;
    let u = (d - s.d) * c.dir;
    let trust = 1. - smoothstep(0., 40., u.abs() - p.reach());
    let mains = || p.mains.as_ref().map_or_else(|| spacing(c, d), |row| at(row, u));
    (trust > 0.).then(|| [mains() + at(&p.loops[0], u) + at(&p.loops[1], u), trust])
}
/// 승강장 선로에서 통과선까지. `far`는 반대 방향의 것이다.
pub fn apart(c: &Course, s: &Platform, d: f64, far: bool) -> Option<f64> {
    let p = of(&c.line, &s.stop.code)?;
    Some(at(&p.loops[(far == (c.dir > 0.)) as usize], (d - s.d) * c.dir).max(0.))
}
/// 역에서 `side` 쪽의 텅레일까지.
pub fn toe(c: &Course, s: &Platform, side: f64, far: bool) -> Option<f64> {
    let p = of(&c.line, &s.stop.code)?;
    Some(p.toes[(far == (c.dir > 0.)) as usize][(side * c.dir > 0.) as usize])
}
/// 두 방향의 점열을 표의 승강장 선로로 바꾼다.
pub fn over(names: &[&str], forward: &mut Legs, back: &mut Legs) {
    for p in PLACES.iter() {
        let Some(i) = names.iter().position(|name| *name == p.name).filter(|i| *i > 0 && i + 1 < names.len()) else { continue };
        lay(forward, i, &p.roads[0]);
        let up: Vec<XY> = p.roads[1].iter().rev().copied().collect();
        if !up.is_empty() {
            lay(back, names.len() - 1 - i, &up);
        }
    }
}
/// `gap`의 값을 `own`과 섞는다.
pub fn blend(own: f64, [gap, trust]: [f64; 2]) -> f64 {
    mix(own, gap, trust)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 점열에서 표의 거리만큼 되돌아간 통과선은 어디에서도 반지름 500 m보다 급하게 굽지 않는다.
    #[test]
    fn the_through_roads_run_straight() {
        for p in PLACES.iter() {
            for (k, side) in [(0, 1.), (1, -1.)] {
                let line = &p.roads[k];
                if line.is_empty() {
                    continue;
                }
                let first = p.loops[k][0][0];
                let main: Vec<XY> = (1..line.len() - 1)
                    .map(|i| {
                        let ([a, b], [q, r]) = (line[i - 1], line[i + 1]);
                        let (dx, dz) = (q - a, r - b);
                        let (l, x) = (dx.hypot(dz), side * p.loops[k][i][1]);
                        assert!((p.loops[k][i][0] - first - 5. * i as f64).abs() < 0.01);
                        [line[i][0] - dz / l * x, line[i][1] + dx / l * x]
                    })
                    .collect();
                let worst = (6..main.len() - 6)
                    .map(|i| {
                        let ([a, b], [x, z], [q, r]) = (main[i - 6], main[i], main[i + 6]);
                        let turn = (r - z).atan2(q - x) - (z - b).atan2(x - a);
                        turn.sin().abs() / 30.
                    })
                    .fold(0., f64::max);
                assert!(worst < 1. / 500., "{} {k}: R {}", p.name, 1. / worst);
            }
        }
    }
    /// 텅레일에서 꺾이지 않고, 승강장 선로도 반지름 100 m보다 급하게 벌어지지 않는다.
    #[test]
    fn the_loops_leave_in_a_smooth_bend() {
        for p in PLACES.iter() {
            for (loops, toes) in p.loops.iter().zip(&p.toes) {
                let bend = loops.windows(3).map(|w| (w[0][1] - 2. * w[1][1] + w[2][1]).abs() / 25.).fold(0., f64::max);
                assert!(bend < 1. / 100., "{}: R {}", p.name, 1. / bend);
                // 텅레일 다음의 표 점(5 m 간격)까지는 곡선이 몇 mm 남는다.
                assert!(at(loops, -toes[0] - 10.) == 0. && at(loops, toes[1] + 10.) == 0.);
                assert!(at(loops, 105.) == at(loops, 0.) && at(loops, -105.) == at(loops, 0.));
            }
        }
    }
}
