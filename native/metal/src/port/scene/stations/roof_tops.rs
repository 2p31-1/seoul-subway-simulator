//! 역사와 선로 위 대합실의 평평한 옥상: 난간벽 안쪽의 방수 바닥과 이음, 실외기, 출입 뚜껑.
//!
//! 청량리(21553)와 수색(19351, 20087)의 역사 옥상은 밝은 테 안쪽으로 색이 다른 바닥이 들어가 있다.
//! 다른 역은 옥상이 보이는 사진이 없어 바닥 색과 설비의 자리는 어림이다. 설비는 선로 쪽으로
//! 물려서 역 앞에서는 보이지 않는다.
use super::house_parts::{Site, Spot};
use crate::geom::color;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

const SHEET: u32 = 0x8f938e;
const JOINT: u32 = 0x7b7f7b;
const UNIT: u32 = 0xd2d5d2;
const GRILLE: u32 = 0x6d7374;
/// Width of the pale rim left round the sheet.
const RIM: f64 = 0.5;

/// A rectangle seen from above and the height of its top.
#[derive(Clone, Copy, Default)]
pub struct Top {
    pub u: f64,
    pub v: f64,
    pub y: f64,
    pub along: f64,
    pub deep: f64,
    /// Height and colour of a block, 0 for a slope.
    pub high: f64,
    pub color: u32,
}
impl Top {
    /// The rectangle round some corners, with the highest of them.
    pub fn round(p: &[Spot]) -> Top {
        let ends = |i: usize| (js::min_of(p.iter().map(|q| q[i])), js::max_of(p.iter().map(|q| q[i])));
        let ((a, b), (c, d), (_, y)) = (ends(0), ends(1), ends(2));
        Top { u: (a + b) / 2., v: (c + d) / 2., y, along: b - a, deep: d - c, ..Top::default() }
    }
    fn shared(&self, o: &Top) -> f64 {
        let side = |p: f64, w: f64, q: f64, l: f64| js::max(0., js::min(p + w / 2., q + l / 2.) - js::max(p - w / 2., q - l / 2.));
        side(self.u, self.along, o.u, o.along) * side(self.v, self.deep, o.v, o.deep)
    }
}

/// `(key, u, v, y, along, deep, high, color)`
type Put<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32);

/// Sheet, joints and plant on one flat roof. Plant keeps clear of `taken` and stands
/// towards `rear`.
fn dress(put: Put, top: &Top, rear: f64, taken: &[Top]) {
    let (along, deep) = (top.along - 2. * RIM, top.deep - 2. * RIM);
    put(Mat::BASE, top.u, top.v, top.y, along, deep, 0.06, SHEET);
    let n = js::ceil(along / 3.6);
    for i in js::range(1., n) {
        put(Mat::BASE, top.u + (i / n - 0.5) * along, top.v, top.y + 0.032, 0.07, deep, 0.012, JOINT);
    }
    let free = |u: f64, v: f64, w: f64, l: f64| {
        let spot = Top { u, v, y: 0., along: w + 0.6, deep: l + 0.6, ..Top::default() };
        !taken.iter().any(|t| spot.shared(t) > 0.)
    };
    let v = top.v + rear * deep * 0.2;
    let units = js::min(4., js::floor(along / 7.));
    for i in js::range(0., units) {
        let u = top.u + along * 0.18 + (i - (units - 1.) / 2.) * 1.5;
        if free(u, v, 1.1, 0.9) {
            put(Mat::BASE, u, v, top.y + 0.1, 1.2, 0.8, 0.14, 0xa5a7a2);
            put(Mat::BASE, u, v, top.y + 0.92, 1.1, 0.76, 1.5, UNIT);
            put(Mat::PAINT, u, v, top.y + 0.8, 0.94, 0.79, 0.9, GRILLE);
            put(Mat::PAINT, u, v, top.y + 1.68, 0.74, 0.6, 0.03, GRILLE);
        }
    }
    let u = top.u - along * 0.3;
    if along > 12. && free(u, v, 1.1, 1.1) {
        put(Mat::BASE, u, v, top.y + 0.28, 1.1, 1.1, 0.5, 0xb4b7b3);
        put(Mat::STEEL, u, v, top.y + 0.56, 1.24, 1.24, 0.07, 0xc9cccb);
    }
}

/// Joints between the slabs on the rear and the ends of a large block. The front has its
/// own. The rear is seldom in a photograph, so the size of the slabs is an estimate.
fn seams(s: &Site, wall: &Top) {
    let foot = js::max(wall.y - wall.high, 0.);
    let shade = *color(wall.color).multiply_scalar(0.72);
    let put = |u: f64, v: f64, y: f64, along: f64, deep: f64, high: f64| {
        let o = s.at([u, v, y]);
        s.b.block(Mat::BASE, o.x, o.y, o.z, deep, high, along, shade, s.yaw);
    };
    for y in js::upto(foot + 1.2, wall.y - 0.3, 1.2) {
        put(wall.u, wall.v - wall.deep / 2., y, wall.along, 0.024, 0.024);
        for k in [-1., 1.] {
            put(wall.u + k * wall.along / 2., wall.v, y, 0.024, wall.deep, 0.024);
        }
    }
    let mid = (foot + wall.y) / 2.;
    let high = wall.y - foot;
    let n = js::ceil(wall.along / 1.8);
    for i in js::range(1., n) {
        put(wall.u + (i / n - 0.5) * wall.along, wall.v - wall.deep / 2., mid, 0.024, 0.024, high);
    }
    let n = js::ceil(wall.deep / 1.8);
    for i in js::range(1., n) {
        for k in [-1., 1.] {
            put(wall.u + k * wall.along / 2., wall.v + (i / n - 0.5) * wall.deep, mid, 0.024, 0.024, high);
        }
    }
}

/// Finishes the bare walls and every flat roof of a house after its walls are drawn. A block counts as
/// a roof if it is large and high and nothing else covers most of it.
pub fn house_tops(s: &Site) {
    let (blocks, slopes) = (s.blocks.take(), s.slopes.take());
    for wall in blocks.iter().filter(|w| w.along >= 8. && w.deep >= 6. && w.high >= 5. && w.y > 7.) {
        seams(s, wall);
    }
    for (i, top) in blocks.iter().enumerate() {
        if top.along < 8. || top.deep < 6. || top.y < 4.5 {
            continue;
        }
        let area = top.along * top.deep;
        let over = |o: &&Top| o.y > top.y + 0.01 && top.shared(o) > 0.;
        let hidden = |o: &Top| top.shared(o) > 0.35 * area;
        // Of two blocks with one top, the later lies inside the roof of the first.
        let twin = blocks[..i].iter().any(|o| js::abs(o.y - top.y) < 0.011 && hidden(o));
        if twin || blocks.iter().chain(&slopes).filter(over).any(hidden) {
            continue;
        }
        let taken: Vec<Top> = blocks.iter().chain(&slopes).filter(over).copied().collect();
        dress(&|key, u, v, y, along, deep, high, color| s.box_(key, u, v, y, along, deep, high, color), top, -1., &taken);
    }
}

/// The flat top of a building across or beside the tracks, `long` along the line
/// and `wide` across it.
pub fn flat_top(b: &Batch, d: f64, x: f64, y: f64, wide: f64, long: f64, rear: f64, taken: &[Top]) {
    let top = Top { u: d, v: x, y, along: long, deep: wide, ..Top::default() };
    dress(&|key, u, v, y, along, deep, high, color| b.box_(key, u, v, y, deep, high, along, color), &top, rear, taken);
}
