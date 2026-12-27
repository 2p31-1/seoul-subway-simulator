//! Veined marble of the stations of Line 7, worked out for every pixel. Read
//! on the walls of Gangnam-gu Office (2687, 3530, 5914, 25816), the columns,
//! wall and floor of Express Bus Terminal (2945, 26519, 28652) and the floor
//! of Nonhyeon (25919, 27455): grey and brown layers as fine as hair run side
//! by side through each slab, dark seams follow them and pale cracks cross
//! them. Every slab lies at its own slant.

/// Pixels along the side of the map, which covers 2.4 m.
pub const SIZE: usize = 1024;
const ACROSS: usize = SIZE / 8;
const ALONG: usize = SIZE / 4;
/// From the darkest layer to the palest, at the levels of `LEVEL`.
const BROWN: [[f64; 3]; 4] = [[72., 60., 53.], [126., 109., 99.], [178., 164., 153.], [226., 219., 211.]];
const GREY: [[f64; 3]; 4] = [[66., 66., 66.], [121., 119., 117.], [176., 173., 169.], [229., 227., 223.]];
const LEVEL: [f64; 4] = [0., 0.3, 0.62, 1.];

fn hash(a: i32, b: i32, seed: i32) -> f64 {
    let n = a.wrapping_mul(374761393).wrapping_add(b.wrapping_mul(668265263)).wrapping_add(seed.wrapping_mul(1274126177)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1274126177);
    f64::from((n ^ n >> 16) & 0xffffff) / 16777215.
}
fn noise(x: f64, y: f64, seed: i32) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3. - 2. * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let (i, j) = (i as i32, j as i32);
    let row = |j: i32| hash(i, j, seed) * (1. - u) + hash(i + 1, j, seed) * u;
    row(j) * (1. - v) + row(j + 1) * v
}
/// Around zero.
fn swing(x: f64, y: f64, seed: i32) -> f64 {
    noise(x, y, seed) * 2. - 1.
}
/// One along the lines where the noise passes its middle.
fn line(x: f64, y: f64, seed: i32, wide: f64) -> f64 {
    (1. - (noise(x, y, seed) - 0.5).abs() / wide).max(0.)
}
fn tone(scale: &[[f64; 3]; 4], t: f64, k: usize) -> f64 {
    let i = if t < LEVEL[1] { 0 } else if t < LEVEL[2] { 1 } else { 2 };
    let f = (t - LEVEL[i]) / (LEVEL[i + 1] - LEVEL[i]);
    scale[i][k] * (1. - f) + scale[i + 1][k] * f
}

struct Slab {
    seed: i32,
    slant: f64,
    bend: f64,
    light: f64,
    warmth: f64,
}
impl Slab {
    fn new(seed: i32, folded: bool) -> Self {
        let pick = |k: i32| hash(seed, k, 900);
        Self {
            seed,
            slant: (pick(1) - 0.5) * 1.5 + if pick(2) < 0.22 { 1.1 } else { 0. },
            bend: if folded { 0.055 } else { 0.022 },
            light: (pick(3) - 0.5) * 0.26,
            warmth: 0.5 + (pick(4) - 0.5) * 0.9,
        }
    }
    /// At a place in metres.
    fn color(&self, x: f64, y: f64) -> [f64; 3] {
        let s = self.seed;
        let turned = |a: f64| (x * a.cos() + y * a.sin(), y * a.cos() - x * a.sin());
        let (u, v) = turned(self.slant);
        let w = u + self.bend * swing(u * 4., v * 3.2, s) + 0.009 * swing(u * 16., v * 9., s + 1) + 0.004 * swing(u * 50., v * 24., s + 8);
        let layers = 0.33 * noise(w * 7., v * 3., s + 2)
            + 0.28 * noise(w * 24., v * 7., s + 3)
            + 0.27 * noise(w * 80., v * 22., s + 4)
            + 0.12 * noise(x * 190., y * 190., s + 5);
        // Dark threads that break off, and wider seams.
        let part = |n: f64| ((n - 0.42) * 3.4).clamp(0., 1.);
        let thread = line(w * 26., v * 3.5, s + 6, 0.09) * part(noise(w * 9., v * 7., s + 9))
            + line(w * 11., v * 1.6, s + 13, 0.03) * part(noise(w * 6., v * 5., s + 14));
        // Pale cracks run across the layers in two directions.
        let crack = |lean: f64, k: i32| {
            let (p, q) = turned(self.slant + lean);
            line(p * 15. + 0.35 * noise(p * 6., q * 6., s + k), q * 1.3, s + k + 1, 0.05) * part(noise(p * 9., q * 5., s + k + 2) - 0.1)
        };
        let cracks = crack(0.9, 20) + 0.8 * crack(-0.6, 30);
        let t = (0.63 + (layers - 0.5) * 1.6 + self.light - 0.44 * thread + 0.3 * cracks).clamp(0., 1.);
        let warm = (self.warmth + 0.8 * swing(w * 5., v * 3., s + 11)).clamp(0., 1.);
        [0, 1, 2].map(|k| tone(&BROWN, t, k) * warm + tone(&GREY, t, k) * (1. - warm))
    }
}

/// Slabs of 0.3 × 0.6 m in columns, every second column half a slab lower.
/// The layers of `folded` stone bend more.
pub fn slabs(folded: bool) -> Vec<u8> {
    let mut out = [110, 104, 99, 255].repeat(SIZE * SIZE);
    let metre = 2.4 / SIZE as f64;
    for i in 0..8 {
        for j in 0..4 {
            let slab = Slab::new((i * 31 + j * 7) as i32 * 13 + if folded { 500 } else { 100 }, folded);
            for row in 1..ALONG - 1 {
                // A slab that runs off the bottom edge continues at the top.
                let y = (j * ALONG + (i % 2) * ALONG / 2 + row) % SIZE;
                for column in 1..ACROSS - 1 {
                    let at = (y * SIZE + i * ACROSS + column) * 4;
                    let color = slab.color(column as f64 * metre, row as f64 * metre);
                    for k in 0..3 {
                        out[at + k] = color[k] as u8;
                    }
                }
            }
        }
    }
    out
}

#[test]
fn slabs_are_grey_brown_and_never_alike() {
    for folded in [false, true] {
        let map = slabs(folded);
        assert_eq!(map.len(), SIZE * SIZE * 4);
        let mean = |k: usize| map.chunks(4).map(|p| f64::from(p[k])).sum::<f64>() / (SIZE * SIZE) as f64;
        let [r, g, b] = [mean(0), mean(1), mean(2)];
        assert!(r > g && g > b && r - b < 24., "{r} {g} {b}");
        assert!((130. ..175.).contains(&g), "{g}");
        let slab = |i: usize| (0..64).map(|n| map[(200 * SIZE + i * ACROSS + 2 + n) * 4]).collect::<Vec<_>>();
        assert_ne!(slab(0), slab(2));
    }
}
