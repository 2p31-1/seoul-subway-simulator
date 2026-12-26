use super::super::{Aspect, Bulb, Display, Kind, Lens, Mount, Plate, Site, Watch, state};
use super::{NEAR, Stages, Stand, draw, half, head, layout, summit};
use crate::js;
use crate::material::Mat;
use crate::model::{Model, Shape};
use crate::scene::storefronts::testing::batch;

type P = [f64; 3];
const D: f64 = 500.;
const MOUNTS: [Mount; 4] = [Mount::Post, Mount::Shared, Mount::Hung, Mount::Ground];

fn kinds() -> Vec<Kind> {
    let mut out = vec![Kind::Main { lamps: 3 }, Kind::Main { lamps: 4 }];
    out.extend([Kind::Repeater, Kind::RouteRows, Kind::RouteText, Kind::RouteArrows, Kind::Calling]);
    for low in [false, true] {
        out.extend([false, true].map(|route| Kind::Shunt { low, route }));
    }
    out
}
fn site(kind: Kind, mount: Mount, dir: f64, text: &str) -> Site {
    // A star marks white on black.
    let plate = (!text.is_empty()).then(|| Plate { text: text.trim_start_matches('*').into(), dark: text.starts_with('*') });
    let low = if mount == Mount::Ground { 0.725 } else { 4.2 };
    Site { d: D, x: -2.6 * dir, dir, kind, mount, base: -0.27, low, top: 7., ladder: -1., plate, control: Watch::Rest }
}
/// Everything that is worth a look: each head in each mount, both ways.
fn sites() -> Vec<Site> {
    let mut out = vec![];
    for kind in kinds() {
        for mount in MOUNTS {
            for dir in [1., -1.] {
                out.extend(["", "3", "2장내", "*1", "*경부"].map(|text| site(kind, mount, dir, text)));
            }
        }
    }
    out
}
struct Drawn {
    /// Triangles seen from the post, +X right and +Z towards the driver: those of
    /// the full shape and those of the plain one.
    faces: [Vec<[P; 3]>; 2],
    lenses: Vec<Lens>,
    /// The middles of the lenses and their directions in the same axes.
    seen: Vec<[P; 2]>,
}
fn faces(model: &Model) -> [Vec<[P; 3]>; 2] {
    let mut both = [vec![], vec![]];
    for draw in &model.draws {
        let range = draw.range.expect("every part has its distances");
        assert_eq!(range.hysteresis, 0.);
        let plain = range.near > 0.;
        assert!(if plain { range.near > NEAR && range.far > 5000. } else { (NEAR..40.).contains(&range.far) });
        let out = &mut both[plain as usize];
        let Shape::Standard(g) = &draw.shape else { panic!("a coach") };
        for i in &draw.instances {
            let m = i.matrix();
            let at = |k: usize| {
                let mut p = g.vertices[k].p();
                p.apply_matrix4(m);
                [p.x, p.y, p.z]
            };
            if g.indices.is_empty() {
                out.extend((0..g.vertices.len() / 3).map(|t| [0, 1, 2].map(|k| at(t * 3 + k))));
            } else {
                out.extend(g.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| at(t[k] as usize))));
            }
        }
    }
    both
}
fn drawn(site: &Site) -> Drawn {
    let b = batch();
    let mut lenses = vec![];
    draw(&b, site, &mut |l| lenses.push(l));
    let s = Stand::new(&b, site);
    let (o, (sin, cos)) = (s.at([0.; 3]), js::sin_cos(s.yaw));
    let local = |[x, y, z]: P| [cos * (x - o.x) - sin * (z - o.z), y - o.y, sin * (x - o.x) + cos * (z - o.z)];
    let seen = lenses
        .iter()
        .map(|l| {
            let p = b.coord(l.d, l.x, l.y);
            let (s, c) = js::sin_cos(b.frame(l.d).yaw + l.yaw * b.layout_sign(l.d));
            [local([p.x, p.y, p.z]), [cos * s - sin * c, 0., sin * s + cos * c]]
        })
        .collect();
    let faces = faces(&b.finish()).map(|list| list.into_iter().map(|t| t.map(local)).collect());
    Drawn { faces, lenses, seen }
}
/// Depths at which a line along Z through (x, y) meets the triangles.
fn hits(faces: &[[P; 3]], x: f64, y: f64) -> Vec<f64> {
    let mut out = vec![];
    for [a, b, c] in faces {
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-9 {
            continue;
        }
        let v = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area;
        let w = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area;
        if v >= 0. && w >= 0. && v + w <= 1. {
            out.push(a[2] + v * (b[2] - a[2]) + w * (c[2] - a[2]));
        }
    }
    out
}

