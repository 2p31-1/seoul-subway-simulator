//! `src/scene/seoul-land.ts`: the terrain of the Seoul lines.
//!
//! It is made in steps, each read-only for the next, so that chunks can be
//! built on any thread: `Heights` is the elevation raster cut for rivers and
//! railways, the road grades are solved on that, and `Ground` is the surface
//! that is drawn, carved by the roads. What other modules know about a line
//! comes in through `Rails`.
use super::airport_beside::{self, Bank, airport};
use super::line_one_beside;
use super::arex_west::arex_west_at;
use super::asan_viaduct;
use super::bore_room::{Room, clear};
use super::bridges::{Span, spans};
use super::campus::{campus_network, read_ways};
use super::clearance::{Clearance, past_ends};
use super::far_corridor::{corridor_reach, distant_profile};
use super::far_land::{Key, Raster};
use super::geometry::Batch;
use super::guil::anyang_x;
use super::guro_junction::guro_right_of_way;
use super::gwangmyeong_yard;
use super::cut_roads::cut_roads;
use super::gyeongwon_road::{gyeongwon_roads, oksu_approach_roads, seobinggo_road_cut};
use super::gyeongwon_yard::{gyeongwon_building, gyeongwon_cutting, gyeongwon_mapped};
use super::stations::houses::house_site;
use super::stations::mainline_islands::{at_mainline_face, mainline_islands, on_express_island, on_mainline_island};
use super::stations::station_front::front_site;
use super::han_crossings::far_bridge_deck;
use super::streams::Streams;
use super::hanyang_seoul::{HILL_GRID, campus_offset, hanyang_roads, hill_level, on_hanyang_hill, refine_hanyang};
use super::daebang_platforms::{beside_island, on_island};
use super::hanyang_yard::{Overlay, hanyang_overlay};
use super::loop_rows::{after_passing, close_row, loop_row, near_loop};
use super::stations::neighbour::neighbour_mapped;
use super::wide_yards::{on_cheonan_island, on_suwon_island, on_suwon_main, on_suwon_siding, onto_refuge_road, refuge_way, wide_row};
pub use super::land::{Land, SideTrack, Surface};
use super::land::{Cell, TerrainNodes, Towers, TunnelNode, Yards};
use super::magok::banghwa_deck;
use super::mountain_tunnel::{self, mountain_section};
use super::other_lines::{along, bay_of_seoul, dug, line_code, lines_beside, on_other_rails, other_roads, parted_mapped, under_flyover};
use super::pits::{Cutter, Pit, finish_land, mouth_pits, pits};
use super::incheon2_track::{WALL_BACK, slab_line};
use super::incheon_terminal::incheon_spur;
use super::namwirye::namwirye_wall;
use super::oksu_bank::{oksu_ground, oksu_rail_level};
use super::oksu_station::oksu_mapped;
use super::oryu_yard::oryu_mapped_yard;
use super::off_road::{drawn_at, set_carriageways};
use super::off_tracks::{ROOM, set_sidings, set_tracks};
use super::riverside::{RiverCover, SeoulWater, water_level};
use super::road_elbow;
use super::road_grade::{Grade, RoadGrade};
use super::road_meet;
use super::road_network::{Road, RoadId, RoadMap, RoadNetwork};
use super::road_over::SideTracks;
use super::road_walk::{self, WalkMap, Walks};
use super::seoul_bridges::metro_bridge_roads;
use super::cheongnyangni_yard;
use super::siding_curve::{Curve, way_out};
use super::ballast::beside::{self, Edge};
use super::sidetrack_support::{RAIL_TOP, Feed, SidetrackLevels, draw_sidetrack_bed, joined, on_platform, sidetrack_clear, wire_fed, yard_feed};
use super::ttukseom::ttukseom_roads;
use super::verge::{VergeLand, holding, set_verge_land};
use super::woodland::{self, Woodland};
use super::cut_sides::{Sides, land_rise, own_sides};
use super::stations::pungsan::stone_cut;
use super::rail_ground::{project, rail_decks};
use super::sindap_bank::bank_reach;
use super::stations::sindun::walled_cut;
use super::byeongjeom_dive::{crossed, trench};
use super::sunk_beside::{in_ramp, link_trough};
use super::byeongjeom_yard::{under_portals, yard_portals};
use super::underpass::{buried, split_gongwon, underpasses};
use super::dujeong_flyover;
use super::daebang::{daebang_cut, daebang_rail, underpass_roof};
use super::way::{Proportions, gap_at, is_tube, outer_axis, proportions, siding_at};
use super::wayside::road_axes;
use super::siding_map::{Span as SidingSpan, side_way};
use super::siding_masts::{CLEAR, SidingMasts, on_bridge};
use super::siding_floor::draw_floors;
use super::siding_leads;
use super::siding_forks::{self, Road as SidingRoad, draw_fork};
use super::{catenary::supports_on, catenary_types::{SupportType, support_type}, gyeongbu_masts::tall_beams, road_rail::off_the_road};
use super::siding_slopes::{Beds, bank_sides, draw_bank, draw_end};
use super::yard_joins::{Join, Piece, YardMap, beside as from_course, crossed_beside, crosses_mains, join_offset, joins_between, leaves_mangu, led_on, loose_ends, on_course, onto_mangu, rise_at, yard_joins, yards_between};
use super::mapped_roads::mapped_row;
use super::yeongdeungpo::yeongdeungpo_mapped;
use super::yongsan_north_yard::{yongsan_north_mapped, yongsan_west_lead};
use super::yongsan_scissors::straights;
use super::yongsan_tracks::{YongsanPoint, yongsan_tracks};
use crate::seoul::map::l1::{FLAT_END, PORTAL, between_mains, flat_north, from_north_end, leaves_the_up_road, north_end, north_end_level, past_bay, seoul_bay};
use crate::course::Course;
use crate::geom::{BoxGeometry, Euler, Extra, Geometry, Matrix4, Order, PlaneGeometry, Quaternion, Vector3, v3};
use crate::js::{self, through, upto};
use crate::lines::{mix, smoothstep};
use crate::material::{KeyMap, Mat, Material, Program, Surfaces, WEB_LOOK, mat};
use crate::model::Model;
use crate::seoul::city::{read, unzip};
use crate::seoul::cover::Cover;
use crate::seoul::pack;
use crate::seoul::track_spacing::shared_route;
use crate::seoul::trunk::trunk_roads;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};

const SIZE: f64 = 4096.;

/// What the cuts need to know from the modules of the line.
pub struct Rails {
    /// `anyangX(z)`, the middle of the Anyangcheon at Guil.
    pub anyang_x: fn(f64) -> f64,
    /// Whether the line has the tracks of the Yongsan junction.
    pub yongsan: bool,
    /// Vertices already masked by `gyeongwon_cutting` and `seobinggo_road_cut`.
    pub nodes: TerrainNodes,
}

/// `water(x, z)` of SeoulLand.
pub fn is_water(cover: &Cover, anyang_x: fn(f64) -> f64, x: f64, z: f64) -> bool {
    (z - 7750.).abs() < 224. && (x - anyang_x(z)).abs() < 35. || cover.at(x, z) == 1
}

fn portals(c: &Course) -> Vec<f64> {
    c.track.zones.windows(2).filter(|z| z[0][1] != z[1][1]).map(|z| z[1][0]).collect()
}

/// `tunnelFrame.z` above which the ground is left out at any height, not only
/// as high as a tunnel: between the retaining walls of an open cut.
const SKY: f64 = 100.;
/// 구멍의 끝을 닫는 꼭짓점의 값.
const SHUT: f64 = -10.;
/// 옹벽을 그리기 시작하는 땅의 높이(레일 위). `way.rs`의 옹벽과 `rail_ground.rs`의 다리가 여기서 갈린다.
const SILL: f64 = -0.8;
/// 굴 안에서 땅이 그려지지 않는 높이의 끝(레일 위).
const MASKED: f64 = 7.32;
/// Height over the rails of the walls beside an open cut.
pub fn cut_rise(c: &Course, d: f64) -> f64 {
    namwirye_wall(c, d).unwrap_or_else(|| land_rise(c, d))
}
/// 땅을 저마다 비우는 선로들. 노반을 따로 갖는 두 선로(`way::beds`)는 그 선로의 좌우 자리이고,
/// 한 노반에 놓인 선로는 함께 비운다.
fn lone_beds(c: &Course, d: f64) -> Vec<Option<f64>> {
    if crate::seoul::map::own_decks(c, d) { vec![Some(0.), Some(gap_at(c, d))] } else { vec![None] }
}
/// 줄기 위를 달리는 동안의 연선은 줄기의 것이고, 줄기는 제 옆 노선의 연선까지 짓는다(way::track_beside).
/// 능곡 남쪽의 서울역 계통은 그렇게 서해선의 굴 어귀를 지난다. 그런 노선과 거기서의 구간.
fn beside_trunks(c: &Course) -> Vec<(Arc<Course>, [f64; 2])> {
    let mut shared: Vec<(Arc<Course>, f64, f64)> = vec![];
    for d in upto(0., c.length, 12.) {
        let Some((trunk, at, _)) = trunk_roads(c, d) else { continue };
        match shared.last_mut() {
            Some((last, from, to)) if Arc::ptr_eq(last, trunk) && at > *from - 40. && at < *to + 40. => {
                (*from, *to) = (js::min(*from, at), js::max(*to, at));
            }
            _ => shared.push((trunk.clone(), at, at)),
        }
    }
    let mut out = vec![];
    for (trunk, from, to) in &shared {
        for row in along(trunk).iter().filter(|row| row.course.line.code != c.line.code) {
            for [[a, z], [u, v]] in &row.spans {
                let (p, q) = (js::max(*a, *from), js::min(*z, *to));
                if q - p > 1. {
                    out.push((row.course.clone(), [p, q].map(|at| mix(*u, *v, (at - a) / (z - a)))));
                }
            }
        }
    }
    out
}
/// `own`인 선로의 자리. 없으면 기준 선로다.
fn on_bed(c: &Course, d: f64, own: Option<f64>) -> crate::course::Frame {
    own.map_or_else(|| c.frame(d), |x| c.place(d, x * c.layout_sign(d), 0.))
}
/// Middle of the space between the walls, and the factor that makes it 12.8 m wide.
fn opening(c: &Course, d: f64, own: Option<f64>) -> (f64, f64) {
    if own.is_some() {
        return (0., 6.4 / 2.83);
    }
    let [low, high] = [-1., 1.].map(|side| bank_reach(c, d, side));
    let (left, right) = (outer_axis(c, d, -1.) - low, outer_axis(c, d, 1.) + high);
    // 벽의 바깥 면(3.02 m)까지 비운다. 가운데까지만 비우면 굽은 곳에서 벽 앞에 흙이 남고, 그것을 낮추느라
    // 벽 뒤의 땅까지 꺼진다. 신답의 둔덕은 벽의 가운데에서 이어지므로 거기까지다.
    let plain = if slab_line(c) { WALL_BACK } else if low + high > 0. { 2.83 } else { 3.02 };
    let wall = |side: f64| match own_sides(c, d) {
        Some(Sides::Walls(wall)) => wall,
        _ if namwirye_wall(c, d).is_none() => holding(c, d, side).unwrap_or(plain),
        _ => 3.72,
    };
    let (l, r) = (wall(-1.), wall(1.));
    ((left + right) / 2. + (r - l) / 2., 6.4 / ((right - left) / 2. + (l + r) / 2.))
}

/// 배치에서 잰 구멍의 가운데와 배율을 이 단면의 땅 위에서 잰 것으로 바꾼다. 옹벽은 가까운 선로와 함께 제 중심선으로 옮겨지지만,
/// 땅의 꼭짓점은 32 m마다 있고 셰이더는 그 사이를 곧게 잇는다. 꼭짓점의 자리를 배치로 되돌리면(`Frame::flat`) 선로에서 12 m
/// 안의 점만 옮겨져 구멍의 가장자리가 옹벽 앞으로 들어온다. 그래서 가장자리를 땅으로 옮기고 꼭짓점은 땅에서 잰 그대로 둔다.
fn on_ground(p: &crate::course::Frame, sign: f64, (centre, scale): (f64, f64)) -> (f64, f64) {
    if !p.warp.moves() {
        return (centre, scale);
    }
    let [low, high] = [-6.4, 6.4].map(|edge| p.onto((centre + edge / scale) * sign) * sign);
    // 높이가 다른 선로가 겹쳐 지나는 곳에서도 구멍이 뒤집히지 않는다.
    ((low + high) / 2., 12.8 / js::max(high - low, 1.))
}

/// Elevations every 64 m, in the same local metres as the track. Only the
/// surface around the railway is lowered; the rail profile is untouched.
pub struct Heights {
    raster: Arc<Raster>,
    pub cut: KeyMap<(i32, i32), f64>,
    /// 언덕을 고른 자리의 점. 선로를 따라 판 점도 그 안에 들면 넣는다. 빼면 먼 땅에서 거기만 표고로 솟는다.
    flat: HashSet<(i32, i32)>,
    /// Signed place in the tunnel section of the 32 m vertices near one.
    pub nodes: TerrainNodes,
}
impl Heights {
    fn raw(&self, i: i32, j: i32) -> f64 {
        let (x, z, u, v) = (i >> 6, j >> 6, i & 63, j & 63);
        let at = |x: i32, z: i32, u: i32, v: i32| Some(f64::from(self.raster.get(&(x, z))?[(v * 65 + u) as usize]));
        // The last row and column are shared with neighbouring DEM tiles.
        // Only fall back to them when a neighbouring tile is absent.
        at(x, z, u, v)
            .or_else(|| if u == 0 { at(x - 1, z, 64, v) } else { None })
            .or_else(|| if v == 0 { at(x, z - 1, u, 64) } else { None })
            .or_else(|| if u == 0 && v == 0 { at(x - 1, z - 1, 64, 64) } else { None })
            .unwrap_or(0.)
    }
    fn level(&self, i: i32, j: i32) -> f64 {
        self.cut.get(&(i, j)).copied().unwrap_or_else(|| self.raw(i, j))
    }
    /// 먼 땅이 표고 대신 쓸 높이. 고른 자리의 밖에서는 없다.
    fn leveled(&self, i: i32, j: i32) -> Option<f64> {
        self.flat.contains(&(i, j)).then(|| self.level(i, j))
    }
    pub fn road_base(&self, x: f64, z: f64) -> f64 {
        // 중랑천의 둑은 32 m 격자점에서 돋운다. 길도 돋운 땅에 놓아야, 길 밑을 깎을 때 둑이 도로 낮아지지 않는다.
        let banks = !WEB_LOOK && super::streams::has_levee(x, z);
        if !banks {
            return self.before_levee(x, z);
        }
        let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
        let (u, v) = (x / 32. - i, z / 32. - j);
        let h = self.before_levee(x, z);
        if u == 0. && v == 0. {
            return super::streams::levee(x, z).map_or(h, |y| js::max(h, y));
        }
        let lift = |i: f64, j: f64| {
            let (x, z) = (i * 32., j * 32.);
            super::streams::levee(x, z).map_or(0., |y| js::max(0., y - self.before_levee(x, z)))
        };
        h + mix(mix(lift(i, j), lift(i + 1., j), u), mix(lift(i, j + 1.), lift(i + 1., j + 1.), u), v)
    }
    fn before_levee(&self, x: f64, z: f64) -> f64 {
        let (i, j) = ((x / 64.).floor(), (z / 64.).floor());
        let (u, v) = (x / 64. - i, z / 64. - j);
        let (i, j) = (i as i32, j as i32);
        mix(
            mix(self.level(i, j), self.level(i + 1, j), u),
            mix(self.level(i, j + 1), self.level(i + 1, j + 1), u),
            v,
        )
    }

