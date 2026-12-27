//! Telling of a problem, or of what looks different from the real place, on
//! GitHub in the browser of the player. The words are in report.json, the
//! forms with their fields in .github/ISSUE_TEMPLATE.
use crate::touch::trip::View;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct File {
    address: String,
    native: Native,
    ko: Words,
}
#[derive(Deserialize)]
pub struct Words {
    pub title: String,
    what: String,
    how: String,
    about: String,
    pub muted: String,
    pub volume: String,
    fields: HashMap<String, String>,
    views: HashMap<String, String>,
}
#[derive(Deserialize)]
struct Native {
    public: String,
    note: String,
    time: String,
    place: String,
    memory: String,
    improve: Improve,
}
#[derive(Deserialize)]
struct Improve {
    title: String,
    note: String,
    body: String,
}
static FILE: LazyLock<File> = LazyLock::new(|| serde_json::from_str(include_str!("report.json")).expect("the file is part of the program"));

pub fn words() -> &'static Words {
    &FILE.ko
}
/// What the player wants to tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Problem,
    /// Something differs from the real place. Asks for photos.
    Improvement,
}
impl Kind {
    pub const ALL: [Self; 2] = [Self::Problem, Self::Improvement];
    pub fn title(self) -> &'static str {
        match self {
            Self::Problem => &FILE.ko.title,
            Self::Improvement => &FILE.native.improve.title,
        }
    }
    /// Who will read it and what goes to GitHub with the address, all of it.
    pub fn note(self) -> &'static str {
        match self {
            Self::Problem => &FILE.native.note,
            Self::Improvement => &FILE.native.improve.note,
        }
    }
    /// The file of the form.
    fn form(self) -> &'static str {
        match self {
            Self::Problem => "bug.yml",
            Self::Improvement => "improve.yml",
        }
    }
}
/// That all can read it, in one line.
pub fn public() -> &'static str {
    &FILE.native.public
}
impl Words {
    pub fn view(&self, view: View) -> &str {
        &self.views[match view {
            View::Cab => "cab",
            View::Passenger => "passenger",
            View::Window => "window",
            View::Exterior => "exterior",
            View::Front => "front",
            View::Side => "side",
            View::Top => "top",
            View::Drone => "drone",
            View::Free => "free",
            View::Glide => "glide",
            View::Scene => "scene",
        }]
    }
}

