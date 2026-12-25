//! The signs of one platform (src/scene/signs.ts).
//!
//! Every line of the Seoul network has a code starting with `K`, so the
//! drawings the web keeps for the Tokyo lines are not here.
use super::campaigns::{DESIGNS, campaigns, design};
use super::geometry::Batch;
use super::korean_signs::{
    address, among, discs, hue, is_korail, korean_signs, ky_face, plain_face, poster, pylons, same, sign_operator, suin_gate, station_font, Agency, KoreanSigns, NAMWIRYE_READING,
};
use super::board::FarBoard;
use super::nine_signs::{GATE_BOX, GATE_NOTICE, IslandSigns, NineSigns, gate_box, gate_notice, network, nine_signs, verse};
use super::platform_finish::{door_finish, second_phase};
use super::sign_readings::{reading, readings};
use super::platform_access::below_concourse;
use super::stations::houses::station_house;
use super::stations::line34_boards::{hub_board, paint_hub_board};
use super::stations::line34_props::blue_strips;
use super::stations::platform_charts::{self, Charts, GUIDE, NETWORK, SCREEN, SOS};
use super::station_plaques::{airport_diagram, column_plaque, spread, station_plaque, Panel};
use super::stop_guide::{stop_display, stop_guide_state, stop_plate, StopGuideState};
use crate::canvas::canvas_map;
use crate::canvas::{css, hex, Align, Baseline, Font, Ink, Outline, Pen, Stack};
use crate::course::{Course, Platform};
use crate::identity::{display_line, draw_mark, draw_operator};
use crate::js;
use crate::lines::{main_code, Line, Network, Stop};
use crate::material::{mat, Side, Surfaces};
use crate::operators::{self, Operator, Slot};
use crate::seoul::ko::sign_text;
use crate::scene::lane_station::lane_at;
use crate::texture::Texture;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

pub use super::nine_signs::{Painter, SignKey};
use crate::seoul::line1_boards::{Board, Line1Boards, line1_boards, name_blades, roof_names};
#[path = "geumjeong_signs.rs"]
mod geumjeong_signs;
pub use geumjeong_signs::GeumjeongSign;
/// One drawing of the queue. Its key is in use from the start; the picture
/// follows when `paint` is called, on any thread.
pub struct Sheet {
    pub key: SignKey,
    name: String,
    pub width: usize,
    pub height: usize,
    pub brightness: f64,
    /// 0.48 where the silhouette is drawn on a clear canvas.
    pub alpha_test: f64,
    /// Lettering without a ground, laid over the lintel of the doors.
    pub clear: bool,
    draw: Painter,
    /// Stations share the advertisements.
    poster: Option<usize>,
}
static POSTERS: [OnceLock<Texture>; DESIGNS] = [const { OnceLock::new() }; DESIGNS];
impl Sheet {
    pub fn draw(&self, p: &Pen) {
        (self.draw)(p)
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn paint(&self, kit: &Surfaces) -> SignKey {
        self.register(kit, self.picture());
        self.key
    }
    fn picture(&self) -> Texture {
        let paint = || canvas_map(self.width as f64, self.height as f64, |p, _, _| self.draw(p));
        match self.poster {
            // The pixels are shared, the texture is the station's own.
            Some(i) => POSTERS[i].get_or_init(paint).copy(),
            None => paint(),
        }
    }
    fn register(&self, kit: &Surfaces, map: Texture) {
        kit.sign(&self.name, &Arc::new(map), self.brightness);
        // The reverse of a passenger-facing sign must not show through
        // the screen doors. Two-sided frames have a separate face per side.
        kit.edit(self.key, false, |m| {
            m.side = Side::Front;
            m.alpha_test = self.alpha_test;
            if self.clear {
                m.transparent = true;
                m.depth_write = false;
            }
        });
    }
}
/// Paints the sheets on a few threads at once. The materials are still made in
/// the order of the list, which settles the order of their draws.
pub fn paint_all(kit: &Surfaces, sheets: &[Sheet]) {
    paint(kit, &sheets.iter().collect::<Vec<_>>());
}
/// Paints only the sheets that hang somewhere in these batches. The web paints
/// every sheet of a station, also the route map (the dearest) where no wall
/// carries one. Call it before `Batch::finish`, which looks the
/// materials up.
pub fn paint_shown(kit: &Surfaces, sheets: &[Sheet], batches: &[&Batch]) {
    paint(kit, &sheets.iter().filter(|s| batches.iter().any(|b| b.uses(s.key))).collect::<Vec<_>>());
}
fn paint(kit: &Surfaces, sheets: &[&Sheet]) {
    let next = AtomicUsize::new(0);
    let pictures: Vec<OnceLock<Texture>> = sheets.iter().map(|_| OnceLock::new()).collect();
    let work = || {
        while let Some((sheet, picture)) = {
            let i = next.fetch_add(1, Ordering::Relaxed);
            sheets.get(i).zip(pictures.get(i))
        } {
            let _ = picture.set(sheet.picture());
        }
    };
    let helpers = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4) - 1;
    std::thread::scope(|s| {
        for _ in 0..helpers.min(sheets.len().saturating_sub(1)) {
            s.spawn(work);
        }
        work();
    });
    for (sheet, picture) in sheets.iter().zip(pictures) {
        sheet.register(kit, picture.into_inner().unwrap());
    }
}

/// Decals bonded to the glass at City Hall.
#[derive(Clone, Copy, Debug)]
pub struct CityGlass {
    pub name: SignKey,
    pub gap: SignKey,
}
/// Hanging boards of Line 1 on the surface. The first of each pair points left
/// and the second right, as seen by the reader.
#[derive(Clone, Copy, Debug)]
pub struct GuideBoards {
    /// The two boards over an island meet in one.
    pub joined: bool,
    pub near: [SignKey; 2],
    pub far: Option<[SignKey; 2]>,
    pub opposite: Option<[SignKey; 2]>,
    /// Over the platform of the trains back, on a course without a lane.
    pub back: Option<[SignKey; 2]>,
}
/// `platform`, `boards` and `led` of the trains on the lane beside the reference
/// course, and the `led` of the trains on that course.
#[derive(Clone, Copy, Debug)]
struct Across {
    platform: SignKey,
    boards: Option<GuideBoards>,
    hubs: Option<[SignKey; 2]>,
    led: SignKey,
    near_led: SignKey,
    pole: SignKey,
}
/// Boards that name the hubs ahead on Lines 3 and 4.
#[derive(Clone, Copy, Debug)]
pub struct Hubs {
    /// The train is on the left on the first and on the right on the second, as
    /// seen by the reader.
    pub near: [SignKey; 2],
    pub far: Option<[SignKey; 2]>,
}
/// A copy with some keys replaced shares the sheets of the first.
#[derive(Clone)]
pub struct Signs {
    pub name: SignKey,
    opposite: SignKey,
    /// Both names again on the face towards the middle of a paired island. So do
    /// the two edges of an island between a main and a refuge track (353), and
    /// the backs of boards over the middle of a side platform.
    inward: Option<[SignKey; 2]>,
    pub plaque: Option<Arc<Panel>>,
    pub column: Option<Arc<Panel>>,
    pub city_glass: Option<CityGlass>,
    pub exterior: SignKey,
    /// Board over the street stairs.
    pub entrance: SignKey,
    /// Upright name in the forecourt of the Suin section.
    pub pylon: Option<SignKey>,
    /// Round plates between the tracks, for the previous and the next stop.
    pub disc: Option<[SignKey; 2]>,
    pub lift_name: Option<SignKey>,
    pub geumjeong: Option<[GeumjeongSign; 4]>,
    pub geumjeong_sos: Option<SignKey>,
    pub dangsan_transfer: Option<SignKey>,
    pub warning: Option<SignKey>,
    /// Notice on the screen doors.
    pub caution: Option<SignKey>,
    pub store: Option<SignKey>,
    pub mall: Option<SignKey>,
    pub ads: [SignKey; 4],
    pub tower_ad: Option<SignKey>,
    pub gangnam_guide: Option<SignKey>,
    /// Board over the stairs down to another line.
    pub transfer_down: Option<SignKey>,
    /// Route map between the doors.
    pub network_map: Option<SignKey>,
    /// Sheets, boards and displays on the platforms of Lines 5 and 6.
    pub charts: Option<Charts>,
    /// Verse on the glass, and a notice with its lit box, on Line 9.
    pub poem: Option<SignKey>,
    pub gate_ad: Option<[SignKey; 2]>,
    pub boards: Option<GuideBoards>,
    /// Name board on the roof of the hall, and the one over its doors.
    pub roof_name: Option<SignKey>,
    pub line1_entrance: Option<SignKey>,
    pub pole: SignKey,
    pub far_pole: SignKey,
    /// Blue name strip on the columns of the Gyeongui-Jungang and Gyeongchun lines.
    pub upright: Option<SignKey>,
    pub platform: SignKey,
    pub far_platform: Option<SignKey>,
    /// The other platform of the maglev names the other end of the line.
    pub back_platform: Option<SignKey>,
    pub far_back_platform: Option<SignKey>,
    /// Boards of Lines 3 and 4, on the side of the train and over the track beyond.
    pub hubs: Option<Hubs>,
    /// The boards of the far side, where both directions share the station.
    across: Option<Across>,
    pub hangang: Option<SignKey>,
    pub far_hangang: Option<SignKey>,
    pub exit: SignKey,
    pub far_exit: SignKey,
    pub waiting: Option<SignKey>,
    pub daiso: Option<SignKey>,
    pub office: Option<SignKey>,
    pub yongsan_transfer: Option<SignKey>,
    pub map: SignKey,
    pub led: SignKey,
    /// Indicator above the platform of the other track.
    pub far_led: Option<SignKey>,
    pub stop: SignKey,
    pub indicator: Option<SignKey>,
    pub car: SignKey,
    pub operator: SignKey,
    pub header: SignKey,
    pub far_header: SignKey,
    /// Both strips again for the doors behind a refuge track.
    pub refuge_headers: Option<[SignKey; 2]>,
    /// Line diagram over the doors of the U Line.
    pub head_map: Option<SignKey>,
    /// Four boards on the surface platforms of the Gyeonggang line.
    pub wayfinding: Option<[SignKey; 4]>,
    /// Screens over the doors of the later phases of Line 9.
    pub nine_screen: Option<SignKey>,
    pub nine_far_screen: Option<SignKey>,
    /// Boarding guides of Line 9 round island columns: the express track on the left or on the right.
    pub nine_grades: Option<[SignKey; 2]>,
    // Both islands of Line 9, where local and express trains stop apart.
    pub nine_local_name: Option<SignKey>,
    pub nine_express_name: Option<SignKey>,
    pub nine_far_local_name: Option<SignKey>,
    pub nine_far_express_name: Option<SignKey>,
    pub nine_local_header: Option<SignKey>,
    pub nine_express_header: Option<SignKey>,
    pub nine_far_local_header: Option<SignKey>,
    pub nine_far_express_header: Option<SignKey>,
    pub nine_local_platform: Option<SignKey>,
    pub nine_express_platform: Option<SignKey>,
    pub nine_far_local_platform: Option<SignKey>,
    pub nine_far_express_platform: Option<SignKey>,
    pub nine_local_band: Option<SignKey>,
    pub nine_express_band: Option<SignKey>,
    pub korail: bool,
    /// The names over the doors are printed on the lintel itself.
    pub flush_header: bool,
    guide: Guide,
    keys: Vec<SignKey>,
    kit: Arc<Surfaces>,
}
/// The stop position display and what it shows.
#[derive(Clone)]
struct Guide {
    at: f64,
    entrance: f64,
    flash_error: bool,
    bar: bool,
    calls: bool,
    shown: Option<StopGuideState>,
}
const GUIDE_SIZE: (usize, usize) = (320, 248);
impl Signs {
    /// On the other track both the traveller and the board normal reverse.
    /// The stations stay in geographical order, with the arrow at the new head.
    pub fn name_for(&self, other: bool) -> SignKey {
        if other {
            self.opposite
        } else {
            self.name
        }
    }
    /// Both faces of a paired island serve one direction, so the arrow turns
    /// over on the face towards the middle.
    pub fn name_inside(&self, other: bool, inner: bool) -> SignKey {
        self.inward.filter(|_| inner).map_or_else(|| self.name_for(other), |keys| keys[usize::from(other)])
    }
    /// Redraws the stop position display when its reading changes.
    pub fn update_guide(&mut self, position: f64, open: f64, elapsed: f64) -> bool {
        let g = &mut self.guide;
        let Some(key) = self.indicator.filter(|_| g.calls) else { return false };
        let state = stop_guide_state(position - g.at, open, elapsed, g.flash_error, g.entrance);
        if state == g.shown || !self.kit.has(key) {
            return false;
        }
        let map = Arc::new(canvas_map(GUIDE_SIZE.0 as f64, GUIDE_SIZE.1 as f64, |p, w, h| stop_display(p, w, h, state.as_ref(), g.bar)));
        self.kit.edit(key, false, |m| m.map = Some(map));
        g.shown = state;
        true
    }
    /// Whether the platforms of both directions have their own boards.
    pub fn both(&self) -> bool {
        self.across.is_some()
    }
    /// The board over a platform. `near`: that of the reference course.
    pub fn boarding(&self, near: bool) -> SignKey {
        self.across.filter(|_| !near).map_or(self.platform, |a| a.platform)
    }
    /// The same where the trains back may have no lane.
    pub fn board_over(&self, near: bool) -> SignKey {
        self.far_platform.filter(|_| !near && !self.both()).unwrap_or(self.boarding(near))
    }
    pub fn guide_over(&self, near: bool) -> Option<GuideBoards> {
        if near || self.both() {
            return self.boarding_guide(near).copied();
        }
        let boards = self.boards?;
        boards.back.map(|near| GuideBoards { near, far: None, opposite: None, ..boards })
    }
    pub fn boarding_guide(&self, near: bool) -> Option<&GuideBoards> {
        self.across.as_ref().filter(|_| !near).map_or(self.boards.as_ref(), |a| a.boards.as_ref())
    }
    /// The interchange names over a platform, with the train on the left and right.
    pub fn hubs_at(&self, near: bool) -> Option<[SignKey; 2]> {
        match &self.across {
            Some(across) if !near => across.hubs,
            _ if near => self.hubs.map(|h| h.near),
            _ => self.hubs.and_then(|h| h.far),
        }
    }
    /// The name sheet on the columns, as the passengers of that side read it.
    pub fn pole_at(&self, near: bool) -> SignKey {
        if near { self.pole } else { self.across.map_or(self.far_pole, |a| a.pole) }
    }
    /// The departures over a platform. Only `led`, of the player's train, is live.
    pub fn led_at(&self, near: bool) -> SignKey {
        self.across.map_or(self.led, |a| if near { a.near_led } else { a.led })
    }
    /// Hang the boards of the trains on the lane as well.
    pub fn add_lane(&mut self, lane: &Self) {
        let hubs = lane.hubs.map(|h| h.near);
        self.across = Some(Across { platform: lane.platform, boards: lane.boards, hubs, led: lane.led, near_led: self.led, pole: lane.pole });
        self.keys.extend(&lane.keys);
    }
    /// Take what the train on a lane needs from the signs of its own course.
    pub fn board_lane(&mut self, own: &Self) {
        self.add_lane(own);
        (self.stop, self.indicator, self.guide, self.led) = (own.stop, own.indicator, own.guide.clone(), own.led);
    }
    /// Hold the signs of a train that stops here as long as those of the station.
    pub fn keep(&mut self, other: &Self) {
        self.keys.extend(&other.keys);
    }
    /// Take only what stands at the head of the train.
    pub fn take_head(&mut self, own: &Self) {
        (self.stop, self.indicator, self.guide) = (own.stop, own.indicator, own.guide.clone());
        self.keys.extend(&own.keys);
    }
    pub fn dispose(&self) {
        self.kit.remove(&self.keys);
    }
}

