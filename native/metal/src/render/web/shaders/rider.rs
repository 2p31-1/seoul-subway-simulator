//! 뼈대로 움직이는 사람의 셰이더. 웹에는 없고 three.js의 원문에 붙인다.
//!
//! 인스턴스마다 `poseTexture`의 한 줄을 읽는다. 앞쪽은 뼈마다 행렬의 세 행이고, 그 뒤는 색 구역마다
//! 색과 거칠기의 배율, 마지막은 윗옷 끝단의 높이다. 배치는 `seoul-port`의 `scene/passengers/rig.rs`와 같아야 한다.
use super::program::{LIBRARY, Source};

/// 뼈의 수. 색 구역은 `BONES * 3`번째 칸부터다.
pub const BONES: usize = 23;
/// 옷의 모양을 적은 칸: 윗옷 끝단의 높이, 윗옷과 하의의 옷감.
const WEAR: usize = BONES * 3 + 8;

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
\t// 윗옷 끝단보다 위에 있는 하의는 안으로 들여 천을 뚫고 나오지 않게 한다.
\tif ( riderBones.w > 4.5 && riderBones.w < 5.5 ) {
\t\tfloat riderHem = texelFetch( poseTexture, ivec2( 77, gl_InstanceID ), 0 ).x;
\t\triderRest.xyz -= normal * 0.024 * smoothstep( riderHem - 0.012, riderHem + 0.03, position.y );
\t}
\ttransformed = vec3( dot( riderX, riderRest ), dot( riderY, riderRest ), dot( riderZ, riderRest ) );
";

/// 한 번만 나오는 자리를 바꾼다. 원문이 달라지면 조용히 지나가지 않고 멈춘다.
fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "셰이더 원문에서 찾을 수 없음: {from}");
    text.replacen(from, to, 1)
}

/// 등 하나의 빛을 받는 식에서 바꾸는 두 줄.
const SPECULAR: &str = "reflectedLight.directSpecular += irradiance * specularBRDF * material.multiScatteringCompensation;";
const DIFFUSE: &str = "reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );";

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
\tdiffuseColor.rgb = mix( diffuseColor.rgb, vRiderHair * 1.3, 0.9 * vRiderMark.w );
",
    surface: "\t// 이마와 콧등은 볼보다 기름지다. 머리의 관절은 높이 1.5 m에 있다.
\tvec3 riderFace = vRiderRest - vec3( 0.0, 1.5, 0.0 );
\tfloat riderFront = smoothstep( 0.055, 0.09, riderFace.z );
\tfloat riderOil = riderFront * exp( - pow2( riderFace.x / 0.034 ) ) * smoothstep( 0.03, 0.075, riderFace.y );
\triderOil = max( riderOil, 0.9 * smoothstep( 0.098, 0.118, riderFace.z ) * exp( - pow2( riderFace.x / 0.014 ) ) * smoothstep( 0.0, 0.03, riderFace.y ) );
\troughnessFactor = mix( 0.62, 0.43, riderOil ) * mix( 1.0, vRiderRough, 0.5 );
\troughnessFactor = mix( roughnessFactor, 0.16, vRiderMark.y );
\triderSmooth = nonPerturbedNormal;
\tfloat riderCurve = length( fwidth( nonPerturbedNormal ) ) / max( length( fwidth( vViewPosition ) ), 1e-5 );
\triderBleed = vec3( 0.42, 0.17, 0.10 ) * clamp( 0.35 + riderCurve * 0.012, 0.35, 1.0 );
",
    diffuse: "vec3 riderSpread = ( vec3( dot( riderSmooth, directLight.direction ) ) + riderBleed ) / ( ( 1.0 + riderBleed ) * ( 1.0 + riderBleed ) );
\tvec3 riderLight = mix( clamp( riderSpread, 0.0, 1.0 ), vec3( dotNL ), 0.25 ) * mix( 1.0, vRiderMark.x, 0.6 );
\tfloat riderBehind = pow2( saturate( dot( geometryViewDir, - normalize( directLight.direction + 0.35 * riderSmooth ) ) ) );
\triderLight += vRiderMark.z * riderBehind * vec3( 0.55, 0.12, 0.06 );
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
\tvec3 riderBrown = dot( diffuseColor.rgb, vec3( 0.4, 0.4, 0.2 ) ) * vec3( 0.95, 0.56, 0.34 );
\tdiffuseColor.rgb = mix( diffuseColor.rgb * vec3( 0.80, 0.77, 0.75 ), riderBrown, riderIris );
",
    surface: "\troughnessFactor = 0.09;
