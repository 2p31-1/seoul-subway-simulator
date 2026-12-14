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
  vec2 field=mat2(.987117014,.16,-.16,.987117014)*terrainXZ;
  vec2 span=vec2(39.,92.);
  field.x+=floor(field.y/span.y)*13.;
  vec2 id=floor(field/span);
  float h=fract(52.982*fract(dot(id,vec2(.06711,.00584))));
  vec2 edge=abs(fract(field/span+.5)-.5)*span;
  float ditch=min(edge.x,edge.y)+.3*(broad.r-.5);
  float width=.25+.16*h;
  float berm=1.-smoothstep(width*.38,width+.36+min(fwidth(ditch),1.1),ditch);
  float row=mix(field.x,field.y,step(.77,h));
  float till=cos(row*12.56637)*(1.-smoothstep(.03,.38,fwidth(row)));
  vec3 crop=mix(vec3(.035,.084,.021),vec3(.123,.191,.039),h);
  float variegation=dot(grass+coarse+broad,vec3(.33,.78,.17));
  crop*=clamp(.72+.49*variegation,.77,1.42);
  crop*=.86+.11*till+.45*grass.g+.16*broad.g;
  crop=mix(crop,vec3(.092,.078,.042)*(.75+.48*broad.r),berm);
  vec3 herbs=mix(vec3(.064,.093,.028),vec3(.163,.177,.062),meadow);
  vec3 turf=mix(herbs,vec3(.024,.053,.019),classes.g);
  vec3 mapped=diffuseColor.rgb;
  float strength=1.-smoothstep(145.,880.,length(vViewPosition));
  vec3 soil=mix(mapped,turf,.28+.48*min(1.,meadow+classes.g));
  soil=mix(soil,crop,.96*crops);
  soil*=clamp(.65+.49*pattern,.52,1.45);
  soil=mix(soil,vec3(.032,.069,.075),smoothstep(.25,.7,classes.r));
  diffuseColor.rgb=mix(mapped,soil,strength);
`

// A raised earth bund with an irrigation lip and small irregular clumps of
// sedges. The same field-space transform is used by the ground shader.
export function embankments(tiles:Cover,i:number,j:number,ground:(x:number,z:number)=>number,
  emit:(x:number,y:number,z:number,angle:number,grade:number,seed:number)=>void){
  const u=i*250,v=j*250
  const c=.987117014,s=.16
  function row(a:number,b:number,along:boolean){
    const x=c*a+s*b,z=-s*a+c*b
    if(x<u||x>=u+250||z<v||z>=v+250||coverAt(tiles,x,z)!==3)return
    const dx=along?c:s,dz=along?-s:c
    if(coverAt(tiles,x+3*dx,z+3*dz)!==3||coverAt(tiles,x-3*dx,z-3*dz)!==3)return
    const h1=ground(x-2*dx,z-2*dz),h2=ground(x+2*dx,z+2*dz)
    if(Math.abs(h1-h2)>.52)return
    const f=Math.sin(a*37+b*57)*32658
    emit(x,(h1+h2)/2,z,along?.16073:-1.41006,Math.atan((h2-h1)/4),f-Math.floor(f))
  }
  const min=c*u-s*(v+250),max=c*(u+250)-s*v
  const low=Math.floor((s*u+c*v)/92),high=Math.floor((s*(u+250)+c*(v+250))/92)
  for(let y=low;y<=high;y++){
    for(let a=Math.floor(min/4)*4;a<=max+2;a+=4)row(a+2,y*92,true)
    for(let k=Math.ceil((min+13*y)/39);k*39-13*y<=max;k++){
      for(let dy=2;dy<92;dy+=4)row(k*39-13*y,y*92+dy,false)
    }
  }
}
