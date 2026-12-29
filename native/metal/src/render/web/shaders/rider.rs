//! 뼈대로 움직이는 사람의 셰이더. 웹에는 없고 three.js의 원문에 붙인다.
//!
//! 인스턴스마다 `poseTexture`의 한 줄을 읽는다. 앞쪽은 뼈마다 행렬의 세 행이고, 그 뒤는 색 구역마다
//! 색과 거칠기의 배율, 다음은 윗옷 끝단의 높이와 옷감, 마지막은 객실 등 아래의 자리다. 배치는 `seoul-port`의 `scene/passengers/rig.rs`와 같아야 한다.
use super::program::{LIBRARY, Source};

/// 뼈의 수. 색 구역은 `BONES * 3`번째 칸부터다.
pub const BONES: usize = 23;
/// 옷의 모양을 적은 칸: 윗옷 끝단의 높이, 윗옷과 하의의 옷감, 무늬(윗옷 + 8 × 안옷).
const WEAR: usize = BONES * 3 + 8;

/// 객실 등 아래의 자리: 차 안에 있는 정도, 차 가운데에서 옆으로 간 거리, 차 안에서 향한 쪽, 전등의 세기.
const LAMPS: usize = WEAR + 1;
/// 밤의 지상 승강장에서 지붕 밑 등이 주는 빛: 등을 향한 방향(길이가 세기)과 이 등이 맡는 몫.
const GLOW: usize = LAMPS + 1;

const INPUTS: &str = "attribute vec4 riderBones;
attribute vec3 riderWeights;
uniform sampler2D poseTexture;
";
/// 뼈 셋의 행렬을 무게로 섞는다. `riderBones.w`는 색 구역이다.
const BLEND: &str = "ivec3 riderAt = ivec3( riderBones.xyz + 0.5 ) * 3;
\tvec4 riderX = riderWeights.x * texelFetch( poseTexture, ivec2( riderAt.x, gl_InstanceID ), 0 )
\t\t+ riderWeights.y * texelFetch( poseTexture, ivec2( riderAt.y, gl_InstanceID ), 0 )
\t\t+ riderWeights.z * texelFetch( poseTexture, ivec2( riderAt.z, gl_InstanceID ), 0 );
\tvec4 riderY = riderWeights.x * texelFetch( poseTexture, ivec2( riderAt.x + 1, gl_InstanceID ), 0 )
\t\t+ riderWeights.y * texelFetch( poseTexture, ivec2( riderAt.y + 1, gl_InstanceID ), 0 )
\t\t+ riderWeights.z * texelFetch( poseTexture, ivec2( riderAt.z + 1, gl_InstanceID ), 0 );
\tvec4 riderZ = riderWeights.x * texelFetch( poseTexture, ivec2( riderAt.x + 2, gl_InstanceID ), 0 )
\t\t+ riderWeights.y * texelFetch( poseTexture, ivec2( riderAt.y + 2, gl_InstanceID ), 0 )
\t\t+ riderWeights.z * texelFetch( poseTexture, ivec2( riderAt.z + 2, gl_InstanceID ), 0 );
";
/// 살갗과 눈의 정점마다 적은 것: 구석진 정도(1이 트인 곳), 젖은 정도, 빛이 비치는 얇은 정도,
/// 머리카락에 덮인 정도. 머리카락은 첫째 뒤에 결의 방향을 적는다.
const MARK: &str = "attribute vec4 riderMark;
varying vec4 vRiderMark;
varying vec3 vRiderRest;
varying vec3 vRiderHair;
";
const MOVE: &str = "#include <begin_vertex>
\tvec4 riderRest = vec4( transformed, 1.0 );
\t// 윗옷 끝단보다 위에 있는 하의는 몸의 가운데로 들여 천을 뚫고 나오지 않게 한다. 앞여밈처럼
\t// 겹친 천은 법선이 제각각이라 법선을 따라 들이면 오히려 튀어나온다.
\tif ( riderBones.w > 4.5 && riderBones.w < 5.5 ) {
\t\tfloat riderHem = texelFetch( poseTexture, ivec2( 77, gl_InstanceID ), 0 ).x;
\t\triderRest.xz *= 1.0 - 0.15 * smoothstep( riderHem - 0.012, riderHem + 0.03, position.y ) - 0.13 * smoothstep( riderHem + 0.02, riderHem + 0.09, position.y );
\t\t// 퍼지는 치마는 윗옷 끝단에서 윗옷의 폭 안에 있다가 그 아래에서 퍼진다. 긴 외투는 치마를 끝까지 누른다.
\t\tfloat riderLoose = length( position.xz / vec2( 0.160, 0.113 + 0.07 * max( 0.9 - position.y, 0.0 ) ) );
\t\tfloat riderFrom = riderHem - 0.16 + 0.11 * smoothstep( 0.60, 0.75, riderHem );
\t\triderRest.xz *= mix( 1.0, min( 1.0, 1.0 / max( riderLoose, 0.001 ) ), smoothstep( riderFrom, riderHem - 0.005, position.y ) );
\t\t// 앉으면 무릎이 천을 당겨 밑단이 올라가고 양말이 보인다. 4 cm는 어림이다. 뼈 15와 19가 허벅지다.
\t\tfloat riderLying = 1.0 - clamp( texelFetch( poseTexture, ivec2( position.x > 0.0 ? 46 : 58, gl_InstanceID ), 0 ).y, 0.0, 1.0 );
\t\triderRest.y += 0.040 * riderLying * ( 1.0 - smoothstep( 0.14, 0.42, position.y ) );
\t}
\t// 앉은 사람의 긴 외투 앞자락은 허벅지에 내려앉고 다리 사이로 처진다. 서 있을 때의 둥근 모양 그대로면
\t// 떠서 안감이 들여다보인다. `rig.rs`의 `drape`와 같은 식이고, 구역 0은 안감이다. 소매와 손은 뺀다.
\tfloat riderCoat = fract( texelFetch( poseTexture, ivec2( 77, gl_InstanceID ), 0 ).y + 0.1 );
\tif ( riderCoat > 0.3 && ( riderBones.w < 0.5 || abs( riderBones.w - 3.0 ) < 0.5 ) && position.y > 0.45 && position.y < 0.87 ) {
\t\tfloat riderUpright = texelFetch( poseTexture, ivec2( position.x > 0.0 ? 46 : 58, gl_InstanceID ), 0 ).y;
\t\tfloat riderWay = smoothstep( 0.0, 1.0, ( 0.8 - riderUpright ) / 0.6 ) * smoothstep( 0.0, 1.0, ( 0.87 - position.y ) / 0.12 ) * smoothstep( 0.0, 1.0, ( 0.215 - abs( position.x ) ) / 0.03 );
\t\tfloat riderAside = ( abs( position.x ) - 0.090 ) / 0.112;
\t\tfloat riderLap = 0.006 + ( riderBones.w < 0.5 ? 0.096 : 0.102 ) * sqrt( max( 1.0 - riderAside * riderAside, 0.10 ) );
\t\triderRest.z -= 0.72 * riderWay * max( riderRest.z - riderLap, 0.0 );
\t}
\ttransformed = vec3( dot( riderX, riderRest ), dot( riderY, riderRest ), dot( riderZ, riderRest ) );
\t// 두 뼈를 섞으면 굽힌 무릎과 팔꿈치의 바깥쪽이 관절로 끌려 들어가 모서리가 잘린다. 끌려간 만큼 되민다.
\t// 뼈 16과 20은 정강이, 7과 12는 아래팔이다. 번호와 관절의 자리는 `rig.rs`의 것이다.
\tint riderHinge = 0;
\tfor ( int i = 0; i < 3; i ++ ) {
\t\tint riderBone = int( riderBones[ i ] + 0.5 );
\t\tif ( riderBone == 16 || riderBone == 20 || riderBone == 7 || riderBone == 12 ) riderHinge = riderBone;
\t}
\tvec4 riderJoint = riderHinge > 14 ? vec4( 0.092, 0.491, 0.012, 1.0 ) : vec4( 0.2178, 1.083, -0.010, 1.0 );
\tif ( riderHinge == 20 || riderHinge == 12 ) riderJoint.x = - riderJoint.x;
\tif ( riderHinge > 0 && abs( position.y - riderJoint.y ) < 0.12 ) {
\t\tint riderLow = riderHinge * 3;
\t\tvec3 riderOver = vec3( texelFetch( poseTexture, ivec2( riderLow - 3, gl_InstanceID ), 0 ).y, texelFetch( poseTexture, ivec2( riderLow - 2, gl_InstanceID ), 0 ).y, texelFetch( poseTexture, ivec2( riderLow - 1, gl_InstanceID ), 0 ).y );
\t\tvec3 riderUnder = vec3( texelFetch( poseTexture, ivec2( riderLow, gl_InstanceID ), 0 ).y, texelFetch( poseTexture, ivec2( riderLow + 1, gl_InstanceID ), 0 ).y, texelFetch( poseTexture, ivec2( riderLow + 2, gl_InstanceID ), 0 ).y );
\t\tfloat riderPinch = clamp( 2.0 * length( vec3( riderX.y, riderY.y, riderZ.y ) ) / ( length( riderOver ) + length( riderUnder ) ), 0.6, 1.0 );
\t\tvec3 riderAxis = vec3( dot( riderX, riderJoint ), dot( riderY, riderJoint ), dot( riderZ, riderJoint ) );
\t\tvec3 riderAway = transformed - riderAxis;
\t\tvec3 riderBend = riderUnder - riderOver;
\t\t// 굽는 축을 따라서는 줄지 않았다.
\t\tvec3 riderPin = cross( riderOver, riderUnder );
\t\triderAway -= riderPin * dot( riderAway, riderPin ) / max( dot( riderPin, riderPin ), 1e-6 );
\t\tfloat riderFore = dot( riderAway, riderBend ) / max( length( riderAway ) * length( riderBend ), 1e-6 );
\t\ttransformed += riderAway * 0.6 * ( 1.0 / riderPinch - 1.0 ) * smoothstep( - 0.1, 0.9, riderFore );
\t}
";

