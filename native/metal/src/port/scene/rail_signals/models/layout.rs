//! Where the lamps of each head are and how far its body reaches. The meshes, the
//! lenses and the room that a site needs all read this one description.
//! Metres from the middle of the lowest lamp, +X to the right of the driver.
use super::super::{Bulb, Kind, Mount, Site};

/// Half the width of the pill behind the lamps of a running signal, 0.46 m across.
/// Est. No open specification gives the size of a head. 철도건설공사 전문시방서
/// (신호편, 2017.7), EG010107, puts the uppermost lamp of a route indicator 0.60 m
/// below the lowest of its signal; a photograph of Sangbong is scaled by that. The
/// other sizes follow by the proportions in photographs of Sangbong, a block signal
/// and an indoor exhibit.
pub const PILL: f64 = 0.23;
/// From the lowest lamp of a signal down to the uppermost lamp of a route indicator
/// in rows, or to the upper edge of one with letters. EG010107 as above.
pub const DROP: f64 = 0.60;
const GLASS: f64 = 0.06;
const PITCH: f64 = 0.18;
/// Glass and distance from the middle on the round backs.
const WHITE: f64 = 0.0415;
const ARM: f64 = 0.19;
pub const ROUND: f64 = 0.30;
/// Half the square with the lit figure of a letter indicator, and half its case: as
/// wide as the plate of the signal in photographs of Daegok, Bubal and Geumjeong, and
/// all face but for a thin rim.
pub const LETTER: f64 = 0.20;
pub const CASE: f64 = 0.23;
/// Half the width and the height of the box with two arrows, half the height of an arrow
/// and between the two. Est. from photographs of Sangbong, by the plate of the signal.
pub const PANEL: [f64; 2] = [0.20, 0.36];
pub const ARROW: f64 = 0.058;
const ARROWS: f64 = 0.135;
/// Radius of the round cases of a shunting signal. The sizes of its parts are est. from
/// photographs of Incheon, Sangbong, Daegok and Jukjeon, which differ by a fifth.
pub const DRUM: f64 = 0.095;
/// Between the two lamps that share a case.
pub const PAIR: f64 = 0.20;
/// Between lamps in cases of their own, and how far to the left the white one is.
const APART: f64 = 0.26;
const ASIDE: f64 = 0.05;
/// Width and height of the route indicator for moves in the yard, the box under a shunting
/// signal, and its middle.
pub const BOX: [f64; 2] = [0.30, 0.20];
pub const UNDER: f64 = -0.26;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub bulb: Bulb,
    pub at: [f64; 2],
    /// Of the glass.
    pub radius: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body {
    /// Everything within `radius` of the line from `a` to `b`.
    Pill { a: [f64; 2], b: [f64; 2], radius: f64 },
    /// A wide plate with a case for the lamps in the middle.
    Plate { span: f64 },
    /// The case alone, for heads close to the ground.
    Narrow { span: f64 },
    Round { middle: f64 },
    Letter,
    /// A box with a deep hood for two arrows, its middle over the lower one.
    Arrows { middle: f64 },
    /// Round cases on a stem over a wide box, the uppermost lamp at `top`. With `route`
    /// the upper two of three lamps share a case, otherwise each of two has its own.
    Shunt { top: f64, route: bool, boxed: bool },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub body: Body,
    /// From the top down, and from the left.
    pub lamps: Vec<Lamp>,
}
impl Body {
    /// Half the width, the lower and the upper edge.
    pub fn edges(self) -> [f64; 3] {
        match self {
            Body::Pill { a, b, radius } => [
                a[0].abs().max(b[0].abs()) + radius,
                a[1].min(b[1]) - radius,
                a[1].max(b[1]) + radius,
            ],
            Body::Plate { span } => [PILL, -PILL, span + PILL],
            Body::Narrow { span } => [0.09, -0.105, span + 0.105],
            Body::Round { middle } => [ROUND, middle - ROUND, middle + ROUND],
            Body::Letter => [CASE, -CASE, CASE],
            Body::Arrows { middle } => [PANEL[0], middle - PANEL[1] / 2., middle + PANEL[1] / 2.],
            Body::Shunt { top, boxed: true, .. } => [(BOX[0] / 2.).max(ASIDE + DRUM), UNDER - BOX[1] / 2., top + DRUM],
            Body::Shunt { top, .. } => [ASIDE + DRUM, -DRUM, top + DRUM],
        }
    }
}
/// Lamps of a running signal from the top. Of four, photographs show yellow on top
/// (Gunpo), red second (Cheonan, Bubal, Yongsan) and green third (Daegok); the other
/// yellow is what remains. Of three, yellow with green below at Hoegi and Bosan, red
/// between them at Incheon.
fn colours(lamps: u8) -> &'static [Bulb] {
    match lamps {
        0..=2 => &[Bulb::Red, Bulb::Green],
        3 => &[Bulb::Yellow, Bulb::Red, Bulb::Green],
        _ => &[Bulb::Yellow, Bulb::Red, Bulb::Green, Bulb::Second],
    }
}
pub fn layout(kind: Kind, mount: Mount) -> Layout {
    let column = |bulbs: &[Bulb], pitch: f64, radius: f64| -> Vec<Lamp> {
        let n = bulbs.len();
        bulbs.iter().enumerate().map(|(i, &bulb)| Lamp { bulb, at: [0., (n - 1 - i) as f64 * pitch], radius }).collect()
    };
    let white = |bulb: Bulb, x: f64, y: f64| Lamp { bulb, at: [x, ARM + y], radius: WHITE };
    match kind {
        Kind::Main { lamps } => {
            let lamps = column(colours(lamps), PITCH, GLASS);
            let span = lamps[0].at[1];
            // Beside the track the wide plate has no room.
            let body = if mount == Mount::Ground { Body::Narrow { span } } else { Body::Plate { span } };
            Layout { body, lamps }
        }
        Kind::Repeater => {
            let o = ARM * std::f64::consts::FRAC_1_SQRT_2;
            Layout {
                body: Body::Round { middle: ARM },
                lamps: vec![
                    white(Bulb::Upright, 0., ARM),
                    white(Bulb::Slant, o, o),
                    white(Bulb::Level, -ARM, 0.),
                    white(Bulb::Centre, 0., 0.),
                    white(Bulb::Level, ARM, 0.),
                    white(Bulb::Slant, -o, -o),
                    white(Bulb::Upright, 0., -ARM),
                ],
            }
        }
        // A cross of five. The upright row is lit for straight on; to a side the row goes up
        // to the middle and turns there by 90 degrees (KRS SG 0023-25, table 2, and a
        // photograph of one lit to the right). So the two lamps that every way shares have a
        // bulb of their own.
        Kind::RouteRows => Layout {
            body: Body::Round { middle: ARM },
            lamps: vec![
                white(Bulb::Row(1), 0., ARM),
                white(Bulb::Row(0), -ARM, 0.),
                white(Bulb::Centre, 0., 0.),
                white(Bulb::Row(2), ARM, 0.),
                white(Bulb::Centre, 0., -ARM),
            ],
        },
        Kind::RouteText => {
            Layout { body: Body::Letter, lamps: vec![Lamp { bulb: Bulb::Letter, at: [0., 0.], radius: LETTER }] }
        }
        // Est.: the arrow of a way is lit alone. No photograph shows either lit.
        Kind::RouteArrows => {
            let arrow = |way, y| Lamp { bulb: Bulb::Row(way), at: [0., y], radius: ARROW };
            Layout { body: Body::Arrows { middle: ARROWS / 2. }, lamps: vec![arrow(2, ARROWS), arrow(0, 0.)] }
        }
        // Three lamps as at Sangbong, two as at Incheon and Cheongnyangni. Red is on top
        // there, blue under it and the white one apart (철도신호지침, 2004, article 40). Est.:
        // that only the first has a white one.
        // The one beside the post at Geumjeong has three and no box, as at Jukjeon.
        Kind::Shunt { route, low } => {
            let lamp = |bulb, at| Lamp { bulb, at, radius: 0.065 };
            let lamps = if route {
                vec![
                    lamp(Bulb::ShuntStop, [0., APART + PAIR]),
                    lamp(Bulb::ShuntGo, [0., APART]),
                    lamp(Bulb::ShuntRoute, [-ASIDE, 0.]),
                ]
            } else {
                vec![lamp(Bulb::ShuntStop, [0., APART]), lamp(Bulb::ShuntGo, [0., 0.])]
            };
            Layout { body: Body::Shunt { top: lamps[0].at[1], route, boxed: !(route && low) }, lamps }
        }
        // Two lamps at 45 degrees are seen on an indoor exhibit. The sizes are est.: the
        // glass of the other white lamps, and what fits between a signal and its indicator.
        Kind::Calling => {
            let o = 0.15 * std::f64::consts::FRAC_1_SQRT_2;
            let ends = [[o / 2., o], [-o / 2., 0.]];
            Layout {
                body: Body::Pill { a: ends[1], b: ends[0], radius: 0.065 },
                lamps: ends.map(|at| Lamp { bulb: Bulb::Calling, at, radius: WHITE }).to_vec(),
            }
        }
    }
}
/// Half the width of a head with its post and ladder, without a plate. Enough to
/// find a place before there is a site.
pub fn width(kind: Kind, mount: Mount) -> f64 {
    let post = super::mount::post(kind, mount).map_or(0., |p| if p.tall { 0.22 } else { 0.16 });
    layout(kind, mount).body.edges()[0].max(post)
}
/// The same with the plate.
pub fn half(site: &Site) -> f64 {
    let plate = site.plate.as_ref().map_or(0., |p| super::plate::reach(site, p));
    width(site.kind, site.mount).max(plate)
}
/// The highest point over the lowest lamp, without what carries it.
pub fn above(kind: Kind, mount: Mount) -> f64 {
    layout(kind, mount).body.edges()[2]
}
