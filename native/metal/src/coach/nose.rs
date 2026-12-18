//! Front end of every class: shape, livery, glass, lamps and coupler.
use super::{
    BLACK, GLOSS, LIGHT, METAL, Mesh, Model, PI, Plane, Route, SIDES, TRIM, Vec3, WHITE,
    destination, tube, v,
};

// The glass and paint follow the same curved sheet as the end wall.
// Face coordinates increase to the right when looking at the train.
#[derive(Clone, Copy)]
struct Nose {
    curve: f32,
    rake: f32,
    width: f32,
}
impl Nose {
    fn at(self, x: f32, y: f32, lift: f32) -> Vec3 {
        let u = x / self.width;
        let z = -9.884
            + self.curve * (0.49 * u * u + 0.51 * u.powi(6))
            + self.rake * ((y - 1.86) / 1.85).max(0.).powi(2)
            - lift;
        v(-x, y, z)
    }
    fn tangent(self, x: f32, y: f32, offset: f32) -> Plane {
        let axis = (self.at(x + 0.01, y, 0.) - self.at(x - 0.01, y, 0.)).normalize();
        Plane::new(self.at(x, y, offset), axis, Vec3::Y)
    }
    fn strip(
        self,
        m: &mut Mesh,
        x0: f32,
        x1: f32,
        base: impl Fn(f32) -> f32,
        top: impl Fn(f32) -> f32,
        offset: f32,
        c: u32,
    ) {
        let n = ((x1 - x0) * 12.).ceil().max(1.) as usize;
        // Sample densely along both shoulder curves and along the rake.
        let edge = |i: usize| x0 + (x1 - x0) * (0.5 - 0.5 * (i as f32 * PI / n as f32).cos());
        let rows = ((top((x0 + x1) * 0.5) - base((x0 + x1) * 0.5)).abs() / 0.36)
            .ceil()
            .max(1.) as usize;
        let at = |x: f32, k: usize| {
            self.at(
                x,
                base(x) + (top(x) - base(x)) * k as f32 / rows as f32,
                offset,
            )
        };
        for i in 0..n {
            let a = edge(i);
            let b = edge(i + 1);
            for j in 0..rows {
                m.quad(at(a, j), at(b, j), at(b, j + 1), at(a, j + 1), c);
            }
        }
    }
    fn panel(self, m: &mut Mesh, y: f32, w: f32, h: f32, r: f32, lift: f32, c: u32) {
        let arch = |x: f32| r - (r * r - (x.abs() - w + r).max(0.).powi(2)).max(0.).sqrt();
        self.strip(m, -w, w, |x| y + arch(x), |x| y + h - arch(x), lift, c);
    }
    fn line(self, m: &mut Mesh, x0: f32, x1: f32, y: f32, h: f32, lift: f32, c: u32) {
        self.strip(m, x0, x1, |_| y, |_| y + h, lift, c);
    }
}
// Clear apertures in unscaled body coordinates, shared by nose and saloon.
#[derive(Clone, Copy)]
pub(super) struct FrontWindows {
    pub(super) centre: f32,
    pub(super) inner: f32,
    pub(super) outer: f32,
    pub(super) sill: f32,
    pub(super) top: f32,
}

pub(super) fn front_windows(code: &str) -> Option<FrontWindows> {
    match code {
        "Kg" => Some(FrontWindows {
            centre: 0.33,
            inner: 0.65,
            outer: 1.23,
            sill: 1.94,
            top: 2.92,
        }),
        "Kl" => Some(FrontWindows {
            centre: 0.29,
            inner: 0.54,
            outer: 1.17,
            sill: 2.19,
            top: 3.01,
        }),
        _ => None,
    }
}

