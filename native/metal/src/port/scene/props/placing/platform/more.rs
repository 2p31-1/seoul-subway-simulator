//! The third survey of the Korail platforms: the Suin-Bundang line west of
//! Jukjeon, both ends of the Gyeongui-Jungang and Gyeongchun lines and of
//! Line 1. Photographs by station are in props.md, distances are estimates.

use super::Fit;
use super::lamps::CUPS;
use super::machines::{SLIM, SNACK, YELLOW};

/// Marks a store cupboard, a print over a plain door, among the machines.
pub const STORE: u32 = 1 << 24;

pub fn fit(line: &str, stop: &str) -> Option<Fit> {
    let none = Fit::default();
    Some(match (line, stop) {
        ("Kd", "K209") => Fit { hydrants: &[-40., 40.], baskets: &[-33.], ..none },
        ("Kd", "K233") => Fit { baskets: &[-33.], cameras: true, ..none },
        ("Kd", "K250") => Fit { phones: &[33.], hydrants: &[43.], cameras: true, ..none },
        ("K4", "454") => Fit { bottles: &[33.], baskets: &[43.], cameras: true, ..none },
        ("K4", "455") => Fit { cameras: true, ..none },
        ("K4", "456") => Fit { phones: &[-33.], bottles: &[33.], cameras: true, ..none },
        ("Kd", "K259") => Fit { phones: &[33.], stops: &[-33.], cameras: true, ..none },
        // Between the seats and the picture boards, which other columns look at.
        ("Kd", "K260") => Fit { phones: &[-20.], stops: &[20.], ..none },
        ("Kd", "K261") => Fit { phones: &[-33.], bottles: &[-48.], baskets: &[48.], ..none },
        ("Kd", "K262") => Fit { stops: &[33.], baskets: &[-33.], ..none },
        ("Kd", "K263") => Fit { stops: &[43.], hydrants: &[-43.], ..none },
        ("Kd", "K264") => Fit { hydrants: &[33.], ..none },
        ("Kd", "K267") => Fit { phones: &[33.], cameras: true, ..none },
        ("KcS", "K315") => Fit { phones: &[33.], baskets: &[-33.], ..none },
        // Past the machines, which take the bay before the nearer column.
        ("Kc", "K316") => Fit { baskets: &[43.], ..none },
        // Both were seen before the brown fence (#53823, #937). The platform is
        // drawn as an island without one, so they stand at columns.
        ("Kc", "P313") => Fit { bottles: &[-18.], baskets: &[18.], ..none },
        ("Kc", "K318") => Fit { cameras: true, ..none },
        ("Kc", "K319") => Fit { stops: &[33.], bottles: &[43.], baskets: &[-33.], cameras: true, ..none },
        ("Kc", "K320") => Fit { bottles: &[-39.], ..none },
        ("Kc", "K321") => Fit { phones: &[43.], stops: &[-43.], hydrants: &[33.], baskets: &[24.], ..none },
        ("Kc", "K322") => Fit { bottles: &[-43.], baskets: &[-33.], ..none },
        ("Kc", "K323") => Fit { phones: &[43.], stops: &[-43.], cameras: true, ..none },
        ("Kc", "K324") => Fit { phones: &[-33.], cameras: true, ..none },
        ("Kc", "K325") => Fit { phones: &[-33.], ..none },
        ("Kc", "K327") => Fit { baskets: &[33.], ..none },
        ("Kc", "K328") => Fit { phones: &[43.], hydrants: &[33.], bottles: &[-33.], baskets: &[-43.], cameras: true, ..none },
        ("Kc", "K329") => Fit { baskets: &[-33.], ..none },
        ("Kc", "K330") => Fit { baskets: &[-33.], ..none },
        ("Kc", "K333") => Fit { phones: &[-43.], bottles: &[43.], cameras: true, ..none },
        ("Kc", "K335") => Fit { phones: &[43.], bottles: &[-33.], cameras: true, ..none },
        ("Kc", "K336") => Fit { phones: &[33.], ..none },
        ("Kc", "K124") => Fit { stops: &[33.], ..none },
        // A pier of the wall follows the column at 33 m.
        ("Kc", "K125") => Fit { hydrants: &[-33.], bottles: &[24.], cameras: true, ..none },
        ("Kc", "K127") => Fit { hydrants: &[-43.], baskets: &[43.], ..none },
        ("Kc", "K128") => Fit { stops: &[-33.], bottles: &[-39.], cameras: true, ..none },
        ("Kc", "K129") => Fit { bottles: &[-33.], cameras: true, ..none },
        ("Kc", "K130") => Fit { stops: &[-33.], bottles: &[-33.], ..none },
        ("Kc", "K131") => Fit { stops: &[43.], ..none },
        ("Kc", "K132") => Fit { bottles: &[43.], baskets: &[33.], cameras: true, ..none },
        ("Kc", "K133") => Fit { stops: &[43.], ..none },
        ("Kc", "K134") => Fit { cameras: true, ..none },
        ("Kc", "K135") => Fit { bottles: &[24.], ..none },
        ("Kc", "K136") => Fit { stops: &[-33., 39.], bottles: &[-39.], ..none },
        ("Kc", "K137") => Fit { baskets: &[-33.], ..none },
        ("Kc", "K138") => Fit { stops: &[39.], bottles: &[33.], baskets: &[-33.], ..none },
        ("Kf", "P123") => Fit { phones: &[43.], baskets: &[-43.], ..none },
        ("Kf", "P125") => Fit { baskets: &[33.], ..none },
        ("Kf", "P126") => Fit { phones: &[-33.], double: true, stops: &[39.], bottles: &[24.], baskets: &[24.], ..none },
        ("Kf", "P127") => Fit { stops: &[33.], hydrants: &[-33.], bottles: &[-33.], ..none },
        ("Kf", "P128") => Fit { phones: &[-39.], stops: &[-24.], hydrants: &[67.], baskets: &[39.], ..none },
        // Clear of the window bays, whose bars stand out beside the columns.
        ("Kf", "P129") => Fit { phones: &[33.], baskets: &[-24.], ..none },
        ("Kf", "P130") => Fit { phones: &[-33.], double: true, bottles: &[33.], baskets: &[39.], cameras: true, ..none },
        ("Kf", "P131") => Fit { phones: &[-39.], stops: &[33.], cameras: true, ..none },
        // A basket was seen too (19294). Before one of the four tubes of a
        // column it would stand between them.
        ("Kf", "P132") => Fit { phones: &[-24.], double: true, bottles: &[33.], ..none },
        ("Kf", "P133") => Fit { phones: &[-39.], baskets: &[33.], ..none },
        ("Kf", "P134") => Fit { phones: &[33.], double: true, stops: &[-33.], bottles: &[-39.], cameras: true, ..none },
        ("Kf", "P136") => Fit { phones: &[33.], bottles: &[-39.], ..none },
        ("Kf", "P137") => Fit { stops: &[39.], ..none },
        ("Kf", "P138") => Fit { phones: &[-39.], double: true, baskets: &[33.], ..none },
        ("Kf", "P139") => Fit { phones: &[24.], double: true, bottles: &[33.], ..none },
        ("K1", "100-2") => Fit { bottles: &[33.], ..none },
        ("K1", "100-1") => Fit { phones: &[-43.], cameras: true, ..none },
        ("K1", "100") => Fit { phones: &[43.], ..none },
        ("K1", "103") => Fit { stops: &[-33.], bottles: &[-43.], ..none },
        ("K1", "105") => Fit { bottles: &[33.], ..none },
        ("K1", "106") => Fit { hydrants: &[-33.], ..none },
        ("K1", "107") => Fit { bottles: &[33.], ..none },
        ("K1", "108") => Fit { bottles: &[-43.], ..none },
        ("K1", "P157-1") => Fit { baskets: &[43.], ..none },
        ("K1", "P158") => Fit { baskets: &[43.], ..none },
        ("K1", "P163") => Fit { phones: &[33.], double: true, ..none },
        ("K1", "P165") => Fit { baskets: &[43.], cameras: true, ..none },
        ("K1", "P166") => Fit { bottles: &[33.], ..none },
        ("K1", "P167") => Fit { stops: &[-33.], ..none },
        ("K1", "P168") => Fit { stops: &[-43.], ..none },
        ("K1", "P169") => Fit { stops: &[-33.], ..none },
        ("K1", "P170") => Fit { stops: &[43.], bottles: &[33.], ..none },
        ("K1", "P172") => Fit { stops: &[43.], bottles: &[33.], baskets: &[-43.], ..none },
        ("K1", "P173") => Fit { hydrants: &[-33.], bottles: &[43.], baskets: &[33.], ..none },
        ("K1", "P176") => Fit { hydrants: &[43.], baskets: &[-33.], ..none },
        ("K1", "P177") => Fit { bottles: &[-33.], ..none },
        _ => return None,
    })
}
/// At Geumgok and Gangchon only the booth was seen, so its machines are an
/// estimate.
pub fn vending(line: &str, stop: &str) -> Option<&'static [u32]> {
    const COFFEE: u32 = 0x3b4044;
    const PALE: u32 = 0xe4e6e4;
    const GREY: u32 = 0xb4b8bb;
    const ORANGE: u32 = 0xd0662a;
    const CREAM: u32 = 0xe8dfa6;
    const RED: u32 = 0xb23a30;
    Some(match (line, stop) {
        ("Kd", "K233") | ("Kc", "K125") => &[STORE | GREY, GREY],
        ("K4", "455") => &[CREAM, GREY],
        ("K4", "456") => &[SLIM | YELLOW, GREY],
        // Pictures of cups by day (39004): lit at night is an estimate.
        ("Kd", "K261") => &[CUPS | GREY, GREY, STORE | GREY],
        ("Kc", "K319") | ("K1", "107") | ("K1", "P176") => &[GREY, GREY, STORE | GREY],
        ("Kd", "K264") | ("Kc", "K322") | ("Kc", "K326") | ("Kc", "K130") | ("Kf", "P128") | ("Kf", "P132") | ("Kf", "P134") => &[GREY, GREY],
        // Pictures of cups here (35657), at Unjeong (40417), Chuncheon (40358) and Asan
        // (37377). Only those of Unjeong and Wollong (40392) were seen lit at night, the
        // others are an estimate. At Wollong the drink machine looks another way.
        ("Kc", "K333") => &[CUPS | GREY, GREY],
        ("Kd", "K265") => &[CUPS | GREY, GREY],
        ("Kc", "K316") => &[CREAM, PALE, STORE | CREAM],
        ("Kc", "K324") | ("Kc", "K127") | ("Kf", "P125") | ("Kf", "P137") | ("K1", "109") => &[GREY, STORE | GREY],
        ("Kc", "K327") => &[CREAM, GREY, STORE | CREAM],
        ("Kc", "K328") => &[STORE | CREAM, SLIM | YELLOW, GREY],
        ("Kc", "K329") => &[GREY, CUPS | GREY],
        ("Kc", "K331") => &[STORE | CREAM, GREY, SLIM | ORANGE, SNACK | PALE],
        ("Kc", "K334") => &[RED, GREY, STORE | CREAM],
        ("Kc", "K335") => &[GREY, SLIM | GREY],
        ("Kf", "P127") => &[GREY, COFFEE],
        ("Kc", "K129") => &[GREY],
        ("Kc", "K132") | ("Kc", "K135") => &[STORE | CREAM, GREY],
        // The cupboard is by that of the booth, the snacks at the other end (#36193).
        ("Kf", "P124") => &[SNACK | GREY, GREY, STORE | GREY],
        ("Kf", "P126") => &[GREY, GREY, STORE | CREAM],
        ("Kf", "P129") => &[GREY, SLIM | YELLOW, STORE | CREAM],
        ("Kf", "P130") | ("K1", "P162") => &[PALE],
        // Namchuncheon by day (37593).
        ("Kf", "P139" | "P140") => &[STORE | GREY, GREY, CUPS | GREY],
        ("K1", "100") => &[CREAM, CREAM],
        ("K1", "101") => &[PALE, COFFEE],
        ("K1", "P158") => &[STORE | CREAM, GREY, GREY],
        ("K1", "P159") => &[STORE | GREY, GREY, GREY, GREY],
        ("K1", "P165") => &[SLIM | GREY, PALE, SNACK | GREY],
        ("K1", "P171") => &[GREY, STORE | GREY, RED, STORE | GREY],
        ("K1", "P172") => &[CUPS | GREY, PALE],
        _ => return None,
    })
}
