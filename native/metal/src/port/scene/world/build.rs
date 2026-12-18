//! Sections and stations built on worker threads, so that a frame never
//! waits for one unless it is asked to.
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

struct Queue<K> {
    jobs: VecDeque<(K, u64)>,
    closed: bool,
}
struct Shared<K> {
    queue: Mutex<Queue<K>>,
    ready: Condvar,
}
/// `None` when the job panicked.
type Done<K, T> = (K, u64, Option<T>);

/// Builds a `T` for each key asked for. A key that is cancelled while it is
/// being built never comes out, even if it is asked for again meanwhile;
/// what was built for it is left in `take_discarded`.
pub struct Builder<K, T> {
    shared: Arc<Shared<K>>,
    done: Receiver<Done<K, T>>,
    /// The ticket of the latest request of each key that is not out yet.
    waiting: HashMap<K, u64>,
    tickets: u64,
    discarded: Vec<T>,
    workers: Vec<JoinHandle<()>>,
}

impl<K: Copy + Eq + Hash + Send + 'static, T: Send + 'static> Builder<K, T> {
    pub fn new(threads: usize, make: impl Fn(K) -> T + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared { queue: Mutex::new(Queue { jobs: VecDeque::new(), closed: false }), ready: Condvar::new() });
        let make = Arc::new(make);
        let (send, done) = channel();
        let workers = (0..threads.max(1))
            .map(|i| {
                let (shared, make, send) = (shared.clone(), make.clone(), send.clone());
                let run = move || work(&shared, &*make, &send);
                std::thread::Builder::new().name(format!("scene-{i}")).spawn(run).expect("could not start a thread")
            })
            .collect();
        Self { shared, done, waiting: HashMap::new(), tickets: 0, discarded: Vec::new(), workers }
    }
    /// Requests are taken up in this order.
    pub fn request(&mut self, keys: impl IntoIterator<Item = K>) {
        let mut queue = self.shared.queue.lock().unwrap();
        for key in keys {
            if let std::collections::hash_map::Entry::Vacant(slot) = self.waiting.entry(key) {
                self.tickets += 1;
                slot.insert(self.tickets);
                queue.jobs.push_back((key, self.tickets));
            }
        }
        drop(queue);
        self.shared.ready.notify_all();
    }
    /// True when the key was still on its way; otherwise it is out already
    /// and belongs to the caller.
    pub fn cancel(&mut self, key: K) -> bool {
        let Some(ticket) = self.waiting.remove(&key) else { return false };
        self.shared.queue.lock().unwrap().jobs.retain(|j| j.1 != ticket);
        true
    }
    /// Pieces built in vain, for releasing what they hold. They turn up as
    /// `poll` and `wait` come across them.
    pub fn take_discarded(&mut self) -> Vec<T> {
        std::mem::take(&mut self.discarded)
    }
    pub fn pending(&self) -> usize {
        self.waiting.len()
    }
    fn accept(&mut self, (key, ticket, value): Done<K, T>) -> Option<(K, T)> {
        if self.waiting.get(&key) != Some(&ticket) {
            self.discarded.extend(value);
            return None;
        }
        self.waiting.remove(&key);
        Some((key, value.expect("a scene thread panicked")))
    }
    /// One finished piece, if there is any. Never waits.
    pub fn poll(&mut self) -> Option<(K, T)> {
        while let Ok(done) = self.done.try_recv() {
            if let Some(out) = self.accept(done) {
                return Some(out);
            }
        }
        None
    }
    /// The next piece, waiting for it. `None` when nothing is on its way.
    pub fn wait(&mut self) -> Option<(K, T)> {
        while !self.waiting.is_empty() {
            let done = self.done.recv().expect("the scene threads are gone");
            if let Some(out) = self.accept(done) {
                return Some(out);
            }
        }
        None
    }
}

fn work<K: Copy, T>(shared: &Shared<K>, make: &impl Fn(K) -> T, send: &Sender<Done<K, T>>) {
    loop {
        let mut queue = shared.queue.lock().unwrap();
        let (key, ticket) = loop {
            if queue.closed {
                return;
            }
            match queue.jobs.pop_front() {
                Some(job) => break job,
                None => queue = shared.ready.wait(queue).unwrap(),
            }
        };
        drop(queue);
        // A panic must reach the caller instead of leaving it waiting.
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make(key))).ok();
        if send.send((key, ticket, value)).is_err() {
            return;
        }
    }
}

impl<K, T> Drop for Builder<K, T> {
    fn drop(&mut self) {
        let mut queue = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        queue.closed = true;
        queue.jobs.clear();
        drop(queue);
        self.shared.ready.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn everything_requested_comes_out_once() {
        let mut b = Builder::new(3, |k: i64| k * k);
        b.request(0..200);
        b.request(100..300);
        let mut out: Vec<_> = std::iter::from_fn(|| b.wait()).collect();
        out.sort();
        assert_eq!(out, (0..300).map(|k| (k, k * k)).collect::<Vec<_>>());
        assert!(b.poll().is_none() && b.pending() == 0);
    }

    #[test]
    fn a_cancelled_piece_never_comes_out() {
        let gate = Arc::new(Mutex::new(()));
        let made = Arc::new(AtomicUsize::new(0));
        let held = gate.lock().unwrap();
        let mut b = {
            let (gate, made) = (gate.clone(), made.clone());
            Builder::new(1, move |k: i64| {
                let n = made.fetch_add(1, Ordering::SeqCst);
                drop(gate.lock().unwrap());
                (k, n)
            })
        };
        b.request([1, 2, 3]);
        while made.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        // 1 is being built, 2 and 3 are in the queue.
        assert!(b.cancel(1) && b.cancel(2) && !b.cancel(9));
        b.request([1]);
        drop(held);
        // The first piece 1 is thrown away. 2 was never started.
        assert_eq!(b.wait(), Some((3, (3, 1))));
        assert_eq!(b.take_discarded(), [(1, 0)]);
        assert_eq!(b.wait(), Some((1, (1, 2))));
        assert_eq!(b.wait(), None);
        assert!(!b.cancel(1));
    }

    #[test]
    #[should_panic(expected = "a scene thread panicked")]
    fn a_panic_reaches_the_caller() {
        let mut b = Builder::new(1, |k: i64| assert!(k > 5));
        b.request([1]);
        b.wait();
    }
}
