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
  vec2 field=mat2(.987117014,.16,-.16,.987117014)*terrainXZ;
  vec2 span=vec2(39.,92.);
  field.x+=floor(field.y/span.y)*13.;
  vec2 id=floor(field/span);
  float h=fract(52.982*fract(dot(id,vec2(.06711,.00584))));
  // The grass map is untagged texture data. Its mean green channel
  // is 0.24, not 0.5. Centre samples before varying the soil colour.
  float grain=(grass.g-.241)*4.7+(grass.r-.311)*1.9;
  float patches=(broad.g-.241)*3.7+(coarse.g-.241)*2.8;
  float rough=clamp(1.+grain+.8*patches,.43,1.52);
  float distanceM=length(vViewPosition);
  float crops=smoothstep(.28,.63,classes.b+.16*patches+.05*grain);
  vec2 edge=abs(fract(field/span+.5)-.5)*span;
  float ditch=min(edge.x,edge.y)+.26*patches;
  float width=.25+.16*h;
  float berm=1.-smoothstep(width*.38,width+.36+min(fwidth(ditch),1.1),ditch);
  float row=mix(field.x,field.y,step(.77,h))+.17*patches;
  float till=cos(row*12.56637)*(1.-smoothstep(.03,.38,fwidth(row)));
  float windrow=cos(row*2.05+.29*patches)*(1.-smoothstep(.12,1.66,fwidth(row)));
  vec3 crop=mix(vec3(.027,.067,.019),vec3(.135,.168,.043),h);
  // Small fallow plots and dark, moist furrows break up the paddy blocks.
  if(h<.135)crop=mix(vec3(.087,.063,.034),vec3(.183,.143,.054),h*7.);
  crop*=rough*(.86+.17*till+.06*windrow+.27*grass.g+.12*broad.g);
  crop=mix(crop,vec3(.073,.064,.034)*rough,berm);
  float canal=1.-smoothstep(.05,.33+fwidth(ditch),abs(ditch-.72));
  crop=mix(crop,vec3(.036,.048,.034),.68*canal);
  // Small dirt access lanes are continuous from one parcel to the next.
  float lane=abs(fract(field.y/(span.y*3.)+.5)-.5)*span.y*3.;
  float track=1.-smoothstep(.12,.36+min(.45,fwidth(lane)),abs(lane-.95));
  vec3 path=mix(vec3(.116,.115,.055),vec3(.235,.185,.121),track);
  crop=mix(crop,path*rough,1.-smoothstep(1.42,2.1,lane+.23*patches));
  vec3 mapped=diffuseColor.rgb;
  // The Sentinel-2 texels represent about ten metres. Do not stretch
  // highlights baked into roofs across the foreground as bright smears.
  vec3 tint=clamp(mapped,vec3(.018),vec3(.17));
  vec3 soil=mix(vec3(.121,.112,.073),tint,.29);
  // The bare-ground category on the approach to Jeongok includes
  // neglected strips between plots. Soften their edge into the town.
  vec2 margin=abs(terrainXZ-vec2(7900.,-52000.));
  float scrub=1.-smoothstep(340.,660.,max(margin.x,margin.y));
  float cover=sin((terrainXZ.x-terrainXZ.y*.16)*.092)+sin(terrainXZ.y*.17)*.31;
  soil=mix(soil,vec3(.072,.098,.032),scrub*smoothstep(-.91,1.11,cover+patches*1.3));
  soil=mix(soil,vec3(.125,.146,.056),meadow);
  soil=mix(soil,vec3(.035,.059,.019),classes.g);
  soil*=rough;
  soil=mix(soil,crop,crops);
  float ripples=sin(terrainXZ.x*.67+terrainXZ.y*4.+.48*patches);
  vec3 lake=vec3(.029,.068,.083)*(.95+.11*patches+.08*ripples);
  soil=mix(soil,lake,smoothstep(.26,.68,classes.r));
  float strength=1.-smoothstep(230.,1390.,distanceM);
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
