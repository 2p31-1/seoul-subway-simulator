//! 실사에 맞춰 웹의 셰이더에 더하는 것. 원문을 읽을 때 한 번 고치므로 빌드 때 옮기는 변형과
//! 실행 중에 옮기는 변형이 같다.
use super::program::Source;
use std::{collections::BTreeMap, sync::Arc};

/// 원문에서 한 번만 나오는 자리를 바꾼다. 원문이 달라지면 조용히 지나가지 않고 멈춘다.
pub(super) fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "셰이더 원문에서 찾을 수 없음: {from}");
    text.replacen(from, to, 1)
}

/// 광택이 있는 불투명 재질은 알파에 1에서 광택을 뺀 값을 남긴다. 화면을 합칠 때 `gloss.rs`가
/// 이 값을 읽어 주변을 비춘다. 광택이 없는 재질은 전처럼 1이다.
pub fn chunks(chunks: &mut BTreeMap<String, String>) {
    let at = |chunks: &mut BTreeMap<String, String>, name: &str, from: &str, to: &str| {
        let text = chunks.get_mut(name).unwrap_or_else(|| panic!("셰이더 조각 {name} 없음"));
        *text = swap(text, from, to);
    };
    // 실제 등은 1 m가 넘는 관이다. 점으로 계산하면 바로 앞의 안전문 머리와 기둥이 하얗게 탄다.
    // 약 1.9 m 안쪽에서는 더 밝아지지 않게 한다.
    at(chunks, "lights_pars_begin", "max( pow( lightDistance, decayExponent ), 0.01 )", "max( pow( lightDistance, decayExponent ), 3.2 )");
    // 같은 까닭으로 반사도 점이 아니라 관만큼 퍼진다. 그러지 않으면 대합실의 판벽에 등과 닮지 않은
    // 둥근 얼룩이 뜬다. 반지름 0.7 m의 빛으로 보고 거칠기를 거리에 따라 늘린다(어림). 등의 모양이
    // 비치는 것은 `gloss.rs`가 맡으므로, 반들거리는 재질에서는 점의 반사를 거의 뺀다. 그러지 않으면
    // 비스듬히 본 바닥에 등과 닮지 않은 흰 얼룩이 겹친다.
    at(
        chunks,
        "lights_fragment_begin",
        "\t\tRE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
\t}
\t#pragma unroll_loop_end
#endif
#if ( NUM_SPOT_LIGHTS > 0 ) && defined( RE_Direct )",
        "\t\t#ifdef STANDARD
\t\tmaterial.roughness = sqrt( min( 1.0, lampRough * lampRough + 0.35 / max( length( pointLight.position - geometryPosition ), 0.35 ) ) );
\t\tlampShine = reflectedLight.directSpecular;
\t\t#endif
\t\tRE_Direct( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
\t\t#ifdef STANDARD
\t\treflectedLight.directSpecular = mix( reflectedLight.directSpecular, lampShine, 0.85 * smoothstep( 0.2, 0.45, polish ) );
\t\t#endif
\t}
\t#pragma unroll_loop_end
\t#ifdef STANDARD
\tmaterial.roughness = lampRough;
\t#endif
#endif
#if ( NUM_SPOT_LIGHTS > 0 ) && defined( RE_Direct )",
    );
    at(
        chunks,
        "lights_fragment_begin",
        "\tPointLight pointLight;",
        "\tPointLight pointLight;
\t#ifdef STANDARD
\tfloat lampRough = material.roughness;
\tvec3 lampShine;
\t#endif",
    );
    // 그림자 지도의 가장자리에서 그림자가 칼로 자른 듯 끊기지 않게 한다.
    at(
        chunks,
        "shadowmap_pars_fragment",
        "\t\t\t\t) * 0.2;",
        "\t\t\t\t) * 0.2;
\t\t\t\tvec2 rim = min( shadowCoord.xy, 1.0 - shadowCoord.xy );
\t\t\t\tshadow = mix( 1.0, shadow, smoothstep( 0.0, 0.08, min( rim.x, rim.y ) ) );",
    );
    // 해의 그림자는 막는 물체가 멀수록 가장자리가 흐리다.
    for name in ["shadowmap_pars_vertex", "shadowmap_pars_fragment"] {
        at(
            chunks,
            name,
            "struct DirectionalLightShadow {",
            "struct DirectionalLightShadow {\n\t\t\tfloat shadowSpread;\n\t\t\tfloat shadowSteep;",
        );
    }
    let sun = "\t#if NUM_SUN_LIGHT_SHADOWS > 0\n\t\tfloat getSunShadow(";
    at(chunks, "shadowmap_pars_fragment", sun, &format!("{SOFT}{sun}"));
    at(chunks, "lights_fragment_begin", "getShadow( directionalShadowMap[ i ]", "getSoftShadow( directionalShadowMap[ i ]");
    at(
        chunks,
        "lights_fragment_begin",
        "directionalLightShadow.shadowRadius, vDirectionalShadowCoord[ i ]",
        "directionalLightShadow.shadowRadius, directionalLightShadow.shadowSpread, directionalLightShadow.shadowSteep, vDirectionalShadowCoord[ i ]",
    );
    at(chunks, "roughnessmap_pars_fragment", "#ifdef USE_ROUGHNESSMAP", &format!("uniform float polish;\n{STAIN}#ifdef USE_ROUGHNESSMAP"));
    at(chunks, "roughnessmap_fragment", "float roughnessFactor = roughness;", STAINED);
    // 무늬를 스스로 읽는 재질에는 `sampledDiffuseColor`가 없다. 줄눈의 때는 있는 재질에서만 셈한다.
    at(chunks, "map_fragment", "diffuseColor *= sampledDiffuseColor;", "diffuseColor *= sampledDiffuseColor;\n\t#define STAIN_MAP");
    at(
        chunks,
        "opaque_fragment",
        "gl_FragColor = vec4( outgoingLight, diffuseColor.a );",
        "gl_FragColor = vec4( outgoingLight, diffuseColor.a );
#if defined( OPAQUE ) && defined( STANDARD )
#ifdef WET_MIRROR
\tgl_FragColor.a = 1.0 - max( polish, mirrored );
#else
\tgl_FragColor.a = 1.0 - polish;
#endif
#endif
#ifdef OPAQUE
\tif ( web_wide > 0.0 ) {
#ifdef STANDARD
\t\tgl_FragColor.a += smoothstep( 2.4, 4.8, max( totalEmissiveRadiance.r, max( totalEmissiveRadiance.g, totalEmissiveRadiance.b ) ) );
#else
\t\tgl_FragColor.a += glare * smoothstep( 0.2, 0.8, max( outgoingLight.r, max( outgoingLight.g, outgoingLight.b ) ) );
#endif
\t}
#endif",
    );
    // 환경맵은 맑은 하늘의 그림뿐이다. 구름이 낀 만큼 눈에 보이는 구름의 색으로 바꾼다.
    at(
        chunks,
        "envmap_common_pars_fragment",
        "\t#ifdef ENVMAP_TYPE_PMREM\n",
        "\t#ifdef ENVMAP_TYPE_PMREM\n\t\tuniform vec4 web_clouds;\n\t\tuniform vec2 web_overcast;\n",
    );
    at(chunks, "envmap_physical_pars_fragment", "vec3 getIBLRadiance( const in", "vec3 clearRadiance( const in");
    let next = "\t#ifdef USE_RETROREFLECTION\n\t\tvec3 getIBLRetroRadiance(";
    at(chunks, "envmap_physical_pars_fragment", next, &format!("{OVERCAST}{next}"));
    // HDR 화면에서 흰색보다 밝게 보일 등은 1을 넘는 알파로 표시한다. 광택은 0에서 1 사이만 쓴다. 꺼진 등과
    // 전광판의 어두운 바탕은 표시하지 않는다. HDR이 꺼져 있으면 `web_wide`가 0이라 알파는 전과 같다.
    at(
        chunks,
        "fog_pars_fragment",
        "#ifdef USE_FOG\n\tuniform vec3 fogColor;",
        "#ifdef OPAQUE\nuniform float web_wide;\n#ifndef STANDARD\nuniform float glare;\n#endif\n#endif\n#ifdef USE_FOG\n\tuniform vec3 fogColor;",
    );
}

/// 구름이 비친 빛. 색과 밝기는 `glsl/clouds.frag`의 식 그대로이고, 흐르는 무늬만 그 평균으로 둔다. `web_clouds`는 구름의
/// 색과 무늬의 세기, `web_overcast`는 구름의 몫과 빛의 세기다. 맑으면 몫이 0이라 환경맵의 값이 그대로 나간다.
/// 지평선 밑에는 구름이 없으므로 환경맵의 어두운 땅을 남긴다. 거친 면은 하늘과 땅을 함께 비춰 그 경계가 넓고, 해 쪽의
/// 밝은 데도 퍼진다. 경계의 높이와 퍼지는 비율은 추정이다.
const OVERCAST: &str = "\t#ifdef ENVMAP_TYPE_PMREM
\tvec3 cloudRadiance( const in vec3 d, const in float spread ) {
\t\tfloat high=smoothstep(-.06,.46,d.y);
\t\tfloat sunBreak=pow(max(0.,dot(d,normalize(vec3(.6375,.6157,.4632)))),7.)*mix(1.,.22,spread);
\t\tvec3 clouds=mix(vec3(1.),vec3(.64,.71,.78)+web_clouds.a*.1365,high)+sunBreak*web_clouds.a*.865;
\t\treturn web_clouds.rgb*clouds;
\t}
\t#endif
\tvec3 getIBLRadiance( const in vec3 viewDir, const in vec3 normal, const in float roughness ) {
\t\tvec3 seen = clearRadiance( viewDir, normal, roughness );
\t\t#ifdef ENVMAP_TYPE_PMREM
\t\tif ( web_overcast.x > 0.0 ) {
\t\t\tvec3 d = reflect( - viewDir, normal );
\t\t\td = normalize( mix( d, normal, pow4( roughness ) ) );
\t\t\td = transformDirectionByInverseViewMatrix( d, viewMatrix );
\t\t\tfloat spread = roughness * roughness;
\t\t\tfloat edge = -.175 * ( 1.0 - spread );
\t\t\tfloat reach = mix( .075, 1.0, spread );
\t\t\tfloat above = smoothstep( edge - reach, edge + reach, d.y );
\t\t\tseen = mix( seen, cloudRadiance( d, spread ) * web_overcast.y, web_overcast.x * above );
\t\t}
\t\t#endif
\t\treturn seen;
\t}
";

/// 낮 하늘에서 해 둘레와 지평선이 넓게 하얗게 날아가지 않도록 밝은 쪽을 누른다. 어두운 파란 하늘과 해
/// 자체는 그대로다. 배경에만 쓰고, 반사와 빛은 원래 파노라마를 읽는다. 열차 앞에서 찍은 낮의 영상 287장에서
/// 밝은 쪽 10%의 경계는 216인데 앱은 240을 넘었다. 값은 톤 곡선으로 셈한 어림이다.
pub fn sky(source: Source) -> Source {
    let fragment = swap(&source.fragment, "uniform sampler2D tEquirect;", "uniform sampler2D tEquirect;\n\t\t\t\tuniform float bright;");
    let fragment = swap(
        &fragment,
        "gl_FragColor = texture2D( tEquirect, sampleUV );",
        "gl_FragColor = texture2D( tEquirect, sampleUV );
\t\t\t\t\tfloat light = dot( gl_FragColor.rgb, vec3( 0.2126, 0.7152, 0.0722 ) );
\t\t\t\t\tif ( bright > 0.5 && light > 0.15 ) {
\t\t\t\t\t\tfloat held = 0.15 + ( light - 0.15 ) / ( 1.0 + ( light - 0.15 ) / 0.3 );
\t\t\t\t\t\tfloat disc = clamp( ( light - 60.0 ) / 1940.0, 0.0, 1.0 );
\t\t\t\t\t\tgl_FragColor.rgb *= mix( held, light, disc * disc ) / light;
\t\t\t\t\t}",
    );
    Source { fragment: fragment.into(), ..source }
}

/// 해가 진 뒤의 하늘은 같은 그림을 파랗게 물들여 쓴다. 하얀색이면 원문과 같다. 곱하기만 하면 붉은 데는 끝까지
/// 붉으므로 `backgroundFade`(지평선과 높이 12도 위의 몫)만큼 제 색을 빼고 물들인 색만 남긴다. 밝기는 그대로다.
pub fn tinted_sky(source: Source) -> Source {
    let fragment = swap(&source.fragment, "uniform float backgroundIntensity;", "uniform float backgroundIntensity;\nuniform vec3 backgroundTint;\nuniform vec2 backgroundFade;");
    let fragment = swap(
        &fragment,
        "texColor.rgb *= backgroundIntensity;",
        "texColor.rgb *= backgroundIntensity * backgroundTint;
\tif ( backgroundFade.x > 0.0 ) {
\t\tfloat light = dot( texColor.rgb, vec3( 0.2126, 0.7152, 0.0722 ) );
\t\tfloat lost = mix( backgroundFade.x, backgroundFade.y, smoothstep( 0.0, 0.2, normalize( vWorldDirection ).y ) );
\t\ttexColor.rgb = mix( texColor.rgb, light * backgroundTint, lost );
\t}",
    );
    Source { fragment: fragment.into(), ..source }
}