const INK: Ink = hex(0x181a1c);
const WHITE: Ink = hex(0xfffefa);
const YELLOW: Ink = hex(0xffcc21);
const DARK: Ink = hex(0x111e35);
const IVORY: Ink = hex(0xf4f6f0);
/// The brightness of a sign unless it is lit or shaded.
const PLAIN: f64 = 0.97;
const LATIN: Stack = &["Inter Variable", "Arial", "sans-serif"];

fn disc(c: &Pen, color: Ink, x: f64, y: f64, r: f64, txt: &str) {
    draw_mark(c, txt, x, y, r * 0.96, color, false);
}
fn arrow(c: &Pen, x: f64, y: f64, dir: f64, size: f64, col: Ink) {
    c.save();
    c.translate(x, y);
    c.rotate(dir);
    c.set_fill_style(col);
    let p = Outline::svg("M-1 -.16H.39L0 -.56L.29 -.83L1.04 0L.29 .83L0 .56L.39 .16H-1Z");
    c.scale(size, size);
    c.fill_path(&p);
    c.restore();
}

/// Lines calling at a station, other than `own`, once per main line.
fn transfers(net: &Network, own: &Line, stop: &Stop) -> Vec<Arc<Line>> {
    let calls = |l: &Line| match &stop.transfers {
        Some(list) => list.contains(&main_code(&l.code)),
        None => l.code != "Mb" && l.stops.iter().any(|s| s.name == stop.name),
    };
    let mut seen = vec![main_code(&own.code)];
    let mut out = vec![];
    for l in net.iter().filter(|l| calls(l)) {
        let main = main_code(&l.code);
        if !seen.contains(&main) {
            seen.push(main);
            out.push(l.clone());
        }
    }
    out
}

