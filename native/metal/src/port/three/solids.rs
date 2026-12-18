//! Geometry constructors. Arguments follow the JavaScript order; leave
//! trailing ones out to get the defaults: `BoxGeometry(&[1., 2.])`.
//! Flags such as `openEnded` are 1 or 0.
#![allow(non_snake_case)]
use super::{BufferAttribute, BufferGeometry, Curve, Float32BufferAttribute, Vector2, Vector3, clamp, compute_frenet_frames, v3};
use crate::js::{self, PI};

fn fill<const N: usize>(args: &[f64], defaults: [f64; N]) -> [f64; N] {
    assert!(args.len() <= N, "too many arguments");
    let mut out = defaults;
    out[..args.len()].copy_from_slice(args);
    out
}

#[derive(Default)]
struct Parts {
    indices: Vec<usize>,
    vertices: Vec<f64>,
    normals: Vec<f64>,
    uvs: Vec<f64>,
}
impl Parts {
    fn build(&self) -> BufferGeometry {
        BufferGeometry::solid(&self.indices, &self.vertices, &self.normals, &self.uvs)
    }
    fn vertex(&mut self, v: Vector3) {
        self.vertices.extend([v.x, v.y, v.z]);
    }
    fn normal(&mut self, v: Vector3) {
        self.normals.extend([v.x, v.y, v.z]);
    }
    fn quad(&mut self, a: usize, b: usize, c: usize, d: usize) {
        self.indices.extend([a, b, d, b, c, d]);
    }
}

/// width, height, depth, widthSegments, heightSegments, depthSegments
pub fn BoxGeometry(args: &[f64]) -> BufferGeometry {
    let [width, height, depth, ws, hs, ds] = fill(args, [1.; 6]);
    let (ws, hs, ds) = (ws.floor(), hs.floor(), ds.floor());
    let mut p = Parts::default();
    let mut groups = vec![];
    // Axis numbers stand for the names 'x', 'y' and 'z'.
    let mut plane = |u: usize, v: usize, w: usize, udir: f64, vdir: f64, width: f64, height: f64, depth: f64, gx: f64, gy: f64| {
        let (sw, sh) = (width / gx, height / gy);
        let (hw, hh, hd) = (width / 2., height / 2., depth / 2.);
        let (nx, ny) = (gx as usize, gy as usize);
        let first = p.vertices.len() / 3;
        for iy in 0..=ny {
            let y = iy as f64 * sh - hh;
            for ix in 0..=nx {
                let x = ix as f64 * sw - hw;
                let mut vector = Vector3::default();
                vector.set_component(u, x * udir).set_component(v, y * vdir).set_component(w, hd);
                p.vertex(vector);
                vector.set_component(u, 0.).set_component(v, 0.).set_component(w, if depth > 0. { 1. } else { -1. });
                p.normal(vector);
                p.uvs.extend([ix as f64 / gx, 1. - iy as f64 / gy]);
            }
        }
        let start = p.indices.len();
        for iy in 0..ny {
            for ix in 0..nx {
                let a = first + ix + (nx + 1) * iy;
                let b = first + ix + (nx + 1) * (iy + 1);
                p.quad(a, b, b + 1, a + 1);
            }
        }
        groups.push((start, p.indices.len() - start));
    };
    plane(2, 1, 0, -1., -1., depth, height, width, ds, hs);
    plane(2, 1, 0, 1., -1., depth, height, -width, ds, hs);
    plane(0, 2, 1, 1., 1., width, depth, height, ws, ds);
    plane(0, 2, 1, 1., -1., width, depth, -height, ws, ds);
    plane(0, 1, 2, 1., -1., width, height, depth, ws, hs);
    plane(0, 1, 2, -1., -1., width, height, -depth, ws, hs);
    let out = p.build();
    for (i, (start, count)) in groups.into_iter().enumerate() {
        out.add_group(start, count, i);
    }
    out
}

