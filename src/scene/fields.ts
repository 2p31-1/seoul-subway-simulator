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

// Sentinel-2 1_-14 and 2_-14 show the long axis of the rectangular paddies
// between Jeongok and Yeoncheon. Field boundaries and crop types are inferred.
export const fieldSin=.16,fieldCos=Math.sqrt(1-fieldSin*fieldSin)

// Keep integer products small enough that the shader and the planted
// geometry choose the same parcels, even far from the map origin.
export function cropIndex(u:number,v:number){
  const a=(u%53+53)%53,b=(v%53+53)%53
  return (a*17+b*31+a*b*7+a*a*3+b*b)%53
}

export const fields=/* glsl */`
  vec4 classes=texture2D(landUse,(terrainUV*256.+1.)/258.);
  float meadow=classes.a;
  vec2 field=mat2(${fieldCos},${fieldSin},-${fieldSin},${fieldCos})*terrainXZ;
  // Evaluate derivatives *before* shifting alternate parcel boundaries.
  // A quad straddling a boundary otherwise measures a 13 m pixel.
  vec2 footprint=fwidth(field);
  vec2 span=vec2(39.,92.);
  field.x+=floor(field.y/span.y)*13.;
  vec2 id=floor(field/span);
  vec2 parcel=floor(mod(id+.25,53.));
  float kind=floor(mod(dot(parcel,vec2(17.,31.))+parcel.x*parcel.y*7.
    +parcel.x*parcel.x*3.+parcel.y*parcel.y+.25,53.));
  float h=kind/52.;
  // The grass map is untagged texture data. Its mean green channel
  // is 0.24, not 0.5. Centre samples before varying the soil colour.
  float grain=(grass.g-.241)*4.7+(grass.r-.311)*1.9;
  float patches=(broad.g-.241)*3.7+(coarse.g-.241)*2.8;
  // WeatherEffects runs after this material. Reuse the mip-filtered
  // texture samples and leave mapped open water free of ground snow.
  #define SEOUL_GROUND_WEATHER
  float groundDust=clamp(.13*grain+.32*patches,-.19,.19);
  float snowRetention=(1.-smoothstep(.22,.70,classes.r))*(1.-.14*classes.g);
  float rough=clamp(1.+grain+.8*patches,.43,1.52);
  float distanceM=length(vViewPosition);
  // The mapped 16 m cells often end partway across a synthetic parcel.
  // Blend a grassy headland into that edge before showing individual rows.
  float cultivation=classes.b+.23*patches+.08*grain;
  float crops=smoothstep(.15,.82,cultivation);
  vec2 edge=abs(fract(field/span+.5)-.5)*span;
  float ditch=min(edge.x,edge.y)+.26*patches;
  float width=.25+.16*h;
  float edgePixel=mix(footprint.x,footprint.y,step(edge.y,edge.x));
  float berm=1.-smoothstep(width*.38,width+.36+min(edgePixel,1.1),ditch);
  float crosswise=step(.74,h);
  float row=mix(field.x,field.y,crosswise)+.06*patches;
  float pixel=mix(footprint.x,footprint.y,crosswise);
  float till=cos(row*18.85)*(1.-smoothstep(.06,.26,pixel));
  float windrow=cos(row*2.05+.29*patches)*(1.-smoothstep(.32,2.,pixel));
  // Rice in different stages, occasional bare earth and broad vegetable beds.
  vec3 crop=mix(vec3(.036,.089,.018),vec3(.148,.188,.044),h);
  if(kind<7.){
    float planted=smoothstep(.45,.95,cultivation)*smoothstep(1.,4.,ditch);
    float bed=.5-.5*cos(row*4.18879+.21*grain);
    bed=mix(.52,bed,planted*(1.-smoothstep(.13,.91,pixel)));
    crop=mix(vec3(.075,.069,.028),vec3(.056,.111,.027),bed);
  }else if(kind<11.){
    crop=mix(vec3(.074,.048,.025),vec3(.166,.122,.056),(kind-7.)/3.);
  }else if(kind<18.){
    crop=mix(vec3(.052,.082,.065),crop,.6+.29*till);
  }
  crop*=rough*(.86+.10*till+.055*windrow+.27*grass.g+.12*broad.g);
  crop=mix(crop,vec3(.073,.064,.034)*rough,berm);
  float canal=1.-smoothstep(.05,.33+min(.66,edgePixel),abs(ditch-.72));
  crop=mix(crop,vec3(.036,.048,.034),.68*canal*(1.-smoothstep(.42,2.4,edgePixel)));
  // Small dirt access lanes are continuous from one parcel to the next.
  float lane=abs(fract(field.y/(span.y*3.)+.5)-.5)*span.y*3.;
  float track=1.-smoothstep(.12,.36+min(.45,footprint.y),abs(lane-.95));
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
  // Blocks between Seoul's houses are asphalt lanes, concrete yards and
  // block paving. Only cells whose surroundings, 72 m each way, are also
  // built up are paved, so village plots and river banks keep their soil.
  float built=1.-clamp(dot(classes,vec4(1.)),0.,1.);
  vec2 reach=vec2(72./4128.,0.),here=(terrainUV*256.+1.)/258.;
  vec4 around=texture2D(landUse,here+reach.xy)+texture2D(landUse,here-reach.xy)
    +texture2D(landUse,here+reach.yx)+texture2D(landUse,here-reach.yx);
  float urban=built*smoothstep(.62,.96,1.-.25*dot(around,vec4(1.)))*(1.-scrub);
  vec2 plot=mat2(.97,.24,-.24,.97)*terrainXZ/vec2(23.,17.);
  float plotPixel=max(fwidth(plot.x),fwidth(plot.y));
  plot.x+=.37*floor(plot.y);
  vec2 lot=floor(mod(plot,64.));
  float tone=fract(sin(dot(lot,vec2(12.9898,78.233)))*43758.5453);
  vec3 pave=mix(vec3(.126,.123,.115),vec3(.149,.144,.132),tone);
  pave=mix(pave,vec3(.146,.132,.119),step(.95,tone));
  vec2 kerb=abs(fract(plot+.5)-.5)*vec2(23.,17.);
  pave*=1.-.17*(1.-smoothstep(.10,.26,min(kerb.x,kerb.y)))*(1.-smoothstep(.006,.03,plotPixel));
  pave=mix(pave,vec3(.137,.133,.123),smoothstep(.03,.25,plotPixel))
    *clamp(1.+.30*grain+.34*patches,.72,1.24);
  soil=mix(soil,vec3(.125,.146,.056),meadow);
  soil=mix(soil,vec3(.035,.059,.019),classes.g);
  soil*=rough;
  soil=mix(soil,pave,urban);
  soil=mix(soil,crop,crops);
  float ripples=sin(terrainXZ.x*.67+terrainXZ.y*4.+.48*patches)
    *(1.-smoothstep(.24,1.42,dot(fwidth(terrainXZ),vec2(.17,1.))));
  vec3 lake=vec3(.029,.068,.083)*(.95+.11*patches+.08*ripples);
  soil=mix(soil,lake,smoothstep(.26,.68,classes.r));
  // At drone height, even a field two kilometres away can span 30 pixels.
  // Keep its headlands and colour while they are resolved. The underlying
  // 10 m image supplies broad tone, never a full-bright roof stretched
  // across a vacant lot. At grazing angles average the parcels instead.
  float visiblePlot=1.-smoothstep(7.,32.,max(footprint.x,footprint.y));
  float distant=smoothstep(400.,1090.,distanceM);
  vec3 town=mix(vec3(.098,.096,.084),tint,.37)*clamp(.84+rough*.16,.8,1.18);
  town=mix(town,mix(vec3(.137,.133,.123),tint,.25)*clamp(.84+rough*.16,.8,1.18),urban);
  vec3 farSoil=mix(soil,town,built);
  farSoil=mix(farSoil,vec3(.051,.072,.026),crops*(1.-visiblePlot));
  // A darker crown layer continues the tree line as the 3-D groves thin
  // out. Its fine variations fade with the same derivative as the fields.
  float canopy=clamp(.48+patches*.95+.25*grain,.10,.96);
  vec3 woodland=mix(vec3(.008,.019,.007),vec3(.032,.064,.016),canopy);
  farSoil=mix(farSoil,woodland,classes.g);
  float imageWeight=.17+.23*smoothstep(1100.,3800.,distanceM);
  vec3 aerial=mix(farSoil,clamp(mapped,vec3(.005),vec3(.18)),imageWeight);
  diffuseColor.rgb=mix(soil,aerial,distant);
`

