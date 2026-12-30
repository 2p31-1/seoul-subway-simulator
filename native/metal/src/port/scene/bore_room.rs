//! 지하차도의 굴 안을 비운다. 선로를 받친 옹벽과 비탈, 방음벽의 받침, 측선의 옹벽은 저마다의 셈으로 땅까지 내려가는데,
//! 그 밑에 굴이 있는지는 몇몇만 물었다. 묻지 않은 벽이 차도를 가로막았으므로, 벽마다 묻지 않고 다 지은 모형에서 굴 안에
//! 드는 면을 잘라 낸다. 자른 모서리는 굴의 벽과 지붕의 두께 속에 숨는다.
use super::underpass::Bore;
use crate::geom::{Geometry, Matrix4, Vector3, Vertex, v3};
use crate::js;
use crate::lines::mix;
use crate::material::Mat;
use crate::model::{Draw, Model, Shape, Topology};
use std::sync::Arc;

/// 면에서 이만큼 벗어난 것은 면 위에 있다고 본다.
const TOUCH: f64 = 1e-4;

/// 여섯 면으로 둘러싸인 볼록한 자리.
#[derive(Clone, Debug)]
pub struct Room {
    /// 바깥쪽을 보는 방향과, 그 방향으로 잰 면의 자리.
    planes: [([f64; 3], f64); 6],
    low: [f64; 3],
    high: [f64; 3],
}
impl Room {
    /// `floor`와 `ceiling`은 `[quad[0], quad[1]]`쪽 끝과 `[quad[2], quad[3]]`쪽 끝의 높이다.
    pub fn new(quad: [[f64; 2]; 4], floor: [f64; 2], ceiling: [f64; 2]) -> Self {
        let between = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let (start, end) = (between(quad[0], quad[1]), between(quad[2], quad[3]));
        let centre = between(start, end);
        let side = |i: usize| {
            let ([a, b], [c, d]) = (quad[i], quad[(i + 1) % 4]);
            let l = js::or(js::hypot(&[c - a, d - b]), 1.);
            let n = [(d - b) / l, (a - c) / l];
            let sign = if (centre[0] - a) * n[0] + (centre[1] - b) * n[1] > 0. { -1. } else { 1. };
            ([n[0] * sign, 0., n[1] * sign], (a * n[0] + b * n[1]) * sign)
        };
        let way = [end[0] - start[0], end[1] - start[1]];
        let long = js::or(way[0] * way[0] + way[1] * way[1], 1.);
        let slope = |[a, b]: [f64; 2]| [way[0] * (b - a) / long, way[1] * (b - a) / long];
        let level = |ends: [f64; 2], sign: f64| {
            let [p, q] = slope(ends);
            ([-p * sign, sign, -q * sign], (ends[0] - p * start[0] - q * start[1]) * sign)
        };
        let height = |ends: [f64; 2], [x, z]: [f64; 2]| {
            let [p, q] = slope(ends);
            ends[0] + p * (x - start[0]) + q * (z - start[1])
        };
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for at in quad {
            for y in [height(floor, at), height(ceiling, at)] {
                for (k, v) in [at[0], y, at[1]].into_iter().enumerate() {
                    (low[k], high[k]) = (js::min(low[k], v), js::max(high[k], v));
                }
            }
        }
        Self { planes: [level(ceiling, 1.), level(floor, -1.), side(0), side(1), side(2), side(3)], low, high }
    }
    pub fn holds(&self, p: [f64; 3]) -> bool {
        self.planes.iter().all(|plane| beyond(plane, p) < 0.)
    }
    /// 지도의 네모에 걸치는가.
    pub fn over(&self, [a, b]: [f64; 2], [c, d]: [f64; 2]) -> bool {
        self.low[0] < c && self.high[0] > a && self.low[2] < d && self.high[2] > b
    }
    fn meets(&self, low: [f64; 3], high: [f64; 3]) -> bool {
        (0..3).all(|k| self.low[k] < high[k] && self.high[k] > low[k])
    }
    /// 볼록한 면에서 이 자리의 밖에 남는 조각들. 자리에 들지 않으면 없다.
    fn carve(&self, face: &[Point]) -> Option<Vec<Vec<Point>>> {
        let (mut rest, mut out) = (face.to_vec(), vec![]);
        for plane in &self.planes {
            let far: Vec<f64> = rest.iter().map(|p| beyond(plane, p.at)).collect();
            if far.iter().all(|d| *d >= -TOUCH) {
                return None;
            }
            if far.iter().all(|d| *d <= TOUCH) {
                continue;
            }
            let (mut inside, mut outside) = (vec![], vec![]);
            for i in 0..rest.len() {
                let j = (i + 1) % rest.len();
                if far[i] >= 0. {
                    outside.push(rest[i]);
                }
                if far[i] <= 0. {
                    inside.push(rest[i]);
                }
                if far[i] * far[j] < 0. {
                    let cut = rest[i].toward(&rest[j], far[i] / (far[i] - far[j]));
                    outside.push(cut);
                    inside.push(cut);
                }
            }
            out.push(outside);
            rest = inside;
        }
        out.retain(|part| part.len() > 2);
        Some(out)
    }
}
fn beyond((n, w): &([f64; 3], f64), p: [f64; 3]) -> f64 {
    n[0] * p[0] + n[1] * p[1] + n[2] * p[2] - w
}

