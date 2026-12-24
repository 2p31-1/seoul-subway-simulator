//! 한 칸의 그리기 버퍼 전체를 웹의 요약값과 비교한다.
//! 자료는 `scripts/port/review/shapes.mjs`가 만든다.
use super::{course, folder, read};
use seoul_port::course::Course;
use seoul_port::geom::Geometry;
use seoul_port::material::{Material, Surfaces, mat};
use seoul_port::model::{Draw, Model, Shape};
use std::collections::HashMap;
use std::sync::Arc;

struct Hash(u32, u32);
impl Hash {
    fn new() -> Self {
        Self(0x811c9dc5, 0x1234567)
    }
    fn word(&mut self, w: u32) {
        let w = if w == 0x80000000 { 0 } else { w };
        self.0 = (self.0 ^ w).wrapping_mul(16777619);
        self.1 = (self.1 ^ w).wrapping_mul(0x5bd1e995);
        self.1 ^= self.1 >> 15;
    }
    fn floats(&mut self, list: &[f32]) {
        list.iter().for_each(|v| self.word(v.to_bits()));
    }
    fn text(&self) -> String {
        format!("{:08x}{:08x}", self.0, self.1)
    }
}
fn geometry(g: &Geometry) -> String {
    let mut h = Hash::new();
    for v in &g.vertices {
        h.floats(&v.position);
        h.floats(&v.normal);
        h.floats(&v.uv);
        h.floats(&v.color);
    }
    g.indices.iter().for_each(|i| h.word(*i));
    format!("{}/{}/{}", g.vertices.len(), g.indices.len(), h.text())
}
fn line(model: &Model, d: &Draw, name: &str, shapes: &mut HashMap<usize, (Arc<Geometry>, String)>) -> String {
    let Shape::Standard(g) = &d.shape else { panic!("{name}: 차량 정점") };
    let shape = shapes.entry(Arc::as_ptr(g) as usize).or_insert_with(|| (g.clone(), geometry(g))).1.clone();
    let mut h = Hash::new();
    for i in &d.instances {
        i.columns.iter().for_each(|c| h.floats(c));
        h.floats(&i.color);
    }
    let shadow = d.cast_shadow as u8 + 2 * d.receive_shadow as u8;
    let mut out = format!("{name} {shape} {} {} {shadow}", d.instances.len(), h.text());
    match d.range {
        Some(r) => {
            let c = [r.center.x, r.center.y, r.center.z].map(|v| (v as f32).to_bits());
            out += &format!(" {} {} {} {}", r.far, c[0], c[1], c[2]);
            // 거리 범위가 있는 것은 중심을 옮긴 좌표이거나 세계 좌표다.
            let at = model.world(d.node).elements;
            let at = [at[12], at[13], at[14]];
            assert!(at == [0.; 3] || at == [r.center.x, r.center.y, r.center.z], "{name}: 자리 {at:?}");
        }
        None => out += " 0",
    }
    out
}
/// 줄의 첫 칸인 재질 이름. 이름에는 빈칸이 있을 수 있다.
fn name_of(row: &str) -> &str {
    let shape = row.split(' ').find(|t| t.matches('/').count() == 2).unwrap();
    row[..row.find(shape).unwrap()].trim_end()
}
pub fn kit() -> Arc<Surfaces> {
    let kit = Surfaces::open();
    kit.set("Seoul foliage", Material::standard());
    kit
}
/// `build`는 칸의 시작 거리를 받아 `Model`을 만든다.
pub fn compare_shapes(name: &str, build: impl Fn(&Arc<Course>, &Arc<Surfaces>, f64) -> Model) {
    compare_cells(name, |c, kit, a, _| build(c, kit, a));
}
/// 칸의 길이도 자료에 적힌 묶음. 길이가 없는 묶음은 60 m다.
pub fn compare_cells(name: &str, build: impl Fn(&Arc<Course>, &Arc<Surfaces>, f64, f64) -> Model) {
    let dir = folder();
    let (courses, web) = (read(&dir, "courses"), read(&dir, &format!("shapes-{name}")));
    let filter = std::env::var("PORT_REVIEW_LINE").ok();
    let (kit, mut shapes) = (kit(), HashMap::new());
    let (mut chunks, mut draws, mut bad, mut by_key) = (0, 0, vec![], std::collections::BTreeMap::<String, usize>::new());
    for v in courses.as_array().unwrap() {
        let id = v["id"].as_str().unwrap();
        if filter.as_ref().is_some_and(|f| !id.starts_with(f.as_str())) {
            continue;
        }
        let c = course(v);
        for row in web[id].as_array().unwrap() {
            let Some(a) = row[0].as_f64() else {
                bad.push(format!("{id}: 웹 자료 없음"));
                continue;
            };
            let want: Vec<&str> = row.as_array().unwrap()[1..].iter().filter_map(|s| s.as_str()).collect();
            let length = row[1].as_f64().unwrap_or(60.);
            chunks += 1;
            draws += want.len();
            let names: HashMap<_, _> = want.iter().map(|s| name_of(s)).map(|n| (mat(n), n)).collect();
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(&c, &kit, a, length)));
            let Ok(model) = made else {
                bad.push(format!("{id} {a}: 이식이 멈춤"));
                continue;
            };
            let mut got: Vec<String> = (model.draws.iter())
                .filter(|d| !(d.instances.is_empty() && matches!(&d.shape, Shape::Standard(g) if g.vertices.is_empty())))
                .map(|d| line(&model, d, names.get(&d.material).copied().unwrap_or("?"), &mut shapes))
                .collect();
            got.sort();
            let missing: Vec<_> = want.iter().filter(|w| !got.iter().any(|g| g == *w)).collect();
            let extra: Vec<_> = got.iter().filter(|g| !want.contains(&g.as_str())).collect();
            if !missing.is_empty() || !extra.is_empty() {
                for m in &missing {
                    *by_key.entry(name_of(m).into()).or_default() += 1;
                }
                let show = |l: Option<&str>| l.unwrap_or("-").to_string();
                bad.push(format!("{id} {a}: 웹에만 {} 이식에만 {} | {} | {}", missing.len(), extra.len(), show(missing.first().map(|s| **s)), show(extra.first().map(|s| s.as_str()))));
            }
        }
    }
    if filter.is_none() {
        super::set_aside(&format!("shapes-{name}"), &mut bad);
    }
    println!("{name}: {chunks}칸 묶음 {draws}개, 다른 칸 {}개 {by_key:?}", bad.len());
    assert!(chunks > 0 && bad.is_empty(), "{name}\n{}", bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
