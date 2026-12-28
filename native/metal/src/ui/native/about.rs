//! What the app says about itself. The words are in about.json, where they can
//! be changed. docs/metal-parity/app-store.md has those of the store.
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct File {
    ko: Words,
}
#[derive(Deserialize)]
pub struct Words {
    pub title: String,
    pub version: String,
    pub memory: String,
    pub unofficial: String,
    pub privacy: String,
}
static FILE: LazyLock<File> = LazyLock::new(|| serde_json::from_str(include_str!("about.json")).expect("the file is part of the program"));

pub fn words() -> &'static Words {
    &FILE.ko
}