/// width, height, widthSegments, heightSegments
pub fn PlaneGeometry(args: &[f64]) -> BufferGeometry {
    let [width, height, gx, gy] = fill(args, [1.; 4]);
    let (hw, hh) = (width / 2., height / 2.);
    let (gx, gy) = (gx.floor(), gy.floor());
    let (nx, ny) = (gx as usize, gy as usize);
    let (sw, sh) = (width / gx, height / gy);
    let mut p = Parts::default();
    for iy in 0..=ny {
        let y = iy as f64 * sh - hh;
        for ix in 0..=nx {
            p.vertices.extend([ix as f64 * sw - hw, -y, 0.]);
            p.normals.extend([0., 0., 1.]);
            p.uvs.extend([ix as f64 / gx, 1. - iy as f64 / gy]);
        }
    }
    for iy in 0..ny {
        for ix in 0..nx {
            let a = ix + (nx + 1) * iy;
            let b = ix + (nx + 1) * (iy + 1);
            p.quad(a, b, b + 1, a + 1);
        }
    }
    p.build()
}

/// radiusTop, radiusBottom, height, radialSegments, heightSegments, openEnded, thetaStart, thetaLength
pub fn CylinderGeometry(args: &[f64]) -> BufferGeometry {
    let [top, bottom, height, rs, hs, open, theta_start, theta_length] = fill(args, [1., 1., 1., 32., 1., 0., 0., PI * 2.]);
    let (rs, hs) = (rs.floor(), hs.floor());
    let (nr, nh) = (rs as usize, hs as usize);
    let half = height / 2.;
    let mut p = Parts::default();
    let mut groups = vec![];
    let slope = (bottom - top) / height;
    for y in 0..=nh {
        let v = y as f64 / hs;
        let radius = v * (bottom - top) + top;
        for x in 0..=nr {
            let u = x as f64 / rs;
            let theta = u * theta_length + theta_start;
            let (s, c) = (js::sin(theta), js::cos(theta));
            p.vertex(v3(radius * s, -v * height + half, radius * c));
            p.normal(*v3(s, slope, c).normalize());
            p.uvs.extend([u, 1. - v]);
        }
    }
    for x in 0..nr {
        for y in 0..nh {
            let a = y * (nr + 1) + x;
            let b = a + nr + 1;
            if top > 0. || y != 0 {
                p.indices.extend([a, b, a + 1]);
            }
            if bottom > 0. || y != nh - 1 {
                p.indices.extend([b, b + 1, a + 1]);
            }
        }
    }
    groups.push((0, p.indices.len(), 0));
    let mut cap = |is_top: bool| {
        let first = p.vertices.len() / 3;
        let start = p.indices.len();
        let (radius, sign) = if is_top { (top, 1.) } else { (bottom, -1.) };
        for _ in 1..=nr {
            p.vertices.extend([0., half * sign, 0.]);
            p.normals.extend([0., sign, 0.]);
            p.uvs.extend([0.5, 0.5]);
        }
        for x in 0..=nr {
            let u = x as f64 / rs;
            let theta = u * theta_length + theta_start;
            let (c, s) = (js::cos(theta), js::sin(theta));
            p.vertices.extend([radius * s, half * sign, radius * c]);
            p.normals.extend([0., sign, 0.]);
            p.uvs.extend([(c * 0.5) + 0.5, (s * 0.5 * sign) + 0.5]);
        }
        for x in 0..nr {
            let (c, i) = (first + x, first + nr + x);
            p.indices.extend(if is_top { [i, i + 1, c] } else { [i + 1, i, c] });
        }
        groups.push((start, p.indices.len() - start, if is_top { 1 } else { 2 }));
    };
    if !js::truthy(open) {
        if top > 0. {
            cap(true);
        }
        if bottom > 0. {
            cap(false);
        }
    }
    let out = p.build();
    for (start, count, material) in groups {
        out.add_group(start, count, material);
    }
    out
}
/// radius, height, radialSegments, heightSegments, openEnded, thetaStart, thetaLength
pub fn ConeGeometry(args: &[f64]) -> BufferGeometry {
    let [radius, height, rs, hs, open, start, length] = fill(args, [1., 1., 32., 1., 0., 0., PI * 2.]);
    CylinderGeometry(&[0., radius, height, rs, hs, open, start, length])
}

