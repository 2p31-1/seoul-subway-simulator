// 4×4 블록마다 두 끝 색과 그 사이의 무게를 찾아 ASTC 한 블록(16바이트)으로 쓴다. 표(TRITS, QUINTS,
// NEAR48, NEAR160)는 astc.rs가 풀이 규칙에서 만들어 앞에 붙인다.
struct Level {
    /// 이 단계의 화소 수.
    size: vec2u,
    /// 출력에서 한 줄의 블록 수와 첫 블록의 자리.
    stride: u32,
    start: u32,
}
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> blocks: array<vec4u>;
@group(0) @binding(2) var<uniform> level: Level;

// 스레드마다 잡히는 자리를 줄이려고 화소는 배열에 담지 않고 그때그때 읽고, 무게는 네 비트씩 묶는다.
var<private> corner: vec2u;
var<private> bits: vec4u;
var<private> at: u32;

/// 블록의 k번째 화소(0~255).
fn texel(k: u32) -> vec4f {
    let p = min(corner + vec2u(k & 3u, k >> 2u), level.size - 1u);
    return round(textureLoad(source, p, 0) * 255.);
}

fn put(value: u32, count: u32) {
    let word = at >> 5u;
    let shift = at & 31u;
    let places = vec4u(0u, 1u, 2u, 3u);
    bits |= select(vec4u(), vec4u(value << shift), places == vec4u(word));
    if shift + count > 32u {
        bits |= select(vec4u(), vec4u(value >> (32u - shift)), places == vec4u(word + 1u));
    }
    at += count;
}

/// 0부터 `last`까지 고르게 나눈 무게의 k번째 값(64가 1).
fn twelfth(k: u32) -> f32 {
    let half = min(k, 11u - k);
    let v = ((half % 3u) * 23u + (half / 3u) * 69u) >> 2u;
    return f32(select(v, 64u - v, k > 5u)) / 64.;
}
fn tenth(k: u32) -> f32 {
    let v = min(k, 9u - k) * 7u;
    return f32(select(v, 64u - v, k > 4u)) / 64.;
}
fn fourth(k: u32) -> f32 {
    return f32(k * 21u + (k >> 1u)) / 64.;
}

/// 무게가 `last`에서 1이 되는 눈금의 i번째 값.
fn share(i: u32, last: u32) -> f32 {
    if last == 11u { return twelfth(i); }
    if last == 9u { return tenth(i); }
    return fourth(i);
}

/// 블록 하나의 오차의 제곱이 이보다 크면 다른 풀이도 해 본다. 화소의 성분마다 2단계쯤이다.
const ROUGH = 192.;

/// 한 블록의 풀이.
struct Fit {
    low: vec4u,
    high: vec4u,
    /// 화소마다 네 비트.
    weights: vec2u,
    /// 알파의 무게를 따로 둘 때만 쓴다.
    second: vec2u,
    error: f32,
}
struct Ends {
    low: vec4f,
    high: vec4f,
}

/// k번째 화소의 자리에 적은 무게와, 그 무게를 읽는 것.
fn nibble(k: u32, i: u32) -> vec2u {
    return select(vec2u(0u, i << ((k & 7u) * 4u)), vec2u(i << ((k & 7u) * 4u), 0u), k < 8u);
}
fn read(weights: vec2u, k: u32) -> u32 {
    return (select(weights.y, weights.x, k < 8u) >> ((k & 7u) * 4u)) & 15u;
}

/// 안 보이는 화소도 이웃과 섞여 비치므로 조금은 센다.
fn weigh(alpha: f32) -> f32 {
    return alpha / 255. * 0.8 + 0.2;
}
fn miss(real: vec4f, made: vec4f) -> f32 {
    let d = real - made;
    return dot(d.rgb, d.rgb) * weigh(real.a) + d.a * d.a;
}

/// 화소들이 가장 길게 늘어선 방향으로 두 끝을 잡는다.
fn span(mask: vec4f) -> Ends {
    var mean = vec4f();
    for (var k = 0u; k < 16u; k++) { mean += texel(k) * mask; }
    mean /= 16.;
    var c = mat4x4f();
    for (var k = 0u; k < 16u; k++) {
        let d = texel(k) * mask - mean;
        c += mat4x4f(d * d.x, d * d.y, d * d.z, d * d.w);
    }
    let spread = vec4f(c[0].x, c[1].y, c[2].z, c[3].w);
    let most = max(max(spread.x, spread.y), max(spread.z, spread.w));
    var axis = c[0];
    if spread.y == most { axis = c[1]; }
    if spread.z == most { axis = c[2]; }
    if spread.w == most { axis = c[3]; }
    for (var n = 0; n < 6; n++) {
        let size = max(max(abs(axis.x), abs(axis.y)), max(abs(axis.z), abs(axis.w)));
        if size <= 0. { return Ends(mean, mean); }
        axis = c * (axis / size);
    }
    axis = normalize(axis);
    var reach = vec2f(1e9, -1e9);
    for (var k = 0u; k < 16u; k++) {
        let t = dot(texel(k) * mask - mean, axis);
        reach = vec2f(min(reach.x, t), max(reach.y, t));
    }
    return Ends(mean + axis * reach.x, mean + axis * reach.y);
}

