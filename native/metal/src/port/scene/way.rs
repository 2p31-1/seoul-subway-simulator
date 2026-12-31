//! `src/scene/way.ts`.
use super::arex_west::{arex_west, arex_west_at, arex_west_cuts};
use super::askew;
use super::byeollae_bore;
use super::gangdong::{dark_end, macheon_mouth, third_mouth};
use super::jichuk;
use super::bore_room::clear_bores;
use super::bores::{BoreForm, bore_ends, bore_form, ring_wall, slab_track as block_slab};
use super::ballast::{RailFoot, TrackBeds, ballast, line_one_sleeper, shared_sleeper, shoulder_stone, track_bed};
use super::bridges::{cheongdam_roof_end, covered_cheongdam, on_truss, spans};
use super::buffer_stop::buffer_site;
use super::buffer_stop_model::end_of_track;
use super::catenary::{aerial, han_support, overhead, support, supports_on};
use super::gayang::{gayang_gap, gayang_siding};
use super::geometry::*;
use super::guideway::{crossed_guide, guideway_deck, linear_motor, maglev_guide, plinth, power_rail, tyre_guide};
use super::guil::{guil_limits, guil_track};
use super::guro_junction::{guro_bounds, guro_junction, guro_viaducts};
use super::guro_yard::{guro_layout, guro_limits, guro_yard};
use super::gwangmyeong::gwangmyeong_layout;
use super::gwangmyeong_yard;
use super::gyeongin_station::{gaebong_at, gaebong_junction, get_gaebong, gyeongin_bed, gyeongin_siding};
use super::geumjeong_links::falls;
use super::ground_walls;
use super::gyeongui::{cutting_end, gyeongui_footbridge};
use super::gyeongwon_river::{gyeongwon_cuts, gyeongwon_river, gyeongwon_shoulder};
use super::gyeongwon_yard::{gyeongwon_extra, spur_openings, yard_wall_openings};
use super::han::{JUNGANG_END, JUNGANG_LEVEL, han_layout, jungang_apart, on_han, sidings};
use super::hanyang_yard::hanyang_side;
use super::incheon2_track::{centre_walk, cut_wall, parapet_end, slab_line, slab_mouth, slab_parapet, slab_track};
use super::incheon_terminal::{incheon_gap, incheon_start, incheon_track};
use super::bank_floor::{neighbour_floor, one_bed};
use super::jungang::jungang_viaduct;
use super::mapped_roads::{draw_mapped, in_trough, mapped_axes, mapped_bearer, mapped_cuts, mapped_edges, mapped_gap, mapped_points, on_map};
use super::mountain_tunnel::{hill_bore, mountain_lining, mountain_portal, mountain_section};
use super::namwirye::namwirye_approach;
use super::cut_sides::{Sides, own_sides};
use super::daebang::{RAMP, beside_the_hall, daebang_underpass, in_the_box};
use super::far_walls::far_walls;
use super::line1_lineside::line1_lineside;
use super::nine_loop::loop_width;
use super::noryangjin_market::noryangjin_market;
use super::open_bank::{CUTTING_CAP, CUTTING_RECESS, CUTTING_WALL, RIB_TOP, grass_edge_at, open_bank_at, parting_at, ribbed_at};
use super::hapjeong_hood::draw_hapjeong_hood;
use super::oryu_yard::{oryu_limits, oryu_section, oryu_yard};
use super::rail_ground::{
    PierSite, WallFoot, YARD, grid_start, rail_abutment, rail_bank, rail_crosshead, rail_decks, rail_foot, bank_foot, rail_pier_site, rail_viaduct, sided, suburban_bank,
    carried,
};
use super::rigid_ocs::{rigid_ocs, tunnel_ocs};
use super::seongsu::junction_tracks;
use super::seoul_tunnel::{
    bore_at, bore_portal, bore_spacing, city_vaults, early_bores, line_nine_shield, saetgang_cuts, saetgang_portal, seoul_tunnel, shared_arch,
    level_ends, line_nine_vaults, sillim_cuts, sillim_portal,
};
use super::goldline_tunnel::{goldline_cuts, goldline_open_slab, goldline_portal, goldline_power, goldline_slab, goldline_splits, goldline_tunnel};
use super::stations::everline_yard::{depot_openings, service_walk};
use super::other_lines::{YONGSAN_FAN, along, along_within, apart, axis, crosses, crossover_at, line_beside, between_level, handovers, leaves_gyeongbu, mate_roads, other_roads, past_third, rise, self_drawn, third_dark};
use super::sunk_beside::{link_way, slab_beside, risen_way, sunk, sunk_way};
use super::stations::neighbour::{Neighbour, beside_neighbours, neighbour_roads};
use super::split_side::split_side;
use super::stations::mainline_islands::on_mainline_island;
use super::stations::maglev_girder::maglev_viaduct;
use super::seoul_bridges::{DONGHO_RAIL, dongho_truss_reach};
use super::stations::line2_rails::{DANGSAN_RAIL, JAMSIL_PALES, JAMSIL_RAIL, pickets};
use super::gwangun_verge::gwangun_verge;
use super::gyeongchun_spans::gyeongchun_spans;
use super::onyang_hood::{draw_onyang_hood, onyang_support};
use super::sillim_cut;
use super::sindap_bank::draw_sindap_bank;
use super::yongdap_bank::draw_yongdap_bank;
use super::sindorim_hood::draw_sindorim_hood;
use super::stations::bank_scrub::bank_scrub;
use super::stations::bubal_arch::{dark_cut, flat_headwall, hill_lift, orange_arch};
use super::stations::chowol_viaduct::{RAILING, stay_towers, viaduct_rail};
use super::stations::gonjiam_works::gonjiam_works;
use super::stations::gwanggyo::gwanggyo_hoops;
use super::stations::road_boxes::road_box;
use super::tunnel_links::{draw_open_links, nine_bearers};
use super::stations::yeoju_yard::{yeoju_side, yeoju_yard};
use super::heungseon_wood::heungseon_wood;
use super::jayang_hood::{draw_jayang_hood, hood_support};
use super::uline_depot::{depot_ends, on_depot_yard, uline_depot};
use super::uline_towers::uline_towers;
use super::stations::ui_tunnel::{ui_bore, ui_mouth, ui_mouths, ui_points, ui_spacing};
use super::terminal_markers::terminal_markers;
use super::tunnel_cover::tunnel_cover;
use super::turnout::{Axis, far_turnout_end, lone_road, long_yard, platform_end, platform_reach, rail_centre, swap_length, switches, turnout_end};
use super::loop_bed::loop_bed;
use super::platform_bed::platform_bed;
use super::points::between_blades;
use super::twin_bore::{easings, in_twin_bore, twin_bores, vault_rise};
use super::verge::{bare_edges, barriers, dangsan_wall, grass_clump, mast_behind, scrub, slab_edges, trim_grass, verge, verge_land};
use super::wayside::{Lamps, road_axes, wayside};
use super::yard_joins::{draw_joins, join_openings, joins_beside, mains_crossed};
use super::wide_yards::{near_road, wide_spread, wide_yards};
use super::yard_supplies::yard_supplies;
use super::yeongdeungpo::yeongdeungpo_yard;
use super::yeongjong::{yeongjong_bridge, yeongjong_span};
use super::yongsan_flyover::yongsan_flyover;
use super::yongsan_north_yard::{yongsan_north_axes, yongsan_north_yard, yongsan_yard_beside};
use crate::seoul::map::l1::{calling_road, crossovers, locals, on_held_loop, on_loops, open_level, open_limits, open_roads, shuttle_axes, sinnae_crossover, trunk_pair, unused, yard_links};
use crate::seoul::map::{beside, fit_far, fit_gap, fit_siding, uneven};
use crate::seoul::trunk::{Home, beside_view, trunk_far, trunk_gap, trunk_roads, trunk_siding, up_aside};
use crate::canvas::{Align, Baseline, Font, LATIN, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::lines::{clamp, smoothstep};
use crate::material::{KeyMap, Mat, Surfaces, mat, WEB_LOOK};
use crate::model::Model;
use crate::recent::{self, Road};
use crate::seoul::seongsu::{ISLAND_PITCH, seongsu_cell, west, yard_cell};
use crate::seoul::track_spacing::{loop_station, shared_route, spacing};
use std::cell::RefCell;
use std::sync::{Arc, LazyLock, RwLock};

// Course.tunnel samples every 2 m. At a mesh boundary the short tail of
// an open span can round into the tunnel or vice versa. The track and its
// overhead structures must both use the exact zone split instead.
fn underground_at(c: &Course, d: f64) -> bool {
    if c.line.code.starts_with('K') { c.track.zones.iter().rfind(|z| z[0] <= d).unwrap_or(&c.track.zones[0])[1] == 1. } else { c.tunnel(d) }
}
pub(super) fn metro_deck(c: &Course, d: f64) -> bool {
    matches!(c.line.code.as_str(), "K2" | "K3" | "K4" | "K7") && spans(c).iter().any(|s| s.a <= d && d <= s.b)
}
// Section coordinates are relative to the player's road. At a passing
// loop each extra rail tapers onto the adjoining through road. In a
// four-track corridor both pairs remain separate between the stations.
fn split_at(c: &Course, d: f64) -> f64 {
    if on_map(c, d) {
        return 0.;
    }
    let s = c.nearest(d);
    if s.siding.is_none() {
        return 0.;
    }
    if s.stop.code == "211" {
        let w = west(c, s.d, d);
        return if w > 150. || w < -155. { 0. } else { 1. };
    }
    // The east end of Guil has four independent roads up to Guro's
    // junction. Their projected crossing is on two levels, not a turnout.
    // Keep the pairs separate for both sleeper sizing and switch placement.
    if c.line.code == "K1" && s.stop.code == "142" {
        return 1.;
    }
    if s.stop.code == "K119" && c.line.shared {
        return crate::seoul::map::jungnang::share((d - s.d) * c.dir);
    }
    if s.stop.code == "K119" {
        // The toe is on a shallow diagonal, easing to parallel at the heel.
        let side = if d < s.d { -1. } else { 1. };
        let t = clamp(side * (turnout_end(c, s, side) - d) / (if side * c.dir < 0. { 80. } else { 62. }), 0., 1.);
        return t * (1. + t - t * t);
    }
    // The outer roads of Sindorim go on to the branch at one end.
    // So does the third road of Gangdong, in a bore of its own.
    if let Some(end) = crate::seoul::map::outer_end(c, s).or_else(|| crate::seoul::map::third_end(c, s)).filter(|end| (d - s.d) * (end - s.d) >= 0.) {
        return if js::abs(d - s.d) <= js::abs(end - s.d) + 1e-6 { 1. } else { 0. };
    }
    // The leads to the depot at Jichuk lie level with the mains on one side of the station only.
    if let Some(level) = crate::seoul::map::level_lead(c, s, d) {
        return if level { 1. } else { 0. };
    }
    let next = if d > s.d { c.stations.get(s.index + 1) } else { s.index.checked_sub(1).map(|i| &c.stations[i]) };
    if s.parallel && next.is_some_and(|n| n.parallel && n.siding.is_some()) {
        let side = if d > s.d { 1. } else { -1. };
        return match swap_length(c, s, side) {
            Some(length) => smoothstep(0., length, side * (turnout_end(c, s, side) - d)),
            None => 1.,
        };
    }
    // Jungnang has turnouts of its own, which only the shared map follows here.
    let end = if c.line.shared {
        let side = if d < s.d { -1. } else { 1. };
        js::max(js::abs(turnout_end(c, s, side) - s.d), js::abs(far_turnout_end(c, s, side) - s.d))
    } else {
        platform_reach(c, s, d - s.d) + 164. + long_yard(c, s, if d < s.d { -1. } else { 1. })
    };
    return 1. - smoothstep(end - 140., end, js::abs(d - s.d));
}

pub fn island_width(c: &Course, d: f64) -> f64 {
    let s = c.nearest(d);
    // Both guideways at Terminal 1 leave the dome through mouths of their own
    // and only close in beyond them (photos 55734 and 55735).
    let length = if c.line.code == "Kp" && s.stop.code == "101" { 82. } else { platform_reach(c, s, d - s.d) };
    // The roads at Gaehwa close up before the scissors 174 m from the stop.
    let taper = if c.line.code == "K9" && s.stop.code == "901" { 64. } else { 85. };
    let least = if s.stop.code == "K138" { 6.2 } else { 7.4 };
    let own = (clamp(js::or(s.isle.or(s.width).unwrap_or(0.), 8.), least, 11.4) - 0.92) * (1. - smoothstep(length, length + taper, js::abs(d - s.d)));
    apart_width(c, d).map_or(own, |apart| js::max(own, apart))
}
/// The bores of Line 7 at Sinjung-dong run beside the platforms and on, just as
/// far apart, to Bucheon City Hall. Towards Chunui they close in from about 255 m
/// to 430 m, and share a box from 800 m. Read off the plan named in
/// docs/seoul-line7-tunnels.md, which draws them further apart than here.
fn apart_width(c: &Course, d: f64) -> Option<f64> {
    if c.line.code != "K7" {
        return None;
    }
    let find = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let (from, to) = (find("754")?, find("755")?);
    let toward = js::sign(to.d - from.d);
    let (u, length) = ((d - from.d) * toward, js::abs(to.d - from.d));
    let full = from.width? - 0.92;
    if u > length || u < -885. {
        return None;
    }
    Some(crate::lines::mix(full, 4.5, smoothstep(255., 430., -u)) * (1. - smoothstep(800., 885., -u)))
}
/// Whether there are roads beside the running ones: those of a station with
/// loops, or the inner pair of the Gyeongui Line, which runs on between stations.
fn four_roads(c: &Course, d: f64) -> bool {
    js::truthy(split_at(c, d)) || crate::seoul::map::inner_roads(c, d)
}
pub fn siding_at(c: &Course, d: f64) -> f64 {
    if let Some((trunk, at)) = down_road(c, d) {
        return if lone_road(trunk.nearest(at)).is_some() && !up_aside(trunk, at) { siding_at(trunk, at) } else { gap_at(trunk, at) - far_siding_at(trunk, at) };
    }
    recent::road(c.id, Road::Siding, d, || trunk_siding(c, d, || fit_siding(c, d, own_siding(c, d))))
}
/// From the player's road to the one that lies along the platform of `st`. Not 0 for an
/// express that goes past with the road of the locals between itself and the platform.
pub fn platform_road(c: &Course, st: &Platform, d: f64) -> f64 {
    let own = crate::seoul::map::l1::platform_road(c, d);
    let toward = st.side * siding_at(c, st.d);
    if own == 0. && toward > 0. && !super::traffic::island_between(c, st) { siding_at(c, d) } else { own }
}
/// Trains back see the inner or refuge roads of the reference course.
fn down_road(c: &Course, d: f64) -> Option<(&Course, f64)> {
    let lane = c.track.lane.as_ref().filter(|_| crate::seoul::map::has_far(&c.line))?;
    Some((&lane.course, lane.reference(d)))
}
/// The refuge track of the opposite road.
pub fn far_siding_at(c: &Course, d: f64) -> f64 {
    if let Some((trunk, at)) = down_road(c, d) {
        return gap_at(trunk, at) - siding_at(trunk, at);
    }
    recent::road(c.id, Road::FarSiding, d, || {
        let (gap, siding) = (gap_at(c, d), siding_at(c, d));
        gap - siding + lopsided(c, d, gap, siding)
    })
}
/// How much further the inner road of the trains back lies than the mirror
/// image of the one out, on a reference course with four roads. `gap` and `siding` are
/// those of this place, which every caller has measured already.
fn lopsided(c: &Course, d: f64, gap: f64, siding: f64) -> f64 {
    if !crate::seoul::map::has_far(&c.line) {
        return 0.;
    }
    // Beside the trunk its own two roads are the inner ones.
    let own = || {
        let even = gap - fit_siding(c, d, own_siding(c, d));
        fit_far(c, d, even)
    };
    if let Some(far) = trunk_far(c, d, own) {
        return far - (gap - siding);
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        let own = trunk.track.lane.is_none() && crate::seoul::map::has_far(&trunk.line);
        return if own { lopsided(trunk, at, gap_at(trunk, at), siding_at(trunk, at)) } else { 0. };
    }
    // The two refuge roads of the southern lines may end at different places.
    if siding == 0. && c.line.code.starts_with("K1") && !crate::seoul::map::l1::measured_loops(c, d) || lone_road(c.nearest(d)).is_some() {
        return 0.;
    }
    let even = gap - siding;
    fit_far(c, d, even) - even
}
fn own_siding(c: &Course, d: f64) -> f64 {
    if on_map(c, d) {
        return 0.;
    }
    if let Some(crossover) = gaebong_at(c, d) {
        return crossover.siding(d);
    }
    let s = c.nearest(d);
    if s.stop.code == "211" && s.siding.is_some() {
        return (if s.siding.as_deref() == Some("inner") { -1. } else { 1. }) * ISLAND_PITCH * split_at(c, d);
    }
    // The Jungnang platform tracks are about 14.5 m apart across the two
    // mains. Their separation contracts again on the Sangbong approach.
    let width = match s.stop.code.as_str() {
        "K119" if c.line.shared => crate::seoul::map::jungnang::WIDTH,
        "K119" => 4.95 - 0.8 * smoothstep(105., 165., (d - s.d) * c.dir),
        _ => 4.15,
    };
    let base = width * split_at(c, d);
    if s.stop.code == "907" && c.line.code.starts_with("K9") {
        return gayang_siding(s, d, base);
    }
    if c.line.code == "K1" && s.layout.as_deref() == Some("twin") {
        return gyeongin_siding(s, d, base);
    }
    if matches!(s.siding.as_deref(), Some("outer" | "middle" | "beside" | "across")) {
        return base + island_width(c, d);
    }
    if matches!(s.siding.as_deref(), Some("behind" | "beyond")) {
        return -base - island_width(c, d);
    }
    if s.siding.as_deref() == Some("inner") {
        let length = platform_reach(c, s, d - s.d);
        // The islands of the airport line are 7 to 9 m wide.
        if c.line.code == "Ke" && c.line.shared {
            return -base - island_width(c, d);
        }
        return -base - 8.08 * (1. - smoothstep(length, length + 85., js::abs(d - s.d)));
    }
    if s.siding.as_deref() == Some("through") {
        return base * (near_road(c, s) / 4.15);
    }
    return -base;
}

pub fn gap_at(c: &Course, d: f64) -> f64 {
    // The reference course decides how far apart the two roads are.
    if let Some(lane) = &c.track.lane {
        return gap_at(&lane.course, lane.reference(d));
    }
    recent::road(c.id, Road::Gap, d, || trunk_gap(c, d, || fit_gap(c, d, own_gap(c, d))))
}
fn own_gap(c: &Course, d: f64) -> f64 {
    if let Some(gap) = mapped_gap(c, d) {
        return gap;
    }
    if let Some(crossover) = gaebong_at(c, d) {
        return crossover.gap(c, d);
    }
    if let Some(guro) = guro_layout(c, d) {
        return guro.gap;
    }
    if let Some(han) = han_layout(c, d) {
        return han.gap;
    }
    let s = c.nearest(d);
    if s.layout.as_deref() == Some("stacked") {
        return spacing(c, d);
    }
    // At Gaehwa the platform roads remain parallel all the way to the
    // buffers beneath the ticket hall. Only the airport end converges.
    if c.line.code == "K9" && s.stop.code == "901" && (d - s.d) * c.dir < 0. {
        return spacing(c, s.d) + island_width(c, s.d);
    }
    if s.stop.code == "P144-1" {
        // The roads keep their distance through the station and on into the yard.
        return gwangmyeong_yard::WIDTH;
    }
    // Delay the return to open-line spacing until the entire platform
    // clears the train, including the longer approach at Bubal.
    let run = d - s.d;
    let extension = platform_reach(c, s, run) - s.half;
    let base = spacing(
        c,
        if js::truthy(extension) && c.line.code == "Kh" { s.d + js::sign(run) * js::max(0., js::abs(run) - extension) } else { d },
    );
    if s.layout.as_deref() == Some("twin") && s.stop.name == "금정" {
        // The inner pair straddles both Gyeongbu through tracks. Add both
        // transfer islands for Line 4. Ease back before the Beomgye portals.
        // On the shared map each island is as wide as the roads of Line 1 and Line 4 leave it:
        // 11.3 m between their axes (OSM 10.9 and 11.8).
        let wide = if c.line.shared { 8.04 } else { s.width.unwrap() };
        let pair = 13.9 + if c.line.code == "K4" { 2. * (wide + 2. * s.edge) } else { 0. };
        return pair + (base - pair) * smoothstep(135., 460., run.abs());
    }
    if s.stop.code == "907" && c.line.code.starts_with("K9") {
        return gayang_gap(s, d, base, siding_at(c, d));
    }
    if s.siding.as_deref() == Some("outer") || s.siding.as_deref() == Some("through") {
        // Suwon and Dujeong have the Gyeongbu roads between their two islands.
        return js::max(base + 2. * siding_at(c, d), wide_spread(c, s, d).unwrap_or(0.));
    }
    // One road fewer. The middle road lies halfway, or next to the opposite one.
    if s.siding.as_deref() == Some("middle") {
        return base * (1. - split_at(c, d)) + 2. * siding_at(c, d);
    }
    if matches!(s.siding.as_deref(), Some("beside" | "across")) {
        return base + siding_at(c, d);
    }
    if c.line.code == "K1" && s.stop.code == "161" {
        return incheon_gap(c, s, d, base);
    }
    // The Seohae Line and its two islands lie between the mains at Neunggok.
    if s.stop.code == "K321" && s.siding.as_deref() == Some("inner") && c.line.code.starts_with("Kc") {
        let length = platform_reach(c, s, run);
        return base + 30.75 * (1. - smoothstep(length, length + 280., js::abs(run)));
    }
    if let Some(split) = split_side(&c.line.code, &s.stop.code) {
        return base + (split.pitch - base) * (1. - smoothstep(s.half + extension, s.half + extension + 130., js::abs(run)));
    }
    let gap = if s.side < 0. { base } else { base + island_width(c, d) };
    if c.line.code.starts_with("K9") {
        bore_spacing(c, d, gap)
    } else if c.line.code == "Kl" {
        ui_spacing(c, d, gap)
    } else {
        gap
    }
}

fn outer_road(c: &Course, d: f64) -> f64 {
    gaebong_at(c, d).map_or_else(|| js::min(0., siding_at(c, d)), |g| g.left(d))
}
fn left_edge(c: &Course, d: f64) -> f64 {
    let own = || {
        // The express pair shares the bed of the local one.
        let express = open_roads(c, d).map_or(0., |r| js::min(r[0][0], r[1][0]));
        // The third road of Gangdong, Gwangmyeongsageori and Suseo is on one side only.
        let outer = if c.nearest(d).siding.as_deref() == Some("beyond") { 0. } else { outer_road(c, d) };
        js::min(outer + js::min(0., loop_width(c, d)), express)
    };
    mapped_edges(c, d).map_or_else(own, |[left, _]| left)
}
fn right_edge(c: &Course, d: f64) -> f64 {
    let own = || {
        let express = open_roads(c, d).map_or(0., |r| js::max(r[0][0], r[1][0]));
        // The loops of the two roads need not mirror one another.
        let far = if crate::seoul::map::has_far(&c.line) && gaebong_at(c, d).is_none() {
            js::max(gap_at(c, d), far_siding_at(c, d))
        } else {
            gap_at(c, d) - if c.nearest(d).siding.as_deref() == Some("behind") { 0. } else { outer_road(c, d) }
        };
        js::max(far + js::max(0., loop_width(c, d)), express)
    };
    mapped_edges(c, d).map_or_else(own, |[_, right]| right)
}
/// Offsets of the roads besides the two running ones. The middle road of
/// three splits towards both of them past the platforms.
pub fn side_roads(c: &Course, d: f64) -> impl Iterator<Item = f64> + use<> {
    let usual = (!on_map(c, d)).then(|| {
        let extra = siding_at(c, d);
        let lone = lone_road(c.nearest(d));
        let own = (lone != Some(2)).then_some(extra);
        own.into_iter().chain((lone != Some(1)).then(|| far_siding_at(c, d)))
    });
    mapped_axes(c, d).chain(usual.into_iter().flatten()).chain(crate::seoul::map::beside_nose(c, d))
}
/// 분기기의 긴 침목이 본선에서 옆 선로까지 뻗는 거리. 두 방향의 분기기는 서로 다른 자리에 있기도 하다.
/// 셋째 선로만 있는 역에서는 그 선로가 붙는 본선의 침목만 길다. 광운대 남쪽에서는 반대쪽 본선에도 레일 없는
/// 긴 침목이 38 m 놓였다.
fn shared_bearer(c: &Course, d: f64, siding: u8, second: bool) -> f64 {
    let far = siding == 2 || siding == 0 && second;
    let absent = if far { Some(1) } else { Some(2) };
    if siding == 0 && lone_road(c.nearest(d)) == absent {
        0.
    } else if far {
        far_siding_at(c, d) - gap_at(c, d)
    } else {
        siding_at(c, d)
    }
}
/// Where the middle road starts to split, measured from the stop.
fn fork_of(c: &Course, st: &Platform) -> f64 {
    platform_reach(c, st, 1.) + 24.
}
pub fn outer_axis(c: &Course, d: f64, side: f64) -> f64 {
    if side < 0. {
        return left_edge(c, d) - hanyang_side(c, d, -1.) - yeoju_side(c, d, -1.);
    }
    return right_edge(c, d) + hanyang_side(c, d, 1.) + yeoju_side(c, d, 1.);
}

// Single-track box approaches to the stacked Gimpo Airport interchange.
// Length outside the station is estimated. The opposing service runs on
// the other level, so it must disappear with its track and power rail.
const GIMPO_REACH: f64 = 360.;
fn gimpo_level(st: &Platform) -> bool {
    return st.layout.as_deref() == Some("stacked") && (st.stop.code == "902" || st.stop.code == "A05");
}

pub fn is_tube(c: &Course, d: f64) -> bool {
    if crate::seoul::map::leaves_trunk(c, d) {
        return true;
    }
    // A train on the opposite road runs through the same bores. The numbers of
    // the stations it has passed would put the ends of a bore elsewhere.
    if let Some(lane) = &c.track.lane {
        return is_tube(&lane.course, lane.reference(d));
    }
    // Over a trunk both sets of trains see the bores the trunk draws.
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return is_tube(trunk, at);
    }
    if c.line.code.starts_with("K9") || c.line.code == "Ke" {
        let st = c.nearest(d);
        if gimpo_level(st) && js::abs(st.d - d) <= GIMPO_REACH {
            return true;
        }
    }
    if c.line.code.starts_with("K") {
        // The branch leaves Sindorim in a box against that of the loop.
        if crate::seoul::map::party(c, d).is_some() {
            return false;
        }
        if shared_route(c, d, 0.) {
            return true;
        }
        if c.line.code == "KoS" && crate::seoul::map::own_bores(c, d) {
            return true;
        }
        if js::truthy(split_at(c, d)) {
            return false;
        }
        if c.line.code.starts_with("K9") {
            return line_nine_shield(c, d);
        }
        if bore_form(c, d) == Some(BoreForm::Ring) {
            return true;
        }
        if c.track.change_at.is_some_and(|at| js::abs(d - at) < 430.) || crate::seoul::map::own_bores(c, d) {
            return true;
        }
        if c.line.code == "Kl" {
            return ui_bore(c, d);
        }
        // The Eungam loop is a single bore from the first junction to the last.
        if c.line.code == "K6" {
            let s = c.before(d);
            return loop_station(&s.stop.code) || c.stations.get(s.index + 1).is_some_and(|s| loop_station(&s.stop.code));
        }
        let n = number(&c.before(d).stop.code);
        return n >= 405. && n <= 408. || n >= 554. && n <= 558.;
    }
    return ["E", "Z", "N", "F", "Y", "I"].contains(&c.line.code.as_str())
        || c.line.code != "G" && js::floor(c.before(d).d / 1000.) % 4. == 2.;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Proportions {
    pub roof: f64,
    pub side: f64,
    pub tube_r: f64,
    pub cy: f64,
}
pub fn proportions(c: &Course) -> Proportions {
    if c.line.code == "Kn" {
        return Proportions { roof: 4.53, side: 2.49, tube_r: 2.63, cy: 2.07 };
    }
    // Ui-Sinseol Line: conductor rail, and a ceiling 3.7 m above the platforms
    // (Hwagye and Bukhansan Ui photographs, read off the screen doors).
    if c.line.code == "Kl" {
        return Proportions { roof: 4.5, side: 2.94, tube_r: 2.85, cy: 2.1 };
    }
    if c.line.code.starts_with("K") {
        return Proportions { roof: 5.86, side: 2.94, tube_r: 3.06, cy: 2.51 };
    }
    let small = c.line.code == "E";
    let older = c.line.code == "G";
    return Proportions {
        roof: (if small { 4.45 } else { if older { 4.78 } else { 5.48 } }),
        side: (if small { 2.38 } else { 2.66 }),
        tube_r: (if small { 2.44 } else { 2.83 }),
        cy: (if small { 1.87 } else { 2.2 }),
    };
}

/// `Number(text)` of a station code.
fn number(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}
/// Calls `visit(d, i)` at `i * step + off` for every mark in `a..b`.
pub fn interval(a: f64, b: f64, step: f64, visit: &mut dyn FnMut(f64, f64), off: f64) {
    let mut i = ((a - off) / step).ceil();
    while i * step + off < b - 1e-5 {
        visit(i * step + off, i);
        i += 1.;
    }
}
/// The pale plate is painted: the lamps of the tunnel and the headlamps light it.
pub(super) fn plate(kit: &Surfaces, name: &str, text: &str, dark: bool) -> Mat {
    let key = mat(name);
    if kit.has(key) {
        return key;
    }
    let texture = canvas_map(256., 128., |ctx, w, h| {
        ctx.set_fill_style(css(if dark { "#121c25" } else { "#e0dfd3" }));
        ctx.fill_rect(0., 0., w, h);
        ctx.set_fill_style(css(if dark { "#fcab33" } else { "#20242b" }));
        ctx.set_text_align(Align::Center);
        ctx.set_text_baseline(Baseline::Middle);
        ctx.set_font(Font::new(LATIN, 800, 88.));
        ctx.fill_text(text, w / 2., h * 0.53, w * 0.94);
    });
    if dark { kit.sign(name, &Arc::new(texture), 0.87) } else { super::painted::painted(kit, name, texture, 0.57) }
}
// OSM 420058750 leaves the depot-side running road at 333.1 m. The
// simulated opposite road is drawn at the standard spacing, so the two
// approaches need different offsets to reach the same yard point (374.1, 3.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GimpoLead {
    pub start: f64,
    pub end: f64,
    width: f64,
    dir: f64,
}
pub fn gimpo_lead(dir: f64) -> GimpoLead {
    let end = if dir > 0. { 374.08044 } else { 376.26113 };
    GimpoLead { start: end - 41., end, width: if dir > 0. { 5.62925 } else { 6.92234 }, dir }
}
impl GimpoLead {
    pub fn spread(&self, t: f64) -> f64 {
        let u = js::min(1., js::max(0., (t - self.start) / 41.));
        u * u * (self.width * (3. - 2. * u) + 41. * (if self.dir > 0. { 0.214 } else { 0.207 }) * (u - 1.))
    }
}

/// The depot road where it leaves the player's own at Gaehwa.
pub fn depot_lead(c: &Course, d: f64) -> Option<f64> {
    if c.line.code != "K9" || c.dir <= 0. {
        return None;
    }
    let st = c.nearest(d);
    if st.stop.code != "901" {
        return None;
    }
    let lead = gimpo_lead(c.dir);
    let t = d - st.d;
    (t >= lead.start && t <= lead.end).then(|| -lead.spread(t))
}

