//! src/scene/ttukseom.ts
use super::geometry::*;
use super::land::Surface;
use super::park_bikes::bike_rack;
use super::road_models::{road_body, RoadVehicle};
use super::road_network::{Edit, Road, RoadKind, RoadNetwork};
use super::seoul_facades::tree;
use super::street_finish::{lamp_pool, LED};
use super::verge::verge_land;
use crate::canvas::{canvas_map, css, Align, Blend, Cap, Font, Gradient, Ink, Join, Pen, Stack};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{mat, Mat, Material, Side};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

// The 64 m raster includes the top of the ramps as well as the water.
// Lower the park below the ramps, keeping the bank, the swimming pools
// and the riverside plaza on a common terrace. Its height is an estimate.
pub fn ttukseom_ground(x: f64, z: f64, h: f64, shore: f64) -> f64 {
    if x < 7000. || x > 8450. || z < 3620. || z > 4340. || shore <= 8. || !shore.is_finite() {
        return h;
    }
    // Start the fall to the terrace at the park access lane, not at the
    // expressway. Otherwise a five-metre air gap opens below road 85960686.
    let north = 3659. + (x - 7100.) * 0.302;
    let inside = smoothstep(7000., 7190., x)
        * (1. - smoothstep(8260., 8450., x))
        * smoothstep(north, north + 45., z)
        * (1. - smoothstep(246., 298., shore));
    let rise = js::min(1., (shore - 8.) / 22.);
    mix(h, 6.5 + 3.5 * rise, inside)
}
type Ground<'a> = &'a (dyn Fn(f64, f64) -> f64 + Send + Sync);
const SANS: Stack = &["sans-serif"];
const VEHICLES: Mat = mat("Seoul road vehicles");
const PATHS_LAYER: Mat = mat("Ttukseom paths");
const POOLS: Mat = mat("Ttukseom pools");
const POOL_ENTRY: Mat = mat("Ttukseom pool entry");
const CYCLEWAY: Mat = mat("Jabeolle cycleway");
const TAU: f64 = js::PI * 2.;
// OSM 596546874, 586051153 and 367062779. The red path runs inside
// the bank. 552615435 and 1200996059 are the separate pedestrian paths.
const BIKE: &[[f64; 2]] = &[
    [7158., 3700.],
    [7232., 3749.],
    [7305., 3803.],
    [7362., 3841.],
    [7396., 3861.],
    [7510., 3922.],
    [7631., 3994.],
    [7651., 4011.],
    [7690., 4029.],
    [7750., 4052.],
    [7789., 4072.],
    [7870., 4105.],
    [7965., 4139.],
    [8181., 4205.],
    [8350., 4249.],
];
const BACK: &[[f64; 2]] = &[
    [7232., 3749.],
    [7275., 3761.],
    [7510., 3832.],
    [7573., 3856.],
    [7606., 3861.],
    [7646., 3854.],
    [7671., 3852.],
    [7689., 3853.],
    [7719., 3859.],
    [7732., 3864.],
    [7760., 3885.],
    [7775., 3902.],
    [7791., 3925.],
    [7824., 3940.],
    [7846., 3948.],
    [7878., 3952.],
    [7942., 3949.],
    [8004., 3950.],
    [8033., 3954.],
    [8099., 3970.],
    [8153., 3987.],
    [8175., 3999.],
    [8207., 4027.],
    [8240., 4068.],
    [8255., 4082.],
    [8269., 4091.],
    [8287., 4099.],
    [8350., 4118.],
];
const PROMENADE: &[[f64; 2]] = &[[7320., 3816.], [7318., 3819.], [7379., 3856.], [7464., 3903.], [7622., 3993.]];
const STATION_PATH: &[[f64; 2]] =
    &[[7554., 3944.], [7604., 3974.], [7638., 3989.], [7732., 4036.], [7782., 4059.], [7967., 4131.], [8009., 4152.]];
// Landward ends of the gangways at the Hangang Bus terminal, OSM
// 1419166022/23. Walkers cross the cycleway to reach stationPath.
const LANDINGS: &[[f64; 2]] = &[[7827., 4093.], [7843., 4099.]];
const PARKING: &[[f64; 2]] = &[[7884., 3927.], [7917., 3923.], [7962., 3928.], [8010., 3940.]];
const PATHS: &[&[[f64; 2]]] = &[
    &[[7253., 3761.], [7294., 3770.], [7477., 3827.], [7576., 3863.]],
    &[[7593., 3968.], [7611., 3924.], [7621., 3910.], [7632., 3902.], [7633., 3895.]],
    &[[7632., 3990.], [7629., 3962.], [7631., 3944.], [7640., 3924.], [7657., 3904.]],
    &[
        [7698., 3871.],
        [7682., 3886.],
        [7674., 3902.],
        [7672., 3919.],
        [7679., 3941.],
        [7685., 3949.],
        [7704., 3958.],
        [7726., 3959.],
        [7746., 3952.],
        [7751., 3943.],
        [7754., 3931.],
        [7745., 3910.],
    ],
    &[[7852., 3949.], [7879., 3963.], [8014., 4008.], [7965., 4139.]],
    &[[8085., 4030.], [8014., 4008.], [8033., 3954.]],
    &[[8234., 4082.], [8164., 4164.], [8152., 4196.]],
    &[[8211., 4171.], [8342., 4224.]],
];
// The bank facing follows the open water edge of OSM relation 152336.
// Keep the lower paved promenade inside this line, away from the ferries.
const BANK: &[[f64; 2]] = &[
    [7140., 3720.2],
    [7397., 3890.9],
    [7419.7, 3901.5],
    [7598.8, 4004.4],
    [7653.2, 4030.8],
    [7741.5, 4068.],
    [7779.3, 4088.4],
    [8029.2, 4180.4],
    [8142.4, 4214.3],
    [8314.4, 4258.1],
    [8360., 4268.6],
];
// Western part of OSM park 172203046, trimmed to the photographed
// bank. Some WorldCover crop pixels here would add paddy embankments.
static LAWN: LazyLock<Vec<[f64; 2]>> = LazyLock::new(|| {
    let mut line = vec![
        [7141., 3716.],
        [7177., 3640.],
        [7447., 3744.],
        [7561., 3783.],
        [7711., 3835.],
        [7767., 3836.],
        [7850., 3871.],
        [8031., 3932.],
        [8116., 3965.],
        [8197., 3981.],
        [8360., 4039.],
    ];
    line.extend(BANK.iter().rev().map(|[x, z]| [*x, z - 3.]));
    line
});
pub fn ttukseom_park(x: f64, z: f64) -> bool {
    if x < 7140. || x > 8360. || z < 3640. || z > 4266. {
        return false;
    }
    let lawn = &*LAWN;
    let mut inside = false;
    let mut j = lawn.len() - 1;
    for i in 0..lawn.len() {
        let [a, b] = lawn[i];
        let [u, w] = lawn[j];
        if (b > z) != (w > z) && x < a + (z - b) * (u - a) / (w - b) {
            inside = !inside;
        }
        j = i;
    }
    inside
}
// OSM 174866925, 807013767, 1101935754/55, 1103222085. The lazy
// river was aligned to the three footbridges using the June 2025 aerial.
const POOL: &[[f64; 2]] = &[[7837., 3950.], [7795., 4060.], [7966., 4125.], [8005., 4024.], [7992., 4019.], [7996., 4010.]];
const ADULT: &[[f64; 2]] = &[
    [7868., 4053.],
    [7868.8, 4055.4],
    [7876.7, 4078.],
    [7877.2, 4079.4],
    [7878.5, 4079.2],
    [7894.1, 4077.2],
    [7895.7, 4077.],
    [7895.8, 4075.4],
    [7896.6, 4055.7],
    [7896.7, 4053.8],
    [7899., 4054.6],
    [7905., 4054.],
    [7910., 4048.],
    [7904., 4038.],
    [7903., 4024.],
    [7899., 4020.],
    [7883., 4020.],
    [7868., 4012.],
    [7860., 4012.],
    [7846., 4027.],
    [7837., 4029.],
    [7826., 4027.],
    [7821., 4035.],
    [7824., 4036.],
    [7832., 4044.],
    [7836., 4045.],
    [7846., 4040.],
    [7853., 4041.],
    [7862., 4050.],
];
const CHILD: &[[f64; 2]] = &[
    [7907., 4002.],
    [7903., 4015.],
    [7906., 4018.],
    [7910., 4020.],
    [7929., 4015.],
    [7936., 4016.],
    [7944., 4013.],
    [7930., 4007.],
    [7909., 4001.],
];
const CURRENT: &[[f64; 2]] = &[
    [7832., 4018.],
    [7825., 4011.],
    [7830., 3998.],
    [7837., 3993.],
    [7839., 3981.],
    [7842., 3974.],
    [7848., 3971.],
    [7855., 3971.],
    [7862., 3977.],
    [7872., 3984.],
    [7884., 3984.],
    [7893., 3983.],
    [7899., 3989.],
    [7901., 3996.],
    [7897., 4007.],
    [7889., 4009.],
    [7882., 4008.],
    [7876., 4004.],
    [7870., 3999.],
    [7860., 3999.],
    [7852., 4002.],
    [7846., 4012.],
    [7839., 4017.],
];
const PARASOLS: &[&[[f64; 2]]] = &[
    &[[7817., 4040.], [7835., 4053.], [7847., 4046.], [7867., 4057.]],
    &[[7827., 3984.], [7836., 3968.], [7854., 3963.], [7880., 3978.]],
    &[[7916., 4078.], [7926., 4054.], [7922., 4042.], [7913., 4030.]],
    &[[7945., 4020.], [7940., 4032.], [7934., 4041.]],
];
/// Walk continuous chainage so signs, planting and benches keep their
/// spacing around bends instead of doubling up along the shorter links.
/// `place` gets the point, the heading and its number.
fn along(points: &[[f64; 2]], spacing: f64, mut place: impl FnMut(f64, f64, f64, usize)) {
    let mut d = spacing / 2.;
    let mut n = 0;
    for i in 1..points.len() {
        let [x, z] = points[i - 1];
        let (dx, dz) = (points[i][0] - x, points[i][1] - z);
        let l = js::hypot(&[dx, dz]);
        while d < l {
            place(x + dx * d / l, z + dz * d / l, js::atan2(dz, dx), n);
            n += 1;
            d += spacing;
        }
        d -= l;
    }
}

