//! src/scene/openStation.ts (not ported yet)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apron {
    pub left: f64,
    pub right: f64,
    /// -1 or 1 for a railing on that side, else 0.
    pub fence: f64,
}
/// `bench(d, x, s)`
pub type Bench<'a> = &'a dyn Fn(f64, f64, f64);