fn depot_turnout(b: &Batch, station: f64, a: f64, z: f64, lead: GimpoLead) {
    let c = &*b.course;
    let dir = c.dir;
    let GimpoLead { start, end, .. } = lead;
    let at = |t: f64| station + dir * t;
    let lo = js::max(a, at(if dir > 0. { start } else { end }));
    let hi = js::min(z, at(if dir > 0. { end } else { start }));
    if hi <= lo {
        return;
    }
    let road = |d: f64| if dir > 0. { 0. } else { gap_at(c, d) };
    let axis = |d: f64| road(d) - dir * lead.spread((d - station) * dir);
    let g = rail_centre(c.line.train.gauge);
    b.sweep_with(
        ballast(&b.kit),
        lo,
        hi,
        &[P(-2., -0.48), P(-1.41, -0.262), P(1.41, -0.262), P(2., -0.48)],
        0xb2a692,
        1.7,
        1.,
        Sweep { shift: Some(&axis), ..Sweep::default() },
    );
    for q in [-g, g] {
        b.sweep_with(
            Mat::STEEL,
            lo,
            hi,
            &[
                P(q - 0.064, -0.148),
                P(q - 0.015, -0.11),
                P(q - 0.015, -0.022),
                P(q + 0.015, -0.022),
                P(q + 0.015, -0.11),
                P(q + 0.064, -0.148),
            ],
            0x835438,
            1.,
            0.72,
            Sweep { shift: Some(&axis), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::CHROME,
            lo,
            hi,
            &[P(q - 0.0335, -0.022), P(q - 0.032, 0.), P(q + 0.032, 0.), P(q + 0.0335, -0.022)],
            0xc9c6bb,
            1.,
            0.72,
            Sweep { shift: Some(&axis), ..Sweep::default() },
        );
    }
    interval(
        lo,
        hi,
        0.625,
        &mut |d, _| {
            if js::abs(axis(d) - road(d)) >= 2.47 {
                b.box_(Mat::SLEEPER, d, axis(d), -0.212, 2.47, 0.124, 0.248, 0x938c81);
            }
        },
        0.,
    );
    // Match the stagger and messenger at the toe, then ease both onto
    // the straight depot wiring at the shared OSM node.
    let held = |d: f64| {
        let x = axis(d);
        let p = overhead(c, d, x);
        let t = smoothstep(start, end, (d - station) * dir);
        let q = p.x + (x - p.x) * t;
        [b.coord(d, q, p.y + 0.013 + (4.6 - p.y - 0.013) * t), b.coord(d, q, p.top + (5.58 - p.top) * t)]
    };
    // 본선의 받침과 나란한 자리 사이에서는 곧다.
    let wires = |d: f64| {
        let [u, v] = super::wire_spans::between(c, d);
        let (u, v) = (js::max(u, js::min(at(start), at(end))), js::min(v, js::max(at(start), at(end))));
        let (p, q, t) = (held(u), held(v), (d - u) / js::max(1e-6, v - u));
        [0, 1].map(|j| *p[j].clone().lerp(q[j], t))
    };
    let mut previous = wires(lo);
    {
        let mut i = js::floor(lo) + 1.;
        loop {
            let d = js::min(hi, i);
            let next = wires(d);
            for j in 0..2 {
                b.rod(Mat::STEEL, previous[j], next[j], 0.016, 0x594f43, 0.032);
            }
            if d >= hi {
                break;
            }
            previous = next;
            i += 1.;
        }
    }
    interval(
        lo,
        hi,
        6.,
        &mut |d, _| {
            let [low, high] = wires(d);
            b.rod(Mat::BASE, low, high, 0.014, 0x777773, 0.);
        },
        0.,
    );
    let tip = at(start + 4.);
    if tip >= lo && tip < hi {
        let x = road(tip);
        b.box_(Mat::BASE, tip, x + dir * 1.78, -0.11, 0.63, 0.24, 1.21, 0x434548);
        b.box_(Mat::STEEL, tip, x + dir * 1.78, 0.028, 0.65, 0.059, 1.22, 0x8e9190);
        for j in [-1., 1.] {
            b.box_(Mat::STEEL, tip + j * 0.22, x + dir * 0.72, -0.11, 2.35, 0.051, 0.089, 0x56575a);
        }
        b.box_(Mat::STEEL, at(start + 20.), x + dir * (g - 0.154), -0.075, 0.076, 0.119, 4.7, 0x63574a);
    }
}

pub fn running_rail(b: &Batch, a: f64, z: f64, x: f64, x0: Axis, korean: bool, banked: bool) {
    for [a, z] in between_blades(&b.course, a, z, x, x0) {
        whole_rail(b, a, z, x, x0, korean, banked, None);
    }
}
/// `running_rail`과 같지만 비스듬히 엇갈리는 선로에서도 궤간을 지킨다. 침목은 `askew::sleeper`로 놓는다.
/// `unlisted`는 옮기는 목록에 없는 본선이다(`mains_unlisted`).
pub fn leaning_rail(b: &Batch, a: f64, z: f64, x: f64, x0: Axis, unlisted: bool) {
    if askew::squeezed(b, x0, a, z, unlisted) {
        let shift = |d: f64| askew::rail(b, x0, a, z, d, x)[0];
        let stretch = |d: f64| askew::rail(b, x0, a, z, d, x)[1];
        for [u, v] in between_blades(&b.course, a, z, x, x0) {
            whole_rail(b, u, v, x, &shift, true, true, Some(&stretch));
        }
        return;
    }
    let ground = |d: f64| askew::on_ground(b, x0, d);
    let wide = |d: f64| askew::widening(askew::lean(&ground, a, z, d));
    let stretch: Option<Axis> = if askew::askew(&ground, a, z) { Some(&wide) } else { None };
    for [u, v] in between_blades(&b.course, a, z, x, x0) {
        whole_rail(b, u, v, x, x0, true, true, stretch);
    }
}
#[allow(clippy::too_many_arguments)]
fn whole_rail(b: &Batch, a: f64, z: f64, x: f64, x0: Axis, korean: bool, banked: bool, stretch: Option<Axis>) {
    let web = if korean { Mat::RAIL_WEB } else { Mat::GRIME };
    b.sweep_with(
        web,
        a,
        z,
        &[
            P3(x - 0.07, -0.15, 0.4),
            P(x - 0.068, -0.132),
            P(x - 0.012, -0.112),
            P(x - 0.011, -0.052),
            P(x - 0.0335, -0.044),
            P(x - 0.0335, -0.013),
            P(x + 0.0335, -0.013),
            P(x + 0.0335, -0.044),
            P(x + 0.011, -0.052),
            P(x + 0.012, -0.112),
            P(x + 0.071, -0.132),
            P3(x + 0.07, -0.15, 0.4),
        ],
        if korean { 0x724c36 } else { 0xa88570 },
        0.65,
        2.2,
        Sweep { shift: Some(x0), stretch, banked, uv_origin: js::floor(a / 65.) * 65., ..Sweep::default() },
    );
    b.sweep_with(
        Mat::CHROME,
        a,
        z,
        &[
            P3(x - 0.0335, -0.013, 0.42),
            P(x - 0.032, -0.004),
            P(x - 0.02, 0.),
            P(x + 0.022, 0.),
            P(x + 0.033, -0.004),
            P3(x + 0.0335, -0.013, 0.42),
        ],
        if korean { 0xd7c9b5 } else { 0xeceef2 },
        1.,
        2.,
        Sweep { shift: Some(x0), stretch, banked, ..Sweep::default() },
    );
}

/// `siding` picks the loop track of the own (1) or the opposite (2) road.
pub fn rails(b: &Batch, a: f64, z: f64, second: bool, siding: u8, axis: Option<Axis>) {
    let c = &*b.course;
    let t = &c.line.train;
    let own = |d: f64| match siding {
        1 => siding_at(c, d),
        2 => far_siding_at(c, d),
        _ if second => gap_at(c, d),
        _ => 0.,
    };
    let x0 = axis.unwrap_or(&own);
    if t.code == "Kj" || t.code == "Kn" {
        let crossed = axis.is_none() && siding == 0 && t.code == "Kj";
        return if crossed { crossed_guide(b, a, z, second, x0) } else { tyre_guide(b, a, z, x0) };
    }
    if t.code == "Kk" {
        linear_motor(b, a, z, x0);
    }
    if t.code == "Kp" {
        let far = |d: f64| gap_at(c, d);
        maglev_guide(b, a, z, x0, (!second && siding == 0).then_some(&far));
        return;
    }
    let g = rail_centre(t.gauge);
    let m = c.nearest((a + z) / 2.);
    // A road raised over the player's tunnel lies on the surface.
    let ground = b.above() || !underground_at(c, (a + z) * 0.5);
    if slab_line(c) {
        for s in [-1., 1.] {
            running_rail(b, a, z, g * s, x0, true, true);
        }
        return slab_track(b, a, z, x0, second, g, if ground { 1. } else { 0.62 });
    }
    let lead = (ground && c.line.code == "K9" && m.stop.code == "901" && second == (c.dir < 0.)).then(|| gimpo_lead(c.dir));
    if let Some(lead) = lead {
        depot_turnout(b, m.d, a, z, lead);
    }
    let korean = c.line.code.starts_with("K");
    let deck = on_han(c, (a + z) / 2.);
    let covered = covered_cheongdam(c, (a + z) / 2.);
    let bridge = ground && (deck || c.line.code == "T" && on_truss(c, (a + z) / 2.));
    // 양촌의 바깥은 굴 어귀부터 승강장 끝까지 굴 안과 같은 콘크리트 판이다.
    let open_slab = ground && goldline_open_slab(c, (a + z) / 2.);
    let stone = ground && c.line.code != "G" && !bridge && t.code != "Kk" && !open_slab;
    // 두 방향이 한 장면을 달리므로 반대쪽 본선과 대피선에도 체결구가 있어야 한다. 축을 따로 받은 옆 선로는 뺀다.
    let bare = second && (WEB_LOOK || !korean || axis.is_some());
    let width = 1.82;
    // On the Byeollae extension both have to agree: Jangja Lake Park has sleepers, and so has
    // the end towards the old Line 8.
    let middle = (a + z) / 2.;
    let slab = !ground && block_slab(c, middle) && (c.line.code != "K8" || byeollae_bore::slab(c, middle));
    let pat =
        |d: f64, _: f64, _: f64| if covered { 0.44 } else { if ground { 1. } else { 0.54 + 0.12 * js::pow(js::cos(d * 0.83), 2.) } };
    if bridge {
        // The open deck shows dark steel stringers and a narrow grated walk.
        for side in [-1., 1.] {
            let q = g * side;
            b.sweep_with(
                Mat::PAINT,
                a,
                z,
                &[P(q - 0.17, -0.57), P(q - 0.17, -0.29), P(q + 0.17, -0.29), P(q + 0.17, -0.57)],
                0x633e2e,
                1.,
                2.4,
                Sweep { shift: Some(x0), ..Sweep::default() },
            );
            let guard = q - side * 0.216;
            b.sweep_with(
                Mat::GRIME,
                a,
                z,
                &[P(guard - 0.055, -0.149), P(guard - 0.053, -0.048), P(guard + 0.045, -0.048), P(guard + 0.047, -0.149)],
                0x995a35,
                0.71,
                2.6,
                Sweep { shift: Some(x0), ..Sweep::default() },
            );
            b.sweep_with(
                Mat::STEEL,
                a,
                z,
                &[P(guard - 0.045, -0.044), P(guard + 0.037, -0.044)],
                0x886045,
                1.,
                2.6,
                Sweep { shift: Some(x0), ..Sweep::default() },
            );
        }
        b.sweep_with(
            Mat::GRIME,
            a,
            z,
            &[P(-0.23, -0.124), P(0.23, -0.124)],
            0x9d8171,
            0.91,
            2.3,
            Sweep { shift: Some(x0), ..Sweep::default() },
        );
        interval(a, z, 1.25, &mut |d, _| b.box_(Mat::STEEL, d, x0(d), -0.118, 0.466, 0.015, 0.023, 0x4d413c), 0.);
    } else if stone && korean {
        track_bed(b, a, z, x0, !second, pat((a + z) / 2., 0., 0.));
    } else if t.code == "Kk" {
        guideway_deck(b, a, z, x0, second);
    } else if slab {
        // The slab lies between two shallow gutters. 레일과 함께 기울고, 홈의 바닥은 평평하게 남는다(추정).
        let lean = |d: f64| if WEB_LOOK { 0. } else { js::sin(b.frame(d).roll) * b.layout_sign(d) };
        let tilted = |d: f64, x: f64, y: f64| if y > -0.3 { y + x * lean(d) } else { y };
        let bed = [P(-width, -0.34), P(-1.36, -0.34), P(-1.36, -0.2), P(1.36, -0.2), P(1.36, -0.34), P(width, -0.34)];
        let form = Sweep { shift: Some(x0), lum: Some(&pat), height: Some(&tilted), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &bed, 0x8d897f, 2.4, 2.5, form);
    } else {
        // 굴 안의 도상은 침목과 함께 기운다(추정). 가장자리는 제자리에 두어 들린 쪽에 틈이 생기지 않게 하고,
        // 낮은 쪽은 굴 바닥(-0.38 m)보다 위에 남긴다.
        const FLOOR: f64 = -0.36;
        // 침목 없이 판에 놓인 굴은 그 판이 따로 기운다.
        let leans = !WEB_LOOK && korean && !ground && !goldline_slab(c) && c.line.code != "Kl";
        let tilted = |d: f64, x: f64, y: f64| {
            if js::abs(x) > 1.6 { y } else { js::max(y + x * js::sin(b.frame(d).roll) * b.layout_sign(d), FLOOR) }
        };
        let height: Option<&dyn Fn(f64, f64, f64) -> f64> = if leans { Some(&tilted) } else { None };
        b.sweep_with(
            if stone { Mat::STONE } else if open_slab { Mat::CEMENT } else { Mat::BED },
            a,
            z,
            &[
                P3(-width, -0.32, 0.2),
                P3(-1.34, -0.274, 0.64),
                P(-1., -0.264),
                P(-0.5, -0.29),
                P(0., -0.28),
                P(1.1, -0.275),
                P3(1.5, -0.28, 0.55),
                P3(width, -0.32, 0.2),
            ],
            if stone { 0xada9a5 } else { 0x9d9b99 },
            if stone { 1.35 } else { 2.4 },
            2.5,
            Sweep { shift: Some(x0), lum: Some(&pat), height, ..Sweep::default() },
        );
    }
    if !bridge {
        b.sweep_with(
            Mat::RUBBER,
            a,
            z,
            &[P(-1.77, -0.42), P(1.77, -0.42)],
            0x252226,
            1.,
            3.,
            // 자갈과 함께 기울인다. 굽은 곳에서 안쪽 끝이 자갈 위로 나와 검은 띠로 보였다.
            Sweep { shift: Some(x0), banked: stone && korean, ..Sweep::default() },
        );
    }
    for s in [-1., 1.] {
        let x = g * s;
        running_rail(b, a, z, x, x0, korean, korean);
        // The textured bed already shades the rail feet and individual pads.
        if !(stone && korean) {
            b.sweep_with(
                Mat::RUBBER,
                a,
                z,
                &[P3(x - 0.135, -0.194, 0.25), P3(x, -0.195, 0.06), P3(x + 0.135, -0.194, 0.25)],
                0x392c22,
                1.,
                2.,
                Sweep { shift: Some(x0), banked: korean, ..Sweep::default() },
            );
        }
    }
    if c.line.code == "E" {
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[P(-0.18, -0.095), P(-0.145, -0.074), P(0.145, -0.074), P(0.18, -0.095)],
            0xa9a8a1,
            1.,
            2.,
            Sweep { shift: Some(x0), ..Sweep::default() },
        );
    }
    // The Goldline and Ui-Sinseol bores carry the rails on plain slabs,
    // without sleepers.
    let poured = open_slab || !ground && (goldline_slab(c) || c.line.code == "Kl");
    if poured {
        // 굽은 곳에서 들린 쪽의 밑이 바닥에서 뜨지 않게 더 깊이 묻는다.
        let foot = if WEB_LOOK { -0.34 } else { -0.4 };
        let bed = [P3(-1.18, foot, 0.6), P(-1.14, -0.154), P(1.14, -0.154), P3(1.18, foot, 0.6)];
        let along = Sweep { shift: Some(x0), lum: Some(&pat), banked: true, ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &bed, 0x8d8b85, 3., 2.5, along);
    }
    let borne = nine_bearers(c, a, z);
    let own_way = |d: f64| askew::on_ground(b, x0, d);
    let rng = random(js::round(a * 112.));
    interval(
        a,
        z,
        0.625,
        &mut |d, _| {
            let x = x0(d);
            let roll = b.frame(d).roll * c.layout_sign(d);
            let concrete = korean && ground && !bridge;
            // Long timbers and bearers continue under both rails in a turnout.
            // Skip the overlapping second sleeper instead of drawing two coplanar faces.
            let single = c.track.sections.is_some() && shared_route(c, d, 122.);
            let macheon = if c.line.code == "K5" { crate::seoul::map::beside_nose(c, d).map_or(0., js::abs) } else { 0. };
            if axis.is_some() && macheon > 0. && macheon < 2.47 {
                return;
            }
            // 줄기에서 갈라지는 다른 노선의 선로도 침목이 겹칠 만큼 가까운 동안은 그 묶음의 긴 침목에 놓인다.
            if axis.is_some() && concrete && stone && let Some(ties) = joining_ties(b, d, x) {
                if let Some([from, long]) = ties {
                    group_sleeper(b, d, d, [from, long], g);
                }
                return;
            }
            // 1호선에서는 줄기의 선로 모두를 함께 보고 침목을 나눈다. 신내의 건넘선에서도 그렇고, 거기는 두 본선이 아직 5 m 떨어져 있어
            // 단선 어귀의 긴 침목과 겹치지 않는다.
            let crossed = axis.is_none() && sinnae_crossover(c, d);
            let along = axis.is_none() && (!single || crossed) && lead.is_none() && c.line.shared && (c.line.code.starts_with("K1") || crossed);
            if along && concrete && stone && mapped_bearer(c, d, x).is_none() {
                let which = if siding == 0 { usize::from(second) } else { 1 + usize::from(siding) };
                if let Some([from, long]) = trunk_ties(b, d)[which].1 {
                    group_sleeper(b, d, d, [from, if long == 0. { crossing_bearer(b, d, x) } else { long }], g);
                }
                return;
            }
            let spread = if axis.is_some() {
                0.
            } else if let Some(beside) = mapped_bearer(c, d, x) {
                beside
            } else {
                if let Some(lead) = lead {
                    -c.dir * lead.spread((d - m.d) * c.dir)
                } else {
                    if single {
                        gap_at(c, d)
                    } else {
                        if korean && four_roads(c, d) {
                            shared_bearer(c, d, siding, second)
                        } else if second {
                            0.
                        } else {
                            // The first bearers of the road for Macheon.
                            -macheon
                        }
                    }
                }
            };
            if (single && second || siding != 0) && js::abs(spread) < 2.47 {
                return;
            }
            // 천안의 두 대피선은 한 선로로 모였다가 상행에 합쳐진다. 다리 위에서도 먼저 놓은 선로의 침목만 둔다.
            let shared = match siding {
                1 => js::abs(x - gap_at(c, d)) < 0.3,
                2 => js::abs(x - siding_at(c, d)) < 0.3,
                _ => false,
            };
            if shared && c.line.code == "K1S" && m.stop.code == "P169" {
                return;
            }
            if axis.is_some() && on_map(c, d) && js::min(js::abs(x), js::abs(x - gap_at(c, d))) < 2.47 {
                return;
            }
            let extra = if js::abs(spread) < 2.47 { spread } else { 0. };
            if concrete && stone {
                let extra = if extra == 0. { crossing_bearer(b, d, x) } else { extra };
                return line_one_sleeper(b, d, x, extra, g);
            }
            if t.code == "Kk" && extra == 0. {
                return plinth(b, d, x, g, roll, !bare);
            }
            if borne(d, x) {
                // Its rails rest on the bearers of a turnout.
            } else if slab && extra == 0. {
                for side in [-1., 1.] {
                    let h = if WEB_LOOK { 0. } else { side * g * js::sin(roll) };
                    b.box_r(Mat::CEMENT, d, x + side * g, h - 0.205, 0.7, 0.1, 0.3, 0xa39e90, 0., 0., roll);
                }
            } else if !poured {
            // 강동을 지나 마천지선이 5호선의 상자 안에서 갈라진다. 긴 침목을 벗어난 뒤에는 제 선로에 직각으로 놓는다. 5호선에 직각이던
            // 때에는 레일과 9도쯤 어긋나, 두 레일이 한 침목에 나란히 놓이지 않았다. 갈림 뒤의 침목을 이렇게 놓은 것은 추정이다.
            let turn = if !WEB_LOOK && axis.is_some() && macheon > 0. { -js::atan(askew::lean(&own_way, a, z, d)) } else { 0. };
            b.box_r(
                Mat::SLEEPER,
                d,
                x + extra * 0.5,
                -0.212,
                (if concrete { 2.47 } else { 2.26 }) + js::abs(extra),
                0.124,
                if concrete { 0.248 } else { 0.216 },
                tint(
                    if bridge { 0x553d32 } else { if concrete { 0x9e9488 } else { if ground { 0x716862 } else { 0x544f4a } } },
                    0.61 + rng.next() * 0.42,
                ),
                turn,
                0.,
                roll,
            );
            }
            if bare {
                return;
            }
            for side in [-1., 1.] {
                let h = side * g * js::sin(roll);
                b.box_r(Mat::STEEL, d, x + side * g, h - 0.144, 0.266, 0.018, 0.151, 0x50382b, 0., 0., roll);
                for clip in [-1., 1.] {
                    b.box_r(Mat::BASE, d, x + side * g + clip * 0.092, h - 0.119, 0.05, 0.044, 0.075, 0x594336, 0., 0.14, roll);
                    if concrete {
                        b.box_r(
                            Mat::STEEL,
                            d,
                            x + side * g + clip * 0.078,
                            h - 0.092,
                            0.068,
                            0.024,
                            0.089,
                            0x695141,
                            0.,
                            0.,
                            roll + clip * 0.27,
                        );
                    }
                }
            }
        },
        0.,
    );
    if js::truthy(t.wire) {
        if m.stop.code == "P144-1" {
            let hall = gwangmyeong_layout(m.d, c.dir);
            if (a + z) / 2. >= hall.start && (a + z) / 2. <= hall.end {
                return;
            }
        }
        // 건넘선의 전선은 줄기의 장면에서처럼 없다(`crossover_roads`).
        if axis.is_some() && crossover_at(c, (a + z) / 2., x0((a + z) / 2.)) {
            return;
        }
        contact_run(b, a, z, x0);
    } else if t.code == "Kk" {
        // The rail changes over to the walkway side along a side platform.
        let outer = if second { 1. } else { -1. };
        let (from, to) = (m.d - m.half - 5., m.d + m.half + 5.);
        let mut cuts: Vec<f64> = depot_openings(c, a, z, outer).into_iter().flatten().chain([from, to]).filter(|&d| d > a + 0.05 && d < z - 0.05).collect();
        cuts.extend([a, z]);
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.windows(2) {
            let [p, q] = [pair[0], pair[1]];
            // The yard track crosses here, so the rail is left out.
            let mid = (p + q) / 2.;
            if (outer < 0.) != second && !depot_openings(c, mid, mid + 0.1, outer).is_empty() {
                continue;
            }
            let inside = (p + q) / 2. > from && (p + q) / 2. < to;
            let x = if inside && m.layout.as_deref() == Some("side") { -outer * 1.15 } else { outer * 1.5 };
            power_rail(b, p, q, x, x0);
        }
    } else {
        let side = if goldline_slab(c) && siding == 0 {
            goldline_power(c, (a + z) / 2., second)
        } else if m.side > 0. {
            -1.
        } else {
            1.
        };
        let x = 1.15 * side;
        b.sweep_with(
            Mat::RUBBER,
            a,
            z,
            &[P(x - 0.085, 0.064), P(x - 0.087, 0.177), P(x + 0.085, 0.177), P(x + 0.085, 0.064)],
            0x77654e,
            1.,
            2.,
            Sweep { shift: Some(x0), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[P(x - 0.055, 0.085), P(x - 0.055, 0.117), P(x + 0.055, 0.117), P(x + 0.055, 0.085)],
            0x847661,
            1.,
            2.,
            Sweep { shift: Some(x0), ..Sweep::default() },
        );
        interval(
            a,
            z,
            2.5,
            &mut |d, _| {
                b.box_(Mat::BASE, d, x0(d) + x, 0.006, 0.115, 0.29, 0.09, 0x4c3c36);
                b.box_(Mat::BASE, d, x0(d) + x, 0.195, 0.18, 0.02, 0.063, 0x423c34);
            },
            0.,
        );
    }
}

//  Build the overhead conductors of one track, between structure boundaries.
pub fn contact_run(b: &Batch, mut a: f64, mut z: f64, x0: Axis) {
    let c = &*b.course;
    let t = &c.line.train;
    let mid = (a + z) / 2.;
    let ground = b.above() || !underground_at(c, mid);
    let korean = c.line.code.starts_with("K");
    let m = c.nearest(mid);
    if korean && rigid_ocs(b, a, z, x0, proportions(c).roof) {
        return;
    }
    let h = t.wire;
    if ground && korean {
        if c.line.code == "K9" && m.stop.code == "901" {
            let end = m.d - c.dir * 85.;
            if c.dir > 0. {
                a = js::max(a, end);
            } else {
                z = js::min(z, end);
            }
            if z <= a {
                return;
            }
        }
        if !super::byeongjeom_dive::wires(b, a, z, x0) {
            aerial(b, a, z, x0);
        }
        return;
    }
    if korean {
        let dim = proportions(c);
        let nine = c.line.code.starts_with("K9");
        let tube = is_tube(c, mid);
        let mountain = !tube && mountain_section(c, mid);
        let arch = !tube && shared_arch(c, mid);
        let station = js::abs(mid - m.d) < platform_reach(c, m, mid - m.d);
        // Intersect the hangers with the same box, shield or vault used by
        // seoulTunnel and mountainLining. The station has a higher slab.
        tunnel_ocs(b, a, z, x0, dim.roof, &|d, x| {
            if station {
                return dim.roof + 0.39;
            }
            if tube && m.layout.as_deref() != Some("stacked") {
                let r = if nine { 3.42 } else { dim.tube_r };
                return (if nine { 2.59 } else { dim.cy }) + js::sqrt(js::max(0., r * r - js::pow(x - x0(d), 2.)));
            }
            if !arch && !mountain {
                return dim.roof;
            }
            let extra = loop_width(c, d) / 2.;
            let middle = gap_at(c, d) / 2.;
            let center = middle + extra;
            let half = middle + js::abs(extra) + (if mountain { 3.45 } else { dim.side - js::min(0., siding_at(c, d)) });
            return (if mountain { 2.12 } else { 2.54 })
                + (if mountain { 5.03 } else { 4.05 * vault_rise(c, d) }) * js::sqrt(js::max(0., 1. - js::pow((x - center) / half, 2.)));
        });
        return;
    }
    b.sweep_with(
        Mat::STEEL,
        a,
        z,
        &[P3(-0.019, h - 0.013, 0.64), P(-0.012, h + 0.02), P(0.012, h + 0.02), P3(0.019, h - 0.013, 0.64)],
        0x958679,
        1.,
        2.,
        Sweep { shift: Some(x0), ..Sweep::default() },
    );
    b.sweep_with(
        Mat::STEEL,
        a,
        z,
        &[P(-0.035, h + 0.045), P(-0.035, h + 0.13), P(0.035, h + 0.13), P(0.035, h + 0.045)],
        0x75756e,
        1.,
        2.,
        Sweep { shift: Some(x0), ..Sweep::default() },
    );
    let vaulted = !ground && !is_tube(c, (a + z) / 2.) && mountain_section(c, (a + z) / 2.);
    interval(
        a,
        z,
        7.5,
        &mut |d, _| {
            let x = x0(d);
            let top = if vaulted { 6.93 } else { proportions(c).roof };
            b.box_(Mat::STEEL, d, x, h + 0.141, 0.23, 0.055, 0.126, 0xa8acac);
            if c.tunnel(d) || js::abs(d - m.d) <= m.half {
                b.box_(Mat::STEEL, d, x, (top + h) / 2., 0.053, top - h - 0.2, 0.05, 0x515357);
                b.pole(Mat::BASE, d, x, h + 0.26, 0.077, 0.16, 0x968c6e);
                b.box_(Mat::STEEL, d, x, top - 0.17, 1.75, 0.087, 0.08, 0x7b7d7c);
            }
        },
        0.23,
    );
}

fn tunnel(b: &Batch, a: f64, z: f64, tube: bool) {
    let c = &*b.course;
    let dim = proportions(c);
    let r = dim.tube_r;
    let cy = dim.cy;
    if !tube && mountain_section(c, (a + z) / 2.) {
        return mountain_lining(b, a, z, &|d| gap_at(c, d));
    }
    if c.line.code == "Km" {
        return goldline_tunnel(b, a, z);
    }
    if c.line.code.starts_with("K") {
        seoul_tunnel(b, a, z, tube);
        return;
    }
    let h = dim.roof;
    let wall = if tube { r } else { dim.side };
    let other = |d: f64| right_edge(c, d);
    let left = |d: f64| left_edge(c, d);
    let pow = |d: f64, _x: f64, y: f64| {
        return (0.26 + 0.74 * js::pow(0.5 + 0.5 * js::cos((d - 1.25) * PI / 7.5), 3.))
            * (0.48 + 0.4 * js::min(1., y / 1.2))
            * (0.89 + 0.11 * js::sin(d * 0.24));
    };
    // Close the structure under both tracks, including the centre service path
    // where tracks diverge to wrap around island platforms.
    b.sweep(
        Mat::BED,
        a,
        z,
        &[P(-wall - (if tube { 0.4 } else { 13. }), -0.39), P(if tube { wall + 0.2 } else { wall + 30. }, -0.39)],
        0x474444,
        2.6,
        3.2,
    );
    if tube {
        let mut profile: Vec<ProfilePoint> = vec![];
        for i in (0..=28).map(f64::from) {
            let t = -0.34 * PI + i / 28. * PI * 1.68;
            profile.push(P(r * js::cos(t), cy + r * js::sin(t)));
        }
        b.sweep_with(Mat::LINER, a, z, &profile, 0xadafb5, 2.4, 1.6, Sweep { lum: Some(&pow), ..Sweep::default() });
        interval(
            a,
            z,
            1.25,
            &mut |d, j| {
                let mut prev = b.coord(d, r * js::cos(-0.33 * PI), cy + r * js::sin(-0.33 * PI));
                for i in (1..=16).map(f64::from) {
                    let theta = (-0.33 + i / 16. * 1.66) * PI;
                    let next = b.coord(d, r * js::cos(theta), cy + r * js::sin(theta));
                    b.rod(Mat::RUBBER, prev, next, if j % 6. == 0. { 0.04 } else { 0.017 }, 0x302d2a, 0.);
                    if i % 2. == 0. && j % 3. == 0. {
                        b.box_(Mat::STEEL, d, (r - 0.04) * js::cos(theta), cy + (r - 0.04) * js::sin(theta), 0.095, 0.08, 0.16, 0x625b52);
                    }
                    prev = next;
                }
            },
            0.,
        );
    } else {
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P3(-wall, -0.3, 0.36), P(-wall, 0.1), P(-wall, h - 0.59), P(-wall + 0.32, h - 0.25)],
            0x948884,
            2.55,
            1.5,
            Sweep { shift: Some(&left), lum: Some(&pow), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(wall - 0.32, h - 0.25), P(wall, h - 0.59), P(wall, 0.1), P3(wall, -0.3, 0.36)],
            0x928a85,
            2.55,
            1.5,
            Sweep { shift: Some(&other), lum: Some(&pow), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::LINER,
            a,
            z,
            &[P3(-wall + 0.25, h - 0.22, 0.57), P(1.94, h), P3(wall + 32., h + 0.55, 0.56)],
            0x868178,
            2.55,
            2.25,
            Sweep { shift: Some(&left), lum: Some(&pow), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::LINER,
            a,
            z,
            &[P3(-2.3, h - 0.015, 0.57), P3(wall - 0.24, h - 0.21, 0.57)],
            0x766e62,
            2.55,
            2.25,
            Sweep { shift: Some(&other), lum: Some(&pow), ..Sweep::default() },
        );
        b.sweep(Mat::BED, a, z, &[P(0.75, -0.355), P(wall + 1., -0.355)], 0x575450, 3.4, 3.2);
        interval(
            a,
            z,
            4.4,
            &mut |d, i| {
                let x = other(d) / 2.;
                if x > 1.83 && !js::truthy(split_at(c, d)) {
                    b.box_(Mat::COLUMN, d, x, h / 2. - 0.27, 0.28, h + 0.22, 0.26, 0x494746);
                    b.box_(Mat::BASE, d, x, h - 0.39, 0.56, 0.26, 0.42, 0x5a5149);
                    if i % 4. == 1. {
                        b.box_(Mat::PAINT, d, x, 0.81, 0.306, 0.116, 0.274, 0xbaa266);
                    }
                    b.box_(Mat::BASE, d, x, h - 0.24, other(d) + wall * 2., 0.23, 0.24, 0x443e38);
                }
            },
            0.,
        );
    }
    let interval_x = |s: f64, d: f64| s * (wall - (if tube { 0.36 } else { 0.04 })) + (if s == 1. && !tube { other(d) } else { left(d) });
    for side in [-1., 1.] {
        let shift = |d: f64| interval_x(side, d);
        let w = 0.41 * side;
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P3(-w, -0.29, 0.45), P(-w, 0.06), P3(w * 0.95, 0.06, 0.2)],
            0x77736d,
            1.8,
            2.6,
            Sweep { shift: Some(&shift), lum: Some(&pow), ..Sweep::default() },
        );
        for i in (0..8).map(f64::from) {
            let y = 0.43 + i * 0.124 + (if i > 4. { 0.44 } else { 0. });
            let x = -side * (0.15 + i % 2. * 0.035);
            let rr = if i == 5. { 0.062 } else { 0.041 };
            b.sweep_with(
                if i > 4. { Mat::STEEL } else { Mat::RUBBER },
                a,
                z,
                &[
                    P(x - rr, y),
                    P(x - rr * 0.65, y + rr),
                    P(x + rr * 0.63, y + rr),
                    P(x + rr, y),
                    P(x + rr * 0.55, y - rr),
                    P(x - rr * 0.64, y - rr),
                    P(x - rr, y),
                ],
                if i == 7. { 0x633326 } else { if i > 4. { 0x595354 } else { 0x26272c } },
                1.,
                3.25,
                Sweep { shift: Some(&shift), ..Sweep::default() },
            );
        }
        interval(
            a,
            z,
            2.5,
            &mut |d, i| {
                let x = shift(d);
                b.box_(Mat::STEEL, d, x - side * 0.055, 1.14, 0.085, 1.72, 0.058, 0x5c564c);
                for y in [0.35, 1.41, 1.96] {
                    b.box_(Mat::STEEL, d, x - side * 0.13, y, 0.34, 0.05, 0.061, 0x6d635a);
                }
                if i % 8. == 4. {
                    b.box_(Mat::PAINT, d, x - side * 0.201, 1.05, 0.22, 0.55, 0.46, 0x7a2921);
                    b.box_(Mat::DIM, d, x - side * 0.32, 1.22, 0.03, 0.06, 0.31, 0xd3c7ad);
                }
            },
            0.,
        );
    }
    interval(
        a,
        z,
        7.5,
        &mut |d, i| {
            let s = if i % 2. == 0. { -1. } else { 1. };
            let y = if tube { cy + 0.67 } else { 2.85 };
            let x = interval_x(s, d) - s * 0.135;
            b.box_(Mat::STEEL, d, x, y, 0.143, 0.21, 1.64, 0x54544f);
            b.box_(Mat::LAMP, d, x - s * 0.09, y, 0.058, 0.084, 1.45, if i % 9. == 0. { 0xffc85c } else { 0xc4e4fe });
            b.box_(Mat::BASE, d, x - s * 0.09, y, 0.07, 0.12, 0.022, 0x6d7275);
            if i % 2. == 0. {
                b.box_(Mat::DIM, d, -1.73, 0.09, 0.085, 0.1, 0.14, 0xffdab1);
            }
        },
        1.25,
    );
    interval(
        a,
        z,
        50.,
        &mut |d, _| {
            let x = interval_x(-1., d) + 0.34;
            let km = js::floor(c.chainage(d) / 100.);

            let key = plate(&b.kit, &format!("km{}", js::string(km)), &js::to_fixed(km / 10., 1), false);
            b.own_sign(key);
            b.box_(Mat::PAINT, d, x, 1.83, 0.38, 0.22, 0.045, 0x433f39);
            b.face(key, d - 0.026 - b.print_gap(d), x, 1.83, 0.35, 0.185, 0., WHITE, 0.);
        },
        0.,
    );
    interval(
        a,
        z,
        137.5,
        &mut |d, _| {
            let x = 1.8;
            b.box_(Mat::RUBBER, d, x, 1.56, 0.21, 0.63, 0.125, 0x151719);
            b.box_(Mat::STEEL, d, x, 0.68, 0.055, 1.6, 0.051, 0x635e5d);
            b.box_(Mat::LIGHT, d - 0.077, x, 1.72, 0.086, 0.086, 0.036, rgb(0.025, 2.52, 1.16));
            b.box_(Mat::BASE, d - 0.077, x, 1.49, 0.084, 0.084, 0.036, 0x422d28);
        },
        42.,
    );
}