/// 한 번만 나오는 자리를 바꾼다. 원문이 달라지면 조용히 지나가지 않고 멈춘다.
fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "셰이더 원문에서 찾을 수 없음: {from}");
    text.replacen(from, to, 1)
}

/// 등 하나의 빛을 받는 식에서 바꾸는 두 줄.
const SPECULAR: &str = "reflectedLight.directSpecular += irradiance * specularBRDF * material.multiScatteringCompensation;";
const DIFFUSE: &str = "reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );";

/// 객실 등. 천장의 두 줄 관은 역이든 굴이든 같은 밝기로 켜져 있다. 벽과 의자의 원문(`rail-v3-body`)이
/// 쓰는 두 줄의 자리(가운데에서 0.57 m, 바닥에서 2.105 m)와 거리에 따라 주는 식, 벽에서 되튄 빛의 몫,
/// 바깥의 빛이 들어오는 몫을 그대로 따라 사람과 객실의 밝기가 함께 간다. 세기는 의자 천의 `lumen`에 맞춘 어림이다.
const LAMP: &str = "varying vec3 vRiderCar;
flat varying vec4 vRiderAcross;
flat varying vec4 vRiderGlow;
const vec3 riderTube = vec3( 1.0, 0.962, 0.923 ) * 3.14159 * 0.9;
vec3 riderUp() {
\treturn normalize( ( viewMatrix * vec4( 0.0, 1.0, 0.0, 0.0 ) ).xyz );
}
#include <common>";
/// 역의 등, 전조등, 객실 가운데의 점광은 차체에 막힌다. 해는 그림자 지도가 지붕에서 막는다.
const TUBES: &str = "reflectedLight.directDiffuse *= ( 1.0 - vRiderCar.z ) * ( 1.0 - vRiderGlow.w );
\treflectedLight.directSpecular *= ( 1.0 - vRiderCar.z ) * ( 1.0 - vRiderGlow.w );
\tfloat riderShine = length( vRiderGlow.xyz );
\tif ( riderShine > 0.0 ) {
\t\tdirectLight.direction = vRiderGlow.xyz / riderShine;
\t\tdirectLight.color = vec3( 1.0, 0.98, 0.95 ) * ( riderShine * ( 1.0 - vRiderCar.z ) );
\t\tdirectLight.visible = true;
\t\tRE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
\t}
\tif ( vRiderCar.z > 0.0 ) {
\t\tfor ( int i = 0; i < 2; i ++ ) {
\t\t\tvec3 riderWay = vRiderAcross.xyz * ( ( i == 0 ? 0.57 : - 0.57 ) - vRiderCar.x ) + riderUp() * ( 2.105 - vRiderCar.y );
\t\t\tfloat riderFar = dot( riderWay, riderWay );
\t\t\tdirectLight.direction = riderWay / sqrt( max( riderFar, 1e-4 ) );
\t\t\tdirectLight.color = riderTube * ( vRiderCar.z * vRiderAcross.w * 0.51 / ( 1.0 + 0.19 * riderFar ) );
\t\t\tdirectLight.visible = true;
\t\t\tRE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
\t\t}
\t}
";
/// 벽과 천장에서 되튄 빛. 위에서 오므로 아래를 보는 면은 덜 받는다.
const FILL: &str = "#if defined( RE_IndirectDiffuse )
\tvec3 riderFill = riderTube * ( 0.486 * vRiderAcross.w * ( 1.0 - 0.29 * smoothstep( 0.0, 0.96, - dot( geometryNormal, riderUp() ) ) ) );
\t// 바닥과 지붕에서 되튄 몫은 어림이다.
\tirradiance += 0.5 * length( vRiderGlow.xyz );
\tirradiance = mix( irradiance, irradiance * 0.3 + riderFill, vRiderCar.z );
\tiblIrradiance *= 1.0 - 0.7 * vRiderCar.z;
\tradiance = mix( radiance, radiance * 0.3 + riderFill * RECIPROCAL_PI, vRiderCar.z );
#endif
#include <lights_fragment_end>";
/// 차 밖에서 옷이 새까맣게 뭉개지지 않게 하는 조도의 하한. 거리에서는 두지 않는다.
/// 해가 지면 길과 살갗은 어두워지는데 옷만 낮처럼 밝게 남았다. 거리 사람은 등의 세기가 -1이다(`Lamps::STREET`).
const FLOOR: &str = "#if defined( RE_IndirectDiffuse )
\tirradiance = max( irradiance, vec3( 2.4 * ( 0.75 + 0.25 * dot( geometryNormal, riderUp() ) ) ) * ( 1.0 - vRiderCar.z ) * ( 1.0 - vRiderGlow.w ) * step( - 0.5, vRiderAcross.w ) );
#endif
";
/// 사람의 겉은 모두 이것을 거쳐 객실 등을 받는다.
fn lamplit(fragment: &str) -> String {
    let lights = &LIBRARY.chunks["lights_fragment_begin"];
    let sun = "#if ( NUM_SUN_LIGHTS > 0 ) && defined( RE_Direct )";
    let lights = swap(lights, sun, &format!("{TUBES}{sun}"));
    let text = swap(fragment, "#include <common>", LAMP);
    let text = swap(&text, "#include <lights_fragment_begin>", &lights);
    swap(&text, "#include <lights_fragment_end>", FILL)
}

/// `web_skin`을 켰을 때 색마다 명암 경계를 넘어 번지는 폭. 굽은 정도를 곱하기 전의 값이고 어림이다.
/// 붉은빛은 살 속에서 가장 멀리 가고 푸른빛은 거의 들어간 자리에서 나온다.
const WIDE: [f64; 3] = [0.46, 0.17, 0.08];
/// 색마다 살결의 잔 요철이 남는 몫. 붉은빛까지 매끈하면 밀랍 같고, 모두 또렷하면 찰흙 같다. 어림이다.
const PORES: [f64; 3] = [0.15, 0.28, 0.38];
/// 얇은 곳을 지나 뒤로 나오는 몫. 피를 지나므로 붉다. 어림이다.
const THROUGH: [f64; 3] = [0.55, 0.12, 0.06];
/// 뒤로 새는 만큼 얇은 곳의 앞빛에서 빼는 몫. 색을 따로 빼면 앞에서 본 귀가 푸르게 뜬다.
const SPENT: f64 = 0.14;
/// 콧방울의 얇은 정도. 귀의 끝이 1이다.
const WING: f64 = 0.35;
/// 짙은 살갗에서 번지는 폭에 곱하는 값. 겉의 색소가 살 속에서 돌아 나오는 빛을 막는다. 어림이다.
const DARK: f64 = 0.75;
/// 위의 값을 셰이더의 상수로 적는다.
fn numbers() -> String {
    let three = |v: [f64; 3]| format!("vec3( {:?}, {:?}, {:?} )", v[0], v[1], v[2]);
    format!(
        "uniform float web_skin;\nfloat riderThin;\nconst vec3 riderWide = {};\nconst vec3 riderPores = {};\nconst vec3 riderThrough = {};\nconst float riderSpent = {SPENT:?};\nconst float riderWing = {WING:?};\nconst float riderDark = {DARK:?};\n",
        three(WIDE), three(PORES), three(THROUGH)
    )
}

