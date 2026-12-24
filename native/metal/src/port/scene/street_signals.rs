//! `src/scene/street-signals.ts`.
use super::geometry::Batch;
use super::road_features::Control;
use super::subway_entrances::at_entrance;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::Mat;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

/// `Crossing & {control?, turns?}`.
#[derive(Debug)]
pub struct SignalSite {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub width: f64,
    /// 0 or 1. Paired crossings on a divided road take over each other's.
    pub second_axis: AtomicBool,
    pub forward: f64,
    pub back: f64,
    pub divided: bool,
    pub grade: f64,
    pub control: Option<Control>,
    pub turns: f64,
}
impl SignalSite {
    pub fn axis(&self) -> f64 {
        self.second_axis.load(Ordering::Relaxed) as u32 as f64
    }
    pub fn is_signal(&self) -> bool {
        self.control == Some(Control::Signal)
    }
    pub fn is_junction(&self) -> bool {
        self.control == Some(Control::Junction)
    }
}
pub fn countdown(c: &SignalSite) -> bool {
    c.control == Some(Control::Signal) && c.forward + c.back >= 6.
}
pub fn curb(c: &SignalSite, sign: f64) -> f64 {
    sign * (c.width * 0.5 + if sign < 0. && c.divided { 0.12 } else { 0.62 })
}
pub const LENS_PITCH: f64 = 0.439;
pub const HEAD_HEIGHT: f64 = 5.69;
pub const ARM_OFFSET: f64 = 2.54;
const CASING: u32 = 0x202527;
const STEEL: u32 = 0x7c8688;
const GALVANIZED: u32 = 0x9ba3a0;
struct Shapes {
    face: Arc<Geometry>,
    shade: Arc<Geometry>,
    column: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| Shapes {
    // Flare the lens seat into the housing without adding a separate bezel mesh.
    face: Arc::new(CylinderGeometry(&[0.172, 0.192, 0.048, 18.]).rotate_x(PI / 2.).bound()),
    shade: Arc::new(CylinderGeometry(&[0.182, 0.196, 0.247, 16., 1., 1., -PI / 2., PI]).rotate_x(-PI / 2.).bound()),
    column: Arc::new(CylinderGeometry(&[0.078, 0.117, 1., 10.]).bound()),
});
#[derive(Clone, Debug, PartialEq)]
pub struct Approach {
    pub sign: f64,
    pub s: f64,
    pub q: f64,
    pub heads: Vec<f64>,
    pub arrow: bool,
}