/// Weathered light grey concrete, above what a hex colour reaches on the brown texture.
const PALE_CUT: Color = rgb(1.12, 1.12, 1.06);
/// The cement print is dark. This brings it up to clean, dry concrete.
static PALE_CEMENT: LazyLock<Color> = LazyLock::new(|| tint(0xe3dccd, 2.2));
/// The cutting between Sinhyeon and Siheung City Hall: plain pale walls without a
/// coping or a rail (Ym81vVETkzY 63 s).
fn plain_trough(c: &Course, d: f64) -> bool {
    if crate::material::WEB_LOOK || c.line.code != "Ki" {
        return false;
    }
    let at = c.before(d);
    let next = c.stations.get(at.index + 1).unwrap_or(at);
    matches!((&*at.stop.code, &*next.stop.code), ("S20", "S22") | ("S22", "S20"))
}
/// Weathered light grey concrete, above what a hex colour reaches on the brown texture.
/// From the axis `x` of a road on a ramp of its own to the wall on `side`. The mains run as close as
/// 4.2 m, and the wall on that side stands clear of their trains.
fn ramp_half(c: &Course, d: f64, x: f64, side: f64) -> f64 {
    let near = open_roads(c, d).into_iter().flatten().map(|[r, _]| (r - x) * side).filter(|r| *r > 1.);
    js::max(2.1, js::min(3., near.fold(f64::INFINITY, js::min) - 1.95))
}
/// The approach of one road to its own bridge, between upright walls because
/// other roads run close beside it. The walls are an estimate.
/// 굴이 밑을 지나는 자리에서는 벽이 그 지붕 위에 선다. 가마산로의 굴이 30 m 깊이의 이 벽에 막혔다.
fn walled_ramp(b: &Batch, a: f64, z: f64, axis: Axis) {
    const DEEP: f64 = 30.;
    let wide = |d: f64, side: f64| ramp_half(&b.course, d, axis(d), side);
    let middle = |d: f64| axis(d) + (wide(d, 1.) - wide(d, -1.)) / 2.;
    let stretch = |d: f64| (wide(d, 1.) + wide(d, -1.)) / 6.;
    let foot = bank_foot(b, axis, None, DEEP);
    let line = [P(-3., -DEEP), P(-3., -0.45), P(3., -0.45), P(3., -DEEP)];
    let bores = WallFoot::new(b, a, z);
    let edge = |d: f64, side: f64| axis(d) + side * wide(d, side);
    for (u, v) in bores.parts(a, z, &|d| [-1., 1.].map(|side| [d, edge(d, side)])) {
        let mid = (u + v) / 2.;
        let over = [-1., 1.].map(|side| bores.over(mid, edge(mid, side)));
        let foot = |d: f64, x: f64, y: f64| if y == -DEEP && over[usize::from(x > 0.)] { bores.level(d, edge(d, js::sign(x))) } else { foot(d, x, y) };
        let form = Sweep { shift: Some(&middle), stretch: Some(&stretch), height: Some(&foot), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, u, v, &line, *PALE_CEMENT, 2., if over.contains(&true) { 0.7 } else { 2.5 }, form);
    }
    // 고가가 비탈에 닿는 끝을 막는다. 장면마다 그 자리가 달라 토막마다 두고, 이어진 곳에서는 비탈 속에 묻힌다.
    let head = a + 0.15;
    let low = js::min(-1., rail_foot(&b.course, head, axis(head), -DEEP, 0., 0.));
    let half = (wide(head, 1.) + wide(head, -1.) - 0.04) / 2.;
    for (p, q) in bores.parts(-half, half, &|x| [[head, middle(head) + x]]) {
        let over = bores.over(head, middle(head) + (p + q) / 2.);
        // 지붕은 길을 따라 기울므로 그 위에서는 잘게 나눈다.
        let n = if over { js::ceil((q - p) / 0.7) } else { 1. };
        for i in js::range(0., n) {
            let x = middle(head) + (p + (q - p) * (i + 0.5) / n);
            let low = if over { bores.level(head, x) } else { low };
            if low < -0.5 {
                b.box_(Mat::CEMENT, head, x, (low - 0.5) / 2., (q - p) / n, -0.5 - low, 0.2, *PALE_CEMENT);
            }
        }
    }
    // A coping along the top and a joint between the pours.
    for side in [-1., 1.] {
        let cap = [P(side * -0.02, -0.85), P(side * 0.1, -0.85), P(side * 0.1, -0.4), P(side * -0.02, -0.4)];
        let edge = |d: f64| edge(d, side);
        // 굴의 지붕은 레일에서 1 m 넘게 밑이라 갓돌에 닿지 않는다.
        b.sweep_with(Mat::CEMENT, a, z, &cap, *PALE_CEMENT, 2., 2.5, Sweep { shift: Some(&edge), ..Sweep::default() });
        interval(
            a,
            z,
            10.,
            &mut |d, _| {
                let x = edge(d);
                let low = if bores.over(d, x) { bores.level(d, x) } else { js::min(-1., rail_foot(&b.course, d, x, -DEEP, 0., 0.)) };
                if low < -0.86 {
                    b.box_(Mat::BASE, d, x, (low - 0.85) / 2., 0.03, -0.85 - low, 0.05, 0x77736a);
                }
            },
            0.,
        );
    }
}
/// 역과 함께 그린 덮개 계단이 바닥판의 가장자리보다 안쪽에 있는 구간(월계 3번)에서, 계단 앞까지만 나오는 가장자리를 따로 깔고 나머지
/// 바닥판의 반폭을 준다. 그런 계단이 없으면 아무것도 하지 않는다. `wide`는 원래의 반폭이다.
fn slab_at_stairs(b: &Batch, a: f64, z: f64, side: f64, wide: f64) -> Option<f64> {
    /// 자갈 어깨가 시작되는 1.72 m보다 조금 안쪽.
    const CORE: f64 = 1.66;
    let c = &*b.course;
    let core = |d: f64| if side < 0. { -CORE } else { right_edge(c, d) + CORE };
    let room = |d: f64| super::rail_ground::before_stairs(c, d, side, core(d));
    if crate::material::WEB_LOOK || wide <= CORE || js::through(a, z, 0.5).all(|d| room(d) >= wide - CORE) {
        return None;
    }
    let fringe = sided(side, &[P(0., -0.35), P(wide - CORE, -0.35), P(wide - CORE, -1.33)]);
    let narrow = |d: f64| js::max(0.005, js::min(1., room(d) / (wide - CORE)));
    b.sweep_with(Mat::CEMENT, a, z, &fringe, 0xacaaa2, 2., 0.5, Sweep { shift: Some(&core), stretch: Some(&narrow), ..Sweep::default() });
    Some(CORE)
}
/// The floor between the slabs of two roads that part. In a cutting the terrain is open from
/// one retaining wall to the other, so nothing else closes it. On a bank the grass would show
/// in a ditch between the roads; there it ends at the platforms and where the levels differ.
/// `built` is a bridge or a viaduct, which has a floor of its own.
fn gap_floor(b: &Batch, a: f64, z: f64, left: Axis, right: Axis, open_bank: bool, built: bool) {
    // The slabs reach this far in from their roads, and the floor a little under them.
    const SLAB: f64 = 2.52;
    // Just over the slabs. Between Omokcheon and Sari the gravel lies level from the sleepers
    // to a narrow strip of grass at the edge (9Ea7jFvnkZQ 18-33, 57 and 66 s).
    const BED: f64 = -0.32;
    const SHOULDER: f64 = 2.2;
    let c = &*b.course;
    let shallow = [a, z].iter().any(|d| c.surface_level(*d) - c.frame(*d).y < 0.8);
    let (mut a, mut z) = (a, z);
    let shared = open_bank && one_bed(c, a, z, left, right);
    // Grass and shrubs grow between a main and its loop: w82nya1_t0c at 0 s. Only the two mains share a bed.
    // It covers the slabs too, from the ballast of the one main to that of the other.
    let bed = shallow && !shared && open_bank;
    let edges = [left, right];
    let far = |d: f64| gap_at(c, d);
    let mains: [Axis; 2] = [&|_| 0., &far];
    let [left, right] = if bed { mains } else { edges };
    let under = if bed { 1.25 } else { SLAB };
    let apart = |d: f64| right(d) - left(d) - 2. * under;
    if shallow && !shared && (built || open_bank && !parting_at(c, (a + z) / 2.)) {
        return;
    }
    if shallow && !shared {
        let st = c.nearest((a + z) / 2.);
        let [from, to] = [-1., 1.].map(|side| platform_end(c, st, side));
        if a < from { z = js::min(z, from) } else { a = js::max(a, to) }
        if z - a < 0.1 || js::max(js::abs(c.beside(a)), js::abs(c.beside(z))) > 0.3 {
            return;
        }
    }
    if js::max(apart(a), apart(z)) < 0.02 {
        return;
    }
    // 둑에서는 loop_fill의 자갈(-0.42) 밑에 깐다.
    let top = match (bed, shallow && shared) {
        (true, _) => BED,
        (_, true) => -0.43,
        _ => -0.39,
    };
    if bed {
        // Outside the roads it goes on nearly to the strip or trough at the edge.
        for (side, edge) in [(-1., edges[0]), (1., edges[1])] {
            let [p, q] = if side < 0. { [-SHOULDER, -under] } else { [under, SHOULDER] };
            let level = |d: f64, _: f64, y: f64| if side > 0. { y + c.beside(d) } else { y };
            let form = Sweep { shift: Some(edge), height: Some(&level), ..Sweep::default() };
            b.sweep_with(ballast(&b.kit), a, z, &[P(p, BED), P(q, BED)], 0xb9b2a4, 1.48, 2., form);
        }
    }
    let centre = |d: f64| (left(d) + right(d)) / 2.;
    let half = |d: f64| js::max(0.02, apart(d)) / 2. + 0.15;
    // 무늬는 늘이기 전의 너비로 깔리므로 가운데의 실제 너비를 쓴다.
    let own = half((a + z) / 2.);
    // `x` is that of the profile, before it is moved and stretched.
    let rise = |d: f64, x: f64, y: f64| y + c.beside(d) * (0.5 + 0.5 * x / own);
    let form = Sweep { shift: Some(&centre), stretch: Some(&|d| half(d) / own), height: Some(&rise), ..Sweep::default() };
    b.sweep_with(ballast(&b.kit), a, z, &[P(-own, top), P(own, top)], 0xb9b2a4, 1.48, 2., form);
}
/// The ground that carries the tracks of Line 1 between the two cuttings of
/// Line 4 north of Geumjeong. The terrain is open from one cutting to the other.
fn between_cuts(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let deep = |d: f64| c.surface_level(d) - c.frame(d).y;
    if [a, z].iter().any(|d| deep(*d) < 0.8 || between_level(c, *d).is_none()) {
        return;
    }
    let level = |d: f64| between_level(c, d).unwrap_or(0.) - 0.95 - 1.2 * (1. - smoothstep(0.8, 2., deep(d)));
    let mid = (a + z) / 2.;
    // `from`에서 `to`까지의 띠. 높이는 두 끝의 것을 고르게 잇는다.
    let strip = |from: &dyn Fn(f64) -> [f64; 2], to: &dyn Fn(f64) -> [f64; 2]| {
        let centre = |d: f64| (from(d)[0] + to(d)[0]) / 2.;
        // 무늬는 늘이기 전의 너비로 깔리므로 가운데의 실제 너비를 쓴다.
        let width = |d: f64| js::max(0.02, to(d)[0] - from(d)[0]);
        let own = width(mid);
        let height = |d: f64, x: f64, _: f64| crate::lines::mix(from(d)[1], to(d)[1], x / own + 0.5);
        let form = Sweep { shift: Some(&centre), stretch: Some(&|d| width(d) / own), height: Some(&height), ..Sweep::default() };
        b.sweep_with(ballast(&b.kit), a, z, &[P(-own / 2., 0.), P(own / 2., 0.)], 0xc8c2a4, 1.48, 1.48, form);
    };
    // 1호선에서 4호선으로 내려가는 건넘선은 1호선의 높이로 고른 판보다 낮다. 판을 그 자갈 밑으로 내린다.
    let edge = |d: f64, side: f64| if side < 0. { 2.95 } else { gap_at(c, d) - 2.95 };
    let place = |d: f64, side: f64, out: f64| {
        let within = |x: f64| js::max(edge(d, -1.), js::min(edge(d, 1.), x));
        let link = falls(c, d).into_iter().find(|f| f[2] == side);
        link.map_or([edge(d, side), level(d)], |[x, up, _]| [within(x - side * out), js::min(level(d), up - 0.75)])
    };
    let foot = |d: f64, side: f64| place(d, side, 2.3);
    let brow = |d: f64, side: f64| [place(d, side, 4.3)[0], level(d)];
    for side in [-1., 1.] {
        if [a, mid, z].iter().all(|d| falls(c, *d).iter().all(|f| f[2] != side)) {
            continue;
        }
        let out = |d: f64| [edge(d, side), foot(d, side)[1]];
        if side < 0. {
            strip(&out, &|d| foot(d, side));
            strip(&|d| foot(d, side), &|d| brow(d, side));
        } else {
            strip(&|d| brow(d, side), &|d| foot(d, side));
            strip(&|d| foot(d, side), &out);
        }
    }
    strip(&|d| brow(d, -1.), &|d| brow(d, 1.));
}
pub fn viaduct(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code == "Ke" && arex_west(b, a, z) {
        return;
    }
    if on_han(c, (a + z) / 2.) {
        return;
    }
    if metro_deck(c, (a + z) / 2.) {
        return metro_viaduct(b, a, z);
    }
    if c.line.train.code == "Kp" {
        return maglev_viaduct(b, a, z);
    }
    if c.line.train.code == "Kj" {
        let mid = (a + z) / 2.;
        let joined = !WEB_LOOK && !on_depot_yard(c, mid) && [a, mid, z].iter().all(|d| js::abs(gap_at(c, *d)) < 6.5);
        if joined {
            super::uline_deck::girder(b, a, z);
        }
        for side in [-1., 1.] {
            let x = |d: f64| if side < 0. { 0. } else { gap_at(c, d) };
            let edge = side * 1.702;
            if !joined {
                b.sweep_with(
                    Mat::CEMENT,
                    a,
                    z,
                    &[P(-1.88, -1.58), P(-1.88, -0.41), P(1.88, -0.41), P(1.88, -1.58)],
                    0x9c978b,
                    1.6,
                    2.,
                    Sweep { shift: Some(&x), ..Sweep::default() },
                );
            }
            if on_depot_yard(c, (a + z) / 2.) {
                continue;
            }
            // Cab view between Eoryong and Gonje, about 1.3 m above the running
            // beams: a stout parapet with a wide coping, and three rails on
            // cranked posts bolted to its outer face.
            let wall = |u: f64, y: f64| P(edge + side * u, y);
            b.sweep_with(
                Mat::CEMENT,
                a,
                z,
                &[
                    wall(0.06, -0.42),
                    wall(0.06, 0.5),
                    wall(0., 0.5),
                    wall(0., 0.62),
                    wall(0.38, 0.62),
                    wall(0.38, 0.5),
                    wall(0.33, 0.5),
                    wall(0.33, -1.02),
                    wall(0.1, -1.02),
                ],
                0xb3b4b2,
                1.8,
                2.,
                Sweep { shift: Some(&x), ..Sweep::default() },
            );
            // White cable trough along the foot of the parapet.
            let trough = [wall(-0.27, -0.41), wall(-0.27, -0.2), wall(0.05, -0.2)];
            b.sweep_with(Mat::CEMENT, a, z, &trough, 0xdcdcd8, 1.8, 2., Sweep { shift: Some(&x), ..Sweep::default() });
            for y in [0.95, 1.15, 1.36] {
                let rail = if y > 1.3 { 0.03 } else { 0.022 };
                b.sweep_with(
                    Mat::STEEL,
                    a,
                    z,
                    &[wall(0.5 - rail, y - rail), wall(0.5 - rail, y + rail), wall(0.5 + rail, y + rail), wall(0.5 + rail, y - rail)],
                    0xb4babb,
                    0.85,
                    1.6,
                    Sweep { shift: Some(&x), ..Sweep::default() },
                );
            }
            interval(
                a,
                z,
                2.,
                &mut |d, _| {
                    let p = |u: f64, y: f64| b.coord(d, x(d) + edge + side * u, y);
                    b.rod(Mat::STEEL, p(0.38, 0.4), p(0.5, 0.86), 0.02, 0xa4abad, 0.05);
                    b.box_(Mat::STEEL, d, x(d) + edge + side * 0.5, 1.11, 0.04, 0.5, 0.05, 0xa4abad);
                },
                0.,
            );
        }
        let depot = rail_decks(c).first().copied();
        if let Some(depot) = depot {
            if z <= depot.a || a >= depot.z {
                return rail_bank(b, a, z, &|_| 0.66, &|d| gap_at(c, d) - 0.66);
            }
            let d = if c.dir == 1. { depot.z } else { depot.a };
            if a == d || z == d {
                rail_abutment(b, d, gap_at(c, d) / 2., gap_at(c, d) + 4.18, false);
            }
        }
        let centre = |d: f64| gap_at(c, d) / 2.;
        interval(
            a - 9.,
            z + 9.,
            23.,
            &mut |s, _| {
                if depot.is_some_and(|p| s < p.a || s >= p.z) {
                    return;
                }
                let Some(PierSite { d, posts }) = rail_pier_site(c, s, &centre, &[0.]) else { return };
                if d < a || d >= z {
                    return;
                }
                let x = centre(d);
                let left = js::min(-1.35, x + posts[0] - 1.28);
                let right = js::max(2. * x + 1.35, x + posts[posts.len() - 1] + 1.28);
                if joined && posts.len() == 1 && right - left < 9. {
                    return super::uline_deck::pier(b, d, [left, right], x + posts[0]);
                }
                let top = rail_crosshead(b, d, (left + right) / 2., -1.24, right - left, 0.82, 1.88, 0x878378) + 0.06;
                for at in posts.iter() {
                    let foot = js::min(top - 0.6, rail_foot(c, d, x + at, -16., 1.8, 1.69));
                    b.box_(Mat::COLUMN, d, x + at, (foot + top) / 2., 1.8, top - foot, 1.69, 0x969086);
                }
            },
            grid_start(c, 23.),
        );
        return;
    }
    if c.line.code == "T" && on_truss(c, (a + z) / 2.) {
        let width = gap_at(c, (a + z) / 2.);
        for [x, s] in [[-2.42, -1.], [width + 2.42, 1.]] {
            b.sweep(Mat::STEEL, a, z, &[P(x - 0.52, -0.24), P(x - 0.52, -0.14), P(x + 0.52, -0.14), P(x + 0.52, -0.24)], 0x8c8984, 1., 3.2);
            b.sweep(Mat::IRON, a, z, &[P(x - 0.43, -0.84), P(x - 0.43, -0.44), P(x + 0.43, -0.44), P(x + 0.43, -0.84)], 0x828c90, 1., 3.2);
            for y in [0.32, 0.7, 0.99] {
                b.sweep(
                    Mat::STEEL,
                    a,
                    z,
                    &[P(x + s * 0.12, y - 0.014), P(x + s * 0.12, y + 0.014), P(x + s * 0.164, y + 0.014), P(x + s * 0.164, y - 0.014)],
                    0x83888a,
                    0.72,
                    3.2,
                );
            }
            interval(a, z, 2.5, &mut |d, _| b.box_(Mat::STEEL, d, x + s * 0.131, 0.431, 0.051, 1.167, 0.06, 0x979fa2), 0.);
            interval(a, z, 0.89, &mut |d, _| b.box_(Mat::RUBBER, d, x, -0.13, 1.04, 0.018, 0.015, 0x474342), 0.);
        }
        b.sweep(Mat::GRIME, a, z, &[P(1.47, -0.22), P(1.47, -0.12), P(width - 1.47, -0.12), P(width - 1.47, -0.22)], 0x938777, 1.18, 3.2);
        interval(a, z, 2.575, &mut |d, _| b.box_(Mat::IRON, d, width * 0.5, -0.613, width + 5.84, 0.569, 0.244, 0x778489), 0.);
        return;
    }
    // From an open portal the rails climb through a concrete cutting before
    // reaching viaduct level. Follow the modelled ground instead of the camera.
    let mid = (a + z) / 2.;
    let river_span = c.track.water.as_ref().is_some_and(|w| !w.is_empty()) && spans(c).iter().any(|s| mid >= s.a && mid < s.b);
    let yard = c.nearest(mid);
    let ansan = c.line.code == "Kd" && matches!(yard.stop.code.as_bytes(), [b'K', b'2', b'5', b'1'..=b'8']);
    let suburban = !ansan && matches!(c.line.code.as_bytes(), [b'K', b'1' | b'c'..=b'f' | b'h' | b'i', ..]);
    let jungang = suburban && !river_span && jungang_viaduct(b, a, z);
    let deck = !river_span && !jungang && rail_decks(c).iter().any(|span| mid >= span.a && mid < span.z);
    let ilsan = open_bank_at(c, mid);
    let open_bank = (suburban || ilsan) && !river_span && !jungang && !deck;
    // The flyover north of Yongsan builds its own walls, past the point where
    // Hyochang Park is the nearer station.
    let flyover = |s: &Platform| s.stop.name == "용산" && (-965. ..-185.).contains(&((mid - s.d) * c.dir));
    if c.line.code == "Kc" && if c.line.shared { c.stations.iter().any(flyover) } else { flyover(yard) } {
        return;
    }
    if han_layout(c, mid).is_some() || oryu_section(c, mid) {
        return;
    }
    // Beyond Geumjeong each road of Line 4 climbs over Line 1 on its own, and
    // before it each goes down between walls to a bore of its own.
    let own_decks = crate::seoul::map::own_decks(c, mid);
    // South of Gangmae only the down road climbs. The other stays on the ground.
    let climbs = crate::seoul::map::climbs(c, mid);
    let grounded: Lift = (BESIDE, |c, _, d| c.beside(d));
    // South of Byeongjeom the up road of the Seodongtan branch passes under the Gyeongbu Line.
    let dives = crate::seoul::map::dives(c, mid);
    let packs = if dives { level_packs(b, a, z) } else { vec![] };
    let beside = open_roads(c, mid).is_some();
    // Keep the sloped shoulders, parapets and catenary portals outside the
    // additional Hanyang loops while the running slabs stay on their own axes.
    // Where the mains or the loops of another line begin or end the edges step aside. Both ends of the
    // stretch lie just inside of it.
    let inside = |d: f64| if beside || c.line.shared { js::max(a + 1e-6, js::min(z - 1e-6, d)) } else { d };
    let left = |d: f64| outer_axis(c, inside(d), -1.);
    let right = |d: f64| outer_axis(c, inside(d), 1.);
    if open_bank && yard.stop.name == "용산" && js::abs(mid - yard.d) < 490. {
        // The yard of Line 1 beside it has a bed of its own.
        let width = if apart(c, "Kc", "K1", "용산") { 6. } else { 34. + js::max(0., 27. - js::abs(mid - yard.d) / 10.) };
        b.sweep(
            ballast(&b.kit),
            a,
            z,
            &[
                P3(-width, -0.72, 0.33),
                P3(-width * 0.7, -0.61, 0.54),
                P3(-4., -0.59, 0.88),
                P3(4., -0.56, 0.89),
                P3(width * 0.7, -0.61, 0.51),
                P3(width, -0.7, 0.37),
            ],
            0xc6c0b9,
            1.48,
            3.2,
        );
        let rng = random(js::round(mid * 52.));
        for sign in [-1., 1.] {
            let edge = if sign < 0. { left_edge } else { right_edge };
            let shift = |d: f64| edge(c, d) + sign * 3.24;
            b.sweep_with(
                Mat::CEMENT,
                a,
                z,
                &[
                    P(-0.23, -0.44),
                    P(-0.23, -0.234),
                    P(-0.18, -0.234),
                    P(-0.18, -0.41),
                    P(0.18, -0.41),
                    P(0.18, -0.234),
                    P(0.23, -0.234),
                    P(0.23, -0.44),
                ],
                0x898575,
                0.8,
                2.,
                Sweep { shift: Some(&shift), ..Sweep::default() },
            );
            interval(
                a,
                z,
                1.3,
                &mut |d, _| {
                    if rng.next() > 0.64 {
                        return;
                    }
                    grass_clump(b, d, shift(d) + sign * (0.36 + rng.next() * 0.57), -0.57, 0.18 + rng.next() * 0.35, &rng);
                },
                0.,
            );
        }
    }
    let banks = js::max(1., js::ceil((z - a) / 4.));
    // From, to, bed and side, and whether it is ribbed or, outside of Ilsan, carries sheets.
    let mut walls: Vec<(f64, f64, (usize, f64), bool)> = vec![];
    let mut wall = |u: f64, v: f64, at: (usize, f64), ribbed: bool| match walls.iter_mut().rfind(|w| w.2 == at) {
        Some(last) if last.3 == ribbed && js::abs(last.1 - u) < 0.01 => last.1 = v,
        _ => walls.push((u, v, at, ribbed)),
    };
    // Pale walls on the Gyeonggang Line (y1SC3C0GhiI 1821 s).
    let cast = if c.line.code == "Kh" { Color::of(0xced6db) } else { *PALE_CEMENT };
    for n in js::range(0., banks) {
        let start = a + n * (z - a) / banks;
        let end = a + (n + 1.) * (z - a) / banks;
        let d = (start + end) * 0.5;
        let span = end - start + 0.09;
        let p = c.frame(d);
        let upper = c.surface_level(d) - p.y;
        let river = c.track.water.iter().flatten().any(|&[q, r]| d > q - 10. && d < r + 10.);
        for (s, x) in beds(c, d).into_iter().flat_map(|[l, r]| [(-1., l - 2.83), (1., r + 2.83)]) {
            if !join_openings(c, d, d + 0.01, s).is_empty() {
                continue;
            }
            // The main line comes down to Yeongdeungpo in the open. The app draws the walls below.
            if crate::material::WEB_LOOK && !(c.line.code.starts_with("K1") && yard.stop.code == "139") && ground_walls::holds(c, d, s, x) {
                if ilsan {
                    wall(start, end, (0, s), upper < RIB_TOP && ribbed_at(c, d));
                } else {
                    // Line 2 cuttings south of Dangsan and Sindorim are plain, pale concrete.
                    let bare = plain_trough(c, d);
                    let plain = c.line.code == "K2" || bare;
                    let (coping, tone) = if plain { (Mat::CEMENT, 0xb4aea2) } else { (Mat::COLUMN, 0xc3beb2) };
                    b.box_(Mat::CEMENT, d, x, (upper - 0.8) * 0.5, 0.38, upper + 1.6, span, if plain { PALE_CUT } else { cast });
                    b.box_(coping, d, x, upper + 0.45, 0.46, 0.78, span, tone);
                    if !bare {
                        b.box_(Mat::STEEL, d, x, upper + 0.89, 0.44, 0.09, span, 0x52565a);
                    }
                    // Smooth pale concrete at Sillim, with a joint between the pours.
                    b.box_(Mat::COLUMN, d, x - s * 0.192, (upper - 0.8) * 0.5, 0.012, upper + 1.6, 0.045, 0x8f897d);
                }
            }
            if !river && !c.line.code.starts_with("K") {
                b.box_(Mat::BASE, d, x + s * 12.54, upper - 0.32, 25., 0.53, span + 1.31, 0x696c67);
                b.box_(Mat::BASE, d, x + s * 2.4, upper - 0.08, 4., 0.12, span + 0.25, 0x777976);
            }
        }
    }
    let apart_beds = crate::seoul::map::own_decks(c, mid);
    if !crate::material::WEB_LOOK {
        for (bed, s) in [(0, -1.), (0, 1.), (1, -1.), (1, 1.)].into_iter().filter(|w| w.0 == 0 || apart_beds) {
            for (u, v) in ground_walls::pieces(c, a, z, bed, s) {
                if slab_line(c) {
                    cut_wall(b, u, v, s, &|d| outer_axis(c, d, s));
                    continue;
                }
                let d = (u + v) / 2.;
                let up = ground_walls::rise(c, d);
                wall(u, v, (bed, s), if ilsan { up < RIB_TOP && ribbed_at(c, d) } else { sillim_cut::sheeted(c, d, up) });
            }
        }
    }
    // The coping follows the slope of the ground instead of stepping with it.
    for (u, v, (bed, s), ribbed) in walls {
        let shift = |d: f64| ground_walls::foot(c, inside(d), bed, apart_beds, s);
        let over = |d: f64, _: f64, h: f64| if h < 0. { h } else { h + js::max(-0.79, ground_walls::rise(c, d)) };
        let strip = |key: Mat, half: f64, low: f64, high: f64, tone: Color| {
            let line = [P(-half, low), P(-half, high), P(half, high), P(half, low)];
            b.sweep_with(key, u, v, &line, tone, 2., 4., Sweep { shift: Some(&shift), height: Some(&over), ..Sweep::default() });
            // A sweep is open at both ends. What closes it lies just inside of its faces.
            for d in if crate::material::WEB_LOOK { vec![] } else { vec![u + 0.01, v - 0.01] } {
                let (low, high) = (over(d, 0., low), over(d, 0., high));
                b.box_(key, d, shift(d), (low + high) / 2., 2. * half - 0.004, high - low - 0.004, 0.02, tone);
            }
        };
        // Up to the coping, which begins a little over the ground.
        let crest = if crate::material::WEB_LOOK { 0. } else { 0.06 };
        if !ilsan {
            // Line 2 cuttings south of Dangsan and Sindorim are plain, pale concrete.
            let bare = plain_trough(c, (u + v) / 2.);
            let plain = c.line.code == "K2" || bare;
            strip(Mat::CEMENT, 0.19, -1.6, crest, if plain { PALE_CUT } else { cast });
            if ribbed {
                let count = js::ceil((v - u) / ground_walls::PIECE - 1e-9);
                for i in js::range(0., count) {
                    let [p, q] = [i, i + 1.].map(|i| u + (v - u) * i / count);
                    let d = (p + q) / 2.;
                    sillim_cut::sheets(b, [p, q], shift(d), s, over(d, 0., 0.));
                }
            } else {
                strip(if plain { Mat::CEMENT } else { Mat::COLUMN }, 0.23, crest, 0.84, color(if plain { 0xb4aea2 } else { 0xc3beb2 }));
                if !bare {
                    strip(Mat::STEEL, 0.22, 0.845, 0.935, color(0x52565a));
                }
            }
            // Smooth pale concrete at Sillim, with a joint between the pours.
            interval(
                u,
                v,
                ground_walls::PIECE,
                &mut |d, _| {
                    let top = over(d, 0., 0.);
                    b.box_(Mat::COLUMN, d, shift(d) - s * 0.192, (top - 1.6) / 2., 0.012, top + 1.6, 0.045, 0x8f897d);
                },
                0.,
            );
            continue;
        }
        strip(Mat::CEMENT, 0.19, -1.6, crest, CUTTING_WALL);
        if ribbed {
            // Low parapet at the mouth of the cutting: a pale rib every 1.6 m on a
            // darker wall, with a pipe rail along the top.
            strip(Mat::CEMENT, 0.15, 0.06, 1.2, CUTTING_RECESS);
            strip(Mat::CEMENT, 0.23, 1.2, 1.32, CUTTING_CAP);
            interval(u, v, 1.6, &mut |d, _| b.box_(Mat::CEMENT, d, shift(d) - s * 0.17, over(d, 0., 0.63), 0.1, 1.14, 0.62, CUTTING_CAP), 0.);
            strip(Mat::STEEL, 0.03, 1.58, 1.64, color(0x8c8f8c));
            interval(u, v, 3.2, &mut |d, _| b.box_(Mat::STEEL, d, shift(d), over(d, 0., 1.45), 0.04, 0.26, 0.04, 0x8c8f8c), 0.);
        } else {
            strip(Mat::CEMENT, 0.23, 0.06, 0.84, CUTTING_CAP);
            strip(Mat::STEEL, 0.22, 0.845, 0.935, color(0x52565a));
        }
    }
    if c.line.code == "K1" && yard.layout.as_deref() == Some("twin") {
        gyeongin_bed(b, a, z, &|d| left_edge(c, d), &|d| right_edge(c, d));
    } else {
        // Beside the ramp of Line 1 the slab ends behind its wall.
        let [l, r] = [-1., 1.].map(|side| {
            let wide = slab_beside(c, a, z, side).map_or(2.72, |x| js::min(2.72, x));
            slab_at_stairs(b, a, z, side, wide).unwrap_or(wide)
        });
        b.sweep(Mat::CEMENT, a, z, &[P(-l, -1.33), P(-l, -0.35), P(0.12 - l, -0.35), P(2.52, -0.35), P(2.52, -1.33)], 0xacaaa2, 2., 3.2);
        let slab = || {
            let line = [P(-2.52, -1.33), P(-2.52, -0.35), P(r, -0.35), P(r, -1.33)];
            b.sweep_with(Mat::CEMENT, a, z, &line, 0xacaaa2, 2., 3.2, Sweep { shift: Some(&|d| right_edge(c, d)), ..Sweep::default() });
        };
        if dives {
            b.raised(grounded, || super::byeongjeom_dive::way(b, a, z, &right));
        } else if climbs {
            b.raised(grounded, slab);
        } else {
            slab();
            if !own_decks {
                // The bridges over the lanes there carry the same bed.
                let bridge = deck && !river_span && c.line.code == "Kd" && parting_at(c, mid);
                gap_floor(b, a, z, &left, &right, open_bank || bridge, (deck || river_span || jungang) && !bridge);
                if open_bank || deck {
                    loop_bed(b, a, z, deck);
                }
            }
        }
    }
    let north_axes = yongsan_north_axes(c, mid);
    if climbs {
        let deck = deck || crate::seoul::map::l1::on_viaduct(c, mid);
        if deck { rail_viaduct(b, a, z, &left, &left, suburban, None) } else { walled_ramp(b, a, z, &left) }
        // The shuttle comes down beside the down road of Line 1, which has a ramp of its own.
        let first = |d: f64| open_roads(c, inside(d)).map_or(0., |r| r[0][0]);
        if c.line.code == "K1G" && [a, mid, z].into_iter().all(|d| first(d) > 0.02) {
            b.raised(FIRST, || {
                let slab = [P(-2.52, -1.33), P(-2.52, -0.35), P(2.52, -0.35), P(2.52, -1.33)];
                b.sweep_with(Mat::CEMENT, a, z, &slab, 0xacaaa2, 2., 3.2, Sweep { shift: Some(&first), ..Sweep::default() });
                if deck { rail_viaduct(b, a, z, &first, &first, suburban, None) } else { walled_ramp(b, a, z, &first) }
                let rail = |d: f64| first(d) + js::min(0., ramp_half(c, d, first(d), 1.) - RAILING);
                viaduct_rail(b, a, z, 1., &rail);
                if first(mid) > RAILING + 2.4 {
                    viaduct_rail(b, a, z, -1., &first);
                }
            });
        }
    } else if dives {
        for pack in &packs {
            pack.level(b, || rail_bank(b, a, z, &|d| pack.edge(c, d, -1.), &|d| pack.edge(c, d, 1.)));
        }
    } else if own_decks {
        between_cuts(b, a, z);
        for x in [&left as Axis, &right] {
            if deck { rail_viaduct(b, a, z, x, x, suburban, None) } else { rail_bank(b, a, z, x, x) }
        }
    } else if deck {
        rail_viaduct(b, a, z, &left, &right, suburban, None);
    } else if !river_span && !jungang && !open_bank && c.line.code.starts_with("K") {
        rail_bank(b, a, z, &left, &right);
    }
    if slab_line(c) {
        centre_walk(b, a, z, 1.);
    }
    let flank = |side: f64, x0: Axis, a: f64, z: f64, open_bank: bool| {
        let edge = side * 2.48;
        if line_beside(c, mid, x0(mid) + side * 2.83) {
            return;
        }
        if c.line.code == "K9" && yard.stop.code == "901" && js::abs(mid - yard.d) < 390. {
            // The throat at Gimpo depot shares an at-grade ballast bed with the sidings.
            let x = side * 2.4;
            let (stone, tone) = shoulder_stone(&b.kit, 0x918471);
            b.sweep_with(
                stone,
                a,
                z,
                &[P(x - 1.1, -0.49), P(x + 1.1, -0.49)],
                tone,
                1.8,
                2.,
                Sweep { shift: Some(x0), ..Sweep::default() },
            );
            return;
        }
        // Jungang's special deck supplies the slab and piers, not its screens.
        // Draw the wall only (no bank planting), in place of the generic curb.
        let gyeongchun = c.line.code.starts_with("Kf");
        if gyeongchun {
            super::props::placing::deck_cases(b, a, z, side, x0);
        }
        if !open_bank
            && (!river_span || gyeongchun)
            && c.line.code.starts_with("K")
            && (dangsan_wall(b, a, z, side, x0) || verge(b, a, z, side, x0, true))
        {
            return;
        }
        if open_bank {
            if c.line.code == "Kc" && gyeongwon_shoulder(b, a, z, side, x0) {
                return;
            }
            if suburban_bank(b, a, z, side, x0) {
                return;
            }
            if scrub(c, (a + z) / 2., side) {
                super::props::placing::scrub_cases(b, a, z, side, x0);
                return;
            }
            bank_scrub(b, a, z, side, x0);
            super::props::placing::toe_drain(b, a, z, side, x0);
            super::props::placing::cut_fence(b, a, z, side, x0);
            // The side with the cables has the modelled trough and its cases.
            if !super::props::placing::shoulder(b, a, z, side, x0) && super::props::placing::ducted(c) {
                let q = side * 2.69;
                // It ends where a lower road beside the bank leaves no shoulder for it.
                // Nor does it run along a side track of the map, as beside the loop of Yamok.
                let dry = |(u, v)| off_sidings(c, u, v, &|d| x0(d) + q);
                for (u, v) in carried(c, a, z, side, x0, 2.69 + 0.22, -0.42).into_iter().flat_map(dry) {
                    if super::props::placing::pale_kerb(b, u, v, side, x0) {
                        continue;
                    }
                    b.sweep_with(
                        Mat::CEMENT,
                        u,
                        v,
                        &[P(q - 0.22, -0.42), P(q - 0.22, -0.19), P(q + 0.22, -0.19), P(q + 0.22, -0.42)],
                        0xb5afa1,
                        1.,
                        2.,
                        Sweep { shift: Some(x0), ..Sweep::default() },
                    );
                    interval(u, v, 1.54, &mut |d, _| b.box_(Mat::BASE, d, x0(d) + q, -0.18, 0.44, 0.025, 0.021, 0x413e36), 0.);
                }
            }
            super::between_lines::draw(b, a, z, side, x0, standing(c, side, a, z));
            return;
        }
        if slab_line(c) {
            for [u, v] in slab_edges(c, a, z, side) {
                slab_parapet(b, u, v, side, x0);
                [u, v].into_iter().filter(|d| *d > a && *d < z).for_each(|d| parapet_end(b, d, side, x0));
            }
            return;
        }
        if !river_span && !deck && grass_edge_at(c, mid) {
            // A cable trough with loose lids runs along the foot of the ballast.
            let q = side * 2.86;
            let trough = [P(q - 0.24, -0.62), P(q - 0.24, -0.4), P(q + 0.24, -0.4), P(q + 0.24, -0.62)];
            b.sweep_with(Mat::CEMENT, a, z, &trough, 0xb5b3ab, 1., 2., Sweep { shift: Some(x0), ..Sweep::default() });
            interval(a, z, 1., &mut |d, _| b.box_(Mat::BASE, d, x0(d) + q, -0.394, 0.46, 0.02, 0.022, 0x5a5850), 0.);
            return;
        }
        if c.line.code == "Kk" {
            // EverLine parapets are plain concrete without a rail, almost as high
            // as the front window (RPyeaOIIqRE and Jt-wJk5vgaQ, whole line). The tint
            // takes the brown out of the shared concrete picture.
            let q = side * 2.36;
            let along = || Sweep { shift: Some(x0), ..Sweep::default() };
            let wall = [P3(q, -0.4, 0.6), P(q, 1.14), P(q + side * 0.27, 1.14), P(q + side * 0.27, -0.4)];
            b.sweep_with(Mat::CEMENT, a, z, &wall, 0xb6c2cc, 2., 2.5, along());
            b.sweep_with(Mat::CEMENT, a, z, &[P(q - side * 0.02, 1.142), P(q + side * 0.29, 1.142)], 0xc4d0da, 2., 2.5, along());
            interval(a, z, 10., &mut |d, _| b.box_(Mat::BASE, d, x0(d) + q - side * 0.003, 0.37, 0.008, 1.52, 0.03, 0x8b8577), 0.);
            service_walk(b, a, z, side, 2.63, x0);
            return;
        }
        if c.line.code == "Kh" || c.line.code == "Kd" && !ansan {
            return viaduct_rail(b, a, z, side, x0);
        }
        let bare = if c.line.code.starts_with("K") && (!river_span || gyeongchun) { bare_edges(c, a, z, side) } else { vec![[a, z]] };
        // 다른 노선의 선로가 상판의 가장자리를 넘어 갈라지는 곳(능곡의 남쪽)에는 난간이 없다.
        let open = |[u, v]: [f64; 2]| if c.line.shared { beside_neighbours(c, u, v, |d| x0(d) + side * 2.6) } else { vec![(u, v)] };
        let bare = bare.into_iter().flat_map(open).map(|(u, v)| [u, v]);
        let bare: Vec<[f64; 2]> = bare.flat_map(|edge| super::props::placing::platform::ends_decks::opened(c, side, edge)).collect();
        // 옹벽의 갓돌이 난간보다 낮은 곳에는 그 앞에 쇠 난간만 세운다. 기둥은 상판에서 올라온다. 치수는 추정이다.
        for (u, v) in bare.iter().filter(|_| deck).flat_map(|[u, v]| ground_walls::low_walls(c, *u, *v, side, x0)) {
            for y in [0.68, 1.02, 1.23] {
                let tube = [P(edge, y - 0.03), P(edge, y + 0.03), P(edge + 0.04, y + 0.03)];
                b.sweep_with(Mat::STEEL, u, v, &tube, 0xbec6c6, 1., 2., Sweep { shift: Some(x0), ..Sweep::default() });
            }
            super::props::placing::thinned(b, [u, v], &|d| x0(d) + edge, super::props::placing::POSTS, |b| {
                interval(u, v, 2.4, &mut |d, _| b.box_(Mat::STEEL, d, x0(d) + edge, 0.435, 0.05, 1.67, 0.05, 0x6b7073), 0.);
            });
        }
        // 땅이 높아 옹벽이 상판 위로 이어지는 곳에는 난간을 겹쳐 세우지 않는다.
        let alone = |[u, v]: [f64; 2]| if deck { ground_walls::clear_of(c, u, v, side, x0) } else { vec![(u, v)] };
        let bare = bare.into_iter().flat_map(alone).map(|(u, v)| [u, v]);
        for [u, v] in bare.flat_map(|edge| super::props::placing::barred_parts(c, edge)) {
            if super::props::placing::brown_railing(b, u, v, side, x0) {
                continue;
            }
            let along = || Sweep { shift: Some(x0), ..Sweep::default() };
            if gyeongchun {
                // Low kerb and steel tubes on every bare deck of the Gyeongchun
                // Line (xd6NO3G6Lh8 906, 1365, 1428, 2145 s).
                let kerb = [P3(edge, -0.4, 0.7), P(edge, 0.1), P(edge + side * 0.3, 0.1), P(edge + side * 0.3, -0.4)];
                b.sweep_with(Mat::CEMENT, u, v, &kerb, 0xc9c7bd, 2., 2.5, along());
                if super::props::placing::barred_railing(b, u, v, side, x0) {
                    continue;
                }
                let line = edge + side * 0.16;
                for y in [0.43, 0.8, 1.17] {
                    let tube = [P(line - 0.022, y - 0.02), P(line, y + 0.024), P(line + 0.022, y - 0.02)];
                    b.sweep_with(Mat::STEEL, u, v, &tube, 0xb4bcbd, 1., 3., along());
                }
                super::props::placing::thinned(b, [u, v], &|d| x0(d) + line, super::props::placing::POSTS, |b| {
                    interval(u, v, 2., &mut |d, _| b.box_(Mat::STEEL, d, x0(d) + line, 0.63, 0.06, 1.08, 0.06, 0x9ba4a5), 0.);
                });
                continue;
            }
            let wall = [P3(edge, -0.4, 0.7), P(edge, 0.83), P(edge + side * 0.23, 0.83), P(edge + side * 0.23, -0.4)];
            b.sweep_with(Mat::CEMENT, u, v, &wall, 0xdadbd7, 2., 2.5, along());
            for y in [1.02, 1.23] {
                b.sweep_with(Mat::STEEL, u, v, &[P(edge, y - 0.03), P(edge, y + 0.03), P(edge + 0.04, y + 0.03)], 0xbec6c6, 1., 2., along());
            }
            super::props::placing::thinned(b, [u, v], &|d| x0(d) + edge, super::props::placing::POSTS, |b| {
                interval(u, v, 2.4, &mut |d, _| b.box_(Mat::STEEL, d, x0(d) + edge, 1.02, 0.05, 0.5, 0.05, 0x6b7073), 0.);
            });
        }
    };
    if climbs {
        for side in [-1., 1.] {
            verge(b, a, z, side, &left, true);
            // The outer face of the railing stands on that of the wall, and not on a road at the same height.
            let along = |d: f64| left(d) + side * js::min(0., ramp_half(c, d, left(d), side) - RAILING);
            for (u, v) in beside_neighbours(c, a, z, |d| along(d) + side * RAILING) {
                viaduct_rail(b, u, v, side, &along);
            }
        }
        b.raised(grounded, || flank(1., &right, a, z, true));
    } else if dives {
        for pack in &packs {
            pack.level(b, || {
                flank(-1., &|d| pack.edge(c, d, -1.), a, z, open_bank);
                flank(1., &|d| pack.edge(c, d, 1.), a, z, open_bank);
            });
        }
    } else if own_decks {
        flank(1., &left, a, z, open_bank);
        flank(-1., &right, a, z, open_bank);
    }
    for side in [-1., 1.].into_iter().filter(|_| !climbs && !dives) {
        // Beyond the ramp of Line 1 towards Cheongnyangni the slope begins outside its wall.
        let ramp = sunk(c, mid).filter(|s| s.side == side);
        let outside = |d: f64| ramp.as_ref().map_or(0., |s| s.far(c, inside(d))) + side * 1.2;
        // Mains on the same bed as the own pair and the express pair: the edge lies beyond them.
        let own = |d: f64| if side < 0. { left(d) } else { right(d) };
        let brink = |d: f64| level_brink(c, inside(d), side).unwrap_or(own(d));
        let main = level_brink(c, mid, side).is_some_and(|x| (0.02..14.).contains(&((x - own(mid)) * side)));
        let x0: Axis = if ramp.is_some() { &outside } else if main { &brink } else { &own };
        if north_axes.as_ref().is_some_and(|n| n.iter().any(|x| side * (x - x0(mid)) > 1.)) {
            continue;
        }
        // Leave the edge open where a siding runs in.
        let mut from = a;
        let mut openings = join_openings(c, a, z, side);
        openings.extend(depot_openings(c, a, z, side));
        openings.extend(spur_openings(c, a, z, side, x0));
        openings.extend(yard_wall_openings(c, a, z, side, x0));
        js::sort_by(&mut openings, |p, q| p[0] - q[0]);
        for [p, q] in openings {
            if p - from > 0.05 {
                flank(side, x0, from, p, open_bank);
            }
            from = js::max(from, q);
        }
        if from == a {
            flank(side, x0, a, z, open_bank);
        } else if z - from > 0.05 {
            flank(side, x0, from, z, open_bank);
        }
    }
    if c.line.code.starts_with("K") {
        supports_on(c, a, z, |d, _| {
            if hood_support(b, d) || onyang_support(b, d) {
                return;
            }
            if north_yard_portal(b, d) {
                return;
            }
            if let Some(crossing) = gaebong_at(c, d) {
                let roads: Vec<f64> = (0..4).map(|i| crossing.road(c, i, d)).collect();
                return support(b, d, &roads, crossing.left(d) - 2.41, crossing.right(c, d) + 2.41);
            }
            if c.line.code == "K9" && yard.stop.code == "901" && (d - yard.d) * c.dir < -70. {
                return;
            }
            let mut rails = if shared_route(c, d, 0.) { vec![0.] } else { vec![0., gap_at(c, d)] };
            if four_roads(c, d) {
                rails.extend([siding_at(c, d), far_siding_at(c, d)]);
            }
            rails.extend(mapped_axes(c, d));
            if let Some(r) = open_roads(c, d) {
                // Mains on the level between the player's two roads hang from the same portals.
                // So do the loops of Gunpo, outside of the pair.
                let list = if on_loops(c, d) { &r[..] } else if level_mains(c, d) { &r[2..] } else { &r[..2] };
                for x in list.iter().map(|r| r[0]) {
                    if rails.iter().all(|y| js::abs(x - y) > 0.02) {
                        rails.push(x);
                    }
                }
            }
            let around = |rails: &[f64], margin: f64| {
                support(b, d, rails, js::min_of(rails.iter().copied()) - margin, js::max_of(rails.iter().copied()) + margin)
            };
            if c.line.code == "Kc" {
                let extra = gyeongwon_extra(c, d);
                if !extra.is_empty() {
                    rails.extend(extra);
                    return around(&rails, 2.61);
                }
            }
            if c.line.code == "K9" && yard.stop.code == "901" {
                let t = (d - yard.d) * c.dir;
                let lead = gimpo_lead(c.dir);
                if t < lead.end && lead.spread(t) > 0.35 {
                    rails.push((if c.dir > 0. { 0. } else { gap_at(c, d) }) - c.dir * lead.spread(t));
                    return around(&rails, 2.41);
                }
            }
            if dives {
                for pack in &packs {
                    let axes: Vec<f64> = pack.roads.iter().map(|road| road.map_or(0., |i| axis(c, i, d))).collect();
                    around(&axes, 2.41);
                }
                let [_, from, to, _] = crate::seoul::map::dive_ends(c).unwrap_or([0.; 4]);
                if d < js::min(from, to) - 1. || d > js::max(from, to) + 1. {
                    let x = gap_at(c, d);
                    b.raised(grounded, || support(b, d, &[x], x - 2.41, x + 2.41));
                }
                return;
            }
            if own_decks {
                for x in rails {
                    let stand = || support(b, d, &[x], x - 2.41, x + 2.41);
                    let open = open_roads(c, d).map_or([f64::NAN; 2], |r| [r[0][0], r[1][0]]);
                    let on = |i: usize| js::abs(x - open[i]) < 0.02 && js::abs(x - gap_at(c, d)) > 0.02;
                    match () {
                        _ if !climbs || x == 0. => stand(),
                        _ if on(0) => b.raised(FIRST, stand),
                        _ if on(1) => b.raised(SECOND, stand),
                        _ => b.raised(grounded, stand),
                    }
                }
                return;
            }
            if c.line.shared && rails.len() == 2 && js::abs(c.beside(d)) > 0.7 {
                // The roads of the pair climb apart: the wires of each hang at their own height,
                // and the masts between them stand in one place.
                let gap = gap_at(c, d);
                let ends = |x: f64| [-1., 1.].map(|s| if (gap - 2. * x) * s > 0. { gap / 2. } else { x + s * 2.41 });
                let [lo, hi] = ends(0.);
                support(b, d, &[0.], lo, hi);
                let [lo, hi] = ends(gap);
                // The footing of the upper mast reaches down to that of the lower one.
                let up = c.beside(d);
                let (low, high) = (js::min(0., up) - 0.39, js::max(0., up) - 0.39);
                b.box_(Mat::CEMENT, d, gap / 2., (low + high) / 2., 0.72, high - low, 0.8, 0xb7b4a6);
                return b.raised(grounded, || support(b, d, &[gap], lo, hi));
            }
            let (mut lo, mut hi) = (left(d) - 2.41, right(d) + 2.41);
            if c.line.shared {
                // The roads of the pair may change sides, as on the Gyeongchun Line past Cheongnyangni.
                let gap = gap_at(c, d);
                (lo, hi) = (js::min(lo, js::min(0., gap) - 2.41), js::max(hi, js::max(0., gap) + 2.41));
            }
            if let Some([near, far, leg]) = outer_mains(c, d) {
                // One portal spans the mains too, or its leg stands clear of them.
                let level = level_mains(c, d);
                if near < 0. {
                    lo = if level { far - 2.41 } else { js::max(lo, leg) };
                } else {
                    hi = if level { far + 2.41 } else { js::min(hi, leg) };
                }
            }
            if let Some(x) = mast_behind(c, d, -1.) {
                lo = x;
            }
            if let Some(x) = mast_behind(c, d, 1.) {
                hi = x;
            }
            // 영등포 남쪽에서 급행 하행으로 들어오는 측선도 가까워지면 같은 문형에 걸린다. 그 앞은 본선의 문형이 맡는다.
            if let (Some(x), Some(r)) = (yard_links(c, d)[0], open_roads(c, d)) {
                let gap = js::abs(x - r[0][0]);
                if gap < SHARED_PORTAL {
                    (lo, hi) = (js::min(lo, x - 2.41), js::max(hi, x + 2.41));
                    if gap > 1.5 {
                        rails.push(x);
                    }
                }
            }
            support(b, d, &rails, lo, hi);
        });
        return;
    }
    interval(
        a,
        z,
        30.,
        &mut |d, _| {
            if c.line.code == "T" && c.track.water.iter().flatten().any(|&[u, v]| v - u > 400. && js::abs((u + v) * 0.5 - d) < 529.) {
                return;
            }
            let h = 6.5;
            for x in [left_edge(c, d) - 2.29, right_edge(c, d) + 2.29] {
                b.box_(Mat::STEEL, d, x, h * 0.5, 0.18, h, 0.18, 0x737778);
                b.box_(Mat::BASE, d, x, 0.45, 0.33, 0.92, 0.33, 0x999a91);
            }
            b.box_(Mat::STEEL, d, gap_at(c, d) / 2., h - 0.18, right_edge(c, d) - left_edge(c, d) + 4.86, 0.31, 0.21, 0x777f83);
            for x in [0., right_edge(c, d)] {
                b.box_(Mat::RUBBER, d, x, 5.42, 0.039, 1.66, 0.039, 0x474b47);
                b.pole(Mat::PAINT, d, x, 5.9, 0.09, 0.42, 0xada99f);
            }
        },
        2.,
    );
}

