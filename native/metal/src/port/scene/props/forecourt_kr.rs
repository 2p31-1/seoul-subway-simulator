//! Additional fittings on the Seohae and northern forecourts. A row belongs to
//! one settled entrance. The photographs identify the objects and their sides;
//! distances from the stairs are estimates. Existing pavement, exit structures,
//! roads and the older furniture have priority.
use super::*;
use crate::material::WEB_LOOK;
use crate::scene::land::Land;
use crate::scene::stations::exit_court::{COURT, court_ground};
use crate::scene::stations::exit_form::{exit_form, pole_place, steps_reach};
use crate::scene::subway_entrances::{self, Entry};
use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, PI};

mod amenities;
mod ansan;
mod ground;
mod mobility;
mod north;
mod siheung;

pub use amenities::Amenity;
pub use ground::Ground;
pub use mobility::Mobility;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    Ground(Ground),
    Mobility(Mobility),
    Amenity(Amenity),
}
impl From<Ground> for Item {
    fn from(kind: Ground) -> Self {
        Self::Ground(kind)
    }
}
impl From<Mobility> for Item {
    fn from(kind: Mobility) -> Self {
        Self::Mobility(kind)
    }
}
impl From<Amenity> for Item {
    fn from(kind: Amenity) -> Self {
        Self::Amenity(kind)
    }
}
impl Item {
    /// Overall width, height above grade and depth in metres.
    pub fn size(self) -> Vector3 {
        match self {
            Self::Ground(k) => ground::size(k),
            Self::Mobility(k) => mobility::size(k),
            Self::Amenity(k) => amenities::size(k),
        }
    }
    /// Draw an individual model on a caller-supplied level surface. The owner
    /// of a hand-built square can use this without the entrance tables.
    pub fn model(self, b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
        self.on_grade(b, p, yaw, seed, lod, [0.; 2])
    }
    fn on_grade(self, b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, rise: [f64; 2]) -> Vector3 {
        match self {
            Self::Ground(k) if self.paving() => ground::paving(b, p, yaw, seed, lod, k, rise),
            Self::Mobility(k) if self.parking() => mobility::parking(b, p, yaw, seed, lod, k, rise),
            Self::Mobility(k) if self.cycles() => mobility::bicycles(b, p, yaw, seed, lod, k, rise),
            Self::Amenity(Amenity::Lid) => amenities::lid(b, p, yaw, lod, rise),
            Self::Ground(k) => ground::model(b, p, yaw, seed, lod, k),
            Self::Mobility(k) => mobility::model(b, p, yaw, seed, lod, k),
            Self::Amenity(k) => amenities::model(b, p, yaw, seed, lod, k),
        }
    }
    fn paving(self) -> bool {
        matches!(self, Self::Ground(Ground::Brick | Ground::Twin | Ground::Band | Ground::Arcs))
    }
    fn parking(self) -> bool {
        matches!(self, Self::Mobility(Mobility::ParkingBay | Mobility::ParkingStop))
    }
    fn cycles(self) -> bool {
        use Mobility::*;
        matches!(
            self,
            Self::Mobility(BikeArch | BikeRoof | BikeEmpty | BikeHood | BikeRack | Kickboard)
        )
    }
    /// Largest difference between the high and low residual. Only the
    /// embedded supports can bridge a step. Wheels must follow the road.
    fn base(self) -> Foot {
        if self.parking() {
            return Foot::Follow(0.006);
        }
        if self.paving() {
            return Foot::Follow(0.012);
        }
        if self.cycles() {
            return Foot::Follow(0.030);
        }
        match self {
            Self::Ground(Ground::TreeGuard) => Foot::Stakes,
            Self::Ground(_) => Foot::Post(0.18),
            Self::Mobility(Mobility::TaxiArch | Mobility::TaxiStand | Mobility::BusStop)
            | Self::Amenity(Amenity::Map | Amenity::Ringed | Amenity::Dark | Amenity::Recycling) => Foot::Post(0.30),
            Self::Amenity(Amenity::Lid) => Foot::Follow(0.006),
            Self::Amenity(Amenity::Fence | Amenity::Deck | Amenity::SandBox | Amenity::StoneMap | Amenity::Pergola | Amenity::TwinLamp) => {
                Foot::Post(0.24)
            }
            _ => Foot::Level(0.030),
        }
    }
    fn contact(self) -> [f64; 2] {
        if matches!(self, Self::Ground(Ground::TreeGuard)) {
            return [1.10, 1.10];
        }
        if matches!(self, Self::Ground(Ground::TreePit)) {
            return [1.32, 1.32];
        }
        if matches!(self, Self::Amenity(Amenity::TwinLamp)) {
            return [0.38, 0.38];
        }
        let d = self.size();
        [d.x, d.z]
    }
}
#[derive(Clone, Copy)]
enum Foot {
    Follow(f64),
    Level(f64),
    Post(f64),
    Stakes,
}

