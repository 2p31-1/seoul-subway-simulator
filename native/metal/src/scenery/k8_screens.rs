use crate::mesh::GLASS;

// Commons platform references (approximate tints):
// 804: 20240810 8호선 별내역 승강장.jpg
// 806: Donggureung_station_platform.jpg
// 808: Jangja_Lake_Park_station_platform.jpg
/// Glass and warning-band overrides for the shared platform screen doors.
pub(super) fn materials(line: &str, stop: &str) -> (Option<u32>, Option<u32>) {
    let dark_glass = Some(GLASS | 0x354347);
    match (line, stop) {
        ("K8", "804") => (dark_glass, None),
        ("K8", "806" | "808") => (dark_glass, Some(0xf4c633)),
        _ => (None, None),
    }
}
