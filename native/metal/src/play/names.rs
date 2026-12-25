//! The names and marks of the operators which the user has chosen: presets in
//! a folder of the app, and what the sheet "이름과 마크" does with them.
//! Files come from anywhere, so that `operators::Book` reads all of them.
use crate::{Order, Session};
use seoul_port::{
    canvas::{Ink, Pen, Picture, css},
    game::Scene,
    operators::{self, Book, MOST_FILE, Mark, Operator, Slot},
    seoul::stock,
    simulation::saved::Look,
};
use seoul_ui::{
    act::Word,
    names::{Ask, Names, Place},
};
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

/// More presets than this are not kept.
const MOST: usize = 40;
const PLAIN: &str = "앱에 든 이름";
const FIRST: &str = "내 이름";
const TAIL: &str = "railmarks";

struct Preset {
    /// The name of its file, which this app has made up.
    file: String,
    name: String,
    /// Read when it is chosen.
    book: Option<Book>,
}
/// All presets. Without a folder they are gone with the app.
#[derive(Default)]
pub struct Shelf {
    folder: Option<PathBuf>,
    presets: Vec<Preset>,
    /// 0 is what comes with the app, and the others follow.
    at: usize,
    /// In `Operator::ALL`.
    who: usize,
    /// For which place a picture is being chosen.
    wanted: Option<(Operator, Slot)>,
    /// Since when something waits to be stored.
    changed: Option<f64>,
    /// `operators::edition` when the scene of the trip was made.
    drawn: u64,
    /// Asked once whether to remove the preset, and when.
    doubt: Option<(usize, f64)>,
    now: f64,
    preview: Option<(u64, usize, Picture)>,
}
/// Read a file from outside, but no more than any preset may have.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let wrong = |_| "파일을 읽지 못했습니다.".to_owned();
    let file = fs::File::open(path).map_err(wrong)?;
    if !file.metadata().map_err(wrong)?.is_file() {
        return Err("파일을 읽지 못했습니다.".into());
    }
    let mut bytes = Vec::new();
    file.take(MOST_FILE as u64 + 1).read_to_end(&mut bytes).map_err(wrong)?;
    if bytes.len() > MOST_FILE { Err("파일이 너무 큽니다.".into()) } else { Ok(bytes) }
}
/// A name for the file of a preset, whatever that is called.
fn file_name(name: &str) -> String {
    let plain: String = name.chars().map(|c| if c.is_alphanumeric() || " -_()".contains(c) { c } else { '_' }).collect();
    let plain = plain.trim();
    format!("{}.{TAIL}", if plain.is_empty() { "preset" } else { plain })
}
/// The new file takes the place of the old one only when it is complete.
fn store(path: &Path, bytes: &[u8]) {
    let new = path.with_extension("new");
    let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
    if let Err(e) = folder.and_then(|()| fs::write(&new, bytes)).and_then(|()| fs::rename(&new, path)) {
        eprintln!("이름과 마크 저장: {e}");
    }
}

