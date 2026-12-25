//! Small things of the platforms that photographs show and the station files
//! did not have. The stations ask here whether to place them.

/// Telephones with the red plate on the platform posts. Hoegi, Line 1.
pub(crate) fn phones(stop: &str) -> bool {
    !bare() && stop == "123"
}
/// Drink machines against the platform walls, and how far from the middle.
/// Ichon, Line 4: a green and a yellow one side by side. The distance is
/// chosen to keep clear of the seats and the hydrant, not measured.
pub(crate) fn machines(line: &str, stop: &str) -> Option<([u32; 2], f64)> {
    (!bare() && line == "K4" && stop == "430").then_some(([0x1f6a3e, 0xd9cf6a], 60.))
}
fn bare() -> bool {
    #[cfg(test)]
    return super::super::BARE.get();
    #[cfg(not(test))]
    false
}
