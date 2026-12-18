//! Small things the ported train files share.

/// A colour literal. The web keeps colours as numbers, so they stay f64 here.
pub const fn rgb(c: u32) -> f64 {
    c as f64
}
/// `list[i]`, nothing when the index is outside.
pub fn at<T>(list: &[T], i: f64) -> Option<&T> {
    if i >= 0. && i.fract() == 0. { list.get(i as usize) } else { None }
}
