//! Name strips over the platform doors of Lines 5 and 6, read off platform
//! photographs listed in docs/seoul-platform-form.md.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorHead {
    /// Dark band behind white names. The casing above it is bare metal.
    pub band: Option<u32>,
    /// Line colour running above the names, not along the door leaves.
    pub stripe: bool,
}
pub fn door_head(route: &str, id: &str) -> Option<DoorHead> {
    if route == "K6" && id != "648" {
        return Some(DoorHead { band: Some(0x5d6264), stripe: false });
    }
    if !route.starts_with("K5") {
        return None;
    }
    // Woojangsan, the stations with doors of 2009 and later in the east, and the
    // Macheon branch. Wangsimni had a white strip before its doors were renewed.
    let number = id.parse::<u32>().ok();
    if id.starts_with('P') || matches!(number, Some(516 | 536 | 538 | 540..=543 | 545..=553)) {
        return Some(DoorHead { band: Some(0x555a66), stripe: id == "536" });
    }
    // The extension to Hanam prints the names on plain white panels.
    Some(DoorHead { band: None, stripe: number.is_some_and(|n| n < 554) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slate_strips_run_along_line_six_and_the_later_doors_of_line_five() {
        let band = |route, id: &str| door_head(route, id).and_then(|head| head.band);
        for n in 610..=647 {
            assert!(band("K6", &n.to_string()).is_some(), "{n}");
        }
        assert_eq!(door_head("K6", "648"), None);
        for id in ["516", "536", "540", "545", "553", "P549", "P555"] {
            assert!(band("K5M", id).is_some(), "{id}");
        }
        for id in ["510", "522", "534", "537", "539", "544"] {
            assert_eq!(door_head("K5", id), Some(DoorHead { band: None, stripe: true }), "{id}");
        }
        for id in ["554", "555", "556", "557", "558"] {
            assert_eq!(door_head("K5", id), Some(DoorHead { band: None, stripe: false }), "{id}");
        }
        assert_eq!(door_head("K7", "725"), None);
    }
}
