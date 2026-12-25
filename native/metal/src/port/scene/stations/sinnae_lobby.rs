//! 신내역 6호선 대합실 건물. 승강장의 봉화산 쪽 끝에서 경춘선 역사까지 이어진다.
//!
//! 사진 45526(바깥), 45513·45514·45515(안)에서 읽은 것: 회갈색 벽과 옅은 처마,
//! 계단을 따라 꺾인 띠창, 여섯모 창, 떠 있는 위층과 그 밑의 기둥, 계단 하나와
//! 에스컬레이터 둘, 비스듬한 살 천장, 유리 대기실. 길이와 높이는 45526을 원근으로
//! 풀고 지도의 역사 윤곽과 맞춘 추정이다.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

const SHELL: u32 = 0xc8bcae;
const EAVES: u32 = 0xc0b3a7;
const SEAM: u32 = 0x8f857a;
const PANEL: u32 = 0xe4e3e2;
const FRAME: u32 = 0xd2d0cb;
pub const ROOF: u32 = 0x7f8a86;
pub const RIB: u32 = 0x66716e;
const STONE: u32 = 0xa7a198;

/// 넓은 끝의 길이. 그 가운데 승강장 끝에서 `FOOT`까지는 계단이 차지한다.
pub const WIDE: f64 = 23.;
/// 계단이 시작하는 곳. 승강장 끝에서 안쪽으로 잰다.
pub const FOOT: f64 = 13.;
const TOP: f64 = -3.4;
const FAR: f64 = 16.;
const RISE: f64 = 5.3;
/// 위층의 선로 쪽 벽에 난 네모 창(45513). 자리와 크기는 추정이다.
const NORTH_WINDOW: [f64; 2] = [8., 14.];
const NORTH_SILL: [f64; 2] = [6.3, 8.3];
/// 띄운 위층의 밑면.
const BELLY: f64 = 2.;

/// 벽의 한 자리: 승강장 끝에서 바깥으로 잰 거리, 창의 밑과 위, 지붕. 높이는
/// 승강장 바닥에서 잰다.
type Post = [f64; 4];

pub struct Lobby<'a> {
    pub b: &'a Batch,
    /// 승강장의 봉화산 쪽 끝과, 거기서 바깥으로 가는 방향.
    pub end: f64,
    pub way: f64,
    pub side: f64,
    /// 승강장 벽과 넓은 끝의 벽.
    pub back: f64,
    pub deep: f64,
    pub floor: f64,
    pub ground: f64,
    pub roof: f64,
}

/// 두 자리 사이의 창과 지붕 높이.
fn between(posts: &[Post], t: f64) -> [f64; 3] {
    let i = posts.iter().skip(1).position(|p| t <= p[0]).unwrap_or(posts.len() - 2);
    let ([t0, l0, h0, r0], [t1, l1, h1, r1]) = (posts[i], posts[i + 1]);
    let k = if t1 > t0 { js::max(0., js::min(1., (t - t0) / (t1 - t0))) } else { 0. };
    [l0 + (l1 - l0) * k, h0 + (h1 - h0) * k, r0 + (r1 - r0) * k]
}

