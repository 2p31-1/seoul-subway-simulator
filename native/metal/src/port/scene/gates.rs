//! Rows of screen doors which open for other trains than the player's: the
//! opposite platform, the loop where a local waits, the road of an express.
//! docs/driving-signals.md
use super::geometry::{Batch, slide, slide_along, track_ways};
use crate::geom::Vector3;
use crate::js;
use crate::model::{Instance, Model};

/// How far a leaf of a door goes.
pub fn stroke(door_width: f64) -> f64 {
    js::max(0.93, door_width * 0.5 + 0.17)
}

/// Parts that move along the platform as the doors open.
pub struct Sliding {
    pub model: Model,
    moved: f64,
    /// For the door leaves, the way along the track at each flat print.
    along: Vec<Vec<[f64; 2]>>,
}
impl Sliding {
    pub fn new(b: Batch) -> Self {
        Self { model: b.finish(), moved: 0., along: vec![] }
    }
    /// The panes and prints of a leaf stand square to its boxes. They have to
    /// go along the track with them, not towards the train.
    pub fn leaves(b: Batch) -> Self {
        let mut new = Self::new(b);
        new.along = track_ways(&new.model);
        new
    }
    pub fn slide(&mut self, distance: f64) {
        // The draws of one batch have moved by the same distance.
        let from = self.moved;
        for (i, draw) in self.model.draws.iter_mut().enumerate() {
            let mut moved = from;
            match self.along.get(i).filter(|ways| !ways.is_empty()) {
                Some(ways) => slide_along(&mut draw.instances, ways, &mut moved, distance),
                None => slide(&mut draw.instances, &mut moved, distance),
            };
            self.moved = moved;
        }
    }
    /// The instances of each draw, for the renderer after `update`.
    pub fn instances(&self) -> impl Iterator<Item = (usize, &[Instance])> {
        self.model.draws.iter().enumerate().map(|(i, d)| (i, &*d.instances))
    }
}

/// The edge of a platform on the map, as the middles of its doors.
#[derive(Clone, Debug, Default)]
pub struct Edge(Vec<Vector3>);
impl Edge {
    pub fn new(doors: impl IntoIterator<Item = Vector3>) -> Self {
        Self(doors.into_iter().collect())
    }
    pub fn middle(&self) -> Option<[f64; 3]> {
        self.0.get(self.0.len() / 2).map(|p| [p.x, p.y, p.z])
    }
    /// Metres from the edge to a point beside a train, on the same level.
    pub fn away(&self, p: [f64; 3]) -> Option<f64> {
        let near = |q: &Vector3| (q.x - p[0]).hypot(q.z - p[2]);
        let level = |q: &Vector3| (-1. ..3.).contains(&(q.y - p[1]));
        let pair = |w: &[Vector3]| {
            let (dx, dz) = (w[1].x - w[0].x, w[1].z - w[0].z);
            let t = (((p[0] - w[0].x) * dx + (p[2] - w[0].z) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
            Vector3 { x: w[0].x + dx * t, y: w[0].y, z: w[0].z + dz * t }
        };
        let between = self.0.windows(2).map(pair).filter(level).map(|q| near(&q));
        between.min_by(f64::total_cmp)
    }
    /// How far the doors of the trains that stand at this edge are open.
    pub fn open(&self, trains: &[([f64; 3], f64)]) -> f64 {
        let here = trains.iter().filter(|t| t.1 > 0. && self.away(t.0).is_some_and(|d| d < REACH));
        here.map(|t| t.1).fold(0., f64::max)
    }
}
/// The side of a train is less than this from the edge where its doors open.
pub const REACH: f64 = 0.8;

/// Doors of one edge while the station is being drawn.
pub struct Gates {
    pub leaves: [Batch; 2],
    pub edge: Edge,
}
impl Gates {
    pub fn new(b: &Batch) -> Self {
        // The doors of another floor hang at the height of that floor.
        let leaf = |name| {
            let new = Batch::new(&b.course, &b.kit, name);
            new.at_height_of(b);
            new
        };
        Self { leaves: ["Other doors A", "Other doors B"].map(leaf), edge: Edge::default() }
    }
    pub fn both(&self) -> [&Batch; 2] {
        self.leaves.each_ref()
    }
    /// Leave them with the station. `doors` are the middles along `b`.
    pub fn keep(mut self, b: &Batch, doors: &[f64], x: f64, floor: f64) {
        self.edge = Edge::new(doors.iter().map(|d| b.coord(*d, x, floor)));
        b.gates.borrow_mut().push(self);
    }
}
/// The same in a finished station.
pub struct Row {
    pub leaves: [Sliding; 2],
    pub edge: Edge,
    pub open: f64,
}
impl Row {
    /// None where nothing moves, such as a railing.
    pub fn new(gates: Gates) -> Option<Self> {
        let leaves = gates.leaves.map(Sliding::leaves);
        let some = leaves.iter().any(|l| !l.model.draws.is_empty());
        some.then_some(Self { leaves, edge: gates.edge, open: 0. })
    }
    /// True when they have moved.
    pub fn update(&mut self, open: f64, stroke: f64) -> bool {
        if js::abs(open - self.open) < 0.0001 {
            return false;
        }
        self.open = open;
        let [a, b] = &mut self.leaves;
        a.slide(-open * stroke);
        b.slide(open * stroke);
        true
    }
}