impl Shelf {
    /// What was stored in this folder. Files which cannot be read stay there,
    /// but do not count.
    fn open(folder: Option<PathBuf>) -> Self {
        let mut shelf = Self { folder, ..Self::default() };
        let Some(folder) = &shelf.folder else { return shelf };
        let index = fs::read(folder.join("index.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or_default();
        let ours = |file: &str| file.strip_suffix(TAIL).and_then(|f| f.strip_suffix('.')).is_some_and(|n| n.len() < 6 && n.parse::<u32>().is_ok());
        let known = index["presets"].as_array().cloned().unwrap_or_default();
        for one in known {
            if let (Some(file), Some(name)) = (one["file"].as_str(), one["name"].as_str())
                && ours(file)
                && folder.join(file).is_file()
            {
                shelf.presets.push(Preset { file: file.into(), name: name.chars().take(operators::MOST_LETTERS).collect(), book: None });
            }
        }
        // Those of which the index does not know.
        let mut lost: Vec<String> = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|f| f.file_name().into_string().ok()).filter(|f| ours(f)).collect();
        lost.retain(|f| shelf.presets.iter().all(|p| p.file != *f));
        lost.sort();
        shelf.presets.extend(lost.into_iter().map(|file| Preset { name: file.clone(), file, book: None }));
        shelf.presets.truncate(MOST);
        let chosen = index["at"].as_str().and_then(|at| shelf.presets.iter().position(|p| p.file == at));
        shelf.at = chosen.map_or(0, |i| i + 1);
        shelf
    }
    fn keep_index(&self) {
        let Some(folder) = &self.folder else { return };
        let presets: Vec<Value> = self.presets.iter().map(|p| json!({ "file": p.file, "name": p.name })).collect();
        let at = self.current().map(|p| &p.file);
        store(&folder.join("index.json"), json!({ "at": at, "presets": presets }).to_string().as_bytes());
    }
    /// Store what has changed for a second, or at once if `now` is endless.
    pub(crate) fn save(&mut self, now: f64) {
        if now.is_finite() {
            self.now = now;
        }
        if self.changed.is_none_or(|since| now - since < 1000.) {
            return;
        }
        self.changed = None;
        if let (Some(folder), Some(Preset { file, book: Some(book), .. })) = (&self.folder, self.current()) {
            store(&folder.join(file), book.write().as_bytes());
        }
        self.keep_index();
    }
    fn current(&self) -> Option<&Preset> {
        self.presets.get(self.at.checked_sub(1)?)
    }
    fn operator(&self) -> Operator {
        Operator::ALL[self.who]
    }
    /// The names of the preset which is chosen.
    fn book(&mut self) -> Result<Book, String> {
        let Some(i) = self.at.checked_sub(1) else { return Ok(Book::default()) };
        let Some(preset) = self.presets.get_mut(i) else { return Ok(Book::default()) };
        if let Some(book) = &preset.book {
            return Ok(book.clone());
        }
        let folder = self.folder.as_ref().ok_or("프리셋이 없습니다.")?;
        let mut book = Book::read(&read(&folder.join(&preset.file))?)?;
        book.entitle(&preset.name);
        preset.name.clone_from(&book.name);
        preset.book = Some(book.clone());
        Ok(book)
    }
    /// A name which no other preset has.
    fn unlike(&self, name: &str) -> String {
        let name = if name.trim().is_empty() || name == PLAIN { FIRST } else { name };
        let taken = |n: &str| self.presets.iter().any(|p| p.name == n);
        if !taken(name) {
            return name.into();
        }
        let short: String = name.chars().take(operators::MOST_LETTERS - 4).collect();
        (2..).map(|i| format!("{short} {i}")).find(|n| !taken(n)).unwrap_or(short)
    }
    /// A new preset takes the place of the present one.
    fn add(&mut self, mut book: Book) -> Result<(), String> {
        if self.presets.len() >= MOST {
            return Err(format!("프리셋은 {MOST}개까지 둘 수 있습니다."));
        }
        self.save(f64::INFINITY);
        book.entitle(&self.unlike(&book.name));
        let used = |n: u32| self.presets.iter().any(|p| p.file == format!("{n}.{TAIL}")) || self.folder.as_ref().is_some_and(|f| f.join(format!("{n}.{TAIL}")).exists());
        let file = (1..).find(|&n| !used(n)).map(|n| format!("{n}.{TAIL}")).unwrap_or_default();
        self.presets.push(Preset { file, name: book.name.clone(), book: Some(book) });
        self.at = self.presets.len();
        self.changed = Some(f64::NEG_INFINITY);
        Ok(())
    }
    /// Change the present names. Those of the app stay as they are: their
    /// change is the first one of a new preset.
    fn change(&mut self, change: impl FnOnce(&mut Book)) -> Result<(), String> {
        let mut book = self.book()?;
        let before = book.clone();
        change(&mut book);
        if book == before {
            return Ok(());
        }
        if self.at == 0 {
            return self.add(book);
        }
        let preset = &mut self.presets[self.at - 1];
        preset.name.clone_from(&book.name);
        preset.book = Some(book);
        self.changed = Some(self.now);
        Ok(())
    }
    fn remove(&mut self) {
        let Some(i) = self.at.checked_sub(1).filter(|&i| i < self.presets.len()) else { return };
        let gone = self.presets.remove(i);
        (self.at, self.changed) = (0, None);
        if let Some(folder) = &self.folder {
            let _ = fs::remove_file(folder.join(gone.file));
        }
        self.keep_index();
    }

    /// `hue` is the colour of the first line of an operator.
    fn names(&mut self, hue: Option<String>) -> Names {
        let (book, who) = (operators::book(), self.operator());
        let one = book.get(who);
        let edition = operators::edition();
        if self.preview.as_ref().is_none_or(|p| (p.0, p.1) != (edition, self.who)) {
            self.preview = Some((edition, self.who, preview(who, hue.as_deref().unwrap_or("#3b6fb5"))));
        }
        let place = |&slot: &Slot| Place {
            name: slot.what(),
            image: one.own(slot).map(|m| m.picture()),
            dark: matches!(slot, Slot::SymbolOnDark | Slot::WordOnDark),
        };
        Names {
            operators: Operator::ALL.iter().map(|&o| if o.what() == book.get(o).ko { o.what().into() } else { format!("{} · {}", o.what(), book.get(o).ko) }).collect(),
            operator: self.who,
            names: [one.ko.into(), one.en.into()],
            plain: who.plain().map(Into::into),
            places: Slot::ALL.iter().map(place).collect(),
            preview: self.preview.as_ref().map(|p| (p.2.clone(), p.0 << 8 | p.1 as u64)),
            presets: std::iter::once(PLAIN.into()).chain(self.presets.iter().map(|p| p.name.clone())).collect(),
            preset: self.at,
        }
    }
}

impl Session {
    /// The folder in which the names and marks are kept. Without one, they
    /// are those of the app until something is changed.
    pub fn names_in(&mut self, folder: Option<PathBuf>) {
        self.shelf = Shelf::open(folder);
        self.adopt();
    }
    /// Use the names of the chosen preset from now on.
    fn adopt(&mut self) {
        let book = self.shelf.book().unwrap_or_else(|why| {
            self.shelf.at = 0;
            self.ui.toast(&format!("프리셋을 열지 못해 앱에 든 이름을 씁니다. {why}"), 6000.);
            Book::default()
        });
        if *operators::book() != book {
            operators::install(book);
        }
        self.ui.operators(|code| {
            let label = stock::seoul_label(code);
            [label.name, label.operator].map(str::to_owned)
        });
        self.answer();
    }
    fn answer(&mut self) {
        let who = self.shelf.operator();
        let hue = self.ui.catalog().routes.iter().find(|r| Operator::of_line(&r.code) == Some(who)).map(|r| r.color.clone());
        let names = self.shelf.names(hue);
        self.ui.names(names);
    }
    /// The scene which is being made has the present names.
    pub(crate) fn drawn_with_names(&mut self) {
        self.shelf.drawn = operators::edition();
    }
    pub(crate) fn ask<S: Scene>(&mut self, scene: Option<&mut S>, ask: Ask) {
        let who = self.shelf.operator();
        let done = match ask {
            Ask::Open => Ok(()),
            Ask::Close => return self.close_names(scene),
            Ask::Operator(i) => {
                self.shelf.who = i.min(Operator::ALL.len() - 1);
                Ok(())
            }
            Ask::Preset(i) => {
                self.shelf.save(f64::INFINITY);
                self.shelf.at = i.min(self.shelf.presets.len());
                self.shelf.keep_index();
                Ok(())
            }
            Ask::Word(Word::Preset, text) => self.shelf.change(|b| b.entitle(&text)),
            Ask::Word(word, text) => self.shelf.change(|b| {
                let one = b.get(who).clone();
                if word == Word::Korean { b.rename(who, &text, one.en) } else { b.rename(who, one.ko, &text) }
            }),
            Ask::Mark(i) => {
                self.shelf.wanted = Slot::ALL.get(i).map(|&slot| (who, slot));
                return self.orders.push(Order::Choose { picture: true });
            }
            Ask::NoMark(i) => self.shelf.change(|b| {
                if let Some(&slot) = Slot::ALL.get(i) {
                    b.set_mark(who, slot, None);
                }
            }),
            Ask::Plain => self.shelf.change(|b| b.reset(who)),
            Ask::Copy => self.shelf.book().and_then(|b| self.shelf.add(b)),
            Ask::Import => {
                self.shelf.wanted = None;
                return self.orders.push(Order::Choose { picture: false });
            }
            Ask::Export => {
                if let Ok(book) = self.shelf.book() {
                    self.orders.push(Order::Export { name: file_name(&book.name), bytes: book.write().into_bytes().into() });
                }
                return;
            }
            Ask::Remove => {
                let now = self.now;
                if self.shelf.doubt.take().is_some_and(|(at, then)| at == self.shelf.at && now - then < 5000.) {
                    self.shelf.remove();
                    Ok(())
                } else {
                    self.shelf.doubt = Some((self.shelf.at, now));
                    return self.ui.toast("한 번 더 누르면 이 프리셋을 지웁니다.", 5000.);
                }
            }
        };
        if let Err(why) = done {
            self.ui.toast(&why, 6000.);
        }
        self.adopt();
    }
    /// A trip which is under way gets the new names at once: its scene is made
    /// anew, and the trip goes on in it from the same place.
    fn close_names<S: Scene>(&mut self, scene: Option<&mut S>) {
        self.shelf.save(f64::INFINITY);
        if self.shelf.drawn == operators::edition() || !self.riding() {
            return;
        }
        let Some(scene) = scene else { return };
        self.shelf.drawn = operators::edition();
        let whole = self.game().is_some_and(|g| g.sim.derailment.is_none() && g.stage != seoul_port::game::Stage::Finish);
        if whole {
            self.keep(Look { view: scene.mode(), car: scene.car(), sitting: scene.sitting(), at: scene.whereabouts() }, None);
            if let Some(saved) = self.saved.clone()
                && self.take_up(&saved).is_ok()
            {
                return;
            }
        }
        self.ui.toast("바꾼 이름과 마크는 다음 출발부터 보입니다.", 3100.);
    }
    /// The file which `Order::Choose` has asked for.
    pub fn chosen(&mut self, file: Result<Vec<u8>, String>) {
        let wanted = self.shelf.wanted.take();
        let done = file.and_then(|bytes| match wanted {
            Some((who, slot)) => {
                let mark = Mark::read(&bytes)?;
                self.shelf.change(|b| b.set_mark(who, slot, Some(mark)))
            }
            None => self.shelf.add(Book::read(&bytes)?),
        });
        match done {
            Ok(()) => {
                if wanted.is_none() {
                    let name = self.shelf.current().map_or("", |p| &p.name);
                    self.ui.toast(&format!("‘{name}’ 프리셋을 불러왔습니다."), 3100.);
                }
                self.adopt();
            }
            Err(why) => self.ui.toast(&why, 6000.),
        }
    }
    /// A preset which was dropped on the window or sent to the app. The sheet
    /// shows what came.
    pub fn received<S: Scene>(&mut self, mut scene: Option<&mut S>, file: Result<Vec<u8>, String>) {
        self.shelf.wanted = None;
        let before = self.shelf.at;
        self.chosen(file);
        if self.shelf.at != before && self.next.is_none() {
            self.hide(scene.as_deref_mut());
            self.ui.show_names();
            self.carry_out(scene);
        }
    }
}

/// The front and the side of a train and the sign of a station, without any
/// likeness to one of them.
fn preview(who: Operator, hue: &str) -> Picture {
    let p = Pen::new(1280., 460.);
    let (body, glass, line) = (css("#e9ecef"), css("#1d2630"), Ink::parse(hue).unwrap_or(css("#3b6fb5")));
    let round = |x: f64, y: f64, w: f64, h: f64, r: f64, ink| {
        p.set_fill_style(ink);
        p.begin_path();
        p.round_rect(x, y, w, h, r);
        p.fill();
    };
    round(0., 0., 1280., 460., 0., css("#4d5a69"));
    round(0., 404., 1280., 56., 0., css("#333c47"));
    // The front: the glass above, the colour of the line, and the mark below.
    round(36., 40., 330., 372., 34., body);
    round(58., 66., 286., 150., 18., glass);
    round(36., 238., 330., 26., 0., line);
    for x in [62., 292.] {
        round(x, 346., 48., 26., 13., css("#fff6d8"));
    }
    operators::symbol(&p, who, Slot::Symbol, [151., 276., 100., 100.]);
    // The side with its long mark.
    round(410., 40., 812., 372., 14., body);
    round(410., 238., 812., 26., 0., line);
    for x in [440., 1030.] {
        round(x, 84., 160., 126., 12., glass);
    }
    round(640., 70., 350., 342., 8., css("#d3d8dd"));
    for x in [656., 822.] {
        round(x, 88., 152., 122., 10., glass);
    }
    operators::symbol(&p, who, Slot::Word, [440., 286., 180., 76.]);
    // The sign of a station hangs in front of it.
    round(676., 252., 546., 160., 8., line);
    round(684., 260., 530., 144., 5., css("#101a2c"));
    operators::names(&p, who, Slot::SymbolOnDark, [704., 280., 490., 104.], [css("#fff"), css("#c9d4e2")], true);
    p.into_surface().image()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("seoul-names-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }
    #[test]
    fn presets_are_kept_and_changed_one_by_one() {
        let at = folder("kept");
        let mut s = Shelf::open(Some(at.clone()));
        assert!(s.presets.is_empty() && s.book().unwrap().is_plain());
        s.change(|b| b.rename(Operator::City, "한빛도시철도", "Hanbit")).unwrap();
        assert_eq!((s.at, &*s.presets[0].name), (1, FIRST));
        let copy = s.book().unwrap();
        s.add(copy).unwrap();
        s.change(|b| b.rename(Operator::City, "가온철도", "Gaon")).unwrap();
        s.change(|b| b.entitle("두 번째 / 것")).unwrap();
        s.save(f64::INFINITY);

        let mut again = Shelf::open(Some(at.clone()));
        assert_eq!((again.at, again.presets.len()), (2, 2));
        assert_eq!(again.book().unwrap().get(Operator::City).ko, "가온철도");
        again.at = 1;
        assert_eq!(again.book().unwrap().get(Operator::City).ko, "한빛도시철도");
        again.remove();
        assert_eq!((again.at, again.presets.len()), (0, 1));
        // A damaged file is told of, and an index which is gone is made anew.
        fs::write(at.join("index.json"), "{").unwrap();
        fs::write(at.join("7.railmarks"), "not a preset").unwrap();
        let mut lost = Shelf::open(Some(at.clone()));
        assert_eq!((lost.at, lost.presets.len()), (0, 2));
        lost.at = 2;
        assert!(lost.book().is_err());
        fs::remove_dir_all(at).unwrap();
    }
    #[test]
    fn an_index_leads_to_no_other_folder() {
        let at = folder("index");
        fs::create_dir_all(&at).unwrap();
        fs::write(at.join("1.railmarks"), Book::default().write()).unwrap();
        fs::write(at.join("index.json"), r#"{"at":"../1.railmarks","presets":[{"file":"../1.railmarks","name":"x"},{"file":"/etc/hosts","name":"y"}]}"#).unwrap();
        let s = Shelf::open(Some(at.clone()));
        assert_eq!((s.at, s.presets.len(), &*s.presets[0].file), (0, 1, "1.railmarks"));
        fs::remove_dir_all(at).unwrap();
        assert_eq!(file_name("../a/b:c"), "___a_b_c.railmarks");
        assert_eq!(file_name(" "), "preset.railmarks");
    }
    #[test]
    fn no_file_is_read_beyond_its_limit() {
        let at = folder("large");
        fs::create_dir_all(&at).unwrap();
        let file = fs::File::create(at.join("large")).unwrap();
        file.set_len(MOST_FILE as u64 + 1).unwrap();
        assert!(read(&at.join("large")).is_err() && read(&at).is_err() && read(&at.join("none")).is_err());
        fs::remove_dir_all(at).unwrap();
    }
}