/// 살갗. 빛이 살 속에서 번지는 거리는 붉은빛이 가장 길다. 그래서 명암 경계가 붉고 부드럽게 넘어간다.
/// 번지는 폭은 굽은 정도에 따라 코끝과 귀에서 넓고 이마와 볼에서 좁다. 파장별 비율은 어림이다.
const SKIN: Skin = Skin {
    globals: "uniform vec3 mean;
vec3 riderSmooth;
vec3 riderBleed;
",
    color: "\t// 그림은 결과 붉은 기만 주고, 밝기와 색은 사람마다의 살색이 정한다.
\tvec3 riderGrain = diffuseColor.rgb / mean;
\tdiffuseColor.rgb = vColor.rgb * mix( vec3( dot( riderGrain, vec3( 0.333333 ) ) ), riderGrain, 0.8 );
\tdiffuseColor.rgb = mix( diffuseColor.rgb, vRiderHair * mix( 2.2, 1.2, smoothstep( 0.03, 0.20, dot( vRiderHair, vec3( 0.333333 ) ) ) ), 0.9 * vRiderMark.w );
",
    surface: "\t// 이마와 콧등은 볼보다 기름지다. 머리의 관절은 높이 1.5 m에 있다.
\tvec3 riderFace = vRiderRest - vec3( 0.0, 1.5, 0.0 );
\tfloat riderFront = smoothstep( 0.055, 0.09, riderFace.z );
\tfloat riderOil = riderFront * exp( - pow2( riderFace.x / 0.034 ) ) * smoothstep( 0.03, 0.075, riderFace.y );
\triderOil = max( riderOil, 0.9 * smoothstep( 0.098, 0.118, riderFace.z ) * exp( - pow2( riderFace.x / 0.014 ) ) * smoothstep( 0.0, 0.03, riderFace.y ) );
\troughnessFactor = mix( 0.62, 0.48, riderOil ) * mix( 1.0, vRiderRough, 0.5 );
\troughnessFactor = mix( roughnessFactor, 0.16, vRiderMark.y );
\triderSmooth = nonPerturbedNormal;
\tfloat riderCurve = length( fwidth( nonPerturbedNormal ) ) / max( length( fwidth( vViewPosition ) ), 1e-5 );
\triderBleed = vec3( 0.42, 0.17, 0.10 ) * clamp( 0.35 + riderCurve * 0.012, 0.35, 1.0 );
\triderThin = 0.0;
\tif ( web_skin > 0.0 ) {
\t\t// 머리카락에 덮인 살에는 빛이 번질 만큼 들지 않는다.
\t\tfloat riderBare = 1.0 - vRiderMark.w;
\t\triderBleed = riderWide * clamp( 0.35 + riderCurve * 0.012, 0.35, 1.0 ) * mix( riderDark, 1.0, smoothstep( 0.04, 0.35, diffuseColor.r ) ) * riderBare;
\t\t// 콧방울은 가운데에서 12~18 mm, 머리의 관절에서 35~60 mm 위에 있다.
\t\tfloat riderAside = abs( riderFace.x );
\t\tfloat riderNose = smoothstep( 0.008, 0.013, riderAside ) * ( 1.0 - smoothstep( 0.019, 0.024, riderAside ) ) * smoothstep( 0.034, 0.040, riderFace.y ) * ( 1.0 - smoothstep( 0.058, 0.066, riderFace.y ) ) * smoothstep( 0.088, 0.093, riderFace.z );
\t\triderThin = max( saturate( vRiderMark.z ), riderWing * riderNose ) * riderBare;
\t}
",
    diffuse: "vec3 riderSpread = ( vec3( dot( riderSmooth, directLight.direction ) ) + riderBleed ) / ( ( 1.0 + riderBleed ) * ( 1.0 + riderBleed ) );
\tfloat riderBehind = pow2( saturate( dot( geometryViewDir, - normalize( directLight.direction + 0.35 * riderSmooth ) ) ) );
\tvec3 riderLight;
\tif ( web_skin > 0.0 ) {
\t\triderLight = mix( clamp( riderSpread, 0.0, 1.0 ), vec3( dotNL ), riderPores ) * ( 1.0 - riderSpent * riderThin ) * mix( 1.0, vRiderMark.x, 0.6 );
\t\t// 뒤에서 드는 빛만 비친다. 1.69는 모든 쪽에서 드는 빛의 합을 1로 맞춘다.
\t\triderLight += riderThin * riderThrough * riderBehind * saturate( 0.3 - dot( riderSmooth, directLight.direction ) ) / 1.69;
\t} else {
\t\triderLight = mix( clamp( riderSpread, 0.0, 1.0 ), vec3( dotNL ), 0.25 ) * mix( 1.0, vRiderMark.x, 0.6 );
\t\triderLight += vRiderMark.z * riderBehind * vec3( 0.55, 0.12, 0.06 );
\t}
\treflectedLight.directDiffuse += directLight.color * riderLight * diffuseBRDF * ( 1.0 - F );",
    specular: "reflectedLight.directSpecular += irradiance * specularBRDF * 0.75 * mix( 1.0, vRiderMark.x, 0.8 );",
    after: "\t// 구석에서는 둘레의 살에 튄 붉은빛이 남는다.
\treflectedLight.indirectDiffuse *= pow( vec3( max( vRiderMark.x, 0.02 ) ), vec3( 0.72, 1.0, 1.1 ) );
\treflectedLight.indirectSpecular *= 0.75 * vRiderMark.x;
",
};
/// 눈. 법선은 각막의 것이라 등과 창이 또렷하게 비친다. 홍채는 그 안쪽에 있어 빛을 넓게 받는다.
const EYE: Skin = Skin {
    globals: "",
    color: "\t// 붉은 갈색 홍채를 짙은 갈색으로 바꾼다.
\tfloat riderIris = smoothstep( 0.02, 0.12, diffuseColor.r - 1.6 * diffuseColor.b );
\tvec3 riderBrown = dot( diffuseColor.rgb, vec3( 0.4, 0.4, 0.2 ) ) * vec3( 1.90, 1.08, 0.64 );
\tdiffuseColor.rgb = mix( diffuseColor.rgb * vec3( 0.80, 0.77, 0.75 ), riderBrown, riderIris );
",
    surface: "\troughnessFactor = 0.09;
",
    diffuse: "float riderDeep = saturate( ( dot( geometryNormal, directLight.direction ) + 0.35 ) / 1.35 );
\treflectedLight.directDiffuse += directLight.color * riderDeep * diffuseBRDF * vRiderMark.x;",
    specular: "reflectedLight.directSpecular += irradiance * specularBRDF * smoothstep( 0.08, 0.42, vRiderMark.x );",
    after: "\t// 눈꺼풀과 속눈썹의 그늘.
\treflectedLight.indirectDiffuse *= pow( vec3( max( vRiderMark.x, 0.02 ) ), vec3( 0.85, 1.0, 1.05 ) );
\treflectedLight.indirectSpecular *= 1.3 * smoothstep( 0.05, 0.50, vRiderMark.x );
",
};
/// 머리카락. 결을 따라 놓인 원기둥의 반사라 하이라이트가 결을 가로지르는 띠가 된다. 겉에서 바로
/// 튄 것은 빛의 색이고, 한 올을 지나 나온 것은 머리색이며 뿌리 쪽으로 밀린다. 세기는 어림이다.
const HAIR: Skin = Skin {
    globals: "uniform vec3 mean;
vec3 riderStrand;
vec3 riderShade;
float riderLock;
float riderLobe( vec3 t, vec3 h, float power ) {
\tfloat along = dot( t, h );
\treturn smoothstep( - 1.0, 0.0, along ) * pow( max( 1.0 - along * along, 0.0 ), 0.5 * power );
}
",
    color: "\triderLock = clamp( dot( diffuseColor.rgb, vec3( 0.333333 ) ) / dot( mean, vec3( 0.333333 ) ), 0.0, 2.5 );
\triderShade = vColor.rgb;
\t// 검은 머리는 올 사이에서 여러 번 튄 빛 때문에 한 올의 색보다 밝다. 객실 사진의 검은 머리(sRGB
\t// 가운데값 19~55)에 맞춘 어림이다. 흰머리는 한 올의 색이 이미 밝다.
\tfloat riderMany = mix( 2.1, 1.0, smoothstep( 0.03, 0.20, dot( riderShade, vec3( 0.333333 ) ) ) );
\t// 밝은 올은 서로의 그늘을 메워 결의 명암이 검은 머리보다 옅다.
\triderLock = mix( riderLock, 1.0, 0.45 * smoothstep( 0.03, 0.30, dot( riderShade, vec3( 0.333333 ) ) ) );
\tdiffuseColor.rgb = riderShade * riderMany * mix( 1.0, riderLock, 0.65 );
\t// 먼 단계의 그림은 가는 올이 옅어진다. 옅어진 만큼 되돌려 멀리서도 숱이 줄지 않게 한다.
\tvec2 riderTexel = fwidth( vMapUv ) * vec2( textureSize( map, 0 ) );
\tdiffuseColor.a = saturate( diffuseColor.a * ( 1.0 + 0.22 * max( 0.0, log2( max( riderTexel.x, riderTexel.y ) ) ) ) );
",
    surface: "\troughnessFactor = 0.68 * mix( 1.0, vRiderRough, 0.5 );
\triderStrand = vRiderMark.yzw - normal * dot( normal, vRiderMark.yzw );
\triderStrand /= max( length( riderStrand ), 1e-6 );
\t// 넓은 판에서도 올마다 조금씩 다른 쪽으로 튕긴다.
\tnormal = normalize( normal + cross( normal, riderStrand ) * clamp( ( riderLock - 1.0 ) * 0.30, - 0.35, 0.35 ) );
",
    diffuse: "float riderSide = sqrt( max( 1.0 - pow2( dot( riderStrand, directLight.direction ) ), 0.0 ) );
\tfloat riderFacing = saturate( ( dot( geometryNormal, directLight.direction ) + 0.3 ) / 1.3 );
\treflectedLight.directDiffuse += directLight.color * riderFacing * mix( 1.0, riderSide, 0.6 ) * diffuseBRDF * vRiderMark.x;",
    specular: "float riderSlip = ( riderLock - 1.0 ) * 0.16;
\tvec3 riderHalf = normalize( directLight.direction + geometryViewDir );
\tfloat riderFirst = riderLobe( normalize( riderStrand + ( riderSlip - 0.08 ) * geometryNormal ), riderHalf, 36.0 );
\tfloat riderSecond = riderLobe( normalize( riderStrand + ( riderSlip + 0.10 ) * geometryNormal ), riderHalf, 11.0 );
\treflectedLight.directSpecular += irradiance * vRiderMark.x * ( 0.011 * riderFirst + 0.26 * riderSecond * riderShade + 0.0025 * riderSecond ) * riderLock;",
    after: "\treflectedLight.indirectDiffuse *= vRiderMark.x;
\treflectedLight.indirectSpecular *= vRiderMark.x * mix( 0.12, 0.78, saturate( 0.5 * riderLock ) );
",
};

/// 사람의 겉에서 three.js의 식과 다른 것.
struct Skin {
    globals: &'static str,
    color: &'static str,
    surface: &'static str,
    diffuse: &'static str,
    specular: &'static str,
    after: &'static str,
}
impl Skin {
    fn fragment(&self, plain: &str) -> String {
        let lights = &LIBRARY.chunks["lights_physical_pars_fragment"];
        let lights = swap(&swap(lights, SPECULAR, self.specular), DIFFUSE, self.diffuse);
        let steps = [
            ("#include <common>", format!("varying float vRiderRough;\nvarying vec4 vRiderMark;\nvarying vec3 vRiderRest;\nvarying vec3 vRiderHair;\n{}#include <common>", self.globals)),
            ("#include <lights_physical_pars_fragment>", lights),
            ("#include <color_fragment>", self.color.into()),
            ("#include <normal_fragment_maps>", format!("#include <normal_fragment_maps>\n{}", self.surface)),
            ("#include <aomap_fragment>", format!("#include <aomap_fragment>\n{}", self.after)),
        ];
        steps.iter().fold(plain.to_string(), |text, (from, to)| swap(&text, from, to))
    }
}

