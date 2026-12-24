//! 계절에 따라 바뀌는 풀과 나무의 색. `season`은 (마른 풀, 잎이 진 정도, 단풍, 새잎)이고
//! 값은 seoul-port의 `scene/season.rs`가 날짜로 정한다. 모두 0이면 여름의 색 그대로다.
//!
//! 색은 날짜가 적힌 역 사진과 눈으로 견준 어림이다.
use super::look::swap;

/// 풀밭, 논밭, 숲. 초록인 것만 바꾸고 흙과 포장, 물은 둔다.
pub fn ground(text: &str) -> String {
    let text = format!("uniform vec4 season;\n{text}");
    swap(
        &text,
        "  diffuseColor.rgb=mix(soil,aerial,distant);",
        "  diffuseColor.rgb=mix(soil,aerial,distant);
  if(season.x+season.w>0.){
    vec3 now=diffuseColor.rgb;
    float plant=smoothstep(.36,.60,(now.g-now.b)/max(now.g,.001))*(1.-smoothstep(1.08,1.35,now.r/max(now.g,.001)));
    plant*=1.-smoothstep(.26,.68,classes.r);
    // 숲에는 소나무가 무리를 지어 남는다.
    float pines=classes.g*smoothstep(-.05,.30,patches);
    float light=dot(now,vec3(.30,.59,.11));
    vec3 dead=light*mix(vec3(1.62,1.24,.74),vec3(1.62,1.16,.86),classes.g);
    diffuseColor.rgb=mix(now,dead,plant*season.x*(1.-.85*pines));
    diffuseColor.rgb*=mix(vec3(1.),vec3(1.24,1.20,.92),plant*season.w*(1.-pines));
  }",
    )
}

/// 돌이나 흙의 재질에 풀색을 칠한 면과 풀 다발, 덩굴. 초록인 만큼만 마른다.
pub fn grass(text: &str) -> String {
    let text = format!("uniform vec4 season;\n{text}");
    swap(
        &text,
        "#include <color_fragment>",
        "#include <color_fragment>
  if(season.x+season.w>0.){
    vec3 now=diffuseColor.rgb;
    float plant=smoothstep(-.12,.06,(now.g-now.r)/max(now.g,.001));
    float light=dot(now,vec3(.30,.59,.11));
    diffuseColor.rgb=mix(now,light*vec3(1.62,1.24,.74),plant*season.x);
    diffuseColor.rgb*=mix(vec3(1.),vec3(1.24,1.20,.92),plant*season.w);
  }",
    )
}

/// 나무 한 그루의 색에서 붉은빛보다 푸른빛이 세면 늘푸른나무다(`street_trees.rs`, `pine.rs`).
pub fn canopy(text: &str) -> String {
    // 잎 진 가지에는 눈이 조금만 앉는다. 카드를 통째로 덮으면 회색 잎으로 보인다.
    let text = format!("#define SEOUL_GROUND_WEATHER\nfloat groundDust=0.;float snowRetention=1.;\nuniform vec4 season;\nvarying vec3 vLeafSpot;\n{text}");
    let text = swap(&text, "void main() {", &format!("{CROWN}void main() {{"));
    swap(
        &text,
        "#include <color_fragment>",
        "#include <color_fragment>
  #if defined( USE_COLOR ) && defined( USE_MAP )
  if(season.y+season.z+season.w>0.){
    float ever=smoothstep(.86,.90,vColor.b/max(vColor.r,.0001));
    float falls=1.-ever;
    vec3 now=diffuseColor.rgb;
    float light=dot(now,vec3(.30,.59,.11));
    // 은행나무와 느티나무의 노랑에서 단풍나무와 벚나무의 붉은 갈색까지. 한 그루는 한 가지 색이다.
    float kind=fract(vColor.b/max(vColor.g,.0001)*41.);
    vec3 turned=light*mix(vec3(1.95,1.25,.30),vec3(2.15,.82,.38),smoothstep(.45,.9,kind));
    now=mix(now,turned,season.z*falls);
    now*=mix(vec3(1.),vec3(1.42,1.34,.86),season.w*falls);
    now=mix(now,light*vec3(1.42,1.12,.90),season.y*falls);
    diffuseColor.rgb=now;
    // 잎이 지면 잔가지 사이로 뒤가 보인다. 멀어서 한 화소에 여럿이 들면 고르게 옅어진다.
    vec2 twig=vMapUv*vec2(330.,190.);
    float fine=1.-smoothstep(.35,1.1,max(fwidth(twig.x),fwidth(twig.y)));
    vec2 q=floor(twig);
    float speck=fract(sin(dot(q,vec2(12.9898,78.233)))*43758.5453);
    // 떨어져서 보면 잔가지 대신 가지 다발 사이의 틈이 보인다.
    vec2 bough=vMapUv*vec2(96.,58.);
    float broad=1.-smoothstep(.5,1.4,max(fwidth(bough.x),fwidth(bough.y)));
    float gap=fract(sin(dot(floor(bough),vec2(39.346,11.135)))*24634.6345);
    float open=mix(.42,mix(.16+.62*gap,.02+.95*speck,fine),broad);
    diffuseColor.a*=mix(1.,open,season.y*falls);
    snowRetention=1.-.78*season.y*falls;
  }
  #elif defined( USE_COLOR )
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
  #endif",
    )
}

/// 그림 없는 입체 가로수(`avenue_trees.rs`). 매끈한 잎 덩어리의 가장자리를 잎 크기로 뜯고 얼룩을 준다.
const CROWN: &str = "#if defined( USE_COLOR ) && !defined( USE_MAP )
float leafSpeck(vec3 p){return fract(sin(dot(p,vec3(12.9898,78.233,39.425)))*43758.5453);}
#endif
";

pub fn canopy_vertex(text: &str) -> String {
    let text = swap(text, "void main() {", "varying vec3 vLeafSpot;\nvoid main() {");
    swap(
        &text,
        "#include <begin_vertex>",
        "#include <begin_vertex>
  vLeafSpot=position;
  #ifdef USE_INSTANCING
  vLeafSpot=mat3(instanceMatrix)*position;
  #endif",
    )
}