// Low planting inside the loop and between the riverside paths.
// Seoul landscape archive 05F01303Ba6000 and 07F01201Ac80000변화.
const GALLERY_BEDS: &[&[[f64; 2]]] = &[
    &[[7709., 3947.], [7716., 3933.], [7723., 3945.], [7715., 3945.]],
    &[[7727., 3943.], [7721., 3931.], [7736., 3936.], [7741., 3946.]],
    &[[7712., 3952.], [7726., 3949.], [7738., 3950.]],
    &[[7691., 4022.], [7701., 4026.], [7715., 4032.]],
    &[[7694., 4026.], [7704., 4030.], [7714., 4034.]],
];

// Compress the long oblique footprint into a single texture. Reducing
// the shear in UV space avoids allocating most of the map to open water.
const WEST: f64 = 7104.;
const NORTH: f64 = 3456.;
const WIDTH: f64 = 1280.;
const HEIGHT: f64 = 384.;
const SHEAR: f64 = 0.43;
pub(super) fn park_map(ctx: &Pen, w: f64, h: f64) {
    let rx = w / WIDTH;
    let rz = h / HEIGHT;
    ctx.set_transform(rx, -SHEAR * rz, 0., rz, -WEST * rx, (WEST * SHEAR - NORTH) * rz);
    ctx.set_line_join(Join::Round);
    ctx.set_line_cap(Cap::Round);
    let line = |points: &[[f64; 2]], color: Ink, breadth: f64, loop_: bool| {
        ctx.begin_path();
        for &[x, z] in points {
            ctx.line_to(x, z);
        }
        if loop_ {
            ctx.close_path();
        }
        if breadth != 0. {
            ctx.set_stroke_style(color);
            ctx.set_line_width(breadth);
            ctx.stroke();
        } else {
            ctx.set_fill_style(color);
            ctx.fill();
        }
    };
    let oval = |x: f64, z: f64, r: f64, fill: Ink, ry: f64| {
        ctx.set_fill_style(fill);
        ctx.begin_path();
        ctx.ellipse(x, z, r, ry, 0., 0., TAU);
        ctx.fill();
    };
    let rng = random(174866925.);
    line(&LAWN, css("#69783f"), 0., false);
    ctx.save();
    ctx.clip();
    for i in js::range(0., 6500.) {
        let x = WEST + rng.next() * WIDTH;
        let z = NORTH + SHEAR * (x - WEST) + rng.next() * HEIGHT;
        oval(
            x,
            z,
            1. + rng.next() * 14.,
            [css("#3c58122e"), css("#85764121"), css("#25481d20"), css("#bbb96520")][(i % 4.) as usize],
            1. + rng.next() * 10.,
        );
    }
    ctx.restore();
    let walk = css("#a09a88");
    let paving = css("#a7a79f");
    let stripe = css("#f8f4df");
    // OSM 552615436 station forecourt and small surface parking bays.
    line(
        &[
            [7732., 4036.],
            [7751., 3991.],
            [7776., 3900.],
            [7792., 3872.],
            [7816., 3858.],
            [7802., 3899.],
            [7829., 3907.],
            [7835., 3887.],
            [7845., 3876.],
            [7878., 3884.],
            [7855., 3949.],
            [7881., 3959.],
            [7878., 3966.],
            [7837., 3950.],
            [7793., 4064.],
        ],
        paving,
        0.,
        false,
    );
    line(
        &[
            [7618., 3812.],
            [7604., 3854.],
            [7645., 3849.],
            [7698., 3849.],
            [7734., 3862.],
            [7763., 3884.],
            [7776., 3900.],
            [7792., 3872.],
            [7816., 3858.],
            [7767., 3838.],
            [7696., 3838.],
        ],
        css("#737169"),
        0.,
        false,
    );
    line(
        &[[7862., 3935.], [7913., 3942.], [8007., 3945.], [8034., 3947.], [8035., 3943.], [7963., 3924.], [7915., 3918.], [7880., 3923.]],
        css("#777774"),
        0.,
        false,
    );
    for path in [&[[7616., 3846.], [7665., 3841.], [7697., 3844.]][..], &[[7796., 3856.], [7778., 3890.]], PARKING] {
        along(path, 2.6, |x, z, a, _| line(&[[x, z], [x - 5. * js::sin(a), z + 5. * js::cos(a)]], stripe, 0.24, false));
    }
    for path in PATHS {
        line(path, walk, 3.4, false);
    }
    line(&[[7694., 3952.], [7698., 3936.], [7698., 3913.], [7674., 3902.]], paving, 6., false);
    oval(7698., 3935., 8., paving, 8.);
    for [x, z] in [[7310., 3784.], [7332., 3796.], [7353., 3804.], [7398., 3822.], [7431., 3838.]] {
        line(&[[x - 10., z + 16.], [x + 10., z - 16.]], paving, 2.8, false);
    }
    for &bed in GALLERY_BEDS {
        line(bed, css("#807546"), 3.2, false);
        line(bed, css("#55672e"), 2.1, false);
    }
    // Grassy terraces and circular music fountain at the river stage.
    line(&[[8054., 3985.], [8171., 4010.], [8150., 4140.], [8178., 4205.], [8016., 4155.], [8058., 4120.]], css("#a59e89"), 0., false);
    line(&[[8060., 4059.], [8112., 4059.], [8160., 4074.], [8144., 4128.], [8102., 4118.], [8062., 4117.]], css("#779247"), 0., false);
    for arc in [
        &[[8060., 4061.], [8102., 4061.], [8134., 4067.], [8159., 4076.]][..],
        &[[8061., 4081.], [8081., 4077.], [8104., 4076.], [8134., 4080.], [8156., 4088.]],
        &[[8061., 4091.], [8102., 4089.], [8123., 4092.], [8151., 4101.]],
        &[[8061., 4100.], [8092., 4101.], [8115., 4106.], [8147., 4116.]],
        &[[8062., 4116.], [8094., 4115.], [8122., 4119.], [8144., 4125.]],
    ] {
        line(arc, paving, 2.5, false);
    }
    for r in [24., 22., 16., 15., 14.] {
        oval(8109., 4033., r, if r % 2. != 0. { css("#726c61") } else { paving }, r);
    }
    for i in js::range(0., 5.) {
        let a = TAU * i / 5.;
        line(&[[8109., 4033.], [8109. + js::cos(a) * 14., 4033. + js::sin(a) * 14.]], css("#736c62"), 0.75, false);
    }
    for i in js::range(0., 6.) {
        let mut arc = vec![];
        for j in js::range_to(0., 24.) {
            let a = -1.28 + j * 0.094;
            arc.push([8100. + (9. + i * 6.7) * js::sin(a), 4181. - (9. + i * 6.7) * js::cos(a)]);
        }
        line(&arc, if i % 2. != 0. { css("#969382") } else { paving }, 6.8, false);
    }
    line(
        &[
            [8208., 3993.],
            [8334., 4035.],
            [8337., 4040.],
            [8334., 4046.],
            [8307., 4050.],
            [8288., 4049.],
            [8264., 4044.],
            [8241., 4034.],
            [8221., 4021.],
            [8208., 4009.],
            [8203., 4003.],
            [8203., 3996.],
        ],
        css("#b46c51"),
        0.,
        false,
    );
    line(&[[8209., 4000.], [8242., 4012.], [8237., 4024.], [8226., 4019.]], css("#689596"), 0., false);
    line(&[[8250., 4013.], [8330., 4039.], [8292., 4043.], [8246., 4030.]], css("#66969d"), 0., false);
    line(POOL, css("#a19e93"), 0., false);
    ctx.save();
    ctx.clip();
    // Tile joints, wash marks and the shadow of the twin entrance canopies.
    ctx.translate(7837., 3950.);
    ctx.rotate(0.364);
    for i in js::range(0., 380.) {
        oval(
            rng.next() * 178.,
            rng.next() * 116.,
            rng.next() * 8.,
            if i % 2. != 0. { css("#78766625") } else { css("#ccc8b529") },
            rng.next() * 4.,
        );
    }
    for x in js::upto(0., 180., 2.5) {
        line(&[[x, 0.], [x, 120.]], css("#544f4822"), 0.18, false);
    }
    for z in js::upto(0., 120., 2.5) {
        line(&[[0., z], [180., z]], css("#544f4822"), 0.18, false);
    }
    ctx.restore();
    line(&[[7814., 3999.], [7821., 4002.]], css("#1e28243c"), 9.4, false);
    line(POOL, css("#878782"), 1., true);
    line(&[[7814., 4045.], [7823., 4052.], [7834., 4053.], [7856., 4065.], [7861., 4076.], [7810., 4061.]], css("#718246"), 0., false);
    line(&[[7917., 4069.], [7958., 4071.], [7964., 4088.], [7952., 4103.], [7923., 4095.]], css("#6d7843"), 0., false);
    line(CURRENT, css("#e8cf83"), 0., false);
    line(CURRENT, css("#98643f"), 9., true);
    line(CURRENT, css("#3b9db3"), 4.4, true);
    for basin in [ADULT, CHILD] {
        let shore: Vec<_> = contour(basin, 0.).iter().map(|p| [p.x, p.y]).collect();
        line(&shore, css("#258ab7"), 0., false);
        line(&shore, css("#ece7d9"), 2., true);
    }
    oval(7928., 4026., 10., css("#e9e9da"), 7.);
    oval(7928., 4026., 9., css("#66b5bd"), 6.);
    line(
        &[
            [7852., 3977.],
            [7848., 3976.],
            [7844., 3979.],
            [7844., 3986.],
            [7847., 3993.],
            [7850., 3993.],
            [7857., 3989.],
            [7863., 3989.],
            [7862., 3987.],
            [7859., 3985.],
        ],
        css("#91b7bc"),
        0.,
        false,
    );
    for road in [PROMENADE, STATION_PATH] {
        line(road, walk, 4.7, false);
    }
    for &[x, z] in LANDINGS {
        line(&[[x - 1., z + 2.5], [x + 5.6, z - 14.]], paving, 3.6, false);
    }
    for (n, route) in [
        BIKE,
        BACK,
        &[[7865., 3878.], [7824., 3940.], [7779., 4067.]],
        &[[7791., 3925.], [7740., 4048.]],
        &[[7575., 3864.], [7559., 3888.], [7545., 3922.], [7542., 3941.]],
    ]
    .into_iter()
    .enumerate()
    {
        line(route, stripe, 3.75, false);
        line(route, if n == 0 { css("#49413d") } else { css("#924633") }, 3.18, false);
        if n != 0 {
            ctx.set_line_dash(&[4., 4.]);
        }
        line(route, css("#e3ac44"), 0.32, false);
        ctx.set_line_dash(&[]);
        along(route, 50., |x, z, a, _| {
            ctx.save();
            ctx.translate(x, z);
            ctx.rotate(a);
            for s in [-1., 1.] {
                line(&[[s * 0.9, s * 0.8], [-s * 0.9, s * 0.8]], stripe, 0.21, false);
                line(&[[s * 0.3, s * 0.52], [s * 0.9, s * 0.8], [s * 0.3, s * 1.08]], stripe, 0.24, false);
            }
            ctx.restore();
        });
    }
    for &[x, _] in LANDINGS {
        ctx.save();
        let u = x + 1.8;
        ctx.translate(u, 4072. + (u - 7789.) * 33. / 81.);
        ctx.rotate(js::atan2(33., 81.));
        for i in js::range_to(-2., 2.) {
            line(&[[-1.69, i * 0.69], [1.69, i * 0.69]], stripe, 0.46, false);
        }
        ctx.restore();
    }
    // Dappled contact shade is also visible outside the short shadow frustum.
    planting(&mut |x, z, h| {
        for i in js::range(0., 4.) {
            let r = h * (0.66 - 0.1 * i);
            oval(x - h * 0.12, z + h * 0.12, r, css("#1a261526"), r);
        }
    });
    for group in PARASOLS {
        along(group, 4.1, |x, z, _, _| oval(x - 1., z + 1., 1.92, css("#1524344f"), 1.92));
    }
    for [x, z] in [[7933., 3995.], [7976., 4008.], [7986., 4038.], [7960., 4058.]] {
        oval(x - 2., z + 2., 9., css("#19202230"), 6.5);
    }
    // Mottled shadow beneath elevated road decks and the gallery.
    for path in [
        &[[7800., 3846.], [7751., 3980.], [7741., 3994.], [7721., 4003.], [7705., 3999.], [7691., 3984.], [7691., 3967.], [7695., 3952.]][..],
        &[[7840., 3824.], [7792., 3965.], [7754., 4058.]],
        &flat(LOOP),
        &flat(&EASTERN[..12]),
    ] {
        for j in js::range(0., 4.) {
            line(path, css("#1e1f2021"), 11. + j * 3., false);
        }
    }
    ctx.save();
    ctx.set_blend(Blend::SourceAtop);
    let noise = Pen::new(192., 192.);
    let mut pixels = vec![0; 192 * 192 * 4];
    for texel in pixels.chunks_exact_mut(4) {
        let g = if rng.next() < 0.5 { 0 } else { 255 };
        texel.copy_from_slice(&[g, g, g, (rng.next() * 31.).round_ties_even() as u8]);
    }
    noise.write_pixels(&pixels, 0, 0, 192);
    ctx.set_transform(1., 0., 0., 1., 0., 0.);
    ctx.set_fill_style(&noise.image());
    ctx.fill_rect(0., 0., w, h);
    ctx.restore();
}
/// `matrix.setPosition(p)`.
fn placed(m: Matrix4, p: Vector3) -> Matrix4 {
    *m.clone().set_position(p.x, p.y, p.z)
}
/// The plan of a ramp.
fn flat(path: &[[f64; 3]]) -> Vec<[f64; 2]> {
    path.iter().map(|[x, z, _]| [*x, *z]).collect()
}
fn planting(add: &mut dyn FnMut(f64, f64, f64)) {
    let seed = random(1199236925.);
    for path in [
        &[[7200., 3720.], [7270., 3768.], [7360., 3827.], [7516., 3916.], [7544., 3934.]][..],
        &[[7384., 3732.], [7491., 3785.], [7553., 3796.], [7625., 3817.]],
        &[[7885., 3943.], [7931., 3946.], [8034., 3952.], [8156., 3980.]],
        &[[7817., 3995.], [7825., 3976.], [7834., 3958.]],
        &[[7909., 3992.], [7881., 3982.], [7859., 3966.]],
        &[[7260., 3732.], [7476., 3804.], [7569., 3844.]],
        &[[7346., 3780.], [7500., 3820.], [7570., 3851.]],
        &[[7407., 3848.], [7484., 3886.], [7552., 3919.]],
        &[[7500., 3844.], [7560., 3864.]],
        &[[7604., 3894.], [7682., 3868.], [7745., 3898.]],
        &[[7625., 3980.], [7691., 4009.], [7717., 4015.]],
        &[[7621., 3933.], [7644., 3907.], [7663., 3930.], [7650., 3965.]],
        &[[7810., 4035.], [7837., 4058.], [7854., 4070.]],
        &[[7922., 4078.], [7952., 4080.], [7986., 4097.]],
        &[[7988., 4001.], [8026., 3962.], [8045., 3970.]],
        &[[8026., 4027.], [7993., 4108.]],
        &[[8055., 4039.], [8044., 4091.], [8025., 4135.]],
        &[[8183., 4057.], [8160., 4130.], [8208., 4168.]],
        &[[8152., 4011.], [8205., 4087.], [8318., 4125.]],
        &[[8303., 4152.], [8236., 4157.], [8188., 4195.]],
    ] {
        along(path, 7., |x, z, _, _| {
            let tx = x + seed.next() * 5. - 2.5;
            let tz = z + seed.next() * 5. - 2.5;
            add(tx, tz, 5. + seed.next() * 6.);
            if seed.next() < 0.53 {
                add(tx + seed.next() * 6. - 3., tz - 3. - seed.next(), 2. + seed.next() * 2.);
            }
        });
    }
    for [x, z] in [[7830., 4007.], [7839., 4012.], [7894., 3992.], [7891., 4004.]] {
        add(x, z, 6.8);
    }
    for [x, z, h] in [[7706., 3945., 6.1], [7727., 3927., 5.3], [7740., 3931., 4.8], [7725., 3953., 5.6]] {
        add(x, z, h);
    }
    for &bed in GALLERY_BEDS {
        along(bed, 1.42, |x, z, _, _| add(x, z, 1.29 + seed.next() * 0.59));
    }
}

