struct Glass {
    // 차 안의 자리를 화면으로 옮긴다.
    place: mat4x4f,
    // 가까운 면, 먼 면, 그림의 크기.
    lens: vec4f,
    // 유리의 아래 왼쪽 모서리와 넓이(m).
    pane: vec4f,
    // 방울이 흐른 길이(아래로, 바깥으로), 흐르는 쪽(아래 1, 위 -1), 바람.
    run: vec4f,
    pivots: vec4f,
};
@group(0) @binding(0) var<uniform> c: Glass;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
@group(0) @binding(3) var depth: texture_2d<f32>;
// 젖은 정도, 날이 남긴 얇은 막, 쌓인 눈, 닦인 횟수.
@group(0) @binding(4) var water: texture_2d<f32>;

@vertex fn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}
// 방울 속과 흐린 유리에 비칠 작은 그림.
@fragment fn soften(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let step = 1. / vec2f(textureDimensions(image));
    let uv = at.xy * 6. * step;
    var sum = vec3f(0.);
    for (var y = -3; y <= 3; y += 2) {
        for (var x = -3; x <= 3; x += 2) {
            sum += min(textureSampleLevel(image, smp, uv + vec2f(f32(x), f32(y)) * step, 0.).rgb, vec3f(8.));
        }
    }
    return vec4f(sum / 16., 1.);
}

struct Point { @builtin(position) at: vec4f, @location(0) car: vec2f, @location(1) away: f32 };
@vertex fn pane(@location(0) p: vec3f) -> Point {
    let q = c.place * vec4f(p, 1.);
    return Point(vec4f(q.x, -q.y, .5 * (q.z + q.w), q.w), p.xy, q.w);
}