/// 정한 무게에 가장 잘 맞는 두 끝. 무게가 모두 같으면 그대로 둔다.
fn refit(ends: Ends, weights: vec2u, last: u32, mask: vec4f) -> Ends {
    var aa = 0.;
    var ab = 0.;
    var bb = 0.;
    var x = vec4f();
    var y = vec4f();
    for (var k = 0u; k < 16u; k++) {
        let b = share(read(weights, k), last);
        let a = 1. - b;
        let real = texel(k) * mask;
        aa += a * a;
        ab += a * b;
        bb += b * b;
        x += a * real;
        y += b * real;
    }
    let d = aa * bb - ab * ab;
    if d < 1e-3 { return ends; }
    return Ends((x * bb - y * ab) / d, (y * aa - x * ab) / d);
}

fn seven(v: vec4u) -> vec4u { return (v << vec4u(1u)) | (v >> vec4u(6u)); }

/// 색과 알파가 같은 무게를 쓰는 풀이. 불투명하면 끝 색은 8비트에 무게 12단계, 아니면 7비트에 10단계다.
fn together(opaque: bool) -> Fit {
    let mask = vec4f(1., 1., 1., select(1., 0., opaque));
    var ends = span(mask);
    var best: Fit;
    best.error = 1e30;
    for (var n = 0; n < 4; n++) {
        var f: Fit;
        var a = vec4f();
        var b = vec4f();
        for (var turn = 0; turn < 2; turn++) {
            let near = clamp(ends.low, vec4f(), vec4f(255.));
            let to = clamp(ends.high, vec4f(), vec4f(255.));
            if opaque {
                f.low = vec4u(round(near));
                f.high = vec4u(round(to));
                a = vec4f(f.low);
                b = vec4f(f.high);
            } else {
                f.low = vec4u(round(near * (127. / 255.)));
                f.high = vec4u(round(to * (127. / 255.)));
                a = vec4f(seven(f.low));
                b = vec4f(seven(f.high));
            }
            // 뒤의 끝이 더 어두우면 푸는 쪽이 다른 규칙으로 읽는다.
            if dot(b.rgb, vec3f(1.)) >= dot(a.rgb, vec3f(1.)) { break; }
            ends = Ends(ends.high, ends.low);
        }
        if opaque { a.a = 255.; b.a = 255.; }
        let d = (b - a) * mask;
        let size = max(dot(d, d), 1e-6);
        let last = select(9u, 11u, opaque);
        for (var k = 0u; k < 16u; k++) {
            let real = texel(k);
            let t = clamp(dot((real - a) * mask, d) / size, 0., 1.);
            let i = u32(round(t * f32(last)));
            f.weights |= nibble(k, i);
            f.error += miss(real, mix(a, b, share(i, last)));
        }
        if f.error < best.error { best = f; }
        ends = refit(ends, f.weights, last, mask);
    }
    return best;
}

