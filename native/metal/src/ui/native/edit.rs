//! Typing into fields.

/// One line of text with a caret, and the syllable being composed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    text: String,
    /// In characters.
    caret: usize,
    composing: String,
}
impl Line {
    /// The text as it is seen, with the unfinished syllable.
    pub fn shown(&self) -> String {
        let mut s = self.text.clone();
        s.insert_str(self.byte(self.caret), &self.composing);
        s
    }
    pub fn caret(&self) -> usize {
        self.caret + self.composing.chars().count()
    }
    fn byte(&self, at: usize) -> usize {
        self.text.char_indices().nth(at).map_or(self.text.len(), |c| c.0)
    }
    pub fn insert(&mut self, text: &str) {
        self.composing.clear();
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        self.text.insert_str(self.byte(self.caret), &text);
        self.caret += text.chars().count();
    }
    pub fn compose(&mut self, text: &str) {
        self.composing = text.into();
    }
    /// Keep the unfinished syllable as it is, e.g. when the field is left.
    pub fn settle(&mut self) {
        let text = std::mem::take(&mut self.composing);
        self.insert(&text);
    }
    /// The whole text, as the keyboard of a phone reports it.
    pub fn replace(&mut self, text: &str) {
        *self = Self { text: text.into(), caret: text.chars().count(), composing: String::new() };
    }
    pub fn place(&mut self, caret: usize) {
        self.caret = caret.min(self.text.chars().count());
    }
    /// Returns whether the key means something in a field.
    pub fn key(&mut self, key: Key) -> bool {
        let n = self.text.chars().count();
        match key {
            Key::Back if self.caret > 0 => {
                self.caret -= 1;
                let at = self.byte(self.caret);
                self.text.remove(at);
            }
            Key::Delete if self.caret < n => {
                let at = self.byte(self.caret);
                self.text.remove(at);
            }
            Key::Left => self.caret = self.caret.saturating_sub(1),
            Key::Right => self.caret = (self.caret + 1).min(n),
            Key::Home => self.caret = 0,
            Key::End => self.caret = n,
            Key::Back | Key::Delete => (),
            _ => return false,
        }
        true
    }
}

/// Keys which fields and lists understand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Back,
    Delete,
    Enter,
    Space,
    Escape,
    Tab,
}

/// Part of a time which takes the next digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Noon,
    Hour,
    Minute,
}
/// A time of day being typed, shown with twelve hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    minutes: u32,
    pub part: Part,
    /// First of two digits.
    digit: Option<u32>,
}
impl Clock {
    pub fn new(time: &str, part: Part) -> Self {
        let (h, m) = time.split_once(':').unwrap_or_default();
        let number = |s: &str| s.parse().unwrap_or(0);
        Self { minutes: (number(h) * 60 + number(m)) % 1440, part, digit: None }
    }
    pub fn time(&self) -> String {
        format!("{:02}:{:02}", self.minutes / 60, self.minutes % 60)
    }
    fn step(&mut self, by: i32) {
        let (h, m) = ((self.minutes / 60) as i32, (self.minutes % 60) as i32);
        let (h, m) = match self.part {
            Part::Noon => ((h + 12) % 24, m),
            Part::Hour => (h / 12 * 12 + (h % 12 + by).rem_euclid(12), m),
            Part::Minute => (h, (m + by).rem_euclid(60)),
        };
        self.minutes = (h * 60 + m) as u32;
    }
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Up => self.step(1),
            Key::Down => self.step(-1),
            Key::Left => self.part = if self.part == Part::Minute { Part::Hour } else { Part::Noon },
            Key::Right => self.part = if self.part == Part::Noon { Part::Hour } else { Part::Minute },
            _ => return false,
        }
        self.digit = None;
        true
    }
    /// Digits fill the part and then go on to the next.
    pub fn insert(&mut self, text: &str) {
        for c in text.chars() {
            let afternoon = self.minutes >= 720;
            let (h, m) = (self.minutes / 60 % 12, self.minutes % 60);
            match (self.part, c.to_digit(10)) {
                (Part::Noon, _) => {
                    let after = match c {
                        '오' | 'a' | 'A' | 'ㅁ' => false,
                        'p' | 'P' | 'ㅔ' => true,
                        _ => continue,
                    };
                    self.minutes = u32::from(after) * 720 + h * 60 + m;
                }
                (Part::Hour, Some(d)) => {
                    let first = self.digit.take();
                    let hour = first.map_or(d, |f| f * 10 + d).min(12);
                    self.minutes = u32::from(afternoon) * 720 + hour % 12 * 60 + m;
                    if first.is_some() || d > 1 { self.part = Part::Minute } else { self.digit = Some(d) }
                }
                (Part::Minute, Some(d)) => {
                    let first = self.digit.take();
                    self.minutes = self.minutes / 60 * 60 + first.map_or(d, |f| f * 10 + d).min(59);
                    if first.is_none() && d < 6 {
                        self.digit = Some(d);
                    }
                }
                _ => (),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn korean_is_composed_at_the_caret() {
        let mut l = Line::default();
        l.compose("ㄱ");
        l.compose("강");
        assert_eq!((l.shown().as_str(), l.caret()), ("강", 1));
        l.insert("강");
        l.compose("남");
        assert_eq!(l.shown(), "강남");
        l.insert("남");
        assert!(l.key(Key::Left));
        l.insert("동");
        assert_eq!((l.shown().as_str(), l.caret()), ("강동남", 2));
        l.key(Key::Back);
        l.key(Key::Delete);
        l.key(Key::Delete);
        assert_eq!(l.shown(), "강");
        assert!(!l.key(Key::Enter));
        l.compose("변");
        l.settle();
        l.insert("역");
        assert_eq!(l.shown(), "강변역");
    }

    #[test]
    fn times_are_typed_by_part() {
        let mut c = Clock::new("12:00", Part::Hour);
        c.insert("07");
        assert_eq!((c.time().as_str(), c.part), ("19:00", Part::Minute));
        c.insert("5");
        c.insert("9");
        assert_eq!(c.time(), "19:59");
        c.key(Key::Up);
        assert_eq!(c.time(), "19:00");
        c.key(Key::Left);
        c.key(Key::Left);
        c.insert("a");
        assert_eq!(c.time(), "07:00");
        c.key(Key::Down);
        assert_eq!(c.time(), "19:00");
    }
}