fn hash(p: vec3f) -> vec3f {
    var q = fract(p * vec3f(.1031, .1030, .0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3. - 2. * f);
    let a = mix(hash(vec3f(i, 1.)).x, hash(vec3f(i + vec2f(1., 0.), 1.)).x, u.x);
    let b = mix(hash(vec3f(i + vec2f(0., 1.), 1.)).x, hash(vec3f(i + 1., 1.)).x, u.x);
    return mix(a, b, u.y);
}
fn spot(p: vec2f) -> vec4f {
    let n = vec2f(textureDimensions(water));
    return textureLoad(water, vec2i(clamp((p - c.pane.xy) / c.pane.zw * n, vec2f(0.), n - 1.)), 0);
}
fn soft(uv: vec2f) -> vec3f {
    return textureSampleLevel(image, smp, clamp(uv, vec2f(.004), vec2f(.996)), 0.).rgb;
}
// 방울 하나: 가운데에서 본 자리(1이 가장자리)와 덮은 정도.
struct Drop { q: vec2f, mask: f32 };
fn over(a: Drop, b: Drop) -> Drop {
    if b.mask > a.mask { return b; }
    return a;
}
// 붙어 있는 방울. 그 자리가 젖을수록 하나씩 나타나 커진다.
fn still(p: vec2f, cell: f32, pixel: f32, salt: f32) -> Drop {
    let id = floor(p / cell);
    let place = hash(vec3f(id, salt));
    let middle = (id + .5 + .5 * (place.xy - .5)) * cell;
    let here = spot(middle);
    // 닦을 때마다 다른 자리에 맺힌다.
    let seed = hash(vec3f(id, salt + 7. + here.w * 255.));
    let grown = clamp((here.x - .9 * seed.x) * 3.2, 0., 1.);
    if grown <= 0. || seed.y < .22 { return Drop(vec2f(0.), 0.); }
    let r = cell * mix(.12, .30, seed.z * seed.z) * sqrt(grown);
    var q = (p - middle - (seed.yz - .5) * cell * .3) / r;
    // 완전히 둥근 방울은 드물다.
    q.x *= 1. + .22 * sin(q.y * 1.7 + seed.x * 40.);
    q.y *= mix(.78, 1.05, seed.y);
    let soft = clamp(pixel / r, .08, 1.);
    return Drop(q, (1. - smoothstep(1. - soft, 1. + soft, length(q))) * min(1., r / pixel));
}
// 무거워져 흐르는 방울과 뒤에 남는 자국.
fn running(p: vec2f, pixel: f32) -> Drop {
    let lane = floor(p.x / .027);
    let seed = hash(vec3f(lane, 3., 17.));
    let way = c.run.z;
    let long = .34;
    let y = p.y + c.run.x * mix(.55, 1.6, seed.x) + seed.y * 9.;
    let id = floor(y / long);
    let own = hash(vec3f(lane, id, 5.));
    let bend = .0045 * sin(y * 31. + seed.z * 20.) + .003 * sin(y * 83. + own.x * 9.);
    let x = p.x - (lane + .5 + .4 * (seed.z - .5)) * .027 - bend;
    // 머리는 흐르는 쪽 끝에 있다.
    let head = (id + .5 - .32 * way) * long;
    let along = (y - head) * way;
    let here = spot(vec2f(p.x, p.y - (y - head)));
    if own.y > here.x * .55 { return Drop(vec2f(0.), 0.); }
    let r = mix(.0032, .0056, own.z);
    let q = vec2f(x / r, (y - head) / (r * 1.45));
    let soft = clamp(pixel / r, .1, 1.);
    let drop = Drop(q, (1. - smoothstep(1. - soft, 1. + soft, length(q))) * min(1., r / pixel));
    // 자국은 가늘어지다 끊긴다.
    let t = along / (long * .62);
    if t < 0. || t > 1. || own.y > spot(p).x * .55 { return drop; }
    let w = r * mix(.62, .16, t);
    let trail = (1. - smoothstep(w - pixel, w + pixel, abs(x))) * (1. - t) * smoothstep(.12, .5, noise(vec2f(lane, y * 130.)) + .35 - .3 * t);
    return over(drop, Drop(vec2f(x / w, .1), trail * .75 * min(1., w / pixel)));
}
// 달릴 때 바람이 가운데에서 바깥 위로 끄는 줄기.
fn driven(p: vec2f, pixel: f32) -> Drop {
    if c.run.w <= .01 { return Drop(vec2f(0.), 0.); }
    let side = select(-1., 1., p.x > 0.);
    let to = normalize(vec2f(side * mix(.25, 1., min(1., abs(p.x))), 1.));
    let across = dot(p, vec2f(-to.y, to.x));
    let lane = floor(across / .011);
    let seed = hash(vec3f(lane, side, 23.));
    let long = .19;
    let s = dot(p, to) - c.run.y * mix(.5, 1.3, seed.x) + seed.y * 5.;
    let own = hash(vec3f(lane, floor(s / long), 29.));
    if own.y > spot(p).x * .5 * c.run.w { return Drop(vec2f(0.), 0.); }
    let r = mix(.0009, .0022, own.z);
    let q = vec2f((across - (lane + .5) * .011) / r, (fract(s / long) - .5) * long / mix(.008, .035, c.run.w * own.x));
    let soft = clamp(pixel / r, .2, 1.);
    return Drop(q * .8, (1. - smoothstep(1. - soft, 1. + soft, length(q))) * .8 * min(1., r / pixel));
}

@fragment fn drops(v: Point) -> @location(0) vec4f {
    let p = v.car;
    // 화소 하나의 너비(m).
    let pixel = max(length(dpdx(p)), length(dpdy(p)));
    let far = c.lens.y;
    // 확대한 그림에 그릴 때는 깊이가 그림보다 작다.
    let z = textureLoad(depth, vec2i(v.at.xy * vec2f(textureDimensions(depth)) / c.lens.zw), 0).x;
    if c.lens.x * far / (far - z * (far - c.lens.x)) < v.away - .012 { discard; }
    let uv = v.at.xy / c.lens.zw;
    let here = textureSampleLevel(water, smp, (p - c.pane.xy) / c.pane.zw, 0.);
    if max(here.x, max(here.y, here.z)) < .004 { discard; }

    var drop = still(p, .0075, pixel, 1.);
    drop = over(drop, still(p + .0031, .0135, pixel, 2.));
    drop = over(drop, still(p + .0117, .027, pixel, 3.));
    drop = over(drop, running(p, pixel));
    drop = over(drop, driven(p, pixel));

    // 젖은 유리는 조금 흐리다. 날이 지나간 자리에는 가는 결이 잠깐 남는다.
    let reach = min(distance(p, c.pivots.xy), distance(p, c.pivots.zw));
    let lines = smoothstep(.45, .95, noise(vec2f(reach * 420., 3.))) * .6 + smoothstep(.6, .95, noise(vec2f(reach * 90., 9.))) * .4;
    let around = soft(uv);
    var alpha = .13 * here.x + here.y * (.05 + .20 * lines);
    var colour = around * (1. + .10 * here.y * lines) * alpha;

    // 방울 속에는 앞의 풍경이 뒤집혀 비친다.
    let r = min(length(drop.q), 1.);
    let bent = soft(uv - drop.q * vec2f(.055, .10) * (.5 + .5 * r));
    let sky = soft(vec2f(.5, .86));
    let glint = 1. - smoothstep(.0, .34, length(drop.q - vec2f(-.30, .42)));
    let body = bent * (1. - .50 * smoothstep(.55, 1., r)) + sky * glint * .22;
    let cover = drop.mask * .88;
    colour = colour * (1. - cover) + body * cover;
    alpha = alpha * (1. - cover) + cover;

    // 눈은 뭉치면서 쌓이고, 안에서 보면 하늘빛이 스민 회색이다.
    if here.z > .004 {
        let grain = .62 * noise(p * 95.) + .38 * noise(p * 310. + 5.);
        let lie = smoothstep(grain - .12, grain + .22, here.z * 1.25) * smoothstep(0., .06, here.z);
        let grey = vec3f(dot(sky, vec3f(.2126, .7152, .0722)));
        let light = mix(mix(around, sky, .85), grey, .5) * (.78 + .24 * grain);
        let packed = min(.96, lie * (.74 + .30 * here.z));
        colour = colour * (1. - packed) + light * packed;
        alpha = alpha * (1. - packed) + packed;
    }
    return vec4f(colour, alpha);
}
