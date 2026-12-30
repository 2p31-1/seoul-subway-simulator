//! 본선 바닥 재질의 정점만 낱돌 인스턴스에 맞춘다. 조명·녹·거칠기·법선은 같은 조각 셰이더가 맡는다.
use super::{Source, swap};

// 한 칸의 가운데에서 침목은 앞뒤 0.3125 m에 있다. 칸마다 다른 무늬를 고르되
// 침목 그늘이 돌 위로 움직이지 않게 항상 침목 간격의 정수배만 옮긴다.
const BED: &str = r#"
    #ifdef USE_INSTANCING
        vec2 grainPlace=(modelMatrix*(instanceMatrix*vec4(position,1.))).xz;
        vec2 grainOrigin=(modelMatrix*instanceMatrix[3]).xz;
        float grainTie=floor(dot(grainOrigin,instanceMatrix[2].xz)/.625+.5);
        vBedMetres=vec2(1.96815+position.x,.625*(mod(grainTie,166.)+.5)+position.z);
        vMapUv=vBedMetres/4.15;
        vNormalMapUv=vMapUv;
    #else
        vec2 grainPlace=position.xz;
        vBedMetres=uv*4.15;
    #endif"#;

// 묶음 중심이나 열차 위치가 아닌 카메라에서 낱돌 중심까지의 거리다. 본선·측선 모두
// 100 m까지 제 크기를 유지한다. 116 m부터는 각 면의 세 꼭짓점이 정확히 포개진다.
const GRAINS: &str = r#"#include <begin_vertex>
    #ifdef USE_INSTANCING
    {
        float packedDepth=abs(uv.y);
        vec3 pivot=vec3(uv.x,-floor(packedDepth)/4096.,(fract(packedDepth)-.5)*sign(uv.y));
        vec3 eye=(modelViewMatrix*(instanceMatrix*vec4(pivot,1.))).xyz;
        float grainScale=1.-smoothstep(100.,116.,length(eye));
        transformed=mix(pivot,transformed,grainScale);
    }
    #endif"#;

pub(super) fn grains(bed: Source) -> Source {
    let vertex = swap(&bed.vertex, "vBedMetres=uv*4.15;", BED);
    let vertex = swap(&vertex, "position.xz*.19+position.zx*.11", "grainPlace*.19+grainPlace.yx*.11");
    let vertex = swap(&vertex, "position.zx*.31-position.xz*.17", "grainPlace.yx*.31-grainPlace*.17");
    Source { vertex: swap(&vertex, "#include <begin_vertex>", GRAINS).into(), ..bed }
}

#[cfg(test)]
mod tests {
    use crate::program::{Lights, Params, source};

    #[test]
    fn grains_keep_the_dry_and_wet_bed_shading_through_a_hundred_metres() {
        let p = Params {
            kind: "MeshStandardMaterial".into(),
            instancing: true,
            instance_color: true,
            colors: true,
            normals: true,
            opaque: true,
            fog: true,
            maps: vec![("map".into(), 0), ("normalMap".into(), 0)],
            lights: Lights { hemisphere: 1, ..Lights::default() },
            ..Params::default()
        };
        for suffix in ["", "-weather-0.81"] {
            let key = format!("seoul-ballast-grain{suffix}");
            let bed = source(&p.kind, &format!("seoul-ballast{suffix}")).unwrap().1;
            let stone = source(&p.kind, &key).unwrap().1;
            assert_eq!(stone.fragment, bed.fragment);
            assert!(stone.vertex.contains("smoothstep(100.,116.,length(eye))"));
            crate::translate(&p, &key, &stone).unwrap();
        }
    }
}
