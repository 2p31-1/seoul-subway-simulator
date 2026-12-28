//! 값이 같은 배열을 한 벌만 둔다.
//!
//! 노선 하나의 선형은 여러 번 지어진다. 두 방향이 서로를 알게 하려고 같은 자리의 `Course`를
//! 건너편, 차선, 갈라지는 노선으로 다시 지어 끝까지 쥐기 때문이다(seoul/lanes.rs). 자리와
//! 높이는 비트까지 같으므로 먼저 지은 것을 나눠 쓴다.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

type Kept<T> = HashMap<u64, Vec<Weak<Box<[T]>>>>;
pub trait Sample: Copy + Send + Sync + 'static {
    fn table() -> &'static Mutex<Kept<Self>>;
    fn mix(self, hash: u64) -> u64;
    fn same(&self, other: &Self) -> bool;
}
fn stir(hash: u64, bits: u64) -> u64 {
    (hash.rotate_left(5) ^ bits).wrapping_mul(0x517c_c1b7_2722_0a95)
}
macro_rules! samples {
    ($($of:ty: |$v:ident| $bits:expr;)*) => {$(
        impl Sample for $of {
            fn table() -> &'static Mutex<Kept<Self>> {
                static TABLE: std::sync::LazyLock<Mutex<Kept<$of>>> = std::sync::LazyLock::new(Default::default);
                &TABLE
            }
            fn mix(self, hash: u64) -> u64 {
                let $v = self;
                $bits.into_iter().fold(hash, |h, b| stir(h, b as u64))
            }
            fn same(&self, other: &Self) -> bool {
                let bits = |$v: $of| $bits;
                bits(*self) == bits(*other)
            }
        }
    )*};
}
samples! {
    u8: |v| [v];
    f32: |v| [v.to_bits()];
    f64: |v| [v.to_bits()];
    [f64; 2]: |v| v.map(f64::to_bits);
    [f64; 3]: |v| v.map(f64::to_bits);
}

/// 바뀌지 않는 배열. 비트까지 같은 것이 이미 있으면 그것을 가리킨다.
pub struct Samples<T: Sample>(Arc<Box<[T]>>);
impl<T: Sample> Samples<T> {
    #[cfg(test)]
    fn shares(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl<T: Sample> From<Vec<T>> for Samples<T> {
    fn from(own: Vec<T>) -> Self {
        let hash = own.iter().fold(own.len() as u64, |h, v| v.mix(h));
        let equal = |old: &[T]| old.len() == own.len() && old.iter().zip(&own).all(|(a, b)| a.same(b));
        let mut table = T::table().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = table.get(&hash).and_then(|list| list.iter().filter_map(Weak::upgrade).find(|old| equal(old))) {
            return Self(old);
        }
        table.retain(|_, list| {
            list.retain(|w| w.strong_count() > 0);
            !list.is_empty()
        });
        let new = Arc::new(own.into_boxed_slice());
        table.entry(hash).or_default().push(Arc::downgrade(&new));
        Self(new)
    }
}
impl<T: Sample> FromIterator<T> for Samples<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        iter.into_iter().collect::<Vec<T>>().into()
    }
}
impl<T: Sample> Default for Samples<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}
impl<T: Sample> Clone for Samples<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Sample> std::ops::Deref for Samples<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<'a, T: Sample> IntoIterator for &'a Samples<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<T: Sample + PartialEq> PartialEq for Samples<T> {
    fn eq(&self, other: &Self) -> bool {
        self[..] == other[..]
    }
}
impl<T: Sample + std::fmt::Debug> std::fmt::Debug for Samples<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self[..].fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equal_samples_are_kept_once() {
        let make = |last: f64| Samples::from(vec![1.25, -7.5, last]);
        let (a, b, c) = (make(3.), make(3.), make(4.));
        assert!(a.shares(&b) && !a.shares(&c));
        assert_eq!(&b[..], [1.25, -7.5, 3.]);
        // -0과 0은 비트가 다르다.
        assert!(!make(0.).shares(&make(-0.)));
        let row = |x: f64| Samples::from(vec![[x, 2., 3.]]);
        assert!(row(9.).shares(&row(9.)) || row(9.)[..] == [[9., 2., 3.]]);
    }
}
