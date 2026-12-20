//! Short changes of controls: they give way while held, and their colours
//! follow a new state within a moment.
use super::layout::{Content, Picture, Tree};
use crate::canvas::color::Color;
use std::{collections::HashMap, hash::Hash};

pub const SECONDS: f32 = 0.16;

struct Tint {
    from: Vec<Color>,
    to: Vec<Color>,
    time: f32,
    /// Of the whole way.
    seconds: f32,
    seen: bool,
}
impl Tint {
    fn now(&self) -> Vec<Color> {
        let t = ease(self.time);
        self.to.iter().enumerate().map(|(i, &to)| self.from.get(i).map_or(to, |from| from.mix(to, t))).collect()
    }
}
/// Colours which follow those of the last frame within a moment, as
/// `transition` does: `begin`, `follow` for each control, then `end`.
pub struct Tints<K>(HashMap<K, Tint>);
impl<K> Default for Tints<K> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}
impl<K: Hash + Eq> Tints<K> {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// Returns whether another frame will differ.
    pub fn step(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        for t in self.0.values_mut().filter(|t| t.time < 1.) {
            t.time = (t.time + seconds / t.seconds).min(1.);
            moving = true;
        }
        moving
    }
    pub fn begin(&mut self) {
        self.0.values_mut().for_each(|t| t.seen = false);
    }
    /// Colours to show on the way to `to`, or None when these are reached.
    /// A control which was not there before has its own at once.
    pub fn follow(&mut self, key: K, to: Vec<Color>, seconds: f32) -> Option<Vec<Color>> {
        let Some(t) = self.0.get_mut(&key) else {
            self.0.insert(key, Tint { from: Vec::new(), to, time: 1., seconds, seen: true });
            return None;
        };
        if t.to != to {
            *t = Tint { from: t.now(), to, time: 0., seconds, seen: true };
        }
        t.seen = true;
        (t.time < 1.).then(|| t.now())
    }
    pub fn end(&mut self) {
        self.0.retain(|_, t| t.seen);
    }
}

/// cubic-bezier(x1, y1, x2, y2) of CSS.
pub fn bezier([x1, y1, x2, y2]: [f32; 4], x: f32) -> f32 {
    let at = |a: f32, b: f32, u: f32| 3. * (1. - u) * (1. - u) * u * a + 3. * (1. - u) * u * u * b + u * u * u;
    let (mut lo, mut hi) = (0f32, 1f32);
    for _ in 0..16 {
        let u = (lo + hi) / 2.;
        if at(x1, x2, u) < x { lo = u } else { hi = u }
    }
    at(y1, y2, (lo + hi) / 2.)
}
/// Amounts from 0 to 1 which follow a switch, and colours which follow those
/// of the last frame. Without motion they jump, so that still pictures are
/// complete.
pub struct Motion<K> {
    pub enabled: bool,
    live: HashMap<K, (f32, bool)>,
    /// By control, and which one of those with the same action.
    tints: Tints<(K, usize)>,
}
impl<K> Default for Motion<K> {
    fn default() -> Self {
        Self { enabled: false, live: HashMap::new(), tints: Tints::default() }
    }
}
impl<K: Hash + Eq + Copy> Motion<K> {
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
        self.tints.step(seconds) || moving
    }
    /// Give the buttons of a new tree colours on the way to their own:
    /// background, border, two shadows and letters. Icons of the colour of
    /// the letters have it from the button and follow. Whatever has another
    /// one changes at once, as it does without a `transition` of its own.
    pub fn tint(&mut self, tree: &mut Tree<K>) {
        if !self.enabled {
            self.tints.clear();
            return;
        }
        self.tints.begin();
        let mut count: HashMap<K, usize> = HashMap::new();
        for i in 0..tree.nodes.len() {
            let Some(action) = tree.nodes[i].action.filter(|_| tree.nodes[i].button) else { continue };
            let nth = count.entry(action).or_default();
            let key = (action, *nth);
            *nth += 1;
            let (mut letters, mut icon) = (None, None);
            colours(tree, i, &mut |c, text| _ = if text { &mut letters } else { &mut icon }.get_or_insert(*c));
            let ink = letters.or(icon);
            let s = &tree.nodes[i].style;
            let to = [s.background, s.border_color, s.shadow[0].color, s.shadow[1].color].into_iter().chain(ink).collect();
            let Some(now) = self.tints.follow(key, to, SECONDS) else { continue };
            let s = &mut tree.nodes[i].style;
            (s.background, s.border_color, s.shadow[0].color, s.shadow[1].color) = (now[0], now[1], now[2], now[3]);
            colours(tree, i, &mut |c, _| {
                if Some(*c) == ink {
                    *c = now[4];
                }
            });
        }
        self.tints.end();
    }
}
/// The colours of texts (true) and icons of a box and of those inside,
/// except for other buttons.
fn colours<A>(tree: &mut Tree<A>, index: usize, each: &mut impl FnMut(&mut Color, bool)) {
    match &mut tree.nodes[index].content {
        Content::Text(items) => items.iter_mut().for_each(|i| each(&mut i.style.color, true)),
        Content::Picture(Picture::Drawing { shapes, .. }) => {
            let mut new = shapes.to_vec();
            let mut same = true;
            for s in &mut new {
                for c in s.fill.iter_mut().chain(s.stroke.as_mut().map(|s| &mut s.color)) {
                    let old = *c;
                    each(c, false);
                    same &= *c == old;
                }
            }
            if !same {
                *shapes = new.into();
            }
        }
        _ => (),
    }
    for k in 0..tree.nodes[index].children.len() {
        let child = tree.nodes[index].children[k];
        if !tree.nodes[child].button {
            colours(tree, child, each);
        }
    }
}
/// The `ease` of CSS: a curve through (0.25, 0.1) and (0.25, 1).
fn ease(x: f32) -> f32 {
    if x <= 0. || x >= 1. {
        return x.clamp(0., 1.);
    }
    let at = |a: f32, b: f32, t: f32| 3. * a * t * (1. - t) * (1. - t) + 3. * b * t * t * (1. - t) + t * t * t;
    let (mut low, mut high) = (0., 1.);
    for _ in 0..20 {
        let t = (low + high) / 2.;
        if at(0.25, 0.25, t) < x { low = t } else { high = t }
    }
    at(0.1, 1., (low + high) / 2.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_is_that_of_css() {
        // From Chromium: getComputedStyle of a paused transition.
        for (x, y) in [(0., 0.), (0.25, 0.4085), (0.5, 0.8024), (0.75, 0.9604), (1., 1.)] {
            assert!((ease(x) - y).abs() < 0.001, "{x}: {}", ease(x));
        }
    }
}