// A raised earth bund with an irrigation lip and small irregular clumps of
// sedges. The same field-space transform is used by the ground shader.
export function embankments(tiles:Cover,i:number,j:number,ground:(x:number,z:number)=>number,
  emit:(x:number,y:number,z:number,angle:number,grade:number,seed:number)=>void){
  const u=i*250,v=j*250
  const c=fieldCos,s=fieldSin
  function row(a:number,b:number,along:boolean){
    const x=c*a+s*b,z=-s*a+c*b
    if(x<u||x>=u+250||z<v||z>=v+250||coverAt(tiles,x,z)!==3)return
    const dx=along?c:s,dz=along?-s:c
    if(coverAt(tiles,x+3*dx,z+3*dz)!==3||coverAt(tiles,x-3*dx,z-3*dz)!==3)return
    const h1=ground(x-2*dx,z-2*dz),h2=ground(x+2*dx,z+2*dz)
    if(Math.abs(h1-h2)>.52||Math.abs(ground(x,z)-(h1+h2)*.5)>.14)return
    const f=Math.sin(a*37+b*57)*32658
    emit(x,(h1+h2)/2,z,along?.16073:-1.41006,Math.atan((h2-h1)/4),f-Math.floor(f))
  }
  const min=c*u-s*(v+250),max=c*(u+250)-s*v
  const low=Math.floor((s*u+c*v)/92),high=Math.floor((s*(u+250)+c*(v+250))/92)
  for(let y=low;y<=high;y++){
    // Every third cross strip is a continuous access road in the shader.
    // Keep it clear through intersections as well as along its length.
    if(y%3!==0)for(let a=Math.floor(min/4)*4;a<=max+2;a+=4)row(a+2,y*92,true)
    for(let k=Math.ceil((min+13*y)/39);k*39-13*y<=max;k++){
      const start=y%3===0?6:2,end=(y+1)%3===0?88:92
      for(let dy=start;dy<end;dy+=4)row(k*39-13*y,y*92+dy,false)
    }
  }
}
