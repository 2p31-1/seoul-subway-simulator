//! 2호선 신림~신대방의 깎인 자리: 두 선로 사이의 갈색 벽과 옹벽 위의 골판.
//! 기관사 쪽 영상 gPu-4oOsXZc 2091~2127초(신대방에서 신림으로)에서 보았다. 자리는 영상의 시간에서
//! 셈했고, 같은 셈으로 굴 어귀가 지도의 어귀와 30 m쯤 다르다. 골판의 높이, 두께, 칸은 추정이다.
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::way::{gap_at, interval};

/// 신림에서 신대방까지를 1로 본 몫. 벽은 신대방의 승강장을 나온 뒤에 시작해 옹벽 사이에서 끝난다.
const DIVIDER: [f64; 2] = [0.35, 0.81];
/// 굴 어귀에서 옹벽이 끝나고 방음벽이 시작하는 데까지.
const SHEETS: [f64; 2] = [0.2, 0.42];
/// 레일에서 벽의 위 끝까지. 2106초 화면에서 두 모서리의 기울기로 쟀다.
const TOP: f64 = 1.25;

fn part(c: &Course, [from, to]: [f64; 2]) -> Option<[f64; 2]> {
    if c.line.code != "K2" {
        return None;
    }
    let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let (sillim, sindaebang) = (at("신림")?, at("신대방")?);
    let d = |t: f64| sillim + (sindaebang - sillim) * t;
    Some([js::min(d(from), d(to)), js::max(d(from), d(to))])
}
/// 두 선로 사이의 매끈한 벽. 햇빛에서는 주황빛이 도는 갈색이고 위 모서리가 밝으며, 이음매는
/// 드문드문 있다(2100~2118초). 색과 이음매의 간격은 추정이다.
pub fn divider(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some([from, to]) = part(c, DIVIDER) else { return };
    let (a, z) = (js::max(a, from), js::min(z, to));
    if z - a < 0.1 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let line = [P(-0.06, -0.6), P(-0.06, TOP), P(0.06, TOP), P(0.06, -0.6)];
    b.sweep_with(Mat::PAINT, a, z, &line, 0x8c5a30, 2., 3.2, Sweep { shift: Some(&mid), ..Sweep::default() });
    let cap = [P(-0.07, TOP), P(-0.07, TOP + 0.03), P(0.07, TOP + 0.03), P(0.07, TOP)];
    b.sweep_with(Mat::PAINT, a, z, &cap, 0xb39b80, 2., 3.2, Sweep { shift: Some(&mid), ..Sweep::default() });
    interval(a, z, 8., &mut |d, _| b.box_(Mat::PAINT, d, mid(d), (TOP - 0.6) / 2., 0.15, TOP + 0.58, 0.08, 0x4a3220), 0.);
}
/// 옹벽 위에 골판이 서는가. 거기에는 난간 노릇을 하는 갓이 없다.
pub fn sheeted(c: &Course, d: f64, upper: f64) -> bool {
    upper > 0.3 && part(c, SHEETS).is_some_and(|[from, to]| (from..to).contains(&d))
}
/// `a`에서 `z`까지의 골판. `x`는 옹벽의 중심, `s`는 바깥쪽, `upper`는 옹벽의 위 끝이다.
pub fn sheets(b: &Batch, [a, z]: [f64; 2], x: f64, s: f64, upper: f64) {
    const TALL: f64 = 2.2;
    let (d, span) = ((a + z) / 2., z - a + 0.02);
    let mid = upper + TALL / 2.;
    b.box_(Mat::PAINT, d, x, mid, 0.05, TALL, span, 0x9a9d9b);
    interval(a, z, 0.4, &mut |d, _| b.box_(Mat::PAINT, d, x - s * 0.045, mid, 0.05, TALL, 0.2, 0xadb0ad), 0.2);
    interval(a, z, 2., &mut |d, _| b.box_(Mat::STEEL, d, x - s * 0.06, mid + 0.04, 0.14, TALL + 0.08, 0.12, 0x7b8080), 0.);
}
