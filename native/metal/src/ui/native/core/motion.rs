//! Short colour changes of controls under the pointer.
use std::collections::HashMap;

const SECONDS: f32 = 0.16;

/// Amounts from 0 to 1 which follow a switch within 0.16 s. Without motion
/// they jump, so that still pictures are complete.
pub struct Motion<K> {
    pub enabled: bool,
    live: HashMap<K, (f32, bool)>,
}
impl<K> Default for Motion<K> {
    fn default() -> Self {
        Self { enabled: false, live: HashMap::new() }
    }
}
impl<K: std::hash::Hash + Eq + Copy> Motion<K> {
    pub fn amount(&mut self, key: K, on: bool) -> f32 {
        let end = f32::from(u8::from(on));
        if !self.enabled {
            return end;
        }
        match self.live.get_mut(&key) {
            Some(v) => {
                v.1 = on;
                ease(v.0)
            }
            None if on => {
                self.live.insert(key, (0., true));
                0.
            }
            None => 0.,
        }
    }
    /// Advance by a frame. Returns whether another frame will differ.
    pub fn step(&mut self, seconds: f32) -> bool {
        let by = seconds / SECONDS;
        let mut moving = false;
        for v in self.live.values_mut() {
            let next = (v.0 + if v.1 { by } else { -by }).clamp(0., 1.);
            moving |= next != v.0;
            v.0 = next;
        }
        self.live.retain(|_, v| v.0 > 0. || v.1);
        moving
    }
}
fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
