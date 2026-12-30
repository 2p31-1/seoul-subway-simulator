// 공기에 드러나는 전조등의 빛줄기. 가로세로 4분의 1에서 시선을 따라 걷고, 흐린 뒤 깊이를 지켜 제 크기에 더한다.
// 자리는 모두 시점 좌표다. 텍스처의 0행이 아래쪽이다.
struct Air {
    // 투영의 대각선과 가까운 면, 먼 면.
    lens: vec4f,
    // 장면의 가로세로와, 그림을 화소 안에서 밀어 그렸으면 그 화소 수.
    size: vec4f,
    // 등의 자리와 감쇠.
    lamp: vec4f,
    // 비추는 쪽과 빛이 닿는 거리.
    axis: vec4f,
    // 원뿔의 가장자리와 다 밝아지는 곳의 코사인, 공기의 짙기, 밝기.
    cone: vec4f,
    // 빛의 색.
    colour: vec4f,
    // 빛이 쌓이기 시작하는 거리, 다 쌓이는 거리, 등에서 걷는 거리, 가장 밝은 값.
    reach: vec4f,
    // 그림자 지도의 가로세로와 편차.
    map: vec4f,
    // 시점 좌표에서 그림자 지도로.
    shadow: mat4x4f,
};
@group(0) @binding(0) var<uniform> c: Air;
@group(0) @binding(1) var depth: texture_2d<f32>;
@group(0) @binding(2) var shade: texture_depth_2d;
@group(0) @binding(3) var light: texture_2d<f32>;

const STEPS = 20;
// 이보다 먼 것은 하늘과 같게 본다.
const SKY = 800.;

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32((i << 1u) & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}
fn away(at: vec2i) -> f32 {
    let v = textureLoad(depth, clamp(at, vec2i(0), vec2i(c.size.xy) - 1), 0).x;
    return c.lens.z * c.lens.w / (c.lens.w - v * (c.lens.w - c.lens.z));
}
// 화소를 지나는 시선. 깊이 1에서의 자리다.
fn sight(at: vec2f) -> vec3f {
    return vec3f(((at - c.size.zw) / c.size.xy * 2. - 1.) / c.lens.xy, -1.);
}
// 4×4칸마다 되풀이되는 열여섯 자리. calm이 같은 폭으로 고르면 무늬가 남지 않고, 시간에 따라 떨리지 않는다.
fn jitter(p: vec2u) -> f32 {
    let a = p.x ^ p.y;
    let n = ((a & 1u) << 3u) | ((p.y & 1u) << 2u) | (a & 2u) | ((p.y & 2u) >> 1u);
    return (f32(n) + .5) / 16.;
}
// 시선 d가 등의 원뿔 안에 드는 구간. 없으면 끝이 처음보다 앞선다.
fn span(d: vec3f, far: f32) -> vec2f {
    let none = vec2f(0., -1.);
    let m = -c.lamp.xyz;
    let c2 = c.cone.x * c.cone.x;
    let da = dot(d, c.axis.xyz);
    let ma = dot(m, c.axis.xyz);
    let dm = dot(d, m);
    let mm = dot(m, m);
    // 등에서 걷는 거리의 공.
    let ball = dm * dm - mm + c.reach.z * c.reach.z;
    if ball <= 0. { return none; }
    var lo = max(c.reach.x, -dm - sqrt(ball));
    var hi = min(far, -dm + sqrt(ball));
    let q = da * da - c2;
    let qa = select(q, 1e-5, abs(q) < 1e-5);
    let qb = da * ma - c2 * dm;
    let qc = ma * ma - c2 * mm;
    let disc = qb * qb - qa * qc;
    if disc <= 0. { return none; }
    let k = -(qb + select(-1., 1., qb >= 0.) * sqrt(disc));
    let first = min(k / qa, qc / k);
    let last = max(k / qa, qc / k);
    if qa < 0. {
        // 등 뒤로 뻗은 반대쪽 원뿔이다.
        if ma + .5 * (first + last) * da <= 0. { return none; }
        lo = max(lo, first);
        hi = min(hi, last);
    } else if da > 0. {
        lo = max(lo, last);
    } else {
        hi = min(hi, first);
    }
    return vec2f(lo, hi);
}
fn lit(p: vec3f) -> f32 {
    let h = c.shadow * vec4f(p, 1.);
    if h.w <= 0. { return 1.; }
    let s = h.xyz / h.w;
    if any(s.xy < vec2f(0.)) || any(s.xy >= vec2f(1.)) || s.z >= 1. { return 1.; }
    return select(0., 1., s.z + c.map.z <= textureLoad(shade, vec2i(s.xy * c.map.xy), 0));
}