/// 오려 낸 그림의 가장자리처럼 알파가 색과 따로 변하는 블록. 무게는 넷뿐이지만 알파의 것이 따로 있다.
fn apart() -> Fit {
    let mask = vec4f(1., 1., 1., 0.);
    var ends = span(mask);
    var reach = vec2f(255., 0.);
    for (var k = 0u; k < 16u; k++) { let alpha = texel(k).a; reach = vec2f(min(reach.x, alpha), max(reach.y, alpha)); }
    var best: Fit;
    best.error = 1e30;
    for (var n = 0; n < 4; n++) {
        var f: Fit;
        var a = vec4f();
        var b = vec4f();
        for (var turn = 0; turn < 2; turn++) {
            let near = vec4u(vec3u(round(clamp(ends.low.rgb, vec3f(), vec3f(255.)))), u32(reach.x));
            let to = vec4u(vec3u(round(clamp(ends.high.rgb, vec3f(), vec3f(255.)))), u32(reach.y));
            for (var c = 0; c < 4; c++) {
                f.low[c] = NEAR48[near[c]];
                f.high[c] = NEAR48[to[c]];
            }
            a = vec4f(f.low >> vec4u(8u));
            b = vec4f(f.high >> vec4u(8u));
            if dot(b.rgb, vec3f(1.)) >= dot(a.rgb, vec3f(1.)) { break; }
            ends = Ends(ends.high, ends.low);
        }
        let d = b.rgb - a.rgb;
        let size = max(dot(d, d), 1e-6);
        let deep = b.a - a.a;
        for (var k = 0u; k < 16u; k++) {
            let real = texel(k);
            let i = u32(round(clamp(dot(real.rgb - a.rgb, d) / size, 0., 1.) * 3.));
            let j = u32(round(clamp((real.a - a.a) / select(1., deep, deep > 0.), 0., 1.) * 3.));
            f.weights |= nibble(k, i);
            f.second |= nibble(k, j);
            f.error += miss(real, vec4f(mix(a.rgb, b.rgb, fourth(i)), mix(a.a, b.a, fourth(j))));
        }
        if f.error < best.error { best = f; }
        ends = refit(ends, f.weights, 3u, mask);
    }
    return best;
}

/// 법선 그림처럼 성분들이 따로 변하는 불투명한 블록. 성분 `c`의 무게를 따로 둔다.
fn split(c: u32) -> Fit {
    var mask = vec4f(1., 1., 1., 0.);
    mask[c] = 0.;
    var ends = span(mask);
    var reach = vec2f(255., 0.);
    for (var k = 0u; k < 16u; k++) { let real = texel(k); reach = vec2f(min(reach.x, real[c]), max(reach.y, real[c])); }
    var best: Fit;
    best.error = 1e30;
    for (var n = 0; n < 4; n++) {
        var f: Fit;
        var a = clamp(ends.low, vec4f(), vec4f(255.));
        var b = clamp(ends.high, vec4f(), vec4f(255.));
        a[c] = reach.x;
        b[c] = reach.y;
        let flip = dot(b.rgb, vec3f(1.)) < dot(a.rgb, vec3f(1.));
        if flip {
            let old = a;
            a = b;
            b = old;
        }
        for (var i = 0; i < 3; i++) {
            f.low[i] = NEAR160[u32(round(a[i]))];
            f.high[i] = NEAR160[u32(round(b[i]))];
        }
        a = vec4f(vec3f(f.low.rgb >> vec3u(8u)), 255.);
        b = vec4f(vec3f(f.high.rgb >> vec3u(8u)), 255.);
        // 반올림으로 순서가 뒤집히면 푸는 쪽이 다른 규칙으로 읽는다.
        if dot(b.rgb, vec3f(1.)) < dot(a.rgb, vec3f(1.)) { break; }
        let d = (b - a) * mask;
        let size = max(dot(d, d), 1e-6);
        let deep = b[c] - a[c];
        for (var k = 0u; k < 16u; k++) {
            let real = texel(k);
            let i = u32(round(clamp(dot((real - a) * mask, d) / size, 0., 1.) * 3.));
            let j = u32(round(clamp((real[c] - a[c]) / select(1., deep, deep != 0.), 0., 1.) * 3.));
            f.weights |= nibble(k, i);
            f.second |= nibble(k, j);
            var made = mix(a, b, fourth(i));
            made[c] = mix(a[c], b[c], fourth(j));
            f.error += miss(real, made);
        }
        if f.error < best.error { best = f; }
        if flip { ends = Ends(ends.high, ends.low); }
        ends = refit(ends, f.weights, 3u, mask);
    }
    return best;
}

/// 값 다섯을 3진수와 `count`비트로. 값은 (3진수 << count | 비트)다.
fn trits(given: array<u32, 5>, count: u32, used: u32) {
    var v = given;
    let m = (1u << count) - 1u;
    let t = TRITS[(v[0] >> count) + 3u * (v[1] >> count) + 9u * (v[2] >> count) + 27u * (v[3] >> count) + 81u * (v[4] >> count)];
    // 뒤의 값이 없으면 그 자리의 비트도 없다. 없는 값은 0이라 뒤쪽 비트가 0이다.
    let sizes = 0x12122u;
    var near = 0u;
    for (var k = 0u; k < used; k++) {
        put(v[k] & m, count);
        let size = (sizes >> (k * 4u)) & 3u;
        put((t >> near) & ((1u << size) - 1u), size);
        near += size;
    }
}

