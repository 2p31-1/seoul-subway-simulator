// 화소마다 앞 장의 자리로 가는 움직임. 장면을 그린 크기의 화소 수이고, 장면처럼 0행이 아래쪽이다.
struct Scene {
    // 투영, 시점 좌표에서 앞 장의 화면으로, 화면에서 앞 장의 화면으로, 끝없이 먼 하늘의 것.
    clip: mat4x4f,
    back: mat4x4f,
    past: mat4x4f,
    sky: mat4x4f,
    size: vec2f,
    planes: vec2f,
    // 그림을 밀어 그린 화소 수. 물체의 움직임이 아니므로 뺀다.
    nudge: vec2f,
    spare: vec2f,
};
struct Mover {
    // 물체에서 지금의 시점 좌표로. 앞의 것은 지금의 자리, 뒤의 것은 앞 장의 자리다.
    now: mat4x4f,
    old: mat4x4f,
    // 객차 문이 열린 길이(지금, 앞 장).
    doors: vec4f,
    // 손잡이의 흔들림(지금, 앞 장).
    sway: vec4f,
    old_sway: vec4f,
    // 플러그 문의 폭, 차의 높이, 한 장에 움직일 수 있는 거리, 깊이의 여유.
    shape: vec4f,
};
@group(0) @binding(0) var<uniform> s: Scene;
@group(0) @binding(1) var depth: texture_2d<f32>;
@group(1) @binding(0) var<uniform> m: Mover;
@group(2) @binding(0) var poses: texture_2d<f32>;
@group(2) @binding(1) var old_poses: texture_2d<f32>;

fn place(clip: vec4f) -> vec2f {
    return (clip.xy / clip.w * .5 + .5) * s.size;
}

@vertex fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2. - 1., 1. - f32(i & 2u) * 2., 0., 1.);
}
// 서 있는 것은 깊이만으로 다시 투영한다.
@fragment fn still(@builtin(position) at: vec4f) -> @location(0) vec2f {
    let d = textureLoad(depth, vec2i(at.xy), 0).x;
    let here = vec4f(at.xy / s.size * 2. - 1., d * 2. - 1., 1.);
    var was = s.past * here;
    if d >= 1. { was = s.sky * here; }
    if was.w <= 0. { return vec2f(0.); }
    return place(was) - at.xy + s.nudge;
}

struct Place {
    @location(1) a: vec3f, @location(2) b: vec3f, @location(3) c: vec3f, @location(4) d: vec3f,
    @location(5) e: vec3f, @location(6) f: vec3f, @location(7) g: vec3f, @location(8) h: vec3f,
};
struct Seen {
    @builtin(position) at: vec4f,
    @location(0) was: vec4f,
    @location(1) away: f32,
};
fn put(p: vec3f, q: vec3f, i: Place) -> Seen {
    let here = m.now * vec4f(i.a * p.x + i.b * p.y + i.c * p.z + i.d, 1.);
    var there = m.old * vec4f(i.e * q.x + i.f * q.y + i.g * q.z + i.h, 1.);
    // 앞 장에 없던 것은 0으로 채워 두었다. 너무 멀리 간 것은 같은 물체가 아니다.
    let fresh = all(i.e == vec3f(0.)) && all(i.f == vec3f(0.)) && all(i.g == vec3f(0.));
    let hop = distance((m.now * vec4f(i.d, 1.)).xyz, (m.old * vec4f(i.h, 1.)).xyz);
    if fresh || hop > m.shape.z { there = here; }
    let clip = s.clip * here;
    var out: Seen;
    out.at = vec4f(clip.x, -clip.y, (clip.z + clip.w) * .5, clip.w);
    out.was = s.back * there;
    out.away = -here.z;
    return out;
}

@vertex fn plain(@location(0) p: vec3f, i: Place) -> Seen {
    return put(p, p, i);
}

