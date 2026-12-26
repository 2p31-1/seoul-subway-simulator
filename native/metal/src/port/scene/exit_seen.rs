//! 출구마다 사진에서 읽은 모습. 한 줄이 한 출구라 다른 목록(exit-form.json, exit-shape.json)보다 고치기 쉽고,
//! 겹치면 이쪽이 앞선다. 단 수는 사진에서 센 것이라 하나쯤 틀릴 수 있다.
use super::stations::exit_form::{Stand, Totem};
use super::subway_entrances::Entrance;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pole {
    None,
    Teal,
    Black,
    Blue,
    Grey,
    Amber,
    Sky,
    Aqua,
    Plum,
    Slate,
}
impl Pole {
    pub fn totem(self) -> Option<Totem> {
        Some(match self {
            Pole::None => return None,
            Pole::Teal => Totem::Teal,
            Pole::Black => Totem::Black,
            Pole::Blue => Totem::Blue,
            Pole::Grey => Totem::Grey,
            Pole::Amber => Totem::Amber,
            Pole::Sky => Totem::Sky,
            Pole::Aqua => Totem::Aqua,
            Pole::Plum => Totem::Plum,
            Pole::Slate => Totem::Slate,
        })
    }
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Seen<'a> {
    /// 표지 기둥의 색과 선 쪽(들어가는 사람 기준).
    pub pole: Option<Pole>,
    pub side: Option<Stand>,
    /// 보도에서 문턱까지의 단.
    pub steps: Option<f64>,
    /// 왼쪽부터 `s` 계단, `e` 에스컬레이터.
    #[serde(borrow)]
    pub mouth: Option<&'a str>,
    pub stone: Option<bool>,
    pub iron: Option<bool>,
    /// 시의 표준 지붕 틀.
    pub city: Option<bool>,
    /// 지붕의 꼴: exit-form.json의 `form.slope`나 exit-shape.json의 `shape.gate`처럼 적는다.
    #[serde(borrow)]
    pub kit: Option<&'a str>,
    #[serde(borrow)]
    pub roof: Option<&'a str>,
    #[serde(borrow)]
    pub wall: Option<&'a str>,
}
static SEEN: LazyLock<HashMap<&str, Seen>> = LazyLock::new(|| serde_json::from_str(include_str!("../data/exit-seen.json")).unwrap());

pub fn seen(e: &Entrance) -> Option<&'static Seen<'static>> {
    SEEN.get(&*format!("{}/{}", e.station, e.exit))
}
/// `form.slope`의 `slope`.
pub fn kit(e: &Entrance, file: &str) -> Option<&'static str> {
    seen(e)?.kit?.strip_prefix(file)?.strip_prefix('.')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::exit_shape::KITS;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_row_names_an_exit_and_a_known_roof() {
        const FORMS: [&str; 6] = ["slope", "cap", "pier", "flare", "bow", "plain"];
        for (id, row) in SEEN.iter() {
            assert!(entrances().any(|e| format!("{}/{}", e.station, e.exit) == *id), "{id}");
            if let Some(kit) = row.kit {
                let known = kit.strip_prefix("form.").is_some_and(|k| FORMS.contains(&k)) || kit.strip_prefix("shape.").is_some_and(|k| KITS.iter().any(|(n, _)| *n == k));
                assert!(known, "{id} {kit}");
            }
            assert!(row.steps.is_none_or(|n| (0. ..=12.).contains(&n)), "{id}");
            assert!(row.mouth.is_none_or(|m| !m.is_empty() && m.len() <= 4 && m.chars().all(|c| "se".contains(c))), "{id}");
            assert!(row.roof.is_none_or(|r| ["glass", "slab", "open", "wall", "arch"].contains(&r)), "{id}");
            assert!(row.wall.is_none_or(|r| ["glass", "granite", "tile"].contains(&r)), "{id}");
        }
    }
}
