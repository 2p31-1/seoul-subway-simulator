struct Lens {
    // 투영의 대각선과 가까운 면, 먼 면.
    lens: vec4f,
    size: vec2f,
    // 그림을 화소 안에서 밀어 그렸으면 그 화소 수. 아니면 0이다.
    nudge: vec2f,
    // 시점 좌표계에서 본 세계의 세 축.
    east: vec4f,
    up: vec4f,
    south: vec4f,
    eye: vec4f,
};
@group(0) @binding(0) var<uniform> c: Lens;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var depth: texture_2d<f32>;
@group(0) @binding(3) var smp: sampler;
@group(0) @binding(4) var hits: texture_2d<f32>;

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}
fn hash(p: vec2f) -> f32 {
    return fract(52.982 * fract(dot(p, vec2f(.06711056, .00583715))));
}
fn cell(p: vec2f) -> vec2f {
    let q = fract(p * vec2f(.1031, .1030) + p.yx * .0973);
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.xx + r.yx) * r.xy);
}
fn away(at: vec2i) -> f32 {
    let v = textureLoad(depth, clamp(at, vec2i(0), vec2i(c.size) - 1), 0).x;
    return c.lens.z * c.lens.w / (c.lens.w - v * (c.lens.w - c.lens.z));
}
// 화소와 거리로 시점 좌표를 만든다. 텍스처의 0행이 아래쪽이다.
fn place(at: vec2f, z: f32) -> vec3f {
    let ndc = (at - c.nudge) / c.size * 2. - 1.;
    return vec3f(ndc / c.lens.xy, -1.) * z;
}
fn project(p: vec3f) -> vec2f {
    return (p.xy * c.lens.xy / -p.z * .5 + .5) * c.size + c.nudge;
}
// 이웃 가운데 깊이가 덜 튀는 쪽으로 법선을 구한다.
fn facing(at: vec2i, p: vec3f) -> vec3f {
    let here = vec2f(at) + .5;
    // 넓게 보아도 평평하면 그 폭으로 구한다. 가까운 화소만 쓰면 깊이의 오차가 비친 모습을 찢는다.
    let far = 5.;
    let wide = 1. / vec4f(away(at - vec2i(5, 0)), away(at + vec2i(5, 0)), away(at - vec2i(0, 5)), away(at + vec2i(0, 5)));
    let flat = abs(wide.xz + wide.yw + 2. / p.z) * -p.z;
    if all(flat < vec2f(.0012)) {
        let x = place(here + vec2f(far, 0.), 1. / wide.y) - place(here - vec2f(far, 0.), 1. / wide.x);
        let y = place(here + vec2f(0., far), 1. / wide.w) - place(here - vec2f(0., far), 1. / wide.z);
        let n = normalize(cross(x, y));
        let m = select(n, -n, dot(n, p) > 0.);
        return select(m, c.up.xyz, dot(m, c.up.xyz) > .985);
    }
    let l = away(at - vec2i(1, 0)); let r = away(at + vec2i(1, 0));
    let d = away(at - vec2i(0, 1)); let u = away(at + vec2i(0, 1));
    let z = -p.z;
    // 평평한 면에서는 거리의 역수가 고르게 바뀐다.
    let x = select(place(here + vec2f(1., 0.), r) - p, p - place(here - vec2f(1., 0.), l), abs(1. / l - 1. / z) < abs(1. / r - 1. / z));
    let y = select(place(here + vec2f(0., 1.), u) - p, p - place(here - vec2f(0., 1.), d), abs(1. / d - 1. / z) < abs(1. / u - 1. / z));
    var n = normalize(cross(x, y));
    n = select(n, -n, dot(n, p) > 0.);
    // 바닥은 조금 기울어 있어도 평평하게 본다. 깊이의 오차가 반사를 흔들지 않는다.
    return select(n, c.up.xyz, dot(n, c.up.xyz) > .985);
}
// 타일로 붙인 벽의 광택은 이 범위에 둔다(polish.rs). 법랑 판과 돌판은 그 밖이라 평평하게 비친다.
fn tiled(gloss: f32) -> bool {
    return gloss > .475 && gloss < .735;
}
// 한 화소 안에서 깊이가 바뀌는 폭. 비스듬한 면에서는 크다. 물체의 가장자리에서는 이어진 쪽만 본다.
fn slope(at: vec2i) -> f32 {
    let z = away(at);
    let l = abs(away(at - vec2i(1, 0)) - z); let r = abs(away(at + vec2i(1, 0)) - z);
    let d = abs(away(at - vec2i(0, 1)) - z); let u = abs(away(at + vec2i(0, 1)) - z);
    return min(1.5 * (min(l, r) + min(d, u)), .1 * z);
}
// 비친 화소 하나는 화면의 네 화소를 맡는다. 한 점만 읽으면 잔무늬가 알갱이로 튄다.
fn around(s: vec2f) -> vec3f {
    let uv = s / c.size; let d = 1. / c.size;
    return .25 * (textureSampleLevel(image, smp, uv + d * vec2f(.5, 1.), 0.).rgb + textureSampleLevel(image, smp, uv + d * vec2f(-1., .5), 0.).rgb
        + textureSampleLevel(image, smp, uv + d * vec2f(-.5, -1.), 0.).rgb + textureSampleLevel(image, smp, uv + d * vec2f(1., -.5), 0.).rgb);
}
fn world(p: vec3f) -> vec3f {
    return c.eye.xyz + vec3f(dot(p, c.east.xyz), dot(p, c.up.xyz), dot(p, c.south.xyz));
}

