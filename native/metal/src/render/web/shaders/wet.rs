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
    let text = swap(&text, "puddle,roadRain.x)", "puddle,rain)");
    "#ifndef WET_MIRROR\n#define WET_MIRROR\nfloat mirrored=0.;\n#endif\n".to_owned() + &text
}
