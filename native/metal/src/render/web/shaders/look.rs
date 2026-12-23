//! 실사에 맞춰 웹의 셰이더에 더하는 것. 원문을 읽을 때 한 번 고치므로 빌드 때 옮기는 변형과
//! 실행 중에 옮기는 변형이 같다.
use super::program::Source;
use std::{collections::BTreeMap, sync::Arc};

/// 원문에서 한 번만 나오는 자리를 바꾼다. 원문이 달라지면 조용히 지나가지 않고 멈춘다.
fn swap(text: &str, from: &str, to: &str) -> String {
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
    // 그림자 지도의 가장자리에서 그림자가 칼로 자른 듯 끊기지 않게 한다.
    at(
        chunks,
        "shadowmap_pars_fragment",
        "\t\t\t\t) * 0.2;",
        "\t\t\t\t) * 0.2;
\t\t\t\tvec2 rim = min( shadowCoord.xy, 1.0 - shadowCoord.xy );
\t\t\t\tshadow = mix( 1.0, shadow, smoothstep( 0.0, 0.08, min( rim.x, rim.y ) ) );",
    );
    at(chunks, "roughnessmap_pars_fragment", "#ifdef USE_ROUGHNESSMAP", "uniform float polish;\n#ifdef USE_ROUGHNESSMAP");
    at(
        chunks,
        "opaque_fragment",
        "gl_FragColor = vec4( outgoingLight, diffuseColor.a );",
        "gl_FragColor = vec4( outgoingLight, diffuseColor.a );
#if defined( OPAQUE ) && defined( STANDARD )
\tgl_FragColor.a = 1.0 - polish;
#endif",
    );
}

/// 이름으로 찾는 원문을 고친다.
pub fn source(name: &str, source: Source) -> Source {
    match name {
        "seoul-terrain" => Source { fragment: ground(&source.fragment).into(), ..source },
        _ => source,
    }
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

#[cfg(test)]
mod tests {
    use super::super::program::{LIBRARY, patched};

    #[test]
    fn gloss_is_written_only_by_opaque_standard_materials() {
        let chunk = &LIBRARY.chunks["opaque_fragment"];
        assert!(chunk.contains("1.0 - polish") && chunk.contains("defined( STANDARD )"));
    }

    #[test]
    fn gloss_passes_are_valid() {
        let module = naga::front::wgsl::parse_str(crate::GLOSS).unwrap_or_else(|e| panic!("{}", e.emit_to_string(crate::GLOSS)));
        let mut check = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty());
        check.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    }

    #[test]
    fn green_ground_is_not_paved() {
        let ground = patched("MeshStandardMaterial", "seoul-terrain").unwrap();
        assert!(ground.fragment.contains("urban*=1.-verge;"));
    }
}
