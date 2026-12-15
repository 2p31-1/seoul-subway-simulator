import * as T from 'three'
import {random} from './geometry.ts'
import type {Surfaces} from './materials.ts'

// A small filtered field of independent values. Sample it at different
// physical scales for water paths, patches and pores. Share it across
// streamed batches and allocate it only when one of these surfaces is used.
const fields=new WeakMap<Surfaces,T.DataTexture>()
function field(kit:Surfaces){
  const previous=fields.get(kit)
  if(previous)return previous
  const rng=random(248103)
  const map=kit.keep(new T.DataTexture(Uint8Array.from({length:128*128},()=>rng()*256),128,128,T.RedFormat))
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.magFilter=T.LinearFilter
  map.minFilter=T.LinearMipmapLinearFilter
  map.generateMipmaps=true
  map.needsUpdate=true
  fields.set(kit,map)
  return map
}

// Cheongdam Bridge: https://data.si.re.kr/photo/06a06402ba80000
// Lift lines, darker drips under the cap and a dusty foot are estimates.
// Sample in the horizontal plane to wrap corners and round shafts without
// stretching the projection, regardless of the instance dimensions.
const pierCoordinates=`
  vec3 span=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));
  vec2 centre=instanceMatrix[3].xz;
  vec2 offset=mod(centre,97.);
  vCast=vec4(position.xz*span.xz+offset,(.5-position.y)*span.y,(.5+position.y)*span.y);
  vSide=normal.x;
`

// vVKWyFbRGKY at 9030 s. The two vertical faces are 1.88 m high
// with a 30 cm return. Sweep U follows this profile, V follows the line.
const panelCoordinates=`
  vec2 metres=uv*2.6;
  float down=max(0.,abs(metres.x-2.03)-.15);
  vCast=vec4(abs(metres.y),step(2.03,metres.x)*13.,down,1.88-down);
`

export function castFinish(kit:Surfaces,kind:'seoul-pier'|'cast-panel'){
  const pier=kind==='seoul-pier'
  kit.set(kind,new T.MeshStandardMaterial({roughness:.89}))
  const material=kit.material(kind,!pier)
  material.customProgramCacheKey=()=>kind
  material.onBeforeCompile=shader=>{
    shader.uniforms.castNoise={value:field(kit)}
    const varying='varying vec4 vCast;\n'+(pier?'varying float vSide;\n':'')
    shader.vertexShader=varying+shader.vertexShader.replace('#include <begin_vertex>',`
      #include <begin_vertex>
      ${pier?pierCoordinates:panelCoordinates}
    `)
    shader.fragmentShader=varying+'uniform sampler2D castNoise;\n'+shader.fragmentShader.replace('#include <color_fragment>',`
      #include <color_fragment>
      vec2 p=vCast.xy;
      float down=vCast.z,up=vCast.w;
      // Project aggregate vertically on each face. Blend both projections
      // around round piers so there is no UV seam or diagonal smearing.
      vec2 front=vec2(p.x,down);
      float cloud=texture2D(castNoise,front*.013).r;
      float grit=texture2D(castNoise,front*.73).r;
      ${pier?`
        vec2 side=vec2(p.y,down);
        cloud=mix(cloud,texture2D(castNoise,side*.013).r,vSide*vSide);
        grit=mix(grit,texture2D(castNoise,side*.73).r,vSide*vSide);
      `:''}
      float wash=texture2D(castNoise,p*.061+down*vec2(.001,.003)).r;
      float drip=texture2D(castNoise,p*.217+down*vec2(.003,-.007)).r;
      float path=smoothstep(.43,.86,.42*wash+.28*drip+.30*cloud);
      float head=1.-smoothstep(0.,${pier?'4.6':'1.36'}*(.45+wash),down);
      float foot=1.-smoothstep(0.,${pier?'2.45':'.32'}*(.61+cloud),up);
      float dirt=(.10+.32*path)*head+.09*path+.29*foot;

      // Fade the joint below pixel scale to avoid shimmer in the cab.
      const float pitch=${pier?'2.25':'.47'};
      float distanceToJoint=abs(fract(down/pitch+.5)-.5)*pitch;
      float pixel=max(fwidth(down),.001);
      float seam=(1.-smoothstep(.0,${pier?'.028':'.012'}+pixel,distanceToJoint))
        *min(1.,${pier?'.035':'.015'}/pixel);
      float shade=1.+.24*(cloud-.5)+.16*(grit-.5)-(.14+.20*wash)*seam;
      diffuseColor.rgb*=shade*(1.-vec3(.89,.96,1.)*dirt*${pier?'1.':'.56'});
    `)
  }
}

// Perforated metal retains the panel's own fine opening pattern. Only
// the stains follow the long continuous wall, across all its batches.
export function weatherAbsorber(kit:Surfaces){
  const material=kit.material('absorber',true)
  material.customProgramCacheKey=()=> 'seoul-absorber'
  material.onBeforeCompile=shader=>{
    shader.uniforms.castNoise={value:field(kit)}
    shader.fragmentShader='uniform sampler2D castNoise;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
      #include <map_fragment>
      vec2 wall=abs(vMapUv.yx)*2.3;
      float broad=texture2D(castNoise,wall*vec2(.031,.007)).r;
      float narrow=texture2D(castNoise,wall*vec2(.183,.021)).r;
      float stain=smoothstep(.43,.91,mix(broad,narrow,.46));
      diffuseColor.rgb*=1.-.19*stain;
    `)
  }
}