",
    diffuse: "float riderDeep = saturate( ( dot( geometryNormal, directLight.direction ) + 0.35 ) / 1.35 );
\treflectedLight.directDiffuse += directLight.color * riderDeep * diffuseBRDF * vRiderMark.x;",
    specular: "reflectedLight.directSpecular += irradiance * specularBRDF * smoothstep( 0.25, 0.7, vRiderMark.x );",
    after: "\t// 눈꺼풀과 속눈썹의 그늘.
\treflectedLight.indirectDiffuse *= pow( vec3( max( vRiderMark.x, 0.02 ) ), vec3( 0.85, 1.0, 1.05 ) );
\treflectedLight.indirectSpecular *= smoothstep( 0.2, 0.9, vRiderMark.x );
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
\tdiffuseColor.rgb = riderShade * mix( 1.0, riderLock, 0.65 );
\t// 먼 단계의 그림은 가는 올이 옅어진다. 옅어진 만큼 되돌려 멀리서도 숱이 줄지 않게 한다.
\tvec2 riderTexel = fwidth( vMapUv ) * vec2( textureSize( map, 0 ) );
\tdiffuseColor.a = saturate( diffuseColor.a * ( 1.0 + 0.22 * max( 0.0, log2( max( riderTexel.x, riderTexel.y ) ) ) ) );
",
    surface: "\troughnessFactor = 0.5 * mix( 1.0, vRiderRough, 0.5 );
\triderStrand = vRiderMark.yzw - normal * dot( normal, vRiderMark.yzw );
\triderStrand /= max( length( riderStrand ), 1e-6 );
\t// 넓은 판에서도 올마다 조금씩 다른 쪽으로 튕긴다.
\tnormal = normalize( normal + cross( normal, riderStrand ) * clamp( ( riderLock - 1.0 ) * 0.45, - 0.5, 0.5 ) );
",
    diffuse: "float riderSide = sqrt( max( 1.0 - pow2( dot( riderStrand, directLight.direction ) ), 0.0 ) );
\tfloat riderFacing = saturate( ( dot( geometryNormal, directLight.direction ) + 0.3 ) / 1.3 );
\treflectedLight.directDiffuse += directLight.color * riderFacing * mix( 1.0, riderSide, 0.6 ) * diffuseBRDF * vRiderMark.x;",
    specular: "float riderSlip = ( riderLock - 1.0 ) * 0.10;
\tvec3 riderHalf = normalize( directLight.direction + geometryViewDir );
\tfloat riderFirst = riderLobe( normalize( riderStrand + ( riderSlip - 0.08 ) * geometryNormal ), riderHalf, 110.0 );
\tfloat riderSecond = riderLobe( normalize( riderStrand + ( riderSlip + 0.10 ) * geometryNormal ), riderHalf, 22.0 );
\treflectedLight.directSpecular += irradiance * vRiderMark.x * ( 0.045 * riderFirst + 0.50 * riderSecond * riderShade + 0.006 * riderSecond ) * riderLock;",
    after: "\treflectedLight.indirectDiffuse *= vRiderMark.x;
