//! 김포골드라인 지하 2층, 고촌 방면 계단 왼편의 코너 점포.
//! 실사 29524·34825·43638을 참고했다. 9호선 대합실의 승강기와
//! 곡면 천장 아래의 다른 매장(28895)은 배치 근거에 포함하지 않는다.
//! 폭과 높이는 사진 비례 추정이다. 뒤쪽 진열장은 벽 앞에 맞춰 깊이를 줄였다.
use super::*;

#[derive(Clone, Copy, Debug)]
pub enum Shop {
    Convenience,
    /// Retain the dimensions of the pre-existing G109 end-wall slot.
    Compact,
}

const TOP: f64 = 2.88;
const DEPTH: f64 = 1.60;
const SILL: f64 = 0.04;
const HEAD: f64 = 2.21;
const SIGN_SIZE: [f64; 2] = [1.68, 0.25];
const METAL: u32 = 0xb1b8b9;
const WHITE_PANEL: u32 = 0xdddcd5;
const INK: u32 = 0x333f42;
const STORE_LIGHT: u32 = 0xfff8e6;
// Keep full-height display modules in the smaller bay. Remove two
// refrigerators, the right rack and three counter trays instead of
// squeezing the entrance, products or hardware.
struct Front {
    half: f64,
    corner: f64,
    rear: &'static [f64],
    ends: &'static [(f64, f64)],
    counter: [f64; 2],
    trays: i32,
    lamps: i32,
    sign: Point,
}

impl Shop {
    fn front(self) -> Front {
        match self {
            Self::Convenience => Front {
                half: 3.30,
                corner: -2.58,
                rear: &[-2., 0., 2.],
                ends: &[(-1.82, 1.36), (0.98, 0.96)],
                counter: [2.34, 1.58],
                trays: 6,
                lamps: 8,
                sign: [-0.42, 2.535, 1.22],
            },
            Self::Compact => Front {
                half: 1.45,
                corner: -1.18,
                rear: &[0.],
                ends: &[(-0.915, 0.42)],
                counter: [0.895, 0.86],
                trays: 3,
                lamps: 4,
                sign: [0., 2.535, 1.22],
            },
        }
    }
}

pub(super) fn size(kind: Shop) -> Point {
    [2. * kind.front().half, TOP, DEPTH]
}

fn shell(s: &Site<'_>, f: &Front) {
    let half = f.half;
    let left = [-half, 0.58];
    let corner = [f.corner, 1.22];
    let w = 2. * half;
    let [l, d] = corner;
    let (x, width) = ((l + half) * 0.5, half - l);
    let band = 0x2e5357;
    let side = |[x, z]: [f64; 2], y| [x, y, z];
    s.block(Mat::BASE, [0., TOP / 2., 0.03], [w, TOP, 0.06], 0xd4d4cb);
    s.block(Mat::GRANITE, [0., SILL / 2., 0.32], [w, SILL, 0.52], 0xe3e2d9);
    s.block(Mat::GRANITE, [x, SILL / 2., 0.90], [width, SILL, 0.64], 0xe3e2d9);
    s.block(Mat::BASE, [half - 0.043, (SILL + HEAD) * 0.5, 0.625], [0.086, HEAD - SILL, 1.13], 0xc6c9c8);
    s.block(Mat::PAINT, [0., (TOP + HEAD) * 0.5, 0.32], [w, TOP - HEAD, 0.52], band);
    s.block(Mat::PAINT, [x, (TOP + HEAD) * 0.5, 0.90], [width, TOP - HEAD, 0.64], band);
    for (bottom, top, mat, color) in [(0., SILL, Mat::GRANITE, 0xe3e2d9), (HEAD, TOP, Mat::PAINT, band)] {
        s.quad(mat, [side(left, bottom), side(corner, bottom), side(corner, top), side(left, top)], color);
        // Four non-collinear corners per quad: divide the triangular
        // return into three patches meeting at the centroid.
        let [a, b, c] = [left, corner, [l, left[1]]];
        let mid = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let centre = [(a[0] + b[0] + c[0]) / 3., (a[1] + b[1] + c[1]) / 3.];
        for [p, q, r] in [[a, b, c], [b, c, a], [c, a, b]] {
            s.quad(mat, [side(p, top), side(mid(p, q), top), side(centre, top), side(mid(p, r), top)], color);
            if bottom == HEAD {
                s.quad(mat, [side(p, bottom), side(mid(p, r), bottom), side(centre, bottom), side(mid(p, q), bottom)], color);
            }
        }
    }
    let ends = [[-half + 0.03, left[1] - 0.025], [l, d - 0.026]];
    let [a, b] = ends;
    s.quad(Mat::GLASS, [side(a, SILL), side(b, SILL), side(b, HEAD), side(a, HEAD)], 0x90b3b1);
    s.quad(Mat::GLASS, [[-half, SILL, 0.06], [-half, SILL, left[1]], [-half, HEAD, left[1]], [-half, HEAD, 0.06]], 0x90b3b1);
    for a in ends {
        s.block(Mat::STEEL, side(a, (HEAD + SILL) * 0.5), [0.049, HEAD - SILL, 0.049], METAL);
    }
    for y in [0.084, HEAD - 0.044] {
        s.bar(Mat::STEEL, side(a, y), side(b, y), 0.052, 0.088, INK);
    }
    s.label(f.sign, SIGN_SIZE[0], SIGN_SIZE[1]);
    for z in [0.372, 1.085] {
        s.block(Mat::STRIP, [x, HEAD - 0.018, z], [width - 0.18, 0.036, 0.077], STORE_LIGHT);
    }
    s.detail(|s| {
        for y in [HEAD + 0.052, TOP - 0.052] {
            s.block(Mat::STEEL, [x, y, d + 0.012], [width, 0.038, 0.024], INK);
        }
        for y in [1.02, 1.09] {
            s.bar(Mat::PAINT, side(a, y), side(b, y), 0.018, 0.028, WHITE_PANEL);
        }
        for i in 0..f.lamps {
            let x = l + width * (f64::from(i) + 0.5) / f64::from(f.lamps);
            s.block(Mat::LAMP, [x, HEAD - 0.032, 0.773], [0.086, 0.064, 0.085], STORE_LIGHT);
        }
    });
}

