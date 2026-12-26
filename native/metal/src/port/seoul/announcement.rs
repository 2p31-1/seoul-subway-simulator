//! The order in which the station PA plays music, speaks and falls back to
//! captions (src/seoul/announcement.ts). Times are in seconds of any clock
//! which only runs forward. Nothing here makes a sound: the owner carries
//! out the orders and reports how each spoken line went.
use super::announcement_scripts::{Bulletin, Occasion, bulletin};
use super::drive_state::DriveState;
use super::transfer_music::{Cue, Tune, transfer_lead, transfer_music, transfer_piece};
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Korean,
    English,
}
impl Language {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Korean => "ko-KR",
            Self::English => "en-US",
        }
    }
    fn narrator(self, name: &str) -> bool {
        let name = name.to_lowercase();
        match self {
            Self::Korean => ["유나", "yuna", "sunhi", "선히", "heami"].iter().any(|n| name.contains(n)),
            Self::English => name.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|word| {
                matches!(word, "samantha" | "aria" | "jenny" | "daniel" | "karen" | "moira" | "ava" | "alex")
            }),
        }
    }
}

/// An installed voice, as `SpeechSynthesisVoice`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub local: bool,
    pub default: bool,
}
impl Voice {
    fn locale(&self) -> String {
        self.lang.replace('_', "-")
    }
    fn speaks(&self, lang: Language) -> bool {
        self.locale().split('-').next().is_some_and(|l| l.eq_ignore_ascii_case(&lang.tag()[..2]))
    }
}
/// The one who also reads the announcements.
pub fn korean_voice(voices: &[Voice]) -> Option<&Voice> {
    local_voice(voices, Language::Korean, None).map(|i| &voices[i])
}
/// The narrator for a language, never a voice of another language.
fn local_voice(voices: &[Voice], lang: Language, previous: Option<&str>) -> Option<usize> {
    // macOS also advertises novelty voices as en-US. Prefer a narrator
    // in another English locale ahead of those, including on retry.
    let score = |v: &Voice| {
        8 * v.local as u8
            + 4 * lang.narrator(&v.name) as u8
            + 2 * v.locale().eq_ignore_ascii_case(lang.tag()) as u8
            + v.default as u8
    };
    let candidates = voices.iter().enumerate().filter(|(_, v)| v.speaks(lang) && previous != Some(v.id.as_str()));
    // The first of equals.
    candidates.rev().max_by_key(|(_, v)| score(v)).map(|(i, _)| i)
}

/// Spell acronyms and numbers explicitly for Korean voices that switch
/// languages mid-sentence or read e.g. 4.19 as a decimal.
fn pronounce(text: &str) -> String {
    let text = text.replace("GTX-A", "지티엑스 에이").replace("KTX", "케이티엑스");
    let text = text.replace("4.19", "사일구");
    let mut out = String::with_capacity(text.len() + 8);
    for (i, c) in text.char_indices() {
        let rest = &text[i + c.len_utf8()..];
        let read = ["호선", "가", "터미널"].iter().any(|unit| rest.starts_with(unit));
        match c {
            '1'..='9' if read => out.push(['일', '이', '삼', '사', '오', '육', '칠', '팔', '구'][c as usize - '1' as usize]),
            _ => out.push(c),
        }
    }
    out
}

/// Letters stand apart for the voice only: `S 2 7 dash 1` is S27-1.
fn written(text: &str) -> String {
    let text = text.replace("K T X", "KTX");
    let mark = "station number is ";
    let Some(at) = text.find(mark).map(|i| i + mark.len()) else { return text };
    let end = text[at..].find(['.', ',']).map_or(text.len(), |i| at + i);
    let code = text[at..end].replace(" dash ", "-").replace(' ', "");
    format!("{}{code}{}", &text[..at], &text[end..])
}
/// What a line says, in parts of about two rows on a phone, each with the
/// second of its beginning. Voices do not tell reliably how far they are.
pub fn subtitles(text: &str, lang: Language, rate: f64) -> Vec<(f64, String)> {
    // Characters a voice reads in a second at the usual pace, with its pauses.
    let (reading, most) = if lang == Language::Korean { (7.1, 44) } else { (15.8, 90) };
    let length = |s: &str| s.encode_utf16().count();
    let mut parts: Vec<(f64, String)> = vec![];
    let mut read = 0;
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(". ").map_or(rest.len(), |i| i + 1);
        let sentence = &rest[..end];
        rest = rest.get(end + 1..).unwrap_or_default();
        match parts.last_mut() {
            Some((_, last)) if length(last) + 1 + length(sentence) <= most => {
                last.push(' ');
                last.push_str(sentence);
            }
            _ => parts.push((read as f64 / (reading * rate), sentence.into())),
        }
        read += length(sentence) + 1;
    }
    parts
}
/// Whether announcements can be heard.
pub fn has_voice(voices: &[Voice]) -> bool {
    local_voice(voices, Language::Korean, None).is_some()
}

