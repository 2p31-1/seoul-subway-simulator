//! 땅 위로 드러난 굴을 찾는다. 굴 천장을 4 m마다 좌우와 가운데의 땅 높이와 견주고,
//! 땅보다 높으면 굴 덮개(`tunnel_cover`)가 그 위를 가리는지 본다. 굴 안의 레일을 땅이
//! 덮는 곳도 찾는다. 굴 어귀 앞 `FRONT`까지의 열린 선로도 같은 눈으로 본다.
use super::{Built, Runs, land, lines};
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Surface;
use seoul_port::scene::mountain_tunnel::mountain_section;
use seoul_port::scene::tunnel_cover::tunnel_cover;
use seoul_port::scene::way::{gap_at, is_tube, proportions, side_roads};
use std::collections::HashSet;

const STEP: f64 = 4.;
/// 어귀 앞에서 흙이 흘러내려 레일을 덮는지 보는 거리.
const FRONT: f64 = 120.;
/// 산과 언덕을 지나는 굴이 있는 노선. 시험은 이 모두를 본다.
const HILLS: [&str; 12] = ["K1", "Kd", "Kc", "Kf", "KfG", "Kh", "Ki", "K3", "K4", "K7", "Ke", "K2"];

#[derive(Debug, Default)]
struct Found {
    above: f64,
    covered: f64,
    /// Behind the banks of mountain portals, which reach 240 m in.
    mountain: f64,
    exposed: f64,
    buried: f64,
    /// 어귀 앞의 열린 선로를 땅이 덮는 길이.
    front: f64,
}

// 백운(네 선로 굴), 녹천, 분당선의 중랑천과 한강 밑.
#[test]
fn bores_are_covered_outside_and_free_of_earth_inside() {
    let kit = Surfaces::open();
    let mut seen = [HashSet::new(), HashSet::new()];
    let mut sum = Found::default();
    let runs = lines(&HILLS).into_iter().flat_map(|key| [(key.clone(), 1.), (key, -1.)]);
    for (key, dir) in runs {
        let (c, land) = land(&key, dir);
        let seen = &mut seen[usize::from(dir < 0.)];
        let dim = proportions(&c);
        let mouths: Vec<f64> = c.track.zones.windows(2).filter(|z| z[0][1] != z[1][1]).map(|z| z[1][0]).collect();
        let (mut out, mut runs) = (Found::default(), Runs::default());
        let mut section: Option<(f64, Built)> = None;
        for d in (0..).map(|i| f64::from(i) * STEP).take_while(|d| *d < c.length) {
            if !c.tunnel(d) {
                if mouths.iter().any(|m| (m - d).abs() < FRONT) {
                    let (p, sign) = (c.frame(d), c.layout_sign(d));
                    let roads = [0., gap_at(&c, d)].into_iter().chain(side_roads(&c, d));
                    let high = roads.flat_map(|o| [-1.3, 0., 1.3].map(|q| o + q)).filter_map(|q| {
                        let x = p.onto(q * sign);
                        let (x, z) = (p.x - p.dz * x, p.z + p.dx * x);
                        let ground = land.ground(x, z) - p.y;
                        // 열차 자리(7.32 m)보다 높은 땅은 지붕 위의 흙이다(한양대). 흘러내린 비탈이라면
                        // 어딘가에서 그 밑을 지난다.
                        ((0.1..7.32).contains(&ground) && !land.surface.open(x, z)).then_some(ground)
                    });
                    if let Some(high) = high.reduce(f64::max) {
                        out.front += STEP;
                        runs.note("front", d, high, STEP * 2.);
                    }
                }
                continue;
            }
            let (p, sign, tube) = (c.frame(d), c.layout_sign(d), is_tube(&c, d));
            let gap = if tube { 0. } else { gap_at(&c, d) };
            if !seen.insert(((p.x / 6.).round() as i64, (p.z / 6.).round() as i64)) {
                continue;
            }
            let at = |across: f64| {
                let x = p.onto(across * sign);
                (p.x - p.dz * x, p.z + p.dx * x)
            };
            let level = |across: f64| {
                let (x, z) = at(across);
                land.ground(x, z) - p.y
            };
            let (lining, w) = if tube { (dim.tube_r + dim.cy, dim.tube_r * 0.7) } else { (dim.roof, dim.side) };
            let top = lining + 0.3;
            // Ground over the rails of any road in the same bore.
            let mut roads = vec![0.];
            if !tube {
                roads.push(gap);
                roads.extend(side_roads(&c, d));
            }
            let deep = roads.iter().flat_map(|o| [-1.3, 0., 1.3].map(|q| o + q)).filter(|q| {
                let (x, z) = at(*q);
                let ground = level(*q);
                ground > 0.1 && ground < lining - 0.8 && !land.surface.open(x, z)
            });
            if let Some(deep) = deep.map(level).reduce(f64::max) {
                out.buried += STEP;
                runs.note("buried", d, deep, STEP * 2.);
            }
            let over = [-w, gap / 2., gap + w].map(|q| top - level(q)).into_iter().fold(f64::NEG_INFINITY, f64::max);
            if over <= 0.05 {
                continue;
            }
            out.above += STEP;
            let mouth = mouths.iter().map(|m| (m - d).abs()).fold(f64::INFINITY, f64::min);
            if mountain_section(&c, d) && mouth < 240. {
                out.mountain += STEP;
                continue;
            }
            let from = (d / 60.).floor() * 60.;
            if section.as_ref().is_none_or(|s| s.0 != from) {
                let to = c.length.min(from + 60.);
                let b = Batch::new(&c, &kit, "");
                let inner = mouths.iter().copied().filter(|m| *m > from && *m < to);
                let cuts: Vec<f64> = [from].into_iter().chain(inner).chain([to]).collect();
                for w in cuts.windows(2) {
                    let mid = (w[0] + w[1]) / 2.;
                    if c.tunnel(mid) {
                        tunnel_cover(&b, w[0], w[1], is_tube(&c, mid), &|_| 0., &|d| gap_at(&c, d));
                    }
                }
                section = Some((from, Built::new(&b.finish())));
            }
            // The halls of stations are drawn elsewhere, without a roof outside.
            let st = c.nearest(d);
            let hall = !st.absent && (st.d - d).abs() < st.half;
            // The roof may begin or end right here.
            let built = &section.as_ref().unwrap().1;
            let roof = [built.at(&c, d - 0.1), built.at(&c, d + 0.1)].concat();
            let roof = roof.iter().filter(|s| s[0][0] <= gap / 2. && s[1][0] >= gap / 2.).map(|s| s[0][1].min(s[1][1]));
            if !hall && roof.fold(f64::NEG_INFINITY, f64::max) >= top - 0.03 {
                out.covered += STEP;
                continue;
            }
            out.exposed += STEP;
            runs.note("exposed", d, over, STEP * 2.);
        }
        println!("{key} {dir} {out:.1?}");
        runs.list(&key, &c, STEP);
        for (sum, one) in [
            (&mut sum.above, out.above),
            (&mut sum.covered, out.covered),
            (&mut sum.mountain, out.mountain),
            (&mut sum.exposed, out.exposed),
            (&mut sum.buried, out.buried),
            (&mut sum.front, out.front),
        ] {
            *sum += one;
        }
    }
    println!("{sum:.1?}");
    assert_eq!((sum.exposed, sum.buried, sum.front), (0., 0., 0.));
    assert!(std::env::var_os("PLACES").is_some() || sum.covered > 1000.);
}