static SEDAN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Sedan, true, None).bound()));
static SUV: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Suv, true, None).bound()));
fn parked(b: &Batch, ground: Ground) {
    if !b.kit.has(VEHICLES) {
        return;
    }
    let rng = random(552615436.);
    // Use the painted bays on the gentler part of the eastern lot. Fit
    // the wheel plane to the actual park slope and skip terrain creases.
    along(PARKING, 2.6, |u, w, a, _| {
        let cs = js::cos(a);
        let sn = js::sin(a);
        let x = u + 1.3 * cs - 2.5 * sn;
        let z = w + 1.3 * sn + 2.5 * cs;
        if x < 7944. || x > 7983. || rng.next() < 0.23 {
            return;
        }
        let dy = |dx: f64, dz: f64| (ground(x + dx, z + dz) - ground(x - dx, z - dz)) * 0.5;
        let mut fore = v3(-sn, dy(-sn, cs), cs);
        let mut side = v3(cs, dy(cs, sn), sn);
        if js::hypot(&[fore.y, side.y]) > 0.113 {
            return;
        }
        let up = *fore.clone().cross(side).normalize();
        let y = ground(x, z);
        for s in [-1., 1.] {
            for t in [-1.48, 1.48] {
                let h = ground(x + s * cs - t * sn, z + s * sn + t * cs);
                if js::abs(y + side.y * s + fore.y * t - h) > 0.065 {
                    return;
                }
            }
        }
        if rng.next() < 0.5 {
            fore.negate();
        }
        fore.normalize();
        side.cross_vectors(up, fore);
        let p = *Matrix4::new().make_basis(side, up, fore).set_position(x, y + 0.055, z);
        let shape = if rng.next() < 0.3 { &SUV } else { &SEDAN };
        b.add(shape, VEHICLES, &p, [0xd9dad8, 0x3a4143, 0xf1f1ec, 0x324052, 0xa3a5a9][(js::floor(rng.next() * 5.)) as usize]);
        b.add(&SHAPES.contact, Mat::SHADOW, &p, 0xffffff);
    });
}
/// The drape lies on the ground of the first batch that shows it, and
/// stays with the kit.
struct Drape(Arc<Geometry>);
// Use the same 32 m grid and diagonal as SeoulLand, including road cuts.
fn landscaping(b: &Batch, ground: Ground) {
    let layer = b.kit.memo.get(|| {
        let mut mesh = PlaneGeometry(&[WIDTH, 1024., WIDTH / 32., 32.]).rotate_x(-js::PI / 2.);
        for p in &mut mesh.vertices {
            let at = p.p();
            let (x, z) = (WEST + WIDTH / 2. + at.x, NORTH + 512. + at.z);
            p.set_p(v3(x, ground(x, z) + 0.034, z));
            p.uv = [((x - WEST) / WIDTH) as f32, (1. - (z - NORTH - SHEAR * (x - WEST)) / HEIGHT) as f32];
        }
        // The drape carries map-scale features. A second, metre-scale
        // texture keeps the ground from blurring at pedestrian height.
        let rng = random(172203046.);
        let grain = (0..128 * 128).map(|_| (152. + 103. * js::pow(rng.next(), 0.5)) as u8).collect();
        let mut matrix = Matrix3::default();
        matrix.set(WIDTH / 11., 0., 0., SHEAR * WIDTH / 11., -HEIGHT / 11., 0., 0., 0., 1.);
        let grain = Texture {
            mipmaps: true,
            mag: Filter::Linear,
            min: Filter::LinearMipLinear,
            fixed: Some(matrix),
            ..Texture::pixels(grain, 128, 128, Format::R8).repeating()
        };
        b.kit.set(
            "Ttukseom paths",
            Material {
                map: Some(Arc::new(canvas_map(3072., 960., park_map))),
                alpha_test: 0.48,
                ao_map: Some(Arc::new(grain)),
                ..Material::standard()
            },
        );
        Drape(Arc::new(mesh.compute_vertex_normals().bound()))
    });
    b.add(&layer.0, PATHS_LAYER, &Matrix4::new(), 0xffffff);
    let seed = random(940877919.);
    planting(&mut |x, z, h| {
        let y = ground(x, z);
        if y > 6.7 {
            tree(b, x, y + 0.04, z, h, &seed, h * (0.85 + 0.38 * seed.next()), true);
        }
    });
}

