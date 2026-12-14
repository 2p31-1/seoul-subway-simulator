import * as T from 'three'
import {coverAt,type Cover} from '../seoul/cover.ts'

// One-cell apron for continuous filtering over the 4096 m tile boundaries.
// Keep channels independent. Filtering raw tree and meadow IDs could create
// a strip of rice fields between them.
export function landMask(tiles:Cover,i:number,j:number){
  const dim=258,data=new Uint8Array(dim*dim*4)
  for(let v=0;v<dim;v++)for(let u=0;u<dim;u++){
    const k=coverAt(tiles,i*4096+(u-.5)*16,j*4096+(v-.5)*16)
    if(k)data[(u+v*dim)*4+k-1]=255
  }
  const map=new T.DataTexture(data,dim,dim)
  map.minFilter=map.magFilter=T.LinearFilter
  map.needsUpdate=true
  return map
}

// Upright planted rows on the plains north of Jeongok. Only the broad
// land use is georeferenced. Parcel seams and cultivars are synthesized.
export const fields=/* glsl */`
  vec4 classes=texture2D(landUse,(terrainUV*256.+1.)/258.);
  float meadow=classes.a;
  float crops=smoothstep(.23,.73,classes.b+(.11*coarse.g-.045));
  vec2 field=mat2(.987,-.16,.16,.987)*terrainXZ;
  vec2 span=vec2(39.,92.);
  field.x+=floor(field.y/span.y)*13.;
  vec2 id=floor(field/span);
  float h=fract(52.982*fract(dot(id,vec2(.06711,.00584))));
  vec2 edge=abs(fract(field/span+.5)-.5)*span;
  float ditch=min(edge.x,edge.y);
  float width=.38+.23*h;
  float berm=1.-smoothstep(width*.38,width+.8+min(fwidth(ditch),2.),ditch);
  float row=mix(field.x,field.y,step(.77,h));
  float till=cos(row*12.56637)*(1.-smoothstep(.03,.38,fwidth(row)));
  vec3 crop=mix(vec3(.058,.122,.022),vec3(.174,.239,.041),h);
  crop*=.86+.11*till+.45*grass.g+.16*broad.g;
  crop=mix(crop,vec3(.092,.078,.042)*(.75+.48*broad.r),berm);
  vec3 herbs=mix(vec3(.064,.093,.028),vec3(.163,.177,.062),meadow);
  vec3 turf=mix(herbs,vec3(.024,.053,.019),classes.g);
  vec3 mapped=diffuseColor.rgb;
  float strength=1.-smoothstep(145.,880.,length(vViewPosition));
  vec3 soil=mix(mapped,turf,.28+.48*min(1.,meadow+classes.g));
  soil=mix(soil,crop,.96*crops);
  soil*=clamp(.81+.29*pattern,.52,1.45);
  soil=mix(soil,vec3(.032,.069,.075),smoothstep(.25,.7,classes.r));
  diffuseColor.rgb=mix(mapped,soil,strength);
`
