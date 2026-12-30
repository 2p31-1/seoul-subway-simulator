//! 도로 차량의 도장과 유리. 가로로 한 번 칠한 하늘빛 대신, 투명 도막에 비친 하늘을
//! 환경맵에서 읽는다. 환경맵에는 거리가 없으므로 지평선 위로 들쭉날쭉한 건물 띠와
//! 그 아래의 어두운 길을 넣는다. 띠의 높이는 추정이다. 가까운 물체는 비치지 않는다.
use super::skins::Skin;

pub const SKINS: &[Skin] = &[Skin { key: "Seoul road vehicles", patch }];

const OLD: &str = "diffuseColor.rgb=mix(diffuseColor.rgb,tint,gain*sky);";
const SUM: &str = "vec3 totalDiffuse = reflectedLight.directDiffuse";
/// `lamp`가 0과 0.01 사이인 면은 도막이 있는 고정색(버스)과 크롬이다.
const COAT: &str = "
	bool pane=lamp<-.5;
	bool coat=enamel>.5||(lamp>.0005&&lamp<.01);
	if(pane||coat){
		vec3 toEye=normalize(vViewPosition);
		float facing=saturate(dot(normal,toEye));
		vec3 ray=inverseTransformDirection(reflect(-toEye,normal),viewMatrix);
		vec2 way=ray.xz/max(length(ray.xz),.001);
		float lot=floor(way.x*6.+3.7)+7.*floor(way.y*6.+3.7);
		float height=.05+.22*fract(sin(lot*12.9898)*4375.85);
		float open=smoothstep(height-.03,height+.03,ray.y);
		float road=smoothstep(.02,-.10,ray.y);
		vec3 seen=getIBLRadiance(toEye,normal,.06);
		seen*=mix(mix(vec3(.38,.36,.35),vec3(.17,.17,.18),road),vec3(1.),open);
		float base=pane?.13:lamp>.003?.42:.05;
		float share=base+(1.-base)*pow(1.-facing,5.);
		reflectedLight.indirectDiffuse*=1.-share;
		reflectedLight.directDiffuse*=1.-share;
		reflectedLight.indirectSpecular=reflectedLight.indirectSpecular*(1.-share)+seen*share;
	}
	";

/// 밤의 시내버스는 실내등이 켜져 안이 들여다보인다. 하늘빛이 어두울 때만 켠다. 켜는 때가 날씨로 달라지지 않게 구름은 뺀다.
/// `lamp`가 -2인 면이 시내버스의 유리이고, 그림판의 아홉째 칸에 의자와 손잡이가 있다.
/// 위에서부터 등이 달린 천장, 통로 건너편의 어두운 창과 창 기둥, 창턱 밑의 벽이 보인다.
/// 건너편은 2.2 m 안쪽에 있는 것으로 보고 보는 방향에 따라 옆으로 민다. 밝기와 깊이는 추정이다.
const CABIN: &str = "
	if(lamp<-1.5){
		vec3 zenith=normalize((viewMatrix*vec4(0.,1.,0.,0.)).xyz);
		float day=dot(clearRadiance(zenith,zenith,.9),vec3(.25,.65,.1));
		float dusk=1.-smoothstep(.06,.30,day);
		float down=fract((1.-vMapUv.y)*float(textureSize(map,0).y)/64.);
		vec3 print=texture2D(map,vMapUv).rgb;
		vec3 look=normalize(vViewPosition);
		vec3 right=normalize(cross(zenith,normal)+vec3(1e-5,0.,0.));
		float lean=clamp(-dot(look,right)/max(dot(look,normal),.15),-3.,3.);
		float along=vMapUv.x+lean*1.33*(dFdx(vMapUv.x)<0.?-1.:1.);
		float bay=abs(fract(along)-.5);
		float tube=smoothstep(.030,.040,down)*(1.-smoothstep(.066,.076,down))*smoothstep(.03,.05,abs(fract(along*1.5)-.5));
		float ceiling=1.-smoothstep(.13,.17,down);
		float pillar=smoothstep(.430,.445,bay);
		float open=smoothstep(.20,.22,down)*(1.-smoothstep(.62,.64,down))*(1.-pillar);
		vec3 wall=mix(vec3(.072,.066,.054),vec3(.022,.020,.017),smoothstep(.62,1.,down));
		vec3 room=mix(wall,vec3(.200,.184,.148)*mix(1.,.6,smoothstep(.07,.15,down)),ceiling);
		room=mix(room,vec3(.013,.016,.021),open);
		room+=vec3(.62,.60,.53)*tube;
		float held=smoothstep(.045,.075,print.g);
		room=mix(room,min(print*1.3,vec3(.16)),held*step(.10,down));
		float shade=smoothstep(.28,.32,down)*(1.-smoothstep(.004,.013,print.g));
		room*=mix(1.,.16,shade);
		totalEmissiveRadiance=mix(totalEmissiveRadiance,room,dusk);
	}
	";

/// 천은 빛나지 않는다. `lamp`가 0.0002인 면이 옷감이다.
const METAL: &str = "float metalnessFactor = metalness;";
const CLOTH: &str = "
	if(lamp>.0001&&lamp<.0004){
		roughnessFactor=.93;
		metalnessFactor=0.;
	}
	";

fn patch(_: &mut String, fragment: &mut String) {
    // 깊이만 그리거나 환경맵이 없는 변형은 그대로 둔다.
    if !fragment.contains("vec3 getIBLRadiance(") || !fragment.contains(SUM) {
        return;
    }
    *fragment = fragment.replacen(METAL, &format!("{METAL}{CLOTH}"), 1).replacen(OLD, "", 1).replacen(SUM, &format!("{COAT}{CABIN}{SUM}"), 1);
}
