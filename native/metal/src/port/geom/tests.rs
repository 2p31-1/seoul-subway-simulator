use super::*;
use crate::js::{self, PI};
use crate::oracle::{Value, check, sequence};
use crate::scene::geometry::random;

const ORDERS: [Order; 6] = [Order::XYZ, Order::YXZ, Order::ZXY, Order::ZYX, Order::YZX, Order::XZY];
fn outline() -> Shape {
    let mut s = Shape::new();
    s.move_to(-1., -1.).line_to(1.4, -1.).bezier_curve_to(1.6, 0., 1.2, 0.8, 0.7, 1.1).quadratic_curve_to(0., 1.6, -1., 1.);
    s.absarc(-0.9, 0., 0.4, PI / 2., -PI / 2., true);
    let mut h = Path::new();
    h.absarc(0.2, 0.1, 0.35, 0., PI * 2., false);
    s.holes.push(h);
    s
}
fn big() -> Shape {
    let mut s = Shape::new();
    let r = random(77.);
    for i in 0..120 {
        let a = i as f64 / 120. * PI * 2.;
        let k = 1. + r.next() * 0.8;
        let (x, y) = (k * js::cos(a), k * js::sin(a));
        if i > 0 { s.line_to(x, y) } else { s.move_to(x, y) };
    }
    for x in [-0.4, 0.1] {
        let mut h = Path::new();
        h.move_to(x, 0.).line_to(x + 0.2, 0.).line_to(x + 0.2, 0.2).line_to(x, 0.2);
        s.holes.push(h);
    }
    s
}
fn curve() -> CatmullRomCurve3 {
    CatmullRomCurve3::new(vec![v3(0., 0., 0.), v3(1., 2., 0.5), v3(3., 1., -1.), v3(5., 4., 2.)])
}
fn all(list: &[Geometry]) -> Value {
    Value::List(list.iter().map(Into::into).collect())
}
fn matrices(v: &[f64], i: usize) -> Value {
    let e = Euler::ordered(v[0], v[1], v[2], ORDERS[i % 6]);
    let q = *Quaternion::default().set_from_euler(e);
    let m = *Matrix4::new().compose(v3(v[3], v[4], v[5]), q, v3(v[6], v[7], v[8]));
    let (p, q2, s) = m.decompose();
    let (a, b) = (v3(v[0], v[3], v[6]), v3(v[1], v[4], v[7]));
    let unit = |v: Vector3| *v.clone().normalize();
    Value::List(vec![
        m.into(),
        q.into(),
        (*Matrix4::new().make_rotation_from_euler(e)).into(),
        (*Euler::default().set_from_quaternion(q, ORDERS[(i + 1) % 6])).into(),
        p.into(),
        q2.into(),
        s.into(),
        (*m.clone().invert()).into(),
        (*Matrix3::default().get_normal_matrix(m)).into(),
        (*Quaternion::default().set_from_unit_vectors(unit(a), unit(b))).into(),
        (*q.clone().slerp(q2, 0.3)).into(),
        (*Matrix4::new().look_at(a, b, v3(0., 1., 0.))).into(),
        (*a.clone().apply_matrix4(m)).into(),
        (*a.clone().apply_quaternion(q)).into(),
        a.angle_to(b).into(),
        a.distance_to(b).into(),
        (*Matrix4::new().make_rotation_axis(unit(a), v[9])).into(),
        (*m.clone().multiply(*Matrix4::new().make_rotation_y(v[9]))).into(),
        (*Box3::new(v3(-1., -2., -3.), v3(1., 1., 2.)).apply_matrix4(m)).into(),
        (*Sphere::new(a, v[9].abs()).union(Sphere::new(b, 0.4)).apply_matrix4(m)).into(),
    ])
}

#[test]
fn same_as_three() {
    check("geom", |case, input| {
        let g: Geometry = match case.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "box" => BoxGeometry(&input.nums()),
            "plane" => PlaneGeometry(&input.nums()),
            "cylinder" => CylinderGeometry(&input.nums()),
            "cone" => ConeGeometry(&input.nums()),
            "sphere" => SphereGeometry(&input.nums()),
            "torus" => TorusGeometry(&input.nums()),
            "circle" => CircleGeometry(&input.nums()),
            "ring" => RingGeometry(&input.nums()),
            "tube" => TubeGeometry(&curve(), 24, 0.2, 7, false),
            "lathe" => LatheGeometry(&[v2(0., -0.5), v2(0.3, -0.4), v2(0.5, 0.2), v2(0.1, 0.6)], &[13.]),
            "icosahedron" => return all(&[0, 1, 2].map(|d| IcosahedronGeometry(0.7, d))),
            "octahedron" => return all(&[0, 1].map(|d| OctahedronGeometry(1.2, d))),
            "shape" => return all(&[ShapeGeometry(&outline(), 12), ShapeGeometry(&big(), 9)]),
            "extrude" => {
                return all(&[
                    ExtrudeGeometry(
                        &outline(),
                        Extrude { depth: 2., steps: 3, bevel_enabled: false, curve_segments: 9, ..Extrude::default() },
                    ),
                    ExtrudeGeometry(
                        &outline(),
                        Extrude { depth: 0.5, bevel_thickness: 0.1, bevel_size: Some(0.05), bevel_segments: 2, ..Extrude::default() },
                    ),
                    ExtrudeGeometry(&big(), Extrude { depth: 1., bevel_enabled: false, ..Extrude::default() }),
                ]);
            }
            "moved" => {
                let mut cube = BoxGeometry(&[]);
                cube.groups.clear();
                return all(&[
                    CylinderGeometry(&[0.3, 0.4, 2., 9.]).translate(3., 1., -2.).rotate_x(0.7).scale(1., 2., 0.5).rotate_y(1.1),
                    BoxGeometry(&[1., 2., 3.]).to_non_indexed(),
                    SphereGeometry(&[1., 9., 7.]).scale(1., 2., 3.).compute_vertex_normals(),
                    merge_geometries(&[cube, SphereGeometry(&[1., 5., 4.])]),
                ]);
            }
            "random" => return sequence(&random(input["seed"].num()), 50).into_iter().map(|v| (v - 0.5) * 2.).collect::<Vec<_>>().into(),
            "matrices" => return Value::List(input.list().iter().enumerate().map(|(i, v)| matrices(&v.nums(), i)).collect()),
            "colors" => {
                let mut out: Vec<Value> = input.list().iter().map(|s| color(s.text()).into()).collect();
                out.extend([0xb3b4ae, 0x010203, 0xffffff].map(|h| (*color(h).multiply_scalar(0.7)).into()));
                out.push((*color(0x336699).offset_hsl(0.1, 0.1, -0.05)).into());
                out.push((*color(0x336699).lerp(color(0xffcc00), 0.35)).into());
                out.push(format!("#{}", rgb(0.3, 0.02, 0.9).get_hex_string()).into());
                return Value::List(out);
            }
            "curve" => {
                let c = curve();
                return Value::List(vec![
                    c.get_points(40).into(),
                    c.get_spaced_points(33).into(),
                    c.get_tangent_at(0.37).into(),
                    c.get_length().into(),
                ]);
            }
            _ => panic!("{case}"),
        };
        (&g).into()
    });
}