// A few colour groups read as stock at a distance. The shelf lips,
// individual packs and small price slips only appear from the aisle.
const PACKS: [u32; 8] = [0x9e6154, 0xc99a60, 0x57909b, 0xb6ba77, 0xd8c791, 0x825b44, 0xd8d9d4, 0x748259];

fn rack(s: &Site<'_>, x: f64, z: f64, width: f64, base: f64, h: f64, levels: usize) {
    let gap = h / levels as f64;
    let narrow = width < 1.;
    let stock = if width < 0.65 {
        2
    } else if narrow {
        4
    } else {
        8
    };
    s.block(Mat::PAINT, [x, base + h * 0.5, z - 0.168], [width, h, 0.264], INK);
    for i in 0..levels {
        let y = base + gap * i as f64;
        s.block(Mat::BASE, [x, y + gap * 0.47, z - 0.018], [width - 0.06, gap * 0.76, 0.036], PACKS[(3 * i + 1) % PACKS.len()]);
    }
    s.detail(|s| {
        for i in 0..levels {
            let y = base + gap * i as f64;
            s.block(Mat::STEEL, [x, y + 0.018, z - 0.089], [width, 0.036, 0.282], METAL);
            for j in 0..stock {
                let pitch = (width - 0.074) / stock as f64;
                let r = x + (j as f64 - (stock as f64 - 1.) * 0.5) * pitch;
                let height = gap * (0.67 + 0.052 * ((i + 2 * j) % 4) as f64);
                let tint = PACKS[(i * 3 + j + narrow as usize) % PACKS.len()];
                s.block(Mat::BASE, [r, y + 0.036 + height * 0.5, z + 0.012], [pitch * 0.925, height, 0.029], tint);
                if j % 2 == 0 {
                    s.block(Mat::BASE, [r, y + 0.021, z + 0.055], [pitch * 0.53, 0.026, 0.008], 0xf4ebc5);
                }
            }
        }
    });
}

// Recessed chilled goods. Door jambs and service counter stay in view
// after price tags and individual packs have disappeared.
fn shelves(s: &Site<'_>, f: &Front) {
    let width = 2. * f.rear.len() as f64 + 0.02;
    s.block(Mat::PAINT, [0., 0.164, 0.273], [width, 0.248, 0.426], 0x727b7c);
    for &x in f.rear {
        rack(s, x, 0.385, 1.925, 0.288, 1.635, 5);
        s.block(Mat::BASE, [x, 2.023, 0.269], [1.984, 0.20, 0.418], WHITE_PANEL);
        s.block(Mat::STRIP, [x, 2.009, 0.486], [1.926, 0.047, 0.019], STORE_LIGHT);
        for o in [-0.986, 0., 0.986] {
            s.block(Mat::STEEL, [x + o, 1.1055, 0.466], [0.024, 1.635, 0.045], 0x667478);
        }
        let pane = |dx, y| [x + dx, y, 0.455];
        s.quad(Mat::GLASS, [pane(-0.986, 0.288), pane(0.986, 0.288), pane(0.986, 1.923), pane(-0.986, 1.923)], 0xbbcfd0);
        s.detail(|s| {
            for dx in [-0.052, 0.052] {
                s.block(Mat::STEEL, [x + dx, 1.151, 0.508], [0.024, 0.325, 0.046], INK);
            }
        });
    }
    // The rack at the window is taller than the optional second one.
    for &(x, w) in f.ends {
        s.block(Mat::BASE, [x, 0.134, 1.333], [w, 0.268, 0.47], INK);
        rack(s, x, 1.512, w, 0.268, if x < 0. { 1.474 } else { 1.284 }, 5);
        s.detail(|s| {
            for y in [0.076, 0.181] {
                s.block(Mat::STEEL, [x, y, 1.568], [w - 0.084, 0.015, 0.064], METAL);
            }
        });
    }
}

