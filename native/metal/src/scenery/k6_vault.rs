use super::*;

pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, deck: f32, roof: f32) {
    let x = |t: f32| edge + s * t;
    let door = 0.16;
    let shoulder = deck - 0.66;
    let spring = roof - 1.23;
    // Keep the crown below the crossbeams and the spring above the sign faces.
    let profile = |i: i32| {
        let u = i as f32 / 12.;
        let t = door + (shoulder - door) * u;
        (x(t), roof - 0.58 - 0.65 * (2. * u - 1.).powi(2))
    };

    // Flush transverse joints follow the actual bay chord, including on curves.
    let mut panels = |(l, y): (f32, f32), (r, z): (f32, f32), paint: u32| {
        let p = a.at(l, y, 0.);
        let q = a.at(r, z, 0.);
        let u = b.at(l, y, 0.);
        let v = b.at(r, z, 0.);
        for j in 0..5 {
            let t = j as f32 / 5.;
            let end = (j + 1) as f32 / 5.;
            let joint = end - 0.003;
            let h = p.lerp(u, joint);
            let k = q.lerp(v, joint);
            m.quad(p.lerp(u, t), h, k, q.lerp(v, t), paint);
            m.quad(h, p.lerp(u, end), q.lerp(v, end), k, 0xaaa79f);
        }
    };
    for i in 0..12 {
        panels(profile(i), profile(i + 1), 0xe3dac5);
    }
    // Leave the route band on the backing wall exposed.
    panels(profile(12), (x(deck - 0.02), 3.12), 0xe5e5e1);

    // Track-facing fascia and continuous recessed diffuser above the screen doors.
    let l = x(door);
    let r = x(0.41);
    let lip = spring - 0.10;
    strip(m, a, b, l, l, lip, lip, 0., roof - lip, 0x858581);
    strip(m, a, b, r, r, lip, lip, 0., 0.22, STEEL);
    level(m, a, b, l, x(0.19), lip, STEEL);
    level(m, a, b, x(0.19), x(0.38), lip, LIT | 0xf4f8ff);
    level(m, a, b, x(0.38), r, lip, STEEL);
}