/// 넓은 면의 옅은 얼룩. 길이와 세기는 `seoul-port`의 `stain.rs`가 정한다. 자리는 카메라가 아니라 땅에
/// 고정된다. 높이를 비스듬히 더해 벽에서도 줄로 늘어나지 않고, 위아래로 겹친 바닥의 무늬도 다르다.
/// 화질 낮음은 해의 그림자가 없는 변형을 쓰므로 이 셈도 함께 빠진다.
const STAIN: &str = "#if defined( STANDARD ) && NUM_DIR_LIGHT_SHADOWS > 0
uniform vec3 groundStain;
uniform vec2 groundWear;
uniform vec3 groundGrime;
float stainHash( vec2 p ) {
\tvec3 q = fract( p.xyx * vec3( 0.1031, 0.1030, 0.0973 ) );
\tq += dot( q, q.yzx + 33.33 );
\treturn fract( ( q.x + q.y ) * q.z );
}
float stainCloud( vec2 p ) {
\tvec2 cell = floor( p );
\tvec2 f = p - cell;
\tf = f * f * ( 3.0 - 2.0 * f );
\treturn 2.0 * mix( mix( stainHash( cell ), stainHash( cell + vec2( 1.0, 0.0 ) ), f.x ), mix( stainHash( cell + vec2( 0.0, 1.0 ) ), stainHash( cell + 1.0 ), f.x ), f.y ) - 1.0;
}
#endif
";
/// 색에 한 번만 곱한다. 투명도와 스스로 내는 빛은 그대로다. `groundWear`가 있으면 벽을 타고 흐른
/// 자국을 더하고 그 자리를 덜 거칠게 한다. 자국의 무늬는 땅의 자리로만 정해 위아래로 이어지되,
/// 짙기를 높이에 따라 바꿔 커튼 주름처럼 끝까지 곧게 이어지지 않게 한다.
/// 자국 하나가 화소보다 작아지는 먼 벽과 비스듬한 벽에서는 떨리지 않게 넓은 얼룩만 남긴다.
/// 0.35는 자국의 평균에 가까운 값이라, 자국이 있어도 벽 전체의 밝기는 거의 그대로다.
///
/// `groundGrime`은 줄눈의 때, 천장의 물 자국, 칠한 철의 녹이다. 줄눈은 무늬가 그 둘레의 평균색과 다른
/// 자리로 찾으므로, 멀어져 무늬가 뭉개지면 때도 함께 사라진다. 물 자국과 녹은 한 점이 화소보다 작아지는
/// 거리에서 옅어진다. 녹은 부재의 두 끝에 더 많다. 끝은 상자와 막대로 놓는 재질(`STAIN_MOULD`)에서만 안다.
const STAINED: &str = "float roughnessFactor = roughness;
#if defined( STANDARD ) && NUM_DIR_LIGHT_SHADOWS > 0
\tif ( groundStain.z > 0.0 ) {
\t\tvec3 stained = cameraPosition - vViewPosition * mat3( viewMatrix );
\t\tvec2 at = stained.xz + stained.y * vec2( 0.83, 0.56 );
\t\tdiffuseColor.rgb *= 1.0 + groundStain.z * ( 0.61 * stainCloud( at / groundStain.x ) + 0.39 * stainCloud( at.yx / groundStain.y + 19.7 ) );
\t\tif ( groundWear.x + groundWear.y + groundGrime.x + groundGrime.y + groundGrime.z > 0.0 ) {
#ifdef FLAT_SHADED
\t\t\tvec3 facing = normalize( cross( dFdx( vViewPosition ), dFdy( vViewPosition ) ) );
#else
\t\t\tvec3 facing = normalize( vNormal );
#endif
\t\t\tfloat wall = 1.0 - smoothstep( 0.35, 0.75, abs( inverseTransformDirection( facing, viewMatrix ).y ) );
\t\t\tfloat far = length( vViewPosition );
\t\t\tfloat pixel = 0.0012 * far * far / max( abs( dot( facing, vViewPosition ) ), 0.02 * far );
\t\t\tif ( groundWear.x + groundWear.y > 0.0 ) {
\t\t\tvec2 fine = wall * ( 1.0 - smoothstep( vec2( 0.12, 0.035 ), vec2( 0.4, 0.12 ), vec2( pixel ) ) );
\t\t\tfloat wide = stainCloud( stained.xz / 2.3 + stained.y * vec2( 0.31, 0.22 ) + 7.3 );
\t\t\tfloat trail = stainCloud( stained.xz / 0.37 + stained.y * 0.06 ) * fine.x;
\t\t\tif ( fine.y > 0.0 ) trail += 0.7 * stainCloud( stained.xz / 0.11 + stained.y * 0.17 + 3.1 ) * fine.y;
\t\t\ttrail *= 0.55 + 0.75 * stainCloud( stained.xz / 0.9 + stained.y * vec2( 0.95, -0.7 ) + 11.9 );
\t\t\tfloat damp = smoothstep( -0.3, 0.6, 0.55 * wide + 0.55 * trail );
\t\t\tdiffuseColor.rgb *= 1.0 + vec3( 0.90, 0.96, 1.0 ) * groundWear.x * ( 0.35 - damp ) * wall;
\t\t\troughnessFactor -= groundWear.y * damp;
\t\t\t}
#ifdef STAIN_MAP
\t\t\tif ( groundGrime.x > 0.0 ) {
\t\t\t\tfloat even = dot( textureLod( map, vMapUv, 5.0 ).rgb, vec3( 0.3333 ) );
\t\t\t\tfloat joint = smoothstep( 0.12, 0.5, abs( dot( sampledDiffuseColor.rgb, vec3( 0.3333 ) ) - even ) / max( even, 0.02 ) );
\t\t\t\tjoint *= groundGrime.x * ( 0.6 + 0.6 * stainCloud( at / 0.8 + 5.1 ) );
\t\t\t\tdiffuseColor.rgb *= 1.0 - vec3( 0.86, 0.94, 1.0 ) * joint;
\t\t\t\troughnessFactor += joint;
\t\t\t}
#endif
\t\t\tif ( groundGrime.y > 0.0 ) {
\t\t\t\tfloat over = inverseTransformDirection( facing * sign( dot( facing, vViewPosition ) ), viewMatrix ).y;
\t\t\t\tfloat under = smoothstep( 0.55, 0.9, - over ) * ( 1.0 - smoothstep( 0.5, 1.6, pixel ) );
\t\t\t\tif ( under > 0.0 ) {
\t\t\t\t\tfloat pool = 0.68 * stainCloud( stained.xz / 1.7 + 2.9 ) + 0.32 * stainCloud( stained.xz / 0.43 + 8.7 ) * ( 1.0 - smoothstep( 0.12, 0.4, pixel ) );
\t\t\t\t\tfloat wet = smoothstep( 0.2, 0.42, pool );
\t\t\t\t\tfloat rim = wet * ( 1.0 - smoothstep( 0.42, 0.6, pool ) );
\t\t\t\t\tfloat dust = 0.5 + 0.5 * stainCloud( stained.xz / 4.1 + 13.3 );
\t\t\t\t\tdiffuseColor.rgb *= 1.0 - groundGrime.y * under * ( vec3( 0.55, 0.78, 1.0 ) * ( 0.5 * wet + 0.5 * rim ) + 0.4 * dust );
\t\t\t\t}
\t\t\t}
\t\t\tif ( groundGrime.z > 0.0 ) {
\t\t\t\tvec2 spot = stained.xz + stained.y * vec2( 0.71, -0.53 );
\t\t\t\tfloat bloom = 0.6 * stainCloud( spot / 0.55 + 4.3 ) + 0.4 * stainCloud( spot / 0.13 + 9.1 ) * ( 1.0 - smoothstep( 0.03, 0.1, pixel ) );
#ifdef STAIN_MOULD
\t\t\t\tif ( abs( vScale.x - 1.0 ) + abs( vScale.y - 1.0 ) + abs( vScale.z - 1.0 ) > 0.001 ) {
\t\t\t\t\tvec3 rest = ( 0.5 - abs( vMould ) ) * vScale;
\t\t\t\t\tfloat tip = rest.z;
\t\t\t\t\tif ( vScale.x > vScale.z ) tip = rest.x;
\t\t\t\t\tif ( vScale.y >= max( vScale.x, vScale.z ) ) tip = rest.y;
\t\t\t\t\tbloom += 0.38 * step( -0.001, tip ) * ( 1.0 - smoothstep( 0.0, 0.35, tip ) );
\t\t\t\t}
#endif
\t\t\t\tfloat rust = groundGrime.z * smoothstep( 0.42, 0.72, bloom ) * ( 1.0 - smoothstep( 0.2, 0.8, pixel ) );
\t\t\t\tdiffuseColor.rgb = mix( diffuseColor.rgb, 0.35 * diffuseColor.rgb + vec3( 0.105, 0.045, 0.019 ), rust );
\t\t\t\troughnessFactor += 0.4 * rust;
\t\t\t}
\t\t}
\t}
#endif";

/// 막는 물체를 받는 면에서 떨어진 거리로 세 층으로 나누고, 층마다 해의 원반이 번지는 만큼 흐린다.
/// 지도에는 해에 가장 가까운 면만 있으므로, 비교하는 깊이를 해 쪽으로 옮기면 그보다 먼 물체만 남는다.
/// 층의 경계와 반지름은 원래 반지름의 배수다. 한 변 76 m의 지도에서 경계는 약 18 m와 45 m다.
/// 먼 층은 멀리 떨어진 것만 비교하므로, 넓게 읽어도 비탈진 면이 스스로를 가리지 않는다. 가까운 층은 면의
/// 기울기를 따라 비교하고, 그 기울기는 해가 비스듬히 스치는 면에서 `shadowSteep`까지로 묶는다. 낮에는 2.5다.
/// `shadowSpread`가 음수이면 거리에 따라 흐리지 않고 다섯 번만 읽되, 기울기는 똑같이 따른다. 0이면 실내다.
/// 지도의 가장자리에서는 `SHADE_RIM`의 폭에 걸쳐 그림자가 옅어진다. 땅은 6 m이고 열차는 `TRAIN_RIM`이다.
const SOFT: &str = "\t#ifndef SHADE_RIM
\t\t#define SHADE_RIM 0.08
\t#endif
\t#if defined( SHADOWMAP_TYPE_PCF ) && NUM_DIR_LIGHT_SHADOWS > 0
\t\tfloat getSoftShadow( sampler2DShadow shadowMap, vec2 shadowMapSize, float shadowIntensity, float shadowBias, float shadowRadius, float shadowSpread, float shadowSteep, vec4 shadowCoord ) {
\t\t\tif ( shadowSpread == 0.0 ) return getShadow( shadowMap, shadowMapSize, shadowIntensity, shadowBias, shadowRadius, shadowCoord );
\t\t\tvec3 at = shadowCoord.xyz / shadowCoord.w;
\t\t\t// 받는 면의 기울기. 비스듬한 면을 넓게 읽어도 제 몸에 걸리지 않게 비교하는 깊이를 면을 따라 옮긴다.
\t\t\tvec3 across = dFdx( at );
\t\t\tvec3 down = dFdy( at );
\t\t\tfloat area = across.x * down.y - across.y * down.x;
\t\t\tvec2 slope = vec2( 0.0 );
\t\t\tif ( abs( area ) > 1e-14 ) slope = vec2( down.y * across.z - across.y * down.z, across.x * down.z - down.x * across.z ) / area;
\t\t\tslope *= min( 1.0, shadowSteep / ( abs( shadowSpread ) * max( length( slope ), 1e-9 ) ) );
\t\t\tat.z += shadowBias - 0.75 * length( slope ) / shadowMapSize.x;
\t\t\tvec2 rim = min( at.xy, 1.0 - at.xy );
\t\t\tfloat edge = min( rim.x, rim.y );
\t\t\tif ( edge <= 0.0 || at.z > 1.0 ) return 1.0;
\t\t\tvec2 radius = shadowRadius / shadowMapSize;
\t\t\tfloat reach = radius.x / shadowSpread;
\t\t\tfloat noise = interleavedGradientNoise( gl_FragCoord.xy );
\t\t\tfloat phi = noise * PI2;
\t\t\tfloat shade = 0.0;
\t\t\tif ( shadowSpread < 0.0 ) {
\t\t\t\tfor ( int i = 0; i < 5; i ++ ) {
\t\t\t\t\tvec2 aside = vogelDiskSample( i, 5, phi ) * radius;
\t\t\t\t\tshade += 0.2 - 0.2 * texture( shadowMap, vec3( at.xy + aside, at.z + dot( slope, aside ) ) );
\t\t\t\t}
\t\t\t\treturn mix( 1.0, 1.0 - shade * smoothstep( 0.0, SHADE_RIM, edge ), shadowIntensity );
\t\t\t}
\t\t\tfor ( int i = 0; i < 5; i ++ ) {
\t\t\t\t// 층의 경계를 표본마다 흩어 놓는다. 한 자리에 두면 그늘 속에 밝은 줄이 생긴다.
\t\t\t\tfloat part = 0.7 + 0.6 * fract( noise + 0.2 * float( i ) );
\t\t\t\tfloat middle = at.z - 1.6 * part * reach;
\t\t\t\tfloat distant = at.z - 4.0 * part * reach;
\t\t\t\tvec2 aside = vogelDiskSample( i, 5, phi ) * radius;
\t\t\t\tvec2 spot = at.xy + aside;
\t\t\t\tshade += 0.2 * ( texture( shadowMap, vec3( spot, middle ) ) - texture( shadowMap, vec3( spot, at.z + dot( slope, aside ) ) ) );
\t\t\t\tspot = at.xy + vogelDiskSample( i, 5, phi + 1.3 ) * radius * 2.6;
\t\t\t\tshade += 0.2 * ( texture( shadowMap, vec3( spot, distant ) ) - texture( shadowMap, vec3( spot, middle ) ) );
\t\t\t}
\t\t\tfor ( int i = 0; i < 8; i ++ ) {
\t\t\t\tfloat distant = at.z - 4.0 * ( 0.7 + 0.6 * fract( noise + 0.125 * float( i ) ) ) * reach;
\t\t\t\tvec2 spot = at.xy + vogelDiskSample( i, 8, phi + 2.6 ) * radius * 6.0;
\t\t\t\tshade += 0.125 * ( 1.0 - texture( shadowMap, vec3( spot, distant ) ) );
\t\t\t}
\t\t\tfloat shadow = 1.0 - clamp( shade, 0.0, 1.0 ) * smoothstep( 0.0, SHADE_RIM, edge );
\t\t\treturn mix( 1.0, shadow, shadowIntensity );
\t\t}
\t#endif
";

/// 앱에만 있는 재질. three.js의 원문에서 만든다.
pub fn own(kind: &str, name: &str) -> Option<Source> {
    let plain = super::program::LIBRARY.library.get(kind)?.clone();
    match name {
        "seoul-clipped" => super::program::written(kind, "seoul-canopy").map(super::clipped::leaves),
        "seoul-grass" => Some(Source { fragment: super::season::grass(&plain.fragment).into(), ..plain }),
        "seoul-tunnel-lamp" => Some(tunnel_lamp(plain)),
        "seoul-street-lamp" => Some(street_lamp(plain)),
        "seoul-bark" => Some(super::season::bark(plain)),
        "seoul-leaves" => Some(super::season::leaves(plain)),
        "seoul-twigs" => Some(super::season::twigs(plain)),
        "seoul-lawn" => Some(super::season::lawn(plain)),
        "seoul-yard-ballast" => {
            // 돌 모형이 가까이에서만 덮이므로 그늘을 본선보다 옅게 한다.
            let yard = yard_ballast(plain).crevices();
            let yard = Source { fragment: swap(&yard.fragment, "mix(.42,1.22,", "mix(.6,1.12,").into(), ..yard };
            Some(stone_light(yard, "abs(vYardAcross)", BED_SHARE))
        }
        "seoul-floor-ballast" => Some(floor_ballast(plain, false)),
        "seoul-shoulder-ballast" => Some(floor_ballast(plain, true)),
        _ => None,
    }
}

