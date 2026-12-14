import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {SeoulBlock} from './seoul-facades.ts'
import type {LightMode,Surfaces} from './materials.ts'

// Centres from the same OSM footprints as seoul-buildings.bin. Keep these
// independent of the track direction and the line that streams the tile.
export const estates=['대 림','동아그린','현대한강','북한강'] as const
const ichon=new Map<number,number>()
for(const [id,centres] of [
  [[-1950,4624],[-2012,4562],[-2076,4499],[-2124,4420]],
  [[-1705,4669],[-1736,4683],[-1745,4645],[-1796,4649],[-1783,4694],[-1741,4713]],
  [[-1834,4733],[-1768,4762],[-1684,4782],[-1616,4792]],
  [[-2139,4339],[-2144,4262]]
].entries())for(const [x,z] of centres)ichon.set(10000*x+z,id)
export function ichonEstate(x:number,z:number){
  if(x>=-1600||x<=-2160||z<=4200||z>=4810)return
  return ichon.get(10000*x+z)
}

// SeoulLand samples its 64 m DEM on a 4096 m / 128 mesh. Follow the two
// rendered triangles rather than the bilinear patch above/below their seam.
type Surface={ground:(x:number,z:number)=>number}
export function pavement(land:Surface,x:number,z:number){
  const u=Math.floor(x/32)*32,v=Math.floor(z/32)*32
  const a=(x-u)/32,b=(z-v)/32
  const p=land.ground(u+32,v),q=land.ground(u,v+32)
  return a+b<=1?land.ground(u,v)*(1-a-b)+p*a+q*b:
    land.ground(u+32,v+32)*(a+b-1)+p*(1-b)+q*(1-a)
}

// Include the riverfront apartment slabs as well as the office towers.
// A height cut alone leaves the 63 Building standing on an empty island.
export function onHorizon(x:number,z:number,height:number){
  return height>=110||height>=33&&x>=-5230&&x<=-3170&&z>=3950&&z<=5540
}

// Retain skyline contrast over the river in clear conditions. Preserve
// weather fog and fade before the far clip. Glass and exterior steel
// must recede together or the tower outlines float in mid-air.
export const skylineFog=`
  #if defined(USE_FOG) && defined(FOG_EXP2)
    float weatherHaze=smoothstep(.00105,.00165,fogDensity);
    float distanceFade=smoothstep(2700.,3360.,vFogDepth);
    float clear=(1.-max(weatherHaze,distanceFade))*smoothstep(130.,650.,vFogDepth);
    float density=fogDensity*(1.-.53*clear);
    float haze=1.-exp(-density*density*vFogDepth*vFogDepth);
    vec3 cloud=mix(fogColor,vec3(dot(fogColor,vec3(.25,.5,.25))),.39*clear);
    gl_FragColor.rgb=mix(gl_FragColor.rgb,cloud,haze);
  #else
    #include <fog_fragment>
  #endif
`
function finish(kit:Surfaces,lit:boolean){
  const key=lit?'Tower luminaires':'Tower cladding'
  if(!kit.has(key)){
    const mat=lit?new T.MeshBasicMaterial():new T.MeshStandardMaterial({roughness:.61})
    mat.customProgramCacheKey=()=> 'river-skyline'
    mat.onBeforeCompile=shader=>{shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)}
    kit.set(key,mat)
  }
  return key
}

const pad=new T.CylinderGeometry(1,1,1,24)
const plane=new T.BoxGeometry()
const gable=new T.ShapeGeometry(new T.Shape([new T.Vector2(-.5,0),new T.Vector2(.5,0),new T.Vector2(0,1)]))
export function towerType(x:number,z:number){
  if(x===-4487&&z===4366||x===-4432&&z===4323)return 'parc'
  if(x===-4590&&z===4444||x===-4702&&z===4531||x===-4611&&z===4546)return 'ifc'
  if(x===-4540&&z===4509)return 'conrad'
}

