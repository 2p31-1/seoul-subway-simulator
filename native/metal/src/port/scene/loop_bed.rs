//! 역 밖의 땅 위에서 본선과 부본선 사이의 자갈. 노반의 슬래브는 선로마다 따로 깔려, 사이가 벌어지면
//! 슬래브의 옆면이 드러난 도랑이 된다. 병점 남쪽의 운전실 영상(ABSAeSrvsG8 2370~2382초)에서는 나란한
//! 네 선로가 턱도 도랑도 없는 한 노반 위에 있다. 경춘선 청평과 대성리의 영상(xd6NO3G6Lh8 1365~1389초,
//! 1554~1566초)에서는 분기기의 목이 모두 자갈이고, 부본선이 멀어지면 본선 쪽의 좁은 콘크리트 홈통 너머가
//! 마른 흙과 성긴 풀이다. 두 노선의 다른 역에도 그렇다고 본 것과 치수는 추정이다.
use super::geometry::{Batch, P, Sweep, random};
use super::mapped_roads::mapped_axes;
use super::open_bank::parting_at;
use super::platform_bed::{TOP, UNDER, across, lay, roads};
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::turnout::platform_end;
use super::verge::grass_clump;
use super::way::interval;
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, mat};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

/// 이보다 멀면 저마다의 노반으로 본다(추정).
const WIDEST: f64 = 15.;
/// 선로 중심에서 자갈이 끝나고 흙이 시작하는 자리와, 흙의 높이.
const SHOULDER: f64 = 3.1;
const SOIL: f64 = -0.32;
/// 홈통을 두는 가장 좁은 틈.
const CHANNEL: f64 = 7.6;
/// 마른 흙의 색(sRGB)과 얼룩의 세기. 영상(xd6NO3G6Lh8 1380초)의 흙은 붉은빛과 녹색의 비가 1.26~1.39, 푸른빛과
/// 녹색의 비가 0.68~0.70이고, 밝기는 자갈의 0.6~0.9다(빛의 세기로 잼). 앱의 햇빛이 더하는 붉은 기를 뺐다.
/// 풀 그림에 색을 입히면 마른 풀 얼룩이 분홍으로 떠서 그림을 따로 둔다. 얼룩의 세기는 추정이다.
const EARTH: [f64; 3] = [89., 83., 69.];
const PATCHES: f64 = 20.;
const GRAIN: f64 = 40.;
const SIZE: usize = 256;
pub(super) const DRY_SOIL: Mat = mat("dry-soil");
fn soil_texels() -> Vec<u8> {
    let rng = random(9241.);
    let octave = |cells: usize| {
        let values: Vec<f64> = (0..cells * cells).map(|_| rng.next() - 0.5).collect();
        move |col: usize, row: usize| {
            let at = |x: usize, y: usize| values[(y % cells) * cells + x % cells];
            let (u, v) = ((col * cells) as f64 / SIZE as f64, (row * cells) as f64 / SIZE as f64);
            let (x, y) = (js::floor(u), js::floor(v));
            let (f, g) = (smoothstep(0., 1., u - x), smoothstep(0., 1., v - y));
            let (x, y) = (x as usize, y as usize);
            mix(mix(at(x, y), at(x + 1, y), f), mix(at(x, y + 1), at(x + 1, y + 1), f), g)
        }
    };
    let (broad, fine) = (octave(5), octave(37));
    let mut texels = Vec::with_capacity(SIZE * SIZE * 4);
    for row in 0..SIZE {
        for col in 0..SIZE {
            // 세 색을 같은 비로 밝히고 어둡게 해, 어느 얼룩에서도 빛깔이 같다.
            let light = 1. + (PATCHES * (broad(col, row) + 0.6 * fine(col, row)) + GRAIN * (rng.next() - 0.5)) / EARTH[1];
            texels.extend(EARTH.map(|v| js::to_int32(v * light) as u8));
            texels.push(255);
        }
    }
    texels
}
static SOIL_LOOK: LazyLock<Material> = LazyLock::new(|| {
    let map = Texture {
        srgb: true,
        mipmaps: true,
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        ..Texture::pixels(soil_texels(), SIZE as u32, SIZE as u32, Format::Rgba8).repeating()
    };
    Material { map: Some(Arc::new(map)), roughness: 1., ..Material::standard() }
});
fn dry_soil(b: &Batch) -> Mat {
    if !b.kit.has(DRY_SOIL) {
        b.kit.set("dry-soil", SOIL_LOOK.clone());
    }
    DRY_SOIL
}
/// 분기기에서는 간격이 빨리 좁아진다. 긴 칸을 통째로 재면 좁은 끝 때문에 넓은 쪽까지 비므로 나누어 깐다.
const STEP: f64 = 4.;

