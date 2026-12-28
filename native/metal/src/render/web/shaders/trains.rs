//! 전동차 도장의 때와 결. 앞머리가 모서리에서 옆으로 감기는 차(4호선 등)에서 무늬가
//! 끊기지 않게 하고, 바닥보다 낮게 내려온 흰 앞머리를 하부 기기로 보지 않게 한다.
use super::skins::Skin;

pub const SKINS: &[Skin] = &[Skin { key: "rail-v3-body", patch }];

const EDITS: [(&str, &str); 8] = [
    ("uniform vec2 railPower;", "uniform vec2 railPower;\n        uniform vec2 railCab;"),
    // 운전실 등(railCab.x)이 꺼지면 벽과 천장은 계기에서 나오는 푸른 빛만 받는다. railCab.y는 뒷벽의 자리다.
    // 스스로 빛나는 단추와 등은 그대로다. 밝기는 어림이다.
    (
        "  if(lumen>.13&&abs(coat-14.0)>.25&&railPower.x<1.0){",
        "  if(vCar.z<railCab.y&&railCab.x<1.0&&lumen>.13&&lumen<=1.85&&abs(coat-14.0)>.25&&abs(coat-8.0)>.25&&abs(coat-10.0)>.25){
    vec3 glow=vec3(vCar.x*.6,vCar.y-railSize.y-1.05,vCar.z+railSize.z-1.1);
    float near=1.0/(1.0+2.6*dot(glow,glow));
    float desk=step(5.5,coat)*step(coat,7.5);
    vec3 night=outgoingLight*(.035+.22*desk)+diffuseColor.rgb*vec3(.55,.78,1.0)*.075*near;
    outgoingLight=mix(night,outgoingLight,railCab.x);
  }
  if(lumen>.13&&abs(coat-14.0)>.25&&railPower.x<1.0){",
    ),
    // 면의 방향에 따라 x와 z를 갈아 쓰면 모서리에 이음매가 생긴다. 이 값은 앞면의 가운데에서
    // 옆면까지 한 방향으로 늘고, 옆면에서는 z에 상수를 더한 것과 같다.
    ("vec2(axis.x>axis.z?vCar.z:vCar.x,vHeight)", "vec2(vCar.z+abs(vCar.x),vHeight)"),
    // 앞면의 때와 옆면의 때를 이어 준다.
    ("float low=1.-smoothstep(-.70,.37,vHeight);", "float low=(1.-smoothstep(-.70,.37,vHeight))*(1.-smoothstep(.12,.58,vCar.z+railSize.z));"),
    ("wash=detail*clamp(.64*sill", "wash=detail*smoothstep(.58,1.2,vCar.z+railSize.z)*clamp(.64*sill"),
    // 지붕의 때는 앞머리 뒤에서 서서히 시작한다. 4호선의 흰 앞머리는 0.58 m보다 길다.
    ("wash=detail*clamp(.33+gutter", "wash=detail*smoothstep(1.1,2.1,vCar.z+railSize.z)*clamp(.33+gutter"),
    // 차 끝에서 3 m 안의 칠한 면은 하부 기기가 아니라 앞머리다.
    (
        "bool underframe=seoulSkin && vHeight<-.225 && vCar.z>.62-railSize.z;",
        "bool underframe=seoulSkin && vHeight<-.225 && vCar.z>.62-railSize.z && !(coat>.5 && coat<1.5 && vCar.z<3.-railSize.z);",
    ),
    // 창틀 밑의 그늘을 높이 0.824 m의 띠로 칠해, 창이 없는 끝 벽과 문 옆 벽에도 가로줄이 났다.
    // 창틀의 그늘은 화면 공간의 차폐가 만든다.
    ("    occ*=1.0-.28*(1.0-smoothstep(.0,.058,abs(cabinY-.824)))*smoothstep(.48,1.11,abs(vCar.x));\n", ""),
];

fn patch(_: &mut String, fragment: &mut String) {
    for (old, new) in EDITS {
        *fragment = fragment.replacen(old, new, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edit_finds_its_place() {
        let programs = include_str!("programs.json").replace("\\n", "\n");
        for (old, _) in EDITS {
            assert!(programs.contains(old), "{old}");
        }
    }
}
