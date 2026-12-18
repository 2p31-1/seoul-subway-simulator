//! Number and string semantics of JavaScript.
//!
//! The web computes in f64 and stores into typed arrays. Elementary
//! functions follow Chrome, whose last bits differ from the system libm, so
//! ported code calls these instead of the inherent `f64` methods. Plain
//! `+ - * / %`, `sqrt`, `abs`, `floor`, `ceil` and `trunc` are exact in both.
use std::collections::HashMap;
use std::hash::Hash;

pub const PI: f64 = std::f64::consts::PI;
pub const SQRT1_2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// `Number.EPSILON`.
pub const EPSILON: f64 = f64::EPSILON;

pub use seoul_math::{acos, asin, asinh, atan, atan2, cbrt, cos, exp, expm1, hypot, log, log1p, log2, log10, pow, sin, sinh, tan, tanh};

pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
pub fn abs(x: f64) -> f64 {
    x.abs()
}
pub fn floor(x: f64) -> f64 {
    x.floor()
}
pub fn ceil(x: f64) -> f64 {
    x.ceil()
}
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}
/// Halves round towards +∞, unlike `f64::round`.
pub fn round(x: f64) -> f64 {
    let up = x.ceil();
    if up - 0.5 > x { up - 1. } else { up }
}
pub fn sign(x: f64) -> f64 {
    if x > 0. {
        1.
    } else if x < 0. {
        -1.
    } else {
        x
    }
}
/// NaN wins and -0 < 0.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || a == b && a.is_sign_negative() {
        a
    } else {
        b
    }
}
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || a == b && a.is_sign_positive() {
        a
    } else {
        b
    }
}
pub fn min_of(list: impl IntoIterator<Item = f64>) -> f64 {
    list.into_iter().fold(f64::INFINITY, min)
}
pub fn max_of(list: impl IntoIterator<Item = f64>) -> f64 {
    list.into_iter().fold(f64::NEG_INFINITY, max)
}
/// `x | 0` and the conversion applied by every bitwise operator.
pub fn to_int32(x: f64) -> i32 {
    if x.abs() < 2147483648. {
        return x as i32;
    }
    if !x.is_finite() {
        return 0;
    }
    x.trunc().rem_euclid(4294967296.) as u64 as u32 as i32
}
pub fn to_uint32(x: f64) -> u32 {
    to_int32(x) as u32
}
/// `Math.imul`.
pub fn imul(a: i32, b: i32) -> i32 {
    a.wrapping_mul(b)
}
/// A condition on a number: 0, -0 and NaN are falsy.
pub fn truthy(x: f64) -> bool {
    x != 0. && !x.is_nan()
}
/// `a || b` on numbers.
pub fn or(a: f64, b: f64) -> f64 {
    if truthy(a) { a } else { b }
}

/// `String(x)` and template interpolation of a number.
pub fn string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0. { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0. {
        return "0".into();
    }
    // Both languages print the shortest digits that read back to x.
    let text = format!("{:e}", x.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap();
    let digits = mantissa.replace('.', "");
    let n = exponent.parse::<i32>().unwrap() + 1;
    let k = digits.len() as i32;
    let body = if k <= n && n <= 21 {
        digits + &"0".repeat((n - k) as usize)
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{}", "0".repeat(-n as usize), digits)
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        let rest = if k > 1 { format!(".{}", &digits[1..]) } else { String::new() };
        format!("{}{rest}e{sign}{}", &digits[..1], e.abs())
    };
    if x < 0. { format!("-{body}") } else { body }
}

/// `x.toFixed(digits)`: the exact value is rounded, ties away from zero.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return string(x);
    }
    // 1074 places hold any f64 exactly, so a tie is visible in the text.
    let exact = format!("{:.1074}", x.abs());
    let dot = exact.find('.').unwrap();
    let cut = dot + 1 + digits;
    let up = exact.as_bytes()[cut] >= b'5';
    let mut kept: Vec<u8> = exact.as_bytes()[..cut].to_vec();
    if up {
        let mut i = kept.len();
        loop {
            if i == 0 {
                kept.insert(0, b'1');
                break;
            }
            i -= 1;
            match kept[i] {
                b'.' => {}
                b'9' => kept[i] = b'0',
                _ => {
                    kept[i] += 1;
                    break;
                }
            }
        }
    }
    if digits == 0 {
        kept.pop();
    }
    let text = String::from_utf8(kept).unwrap();
    if x < 0. { format!("-{text}") } else { text }
}
/// `n.toString(16)` of a non-negative integer.
pub fn hex(x: f64) -> String {
    format!("{:x}", x as u64)
}
/// `String.prototype.length`, which counts UTF-16 units.
pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}
/// The order of `<` on strings and of `sort()` without a comparator.
pub fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
/// `list.sort((a, b) => number)`: stable, and NaN counts as equal.
pub fn sort_by<T>(list: &mut [T], order: impl Fn(&T, &T) -> f64) {
    list.sort_by(|a, b| {
        let d = order(a, b);
        if d < 0. {
            std::cmp::Ordering::Less
        } else if d > 0. {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
}

/// Map key with the equality of `Map`: NaN equals itself and -0 equals 0.
#[derive(Clone, Copy, Debug)]
pub struct Num(pub f64);
impl Num {
    fn bits(self) -> u64 {
        if self.0 == 0. {
            0
        } else if self.0.is_nan() {
            f64::NAN.to_bits()
        } else {
            self.0.to_bits()
        }
    }
}
impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }
}
impl Eq for Num {}
impl Hash for Num {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bits().hash(state);
    }
}

