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

/// 빈터와 단지의 잔디. 무늬 그림이 없으므로 지도의 미터로 풀 다발과 잎을 그리고 계절색을 입힌다.
/// 다발의 크기와 얼룩의 세기는 어림이다.
pub fn lawn(plain: super::program::Source) -> super::program::Source {
    let vertex = swap(
        &format!("varying vec2 vLawnAt;\n{}", plain.vertex),
        "#include <begin_vertex>",
        "#include <begin_vertex>
  vLawnAt=position.xz;",
    );
    let fragment = swap(
        &format!("{LAWN}{}", grass(&plain.fragment)),
        "#include <color_fragment>",
        "#include <color_fragment>
  {
    float pixel=max(length(dFdx(vLawnAt)),length(dFdy(vLawnAt)));
    // 화소보다 작은 무늬는 평균인 .5로 돌아간다.
    float worn=lawnNoise(vLawnAt/5.3);
    float clump=mix(lawnNoise(vLawnAt/.62),.5,smoothstep(.2,.6,pixel));
    float tuft=mix(lawnNoise(vLawnAt/.11),.5,smoothstep(.04,.11,pixel));
    float blade=mix(lawnNoise(vLawnAt/vec2(.013,.034)),.5,smoothstep(.006,.022,pixel));
    diffuseColor.rgb*=1.+.34*(worn-.5)+.5*(clump-.5)+.6*(tuft-.5)+.8*(blade-.5);
    // 밟혀서 닳은 자리에는 마른 풀과 흙이 비친다.
    float bald=smoothstep(.66,.90,.55*worn+.30*clump+.15*tuft);
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.150,.118,.074)*(.7+.6*tuft),.7*bald);
  }",
    );
    super::program::Source { vertex: vertex.into(), fragment: fragment.into(), ..plain }
}
const LAWN: &str = "varying vec2 vLawnAt;
float lawnSpeck(vec2 p){return fract(sin(dot(mod(p,289.),vec2(12.9898,78.233)))*43758.5453);}
float lawnNoise(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(lawnSpeck(i),lawnSpeck(i+vec2(1.,0.)),f.x),mix(lawnSpeck(i+vec2(0.,1.)),lawnSpeck(i+vec2(1.)),f.x),f.y);
}
";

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
    now=mix(now,(.045+.25*light)*vec3(1.08,.99,.90),season.y*falls);
    diffuseColor.rgb=now;
    // 잎이 지면 가지만 남는다. 그림마다 갈래진 자리에서 부챗살로 뻗는 가지를 그린다. 끝으로 갈수록
    // 가늘고 촘촘하다.
    vec2 fork=vMapUv-(vMapUv.y<.5?vec2(vMapUv.x<.54?.315:.757,.17):vec2(vMapUv.x<.5?.263:.75,.55));
    float reach=length(fork);
    float turn=atan(fork.x,fork.y)+.26*(limbNoise(vMapUv*9.)-.5)+.045*(limbNoise(vMapUv*40.+vec2(9.,0.))-.5);
    float pixel=max(length(dFdx(vMapUv)),length(dFdy(vMapUv)));
    float limbs=max(limb(turn*2.1,2.1,reach,.0034-.008*reach,0.,pixel),limb((turn+.3)*5.3,5.3,reach,.0015-.002*reach,.08,pixel));
    limbs=max(limbs,limb((turn+.5*reach)*11.,11.,reach,.0007,.15,pixel));
    limbs=max(limbs,limb((turn-.9*reach)*17.,17.,reach,.0005,.19,pixel));
    limbs=max(limbs,limb((turn+1.3*reach)*23.,23.,reach,.0004,.24,pixel));
    // 멀어서 잔가지가 한 화소보다 가늘면 성긴 점으로 남긴다.
    float cell=exp2(ceil(log2(max(pixel,.00001)*1.4)));
    limbs=mix(limbs,step(limbSpeck(floor(vMapUv/cell)),.30),smoothstep(.0015,.0035,pixel));
    // 갈래 아래는 그림의 줄기 그대로다.
    if(fork.y<0.&&abs(fork.x)<.035) limbs=1.;
    diffuseColor.a*=mix(1.,limbs,season.y*falls);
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
const CROWN: &str = "#if defined( USE_COLOR ) && defined( USE_MAP )
float limbSpeck(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
float limbNoise(vec2 p){
  vec2 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  return mix(mix(limbSpeck(i),limbSpeck(i+vec2(1.,0.)),f.x),mix(limbSpeck(i+vec2(0.,1.)),limbSpeck(i+vec2(1.)),f.x),f.y);
}
// 갈래에서 뻗는 가지 한 벌. 각도를 count로 나눈 칸마다 하나이고 from보다 안쪽에는 없다.
float limb(float turn,float count,float reach,float width,float from,float pixel){
  float off=(.5-abs(fract(turn)-.5))/count*reach;
  return step(from,reach)*(1.-smoothstep(width-.5*pixel,width+.6*pixel,off));
}
#endif
#if defined( USE_COLOR ) && !defined( USE_MAP )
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
