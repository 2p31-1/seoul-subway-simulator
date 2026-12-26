//! How the cycles before the exits were left: their colours, how they lean and
//! where a place in the row is free. All of it comes from the place itself, as
//! in `loose`. Hired ones are all alike and stand straight. A row has free
//! places only where its photograph shows some.
use super::*;
use crate::geom::Matrix4;

/// What the photograph shows of one row.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Row {
    /// One place in eight is free.
    pub gaps: bool,
    /// The colour of hired ones, over the white one of `street_kr`.
    pub hired: Option<u32>,
}
/// Station and number of places.
type Key = (&'static str, u32);
/// Free places between the cycles: #2028, #3700, #34312, #34399, #488, #29333,
/// #2546, #24490. The other rows are closed, or too far away to tell.
pub(super) const GAPS: [Key; 8] =
    [("독립문", 8), ("용마산", 9), ("잠실나루", 24), ("반월", 8), ("송파나루", 3), ("주엽", 16), ("일산", 5), ("송도달빛축제공원", 5)];
/// White and green ones (#2028, #28542, #34376, #30175, #28581, #30335) and
/// yellow ones (#34396).
pub(super) const HIRED: [(Key, u32); 7] = [
    (("독립문", 8), 0xffffff),
    (("금호", 1), 0xffffff),
    (("영등포", 7), 0xffffff),
    (("둔촌오륜", 8), 0xffffff),
    (("삼성", 1), 0xffffff),
    (("양천구청", 1), 0xffffff),
    (("상록수", 8), 0xf0c02c),
];

impl Row {
    pub(super) fn of(station: &str, n: u32) -> Self {
        let own = |key: &Key| key.0 == station && key.1 == n;
        Self { gaps: GAPS.iter().any(own), hired: HIRED.iter().find(|(key, _)| own(key)).map(|(_, tint)| *tint) }
    }
}
/// The colour of somebody's own cycle, over the white one of `street_kr`. Most
/// are dark or grey, some blue or red (#28498, #3678, #30392). The shares are
/// estimates.
pub(super) fn own(seed: u32, salt: u32) -> u32 {
    const TINTS: [u32; 8] = [0x4a4e55, 0x5a5e62, 0x5a5e62, 0x84898c, 0x84898c, 0x8f9db8, 0xb87f78, 0xffffff];
    TINTS[(share(seed, salt) * 8.) as usize]
}
/// Leant over to its stand, by one to nearly two degrees, est. The wheels stay
/// on the ground.
pub(super) fn leant(pose: &Matrix4, seed: u32) -> Matrix4 {
    let lean = *Matrix4::new().make_rotation_z(0.01 + 0.02 * share(seed, 71));
    *Matrix4::new().multiply_matrices(*pose, lean)
}
/// A grey just below white, for plants that do not all have the same green.
pub(super) fn shade(seed: u32) -> u32 {
    let v = 255 - (share(seed, 72) * 30.) as u32;
    v << 16 | v << 8 | v
}
