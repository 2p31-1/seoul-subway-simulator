//! CSS colours.

/// Straight sRGB components and alpha, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub [f32; 4]);
impl Color {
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

    /// `currentcolor` and `var()` are resolved by the caller.
    pub fn parse(text: &str) -> Option<Self> {
        let s = text.trim();
        if let Some(hex) = s.strip_prefix('#') {
            return Self::hex(hex);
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
        Self::hex(hex)
    }

    fn hex(s: &str) -> Option<Self> {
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
        assert_eq!(c("bogus"), None);
        assert_eq!(c("#12"), None);
        let faded = Color::parse("#f00").unwrap().mix(Color::CLEAR, 0.5);
        assert_eq!(faded.0, [1., 0., 0., 0.5]);
    }
}