    /// `shapeTerrain`.
    pub fn new(c: &Course, raster: &Arc<Raster>, cover: &Cover, rails: Rails) -> Self {
        let mut out = Self { raster: raster.clone(), cut: KeyMap::default(), flat: HashSet::new(), nodes: rails.nodes };
        let water = |x: f64, z: f64| is_water(cover, rails.anyang_x, x, z);
        out.cut_rivers(c, &water);
        // 금정과 용산에서는 낮게 달리는 옆 노선도 같은 땅을 판다. 노선마다 따로 깎고 낮은 쪽을 두어,
        // 어느 노선에서 보아도 땅이 같다.
        let mut dug = dug(c);
        dug.extend(level_with_line_one(c));
        dug.extend(bay_of_seoul(c));
        let rivers = if dug.is_empty() { KeyMap::default() } else { out.cut.clone() };
        let before = out.cut.clone();
        let given = out.nodes.iter().map(|(at, n)| (*at, n.range)).collect();
        out.cut_railway(c, past_ends(c, 128.));
        out.fit_to_walls(c, &given);
        out.keep_over_bores(c, &before);
        for (o, span) in &dug {
            let own = std::mem::replace(&mut out.cut, rivers.clone());
            out.cut_railway(o, *span);
            for (k, level) in std::mem::replace(&mut out.cut, own) {
                let low = out.cut.get(&k).map_or(level, |own| js::min(*own, level));
                out.cut.insert(k, low);
            }
        }
        out.cut_beside(c);
        out.cut_far_road(c);
        out.cut_dive(c);
        out.cut_ramp(c);
        out.cut_link(c);
        out.cover_tunnels(c, [0., c.length], &water);
        dug.iter().for_each(|(o, span)| out.cover_tunnels(o, *span, &water));
        out.clear_mouths(c);
        if c.line.code == "K1G" {
            // Gwangmyeong lies in a cut, open to the sky at both ends of its hall.
            // The plaza around it is level. Every triangle that touches the edge of
            // the cut has its vertices within the diagonal of a square.
            for ([i, j], [_, rail, _]) in gwangmyeong_yard::pit_nodes(64., 91.) {
                out.cut.insert((i, j), rail + gwangmyeong_yard::PLAZA);
            }
            for ([i, j], [x, y, inside]) in gwangmyeong_yard::pit_nodes(32., 64.) {
                out.nodes.insert((i, j), TunnelNode { range: 0., x, y, inside: SKY + inside / 32. });
            }
        }
        out.level_yeongdeungpo(c);
        out.level_anyang(c);
        out.level_gongwon(c);
        out.level_konkuk(c);
        out.level_seoul_yard(c);
        out.level_seoul_square(c);
        // The local DEM includes the bridge deck and surrounding ramps.
        // Lower the bed under the narrow Anyangcheon channel at Guil only.
        if &*c.line.code == "K1" {
            for i in -151..=-148 {
                for j in 116..=127 {
                    let z = j as f64 * 64.;
                    let x = i as f64 * 64. - (rails.anyang_x)(z);
                    let edge = js::max(smoothstep(57., 114., x.abs()), smoothstep(212., 316., (z - 7750.).abs()));
                    if edge < 1. {
                        out.cut.insert((i, j), js::min(out.level(i, j), 7.5 + edge * 8.));
                    }
                }
            }
        }
        if c.track.han.is_some() {
            for i in -82..=-56 {
                for j in 84..=94 {
                    let ground = out.level(i, j);
                    let low = daebang_cut(c, i as f64 * 64., j as f64 * 64., ground);
                    if low < ground {
                        out.cut.insert((i, j), low);
                    }
                }
            }
        }
        if rails.yongsan {
            // Keep the ground below the Gyeongui overpass at the Line 1 crossing.
            for i in -14..=-10 {
                for j in 53..=59 {
                    out.cut.insert((i, j), js::min(22.35, out.level(i, j)));
                }
            }
        }
        out
    }
    // The 64 m elevation raster records the water surface (or the
    // bridge deck) at different heights along the same reach. Submerge
    // only water-classified cells inside a rendered river rectangle.
    // WorldCover classifies the wide road deck over Cheongdam as built-up
    // land. Look beyond both edges of the deck to recover the channel, but
    // keep the Ttukseom park under the northern approach above the water.
    fn cut_rivers(&mut self, c: &Course, water: &dyn Fn(f64, f64) -> bool) {
        let cheongdam = &*c.line.code == "K7";
        for &[a, z] in c.track.water.iter().flatten() {
            let p = c.frame((a + z) / 2.);
            let bottom = water_level(c, a, z) - 1.15;
            let length = (z - a) / 2. + 500.;
            let range = (js::hypot(&[1770., length]) / 64.).ceil() as i32;
            let (i, j) = (js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32);
            for u in i - range..=i + range {
                for v in j - range..=j + range {
                    let (x, y) = (u as f64 * 64., v as f64 * 64.);
                    let (dx, dz) = (x - p.x, y - p.z);
                    if (dx * p.dx + dz * p.dz).abs() > length || (dx * p.dz - dz * p.dx).abs() > 1760. {
                        continue;
                    }
                    let across = |r: f64| water(x - r * p.dz, y + r * p.dx) && water(x + r * p.dz, y - r * p.dx);
                    if water(x, y) || across(32.) || cheongdam && across(64.) {
                        self.cut.insert((u, v), js::min(self.raw(u, v), bottom));
                    }
                }
            }
        }
    }
    /// 선형의 `from`~`to`에서만 땅을 깎는다.
    fn cut_railway(&mut self, c: &Course, [from, to]: [f64; 2]) {
        let code = &*c.line.code;
        // 노선의 앞쪽 끝에서 땅을 더 멀리까지 맞추는 곳. 장암이 그렇다. 단면이 늘 -128 m에서 시작하면 `from`을 늘려도 듣지 않는다.
        let further = code == "Kh" || crate::seoul::map::terminal_yards::ends(c).any(|[face, _]| face < from);
        let start = -128. - if further { 24. * js::floor(js::max(0., -128. - from) / 24.) } else { 0. };
        let (cheongdam, central) = (code == "K7", code == "Kc");
        let stop = |code: &str| c.stations.iter().find(|s| s.stop.code == code).filter(|_| central).map(|s| s.d);
        let yongsan = c.stations.iter().find(|s| s.stop.name == "용산").map(|s| s.d);
        let (hannam, wangsimni) = (stop("K113"), stop("K116"));
        let portals = portals(c);
        let near_portal = |d: f64, reach: f64| portals.iter().any(|p| (p - d).abs() < reach);
        let mut yard_range: HashMap<(i32, i32), f64> = HashMap::new();
        // Upstream of the city the viaduct approaches cross fields and roads.
        // Only the classified channel above should be cut to the waterline.
        let upstream = cheongdam || ["Kc", "Ke", "Kf"].iter().any(|k| code.starts_with(k));
        let river = |d: f64| {
            // The banks stay up behind high walls, which begin 10 m from the water (way.rs).
            let bank = if code.starts_with('K') && cut_rise(c, d) > 3. { 10. } else { 42. };
            !upstream && c.track.water.iter().flatten().any(|[a, b]| a - bank < d && d < b + bank)
        };
        let plain = |d: f64| {
            let first = c.before(d);
            code.starts_with("K1") && (first.stop.name == "연천" || c.stations[first.index + 1].stop.name == "연천")
        };
        // From the Baekbin approach to Hannam the transverse roads and the
        // station yards sit on the ground. Keep the adjacent DEM triangles
        // close to the ballast, preserving river banks beyond the railway.
        let gyeongwon = |d: f64| {
            let from = |at: f64| (d - at) * c.dir;
            hannam.zip(yongsan).is_some_and(|(h, y)| from(y) >= 460. && from(h) < 150.)
                || wangsimni.is_some_and(|w| from(w) >= -155. && from(w) < 234.)
        };
        let yard = |d: f64| {
            code.starts_with("K1") && yongsan.is_some_and(|y| (d - y) * c.dir > -740. && (d - y) * c.dir < 510.) || flat_north(c, d)
        };
        // 땅의 점은 130 m 떨어진 단면에서도 높이를 받으므로, 남영 북쪽에서는 선로가 내려간 자리의 점을 뺀다.
        let sinks = |d: f64, z: f64| flat_north(c, d) && z < FLAT_END;
        // The outer tracks and platforms of a station reach past the 6.4 m that the
        // shader leaves out, so the ground stays below them.
        let station = |d: f64| c.stations.iter().any(|s| (s.d - d).abs() < s.half + 12.);
        // Retaining walls hold the ground up beside the line, see way.rs.
        let least = if slab_line(c) { SILL } else { 0.8 };
        let walled = |d: f64| {
            code.starts_with('K')
                && d > 0.
                && d < c.length
                && cut_rise(c, d) > least
                && !(river(d) || plain(d) || gyeongwon(d) || yard(d) || arex_west_at(c, d) || walled_cut(c, d).is_some() || station(d))
                && own_sides(c, d) != Some(Sides::Open)
                && !(code.starts_with("K1") && c.nearest(d).stop.code == "139")
        };
        // Ground nearest to walls over 3 m high follows that stretch alone. The lower
        // cut before and behind it, down to a river say, would strip the walls.
        // 인천 2호선의 어귀는 옹벽이 100 m 남짓에 걸쳐 낮아지므로 낮은 벽의 뒤도 지킨다.
        let guarded = if slab_line(c) { SILL } else { 3. };
        // 어귀 앞 옹벽의 단면은 굴 위의 점을 낮추지 않는다. 낮추면 64 m 격자에서 어귀 바로 앞의 벽 뒤까지 함께 꺼진다(온양온천에서
        // 신창 쪽 3,142 m에서 6 m). 벽이 막 시작하는 곳은 단면의 간격보다 짧을 수 있어 앞뒤 단면도 본다. 트인 줄에는 벽이 없다.
        // 2호선 본선에서는 `clear_mouths`가 솟은 땅을 갓돌로 낮추지 않으므로 단면이 그대로 낮춘다. 두면 대림에서 4.8 m 솟는다(셈).
        let before_mouth = |d: f64| !WEB_LOOK && !c.closed_circuit() && own_sides(c, d) != Some(Sides::Open) && [-24., 0., 24.].iter().any(|e| walled(d + e));
        let mut nearest: HashMap<(i32, i32), (f64, f64)> = HashMap::new();
        for d in upto(start, to, 24.).filter(|d| *d >= from) {
            if c.closed_circuit() && (d < 0. || d > c.length) || c.tunnel(d) && !walled(d) || past_bay(c, d) {
                continue;
            }
            let p = c.frame(d);
            let (i, j) = (js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32);
            for u in i - 2..=i + 2 {
                for v in j - 2..=j + 2 {
                    let r = js::hypot(&[p.x - u as f64 * 64., p.z - v as f64 * 64.]);
                    if r <= 130. && nearest.get(&(u, v)).is_none_or(|n| r < n.0) {
                        nearest.insert((u, v), (r, d));
                    }
                }
            }
        }
        for d in upto(start, to, 24.).filter(|d| *d >= from) {
            // A DEM triangle crossing the track behind a tunnel mouth can
            // hide the rails. Continue the terrain cut through the visible
            // portal throat, until the tunnel itself occludes the surface.
            if c.closed_circuit() && (d < 0. || d > c.length) || past_bay(c, d) {
                continue;
            }
            let tunnel = c.tunnel(d);
            // Testing just two points misses short stretches of daylight
            // between adjoining cuts, for example south of Gimyujeong.
            if tunnel && !near_portal(d, 480.) {
                // Further in, the bed of a river or a valley can still be lower
                // than the roof. The raster only knows the bank beside a channel.
                let p = c.frame(d);
                if self.raw(js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32) < p.y + 30. {
                    self.tunnel_clearance(c, d, &portals, &walled);
                }
                continue;
            }
            // Cutting the ground over a tunnel to rail elevation leaves its
            // roof exposed from above. Mask the inside instead, and cut only
            // right behind the mouth.
            if tunnel {
                self.tunnel_clearance(c, d, &portals, &walled);
                if walled(d) || !near_portal(d, 24.) {
                    continue;
                }
            }
            let p = c.frame(d);
            let (i, j) = (js::round(p.x / 64.) as i32, js::round(p.z / 64.) as i32);
            // Between walls the ground stays up to their coping, and only the space
            // inside is left out.
            if !tunnel && [-48., -24., 0., 24., 48.].iter().any(|e| walled(d + e)) {
                self.cut_clearance(c, d, &portals, &walled);
            }
            let target = if river(d) {
                5.
            } else if plain(d) {
                p.y - 2.1
            } else if walled(d) {
                p.y + cut_rise(c, d) - 0.1
            } else {
                // Take no more off a hillside than the formation needs in front of a
                // tunnel, or the bore stands above the ground behind its mouth.
                let mouth = js::min_of(portals.iter().map(|p| (p - d).abs()));
                // Where the down road climbs over others, those stay on the ground below it.
                let bed = p.y - 2. + if crate::seoul::map::climbs(c, d) { js::min(0., c.beside(d)) } else { 0. };
                let low = js::min(bed, c.surface_level(d) - 0.6);
                let cut = mix(bed, low, smoothstep(120., 360., mouth));
                // The Gyeonggang line runs over low hills between its stations. The
                // straight ground estimate would dig the fields out from beside it.
                let hills = if c.line.code == "Kh" { smoothstep(150., 300., js::abs(d - c.nearest(d).d)) } else { 0. };
                let raised = hills > 0. && rail_decks(c).iter().any(|q| d > q.a && d < q.z);
                mix(cut, p.y - if raised { 4.5 } else { 2.1 }, hills)
            };
            let [near, far] = stone_cut(c, d).or_else(|| walled_cut(c, d)).unwrap_or([if tunnel { 95. } else { 66. }, 130.]);
            for u in i - 2..=i + 2 {
                for v in j - 2..=j + 2 {
                    let r = js::hypot(&[p.x - u as f64 * 64., p.z - v as f64 * 64.]);
                    if r > 130. {
                        continue;
                    }
                    let (k, raw) = ((u, v), self.raw(u, v));
                    let closest = r < yard_range.get(&k).copied().unwrap_or(f64::INFINITY);
                    if gyeongwon(d) && r < 112. {
                        if closest {
                            let level = p.y - 0.78;
                            self.cut.insert(k, mix(level, js::min(level, raw), smoothstep(55., 112., r)));
                            yard_range.insert(k, r);
                        }
                    } else if yard(d) && !sinks(d, v as f64 * 64.) {
                        // Adjacent track samples share terrain vertices. The closest
                        // sample controls the flat yard, including at oblique crossings.
                        if closest {
                            // 남영 북쪽에서는 모양이 다른 노반이 이어진다. 땅이 자갈의 가장자리 바로 밑이라야 그 끝이 턱으로 드러나지 않는다.
                            let level = p.y - if flat_north(c, d) { 0.6 } else { 0.85 };
                            self.cut.insert(k, mix(level, js::min(level, raw), smoothstep(65., 130., r)));
                            yard_range.insert(k, r);
                        }
                    } else if !yard_range.contains_key(&k) {
                        let own = nearest.get(&k).map_or(d, |n| n.1);
                        if (own - d).abs() >= (if walled(d) { 48. } else { 1. })
                            && (!c.tunnel(own) || before_mouth(d))
                            && walled(own)
                            && cut_rise(c, own) > guarded
                        {
                            continue;
                        }
                        let slope = smoothstep(near, far, r);
                        let old = self.cut.get(&k).copied().unwrap_or(f64::INFINITY);
                        self.cut.insert(k, js::min_of([raw, mix(target, raw, slope), old]));
                    }
                }
            }
        }
    }
    /// 굴 앞의 선로를 드러내려고 판 자리가 굴 위까지 번지면 굴 지붕이 땅 위로 솟고 그 위의 길이
    /// 꺼진다. 어귀에서 24 m 넘게 들어간 굴 위의 땅은 표고대로 되돌리되, 열린 선로 위로는
    /// 올라오지 않을 만큼만 올린다. `before`는 선로를 파기 전의 땅(강바닥)이다.
    fn keep_over_bores(&mut self, c: &Course, before: &KeyMap<(i32, i32), f64>) {
        const REACH: f64 = 480.;
        let portals = portals(c);
        let from_mouth = |d: f64| js::min_of(portals.iter().map(|p| (p - d).abs()));
        let node = |x: f64| js::round(x / 64.) as i32;
        // 격자점마다 가장 가까운 선로 자리.
        let mut foot: HashMap<(i32, i32), (f64, f64)> = HashMap::new();
        for d in upto(0., c.length, 8.).filter(|d| from_mouth(*d) < REACH && !past_bay(c, *d)) {
            let p = c.frame(d);
            let (i, j) = (node(p.x), node(p.z));
            for u in i - 2..=i + 2 {
                for v in j - 2..=j + 2 {
                    let r = js::hypot(&[p.x - u as f64 * 64., p.z - v as f64 * 64.]);
                    if r <= 130. && foot.get(&(u, v)).is_none_or(|n| r < n.0) {
                        foot.insert((u, v), (r, d));
                    }
                }
            }
        }
        let top = proportions(c).roof + 1.45;
        let mut raised: HashMap<(i32, i32), [f64; 2]> = HashMap::new();
        for (&k, &(_, d)) in &foot {
            let Some(&low) = self.cut.get(&k) else { continue };
            let level = js::min(self.raw(k.0, k.1), before.get(&k).copied().unwrap_or(f64::INFINITY));
            if c.tunnel(d) && from_mouth(d) >= 24. && level > low && level > c.frame(d).y + top {
                raised.insert(k, [low, level]);
            }
        }
        if raised.is_empty() {
            return;
        }
        // 열린 선로의 자리에서 땅은 침목 밑에 남아야 한다. 넘치는 만큼 둘레의 점을 도로 낮춘다.
        let mut hold = |x: f64, z: f64, limit: f64| {
            let (i, j) = ((x / 64.).floor(), (z / 64.).floor());
            let (u, v) = (x / 64. - i, z / 64. - j);
            let (i, j) = (i as i32, j as i32);
            let corners = [
                ((i, j), (1. - u) * (1. - v)),
                ((i + 1, j), u * (1. - v)),
                ((i, j + 1), (1. - u) * v),
                ((i + 1, j + 1), u * v),
            ];
            let added: f64 = corners.iter().filter_map(|(k, w)| raised.get(k).map(|[low, level]| w * (level - low))).sum();
            if added <= 0. {
                return;
            }
            let level: f64 = corners.iter().map(|(k, w)| w * raised.get(k).map_or_else(|| self.level(k.0, k.1), |r| r[1])).sum();
            if level > limit {
                let rest = js::max(0., 1. - (level - limit) / added);
                for (k, _) in corners {
                    if let Some([low, level]) = raised.get_mut(&k) {
                        *level = *low + (*level - *low) * rest;
                    }
                }
            }
        };
        let open = |o: &Course, a: f64, z: f64, hold: &mut dyn FnMut(f64, f64, f64)| {
            for d in upto(a, z, 4.).filter(|d| *d >= 0. && *d <= o.length && !o.tunnel(*d)) {
                let p = o.frame(d);
                let (left, right) = (outer_axis(o, d, -1.) - 5., outer_axis(o, d, 1.) + 5.);
                for x in [left, (left + right) / 2., right] {
                    let q = o.place(d, x * o.layout_sign(d), 0.);
                    hold(q.x, q.z, p.y - 1.);
                }
            }
        };
        for p in &portals {
            open(c, p - 160., p + 160., &mut hold);
        }
        for row in along(c) {
            for &[_, [u, v]] in &row.spans {
                open(&row.course, js::min(u, v), js::max(u, v), &mut hold);
            }
        }
        self.cut.extend(raised.into_iter().map(|(k, [_, level])| (k, level)));
    }
    /// 굴 어귀 앞의 열린 선로 위로 흙이 올라온 자리를 레일 밑까지 낮춘다. 격자가 64 m라, 굴 위의
    /// 언덕을 이은 비탈이 어귀 앞까지 내려와 레일을 덮는다(양원과 구리 사이의 망우터널은 3 m).
    /// 옹벽 사이처럼 땅이 이미 비워진 자리는 건드리지 않는다. 거기까지 낮추면 옹벽 뒤의 땅이 레일
    /// 밑까지 꺼져 벽이 들판 위에 선다(인천 2호선 독정, 아시아드경기장).
    fn clear_mouths(&mut self, c: &Course) {
        const FRONT: f64 = 160.;
        const BELOW: f64 = 1.5;
        /// 이보다 높은 옹벽의 뒤에서, 바깥 선로에서 이만큼 떨어진 땅은 갓돌보다 높지 않다. 벽의 바깥 면은 3.02 m다.
        const TALL: f64 = 3.;
        const BEHIND: f64 = 4.5;
        if c.closed_circuit() {
            return;
        }
        let mut spots = vec![];
        for p in portals(c) {
            for d in upto(p - FRONT, p + FRONT, 4.).filter(|d| *d >= 0. && *d <= c.length && !c.tunnel(*d)) {
                let y = c.frame(d).y - BELOW;
                let (left, right) = (outer_axis(c, d, -1.), outer_axis(c, d, 1.));
                // 옹벽의 안쪽 면은 바깥 선로에서 2.64 m다. 그 뒤의 땅은 벽에 가린다. 인천 2호선은 굽은
                // 어귀가 많아, 32 m 칸으로 비운 자리가 벽에 조금 못 미쳐도 열차 자리만 비었으면 된다.
                let reach = if cut_rise(c, d) <= SILL { 3. } else if slab_line(c) { 2. } else { 2.6 };
                // 굴 위에 남긴 언덕의 비탈이 어귀 앞의 벽을 넘지 않게 한다.
                let plain = !WEB_LOOK && own_sides(c, d).is_none() && walled_cut(c, d).is_none() && stone_cut(c, d).is_none() && !arex_west_at(c, d);
                if plain && cut_rise(c, d) > TALL {
                    let at = |x: f64| {
                        let q = c.place(d, x * c.layout_sign(d), 0.);
                        [q.x, q.z]
                    };
                    let [x, z] = at((left + right) / 2.);
                    if self.left_out(x, z) == Some(f64::INFINITY) {
                        for [x, z] in [left - BEHIND, right + BEHIND].map(at) {
                            if self.left_out(x, z).is_none() {
                                spots.push([x, z, c.frame(d).y + cut_rise(c, d)]);
                            }
                        }
                    }
                }
                for k in 0..=4 {
                    let across = |reach: f64| {
                        let q = c.place(d, mix(left - reach, right + reach, f64::from(k) / 4.) * c.layout_sign(d), 0.);
                        [q.x, q.z]
                    };
                    let [x, z] = across(reach);
                    match self.left_out(x, z) {
                        Some(rail) if self.road_base(x, z) - rail < MASKED => {}
                        // 굴 위의 언덕은 가려지는 높이까지만 낮춘다.
                        Some(rail) => spots.push([x, z, rail + MASKED - 0.3]),
                        None => {
                            let [x, z] = across(3.);
                            spots.push([x, z, y]);
                        }
                    }
                }
            }
        }
        // 옆 노선이 내려가기 시작하는 얕은 자리에는 아직 옹벽이 없어 땅을 비우지 않는다. 이 노선의
        // 높이로 고른 땅이 그 레일을 덮는다(왕십리 남쪽의 수인분당선).
        const SHALLOW: f64 = 3.;
        for row in along(c) {
            let o = &*row.course;
            for &[_, [u, v]] in &row.spans {
                for d in upto(js::min(u, v), js::max(u, v), 4.).filter(|d| !o.tunnel(*d) && cut_rise(o, *d) < SHALLOW) {
                    let y = o.frame(d).y - 0.85;
                    let (left, right) = (outer_axis(o, d, -1.) - 2., outer_axis(o, d, 1.) + 2.);
                    for k in 0..=4 {
                        let q = o.place(d, mix(left, right, f64::from(k) / 4.) * o.layout_sign(d), 0.);
                        if self.left_out(q.x, q.z) != Some(f64::INFINITY) {
                            spots.push([q.x, q.z, y]);
                        }
                    }
                }
            }
        }
        // 한 점을 낮추면 둘레의 다른 자리도 낮아진다. 남은 만큼만 거듭 낮춘다.
        for _ in 0..12 {
            for &[x, z, y] in &spots {
                let over = self.road_base(x, z) - y;
                if over <= 0.02 {
                    continue;
                }
                let (i, j) = ((x / 64.).floor(), (z / 64.).floor());
                let (u, v) = (x / 64. - i, z / 64. - j);
                let (i, j) = (i as i32, j as i32);
                let corners = [
                    ((i, j), (1. - u) * (1. - v)),
                    ((i + 1, j), u * (1. - v)),
                    ((i, j + 1), (1. - u) * v),
                    ((i + 1, j + 1), u * v),
                ];
                // 레일보다 높은 점만 낮춘다.
                let high: Vec<_> = corners.into_iter().filter(|(k, _)| self.level(k.0, k.1) > y).collect();
                let share: f64 = high.iter().map(|(_, w)| w * w).sum();
                for (k, w) in high {
                    let level = self.level(k.0, k.1);
                    self.cut.insert(k, js::max(y, level - over * w / share));
                }
            }
        }
    }
    /// `Ground::open`처럼 셰이더가 이 자리의 땅을 그리지 않는지. 그렇다면 가려지는
    /// 높이의 바탕인 레일의 높이. 32 m 칸의 두 삼각형에서 잰다.
    fn left_out(&self, x: f64, z: f64) -> Option<f64> {
        let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
        let (u, v) = (x / 32. - i, z / 32. - j);
        let node = |a: i32, b: i32| {
            let q = self.nodes.get(&(i as i32 + a, j as i32 + b));
            q.map_or([0., 0., -10.], |q| [q.x, q.y, q.inside])
        };
        let (corner, [k, r, s]) = if u + v <= 1. { (node(0, 0), [1. - u - v, u, v]) } else { (node(1, 1), [u + v - 1., 1. - v, 1. - u]) };
        let (right, bottom) = (node(1, 0), node(0, 1));
        let [across, rail, inside] = [0, 1, 2].map(|n| k * corner[n] + r * right[n] + s * bottom[n]);
        if inside <= 0. || across.abs() >= 6.4 {
            return None;
        }
        // 옹벽 사이는 어느 높이에서도 비어 있다.
        Some(if inside > SKY { f64::INFINITY } else { rail })
    }
    /// 두정 남쪽에서 상행은 하행에서 101 m까지 멀어지므로 하행을 따라 고른 땅이 상행까지 닿지 않는다. 상행과 그 사이를 지나는
    /// 본선의 둘레도 같은 비탈로 고른다.
    fn cut_far_road(&mut self, c: &Course) {
        let Some([from, to]) = crate::seoul::map::l1::decks_part(c).filter(|_| !WEB_LOOK) else { return };
        let mut spots = dujeong_flyover::spots(c);
        for d in upto(from, to, 24.) {
            let p = c.place(d, gap_at(c, d) * c.layout_sign(d), 0.);
            spots.push([p.x, p.y + c.beside(d), p.z]);
        }
        for [x, rail, z] in spots {
            let (i, j) = (js::round(x / 64.) as i32, js::round(z / 64.) as i32);
            for u in i - 2..=i + 2 {
                for v in j - 2..=j + 2 {
                    let r = js::hypot(&[x - u as f64 * 64., z - v as f64 * 64.]);
                    let level = self.level(u, v);
                    if r <= 130. && level > rail - 2. {
                        self.cut.insert((u, v), mix(rail - 2., level, smoothstep(66., 130., r)));
                    }
                }
            }
        }
    }
    // A line that lays its own way beside this one also stands between its own
    // retaining walls. Leave the same space open there as in its own scene.
    fn cut_beside(&mut self, c: &Course) {
        let own = along(c).iter().flat_map(|row| row.spans.iter().map(|[_, there]| (row.course.clone(), *there)));
        for (o, [u, v]) in own.chain(beside_trunks(c)) {
            let o = &*o;
            let portals = portals(o);
            let platform = |d: f64| o.stations.iter().any(|s| (s.d - d).abs() < s.half + 12.);
            let walled = |d: f64| d > 0. && d < o.length && cut_rise(o, d) > 0.8 && !platform(d) && walled_cut(o, d).is_none() && own_sides(o, d) != Some(Sides::Open);
            let (from, to) = (js::min(u, v), js::max(u, v));
            // The ends of a span lie at a tunnel mouth as often as not.
            for d in upto(from - 48., to + 48., 24.) {
                if o.tunnel(d) {
                    self.tunnel_clearance(o, d, &portals, &walled);
                } else if [-48., -24., 0., 24., 48.].iter().any(|e| walled(d + e)) {
                    self.cut_clearance(o, d, &portals, &walled);
                }
            }
        }
    }
    // The ramp of Line 1 towards Cheongnyangni beside the Jungang and Gyeongchun Lines.
    fn cut_ramp(&mut self, c: &Course) {
        // The express to Seoul Station leaves the trunk north of Namyeong, where Line 1 dives.
        let express = c.line.code == "K1S" && other_roads(c).any(|(i, _)| line_code(c, i) == Some("K1"));
        if !c.line.shared || !express && !["Kc", "Kf"].iter().any(|k| c.line.code.starts_with(k)) {
            return;
        }
        let Some(o) = c.track.others.as_ref().and_then(|o| o.courses().iter().find(|o| o.line.code == "K1")) else { return };
        let at = |name: &str| o.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
        let portals = portals(o);
        let [from, to] = if express {
            let (Some(seoul), Some(namyeong)) = (at("서울역"), at("남영")) else { return };
            let to = namyeong - PORTAL;
            let Some(mouth) = portals.iter().copied().filter(|p| (seoul..to).contains(p)).reduce(js::max) else { return };
            [mouth - 48., to]
        } else {
            let (Some(from), Some(to)) = (at("회기"), at("청량리")) else { return };
            [from + 200., to - 60.]
        };
        let before: HashMap<_, _> = self.nodes.iter().map(|(at, n)| (*at, n.range)).collect();
        for d in upto(from, to, 24.) {
            if o.tunnel(d) {
                self.tunnel_clearance(o, d, &portals, &|_| true);
            } else {
                self.cut_clearance(o, d, &portals, &|_| true);
            }
        }
        // The bore behind the mouth is not built in the scene of these lines, so the ground over it stays
        // whole. The mask leaves alone what lies this far above its level.
        const DEEP: f64 = 100.;
        for (at, node) in &mut self.nodes {
            if (0. ..SKY).contains(&node.inside) && before.get(at) != Some(&node.range) {
                node.y -= DEEP;
            }
        }
    }
    /// 금천구청 남쪽에서 두 본선 사이를 내려가는 시흥연결선. 땅은 1호선의 레일을 따라 골라져 있어 그 비탈을 덮는다. 두 옹벽
    /// 사이만 비우고, 굴은 짓지 않으므로 어귀 뒤의 땅은 그대로 둔다.
    fn cut_link(&mut self, c: &Course) {
        // 가려지는 높이에서 이만큼 벗어난 땅은 비우지 않는다.
        const DEEP: f64 = 100.;
        let path = link_trough(c);
        for (k, spot) in path.iter().enumerate() {
            let p = &spot.middle;
            let (centre, scale) = on_ground(p, 1., (0., 6.4 / spot.half));
            let (i, j) = (js::round(p.x / 32.) as i32, js::round(p.z / 32.) as i32);
            for u in i - 4..=i + 4 {
                for v in j - 4..=j + 4 {
                    let (dx, dz) = (u as f64 * 32. - p.x, v as f64 * 32. - p.z);
                    let range = dx * dx + dz * dz;
                    if range > 112. * 112. || self.nodes.get(&(u, v)).is_some_and(|n| range >= n.range) {
                        continue;
                    }
                    // 어귀까지 남은 거리. 어귀에서 `SKY`를 지나야 구멍이 머리벽에서 끝난다.
                    let left = spot.ahead - (dx * p.dx + dz * p.dz) * c.dir;
                    let before = k == path.len() - 1 && left > spot.ahead;
                    let (inside, y) = if range > 64. * 64. || before {
                        (-10., p.y)
                    } else if left > 0. {
                        (SKY + js::max(0.01, js::min(1., left / 32.)), p.y)
                    } else {
                        (SKY - js::max(0.01, js::min(1., -left / 32.)), p.y - DEEP)
                    };
                    let x = (dz * p.dx - dx * p.dz - centre) * scale;
                    self.nodes.insert((u, v), TunnelNode { range, x, y, inside });
                }
            }
        }
    }
    // The walls and the bore of the road that dives under the Gyeongbu Line south of
    // Byeongjeom stand in a trench of their own width.
    fn cut_dive(&mut self, c: &Course) {
        const HALF: f64 = 2.9;
        let path = trench(c);
        for (k, p) in path.iter().enumerate() {
            let (centre, scale) = on_ground(p, 1., (0., 6.4 / HALF));
            let (i, j) = (js::round(p.x / 32.) as i32, js::round(p.z / 32.) as i32);
            for u in i - 4..=i + 4 {
                for v in j - 4..=j + 4 {
                    let (dx, dz) = (u as f64 * 32. - p.x, v as f64 * 32. - p.z);
                    let range = dx * dx + dz * dz;
                    if range > 112. * 112. || self.nodes.get(&(u, v)).is_some_and(|n| range >= n.range) {
                        continue;
                    }
                    let ahead = dx * p.dx + dz * p.dz;
                    // Past both ends the bed of the road covers what stays open.
                    let past = k == 0 && ahead < 0. || k == path.len() - 1 && ahead > 0.;
                    let inside = if range > 64. * 64. || past { -10. } else { SKY + 1. };
                    let x = (dz * p.dx - dx * p.dz - centre) * scale;
                    self.nodes.insert((u, v), TunnelNode { range, x, y: p.y, inside });
                }
            }
        }
    }
    // Estimated depths leave some bores above the ground where a valley is too
    // short for the ruling grade. Bank earth over them, clear of the mouths.
    fn cover_tunnels(&mut self, c: &Course, [from, to]: [f64; 2], water: &dyn Fn(f64, f64) -> bool) {
        let portals = portals(c);
        let mut nodes: HashMap<(i32, i32), (f64, f64)> = HashMap::new();
        let Proportions { roof, tube_r, cy, .. } = proportions(c);
        let beds = upto(0., to, 16.).filter(|d| *d >= from && !past_bay(c, *d)).flat_map(|d| lone_beds(c, d).into_iter().map(move |own| (d, own)));
        for (d, own) in beds {
            let (p, tunnel) = (on_bed(c, d, own), c.tunnel(d));
            let side = if tunnel && own.is_none() { 1.93 * c.layout_sign(d) } else { 0. };
            let (x, z) = (p.x - p.dz * p.onto(side), p.z + p.dx * p.onto(side));
            let covered = tunnel && !portals.iter().any(|q| (q - d).abs() < 36.);
            let level = if covered {
                p.y + (if is_tube(c, d) { tube_r + cy + 0.3 } else { roof + 0.4 }) + 1.8
            } else {
                f64::NEG_INFINITY
            };
            let (i, j) = (js::round(x / 64.) as i32, js::round(z / 64.) as i32);
            for u in i - 3..=i + 3 {
                for v in j - 3..=j + 3 {
                    let range = js::hypot(&[u as f64 * 64. - x, v as f64 * 64. - z]);
                    if range < 160. && nodes.get(&(u, v)).is_none_or(|n| range < n.0) {
                        nodes.insert((u, v), (range, level));
                    }
                }
            }
        }
        for ((i, j), (range, level)) in nodes {
            let low = self.level(i, j);
            if level <= low || water(i as f64 * 64., j as f64 * 64.) {
                continue;
            }
            self.cut.insert((i, j), mix(level, low, smoothstep(92., 160., range)));
        }
    }
    // The station building in the DEM spans the entire rail fan. Level
    // the underlying ground across both sides, including the shuttle stub.
    fn level_yeongdeungpo(&mut self, c: &Course) {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == "139").filter(|_| c.line.code.starts_with("K1")) else {
            return;
        };
        let base = c.frame(st.d).y - 0.7;
        for i in -106..=-89 {
            for j in 81..=94 {
                let (u, v) = (i as f64 * 64. + 6249.294, j as f64 * 64. - 5577.896);
                let (t, q) = (-0.89299 * u + 0.45008 * v, -0.45008 * u - 0.89299 * v);
                let r = (q + 31. + js::max(0., -t - 216.) * 0.33).abs();
                let edge = js::max(smoothstep(410., 503., t.abs()), smoothstep(130., 190., r));
                if edge < 1. {
                    self.flat.insert((i, j));
                    self.cut.insert((i, j), mix(base, self.level(i, j), edge));
                }
            }
        }
    }
    /// 거친 높이 자료는 안양역 서쪽 상가의 지붕을 땅으로 재어, 28 m인 역 앞에서 100 m 안에 40 m까지 솟는다. 그 비탈을
    /// 오르느라 역 앞의 차도가 광장보다 2 m 넘게 높았다. 로터리 둘레를 광장 높이로 고르고 멀어지며 되돌린다. 상가가
    /// 평평하다는 것과 2%의 오르막은 어림이다. 선로 가까이는 그대로 둔다.
    fn level_anyang(&mut self, c: &Course) {
        const SQUARE: [f64; 2] = [-4925., 18302.];
        const LEVEL: f64 = 30.;
        if !c.line.code.starts_with("K1") || !c.stations.iter().any(|s| &*s.stop.name == "안양") {
            return;
        }
        for i in -84..=-70 {
            for j in 279..=293 {
                let (x, z) = (i as f64 * 64., j as f64 * 64.);
                let away = js::hypot(&[x - SQUARE[0], z - SQUARE[1]]);
                if away < 448. {
                    self.flat.insert((i, j));
                }
                // 45 m 안에 선로가 있는 점.
                let beside = project(c, x, z).is_some();
                let (level, top) = (self.level(i, j), LEVEL + 0.02 * js::max(0., away - 64.));
                if level > top && away < 448. && !beside {
                    self.cut.insert((i, j), mix(top, level, smoothstep(256., 448., away)));
                }
            }
        }
    }
    /// 거친 높이 자료는 신도림과 구로 사이 공원로 네거리의 동쪽 아파트(높이 60~76 m)를 땅으로 재어 32~40 m까지 솟는다. 공표한
    /// 땅은 신도림 13 m, 구로 20 m이고 둘레의 자료도 12~17 m다. 네거리의 길이 그 비탈에 얹혀 땅에서 12 m까지 떴다. 언덕을
    /// 두 역의 공표 높이를 네거리까지 이은 값으로 고르고 멀어지며 되돌린다. 아파트를 땅으로 쟀다는 것, 2%의 오르막, 가운데와
    /// 반지름은 어림이다. 높이는 올리지 않는다. 400 m 옆을 지나는 2호선과 신정지선의 장면에서도 같은 땅을 본다.
    fn level_gongwon(&mut self, c: &Course) {
        const HILL: [f64; 2] = [-7968., 6720.];
        const LEVEL: f64 = 16.3;
        // 측선이 지나는 칸의 꼭짓점. 고르면 측선이 0.1 m 내려앉으므로 그대로 둔다. (-124, 104)도 그런 칸에 있지만 고른다. 거기의
        // 측선은 본선에서 20 m 안이라 본선의 높이를 따르고, 남기면 고른 땅 가운데 16 m 높이의 봉우리가 아파트 밑에 선다(셈).
        // 2호선의 장면은 1호선 둘레를 파지 않아, 남기면 두 점이 28~29 m로 솟는다. 거기서는 둘도 고른다.
        const KEPT: [(i32, i32); 2] = [(-128, 107), (-127, 106)];
        let first = c.line.code.starts_with("K1");
        let near = first || matches!(&*c.line.code, "K2" | "K2D");
        if WEB_LOOK || !near || !c.stations.iter().any(|s| &*s.stop.name == "신도림") {
            return;
        }
        for i in -130..=-119 {
            for j in 100..=110 {
                let away = js::hypot(&[i as f64 * 64. - HILL[0], j as f64 * 64. - HILL[1]]);
                if away < 320. {
                    self.flat.insert((i, j));
                }
                let (level, top) = (self.level(i, j), LEVEL + 0.02 * js::max(0., away - 64.));
                if level > top && away < 320. && !(first && KEPT.contains(&(i, j))) {
                    self.cut.insert((i, j), mix(top, level, smoothstep(192., 320., away)));
                }
            }
        }
    }
    /// 거친 높이 자료는 서울역 지상 구내의 서쪽 유치선(x -725~-640)을 28~31 m의 언덕으로, 그 옆의 1호선 어귀를 판 자리는
    /// 20 m까지 낮게 둔다. 그 사이에 놓인 측선이 80‰로 기울고 갈래가 0.22 m 어긋났다. 구내는 평평하므로 땅을 옆 본선의
    /// 레일 밑 0.85 m(용산 구내와 같은 값)로 고른다. 북쪽(z 1490 너머)으로는 2%, 서쪽(x -712 너머)으로는 4%로 올라 표고에
    /// 닿는다. 범위와 두 비탈은 추정이다. 표고보다 높이지 않는다.
    fn level_seoul_yard(&mut self, c: &Course) {
        let Some(([_, end], [_, dz], _)) = north_end(c).filter(|_| !WEB_LOOK) else { return };
        for j in 20..=29 {
            let z = j as f64 * 64.;
            let Some(rail) = north_end_level(c, (z - end) / dz) else { continue };
            let base = rail - 0.85;
            for i in -12..=-10 {
                let top = base + 0.02 * js::max(0., 1490. - z) + 0.04 * js::max(0., -712. - i as f64 * 64.);
                let mut level = js::min(self.level(i, j), top);
                // 본선 바로 옆의 점은 어귀를 파며 함께 낮아졌다. 돋우지 않으면 고른 측선이 높은 벽 위에 선다.
                if i == -10 && j >= 23 {
                    level = js::max(level, js::min(base, self.raw(i, j)));
                }
                self.flat.insert((i, j));
                self.cut.insert((i, j), level);
            }
        }
    }
    /// 거친 높이 자료는 서울역 앞 한강대로와 그 동쪽을 56~85 m로 재지만, 서울교통공사가 공표한 땅은 1호선 역이 29.69 m, 4호선 역이
    /// 27.26 m다. 높은 건물의 지붕이 땅으로 섞인 것으로 본다(추정). 그 땅에 얹힌 대로는 옆 골목 한 점의 한도까지 눌려 50~56 m에
    /// 놓였고, 그 한 점이 조금 다르면 장면마다 대로와 땅이 2 m씩 달랐다. 대로를 두 역의 공표 높이로 고르고 멀어지며 되돌린다.
    /// 축과 반지름, 2%의 오르막은 추정이다. 높이는 올리지 않고, 굴을 덮은 흙보다 낮추지 않는다. 서쪽의 구내는 그대로 둔다.
    /// 땅 밑으로 서울역을 지나는 노선에서도 하늘이나 출구에서 보면 이 땅이 보이므로, 서울역이 있는 노선은 모두 고른다.
    fn level_seoul_square(&mut self, c: &Course) {
        /// 대로의 축(x)과 고르는 두 끝(z).
        const ROAD: f64 = -463.;
        const ENDS: [f64; 2] = [1030., 1490.];
        /// 두 역의 자리(z)와 공표한 땅의 높이.
        const PUBLISHED: [[f64; 2]; 2] = [[1240., 29.69], [1490., 27.26]];
        const NEAR: f64 = 128.;
        const FAR: f64 = 352.;
        /// 굴이 이만큼 가까운 점은 그 위의 흙을 남긴다. `cover_tunnels`와 같다.
        const OVER: f64 = 160.;
        let Some(st) = c.stations.iter().find(|s| &*s.stop.name == "서울역").filter(|_| !WEB_LOOK) else { return };
        let Proportions { roof, tube_r, cy, .. } = proportions(c);
        let soil = |d: f64| (if is_tube(c, d) { tube_r + cy + 0.3 } else { roof + 0.4 }) + 1.8;
        let run = (-60..=60).map(|k| st.d + f64::from(k) * 16.).filter(|d| (0. ..=c.length).contains(d) && c.tunnel(*d));
        let bore: Vec<[f64; 3]> = run.map(|d| (c.frame(d), soil(d))).map(|(p, soil)| [p.x, p.z, p.y + soil]).collect();
        let [[from, high], [to, low]] = PUBLISHED;
        for i in -8..=-2 {
            for j in 11..=28 {
                let (x, z) = (f64::from(i) * 64., f64::from(j) * 64.);
                let away = js::hypot(&[x - ROAD, z - js::max(ENDS[0], js::min(ENDS[1], z))]);
                if away >= FAR {
                    continue;
                }
                self.flat.insert((i, j));
                let base = mix(high, low, js::max(0., js::min(1., (z - from) / (to - from))));
                let (level, top) = (self.level(i, j), base + 0.02 * js::max(0., away - 64.));
                let over = bore.iter().filter(|p| js::hypot(&[p[0] - x, p[1] - z]) < OVER).map(|p| p[2]);
                let cover = js::min(level, over.fold(f64::NEG_INFINITY, f64::max));
                if level > top {
                    self.cut.insert((i, j), js::max(cover, mix(top, level, smoothstep(NEAR, FAR, away))));
                }
            }
        }
    }
    /// 거친 높이 자료는 2호선 건대입구의 동쪽 네거리를 약 21 m, 그 남쪽을 32 m로 재지만, 서울교통공사가 공표한 땅은 2호선
    /// 역이 11.14 m, 7호선 역이 13.4 m다. 고가 밑만 공표 높이로 파여 130 m 밖까지 17%의 비탈이 생겼고, 7%로밖에
    /// 내려오지 못한 능동로가 네거리에서 땅보다 3 m 높았다. 네거리 둘레를 공표 높이로 고르고 멀어지며 되돌린다. 2%의
    /// 오르막과 반지름은 안양처럼 잡은 어림이다. 높이는 올리지 않는다. 땅 밑을 지나는 7호선의 장면은 고르지 않는다. 그대로
    /// 고르면 역에서 자양 쪽으로 120~440 m의 굴 지붕이 땅 위로 최대 3.9 m 드러나고, 굴을 다시 덮어도 땅이 레일에서 8.1 m라
    /// 대합실이 들어갈 높이가 모자란다(셈).
    fn level_konkuk(&mut self, c: &Course) {
        const CROSSROADS: [f64; 2] = [8189.5, 2894.6];
        const LEVEL: f64 = 11.14;
        if WEB_LOOK || c.line.code != "K2" {
            return;
        }
        for i in 120..=135 {
            for j in 38..=53 {
                let away = js::hypot(&[i as f64 * 64. - CROSSROADS[0], j as f64 * 64. - CROSSROADS[1]]);
                if away < 448. {
                    self.flat.insert((i, j));
                }
                let (level, top) = (self.level(i, j), LEVEL + 0.02 * js::max(0., away - 64.));
                if level > top && away < 448. {
                    self.cut.insert((i, j), mix(top, level, smoothstep(256., 448., away)));
                }
            }
        }
    }
    // Keep the hill intact beyond the mouth. Only mask fragments that
    // intrude into the tunnel, for both textured and plain ground materials.
    // Signed offsets interpolate over the same triangles as the surface.
    fn tunnel_clearance(&mut self, c: &Course, d: f64, portals: &[f64], walled: &dyn Fn(f64) -> bool) {
        for own in lone_beds(c, d) {
            self.bore_clearance(c, d, portals, walled, own);
        }
    }
    fn bore_clearance(&mut self, c: &Course, d: f64, portals: &[f64], walled: &dyn Fn(f64) -> bool, own: Option<f64>) {
        let p = on_bed(c, d, own);
        // 두 선로 사이의 꼭짓점은 어느 쪽에서 재도 부호가 같아야, 그 사이에서 0을 지나 구멍이 나지 않는다.
        let facing = if own.is_some_and(|x| x != 0.) { -1. } else { 1. };
        let (i, j) = (js::round(p.x / 32.) as i32, js::round(p.z / 32.) as i32);
        // The mask is 12.8 m wide and ends 7.32 m above the rails. Fit it to the
        // bore, or daylight shows through the ground around a narrow one and
        // the ground lies on the outer tracks of a wide one.
        let Proportions { side, tube_r, cy, .. } = proportions(c);
        let tube = is_tube(c, d);
        let centre = if tube { 0. } else { gap_at(c, d) / 2. };
        // At Chowol the ground falls below the platforms before the exit.
        let st = c.nearest(d);
        let chowol = c.line.code == "Kh" && js::abs(d - st.d) <= st.half + 3.;
        let platforms = if chowol { st.edge + js::or(st.width.unwrap_or(0.), 5.3) + 0.4 } else { 0. };
        let scale = 6.4 / if tube { tube_r * 0.8 } else { centre + js::max(platforms, side + 0.2 - js::min(0., siding_at(c, d))) };
        // 산을 뚫은 말굽 굴은 벽이 더 멀다. 좁게 뚫으면 벽 안쪽으로 땅이 비스듬히 비친다.
        let scale = if !tube && mountain_section(c, d) { js::min(scale, 6.4 / (centre + mountain_tunnel::EDGE + 0.25)) } else { scale };
        let drop = if tube { 7.22 - tube_r - cy } else { 0. };
        for u in i - 2..=i + 2 {
            for v in j - 2..=j + 2 {
                let (dx, dz) = (u as f64 * 32. - p.x, v as f64 * 32. - p.z);
                let range = dx * dx + dz * dz;
                if range > 64. * 64. || self.nodes.get(&(u, v)).is_some_and(|n| range >= n.range) {
                    continue;
                }
                let s = d + dx * p.dx + dz * p.dz;
                // Fall through zero at the headwall, wherever it is between the vertices.
                let inside = inside(c, s, portals, walled);
                // The space between the walls keeps its width up to the headwall. Behind
                // a deep mouth nothing shows of a hole wider than the bore.
                let cut = inside > SKY || inside > 1. && cut_rise(c, s) > 8.;
                let (centre, scale, drop) = if cut {
                    let (centre, scale) = opening(c, d, own);
                    (centre, scale, 0.)
                } else {
                    (centre, scale, drop)
                };
                let (centre, scale) = on_ground(&p, c.layout_sign(d), (centre, scale));
                let x = ((dz * p.dx - dx * p.dz) * c.layout_sign(d) - centre) * scale * facing;
                self.nodes.insert((u, v), TunnelNode { range, x, y: c.frame(s).y - drop, inside });
            }
        }
    }
    // The same mask between the walls of an open cut.
    fn cut_clearance(&mut self, c: &Course, d: f64, portals: &[f64], walled: &dyn Fn(f64) -> bool) {
        for own in lone_beds(c, d) {
            self.bed_clearance(c, d, portals, walled, own);
        }
    }
    fn bed_clearance(&mut self, c: &Course, d: f64, portals: &[f64], walled: &dyn Fn(f64) -> bool, own: Option<f64>) {
        let p = on_bed(c, d, own);
        // 두 선로 사이의 꼭짓점은 어느 쪽에서 재도 부호가 같아야, 그 사이에서 0을 지나 구멍이 나지 않는다.
        let facing = if own.is_some_and(|x| x != 0.) { -1. } else { 1. };
        let (i, j) = (js::round(p.x / 32.) as i32, js::round(p.z / 32.) as i32);
        let (centre, scale) = on_ground(&p, c.layout_sign(d), opening(c, d, own));
        // Vertices past 64 m are closed. They still carry the offset and the rail level,
        // or the opening would widen towards them where the walls end.
        for u in i - 4..=i + 4 {
            for v in j - 4..=j + 4 {
                let (dx, dz) = (u as f64 * 32. - p.x, v as f64 * 32. - p.z);
                let range = dx * dx + dz * dz;
                if range > 112. * 112. || self.nodes.get(&(u, v)).is_some_and(|n| range >= n.range) {
                    continue;
                }
                let s = d + dx * p.dx + dz * p.dz;
                let x = ((dz * p.dx - dx * p.dz) * c.layout_sign(d) - centre) * scale * facing;
                let inside = if range > 64. * 64. {
                    SHUT
                } else if c.tunnel(s) {
                    inside(c, s, portals, walled)
                } else {
                    SKY + js::max(0.01, js::min(1., js::min_of(portals.iter().map(|p| (p - s).abs() / 32.))))
                };
                self.nodes.insert((u, v), TunnelNode { range, x, y: c.frame(s).y, inside });
            }
        }
    }
}
/// 구멍의 가장자리가 놓일 점. 그 점을 담은 땅 삼각형의 꼭짓점과 그 몫, 움직여도 되는가.
struct Foot {
    near: [((i32, i32), f64, bool); 3],
    /// 거기서 나와야 할 값과 1 m의 값.
    x: f64,
    scale: f64,
    /// 맞추기 전에 벽에 못 미친 거리와, 옹벽 앞으로 드러나지 않는 가장 먼 거리.
    first: f64,
    front: f64,
}
impl Foot {
    /// 구멍이 그 점에 못 미치면 +이고, 벽 뒤로 넘으면 -이다(m).
    fn short(&self, nodes: &TerrainNodes) -> f64 {
        let now: f64 = self.near.iter().map(|(at, part, _)| nodes[at].x * part).sum();
        (now - self.x) * js::sign(self.x) / self.scale
    }
}
impl Heights {
    /// 벽 사이의 구멍을 옹벽에 맞춘다. 꼭짓점은 24 m마다의 단면 가운데 가까운 것의 폭을 따르므로, 두 선로의 간격이 바뀌는 곳에서는
    /// 폭이 다른 꼭짓점 사이를 셰이더가 곧게 이어 가장자리가 옹벽 앞으로 1 m 가까이 들어오고, 그 크기가 단면이 놓인 자리에 따라
    /// 바뀐다. 폭을 넉넉히 잡으면 그만큼 벽 뒤가 파인다. 그래서 4 m마다 가장자리가 놓일 점을 정하고, 그 점을 담은 삼각형의 세
    /// 꼭짓점을 번갈아 고친다. 구멍의 끝에서는 닫힌 꼭짓점도 가장자리를 함께 정하므로 같이 고친다. 끝으로, 고치기 전보다 나빠져
    /// 눈에 띄는 점이 없을 때까지 그 둘레를 처음 값 쪽으로 물린다.
    /// `given`은 이 노선이 비우기 전부터 있던 꼭짓점과 그 거리다. 그것과 굴 안의 꼭짓점은 두고 잰다.
    fn fit_to_walls(&mut self, c: &Course, given: &HashMap<(i32, i32), f64>) {
        /// 가장자리가 놓일 점에서 선로 쪽과 바깥쪽으로 이만큼은 벗어나도 된다.
        const LOOSE: [f64; 2] = [0.2, 0.3];
        const ROUNDS: usize = 8;
        /// 벽 뒤가 이보다 더 비면 도랑으로 보인다. 추정.
        const BEHIND: f64 = 0.6;
        /// 처음 값으로 조금씩 물리는 횟수. 그 뒤로는 한 번에 되돌리므로 언젠가 끝난다.
        const GENTLY: usize = 20;
        let node = |x: f64| js::round(x / 32.) as i32;
        // 두 선로를 따로 비우는 곳의 꼭짓점은 한 선로에서 잰 값이다. 단면에서 64 m 안의 것을 둔다.
        let mut apart: HashSet<(i32, i32)> = HashSet::new();
        let mut feet: Vec<Foot> = vec![];
        let mut moved: Vec<bool> = vec![];
        let open: Vec<f64> = upto(0., c.length, 4.)
            .filter(|d| {
                let p = c.frame(*d);
                !c.tunnel(*d) && self.nodes.contains_key(&(node(p.x), node(p.z)))
            })
            .collect();
        for &d in open.iter().filter(|d| crate::seoul::map::own_decks(c, **d)) {
            let p = c.frame(d);
            let (i, j) = (node(p.x), node(p.z));
            apart.extend((i - 2..=i + 2).flat_map(|u| (j - 2..=j + 2).map(move |v| (u, v))));
        }
        let mine = |at: &(i32, i32)| {
            let own = |n: &TunnelNode| (n.inside > SKY || n.inside == SHUT) && given.get(at) != Some(&n.range);
            self.nodes.get(at).is_some_and(own) && !apart.contains(at)
        };
        for &d in open.iter().filter(|d| !crate::seoul::map::own_decks(c, **d)) {
            let (p, sign) = (c.frame(d), c.layout_sign(d));
            let (centre, scale) = on_ground(&p, sign, opening(c, d, None));
            let shifted = [-32., 0., 32.].into_iter().any(|e| c.frame(d + e).warp.moves());
            for x in [-6.4, 6.4] {
                let across = (centre + x / scale) * sign;
                let (u, v) = ((p.x - p.dz * across) / 32., (p.z + p.dx * across) / 32.);
                let (i, j) = (u.floor() as i32, v.floor() as i32);
                let (u, v) = (u - u.floor(), v - v.floor());
                // 땅의 삼각형은 (i+1, j)와 (i, j+1)을 잇는 금에서 갈린다.
                let near = if u + v <= 1. {
                    [((i, j), 1. - u - v), ((i + 1, j), u), ((i, j + 1), v)]
                } else {
                    [((i + 1, j + 1), u + v - 1.), ((i + 1, j), 1. - v), ((i, j + 1), 1. - u)]
                };
                let near = near.map(|(at, part)| (at, part, mine(&at)));
                // 구멍이 이 점까지 이어지는가. 셰이더는 이 값이 0을 넘는 곳만 비운다.
                let inside: Option<f64> = near.iter().map(|(at, part, _)| Some(self.nodes.get(at)?.inside * part)).sum();
                if !near.iter().any(|n| n.2) || inside.is_none_or(|inside| inside <= 0.) {
                    continue;
                }
                // 옹벽의 앞면은 이 점에서 0.38 m, 인천 2호선은 0.58 m 안쪽이다. 표의 벽은 이 점이 벽의 가운데다.
                let front = if slab_line(c) {
                    0.55
                } else if holding(c, d, js::sign(x)).is_some() {
                    LOOSE[0]
                } else {
                    0.35
                };
                let foot = Foot { near, x, scale, first: 0., front };
                let first = foot.short(&self.nodes);
                // 움직일 꼭짓점의 몫이 작으면 조금 고치려고 그 값을 크게 바꾸게 된다.
                moved.push(shifted && near.iter().filter(|n| n.2).map(|n| n.1).sum::<f64>() >= 0.5);
                feet.push(Foot { first, ..foot });
            }
        }
        let free = feet.iter().flat_map(|f| &f.near).filter(|n| n.2);
        let start: HashMap<(i32, i32), f64> = free.map(|n| (n.0, self.nodes[&n.0].x)).collect();
        for round in 0..ROUNDS {
            for k in 0..feet.len() {
                let k = if round % 2 == 0 { k } else { feet.len() - 1 - k };
                let foot = &feet[k];
                let short = foot.short(&self.nodes);
                let over = short - short.clamp(-LOOSE[1], LOOSE[0]);
                if !moved[k] || over == 0. {
                    continue;
                }
                let whole: f64 = foot.near.iter().filter(|n| n.2).map(|n| n.1 * n.1).sum();
                for (at, part, _) in foot.near.iter().filter(|n| n.2) {
                    if let Some(node) = self.nodes.get_mut(at) {
                        node.x -= js::sign(foot.x) * over * foot.scale * part / whole;
                    }
                }
            }
        }
        for round in 0.. {
            let mut back = false;
            for foot in &feet {
                let short = foot.short(&self.nodes);
                let limit = if short > 0. { js::max(foot.front, foot.first) } else { js::min(-BEHIND, foot.first) };
                if (short - limit) * js::sign(short) <= 0.01 {
                    continue;
                }
                let keep = if round < GENTLY { 0.98 * (limit - foot.first) / (short - foot.first) } else { 0. };
                for (at, _, _) in foot.near.iter().filter(|n| n.2) {
                    let Some(node) = self.nodes.get_mut(at) else { continue };
                    if node.x != start[at] {
                        node.x = start[at] + (node.x - start[at]) * keep;
                        back = true;
                    }
                }
            }
            if !back {
                break;
            }
        }
    }
}
// Between retaining walls the space in front of a headwall is open as well,
// so there it is `SKY` that the value falls through.
fn inside(c: &Course, s: f64, portals: &[f64], walled: &dyn Fn(f64) -> bool) -> f64 {
    let near = portals.iter().fold(f64::INFINITY, |p, &q| if (q - s).abs() < (p - s).abs() { q } else { p });
    let mouth = js::min(1., (near - s).abs() / 32.);
    if !c.tunnel(s) {
        return if walled(s) { SKY + mouth } else { -mouth };
    }
    if mouth < 1. && walled(near + if near < s { -4. } else { 4. }) { SKY - mouth } else { mouth }
}

