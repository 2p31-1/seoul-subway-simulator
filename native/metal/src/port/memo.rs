//! Values worked out once for a course or another owner and shared by the
//! threads that build chunks.
use std::any::{Any, TypeId};
use std::sync::{Arc, RwLock};

/// One slot per type: `struct Crossings(Vec<Crossing>);` then
/// `course.memo.get(|| Crossings(find(course)))`. Take the `Arc` once
/// before a loop instead of asking inside it.
#[derive(Default)]
pub struct Memo(RwLock<Vec<(TypeId, Arc<dyn Any + Send + Sync>)>>);
impl Memo {
    /// `make` may use the memo itself. Two threads may both compute a new
    /// value; they get the same one back.
    pub fn get<T: Send + Sync + 'static>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        let find = |list: &[(TypeId, Arc<dyn Any + Send + Sync>)]| {
            list.iter().find(|e| e.0 == TypeId::of::<T>()).map(|e| e.1.clone().downcast::<T>().unwrap())
        };
        if let Some(value) = find(&self.0.read().unwrap()) {
            return value;
        }
        let value = Arc::new(make());
        let mut list = self.0.write().unwrap();
        if let Some(value) = find(&list) {
            return value;
        }
        list.push((TypeId::of::<T>(), value.clone()));
        value
    }
}
