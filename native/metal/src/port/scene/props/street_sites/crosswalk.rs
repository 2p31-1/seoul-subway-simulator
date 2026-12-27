//! Sindorim. Add fittings only to the existing marked crossing, its poles
//! and posts. Dynamic ground LEDs remain owned by road_crossing.
use super::super::{Batch, Frame, Lod, Mat, Matrix4, Quaternion, UNITS, Vector3, add_detail, js, v3};
use super::on_surface;
use super::roadside::{Approach, crossing};
use crate::canvas::{canvas_map, hex};
use crate::material::Material;
use crate::scene::road_network::Road;
use crate::scene::street_signals::{SignalSite, signal_layout};
use std::sync::Arc;

// One shared, lit 6 × 6 dot plate. The station material has 5 × 5.
// https://www.law.go.kr/flDownload.do?bylClsCd=110201&flSeq=86716293#page=15
fn warning_plate(b: &Batch) -> Mat {
    struct Plate(Mat);
    b.kit
        .memo
        .peek(|| {
            let texture = Arc::new(canvas_map(192., 192., |c, w, h| {
                c.set_fill_style(hex(0xb58930));
                c.fill_rect(0., 0., w, h);
                c.set_fill_style(hex(0xecaf32));
                c.fill_rect(1.5, 1.5, w - 3., h - 3.);
                for i in 0..6 {
                    for j in 0..6 {
                        for (dy, r, color) in [(2., 9., 0xb58220), (0., 9., 0xffd04f), (-1., 7., 0xfbc13e)] {
                            c.set_fill_style(hex(color));
                            c.begin_path();
                            c.arc(i as f64 * 32. + 16., j as f64 * 32. + 16. + dy, r, 0., 2. * js::PI);
                            c.fill();
                        }
                    }
                }
            }));
            Plate(b.kit.set(
                "Sindorim warning tile",
                Material {
                    map: Some(texture.clone()),
                    bump_map: Some(texture),
                    bump_scale: 0.032,
                    roughness: 0.69,
                    ..Material::standard()
                },
            ))
        })
        .0
}

// 12 × 2 plates fitted to the pre-existing 3.56 × 0.56 m strip, not the
// nominal 300 mm pitch. +X points towards the kerb, +Z follows the street.
pub(super) fn tactile(f: &Frame<'_>, stretch: f64, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        let tile = warning_plate(f.batch);
        let step = 3.56 * stretch / 12.;
        for k in 0..12 {
            let z = (k as f64 - 5.5) * step;
            for x in [-0.14, 0.14] {
                f.pad(tile, x, 0.003, z, 0.28, step, 0xffffff);
            }
        }
        // End the guide at the longitudinal line. The warning tiles overlap
        // 40 mm of the existing spur, and sit 2.5 mm higher.
        let guide = Frame::new(f.batch, f.p, f.yaw + js::PI / 2.);
        for z in [-0.42, -0.70] {
            guide.pad(Mat::RIBS, 0., 0.0005, z, 0.28 * stretch, 0.28, 0xffffff);
        }
    }
    v3(1.13, 0.01, 3.56 * stretch)
}

// Dark posts with pale rings, https://youtu.be/540SyAKXUAQ?t=318.
// The square post and its existing yellow reflector stay in place. The
// steel shoe begins above the underlying warning tiles at y = 0.1695.
pub(super) fn post(f: &Frame<'_>, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        f.block(0., 0.458, 0., 0.164, 0.024, 0.164, 0xe5dfca);
        f.block(0., 0.725, 0., 0.155, 0.016, 0.155, 0x292d30);
        f.block(0., 0.558, 0., 0.164, 0.014, 0.164, 0xe5dfca);
        f.block(0., 0.737, 0., 0.132, 0.009, 0.132, 0x555958);
        f.block(0., 0.010, 0., 0.238, 0.025, 0.238, 0x444542);
        f.block(0., 0.039, 0., 0.181, 0.034, 0.181, 0x35383a);
        for x in [-0.096, 0.096] {
            for z in [-0.096, 0.096] {
                f.block(x, 0.026, z, 0.015, 0.009, 0.015, 0x888783);
            }
        }
    }
    v3(0.24, 0.75, 0.24)
}