/// What the drawings read.
struct Art {
    course: Arc<Course>,
    line: Arc<Line>,
    color: Ink,
    st: Platform,
    net: Network,
    links: Vec<Arc<Line>>,
    korail: bool,
    ko: KoreanSigns,
    plaque: Option<Arc<Panel>>,
    column: Option<Arc<Panel>>,
    number: String,
    direction: f64,
    col_direction: f64,
    toward: f64,
    loop_: bool,
    next: Option<Stop>,
    prev: Option<Stop>,
    last: Stop,
    /// Hanging boards of Line 1 on the surface.
    boards: Option<Line1Boards>,
}
/// `text()` with its defaults; the rarer ones have methods of their own.
#[derive(Clone, Copy)]
struct Type {
    align: Align,
    weight: u16,
    latin: bool,
}
const BOLD: Type = Type { align: Align::Center, weight: 700, latin: false };
const LEFT: Type = Type { align: Align::Left, ..BOLD };
const MEDIUM: Type = Type { weight: 500, ..BOLD };
impl Art {
    fn code(&self) -> &str {
        &self.st.stop.code
    }
    fn text(&self, p: &Pen, t: &str, x: f64, y: f64, size: f64, col: Ink, w: f64, kind: Type) {
        let value = sign_text(t);
        let family = if kind.latin { LATIN } else { station_font(self.korail, &value) };
        p.set_fill_style(col);
        p.set_font(Font::new(family, kind.weight, size));
        p.set_text_align(kind.align);
        p.set_text_baseline(Baseline::Middle);
        p.fill_text(&value, x, y, w);
    }
    /// Line diagram over the doors: white above, amber below.
    fn head_map(&self, p: &Pen) {
        let (w, h) = (1024., 150.);
        p.set_fill_style(hex(0xf3f3ef));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(hex(0xd9862b));
        p.fill_rect(0., 108., w, 42.);
        self.text(p, &{
            let book = operators::book();
            let one = book.get(Operator::Uijeongbu);
            format!("{} {}", one.en, one.ko)
        }, 150., 130., 22., hex(0xffffff), 270., BOLD);
        let mut stops: Vec<_> = self.line.stops.iter().collect();
        if self.toward > 0. {
            stops.reverse();
        }
        let step = (w - 110.) / js::max(1., stops.len() as f64 - 1.);
        p.set_fill_style(hex(0xb9b9b4));
        p.fill_rect(55., 69., w - 110., 6.);
        for (i, stop) in stops.into_iter().enumerate() {
            let x = 55. + i as f64 * step;
            let here = stop.code == self.st.stop.code;
            p.set_fill_style(hex(if here { 0xd23c22 } else { 0xe59a35 }));
            p.begin_path();
            p.arc(x, 72., if here { 11. } else { 8. }, 0., js::PI * 2.);
            p.fill();
            let hue = if here { hex(0xb72718) } else { INK };
            self.text(p, &stop.name, x, if i % 2 != 0 { 96. } else { 44. }, 17., hue, step * 1.9, BOLD);
        }
    }
    // Enamel boards at Gangnam and the window-mounted Namwirye station 821.jpg.
    fn enamel(&self, p: &Pen, before: Option<&Stop>, after: Option<&Stop>) {
        let (s, direction) = (&self.st.stop, self.direction);
        let namwirye = self.namwirye();
        p.set_fill_style(hex(0xfbfaf6));
        p.fill_rect(0., 0., 960., 512.);
        p.set_stroke_style(self.color);
        p.set_line_width(17.);
        p.stroke_rect(14., 14., 932., 484.);
        disc(p, self.color, 332., 87., 51., &s.code);
        let (x, w) = if namwirye { (554., 305.) } else { (509., 210.) };
        self.text(p, &spread(&s.name, if namwirye { " " } else { "  " }), x, 90., 92., INK, w, BOLD);
        self.text(p, &s.en, 480., 168., 46., INK, 370., BOLD);
        self.text(p, if namwirye { NAMWIRYE_READING } else { reading(&s.name) }, 480., 219., 35., INK, 380., BOLD);
        p.set_stroke_style(INK);
        p.set_line_width(7.);
        p.set_line_dash(&[7., 9.]);
        p.begin_path();
        p.move_to(100., 274.);
        p.line_to(860., 274.);
        p.stroke();
        p.set_line_dash(&[]);
        p.set_fill_style(hex(0xfbfaf6));
        p.begin_path();
        p.arc(480., 274., 14., 0., 2. * js::PI);
        p.fill();
        p.stroke();
        arrow(p, 480. + direction * 380., 274., if direction < 0. { js::PI } else { 0. }, 28., INK);
        for (stop, x) in [(before, 480. - direction * 227.), (after, 480. + direction * 227.)] {
            let Some(stop) = stop else { continue };
            if namwirye {
                disc(p, self.color, x, 274., 27., &stop.code);
            }
            let color = if same(stop, after) { INK } else { hex(0x777a77) };
            self.text(p, &spread(&stop.name, "  "), x, 348., 64., color, 343., BOLD);
            self.text(p, &stop.en, x, 412., 32., color, 404., BOLD);
            self.text(p, readings(&stop.name).unwrap_or_default(), x, 454., 25., color, 358., BOLD);
        }
    }
    // Suspended navy sign at Yeoju (Yeoju_stn_1.jpg) and the boarding
    // direction signs at Samdong (Samdong_stn_3.jpg).
    fn end_board(&self, p: &Pen, before: Option<&Stop>, after: Option<&Stop>) {
        let side = if after.is_some() { self.direction } else { -self.direction };
        let col = hex(0xf9f9f4);
        p.set_fill_style(hex(0x153464));
        p.fill_rect(0., 0., 1536., 320.);
        p.set_fill_style(hex(0xffcd28));
        p.fill_rect(49., 261., 1438., 21.);
        p.fill_rect(if side > 0. { 1467. } else { 49. }, 261., 20., 49.);
        disc(p, self.color, 529., 78., 60., self.code());
        self.text(p, "여 주", 801., 58., 97., col, 363., BOLD);
        self.text(p, "(여주대)", 801., 135., 62., col, 382., BOLD);
        self.text(p, "Yeoju", 801., 189., 46., col, 405., BOLD);
        self.text(p, readings("여주").unwrap_or_default(), 801., 231., 32., col, 413., BOLD);
        if let Some(stop) = before.or(after) {
            let x = 768. + side * 525.;
            self.text(p, &stop.name, x, 164., 51., col, 326., BOLD);
            self.text(p, &stop.en, x, 220., 34., col, 371., BOLD);
        }
    }
    fn kh(&self) -> bool {
        self.line.code == "Kh"
    }
    fn yeoju(&self) -> bool {
        self.kh() && self.code() == "K420"
    }
    fn namwirye(&self) -> bool {
        self.line.code == "K8" && self.code() == "821"
    }
    fn gangnam(&self) -> bool {
        self.line.code == "K2" && self.code() == "222"
    }
    // Inner circle photographs. The other platform is inferred.
    fn badge(p: &Pen, x: f64, y: f64, r: f64, color: Ink) {
        p.set_fill_style(color);
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        p.fill();
    }
    fn dangsan_name(&self, p: &Pen, before: Option<&Stop>, after: Option<&Stop>) {
        let green = hex(0x14613d);
        p.set_fill_style(hex(0xb3b1a5));
        p.fill_rect(0., 73., 2048., 96.);
        p.set_fill_style(green);
        p.fill_rect(0., 79., 2048., 84.);
        p.begin_path();
        p.round_rect(677., 0., 694., 242., 121.);
        p.fill();
        p.set_fill_style(WHITE);
        p.begin_path();
        p.round_rect(699., 22., 650., 198., 99.);
        p.fill();
        Self::badge(p, 772., 121., 56., green);
        self.text(p, self.code(), 772., 121., 37., WHITE, 97., BOLD);
        self.text(p, "당 산", 1035., 76., 65., INK, 298., BOLD);
        self.text(p, "Dangsan", 1035., 139., 34., INK, 254., BOLD);
        self.text(p, reading("당산"), 1035., 182., 26., INK, 330., BOLD);
        arrow(p, 638., 121., js::PI, 21., WHITE);
        for (s, x) in [(after, 96.), (before, 1416.)] {
            let Some(s) = s else { continue };
            Self::badge(p, x, 121., 25., WHITE);
            self.text(p, &s.code, x, 121., 17., green, 43., BOLD);
            self.text(p, &s.name, x + 144., 121., 39., WHITE, 212., BOLD);
            self.text(p, &s.en, x + 379., 103., 22., WHITE, 235., BOLD);
            self.text(p, readings(&s.name).unwrap_or_default(), x + 379., 137., 18., WHITE, 235., BOLD);
        }
    }
    fn dangsan_guide(&self, p: &Pen, dir: f64) {
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 1792., 176.);
        Self::badge(p, 79., 88., 64., hex(0x187443));
        self.text(p, "2", 79., 88., 95., WHITE, 100., BOLD);
        let (ko, en) = if dir > 0. {
            ("합정 · 시청 · 왕십리 · 건대입구", "Hapjeong     City Hall     Wangsimni     Konkuk Univ.")
        } else {
            ("영등포구청 · 신도림 · 사당 · 선릉", "Yeongdeungpo-gu Office     Sindorim     Sadang     Seolleung")
        };
        self.text(p, ko, 530., 61., 53., INK, 720., BOLD);
        self.text(p, en, 530., 123., 29., INK, 720., BOLD);
        p.set_fill_style(YELLOW);
        p.fill_rect(914., 0., 373., 176.);
        self.text(p, "나가는 곳", 1101., 59., 59., INK, 300., BOLD);
        self.text(p, "Exit       出口", 1101., 126., 35., INK, 272., BOLD);
        for i in 0..6 {
            let x = 1330. + 48. * f64::from(i);
            Self::badge(p, x, 53., 22., INK);
            Self::badge(p, x, 53., 20., WHITE);
            self.text(p, &(i + 1).to_string(), x, 53., 30., INK, 34., BOLD);
        }
        self.text(p, "⑦~⑬ 번 출구", 1450., 118., 36., INK, 291., BOLD);
        arrow(p, 1696., 88., -js::PI / 2., 65., INK);
    }
    fn park(&self, p: &Pen, dir: f64) {
        p.set_fill_style(YELLOW);
        p.fill_rect(0., 0., 384., 576.);
        arrow(p, if dir > 0. { 63. } else { 321. }, 44., if dir > 0. { js::PI } else { 0. }, 31., INK);
        let center = if dir > 0. { 231. } else { 153. };
        self.text(p, "한강공원방면", center, 27., 35., INK, 258., BOLD);
        self.text(p, "To Hangang Park", center, 65., 25., INK, 257., BOLD);
        p.set_fill_style(hex(0xece9df));
        p.fill_rect(0., 90., 384., 390.);
        p.set_fill_style(hex(0xbcdac3));
        p.fill_path(&Outline::svg("M0 90H183L0 305Z"));
        p.set_fill_style(hex(0x91bcdc));
        p.fill_path(&Outline::svg("M0 90H119L0 198Z"));
        p.set_fill_style(hex(0xbcbabb));
        p.fill_path(&Outline::svg("M0 351L226 90H267L0 408Z M68 480L384 119V146L94 480Z M384 398L0 144V151L384 406Z"));
        p.set_fill_style(hex(0x686972));
        p.fill_path(&Outline::svg("M86 195L367 383L360 394L78 206Z"));
        p.set_fill_style(hex(0x296746));
        p.fill_path(&Outline::svg("M197 258L298 326L280 353L179 285Z"));
        self.text(p, "한강공원", 111., 149., 21., INK, 114., BOLD);
        self.text(p, "당산역", 209., 354., 21., INK, 80., BOLD);
        for (i, (x, y)) in [(276., 388.), (246., 369.), (189., 307.), (216., 252.), (278., 293.), (309., 314.)].into_iter().enumerate() {
            Self::badge(p, x, y, 14., YELLOW);
            self.text(p, &(i + 1).to_string(), x, y, 19., INK, 23., BOLD);
        }
        self.text(p, "한강공원 연결 보행로", 192., 509., 25., INK, 344., BOLD);
        self.text(p, "4번 출구 방면", 192., 548., 24., INK, 344., BOLD);
    }
    fn name(&self, p: &Pen, direction: f64, before: Option<&Stop>, after: Option<&Stop>) {
        if self.line.code == "K2" && self.code() == "237" {
            self.dangsan_name(p, before, after)
        } else if let Some(plaque) = &self.plaque {
            (plaque.paint)(p, direction, before, after)
        } else if self.yeoju() {
            self.end_board(p, before, after)
        } else if self.gangnam() || self.namwirye() {
            self.enamel(p, before, after)
        } else {
            self.ko.board(p, direction, before, after)
        }
    }
    fn pillar(&self, p: &Pen, before: Option<&Stop>, after: Option<&Stop>) {
        match &self.column {
            Some(column) => (column.paint)(p, self.col_direction, before, after),
            None => self.ko.pillar(p, self.col_direction, before, after),
        }
    }
    /// Oksu, KRIC theme essay 4099, photos 105, 114, 120 and 124. These
    /// belong to the individual concourses rather than the whole network.
    fn waiting(&self, p: &Pen) {
        p.set_fill_style(hex(0x3d53af));
        p.fill_rect(0., 0., 1280., 160.);
        p.set_fill_style(WHITE);
        p.begin_path();
        p.round_rect(290., 44., 69., 69., 9.);
        p.fill();
        p.set_fill_style(hex(0x3d53af));
        p.begin_path();
        p.arc(311., 62., 8., 0., js::PI * 2.);
        p.fill();
        p.fill_path(&Outline::svg("M303 73H319V84H339L346 102H335L329 92H303Z M295 69H299V97H322V103H295Z"));
        self.text(p, "고객 대기실", 550., 79., 72., WHITE, 344., BOLD);
        self.text(p, "Waiting Room", 873., 91., 42., WHITE, 286., MEDIUM);
    }
    fn daiso(&self, p: &Pen) {
        let red = hex(0xce151f);
        let (words, own) = operators::sign("생활용품|LIVING");
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 1280., 224.);
        p.set_fill_style(red);
        p.begin_path();
        p.round_rect(45., 30., 172., 166., 11.);
        p.fill();
        p.set_stroke_style(WHITE);
        p.set_line_width(7.);
        let rings = [(82., 63.), (131., 63.), (180., 63.), (82., 109.), (131., 109.), (180., 109.)];
        for (x, y) in rings.into_iter().filter(|_| own) {
            p.begin_path();
            p.arc(x, y, 12., 0., js::PI * 2.);
            p.stroke();
        }
        self.text(p, words.get(1).unwrap_or(&""), 131., if own { 158. } else { 113. }, 43., WHITE, 138., Type { latin: true, ..BOLD });
        self.text(p, words[0], 523., 111., 146., red, 534., Type { weight: 900, ..BOLD });
        p.set_fill_style(hex(0x212532));
        p.fill_rect(849., 0., 431., 224.);
        self.text(p, words[0], 983., 66., 61., WHITE, 218., BOLD);
        self.text(p, "매장입구", 983., 151., 55., WHITE, 221., BOLD);
        for x in [1150., 1218.] {
            arrow(p, x, 113., 0., 44., YELLOW);
        }
    }
    fn office(&self, p: &Pen) {
        let navy = hex(0x18223c);
        p.set_fill_style(hex(0xf5f5fa));
        p.fill_rect(0., 0., 960., 240.);
        p.set_fill_style(navy);
        p.begin_path();
        p.round_rect(45., 38., 155., 159., 18.);
        p.fill();
        p.set_fill_style(WHITE);
        p.begin_path();
        p.arc(122., 98., 21., 0., js::PI * 2.);
        p.fill();
        p.fill_path(&Outline::svg("M91 64L152 68L145 83H99Z M90 172V133L109 124H134L154 133V172H139V144H135V178H109V144H105V172Z"));
        self.text(p, "역무실", 398., 88., 83., navy, 278., BOLD);
        self.text(p, "Station Room", 418., 176., 47., navy, 311., MEDIUM);
        self.text(p, "车站服务中心  駅務室", 756., 179., 34., navy, 323., MEDIUM);
    }
    fn yongsan_transfer(&self, p: &Pen) {
        p.set_fill_style(hex(0x0a3873));
        p.fill_rect(0., 0., 480., 736.);
        let red = hex(0xff9181);
        for (t, x, y, size, col, w) in [
            ("환 승 안 내", 240., 88., 74., WHITE, 410.),
            ("경부선", 129., 214., 44., WHITE, 132.),
            ("천안, 수원,", 297., 214., 44., red, 183.),
            ("영등포 방면", 117., 284., 44., red, 199.),
            ("이나 경인선", 338., 284., 44., WHITE, 218.),
            ("인천 방면", 111., 354., 44., red, 184.),
            ("으로 가실 분은", 339., 354., 43., WHITE, 251.),
            ("용산역에서", 240., 445., 63., hex(0xffe03d), 344.),
            ("갈아타시기 바랍니다.", 240., 518., 44., WHITE, 441.),
            ("옥 수 역 장", 240., 656., 42., WHITE, 263.),
        ] {
            self.text(p, t, x, y, size, col, w, BOLD);
        }
    }
    /// A route number or a station code on the map.
    fn station_code(&self, p: &Pen, value: &str, x: f64, y: f64, r: f64) {
        p.set_fill_style(self.color);
        p.begin_path();
        p.arc(x, y, r, 0., 2. * js::PI);
        p.fill();
        p.set_line_width(js::max(1.5, r * 0.09));
        p.set_stroke_style(WHITE);
        p.stroke();
        self.text(p, value, x, y + 1., r * 0.88, WHITE, 1.7 * r, BOLD);
    }
    /// A station name, one syllable below the other.
    fn upright(&self, p: &Pen, name: &str, x: f64, y: f64, size: f64, col: Ink, w: f64) {
        for (i, c) in name.chars().enumerate() {
            self.text(p, c.encode_utf8(&mut [0; 4]), x, y + size * i as f64, size, col, w, BOLD);
        }
    }
    fn map(&self, p: &Pen) {
        let (line, st) = (&self.line, &self.st);
        let route = display_line(&line.code);
        if line.code == "Ke" {
            return airport_diagram(p, &line.stops, self.code());
        }
        // Second-phase boards are plain white enamel without a dark header.
        let plain = second_phase(&line.code, self.code());
        let head = |color: Ink| if plain { INK } else { color };
        p.set_fill_style(hex(0xeef1ed));
        p.fill_rect(0., 0., 2048., 512.);
        if !plain {
            p.set_fill_style(DARK);
            p.fill_rect(0., 0., 2048., 88.);
        }
        disc(p, self.color, 63., 44., 36., &line.code);
        self.text(p, route.name, 116., 42., 43., head(css("#fff")), 430., LEFT);
        p.set_fill_style(hex(0xc04834));
        p.begin_path();
        p.round_rect(534., 21., 119., 47., 6.);
        p.fill();
        self.text(p, "현재역", 594., 45., 29., WHITE, 97., BOLD);
        self.text(p, &st.stop.name, 674., 45., 38., head(WHITE), 194., LEFT);
        let Agency { ko, .. } = sign_operator(line, self.code(), st.outside);
        self.text(p, ko, 1058., 42., 35., head(hex(0xf4f7f5)), 284., BOLD);
        self.text(p, route.en, 2009., 46., 33., head(css("#fff")), 552., Type { align: Align::Right, weight: 600, latin: true });
        let mut order: Vec<&Platform> = self.course.stations.iter().collect();
        if self.toward == 1. {
            order.reverse();
        }
        if self.loop_ || order.len() > 46 {
            return self.folded_map(p, order);
        }
        let delta = 1923. / js::max(1., order.len() as f64 - 1.);
        p.set_fill_style(self.color);
        p.fill_rect(62., 320., 1923., 24.);
        for (i, item) in order.into_iter().enumerate() {
            let x = i as f64 * delta + 62.;
            let hot = item.index == st.index;
            if hot {
                p.set_fill_style(hex(0xe54929));
                p.begin_path();
                p.move_to(x, 292.);
                p.line_to(x - 21., 268.);
                p.line_to(x + 21., 268.);
                p.fill();
            }
            let size = js::min(31., 143. / js::length(&item.stop.name) as f64);
            for (k, c) in item.stop.name.chars().enumerate() {
                let color = if hot { hex(0xb72718) } else { hex(0x101923) };
                self.text(p, c.encode_utf8(&mut [0; 4]), x, 138. + k as f64 * size, size, color, delta - 4., BOLD);
            }
            self.station_code(p, &item.stop.code, x, 331., js::min(34., delta * 0.4));
            let options = transfers(&self.net, line, &item.stop);
            let count = options.len() as f64;
            let step = js::min(js::min(43., 132. / js::max(1., count)), delta * 0.95);
            for (k, l) in options.iter().enumerate() {
                disc(p, hue(l), x, 392. + k as f64 * step, js::min(20., step * 0.46), &l.code);
            }
        }
    }
    /// A single strip leaves less than 25 pixels for each of the 80
    /// addresses on the Sinchang service. Fold without cutting the line.
    fn folded_map(&self, p: &Pen, mut stops: Vec<&Platform>) {
        let (line, st, loop_) = (&self.line, &self.st, self.loop_);
        // Rotate Line 2 back to City Hall even when the trip began elsewhere.
        if loop_ {
            stops.pop();
            if let Some(first) = stops.iter().position(|item| item.stop.code == "201") {
                stops.rotate_left(first);
            }
        }
        let (start, end) = (if loop_ { 148. } else { 63. }, 1900.);
        p.set_stroke_style(self.color);
        p.set_line_width(16.);
        p.begin_path();
        p.move_to(start, 221.);
        p.line_to(end, 221.);
        p.bezier_curve_to(2048., 221., 2048., 441., end, 441.);
        p.line_to(start, 441.);
        if loop_ {
            p.bezier_curve_to(0., 441., 0., 221., start, 221.);
        }
        p.stroke();
        let (there, back) = stops.split_at(stops.len().div_ceil(2));
        for (items, y) in [(there, 221.), (back, 441.)] {
            let pitch = (end - start) / (items.len() as f64 - 1.);
            for (i, item) in items.iter().enumerate() {
                let i = i as f64;
                let x = if y > 221. { end - i * pitch } else { start + i * pitch };
                let r = js::min(22., pitch * 0.445);
                let stop = &item.stop;
                let hot = if loop_ { stop.code == self.code() } else { item.index == st.index };
                let size = js::min(27., 88. / js::length(&stop.name) as f64);
                if hot {
                    p.set_fill_style(hex(0xd94128));
                    p.begin_path();
                    p.arc(x, y, r + 5., 0., 2. * js::PI);
                    p.fill();
                }
                self.upright(p, &stop.name, x, y - 110., size, if hot { hex(0xb72718) } else { INK }, pitch - 7.);
                self.station_code(p, &stop.code, x, y, r);
                let links = transfers(&self.net, line, stop);
                if links.is_empty() {
                    continue;
                }
                let count = links.len() as f64;
                let cols = js::min(count, js::max((count / 2.).ceil(), ((pitch - 4.) / 21.).floor()));
                let span = js::min(if cols == count { 33. } else { 20. }, (pitch - 3.) / cols);
                for (j, l) in links.iter().enumerate() {
                    let j = j as f64;
                    let n = if j < cols { cols } else { count - cols };
                    let offset = if cols == count {
                        41.
                    } else if j < cols {
                        34.
                    } else {
                        54.
                    };
                    disc(p, hue(l), x + (j % cols - (n - 1.) * 0.5) * span, y + offset, span * 0.47, &l.code);
                }
            }
        }
    }
    /// The priority seat plate keeps its old wording in Korean.
    fn car(&self, p: &Pen) {
        p.set_fill_style(DARK);
        p.fill_rect(0., 0., 512., 160.);
        p.set_fill_style(self.color);
        p.fill_rect(0., 0., 100., 160.);
        self.text(p, "1", 48., 78., 108., hex(0x161a22), 84., BOLD);
        self.text(p, "号車　優先席", 121., 57., 41., css("#fff"), 358., LEFT);
        self.text(p, "Car 1   Priority Seats", 125., 113., 27., hex(0xd2dfed), 344., Type { align: Align::Left, weight: 540, latin: true });
    }
    fn operator(&self, p: &Pen) {
        p.set_fill_style(hex(0xf5f5f0));
        p.fill_rect(0., 0., 640., 174.);
        if self.korail {
            operators::word(p, Operator::Rail, Slot::Word, [30., 22., 580., 130.], hex(0x144a95));
            return;
        }
        draw_operator(p, &self.line.code, 87., 87., 72.);
        let Agency { ko, en } = sign_operator(&self.line, self.code(), self.st.outside);
        self.text(p, ko, 393., 63., 63., DARK, 403., Type { weight: 760, ..BOLD });
        self.text(p, en, 393., 128., 32., DARK, 404., Type { weight: 580, latin: true, ..BOLD });
        for px in [10., 630.] {
            for py in [10., 164.] {
                p.set_fill_style(hex(0x788088));
                p.begin_path();
                p.arc(px, py, 4., 0., js::PI * 2.);
                p.fill();
            }
        }
    }
    /// Door-head panels face passengers on the platform, opposite to a
    /// suspended name board seen from the train.
    fn header(&self, p: &Pen, before: Option<&Stop>, after: Option<&Stop>) {
        if !self.kh() {
            return self.ko.header(p, self.toward, before, after);
        }
        let s = &self.st.stop;
        p.set_fill_style(hex(0xe8e8df));
        p.fill_rect(0., 0., 1024., 172.);
        disc(p, self.color, 334., 77., 36., &s.code);
        self.text(p, &s.name, 532., 64., 62., INK, 277., BOLD);
        self.text(p, &s.en, 532., 119., 31., INK, 285., BOLD);
        for (o, stop) in [(-self.toward, before), (self.toward, after)] {
            let Some(stop) = stop else { continue };
            let x = 512. + o * 380.;
            self.text(p, &stop.name, x, 67., 38., INK, 200., BOLD);
            self.text(p, &stop.en, x, 110., 24., INK, 219., BOLD);
            if same(stop, after) {
                arrow(p, x + o * 102., 67., if o > 0. { 0. } else { js::PI }, 16., INK);
            }
        }
    }
    fn wayfinding(&self, p: &Pen, i: usize) {
        let side = if i % 2 == 1 { 1. } else { -1. };
        let up = self.yeoju() || (if i < 2 { self.course.dir } else { -self.course.dir }) < 0.;
        if !up && self.code() == "K418" {
            return self.bubal_way(p, side);
        }
        // The nearest station is always next to the line badge and the arrow.
        let names: &[&str] = match (up, self.code()) {
            (true, "K413") => &["삼동", "이매", "판교"],
            (true, "K416" | "K417" | "K418") => &["경기광주", "판교"],
            (true, "K420") => &["부발", "이매", "판교"],
            (true, _) => &["이매", "판교"],
            (_, "K418") => &["세종대왕릉", "여주"],
            (_, "K419") => &["여주"],
            _ => &["부발", "여주"],
        };
        let mut toward: Vec<&Stop> = names.iter().map(|name| self.line.stops.iter().find(|s| s.name == *name).unwrap()).collect();
        if side > 0. {
            toward.reverse();
        }
        let list = |name: fn(&Stop) -> &str, gap: &str| toward.iter().map(|s| name(s)).collect::<Vec<_>>().join(gap);
        let (badge, x) = (512. + side * 250., 512. - side * 140.);
        p.set_fill_style(hex(0x1b5cb0));
        p.fill_rect(0., 0., 1024., 192.);
        arrow(p, 512. + side * 414., 96., if side > 0. { 0. } else { js::PI }, 61., IVORY);
        p.set_stroke_style(IVORY);
        p.set_line_width(4.);
        p.begin_path();
        p.arc(badge, 96., 68., 0., 2. * js::PI);
        p.stroke();
        self.text(p, "경강선", badge, 86., 42., IVORY, 116., BOLD);
        self.text(p, "Gyeonggang Line", badge, 120., 16., IVORY, 112., BOLD);
        self.text(p, &list(|s| &s.name, "  "), x, 70., 76., IVORY, 560., BOLD);
        self.text(p, &list(|s| &s.en, "    "), x, 146., 35., IVORY, 560., BOLD);
    }
    /// Bubal shares this platform with the line to Chungju and Mungyeong. One
    /// board names both tracks (photograph 2160).
    fn bubal_way(&self, p: &Pen, side: f64) {
        p.set_fill_style(hex(0x24479c));
        p.fill_rect(0., 0., 1024., 192.);
        let badge = 512. + side * 292.;
        p.set_fill_style(hex(0x3aa0dc));
        p.begin_path();
        p.arc(badge, 96., 46., 0., 2. * js::PI);
        p.fill();
        p.set_stroke_style(IVORY);
        p.set_line_width(4.);
        p.stroke();
        self.text(p, "경강선", badge, 88., 29., IVORY, 84., BOLD);
        self.text(p, "Gyeonggang Line", badge, 113., 11., IVORY, 78., BOLD);
        let ours = [("세종대왕릉", "Sejongdaewangneung"), ("여주", "Yeoju")];
        let theirs = [("가남", "Ganam"), ("충주", "Chungju"), ("문경", "Mungyeong")];
        for (o, number, x, stops) in [(side, "3", 512. + side * 132., &ours[..]), (-side, "4", 512. - side * 180., &theirs[..])] {
            arrow(p, 512. + o * 454., 96., if o > 0. { 0. } else { js::PI }, 42., IVORY);
            self.text(p, number, 512. + o * 372., 98., 100., IVORY, 70., BOLD);
            // The nearest station is always next to the arrow.
            let line = |name: fn(&(&'static str, &'static str)) -> &'static str, gap: &str| {
                let mut names: Vec<_> = stops.iter().map(name).collect();
                if o > 0. {
                    names.reverse();
                }
                names.join(gap)
            };
            self.text(p, &line(|s| s.0, " "), x, 82., 50., IVORY, 215., BOLD);
            self.text(p, &line(|s| s.1, "  "), x, 134., 20., IVORY, 215., BOLD);
        }
    }
    fn city_name(&self, p: &Pen) {
        p.set_fill_style(hex(0xecf3f4));
        p.begin_path();
        p.round_rect(1., 1., 510., 194., 97.);
        p.fill();
        p.set_stroke_style(hex(0x149557));
        p.set_line_width(16.);
        p.begin_path();
        p.round_rect(12., 12., 488., 172., 86.);
        p.stroke();
        self.text(p, "시   청", 256., 76., 84., INK, 291., BOLD);
        self.text(p, "City Hall", 256., 145., 43., INK, 263., MEDIUM);
    }
    fn city_gap(&self, p: &Pen) {
        p.set_fill_style(hex(0xffdc0c));
        p.fill_rect(0., 0., 512., 302.);
        self.text(p, "MIND THE GAP", 256., 38., 45., INK, 467., Type { weight: 850, latin: true, ..BOLD });
        self.text(p, "승강장 발빠짐 주의", 256., 94., 57., INK, 468., BOLD);
        for x in [24., 193., 362.] {
            p.set_fill_style(hex(0xfffef6));
            p.fill_rect(x, 141., 126., 143.);
            p.set_fill_style(hex(0x646768));
            p.fill_rect(x + 3., 228., 69., 31.);
            p.set_fill_style(hex(0xdb9136));
            p.fill_rect(x + 3., 223., 69., 9.);
            p.set_fill_style(hex(0x818a8f));
            p.fill_rect(x + 96., 153., 27., 122.);
            p.set_fill_style(hex(0xe54329));
            p.begin_path();
            p.move_to(x + 48., 189.);
            p.line_to(x + 94., 189.);
            p.line_to(x + 82., 221.);
            p.fill();
            self.text(p, "!", x + 75., 174., 35., hex(0xd22713), 44., BOLD);
        }
    }
    // Noryangjin-ro entrance 2 has a narrow navy entrance strip.
    // The larger station name is on the light grey lift shaft beside it.
    fn lift_name(&self, p: &Pen) {
        p.set_shadow_color(hex(0x243138));
        p.set_shadow_blur(12.);
        p.set_shadow_offset_y(5.);
        self.text(p, "노량진역", 384., 99., 146., IVORY, 667., BOLD);
        p.set_fill_style(IVORY);
        p.fill_rect(43., 172., 682., 5.);
        self.text(p, "Noryangjin Station  鷺梁津驛", 384., 222., 49., IVORY, 675., BOLD);
    }
    fn gaehwa_face(&self, p: &Pen) {
        p.set_fill_style(hex(0x252b30));
        p.fill_rect(0., 0., 1280., 256.);
        disc(p, self.color, 1280. * 0.135, 128., 91., "9");
        self.text(p, "개화역", 521., 127., 159., IVORY, 447., BOLD);
        self.text(p, "Gaehwa", 997., 138., 95., IVORY, 397., Type { weight: 550, latin: true, ..BOLD });
    }
    fn noryangjin_face(&self, p: &Pen) {
        let s = &self.st.stop;
        p.set_fill_style(hex(0x102e57));
        p.fill_rect(0., 0., 1280., 168.);
        p.set_stroke_style(IVORY);
        p.set_line_width(4.);
        p.begin_path();
        p.arc(97., 84., 59., 0., 2. * js::PI);
        p.stroke();
        self.text(p, &s.code, 97., 66., 35., IVORY, 89., BOLD);
        self.text(p, "1호선", 97., 106., 27., IVORY, 84., BOLD);
        self.text(p, &s.name, 486., 86., 93., IVORY, 286., BOLD);
        self.text(p, &s.en, 659., 59., 44., IVORY, 257., Type { weight: 650, latin: true, ..LEFT });
        self.text(p, reading(&s.name), 659., 113., 31., IVORY, 257., LEFT);
        self.text(p, "출입구", 1100., 63., 31., IVORY, 115., BOLD);
        self.text(p, "Entrance", 1100., 107., 26., IVORY, 118., Type { weight: 600, latin: true, ..BOLD });
        self.text(p, "2", 1209., 84., 96., IVORY, 78., BOLD);
    }
    fn warning(&self, p: &Pen) {
        p.set_fill_style(hex(0x20222c));
        p.begin_path();
        p.round_rect(0., 0., 512., 152., 76.);
        p.fill();
        p.set_fill_style(hex(0xffe174));
        p.fill_path(&Outline::svg("M30 112L85 29L140 112Z"));
        self.text(p, "!", 85., 87., 62., hex(0x24272c), 34., BOLD);
        self.text(p, "발빠짐 주의!", 319., 59., 58., hex(0xffdf73), 316., BOLD);
        self.text(p, "Mind the gap", 314., 111., 29., IVORY, 299., Type { weight: 550, latin: true, ..BOLD });
    }
    // Grey pill on the screen doors of Lines 7 and 8.
    fn caution(&self, p: &Pen) {
        // A grey pill on Lines 7 and 8, darker on Line 9 and the airport line
        // (#5925, #735), bare letters on the glass of Lines 5 and 6.
        if !among(&self.line.code, "56") {
            p.set_fill_style(hex(if among(&self.line.code, "78") { 0x777d80 } else { 0x3f4447 }));
            p.begin_path();
            p.round_rect(0., 0., 512., 128., 62.);
            p.fill();
        }
        p.set_fill_style(hex(0xf3c33a));
        p.fill_path(&Outline::svg("M36 98L85 22L134 98Z"));
        self.text(p, "!", 85., 74., 54., hex(0x24272c), 30., BOLD);
        self.text(p, "발빠짐 주의!", 312., 48., 54., hex(0xf7cf55), 310., BOLD);
        self.text(p, "Watch your step", 312., 97., 28., IVORY, 280., Type { weight: 550, latin: true, ..BOLD });
    }
    fn tower_ad(&self, p: &Pen) {
        poster(p, 0);
        p.set_fill_style(hex(0x04345d));
        p.fill_rect(0., 512., 512., 352.);
        self.text(p, "서울에서 만나는", 256., 597., 49., hex(0xdaeff9), 445., BOLD);
        self.text(p, "서해의 하루", 256., 691., 74., hex(0xfcfcf6), 462., BOLD);
        self.text(p, "오이도역  4호선 · 수인분당선", 256., 811., 32., hex(0xc4e9f1), 460., BOLD);
    }
    fn mall(&self, p: &Pen) {
        p.set_fill_style(hex(0x333843));
        p.fill_rect(0., 0., 768., 320.);
        let (words, _) = operators::sign("YONGSAN|S T A T I O N");
        self.text(p, words[0], 384., 119., 177., IVORY, 768. * 0.87, Type { weight: 650, latin: true, ..BOLD });
        self.text(p, words.get(1).unwrap_or(&""), 384., 251., 63., IVORY, 768. * 0.72, Type { weight: 540, latin: true, ..BOLD });
    }
    fn store(&self, p: &Pen) {
        p.set_fill_style(hex(0xeaa42d));
        p.fill_rect(0., 0., 512., 196.);
        self.text(p, operators::sign("MART").0[0], 256., 98., 157., hex(0x3a3a35), 512. * 0.96, Type { weight: 800, latin: true, ..BOLD });
    }
}

