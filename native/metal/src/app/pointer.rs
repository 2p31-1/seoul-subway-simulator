//! Whether the pointer of the mouse is seen. During a trip it is not, unless
//! something has to be clicked.
use seoul_play::Pointer;
use winit::{
    dpi::LogicalPosition,
    window::{CursorGrabMode, Window},
};

/// What a window does with the pointer.
pub(super) trait Cursor {
    fn show(&self, on: bool);
    /// Keep the pointer where it is, and only tell how the mouse moves.
    /// Returns whether that worked.
    fn lock(&self) -> bool;
    fn free(&self);
    /// Put the pointer into the middle. Returns where that is.
    fn center(&self) -> Option<[f32; 2]>;
}
impl Cursor for Window {
    fn show(&self, on: bool) {
        self.set_cursor_visible(on);
    }
    fn lock(&self) -> bool {
        self.set_cursor_grab(CursorGrabMode::Locked).is_ok()
    }
    fn free(&self) {
        if let Err(e) = self.set_cursor_grab(CursorGrabMode::None) {
            eprintln!("마우스 포인터: {e}");
        }
    }
    fn center(&self) -> Option<[f32; 2]> {
        let size = self.inner_size().to_logical::<f64>(self.scale_factor());
        let at = LogicalPosition::new(size.width / 2., size.height / 2.);
        self.set_cursor_position(at).ok().map(|()| [at.x as f32, at.y as f32])
    }
}

/// How the window has the pointer now.
#[derive(Default)]
pub(super) struct Hold {
    now: Pointer,
    locked: bool,
    /// The pointer is over the contents of the window.
    pub inside: bool,
}
impl Hold {
    pub fn locked(&self) -> bool {
        self.locked
    }
    pub fn seen(&self) -> bool {
        self.now == Pointer::Shown
    }
    /// The look was wanted but the system does not keep the pointer.
    pub fn loose(&self) -> bool {
        self.now == Pointer::Held && !self.locked
    }
    /// Tells the window only of changes. Returns whether this was one, and
    /// where the pointer was put.
    pub fn set(&mut self, want: Pointer, cursor: &impl Cursor) -> Option<Option<[f32; 2]>> {
        if want == self.now {
            return None;
        }
        let seen = self.seen();
        self.now = want;
        if seen != self.seen() {
            cursor.show(self.seen());
        }
        if std::mem::take(&mut self.locked) {
            cursor.free();
        }
        let mut put = None;
        if want == Pointer::Held {
            // Else the buttons of the mouse would go to another window.
            if !self.inside {
                put = cursor.center();
                self.inside = put.is_some();
            }
            self.locked = self.inside && cursor.lock();
        }
        Some(put)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Told {
        calls: RefCell<Vec<&'static str>>,
        stubborn: bool,
    }
    impl Cursor for Told {
        fn show(&self, on: bool) {
            self.calls.borrow_mut().push(if on { "show" } else { "hide" });
        }
        fn lock(&self) -> bool {
            self.calls.borrow_mut().push("lock");
            !self.stubborn
        }
        fn free(&self) {
            self.calls.borrow_mut().push("free");
        }
        fn center(&self) -> Option<[f32; 2]> {
            self.calls.borrow_mut().push("center");
            Some([640., 360.])
        }
    }
    impl Told {
        fn since(&self) -> Vec<&'static str> {
            std::mem::take(&mut self.calls.borrow_mut())
        }
    }

    #[test]
    fn the_window_hears_of_changes_once() {
        use Pointer::*;
        let (mut hold, told) = (Hold { inside: true, ..Hold::default() }, Told::default());
        assert!(hold.set(Shown, &told).is_none() && told.since().is_empty());
        for (want, calls) in [
            (Hidden, &["hide"][..]),
            (Held, &["lock"]),
            (Hidden, &["free"]),
            (Held, &["lock"]),
            (Shown, &["show", "free"]),
            (Held, &["hide", "lock"]),
            (Shown, &["show", "free"]),
            (Hidden, &["hide"]),
            (Shown, &["show"]),
        ] {
            assert_eq!(hold.set(want, &told), Some(None), "{want:?}");
            assert_eq!(told.since(), calls, "{want:?}");
            assert_eq!((hold.seen(), hold.locked()), (want == Shown, want == Held));
            assert!(hold.set(want, &told).is_none() && told.since().is_empty(), "{want:?}");
        }
    }
    /// A pointer elsewhere comes into the window before it is kept there, and
    /// one which cannot be kept is only hidden.
    #[test]
    fn a_pointer_elsewhere_is_fetched() {
        let (mut hold, told) = (Hold::default(), Told { stubborn: true, ..Told::default() });
        assert_eq!(hold.set(Pointer::Held, &told), Some(Some([640., 360.])));
        assert_eq!(told.since(), ["hide", "center", "lock"]);
        assert!(hold.loose() && !hold.locked() && !hold.seen());
        hold.set(Pointer::Shown, &told);
        assert_eq!(told.since(), ["show"]);
    }
}