// The outside face belongs to a change of zone, not to the similar
// lintels at the ends of underground stations.
/// The ends of a beam over a mouth, between two heights, short of the trains of other lines that run
/// beside the ramp.
fn lintel(c: &Course, d: f64, out: f64, [low, high]: [f64; 2], [mut l, mut r]: [f64; 2]) -> [f64; 2] {
    const ROOM: f64 = 2.;
    if !c.line.shared || out == 0. {
        return [l, r];
    }
    // Roads beside are known up to the mouth.
    let (at, mid) = (d + out * 1.5, (l + r) / 2.);
    for road in neighbour_roads(c, at - 0.2, at + 0.2) {
        let (x, up) = (road.axis(c, at), road.rise(c, at));
        if up - 0.6 > high || up + 4.5 < low {
            continue;
        }
        if x > mid { r = js::min(r, js::max(mid, x - ROOM)) } else { l = js::max(l, js::min(mid, x + ROOM)) }
    }
    [l, r]
}
fn exposed_portal(b: &Batch, d: f64, out: f64, wall: f64, left: f64, right: f64, h: f64) {
    let span = right - left + 2. * wall;
    let centre = (left + right) / 2.;
    let face = d + out * 0.39;
    b.box_(Mat::CEMENT, face, centre, h + 0.85, span + 2.36, 1.67, 0.18, 0xc6c4ba);
    let [l, r] = lintel(&b.course, d, out, [h + 1.7, h + 1.9], [centre - span / 2. - 2.34, centre + span / 2. + 2.34]);
    b.box_(Mat::CEMENT, d, (l + r) / 2., h + 1.81, r - l, 0.19, 1.15, 0xd1cfc5);
    b.box_(Mat::STEEL, face, centre, h + 1.65, span + 2.5, 0.085, 0.31, 0x5a605e);
    let panels = js::ceil(span / 2.6);
    for i in 0..=panels as usize {
        let i = i as f64;
        b.box_(Mat::CEMENT, d + out * 0.49, left - wall + span * i / panels, h + 0.83, 0.032, 1.56, 0.04, 0x726f66);
    }
    for side in [-1., 1.] {
        let edge = if side < 0. { left - wall } else { right + wall };
        let x = edge + side * 0.58;
        b.box_(Mat::CEMENT, face, x, h / 2. - 0.2, 1.1, h + 0.44, 0.39, 0xb4b4aa);
        b.box_(Mat::CEMENT, face, x, 0.3, 1.21, 1.56, 0.59, 0x868881);
        let drain = edge + side * 0.97;
        b.pole(Mat::STEEL, d + out * 0.69, drain, h / 2. + 0.81, 0.084, h + 1.58, 0x949b99);
        {
            let mut y = 1.3;
            while y < h + 1.5 {
                b.pole(Mat::STEEL, d + out * 0.69, drain, y, 0.113, 0.072, 0x555b58);
                y += 1.8;
            }
        }
        for i in (0..4).map(f64::from) {
            b.box_(
                Mat::PAINT,
                d + out * 0.602,
                edge + side * 0.26,
                1.4 + i * 0.27,
                0.32,
                0.27,
                0.04,
                if i % 2. != 0. { 0x383934 } else { 0xe5af43 },
            );
        }
    }
}

/// 서동탄 하행과 한 높이로 나란한 선로들. 신창 계통의 네 선로와 가까운 동안은 한 묶음이고, 벌어지면
/// 둘로 나뉜다. 번호는 `other_lines::axis`의 것이고, 제 하행은 번호가 없다.
struct Pack {
    roads: Vec<Option<usize>>,
}
impl Pack {
    fn edge(&self, c: &Course, d: f64, side: f64) -> f64 {
        let at = |road: &Option<usize>| road.map_or(0., |i| axis(c, i, d));
        self.roads.iter().map(at).reduce(|p, q| if (q - p) * side > 0. { q } else { p }).unwrap_or(0.)
    }
    /// 제 하행이 없는 묶음의 노반은 그 선로들의 높이에 깐다. 가지가 벌어지며 먼저 올라, 가지의 높이에 깔면 노반이 경부선의 침목과
    /// 레일까지 덮는다.
    fn level(&self, b: &Batch, draw: impl FnOnce()) {
        match self.roads.iter().copied().collect::<Option<Vec<usize>>>() {
            Some(roads) => b.raised((roads[0], under_road), draw),
            None => draw(),
        }
    }
}
/// 선로마다 가지에서 잰 높이가 몇 cm씩 다르고, 넘기는 자리의 몇 m는 옆 노선이 짓는 둑과 겹친다. 같은 면이 되지 않게 조금 낮춘다.
/// 추정.
fn under_road(c: &Course, i: usize, d: f64) -> f64 {
    rise(c, i, d) - 0.06
}
fn level_packs(b: &Batch, a: f64, z: f64) -> Vec<Pack> {
    // 두 선로 사이가 이보다 넓으면 노반이 나뉜다.
    const PART: f64 = 17.;
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let mut all: Vec<(f64, Option<usize>)> = vec![(0., None)];
    let near = |i: usize| js::abs(rise(c, i, mid)) < 0.8 && js::abs(axis(c, i, mid)) < 90. && !crosses(c, i);
    let past = crate::seoul::map::dive_ends(c).is_some_and(|[_, _, end, _]| (mid - end) * c.dir > 0.);
    // 가지가 줄기를 떠나는 자리에서 시작하는 선로는 그 자리보다 1 cm까지 뒤에서 찾아진다.
    let others = other_roads(c).filter(|(i, [from, to])| !past && *from <= a + 0.1 && z <= *to && near(*i));
    all.extend(others.map(|(i, _)| (axis(c, i, mid), Some(i))));
    all.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut out: Vec<Pack> = vec![];
    let mut last = f64::NEG_INFINITY;
    for (x, road) in all {
        match out.last_mut() {
            Some(pack) if x - last < PART => pack.roads.push(road),
            _ => out.push(Pack { roads: vec![road] }),
        }
        last = x;
    }
    // 옆 노선이 모두 넘겨받은 묶음은 그 노선이 노반까지 스스로 짓는다. 여기서도 깔면 굴의 끝까지 10 m가 두 벌이다.
    out.retain(|pack| pack.roads.iter().any(|road| road.is_none_or(|i| !self_drawn(c, i, mid))));
    out
}