/// 자갈 바닥이 돌의 모형과 같은 빛을 받게 한다. 모형은 보는 쪽을 향한 면이 많이 보이고 그늘진 틈이 있어, 납작한 바닥과
/// 견주면 해를 등질 때는 같고 마주 볼 때는 어두우며, 낮게 스치는 전조등에는 훨씬 밝다. 그 평균을 네 가지로 셈한다.
///
/// 노멀을 눈 쪽으로 눕히고, 곧은 빛의 경계를 무르게 하며, 비스듬히 볼수록 돌의 밝은 끝만 보이는 만큼 밝히고, 역광의
/// 옅은 흰 윤을 더한다. 값은 `ballast/heap.rs`의 돌을 2~100 m에서 본 셈에 맞췄고 사진에서 잰 것이 아니다.
/// 이렇게 무르게 하면 가까운 바닥의 굴곡도 옅어진다. 노멀 맵이 옆으로 기운 몫은 평균이 0이므로, 그것만 곧은 빛에 더해
/// 평균 밝기를 바꾸지 않고 되돌린다. 멀어지면 밉맵에서 저절로 사라진다. 돌을 끄고 볼 때의 입체감이 여기서 온다.
///
/// 틈의 그늘(`glsl/occlusion.frag`)은 울퉁불퉁한 돌에만 지고 납작한 바닥에는 지지 않는다. 그 평균을 같은 거리에서 바닥에도
/// 넣는다. 화질 낮음에는 그 그늘과 해의 그림자가 함께 없다. 곧은 빛의 세기는 곡산 +700 m의 낮, 흐린 날, 밤, 반대 방향의
/// 화면에서 두 선로 사이의 자갈을 재어 고쳤다. 저녁은 재지 않았다.
///
/// 새 그림은 읽지 않는다. `across`는 선로 가운데에서의 거리, `share`는 가운데와 어깨의 밝기다.
fn stone_light(source: Source, across: &str, share: &str) -> Source {
    let swaps = [
        ("#include <lights_physical_pars_fragment>", format!("#include <lights_physical_pars_fragment>\n{STONES}")),
        (
            "#include <color_fragment>",
            format!(
                "#include <color_fragment>
  {{
    float outer=smoothstep(1.,1.28,{across});
    float skim=exp2(-20.*max(dot(normalize(vViewPosition),(viewMatrix*vec4(0.,1.,0.,0.)).xyz),0.));
    diffuseColor.rgb*={share}*(1.+mix(.131,.245,outer)*skim);
    #if NUM_DIR_LIGHT_SHADOWS > 0
    diffuseColor.rgb*=1.-.065*(1.-smoothstep(20.,46.,vViewPosition.z));
    #endif
  }}"
            ),
        ),
        ("#include <lights_physical_fragment>", format!("{FACING}\n#include <lights_physical_fragment>")),
    ];
    let fragment = swaps.iter().fold(source.fragment.to_string(), |text, (from, to)| swap(&text, from, to));
    Source { fragment: fragment.into(), ..source }
}
/// 본선과 옆 선로의 바닥. 넓은 바닥은 이 몫이 `ballast/section.rs`의 `FLOOR`에 이미 들어 있다.
const BED_SHARE: &str = "mix(.91,.86,outer)";
/// 비와 눈이 덮는 몫은 눕히기 앞의 노멀로 이미 셈했다.
const FACING: &str = "{
    vec3 skyward=(viewMatrix*vec4(0.,1.,0.,0.)).xyz;
    vec3 seen=normalize(vViewPosition);
    stoneRelief=normal-nonPerturbedNormal*dot(normal,nonPerturbedNormal);
    normal=normalize(normal+.728*(seen-skyward*dot(seen,skyward)));
  }";
const STONES: &str = "vec3 stoneRelief = vec3( 0.0 );
#undef RE_Direct
#define RE_Direct RE_Direct_Stones
void RE_Direct_Stones( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
  vec3 before=reflectedLight.directDiffuse;
  RE_Direct_Physical( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
  float facing=dot(geometryNormal,directLight.direction);
  float high=max(dot(directLight.direction,(viewMatrix*vec4(0.,1.,0.,0.)).xyz),0.);
  float loose=.508*(1.+.85*high);
  float lit=.5*(facing+sqrt(facing*facing+loose*loose));
  float taken=max(.75*(1.-.46*high)*lit+.45*dot(stoneRelief,directLight.direction),0.);
  float edge=1.-saturate(dot(geometryViewDir,normalize(directLight.direction*1.0001+geometryViewDir)));
  float turned=.04+.96*edge*edge*edge*edge*edge;
  reflectedLight.directDiffuse=before+taken*(1.-turned)*directLight.color*BRDF_Lambert(material.diffuseContribution);
  reflectedLight.directSpecular+=.095*turned*lit*directLight.color;
}";

/// 구내와 발치의 돌 틈. 지면 무늬를 40장마다 다시 세고 자갈은 3/8배라 15회마다 이어져야 한다.
/// 굵은 얼룩 둘을 이 주기의 정수배로 놓는다. 구로 27484·세류 27563의 바깥 흙은 밝은 돌 사이로
/// 드러나므로 낱돌 명암과 노선색을 남기고 틈을 물들인다. 색과 그늘의 세기는 추정이다.
fn floor_ballast(plain: Source, soil: bool) -> Source {
    let edge = if soil {
        "float soil=smoothstep(-.09,.18,stretch+.8*heap+.55*(.40-grain));
      diffuseColor.rgb*=mix(vec3(1.),vec3(.88,.77,.63),soil);"
    } else {
        ""
    };
    let grain = format!(
        "#include <map_fragment>
    {{
      float grain=sampledDiffuseColor.g;
      float stonePixel=max(fwidth(vMapUv.x),fwidth(vMapUv.y))*4.15;
      float near=1.-smoothstep(.02,.09,stonePixel);
      float deep=mix(.45,1.22,smoothstep(.17,.50,grain));
      vec2 wide=vec2(5.*vMapUv.x+3.*vMapUv.y,4.*vMapUv.y-3.*vMapUv.x)/15.;
      vec2 wider=vec2(vMapUv.y-vMapUv.x,vMapUv.x+vMapUv.y)/15.;
      float heap=texture2D(map,wide).g-.40,stretch=texture2D(map,wider).g-.40;
      float light=(1.+(.60-.23*near)*heap+.32*stretch)*mix(1.,deep,near);
      diffuseColor.rgb*=vec3(1.035,1.085,1.16)*light;
      {edge}
    }}"
    );
    let fragment = swap(&plain.fragment, "#include <map_fragment>", &grain);
    stone_light(Source { fragment: fragment.into(), ..plain }, "9.", "1.")
}

/// 굴의 벽등. 멀리서 한 화소보다 가늘어지면 화면에서 사라지지만, 운전실 영상에서는 밝은 점으로
/// 200 m 넘게 이어진다. 화면 높이의 1/340보다 작아지지 않게 등을 키운다. 이 크기는 어림이다.
fn tunnel_lamp(plain: Source) -> Source {
    let vertex = swap(
        &plain.vertex,
        "#include <begin_vertex>",
        "#include <begin_vertex>
  #ifdef USE_INSTANCING
  {
    float away=max(0.,-(viewMatrix*modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).z);
    float least=away*.0058/projectionMatrix[1][1];
    transformed.x*=max(1.,least/length(instanceMatrix[0].xyz));
    transformed.y*=max(1.,least/length(instanceMatrix[1].xyz));
  }
  #endif",
    );
    Source { vertex: vertex.into(), ..plain }
}

/// 가로등과 그 바닥의 불빛. `lampTurn`은 꺼진 밝기, 켜진 밝기, 켜진 몫이다. 등마다 자리에서 얻은 만큼 늦게 켜지기
/// 시작해 전체의 3분의 1 동안 밝아진다. 자리에 따라 매끄럽게 달라지므로 등과 그 불빛이 함께 켜진다.
fn street_lamp(plain: Source) -> Source {
    let vertex = swap(
        &plain.vertex,
        "#include <color_vertex>",
        "#include <color_vertex>
  #if defined( USE_INSTANCING ) && defined( USE_INSTANCING_COLOR )
  {
    vec2 lampSpot=(modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).xz;
    float lampLate=.5+.25*(sin(dot(lampSpot,vec2(.11,.07)))+sin(dot(lampSpot,vec2(-.06,.13))));
    vColor.rgb*=mix(lampTurn.x,lampTurn.y,smoothstep(0.,1.,lampTurn.z*3.-lampLate*2.));
  }
  #endif",
    );
    Source { vertex: format!("uniform vec3 lampTurn;\n{vertex}").into(), ..plain }
}

/// 옆 선로의 노반. 상자를 선로 길이로 늘여 깔므로 무늬 자리를 지도의 미터로 다시 잡고,
/// 레일 옆의 녹은 본선의 자갈(`seoul-ballast`)과 같게 물들인다.
/// 레일의 녹은 평평한 윗면에만 진다. 막힌 끝의 비탈까지 녹 두 줄이 흘러내렸다.
fn yard_ballast(plain: Source) -> Source {
    let vertex = format!("varying float vYardAcross;\n{}", plain.vertex);
    let vertex = swap(
        &vertex,
        "#include <uv_vertex>",
        "#include <uv_vertex>
  vYardAcross=0.;
  #ifdef USE_INSTANCING
  vYardAcross=normal.y>.99?position.x*length(instanceMatrix[0].xyz):9.;
  vec3 yardAt=mat3(instanceMatrix)*position+mod(instanceMatrix[3].xyz,4.15);
  vec2 yardLay=abs(normal.y)>.5?yardAt.xz:vec2(dot(yardAt.xz,normalize(instanceMatrix[2].xz)),yardAt.y);
  vMapUv=yardLay/4.15;
  vNormalMapUv=vMapUv;
  #endif",
    );
    let fragment = format!("varying float vYardAcross;\n{}", plain.fragment);
    let fragment = swap(
        &fragment,
        "#include <map_fragment>",
        "#include <map_fragment>
  {
    float grain=sampledDiffuseColor.g;
    float railDistance=abs(abs(vYardAcross)-.751);
    float stain=1.-smoothstep(.035,.34,railDistance+.14*(grain-.3));
    float foot=1.-smoothstep(.026,.13,railDistance);
    diffuseColor.rgb=(diffuseColor.rgb*.98+.011)*mix(mix(vec3(.93,.84,.74),vec3(1.10,1.10,1.09),smoothstep(1.,1.28,abs(vYardAcross))),vec3(.96,.67,.50),stain)*(1.-.32*foot);
  }",
    );
    Source { vertex: vertex.into(), fragment: fragment.into(), ..plain }
}

/// 자갈 사진은 그늘까지 밝아 고운 모래처럼 보인다. 돌 틈을 어둡게 하고 돌마다의 밝기를 벌린다. 한 화소에 돌이 여럿
/// 드는 먼 곳에서는 사진이 평균색으로 뭉개지므로, 더 큰 얼룩을 같은 사진에서 얻어 거칠기를 이어 간다. 사진의 초록
/// 값은 가운데가 0.39, 열에 여덟이 0.20~0.62다. 세기는 추정이다.
const CREVICES: &str = "float grain=sampledDiffuseColor.g;
    float stoneNear=1.-smoothstep(.02,.09,max(fwidth(vMapUv.x),fwidth(vMapUv.y))*4.15);
    {
      float near=stoneNear;
      float deep=mix(.42,1.22,smoothstep(.17,.50,grain));
      diffuseColor.rgb*=mix(1.,deep,near);
      vec2 wide=vec2(vMapUv.x*.31+vMapUv.y*.17,vMapUv.y*.29-vMapUv.x*.19);
      vec2 wider=vec2(vMapUv.y*.071-vMapUv.x*.043,vMapUv.x*.067+vMapUv.y*.037);
      float heap=texture2D(map,wide).g-.40,stretch=texture2D(map,wider).g-.40;
      diffuseColor.rgb*=1.+(.55-.25*near)*heap+.40*stretch;
    }";
trait Crevices {
    fn crevices(self) -> Self;
}
impl Crevices for Source {
    fn crevices(self) -> Self {
        Self { fragment: swap(&self.fragment, "float grain=sampledDiffuseColor.g;", CREVICES).into(), ..self }
    }
}

/// 열차에서 해의 그림자가 지도의 가장자리로 옅어지는 폭. 한 변 76 m의 지도에서 18 m다. 지붕이나 건물의 그늘에 선
/// 열차가 다가올 때, 볕을 받다가 6 m 만에 어두워지지 않게 한다. 눈은 가장자리에서 19 m(0.25) 안쪽이라, 우리 차와
/// 운전실의 그늘은 전과 같다(`lighting.rs`의 `extent`와 `aim`).
const TRAIN_RIM: f64 = 0.24;

/// 이름으로 찾는 원문을 고친다.
pub fn source(name: &str, source: Source) -> Source {
    let made = dressed(name, source);
    if !name.starts_with("rail-v3-") && !matches!(name, "intercity" | "intercity-rear") {
        return made;
    }
    Source { fragment: format!("#define SHADE_RIM {TRAIN_RIM}\n{}", made.fragment).into(), ..made }
}

fn dressed(name: &str, source: Source) -> Source {
    match name {
        // 상자와 막대의 크기를 알므로 녹이 두 끝에 모인다.
        "built-surface-v1" => Source { fragment: format!("#define STAIN_MOULD\n{}", source.fragment).into(), ..source },
        // 침목 폭 안의 돌은 갈색이고 어깨의 돌은 밝은 회색이다. 값은 `ballast/section.rs`의 INNER, OUTER와 같다.
        // 거칠기도 돌 하나가 화소보다 작아지는 데서는 돌의 모형(0.95)과 같게 둔다.
        "seoul-ballast" => stone_light(Source {
            fragment: swap(
                &swap(&source.fragment, "roughnessFactor-=.19*smoothstep", "roughnessFactor-=.19*stoneNear*smoothstep"),
                "mix(vec3(.99,1.,1.05),vec3(.96,.67,.50),stain)",
                "mix(mix(vec3(.93,.84,.74),vec3(1.10,1.10,1.09),smoothstep(1.,1.28,across)),vec3(.96,.67,.50),stain)",
            )
            .into(),
            ..source
        }
        .crevices(), "across", BED_SHARE),
        // 기지의 자갈도 본선의 사진이다. 한 장이 4.15 m만 한 땅이다.
        "depot ballast" => Source { vertex: swap(&source.vertex, "*0.58;", "/4.15;").into(), ..source },
        "floor-mirror-v2" => Source {
            // 더하는 빛은 그대로이고, 등이 비친 만큼을 알파에 남긴다(`material.rs`의 `sheen`).
            // 윤이 덜한 돌(세기 1, 2)의 등은 사진(공항철도 서울역 18713, 26714, 디지털미디어시티 24642)에서
            // 흐린 얼룩으로만 보인다. 잘 닦인 돌(세기 3)은 그대로 둔다.
            vertex: swap(&source.vertex, "(2.5-.5*strength)", "(1.+1.7*max(3.-strength,0.))").into(),
            fragment: swap(
                &swap(&source.fragment, "(2.5-.5*vMirrorSize.w)", "(1.+1.7*max(3.-vMirrorSize.w,0.))"),
                "vMirrorSize.w*2.6,1.4)*lit.x*lit.y,1.);",
                "vMirrorSize.w*2.6,1.4)*pow(min(vMirrorSize.w/3.,1.),1.5),lit.x*lit.y);",
            )
            .into(),
            ..source
        },
        // 녹은 레일이 앉는 자리마다 좁게 진다(경춘선 xd6NO3G6Lh8의 1374, 1392, 1551초, 경강선 y1SC3C0GhiI의
        // 2400초). 분기기의 침목은 두 선로에 걸쳐 길다. 길어진 만큼 자리를 벌려 레일 넷에 맞춘다.
        "weathered-sleeper" => {
            let vertex = swap(&source.vertex, "vTie.x*=length(instanceMatrix[0].xyz);", "vTie.x*=length(instanceMatrix[0].xyz);vTieSpread=max(length(instanceMatrix[0].xyz)-2.47,0.)*.5;");
            let vertex = swap(&vertex, "vTiePatch=vec3(0.);", "vTiePatch=vec3(0.);vTieSpread=0.;");
            let text = swap(
                &source.fragment,
                "float distanceToSeat=abs(abs(vTie.x)-.751);",
                "float distanceToSeat=min(abs(abs(vTie.x)-.751-vTieSpread),abs(abs(vTie.x)-abs(.751-vTieSpread)));",
            );
            let text = swap(&text, "distanceToSeat+.21*(pore-.2)+.46*(dust-.2)", "distanceToSeat+.10*(pore-.2)+.20*(dust-.2)");
            let text = swap(&text, "smoothstep(.08,.47,bleed)", "smoothstep(.07,.27,bleed)");
            let text = swap(&text, "smoothstep(.04,.38,abs(vTie.x)+", "smoothstep(.04,.38,abs(abs(vTie.x)-vTieSpread)+");
            Source { vertex: format!("varying float vTieSpread;\n{vertex}").into(), fragment: format!("varying float vTieSpread;\n{text}").into(), ..source }
        }
        // 먼 선로. 가까운 자갈을 멀리서 본 평균색이다. 영상(xd6NO3G6Lh8의 1374초, y1SC3C0GhiI의 2400초)에서
        // 어깨는 회색(빨강/초록 1.06~1.17)이고 궤간만 갈색(1.32~1.41)이다. 전에는 어깨까지 적갈색이었다.
        "seoul-distant-corridor" => Source {
            fragment: swap(
                &swap(&source.fragment, "vec3(.19,.155,.126),vec3(.098,.076,.062)", "vec3(.180,.156,.143),vec3(.125,.121,.123)"),
                "vec3(.12,.099,.076)*rail",
                "vec3(.112,.097,.089)*rail",
            )
            .into(),
            ..source
        },
        "intercity" | "intercity-rear" => Source {
            vertex: swap(&swap(&source.vertex, STOCK, SPOT.0), "vStock=railFinish.xyz;", SPOT.1).into(),
            fragment: swap(
                &swap(&source.fragment, STOCK, GRAIN),
                LAMP,
                // 뒤에서는 후미등이다. `express/parts.rs`의 FRONT와 TAIL의 세기다.
                &format!("{LAMP}{}", if name == "intercity" { ROOM.into() } else { swap(&swap(ROOM, "*7.5;", "*5.;"), TAIL_ONLY, "") }),
            )
            .into(),
            ..source
        },
        "depot grass" => Source { fragment: super::season::grass(&source.fragment).into(), ..source },
        "seoul-canopy" => Source {
            fragment: super::season::canopy(&source.fragment).into(),
            ..source
        },
        "seoul-terrain" => Source { fragment: super::season::ground(&ground(&source.fragment)).into(), ..source },
        "seoul-blocks-day-v5" | "seoul-blocks-lit-v5" => {
            let text = bricks(&source.fragment);
            let text = if name == "seoul-blocks-lit-v5" { gilded(&waking(&text)) } else { text };
            Source { vertex: swap(&source.vertex, "void main() {", WALL_PLACE).into(), fragment: text.into(), ..source }
        }
        // 먼 건물의 창은 불이 켜지는 창을 고르던 값의 문턱을 내려, 값이 큰 창부터 켠다. 다 켜지면 전과 같은 창이다.
        "distant-seoul" => {
            let text = swap(&source.fragment, "step(.58,occupancy)", "step(.58+.42*windowDark,occupancy)");
            let text = swap(&text, "mix(.018+.29*step(.70,cluster),", "mix(.018*(1.-windowDark)+.29*step(.70+.30*windowDark,cluster),");
            Source { fragment: format!("uniform float windowDark;\n{text}").into(), ..source }
        }
        "seoul-icons" => {
            let text = swap(&source.fragment, "smoothstep(.72,.79,lit)", "smoothstep(.72+.28*windowDark,.79+.28*windowDark,lit)");
            let text = swap(&text, "smoothstep(.61,.99,occupied)", "smoothstep(.61+.39*windowDark,.99+.39*windowDark,occupied)");
            let text = swap(&text, "mix(vec3(.012,.018,.03),", "mix(vec3(.012,.018,.03)*(1.-windowDark),");
            let text = swap(&text, "mix(vec3(.112,.11,.103),", "mix(vec3(.112,.11,.103)*(1.-windowDark),");
            Source { fragment: format!("uniform float windowDark;\n{text}").into(), ..source }
        }
        "Street paving" => {
            let text: Arc<str> = super::wet::puddles(&source.fragment).into();
            let worn = "*max(.31,age)*(1.-.48*rainFilm);";
            let text = swap(&text, worn, &format!("{worn}\n{}", slab_side("dirt")));
            Source { fragment: textured(&text, "roughnessFactor=mix(roughnessFactor+.13*grit,", ASPHALT).into(), ..source }
        }
        "Street markings" => Source { fragment: super::wet::puddles(&source.fragment).into(), ..source },
        "Sidewalk pavers" => Source { fragment: pavers(&source.fragment).into(), ..source },
        "rail-v3-glass" => Source { fragment: frost(&source.fragment).into(), ..source },
        "rail-v3-body" => Source { fragment: dark_cab(&source.fragment).into(), ..source },
        "rail-v3-atlas" | "rail-v3-screen" => Source { fragment: cab_prints(&source.fragment).into(), ..source },
        _ => source,
    }
}

/// 배경 열차의 등.
const LAMP: &str = "if(vStock.z>40.)totalEmissiveRadiance=diffuseColor.rgb*(vStock.z>100.?1.:vStock.z>60.?.5:.3);";
const STOCK: &str = "varying vec3 vStock;";
/// 차 안의 자리. 때와 창의 밝기를 자세한 모형처럼 높이로 정한다.
const SPOT: (&str, &str) = ("varying vec3 vStock; varying vec3 vSpot;", "vStock=railFinish.xyz; vSpot=position;");
/// `express.glsl`과 같은 무늬.
const GRAIN: &str = "varying vec3 vStock; varying vec3 vSpot;
float speck(vec2 p){
  vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));
  q+=dot(q,q.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
float cloud(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(speck(i),speck(i+vec2(1.,0.)),f.x),mix(speck(i+vec2(0.,1.)),speck(i+vec2(1.)),f.x),f.y);
}";
/// 간단한 간선열차의 아랫도리의 때와 객실이 비치는 창(`intercity::SALOON`). `express-body.glsl`이 중간 모형의 겉(part 0)과
/// 창(part 30)에 쓰는 식과 값이라, 같은 빛에서 두 모형의 색이 같다. 객실의 등은 낮에도 창에 비친다. 표시가 57이면 유리가 짙은 이음과 청룡이다.
/// 전조등도 자세한 모형의 세기(`express/parts.rs`의 FRONT)로 빛난다. 전에는 7분의 1이라 모형이 바뀔 때 눈부심이 켜졌다.
const ROOM: &str = "
  if(vStock.z<40.){
    float fine=cloud(vSpot.zy*vec2(2.1,5.))*.6+cloud(vSpot.zy*vec2(17.,3.))*.4;
    vec3 dust=mix(vec3(.155,.132,.100),vec3(.070,.062,.052),fine);
    diffuseColor.rgb=mix(diffuseColor.rgb,dust,.42*smoothstep(1.4,.2,vSpot.y)*(.4+.6*fine));
  }else if(vStock.z>51.5&&vStock.z<59.5){
    float band=smoothstep(2.18,2.44,vSpot.y);
    vec3 pane=mix(vec3(.018,.022,.026),vec3(.10,.095,.080),band);
    float dim=step(56.,vStock.z);
    float paneSide=mix(.13,.03,dim);
    float skim=min(1.,.1/max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1));
    totalEmissiveRadiance=mix(mix(1.,.45,dim)*mix(vec3(.055,.055,.052),vec3(.185,.183,.172),band),paneSide*vec3(1.,.99,.94),skim);
    diffuseColor.rgb=mix(pane*.25,vec3(.58*paneSide),skim);
  }else if(vStock.z>60.){
    totalEmissiveRadiance=diffuseColor.rgb*7.5;
    diffuseColor.rgb*=.12;
    if(vStock.z>180.&&vStock.z<200.){totalEmissiveRadiance=vec3(0.);diffuseColor.rgb=vec3(.130,.007,.018);}
  }";
