//! Telling of a problem on GitHub, in the browser of the player. The address
//! and the words are those of the web page: src/report.json, and
//! src/report.ts makes the same text.
use crate::touch::trip::View;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct File {
    address: String,
    ko: Words,
}
#[derive(Deserialize)]
pub struct Words {
    pub title: String,
    pub note: String,
    what: String,
    how: String,
    about: String,
    pub muted: String,
    pub volume: String,
    fields: HashMap<String, String>,
    views: HashMap<String, String>,
}
static FILE: LazyLock<File> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../src/report.json")).expect("the file is part of the program"));

pub fn words() -> &'static Words {
    &FILE.ko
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
    pub sound: String,
}
impl Facts {
    /// The page for a new issue, filled in.
    pub fn address(&self) -> String {
        let w = words();
        let title = [&*format!("{}:", w.title), &self.line, &self.bound].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        let rows = [
            ("app", &self.app),
            ("device", &self.device),
            ("system", &self.system),
            ("line", &self.line),
            ("bound", &self.bound),
            ("station", &self.station),
            ("view", &self.view),
            ("sound", &self.sound),
        ];
        // The description of the sound has no fixed length.
        let row = |(key, value): (&str, &String)| format!("- {}: {}", w.fields[key], value.chars().take(300).collect::<String>());
        let rows: Vec<_> = rows.into_iter().filter(|r| !r.1.is_empty()).map(row).collect();
        let body = format!("### {}\n\n\n\n### {}\n\n\n\n### {}\n{}\n", w.what, w.how, w.about, rows.join("\n"));
        format!("{}?title={}&body={}", FILE.address, encode(&title), encode(&body))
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

    /// tests/report.test.mjs has the same text.
    #[test]
    fn same_address_as_the_web() {
        let facts = Facts { line: "3호선 & #1".into(), bound: "오금행".into(), station: "옥수 → 압구정".into(), view: words().view(View::Free).into(), sound: "100% '가' (나)\n+?=/😀".into(), ..Facts::default() };
        assert_eq!(facts.address(), include_str!("../../../../../tests/report-address.txt").trim_end());
        let long = Facts { sound: "가".repeat(5000), ..facts };
        assert!(long.address().len() < 6000);
    }
}