/// In metres from the stairwell centre, u to the right when leaving, v into
/// the entrance. At yaw zero the model faces +v; PI points out of the exit.
struct Site<'a> {
    station: &'a str,
    exit: &'a str,
    width: f64,
    length: f64,
    spots: RefCell<Vec<Spot>>,
}
impl Site<'_> {
    fn put(&self, u: f64, v: f64, yaw: f64, kind: impl Into<Item>) {
        self.raised(u, v, yaw, 0., kind);
    }
    /// Some station houses already draw a forecourt 9 cm above the terrain.
    fn raised(&self, u: f64, v: f64, yaw: f64, height: f64, kind: impl Into<Item>) {
        self.spots.borrow_mut().push(Spot {
            u,
            v,
            yaw,
            height,
            kind: kind.into(),
        });
    }
}

fn rows(e: &Entry) -> Vec<Spot> {
    let site = Site {
        station: e.station,
        exit: e.exit,
        width: e.width,
        length: e.length,
        spots: RefCell::default(),
    };
    match e.station {
        "신천" | "신현" | "시흥대야" | "시흥시청" => siheung::place(&site),
        "달미" | "선부" | "초지" => ansan::place(&site),
        "곡산" | "문산" | "춘천" => north::place(&site),
        _ => {}
    }
    site.spots.into_inner()
}

/// A second doorway of the building, in the same frame as sites_outer's
/// racks and planter. There is no second Entry for this door in the map.
fn other_door(e: &Entry) -> Option<Entry> {
    (e.node == "+곡산" && e.exit.is_empty()).then(|| Entry {
        x: -15545.32,
        z: -8861.06,
        yaw: -1.1537,
        exit: "2",
        length: 0.,
        ..*e
    })
}

#[derive(Clone, Copy, Debug)]
struct Spot {
    u: f64,
    v: f64,
    yaw: f64,
    height: f64,
    kind: Item,
}

