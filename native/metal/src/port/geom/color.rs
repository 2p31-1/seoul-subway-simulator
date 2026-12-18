use super::{Matrix3, Vector3, clamp, euclidean_modulo, lerp};
use crate::js;

/// Linear working colour, like `T.Color` with colour management on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}
impl Default for Color {
    fn default() -> Self {
        Self { r: 1., g: 1., b: 1. }
    }
}

/// What `new T.Color(value)` accepts: a hex number, CSS text or a colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shade<'a> {
    Hex(f64),
    Style(&'a str),
    Color(Color),
}
impl From<u32> for Shade<'_> {
    fn from(v: u32) -> Self {
        Self::Hex(v as f64)
    }
}
impl From<i32> for Shade<'_> {
    fn from(v: i32) -> Self {
        Self::Hex(v as f64)
    }
}
impl From<f64> for Shade<'_> {
    fn from(v: f64) -> Self {
        Self::Hex(v)
    }
}
impl<'a> From<&'a str> for Shade<'a> {
    fn from(v: &'a str) -> Self {
        Self::Style(v)
    }
}
impl<'a> From<&'a String> for Shade<'a> {
    fn from(v: &'a String) -> Self {
        Self::Style(v)
    }
}
impl From<Color> for Shade<'_> {
    fn from(v: Color) -> Self {
        Self::Color(v)
    }
}
impl From<&Color> for Shade<'_> {
    fn from(v: &Color) -> Self {
        Self::Color(*v)
    }
}

/// `new T.Color(value)`.
pub fn color<'a>(value: impl Into<Shade<'a>>) -> Color {
    Color::of(value)
}
/// `new T.Color(r, g, b)`.
pub const fn rgb(r: f64, g: f64, b: f64) -> Color {
    Color { r, g, b }
}

#[allow(non_snake_case)]
pub fn SRGBToLinear(c: f64) -> f64 {
    if c < 0.04045 { c * 0.0773993808 } else { js::pow(c * 0.9478672986 + 0.0521327014, 2.4) }
}
#[allow(non_snake_case)]
pub fn LinearToSRGB(c: f64) -> f64 {
    if c < 0.0031308 { c * 12.92 } else { 1.055 * js::pow(c, 0.41666) - 0.055 }
}

