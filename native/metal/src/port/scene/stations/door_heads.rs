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

/// Glass of the platform doors on Lines 5 to 8. The leaves carry a notice at
/// eye level, without a bar. Only the emergency exits between them have a push
/// bar.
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
    /// Red plate at one end of the push bar that names the emergency exit.
    pub exit: bool,
    /// Dark strip across the leaves at waist height.
    pub waist: bool,
    /// The notice of the gap once more at the foot of the leaves.
    pub foot: bool,
    /// Colour of the strip with a line of small print and three signs.
    pub strip: Option<u32>,
    /// The strip is a thin film through which the glass still shows.
    pub film: bool,
    /// Rounded notice of the gap above the strip.
    pub pill: bool,
    /// Round arrow under the strip that shows which way the leaf slides.
    pub arrow: bool,
}
/// Doors of Lines 7 and 8 below ground. The first ones, as far as Gangnam-gu
/// Office and Hak-dong, have a pale bar and a second notice at the foot (555,
/// 28387). Those from Nonhyeon on and of old Line 8 have a yellow bar that
/// ends in a red plate (4205, 27311, 1300, 5501). The Byeollae extension has
/// black gaskets in white frames (4849, 4852, 4856). Dobongsan and Jayang have
/// white frames with a paler teal round the glass (5454, 6825, 18431, 29359).
fn later_panes(route: &str, number: u32) -> Option<DoorPanes> {
    let slate = DoorPanes {
        rim: 0x4f7f7a,
        frame: Some(0xc3c7c8),
        glass: None,
        bar: 0xd6bd2c,
        every: true,
        ads: false,
        exit: true,
        waist: true,
        foot: false,
        // Small print under the notice (5454, 5456, 5460, 2459, 5582, 5640,
        // 4205, 4849, 4851, 68), taken for the doors without a photograph too.
        strip: Some(0x3c4f57),
        // Hardly to be seen on most doors (52966, 27550, 914, 5582, 5614).
        film: true,
        pill: true,
        arrow: false,
    };
    match (route, number) {
        // Ivory frames with broad black gaskets at Namwirye (6315, 6328, 6332).
        ("K8", 821) => Some(DoorPanes { rim: 0x26292a, frame: Some(0xe6e2d9), ..slate }),
        // The strip is solid at Jayang (28567) and Sinpung (7245).
        ("K7", 710 | 728) => Some(DoorPanes { rim: 0x5f9698, frame: Some(0xe2e4e2), film: number != 728, ..slate }),
        ("K7", 743) => Some(DoorPanes { film: false, ..slate }),
        ("K7", 711..=731) => {
            // Arrows at Madeul, Nowon, Hagye and Taereung (5456, 5460, 5491, 2459).
            let arrow = matches!(number, 712 | 713 | 715 | 717);
            Some(DoorPanes { frame: Some(0xd3d5d2), bar: 0xa9cbb6, every: false, exit: false, foot: true, arrow, ..slate })
        }
        // No notice of the gap west of Sang-dong (5614, 5501, 5535), and a purple
        // strip at Sangok and Seoknam (6653, 1300).
        ("K7", 757..=759) => Some(DoorPanes { strip: Some(0x34454c), pill: false, ..slate }),
        ("K7", 760 | 761) => Some(DoorPanes { strip: Some(0x54435a), film: false, pill: false, ..slate }),
        // A second notice at the foot (301, 23797, 27550, 914, 5697).
        ("K7", 746) | ("K8", 811 | 814 | 822 | 827) => Some(DoorPanes { foot: true, ..slate }),
        ("K7", 732..=756) | ("K8", 810..=827) => Some(slate),
        ("K8", 804..=809) => Some(DoorPanes { rim: 0x26292a, frame: Some(0xd9d6d0), glass: Some(0x5d666b), ..slate }),
        _ => None,
    }
}
pub fn door_panes(route: &str, id: &str) -> Option<DoorPanes> {
    let number = id.parse::<u32>().unwrap_or(0);
    if !crate::material::WEB_LOOK && (route == "K7" || route == "K8") {
        return later_panes(route, number);
    }
    let pale = DoorPanes { rim: 0x5e7674, frame: None, glass: None, bar: 0xc9cf4a, every: true, ads: false, exit: false, waist: false, foot: true, strip: None, film: false, pill: true, arrow: false };
    if route == "K6" && id != "648" {
        let ads = matches!(number, 617 | 619 | 622 | 623 | 625 | 626 | 630 | 631 | 634 | 639 | 641 | 642 | 645);
        // Red plates at Gongdeok (922) and Yaksu (829).
        return Some(DoorPanes { ads, exit: !crate::material::WEB_LOOK, ..pale });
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
    Some(DoorPanes { rim, bar: if east { 0xc9cf4a } else { 0xa9cbb6 }, every: east, ads, exit: east && !crate::material::WEB_LOOK, ..pale })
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

    #[test]
    fn lines_seven_and_eight_have_three_kinds_of_doors() {
        if crate::material::WEB_LOOK {
            return;
        }
        let panes = |route, n: u32| door_panes(route, &n.to_string());
        for n in 711..=761 {
            assert_eq!(panes("K7", n).map(|p| p.exit), Some(n > 731 || n == 728), "{n}");
        }
        for n in 804..=827 {
            assert_eq!(panes("K8", n).map(|p| p.rim == 0x26292a), Some(n < 810 || n == 821), "{n}");
        }
        assert_eq!(panes("K7", 709), None);
        assert_eq!(panes("K7", 710), panes("K7", 728));
        assert!(panes("K7", 710).is_some());
    }
}
