//! Getting off through an open door of the player's train at a platform, and
//! on again. Places are in the space of a car: x to the right, z to the back.
type P = [f64; 2];

/// How near the side of the car somebody stands who walks out, and how near
/// it on the platform somebody who walks in.
const INSIDE: f64 = 0.5;
const OUTSIDE: f64 = 1.05;
/// From the middle of a door to where a body still fits through.
const ROOM: f64 = 0.5;
/// How straight at the door the way must lead, as the cosine of the angle.
const STRAIGHT: f64 = 0.7;
/// Where to stand afterwards: from the edge of the platform, nearer if
/// something is in the way, and from the side of the car.
const ASHORE: [f64; 4] = [1.2, 0.9, 0.65, 0.4];
pub const ABOARD: f64 = 0.62;
/// Seconds the eye takes from one floor to the other.
pub const CROSSING: f64 = 0.9;

/// Where to stand on the platform, from its edge and along the track from the
/// door. Straight ahead if possible, otherwise beside it.
pub fn spots() -> impl Iterator<Item = [f64; 2]> {
    let along = (0..=7).flat_map(|i| [f64::from(i) * 0.35, f64::from(i) * -0.35]).skip(1);
    along.flat_map(|z| ASHORE.map(|x| [x, z]))
}

/// The doors that are open now.
#[derive(Clone, Copy, Debug)]
pub struct Doorway<'a> {
    /// 1 on the right, -1 on the left.
    pub side: f64,
    /// Half the width of the car.
    pub half: f64,
    /// The middles of the doors.
    pub doors: &'a [f64],
}
impl Doorway<'_> {
    fn door(&self, z: f64) -> Option<f64> {
        self.doors.iter().copied().find(|d| (d - z).abs() < ROOM)
    }
    fn straight(way: P, side: f64) -> bool {
        let long = way[0].hypot(way[1]);
        long > 1e-6 && way[0] * side > STRAIGHT * long
    }
    /// The door a passenger at `at` leaves by, who wants to go `way`.
    pub fn leave(&self, at: P, way: P) -> Option<f64> {
        let near = at[0] * self.side > self.half - INSIDE && Self::straight(way, self.side);
        self.door(at[1]).filter(|_| near)
    }
    /// The door somebody on the platform comes in by.
    pub fn enter(&self, at: P, way: P) -> Option<f64> {
        let gap = at[0] * self.side - self.half;
        let near = (-INSIDE..OUTSIDE).contains(&gap) && Self::straight(way, -self.side);
        self.door(at[1]).filter(|_| near)
    }
}

#[cfg(test)]
#[path = "boarding/tests.rs"]
mod tests;