/// `Map` (and `Set` with `V = ()`): iterates in insertion order, and
/// replacing a value keeps the place of its key.
#[derive(Clone, Debug)]
pub struct Map<K, V> {
    at: HashMap<K, usize>,
    slots: Vec<Option<(K, V)>>,
}
impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Self { at: HashMap::new(), slots: Vec::new() }
    }
}
impl<K: Hash + Eq + Clone, V> Map<K, V> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn size(&self) -> usize {
        self.at.len()
    }
    pub fn is_empty(&self) -> bool {
        self.at.is_empty()
    }
    pub fn has<Q: ?Sized + Hash + Eq>(&self, key: &Q) -> bool
    where
        K: std::borrow::Borrow<Q>,
    {
        self.at.contains_key(key)
    }
    pub fn get<Q: ?Sized + Hash + Eq>(&self, key: &Q) -> Option<&V>
    where
        K: std::borrow::Borrow<Q>,
    {
        self.at.get(key).map(|i| &self.slots[*i].as_ref().unwrap().1)
    }
    pub fn get_mut<Q: ?Sized + Hash + Eq>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: std::borrow::Borrow<Q>,
    {
        self.at.get(key).map(|i| &mut self.slots[*i].as_mut().unwrap().1)
    }
    pub fn set(&mut self, key: K, value: V) {
        if let Some(i) = self.at.get(&key) {
            self.slots[*i].as_mut().unwrap().1 = value;
        } else {
            self.at.insert(key.clone(), self.slots.len());
            self.slots.push(Some((key, value)));
        }
    }
    /// The entry of a key, made when missing.
    pub fn entry(&mut self, key: K, make: impl FnOnce() -> V) -> &mut V {
        let i = match self.at.get(&key) {
            Some(i) => *i,
            None => {
                self.at.insert(key.clone(), self.slots.len());
                self.slots.push(Some((key, make())));
                self.slots.len() - 1
            }
        };
        &mut self.slots[i].as_mut().unwrap().1
    }
    pub fn delete<Q: ?Sized + Hash + Eq>(&mut self, key: &Q) -> Option<V>
    where
        K: std::borrow::Borrow<Q>,
    {
        let i = self.at.remove(key)?;
        let value = self.slots[i].take().map(|e| e.1);
        if self.slots.len() > 32 && self.slots.len() > 2 * self.at.len() {
            self.slots.retain(Option::is_some);
            for (i, slot) in self.slots.iter().enumerate() {
                *self.at.get_mut(&slot.as_ref().unwrap().0).unwrap() = i;
            }
        }
        value
    }
    pub fn clear(&mut self) {
        self.at.clear();
        self.slots.clear();
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|e| (&e.0, &e.1))
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|e| e.0)
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|e| e.1)
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.slots.iter_mut().flatten().map(|e| &mut e.1)
    }
}
impl<K: Hash + Eq + Clone> Map<K, ()> {
    /// `Set.add`. True when the key was not there.
    pub fn add(&mut self, key: K) -> bool {
        let fresh = !self.has(&key);
        if fresh {
            self.set(key, ());
        }
        fresh
    }
}
/// `Set`.
pub type Set<K> = Map<K, ()>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_like_javascript() {
        for (x, text) in [
            (0.1, "0.1"), (-0., "0"), (1e21, "1e+21"), (1.5e-7, "1.5e-7"), (123456789012345680000., "123456789012345680000"),
            (0.000001, "0.000001"), (-12.25, "-12.25"), (5e-324, "5e-324"), (100., "100"),
        ] {
            assert_eq!(string(x), text);
        }
        for (x, n, text) in [
            (0.5, 0, "1"), (2.5, 0, "3"), (-2.5, 0, "-3"), (1.005, 2, "1.00"), (9.995, 2, "9.99"), (99.95, 1, "100.0"),
            (0.15, 1, "0.1"), (1.25, 1, "1.3"), (-0.0000001, 2, "-0.00"), (-0., 1, "0.0"),
        ] {
            assert_eq!(to_fixed(x, n), text, "{x}");
        }
    }

    #[test]
    fn rounding_and_conversion_follow_javascript() {
        assert_eq!(round(-2.5), -2.);
        assert_eq!(round(2.5), 3.);
        assert_eq!(round(0.49999999999999994), 0.);
        assert!(round(-0.2).is_sign_negative());
        assert_eq!(to_int32(4294967297.5), 1);
        assert_eq!(to_int32(-2147483649.), 2147483647);
        assert_eq!(to_int32(f64::NAN), 0);
        assert!(max(0., -0.).is_sign_positive() && max(-0., 0.).is_sign_positive());
        assert!(min(f64::NAN, 1.).is_nan());
    }

    #[test]
    fn maps_keep_insertion_order() {
        let mut m = Map::new();
        for i in 0..100 {
            m.set(i, i);
        }
        for i in 0..90 {
            m.delete(&i);
        }
        m.set(95, 0);
        m.set(3, 3);
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), [90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 3]);
        assert_eq!(m.get(&95), Some(&0));
        let mut n = Map::new();
        n.set(Num(-0.), 1);
        assert!(n.has(&Num(0.)));
    }
}
