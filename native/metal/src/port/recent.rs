//! 선로와 거리만으로 정해지는 값을 스레드마다 최근 것만 남긴다. 한 자리의 간격과 옆 선로는 서로를 불러 가며
//! 셈하므로, 한 번 물을 때에도 같은 값을 여러 번 셈했다.
//!
//! 표의 크기는 정해져 있고 자리가 겹치면 새 값이 덮는다. 스레드끼리 나누지 않으므로 잠그지 않는다.
use std::cell::Cell;
use std::thread::LocalKey;

/// 선형의 번호(`Course::id`), 거리의 비트, 값. 번호 0은 빈 칸이다.
type Entry<T> = (u64, u64, T);
type Table<T, const N: usize> = [Cell<Entry<T>>; N];

/// 한 표를 나눠 쓰는 값들.
#[derive(Clone, Copy)]
pub enum Road {
    Gap,
    Siding,
    FarSiding,
}
thread_local! {
    // 24 KB와 12 KB.
    static ROADS: Table<f64, 1024> = const { [const { Cell::new((0, 0, 0.)) }; 1024] };
    static FOURS: Table<Option<[f64; 3]>, 256> = const { [const { Cell::new((0, 0, None)) }; 256] };
}
/// `make`는 선형과 `d`만 보아야 한다. 그 안에서 같은 표를 다시 물어도 된다.
fn known<T: Copy + 'static, const N: usize>(table: &'static LocalKey<Table<T, N>>, id: u64, d: f64, make: impl FnOnce() -> T) -> T {
    let bits = d.to_bits();
    let at = ((bits ^ id).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize % N;
    let (whose, place, value) = table.with(|t| t[at].get());
    if whose == id && place == bits {
        return value;
    }
    let value = make();
    table.with(|t| t[at].set((id, bits, value)));
    value
}
/// `course`는 선형의 번호이다.
pub fn road(course: u64, which: Road, d: f64, make: impl FnOnce() -> f64) -> f64 {
    known(&ROADS, course * 4 + which as u64, d, make)
}
/// 네 선로의 자리(seoul/map/l1.rs의 `four`).
pub fn four(course: u64, d: f64, make: impl FnOnce() -> Option<[f64; 3]>) -> Option<[f64; 3]> {
    known(&FOURS, course, d, make)
}

#[test]
fn a_value_is_kept_for_its_own_course_and_place() {
    let ask = |course: u64, which: Road, d: f64, v: f64| road(course, which, d, || v);
    assert_eq!(ask(1, Road::Gap, 5., 4.), 4.);
    assert_eq!(ask(1, Road::Gap, 5., 9.), 4.);
    assert_eq!(ask(2, Road::Gap, 5., 9.), 9.);
    assert_eq!(ask(1, Road::Siding, 5., 7.), 7.);
    // 0과 -0은 다른 자리이고, 값은 비트까지 그대로다.
    assert_eq!(ask(1, Road::Gap, 0., -0.).to_bits(), (-0f64).to_bits());
    assert_eq!(ask(1, Road::Gap, 0., 1.).to_bits(), (-0f64).to_bits());
    assert_eq!(ask(1, Road::Gap, -0., 1.), 1.);
    // 표보다 많이 물어도 틀린 값은 나오지 않고, 셈하는 동안 같은 표를 다시 물을 수 있다.
    for i in 0..5000 {
        let d = f64::from(i) * 0.5;
        assert_eq!(road(3, Road::Gap, d, || ask(3, Road::Siding, d, d) + 1.), d + 1.);
    }
}
