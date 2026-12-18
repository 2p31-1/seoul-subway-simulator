//! Touch hosts (the iOS shell) draw every control as native UIKit buttons.
//! The engine HUD then shows information only: no clickable button art, no
//! keyboard hints, laid out inside the safe area minus the host's control
//! bands, and never shrunk below a legible size. The desktop HUD is unchanged
//! when `Drive::touch` is `None`.
use super::{Bold, Canvas, Center, H, Left, MINT, MUTED, Medium, ORANGE, PANEL, Right, W, WHITE};
use crate::{Drive, Route, Stop};

/// Set by the embedding host. Insets are physical pixels (top, left,
/// bottom, right): the larger of the safe area and the bands covered by the
/// host's own controls.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct TouchHud {
    pub insets: [f32; 4],
}

/// Physical pixels per design unit. Fit the 1280×720 design into the free
/// area, but keep text legible (≥ 0.6 pt per unit: 20-unit labels stay at
/// 12 pt or more) and never larger than the desktop cap. Corner clusters are
/// anchored independently, so a scale above the fit only pulls them inward.
pub(super) fn scale(width: u32, height: u32, scale_factor: f64, insets: [f32; 4]) -> f32 {
    let [top, left, bottom, right] = insets;
    let free_w = (width as f32 - left - right).max(1.);
    let free_h = (height as f32 - top - bottom).max(1.);
    let fit = (free_w / W as f32).min(free_h / H as f32);
    let pt = scale_factor.max(1.) as f32;
    fit.clamp(pt * 0.6, pt * 0.9)
}

/// How the driving clusters fit the free width at the touch scale.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Tier {
    /// Desktop arrangement: info and clock+status side by side on top.
    Wide,
    /// Clock under the status panel, two-line arrival banner bottom right.
    Compact,
    /// One left column: info on top; banner, status and speed at the bottom.
    Narrow,
    /// Too short for top and bottom clusters: one row on top with route,
    /// speed and, where they fit, status and clock.
    Strip { status: bool, clock: bool },
    /// Barely any height: speed, limit and notch only.
    Minimal,
}

/// Design units the top row needs: info 315 + clock 116 + status 248, with
/// 20-unit margins and gaps. Compact needs info 315 + status 248 on top and
/// speed 246 + banner 295 at the bottom.
pub(super) fn tier(width: f32, height: f32, insets: [f32; 4], scale: f32) -> Tier {
    let scale = scale.max(1e-3);
    let free = (width - insets[1] - insets[3]) / scale;
    let tall = (height - insets[0] - insets[2]) / scale;
    // Top cluster with advisories (~230) and bottom speed+banner (~230).
    // Speed panel 117 + 6-unit margins (strip rows are lifted by 14).
    if tall < 123. {
        return Tier::Minimal;
    }
    if tall < 470. {
        // Route 315 + speed 246 + status 248 + clock 116, 20-unit gaps.
        return Tier::Strip {
            status: free >= 889.,
            clock: free >= 1015.,
        };
    }
    if free >= 739. {
        Tier::Wide
    } else if free >= 603. {
        Tier::Compact
    } else {
        Tier::Narrow
    }
}

/// The arrival banner without keyboard hints; the host shows the buttons.
pub(super) fn stop_message(d: &Drive, r: &Route, stop: &Stop) -> String {
    if d.buzzer > 0. {
        format!("출발 부저  ·  {:.1}초", d.buzzer)
    } else if d.doors && d.auto_doors {
        format!("자동 닫힘까지  {:.1}초", d.dwell)
    } else if d.doors {
        "출입문 열림".into()
    } else if stop.d >= r.length - 1. {
        "종착역".into()
    } else if d.reverser == 0 {
        "역전기 중립".into()
    } else if d.reverser < 0 {
        "후진  ·  최고 5 km/h".into()
    } else if d.ato.is_some() {
        "ATO 운전 중".into()
    } else if d.notch < 0 {
        "제동 중".into()
    } else {
        "출발 가능".into()
    }
}

impl Canvas {
    /// Whether `units` of design height fit between the top and bottom
    /// insets. Full-height host panels leave no room: then cards are skipped
    /// (the host panel title already names route, station and time).
    fn fits_height(&self, units: f32) -> bool {
        let free = self.height as f32 - self.inset[0] - self.inset[2];
        free >= units * self.scale
    }

    /// Selector summary while the host shows the route, station and time
    /// pickers. Anchored to the top of the free area.
    pub(super) fn touch_selector(&mut self, r: &Route, stop: usize, d: &Drive) {
        if !self.fits_height(192.) {
            return;
        }
        self.anchor(0.5, 0.);
        self.panel(330, 20, 620, 172, 18, 0x0c1623, 238);
        self.panel(330, 20, 8, 172, 4, r.color, 255);
        self.label(Left(360..640), 52, 30., Bold, "운행 선택", WHITE);
        let time = if d.menu_digits.is_empty() {
            format!("{:02}:{:02}", d.menu_minutes / 60, d.menu_minutes % 60)
        } else {
            let padded = format!("{:_<4}", d.menu_digits);
            format!("{}:{}", &padded[..2], &padded[2..])
        };
        self.label(Right(650..922), 52, 30., Bold, &time, MINT);
        self.label(Left(360..922), 92, 25., Bold, &r.name, WHITE);
        self.label(Left(360..922), 122, 21., Medium, &r.title, MUTED);
        self.label(Left(360..560), 162, 26., Bold, &r.stops[stop].name, WHITE);
        self.label(Center(566..600), 162, 24., Medium, "→", MINT);
        self.label(
            Left(606..922),
            162,
            26.,
            Bold,
            &r.stops.last().unwrap().name,
            WHITE,
        );
    }

