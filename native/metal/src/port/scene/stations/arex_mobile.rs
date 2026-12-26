//! Temporary platform equipment. A02 (#19371) and A08 (#7976, #412) show
//! particular days and doors. No station gets a barrier or a fan by default.
//! All lengths are metres. Model limits below are estimates, not survey data.
use crate::material::WEB_LOOK;
use crate::model::{Model, Range};
use crate::scene::geometry::Batch;

mod fan;
mod queue;

/// Floor centre of the first post or the fan base in Batch coordinates.
/// (along, across) is the unit direction towards the next post or the airflow.
#[derive(Clone, Copy)]
pub struct Anchor {
    pub d: f64,
    pub x: f64,
    pub floor: f64,
    pub along: f64,
    pub across: f64,
}

impl Anchor {
    fn at(self, forward: f64, right: f64) -> [f64; 2] {
        [self.d + self.along * forward - self.across * right, self.x + self.across * forward + self.along * right]
    }
}

/// One surveyed clear rectangle for a temporary event. The caller must first
/// subtract boarding, guidance and through routes, door swings and exit access.
/// Pass None when the location or its use at this time is uncertain.
#[derive(Clone, Copy)]
pub struct Bay {
    pub d: [f64; 2],
    pub x: [f64; 2],
    pub floor: f64,
    pub height: f64,
}

#[derive(Clone, Copy)]
pub enum Link {
    /// Sag is measured down from the attachments. Bit i marks span i,
    /// starting with bit zero between the first and second posts.
    Rope {
        first_sag: f64,
        sag: f64,
        notices: u16,
    },
    Belt {
        color: u32,
    },
    /// A pair of equal belt spans sharing the corner post. A right turn
    /// goes towards (-across, along) in the platform coordinate frame.
    Elbow {
        color: u32,
        right: bool,
    },
}

#[derive(Clone, Copy)]
pub struct Queue {
    pub count: usize,
    pub pitch: f64,
    pub height: f64,
    pub link: Link,
}

impl Queue {
    fn offset(self, i: usize, site: Anchor) -> [f64; 2] {
        if let (Link::Elbow { right, .. }, 2) = (self.link, i) {
            site.at(self.pitch, if right { self.pitch } else { -self.pitch })
        } else {
            site.at(i as f64 * self.pitch, 0.)
        }
    }
}

#[derive(Clone, Copy)]
pub struct Fan {
    /// Outside diameter of the mesh guard and axle height above the floor.
    pub diameter: f64,
    pub hub: f64,
}

