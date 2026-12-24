//! Only the direction shown in each cab recording is represented.
use super::*;
use crate::course::Platform;
use crate::material::Surfaces;
use crate::scene::stop_guide::indicator_distance;

#[derive(Clone, Copy, Debug)]
enum Style {
    Twin,
    Cabinet,
    Blue,
    Status,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bank {
    base: u32,
    style: Style,
}

impl Bank {
    fn select(line: &str, dir: f64, stop: &str) -> Option<Self> {
        // https://www.youtube.com/watch?v=gPu-4oOsXZc&t=1485s
        // Outer loop, in order of the station codes below. Two visible
        // windows under a status display are required. No opposite-side
        // inference, nor extrapolation to stations hidden by backlighting.
        let style = match (line,stop) {
            // Guro Digital Complex and Dangsan. Dark silhouette only.
            ("K2","232"|"237") if dir<0. => Style::Twin, // 1965, 1485 s
            ("K2","219") if dir<0. => Style::Status, // 3240–3246 s
            ("K2",
             "201"|"204"|"205"|"206"|"207"|"209" // 846,657,588,510,435,267 s
            |"216"|"217"|"218"|"224"|"225" // 3486,3399,3315,2790,2658 s
            |"227"|"228"|"229"|"230"|"235" // 2421,2337,2256,2172,1653 s
            |"239"|"240"|"242"|"243") if dir<0. => Style::Cabinet, // 1275,1161,1011,933 s
            // https://www.youtube.com/watch?v=kpXvZb3JV1s&t=489s
            // Mia to Hansung University, 93, 222, 354, 489 and 600 s.
            ("K4","415"|"416"|"417"|"418"|"419") if dir>0. => Style::Blue,
            _ => return None,
        };
        Some(Self {
            base: stop.parse::<u32>().ok()? * 4,
            style,
        })
    }

    /// Keep the stop indicator itself live. Mount the camera pair against
    /// its post, slightly further onto the platform than the front rim.
    pub(crate) fn fit(b: &Batch, st: &Platform, indicator: Option<Mat>) -> Option<Self> {
        let c = &b.course;
        let bank = Self::select(&c.line.code, c.dir, &st.stop.code)?;
        if st.absent || !b.uses(indicator?) {
            return None;
        }
        let d = indicator_distance(c, st);
        let p = b.coord(d, st.side * (st.edge + 0.230), c.line.train.floor - 0.026);
        let yaw = b.frame(d).yaw - st.side * b.layout_sign(d) * 0.71;
        add_detail(b, v3(p.x, p.y + 1.2, p.z), "Platform monitors", |b, lod| {
            bank.draw(b, p, yaw, lod);
        });
        Some(bank)
    }

    pub(crate) fn update(self, kit: &Surfaces, old: f64, open: f64) {
        update_cctv(kit, self.base, Split::Quad, old, open);
        update_cctv(
            kit,
            self.base + 1,
            match self.style {
                Style::Blue => Split::Spare,
                Style::Status => Split::Single,
                _ => Split::Quad,
            },
            old,
            open,
        );
        if matches!(self.style, Style::Status) {
            update_cctv(kit, self.base + 2, Split::Cars, old, open);
        }
    }

