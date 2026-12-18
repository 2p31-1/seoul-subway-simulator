// The finished scene is encoded for the display and starts at the bottom.
@group(0) @binding(0) var picture: texture_2d<f32>;

@vertex fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0., 1.);
}
fn linear(v: vec3f) -> vec3f {
    return select(pow((v + .055) / 1.055, vec3f(2.4)), v / 12.92, v <= vec3f(.04045));
}
@fragment fn show(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let size = vec2i(textureDimensions(picture));
    let p = vec2i(at.xy);
    return vec4f(linear(textureLoad(picture, vec2i(p.x, size.y - 1 - p.y), 0).rgb), 1.);
}
