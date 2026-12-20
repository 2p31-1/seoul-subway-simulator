//! Typing into fields.
use std::ops::Range;

/// One line of text with a caret, and the syllable being composed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    text: String,
    /// In characters.
    caret: usize,
    /// Where the marked text ends on the side without the caret.
    anchor: Option<usize>,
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
    /// The marked characters, if there are any.
    pub fn marked(&self) -> Option<Range<usize>> {
        let anchor = self.anchor.filter(|&a| a != self.caret && self.composing.is_empty())?;
        Some(anchor.min(self.caret)..anchor.max(self.caret))
    }
    pub fn marked_text(&self) -> Option<String> {
        self.marked().map(|r| self.text[self.byte(r.start)..self.byte(r.end)].to_owned())
    }
    fn mark(&mut self, r: Range<usize>) {
        (self.anchor, self.caret) = (Some(r.start), r.end);
    }
    pub fn mark_all(&mut self) {
        self.settle();
        self.mark(0..self.text.chars().count());
    }
    /// Mark the word at a character, or the space between two.
    pub fn mark_word(&mut self, at: usize) {
        let all: Vec<char> = self.text.chars().collect();
        let Some(&c) = all.get(at.min(all.len().saturating_sub(1))) else { return };
        let at = at.min(all.len() - 1);
        let other = |d: &char| d.is_whitespace() != c.is_whitespace();
        let start = all[..at].iter().rposition(other).map_or(0, |i| i + 1);
        let end = all[at..].iter().position(other).map_or(all.len(), |i| at + i);
        self.mark(start..end);
    }
    /// Remove the marked text. Returns whether there was any.
    pub fn erase(&mut self) -> bool {
        let Some(r) = self.marked() else {
            self.anchor = None;
            return false;
        };
        self.text.replace_range(self.byte(r.start)..self.byte(r.end), "");
        (self.caret, self.anchor) = (r.start, None);
        true
    }
    /// Where an arrow leads from the caret.
    fn beyond(&self, back: bool, reach: Reach) -> usize {
        let n = self.text.chars().count();
        match reach {
            Reach::Letter if back => self.caret.saturating_sub(1),
            Reach::Letter => (self.caret + 1).min(n),
            Reach::End if back => 0,
            Reach::End => n,
            Reach::Word => {
                let all: Vec<char> = self.text.chars().collect();
                let step = |at: usize| if back { at.checked_sub(1) } else { (at < n).then_some(at) };
                let mut at = self.caret;
                // Over the space, then over the word.
                for space in [true, false] {
                    while let Some(i) = step(at).filter(|&i| all[i].is_whitespace() == space) {
                        at = if back { i } else { i + 1 };
                    }
                }
                at
            }
        }
    }
    /// An arrow, or with `erase` the key which removes what it would pass.
    /// `extend` keeps what is marked and goes on with it.
    pub fn go(&mut self, back: bool, reach: Reach, act: Go) {
        self.settle();
        let to = self.beyond(back, reach);
        match act {
            Go::Move => match self.marked() {
                Some(r) if reach == Reach::Letter => (self.caret, self.anchor) = (if back { r.start } else { r.end }, None),
                _ => (self.caret, self.anchor) = (to, None),
            },
            Go::Extend => {
                self.anchor = self.anchor.or(Some(self.caret));
                self.caret = to;
            }
            Go::Erase => {
                if self.marked().is_none() {
                    self.anchor = Some(to);
                }
                self.erase();
            }
        }
    }
    pub fn insert(&mut self, text: &str) {
        self.composing.clear();
        self.erase();
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        self.text.insert_str(self.byte(self.caret), &text);
        self.caret += text.chars().count();
    }
    pub fn compose(&mut self, text: &str) {
        if !text.is_empty() {
            self.erase();
        }
        self.composing = text.into();
    }
    /// Keep the unfinished syllable as it is, e.g. when the field is left.
    pub fn settle(&mut self) {
        if !self.composing.is_empty() {
            let text = std::mem::take(&mut self.composing);
            self.insert(&text);
        }
    }
    /// The whole text, as the keyboard of a phone reports it.
    pub fn replace(&mut self, text: &str) {
        *self = Self { text: text.into(), caret: text.chars().count(), ..Self::default() };
    }
    /// Put the caret somewhere. A drag marks what lies between.
    pub fn place(&mut self, caret: usize, drag: bool) {
        self.anchor = if drag { self.anchor.or(Some(self.caret)) } else { None };
        self.caret = caret.min(self.text.chars().count());
    }
    /// Returns whether the key means something in a field.
    pub fn key(&mut self, key: Key) -> bool {
        let (back, reach, act) = match key {
            Key::Back => (true, Reach::Letter, Go::Erase),
            Key::Delete => (false, Reach::Letter, Go::Erase),
            Key::Left => (true, Reach::Letter, Go::Move),
            Key::Right => (false, Reach::Letter, Go::Move),
            Key::Home => (true, Reach::End, Go::Move),
            Key::End => (false, Reach::End, Go::Move),
            _ => return false,
        };
        self.go(back, reach, act);
        true
    }
}