// Keep the actual footprint and windows in the main mesh. Add the exposed
// red columns of Parc.1 and the lighter folded edges of IFC above it.
// https://rshp.com/projects/mixed-use/parc-1/
// https://www.youtube.com/watch?v=BL5W_VNoN0A&t=88s
export function officeCrown(b:Batch,row:SeoulBlock,base:number,mode:LightMode){
  const [x,z,w,l,yaw,height]=row
  const kind=towerType(x,z)
  if(!kind)return
  const edge=finish(b.kit,false),lit=finish(b.kit,mode!=='day')
  const top=base+height,ring=row[9]
  const parc=kind==='parc'
  const trim=parc?0xbb3c32:0x95acba
  const lamp=mode==='day'?trim:parc?0xfd6b46:0xb7d8f4
  if(ring)for(let i=0;i<ring.length;i+=2){
    const a=x+ring[i],d=z+ring[i+1],u=x+ring[(i+2)%ring.length],v=z+ring[(i+3)%ring.length]
    const span=Math.hypot(u-a,v-d),angle=-Math.atan2(v-d,u-a)
    if(parc&&span>20){
      b.block(lit,a,base+height*.5,d,2.95,height+2,2.95,lamp,angle)
      for(const fraction of [.32,.65,.94])b.block(edge,(a+u)*.5,base+height*fraction,(d+v)*.5,span,2.6,1.8,0x592d2b,angle)
    }else if(parc||span>19)b.block(edge,a,base+height*.5,d,parc?2.75:1.5,height+2,parc?2.75:1.5,trim,angle)
    b.block(lit,(a+u)*.5,top+.26,(d+v)*.5,span+.5,1.23,1.33,lamp,angle)
  }
  const angle=-yaw*.001
  b.block(edge,x,top-1,z,w*.67,3.7,l*.64,0x4a606e,angle)
  if(parc||height>250){
    b.block(edge,x,top+2.5,z,19,5,14,0x516272,angle)
    for(const sign of [-1,1]){
      const a=x+sign*Math.cos(angle)*8,d=z-sign*Math.sin(angle)*8
      b.block(edge,a,top+6.3,d,1,5,1,0x5b6373)
      b.block(lit,a,top+9,d,1.36,1.3,1.36,0xff4541)
    }
    b.add(pad,edge,new T.Matrix4().makeScale(15,1.8,15).setPosition(x,top+5,z),0x7d8b96)
  }
}

// The signed end walls and ridge roofs of the 1994 Daelim slabs.
// Roof form and rise from OSM ways 651844341–344.
export function ridgeRoof(b:Batch,row:SeoulBlock,top:number){
  const [x,z,w,l,yaw]=row
  const az=yaw*.001
  for(const sign of [-1,1]){
    const q=new T.Quaternion().setFromEuler(new T.Euler(sign*Math.atan2(2,l*.5),-az,0,'YXZ'))
    const d=l*.25*sign
    b.add(plane,'base',new T.Matrix4().compose(
      new T.Vector3(x-d*Math.sin(az),top+1,z+d*Math.cos(az)),q,
      new T.Vector3(w+.74,.41,Math.hypot(l*.5,2)+.47)),0x354c4d)
    const g=sign*w*.5
    b.add(gable,'base',new T.Matrix4().makeRotationY(sign*Math.PI/2-az)
      .scale(new T.Vector3(l,2,1)).setPosition(x+g*Math.cos(az),top,z+g*Math.sin(az)),0xf6f5ea)
  }
}

// Oblique western view from the Han railway bridge. Cover the thin far
// road strips with the visible side girders, paired raking legs and lamps.
// OSM way 875036745 and https://futureheritage.seoul.go.kr/futureHeritageMeet/futureHeritage/view.do?htNo=306
export function wonhyo(b:Batch,mode:LightMode){
  const edge=finish(b.kit,false),lamp=finish(b.kit,mode!=='day')
  const a=-2434,z=4046,angle=-.579,dx=-Math.cos(angle),dz=-Math.sin(angle)
  const length=1070,spans=11,step=length/spans
  const at=(d:number,q:number,h:number)=>new T.Vector3(a+d*dx-q*dz,h,z+d*dz+q*dx)
  const line=(d:number,q:number,y:number,w:number,h:number,l:number,col:number,key=edge)=>{
    const p=at(d,q,y)
    b.block(key,p.x,p.y,p.z,w,h,l,col,-angle)
  }
  line(length/2,0,9.1,length,1.5,20,0x666f75)
  for(const side of [-1,1]){
    line(length/2,side*9.94,10,length,1.15,.27,0xb7b4a9)
    for(let i=0;i<spans;i++){
      const d=(i+.5)*step
      for(const s of [-1,1]){
        b.rod(edge,at(d+s*2,side*5.5,2.6),at(d+s*10,side*5.5,9),2.3,0xa8a7a0,4.8)
        const pole=d+s*step*.25
        line(pole,side*9.5,14,.28,9.1,.28,0x686f70)
        line(pole,side*8.29,18.7,.6,.49,2.96,0xffdb95,lamp)
      }
    }
  }
}