/// 뒤에서만 켜지는 등(`conventional.rs`의 TAIL_ONLY). 앞에서는 꺼진 붉은 유리다.
const TAIL_ONLY: &str = "
    if(vStock.z>180.&&vStock.z<200.){totalEmissiveRadiance=vec3(0.);diffuseColor.rgb=vec3(.130,.007,.018);}";

/// 웹에 없는 재질. 배경 열차의 원문에 고속열차의 겉과 유리를 끼워 만든다.
pub fn made(name: &str, base: impl Fn() -> Source) -> Option<Source> {
    let (glass, shared, own) = match name {
        "express" => (false, include_str!("glsl/express.glsl"), include_str!("glsl/express-body.glsl")),
        "express-glass" => (true, include_str!("glsl/express.glsl"), include_str!("glsl/express-glass.glsl")),
        "sancheon" => (false, include_str!("glsl/sancheon.glsl"), include_str!("glsl/sancheon-body.glsl")),
        "sancheon-glass" => (true, include_str!("glsl/sancheon.glsl"), include_str!("glsl/sancheon-glass.glsl")),
        _ => return None,
    };
    let base = base();
    let vertex = swap(&base.vertex, SPOT.0, "varying vec3 vPlace; varying vec4 vPart;");
    let vertex = swap(&vertex, SPOT.1, "vPlace=position; vPart=railFinish;");
    let fragment = swap(&base.fragment, GRAIN, shared);
    let fragment = swap(&fragment, &format!("{LAMP}{ROOM}"), own);
    let fragment = swap(&fragment, "roughnessFactor=vStock.x/255.;", if glass { "roughnessFactor=.045;" } else { "roughnessFactor=rough;" });
    let fragment = swap(&fragment, "metalnessFactor=vStock.y/255.;", if glass { "metalnessFactor=0.;" } else { "metalnessFactor=metal;" });
    let fragment = if glass {
        // 비친 빛은 투명도와 상관없이 남기고, 유리의 짙기만 뒤의 객실을 가린다.
        swap(
            &fragment,
            "#include <opaque_fragment>",
            "float bright=max(outgoingLight.r,max(outgoingLight.g,outgoingLight.b));
\tfloat cover=clamp(mix(density,1.,edge)+min(bright,1.)*.35,0.,1.);
\toutgoingLight/=max(cover,.05);
\tdiffuseColor.a=cover;
#include <opaque_fragment>",
        )
    } else {
        fragment
    };
    Some(Source { vertex: vertex.into(), fragment: fragment.into(), ..base })
}