/// Collects the sheets and names them after the platform.
struct Maker<'a> {
    art: Arc<Art>,
    sheets: &'a mut Vec<Sheet>,
    prefix: String,
}
/// Line 9 prints the names straight on the grey head of the screen doors.
fn nine_head(route: &str, outside: bool) -> bool {
    !outside && matches!(route, "K9" | "K9X")
}
/// Lines whose door heads carry the names without a ground of their own.
fn plain_head(route: &str, outside: bool) -> bool {
    nine_head(route, outside) || route == "Km" || route == "Ke" && !outside
}
/// Surface stations of the airport railway with raised letters on the hall.
fn arex_shed(route: &str, code: &str) -> bool {
    route == "Ke" && matches!(code, "A06" | "A07" | "A071" | "A072" | "A08")
}
impl Maker<'_> {
    fn boxed(&mut self, id: &'static str, width: usize, height: usize, brightness: f64, draw: Painter) -> SignKey {
        let art = &self.art;
        let name = format!("{}{id}", self.prefix);
        let code = art.code();
        let window = art.line.code == "K3" && code == "335" || art.ko.unseo || art.line.code == "Kp" || art.plaque.as_ref().is_some_and(|p| p.edge.is_none());
        let cut = match id {
            "warning" | "caution" | "disc-prev" | "disc-next" | "lift-name" | "arrival-sticker" | "verse" | "screen" | "farScreen" => true,
            "stop" => code == "P144-1",
            "roof-name" => matches!(code, "115" | "P171" | "P174"),
            "exterior" => art.line.code == "K7" && code == "728" || station_house(&art.line.code, code) || art.line.code == "Kd" && plain_face(code) || art.line.code == "Kh" && ky_face(code) || matches!(&*art.line.code, "Kk" | "Kp") || arex_shed(&art.line.code, code),
            "name" | "reverse" | "name-inner" | "reverse-inner" => window || art.line.code == "K2" && code == "237",
            _ => false,
        };
        let clear = art.ko.flush.is_some() && (id.starts_with("header") || id.starts_with("farHeader"))
            || plain_head(&art.line.code, art.st.outside) && (id.ends_with("header") || id.ends_with("Header"));
        let key = mat(&name);
        let alpha_test = if cut { 0.48 } else { 0. };
        self.sheets.push(Sheet { key, name, width, height, brightness, alpha_test, clear, draw, poster: None });
        key
    }
    fn make(
        &mut self,
        id: &'static str,
        (width, height): (usize, usize),
        brightness: f64,
        draw: impl Fn(&Art, &Pen) + Send + Sync + 'static,
    ) -> SignKey {
        let art = self.art.clone();
        self.boxed(id, width, height, brightness, Box::new(move |p| draw(&art, p)))
    }
    fn make_if(
        &mut self,
        when: bool,
        id: &'static str,
        size: (usize, usize),
        brightness: f64,
        draw: impl Fn(&Art, &Pen) + Send + Sync + 'static,
    ) -> Option<SignKey> {
        when.then(|| self.make(id, size, brightness, draw))
    }
}

