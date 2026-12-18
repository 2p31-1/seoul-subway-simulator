//! src/train/lcd.ts (only the gangway board so far)

/// Sets with a display above the gangway door.
pub fn gangway_led(code: &str, number: &str) -> bool {
    matches!(code.as_bytes(), [b'K', b'3'..=b'5', ..]) || code.starts_with("K2") && matches!(number, "2045" | "2545")
}