/// 어두운 운전실에서 운전대에 더하는 빛. 면의 색에 곱한다. 앞은 가린 등, 뒤는 단추의 속빛이다. 어림이다.
const SHELF: f64 = 0.11;
const BUTTON: f64 = 0.11;
const CAB: (&str, &str) = ("uniform vec2 railPower;", "uniform vec2 railPower;\n        uniform vec3 railCab;");
/// 운전실이 어두우면(railCab.x) 벽과 천장은 계기에서 나오는 푸른 빛만 받는다. railCab.y는 뒷벽의 자리다.
/// 스스로 빛나는 단추, 등, 화면은 그대로다. 밝기는 어림이다.
/// 단추와 눈금은 계기판 밑의 가린 등과 단추의 속빛으로 읽힌다. 등을 새로 두지 않고 운전대의 면에만 더하므로
/// 벽과 유리는 밝아지지 않는다. 운전실 안에서 볼 때만 있고, 전원이 끊기면 꺼진다.
fn dark_cab(text: &Arc<str>) -> String {
    let last = "  if(lumen>.13&&abs(coat-14.0)>.25&&railPower.x<1.0){";
    // 전조등, 후미등, 문의 표시등이 내는 빛. 흰색을 넘길 만큼인지는 `opaque_fragment`가 정한다.
    let lamps = "  if(abs(coat-14.0)<.25||abs(coat-8.0)<.25||abs(coat-10.0)<.25||lumen>1.85)totalEmissiveRadiance=outgoingLight;";
    let text = swap(text, "#include <opaque_fragment>", &format!("{lamps}\n#include <opaque_fragment>"));
    swap(
        &swap(&text, CAB.0, CAB.1),
        last,
        &format!(
            "  // 운전대의 크롬과 고무는 스스로 빛나는 값이 작아 자리로 가려낸다.
  bool fitting=abs(vCar.x)<railSize.x-.13&&vHeight>.4&&vHeight<1.25&&vCar.z>.6-railSize.z;
  if(vCar.z<railCab.y&&railCab.x<1.0&&lumen<1.2&&(lumen>.13||fitting)){{
    vec3 glow=vec3(vCar.x*.6,vCar.y-railSize.y-1.05,vCar.z+railSize.z-1.1);
    float near=1.0/(1.0+2.6*dot(glow,glow));
    float desk=step(5.5,coat)*step(coat,7.5);
    vec3 night=outgoingLight*(.035+.22*desk)+diffuseColor.rgb*vec3(.55,.78,1.0)*.075*near;
    vec3 viewer=vCar+vCarEye;
    float deep=vCar.z+railSize.z;
    if(fitting&&deep<1.14&&abs(viewer.x)<railSize.x&&viewer.z>-railSize.z&&viewer.z<railCab.y+.5){{
      float shelf=smoothstep(.68,.71,vHeight)*(1.0-smoothstep(.84,.96,vHeight))
        *smoothstep(.66,.74,deep)*(1.0-smoothstep(1.06,1.14,deep))*(1.0-smoothstep(railSize.x-.30,railSize.x-.13,abs(vCar.x)));
      // 색이 있는 단추만 속에서 빛난다. 켜진 표시등보다 훨씬 어둡다.
      float most=max(diffuseColor.r,max(diffuseColor.g,diffuseColor.b));
      float least=min(diffuseColor.r,min(diffuseColor.g,diffuseColor.b));
      float button=smoothstep(.35,.70,(most-least)/max(.001,most))*step(6.5,coat)*step(coat,7.5)*step(.2,lumen);
      night+=diffuseColor.rgb*railPower.x*(vec3(1.0,.93,.82)*{SHELF}*shelf*(.35+.65*max(0.0,localN.y))+{BUTTON}*button);
    }}
    outgoingLight=mix(night,outgoingLight,railCab.x);
  }}else if(vCar.z<railCab.y&&railCab.x-railCab.z<1.0&&lumen<=.13&&vHeight>.4){{
    // 우리 전조등의 빛은 유리 안쪽의 창틀에 닿지 않는다. 앞으로 비추는 등이 셈에서는 가려지지 않아 희게 탔다.
    vec3 from=vCar+vCarEye;
    if(abs(from.x)<railSize.x&&from.z>-railSize.z&&from.z<railCab.y+.5)
      outgoingLight=min(outgoingLight,mix(diffuseColor.rgb*(.10+.4*railCab.z)+.012,vec3(8.0),railCab.x-railCab.z));
  }}
{last}"
        ),
    )
}
/// 운전실 등이 꺼지면 벽의 안내문은 어둡고, 운전대의 눈금판은 뒷불빛만 남고, 화면은 조금 낮춘다.
/// 밖에서 보는 행선기는 그대로다. 밝기는 어림이다.
fn cab_prints(text: &Arc<str>) -> String {
    let last = "  if(lumen>.18)outgoingLight*=mix(.035,1.0,railPower.x);";
    swap(
        &swap(text, CAB.0, CAB.1),
        last,
        &format!(
            "{last}
  vec3 seenFrom=vCar+vCarEye;
  if(vCar.z<railCab.y&&railCab.x<1.0&&abs(seenFrom.x)<railSize.x&&seenFrom.z>-railSize.z){{
    float desk=(1.0-smoothstep(1.35,1.5,vCar.y-railSize.y))*(1.0-smoothstep(1.3,1.6,vCar.z+railSize.z));
    outgoingLight*=mix(lumen>1.15?.34:mix(.05,.45,desk),1.0,railCab.x);
  }}"
        ),
    )
}

/// 실내등을 켠 밤에 앞유리에 비치는 운전실. 유리는 앞뒤 두 면에서 4%씩 되비춘다(굴절률 1.52의 셈). 전에는 그 두 배였다.
const VEIL: f64 = 0.08;
/// 등은 천장에서 아래를 비추므로 천장은 벽에서 되비친 빛만 받는다. 벽에 견준 밝기이고 추정이다.
const CEILING: f64 = 0.6;
/// 비친 등이 천장보다 밝은 만큼. 실제로는 훨씬 밝지만 유리에 흰 막대가 뜨지 않게 낮춘다.
const TUBE: f64 = 1.0;
/// 운전실의 옆 유리에 비치는 맞은편 창과, 앞쪽(앞유리, 검은 틀, 운전대, 밝은 기둥)의 밝기. 벽에 견준 값이고 추정이다.
const DARK_PANE: f64 = 0.15;
const FRONT: f64 = 0.25;