/// `RoadGrade::cut`: the surface at a 32 m vertex, lowered or filled up under the roads.
pub type Carve = dyn Fn(f64, f64, f64) -> f64 + Send + Sync;
/// Vertices of a 1024 m square.
type Block = Box<[OnceLock<f64>; 1024]>;

/// The drawn surface. The road profile is solved against the original
/// railway cut; the excavated 32 m mesh is sampled once per vertex,
/// including shared tile edges.
pub struct Ground {
    course: Arc<Course>,
    heights: Arc<Heights>,
    water: Arc<SeoulWater>,
    carve: Arc<Carve>,
    /// For every tile of the raster and one around it.
    blocks: KeyMap<(i32, i32), OnceLock<Block>>,
    /// Holes for the stairs down from the platforms.
    pits: Vec<Pit>,
    /// Holes for the stairs down from the street, by the tile of their middle.
    // 파내는 차례에 따라 땅의 삼각형이 달라지므로 칸의 순서대로 훑는다.
    wells: BTreeMap<Key, Vec<Pit>>,
    /// `wells`의 칸마다 앞에서부터 이만큼은 지하차도와 그리로 내려가는 길의 구멍이다. 나머지는 역의 출구다.
    ramps: BTreeMap<Key, usize>,
    /// `pits`와 `wells`의 구멍이 걸치는 칸. 구멍에서 먼 점은 구멍을 하나씩 살피지 않는다.
    holes: KeyMap<Key, ()>,
    /// 땅을 오려 내고 따로 놓는 냇물.
    pub streams: Streams,
}
/// Tiles of `Ground::wells`.
const WELL_TILE: f64 = 64.;
/// `Ground::holes`의 칸(m). 한 칸은 8바이트다.
fn hole_tile(v: f64) -> i32 {
    (v / 32.).floor() as i32
}
/// 노선에서 이만큼 안에 있는 출구에만 계단 구멍을 낸다(m). 열차 둘레의 거리는 750 m까지만 그리므로 걸어서 멀리 나간
/// 사람도 보게 넉넉히 잡은 값이다.
const WELLS_REACH: f64 = 2000.;
impl Ground {
    pub fn new(course: &Arc<Course>, heights: &Arc<Heights>, water: &Arc<SeoulWater>, carve: Arc<Carve>) -> Self {
        let around = |&(i, j): &Key| (i * 4 - 1..=i * 4 + 4).flat_map(move |u| (j * 4 - 1..=j * 4 + 4).map(move |v| (u, v)));
        let blocks = heights.raster.keys().flat_map(around).map(|k| (k, OnceLock::new())).collect();
        let mut out = Self { course: course.clone(), heights: heights.clone(), water: water.clone(), carve, blocks, pits: vec![], wells: BTreeMap::new(), ramps: BTreeMap::new(), holes: KeyMap::default(), streams: Streams::default() };
        let mut holes = pits(course, |x, z| out.ground(x, z));
        holes.extend(mouth_pits(course, &portals(course), |x, z| out.ground(x, z)));
        holes.iter().for_each(|pit| out.mark_hole(pit.corners()));
        out.pits = holes;
        out
    }
    /// `Pit::holds`가 참인 점에서 보면 네 변이 모두 같은 쪽으로 돌아 그 점을 한 바퀴 감싼다. 그래서 그런 점은 네 모서리를
    /// 두른 네모 안에만 있다. 1 m는 반올림의 몫이다.
    fn mark_hole(&mut self, corners: [[f64; 2]; 4]) {
        let [across, along] = [0, 1].map(|k| {
            let (low, high) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
            hole_tile(low - 1.)..=hole_tile(high + 1.)
        });
        for i in across {
            self.holes.extend(along.clone().map(|j| ((i, j), ())));
        }
    }
    /// 이 점에 계단이나 열차를 위해 판 구멍이 있는가.
    fn in_hole(&self, x: f64, z: f64) -> bool {
        self.holes.contains_key(&(hole_tile(x), hole_tile(z))) && (self.pits.iter().any(|pit| pit.holds(x, z)) || self.in_well(x, z))
    }
    fn add_well(&mut self, corners: [[f64; 2]; 4]) {
        self.mark_hole(corners);
        let middle = [0, 1].map(|k| (corners.iter().map(|p| p[k]).sum::<f64>() / 4. / WELL_TILE).floor() as i32);
        self.wells.entry((middle[0], middle[1])).or_default().push(Pit::over(corners));
    }
    /// 지하차도의 구멍을 넣는다. 출구의 구멍보다 먼저 부른다.
    fn add_ramps(&mut self, ramps: Vec<[[f64; 2]; 4]>) {
        ramps.into_iter().for_each(|corners| self.add_well(corners));
        self.ramps = self.wells.iter().map(|(k, l)| (*k, l.len())).collect();
    }
    fn in_well(&self, x: f64, z: f64) -> bool {
        self.holds_any(x, z, |_, list| list)
    }
    /// 지하차도와 그리로 내려가는 길의 구멍 위인가.
    fn on_ramp(&self, x: f64, z: f64) -> bool {
        !self.ramps.is_empty() && self.holds_any(x, z, |k, list| &list[..self.ramps.get(&k).map_or(0, |n| *n)])
    }
    /// 둘레의 칸에서 `of`가 고른 구멍 가운데 이 자리를 품는 것이 있는가.
    fn holds_any<'a>(&'a self, x: f64, z: f64, of: impl Fn(Key, &'a [Pit]) -> &'a [Pit]) -> bool {
        let (i, j) = ((x / WELL_TILE).floor() as i32, (z / WELL_TILE).floor() as i32);
        !self.wells.is_empty()
            && (i - 1..=i + 1).any(|i| (j - 1..=j + 1).any(|j| self.wells.get(&(i, j)).is_some_and(|l| of((i, j), l).iter().any(|pit| pit.holds(x, z)))))
    }
    fn node(&self, i: i32, j: i32) -> f64 {
        let sample = || {
            let (x, z) = (i as f64 * 32., j as f64 * 32.);
            let bed = self.water.river_bed(&self.course, x, z, self.heights.road_base(x, z));
            (self.carve)(x, z, oksu_ground(&self.course, x, z, bed))
        };
        let Some(block) = self.blocks.get(&(i >> 5, j >> 5)) else { return sample() };
        let block = block.get_or_init(|| Box::new([const { OnceLock::new() }; 1024]));
        *block[((j & 31) << 5 | i & 31) as usize].get_or_init(sample)
    }
    fn coarse(&self, x: f64, z: f64) -> f64 {
        let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
        let (u, v) = (x / 32. - i, z / 32. - j);
        let (i, j) = (i as i32, j as i32);
        if u == 0. && v == 0. {
            return self.node(i, j);
        }
        // PlaneGeometry splits each cell on the (i+1,j)–(i,j+1) diagonal.
        let (right, bottom) = (self.node(i + 1, j), self.node(i, j + 1));
        if u + v <= 1. {
            (1. - u - v) * self.node(i, j) + u * right + v * bottom
        } else {
            (u + v - 1.) * self.node(i + 1, j + 1) + (1. - v) * right + (1. - u) * bottom
        }
    }
    /// `tunnelFrame` of a vertex of the terrain, for `excludeTunnel`.
    fn mask(&self, x: f64, z: f64) -> [f64; 3] {
        if self.course.closed_circuit() && on_hanyang_hill(x, z) && z > 954. && z < 1248. {
            // Mask the buried part of both platforms, leaving the roof garden.
            let span = if z < 1034. { 6.4 } else { 10.3 };
            return [campus_offset(x, z) * 6.4 / span, 22.48, 1.];
        }
        let whole = x % 32. == 0. && z % 32. == 0.;
        let node = || self.heights.nodes.get(&((x / 32.) as i32, (z / 32.) as i32));
        whole.then(node).flatten().map_or([0., 0., -10.], |q| [q.x, q.y, q.inside])
    }
    /// Whether the terrain has a hole here, from a pit or as `excludeTunnel`
    /// cuts it.
    pub fn open(&self, x: f64, z: f64) -> bool {
        if self.in_hole(x, z) {
            return true;
        }
        let size = if self.course.closed_circuit() && on_hanyang_hill(x, z) { HILL_GRID } else { 32. };
        let (a, b) = ((x / size).floor() * size, (z / size).floor() * size);
        let (u, v) = ((x - a) / size, (z - b) / size);
        let (right, bottom, lower) = (self.mask(a + size, b), self.mask(a, b + size), u + v <= 1.);
        let corner = if lower { self.mask(a, b) } else { self.mask(a + size, b + size) };
        let [k, r, s] = if lower { [1. - u - v, u, v] } else { [u + v - 1., 1. - v, 1. - u] };
        let at = |i: usize| k * corner[i] + r * right[i] + s * bottom[i];
        let inside = at(2);
        if inside <= 0. || at(0).abs() >= 6.4 {
            return false;
        }
        let y = self.ground(x, z) - at(1);
        y > -0.64 && (y < MASKED || inside > SKY)
    }
    /// 승강장에서 내려가는 계단이나 굴 어귀의 구멍 위인가. 대합실은 지붕 위에 땅이 덮이므로 세지 않는다.
    fn over_stairs(&self, x: f64, z: f64) -> bool {
        self.pits.iter().any(|pit| pit.roof().is_none() && pit.holds(x, z))
    }
    /// The textured terrain of one tile, about its middle.
    pub fn mesh(&self, (i, j): Key) -> Geometry {
        let mut geometry = PlaneGeometry(&[SIZE, SIZE, 128., 128.]).rotate_x(-js::PI / 2.);
        let campus = self.course.closed_circuit();
        if campus && (i, j) == (1, 0) {
            geometry = refine_hanyang(geometry);
        }
        let (ox, oz) = ((i as f64 + 0.5) * SIZE, (j as f64 + 0.5) * SIZE);
        let mut frames = Vec::with_capacity(geometry.vertices.len() * 3);
        for vertex in &mut geometry.vertices {
            let p = vertex.p();
            let (x, z) = (ox + p.x, oz + p.z);
            vertex.set_p(v3(p.x, self.land(x, z), p.z));
            frames.extend(self.mask(x, z).map(|v| v as f32));
        }
        geometry.extra.push(Extra::f32("tunnelFrame", 3, frames));
        let mut geometry = geometry.compute_vertex_normals();
        let mut cutter = Cutter::new(&mut geometry, [ox, oz]);
        cutter.cut(&self.pits);
        for (k, wells) in &self.wells {
            let near = |k: i32, o: f64| js::abs((f64::from(k) + 0.5) * WELL_TILE - o) < SIZE / 2. + WELL_TILE;
            if near(k.0, ox) && near(k.1, oz) {
                cutter.cut(wells);
            }
        }
        cutter.finish();
        self.streams.cut(&mut geometry, [ox, oz], SIZE);
        finish_land(&mut geometry);
        geometry.bound()
    }
}
impl Surface for Ground {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.streams.bed(x, z).unwrap_or_else(|| self.land(x, z))
    }
}
impl Ground {
    /// 냇물을 파기 전의 땅. 메시의 꼭짓점은 이 높이에 두고 물길은 오려 낸다. 바닥의 높이를 주면
    /// 둑 밖의 세모까지 물 쪽으로 기운다.
    pub fn land(&self, x: f64, z: f64) -> f64 {
        if !self.course.closed_circuit() || !on_hanyang_hill(x, z) {
            return self.coarse(x, z);
        }
        let (a, b) = ((x / HILL_GRID).floor() * HILL_GRID, (z / HILL_GRID).floor() * HILL_GRID);
        let (u, v) = ((x - a) / HILL_GRID, (z - b) / HILL_GRID);
        let node = |x: f64, z: f64| hill_level(x, z, self.coarse(x, z));
        if u == 0. && v == 0. {
            return node(a, b);
        }
        let (right, bottom) = (node(a + HILL_GRID, b), node(a, b + HILL_GRID));
        if u + v <= 1. {
            (1. - u - v) * node(a, b) + u * right + v * bottom
        } else {
            (u + v - 1.) * node(a + HILL_GRID, b + HILL_GRID) + (1. - v) * right + (1. - u) * bottom
        }
    }
}

