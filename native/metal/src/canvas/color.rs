//! CSS colours.

/// Straight sRGB components and alpha, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub [f32; 4]);
/// `css("#f0ad26")`, with three, four, six or eight digits. In a constant a
/// wrong notation does not compile.
pub const fn css(text: &str) -> Color {
    let s = text.as_bytes();
    assert!(s[0] == b'#', "a colour begins with #");
    let wide = match s.len() {
        4 | 5 => 1,
        7 | 9 => 2,
        _ => panic!("a colour has 3, 4, 6 or 8 digits"),
    };
    let mut c = [0., 0., 0., 1.];
    let mut i = 0;
    while i * wide + 1 < s.len() {
        let mut v = 0;
        let mut k = 0;
        while k < wide {
            let d = s[1 + i * wide + k];
            let d = match d {
                b'0'..=b'9' => d - b'0',
                b'a'..=b'f' => d - b'a' + 10,
                b'A'..=b'F' => d - b'A' + 10,
                _ => panic!("a colour is hexadecimal"),
            };
            v = v * 16 + d as u32;
            k += 1;
        }
        c[i] = (if wide == 1 { v * 17 } else { v }) as f32 / 255.;
        i += 1;
    }
    Color(c)
}
/// `hex(0xf0ad26)`.
pub const fn hex(hex: u32) -> Color {
    Color([(hex >> 16 & 255) as f32 / 255., (hex >> 8 & 255) as f32 / 255., (hex & 255) as f32 / 255., 1.])
}
/// `rgba(r,g,b,a)` with components up to 255 and alpha up to 1.
pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color([r / 255., g / 255., b / 255., a])
}

