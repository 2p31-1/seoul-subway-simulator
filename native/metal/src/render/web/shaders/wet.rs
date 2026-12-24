//! 비에 젖은 찻길.
use super::look::swap;
use std::sync::Arc;

/// 찻길의 웅덩이에 주변이 비친다. 웅덩이의 자리는 원문이 이미 정해 둔다.
pub fn puddles(text: &Arc<str>) -> String {
    let text = swap(
        text,
        "          float rainFilm=roadRain.x*(.52+.48*puddle);",
        "          float rain=min(roadRain.x,1.);
          // Puddles spread with the rain; 1 is the usual one and 2 the most.
          float brim=.07*(roadRain.x-1.)*step(.001,rain);
          puddle=1.-smoothstep(.346+brim,.468+brim,dirt+.044*grit);
          float rainFilm=rain*(.52+.48*puddle);
          mirrored=.9*rain*smoothstep(.45,.95,puddle);",
    );
    let mut text = swap(&text, "puddle,roadRain.x)", "puddle,rain)");
    // 눈은 바퀴가 지나는 두 줄에서 먼저 녹고, 차로 가운데와 차로 사이에 남는다. 남는 양은 추정이다.
    const TRACKS: &str = "tracks*=1.-smoothstep(.19,1.25,fwidth(roadLocal.x));";
    if text.contains(TRACKS) {
        text = swap(
            &text,
            TRACKS,
            &format!(
                "{TRACKS}
            float worn=1.-smoothstep(.20,.72,abs(lateral-.83+.12*grit+.30*(slow-.5)));
            snowRetention=mix(.40,mix(.95,.06,worn),1.-smoothstep(.3,1.5,fwidth(roadLocal.x)));"
            ),
        );
    }
    let text = format!("#define SEOUL_GROUND_WEATHER\n#define SEOUL_EVEN_SNOW\nfloat groundDust=0.;float snowRetention=.40;\n{text}");
    "#ifndef WET_MIRROR\n#define WET_MIRROR\nfloat mirrored=0.;\n#endif\n".to_owned() + &text
}