fn contour(points: &[[f64; 2]], offset: f64) -> Vec<Vector2> {
    let path = CatmullRomCurve3::with(points.iter().map(|[x, z]| v3(*x, 0., *z)).collect(), true, CurveType::Centripetal, 0.5);
    let n = points.len() * 4;
    let shift = |i: usize| {
        let (p, t) = (path.get_point(i as f64 / n as f64), path.get_tangent(i as f64 / n as f64));
        v2(p.x + t.z * offset, p.z - t.x * offset)
    };
    (0..n).map(shift).collect()
}
fn basins() -> Geometry {
    let mut lazy = Shape::from_points(&contour(CURRENT, 2.5));
    lazy.holes.push(Path::from_points(&contour(CURRENT, -2.5)));
    let mut baby = Shape::new();
    baby.absellipse(7928., 4026., 9.1, 6.3, 0., TAU, false, -0.12);
    let [main, child] = [ADULT, CHILD].map(|p| Shape::from_points(&contour(p, 0.)));
    let mut mesh = ShapeGeometries(&[lazy, baby, main, child], 12).rotate_x(js::PI / 2.);
    for v in &mut mesh.vertices {
        v.uv = v.uv.map(|t| (t as f64 * 0.27) as f32);
    }
    mesh
}
// The adult pool's southern end stands just above the sloping footpath.
// Close the space below the pool rather than suspending its end over turf.
fn pool_rim() -> Geometry {
    let mut shape = Shape::from_points(&contour(ADULT, -0.7));
    shape.holes.push(Path::from_points(&contour(ADULT, 0.18)));
    ExtrudeGeometry(&shape, Extrude { depth: 1.1, bevel_enabled: false, ..Extrude::default() }).rotate_x(js::PI / 2.)
}
// Four alternating fabric panels and their valances. A second instance
// rotated by one panel fills the gaps without a separate fabric material.
fn parasol_panels() -> Geometry {
    let mut vertices = vec![];
    for i in js::range(0., 4.) {
        let a = i * TAU / 4.;
        let b = a + TAU / 8.;
        let (x, z) = (1.9 * js::sin(a), 1.9 * js::cos(a));
        let (u, w) = (1.9 * js::sin(b), 1.9 * js::cos(b));
        #[rustfmt::skip]
        vertices.extend([
            0., 0.37, 0., x, -0.37, z, u, -0.37, w,
            x, -0.37, z, x, -0.54, z, u, -0.54, w,
            x, -0.37, z, u, -0.54, w, u, -0.37, w,
        ]);
    }
    Geometry::from_lists(&[], &vertices, None, None, None).compute_vertex_normals()
}
struct Shapes {
    contact: Arc<Geometry>,
    water: Arc<Geometry>,
    rim: Arc<Geometry>,
    ring: Arc<Geometry>,
    spray: Arc<Geometry>,
    shade: Arc<Geometry>,
    panels: Arc<Geometry>,
    canopy: Arc<Geometry>,
    banner: Arc<Geometry>,
    girder: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let share = |g: Geometry| Arc::new(g.bound());
    Shapes {
        contact: share(PlaneGeometry(&[2.84, 5.65]).rotate_x(-js::PI / 2.)),
        water: share(basins()),
        rim: share(pool_rim()),
        ring: share(TorusGeometry(&[13.2, 0.22, 6., 56.]).rotate_x(js::PI / 2.)),
        spray: share(TorusGeometry(&[1.42, 0.086, 5., 16., js::PI])),
        shade: share(ConeGeometry(&[1.9, 0.74, 8.])),
        panels: share(parasol_panels()),
        canopy: share(CylinderGeometry(&[1., 1., 1., 12., 1., 0., 0., js::PI]).rotate_z(js::PI / 2.)),
        banner: share(PlaneGeometry(&[])),
        girder: share(BoxGeometry(&[])),
    }
});
fn swimming_pool(b: &Batch, ground: Ground) {
    let shapes = &*SHAPES;
    if !b.kit.has(POOLS) {
        let rng = random(807013767.);
        let mut data = Vec::with_capacity(128 * 128 * 4);
        for z in 0..128 {
            for x in 0..128 {
                let (a, d) = (TAU * x as f64 / 128., TAU * z as f64 / 128.);
                // Pinch two crossing wave fields into bright, seamless caustic lines.
                let p = js::sin(a * 5. + 1.4 * js::cos(d * 3. + a));
                let q = js::sin(d * 7. + 1.2 * js::cos(a * 4. - d));
                let light = js::max(0., 1. - 3. * js::abs(p + q));
                let g = 187. + rng.next() * 10. + 10. * (p + q);
                data.extend([68. + 64. * light, g + 38. * light, 232. + 22. * light, 255.].map(|v| v as u8));
            }
        }
        let map = Some(Arc::new(Texture {
            mipmaps: true,
            mag: Filter::Linear,
            min: Filter::LinearMipLinear,
            ..Texture::pixels(data, 128, 128, Format::Rgba8).repeating()
        }));
        b.kit.set(
            "Ttukseom pools",
            Material {
                map: map.clone(),
                bump_map: map,
                bump_scale: 0.17,
                roughness: 0.24,
                metalness: 0.16,
                emissive: color(0x083948),
                emissive_intensity: 0.23,
                ..Material::standard()
            },
        );
    }
    b.add(&shapes.water, POOLS, Matrix4::new().make_translation(0., 10.104, 0.), 0x40afc9);
    b.add(&shapes.rim, Mat::BASE, Matrix4::new().make_translation(0., 10.14, 0.), 0xc4c4b9);
    let metal = 0xe6e5dc;
    b.add(&SHAPES.ring, Mat::PAINT, Matrix4::new().make_translation(7902., 14.12, 4039.), metal);
    for i in js::range(0., 8.) {
        let x = 7902. + 13.2 * js::cos(i * TAU / 8.);
        let z = 4039. + 13.2 * js::sin(i * TAU / 8.);
        b.rod(Mat::BASE, v3(x, 9.9, z), v3(x, 14.11, z), 0.094, metal, 0.);
    }
    for i in js::range(0., 4.) {
        b.add(&SHAPES.spray, Mat::PAINT, Matrix4::new().make_translation(7848.1, 10., 3981. + i * 2.1), 0x149fca);
    }
    // Lane rope at the rectangular end of the adult pool.
    for [x, z, u, w] in [[7868., 4053., 7877.2, 4079.4], [7896.7, 4053.8, 7895.7, 4077.]] {
        b.rod(Mat::BASE, v3(x, 10.22, z), v3(u, 10.22, w), 0.28, 0xa5a59c, 0.);
    }
    for i in js::range(0., 36.) {
        b.block(
            Mat::BASE,
            7870. + i * 0.75,
            10.18,
            4058.1 - i * 0.082,
            0.73,
            0.16,
            0.16,
            if i % 2. != 0. { 0x114d78 } else { metal },
            0.11,
        );
    }
    for [x, z, a] in [[7847., 4008., -0.39], [7867., 3999., 1.28], [7872., 3984., 1.36]] {
        b.block(Mat::BASE, x, 10.62, z, 9., 0.47, 1.85, 0x754932, a);
        for s in [-1., 1.] {
            b.block(Mat::BASE, x + js::sin(a) * s, 11.73, z + js::cos(a) * s, 9., 0.14, 0.12, 0xc4b099, a);
            for t in [-4.2, 0., 4.2] {
                b.block(
                    Mat::BASE,
                    x + t * js::cos(a) + js::sin(a) * s,
                    11.16,
                    z - t * js::sin(a) + js::cos(a) * s,
                    0.14,
                    1.16,
                    0.14,
                    0x82543e,
                    a,
                );
            }
            b.block(Mat::BASE, x + s * 4. * js::cos(a), 10.12, z - s * 4. * js::sin(a), 0.88, 0.93, 1.85, 0x67534a, a);
        }
    }
    for path in PARASOLS {
        along(path, 4.1, |x, z, a, i| {
            let y = ground(x, z);
            b.block(Mat::BASE, x, y + 0.95, z, 0.08, 2.3, 0.08, metal, 0.);
            let mut roof = *Matrix4::new().make_rotation_y(-a).set_position(x, y + 2.44, z);
            b.add(&SHAPES.panels, Mat::BASE, &roof, [0x006db4, 0x217cca, 0x159eaa, 0x1a68c2][i % 4]);
            b.add(&SHAPES.panels, Mat::BASE, &*roof.make_rotation_y(TAU / 8. - a).set_position(x, y + 2.44, z), 0xfff6e1);
        });
    }
    pool_pavilions(b, ground);
    // Toilets beside the entrance and the park footpaths.
    for [x, z] in [[7826., 3966.], [7820., 3983.], [7810., 4007.], [8050., 3984.], [8051., 4000.]] {
        let y = ground(x, z);
        let a = if z < 3968. || x < 7850. { -0.34 } else { -0.1 };
        b.block(Mat::BASE, x, y + 1.47, z, 4.32, 3.74, 7.6, 0xd2cebc, a);
        b.block(Mat::BASE, x, y + 3.34, z, 4.95, 0.24, 8.1, 0x827e72, a);
        for i in js::range_to(-1., 1.) {
            b.block(
                Mat::BASE,
                x + 2.16 * js::cos(a) + 2.3 * i * js::sin(a),
                y + 2.43,
                z - 2.16 * js::sin(a) + 2.3 * i * js::cos(a),
                0.1,
                0.63,
                1.87,
                0x394745,
                a,
            );
        }
        b.block(Mat::BASE, x - 2.16 * js::cos(a), y + 1.28, z + 2.16 * js::sin(a), 0.1, 2.47, 1.8, 0x475852, a);
        b.block(Mat::BASE, x - 2.3 * js::cos(a), y + 2.72, z + 2.3 * js::sin(a), 0.7, 0.14, 2.64, 0x687a7b, a);
    }
    for [x, z] in [[7951., 4000.], [7974., 4031.], [7980., 4017.]] {
        let y = ground(x, z);
        for i in js::range(0., 4.) {
            b.add(
                &SHAPES.shade,
                Mat::BASE,
                Matrix4::new().make_rotation_y(0.43).scale(v3(1.61, 1.72, 1.61)).set_position(x + i * 3., y + 2.98, z + i),
                0xebece1,
            );
        }
        for i in [0., 3., 6., 9.] {
            b.block(Mat::BASE, x + i, y + 1.46, z + i * 0.34, 0.1, 3., 0.1, metal, 0.);
        }
    }
    for [x, z] in [[7851., 3985.], [7882., 3991.]] {
        b.rod(Mat::BASE, v3(x, 10., z), v3(x, 12.7, z), 0.26, 0xfbc443, 0.);
        b.add(&SHAPES.shade, Mat::BASE, Matrix4::new().make_translation(x, 13., z), 0xc14234);
    }
    // Joined white and pink tents along the eastern sun deck.
    for i in js::range(0., 6.) {
        let x = 7944. - i * 1.17;
        let z = 4038. + i * 4.15;
        for side in [-1., 1.] {
            let u = x + side * 2.05;
            let w = z + side * 0.58;
            b.add(
                &SHAPES.shade,
                Mat::BASE,
                Matrix4::new().make_rotation_y(-0.28).scale(v3(1.35, 1.52, 1.35)).set_position(u, 13., w),
                if i % 3. != 0. { 0xe77989 } else { metal },
            );
            b.block(Mat::BASE, u, 11.24, w, 0.08, 2.51, 0.08, metal, 0.);
        }
    }
}
fn pool_pavilions(b: &Batch, ground: Ground) {
    pool_entrance(b, ground);
    // Showers 1101935761/62 and the low poolside service buildings
    // 1101935765/66. The June aerial shows a red-and-white shop canopy.
    for [x, z, yaw, length, w, shop] in [
        [7933., 3995., -0.331, 15., 8., 0.],
        [7976., 4008., -0.331, 15., 8., 0.],
        [7986., 4038., -0.349, 12., 8., 0.],
        [7960., 4058., 1.246, 15., 9., 1.],
    ] {
        let h = ground(x, z);
        let cs = js::cos(yaw);
        let sn = js::sin(yaw);
        let block = |u: f64, y: f64, t: f64, l: f64, height: f64, depth: f64, color: u32| {
            b.block(Mat::BASE, x + u * cs + t * sn, h + y, z - u * sn + t * cs, l, height, depth, color, yaw);
        };
        block(0., 1.47, 0., length, 3.4, w, 0xcdc7b5);
        for sign in [-1., 1.] {
            block(0., 2.55, sign * w / 2., length - 0.8, 0.62, 0.1, 0x4d6869);
            block(0., 0.19, sign * w / 2., length, 0.37, 0.13, 0x767970);
            for u in js::through(-4., 4., 2.) {
                block(u, 2.55, sign * w / 2., 0.08, 0.68, 0.13, 0xb9b8ab);
            }
            block(sign * length / 2., 1.28, 0., 0.1, 2.43, 2.17, 0x46535c);
        }
        if shop != 0. {
            block(0., 3.2, 0., length + 0.7, 0.27, w + 0.7, 0x9b9b92);
            block(0., 1.5, -w / 2., length - 0.3, 1.34, 0.15, 0x273c40);
            for i in js::range(0., 11.) {
                let u = (i - 5.) * 1.4;
                let color = if i % 2. != 0. { 0xe8e3d9 } else { 0xcd312d };
                block(u, 2.62, -w / 2. - 1.7, 1.4, 0.21, 3.6, color);
                block(u, 2.43, -w / 2. - 3.44, 1.4, 0.32, 0.14, color);
            }
        } else {
            let mut mat = *Matrix4::new().make_rotation_y(yaw).scale(v3(length + 0.65, 1.18, w * 0.5 + 0.5));
            b.add(&SHAPES.canopy, Mat::BASE, mat.set_position(x, h + 3.16, z), 0xe4e8e3);
        }
    }
    let fence = [POOL, &POOL[..1]].concat();
    along(&fence, 3.3, |x, z, a, _| {
        if js::hypot(&[x - 7818., z - 4000.]) < 6.3 {
            return;
        }
        let h = ground(x, z);
        b.block(Mat::BASE, x, h + 0.82, z, 0.09, 1.85, 0.092, 0x365453, -a);
        b.block(Mat::BASE, x, h + 1.65, z, 3.4, 0.06, 0.09, 0x577774, -a);
    });
}
// Paired arched shelters and hanging banner, Seoul Media Hub 2008348.
// The site is shown in summer, without the dated opening schedule.
fn pool_entrance(b: &Batch, ground: Ground) {
    if !b.kit.has(POOL_ENTRY) {
        let map = Some(Arc::new(canvas_map(512., 96., entry_banner)));
        b.kit.set("Ttukseom pool entry", Material { map, roughness: 0.86, ..Material::standard() });
        b.kit.edit(POOL_ENTRY, false, |m| m.side = Side::Front);
    }
    let a = -0.364;
    let cs = js::cos(a);
    let sn = js::sin(a);
    let h = ground(7818., 4000.);
    let at = |u: f64, y: f64, t: f64| v3(7818. + u * cs + t * sn, h + y, 4000. - u * sn + t * cs);
    let mut roof = *Matrix4::new().make_rotation_y(a).scale(v3(6.8, 0.68, 2.29));
    for offset in [-2.29, 2.29] {
        b.add(&SHAPES.canopy, Mat::BASE, &placed(roof, at(0., 3.3, offset)), 0xf2efe4);
        let p = at(2.76, 1.41, offset);
        b.block(Mat::BASE, p.x, p.y, p.z, 1.64, 3.17, 4.5, 0xd8d8cd, a);
        let q = at(1.92, 1.89, offset);
        b.block(Mat::BASE, q.x, q.y, q.z, 0.09, 1.37, 3.45, 0x375462, a);
        b.block(Mat::BASE, q.x, q.y - 0.73, q.z, 0.73, 0.11, 3.82, 0x868882, a);
        b.block(Mat::BASE, q.x, q.y, q.z, 0.16, 1.43, 0.11, 0xbcbebc, a);
    }
    for u in [-3.17, 0., 3.17] {
        for t in [-4.52, 0., 4.52] {
            b.rod(Mat::BASE, at(u, -0.15, t), at(u, 3.34, t), 0.081, 0xe1e2de, 0.);
        }
    }
    b.rod(Mat::BASE, at(-3.26, 3.31, -4.52), at(-3.26, 3.31, 4.52), 0.072, 0xe1e2de, 0.);
    let mut mat = *Matrix4::new().make_rotation_y(a - js::PI / 2.).scale(v3(6.97, 1.31, 1.));
    let p = at(-3.31, 2.65, 0.);
    b.block(Mat::BASE, p.x, p.y, p.z, 0.035, 1.31, 6.97, 0xbfced1, a);
    b.add(&SHAPES.banner, POOL_ENTRY, &placed(mat, at(-3.35, 2.65, 0.)), 0xffffff);
}
pub(super) fn entry_banner(ctx: &Pen, w: f64, h: f64) {
    let mut sky = Gradient::linear(0., 0., 0., h);
    sky.add_color_stop(0., css("#d6eef7"));
    sky.add_color_stop(0.52, css("#ffffff"));
    sky.add_color_stop(1., css("#92d2e9"));
    ctx.set_fill_style(sky);
    ctx.fill_rect(0., 0., w, h);
    for i in js::range(0., 3.) {
        ctx.set_fill_style([css("#75c4e4"), css("#499fd6"), css("#2678b9")][i as usize]);
        let y = 76. + i * 8.;
        ctx.begin_path();
        ctx.move_to(0., h);
        ctx.line_to(0., y - 24.);
        ctx.bezier_curve_to(110., y + 21., 155., y - 17., 254., y);
        ctx.bezier_curve_to(344., y - 12., 431., y + 17., w, y - 39.);
        ctx.line_to(w, h);
        ctx.fill();
    }
    ctx.set_fill_style(css("#104879"));
    ctx.set_text_align(Align::Center);
    ctx.set_font(Font::new(SANS, 900, 35.));
    ctx.fill_text("한강공원 뚝섬수영장 개장", w * 0.5, 54., 436.);
}
// Close-up of the two-way cycle lane alongside Jabeolle. The repeated
// red bands, paired rails, steps and 20 roundels follow Seoul photo 03.
/// Kept like `Drape`.
struct Lane(Arc<Geometry>);
fn gallery_lane(b: &Batch, ground: Ground) {
    let span = js::hypot(&[60., 23.]);
    let cs = 60. / span;
    let sn = 23. / span;
    let at = |t: f64, q: f64| {
        let x = 7690. + cs * t - sn * q;
        let z = 4029. + sn * t + cs * q;
        return v3(x, ground(x, z) + 0.084, z);
    };
    let lane = b.kit.memo.get(|| {
        let mut mesh = PlaneGeometry(&[1., 1., 4., 72.]);
        for p in &mut mesh.vertices {
            p.set_p(at(p.uv[1] as f64 * span, (p.uv[0] as f64 - 0.5) * 3.86));
        }
        let map = Some(Arc::new(canvas_map(180., 3072., lane_marks)));
        b.kit.set("Jabeolle cycleway", Material { map, roughness: 0.93, ..Material::standard() });
        Lane(Arc::new(mesh.compute_vertex_normals().bound()))
    });
    b.add(&lane.0, CYCLEWAY, &Matrix4::new(), 0xffffff);
    for q in [-2.04, 2.04] {
        let mut last = at(3., q);
        for i in js::range_to(0., 22.) {
            let p = at(3. + i * 2.45, q);
            b.rod(Mat::BASE, *p.clone().set_y(p.y - 0.2), *p.clone().set_y(p.y + 1.11), 0.059, 0x424e4d, 0.);
            if i != 0. {
                for h in [0.37, 0.68, 1.05] {
                    b.rod(Mat::BASE, *last.clone().set_y(last.y + h), *p.clone().set_y(p.y + h), 0.036, 0x566363, 0.);
                }
            }
            last = p;
        }
    }
    for i in js::range(0., 8.) {
        let p = at(42., -2.8 - i * 0.56);
        b.block(Mat::CEMENT, p.x, 7.97 + i * 0.12, p.z, 21.6, 1.06, 0.58, 0xb2ad9f, -js::atan2(sn, cs));
    }
}
pub(super) fn lane_marks(ctx: &Pen, w: f64, h: f64) {
    ctx.set_fill_style(css("#423f39"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#764338"));
    for y in js::upto(560., 1170., 38.) {
        ctx.fill_rect(0., y, w, 19.);
    }
    ctx.set_fill_style(css("#f4eddd"));
    for x in [6., w - 13.] {
        ctx.fill_rect(x, 0., 7., h);
    }
    ctx.set_fill_style(css("#e9b648"));
    ctx.fill_rect(w * 0.5 - 3., 0., 6., h);
    for i in js::range(0., 2.) {
        ctx.save();
        ctx.translate(if i != 0. { 47. } else { w - 47. }, if i != 0. { 2190. } else { 799. });
        ctx.rotate(i * js::PI);
        ctx.scale(1., 1.5);
        ctx.begin_path();
        ctx.arc(0., 0., 33., 0., TAU);
        ctx.set_stroke_style(css("#b3352c"));
        ctx.set_line_width(8.);
        ctx.stroke();
        ctx.set_fill_style(css("#eeeae2"));
        ctx.fill();
        ctx.set_fill_style(css("#27282b"));
        ctx.set_font(Font::new(SANS, 700, 36.));
        ctx.set_text_align(Align::Center);
        ctx.fill_text("20", 0., 13., None);
        ctx.restore();
    }
    ctx.set_fill_style(css("#e3af42"));
    ctx.fill_rect(0., 1400., w, 67.);
    ctx.set_fill_style(css("#f1eddd"));
    for x in js::upto(0., w, 46.) {
        ctx.begin_path();
        ctx.move_to(x, 1400.);
        ctx.line_to(x + 21., 1400.);
        ctx.line_to(x - 10., 1467.);
        ctx.line_to(x - 31., 1467.);
        ctx.fill();
    }
}
fn bankside(b: &Batch, ground: Ground) {
    gallery_lane(b, ground);
    // Hangang Bus Ttukseom Seoul Bike dock, OSM node 13890054368.
    // Move its centre 2 m west to clear the pool fence, on a level slab.
    let dock = v3(7800.2, ground(7801., 4034.5) + 0.09, 4038.6);
    b.block(Mat::BASE, dock.x, dock.y - 0.31, dock.z, 2.21, 0.62, 8.29, 0x96978b, -0.364);
    bike_rack(b, dock, -0.364);
    for &[x, z] in LANDINGS {
        b.block(Mat::BASE, x, 7.075, z, 3.51, 0.63, 2.94, 0xb1ac9f, -0.38);
    }
    // Short joints keep the lowest promenade on its foundations. The outer
    // edge sits just inside the mapped bank, independent of the DEM triangles.
    for i in js::range(1., (BANK.len() as f64)) {
        let [x, z] = BANK[(i - 1.) as usize];
        let dx = BANK[i as usize][0] - x;
        let dz = BANK[i as usize][1] - z;
        let a = js::atan2(dz, dx);
        let length = js::hypot(&[dx, dz]);
        let n = js::ceil(length / 12.);
        for j in js::range(0., n) {
            let t = (j + 0.5) / n;
            let u = x + dx * t + js::sin(a) * 2.3;
            let w = z + dz * t - js::cos(a) * 2.3;
            b.block(Mat::BASE, u, 5.34, w, length / n + 0.13, 2.02, 4.57, 0x878377, -a);
            b.block(Mat::BASE, u, 6.39, w, length / n - 0.05, 0.12, 4.55, 0xb3b1a6, -a);
        }
    }
    let lit = b.kit.has(LED);
    along(BIKE, 31., |u, w, a, i| {
        let shift = if u > 7722. && u < 7734. { -11.5 } else { 0. };
        // beside the steps
        let x = u + js::sin(a) * 3.2 + js::cos(a) * shift;
        let z = w - js::cos(a) * 3.2 + js::sin(a) * shift;
        let y = ground(x, z);
        if y < 6.5 || js::abs(x - 7760.) < 22. {
            return;
        }
        b.block(Mat::BASE, x, y + 2.57, z, 0.13, 5.3, 0.13, 0x484d4b, 0.);
        b.block(Mat::BASE, x, y + 5.26, z, 0.43, 0.22, 0.74, 0x404c55, -a);
        b.block(if lit { LED } else { Mat::DIM }, x, y + 5.13, z, 0.34, 0.07, 0.65, 0xffdeb1, -a);
        if lit {
            let normal = *v3(ground(x - 1., z) - ground(x + 1., z), 2., ground(x, z - 1.) - ground(x, z + 1.)).normalize();
            lamp_pool(b, v3(x, y + 0.14, z), *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), normal), 10., 14.);
        }
        if i % 2 == 0 || js::abs(x - 7835.) < 12. {
            return;
        }
        let bx = u - js::sin(a) * 3.4;
        let bz = w + js::cos(a) * 3.4;
        let h = ground(bx, bz);
        b.block(Mat::BASE, bx, h + 0.46, bz, 2.4, 0.13, 0.51, 0x866345, -a);
        for s in [-0.84, 0.84] {
            b.block(Mat::BASE, bx + js::cos(a) * s, h + 0.12, bz + js::sin(a) * s, 0.16, 0.61, 0.42, 0x565752, -a);
        }
    });
    // OSM 174866928. The fixed star pattern is visible even between shows.
    for i in js::range(0., 40.) {
        let a = TAU * i / 40.;
        let r = 6. + 6. * js::pow(js::cos(a * 5.), 2.);
        let x = 8109. + r * js::cos(a);
        let z = 4033. + r * js::sin(a);
        b.block(if lit { LED } else { Mat::BASE }, x, 10.078, z, 0.45, 0.07, 0.45, if i % 2. != 0. { 0x87cdd6 } else { 0xdab589 }, 0.);
    }
}
pub fn ttukseom(b: &Batch) {
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = land.ground.as_ref().filter(|_| b.course.line.code == "K7") else { return };
    landscaping(b, ground);
    parked(b, ground);
    swimming_pool(b, ground);
    bankside(b, ground);
}