/// 한 노반에 놓인 선로들의 양 끝. 노반을 따로 갖는 두 선로는 저마다 하나다.
pub fn beds(c: &Course, d: f64) -> Vec<[f64; 2]> {
    if crate::seoul::map::own_decks(c, d) {
        let gap = gap_at(c, d);
        return vec![[0., 0.], [gap, gap]];
    }
    vec![[outer_axis(c, d, -1.), outer_axis(c, d, 1.)]]
}

/// `turned`: seen by a train on the opposite road of a shared map.
fn portal(b: &Batch, d: f64, narrow: bool, out: f64, under: f64, turned: bool) {
    if js::truthy(out) && crate::seoul::map::own_bores(&b.course, d) {
        for bed in beds(&b.course, d) {
            mouth(b, d, narrow, out, under, turned, Some(bed[0]));
        }
        return;
    }
    mouth(b, d, narrow, out, under, turned, None);
}
/// `own`: 한 선로만 지나는 굴의 어귀이고, 그 선로의 자리다.
fn mouth(b: &Batch, d: f64, narrow: bool, out: f64, under: f64, turned: bool, own: Option<f64>) {
    let c = &*b.course;
    let Proportions { roof, side, tube_r, cy } = proportions(c);
    let other = gap_at(c, d);
    if mountain_section(c, d) {
        return mountain_portal(b, d, if narrow { 0. } else { other }, narrow);
    }
    let h = if narrow { tube_r + cy - 0.16 } else { roof - 0.19 };
    let wall = if narrow { tube_r - 0.1 } else { side };
    // Four roads share one mouth on the Gyeongin line.
    let (left, right) = own.map_or_else(|| (left_edge(c, d), right_edge(c, d)), |x| (x, x));
    if slab_line(c) && js::truthy(out) && !narrow && under == f64::INFINITY {
        return slab_mouth(b, d, left, right, wall, h);
    }
    // The wall between two bores runs on past the mouth. A pier there would stand on the road beyond it.
    let shared = crate::seoul::map::party(c, d).filter(|(_, share)| *share > 0.5).map(|(side, _)| side);
    for (s, x) in [(-1., left - wall - 0.45), (1., right + wall + 0.45)] {
        if shared == Some(s) {
            continue;
        }
        b.box_(Mat::CEMENT, d, x, h / 2., 0.96, h + 1., 0.55, 0x88827d);
        b.box_(Mat::RUBBER, d, x, h * 0.5, 1.04, h - 1.3, 0.57, 0x333847);
    }
    if let Some(x) = own {
        // 타는 열차가 지나지 않는 굴은 안을 짓지 않는다. 다른 노선의 장면에서는 둘 다 그렇다.
        if x != 0. || b.part {
            b.box_(Mat::RUBBER, d - out * 0.6, x, h / 2., 2. * wall + 0.9, h + 1., 0.12, 0x090b0d);
        }
    } else if narrow && c.line.code.starts_with("K") {
        // The return road enters a bore of its own. Only its dark mouth and the
        // pier between the two are modelled, clear of the bore the train runs in.
        let across = |x: f64| if turned { other - x } else { x };
        b.box_(Mat::RUBBER, d - out * 0.6, across(wall + other / 2.), h / 2., other, h + 1., 0.12, 0x090b0d);
        if other - wall > 1.9 {
            b.box_(Mat::CEMENT, d, across(wall + 0.12), h / 2., 0.3, h + 1., 0.5, 0x7f7a74);
        }
    } else if narrow {
        b.box_(Mat::LINER, d, other, h / 2., js::max(0.1, other), h + 1., 0.45, 0x7a736e);
    }
    let top = js::min(h + 1.74, under);
    let [l, r] = lintel(c, d, out, [h, top], [left - wall - 2.25, right + wall + 2.25]);
    b.box_(Mat::CEMENT, d, (l + r) / 2., (h - 0.04 + top) / 2., r - l, top - h + 0.04, 0.7, 0x7a7c78);
    b.box_(Mat::STEEL, d, (left + right) / 2., h - 0.11, right - left + 2. * wall, 0.15, 0.18, 0x403732);
    if js::truthy(out) && !narrow && c.line.code.starts_with("K") {
        exposed_portal(b, d, out, wall, left, right, h);
        // Of the bore of a line beside only the first half metre is built. The sky would show behind it.
        if b.part {
            b.box_(Mat::RUBBER, d - out * 0.6, (left + right) / 2., h / 2. - 0.3, right - left + 2. * wall + 0.9, h + 1.6, 0.12, 0x090b0d);
        }
    }
    // Hold the ground over a mouth deeper than the front is high, between the
    // retaining walls and with the same coping.
    let (upper, crest) = (c.surface_level(d) - c.frame(d).y, h + 1.7);
    // 어귀 앞이 트인 줄(cut_sides.rs)이면 옹벽이 없고 땅도 레일 아래로 내려와 있다. 땅의 표만 보고 세우면 쌍용의 아산 쪽
    // 어귀에서처럼 받칠 흙이 없는 판이 9 m 넘게 솟는다.
    let open = own_sides(c, d + out * 2.) == Some(Sides::Open);
    if !open && js::truthy(out) && under == f64::INFINITY && c.line.code.starts_with("K") && upper + 0.8 > crest {
        let (l, r) = own.map_or_else(|| (outer_axis(c, d, -1.), outer_axis(c, d, 1.)), |x| (x, x));
        let (l, r) = (l - 2.83, r + 2.83);
        b.box_(Mat::CEMENT, d, (l + r) / 2., (crest + upper + 0.8) / 2., r - l + 0.38, upper + 0.8 - crest, 0.38, 0x958d82);
        b.box_(Mat::COLUMN, d, (l + r) / 2., upper + 0.45, r - l + 0.46, 0.78, 0.46, 0x777675);
        b.box_(Mat::STEEL, d, (l + r) / 2., upper + 0.89, r - l + 0.44, 0.09, 0.44, 0x52565a);
    }
    // Reflectors beside the track of either direction, on the side its trains come
    // from. Those of a bore of its own are out of sight from the other one.
    let both = (c.track.lane.is_some() || c.track.facing.is_some()) && !narrow;
    let beyond = both && js::abs(other) > 0.1 && other > left - 0.1 && other < right + 0.1;
    let near = (!turned || !narrow).then_some((own.unwrap_or(0.), -0.4));
    let far = (beyond || turned && narrow).then_some((other, 0.4));
    for (road, before) in near.into_iter().chain(far) {
        for x in [-1.82, 1.81] {
            b.box_(Mat::DIM, d + before, road + x, 0.54, 0.13, 0.22, 0.04, 0xffbd42);
        }
    }
}

/// One chunk of track, and the signal lamps that change in it.
pub struct TrackSection {
    pub model: Model,
    pub lamps: Option<Lamps>,
}
#[derive(Default)]
struct Streets(RwLock<Option<OnStreet>>);
/// The roads on screen, which keep trees off them in the sections built from
/// now on. Like `set_verge_land`, call it once the city is there. The check
/// is asked from the threads that build sections.
pub fn set_streets(c: &Course, streets: OnStreet) {
    *c.memo.get(Streets::default).0.write().unwrap() = Some(streets);
}
/// Metres from the outermost track to the low fence beside it.
pub const FENCE: f64 = 4.;
/// Lowest and highest point of its posts, above the rail.
pub(super) const FENCE_REACH: [f64; 2] = [-1.575, 0.535];
/// A stretch of the fence on one side that a derailed train has run down.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub side: f64,
    pub a: f64,
    pub z: f64,
}
#[derive(Default)]
struct Gaps(RwLock<Vec<Gap>>);
/// For the sections built from now on. 줄기에도 적히므로, 새 장면은 빈 목록으로 앞 장면의 것을 지우고 시작한다.
pub fn flatten(c: &Course, list: Vec<Gap>) {
    raise(c);
    run_down(c, list);
}
/// 닿는 선형마다 앞의 목록을 비운다. 한 줄기에 여러 길로 닿으므로(K1D의 수원), 적으면서 비우면 뒤의 길이 앞의 것을 지운다.
fn raise(c: &Course) {
    if let Some(lane) = &c.track.lane {
        raise(&lane.course);
    }
    c.track.trunks.iter().for_each(|on| raise(&on.course));
    c.memo.get(Gaps::default).0.write().unwrap().clear();
}
fn run_down(c: &Course, list: Vec<Gap>) {
    if let Some(lane) = &c.track.lane {
        // 어느 방향에서 보아도 반대 선로가 +쪽이다.
        let turn = |g: &Gap| Gap { side: -g.side, a: lane.reference(g.z), z: lane.reference(g.a) };
        run_down(&lane.course, list.iter().map(turn).collect());
    }
    for on in &c.track.trunks {
        let there = |g: &Gap| Gap { side: g.side * on.turn(c, g.a), a: on.at(g.a), z: on.at(g.z) };
        let kept: Vec<Gap> = list.iter().filter(|g| on.weight(g.a) == 1. && on.weight(g.z) == 1.).map(there).collect();
        run_down(&on.course, kept);
    }
    c.memo.get(Gaps::default).0.write().unwrap().extend(list);
}
/// What still stands between `a` and `z`.
/// The parts of a row at `x` that stand clear of the side tracks of the map.
pub(super) fn off_sidings(c: &Course, a: f64, z: f64, x: Axis) -> Vec<(f64, f64)> {
    let land = verge_land(c).filter(|_| c.line.shared);
    let yard = land.as_ref().and_then(|l| l.yard.as_ref());
    if yard.is_none() && WEB_LOOK {
        return vec![(a, z)];
    }
    let n = js::ceil((z - a) / 2.);
    let on = |d: f64| {
        let p = c.place(d, x(d) * c.layout_sign(d), 0.);
        // Nor does the fence run through a platform of the main line, as at Anyang.
        yard.is_some_and(|yard| yard(p.x, p.z)) || !WEB_LOOK && on_mainline_island(p.x, p.z, 0.2) || super::off_tracks::on_siding(c, d, x(d))
            || yard_links(c, d).into_iter().chain(crossovers(c, d)).flatten().any(|road| js::abs(road - x(d)) < super::off_tracks::ROOM)
    };
    let mut out: Vec<(f64, f64)> = vec![];
    for i in js::range(0., n) {
        let (u, v) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        if on(u) || on(v) {
            continue;
        }
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    out
}
pub(super) fn standing(c: &Course, side: f64, a: f64, z: f64) -> Vec<(f64, f64)> {
    let mut out = vec![(a, z)];
    for g in c.memo.get(Gaps::default).0.read().unwrap().iter().filter(|g| g.side == side) {
        let left = |(p, q): (f64, f64)| {
            if g.a >= q || g.z <= p { vec![(p, q)] } else { [(p, g.a), (g.z, q)].into_iter().filter(|(u, v)| v - u > 0.01).collect() }
        };
        out = out.into_iter().flat_map(left).collect();
    }
    out
}
/// 엇갈려 지나는 다른 노선의 고가도 건너는 자리가 든 토막에 함께 담는다. 장면은 그것을 토막과 따로 짓는다(`crossing_viaduct`).
pub fn track_section(c: &Arc<Course>, kit: &Arc<Surfaces>, a: f64, z: f64) -> TrackSection {
    let streets = c.memo.get(Streets::default).0.read().unwrap().clone();
    let mut out = track_beside(c, kit, a, z, streets.clone());
    let home = Home::of(c, a, z, common);
    let [from, to] = home.span(a, z);
    if let Some((o, span)) = super::crossing_line::over(&home.course, from, to) {
        out.model.append(0, crossing_viaduct(&home.course, kit, &o, span, streets));
        if let Some(lamps) = &mut out.lamps {
            lamps.attach(&out.model);
        }
    }
    out
}
/// The viaduct of another line over or under this one, as at Geomam: all of it, from `from` to `to` of its
/// course `o`. `c` is the reference course.
pub fn crossing_viaduct(c: &Arc<Course>, kit: &Arc<Surfaces>, o: &Arc<Course>, [from, to]: [f64; 2], streets: Option<OnStreet>) -> Model {
    let mut b = Batch::new(o, kit, "Track beside");
    b.section = Some([from, to]);
    b.part = true;
    b.streets = streets;
    track_span(&b, from, to, |_, _, _| None);
    let mut model = b.finish();
    trim_grass(&mut model);
    // 토막과 같이 그 밑의 굴을 막지 않는다. 고가는 토막보다 훨씬 길어 제 길이로 찾는다.
    let middle = o.frame((from + to) / 2.);
    let land = verge_land(c);
    if let Some(near) = land.as_ref().and_then(|land| land.bores.as_ref()) {
        clear_bores(&mut model, &near(middle.x, middle.z, (to - from) / 2. + 60.));
    }
    model
}
/// Whether both roads run through one structure here, so that a train of
/// either direction sees the same scenery. Separate bores and roads at their
/// own levels are built for the train that runs there.
pub fn common(c: &Course, a: f64, z: f64) -> bool {
    // The reference course lays the opposite road of these lines at its own level.
    let level = |d: f64| c.beside(d) == 0. || uneven(&c.line) || crate::seoul::map::dives(c, d) || crate::seoul::map::climbs(c, d) || crate::seoul::map::l1::past_the_fork(c, d);
    // 남영 북쪽의 건넘선은 토막의 끝에 와서야 줄기의 선로를 벗어나기도 한다. 끝을 보지 않으면 급행의 레일이 거기서 옆으로 튄다.
    let end = crate::seoul::map::l1::seoul_bay(c).map(|_| z - 1e-6);
    // 상행이 건넘선을 달리는 토막은 하행의 장면에서도 급행이 짓는다. 줄기는 그 갈래를 그리지 않는다.
    let crossed = |d: f64| {
        let Some((trunk, at, [_, up])) = trunk_roads(c, d).filter(|(trunk, at, _)| crate::seoul::map::l1::from_seoul(c) && trunk.stations.iter().any(|s| s.stop.code == "134" && *at < s.d)) else { return false };
        !road_axes(trunk, at, false).into_iter().any(|x| js::abs(x - up) < 0.05)
    };
    js::through(a, z, 10.).into_iter().chain(end).all(|d| !(underground_at(c, d) && is_tube(c, d)) && level(d) && laid(c, d) && !crossed(d))
}
/// Whether the trunk lays the road this train runs on. Where it does not, the
/// train brings its own.
pub fn laid(c: &Course, d: f64) -> bool {
    let Some((trunk, at, own)) = beside_view(c, d) else { return true };
    let near = |x: f64| js::abs(x - own) < 0.05;
    // 병점 남쪽에서 갈라지는 서동탄 가지처럼 줄기가 옆 계통의 선로로 그리는 것도 있다.
    // 구로에서 떠나거나 끝나는 경부선 열차는 줄기가 광명셔틀의 것으로 그리는 선로를 달린다.
    let line = if crate::seoul::map::l1::turns_at_guro(c).is_some() { "K1G" } else { &*c.line.code };
    let branch = || beside(&trunk.line.code).contains(&line) && neighbour_roads(trunk, at - 0.1, at + 0.1).iter().any(|r| near(r.axis(trunk, at)));
    // 오산과 평택 같은 역의 바깥 대피선은 지도의 측선으로 이미 놓여 있다.
    // 용산 북쪽의 구내에서는 `road_axes`가 승강장에서 뻗은 자리를 준다. 줄기가 놓는 선로는 구내의 표에 있다.
    let yard = || yongsan_north_axes(trunk, at).is_some_and(|roads| roads.into_iter().any(near));
    own == 0. || unused(trunk, at, own) || on_held_loop(trunk, at, own) || road_axes(trunk, at, false).into_iter().any(near) || yard() || branch()
}
/// `track_section` beside the roads that were on screen when it was asked for.
pub fn track_beside(c: &Arc<Course>, kit: &Arc<Surfaces>, a: f64, z: f64, streets: Option<OnStreet>) -> TrackSection {
    let own = |b: &Batch, a: f64, z: f64| {
        let lamps = wayside(b, a, z);
        terminal_markers(b, a, z);
        lamps
    };
    // The loop lays the road of its branch only as far as the branch keeps to it.
    let down = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let cuts = crate::seoul::map::party_ends(down).map(|ends| ends[0]).into_iter().chain(crate::seoul::map::part_ends(down));
    // 서동탄 가지가 경부선의 줄기를 떠나는 토막은 거기서 나눈다. 통째로 가지에서 지으면 그 앞의 네 선로를 아무도 그리지 않는다.
    let cuts = cuts.chain(leaves_gyeongbu(down));
    let mut cuts = cuts.map(|d| c.track.lane.as_ref().map_or(d, |lane| lane.reference(d)));
    if let Some(cut) = cuts.find(|d| *d > a + 0.01 && *d < z - 0.01) {
        let first = track_beside(c, kit, a, cut, streets.clone());
        let mut out = track_beside(c, kit, cut, z, streets);
        out.model.append(0, first.model);
        out.lamps = out.lamps.or(first.lamps);
        if let Some(lamps) = &mut out.lamps {
            lamps.attach(&out.model);
        }
        return out;
    }
    // Past Gangdong the branch is still in the box of Line 5, which lays all of it.
    if let Some((five, [from, to])) = crate::seoul::map::in_nose(c, a, z) {
        let mut b = Batch::new(c, kit, "Trackside");
        b.streets = streets.clone();
        let mut out = track_along(&five, kit, from, to, streets, None, |_, _, _| None);
        out.lamps = own(&b, a, z).or(out.lamps);
        out.model.append(0, b.finish());
        if let Some(lamps) = &mut out.lamps {
            lamps.attach(&out.model);
        }
        return out;
    }
    let home = Home::of(c, a, z, common);
    if Arc::ptr_eq(&home.course, c) {
        return track_along(c, kit, a, z, streets, None, own);
    }
    // The signals stand for the train's own direction. Everything else comes
    // from the reference course, or from the trunk it runs over.
    let mut b = Batch::new(c, kit, "Trackside");
    b.streets = streets.clone();
    let of = |_: &Batch, a: f64, z: f64| {
        let [a, z] = home.back(a, z);
        own(&b, a, z)
    };
    let [from, to] = home.span(a, z);
    let train = c.line.shared.then(|| (c.clone(), home.clone()));
    let mut out = track_along(&home.course, kit, from, to, streets, train, of);
    out.model.append(0, b.finish());
    if let Some(lamps) = &mut out.lamps {
        lamps.attach(&out.model);
    }
    out
}
fn track_along(
    c: &Arc<Course>, kit: &Arc<Surfaces>, mut a: f64, mut z: f64, streets: Option<OnStreet>, train: Option<(Arc<Course>, Home)>,
    trackside: impl Fn(&Batch, f64, f64) -> Option<Lamps>,
) -> TrackSection {
    let mut b = Batch::new(c, kit, "Track");
    b.section = Some([a, z]);
    b.streets = streets.clone();
    b.train = train;
    let mut lamps = None;
    // Like the web, keep only the lamps of the last span that has any.
    let mut span = |a: f64, z: f64| {
        if let Some(found) = track_span(&b, a, z, &trackside) {
            lamps = Some(found);
        }
    };
    // Preserve the opposite end's surveyed portals, curvature, overhead
    // supports and bridge decks in the first and last scenery cells.
    if c.closed_circuit() {
        if a < 0. {
            span(c.length + a, c.length + js::min(z, 0.));
        }
        if z > c.length {
            span(js::max(0., a - c.length), z - c.length);
        }
        a = js::max(0., a);
        z = js::min(c.length, z);
    }
    if z > a {
        span(a, z);
    }
    let mut model = b.finish();
    // The way of the lines beside this one, the same from either.
    for (o, [mut from, mut to]) in along_within(c, a, z).into_iter().chain(past_third(c, a, z)) {
        // The Bundang Line goes into its tunnel south of Wangsimni still beside this one, as do the Seohae Line
        // south of Neunggok and the Gyeongui Line south of Gajwa: with its mouth.
        let mouth = |d: f64| o.track.zones.iter().any(|zone| js::abs(zone[0] - d) < 0.01);
        if matches!(&*o.line.code, "Kd" | "Ki" | "Kc") {
            if mouth(to) && o.tunnel(to + 0.1) {
                to += 0.5;
            }
            if mouth(from) && o.tunnel(from - 0.1) {
                from -= 0.5;
            }
        }
        let mut b = Batch::new(&o, kit, "Track beside");
        b.section = Some([from, to]);
        b.part = true;
        b.streets = streets.clone();
        track_span(&b, from, to, |b, a, z| {
            super::props::placing::gear_beside(b, a, z);
            None
        });
        if let Some(d) = third_dark(&o).filter(|d| js::abs(d - from) < 0.01 || js::abs(d - to) < 0.01) {
            let side = proportions(&o).side;
            let (wall, _) = crate::seoul::map::party(&o, d).expect("no wall between the bores");
            let (p, q) = (wall * (crate::seoul::map::PARTY_WALL + 0.1), -wall * (side + 0.2));
            b.box_(Mat::RUBBER, d, (p + q) / 2., 2.8, js::abs(p - q), 6.6, 0.1, 0x090b0d);
        }
        model.append(0, b.finish());
    }
    // The bore of the other line past the wall beyond Gangdong.
    if let Some((o, [from, to], end)) = crate::seoul::map::past_nose(c, a, z) {
        let mut b = Batch::new(&o, kit, "Track beside");
        b.section = Some([from, to]);
        b.part = true;
        b.streets = streets.clone();
        track_span(&b, from, to, |_, _, _| None);
        if let Some(d) = end {
            dark_end(&b, d);
        }
        model.append(0, b.finish());
    }
    // 성수 서쪽에서 본선과 지선이 갈리는 구간의 방음벽은 본선의 것이다.
    if let Some(b) = super::seongsu::screens_of_the_main(c, kit, a, z) {
        model.append(0, b.finish());
    }
    // The fences of those whose tracks alone are drawn.
    for (o, [from, to]) in super::between_lines::drawn_apart(c, a, z) {
        let mut b = Batch::new(&o, kit, "Track beside");
        b.section = Some([from, to]);
        b.part = true;
        b.wire = Some(Box::new(Batch::new(&o, kit, "Fence beside")));
        track_span(&b, from, to, |_, _, _| None);
        model.append(0, b.wire.take().unwrap().finish());
    }
    // 한대앞 너머에서 4호선 옆에 레일만 놓이던 수인분당선의 노반과 난간.
    for (o, [from, to]) in super::between_lines::bedded_apart(c, a, z) {
        let part = |name: &'static str| {
            let mut b = Batch::new(&o, kit, name);
            b.section = Some([from, to]);
            b.part = true;
            b.streets = streets.clone();
            b
        };
        let mut b = part("Track beside");
        b.under = Some(Box::new(part("Bed beside")));
        track_span(&b, from, to, |_, _, _| None);
        model.append(0, b.under.take().unwrap().finish());
    }
    trim_grass(&mut model);
    // 선로를 받친 벽과 비탈, 방음벽의 받침이 그 밑의 굴을 막지 않는다. 경의중앙선의 장면은 옆으로 132 m까지 벌어진 용산 북쪽의 구내도
    // 함께 지으므로, 넓은 구내의 끝까지 찾는다. 60 m까지만 찾을 때는 그 노반의 서쪽 옆면이 새창로의 두 굴을 막았다.
    let middle = c.frame((a + z) / 2.);
    let land = verge_land(c);
    if let Some(near) = land.as_ref().and_then(|land| land.bores.as_ref()) {
        clear_bores(&mut model, &near(middle.x, middle.z, js::abs(z - a) / 2. + YARD));
    }
    if let Some(lamps) = &mut lamps {
        lamps.attach(&model);
    }
    TrackSection { model, lamps }
}

/// `ground_walls::stands`가 참이어도 그 벽을 여기서 짓지 않는 까닭. `track_span`과 `viaduct`가 벽을 짓기 전에 다른 데로
/// 가는 갈래를 그대로 적은 것이다. 없으면 벽이 그려져 있어야 한다.
pub fn walls_elsewhere(c: &Course, d: f64) -> Option<&'static str> {
    let code = c.line.code.as_str();
    let st = c.nearest(d);
    let past = |at: f64| (d - at) * c.dir;
    let within = |a: f64, z: f64| (a..=z).contains(&d);
    let station = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let flyover = |s: &Platform| s.stop.name == "용산" && (-965. ..-185.).contains(&past(s.d));
    let cells = || [seongsu_cell(c, d - 0.01, d + 0.01), yard_cell(c, d - 0.01, d + 0.01)];
    let yard = |j: &crate::seoul::seongsu::Junction| (d - j.start) * j.sign > 0. && ((d - j.end) * j.sign < 0. || j.yard.is_some() && j.branch);
    let hall = || station("P144-1").map(|s| gwangmyeong_layout(s.d, c.dir)).is_some_and(|h| within(h.start, h.end));
    let branch = |from: f64| past(from) < 0. && js::abs(d - st.d) < js::abs(from - st.d);
    if underground_at(c, d) {
        Some("굴")
    } else if beside_view(c, d).is_some() {
        Some("줄기 노선이 지음")
    } else if !st.absent && js::abs(st.d - d) < platform_reach(c, st, d - st.d) {
        Some("승강장")
    } else if cells().iter().flatten().any(|j| yard(j)) {
        Some("성수 구내")
    } else if incheon_start(c).is_some_and(|turn| past(turn) >= 0.) {
        Some("인천역")
    } else if guil_limits(c).is_some_and(|g| within(g.a, g.b)) {
        Some("구일")
    } else if guro_bounds(c).is_some_and(|f| within(f.a, f.b)) || guro_layout(c, d).is_some() {
        Some("구로 구내")
    } else if code.starts_with("K1") && station("139").is_some_and(|s| js::abs(d - s.d) < 475.) {
        Some("영등포 구내")
    } else if code == "K1G" && (hall() || gwangmyeong_yard::yard(c).is_some_and(|[a, z]| within(a, z))) {
        Some("광명")
    } else if crate::seoul::map::party_ends(c).is_some_and(|[from, _]| branch(from)) {
        Some("갈라진 굴")
    } else if code == "K8" && st.stop.code == "821" {
        Some("남위례")
    } else if yeongjong_span(c).is_some_and(|s| within(s.a, s.b)) {
        Some("영종대교")
    } else if in_trough(c, d) {
        Some("지도의 선로가 지나는 골")
    } else if code == "Ke" && arex_west_at(c, d) {
        Some("공항철도 서쪽")
    } else if matches!(c.line.train.code.as_str(), "Kp" | "Kj") {
        Some("제 상판만 놓는 노선")
    } else if on_han(c, d) || han_layout(c, d).is_some() {
        Some("한강과 그 둘레")
    } else if code == "Kc" && if c.line.shared { c.stations.iter().any(flyover) } else { flyover(st) } {
        Some("용산 북쪽의 고가")
    } else if oryu_section(c, d) {
        Some("오류동 구내")
    } else {
        None
    }
}