impl Color {
    pub const WHITE: Self = Self([1.; 4]);
    pub const CLEAR: Self = Self([0.; 4]);
    pub const BLACK: Self = Self([0., 0., 0., 1.]);
    pub fn alpha(self, a: f32) -> Self {
        let [r, g, b, x] = self.0;
        Self([r, g, b, x * a])
    }
    pub fn visible(self) -> bool {
        self.0[3] > 0.
    }
    /// Interpolation with premultiplied alpha, as CSS does.
    pub fn mix(self, other: Self, t: f32) -> Self {
        let (a, b) = (self.0, other.0);
        let alpha = a[3] + (b[3] - a[3]) * t;
        let mut c = [0.; 4];
        for (i, v) in c.iter_mut().enumerate().take(3) {
            let (x, y) = (a[i] * a[3], b[i] * b[3]);
            *v = if alpha > 0. {
                (x + (y - x) * t) / alpha
            } else {
                0.
            };
        }
        c[3] = alpha;
        Self(c)
    }
    /// Interpolation in Oklab, with premultiplied alpha.
    pub fn mix_oklab(self, other: Self, t: f32) -> Self {
        let lab = |c: [f32; 4]| {
            let [r, g, b] = [c[0], c[1], c[2]].map(|v| {
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            });
            let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_995 * b).cbrt();
            let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
            let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
            [
                0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
                1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
                0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
                c[3],
            ]
        };
        let [l, a, b, alpha] = Self(lab(self.0)).mix(Self(lab(other.0)), t).0;
        let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        let [r, g, b] = [
            4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
            -1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z,
            -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
        ]
        .map(|v| {
            let v = v.clamp(0., 1.);
            if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
        });
        Self([r, g, b, alpha])
    }

    /// `currentcolor` and `var()` are resolved by the caller.
    pub fn parse(text: &str) -> Option<Self> {
        let s = text.trim();
        if let Some(hex) = s.strip_prefix('#') {
            return Self::digits(hex);
        }
        let lower = s.to_ascii_lowercase();
        if let Some((name, rest)) = lower.split_once('(') {
            let body = rest.strip_suffix(')')?;
            let parts: Vec<&str> = body
                .split([',', '/', ' '])
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .collect();
            let number = |i: usize, scale: f32| -> Option<f32> {
                let p = parts.get(i)?;
                match p.strip_suffix('%') {
                    Some(v) => Some(v.parse::<f32>().ok()? / 100.),
                    None => Some(p.parse::<f32>().ok()? / scale),
                }
            };
            let alpha = if parts.len() > 3 { number(3, 1.)? } else { 1. }.clamp(0., 1.);
            return match name {
                "rgb" | "rgba" => {
                    let c = [number(0, 255.)?, number(1, 255.)?, number(2, 255.)?];
                    let [r, g, b] = c.map(|v| v.clamp(0., 1.));
                    Some(Self([r, g, b, alpha]))
                }
                "hsl" | "hsla" => {
                    let h = parts.first()?.trim_end_matches("deg").parse::<f32>().ok()?;
                    let (s, l) = (number(1, 100.)?.clamp(0., 1.), number(2, 100.)?.clamp(0., 1.));
                    let a = s * l.min(1. - l);
                    let f = |n: f32| {
                        let k = (n + h / 30.).rem_euclid(12.);
                        l - a * (k - 3.).min(9. - k).clamp(-1., 1.)
                    };
                    Some(Self([f(0.), f(8.), f(4.), alpha]))
                }
                _ => None,
            };
        }
        let hex = match lower.as_str() {
            "transparent" => return Some(Self::CLEAR),
            "white" => "fff",
            "black" => "000",
            "red" => "f00",
            "green" => "008000",
            "blue" => "00f",
            "yellow" => "ff0",
            "orange" => "ffa500",
            "gray" | "grey" => "808080",
            "silver" => "c0c0c0",
            "gold" => "ffd700",
            "navy" => "000080",
            "beige" => "f5f5dc",
            _ => return None,
        };
        Self::digits(hex)
    }

    fn digits(s: &str) -> Option<Self> {
        if !s.is_ascii() {
            return None;
        }
        let digit = |i: usize, n: usize| {
            let v = u32::from_str_radix(&s[i * n..(i + 1) * n], 16).ok()?;
            Some(v as f32 * if n == 1 { 17. } else { 1. } / 255.)
        };
        let n = match s.len() {
            3 | 4 => 1,
            6 | 8 => 2,
            _ => return None,
        };
        let a = if s.len() / n == 4 { digit(3, n)? } else { 1. };
        Some(Self([digit(0, n)?, digit(1, n)?, digit(2, n)?, a]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notations() {
        let c = |s| Color::parse(s).map(|c| c.0.map(|v| (v * 255.).round() as u8));
        assert_eq!(c("#fff2"), Some([255, 255, 255, 34]));
        assert_eq!(c("#0d141de0"), Some([13, 20, 29, 224]));
        assert_eq!(c("rgba(20,26,35,.966)"), Some([20, 26, 35, 246]));
        assert_eq!(c("rgb(50% 0 100 / 50%)"), Some([128, 0, 100, 128]));
        assert_eq!(c("hsl(120,100%,25%)"), Some([0, 128, 0, 255]));
        for s in ["#fff2", "#0d141de0", "#AbC", "#f0ad26"] {
            assert_eq!(Some(css(s)), Color::parse(s));
        }
        assert_eq!(Some(hex(0xf0ad26)), Color::parse("#f0ad26"));
        assert_eq!(Some(rgba(20., 26., 35., 0.966)), Color::parse("rgba(20,26,35,.966)"));
        assert_eq!(c("bogus"), None);
        assert_eq!(c("#12"), None);
        let faded = Color::parse("#f00").unwrap().mix(Color::CLEAR, 0.5);
        assert_eq!(faded.0, [1., 0., 0., 0.5]);
        // color-mix(in oklab, #f00, #00f) in a browser: rgb(140, 83, 162).
        let purple = Color::parse("#f00").unwrap().mix_oklab(Color::parse("#00f").unwrap(), 0.5);
        for (v, expected) in purple.0.iter().zip([140., 83., 162.]) {
            assert!((v * 255. - expected).abs() < 1., "{purple:?}");
        }
    }
}
