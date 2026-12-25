//! src/scene/station-survey.ts
use crate::material::WEB_LOOK;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Lights {
    Line,
    Cross,
    /// Short tubes in line with the track.
    Along,
    Panel,
    Disc,
    Flood,
    Dash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Survey {
    pub round: Option<bool>,
    pub post_color: Option<u32>,
    pub fascia: Option<u32>,
    pub beam: Option<u32>,
    pub band: Option<u32>,
    pub base: Option<u32>,
    pub ceiling: Option<u32>,
    pub tile: Option<u32>,
    pub floor: Option<u32>,
    pub brace: Option<bool>,
    pub louver: Option<bool>,
    pub mesh: Option<bool>,
    pub lights: Option<Lights>,
    /// The row over the doors is one unbroken strip, whatever the others are.
    pub edge_strip: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Observation<'a> {
    route: &'a str,
    id: &'a str,
    post: Option<&'a str>,
    post_color: Option<&'a str>,
    fascia: Option<&'a str>,
    beam: Option<&'a str>,
    band: Option<&'a str>,
    base: Option<&'a str>,
    ceiling: Option<&'a str>,
    tile: Option<&'a str>,
    floor: Option<&'a str>,
    brace: Option<bool>,
    louver: Option<bool>,
    mesh: Option<bool>,
    lights: Option<Lights>,
    edge_strip: Option<bool>,
}

fn color(s: &str) -> u32 {
    u32::from_str_radix(s.strip_prefix('#').unwrap(), 16).unwrap()
}

/// Paving read again from photographs taken nearer to the floor.
const FLOORS: [((&str, &str), u32); 13] = [
    // Yongsan: grey polished granite (26716, 27775, 18816).
    (("Kc", "K110"), 0x858480),
    // Yangpyeong: warm speckled granite (37941).
    (("Kc", "K135"), 0xa59b8c),
    // Jipyeong: grey granite (6006).
    (("Kc", "K138"), 0xa6a49e),
    // Daeseong-ri: pale grey granite (26757).
    (("Kf", "P131"), 0xa9a7a1),
    (("KfG", "P131"), 0xa9a7a1),
    // Incheon Lines 1 and 2 and the Seohae Line: grey granite that had been read
    // too brown. The hue is from the photographs, the brightness as before.
    // Jakjeon (19360).
    (("Ka", "I116"), 0xaaa7a6),
    // Bupyeong-gu Office (27856).
    (("Ka", "I118"), 0xafafaf),
    // Dongchun (25423).
    (("Ka", "I131"), 0xb9b8b4),
    // Dongmak (590).
    (("Ka", "I132"), 0x9c9c9c),
    // Central Park (18813).
    (("Ka", "I137"), 0xc3c3c0),
    // Seoknam (29891).
    (("Kb", "I213"), 0xb5b5b5),
    // Daegok (2268).
    (("Ki", "S11"), 0x868686),
    // Wonsi (7102).
    (("Ki", "S28"), 0xc1c0bd),
];

/// Foot of the columns read again from photographs in better light.
const FEET: [((&str, &str), u32); 2] = [
    // Cheongnyangni: salmon granite under pale granite (4223, 42002).
    (("Kc", "K117"), 0xa57965),
    (("Kf", "K117"), 0xa57965),
];

/// Slab of the platform under the station of Yongsan, unlit above the lamps
/// (18816, 27775, 26716).
const DARK_SLAB: ((&str, &str), u32) = (("Kc", "K110"), 0x4e4d4b);

static STATIONS: LazyLock<HashMap<(&str, &str), Survey>> = LazyLock::new(|| {
    let rows: Vec<Observation<'static>> =
        serde_json::from_str(include_str!("../data/station-survey.json")).unwrap();
    let mut stations = HashMap::new();
    for row in rows {
        let survey = Survey {
            round: row.post.map(|shape| shape == "round"),
            post_color: row.post_color.map(color),
            fascia: row.fascia.map(color),
            beam: row.beam.map(color),
            band: row.band.map(color),
            base: row.base.map(color),
            ceiling: row.ceiling.map(color),
            tile: row.tile.map(color),
            floor: row.floor.map(color),
            brace: row.brace,
            louver: row.louver,
            mesh: row.mesh,
            lights: row.lights,
            edge_strip: row.edge_strip,
        };
        stations.insert((row.route, row.id), survey);
    }
    for ((route, id), floor) in FLOORS {
        stations.entry((route, id)).or_default().floor = Some(floor);
    }
    stations.entry(DARK_SLAB.0).or_default().ceiling = Some(DARK_SLAB.1);
    for ((route, id), foot) in FEET {
        stations.entry((route, id)).or_default().base = Some(foot);
    }
    // Read again beside whites of the same photographs: the grey ceiling of
    // Gangnam had taken the tint of the paving, the bricks of Sadang
    // were too brown and its paving too blue.
    if !WEB_LOOK {
        stations.entry(("K2", "222")).or_default().ceiling = Some(0xcdcdca);
        let sadang = stations.entry(("K2", "226")).or_default();
        sadang.tile = Some(0xd6d0cd);
        sadang.floor = Some(0xaca8a2);
        // Seolleung is less pink (#28623), Nakseongdae a darker grey (#24596).
        stations.entry(("K2", "220")).or_default().floor = Some(0xcfc4b5);
        stations.entry(("K2", "227")).or_default().floor = Some(0x918f8b);
        // Only the columns of Jamsil are turquoise. Its walls are pale green
        // tiles between dark joints (#3337, #28639).
        stations.entry(("K2", "216")).or_default().tile = Some(0xc6d2b2);
        // Beside its white walls the floor of Sindorim is a mid grey stone.
        stations.entry(("K2", "234")).or_default().floor = Some(0xa09b95);
        // The ceiling of Gasan Digital Complex is a pale cream, hardly coloured.
        stations.entry(("K7", "746")).or_default().ceiling = Some(0xcfc7be);
        // The slabs of Express Bus Terminal carry their colours in the map.
        let express = stations.entry(("K7", "734")).or_default();
        express.tile = Some(0xf0eeeb);
        express.post_color = Some(0xf0eeeb);
    }
    stations
});

pub fn station_survey(route: &str, id: &str) -> Survey {
    STATIONS.get(&(route, id)).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn station_observations_are_specific_to_a_platform() {
        assert_eq!(station_survey("G", "G09"), Survey::default());
        assert_eq!(color("#00abcf"), 0x00abcf);
        for (&(route, id), &survey) in STATIONS.iter() {
            assert_ne!(survey, Survey::default(), "{route}/{id}");
            assert_eq!(station_survey(route, id), survey);
            assert_eq!(station_survey("", id), Survey::default());
        }
    }

    /// The details of a platform go before the survey. A colour read again here
    /// would never show beside an older one there.
    #[test]
    fn colours_read_again_are_the_ones_that_show() {
        use crate::scene::platform_details::platform_details;
        for dir in [-1., 1.] {
            for ((route, id), floor) in FLOORS {
                assert_eq!(platform_details(route, id, dir).floor.unwrap_or(floor), floor, "{route} {id}");
            }
            for ((route, id), foot) in FEET {
                assert_eq!(platform_details(route, id, dir).base.unwrap_or(foot), foot, "{route} {id}");
            }
            let ((route, id), slab) = DARK_SLAB;
            assert_eq!(platform_details(route, id, dir).ceiling.unwrap_or(slab), slab);
        }
    }
}