\treflectedLight.indirectSpecular *= vRiderMark.x * mix( 0.10, 0.42, saturate( 0.5 * riderLock ) );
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
float riderDot( vec2 p ) {
\tvec3 q = fract( vec3( p.xyx ) * vec3( 0.1031, 0.1030, 0.0973 ) );
\tq += dot( q, q.yzx + 33.33 );
\treturn fract( ( q.x + q.y ) * q.z );
}
float riderCloud( vec2 p ) {
\tvec2 i = floor( p ), f = fract( p );
\tf = f * f * ( 3.0 - 2.0 * f );
\treturn mix( mix( riderDot( i ), riderDot( i + vec2( 1.0, 0.0 ) ), f.x ), mix( riderDot( i + vec2( 0.0, 1.0 ) ), riderDot( i + vec2( 1.0, 1.0 ) ), f.x ), f.y );
}
// 한 칸이 무늬의 몇 배인지에 따라 1에서 0으로 줄어든다.
float riderSeen( vec2 p ) {
\tvec2 w = fwidth( p );
\treturn 1.0 - smoothstep( 0.25, 0.7, max( w.x, w.y ) );
}
// 높이(m)와 색의 밝기.
vec2 riderCloth( vec2 p ) {
\tif ( vRiderFabric == 1 ) {
\t\t// 모직: 고르지 않은 보풀과 섞인 실.
\t\tvec2 a = p * 420.0, b = p * vec2( 900.0, 260.0 );
\t\treturn vec2( 0.00028 * riderCloud( a ) * riderSeen( a ), 1.0 + 0.30 * ( riderCloud( b ) - 0.5 ) * riderSeen( b ) + 0.12 * ( riderCloud( p * 60.0 ) - 0.5 ) );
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
\t\tfloat worn = riderCloud( p * vec2( 14.0, 7.0 ) ) - 0.5;
\t\treturn vec2( 0.00016 * rib * riderSeen( a ), 1.0 + 0.28 * ( rib - 0.5 ) * riderSeen( a ) + 0.22 * slub * riderSeen( vec2( p.x * 700.0, p.y * 45.0 ) ) + 0.24 * worn );
\t}
\tif ( vRiderFabric == 4 ) {
\t\t// 나일론: 얇은 천이 잘게 우는 주름.
\t\tvec2 a = p * vec2( 70.0, 110.0 );
\t\treturn vec2( 0.0005 * riderCloud( a + 2.0 * riderCloud( p * 30.0 ) ), 1.0 );
\t}
\tif ( vRiderFabric == 5 ) {
\t\t// 면: 가로세로로 엮은 올.
\t\tvec2 a = p / 0.0011;
\t\tfloat k = riderSeen( a );
\t\treturn vec2( 0.00010 * ( sin( 6.2832 * a.x ) * sin( 6.2832 * a.y ) ) * k, 1.0 + 0.10 * ( riderCloud( p * 500.0 ) - 0.5 ) * riderSeen( p * 500.0 ) );
\t}
\treturn vec2( 0.0, 1.0 );
}
float riderHeight;
";
const WEAVE: &str = "\t// 천의 앞뒤와 옆 가운데 가까운 쪽에서 본 자리로 올을 놓는다.
\tvec2 riderCloths = riderCloth( abs( vRiderOut.x ) > abs( vRiderOut.z ) ? vec2( vRiderRest.z + 0.7, vRiderRest.y ) : vRiderRest.xy );
\triderHeight = riderCloths.x;
\tdiffuseColor.rgb *= riderCloths.y;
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
const FUZZ: &str = "\tif ( vRiderFabric == 1 || vRiderFabric == 2 ) {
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
        ("varying vec3 vRiderRest;\nvarying vec3 vRiderOut;\nflat varying int vRiderFabric;\n", format!("\n\tvRiderRest = position;\n\tvRiderOut = normal;
\tvec4 riderWear = texelFetch( poseTexture, ivec2( {}, gl_InstanceID ), 0 );
\tint riderPart = int( riderBones.w + 0.5 );
\tvRiderFabric = riderPart == 3 ? int( riderWear.y + 0.5 ) : riderPart == 4 ? 5 : riderPart == 5 ? int( riderWear.z + 0.5 ) : 0;", WEAR))
    };
    let turn = "\n\tvec3 riderAlong = vec3( dot( riderX.xyz, riderMark.yzw ), dot( riderY.xyz, riderMark.yzw ), dot( riderZ.xyz, riderMark.yzw ) );
\tvRiderMark.yzw = mat3( modelViewMatrix ) * ( mat3( instanceMatrix ) * riderAlong );";
    let pass = if strands { pass + turn } else { pass };
    let text = swap(plain, "#include <common>", &format!("{INPUTS}{inputs}varying float vRiderRough;\n#include <common>"));
    let text = swap(&text, "#include <color_vertex>", &format!(
        "#include <color_vertex>\n\t{BLEND}\tint riderZone = {} + int( riderBones.w + 0.5 );
\tvec4 riderPaint = texelFetch( poseTexture, ivec2( riderZone, gl_InstanceID ), 0 );
\tvColor.rgb *= riderPaint.rgb;\n\tvRiderRough = riderPaint.a;{pass}", BONES * 3
    ));
    let text = swap(&text, "#include <beginnormal_vertex>", "#include <beginnormal_vertex>
\tobjectNormal = normalize( vec3( dot( riderX.xyz, objectNormal ), dot( riderY.xyz, objectNormal ), dot( riderZ.xyz, objectNormal ) ) );");
    swap(&text, "#include <begin_vertex>", MOVE)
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
    Some(Source { vertex: moved(&plain.vertex, true, name == "rider-hair").into(), fragment: skin.fragment(&plain.fragment).into(), ..plain })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{program::{Lights, Params}, translate};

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
