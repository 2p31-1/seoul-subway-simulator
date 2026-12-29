//! 서로 기대지 않는 셈을 여러 스레드에 나눈다. 돌려주는 차례와 값은 하나씩 셈한 것과 같다.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// 한 번에 가져가는 표본의 수. 역과 구내 옆의 표본이 훨씬 오래 걸리므로 미리 똑같이 나누지 않는다.
const CHUNK: usize = 128;

/// `(0..n).map(make).collect()`.
pub fn map<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    chunks(n, CHUNK, make)
}
/// `map`에서 하나하나가 오래 걸리는 셈.
pub fn few<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    chunks(n, 1, make)
}
fn chunks<T: Send>(n: usize, size: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let count = n.div_ceil(size);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(count);
    if cores < 2 {
        return (0..n).map(make).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done: Vec<(usize, Vec<T>)> = vec![];
        loop {
            let k = next.fetch_add(1, Relaxed);
            if k >= count {
                return done;
            }
            done.push((k, (k * size..n.min((k + 1) * size)).map(&make).collect()));
        }
    };
    let mut all = std::thread::scope(|s| {
        // 스레드를 더 만들지 못해도 부른 스레드가 끝까지 셈한다.
        let run = |_| std::thread::Builder::new().name("course".into()).stack_size(8 << 20).spawn_scoped(s, work).ok();
        let others: Vec<_> = (1..cores).filter_map(run).collect();
        let mut all = work();
        for job in others {
            all.extend(job.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        }
        all
    });
    all.sort_unstable_by_key(|(k, _)| *k);
    all.into_iter().flat_map(|(_, part)| part).collect()
}

#[test]
fn the_order_is_that_of_a_plain_loop() {
    for n in [0, 1, 127, 128, 129, 5000] {
        assert_eq!(map(n, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
        assert_eq!(few(n.min(300), |i| i), (0..n.min(300)).collect::<Vec<_>>());
    }
}