/// 모형의 꼭짓점과 그것이 놓인 자리. 무늬와 빛깔은 제 모형의 것을 그대로 나눈다.
#[derive(Clone, Copy)]
struct Point {
    own: Vertex,
    at: [f64; 3],
}
impl Point {
    fn toward(&self, o: &Self, t: f64) -> Self {
        fn part<const N: usize>(a: [f32; N], b: [f32; N], t: f64) -> [f32; N] {
            std::array::from_fn(|k| mix(f64::from(a[k]), f64::from(b[k]), t) as f32)
        }
        let (a, b) = (&self.own, &o.own);
        let mut own = Vertex {
            position: part(a.position, b.position, t),
            normal: part(a.normal, b.normal, t),
            uv: part(a.uv, b.uv, t),
            color: part(a.color, b.color, t),
        };
        let mut n = own.n();
        if n.length() > 1e-6 {
            own.set_n(*n.normalize());
        }
        Self { own, at: std::array::from_fn(|k| mix(self.at[k], o.at[k], t)) }
    }
}

/// `place`에 놓인 모양에서 굴 안에 드는 면을 잘라 낸 것. 드는 면이 없으면 없다.
fn cut(shape: &Geometry, [min, max]: [Vector3; 2], place: Matrix4, rooms: &[&Room]) -> Option<Geometry> {
    let put = |mut p: Vector3| {
        p.apply_matrix4(place);
        [p.x, p.y, p.z]
    };
    let bounds = |points: &[[f64; 3]]| {
        points.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(low, high), p| {
            (std::array::from_fn(|k| js::min(low[k], p[k])), std::array::from_fn(|k| js::max(high[k], p[k])))
        })
    };
    let corners: [[f64; 3]; 8] = std::array::from_fn(|i| {
        let pick = |bit: usize, a: f64, b: f64| if i & bit == 0 { a } else { b };
        put(v3(pick(1, min.x, max.x), pick(2, min.y, max.y), pick(4, min.z, max.z)))
    });
    let (low, high) = bounds(&corners);
    let rooms: Vec<&Room> = rooms.iter().copied().filter(|room| room.meets(low, high)).collect();
    if rooms.is_empty() {
        return None;
    }
    let points: Vec<Point> = shape.vertices.iter().map(|v| Point { own: *v, at: put(v.p()) }).collect();
    let list: Vec<u32> = if shape.indices.is_empty() { (0..points.len() as u32).collect() } else { shape.indices.clone() };
    let (mut vertices, mut indices, mut changed) = (shape.vertices.clone(), Vec::<u32>::with_capacity(list.len()), false);
    for t in list.as_chunks::<3>().0 {
        let face = t.map(|i| points[i as usize]);
        let (low, high) = bounds(&face.map(|p| p.at));
        let mut parts = vec![face.to_vec()];
        let mut whole = true;
        for room in rooms.iter().filter(|room| room.meets(low, high)) {
            let mut left = vec![];
            for part in parts {
                match room.carve(&part) {
                    Some(pieces) => {
                        whole = false;
                        left.extend(pieces);
                    }
                    None => left.push(part),
                }
            }
            parts = left;
        }
        if whole {
            indices.extend(t);
            continue;
        }
        changed = true;
        for part in parts {
            let first = vertices.len() as u32;
            vertices.extend(part.iter().map(|p| p.own));
            indices.extend((2..part.len() as u32).flat_map(|k| [first, first + k - 1, first + k]));
        }
    }
    changed.then(|| Geometry { vertices, indices, has: shape.has, ..Geometry::default() }.bound())
}

