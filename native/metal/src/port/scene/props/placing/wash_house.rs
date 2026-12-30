//! 양촌 승강장 너머에서 김포한강기지로 드는 선로를 덮은 회색 건물. 구래에서 온 열차가 달리는 오른쪽 선로만 지나간다
//! (사진 45542~45545, 46772, 46774). 안의 양쪽에 검은 솔이 서 있어 세차하는 곳으로 보인다(추정). 솔은 만들지 않는다.
//!
//! 자리와 길이는 지도(OSM)의 건물 윤곽이다: 정차점에서 기지 쪽으로 28.5~49.6 m, 윤곽의 오른쪽에는 붙어 선 다른 건물까지
//! 들어 있어 너비는 사진에서 잰다. 높이와 문, 창은 궤간으로 잰 어림이다(추정).
//!
//! 사진에서는 양쪽 벽이 모두 선로에서 3.4 m쯤이다. 여기서는 두 선로가 승강장 옆에서 4.3 m로 지도(6.7 m)보다 좁아, 옆 선로의
//! 열차가 지나가도록 그쪽 벽만 2.5 m로 당긴다.
use super::super::form::{Form, GLOSSY, MATTE, METAL, Made};
use super::super::street_kr::mesh_of;
use super::*;
use crate::geom::Matrix4;
use crate::scene::way::gap_at;
use crate::seoul::map::terminal_yards;
use std::sync::Arc;

/// 정차점에서 앞면까지와 앞면에서 뒷면까지.
const FRONT: f64 = 28.5;
const LONG: f64 = 21.;
/// 선로에서 바깥쪽 벽과 두 선로 사이 쪽 벽의 바깥 면까지, 문의 옆까지, 레일에서 문의 위까지.
const OUTER: f64 = 3.4;
const INNER: f64 = 2.5;
const DOOR: f64 = 1.75;
const DOOR_TOP: f64 = 4.15;
/// 지붕은 두 선로 사이 쪽이 낮다.
const LOW: f64 = 6.05;
const HIGH: f64 = 6.6;
/// 벽의 아랫부분은 조금 어둡다. 판의 이음은 0.88 m마다 있다.
const BAND: f64 = 2.46;
const SEAM: f64 = 0.88;
/// 벽이 땅 밑까지 내려가는 깊이.
const DEEP: f64 = -1.5;
const THICK: f64 = 0.2;
const PALE: u32 = 0xbdbdbf;
const GREY: u32 = 0xa09f9f;
const TRIM: u32 = 0xa3a5a6;
const DARK: u32 = 0x474546;