/// 값 셋을 5진수와 `count`비트로.
fn quints(given: array<u32, 3>, count: u32, used: u32) {
    var v = given;
    let m = (1u << count) - 1u;
    let q = QUINTS[(v[0] >> count) + 5u * (v[1] >> count) + 25u * (v[2] >> count)];
    put(v[0] & m, count);
    put(q & 7u, 3u);
    if used == 3u {
        put(v[1] & m, count);
        put((q >> 3u) & 3u, 2u);
        put(v[2] & m, count);
        put(q >> 5u, 2u);
    }
}

/// 무게는 블록의 끝에서부터 거꾸로 쓴다.
fn reversed(weights: vec4u) {
    bits |= reverseBits(weights.wzyx);
}

fn restart() -> vec4u {
    let old = bits;
    bits = vec4u();
    at = 0u;
    return old;
}

fn write_together(f: Fit, opaque: bool) {
    _ = restart();
    if opaque {
        for (var k = 0u; k < 16u; k += 5u) {
            var v: array<u32, 5>;
            let used = min(16u - k, 5u);
            for (var n = 0u; n < used; n++) {
                let i = read(f.weights, k + n);
                let half = min(i, 11u - i);
                v[n] = ((half % 3u) << 2u) | ((half / 3u) << 1u) | u32(i > 5u);
            }
            trits(v, 2u, used);
        }
    } else {
        for (var k = 0u; k < 16u; k += 3u) {
            var v: array<u32, 3>;
            let used = min(16u - k, 3u);
            for (var n = 0u; n < used; n++) {
                let i = read(f.weights, k + n);
                v[n] = (min(i, 9u - i) << 1u) | u32(i > 4u);
            }
            quints(v, 1u, used);
        }
    }
    let weights = restart();
    put(select(0x241u, 0x251u, opaque), 13u);
    put(select(12u, 8u, opaque), 4u);
    for (var c = 0; c < select(4, 3, opaque); c++) {
        put(f.low[c], select(7u, 8u, opaque));
        put(f.high[c], select(7u, 8u, opaque));
    }
    reversed(weights);
}

/// 무게가 둘인 블록의 무게.
fn pairs(f: Fit) -> vec4u {
    _ = restart();
    for (var k = 0u; k < 16u; k++) {
        put(read(f.weights, k), 2u);
        put(read(f.second, k), 2u);
    }
    return restart();
}

fn write_apart(f: Fit) {
    let weights = pairs(f);
    put(0x442u, 13u);
    put(12u, 4u);
    trits(array(f.low.x & 255u, f.high.x & 255u, f.low.y & 255u, f.high.y & 255u, f.low.z & 255u), 4u, 5u);
    trits(array(f.high.z & 255u, f.low.w & 255u, f.high.w & 255u, 0u, 0u), 4u, 3u);
    // 따로 가는 성분은 알파다.
    at = 62u;
    put(3u, 2u);
    reversed(weights);
}

fn write_split(f: Fit, c: u32) {
    let weights = pairs(f);
    put(0x442u, 13u);
    put(8u, 4u);
    quints(array(f.low.x & 255u, f.high.x & 255u, f.low.y & 255u), 5u, 3u);
    quints(array(f.high.y & 255u, f.low.z & 255u, f.high.z & 255u), 5u, 3u);
    at = 62u;
    put(c, 2u);
    reversed(weights);
}

@compute @workgroup_size(8, 8) fn encode(@builtin(global_invocation_id) id: vec3u) {
    let across = (level.size + 3u) / 4u;
    if any(id.xy >= across) { return; }
    corner = id.xy * 4u;
    var low = vec4f(255.);
    var high = vec4f();
    for (var k = 0u; k < 16u; k++) {
        let real = texel(k);
        low = min(low, real);
        high = max(high, real);
    }
    let to = level.start + id.y * level.stride + id.x;
    if all(low == high) {
        // 한 색이면 그 색을 그대로 적는다.
        let c = vec4u(low) * 257u;
        blocks[to] = vec4u(0xfffffdfcu, 0xffffffffu, c.r | (c.g << 16u), c.b | (c.a << 16u));
        return;
    }
    let opaque = low.a == 255.;
    let one = together(opaque);
    if low.a < high.a {
        let two = apart();
        if two.error < one.error {
            write_apart(two);
            blocks[to] = bits;
            return;
        }
    }
    if opaque && one.error > ROUGH {
        // 한 줄의 무게로는 거친 블록만 성분을 갈라 본다.
        var best = one;
        var c = 3u;
        for (var k = 0u; k < 3u; k++) {
            let two = split(k);
            if two.error < best.error {
                best = two;
                c = k;
            }
        }
        if c < 3u {
            write_split(best, c);
            blocks[to] = bits;
            return;
        }
    }
    write_together(one, opaque);
    blocks[to] = bits;
}
