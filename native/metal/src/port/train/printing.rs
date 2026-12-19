//! src/train/printing.ts: the two textures of a train. The atlas holds
//! everything printed, the display everything that lights up.
use super::carriage_map::{ATLAS_HEIGHT, STRIP_HEIGHT};
use super::metro_display::SWITCH_REGION;
use crate::canvas::*;
use crate::lines::{Network, Stop};
use std::sync::Arc;

/// A stop as labels need it.
pub type StopLabel = Stop;
#[derive(Clone, Debug, Default)]
pub struct RunLabels {
    pub network: Option<Arc<Network>>,
    pub vehicle: Option<String>,
    pub calls: Option<Arc<[StopLabel]>>,
    pub type_: Option<String>,
    pub low_detail: bool,
    /// Seconds of the day, where the service has no clock of its own.
    pub clock: Option<f64>,
}

/// Pixels of a texture: x, y, width, height.
pub type Region = [f64; 4];
/// The same in texture coordinates, inside of the edge.
pub type Rect = [f64; 4];

const fn inside(r: Region, pad: f64, width: f64, height: f64) -> Rect {
    [(r[0] + pad) / width, (r[1] + pad) / height, (r[2] - pad * 2.) / width, (r[3] - pad * 2.) / height]
}
const fn each<const N: usize>(r: [Region; N], pad: f64, width: f64, height: f64) -> [Rect; N] {
    let mut out = [[0.; 4]; N];
    let mut i = 0;
    while i < N {
        out[i] = inside(r[i], pad, width, height);
        i += 1;
    }
    out
}
/// A struct with one rectangle per print, its regions in pixels and the
/// same as texture coordinates.
macro_rules! sheet {
    ($name:ident $regions:ident $rects:ident ($w:expr, $h:expr) {
        $($one:ident $pad:literal = $region:expr;)+ $([$many:ident; $n:literal] $mpad:literal = $list:expr;)*
    }) => {
        #[derive(Clone, Copy, Debug)]
        pub struct $name {
            $(pub $one: Rect,)+
            $(pub $many: [Rect; $n],)*
        }
        /// In pixels.
        pub const $regions: $name = $name { $($one: $region,)+ $($many: $list,)* };
        /// In texture coordinates.
        pub const $rects: $name = $name {
            $($one: inside($regions.$one, $pad, $w, $h),)+
            $($many: each($regions.$many, $mpad, $w, $h),)*
        };
    };
}
/// Equal fields in rows of `across`.
const fn fields<const N: usize>(at: [f64; 2], step: [f64; 2], size: [f64; 2], across: usize) -> [Region; N] {
    let mut out = [[0.; 4]; N];
    let mut i = 0;
    while i < N {
        out[i] = [at[0] + (i % across) as f64 * step[0], at[1] + (i / across) as f64 * step[1], size[0], size[1]];
        i += 1;
    }
    out
}

sheet!(Placard A PLACARD (2048., ATLAS_HEIGHT) {
    // AREX uses a door LCD, leaving the strip row for the two static posters.
    strip 2. = [0., 3328., 2048., STRIP_HEIGHT];
    airport_chart 2. = [0., 3328., 792., 396.];
    airport_map 2. = [792., 3328., 1256., 396.];
    lean 2. = [0., 3724., 264., 264.];
    maternity 2. = [264., 3724., 264., 264.];
    maternity_floor 2. = [528., 3724., 264., 264.];
    access_bar 2. = [792., 3724., 590., 130.];
    korail 2. = [1382., 3724., 544., 130.];
    metro_strip 2. = [792., 3854., 1256., 242.];
    destination 7. = [0., 0., 768., 192.];
    service 2. = [768., 0., 256., 192.];
    number 16. = [1024., 0., 480., 192.];
    emblem 2. = [1504., 0., 192., 192.];
    line 2. = [1696., 0., 352., 192.];
    operator 2. = [896., 384., 384., 128.];
    doornote 2. = [0., 192., 256., 320.];
    map 2. = [256., 192., 640., 320.];
    access 2. = [896., 192., 384., 192.];
    call 2. = [1280., 192., 224., 320.];
    caution 2. = [1504., 192., 64., 320.];
    label 2. = [1568., 192., 480., 192.];
    tail_number 16. = [1568., 384., 480., 128.];
    set_number 2. = [1024., 1024., 236., 320.];
    cab_number 2. = [1260., 1024., 788., 512.];
    cab_strip 2. = [0., 2560., 1024., 256.];
    status 2. = [1024., 2560., 512., 256.];
    staff 2. = [1536., 2560., 512., 256.];
    run_sheet 2. = [0., 2816., 400., 512.];
    turn_label 2. = [400., 2816., 520., 88.];
    button_label 2. = [400., 2904., 520., 92.];
    lock_label 2. = [400., 2996., 520., 104.];
    register 2. = [400., 3100., 520., 228.];
    notch 2. = [920., 2816., 144., 512.];
    safety 2. = [1064., 2816., 560., 160.];
    key 2. = [1064., 2976., 560., 160.];
    driver 2. = [1064., 3136., 560., 192.];
    door_label 2. = [1624., 2816., 424., 224.];
    breakers 2. = [1624., 3040., 424., 288.];
    [ad; 8] 5. = fields([0., 512.], [1024., 512.], [1024., 512.], 2);
    [woojin; 8] 2. = fields([1024., 1024.], [256., 256.], [256., 256.], 4);
    // Line 9 uses LCDs over its doors, leaving the metro_strip area free.
    // `door9_1` of the web is the first.
    [door9; 8] 2. = fields([792., 3854.], [314., 121.], [314., 105.], 4);
    [switch; 6] 2. = fields([1024., 2560.], [170., 128.], [170., 128.], 3);
});
// On 223 the map is above the windows and the doors have LCDs. Reuse
// the KORAIL metro_strip area for the small prints on the inter-car wall.
sheet!(AirportPlacard AIRPORT_LABELS AIRPORT_PLACARD (2048., ATLAS_HEIGHT) {
    maker 2. = [792., 3854., 222., 124.];
    controller 2. = [792., 3978., 222., 118.];
    cctv 2. = [1014., 3854., 281., 176.];
    panto 2. = [1014., 4030., 184., 66.];
    intercom 2. = [1295., 3854., 285., 242.];
    extinguisher 2. = [1580., 3854., 305., 242.];
    priority_floor 2. = [1885., 3854., 163., 242.];
});
sheet!(Screen D SCREEN (1152., 628.) {
    speed 2. = [0., 0., 512., 340.];
    consist 2. = [512., 0., 512., 340.];
    travel 2. = [0., 340., 1024., 288.];
    door_lcd 2. = [0., 340., 512., 288.];
    door_ad 2. = [512., 340., 512., 288.];
    door_ad5 2. = [512., 340., 512., 224.];
    end_led5 2. = [512., 564., 512., 64.];
    speed_readout 2. = [1024., 214., 128., 60.];
    car 2. = [1024., 0., 128., 94.];
    hotline 2. = [1024., 94., 128., 34.];
    car_label 2. = [1024., 128., 128., 64.];
    changeover 2. = [512. + SWITCH_REGION[0], SWITCH_REGION[1], SWITCH_REGION[2], SWITCH_REGION[3]];
    [indicator; 6] 2. = fields([1024., 192.], [21., 0.], [21., 22.], 6);
    [dial; 3] 2. = fields([1024., 274.], [0., 118.], [118., 118.], 1);
});
