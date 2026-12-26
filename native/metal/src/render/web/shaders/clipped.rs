//! 다듬은 관목과 꽃처럼 그림 없이 모형으로 만든 잎(`scene/clipped_leaves.rs`). 잎을 그림판으로 그리는
//! 가로수와는 다른 원문을 쓴다. 매끈한 덩어리의 가장자리를 잎 크기로 뜯고 얼룩을 준다.
use super::look::swap;
use super::program::Source;

/// 색에서 붉은빛보다 푸른빛이 세면 늘푸른나무다.
pub fn leaves(plain: Source) -> Source {
    let vertex = swap(&plain.vertex, "void main() {", "varying vec3 vLeafSpot;\nvoid main() {");
    let vertex = swap(
        &vertex,
        "#include <begin_vertex>",
        "#include <begin_vertex>
  vLeafSpot=position;
  #ifdef USE_INSTANCING
  vLeafSpot=mat3(instanceMatrix)*position;
  #endif",
    );
    let fragment = swap(&format!("{HEAD}{}", plain.fragment), "#include <color_fragment>", &format!("#include <color_fragment>{BODY}"));
    Source { vertex: vertex.into(), fragment: fragment.into(), ..plain }
}

const HEAD: &str = "#define SEOUL_GROUND_WEATHER
float groundDust=0.;float snowRetention=1.;
uniform vec4 season;
varying vec3 vLeafSpot;
float leafSpeck(vec3 p){return fract(sin(dot(p,vec3(12.9898,78.233,39.425)))*43758.5453);}
";
const BODY: &str = "
  #ifdef USE_COLOR
  float ever=smoothstep(.86,.90,vColor.b/max(vColor.r,.0001));
  float falls=1.-ever;
  vec3 leafAt=vLeafSpot/.085;
  vec3 leafStep=fwidth(leafAt);
  float fine=1.-smoothstep(.35,1.2,max(leafStep.x,max(leafStep.y,leafStep.z)));
  float speck=leafSpeck(floor(leafAt));
  float rim=1.-abs(dot(normalize(vNormal),normalize(vViewPosition)));
  if(leafSpeck(floor(leafAt)+17.)<fine*(.05+.8*rim*rim)) discard;
  if(leafSpeck(floor(vLeafSpot/.24)+31.)<season.y*falls) discard;
  vec3 now=diffuseColor.rgb*mix(1.,.62+.76*speck,fine);
  float light=dot(now,vec3(.30,.59,.11));
  vec3 turned=light*mix(vec3(1.95,1.25,.30),vec3(2.15,.82,.38),smoothstep(.13,.24,vColor.b/max(vColor.g,.0001)));
  now=mix(now,turned,season.z*falls);
  now*=mix(vec3(1.),vec3(1.42,1.34,.86),season.w*falls);
  diffuseColor.rgb=now;
  #endif";

#[cfg(test)]
mod tests {
    use super::super::program::{COVER, Lights, Params, patched};
    use super::super::translate;

    /// 눈이 없을 때와 있을 때, 하나씩 놓일 때와 여럿이 한꺼번에 놓일 때.
    #[test]
    fn clipped_leaves_are_translated() {
        let own = patched("MeshStandardMaterial", "seoul-clipped").unwrap();
        for source in [COVER.patch(&own, 0.55_f64), own] {
            for instancing in [false, true] {
                let p = Params {
                    kind: "MeshStandardMaterial".into(),
                    instancing,
                    instance_color: instancing,
                    colors: true,
                    normals: true,
                    fog: true,
                    opaque: true,
                    double: true,
                    lights: Lights { hemisphere: 1, ..Lights::default() },
                    ..Params::default()
                };
                let made = translate(&p, "seoul-clipped", &source).unwrap_or_else(|e| panic!("{instancing}: {e}"));
                assert!(made.blocks.iter().any(|b| b.slots.contains_key("season")));
            }
        }
    }
}
