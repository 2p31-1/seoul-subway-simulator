//! Values worked out once for a course or another owner and shared by the
//! threads that build chunks.
use std::any::{Any, TypeId};
use std::sync::{Arc, OnceLock, RwLock};

type Value = Arc<dyn Any + Send + Sync>;
/// One slot per type: `struct Crossings(Vec<Crossing>);` then
/// `course.memo.get(|| Crossings(find(course)))`. Take the `Arc` once
/// before a loop instead of asking inside it.
#[derive(Default)]
pub struct Memo(RwLock<Vec<(TypeId, Arc<OnceLock<Value>>)>>);
impl Memo {
    /// `make` runs once; other threads wait for it. It may ask the memo for
    /// values of other types.
    pub fn get<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        let id = TypeId::of::<T>();
        let find = |list: &[(TypeId, Arc<OnceLock<Value>>)]| list.iter().find(|e| e.0 == id).map(|e| e.1.clone());
        let known = find(&self.0.read().unwrap());
        let slot = known.unwrap_or_else(|| {
            let mut list = self.0.write().unwrap();
            find(&list).unwrap_or_else(|| {
                let slot = Arc::<OnceLock<Value>>::default();
                list.push((id, slot.clone()));
                slot
            })
        });
        // No lock on the list is held here.
        slot.get_or_init(|| Arc::new(make())).clone().downcast().unwrap()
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
}