/// A line for the speech service.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: u64,
    pub text: String,
    /// `Voice::id`.
    pub voice: String,
    pub language: Language,
    /// Speed factor.
    pub rate: f64,
    pub volume: f64,
}
/// How a line went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// The voice is being made and will come. Browsers do not tell this.
    Working,
    Start,
    End,
    Error,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Music { cue: Cue, volume: f64 },
    /// Approach a level with a time constant.
    MusicVolume { volume: f64, seconds: f64 },
    /// Fade out linearly and end.
    MusicStop { seconds: f64 },
    Speak(Line),
    /// Give up the line with this number.
    Silence(u64),
    /// Text for the top of the screen, one paragraph for each language, or
    /// none to remove it.
    Caption(Vec<(Language, String)>),
}

/// One announcement in progress.
struct Message {
    text: Bulletin,
    brief: Bulletin,
    /// About the doors. Without a Korean voice it is said in English.
    closing: bool,
    /// Said while the doors are already closing.
    hurried: bool,
    rate: f64,
    /// Seconds a caption stays.
    duration: f64,
}
fn spoken_text(text: &Bulletin, lang: Language) -> &str {
    match (lang, text.en.as_str()) {
        (Language::Korean, _) => &text.ko,
        (_, "") => "Doors closing.",
        (_, en) => en,
    }
}
fn line_rate(hurried: bool, lang: Language, rate: f64) -> f64 {
    let pace = match (hurried, lang) {
        (true, _) => 1.22,
        (_, Language::Korean) => 1.,
        _ => 1.03,
    };
    js::min(1.85, js::max(0.95, rate * pace))
}
#[derive(Clone, Debug)]
enum Wait {
    /// Music before the voice.
    Lead,
    /// For the system to list a voice of this language.
    Voice(Language),
    Speak { lang: Language, wait: bool, previous: Option<String> },
    /// For the accepted line to begin.
    Start,
}
struct Active {
    id: u64,
    lang: Language,
    voice: String,
    /// The second voice for the same text.
    retry: bool,
    started: bool,
    /// How long the line may be made, at most.
    due: f64,
}

/// What a voice says of a message, with its speed.
fn wording(text: &Bulletin, hurried: bool, lang: Language, rate: f64) -> (String, f64) {
    let words = spoken_text(text, lang);
    let words = if lang == Language::Korean { pronounce(words) } else { words.into() };
    (words, line_rate(hurried, lang, rate))
}

/// About how many seconds the voices of a closing take at a normal pace: as
/// synthesised, a syllable 0.155 s, an English word 0.33 s, and the pauses.
pub fn spoken_seconds(text: &Bulletin) -> f64 {
    let syllables = text.ko.chars().filter(|c| ('가'..='힣').contains(c)).count() as f64;
    let words = text.en.split_whitespace().count() as f64;
    let pause = if words > 0. { 0.2 } else { 0. };
    0.155 * syllables + 0.4 * text.ko.matches('.').count() as f64 + pause + 0.33 * words
}

/// The line being spoken, and the part it has come to.
struct Spoken {
    lang: Language,
    parts: Vec<(f64, String)>,
    at: usize,
    /// When the next part begins.
    next: Option<f64>,
}
struct Caption {
    lang: Language,
    text: String,
    spoken: bool,
}

#[derive(Default)]
pub struct StationPa {
    voices: Vec<Voice>,
    volume: f64,
    message: Option<Message>,
    active: Option<Active>,
    waiting: Option<(f64, Wait)>,
    /// End of the music in progress.
    music: Option<f64>,
    captions: Vec<Caption>,
    caption_end: f64,
    spoken: Option<Spoken>,
    wanted: Option<bool>,
    lines: u64,
    orders: Vec<Order>,
    /// Which set of transfer cues plays.
    pub tune: Tune,
    /// The doors wait for the voice: it need not hurry. Not so on the web.
    pub natural: bool,
}