// The general cover raster marks a few of these basins as grass. Leave
// deliberate tree pits to planting() and keep automatic shrubs off paving.
pub fn ttukseom_paved(x: f64, z: f64) -> bool {
    if x < 7728. || x > 8182. || z < 3860. || z > 4208. {
        return false;
    }
    if (8060. ..=8162.).contains(&x) && (3996. ..=4184.).contains(&z) {
        return true;
    }
    if (7818. ..=7855.).contains(&x) && (4071. ..=4107.).contains(&z) {
        return true;
    }
    let east = x - 7837. + (z - 3950.) * 0.38;
    let south = z - 3950. - (x - 7837.) * 0.38;
    (-63. ..=195.).contains(&east) && (-9. ..=133.).contains(&south)
}

// Several one-way Cheongdam interchange links (OSM 202271438, 202271433,
// 218871491, 202271440, 202271435) were filtered out as trunk links.
// The west loop crosses its own return, the gallery and both carriageways.
// The deck anchors are estimated from the adjacent modelled roads; layers
// 3 and 2 need to stay vertically separate at the crossing near 7771,3954.
const FORK: [f64; 3] = [7768.85, 3941.9, 36.66];
const LOOP: &[[f64; 3]] = &[
    [7806.68, 3909.62, 44.10],
    [7802., 3921., 44.12],
    [7788., 3940., 44.2],
    [7780., 3948., 44.22],
    [7761., 3959., 44.19],
    [7751., 3964., 44.07],
    [7728., 3971., 43.6],
    [7703., 3975., 42.96],
    [7691., 3974., 42.57],
    [7681., 3972., 42.21],
    [7663., 3964., 41.47],
    [7647., 3950., 40.65],
    [7636., 3932., 39.84],
    [7631.24, 3901.04, 38.7],
    [7637., 3882., 38.05],
    [7656., 3865., 37.37],
    [7674., 3859., 36.98],
    [7693., 3859., 36.72],
    [7709., 3864., 36.61],
    [7726., 3874., 36.56],
    [7744., 3890., 36.56],
    [7759., 3915., 36.61],
    FORK,
];
const WESTERN: &[[f64; 3]] = &[
    [7493., 3736., 14.53],
    [7502., 3743., 14.81],
    [7520., 3757., 15.91],
    [7567., 3777., 19.52],
    [7605., 3791., 22.45],
    [7706., 3826., 30.14],
    [7728., 3840., 31.89],
    [7744., 3857., 33.36],
    [7756., 3879., 34.79],
    [7766., 3912., 36.23],
    [7768., 3924., 36.53],
    FORK,
];
const MERGE: &[[f64; 3]] = &[FORK, [7771.38, 3966.21, 36.78], [7768., 3985., 36.77], [7758., 4028., 36.52], [7749., 4059., 36.3]];
const EASTERN: &[[f64; 3]] = &[
    [7760., 4067., 36.25],
    [7779., 4035., 36.52],
    [7789., 4006., 36.67],
    [7803., 3976., 36.85],
    [7817., 3954., 36.87],
    [7836., 3935., 36.48],
    [7848., 3927., 36.02],
    [7861., 3920., 35.44],
    [7883., 3913., 34.37],
    [7908., 3909., 33.09],
    [7939., 3911., 31.42],
    [8022., 3929., 27.15],
    [8124., 3951., 22.92],
    [8201., 3968., 21.38],
    [8264., 3982., 22.35],
    [8317., 3995., 22.21],
];
// 202271437 → 1590343352 → 202271436. Tight return over Jayang
// station. The station renderer shares the exact deck rows for its piers.
const STATION_RAMP: &[[f64; 3]] = &[
    [7790.3, 3975.1, 36.8],
    [7799.91, 3957.17, 37.24],
    [7808.19, 3938.91, 37.95],
    [7813.28, 3916.59, 38.7],
    [7818.24, 3897.84, 39.31],
    [7831.54, 3860.86, 39.9],
    [7844.88, 3824.53, 39.95],
    [7864.64, 3770.85, 39.95],
    [7870.59, 3758.34, 39.95],
    [7877.27, 3749.09, 39.95],
    [7877.59, 3745.74, 39.95],
    [7876.18, 3742.68, 39.95],
    [7873.44, 3740.73, 39.95],
    [7870.09, 3740.41, 39.95],
    [7867.03, 3741.81, 39.95],
    [7865.08, 3744.56, 39.95],
    [7862.26, 3756.31, 39.95],
    [7858.38, 3768.52, 39.95],
    [7846.75, 3799.62, 40.1],
    [7838.34, 3822.1, 40.73],
    [7827.19, 3851.88, 41.87],
    [7816.7, 3881.27, 43.22],
    [7809.66, 3901.05, 44.01],
    LOOP[0],
];
// Park entrance road 85960686 used to stop mid-field at 7896,3881.
// Reconnect its two omitted Gangbyeonbuk-ro links. OSM 85960666,
// 468603164 (under Jabeolle), 976911313 and 468603165 follow ground.
const ARRIVALS: &[[f64; 2]] = &[
    [7633., 3789.],
    [7701., 3815.4],
    [7727.46, 3821.3],
    [7774.14, 3833.47],
    [7783.89, 3838.26],
    [7793.65, 3846.44],
    [7805.05, 3850.42],
    [7827.6, 3858.61],
    [7834.76, 3861.14],
    [7852.42, 3874.44],
    [7896., 3881.],
];
const DEPARTURES: &[[f64; 2]] = &[
    [7896., 3881.],
    [7923.52, 3879.58],
    [7942.87, 3883.61],
    [7971.34, 3890.71],
    [7992.75, 3896.73],
    [8037.64, 3909.36],
    [8076.36, 3920.11],
    [8114., 3924.],
];
// Approximate chainages in metres. Skip the tracks, the gallery's
// footprint, neighbouring ramps and the shared parts of the bridge.
const PIERS: [&[f64]; 5] = [
    &[52., 89., 126., 164., 201., 238., 275., 312., 349., 387., 424.],
    &[33., 70., 107., 144., 181., 218., 255., 292., 330.],
    &[33.],
    &[70., 108., 146., 184., 222., 260., 298., 336., 374., 412., 450., 488., 526., 564.],
    &[],
];
const FIRST_RAMP: f64 = 202271430.;
const STATION_SALT: f64 = 202271434.;
static RAMPS: LazyLock<Vec<Road>> = LazyLock::new(|| {
    let mut rows = vec![];
    let elevated = [LOOP, WESTERN, MERGE, EASTERN, STATION_RAMP].map(|p| p.iter().map(|[x, z, y]| v3(*x, *y, *z)).collect::<Vec<_>>());
    let level = [ARRIVALS, DEPARTURES].map(|p| p.iter().map(|[x, z]| v3(*x, 0., *z)).collect());
    for (n, knots) in elevated.into_iter().chain(level).enumerate() {
        let salt = FIRST_RAMP + n as f64;
        let mut curve = CatmullRomCurve3::new(knots);
        curve.arc_length_divisions = 1000;
        let pitch = if salt == STATION_SALT { 2.4 } else { 9.5 };
        let mut points = curve.get_spaced_points((curve.get_length() / pitch).ceil() as usize);
        let lift = |x: f64| js::round(-5. * smoothstep(7724., 7790., x) * (1. - smoothstep(7852., 7896., x)));
        // Remove sub-micron spline error at shared road graph nodes.
        let last = points.len() - 1;
        points[0] = curve.points[0];
        points[last] = curve.points[curve.points.len() - 1];
        let mut chain = 0.;
        let turn = |i: usize| {
            if i == 0 || i == last {
                return 0.;
            }
            let u = *points[i].clone().sub(points[i - 1]);
            let t = *points[i + 1].clone().sub(points[i]);
            js::round(js::atan2(u.z * t.x - u.x * t.z, u.x * t.x + u.z * t.z) * 100.)
        };
        for i in 1..=last {
            let (p, q) = (points[i - 1], points[i]);
            let previous = chain;
            chain += js::hypot(&[q.x - p.x, q.z - p.z]);
            let piers = PIERS.get(n);
            let supported = piers.is_some_and(|list| list.iter().any(|d| *d >= previous && *d < chain));
            rows.push(Road {
                x: p.x,
                z: p.z,
                u: q.x,
                v: q.z,
                width: 6.3,
                bridge: piers.is_some(),
                freeway: true,
                chained: true,
                forward: 1.,
                salt,
                chain: js::round(previous * 10.),
                begin: turn(i - 1),
                end: turn(i),
                lift: if piers.is_some() { [0.; 2] } else { [lift(p.x), lift(q.x)] },
                kind: if piers.is_some() { RoadKind::Ramp { level: [p.y, q.y], supported } } else { RoadKind::Mapped },
                ..Road::default()
            });
        }
    }
    rows
});
pub fn jayang_ramp_rows() -> impl Iterator<Item = &'static Road> {
    RAMPS.iter().filter(|r| r.salt == STATION_SALT)
}
pub fn ttukseom_roads(roads: &mut RoadNetwork) {
    for row in RAMPS.iter() {
        roads.push(row.cell(), row.clone());
    }
    // The first 16 m of the local park road shares the entrance fork.
    // Trim its kerb without changing the source map used by other routes.
    let mut first = true;
    roads.edit((31, 15), |r| {
        if !first || !r.chained || r.salt != 324. || r.chain != 0. {
            return Edit::Keep;
        }
        first = false;
        Edit::Replace(Box::new(Road { start: 164., ..r.clone() }))
    });
}
pub fn ttukseom_road_level(c: &Course, road: &Road, x: f64, z: f64) -> Option<f64> {
    if c.line.code != "K7" || x < 7400. || x > 8350. || z < 3700. || z > 4090. {
        return None;
    }
    let RoadKind::Ramp { level, .. } = road.kind else { return None };
    Some(level[if x == road.x && z == road.z { 0 } else { 1 }])
}

