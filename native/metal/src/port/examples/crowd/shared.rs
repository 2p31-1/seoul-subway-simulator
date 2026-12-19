//! What crowd-swap and crowd-world share.
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::oracle::Value;
use seoul_port::scene::platform_access::PlatformExit;

pub fn exit(v: &Value) -> PlatformExit {
    let [d, x, y, end_d, end_x, end_y, width, steps] = v.nums().try_into().unwrap();
    PlatformExit { d, x, y, end_d, end_x, end_y, width, steps }
}
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}
/// What differs between a draw of the web and a ported one.
pub fn difference(web: &Value, model: &Model, d: &Draw) -> Vec<&'static str> {
    let list = |name: &str| match &web[name] {
        Value::F32(v) => bits(v),
        _ => panic!("{name}"),
    };
    let Shape::Standard(g) = &d.shape else { panic!("people are no coaches") };
    let positions: Vec<f32> = g.vertices.iter().flat_map(|v| v.position).collect();
    let world: Vec<u64> = web["world"].nums().iter().map(|v| v.to_bits()).collect();
    [
        ("shape", list("position") == bits(&positions)),
        ("instances", list("instances") == bits(bytemuck::cast_slice(&d.instances))),
        ("weights", list("weights") == bits(&d.morph_weights)),
        ("world", world == model.world(d.node).elements.map(f64::to_bits)),
        ("shadows", web["cast"].bool() == d.cast_shadow && web["receive"].bool() == d.receive_shadow),
        ("order", web["order"].num() == d.order && web["layers"].num() == d.layers as f64),
    ]
    .into_iter()
    .filter_map(|(name, same)| (!same).then_some(name))
    .collect()
}

