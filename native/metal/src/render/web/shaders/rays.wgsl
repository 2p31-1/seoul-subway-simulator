enable wgpu_ray_query;

struct Lens {
    // 투영의 대각선과 가까운 면, 먼 면.
    lens: vec4f,
    size: vec2f,
    // 그늘을 그리는 거리와 광선의 길이.
    reach: vec2f,
    // 시점 좌표계에서 본 세계의 세 축. 앞의 둘의 끝에는 투영 셋째 열의 x와 y가 있다. 그림을 화소 안에서
    // 밀어 그리면 그만큼이 여기 든다.
    east: vec4f,
    up: vec4f,
    south: vec4f,
};
@group(0) @binding(0) var<uniform> c: Lens;
@group(0) @binding(1) var depth: texture_2d<f32>;
// 절반 크기의 그늘과 거리의 역수.
@group(0) @binding(2) var shade: texture_2d<f32>;
// 원점은 눈이고 축은 세계의 것이다.
@group(0) @binding(3) var world: acceleration_structure;

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}
fn away(at: vec2i) -> f32 {
    let v = textureLoad(depth, clamp(at, vec2i(0), vec2i(c.size) - 1), 0).x;
    return c.lens.z * c.lens.w / (c.lens.w - v * (c.lens.w - c.lens.z));
}
// 화소와 거리로 시점 좌표를 만든다. 텍스처의 0행이 아래쪽이다.
fn place(at: vec2f, z: f32) -> vec3f {
    let ndc = at / c.size * 2. - 1.;
    return vec3f((ndc + vec2f(c.east.w, c.up.w)) / c.lens.xy, -1.) * z;
}
// gloss.wgsl의 것과 같은 방법이다. 넓게 보아 평평하면 그 폭으로, 아니면 깊이가 덜 튀는 쪽으로 구한다.
fn facing(at: vec2i, p: vec3f) -> vec3f {
    let here = vec2f(at) + .5;
    let far = 5.;
    let wide = 1. / vec4f(away(at - vec2i(5, 0)), away(at + vec2i(5, 0)), away(at - vec2i(0, 5)), away(at + vec2i(0, 5)));
    let flat = abs(wide.xz + wide.yw + 2. / p.z) * -p.z;
    if all(flat < vec2f(.0012)) {
        let x = place(here + vec2f(far, 0.), 1. / wide.y) - place(here - vec2f(far, 0.), 1. / wide.x);
        let y = place(here + vec2f(0., far), 1. / wide.w) - place(here - vec2f(0., far), 1. / wide.z);
        let n = normalize(cross(x, y));
        return select(n, -n, dot(n, p) > 0.);
    }
    let l = away(at - vec2i(1, 0)); let r = away(at + vec2i(1, 0));
    let d = away(at - vec2i(0, 1)); let u = away(at + vec2i(0, 1));
    let z = -p.z;
    let x = select(place(here + vec2f(1., 0.), r) - p, p - place(here - vec2f(1., 0.), l), abs(1. / l - 1. / z) < abs(1. / r - 1. / z));
    let y = select(place(here + vec2f(0., 1.), u) - p, p - place(here - vec2f(0., 1.), d), abs(1. / d - 1. / z) < abs(1. / u - 1. / z));
    let n = normalize(cross(x, y));
    return select(n, -n, dot(n, p) > 0.);
}
fn turned(v: vec3f) -> vec3f {
    return vec3f(dot(v, c.east.xyz), dot(v, c.up.xyz), dot(v, c.south.xyz));
}

// 4x4 화소가 서른두 방향을 둘씩 나눠 쏜다. 무늬가 화면에 붙어 있고 프레임마다 같아서 지글거리지 않으며,
// 뒤의 흐리기가 네 화소의 배수를 고르게 더해 지운다.
@fragment fn trace(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = min(vec2i(pixel.xy) * 2, vec2i(c.size) - 1);
    let z = away(at);
    if z >= c.reach.x { return vec4f(1., 1. / z, 0., 1.); }
    let p = place(vec2f(at) + .5, z);
    let n = facing(at, p);
    let side = normalize(cross(n, select(vec3f(0., 1., 0.), vec3f(1., 0., 0.), abs(n.y) > .9)));
    let other = cross(n, side);
    // 깊이의 오차만큼 띄운다. 멀수록 크다.
    let start = turned(p + n * (.012 + .002 * z));
    let cell = vec2u(pixel.xy) % 4u;
    var hidden = 0.;
    var q: ray_query;
    for (var j = 0u; j < 2u; j++) {
        let k = f32(cell.y * 4u + cell.x + 16u * j) + .5;
        let u = k / 32.;
        let turn = 6.2831853 * fract(k * .61803399);
        let way = turned((side * cos(turn) + other * sin(turn)) * sqrt(u) + n * sqrt(1. - u));
        rayQueryInitialize(&q, world, RayDesc(RAY_FLAG_FORCE_OPAQUE, 0xffu, 0., c.reach.y, start, way));
        while rayQueryProceed(&q) {}
        let hit = rayQueryGetCommittedIntersection(&q);
        if hit.kind != RAY_QUERY_INTERSECTION_NONE {
            let near = 1. - hit.t / c.reach.y;
            hidden += .5 * near * near;
        }
    }
    let far = smoothstep(.7 * c.reach.x, c.reach.x, z);
    return vec4f(mix(1. - hidden, 1., far), 1. / z, 0., 1.);
}

// 한 방향의 다섯 화소. 끝의 둘은 반씩이라 너비가 꼭 네 화소다. 평평한 면에서는 거리의 역수가 고르게
// 바뀌므로 그 기울기에서 벗어난 화소는 다른 물체로 본다.
fn soften(pixel: vec2f, way: vec2i) -> vec4f {
    let at = vec2i(pixel);
    let last = vec2i(textureDimensions(shade)) - 1;
    let here = textureLoad(shade, at, 0).xy;
    let before = here.y - textureLoad(shade, clamp(at - way, vec2i(0), last), 0).y;
    let after = textureLoad(shade, clamp(at + way, vec2i(0), last), 0).y - here.y;
    let slope = select(after, before, abs(before) < abs(after));
    var sum = 0.;
    var weight = 0.;
    for (var i = -2; i <= 2; i++) {
        let v = textureLoad(shade, clamp(at + way * i, vec2i(0), last), 0).xy;
        let off = abs(v.y - here.y - slope * f32(i)) / here.y;
        let w = select(1., .5, abs(i) == 2) * (1. - smoothstep(.02, .06, off));
        sum += v.x * w;
        weight += w;
    }
    return vec4f(sum / weight, here.y, 0., 1.);
}
@fragment fn across(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    return soften(pixel.xy, vec2i(1, 0));
}
@fragment fn along(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    return soften(pixel.xy, vec2i(0, 1));
}

// 제 크기로 늘린다. 화면에서 구한 그늘과는 더 어두운 쪽을 남기도록 섞는다.
@fragment fn join(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let near = 1. / away(vec2i(pixel.xy));
    let last = vec2i(textureDimensions(shade)) - 1;
    let at = (pixel.xy - .5) * .5;
    let part = fract(at);
    var sum = 0.;
    var weight = 0.;
    for (var i = 0; i < 4; i++) {
        let to = vec2i(i & 1, i >> 1u);
        let v = textureLoad(shade, min(vec2i(at) + to, last), 0).xy;
        let share = mix(1. - part, part, vec2f(to));
        let w = (share.x * share.y + .001) / (.002 + abs(v.y - near) / near);
        sum += v.x * w;
        weight += w;
    }
    return vec4f(clamp(sum / weight, .35, 1.), 0., 0., 1.);
}