// 웹의 `rail-v3` 정점 셰이더와 같은 움직임: 문짝과 손잡이.
fn slide(p: vec3f, way: vec2f, part: u32, doors: vec2f, sway: vec4f) -> vec3f {
    var q = p;
    var travel = dot(doors, way);
    if m.shape.x > 0. {
        q.x += sign(p.x) * .082 * smoothstep(0., .17, abs(travel));
        travel = sign(travel) * m.shape.x * smoothstep(.17, 1., abs(travel));
    }
    q.z += travel;
    if part == 9u || part == 12u {
        let hand = select(1., -1., part == 12u);
        let hang = clamp(m.shape.y + 1.884 - p.y, 0., .35);
        let lateral = sin(sway.x * 4.1 + p.z * .43 * hand) * sway.z;
        q.z += hand * hang * (sway.y + .12 * lateral);
        q.x += hand * hang * lateral;
    }
    return q;
}
@vertex fn rail(@location(0) p: vec3f, @location(9) finish: vec4u, @location(10) way: vec2f, i: Place) -> Seen {
    return put(slide(p, way, finish.w, m.doors.xy, m.sway), slide(p, way, finish.w, m.doors.zw, m.old_sway), i);
}

// 정점을 고쳐 쓴 것: 와이퍼와 칸 사이의 문. 앞 장의 정점을 따로 받는다.
@vertex fn bent(@location(0) p: vec3f, @location(11) was: vec3f, @location(9) finish: vec4u, @location(10) way: vec2f, i: Place) -> Seen {
    return put(slide(p, way, finish.w, m.doors.xy, m.sway), slide(was, way, finish.w, m.doors.zw, m.old_sway), i);
}

// 사람은 뼈만 옮긴다. 옷자락과 관절을 고치는 몇 cm는 두 장에서 거의 같으므로 뺀다.
fn row(k: i32, who: u32) -> vec4f { return textureLoad(poses, vec2i(k, i32(who)), 0); }
fn old_row(k: i32, who: u32) -> vec4f { return textureLoad(old_poses, vec2i(k, i32(who)), 0); }
@vertex fn rider(@builtin(instance_index) who: u32, @location(0) p: vec3f, @location(9) bones: vec4f, @location(10) weights: vec3f, i: Place) -> Seen {
    let rest = vec4f(p, 1.);
    var now = vec3f(0.);
    var old = vec3f(0.);
    for (var k = 0; k < 3; k++) {
        let at = i32(bones[k] + .5) * 3;
        now += weights[k] * vec3f(dot(row(at, who), rest), dot(row(at + 1, who), rest), dot(row(at + 2, who), rest));
        old += weights[k] * vec3f(dot(old_row(at, who), rest), dot(old_row(at + 1, who), rest), dot(old_row(at + 2, who), rest));
    }
    return put(now, old, i);
}

@fragment fn moved(v: Seen) -> @location(0) vec2f {
    let slope = fwidth(v.away);
    let d = textureLoad(depth, vec2i(v.at.xy), 0).x;
    let seen = s.planes.x * s.planes.y / (s.planes.y - d * (s.planes.y - s.planes.x));
    // 장면에서 가려진 곳은 앞의 것에 맡긴다. 깊이와 같은 자리를 보지만 기운 면의 셈이 조금 다를 수 있어 기울기만큼 봐준다.
    if abs(seen - v.away) > m.shape.w + .004 * v.away + slope || v.was.w <= 0. { discard; }
    return place(v.was) - v.at.xy + s.nudge;
}

// 눈으로 보는 그림. 방향은 색, 빠르기는 짙기이고 멈춘 곳은 회색이다.
@group(0) @binding(0) var picture: texture_2d<f32>;
struct Shown { @builtin(position) at: vec4f, @location(0) uv: vec2f };
@vertex fn whole(@builtin(vertex_index) i: u32) -> Shown {
    let uv = vec2f(f32(i << 1u & 2u), f32(i & 2u));
    return Shown(vec4f(uv.x * 2. - 1., 1. - uv.y * 2., 0., 1.), uv);
}
@fragment fn colours(v: Shown) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let to = textureLoad(picture, vec2i(min(v.uv * size, size - 1.)), 0).xy;
    let far = length(to);
    if far < .01 { return vec4f(.5, .5, .5, 1.); }
    let hue = .5 + .5 * cos(atan2(to.y, to.x) + vec3f(0., -2.0944, 2.0944));
    return vec4f(mix(vec3f(.5), hue, clamp(.15 + log2(1. + far) / 6., 0., 1.)), 1.);
}
