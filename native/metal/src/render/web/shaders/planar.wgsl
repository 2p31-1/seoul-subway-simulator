// 고른 바닥 하나는 화면에서 찾지 않고, 뒤집어 그린 그림에서 읽는다. `gloss.wgsl`의 뒤에 붙는다.
// 바닥의 법선과 거기서 눈까지의 높이. 세계의 축이고 원점은 눈이다.
@group(0) @binding(5) var<uniform> deck: vec4f;
@group(0) @binding(6) var below: texture_2d<f32>;

@fragment fn planar(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy) * 2;
    let gloss = 1. - textureLoad(image, at, 0).a;
    if gloss < .02 { return vec4f(0.); }
    let z = away(at);
    if z > 90. { return vec4f(0.); }
    let p = place(vec2f(at) + .5, z);
    let rise = dot(deck.xyz, vec3f(dot(p, c.east.xyz), dot(p, c.up.xyz), dot(p, c.south.xyz))) + deck.w;
    // 화면의 맨 끝 줄에는 이웃이 없어 법선이 무너진다. 한 화소 안쪽에서 구한다.
    let inner = clamp(at, vec2i(1), vec2i(c.size) - 2);
    let up = dot(facing(inner, place(vec2f(inner) + .5, away(inner))), c.up.xyz);
    // 다른 높이의 바닥, 벽, 유리는 전처럼 화면에서 찾는다.
    let off = abs(rise) / (.04 + .002 * z);
    if off > 1. || up < .9 { return trace(pixel); }
    // 그림은 좌우가 뒤집혀 있고 밀지 않은 시점의 것이다. 민 만큼을 빼면 바닥의 점은 두 그림에서 같은 자리다.
    let uv = (pixel.xy * 2. - c.nudge) / c.size;
    let to = vec2f(1. - uv.x, uv.y);
    let d = .5 / vec2f(textureDimensions(below));
    let light = min(.25 * (textureSampleLevel(below, smp, to + d, 0.).rgb + textureSampleLevel(below, smp, to - d, 0.).rgb
        + textureSampleLevel(below, smp, to + vec2f(d.x, -d.y), 0.).rgb + textureSampleLevel(below, smp, to + vec2f(-d.x, d.y), 0.).rgb), vec3f(5.));
    // `trace`가 바닥에서 등을 밝히는 만큼이다.
    let lamp = 1. + 3.2 * smoothstep(1.8, 3.4, max(light.r, max(light.g, light.b)));
    let made = vec4f(light * lamp, 1.);
    // 기울기가 바뀌는 승강장은 멀리서 고른 면을 벗어난다. 한 줄로 끊기지 않게 천천히 넘긴다.
    if off < .7 { return made; }
    return mix(made, trace(pixel), smoothstep(.7, 1., off));
}