#[test]
fn every_head_is_light_and_keeps_to_its_room() {
    for site in sites() {
        let shown = drawn(&site);
        let n = shown.faces[0].len();
        assert!((200..=2500).contains(&n), "{n} triangles: {site:?}");
        let (room, top) = (half(&site) + 0.002, summit(&site) + 0.002);
        for [x, y, z] in shown.faces.iter().flatten().flatten() {
            assert!(x.abs() <= room, "{x} beside {room}: {site:?}");
            assert!((site.base - 0.4..=top).contains(y), "{y} over {top}: {site:?}");
            assert!((-0.45..=0.45).contains(z), "{z} along: {site:?}");
        }
    }
}
/// The two shapes change places unseen, and the plain one is worth it.
#[test]
fn plain_heads_keep_their_outline() {
    for site in sites() {
        let shown = drawn(&site);
        let [near, far] = shown.faces.each_ref().map(Vec::len);
        assert!(far > 0 && far * 4 < near, "{far} of {near} triangles: {site:?}");
        let ends = shown.faces.each_ref().map(|list| {
            let points = || list.iter().flatten();
            [0, 1, 2].map(|k| {
                let least = points().map(|p| p[k]).fold(f64::MAX, f64::min);
                [least, points().map(|p| p[k]).fold(f64::MIN, f64::max)]
            })
        });
        for (a, b) in ends[0].iter().flatten().zip(ends[1].iter().flatten()) {
            assert!((a - b).abs() <= 0.05, "{ends:?}: {site:?}");
        }
    }
}
/// Three heads of a section take as many draws as one, and nobody within `NEAR` of
/// any of them sees it plain.
#[test]
fn heads_of_a_section_share_their_draws() {
    for (kind, mount) in kinds().into_iter().flat_map(|k| MOUNTS.map(|m| (k, m))) {
        let section = |places: &[[f64; 2]]| {
            let b = batch();
            let stages = Stages::new(&b, D - 30., D + 30.);
            let mut lenses = 0;
            let heads: Vec<_> = places
                .iter()
                .map(|&[d, x]| {
                    let one = Site { d, x, ..site(kind, mount, if x < 0. { 1. } else { -1. }, "*1") };
                    stages.draw(&one, &mut |_| lenses += 1);
                    b.coord(d, x, one.low)
                })
                .collect();
            stages.finish();
            let model = b.finish();
            let ranges: Vec<_> = model.draws.iter().map(|d| d.range.unwrap()).collect();
            let border = ranges[0].far;
            for r in &ranges {
                assert!(r.center == ranges[0].center && r.hysteresis == 0.);
                assert!(r.near == 0. && r.far == border || r.near == border && r.far > 5000., "{r:?}");
                assert!(heads.iter().all(|p| p.distance_to(r.center) + NEAR <= border + 1e-6), "{r:?}");
            }
            let near = ranges.iter().filter(|r| r.near == 0.).count();
            (near, ranges.len() - near, lenses)
        };
        let one = section(&[[D, -2.6]]);
        let three = section(&[[D - 29., -2.6], [D + 3., 12.4], [D + 29., -21.]]);
        assert_eq!((three.0, three.1), (one.0, one.1), "{kind:?} {mount:?}");
        assert_eq!(three.2, 3 * one.2);
    }
}
#[test]
fn heads_are_no_wider_than_a_site_allows() {
    let wide = |kind, mount, text| half(&site(kind, mount, 1., text));
    assert!(wide(Kind::Main { lamps: 4 }, Mount::Post, "3") < 0.24);
    assert!(wide(Kind::RouteRows, Mount::Shared, "") <= 0.301);
    assert!(wide(Kind::RouteText, Mount::Shared, "") <= 0.231);
    // The sign of a road is narrower than the plate of its signal.
    assert!(wide(Kind::Main { lamps: 3 }, Mount::Post, "*1") <= 0.231);
    assert!(wide(Kind::Main { lamps: 3 }, Mount::Ground, "*1") < 0.17);
    assert!(wide(Kind::Shunt { low: true, route: true }, Mount::Ground, "3") < 0.17);
}
#[test]
fn each_lamp_comes_once_and_in_order() {
    let bulbs = |kind| -> Vec<Bulb> {
        drawn(&site(kind, Mount::Post, 1., "")).lenses.iter().map(|l| l.bulb).collect()
    };
    use Bulb::*;
    assert_eq!(bulbs(Kind::Main { lamps: 4 }), [Yellow, Red, Green, Second]);
    assert_eq!(bulbs(Kind::Main { lamps: 3 }), [Yellow, Red, Green]);
    assert_eq!(bulbs(Kind::Repeater), [Upright, Slant, Level, Centre, Level, Slant, Upright]);
    assert_eq!(bulbs(Kind::RouteRows), [Row(1), Row(0), Centre, Row(2), Centre]);
    assert_eq!(bulbs(Kind::RouteText), [Letter]);
    assert_eq!(bulbs(Kind::RouteArrows), [Row(2), Row(0)]);
    assert_eq!(bulbs(Kind::Calling), [Calling, Calling]);
    for low in [false, true] {
        assert_eq!(bulbs(Kind::Shunt { low, route: false }), [ShuntStop, ShuntGo]);
        assert_eq!(bulbs(Kind::Shunt { low, route: true }), [ShuntStop, ShuntGo, ShuntRoute]);
    }
}
#[test]
fn glass_lies_before_the_body_and_faces_the_train() {
    for site in sites() {
        let shown = drawn(&site);
        let shape = layout::layout(site.kind, site.mount);
        assert_eq!(shown.lenses.len(), shape.lamps.len());
        let lowest = shown.lenses.iter().map(|l| l.y).fold(f64::MAX, f64::min);
        assert!((lowest - site.low).abs() < 1e-3, "{lowest}: {site:?}");
        for (lens, [at, way]) in shown.lenses.iter().zip(&shown.seen) {
            assert!(way[2] > 0.999_999, "{way:?}: {site:?}");
            assert!((site.d - lens.d) * site.dir > head::BACK, "{lens:?}: {site:?}");
            // Nothing covers the glass, and there is a body close behind it.
            for i in 0..9 {
                let (s, c) = js::sin_cos(i as f64 * js::PI / 4.);
                let r = if i == 8 { 0. } else { lens.radius * 0.93 };
                // Off the seams of the meshes.
                // From afar the glass lies free before the case.
                for (faces, gap) in shown.faces.iter().zip([0.012, 0.035]) {
                    let depths = hits(faces, at[0] + c * r + 1.3e-4, at[1] + s * r + 0.7e-4);
                    assert!(depths.iter().all(|z| *z < at[2]), "covered at {i}: {lens:?} {site:?}");
                    assert!(depths.iter().any(|z| (0.002..gap).contains(&(at[2] - z))), "no back at {i}: {lens:?} {site:?}");
                }
            }
        }
    }
}
#[test]
fn ways_and_rows_lie_on_the_side_of_the_driver() {
    for dir in [1., -1.] {
        let find = |kind, bulb| -> Vec<P> {
            let shown = drawn(&site(kind, Mount::Post, dir, ""));
            shown.lenses.iter().zip(&shown.seen).filter(|(l, _)| l.bulb == bulb).map(|(_, s)| s[0]).collect()
        };
        assert!(find(Kind::RouteRows, Bulb::Row(0))[0][0] < -0.15);
        assert!(find(Kind::RouteRows, Bulb::Row(2))[0][0] > 0.15);
        // Slanting rows run from the lower left to the upper right.
        for (kind, bulb) in [(Kind::Repeater, Bulb::Slant), (Kind::Calling, Bulb::Calling)] {
            let ends = find(kind, bulb);
            assert!(ends[0][0] > 0. && ends[1][0] < 0., "{ends:?}");
            assert!((ends[0][0] - ends[1][0] - (ends[0][1] - ends[1][1])).abs() < 1e-3, "{ends:?}");
        }
    }
}
/// Three lamps for every way, from the lowest up to the middle and on to the end of the row.
#[test]
fn a_way_to_the_side_turns_at_the_middle() {
    let lamps = layout::layout(Kind::RouteRows, Mount::Shared).lamps;
    let lit = |way: Option<u8>| -> Vec<[f64; 2]> {
        let shown = Display { aspect: way.map(|_| Aspect::G), way, ..Display::default() };
        lamps.iter().filter(|l| state::colour(l.bulb, &shown).is_some()).map(|l| l.at).collect()
    };
    let arm = lamps[2].at[1];
    assert_eq!(lit(Some(0)), [[-arm, arm], [0., arm], [0., 0.]]);
    assert_eq!(lit(Some(1)), [[0., 2. * arm], [0., arm], [0., 0.]]);
    assert_eq!(lit(Some(2)), [[0., arm], [arm, arm], [0., 0.]]);
    assert!(lit(None).is_empty());
}
/// The box under a shunting signal has a visor that reaches farther than its foot.
#[test]
fn the_box_of_a_shunting_signal_has_a_deep_visor() {
    let shown = drawn(&site(Kind::Shunt { low: false, route: false }, Mount::Shared, 1., ""));
    let [w, h] = layout::BOX;
    let low = 4.2 + layout::UNDER - h / 2.;
    let far = |from: f64, to: f64| {
        let edge = shown.faces[0].iter().flatten().filter(|p| p[0].abs() > w / 2. - 0.02);
        edge.filter(|p| (from..to).contains(&(p[1] - low))).map(|p| p[2]).fold(f64::MIN, f64::max)
    };
    assert!(far(h - 0.02, h + 0.01) > far(-0.01, 0.02) + 0.05);
}
#[test]
fn shunting_lamps_hang_over_their_box() {
    let two = layout::layout(Kind::Shunt { low: true, route: false }, Mount::Ground);
    assert!(two.lamps[0].at[0] == 0. && two.lamps[1].at == [0., 0.]);
    assert!(two.lamps[0].at[1] > 2. * layout::DRUM);
    let shape = layout::layout(Kind::Shunt { low: false, route: true }, Mount::Post);
    let [red, blue, white] = [0, 1, 2].map(|i| shape.lamps[i].at);
    assert!(red[0] == blue[0] && white[0] < blue[0]);
    assert!(blue[1] - white[1] > red[1] - blue[1]);
    // The drums stay clear of each other, and the box of the lowest one.
    assert!(blue[1] - white[1] > 2. * layout::DRUM);
    assert!(layout::UNDER + layout::BOX[1] / 2. < -layout::DRUM);
    // The box is no wider than the foot of the post, so no site needs more room.
    assert!(shape.body.edges()[0] < 0.16 && two.body.edges()[0] < 0.16);
    // Three by themselves on the ground have none.
    let alone = layout::layout(Kind::Shunt { low: true, route: true }, Mount::Ground);
    assert!(alone.body.edges()[1] > layout::UNDER + layout::BOX[1] / 2.);
}
/// The ladder has two stiles on the side that the site asks for, within the room of the plate.
#[test]
fn the_ladder_stands_on_its_side_of_the_post() {
    for ladder in [-1., 1.] {
        let shown = drawn(&Site { ladder, ..site(Kind::Main { lamps: 3 }, Mount::Post, 1., "*1") });
        for faces in &shown.faces {
            // Between the foot and the deck there is nothing else beside the post.
            let beside = |s: f64| faces.iter().flatten().filter(|p| (0.6..2.2).contains(&p[1]) && p[0] * s > 0.12).count();
            assert!(hits(faces, ladder * 0.208 + 1.3e-4, 1.031).len() >= 2 && hits(faces, ladder * 0.078 + 1.3e-4, 1.031).len() >= 2);
            assert!(hits(faces, -ladder * 0.208 + 1.3e-4, 1.031).is_empty() && beside(-ladder) == 0);
        }
    }
}
/// Smooth steel throws the headlamps back at the driver, white, from 12 m to 60 m off.
#[test]
fn nothing_that_carries_a_head_is_a_mirror() {
    let wall = Site { low: 2., base: 0.253, top: 0.58, ..site(Kind::Repeater, Mount::Wall, 1., "") };
    for one in sites().into_iter().chain([wall]) {
        let b = batch();
        draw(&b, &one, &mut |_| {});
        assert!(b.finish().draws.iter().all(|d| d.material != Mat::STEEL), "{:?} {:?}", one.kind, one.mount);
    }
}
/// On the wall of a tunnel the arms end on the wall, and nothing reaches the floor.
#[test]
fn arms_reach_the_wall_of_a_tunnel() {
    for dir in [1., -1.] {
        let one = Site { low: 2., base: 0.253, top: 0.58, ..site(Kind::Repeater, Mount::Wall, dir, "") };
        for faces in &drawn(&one).faces {
            let points = || faces.iter().flatten();
            let left = points().map(|p| p[0]).fold(f64::MAX, f64::min);
            assert!((-0.63..=-0.58).contains(&left), "{left}");
            assert!(points().all(|p| p[0] <= half(&one) + 0.002 && p[1] > 1.5), "{dir}");
        }
    }
}
#[test]
fn equal_heads_share_their_meshes() {
    for kind in kinds() {
        assert!(std::sync::Arc::ptr_eq(&head::mesh(kind, Mount::Post), &head::mesh(kind, Mount::Hung)));
        let plain = |mount| head::plain(kind, mount, None);
        assert!(std::sync::Arc::ptr_eq(&plain(Mount::Shared), &plain(Mount::Hung)));
    }
}
