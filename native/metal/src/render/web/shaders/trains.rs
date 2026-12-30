//! 전동차 도장의 때와 결. 앞머리가 모서리에서 옆으로 감기는 차(4호선 등)에서 무늬가
//! 끊기지 않게 하고, 바닥보다 낮게 내려온 흰 앞머리를 하부 기기로 보지 않게 한다.
use super::skins::Skin;

pub const SKINS: &[Skin] = &[Skin { key: "rail-v3-body", patch }];

const EDITS: [(&str, &str); 10] = [
    // 때의 평균 색은 거리와 상관없이 같다. 전에는 40 m에서 16 m까지 다가오는 동안 깨끗한 차가 갈색으로 바뀌었다.
    // 무늬는 밉맵이 평균으로 모으므로 멀어도 반짝이지 않는다. `detail`은 평균이 0인 잔결과 지붕의 가는 이음에만 남긴다.
    ("bool nearSkin=seoulSkin && detail>0.;", "bool nearSkin=seoulSkin;"),
    ("wash=low*detail*clamp(.47", "wash=low*clamp(.47"),
    ("wash=detail*(1.-tread)*clamp(.14", "wash=(1.-tread)*clamp(.14"),
    ("vec3(.26,.244,.225),tread*.63*detail)", "vec3(.26,.244,.225),tread*.63)"),
    // 면의 방향에 따라 x와 z를 갈아 쓰면 모서리에 이음매가 생긴다. 이 값은 앞면의 가운데에서
    // 옆면까지 한 방향으로 늘고, 옆면에서는 z에 상수를 더한 것과 같다.
    ("vec2(axis.x>axis.z?vCar.z:vCar.x,vHeight)", "vec2(vCar.z+abs(vCar.x),vHeight)"),
    // 앞면의 때와 옆면의 때를 이어 준다.
    ("float low=1.-smoothstep(-.70,.37,vHeight);", "float low=(1.-smoothstep(-.70,.37,vHeight))*(1.-smoothstep(.12,.58,vCar.z+railSize.z));"),
    ("wash=detail*clamp(.64*sill", "wash=smoothstep(.58,1.2,vCar.z+railSize.z)*clamp(.64*sill"),
    // 지붕의 때는 앞머리 뒤에서 서서히 시작한다. 4호선의 흰 앞머리는 0.58 m보다 길다.
    ("wash=detail*clamp(.33+gutter", "wash=smoothstep(1.1,2.1,vCar.z+railSize.z)*clamp(.33+gutter"),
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

    /// 다가오는 차의 색이 거리로 바뀌지 않는다. 거리에 따라 나타나는 것은 잔결뿐이고, 1 m에 화면의 1%도 바뀌지 않는다.
    #[test]
    fn the_dirt_does_not_depend_on_the_distance() {
        let mut body = super::super::program::patched("MeshStandardMaterial", "rail-v3-body").unwrap().fragment.to_string();
        patch(&mut String::new(), &mut body);
        assert!(body.contains("float detail=1.-smoothstep(256.,1600.,dot(vCarEye,vCarEye));"));
        let washes: Vec<_> = body.lines().filter(|l| l.contains("wash=")).collect();
        assert!(washes.len() >= 5, "{washes:?}");
        assert!(washes.iter().all(|l| !l.contains("detail")), "{washes:?}");
        // 남은 것: 지붕 이음, 옆면의 결, 하부 기기의 얼룩.
        let left: Vec<_> = body.lines().filter(|l| l.contains("detail") && !l.contains("float detail")).map(str::trim).collect();
        assert_eq!(left.len(), 3, "{left:?}");
        assert!(left.iter().any(|l| l.contains("*lip-.39*line)*detail")));
        assert!(left.iter().any(|l| l.starts_with("float polish=detail*(.059+.139*brushed)")));
        assert!(left.iter().any(|l| l.contains("1.+.14*detail*(grime.g-.5)")));
        let fade = |d: f64| {
            let t = ((d * d - 256.) / 1344.).clamp(0., 1.);
            1. - t * t * (3. - 2. * t)
        };
        // 얼룩의 무늬는 평균에서 대개 0.15 안이다(어림).
        for d in 1..200 {
            let step = (fade(f64::from(d)) - fade(f64::from(d + 1))).abs();
            assert!(step * 0.14 * 0.15 < 0.01 && step * 0.198 * 0.15 < 0.01, "{d} m: {step}");
        }
    }
}
