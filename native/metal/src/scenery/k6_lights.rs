use super::*;

pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, roof: f32, code: &str) {
    // The vault crown is 0.58 m below the roof. Interpolate both ends of
    // each fitting along the same chords as the ceiling, even on curves.
    let lamp = |m: &mut Mesh, t: f32, z: f32, width: f32, length: f32, drop: f32, light: u32| {
        let rim = |inset: f32, depth: f32| {
            let point = |side: f32, end: f32| {
                let x = edge + s * t + side * (width * 0.5 - inset);
                let y = roof - depth;
                let u = (z + end * (length * 0.5 - inset)) / 5.;
                a.at(x, y, 0.).lerp(b.at(x, y, 0.), u)
            };
            [
                point(-1., -1.),
                point(-1., 1.),
                point(1., 1.),
                point(1., -1.),
            ]
        };
        let top = rim(0., 0.57);
        let lip = rim(0., drop);
        let lens = rim(0.045, drop - 0.032);
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad(top[i], top[j], lip[j], lip[i], STEEL);
            m.quad(lip[i], lip[j], lens[j], lens[i], 0x494e50);
        }
        m.quad(lens[0], lens[1], lens[2], lens[3], LIT | light);
    };

    match code {
        // Korea University: narrow, nearly uninterrupted crown run.
        "640" => lamp(m, 2.71, 2.5, 0.29, 4.98, 0.68, 0xfff9e5),
        // Hangangjin: paired longitudinal rows flanking the columns.
        "631" => {
            for t in [1.65, 3.86] {
                for z in [1.25, 3.75] {
                    lamp(m, t, z, 0.34, 1.60, 0.81, 0xf3f7ff);
                }
            }
        }
        // Dokbawi: short twin panels in each one-metre ceiling bay.
        "613" => {
            for i in 0..5 {
                for t in [2.14, 2.56] {
                    lamp(m, t, i as f32 + 0.5, 0.4, 0.72, 0.73, 0xfff4ec);
                }
            }
        }
        _ => {}
    }
}