/// radius, widthSegments, heightSegments, phiStart, phiLength, thetaStart, thetaLength
pub fn SphereGeometry(args: &[f64]) -> BufferGeometry {
    let [radius, ws, hs, phi_start, phi_length, theta_start, theta_length] = fill(args, [1., 32., 16., 0., PI * 2., 0., PI]);
    let (ws, hs) = (ws.floor().max(3.), hs.floor().max(2.));
    let (nw, nh) = (ws as usize, hs as usize);
    let theta_end = js::min(theta_start + theta_length, PI);
    let mut p = Parts::default();
    for iy in 0..=nh {
        let v = iy as f64 / hs;
        let theta = theta_start + v * theta_length;
        let y = radius * js::cos(theta);
        let ring = (radius * radius - y * y).sqrt();
        let mut offset = 0.;
        if iy == 0 && theta_start == 0. {
            offset = 0.5 / ws;
        } else if iy == nh && theta_end == PI {
            offset = -0.5 / ws;
        }
        for ix in 0..=nw {
            let u = ix as f64 / ws;
            let phi = phi_start + u * phi_length;
            let vertex = v3(-ring * js::cos(phi), y, ring * js::sin(phi));
            p.vertex(vertex);
            p.normal(*vertex.clone().normalize());
            p.uvs.extend([u + offset, 1. - v]);
        }
    }
    for iy in 0..nh {
        for ix in 0..nw {
            let b = iy * (nw + 1) + ix;
            let (a, c) = (b + 1, b + nw + 1);
            if iy != 0 || theta_start > 0. {
                p.indices.extend([a, b, c + 1]);
            }
            if iy != nh - 1 || theta_end < PI {
                p.indices.extend([b, c, c + 1]);
            }
        }
    }
    p.build()
}

/// radius, tube, radialSegments, tubularSegments, arc, thetaStart, thetaLength
pub fn TorusGeometry(args: &[f64]) -> BufferGeometry {
    let [radius, tube, rs, ts, arc, theta_start, theta_length] = fill(args, [1., 0.4, 12., 48., PI * 2., 0., PI * 2.]);
    let (rs, ts) = (rs.floor(), ts.floor());
    let (nr, nt) = (rs as usize, ts as usize);
    let mut p = Parts::default();
    for j in 0..=nr {
        let v = theta_start + (j as f64 / rs) * theta_length;
        for i in 0..=nt {
            let u = i as f64 / ts * arc;
            let vertex = v3(
                (radius + tube * js::cos(v)) * js::cos(u),
                (radius + tube * js::cos(v)) * js::sin(u),
                tube * js::sin(v),
            );
            p.vertex(vertex);
            p.normal(*vertex.clone().sub(v3(radius * js::cos(u), radius * js::sin(u), 0.)).normalize());
            p.uvs.extend([i as f64 / ts, j as f64 / rs]);
        }
    }
    for j in 1..=nr {
        for i in 1..=nt {
            let a = (nt + 1) * j + i - 1;
            let b = (nt + 1) * (j - 1) + i - 1;
            p.quad(a, b, b + 1, a + 1);
        }
    }
    p.build()
}

/// radius, segments, thetaStart, thetaLength
pub fn CircleGeometry(args: &[f64]) -> BufferGeometry {
    let [radius, segments, theta_start, theta_length] = fill(args, [1., 32., 0., PI * 2.]);
    let segments = segments.max(3.);
    let n = segments as usize;
    let mut p = Parts::default();
    p.vertices.extend([0., 0., 0.]);
    p.normals.extend([0., 0., 1.]);
    p.uvs.extend([0.5, 0.5]);
    for s in 0..=n {
        let segment = theta_start + s as f64 / segments * theta_length;
        let (x, y) = (radius * js::cos(segment), radius * js::sin(segment));
        p.vertices.extend([x, y, 0.]);
        p.normals.extend([0., 0., 1.]);
        p.uvs.extend([(x / radius + 1.) / 2., (y / radius + 1.) / 2.]);
    }
    for i in 1..=n {
        p.indices.extend([i, i + 1, 0]);
    }
    p.build()
}

