//! 정점에서 화소로 넘기는 값을 줄인다. 애플의 GPU는 한 패스에서 보이는 정점의 값을 모두 메모리에 모아 둔 뒤에
//! 화소를 칠하므로, 넘기는 값이 많을수록 그 자리가 커진다. 그림자 지도에서의 자리와 안개의 거리는 이미 넘기는
//! 위치와 법선에서 그대로 셈할 수 있다.
use super::{look::swap, program::Params};
use std::collections::BTreeMap;

/// 위치와 법선을 넘기는 재질인지. 조각 셰이더의 `SEOUL_LEAN`이 된다.
pub fn fits(p: &Params) -> bool {
    p.normals && !p.flat && ["Standard", "Physical", "Lambert", "Phong"].iter().any(|kind| p.kind.contains(kind))
}

/// 조각 셰이더가 읽지 않는 값은 `glsl::translate`가 정점 쪽에서도 뺀다.
pub fn chunks(chunks: &mut BTreeMap<String, String>) {
    let mut at = |name: &str, from: &str, to: &str| {
        let text = chunks.get_mut(name).unwrap_or_else(|| panic!("셰이더 조각 {name} 없음"));
        *text = swap(text, from, to);
    };
    at("fog_pars_fragment", "\tvarying float vFogDepth;", "\t#ifdef SEOUL_LEAN\n\t#define vFogDepth vViewPosition.z\n\t#else\n\tvarying float vFogDepth;\n\t#endif");
    for (matrix, place, count) in [
        ("spotLightMatrix", "vSpotLightCoord", "NUM_SPOT_LIGHT_COORDS"),
        ("directionalShadowMatrix", "vDirectionalShadowCoord", "NUM_DIR_LIGHT_SHADOWS"),
    ] {
        let given = format!("varying vec4 {place}[ {count} ];");
        let made = format!("\n#ifdef SEOUL_LEAN\nuniform mat4 {matrix}[ {count} ];\nvec4 {place}[ {count} ];\n#else\n{given}\n#endif\n");
        at("shadowmap_pars_fragment", &given, &made);
    }
    let lights = chunks.get_mut("lights_fragment_begin").expect("셰이더 조각 lights_fragment_begin 없음");
    lights.insert_str(0, PLACE);
}

/// `shadowmap_vertex`와 같은 셈.
const PLACE: &str = "
#if defined( SEOUL_LEAN ) && ( NUM_SPOT_LIGHT_COORDS > 0 || ( defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0 ) )
{
	vec3 leanPlace = ( - vViewPosition - viewMatrix[ 3 ].xyz ) * mat3( viewMatrix );
	vec3 leanNormal = vNormal * mat3( viewMatrix );
	#if defined( USE_SHADOWMAP ) && NUM_DIR_LIGHT_SHADOWS > 0
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_DIR_LIGHT_SHADOWS; i ++ ) {
		vDirectionalShadowCoord[ i ] = directionalShadowMatrix[ i ] * vec4( leanPlace + leanNormal * directionalLightShadows[ i ].shadowNormalBias, 1.0 );
	}
	#pragma unroll_loop_end
	#endif
	#if NUM_SPOT_LIGHT_COORDS > 0
	#pragma unroll_loop_start
	for ( int i = 0; i < NUM_SPOT_LIGHT_COORDS; i ++ ) {
		vSpotLightCoord[ i ] = vec4( leanPlace, 1.0 );
		#if ( defined( USE_SHADOWMAP ) && UNROLLED_LOOP_INDEX < NUM_SPOT_LIGHT_SHADOWS )
			vSpotLightCoord[ i ].xyz += leanNormal * spotLightShadows[ i ].shadowNormalBias;
		#endif
		vSpotLightCoord[ i ] = spotLightMatrix[ i ] * vSpotLightCoord[ i ];
	}
	#pragma unroll_loop_end
	#endif
}
#endif
";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        glsl::translate,
        program::{LIBRARY, Lights, assemble},
    };

    #[test]
    fn a_pixel_finds_its_own_place_in_the_shadow() {
        let lights = Lights { directional: 1, spot: 2, point: 2, hemisphere: 1, directional_shadows: 1, spot_shadows: 1 };
        let plain = Params { kind: "MeshStandardMaterial".into(), normals: true, fog: true, shadows: true, opaque: true, lights, ..Default::default() };
        let count = |p: &Params| {
            let (vertex, fragment) = assemble(p, &LIBRARY.library["MeshStandardMaterial"]).unwrap();
            let made = translate(&vertex, &fragment).unwrap();
            (made.fragment.matches("@location(").count(), fragment)
        };
        // 위치와 법선만 남는다. 하나는 셰이더가 내보내는 색이다.
        let (lean, text) = count(&plain);
        assert_eq!(lean, 3);
        assert!(text.contains("vDirectionalShadowCoord[ 0 ] = directionalShadowMatrix[ 0 ] *"));
        // 법선을 넘기지 않는 재질은 전처럼 정점에서 셈한다.
        assert_eq!(count(&Params { flat: true, ..plain }).0, 5);
    }
}
