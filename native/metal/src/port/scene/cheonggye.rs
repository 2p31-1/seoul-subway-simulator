//! 성수지선 옆의 청계천. 정릉천이 만나는 곳부터 중랑천에 드는 곳까지다.
//!
//! 물길과 너비는 OSM 관계 9721964의 물가를 따른다. 위성 지표는 한 칸이 16 m라 이 물길을
//! 웅덩이로 끊어 읽는다. 물 높이는 64 m 표고에서 둔치의 가장 낮은 칸을 따라 어림했다.
//! 둑과 산책로와 징검다리는 용답역 둘레의 사진을 보고 만들었다.
use super::geometry::Batch;
use super::land::{Cell, Land};
use super::rail_ground::bank_surface;
use super::riverside::{RiverCover, SeoulWater, texel};
use crate::geom::{Geometry, Vector3, Vertex, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;

/// 물 가운데의 동쪽, 남쪽 자리와 물 너비의 절반, 물 높이.
#[rustfmt::skip]
static LINE: [[f64; 4]; 45] = [
    [5216., -705., 16., 19.69],
    [5279., -707., 13., 19.52],
    [5343., -705., 12., 19.33],
    [5407., -701., 13., 19.14],
    [5470., -697., 14., 18.96],
    [5533., -686., 14., 18.75],
    [5595., -670., 16., 18.51],
    [5654., -646., 17., 18.22],
    [5712., -619., 17., 17.93],
    [5770., -592., 17., 17.63],
    [5824., -559., 17., 17.32],
    [5878., -525., 16., 16.78],
    [5932., -492., 16., 16.07],
    [5984., -454., 17., 15.36],
    [6022., -403., 16., 15.14],
    [6052., -346., 16., 15.08],
    [6077., -288., 14., 15.01],
    [6102., -229., 14., 14.94],
    [6127., -170., 14., 14.87],
    [6151., -111., 14., 14.81],
    [6176., -52., 14., 14.74],
    [6200., 7., 15., 14.67],
    [6224., 66., 15., 14.61],
    [6248., 125., 16., 14.51],
    [6273., 184., 16., 14.41],
    [6297., 243., 17., 14.31],
    [6321., 302., 17., 14.21],
    [6345., 362., 17., 14.11],
    [6368., 421., 18., 14.01],
    [6391., 480., 19., 13.78],
    [6414., 540., 19., 13.54],
    [6436., 600., 19., 13.29],
    [6458., 660., 20., 13.05],
    [6481., 720., 21., 12.8],
    [6503., 779., 22., 12.55],
    [6526., 839., 23., 11.96],
    [6542., 900., 28., 11.32],
    [6552., 964., 31., 10.71],
    [6552., 1028., 33., 10.17],
    [6548., 1091., 40., 9.3],
    [6541., 1154., 48., 8.28],
    [6533., 1217., 57., 7.25],
    [6519., 1279., 59., 6.38],
    [6498., 1338., 55., 5.8],
    [6476., 1398., 53., 5.8],
];
/// 땅을 물 아래로 낮추는 너비와 본디 높이로 돌아오는 너비. 땅의 눈금이 32 m라 물가보다 넓다.
const SHELF: f64 = 22.;
const REACH: f64 = 44.;
/// 둑의 바깥 끝. 낮춘 땅을 덮는다.
const BANK: f64 = 26.;

pub struct Stream {
    /// 물가까지의 거리. 물 위에서는 음수다.
    pub shore: f64,
    pub stage: f64,
}
pub fn cheonggye(x: f64, z: f64) -> Option<Stream> {
    if !(5140. ..=6660.).contains(&x) || !(-790. ..=1480.).contains(&z) {
        return None;
    }
    let mut best = Stream { shore: f64::INFINITY, stage: 0. };
    for ends in LINE.windows(2) {
        let ([a, b, w, y], [c, d, half, level]) = (ends[0], ends[1]);
        let (u, v) = (c - a, d - b);
        let t = (((x - a) * u + (z - b) * v) / (u * u + v * v)).clamp(0., 1.);
        let shore = js::hypot(&[x - a - u * t, z - b - v * t]) - mix(w, half, t);
        if shore < best.shore {
            best = Stream { shore, stage: mix(y, level, t) };
        }
    }
    (best.shore < 64.).then_some(best)
}
/// 물길에서 낮춘 땅.
pub fn cheonggye_bed(x: f64, z: f64, h: f64) -> f64 {
    let Some(s) = cheonggye(x, z).filter(|s| s.shore < REACH) else { return h };
    let low = s.stage - 1.8 + 1.2 * smoothstep(-10., -2., s.shore);
    mix(low, h, smoothstep(SHELF, REACH, s.shore))
}
/// 물길의 지표. 둘레에 흩어진 물 칸은 풀밭이 된다. 중랑천은 그대로 둔다.
pub fn cheonggye_cover(water: &SeoulWater, out: &mut RiverCover) {
    for z in js::upto(-776., 1464., 16.) {
        for x in js::upto(5144., 6648., 16.) {
            let (key, id) = texel(x, z);
            let Some(kind) = out.cover.tile(key).map(|t| t[id]) else { continue };
            let Some(s) = cheonggye(x, z).filter(|_| water.jangam.shore(x, z) > 14.) else { continue };
            if s.shore >= 18. && kind != 1 {
                continue;
            }
            out.cover.tile_mut(key).unwrap()[id] = if s.shore < 0. { 1 } else { 4 };
            out.shore.tile_mut(key).unwrap()[id] = 4;
        }
    }
}

/// 물길을 가로지른 한 자리.
struct Cut {
    x: f64,
    z: f64,
    /// 흐르는 쪽의 왼쪽.
    left: [f64; 2],
    half: f64,
    stage: f64,
}
impl Cut {
    /// 물가에서 `out` 떨어진 자리. `side`는 왼쪽이 1이다.
    fn at(&self, side: f64, out: f64, y: f64) -> Vector3 {
        let r = side * (self.half + out);
        v3(self.x + self.left[0] * r, y, self.z + self.left[1] * r)
    }
}
/// 약 8 m마다 하나.
fn cuts() -> Vec<Cut> {
    let turn = |i: usize| {
        let ([a, b, ..], [c, d, ..]) = (LINE[i.saturating_sub(1)], LINE[(i + 1).min(LINE.len() - 1)]);
        let l = js::hypot(&[c - a, d - b]);
        [(d - b) / l, (a - c) / l]
    };
    let mut out = vec![];
    for i in 1..LINE.len() {
        let ([a, b, w, y], [c, d, half, level]) = (LINE[i - 1], LINE[i]);
        let (p, q) = (turn(i - 1), turn(i));
        let parts = js::ceil(js::hypot(&[c - a, d - b]) / 8.);
        for k in js::range_to(if i == 1 { 0. } else { 1. }, parts) {
            let t = k / parts;
            let left = [mix(p[0], q[0], t), mix(p[1], q[1], t)];
            out.push(Cut { x: mix(a, c, t), z: mix(b, d, t), left, half: mix(w, half, t), stage: mix(y, level, t) });
        }
    }
    out
}
/// 끊기지 않는 물낯. 가장자리는 둑 밑으로 조금 들어간다.
pub fn cheonggye_water() -> Geometry {
    let mut geometry = Geometry::default();
    for (i, cut) in cuts().iter().enumerate() {
        for side in [1., -1.] {
            let p = cut.at(side, 1.2, cut.stage);
            geometry.vertices.push(Vertex::at([p.x, p.y, p.z], [0.; 2]));
        }
        if i > 0 {
            let k = 2 * i as u32;
            geometry.indices.extend([k - 2, k, k - 1, k - 1, k, k + 1]);
        }
    }
    geometry.compute_vertex_normals().bound()
}

/// 물가의 돌, 풀 둑, 산책로와 용답역 앞 징검다리.
pub fn cheonggye_banks(b: &Batch, land: &dyn Land, cell: Cell) {
    let inside = |x: f64, z: f64| ((x / 250.).floor() as i32, (z / 250.).floor() as i32) == cell;
    let [x, z] = [cell.0, cell.1].map(|i| (i as f64 + 0.5) * 250.);
    if !(5000. ..=6800.).contains(&x) || !(-900. ..=1500.).contains(&z) {
        return;
    }
    let grass = bank_surface(b);
    for ends in cuts().windows(2) {
        let (p, q) = (&ends[0], &ends[1]);
        if !inside((p.x + q.x) / 2., (p.z + q.z) / 2.) {
            continue;
        }
        for side in [1., -1.] {
            // 중랑천에 드는 어귀에는 둑이 없다.
            if [p, q].iter().any(|c| [6., 16.].iter().any(|out| {
                let at = c.at(side, *out, 0.);
                land.water(at.x, at.z)
            })) {
                continue;
            }
            // 땅보다 낮지 않게, 바깥 끝은 땅 밑으로.
            let row = |c: &Cut| {
                let ground = |out: f64| {
                    let at = c.at(side, out, 0.);
                    land.ground(at.x, at.z)
                };
                let edge = ground(BANK);
                let rise = |t: f64| c.stage + 1. + js::max(0., edge - c.stage - 1.) * t;
                [(-0.5, c.stage - 0.5), (0.9, c.stage + 0.2), (3.6, rise(0.)), (6.6, rise(0.05)), (15., rise(0.45)), (BANK, edge)]
                    .map(|(out, y)| c.at(side, out, if out == BANK { y - 0.12 } else if out > 1. { js::max(y, ground(out) + 0.06) } else { y }))
            };
            let (a, c) = (row(p), row(q));
            for i in 1..a.len() {
                let (key, color, tile) = match i {
                    1 => (Mat::STONE, 0xa9a99c, 2.4),
                    3 => (Mat::CEMENT, 0xcfcabd, 3.),
                    _ => (grass, 0xf0f4e2, 14.),
                };
                // 윗면이 보이는 차례로 돈다.
                if side > 0. {
                    b.quad(key, a[i - 1], c[i - 1], c[i], a[i], color, tile);
                } else {
                    b.quad(key, a[i], c[i], c[i - 1], a[i - 1], color, tile);
                }
            }
        }
    }
    stones(b, inside);
}
/// 두 줄로 놓인 네모난 돌. OSM 732213465의 두 끝을 잇는다.
fn stones(b: &Batch, inside: impl Fn(f64, f64) -> bool) {
    const ENDS: [[f64; 2]; 2] = [[6368.2, 347.5], [6325.6, 365.6]];
    let [[x, z], [u, v]] = ENDS;
    let length = js::hypot(&[u - x, v - z]);
    let (dx, dz) = ((u - x) / length, (v - z) / length);
    if !inside((x + u) / 2., (z + v) / 2.) {
        return;
    }
    let count = js::floor(length / 1.35);
    for k in js::range_to(0., count) {
        let t = k * length / count;
        for row in [-0.62, 0.62] {
            let (x, z) = (x + dx * t - dz * row, z + dz * t + dx * row);
            let Some(s) = cheonggye(x, z).filter(|s| s.shore < 2.) else { continue };
            b.block(Mat::STONE, x, s.stage - 0.35, z, 1.05, 1.4, 1.1, 0xc4c1b6, js::atan2(-dz, dx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_downhill_without_a_break() {
        assert!(LINE.windows(2).all(|p| p[1][3] <= p[0][3]));
        for cut in cuts() {
            let s = cheonggye(cut.x, cut.z).unwrap();
            assert!(s.shore < -10., "{} {}", cut.x, cut.z);
            assert!(cheonggye_bed(cut.x, cut.z, 25.) < s.stage - 0.5);
        }
    }
    #[test]
    fn faces_the_sky() {
        let water = cheonggye_water();
        assert!(water.vertices.iter().all(|v| v.normal[1] > 0.99));
    }
}
