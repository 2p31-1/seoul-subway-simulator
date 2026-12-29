//! 서로 기대지 않는 셈을 여러 스레드에 나눈다. 돌려주는 차례와 값은 하나씩 셈한 것과 같다.
use std::{
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::{Duration, Instant},
};

/// 한 번에 가져가는 표본의 수. 역과 구내 옆의 표본이 훨씬 오래 걸리므로 미리 똑같이 나누지 않는다.
const CHUNK: usize = 128;
/// 남은 셈이 이보다 짧을 듯하면 나누지 않는다. 스레드를 만들고 기다리는 일이 더 걸린다.
const SHORT: Duration = Duration::from_millis(3);

/// `(0..n).map(make).collect()`.
pub fn map<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    chunks(n, CHUNK, make)
}
/// `map`에서 하나하나가 오래 걸리는 셈.
pub fn few<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    chunks(n, 1, make)
}
fn chunks<T: Send>(n: usize, size: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    // 첫 묶음은 부른 스레드가 하면서 얼마나 걸리는지 본다.
    let start = Instant::now();
    let mut out: Vec<T> = (0..n.min(size)).map(&make).collect();
    let count = n.div_ceil(size);
    if count < 2 || start.elapsed() * (count - 1) as u32 <= SHORT {
        out.extend((out.len()..n).map(make));
        return out;
    }
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(count - 1);
    if cores < 2 {
        out.extend((out.len()..n).map(make));
        return out;
    }
    let next = AtomicUsize::new(1);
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
    out.extend(all.into_iter().flat_map(|(_, part)| part));
    out
}

#[test]
fn the_order_is_that_of_a_plain_loop() {
    for n in [0, 1, 127, 128, 129, 5000] {
        assert_eq!(map(n, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
        assert_eq!(few(n.min(300), |i| i), (0..n.min(300)).collect::<Vec<_>>());
        // 오래 걸리는 셈은 스레드에 나뉜다.
        let slow = |i: usize| {
            std::thread::sleep(Duration::from_micros(if i % 128 == 0 { 4000 } else { 0 }));
            i
        };
        assert_eq!(map(n, slow), (0..n).collect::<Vec<_>>());
    }
}
