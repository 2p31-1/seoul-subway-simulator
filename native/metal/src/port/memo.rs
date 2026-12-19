//! Values worked out once for a course or another owner and shared by the
//! threads that build chunks.
use crate::material::KeyHasher;
use std::any::{Any, TypeId};
use std::hash::{BuildHasher, BuildHasherDefault};
use std::sync::{Arc, OnceLock};

/// One slot per type: `struct Crossings(Vec<Crossing>);` then
/// `course.memo.get(|| Crossings(find(course)))`.
///
/// Slots are only ever added, so reading takes no lock and writes nothing:
/// threads asking for the same value do not slow each other down.
#[derive(Default)]
pub struct Memo([OnceLock<Box<Slot>>; 32]);
struct Slot {
    id: TypeId,
    value: OnceLock<Box<dyn Any + Send + Sync>>,
    next: OnceLock<Box<Slot>>,
}
impl Memo {
    /// `make` runs once; other threads wait for it. It may ask the memo for
    /// values of other types.
    pub fn get<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        self.arc(make).clone()
    }
    /// `get` for values asked at every distance.
    pub fn peek<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> &T {
        self.arc(make)
    }
    fn arc<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> &Arc<T> {
        let id = TypeId::of::<T>();
        let hash = BuildHasherDefault::<KeyHasher>::default().hash_one(id);
        let mut at = &self.0[(hash >> 59) as usize];
        loop {
            let slot = at.get_or_init(|| Box::new(Slot { id, value: OnceLock::new(), next: OnceLock::new() }));
            if slot.id == id {
                // Nothing but this value is locked while it is made.
                return slot.value.get_or_init(|| Box::new(Arc::new(make()))).downcast_ref().unwrap();
            }
            at = &slot.next;
        }
    }
}

#[test]
fn each_value_is_made_once() {
    struct A(u32);
    struct B(u32);
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let memo = Memo::default();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                let b = memo.get(|| {
                    MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    B(memo.get(|| A(20)).0 + 1)
                });
                assert_eq!(b.0, 21);
            });
        }
    });
    assert_eq!(MADE.load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(memo.peek(|| A(0)).0, 20);
}