// 빛의 양과 그 화소의 깊이를 남긴다.
@fragment fn trace(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let cell = vec2u(pixel.xy);
    let corner = vec2i(cell) * 4;
    // 가는 기둥과 그 뒤가 함께 남도록 가까운 깊이와 먼 깊이를 번갈아 고른다.
    let four = vec4f(away(corner + vec2i(1, 1)), away(corner + vec2i(3, 1)), away(corner + vec2i(1, 3)), away(corner + vec2i(3, 3)));
    let least = min(min(four.x, four.y), min(four.z, four.w));
    let most = max(max(four.x, four.y), max(four.z, four.w));
    let z = min(select(least, most, ((cell.x + cell.y) & 1u) == 1u), SKY);
    let way = sight(vec2f(corner) + 2.);
    let long = length(way);
    let d = way / long;
    let part = span(d, z * long);
    if part.y <= part.x { return vec4f(0., z, 0., 1.); }
    // 등에 가까운 곳을 촘촘히 걷는다. 등에서 본 각을 고르게 나누되, 스쳐 지날 때는 너무 몰리지 않게 한다.
    let toward = dot(d, c.lamp.xyz);
    let gap = max(length(c.lamp.xyz - d * toward), 8.);
    let begin = atan((part.x - toward) / gap);
    let turn = (atan((part.y - toward) / gap) - begin) / f32(STEPS);
    let start = jitter(cell);
    var sum = 0.;
    for (var i = 0; i < STEPS; i++) {
        let u = tan(begin + (f32(i) + start) * turn) * gap;
        let t = toward + u;
        let p = d * t;
        let off = p - c.lamp.xyz;
        let r = max(length(off), .01);
        let ray = off / r;
        let cone = smoothstep(c.cone.x, c.cone.y, dot(ray, c.axis.xyz));
        if cone <= 0. { continue; }
        let end = saturate(1. - pow(r / c.axis.w, 4.));
        let fall = pow(max(r, 2.), -c.lamp.w) * end * end;
        // 등 바로 앞은 합성의 번짐이 맡고, 시점 가까이에는 쌓지 않는다.
        let edge = smoothstep(.5, 3., r) * (1. - smoothstep(.6 * c.reach.z, c.reach.z, r)) * smoothstep(c.reach.x, c.reach.y, t);
        // 물방울과 먼지는 빛을 가던 쪽으로 더 흩는다(g = 0.5). 모는 사람에게 되돌아오는 빛은 마주 보는 쪽의 27분의 1이다.
        let phase = .0597 / pow(1.25 + dot(ray, d), 1.5);
        let air = exp(-c.cone.z * r - c.cone.z * c.cone.z * t * t);
        sum += cone * fall * edge * phase * air * lit(p) * (gap * gap + u * u) / gap;
    }
    let made = sum * turn * c.cone.z * c.cone.w;
    return vec4f(made / (1. + made / c.reach.w), z, 0., 1.);
}

// 깊이가 다른 화소는 거의 섞지 않는다.
fn alike(a: f32, b: f32) -> f32 {
    let far = 12. * abs(a - b) / max(min(a, b), .1);
    return 1. / (1. + far * far);
}

@fragment fn calm(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy);
    let most = vec2i(textureDimensions(light)) - 1;
    let z = textureLoad(light, at, 0).y;
    var sum = 0.;
    var all = 0.;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let s = textureLoad(light, clamp(at + vec2i(x, y), vec2i(0), most), 0).xy;
            // 양 끝을 반만 세면 폭이 꼭 네 칸이다.
            let w = select(1., .5, abs(x) == 2) * select(1., .5, abs(y) == 2) * alike(s.y, z);
            sum += s.x * w;
            all += w;
        }
    }
    return vec4f(sum / all, z, 0., 1.);
}

@fragment fn lay(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let whole = away(vec2i(pixel.xy));
    // 운전실과 객실의 안쪽에는 이웃 칸의 빛도 번지지 않는다.
    if whole * length(sight(pixel.xy)) <= c.reach.x { return vec4f(0.); }
    let z = min(whole, SKY);
    let most = vec2i(textureDimensions(light)) - 1;
    let at = pixel.xy / 4. - .5;
    let base = floor(at);
    let f = at - base;
    var sum = 0.;
    var all = 0.;
    for (var k = 0; k < 4; k++) {
        let hop = vec2i(k & 1, k >> 1u);
        let s = textureLoad(light, clamp(vec2i(base) + hop, vec2i(0), most), 0).xy;
        let share = mix(1. - f, f, vec2f(hop));
        let w = (share.x * share.y + .001) * alike(s.y, z) + 1e-6;
        sum += s.x * w;
        all += w;
    }
    return vec4f(c.colour.rgb * (sum / all), 0.);
}