fn turn(yaw: f64, x: f64, z: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(yaw);
    [x * c + z * s, z * c - x * s]
}
fn world(e: &Entry, u: f64, v: f64) -> [f64; 2] {
    let [x, z] = turn(e.yaw, u, v);
    [e.x + x, e.z + z]
}
impl Spot {
    fn valid(self) -> bool {
        let d = self.kind.size();
        [d.x, d.y, d.z].iter().all(|&n| n.is_finite() && n > 0. && n <= 20.)
            && self.u.is_finite()
            && self.v.is_finite()
            && self.yaw.is_finite()
            && (self.height == 0. || self.height == 0.09)
    }
    fn seed(self, e: &Entry) -> u32 {
        // Keep both distances and both travel directions in step. Suppressing
        // another object must not change this one.
        let mut h = 17u32;
        for b in e
            .node
            .bytes()
            .chain(e.exit.bytes())
            .chain(self.u.to_le_bytes())
            .chain(self.v.to_le_bytes())
        {
            h = h.wrapping_mul(31).wrapping_add(u32::from(b));
        }
        h
    }
    fn at(self, x: f64, z: f64) -> [f64; 2] {
        let [u, v] = turn(self.yaw, x, z);
        [self.u + u, self.v + v]
    }
    /// Project onto the two axes of a second rectangle. Neighbouring paving
    /// units share the line of their edge, never an area.
    fn separated(self, u: f64, v: f64, w: f64, d: f64, yaw: f64) -> bool {
        let [x, z] = turn(-yaw, self.u - u, self.v - v);
        let q = self.kind.size();
        let (s, c) = js::sin_cos(self.yaw - yaw);
        2. * x.abs() + 1e-7 >= w + c.abs() * q.x + s.abs() * q.z || 2. * z.abs() + 1e-7 >= d + s.abs() * q.x + c.abs() * q.z
    }
    fn overlaps(self, other: Self) -> bool {
        let clear = |a: Self, b: Self| {
            let d = b.kind.size();
            a.separated(b.u, b.v, d.x, d.z, b.yaw)
        };
        !clear(self, other) && !clear(other, self)
    }
    fn clear(self, e: &Entry, walk: Option<[f64; 2]>) -> bool {
        if !self.valid() {
            return false;
        }
        let front = -0.5 * e.length;
        let house = e.node.starts_with('+');
        let foot = if house { front } else { front - steps_reach(e, exit_form(e).steps) };
        if !self.separated(0., (foot - front) * 0.5, e.width + 0.16, -front - foot + 0.12, 0.)
            || !self.separated(0., foot - 3., 1.8, 6., 0.)
        {
            return false;
        }
        if house {
            return true;
        }
        if let Some([u, v]) = pole_place(e) {
            if !self.separated(u, v, 0.8, 0.8, 0.) {
                return false;
            }
        }
        if let Some([side, kerb]) = walk {
            // Preserve the turning strip and the whole row across the steps.
            if !self.separated(0., foot - 0.6, e.width, 0.5, 0.) || !self.separated(side * kerb * 0.5, foot - 2.4, kerb + 0.5, 0.55, 0.) {
                return false;
            }
        }
        true
    }
}

fn apron(e: &Entry, u: f64, v: f64) -> bool {
    let [l, r, a, b] = e.apron;
    let (w, d) = (e.width * 0.5, e.length * 0.5);
    !e.node.starts_with('+') && u >= -w - l && u <= w + r && v >= -d - a && v <= d + b
}

