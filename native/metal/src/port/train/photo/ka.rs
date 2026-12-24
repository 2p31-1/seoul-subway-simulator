//! src/train/photo/Ka.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Incheon line 1, first batch. 1115 after repaint, 1101 in the workshop.
// https://image.fnnews.com/resource/media/image/2023/06/26/202306261416495360_l.jpg
// https://cdn.redaily.co.kr/news/photo/202210/4398_6809_446.jpg
// Lamp pockets and escape hatch on 1015, side proportions on 1117, before repaint.
// https://upload.wikimedia.org/wikipedia/commons/d/d1/IncheonRapidTransitCorporation-train-1021-1015.jpg
// https://img.newspim.com/news/2025/04/28/2504282019320850.jpg
const ICE: f64 = rgb(0xe1edf4);
const BLUE: f64 = rgb(0x51b9ed);
const CHARCOAL: f64 = rgb(0x303640);
const SEAL: f64 = rgb(0x0e141c);

// type Edge=number|((x:number)=>number)

// In both ITC elevations x runs left to right as seen from the platform,
// y is relative to the floor. The curved cards keep the text on the glass.
pub struct Incheon<'a, D: Fn(f64, f64) -> f64> {
    m: &'a CoachMesh,
    f: &'a TrainSpec,
    g: &'a CarSpace,
    h: f64,
    z: f64,
    depth: D,
}
#[rustfmt::skip]
pub fn incheon<'a, D: Fn(f64, f64) -> f64>(m: &'a CoachMesh, f: &'a TrainSpec, g: &'a CarSpace, depth: D) -> Incheon<'a, D> {
    Incheon { m, f, g, h: g.half, z: -f.length / 2., depth }
}
impl<D: Fn(f64, f64) -> f64> Incheon<'_, D> {
    pub fn skin(&self, d: f64) -> impl Fn(f64, f64) -> V + Copy {
        move |x, y| [-x, self.f.floor + y, self.z + (self.depth)(x, y) - d]
    }
    pub fn cap(&self, x: f64) -> f64 {
        let Self { f, g, h, .. } = *self;
        g.eave - f.floor + (f.height - g.eave) * js::pow(js::max(0., 1. - js::pow(x / h, 2.)), 0.29)
    }
    /// The web's defaults are `d = 0`, `nu = 12`, `nv = 1`.
    pub fn panel(&self, mat: Finish, c: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, d: f64, nu: f64, nv: f64) {
        let p = self.skin(d);
        self.m.patch(
            mat,
            c,
            &(|u: f64, v: f64| {
                let x = mix(a, b, u);
                p(x, mix(lo(x), hi(x), v))
            }),
            if self.m.detailed { nu } else { js::max(1., js::ceil(nu * 0.6)) },
            nv,
        );
    }
    /// The web's defaults are `sideColor = () => c`, `split = 0`.
    pub fn close(&self, c: f64, bottom: f64, side_color: &dyn Fn(f64) -> f64, split: f64) {
        let Self { m, f, g, h, z, .. } = *self;
        for s in SIDES {
            for [a, b] in [[bottom, split], [split, g.eave - f.floor]] {
                m.patch(
                    PAINT,
                    side_color((a + b) / 2.),
                    &(|u: f64, v: f64| {
                        let y = mix(a, b, v);
                        [-s * h, y + f.floor, mix(z + (self.depth)(s * h, y), g.front, u)]
                    }),
                    1.,
                    9.,
                );
            }
        }
        for top in [false, true] {
            m.patch(
                if top { PAINT } else { TRIM },
                if top { c } else { rgb(0x343c44) },
                &(|u: f64, v: f64| {
                    let x = h * js::sin(js::PI * (u - 0.5));
                    let y = if top { self.cap(x) } else { bottom };
                    [-x, f.floor + y, mix(z + (self.depth)(x, y), g.front, v)]
                }),
                48.,
                1.,
            );
        }
    }
    /// `tail` draws the trailing number. The web's defaults are `mat = ink`, `d = .021`.
    pub fn label(&self, rect: Rect, tail: bool, x: f64, y: f64, w: f64, h: f64, mat: Finish, d: f64) {
        let [u, v, du, dv] = rect;
        let (m, p) = (self.m, self.skin(d));
        let n = if m.detailed { 10. } else { 6. };
        // The trailing number lives in a shorter atlas slot. Crop its blank sides
        // so the four digits keep the same proportions at either end of the set.
        let width = if tail { du * dv / PLACARD.number[3] } else { du };
        for i in js::range(0., n) {
            m.sticker(mat, [u + (du - width) / 2. + width * i / n, v, width / n, dv], &p, x + w * ((i + 0.5) / n - 0.5), y, w / n, h);
        }
    }
    pub fn badge(&self, y: f64, size: f64, d: f64) {
        let p = self.skin(d);
        let shape = |color: f64, xy: &[UV]| {
            self.m.fill(PAINT, color, &p, &xy.iter().copied().map(|[a, b]| [a * size, y + b * size]).collect::<Vec<_>>());
        };
        shape(rgb(0x63b921), &[[0.03, 0.48], [0.22, 0.42], [0.36, 0.28], [0.12, 0.31]]);
        shape(rgb(0xee351d), &[[-0.38, 0.24], [-0.05, 0.24], [-0.05, -0.09], [-0.38, -0.18]]);
        shape(rgb(0xfb7617), &[[-0.05, 0.24], [0.26, 0.24], [0.24, -0.015], [-0.05, -0.09]]);
        shape(rgb(0x0b9aeb), &[[-0.09, -0.15], [0.39, -0.042], [0.31, -0.25], [0.15, -0.39], [-0.09, -0.51]]);
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let h = g.half;
    let edge = 1.256;
    let jamb = 0.548;
    let kit = incheon(
        m,
        f,
        g,
        |x: f64, y: f64| {
            let q = x / h;
            0.052
                + 0.146 * q * q
                + 0.204 * js::pow(q, 8.)
                + (0.066 * js::pow(y - 0.54, 2.) + 0.47 * js::pow(js::max(0., -y - 0.47), 2.)) * (1. - 0.85 * js::pow(q, 4.))
        },
    );
    let S = |d: f64| kit.skin(d);
    let cap = |x: f64| kit.cap(x);
    let panel = |mat: Finish, c: f64, a: f64, b: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, d: f64, nu: f64, nv: f64| {
        kit.panel(mat, c, a, b, lo, hi, d, nu, nv)
    };
    // The painted corners wrap around a separate charcoal windscreen surround.
    let bottom = |x: f64| 0.734 + 0.208 * js::pow(x / edge, 6.);
    let brow = |x: f64| 2.395 - 0.097 * js::pow(x / edge, 2.) - 0.081 * js::pow(x / edge, 10.);
    let low = |x: f64| bottom(x) + 0.086 + 0.071 * js::pow(x / edge, 10.);
    let high = |x: f64| 1.965 - 0.055 * js::pow(x / edge, 2.);
    let lip = |x: f64| -0.167 + 0.044 * js::pow(x / h, 4.);
    let sill = |x: f64| -0.837 + 0.134 * js::pow(x / h, 2.) + 0.366 * js::pow(x / h, 10.);
    kit.close(
        ICE,
        -0.225,
        &(|y: f64| {
            if y > 0.687 { BLUE } else { ICE }
        }),
        0.687,
    );
    for d in SIDES {
        let cut = |x: f64| mix(bottom(edge), 0.687, (js::abs(x) - edge) / (h - edge));
        panel(PAINT, ICE, d * edge, d * h, &lip, &cut, 0., 8., 5.);
        panel(PAINT, BLUE, d * edge, d * h, &cut, &cap, 0., 8., 8.);
        panel(PAINT, ICE, d * 0.373, d * edge, &lip, &bottom, 0., 18., 6.);
        // Rounded underlip and a real recess around the automatic coupler.
        panel(PAINT, ICE, d * 0.373, d * h, &sill, &lip, 0., 30., 10.);
        m.patch(
            PAINT,
            ICE,
            &(|u: f64, v: f64| {
                let y = mix(sill(h), -0.225, v);
                [-h * d, f.floor + y, mix(S(0.)(h, y)[2], g.front, u)]
            }),
            1.,
            2.,
        );
        panel(TRIM, rgb(0x576370), d * 0.373, d * h, &(|x: f64| lip(x) - 0.006), &lip, 0.004, 22., 1.);
        m.patch(
            PAINT,
            ICE,
            &(|u: f64, v: f64| {
                let x = d * mix(0.373, h, u);
                let [px, py, pz] = S(0.)(x, sill(x));
                [px, mix(py, f.floor - 0.225, v), mix(pz, g.front, v)]
            }),
            18.,
            1.,
        );
        let edge_at = |y: f64| S(0.)(d * 0.373, y);
        m.quad(TRIM, SEAL, edge_at(-0.583), edge_at(0.009), S(-0.16)(d * 0.373, 0.009), S(-0.16)(d * 0.373, -0.583), None, None, None);
    }
    let arch = |x: f64| 0.126 - 0.117 * js::pow(x / 0.373, 4.);
    panel(PAINT, ICE, -0.373, 0.373, &arch, &bottom, 0., 16., 4.);
    panel(RUBBER, SEAL, -0.373, 0.373, &|_: f64| -0.583, &arch, -0.16, 14., 1.);
    panel(PAINT, ICE, -0.373, 0.373, &sill, &|_: f64| -0.583, 0., 12., 5.);
    panel(TRIM, SEAL, -0.373, 0.373, &|_: f64| -0.586, &|_: f64| -0.58, 0.005, 12., 1.);
    m.patch(TRIM, SEAL, &(|u: f64, v: f64| S(-0.16 * v)(mix(-0.373, 0.373, u), -0.583)), 12., 1.);
    m.patch(
        PAINT,
        ICE,
        &(|u: f64, v: f64| {
            let x = mix(-0.373, 0.373, u);
            let [px, py, pz] = S(0.)(x, sill(x));
            [px, mix(py, f.floor - 0.225, v), mix(pz, g.front, v)]
        }),
        12.,
        1.,
    );
    m.patch(
        TRIM,
        SEAL,
        &(|u: f64, v: f64| {
            let x = mix(-0.373, 0.373, u);
            S(-0.16 * v)(x, arch(x))
        }),
        16.,
        1.,
    );
    panel(PAINT, CHARCOAL, -edge, edge, &bottom, &low, 0., 52., 2.);
    panel(PAINT, CHARCOAL, -edge, edge, &high, &cap, 0., 52., 4.);
    panel(TRIM, SEAL, -edge, edge, &high, &brow, 0.009, 52., 3.);
    // A slim emergency window to the right of the main screen. Leave the
    // opening transparent all the way through the driver's sight line.
    for [a, b] in [[-edge, jamb], [jamb, edge]] {
        let l = if a == -edge { a + 0.096 } else { a + 0.046 };
        let r = if b == edge { b - 0.096 } else { b - 0.046 };
        let roll = |x: f64| 0.078 * js::pow(js::max(0., 1. - js::min(x - l, r - x) / 0.12), 2.);
        let lo = |x: f64| low(x) + roll(x);
        let hi = |x: f64| high(x) - roll(x);
        panel(TRIM, SEAL, a, l, &low, &high, 0.001, 3., 7.);
        panel(TRIM, SEAL, r, b, &low, &high, 0.001, 3., 7.);
        let n = if a < 0. { 32. } else { 16. };
        panel(TRIM, SEAL, l, r, &low, &lo, 0., n, 1.);
        panel(TRIM, SEAL, l, r, &hi, &high, 0., n, 1.);
        panel(PANE, rgb(0x172e40), l, r, &lo, &hi, 0., n, 7.);
        panel(RUBBER, rgb(0x090f15), l, r, &(|x: f64| lo(x) - 0.025), &lo, 0.008, n, 1.);
        panel(RUBBER, rgb(0x090f15), l, r, &hi, &(|x: f64| hi(x) + 0.021), 0.011, n, 1.);
    }
    panel(RUBBER, rgb(0x0b1017), jamb - 0.009, jamb + 0.009, &|_: f64| 0.002, &brow, 0.016, 1., 14.);
    panel(RUBBER, rgb(0x202634), 1.193, 1.203, &|_: f64| 0.002, &bottom, 0.014, 1., 8.);
    panel(TRIM, rgb(0x2c3944), jamb, 1.2, &|_: f64| 0.002, &|_: f64| 0.011, 0.009, 14., 1.);
    kit.label(PLACARD.destination, false, -0.052, 2.155, 0.76, 0.176, INK, 0.021);
    kit.label(PLACARD.service, false, 0.858, 2.108, 0.428, 0.154, INK, 0.021);
    kit.badge(0.422, 0.402, 0.018);
    kit.label(if rear { PLACARD.tail_number } else { PLACARD.number }, rear, -0.888, 0.061, 0.479, 0.147, DARK_GLYPH, 0.016);
    // Asymmetric lamp bowls, separate outer projector and inboard red marker.
    for d in SIDES {
        let outline = [
            [0.602, 0.282],
            [0.613, 0.352],
            [0.666, 0.46],
            [0.762, 0.559],
            [0.9, 0.64],
            [1.011, 0.665],
            [1.095, 0.639],
            [1.143, 0.563],
            [1.157, 0.458],
            [1.143, 0.329],
            [1.101, 0.264],
            [1.017, 0.222],
            [0.87, 0.204],
            [0.697, 0.21],
            [0.63, 0.234],
        ];
        let curve = if m.detailed {
            outline
                .iter()
                .copied()
                .enumerate()
                .flat_map(|(i, [x, y])| {
                    let [a, b] = outline[(i + 1) % outline.len()];
                    [0.25, 0.75].map(|t| [mix(x, a, t), mix(y, b, t)])
                })
                .collect::<Vec<_>>()
        } else {
            outline.to_vec()
        };
        let rim = |k: f64, t: f64| curve.iter().map(|[x, y]| S(t)(d * (0.9 + k * (x - 0.9)), 0.42 + k * (y - 0.42))).collect::<Vec<_>>();
        m.loft(RUBBER, SEAL, &rim(1.04, 0.002), &rim(0.97, 0.023), true);
        let points = rim(0.97, 0.023);
        let center = S(0.024)(0.9 * d, 0.42);
        for (i, p) in points.iter().copied().enumerate() {
            m.tri(TRIM, rgb(0x161a1e), center, p, points[(i + 1) % points.len()]);
        }
        let x = 0.97 * d;
        m.ring_with(CHROME, rgb(0xabb5bf), &S(0.038), x, 0.445, 0.218, 0.218, 0.109, 0.023, &S(0.05), js::max(0.001, 0.109 - 0.023), 5.);
        m.round(TRIM, rgb(0x82878c), &S(0.05), x, 0.445, 0.173, 0.173, 0.086, 5.);
        m.round(if rear { TRIM } else { LIGHT }, if rear { rgb(0x52565b) } else { rgb(0xfff9df) }, &S(0.057), x, 0.445, 0.131, 0.131, 0.065, 5.);
        m.round(CHROME, rgb(0x42474c), &S(0.036), 0.757 * d, 0.353, 0.108, 0.108, 0.054, 5.);
        m.round(
            if rear { LED } else { TRIM },
            if rear { rgb(0xff1c11) } else { rgb(0x5e1c1e) },
            &S(0.042),
            0.757 * d,
            0.353,
            0.077,
            0.077,
            0.038,
            5.,
        );
    }
    let pivot = S(0.071)(-0.547, 0.717);
    let joint = S(0.047)(0.051, 1.021);
    m.wiper(pivot, [S(0.043)(-0.354, 1.008), S(0.043)(0.445, 1.033)], || {
        m.rod(TRIM, rgb(0x192026), S(0.)(-0.547, 0.717), pivot, 0.038, 10., 0.038, true);
        m.rod(CHROME, rgb(0x818996), pivot, S(0.08)(-0.547, 0.717), 0.015, 8., 0.015, true);
        m.rod(RUBBER, SEAL, pivot, joint, 0.014, 8., 0.014, true);
        m.tube(
            TRIM,
            SEAL,
            &[-0.354, -0.16, 0.051, 0.26, 0.445].into_iter().map(|x| S(0.043)(x, 1.019 + 0.032 * x)).collect::<Vec<_>>(),
            0.014,
            6.,
            false,
        );
    });
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let p = side_at(x + js::sign(x) * 0.004);
    let b = f.floor;
    m.sheet(PAINT, rgb(0x91d1ee), &p, z0, b + 0.438, z1, b + 0.667, None);
    m.sheet(PAINT, rgb(0x166ab2), &p, z0, b + 0.667, z1, b + 0.713, None);
    if js::abs(x) > f.width / 2. - 0.01 && z1 - z0 > 1.84 {
        for y in [0.092, 0.248] {
            m.sheet(TRIM, rgb(0x99a5ae), &p, z0, b + y, z1, b + y + 0.014, None);
        }
    }
}