/// 1호선의 세 계통은 역 앞에서 같은 땅을 본다(tests/ground/one_ground.rs). 서동탄 계통은 의정부에서 선로가 끝나
/// 그 북쪽을 파지 않으므로 경원선의 선로로도 파고, 광운대에서는 서쪽의 가운데 선로에 서서 더 파므로 다른 두
/// 계통도 그 선로로 판다.
fn level_with_line_one(c: &Course) -> Option<(Arc<Course>, [f64; 2])> {
    let c = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    let other = |c: &Course, code: &str| -> Option<Arc<Course>> { c.track.others.as_ref()?.courses().iter().find(|o| *o.line.code == *code).cloned() };
    let (o, name, [from, to]) = match &*c.line.code {
        _ if !c.line.shared => return None,
        "K1D" => {
            let mut trunks = c.track.trunks.iter().flat_map(|on| &on.course.track.trunks);
            (trunks.find(|on| on.course.line.code == "K1")?.course.clone(), "의정부", [-600., 200.])
        }
        "K1S" => (other(c, "K1D")?, "광운대", [-400., 400.]),
        "K1" => {
            let south = c.track.fork.as_ref()?.courses().iter().find(|o| o.line.code == "K1S")?;
            (other(south, "K1D")?, "광운대", [-400., 400.])
        }
        _ => return None,
    };
    let d = o.stations.iter().find(|s| s.stop.name == name)?.d;
    Some((o, [d + from, d + to]))
}

/// The 250 m cells around a point.
fn cells(x: f64, z: f64, reach: f64) -> impl Iterator<Item = (i32, i32)> {
    let range = move |q: f64| ((q - reach) / 250.).floor() as i32..=((q + reach) / 250.).floor() as i32;
    range(x).flat_map(move |i| range(z).map(move |j| (i, j)))
}
/// Whether (x, z) lies at least `gap` away from a segment.
fn off_lane([a, b, u, v]: [f64; 4], x: f64, z: f64, gap: f64) -> bool {
    let (dx, dz) = (u - a, v - b);
    let t = ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.);
    let t = js::max(0., js::min(1., t));
    let (p, q) = (x - a - dx * t, z - b - dz * t);
    p * p + q * q >= gap * gap
}
/// `railPierClear`: keep support columns out of the roads, and of the
/// service tracks in the yard overlay.
pub fn rail_pier_clear(roads: &RoadNetwork, yards: &Yards, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
    let clear = |row: [f64; 4], w: f64| off_lane(row, x, z, w * 0.5 + radius);
    cells(x, z, radius + 50.).all(|cell| {
        roads.cell(cell).map(|id| &roads[id]).all(|r| {
            buried(r) || ignore_paths && r.forward == 0. && r.is_campus() || clear([r.x, r.z, r.u, r.v], r.width)
        }) && yards.get(&cell).is_none_or(|rows| rows.iter().all(|row| clear(*row, 4.)))
    })
}
/// 검암의 독정 쪽에서 인천2호선 고가의 밑을 지나는 공항철도의 네 선로인가. 지도(OSM)에서 고가는 layer 2의 다리이고 이 선로들은
/// 땅 위에 있다. 고가의 건축한계에 드는 칸을 숨기면 네 선로가 고가 밑에서만 끊긴다. 이 상자에 다른 선로는 없다.
fn under_geomam(c: &Course, x: f64, z: f64) -> bool {
    !WEB_LOOK && c.line.code == "Kb" && (-26800. ..-26715.).contains(&x) && (-385. ..-330.).contains(&z)
}
/// `plantingClear`. The road renderer indexes only resident tiles. Check
/// the source segments here so even distant crowns and the first tile
/// loaded obey the same mask. roads.py splits at 48 m, with a maximum 34 m
/// carriageway.
pub fn planting_clear(
    water: impl Fn(f64, f64) -> bool, roads: &RoadNetwork, yards: &Yards, x: f64, z: f64, width: f64,
) -> bool {
    // Includes the maximum random stretch and bend in the foliage atlas.
    let radius = 0.63 * width;
    let cells = |q: f64| through(((q - radius) / 16.).floor(), ((q + radius) / 16.).floor(), 1.);
    !cells(x).any(|i| cells(z).any(|j| water(i * 16. + 8., j * 16. + 8.)))
        && rail_pier_clear(roads, yards, x, z, radius + 0.4, false)
}
/// `onTrack`, but for `gyeongwonBuilding`: whether a footprint touches a
/// side track.
pub fn on_track(yards: &Yards, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
    let (cs, sn) = (js::cos(angle), js::sin(angle));
    cells(x, z, (w + l) * 0.5 + 14.).filter_map(|cell| yards.get(&cell)).flat_map(|rows| rows.iter()).any(|[a, b, u, v]| {
        let (dx, dz) = ((a + u) / 2. - x, (b + v) / 2. - z);
        (dx * cs + dz * sn).abs() < w / 2. + 1.7 && (dz * cs - dx * sn).abs() < l / 2. + 1.7
    })
}

/// The files every line shares, read once.
pub struct LandData {
    pub raster: Arc<Raster>,
    /// The road map with the ways of the campuses.
    pub streets: RoadNetwork,
    pub towers: Towers,
    /// The land cover with the rivers drawn in.
    pub cover: RiverCover,
    pub yards: Yards,
    pub woodland: Woodland,
    pub water: Arc<SeoulWater>,
}
impl LandData {
    /// Most of it is packed into the program; see `seoul/pack.rs`.
    pub fn load() -> Result<Arc<Self>, String> {
        std::thread::scope(|s| {
            let streets = s.spawn(|| {
                let ways = read_ways(&read("data/seoul-campus.json")?).map_err(|e| e.to_string())?;
                let mut streets = RoadNetwork::new(Arc::new(RoadMap::open()));
                campus_network(&mut streets, &ways);
                underpasses(&mut streets);
                Ok::<_, String>(streets.fresh())
            });
            let grids = s.spawn(|| (pack::raster(), pack::yards(), pack::towers()));
            let water = s.spawn(|| {
                let water = SeoulWater::load()?;
                let cover = water.river_cover(&Cover::open());
                Ok::<_, String>((water, cover))
            });
            let woodland = woodland::decode(&unzip("data/seoul-woodland.bin")?)?;
            let (water, cover) = water.join().unwrap()?;
            let (raster, yards, towers) = grids.join().unwrap();
            Ok(Arc::new(Self {
                raster: Arc::new(raster),
                streets: streets.join().unwrap()?,
                towers,
                cover,
                yards,
                woodland,
                water,
            }))
        })
    }
}

// Jamsil, Dongho and Dongjak already include the two roadways
// in seoulBridge. Generic OSM road heights would draw another deck below.
// Keep crossing streets, ramps and the original shared map for other lines.
/// `bridgeRoads(c, await campusRoads(roads))`: the roads of one line.
pub fn line_roads(c: &Course, data: &LandData) -> Arc<RoadNetwork> {
    let mut roads = data.streets.clone();
    match &*c.line.code {
        "K7" => ttukseom_roads(&mut roads),
        "Kc" => gyeongwon_roads(&mut roads),
        code if code.starts_with("K1") => split_gongwon(&mut roads),
        _ if c.closed_circuit() => {
            hanyang_roads(&mut roads);
            metro_bridge_roads(c, &mut roads);
        }
        "K3" => {
            oksu_approach_roads(&mut roads);
            metro_bridge_roads(c, &mut roads);
        }
        "K2" | "K4" => metro_bridge_roads(c, &mut roads),
        "Ke" => airport_roads(c, &mut roads),
        _ => {}
    }
    // 1호선을 그 높이의 배경 선로로 그리는 2호선의 장면에서도 그 밑의 굴은 1호선의 장면과 같다.
    if line_one_beside::line(c).is_some() {
        split_gongwon(&mut roads);
    }
    cut_roads(c, &mut roads);
    // The overlays have looked through much of the city.
    roads.fresh().finish()
}
/// Drop the decks of the bridges the airport line shares with a motorway.
fn airport_roads(c: &Course, roads: &mut RoadNetwork) {
    let original = roads.clone();
    for &Span { a, b, mid, .. } in spans(c).iter() {
        let p = c.frame(mid);
        if p.x > -25000. {
            continue; // rail-only Magok
        }
        let own_deck = |r: &Road| {
            if !(r.bridge || r.freeway) || r.width < 5. {
                return false;
            }
            let (cx, cz) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
            let mut d = mid + (cx - p.x) * p.dx + (cz - p.z) * p.dz;
            if d > a - 120. && d < b + 120. {
                let q = c.frame(d);
                d += (cx - q.x) * q.dx + (cz - q.z) * q.dz;
            }
            if d < a || d > b {
                return false;
            }
            let q = c.frame(d);
            js::hypot(&[cx - q.x, cz - q.z]) <= 50.
                && js::abs((r.u - r.x) * q.dx + (r.v - r.z) * q.dz) >= 0.95 * r.length()
        };
        for cell in cells(p.x, p.z, (b - a) / 2. + 60.) {
            let keep: Vec<_> = original.cell(cell).filter(|id| !own_deck(&original[*id])).collect();
            if keep.len() != original.cell(cell).len() {
                roads.set_cell(cell, keep);
            }
        }
    }
}

/// Shared by the side tracks and the distant decks of a batch, apart from
/// the unit box of the other modules.
static PAVING: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
/// 배경 선로의 받침이 밑의 선로에서 비켜 서는 거리: 받침의 반너비에 열차의 반너비와 여유를 더한 값이다.
const OVER_ROAD: f64 = 4.4;
/// 배경 선로가 위를 건너는 선로의 레일에서 받침까지. 전차선과 조가선이 그 밑에 든다.
const ROAD_ROOF: f64 = 6.05;
const DECK: Mat = mat("Seoul distant deck");

/// The land of one line: everything that answers questions about it, all
/// read-only once made.
pub struct SeoulLand {
    pub course: Arc<Course>,
    pub data: Arc<LandData>,
    pub envelope: Arc<Clearance>,
    /// With the rivers of the line.
    pub cover: RiverCover,
    pub roads: Arc<RoadNetwork>,
    pub grade: Arc<RoadGrade>,
    pub surface: Ground,
    /// The tracks of the Yongsan junction by squares of 8 m, and whether solid walls carry them there.
    junction: HashMap<Cell, Vec<(YongsanPoint, bool)>>,
    levels: SidetrackLevels,
    /// 측선 칸마다 비탈이 설 수 있는 쪽. 이웃한 칸들이 거듭 묻는다.
    banks: Mutex<HashMap<[u64; 4], usize>>,
    roofs: OnceLock<Box<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
    covers: OnceLock<Box<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
    /// 계단 구멍을 낸 출구와 그 구멍의 뒤끝.
    dug: HashMap<[u64; 2], f64>,
    /// 지하차도와 그리로 내려가는 길.
    bores: Vec<super::underpass::Bore>,
    /// 땅 위의 길로 둔 지하차도에서 측선의 옹벽이 비울 자리.
    passes: Vec<Room>,
    /// 굴로 적혀 있어도 하늘이 열린 칸의 가운데 줄(`underpass::daylit`).
    daylit: Vec<[f64; 3]>,
    /// 부본선에 붙은 조각이 동강인지. 한 번 본 것을 적어 둔다.
    stubs: Mutex<HashMap<[u64; 4], bool>>,
    /// 배경 선로들을 함께 받치는 둑: 검암에서 인천2호선 밑을 지나는 공항철도, 2호선의 장면에서 신도림 서쪽의 1호선.
    shared_bank: OnceLock<Option<Bank>>,
    /// 지도의 조각을 놓은 모습(`laid`). `LAID`개까지만 적어 둔다.
    pieces: RwLock<HashMap<[u64; 4], Result<SideTrack, &'static str>>>,
    /// 칸마다 깔린 보도.
    walks: WalkMap,
}
/// `SeoulLand::pieces`에 적어 두는 조각의 수. 한 조각이 89바이트라 표는 1.5 MB를 넘지 않는다. 서울역에서 구로까지의
/// 칸에 놓인 조각이 모두 11,602개다.
const LAID: usize = 14_336;
/// Middles of two short pieces that touch no other track in OpenStreetMap and
/// lie more than 20 m from the nearest one: ways 1162787856 and 990706383.
const LOOSE: [[f64; 2]; 2] = [[-31879.5, -8089.7], [65366., -35602.6]];
fn loose(x: f64, z: f64) -> bool {
    LOOSE.iter().any(|[u, v]| js::hypot(&[x - u, z - v]) < 3.)
}
/// 국수역 문산행 승강장 바깥의 둘째 대피선(OSM 399026482). 승강장에서 찍은 사진 넷에는 대피선이 하나뿐이고
/// 바로 뒤에 방음벽이 있다. 승강장 밖에서도 없는지는 추정이다. 양 끝의 분기기 사이를 통째로 뺀다.
const GUKSU: [[f64; 2]; 9] = [
    [37537.3, 5454.3],
    [37506.7, 5470.8],
    [37482.8, 5480.8],
    [37455.9, 5488.8],
    [37408.1, 5502.4],
    [36896.8, 5642.6],
    [36879.8, 5646.2],
    [36862.9, 5648.5],
    [36823.8, 5653.5],
];
fn not_in_photos(x: f64, z: f64) -> bool {
    let beside = |w: &[[f64; 2]]| {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
        js::hypot(&[a + t * dx - x, b + t * dz - z]) < 0.4
    };
    (36800. ..37560.).contains(&x) && (5440. ..5670.).contains(&z) && GUKSU.windows(2).any(beside)
}