#[derive(Clone, Copy)]
pub enum Item {
    Queue(Queue),
    Fan(Fan),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Detail {
    Near,
    Mid,
    Far,
}

// The two outer limits follow props::Lod. Only the closest view needs
// the full wire cage and the fine lettering or pictograms.
const BANDS: [(Detail, f64, f64); 3] = [(Detail::Near, 0., 12.), (Detail::Mid, 12., 25.), (Detail::Far, 25., 80.)];

impl Item {
    fn space(self, site: Anchor) -> Option<Space> {
        let mut d = [site.d; 2];
        let mut x = [site.x; 2];
        let (radius, top) = match self {
            Self::Queue(q @ Queue { count, pitch, height, link }) => {
                if !(2..=16).contains(&count) || !(0.75..=2.8).contains(&pitch) || !(0.8..=1.1).contains(&height) {
                    return None;
                }
                match link {
                    Link::Rope { first_sag, sag, notices } => {
                        let valid = |v| (0.045..=0.32).contains(&v) && v <= 0.35 * pitch;
                        if !valid(first_sag) || !valid(sag) || notices >> (count - 1) != 0 {
                            return None;
                        }
                    }
                    Link::Elbow { .. } if count != 3 => return None,
                    Link::Belt { color } | Link::Elbow { color, .. } if color > 0xffffff => return None,
                    _ => {}
                }
                for i in 1..count {
                    let [a, b] = q.offset(i, site);
                    d = [d[0].min(a), d[1].max(a)];
                    x = [x[0].min(b), x[1].max(b)];
                }
                (0.18, height)
            }
            Self::Fan(Fan { diameter, hub }) => {
                if !(0.5..=1.).contains(&diameter) || !(0.7..=1.45).contains(&hub) || hub - diameter * 0.5 < 0.2 - 1e-9 {
                    return None;
                }
                // Enclose the guard, motor and feet in any orientation.
                (0.62 * diameter, hub + diameter * 0.5)
            }
        };
        // Reserve the complete rectangle, including the inside of a bend,
        // plus ten centimetres of tolerance on the exposed sides.
        Some(Space {
            d: (d[0] + d[1]) * 0.5,
            x: (x[0] + x[1]) * 0.5,
            half: (d[1] - d[0]) * 0.5 + radius + 0.1,
            width: (x[1] - x[0]) * 0.5 + radius + 0.1,
            high: top + 0.1,
        })
    }
}

struct Space {
    d: f64,
    x: f64,
    half: f64,
    width: f64,
    high: f64,
}

impl Bay {
    fn fit(self, anchor: Anchor, item: Item) -> Option<Space> {
        let Anchor { d, x, floor, along, across } = anchor;
        let [a, z] = self.d;
        let [left, right] = self.x;
        if ![d, x, floor, along, across, a, z, left, right, self.floor, self.height].into_iter().all(f64::is_finite)
            || (along.hypot(across) - 1.).abs() > 1e-6
            || (floor - self.floor).abs() > 1e-6
        {
            return None;
        }
        let area = item.space(anchor)?;
        let Space { d, x, half, width, high } = area;
        (a <= d - half && d + half <= z && left <= x - width && x + width <= right && high <= self.height).then_some(area)
    }
}

/// Use once per item on the ordinary track frame, after the permanent
/// platform fixtures. A rejected placement leaves the batch untouched.
pub fn place(b: &Batch, site: Option<Bay>, anchor: Anchor, item: Item) -> bool {
    if WEB_LOOK {
        return false;
    }
    #[cfg(test)]
    if crate::scene::props::BARE.get() {
        return false;
    }
    let Some(Space { d, x, half, width, high }) = site.and_then(|bay| bay.fit(anchor, item)) else {
        return false;
    };
    // Keep the thin floor finish out of the obstruction check. Routes
    // marked only in paint or tactile paving have to be outside the bay.
    let floor = anchor.floor;
    if !b.clear(d, x - width, 1., half, [0., 2. * width], [floor + 0.025, floor + high]) {
        return false;
    }
    let center = b.coord(d, x, floor + high * 0.5);
    let mut equipment = Model::default();
    for (detail, near, far) in BANDS {
        let part = Batch::new(&b.course, &b.kit, "Temporary platform equipment");
        part.at_height_of(b);
        let built = match item {
            Item::Queue(q) => queue::draw(&part, anchor, q, detail),
            Item::Fan(f) => fan::draw(&part, anchor, f, detail),
        };
        if !built {
            return false;
        }
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        equipment.append(0, model);
    }
    b.append(equipment);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Mat;
    use crate::scene::storefronts::testing::batch;

    // Straight, artificial test patch. These are not platform coordinates.
    const BAY: Bay = Bay { d: [95., 105.], x: [2., 8.], floor: 1.1, height: 2. };
    const POST: Anchor = Anchor { d: 100., x: 3., floor: 1.1, along: 0., across: 1. };
    const LINE: Queue = Queue { count: 4, pitch: 1.1, height: 0.9, link: Link::Rope { first_sag: 0.25, sag: 0.09, notices: 0b110 } };
    const FAN: Fan = Fan { diameter: 0.86, hub: 0.98 };

    #[test]
    fn a_fixture_inside_the_bend_rules_out_the_whole_group() {
        for right in [true, false] {
            let b = batch();
            let link = Link::Elbow { color: 0x1761ab, right };
            let q = Queue { count: 3, link, ..LINE };
            let sign = if right { -1. } else { 1. };
            b.box_(Mat::STEEL, POST.d + sign * 0.75, POST.x + 0.35, POST.floor + 0.6, 0.1, 1.2, 0.1, 0x707070);
            assert!(!place(&b, Some(BAY), POST, Item::Queue(q)));
            assert!(b.finish().draws.iter().all(|draw| draw.range.is_none()));
        }
    }

    #[test]
    fn every_post_and_link_stays_inside_the_reserved_patch() {
        let item = Item::Queue(LINE);
        assert_eq!(POST.at(1., 0.5), [99.5, 4.]);
        let plan = BAY.fit(POST, item).unwrap();
        let last = POST.at(3. * LINE.pitch, 0.);
        let reversed = Anchor { x: last[1], across: -1., ..POST };
        let other = BAY.fit(reversed, item).unwrap();
        assert!((plan.x - other.x).abs() < 1e-8 && (plan.width - 1.93).abs() < 1e-8);
        assert!((plan.half - 0.28).abs() < 1e-8);
        let short = Bay { x: [2., last[1] + 0.1], ..BAY };
        assert!(short.fit(POST, item).is_none());
        assert!(short.fit(reversed, item).is_none());
        let oblique = Anchor { along: -0.6, across: 0.8, ..POST };
        assert!(BAY.fit(oblique, item).is_some());
        assert!(Bay { d: [98., 105.], ..BAY }.fit(oblique, item).is_none());
    }

    #[test]
    fn reject_invalid_equipment_before_building_geometry() {
        let valid = |q| BAY.fit(POST, Item::Queue(q)).is_some();
        for count in [0, 1, 17, usize::MAX] {
            assert!(!valid(Queue { count, ..LINE }));
        }
        assert!(!valid(Queue { count: 2, ..LINE })); // notices beyond the last link
        assert!(!valid(Queue { pitch: f64::NAN, ..LINE }));
        assert!(!valid(Queue { link: Link::Belt { color: 0x1000000 }, ..LINE }));
        assert!(!valid(Queue { pitch: 0.75, link: Link::Rope { first_sag: 0.3, sag: 0.1, notices: 0 }, ..LINE }));
        assert!(valid(Queue { count: 2, link: Link::Belt { color: 0x1761ab }, ..LINE }));
        let fan = Item::Fan(FAN);
        assert!(BAY.fit(POST, fan).is_some());
        assert!(BAY.fit(Anchor { along: 1., ..POST }, fan).is_none());
        assert!(BAY.fit(Anchor { x: f64::INFINITY, ..POST }, fan).is_none());
        assert!(BAY.fit(Anchor { floor: 0., ..POST }, fan).is_none());
        assert!(BAY.fit(POST, Item::Fan(Fan { diameter: 1.2, ..FAN })).is_none());
        assert!(Bay { height: 1.4, ..BAY }.fit(POST, fan).is_none());
    }

    #[test]
    fn no_event_or_an_obstruction_between_posts_means_no_equipment() {
        let b = batch();
        let item = Item::Queue(LINE);
        assert!(!place(&b, None, POST, item));
        assert!(b.finish().draws.is_empty());
        let b = batch();
        b.box_(Mat::STEEL, POST.d, POST.x + 1.5 * LINE.pitch, POST.floor + 0.6, 0.1, 1.2, 0.1, 0x707070);
        assert!(!place(&b, Some(BAY), POST, item));
        assert!(b.finish().draws.iter().all(|draw| draw.range.is_none()));
    }

    #[test]
    fn every_part_changes_distance_band_together() {
        if WEB_LOOK {
            return;
        }
        let belt = Queue { count: 2, link: Link::Belt { color: 0x1761ab }, ..LINE };
        let corner = Queue { count: 3, link: Link::Elbow { color: 0x1761ab, right: true }, ..LINE };
        for item in [Item::Queue(LINE), Item::Queue(belt), Item::Queue(corner), Item::Fan(FAN)] {
            let b = batch();
            assert!(place(&b, Some(BAY), POST, item));
            assert!(!place(&b, Some(BAY), POST, item));
            let model = b.finish();
            let centre = model.draws[0].range.unwrap().center;
            let mut seen = [false; 3];
            for draw in model.draws {
                let range = draw.range.unwrap();
                assert_eq!(range.center, centre);
                let i = [(0., 12.), (12., 25.), (25., 80.)].iter().position(|pair| *pair == (range.near, range.far)).unwrap();
                seen[i] = true;
            }
            assert!(seen.into_iter().all(|found| found));
        }
    }
}
