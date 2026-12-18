//! src/train/airport-display.ts (only the rectangles the desk needs; the
//! drawing is not ported yet)
use super::geometry::Rect;

const fn page(offset: f64, width: f64) -> Rect {
    [(offset + 2.) / 1152., 2. / 628., (width - 4.) / 1152., 336. / 628.]
}
pub const AIRPORT_SCREENS: [Rect; 3] = [page(0., 340.), page(340., 344.), page(684., 340.)];