// Distances along the two outer barriers, in metres. These are the
// intersections of the offset edges with the joining road's footprint.
// Keep the barrier across grade-separated crossings of the same roads.
type Gaps = &'static [[f64; 2]];
fn openings(salt: f64) -> [Gaps; 2] {
    match salt as u32 {
        2363 => [&[[5956., 6016.4], [6054., 6087.4]], &[]],
        8170 => [&[[273.1, 336.5]], &[]],
        5607 => [&[[725.1, 744.4], [894., 929.2], [1333.5, 1365.1], [1505., 1567.6]], &[]],
        202271430 => [&[], &[[425.4, 449.]]],
        202271431 => [&[[0., 7.], [348.7, 373.]], &[[0., 24.2]]],
        202271432 => [&[[101.7, 121.]], &[[42., 121.]]],
        202271433 => [&[[0., 9.1], [626.4, 651.]], &[[0., 67.8], [567.9, 651.]]],
        202271434 => [&[[0., 10.3]], &[[0., 43.1]]],
        202271435 => [&[[0., 26.5], [281.2, 283.]], &[[0., 59.8]]],
        202271436 => [&[[0., 16.4], [214.2, 225.]], &[[184.4, 225.]]],
        _ => [&[], &[]],
    }
}
pub fn ttukseom_barrier(road: &Road, sign: f64, mut lo: f64, hi: f64, mut draw: impl FnMut(f64, f64)) {
    if road.x >= 7440. && road.x <= 8350. && road.z >= 3700. && road.z <= 4100. {
        let d = road.chain * 0.1;
        for [a, b] in openings(road.salt)[if sign > 0. { 0 } else { 1 }] {
            if b - d <= lo || a - d >= hi {
                continue;
            }
            if a - d > lo {
                draw(lo, a - d);
            }
            lo = b - d;
        }
    }
    if lo < hi {
        draw(lo, hi);
    }
}