/// Distances where the track changes its structure within one section.
struct Cuts {
    a: f64,
    z: f64,
    list: Vec<f64>,
}
impl Cuts {
    fn push(&mut self, d: f64) {
        if d > self.a && d < self.z {
            self.list.push(d);
        }
    }
    fn extend(&mut self, list: impl IntoIterator<Item = f64>) {
        list.into_iter().for_each(|d| self.push(d));
    }
}
/// `trackside` draws the signals and boards of the train's own direction.
fn track_span(b: &Batch, mut a: f64, mut z: f64, trackside: impl Fn(&Batch, f64, f64) -> Option<Lamps>) -> Option<Lamps> {
    let c = &*b.course;
    // At Incheon each of the three roads has a different end point.
    let turn = incheon_start(c);
    let buffer = if turn.is_none() { buffer_site(c) } else { None };
    if let Some(buffer) = buffer {
        let edge = buffer.face + buffer.dir * 2.4;
        if buffer.dir > 0. {
            z = js::min(z, edge);
        } else {
            a = js::max(a, edge);
        }
        if z <= a {
            return None;
        }
        if buffer.face >= a && buffer.face < z {
            end_of_track(b, buffer, gap_at(c, buffer.face));
        }
    }
    // 광교 너머에서는 배경의 구내 선로가 두 본선을 이어받는다.
    for [face, out] in crate::seoul::map::terminal_yards::ends(c) {
        if out > 0. {
            z = js::min(z, face);
        } else {
            a = js::max(a, face);
        }
        if z <= a {
            return None;
        }
    }
    let mut split = Cuts { a, z, list: vec![a, z] };
    let junctions = [seongsu_cell(c, a, z), yard_cell(c, a, z)];
    for junction in junctions.iter().flatten() {
        split.extend([junction.start, junction.end]);
        junction_tracks(b, junction, a, z);
    }
    let nine = line_nine_vaults(c).iter().flat_map(|p| [p.a, p.z]);
    for d in saetgang_cuts(c).into_iter().flatten().chain(nine).chain(city_vaults(c).concat()) {
        split.push(d);
        if d >= a && d < z && shared_arch(c, d - 0.01) != shared_arch(c, d + 0.01) {
            saetgang_portal(b, d, 1.);
        }
    }
    for d in hill_bore(c).into_iter().flatten() {
        split.push(d);
        // Close the step between the tall vault and the box beside it.
        if d >= a && d < z && c.tunnel(d) {
            for tall in [1., 1.09] {
                saetgang_portal(b, d, tall);
            }
        }
    }
    for &d in sillim_cuts(c) {
        split.push(d);
        if d >= a && d < z && c.tunnel(d) {
            sillim_portal(b, d);
        }
    }
    for d in goldline_cuts(c) {
        if d >= a && d < z {
            goldline_portal(b, d);
        }
    }
    for &d in twin_bores(c).as_flattened() {
        split.push(d);
        if d >= a && d < z {
            saetgang_portal(b, d, 1.);
        }
    }
    split.extend(easings(c));
    // A screen on the EverLine brings its own parapet, so the plain one has to
    // stop exactly where the screen starts.
    if c.line.code == "Kk" {
        split.extend(barriers(c, a, z).iter().flat_map(|run| [run.first, run.last]));
    }
    for d in bore_ends(c) {
        split.push(d);
        if d >= a && d < z && c.tunnel(d) && shared_arch(c, d - 0.01) != shared_arch(c, d + 0.01) {
            saetgang_portal(b, d, 1.);
        }
    }
    for bore in early_bores(c).iter() {
        for d in [bore.a, bore.z] {
            split.push(d);
            if d < a || d >= z {
                continue;
            }
            if !bore.partition {
                bore_portal(b, d);
            } else if shared_arch(c, d - 0.01) != shared_arch(c, d + 0.01) {
                saetgang_portal(b, d, 1.);
            }
        }
    }
    split.extend(byeollae_bore::cuts(c));
    byeollae_bore::fronts(b, a, z);
    for (d, into) in ui_mouths(c) {
        split.push(d);
        if d >= a && d < z {
            ui_mouth(b, d, into);
        }
    }
    ui_points(b, a, z);
    split.extend(turn);
    let gaebong = get_gaebong(c);
    if let Some(gaebong) = &gaebong {
        split.extend([gaebong.a, gaebong.z]);
    }
    let fork = guro_bounds(c);
    let guil = guil_limits(c);
    split.extend(guro_limits(c));
    split.extend(open_limits(c));
    split.extend(oryu_limits(c));
    if let Some(zone) = &fork {
        split.extend([zone.a, zone.b]);
    }
    if let Some(zone) = &guil {
        split.extend([zone.a, zone.b]);
    }
    let station = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let ydp = if c.line.code.starts_with("K1") { station("139") } else { None };
    if let Some(ydp) = ydp {
        split.extend([ydp.d - 475., ydp.d + 475.]);
    }
    let sea = yeongjong_span(c);
    let shuttle = if c.line.code == "K1G" { station("P144-1") } else { None };
    let hall = shuttle.map(|s| gwangmyeong_layout(s.d, c.dir));
    if let Some(hall) = &hall {
        split.extend([hall.start, hall.end]);
    }
    let yard = shuttle.and_then(|_| gwangmyeong_yard::yard(c));
    split.extend(yard.into_iter().flatten());
    split.extend(mapped_cuts(c));
    if let Some(sea) = &sea {
        split.extend([sea.a, sea.b]);
    }
    if c.line.code == "Ke" {
        split.extend(arex_west_cuts(c));
    }
    split.extend(goldline_splits(c));
    if c.line.code == "K7" {
        split.extend(spans(c).iter().map(|s| cheongdam_roof_end(c, s.a, s.b)));
    }
    split.extend(c.track.sections.iter().flatten().filter_map(|s| s.single).flatten());
    split.extend(cutting_end(c));
    if c.line.code == "Kc" {
        split.extend(gyeongwon_cuts(c));
        gyeongwon_river(b, a, z);
        if let Some(ys) = c.stations.iter().find(|st| st.stop.name == "용산") {
            split.extend([ys.d - c.dir * 965., ys.d - c.dir * 260., ys.d - c.dir * 185.]);
        }
    }
    gwangun_verge(b, a, z);
    heungseon_wood(b, a, z);
    uline_towers(b, a, z);
    gyeongchun_spans(b, a, z);
    if !b.part {
        gyeongui_footbridge(b, a, z);
    }
    uline_depot(b, a, z);
    super::props::placing::guideway_things(b, a, z);
    super::props::placing::ring_masts(b, a, z);
    split.extend(depot_ends(c));
    split.extend(crate::seoul::map::climb_ends(c).into_iter().flatten());
    split.extend(crate::seoul::map::l1::viaduct_end(c));
    split.extend(crate::seoul::map::l1::decks_part(c).into_iter().flatten());
    split.extend(crate::seoul::map::dive_ends(c).into_iter().flatten());
    split.extend(crate::seoul::map::inner_ends(c));
    split.extend(level_ends(c).iter().flatten().copied());
    let han = c.track.han.as_ref();
    if let Some(han) = han {
        split.extend([
            han.north,
            han.south,
            han.yongsan - c.dir * 1100.,
            han.yongsan - c.dir * 650.,
            han.yongsan - c.dir * 260.,
            han.yongsan - c.dir * 180.,
            han.yongsan + c.dir * JUNGANG_LEVEL,
            han.yongsan + c.dir * JUNGANG_END,
            han.noryangjin + c.dir * 460.,
        ]);
    }
    if c.line.code == "T" || c.line.code.starts_with('K') {
        for span in spans(c).iter() {
            if span.truss || c.line.code != "T" {
                split.extend([span.a, span.b]);
            }
        }
    }
    for span in rail_decks(c).iter() {
        split.extend([span.a, span.z]);
    }
    for st in &c.stations {
        if gimpo_level(st) {
            split.extend([st.d - GIMPO_REACH, st.d + GIMPO_REACH]);
        }
        let left = platform_end(c, st, -1.);
        let right = platform_end(c, st, 1.);
        // Keep the retaining wall out of the depot turnout even if a streamed
        // section straddles the end of the shared ballast bed.
        if c.line.code == "K9" && st.stop.code == "901" {
            split.push(st.d + c.dir * 390.);
        }
        if st.siding.is_some() {
            split.extend([turnout_end(c, st, -1.), turnout_end(c, st, 1.)]);
            split.extend([-1., 1.].map(|side| far_turnout_end(c, st, side)).into_iter().filter(|_| uneven(&c.line)));
        }
        if st.siding.as_deref() == Some("middle") {
            let fork = fork_of(c, st) + 11.;
            split.extend([st.d - fork, st.d + fork]);
        }
        if left >= z || right <= a {
            continue;
        }
        split.extend([left, right]);
    }
    let mut transitions = vec![];
    for pair in c.track.zones.windows(2) {
        let d = pair[1][0];
        if d >= a && d < z && pair[0][1] != pair[1][1] {
            split.push(d);
            transitions.push((d, if js::truthy(pair[1][1]) { -1. } else { 1. }));
        }
    }
    let branch = crate::seoul::map::party_ends(c);
    if let Some([from, d]) = branch {
        split.extend([from, d]);
        if d >= a && d < z {
            portal(b, d, true, 0., f64::INFINITY, false);
        }
    }
    if let Some(end) = c.stations.iter().find_map(|st| crate::seoul::map::outer_end(c, st)).filter(|d| (a..z).contains(d)) {
        // No daylight in the mouth of the road to the depot, which goes no further. The bore of the
        // branch lies open behind the other one (`past_third`).
        b.box_(Mat::RUBBER, end + c.dir * 0.4, far_siding_at(c, end) + 0.1, 2.8, 4.3, 6.6, 0.1, 0x090b0d);
    }
    third_mouth(b, a, z);
    macheon_mouth(b, a, z);
    jichuk::leads_down(b, a, z);
    split.extend(crate::seoul::map::decks_meet(c).into_iter().flatten());
    let nose = crate::seoul::map::nose(c);
    split.extend(nose.into_iter().flatten());
    for (d, gap) in crate::seoul::map::bores_part(c) {
        split.push(d);
        if d >= a && d < z {
            let Proportions { side, tube_r, cy, .. } = proportions(c);
            let before = is_tube(c, d - 0.01);
            let out = if before { 1. } else { -1. };
            ring_wall(b, d, out, gap, side, tube_r, cy);
            super::gtx_wall::mouth_of_mains(b, d, out);
        }
    }
    split.extend(along(c).iter().flat_map(|row| row.spans.iter().flat_map(|s| s[0])));
    split.extend(handovers(c));
    let mut split = split.list;
    js::sort_by(&mut split, |x, y| x - y);
    if bore_ends(c).next().is_some() {
        let mut ends = split.clone();
        ends.dedup();
        let ring = |d: f64| bore_form(c, d) == Some(BoreForm::Ring) && is_tube(c, d);
        for d in ends.into_iter().filter(|&d| d >= a && d < z) {
            let (before, after) = (ring(d - 0.01), ring(d + 0.01));
            let Proportions { side, tube_r, cy, .. } = proportions(c);
            if before != after {
                ring_wall(b, d, if before { 1. } else { -1. }, gap_at(c, d), side, tube_r, cy);
            }
        }
    }
    for pair in split.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let mid = (start + end) / 2.;
        // Keep short nonzero spans where a cell cut nearly coincides with a
        // portal or platform. Batch.sweep drops only sub-0.1 mm pieces.
        if end - start <= 0.0001 {
            continue;
        }
        if junctions
            .iter()
            .flatten()
            .any(|j| (mid - j.start) * j.sign > 0. && ((mid - j.end) * j.sign < 0. || j.yard.is_some() && j.branch))
        {
            continue;
        }
        let st = c.nearest(mid);
        let in_platform = !st.absent && js::abs(st.d - mid) < platform_reach(c, st, mid - st.d);
        // The surveyed tunnel zone begins about 13 m beyond the platform.
        // The short throat is already under the campus, not an open viaduct.
        let covered = c.closed_circuit() && st.stop.code == "209" && (mid - st.d) * c.dir < 0.;
        let underground = covered || underground_at(c, mid);
        let tube = is_tube(c, mid);
        if let Some(gaebong) = gaebong.as_ref().filter(|g| mid >= g.a && mid <= g.z) {
            for i in 0..4 {
                let axis = |d: f64| gaebong.road(c, i, d);
                rails(b, start, end, js::abs(axis(mid)) > 2.47, 0, Some(&axis));
            }
            gaebong_junction(b, start, end, gaebong);
            viaduct(b, start, end);
            continue;
        }
        if turn.is_some_and(|turn| (mid - turn) * c.dir >= 0.) {
            incheon_track(b, start, end);
            continue;
        }
        rails(b, start, end, false, 0, None);
        if nose.is_some_and(|[from, end]| mid > from && mid < end) {
            rails(b, start, end, true, 0, Some(&|d| -crate::seoul::map::leaving_by(c, d)));
        }
        if let Some(fork) = &fork {
            guro_viaducts(b, start, end, fork);
        }
        if let Some(guil) = guil.as_ref().filter(|g| mid >= g.a && mid <= g.b) {
            guil_track(b, start, end, guil);
            continue;
        }
        if let Some(fork) = fork.as_ref().filter(|f| mid >= f.a && mid <= f.b) {
            guro_junction(b, start, end, fork);
            continue;
        }
        if guro_yard(b, start, end, in_platform) {
            super::props::placing::clipped_shrubs(b, start, end);
            continue;
        }
        if let Some(ydp) = ydp.filter(|s| js::abs(mid - s.d) < 475.) {
            yeongdeungpo_yard(b, ydp, start, end);
            if ydp.platform.as_deref().is_some_and(|p| number(p) < 5.) {
                rails(b, start, end, true, 0, None);
            }
            continue;
        }
        if hall.as_ref().is_some_and(|hall| mid >= hall.start && mid <= hall.end) {
            rails(b, start, end, true, 0, None);
            continue;
        }
        if yard.is_some_and(|[from, to]| mid >= from && mid <= to) {
            tunnel_cover(b, start, end, false, &|d| left_edge(c, d), &|d| right_edge(c, d));
            continue;
        }
        if han.is_some() {
            parallel_tracks(b, start, end, in_platform);
        }
        beside_pairs(b, start, end);
        crossover_roads(b, start, end);
        draw_mapped(b, start, end);
        super::props::placing::clipped_shrubs(b, start, end);
        if !underground {
            pair_fill(b, start, end);
        }
        let shared_bed = !underground && !in_platform && !crate::seoul::map::climbs(c, mid) && (c.line.code.starts_with("Kc") || c.line.code.starts_with("Kf"));
        if shared_bed && st.layout.as_deref() == Some("island") && st.siding.is_none() {
            loop_fill(b, start, end);
        }
        // The airport line spreads its four roads over one embankment. None of them is
        // mapped as a bridge there (OSM 228171570, 233790949, 627050936 and 627050956).
        let banked = c.line.code == "Ke"
            && c.line.shared
            && !underground
            && !in_platform
            && st.outside
            && !c.track.water.iter().flatten().any(|&[u, v]| mid >= u && mid <= v);
        if banked && !four_roads(c, mid) && gap_at(c, mid) > 5.6 {
            loop_fill(b, start, end);
        }
        // The mains run on behind the walls where the GTX has a bore of its own.
        if four_roads(c, mid) && !crate::seoul::map::walled_mains(c, mid) {
            // One loop may already have joined its main where the other goes on.
            let here = !uneven(&c.line) || js::abs(siding_at(c, mid)) > 0.001;
            let there = !uneven(&c.line) || js::abs(far_siding_at(c, mid) - gap_at(c, mid)) > 0.001;
            if here && !underground && !in_platform && !(c.line.code == "K1" && st.layout.as_deref() == Some("twin")) {
                b.sweep_with(
                    Mat::CEMENT,
                    start,
                    end,
                    &[P(-2.42, -1.33), P(-2.42, -0.36), P(2.42, -0.36), P(2.42, -1.33)],
                    0xacaaa2,
                    2.,
                    3.,
                    Sweep { shift: Some(&|d| siding_at(c, d)), ..Sweep::default() },
                );
            }
            if there && !underground && !in_platform && !(c.line.code == "K1" && st.layout.as_deref() == Some("twin")) {
                b.sweep_with(
                    Mat::CEMENT,
                    start,
                    end,
                    &[P(-2.42, -1.33), P(-2.42, -0.36), P(2.42, -0.36), P(2.42, -1.33)],
                    0xacaaa2,
                    2.,
                    3.,
                    Sweep { shift: Some(&|d| far_siding_at(c, d)), ..Sweep::default() },
                );
            }
            if shared_bed || banked {
                loop_fill(b, start, end);
            }
            let lone = lone_road(st);
            if here && lone != Some(2) {
                rails(b, start, end, true, 1, None);
            }
            let far = match st.siding.as_deref() {
                Some("middle") => js::abs(mid - st.d) > fork_of(c, st) + 11.,
                _ => lone != Some(1),
            };
            if there && far {
                rails(b, start, end, true, 2, None);
            }
        }
        if !shared_route(c, mid, 0.)
            && (!underground || !tube || in_platform || bore_at(c, mid).is_some())
            && !(in_platform && st.layout.as_deref() == Some("stacked"))
        {
            if [start, mid, end].iter().any(|&d| c.beside(d) != 0.) {
                b.raised((BESIDE, |c, _, d| c.beside(d)), || rails(b, start, end, true, 0, None));
            } else {
                rails(b, start, end, true, 0, None);
            }
        }
        for road in neighbour_roads(c, start, end).into_iter().filter(|r| if b.part { r.lift().is_none() } else { !r.self_drawn(c, mid) }) {
            let draw = || {
                road.bank(b);
                rails(b, road.a, road.z, true, 0, Some(&|d| road.axis(c, d)));
            };
            match road.lift() {
                Some(lift) => b.raised(lift, draw),
                None => draw(),
            }
        }
        neighbour_floor(b, start, end);
        if !b.part {
            sunk_way(b, start, end);
            link_way(b, start, end);
            risen_way(b, start, end);
        }
        let main_line = ["K1", "Kc", "Kd", "Kf", "Kh"].iter().any(|k| c.line.code.starts_with(k));
        if in_platform && !underground && st.outside && main_line && !metro_deck(c, mid) && !slab_line(c) {
            platform_bed(b, start, end);
        }
        if in_platform
            && !underground
            && (c.line.code.starts_with("K1") || c.line.code.starts_with("K2"))
            && !metro_deck(c, mid)
            && rail_decks(c).iter().any(|span| mid >= span.a && mid < span.z)
        {
            rail_viaduct(b, start, end, &|d| left_edge(c, d), &|d| right_edge(c, d), false, Some(st));
        } else if !in_platform && !branch.is_some_and(|[from, _]| (mid - from) * c.dir < 0. && js::abs(mid - st.d) < js::abs(from - st.d)) {
            if underground {
                tunnel(b, start, end, tube);
                if !tube && (slab_line(c) && in_twin_bore(c, mid) || byeollae_bore::vaulted(c, mid) && !byeollae_bore::walled(c, mid)) {
                    centre_walk(b, start, end, 0.62);
                }
                if !covered && c.line.code.starts_with("K") && !mountain_section(c, mid) {
                    if crate::seoul::map::own_bores(c, mid) {
                        tunnel_cover(b, start, end, true, &|_| 0., &|_| 0.);
                        tunnel_cover(b, start, end, true, &|d| gap_at(c, d), &|d| gap_at(c, d));
                    } else {
                        tunnel_cover(b, start, end, tube, &|d| left_edge(c, d), &|d| right_edge(c, d));
                    }
                }
            } else if c.line.code == "K8" && st.stop.code == "821" {
                namwirye_approach(b, start, end, st);
            } else if let Some(sea) = sea.as_ref().filter(|s| mid >= s.a && mid <= s.b) {
                yeongjong_bridge(b, start, end, sea);
            } else if !in_trough(c, mid) {
                viaduct(b.under.as_deref().unwrap_or(b), start, end);
                draw_joins(b, start, end);
            }
        } else if !underground
            && c.line.shared
            && (matches!((c.line.code.as_str(), st.stop.code.as_str()), ("Kf", "K117") | ("Kd", "K209") | ("K1S", "P149")) || mains_crossed(c, start, end))
        {
            // 상봉 앞 건넘선의 상행 쪽 분기기는 승강장의 끝에 걸친다.
            // 금정의 북쪽 건넘선은 승강장을 막 벗어난 토막에서 4호선에 붙는다.
            // One road at one face of the island: the mapped track on its open side runs on
            // through the station (OSM +5.4 m from the Gyeongchun road at Cheongnyangni).
            draw_joins(b, start, end);
        }
    }
    for (d, out) in transitions {
        if c.closed_circuit() && c.nearest(d).stop.code == "209" {
            continue;
        }
        portal(b, d, is_tube(c, d), out, f64::INFINITY, false);
    }
    if let Some([from, to]) = yard {
        gwangmyeong_yard::section(b, js::max(a, from), js::min(z, to));
    }
    draw_hapjeong_hood(b, a, z);
    draw_jayang_hood(b, a, z);
    draw_onyang_hood(b, a, z);
    draw_sindorim_hood(b, a, z);
    draw_sindap_bank(b, a, z);
    sillim_cut::divider(b, a, z);
    draw_yongdap_bank(b, a, z);
    switches(b, a, z);
    mapped_points(b, a, z);
    draw_open_links(b, a, z);
    let lamps = trackside(b, a, z);
    oryu_yard(b, a, z);
    if c.line.code.starts_with("K1") {
        wide_yards(b, a, z);
    }
    line1_lineside(b, a, z);
    far_walls(b, a, z);
    yeoju_yard(b, a, z);
    gwanggyo_hoops(b, a, z);
    stay_towers(b, a, z);
    orange_arch(b, a, z);
    dark_cut(b, a, z);
    flat_headwall(b, a, z);
    super::props::placing::portal_faces(b, a, z);
    hill_lift(b, a, z);
    gonjiam_works(b, a, z);
    road_box(b, a, z);
    yongsan_flyover(b, a, z);
    yongsan_north_yard(b, a, z);
    yongsan_yard_beside(b, a, z);
    if c.track.han.is_some() {
        yard_supplies(b, a, z);
        noryangjin_market(b, a, z);
        daebang_underpass(b, a, z);
    }
    lamps
}

/// `under` is the floor of a hall that runs on over the end of the platform.
/// `turned`: for a train on the opposite road.
pub fn gate_of_tunnel(b: &Batch, d: f64, under: Option<f64>, turned: bool) {
    if b.course.tunnel(d) {
        portal(b, d, is_tube(&b.course, d), 0., under.unwrap_or(f64::INFINITY), turned);
    }
}

/// 1호선 지상 구간에서 나란한 두 선로의 자갈 사이를 자갈로 채운다. 틈으로 구내에서는 어두운 바닥판이, 구내
/// 밖에서는 밝은 바닥판이 드러나 승강장 끝에서 배수로가 열린 것처럼 보였다.
fn pair_fill(b: &Batch, a: f64, z: f64) {
    // 자갈의 어깨가 바닥판 밑으로 들어가는 자리보다 안쪽부터 채운다. 바닥판은 -0.35 m에 있다.
    const INNER: f64 = 1.6;
    const LEVEL: f64 = -0.335;
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let apart = |d: f64| js::abs(gap_at(c, d));
    // 섬식 승강장이 들어서거나 다른 선로가 끼어드는 넓이에서는 저마다의 바닥이 있다.
    let close = [a, mid, z].into_iter().all(|d| apart(d) > 2. * INNER + 0.1 && apart(d) < 7. && js::abs(c.beside(d)) < 0.05);
    let twin = &*c.line.code == "K1" && c.nearest(mid).layout.as_deref() == Some("twin");
    let own = crate::seoul::map::own_decks(c, mid) || crate::seoul::map::climbs(c, mid) || crate::seoul::map::dives(c, mid);
    let deck = rail_decks(c).iter().any(|s| z > s.a && a < s.z) || c.track.water.iter().flatten().any(|&[u, v]| z > u && a < v);
    if crate::material::WEB_LOOK || !c.line.code.starts_with("K1") || !close || twin || own || deck {
        return;
    }
    let centre = |d: f64| gap_at(c, d) / 2.;
    let half = |d: f64| apart(d) / 2. - INNER;
    let fill = Sweep { shift: Some(&centre), stretch: Some(&half), ..Sweep::default() };
    b.sweep_with(ballast(&b.kit), a, z, &[P(-1., LEVEL), P(1., LEVEL)], 0xb9b2a4, 1.48, 2., fill);
}
// All six Han River tracks use the same chainage, so decks, signals,
// contact wires and the ballast transitions meet at both abutments.
/// Beyond the platform ends the loops close on the mains over one level bed,
/// as do the two roads on either side of a single island.
/// On open ground `loop_bed` lies over it, with the soil between roads farther apart.
fn loop_fill(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let island = c.nearest((a + z) / 2.).siding.is_none();
    let bed = |i: usize, d: f64| {
        let gap = gap_at(c, d);
        if island {
            return [0., gap];
        }
        let siding = siding_at(c, d);
        let mut roads = [0., siding, far_siding_at(c, d), gap];
        js::sort_by(&mut roads, |p, q| p - q);
        [roads[i], roads[i + 1]]
    };
    for i in 0..if island { 1 } else { 3 } {
        let half = |d: f64| {
            let [l, r] = bed(i, d);
            js::max(0.01, (r - l) / 2. - 2.38)
        };
        let centre = |d: f64| {
            let [l, r] = bed(i, d);
            (r + l) / 2.
        };
        let w = js::max(half(a), half(z));
        if w < 0.2 {
            continue;
        }
        // The Seohae Line leaves between these roads in a cutting of its own.
        let mid = (a + z) / 2.;
        let [l, r] = bed(i, mid);
        let sunk = |road: &Neighbour| (l..r).contains(&road.axis(c, mid)) && [a, mid, z].iter().any(|&d| road.rise(c, d) < -0.3);
        if c.line.shared && neighbour_roads(c, a, z).iter().any(sunk) {
            continue;
        }
        let form = Sweep { shift: Some(&centre), stretch: Some(&|d| half(d) / w), ..Sweep::default() };
        b.sweep_with(ballast(&b.kit), a, z, &[P(-w, -0.42), P(w, -0.42)], 0xc2bbb0, 1.48, 3., form);
    }
}
/// The running lines at a distance, then the sidings where there are any.
#[derive(Clone, Copy)]
struct Roads {
    list: [f64; 16],
    count: usize,
}
impl std::ops::Deref for Roads {
    type Target = [f64];
    fn deref(&self) -> &[f64] {
        &self.list[..self.count]
    }
}
fn parallel_tracks(b: &Batch, a: f64, z: f64, station: bool) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let Some(layout) = han_layout(c, mid) else { return };
    let han = c.track.han.as_ref().unwrap();
    let on_map = c.track.lane.is_some() || beside_view(c, mid).is_some();
    let deck = on_han(c, mid);
    let memo: RefCell<KeyMap<u64, Roads>> = RefCell::default();
    // The Gyeongui–Jungang Line lays its own two roads, 6 and 7 here. The bed of the yard
    // reaches under them as far as it does in the middle of this span.
    let jungang = jungang_apart(c);
    let reaches = (YONGSAN_FAN..=JUNGANG_LEVEL).contains(&layout.y);
    let slopes = jungang && (JUNGANG_LEVEL..=JUNGANG_END).contains(&layout.y);
    let section = |d: f64| {
        // 배치는 +460 m에서 끝난다. 셈의 끝자리 때문에 토막의 끝이 그 밖이면 선로의 자리가 토막의 가운데 것으로 튀고, 거기서 잰 기울기도 틀린다.
        let d = js::max(a + 1e-6, js::min(z - 1e-6, d));
        let mut p = Roads { list: [0.; 16], count: 6 };
        match han_layout(c, d) {
            Some(section) => {
                p.list[..6].copy_from_slice(&section.positions);
                p.list[6..].copy_from_slice(&sidings(c, d, &section));
                if jungang && !reaches {
                    let edge = p.list[0];
                    p.list[6..8].fill(edge);
                }
                p.count = 16;
            }
            None => p.list[..6].copy_from_slice(&layout.positions),
        }
        p
    };
    let roads = |d: f64| -> Roads {
        // The last bits of most distances are zero, which the map needs.
        let key = d.to_bits() ^ d.to_bits() >> 32;
        if let Some(p) = memo.borrow().get(&key) {
            return *p;
        }
        let p = section(d);
        memo.borrow_mut().insert(key, p);
        p
    };
    let least = |d: f64| js::min_of(roads(d).iter().copied());
    let most = |d: f64| js::max_of(roads(d).iter().copied());
    if !deck {
        // Sloped shoulders and shared fill under the fan of tracks. The slope away from the sun has only
        // the light of the sky, which the shade takes from as well, so the shade is slight. The soil is that
        // of the yard above. Estimates.
        b.sweep_with(
            ballast(&b.kit),
            a,
            z,
            &[P3(-11., -14., 0.85), P3(-4., -0.72, 0.95), P(-2., -0.46), P(0., -0.46)],
            0xc8c0ac,
            2.2,
            2.,
            Sweep { shift: Some(&least), ..Sweep::default() },
        );
        b.sweep_with(
            ballast(&b.kit),
            a,
            z,
            &[P(0., -0.46), P(2., -0.46), P3(4., -0.72, 0.95), P3(11., -14., 0.85)],
            0xc8c0ac,
            2.2,
            2.,
            Sweep { shift: Some(&most), ..Sweep::default() },
        );
        let parts = js::ceil((z - a) / 3.);
        let grass = smoothstep(185., 486., js::abs(layout.y)) * smoothstep(154., 218., js::abs(mid - han.noryangjin));
        let fill = *Color::of(0xd2ccc6).lerp(Color::of(0xb4ae94), grass);
        let seed = random(js::floor(a * 137.));
        for i in js::range(0., parts) {
            let start = a + i * (z - a) / parts;
            let end = a + (i + 1.) * (z - a) / parts;
            let d = (start + end) / 2.;
            let left = least(d) - 2.7;
            let right = most(d) + 2.7;
            let mut profile = vec![P(left, -0.52)];
            {
                let mut x = js::ceil(left);
                while x < right {
                    profile.push([x, -0.52, 0.88 + 0.09 * js::sin(x * 1.79 + d * 0.82)]);
                    x += 1.5;
                }
            }
            profile.push(P(right, -0.52));
            b.sweep(ballast(&b.kit), start, end, &profile, fill, 1.48, 1.48);
            if let Some([_, [up, rise]]) = mate_roads(c, d).filter(|_| slopes) {
                // From the outer road down to the bed of the Gyeongui–Jungang Line.
                let edge = roads(d).list[0];
                let s = js::sign(up - edge);
                let mut bank = [P(edge + s * 2.7, -0.52), P(up - s * 2., rise - 0.75), P(up + s * 3., rise - 0.75)];
                if s < 0. {
                    bank.reverse();
                }
                if (up - edge) * s > 5. {
                    b.sweep(ballast(&b.kit), start, end, &bank, fill, 1.48, 1.48);
                }
            }
            if grass < 0.1 {
                continue;
            }
            let axes = roads(d);
            {
                let mut x = left;
                while x < right {
                    if !(axes.iter().any(|u| js::abs(x - u) < 2.22) || seed.next() > 0.48) {
                        let count = 1. + seed.next() * 1.5;
                        let mut k = 0.;
                        while k < count {
                            let h = (0.08 + seed.next() * 0.35) * grass;
                            grass_clump(b, d + seed.next() * 0.63, x + seed.next() * 0.59, -0.52, h, &seed);
                            k += 1.;
                        }
                    }
                    x += 0.8 + seed.next();
                }
            }
        }
    }
    // The upper roads and their overhead fittings are drawn by the
    // flyover model up to the throat of the eastern platform pair.
    let pair = layout.pair;
    let active = |i: usize| i == pair || i == pair + 1;
    let lower = |i: usize| {
        if layout.y < -260. && layout.y >= -650. {
            return active(i);
        }
        if layout.y >= -260. && layout.y < -180. && !jungang {
            return active(i)
                || i / 2
                    != (if pair == 0 {
                        4
                    } else if pair == 2 {
                        3
                    } else {
                        0
                    });
        }
        true
    };
    let beds = TrackBeds::new(b, a, z, 1., &section);
    for i in 0..roads(mid).len() {
        if active(i) || !lower(i) || jungang && matches!(i, 6 | 7) {
            continue;
        }
        // Sidings can end within the span.
        let road = |d: f64, i: usize| roads(d).get(i).copied().unwrap_or(f64::NAN);
        let axis = |d: f64| road(d, i);
        let anchor = match i {
            14 => 1,
            15 => 5,
            _ if i < 6 => {
                if i < pair {
                    pair
                } else {
                    pair + 1
                }
            }
            // On the shared map the list is that of the local pair.
            _ if i < if on_map { 8 } else { 10 - pair } => 0,
            _ => 5,
        };
        let same = |other: usize| [a, mid, z].iter().all(|d| js::abs(axis(*d) - road(*d, other)) < 0.026);
        // 용산 남쪽의 구내 선로들은 서로 만난 뒤 한 선로로 이어진다. 앞의 넷은 본선 하행(4)에, 나머지는 상행에 닿는다(han.rs의 `sidings`).
        // 상행만 보면 용산 남쪽에서 여기까지 본선 하행의 레일과 침목이 같은 자리에 두 벌 놓인다.
        if same(anchor) || (8..14).contains(&i) && (same(4) || (on_map || jungang) && (8..i).any(same)) {
            continue;
        }
        // 단면은 완행에 직각인데 노량진 남쪽의 본선은 15도, 용산 남쪽의 구내 선로는 16도까지 비스듬하다. 다리 밖에서는 `beside_pairs`처럼
        // 침목과 자갈을 제 선로에 직각으로 놓는다. 다리에서는 침목이 거더에 얹히므로 그대로다. 구내 선로는 땅으로 옮기는
        // 목록(l1.rs의 `yard_places`)에 없어 두 레일이 따로 옮겨진다.
        let unlisted = i >= 6;
        let loose = !deck && askew::squeezed(b, &axis, a, z, unlisted);
        if !deck {
            beds.lay_askew(&axis, |roads| roads.get(i).copied().unwrap_or(f64::NAN), loose);
        }
        for s in [-1., 1.] {
            let q = s * 0.751;
            if deck {
                running_rail(b, a, z, q, &axis, true, false);
            } else {
                leaning_rail(b, a, z, q, &axis, unlisted);
            }
            if deck {
                b.sweep_with(
                    Mat::STEEL,
                    a,
                    z,
                    &[P(q * 0.65 - 0.036, -0.156), P(q * 0.65 - 0.036, -0.04), P(q * 0.65 + 0.036, -0.04), P(q * 0.65 + 0.036, -0.156)],
                    0x735541,
                    1.,
                    2.,
                    Sweep { shift: Some(&axis), ..Sweep::default() },
                );
            }
        }
        if deck {
            interval(a, z, 0.673, &mut |d, _| b.box_(Mat::SLEEPER, d, axis(d), -0.21, 2.35, 0.12, 0.22, 0x593f31), 0.);
        } else {
            let sleeper = if loose { askew::true_sleeper } else { askew::sleeper };
            interval(a, z, 0.625, &mut |d, _| sleeper(b, a, z, d, &axis, 0.751), 0.);
        }
        aerial(b, a, z, &axis);
    }
    if station {
        return;
    }
    if !deck {
        han_banks(b, a, z, &least, &most);
    }
    supports_on(c, a, z, |d, _| {
        // The footbridge spans the tracks here. Keep the wires running below it.
        if js::abs((d - han.noryangjin) * c.dir + 130.) < 16. {
            return;
        }
        let from_hall = js::abs(d - han.yongsan);
        if from_hall > 105. && from_hall < 174. {
            return;
        }
        if north_yard_portal(b, d) {
            return;
        }
        // The Gyeongui–Jungang Line climbs on its own portals; a beam of the yard would hang in front of its trains.
        let held = |i: usize| lower(i) && !(jungang && matches!(i, 6 | 7));
        let p: Vec<f64> = roads(d).iter().enumerate().filter(|(i, _)| held(*i)).map(|(_, x)| *x).collect();
        if deck {
            han_support(b, d, &p);
        } else {
            support(b, d, &p, js::min_of(p.iter().copied()) - 2.64, js::max_of(p.iter().copied()) + 2.64);
        }
    });
}

/// The portal over the whole yard north of Yongsan, if `d` lies in it.
fn north_yard_portal(b: &Batch, d: f64) -> bool {
    let Some(roads) = yongsan_north_axes(&b.course, d) else { return false };
    support(b, d, &roads, js::min_of(roads.iter().copied()) - 2.64, js::max_of(roads.iter().copied()) + 2.64);
    true
}
/// All of them between `a` and `z`, for a scene of another line that draws the yard.
pub fn north_yard_portals(b: &Batch, a: f64, z: f64) {
    supports_on(&b.course, a, z, |d, _| {
        north_yard_portal(b, d);
    });
}