/// 앞면의 가운데가 원점이고 +Z가 기지 쪽, +X가 두 선로 사이 쪽이다.
fn house(f: &mut Form, _: bool) {
    let middle = LONG / 2.;
    // 벽 한 쪽. `size`는 X와 Z의 두께다.
    let wall = |f: &mut Form, [x, z]: [f64; 2], [w, l]: [f64; 2], top: f64| {
        f.block(MATTE, GREY, [x, (DEEP + BAND) / 2., z], [w, BAND - DEEP, l], 0.);
        f.block(MATTE, PALE, [x, (BAND + top) / 2., z], [w, top - BAND, l], 0.);
    };
    let seams = [BAND - 2. * SEAM, BAND - SEAM, BAND + SEAM, BAND + 2. * SEAM, BAND + 3. * SEAM];
    let sides = [(-1., OUTER), (1., INNER)];
    let (wide, centre) = (OUTER + INNER, (INNER - OUTER) / 2.);
    for (z, out) in [(0., -1.), (LONG, 1.)] {
        let at = z - out * THICK / 2.;
        f.slab(MATTE, PALE, &[[-OUTER, DOOR_TOP], [INNER, DOOR_TOP], [INNER, LOW], [-OUTER, HIGH]], at + THICK / 2., THICK);
        // 안쪽은 어둡다.
        let inside = z - out * (THICK + 0.015);
        f.block(MATTE, DARK, [centre, (DOOR_TOP + LOW) / 2., inside], [wide - 2. * THICK, LOW - DOOR_TOP, 0.03], 0.);
        for (s, half) in sides {
            let (x, w) = (s * (DOOR + half) / 2., half - DOOR);
            wall(f, [x, at], [w, THICK], DOOR_TOP);
            f.block(MATTE, DARK, [x - s * THICK / 2., (DEEP + DOOR_TOP) / 2., inside], [w - THICK, DOOR_TOP - DEEP, 0.03], 0.);
            for y in seams.into_iter().filter(|y| *y < DOOR_TOP) {
                f.block(MATTE, TRIM, [x, y, z], [w, 0.018, 0.012], 0.);
            }
        }
        for y in seams.into_iter().filter(|y| *y > DOOR_TOP) {
            f.block(MATTE, TRIM, [centre, y, z], [wide, 0.018, 0.012], 0.);
        }
    }
    let long = LONG - 2. * THICK;
    for ((s, half), top) in sides.into_iter().zip([HIGH, LOW]) {
        wall(f, [s * (half - THICK / 2.), middle], [THICK, long], top);
        f.block(MATTE, DARK, [s * (half - THICK - 0.015), (DEEP + LOW) / 2., middle], [0.03, LOW - DEEP, long], 0.);
        for y in seams {
            f.block(MATTE, TRIM, [s * half, y, middle], [0.012, 0.018, LONG], 0.);
        }
    }
    f.block(MATTE, DARK, [centre, LOW - 0.03, middle], [wide - 2. * THICK, 0.05, long], 0.);
    // 한쪽으로 기운 지붕과 낮은 쪽의 처마 홈통.
    let eave = LOW - 0.3 * (HIGH - LOW) / wide;
    f.slab(MATTE, TRIM, &[[-OUTER - 0.1, HIGH], [INNER + 0.3, eave], [INNER + 0.3, eave + 0.2], [-OUTER - 0.1, HIGH + 0.2]], LONG + 0.12, LONG + 0.24);
    f.block(MATTE, TRIM, [INNER + 0.17, LOW - 0.17, middle], [0.26, 0.3, LONG + 0.24], 0.);
    // 두 선로 사이 쪽 벽의 물홈통 둘과 높은 창 셋(46774).
    for z in [0.25, 10.6] {
        f.rod(METAL, 0x8c9093, [INNER + 0.06, DEEP, z], [INNER + 0.06, LOW - 0.3, z], 0.045, 8);
    }
    for z in [2.4, 6.7, 14.7] {
        f.block(MATTE, 0x6f757a, [INNER, 4., z], [0.06, 1.08, 1.28], 0.);
        f.block(GLOSSY, 0x2b3238, [INNER + 0.005, 4., z], [0.07, 0.94, 1.14], 0.);
    }
}
fn made() -> Arc<Made> {
    mesh_of("grey house over the depot road", Lod::Near, house)
}
/// 건물의 가운데가 선 거리와 앞면에서 본 자세. 기지까지 선로가 이어진 양촌에만 있다. 문은 굽은 선로가 앞면과 뒷면을 지나는
/// 두 자리에 맞춘다.
fn site(b: &Batch) -> Option<(f64, Matrix4)> {
    let c = &*b.course;
    if WEB_LOOK || c.line.code != "Km" {
        return None;
    }
    let [_, out] = terminal_yards::end(c)?;
    let st = c.stations.iter().find(|s| s.stop.name == "양촌")?;
    // 기지로 가는 열차에게는 제 선로이고, 구래로 가는 열차에게는 반대 선로다.
    let road = |d: f64| if out > 0. { 0. } else { gap_at(c, d) };
    let [p, q] = [FRONT, FRONT + LONG].map(|run| st.d + out * run).map(|d| b.coord(d, road(d), 0.));
    let mut pose = Matrix4::new();
    pose.make_rotation_y(js::atan2(q.x - p.x, q.z - p.z));
    pose.set_position(p.x, (p.y + q.y) / 2., p.z);
    Some((st.d + out * (FRONT + LONG / 2.), pose))
}
/// `a`와 `z` 사이에 그 건물의 가운데가 있으면 세운다.
pub(super) fn wash_house(b: &Batch, a: f64, z: f64) {
    if let Some((_, pose)) = site(b).filter(|(d, _)| (a..z).contains(d)) {
        made().set(b, &pose);
    }
}

#[cfg(test)]
mod tests {
    use super::super::guideway::guideway_things;
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::rail_signals::places::rails;
    use crate::seoul::network::{Database, departure};
    use std::sync::LazyLock;