/// innerRadius, outerRadius, thetaSegments, phiSegments, thetaStart, thetaLength
pub fn RingGeometry(args: &[f64]) -> BufferGeometry {
    let [inner, outer, ts, ps, theta_start, theta_length] = fill(args, [0.5, 1., 32., 1., 0., PI * 2.]);
    let (ts, ps) = (ts.max(3.), ps.max(1.));
    let (nt, np) = (ts as usize, ps as usize);
    let mut p = Parts::default();
    let mut radius = inner;
    let step = (outer - inner) / ps;
    for _ in 0..=np {
        for i in 0..=nt {
            let segment = theta_start + i as f64 / ts * theta_length;
            let (x, y) = (radius * js::cos(segment), radius * js::sin(segment));
            p.vertices.extend([x, y, 0.]);
            p.normals.extend([0., 0., 1.]);
            p.uvs.extend([(x / outer + 1.) / 2., (y / outer + 1.) / 2.]);
        }
        radius += step;
    }
    for j in 0..np {
        for i in 0..nt {
            let a = i + j * (nt + 1);
            p.quad(a, a + nt + 1, a + nt + 2, a + 1);
        }
    }
    p.build()
}

/// `new T.LatheGeometry(points, segments, phiStart, phiLength)`.
pub fn LatheGeometry(points: &[Vector2], args: &[f64]) -> BufferGeometry {
    let [segments, phi_start, phi_length] = fill(args, [12., 0., PI * 2.]);
    let segments = segments.floor();
    let phi_length = clamp(phi_length, 0., PI * 2.);
    let last = points.len() - 1;
    let inverse = 1. / segments;
    let mut base = vec![];
    let mut previous = Vector3::default();
    for j in 0..=last {
        if j == last && j != 0 {
            previous.normalize();
            base.push(previous);
            continue;
        }
        let (dx, dy) = (points[j + 1].x - points[j].x, points[j + 1].y - points[j].y);
        let current = v3(dy * 1., -dx, dy * 0.);
        let mut normal = current;
        if j > 0 {
            normal.add(previous);
        }
        base.push(*normal.normalize());
        previous = current;
    }
    let mut p = Parts::default();
    for i in 0..=segments as usize {
        let phi = phi_start + i as f64 * inverse * phi_length;
        let (s, c) = (js::sin(phi), js::cos(phi));
        for j in 0..=last {
            p.vertices.extend([points[j].x * s, points[j].y, points[j].x * c]);
            p.uvs.extend([i as f64 / segments, j as f64 / last as f64]);
            p.normals.extend([base[j].x * s, base[j].y, base[j].x * c]);
        }
    }
    for i in 0..segments as usize {
        for j in 0..last {
            let a = j + i * points.len();
            let b = a + points.len();
            p.indices.extend([a, b, a + 1, b + 1, a + 1, b]);
        }
    }
    // Attributes come in another order here.
    BufferGeometry::new()
        .set_index(&p.indices)
        .set_attribute("position", Float32BufferAttribute(&p.vertices, 3))
        .set_attribute("uv", Float32BufferAttribute(&p.uvs, 2))
        .set_attribute("normal", Float32BufferAttribute(&p.normals, 3))
}