/// What is written below the lines for the player. What is not known stays
/// empty and is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub app: String,
    pub device: String,
    pub system: String,
    pub line: String,
    pub bound: String,
    pub station: String,
    pub view: String,
    /// The clock of the trip, "08:14".
    pub time: String,
    pub sound: String,
    /// Where memory ran out in an earlier run.
    pub memory: String,
}
/// GitHub sends those who are not signed in to an address with this one inside
/// it, encoded once more. Above about 7,300 characters it forgets the way back
/// and all that was filled in (measured 2026-12-26).
const LONGEST: usize = 7000;
fn after_login(address: &str) -> usize {
    "https://github.com/login?return_to=".len() + encode(address).len()
}
impl Facts {
    /// The page for a new issue, filled in.
    pub fn address(&self, kind: Kind) -> String {
        // The description of the sound has no fixed length.
        let tries = [(300, 40), (120, 40), (40, 30), (0, 20)].map(|(sound, other)| self.fill(kind, sound, other));
        let [.., last] = &tries;
        tries.iter().find(|a| after_login(a) <= LONGEST).unwrap_or(last).clone()
    }
    /// Texts are cut after so many characters. The fields are for the form,
    /// the body for an empty issue if there is no such form.
    fn fill(&self, kind: Kind, sound: usize, other: usize) -> String {
        let (w, own) = (&FILE.ko, &FILE.native);
        let cut = |text: &str, n: usize| text.chars().take(n).collect::<String>();
        let [app, device, system, line, bound, station, view, time] =
            [&self.app, &self.device, &self.system, &self.line, &self.bound, &self.station, &self.view, &self.time].map(|s| cut(s, other));
        let sound = cut(&self.sound, sound);
        let memory = cut(&self.memory, 2 * other);
        let join = |parts: &[&str], by: &str| parts.iter().copied().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(by);
        let title = join(&[&format!("{}:", kind.title()), &line, &bound], " ");
        let place = join(&[&line, &bound, &station, &view, &time], " · ");
        let rows = |rows: &[(&str, &str)]| rows.iter().filter(|r| !r.1.is_empty()).map(|(name, value)| format!("- {name}: {value}\n")).collect::<String>();
        let name = |key: &str| &*w.fields[key];
        let here = [(name("line"), &*line), (name("bound"), &*bound), (name("station"), &*station), (name("view"), &*view), (&*own.time, &*time)];
        let (fields, body) = match kind {
            Kind::Problem => {
                let about = [&[(name("app"), &*app), (name("device"), &*device), (name("system"), &*system)], &here[..], &[(&*own.memory, &*memory), (name("sound"), &*sound)]].concat();
                let body = format!("### {}\n\n\n\n### {}\n\n\n\n### {}\n{}", w.what, w.how, w.about, rows(&about));
                (vec![("place", place), ("app", app.clone()), ("device", join(&[&device, &system, &if memory.is_empty() { String::new() } else { format!("{} {memory}", own.memory) }], " · ")), ("sound", sound.clone())], body)
            }
            Kind::Improvement => {
                let about = [&[(name("app"), &*app)], &here[..]].concat();
                (vec![("place", place), ("app", app.clone())], format!("{}### {}\n{}", own.improve.body, own.place, rows(&about)))
            }
        };
        let mut address = format!("{}?template={}&title={}", FILE.address, kind.form(), encode(&title));
        for (key, value) in fields.iter().filter(|f| !f.1.is_empty()) {
            address += &format!("&{key}={}", encode(value));
        }
        address + "&body=" + &encode(&body)
    }
}
/// `encodeURIComponent`
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(3 * text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b.into());
        } else {
            out += &format!("%{b:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the browser makes of it.
    fn read(address: &str) -> HashMap<String, String> {
        let (page, query) = address.split_once('?').unwrap();
        assert_eq!(page, "https://github.com/2p31-1/seoul-subway-simulator/issues/new");
        assert!(query.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.!~*'()%=&".contains(&b)));
        let plain = |s: &str| {
            let (mut out, mut rest) = (Vec::new(), s.as_bytes());
            while let [first, tail @ ..] = rest {
                (out, rest) = if *first == b'%' {
                    out.push(u8::from_str_radix(std::str::from_utf8(&tail[..2]).unwrap(), 16).unwrap());
                    (out, &tail[2..])
                } else {
                    out.push(*first);
                    (out, tail)
                };
            }
            String::from_utf8(out).unwrap()
        };
        let pairs: Vec<_> = query.split('&').map(|p| p.split_once('=').unwrap()).map(|(k, v)| (k.to_owned(), plain(v))).collect();
        let all: HashMap<_, _> = pairs.iter().cloned().collect();
        assert_eq!(all.len(), pairs.len());
        all
    }
    fn facts() -> Facts {
        Facts {
            app: "0.1.0 (48)".into(),
            device: "iPhone17,1".into(),
            system: "iOS 26.1".into(),
            line: "3호선 & #1".into(),
            bound: "오금행".into(),
            station: "옥수 → 압구정".into(),
            view: words().view(View::Free).into(),
            time: "08:14".into(),
            sound: "100% '가' (나)\n+?=/😀".into(),
            memory: "12-27 20:05 · 3300 MB".into(),
        }
    }
    /// The fields of a form in .github/ISSUE_TEMPLATE.
    fn ids(form: &str) -> Vec<String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../.github/ISSUE_TEMPLATE/");
        let text = std::fs::read_to_string(path.to_owned() + form).unwrap();
        text.lines().filter_map(|l| l.trim().strip_prefix("id: ")).map(str::to_owned).collect()
    }

    #[test]
    fn both_kinds_fill_their_form_and_an_empty_issue() {
        let place = "3호선 & #1 · 오금행 · 옥수 → 압구정 · 걷기 · 08:14";
        let rows = "- 노선: 3호선 & #1\n- 방향: 오금행\n- 역: 옥수 → 압구정\n- 시점: 걷기\n- 게임 내 시각: 08:14\n";
        let all = read(&facts().address(Kind::Problem));
        assert_eq!((&*all["template"], &*all["title"]), ("bug.yml", "문제 신고: 3호선 & #1 오금행"));
        assert_eq!([&*all["place"], &all["app"], &all["device"], &all["sound"]], [place, "0.1.0 (48)", "iPhone17,1 · iOS 26.1 · 메모리 부족 기록 12-27 20:05 · 3300 MB", &facts().sound]);
        let end = format!("### 앱과 기기\n- 앱: 0.1.0 (48)\n- 기기: iPhone17,1\n- 운영 체제: iOS 26.1\n{rows}- 메모리 부족 기록: 12-27 20:05 · 3300 MB\n- 소리: {}\n", facts().sound);
        assert!(all["body"].starts_with("### 무엇이 문제인가요?\n") && all["body"].ends_with(&end), "{}", all["body"]);

        let all = read(&facts().address(Kind::Improvement));
        assert_eq!((&*all["template"], &*all["title"]), ("improve.yml", "개선 요청: 3호선 & #1 오금행"));
        assert_eq!([&*all["place"], &all["app"]], [place, "0.1.0 (48)"]);
        // Nothing of the device is needed for this.
        assert!(all.len() == 5 && !all.values().any(|v| v.contains("iPhone") || v.contains("iOS")));
        for part in ["사진이나 영상", "촬영일과 시각", "촬영 장소와 방향", "- [ ] ", &format!("### 앱과 위치\n- 앱: 0.1.0 (48)\n{rows}")] {
            assert!(all["body"].contains(part), "{part}: {}", all["body"]);
        }
    }
    /// The note names whatever the address carries.
    #[test]
    fn the_notes_tell_all_that_is_sent() {
        let here = ["앱 버전", "노선", "방향", "역", "시점", "게임 내 시각"];
        for kind in Kind::ALL {
            assert!(here.iter().all(|word| kind.note().contains(word)), "{}", kind.note());
        }
        let device = ["기기 모델", "운영체제", "메모리 부족 기록", "소리(", "음량", "재생 상태", "음성 수", "출력 장치", "중단 기록"];
        assert!(device.iter().all(|word| Kind::Problem.note().contains(word)));
        assert!(!device.iter().any(|word| Kind::Improvement.note().contains(word)));
    }
    /// GitHub leaves out what has no field of that name.
    #[test]
    fn the_forms_have_the_fields() {
        for kind in Kind::ALL {
            let (ids, all) = (ids(kind.form()), read(&facts().address(kind)));
            for key in all.keys().filter(|k| !["template", "title", "body"].contains(&&***k)) {
                assert!(ids.contains(key), "{kind:?}: {key} {ids:?}");
            }
            let mut once = ids.clone();
            once.sort();
            once.dedup();
            assert_eq!(once.len(), ids.len());
        }
    }
    #[test]
    fn unknown_facts_are_left_out() {
        for kind in Kind::ALL {
            let all = read(&Facts { app: "0.1.0 (48)".into(), ..Facts::default() }.address(kind));
            assert_eq!(all["title"], format!("{}:", kind.title()));
            assert!(!all.contains_key("place") && !all["body"].contains("- 역") && all["body"].contains("- 앱"));
        }
    }
    #[test]
    fn a_long_address_survives_the_login() {
        let long = Facts { sound: "가".repeat(5000), station: "동대문역사문화공원 → 을지로4가".into(), ..facts() };
        let longest = "나".repeat(500);
        let worst = Facts { app: longest.clone(), device: longest.clone(), system: longest.clone(), line: longest.clone(), bound: longest.clone(), station: longest.clone(), view: longest.clone(), memory: longest.clone(), time: longest, ..long.clone() };
        for kind in Kind::ALL {
            for facts in [facts(), long.clone(), worst.clone()] {
                let address = facts.address(kind);
                assert!(after_login(&address) <= LONGEST, "{kind:?} {} {}", address.len(), after_login(&address));
            }
            // Only the sound gives way.
            assert!(read(&long.address(kind))["place"].contains("을지로4가"));
        }
        assert!(read(&long.address(Kind::Problem))["sound"].chars().count() >= 40);
    }
}