/// 좌석 끝의 반투명 아크릴(`geometry::FROST`). 점무늬 유리와 달리 고르게 흐리고 정점의 색을 쓴다.
/// 뒤의 좌석 색이 옅게 비친다. 객실 등이 꺼지면 함께 어두워진다.
fn frost(text: &Arc<str>) -> String {
    // 계기함 모서리의 비침이 유리의 아래부터 위 끝까지 이어져, 밤하늘을 배경으로 앞유리 가운데에
    // 흰 세로줄이 떠 있었다. 계기함이 비칠 높이(지평선 아래)에만 남긴다.
    let text = swap(text, CAB.0, CAB.1);
    // 우리 전조등이 앞유리 안쪽에 되비쳐, 굴과 밤에 유리의 한자리에 흰 빛 덩이가 떠 있었다.
    // 안에서 볼 때는 낮의 해만 유리를 비춘다.
    let text = swap(
        &text,
        "  vec3 reflection=(totalSpecular*.72+totalDiffuse*.235)*cold;",
        "  float lit=windscreen?max(outside,daylight):1.0;
  vec3 reflection=((reflectedLight.indirectSpecular+reflectedLight.directSpecular*lit)*.72+(reflectedLight.indirectDiffuse+reflectedLight.directDiffuse*lit)*.235)*cold;",
    );
    // 밤에 밖에서 보면 불 켜진 객실이 옆 창으로 환히 보인다. 유리가 낮처럼 짙어 창이 검게 보였다. 어림이다.
    let text = swap(&text, "diffuseColor.a=clamp(.56+.24*daylight+.23*graze,.56,.96);", "diffuseColor.a=clamp(mix(.16,.80,daylight)+.23*graze,.16,.96);");
    // 운전실의 옆 유리에는 객실의 등이 아니라 어두운 운전실이 비친다.
    let text = swap(
        &text,
        "  if(windscreen&&outside>.5) {",
        &format!(
            "  if(!windscreen&&outside<.1&&vCar.z<railCab.y)outgoingLight*=mix(.06,1.0,railCab.x);
  if(windscreen&&outside<.5&&railCab.z>0.0&&railCab.y>-railSize.z&&r.z>.05){{
    // 밤에 운전실 등을 켜면 안벽과 천장, 등이 앞유리에 비쳐 밖이 잘 보이지 않는다. 세기는 어림이다.
    float back=(railCab.y-vCar.z)/r.z;
    float wall=(railSize.x-.12-sign(r.x)*vCar.x)/max(.01,abs(r.x));
    float roof=(2.12-vHeight)/max(.01,r.y);
    vec3 hit=vec3(vCar.xy,vHeight)+min(back,min(wall,roof))*vec3(r.xy,r.y);
    vec3 room=vec3(.42,.42,.39);
    if(roof<min(back,wall)){{
      vec2 tube=abs(vec2(hit.x,vCar.z+roof*r.z-railCab.y+.75))-vec2(.3,.07);
      room*=mix(.45,1.0,smoothstep(.0,.3,min(back,wall)-roof));
      room+=vec3({TUBE:?})*(1.0-smoothstep(.0,.05,max(tube.x,tube.y)));
    }}else if(wall<back)room*=.62*mix(.55,1.0,smoothstep(.0,.4,back-wall));
    else room*=mix(.45,1.0,smoothstep(.0,.3,min(railSize.x-.12-abs(hit.x),2.12-hit.z)));
    // 벽은 등이 비스듬히 닿는 눈높이 위에서 가장 밝고 아래와 천장 쪽으로 어둡다. 고른 회색 막으로 보이지 않게 한다.
    room*=mix(.35,1.0,smoothstep(.8,1.7,hit.z))*mix(1.0,{CEILING:?},smoothstep(1.7,2.12,hit.z))*smoothstep(.72,1.0,hit.z);
    float veil=railCab.z*({VEIL:?}+.3*graze);
    outgoingLight=mix(outgoingLight*diffuseColor.a,room,veil)/max(.01,diffuseColor.a+veil*(1.0-diffuseColor.a));
    diffuseColor.a+=veil*(1.0-diffuseColor.a);
  }}
  if(windscreen&&outside>.5) {{"
        ),
    );
    // 운전실과 객실 사이에는 벽이 있다. 등을 켜면 옆 유리에 객실의 등과 좌석이 아니라 운전실의 벽과 천장, 등이 비친다.
    // 세기는 앞유리와 같다. 등을 끈 때와 낮에는(railCab.z가 0) 전과 같고, 객실의 창은 railCab.y의 뒤에 있어 그대로다.
    let text = swap(
        &text,
        "    outgoingLight+=room*.55+vec3(.021,.028,.03)*second;",
        &format!(
            "    vec3 seen=room*.55+vec3(.021,.028,.03)*second;
    if(vCar.z<railCab.y&&railCab.z>.02){{
      float end=(r.z>0.0?railCab.y-vCar.z:vCar.z+railSize.z-.2)/max(.01,abs(r.z));
      float wall=(railSize.x-.12-sign(r.x)*vCar.x)/max(.01,abs(r.x));
      float roof=(2.12-vHeight)/max(.01,r.y);
      vec3 hit=vec3(vCar.x,vHeight,vCar.z)+min(end,min(wall,roof))*r;
      vec3 cabin=vec3(.42,.42,.39);
      if(roof<min(end,wall)){{
        vec2 tube=abs(vec2(hit.x,hit.z-railCab.y+.75))-vec2(.3,.07);
        cabin+=vec3({TUBE:?})*(1.0-smoothstep(.0,.05,max(tube.x,tube.y)));
      }}else if(wall<end){{
        float pane=smoothstep(.78,.84,hit.y)*(1.0-smoothstep(1.66,1.72,hit.y))*(1.0-smoothstep(-.22,-.16,hit.z-railCab.y));
        cabin*=.62*mix(1.0,{DARK_PANE:?},pane);
      }}else if(r.z<0.0)cabin*={FRONT:?};
      cabin*=mix(.35,1.0,smoothstep(.8,1.7,hit.y))*mix(1.0,{CEILING:?},smoothstep(1.7,2.12,hit.y))*smoothstep(.72,1.0,hit.y);
      seen=mix(seen,cabin*({VEIL:?}+.3*graze)/max(.01,diffuseColor.a),smoothstep(.02,.1,railCab.z));
    }}
    outgoingLight+=seen;"
        ),
    );
    let text = swap(
        &text,
        "float boxEdge=1.0-smoothstep(.016,.048,abs(xy.x+.786));",
        "float boxEdge=(1.0-smoothstep(.016,.048,abs(xy.x+.786)))*(1.0-smoothstep(.95,1.02,vHeight));",
    );
    let dots = "    outgoingLight=mix(outgoingLight,vec3(.75,.758,.72),clamp(.13+.80*dots+lower,.0,.96));";
    swap(
        &text,
        dots,
        &format!(
            "{dots}
    if(vRail.w>15.5){{
      float low=1.0-smoothstep(.22,.46,vHeight);
      outgoingLight=diffuseColor.rgb*(.66-.17*low)*mix(.06,1.0,railPower.x)+totalDiffuse*.16+reflection*.25;
      diffuseColor.a=clamp(.70+.14*low+graze*.15,.0,.95);
    }}"
        ),
    )
}

/// 건물로 분류된 16 m 칸에도 마당의 나무, 학교 언덕, 단지의 잔디가 섞여 있다. 위성 영상의 초록과
/// 땅의 기울기로 가려 그런 곳은 포장하지 않는다. 초록 옥상은 밝아서 빠진다.
/// 서울 0,0과 1,0 타일에서 초록 지수의 가운데 값은 건물 0.09, 숲 0.45~0.77이다.
fn ground(text: &Arc<str>) -> String {
    let text = swap(
        text,
        "  vec2 plot=mat2(",
        "  float leaf=(2.*mapped.g-mapped.r-mapped.b)/(mapped.r+mapped.g+mapped.b+.001);
  leaf=smoothstep(.10,.27,leaf+.07*patches)*(1.-smoothstep(.075,.17,mapped.g));
  // A yard is levelled before it is paved. Banks steeper than about 1 in 7 are planted.
  float level=dot(normalize(vNormal),normalize((viewMatrix*vec4(0.,1.,0.,0.)).xyz));
  float verge=built*max(leaf,1.-smoothstep(.962,.991,level));
  // The bank between the Line 2 station and Hanyang University is grass and trees in
  // photographs from across the river. The satellite image only shows its paths.
  vec2 bank=abs(terrainXZ-vec2(5824.,1088.))-vec2(82.,178.);
  verge=max(verge,built*(1.-smoothstep(-9.,9.,max(bank.x,bank.y)))*smoothstep(-.75,.05,patches+.25*grain));
  // 한 가지 색이면 인조 잔디로 보인다. 마른 풀, 드러난 흙, 낮은 관목을 섞는다.
  float drift=.5*sin(terrainXZ.x*.071+1.7*sin(terrainXZ.y*.043))+.5*sin(terrainXZ.y*.059+1.3*sin(terrainXZ.x*.037));
  vec3 lawn=mix(vec3(.092,.099,.041),vec3(.046,.061,.021),smoothstep(-.55,.55,patches+.5*grain+.25*drift));
  lawn=mix(lawn,vec3(.142,.123,.068),.72*smoothstep(-.05,.75,-patches*.9+.45*grain+.40*drift));
  lawn=mix(lawn,vec3(.112,.090,.064),.80*smoothstep(.45,.80,-patches+.30*grain-.35*drift));
  lawn=mix(lawn,vec3(.020,.034,.011),.75*smoothstep(.40,.72,patches+.35*grain-.25*drift));
  lawn=mix(lawn,tint,.22);
  urban*=1.-verge;
  soil=mix(soil,lawn,.9*verge);
  vec2 plot=mat2(",
    );
    // 빈 땅이 넓은 돌판처럼 보이지 않게, 필지 경계선은 옅게 하고 위성 영상의 밝기 차이를 옮긴다.
    let text = swap(&text, "  pave*=1.-.17*(1.-", "  pave*=1.-.06*(1.-");
    let text = swap(
        &text,
        "  soil=mix(soil,pave,urban);",
        "  pave*=mix(vec3(1.),clamp(tint/vec3(.105,.102,.095),vec3(.58),vec3(1.34)),.6);
  soil=mix(soil,pave,urban);",
    );
    swap(
        &text,
        "  vec3 farSoil=mix(soil,town,built);",
        "  town=mix(town,mix(lawn,tint,.3)*clamp(.84+rough*.16,.8,1.18),verge);\n  vec3 farSoil=mix(soil,town,built);",
    )
}

/// 벽돌과 블록이 함께 쓰는 것. `seam`은 한 화소에서 줄눈이 차지하는 몫이라 멀어지면 고르게 섞인다.
const MASONRY: &str = "
float seam(float x,float part,float w){
  w=max(w,.0005);
  vec2 ends=vec2(x+.5*w,x-.5*w);
  vec2 sum=floor(ends)+min(fract(ends)/part,vec2(1.));
  return clamp(part*(sum.x-sum.y)/w,0.,1.);
}
float speck(vec2 p){
  vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));
  q+=dot(q,q.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
float cloud(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(speck(i),speck(i+vec2(1.,0.)),f.x),mix(speck(i+vec2(0.,1.)),speck(i+vec2(1.)),f.x),f.y);
}
void main() {";

/// 벽에서의 자리(m). 타일 안의 좌표라 도심에서 멀어도 벽돌이 떨리지 않는다.
const WALL_PLACE: &str = "varying vec2 wallPlace;
void main() {
  wallPlace=vec2(dot(position.xz,normalize(vec2(-normal.z,normal.x)+vec2(1e-6,0.))),position.y);";

/// 붉은 벽돌집의 벽을 실제 크기의 벽돌로 쌓는다. 표준형 벽돌 190 × 57 mm(KS L 4201)에 줄눈 10 mm,
/// 반 장씩 어긋난 길이쌓기다. 장마다의 색, 그을린 장, 빗물 자국과 백화의 양은 어림이다.
fn bricks(text: &Arc<str>) -> String {
    let text = swap(text, "void main() {", &format!("varying vec2 wallPlace;{MASONRY}"));
    swap(
        &text,
        "        diffuseColor*=facade;",
        "        vec2 brick=wallPlace/vec2(.2,.067);
        vec2 brickPixel=fwidth(brick);
        if(region.x>2.5&&region.y<.5&&solarGlass>-.5){
          float clay=smoothstep(.07,.2,facade.r-facade.b);
          float course=floor(brick.y);
          brick.x+=.5*mod(course,2.);
          float joint=1.-(1.-seam(brick.x,.05,brickPixel.x))*(1.-seam(brick.y,.149,brickPixel.y));
          float near=1.-smoothstep(.35,1.1,max(brickPixel.x,brickPixel.y));
          vec2 one=vec2(floor(brick.x),course);
          float tone=speck(one),burnt=step(.93,speck(one+71.));
          vec3 fired=vec3(.41,.165,.108)*mix(1.,.74+.5*tone,near);
          fired=mix(fired,vec3(.40,.215,.135),near*step(.72,speck(one+19.))*.6);
          fired=mix(fired,vec3(.155,.082,.068),near*burnt*.8);
          fired*=1.+near*.16*(cloud(wallPlace*vec2(90.,90.))-.5);
          // 줄눈의 위쪽은 윗장의 그늘에 들어 어둡다.
          vec3 mortar=vec3(.33,.305,.27)*mix(1.,.72,near*step(.09,fract(brick.y)));
          vec3 wall=mix(fired,mortar,joint);
          float run=cloud(wallPlace*vec2(2.3,.22))*.65+cloud(wallPlace*vec2(9.,.6))*.35;
          wall*=.84+.30*run;
          float salt=smoothstep(.66,.92,cloud(wallPlace*vec2(.42,.55)+9.))*smoothstep(.3,.75,cloud(wallPlace*vec2(3.,2.)));
          wall=mix(wall,vec3(.46,.42,.37),.30*salt);
          facade.rgb=mix(facade.rgb,wall,clay);
        }
        diffuseColor*=facade;",
    )
}

/// 해가 지며 창이 한 칸씩 켜진다. `windowDark`는 아직 켜지지 않은 몫이고, 0이면 원문과 같다. 칸마다 켜지는 차례는
/// 원문이 칸의 밝기와 색을 정하던 값에서 얻으므로 언제나 같다. 한 칸이 화소보다 작아지면 켜진 몫의 평균으로
/// 옮겨 가물거리지 않게 한다. 가게의 간판은 칸으로 나뉘면 글이 잘리므로 함께 밝아진다.
fn waking(text: &str) -> String {
    let glow = "totalEmissiveRadiance*=textureGrad(emissiveMap,offset,dx,dy).rgb*(.36+variation.x);";
    let text = swap(
        text,
        glow,
        &format!(
            "{glow}
        if(windowDark>0.){{
          float woken=1.-windowDark;
          vec2 cellPixel=(abs(dx)+abs(dy))/scale*grid;
          float turnOn=fract(dot(variation,vec2(73.17,41.53)));
          float litCell=clamp((woken*1.01-turnOn)*100.,0.,1.);
          litCell=mix(litCell,woken,smoothstep(.35,1.1,max(cellPixel.x,cellPixel.y)));
          if(region.x>2.5&&region.y>.5)litCell=smoothstep(.15,.4,woken);
          totalEmissiveRadiance*=litCell;
        }}"
        ),
    );
    format!("uniform float windowDark;\n{text}")
}

/// 63빌딩의 금빛 유리가 하늘과 함께 어두워진다. 이 유리에서만 `solarGlass`가 0보다 크다. `bronzeTone`이 1이면 원문과 같다.
fn gilded(text: &str) -> String {
    let band = "facade.rgb=facade.rgb*.135+vec3(solarGlass*(.56+.23*band));";
    let text = swap(text, band, &format!("{band}\n          if(bronzeTone.x!=1.)facade.rgb*=bronzeTone;"));
    format!("uniform vec3 bronzeTone;\n{text}")
}

/// 도로와 보도 판의 옆면. 무늬의 좌표가 위에서 본 자리라서 옆면에서는 세로로 늘어난다.
/// 옆면은 고른 콘크리트로 칠한다. 색은 연석보다 조금 어두운 어림값이다.
fn slab_side(stain: &str) -> String {
    format!(
        "  float lying=abs(dot(normalize(vNormal),normalize((viewMatrix*vec4(0.,1.,0.,0.)).xyz)));
  diffuseColor.rgb=mix(vec3(.265,.258,.243)*(.93+.14*{stain}),diffuseColor.rgb,smoothstep(.3,.55,lying));"
    )
}

/// 보도에 200 × 100 mm 블록을 반 장씩 어긋나게 깐다. 줄눈은 4 mm다. 색 차이, 갈아 끼운 자리,
/// 이끼 낀 줄눈은 어림이다.
fn pavers(text: &Arc<str>) -> String {
    let text = swap(text, "void main() {", MASONRY);
    let block = "vec2 lay=vMapUv*3.2/vec2(.1,.2);
  vec2 layPixel=fwidth(vMapUv)*3.2/vec2(.1,.2);
  float file=floor(lay.x);
  lay.y+=.5*mod(file,2.);
  vec2 one=vec2(file,floor(lay.y));
  vec2 yard=vMapUv*3.2;
  float near=1.-smoothstep(.35,1.1,max(layPixel.x,layPixel.y));
  float joint=1.-(1.-seam(lay.x,.045,layPixel.x))*(1.-seam(lay.y,.022,layPixel.y));
  float bevel=1.-(1.-seam(lay.x+.03,.105,layPixel.x))*(1.-seam(lay.y+.015,.052,layPixel.y));
  float tone=speck(one);
  vec3 slab=mix(vec3(.365,.352,.335),vec3(.335,.292,.262),step(.80,speck(one+37.))*near);
  slab*=mix(1.,.82+.36*tone,near);
  // 묻힌 관을 고친 자리는 새 블록이라 밝고 고르다.
  vec2 patchCell=floor(yard/vec2(1.4,2.6));
  slab=mix(slab,vec3(.44,.43,.41)*mix(1.,.93+.14*tone,near),.75*step(.955,speck(patchCell+5.)));
  slab*=1.+near*.20*(cloud(yard*130.)-.5);
  // 밟힌 때와 얼룩.
  slab*=.80+.32*cloud(yard*1.3)+.10*cloud(yard*6.);
  slab*=1.-.42*smoothstep(.80,.90,cloud(yard*4.1+3.))*smoothstep(.45,.8,cloud(yard*.7));
  slab*=1.-.22*bevel;
  vec3 dirt=mix(vec3(.105,.098,.086),vec3(.072,.088,.040),smoothstep(.52,.78,cloud(yard*.55+11.)));
  diffuseColor.rgb*=mix(slab,dirt,joint);";
    let text = swap(&text, "#include <map_fragment>", &format!("{block}\n{}", slab_side("cloud(yard*.6)")));
    textured(&text, "#include <metalnessmap_fragment>", BLOCKS)
}

/// 아스팔트의 골재와 메운 금. 높이는 색이 읽는 무늬(`street_finish.rs`의 `road_wear_map`: R 골재, A 메움, 7.68 m에
/// 512칸)에서 바로 얻어 색과 어긋나지 않고, 텍스처를 더 두지 않는다. 멀어지면 밉과 함께 이웃 칸의 차이가 사라진다.
/// 골과 마루의 차이 3 mm, 메움재와 바퀴 자국이 덜 거친 폭은 어림이다. 물이 고인 만큼 고르다.
const ASPHALT: &str = "vec4 east=texture2D(map,vMapUv+vec2(1./512.,0.));
    vec4 south=texture2D(map,vMapUv+vec2(0.,1./512.));
    vec2 rise=vec2(east.r*(1.-east.a),south.r*(1.-south.a))-pavement.r*(1.-pavement.a);
    rise*=.003/.015*(1.-rainFilm);
    relief=(viewMatrix*vec4(rise.x,0.,rise.y,0.)).xyz;
    roughnessFactor-=.05*pavement.a+.06*tracks;";

/// 보도블록의 3 mm 모따기, 블록마다의 기울기, 밟혀 닳은 자리와 줄눈의 거칠기. 모따기는 `seam`처럼 화소에서
/// 차지하는 몫으로 셈하므로 멀어지면 줄눈 양쪽이 서로 지워진다. 블록의 자리는 판마다 돌아가 있어 방향은
/// 화면에서 얻는다. 모따기의 기울기 0.5, 블록의 기울기(100 mm에 1.5 mm까지), 거칠기의 폭은 어림이다.
const BLOCKS: &str = "vec2 rise=.5*vec2(seam(lay.x-.045,.03,layPixel.x)-seam(lay.x+.03,.03,layPixel.x),
      seam(lay.y-.022,.015,layPixel.y)-seam(lay.y+.015,.015,layPixel.y));
    rise+=near*.03*(vec2(speck(one+11.),speck(one+53.))-.5);
    vec3 facing=normalize(vNormal)*(gl_FrontFacing?1.:-1.);
    vec3 acrossX=cross(dFdy(-vViewPosition),facing),acrossY=cross(facing,dFdx(-vViewPosition));
    vec2 uvX=dFdx(vMapUv),uvY=dFdy(vMapUv);
    vec3 alongU=acrossX*uvX.x+acrossY*uvY.x,alongV=acrossX*uvX.y+acrossY*uvY.y;
    relief=(alongU*rise.x+alongV*rise.y)*inversesqrt(max(max(dot(alongU,alongU),dot(alongV,alongV)),1e-20));
    roughnessFactor+=.09*joint+.10*(.5-cloud(yard*1.3));";

/// 도로와 보도의 윗면에 굴곡과 거칠기를 준다. `body`가 화면 좌표의 기울기 `relief`와 거칠기를 정하고, `spot`은
/// 거칠기를 읽은 바로 뒤의 자리다. 눈이 덮여 밝아진 만큼 고르게 한다. 같은 원문을 쓰는 마당과 광장
/// (`town/ground.rs`)에는 `groundStain`이 없어 그대로이고, 해의 그림자가 없는 화질 낮음에서는 셈도 빠진다.
fn textured(text: &str, spot: &str, body: &str) -> String {
    let text = swap(
        text,
        spot,
        &format!(
            "#if NUM_DIR_LIGHT_SHADOWS > 0
  vec3 relief=vec3(0.);
  float bareTone=diffuseColor.g;
  if(groundStain.z>0.){{
    {body}
  }}
#endif
{spot}"
        ),
    );
    let last = "#include <clearcoat_normal_fragment_begin>";
    swap(
        &text,
        last,
        &format!(
            "#if NUM_DIR_LIGHT_SHADOWS > 0
  if(groundStain.z>0.){{
    float snowed=clamp((diffuseColor.g-bareTone)/max(.72-bareTone,.2),0.,1.);
    float top=smoothstep(.55,.85,dot(normal,(viewMatrix*vec4(0.,1.,0.,0.)).xyz));
#ifdef WET_MIRROR
    top*=1.-clamp(mirrored/.92,0.,1.);
#endif
    normal=normalize(normal-relief*top*(1.-snowed));
  }}
#endif
{last}"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::super::program::{LIBRARY, patched};

    #[test]
    fn gloss_is_written_only_by_opaque_standard_materials() {
        let chunk = &LIBRARY.chunks["opaque_fragment"];
        assert!(chunk.contains("1.0 - polish") && chunk.contains("defined( STANDARD )"));
    }

    /// 구름이 없으면 환경맵을 읽는 원문의 값이 그대로 나간다. 더한 것은 모두 구름의 몫이 0보다 클 때만 셈한다.
    #[test]
    fn a_clear_sky_is_reflected_as_before() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("three.json")).unwrap();
        let chunk = |name: &str| LIBRARY.chunks[name].clone();
        let whole = raw["chunks"]["envmap_physical_pars_fragment"].as_str().unwrap();
        let made = chunk("envmap_physical_pars_fragment");
        assert_eq!(made.replacen(super::OVERCAST, "", 1).replacen("clearRadiance(", "getIBLRadiance(", 1), whole);
        let whole = raw["chunks"]["envmap_common_pars_fragment"].as_str().unwrap();
        let made = chunk("envmap_common_pars_fragment");
        assert_eq!(made.replacen("\t\tuniform vec4 web_clouds;\n\t\tuniform vec2 web_overcast;\n", "", 1), whole);
        let (before, after) = super::OVERCAST.split_once("if ( web_overcast.x > 0.0 ) {").unwrap();
        assert!(before.contains("vec3 seen = clearRadiance( viewDir, normal, roughness );"));
        assert_eq!(after.matches("seen =").count(), 1);
    }

    /// 비치는 구름은 눈에 보이는 구름과 같은 식이고, 무늬는 그 평균이다.
    #[test]
    fn the_reflected_clouds_are_the_ones_in_the_sky() {
        let sky = include_str!("glsl/clouds.frag");
        for part in ["smoothstep(-.06,.46,d.y)", "pow(max(0.,dot(d,normalize(vec3(.6375,.6157,.4632)))),7.)", "vec3(.64,.71,.78)"] {
            assert!(sky.contains(part) && super::OVERCAST.contains(part), "{part}");
        }
        assert!(sky.contains("cl=0.,w=.505;") && sky.contains("i<5") && sky.contains("w*=.51;"));
        assert!(sky.contains("(cl-.41)*1.56") && sky.contains("max(0.,.93-cl)*2."));
        let mean = 0.5 * (0..5).map(|k| 0.505 * 0.51f64.powi(k)).sum::<f64>();
        assert!(((mean - 0.41) * 1.56 - 0.1365).abs() < 1e-3 && ((0.93 - mean) * 2. - 0.865).abs() < 1e-3, "{mean}");
    }

    /// 구름의 값은 앱이 패스마다 채우는 묶음에 남는다. 젖은 길과 열차도 옮겨진다.
    #[test]
    fn the_clouds_reach_every_shiny_material() {
        use crate::{program::{Lights, Params, source}, translate};
        for name in ["", "Street paving-weather-0.50", "rail-v3-body"] {
            let given = source("MeshStandardMaterial", name).unwrap().1;
            let road = name.starts_with("Street");
            let params = Params {
                kind: "MeshStandardMaterial".into(),
                environment: true,
                normals: true,
                fog: true,
                opaque: true,
                shadows: true,
                colors: road,
                instancing: road,
                coach: name.starts_with("rail-v3"),
                maps: if road { vec![("map".into(), 0)] } else { vec![] },
                lights: Lights { directional: 1, spot: 2, point: 5, hemisphere: 1, directional_shadows: 1, spot_shadows: 1 },
                ..Default::default()
            };
            let made = translate(&params, name, &given).unwrap_or_else(|e| panic!("{name}: {e}"));
            for value in ["web_clouds", "web_overcast"] {
                assert!(made.blocks[0].slots.contains_key(value), "{name} {value}");
            }
        }
    }

    /// 해의 그림자가 읽는 값이 앱이 채우는 이름 그대로 남는다.
    #[test]
    fn the_shadow_of_the_sun_reads_its_own_values() {
        use crate::{program::{Lights, Params}, translate};
        let lights = Lights { directional: 1, spot: 2, point: 2, hemisphere: 1, directional_shadows: 1, spot_shadows: 1 };
        let params = Params {
            kind: "MeshStandardMaterial".into(),
            instancing: true,
            instance_color: true,
            colors: true,
            normals: true,
            shadows: true,
            fog: true,
            opaque: true,
            double: true,
            alpha_test: true,
            maps: vec![("map".into(), 0)],
            lights,
            ..Default::default()
        };
        for name in ["", "seoul-leaves"] {
            let source = if name.is_empty() { LIBRARY.library["MeshStandardMaterial"].clone() } else { super::own("MeshStandardMaterial", name).unwrap() };
            let made = translate(&params, name, &source).unwrap();
            for value in ["shadowSpread", "shadowSteep", "shadowBias"] {
                assert!(made.blocks[0].slots.contains_key(&format!("directionalLightShadows[0].{value}")), "{name} {value}");
            }
        }
    }

    /// 빛나는 것의 표시는 HDR에서만 남고, 비치는 재질은 남기지 않는다.
    #[test]
    fn lamps_are_marked_above_the_gloss() {
        use crate::{program::Params, translate};
        let made = |kind: &str, name: &str, opaque| {
            let source = if name.is_empty() { LIBRARY.library[kind].clone() } else { patched(kind, name).unwrap() };
            translate(&Params { kind: kind.into(), opaque, fog: true, normals: true, coach: name.starts_with("rail-v3"), ..Default::default() }, name, &source).unwrap()
        };
        let has = |p: &crate::glsl::Program, group: usize, name: &str| p.blocks[group].slots.contains_key(name);
        let lamp = made("MeshBasicMaterial", "", true);
        assert!(has(&lamp, 0, "web_wide") && has(&lamp, 1, "glare"));
        let pane = made("MeshBasicMaterial", "", false);
        assert!(!has(&pane, 0, "web_wide") && !has(&pane, 1, "glare"));
        for name in ["", "rail-v3-body"] {
            let train = made("MeshStandardMaterial", name, true);
            assert!(has(&train, 0, "web_wide") && !has(&train, 1, "glare"), "{name}");
        }
        let chunk = &LIBRARY.chunks["opaque_fragment"];
        assert!(chunk.contains("if ( web_wide > 0.0 ) {"));
        assert!(patched("MeshStandardMaterial", "rail-v3-body").unwrap().fragment.contains("totalEmissiveRadiance=outgoingLight;"));
    }

    #[test]
    fn own_passes_are_valid() {
        for source in [crate::GLOSS, &crate::planar(), crate::WINDSCREEN, crate::SHAFTS, crate::BLUR, crate::TINT] {
            let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            let mut check = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty());
            check.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
        }
    }

    #[test]
    fn rays_are_valid() {
        for source in [crate::RAYS, &crate::mirror()] {
            let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            let mut check = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::RAY_QUERY);
            check.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
        }
    }

    #[test]
    fn brick_walls_and_pavers_are_translated() {
        for name in ["seoul-blocks-day-v5", "seoul-blocks-lit-v5", "Sidewalk pavers"] {
            let source = patched("MeshStandardMaterial", name).unwrap();
            assert!(source.fragment.contains("float seam("), "{name}");
        }
    }

    /// 창과 가로등의 셰이더가 옮겨지고, 앱이 채우는 이름을 읽는다.
    #[test]
    fn windows_and_lamps_read_how_many_are_lit() {
        use crate::{program::Params, translate};
        let maps = |names: &[&str]| names.iter().map(|n| (n.to_string(), 0)).collect::<Vec<_>>();
        let standard = Params { kind: "MeshStandardMaterial".into(), maps: maps(&["map", "emissiveMap"]), colors: true, normals: true, fog: true, opaque: true, double: true, ..Default::default() };
        let far = Params { kind: "MeshBasicMaterial".into(), instancing: true, instance_color: true, normals: true, fog: true, opaque: true, ..Default::default() };
        let icons = Params { instancing: false, instance_color: false, colors: true, ..far.clone() };
        let pools = Params { maps: maps(&["map"]), opaque: false, double: true, ..far.clone() };
        let list = [
            ("seoul-blocks-lit-v5", &standard, "windowDark"),
            ("seoul-blocks-lit-v5", &standard, "bronzeTone"),
            ("distant-seoul", &far, "windowDark"),
            ("seoul-icons", &icons, "windowDark"),
            ("seoul-street-lamp", &far, "lampTurn"),
            ("seoul-street-lamp", &pools, "lampTurn"),
        ];
        for (name, params, value) in list {
            let made = translate(params, name, &patched(&params.kind, name).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(made.blocks.iter().any(|b| b.slots.contains_key(value)), "{name}");
        }
        let day = patched("MeshStandardMaterial", "seoul-blocks-day-v5").unwrap().fragment;
        assert!(!day.contains("windowDark") && !day.contains("bronzeTone"));
    }

    /// 도로와 보도의 굴곡은 해의 그림자가 있는 화질에서만 셈한다. 화질 낮음의 셰이더는 굴곡이 없는 원문의 것과 같고,
    /// 텍스처를 더 읽지 않으며, 같은 원문을 쓰는 다른 재질은 `groundStain`으로 가린다.
    #[test]
    fn the_relief_of_roads_and_walks_is_left_out_of_low_quality() {
        use crate::{program::{COVER, Lights, Params, Source}, translate};
        // `textured`가 넣은 두 토막을 도로 뺀다.
        let smooth = |source: &Source| {
            let mut text = source.fragment.to_string();
            for start in ["#if NUM_DIR_LIGHT_SHADOWS > 0\n  vec3 relief", "#if NUM_DIR_LIGHT_SHADOWS > 0\n  if(groundStain.z>0.){\n    float snowed"] {
                assert_eq!(text.matches(start).count(), 1);
                let from = text.find(start).unwrap();
                let end = from + text[from..].find("  }\n#endif\n").unwrap() + "  }\n#endif\n".len();
                text.replace_range(from..end, "");
            }
            assert!(!text.contains("relief") && !text.contains("bareTone"));
            Source { fragment: text.into(), ..source.clone() }
        };
        let lights = Lights { directional: 1, spot: 3, point: 5, hemisphere: 1, directional_shadows: 1, spot_shadows: 1 };
        let high = Params {
            kind: "MeshStandardMaterial".into(),
            instancing: true,
            instance_color: true,
            normals: true,
            shadows: true,
            fog: true,
            environment: true,
            opaque: true,
            double: true,
            maps: vec![("map".into(), 0)],
            lights,
            ..Default::default()
        };
        for name in ["Street paving", "Sidewalk pavers"] {
            let dry = patched("MeshStandardMaterial", name).unwrap();
            for source in [COVER.patch(&dry, 0.5), dry] {
                let plain = smooth(&source);
                let made = |p: &Params, s: &Source| translate(p, name, s).unwrap_or_else(|e| panic!("{name}: {e}"));
                let low = high.clone().without_shadows();
                assert!(made(&low, &source).fragment == made(&low, &plain).fragment, "{name}");
                let (rough, even) = (made(&high, &source), made(&high, &plain));
                assert!(rough.fragment != even.fragment, "{name}");
                assert_eq!(rough.textures.len(), even.textures.len(), "{name}");
            }
        }
        // 차선과 다른 땅에는 넣지 않는다.
        for name in ["Street markings", "seoul-terrain", "seoul-lawn", "seoul-ballast", "built-surface-v1"] {
            assert!(!patched("MeshStandardMaterial", name).unwrap().fragment.contains("vec3 relief"), "{name}");
        }
    }

    /// 간선열차의 객실 등은 낮에도 켜져 있다. 창의 밝기를 하늘빛으로 가르면 가까운 모형으로 바뀔 때 낮의 창이 켜진다.
    #[test]
    fn saloon_windows_are_lit_by_day_and_by_night() {
        use crate::{program::{Lights, Params}, translate};
        for name in ["intercity", "intercity-rear", "express", "sancheon"] {
            let source = patched("MeshStandardMaterial", name).unwrap();
            let text = &source.fragment;
            assert!(!text.contains("smoothstep(.48,.66,"), "{name}");
            assert_eq!(text.matches("vec3(.055,.055,.052),vec3(.185,.183,.172),band").count(), 1, "{name}");
            assert_eq!(text.matches("float skim=").count(), 1, "{name}");
            for hemisphere in [0, 1] {
                let params = Params {
                    kind: "MeshStandardMaterial".into(),
                    colors: true,
                    normals: true,
                    fog: true,
                    opaque: true,
                    coach: true,
                    lights: Lights { hemisphere, ..Default::default() },
                    ..Default::default()
                };
                translate(&params, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
            }
        }
        // 유리는 고치지 않는다.
        for name in ["express-glass", "sancheon-glass"] {
            assert!(!patched("MeshStandardMaterial", name).unwrap().fragment.contains("float night"), "{name}");
        }
    }

    /// 간단한 모형의 창과 때는 자세한 모형과 같은 값이다. 한쪽만 고치면 모형이 바뀔 때 색이 튄다.
    #[test]
    fn both_levels_share_their_windows_and_dirt() {
        let detailed = include_str!("glsl/express-body.glsl");
        assert!(super::GRAIN.ends_with("f.y);\n}") && include_str!("glsl/express.glsl").contains(super::GRAIN.split_once('\n').unwrap().1));
        for value in [
            "vec3(.018,.022,.026),vec3(.10,.095,.080),band",
            "smoothstep(2.18,2.44,",
            "vec3(.055,.055,.052),vec3(.185,.183,.172),band",
            "vec3(.155,.132,.100),vec3(.070,.062,.052),fine",
            ".zy*vec2(2.1,5.))*.6+cloud(",
            ".zy*vec2(17.,3.))*.4;",
            ".42*smoothstep(1.4,.2,",
            "(.4+.6*fine)",
            "float skim=min(1.,.1/max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1));",
            "paneSide*vec3(1.,.99,.94),skim)",
            "vec3(.58*paneSide),skim)",
        ] {
            assert!(detailed.contains(value) && super::ROOM.contains(value), "{value}");
        }
        // 산천과 SRT의 창도 같은 식이다.
        let own = include_str!("glsl/sancheon-body.glsl");
        for value in ["vec3(.055,.055,.052),vec3(.185,.183,.172),band", "float skim=min(1.,.1/max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1));", "vec3(.58*paneSide),skim)", "vec3(.016,.011,.005)", "diffuseColor.rgb=vec3(.10);"] {
            assert!(detailed.contains(value) && own.contains(value), "{value}");
        }
        // 전조등과 후미등의 세기. `express/parts.rs`의 FRONT와 TAIL.
        for (name, power) in [("intercity", "diffuseColor.rgb*7.5;"), ("intercity-rear", "diffuseColor.rgb*5.;")] {
            assert_eq!(patched("MeshStandardMaterial", name).unwrap().fragment.matches(power).count(), 1, "{name}");
        }
        assert!(!patched("MeshStandardMaterial", "intercity-rear").unwrap().fragment.contains(super::TAIL_ONLY));
    }

    /// 간단한 모형의 운전실 유리는 큰 창으로 든 바깥빛을 받는다. 그린 그림에서 잰 앞유리와 옆창의 화면값과 10 안이다.
    /// 빛은 곁의 흰 차체에서 잰 낮 .37, 밤 .067이고, 셋째와 넷째 값은 가까운 모형과 바깥빛을 넣기 전의 중간 모형에서 쟀다.
    #[test]
    fn the_distant_cab_glass_takes_the_light_outside() {
        let screen = |x: f64| {
            let y = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
            255. * if y <= 0.0031308 { 12.92 * y } else { 1.055 * y.powf(1. / 2.4) - 0.055 }
        };
        let (day, night) = ((0.57, 0.37), (1.01, 0.067));
        for (name, (exposure, light), near, mid) in [
            ("KTX 앞유리 낮", day, 0.107, 0.056),
            ("KTX 앞유리 밤", night, 0.035, 0.032),
            ("ITX 앞유리 낮", day, 0.056, 0.027),
            ("ITX 앞유리 밤", night, 0.022, 0.019),
            ("ITX 옆창 낮", day, 0.069, 0.021),
            ("ITX 옆창 밤", night, 0.026, 0.015),
        ] {
            let step = screen(exposure * (mid + light * (0.10 - 0.25 * 0.022))) - screen(exposure * near);
            assert!(step.abs() < 10., "{name}: {step}");
        }
    }

    /// 그늘에 선 열차가 다가올 때 해의 그림자는 1 m에 9%보다 많이 바뀌지 않는다. 눈에서 앞쪽으로는 그늘이 온전하다.
    #[test]
    fn the_shade_comes_over_a_train_little_by_little() {
        let share = |rim: f64, metres: f64| {
            let t = (metres / 76. / rim).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let step = |rim: f64| (0..38).map(|m| share(rim, f64::from(m + 1)) - share(rim, f64::from(m))).fold(0., f64::max);
        assert!(step(super::TRAIN_RIM) < 0.09, "{}", step(super::TRAIN_RIM));
        assert!(step(0.08) > 0.2);
        assert_eq!(share(super::TRAIN_RIM, 19.), 1.);
        assert_eq!(LIBRARY.chunks["shadowmap_pars_fragment"].matches("smoothstep( 0.0, SHADE_RIM, edge )").count(), 2);
        for name in ["rail-v3-body", "rail-v3-glass", "intercity", "intercity-rear", "express", "express-glass", "sancheon", "sancheon-glass"] {
            let text = patched("MeshStandardMaterial", name).unwrap().fragment;
            assert_eq!(text.matches("#define SHADE_RIM 0.24\n").count(), 1, "{name}");
        }
        for name in ["seoul-ballast", "built-surface-v1", "Street paving"] {
            assert!(!patched("MeshStandardMaterial", name).unwrap().fragment.contains("SHADE_RIM"), "{name}");
        }
    }

    #[test]
    fn seat_ends_have_frosted_glass() {
        let glass = patched("MeshStandardMaterial", "rail-v3-glass").unwrap();
        assert!(glass.fragment.contains("vRail.w>15.5"));
    }

    /// 계기함의 비침이 유리 위 끝까지 이어지면 밤하늘에 흰 세로줄이 뜬다.
    #[test]
    fn the_console_ghost_stays_low_on_the_windscreen() {
        let glass = patched("MeshStandardMaterial", "rail-v3-glass").unwrap();
        let ghost = glass.fragment.lines().find(|l| l.contains("float boxEdge=")).unwrap();
        assert!(ghost.contains("vHeight"), "{ghost}");
    }

    /// 실내등을 켜도 앞유리의 비침은 밖을 가리지 않고, 비친 등도 희지 않다. 등을 끈 때와 낮에는(railCab.z가 0) 없다.
    #[test]
    fn the_lit_cab_is_faint_on_the_windscreen() {
        use super::{CEILING, TUBE, VEIL};
        use crate::{program::{Lights, Params}, translate};
        let glass = patched("MeshStandardMaterial", "rail-v3-glass").unwrap();
        let text = &glass.fragment;
        let gate = text.find("if(windscreen&&outside<.5&&railCab.z>0.0&&").unwrap();
        let veil = text.find(&format!("float veil=railCab.z*({VEIL:?}+.3*graze);")).unwrap();
        assert!(gate < veil);
        // `composite.frag`의 톤 곡선과 화면의 감마를 지난 값(0~255). 밤의 노출은 1.01이다.
        let shown = |x: f64| {
            let c = x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14);
            255. * (1.055 * c.powf(1. / 2.4) - 0.055)
        };
        let wall = 0.42;
        let [bulb, ceiling, wall] = [(wall + TUBE) * CEILING, wall * CEILING, wall].map(|room| shown(1.01 * VEIL * room));
        assert!(ceiling < wall && wall < 60., "{ceiling:.0} {wall:.0}");
        assert!(bulb < 90., "{bulb:.0}");
        let params = Params {
            kind: "MeshStandardMaterial".into(),
            colors: true,
            normals: true,
            fog: true,
            coach: true,
            lights: Lights { hemisphere: 1, ..Default::default() },
            ..Default::default()
        };
        translate(&params, "rail-v3-glass", &glass).unwrap_or_else(|e| panic!("{e}"));
    }

    /// 실내등을 켠 운전실의 옆 유리에는 객실의 등이 비치지 않는다. 객실의 창과, 등을 끈 때와 낮의 셈은 그대로다.
    #[test]
    fn the_saloon_lamps_are_not_seen_in_the_side_glass_of_the_cab() {
        use super::{CEILING, DARK_PANE, FRONT, TUBE, VEIL};
        use crate::{program::{Lights, Params}, translate};
        let glass = patched("MeshStandardMaterial", "rail-v3-glass").unwrap();
        let text = &glass.fragment;
        let at = |part: &str| {
            assert_eq!(text.matches(part).count(), 1, "{part}");
            text.find(part).unwrap()
        };
        let strip = at("room+=vec3(1.15)*(1.0-smoothstep(.056,.114,abs(abs(x)-.56)));");
        let saloon = at("vec3 seen=room*.55+vec3(.021,.028,.03)*second;");
        let gate = at("if(vCar.z<railCab.y&&railCab.z>.02){");
        let cab = at("seen=mix(seen,cabin*(0.08+.3*graze)/max(.01,diffuseColor.a),smoothstep(.02,.1,railCab.z));");
        let out = at("outgoingLight+=seen;");
        assert!(strip < saloon && saloon < gate && gate < cab && cab < out);
        // 유리에 비쳐 더해지는 빛. 곧게 볼 때 옆 유리의 알파는 0.115다.
        let [strip, bulb] = [0.115 * 0.55 * (0.48 + 1.15), VEIL * (0.42 + TUBE) * CEILING];
        assert!(bulb < 0.7 * strip, "{bulb} {strip}");
        // 운전석에서 앞쪽으로 본 옆 유리에는 앞쪽만 비친다. 옅게라도 보이되 벽보다 어둡다.
        const { assert!(0. < DARK_PANE && DARK_PANE < FRONT && FRONT < 0.62) };
        let params = Params {
            kind: "MeshStandardMaterial".into(),
            colors: true,
            normals: true,
            fog: true,
            coach: true,
            lights: Lights { hemisphere: 1, ..Default::default() },
            ..Default::default()
        };
        translate(&params, "rail-v3-glass", &glass).unwrap_or_else(|e| panic!("{e}"));
    }

    /// 어두운 운전실의 단추와 눈금은 운전대의 면에서만 밝아진다. 유리는 그 빛을 모르고, 벽은 전처럼 어둡다.
    #[test]
    fn the_dark_desk_is_read_by_its_own_light() {
        use super::{BUTTON, SHELF};
        use crate::{program::{Lights, Params}, translate};
        let get = |name: &str| patched("MeshStandardMaterial", name).unwrap();
        let body = get("rail-v3-body");
        let text = &body.fragment;
        let (from, to) = (text.find("float shelf=").unwrap(), text.find("night+=").unwrap());
        // 낮과 실내등을 켠 때(railCab.x가 1)는 이 갈래에 들어오지 않는다.
        let dark = text.find("railCab.x<1.0&&lumen<1.2").unwrap();
        let inside = text.find("if(fitting&&deep<1.14&&abs(viewer.x)<railSize.x").unwrap();
        assert!(dark < inside && inside < from && from < to);
        assert!(text[to..].starts_with("night+=diffuseColor.rgb*railPower.x*"));
        assert!(text.contains("vec3 night=outgoingLight*(.035+.22*desk)+diffuseColor.rgb*vec3(.55,.78,1.0)*.075*near;"));
        assert!(!get("rail-v3-glass").fragment.contains("shelf"));
        // 가장 흰 면도 번짐이 시작되는 밝기(`bright.frag`의 0.81)에 못 미치고, HDR의 표시는 `lamps`의 등에만 붙는다.
        const { assert!(SHELF + BUTTON < 0.5 * 0.81) };
        assert_eq!(text.matches("totalEmissiveRadiance=").count(), 1);
        let params = Params {
            kind: "MeshStandardMaterial".into(),
            colors: true,
            normals: true,
            fog: true,
            opaque: true,
            coach: true,
            lights: Lights { hemisphere: 1, ..Default::default() },
            ..Default::default()
        };
        translate(&params, "rail-v3-body", &body).unwrap_or_else(|e| panic!("{e}"));
    }

    #[test]
    fn green_ground_is_not_paved() {
        let ground = patched("MeshStandardMaterial", "seoul-terrain").unwrap();
        assert!(ground.fragment.contains("urban*=1.-verge;"));
    }

    #[test]
    fn only_the_outer_ballast_floor_mixes_soil() {
        for name in ["seoul-floor-ballast", "seoul-shoulder-ballast"] {
            let source = patched("MeshStandardMaterial", name).unwrap();
            let text = &source.fragment;
            assert_eq!(
                text.contains("float soil="),
                name == "seoul-shoulder-ballast"
            );
            assert_eq!(text.matches("/15.;").count(), 2);
            assert_eq!(text.matches("texture2D(map,").count(), 2);
        }
    }

    /// 자갈 바닥은 모두 돌의 모형처럼 빛을 받고, 해와 전조등이 있는 변형도 옮겨진다.
    #[test]
    fn ballast_floors_take_light_like_stones() {
        use crate::{program::{Lights, Params}, translate};
        for name in ["seoul-ballast", "seoul-yard-ballast", "seoul-floor-ballast", "seoul-shoulder-ballast"] {
            let source = patched("MeshStandardMaterial", name).unwrap();
            let text = &source.fragment;
            for part in ["#define RE_Direct RE_Direct_Stones", "stoneRelief=normal-", "normal=normalize(normal+.728*", "float skim=", "#if NUM_DIR_LIGHT_SHADOWS > 0\n    diffuseColor.rgb*=1.-.065*"] {
                assert_eq!(text.matches(part).count(), 1, "{name}: {part}");
            }
            // 눕히는 것은 비와 눈을 덮은 뒤, 빛을 받기 앞이다.
            let at = |part: &str| text.find(part).unwrap();
            assert!(at("#include <normal_fragment_maps>") < at("vec3 skyward=") && at("vec3 skyward=") < at("#include <lights_fragment_begin>"), "{name}");
            // 넓은 바닥의 몫은 재질의 색에 들어 있다. 두 번 곱하지 않는다.
            assert_eq!(text.contains(super::BED_SHARE), ["seoul-ballast", "seoul-yard-ballast"].contains(&name), "{name}");
            let p = Params {
                kind: "MeshStandardMaterial".into(),
                instancing: name == "seoul-yard-ballast",
                colors: true,
                normals: true,
                fog: true,
                opaque: true,
                maps: vec![("map".into(), 0), ("normalMap".into(), 0)],
                lights: Lights { directional: 1, spot: 2, point: 5, hemisphere: 1, directional_shadows: 1, spot_shadows: 1 },
                ..Params::default()
            };
            // 화질 낮음에는 해의 그림자가 없다.
            let low = Params { lights: Lights { directional: 1, spot: 2, point: 5, hemisphere: 1, ..Lights::default() }, ..p.clone() };
            for source in [super::super::program::COVER.patch(&source, 0.8), source] {
                for p in [&p, &low] {
                    translate(p, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
                }
            }
        }
    }

    /// 바닥에 넣은 그늘이 화면의 그늘과 같은 거리에서 옅어진다.
    #[test]
    fn the_floor_loses_its_shade_where_the_stones_do() {
        assert!(include_str!("glsl/occlusion.frag").contains("smoothstep(20.,46.,a)"));
        let floor = patched("MeshStandardMaterial", "seoul-ballast").unwrap();
        assert!(floor.fragment.contains("(1.-smoothstep(20.,46.,vViewPosition.z))"));
    }

    #[test]
    fn rust_follows_every_rail_and_translates() {
        use crate::{program::{Lights, Params}, translate};
        for (kind, name, seen) in [("MeshStandardMaterial", "weathered-sleeper", "vTieSpread"), ("MeshBasicMaterial", "floor-mirror-v2", "vMirrorSize")] {
            let lit = kind == "MeshStandardMaterial";
            let p = Params {
                kind: kind.into(),
                instancing: true,
                instance_color: true,
                normals: true,
                fog: lit,
                opaque: lit,
                lights: if lit { Lights { hemisphere: 1, ..Lights::default() } } else { Lights::default() },
                ..Params::default()
            };
            let source = patched(kind, name).unwrap();
            assert!(source.vertex.contains(seen) && source.fragment.contains(seen), "{name}");
            translate(&p, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        // 자갈의 바닥. 마른 때와 비 올 때 모두 옮겨진다.
        for name in [
            "seoul-ballast",
            "seoul-floor-ballast",
            "seoul-shoulder-ballast",
        ] {
            let p = Params {
                kind: "MeshStandardMaterial".into(),
                colors: true,
                normals: true,
                fog: true,
                opaque: true,
                maps: vec![("map".into(), 0), ("normalMap".into(), 0)],
                lights: Lights { hemisphere: 1, ..Lights::default() },
                ..Params::default()
            };
            let dry = patched("MeshStandardMaterial", name).unwrap();
            for source in [super::super::program::COVER.patch(&dry, 0.8), dry] {
                translate(&p, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
            }
        }
        // 멀리서도 남는 벽등.
        let p = Params { kind: "MeshBasicMaterial".into(), instancing: true, instance_color: true, normals: true, fog: true, ..Params::default() };
        let lamp = patched("MeshBasicMaterial", "seoul-tunnel-lamp").unwrap();
        translate(&p, "seoul-tunnel-lamp", &lamp).unwrap_or_else(|e| panic!("tunnel lamp: {e}"));
        // 가로수의 껍질과 잎 진 잔가지.
        for name in ["seoul-bark", "seoul-leaves", "seoul-twigs"] {
            let cards = name != "seoul-bark";
            let p = Params {
                kind: "MeshStandardMaterial".into(),
                instancing: true,
                instance_color: true,
                colors: true,
                normals: true,
                fog: true,
                opaque: true,
                double: cards,
                alpha_test: cards,
                maps: if cards { vec![("map".into(), 0)] } else { vec![] },
                lights: Lights { hemisphere: 1, ..Lights::default() },
                ..Params::default()
            };
            let source = super::super::program::COVER.patch(&patched("MeshStandardMaterial", name).unwrap(), 0.5);
            translate(&p, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        // 계절과 눈을 함께 받는 나무와 찻길.
        for name in ["seoul-canopy", "seoul-yard-ballast", "seoul-shoulder-ballast", "seoul-grass", "seoul-lawn", "depot grass", "Street paving", "Street markings", "Sidewalk pavers"] {
            let p = Params {
                kind: "MeshStandardMaterial".into(),
                instancing: true,
                instance_color: name == "seoul-canopy",
                colors: true,
                normals: true,
                fog: true,
                opaque: true,
                alpha_test: name == "seoul-canopy",
                maps: if name == "seoul-yard-ballast" { vec![("map".into(), 0), ("normalMap".into(), 0)] } else { vec![("map".into(), 0)] },
                lights: Lights { hemisphere: 1, ..Lights::default() },
                ..Params::default()
            };
            let source = super::super::program::COVER.patch(&patched("MeshStandardMaterial", name).unwrap(), 0.5);
            translate(&p, name, &source).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }
}