pub fn PolyhedronGeometry(vertices: &[f64], indices: &[usize], radius: f64, detail: usize) -> BufferGeometry {
    let mut list: Vec<Vector3> = vec![];
    let corner = |i: usize| v3(vertices[i * 3], vertices[i * 3 + 1], vertices[i * 3 + 2]);
    for face in indices.chunks_exact(3) {
        let (a, b, c) = (corner(face[0]), corner(face[1]), corner(face[2]));
        let cols = detail + 1;
        let grid: Vec<Vec<Vector3>> = (0..=cols)
            .map(|i| {
                let t = i as f64 / cols as f64;
                let (aj, bj) = (*a.clone().lerp(c, t), *b.clone().lerp(c, t));
                let rows = cols - i;
                (0..=rows)
                    .map(|j| if j == 0 && i == cols { aj } else { *aj.clone().lerp(bj, j as f64 / rows as f64) })
                    .collect()
            })
            .collect();
        for i in 0..cols {
            for j in 0..2 * (cols - i) - 1 {
                let k = j / 2;
                list.push(grid[i][k + 1]);
                if j % 2 == 0 {
                    list.extend([grid[i + 1][k], grid[i][k]]);
                } else {
                    list.extend([grid[i + 1][k + 1], grid[i + 1][k]]);
                }
            }
        }
    }
    for v in &mut list {
        v.normalize().multiply_scalar(radius);
    }
    let azimuth = |v: Vector3| js::atan2(v.z, -v.x);
    let mut uvs: Vec<f64> = vec![];
    for v in &list {
        let inclination = js::atan2(-v.y, ((v.x * v.x) + (v.z * v.z)).sqrt());
        uvs.extend([azimuth(*v) / 2. / PI + 0.5, 1. - (inclination / PI + 0.5)]);
    }
    for (k, face) in list.chunks_exact(3).enumerate() {
        let centroid = *face[0].clone().add(face[1]).add(face[2]).divide_scalar(3.);
        let azi = azimuth(centroid);
        for (n, v) in face.iter().enumerate() {
            let at = k * 6 + n * 2;
            let x = uvs[at];
            if azi < 0. && x == 1. {
                uvs[at] = x - 1.;
            }
            if v.x == 0. && v.z == 0. {
                uvs[at] = azi / 2. / PI + 0.5;
            }
        }
    }
    for face in uvs.chunks_exact_mut(6) {
        let x = [face[0], face[2], face[4]];
        if js::max_of(x) > 0.9 && js::min_of(x) < 0.1 {
            for (n, x) in x.into_iter().enumerate() {
                if x < 0.2 {
                    face[n * 2] += 1.;
                }
            }
        }
    }
    let flat: Vec<f64> = list.iter().flat_map(|v| [v.x, v.y, v.z]).collect();
    let out = BufferGeometry::new()
        .set_attribute("position", Float32BufferAttribute(&flat, 3))
        .set_attribute("normal", Float32BufferAttribute(&flat, 3))
        .set_attribute("uv", Float32BufferAttribute(&uvs, 2));
    if detail == 0 {
        out.compute_vertex_normals();
    } else {
        out.normalize_normals();
    }
    out
}
#[rustfmt::skip]
pub fn IcosahedronGeometry(radius: f64, detail: usize) -> BufferGeometry {
    let t = (1. + 5f64.sqrt()) / 2.;
    PolyhedronGeometry(&[
        -1., t, 0., 1., t, 0., -1., -t, 0., 1., -t, 0.,
        0., -1., t, 0., 1., t, 0., -1., -t, 0., 1., -t,
        t, 0., -1., t, 0., 1., -t, 0., -1., -t, 0., 1.,
    ], &[
        0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11,
        1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8,
        3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9,
        4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1,
    ], radius, detail)
}
#[rustfmt::skip]
pub fn OctahedronGeometry(radius: f64, detail: usize) -> BufferGeometry {
    PolyhedronGeometry(
        &[1., 0., 0., -1., 0., 0., 0., 1., 0., 0., -1., 0., 0., 0., 1., 0., 0., -1.],
        &[0, 2, 4, 0, 4, 3, 0, 3, 5, 0, 5, 2, 1, 2, 5, 1, 5, 3, 1, 3, 4, 1, 4, 2],
        radius, detail)
}

