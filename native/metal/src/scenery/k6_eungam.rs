use super::*;

pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, roof: f32) {
    // The sign tops are at 5.37 m; only their hangers enter the plenum.
    let y = roof - 1.28;
    // Both halves end at the track midpoint, even as the island tapers.
    let edge_b = edge
        + if s == a.side {
            0.
        } else {
            offset(b) - offset(a)
        };
    let deck_b = deck + (b.gap - a.gap) * 0.5;
    let lamp = LIT | 0xf3f8ff;
    let trim = 0x858581;
    for (d, w, h, color) in [(0.16, 0.45, y, trim), (0.23, 0.31, y - 0.018, lamp)] {
        strip(
            m,
            a,
            b,
            edge + s * d,
            edge_b + s * d,
            h,
            h,
            s * w,
            0.,
            color,
        );
    }

    // Six panel widths from the door light to the island centre.
    let point = |col: f32, z: f32, h: f32| {
        let x = |e: f32, width: f32| e + s * (0.61 + col * (width - 0.61) / 6.);
        a.at(x(edge, deck), y + h, 0.)
            .lerp(b.at(x(edge_b, deck_b), y + h, 0.), z / 5.)
    };
    m.quad(
        point(0., 0., 0.07),
        point(0., 5., 0.07),
        point(6., 5., 0.07),
        point(6., 0., 0.07),
        0x686661,
    );
    for i in 0..6 {
        let left = i as f32 + 0.01;
        let right = left + 0.98;
        let mut j = 0;
        while j < 8 {
            // Two double-length light trays between the sign hangers.
            let fixture = i == 2 && matches!(j, 1 | 5);
            let start = j as f32 * 0.625 + 0.006;
            j += if fixture { 2 } else { 1 };
            let end = j as f32 * 0.625 - 0.006;
            let corners = |inset: f32, h: f32| {
                [
                    point(left + inset, start + inset, h),
                    point(left + inset, end - inset, h),
                    point(right - inset, end - inset, h),
                    point(right - inset, start + inset, h),
                ]
            };
            let panel = corners(0., 0.);
            if fixture {
                let lens = corners(0.065, 0.045);
                for k in 0..4 {
                    let next = (k + 1) % 4;
                    m.quad(panel[k], panel[next], lens[next], lens[k], trim);
                }
                m.tinted_quad(lens, [lamp; 4]);
            } else {
                m.tinted_quad(panel, [0xe4dfcf; 4]);
            }
        }
    }
}