@fragment fn trace(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy) * 2;
    let gloss = 1. - textureLoad(image, at, 0).a;
    if gloss < .02 { return vec4f(0.); }
    let z = away(at);
    if z > 90. { return vec4f(0.); }
    let p = place(vec2f(at) + .5, z);
    var n = facing(at, p);
    let level = dot(n, c.up.xyz);
    if abs(level) < .3 && tiled(gloss) {
        // 벽에 붙인 타일은 한 장마다 조금씩 기울어 비친 등이 조각난다.
        let w = world(p);
        let along = dot(w.xz, normalize(vec2f(-dot(n, c.south.xyz), dot(n, c.east.xyz))));
        let row = floor(w.y / .115);
        let tilt = cell(vec2f(floor(along / .24 + .5 * (row % 2.)), row)) - .5;
        let side = normalize(cross(n, c.up.xyz));
        n = normalize(n + (tilt.x * side + tilt.y * c.up.xyz) * .030 * (1. - smoothstep(9., 26., z)));
    }
    let ray = reflect(normalize(p), n);
    let start = p + n * (.012 + .002 * z);
    var since = 0.;
    var clear = 0.;
    var to = .10 + .012 * z;
    let jitter = hash(vec2f(at));
    var found = vec4f(0.);
    for (var i = 0; i < 26; i++) {
        let t = since + (to - since) * (.35 + .65 * jitter);
        let q = start + ray * t;
        if q.z > -c.lens.z { break; }
        let s = project(q);
        if any(s < vec2f(0.)) || any(s >= c.size) { break; }
        let behind = -q.z - away(vec2i(s));
        if behind > 0. {
            // 바로 앞에 살핀 자리부터 반씩 줄여 닿은 자리를 찾는다. 살피지 않은 구간의 끝에서
            // 시작하면 그 사이에 닿은 면을 놓쳐, 화소마다 맞고 빗나가 점무늬가 된다.
            var a = clear; var b = t;
            for (var k = 0; k < 9; k++) {
                let m = .5 * (a + b);
                let h = start + ray * m;
                if -h.z - away(vec2i(project(h))) > 0. { b = m; } else { a = m; }
            }
            let h = start + ray * b;
            let s = project(h);
            let gap = -h.z - away(vec2i(s));
            // 닿은 면이면 틈이 한 화소의 깊이 차를 넘지 않는다. 더 벌어지면 앞에 있는 물체의 뒤로
            // 지나간 것이라 흐려지고, 광선은 계속 간다. 그대로 받으면 사람의 윤곽이 옆으로 늘어난다.
            let past = (gap - slope(vec2i(s))) / (.05 + .015 * b);
            if past < 1. {
                let uv = s / c.size;
                let edge = min(min(uv.x, 1. - uv.x), min(uv.y, 1. - uv.y));
                // 비스듬히 보이는 면은 화소가 모자라 늘어나고, 등진 면은 비친 것과 다른 쪽이다.
                // 법선은 그 화소의 자리에서 구한다. 광선 위의 점과는 몇 cm 어긋나 이웃과의 차가 무너진다.
                let seen = facing(vec2i(s), place(floor(s) + .5, away(vec2i(s))));
                let broad = smoothstep(.06, .30, dot(seen, -normalize(h))) * smoothstep(.0, .2, -dot(seen, ray));
                let sure = (1. - smoothstep(.3, 1., past)) * broad * smoothstep(0., .15, edge) * (1. - smoothstep(45., 70., b));
                let light = min(around(s), vec3f(5.));
                // 등은 그림에 담은 밝기보다 훨씬 밝다. 비친 자리에서 그 차이가 드러난다.
                let lamp = 1. + mix(1.3, 3.2, smoothstep(.5, .9, level)) * smoothstep(1.8, 3.4, max(light.r, max(light.g, light.b)));
                found = vec4f(light * lamp, 1.) * sure;
                break;
            }
        }
        clear = t;
        since = to;
        to = to * 1.24 + .03;
    }
    return found;
}