    /// Pause summary while the host shows the pause actions.
    pub(super) fn touch_pause(&mut self, drive: &Drive, route: &Route) {
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[3, 8, 18, 116]);
        }
        if !self.fits_height(128.) {
            return;
        }
        self.anchor(0.5, 0.);
        self.panel(390, 20, 500, 108, 18, 0x0c1623, 245);
        self.panel(414, 46, 8, 34, 4, route.color, 255);
        self.label(Left(436..660), 63, 34., Bold, "일시정지", WHITE);
        self.label(
            Center(410..870),
            106,
            22.,
            Medium,
            &format!(
                "{}  ·  {}  ·  {:.0} km/h",
                route.name,
                drive.camera_title(),
                drive.speed * 3.6
            ),
            MUTED,
        );
    }

    /// Two-line arrival banner for compact layouts: bottom right in
    /// `Compact`, above the status panel in the left column in `Narrow`.
    pub(super) fn touch_banner(&mut self, d: &Drive, r: &Route, stop: &Stop, tier: Tier) {
        if tier == Tier::Narrow {
            self.anchor(0., 1.);
            // Status panel sits at 527..573; stack the banner above it.
            self.shift(20. - 964., 437. - 620.);
        } else {
            self.anchor(1., 1.);
        }
        self.panel(964, 620, 295, 80, 13, PANEL, 231);
        self.label(Left(980..1243), 645, 25., Bold, &stop.name, WHITE);
        let accent = if d.doors || d.buzzer > 0. {
            ORANGE
        } else {
            MINT
        };
        self.label(
            Left(980..1243),
            680,
            20.,
            Medium,
            &stop_message(d, r, stop),
            accent,
        );
    }

    /// Speed, limit and notch in a 56-unit bar at the top of the free area,
    /// scaled down further if even that does not fit (speed has priority
    /// over legibility of everything else, which is dropped).
    pub(super) fn touch_minimal(&mut self, d: &Drive, limit: f32, notch: &str) {
        let pt = self.scale_factor.max(1.) as f32;
        let free = self.height as f32 - self.inset[0] - self.inset[2];
        self.scale = self.scale.min((free / 60.).max(pt * 0.4));
        self.anchor(0., 0.);
        let speed = d.speed * 3.6;
        self.panel(20, 2, 300, 56, 12, PANEL, 235);
        let danger = speed > limit as f64 + 0.5;
        let x = self.label(
            Left(34..130),
            30,
            40.,
            Bold,
            &format!("{speed:.0}"),
            if danger { ORANGE } else { WHITE },
        );
        self.label(Left(x + 5..190), 35, 18., Medium, "km/h", MUTED);
        self.panel(192, 7, 46, 46, 23, 0xf5584c, 255);
        self.panel(195, 10, 40, 40, 20, WHITE, 255);
        self.label(
            Center(197..233),
            30,
            21.,
            Bold,
            &format!("{limit:.0}"),
            PANEL,
        );
        let accent = if d.notch < 0 { ORANGE } else { MINT };
        self.panel(250, 15, 56, 30, 8, accent, 255);
        self.label(Center(253..303), 30, 21., Bold, notch, PANEL);
    }

    /// Help without the keyboard table: the host explains its own buttons.
    pub(super) fn touch_help(&mut self) {
        if !self.fits_height(76.) {
            return;
        }
        self.anchor(0.5, 0.);
        self.panel(440, 20, 400, 56, 14, PANEL, 238);
        self.label(Center(450..830), 48, 24., Bold, "조작 도움말", ORANGE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_free_width() {
        // iPad landscape 1180 pt @2x: full desktop row.
        assert_eq!(tier(2360., 1640., [0.; 4], 1.8), Tier::Wide);
        let s = 3. * 0.6;
        // iPhone landscape with a ~100 pt control column: compact.
        let compact = [0., 188. * 3., 0., 100. * 3.];
        assert_eq!(tier(2001., 1125., compact, s), Tier::Compact);
        // iPhone SE with lever and buttons both on the right: narrow.
        let narrow = [0., 188. * 3., 0., 282. * 3.];
        assert_eq!(tier(2001., 1125., narrow, s), Tier::Narrow);
        // iPhone SE landscape with a 174 pt bottom band: one top row.
        let short = [122. * 3., 0., 174. * 3., 104. * 3.];
        let strip = Tier::Strip {
            status: true,
            clock: false,
        };
        assert_eq!(tier(2001., 1125., short, s), strip);
        // Large-button SE cab: 38 pt between the bands at 2x.
        let tiny = [160. * 2., 0., 177. * 2., 104. * 2.];
        assert_eq!(tier(1334., 750., tiny, 1.2), Tier::Minimal);
    }

    #[test]
    fn touch_scale_stays_legible_and_capped() {
        // iPhone landscape 667×375 pt at 3x with notch and control bands.
        let s = scale(2001, 1125, 3., [0., 132., 600., 132.]);
        assert!((s / 3. - 0.6).abs() < 1e-6, "{s}");
        // iPad 1180×820 pt at 2x: the desktop cap applies.
        let s = scale(2360, 1640, 2., [48., 0., 40., 0.]);
        assert!((s / 2. - 0.9).abs() < 1e-6, "{s}");
        // In between the free area decides.
        let s = scale(1280 * 2, 720 * 2, 2., [0.; 4]);
        assert!((s - 1.8).abs() < 1e-6);
        let s = scale(1600, 900, 2., [0.; 4]);
        assert!((s - 1.25).abs() < 1e-6);
    }
}
