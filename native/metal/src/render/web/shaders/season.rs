//! 계절에 따라 바뀌는 풀과 나무의 색. `season`은 (마른 풀, 잎이 진 정도, 단풍, 새잎)이고
//! 값은 seoul-port의 `scene/season.rs`가 날짜로 정한다. 모두 0이면 여름의 색 그대로다.
//!
//! 색은 날짜가 적힌 역 사진과 눈으로 견준 어림이다.
use super::{look::swap, program::LIBRARY};
use crate::Source;

/// 역 바깥의 여름 사진 174장에서 풀과 나무의 색상은 70~90도에 모인다. 붉은빛이 그보다 적은 초록만
/// 그쪽으로 옮긴다. 푸른빛이 초록만큼 센 물과 유리는 그대로다. 하늘빛을 받으면 더 푸르러지므로 재질에서는
/// 사진의 비(약 0.8)보다 조금 낮은 0.74로 둔다.
const SUMMER: &str = "
  {
    vec3 now=diffuseColor.rgb;
    float green=smoothstep(.03,.16,(now.g-max(now.r,now.b))/max(now.g,.001));
    diffuseColor.r=mix(now.r,max(now.r,.74*now.g),.75*green);
  }";

/// 풀밭, 논밭, 숲. 초록인 것만 바꾸고 흙과 포장, 물은 둔다.
pub fn ground(text: &str) -> String {
    let text = format!("uniform vec4 season;\n{text}");
    swap(&text, "  diffuseColor.rgb=mix(soil,aerial,distant);", &format!("  diffuseColor.rgb=mix(soil,aerial,distant);{SUMMER}{YEAR}"))
}
const YEAR: &str = "
  if(season.x+season.w>0.){
    vec3 now=diffuseColor.rgb;
    float plant=smoothstep(.36,.60,(now.g-now.b)/max(now.g,.001))*(1.-smoothstep(1.08,1.35,now.r/max(now.g,.001)));
    // 위성 영상과 섞여 옅어진 풀빛도 마른다. 포장과 흙은 푸른빛이 붉은빛보다 세지 않다.
    plant=max(plant,smoothstep(.03,.12,(now.g-max(now.r,now.b))/max(now.g,.001)));
    plant*=1.-smoothstep(.26,.68,classes.r);
    // 숲에는 소나무가 무리를 지어 남는다.
    float pines=classes.g*smoothstep(-.05,.30,patches);
    float light=dot(now,vec3(.30,.59,.11));
    vec3 dead=light*mix(vec3(1.62,1.24,.74),vec3(1.62,1.16,.86),classes.g);
    diffuseColor.rgb=mix(now,dead,plant*season.x*(1.-.85*pines));
    diffuseColor.rgb*=mix(vec3(1.),vec3(1.24,1.20,.92),plant*season.w*(1.-pines));
  }";

/// 돌이나 흙의 재질에 풀색을 칠한 면과 풀 다발, 덩굴. 초록인 만큼만 마른다.
pub fn grass(text: &str) -> String {
    let text = format!("uniform vec4 season;\n{text}");
    swap(
        &text,
        "#include <color_fragment>",
        &format!("#include <color_fragment>{SUMMER}{DRYING}"),
    )
}
const DRYING: &str = "
  if(season.x+season.w>0.){
    vec3 now=diffuseColor.rgb;
    float plant=smoothstep(-.12,.06,(now.g-now.r)/max(now.g,.001));
    float light=dot(now,vec3(.30,.59,.11));
    diffuseColor.rgb=mix(now,light*vec3(1.62,1.24,.74),plant*season.x);
    diffuseColor.rgb*=mix(vec3(1.),vec3(1.24,1.20,.92),plant*season.w);
  }";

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
    let text = format!("#define SEOUL_GROUND_WEATHER\nfloat groundDust=0.;float snowRetention=1.;\nuniform vec4 season;\n{text}");
    let text = swap(&text, "void main() {", &format!("{CROWN}void main() {{"));
    swap(
        &text,
        "#include <color_fragment>",
        "#include <color_fragment>
  #if defined( USE_COLOR ) && defined( USE_MAP )
  {
    vec3 summer=diffuseColor.rgb;
    float green=smoothstep(.03,.16,(summer.g-max(summer.r,summer.b))/max(summer.g,.001));
    diffuseColor.r=mix(summer.r,max(summer.r,.74*summer.g),.75*green);
  }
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
    now=mix(now,(.040+.22*light)*vec3(1.20,.97,.82),season.y*falls);
    // 소나무는 겨울에 어둡고 누런 풀빛이다(#19570).
    now*=mix(vec3(1.),vec3(.86,.72,.70),season.y*ever);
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
    // 잔가지가 한 화소보다 촘촘해지는 먼 나무에서는 위로 선 고운 결을 굵은 가지 사이에 채운다.
    float cell=exp2(ceil(log2(max(pixel,.00001)*.7)));
    float haze=step(limbSpeck(floor(vMapUv/vec2(cell,2.*cell))),.30*smoothstep(.03,.12,reach)*smoothstep(.0015,.0035,pixel));
    limbs=max(limbs,haze);
    // 갈래 아래는 그림의 줄기 그대로다.
    // 아래로 처진 조각은 줄기에서 떨어져 떠 보이므로 그리지 않는다.
    if(fork.y<0.) limbs=abs(fork.x)<.035?1.:limbs*step(-.35*abs(fork.x),fork.y);
    diffuseColor.a*=mix(1.,limbs,season.y*falls);
    snowRetention=1.-.78*season.y*falls;
  }
  #endif",
    )
}

