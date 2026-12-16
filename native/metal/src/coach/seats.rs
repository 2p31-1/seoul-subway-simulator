use super::{GLOSS, METAL, Mesh, SIDES, family, v};

// Nominal places, ordinary, priority and maternity colours. Match the sets
// selected in coach::model, including the renewed six-place 312025.
fn upholstery(code: &str) -> (usize, u32, u32, u32) {
    match code {
        c if c.starts_with("K1") => (6, 0xbabdbb, 0x9e3447, 0xde5786),
        "K2" | "K2S" => (7, 0x2a6899, 0x6e4959, 0xd15186),
        "K2D" => (6, 0x203a68, 0xf6a02d, 0xdc296b),
        "K3" => (6, 0xf3dee1, 0xf6a02d, 0xdc296b),
        "K4" => (6, 0x92b2eb, 0xf6a02d, 0xdc296b),
        "K5" => (6, 0xb67bc2, 0xe5bf62, 0xe491ba),
        "K6" | "K7" | "K8" => (7, 0xc2beb8, 0xc2beb8, 0xe982a8),
        "K9" | "K9X" => (7, 0xa1a1a0, 0x948781, 0xc25879),
        "Ka" => (6, 0x203974, 0x344177, 0xc34e7d),
        "Kb" => (6, 0x1695b0, 0x94bc3c, 0xc34e7d),
        "Kc" => (7, 0x23386d, 0x9e3447, 0xc34e7d),
        "Kd" => (7, 0x284988, 0x9e3447, 0xc34e7d),
        "Ke" => (6, 0x7793ab, 0x7793ab, 0xb41c54),
        "Kf" => (7, 0x357955, 0x9e3447, 0xc34e7d),
        "Kg" => (7, 0x365d9b, 0xc37a41, 0xc34e7d),
        "Kh" => (7, 0xa46862, 0xb29c72, 0xc34e7d),
        "Ki" => (6, 0x65a88a, 0x569977, 0xbe337e),
        "Kj" => (3, 0x274977, 0x274977, 0xc34e7d),
        "Kk" => (15, 0xbfc1bd, 0xbfc1bd, 0xc34e7d),
        "Kl" => (8, 0x7192af, 0x7192af, 0xc34e7d),
        "Km" => (8, 0x825e4b, 0x825e4b, 0xc34e7d),
        "Kn" => (8, 0x4874aa, 0x4874aa, 0xc34e7d),
        "Kp" => (8, 0x203052, 0x203052, 0xc34e7d),
        _ => (7, 0x376898, 0x9e3447, 0xc34e7d),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Cloth,
    Bucket,
    Pressed,
}

fn tone(color: u32, gain: f32, lift: f32) -> u32 {
    let channel = |shift: u32| (((color >> shift) & 255) as f32 * gain + lift).min(255.) as u32;
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn place(m: &mut Mesh, side: f32, z: f32, pitch: f32, shape: Shape, color: u32) {
    let (lip, lumbar, crown, relief) = match shape {
        Shape::Cloth => (0.455, 0.125, 0.82, -0.016),
        Shape::Bucket => (0.452, 0.108, 0.85, 0.027),
        Shape::Pressed => (0.451, 0.095, 0.81, 0.014),
    };
    let cloth = shape == Shape::Cloth;
    let finish = if cloth { 0 } else { GLOSS };
    // Stable per-place wear: polished contact areas catch a little neutral light.
    let wear = (0.6 + 0.4 * (z * 9.7 + side).sin()) * if cloth { 8. } else { 4. };
    let section = |u: f32, edge: bool| {
        // Pinch the fabric only at the join; shells have a broader raised rib.
        let r: f32 = if edge { relief } else { 0. };
        let seam = match (shape, edge) {
            (Shape::Cloth, true) => 0.68,
            (_, true) => 0.89,
            _ => 1.,
        };
        // Depth from lining, height above floor and local tone. Carry the
        // shadow through the seat/back tuck and fade it over the lumbar roll.
        let contact = |d: f32, h: f32, gain: f32, weight: f32| {
            let point = v(side * (1.48 - d), 1.15 + h, z + side * u * pitch * 0.5);
            let lift = if edge { 0. } else { wear * weight };
            (point, finish | tone(color, gain * seam, lift))
        };
        let p = |d, h, gain| contact(d, h, gain, 0.);
        let nose = r.min(0.);
        let tuck = if cloth { 0.012 } else { 0.004 };
        [
            p(0., 0.326, 0.56),
            p(0.445, 0.326, 0.65),
            p(0.472 + nose, 0.336, 0.77),
            p(0.486 + nose, 0.356, 0.87),
            p(0.49 + nose, 0.389, 0.96),
            p(0.486 + nose, 0.413 + r * 0.3, 1.02),
            contact(0.475 + nose, 0.435 + r * 0.6, 1.06, 0.3),
            contact(0.455, lip - 0.005 + r, 1.07, 0.8),
            contact(0.432, lip + r, 1.04, 1.),
            contact(0.38, lip - 0.005 + r, 1., 0.7),
            contact(0.29, 0.43 + r, 0.97, 0.3),
            p(0.164, 0.43 + r, 0.9),
            p(lumbar, 0.43 + r - tuck, if cloth { 0.49 } else { 0.61 }),
            p(lumbar - tuck, 0.45 + r, if cloth { 0.62 } else { 0.71 }),
            p(lumbar + r, 0.49, if cloth { 0.89 } else { 0.93 }),
            contact(lumbar + r, 0.535, 1.02, 0.5),
            contact(0.098 + r, 0.62, 0.99, 0.8),
            contact(0.073 + r, crown - 0.08, 1., 0.3),
            p(0.065 + r, crown - 0.038, 1.04),
            p(0.055 + r, crown - 0.013 + nose, 1.07),
            p(0.036, crown + nose, 1.01),
            p(0., crown + nose, 0.83),
        ]
    };
    let mut a = section(-1., true);
    let shoulder = if cloth { 0.92 } else { 0.56 };
    for u in [-shoulder, shoulder, 1.] {
        let b = section(u, u == 1.);
        for i in 0..a.len() - 1 {
            let corners = [a[i], b[i], b[i + 1], a[i + 1]];
            m.tinted_quad(corners.map(|c| c.0), corners.map(|c| c.1));
        }
        a = b;
    }
}

const CHEEK_HALF: f32 = 0.016;

fn divider(m: &mut Mesh, side: f32, z: f32, code: &str) {
    let metal = matches!(code, "K2" | "K2S" | "Kg");
    let panel = if metal { 0xbfc3c4 } else { 0xe1e4df };
    let finish = if metal { GLOSS } else { 0 };
    let low = metal || matches!(code, "K6" | "K7" | "K8" | "Ki");
    // Sweep the exposed edge back above the cushion, leaving a cutaway
    // below the armrest on the low dividers.
    let outline = [
        (0.22, 0.214, 0.72),
        (0.366, 0.237, 0.8),
        (0.45, 0.275, 0.86),
        (0.49, 0.317, 0.9),
        (0.503, 0.36, 0.94),
        (0.504, 0.415, 0.96),
        (0.493, 0.45, 0.99),
        (0.465, if low { 0.478 } else { 0.516 }, 1.),
        (0.39, if low { 0.505 } else { 0.606 }, 1.02),
        (0.226, if low { 0.543 } else { 0.737 }, 1.02),
        (0.122, if low { 0.63 } else { 0.802 }, 1.),
        (0.092, 0.85, 0.96),
    ];
    let p = |d: f32, h: f32, t: f32| v(side * (1.48 - d), 1.15 + h, z + side * t);
    let w = CHEEK_HALF;
    let tint = |gain| finish | tone(panel, gain, 0.);
    for pair in outline.windows(2) {
        let [(d, h, a), (e, k, b)] = [pair[0], pair[1]];
        for t in [-w, w] {
            m.tinted_quad(
                [p(0., h, t), p(d, h, t), p(e, k, t), p(0., k, t)],
                [tint(a * 0.87), tint(a), tint(b), tint(b * 0.87)],
            );
        }
        let rim = |gain| tint(gain * 0.83);
        m.tinted_quad(
            [p(d, h, -w), p(d, h, w), p(e, k, w), p(e, k, -w)],
            [rim(a), rim(a), rim(b), rim(b)],
        );
    }
    for (d, h, gain) in [outline[0], outline[outline.len() - 1]] {
        m.quad(
            p(0., h, -w),
            p(d, h, -w),
            p(d, h, w),
            p(0., h, w),
            tint(gain),
        );
    }
    if low {
        let bend = p(0.425, 0.709, 0.);
        m.beam(p(0.49, 0.43, 0.), bend, 0.032, 0.032, METAL);
        m.beam(bend, p(0., 0.79, 0.), 0.032, 0.032, METAL);
    }
}

pub(crate) struct Bench {
    pub side: f32,
    pub mid: f32,
    pub pitch: f32,
    pub count: usize,
    pub end: bool,
    priority_pair: bool,
    metro: bool,
    light: bool,
    diagonal: bool,
}

impl Bench {
    pub fn priority(&self, i: usize) -> bool {
        let left = if self.side > 0. {
            i
        } else {
            self.count - 1 - i
        };
        self.end || (self.priority_pair && left < 2 && !self.maternity(i))
    }

    pub fn z(&self, i: usize) -> f32 {
        self.mid + (i as f32 + 0.5 - self.count as f32 * 0.5) * self.pitch
    }

    pub fn maternity(&self, i: usize) -> bool {
        if self.end {
            return false;
        }
        let left = if self.side > 0. {
            i
        } else {
            self.count - i - 1
        };
        if self.diagonal {
            self.side * self.mid > 0. && left == self.count - 1
        } else if self.metro {
            self.mid.abs() < 0.01 && self.side > 0. && (i == 0 || i == self.count - 1)
        } else {
            !self.light && self.mid.abs() < 0.01 && left == 0
        }
    }
}

pub(crate) fn benches(code: &str, cab: bool, mut visit: impl FnMut(Bench)) {
    let code = family(code);
    let doors = super::door_centres(code);
    if matches!(code, "Ko" | "KeX") || doors.is_empty() {
        return;
    }
    let places = upholstery(code).0;
    let metro = matches!(
        code,
        "K2" | "K2S" | "K2D" | "K3" | "K4" | "K5" | "K6" | "K7" | "K8"
    );
    let light = matches!(code, "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp");
    let front = if cab { -7.96 } else { -9.66 };
    for bay in 0..=doors.len() {
        let end = bay == 0 || bay == doors.len();
        let start = doors[..bay].last().map_or(front, |z| z + 0.86);
        let stop = doors.get(bay).map_or(9.66, |z| z - 0.86);
        let mid = (start + stop) * 0.5;
        // Reserve both cheeks and a gap to the door trim. Seven-seat
        // benches compress slightly at the native shell's fixed door pitch.
        let span = stop - start - 0.10;
        if span < 0.4 {
            continue;
        }
        for side in SIDES {
            if (code == "Kj" && side * mid < 0.) || (code == "Kp" && side > 0.) {
                continue;
            }
            let nominal = if !end {
                places
            } else if code == "Kb" && side < 0. {
                2
            } else {
                3
            };
            let count = nominal.min((span / 0.4) as usize);
            let pitch = (span / count as f32).min(if places == 6 { 0.48 } else { 0.45 });
            visit(Bench {
                side,
                mid,
                pitch,
                count,
                end,
                priority_pair: code == "Kg",
                metro,
                light,
                diagonal: matches!(code, "Kb" | "Ke"),
            });
        }
    }
}

pub(super) fn seats(m: &mut Mesh, code: &str, cab: bool) {
    let code = family(code);
    let (_, regular, priority, pink) = upholstery(code);
    let shape = match code {
        "K6" | "K7" | "K8" | "Kk" => Shape::Pressed,
        "K2D" | "K3" | "K4" | "K5" => Shape::Bucket,
        c if c.starts_with("K1") => Shape::Bucket,
        _ => Shape::Cloth,
    };
    benches(code, cab, |bench| {
        let Bench {
            side,
            mid,
            pitch,
            count,
            ..
        } = bench;
        let width = pitch * count as f32;
        let center = mid.abs() < 0.01;
        m.box_at(v(side * 1.26, 1.46, mid), v(0.44, 0.046, width), METAL);
        let base = if shape == Shape::Pressed {
            width
        } else {
            width * 0.62
        };
        m.box_at(v(side * 1.29, 1.32, mid), v(0.38, 0.25, base), 0x62666a);
        for i in 0..count {
            let z = bench.z(i);
            let color = if bench.priority(i) {
                priority
            } else if bench.maternity(i) {
                pink
            } else if code == "K5" && center && side > 0. {
                0x90c6da
            } else {
                regular
            };
            place(m, side, z, pitch, shape, color);
        }
        for sign in SIDES {
            divider(m, side, mid + sign * (width * 0.5 + CHEEK_HALF), code);
        }
    });
}