/// 땅 위에서 4호선의 틈에는 풀이 있다(w82nya1_t0c 0초). 고가에서는 상판이 드러나므로 4호선에도 깐다.
fn shares(c: &Course, deck: bool) -> bool {
    deck && c.line.code.starts_with("K4") || ["K1", "Kc", "Kd", "Kf", "Kh", "Ki"].iter().any(|k| c.line.code.starts_with(k))
}
/// 틈의 가운데가 흙인 노선. 경춘선의 영상에서 보았고 경의중앙선은 추정이다. 다른 노선은 자갈만 깐다.
fn earthen(c: &Course) -> bool {
    ["Kc", "Kf"].iter().any(|k| c.line.code.starts_with(k))
}
/// 자갈을 깔 이웃한 두 선로(`roads`의 번호). `near`는 그 둘레의 다른 노선이다.
fn pairs(c: &Course, a: f64, z: f64, near: &[Neighbour], deck: bool) -> Vec<[usize; 2]> {
    let mid = (a + z) / 2.;
    if !shares(c, deck) || mapped_axes(c, mid).next().is_some() {
        return vec![];
    }
    let at = [a, mid, z];
    let ends = at.map(|d| roads(c, &[], d));
    if ends.iter().any(|r| r.len() != ends[1].len()) {
        return vec![];
    }
    let order = across(&ends[1]);
    let level = |p: &[usize]| {
        ends.iter().zip(at).all(|(r, d)| {
            let ([l, low], [x, high]) = (r[p[0]], r[p[1]]);
            // 사이에서 내려가거나 올라가는 다른 노선의 길은 덮지 않는다.
            let crossed = near.iter().any(|n| (l..x).contains(&n.axis(c, d)) && js::abs(n.rise(c, d) - low) > 0.3);
            x - l > 2. * UNDER + 0.1 && x - l < WIDEST && js::abs(high - low) < 0.3 && !crossed
        })
    };
    // 오목천에서 사리까지는 두 본선 사이가 모두 자갈이고 `gap_floor`가 깐다. 4호선 고가의 두 본선 사이는 판이 닫는다.
    let mains = |p: &[usize]| (parting_at(c, mid) || c.line.code.starts_with("K4")) && p[0].max(p[1]) == 1;
    order.windows(2).filter(|p| level(p) && !mains(p)).map(|p| [p[0], p[1]]).collect()
}
/// 승강장의 바닥은 역이 깐다. 고가(`deck`)에는 흙과 풀 없이 자갈만 깐다. 고가의 사진은 찾지 못했다(추정).
pub fn loop_bed(b: &Batch, a: f64, z: f64, deck: bool) {
    let c = &*b.course;
    let st = c.nearest((a + z) / 2.);
    let (mut a, mut z) = (a, z);
    if !st.absent {
        let [from, to] = [-1., 1.].map(|side| platform_end(c, st, side));
        if a < from { z = js::min(z, from) } else { a = js::max(a, to) }
    }
    if z - a < 0.1 {
        return;
    }
    let near = neighbour_roads(c, a, z);
    for [a, z] in pieces(a, z) {
        for pair in pairs(c, a, z, &near, deck) {
            lay(b, a, z, &[], pair, [UNDER, TOP]);
            if !deck && earthen(c) {
                soil(b, a, z, pair, &near);
            }
        }
    }
}
/// 땅 위에서 이 자갈이 `x`에 깔리면 그 높이.
pub(super) fn bed_at(c: &Course, d: f64, x: f64) -> Option<f64> {
    const PART: f64 = 0.1;
    let (a, z) = (d - PART, d + PART);
    pairs(c, a, z, &neighbour_roads(c, a, z), false).into_iter().find_map(|[i, j]| {
        let r = roads(c, &[], d);
        let ([l, low], [r, high]) = (r[i], r[j]);
        (x > l + UNDER && x < r - UNDER).then(|| TOP + low + (high - low) * (x - l - UNDER) / (r - l - 2. * UNDER))
    })
}
fn pieces(a: f64, z: f64) -> impl Iterator<Item = [f64; 2]> {
    let count = js::max(1., js::ceil((z - a) / STEP - 1e-9)) as usize;
    let at = move |i: usize| if i == count { z } else { a + (z - a) * i as f64 / count as f64 };
    (0..count).map(move |i| [at(i), at(i + 1)])
}
/// 멀어진 두 선로 사이의 흙과 풀, 본선 쪽 가장자리의 홈통.
fn soil(b: &Batch, a: f64, z: f64, [i, j]: [usize; 2], near: &[Neighbour]) {
    let c = &*b.course;
    let at = |d: f64| {
        let r = roads(c, &[], d);
        [r[i], r[j]]
    };
    let mid = (a + z) / 2.;
    let room = |d: f64| {
        let [l, r] = at(d);
        r[0] - l[0] - 2. * SHOULDER
    };
    let [l, r] = at(mid);
    if js::min(room(a), room(z)) < 0.05 || near.iter().any(|n| (l[0]..r[0]).contains(&n.axis(c, mid))) {
        return;
    }
    let centre = |d: f64| {
        let [l, r] = at(d);
        (l[0] + r[0]) / 2.
    };
    let height = |d: f64| {
        let [l, r] = at(d);
        (l[1] + r[1]) / 2.
    };
    let lift = |d: f64, _: f64, y: f64| y + height(d);
    // 무늬는 늘이기 전의 너비로 깔린다.
    let own = room(mid) / 2.;
    let form = Sweep { shift: Some(&centre), stretch: Some(&|d| room(d) / 2. / own), height: Some(&lift), ..Sweep::default() };
    b.sweep_with(dry_soil(b), a, z, &[P(-own, SOIL), P(own, SOIL)], 0xffffff, 4., 2., form);
    let rng = random(js::round(a * 13.) + i as f64 * 7. + j as f64 * 31.);
    interval(
        a,
        z,
        0.4,
        &mut |d, _| {
            // 풀은 무더기로 나고, 폭이 0.8 m까지 퍼진다.
            let patch = 0.45 + 0.35 * js::sin(d * 0.21) + 0.2 * js::sin(d * 0.067 + 1.);
            let free = room(d) / 2. - 0.3;
            if free > 0. && rng.next() < patch {
                let x = centre(d) + (2. * rng.next() - 1.) * free;
                grass_clump(b, d, x, SOIL + height(d), 0.07 + 0.2 * rng.next(), &rng);
            }
        },
        0.,
    );
    // 0과 1이 본선이다.
    for (road, side) in [(i, 1.), (j, -1.)] {
        if road > 1 || js::min(room(a), room(z)) < CHANNEL - 2. * SHOULDER {
            continue;
        }
        let edge = |d: f64| roads(c, &[], d)[road][0] + side * SHOULDER;
        let form = Sweep { shift: Some(&edge), height: Some(&lift), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &[P(-0.14, -0.4), P(-0.14, -0.29), P(0.14, -0.29), P(0.14, -0.4)], 0xe2ded2, 0.8, 2., form);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 흙의 어느 얼룩도 붉게 뜨지 않는다. 밝은 점과 어두운 점의 빛깔이 같다.
    #[test]
    fn the_dry_soil_has_one_hue() {
        for t in soil_texels().chunks_exact(4) {
            let [r, g, b] = [t[0], t[1], t[2]].map(f64::from);
            assert!((1.03..1.12).contains(&(r / g)) && (0.79..0.87).contains(&(b / g)), "{t:?}");
        }
    }

    /// 슬래브(양쪽 2.52 m)가 서로 닿지 않게 벌어진 본선과 부본선 사이에는 자갈이 있다.
    #[test]
    fn no_ditch_opens_between_a_main_and_its_loop() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (line, name) in [("K1", "연천"), ("K1", "창동"), ("K1", "도봉산"), ("Kf", "청평"), ("Kf", "대성리"), ("Kc", "국수")] {
            let mut open = 0;
            for c in db.trunk(line) {
                let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
                for side in [-1., 1.] {
                    for u in 1..20 {
                        let d = platform_end(&c, st, side) + side * 8. * f64::from(u);
                        let mut x: Vec<f64> = roads(&c, &[], d).iter().map(|r| r[0]).collect();
                        x.sort_by(f64::total_cmp);
                        let wide = x.windows(2).filter(|w| w[1] - w[0] > 5.1 && w[1] - w[0] < WIDEST - 1.).count();
                        // 장면의 칸(48 m)에서도 이 자리를 덮는 토막이 있다.
                        let laid = pieces(d - 40., d + 8.).find(|p| p[1] >= d).map_or(0, |[a, z]| pairs(&c, a, z, &[], false).len());
                        assert!(laid >= wide, "{name} {} {d}: {x:?}, 자갈 {laid}", c.dir);
                        open += wide;
                    }
                }
            }
            assert!(open > 0, "{name}");
        }
    }

    /// 상록수의 앞뒤 고가에서는 판(양쪽 2.42~2.52 m)이 서로 닿지 않는 본선과 부본선 사이가 모두 덮인다.
    #[test]
    fn no_ditch_opens_on_the_viaduct_of_line_four() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut open = 0;
        for c in db.trunk("K4") {
            let st = c.stations.iter().find(|s| s.stop.name == "상록수").unwrap();
            for side in [-1., 1.] {
                for u in 1..50 {
                    let d = platform_end(&c, st, side) + side * STEP * f64::from(u);
                    let r = roads(&c, &[], d);
                    let wide = across(&r).windows(2).filter(|w| r[w[1]][0] - r[w[0]][0] > 5.1 && w[0].max(w[1]) > 1).count();
                    let laid = pairs(&c, d - STEP / 2., d + STEP / 2., &[], true).len();
                    assert!(laid >= wide, "{} {d}: {r:?}, 자갈 {laid}", c.dir);
                    open += wide;
                }
            }
        }
        assert!(open > 0);
    }

    /// 4호선의 땅 위에서는 본선과 부본선 사이에 풀이 그대로 있다.
    #[test]
    fn the_grass_of_line_four_stays() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K4") {
            assert!(c.stations.iter().all(|s| pairs(&c, s.d + 150., s.d + 158., &[], false).is_empty()));
        }
    }
}
