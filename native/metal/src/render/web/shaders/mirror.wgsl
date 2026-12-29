// 화면에서 비칠 것을 찾지 못한 화소에서만 광선을 쏜다. `gloss.wgsl`과 `planar.wgsl`의 뒤에 붙는다(lib.rs의 `mirror`).
// `seek`는 `gloss.wgsl`의 `trace`다.
struct Car {
    // 차의 옆 방향과 너비의 반.
    side: vec4f,
    // 차의 길이 방향과 길이의 반.
    along: vec4f,
    // 눈에서 본 차의 원점과 높이.
    base: vec4f,
};
struct Around {
    // 차와 등의 수, 환경맵의 세기.
    count: vec4f,
    // 환경맵을 돌린 각의 cos과 sin.
    turn: vec4f,
    // 위와 아래에서 오는 빛.
    up: vec4f,
    down: vec4f,
    // 등마다 자리와 닿는 거리, 빛과 줄어드는 지수.
    lamps: array<vec4f, 16>,
    cars: array<Car, 8>,
};
// 원점은 눈이고 축은 세계의 것이다.
@group(0) @binding(7) var things: acceleration_structure;
@group(0) @binding(8) var<uniform> close: Around;
// 물체마다 재질의 색과 평균색의 자리. 자리가 음수면 색을 모른다.
@group(0) @binding(9) var<storage, read> paints: array<vec4f>;
// 색의 평균과 밝기 제곱의 평균.
@group(0) @binding(10) var tints: texture_2d<f32>;
@group(0) @binding(11) var sky: texture_cube<f32>;

// 도장한 옆면의 광택. 안전문 위의 법랑 판과 비슷하게 본 어림이다.
const COAT: f32 = .42;
// 광선의 길이. 가속 구조에 담는 거리와 같다.
const REACH: f32 = 30.;

fn turned(v: vec3f) -> vec3f {
    return vec3f(dot(v, c.east.xyz), dot(v, c.up.xyz), dot(v, c.south.xyz));
}
// 열차의 옆면이면 그 광택. 차체는 재질에 광택이 없어 자리와 방향으로 가려낸다.
fn coated(at: vec2i) -> f32 {
    let z = away(at);
    if z > 28. { return 0.; }
    let p = place(vec2f(at) + .5, z);
    let w = turned(p);
    for (var i = 0u; i < u32(close.count.x); i++) {
        let car = close.cars[i];
        let d = w - car.base.xyz;
        let x = dot(d, car.side.xyz);
        let y = dot(d, cross(car.along.xyz, car.side.xyz));
        if abs(abs(x) - car.side.w + .11) > .19 || abs(dot(d, car.along.xyz)) > car.along.w || y < .5 || y > car.base.w - .3 { continue; }
        // 차 안의 벽은 안쪽을 본다.
        let out = dot(turned(facing(at, p)), car.side.xyz) * sign(x);
        return COAT * step(.85, out) * (1. - smoothstep(18., 28., z));
    }
    return 0.;
}
fn sheen(at: vec2i) -> f32 {
    let own = 1. - textureLoad(image, at, 0).a;
    // 음수는 등이 남긴 표시다.
    if own >= .02 || own < -.01 { return own; }
    return coated(at);
}

// 화면에 없는 것의 색. `at`은 닿은 자리, `way`는 광선의 방향이다. 닿은 면은 광선 쪽을 본다고 친다.
fn guess(which: u32, at: vec3f, way: vec3f, t: f32) -> vec4f {
    let paint = paints[which];
    if paint.w < 0. { return vec4f(0.); }
    let slot = u32(paint.w);
    let tint = textureLoad(tints, vec2u(slot % 64u, slot / 64u), 0);
    let level = dot(tint.rgb, vec3f(.2126, .7152, .0722));
    // 여러 색이 섞인 물체는 평균색이 어느 쪽과도 다르다.
    let uneven = sqrt(max(tint.a - level * level, 0.)) / max(level, .02);
    let n = -way;
    let to = vec3f(n.x * close.turn.x - n.z * close.turn.y, n.y, n.x * close.turn.y + n.z * close.turn.x);
    // 가장 거친 단계는 고르게 퍼진 빛이다. 단계의 수를 넘으면 마지막 것을 읽는다.
    var light = textureSampleLevel(sky, smp, to, 99.).rgb * close.count.z + mix(close.down.rgb, close.up.rgb, .5 + .5 * n.y);
    for (var i = 0u; i < u32(close.count.y); i++) {
        let lamp = close.lamps[2u * i];
        let power = close.lamps[2u * i + 1u];
        let r = distance(lamp.xyz, at);
        // 재질의 셰이더와 같은 감쇠다(look.rs).
        var fall = 1. / max(pow(r, power.w), 3.2);
        if lamp.w > 0. {
            let edge = saturate(1. - pow(r / lamp.w, 4.));
            fall *= edge * edge;
        }
        light += power.rgb * fall;
    }
    let colour = tint.rgb * paint.rgb * light * .85;
    // 고르지 않거나 멀거나 밝을수록 옅다. 거기에는 전의 반사가 남는다.
    let bright = max(colour.r, max(colour.g, colour.b));
    let sure = .8 * (1. - smoothstep(.35, .9, uneven)) * (1. - smoothstep(12., REACH, t)) * (1. - smoothstep(.7, 1.4, bright));
    return vec4f(colour, 1.) * sure;
}

fn trace(pixel: vec4f) -> vec4f {
    let seen = seek(pixel);
    if seen.a > .95 { return seen; }
    let at = vec2i(pixel.xy) * 2;
    let own = 1. - textureLoad(image, at, 0).a;
    // 벽의 판과 타일은 화면에서만 찾는다. 유리의 광택은 1이다.
    if own >= .02 && own < .98 { return seen; }
    let z = away(at);
    if z > 28. || sheen(at) < .02 { return seen; }
    let p = place(vec2f(at) + .5, z);
    let n = facing(at, p);
    if abs(dot(n, c.up.xyz)) > .3 { return seen; }
    let ray = reflect(normalize(p), n);
    let start = p + n * (.012 + .002 * z);
    let way = turned(ray);
    var q: ray_query;
    rayQueryInitialize(&q, things, RayDesc(RAY_FLAG_FORCE_OPAQUE, 0xffu, .03, REACH, turned(start), way));
    while rayQueryProceed(&q) {}
    let hit = rayQueryGetCommittedIntersection(&q);
    if hit.kind == RAY_QUERY_INTERSECTION_NONE { return seen; }
    let h = start + ray * hit.t;
    var found = vec4f(0.);
    var shown = false;
    if h.z < -c.lens.z {
        let s = project(h);
        if all(s >= vec2f(0.)) && all(s < c.size) {
            shown = abs(-h.z - away(vec2i(s))) < slope(vec2i(s)) + .03 + .004 * hit.t;
            if shown {
                let light = min(around(s), vec3f(5.));
                // `seek`가 벽에서 등을 밝히는 만큼이다.
                let lamp = 1. + 1.3 * smoothstep(1.8, 3.4, max(light.r, max(light.g, light.b)));
                found = vec4f(light * lamp, 1.);
            }
        }
    }
    if !shown { found = guess(hit.instance_custom_data, turned(h), way, hit.t); }
    // 화면에서 찾은 것이 먼저다. 모자란 몫만 채운다.
    let far = 1. - smoothstep(20., 28., z);
    return seen + found * far * (1. - seen.a);
}

@fragment fn mirror(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    return trace(pixel);
}