/// The open roads at `d` where they are the course's own pair and then the mains, from either direction.
fn beside_own(c: &Course, d: f64) -> Option<[[f64; 2]; 4]> {
    let gap = gap_at(c, d);
    open_roads(c, d).filter(|r| r[..2].iter().all(|[x, _]| js::abs(*x) < 0.02 || js::abs(x - gap) < 0.02))
}
/// Those mains lie on the level of the own pair and hang from the same portals.
fn level_mains(c: &Course, d: f64) -> bool {
    beside_own(c, d).is_some_and(|r| js::abs(r[2][1]) < 1e-6)
}
/// The outermost of the mains on a side, where both lie on the level of the own pair.
fn level_brink(c: &Course, d: f64, side: f64) -> Option<f64> {
    let [_, _, [e, up], [f, _]] = open_roads(c, d)?;
    (js::abs(up) < 1e-6).then(|| if side < 0. { js::min(e, f) } else { js::max(e, f) })
}
/// Mains outside the own pair: the nearer, the farther, and where the leg of a portal stands
/// between them and the pair. Where they come close (north of Namyeong) it is halfway.
fn outer_mains(c: &Course, d: f64) -> Option<[f64; 3]> {
    let [_, _, [e, _], [f, _]] = beside_own(c, d)?;
    let (gap, least, most) = (gap_at(c, d), js::min(e, f), js::max(e, f));
    if most < 0. {
        Some([most, least, js::min(most + 2.41, most / 2.)])
    } else if least > gap {
        Some([least, most, js::max(least - 2.41, (least + gap) / 2.)])
    } else {
        None
    }
}
/// Gravel between the roads of the open stretch that lie on one level: the own pair, the
/// express pair and the mains. Where two of them part it ends on both sides.
fn between_roads(b: &Batch, a: f64, z: f64) {
    // A narrower way is covered by the beds of its roads.
    const LEAST: f64 = 2.6;
    // 노반이 저마다 따로인 선로들은 이만큼만 떨어져도 사이로 맨땅이 드러난다(영등포 남쪽 600 m).
    const BARE: f64 = 2.1;
    // Half of the width that is filled right across, and how far the edge falls beyond it. Estimates.
    const HALF: f64 = 7.;
    const EDGE: f64 = 0.9;
    let c = &*b.course;
    let inside = |d: f64| js::max(a + 1e-6, js::min(z - 1e-6, d));
    let mid = (a + z) / 2.;
    // The own pair, then the open roads, each with its height.
    let all = |d: f64| {
        let d = inside(d);
        // Beside the loops of Gunpo these are the local roads, whichever road the train is on.
        let back = c.beside(d);
        let pair = locals(c, d).map_or([[0., 0.], [gap_at(c, d), back]], |[down, up]| {
            if c.dir > 0. { [[down, 0.], [up, back]] } else { [[up, 0.], [down, back]] }
        });
        open_roads(c, d).map(|r| [pair[0], pair[1], r[0], r[1], r[2], r[3]])
    };
    let (Some(here), Some(_), Some(_)) = (all(mid), all(a), all(z)) else { return };
    // Beside the ramp of the down road south of Guro the ground lies with the others, below it.
    let ramp = crate::seoul::map::climbs(c, mid);
    if !ramp && rail_decks(c).iter().any(|s| mid >= s.a && mid < s.z) {
        return;
    }
    let mut order: Vec<usize> = (0..here.len()).filter(|&i| ramp || js::abs(here[i][1]) < 1e-6).collect();
    js::sort_by(&mut order, |&i, &j| here[i][0] - here[j][0]);
    // The islands between the local and the express roads have stairs of their own.
    let st = c.nearest(mid);
    let island = z > platform_end(c, st, -1.) && a < platform_end(c, st, 1.);
    for pair in order.windows(2) {
        let [i, j] = [pair[0], pair[1]];
        // Beside the loops of Gunpo the mains have the bed of a four-track station.
        if on_loops(c, mid) && !(pair.iter().any(|k| *k < 2) && pair.iter().any(|k| matches!(k, 2 | 3))) {
            continue;
        }
        if !on_loops(c, mid) && island && js::min(i as f64, j as f64) < 2. && js::max(i as f64, j as f64) < 4. {
            continue;
        }
        let at = |k: usize, d: f64| all(d).map_or(here[k][0], |r| r[k][0]);
        let up = |k: usize, d: f64| all(d).map_or(here[k][1], |r| r[k][1]);
        let apart = js::abs(here[i][1] - here[j][1]) > 0.1;
        let half = |d: f64| {
            let between = js::abs(at(j, d) - at(i, d));
            // The wall of the ramp, from the axis of the road on it.
            let (high, side) = if up(i, d) > up(j, d) { (i, 1.) } else { (j, -1.) };
            if apart { between - ramp_half(c, d, at(high, d), side) } else { between / 2. }
        };
        // Along the platforms the beds leave a bare strip between a loop and the local.
        let least = if i < 2 && j < 2 { LEAST } else { BARE };
        if half(mid) < if apart || on_loops(c, mid) && island { 1.5 } else { least } {
            continue;
        }
        for (k, side) in [(i, 1.), (j, -1.)] {
            let other = if k == i { j } else { i };
            if apart && here[k][1] > here[other][1] {
                continue;
            }
            let axis = |d: f64| at(k, d);
            let wide = |d: f64| js::min(HALF, half(d));
            let height = |d: f64, x: f64, y: f64| up(k, d) + if js::abs(x) > 0.99 { y - EDGE * smoothstep(HALF, HALF + 1.5, half(d)) } else { y };
            let profile = if side < 0. { [P(-1., -0.46), P(-0.85, -0.46), P(0., -0.46)] } else { [P(0., -0.46), P(0.85, -0.46), P(1., -0.46)] };
            let along = Sweep { shift: Some(&axis), stretch: Some(&wide), height: Some(&height), ..Sweep::default() };
            b.sweep_with(ballast(&b.kit), a, z, &profile, 0xb9b2a4, 1.48, 2., along);
        }
    }
}
/// The levels of the first two of `open_roads`.
const FIRST: Lift = (BESIDE, |c, _, d| open_level(c, d, 0));
const SECOND: Lift = (BESIDE, |c, _, d| open_level(c, d, 1));
/// 어느 거리에서 선로 하나의 좌우 자리.
type Placed = fn(&Course, f64) -> f64;
/// 영등포의 측선이 급행 하행에 이보다 가까우면 급행의 문형에, 멀면 본선의 문형에 걸린다. 두 문형의 기둥이 그 사이에
/// 나란히 설 수 있는 너비에서 정했다.
const SHARED_PORTAL: f64 = 5.5;
/// The express pair and the Gyeongbu mains where no yard model draws them.
fn beside_pairs(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if open_roads(c, (a + z) / 2.).is_none() {
        return;
    }
    // Both ends of the stretch lie just outside of it.
    let (from, to) = (a + 1e-6, z - 1e-6);
    let roads = |d: f64| open_roads(c, js::max(from, js::min(to, d))).map_or([0.; 4], |r| r.map(|[x, _]| x));
    let lay = |list: &[usize]| {
        let beds = TrackBeds::new(b, a, z, 1., &roads);
        for &i in list {
            // Not those the course draws as its own pair or its refuge tracks. 줄기의 옆 선로를 달리는 급행에게는 완행의
            // 두 선로가 대피선의 자리에 있지만, 대피선이 있는 역의 둘레가 아니면 아무도 그리지 않는다.
            let mid = (a + z) / 2.;
            // 옆으로 옮겨 가는 대피선의 자리가 한 점에서만 겹치기도 한다(영등포 남쪽). 토막 내내 같을 때만 대피선으로 본다.
            let refuge = |axis: Placed| [from, mid, to].into_iter().all(|d| four_roads(c, d) && js::abs(axis(c, d) - roads(d)[i]) < 0.02);
            let level = open_roads(c, mid).map_or(0., |r| r[i][1]);
            let own = [[0., 0.], [gap_at(c, mid), c.beside(mid)]].into_iter().any(|[x, y]| js::abs(x - roads(mid)[i]) < 0.02 && js::abs(y - level) < 1.);
            if own || js::abs(level) < 1. && (refuge(siding_at) || refuge(far_siding_at)) {
                continue;
            }
            let axis = |d: f64| roads(d)[i];
            // 뒤의 둘이 경부 본선이다.
            let unlisted = i >= 2 && [from, mid, to].into_iter().any(|d| crate::seoul::map::l1::mains_unlisted(c, d));
            if unlisted {
                beds.lay_true(&axis, |r| r[i]);
            } else {
                beds.lay(&axis, |r| r[i]);
            }
            for q in [-0.751, 0.751] {
                leaning_rail(b, a, z, q, &axis, unlisted);
            }
            let sleeper = if unlisted { askew::true_sleeper } else { askew::sleeper };
            interval(a, z, 0.625, &mut |d, _| {
                let (at, x) = (js::max(from, js::min(to, d)), axis(d));
                if laid_before(c, at, i) {
                    return;
                }
                let ties = trunk_ties(b, at).into_iter().find(|(road, _)| js::abs(road - x) <= SAME_ROAD).map_or(Some([x, 0.]), |(_, ties)| ties);
                // 가까운 다른 선로의 긴 침목이 이 선로도 받친다.
                let Some([start, long]) = ties else { return };
                let long = if long == 0. { crossing_bearer(b, at, x) } else { long };
                if long == 0. && !lowered(b, at, start) { sleeper(b, a, z, d, &axis, 0.751) } else { group_sleeper(b, d, at, [start, long], 0.751) }
            }, 0.);
            // 받침이 묶음의 밖에 있을 수 있어 끝에서 자르지 않은 자리를 준다.
            aerial(b, a, z, &|d| open_roads(c, d).map_or(f64::NAN, |r| r[i][0]));
        }
    };
    // Beside the shuttle south of Guro the roads of Line 1 lie at levels of their own.
    let [first, second] = open_roads(c, (a + z) / 2.).map_or([0.; 2], |r| [r[0][1], r[1][1]]);
    if js::max(js::abs(first), js::abs(second)) < 0.001 {
        lay(&[0, 1]);
    } else {
        b.raised(FIRST, || lay(&[0]));
        b.raised(SECOND, || lay(&[1]));
    }
    between_roads(b, a, z);
    // Where the mains run on the level of the player's rails the box at Daebang is not near.
    let at = |d: f64| c.place(d, roads(d)[2] * c.layout_sign(d), 0.);
    let boxed = |d: f64, reach: f64| {
        let p = at(d);
        open_roads(c, js::max(from, js::min(to, d))).is_some_and(|r| r[2][1] < -1.5) && in_the_box(p.x, p.z, reach)
    };
    b.raised((BESIDE, |c, _, d| open_level(c, d, 2)), || {
        lay(&[2, 3]);
        // 본선 옆에 따로 놓는 선로의 침목. 본선이나 광명셔틀과 겹칠 만큼 가까운 동안은 그 묶음의 긴 침목에 놓인다.
        let tied = |axis: &dyn Fn(f64) -> f64, joined: usize| {
            interval(a, z, 0.625, &mut |d, _| {
                let at = js::max(from, js::min(to, d));
                match joining_ties(b, at, axis(d)) {
                    Some(Some([start, long])) if long != 0. => group_sleeper(b, d, at, [start, long], 0.751),
                    Some(None) => {}
                    None if js::abs(axis(d) - roads(d)[joined]) <= 1.3 => {}
                    _ => askew::sleeper(b, a, z, d, axis, 0.751),
                }
            }, 0.);
        };
        let calls = calling_road(c, (a + z) / 2.).is_some();
        let calling = |d: f64| calling_road(c, js::max(from, js::min(to, d))).unwrap_or_else(|| roads(d)[3]);
        if calls {
            // The road from platform 5 of Yeongdeungpo to the up main.
            TrackBeds::new(b, a, z, 1., &calling).lay(&calling, |x| *x);
            for q in [-0.751, 0.751] {
                leaning_rail(b, a, z, q, &calling, false);
            }
            // Next to the points the long sleepers of the main carry it.
            tied(&calling, 3);
            let wire = |d: f64| calling_road(c, d).or_else(|| open_roads(c, d).map(|r| r[3][0])).unwrap_or(f64::NAN);
            aerial(b, a, z, &wire);
        }
        // 영등포의 측선 둘. 하나는 급행 하행에, 6번은 본선 상행에 붙는다.
        for (which, joined) in [(0, 0), (1, 3)] {
            if yard_links(c, (a + z) / 2.)[which].is_none() {
                continue;
            }
            let axis = |d: f64| yard_links(c, js::max(from, js::min(to, d)))[which].unwrap_or_else(|| roads(d)[joined]);
            TrackBeds::new(b, a, z, 1., &axis).lay(&axis, |x| *x);
            for q in [-0.751, 0.751] {
                leaning_rail(b, a, z, q, &axis, false);
            }
            tied(&axis, joined);
            let wire = |d: f64| yard_links(c, d)[which].or_else(|| open_roads(c, d).map(|r| r[joined][0])).unwrap_or(f64::NAN);
            aerial(b, a, z, &wire);
        }
        if level_mains(c, (a + z) / 2.) || on_loops(c, (a + z) / 2.) {
            return;
        }
        if !crate::seoul::map::climbs(c, (a + z) / 2.) {
            mains_edges(b, a, z, &roads, &|d| boxed(d, RAMP), &|d| beside_the_hall(at(d).x));
        }
        supports_on(c, a, z, |d, _| {
            // Inside the box the wire hangs from its roof, and at the mouths from the headwalls.
            if !boxed(d, 6.) {
                let [_, _, down, up] = roads(d);
                let (mut lo, mut hi) = (js::min(down, up) - 2.41, js::max(down, up) + 2.41);
                if let Some([near, _, leg]) = outer_mains(c, d) {
                    if near < 0. { hi = js::min(hi, leg) } else { lo = js::max(lo, leg) }
                }
                let mut rails = vec![down, up];
                if calls {
                    let x = calling(d);
                    (lo, hi) = (js::min(lo, x - 2.41), js::max(hi, x + 2.41));
                    // One arm holds both wires until they are far enough apart.
                    if js::abs(x - up) > 1.5 {
                        rails.push(x);
                    }
                }
                let [middle, sixth] = yard_links(c, d);
                rails.extend(sixth.filter(|x| js::abs(x - up) > 1.5));
                if let Some(x) = middle.filter(|x| js::abs(x - roads(d)[0]) >= SHARED_PORTAL) {
                    (lo, hi) = (js::min(lo, x - 2.41), js::max(hi, x + 2.41));
                    rails.push(x);
                }
                support(b, d, &rails, lo, hi);
            }
        });
    });
}
/// `open_roads`의 `i`째 선로가 침목을 이미 놓은 선로와 한데 모여 있는가. 완행의 두 선로와 대피선은 `rails`가, 앞 차례의 선로는
/// `beside_pairs`가 놓는다. 군포와 수원에서 두 선로가 갈라지거나 모이는 끝의 몇 m마다 같은 침목이 두 벌 놓였다.
fn laid_before(c: &Course, d: f64, i: usize) -> bool {
    let Some(roads) = open_roads(c, d) else { return false };
    let [x, y] = roads[i];
    let (up, lone) = (c.beside(d), lone_road(c.nearest(d)));
    let refuge = |axis: Placed, absent: u8| (four_roads(c, d) && lone != Some(absent)).then(|| axis(c, d));
    let own = [Some([0., 0.]), Some([gap_at(c, d), up]), refuge(siding_at, 2).map(|x| [x, 0.]), refuge(far_siding_at, 1).map(|x| [x, up])];
    own.into_iter().flatten().chain(roads[..i].iter().copied()).any(|[p, q]| js::abs(p - x) <= SAME_ROAD && js::abs(q - y) < 0.06)
}
/// 줄기의 선로마다 그 자리와, 그 선로가 침목을 놓으면 침목이 시작하는 선로의 자리와 뻗는 거리. 차례는 완행 둘, 하행 쪽과 상행 쪽
/// 대피선, `open_roads`의 나머지다. 없는 대피선의 자리는 NaN이다.
///
/// 침목이 겹칠 만큼 가까운 선로들은 분기기의 긴 침목 하나로 받치고, 차례가 가장 앞선 선로가 그것을 놓는다. 저마다 놓으면 천안과 군포,
/// 수원에서 선로가 갈라지는 수십 m마다 같은 높이의 두 침목이 2.4 m까지 겹쳤다.
fn trunk_ties(b: &Batch, d: f64) -> Vec<(f64, Option<[f64; 2]>)> {
    let ties = known_ties(b, d);
    let (all, trunk) = &*ties;
    all[..*trunk].to_vec()
}
/// 줄기의 선로와 침목을 나누는 다른 노선의 선로나 영등포 남쪽의 연결 선로와 측선 `x`가 놓을 침목. 바깥의 None은 침목이 겹칠 만큼 가까운 선로가 없는 것이고, 안의 None은
/// 다른 선로의 긴 침목에 놓이는 것이다.
fn joining_ties(b: &Batch, d: f64, x: f64) -> Option<Option<[f64; 2]>> {
    let c = &*b.course;
    if !c.line.shared || !c.line.code.starts_with("K1") {
        return None;
    }
    let ties = known_ties(b, d);
    let (all, trunk) = &*ties;
    all[*trunk..].iter().find(|(road, _)| js::abs(road - x) < 1e-6).map(|(_, ties)| *ties)
}
/// 두 선로의 침목이 같은 높이에서 겹치는가. 자리와 높이다.
fn ties_meet(p: [f64; 2], q: [f64; 2]) -> bool {
    const TIE: f64 = 2.47;
    /// 긴 침목을 함께 쓰는 두 선로의 높이 차.
    const LEVEL: f64 = 0.06;
    js::abs(p[0] - q[0]) < TIE && js::abs(p[1] - q[1]) < LEVEL
}
/// 줄기의 선로 `roads`와 침목이 겹칠 만큼 가까운, 옆 노선의 것으로 그리는 선로들의 자리와 높이. 병점 남쪽의 서동탄 가지와 금천구청
/// 남쪽의 광명셔틀이 줄기에서 갈라지는 곳에 있다.
fn joining_roads(c: &Course, d: f64, roads: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let here = other_roads(c).filter(|(_, [from, to])| (*from..=*to).contains(&d)).map(|(i, _)| (i, [axis(c, i, d), rise(c, i, d)]));
    let others: Vec<(usize, [f64; 2])> = here.collect();
    let meets = |(i, road): &&(usize, [f64; 2])| {
        roads.iter().any(|r| ties_meet(*r, *road)) || others.iter().any(|(j, r)| j != i && ties_meet(*r, *road))
    };
    let near: Vec<[f64; 2]> = others.iter().filter(meets).filter(|(i, _)| !super::other_lines::self_drawn(c, *i, d)).map(|(_, road)| *road).collect();
    // 영등포의 구내는 제 모형이 그리고, 옆 노선의 선로를 놓지 않는다(`track_span`).
    let yard = || c.stations.iter().any(|s| s.stop.code == "139" && js::abs(d - s.d) < 475.);
    if near.is_empty() || yard() { vec![] } else { near }
}
/// 선로마다의 자리와 놓을 침목, 앞에서부터 줄기의 선로인 것의 수.
pub(super) type TieGroups = (Vec<(f64, Option<[f64; 2]>)>, usize);
/// `grouped_ties`. 한 토막의 선로들은 같은 거리에 침목을 놓으므로, 거리마다 한 번만 셈해 `b`에 적어 둔다.
fn known_ties(b: &Batch, d: f64) -> Arc<TieGroups> {
    let known = b.ties.borrow().get(&d.to_bits()).cloned();
    known.unwrap_or_else(|| {
        let made = Arc::new(grouped_ties(&b.course, d));
        b.ties.borrow_mut().insert(d.to_bits(), made.clone());
        made
    })
}
/// 이보다 가까운 두 선로는 한데 모인 것이라 침목도 한 벌이다.
const SAME_ROAD: f64 = 0.02;
/// `trunk_ties`와, 그 뒤에 이어 적은 영등포 남쪽의 연결 선로와 측선, `joining_roads`의 것. 줄기의 선로가 앞서므로 긴 침목은 되도록 줄기가 놓는다. 뒤의 수는 줄기의
/// 선로의 수다.
fn grouped_ties(c: &Course, d: f64) -> TieGroups {
    const TIE: f64 = 2.47;
    let (gap, up) = (gap_at(c, d), c.beside(d));
    let lone = lone_road(c.nearest(d));
    let refuge = |axis: Placed, absent: u8| if four_roads(c, d) && lone != Some(absent) { axis(c, d) } else { f64::NAN };
    let [down, other] = trunk_pair(c, d);
    // 구일의 구로 쪽에서는 인천행 완행만 8.8 m 위로 급행 하행을 비껴 넘고, 나머지 셋은 상행 완행의 높이에 있다. 급행에게는 그 완행이
    // 대피선의 자리에 있어, 같은 높이로 보면 급행의 침목이 100 m 가까이 고가의 선로 쪽으로 자갈 밖까지 뻗었다.
    let crossed = c.line.code == "K1" && c.nearest(d).stop.code == "142";
    let level = |x: f64, own: f64| if !crossed { own } else if js::abs(x - down[0]) < 1. { down[1] } else { other[1] };
    let [near, far] = [refuge(siding_at, 2), refuge(far_siding_at, 1)];
    let mut roads = vec![[0., 0.], [gap, up], [near, level(near, 0.)], [far, level(far, up)]];
    for road in [down, other].into_iter().chain(open_roads(c, d).into_iter().flatten()) {
        if !roads.iter().any(|r| js::abs(r[0] - road[0]) <= 0.02) {
            roads.push(road);
        }
    }
    // 줄기를 타는 열차가 제 선로만 놓는 곳에서는 옆 선로의 침목을 줄기가 따로 놓는다.
    let alone = beside_view(c, d).is_some();
    // 한강의 다리에서는 `rails`가 선로마다 제 침목을 놓는다.
    let deck = on_han(c, d);
    let trunk = roads.len();
    // 지도의 선로를 놓는 광명 앞에서는 `mapped_bearer`가 나눈다.
    if !alone && !deck && c.line.shared && c.line.code.starts_with("K1") && !on_map(c, d) {
        // 이 선로들은 `beside_pairs`가 본선의 높이에 놓는다.
        let yard = [calling_road(c, d)].into_iter().chain(yard_links(c, d)).flatten();
        roads.extend(yard.map(|x| [x, open_level(c, d, 2)]));
        roads.extend(joining_roads(c, d, &roads));
    }
    let crossed = crossovers(c, d).iter().any(Option::is_some);
    let mut out: Vec<(f64, Option<[f64; 2]>)> = roads.iter().map(|r| (r[0], None)).collect();
    let mut left: Vec<usize> = (0..roads.len()).filter(|i| !roads[*i][0].is_nan()).collect();
    while !left.is_empty() {
        let first = left.remove(0);
        let (mut group, mut k) = (vec![first], 0);
        while k < group.len() {
            let i = group[k];
            let close = |j: &usize| ties_meet(roads[*j], roads[i]) && !deck && (!alone || i < 4 && *j < 4);
            let (near, rest): (Vec<usize>, Vec<usize>) = left.into_iter().partition(close);
            group.extend(near);
            left = rest;
            k += 1;
        }
        let at = || group.iter().map(|i| roads[*i][0]);
        let (lo, hi) = (js::min_of(at()), js::max_of(at()));
        // 천안 남쪽의 시저스에서는 대피선을 사이에 두고 완행의 두 선로가 한 묶음이 된다. 통째로 하행의 캔트로 기울이면 4 m 옆의 상행에서
        // 침목이 9 cm 높다. 두 선로가 저마다 제 침목을 놓고, 하행의 침목 끝에서 맞댄다.
        let between = js::min(0., gap) - SAME_ROAD..=js::max(0., gap) + SAME_ROAD;
        if crossed && first == 0 && group.contains(&1) && js::abs(gap) >= TIE && at().all(|x| between.contains(&x)) {
            // 보이지 않는 길이만큼 길다고 적어, 함께 놓이는 대피선의 레일을 평평한 침목으로 받친다.
            out[0].1 = Some([0., js::sign(gap) * 1e-6]);
            out[1].1 = Some([gap, js::sign(gap) * TIE - gap]);
            continue;
        }
        // 한데 모인 두 선로는 셈의 꼬리만큼 어긋난다. 그만큼 긴 침목으로 보면 건넘선 쪽으로 뻗지 못한다.
        out[first].1 = Some(match roads[first][0] {
            x if hi - lo <= SAME_ROAD => [x, 0.],
            x if x == hi => [hi, lo - hi],
            _ => [lo, hi - lo],
        });
    }
    (out, trunk)
}
/// 건넘선이나 갈래의 두 레일을 받치는 침목.
enum Ties {
    /// 옆 선로의 침목이 이미 두 레일 밑에 있다.
    Laid,
    /// 이 자리에 있는 선로의 침목이 여기까지 뻗는다: 선로의 자리와 뻗는 거리.
    From([f64; 2]),
    /// 제 침목을 놓는다.
    Own,
}
/// 줄기의 선로에서 `y`만큼 옆에 있는 건넘선을 무엇이 받치는가. 본선의 침목은 2.47 m라, 0.45 m 넘게 벌어지면 바깥 레일이 침목
/// 밖이다. 거기서부터 2.47 m까지는 가장 가까운 선로의 침목이 분기기의 긴 침목이 되고, 그 밖에서는 제 침목을 놓는다. 두 레일은
/// 서로 다른 선로의 침목에 나누어 놓여도 된다. 긴 침목은 옆 침목의 끝에서 멈춘다: 넘으면 같은 높이의 두 벌이 겹친다.
fn ties_under(b: &Batch, d: f64, y: f64) -> Ties {
    const TIE: f64 = 2.47;
    /// 선로의 가운데에서 레일의 가운데까지.
    const RAIL: f64 = 0.751;
    // 침목마다 그것이 시작하는 선로와, 옆 선로까지 이미 뻗은 거리.
    let roads: Vec<[f64; 2]> = trunk_ties(b, d).into_iter().filter_map(|(_, ties)| ties).collect();
    let ends = |[x, long]: &[f64; 2]| [x + js::min(*long, 0.) - TIE / 2., x + js::max(*long, 0.) + TIE / 2.];
    let laid: Vec<[f64; 2]> = roads.iter().map(ends).collect();
    let bare: Vec<f64> = [y - RAIL, y + RAIL].into_iter().filter(|r| !laid.iter().any(|[lo, hi]| lo < r && r < hi)).collect();
    // 레일의 발이 침목 끝에 반만 걸쳐도, 뻗을 침목이 있으면 뻗는다.
    let holds = |x: f64| laid.iter().any(|[lo, hi]| *lo < x && x < *hi);
    let resting = bare.is_empty();
    let bare: Vec<f64> = if resting { [y - RAIL, y + RAIL].into_iter().filter(|r| !holds(r - RAIL_FOOT) || !holds(r + RAIL_FOOT)).collect() } else { bare };
    if bare.is_empty() {
        return Ties::Laid;
    }
    // `x`의 침목이 건넘선 쪽으로, 다음 침목의 앞까지 뻗는 거리. 그 끝에 이미 다른 침목이 겹쳐 있으면 뻗지 않는다.
    let grown = |x: f64| {
        let s = if y > x { 1. } else { -1. };
        let tip = TIE / 2.;
        let others = || {
            laid.iter().zip(&roads).filter(move |(_, r)| r[0] != x).map(move |([lo, hi], _)| if s > 0. { [lo - x, hi - x] } else { [x - hi, x - lo] })
        };
        if others().any(|[near, far]| near < tip && far > tip) {
            return None;
        }
        let end = others().map(|[near, _]| near).filter(|near| *near >= tip).fold((y - x) * s + tip, js::min);
        bare.iter().all(|r| (-tip..=end).contains(&((r - x) * s))).then_some([x, (end - tip) * s])
    };
    let mut free: Vec<f64> = roads.iter().filter(|[x, long]| *long == 0. && js::abs(x - y) < TIE).map(|r| r[0]).collect();
    js::sort_by(&mut free, |p, q| js::abs(p - y) - js::abs(q - y));
    let grown = free.into_iter().filter_map(grown).find(|[_, long]| !resting || js::abs(*long) > 1e-6);
    grown.map_or(if resting { Ties::Laid } else { Ties::Own }, Ties::From)
}
/// 침목 하나의 윗면. 옆 선로의 자갈이 넘지 말아야 할 높이다.
#[derive(Clone, Copy)]
pub(super) struct TieTop {
    /// 침목을 놓는 선로의 자리와 거기서 뻗는 거리.
    pub start: f64,
    pub long: f64,
    /// 그 선로의 높이.
    pub level: f64,
    /// 1 m 옆으로 가며 오르는 높이. 침목은 놓는 선로의 캔트로 통째로 기운다.
    pub slope: f64,
    /// 건넘선의 레일이 묻히지 않게 낮춘 깊이(`lowered_by`).
    pub low: f64,
}
impl TieTop {
    const HALF: f64 = 2.47 / 2.;
    /// 침목의 왼쪽과 오른쪽 끝.
    pub fn ends(&self) -> [f64; 2] {
        [self.start + js::min(self.long, 0.) - Self::HALF, self.start + js::max(self.long, 0.) + Self::HALF]
    }
    /// `x`에서 레일의 높이로부터 잰 윗면. 침목 밖에서는 끝의 높이를 잇는다.
    pub fn at(&self, x: f64) -> f64 {
        /// `ballast.rs`의 콘크리트 침목: 가운데에서 잰 거리와 윗면. 긴 침목은 평평하다.
        const MOULD: &[[f64; 2]; 4] = &[[0.296, -0.193], [0.538, -0.161], [0.993, -0.161], [1.228, -0.179]];
        let q = js::abs(x - self.start);
        let top = if self.long != 0. {
            -0.161
        } else {
            let over = MOULD.windows(2).find(|w| q < w[1][0]);
            over.map_or(MOULD[3][1], |w| w[0][1] + (w[1][1] - w[0][1]) * js::max(0., q - w[0][0]) / (w[1][0] - w[0][0]))
        };
        let [lo, hi] = self.ends();
        top + (js::max(lo, js::min(hi, x)) - self.start) * self.slope - self.low
    }
}
/// `d`에 놓이는 침목들의 윗면. 1호선 줄기에서 침목을 나누어 놓는 곳의 것만 준다.
///
/// `Batch::raised`로 그리는 선로는 캔트 없이 놓이지만, 그 선로를 함께 받치는 긴 침목은 놓는 선로의 캔트로 기운다.
pub(super) fn tie_tops(b: &Batch, d: f64) -> Arc<[TieTop]> {
    let known = b.tie_tops.borrow().get(&d.to_bits()).cloned();
    known.unwrap_or_else(|| {
        let made: Arc<[TieTop]> = every_tie_top(b, d).into();
        b.tie_tops.borrow_mut().insert(d.to_bits(), made.clone());
        made
    })
}
/// 1호선 줄기와 신내의 건넘선에서 선로들이 침목을 나누어 놓는 곳인가. 한강의 다리와 지도의 선로를 놓는 곳, 제 모형이 침목을 놓는 영등포의 구내는 아니다.
fn shares_ties(c: &Course, d: f64) -> bool {
    let yard = || c.stations.iter().any(|s| s.stop.code == "139" && js::abs(d - s.d) < 475.);
    c.line.shared && (c.line.code.starts_with("K1") && !on_han(c, d) && !on_map(c, d) && !yard() || sinnae_crossover(c, d))
}
/// `known_ties`의 선로마다 그 높이와, 1 m 옆으로 가며 오르는 높이.
fn road_lies(b: &Batch, d: f64) -> Vec<[f64; 2]> {
    let c = &*b.course;
    let cant = js::sin(c.frame(d).roll * c.layout_sign(d));
    let up = c.beside(d);
    let open = open_roads(c, d);
    // `beside_pairs`는 급행의 두 선로가 완행과 같은 높이일 때만 들지 않고 그린다.
    let sunk = open.is_some_and(|r| js::max(js::abs(r[0][1]), js::abs(r[1][1])) >= 0.001);
    let ties = known_ties(b, d);
    let (all, trunk) = &*ties;
    let lie = |(i, (x, _)): (usize, &(f64, Option<[f64; 2]>))| match i {
        0 | 2 | 3 => [0., cant],
        1 => [up, if up == 0. { cant } else { 0. }],
        _ if i < *trunk => {
            let known = open.and_then(|r| r.into_iter().enumerate().find(|(_, r)| js::abs(r[0] - x) <= SAME_ROAD));
            let trunk = || trunk_pair(c, d).into_iter().find(|r| js::abs(r[0] - x) <= SAME_ROAD);
            [known.map(|(_, r)| r).or_else(trunk).map_or(0., |r| r[1]), if known.is_some_and(|(k, _)| k < 2 && !sunk) { cant } else { 0. }]
        }
        _ => {
            let mut yard = [calling_road(c, d)].into_iter().chain(yard_links(c, d)).flatten();
            let branch = || other_roads(c).find(|(k, [from, to])| (*from..=*to).contains(&d) && js::abs(axis(c, *k, d) - x) < 1e-6);
            [if yard.any(|y| js::abs(y - x) < 1e-6) { open_level(c, d, 2) } else { branch().map_or(0., |(k, _)| rise(c, k, d)) }, 0.]
        }
    };
    all.iter().enumerate().map(lie).collect()
}
fn every_tie_top(b: &Batch, d: f64) -> Vec<TieTop> {
    let c = &*b.course;
    if !shares_ties(c, d) {
        return vec![];
    }
    let ties = known_ties(b, d);
    let (all, trunk) = &*ties;
    let lies = road_lies(b, d);
    let laid = all.iter().zip(&lies).enumerate().filter_map(|(i, ((_, ties), lie))| Some((i, (*ties)?, *lie)));
    let mut out: Vec<TieTop> = laid.map(|(i, [start, long], [level, slope])| {
        let long = if long == 0. && i < *trunk { crossing_bearer(b, d, start) } else { long };
        let low = lowered_by(b, d, i) - (start - pivot(c, d, all[i].0, start)) * slope;
        TieTop { start, long, level, slope, low }
    }).collect();
    let level = trunk_pair(c, d)[0][1];
    let own = crossovers(c, d).into_iter().flatten().filter(|y| matches!(ties_under(b, d, *y), Ties::Own));
    out.extend(own.map(|start| TieTop { start, long: 0., level, slope: 0., low: 0. }));
    out
}
/// 선로의 가운데에서 레일의 가운데까지.
const RAIL_AT: f64 = 0.751;
/// 레일 발의 너비의 반.
const RAIL_FOOT: f64 = 0.07;
/// 선로 `own`이 놓는 침목이 기우는 축. 침목이 시작하는 선로 `start`이지만, 건넘선이 지나는 곳에서는 놓는 선로다. 놓는 선로가 묶음의
/// 가운데이거나 끝의 선로와 셈의 꼬리만큼 어긋나면 침목이 다른 선로에서 시작해, 천안의 상행에서 제 두 레일이 침목과 4 cm까지
/// 어긋나고 침목이 한 칸마다 4 cm까지 오르내렸다.
fn pivot(c: &Course, d: f64, own: f64, start: f64) -> f64 {
    if crossovers(c, d).iter().any(Option::is_some) { own } else { start }
}
/// `known_ties`의 `i`째 선로가 놓는 침목에 함께 놓인 선로들의 번호. `grouped_ties`의 묶음이고 제 번호가 맨 앞이다.
fn tied_roads(b: &Batch, d: f64, i: usize, lies: &[[f64; 2]]) -> Vec<usize> {
    let ties = known_ties(b, d);
    let all = &ties.0;
    let alone = beside_view(&b.course, d).is_some();
    let at = |j: usize| [all[j].0, lies[j][0]];
    let (mut group, mut k) = (vec![i], 0);
    while k < group.len() {
        let p = group[k];
        let near = (0..all.len()).filter(|j| all[*j].1.is_none() && !all[*j].0.is_nan() && !group.contains(j) && (!alone || p < 4 && *j < 4) && ties_meet(at(*j), at(p)));
        let near: Vec<usize> = near.collect();
        group.extend(near);
        k += 1;
    }
    group
}
/// `d`에서 양 끝이 `lo`와 `hi`인 침목에 놓이는 건넘선의 레일들. 발만 걸친 것도 있다.
fn crossing_rails(b: &Batch, d: f64, lo: f64, hi: f64) -> Vec<f64> {
    let across = crossovers(&b.course, d).into_iter().flatten().filter(|y| !matches!(ties_under(b, d, *y), Ties::Own));
    // 신내에서는 레일이 땅의 궤간에 놓인다(`crossover_roads`).
    let level = sinnae_crossover(&b.course, d);
    let rail = |y: f64, q: f64| if level { askew::beside_on_ground(b, d, y, q) } else { y + q };
    across.flat_map(|y| [rail(y, -RAIL_AT), rail(y, RAIL_AT)]).filter(|x| lo - RAIL_FOOT < *x && *x < hi + RAIL_FOOT).collect()
}
/// 선로 하나의 자리와, 그것을 받치는 침목.
#[derive(Clone, Copy)]
pub(super) struct Buried {
    x: f64,
    /// 그 침목을 놓는 선로의 번호. 같으면 한 침목이다.
    tie: usize,
    /// 그 침목에 건넘선의 레일이 묻히는 깊이.
    deep: f64,
}
/// `known_ties`의 선로마다 침목에 건넘선의 레일이 묻히는 깊이.
///
/// 침목은 놓는 선로의 캔트로 통째로 기울고 건넘선은 기울지 않아, 천안의 남쪽에서 들린 끝에 놓인 레일이 4 cm 묻혔다.
fn buried_roads(b: &Batch, d: f64) -> Arc<[Buried]> {
    /// 침목 윗면에서 레일의 발까지 가운데, 얇은 받침을 두고 남는 몫.
    const SPARE: f64 = 0.008;
    /// 건넘선의 레일이 이보다 가까우면 아직 침목을 놓는 선로의 레일에 붙은 텅레일이다.
    const BLADE: f64 = 0.1;
    if let Some(known) = b.buried.borrow().get(&d.to_bits()) {
        return known.clone();
    }
    let c = &*b.course;
    let ties = known_ties(b, d);
    let (all, trunk) = &*ties;
    let mut out: Vec<Buried> = all.iter().enumerate().map(|(tie, (x, _))| Buried { x: *x, tie, deep: 0. }).collect();
    if crossovers(c, d).iter().any(Option::is_some) && shares_ties(c, d) {
        let lies = road_lies(b, d);
        let flat = trunk_pair(c, d)[0][1];
        for (i, (_, ties)) in all.iter().enumerate() {
            let Some([start, long]) = *ties else { continue };
            let long = if long == 0. && i < *trunk { crossing_bearer(b, d, start) } else { long };
            let [level, slope] = lies[i];
            let group = tied_roads(b, d, i, &lies);
            let main = |x: f64| group.iter().any(|j| js::abs(js::abs(x - all[*j].0) - RAIL_AT) < BLADE);
            let axis = pivot(c, d, all[i].0, start);
            let [lo, hi] = [start + js::min(long, 0.) - TieTop::HALF, start + js::max(long, 0.) + TieTop::HALF];
            let over = crossing_rails(b, d, lo, hi).into_iter().filter(|x| !main(*x)).map(|x| level - flat + (js::max(lo, js::min(hi, x)) - axis) * slope - SPARE);
            // 높이가 다른 선로의 침목에는 건넘선이 놓이지 않는다.
            let deep = if js::abs(level - flat) < 0.06 { over.fold(0., js::max) } else { 0. };
            for &j in &group {
                (out[j].tie, out[j].deep) = (i, deep);
            }
        }
    }
    let made: Arc<[Buried]> = out.into();
    b.buried.borrow_mut().insert(d.to_bits(), made.clone());
    made
}
/// `known_ties`의 `i`째 선로가 놓는 침목을 건넘선 때문에 낮추는 깊이. 침목의 기울기는 그대로 둔다.
///
/// 건넘선의 레일이 묻히는 침목은 그만큼 낮추고, 같은 선로를 받치는 앞뒤의 침목은 하나마다 `STEP`씩 얕아진다. 이웃한 두 침목의 끝이
/// 1 cm 넘게 다르지 않게 하는 몫이고, 실물의 값은 아니다.
fn lowered_by(b: &Batch, d: f64, i: usize) -> f64 {
    const PITCH: f64 = 0.625;
    const STEP: f64 = 0.006;
    /// 앞뒤로 보는 침목의 수. `STEP`을 곱하면 이어지는 가장 큰 깊이다.
    const MOST: i32 = 16;
    /// 침목 하나 사이에 선로가 옆으로 가는 거리보다 넉넉하다.
    const ASIDE: f64 = 0.3;
    let c = &*b.course;
    // 가장 짧은 건넘선도 이 사이보다 길다.
    if [-MOST, -MOST / 2, 0, MOST / 2, MOST].into_iter().all(|k| crossovers(c, d + f64::from(k) * PITCH).iter().all(Option::is_none)) {
        return 0.;
    }
    let number = js::round(d / PITCH);
    let mut rows: Vec<Vec<Buried>> = (-MOST..=MOST).map(|k| buried_roads(b, if k == 0 { d } else { (number + f64::from(k)) * PITCH }).to_vec()).collect();
    // 한 침목을 나눈 선로가 다음 침목에서는 갈라지므로, 바뀌는 것이 없을 때까지 양쪽으로 넘긴다.
    let last = rows.len() - 1;
    let steps: Vec<(usize, usize)> = (0..last).map(|k| (k, k + 1)).chain((0..last).rev().map(|k| (k + 1, k))).collect();
    for _ in 0..MOST {
        let mut moved = false;
        for &(from, to) in &steps {
            for road in rows[from].clone() {
                let deep = road.deep - STEP;
                if deep <= 0. || road.x.is_nan() {
                    continue;
                }
                let near = rows[to].iter().filter(|r| js::abs(r.x - road.x) < ASIDE).min_by(|p, q| js::abs(p.x - road.x).total_cmp(&js::abs(q.x - road.x)));
                let Some(tie) = near.map(|r| r.tie) else { continue };
                for next in rows[to].iter_mut().filter(|r| r.tie == tie && r.deep < deep - 1e-9) {
                    next.deep = deep;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    rows[MOST as usize][i].deep
}
/// 선로 `x`에서 시작하는 침목이 건넘선 때문에 낮아졌는가.
fn lowered(b: &Batch, d: f64, x: f64) -> bool {
    !WEB_LOOK && tie_tops(b, d).iter().any(|t| js::abs(t.start - x) < 1e-6 && js::abs(t.low) > 1e-4)
}
/// `trunk_ties`와 `joining_ties`의 침목 하나를 `d`에 놓는다. `at`은 침목을 나눈 거리로, 토막의 끝에서만 `d`와 다르다.
///
/// 받침은 놓이는 레일마다 그 밑에 놓는다. 뻗은 끝을 선로의 가운데로 보고 놓으면, 옆 침목의 앞에서 멈춘 침목에서 건넘선의 레일과
/// 0.3 m까지 어긋나고 셋이 모인 곳에서는 가운데 선로에 받침이 없었다.
fn group_sleeper(b: &Batch, d: f64, at: f64, [start, long]: [f64; 2], g: f64) {
    /// 레일 머리에서 보통 받침의 윗면까지.
    const FOOT: f64 = 0.149;
    let ties = known_ties(b, at);
    let laid = || ties.0.iter().position(|(_, ties)| ties.is_some_and(|t| js::abs(t[0] - start) < 1e-6));
    let shared = !WEB_LOOK && shares_ties(&b.course, at);
    let Some(i) = shared.then(laid).flatten() else { return line_one_sleeper(b, d, start, long, g) };
    let low = tie_tops(b, at).iter().find(|t| js::abs(t.start - start) < 1e-6).map_or(0., |t| t.low);
    let across = crossing_rails(b, at, start + js::min(long, 0.) - TieTop::HALF, start + js::max(long, 0.) + TieTop::HALF);
    if long == 0. && low == 0. && across.is_empty() {
        return line_one_sleeper(b, d, start, long, g);
    }
    // 들어 올려 그리는 배치에서는 그 높이로부터 잰다.
    let lifted = b.frame(d).y - b.course.frame(d).y;
    let lies = road_lies(b, at);
    let own = tied_roads(b, at, i, &lies).into_iter().flat_map(|j| {
        let (x, [level, cant]) = (ties.0[j].0, lies[j]);
        [-g, g].map(|q| [x + q + 0.155 * cant, level - lifted + q * cant - FOOT])
    });
    let mut feet: Vec<RailFoot> = own.collect();
    let flat = trunk_pair(&b.course, at)[0][1] - lifted - FOOT;
    let packed = !across.is_empty() || js::abs(low) > 1e-4;
    feet.extend(across.into_iter().map(|x| [x, flat]));
    shared_sleeper(b, d, start, long, low, &feet, packed);
}
/// 줄기의 선로 `x`의 침목이 옆의 건넘선을 받치러 뻗는 거리. 건넘선이 이미 옆 침목들에 놓여 뻗을 데가 없어도 0은 아니다: 콘크리트
/// 침목은 가운데가 3 cm 낮아, 0.8~1.6 m 옆을 지나는 건넘선의 자갈이 그 위로 1 cm 솟는다. 길이가 같고 윗면이 평평한 받침이 놓인다.
/// 남영 북쪽의 건넘선은 제 침목을 놓는 배경 선로이고 1.3 cm 높아, 그 자갈의 반너비가 닿는 데까지 그렇다.
fn crossing_bearer(b: &Batch, d: f64, x: f64) -> f64 {
    const TIE: f64 = 2.47;
    /// `leaning_sleeper`가 평평한 받침을 고르는, 보이지 않는 길이.
    const FLAT: f64 = 1e-6;
    let beside = |y: f64| js::abs(y - x) < TIE && match ties_under(b, d, y) {
        Ties::Laid => true,
        // 한 레일은 이 침목에, 다른 레일은 옆 선로에서 뻗은 침목에 놓인다.
        Ties::From(_) => [-RAIL_AT, RAIL_AT].into_iter().any(|q| js::abs(y + q - x) < TIE / 2.),
        Ties::Own => false,
    };
    let carried = |y: f64| if let Ties::From([from, long]) = ties_under(b, d, y) { (js::abs(from - x) < 0.05).then_some(long) } else { None };
    let roads = || crossovers(&b.course, d).into_iter().flatten();
    let crossed = || {
        let reach = super::ballast::beside::HALF + TIE / 2.;
        crate::seoul::map::l1::roads_across_the_mains(&b.course, d).into_iter().any(|y| (0.3..reach).contains(&js::abs(y - x)))
    };
    roads().find_map(carried).unwrap_or_else(|| if roads().any(beside) || crossed() { FLAT } else { 0. })
}
/// 두정 북쪽과 천안, 병점 남쪽의 건넘선과 6호선 신내 앞의 건넘선. 신내의 것은 하행과 같은 높이이고, 두 본선의 사이가 땅에서 배치보다
/// 0.2 m쯤 넓어지는 데를 지나므로 레일과 받침을 땅에서 잰 궤간에 놓는다. 줄기의 완행과 같은 높이에 놓는다. 천안에는 `open_roads`가 없어 `beside_pairs`와 따로 그린다.
/// 전선은 아직 없다: 문형이 그 선을 잡지 않아 공중에 뜬다.
fn crossover_roads(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let here = crossovers(c, mid);
    if here.iter().all(Option::is_none) {
        return;
    }
    let (from, to) = (a + 1e-6, z - 1e-6);
    let sinnae = sinnae_crossover(c, mid);
    let sleeper = if sinnae { askew::true_sleeper } else { askew::sleeper };
    b.raised((BESIDE, |c, _, d| trunk_pair(c, d)[0][1]), || {
        for (which, middle) in here.into_iter().enumerate() {
            let Some(middle) = middle else { continue };
            // 상행의 토막은 줄기의 끝을 몇 m 넘기도 한다. 거기서는 끝의 자리를 그대로 잇는다.
            let axis = |d: f64| {
                let d = js::max(from, js::min(to, d));
                js::through(0., 50., 1.).find_map(|i| crossovers(c, d + (mid - d) * i / 50.)[which]).unwrap_or(middle)
            };
            TrackBeds::new(b, a, z, 1., &axis).lay(&axis, |x| *x);
            for q in [-0.751, 0.751] {
                leaning_rail(b, a, z, q, &axis, sinnae);
            }
            interval(a, z, 0.625, &mut |d, _| {
                if matches!(ties_under(b, js::max(from, js::min(to, d)), axis(d)), Ties::Own) {
                    sleeper(b, a, z, d, &axis, 0.751);
                }
            }, 0.);
        }
    });
}
/// Ballast between the two mains, and the shoulders, cable troughs and fences outside of them,
/// where they have left the level of the local roads and run on a bed of their own.
/// `walled`: between the walls of a ramp. `narrow`: with no room for a trough and a fence.
fn mains_edges(b: &Batch, a: f64, z: f64, roads: &dyn Fn(f64) -> [f64; 4], walled: &dyn Fn(f64) -> bool, narrow: &dyn Fn(f64) -> bool) {
    let c = &*b.course;
    let n = js::max(1., js::ceil((z - a) / 8.));
    for i in js::range(0., n) {
        let (u, v) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        let d = (u + v) / 2.;
        let pair = |d: f64| {
            let [_, _, p, q] = roads(d);
            [js::min(p, q), js::max(p, q)]
        };
        let axis = |d: f64| (pair(d)[0] + pair(d)[1]) / 2.;
        let half = |d: f64| (pair(d)[1] - pair(d)[0]) / 2.;
        let fill = Sweep { shift: Some(&axis), stretch: Some(&half), ..Sweep::default() };
        b.sweep_with(ballast(&b.kit), u, v, &[P(-1., -0.46), P(1., -0.46)], 0xb9b2a4, 1.48, 2., fill);
        if walled(d) {
            continue;
        }
        let level = open_roads(c, d).map_or(0., |r| r[2][1]);
        for (side, k) in [(-1., 0), (1., 1)] {
            let edge = |d: f64| pair(d)[k];
            // The next road on this side leaves no room, or shares the bed.
            let own = [[0., 0.], [gap_at(c, d), c.beside(d)]];
            // 급행이 짓는 장면에서는 완행의 두 선로가 제 선로가 아니다.
            let others = own.into_iter().chain(trunk_pair(c, d)).chain(open_roads(c, d).into_iter().flat_map(|r| [r[0], r[1]]));
            let others: Vec<f64> = others.filter(|[_, up]| js::abs(up - level) < 4.).map(|[x, _]| (x - edge(d)) * side).collect();
            // A crossover or the shuttle leaves the mains through the fence, anywhere on this piece.
            let through = |d: f64| joins_beside(c, d).into_iter().chain(shuttle_axes(c, d)).chain(calling_road(c, d)).chain(yard_links(c, d).into_iter().flatten()).map(move |x| [d, x]);
            // So does a branch that parts from them, like the one of Seodongtan.
            let parting = neighbour_roads(c, u, v);
            let parting = parting.iter().flat_map(|r| [u, d, v].map(|d| (d, r))).filter(|(d, r)| (r.a..=r.z).contains(d));
            let parting = parting.filter(|(d, r)| js::abs(r.rise(c, *d) - level) < 4.).map(|(d, r)| [d, r.axis(c, d)]);
            let crossing = [u, d, v].into_iter().flat_map(through).chain(parting).map(|[d, x]| (x - edge(d)) * side);
            // Roads of other lines run in beside the mains: the up road of the Gyeongchun Line does so east of
            // Cheongnyangni.
            let beside = |d: f64| {
                let near = neighbour_roads(c, d - 0.1, d + 0.1).into_iter().filter(move |r| js::abs(r.rise(c, d) - level) < 4.);
                near.map(move |r| [d, r.axis(c, d)]).chain([siding_at(c, d), far_siding_at(c, d)].map(|x| [d, x]))
            };
            // 남영 북쪽의 배경 선로도 울타리를 지나간다.
            let bay = [u, d, v].into_iter().flat_map(|d| crate::seoul::map::l1::bay_roads(c, d).into_iter().map(move |x| [d, x])).map(|[d, x]| (x - edge(d)) * side);
            let beside = [u + 0.1, d, v - 0.1].into_iter().filter(|_| c.line.shared).flat_map(beside).map(|[d, x]| (x - edge(d)) * side);
            let room = others.into_iter().chain(crossing).chain(bay).chain(beside).filter(|x| *x > 0.5).fold(f64::INFINITY, js::min);
            if room < 6. {
                continue;
            }
            let along = || Sweep { shift: Some(&edge), ..Sweep::default() };
            let gravel = [P3(1.72, -0.31, 0.55), P(2.53, -0.44), P(3.06, -0.48), P3(4.8, -1.64, 0.56)];
            let gravel = if narrow(d) || room < 11. { &gravel[..2] } else { &gravel[..] };
            let (stone, tone) = shoulder_stone(&b.kit, 0x988b75);
            b.sweep_with(stone, u, v, &sided(side, gravel), tone, 2.15, 2.5, along());
            if gravel.len() < 4 {
                continue;
            }
            let q = side * 2.69;
            let trough = [P(q - 0.22, -0.42), P(q - 0.22, -0.19), P(q + 0.22, -0.19), P(q + 0.22, -0.42)];
            b.sweep_with(Mat::CEMENT, u, v, &trough, 0xb5afa1, 1., 2., along());
            interval(u, v, 1.54, &mut |d, _| b.box_(Mat::BASE, d, edge(d) + q, -0.18, 0.44, 0.025, 0.021, 0x413e36), 0.);
            let x = side * FENCE;
            // 지도의 측선이 지나가는 데는 비운다.
            let open = if WEB_LOOK { vec![(u, v)] } else { off_sidings(c, u, v, &|d| edge(d) + x) };
            for (u, v) in open {
                interval(u, v, 3.2, &mut |d, _| b.box_(Mat::STEEL, d, edge(d) + x, -0.52, 0.07, 2.11, 0.07, 0x767971), 0.);
                for y in [-0.44, 0.03, 0.48] {
                    b.sweep_with(Mat::STEEL, u, v, &[P(x, y - 0.019), P(x, y + 0.019), P(x + 0.032, y + 0.019)], 0x888782, 1., 2., along());
                }
            }
        }
    }
}
fn han_banks(b: &Batch, a: f64, z: f64, least: Axis, most: Axis) {
    let c = &*b.course;
    let h = c.track.han.as_ref().unwrap();
    let dir = c.dir;
    let north = |d: f64| (h.north - d) * dir;
    let south = |d: f64| (d - h.south) * dir;
    let west = |d: f64| if dir == 1. { most(d) } else { least(d) };
    let mid = (a + z) / 2.;
    let seed = random(js::floor(a * 73.));
    if north(mid) > 184. && north(mid) < 534. {
        let wall = |d: f64| west(d) + 4.6 * dir;
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(-0.12, -0.86), P(-0.12, 3.07), P(0.12, 3.07), P(0.12, -0.86)],
            0xc1b9a3,
            3.,
            2.,
            Sweep { shift: Some(&wall), ..Sweep::default() },
        );
        for i in (0..9).map(f64::from) {
            let y = 0.13 + 0.35 * i;
            b.sweep_with(
                Mat::PAINT,
                a,
                z,
                &[P(-0.13, y), P(0.13, y), P(0.13, y + 0.048), P(-0.13, y + 0.048)],
                if i == 2. { 0x89524b } else { 0x88857a },
                1.,
                2.,
                Sweep { shift: Some(&wall), ..Sweep::default() },
            );
        }
        interval(a, z, 3.7, &mut |d, _| b.box_(Mat::STEEL, d, wall(d), 1.39, 0.33, 3.53, 0.13, 0x797c76), 0.);
    }
    // The mapped Ichon-ro and Noryangjin-ro 17-gil overpasses, their
    // approaches and their traffic share one deck in seoul-roads.ts.
    let verge = north(mid) >= 0. && north(mid) < 550. || south(mid) >= 0. && south(mid) < 463.;
    if !verge {
        return;
    }
    let duct = |_: f64| -2.24;
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(-0.19, -0.56), P(-0.19, -0.24), P(0.19, -0.24), P(0.19, -0.56)],
        0xb3ab9b,
        1.32,
        2.,
        Sweep { shift: Some(&duct), ..Sweep::default() },
    );
    interval(a, z, 1.32, &mut |d, _| b.box_(Mat::RUBBER, d, -2.24, -0.235, 0.38, 0.014, 0.021, 0x514d42), 0.);
    for s in [-1., 1.] {
        let edge = |d: f64| if s < 0. { least(d) } else { most(d) };
        interval(
            a,
            z,
            1.71,
            &mut |d, _| {
                let q = edge(d) + s * 2.52;
                for _ in 0..6 {
                    // 콘크리트 벽 아래의 풀. 두꺼운 판이 아니라 다른 선로 옆과 같은 다발이다.
                    let high = 0.07 + seed.next() * 0.42;
                    grass_clump(b, d + seed.next(), q + s * seed.next(), -0.61, high, &seed);
                }
            },
            0.,
        );
    }
}