/// 옷감. 올의 크기는 화면의 한 칸보다 작아지면 흐려 없앤다. 종류의 번호는 `look.rs`의 `Fabric`과 같다.
const FABRIC: &str = "varying vec3 vRiderRest;
varying vec3 vRiderOut;
flat varying int vRiderFabric;
flat varying int vRiderPart;
flat varying int vRiderPattern;
flat varying vec2 vRiderSelf;
varying float vRiderBent;
bool riderQuilted() {
\treturn vRiderFabric == 7 || vRiderFabric == 8;
}
float riderDot( vec2 p ) {
\tvec3 q = fract( vec3( p.xyx ) * vec3( 0.1031, 0.1030, 0.0973 ) );
\tq += dot( q, q.yzx + 33.33 );
\treturn fract( ( q.x + q.y ) * q.z );
}
float riderCloud( vec2 p ) {
\tvec2 i = floor( p ), f = fract( p );
\tf = f * f * f * ( f * ( f * 6.0 - 15.0 ) + 10.0 );
\treturn mix( mix( riderDot( i ), riderDot( i + vec2( 1.0, 0.0 ) ), f.x ), mix( riderDot( i + vec2( 0.0, 1.0 ) ), riderDot( i + vec2( 1.0, 1.0 ) ), f.x ), f.y );
}
// 한 칸이 무늬의 몇 배인지에 따라 1에서 0으로 줄어든다.
float riderSeen( vec2 p ) {
\tvec2 w = fwidth( p );
\treturn 1.0 - smoothstep( 0.15, 0.45, max( w.x, w.y ) );
}
// 높이(m)와 색의 밝기. 넓은 얼룩은 앞과 옆에서 이어지는 자리로 놓는다. 투영이 바뀌는 선에서 밝기가 끊기면 다리에
// 세로 모서리가 선 것처럼 보인다.
vec2 riderCloth( vec2 p ) {
\tvec2 wide = vec2( vRiderRest.x + 0.8 * vRiderRest.z, vRiderRest.y );
\tif ( vRiderFabric == 1 ) {
\t\t// 모직: 고르지 않은 보풀과 섞인 실.
\t\tvec2 a = p * 420.0, b = p * vec2( 900.0, 260.0 );
\t\treturn vec2( 0.00028 * riderCloud( a ) * riderSeen( a ), 1.0 + 0.30 * ( riderCloud( b ) - 0.5 ) * riderSeen( b ) + 0.05 * ( riderCloud( wide * 60.0 ) - 0.5 ) );
\t}
\tif ( vRiderFabric == 2 ) {
\t\t// 니트: 너비 4.5 mm의 코가 V자로 이어진 세로줄.
\t\tvec2 a = p / vec2( 0.0045, 0.0036 );
\t\tfloat side = abs( fract( a.x ) - 0.5 );
\t\tfloat stitch = abs( fract( a.y + 1.1 * side ) - 0.5 ) * 2.0;
\t\tfloat rib = 1.0 - pow2( 2.0 * abs( side - 0.25 ) * 2.0 );
\t\tfloat k = riderSeen( a );
\t\treturn vec2( 0.0008 * rib * ( 0.55 + 0.45 * stitch ) * k, 1.0 + 0.34 * ( rib * ( 0.6 + 0.4 * stitch ) - 0.52 ) * k );
\t}
\tif ( vRiderFabric == 3 ) {
\t\t// 데님: 비스듬한 골과 흰 씨실, 굵기가 고르지 않은 날실.
\t\tvec2 a = p / 0.0013;
\t\tfloat rib = 0.5 + 0.5 * sin( 6.2832 * ( a.x + a.y * 0.6 ) );
\t\tfloat slub = riderCloud( vec2( p.x * 700.0, p.y * 45.0 ) ) - 0.5;
\t\tfloat worn = riderCloud( wide * vec2( 14.0, 7.0 ) ) - 0.5;
\t\treturn vec2( 0.00016 * rib * riderSeen( a ), 1.0 + 0.28 * ( rib - 0.5 ) * riderSeen( a ) + 0.22 * slub * riderSeen( vec2( p.x * 700.0, p.y * 45.0 ) ) + 0.24 * worn );
\t}
\tif ( vRiderFabric == 4 || riderQuilted() ) {
\t\t// 나일론: 얇은 천이 잘게 우는 주름.
\t\tvec2 a = p * vec2( 88.0, 26.0 ) + vRiderSelf;
\t\treturn vec2( ( vRiderFabric == 4 ? 0.0011 : 0.0005 ) * riderCloud( a + 1.6 * riderCloud( p * 30.0 ) ), 1.0 );
\t}
\tif ( vRiderFabric == 5 ) {
\t\t// 면: 가로세로로 엮은 올.
\t\tvec2 a = p / 0.0011;
\t\tfloat k = riderSeen( a );
\t\treturn vec2( 0.00010 * ( sin( 6.2832 * a.x ) * sin( 6.2832 * a.y ) ) * k, 1.0 + 0.10 * ( riderCloud( p * 500.0 ) - 0.5 ) * riderSeen( p * 500.0 ) );
\t}
\tif ( vRiderFabric == 6 ) {
\t\t// 가방: 굵은 실로 성기게 짠 나일론.
\t\tvec2 a = p / 0.0016;
\t\tfloat k = riderSeen( a );
\t\treturn vec2( 0.00016 * ( sin( 6.2832 * a.x ) * sin( 6.2832 * a.y ) ) * k, 1.0 + 0.16 * ( riderCloud( p * 640.0 ) - 0.5 ) * riderSeen( p * 640.0 ) );
\t}
\tif ( vRiderFabric == 9 ) {
\t\t// 기모 면: 겉은 가는 코가 세로로 늘어서고 색이 고르지 않게 섞인다.
\t\tvec2 a = p / vec2( 0.0016, 0.0022 );
\t\tfloat k = riderSeen( a );
\t\tfloat mixed = riderCloud( p * vec2( 900.0, 330.0 ) ) - 0.5;
\t\treturn vec2( 0.00012 * abs( sin( 3.1416 * a.x ) ) * k, 1.0 + 0.10 * ( abs( sin( 3.1416 * a.x ) ) - 0.6 ) * k + 0.20 * mixed * riderSeen( p * vec2( 900.0, 330.0 ) ) + 0.06 * ( riderCloud( wide * 45.0 ) - 0.5 ) );
\t}
\treturn vec2( 0.0, 1.0 );
}
// 어깨 끝에서 겨드랑이로 도는 솔기까지의 거리(m)와 소매인지. 옆구리와 소매의 안쪽은 자리가 겹쳐 팔뼈의 무게로 가른다.
float riderArmhole( vec3 p ) {
\treturn abs( p.x ) - 0.106 - 0.2124 * ( 1.355 - p.y ) - mix( 0.044, 0.052, smoothstep( 1.235, 1.320, p.y ) );
}
float riderSleeved( vec3 p ) {
\t// 겨드랑이에서 한쪽 재는 법에서 다른 쪽으로 서서히 옮긴다. 한 높이에서 바꾸면 줄무늬가 찢긴 것처럼 끊긴다.
\treturn step( 0.0, mix( 0.06 * ( vRiderBent - 0.78 ), riderArmhole( p ), smoothstep( 1.150, 1.230, p.y ) ) );
}
// 어깨에서 손목으로 간 거리(m). 손목이 0.53이다.
float riderDown( vec3 p ) {
\treturn 1.013 * ( 0.978 * ( 1.355 - p.y ) + 0.208 * ( abs( p.x ) - 0.160 ) );
}
// 재단한 천 위에서의 자리(m). 짜 넣은 줄은 몸판에서 가로로, 소매에서 팔을 두르며 간다. 어깨 위에서는 앞판이
// 뒤로 넘어가는 만큼 자리도 나아간다. 몸의 두께와 소매 반지름은 어림이다.
vec2 riderCut( vec3 p ) {
\tif ( riderSleeved( p ) > 0.5 ) {
\t\tfloat away = abs( p.x ) - 0.164 - 0.2124 * ( 1.355 - p.y );
\t\treturn vec2( 0.046 * atan( p.z + 0.012, away ), 1.355 - riderDown( p ) );
\t}
\tfloat over = 0.50 * smoothstep( 1.27, 1.35, p.y ) * max( 0.115 - abs( p.z + 0.016 ), 0.0 );
\tfloat round = p.z > - 0.005 ? p.x * ( 1.0 + ( 0.12 - p.z ) / 0.15 ) : 0.74 * sign( p.x ) - p.x * ( 1.0 + ( 0.12 + p.z ) / 0.15 );
\treturn vec2( round, p.y + over );
}
// 고무뜨기한 단: 골의 높이(m)와 덮는 정도. 골 사이는 5 mm다.
vec2 riderRibs( float at, float inside ) {
\tfloat a = at / 0.005;
\tfloat rib = abs( sin( 3.1416 * a ) );
\tfloat k = riderSeen( vec2( a ) );
\treturn vec2( 0.0012 * rib * k * inside, inside );
}
// 한 칸마다 되풀이되는 띠가 덮는 정도. 화면의 한 칸보다 촘촘하면 고른 색이 된다.
float riderBand( float at, float share ) {
\tfloat w = max( fwidth( at ), 1e-6 );
\tfloat band = 1.0 - smoothstep( 0.5 * ( share - w ), 0.5 * ( share + w ), abs( fract( at ) - 0.5 ) );
\treturn mix( band, share, smoothstep( 0.35, 0.8, w ) );
}
// 천에 짜 넣은 무늬: 다른 색 실이 섞인 정도. 번호는 `look.rs`의 `Pattern`과 같고, 치수는 어림이다.
float riderPattern( vec2 p ) {
\t// 줄의 간격은 옷마다 다르다.
\tif ( vRiderPattern == 1 ) return riderBand( p.y / mix( 0.020, 0.044, fract( vRiderSelf.x * 0.61 ) ), 0.36 );
\tif ( vRiderPattern == 2 ) {
\t\t// 글렌 체크: 가는 줄이 모인 자리와 빈 자리가 번갈아 온다.
\t\tvec2 wide = vec2( riderBand( p.x / 0.074, 0.46 ), riderBand( p.y / 0.086, 0.46 ) );
\t\tvec2 fine = vec2( riderBand( p.x / 0.0062, 0.5 ), riderBand( p.y / 0.0062, 0.5 ) );
\t\treturn 0.15 * ( wide.x * fine.x + wide.y * fine.y ) + 0.09 * ( riderBand( p.x / 0.074 + 0.5, 0.03 ) + riderBand( p.y / 0.086 + 0.5, 0.03 ) );
\t}
\tif ( vRiderPattern == 3 ) return 0.75 * riderBand( p.x / 0.0095, 0.22 );
\tif ( vRiderPattern == 4 ) return 0.42 * ( riderBand( p.x / 0.024, 0.44 ) + riderBand( p.y / 0.024, 0.44 ) );
\treturn 0.0;
}
// 날염한 천에서의 자리(m). 앞판과 뒤판, 소매를 따로 펴므로 무늬는 옆구리와 어깨선, 소매 안쪽의 솔기에서만 끊긴다.
// 옆으로 돌아가는 만큼 자리도 나아가 무늬가 늘어나지 않는다. 몸의 두께와 소매 반지름은 어림이다.
vec2 riderPanel( vec3 p ) {
\tfloat away = abs( p.x ) - 0.106 - 0.2124 * ( 1.355 - p.y );
\tif ( away > 0.15 * smoothstep( 1.22, 1.34, p.y ) ) return vec2( 0.050 * atan( p.z + 0.022, away - 0.058 ) + sign( p.x ) * 1.3, p.y );
\tif ( p.z > - 0.005 ) return vec2( p.x * ( 1.0 + ( 0.12 - p.z ) / 0.15 ), p.y );
\treturn vec2( 7.0 - p.x * ( 1.0 + ( 0.12 + p.z ) / 0.15 ), p.y );
}
// 날염한 꽃무늬의 색과 덮는 정도. 송이는 군데군데 뭉치고 그 사이는 바탕이 드러난다. 크기와 색은 사람마다
// 고르며 어림이다. 송이가 화면의 몇 칸보다 작아지면 고른 색으로 섞는다.
vec4 riderFlowers( vec2 p ) {
\tfloat kind = fract( vRiderSelf.x * 0.37 );
\tvec3 bloom = kind < 0.35 ? vec3( 0.46, 0.11, 0.15 ) : kind < 0.60 ? vec3( 0.50, 0.27, 0.23 ) : kind < 0.80 ? vec3( 0.50, 0.44, 0.34 ) : vec3( 0.19, 0.17, 0.33 );
\tfloat scale = mix( 0.024, 0.062, fract( vRiderSelf.y * 0.53 ) );
\tp = p / scale + vRiderSelf;
\t// 앞과 옆의 투영이 바뀌는 선에서 튀지 않게 자리의 변화로 잰다.
\tvec3 span = fwidth( vRiderRest ) / scale;
\tfloat w = clamp( max( span.x, max( span.y, span.z ) ), 1e-4, 1.0 );
\tvec2 cell = floor( p );
\t// 물감이 번진 듯 가장자리가 고르지 않다.
\tvec2 loose = p + 0.13 * vec2( riderCloud( p * 5.0 ), riderCloud( p * 5.0 + 19.0 ) ) - 0.065;
\tvec4 ink = vec4( 0.0 );
\tfloat top = 0.0;
\tfor ( int k = 0; k < 9; k ++ ) {
\t\tvec2 i = cell + vec2( float( k % 3 ) - 1.0, float( k / 3 ) - 1.0 );
\t\tvec3 dice = vec3( riderDot( i ), riderDot( i + 31.7 ), riderDot( i + 77.1 ) );
\t\tvec2 d = loose - i - 0.5 - 0.70 * ( dice.xy - 0.5 );
\t\tfloat crowd = smoothstep( 0.34, 0.60, riderCloud( i * 0.45 + 5.0 ) );
\t\tfloat size = mix( 0.11, 0.62, dice.z * crowd );
\t\tfloat turn = 6.2832 * fract( 7.0 * ( dice.x + dice.y ) );
\t\tfloat soft = w / size + 0.05;
\t\t// 잎은 송이 밑에서 두 쪽으로 나오고 길이가 다르다.
\t\tvec2 e = mat2( cos( turn ), sin( turn ), - sin( turn ), cos( turn ) ) * d;
\t\tfloat reach = e.x > 0.0 ? 1.0 : 0.65;
\t\tvec2 leaf = vec2( abs( e.x ) - 1.10 * size * reach, e.y - 0.45 * e.x );
\t\tfloat blade = 1.0 - smoothstep( 1.0 - soft, 1.0 + soft, length( leaf / ( vec2( 0.70 * reach, 0.24 ) * size ) ) );
\t\tvec3 green = mix( vec3( 0.045, 0.075, 0.045 ), vec3( 0.15, 0.17, 0.10 ), dice.y ) * ( 0.75 + 0.5 * step( 0.0, leaf.y ) );
\t\tink = mix( ink, vec4( green, 1.0 ), blade * ( 1.0 - top ) );
\t\t// 겹꽃: 바깥 꽃잎 위에 어긋난 안쪽 꽃잎이 있고, 겹친 밑은 어둡다.
\t\tfloat r = length( d ) / size;
\t\tfloat about = atan( d.y, d.x + 1e-5 ) + turn;
\t\tfloat edge = 0.80 + 0.20 * sqrt( abs( cos( 2.5 * about ) ) );
\t\tfloat within = 0.50 + 0.12 * sqrt( abs( cos( 1.5 * about + 1.1 ) ) );
\t\tfloat inside = 1.0 - smoothstep( edge - soft, edge + soft, r );
\t\tfloat second = 1.0 - smoothstep( within - soft, within + soft, r );
\t\tfloat pale = mix( 0.75 + 0.45 * smoothstep( within, edge, r ), 0.62 + 0.62 * smoothstep( 0.05, within, r ), second );
\t\tpale *= 0.80 + 0.40 * riderCloud( d * 9.0 / size + i );
\t\tvec3 hue = mix( bloom, vec3( 0.56, 0.47, 0.40 ), 0.55 * dice.x * dice.x ) * pale;
\t\tink = mix( ink, vec4( hue, 1.0 ), inside );
\t\ttop = max( top, inside );
\t}
\tink.a *= 0.92;
\treturn mix( ink, vec4( bloom * 0.70 + vec3( 0.02, 0.035, 0.015 ), 0.36 ), smoothstep( 0.12, 0.45, w ) );
}
// 솔기 하나. 화면의 한 칸보다 가늘면 그만큼 옅다.
float riderSeam( float at, float width ) {
\tfloat w = max( fwidth( at ), 1e-6 );
\treturn ( 1.0 - smoothstep( width, width + w, abs( at ) ) ) * min( 1.0, width / w );
}
// 접힌 줄 하나하나는 길이가 있고 끝이 스러진다. p.x는 줄을 따라, p.y는 줄을 가로질러 잰다.
// 물결처럼 조금씩 휘고, 등은 둥글고 골은 좁다.
float riderCrease( vec2 p ) {
\tp.y += 1.1 * riderCloud( p * vec2( 0.55, 0.21 ) + 7.3 );
\tfloat a = smoothstep( 0.30, 0.86, riderCloud( p ) );
\treturn a * ( 1.6 - 0.6 * a );
}
// 부푼 천 사이의 좁은 골. 1이 등이고 골의 바닥에서 0에 가깝다. 자리마다 깊이가 다르고 끝이 스러진다.
// 멀어서 골이 화면의 한 칸보다 좁아지면 없앤다.
float riderGully( vec2 p ) {
\tfloat near = riderSeen( p );
\tp.y += 0.9 * riderCloud( p * vec2( 0.6, 0.23 ) + 3.1 );
\tfloat ridge = 1.0 - smoothstep( 0.0, 0.30, abs( riderCloud( p ) - 0.5 ) );
\treturn 1.0 - near * ridge * smoothstep( 0.25, 0.75, riderCloud( p * vec2( 0.7, 0.31 ) + 11.7 ) );
}
// 후드 옷: 두꺼운 천이 굵고 무디게 접히고, 밑단과 소맷부리는 고무뜨기한 단이 조인다. 앞에는 지퍼 양쪽으로 비스듬히 트인
// 주머니를 덧댄다. 치수와 깊이는 어림이다. 밑단의 높이는 `wardrobe.rs`의 것이다.
vec2 riderFleece( vec3 p, vec3 n, vec2 arm, float sleeve ) {
\tfloat side = abs( p.x );
\tvec2 at = riderCut( p );
\tfloat down = riderDown( p );
\tfloat inside = sleeve > 0.5 ? step( 0.476, down ) : step( p.y, 0.925 );
\tvec2 ribs = riderRibs( at.x, inside );
\tfloat edge = sleeve > 0.5 ? down - 0.476 : 0.925 - p.y;
\tfloat gather = riderCloud( vec2( at.x * 75.0, edge * 9.0 ) + vRiderSelf ) * exp( - max( - edge, 0.0 ) / 0.030 );
\t// 겨드랑이에서 가슴과 등으로, 허리에서 옆구리로 비스듬히 당긴 굵은 줄.
\tfloat pull = riderGully( vec2( at.x * 5.0 + p.y * 3.0, p.y * 15.0 - side * 22.0 ) + vRiderSelf ) * smoothstep( 0.02, 0.12, side );
\tfloat slump = riderGully( vec2( at.x * 6.0, p.y * 24.0 + 9.0 * side ) + vRiderSelf.yx ) * smoothstep( 1.20, 1.00, p.y );
\tfloat fall = riderCloud( vec2( at.x * 11.0, p.y * 7.0 ) + vRiderSelf );
\tvec2 body = vec2( 0.0050 * pull * smoothstep( 1.36, 1.26, p.y ) + 0.0046 * slump + 0.0050 * fall, 0.0 );
\t// 주머니: 가운데에서 옆으로 13 cm, 손이 들어가는 쪽은 비스듬하다.
\tfloat slant = side - mix( 0.130, 0.075, smoothstep( 0.965, 1.055, p.y ) );
\tfloat bag = max( slant, p.y - 1.055 ) ;
\tfloat front = smoothstep( 0.02, 0.05, p.z );
\tbody.x += 0.0022 * front * ( 1.0 - smoothstep( - 0.0015, 0.0015, bag ) );
\tbody.y = front * max( riderSeam( bag, 0.0012 ), 0.6 * riderSeam( bag + 0.007, 0.0006 ) ) * step( - 0.02, bag );
\tvec2 cloth = mix( body, arm * vec2( 1.0, 0.0 ) + vec2( 0.0030 * fall, 0.0 ), sleeve );
\tcloth.x = cloth.x * 0.85 - 0.0050 + 0.0034 * gather * ( 1.0 - inside );
\tcloth.y = max( cloth.y, smoothstep( 1.250, 1.275, p.y ) * riderSeam( riderArmhole( p ), 0.0012 ) );
\tcloth.y = max( cloth.y, riderSeam( edge, 0.0010 ) );
\treturn mix( cloth, vec2( 0.0028 + ribs.x, cloth.y ), ribs.y );
}
// 옷이 몸에서 당겨지고 접히는 자리의 주름(m)과 솔기. 높이는 기준 자세의 것이다: 팔꿈치 1.08, 허리 1.02,
// 샅 0.86, 무릎 0.49, 발목 0.13 m. 두꺼운 천은 크고 무디게, 얇은 천은 잘게 접힌다.
vec2 riderDrape( vec3 p, vec3 n, int part ) {
\tfloat side = abs( p.x );
\tfloat fine = vRiderFabric == 1 || vRiderFabric == 2 ? 0.95 : 1.15;
\t// 누빈 옷은 솜이 받쳐 접히지 않는다. 솔기 사이의 부푼 모양은 모델에 있다.
\tfloat soft = vRiderFabric == 1 ? 1.5 : vRiderFabric == 2 ? 1.6 : vRiderFabric == 4 ? 0.4 : riderQuilted() ? 0.12 : vRiderFabric == 9 ? 1.9 : 1.15;
\tif ( part == 7 ) {
\t\t// 짐이 든 가방: 아래로 처지며 가로로 접히고, 모서리에서 비스듬히 당긴다.
\t\tfloat sag = riderCrease( vec2( p.x * 7.0 + p.z * 8.0, p.y * 19.0 ) + vRiderSelf );
\t\tfloat pull = riderCrease( vec2( p.y * 8.0 + side * 8.0, side * 24.0 - p.y * 21.0 ) + vRiderSelf ) * smoothstep( 0.03, 0.13, side );
\t\treturn vec2( 0.0026 * sag + 0.0024 * pull + 0.0046 * riderCloud( vec2( p.x * 12.0 + p.z * 9.0, p.y * 8.0 ) + vRiderSelf ), 0.0 );
\t}
\tif ( part == 5 ) {
\t\t// 앉으면 오금과 샅에 천이 몰려 깊게 접히고, 무릎 앞은 팽팽하게 펴진다. 허벅지의 옆에는 무릎에서
\t\t// 엉덩이로 당기는 긴 주름이 생긴다.
\t\tfloat bent = vRiderBent;
\t\tfloat behind = smoothstep( 0.45, - 0.35, n.z );
\t\tfloat knee = exp( - pow2( ( p.y - 0.49 ) / 0.075 ) ) * mix( 0.45 * ( 1.0 - bent ), 1.0 + 0.8 * bent, behind );
\t\tfloat lap = exp( - pow2( ( p.y - 0.85 + 0.015 * bent ) / ( 0.07 + 0.035 * bent ) ) ) * smoothstep( - 0.3, 0.5, n.z ) * ( 1.0 + 1.3 * bent );
\t\tfloat pull = bent * smoothstep( 0.50, 0.60, p.y ) * smoothstep( 0.90, 0.76, p.y ) * ( 0.55 + 0.45 * abs( n.x ) );
\t\tfloat c = riderCrease( fine * vec2( p.y * 6.5, p.z * 34.0 + side * 16.0 - p.y * 11.0 ) + vRiderSelf );
\t\tfloat ankle = exp( - pow2( ( p.y - 0.16 ) / 0.075 ) );
\t\tfloat a = riderCrease( fine * vec2( p.x * 9.0 + p.z * 7.0, p.y * 38.0 + 9.0 * p.z ) + vRiderSelf );
\t\tfloat b = riderCrease( fine * vec2( p.y * 8.0 - side * 9.0, side * 44.0 + p.y * 20.0 ) + vRiderSelf );
\t\tfloat fall = riderCloud( vec2( p.x * 26.0 + p.z * 21.0, p.y * 3.5 ) + vRiderSelf );
\t\t// 정강이와 허벅지를 비스듬히 두르는 긴 줄. 무릎 앞만 펴진다.
\t\tfloat wind = riderGully( fine * vec2( p.y * 6.0 + p.z * 5.0, p.x * 17.0 + p.z * 14.0 - p.y * 17.0 ) + vRiderSelf.yx );
\t\tfloat smoothed = 1.0 - 0.8 * bent * exp( - pow2( ( p.y - 0.50 ) / 0.09 ) ) * smoothstep( - 0.2, 0.5, n.z );
\t\tfloat seam = riderSeam( p.z - 0.004, 0.0011 ) * step( 0.35, abs( n.x ) );
\t\treturn vec2( soft * ( 0.0042 * a * ( knee + 0.9 * ankle ) + 0.0042 * b * lap + 0.0062 * c * pull + 0.0056 * wind * smoothed + 0.0026 * fall ) - 0.0007 * seam, seam );
\t}
\t// 팔의 가운뎃줄은 어깨에서 손목까지 바깥으로 벌어진다.
\tfloat sleeve = mix( smoothstep( 0.4, 0.6, vRiderBent ), smoothstep( - 0.007, 0.007, side - 0.106 - 0.2124 * ( 1.355 - p.y ) ), smoothstep( 1.20, 1.25, p.y ) );
\tvec2 arm = vec2( 0.0 );
\t{
\t\tfloat elbow = exp( - pow2( ( p.y - 1.08 ) / 0.075 ) );
\t\tfloat cuff = exp( - pow2( ( p.y - 0.905 ) / 0.045 ) );
\t\tfloat pit = exp( - pow2( ( p.y - 1.27 ) / 0.050 ) ) * smoothstep( 0.2, - 0.6, n.x * sign( p.x ) );
\t\tfloat a = riderCrease( fine * vec2( side * 8.0 + p.z * 10.0, p.y * 40.0 + 14.0 * p.z * clamp( 3.0 * n.x * sign( p.x ), - 1.0, 1.0 ) ) + vRiderSelf );
\t\tfloat b = riderCloud( fine * vec2( p.z * 24.0 + side * 18.0, p.y * 7.0 ) + vRiderSelf );
\t\t// 팔꿈치에서 손목과 어깨 쪽으로 비스듬히 감기며 스러지는 줄. 팔을 펴도 조금 남는다.
\t\tfloat wind = riderGully( fine * vec2( p.y * 9.0 + p.z * 6.0, p.z * 14.0 * sign( p.x ) + side * 8.0 - p.y * 16.0 ) + vRiderSelf.yx );
\t\tfloat along = 0.35 + 0.65 * exp( - pow2( ( p.y - 1.06 ) / 0.13 ) );
\t\tarm.x = soft * ( 0.0052 * a * ( elbow + 0.8 * cuff + 0.8 * pit ) + 0.0046 * wind * along * ( 1.0 - 0.6 * elbow ) + 0.0026 * b );
\t}
\tfloat waist = exp( - pow2( ( p.y - 1.01 ) / 0.080 ) );
\tfloat pit = exp( - pow2( ( p.y - 1.25 ) / 0.080 ) ) * smoothstep( 0.05, 0.15, side );
\tfloat a = riderCrease( fine * vec2( p.x * 7.0 + p.z * 6.0, p.y * 30.0 + 26.0 * side * ( p.y - 0.95 ) ) + vRiderSelf );
\tfloat b = riderCrease( fine * vec2( p.y * 7.0 - side * 8.0, side * 24.0 + p.y * 20.0 ) + vRiderSelf );
\tfloat fall = riderCloud( vec2( p.x * 22.0 + p.z * 17.0, p.y * 4.0 ) + vRiderSelf );
\tfloat seam = riderSeam( p.z + 0.004, 0.0010 ) * step( 0.6, abs( n.x ) ) * step( p.y, 1.22 );
\tseam = max( seam, riderSeam( p.z + 0.016, 0.0010 ) * step( 0.5, n.y ) * step( 1.36, p.y ) );
\t// 소매를 단 솔기.
\tfloat set = smoothstep( 1.250, 1.275, p.y ) * riderSeam( riderArmhole( p ), 0.0010 );
\tif ( vRiderFabric == 9 ) return riderFleece( p, n, arm, sleeve );
\tvec2 cloth = mix( vec2( soft * ( 0.0048 * a * waist + 0.0050 * b * pit + 0.0034 * fall ) - 0.0007 * seam, seam ), arm, sleeve );
\tcloth = mix( cloth, vec2( cloth.x - 0.0008, 1.0 ), 0.8 * set );
\tif ( vRiderFabric == 2 ) {
\t\t// 니트의 소맷부리.
\t\tvec2 ribs = riderRibs( riderCut( p ).x, step( 0.482, riderDown( p ) ) * riderSleeved( p ) );
\t\tcloth = mix( cloth, vec2( 0.0030 + ribs.x, 0.0 ), ribs.y );
\t}
\treturn cloth;
}
// 누빈 옷의 박음선(m, 솔기). 칸의 높이와 자리는 `wardrobe.rs`의 `puff`와 같다. 실이 천을 당겨 박음선을 따라 골이 파이고,
// 골에서 위아래로 잔주름이 난다. 모델이 판판한 어깨 위쪽은 부푼 모양까지 여기서 낸다. 깊이는 어림이다.
vec2 riderQuilt( vec3 p ) {
\tfloat tall = vRiderFabric == 7 ? 0.060 : 0.070;
\tfloat side = abs( p.x );
\t// 소매는 어깨 끝에서 겨드랑이로 도는 솔기에서 시작한다.
\tfloat armhole = riderArmhole( p );
\tfloat sleeve = riderSleeved( p );
\tfloat row = mix( p.y - 1.300, riderDown( p ), sleeve ) / tall;
\t// 목깃에는 박음선이 없다.
\tfloat sewn = 1.0 - smoothstep( 1.405, 1.415, p.y ) * ( 1.0 - sleeve );
\tfloat t = fract( row );
\tfloat away = min( t, 1.0 - t ) * tall;
\tfloat w = max( fwidth( p.y ), 1e-6 );
\tfloat flatter = mix( smoothstep( 1.300, 1.330, p.y ), 1.0 - smoothstep( 0.0, 0.055, row * tall ), sleeve );
\tfloat roll = 0.0052 * flatter * sqrt( max( sin( 3.14159 * t ), 0.0 ) );
\tvec2 round = vec2( riderPanel( p ).x * 105.0, floor( row + 0.5 ) * 7.3 + away * 26.0 ) + vRiderSelf;
\tfloat pucker = riderCloud( round ) * exp( - away / 0.011 ) * riderSeen( round );
\tfloat thread = ( 1.0 - smoothstep( 0.0009, 0.0009 + w, away ) ) * min( 1.0, 0.0018 / w );
\tfloat set = smoothstep( 1.225, 1.250, p.y );
\tfloat shut = set * exp( - abs( armhole ) / 0.006 );
\tthread = max( thread * sewn, set * riderSeam( armhole, 0.0011 ) );
\treturn vec2( sewn * mix( roll + 0.0021 * pucker - 0.0016 * exp( - away / 0.0035 ), 0.0, shut ) - 0.0012 * shut, thread );
}
float riderHeight;
";
const WEAVE: &str = "\t// 천의 앞뒤와 옆 가운데 가까운 쪽에서 본 자리로 올을 놓는다.
\tvec2 riderFlat = abs( vRiderOut.x ) > abs( vRiderOut.z ) ? vec2( vRiderRest.z + 0.7, vRiderRest.y ) : vRiderRest.xy;
\tvec2 riderCloths = riderCloth( riderFlat );
\tif ( vRiderFabric == 3 && vRiderPart == 5 ) {
\t\t// 청바지는 허벅지 앞과 무릎이 먼저 바래고, 옆 솔기에는 실이 두 줄로 지나간다.
\t\tvec3 riderN = normalize( vRiderOut );
\t\tfloat riderWorn = smoothstep( 0.1, 0.9, riderN.z ) * smoothstep( 0.28, 0.50, vRiderRest.y ) * smoothstep( 0.86, 0.70, vRiderRest.y );
\t\tdiffuseColor.rgb = mix( diffuseColor.rgb, diffuseColor.rgb * 1.25 + vec3( 0.030, 0.034, 0.038 ), 0.7 * riderWorn );
\t\tdiffuseColor.rgb *= 1.0 - 0.14 * ( 1.0 - riderWorn ) * smoothstep( 0.2, 0.9, abs( riderN.x ) );
\t\tfloat riderThread = max( riderSeam( vRiderRest.z + 0.0025, 0.0005 ), riderSeam( vRiderRest.z + 0.0085, 0.0005 ) ) * step( 0.35, abs( riderN.x ) );
\t\tdiffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.42, 0.24, 0.09 ), 0.28 * riderThread );
\t}
\tif ( vRiderPattern == 5 ) {
\t\tvec4 riderPrint = riderFlowers( riderPanel( vRiderRest ) );
\t\tdiffuseColor.rgb = mix( diffuseColor.rgb, riderPrint.rgb, riderPrint.a );
\t} else if ( vRiderPattern > 0 ) {
\t\t// 짙은 천에는 밝은 실, 밝은 천에는 짙은 실.
\t\tvec3 riderYarn = mix( vec3( 0.50, 0.47, 0.41 ), vec3( 0.035, 0.042, 0.065 ), smoothstep( 0.12, 0.30, dot( diffuseColor.rgb, vec3( 0.3, 0.6, 0.1 ) ) ) );
\t\tdiffuseColor.rgb = mix( diffuseColor.rgb, riderYarn, riderPattern( vRiderPart == 3 || vRiderPart == 4 ? riderCut( vRiderRest ) : riderFlat ) );
\t}
\tvec2 riderFolds = vRiderFabric > 0 ? riderDrape( vRiderRest, normalize( vRiderOut ), vRiderPart ) : vec2( 0.0 );
\tif ( riderQuilted() && vRiderPart == 3 ) riderFolds = vec2( 0.0042 + 0.4 * riderFolds.x, 0.0 ) + riderQuilt( vRiderRest );
\t// 면이 바뀌는 모서리에서는 올의 높이가 끊기므로 그 앞에서 눕힌다.
\triderCloths.x *= smoothstep( 0.0, 0.22, abs( abs( vRiderOut.x ) - abs( vRiderOut.z ) ) / max( length( vRiderOut.xz ), 1e-4 ) );
\triderHeight = riderCloths.x + riderFolds.x;
\t// 접힌 골에는 빛이 덜 든다.
\tdiffuseColor.rgb *= riderCloths.y * ( 0.78 + 52.0 * clamp( riderFolds.x, 0.0, 0.0065 ) ) * ( 1.0 - 0.45 * riderFolds.y );
";
const RELIEF: &str = "\tif ( vRiderFabric > 0 ) {
\t\tvec3 riderX = dFdx( - vViewPosition ), riderY = dFdy( - vViewPosition );
\t\tvec3 riderR = cross( riderY, normal ), riderS = cross( normal, riderX );
\t\tfloat riderDet = dot( riderX, riderR );
\t\tvec3 riderSlope = sign( riderDet ) * ( dFdx( riderHeight ) * riderR + dFdy( riderHeight ) * riderS );
\t\tnormal = normalize( max( abs( riderDet ), 1e-12 ) * normal - clamp( length( riderSlope ), 0.0, 0.8 * abs( riderDet ) ) * riderSlope / max( length( riderSlope ), 1e-12 ) );
\t}
";
/// 모직과 니트의 가장자리에서 보풀이 빛을 받는다.
const FUZZ: &str = "\tif ( vRiderFabric == 1 || vRiderFabric == 2 || vRiderFabric == 9 ) {
\t\tfloat riderRim = pow( 1.0 - saturate( dot( geometryNormal, geometryViewDir ) ), 3.0 );
\t\treflectedLight.indirectDiffuse *= 1.0 + 0.8 * riderRim;
\t\treflectedLight.directDiffuse *= 1.0 + 0.5 * riderRim;
\t}
";