impl Color {
    pub fn of<'a>(value: impl Into<Shade<'a>>) -> Self {
        *Self::default().set(value)
    }
    pub fn set<'a>(&mut self, value: impl Into<Shade<'a>>) -> &mut Self {
        match value.into() {
            Shade::Hex(v) => self.set_hex(v),
            Shade::Style(v) => self.set_style(v),
            Shade::Color(c) => self.copy(c),
        }
    }
    pub fn copy(&mut self, c: Self) -> &mut Self {
        *self = c;
        self
    }
    pub fn set_scalar(&mut self, s: f64) -> &mut Self {
        self.set_rgb(s, s, s)
    }
    pub fn set_rgb(&mut self, r: f64, g: f64, b: f64) -> &mut Self {
        *self = Self { r, g, b };
        self
    }
    fn set_srgb(&mut self, r: f64, g: f64, b: f64) -> &mut Self {
        self.set_rgb(SRGBToLinear(r), SRGBToLinear(g), SRGBToLinear(b))
    }
    pub fn set_hex(&mut self, hex: f64) -> &mut Self {
        // The same 256 powers come up for every part of a scene.
        static LINEAR: std::sync::LazyLock<[f64; 256]> =
            std::sync::LazyLock::new(|| std::array::from_fn(|i| SRGBToLinear(i as f64 / 255.)));
        let hex = js::to_int32(hex.floor());
        let byte = |shift: i32| LINEAR[(hex >> shift & 255) as usize];
        self.set_rgb(byte(16), byte(8), byte(0))
    }
    pub fn set_hsl(&mut self, h: f64, s: f64, l: f64) -> &mut Self {
        let h = euclidean_modulo(h, 1.);
        let s = clamp(s, 0., 1.);
        let l = clamp(l, 0., 1.);
        if s == 0. {
            return self.set_rgb(l, l, l);
        }
        let hue = |p: f64, q: f64, mut t: f64| {
            if t < 0. {
                t += 1.;
            }
            if t > 1. {
                t -= 1.;
            }
            if t < 1. / 6. {
                p + (q - p) * 6. * t
            } else if t < 1. / 2. {
                q
            } else if t < 2. / 3. {
                p + (q - p) * 6. * (2. / 3. - t)
            } else {
                p
            }
        };
        let p = if l <= 0.5 { l * (1. + s) } else { l + s - (l * s) };
        let q = (2. * l) - p;
        self.set_rgb(hue(q, p, h + 1. / 3.), hue(q, p, h), hue(q, p, h - 1. / 3.))
    }
    /// An unreadable style leaves the colour unchanged, as in three.js.
    pub fn set_style(&mut self, style: &str) -> &mut Self {
        if let Some(hex) = style.strip_prefix('#') {
            if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                let n = u64::from_str_radix(hex, 16).unwrap_or(0);
                match hex.len() {
                    3 => return self.set_srgb((n >> 8 & 15) as f64 / 15., (n >> 4 & 15) as f64 / 15., (n & 15) as f64 / 15.),
                    6 => return self.set_hex(n as f64),
                    _ => {}
                }
            }
            return self;
        }
        if let Some((model, rest)) = style.split_once('(') {
            let Some((list, _)) = rest.split_once(')') else { return self };
            let parts: Vec<&str> = list.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return self;
            }
            let number = |text: &str| text.trim_end_matches('%').parse::<f64>().ok();
            let (Some(a), Some(b), Some(c)) = (number(parts[0]), number(parts[1]), number(parts[2])) else { return self };
            return match model {
                "rgb" | "rgba" if parts[0].ends_with('%') => {
                    self.set_srgb(js::min(100., a) / 100., js::min(100., b) / 100., js::min(100., c) / 100.)
                }
                "rgb" | "rgba" => self.set_srgb(js::min(255., a) / 255., js::min(255., b) / 255., js::min(255., c) / 255.),
                "hsl" | "hsla" => {
                    let Self { r, g, b } = *Self::default().set_hsl(a / 360., b / 100., c / 100.);
                    self.set_srgb(r, g, b)
                }
                _ => self,
            };
        }
        let name = style.to_lowercase();
        match NAMES.binary_search_by(|e| e.0.cmp(&name)) {
            Ok(i) => self.set_hex(NAMES[i].1 as f64),
            Err(_) => self,
        }
    }
    pub fn get_hex(&self) -> f64 {
        let byte = |v: f64| js::round(clamp(LinearToSRGB(v) * 255., 0., 255.));
        byte(self.r) * 65536. + byte(self.g) * 256. + byte(self.b)
    }
    pub fn get_hex_string(&self) -> String {
        format!("{:06x}", self.get_hex() as u32)
    }
    /// `getStyle()`.
    pub fn get_style(&self) -> String {
        let [r, g, b] = [self.r, self.g, self.b].map(|v| js::string(js::round(LinearToSRGB(v) * 255.)));
        format!("rgb({r},{g},{b})")
    }
    pub fn get_hsl(&self) -> (f64, f64, f64) {
        let Self { r, g, b } = *self;
        let max = js::max(js::max(r, g), b);
        let min = js::min(js::min(r, g), b);
        let l = (min + max) / 2.;
        if min == max {
            return (0., 0., l);
        }
        let delta = max - min;
        let s = if l <= 0.5 { delta / (max + min) } else { delta / (2. - max - min) };
        let h = if max == r {
            (g - b) / delta + if g < b { 6. } else { 0. }
        } else if max == g {
            (b - r) / delta + 2.
        } else {
            (r - g) / delta + 4.
        };
        (h / 6., s, l)
    }
    pub fn offset_hsl(&mut self, h: f64, s: f64, l: f64) -> &mut Self {
        let (a, b, c) = self.get_hsl();
        self.set_hsl(a + h, b + s, c + l)
    }
    pub fn add(&mut self, c: Self) -> &mut Self {
        self.set_rgb(self.r + c.r, self.g + c.g, self.b + c.b)
    }
    pub fn add_scalar(&mut self, s: f64) -> &mut Self {
        self.set_rgb(self.r + s, self.g + s, self.b + s)
    }
    pub fn multiply(&mut self, c: Self) -> &mut Self {
        self.set_rgb(self.r * c.r, self.g * c.g, self.b * c.b)
    }
    pub fn multiply_scalar(&mut self, s: f64) -> &mut Self {
        self.set_rgb(self.r * s, self.g * s, self.b * s)
    }
    pub fn lerp(&mut self, c: Self, t: f64) -> &mut Self {
        *self = *Self::default().lerp_colors(*self, c, t);
        self
    }
    pub fn lerp_colors(&mut self, a: Self, b: Self, t: f64) -> &mut Self {
        self.set_rgb(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t)
    }
    pub fn lerp_hsl(&mut self, c: Self, t: f64) -> &mut Self {
        let (a, b) = (self.get_hsl(), c.get_hsl());
        self.set_hsl(lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
    }
    pub fn convert_srgb_to_linear(&mut self) -> &mut Self {
        self.set_srgb(self.r, self.g, self.b)
    }
    pub fn convert_linear_to_srgb(&mut self) -> &mut Self {
        self.set_rgb(LinearToSRGB(self.r), LinearToSRGB(self.g), LinearToSRGB(self.b))
    }
    pub fn set_from_vector3(&mut self, v: Vector3) -> &mut Self {
        self.set_rgb(v.x, v.y, v.z)
    }
    pub fn apply_matrix3(&mut self, m: Matrix3) -> &mut Self {
        let v = *Vector3::new(self.r, self.g, self.b).apply_matrix3(m);
        self.set_from_vector3(v)
    }
    pub fn to_array(&self) -> [f64; 3] {
        [self.r, self.g, self.b]
    }
    pub fn from_array(&mut self, a: &[f64], offset: usize) -> &mut Self {
        self.set_rgb(a[offset], a[offset + 1], a[offset + 2])
    }
}

