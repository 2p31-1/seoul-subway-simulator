//! What the sheet "이름과 마크" shows and asks for. The names, the pictures and
//! their files are the owner's; this only has what the last answer said.
use crate::{act::Word, canvas::surface::Image, edit::Line};

/// Said where files are chosen.
pub const RIGHTS: &str = "쓸 권리가 있는 이름과 그림만 넣어 주세요.";

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// The sheet opens or closes.
    Open,
    Close,
    /// Another operator or preset of the lists.
    Operator(usize),
    Preset(usize),
    /// The text of a line has changed.
    Word(Word, String),
    /// Choose a file for one of the four places, or empty it.
    Mark(usize),
    NoMark(usize),
    Plain,
    Copy,
    Import,
    Export,
    Remove,
}

/// A place for a picture.
#[derive(Clone)]
pub struct Place {
    pub name: &'static str,
    pub image: Option<(Image, u64)>,
    /// The names on a dark ground are shown on one.
    pub dark: bool,
}
#[derive(Clone, Default)]
pub struct Names {
    pub operators: Vec<String>,
    pub operator: usize,
    /// Korean and English, and what stands there without a change.
    pub names: [String; 2],
    pub plain: [String; 2],
    pub places: Vec<Place>,
    /// The front of a train and the sign of a station.
    pub preview: Option<(Image, u64)>,
    /// The first one comes with the app and cannot be changed.
    pub presets: Vec<String>,
    pub preset: usize,
}
impl Names {
    /// Nothing of the operator was changed.
    pub fn is_plain(&self) -> bool {
        self.names == self.plain && self.places.iter().all(|p| p.image.is_none())
    }
    pub fn text(&self, word: Word) -> &str {
        match word {
            Word::Korean => &self.names[0],
            Word::English => &self.names[1],
            Word::Preset => self.presets.get(self.preset).map_or("", |p| p),
        }
    }
}

/// The open sheet: the last answer, and what is typed.
#[derive(Default)]
pub struct Sheet {
    pub names: Names,
    lines: [Line; 3],
}
impl Sheet {
    pub fn line(&self, word: Word) -> &Line {
        &self.lines[word as usize]
    }
    pub fn line_mut(&mut self, word: Word) -> &mut Line {
        &mut self.lines[word as usize]
    }
    /// A new answer. The line which is typed in keeps its caret, and stays
    /// empty although the plain name counts then.
    pub fn show(&mut self, names: Names, typed: Option<Word>) {
        for word in [Word::Korean, Word::English, Word::Preset] {
            let line = &mut self.lines[word as usize];
            if typed != Some(word) && line.shown() != names.text(word) {
                line.replace(names.text(word));
            }
        }
        self.names = names;
    }
}