    /// 노선은 다른 노선의 선로를 나중에 다시 물으므로 남겨 둔다.
    static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());

    fn courses() -> [Arc<Course>; 2] {
        let db = &*DATA;
        [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { db.route("Km").stops.len() - 1 };
            let (plan, tracks) = departure(db, "Km", start, dir, None, None);
            Arc::new(Course::new(&plan.line, dir, &tracks))
        })
    }

    /// 두 방향의 장면에서 지도의 상행 선로를 덮고, 어느 선로의 열차에도 닿지 않는다.
    #[test]
    fn the_grey_house_of_yangchon_stands_over_the_road_into_the_depot() {
        if WEB_LOOK {
            return;
        }
        // 지도에서 이 건물을 지나는 상행 선로의 마디.
        const NODE: [f64; 2] = [-32088.5, -8355.7];
        let mut fronts = vec![];
        for c in courses() {
            let st = c.stations.iter().find(|s| s.stop.name == "양촌").unwrap();
            let b = Batch::new(&c, &Surfaces::open(), "guideway");
            guideway_things(&b, st.d - 100., st.d + 100.);
            let (made, draws) = (made(), b.finish().draws);
            let mut own = vec![];
            for d in &draws {
                if let crate::model::Shape::Standard(g) = &d.shape
                    && made.has(g)
                {
                    assert_eq!(d.instances.len(), 1, "{}", c.dir);
                    own.push((d.instances[0].matrix(), g));
                }
            }
            assert!(!own.is_empty(), "{}: 건물이 없음", c.dir);
            let m = own[0].0;
            let [p, q] = [0., LONG].map(|z| *v3(0., 0., z).apply_matrix4(m));
            let (dx, dz) = ((q.x - p.x) / LONG, (q.z - p.z) / LONG);
            let (u, v) = (NODE[0] - p.x, NODE[1] - p.z);
            let (x, z) = (u * dz - v * dx, u * dx + v * dz);
            println!("{}: 지도의 마디가 앞면에서 {z:.2} m, 이 선로에서 {x:+.2} m", c.dir);
            assert!((0. ..LONG).contains(&z) && x > -OUTER && x < INNER, "{} {x:.2} {z:.2}", c.dir);

            // 문보다 낮은 데에서는 어느 모서리도 두 선로의 차체에서 0.3 m 안에 들지 않는다.
            let train = &c.line.train;
            assert!(train.height + 0.3 < DOOR_TOP, "{}", train.height);
            assert!(FRONT > st.half + 2., "{}", st.half);
            let eye = Batch::new(&c, &Surfaces::open(), "roads");
            let (d, _) = site(&eye).unwrap();
            let mut roads = vec![];
            for d in js::through(d - LONG, d + LONG, 0.25) {
                roads.extend(rails(&c, d).into_iter().map(|x| eye.coord(d, x, 0.)));
            }
            let mut near = f64::INFINITY;
            for t in own.iter().flat_map(|(_, g)| g.vertices.chunks_exact(3)) {
                let t = [0, 1, 2].map(|i| *t[i].p().apply_matrix4(m));
                for (i, k) in (0..3).flat_map(|i| (0..8).map(move |k| (i, f64::from(k) / 8.))) {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    let [x, y, z] = [a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, a.z + (b.z - a.z) * k];
                    if y < p.y + DOOR_TOP - 0.01 {
                        near = roads.iter().map(|r| js::hypot(&[r.x - x, r.z - z])).fold(near, js::min);
                    }
                }
            }
            println!("{}: 선로에서 가장 가까운 모서리 {near:.2} m", c.dir);
            assert!(near > train.width / 2. + 0.3, "{}: {near:.2}", c.dir);

            // 낮은 처마는 옆 선로 쪽이다.
            let beside = if c.dir < 0. { gap_at(&c, d) } else { 0. };
            let beside = eye.coord(d, beside, 0.);
            let [low, high] = [INNER, -OUTER].map(|x| {
                let p = *v3(x, 0., LONG / 2.).apply_matrix4(m);
                js::hypot(&[p.x - beside.x, p.z - beside.z])
            });
            assert!(low + 3. < high, "{}: {low:.2} {high:.2}", c.dir);
            fronts.push(p);
        }
        assert!(js::hypot(&[fronts[0].x - fronts[1].x, fronts[0].z - fronts[1].z]) < 1., "{fronts:?}");
    }

    /// 면이 모두 밖을 향하고, 벽은 땅 밑까지 내려가며 처마는 옆 선로의 열차보다 훨씬 높다.
    #[test]
    fn the_grey_house_faces_outwards() {
        let made = made();
        assert!(super::super::super::form::volume(&made) > 0.);
        let [low, high] = made.bounds();
        assert!(js::abs(low[1] - DEEP) < 1e-5 && js::abs(high[1] - HIGH - 0.2) < 1e-5, "{low:?} {high:?}");
        assert!(js::abs(low[0] + OUTER + 0.1) < 1e-5 && js::abs(high[0] - INNER - 0.3) < 1e-5, "{low:?} {high:?}");
        assert!(made.triangles() < 1000, "{}", made.triangles());
    }
}
