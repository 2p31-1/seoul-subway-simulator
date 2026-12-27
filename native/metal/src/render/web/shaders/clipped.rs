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
// 이 점을 덮는 잎 가운데 맨 위의 것: 높이(0이면 덮은 잎이 없음)와 가장자리까지의 비.
// 잎은 저마다 다른 쪽으로 길쭉하고 끝이 뾰족하다.
vec2 leafOver(vec3 p){
  vec3 base=floor(p-.5);
  vec2 best=vec2(0.,1.);
  for(int i=0;i<8;i++){
    float n=float(i);
    vec3 cell=base+vec3(mod(n,2.),mod(floor(n*.5),2.),floor(n*.25));
    vec3 h=vec3(leafSpeck(cell),leafSpeck(cell+7.31),leafSpeck(cell+19.17));
    vec3 to=p-cell-.5-.6*(h-.5);
    vec3 along=normalize(h.yzx-.5+vec3(.01,.02,.03));
    float l=dot(to,along);
    float edge=sqrt(max(0.,dot(to,to)-l*l))/.52+l*l/.9;
    float top=fract(h.z*5.7+h.x);
    if(edge<1.&&top>best.x) best=vec2(top,edge);
  }
  return best;
}
";
const BODY: &str = "
  #ifdef USE_COLOR
  float ever=smoothstep(.86,.90,vColor.b/max(vColor.r,.0001));
  float falls=1.-ever;
  vec3 leafAt=vLeafSpot/.048;
  vec3 leafStep=fwidth(leafAt);
  float fine=1.-smoothstep(.3,1.1,max(leafStep.x,max(leafStep.y,leafStep.z)));
  float rim=1.-abs(dot(normalize(vNormal),normalize(vViewPosition)));
  float lost=leafSpeck(floor(vLeafSpot/.085)+31.);
  float shade=.8;
  if(fine>0.){
    vec2 leaf=leafOver(leafAt);
    if(leaf.x<fine*.8*smoothstep(.7,1.,rim)) discard;
    // 성긴 곳으로는 안쪽의 잎과 그늘이 보인다.
    if(leaf.x==0.) leaf=leafOver(leafAt+vec3(5.5,5.8,6.1))*vec2(.45,1.);
    if(fine>.5) lost=fract(leaf.x*3.71);
    float lit=leaf.x>0.?mix(.5,1.25,leaf.x)*(1.-.35*leaf.y*leaf.y):.3;
    shade=mix(.8,lit,fine);
  }
  if(lost<season.y*falls) discard;
  // 가지마다 조금씩 다른 밝기.
  vec3 bough=vLeafSpot*vec3(17.,21.,19.);
  shade*=1.+.13*sin(bough.x+1.7*sin(bough.z))*sin(bough.y+1.3*sin(bough.x*.7));
  vec3 now=diffuseColor.rgb*shade;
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
