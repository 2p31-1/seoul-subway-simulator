//! src/train/metro-display.ts
// Reuse this part of the TGIS strip on the adjacent switch panel.
pub const SWITCH_REGION: [f64; 4] = [4., 296., 208., 40.];

/// Sets with the wide desk of Seoul Metro lines 2 to 8.
pub fn metro_desk(code: &str) -> bool {
    matches!(code.as_bytes(), [b'K', b'2'..=b'8', ..])
}