impl StationPa {
    /// What to do since the last call.
    pub fn orders(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.orders)
    }
    pub fn set_voices(&mut self, voices: Vec<Voice>, now: f64) {
        self.voices = voices;
        // Some systems publish installed and network voices separately. An
        // unrelated update must not end the wait prematurely.
        if let Some((_, Wait::Voice(lang))) = self.waiting
            && local_voice(&self.voices, lang, None).is_some()
        {
            self.waiting = None;
            self.speak(lang, false, None, now);
        }
    }
    /// Captions along with the voice, none at all, or if undecided only where
    /// a voice is missing.
    pub fn set_captions(&mut self, on: Option<bool>, now: f64) {
        if on == self.wanted {
            return;
        }
        self.wanted = on;
        if on == Some(true) {
            self.write(now);
        } else if on == Some(false) || self.captions.iter().any(|c| c.spoken) {
            self.clear_captions();
        }
    }
    fn clear_captions(&mut self) {
        if !self.captions.is_empty() {
            self.captions.clear();
            self.orders.push(Order::Caption(vec![]));
        }
    }
    fn write(&mut self, now: f64) {
        if let Some(line) = self.spoken.as_ref().filter(|_| self.wanted == Some(true)) {
            let (lang, text) = (line.lang, line.parts[line.at].1.clone());
            self.show(Caption { lang, text, spoken: true }, now + 60.);
        }
    }
    fn show(&mut self, mut caption: Caption, until: f64) {
        if self.wanted == Some(false) {
            return;
        }
        caption.text = written(&caption.text);
        // Spoken lines take turns. Without a voice both languages stay.
        self.captions.retain(|c| !c.spoken);
        self.captions.push(caption);
        self.caption_end = until;
        self.orders.push(Order::Caption(self.captions.iter().map(|c| (c.lang, c.text.clone())).collect()));
    }
    pub fn set_volume(&mut self, volume: f64) {
        if volume == self.volume {
            return;
        }
        self.volume = volume;
        if volume <= 0. {
            self.stop();
        } else if self.music.is_some() {
            self.orders.push(Order::MusicVolume { volume: js::min(1., volume), seconds: 0.012 });
        }
    }
    /// What will be said at the next stop, as far as one knows now: text,
    /// `Voice::id` and speed factor. To make the voice before it is due.
    pub fn upcoming(&self, sim: &DriveState, rate: f64) -> Vec<(String, String, f64)> {
        let voices = [Language::Korean, Language::English]
            .map(|l| (l, local_voice(&self.voices, l, None).map(|i| &self.voices[i].id)));
        let mut lines = Vec::new();
        for occasion in [Occasion::Close, Occasion::Depart, Occasion::Approach] {
            let text = bulletin(occasion, sim, rate);
            for (lang, voice) in voices {
                let said = if lang == Language::Korean { &text.ko } else { &text.en };
                if let Some(voice) = voice.filter(|_| !said.is_empty()) {
                    let hurried = occasion == Occasion::Close && !self.natural;
                    let (words, pace) = wording(&text, hurried, lang, rate);
                    lines.push((words, voice.clone(), pace));
                }
            }
        }
        lines
    }
    pub fn stop(&mut self) {
        self.waiting = None;
        self.message = None;
        self.spoken = None;
        self.clear_captions();
        if self.music.take().is_some() {
            self.orders.push(Order::MusicStop { seconds: 0.018 });
        }
        if let Some(line) = self.active.take() {
            self.orders.push(Order::Silence(line.id));
        }
    }
    pub fn say(&mut self, occasion: Occasion, sim: &DriveState, volume: f64, rate: f64, now: f64) {
        self.say_after(0., occasion, sim, volume, rate, now);
    }
    /// The same after so many seconds, for something else that comes first.
    pub fn say_after(&mut self, lead: f64, occasion: Occasion, sim: &DriveState, volume: f64, rate: f64, now: f64) {
        let silent = volume <= 0.;
        if silent && self.wanted != Some(true) {
            self.stop();
            return;
        }
        let text = bulletin(occasion, sim, rate);
        if text.ko.is_empty() {
            return;
        }
        self.stop();
        if !silent {
            self.volume = volume;
        }
        let transfer = text.transfer && !silent;
        if transfer {
            let cue = transfer_music(transfer_piece(self.tune, text.korail, &sim.plan.line.code), rate);
            self.music = Some(now + cue[0].len() as f64 / super::transfer_music::SAMPLE_RATE);
            self.orders.push(Order::Music { cue, volume: js::min(1., volume) });
        }
        let hurried = occasion == Occasion::Close && !self.natural;
        self.message = Some(Message {
            text,
            brief: bulletin(occasion, sim, 4.),
            closing: occasion == Occasion::Close,
            hurried,
            rate,
            duration: if hurried { 3.6 / rate } else { js::max(5., 9. / rate) },
        });
        if silent {
            let Some(message) = &self.message else { return };
            let (brief, until) = (message.brief.clone(), now + message.duration);
            for (lang, text) in [(Language::Korean, brief.ko), (Language::English, brief.en)] {
                if !text.is_empty() {
                    self.show(Caption { lang, text, spoken: false }, until);
                }
            }
        } else if transfer {
            self.waiting = Some((now + transfer_lead(rate), Wait::Lead));
        } else if lead > 0. {
            self.waiting = Some((now + lead, Wait::Lead));
        } else {
            self.speak(Language::Korean, true, None, now);
        }
    }

    fn speak(&mut self, lang: Language, wait: bool, previous: Option<&str>, now: f64) {
        let Some(message) = &self.message else { return };
        // An empty list or a failed voice is not permission to use the
        // system default. It may read the entire message in another language.
        let Some(selected) = local_voice(&self.voices, lang, previous) else {
            if wait {
                let patience = if self.voices.is_empty() { 0.9 } else { 0.25 };
                self.waiting = Some((now + patience, Wait::Voice(lang)));
            } else {
                self.next(lang, true, now);
            }
            return;
        };
        let (text, pace) = wording(&message.text, message.hurried, lang, message.rate);
        let rate = message.rate;
        let voice = self.voices[selected].id.clone();
        self.lines += 1;
        self.active = Some(Active {
            id: self.lines,
            lang,
            voice: voice.clone(),
            retry: previous.is_some(),
            started: false,
            due: now + if message.hurried { 2.5 } else { 5. } / rate,
        });
        // A voice service can accept a line but never start it.
        self.waiting = Some((now + js::min(1.8, 3. / rate), Wait::Start));
        self.orders.push(Order::Speak(Line {
            id: self.lines,
            text,
            voice,
            language: lang,
            rate: pace,
            volume: js::min(1., self.volume * 1.35),
        }));
    }
    /// After a line, whether it was heard or not.
    fn next(&mut self, lang: Language, failed: bool, now: f64) {
        let Some(message) = &self.message else { return };
        let (korean, rate) = (lang == Language::Korean, message.rate);
        // Without a Korean voice only the doors are told in English.
        let more = !message.text.en.is_empty() || failed && message.closing;
        if failed {
            let text = match (korean, message.brief.en.as_str()) {
                (true, _) => message.brief.ko.clone(),
                (_, "") => "Doors closing.".into(),
                (_, en) => en.into(),
            };
            let until = now + message.duration;
            self.show(Caption { lang, text, spoken: false }, until);
        }
        if korean && more {
            let pause = if failed { 0. } else { 0.18 / rate };
            self.waiting = Some((now + pause, Wait::Speak { lang: Language::English, wait: !failed, previous: None }));
        }
    }
    /// News of a line, unless it has been given up since.
    pub fn progress(&mut self, id: u64, progress: Progress, now: f64) {
        let Some(line) = self.active.as_mut().filter(|line| line.id == id) else { return };
        if progress == Progress::Working {
            // Late is better than never, but not when the train is elsewhere.
            if let Some((due, Wait::Start)) = &mut self.waiting {
                *due = js::max(*due, js::min(now + 0.5, line.due));
            }
            return;
        }
        self.waiting = None;
        if progress == Progress::Start {
            line.started = true;
            let lang = line.lang;
            let Some(message) = &self.message else { return };
            let rate = line_rate(message.hurried, lang, message.rate);
            let parts = subtitles(spoken_text(&message.text, lang), lang, rate);
            let next = parts.get(1).map(|p| now + p.0);
            self.spoken = Some(Spoken { lang, parts, at: 0, next });
            self.write(now);
            return;
        }
        let failed = progress == Progress::Error;
        let Active { lang, voice, retry, started, .. } = self.active.take().unwrap();
        self.spoken = None;
        // The next line takes its place, else it goes shortly after.
        if self.captions.iter().any(|c| c.spoken) {
            self.caption_end = now + 0.8;
        }
        if failed && !started && !retry {
            self.waiting = Some((now + 0.05, Wait::Speak { lang, wait: false, previous: Some(voice) }));
        } else {
            self.next(lang, failed, now);
        }
    }
    /// Let time pass. Call it with every frame, also while the train stands.
    pub fn advance(&mut self, now: f64) {
        self.music.take_if(|end| now >= *end);
        while let Some((_, wait)) = self.waiting.take_if(|(due, _)| now >= *due) {
            match wait {
                Wait::Lead => self.speak(Language::Korean, true, None, now),
                Wait::Voice(lang) => self.speak(lang, false, None, now),
                Wait::Speak { lang, wait, previous } => self.speak(lang, wait, previous.as_deref(), now),
                Wait::Start => {
                    if let Some(line) = self.active.take() {
                        self.orders.push(Order::Silence(line.id));
                        self.next(line.lang, true, now);
                    }
                }
            }
        }
        while let Some(line) = self.spoken.as_mut().filter(|l| l.next.is_some_and(|due| now >= due)) {
            line.at += 1;
            let begun = line.parts[line.at].0;
            line.next = line.parts.get(line.at + 1).map(|p| line.next.unwrap_or(now) + p.0 - begun);
            self.write(now);
        }
        if now >= self.caption_end {
            self.clear_captions();
        }
    }
}