// Front classes shared by the nose and the per-car number badge.
fn nose_shape(code: &str) -> Nose {
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let (curve, rake) = match code {
        _ if white => (0.18, 0.093),
        _ if two => (0.273, 0.224),
        "K3" => (0.124, 0.046),
        "K4" => (0.218, 0.125),
        "K5" => (0.153, 0.13),
        _ if smrt => (0.16, 0.085),
        _ if nine => (0.246, 0.174),
        _ if round => (0.37, 0.15),
        _ => (0.264, 0.18),
    };
    Nose {
        curve,
        rake,
        width: 1.56,
    }
}
/// Plane, letter height and ink of the fleet number on the front.
pub(super) fn nose_badge(code: &str) -> Option<(Plane, f32, u32)> {
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let (x, y, h, ink) = match code {
        _ if white => (0., 1.588, 0.142, WHITE),
        _ if two => (0., 1.311, 0.097, WHITE),
        "K3" => (0., 1.144, 0.096, WHITE),
        "K4" | "K5" => (-0.81, 1.803, 0.089, WHITE),
        _ if smrt => (-0.805, 1.374, 0.102, BLACK),
        _ if nine => (-1., 1.856, 0.09, WHITE),
        _ if round => (
            0.,
            1.302,
            0.101,
            if code == "Kc" { 0x542325 } else { WHITE },
        ),
        _ => (0., 1.513, 0.098, WHITE),
    };
    Some((nose_shape(code).tangent(x, y, 0.081), h, ink))
}
pub(super) fn nose(m: &mut Mesh, code: &str, f: &Model, route: &Route, rear: bool) {
    // Headlamps burn only at the leading end and red markers at the trailing
    // end. Fronts drawn with a single cluster change its colour instead.
    let beam = |c: u32| if rear { 0x6e7880 } else { LIGHT | c };
    let marker = |c: u32| if rear { LIGHT | 0xff2418 } else { c };
    let cluster = |c: u32| LIGHT | if rear { 0xff2418 } else { c };
    let white = code.starts_with("K1");
    let two = code.starts_with("K2");
    let smrt = matches!(code, "K6" | "K7" | "K8");
    let round = matches!(code, "Kc" | "Kf" | "Kh" | "Ka" | "Ke");
    let nine = code.starts_with("K9");
    let q = nose_shape(code);
    let enamel = match code {
        _ if white || two || code == "K4" => 0xf9faf5,
        "Ke" => 0x1889c5,
        _ => f.body,
    };
    // Rounded crown, lower apron and shoulders, joined to the extrusion.
    let windows = front_windows(code);
    let mut edges: Vec<_> = (0..=28).map(|i| -1.56 + i as f32 * 3.12 / 28.).collect();
    if let Some(w) = windows {
        edges.extend([-w.outer, -w.inner, -w.centre, w.centre, w.inner, w.outer]);
        edges.sort_by(f32::total_cmp);
    }
    for pair in edges.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let crown = |x: f32| 3.751 - 0.11 * (x / 1.56).powi(2) - 0.20 * (x / 1.56).powi(10);
        let low = |x: f32| 0.89 + 0.12 * (x / 1.56).powi(10);
        let a = q.at(x0, crown(x0), 0.);
        let b = q.at(x1, crown(x1), 0.);
        let p = q.at(x0, low(x0), 0.);
        let r = q.at(x1, low(x1), 0.);
        // The end is divided vertically to preserve the windscreen rake.
        if let Some(w) = windows {
            let span = |y| [q.at(x0, y, 0.), q.at(x1, y, 0.)];
            let [l, rim] = span(w.sill);
            let [u, t] = span(w.top);
            let x = ((x0 + x1) * 0.5).abs();
            let finish = if x < w.centre || (w.inner..w.outer).contains(&x) {
                crate::mesh::TRAIN_GLASS | 0x304952
            } else if x < 1.45 {
                BLACK
            } else {
                enamel
            };
            m.quad(p, r, rim, l, enamel);
            m.quad(u, t, b, a, enamel);
            m.quad(l, rim, t, u, finish);
        } else {
            for j in 0..9 {
                let pt = |x: f32, k: i32| q.at(x, low(x) + (crown(x) - low(x)) * k as f32 / 9., 0.);
                m.quad(pt(x0, j), pt(x1, j), pt(x1, j + 1), pt(x0, j + 1), enamel)
            }
        }
        m.quad(a, b, v(b.x, b.y, -9.18), v(a.x, a.y, -9.18), enamel);
        m.quad(p, r, v(r.x, r.y, -9.18), v(p.x, p.y, -9.18), 0x848686);
    }
    for s in SIDES {
        for i in 0..10 {
            let y = 1.01 + 0.243 * i as f32;
            let b = q.at(s * 1.56, y, 0.);
            let t = q.at(s * 1.56, y + 0.243, 0.);
            m.quad(b, t, v(t.x, t.y, -9.18), v(b.x, b.y, -9.18), enamel)
        }
    }
    if white {
        q.panel(m, 1.305, 1.482, 2.269, 0.245, 0.019, f.band);
        q.panel(m, 1.391, 1.359, 2.159, 0.181, 0.026, 0x171d2b);
        q.panel(m, 1.433, 1.321, 2.069, 0.155, 0.034, 0x252c3c);
        q.line(m, -1.308, 0.867, 1.81, 0.063, 0.048, 0xe24647);
        q.strip(
            m,
            0.867,
            0.949,
            |x| 1.81 + (x - 0.867) * 0.72,
            |_| 1.873,
            0.048,
            0xe24647,
        );
    } else if round {
        // Korail 321000 / 361000 and AREX. The wrap-around coloured lip
        // rises steeply towards the outboard pair of circular lamps.
        let blue = if code == "Ke" { 0x73cced } else { f.band };
        q.panel(m, 1.481, 1.442, 2.028, 0.365, 0.019, blue);
        q.panel(m, 1.732, 1.321, 1.804, 0.286, 0.029, BLACK);
        let lip = |x: f32| 1.202 + 0.925 * (x / 1.375).powi(4);
        let upper = |x: f32| 1.777 + 0.677 * (x / 1.375).powi(4);
        q.strip(m, -1.375, 1.375, lip, upper, 0.045, blue);
        let accent = match code {
            "Kc" => 0xd2333c,
            "Ke" => 0xd6e3e9,
            _ => f.band,
        };
        q.strip(m, -1.375, 1.375, lip, |x| lip(x) + 0.237, 0.054, accent);
        if code == "Ke" {
            q.line(m, -1.535, 1.535, 1.22, 0.058, 0.057, WHITE)
        }
    } else if two {
        // Line 2 has white pillars and a low, angular green bib.
        let chin = |x: f32| 1.201 + 0.591 * ((x.abs() - 0.84) / 0.48).clamp(0., 1.);
        q.panel(m, 1.668, 1.308, 1.881, 0.211, 0.017, 0x232c37);
        q.strip(
            m,
            -1.289,
            1.289,
            |x| chin(x) + 0.271,
            |_| 2.272,
            0.025,
            0x23303b,
        );
        q.strip(m, -1.549, 1.549, chin, |x| chin(x) + 0.217, 0.034, f.band);
    } else if code == "K3" {
        let rise = |x: f32| 1.225 + 0.313 * (x.abs() / 1.5).powi(4);
        q.panel(m, 1.213, 1.401, 2.336, 0.197, 0.021, 0x1d2734);
        q.strip(m, -1.531, 1.531, |_| 1.057, rise, 0.037, f.band);
        q.line(m, -0.626, 0.626, 1.058, 0.164, 0.046, 0x20262a);
    } else if code == "K4" {
        q.panel(m, 1.455, 1.125, 2.032, 0.127, 0.024, BLACK);
        q.line(m, -1.491, 1.491, 1.387, 0.079, 0.031, BLACK);
        for s in SIDES {
            let r = q.tangent(s * 1.247, 2.862, 0.044);
            r.disc(m, 0., 0., 0., 0.077, 0x184583, 18);
            r.text(m, 0., 0., 0.002, 0.079, "S", WHITE);
            for (i, ch) in "서울교통공사".chars().enumerate() {
                r.text(
                    m,
                    0.,
                    -0.139 - i as f32 * 0.097,
                    0.003,
                    0.083,
                    &ch.to_string(),
                    0x184583,
                )
            }
        }
    } else if code == "K5" {
        q.panel(m, 1.431, 1.483, 2.083, 0.195, 0.027, 0x1c2127);
        q.line(m, -1.311, 1.311, 1.872, 0.024, 0.033, 0x4d5660);
    } else if smrt {
        // Early SMRT fleet, stainless-steel front with two sweeping ribbons.
        q.panel(m, 2.071, 1.491, 1.441, 0.126, 0.023, 0x242c36);
        let tint = if code == "K7" { 0x565751 } else { f.band };
        let rise = |x: f32| 1.112 + 0.477 * ((x + 0.44) / 0.843).clamp(0., 1.).sqrt();
        for offset in [0., 0.152] {
            q.strip(
                m,
                -0.439,
                1.514,
                |x| rise(x) + offset,
                |x| rise(x) + offset + 0.094,
                0.023,
                tint,
            );
            q.line(m, -1.514, -0.39, 1.586 + offset, 0.095, 0.023, tint);
        }
        q.line(m, -1.487, 1.487, 1.027, 0.03, 0.031, BLACK);
    } else if nine {
        q.panel(m, 1.202, 1.441, 2.326, 0.149, 0.024, 0xb88f51);
        q.panel(m, 2.059, 1.435, 1.471, 0.124, 0.031, 0x222831);
        q.line(m, -1.118, 1.118, 1.558, 0.096, 0.042, BLACK);
        q.line(m, 0.633, 0.658, 1.218, 2.219, 0.051, BLACK);
    } else if matches!(code, "Kd" | "Ki" | "Kj" | "Kb" | "Kk") {
        q.panel(m, 1.245, 1.41, 2.259, 0.183, 0.019, 0x1d2835);
        q.line(
            m,
            -1.398,
            1.398,
            1.108,
            0.142,
            0.026,
            if code == "Kj" { 0x73b445 } else { f.band },
        );
        for s in SIDES {
            q.strip(
                m,
                s * 1.39 - 0.116,
                s * 1.39 + 0.116,
                |_| 1.208,
                |x| 3.525 - 0.12 * (x / 1.56).powi(10),
                0.034,
                f.band,
            )
        }
    } else {
        if let Some(w) = windows {
            q.line(m, -1.444, 1.444, w.top, 3.447 - w.top, 0.023, 0x242c36);
            q.line(m, -1.444, 1.444, 1.81, w.sill - 1.81, 0.023, BLACK);
        } else {
            q.panel(m, 1.483, 1.444, 2.018, 0.246, 0.023, 0x242c36);
        }
        let rise = |x: f32| 1.175 + 0.42 * (x / 1.444).abs();
        q.strip(m, -1.426, 1.426, rise, |_| 1.82, 0.034, f.band);
        q.strip(m, -1.426, 1.426, |x| rise(x) - 0.079, rise, 0.035, f.accent);
    }
    let w = match code {
        "K4" => 1.04,
        "K3" | "Kd" | "Ki" => 1.23,
        _ if smrt || nine => 1.408,
        _ if round || two => 1.242,
        _ if white => 1.296,
        _ => 1.353,
    };
    let sill = match code {
        _ if smrt || nine => 2.154,
        _ if round => 2.02,
        _ => 1.94,
    };
    if windows.is_none() {
        q.panel(m, sill - 0.026, w, 3.103 - sill, 0.122, 0.055, 0x0d1720);
        q.panel(
            m,
            sill,
            w - 0.031,
            3.017 - sill,
            0.095,
            0.063,
            GLOSS | 0x273b4e,
        );
        // Muted sky band, sun blinds and a fine glimpse of the driver's desk.
        q.line(
            m,
            -w + 0.082,
            w - 0.082,
            2.805,
            0.152,
            0.073,
            GLOSS | 0x19405a,
        );
        q.line(m, -w + 0.075, w - 0.075, 2.783, 0.018, 0.077, 0x41718a);
        q.line(
            m,
            -w + 0.112,
            w - 0.112,
            sill + 0.028,
            0.11,
            0.074,
            0x263240,
        );
        q.line(
            m,
            -w + 0.103,
            w - 0.103,
            sill + 0.137,
            0.009,
            0.075,
            0x4a5660,
        );
        for s in SIDES {
            let origin = q.at(s * 0.089, sill - 0.015, 0.094);
            m.beam(origin, q.at(s * 0.657, 2.336, 0.092), 0.023, 0.024, BLACK);
            m.beam(
                q.at(s * 0.36, sill + 0.179, 0.092),
                q.at(s * 1.056, 2.553, 0.092),
                0.021,
                0.025,
                0x101820,
            );
            tube(m, origin, origin + Vec3::Z * 0.031, 0.039, BLACK, 10)
        }
        let seam = match code {
            "K1" | "K1G" | "K1D" | "K1S" | "K2" | "K2D" | "K2S" | "K4" | "K5" | "Kd" => None,
            "K3" | "Ke" | "Kc" | "Kf" | "Kh" => Some(-0.671),
            _ => Some(0.651),
        };
        if let Some(x) = seam {
            q.line(m, x - 0.021, x + 0.021, sill, 3.127 - sill, 0.085, 0x20242c);
        }
    }
    q.panel(m, 3.124, 1.111, 0.294, 0.063, 0.053, 0x10161c);
    let service = if route.code.ends_with('X') {
        "급행"
    } else {
        "일반"
    };
    for (x, w, name) in [(-0.668, 0.387, service), (0.591, 0.741, destination(route))] {
        q.line(m, x - w * 0.5, x + w * 0.5, 3.177, 0.166, 0.064, 0x172321);
        let h = (w / (name.chars().count() as f32 * 1.18)).min(0.121);
        let left = x - (name.chars().count().saturating_sub(1)) as f32 * h * 0.58;
        for (k, ch) in name.chars().enumerate() {
            let u = left + h * 1.16 * k as f32;
            let face = q.tangent(u, 3.26, 0.087);
            face.text(m, 0., 0., 0., h, &ch.to_string(), LIGHT | 0xb4e4ae)
        }
    }
    let logo = Plane::new(q.at(0., 3.27, 0.079), Vec3::NEG_X, Vec3::Y);
    logo.disc(m, 0., 0., 0., 0.065, f.band | LIGHT, 20);
    if let Some(ch) = code.chars().nth(1).filter(|ch| ch.is_ascii_digit()) {
        logo.text(m, 0., 0., 0.003, 0.081, &ch.to_string(), WHITE | LIGHT)
    }
    for s in SIDES {
        let (x, y) = match code {
            _ if white => (1.066, 1.614),
            _ if two => (0.687, 1.737),
            "K3" => (1.053, 1.463),
            "K4" => (0.651, 1.568),
            "K5" => (0.98, 1.119),
            _ if nine => (0.935, 1.606),
            _ if round => (1.071, 1.892),
            _ if smrt => (0.928, 1.713),
            _ => (1.061, 1.654),
        };
        let panel = q.tangent(s * x, y, 0.081);
        if white {
            panel.plate(m, 0., 0., 0., 0.232, 0.302, 0.039, BLACK);
            panel.plate(m, 0., 0., 0.007, 0.197, 0.279, 0.024, 0x80888c);
            panel.rect(m, 0., 0.041, 0.013, 0.151, 0.139, beam(0xfff9e5));
            panel.rect(m, 0., -0.073, 0.014, 0.155, 0.073, marker(GLOSS | 0x9f2435));
            for j in -2..=2 {
                panel.rect(m, j as f32 * 0.032, 0.042, 0.015, 0.003, 0.138, 0xe5e8e9);
            }
        } else if round {
            for (i, r) in [0.112, 0.079].iter().enumerate() {
                let u = s * (i as f32 - 0.5) * 0.142;
                let y = (i as f32 - 0.5) * 0.185;
                panel.disc(m, u, y, 0.005, *r + 0.021, METAL, 20);
                panel.disc(m, u, y, 0.009, *r, BLACK, 20);
                panel.disc(
                    m,
                    u,
                    y,
                    0.014,
                    *r - 0.024,
                    if i == 1 {
                        marker(0x962935)
                    } else {
                        beam(0xfff4d7)
                    },
                    20,
                );
            }
        } else if two {
            let a = panel.at(s * 0.343, 0.143, 0.);
            let b = panel.at(s * 0.208, -0.131, 0.);
            let c = panel.at(-s * 0.328, -0.131, 0.);
            let d = panel.at(-s * 0.207, 0.143, 0.);
            m.quad(a, b, c, d, BLACK);
            for j in -1..=1 {
                for k in -2..=2 {
                    let x = k as f32 * 0.084 + j as f32 * s * 0.028;
                    panel.disc(m, x, j as f32 * 0.054, 0.007, 0.017, cluster(0xf4f7e5), 8);
                }
            }
        } else if smrt {
            panel.plate(m, 0., 0., 0., 0.458, 0.201, 0.039, 0x39393b);
            for t in SIDES {
                panel.disc(m, t * 0.093, 0., 0.007, 0.084, 0xa3a5a0, 18);
                panel.disc(m, t * 0.093, 0., 0.009, 0.067, BLACK, 18);
                panel.disc(
                    m,
                    t * 0.093,
                    0.,
                    0.012,
                    0.048,
                    if s == t {
                        beam(0xfff2d1)
                    } else {
                        marker(0x913b35)
                    },
                    18,
                )
            }
        } else if nine || code == "K4" {
            panel.plate(m, 0., 0., 0., 0.381, 0.121, 0.027, BLACK);
            panel.rect(m, 0., 0., 0.007, 0.311, 0.068, cluster(0xfff5ce));
        } else {
            panel.plate(m, 0., 0., 0., 0.341, 0.228, 0.074, BLACK);
            panel.plate(m, 0., 0.026, 0.013, 0.274, 0.086, 0.036, beam(0xfff6e9));
            panel.rect(m, 0., -0.061, 0.014, 0.221, 0.035, marker(GLOSS | 0xbd3042))
        }
    }
    // The front number is drawn per car by car_numbers::plates.
    if white {
        q.tangent(1.097, 1.847, 0.082)
            .text(m, 0., 0., 0., 0.057, "KORAIL", WHITE)
    } else if nine || two || smrt {
        let mark = q.tangent(
            0.,
            if nine {
                1.616
            } else if two {
                1.747
            } else {
                1.958
            },
            0.082,
        );
        mark.disc(
            m,
            0.,
            0.,
            0.,
            0.131,
            if nine { WHITE } else { 0x264990 },
            24,
        );
        mark.text(
            m,
            0.,
            0.,
            0.002,
            0.141,
            if nine { "9" } else { "S" },
            if nine { BLACK } else { WHITE },
        );
    } else if code == "K3" {
        q.tangent(0., 1.452, 0.082)
            .text(m, 0., 0., 0., 0.114, "서울교통공사", 0xe3a951)
    } else if matches!(code, "Kc" | "Kd" | "Kf" | "Kh" | "Ki" | "Ke") {
        let y = if round { 1.575 } else { 1.695 };
        q.tangent(0., y, 0.082).text(
            m,
            0.,
            0.,
            0.,
            0.113,
            if code == "Ke" { "AREX" } else { "KORAIL" },
            WHITE,
        )
    }
    let enclosed = smrt || nine || round;
    if enclosed {
        // Metal apron fills both cheeks around the coupler recess.
        let p = Plane::new(v(0., 0., -9.867), Vec3::NEG_X, Vec3::Y);
        p.rect(m, 0., 0.341, 0.011, 1.206, 0.117, enamel);
        for s in SIDES {
            let inner = if round { 0.606 } else { 0.554 };
            m.quad(
                p.at(s * inner, 1.107, 0.003),
                p.at(s * 1.494, 1.107, -0.165),
                p.at(s * 1.244, 0.309, -0.107),
                p.at(s * (inner - 0.134), 0.309, 0.009),
                enamel,
            );
        }
    }
    // Recessed anti-climber, working clearance around the central coupler.
    if enclosed {
        m.box_at(v(0., 0.731, -9.766), v(1.273, 0.68, 0.114), BLACK);
    } else {
        m.box_at(v(0., 0.87, -9.824), v(2.34, 0.407, 0.131), BLACK);
        m.box_at(v(0., 0.356, -9.509), v(2.429, 0.226, 0.202), 0x292e32);
    }
    for s in SIDES {
        m.box_at(v(1.315 * s, 0.805, -9.564), v(0.292, 0.44, 0.417), enamel);
        if !enclosed {
            m.box_at(v(0.83 * s, 0.827, -9.884), v(0.301, 0.263, 0.087), TRIM);
            for k in 0..4 {
                m.box_at(
                    v(0.83 * s, 0.734 + k as f32 * 0.065, -9.941),
                    v(0.29, 0.029, 0.084),
                    0x4c4e51,
                )
            }
        }
        for j in 0..7 {
            let line = |i: i32| {
                v(
                    s * (0.267 + 0.444 * i as f32 / 7.),
                    0.805 - 0.321 * (i as f32 * PI / 7.).sin(),
                    -9.937,
                )
            };
            if !enclosed {
                tube(m, line(j), line(j + 1), 0.021, 0x191c21, 6)
            }
        }
    }
    m.box_at(v(0., 0.763, -9.847), v(0.466, 0.29, 0.246), 0x343739);
    m.box_at(v(0., 0.764, -9.969), v(0.306, 0.185, 0.053), 0x494c4e);
    m.box_at(v(0., 0.762, -9.994), v(0.125, 0.096, 0.011), BLACK);
}
