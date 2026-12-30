// 물체의 꼭짓점 몇십 개를 점으로 그려 한 화소에 고르게 더한다(mirror.rs). 색의 평균과 밝기 제곱의 평균이 남는다.
@group(0) @binding(0) var skin: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;

struct V {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) colour: vec4f,
};

// `who`에는 화소의 자리 12비트, 정점색과 그림을 쓰는지 한 비트씩, 점의 수가 차례로 들어 있다.
@vertex fn vertex(@builtin(instance_index) who: u32, @location(0) uv: vec2f, @location(1) own: vec3f) -> V {
    let slot = who & 4095u;
    var colour = select(vec3f(1.), own, (who & 4096u) != 0u);
    // 가장 작은 밉은 그림 전체의 평균이다. 밉이 없으면 그 자리의 색이다.
    if (who & 8192u) != 0u { colour *= textureSampleLevel(skin, smp, fract(uv), 99.).rgb; }
    let level = dot(colour, vec3f(.2126, .7152, .0722));
    let at = (vec2f(vec2u(slot % 64u, slot / 64u)) + .5) / 64. * 2. - 1.;
    return V(vec4f(at.x, -at.y, 0., 1.), vec4f(colour, level * level) / f32(who >> 14u));
}

@fragment fn dye(v: V) -> @location(0) vec4f {
    return v.colour;
}