pub(crate) fn at_crossing(b: &Batch, road: &Road, sign: f64, p: Vector3, dir: Vector3, rot: Quaternion) {
    let Some(approach) = crossing(road) else { return };
    if sign < 0. {
        return;
    }
    // Host p is at +0.78 from the edge and +0.11 in world Y. The strips
    // use a true normal offset while the bollards are upright.
    let yaw = js::atan2(dir.x, dir.z);
    let stretch = 1. / js::hypot(&[dir.x, dir.z]);
    let mut pose = *Matrix4::new().compose(v3(p.x, p.y - 0.11, p.z), rot, v3(1., 1., 1.));
    pose.multiply(*Matrix4::new().make_translation(0.12, 0.1695, 0.));
    on_surface(b, pose, |local, lod| {
        tactile(&Frame::new(local, v3(0., 0., 0.), 0.), stretch, lod);
    });
    // https://youtu.be/540SyAKXUAQ?t=294 shows the yellow warning strip
    // on the station side too. Reflective posts are clear only at 318 s.
    if approach != Approach::Plaza {
        return;
    }
    add_detail(b, p, "Sindorim bollards", |detail, lod| {
        for t in [-1.63, 1.63] {
            let mut q = *p.clone().add_scaled_vector(dir, t);
            q.y += 0.060;
            post(&Frame::new(detail, q, yaw), lod);
        }
    });
}

// A small box is visible on the station-side pole at 294 s. The yellow
// body and black bezel already exist in street_signals::fixtures. Bolt a
// steel push plate to that bezel, not a second box on the opposite side.
// The slots and button function are estimates. No sound or logic.
pub(super) fn button(f: &Frame<'_>, lod: Lod) -> Vector3 {
    if lod == Lod::Near {
        f.block(0., 0.147, -0.061, 0.186, 0.015, 0.157, 0x4b4e51);
        for i in 0..4 {
            f.face(0., 0.073 + i as f64 * 0.014, -0.023, 0.098, 0.006, 0x252629);
        }
        for x in [-0.068, 0.068] {
            for y in [-0.153, 0.121] {
                f.face(x, y, -0.023, 0.009, 0.009, 0x605c53);
            }
        }
        f.face(0., -0.107, -0.023, 0.106, 0.042, 0xeae5cc);
        for (z, width, color) in [(0.005, 0.09, 0x696e70), (0.015, 0.067, 0xb6b7ad)] {
            let p = f.at(0., 0., z);
            let m = *Matrix4::new()
                .make_rotation_y(f.yaw)
                .multiply(*Matrix4::new().make_rotation_x(js::PI / 2.))
                .scale(v3(width, 0.012, width))
                .set_position(p.x, p.y, p.z);
            f.batch.add(&UNITS.pillar, Mat::BASE, &m, color);
        }
    }
    v3(0.19, 0.35, 0.22)
}

/// Called only after fixtures has accepted and de-duplicated the site.
pub(crate) fn at_signal(b: &Batch, road: &Road, c: &SignalSite) {
    if !c.is_signal() || crossing(road) != Some(Approach::Station) {
        return;
    }
    let Some(pole) = signal_layout(c).into_iter().find(|a| a.sign > 0.) else {
        return;
    };
    // Do not extrapolate this detail to poles moved away from an exit.
    if !(2.5..2.95).contains(&pole.s) {
        return;
    }
    // The casing projects 0.225 + 0.032/2 metres from the pole centre.
    let q = pole.q - 0.241;
    let p = v3(
        c.x + c.dx * pole.s - c.dz * q,
        c.y + c.grade * pole.s + 1.08,
        c.z + c.dz * pole.s + c.dx * q,
    );
    add_detail(b, p, "Sindorim crossing control", |detail, lod| {
        button(&Frame::new(detail, p, js::atan2(c.dz, -c.dx)), lod);
    });
}