/// CSS colour names, sorted.
#[rustfmt::skip]
static NAMES: [(&str, u32); 148] = [
    ("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4), ("azure", 0xf0ffff),
    ("beige", 0xf5f5dc), ("bisque", 0xffe4c4), ("black", 0x000000), ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff),
    ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a), ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00),
    ("chocolate", 0xd2691e), ("coral", 0xff7f50), ("cornflowerblue", 0x6495ed), ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c),
    ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b), ("darkgoldenrod", 0xb8860b), ("darkgray", 0xa9a9a9),
    ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b), ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f),
    ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc), ("darkred", 0x8b0000), ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f),
    ("darkslateblue", 0x483d8b), ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f), ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3),
    ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff), ("dimgray", 0x696969), ("dimgrey", 0x696969), ("dodgerblue", 0x1e90ff),
    ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22), ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc),
    ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("gray", 0x808080), ("green", 0x008000),
    ("greenyellow", 0xadff2f), ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa), ("lavenderblush", 0xfff0f5),
    ("lawngreen", 0x7cfc00), ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6), ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff),
    ("lightgoldenrodyellow", 0xfafad2), ("lightgray", 0xd3d3d3), ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1),
    ("lightsalmon", 0xffa07a), ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa), ("lightslategray", 0x778899), ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xb0c4de), ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32), ("linen", 0xfaf0e6),
    ("magenta", 0xff00ff), ("maroon", 0x800000), ("mediumaquamarine", 0x66cdaa), ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3),
    ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371), ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc),
    ("mediumvioletred", 0xc71585), ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5),
    ("navajowhite", 0xffdead), ("navy", 0x000080), ("oldlace", 0xfdf5e6), ("olive", 0x808000), ("olivedrab", 0x6b8e23),
    ("orange", 0xffa500), ("orangered", 0xff4500), ("orchid", 0xda70d6), ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98),
    ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093), ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9), ("peru", 0xcd853f),
    ("pink", 0xffc0cb), ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6), ("purple", 0x800080), ("rebeccapurple", 0x663399),
    ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513), ("salmon", 0xfa8072),
    ("sandybrown", 0xf4a460), ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee), ("sienna", 0xa0522d), ("silver", 0xc0c0c0),
    ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd), ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa),
    ("springgreen", 0x00ff7f), ("steelblue", 0x4682b4), ("tan", 0xd2b48c), ("teal", 0x008080), ("thistle", 0xd8bfd8),
    ("tomato", 0xff6347), ("turquoise", 0x40e0d0), ("violet", 0xee82ee), ("wheat", 0xf5deb3), ("white", 0xffffff),
    ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32),
];