/// A fitted plane in the coordinates of the model, including its yaw.
/// Differences between the midpoints of opposite sides give the gradient.
/// Test the centre, edges and interior against it, including changes of paving.
#[derive(Clone, Copy, Debug)]
struct Grade {
    y: f64,
    rise: [f64; 2],
}
fn base(spot: Spot, sample: impl Fn(f64, f64, f64) -> Option<f64>) -> Option<Grade> {
    let [w, d] = spot.kind.contact();
    let nx = (w / 0.8).ceil() as i32;
    let nz = (d / 0.8).ceil() as i32;
    let dx = w / (2. * f64::from(nx));
    let dz = d / (2. * f64::from(nz));
    let r = dx.hypot(dz) * 0.5;
    let read = |x, z| {
        let [u, v] = spot.at(x, z);
        sample(u, v, r).filter(|y| y.is_finite())
    };
    let foot = spot.kind.base();
    let limit = match foot {
        Foot::Follow(h) | Foot::Level(h) | Foot::Post(h) => h,
        Foot::Stakes => 0.30,
    };
    let mut rise = [0.; 2];
    if matches!(foot, Foot::Follow(_)) {
        rise = [
            (read(w / 2., 0.)? - read(-w / 2., 0.)?) / w,
            (read(0., d / 2.)? - read(0., -d / 2.)?) / d,
        ];
        if rise[0].hypot(rise[1]) > 0.20 {
            return None;
        }
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in -nx..=nx {
        for j in -nz..=nz {
            let (x, z) = (f64::from(i) * dx, f64::from(j) * dz);
            let h = read(x, z)? - x * rise[0] - z * rise[1];
            lo = lo.min(h);
            hi = hi.max(h);
            if hi - lo > limit + 1e-8 {
                return None;
            }
        }
    }
    let y = match (foot, spot.kind) {
        (Foot::Stakes, _) => {
            let root = read(0., 0.)?;
            // The three stakes reach at least 158 mm below their origins.
            if hi - root > 0.15 || root - lo > 0.15 {
                return None;
            }
            root
        }
        (Foot::Post(_), _) => hi - 0.010,
        (_, Item::Amenity(Amenity::Lid)) => (lo + hi) * 0.5 + 0.0015,
        _ => (lo + hi) * 0.5,
    };
    Some(Grade { y, rise })
}

#[derive(Clone, Copy)]
struct Placed {
    spot: Spot,
    p: Vector3,
    rise: [f64; 2],
}

/// `laid` is the top of the paving that the exits lay over the ground, where there is any.
fn support(b: &Batch, land: &dyn Land, e: &Entry, spot: Spot, laid: &dyn Fn(f64, f64) -> Option<f64>) -> Option<Placed> {
    let [cx, cz] = world(e, spot.u, spot.v);
    let d = spot.kind.size();
    if land.on_track(cx, cz, d.x, d.z, -(e.yaw + spot.yaw)) {
        return None;
    }
    let flat = spot.kind.parking() || spot.kind.paving();
    // Seonbu's contrasting strips are inlays, with no second slab below.
    let inlay = spot.kind == Item::Ground(Ground::Arcs) && (e.station, e.exit) == ("선부", "4");
    let sample = |u: f64, v: f64, r: f64, laid: &dyn Fn(f64, f64) -> Option<f64>| {
        let [x, z] = world(e, u, v);
        if subway_entrances::at_entrance(x, z, 0.06)
            || land.tactile(x, z, r)
            || !land.rail_pier_clear(x, z, 0.05, false)
            || land.water(x, z)
            || land.roof_at(x, z).is_finite()
            || placing::chuncheon_ground(x, z)
            || placing::taken(x, z, 0.04)
        {
            return None;
        }
        let pavement = land.paving(x, z);
        if b.on_street(x, z, 0.04) && !pavement.is_finite() {
            return None;
        }
        let covered = court_ground(x, z, 0.) || apron(e, u, v);
        if flat && (covered != inlay || pavement.is_finite() || spot.height != 0.) {
            return None;
        }
        let floor = land.ground(x, z) + if covered { COURT } else { spot.height };
        if !floor.is_finite() {
            return None;
        }
        Some(pavement.max(land.covering(x, z)).max(floor).max(laid(x, z).unwrap_or(f64::NEG_INFINITY)))
    };
    // What lies across the edge of that paving stays on the ground, as if the paving ran over it.
    let grade = base(spot, |u, v, r| sample(u, v, r, laid)).or_else(|| base(spot, |u, v, r| sample(u, v, r, &|_, _| None)))?;
    Some(Placed {
        spot,
        p: v3(cx, grade.y, cz),
        rise: grade.rise,
    })
}

fn accepted(b: &Batch, land: &dyn Land, e: &Entry, walk: Option<[f64; 2]>) -> Vec<Placed> {
    let spots = rows(e);
    let mut kept: Vec<Placed> = Vec::new();
    if spots.is_empty() || (!e.node.starts_with('+') && subway_entrances::entrance_levels(land, e).is_none()) {
        return kept;
    }
    let laid = placing::exit_paving(b, land, e);
    for spot in spots {
        if !spot.clear(e, walk) || kept.iter().any(|p| spot.overlaps(p.spot)) {
            continue;
        }
        if let Some(found) = support(b, land, e, spot, &laid) {
            kept.push(found);
        }
    }
    kept
}

fn cluster(b: &Batch, land: &dyn Land, e: &Entry, walk: Option<[f64; 2]>) {
    let mut kept = accepted(b, land, e, walk);
    // A car park can be more than 70 m from its station door. Give a
    // separate visibility centre to each local group, never to each stripe.
    while let Some(anchor) = kept.first().map(|p| p.p) {
        let near = |r: &Placed| (r.p.x - anchor.x).hypot(r.p.z - anchor.z) <= 16.;
        add_detail(b, anchor, "Exit forecourt", |part, lod| {
            for &Placed { spot, p, rise } in kept.iter().filter(|r| near(r)) {
                spot.kind.on_grade(part, p, e.yaw + spot.yaw, spot.seed(e), lod, rise);
            }
        });
        kept.retain(|r| !near(r));
    }
}

/// Called once per settled entrance after placing::street_doors. Pass the
/// existing exit_court::walk(e) so its tactile route remains unobstructed.
/// A station house and Choji 4 can be above ground; they still have a door.
pub fn draw(b: &Batch, land: &dyn Land, e: &Entry, walk: Option<[f64; 2]>) {
    if WEB_LOOK {
        return;
    }
    #[cfg(test)]
    if super::BARE.get() {
        return;
    }
    cluster(b, land, e, walk);
    if let Some(other) = other_door(e) {
        cluster(b, land, &other, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::land::Surface;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::subway_entrances::entrances;

    fn exit(station: &str, number: &str) -> &'static Entry {
        entrances().find(|e| e.station == station && e.exit == number).unwrap()
    }

    fn spot(kind: impl Into<Item>) -> Spot {
        Spot {
            u: 0.,
            v: 0.,
            yaw: 0.,
            height: 0.,
            kind: kind.into(),
        }
    }

    #[test]
    fn ten_stations_use_distinct_entrance_frames() {
        if WEB_LOOK {
            return;
        }
        let mut counts = std::collections::BTreeMap::new();
        let mut all = Vec::<Spot>::new();
        let mut active = 0;
        let mut check = |e: &Entry| {
            let here = rows(e);
            if here.is_empty() {
                return;
            }
            active += 1;
            *counts.entry(e.station).or_insert(0usize) += here.len();
            for p in here {
                assert!(p.valid(), "{e:?} {p:?}");
                let [u, v] = world(e, p.u, p.v);
                let [a, b] = turn(-e.yaw, u - e.x, v - e.z);
                assert!((a - p.u).hypot(b - p.v) < 1e-8);
                let q = Spot {
                    u,
                    v,
                    yaw: p.yaw + e.yaw,
                    ..p
                };
                for other in &all {
                    assert!(!q.overlaps(*other), "{e:?} {q:?} {other:?}");
                }
                all.push(q);
            }
        };
        for e in entrances() {
            check(e);
            if let Some(door) = other_door(e) {
                check(&door)
            }
        }
        assert_eq!(active, 23);
        assert_eq!(all.len(), 87);
        assert_eq!(
            counts,
            std::collections::BTreeMap::from([
                ("시흥대야", 2),
                ("신천", 7),
                ("신현", 8),
                ("시흥시청", 5),
                ("달미", 9),
                ("선부", 16),
                ("초지", 13),
                ("곡산", 18),
                ("문산", 7),
                ("춘천", 2)
            ])
        );
        assert_eq!(exit("춘천", "").node, "+춘천");
        assert!(exit("초지", "4").above);
    }

    #[test]
    fn pavement_joins_but_cannot_cover_the_exit_turn() {
        let a = spot(Ground::Brick);
        assert!(a.overlaps(a));
        assert!(!a.overlaps(Spot { v: 3., ..a }));
        assert!(a.overlaps(Spot {
            v: 2.49,
            yaw: FRAC_PI_2,
            ..a
        }));
        let e = exit("신천", "1");
        let way = Some([-1., 17.]);
        let foot = -e.length / 2. - steps_reach(e, exit_form(e).steps);
        let obstruction = Spot {
            u: -9.,
            v: foot - 2.4,
            ..spot(Amenity::BollardSteel)
        };
        assert!(!obstruction.clear(e, way));
        assert!(
            Spot {
                v: foot - 3.1,
                ..obstruction
            }
            .clear(e, way)
        );
        assert!(!Spot { u: 0., ..obstruction }.clear(e, None));
        assert!(!Spot { u: f64::NAN, ..a }.valid());
        assert_eq!(turn(0., 1., 0.), [1., 0.]);
        let [x, z] = turn(FRAC_PI_2, 0., 1.);
        assert!((x - 1.).abs() + z.abs() < 1e-10);
    }

    #[test]
    fn grades_follow_the_rotated_model_and_reject_steps() {
        for kind in [
            Item::Ground(Ground::Brick),
            Mobility::ParkingBay.into(),
            Mobility::BikeArch.into(),
            Amenity::Lid.into(),
        ] {
            let part = Spot {
                yaw: FRAC_PI_2,
                ..spot(kind)
            };
            let g = base(part, |u, v, _| Some(42. + 0.17 * u + 0.08 * v)).unwrap();
            let extra = if kind == Item::Amenity(Amenity::Lid) { 0.0015 } else { 0. };
            assert!((g.y - 42. - extra).abs() < 1e-9 && (g.rise[0] + 0.08).hypot(g.rise[1] - 0.17) < 1e-9);
            assert!(base(part, |u, _, _| Some(if u > 0. { 0.1 } else { 0. })).is_none());
            assert!(base(part, |_, v, _| Some(0.25 * v)).is_none());
            assert!(base(part, |_, _, _| Some(f64::NAN)).is_none());
        }
        let bed = spot(Ground::Bed);
        let y = base(bed, |u, _, _| Some(u * 0.06)).unwrap().y;
        assert!((y - 0.08).abs() < 1e-9);
        assert!(base(bed, |u, _, _| Some(u * 0.061)).is_none());
        let guard = spot(Ground::TreeGuard);
        assert!(base(guard, |u, v, _| Some(0.078 * u + 0.172 * v)).is_some());
        assert!(base(guard, |u, v, _| Some(0.14 * u + 0.14 * v)).is_none());
    }

    #[derive(Default)]
    struct Floor {
        water: bool,
        track: bool,
        pier: bool,
        tactile: bool,
        roof: bool,
    }
    impl Surface for Floor {
        fn ground(&self, _: f64, _: f64) -> f64 {
            10.
        }
    }
    impl Land for Floor {
        fn water(&self, _: f64, _: f64) -> bool {
            self.water
        }
        fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
            self.track
        }
        fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
            !self.pier
        }
        fn tactile(&self, _: f64, _: f64, _: f64) -> bool {
            self.tactile
        }
        fn roof_at(&self, _: f64, _: f64) -> f64 {
            if self.roof { 13. } else { f64::NEG_INFINITY }
        }
    }

    #[test]
    fn one_blocked_corner_keeps_a_whole_fixture_out() {
        if WEB_LOOK {
            return;
        }
        let b = batch();
        let e = Entry {
            x: 120000.,
            z: 120000.,
            yaw: 0.,
            ..*exit("문산", "")
        };
        let p = Spot {
            u: -8.,
            v: -6.,
            height: 0.09,
            ..spot(Amenity::Fence)
        };
        let at = support(&b, &Floor::default(), &e, p, &|_, _| None).unwrap();
        assert!((at.p.y - 10.08).abs() < 1e-8);
        // On the walk of an exit it stands on that. Across its edge it stays where it was.
        let on = support(&b, &Floor::default(), &e, p, &|_, _| Some(10.2)).unwrap();
        assert!((on.p.y - 10.19).abs() < 1e-8);
        let brick = Spot { u: -14., v: -12., ..spot(Ground::Brick) };
        let [mid, _] = world(&e, brick.u, brick.v);
        let across = |x: f64, _: f64| (x > mid).then_some(10.065);
        let [bare, half, whole] = [&(|_: f64, _: f64| None) as &dyn Fn(f64, f64) -> Option<f64>, &across, &|_, _| Some(10.065)]
            .map(|laid| support(&b, &Floor::default(), &e, brick, laid).unwrap().p.y);
        assert!((half - bare).abs() < 1e-8 && (whole - bare - 0.065).abs() < 1e-8);
        for floor in [
            Floor {
                water: true,
                ..Floor::default()
            },
            Floor {
                track: true,
                ..Floor::default()
            },
            Floor {
                pier: true,
                ..Floor::default()
            },
            Floor {
                tactile: true,
                ..Floor::default()
            },
            Floor {
                roof: true,
                ..Floor::default()
            },
        ] {
            assert!(support(&b, &floor, &e, p, &|_, _| None).is_none());
        }
        assert!(base(p, |u, v, _| (u < p.u + 1.49 || v < p.v + 0.049).then_some(10.)).is_none());
    }

    #[test]
    fn the_car_park_has_its_own_two_distance_bands() {
        if WEB_LOOK {
            return;
        }
        let e = Entry {
            x: 120000.,
            z: 120000.,
            yaw: 0.,
            ..*exit("문산", "")
        };
        let b = batch();
        let floor = Floor::default();
        let placed = accepted(&b, &floor, &e, None);
        assert_eq!(placed.len(), 7);
        draw(&b, &floor, &e, None);
        let mut tris = [[0usize; 2]; 2];
        for d in b.finish().draws {
            let r = d.range.unwrap();
            let lod = if r.near == 0. { 0 } else { 1 };
            assert_eq!([r.near, r.far], [[0., 25.], [25., 80.]][lod]);
            let park = usize::from(r.center.x > e.x + 30.);
            let Shape::Standard(g) = &d.shape else {
                panic!("static model expected")
            };
            assert!(g.vertices.iter().all(|v| v.position.iter().chain(&v.normal).all(|q| q.is_finite())));
            tris[park][lod] += g.triangles() * d.instances.len().max(1);
        }
        assert_eq!(tris[1], [36, 36]);
        assert!(tris[0][0] > tris[0][1] && tris[0][1] > 0);
    }

    // Expected side and kerb from the Seohae connection plan. Only tests
    // retain this independent fixture. Production always takes walk(e).
    fn expected_walk(e: &Entry) -> Option<[f64; 2]> {
        let values: &[f64] = match e.station {
            "시흥대야" => &[0., 0., 9.],
            "신천" => &[-17., 4., 20., 12., 6., 11.],
            "시흥시청" => &[6., -6.],
            "선부" => &[14., 12., 12., 12., 12.],
            "달미" => &[-8.5],
            "초지" => &[0., 9., 14., -13., 7.],
            _ => return None,
        };
        let k = *values.get(e.exit.parse::<usize>().ok()?.checked_sub(1)?)?;
        (k != 0.).then_some([k.signum(), k.abs()])
    }

    #[test]
    fn placements_on_the_seohae_line() {
        placements_on("Ki");
    }
    #[test]
    fn placements_on_the_gyeongui_line() {
        placements_on("Kc");
    }
    #[test]
    fn placements_on_the_gyeongchun_line() {
        placements_on("Kf");
    }
    /// Loads one route, one direction after the other, without creating any
    /// scene meshes.
    fn placements_on(line: &str) {
        if WEB_LOOK {
            return;
        }
        use crate::course::Course;
        use crate::material::Surfaces;
        use crate::scene::clearance::Clearance;
        use crate::scene::seoul_land::{LandData, SeoulLand};
        use crate::seoul::network::{Database, departure};
        let selected: &[&str] = match line {
            "Ki" => &["시흥대야", "신천", "신현", "시흥시청", "달미", "선부", "초지"],
            "Kc" => &["곡산", "문산"],
            "Kf" => &["춘천"],
            _ => panic!("choose Ki, Kc or Kf"),
        };
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&db, line, start, dir, None, None);
            let course = Arc::new(Course::new(&plan.line, dir, &tracks));
            let land = SeoulLand::new(&course, &maps, &Arc::new(Clearance::new(&course)));
            land.attach_verges();
            let b = Batch::new(&course, &Surfaces::open(), "Approaches");
            for &station in selected {
                let mut total = 0;
                for first in entrances().filter(|e| e.station == station) {
                    let second = other_door(first);
                    for e in std::iter::once(first as &Entry).chain(second.as_ref()) {
                        let walk = expected_walk(e);
                        if walk.is_some() {
                            let [x, z] = world(e, 0., e.length / 2. + 4.);
                            assert!(court_ground(x, z, 0.), "missing walk at {} {}", e.station, e.exit);
                        }
                        let kept = accepted(&b, &*land, e, walk);
                        let requested = rows(e);
                        eprintln!("{line} {dir} {station} {} {}/{}", e.exit, kept.len(), requested.len());
                        for row in requested {
                            if !kept.iter().any(|item| item.spot.seed(e) == row.seed(e)) {
                                eprintln!("omitted {row:?}");
                            }
                        }
                        total += kept.len();
                    }
                }
                assert!(total > 0, "{line} {dir} no visible candidates at {station}");
            }
        }
    }
}
