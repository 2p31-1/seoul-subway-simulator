//! src/scene/platform-details.ts
use super::station_survey::Lights;
use super::geometry::Batch;
use crate::material::Mat;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlatformDetails {
    pub round: Option<bool>,
    pub lights: Option<Lights>,
    pub exit_post_color: Option<u32>,
    pub post_color: Option<u32>,
    pub base: Option<u32>,
    pub band: Option<u32>,
    pub tile: Option<u32>,
    pub floor: Option<u32>,
    pub bench: Option<u32>,
    pub beam: Option<u32>,
    pub ceiling: Option<u32>,
    /// Colour of old guiding slabs that were never replaced by yellow ones.
    pub guide: Option<u32>,
    pub base_height: Option<f64>,
    pub bench_seat_count: Option<f64>,
    pub forest: Option<bool>,
    /// Clads round columns in small tiles with two hoops of this colour.
    /// Beside the stairs the two colours change places.
    pub tiled: Option<u32>,
    /// Darker courses round tiled columns: shade, then middle and thickness of each.
    pub belts: Option<(u32, [[f64; 2]; 3])>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Observation<'a> {
    route: &'a str,
    id: &'a str,
    dir: i8,
    post: Option<&'a str>,
    lights: Option<Lights>,
    exit_post_color: Option<&'a str>,
    post_color: Option<&'a str>,
    base: Option<&'a str>,
    band: Option<&'a str>,
    tile: Option<&'a str>,
    floor: Option<&'a str>,
    bench: Option<&'a str>,
    beam: Option<&'a str>,
    ceiling: Option<&'a str>,
    guide: Option<&'a str>,
    base_height: Option<f64>,
    bench_seat_count: Option<f64>,
    forest: Option<bool>,
    tiled: Option<&'a str>,
    belts: Option<(&'a str, [[f64; 2]; 3])>,
}

fn paint(value: &str) -> u32 {
    u32::from_str_radix(value.strip_prefix('#').unwrap(), 16).unwrap()
}

// Merge common details into each side once, independently of the order of the file.
static DETAILS: LazyLock<HashMap<(&str, &str), [PlatformDetails; 3]>> = LazyLock::new(|| {
    let mut rows: Vec<Observation<'static>> =
        serde_json::from_str(include_str!("../data/platform-details.json")).unwrap();
    rows.sort_by_key(|row| row.dir != 0);
    let mut details = HashMap::new();
    for row in rows {
        let sides = details.entry((row.route, row.id)).or_insert([PlatformDetails::default(); 3]);
        let common = sides[1];
        let detail = PlatformDetails {
            round: row.post.map(|post| post == "round").or(common.round),
            lights: row.lights.or(common.lights),
            exit_post_color: row.exit_post_color.map(paint).or(common.exit_post_color),
            post_color: row.post_color.map(paint).or(common.post_color),
            base: row.base.map(paint).or(common.base),
            band: row.band.map(paint).or(common.band),
            tile: row.tile.map(paint).or(common.tile),
            floor: row.floor.map(paint).or(common.floor),
            bench: row.bench.map(paint).or(common.bench),
            beam: row.beam.map(paint).or(common.beam),
            ceiling: row.ceiling.map(paint).or(common.ceiling),
            guide: row.guide.map(paint).or(common.guide),
            base_height: row.base_height.or(common.base_height),
            bench_seat_count: row.bench_seat_count.or(common.bench_seat_count),
            forest: row.forest.or(common.forest),
            tiled: row.tiled.map(paint).or(common.tiled),
            belts: row.belts.map(|(color, at)| (paint(color), at)).or(common.belts),
        };
        if row.dir == 0 {
            *sides = [detail; 3];
        } else {
            sides[(1 + row.dir) as usize] = detail;
        }
    }
    details
});

pub fn platform_details(route: &str, id: &str, dir: f64) -> PlatformDetails {
    DETAILS.get(&(route, id)).map(|sides| sides[(dir + 1.) as usize]).unwrap_or_default()
}

pub fn forest_bay(b: &Batch, d: f64, x: f64, s: f64, f: f64, flip: f64) {
    let at = |u: f64| d + flip * u;
    b.box_(Mat::BASE, d, x + s * 0.052, f + 1.61, 0.046, 3.12, 4.58, 0xedece6);
    let stroke = |u: f64, v: f64, z: f64, y: f64, w: f64, color: u32, depth: f64| {
        let length = crate::js::hypot(&[z - u, y - v]);
        let dx = (y - v) * w / (2. * length);
        let dy = (u - z) * w / (2. * length);
        let p = |u, v: f64| b.coord(at(u), x + s * depth, f + v);
        b.quad(Mat::BASE, p(u + dx, v + dy), p(z + dx * 0.42, y + dy * 0.42),
            p(z - dx * 0.42, y - dy * 0.42), p(u - dx, v - dy), color, 1.);
    };
    for (i, h) in [1.18, 1.62, 2.07, 1.78, 2.26, 1.91].into_iter().enumerate() {
        let q = -1.91 + 0.275 * i as f64;
        b.box_(Mat::STEEL, at(q), x + s * 0.089, f + 2.97 - h / 2., 0.023, h, 0.266,
            if i % 2 == 1 { 0x91908c } else { 0x85837f });
        b.box_(Mat::CHROME, at(q - 0.109), x + s * 0.104, f + 2.97 - h / 2., 0.009, h, 0.025, 0xdfdbcf);
        let bottom = 3.08 - h;
        stroke(q - 0.03, bottom, q + 0.032, 2.83, 0.031, 0xe8e5de, 0.117);
        for j in 0..4 {
            let y = bottom + j as f64 * (h - 0.51) / 4.;
            let u = q - 0.03 + j as f64 * 0.012;
            stroke(u, y, u + if j % 2 == 1 { 0.093 } else { -0.084 }, y + 0.17, 0.055, 0xdcdad3, 0.122);
        }
    }
    let line = |u, v, z, y, w| stroke(u, v, z, y, w, 0x302f2c, 0.095);
    line(1.88, 0.1, 1.61, 0.75, 0.122);
    line(1.61, 0.75, 1.77, 1.36, 0.106);
    line(1.77, 1.36, 0.91, 1.75, 0.091);
    line(0.91, 1.75, 0.68, 2.26, 0.073);
    line(0.68, 2.26, -0.01, 2.62, 0.044);
    line(0.91, 1.75, 0.41, 1.38, 0.054);
    line(0.41, 1.38, -0.29, 1.31, 0.028);
    line(1.77, 1.36, 1.96, 2.19, 0.064);
    line(1.96, 2.19, 1.67, 2.78, 0.037);
    for (u, v, r) in [(0.73, 2.27, 0.18), (0.04, 2.64, 0.10), (0.44, 1.37, 0.19), (1.87, 2.11, 0.14), (1.59, 2.78, 0.11)] {
        for i in 0..5 {
            let t = i as f64 * 2. * crate::js::PI / 5.;
            let p = |radius: f64, angle: f64| b.coord(
                at(u + r * radius * crate::js::sin(t + angle)), x + s * 0.118,
                f + v + r * radius * crate::js::cos(t + angle),
            );
            let color = 0x393736;
            b.quad(Mat::BASE, p(0.08, 0.), p(0.91, -0.41), p(0.93, -0.32), p(0.21, 0.), color, 1.);
            b.quad(Mat::BASE, p(0.91, -0.41), p(1.23, -0.15), p(1.14, -0.12), p(0.93, -0.32), color, 1.);
            b.quad(Mat::BASE, p(1.23, -0.15), p(1.09, 0.38), p(1.03, 0.29), p(1.14, -0.12), color, 1.);
            b.quad(Mat::BASE, p(1.09, 0.38), p(0.08, 0.), p(0.21, 0.), p(1.03, 0.29), color, 1.);
        }
        b.box_(Mat::PAINT, at(u), x + s * 0.145, f + v, 0.012, r * 0.43, r * 0.43, 0x99775b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_observations_stay_on_their_own_side() {
        assert_eq!(platform_details("M", "D09", 1.), PlatformDetails::default());
        for dir in [-1., 1.] {
            let forest = platform_details("Kg", "D09", dir);
            assert_eq!(forest.round, Some(true));
            assert_eq!(forest.forest, Some(true));
            assert!(forest.base_height.is_some() && forest.post_color.is_some());
        }
        // Masan's three-seat bench was observed on just one platform.
        assert_eq!(platform_details("Km", "G102", 1.).bench_seat_count, Some(3.));
        assert_eq!(platform_details("Km", "G102", -1.).bench_seat_count, None);
        for (&(route, id), sides) in DETAILS.iter() {
            for (index, &detail) in sides.iter().enumerate() {
                assert_eq!(platform_details(route, id, index as f64 - 1.), detail);
                if let Some(height) = detail.base_height {
                    assert!(height > 0. && height < 2., "{route}/{id}");
                }
                if let Some(count) = detail.bench_seat_count {
                    assert!((1.0..=8.0).contains(&count) && count.fract() == 0., "{route}/{id}");
                }
            }
        }
    }

    #[test]
    fn same_as_web() {
        use crate::material::Surfaces;
        use crate::oracle::{Value, check, course, model};
        use crate::scene::station_survey::station_survey;
        const NONE: Value = Value::Null;
        fn color(v: Option<u32>) -> Value {
            v.map_or(NONE, |v| (v as f64).into())
        }
        fn number(v: Option<f64>) -> Value {
            v.map_or(NONE, Value::from)
        }
        fn flag(v: Option<bool>) -> Value {
            v.map_or(NONE, Value::from)
        }
        fn lights(v: Option<Lights>) -> Value {
            v.map_or(NONE, |v| match v {
                Lights::Line => "line",
                Lights::Cross => "cross",
                Lights::Along => "along",
                Lights::Panel => "panel",
                Lights::Disc => "disc",
                Lights::Flood => "flood",
                Lights::Dash => "dash",
            }.into())
        }
        check("scene/platform-details", |case, input| {
            if case == "forest" {
                let (course, kit) = (course(input), Surfaces::open());
                let b = Batch::new(&course, &kit, "");
                for [d, x, s, flip] in [[900., -2.1, -1., 1.], [1311.7, 6.43, 1., -1.]] {
                    forest_bay(&b, d, x, s, 1.13, flip);
                }
                return model(&b.finish(), &kit);
            }
            let row = |key: &Value| {
                let (route, id) = (key.list()[0].text(), key.list()[1].text());
                let side = |dir: f64| {
                    let p = platform_details(route, id, dir);
                    Value::List(vec![
                        flag(p.round), lights(p.lights), color(p.post_color), color(p.base), color(p.band), color(p.tile), color(p.floor),
                        color(p.beam), color(p.ceiling), color(p.exit_post_color), color(p.bench), number(p.base_height),
                        number(p.bench_seat_count), flag(p.forest), color(p.guide),
                    ])
                };
                let s = station_survey(route, id);
                let survey = Value::List(vec![
                    flag(s.round), lights(s.lights), color(s.post_color), color(s.base), color(s.band), color(s.tile), color(s.floor),
                    color(s.beam), color(s.ceiling), color(s.fascia), flag(s.brace), flag(s.louver), flag(s.mesh),
                ]);
                Value::List(vec![side(-1.), side(0.), side(1.), survey])
            };
            Value::List(input.list().iter().map(row).collect())
        });
    }
}