/// One layout supplies the fixed lenses and the animated aspects. The
/// Yeongdeungpo station reference has two heads on a single braced arm.
/// https://map.kakao.com/?panoid=1212737322&pan=148&map_attribute=ROADVIEW
/// OSM turn bits describe the forward lanes only. A wider approach without
/// left-turn markings still uses three lenses, repeated across the lanes.
pub fn signal_layout(c: &SignalSite) -> Vec<Approach> {
    let mut sides = vec![];
    if c.control == Some(Control::Uncontrolled) {
        return sides;
    }
    for sign in [1., -1.] {
        let n = if sign > 0. { c.forward } else { c.back };
        let pitch = (c.width - 0.62) / (c.forward + c.back);
        let centre = sign * (c.width - 0.62 - pitch * n) * 0.5;
        let arrow = sign > 0. && (0..n as i32).any(|i| js::to_int32(c.turns) & 1i32.wrapping_shl(3 * i as u32) != 0);
        let pair = n >= 4. || n >= 3. && (arrow || c.control == Some(Control::Signal));
        let delta = sign * pitch * n * 0.23;
        let heads = if n == 0. {
            vec![]
        } else if pair {
            vec![centre + delta, centre - delta]
        } else {
            vec![centre]
        };
        if n == 0. && c.control == Some(Control::Junction) {
            continue;
        }
        // The post makes way for the people at the mouth of a subway exit.
        let q = curb(c, sign);
        let free = |s: &f64| !at_entrance(c.x + c.dx * s - c.dz * q, c.z + c.dz * s + c.dx * q, 0.25);
        let steps = if sign > 0. && c.control == Some(Control::Junction) { 2. } else { 10. };
        if let Some(s) = js::range_to(0., steps).map(|i| sign * (ARM_OFFSET + 0.4 * i)).find(free) {
            sides.push(Approach { sign, s, q, heads, arrow });
        }
    }
    sides
}
/// The five rounded centimetres the web joins to a string.
pub fn signal_key(c: &SignalSite) -> [i64; 5] {
    [c.x, c.y, c.z, c.dx, c.dz].map(|v| js::round(v * 100.) as i64)
}
/// `placed` holds the sites whose fixtures this batch already has.
pub fn fixtures(b: &Batch, placed: &mut HashSet<[i64; 5]>, c: &SignalSite) {
    if c.control == Some(Control::Uncontrolled) {
        return;
    }
    if !placed.insert(signal_key(c)) {
        return;
    }
    let shapes = &*SHAPES;
    let &SignalSite { x, y, z, dx, dz, .. } = c;
    let yaw = js::atan2(dx, dz);
    for Approach { sign, s, q, heads, arrow } in signal_layout(c) {
        let point = |r: f64, h: f64, d: f64| {
            let t = s - sign * d;
            v3(x + dx * t - dz * r, y + h + s * c.grade, z + dz * t + dx * r)
        };
        let block_at = |r: f64, h: f64, w: f64, height: f64, l: f64, color: u32, d: f64| {
            let p = point(r, h, d);
            b.block(Mat::BASE, p.x, p.y, p.z, w, height, l, color, yaw);
        };
        let block = |r, h, w, height, l, color| block_at(r, h, w, height, l, color, 0.);
        let tall = !heads.is_empty();
        let height = if tall { 7.13 } else { 3.04 };
        let p = point(q, height * 0.5, 0.);
        b.add(&shapes.column, Mat::BASE, Matrix4::new().make_scale(1., height, 1.).set_position(p.x, p.y, p.z), STEEL);
        block(q, 0.43, 0.29, 0.88, 0.29, 0x484e4f);
        block(q, 0.91, 0.313, 0.084, 0.313, GALVANIZED);
        block(q, 0.18, 0.388, 0.17, 0.388, 0x535859);
        block(q, 0.083, 0.435, 0.05, 0.435, 0x373e40);
        block(q, 0.56, 0.304, 0.062, 0.304, 0xd4b354);
        if tall {
            let tip = heads[heads.len() - 1] - sign * if arrow { 1.04 } else { 0.82 };
            let boom = |r: f64, h: f64, a: f64, k: f64, w: f64, col: u32| {
                b.rod(Mat::BASE, point(r, h, 0.), point(a, k, 0.), w * 0.5, col, w);
            };
            boom(q, 6.1, tip, 6.1, 0.134, STEEL);
            boom(q, 7.02, tip + sign * 0.3, 6.17, 0.034, 0x43494a);
            boom(q, 5.29, q + (tip - q) * 0.26, 6.1, 0.083, STEEL);
            block(q, 6.11, 0.263, 0.38, 0.271, 0x525a5a);
            block(q, 7.07, 0.195, 0.08, 0.195, 0xb7bcba);
            for &r in &heads {
                let n = if arrow { 4. } else { 3. };
                let width = n * LENS_PITCH + 0.075;
                for side in [-1., 1.] {
                    let hanger = r + side * width * 0.3;
                    block(hanger, 5.996, 0.072, 0.28, 0.082, CASING);
                    block(hanger, 6.1, 0.109, 0.168, 0.169, GALVANIZED);
                }
                block(r, HEAD_HEIGHT, width, 0.49, 0.232, CASING);
                block_at(r, HEAD_HEIGHT, width - 0.04, 0.423, 0.022, 0x353c3e, 0.12);
                block(r, HEAD_HEIGHT + 0.25, width + 0.04, 0.036, 0.265, 0x4a5050);
                block(r, HEAD_HEIGHT - 0.25, width + 0.04, 0.034, 0.25, 0x34393a);
                for i in 0..n as i32 {
                    let q = r + sign * (i as f64 - (n - 1.) * 0.5) * LENS_PITCH;
                    let mut mat = *Matrix4::new().make_rotation_y(yaw + if sign < 0. { PI } else { 0. });
                    let p = point(q, HEAD_HEIGHT, 0.138);
                    b.add(&shapes.face, Mat::RUBBER, mat.set_position(p.x, p.y, p.z), 0x0a1013);
                    let p = point(q, HEAD_HEIGHT, 0.262);
                    b.add(&shapes.shade, Mat::RUBBER, mat.set_position(p.x, p.y, p.z), 0x171d20);
                }
            }
        }
        if c.control == Some(Control::Junction) {
            continue;
        }
        // Seoul's stacked pedestrian aspects and optional time display.
        // https://mediahub.seoul.go.kr/archives/2013423
        for h in [2.73, 2.07] {
            block(q, h, 0.23, 0.061, 0.224, GALVANIZED);
        }
        for &h in if countdown(c) { &[2.6, 2.2, 1.78][..] } else { &[2.6, 2.2] } {
            block(q - sign * 0.21, h, 0.25, 0.393, 0.395, CASING);
            block(q - sign * 0.342, h, 0.026, 0.354, 0.353, 0x10141a);
            block(q - sign * 0.4, h + 0.183, 0.19, 0.027, 0.395, 0x191b20);
        }
        block(q - sign * 0.135, 1.06, 0.16, 0.33, 0.17, 0xe4bc38);
        block(q - sign * 0.225, 1.08, 0.032, 0.108, 0.111, CASING);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, course, model, Value};

    fn site(v: &Value) -> SignalSite {
        let n = |k: &str| v[k].num();
        SignalSite {
            x: n("x"),
            y: n("y"),
            z: n("z"),
            dx: n("dx"),
            dz: n("dz"),
            width: n("width"),
            second_axis: AtomicBool::new(n("axis") == 1.),
            forward: n("forward"),
            back: n("back"),
            divided: v["divided"].bool(),
            grade: n("grade"),
            control: v["control"].some().map(|c| match c.text() {
                "signal" => Control::Signal,
                "junction" => Control::Junction,
                _ => Control::Uncontrolled,
            }),
            turns: n("turns"),
        }
    }

    #[test]
    fn same_as_web() {
        check("scene/street-signals", |case, input| {
            if case == "layout" {
                let layout = |v: &Value| {
                    let s = site(v);
                    let sides = signal_layout(&s).into_iter().map(|a| {
                        Value::object([
                            ("sign", a.sign.into()),
                            ("s", a.s.into()),
                            ("q", a.q.into()),
                            ("heads", Value::F64(a.heads)),
                            ("arrow", a.arrow.into()),
                        ])
                    });
                    Value::object([
                        ("key", signal_key(&s).map(|v| v as f64).into()),
                        ("countdown", countdown(&s).into()),
                        ("layout", Value::List(sides.collect())),
                    ])
                };
                return Value::List(input.list().iter().map(layout).collect());
            }
            let kit = crate::material::Surfaces::open();
            let b = Batch::new(&course(input), &kit, "");
            let mut placed = HashSet::new();
            for s in input["sites"].list() {
                fixtures(&b, &mut placed, &site(s));
            }
            model(&b.finish(), &kit)
        });
    }
}