/// `new T.TubeGeometry(path, tubularSegments, radius, radialSegments, closed)`.
pub fn TubeGeometry(path: &dyn Curve<P = Vector3>, ts: usize, radius: f64, rs: usize, closed: bool) -> BufferGeometry {
    let frames = compute_frenet_frames(path, ts, closed);
    let mut p = Parts::default();
    for i in (0..ts).chain([if closed { 0 } else { ts }]) {
        let at = path.get_point_at(i as f64 / ts as f64);
        let (n, b) = (frames.normals[i], frames.binormals[i]);
        for j in 0..=rs {
            let v = j as f64 / rs as f64 * PI * 2.;
            let (s, c) = (js::sin(v), -js::cos(v));
            let normal = *v3(c * n.x + s * b.x, c * n.y + s * b.y, c * n.z + s * b.z).normalize();
            p.normal(normal);
            p.vertices.extend([at.x + radius * normal.x, at.y + radius * normal.y, at.z + radius * normal.z]);
        }
    }
    for i in 0..=ts {
        for j in 0..=rs {
            p.uvs.extend([i as f64 / ts as f64, j as f64 / rs as f64]);
        }
    }
    for j in 1..=ts {
        for i in 1..=rs {
            let a = (rs + 1) * (j - 1) + (i - 1);
            let b = (rs + 1) * j + (i - 1);
            p.quad(a, b, b + 1, a + 1);
        }
    }
    p.build()
}

/// `mergeGeometries` of BufferGeometryUtils, without groups. None when the
/// geometries do not have the same attributes.
pub fn merge_geometries(list: &[BufferGeometry]) -> Option<BufferGeometry> {
    let first = list.first()?;
    let names = first.attributes();
    let morphs = first.morph_attributes.borrow();
    for g in list {
        let same = g.index().is_some() == first.index().is_some()
            && g.attributes().len() == names.len()
            && names.iter().all(|n| g.get_attribute(&n.0).is_some())
            && g.morph_targets_relative.get() == first.morph_targets_relative.get()
            && g.morph_attributes.borrow().len() == morphs.len();
        if !same {
            return None;
        }
    }
    let merge = |parts: &[BufferAttribute]| {
        let head = &parts[0];
        let size = head.item_size;
        let count: usize = parts.iter().map(BufferAttribute::count).sum();
        let mut array = head.array().zeros_like(count * size);
        let mut offset = 0;
        for part in parts {
            if part.array().kind() != head.array().kind() || part.item_size != size || part.normalized != head.normalized {
                return None;
            }
            let flat = part.flat();
            for i in 0..flat.len() {
                array.set(offset + i, flat.get(i));
            }
            offset += flat.len();
        }
        Some(BufferAttribute { normalized: head.normalized, ..BufferAttribute::new(array, size) })
    };
    let out = BufferGeometry::new();
    out.morph_targets_relative.set(first.morph_targets_relative.get());
    if first.index().is_some() {
        let mut index = vec![];
        let mut offset = 0;
        for g in list {
            let i = g.index().unwrap();
            index.extend((0..i.count()).map(|k| i.get_x(k) as usize + offset));
            offset += g.attribute("position").count();
        }
        out.set_index(&index);
    }
    for (name, _) in &names {
        let parts: Vec<_> = list.iter().map(|g| g.attribute(name)).collect();
        out.set_attribute(name, merge(&parts)?);
    }
    for (name, targets) in morphs.iter() {
        let mut merged = vec![];
        for i in 0..targets.len() {
            let parts: Option<Vec<_>> = list
                .iter()
                .map(|g| g.morph_attributes.borrow().iter().find(|m| m.0 == *name).and_then(|m| m.1.get(i).cloned()))
                .collect();
            merged.push(merge(&parts?)?);
        }
        out.morph_attributes.borrow_mut().push((name.clone(), merged));
    }
    Some(out)
}