/// 숲 그림판의 잎 진 가지.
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
  // 가늘어도 한 화소는 지키고, 잔가지 사이가 세 화소보다 좁으면 그리지 않는다.
  float wide=max(width,.4*pixel);
  return step(from,reach)*step(from>0.?3.*pixel:0.,reach/count)*(1.-smoothstep(wide-.5*pixel,wide+.6*pixel,off));
}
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

/// 입체 가로수의 껍질. 모형의 누런 갈색을 겨울 사진의 회갈색(#684, #709)으로 낮추고 골과 얼룩을 준다.
pub fn bark(plain: Source) -> Source {
    let fragment = swap(&format!("varying vec3 vLeafSpot;\n{SPECKS}{}", plain.fragment), "#include <color_fragment>", "#include <color_fragment>
  {
    float across=max(length(dFdx(vLeafSpot)),length(dFdy(vLeafSpot)));
    float near=1.-smoothstep(.006,.03,across);
    float grain=barkNoise(vLeafSpot*vec3(46.,7.,46.));
    float patches=barkNoise(vLeafSpot*vec3(9.,6.,9.)+7.);
    vec3 now=diffuseColor.rgb;
    now=mix(now,dot(now,vec3(.30,.59,.11))*vec3(1.05,1.,.93),.72);
    diffuseColor.rgb=now*(.80+.30*smoothstep(.3,.7,patches))*mix(.92,.66+.52*grain,near);
  }");
    Source { vertex: canopy_vertex(&plain.vertex).into(), fragment: fragment.into(), ..plain }
}

/// 가로수의 잎가지 판(`flora.rs`의 그림).
pub fn leaves(plain: Source) -> Source {
    let head = format!("uniform vec4 season;\nvarying vec3 vLeafSpot;\n{SPECKS}{CARD}");
    let fragment = card(&format!("{head}{}", plain.fragment), &format!("{SUMMER}{FALL}{THIN}"));
    Source { vertex: canopy_vertex(&plain.vertex).into(), fragment: glowing(&fragment).into(), ..plain }
}
/// 옆으로 선 판은 납작한 줄로 보이므로 잎을 솎는다. 판의 법선은 수관을 따르므로 화면에서 다시 구한다.
const THIN: &str = "
  {
    vec3 flatNormal=cross(dFdx(vViewPosition),dFdy(vViewPosition));
    float facing=abs(dot(flatNormal,vViewPosition))/max(length(flatNormal)*length(vViewPosition),1e-9);
    diffuseColor.a*=smoothstep(.04,.30,facing);
  }";

/// 잎은 빛을 통과시킨다. 앞면만 빛을 받으면 바깥 카메라의 대비(`composite.frag`)에서 그늘 쪽이 검게 뭉갠다.
/// 여름과 가을의 거리 사진 14장에서 잎의 밝기는 가운데 값이 25~135이고 대개 50~85다. 세기는 거기에 맞춘 어림이다.
fn glowing(text: &str) -> String {
    let lit = swap(
        &LIBRARY.chunks["lights_physical_pars_fragment"],
        "reflectedLight.directDiffuse += irradiance * diffuseBRDF * ( 1.0 - F );",
        "float leafSpread=mix(dotNL,saturate(.5*dot(geometryNormal,directLight.direction)+.5),.6);
	float leafThrough=.45*pow2(saturate(-dot(geometryViewDir,directLight.direction)));
	reflectedLight.directDiffuse+=directLight.color*diffuseBRDF*(leafSpread*vec3(1.10,1.04,.86)+leafThrough*vec3(1.35,1.25,.45));",
    );
    // 수관 안의 그림자는 잎 몇 장을 지난 빛이라 새까맣지 않다.
    const SHADE: &str = "getSoftShadow( directionalShadowMap[ i ], directionalLightShadow.shadowMapSize, directionalLightShadow.shadowIntensity, directionalLightShadow.shadowBias, directionalLightShadow.shadowRadius, directionalLightShadow.shadowSpread, directionalLightShadow.shadowSteep, vDirectionalShadowCoord[ i ] )";
    let lights = swap(&LIBRARY.chunks["lights_fragment_begin"], SHADE, &format!("mix( .22, 1., {SHADE} )"));
    let text = swap(text, "#include <lights_physical_pars_fragment>", &lit);
    let text = swap(&text, "#include <lights_fragment_begin>", &lights);
    // 하늘빛은 앞뒤에서 함께 든다.
    swap(&text, "#include <aomap_fragment>", "#include <aomap_fragment>
	reflectedLight.indirectDiffuse*=vec3(1.62,1.50,1.15);")
}
const FALL: &str = "
  {
    float ever=smoothstep(.66,.74,vColor.b/max(vColor.r,.0001));
    float falls=1.-ever;
    if(barkSpeck(floor(vLeafSpot/.11)+31.)<season.y*falls) discard;
    diffuseColor.a*=cardGain(.20);
    vec3 now=diffuseColor.rgb;
    float light=dot(now,vec3(.30,.59,.11));
    // 물든 은행잎은 푸른 잎보다 훨씬 밝은 노랑이다. 벚나무와 느티나무는 붉은 갈색이다.
    vec3 turned=light*mix(vec3(3.35,2.30,.22),vec3(2.55,1.02,.40),smoothstep(.13,.24,vColor.b/max(vColor.g,.0001)));
    now=mix(now,turned,season.z*falls);
    now*=mix(vec3(1.),vec3(1.42,1.34,.86),season.w*falls);
    diffuseColor.rgb=now*mix(vec3(1.),vec3(.86,.76,.74),season.y*ever);
  }";

/// 잎이 진 가로수의 잔가지 판. 멀어지면 가는 가지가 그림의 밉맵에서 흐려지므로 더 크게 살린다.
pub fn twigs(plain: Source) -> Source {
    let fragment = card(&format!("{CARD}{}", plain.fragment), "
  diffuseColor.a*=cardGain(.55);
  diffuseColor.rgb*=vec3(.42,.37,.33);");
    Source { fragment: fragment.into(), ..plain }
}

/// 판의 앞뒤가 같은 빛을 받는다. 법선은 판이 아니라 수관의 둥근 모양을 따른다.
fn card(text: &str, colour: &str) -> String {
    let text = swap(text, "#include <color_fragment>", &format!("#include <color_fragment>{colour}"));
    swap(
        &text,
        "#include <normal_fragment_begin>",
        "#include <normal_fragment_begin>
  #ifdef DOUBLE_SIDED
  normal*=faceDirection;
  nonPerturbedNormal=normal;
  #endif",
    )
}
const CARD: &str = "
#ifdef USE_MAP
float cardGain(float each){
  vec2 texel=vMapUv*vec2(2048.,768.);
  return 1.+each*max(0.,log2(max(length(dFdx(texel)),length(dFdy(texel)))));
}
#else
float cardGain(float each){return 1.;}
#endif
";

const SPECKS: &str = "
float barkSpeck(vec3 p){return fract(sin(dot(p,vec3(12.9898,78.233,39.425)))*43758.5453);}
float barkNoise(vec3 p){
  vec3 i=floor(p),f=fract(p);
  f=f*f*(3.-2.*f);
  vec2 e=vec2(0.,1.);
  return mix(
    mix(mix(barkSpeck(i),barkSpeck(i+e.yxx),f.x),mix(barkSpeck(i+e.xyx),barkSpeck(i+e.yyx),f.x),f.y),
    mix(mix(barkSpeck(i+e.xxy),barkSpeck(i+e.yxy),f.x),mix(barkSpeck(i+e.xyy),barkSpeck(i+e.yyy),f.x),f.y),f.z);
}
";