/// The drawings go to `queue`, or are painted at once without one. `led` is
/// the first picture of the arrival board, `StationBoard::paint`: the
/// station keeps the board, as it updates it.
pub fn signs(kit: &Arc<Surfaces>, c: &Arc<Course>, st: &Platform, net: &Network, led: Painter, queue: Option<&mut Vec<Sheet>>) -> Signs {
    let line = &c.line;
    let code = &*st.stop.code;
    let korail = is_korail(line, code, st.outside);
    let route = &*line.code;
    let stations = &c.stations;
    let loop_ = route == "K2" && stations[0].stop.code == stations.last().unwrap().stop.code;
    let next = match stations.get(st.index + 1) {
        Some(s) => Some(&s.stop),
        None => loop_.then(|| &stations[1].stop),
    };
    // Trains leave Eungam round the loop, through Yeokchon. The stops of the
    // trains back run round it the other way.
    let around = route == "K6" && code == "610" && line.shared;
    let next = match next {
        Some(s) if around && s.name == "구산" => line.stops.iter().find(|s| s.name == "역촌"),
        next => next,
    };
    let prev = match st.index.checked_sub(1) {
        Some(i) => Some(&stations[i].stop),
        None => loop_.then(|| &stations[stations.len() - 2].stop),
    };
    let calls = |s: &Platform| c.track.service.as_ref().is_none_or(|service| service.times.contains_key(&s.i));
    let last = stations.iter().rfind(|s| calls(s)).or(stations.last()).unwrap();
    let links = transfers(net, line, &st.stop);
    let ko = korean_signs(line, st, &links, below_concourse(st));
    let plaque = station_plaque(line, st, c.dir).map(Arc::new);
    let column = column_plaque(line, st).map(Arc::new);
    let kh = route == "Kh";
    let gangnam = route == "K2" && code == "222";
    let square = route == "K8" && code == "821";
    let city_hall = route == "K2" && code == "201";
    let dangsan = route == "K2" && code == "237";
    let jayang = route == "K7" && code == "728";
    let oksu3 = route == "K3" && code == "335";
    let oksu_rail = route == "Kc" && code == "K114";
    let door = c.door_side(st);
    // Underground boards face the train from the left tunnel wall even
    // when the island and the passenger doors are on the opposite side.
    // The islands of Incheon Line 1 and the Seohae Line carry their boards on
    // the platform itself, where the passenger looks away from the train.
    let isle = !st.outside && st.side > 0. && matches!(route, "Ka" | "Ki");
    let direction = if isle {
        -door
    } else if code == "A05" && route == "Ke" {
        door
    } else if !st.outside {
        c.layout_sign(st.d)
    } else {
        -door
    };
    let directional = ko.directional;
    let boards = (korail && st.outside && route.starts_with("K1")).then(|| line1_boards(code, c.dir, st.platform.as_deref())).flatten();
    let flush_header = ko.flush.is_some();
    let art = Arc::new(Art {
        course: c.clone(),
        line: line.clone(),
        color: hue(line),
        st: st.clone(),
        net: net.clone(),
        links,
        korail,
        ko,
        number: st.platform.clone().unwrap_or_else(|| if c.dir == 1. { "2" } else { "1" }.into()),
        direction,
        col_direction: if column.is_some() || city_hall { -door } else { direction },
        toward: door,
        loop_,
        next: next.cloned(),
        prev: prev.cloned(),
        last: last.stop.clone(),
        plaque,
        column,
        boards,
    });
    let mut sheets = vec![];
    let mut m = Maker { art: art.clone(), sheets: &mut sheets, prefix: format!("{code}_{}_{}", st.index, if lane_at(c, st).is_some() { "lane_" } else { "" }) };
    let nine: Option<NineSigns> = (!st.outside && (route == "K9" || route == "K9X")).then(|| {
        let local = net.iter().find(|l| l.code == "K9").unwrap_or(line);
        nine_signs(c, st, &local.stops, &art.links, &mut |id, w, h, brightness, draw| m.boxed(id, w, h, brightness, draw))
    });

    let plate = art.plaque.as_ref().map(|p| (p.px as usize, p.py as usize));
    let board_size = plate.unwrap_or(if dangsan {
        (2048, 242)
    } else if square {
        (960, 512)
    } else if oksu_rail {
        (920, 320)
    } else if oksu3 {
        (1536, 256)
    } else {
        (1536, 320)
    });
    let name = match nine {
        Some(n) => n.name,
        None => m.make("name", board_size, PLAIN, |a, p| a.name(p, a.direction, a.prev.as_ref(), a.next.as_ref())),
    };
    let opposite = match nine {
        Some(n) => n.opposite,
        None => m.make("reverse", board_size, PLAIN, |a, p| a.name(p, a.direction, a.next.as_ref(), a.prev.as_ref())),
    };
    let north = st.outside && (route.starts_with("Kc") || route.starts_with("Kf"));
    let refuge = north && (st.siding.as_deref() == Some("inner") || route == "Kc" && code == "K120");
    let paired = isle && matches!(st.siding.as_deref(), Some("outer" | "middle")) || refuge;
    // Korail hangs the board of a side platform between the columns, so it is
    // read from the railing as well (218 and 640 Oksu, 33405 Sangcheon).
    let hung = korail && st.outside && st.layout.as_deref() != Some("island") && ["K1", "K4", "Kc", "Kf"].iter().any(|l| route.starts_with(l));
    let inward = (paired || hung).then(|| {
        [
            m.make("name-inner", board_size, PLAIN, |a, p| a.name(p, -a.direction, a.prev.as_ref(), a.next.as_ref())),
            m.make("reverse-inner", board_size, PLAIN, |a, p| a.name(p, -a.direction, a.next.as_ref(), a.prev.as_ref())),
        ]
    });
    let col_size = art.column.as_ref().map(|p| (p.px as usize, p.py as usize)).unwrap_or(if oksu_rail {
        (288, 1024)
    } else if oksu3 {
        (256, 512)
    } else {
        (384, 512)
    });
    let pole = match nine {
        Some(n) => n.pole,
        None => m.make("column", col_size, 0.71, |a, p| a.pillar(p, a.prev.as_ref(), a.next.as_ref())),
    };
    let two_faced = jayang || city_hall || art.column.is_some();
    let far_pole =
        m.make_if(two_faced, "column-back", col_size, 0.71, |a, p| a.pillar(p, a.next.as_ref(), a.prev.as_ref())).unwrap_or(pole);
    let upright = m.make_if(north && code != "K114" || blue_strips(route, code), "upright", (256, 848), 0.71, |a, p| a.ko.upright(p));
    // Stations without a lane still have boards over the track of the trains back.
    let alone = korail && st.outside && !crate::seoul::map::has_far(line);
    let boards = art.boards.as_ref().map(|boards| {
        let mut pair = |ids: [&'static str; 2], pick: fn(&Line1Boards) -> Option<&Board>| {
            pick(boards).map(|_| {
                [(ids[0], -1.), (ids[1], 1.)].map(|(id, to)| {
                    m.make(id, (1024, 208), 1.23, move |a, p| {
                        let boards = a.boards.as_ref().unwrap();
                        a.ko.guide(p, boards.look, pick(boards).unwrap(), to);
                    })
                })
            })
        };
        let near = pair(["guide-near-1", "guide-near1"], |b| Some(&b.near)).unwrap();
        let far = pair(["guide-far-1", "guide-far1"], |b| b.far.as_ref());
        let island = st.layout.as_deref() == Some("island") && st.siding.as_deref() != Some("inner");
        let back = if island || alone { pair(["guide-opposite-1", "guide-opposite1"], |b| b.opposite.as_ref()) } else { None };
        GuideBoards { joined: art.boards.as_ref().unwrap().look.joined, near, far, opposite: back.filter(|_| island), back }
    });
    let roof_name = m.make_if(boards.is_some() && roof_names(code), "roof-name", (768, 288), PLAIN, |a, p| a.ko.roof_name(p));
    let line1_entrance = m.make_if(boards.is_some(), "entrance", (1200, 140), PLAIN, |a, p| a.ko.line1_entrance(p));
    let platform = match nine {
        Some(n) => n.platform,
        None if dangsan => m.make("platform", (1792, 176), 1.23, |a, p| a.dangsan_guide(p, a.course.dir)),
        None => m.make("platform", (1280, 256), 1.23, |a, p| match &a.boards {
            Some(boards) => {
                p.set_fill_style(DARK);
                p.fill_rect(0., 0., 1280., 256.);
                p.scale(1.25, 256. / 208.);
                a.ko.guide(p, boards.look, &boards.near, 0.);
            }
            None => a.ko.platform(p, &a.number, a.next.as_ref(), &a.last, a.course.dir, false),
        }),
    };
    let mut hub_pair = |ids: [&'static str; 2], dir: f64, track: &str| {
        let board = Arc::new(hub_board(line, code, dir, track)?);
        Some([(ids[0], -1.), (ids[1], 1.)].map(|(id, to)| {
            let board = board.clone();
            m.make(id, (1280, 256), 1.23, move |_, p| paint_hub_board(p, &board, to))
        }))
    };
    let hubs = hub_pair(["hub-near-1", "hub-near1"], c.dir, &art.number).map(|near| Hubs {
        near,
        far: if st.outside && !oksu3 { None } else { hub_pair(["hub-far-1", "hub-far1"], -c.dir, if art.number == "1" { "2" } else { "1" }) },
    });
    // Lines whose fit-out hangs signs over the platform of the other track.
    let across = matches!(route, "Kd" | "Kg" | "Kh" | "Ko" | "KoS") && !st.outside || route == "Kk";
    // The Ui-Sinseol board is mirrored on its other face, see korean_signs.rs.
    let far_platform = if matches!(route, "Kl" | "Kp") {
        Some(m.make("platform-back", (1280, 256), 1.23, |a, p| {
            a.ko.platform(p, &a.number, a.next.as_ref(), &a.last, a.course.dir, true);
        }))
    } else if dangsan {
        Some(m.make("platform-back", (1792, 176), 1.23, |a, p| a.dangsan_guide(p, -a.course.dir)))
    } else {
        m.make_if(jayang || oksu3 || oksu_rail || isle || across || alone || matches!(route, "Ka" | "Ki"), "platform-back", (1280, 256), 1.23, |a, p| {
            let number = if a.number == "1" { "2" } else { "1" };
            a.ko.platform(p, number, a.prev.as_ref(), &a.course.stations[0].stop, -a.course.dir, false)
        })
        .or(nine.map(|n| n.far_platform))
    };
    // The other platform of the maglev names the other end of the line.
    let mut back = |id: &'static str, far: bool| {
        m.make_if(route == "Kp" && code != "101", id, (1280, 256), 1.23, move |a, p| {
            a.ko.platform(p, &a.number, a.prev.as_ref(), &a.course.stations[0].stop, -a.course.dir, far);
        })
    };
    let (back_platform, far_back_platform) = (back("platform-other", false), back("platform-far-back", true));
    let hangang = m.make_if(dangsan, "hangang", (384, 576), PLAIN, |a, p| a.park(p, a.course.dir));
    let far_hangang = m.make_if(dangsan, "hangang-back", (384, 576), PLAIN, |a, p| a.park(p, -a.course.dir));
    let exit = match nine {
        Some(n) => n.exit,
        None => m.make("exit", (1024, 256), 1.18, |a, p| a.ko.exit(p, false)),
    };
    let far_exit = m.make_if(jayang, "exit-park", (1024, 256), 1.18, |a, p| a.ko.exit(p, true)).unwrap_or(exit);
    let waiting = m.make_if(oksu3, "waiting", (1280, 160), PLAIN, Art::waiting);
    let daiso = m.make_if(oksu3 || oksu_rail, "daiso", (1280, 224), PLAIN, Art::daiso);
    let office = m.make_if(oksu_rail, "station-office", (960, 240), PLAIN, Art::office);
    let yongsan_transfer = m.make_if(oksu_rail, "transfer-notice", (480, 736), PLAIN, Art::yongsan_transfer);
    let map = m.make("map", (2048, 512), 0.79, Art::map);
    let led = m.boxed("led", 1280, 360, 1.05, led);
    let far_led = (across || alone).then(|| {
        let board = FarBoard::new(c, st, korail);
        m.boxed("led-back", 1280, 360, 1.05, Box::new(move |p| board.paint(p)))
    });
    let disc_plate = code == "P144-1";
    let stop_size = (256, if disc_plate { 256 } else { 320 });
    let stop = m.make("stop", stop_size, 0.74, move |a, p| {
        let (w, h) = (stop_size.0 as f64, stop_size.1 as f64);
        stop_plate(p, w, h, &a.st.stop.name, a.line.train.count, disc_plate, a.korail);
    });
    let has_guide = !disc_plate && st.siding.as_deref() != Some("bypass");
    let indicator = m.make_if(has_guide, "stop-guide", GUIDE_SIZE, 1.3, |_, p| {
        stop_display(p, GUIDE_SIZE.0 as f64, GUIDE_SIZE.1 as f64, None, false);
    });
    // Seoul City's 2023 pilot at City Hall uses separate decals bonded to the glass.
    let city_glass = city_hall.then(|| CityGlass {
        name: m.make("arrival-sticker", (512, 196), PLAIN, Art::city_name),
        gap: m.make("platform-gap", (512, 302), PLAIN, Art::city_gap),
    });
    let car = m.make("car", (512, 160), 0.72, Art::car);
    let operator = m.make("operator", (640, 174), 0.73, Art::operator);
    let header_size = if kh { (1024, 172) } else { (768, 128) };
    let header = match nine {
        Some(n) => n.header,
        None => m.make("header", header_size, PLAIN, |a, p| a.header(p, a.prev.as_ref(), a.next.as_ref())),
    };
    let uline = route.starts_with("Kj") && code.starts_with('U');
    let head_map = m.make_if(uline, "head-map", (1024, 150), PLAIN, Art::head_map);
    let far_header = match nine {
        Some(n) => n.far_header,
        None => m
            .make_if(
                kh || dangsan || directional || matches!(route, "Kg" | "Kb") || route.starts_with("Ko") || matches!(route, "Ka" | "Ki") && !st.outside,
                "farHeader",
                header_size,
                PLAIN,
                |a, p| a.header(p, a.next.as_ref(), a.prev.as_ref()),
            )
            .unwrap_or(header),
    };
    // Behind the refuge track the arrow turns over, not the direction.
    let refuge_headers = refuge.then(|| {
        [
            m.make("header-refuge", header_size, PLAIN, |a, p| a.ko.header(p, -a.toward, a.prev.as_ref(), a.next.as_ref())),
            m.make("farHeader-refuge", header_size, PLAIN, |a, p| a.ko.header(p, -a.toward, a.next.as_ref(), a.prev.as_ref())),
        ]
    });
    let gangnam_guide = m.make_if(gangnam, "gangnamGuide", (1280, 256), PLAIN, |a, p| a.ko.gangnam_guide(p, a.course.dir, a.toward));
    let transfer_down = m.make_if(route == "K8" && matches!(code, "811" | "820"), "transferDown", (1536, 256), PLAIN, |a, p| a.ko.transfer_down(p));
    let wayfinding = (kh && st.outside).then(|| {
        let mut i = 0;
        ["direction0", "direction1", "direction2", "direction3"].map(|id| {
            let n = i;
            i += 1;
            m.make(id, (1024, 192), PLAIN, move |a, p| a.wayfinding(p, n))
        })
    });
    let gaehwa = route == "K9" && code == "901";
    let noryangjin = code == "136" && c.track.han.is_some();
    let lift_name = m.make_if(noryangjin, "lift-name", (768, 272), PLAIN, Art::lift_name);
    let exterior = if dangsan {
        m.make("exterior", (1120, 160), PLAIN, |a, p| {
            p.set_fill_style(hex(0x342f31));
            p.fill_rect(0., 0., 1120., 160.);
            a.text(p, "당산", 338., 80., 106., WHITE, 268., BOLD);
            a.text(p, "Dangsan", 707., 89., 68., WHITE, 398., BOLD);
        })
    } else if gaehwa {
        m.make("exterior", (1280, 256), PLAIN, Art::gaehwa_face)
    } else if square {
        m.make("exterior", (800, 160), PLAIN, |a, p| {
            p.set_fill_style(hex(0xe6e7e4));
            p.fill_rect(0., 0., 800., 160.);
            a.text(p, "8호선 남위례역", 400., 84., 116., hex(0x34393b), 770., BOLD);
        })
    } else if noryangjin {
        m.make("exterior", (1280, 168), PLAIN, Art::noryangjin_face)
    } else if (kh
        || matches!(route, "Kk" | "Kp")
        || route == "Kd" && (plain_face(code) || code == "K265")
        || jayang
        || station_house(route, code)
        || arex_shed(route, code))
        && st.outside
    {
        m.make("exterior", (1280, 256), PLAIN, |a, p| a.ko.station_face(p))
    } else {
        name
    };
    let geumjeong = (st.layout.as_deref() == Some("twin")
        && (matches!(route, "K1S" | "K1D") && code == "P149" || route == "K4" && code == "443"))
        .then(|| geumjeong_signs::signs(&mut m));
    let geumjeong_sos = m.make_if(geumjeong.is_some(), "gj-sos", (256, 256), PLAIN, |a, p| {
        p.set_fill_style(hex(0xad2332));
        p.fill_rect(0., 0., 256., 256.);
        a.text(p, "SOS", 128., 37., 44., WHITE, 156., BOLD);
        p.fill_path(&Outline::svg(
            "M83 75L102 65L128 96L114 113Q125 134 148 143L164 128L195 151L184 172Q168 188 121 155Q80 124 77 89Z",
        ));
        a.text(p, "비상통화", 128., 215., 41., WHITE, 229., BOLD);
    });
    let dangsan_transfer = m.make_if(dangsan, "transfer-nine", (1224, 160), PLAIN, |a, p| {
        p.set_fill_style(WHITE);
        p.fill_rect(0., 0., 1224., 160.);
        arrow(p, 73., 80., -js::PI / 2., 49., INK);
        Art::badge(p, 222., 80., 57., hex(0x8b7448));
        a.text(p, "9", 222., 80., 84., WHITE, 89., BOLD);
        p.set_fill_style(hex(0x8b7448));
        p.fill_rect(297., 0., 328., 160.);
        a.text(p, "개화 · 김포공항", 461., 31., 35., WHITE, 300., BOLD);
        a.text(p, "Gaehwa     Gimpo Intl Airport", 461., 66., 18., WHITE, 300., BOLD);
        a.text(p, "여의도 · 중앙보훈병원", 461., 103., 32., WHITE, 300., BOLD);
        a.text(p, "Yeouido     VHS Medical Center", 461., 137., 18., WHITE, 300., BOLD);
        a.text(p, "갈아타는 곳", 923., 54., 78., INK, 532., BOLD);
        a.text(p, "Transfer   换乘   乗り換え", 923., 124., 35., INK, 524., BOLD);
    });
    let warning = m.make_if(gaehwa || dangsan || matches!((route, code), ("K2", "212") | ("K6", "648")), "warning", (512, 152), PLAIN, Art::warning);
    let network_map = m.make_if(nine_head(route, st.outside) || route == "Km", "network", (512, 384), PLAIN, |_, p| network(p));
    let nine_glass = nine_head(route, st.outside);
    let poem = m.make_if(nine_glass && matches!(code, "904" | "928"), "verse", (256, 384), PLAIN, |_, p| verse(p));
    let gate_ad = (nine_glass && matches!(code, "904" | "908" | "918"))
        .then(|| [m.make("gate-ad", GATE_NOTICE, PLAIN, |_, p| gate_notice(p)), m.make("gate-box", GATE_BOX, 1.25, |_, p| gate_box(p))]);
    let rim = matches!(route, "K5" | "K5M" | "K6" | "K7" | "K8") && door_finish(route, code).is_some_and(|d| d.rim.is_some());
    let caution = m.make_if(nine_head(route, st.outside) || route == "Ke" || rim, "caution", (512, 128), PLAIN, Art::caution);
    let four = campaigns(code);
    let ads = [("poster0", four[0]), ("poster1", four[1]), ("poster2", four[2]), ("poster3", four[3])]
        .map(|(id, i)| {
            let key = m.make(id, (512, 512), 0.9, move |_, p| design(p, i));
            m.sheets.last_mut().unwrap().poster = Some(i);
            key
        });
    let tower_ad = m.make_if(gangnam, "tower", (512, 864), 1.17, Art::tower_ad);
    let yongsan = st.stop.name == "용산";
    let mall = m.make_if(yongsan, "mall", (768, 320), PLAIN, Art::mall);
    let store = m.make_if(yongsan, "store", (512, 196), PLAIN, Art::store);

    let kyeong = route == "Kh" && ky_face(code);
    let suin = kyeong || route == "Kd" && suin_gate(code);
    let entrance = if route == "Kp" {
        m.make("entrance", (1280, 256), PLAIN, |a, p| a.ko.entrance(p))
    } else if suin {
        m.make("entrance", (1280, 160), PLAIN, |a, p| a.ko.suin_gate(p))
    } else {
        exterior
    };
    let pylon = if suin && (kyeong || pylons(code)) || matches!(route, "K1" | "K1S" | "K1D" | "K1G") && name_blades(code) {
        Some((256, 1080))
    } else {
        (route == "Kk" && st.outside).then_some((160, 1080))
    };
    let pylon = pylon.map(|size| m.make("pylon", size, PLAIN, |a, p| a.ko.pylon(p)));
    let disc = (route == "Kd" && discs(code)).then(|| {
        [
            m.make("disc-prev", (256, 352), PLAIN, |a, p| a.ko.disc(p, a.prev.as_ref())),
            m.make("disc-next", (256, 352), PLAIN, |a, p| a.ko.disc(p, a.next.as_ref())),
        ]
    });
    let charts = matches!(route, "K5" | "K5M" | "K6").then(|| Charts {
        network: m.make(NETWORK.0, NETWORK.1, NETWORK.2, |_, p| platform_charts::network(p)),
        guide: m.make(GUIDE.0, GUIDE.1, GUIDE.2, |_, p| platform_charts::guide(p)),
        sos: m.make(SOS.0, SOS.1, SOS.2, |_, p| platform_charts::sos(p)),
        screen: m.make(SCREEN.0, SCREEN.1, SCREEN.2, |_, p| platform_charts::screen(p)),
    });
    let islands = nine.and_then(|n| n.islands);
    let island = |pick: fn(&IslandSigns) -> SignKey| islands.as_ref().map(pick);
    let keys = sheets.iter().map(|s| s.key).collect();
    match queue {
        Some(queue) => queue.append(&mut sheets),
        None => paint_all(kit, &sheets),
    }
    Signs {
        name,
        opposite,
        inward,
        plaque: art.plaque.clone(),
        column: art.column.clone(),
        city_glass,
        exterior,
        entrance,
        pylon,
        disc,
        lift_name,
        warning,
        caution,
        geumjeong,
        geumjeong_sos,
        dangsan_transfer,
        store,
        mall,
        ads,
        tower_ad,
        gangnam_guide,
        transfer_down,
        network_map,
        charts,
        poem,
        gate_ad,
        boards,
        roof_name,
        line1_entrance,
        pole,
        far_pole,
        upright,
        platform,
        far_platform,
        back_platform,
        far_back_platform,
        hubs,
        across: None,
        hangang,
        far_hangang,
        exit,
        far_exit,
        waiting,
        daiso,
        office,
        yongsan_transfer,
        map,
        led,
        far_led,
        stop,
        indicator,
        car,
        operator,
        header,
        far_header,
        refuge_headers,
        head_map,
        wayfinding,
        nine_screen: nine.and_then(|n| n.screen),
        nine_far_screen: nine.and_then(|n| n.far_screen),
        nine_grades: nine.and_then(|n| n.grades),
        nine_local_name: island(|i| i.local_name),
        nine_express_name: island(|i| i.express_name),
        nine_far_local_name: island(|i| i.far_local_name),
        nine_far_express_name: island(|i| i.far_express_name),
        nine_local_header: island(|i| i.local_header),
        nine_express_header: island(|i| i.express_header),
        nine_far_local_header: island(|i| i.far_local_header),
        nine_far_express_header: island(|i| i.far_express_header),
        nine_local_platform: island(|i| i.local_platform),
        nine_express_platform: island(|i| i.express_platform),
        nine_far_local_platform: island(|i| i.far_local_platform),
        nine_far_express_platform: island(|i| i.far_express_platform),
        nine_local_band: island(|i| i.local_band),
        nine_express_band: island(|i| i.express_band),
        korail,
        flush_header,
        guide: Guide {
            at: st.d,
            entrance: st.half + c.half_train,
            flash_error: korail && among(route, "134"),
            bar: route.starts_with("K1") && code == "135" && c.dir < 0.,
            calls: calls(st),
            shown: None,
        },
        keys,
        kit: kit.clone(),
    }
}

