//! `src/seoul/line1-lineside.ts`.
//!
//! Walls beside the Line 1 formation, as world polylines in metres.
//! `w…` rows are OSM ways (barrier=wall, retaining_wall or noise_barrier) with
//! the parts on a track or over 12 m from one left out; their finish and height
//! are inferred. `cab` rows are read from side-window frames between Geumcheon-gu
//! Office and Yeongdeungpo, and from Byeongjeom to Seodongtan: finish as seen,
//! ends within some 80 m, and the line drawn 5.2 m outside the outermost mapped siding.

/// Source, finish, shrubs in front (0 none, 1 loose, 2 dense), x and z pairs,
/// and the wall's foot above the rail where frames show it on a bank, or 0.
pub type LinesideRow = (&'static str, &'static str, f64, &'static [f64], f64);
#[rustfmt::skip]
pub static LINESIDE: &[LinesideRow] = &[
    ("w1536398140", "retaining", 0., &[-30397.6, 10229.6, -30366.8, 10256.9, -30369., 10259.1], 0.),
    ("w1536398140", "retaining", 0., &[-30351.6, 10280.2, -30341.7, 10285.2, -30333.5, 10292.5, -30333.8, 10297., -30320.1, 10307.7, -30315.7, 10312.7], 0.),
    ("w1492706638", "block", 0., &[7278.8, -6954.3, 7273.2, -6931.6, 7268.5, -6895.7, 7269.7, -6851.9, 7266.3, -6850.9, 7264.7, -6856.6], 0.),
    ("w1492706638", "block", 0., &[7177., -7113.6, 7174.7, -7115.6, 7167.6, -7148., 7169.4, -7152.5, 7167.7, -7164.1], 0.),
    ("w1492706638", "block", 0., &[7166., -7175.7, 7161.7, -7204.6, 7156.6, -7252.8, 7156., -7287.2, 7152.6, -7293.], 0.),
    ("w1227114417", "block", 0., &[6299.3, -1866., 6334., -1905.6, 6333.1, -1907.5, 6354.5, -1931.1, 6358.8, -1933.9], 0.),
    ("w1227114417", "block", 0., &[6486.8, -2110.4, 6507.9, -2142.5], 0.),
    ("w837741616", "retaining", 0., &[-616.9, 2710.2, -615.3, 2888.8, -617.8, 2972.4], 0.),
    ("w837741617", "retaining", 0., &[-616.3, 2523.3, -616.7, 2674.2], 0.),
    ("w428889988", "retaining", 0., &[-600., 2051.7, -598.7, 2249.9, -598.8, 2319.7, -592.7, 2319.9, -592.6, 2290.7], 0.),
    ("w405047364", "block", 0., &[7145.8, -2656.8, 7154.6, -2663.1, 7171.3, -2676.5], 0.),
    ("w405047364", "block", 0., &[7196.5, -2696.5, 7235.6, -2725.9, 7256.6, -2740.6, 7332., -2790.5], 0.),
    ("w1425576666", "block", 1., &[6593.2, 57054.9, 6593.8, 57020.3, 6604.1, 56939.], 0.),
    ("w1425576667", "block", 0., &[6570.3, 56778.1, 6570.2, 56772.4, 6575.6, 56707.5, 6587.6, 56583.6], 0.),
    ("w1424051488", "block", 0., &[-7148.9, 12965., -7136.1, 12996.9], 0.),
    ("w1336991816", "grey", 0., &[-5532.8, 17180.3, -5623.6, 17036.6, -5663.7, 16970.5], 0.),
    ("w685034847", "block", 0., &[-8665.1, 8741.1, -8660.6, 8756.7, -8655.6, 8770.3, -8654.8, 8776.4, -8642.1, 8825.3, -8622.4, 8881., -8610., 8909.8], 0.),
    ("w685034848", "grey", 0., &[-8610., 8909.8, -8565.4, 9033.6, -8502.8, 9226.7], 0.),
    ("w685034853", "grey", 0., &[-8642.7, 8604.7, -8642.1, 8619.6, -8645.1, 8635.7, -8640.7, 8703.6], 0.),
    ("w678629079", "block", 0., &[3424.6, 36418.2, 3431.3, 36418.2, 3443.9, 36447.3], 0.),
    ("w678629080", "grey", 0., &[3443.9, 36447.3, 3533.3, 36662.5, 3606.7, 36834.3], 0.),
    ("w624300388", "retaining", 0., &[-2324.3, 28047.6, -2329.1, 27922.3], 0.),
    ("w624300388", "retaining", 0., &[-2330.5, 27893.9, -2330.8, 27888.7, -2402.6, 27893.3], 0.),
    ("w624300388", "retaining", 0., &[-2492.3, 27899.2, -2516.2, 27900.7, -2510.2, 27910.7], 0.),
    ("w554679894", "block", 0., &[-3030.5, 21641., -2913.6, 21947.2], 0.),
    ("w530229621", "block", 0., &[6813.3, 57701.8, 6778.2, 57668.5, 6721.5, 57605.3, 6680., 57550., 6646.1, 57484.2, 6628.8, 57446.4, 6604.9, 57371.8, 6590.6, 57296.2, 6580.4, 57218.5, 6580.4, 57175.5, 6587.2, 57089.], 0.),
    ("w124321275", "block", 0., &[15047.4, 80727.2, 15051.6, 80786.7], 0.),
    ("w124321275", "block", 0., &[15070.6, 81054.4, 15075.2, 81119.8], 0.),
    ("w682665515", "grey", 0., &[5877.5, 40752.2, 5862.3, 40747.9, 5841.9, 40741.1, 5812.4, 40722.1, 5777.3, 40701.5, 5750.1, 40688., 5723.2, 40675.7, 5701.1, 40668.2, 5575.6, 40635.4, 5554., 40630.7, 5537., 40627.8, 5486.1, 40614.8, 5439.8, 40601.6, 5417.3, 40598.3, 5385.7, 40590.2], 0.),
    ("w685566836", "grey", 0., &[5258.5, 40515.6, 5289.1, 40533.4, 5329.5, 40556., 5366.7, 40568.8, 5385.8, 40574.1], 0.),
    ("w685566840", "grey", 0., &[6089.1, 40815.5, 6152.3, 40856.2, 6227.7, 40908.4, 6304., 40953.7, 6390.3, 40993.6], 0.),
    ("cab", "tall", 1., &[-7441.1, 12133., -7449.6, 12110.5, -7454.1, 12095.1, -7474., 12042.8, -7480.5, 12036.8, -7518.3, 11931.4, -7535.5, 11895.2], 2.2),
    ("cab", "low", 2., &[-7536.9, 11893.7, -7633.6, 11605.6], 0.),
    ("cab", "block", 0., &[-7896.4, 10849.2, -8053.5, 10404.1], 0.),
    ("cab", "greenMesh", 0., &[-8055.5, 10398.6, -8165., 10089.4], 0.),
    ("cab", "pastel", 2., &[-8320.8, 6870.9, -8298.3, 6851.7, -8287.9, 6841.2, -8271.3, 6825.8, -8253.2, 6810.8], 3.),
    ("cab", "panel", 2., &[-8252.1, 6805.2, -8232.1, 6791.9, -8213.7, 6775.8, -8143.7, 6721.3, -8099.2, 6685.4, -7960.1, 6577.5], 3.),
    ("cab", "foldedPale", 1., &[-7282.9, 6166.1, -7205.8, 6123.7, -7176.5, 6111., -7161.3, 6105.7, -7140.1, 6094.6], 0.),
    ("cab", "foldedPale", 1., &[-6733.3, 5915.3, -6610.8, 5854.1, -6589.6, 5842.2], 0.),
    // East of Singil, outside the main line (#41125).
    ("cab", "greenPane", 0., &[-5159.3, 5544.6, -5151.6, 5549.8, -5140.1, 5558., -5128.8, 5566.5, -5117.6, 5575.3, -5106.6, 5584.3, -5095.7, 5593.6, -5085., 5603.1, -5074.3, 5612.8, -5063.7, 5622.8, -5053.2, 5632.9, -5042.7, 5643.1, -5032.2, 5653.5], 0.),
    ("cab", "greenMesh", 2., &[5339.7, 40596.4, 5390.9, 40606.6, 5423.1, 40615.8, 5455.4, 40623.7], 0.),
    ("cab", "greenMesh", 2., &[5459.3, 40624.6, 5498.3, 40633.8, 5537., 40643.4, 5575.3, 40653.8, 5613.7, 40664.8, 5652.5, 40675.6, 5691.4, 40685.5, 5729.1, 40696.3, 5764.7, 40710.9, 5798.6, 40730.2, 5832.5, 40752.1, 5868.3, 40772.1, 5906.7, 40786.8, 5946.5, 40796.2, 5986.1, 40803.7], 0.),
];

/// Walls east of Singil on the side of the main line that the rows above leave out, up
/// to the first of the green panes there: dark ribs with a grey screen over them (#47535,
/// 2017), the ribs alone, and the panes themselves. Ends within some 50 m. They stand
/// 3.3 m from the outermost track, as the first of those panes: the footing of a mast
/// takes 2.77 m.
#[rustfmt::skip]
pub static SEEN_AGAIN: &[LinesideRow] = &[
    ("photo", "twoTier", 0., &[-5273.7, 5485.1, -5262.5, 5489.6, -5254.4, 5492.9, -5243.7, 5498.2], 0.),
    ("photo", "darkRib", 0., &[-5243.7, 5498.2, -5233., 5503.5, -5222.2, 5508.9], 0.),
    ("photo", "greenPane", 0., &[-5222.2, 5508.9, -5213.5, 5513.6, -5203., 5519.4, -5192.5, 5525.2, -5182., 5531., -5174.6, 5535.1, -5159.3, 5544.6], 0.),
];

/// Walls seen on film which only the app draws, away from the run of `SEEN_AGAIN`.
/// The one north of Gasan (7IZCumA9B_c 192 s) stands 5.2 m outside the outermost mapped
/// track, on the side of Beotkkot-ro. Where it begins and ends is judged from the time
/// after the train leaves and the Nambu beltway bridge, to within some 150 m.
#[rustfmt::skip]
pub static SEEN_ON_FILM: &[LinesideRow] = &[
    ("video", "yellowGreen", 0., &[-8607.4, 8830.1, -8622.1, 8782.6, -8633.5, 8734.5, -8640.4, 8685.5, -8643.7, 8635.6, -8646.1, 8585.8], 0.),
];

/// Source, height, spacing, x and z pairs. Trees along the line as the side
/// windows show them; the exact places and the species are not mapped.
pub type Grove = (&'static str, f64, f64, &'static [f64]);
#[rustfmt::skip]
pub static GROVES: &[Grove] = &[
    // Behind the block wall north of Doksan (#54166, #54167).
    ("cab", 7.4, 10.5, &[-7895.3, 10848.8, -8052.4, 10403.7]),
    // Beyond the street east of the Seodongtan branch (#56011-#56026).
    ("cab", 8.2, 6.4, &[5317.4, 40594.7, 5352.5, 40606.2, 5388.2, 40614.9, 5427.1, 40626.1, 5465.8, 40635.5, 5504.1, 40644.5, 5541.9, 40653.9, 5579.5, 40664.2, 5617.3, 40675.1, 5655.7, 40685.5, 5694., 40695.2, 5730.2, 40705.8, 5764., 40720.2, 5796.7, 40739.1, 5830.2, 40760.6, 5866.4, 40780.6, 5905.6, 40795.1, 5945.6, 40804.4, 5984.4, 40811.7]),
    // Thicket on the bank between Gasan and Guro (#54175-#54177).
    ("cab", 2.6, 1.9, &[-8650.7, 8500.7, -8651.7, 8467.4, -8652.7, 8434., -8653.8, 8400.6, -8653.7, 8367.1, -8653.7, 8333.7, -8653.7, 8300.3, -8659.4, 8270.6, -8665.2, 8241., -8672.3, 8201.3, -8674.6, 8161.4, -8676.9, 8121.4, -8679.3, 8081.5, -8681.7, 8041.6, -8683.9, 8001.7, -8686., 7961.8, -8688.2, 7921.7]),
];

/// Pines which only the app draws, behind the green fence south of Gasan
/// (7IZCumA9B_c 153 to 162 s). They stand 3.5 m behind the fence, an estimate.
#[rustfmt::skip]
pub static PINES: &[Grove] = &[
    ("video", 7.4, 9., &[-8052.2, 10397.4, -8161.7, 10088.2]),
];

/// Source, height above the rail, depth away from the line, the two ends of
/// the side which faces it. Long low buildings seen from the side windows;
/// their place along the line is read to within some 80 m.
pub type LowHall = (&'static str, f64, f64, [f64; 4], Option<House>);
/// A walk-up building of `floors` storeys instead of a low shed. `band` is the
/// painted sill course over each row of windows.
#[derive(Clone, Copy)]
pub struct House {
    pub floors: f64,
    pub wall: u32,
    pub band: u32,
}
const fn house(floors: f64, wall: u32, band: u32) -> Option<House> {
    Some(House { floors, wall, band })
}
pub static SHEDS: [LowHall; 5] = [
    // White with two dull red bands over a row of windows, north of
    // Geumcheon-gu Office (#54162). The map leaves this strip empty.
    ("cab", 4.7, 6.6, [-7554.4, 11842.8, -7583.8, 11752.7], None),
    // Brick walk-ups behind the green barrier east of Singil (#41125). The place
    // is judged from the bend of the outer tracks, which are the main line there.
    ("cab", 10.9, 10., [-5150.4, 5554.2, -5137., 5564.4], house(4., 0x7d6352, 0x9c3b34)),
    ("cab", 8.3, 9., [-5134., 5567.1, -5122.6, 5576.1], house(3., 0xa58f78, 0xb7a78f)),
    ("cab", 8.6, 9., [-5118.6, 5579.8, -5106.4, 5590.], house(3., 0x86695a, 0x5f4034)),
    ("cab", 7.2, 8., [-5102.4, 5593.1, -5091.6, 5602.7], house(2., 0x8a6a58, 0x9a8472)),
];
