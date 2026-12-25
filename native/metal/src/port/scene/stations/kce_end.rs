//! Gyeongui–Jungang Line from Asin to Jipyeong: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger. Places
//! that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::kce_east::here;
use super::metro_kit::extinguisher;
use super::platform_furniture::litter_basket;
use crate::scene::geometry::Batch;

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
        // 6005, 33544, 34977, 37942.
        ("K135", false) => ("8", HOEGI),
        // 1970, 31761. 1971, 4528.
        ("K136", true) => ("2", &["용문"]),
        ("K136", false) => ("3", GURI),
        // After the board at the gates (32909), the same for both edges.
        ("K137", true) => ("6", GURI),
        ("K137", false) => ("5", GURI),
        // 29780, 31758.
        ("K138", _) => ("4", &["양평", "청량리"]),
        _ => return None,
    })
}
/// Number of the other edge of the island: Asin (4530), Yangpyeong (28750),
/// Wondeok (1970, 4528) and Jipyeong (29780).
pub fn far(line: &str, code: &str, number: &str) -> Option<&'static str> {
    if !here(line, code) {
        return None;
    }
    match (code, number) {
        ("K133" | "K136", "2") => Some("1"),
        ("K133" | "K136", "3") => Some("4"),
        ("K135", "8") => Some("7"),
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

/// Yangpyeong: a grey-blue machine beside a cream cabinet (31768, 37942). False
/// elsewhere.
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64) -> bool {
    if code != "K135" {
        return false;
    }
    vendors(b, d, x, f, s, &[0xe3dfa9, 0x9a9fa9], true);
    true
}
/// Clear litter baskets in the row of columns at Yongmun (30605) and Jipyeong
/// (6006, 37920), there with an extinguisher at the foot of the column (6006).
/// Their pitch is an estimate.
pub fn baskets(b: &Batch, code: &str, d: f64, x: f64, f: f64) {
    if !matches!(code, "K137" | "K138") {
        return;
    }
    litter_basket(b, d + 0.95, x, f, true);
    if code == "K138" {
        extinguisher(b, d + 0.5, x, f);
    }
}