// 비친 것을 흐리는 크기와 방향. 제 크기의 화소 단위다.
struct Spread {
    shape: vec2f,
    axis: vec2f,
};
fn spread(at: vec2f, p: vec3f, gloss: f32) -> Spread {
    let z = -p.z;
    let n = facing(vec2i(at), p);
    let level = abs(dot(n, c.up.xyz));
    // 덜 닦인 면일수록 넓게 흐린다. 바닥에서는 비친 등이 보는 쪽으로 길게 늘어난다.
    let blur = mix(.030, .0022, smoothstep(.1, .9, gloss)) * c.size.y / (1. + .10 * z) + 1.;
    // 벽의 판에서는 판에서 나오는 쪽으로 늘어나, 따로 매단 등이 한 줄로 이어진다.
    let panel = select(0., 1. - level, !tiled(gloss) && gloss < .9);
    let shape = (mix(vec2f(1.), vec2f(.55, 1.9), level) + panel * vec2f(-.4, 2.2)) * blur;
    let lean = length(n.xy);
    let axis = select(vec2f(0., 1.), n.xy / max(lean, .001), lean > .05);
    return Spread(shape, axis);
}

// 절반 크기에서 한 방향씩 두 번 흐린다. 화소마다 같은 자리를 읽어 알갱이가 생기지 않고, 움직여도 지글거리지
// 않는다. 흩은 점으로 원을 읽으면 넓게 흐리는 거친 면에서 화소마다 비친 등에 걸리는 점의 수가 달라졌다.
fn smear(pixel: vec2f, second: bool) -> vec4f {
    let at = pixel * 2.;
    let here = textureLoad(image, vec2i(pixel) * 2, 0).a;
    let gloss = 1. - here;
    if gloss < .02 { return vec4f(0.); }
    let z = away(vec2i(pixel) * 2);
    let s = spread(at, place(at, z), gloss);
    let way = select(s.axis, vec2f(s.axis.y, -s.axis.x), second);
    let reach = select(s.shape.y, s.shape.x, second);
    var sum = vec4f(0.);
    var weight = 0.;
    for (var i = -6; i <= 6; i++) {
        let f = f32(i) / 6.;
        let to = at + way * f * reach;
        let other = textureLoad(image, clamp(vec2i(to), vec2i(0), vec2i(c.size) - 1), 0).a;
        let w = exp(-2.2 * f * f) * (1. - smoothstep(.04, .22, abs(other - here)));
        sum += textureSampleLevel(hits, smp, to / c.size, 0.) * w;
        weight += w;
    }
    return sum / max(weight, .001);
}

@fragment fn soften(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    return smear(pixel.xy, false);
}

@fragment fn widen(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    return smear(pixel.xy, true);
}

@fragment fn blend(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let at = vec2i(pixel.xy);
    let here = textureLoad(image, at, 0);
    let gloss = 1. - here.a;
    // 1을 넘는 알파는 등이 남긴 표시다(look.rs). 화면을 합칠 때 읽는다.
    if gloss < .02 { return vec4f(here.rgb, max(here.a, 1.)); }
    let z = away(at);
    let p = place(pixel.xy, z);
    let n = facing(at, p);
    let sum = textureSampleLevel(hits, smp, pixel.xy / c.size, 0.);
    let grazing = pow(1. - saturate(dot(normalize(-p), n)), 5.);
    // 광택이 약하면 거친 면이라 옆에서 보아도 거울이 되지 않는다.
    let share = (.045 + .11 * gloss + mix(.42, .85, gloss) * grazing) * smoothstep(0., .25, gloss) * (1. - smoothstep(60., 90., z));
    return vec4f(here.rgb * (1. - share * sum.a) + sum.rgb * share, 1.);
}