/// 뼈로 옮긴 정점. `marked`면 살갗, 눈, 머리카락이 읽는 것을 함께 넘긴다.
fn moved(plain: &str, marked: bool, strands: bool) -> String {
    let (inputs, pass) = if marked {
        (MARK, format!("\n\tvRiderMark = riderMark;\n\tvRiderRest = position;
\tvRiderHair = texelFetch( poseTexture, ivec2( {}, gl_InstanceID ), 0 ).rgb;", BONES * 3 + 2))
    } else {
        // 구역 3은 겉옷, 4는 속옷, 5는 하의다. 옷감의 번호는 끝단 높이의 옆에 있다.
        ("varying vec3 vRiderRest;\nvarying vec3 vRiderOut;\nflat varying int vRiderFabric;\nflat varying int vRiderPart;\nflat varying int vRiderPattern;\nflat varying vec2 vRiderSelf;\nvarying float vRiderBent;\n", format!("\n\tvRiderRest = position;\n\tvRiderOut = normal;
\tvec4 riderWear = texelFetch( poseTexture, ivec2( {}, gl_InstanceID ), 0 );
\tint riderPart = int( riderBones.w + 0.5 );
\tvRiderPart = riderPart;
\t// 제 쪽 허벅지가 누운 정도: 서면 0, 앉으면 1. 뼈 15와 19가 허벅지다.
\tvRiderBent = 1.0 - clamp( mix( texelFetch( poseTexture, ivec2( 58, gl_InstanceID ), 0 ).y, texelFetch( poseTexture, ivec2( 46, gl_InstanceID ), 0 ).y, smoothstep( - 0.02, 0.02, position.x ) ), 0.0, 1.0 );
\t// 윗옷에서는 팔뼈에 붙은 무게다. 옆구리와 소매의 안쪽은 자리가 겹쳐 높이와 너비로는 가를 수 없다.
\tif ( riderPart == 3 ) {{
\t\tvRiderBent = 0.0;
\t\tfor ( int i = 0; i < 3; i ++ ) {{
\t\t\tint riderArm = int( riderBones[ i ] + 0.5 );
\t\t\tif ( riderArm > 5 && riderArm < 15 && riderArm != 10 ) vRiderBent += riderWeights[ i ];
\t\t}}
\t}}
\tint riderWoven = int( riderWear.w + 0.5 );
\tvRiderPattern = riderPart == 3 ? riderWoven % 8 : riderPart == 4 ? riderWoven / 8 : 0;
\t// 같은 옷도 사람마다 다른 자리가 접힌다.
\tvRiderSelf = 90.0 * fract( vec2( 41.3, 67.9 ) * ( riderWear.x + dot( texelFetch( poseTexture, ivec2( {}, gl_InstanceID ), 0 ).rgb, vec3( 3.1, 5.7, 9.2 ) ) + dot( texelFetch( poseTexture, ivec2( {}, gl_InstanceID ), 0 ).rgb, vec3( 7.3, 1.9, 4.1 ) ) ) );
\tvRiderFabric = riderPart == 3 ? int( riderWear.y + 0.5 ) : riderPart == 4 ? 5 : riderPart == 5 ? int( riderWear.z + 0.5 ) : riderPart == 7 ? 6 : 0;", WEAR, BONES * 3 + 1, BONES * 3 + 3))
    };
    let turn = "\n\tvec3 riderAlong = vec3( dot( riderX.xyz, riderMark.yzw ), dot( riderY.xyz, riderMark.yzw ), dot( riderZ.xyz, riderMark.yzw ) );
\tvRiderMark.yzw = mat3( modelViewMatrix ) * ( mat3( instanceMatrix ) * riderAlong );";
    let pass = if strands { pass + turn } else { pass };
    let text = swap(plain, "#include <common>", &format!("{INPUTS}{inputs}varying float vRiderRough;\nvarying vec3 vRiderCar;\nflat varying vec4 vRiderAcross;\nflat varying vec4 vRiderGlow;\n#include <common>"));
    let text = swap(&text, "#include <color_vertex>", &format!(
        "#include <color_vertex>\n\t{BLEND}\tint riderZone = {} + int( riderBones.w + 0.5 );
\tvec4 riderPaint = texelFetch( poseTexture, ivec2( riderZone, gl_InstanceID ), 0 );
\tvColor.rgb *= riderPaint.rgb;\n\tvRiderRough = riderPaint.a;{pass}", BONES * 3
    ));
    let text = swap(&text, "#include <beginnormal_vertex>", "#include <beginnormal_vertex>
\tobjectNormal = normalize( vec3( dot( riderX.xyz, objectNormal ), dot( riderY.xyz, objectNormal ), dot( riderZ.xyz, objectNormal ) ) );");
    swap(&text, "#include <begin_vertex>", &format!("{MOVE}\tvec4 riderLamps = texelFetch( poseTexture, ivec2( {LAMPS}, gl_InstanceID ), 0 );
\tvec2 riderSide = vec2( cos( riderLamps.z ), sin( riderLamps.z ) );
\tvec4 riderGlow = texelFetch( poseTexture, ivec2( {GLOW}, gl_InstanceID ), 0 );
\tvRiderGlow = vec4( mat3( viewMatrix ) * riderGlow.xyz, riderGlow.w );
\tvRiderCar = vec3( riderLamps.y + dot( riderSide, transformed.xz ), transformed.y, riderLamps.x );
\tvRiderAcross = vec4( mat3( modelViewMatrix ) * ( mat3( instanceMatrix ) * vec3( riderSide.x, 0.0, riderSide.y ) ), riderLamps.w );
"))
}

pub fn source(kind: &str, name: &str) -> Option<Source> {
    let plain = || LIBRARY.library.get(kind).cloned();
    let skin = match (kind, name) {
        ("MeshStandardMaterial", "rider") => {
            let plain = plain()?;
            let fragment = swap(&plain.fragment, "#include <common>", &format!("varying float vRiderRough;\n#include <common>\n{FABRIC}"));
            let fragment = swap(&fragment, "#include <color_fragment>", &format!("#include <color_fragment>\n{WEAVE}"));
            let fragment = swap(&fragment, "#include <normal_fragment_maps>", &format!("#include <normal_fragment_maps>\n{RELIEF}"));
            let fragment = swap(&fragment, "#include <aomap_fragment>", &format!("#include <aomap_fragment>\n{FUZZ}"));
            let fragment = swap(&fragment, "#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\n\troughnessFactor *= vRiderRough;");
            let fragment = lamplit(&swap(&fragment, "#include <lights_fragment_end>", &format!("{FLOOR}#include <lights_fragment_end>")));
            return Some(Source { vertex: moved(&plain.vertex, false, false).into(), fragment: fragment.into(), ..plain });
        }
        ("MeshDepthMaterial", "rider-depth") => {
            let plain = plain()?;
            let vertex = swap(&plain.vertex, "#include <common>", &format!("{INPUTS}#include <common>"));
            let vertex = swap(&vertex, "#include <begin_vertex>", &format!("{BLEND}\t{MOVE}"));
            return Some(Source { vertex: vertex.into(), ..plain });
        }
        ("MeshStandardMaterial", "rider-skin") => SKIN,
        ("MeshStandardMaterial", "rider-eye") => EYE,
        ("MeshStandardMaterial", "rider-hair") => HAIR,
        _ => return None,
    };
    let plain = plain()?;
    let fragment = lamplit(&skin.fragment(&plain.fragment));
    let fragment = if name == "rider-skin" { swap(&fragment, "vec3 riderBleed;\n", &format!("vec3 riderBleed;\n{}", numbers())) } else { fragment };
    Some(Source { vertex: moved(&plain.vertex, true, name == "rider-hair").into(), fragment: fragment.into(), ..plain })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{program::{Lights, Params}, translate};

    /// 옷감과 무늬의 번호는 색이 아니라 마지막 줄에서 읽는다.
    #[test]
    fn clothes_are_read_from_their_own_row() {
        let vertex = source("MeshStandardMaterial", "rider").unwrap().vertex;
        let wear = format!("vec4 riderWear = texelFetch( poseTexture, ivec2( {WEAR}, gl_InstanceID ), 0 );");
        assert!(vertex.contains(&wear));
    }
    /// 살갗만 역의 빛에 기대어 굴에서 새까매진 적이 있다. 빛을 받는 겉은 모두 객실 등을 받는다.
    #[test]
    fn all_of_a_rider_is_lit_by_the_lamps_of_the_car() {
        for name in ["rider", "rider-skin", "rider-eye", "rider-hair"] {
            let made = source("MeshStandardMaterial", name).unwrap();
            assert!(made.vertex.contains(&format!("vec4 riderLamps = texelFetch( poseTexture, ivec2( {LAMPS}, gl_InstanceID ), 0 );")), "{name}");
            assert!(made.fragment.contains(TUBES) && made.fragment.contains("irradiance * 0.3 + riderFill"), "{name}");
        }
    }
    /// 셰이더의 식을 그대로 옮긴 것. `c`는 법선과 빛 사이 각의 코사인이고 굽은 정도는 `bend`다.
    fn front(c: f64, bend: f64) -> [f64; 3] {
        std::array::from_fn(|k| {
            let b = WIDE[k] * bend;
            let spread = ((c + b) / ((1. + b) * (1. + b))).clamp(0., 1.);
            spread * (1. - PORES[k]) + c.max(0.) * PORES[k]
        })
    }
    /// 모든 쪽에서 드는 빛을 더한 것. 번지지 않는 면은 파이다.
    fn whole(f: impl Fn(f64) -> f64) -> f64 {
        const N: usize = 4000;
        (0..N).map(|i| f(-1. + (i as f64 + 0.5) * 2. / N as f64)).sum::<f64>() * std::f64::consts::TAU * 2. / N as f64
    }
    /// 번진 만큼 밝은 쪽이 어두워진다.
    #[test]
    fn bleeding_adds_no_light() {
        for bend in [0.35 * DARK, 0.35, 0.7, 1.] {
            for k in 0..3 {
                let sum = whole(|c| front(c, bend)[k]) / std::f64::consts::PI;
                assert!((sum - 1.).abs() < 1e-3, "{bend} {k} {sum}");
            }
        }
    }
    /// 귀를 지나 뒤로 나온 빛은 앞에서 뺀 것보다 많지 않다.
    #[test]
    fn thin_parts_pass_no_more_than_they_lose() {
        const N: usize = 40;
        let through = whole(|c| {
            let light = [(1. - c * c).sqrt(), c];
            let (x, z) = (light[0], light[1] + 0.35);
            let far = x.hypot(z);
            let mut out = 0.;
            for j in 0..N {
                let up = (j as f64 + 0.5) / N as f64;
                for i in 0..N {
                    let around = std::f64::consts::TAU * (i as f64 + 0.5) / N as f64;
                    let lobe = (-((1. - up * up).sqrt() * around.cos() * x + up * z) / far).max(0.);
                    out += lobe * lobe * up;
                }
            }
            2. * out / (N * N) as f64 * (0.3 - c).max(0.) / 1.69
        }) / std::f64::consts::PI;
        println!("뒤로 나온 몫 {:.3}", through * THROUGH[0]);
        assert!(THROUGH.iter().all(|t| t * through <= SPENT), "{through}");
    }
    /// 명암 경계만 붉고, 빛을 바로 보는 살갗의 색은 거의 그대로다.
    #[test]
    fn only_the_border_of_the_shade_is_red() {
        let [r, g, b] = front(0., 0.35);
        assert!(r > 1.5 * g && g > 1.5 * b && r < 0.15, "{r} {g} {b}");
        let [r, g, b] = front(1., 0.35);
        assert!(r > 0.87 && g > 0.94 && b > 0.96 && b / r < 1.13, "{r} {g} {b}");
        assert_eq!(front(-0.5, 1.), [0.; 3]);
        assert!(PORES[0] < PORES[1] && PORES[1] < PORES[2] && THROUGH[0] > 4. * THROUGH[1]);
    }
    /// 옷, 눈, 머리카락의 원문에는 이 항목이 없다. 끄면 살갗도 본디 식을 쓴다.
    #[test]
    fn only_skin_reads_the_setting() {
        for name in ["rider", "rider-eye", "rider-hair"] {
            assert!(!source("MeshStandardMaterial", name).unwrap().fragment.contains("web_skin"), "{name}");
        }
        assert!(!source("MeshDepthMaterial", "rider-depth").unwrap().fragment.contains("web_skin"));
        let skin = source("MeshStandardMaterial", "rider-skin").unwrap().fragment;
        assert_eq!(skin.matches("if ( web_skin > 0.0 ) {").count(), 2);
        assert!(skin.contains("riderLight += vRiderMark.z * riderBehind * vec3( 0.55, 0.12, 0.06 );"));
        assert_eq!(crate::glsl::group("web_skin"), crate::glsl::Group::Frame);
    }
    #[test]
    fn all_shaders_translate() {
        let maps = |names: &[&str]| names.iter().map(|n| (n.to_string(), 0)).collect::<Vec<(String, u8)>>();
        let list = [
            ("MeshStandardMaterial", "rider", maps(&[]), false),
            ("MeshDepthMaterial", "rider-depth", maps(&[]), false),
            ("MeshDepthMaterial", "rider-depth", maps(&["map"]), true),
            ("MeshStandardMaterial", "rider-skin", maps(&["map", "bumpMap"]), false),
            ("MeshStandardMaterial", "rider-eye", maps(&["map"]), false),
            ("MeshStandardMaterial", "rider-hair", maps(&["map"]), true),
        ];
        for (kind, name, maps, alpha_test) in list {
            let lit = kind == "MeshStandardMaterial";
            for environment in [false, lit] {
                let p = Params {
                    kind: kind.into(),
                    instancing: true,
                    instance_color: lit,
                    colors: lit,
                    normals: true,
                    fog: lit,
                    opaque: name != "rider-hair",
                    double: name == "rider-hair",
                    depth_packing: (!lit).then_some(3200),
                    maps: Vec::clone(&maps),
                    alpha_test,
                    environment,
                    lights: Lights { point: 2, spot: 1, hemisphere: 1, ..Lights::default() },
                    ..Params::default()
                };
                let made = translate(&p, name, &source(kind, name).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert!(made.textures.iter().any(|t| t.name == "poseTexture"));
                assert!(made.attributes.iter().any(|a| a.name == "riderBones"));
                assert_eq!(made.attributes.iter().any(|a| a.name == "riderMark"), lit && name != "rider", "{name}");
            }
        }
    }
}