/// 측선의 가운데에서 그 전주까지의 거리, 먼저 고를 것부터.
const SHOULDERS: [f64; 4] = [2.32, -2.32, 2., -2.];
/// `SHOULDERS`에 넉넉한 틈이 없을 때 `most`까지 촘촘히 찾는 자리. 두 선로 사이가 4.05 m만 되어도 둘을 넉넉히 비우는 자리가 하나는
/// 든다. 드문드문 보면 틈이 있는데도 좁은 자리로 물러났다(천안).
fn between_shoulders(most: f64) -> impl Iterator<Item = f64> {
    const STEP: f64 = 0.05;
    let steps = if WEB_LOOK { 0. } else { js::round((most - 2.) / STEP) };
    js::through(1., steps, 1.).flat_map(|k| [2. + k * STEP, -2. - k * STEP])
}
/// 신내의 셋째 인입선(OSM 864037260)이 승강장 옆을 지나는 동안, 옆 유치선들이 4 m 안에서 갈라져 어깨에 전주를 세울 틈이 없는 두 마디.
/// 정차점에서 기지 쪽으로 35 m와 63 m다. 유치선 너머의 기둥에서 빔을 내어 그 밑의 전선들을 매단다.
const DEPOT_BEAMS: [[f64; 2]; 2] = [[11230., -5142.2], [11256.3, -5131.5]];
/// `depot_beam`이 고른 꼴. 자리는 모두 칸의 끝에서 옆으로 잰다.
struct DepotBeam {
    post: f64,
    /// 빔이 본선 쪽에서 끝나는 자리.
    near: f64,
    /// 매다는 전선마다의 자리와, 이 칸에서 잰 그 선로의 높이.
    hung: Vec<[f64; 2]>,
}
/// 다리의 무리마다, 다리들의 양 끝 높이와 본선을 넘는 동안의 높이.
#[derive(Default)]
struct BridgeLevels(Mutex<HashMap<usize, Arc<Vec<Option<[f64; 2]>>>>>, Mutex<HashMap<(usize, usize), Option<f64>>>);
/// 본선의 여유 안이라 숨긴 조각의 까닭. 이음은 이 까닭으로 빈 가지에서만 새로 시작한다.
const BARRED: &str = "본선에 걸림";
/// 부본선이나 맞은편 본선의 레일 위라 숨긴 조각의 까닭.
const RIDDEN: &str = "대피선 위";
/// 끝역 너머에서 줄기의 본선이 그 자리에 있어 숨긴 조각의 까닭. 레일과 전선은 본선의 것이 이어진다.
const CARRIED: &str = "끝역 너머의 본선";
/// 신내에서 두 방향이 한 선로를 쓰는 구간의, 승강장 반대쪽에 있는 칸인가. 셋째 인입선(OSM 864037260)이 여기서 본선의 5.2~6.5 m 옆을
/// 지난다. 두 선로가 갈라져 있는 봉화산 쪽의 칸은 이음이 그리므로 전과 같이 숨긴다. 승강장 쪽에서 갈라지는 유치선은 지도에서 승강장의
/// 끝을 지나, 열면 맨땅에서 시작한다.
fn beside_sinnae(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    /// 칸의 가운데가 분기점에서 이만큼 앞이어도 본다. 그 앞의 칸은 접촉한계 안이다.
    const FORK: f64 = 10.;
    /// 본선의 여유(`past_ends`, 180 m)가 끝나는 데까지.
    const PAST: f64 = 200.;
    let at = || c.stations.iter().find(|s| s.stop.code == "648");
    c.line.code == "K6" && at().is_some_and(|st| {
        // 노선이 끝난 너머라 `on_course`로는 찾지 못한다.
        let [d, q] = from_course(c, (x + u) / 2., (z + v) / 2., st.d);
        js::abs(d - st.d) < PAST && shared_route(c, d, FORK) && q * st.side < 0.
    })
}
impl SeoulLand {
    pub fn new(course: &Arc<Course>, data: &Arc<LandData>, envelope: &Arc<Clearance>) -> Arc<Self> {
        let c = &**course;
        let cover = if c.line.code == "Kk" { data.water.everline().clone() } else { data.cover.clone() };
        let mut nodes = TerrainNodes::new();
        gyeongwon_cutting(c, &mut nodes);
        if c.line.code == "Kc" && c.stations.iter().any(|s| s.stop.code == "K113") {
            seobinggo_road_cut(&mut nodes);
        }
        let hub = yongsan_tracks(c);
        let rails = Rails { anyang_x, yongsan: hub.is_some(), nodes };
        let heights = Arc::new(Heights::new(c, &data.raster, &cover.cover, rails));
        let roads = line_roads(c, data);
        let base = heights.clone();
        let base = Arc::new(move |x: f64, z: f64| base.road_base(x, z));
        let clear = envelope.clone();
        let clear = Arc::new(move |x: f64, z: f64, w: f64, l: f64, turn: f64| clear.floor(x, z, w, l, turn));
        let tracks = SideTracks::new(course, data, base.clone(), envelope);
        let grade = Arc::new(RoadGrade::over(course.clone(), base, clear, tracks, roads.clone()));
        let carve = grade.clone();
        let carve = Arc::new(move |x: f64, z: f64, y: f64| carve.cut(x, z, y));
        let mut junction: HashMap<Cell, Vec<(YongsanPoint, bool)>> = HashMap::new();
        if let Some(hub) = &hub {
            let [north, south, middle] = &straights(&hub.down, &hub.ktx);
            for (line, high) in [(north, true), (south, true), (middle, true), (&hub.ktx, true), (&hub.spur, true), (&hub.down, true), (&hub.up, true), (&hub.one_down, false), (&hub.one_up, false)] {
                for p in line.points() {
                    let walled = high && line.walled(p.s);
                    junction.entry(((p.x / 8.).floor() as i32, (p.z / 8.).floor() as i32)).or_default().push((*p, walled));
                }
            }
        }
        let mut out = Self {
            course: course.clone(),
            data: data.clone(),
            envelope: envelope.clone(),
            surface: Ground::new(course, &heights, &data.water, carve),
            cover,
            roads,
            grade,
            junction,
            levels: SidetrackLevels::default(),
            banks: Mutex::default(),
            roofs: OnceLock::new(),
            covers: OnceLock::new(),
            dug: HashMap::new(),
            bores: vec![],
            passes: vec![],
            daylit: vec![],
            stubs: Mutex::default(),
            shared_bank: OnceLock::new(),
            pieces: RwLock::default(),
            walks: WalkMap::default(),
        };
        out.surface.streams = Streams::new(|x, z| out.surface.coarse(x, z));
        out.dig();
        // 땅을 다 파기 전에 물은 것은 남기지 않는다.
        out.pieces = RwLock::default();
        Arc::new(out)
    }
    /// Open the ground at the entrances that can have real stairs.
    fn dig(&mut self) {
        use super::{stair_pit, subway_entrances};
        // 지하차도로 내려가는 길.
        let ramps = super::underpass::wells(&self.grade, &|x, z| self.surface.ground(x, z));
        self.bores = super::underpass::bores(&self.grade, &|x, z| self.surface.ground(x, z));
        self.passes = super::underpass::passes(&self.grade);
        self.daylit = super::underpass::daylit(&self.grade);
        self.surface.add_ramps(ramps);
        // 노선에서 멀리 있는 출구까지 물으면 온 도시의 도로가 풀린 채로 메모리에 남는다. 그런 출구는 판으로 둔다.
        let c = &*self.course;
        let line: Vec<_> = (0..=(c.length / 100.) as usize).map(|i| c.frame(i as f64 * 100.)).map(|p| [p.x, p.z]).collect();
        let near = |e: &subway_entrances::Entry| line.iter().any(|[x, z]| (x - e.x).hypot(z - e.z) < WELLS_REACH);
        let exits: Vec<&subway_entrances::Entry> = subway_entrances::entrances().filter(|e| stair_pit::digs(e) && near(e)).collect();
        // 출구 둘레의 보도를 여러 갈래로 먼저 셈해 둔다. 아래에서 하나씩 물으면 여는 시간이 길어진다.
        let mut around: Vec<Cell> = exits.iter().flat_map(|e| road_walk::cells([e.x, e.z, e.x, e.z])).collect();
        around.sort_unstable();
        around.dedup();
        let land = &*self;
        let levels = land.outer_levels(&around);
        around.par_iter().for_each(|cell| drop(land.walks_by(*cell, &|id| land.outer_level(&levels, id))));
        drop(levels);
        for e in exits {
            let Some(level) = subway_entrances::threshold_if(self, e, true) else { continue };
            let far = stair_pit::behind(e, level, &|x, z| self.surface.ground(x, z), &|x, z| self.pavement(x, z));
            let corners = stair_pit::outline(e, far);
            // 지하차도의 굴 위에 선 출구에 구멍을 내면 굴의 지붕을 뚫는다.
            let size = js::hypot(&[e.width, e.length]) / 2.;
            let over_bore = self.bores.iter().any(|b| b.near(e.x, e.z).0 < size);
            if !over_bore && !self.on_street(&corners) && subway_entrances::opens(self, &self.course.line.code, e) {
                self.dug.insert([e.x.to_bits(), e.z.to_bits()], far);
                self.surface.add_well(corners);
            }
        }
    }
    /// Whether the roadway of a street or a path runs over a quadrilateral.
    fn on_street(&self, corners: &[[f64; 2]; 4]) -> bool {
        let steps = || (0..=4).map(|i| f64::from(i) / 4.);
        let [a, b, c, d] = *corners;
        let point = |s: f64, t: f64| [0, 1].map(|k| (a[k] + (b[k] - a[k]) * s) * (1. - t) + (d[k] + (c[k] - d[k]) * s) * t);
        let points: Vec<_> = steps().flat_map(|s| steps().map(move |t| (s, t))).map(|(s, t)| point(s, t)).collect();
        let around = cells(a[0], a[1], 60.).flat_map(|cell| self.roads.corrected(cell));
        around.map(|id| &self.roads[id]).filter(|r| !r.bridge && !buried(r) && r.length() > 0.5).any(|r| {
            let (length, dx, dz) = (r.length(), r.u - r.x, r.v - r.z);
            points.iter().any(|[x, z]| {
                let t = js::max(0., js::min(1., ((x - r.x) * dx + (z - r.z) * dz) / (length * length)));
                js::hypot(&[x - r.x - dx * t, z - r.z - dz * t]) < r.width / 2. + 0.25
            })
        })
    }
    /// Let the verges of the track ask this land, for as long as it exists.
    pub fn attach_verges(self: &Arc<Self>) {
        self.attach_to(&self.course);
    }
    /// The carriageways and the side tracks that fences keep off.
    fn attach_roads(self: &Arc<Self>, course: &Course) {
        let land = Arc::downgrade(self);
        set_carriageways(course, Box::new(move |p, levels, inside| land.upgrade().is_some_and(|l| drawn_at(&l, p, levels, inside))));
        let land = Arc::downgrade(self);
        set_sidings(course, Box::new(move |p, levels| land.upgrade().is_some_and(|l| l.siding_drawn(p, levels, ROOM) || l.deck_drawn(p, levels, ROOM))));
        let land = Arc::downgrade(self);
        set_tracks(course, Box::new(move |p, reach| land.upgrade().map_or_else(Vec::new, |l| l.sidings_about(p, reach))));
    }
    /// 같은 땅을 다른 선형에도 붙인다. 상행의 기준 선형과 다른 계통의 줄기도 함께인데,
    /// 선로 칸은 그 선형에서 지어지기 때문이다(scene/way.rs의 `track_beside`).
    pub fn attach_to(self: &Arc<Self>, course: &Course) {
        self.attach_roads(course);
        let lane = course.track.lane.iter().map(|lane| &lane.course);
        for under in lane.chain(course.track.trunks.iter().map(|on| &on.course)) {
            self.attach_to(under);
        }
        // 함께 그리는 옆 노선의 비탈과 기둥도 이 땅에 선다.
        for row in along(course) {
            self.attach_roads(&row.course);
            self.attach_one(&row.course);
        }
        // 위나 밑을 엇갈려 지나는 노선의 기둥도 이 땅에 서고, 이 땅의 길과 선로를 비킨다.
        for o in super::crossing_line::courses(course) {
            self.attach_roads(o);
            self.attach_one(o);
        }
        // 밑을 지나는 공항철도의 검암역도 이 땅에 선다. 그 선로는 배경 선로로 그리므로 길과 선로는 붙이지 않는다.
        if let Some(o) = airport(course) {
            self.attach_one(o);
        }
        // 그 밖의 옆 노선은 철망만 그린다(between_lines.rs). 철망은 이 땅의 길과 옆 선로를 비킨다.
        for o in lines_beside(course) {
            self.attach_roads(o);
        }
        self.attach_one(course);
    }
    fn attach_one(self: &Arc<Self>, course: &Course) {
        let [planting, ground, pier, under, water, joins, roof, street, yard, bores] = [(); 10].map(|_| Arc::downgrade(self));
        set_verge_land(course, VergeLand {
            planting_clear: Box::new(move |x, z, w| planting.upgrade().is_none_or(|l| l.planting_clear(x, z, w))),
            ground: Some(Box::new(move |x, z| ground.upgrade().map_or(0., |l| l.ground(x, z)))),
            rail_pier_clear: Some(Box::new(move |x, z, r| pier.upgrade().is_none_or(|l| l.rail_pier_clear(x, z, r, false)))),
            under: Some(Box::new(move |x, z, level| under.upgrade().is_some_and(|l| l.envelope.road_below(x, z, level) || super::crossing_line::below(&l.course, x, z, level) || dujeong_flyover::blocked(&l.course, x, z)))),
            water: Some(Box::new(move |x, z| water.upgrade().is_some_and(|l| l.water(x, z)))),
            roof_at: Some(Box::new(move |x, z| {
                let land = roof.upgrade();
                land.as_ref().and_then(|l| l.roofs.get()).map_or(f64::NEG_INFINITY, |at| at(x, z))
            })),
            street: Some(Box::new(move |x, z| street.upgrade().is_some_and(|l| l.street(x, z).is_some()))),
            yard: Some(Box::new(move |x, z| yard.upgrade().is_some_and(|l| l.yard(x, z)))),
            bores: Some(Box::new(move |x, z, r| {
                bores.upgrade().map_or(vec![], |l| l.bores.iter().filter(|b| b.near(x, z).0 < r).cloned().collect())
            })),
            joins: Some(Box::new(move |c, i, j, near| joins.upgrade().map_or(vec![], |l| l.joins(c, (i, j), near)))),
        });
        let walk = Arc::downgrade(self);
        super::props::placing::set_walk(course, move |x, z| walk.upgrade().map_or(f64::NEG_INFINITY, |l| l.pavement(x, z)));
    }
    /// `roofAt`, known once the city is there.
    pub fn set_roofs(&self, roof: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) {
        let _ = self.roofs.set(Box::new(roof));
    }
    /// What `covering` answers, known once the city is there.
    pub fn set_covers(&self, cover: impl Fn(f64, f64) -> f64 + Send + Sync + 'static) {
        let _ = self.covers.set(Box::new(cover));
    }
    /// `type(x, z)`.
    /// Direction and surface of a level road on the ground at a point.
    pub fn street(&self, x: f64, z: f64) -> Option<super::emergency::Street> {
        let mut best = -0.8;
        let mut out = None;
        let cells = |q: f64| ((q - 50.) / 250.).floor() as i32..=((q + 50.) / 250.).floor() as i32;
        for id in cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|cell| self.roads.corrected(cell)) {
            let r = &self.roads[id];
            if !r.is_street() || r.bridge || r.is_campus() || self.grade.trenches.contains_key(&id) {
                continue;
            }
            let (dx, dz) = (r.u - r.x, r.v - r.z);
            let t = js::max(0., js::min(1., ((x - r.x) * dx + (z - r.z) * dz) / js::or(dx * dx + dz * dz, 1.)));
            let (ex, ez) = (x - r.x - dx * t, z - r.z - dz * t);
            let inside = r.width * 0.5 - (ex * ex + ez * ez).sqrt() - 1.6;
            if inside <= best {
                continue;
            }
            let grade = self.grade.profile(id);
            let y = grade.a + (grade.b - grade.a) * t;
            best = inside;
            let rise = (grade.b - grade.a).abs() / js::or((dx * dx + dz * dz).sqrt(), 1.);
            let level = !grade.upper && !grade.overpass && rise <= 0.06 && (y - self.ground(x, z)).abs() <= 2.4;
            out = level.then(|| super::emergency::Street { yaw: js::atan2(dx, dz), y });
        }
        out
    }
    /// The top of the pavement of a street that is no viaduct, as
    /// `seoul_roads` lays it. A wide street keeps to the high side of a slope,
    /// so on the other side it can lie metres above the land. -∞ elsewhere.
    pub fn pavement(&self, x: f64, z: f64) -> f64 {
        road_walk::cells([x, z, x, z]).map(|cell| self.walks(cell).top(x, z)).fold(f64::NEG_INFINITY, js::max)
    }
    /// 한 칸의 도로에 딸린 보도. 처음 물을 때 셈한다.
    fn walks(&self, cell: Cell) -> Arc<Walks> {
        self.walks_by(cell, &|id| self.grade.profile(id))
    }
    /// `level`은 `RoadGrade::profile`과 같은 답을 한다.
    fn walks_by(&self, cell: Cell, level: &dyn Fn(RoadId) -> Grade) -> Arc<Walks> {
        self.walks.at(&self.grade, cell, &|id| self.has_walk(id, level), level, &|id| self.turns(id))
    }
    /// 꺾인 마디의 모퉁이로 이어지는 도로인가. 그리는 쪽과 같은 조건이다.
    fn turns(&self, id: RoadId) -> bool {
        road_elbow::grounded(&self.grade, id, &|x, z| self.ground(x, z), &|x, z| self.water(x, z))
    }
    /// 땅에서 걸어 오를 수 있는 보도가 있는 도로인가.
    fn has_walk(&self, id: RoadId, level: &dyn Fn(RoadId) -> Grade) -> bool {
        let r = &self.roads[id];
        if !r.is_street() || r.bridge || r.freeway || r.is_campus() || r.length() < 1. || self.grade.trenches.contains_key(&id) {
            return false;
        }
        let grade = level(id);
        let h = (grade.a + grade.b) * 0.5;
        // `road_level` lifts a street without a ramp by 3.7 m at most.
        let most = if r.lift == [0., 0.] { 3.8 } else { 3.25 };
        !grade.blocked() && h - self.ground((r.x + r.u) * 0.5, (r.z + r.v) * 0.5) <= most
    }
    /// `around`의 보도를 셈하는 동안 물을 도로 가운데 `RoadGrade`가 풀어 두지 않은 것의 높이, 번호의 차례로.
    /// 칸마다 이웃 여덟 칸의 도로를 함께 보므로 그때그때 셈하면 같은 도로를 여러 번 셈한다. `dig`가 끝나면 버린다.
    /// 하나에 40바이트이고, 1호선에서는 많아도 44,343개라 1.8 MB를 넘지 않는다(셈).
    fn outer_levels(&self, around: &[Cell]) -> Vec<(RoadId, Grade)> {
        let grade = &*self.grade;
        // 보도가 없는 칸은 이웃을 보지 않는다. 그 이웃의 도로는 풀지도 않는다.
        let walked = around.par_iter().copied().filter(|cell| grade.roads.corrected(*cell).any(|id| self.has_walk(id, &|id| grade.profile(id))));
        let mut wide: Vec<Cell> = walked.flat_map_iter(|(i, j)| (i - 1..=i + 1).flat_map(move |i| (j - 1..=j + 1).map(move |j| (i, j)))).collect();
        wide.sort_unstable();
        wide.dedup();
        let asked = wide.par_iter().flat_map_iter(|cell| {
            let outer = grade.roads.corrected(*cell).filter(move |id| road_meet::counts(&grade.roads[*id]) && grade.known(*id).is_none());
            outer.map(move |id| (id, grade.profile(id)))
        });
        let mut levels: Vec<(RoadId, Grade)> = asked.collect();
        levels.sort_unstable_by_key(|(id, _)| *id);
        levels
    }
    /// `outer_levels`를 보고 답하는 `RoadGrade::profile`.
    fn outer_level(&self, levels: &[(RoadId, Grade)], id: RoadId) -> Grade {
        let listed = || levels.binary_search_by_key(&id, |(id, _)| *id).ok().map(|at| levels[at].1);
        self.grade.known(id).or_else(listed).unwrap_or_else(|| self.grade.profile(id))
    }
    /// See `Land::pavement_edges`.
    fn edges(&self, [x0, z0, x1, z1]: [f64; 4]) -> Vec<SideTrack> {
        let near = |l: &SideTrack| js::max(l.x, l.u) >= x0 && js::min(l.x, l.u) <= x1 && js::max(l.z, l.v) >= z0 && js::min(l.z, l.v) <= z1;
        road_walk::cells([x0, z0, x1, z1]).flat_map(|cell| self.walks(cell).edges().filter(near).collect::<Vec<_>>()).collect()
    }
    /// Below or on a bridge of a road.
    pub fn overpass(&self, x: f64, z: f64) -> bool {
        let cells = |q: f64| ((q - 50.) / 250.).floor() as i32..=((q + 50.) / 250.).floor() as i32;
        cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|cell| self.roads.corrected(cell)).any(|id| {
            let r = &self.roads[id];
            let (dx, dz) = (r.u - r.x, r.v - r.z);
            let t = js::max(0., js::min(1., ((x - r.x) * dx + (z - r.z) * dz) / js::or(dx * dx + dz * dz, 1.)));
            let (ex, ez) = (x - r.x - dx * t, z - r.z - dz * t);
            if (ex * ex + ez * ez).sqrt() > r.width * 0.5 + 2. {
                return false;
            }
            r.bridge || {
                let grade = self.grade.profile(id);
                grade.upper || grade.overpass
            }
        })
    }
    pub fn class(&self, x: f64, z: f64) -> u8 {
        if is_water(&self.cover.cover, anyang_x, x, z) { 1 } else { self.cover.cover.at(x, z) }
    }
    /// On the raised bed of tracks other than the player's.
    pub fn yard(&self, x: f64, z: f64) -> bool {
        !sidetrack_clear(&self.data.yards, x, z, 2.6) || !WEB_LOOK && super::siding_map::on_lead(x, z, 2.6) || guro_right_of_way(&self.course, x, z)
    }
    /// `deck`: 지도에 다리로 적힌 토막. 고가 모형의 상판도 여기 들어 있고, 그 배경본은 땅 높이에 놓인다.
    fn on_junction(&self, x: f64, y: f64, z: f64, deck: bool) -> bool {
        let near = |(p, walled): &(YongsanPoint, bool)| {
            let (dx, dz) = (x - p.x, z - p.z);
            // 옹벽 위로 오르는 선로의 배경본은 땅 높이에 놓여, 높이 차가 커져도 벽 속에 묻힌 같은 선로다.
            ((y - p.y).abs() < 4.5 || (*walled || deck) && y < p.y) && (dx * p.dx + dz * p.dz).abs() <= 1.01 && (dx * p.dz - dz * p.dx).abs() < 1.7
        };
        let range = |q: f64| ((q - 2.) / 8.).floor() as i32..=((q + 2.) / 8.).floor() as i32;
        !self.junction.is_empty()
            && range(x).any(|i| range(z).any(|j| self.junction.get(&(i, j)).is_some_and(|points| points.iter().any(near))))
    }
    fn formation(&self, x: f64, z: f64) -> f64 {
        if let Some(rail) = daebang_rail(&self.course, x, z) {
            return rail - 0.58;
        }
        // 건널목의 도로는 땅을 깎기 전의 노반에 맞춰 놓인다. 옆길을 내느라 땅이 깎여도 측선은 거기서 내려앉지 않는다.
        let ground = |x: f64, z: f64| js::max(self.surface.ground(x, z), self.grade.crossing_bed(x, z));
        self.levels.at(&self.data.yards, &ground, &|x, z| self.envelope.adjacent(x, z), &self.course, x, z)
    }
    // These tracks are scenery only. Player and traffic geometry use the route file.
    fn side_track(&self, row: [f64; 4]) -> Option<SideTrack> {
        self.placed(row).ok()
    }
    /// 지도의 조각을 놓은 모습, 또는 숨긴 까닭.
    fn placed(&self, row: [f64; 4]) -> Result<SideTrack, &'static str> {
        let track = self.laid(row)?;
        if self.stub(row) { Err("부본선 옆의 동강") } else { Ok(track) }
    }
    /// 부본선에 바싹 붙은 채 양쪽 끝이 모두 막힌 동강인가. 지도와 장면의 선형이 몇 m 어긋난 자리에서, 부본선
    /// 위라 숨긴 조각들 사이에 남는 토막이다. 갈라져 나가는 측선은 한쪽이 부본선에서 멀어지므로 남는다.
    fn stub(&self, row: [f64; 4]) -> bool {
        if !close_row(&self.course, row) {
            return false;
        }
        let key = row.map(f64::to_bits);
        if let Some(known) = self.stubs.lock().unwrap().get(&key) {
            return *known;
        }
        let shut = |end: bool| {
            let (mut from, mut at) = (row, if end { [row[2], row[3]] } else { [row[0], row[1]] });
            for _ in 0..40 {
                let (i, j) = ((at[0] / 250.).floor() as i32, (at[1] / 250.).floor() as i32);
                let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
                let rows = cells.filter_map(|cell| self.data.yards.get(&cell)).flatten().copied();
                let far = |r: &[f64; 4]| if [r[0], r[1]] == at { Some([r[2], r[3]]) } else if [r[2], r[3]] == at { Some([r[0], r[1]]) } else { None };
                let others: Vec<_> = rows.filter(|r| *r != from).filter_map(|r| Some((r, far(&r)?))).collect();
                // 지도에서도 끝나는 선로와, 짧은 다리로 이어지는 선로는 동강이 아니다.
                if others.is_empty() {
                    return false;
                }
                let next: Vec<_> = others.into_iter().filter(|(r, _)| self.laid(*r).is_ok()).collect();
                let Some(&(r, to)) = next.first() else { return true };
                if next.iter().any(|(r, _)| !close_row(&self.course, *r)) {
                    return false;
                }
                (from, at) = (r, to);
            }
            false
        };
        let stub = shut(false) && shut(true);
        self.stubs.lock().unwrap().insert(key, stub);
        stub
    }
    /// 조각마다 정해진 값인데, 그 조각과 양 끝의 이웃을 볼 때마다 선형과 스레드를 바꿔 가며 다시 묻는다.
    fn laid(&self, row: [f64; 4]) -> Result<SideTrack, &'static str> {
        let key = row.map(f64::to_bits);
        if let Some(known) = self.pieces.read().unwrap().get(&key) {
            return *known;
        }
        // 셈하는 동안에는 잠그지 않는다. 두 스레드가 함께 셈해도 값은 같다.
        let track = self.lay(row);
        let mut pieces = self.pieces.write().unwrap();
        if pieces.len() >= LAID {
            pieces.clear();
        }
        pieces.insert(key, track);
        track
    }
    fn lay(&self, row: [f64; 4]) -> Result<SideTrack, &'static str> {
        let c = &*self.course;
        let map = row;
        let code = &*c.line.code;
        let overlay = if matches!(code, "K4" | "Kd") {
            hanyang_overlay(c, row, &|x, z| self.formation(x, z))
        } else {
            Overlay::Keep
        };
        let (row, lead) = match overlay {
            Overlay::Keep => (row, None),
            Overlay::Remove => return Err("한대앞 구내"),
            Overlay::Lead { row, y, h } => (row, Some((y, h))),
        };
        let (row, wide) = if code.starts_with("K1") { wide_row(c, beside_island(c, row)).ok_or("1호선의 넓은 구내")? } else { (row, false) };
        // 남영 북쪽과 두정 남쪽에서 끝나는 경부 본선을 이어받는 칸과, 용산 북쪽의 구내 모형에 드나드는 칸.
        let next = if code.starts_with("K1") { from_north_end(c, row).or_else(|| after_passing(c, row)).or_else(|| yongsan_west_lead(c, row)) } else { None };
        // 끝역 너머에서 본선이 넘어가는 자리에 걸친 칸은 거기서 시작한다.
        let row = next.or_else(|| crate::seoul::map::terminal_yards::cut(c, row)).or_else(|| super::other_lines::cut_past_end(c, row)).unwrap_or(row);
        let [x, z, u, v] = row;
        let (dx, dz, cx, cz) = (u - x, v - z, (x + u) / 2., (z + v) / 2.);
        let length = js::hypot(&[dx, dz]);
        let first = code.starts_with("K1");
        let modelled: [(&'static str, &dyn Fn() -> bool); 17] = [
            ("외톨이 토막", &|| loose(cx, cz)),
            ("사진에 없는 선로", &|| not_in_photos(cx, cz)),
            ("광명역", &|| gwangmyeong_yard::open(cx, cz, 0.)),
            ("용산 북쪽", &|| next.is_none() && yongsan_north_mapped(c, cx, cz)),
            ("경원 구내", &|| gyeongwon_mapped(c, cx, cz)),
            ("옥수", &|| oksu_mapped(c, cx, cz)),
            ("옆 노선의 역", &|| !(next.is_some() && leaves_the_up_road(row)) && neighbour_mapped(c, row)),
            ("옆 노선의 건넘선", &|| crossed_beside(c, row)),
            ("갈라진 본선", &|| parted_mapped(c, row)),
            ("한 지도의 선로", &|| mapped_row(c, cx, cz)),
            ("영등포", &|| first && yeongdeungpo_mapped(cx, cz)),
            ("오류동", &|| oryu_mapped_yard(c, cx, cz)),
            ("여주", &|| super::stations::yeoju_yard::yeoju_mapped(c, cx, cz)),
            ("구로", &|| guro_right_of_way(c, cx, cz)),
            ("금정", &|| super::geumjeong::geumjeong_mapped(c, cx, cz)),
            ("금정의 건넘선", &|| super::geumjeong_links::link_mapped(c, row)),
            ("공항철도 역", &|| super::stations::arex_halls::arex_mapped_siding(c, cx, cz)),
        ];
        if let Some((name, _)) = modelled.iter().find(|(_, inside)| inside()) {
            return Err(name);
        }
        if code == "K1" {
            let t = -0.866 * (cx + 9573.) + 0.5 * (cz - 7760.);
            let q = -0.5 * (cx + 9573.) - 0.866 * (cz - 7760.);
            if t >= -300. && t < 390. && q > -6. && q < 31. {
                return Err("구로 북쪽");
            }
        }
        if code == "K9" {
            // Local coordinates along the depot throat. Gaehwa supplies the graded yard.
            let (dx, dz) = (cx + 16016., cz + 1380.1);
            let (along, across) = (-0.940686 * dx + 0.339278 * dz, -0.339278 * dx - 0.940686 * dz);
            if along > -155. && along < 560. && across > -24. && across < 133. {
                return Err("개화 기지");
            }
        }
        // The other tracks pass over or under the player's at Daebang and on
        // both sides of Geumjeong.
        let other = daebang_rail(c, cx, cz).or_else(|| super::geumjeong::gyeongbu_rail(c, cx, cz).map(|(rail, _)| rail));
        // 이 장면의 선로 자신도 지도에 있다. 그것을 위로 지나는 선로로 보면 제 머리 위에 한 번 더 그려진다.
        let beneath = || under_geomam(c, cx, cz).then(|| self.formation(cx, cz) + RAIL_TOP);
        let apart = other.or_else(beneath).is_some_and(|rail| (self.envelope.adjacent(cx, cz).height - rail).abs() > 5.5) && !self.envelope.traces(row);
        // The Gyeongbu Line runs on over the bore of the Seodongtan branch.
        let over = crossed(c, cx, cz);
        if length < 0.4 {
            return Err("너무 짧음");
        }
        // 넓은 구내의 본선도 장면이 부본선으로 그리는 자리에서는 한 번 더 놓지 않는다.
        let taken = || if wide { loop_row(c, row) } else { self.fouls(row) };
        if next.is_none() && lead.is_none() && !apart && over.is_none() && taken() && !between_mains(c, row) {
            return Err(if loop_row(c, row) { RIDDEN } else { BARRED });
        }
        if self.on_carried_main(map) {
            return Err(CARRIED);
        }
        let level = |x: f64, z: f64| {
            let bed = super::base_crossing::bed(x, z, &|x, z| self.formation(x, z));
            super::geumjeong::geumjeong_level(c, x, z, oksu_rail_level(c, x, z, bed))
        };
        let raised = |x: f64, z: f64| crossed(c, x, z).map_or_else(|| level(x, z), |rail| rail - 0.593);
        let (y, h) = lead.unwrap_or_else(|| (raised(x, z), raised(u, v)));
        if (y - h).abs() > 0.18 * length {
            return Err("가파름");
        }
        if js::min(y, h) < 6. && self.water(cx, cz) {
            return Err("물 위");
        }
        if self.on_junction(cx, (y + h) / 2. + 0.593, cz, false) {
            return Err("용산 갈림");
        }
        let [x, z, u, v] = if first { onto_refuge_road(c, row) } else { airport_beside::onto_road(c, &self.data.yards, row) };
        Ok(SideTrack { x, z, u, v, y, h })
    }
    /// 지도에는 이어지는 측선이 한 점에서 끊긴 까닭: 그 점에 닿는 조각을 저마다 숨긴 까닭과, 본선에
    /// 붙이지 못한 까닭. `near`는 노선 `c`에서 가까운 거리다. 조사 도구가 쓴다.
    pub fn why_cut(&self, c: &Course, x: f64, z: f64, near: f64) -> Vec<&'static str> {
        let at = |p: f64, q: f64| js::hypot(&[p - x, q - z]) < 1.2;
        let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let shown = |row| self.piece(row);
        let fouls = |row| self.fouls(row);
        let barred = |row| matches!(self.placed(row), Err(BARRED));
        let ridden = |row| matches!(self.placed(row), Err(RIDDEN));
        let map = YardMap { yards: &self.data.yards, shown: &shown, fouls: &fouls, barred: &barred, ridden: &ridden };
        let mut out = vec![];
        for cell in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))) {
            let rows = self.data.yards.get(&cell).into_iter().flatten().filter(|r| at(r[0], r[1]) || at(r[2], r[3]));
            out.extend(rows.filter_map(|row| self.placed(*row).err()));
            let ends = loose_ends(c, &map, cell.0, cell.1, near);
            out.extend(ends.into_iter().filter(|(p, _)| at(p[0], p[1])).map(|(_, join)| match join {
                Err(why) => why,
                Ok(join) if !crosses_mains(&join) && leaves_mangu(c, &join).is_none() && join.points.iter().any(|&[d, x]| on_other_rails(c, d, x)) => "다른 노선의 선로에 올라탐",
                Ok(_) => "이음을 그림",
            }));
        }
        out.dedup();
        out
    }
    /// 끝역 너머로 이어지는 본선(`terminal_yards::carried`)을 지도에서 한 번 더 적은 조각인가. 본선의 여유(`past_ends`, 180 m)를
    /// 늘려 가리면 갈라지는 측선과 건넘선까지 숨고, 노선의 끝 너머에는 이음도 놓이지 않아 그 자리가 빈다. 그래서 본선 위의 조각만
    /// 고른다. 갈래의 첫 조각은 본선에서 0.5 m 남짓밖에 떨어지지 않으므로 거리만으로는 가르지 못한다. 같은 마디에서 같은 쪽으로
    /// 가는 다른 조각이 본선에 더 가까우면 이 조각은 갈래다.
    fn on_carried_main(&self, row: [f64; 4]) -> bool {
        /// 본선의 조각은 두 끝이 모두 본선에서 0.5 m 안에 있다(셈).
        const SAME: f64 = 1.;
        let c = &*self.course;
        let Some([stop, out, end]) = crate::seoul::map::terminal_yards::carried(c) else { return false };
        // 의정부의 2번에서 떠나는 열차의 선형은 역의 둘레에서 본선을 벗어나므로 줄기에서 잰다.
        let Some((trunk, at, _)) = trunk_roads(c, stop) else { return false };
        let p = trunk.frame(at);
        // 가까운 본선까지의 거리.
        let off = |x: f64, z: f64| {
            let away = js::hypot(&[x - p.x, z - p.z]);
            if away > end {
                return None;
            }
            let [d, q] = from_course(trunk, x, z, at + out * away);
            let run = (d - at) * out;
            (run > 0. && run < end).then(|| js::min(js::abs(q), js::abs(q - gap_at(trunk, d))))
        };
        let [x, z, u, v] = row;
        let (Some(a), Some(b)) = (off(x, z), off(u, v)) else { return false };
        if js::max(a, b) > SAME {
            return false;
        }
        let branch = |[x, z]: [f64; 2], [u, v]: [f64; 2], own: f64| {
            joined(&self.data.yards, x, z).filter(|r| **r != row).any(|r| {
                let [p, q] = if r[0] == x && r[1] == z { [r[2], r[3]] } else { [r[0], r[1]] };
                (p - x) * (u - x) + (q - z) * (v - z) > 0. && off(p, q).is_some_and(|near| near < own)
            })
        };
        !branch([x, z], [u, v], b) && !branch([u, v], [x, z], a)
    }
    /// 지도의 조각이 본선의 건축한계에 들어가는가.
    fn in_main_clearance(&self, [x, z, u, v]: [f64; 4]) -> bool {
        let (dx, dz) = (u - x, v - z);
        // 간선 승강장이 서는 선로와 수원 북쪽의 측선은 본선에 가까워도 남긴다.
        let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
        let wide = if at_mainline_face(cx, cz) || on_suwon_siding(cx, cz) { 1. } else { 5. };
        let near = || self.envelope.floor(cx, cz, wide, js::hypot(&[dx, dz]), -js::atan2(dx, dz)) != f64::NEG_INFINITY;
        !on_suwon_main(&self.course, [x, z, u, v]) && near() && !self.runs_beside([x, z, u, v])
    }
    /// 1호선이나 신내의 본선과 나란한 따로 된 측선인가. 구내의 선로는 4~5 m 사이로 놓이는데, 여유(5.8 m)로만 가리면 본선 바로 옆의 측선이
    /// 수백 m씩 빠졌다(천안 OSM 624255511, 사진 52847). 더 가까운 칸은 분기기의 것이라 이음이 그린다. 본선은 다른 모형이 그리기도
    /// 하므로 지도에 측선으로 적힌 것과 어느 노선도 달리지 않는 화물 지선만 본다. 선로들 사이의 측선(천안 OSM 624255495)은 이음이
    /// 가까운 선로에 붙이는 곳에서만 그린다. 다른 노선은 신내의 셋째 인입선(`beside_sinnae`)만 살펴보았다.
    fn runs_beside(&self, row: [f64; 4]) -> bool {
        /// 접촉한계: 두 선로의 열차가 서로 닿지 않는 사이.
        const CONTACT: f64 = 3.55;
        #[derive(Default)]
        struct Seen(Mutex<HashMap<[u64; 4], bool>>);
        let c = &*self.course;
        let first = c.line.code.starts_with("K1");
        if WEB_LOOK || !first && c.line.code != "K6" {
            return false;
        }
        let (key, seen) = (row.map(f64::to_bits), c.memo.peek(Seen::default));
        if let Some(known) = seen.0.lock().unwrap().get(&key) {
            return *known;
        }
        let joined = || {
            on_course(c, (row[0] + row[2]) / 2., (row[1] + row[3]) / 2.).is_some_and(|[d, x]| {
                let roads = road_axes(c, d, false);
                yards_between(c, d) || roads.iter().all(|r| x > *r) || roads.iter().all(|r| x < *r)
            })
        };
        // 인천의 3번 선로는 따로 만든 모형이 그려 위의 두 표에 없다. 지도에 있는 같은 선로(OSM 317148744, 317148743)가 그 옆에
        // 한 벌 더 놓이지 않게 한다.
        let modelled = || {
            [(row[0], row[1]), ((row[0] + row[2]) / 2., (row[1] + row[3]) / 2.), (row[2], row[3])].into_iter().any(|(x, z)| {
                on_course(c, x, z).is_some_and(|[d, q]| incheon_spur(c, d).is_some_and(|spur| js::abs(q - spur) < CONTACT))
            })
        };
        let own = || if first { !near_loop(c, row, CONTACT) && joined() && !modelled() } else { beside_sinnae(c, row) };
        let beside = self.envelope.apart(row, CONTACT) && side_way(row) && own();
        seen.0.lock().unwrap().insert(key, beside);
        beside
    }
    /// 부본선과 겹쳐 숨긴 조각의 전선이 지도에 있는 끝까지 오는 것은 아니다.
    fn fouls(&self, row: [f64; 4]) -> bool {
        self.in_main_clearance(row) || loop_row(&self.course, row)
    }
    /// Sidings of one tile that run on into the player's formation.
    pub fn joins(&self, c: &Course, (i, j): Cell, near: f64) -> Vec<Join> {
        let shown = |row| self.piece(row);
        let fouls = |row| self.fouls(row);
        let barred = |row| matches!(self.placed(row), Err(BARRED));
        let ridden = |row| matches!(self.placed(row), Err(RIDDEN));
        let map = YardMap { yards: &self.data.yards, shown: &shown, fouls: &fouls, barred: &barred, ridden: &ridden };
        let mut out = yard_joins(c, &map, i, j, near);
        // 지도의 옆 선로를 따라가다 다른 노선의 본선에 올라타기도 한다(금정). 그 레일은 그 노선이 제 높이에
        // 그린다. 완행이 비키는 대피선은 서동탄에서 오는 상행과 병점 남쪽에서 한 선로를 쓰므로 그 위의 마디는 세지 않는다.
        let refuge = |d: f64, x: f64| crate::seoul::map::l1::held_road(c, d, x > 0.).is_some_and(|road| js::abs(road - x) < 0.6);
        // 두 본선을 잇는 건넘선의 두 끝은 본선 위라, 그 선로를 함께 쓰는 망우선의 레일 위이기도 하다.
        out.retain(|join| crosses_mains(join) || onto_mangu(c, join).is_some() || leaves_mangu(c, join).is_some() || !join.points.iter().any(|&[d, x]| on_other_rails(c, d, x) && !refuge(d, x)));
        out
    }
    /// Whether a mapped side track passes within some metres of a point.
    pub fn siding_near(&self, x: f64, z: f64, room: f64) -> bool {
        let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
        let mut rows = cells.filter_map(|cell| self.data.yards.get(&cell)).flatten();
        rows.any(|&[a, b, u, v]| {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            js::hypot(&[a + t * dx - x, b + t * dz - z]) < room
        })
    }
    /// Whether a side track is drawn within `room` metres of a point, its rails between two levels.
    pub fn siding_drawn(&self, [x, z]: [f64; 2], [low, high]: [f64; 2], room: f64) -> bool {
        // A piece can be drawn a little beside its place on the map.
        const MOVED: f64 = 4.;
        let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
        let mut rows = cells.filter_map(|cell| self.data.yards.get(&cell)).flatten();
        let near = |[a, b, u, v]: [f64; 4]| {
            let (dx, dz) = (u - a, v - b);
            let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
            (t, js::hypot(&[a + t * dx - x, b + t * dz - z]))
        };
        rows.any(|row| {
            if near(*row).1 >= room + MOVED {
                return false;
            }
            let Some(SideTrack { x, z, u, v, y, h }) = self.side_track(*row) else { return false };
            let (t, off) = near([x, z, u, v]);
            off < room && (low..high).contains(&(y + (h - y) * t + 0.593))
        })
    }
    /// 짧은 다리 위에 그려지는 측선이 한 점에서 `room` 안을 지나는가. 그 토막은 구내의 표에 없어 `siding_drawn`이 모른다. 천안 북쪽의
    /// 성정지하도에서는 본선 문형의 기초가 다리 위 측선의 두 레일 사이에 섰다.
    fn deck_drawn(&self, [x, z]: [f64; 2], [low, high]: [f64; 2], room: f64) -> bool {
        let mut near = cells(x, z, 20.).flat_map(super::siding_map::spans).filter(|s| !off_lane(s.row, x, z, room));
        !WEB_LOOK && near.any(|s| self.siding_bridge(s).is_some_and(|t| (low..high).contains(&((t.y + t.h) / 2. + 0.593))))
    }
    /// Rail level of the drawn side track that passes through a point.
    pub fn siding_level(&self, x: f64, z: f64) -> Option<f64> {
        let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
        let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
        let rows = cells.filter_map(|cell| self.data.yards.get(&cell)).flatten();
        // How far along a piece the point is, and how far beside it.
        let on = |&[a, b, u, v]: &[f64; 4]| {
            let (dx, dz) = (u - a, v - b);
            let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            (t, js::hypot(&[a + t * dx - x, b + t * dz - z]))
        };
        // 토막을 감싼 네모에서 0.7 m보다 먼 토막은 거리를 셈하지 않는다.
        let far = |&&[a, b, u, v]: &&[f64; 4]| x < a.min(u) - 0.75 || x > a.max(u) + 0.75 || z < b.min(v) - 0.75 || z > b.max(v) + 0.75;
        let near = rows.filter(|row| !far(row)).map(|row| (on(row), row)).filter(|((_, off), _)| *off < 0.7);
        let ((t, _), row) = near.min_by(|a, b| a.0.1.total_cmp(&b.0.1))?;
        let SideTrack { y, h, .. } = self.side_track(*row)?;
        Some(y + (h - y) * t + 0.593)
    }
    fn shared_bank(&self) -> Option<&Bank> {
        let bank = self.shared_bank.get_or_init(|| {
            let stretch = airport_beside::stretch(&self.course).or_else(|| line_one_beside::stretch(&self.course))?;
            let tracks: Vec<SideTrack> = stretch.cells().flat_map(|cell| self.background_tracks(cell)).collect();
            Bank::new(&self.course, stretch, &tracks, &|x, z| self.surface.ground(x, z), &|x, z, level| self.open_to_bank(x, z, level))
        });
        bank.as_ref()
    }
    /// 배경 선로의 받침이 서는 높이: 땅, 또는 `shared_bank`의 윗면.
    pub fn under_siding(&self, x: f64, z: f64) -> f64 {
        let ground = self.surface.ground(x, z);
        self.shared_bank().and_then(|bank| bank.top(&self.course, x, z)).map_or(ground, |top| js::max(ground, top))
    }
    /// 측선의 옹벽이 비울 지하차도의 자리: 지붕이 있는 굴과, 땅 위의 길로 둔 것.
    pub fn rooms(&self) -> impl Iterator<Item = &Room> {
        self.bores.iter().flat_map(|bore| bore.rooms.iter()).chain(&self.passes)
    }
    /// The mapped side tracks of a 250 m cell. 옹벽과 비탈은 땅까지 내려가므로 그 밑의 지하차도에서는 다 지은 뒤에 잘라 낸다.
    pub fn sidetracks(&self, b: &Batch, cell: Cell) {
        /// 칸에 적힌 측선이 칸의 밖으로 나가는 거리보다 넉넉하다.
        const OUT: f64 = 60.;
        // 짧은 다리는 밑으로 내려가는 벽이 없고, 자르면 보가 뚫린다.
        for track in self.siding_bridges(cell) {
            self.sidetrack(b, [track.x, track.z, track.u, track.v], track, true);
        }
        let [low, high] = [0, 1].map(|k| [cell.0, cell.1].map(|v| f64::from(v + k) * 250. + if k == 0 { -OUT } else { OUT }));
        let rooms: Vec<&Room> = self.rooms().filter(|room| !WEB_LOOK && room.over(low, high)).collect();
        if rooms.is_empty() {
            return self.draw_sidetracks(b, cell);
        }
        let mut own = Batch::new(&b.course, &b.kit, b.name);
        own.streets = b.streets.clone();
        self.draw_sidetracks(&own, cell);
        let mut model = own.finish();
        clear(&mut model, &rooms);
        b.append(model);
    }
    fn draw_sidetracks(&self, b: &Batch, cell: Cell) {
        if let Some(bank) = self.shared_bank() {
            bank.draw(b, cell);
        }
        for &row in self.data.yards.get(&cell).into_iter().flatten() {
            if let Some(track) = self.side_track(row) {
                self.sidetrack(b, row, track, false);
            }
            self.floor_past(b, row);
        }
        if !WEB_LOOK {
            asan_viaduct::draw(b, &PAVING, cell, &|x, z| self.high_foot(x, z));
        }
        // 다른 선로의 위에서 끝나는 노반은 바닥판이라 비탈을 두지 않는다.
        let bank = |at: [f64; 2], out: [f64; 2], rail: f64| {
            let row = [at[0], at[1], at[0] + out[0] * 5., at[1] + out[1] * 5.];
            if !WEB_LOOK && self.bed_parts(row, rail - 0.593, rail - 0.593).iter().all(|part| part.1.is_none()) {
                draw_end(b, &PAVING, &|x: f64, z: f64| self.under_siding(x, z), at, out, rail - 0.593, &|x, z, level| self.open_to_bank(x, z, level));
            }
        };
        super::siding_ends::siding_ends(b, cell, |x, z| self.siding_level(x, z), bank);
        super::props::placing::track_ends(b, cell, |x, z| self.siding_level(x, z));
        let clear = |x: f64, z: f64| self.envelope.floor(x, z, 1.2, 1.2, 0.) == f64::NEG_INFINITY;
        yard_portals(b, cell, &|x, z| self.formation(x, z), &clear);
        if !WEB_LOOK {
            let rail = |x: f64, z: f64| self.siding_level(x, z).unwrap_or_else(|| self.formation(x, z) + 0.593);
            // 승강장의 가장자리는 선로에서 1.7 m라, 짓지 않는 것은 선로가 섬 안을 지나는 곳뿐이다.
            // 서울 급행의 장면에서는 1번과 2번의 섬을 급행의 역이 그린다.
            let own = seoul_bay(&self.course).is_some();
            let clear = |x: f64, z: f64| !self.envelope.on_track(x, z, 1.95) && !(own && on_express_island(x, z));
            mainline_islands(b, cell, &rail, &clear);
        }
    }
    /// 배경 선로 한 칸을 밑이 땅인 토막과 다른 선로의 위를 건너는 토막으로 나눈다. 토막은 칸의 길이에 대한
    /// 몫이고, 건너는 토막에는 받침이 내려갈 수 있는 가장 낮은 높이가 붙는다. 땅속 깊이 지나는 선로는 세지 않는다.
    fn bed_parts(&self, row: [f64; 4], y: f64, h: f64) -> Vec<([f64; 2], Option<f64>)> {
        let length = js::hypot(&[row[2] - row[0], row[3] - row[1]]);
        let mut under = self.envelope.under(row, js::min(y, h) + 0.593, OVER_ROAD);
        under.retain(|p| self.surface.ground(p.x, p.z) < p.rail + ROAD_ROOF);
        let Some(roof) = under.iter().map(|p| p.rail + ROAD_ROOF).reduce(js::max) else {
            return vec![([0., 1.], None)];
        };
        let from = under.iter().map(|p| p.along).fold(f64::INFINITY, js::min) - OVER_ROAD;
        let to = under.iter().map(|p| p.along).fold(f64::NEG_INFINITY, js::max) + OVER_ROAD;
        // 칸의 끝에 1 m도 남지 않으면 땅에 닿는 토막을 따로 두지 않는다.
        let from = if from < 1. { 0. } else { from / length };
        let to = if to > length - 1. { 1. } else { to / length };
        if from >= 1. || to <= 0. {
            return vec![([0., 1.], None)];
        }
        let mut out = vec![([from, to], Some(roof))];
        if from > 0. {
            out.insert(0, ([0., from], None));
        }
        if to < 1. {
            out.push(([to, 1.], None));
        }
        out
    }
    /// 이 칸의 배경 선로 가운데 다른 선로의 위를 건너는 토막들: 두 끝, 토막의 레일 높이, 받침의 가장 낮은 높이.
    pub fn over_roads(&self, cell: Cell) -> Vec<([f64; 4], f64, f64)> {
        let mut out = vec![];
        for SideTrack { x, z, u, v, y, h } in self.background_tracks(cell) {
            for ([s, t], roof) in self.bed_parts([x, z, u, v], y, h) {
                let Some(roof) = roof else { continue };
                let row = [mix(x, u, s), mix(z, v, s), mix(x, u, t), mix(z, v, t)];
                out.push((row, mix(y, h, (s + t) / 2.) + 0.593, roof));
            }
        }
        out
    }
    /// 옆 선로가 짧은 다리로 건너는 자리. 지도의 토막에는 다리가 없어 선로가 다리 앞뒤에서 끊긴다.
    /// 양 끝의 선로를 이 장면이 그릴 때만 그 높이를 이어 놓는다.
    pub fn siding_bridges(&self, cell: Cell) -> Vec<SideTrack> {
        if WEB_LOOK {
            return vec![];
        }
        super::siding_map::spans(cell).iter().filter_map(|span| self.siding_bridge(span)).collect()
    }
    fn siding_bridge(&self, span: &SidingSpan) -> Option<SideTrack> {
        let group = super::siding_map::bridges(span.group);
        // 기지 인입선의 무리에서는 긴 다리만 그린다. 짧은 것은 본선에 붙는 건넘선이라 본선 앞에서 끊긴다.
        let lead = group.lead();
        if lead && !group.long(span.way) {
            return None;
        }
        // 다리 끝이 이 장면의 본선에 붙기도 한다.
        let high = group.high(span.way);
        let ground = |[x, z]: [f64; 2]| {
            // 고속선은 땅의 선로에 닿지 않아 높이를 따로 정한다.
            if high {
                return Some(asan_viaduct::RAIL);
            }
            let near = || siding_leads::beside_end(&self.course, [x, z], self.envelope.adjacent(x, z));
            let main = || Some(near()).filter(|p| p.distance < group.room([x, z])).map(|p| p.height);
            self.siding_level(x, z).or_else(main)
        };
        let seen = self.course.memo.peek(BridgeLevels::default);
        let known = seen.0.lock().unwrap().get(&span.group).cloned();
        let levels = known.unwrap_or_else(|| {
            let levels = Arc::new(group.levels(ground));
            seen.0.lock().unwrap().insert(span.group, levels.clone());
            levels
        });
        let [first, last] = levels[span.way]?;
        let long = group.length(span.way);
        // 본선들을 넘는 다리는 그 본선들을 그리는 장면에만 놓는다.
        let over = match group.crossing(span.way) {
            Some(stretch) => Some((stretch, self.crest(span)?)),
            None => None,
        };
        if long < 0.4 || js::abs(last - first) > 0.4 + 0.03 * long {
            return None;
        }
        let row = span.row;
        let [x, z, u, v] = row;
        let rails = match over {
            Some((stretch, crest)) => span.part.map(|t| siding_leads::climb(t * long, long, stretch, [first, last], crest)),
            None => group.rails(span, [first, last], |x, z| siding_leads::beside_line_one(&self.course, x, z, self.envelope.adjacent(x, z))),
        };
        let [y, h] = rails.map(|rail| rail - 0.593);
        let near = self.envelope.adjacent((x + u) / 2., (z + v) / 2.);
        let beside = near.distance > 20. || js::abs(near.height - y - 0.593) < 5.;
        let drawn = self.on_junction((x + u) / 2., (y + h) / 2. + 0.593, (z + v) / 2., true);
        // 인입선은 본선의 상판에 붙어 달리므로, 열차에 닿을 만큼 가까운 토막과 대피선이 대신하는 토막만 뺀다.
        let own = || self.envelope.on_track((x + u) / 2., (z + v) / 2., siding_leads::SAME) || loop_row(&self.course, row);
        // 본선 옆에 따로 선 긴 고가는 승강장이 서는 자리에 걸려도 남긴다. 가능에서는 안쪽 고가가 상행에서 14 m 안으로 들어오는 데부터
        // 승강장의 여유에 걸려 끊겼다.
        let stands = || group.aside(span.way).is_some() && !loop_row(&self.course, row) && !self.envelope.by_track(row, 5.);
        let fouls = if lead { own() } else { beside && self.fouls(row) && !stands() };
        // 위를 넘는 토막은 밑의 본선과 같은 자리에 있어도 다른 선로다.
        let above = over.is_some() && near.distance < 60. && y + 0.593 - near.height > 5.;
        let taken = drawn || !above && (fouls || neighbour_mapped(&self.course, row) || parted_mapped(&self.course, row));
        (js::hypot(&[u - x, v - z]) > 0.1 && !taken).then_some(SideTrack { x, z, u, v, y, h })
    }
    /// 본선들을 넘는 인입선의 높이. 그 본선들을 이 장면이 그리지 않으면 없다.
    fn crest(&self, span: &SidingSpan) -> Option<f64> {
        let seen = self.course.memo.peek(BridgeLevels::default);
        let key = (span.group, span.way);
        if let Some(known) = seen.1.lock().unwrap().get(&key) {
            return *known;
        }
        let below = super::siding_map::bridges(span.group).over(span.way).into_iter().map(|[x, z]| self.envelope.adjacent(x, z));
        let crest = below.filter(|p| p.distance < 2.5).map(|p| p.height).reduce(js::max).map(|rail| rail + siding_leads::RISE);
        seen.1.lock().unwrap().insert(key, crest);
        crest
    }
    /// 지도의 조각이나 다리의 토막이 그려진 모습.
    fn piece(&self, row: [f64; 4]) -> Option<Piece> {
        let span = if WEB_LOOK { None } else { super::siding_map::span_of(row) };
        let track = span.map_or_else(|| self.side_track(row), |span| self.siding_bridge(span));
        track.map(|SideTrack { x, z, u, v, y, h }| Piece { x, z, u, v, y, h })
    }
    /// 측선의 전차선이 이 칸의 두 끝에서 끝나는지. 전선이 있는 칸이 그려져 이어지거나, 본선이나 그리로
    /// 드는 선로가 그 자리를 넘겨받으면 끝나지 않는다.
    fn wire_ends(&self, row: [f64; 4]) -> [bool; 2] {
        let shown = |row| self.piece(row);
        let fouls = |row| self.fouls(row);
        let barred = |row| matches!(self.placed(row), Err(BARRED));
        let ridden = |row| matches!(self.placed(row), Err(RIDDEN));
        let map = YardMap { yards: &self.data.yards, shown: &shown, fouls: &fouls, barred: &barred, ridden: &ridden };
        [false, true].map(|end| {
            let [x, z] = if end { [row[2], row[3]] } else { [row[0], row[1]] };
            // 넓은 구내에 맞추어 옮긴 토막은 그린 자리에서 전철화 여부와 끝의 접촉을 모두 확인한다.
            // 성환에서는 같은 지도 마디의 이웃이 비전화 선로 쪽으로 옮겨져 전선이 그려지지 않았다. 이웃은 지도의 마디로 찾고,
            // 닿는지는 두 조각을 그린 끝끼리 잰다. 옮긴 끝을 지도의 마디와 재면 옮긴 선로의 마디마다 전선이 끝난 것이 된다.
            let tip = shown(row).map_or([x, z], |p| if end { [p.u, p.v] } else { [p.x, p.z] });
            let meets = |p: f64, q: f64| js::hypot(&[p - tip[0], q - tip[1]]) < 0.05;
            let on = |next: &[f64; 4]| {
                if *next == row {
                    return false;
                }
                let Some(p) = shown(*next) else { return false };
                let other = [p.x, p.z, p.u, p.v];
                other != row && wire_fed(other) && (meets(p.x, p.z) || meets(p.u, p.v))
            };
            let blocked = |next: &[f64; 4]| *next != row && self.in_main_clearance(*next) && shown(*next).is_none();
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let mut cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            // 짧은 다리는 칸의 표에 없다. 그 끝은 표의 자리와 몇 cm 다를 수 있다.
            let mut bridged = || {
                cells.any(|cell| {
                    super::siding_map::spans(cell).iter().any(|span| {
                        let [a, b, u, v] = span.row;
                        let near = js::min(js::hypot(&[a - x, b - z]), js::hypot(&[u - x, v - z])) < 0.05;
                        near && span.row != row && wire_fed(span.row) && self.siding_bridge(span).is_some()
                    })
                })
            };
            let next = || joined(&self.data.yards, x, z);
            // 끝역 너머의 본선에 맡긴 이웃의 전선은 본선의 것이 잇는다.
            let carried = |next: &[f64; 4]| *next != row && matches!(self.placed(*next), Err(CARRIED));
            if next().any(on) || bridged() || next().any(carried) {
                return false;
            }
            !next().any(blocked) || !led_on(&self.course, &map, row, end, &|d| road_axes(&self.course, d, false))
        })
    }
    /// 옆 선로의 둑이 `level`까지 덮어도 되는 자리인가. 길과 물, 그보다 낮은 선로, 승강장 밑의 계단을 덮지 않는다.
    /// 광운대에서는 망우선 승강장에 붙은 측선(425374187)의 자갈 비탈이 그 승강장의 계단 속으로 내려왔다.
    fn open_to_bank(&self, x: f64, z: f64, level: f64) -> bool {
        // 침목의 반너비에 자갈의 어깨를 더한 값이다.
        const TRACK: f64 = 1.7;
        if self.surface.over_stairs(x, z) {
            return false;
        }
        let main = self.envelope.adjacent(x, z);
        if main.distance < TRACK + 0.7 && level > main.height - 0.45 {
            return false;
        }
        let low = |&[a, b, u, v]: &[f64; 4]| {
            // 조각은 20 m를 넘지 않는다.
            if js::abs(a - x) > 24. || js::abs(b - z) > 24. || off_lane([a, b, u, v], x, z, TRACK) {
                return false;
            }
            let (dx, dz) = (u - a, v - b);
            let t = ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.);
            let t = js::max(0., js::min(1., t));
            level > mix(self.formation(a, b), self.formation(u, v), t) + 0.14
        };
        cells(x, z, 24.).filter_map(|cell| self.data.yards.get(&cell)).all(|rows| !rows.iter().any(&low))
            && !self.water(x, z)
            && cells(x, z, 50.).all(|cell| self.roads.cell(cell).map(|id| &self.roads[id]).all(|r| buried(r) || off_lane([r.x, r.z, r.u, r.v], x, z, r.width * 0.5 + 0.3)))
    }
    /// 이 토막의 레일이 놓이는 곡선. 두 끝에서, 그려지는 이웃 토막과 방향이 이어진다.
    fn siding_curve(&self, map: [f64; 4], [x, z, u, v]: [f64; 4], straight: bool) -> Curve {
        let ends = [[x, z], [u, v]];
        // 옮긴 두 조각이 만나는 끝은 저마다 셈해 아주 조금 다를 수 있다.
        let same = |a: [f64; 2], b: [f64; 2]| js::hypot(&[a[0] - b[0], a[1] - b[1]]) < 0.02;
        let away = |from: [f64; 2], to: [f64; 2]| {
            let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
            let long = js::hypot(&[dx, dz]);
            [dx / long, dz / long]
        };
        let out = [0, 1].map(|end| {
            let (at, own) = (ends[end], away(ends[end], ends[1 - end]));
            if straight {
                return own;
            }
            // 대피선 위의 끝은 이웃 토막이 아니라 열차가 달리는 방향을 따른다.
            if let Some(way) = refuge_way(&self.course, at, own).or_else(|| airport_beside::way(&self.course, at, own)) {
                return way;
            }
            let others: Vec<[f64; 2]> = joined(&self.data.yards, map[2 * end], map[2 * end + 1])
                .filter(|r| **r != map)
                .filter_map(|r| self.piece(*r))
                .filter_map(|p| match ([p.x, p.z], [p.u, p.v]) {
                    (a, b) if same(a, at) => Some(b),
                    (a, b) if same(b, at) => Some(a),
                    _ => None,
                })
                .filter(|far| *far != ends[1 - end])
                .map(|far| away(at, far))
                .collect();
            way_out(own, &others)
        });
        Curve::new(ends, out)
    }
    /// 지도의 토막이 그려진 칸과 그 곡선.
    fn siding_road(&self, map: [f64; 4]) -> Option<SidingRoad> {
        let Piece { x, z, u, v, y, h } = self.piece(map)?;
        let row = [x, z, u, v];
        // 다리 위의 레일은 곧게 놓는다.
        let straight = WEB_LOOK || super::siding_map::span_of(map).is_some();
        Some(SidingRoad { row, curve: self.siding_curve(map, row, straight), rise: [y, h] })
    }
    /// 지도의 한 점에서 `reach` 안에 그려지는 측선들.
    pub fn sidings_about(&self, [x, z]: [f64; 2], reach: f64) -> Vec<SidingRoad> {
        let rows = cells(x, z, reach).filter_map(|cell| self.data.yards.get(&cell)).flatten().filter(|r| !off_lane(**r, x, z, reach));
        rows.filter_map(|r| self.siding_road(*r)).collect()
    }
    /// 배경 선로의 가운데까지 `room`이 비는가. 검암 둘레에서는 공항철도의 선로를 지도의 자리에서 1.1 m까지 옮겨 그리므로, 옮긴
    /// 자리에서 잰다. 지도의 자리로 재면 전주가 옮겨 온 선로의 1.4 m 옆에 선다.
    fn sidings_clear(&self, x: f64, z: f64, room: f64) -> bool {
        if airport_beside::on_line(&self.course, x, z).is_none() {
            return sidetrack_clear(&self.data.yards, x, z, room);
        }
        // 한 토막은 18 m쯤이라, 가운데가 이보다 멀면 닿지 않는다.
        let near = |r: &&[f64; 4]| js::abs((r[0] + r[2]) / 2. - x) < 14. && js::abs((r[1] + r[3]) / 2. - z) < 14.;
        let mut rows = cells(x, z, 14.).filter_map(|cell| self.data.yards.get(&cell)).flatten().filter(near);
        rows.all(|r| off_lane(self.piece(*r).map_or(*r, |p| [p.x, p.z, p.u, p.v]), x, z, room))
    }
    /// 측선의 전주가 이 자리에 설 수 있는가. `room`은 측선의 가운데까지 비울 거리다(`CLEAR`).
    fn mast_room(&self, x: f64, z: f64, room: f64) -> bool {
        self.envelope.floor(x, z, 1.52, 1.52, 0.) == f64::NEG_INFINITY
            && self.sidings_clear(x, z, room)
            && !on_platform(&self.course, x, z)
            // 공항철도 검암의 전차선은 역의 지붕에 매달린다.
            && !airport_beside::in_station(&self.course, x, z, 0.4)
            && !on_island(&self.course, x, z)
            && !on_suwon_island(&self.course, x, z)
            && (WEB_LOOK || !on_cheonan_island(&self.course, x, z))
            && !cheongnyangni_yard::on_mainline_island(x, z)
            && !under_flyover(&self.course, x, z)
            && (WEB_LOOK || !on_mainline_island(x, z, 0.3))
    }
    /// 토막의 `end` 쪽 끝에 전주가 서는가. 고른 자리가 막혔으면 같은 전주의 다음 자리로 옮긴다. 옆 측선을 넉넉히 비우는 자리를
    /// 모두 본 뒤에 좁은 자리를 본다.
    fn siding_mast(&self, row: [f64; 4], end: usize, bridge: bool, span: f64) -> bool {
        if WEB_LOOK {
            return end == 0 && span > 6.;
        }
        if bridge {
            let Some(deck) = super::siding_map::span_of(row).filter(|_| end == 0) else { return false };
            return on_bridge(super::siding_map::bridges(deck.group).length(deck.way), deck.part);
        }
        let masts = self.course.memo.peek(SidingMasts::default);
        let Some(places) = masts.at(&self.data.yards, row, end) else { return false };
        for (room, close) in [(CLEAR[0], false), (CLEAR[0], true), (CLEAR[1], false)] {
            for &(own, at) in places.iter() {
                let asked = own == row && at == end;
                let [x, z, u, v] = self.piece(own).map_or(own, |p| [p.x, p.z, p.u, p.v]);
                // 문형 빔이 전선을 받치는 자리에는 전주가 더 필요하지 않다.
                if under_portals((x + u) / 2., (z + v) / 2.) {
                    break;
                }
                let long = js::hypot(&[u - x, v - z]);
                let (nx, nz) = ((v - z) / long, (x - u) / long);
                let (ex, ez) = if at == 0 { (x, z) } else { (u, v) };
                let free = |q: f64| self.mast_room(ex + nx * q, ez + nz * q, room);
                let open = if close { between_shoulders(SHOULDERS[0]).any(free) } else { SHOULDERS.into_iter().any(free) };
                if open && (asked || wire_fed(own) && self.piece(own).is_some()) {
                    return asked;
                }
            }
        }
        false
    }
    /// 칸의 `end` 쪽 끝이 `DEPOT_BEAMS`의 마디이면 거기 놓을 빔. 마디를 나누는 두 칸 가운데 기지 쪽 칸이 놓는다. `at`과 `level`은 그
    /// 끝의 자리와 노반, `normal`은 옆 방향이다. 신내기지의 유치선들은 여러 선로를 건너는 빔에 전선이 매여 있다(사진 45529). 승강장
    /// 옆의 사진은 없어 이 자리에 둔 것과 그 꼴은 추정이다.
    fn depot_beam(&self, map: [f64; 4], end: usize, [x, z]: [f64; 2], [nx, nz]: [f64; 2], level: f64) -> Option<DepotBeam> {
        /// 본선에서 승강장 지붕의 옆면까지(stations/sinnae.rs `open_side`)와, 빔이 그 속으로 들어가는 길이.
        const EAVES: f64 = 3.2;
        const INTO: f64 = 0.05;
        /// 두 레일의 높이 차가 이 안이면 빔의 두 켜가 모두 옆면에 닿는다.
        const LEVEL: std::ops::Range<f64> = -0.05..0.5;
        let (own, other) = ([map[2 * end], map[2 * end + 1]], map[2 * (1 - end)]);
        let here = |p: &[f64; 2]| js::hypot(&[p[0] - own[0], p[1] - own[1]]) < 0.05;
        if WEB_LOOK || other < own[0] || !DEPOT_BEAMS.iter().any(here) {
            return None;
        }
        // 기지는 본선의 북쪽이다.
        let side = if nz < 0. { 1. } else { -1. };
        let post = js::through(6.4, 16., 0.6).map(|q| side * q).find(|q| self.mast_room(x + nx * q, z + nz * q, CLEAR[0]))?;
        let c = &*self.course;
        let hall = c.stations.iter().find(|s| c.line.code == "K6" && s.stop.code == "648").and_then(|st| {
            // 노선이 끝난 너머라 `on_course`로는 찾지 못한다.
            let [d, q] = from_course(c, x, z, st.d);
            (js::abs(d - st.d) < st.half && LEVEL.contains(&(level + RAIL_TOP - c.frame(d).y))).then(|| js::abs(q) - EAVES + INTO)
        });
        let mut hung = vec![[0., 0.]];
        for row in cells(x, z, 24.).filter_map(|cell| self.data.yards.get(&cell)).flatten().filter(|r| !off_lane(**r, x, z, js::abs(post)) && wire_fed(**r)) {
            let Some(p) = self.piece(*row) else { continue };
            // 옆으로 잰 자리와 선로를 따라 잰 자리.
            let to = |u: f64, v: f64| [(u - x) * nx + (v - z) * nz, (u - x) * nz - (v - z) * nx];
            let ([q, s], [r, t]) = (to(p.x, p.z), to(p.u, p.v));
            if (s < 0.) == (t < 0.) {
                continue;
            }
            let k = s / (s - t);
            let (at, rise) = (mix(q, r, k), mix(p.y, p.h, k) - level);
            if at * side > 1. && at * side < js::abs(post) && js::abs(rise) < 0.2 {
                hung.push([at, rise]);
            }
        }
        Some(DepotBeam { post, near: -side * hall.unwrap_or(0.6), hung })
    }
    /// 달리는 두 선로 사이에 놓인 본선에서, 문형의 빔 밑인데 어깨에 기둥 설 틈이 없는 자리(칸의 가운데에서 잰 몫)와 노반에서 잰 빔의
    /// 높이. 수원 상행은 급행의 8번과 나란한 170 m에서 어느 기둥도 서지 못해, 전선이 받침 없이 지났다.
    fn beam_drops(&self, [x, z, u, v]: [f64; 4], [y, h]: [f64; 2]) -> Vec<[f64; 2]> {
        let own = &*self.course;
        let Some([d, _]) = on_course(own, x, z) else { return vec![] };
        // 문형은 줄기의 격자에 선다. 거리의 처음이 다른 서동탄행의 선형으로 재면 막대가 빔에서 벗어난다.
        let c = crate::seoul::map::l1::under(own, d).map_or(own, |(trunk, _)| trunk);
        let (Some([a, p]), Some([e, q])) = (on_course(c, x, z), on_course(c, u, v)) else { return vec![] };
        let long = js::hypot(&[u - x, v - z]);
        let (nx, nz) = ((v - z) / long, (x - u) / long);
        let mut out = vec![];
        supports_on(c, js::min(a, e) - 12., js::max(a, e) + 12., |d, _| {
            // 문형은 건널목을 비켜 선다.
            let d = off_the_road(c, d);
            let t = (d - a) / (e - a);
            let across = mix(p, q, t);
            if !(0. ..1.).contains(&t) || across * (across - gap_at(c, d)) >= 0. {
                return;
            }
            let (ex, ez) = (mix(x, u, t), mix(z, v, t));
            if SHOULDERS.iter().any(|q| self.mast_room(ex + nx * q, ez + nz * q, CLEAR[1])) {
                return;
            }
            // 빔의 아랫면(catenary.rs의 `beam_level`).
            let tall = matches!(support_type(c, d), SupportType::Crossbeam | SupportType::Low) && tall_beams(c, d);
            out.push([t - 0.5, c.frame(d).y + if tall { 7.1 } else { 6.36 } - mix(y, h, t)]);
        });
        out
    }
    /// 기지 인입선의 토막 뒤쪽 끝에 서는 기둥. 길과, 밑을 지나는 선로를 비킨다.
    fn lead_pier(&self, b: &Batch, row: [f64; 4], y: f64) {
        let Some(span) = super::siding_map::span_of(row) else { return };
        let group = super::siding_map::bridges(span.group);
        if !group.long(span.way) || !siding_leads::stands(group.length(span.way), span.part) {
            return;
        }
        /// 기둥의 밑이 땅속으로 내려가는 깊이(`siding_leads::draw_pier`)와, 폭 1.5 m인 기둥의 가운데에서 모서리까지.
        const FOOT: f64 = 0.8;
        const CORNER: f64 = 1.06;
        let [a, c, x, z] = row;
        // 옹벽 사이의 지하차도는 지붕 위에만 설 수 있다. 땅 위에 둔 것은 여느 길처럼 비킨다. 가능의 교외선 고가의 기둥이 흥선지하차도
        // 한가운데에 서 있었다.
        let clear = |id: RoadId| {
            let r = &self.roads[id];
            buried(r) && self.grade.trenches.contains_key(&id) || off_lane([r.x, r.z, r.u, r.v], x, z, r.width * 0.5 + 1.3)
        };
        let foot = self.surface.ground(x, z) - FOOT;
        let bored = self.bores.iter().any(|bore| {
            let (gap, roof) = bore.near(x, z);
            gap < CORNER && roof.is_none_or(|roof| foot < roof)
        });
        let free = !bored
            && !self.envelope.road_below(x, z, y + 0.593)
            && sidetrack_clear(&self.data.yards, x, z, 2.6)
            && cells(x, z, 50.).all(|cell| self.roads.cell(cell).all(clear));
        if free {
            let long = js::hypot(&[x - a, z - c]);
            siding_leads::draw_pier(b, &PAVING, [x, z], [(x - a) / long, (z - c) / long], y, self.surface.ground(x, z));
        }
    }
    /// 아산의 고속선 고가의 기둥이 설 수 있으면 그 자리의 땅 높이. 1호선의 역과 선로, 길, 물을 비킨다.
    fn high_foot(&self, x: f64, z: f64) -> Option<f64> {
        let clear = |r: &Road| buried(r) || off_lane([r.x, r.z, r.u, r.v], x, z, r.width * 0.5 + 1.3);
        let free = !asan_viaduct::in_station(x, z)
            && !self.envelope.road_below(x, z, asan_viaduct::RAIL)
            && !self.water(x, z)
            && cells(x, z, 50.).all(|cell| self.roads.cell(cell).all(|id| clear(&self.roads[id])));
        free.then(|| self.surface.ground(x, z))
    }
    /// 위를 지나는 굴의 지붕. 이 조각의 받침은 거기까지만 내려간다.
    fn roof_under(&self, [x, z, u, v]: [f64; 4], y: f64, h: f64) -> Option<f64> {
        let roof = if self.course.track.han.is_some() && y > 25. { underpass_roof((x + u) / 2., (z + v) / 2.) } else { None };
        roof.or_else(|| super::byeongjeom_dive::roof_under(&self.course, [x, z, u, v], js::min(y, h)))
    }
    /// 지도의 측선 한 칸에 비탈이 설 수 있는 쪽. 다른 선로의 위를 건너는 칸은 옹벽이 받친다.
    fn bank_sides(&self, map: [f64; 4]) -> usize {
        let key = map.map(f64::to_bits);
        if let Some(known) = self.banks.lock().unwrap().get(&key) {
            return *known;
        }
        let sides = self.side_track(map).map_or(0, |SideTrack { x, z, u, v, y, h }| {
            let row = [x, z, u, v];
            let over = self.roof_under(row, y, h).is_some() || self.bed_parts(row, y, h).iter().any(|part| part.1.is_some());
            if over { 0 } else { bank_sides(&|x: f64, z: f64| self.under_siding(x, z), row, y, h, &|x, z, level| self.open_to_bank(x, z, level)) }
        });
        self.banks.lock().unwrap().insert(key, sides);
        sides
    }
    /// 측선 한 칸의 옆을 지나는 이음들과, 노선에서 잰 그 칸의 거리. 노선에서 먼 칸에는 없다.
    fn joins_along(&self, [x, z, u, v]: [f64; 4]) -> (f64, Vec<Join>) {
        let reach = js::hypot(&[u - x, v - z]) / 2. + 2.;
        let near = on_course(&self.course, (x + u) / 2., (z + v) / 2.);
        near.map_or((0., vec![]), |[d, _]| (d, joins_between(&self.course, d - reach, d + reach)))
    }
    /// 끝역 너머로 이 칸과 오른쪽의 측선 사이에 이어지는 자갈 바닥.
    fn floor_past(&self, b: &Batch, row: [f64; 4]) {
        /// 이보다 먼 칸은 넘기는 자리의 바닥에 닿지 않는다.
        const FAR: f64 = 160.;
        /// 옆 칸을 찾는 거리. 한 칸은 18 m쯤이고 두 선로는 12 m까지 떨어져 있다.
        const BESIDE: f64 = 40.;
        let Some([d, _]) = crate::seoul::map::terminal_yards::floor_end(&self.course) else { return };
        let (f, x, z) = (self.course.frame(d), (row[0] + row[2]) / 2., (row[1] + row[3]) / 2.);
        if js::hypot(&[x - f.x, z - f.z]) > FAR {
            return;
        }
        let lane = |r: [f64; 4]| (r, [self.formation(r[0], r[1]), self.formation(r[2], r[3])]);
        let near = |r: &[f64; 4]| *r != row && js::hypot(&[(r[0] + r[2]) / 2. - x, (r[1] + r[3]) / 2. - z]) < BESIDE;
        let others: Vec<_> = cells(x, z, BESIDE).filter_map(|cell| self.data.yards.get(&cell)).flatten().copied().filter(near).map(lane).collect();
        let ground = |x: f64, z: f64| self.surface.ground(x, z);
        super::siding_floor::lay(b, super::siding_floor::past_floors(&self.course, lane(row), &others, &ground), &ground);
    }
    /// `at`에서 `way`의 옆으로 이음까지의 거리(`siding_forks::level_beside`의 방향). 레일의 높이가 `rail`과 다르거나 이음이 거기까지
    /// 오지 않으면 없다. `near`는 노선에서 가까운 거리다.
    fn join_beside(&self, join: &Join, near: f64, at: [f64; 2], way: [f64; 2], rail: f64) -> Option<f64> {
        let c = &*self.course;
        let [d, _] = from_course(c, at[0], at[1], near);
        let (first, last) = (join.points[0][0], join.points[join.points.len() - 1][0]);
        if !(first..=last).contains(&d) || js::abs(c.frame(d).y + rise_at(c, join, d) - rail) >= 0.2 {
            return None;
        }
        let p = c.place(d, join_offset(join, d) * c.layout_sign(d), 0.);
        Some((p.x - at[0]) * way[1] - (p.z - at[1]) * way[0])
    }
    /// `map`: 지도의 조각. 옮겨 그리는 조각의 이웃은 지도의 자리로 찾는다.
    /// `bridge`: 밑을 채우지 않고 바닥판과 양옆의 보로 받친다.
    fn sidetrack(&self, b: &Batch, map: [f64; 4], SideTrack { x, z, u, v, y, h }: SideTrack, bridge: bool) {
        let (dx, dz, cx, cz) = (u - x, v - z, (x + u) / 2., (z + v) / 2.);
        let length = js::hypot(&[dx, dz]);
        let mut dir = v3(dx, h - y, dz);
        let span = dir.length();
        dir.normalize();
        let normal = v3(dz / length, 0., -dx / length);
        let up = *v3(0., 0., 0.).cross_vectors(dir, normal);
        let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(normal, up, dir));
        let block = |key: Mat, t: f64, q: f64, level: f64, size: Vector3, color: u32| {
            let mut p = v3(cx, (y + h) * 0.5 + level, cz);
            p.add_scaled_vector(dir, t).add_scaled_vector(normal, q);
            b.add(&PAVING, key, Matrix4::new().compose(p, turn, size), color);
        };
        let roof = self.roof_under([x, z, u, v], y, h);
        let part = |t: f64| (mix(x, u, t), mix(z, v, t), mix(y, h, t));
        let curve = self.siding_curve(map, [x, z, u, v], WEB_LOOK || bridge);
        let own = SidingRoad { row: [x, z, u, v], curve, rise: [y, h] };
        // 침목이 겹칠 만큼 가까운 옆 측선. 짧은 다리는 칸의 표에 없어 따로 더한다.
        let others: Vec<SidingRoad> = if !WEB_LOOK {
            let ground = cells(cx, cz, 72.).filter_map(|cell| self.data.yards.get(&cell)).flatten().copied();
            let rows = ground.chain(cells(cx, cz, 72.).flat_map(super::siding_map::spans).map(|span| span.row));
            let near = |r: &[f64; 4]| js::abs(r[0] + r[2] - 2. * cx) < 144. && js::abs(r[1] + r[3] - 2. * cz) < 144.;
            let rows: Vec<_> = rows.filter(near).collect();
            siding_forks::apart_from(own.row, siding_forks::around(own.row, &rows).into_iter().filter_map(|r| self.siding_road(r)))
        } else {
            vec![]
        };
        // 분기기와 건넘선에서 이만큼 가까운 선로 쪽에는 자갈을 침목보다 낮고 평평하게 둔다. 둔덕이나 이어진 자갈은 침목의 윗면보다
        // 3~8 cm 높아, 갈라지는 두 선로가 서로의 침목을 묻고 레일만 남았다. 본선의 둔덕이 다 서는 거리와 같다.
        const APART: f64 = 3.4;
        // 본선의 여유에 걸려 숨은 갈래는 이음이 그리므로 `others`에 없다. 세지 않으면 이 측선의 둔덕이 이음의 안쪽 레일과 침목 절반을 덮는다
        // (의정부 남쪽의 OSM 455657956과 455657960).
        let (near, joins) = if WEB_LOOK || bridge { (0., vec![]) } else { self.joins_along(own.row) };
        let pressed = |side: f64| {
            !WEB_LOOK && (0..=8).map(|k| f64::from(k) / 8.).any(|t| {
                let (at, way, level) = (own.curve.at(t), own.curve.way(t), mix(y, h, t));
                let siding = |road: &SidingRoad| siding_forks::level_beside(road, at, way, level).is_some_and(|off| (0.05..APART).contains(&(off * side)));
                // 그쪽으로 `APART`까지에 드는 원 안에 달리는 노선의 선로가 있는가.
                let (px, pz) = (at[0] + way[1] * side * APART / 2., at[1] - way[0] * side * APART / 2.);
                let main = || self.envelope.on_track(px, pz, APART / 2.) && js::abs(self.envelope.adjacent(px, pz).height - level - RAIL_TOP) < 0.2;
                let join = |join: &Join| self.join_beside(join, near, at, way, level + RAIL_TOP).is_some_and(|off| (0.05..APART).contains(&(off * side)));
                others.iter().any(siding) || main() || joins.iter().any(join)
            })
        };
        // 5 m 안에 나란한 선로가 있으면 둔덕 없이 자갈이 이어진다(병점기지 56049, 56054, 신내기지 20925).
        let edges = [-1., 1.].map(|side| {
            let (px, pz) = (cx + normal.x * side * 4.1, cz + normal.z * side * 4.1);
            let alone = sidetrack_clear(&self.data.yards, px, pz, 0.9) && !self.envelope.on_track(px, pz, 0.9);
            if bridge || pressed(side) { Edge::Deck } else if alone { Edge::Mound } else { Edge::Joined }
        });
        match roof {
            _ if bridge => {
                draw_sidetrack_bed(b, &PAVING, &|_: f64, _: f64| f64::INFINITY, [x, z, u, v], y, h, true, [Edge::Deck; 2]);
                self.lead_pier(b, [x, z, u, v], h);
            }
            Some(roof) => draw_sidetrack_bed(b, &PAVING, &move |_: f64, _: f64| roof, [x, z, u, v], y, h, true, edges),
            // 다른 선로의 위를 건너는 토막만 받침을 그 선로의 지붕까지 내린다.
            None => {
                let joined = |at: [f64; 2]| joined(&self.data.yards, at[0], at[1]).copied().collect::<Vec<_>>();
                let beds = Beds { joined: &joined, sides: &|row| self.bank_sides(row) };
                for ([s, t], roof) in self.bed_parts([x, z, u, v], y, h) {
                    let ((x, z, y), (u, v, h)) = (part(s), part(t));
                    if !WEB_LOOK && roof.is_none() {
                        draw_floors(b, [x, z, u, v], y, h, &|x, z| self.surface.ground(x, z), &|x, z, level| self.open_to_bank(x, z, level));
                    }
                    if !WEB_LOOK && roof.is_none() && draw_bank(b, &|x: f64, z: f64| self.under_siding(x, z), [x, z, u, v], y, h, &|x, z, level| self.open_to_bank(x, z, level), &|sides| beds.lasting(map, [s, t], sides), edges) {
                        continue;
                    }
                    let ground = |a: f64, b: f64| roof.map_or_else(|| self.under_siding(a, b), |roof| js::max(roof, self.under_siding(a, b)));
                    draw_sidetrack_bed(b, &PAVING, &ground, [x, z, u, v], y, h, roof.is_some(), edges);
                }
            }
        }
        // 지도에 비전화로 적힌 선로에는 전선도 전주도 없다.
        let bare = !WEB_LOOK && super::siding_map::unwired(cx, cz);
        let feed = if bare { Feed::Guide } else { yard_feed(cx, cz) };
        let wired = feed == Feed::Wire;
        let contact = 5.19;
        if wired {
            // Contact wire and headspan. The two ends of every span share
            // the adjacent track elevation, even on sloped or curved sections.
            block(Mat::STEEL, 0., 0., contact, v3(0.044, 0.044, span + 0.05), 0x443d34);
            block(Mat::STEEL, 0., 0., 5.98, v3(0.039, 0.042, span + 0.05), 0x3a3734);
            let droppers = (span / 5.).ceil();
            for n in 0..droppers as i32 {
                let t = ((n as f64 + 0.5) / droppers - 0.5) * span;
                block(Mat::STEEL, t, 0., 5.58, v3(0.028, 0.79, 0.028), 0x46443f);
            }
        }
        // Conductor rail under a pale cover on short stands. It ends where
        // another road crosses. Side, height and sizes are estimates.
        let open = |t: f64| sidetrack_clear(&self.data.yards, cx + dir.x * t + normal.x * 1.4, cz + dir.z * t + normal.z * 1.4, 1.3);
        if feed == Feed::Rail && [-span / 2., 0., span / 2.].into_iter().all(open) {
            block(Mat::STEEL, 0., 1.4, 0.62, v3(0.08, 0.09, span + 0.04), 0x7d7468);
            block(Mat::BASE, 0., 1.4, 0.71, v3(0.19, 0.09, span + 0.04), 0xd9d9d4);
            let stands = (span / 4.).ceil();
            for n in 0..stands as i32 {
                block(Mat::BASE, ((n as f64 + 0.5) / stands - 0.5) * span, 1.4, 0.44, v3(0.12, 0.3, 0.12), 0x8f8a80);
            }
        }
        let last = if wired && !WEB_LOOK { self.wire_ends(map) } else { [false; 2] };
        // 기둥들과 그 위의 빔, 거기 매단 전선의 받침. `lift`만큼 빔을 높인다. `hung`은 전선의 자리와 이 칸에서 잰 그 높이다.
        let beam = |end: f64, posts: &[f64], [from, to]: [f64; 2], lift: f64, hung: &[[f64; 2]]| {
            for &q in posts {
                block(Mat::BASE, end, q, 3.6 + lift / 2., v3(0.3, 6.9 + lift, 0.3), 0x979a95);
                block(Mat::CEMENT, end, q, 0.45, v3(0.7, 0.9, 0.7), 0x938f84);
            }
            for level in [6.72, 7.02] {
                block(Mat::BASE, end, (from + to) / 2., level + lift, v3(to - from + 0.3, 0.09, 0.2), 0x999b94);
            }
            let count = js::ceil((to - from) / 0.8);
            for n in 0..=count as i32 {
                let q = from + (to - from) * f64::from(n) / count;
                block(Mat::BASE, end, q, 6.87 + lift, v3(0.06, 0.3, 0.12), 0x999b94);
            }
            for &[q, rise] in hung {
                block(Mat::RUBBER, end, q, 6.38 + rise, v3(0.134, 0.6, 0.14), 0x50432f);
                block(Mat::STEEL, end, q, 5.65 + rise, v3(0.055, 0.95, 0.055), 0x484542);
                // 높인 빔까지 남는 사이.
                if lift - rise > 0.01 {
                    block(Mat::BASE, end, q, 6.7 + (lift + rise) / 2., v3(0.055, 0.04 + lift - rise, 0.055), 0x999b94);
                }
            }
        };
        // 전주는 선로를 따라 고르게 서고(siding_masts.rs), 전차선이 끝나는 자리에는 어느 끝이든 선다.
        for (i, last) in last.into_iter().enumerate() {
            if !wired || under_portals(cx, cz) || !(last || self.siding_mast(map, i, bridge, span)) {
                continue;
            }
            let (ex, ez) = if i == 0 { (x, z) } else { (u, v) };
            // Try either shoulder, then the narrower gap in a parallel yard.
            // 구내의 표에는 옆 다리의 선로가 없다. 가능에서 의정부까지 교외선의 두 선로는 3.4 m까지 붙는다.
            // `all`이면 이 표가 그리지 않는 다리도 비킨다. 대피선이나 이음이 거기에 레일을 대신 놓는다. 천안 북쪽의 성정지하도에서는
            // 전주의 기초가 그런 선로의 두 레일 사이에 섰다.
            let off_decks = |x: f64, z: f64, room: f64, all: bool| {
                let mut near = cells(x, z, 20.).flat_map(super::siding_map::spans).filter(|s| !off_lane(s.row, x, z, room));
                !near.any(|s| all || self.siding_bridge(s).is_some())
            };
            let free = |q: f64, room: f64, all: bool| {
                let (x, z) = (ex + normal.x * q, ez + normal.z * q);
                self.mast_room(x, z, room) && (WEB_LOOK || !bridge || off_decks(x, z, room, all))
            };
            // 끝나는 전차선은 멀리 선 전주의 긴 팔에라도 묶는다. 먼 거리는 추정이다.
            let far = [2.8, -2.8, 3.3, -3.3, 3.8, -3.8, 4.4, -4.4, 5., -5., 5.7, -5.7];
            let far = far.into_iter().filter(|_| last);
            let usual = |room: f64, all: bool| SHOULDERS.into_iter().chain(far.clone()).find(|q| free(*q, room, all));
            let close = |all: bool| between_shoulders(if last { 5.7 } else { SHOULDERS[0] }).find(|q| free(*q, CLEAR[0], all));
            let place = |all: bool| usual(CLEAR[0], all).or_else(|| close(all)).or_else(|| usual(CLEAR[1], all));
            // 모두 비킬 자리가 없으면 전선이 떨어지지 않게 그려지는 다리만 비킨다.
            let at = place(true).or_else(|| if bridge && !WEB_LOOK { place(false) } else { None });
            // 선로가 빽빽하면 가까운 빈자리의 두 기둥이 빔을 받치고, 전차선은 거기 매인다. 꼴은 추정이다.
            if at.is_none() && last {
                let post = |side: f64| CLEAR.into_iter().find_map(|room| js::through(6.4, 16., 0.6).map(|q| side * q).find(|q| free(*q, room, false)));
                let posts = [post(-1.), post(1.)];
                let (from, to) = (posts[0].unwrap_or(-0.6), posts[1].unwrap_or(0.6));
                if to - from > 1.3 {
                    let end = if i == 0 { -span / 2. } else { span / 2. };
                    beam(end, &posts.into_iter().flatten().collect::<Vec<_>>(), [from, to], 0., &[[0., 0.]]);
                }
            }
            if let Some(q) = at {
                let (side, end) = (js::sign(q), if i == 0 { -span / 2. } else { span / 2. });
                block(Mat::BASE, end, q, 3.44, v3(0.21, 6.52, 0.21), 0x979a95);
                for level in [2.1, 5.3, 6.58] {
                    block(Mat::BASE, end, q, level, v3(0.252, 0.092, 0.252), 0x60605a);
                }
                block(Mat::CEMENT, end, q, 0.73, v3(0.42, 1.12, 0.42), 0x938f84);
                block(Mat::CEMENT, end, q - side * 0.22, 0.12, v3(0.98, 0.32, 0.74), 0x8c8980);
                // 본선과 같은 가동 브래킷(`catenary::cantilever`)을 멀리서 볼 만큼만 줄여 그린다.
                let at = |q: f64, level: f64| {
                    let mut p = v3(cx, (y + h) * 0.5 + level, cz);
                    p.add_scaled_vector(dir, end).add_scaled_vector(normal, side * q);
                    p
                };
                let bar = |from: [f64; 2], to: [f64; 2], r: f64, color: u32| b.rod(Mat::BASE, at(from[0], from[1]), at(to[0], to[1]), r, color, 0.);
                let (root, upper, lower) = (js::abs(q) - 0.1, 6.04, 5.02);
                let up = |t: f64| [mix(root, 0.12, t), mix(lower, upper, t)];
                let from = up(0.52);
                bar([root, upper], [-0.5, upper], 0.026, 0x999b94);
                bar(up(0.), up(1.), 0.03, 0x999b94);
                bar([root - 0.08, upper], [root - 0.7, upper], 0.06, 0x4f4b4a);
                bar(up(0.05), up(0.05 + 0.62 / js::hypot(&[root - 0.12, upper - lower])), 0.06, 0x4f4b4a);
                bar(from, [-0.34, from[1]], 0.018, 0x999b94);
                // 활의 두 끝은 아랫관과 전차선의 중심에 물린다.
                bar([0.7, from[1]], [0., contact], 0.014, 0xb4b8b0);
            }
        }
        for (i, (at, level)) in [([x, z], y), ([u, v], h)].into_iter().enumerate().filter(|_| wired) {
            let Some(DepotBeam { post, near, hung }) = self.depot_beam(map, i, at, [normal.x, normal.z], level) else { continue };
            // 빔의 두 켜가 지붕의 옆면(레일 위 6.2~7.3 m)에 닿도록 높인다.
            const LIFT: f64 = 0.2;
            beam(if i == 0 { -span / 2. } else { span / 2. }, &[post], [js::min(post, near), js::max(post, near)], LIFT, &hung);
        }
        // 기둥 설 틈이 없는 본선은 그 위를 건너는 급행의 문형에 매단다. 이 자리의 사진이 없어 매단 것과 그 꼴은 추정이다.
        if wired && on_suwon_main(&self.course, [x, z, u, v]) {
            for [t, beam] in self.beam_drops([x, z, u, v], [y, h]) {
                let at = t * span;
                block(Mat::STEEL, at, 0., 5.65, v3(0.055, 0.95, 0.055), 0x484542);
                block(Mat::RUBBER, at, 0., 6.38, v3(0.134, 0.6, 0.14), 0x50432f);
                // 매단 막대의 위 끝은 빔 속으로 조금 들어간다.
                if beam > 6.68 {
                    block(Mat::BASE, at, 0., (6.68 + beam + 0.05) / 2., v3(0.055, beam + 0.05 - 6.68, 0.055), 0x999b94);
                }
            }
        }
        let curve = &own.curve;
        // 레일 한 도막의 두 끝을 곡선 위에 놓는다. 옆 도막과 끝을 나눈다.
        let along = |key: Mat, [from, to]: [[f64; 2]; 2], [low, high]: [f64; 2], level: f64, [w, t, more]: [f64; 3], color: u32| {
            let mut way = v3(to[0] - from[0], high - low, to[1] - from[1]);
            let long = way.length();
            way.normalize();
            let flat = js::hypot(&[way.x, way.z]);
            let across = v3(way.z / flat, 0., -way.x / flat);
            let up = *v3(0., 0., 0.).cross_vectors(way, across);
            let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, up, way));
            let p = v3((from[0] + to[0]) / 2., (low + high) / 2. + level, (from[1] + to[1]) / 2.);
            b.add(&PAVING, key, Matrix4::new().compose(p, turn, v3(w, t, long + more)), color);
        };
        let steps = curve.steps;
        for s in [-1., 1.] {
            for k in 0..steps {
                let part = [k, k + 1].map(|k| k as f64 / steps as f64);
                let (row, rise) = (part.map(|t| curve.beside(t, s * 0.751)), part.map(|t| mix(y, h, t)));
                if !WEB_LOOK {
                    let [from, to] = [0, 1].map(|i| v3(row[i][0], rise[i] + RAIL_TOP, row[i][1]));
                    beside::rail(b, from, to);
                    continue;
                }
                // 본선의 레일과 같은 재질과 색이다.
                along(Mat::RAIL_WEB, row, rise, 0.513, [0.088, 0.141, 0.04], 0x724c36);
                along(Mat::CHROME, row, rise, 0.584, [0.069, 0.018, 0.04], 0xd7c9b5);
            }
        }
        if bridge {
            // 옆 다리의 선로가 이 쪽에 있어 그 침목이나 긴 침목이 보의 자리를 지나는가.
            let crowded = |side: f64| {
                [0., 0.5, 1.].into_iter().any(|t| {
                    let (at, way, level) = (own.curve.at(t), own.curve.way(t), mix(y, h, t));
                    let near = |road: &SidingRoad| siding_forks::level_beside(road, at, way, level).is_some_and(|off| (0.01..2.45 + siding_forks::TIE).contains(&(off * side)));
                    others.iter().any(near)
                })
            };
            // 보의 치수는 추정이다. 윗면이 자갈의 턱이 된다. 두 다리가 붙은 쪽의 보는 침목 밑에서 끝난다.
            for side in [-1., 1.] {
                let (level, tall) = if crowded(side) { (-0.35, 1.1) } else { (-0.225, 1.35) };
                block(Mat::CEMENT, 0., side * 2.19, level, v3(0.52, tall, span + 0.04), 0x99968c);
            }
        }
        let count = if WEB_LOOK { (span / 0.71).ceil() } else { siding_forks::ties(span) };
        let lie = |t: f64, q: f64| {
            let ([a, c], [p, r]) = (curve.beside(t, q), curve.way(t));
            (v3(a, mix(y, h, t) + RAIL_TOP, c), v3(p, (h - y) / length, r))
        };
        for n in 0..count as i32 {
            let t = (n as f64 + 0.5) / count;
            // 분기기에서는 두 선로를 함께 받치는 긴 침목 하나를 한 선로에서만 놓는다.
            let Some([left, right]) = siding_forks::tie(&own, t, &others) else { continue };
            if !WEB_LOOK {
                let (at, way) = lie(t, (left + right) / 2.);
                if right - left > 2. * siding_forks::TIE + 0.01 { beside::long_tie(b, at, way, right - left) } else { beside::tie(b, at, way) }
                continue;
            }
            // 0.17 m보다 높아야 셰이더가 콘크리트 침목으로 보고 레일 옆의 녹과 때를 입힌다. 윗면은 0.455 m다.
            let ([a, c], [p, q]) = (curve.beside(t, (left + right) / 2.), curve.way(t));
            let half = 0.13;
            let row = [[a - p * half, c - q * half], [a + p * half, c + q * half]];
            let slope = (h - y) / length * half;
            along(Mat::SLEEPER, row, [mix(y, h, t) - slope, mix(y, h, t) + slope], 0.365, [right - left, 0.18, 0.], 0x8c857a);
        }
        // 돌의 모형은 달리는 노선이나 승강장에서 보이는 선로에만 놓는다. 분기기의 긴 침목 위에는 놓지 않는다.
        if !WEB_LOOK && self.envelope.on_track(cx, cz, 24.) {
            let single = |t: f64| siding_forks::tie(&own, t, &others).is_some_and(|[left, right]| right - left < 2. * siding_forks::TIE + 0.01);
            let half = 0.5 / count;
            let places: Vec<_> = (0..count as i32).map(|n| n as f64 / count).filter(|t| single(js::max(0., t - half)) && single(t + half)).map(|t| lie(t, 0.)).collect();
            beside::stones(b, &places, edges);
        }
        // 고무 바퀴의 선로에는 텅레일도 크로싱도 없다. 다리 위의 분기기에도 놓지 않는다.
        if WEB_LOOK || bridge || yard_feed(cx, cz) == Feed::Guide {
            return;
        }
        let room = |[x, z]: [f64; 2]| {
            // 옮겨 그린 측선은 그린 자리에서 비킨다. 조각은 20 m를 넘지 않는다.
            let near = |r: &&[f64; 4]| js::abs(r[0] - x) < 24. && js::abs(r[1] - z) < 24.;
            let rows = cells(x, z, 24.).filter_map(|cell| self.data.yards.get(&cell)).flatten().filter(near);
            rows.map(|r| self.piece(*r).map_or(*r, |p| [p.x, p.z, p.u, p.v])).all(|r| off_lane(r, x, z, 1.25))
                && self.envelope.floor(x, z, 1.5, 1.5, 0.) == f64::NEG_INFINITY
                && !on_platform(&self.course, x, z)
                && !on_mainline_island(x, z, 0.3)
        };
        for end in 0..2 {
            if let Some(fork) = siding_forks::fork(&self.data.yards, &|row| self.siding_road(row), map, end) {
                draw_fork(b, &PAVING, &fork, &room);
            }
        }
    }
    // Decks and approach streets must change detail on the same 250 m
    // boundary. Building tiles are 176 m wide and do not share that edge.
    /// `bridgeSpans`: the distant road bridges around a cell.
    pub fn bridge_spans(&self, kit: &Arc<Surfaces>, (u, v): Cell, low: bool) -> Model {
        if !kit.has(DECK) {
            let plain = Material { roughness: 0.92, ..Material::standard() };
            kit.set("Seoul distant deck", plain.with_program(Program("seoul-distant-deck"), vec![]));
        }
        let c = &*self.course;
        let b = Batch::new(&self.course, kit, "Distant bridge decks");
        let reach = corridor_reach(low);
        let around = (u - reach..=u + reach).flat_map(|i| (v - reach..=v + reach).map(move |j| (i, j)));
        for id in around.filter(|(i, j)| (i - u).abs().max((j - v).abs()) > 2).flat_map(|cell| self.roads.cell(cell)) {
            let road = &self.roads[id];
            if !road.bridge || road.width < 7. || far_bridge_deck(road, c) {
                continue;
            }
            let &Road { x, z, u, v, width: w, .. } = road;
            let angle = js::atan2(u - x, v - z);
            let truss = c.line.code == "Ke" && {
                let row = [x, z, u, v, w, 1., road.forward, road.back, road.freeway as u32 as f64];
                banghwa_deck(&row).is_some_and(|d| d.truss)
            };
            let Grade { a: from, b: to, upper, .. } = distant_profile(self, &self.grade, id, road);
            let (length, cx, cz, top) = (road.length(), (x + u) / 2., (z + v) / 2., (from + to) / 2.);
            let mut m = Matrix4::new();
            m.make_rotation_from_euler(Euler::ordered(js::atan2(from - to, length), angle, 0., Order::YXZ));
            m.scale(v3(if upper { 13.5 } else { w }, 1.6, js::hypot(&[length, from - to]) + 2.)).set_position(cx, top - 0.8, cz);
            b.add(&PAVING, DECK, &m, 0x5b5c5e);
            let open = !truss && (!upper || cz < 3900. || cz > 4780.);
            if open && self.envelope.floor(cx, cz, w, 5., -angle) == f64::NEG_INFINITY {
                let foot = self.ground(cx, cz) - 1.;
                if foot < top - 1.5 {
                    b.block(DECK, cx, (top - 1.5 + foot) / 2., cz, w * 0.58, top - 1.5 - foot, 2., 0x868278, angle);
                }
            }
        }
        b.finish()
    }
    /// The textured terrain tiles within sight.
    pub fn tiles(&self, x: f64, z: f64) -> impl Iterator<Item = Key> + '_ {
        let range = |q: f64| ((q - 1880.) / SIZE).floor() as i32..=((q + 1880.) / SIZE).floor() as i32;
        let (i, j) = (range(x), range(z));
        i.flat_map(move |i| j.clone().map(move |j| (i, j))).filter(|k| self.data.raster.contains_key(k))
    }
}
impl Surface for SeoulLand {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.surface.ground(x, z)
    }
    fn uncut(&self, x: f64, z: f64) -> f64 {
        self.surface.land(x, z)
    }
    fn leveled(&self, i: i32, j: i32) -> Option<f64> {
        if WEB_LOOK { None } else { self.surface.heights.leveled(i, j) }
    }
}
impl Land for SeoulLand {
    fn siding_rail(&self, x: f64, z: f64) -> Option<f64> {
        self.siding_level(x, z)
    }
    fn road_base(&self, x: f64, z: f64) -> f64 {
        self.surface.heights.road_base(x, z)
    }
    fn water(&self, x: f64, z: f64) -> bool {
        self.class(x, z) == 1
    }
    // Keep simplified building rectangles out of the surface track footprint.
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
        self.course.line.code == "Kc" && gyeongwon_building(x, z)
            || house_site(&self.course.line.code, x, z)
            || front_site(&self.course.line.code, x, z)
            || on_track(&self.data.yards, x, z, w, l, angle)
    }
    fn planting_clear(&self, x: f64, z: f64, width: f64) -> bool {
        !gwangmyeong_yard::open(x, z, width)
            && !in_ramp(&self.course, x, z, 0.3 * width)
            && !super::stations::chowol_hall::chowol_ground(x, z, width)
            && !super::stations::plaza::paved(x, z, width)
            && !on_mainline_island(x, z, 0.3 * width)
            && (WEB_LOOK || !super::stations::jangam_now::on_old_road(x, z, 0.3 * width))
            && !super::jichuk::over(&self.course, x, z, 0.3 * width)
            && (WEB_LOOK || !asan_viaduct::over(x, z, 0.3 * width))
            && !super::crossing_line::under(&self.course, x, z, 0.63 * width)
            && !airport_beside::in_station(&self.course, x, z, 0.63 * width)
            // A trunk in front of an exit bars the way, and its crown hides the sign.
            && !super::subway_entrances::at_entrance(x, z, js::min(width * 0.25, 1.5))
            && !super::props::placing::taken(x, z, js::min(width * 0.25, 1.5))
            && self.surface.streams.planting_clear(x, z, 0.3 * width)
            && planting_clear(|x, z| self.water(x, z), &self.roads, &self.data.yards, x, z, width)
            // 지하차도의 얕은 지붕 위와 하늘이 열린 길.
            && (WEB_LOOK || super::underpass::rooted(&self.bores, self.surface.ground(x, z), x, z, width))
    }
    fn rail_pier_clear(&self, x: f64, z: f64, radius: f64, ignore_paths: bool) -> bool {
        // 지하차도로 적혀 있어도 고가 밑에서 땅 위에 놓인 길에는 기둥을 세우지 않는다(신대방역 밑의 대림로).
        let flat = |id: RoadId| {
            let r = &self.roads[id];
            !buried(r) || self.grade.trenches.contains_key(&id) || off_lane([r.x, r.z, r.u, r.v], x, z, r.width * 0.5 + radius)
        };
        rail_pier_clear(&self.roads, &self.data.yards, x, z, radius, ignore_paths)
            && cells(x, z, radius + 50.).all(|cell| self.roads.corrected(cell).all(flat))
    }
    fn roof_at(&self, x: f64, z: f64) -> f64 {
        self.roofs.get().map_or(f64::NEG_INFINITY, |roof| roof(x, z))
    }
    fn paving(&self, x: f64, z: f64) -> f64 {
        self.pavement(x, z)
    }
    fn rounded_off(&self, x: f64, z: f64) -> bool {
        road_walk::cells([x, z, x, z]).any(|cell| self.walks(cell).round(x, z))
    }
    fn covering(&self, x: f64, z: f64) -> f64 {
        self.covers.get().map_or(f64::NEG_INFINITY, |cover| cover(x, z))
    }
    fn tactile(&self, x: f64, z: f64, radius: f64) -> bool {
        super::props::placing::on_strip(&self.roads, x, z, radius)
    }
    fn dug_to(&self, e: &super::subway_entrances::Entry) -> Option<f64> {
        self.dug.get(&[e.x.to_bits(), e.z.to_bits()]).copied()
    }
    fn hollow(&self, x: f64, z: f64) -> bool {
        self.surface.open(x, z)
    }
    fn sunken(&self, x: f64, z: f64) -> bool {
        self.surface.on_ramp(x, z)
    }
    fn bores_about(&self, x: f64, z: f64, reach: f64) -> Vec<super::underpass::Bore> {
        if WEB_LOOK {
            return vec![];
        }
        self.bores.iter().filter(|b| b.near(x, z).0 < reach).cloned().collect()
    }
    fn across_bore(&self, floor: f64, covers: &dyn Fn(f64, f64) -> bool) -> bool {
        // 도로보다 한 층 넘게 높은 땅에 선 집은 굴의 위에 있다.
        self.daylit.iter().any(|[x, y, z]| floor < y + super::underpass::LOW && covers(*x, *z))
    }
    fn pavement_edges(&self, area: [f64; 4]) -> Vec<SideTrack> {
        self.edges(area)
    }
    fn background_tracks(&self, cell: Cell) -> Vec<SideTrack> {
        let rows = self.data.yards.get(&cell).into_iter().flatten();
        rows.filter_map(|row| self.side_track(*row)).collect()
    }
    fn background_towers(&self, cell: Cell) -> &[[f64; 6]] {
        self.data.towers.get(&cell).unwrap_or(&[])
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use std::collections::HashSet;

    /// 국수에서는 바깥 대피선의 조각만 빠지고, 승강장 쪽 대피선(399026481)은 남는다.
    #[test]
    fn one_refuge_track_is_left_at_guksu() {
        let yards = crate::seoul::pack::yards();
        let rows = yards.values().flat_map(|r| r.iter()).filter(|[x, z, u, v]| not_in_photos((x + u) / 2., (z + v) / 2.));
        let long: f64 = rows.map(|[x, z, u, v]| js::hypot(&[u - x, v - z])).sum();
        assert!((700. ..800.).contains(&long), "{long}");
        for [x, z] in [[37439.3, 5488.8], [37152., 5568.8], [36964.9, 5620.1]] {
            assert!(!not_in_photos(x, z), "{x} {z}");
        }
    }

    /// 성환의 대피선 옆에서 함께 옮긴 두 조각은 전선이 이어지고, 그 옆 막힌 끝에서는 끝난다.
    /// 국수에서는 부본선과 겹친 이웃을 숨긴다. 이어지는 마디와 두 종단 모두 받침은 하나씩이다.
    #[test]
    fn siding_wire_stops_at_seonghwan_and_guksu() {
        use crate::seoul::network::{Database, departure};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let data = LandData::load().unwrap();
        let kit = Surfaces::open();
        for key in ["K1S", "Kc"] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let map = c.map();
            let land = SeoulLand::new(&map, &data, &Arc::new(Clearance::new(&map)));
            land.attach_verges();
            land.attach_to(&c);
            let check = |name: &str, [x, z]: [f64; 2], mapped: usize, through: bool| {
                let b = Batch::new(&c, &kit, "");
                let rows: Vec<_> = joined(&land.data.yards, x, z).copied().collect();
                assert_eq!(rows.len(), mapped, "{name} 지도 {rows:?}");
                let mut tips = vec![];
                for row in rows {
                    let t = match land.placed(row) {
                        Ok(t) => t,
                        Err(why) => {
                            println!("{name} {row:?} 숨김 {why}");
                            continue;
                        }
                    };
                    let placed = [t.x, t.z, t.u, t.v];
                    assert!(wire_fed(placed), "{name} 전선 없음 {row:?} → {placed:?}");
                    // 마디와 이웃은 원래 지도에서, 전선 끝의 위치는 배치한 조각에서 찾는다.
                    let end = usize::from([row[2], row[3]] == [x, z]);
                    let tip = if end == 0 { [t.x, t.y + 5.19, t.z] } else { [t.u, t.h + 5.19, t.v] };
                    let last = land.wire_ends(row)[end];
                    println!("{name} {row:?} → {tip:.3?} 종단 {last}");
                    assert_eq!(last, !through, "{name} {row:?} → {placed:?}");
                    if through {
                        assert_ne!([tip[0], tip[2]], [x, z], "{name} 이동하지 않은 마디");
                    }
                    tips.push(tip);
                    land.sidetrack(&b, row, t, false);
                }
                assert_eq!(tips.len(), if through { 2 } else { 1 }, "{name} {tips:?}");
                let touches = |p: [f64; 3], q: [f64; 3]| js::hypot(&[0, 1, 2].map(|k| p[k] - q[k])) < 0.022;
                if through {
                    assert!(touches(tips[0], tips[1]), "{name} 떨어진 전선 {tips:?}");
                }
                let (mut wires, mut held) = (0, 0);
                for draw in b.finish().draws {
                    for m in &draw.instances {
                        let [across, up, along, at] = m.columns.map(|v| v.map(f64::from));
                        let size = |v: [f64; 3], d: f64| (js::hypot(&v) - d).abs() < 1e-4;
                        // 접촉선은 양끝에 2.5 cm씩 여유를 더해 그린다. 실제로 그린 가닥마다 원래 끝을 잰다.
                        if draw.material == Mat::STEEL && size(across, 0.044) && size(up, 0.044) {
                            let end = 0.5 - 0.025 / js::hypot(&along);
                            let near = |t: f64| tips.iter().any(|&tip| touches([0, 1, 2].map(|k| at[k] + t * along[k]), tip));
                            wires += usize::from(near(-end) || near(end));
                        }
                        let bow = draw.material == Mat::BASE && size(across, 0.028) && size(along, 0.028);
                        let drop = draw.material == Mat::STEEL && size(across, 0.055) && size(up, 0.95) && size(along, 0.055);
                        if bow || drop {
                            let end = if bow { 0.5 } else { -0.46 / 0.95 };
                            let grip = [0, 1, 2].map(|k| at[k] + end * up[k]);
                            if tips.iter().any(|&tip| touches(grip, tip)) {
                                assert!(tips.iter().all(|&tip| touches(grip, tip)), "{name} 한쪽만 닿은 받침 {grip:?} {tips:?}");
                                held += 1;
                            }
                        }
                    }
                }
                println!("{name} 전선 {wires}개, 받침 {held}개");
                assert_eq!(wires, tips.len(), "{name} {tips:?}");
                assert_eq!(held, 1, "{name} {tips:?}");
            };
            if key == "K1S" {
                check("성환 이음", [13121.9, 71878.], 2, true);
                check("성환 종단", [13114., 71887.9], 1, false);
            } else {
                check("국수 종단", [37485.1, 5453.9], 2, false);
            }
        }
    }

    /// 수원 북쪽의 측선이 실린 조각은 유치선까지 230 m가 넘고, 나란한 본선의 조각은 들지 않는다.
    #[test]
    fn the_siding_north_of_suwon_is_one_track() {
        let yards = crate::seoul::pack::yards();
        let rows = yards.values().flat_map(|r| r.iter()).filter(|[x, z, u, v]| on_suwon_siding((x + u) / 2., (z + v) / 2.));
        let long: f64 = rows.map(|[x, z, u, v]| js::hypot(&[u - x, v - z])).sum();
        assert!((230. ..275.).contains(&long), "{long}");
        // 경부2선의 상행.
        assert!(!on_suwon_siding(1768.7, 32981.3) && !on_suwon_siding(1757.6, 32937.6));
    }

    /// 중심선으로 옮겨 그리는 수원 북쪽의 두 본선에서 전선은 조각마다 끝나지 않고, 60 m 안마다 기둥이나 문형에 매달린다. 끝난다고
    /// 보면 마디마다 두 벌씩 매달리고, 기둥 설 틈이 없는 상행에서는 빔이 옆 선로를 가로질러 선다.
    #[test]
    fn the_wires_run_on_over_the_moved_mains_north_of_suwon() {
        use crate::scene::yard_joins::on_course;
        use crate::seoul::map::l1::mains_to_suwon;
        /// 역에서 하행으로 재어 두 본선의 칸이 시작하는 자리와, 함께 보는 끝.
        const FROM: [f64; 2] = [-412., -587.];
        const TO: f64 = -310.;
        let db = crate::seoul::network::Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let data = LandData::load().unwrap();
        let kit = Surfaces::open();
        for c in db.trunk("K1S") {
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
            let close = |cell: &&Cell| {
                let [x, z] = [cell.0, cell.1].map(|i| (f64::from(i) + 0.5) * 250.);
                js::hypot(&[x - st.stop.x, z - st.stop.y]) < 900.
            };
            // 전선을 잡은 자리: 기둥의 팔에서 내린 활과, 빔에서 내린 막대. 빔은 그 가운데와 반너비다.
            let (mut masts, mut drops, mut beams) = ([vec![], vec![]], [vec![], vec![]], vec![]);
            for cell in data.yards.keys().filter(close) {
                let b = Batch::new(&c, &kit, "Street");
                land.sidetracks(&b, *cell);
                let model = b.finish();
                for (key, instance) in model.draws.iter().flat_map(|draw| draw.instances.iter().map(move |i| (draw.material, i))) {
                    let m = instance.columns.map(|v| v.map(f64::from));
                    let size = [0, 1, 2].map(|k| js::hypot(&m[k]));
                    let like = |k: usize, want: f64| js::abs(size[k] - want) < 1e-4;
                    let bow = key == Mat::BASE && like(0, 0.028) && like(2, 0.028);
                    let drop = key == Mat::STEEL && like(0, 0.055) && like(1, 0.95) && like(2, 0.055);
                    let beam = key == Mat::BASE && size[0] > 1.3 && like(1, 0.09) && like(2, 0.2);
                    if !(bow || drop || beam) {
                        continue;
                    }
                    let Some([d, x]) = on_course(&c, m[3][0], m[3][2]) else { continue };
                    let t = (d - st.d) * c.dir;
                    let Some(mains) = mains_to_suwon(&c, d).filter(|_| (-600. ..TO).contains(&t)) else { continue };
                    if beam {
                        beams.push((t, x, size[0] / 2.));
                        continue;
                    }
                    for (k, main) in mains.into_iter().enumerate() {
                        if t > FROM[k] - 1. && js::abs(x - main) < 0.6 {
                            if bow { masts[k].push(t) } else { drops[k].push((t, main)) }
                        }
                    }
                }
            }
            for (k, name) in ["하행", "상행"].into_iter().enumerate() {
                let over = |(t, x): &(f64, f64)| beams.iter().any(|(u, at, half)| js::abs(t - u) < 0.5 && js::abs(at - x) < *half);
                let loose = drops[k].iter().filter(|p| over(p)).count();
                let mut held: Vec<f64> = masts[k].iter().copied().chain(drops[k].iter().map(|p| p.0)).chain([FROM[k], TO]).collect();
                js::sort_by(&mut held, |p, q| p - q);
                let bare = held.windows(2).map(|w| w[1] - w[0]).fold(0., js::max);
                println!("{:+} {name}: 기둥 {:.0?}, 문형에 매단 곳 {:.0?}, 가장 긴 빈 칸 {bare:.0} m", c.dir, masts[k], drops[k]);
                assert!(loose == 0, "{:+} {name}: 옆 선로를 가로지르는 빔 {loose}개", c.dir);
                assert!(held.len() - 2 <= 12 && bare < 60., "{:+} {name}: 받침 {}개, 빈 칸 {bare:.0} m", c.dir, held.len() - 2);
            }
        }
    }

    /// 수원 상행의 전선을 매단 막대는 어느 계통의 장면에서도 줄기의 문형이 선 같은 자리에 있다.
    #[test]
    fn the_hung_wire_north_of_suwon_keeps_its_place_on_every_line() {
        let db = crate::seoul::network::Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let data = LandData::load().unwrap();
        let kit = Surfaces::open();
        let hung = |line: &str| {
            let [c, _] = db.trunk(line);
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            let st = c.stations.iter().find(|s| s.stop.code == "P155").unwrap();
            let mut out: Vec<[f64; 2]> = vec![];
            for cell in data.yards.keys() {
                let [x, z] = [cell.0, cell.1].map(|i| (f64::from(i) + 0.5) * 250.);
                if js::hypot(&[x - st.stop.x, z - st.stop.y]) > 900. {
                    continue;
                }
                let b = Batch::new(&c, &kit, "Street");
                land.sidetracks(&b, *cell);
                let model = b.finish();
                for instance in model.draws.iter().filter(|d| d.material == Mat::STEEL).flat_map(|d| d.instances.iter()) {
                    let m = instance.columns.map(|v| v.map(f64::from));
                    if [(0, 0.055), (1, 0.95), (2, 0.055)].iter().all(|&(k, want)| js::abs(js::hypot(&m[k]) - want) < 1e-4) {
                        out.push([m[3][0], m[3][2]]);
                    }
                }
            }
            out
        };
        let [all, branch] = ["K1S", "K1D"].map(hung);
        println!("{} {}", all.len(), branch.len());
        assert!(!all.is_empty() && all.len() == branch.len(), "{all:?} {branch:?}");
        let lost: Vec<_> = branch.iter().filter(|p| !all.iter().any(|q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.1)).collect();
        assert!(lost.is_empty(), "{lost:?} {all:?}");
    }

    /// 적어 둔 조각이 새로 셈한 것과 비트까지 같고, 숨긴 까닭도 같다.
    #[test]
    fn a_piece_is_laid_the_same_when_asked_again() {
        let db = crate::seoul::network::Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let bits = |t: Result<SideTrack, &'static str>| t.map(|t| [t.x, t.z, t.u, t.v, t.y, t.h].map(f64::to_bits));
        for key in ["K1", "K1S"] {
            let [c, _] = db.trunk(key);
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            let from = c.stations.iter().find(|s| s.stop.name == if key == "K1" { "용산" } else { "수원" }).unwrap().d;
            let mut near: Vec<Cell> = upto(from - 3000., from + 3000., 100.).map(|d| c.frame(d)).map(|p| ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).collect();
            near.sort_unstable();
            near.dedup();
            let rows: Vec<[f64; 4]> = near.iter().filter_map(|cell| maps.yards.get(cell)).flatten().copied().collect();
            let first: Vec<_> = rows.iter().rev().map(|row| bits(land.laid(*row))).collect();
            for (row, first) in rows.iter().rev().zip(first) {
                assert_eq!(first, bits(land.lay(*row)), "{key} {row:?}");
                assert_eq!(first, bits(land.laid(*row)), "{key} {row:?}");
            }
            let shown = rows.iter().filter(|row| land.laid(**row).is_ok()).count();
            assert!(shown > 100 && shown < rows.len(), "{key}: {shown} of {}", rows.len());
            assert!(land.pieces.read().unwrap().len() <= LAID);
            // 먼 토막을 거르지 않고 찾은 높이와도 같다.
            let slow = |x: f64, z: f64| {
                let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
                let rows = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|cell| maps.yards.get(&cell)).flatten();
                let on = |&[a, b, u, v]: &[f64; 4]| {
                    let (dx, dz) = (u - a, v - b);
                    let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    (t, js::hypot(&[a + t * dx - x, b + t * dz - z]))
                };
                let near = rows.map(|row| (on(row), row)).filter(|((_, off), _)| *off < 0.7);
                let ((t, _), row) = near.min_by(|a, b| a.0.1.total_cmp(&b.0.1))?;
                let SideTrack { y, h, .. } = land.side_track(*row)?;
                Some(y + (h - y) * t + 0.593)
            };
            let mut found = 0;
            for [x, z, u, v] in rows.iter().step_by(3).copied() {
                let long = js::hypot(&[u - x, v - z]);
                for (t, q) in [(0., 0.), (0.5, 0.3), (0.5, -0.699), (0.5, 0.701), (1., 0.69), (0.2, 0.76), (0.7, 2.)] {
                    let (x, z) = (mix(x, u, t) - (v - z) / long * q, mix(z, v, t) + (u - x) / long * q);
                    let level = land.siding_level(x, z);
                    assert_eq!(level.map(f64::to_bits), slow(x, z).map(f64::to_bits), "{key} {x} {z}");
                    found += usize::from(level.is_some());
                }
            }
            assert!(found > 50, "{key}: {found}");
        }
    }

    /// 출구 둘레의 보도는 도로의 높이를 적어 두고 셈해도, 땅의 구멍은 칸으로 먼저 걸러도 답이 비트까지 같다.
    #[test]
    fn walks_and_holes_are_the_same_the_short_way() {
        let db = crate::seoul::network::Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let maps = LandData::load().unwrap();
        let [c, _] = db.trunk("K1");
        let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
        // 땅속 구간의 둘레와 노선에서 먼 칸이 함께 든다.
        let p = c.frame(c.stations.iter().find(|s| s.stop.name == "종각").unwrap().d);
        let (u, v) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let around: Vec<Cell> = (u - 6..=u + 6).flat_map(|i| (v - 6..=v + 6).map(move |j| (i, j))).collect();
        let levels = land.outer_levels(&around);
        assert!(levels.len() > 500, "{}", levels.len());
        let bits = |g: Grade| ([g.a, g.b, g.roof].map(f64::to_bits), g.upper, g.overpass);
        for (id, g) in &levels {
            assert_eq!(bits(*g), bits(land.grade.profile(*id)), "{id}");
        }
        let mut found = 0;
        for cell in around {
            let slow = |id: RoadId| land.grade.profile(id);
            let quick = |id: RoadId| land.outer_level(&levels, id);
            let slow = WalkMap::default().at(&land.grade, cell, &|id| land.has_walk(id, &slow), &slow, &|id| land.turns(id));
            let quick = WalkMap::default().at(&land.grade, cell, &|id| land.has_walk(id, &quick), &quick, &|id| land.turns(id));
            // 적힌 글은 값이 다르면 다르다.
            assert_eq!(format!("{slow:?}"), format!("{quick:?}"), "{cell:?}");
            found += slow.edges().count();
        }
        assert!(found > 500, "{found}");
        let ground = &land.surface;
        let mut seen = [0; 2];
        for pit in ground.pits.iter().chain(ground.wells.values().flatten()) {
            let corners = pit.corners();
            let middle = [0, 1].map(|k| corners.iter().map(|p| p[k]).sum::<f64>() / 4.);
            for p in corners {
                for t in [0., 0.5, 0.99, 1. - 1e-9, 1., 1. + 1e-9, 1.2, 3., 20.] {
                    let [x, z] = [0, 1].map(|k| middle[k] + (p[k] - middle[k]) * t);
                    let slow = ground.pits.iter().any(|pit| pit.holds(x, z)) || ground.in_well(x, z);
                    assert_eq!(ground.in_hole(x, z), slow, "{x} {z}");
                    seen[usize::from(slow)] += 1;
                }
            }
        }
        assert!(seen.iter().all(|n| *n > 100), "{seen:?}");
    }

    /// `cargo test --release -- --ignored --nocapture seoul_land::tests::timing`
    #[test]
    #[ignore = "measures"]
    fn timing() {
        use crate::scene::far_corridor::{CorridorView, FarCorridor, Strip};
        use crate::seoul::network::{Database, departure, seoul_network};
        use std::time::Instant;
        fn time<T>(name: &str, n: usize, mut f: impl FnMut() -> T) -> T {
            // The quickest of three, as other work disturbs all of them.
            let mut best = f64::INFINITY;
            let mut out = None;
            for _ in 0..3 {
                let start = Instant::now();
                out = Some(f());
                best = best.min(start.elapsed().as_secs_f64() * 1e3);
            }
            println!("{name}: {best:.2} ms, {:.3} ms each of {n}", best / n.max(1) as f64);
            out.unwrap()
        }
        time("streets", 1, RoadMap::open);
        time("raster", 1, pack::raster);
        time("yards", 1, pack::yards);
        time("towers", 1, pack::towers);
        time("cover", 1, Cover::open);
        time("water", 1, || SeoulWater::decode(&unzip("data/seoul-han-water.bin").unwrap()).unwrap());
        time("woodland", 1, || woodland::decode(&unzip("data/seoul-woodland.bin").unwrap()).unwrap());
        time("campus", 1, || read_ways(&read("data/seoul-campus.json").unwrap()).unwrap());
        let data = time("all files", 1, || LandData::load().unwrap());
        let kit = Surfaces::open();
        let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        for code in ["K1", "K2", "K3"] {
            println!("-- {code}");
            let line = net.iter().find(|l| l.code == code).unwrap();
            let from = line.stops.len() / 3;
            let (plan, tracks) = departure(&db, code, from, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let envelope = time("clearance", 1, || Arc::new(Clearance::new(&c)));
            time("river cover", 1, || data.water.river_cover(&Cover::open()));
            time("roads", 1, || line_roads(&c, &data));
            let land = time("whole line", 1, || SeoulLand::new(&c, &data, &envelope));
            time("heights", 1, || {
                let mut nodes = TerrainNodes::new();
                gyeongwon_cutting(&c, &mut nodes);
                let rails = Rails { anyang_x, yongsan: code == "K1", nodes };
                Heights::new(&c, &data.raster, &land.cover.cover, rails)
            });
            let (base, clear) = (land.surface.heights.clone(), envelope.clone());
            let base = Arc::new(move |x: f64, z: f64| base.road_base(x, z));
            let clear = Arc::new(move |x: f64, z: f64, w: f64, l: f64, turn: f64| clear.floor(x, z, w, l, turn));
            time("grade", 1, || RoadGrade::new(c.clone(), base.clone(), clear.clone(), land.roads.clone()));
            time("ground", 1, || Ground::new(&c, &land.surface.heights, &data.water, land.surface.carve.clone()));
            let d = c.length / 2.;
            let p = c.frame(d);
            let tiles: Vec<Key> = land.tiles(p.x, p.z).collect();
            let start = Instant::now();
            tiles.iter().for_each(|k| drop(land.surface.mesh(*k)));
            println!("terrain tiles, first: {:.2} ms for {}", start.elapsed().as_secs_f64() * 1e3, tiles.len());
            time("terrain tiles, again", tiles.len(), || tiles.iter().for_each(|k| drop(land.surface.mesh(*k))));
            let here = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            time("decks", 1, || land.bridge_spans(&kit, here, false).draws.len());
            let cells: HashSet<Cell> = upto(0., c.length, 100.).map(|d| c.frame(d)).map(|p| ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).collect();
            let cells: Vec<Cell> = cells.into_iter().filter(|c| data.yards.contains_key(c)).collect();
            time("side tracks", cells.len(), || {
                cells.iter().for_each(|cell| {
                    let b = Batch::new(&c, &kit, "Street");
                    land.sidetracks(&b, *cell);
                    b.finish();
                })
            });
            let far = FarCorridor::new(&c, &land.roads, &land.grade);
            let view = CorridorView { x: p.x, z: p.z, low: false, extent: Some([d - 300., d + 480.]), distance: Some(d), bridge_models: true };
            let strips: [(&str, Vec<Strip>); 3] =
                [("far streets", far.streets(&view).collect()), ("far yards", far.yards(&view).collect()), ("far track", far.track(&view))];
            for (name, strips) in strips {
                time(name, strips.len(), || strips.iter().map(|s| far.build(&*land, *s)).count());
            }
        }
    }
}
