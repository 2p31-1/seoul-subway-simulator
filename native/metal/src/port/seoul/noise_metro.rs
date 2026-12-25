//! Low cast parapets of Lines 2 and 4 and the high walls at Sindaebang, seen again
//! in photographs and in the cab film gPu-4oOsXZc.
//! The web has a folded sheet there or the plain parapet.
//! The wire fences at Yangchon and Geomam stand here too, from photographs, and the wall
//! before Sinnae, from a film.
use super::noise::NoiseRow;
use crate::material::WEB_LOOK;

// From 0 or to 1: `find` keeps them clear of the platforms.
static ROWS: [NoiseRow; 15] = [
    // 1908-1941 s. The left wall is in the sun, the cables on the right one hardly show in the shade.
    ("K2", "구로디지털단지", "대림", 0., 1., 0., "cableCast"),
    // 1998-2028 s on the right, photos 27440, 27463 and 27416 on the left.
    ("K2", "신대방", "구로디지털단지", 0., 1., 0., "cableCast"),
    // 2082-2115 s on both sides, and the window film 8NF0WlOcXkQ 4248-4296 s, #54323-54333.
    // They run from the platform to the cutting before the tunnel. Its place comes from
    // the time in the films, which differ by some 200 m there, so 0.42 is an estimate.
    ("K2", "신림", "신대방", 0.42, 1., 0., "ribPane"),
    // The green girders by the stream, 8NF0WlOcXkQ 4614 s (#54371) between walls at 4608 and
    // 4620 s, where the map has the line cross the road along Dorimcheon. The wall goes on
    // at 4623-4638 s (#54373-54376), where the web leaves it out. The ends are estimates.
    ("K2", "대림", "신도림", 0.08, 0.265, 0., "tallPane"),
    ("K2", "대림", "신도림", 0.265, 0.315, 0., "plateGirder"),
    ("K2", "대림", "신도림", 0.315, 0.505, 0., "tallPane"),
    ("K2", "대림", "신도림", 0.53, 0.69, 0., "tallPane"),
    // Photo 28827 on both sides, near Buramsan. Where it ends is an estimate.
    ("K4", "불암산", "상계", 0., 0.5, 0., "ribCast"),
    // Photos 1384 and 28764 towards Buramsan, 1385, 1430 and 24485 towards Nowon, over
    // eight spans and more. The far ends and the side that they do not show are estimates.
    ("K4", "불암산", "상계", 0.8, 1., 0., "foldPane"),
    ("K4", "상계", "노원", 0., 0.35, 0., "foldPane"),
    // Photo 26272 on the left, beside the crossover. Its end is an estimate too.
    ("K4", "노원", "창동", 0., 0.2, -1., "ribCast"),
    // Photos 45543 and 45547 on both sides. It gives way to the walls of the ramp, an estimate.
    ("Km", "양촌", "구래", 0., 0.065, 0., "barbFence"),
    // Photos 27892 and 42419: green, on the outer side of the road from Seoul, on past
    // the viaduct of Incheon Line 2. The far end is an estimate.
    ("Ke", "계양", "검암", 0.96, 1., 1., "lowFence"),
    // JQwcbkAgwAA 30-81 s, a film from the side window: on the sunny side of a winter noon, so
    // to the north, beyond the other road. It stands on the wall of the ramp up to 0.708, where
    // the ground of the port comes down to the rail. Nearer to the bore the two roads spread.
    // Both ends are estimates, the second by the last bridge.
    ("K6", "봉화산", "신내", 0.46, 0.708, -1., "tierPanel"),
    ("K6", "봉화산", "신내", 0.708, 0.8, -1., "tierPanel"),
];

#[cfg(test)]
thread_local! {
    /// Draws the rows, or leaves them out, whatever the look of the build.
    pub(crate) static SEEN: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Left out where the port is compared with the web.
pub fn rows() -> &'static [NoiseRow] {
    #[cfg(test)]
    if let Some(on) = SEEN.get() {
        return if on { &ROWS } else { &[] };
    }
    if WEB_LOOK { &[] } else { &ROWS }
}
