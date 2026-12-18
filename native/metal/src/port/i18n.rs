//! Language of the interface (src/i18n.ts).
//!
//! The Seoul page is always `<html lang="ko">`, so `isKorean()` holds and
//! the Japanese and English wording of the shared code is never chosen.
//! The preference handling and the Tokyo service notices are not ported.
use crate::identity::{display_line, display_text};
use crate::lines::{Line, Stop};
use crate::seoul::ko::korean;

pub fn is_english() -> bool {
    false
}
pub fn is_korean() -> bool {
    true
}
pub fn tr(ja: &str, en: &str) -> String {
    korean(ja, en)
}
pub fn line_name(code: &str) -> String {
    let s = display_line(code);
    tr(s.name, s.en)
}
pub fn operator_name(code: &str) -> String {
    let s = display_line(code);
    tr(s.operator, s.operator_en)
}
pub fn model_name(line: &Line) -> String {
    tr(&line.model, &format!("{} Series", line.train.series))
}
pub fn station_name(s: &Stop) -> String {
    tr(&s.name, if s.en.is_empty() { &s.name } else { &s.en })
}
/// The English name of a station, only used in English.
pub fn place(jp: &str) -> String {
    jp.into()
}
pub fn service_type(jp: &str) -> String {
    display_text(jp)
}
