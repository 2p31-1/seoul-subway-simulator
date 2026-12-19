//! src/seoul/driving-keys.ts
use crate::train::handle_layout::HandleLayout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotchAction {
    Power,
    Brake,
    MasterUp,
    MasterDown,
    Center,
    ReleaseBrake,
    ApplyBrake,
}

/// W/S and the large touch controls always span both ranges. On a two-handle
/// desk the master stops at coast and a brake application drops traction.
/// Reserve emergency for B or slash, including when holding at full service.
pub fn next_notch(n: i32, action: NotchAction, layout: HandleLayout) -> i32 {
    use NotchAction::*;
    let twin = layout == HandleLayout::Twin;
    match action {
        Center => n - n.signum(),
        ReleaseBrake if n < 0 => n + 1,
        ReleaseBrake => n,
        ApplyBrake if n > -8 => n.min(0) - 1,
        MasterDown if twin => n - (n > 0) as i32,
        MasterUp if twin && n < 0 => n,
        Power | MasterUp => (n + 1).min(5),
        Brake | MasterDown if n > -8 => n - 1,
        ApplyBrake | Brake | MasterDown => n,
    }
}

const FIRST: f64 = 310.;
const REPEAT: f64 = 135.;

/// One repeat owner across keyboard and pointer. Letting go of an older
/// key must not cancel a newer hold. Timing is independent of OS key repeat,
/// frame rate, and the simulated clock multiplier. Times are in ms.
#[derive(Clone, Debug)]
pub struct NotchHold<K> {
    held: Option<(K, NotchAction, f64)>,
}
impl<K> Default for NotchHold<K> {
    fn default() -> Self {
        Self { held: None }
    }
}
impl<K: PartialEq> NotchHold<K> {
    /// The step to take now, unless this key is the owner already.
    pub fn press(&mut self, key: K, action: NotchAction, now: f64) -> Option<NotchAction> {
        if self.held.as_ref().is_some_and(|h| h.0 == key) {
            return None;
        }
        self.held = Some((key, action, now + FIRST));
        Some(action)
    }
    /// The repeated step due by now. After a hitch the steps missed are
    /// dropped, never taken in a burst.
    pub fn due(&mut self, now: f64) -> Option<NotchAction> {
        let (_, action, at) = self.held.as_mut().filter(|h| h.2 <= now)?;
        *at = if now - *at > REPEAT { now } else { *at } + REPEAT;
        Some(*action)
    }
    pub fn release(&mut self) {
        self.held = None;
    }
    pub fn release_key(&mut self, key: &K) {
        self.held.take_if(|h| h.0 == *key);
    }
}
