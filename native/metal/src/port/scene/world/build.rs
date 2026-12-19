//! Sections and stations built on worker threads, so that a frame never
//! waits for one unless it is asked to.
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

/// Requests leave the queue by rank, then in the order they were made.
type Ticket = (u8, u64);
struct Queue<K, J> {
    jobs: BTreeMap<Ticket, (K, J)>,
    closed: bool,
}
struct Shared<K, J> {
    queue: Mutex<Queue<K, J>>,
    ready: Condvar,
}
/// `None` when the job panicked.
type Done<K, T> = (K, Ticket, Option<T>);

/// Builds a `T` for each key asked for, from a `J` given with it. A key that is cancelled while it is
/// being built never comes out, even if it is asked for again meanwhile;
/// what was built for it is left in `take_discarded`.
pub struct Builder<K, J, T> {
    shared: Arc<Shared<K, J>>,
    done: Receiver<Done<K, T>>,
    /// The ticket of the latest request of each key that is not out yet.
    waiting: HashMap<K, Ticket>,
    tickets: u64,
    /// Built, but not yet their turn.
    ready: BTreeMap<Ticket, (K, T)>,
    discarded: Vec<T>,
    workers: Vec<JoinHandle<()>>,
}

impl<K: Copy + Eq + Hash + Send + 'static, J: Send + 'static, T: Send + 'static> Builder<K, J, T> {
    pub fn new(threads: usize, make: impl Fn(K, J) -> T + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared { queue: Mutex::new(Queue { jobs: BTreeMap::new(), closed: false }), ready: Condvar::new() });
        let make = Arc::new(make);
        let (send, done) = channel();
        let workers = (0..threads.max(1))
            .map(|i| {
                let (shared, make, send) = (shared.clone(), make.clone(), send.clone());
                let run = move || work(&shared, &*make, &send);
                std::thread::Builder::new().name(format!("scene-{i}")).spawn(run).expect("could not start a thread")
            })
            .collect();
        Self { shared, done, waiting: HashMap::new(), tickets: 0, ready: BTreeMap::new(), discarded: Vec::new(), workers }
    }
    /// The lowest rank is taken up first. A key already on its way stays as
    /// it is.
    pub fn request(&mut self, key: K, rank: u8, job: J) {
        if let std::collections::hash_map::Entry::Vacant(slot) = self.waiting.entry(key) {
            self.tickets += 1;
            let ticket = (rank, self.tickets);
            slot.insert(ticket);
            self.shared.queue.lock().unwrap().jobs.insert(ticket, (key, job));
            self.shared.ready.notify_one();
        }
    }
    /// Whether a request of this rank or a lower one is still on its way.
    pub fn owes(&self, rank: u8) -> bool {
        self.waiting.values().any(|t| t.0 <= rank)
    }
    pub fn waits_for(&self, key: K) -> bool {
        self.waiting.contains_key(&key)
    }
    /// True when the key was still on its way; otherwise it is out already
    /// and belongs to the caller.
    pub fn cancel(&mut self, key: K) -> bool {
        let Some(ticket) = self.waiting.remove(&key) else { return false };
        self.shared.queue.lock().unwrap().jobs.remove(&ticket);
        self.discarded.extend(self.ready.remove(&ticket).map(|r| r.1));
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
    fn accept(&mut self, (key, ticket, value): Done<K, T>) {
        if self.waiting.get(&key) == Some(&ticket) {
            self.ready.insert(ticket, (key, value.expect("a scene thread panicked")));
        } else {
            self.discarded.extend(value);
        }
    }
    /// The piece whose turn it is, if it has been built.
    fn next(&mut self) -> Option<(K, T)> {
        let first = *self.waiting.values().min()?;
        let out = self.ready.remove(&first)?;
        self.waiting.remove(&out.0);
        Some(out)
    }
    /// One finished piece, if there is any. Never waits. Pieces come out in
    /// the order of their requests, however long each has taken: the order
    /// of the models settles which of two transparent faces is drawn first.
    pub fn poll(&mut self) -> Option<(K, T)> {
        while let Ok(done) = self.done.try_recv() {
            self.accept(done);
        }
        self.next()
    }
    /// The next piece, waiting for it. `None` when nothing is on its way.
    pub fn wait(&mut self) -> Option<(K, T)> {
        loop {
            if let Some(out) = self.next() {
                return Some(out);
            }
            if self.waiting.is_empty() {
                return None;
            }
            let done = self.done.recv().expect("the scene threads are gone");
            self.accept(done);
        }
    }
}

fn work<K: Copy, J, T>(shared: &Shared<K, J>, make: &impl Fn(K, J) -> T, send: &Sender<Done<K, T>>) {
    loop {
        let mut queue = shared.queue.lock().unwrap();
        let (ticket, (key, job)) = loop {
            if queue.closed {
                return;
            }
            match queue.jobs.pop_first() {
                Some(job) => break job,
                None => queue = shared.ready.wait(queue).unwrap(),
            }
        };
        drop(queue);
        // A panic must reach the caller instead of leaving it waiting.
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make(key, job))).ok();
        if send.send((key, ticket, value)).is_err() {
            return;
        }
    }
}

impl<K, J, T> Drop for Builder<K, J, T> {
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
        let mut b = Builder::new(3, |k: i64, ()| k * k);
        (0..200).chain(100..300).for_each(|k| b.request(k, 0, ()));
        let out: Vec<_> = std::iter::from_fn(|| b.wait()).collect();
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
            Builder::new(1, move |k: i64, ()| {
                let n = made.fetch_add(1, Ordering::SeqCst);
                drop(gate.lock().unwrap());
                (k, n)
            })
        };
        (1..4).for_each(|k| b.request(k, 0, ()));
        while made.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        // 1 is being built, 2 and 3 are in the queue.
        assert!(b.cancel(1) && b.cancel(2) && !b.cancel(9));
        b.request(1, 0, ());
        // 4 has to let 5 pass.
        b.request(4, 1, ());
        b.request(5, 0, ());
        drop(held);
        // The first piece 1 is thrown away. 2 was never started.
        assert_eq!(b.wait(), Some((3, (3, 1))));
        assert_eq!(b.take_discarded(), [(1, 0)]);
        assert_eq!(b.wait(), Some((1, (1, 2))));
        assert!(!b.waits_for(1) && b.waits_for(4));
        assert_eq!(b.wait(), Some((5, (5, 3))));
        assert_eq!(b.wait(), Some((4, (4, 4))));
        assert_eq!(b.wait(), None);
        assert!(!b.cancel(1));
    }

    #[test]
    #[should_panic(expected = "a scene thread panicked")]
    fn a_panic_reaches_the_caller() {
        let mut b = Builder::new(1, |k: i64, ()| assert!(k > 5));
        b.request(1, 0, ());
        b.wait();
    }
}