impl Lobby<'_> {
    fn at(&self, t: f64, x: f64, y: f64) -> crate::geom::Vector3 {
        self.b.coord(self.end + self.way * t, self.side * x, self.floor + y)
    }
    fn quad(&self, key: Mat, p: [[f64; 3]; 4], color: u32) {
        let [e, f, g, h] = p.map(|[t, x, y]| self.at(t, x, y));
        self.b.quad(key, e, f, g, h, color, 2.);
    }
    /// 선로와 나란한 벽의 한 조각.
    fn pane(&self, key: Mat, x: f64, [t0, t1]: [f64; 2], [a0, a1]: [f64; 2], [b0, b1]: [f64; 2], color: u32) {
        if b0 - a0 > 0.001 || b1 - a1 > 0.001 {
            self.quad(key, [[t0, x, a0], [t1, x, a1], [t1, x, b1], [t0, x, b0]], color);
        }
    }
    /// 선로와 나란한 상자.
    fn box_(&self, key: Mat, t: [f64; 2], x: [f64; 2], y: [f64; 2], color: u32) {
        let (d, l) = (self.end + self.way * (t[0] + t[1]) / 2., js::abs(t[1] - t[0]));
        let (cx, cy) = ((x[0] + x[1]) / 2., self.floor + (y[0] + y[1]) / 2.);
        self.b.box_(key, d, self.side * cx, cy, js::abs(x[1] - x[0]), js::abs(y[1] - y[0]), l, color);
    }
    fn rod(&self, e: [f64; 3], f: [f64; 3], r: f64, color: u32) {
        self.b.rod(Mat::STEEL, self.at(e[0], e[1], e[2]), self.at(f[0], f[1], f[2]), r, color, 0.);
    }

    /// 벽의 자리들. 여섯모 창, 꺾인 띠창, 작은 여섯모 창의 차례다.
    fn posts(&self) -> Vec<Post> {
        let (low, high) = (self.roof - self.floor + 0.42, 9.6);
        vec![
            [-WIDE, 1.3, 1.3, low],
            [-WIDE + 0.7, 1.3, 1.3, low],
            [-WIDE + 1., 1., 1.8, low],
            [-WIDE + 2.6, 1., 3.6, low],
            [-FOOT - 2.9, 1., 3.6, low],
            [-FOOT - 1.3, 1., 1.8, low],
            [-FOOT - 1., 1.3, 1.3, low],
            [-FOOT, 2.2, 2.2, low],
            [-FOOT + 0.2, 1.8, 2.7, low + 0.07],
            [-FOOT + 1.1, 1.5, 3.15, low + 0.4],
            [TOP, 5.5, 7.5, high],
            [-0.3, 5.5, 7.5, high],
            [0.6, 6.5, 6.5, high],
            [3.8, 6.5, 6.5, high],
            [4.5, 5.2, 7.2, high],
            [5.1, 5.2, 7.8, high],
            [8.4, 5.2, 7.8, high],
            [9., 5.2, 7.2, high],
            [9.7, 6.5, 6.5, high],
            [FAR, 6.5, 6.5, high],
        ]
    }

    /// 창을 비운 벽. `foot`이 벽의 밑이다.
    fn wall(&self, posts: &[Post], x: f64, foot: &dyn Fn(f64) -> f64, drop: f64, color: u32) {
        for w in posts.windows(2) {
            let ([t0, l0, h0, r0], [t1, l1, h1, r1]) = (w[0], w[1]);
            let base = foot((t0 + t1) / 2.);
            self.pane(Mat::BASE, x, [t0, t1], [base, base], [l0, l1], color);
            self.pane(Mat::BASE, x, [t0, t1], [h0, h1], [r0 - drop, r1 - drop], color);
        }
    }

    fn windows(&self, posts: &[Post], x: f64) {
        for w in posts.windows(2) {
            let ([t0, l0, h0, _], [t1, l1, h1, _]) = (w[0], w[1]);
            self.pane(Mat::GLASS, x, [t0, t1], [l0, l1], [h0, h1], 0x59676d);
            if h0 - l0 > 0.001 || h1 - l1 > 0.001 {
                for (e, f) in [(l0, l1), (h0, h1)] {
                    self.rod([t0, x, e], [t1, x, f], 0.045, FRAME);
                }
                // 아래에서 3분의 1 자리의 가로 살.
                self.rod([t0, x, l0 + (h0 - l0) * 0.33], [t1, x, l1 + (h1 - l1) * 0.33], 0.025, FRAME);
            }
        }
        for t in js::through(-WIDE + 1., FAR, 0.95) {
            let [low, high, _] = between(posts, t);
            if high - low > 0.3 {
                self.rod([t, x, low], [t, x, high], 0.028, FRAME);
            }
        }
    }

    /// 벽의 가로 줄눈. 창과 처마는 비킨다.
    fn seams(&self, posts: &[Post], x: f64, foot: &dyn Fn(f64) -> f64) {
        for y in js::upto(self.ground - self.floor + 1.2, 9., 1.2) {
            let clear = |t: f64| {
                let [low, high, roof] = between(posts, t);
                y > foot(t) + 0.1 && y < roof - 0.55 && (y < low - 0.08 || y > high + 0.08)
            };
            let mut from = None;
            for t in js::through(-WIDE, FAR + 0.3, 0.3) {
                match (from, t <= FAR && clear(t)) {
                    (None, true) => from = Some(t),
                    (Some(a), false) => {
                        let e = t - 0.3;
                        self.pane(Mat::BASE, x, [a, e], [y, y], [y + 0.02, y + 0.02], SEAM);
                        from = None;
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn draw(&self) {
        let posts = self.posts();
        let ground = self.ground - self.floor;
        let foot = |t: f64| if t > -0.3 { BELLY } else { ground };
        let (face, inner) = (self.deep + 0.2, self.deep);
        self.wall(&posts, face, &foot, 0.46, SHELL);
        self.seams(&posts, face + 0.006, &foot);
        self.windows(&posts, face - 0.08);
        // 안쪽 벽은 바닥에서 시작한다.
        let step = |t: f64| if t < TOP { 0. } else { RISE };
        self.wall(&posts, inner, &step, 0.9, PANEL);
        // 넓은 끝의 천장은 처마보다 낮아 그 사이를 막는다.
        let slab = self.roof - self.floor;
        self.pane(Mat::BASE, inner, [-WIDE, -FOOT], [slab - 0.5; 2], [slab; 2], PANEL);
        self.shell(&posts, face, ground);
        self.stairs();
        self.hall();
        self.waiting_room();
        self.side_door(ground);
        self.korail_rear(ground);
    }

    /// 위층의 선로 쪽 벽. 창 자리를 비운다.
    fn north_wall(&self, x: f64, low: f64, high: f64, color: u32) {
        let ([t0, t1], [y0, y1]) = (NORTH_WINDOW, NORTH_SILL);
        self.pane(Mat::BASE, x, [0., t0], [low; 2], [high; 2], color);
        self.pane(Mat::BASE, x, [t1, FAR], [low; 2], [high; 2], color);
        self.pane(Mat::BASE, x, [t0, t1], [low; 2], [y0; 2], color);
        self.pane(Mat::BASE, x, [t0, t1], [y1; 2], [high; 2], color);
    }

    /// 지붕과 처마, 뒷벽, 위층의 밑면과 기둥, 홈통.
    fn shell(&self, posts: &[Post], face: f64, ground: f64) {
        let out = face + 0.32;
        // 위층은 열차 머리 쪽으로 나오지 않는다(45537).
        let (north, rear) = (self.back + 0.1, self.back + 0.1);
        let low = self.roof - self.floor;
        for w in posts.windows(2) {
            let ([t0, .., r0], [t1, .., r1]) = (w[0], w[1]);
            let x = rear;
            self.quad(Mat::BASE, [[t0, x, r0], [t1, x, r1], [t1, out, r1], [t0, out, r0]], ROOF);
            self.pane(Mat::BASE, out, [t0, t1], [r0 - 0.46, r1 - 0.46], [r0, r1], EAVES);
            self.quad(Mat::BASE, [[t0, face, r0 - 0.46], [t1, face, r1 - 0.46], [t1, out, r1 - 0.46], [t0, out, r0 - 0.46]], EAVES);
            // 뒤쪽 벽. 낮은 쪽은 승강장 지붕 위로 나온 만큼만 보인다.
            if t0 < TOP && (r0 > low + 0.5 || r1 > low + 0.5) {
                let base = low;
                self.pane(Mat::BASE, x, [t0, t1], [base, base], [r0, r1], SHELL);
            }
        }
        self.pane(Mat::BASE, rear, [TOP, 0.], [low; 2], [9.6; 2], SHELL);
        self.north_wall(rear, BELLY, 9.6, SHELL);
        let [t0, t1] = NORTH_WINDOW;
        let [y0, y1] = NORTH_SILL;
        self.pane(Mat::GLASS, rear + 0.02, [t0, t1], [y0; 2], [y1; 2], 0x59676d);
        for t in js::through(t0, t1, 1.) {
            self.rod([t, rear, y0], [t, rear, y1], 0.03, FRAME);
        }
        for y in [y0, (y0 + y1) / 2., y1] {
            self.rod([t0, rear, y], [t1, rear, y], 0.03, FRAME);
        }
        // 지붕의 골.
        for t in js::upto(-WIDE + 0.6, FAR, 0.6) {
            let [.., y] = between(posts, t);
            self.rod([t, rear, y + 0.01], [t, out, y + 0.01], 0.02, RIB);
        }
        // 위층의 바깥 끝.
        self.quad(Mat::BASE, [[FAR, north, BELLY], [FAR, face, BELLY], [FAR, face, 9.6], [FAR, north, 9.6]], SHELL);
        self.quad(Mat::BASE, [[-0.3, north, BELLY], [FAR, north, BELLY], [FAR, face, BELLY], [-0.3, face, BELLY]], 0xc9c5be);
        self.quad(Mat::BASE, [[-0.3, rear, ground], [-0.3, face, ground], [-0.3, face, BELLY], [-0.3, rear, BELLY]], SHELL);
        for t in [1.6, 8.4, 15.2] {
            for x in [north + 0.5, face - 0.5] {
                self.box_(Mat::BASE, [t - 0.35, t + 0.35], [x - 0.35, x + 0.35], [ground, BELLY], SHELL);
            }
        }
        for t in [-WIDE + 0.25, -FOOT, 0.2] {
            let [.., roof] = between(posts, t);
            let base = if t > -0.3 { BELLY } else { ground };
            self.box_(Mat::STEEL, [t - 0.07, t + 0.07], [face + 0.02, face + 0.16], [base, roof - 0.46], FRAME);
        }
    }

    /// 계단 하나와 에스컬레이터 둘. 내려다볼 때 계단이 왼쪽, 창이 오른쪽이다.
    fn stairs(&self) {
        let (near, far) = (self.back + 0.1, self.deep);
        let start = -FOOT + 0.4;
        let run = TOP - start;
        let y = |t: f64| (t - start) / run * RISE;
        // 승강장과 나누는 벽. 앞쪽 2.5 m는 트여 있다.
        self.box_(Mat::BASE, [-FOOT + 2.5, 0.], [near - 0.1, near + 0.1], [0., self.roof - self.floor], PANEL);
        let split = near + 2.1;
        let count = 31.;
        for i in js::range(0., count) {
            let t = start + run * i / count;
            let top = RISE * (i + 1.) / count;
            self.box_(Mat::CEMENT, [t, t + run / count + 0.02], [near + 0.1, split], [js::max(0., top - 0.4), top], STONE);
        }
        for x in [split + 0.65, split + 1.95] {
            let (l, r) = (x - 0.5, x + 0.5);
            self.quad(Mat::STEEL, [[start, l, 0.02], [TOP, l, RISE], [TOP, r, RISE], [start, r, 0.02]], 0x4a4d4f);
            for i in js::range(0., count) {
                let t = start + run * (i + 0.5) / count;
                self.box_(Mat::STEEL, [t - 0.02, t + 0.02], [l, r], [y(t), y(t) + 0.06], 0x8d9092);
            }
            for e in [l - 0.06, r + 0.06] {
                self.pane(Mat::STEEL, e, [start - 0.9, start], [0., 0.], [0.95, 0.95], 0xb9bcbd);
                self.pane(Mat::STEEL, e, [start, TOP], [0., RISE - 0.3], [0.95, RISE + 0.95], 0xb9bcbd);
                self.rod([start - 0.9, e, 0.97], [start, e, 0.97], 0.045, 0x1f2123);
                self.rod([start, e, 0.97], [TOP, e, RISE + 0.97], 0.045, 0x1f2123);
            }
        }
        for x in [near + 0.2, split - 0.1] {
            self.rod([start, x, 0.9], [TOP, x, RISE + 0.9], 0.03, 0xc2c4c4);
        }
        // 비스듬한 살 천장과 그 앞의 들보.
        let (low, high) = (3.4, RISE + 3.4);
        self.quad(Mat::BASE, [[-FOOT, near, low], [TOP, near, high], [TOP, far, high], [-FOOT, far, low]], 0xd9d9d2);
        for i in js::range(1., 40.) {
            let k = i / 40.;
            let (t, h) = (-FOOT + (TOP + FOOT) * k, low + (high - low) * k);
            self.rod([t, near, h - 0.01], [t, far, h - 0.01], 0.012, 0xa9aaa4);
        }
        self.box_(Mat::BASE, [-FOOT - 0.1, -FOOT + 0.1], [near, far], [low, self.roof - self.floor], PANEL);
        for x in [near + 0.35, far - 0.35] {
            self.rod([-FOOT + 0.6, x, low + 0.24], [TOP, x, high - 0.06], 0.05, 0xf6f8fb);
        }
    }

    /// 창으로 들여다보이는 위층 대합실의 바닥, 벽, 천장.
    fn hall(&self) {
        let (north, face) = (self.back + 0.15, self.deep);
        self.quad(Mat::BASE, [[TOP, north, RISE], [FAR, north, RISE], [FAR, face, RISE], [TOP, face, RISE]], 0xb9b5ad);
        let top = RISE + 3.4;
        self.quad(Mat::BASE, [[TOP, north, top], [FAR, north, top], [FAR, face, top], [TOP, face, top]], 0xeeeeea);
        self.pane(Mat::BASE, north + 0.05, [TOP, 0.], [RISE; 2], [top; 2], PANEL);
        self.north_wall(north + 0.05, RISE, top, PANEL);
        self.quad(Mat::BASE, [[FAR - 0.1, north, RISE], [FAR - 0.1, face, RISE], [FAR - 0.1, face, top], [FAR - 0.1, north, top]], PANEL);
        for t in [0., 4.5, 9., 13.5] {
            for x in [north + 1.4, face - 1.4] {
                self.box_(Mat::LAMP, [t - 0.6, t + 0.6], [x - 0.3, x + 0.3], [top - 0.04, top - 0.01], 0xf4f8ff);
            }
        }
    }

    /// 여섯모 창 앞의 유리 대기실(45515, 40246).
    fn waiting_room(&self) {
        let (t0, t1) = (-WIDE + 1.2, -FOOT - 3.2);
        let (x0, x1) = (self.back + 1.9, self.deep - 0.15);
        let high = 2.65;
        for t in [t0, (t0 + t1) / 2., t1] {
            self.box_(Mat::STEEL, [t - 0.05, t + 0.05], [x0 - 0.05, x0 + 0.05], [0., high], 0x9d9f9f);
        }
        self.box_(Mat::STEEL, [t1 - 0.05, t1 + 0.05], [x1 - 0.1, x1], [0., high], 0x9d9f9f);
        let glass = 0xc9d6d8;
        self.pane(Mat::GLASS, x0, [t0, t1], [0.05, 0.05], [high - 0.3, high - 0.3], glass);
        for t in [t0, t1] {
            self.quad(Mat::GLASS, [[t, x0, 0.05], [t, x1, 0.05], [t, x1, high - 0.3], [t, x0, high - 0.3]], glass);
        }
        self.box_(Mat::BASE, [t0, t1], [x0, x1], [high, high + 0.12], 0xb4b6b6);
        self.box_(Mat::BASE, [t0, t1], [x0 - 0.06, x0 + 0.06], [high - 0.3, high], 0x9d9f9f);
        // 파란 이름판과 유리의 파란 띠. 글씨는 넣지 않는다.
        let mid = (t0 + t1) / 2.;
        self.box_(Mat::BASE, [mid - 1.1, mid + 1.1], [x0 - 0.1, x0 - 0.05], [high - 0.28, high - 0.02], 0x2c3f8f);
        for e in [[t0 + 0.1, mid - 0.1], [mid + 0.1, t1 - 0.1]] {
            self.box_(Mat::BASE, e, [x0 - 0.012, x0 - 0.004], [1.0, 1.06], 0x2c55b0);
        }
        self.box_(Mat::BASE, [t0 + 0.5, t1 - 0.5], [x1 - 0.7, x1 - 0.2], [0.38, 0.45], 0x4b4d50);
        self.box_(Mat::BASE, [t0 + 0.6, t1 - 0.6], [x1 - 0.62, x1 - 0.2], [0., 0.38], 0x2f3133);
        self.box_(Mat::LAMP, [mid - 1.2, mid + 1.2], [x0 + 1.1, x0 + 1.4], [high - 0.05, high - 0.02], 0xf4f8ff);
    }

    /// 경춘선 역사의 뒤쪽 몸채. 정면 쪽 몸채(houses.rs)와는 고가 밑에서 떨어져 있다.
    /// 흰 판과 위쪽의 파란 띠창, 짙은 지붕은 45526, 자리는 지도의 역사 윤곽을 따랐다.
    fn korail_rear(&self, ground: f64) {
        let (t0, t1) = (FAR + 0.05, FAR + 20.);
        let (x0, x1) = (8., 30.);
        let (top, low) = (ground + 15.2, ground + 12.4);
        self.box_(Mat::BASE, [t0, t1], [x0, x1], [ground, top], 0xe3e5e8);
        for y in js::upto(ground + 1.2, low - 0.4, 1.2) {
            self.box_(Mat::BASE, [t0 - 0.01, t1 + 0.01], [x0 - 0.01, x1 + 0.01], [y, y + 0.025], 0xb9bdc1);
        }
        // 띠창은 기둥 사이마다 끊긴다. 아래층에는 창 하나가 보인다.
        for k in [0., 1., 2.] {
            let x = x0 + 1. + 7. * k;
            self.box_(Mat::GLASS, [t0 - 0.05, t0], [x, x + 6.], [low, top - 0.5], 0x44688f);
            for i in js::through(0., 4., 1.) {
                self.rod([t0 - 0.06, x + 1.5 * i, low], [t0 - 0.06, x + 1.5 * i, top - 0.5], 0.035, 0xc3c7cb);
            }
        }
        for k in [0., 1., 2.] {
            let t = t0 + 0.9 + 6.3 * k;
            self.box_(Mat::GLASS, [t, t + 5.4], [x1, x1 + 0.05], [low, top - 0.5], 0x44688f);
        }
        self.box_(Mat::GLASS, [t0 - 0.05, t0], [16., 20.4], [ground + 5.8, ground + 8.2], 0x44688f);
        // 처마가 넓은 지붕.
        self.box_(Mat::BASE, [t0 - 1.6, t1 + 0.6], [x0 - 1.2, x1 + 1.6], [top, top + 0.8], 0x55504e);
    }

    /// 승강장 건물과 만나는 모서리의 옆면, 옆문과 바깥 계단.
    fn side_door(&self, ground: f64) {
        let (x0, x1) = (self.back + 0.3, self.deep + 0.2);
        let t = -WIDE - 0.12;
        let top = self.roof - self.floor;
        self.quad(Mat::BASE, [[t, x0, ground], [t, x1, ground], [t, x1, top], [t, x0, top]], SHELL);
        let (w0, w1) = (x1 - 2.6, x1 - 0.6);
        self.box_(Mat::GLASS, [t - 0.03, t], [w0, w1], [1.2, 3.8], 0x5d6a70);
        for k in js::through(0., 3., 1.) {
            let x = w0 + (w1 - w0) * k / 3.;
            self.rod([t - 0.04, x, 1.2], [t - 0.04, x, 3.8], 0.03, FRAME);
        }
        for y in [1.2, 2.06, 2.93, 3.8] {
            self.rod([t - 0.04, w0, y], [t - 0.04, w1, y], 0.03, FRAME);
        }
        let drop = -ground;
        if drop < 0.4 {
            return;
        }
        // 문은 긴 벽에 있고, 계단은 벽을 따라 동쪽으로 내려간다.
        let (door, out) = (t - 0.9, x0 + 1.5);
        self.box_(Mat::STEEL, [door - 0.5, door + 0.5], [x0, x0 + 0.05], [0., 2.1], 0x8d8a84);
        self.box_(Mat::CEMENT, [door - 0.8, t], [x0, out], [ground, 0.], 0xa3a29c);
        let count = js::ceil(drop / 0.17);
        for i in js::range(1., count) {
            let e = door - 0.8 - 0.28 * i;
            self.box_(Mat::CEMENT, [e, e + 0.28], [x0, out], [ground, -drop * i / count], 0xa3a29c);
        }
        let end = door - 0.8 - 0.28 * (count - 1.);
        for y in [0.5, 1.] {
            self.rod([t, out - 0.05, y], [door - 0.8, out - 0.05, y], 0.025, 0xc2c4c4);
            self.rod([door - 0.8, out - 0.05, y], [end, out - 0.05, ground + y], 0.025, 0xc2c4c4);
        }
    }
}