fn counter(s: &Site<'_>, f: &Front) {
    let [x, w] = f.counter;
    s.block(Mat::BASE, [x, 0.074, 1.277], [w - 0.07, 0.148, 0.552], INK);
    s.block(Mat::PAINT, [x, 0.458, 1.254], [w, 0.62, 0.603], 0x41605e);
    s.block(Mat::STEEL, [x, 0.796, 1.267], [w, 0.056, 0.634], METAL);
    s.block(Mat::BASE, [x, 0.974, 0.987], [w, 0.30, 0.079], 0x73908f);
    s.block(Mat::STRIP, [x, 1.155, 1.259], [w, 0.062, 0.584], STORE_LIGHT);
    let (l, r) = (x - w * 0.5, x + w * 0.5);
    let corner = |u, y, z| [u, y, z];
    s.quad(Mat::GLASS, [corner(l, 0.824, 1.55), corner(r, 0.824, 1.55), corner(r, 1.124, 1.419), corner(l, 1.124, 1.419)], 0xa9c5ca);
    for u in [l + 0.022, r - 0.022] {
        s.bar(Mat::STEEL, [u, 0.824, 1.55], [u, 1.124, 1.419], 0.044, 0.036, METAL);
    }
    s.detail(|s| {
        for i in 0..f.trays {
            let u = x + f64::from(2 * i + 1 - f.trays) * 0.1215;
            s.block(Mat::BASE, [u, 0.884, 1.254], [0.209, 0.12, 0.36], PACKS[i as usize]);
            s.block(Mat::BASE, [u, 0.855, 1.454], [0.122, 0.046, 0.009], WHITE_PANEL);
        }
        s.block(Mat::STEEL, [x, 0.65, 1.564], [w - 0.06, 0.017, 0.021], METAL);
        for o in [-w * 0.29, 0., w * 0.29] {
            s.block(Mat::PAINT, [x + o, 0.464, 1.56], [0.013, 0.574, 0.01], INK);
        }
    });
}

pub(super) fn draw(s: &Site<'_>, kind: Shop) {
    let f = kind.front();
    shell(s, &f);
    shelves(s, &f);
    counter(s, &f);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_hall_front_keeps_one_clear_opening() {
        for (kind, width, clear) in [(Shop::Convenience, 6.60, 1.64), (Shop::Compact, 2.90, 1.17)] {
            let f = kind.front();
            let (l, w) = f.ends[0];
            let [x, c] = f.counter;
            let (r, v) = f.ends.get(1).copied().unwrap_or((x, c));
            assert!(l - w * 0.5 > f.corner);
            assert!((r - v * 0.5 - l - w * 0.5 - clear).abs() < 1e-6);
            if f.ends.len() > 1 {
                assert!(r + v * 0.5 < x - c * 0.5);
            }
            assert!(x + c * 0.5 < f.half - 0.086);
            assert!(f.rear.len() as f64 + 0.01 < f.half - 0.086);
            assert!(HEAD - SILL - 0.064 > 2.10);
            assert!(f.sign[0] - SIGN_SIZE[0] / 2. > f.corner);
            assert!(f.sign[0] + SIGN_SIZE[0] / 2. < f.half);
            assert!(f.sign[1] - SIGN_SIZE[1] / 2. > HEAD + 0.071);
            assert!(f.sign[1] + SIGN_SIZE[1] / 2. < TOP - 0.071);
            assert!(f.sign[2] + LABEL_GAP < DEPTH);
            assert_eq!(size(kind), [width, 2.88, 1.60]);
        }
    }

    #[test]
    fn compact_uses_the_existing_three_metre_end_slot() {
        let [width, high, deep] = size(Shop::Compact);
        // End-wall reservation 3 m plus 40 mm each side, followed by
        // 120 mm to the door edge. Crosswise tactile line starts 3 m out.
        assert!((3. - width) * 0.5 + 0.04 + 0.12 >= 0.20);
        assert!(2.95 - high > 0.06);
        assert!(3. - deep >= 1.39);
    }
}