// The two three-lane carriageways cross Jabeolle twice. A column at
// every road segment midpoint would pierce both the gallery and the
// station connection. Use selected bents and a shared head at 3900 m.
const APPROACH_BENTS: [f64; 8] = [61160., 61708., 61997., 785., 1054., 1399., 2028., 2439.];
pub fn ttukseom_ramp_pier(b: &Batch, road: &Road, land: &dyn Surface, road_top: Option<f64>) -> bool {
    if road.salt == STATION_SALT {
        return true;
    }
    let (x, z, u, w, way, chain) = (road.x, road.z, road.u, road.v, road.salt, road.chain);
    let RoadKind::Ramp { level: [from, to], supported } = road.kind else {
        let Some(road_top) = road_top else { return false };
        if x < 7710.
            || x > 7810.
            || z < 3790.
            || z > 3980.
            || !((way == 2363. && chain >= 60462. && chain <= 62316.) || (way == 8170. && chain >= 632. && chain <= 2595.))
            || b.course.line.code != "K7"
        {
            return false;
        }
        if APPROACH_BENTS.contains(&chain) {
            let a = (x + u) / 2.;
            let d = (z + w) / 2.;
            let base = land.ground(a, d) - 0.72;
            let top = road_top - 3.06;
            let yaw = js::atan2(u - x, w - z);
            let shift = if chain == 61160. { 6.38 } else { 0. };
            b.block(
                Mat::CEMENT,
                a + shift * js::cos(yaw),
                top + 0.75,
                d - shift * js::sin(yaw),
                9.45 + 2. * shift,
                1.67,
                2.23,
                0x989b96,
                yaw,
            );
            b.block(Mat::COLUMN, a, (base + top) / 2., d, 3.1, top - base, 2.58, 0xadaeaa, yaw);
        }
        return true;
    };
    let yaw = js::atan2(u - x, w - z);
    let span = js::hypot(&[u - x, w - z]);
    let a = (x + u) / 2.;
    let d = (z + w) / 2.;
    let h = (from + to) / 2.;
    let mut matrix = *Matrix4::new().make_rotation_from_euler(Euler::ordered(js::atan2(from - to, span), yaw, 0., Order::YXZ));
    b.add(
        &SHAPES.girder,
        Mat::BASE,
        matrix.scale(v3(3.4, 0.97, js::hypot(&[to - from, span]) + 0.42)).set_position(a, h - 1.14, d),
        0x596966,
    );
    if !supported {
        return true;
    }
    let base = land.ground(a, d) - 0.68;
    let top = h - 2.31;
    if top < base {
        return true;
    }
    b.block(Mat::BASE, a, h - 1.94, d, 4.57, 0.81, 1.98, 0x989b96, yaw);
    b.block(Mat::COLUMN, a, (base + top) / 2., d, 1.81, top - base, 1.71, 0xadaeaa, yaw);
    // Tall luminaires on the outer rim of the elevated loop in the
    // official J-Bug entry photograph 05. Stop before the lower crossing.
    if way == FIRST_RAMP && chain < 3900. && b.kit.has(LED) {
        let at = |r: f64, height: f64| v3(a + r * js::cos(yaw), h + height, d - r * js::sin(yaw));
        b.rod(Mat::BASE, at(-3., 0.42), at(-3., 8.11), 0.076, 0x606363, 0.);
        b.rod(Mat::BASE, at(-3., 7.92), at(-1.39, 8.24), 0.061, 0x64686a, 0.);
        let head = at(-1.38, 8.24);
        b.block(Mat::BASE, head.x, head.y, head.z, 1.13, 0.21, 0.41, 0x505859, yaw);
        b.block(LED, head.x, head.y - 0.124, head.z, 0.93, 0.07, 0.36, 0xffe3ba, yaw);
        lamp_pool(b, at(0., 0.092), *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), yaw), 10., 14.);
    }
    return true;
}