    fn draw(self, b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
        let f = Frame::new(b, p, yaw);
        match self.style {
            Style::Cabinet | Style::Blue => {
                cabinet(b, &f, self.base, lod, matches!(self.style, Style::Blue));
            }
            Style::Status => {
                status(b, &f, self.base, lod);
            }
            Style::Twin => {
                // Two dark hoods in a vertical stack. Feed count and bracket
                // dimensions estimated, only the two physical screens are visible.
                for (i, h) in [1.398, 1.029].into_iter().enumerate() {
                    cctv(b, f.at(0., h, 0.), yaw, self.base + i as u32, lod, Split::Quad, 0.);
                }
            }
        }
    }
}

// Sungshin Women's University, frame at 489 s. The cabinet is about 54 by
// 186 pixels. Match the existing 582 mm wide guide to estimate both screen
// heights, the access panel and the footprint. Not a surveyed equipment size.
// Local origin is on the platform under the guide centre, +Z faces the cab.
pub(super) fn cabinet(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod, blue: bool) -> Vector3 {
    let enamel = if blue { 0xd7d3bd } else { 0xb3b6b4 };
    f.block(0., 1.049, -0.119, 0.590, 2.052, 0.320, enamel);
    f.block(0., 0.017, -0.12, 0.57, 0.034, 0.299, 0x545451);
    for (i, y) in [1.403, 1.014].into_iter().enumerate() {
        let split = if blue && i == 1 { Split::Spare } else { Split::Quad };
        let screen = super::monitor::feed(b, seed + i as u32, split, 0.);
        f.block(0., y, 0.043, 0.485, 0.304, 0.012, 0x393b37);
        f.panel(screen, 0., y, 0.050, 0.456, 0.265, 0xffffff);
    }
    f.face(0., 0.465, 0.043, 0.552, 0.710, 0x565750);
    f.face(0., 0.465, 0.044, 0.545, 0.702, enamel);
    if lod == Lod::Near {
        // Quarter-turn latch, hinge leaves, louvred skirt and rain lip.
        f.block(-0.164, 0.326, 0.049, 0.039, 0.097, 0.011, 0x55554e);
        f.block(-0.164, 0.344, 0.056, 0.015, 0.050, 0.006, 0x999b95);
        for y in [0.207, 0.713] {
            f.block(0.273, y, 0.044, 0.017, 0.057, 0.013, 0xa5a99f);
        }
        for j in -7..=7 {
            f.face(j as f64 * 0.025, 0.071, 0.043, 0.009, 0.042, 0x69685d);
        }
        f.block(0., 2.078, -0.114, 0.60, 0.012, 0.337, 0xb7b5a8);
        for y in [1.403, 1.014] {
            for side in [-1., 1.] {
                f.face(side * 0.235, y, 0.051, 0.007, 0.007, 0xa1a09b);
            }
        }
    }
    v3(0.60, 2.085, 0.344)
}

// Samseong, 3240 s. Three stacked bezels and an outboard green lamp.
// Width, pitch and terminal box dimensions are estimates from the image.
pub(super) fn status(b: &Batch, f: &Frame<'_>, seed: u32, lod: Lod) -> Vector3 {
    f.block(0., 0.94, -0.055, 0.504, 1.229, 0.164, 0x62696a);
    f.block(-0.258, 1.062, -0.031, 0.048, 0.171, 0.09, 0x33393b);
    f.panel(Mat::LIGHT, -0.258, 1.062, 0.015, 0.031, 0.122, 0x68edb1);
    for (i, split) in [Split::Quad, Split::Single, Split::Cars].into_iter().enumerate() {
        let y = [0.94, 0.543, 1.337][i];
        let screen = super::monitor::feed(b, seed + i as u32, split, 0.);
        f.block(0., y, 0.033, 0.486, 0.382, 0.021, 0x21262a);
        f.panel(screen, 0., y, 0.045, 0.432, 0.32, 0xffffff);
        if lod == Lod::Near {
            f.face(0., y - 0.177, 0.045, 0.05, 0.004, 0x858e90);
            for side in [-1., 1.] {
                f.face(side * 0.231, y + 0.177, 0.045, 0.008, 0.008, 0xaaaaaa);
                f.face(side * 0.231, y - 0.177, 0.045, 0.008, 0.008, 0xaaaaaa);
            }
        }
    }
    if lod == Lod::Near {
        f.block(0., 0.957, -0.152, 0.074, 1.125, 0.048, 0x525755);
        f.block(0.094, 0.219, -0.093, 0.113, 0.184, 0.095, 0x9a9b92);
        for side in [-1., 1.] {
            b.rod(
                Mat::BASE,
                f.at(0.06 * side, 0.33, -0.072),
                f.at(0.021 * side, 0.042, -0.14),
                0.006,
                0x272929,
                0.,
            );
        }
    }
    v3(0.54, 1.56, 0.226)
}

#[test]
fn monitored_platforms_are_direction_specific() {
    use crate::course::Course;
    use crate::seoul::network::{Database, departure};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    for (line, dir, want) in [("K2", -1., 23), ("K4", 1., 5)] {
        let (plan, tracks) = departure(&db, line, 0, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        let mut seen = std::collections::BTreeSet::new();
        for st in &c.stations {
            let Some(bank) = Bank::select(line, dir, &st.stop.code) else {
                continue;
            };
            seen.insert(st.stop.code.as_str());
            assert!(Bank::select(line, -dir, &st.stop.code).is_none());
            let b = Batch::new(&c, &kit, "platform");
            assert!(Bank::fit(&b, st, None).is_none());
            crate::scene::stop_guide::fit_stop_guide(&b, st, Mat::PAINT, Some((Mat::LIGHT, crate::scene::geometry::WHITE)));
            let mounted = Bank::fit(&b, st, Some(Mat::LIGHT)).unwrap();
            let model = b.finish();
            assert_eq!(mounted.base, bank.base);
            // Each model must stay outside the swept vehicle, even on the
            // rail-facing lower corner of a canted box. Probe all vertices.
            let d = indicator_distance(&c, st);
            let axis = c.frame(d);
            let side = st.side * c.layout_sign(d);
            let extent = c.length_of_car * 0.5;
            let mut body = c.line.train.width * 0.5;
            for step in -20..=20 {
                let z = step as f64 * extent / 20.;
                body = body.max(c.body_edge(c.shift(d, z), z, st.side, None));
            }
            let mut nearest = f64::INFINITY;
            for draw in model.draws.iter().filter(|d| d.range.is_some()) {
                let crate::model::Shape::Standard(g) = &draw.shape else {
                    unreachable!()
                };
                for instance in &draw.instances {
                    let m = instance.matrix();
                    for v in &g.vertices {
                        let q = *v.p().apply_matrix4(m);
                        let lateral = (-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * side;
                        nearest = nearest.min(lateral);
                    }
                }
            }
            println!(
                "monitor {} direction {} side {} train clearance {:.3} m",
                st.stop.code,
                dir,
                side,
                nearest - body
            );
            assert!(nearest > body, "{} train clearance", st.stop.code);
            assert_eq!(model.signs.len(), if matches!(mounted.style, Style::Status) { 6 } else { 4 });
            assert!(
                model
                    .draws
                    .iter()
                    .any(|d| d.range.is_some_and(|r| r.near == 25. && r.far == 80.))
            );
            assert!(
                model
                    .draws
                    .iter()
                    .any(|d| d.range.is_some_and(|r| r.near == 0. && r.far == 25.))
            );
            mounted.update(&kit, 0., 1.);
            for k in model.signs {
                kit.drop_sign(k);
            }
        }
        assert_eq!(seen.len(), want);
    }
}
