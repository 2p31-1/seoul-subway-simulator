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
    if id.starts_with('P') || matches!(number, Some(516 | 536 | 540..=543 | 545..=553)) {
        let branch = id.starts_with('P') || id == "548";
        return Some(DoorHead { band: Some(if branch { 0x555a66 } else { 0x747b87 }), stripe: id == "536" });
    }
    // The extension to Hanam prints the names on plain white panels, and so do the
    // new doors of Gimpo Airport (18777, 28662, 41310).
    let renewed = number == Some(512) && !crate::material::WEB_LOOK;
    Some(DoorHead { band: None, stripe: number.is_some_and(|n| n < 554) && !renewed })
}

/// Glass of the platform doors on Lines 5 and 6. The leaves carry a notice at
/// eye level and another at the foot, without a bar. Only the emergency exits
/// between them have a push bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorPanes {
    /// Edge of the glass.
    pub rim: u32,
    pub frame: Option<u32>,
    pub glass: Option<u32>,
    /// Push bar of the fixed panes, on each of them or on the first beside a door.
    pub bar: u32,
    pub every: bool,
    /// Lit advertising frames that cover every other set of fixed panes.
    pub ads: bool,
}
pub fn door_panes(route: &str, id: &str) -> Option<DoorPanes> {
    let number = id.parse::<u32>().unwrap_or(0);
    let pale = DoorPanes { rim: 0x5e7674, frame: None, glass: None, bar: 0xc9cf4a, every: true, ads: false };
    if route == "K6" && id != "648" {
        let ads = matches!(number, 617 | 619 | 622 | 623 | 625 | 626 | 630 | 631 | 634 | 639 | 641 | 642 | 645);
        return Some(DoorPanes { ads, ..pale });
    }
    if !route.starts_with("K5") {
        return None;
    }
    if number >= 554 {
        return Some(DoorPanes { rim: 0x2f3434, frame: Some(0xb9bbb8), glass: Some(0x5c6262), bar: 0xc98f45, ..pale });
    }
    if !crate::material::WEB_LOOK {
        // Black glass in cream frames at Gimpo Airport (18777, 28662, 41310, 41313),
        // slate frames at Woojangsan (29834).
        let renewed = DoorPanes { glass: Some(0x5c6262), ..pale };
        match number {
            512 => return Some(DoorPanes { rim: 0x2f3434, frame: Some(0xd9d6ca), bar: 0xd0ac35, ..renewed }),
            516 => return Some(DoorPanes { rim: 0x3c4548, frame: Some(0x536269), bar: 0xd9b02e, ..renewed }),
            _ => {}
        }
    }
    let east = door_head(route, id).is_some_and(|head| head.band.is_some());
    let ads = matches!(number, 520 | 521 | 523 | 524 | 528 | 534 | 537 | 539 | 545..=547)
        // 4547 and 29844, 4546 and 27786, 4545 and 29837, 27893 and 30344, 814 and 27463.
        || !crate::material::WEB_LOOK && matches!(number, 513 | 514 | 515 | 518 | 525);
    // Singeumho has bare metal round the glass (#28371).
    let rim = if !crate::material::WEB_LOOK && number == 538 { 0xaeb2b3 } else { pale.rim };
    Some(DoorPanes { rim, bar: if east { 0xc9cf4a } else { 0xa9cbb6 }, every: east, ads, ..pale })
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
        for id in ["510", "522", "534", "537", "538", "539", "544"] {
            assert_eq!(door_head("K5", id), Some(DoorHead { band: None, stripe: true }), "{id}");
        }
        for id in ["554", "555", "556", "557", "558"] {
            assert_eq!(door_head("K5", id), Some(DoorHead { band: None, stripe: false }), "{id}");
        }
        assert_eq!(door_head("K7", "725"), None);
    }
}
