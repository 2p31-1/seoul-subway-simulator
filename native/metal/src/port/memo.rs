//! Values kept for as long as their owner lives: the `WeakMap<Course, …>`
//! and `WeakMap<Surfaces, …>` caches of the web code.
use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// One slot per type. Give every cache its own type:
/// `struct Crossings(Vec<Crossing>);` then
/// `course.memo.get(|| Crossings(find(course)))`.
/// A cache that changes holds a `RefCell` or `Cell` inside its type.
#[derive(Default)]
pub struct Memo(RefCell<HashMap<TypeId, Rc<dyn Any>>>);
impl Memo {
    /// The value, made on first use. `make` may use the memo itself.
    pub fn get<T: 'static>(&self, make: impl FnOnce() -> T) -> Rc<T> {
        if let Some(value) = self.peek() {
            return value;
        }
        let value = Rc::new(make());
        self.0.borrow_mut().insert(TypeId::of::<T>(), value.clone());
        value
    }
    pub fn peek<T: 'static>(&self) -> Option<Rc<T>> {
        self.0.borrow().get(&TypeId::of::<T>()).cloned().map(|v| v.downcast().unwrap())
    }
    pub fn set<T: 'static>(&self, value: T) -> Rc<T> {
        let value = Rc::new(value);
        self.0.borrow_mut().insert(TypeId::of::<T>(), value.clone());
        value
    }
    pub fn delete<T: 'static>(&self) {
        self.0.borrow_mut().remove(&TypeId::of::<T>());
    }
}
