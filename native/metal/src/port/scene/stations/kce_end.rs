//! Gyeongui–Jungang Line from Asin to Jipyeong: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger. Places
//! that no photograph fixes are marked as estimates.
use super::kce_east::here;

/// Number and names of the boards over one edge of a platform, from the name
/// beside the number. The boards for Yongmun at Yangpyeong are not photographed.
pub fn way(code: &str, down: bool) -> Option<(&'static str, &'static [&'static str])> {
    const HOEGI: &[&str] = &["회기", "용산", "문산"];
    const GURI: &[&str] = &["구리", "용산", "문산"];
    Some(match (code, down) {
        // 4530. No board for Yongmun is photographed at Asin, its words are those of
        // the next station and an estimate.
        ("K133", true) => ("2", &["양평", "용문"]),
        ("K133", false) => ("3", HOEGI),
        // 4529, and the board at the gates (20206, 31770).
        ("K134", true) => ("1", &["양평", "용문"]),
        ("K134", false) => ("2", HOEGI),
        // The face of 8, closed now, has the same words (6005, 33544, 34977, 37942).
        ("K135", false) => ("7", HOEGI),
        // 1970, 31761. 1971, 4528.
        ("K136", true) => ("2", &["용문"]),
        ("K136", false) => ("3", GURI),
        // The end of the line. No board of this island is photographed, an estimate.
        ("K137", true) => ("2", &["지평"]),
        // After the board at the gates (32909), the same for both edges.
        ("K137", false) => ("6", GURI),
        // 29780, 31758.
        ("K138", _) => ("4", &["양평", "청량리"]),
        _ => return None,
    })
}
/// Number of the other edge of the island: Asin (4530), Yangpyeong (28750),
/// Wondeok (1970, 4528) and Jipyeong (29780). Yongmun after the board at the gates (32909).
pub fn far(line: &str, code: &str, number: &str) -> Option<&'static str> {
    if !here(line, code) {
        return None;
    }
    match (code, number) {
        ("K133" | "K135" | "K136" | "K137", "2") => Some("1"),
        ("K133" | "K136", "3") => Some("4"),
        ("K135", "7") => Some("8"),
        ("K137", "6") => Some("5"),
        ("K138", "4") => Some("3"),
        _ => None,
    }
}
/// Amber exit boards: Asin (23137, 23138, 29789), Wondeok (23139) and Jipyeong
/// (23573).
pub fn amber_exit(line: &str, code: &str) -> bool {
    here(line, code) && matches!(code, "K133" | "K136" | "K138")
}
/// Platforms without advertising stands: Asin (4530, 23137, 23138, 29789), Obin
/// (20185, 29787, 34979), Yangpyeong (28750, 34977, 37943), Wondeok (1970, 1971,
/// 23139), Yongmun (30605) and Jipyeong (6006, 23573, 29779).
pub fn no_ads(line: &str, code: &str) -> bool {
    here(line, code) && ("K133"..="K138").contains(&code)
}
/// Obin: the benches stand along the wall (34978, 34979).
pub fn wall_bench(line: &str, code: &str) -> bool {
    here(line, code) && code == "K134"
}