// At Cheongdam only daylight and cable trays change at the end of the
// road deck. The same catenary continues over the exposed approach.
fn metro_viaduct(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let code = c.line.code.as_str();
    let mid = (a + z) * 0.5;
    let covered = covered_cheongdam(c, mid);
    let dongjak = code == "K4";
    let jamsil = code == "K2" && c.frame(mid).x > 0.;
    // 지도의 간격은 토막 안에서도 바뀐다. 상판과 난간이 거리마다 그 간격을 따른다.
    let own = gap_at(c, mid);
    let gap = |d: f64| if c.line.shared { gap_at(c, d) } else { own };
    let centre = |d: f64| gap(d) / 2.;
    let half = own / 2.;
    let blue = if dongjak { 0x426f90 } else { 0x696d69 };
    let edge = 2.61;
    // Outside its truss Dongho has an orange railing on the two side walls,
    // and the steel rails stay between the trusses.
    let truss = dongho_truss_reach(c);
    let (from, to) = truss.map_or((a, z), |[u, v]| (js::max(a, u), js::min(z, v)));
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(-half - edge, -1.71), P(-half - edge, -0.43), P(half + edge, -0.43), P(half + edge, -1.71)],
        if covered { 0x676763 } else { 0x90887c },
        2.5,
        3.2,
        Sweep { shift: Some(&centre), stretch: Some(&|d| (centre(d) + edge) / (half + edge)), ..Sweep::default() },
    );
    for side in [-1., 1.] {
        let track = |d: f64| if side < 0. { 0. } else { gap(d) };
        let along = || Sweep { shift: Some(&track), ..Sweep::default() };
        let x = side * edge;
        let walk = x - side * 0.42;
        b.sweep_with(
            Mat::CEMENT,
            a,
            z,
            &[P(walk - 0.41, -0.48), P(walk - 0.41, 0.06), P(walk + 0.41, 0.06), P(walk + 0.41, -0.48)],
            if covered { 0x75746d } else { 0xada9a2 },
            1.4,
            3.2,
            along(),
        );
        interval(a, z, 1.6, &mut |d, _| b.box_(Mat::RUBBER, d, track(d) + walk, 0.058, 0.81, 0.01, 0.025, 0x403d32), 0.);
        let acoustic = !jamsil && dangsan_wall(b, a, z, side, &track);
        let open = if code != "K2" || acoustic {
            None
        } else if !jamsil {
            Some(&DANGSAN_RAIL)
        } else if side * c.layout_sign(mid) * c.dir > 0. {
            Some(&JAMSIL_RAIL)
        } else {
            Some(&JAMSIL_PALES)
        };
        let sidewall = match open {
            _ if acoustic => 0.28,
            Some(rail) => js::max(-0.2, rail.from),
            None if code == "K7" => 0.61,
            None if dongjak => 0.44,
            None => 0.82,
        };
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(x - 0.084, -0.58), P(x - 0.084, sidewall), P(x + 0.084, sidewall), P(x + 0.084, -0.58)],
            open.map_or(blue, |rail| rail.color),
            1.37,
            3.2,
            along(),
        );
        if let Some(rail) = open {
            pickets(b, a, z, &|d| track(d) + x, rail);
        }
        if let Some([u, v]) = truss {
            for (p, q) in [(a, js::min(z, u)), (js::max(a, v), z)] {
                if q > p {
                    pickets(b, p, q, &|d| track(d) + x, &DONGHO_RAIL);
                }
            }
        }
        for y in if acoustic || open.is_some() || to <= from { vec![] } else { vec![sidewall + 0.1, sidewall + 0.36] } {
            b.sweep_with(
                Mat::STEEL,
                from,
                to,
                &[P(x - 0.027, y - 0.022), P(x - 0.027, y + 0.027), P(x + 0.027, y + 0.027), P(x + 0.027, y - 0.022)],
                0x848c8b,
                1.,
                3.2,
                along(),
            );
        }
        if !acoustic && open.is_none() && to > from {
            interval(from, to, 2.56, &mut |d, _| b.box_(Mat::STEEL, d, track(d) + x, sidewall + 0.18, 0.067, 0.44, 0.065, 0x6f7a7b), 0.);
        }
        if covered {
            for i in (0..4).map(f64::from) {
                let q = x - 0.15 * side;
                let y = 0.18 + i * 0.089;
                b.sweep_with(
                    Mat::RUBBER,
                    a,
                    z,
                    &[P(q - 0.04, y - 0.03), P(q - 0.04, y + 0.03), P(q + 0.04, y + 0.03), P(q + 0.04, y - 0.03)],
                    0x303534,
                    1.,
                    3.2,
                    along(),
                );
            }
        }
        for rail in [-1., 1.] {
            let u = rail * 0.498;
            b.sweep_with(
                Mat::GRIME,
                a,
                z,
                &[P(u - 0.045, -0.17), P(u - 0.045, -0.052), P(u + 0.045, -0.052), P(u + 0.045, -0.17)],
                0x714835,
                0.81,
                2.4,
                along(),
            );
        }
    }
    supports_on(c, a, z, |d, _| support(b, d, &[0., gap(d)], -2.47, gap(d) + 2.47));
}

#[cfg(test)]
pub mod tests {
    
    use super::*;

    /// 긴 침목이 뻗는 곳에는 장면이 그리는 옆 선로가 있다. 셋째 선로만 있는 역의 반대쪽 본선에는 뻗지 않는다.
    #[test]
    fn long_sleepers_reach_a_road_that_is_drawn() {
        use crate::seoul::network::{Database, departure};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let (mut stations, mut seen) = (0, 0);
        for key in ["K1", "K1S", "K1D", "K3", "K5", "K6", "K7"] {
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&db, key, 0, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for st in c.stations.iter().filter(|s| lone_road(s).is_some()) {
                    stations += 1;
                    for d in js::through(st.d - 600., st.d + 600., 2.).filter(|d| c.nearest(*d).index == st.index && !on_map(&c, *d) && four_roads(&c, *d)) {
                        for second in [false, true] {
                            let reach = shared_bearer(&c, d, 0, second);
                            if js::abs(reach) < 0.05 || js::abs(reach) >= 2.47 {
                                continue;
                            }
                            seen += 1;
                            let x = if second { gap_at(&c, d) } else { 0. } + reach;
                            let near = side_roads(&c, d).any(|q| js::abs(q - x) < 0.01);
                            assert!(near, "{key} {dir} {} {:+.0} m: {second} {reach:.2}", st.stop.name, d - st.d);
                        }
                    }
                }
            }
        }
        // 분기기의 긴 침목 자체는 남아 있어야 한다.
        assert!(stations > 0 && seen > 0, "{stations} {seen}");
    }
    /// The fence of the bank gives way to the platform of road 2 at Anyang and stands past its end.
    #[test]
    fn no_fence_in_the_mainline_platform_at_anyang() {
        use crate::seoul::network::{Database, departure};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let i = db.route("K1S").stops.iter().position(|s| s.name == "안양").unwrap();
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, "K1S", i, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let at = c.stations.iter().find(|s| s.i == i).unwrap().d;
            let mut inside = 0;
            for side in [-1., 1.] {
                let x = |d: f64| outer_axis(&c, d, side) + side * FENCE;
                let on = |d: f64| {
                    let p = c.place(d, x(d) * c.layout_sign(d), 0.);
                    on_mainline_island(p.x, p.z, 0.)
                };
                let (a, z) = (at - 420., at + 420.);
                let left = off_sidings(&c, a, z, &x);
                for d in js::upto(a, z, 1.).filter(|d| on(*d)) {
                    inside += 1;
                    assert!(!left.iter().any(|(u, v)| d > *u && d < *v), "{dir} {side}: {:.0}", d - at);
                }
                assert!(left.iter().any(|(u, _)| *u == a) && left.iter().any(|(_, v)| (v - z).abs() < 0.01), "{dir} {side}: {left:?}");
            }
            assert!(inside > 150, "{dir}: {inside}");
        }
    }

    #[test]
    fn geumjeong_boards_by_direction() {
        use crate::seoul::network::{Database, departure};
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        for key in ["K4", "K1S", "K1D"] {
            let i = db.route(key).stops.iter().position(|s| s.name == "금정").unwrap();
            let outer = key == "K4";
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&db, key, i, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|s| s.i == i).unwrap();
                let faces = if outer { ["4", "1"] } else { ["3", "2"] };
                assert_eq!(st.platform.as_deref(), Some(faces[usize::from(dir < 0.)]));
                assert_eq!(c.layout_sign(st.d), 1.);
                assert_eq!(c.door_side(st), if outer { 1. } else { -1. });
                let gap = gap_at(&c, st.d);
                // 한 지도의 4호선은 두 섬이 1호선과의 사이만큼 넓다(`own_gap`).
                let wide = if outer && c.line.shared { 13.9 + 2. * (8.04 + 2. * st.edge) } else if outer { 35.492 } else { 13.9 };
                assert!((gap - wide).abs() < 1e-6, "{key} {dir}: {gap} {wide}");
                for side in [1., -1.] {
                    if c.line.shared {
                        // 승강장을 벗어나면 두 노선 모두 지도에서 잰 간격을 따른다. 승강장 옆에서만 나란하다.
                        let beside = gap_at(&c, st.d + side * st.half);
                        assert!((beside - gap).abs() < if outer { 0.05 } else { 0.1 }, "{key} {dir} {side}: {beside} {gap}");
                        continue;
                    }
                    assert_eq!(gap_at(&c, st.d + side * 135.), gap);
                    let end = st.d + side * 460.;
                    assert!((gap_at(&c, end) - spacing(&c, end)).abs() < 1e-6, "{key} {dir} {side}");
                }
            }
        }
    }

}