/// How far an arrow goes: a letter, with the option key a word, with the
/// command key to the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Letter,
    Word,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    Move,
    Extend,
    Erase,
}
/// What the keyboard does with marked text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    All,
    Cut,
    /// Backwards or not, how far, and what for.
    Go(bool, Reach, Go),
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
/// Noon, hour and minute of a time with blanks, such as "오후 --:20".
pub fn parts(shown: &str) -> Option<[&str; 3]> {
    let (noon, rest) = shown.split_once(' ')?;
    let (h, m) = rest.split_once(':')?;
    Some([noon, h, m])
}
/// A time of day being typed, shown with twelve hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    minutes: u32,
    /// Parts which were erased.
    blank: [bool; 3],
    pub part: Part,
    /// The digit before, if it belongs to the same number.
    digit: Option<u32>,
}
impl Clock {
    pub fn new(time: &str, part: Part) -> Self {
        let number = |s: &str| s.parse().unwrap_or(0);
        if let Some([noon, h, m]) = parts(time) {
            let after = u32::from(noon == "오후") * 720;
            return Self { minutes: after + number(h) % 12 * 60 + number(m), blank: [noon, h, m].map(|p| p == "--"), part, digit: None };
        }
        let (h, m) = time.split_once(':').unwrap_or_default();
        Self { minutes: (number(h) * 60 + number(m)) % 1440, blank: [false; 3], part, digit: None }
    }
    /// What the field is worth: nothing as long as a part of it is blank.
    pub fn time(&self) -> String {
        if self.blank.contains(&true) { String::new() } else { format!("{:02}:{:02}", self.minutes / 60, self.minutes % 60) }
    }
    /// What the field shows: the time, or else its [`parts`].
    pub fn shown(&self) -> String {
        if !self.blank.contains(&true) {
            return self.time();
        }
        let noon = if self.minutes < 720 { "오전" } else { "오후" };
        let all = [noon.into(), format!("{:02}", (self.minutes / 60 + 11) % 12 + 1), format!("{:02}", self.minutes % 60)];
        let [noon, h, m] = std::array::from_fn(|i| if self.blank[i] { "--" } else { &*all[i] });
        format!("{noon} {h}:{m}")
    }
    fn erase(&mut self) {
        self.blank[self.part as usize] = true;
        self.digit = None;
        self.minutes = match self.part {
            Part::Noon => self.minutes % 720,
            Part::Hour => self.minutes / 720 * 720 + self.minutes % 60,
            Part::Minute => self.minutes / 60 * 60,
        };
    }
    fn step(&mut self, by: i32) {
        if std::mem::take(&mut self.blank[self.part as usize]) {
            // A blank part begins at one of its ends.
            let up = by > 0;
            let (half, h, m) = (self.minutes / 720, self.minutes / 60 % 12, self.minutes % 60);
            let (half, h, m) = match self.part {
                Part::Noon => (u32::from(!up), h, m),
                Part::Hour => (half, u32::from(up), m),
                Part::Minute => (half, h, if up { 0 } else { 59 }),
            };
            self.minutes = half * 720 + h * 60 + m;
            return;
        }
        let (h, m) = ((self.minutes / 60) as i32, (self.minutes % 60) as i32);
        // Over noon or midnight a blank half of the day becomes the morning.
        let over = self.part == Part::Hour && h % 12 == if by > 0 { 11 } else { 0 };
        let (h, m) = match self.part {
            Part::Noon => ((h + 12) % 24, m),
            Part::Hour => ((h + by).rem_euclid(24), m),
            Part::Minute => (h, (m + by).rem_euclid(60)),
        };
        self.minutes = (h * 60 + m) as u32 % if self.blank[0] { 720 } else { 1440 };
        if over {
            self.blank[0] = false;
        }
    }
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            // There is no next part, and the number goes on.
            Key::Right if self.part == Part::Minute => return true,
            Key::Up => self.step(1),
            Key::Down => self.step(-1),
            Key::Left => self.part = if self.part == Part::Minute { Part::Hour } else { Part::Noon },
            Key::Right => self.part = if self.part == Part::Noon { Part::Hour } else { Part::Minute },
            Key::Back | Key::Delete => self.erase(),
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
                    self.blank[0] = false;
                }
                // No hour yet.
                (Part::Hour, Some(0)) if self.digit.is_none() => self.digit = Some(0),
                (Part::Hour, Some(d)) => {
                    let first = self.digit.take();
                    self.minutes = m + 60 * match first.map_or(d, |f| f * 10 + d) {
                        hour @ 13.. => {
                            self.blank[0] = false;
                            hour
                        }
                        hour => u32::from(afternoon) * 12 + hour % 12,
                    };
                    self.blank[1] = false;
                    if first.is_some() || d > 1 { self.part = Part::Minute } else { self.digit = Some(d) }
                }
                // Always the last two.
                (Part::Minute, Some(d)) => {
                    self.minutes = self.minutes / 60 * 60 + self.digit.map_or(d, |f| f * 10 + d).min(59);
                    self.blank[2] = false;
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
        assert_eq!(after("19:59", Part::Minute, "1>1"), "19:01 19:01 19:11");
        assert_eq!(after("09:20", Part::Hour, "15"), "01:20 15:20");
        assert_eq!(after("09:20", Part::Hour, "12"), "01:20 00:20");
    }

    #[test]
    fn parts_of_a_time_are_erased_as_in_chrome() {
        let after = |from: &str, keys: &str| {
            let mut c = Clock::new(from, Part::Noon);
            let each = keys.chars().map(|k| {
                match k {
                    '+' => _ = c.key(Key::Up),
                    '-' => _ = c.key(Key::Down),
                    '>' => _ = c.key(Key::Right),
                    '<' => _ = c.key(Key::Left),
                    'x' => _ = c.key(Key::Back),
                    _ => c.insert(&k.to_string()),
                }
                // The field may be left in between.
                assert_eq!(Clock::new(&c.shown(), c.part), Clock { digit: None, ..c });
                c.time()
            });
            each.collect::<Vec<_>>().join(" ")
        };
        assert_eq!((after("15:20", "x+").as_str(), after("15:20", "x-").as_str()), (" 03:20", " 15:20"));
        assert_eq!((after("09:20", "x2").as_str(), after("09:20", "x1").as_str()), (" 21:20", " 09:20"));
        assert_eq!(after("15:20", ">x+"), "15:20  13:20");
        assert_eq!(after("15:20", ">x--"), "15:20  12:20 11:20");
        assert_eq!(after("09:20", ">x++"), "09:20  01:20 02:20");
        assert_eq!(after("15:20", ">>x+"), "15:20 15:20  15:00");
        assert_eq!(after("15:20", ">>x-"), "15:20 15:20  15:59");
        assert_eq!(after("15:20", ">x17"), "15:20  13:20 17:20");
        assert_eq!(after("09:20", ">x14"), "09:20  01:20 14:20");
        assert_eq!(after("15:20", ">x07"), "15:20   19:20");
        assert_eq!(after("15:20", ">>x123"), "15:20 15:20  15:01 15:12 15:23");
        assert_eq!(after("15:20", ">1x5"), "15:20 13:20  17:20");
        assert_eq!(after("15:20", "x>x14"), "    14:20");
        assert_eq!(after("12:20", "x>-+"), "  11:20 12:20");
        assert_eq!((after("11:20", "x>++").as_str(), after("23:20", "x>+").as_str()), ("  00:20 01:20", "  00:20"));
        assert_eq!((after("00:20", "x>+-").as_str(), after("15:20", "x>x--").as_str()), ("   ", "    11:20"));
        // Each part on its own.
        assert!(after("15:20", "x>x>x5<2<<2").ends_with("  14:05"));
    }

    #[test]
    fn marked_text_is_replaced() {
        let mut l = Line::default();
        l.insert("서울역 133 앞");
        let marked = |l: &Line| l.marked_text().unwrap_or_default();
        l.go(true, Reach::Word, Go::Extend);
        assert_eq!(marked(&l), "앞");
        l.go(true, Reach::Word, Go::Extend);
        assert_eq!((marked(&l).as_str(), l.caret()), ("133 앞", 4));
        // An arrow leaves the marked text at its end on that side.
        l.key(Key::Right);
        assert_eq!((l.marked(), l.caret()), (None, 9));
        l.mark_word(5);
        assert_eq!(marked(&l), "133");
        l.compose("ㄱ");
        l.compose("강");
        l.insert("강");
        assert_eq!((l.shown().as_str(), l.caret()), ("서울역 강 앞", 5));
        l.place(1, false);
        l.place(3, true);
        l.place(4, true);
        assert_eq!(marked(&l), "울역 ");
        l.key(Key::Back);
        assert_eq!((l.shown().as_str(), l.caret()), ("서강 앞", 1));
        l.go(false, Reach::End, Go::Erase);
        assert_eq!(l.shown(), "서");
        l.mark_all();
        assert!(l.erase() && l.shown().is_empty() && !l.erase());
        l.mark_word(0);
        assert_eq!(l.marked(), None);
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
