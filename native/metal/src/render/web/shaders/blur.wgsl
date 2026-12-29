// 움직임 흐림. 장면처럼 0행이 아래쪽이고, 길이는 모두 장면을 그린 크기의 화소다.
// McGuire 등, A Reconstruction Filter for Plausible Motion Blur (2012)의 차례를 따른다.
struct Blur {
    // 투영과, 시점 좌표에서 차의 좌표로.
    clip: mat4x4f,
    car: mat4x4f,
    // 차의 상자.
    low: vec4f,
    high: vec4f,
    size: vec2f,
    planes: vec2f,
    // 한 장의 움직임에서 앞뒤로 각각 퍼지는 몫, 그 길이의 한도.
    share: f32,
    most: f32,
    spare: vec2f,
};
struct Held {
    now: mat4x4f,
    // 키우는 배율, 깊이의 여유(m).
    shape: vec4f,
};
@group(0) @binding(0) var<uniform> b: Blur;
@group(0) @binding(1) var depth: texture_2d<f32>;
@group(0) @binding(2) var motion: texture_2d<f32>;
@group(0) @binding(3) var held: texture_2d<f32>;
@group(0) @binding(4) var tiles: texture_2d<f32>;
@group(0) @binding(5) var image: texture_2d<f32>;
@group(1) @binding(0) var<uniform> h: Held;

// `blur.rs`의 같은 이름과 같은 수다.
const TILE = 16;
const STEPS = 12;

fn within(at: vec2i) -> vec2i { return clamp(at, vec2i(0), vec2i(b.size) - 1); }
fn away(at: vec2i) -> f32 {
    let d = textureLoad(depth, at, 0).x;
    return b.planes.x * b.planes.y / (b.planes.y - d * (b.planes.y - b.planes.x));
}
// 앞뒤로 각각 퍼지는 길이.
fn reach(at: vec2i) -> vec2f {
    let v = textureLoad(motion, at, 0).xy * b.share;
    return v * min(1., b.most / max(length(v), 1e-4));
}

@vertex fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}

fn aboard(at: vec2i) -> bool {
    let z = away(at);
    let flat = (vec2f(at) + .5) / b.size * 2. - 1.;
    let p = vec2f((flat.x + b.clip[2][0]) * z / b.clip[0][0], (flat.y + b.clip[2][1]) * z / b.clip[1][1]);
    let q = (b.car * vec4f(p, -z, 1.)).xyz;
    return all(q > b.low.xyz) && all(q < b.high.xyz);
}
// 타고 있는 차의 안. 창틀의 가장자리에는 안팎이 섞인 화소가 있어 한 화소 넓힌다.
@fragment fn cabin(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy);
    if aboard(at) || aboard(within(at + vec2i(1, 0))) || aboard(within(at - vec2i(1, 0))) || aboard(within(at + vec2i(0, 1))) || aboard(within(at - vec2i(0, 1))) {
        return vec4f(1.);
    }
    return vec4f(0.);
}

struct Place { @location(1) a: vec3f, @location(2) b: vec3f, @location(3) c: vec3f, @location(4) d: vec3f };
struct Seen { @builtin(position) at: vec4f, @location(0) away: f32 };
// 신호기의 렌즈는 제자리에서 키워 둘레의 등갓과 배경판까지 덮는다.
@vertex fn board(@location(0) p: vec3f, i: Place) -> Seen {
    let q = p * h.shape.x;
    let here = h.now * vec4f(i.a * q.x + i.b * q.y + i.c * q.z + i.d, 1.);
    let clip = b.clip * here;
    return Seen(vec4f(clip.x, -clip.y, (clip.z + clip.w) * .5, clip.w), -here.z);
}
@fragment fn hold(v: Seen) -> @location(0) vec4f {
    let slope = fwidth(v.away);
    // 앞에 다른 것이 있으면 그것은 흐린다.
    if abs(away(vec2i(v.at.xy)) - v.away) > h.shape.y + .004 * v.away + slope { discard; }
    return vec4f(1.);
}

// 칸마다 가장 빠른 움직임.
@fragment fn fastest(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let corner = vec2i(pixel.xy) * TILE;
    let end = min(corner + TILE, vec2i(b.size));
    var most = vec2f(0.);
    for (var y = corner.y; y < end.y; y++) {
        for (var x = corner.x; x < end.x; x++) {
            let v = reach(vec2i(x, y));
            if dot(v, v) > dot(most, most) && textureLoad(held, vec2i(x, y), 0).x < .5 { most = v; }
        }
    }
    return vec4f(most, 0., 0.);
}
// 이웃한 칸에서 넘어올 수 있는 가장 빠른 움직임.
@fragment fn around(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let last = vec2i(textureDimensions(tiles)) - 1;
    var most = vec2f(0.);
    for (var y = -1; y < 2; y++) {
        for (var x = -1; x < 2; x++) {
            let v = textureLoad(tiles, clamp(vec2i(pixel.xy) + vec2i(x, y), vec2i(0), last), 0).xy;
            if dot(v, v) > dot(most, most) { most = v; }
        }
    }
    return vec4f(most, 0., 0.);
}

// `a`가 `z`보다 앞이거나 비슷하면 1.
fn before(a: f32, z: f32) -> f32 { return saturate(1. - (a - z) / (.05 + .02 * min(a, z))); }
fn cone(far: f32, long: f32) -> f32 { return saturate(1. - far / max(long, 1e-3)); }
fn tube(far: f32, long: f32) -> f32 { return 1. - smoothstep(.95 * long, 1.05 * long + 1e-3, far); }

@fragment fn gather(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy);
    let here = textureLoad(image, at, 0);
    let way = textureLoad(tiles, at / TILE, 0).xy;
    if dot(way, way) < .25 || textureLoad(held, at, 0).x > .5 { return here; }
    let own = length(reach(at));
    let z = away(at);
    // 자리마다 조금씩 어긋나게 읽어 띠가 지지 않게 한다.
    let shift = fract(52.9829189 * fract(dot(pixel.xy, vec2f(.06711056, .00583715))));
    var weight = f32(STEPS) / (2. * own + 1.);
    var sum = here.rgb * weight;
    for (var i = 0; i < STEPS; i++) {
        let go = way * ((f32(i) + shift) / f32(STEPS) * 2. - 1.);
        let there = vec2i(floor(pixel.xy + go));
        if any(there < vec2i(0)) || any(there >= vec2i(b.size)) || textureLoad(held, there, 0).x > .5 { continue; }
        let far = length(go);
        let long = length(reach(there));
        let y = away(there);
        // 앞을 지나며 번진 것, 제 움직임으로 드러난 뒤의 것, 함께 움직이는 것.
        let w = before(y, z) * cone(far, long) + before(z, y) * cone(far, own) + 2. * tube(far, long) * tube(far, own);
        weight += w;
        sum += w * textureLoad(image, there, 0).rgb;
    }
    // 알파에는 광택과 등의 표시가 들어 있다.
    return vec4f(sum / weight, here.a);
}
