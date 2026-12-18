//! Loops, lookups and colour literals the ported train files share.

/// A colour literal. The web keeps colours as numbers, so they stay f64 here.
pub const fn rgb(c: u32) -> f64 {
    c as f64
}
/// `for (let i = from; i < to; i++)`.
pub fn count(from: f64, to: f64) -> impl Iterator<Item = f64> + Clone {
    stride(from, to, 1.)
}
/// `for (let i = from; i <= to; i++)`.
pub fn count_to(from: f64, to: f64) -> impl Iterator<Item = f64> + Clone {
    stride_to(from, to, 1.)
}
/// `for (let i = from; i < to; i += step)`, adding up like the web.
pub fn stride(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    std::iter::successors(Some(from), move |i| Some(i + step)).take_while(move |i| *i < to)
}
/// `for (let i = from; i <= to; i += step)`.
pub fn stride_to(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    std::iter::successors(Some(from), move |i| Some(i + step)).take_while(move |i| *i <= to)
}
/// `list[i]`, nothing when the index is outside.
pub fn at<T>(list: &[T], i: f64) -> Option<&T> {
    if i >= 0. && i.fract() == 0. { list.get(i as usize) } else { None }
}
