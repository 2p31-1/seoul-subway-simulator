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
		float base=pane?.085:lamp>.003?.42:.05;
		float share=base+(1.-base)*pow(1.-facing,5.);
		reflectedLight.indirectDiffuse*=1.-share;
		reflectedLight.directDiffuse*=1.-share;
		reflectedLight.indirectSpecular=reflectedLight.indirectSpecular*(1.-share)+seen*share;
	}
	";

fn patch(_: &mut String, fragment: &mut String) {
    // 깊이만 그리거나 환경맵이 없는 변형은 그대로 둔다.
    if !fragment.contains("vec3 getIBLRadiance(") || !fragment.contains(SUM) {
        return;
    }
    *fragment = fragment.replacen(OLD, "", 1).replacen(SUM, &format!("{COAT}{SUM}"), 1);
}