/// 모형에서 굴 안에 드는 면을 잘라 낸다.
pub fn clear(model: &mut Model, rooms: &[&Room]) {
    if rooms.is_empty() {
        return;
    }
    let worlds: Vec<Matrix4> = (0..model.nodes.len()).map(|node| model.world(node)).collect();
    let draws = std::mem::take(&mut model.draws);
    model.draws = draws.into_iter().flat_map(|draw| cleared(draw, &worlds, rooms)).collect();
}
/// `clear`의 굴을 지하차도의 토막에서 얻는다.
pub fn clear_bores(model: &mut Model, bores: &[Bore]) {
    let rooms: Vec<&Room> = bores.iter().flat_map(|bore| bore.rooms.iter()).collect();
    clear(model, &rooms);
}
fn cleared(mut draw: Draw, worlds: &[Matrix4], rooms: &[&Room]) -> Vec<Draw> {
    // 선로는 어떤 굴에서도 자르지 않는다. 자갈은 둑이 굴을 막은 데가 있어 자른다.
    if [Mat::CHROME, Mat::RAIL_WEB, Mat::SLEEPER].contains(&draw.material) {
        return vec![draw];
    }
    let Shape::Standard(shape) = &draw.shape else { return vec![draw] };
    let shape = shape.clone();
    // 꼭짓점마다 다른 값이 딸린 것, 움직이는 것, 묶음을 나누어 그리는 것은 자르지 않는다. 벽과 비탈에는 없다.
    let plain = draw.topology == Topology::Triangles
        && draw.group.is_none()
        && draw.night.is_none()
        && draw.instance_extra.is_empty()
        && draw.morph_weights.is_empty()
        && draw.poses.is_empty()
        && shape.later.is_none()
        && shape.extra.is_empty()
        && shape.morphs.is_empty()
        && !shape.vertices.is_empty();
    if !plain {
        return vec![draw];
    }
    let (world, reach) = (worlds[draw.node], shape.bounding_box());
    let reach = [reach.min, reach.max];
    if draw.instances.is_empty() {
        match cut(&shape, reach, world, rooms) {
            Some(left) if left.indices.is_empty() => return vec![],
            Some(left) => draw.shape = left.into(),
            None => {}
        }
        return vec![draw];
    }
    // 굴에 걸친 것만 제 모양을 따로 갖는다. 놓인 자리는 그대로라 무늬가 이웃과 이어진다.
    let instances = std::mem::take(&mut draw.instances);
    let (count, mut kept, mut out) = (instances.len(), Vec::with_capacity(instances.len()), vec![]);
    for instance in instances {
        let place = *Matrix4::new().multiply_matrices(world, instance.matrix());
        match cut(&shape, reach, place, rooms) {
            Some(left) if left.indices.is_empty() => {}
            Some(left) => {
                let mut part = Draw { shape: Shape::Standard(Arc::new(left)), instances: vec![instance], ..draw.clone() };
                part.bound();
                out.push(part);
            }
            None => kept.push(instance),
        }
    }
    let changed = kept.len() < count;
    // 하나도 없는 채로 두면 제자리의 물건 하나로 그려진다.
    if !kept.is_empty() {
        draw.instances = kept;
        if changed {
            draw.bound();
        }
        out.insert(0, draw);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{BoxGeometry, Quaternion};
    use crate::model::Instance;

    /// 폭 10 m, 길이 20 m, 높이 5 m인 굴. 바닥은 10 m에 있고 끝으로 1 m 오른다.
    fn room() -> Room {
        Room::new([[95., 0.], [105., 0.], [105., 20.], [95., 20.]], [10., 11.], [15., 16.])
    }
    fn at([x, y, z]: [f64; 3], [w, h, l]: [f64; 3]) -> Matrix4 {
        *Matrix4::new().compose(v3(x, y, z), Quaternion::default(), v3(w, h, l))
    }
    fn faces(model: &Model) -> Vec<[[f64; 3]; 3]> {
        let mut out = vec![];
        for draw in &model.draws {
            let Shape::Standard(g) = &draw.shape else { continue };
            let places = if draw.instances.is_empty() { vec![model.world(draw.node)] } else { draw.instances.iter().map(Instance::matrix).collect() };
            for m in places {
                let corner = |i: u32| {
                    let mut p = g.vertices[i as usize].p();
                    p.apply_matrix4(m);
                    [p.x, p.y, p.z]
                };
                out.extend(g.indices.as_chunks::<3>().0.iter().map(|t| t.map(corner)));
            }
        }
        out
    }
    fn area([a, b, c]: &[[f64; 3]; 3]) -> f64 {
        let (u, v): ([f64; 3], [f64; 3]) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
        js::hypot(&[u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]) / 2.
    }
    #[test]
    fn a_room_holds_what_is_between_its_six_faces() {
        let room = room();
        assert!(room.holds([100., 12., 10.]) && room.holds([95.1, 10.1, 0.1]) && room.holds([104.9, 15.9, 19.9]));
        for out in [[94.9, 12., 10.], [105.1, 12., 10.], [100., 12., -0.1], [100., 12., 20.1], [100., 10.4, 10.], [100., 15.6, 10.]] {
            assert!(!room.holds(out), "{out:?}");
        }
    }
    /// 굴을 가로지르는 벽에서 굴의 단면만큼만 없어진다. 벽을 놓는 두 가지 방법이 같다.
    #[test]
    fn a_wall_across_the_road_loses_the_opening() {
        let place = at([100., 14., 10.], [30., 20., 0.5]);
        let shape = Arc::new(BoxGeometry(&[]).bound());
        let instance = Instance::new(&place, [1.; 3]);
        let far = Instance::new(&at([200., 14., 10.], [1.; 3]), [1.; 3]);
        let mut placed = Model::default();
        placed.push(Draw::instanced(&shape, Mat::CEMENT, vec![instance, far]));
        let mut single = Model::default();
        let node = single.node(0, place);
        single.push(Draw { node, ..Draw::new(shape, Mat::CEMENT) });
        for (mut model, extra) in [(placed, 6.), (single, 0.)] {
            let before: f64 = faces(&model).iter().map(area).sum();
            clear(&mut model, &[&room()]);
            let left = faces(&model);
            let after: f64 = left.iter().map(area).sum();
            // 두 면에서 폭 10 m, 높이 5 m씩.
            assert!((before - after - 100.).abs() < 0.01, "{before} {after} {extra}");
            for t in &left {
                let middle: [f64; 3] = std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.);
                assert!(!room().holds(middle), "{t:?}");
            }
            // 멀리 있는 것은 옮기지 않는다.
            assert_eq!(left.iter().filter(|t| t[0][0] > 150.).map(area).sum::<f64>().round(), extra);
        }
    }
    #[test]
    fn nothing_is_left_of_what_stands_wholly_inside() {
        let shape = Arc::new(BoxGeometry(&[]).bound());
        let inside = Instance::new(&at([100., 13., 10.], [1.; 3]), [1.; 3]);
        let mut model = Model::default();
        model.push(Draw::instanced(&shape, Mat::CEMENT, vec![inside]));
        clear(&mut model, &[&room()]);
        assert!(model.draws.is_empty());
    }
    /// 낮게 지나는 선로의 레일과 침목은 굴 안에 들어도 그대로 둔다.
    #[test]
    fn rails_and_ties_are_never_cut() {
        let shape = Arc::new(BoxGeometry(&[]).bound());
        for material in [Mat::CHROME, Mat::RAIL_WEB, Mat::SLEEPER] {
            let mut model = Model::default();
            model.push(Draw::instanced(&shape, material, vec![Instance::new(&at([100., 13., 10.], [1.; 3]), [1.; 3])]));
            clear(&mut model, &[&room()]);
            assert_eq!(model.draws.len(), 1);
        }
    }
}