#[cfg(test)]
impl Signs {
    /// Plain materials under the names of the web fields, `sign-farHeader`,
    /// for tests of the stations that hang the signs.
    #[allow(dead_code)]
    pub(crate) fn stand_in(kit: &Arc<Surfaces>, nine: bool) -> Self {
        let key = |name: &str| kit.set(name, crate::material::Material::basic());
        Self {
            name: key("sign-name"),
            opposite: key("sign-opposite"),
            inward: None,
            plaque: None,
            column: None,
            city_glass: None,
            exterior: key("sign-exterior"),
            entrance: key("sign-entrance"),
            pylon: Some(key("sign-pylon")),
            disc: Some([key("sign-disc-prev"), key("sign-disc-next")]),
            lift_name: Some(key("sign-liftName")),
            geumjeong: Some(std::array::from_fn(|i| GeumjeongSign {
                left: key(&format!("sign-gj-left-{i}")),
                right: key(&format!("sign-gj-right-{i}")),
                name: key(&format!("sign-gj-name-{i}")),
                header: key(&format!("sign-gj-header-{i}")),
            })),
            geumjeong_sos: Some(key("sign-geumjeongSos")),
            dangsan_transfer: Some(key("sign-dangsanTransfer")),
            warning: Some(key("sign-warning")),
            caution: Some(key("sign-caution")),
            store: Some(key("sign-store")),
            mall: Some(key("sign-mall")),
            ads: [0, 1, 2, 3].map(|i| key(&format!("sign-ad{i}"))),
            tower_ad: Some(key("sign-towerAd")),
            gangnam_guide: Some(key("sign-gangnamGuide")),
            transfer_down: Some(key("sign-transferDown")),
            network_map: None,
            charts: None,
            poem: None,
            gate_ad: None,
            boards: None,
            roof_name: Some(key("sign-roofName")),
            line1_entrance: Some(key("sign-line1Entrance")),
            pole: key("sign-pole"),
            far_pole: key("sign-farPole"),
            upright: None,
            platform: key("sign-platform"),
            far_platform: Some(key("sign-farPlatform")),
            back_platform: Some(key("sign-backPlatform")),
            far_back_platform: Some(key("sign-farBackPlatform")),
            hubs: None,
            across: None,
            hangang: Some(key("sign-hangang")),
            far_hangang: Some(key("sign-farHangang")),
            exit: key("sign-exit"),
            far_exit: key("sign-farExit"),
            waiting: Some(key("sign-waiting")),
            daiso: Some(key("sign-daiso")),
            office: Some(key("sign-office")),
            yongsan_transfer: Some(key("sign-yongsanTransfer")),
            map: key("sign-map"),
            led: key("sign-led"),
            far_led: None,
            stop: key("sign-stop"),
            indicator: Some(key("sign-indicator")),
            car: key("sign-car"),
            operator: key("sign-operator"),
            header: key("sign-header"),
            far_header: key("sign-farHeader"),
            refuge_headers: None,
            head_map: Some(key("sign-headMap")),
            wayfinding: Some([0, 1, 2, 3].map(|i| key(&format!("sign-wayfinding{i}")))),
            nine_screen: None,
            nine_far_screen: None,
            nine_grades: None,
            nine_local_name: nine.then(|| key("sign-nineLocalName")),
            nine_express_name: nine.then(|| key("sign-nineExpressName")),
            nine_far_local_name: nine.then(|| key("sign-nineFarLocalName")),
            nine_far_express_name: nine.then(|| key("sign-nineFarExpressName")),
            nine_local_header: nine.then(|| key("sign-nineLocalHeader")),
            nine_express_header: nine.then(|| key("sign-nineExpressHeader")),
            nine_far_local_header: nine.then(|| key("sign-nineFarLocalHeader")),
            nine_far_express_header: nine.then(|| key("sign-nineFarExpressHeader")),
            nine_local_platform: nine.then(|| key("sign-nineLocalPlatform")),
            nine_express_platform: nine.then(|| key("sign-nineExpressPlatform")),
            nine_far_local_platform: nine.then(|| key("sign-nineFarLocalPlatform")),
            nine_far_express_platform: nine.then(|| key("sign-nineFarExpressPlatform")),
            nine_local_band: nine.then(|| key("sign-nineLocalBand")),
            nine_express_band: nine.then(|| key("sign-nineExpressBand")),
            korail: false,
            flush_header: false,
            guide: Guide { at: 0., entrance: 20., flash_error: false, bar: false, calls: false, shown: None },
            keys: vec![],
            kit: kit.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Track;
    use crate::oracle::{course, line, web, Value};
    use crate::seoul::service::Service;
    use crate::texture::Image;
    use seoul_canvas::trace::{compare, NoPictures};

    fn check_panel(web: &Value, panel: &Option<Arc<Panel>>) {
        let Some(p) = panel else { return assert_eq!(*web, Value::Null) };
        let row = |(a, b, c): (f64, f64, u32)| [a, b, f64::from(c)].to_vec();
        assert_eq!((web["width"].num(), web["height"].num()), (p.width, p.height));
        assert_eq!(web["edge"].some().map(|v| v.num() as u32), p.edge);
        assert_eq!(web["enamel"].bool(), p.enamel);
        assert_eq!(web["panels"].some().map(Value::nums), p.panels.map(row));
        assert_eq!(web["stripe"].some().map(Value::num), p.stripe.map(f64::from));
        assert_eq!(web["bands"].list().iter().map(Value::nums).collect::<Vec<_>>(), p.bands.iter().copied().map(row).collect::<Vec<_>>());
    }
    fn check_station(web: &Value, s: &Signs, sheets: &[Sheet], errors: &mut Vec<String>) -> usize {
        let key = |name: &str| match name {
            "name" => Some(s.name),
            "opposite" => Some(s.opposite),
            "inner" => Some(s.name_inside(false, true)),
            "innerOpposite" => Some(s.name_inside(true, true)),
            "exterior" => Some(s.exterior),
            "entrance" => Some(s.entrance),
            "liftName" => s.lift_name,
            "warning" => s.warning,
            "caution" => s.caution,
            "roofName" => s.roof_name,
            "line1Entrance" => s.line1_entrance,
            "pylon" => s.pylon,
            "geumjeongSos" => s.geumjeong_sos,
            "dangsanTransfer" => s.dangsan_transfer,
            "store" => s.store,
            "mall" => s.mall,
            "towerAd" => s.tower_ad,
            "gangnamGuide" => s.gangnam_guide,
            "pole" => Some(s.pole),
            "farPole" => Some(s.far_pole),
            "upright" => s.upright,
            "poem" => s.poem,
            "platform" => Some(s.platform),
            "farPlatform" => s.far_platform,
            "backPlatform" => s.back_platform,
            "farBackPlatform" => s.far_back_platform,
            "hangang" => s.hangang,
            "farHangang" => s.far_hangang,
            "exit" => Some(s.exit),
            "farExit" => Some(s.far_exit),
            "waiting" => s.waiting,
            "daiso" => s.daiso,
            "office" => s.office,
            "yongsanTransfer" => s.yongsan_transfer,
            "map" => Some(s.map),
            "led" => Some(s.led),
            "farLed" => s.far_led,
            "stop" => Some(s.stop),
            "indicator" => s.indicator,
            "car" => Some(s.car),
            "operator" => Some(s.operator),
            "header" => Some(s.header),
            "farHeader" => Some(s.far_header),
            "headMap" => s.head_map,
            "nineLocalName" => s.nine_local_name,
            "nineExpressName" => s.nine_express_name,
            "nineFarLocalName" => s.nine_far_local_name,
            "nineFarExpressName" => s.nine_far_express_name,
            "nineLocalHeader" => s.nine_local_header,
            "nineExpressHeader" => s.nine_express_header,
            "nineFarLocalHeader" => s.nine_far_local_header,
            "nineFarExpressHeader" => s.nine_far_express_header,
            "nineLocalPlatform" => s.nine_local_platform,
            "nineExpressPlatform" => s.nine_express_platform,
            "nineFarLocalPlatform" => s.nine_far_local_platform,
            "nineFarExpressPlatform" => s.nine_far_express_platform,
            "transferDown" => s.transfer_down,
            "networkMap" => s.network_map,
            "nineScreen" => s.nine_screen,
            "nineFarScreen" => s.nine_far_screen,
            "nineGradeLeft" => s.nine_grades.map(|g| g[0]),
            "nineGradeRight" => s.nine_grades.map(|g| g[1]),
            "nineLocalBand" => s.nine_local_band,
            "nineExpressBand" => s.nine_express_band,
            _ => panic!("{name}"),
        };
        let names = web["names"].entries();
        for (field, name) in names {
            assert_eq!(key(field), Some(mat(name.text())), "{field} of {}", name.text());
        }
        // Nothing the web leaves out.
        let has = |name: &str| names.iter().any(|e| e.0 == name);
        for field in
            ["liftName", "warning", "store", "towerAd", "gangnamGuide", "farPlatform", "waiting", "office", "indicator", "nineLocalName", "upright", "poem"]
        {
            assert_eq!(key(field).is_some(), has(field), "{field}");
        }
        let keys = |v: &Value| v.list().iter().map(|n| mat(n.text())).collect::<Vec<_>>();
        assert_eq!(keys(&web["ads"]), s.ads);
        assert_eq!(keys(&web["wayfinding"]), s.wayfinding.map_or(vec![], |w| w.to_vec()));
        assert_eq!(web["korail"].bool(), s.korail);
        assert_eq!(web["flushHeader"].bool(), s.flush_header);
        assert_eq!(web["cityGlass"].some().map(|g| [&g["name"], &g["gap"]].map(|n| mat(n.text()))), s.city_glass.map(|g| [g.name, g.gap]));
        check_panel(&web["plaque"], &s.plaque);
        check_panel(&web["column"], &s.column);

        let list = web["list"].list();
        let sheet_names = |v: Vec<&str>| v.join(" ");
        assert_eq!(sheet_names(list.iter().map(|v| v["name"].text()).collect()), sheet_names(sheets.iter().map(|s| s.name.as_str()).collect()));
        for (web, sheet) in list.iter().zip(sheets) {
            let name = web["name"].text();
            assert_eq!(name, sheet.name);
            assert_eq!((web["width"].num(), web["height"].num()), (sheet.width as f64, sheet.height as f64), "{name}");
            assert_eq!((web["brightness"].num(), web["alphaTest"].num()), (sheet.brightness, sheet.alpha_test), "{name}");
            assert_eq!(web["side"].num(), 0., "{name}");
            assert_eq!(web["clear"].bool(), sheet.clear, "{name}");
            // Compared with the arrival board.
            if name.ends_with("_led") {
                continue;
            }
            let pen = Pen::new(sheet.width as f64, sheet.height as f64).traced();
            sheet.draw(&pen);
            // Hanyang University as its own boards spell it (docs/web-port-list.md).
            let mut ops = web["ops"].text().replace("漢陽大   ハニャンデ", "汉阳大学   ハニャンデ");
            if name.starts_with("209_") && (name.ends_with("_name") || name.ends_with("_reverse")) {
                ops = ops.replace("Hanyang University", "Hanyang Univ.");
            }
            let ops = serde_json::from_str(&ops).unwrap();
            if let Err(e) = compare(&pen, &ops, &NoPictures) {
                errors.push(format!("{name}: {e}"));
            }
        }
        list.len()
    }

    /// The display is drawn again only when its reading changes.
    fn check_guide(s: &mut Signs, sheets: &[Sheet], kit: &Surfaces, c: &Course, st: &Platform) {
        let Some(sheet) = sheets.iter().find(|sheet| Some(sheet.key) == s.indicator) else { return };
        assert!(!s.update_guide(st.d - 5., 0., 0.), "not painted yet");
        sheet.paint(kit);
        let picture = || kit.material(sheet.key).map.clone().unwrap().id;
        let first = picture();
        let calls = c.track.service.as_ref().is_none_or(|service| service.times.contains_key(&st.i));
        assert_eq!(s.update_guide(st.d - 5., 0., 0.), calls);
        assert_eq!(picture() != first, calls);
        assert!(!s.update_guide(st.d - 5., 0., 0.1), "the same reading");
        assert_eq!(s.update_guide(st.d, 0., 0.2), calls);
        kit.remove(&[sheet.key]);
    }

    fn network(web: &Value) -> Network {
        web["network"]["input"].list().iter().map(|l| Arc::new(line(l))).collect()
    }
    /// The same pixels and the same order of materials with and without threads.
    #[test]
    fn painting_together_changes_nothing() {
        let web = web("scene/signs");
        let net = network(&web);
        let (_, v) = web.entries().iter().find(|e| e.0 != "network").unwrap();
        let c = course(&v["input"]);
        let st = &c.stations[v["input"]["chosen"].nums()[0] as usize];
        let (one, all) = (Arc::new(Surfaces::default()), Arc::new(Surfaces::default()));
        let mut sheets = vec![];
        signs(&one, &c, st, &net, Box::new(|_| ()), Some(&mut sheets));
        sheets.iter().for_each(|s| {
            s.paint(&one);
        });
        signs(&all, &c, st, &net, Box::new(|_| ()), None);
        let pixels = |kit: &Surfaces, s: &Sheet| match &kit.material(s.key).map.as_ref().unwrap().image {
            Image::Canvas(c) => c.clone(),
            _ => panic!("{}", s.name),
        };
        for s in &sheets {
            assert!(pixels(&one, s).pixels() == pixels(&all, s).pixels(), "{}", s.name);
        }
        assert!(sheets.windows(2).all(|w| all.made(w[0].key, false) < all.made(w[1].key, false)));
    }
    /// `cargo test -p seoul-port --release -- --ignored --nocapture cost_of_the_signs`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_the_signs() {
        // Processor time of this thread, so other work on the machine counts
        // for little. Painting together can only be told by the clock.
        fn cpu() -> u64 {
            unsafe extern "C" {
                fn clock_gettime_nsec_np(id: u32) -> u64;
            }
            const THREAD_CPUTIME: u32 = 16;
            unsafe { clock_gettime_nsec_np(THREAD_CPUTIME) }
        }
        let start = std::time::Instant::now();
        let clock = || start.elapsed().as_nanos() as u64;
        let web = web("scene/signs");
        let net = network(&web);
        for (case, v) in web.entries().iter().filter(|e| e.0 != "network") {
            let c = course(&v["input"]);
            let st = &c.stations[v["input"]["chosen"].nums()[0] as usize];
            let kit = Arc::new(Surfaces::default());
            let least = |now: &dyn Fn() -> u64, f: &dyn Fn()| {
                let time = || {
                    let start = now();
                    f();
                    (now() - start) as f64 / 1e6
                };
                (0..12).map(|_| time()).fold(f64::MAX, f64::min)
            };
            let best = |f: &dyn Fn()| least(&cpu, f);
            let list = || {
                let mut sheets = vec![];
                signs(&kit, &c, st, &net, Box::new(|_| ()), Some(&mut sheets));
                sheets
            };
            let sheets = list();
            let plan = best(&|| drop(list()));
            let alone = || {
                sheets.iter().for_each(|s| {
                    s.paint(&kit);
                })
            };
            let (work, one) = (best(&alone), least(&clock, &alone));
            let all = least(&clock, &|| paint_all(&kit, &sheets));
            println!(
                "{case} {}: {} sheets, plan {plan:.2} ms, work {work:.1} ms; by the clock alone {one:.1} ms, together {all:.1} ms",
                st.stop.name,
                sheets.len()
            );
            if *case == web.entries().iter().find(|e| e.0 != "network").unwrap().0 {
                let mut each: Vec<_> = sheets.iter().map(|s| (best(&|| _ = s.paint(&kit)), s.name())).collect();
                each.sort_by(|a, b| b.0.total_cmp(&a.0));
                each.iter().take(10).for_each(|(ms, name)| println!("  {name} {ms:.2} ms"));
            }
        }
    }

    #[test]
    fn same_as_web() {
        let web = web("scene/signs");
        let net = network(&web);
        let kit = Arc::new(Surfaces::default());
        let (mut count, mut errors) = (0, vec![]);
        for (case, v) in web.entries().iter().filter(|e| e.0 != "network") {
            let mut c = course(&v["input"]);
            let output = v["output"].list();
            if let Some(calls) = v["input"]["calls"].some() {
                let times = calls.nums().into_iter().map(|i| (i as usize, Default::default())).collect();
                let track = Track { service: Some(Arc::new(Service { times, ..Service::default() })), ..(*c.track).clone() };
                Arc::get_mut(&mut c).unwrap().track = Arc::new(track);
            }
            for (i, web) in v["input"]["chosen"].nums().into_iter().zip(output) {
                let st = &c.stations[i as usize];
                let mut sheets = vec![];
                let mut s = signs(&kit, &c, st, &net, Box::new(|_| ()), Some(&mut sheets));
                check_guide(&mut s, &sheets, &kit, &c, st);
                let before = errors.len();
                count += check_station(web, &s, &sheets, &mut errors);
                errors[before..].iter_mut().for_each(|e| *e = format!("{case} {e}"));
            }
        }
        let shown = errors.iter().take(20).cloned().collect::<Vec<_>>().join("\n");
        assert!(errors.is_empty(), "{} of {count} sheets differ\n{shown}", errors.len());
        println!("{count} sheets");
    }
}
