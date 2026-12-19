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
    BackTab,
    PageUp,
    PageDown,
}
impl Key {
    /// From a W3C `KeyboardEvent.code`.
    pub fn parse(code: &str, shift: bool) -> Option<Self> {
        Some(match code {
            "ArrowLeft" => Self::Left,
            "ArrowRight" => Self::Right,
            "ArrowUp" => Self::Up,
            "ArrowDown" => Self::Down,
            "Home" => Self::Home,
            "End" => Self::End,
            "Backspace" => Self::Back,
            "Delete" => Self::Delete,
            "Enter" | "NumpadEnter" => Self::Enter,
            "Space" => Self::Space,
            "Escape" => Self::Escape,
            "Tab" if shift => Self::BackTab,
            "Tab" => Self::Tab,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            _ => return None,
        })
    }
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
    /// The digit before, if it belongs to the same number.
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
            Part::Hour => ((h + by).rem_euclid(24), m),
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
    /// Digits fill the part and then go on to the next, as in Chrome.
    pub fn insert(&mut self, text: &str) {
        for c in text.chars() {
            let afternoon = self.minutes >= 720;
            let (h, m) = (self.minutes / 60 % 12, self.minutes % 60);
            match (self.part, c.to_digit(10)) {
                (Part::Noon, _) => {
                    let after = match c {
                        '오' | '1' => false,
                        '2' => true,
                        _ => continue,
                    };
                    self.minutes = u32::from(after) * 720 + h * 60 + m;
                }
                // No hour yet.
                (Part::Hour, Some(0)) if self.digit.is_none() => self.digit = Some(0),
                (Part::Hour, Some(d)) => {
                    let first = self.digit.take();
                    self.minutes = m + 60 * match first.map_or(d, |f| f * 10 + d) {
                        hour @ 13.. => hour,
                        hour => u32::from(afternoon) * 12 + hour % 12,
                    };
                    if first.is_some() || d > 1 { self.part = Part::Minute } else { self.digit = Some(d) }
                }
                // Always the last two.
                (Part::Minute, Some(d)) => {
                    self.minutes = self.minutes / 60 * 60 + self.digit.map_or(d, |f| f * 10 + d).min(59);
                    self.digit = Some(d);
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
    fn times_change_as_in_chrome() {
        // What an <input type=time> held after each key.
        let after = |from: &str, part, keys: &str| {
            let mut c = Clock::new(from, part);
            let each = keys.chars().map(|k| {
                match k {
                    '+' => _ = c.key(Key::Up),
                    '-' => _ = c.key(Key::Down),
                    '>' => _ = c.key(Key::Right),
                    _ => c.insert(&k.to_string()),
                }
                c.time()
            });
            each.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(after("12:00", Part::Noon, "-++12p"), "00:00 12:00 00:00 00:00 12:00 12:00");
        assert_eq!(after("12:00", Part::Hour, "--+++"), "11:00 10:00 11:00 12:00 13:00");
        assert_eq!(after("23:00", Part::Hour, "++-"), "00:00 01:00 00:00");
        assert_eq!(after("12:59", Part::Minute, "+--"), "12:00 12:59 12:58");
        assert_eq!(after("12:00", Part::Hour, "215"), "14:00 14:01 14:15");
        assert_eq!(after("12:00", Part::Hour, "135"), "13:00 13:00 13:05");
        assert_eq!(after("15:20", Part::Hour, "1278"), "13:20 12:20 12:07 12:59");
        assert_eq!(after("15:20", Part::Hour, "0905"), "15:20 21:20 21:00 21:05");
        assert_eq!(after("15:20", Part::Minute, "6123"), "15:06 15:59 15:12 15:23");
        assert_eq!(after("15:20", Part::Hour, "1-1>4"), "13:20 12:20 13:20 13:20 13:04");
        assert_eq!(after("09:20", Part::Hour, "15"), "01:20 15:20");
        assert_eq!(after("09:20", Part::Hour, "12"), "01:20 00:20");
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
        c.insert("1");
        assert_eq!(c.time(), "07:00");
        c.key(Key::Down);
        assert_eq!(c.time(), "19:00");
    }
}
